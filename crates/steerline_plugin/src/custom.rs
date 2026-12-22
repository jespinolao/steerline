//! `STLN CUSTOM`: un vehículo propio a partir de uno de la biblioteca.
//!
//! Un cuadro de diálogo muestra el vehículo de base con una casilla por cada
//! medida (en metros; el ángulo, en grados) y pide el id y el nombre del
//! vehículo nuevo. Al aceptar se valida, se guarda en la carpeta del usuario y
//! se hace vehículo actual. Un paso de un comando interactivo no tiene el
//! dibujo ni el estado del complemento, así que esto último se pide con
//! `STLN LIBRARY <id>`; guardar el archivo no necesita el dibujo.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use ocs_plugin_api::dialog::{DialogControl, DialogDef, DialogResponse, DialogRow, DialogValue};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::library::{self, is_reserved_on_windows, is_valid_id, save_user};
use steerline_engine::{BodyHeight, HeightBasis, RearSteering, Source, Unit, Variant, Vehicle};

/// Medidas de una unidad que el cuadro deja cambiar, en el orden del cuadro.
/// `FrontOverhang` va antes de `Wheelbase`: el eje trasero se ubica desde el
/// frente.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Field {
    Length,
    Width,
    Height,
    FrontOverhang,
    Wheelbase,
    RearOverhang,
    CornerChamfer,
    SteerPosition,
    SteerTrack,
    SteerTyre,
    RearTrack,
    RearTyre,
    CounterphaseFrontLock,
    CounterphaseRearLock,
    BogieLock,
    ArticulationJoint,
    FrameArticulation,
    ArticulationRatio,
    ReachHitch,
    Hitch,
    Towed,
}

impl Field {
    /// Nombre del campo del vehículo, el que figura en las fuentes.
    fn name(self) -> &'static str {
        match self {
            Field::Length => "length",
            Field::Width => "width",
            Field::Height => "height",
            Field::FrontOverhang => "front_overhang",
            Field::Wheelbase => "wheelbase",
            Field::RearOverhang => "rear_overhang",
            Field::CornerChamfer => "corner_chamfer",
            Field::SteerPosition => "steer_axle.position",
            Field::SteerTrack => "steer_axle.track",
            Field::SteerTyre => "steer_axle.tyre_width",
            Field::RearTrack => "rear_axle.track",
            Field::RearTyre => "rear_axle.tyre_width",
            Field::CounterphaseFrontLock => "rear_steering.front_lock",
            Field::CounterphaseRearLock => "rear_steering.rear_lock",
            Field::BogieLock => "rear_steering.max_angle",
            Field::ArticulationJoint => "rear_steering.joint",
            Field::FrameArticulation => "rear_steering.max_articulation",
            Field::ArticulationRatio => "rear_steering.ratio",
            Field::ReachHitch => "rear_steering.hitch",
            Field::Hitch => "hitch_from_rear_axle",
            Field::Towed => "towed_from_hitch",
        }
    }

    /// Si el cuadro pide la medida en grados.
    fn in_degrees(self) -> bool {
        matches!(
            self,
            Field::CounterphaseFrontLock
                | Field::CounterphaseRearLock
                | Field::BogieLock
                | Field::FrameArticulation
        )
    }

    /// El rótulo de su casilla en la unidad `unit` (desde 0) de `v`.
    fn label(self, v: &Vehicle, unit: usize) -> String {
        let first_unit = unit == 0;
        match self {
            Field::Length => tr!("custom", "length"),
            Field::Width => tr!("custom", "width"),
            Field::Height => tr!("custom", "height"),
            Field::FrontOverhang if first_unit => tr!("custom", "front-overhang"),
            Field::FrontOverhang => tr!("custom", "front-of-hitch"),
            Field::Wheelbase if first_unit => tr!("custom", "wheelbase"),
            Field::Wheelbase => tr!("custom", "front-to-rear-axle"),
            Field::RearOverhang => tr!("custom", "rear-overhang"),
            Field::CornerChamfer => tr!("custom", "corner-chamfer"),
            Field::SteerPosition => tr!("custom", "front-axle-position"),
            Field::SteerTrack => tr!("custom", "front-track"),
            Field::SteerTyre => tr!("custom", "front-tyre"),
            Field::RearTrack => tr!("custom", "rear-track"),
            Field::RearTyre => tr!("custom", "rear-tyre"),
            Field::CounterphaseFrontLock => tr!("custom", "counter-phase-front-lock"),
            Field::CounterphaseRearLock => tr!("custom", "counter-phase-rear-lock"),
            Field::BogieLock => tr!("custom", "bogie-lock"),
            Field::ArticulationJoint => tr!("custom", "articulation-joint"),
            Field::FrameArticulation => tr!("custom", "frame-articulation"),
            Field::ArticulationRatio => tr!("custom", "articulation-ratio"),
            Field::ReachHitch => tr!("custom", "reach-hitch"),
            Field::Hitch => tr!("custom", "hitch"),
            Field::Towed if v.units[unit].is_load() => tr!("custom", "between-bunks"),
            Field::Towed => tr!("custom", "towed"),
        }
    }

    /// La medida en `u`, que es la primera unidad del vehículo o una
    /// arrastrada.
    fn get(self, u: &Unit, first_unit: bool) -> f64 {
        match self {
            Field::Length => u.length,
            Field::Width => u.width,
            Field::Height => u.height.as_ref().map_or(0.0, |h| h.metres),
            Field::FrontOverhang => u.front_overhang,
            Field::Wheelbase => u.rear_axle.position - front_reference(u, first_unit),
            Field::RearOverhang => u.rear_overhang,
            Field::CornerChamfer => u.corner_chamfer,
            Field::SteerPosition => u.steer_axle.as_ref().map_or(0.0, |a| a.position),
            Field::SteerTrack => u.steer_axle.as_ref().map_or(0.0, |a| a.track),
            Field::SteerTyre => u.steer_axle.as_ref().map_or(0.0, |a| a.tyre_width),
            Field::RearTrack => u.rear_axle.track,
            Field::RearTyre => u.rear_axle.tyre_width,
            Field::CounterphaseFrontLock => match u.rear_steering {
                Some(RearSteering::CounterPhase { front_lock, .. }) => front_lock.to_degrees(),
                _ => 0.0,
            },
            Field::CounterphaseRearLock => match u.rear_steering {
                Some(RearSteering::CounterPhase { rear_lock, .. }) => rear_lock.to_degrees(),
                _ => 0.0,
            },
            Field::BogieLock => match u.rear_steering {
                Some(RearSteering::Manual { max_angle, .. }) => max_angle.to_degrees(),
                _ => 0.0,
            },
            Field::ArticulationJoint => match u.rear_steering {
                Some(
                    RearSteering::ArticulatedSymmetric { joint: Some(joint) }
                    | RearSteering::ArticulatedFrontSteer { joint, .. },
                ) => joint,
                _ => 0.0,
            },
            Field::FrameArticulation => match u.rear_steering {
                Some(RearSteering::ArticulatedFrontSteer {
                    max_articulation, ..
                }) => max_articulation.to_degrees(),
                _ => 0.0,
            },
            Field::ArticulationRatio => match u.rear_steering {
                Some(RearSteering::ByArticulation { ratio }) => ratio,
                _ => 0.0,
            },
            Field::ReachHitch => match u.rear_steering {
                Some(RearSteering::Reach { hitch }) => hitch,
                _ => 0.0,
            },
            Field::Hitch => u.hitch_from_rear_axle.unwrap_or(0.0),
            Field::Towed => u.towed_from_hitch.unwrap_or(0.0),
        }
    }

    fn set(self, u: &mut Unit, first_unit: bool, x: f64) {
        match self {
            Field::Length => u.length = x,
            Field::Width => u.width = x,
            Field::Height => u.height = (x != 0.0).then(|| BodyHeight::declared(x)),
            Field::FrontOverhang => {
                let wheelbase = Field::Wheelbase.get(u, first_unit);
                u.front_overhang = x;
                // En una unidad arrastrada, el voladizo llega al enganche: su
                // eje delantero sigue donde estaba.
                if let Some(a) = u.steer_axle.as_mut().filter(|_| first_unit) {
                    a.position = x;
                }
                u.rear_axle.position = x + wheelbase;
            }
            Field::Wheelbase => u.rear_axle.position = front_reference(u, first_unit) + x,
            Field::RearOverhang => u.rear_overhang = x,
            Field::CornerChamfer => u.corner_chamfer = x,
            Field::SteerPosition => {
                if let Some(a) = u.steer_axle.as_mut() {
                    a.position = x;
                }
            }
            Field::SteerTrack => {
                if let Some(a) = u.steer_axle.as_mut() {
                    a.track = x;
                }
            }
            Field::SteerTyre => {
                if let Some(a) = u.steer_axle.as_mut() {
                    a.tyre_width = x;
                }
            }
            Field::RearTrack => u.rear_axle.track = x,
            Field::RearTyre => u.rear_axle.tyre_width = x,
            Field::CounterphaseFrontLock => {
                if let Some(RearSteering::CounterPhase { front_lock, .. }) = &mut u.rear_steering {
                    *front_lock = x.to_radians();
                }
            }
            Field::CounterphaseRearLock => {
                if let Some(RearSteering::CounterPhase { rear_lock, .. }) = &mut u.rear_steering {
                    *rear_lock = x.to_radians();
                }
            }
            Field::BogieLock => {
                if let Some(RearSteering::Manual { max_angle, .. }) = &mut u.rear_steering {
                    *max_angle = x.to_radians();
                }
            }
            Field::ArticulationJoint => match &mut u.rear_steering {
                Some(RearSteering::ArticulatedSymmetric { joint }) => *joint = Some(x),
                Some(RearSteering::ArticulatedFrontSteer { joint, .. }) => *joint = x,
                _ => {}
            },
            Field::FrameArticulation => {
                if let Some(RearSteering::ArticulatedFrontSteer {
                    max_articulation, ..
                }) = &mut u.rear_steering
                {
                    *max_articulation = x.to_radians();
                }
            }
            Field::ArticulationRatio => {
                if let Some(RearSteering::ByArticulation { ratio }) = &mut u.rear_steering {
                    *ratio = x;
                }
            }
            Field::ReachHitch => {
                if let Some(RearSteering::Reach { hitch }) = &mut u.rear_steering {
                    *hitch = x;
                }
            }
            Field::Hitch => u.hitch_from_rear_axle = Some(x),
            // El eje se mueve con el enganche; el frente queda donde estaba.
            Field::Towed => {
                u.towed_from_hitch = Some(x);
                u.rear_axle.position = u.front_overhang + x;
            }
        }
    }
}

/// Dónde se mide la distancia hasta el eje trasero: el eje delantero de la
/// primera unidad, o el frente efectivo (el enganche) de una arrastrada,
/// aunque lleve eje delantero.
fn front_reference(u: &Unit, first_unit: bool) -> f64 {
    let axle = u.steer_axle.as_ref().filter(|_| first_unit);
    axle.map_or(u.front_overhang, |a| a.position)
}

/// Qué medida es una casilla numérica del cuadro.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Measure {
    /// Medida de la unidad `unit` (desde 0).
    Unit {
        unit: usize,
        field: Field,
    },
    MaxSteer,
    MaxArticulation,
}

/// Las medidas que el cuadro pide para `v`, con el id de cada casilla
/// (`u1.length`, `u2.towed_from_hitch`, `max_steer`).
fn measures(v: &Vehicle) -> Vec<(String, Measure)> {
    let mut out = Vec::new();
    for (i, unit) in v.units.iter().enumerate() {
        use Field::*;
        // En una unidad arrastrada, «del frente al eje» repetiría la distancia
        // del enganche al eje (su voladizo delantero se mide desde el enganche).
        let mut fields = if i == 0 {
            vec![
                Length,
                Width,
                Height,
                FrontOverhang,
                Wheelbase,
                RearOverhang,
                CornerChamfer,
            ]
        } else {
            vec![
                Length,
                Width,
                Height,
                FrontOverhang,
                RearOverhang,
                CornerChamfer,
            ]
        };
        // El remolque de una carga, que gira en el soporte de esta.
        let carries_load = i > 0 && v.units[i - 1].is_load();
        if unit.steer_axle.is_some() {
            if carries_load {
                fields.push(SteerPosition);
            }
            fields.extend([SteerTrack, SteerTyre]);
        }
        if !unit.is_load() {
            fields.extend([RearTrack, RearTyre]);
        }
        match unit.rear_steering {
            Some(RearSteering::CounterPhase { .. }) => {
                fields.extend([CounterphaseFrontLock, CounterphaseRearLock])
            }
            Some(RearSteering::Manual { .. }) => fields.push(BogieLock),
            // Solo la unión que declara la ficha; sin ella, a media batalla.
            Some(RearSteering::ArticulatedSymmetric { joint: Some(_) }) => {
                fields.push(ArticulationJoint)
            }
            Some(RearSteering::ArticulatedFrontSteer { .. }) => {
                fields.extend([ArticulationJoint, FrameArticulation])
            }
            Some(RearSteering::ByArticulation { .. }) => fields.push(ArticulationRatio),
            Some(RearSteering::Reach { .. }) => fields.push(ReachHitch),
            Some(
                RearSteering::RearOnly
                | RearSteering::SkidSteer
                | RearSteering::ArticulatedSymmetric { joint: None },
            )
            | None => {}
        }
        // El soporte trasero de una carga lleva a su remolque, y los ejes de un
        // remolque de poste van bajo él: las dos distancias son 0.
        if i + 1 < v.units.len() && !unit.is_load() {
            fields.push(Hitch);
        }
        if i > 0 && !(carries_load && unit.steer_axle.is_none()) {
            fields.push(Towed);
        }
        for field in fields {
            out.push((
                format!("u{}.{}", i + 1, field.name()),
                Measure::Unit { unit: i, field },
            ));
        }
    }
    out.push(("max_steer".into(), Measure::MaxSteer));
    if v.max_articulation.is_some() {
        out.push(("max_articulation".into(), Measure::MaxArticulation));
    }
    out
}

/// Lo que el usuario escribió en el cuadro: id, nombre y cada medida (metros
/// y grados) por el id de su casilla.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    id: String,
    name: String,
    numbers: BTreeMap<String, f64>,
}

/// El valor exacto de `measure` en `base`, en metros o grados.
fn raw_value(base: &Vehicle, measure: Measure) -> f64 {
    match measure {
        Measure::Unit { unit, field } => field.get(&base.units[unit], unit == 0),
        Measure::MaxSteer => base.max_steer.to_degrees(),
        Measure::MaxArticulation => base.max_articulation.unwrap_or(0.0).to_degrees(),
    }
}

/// Cómo se muestra `x` en el cuadro: grados con 3 decimales y metros con 4
/// (0,1 mm). Un número más largo se vería ilegible (el cuadro del host
/// muestra el valor tal cual).
fn shown(measure: Measure, x: f64) -> f64 {
    let scale = match measure {
        Measure::Unit { field, .. } if !field.in_degrees() => 1e4,
        Measure::Unit { .. } | Measure::MaxSteer | Measure::MaxArticulation => 1e3,
    };
    (x * scale).round() / scale
}

impl Draft {
    /// Los valores de `base` tal como los muestra el cuadro, con un id y un
    /// nombre sugeridos que no coinciden con ninguno de `taken`.
    pub fn of(base: &Vehicle, taken: &[String]) -> Draft {
        let numbers = measures(base)
            .into_iter()
            .map(|(key, measure)| (key, shown(measure, raw_value(base, measure))))
            .collect();
        let mut id = format!("{OWN_ID_PREFIX}-{}", base.id);
        let mut n = 2;
        while taken.iter().any(|t| t.eq_ignore_ascii_case(&id)) {
            id = format!("{OWN_ID_PREFIX}-{}-{n}", base.id);
            n += 1;
        }
        let name = if n == 2 {
            tr!("custom", "suggested-name", base = base.name.as_str())
        } else {
            tr!(
                "custom",
                "suggested-name-numbered",
                base = base.name.as_str(),
                n = (n - 1)
            )
        };
        Draft { id, name, numbers }
    }
}

/// Dos medidas son la misma si difieren menos que lo que escribe el cuadro.
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// Una medida que el usuario cambió respecto de la base.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// Nombre del campo, como figura en las fuentes (`length`, `unit2.length`).
    name: String,
    /// Rótulo de la casilla, como lo ve el usuario.
    label: String,
    /// Valor que quedó guardado, en metros o grados.
    value: f64,
}

fn names(changes: &[Change]) -> Vec<String> {
    changes.iter().map(|c| c.name.clone()).collect()
}

/// Nombre del campo `field` de la unidad `unit` (desde 0): sin prefijo en la
/// primera unidad, `unitN.` en las siguientes.
fn qualified(unit: usize, field: Field) -> String {
    if unit == 0 {
        field.name().to_string()
    } else {
        format!("unit{}.{}", unit + 1, field.name())
    }
}

/// Rótulo de la casilla de `measure`, sin los dos puntos finales.
fn label(base: &Vehicle, measure: Measure) -> String {
    match measure {
        Measure::Unit { unit, field } => {
            let text = field.label(base, unit).trim_end_matches(':').to_string();
            if base.units.len() > 1 {
                tr!("custom", "unit-label", unit = (unit + 1), label = text)
            } else {
                text
            }
        }
        Measure::MaxSteer
            if matches!(
                base.units.first().and_then(|u| u.rear_steering),
                Some(RearSteering::CounterPhase { .. })
            ) =>
        {
            tr!("custom", "two-wheel-front-lock")
        }
        Measure::MaxSteer
            if matches!(
                base.units.first().and_then(|u| u.rear_steering),
                Some(RearSteering::RearOnly)
            ) =>
        {
            tr!("custom", "max-rear-steer")
        }
        Measure::MaxSteer
            if matches!(
                base.units.first().and_then(|u| u.rear_steering),
                Some(RearSteering::SkidSteer)
            ) =>
        {
            tr!("custom", "skid-steer-angle")
        }
        Measure::MaxSteer
            if matches!(
                base.units.first().and_then(|u| u.rear_steering),
                Some(RearSteering::ArticulatedSymmetric { .. })
            ) =>
        {
            tr!("custom", "articulated-steer-angle")
        }
        Measure::MaxSteer
            if matches!(
                base.units.first().and_then(|u| u.rear_steering),
                Some(RearSteering::ArticulatedFrontSteer { .. })
            ) =>
        {
            tr!("custom", "front-wheel-steer")
        }
        Measure::MaxSteer => tr!("custom", "max-steer"),
        Measure::MaxArticulation => tr!("custom", "max-articulation"),
    }
}

/// El vehículo que describe `draft` sobre `base` y los campos que cambió.
/// `taken` son los ids que ya existen (de la biblioteca y de la carpeta del
/// usuario).
pub fn build(
    base: &Vehicle,
    draft: &Draft,
    taken: &[String],
) -> Result<(Vehicle, Vec<Change>), String> {
    let id = draft.id.trim();
    if is_reserved_on_windows(id) {
        return Err(tr!("custom", "reserved-id", id = id));
    }
    if !is_valid_id(id) {
        return Err(tr!("custom", "invalid-id", id = id));
    }
    if taken.iter().any(|t| t.eq_ignore_ascii_case(id)) {
        return Err(tr!("custom", "taken-id", id = id));
    }
    let name = draft.name.trim();
    if name.is_empty() {
        return Err(tr!("custom", "name-missing"));
    }
    let mut vehicle = base.clone();
    let mut changed = Vec::new();
    for (key, measure) in measures(base) {
        let original = raw_value(base, measure);
        let value = *draft.numbers.get(&key).unwrap_or(&original);
        if !value.is_finite() {
            return Err(tr!(
                "custom",
                "measure-not-a-number",
                measure = label(base, measure)
            ));
        }
        // Lo que el cuadro mostró de la medida original cuenta como no tocado:
        // se conservan sus valores exactos, sin redondear.
        if same(value, original) || same(value, shown(measure, original)) {
            continue;
        }
        match measure {
            Measure::Unit { unit, field } => {
                field.set(&mut vehicle.units[unit], unit == 0, value);
                changed.push(Change {
                    name: qualified(unit, field),
                    label: label(base, measure),
                    value,
                });
            }
            Measure::MaxSteer => {
                vehicle.max_steer = value.to_radians();
                changed.push(Change {
                    name: "max_steer".into(),
                    label: label(base, measure),
                    value,
                });
            }
            Measure::MaxArticulation => {
                vehicle.max_articulation = Some(value.to_radians());
                changed.push(Change {
                    name: "max_articulation".into(),
                    label: label(base, measure),
                    value,
                });
            }
        }
    }
    // El cuadro pide las medidas del rectángulo de cada unidad, no su planta
    // de rectángulos: la copia es el rectángulo, más ancho, sin esa fuente.
    for unit in &mut vehicle.units {
        unit.body.clear();
    }
    vehicle.id = id.to_string();
    vehicle.name = name.to_string();
    vehicle.sources = sources(base, &names(&changed));
    kept_heights_from_the_base(base, &mut vehicle, &names(&changed));
    vehicle.validate().map_err(|e| {
        tr!(
            "custom",
            "measures-do-not-fit",
            reason = crate::engine_text::vehicle_error_in_dialog(base, &e)
        )
    })?;
    Ok((vehicle, changed))
}

/// Una unidad cuyo largo o ancho cambió pero no su altura conserva la altura
/// del vehículo base con su fuente, que ya no es de esta unidad: queda como
/// referencia, derivada del vehículo base, y la ficha lo dice. Una altura
/// escrita en el cuadro es declarada (`BodyHeight::declared`).
fn kept_heights_from_the_base(base: &Vehicle, vehicle: &mut Vehicle, changed: &[String]) {
    for (unit, u) in vehicle.units.iter_mut().enumerate() {
        let touched = |field: Field| changed.contains(&qualified(unit, field));
        if touched(Field::Height) || !(touched(Field::Length) || touched(Field::Width)) {
            continue;
        }
        let Some(height) = u.height.as_mut() else {
            continue;
        };
        if height.basis.is_none() || height.basis == Some(HeightBasis::Declared) {
            continue;
        }
        let rule = tr!("custom", "height-rule", base = base.name.as_str());
        height.derived = Some(match height.derived.take() {
            Some(before) => format!("{rule} {before}"),
            None => rule,
        });
        height.basis = Some(HeightBasis::Reference);
    }
}

/// Todos los nombres de campo (`length`, `unit2.length`, `max_steer`) del
/// vehículo `base`.
fn all_names(base: &Vehicle) -> Vec<String> {
    measures(base)
        .into_iter()
        .map(|(_, m)| match m {
            Measure::Unit { unit, field } => qualified(unit, field),
            Measure::MaxSteer => "max_steer".into(),
            Measure::MaxArticulation => "max_articulation".into(),
        })
        .collect()
}

/// La última parte de un nombre de campo: `unit2.rear_axle.track` -> `track`.
fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// Si el campo `name` es la planta de rectángulos de una unidad (`body`,
/// `unit2.body`), que una copia no lleva.
fn is_body_plan(name: &str) -> bool {
    last(name) == "body"
}

/// Las fuentes del vehículo nuevo: las de la base y una fuente propia que
/// dice de dónde salió el vehículo y qué se cambió. Una fuente de la base
/// nunca respalda un campo cambiado ni la planta de rectángulos, que la copia
/// no lleva; si nombra un campo con una sola palabra (`track` por las dos
/// vías, `length` por todas las unidades) y solo cambió parte de ellos, se
/// reescribe con el nombre completo de los que quedaron.
fn sources(base: &Vehicle, changed: &[String]) -> Vec<Source> {
    let all = all_names(base);
    let mut sources: Vec<Source> = base
        .sources
        .iter()
        .filter_map(|s| {
            let mut fields = Vec::new();
            for f in &s.fields {
                if is_body_plan(f) {
                    continue;
                }
                // Un nombre completo (`steer_axle.track`, `unit2.length`), como los
                // que escribe una copia, nombra un solo campo.
                if f.contains('.') {
                    if !changed.contains(f) {
                        fields.push(f.clone());
                    }
                    continue;
                }
                let covered: Vec<&String> = all.iter().filter(|n| last(n) == f).collect();
                if covered.is_empty() || !covered.iter().any(|n| changed.contains(n)) {
                    fields.push(f.clone());
                } else {
                    fields.extend(
                        covered
                            .into_iter()
                            .filter(|n| !changed.contains(n))
                            .cloned(),
                    );
                }
            }
            let emptied = fields.is_empty() && !s.fields.is_empty();
            (!emptied).then(|| Source {
                fields,
                ..s.clone()
            })
        })
        .collect();
    // La copia de una copia nombra también el vehículo de la biblioteca del
    // que sale: la fuente de la copia anterior se va si esta cambia las
    // mismas medidas, y con ella se perdería de dónde sale.
    let id = base.id.as_str();
    let origin = library::origin(base).filter(|origin| *origin != base.catalogue_id());
    // La ficha dibuja la primera fuente, que es la propia si los cambios dejan
    // sin medidas a las de la base: la propia va en el idioma de lo que se
    // dibuja, con el nombre de la base en ese idioma.
    let (document, locator) = crate::i18n::drawing(|| {
        let locator = match (changed.is_empty(), origin) {
            (true, None) => tr!("custom", "copy-unchanged", id = id),
            (false, None) => tr!("custom", "copy-changed", id = id),
            (true, Some(origin)) => tr!("custom", "copy-unchanged-of", id = id, origin = origin),
            (false, Some(origin)) => {
                tr!("custom", "copy-changed-of", id = id, origin = origin)
            }
        };
        let base = crate::names::localized(base);
        (tr!("custom", "own-vehicle-of", base = base), locator)
    });
    sources.push(Source {
        document,
        locator,
        variant: Variant::Standard,
        fields: changed.to_vec(),
        derived: None,
    });
    sources
}

/// Ids de los vehículos de `vehicles`, para rechazar un id repetido.
pub fn taken_ids(vehicles: &[Vehicle]) -> Vec<String> {
    vehicles.iter().map(|v| v.id.clone()).collect()
}

/// Si `name` sigue el nombre que sugiere `Draft::of` («… (propio)» o
/// «… (propio 2)»): el cuadro lo deja vacío para que se escriba uno.
fn is_suggested(name: &str) -> bool {
    let own = tr!("custom", "suggested-name", base = "");
    let numbered = tr!("custom", "suggested-name-numbered", base = "", n = "\u{1}");
    let numbered = numbered.split('\u{1}').next().unwrap_or_default();
    name.ends_with(own.trim_start()) || name.contains(numbered.trim_start())
}

/// El cuadro con los valores de `draft` y, si la hay, la razón por la que el
/// anterior intento no se guardó.
pub fn dialog(base: &Vehicle, draft: &Draft, error: Option<&str>) -> DialogDef {
    let mut def = DialogDef::new(tr!("custom", "title"))
        .submit_label(tr!("custom", "save"))
        .cancel_label(tr!("common", "cancel"))
        .width(580.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("steering", "not-saved", error = error),
            align_h: None,
        });
    }
    let default_name = if is_suggested(&draft.name) {
        String::new()
    } else {
        draft.name.clone()
    };
    def = def.with_row(DialogRow::new(vec![DialogControl::Text {
        id: "name".into(),
        label: tr!("custom", "name"),
        default: default_name,
    }]));
    let mut pending: Option<DialogControl> = None;
    let mut last_unit = None;
    let flush = |def: DialogDef, pending: &mut Option<DialogControl>| match pending.take() {
        Some(c) => def.with_row(DialogRow::new(vec![c])),
        None => def,
    };
    for (key, measure) in measures(base) {
        let value = draft.numbers[&key];
        let label = match measure {
            Measure::Unit { unit, field } => {
                if last_unit != Some(unit) {
                    def = flush(def, &mut pending);
                    last_unit = Some(unit);
                    let with_angles = measures(base).iter().any(|(_, m)| {
                        matches!(m, Measure::Unit { unit: u, field }
                            if *u == unit && field.in_degrees())
                    });
                    let title = match (base.units.len() > 1, with_angles) {
                        (true, false) => tr!("custom", "unit-metres", unit = (unit + 1)),
                        (true, true) => tr!("custom", "unit-metres-degrees", unit = (unit + 1)),
                        (false, false) => tr!("custom", "measures-metres"),
                        (false, true) => tr!("custom", "measures-metres-degrees"),
                    };
                    def = def.with_control(DialogControl::InfoText {
                        text: title,
                        align_h: None,
                    });
                }
                field.label(base, unit)
            }
            Measure::MaxSteer | Measure::MaxArticulation => {
                tr!("custom", "field-label", label = label(base, measure))
            }
        };
        if matches!(measure, Measure::MaxSteer) {
            def = flush(def, &mut pending);
            def = def.with_control(DialogControl::InfoText {
                text: tr!("custom", "angles"),
                align_h: None,
            });
        }
        let control = crate::steering::number(&key, &label, value);
        match pending.take() {
            Some(first) => def = def.with_row(DialogRow::new(vec![first, control])),
            None => pending = Some(control),
        }
    }
    flush(def, &mut pending)
}

/// El prefijo del id de todo vehículo propio: un id con el nombre de una
/// norma sugeriría que es de ella (un vehículo propio nunca se lista bajo una
/// norma; ver `vehicle_category`). Los archivos ya guardados conservan su id.
const OWN_ID_PREFIX: &str = "propio";

/// Lee lo que el usuario envió. Una casilla ausente conserva el valor de la
/// base. Con la casilla del nombre (el cuadro la envía siempre), el nombre no
/// puede quedar vacío y, si no viene un id, el id se arma con él.
pub fn read_response(
    base: &Vehicle,
    values: &HashMap<String, DialogValue>,
    taken: &[String],
) -> Result<Draft, String> {
    let mut draft = Draft::of(base, taken);
    if let Some(val) = values.get("name") {
        match val {
            DialogValue::Text(t) => {
                let trimmed = t.trim();
                if trimmed.is_empty() {
                    return Err(tr!("custom", "name-missing"));
                }
                draft.name = trimmed.to_string();
            }
            _ => return Err(tr!("custom", "not-text", key = "name")),
        }
    }

    if let Some(val) = values.get("id") {
        match val {
            DialogValue::Text(t) => draft.id = t.clone(),
            _ => return Err(tr!("custom", "not-text", key = "id")),
        }
    } else if values.contains_key("name") {
        let prefix = OWN_ID_PREFIX;
        let slug: String = draft
            .name
            .to_lowercase()
            .chars()
            .map(|c| match c {
                'á' | 'à' | 'ä' => 'a',
                'é' | 'è' | 'ë' => 'e',
                'í' | 'ì' | 'ï' => 'i',
                'ó' | 'ò' | 'ö' => 'o',
                'ú' | 'ù' | 'ü' => 'u',
                'ñ' => 'n',
                c if c.is_ascii_alphanumeric() => c,
                _ => '-',
            })
            .collect();
        let clean_slug = slug
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let clean_slug = if clean_slug.is_empty() {
            "vehiculo".to_string()
        } else {
            clean_slug
        };
        let mut candidate = format!("{prefix}-{clean_slug}");
        let mut n = 2;
        while taken.iter().any(|t| t.eq_ignore_ascii_case(&candidate)) {
            candidate = format!("{prefix}-{clean_slug}-{n}");
            n += 1;
        }
        draft.id = candidate;
    }

    for (key, measure) in measures(base) {
        match values.get(&key) {
            None => {}
            value => match crate::steering::entered(value) {
                Some(x) => {
                    draft.numbers.insert(key, x);
                }
                None => {
                    return Err(tr!(
                        "custom",
                        "measure-not-a-number",
                        measure = label(base, measure)
                    ))
                }
            },
        }
    }
    Ok(draft)
}

/// `STLN CUSTOM [id base]`.
pub struct CustomVehicle {
    base: Vehicle,
    /// Ids que ya existen; un id nuevo no puede repetirlos.
    taken: Vec<String>,
    /// Carpeta de vehículos del usuario; `None` si el sistema no la define.
    dir: Option<PathBuf>,
    draft: Draft,
    error: Option<String>,
    /// Lo escrito en el cuadro rechazado, que vuelve a mostrarse tal cual.
    typed: Option<HashMap<String, DialogValue>>,
    /// Ya se guardó: el cuadro no vuelve a abrirse.
    saved: bool,
}

impl CustomVehicle {
    pub fn new(base: Vehicle, taken: Vec<String>, dir: Option<PathBuf>) -> CustomVehicle {
        let draft = Draft::of(&base, &taken);
        CustomVehicle {
            base,
            taken,
            dir,
            draft,
            error: None,
            typed: None,
            saved: false,
        }
    }

    /// Guarda el vehículo que describe `draft`; devuelve su id.
    fn save(&self, draft: &Draft) -> Result<String, String> {
        let (vehicle, _) = build(&self.base, draft, &self.taken)?;
        let dir = self
            .dir
            .as_ref()
            .ok_or_else(|| tr!("custom", "no-folder"))?;
        save_user(dir, &vehicle).map_err(|e| {
            tr!(
                "custom",
                "not-saved",
                error = crate::engine_text::save_error(&e)
            )
        })?;
        Ok(vehicle.id)
    }
}

impl InteractiveCommand for CustomVehicle {
    fn prompt(&self) -> String {
        tr!("custom", "prompt")
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (!self.saved).then(|| {
            crate::steering::keep_typed(
                dialog(&self.base, &self.draft, self.error.as_deref()),
                self.typed.as_ref(),
            )
        })
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            return CommandStep::Cancel;
        };
        for (key, _) in measures(&self.base) {
            if let Some(x) = crate::steering::entered(values.get(&key)) {
                self.draft.numbers.insert(key, x);
            }
        }
        if let Some(DialogValue::Text(t)) = values.get("name") {
            let trimmed = t.trim();
            if !trimmed.is_empty() {
                self.draft.name = trimmed.to_string();
            }
        }
        if let Some(DialogValue::Text(t)) = values.get("id") {
            self.draft.id = t.clone();
        }
        let result = read_response(&self.base, &values, &self.taken).and_then(|draft| {
            self.draft = draft.clone();
            self.save(&draft)
        });
        match result {
            Ok(id) => {
                self.saved = true;
                self.error = None;
                CommandStep::Dispatch(format!("STLN LIBRARY {id}"))
            }
            Err(error) => {
                self.error = Some(error);
                self.typed = Some(values);
                CommandStep::NeedPoint
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use steerline_engine::library::{builtin, load_dir_named};
    use steerline_engine::Axle;

    fn e12() -> Vehicle {
        builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap()
    }

    /// E12 con una segunda unidad arrastrada (sintético).
    fn articulated() -> Vehicle {
        let mut v = e12();
        v.id = "articulado-prueba".into();
        v.name = "Articulado de prueba".into();
        v.units[0].hitch_from_rear_axle = Some(0.5);
        v.units.push(Unit {
            length: 6.0,
            width: 2.55,
            front_overhang: 1.0,
            rear_overhang: 1.0,
            height: None,
            corner_chamfer: 0.0,
            body: Vec::new(),
            steer_axle: None,
            rear_axle: Axle {
                position: 5.0,
                track: 1.874,
                tyre_width: 0.3,
            },
            hitch_from_rear_axle: None,
            towed_from_hitch: Some(4.0),
            rear_steering: None,
        });
        v.max_articulation = Some(70f64.to_radians());
        assert_eq!(v.validate(), Ok(()));
        v
    }

    #[test]
    fn a_custom_copy_keeps_its_base_silhouette() {
        let mut base = articulated();
        base.silhouette = Some(steerline_engine::vehicle::Silhouette::BusArticulado);
        let draft = Draft::of(&base, &[]);
        let (copy, _) = build(&base, &draft, &[]).unwrap();
        assert_eq!(copy.silhouette, base.silhouette);
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("steerline-custom-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn draft_with(base: &Vehicle, edits: &[(&str, f64)]) -> Draft {
        let mut draft = Draft::of(base, &[]);
        draft.id = "mi-bus".into();
        draft.name = "Mi bus".into();
        for (key, value) in edits {
            assert!(draft.numbers.contains_key(*key), "{key}");
            draft.numbers.insert((*key).into(), *value);
        }
        draft
    }

    /// Lo que enviaría el cuadro `def` sin tocar nada, con `edits` encima.
    fn submit(def: &DialogDef, edits: &[(&str, DialogValue)]) -> DialogResponse {
        fn collect(controls: &[DialogControl], out: &mut HashMap<String, DialogValue>) {
            for c in controls {
                match c {
                    DialogControl::Text { id, default, .. } => {
                        out.insert(id.clone(), DialogValue::Text(default.clone()));
                    }
                    DialogControl::Number { id, default, .. } => {
                        out.insert(id.clone(), DialogValue::Number(*default));
                    }
                    DialogControl::Row { controls, .. }
                    | DialogControl::Column { controls, .. } => collect(controls, out),
                    _ => {}
                }
            }
        }
        let mut values = HashMap::new();
        for row in &def.rows {
            collect(&row.controls, &mut values);
        }
        for (key, value) in edits {
            values.insert((*key).into(), value.clone());
        }
        DialogResponse::Submitted(values)
    }

    fn defaults_of(def: &DialogDef, wanted: &str) -> Option<f64> {
        fn find(controls: &[DialogControl], wanted: &str) -> Option<f64> {
            controls.iter().find_map(|c| match c {
                DialogControl::Number { id, default, .. } if id == wanted => Some(*default),
                DialogControl::Text { id, default, .. } if id == wanted => {
                    crate::i18n::parse_number(default)
                }
                DialogControl::Row { controls, .. } => find(controls, wanted),
                _ => None,
            })
        }
        def.rows.iter().find_map(|r| find(&r.controls, wanted))
    }

    fn texts(def: &DialogDef) -> Vec<String> {
        def.rows
            .iter()
            .flat_map(|r| r.controls.iter())
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_rigid_vehicle_gets_one_box_per_measure() {
        let keys: Vec<String> = measures(&e12()).into_iter().map(|(k, _)| k).collect();
        assert_eq!(
            keys,
            [
                "u1.length",
                "u1.width",
                "u1.height",
                "u1.front_overhang",
                "u1.wheelbase",
                "u1.rear_overhang",
                "u1.corner_chamfer",
                "u1.steer_axle.track",
                "u1.steer_axle.tyre_width",
                "u1.rear_axle.track",
                "u1.rear_axle.tyre_width",
                "max_steer",
            ]
        );
    }

    #[test]
    fn an_articulated_base_gets_boxes_per_unit_and_the_articulation_angle() {
        let keys: Vec<String> = measures(&articulated())
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        assert!(keys.contains(&"u1.hitch_from_rear_axle".to_string()));
        assert!(keys.contains(&"u2.towed_from_hitch".to_string()));
        assert!(keys.contains(&"u2.length".to_string()));
        assert!(keys.contains(&"u2.rear_axle.track".to_string()));
        assert!(!keys.iter().any(|k| k.starts_with("u2.steer")), "{keys:?}");
        assert!(!keys.contains(&"u2.hitch_from_rear_axle".to_string()));
        assert_eq!(keys.last().map(String::as_str), Some("max_articulation"));
        let def = dialog(&articulated(), &Draft::of(&articulated(), &[]), None);
        let titles = texts(&def);
        assert!(
            titles.contains(&"Unidad 1 (metros)".to_string()),
            "{titles:?}"
        );
        assert!(
            titles.contains(&"Unidad 2 (metros)".to_string()),
            "{titles:?}"
        );
    }

    #[test]
    fn the_dialog_shows_the_base_in_metres_and_degrees() {
        let base = e12();
        let def = dialog(&base, &Draft::of(&base, &[]), None);
        assert_eq!(defaults_of(&def, "u1.length"), Some(12.17));
        assert!((defaults_of(&def, "u1.wheelbase").unwrap() - 6.0).abs() < 1e-9);
        let steer = defaults_of(&def, "max_steer").unwrap();
        assert!((steer - base.max_steer.to_degrees()).abs() < 5e-4);
        assert!(steer > 40.0 && steer < 50.0, "{steer}");
        assert_eq!(def.title, "Crear vehículo");
    }

    #[test]
    fn the_suggested_id_never_collides() {
        let base = e12();
        assert_eq!(Draft::of(&base, &[]).id, "propio-yutong-e12");
        let taken = vec!["Propio-Yutong-E12".to_string()];
        let draft = Draft::of(&base, &taken);
        assert_eq!(draft.id, "propio-yutong-e12-2");
        assert_ne!(draft.name, Draft::of(&base, &[]).name);
    }

    #[test]
    fn a_new_vehicle_gets_the_propio_prefix_and_its_name() {
        let base = e12();
        let values = HashMap::from([("name".to_string(), DialogValue::Text("Mi bus".into()))]);
        let draft = read_response(&base, &values, &[]).unwrap();
        assert_eq!(draft.id, "propio-mi-bus");
        let taken = vec!["propio-mi-bus".to_string()];
        assert_eq!(
            read_response(&base, &values, &taken).unwrap().id,
            "propio-mi-bus-2"
        );
    }

    #[test]
    fn an_untouched_copy_changes_nothing_and_says_so() {
        let base = e12();
        let (v, changed) = build(&base, &draft_with(&base, &[]), &[]).unwrap();
        assert!(changed.is_empty());
        assert_eq!(v.units, base.units);
        assert_eq!(v.max_steer, base.max_steer);
        assert_eq!((v.id.as_str(), v.name.as_str()), ("mi-bus", "Mi bus"));
        let own = v.sources.last().unwrap();
        assert_eq!(own.variant, Variant::Standard);
        assert_eq!(own.document, "Vehículo propio de Yutong E12 (ZK6128BEVG)");
        assert!(
            own.fields.is_empty() && own.locator.contains("sin cambios"),
            "{own:?}"
        );
        assert_eq!(v.sources.len(), base.sources.len() + 1);
    }

    #[test]
    fn a_longer_rear_overhang_is_saved_with_its_changed_fields() {
        let base = e12();
        let draft = draft_with(&base, &[("u1.length", 12.67), ("u1.rear_overhang", 3.93)]);
        let (v, changed) = build(&base, &draft, &[]).unwrap();
        assert_eq!(names(&changed), ["length", "rear_overhang"]);
        assert_eq!(v.units[0].rear_overhang, 3.93);
        assert_eq!(v.units[0].length, 12.67);
        assert_eq!(v.units[0].rear_axle, base.units[0].rear_axle);
        let own = v.sources.last().unwrap();
        assert_eq!(own.fields, ["length", "rear_overhang"]);
        assert_eq!(own.variant, Variant::Standard);
        // Ninguna fuente de la base sigue respaldando lo que se cambió.
        for s in &v.sources[..v.sources.len() - 1] {
            assert!(
                !s.fields
                    .iter()
                    .any(|f| f == "length" || f == "rear_overhang"),
                "{s:?}"
            );
        }
        assert!(v
            .sources
            .iter()
            .any(|s| s.fields.contains(&"width".to_string())));
    }

    #[test]
    fn a_kept_height_on_a_longer_unit_is_derived_from_the_base_and_a_typed_one_is_declared() {
        let base = e12();
        let from = base.units[0].height.clone().unwrap();
        let longer = [("u1.length", 12.67), ("u1.rear_overhang", 3.93)];
        let (v, _) = build(&base, &draft_with(&base, &longer), &[]).unwrap();
        let kept = v.units[0].height.as_ref().unwrap();
        assert_eq!(kept.metres, from.metres);
        assert_eq!(kept.basis, Some(HeightBasis::Reference));
        assert_eq!(
            (&kept.document, &kept.locator),
            (&from.document, &from.locator)
        );
        let rule = kept.derived.as_deref().unwrap();
        assert!(
            rule.contains(&format!("vehículo base «{}»", base.name)),
            "{rule}"
        );
        assert_eq!(v.validate(), Ok(()));
        assert!(crate::units::height_text(kept).ends_with("referencia"));
        // Only the steering angle changed: the height is still the base's.
        let (same, _) = build(&base, &draft_with(&base, &[("max_steer", 40.0)]), &[]).unwrap();
        assert_eq!(same.units[0].height, base.units[0].height);
        // A typed height is declared, without a source.
        let typed = [longer[0], longer[1], ("u1.height", 3.45)];
        let (v, _) = build(&base, &draft_with(&base, &typed), &[]).unwrap();
        assert_eq!(v.units[0].height, Some(BodyHeight::declared(3.45)));
        let text = crate::units::height_text(v.units[0].height.as_ref().unwrap());
        assert_eq!(text, "3,450 m · declarada");
    }

    #[test]
    fn height_errors_name_the_height_in_spanish() {
        let base = e12();
        let mut v = base.clone();
        v.units[0].height.as_mut().unwrap().locator = None;
        let text = crate::engine_text::vehicle_error_in_dialog(&base, &v.validate().unwrap_err());
        assert!(
            text.contains("la altura requiere fuente y ubicación"),
            "{text}"
        );
        assert!(!text.contains("height") && !text.contains("unit"), "{text}");
        v.units[0].height = Some(BodyHeight::declared(-1.0));
        let text = crate::engine_text::vehicle_error_in_dialog(&base, &v.validate().unwrap_err());
        assert!(
            text.contains("altura total debe ser un número positivo"),
            "{text}"
        );
        assert!(!text.contains("height"), "{text}");
        v.units[0].height = Some(BodyHeight {
            basis: Some(HeightBasis::Reference),
            document: Some("documento".into()),
            locator: Some("tabla".into()),
            ..BodyHeight::declared(3.0)
        });
        let text = crate::engine_text::vehicle_error_in_dialog(&base, &v.validate().unwrap_err());
        assert!(text.contains("regla de la altura"), "{text}");
        assert!(!text.contains("height"), "{text}");
    }

    #[test]
    fn moving_the_front_overhang_carries_both_axles() {
        let base = e12();
        let draft = draft_with(&base, &[("u1.front_overhang", 2.94), ("u1.length", 12.37)]);
        let (v, changed) = build(&base, &draft, &[]).unwrap();
        assert_eq!(names(&changed), ["length", "front_overhang"]);
        let u = &v.units[0];
        assert!((u.steer_axle.as_ref().unwrap().position - 2.94).abs() < 1e-9);
        assert!((u.rear_axle.position - 8.94).abs() < 1e-9);
        assert!((v.wheelbase() - 6.0).abs() < 1e-9);
    }

    #[test]
    fn a_new_wheelbase_moves_only_the_rear_axle() {
        let base = e12();
        let draft = draft_with(&base, &[("u1.wheelbase", 6.5)]);
        // El voladizo trasero ya no cuadra: sobran 0,5 m.
        assert!(build(&base, &draft, &[]).is_err());
        let draft = draft_with(
            &base,
            &[
                ("u1.wheelbase", 6.5),
                ("u1.length", 12.17),
                ("u1.rear_overhang", 2.93),
            ],
        );
        let (v, _) = build(&base, &draft, &[]).unwrap();
        assert!((v.units[0].rear_axle.position - 9.24).abs() < 1e-9);
        assert_eq!(v.units[0].steer_axle, base.units[0].steer_axle);
    }

    #[test]
    fn the_steering_angle_is_typed_in_degrees() {
        let base = e12();
        let (v, changed) = build(&base, &draft_with(&base, &[("max_steer", 40.0)]), &[]).unwrap();
        assert_eq!(names(&changed), ["max_steer"]);
        assert_eq!(v.max_steer, 40f64.to_radians());
        let articulated = articulated();
        let (v, changed) = build(
            &articulated,
            &draft_with(&articulated, &[("max_articulation", 60.0)]),
            &[],
        )
        .unwrap();
        assert_eq!(names(&changed), ["max_articulation"]);
        assert_eq!(v.max_articulation, Some(60f64.to_radians()));
    }

    #[test]
    fn a_unit_after_the_first_is_edited_by_its_own_boxes() {
        let base = articulated();
        let draft = draft_with(
            &base,
            &[
                ("u2.length", 7.0),
                ("u2.rear_overhang", 2.0),
                ("u1.hitch_from_rear_axle", 0.8),
            ],
        );
        let (v, changed) = build(&base, &draft, &[]).unwrap();
        assert_eq!(
            names(&changed),
            [
                "hitch_from_rear_axle",
                "unit2.length",
                "unit2.rear_overhang"
            ]
        );
        assert_eq!(v.units[0].hitch_from_rear_axle, Some(0.8));
        assert_eq!(v.units[1].length, 7.0);
        assert_eq!(v.units[0].length, base.units[0].length);
        assert_eq!(v.units.len(), 2);
    }

    #[test]
    fn measures_that_do_not_add_up_are_refused_with_the_reason() {
        let base = e12();
        let error = build(
            &base,
            &draft_with(&base, &[("u1.rear_overhang", 3.93)]),
            &[],
        )
        .unwrap_err();
        assert!(
            error.contains("voladizo trasero") && error.starts_with("Las medidas no cuadran"),
            "{error}"
        );
        let error = build(&base, &draft_with(&base, &[("u1.width", f64::NAN)]), &[]).unwrap_err();
        assert!(error.contains("Ancho de carrocería (m)"), "{error}");
        let error = build(&base, &draft_with(&base, &[("max_steer", 85.0)]), &[]).unwrap_err();
        assert!(error.contains("ángulo máximo de dirección"), "{error}");
    }

    #[test]
    fn a_reserved_windows_name_is_refused_with_its_reason() {
        let base = e12();
        let mut draft = draft_with(&base, &[]);
        for id in ["nul", "CON", "com1", "Lpt3"] {
            draft.id = id.into();
            let error = build(&base, &draft, &[]).unwrap_err();
            assert!(error.contains("Windows"), "{id}: {error}");
        }
    }

    /// Con diez unidades o más, la unidad 10 se nombra con su número.
    #[test]
    fn unit_ten_keeps_its_number() {
        use steerline_engine::VehicleError;
        let mut base = e12();
        let unit = base.units[0].clone();
        base.units = vec![unit; 11];
        let error = |unit, field| VehicleError::NotPositive {
            unit,
            field,
            value: -1.0,
        };
        let text = crate::engine_text::vehicle_error_in_dialog(&base, &error(10, "length"));
        assert!(text.starts_with("Unidad 10: largo total"), "{text}");
        let text = crate::engine_text::vehicle_error_in_dialog(&base, &error(1, "width"));
        assert!(text.starts_with("Unidad 1: ancho de carrocería"), "{text}");
    }

    /// Cada campo que nombra una fuente de un vehículo incluido es uno que el
    /// cuadro conoce: un nombre completo (`unit2.length`) o la última parte de
    /// alguno (`track`, por todas las vías). Si no, una copia seguiría
    /// atribuyendo a la fuente una medida que el usuario cambió. La planta de
    /// rectángulos (`body`) no está en el cuadro: la copia no la lleva, ni su
    /// fuente (`a_copy_is_the_rectangle_of_its_length_by_its_width`).
    #[test]
    fn every_builtin_source_names_fields_the_dialog_knows() {
        for v in builtin() {
            let all = all_names(&v);
            for s in &v.sources {
                for f in &s.fields {
                    let known = if is_body_plan(f) {
                        true
                    } else if f.contains('.') {
                        all.contains(f)
                    } else {
                        all.iter().any(|n| last(n) == f)
                    };
                    assert!(known, "{}: «{f}» no es un campo del cuadro", v.id);
                }
            }
        }
    }

    /// El cuadro pide las medidas del rectángulo de cada unidad, no su planta
    /// de rectángulos (`Unit::body`): la copia de un vehículo con planta en T
    /// es el rectángulo de su largo por su ancho, más ancho que la T, sin la
    /// fuente de la planta, y ninguna de las fuentes que quedan habla de la
    /// T ni de lo que barre. Sus demás medidas y fuentes quedan.
    #[test]
    fn a_copy_is_the_rectangle_of_its_length_by_its_width() {
        let kalmar = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        assert!(!kalmar.units[0].body.is_empty());
        let claims_body = |s: &Source| s.fields.iter().any(|f| f == "body");
        let claims = |v: &Vehicle| v.sources.iter().filter(|s| claims_body(s)).count();
        assert_eq!(claims(&kalmar), 1);
        for edits in [
            &[][..],
            &[("u1.rear_overhang", 1.5), ("u1.length", 11.519)][..],
        ] {
            let (copy, _) = build(&kalmar, &draft_with(&kalmar, edits), &[]).unwrap();
            assert!(copy.units[0].body.is_empty(), "{edits:?}");
            assert_eq!(claims(&copy), 0, "{edits:?}");
            assert_eq!(copy.units[0].width, 12.192);
            assert_eq!(copy.validate(), Ok(()));
            for source in &copy.sources {
                let text = source.derived.as_deref().unwrap_or_default();
                for word in ["body", "en T", "una T", "8,547"] {
                    assert!(!text.contains(word), "{edits:?}: «{word}» en {text}");
                }
            }
            // Las otras fuentes del Kalmar siguen ahí.
            for source in kalmar.sources.iter().filter(|s| !claims_body(s)) {
                assert!(
                    copy.sources
                        .iter()
                        .any(|c| c.document == source.document && c.locator == source.locator),
                    "{edits:?}: {}",
                    source.locator
                );
            }
        }
    }

    #[test]
    fn a_custom_copy_can_adjust_only_the_steering_equipment_it_inherits() {
        let crane = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-grua-tadano-gr-500exl")
            .unwrap();
        let key = "u1.rear_steering.rear_lock";
        let (custom, changes) = build(&crane, &draft_with(&crane, &[(key, 18.0)]), &[]).unwrap();
        assert_eq!(names(&changes), ["rear_steering.rear_lock"]);
        let source = custom
            .sources
            .iter()
            .find(|s| s.fields.iter().any(|f| f == "rear_steering.front_lock"))
            .unwrap();
        assert!(!source.fields.iter().any(|f| f == "rear_steering.rear_lock"));
        assert_eq!(
            custom.sources.last().unwrap().fields,
            ["rear_steering.rear_lock"]
        );
        assert!(
            matches!(custom.units[0].rear_steering, Some(RearSteering::CounterPhase { rear_lock, enabled: false, .. }) if rear_lock == 18_f64.to_radians())
        );
        assert!(build(&crane, &draft_with(&crane, &[(key, 95.0)]), &[]).is_err());

        let bus = e12();
        assert!(!Draft::of(&bus, &[]).numbers.contains_key(key));
        let mut draft = Draft::of(&bus, &[]);
        draft.numbers.insert(key.into(), 18.0);
        let (ordinary, changes) = build(&bus, &draft, &[]).unwrap();
        assert!(ordinary.units[0].rear_steering.is_none());
        assert!(changes.is_empty());

        let mut rig = articulated();
        rig.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 25_f64.to_radians(),
            angle: 0.0,
        });
        let draft = draft_with(&rig, &[("u2.rear_steering.max_angle", 20.0)]);
        let (mut copy, changes) = build(&rig, &draft, &[]).unwrap();
        assert_eq!(names(&changes), ["unit2.rear_steering.max_angle"]);
        assert!(copy.units[1]
            .set_manual_rear_steer(20_f64.to_radians())
            .is_ok());
        assert!(copy.units[1]
            .set_manual_rear_steer(21_f64.to_radians())
            .is_err());
    }

    /// En una unidad arrastrada, el voladizo delantero se mide desde el
    /// enganche: el cuadro no repite la distancia del enganche al eje como
    /// «del frente al eje», y cambiarla mueve el eje con el enganche.
    #[test]
    fn a_towed_unit_is_edited_from_its_hitch() {
        let base = builtin()
            .into_iter()
            .find(|v| v.id == "redevu-bus-articulado-clase-c")
            .unwrap();
        let keys: Vec<String> = measures(&base).into_iter().map(|(k, _)| k).collect();
        assert!(!keys.contains(&"u2.wheelbase".to_string()), "{keys:?}");
        assert!(keys.contains(&"u2.front_overhang".to_string()));
        let label = label(
            &base,
            Measure::Unit {
                unit: 1,
                field: Field::FrontOverhang,
            },
        );
        assert!(label.contains("enganche"), "{label}");
        // La copia sin cambios es el mismo vehículo, voladizo negativo incluido.
        let (same, changed) = build(&base, &draft_with(&base, &[]), &[]).unwrap();
        assert!(changed.is_empty(), "{changed:?}");
        assert_eq!(same.units, base.units);
        // Un enganche 0,5 m más lejos del eje, con la carrocería 0,5 m más larga
        // por detrás del eje: el eje y la cola se mueven con el enganche.
        let (moved, _) = build(
            &base,
            &draft_with(&base, &[("u2.towed_from_hitch", 4.52), ("u2.length", 6.96)]),
            &[],
        )
        .unwrap();
        let u = &moved.units[1];
        assert!(
            (u.rear_axle.position - (-0.61 + 4.52)).abs() < 1e-9,
            "{u:?}"
        );
        assert!((u.front_overhang + 0.61).abs() < 1e-9, "{u:?}");
    }

    /// Un archivo puede dar a la primera unidad una distancia al enganche, que
    /// no le sirve de nada: su eje delantero sigue yendo con su voladizo.
    #[test]
    fn the_first_unit_is_edited_from_its_front_axle() {
        let mut base = e12();
        base.units[0].towed_from_hitch = Some(0.0);
        assert_eq!(base.validate(), Ok(()));
        let longer = [("u1.front_overhang", 2.84), ("u1.length", 12.27)];
        let (own, _) = build(&base, &draft_with(&base, &longer), &[]).unwrap();
        assert_eq!(own.units[0].steer_axle.as_ref().unwrap().position, 2.84);
        assert!((own.wheelbase() - base.wheelbase()).abs() < 1e-9);
    }

    #[test]
    fn the_new_id_must_be_free_and_usable() {
        let base = e12();
        let taken = taken_ids(&builtin());
        let mut draft = draft_with(&base, &[]);
        for id in ["yutong-e12", "YUTONG-E12", " yutong-e9 "] {
            draft.id = id.into();
            let error = build(&base, &draft, &taken).unwrap_err();
            assert!(error.contains("Ya existe"), "{id}: {error}");
        }
        for id in ["", "con espacio", "ñandú", "a/b", "../x"] {
            draft.id = id.into();
            let error = build(&base, &draft, &taken).unwrap_err();
            assert!(error.contains("no sirve"), "{id:?}: {error}");
        }
        draft.id = "libre".into();
        draft.name = "   ".into();
        assert!(build(&base, &draft, &taken).unwrap_err().contains("nombre"));
        draft.name = " Con nombre ".into();
        assert_eq!(build(&base, &draft, &taken).unwrap().0.name, "Con nombre");
    }

    #[test]
    fn accepting_saves_the_vehicle_and_hands_back_the_library_command() {
        let dir = scratch("accept");
        let base = e12();
        let mut cmd = CustomVehicle::new(base.clone(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let response = submit(
            &def,
            &[
                ("id", DialogValue::Text("e12-largo".into())),
                ("name", DialogValue::Text("E12 largo".into())),
                ("u1.length", DialogValue::Text("12,67".into())),
                ("u1.rear_overhang", DialogValue::Text("3,93".into())),
            ],
        );
        let step = cmd.on_dialog_response(response);
        assert!(
            matches!(&step, CommandStep::Dispatch(line) if line == "STLN LIBRARY e12-largo"),
            "{step:?}"
        );
        let (vehicles, errors) = load_dir_named(&dir);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(vehicles.len(), 1);
        let (_, saved) = &vehicles[0];
        assert_eq!(saved.units[0].length, 12.67);
        assert_eq!(
            saved.sources.last().unwrap().fields,
            ["length", "rear_overhang"]
        );
        assert!(
            cmd.modal_dialog().is_none(),
            "no se vuelve a abrir el cuadro"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelling_saves_nothing() {
        let dir = scratch("cancel");
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        let step = cmd.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(step, CommandStep::Cancel), "{step:?}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Lo escrito que no es un número vuelve tal cual tras el rechazo.
    #[test]
    fn a_refused_attempt_shows_the_text_that_is_not_a_number() {
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), None);
        let def = cmd.modal_dialog().unwrap();
        let step = cmd.on_dialog_response(submit(
            &def,
            &[
                ("name", DialogValue::Text("Bus ancho".into())),
                ("u1.width", DialogValue::Text("ancho".into())),
            ],
        ));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        let again = cmd.modal_dialog().unwrap();
        fn text_of(controls: &[DialogControl], wanted: &str) -> Option<String> {
            controls.iter().find_map(|c| match c {
                DialogControl::Text { id, default, .. } if id == wanted => Some(default.clone()),
                DialogControl::Row { controls, .. } => text_of(controls, wanted),
                _ => None,
            })
        }
        let width = again
            .rows
            .iter()
            .find_map(|r| text_of(&r.controls, "u1.width"));
        assert_eq!(width.as_deref(), Some("ancho"));
        assert!(
            texts(&again).join(" ").contains("no es un número"),
            "{:?}",
            texts(&again)
        );
    }

    #[test]
    fn a_refused_attempt_reopens_the_dialog_with_the_typed_values_and_the_reason() {
        let dir = scratch("refused");
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let step = cmd.on_dialog_response(submit(
            &def,
            &[
                ("id", DialogValue::Text("yutong-e9".into())),
                ("name", DialogValue::Text("E12 ancho".into())),
                ("u1.width", DialogValue::Text("2,4".into())),
            ],
        ));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        let again = cmd.modal_dialog().unwrap();
        assert_eq!(defaults_of(&again, "u1.width"), Some(2.4));
        let all = texts(&again).join("\n");
        assert!(
            all.contains("No se guardó") && all.contains("yutong-e9"),
            "{all}"
        );
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        // Corregido el id, el siguiente intento guarda.
        let ok = cmd.on_dialog_response(submit(
            &again,
            &[("id", DialogValue::Text("e12-ancho".into()))],
        ));
        assert!(matches!(ok, CommandStep::Dispatch(_)), "{ok:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_id_already_in_the_user_folder_is_refused() {
        let dir = scratch("user-collision");
        let mut existing = e12();
        existing.id = "mio".into();
        steerline_engine::library::save_user(&dir, &existing).unwrap();
        let (user, _) = load_dir_named(&dir);
        let mut all = builtin();
        all.extend(user.into_iter().map(|(_, v)| v));
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&all), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let step = cmd.on_dialog_response(submit(
            &def,
            &[
                ("id", DialogValue::Text("MIO".into())),
                ("name", DialogValue::Text("Mío".into())),
            ],
        ));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(texts(&cmd.modal_dialog().unwrap())
            .join(" ")
            .contains("Ya existe"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_the_library_rejected_is_not_overwritten() {
        let dir = scratch("rejected-file");
        fs::write(dir.join("mi-bus.toml"), "esto no es un vehículo").unwrap();
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let step =
            cmd.on_dialog_response(submit(&def, &[("id", DialogValue::Text("mi-bus".into()))]));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert_eq!(
            fs::read_to_string(dir.join("mi-bus.toml")).unwrap(),
            "esto no es un vehículo"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_user_folder_nothing_is_saved_and_the_user_is_told() {
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), None);
        let def = cmd.modal_dialog().unwrap();
        let step = cmd.on_dialog_response(submit(
            &def,
            &[("name", DialogValue::Text("Yutong E12".into()))],
        ));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(texts(&cmd.modal_dialog().unwrap())
            .join(" ")
            .contains("carpeta"));
    }

    /// Las medidas se escriben en casillas de texto: con coma o con punto
    /// decimal se leen igual; lo que no es un número se rechaza con el
    /// rótulo de su casilla.
    #[test]
    fn a_response_with_the_wrong_kind_of_value_is_an_error_not_a_panic() {
        let base = e12();
        for (typed, want) in [("12", 12.0), ("12,5", 12.5), (" 12.25 ", 12.25)] {
            let values =
                HashMap::from([("u1.length".to_string(), DialogValue::Text(typed.into()))]);
            let draft = read_response(&base, &values, &[]).unwrap();
            assert_eq!(draft.numbers["u1.length"], want, "{typed}");
        }
        for wrong in [DialogValue::Text("largo".into()), DialogValue::Bool(true)] {
            let values = HashMap::from([("u1.length".to_string(), wrong)]);
            let error = read_response(&base, &values, &[]).unwrap_err();
            assert!(error.contains("«Largo total (m)»"), "{error}");
            assert!(!error.contains("u1."), "{error}");
        }
        let values = HashMap::from([("id".to_string(), DialogValue::Bool(true))]);
        assert!(read_response(&base, &values, &[]).is_err());
        // Una casilla ausente conserva el valor de la base.
        let draft = read_response(&base, &HashMap::new(), &[]).unwrap();
        assert_eq!(draft, Draft::of(&base, &[]));
    }

    #[test]
    fn refusals_speak_in_the_dialog_labels_not_in_internal_names() {
        let rigid = e12();
        let art = articulated();
        let cases: Vec<(&Vehicle, &str, f64, &str)> = vec![
            (&rigid, "u1.rear_overhang", 3.93, "voladizo trasero"),
            (&rigid, "u1.width", f64::NAN, "Ancho de carrocería (m)"),
            (&rigid, "u1.width", -1.0, "ancho"),
            (&rigid, "u1.steer_axle.track", -0.5, "eje delantero"),
            (&rigid, "u1.rear_axle.tyre_width", 0.0, "eje trasero"),
            (
                &rigid,
                "u1.corner_chamfer",
                f64::INFINITY,
                "Redondeo / corte de esquinas (m)",
            ),
            (&rigid, "max_steer", 85.0, "ángulo máximo de dirección"),
            (&rigid, "u1.wheelbase", 0.0, "distancia entre ejes"),
            (
                &art,
                "u1.hitch_from_rear_axle",
                f64::NAN,
                "Enganche tras el eje trasero (m)",
            ),
            (&art, "u2.towed_from_hitch", 0.0, "Del enganche al eje"),
            (
                &art,
                "u2.width",
                f64::NAN,
                "Unidad 2: Ancho de carrocería (m)",
            ),
            (&art, "u2.rear_overhang", 3.0, "Unidad 2"),
            (
                &art,
                "max_articulation",
                f64::NAN,
                "Ángulo máximo de articulación",
            ),
        ];
        for (base, key, value, expected) in cases {
            let error = build(base, &draft_with(base, &[(key, value)]), &[]).unwrap_err();
            assert!(
                error.to_lowercase().contains(&expected.to_lowercase()),
                "{key}: {error}"
            );
            assert!(!error.contains('_'), "{key}: {error}");
            for internal in [
                "u1.",
                "u2.",
                "unit ",
                "unit2",
                "steer_axle",
                "rear_axle",
                "Some(",
                "None",
            ] {
                assert!(!error.contains(internal), "{key}: {error}");
            }
        }
    }

    #[test]
    fn the_dialog_has_no_explanatory_text() {
        let base = e12();
        let all = texts(&dialog(&base, &Draft::of(&base, &[]), None)).join("\n");
        assert!(!all.contains("Escriba los decimales"), "{all}");
        assert!(!all.contains("Vehículo de base"), "{all}");
    }

    #[test]
    fn saving_writes_the_file_and_selects_the_vehicle_without_messages() {
        let dir = scratch("notes");
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        // Un número con coma el cuadro del host no lo entiende y deja el valor
        // de la base: ese campo no debe cambiar.
        let step = cmd.on_dialog_response(submit(
            &def,
            &[
                ("name", DialogValue::Text("Yutong E12".into())),
                ("u1.length", DialogValue::Text("12,67".into())),
                ("u1.rear_overhang", DialogValue::Text("3,93".into())),
            ],
        ));
        let CommandStep::Dispatch(line) = step else {
            panic!("{step:?}");
        };
        assert_eq!(line, "STLN LIBRARY propio-yutong-e12");
        assert!(dir.join("propio-yutong-e12.toml").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_refused_attempt_saves_nothing() {
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), None);
        let def = cmd.modal_dialog().unwrap();
        let step = cmd.on_dialog_response(submit(&def, &[]));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(cmd.modal_dialog().is_some(), "el cuadro sigue abierto");
    }

    fn sources_claiming<'a>(v: &'a Vehicle, field: &str) -> Vec<&'a Source> {
        v.sources
            .iter()
            .filter(|s| s.fields.iter().any(|f| f == field))
            .collect()
    }

    #[test]
    fn changing_only_the_rear_track_keeps_the_front_track_sourced() {
        let base = e12();
        assert!(
            base.sources
                .iter()
                .any(|s| s.fields.iter().any(|f| f == "track")),
            "el E12 respalda la vía con el nombre «track»"
        );
        let draft = draft_with(&base, &[("u1.rear_axle.track", 1.9)]);
        let (v, changed) = build(&base, &draft, &[]).unwrap();
        assert_eq!(names(&changed), ["rear_axle.track"]);
        let front = sources_claiming(&v, "steer_axle.track");
        assert_eq!(front.len(), 1, "{:?}", v.sources);
        assert_ne!(front[0].variant, Variant::Standard);
        assert!(!front[0].document.starts_with("Vehículo propio"));
        let rear = sources_claiming(&v, "rear_axle.track");
        assert_eq!(rear.len(), 1);
        assert_eq!(
            rear[0].document,
            "Vehículo propio de Yutong E12 (ZK6128BEVG)"
        );
        // Nadie más respalda la vía trasera ni el nombre general «track».
        assert!(sources_claiming(&v, "track").is_empty());
        // Lo que no se tocó sigue con su fuente.
        // El E12 respalda cada neumático por eje (el trasero es doble).
        for tyre in ["steer_axle.tyre_width", "rear_axle.tyre_width"] {
            assert!(!sources_claiming(&v, tyre).is_empty(), "{tyre}");
        }
        assert!(!sources_claiming(&v, "width").is_empty());
    }

    #[test]
    fn a_change_in_unit_two_does_not_strip_unit_one() {
        let mut base = articulated();
        base.sources = vec![Source {
            document: "ficha".into(),
            locator: "p. 1".into(),
            variant: Variant::Chile,
            fields: vec!["length".into(), "width".into()],
            derived: None,
        }];
        let draft = draft_with(&base, &[("u2.length", 7.0), ("u2.rear_overhang", 2.0)]);
        let (v, changed) = build(&base, &draft, &[]).unwrap();
        assert_eq!(names(&changed), ["unit2.length", "unit2.rear_overhang"]);
        let kept = &v.sources[0];
        assert_eq!(kept.document, "ficha");
        assert!(kept.fields.contains(&"length".to_string()), "{kept:?}");
        assert!(kept.fields.contains(&"width".to_string()), "{kept:?}");
        assert!(
            !kept.fields.contains(&"unit2.length".to_string()),
            "{kept:?}"
        );
        assert_eq!(
            v.sources.last().unwrap().fields,
            ["unit2.length", "unit2.rear_overhang"]
        );
    }

    #[test]
    fn a_copy_of_a_copy_never_inherits_a_claim_on_a_changed_field() {
        let base = e12();
        let (first, _) = build(
            &base,
            &draft_with(&base, &[("u1.rear_axle.track", 1.9)]),
            &[],
        )
        .unwrap();
        // La copia tiene un respaldo con nombre completo y su fuente propia.
        assert_eq!(sources_claiming(&first, "steer_axle.track").len(), 1);
        assert_eq!(sources_claiming(&first, "rear_axle.track").len(), 1);
        // Segunda generación: se cambian dos campos con nombre completo.
        let mut draft = draft_with(
            &first,
            &[("u1.steer_axle.track", 2.2), ("u1.rear_axle.track", 1.95)],
        );
        draft.id = "tercero".into();
        let (second, changed) = build(&first, &draft, &[]).unwrap();
        assert_eq!(names(&changed), ["steer_axle.track", "rear_axle.track"]);
        for field in ["steer_axle.track", "rear_axle.track"] {
            let claims = sources_claiming(&second, field);
            assert_eq!(claims.len(), 1, "{field}: {:?}", second.sources);
            assert_eq!(claims[0].document, "Vehículo propio de Mi bus", "{field}");
        }
        // La fuente propia de la primera copia solo respaldaba la vía trasera,
        // que ya cambió otra vez: desaparece en vez de quedar vacía.
        assert!(!second
            .sources
            .iter()
            .any(|s| s.document == "Vehículo propio de Yutong E12 (ZK6128BEVG)"));
        // Lo que ninguna copia tocó conserva su fuente original.
        for tyre in ["steer_axle.tyre_width", "rear_axle.tyre_width"] {
            assert!(!sources_claiming(&second, tyre).is_empty(), "{tyre}");
        }
    }

    #[test]
    fn a_copy_of_a_copy_keeps_unit_qualified_claims_honest() {
        let base = articulated();
        let (first, _) = build(
            &base,
            &draft_with(&base, &[("u2.length", 7.0), ("u2.rear_overhang", 2.0)]),
            &[],
        )
        .unwrap();
        assert_eq!(sources_claiming(&first, "unit2.length").len(), 1);
        let mut draft = draft_with(&first, &[("u2.length", 8.0), ("u2.rear_overhang", 3.0)]);
        draft.id = "tercero".into();
        let (second, _) = build(&first, &draft, &[]).unwrap();
        let claims = sources_claiming(&second, "unit2.length");
        assert_eq!(claims.len(), 1, "{:?}", second.sources);
        assert_eq!(claims[0].document, "Vehículo propio de Mi bus");
        // La unidad 1 conserva su respaldo.
        assert!(!sources_claiming(&second, "length").is_empty());
    }

    #[test]
    fn the_dialog_shows_short_numbers() {
        for base in builtin().into_iter().chain([articulated()]) {
            let draft = Draft::of(&base, &[]);
            for (key, x) in &draft.numbers {
                assert!(format!("{x}").len() <= 9, "{} {key}: {x}", base.id);
            }
        }
        let steer = Draft::of(&e12(), &[]).numbers["max_steer"];
        assert_eq!(
            steer,
            (e12().max_steer.to_degrees() * 1000.0).round() / 1000.0
        );
    }

    #[test]
    fn an_untouched_steering_angle_saves_back_the_exact_radians() {
        for base in builtin() {
            let (v, changed) = build(&base, &draft_with(&base, &[]), &[]).unwrap();
            assert!(changed.is_empty(), "{changed:?}");
            assert_eq!(v.max_steer.to_bits(), base.max_steer.to_bits());
            // Las mismas unidades, salvo la planta de rectángulos, que la
            // copia no lleva (`a_copy_is_the_rectangle_of_its_length_by_its_width`).
            let mut units = base.units.clone();
            for unit in &mut units {
                unit.body.clear();
            }
            assert_eq!(v.units, units);
        }
        // Lo mismo por el camino del cuadro: lo que se muestra vuelve igual.
        let base = e12();
        let dir = scratch("angle");
        let mut cmd = CustomVehicle::new(base.clone(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let named = [("name", DialogValue::Text("Yutong E12".into()))];
        assert!(matches!(
            cmd.on_dialog_response(submit(&def, &named)),
            CommandStep::Dispatch(_)
        ));
        let (saved, _) = load_dir_named(&dir);
        assert_eq!(saved[0].1.max_steer.to_bits(), base.max_steer.to_bits());
        // Un valor distinto del mostrado sí es un cambio.
        let shown = Draft::of(&base, &[]).numbers["max_steer"];
        let (v, changed) = build(
            &base,
            &draft_with(&base, &[("max_steer", shown + 0.01)]),
            &[],
        )
        .unwrap();
        assert_eq!(names(&changed), ["max_steer"]);
        assert_eq!(v.max_steer, (shown + 0.01).to_radians());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn escape_and_stray_input_do_not_save() {
        let dir = scratch("stray");
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        assert!(matches!(cmd.on_point([0.0; 3]), CommandStep::NeedPoint));
        assert!(matches!(cmd.on_enter(), CommandStep::Cancel));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Los ids de las casillas de elección del cuadro.
    fn choices(def: &DialogDef) -> Vec<String> {
        fn collect(controls: &[DialogControl], out: &mut Vec<String>) {
            for c in controls {
                match c {
                    DialogControl::Choice { id, .. } => out.push(id.clone()),
                    DialogControl::Row { controls, .. }
                    | DialogControl::Column { controls, .. } => collect(controls, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        for row in &def.rows {
            collect(&row.controls, &mut out);
        }
        out
    }

    #[test]
    fn the_dialog_asks_no_category() {
        let cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), None);
        let def = cmd.modal_dialog().unwrap();
        assert!(choices(&def).is_empty(), "{:?}", choices(&def));
        assert!(!texts(&def).join(" ").contains("Categoría"));
    }

    #[test]
    fn an_empty_name_is_refused_and_the_dialog_opens_again() {
        let dir = scratch("empty-name");
        let mut cmd = CustomVehicle::new(e12(), taken_ids(&builtin()), Some(dir.clone()));
        let def = cmd.modal_dialog().unwrap();
        let step =
            cmd.on_dialog_response(submit(&def, &[("name", DialogValue::Text("  ".into()))]));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        let again = cmd.modal_dialog().unwrap();
        assert!(
            texts(&again).join(" ").contains("Escriba un nombre"),
            "{:?}",
            texts(&again)
        );
        assert_eq!(fs::read_dir(&dir).map_or(0, |d| d.count()), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Una copia de un camión maderero cambia el enganche de la lanza
    /// telescópica de su remolque en su casilla; uno que casi no deja lanza
    /// hasta los ejes que guía se rechaza.
    #[test]
    fn a_logging_truck_copy_edits_the_hitch_of_its_reach() {
        let logger = vehicle("ca-bc-tracto-maderero");
        let key = "u3.rear_steering.hitch";
        assert_eq!(Draft::of(&logger, &[]).numbers[key], 4.85);
        let (custom, changes) = build(&logger, &draft_with(&logger, &[(key, 5.2)]), &[]).unwrap();
        assert_eq!(names(&changes), ["unit3.rear_steering.hitch"]);
        assert_eq!(
            custom.units[2].rear_steering,
            Some(RearSteering::Reach { hitch: 5.2 })
        );
        let beyond = [(key, 10.4)];
        let err = build(&logger, &draft_with(&logger, &beyond), &[]).unwrap_err();
        assert!(
            err.contains("enganche de la lanza") && err.contains("0,5 m"),
            "{err}"
        );
    }

    /// Los troncos no piden vías ni neumáticos ni un enganche detrás de su
    /// soporte, y un remolque con todos sus ejes bajo el suyo no pide la
    /// distancia hasta ellos: serían siempre 0. Los rótulos nombran los
    /// soportes, y los títulos solo hablan de grados si hay una casilla en
    /// grados.
    #[test]
    fn the_logs_ask_for_their_bunks_and_not_for_wheels() {
        let asked = |id: &str, unit: usize| -> Vec<String> {
            let prefix = format!("u{unit}.");
            measures(&vehicle(id))
                .into_iter()
                .filter_map(|(key, _)| key.strip_prefix(&prefix).map(str::to_string))
                .collect()
        };
        let logs = [
            "length",
            "width",
            "height",
            "front_overhang",
            "rear_overhang",
            "corner_chamfer",
            "rear_steering.hitch",
            "towed_from_hitch",
        ];
        assert_eq!(asked("ca-bc-tracto-maderero", 3), logs);
        assert_eq!(asked("ca-bc-camion-maderero", 2), logs);
        let pole = asked("ca-bc-tracto-maderero", 4);
        assert!(!pole.contains(&"towed_from_hitch".to_string()), "{pole:?}");
        let trailer = asked("ca-bc-camion-maderero", 3);
        for key in ["steer_axle.position", "towed_from_hitch"] {
            assert!(trailer.contains(&key.to_string()), "{trailer:?}");
        }
        let logger = vehicle("ca-bc-tracto-maderero");
        let bunks = Measure::Unit {
            unit: 2,
            field: Field::Towed,
        };
        assert_eq!(
            label(&logger, bunks),
            "Unidad 3: Entre los dos soportes de la carga (m)"
        );
        let def = dialog(&logger, &Draft::of(&logger, &[]), None);
        let titles: Vec<&str> = def
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(titles.contains(&"Unidad 3 (metros)"), "{titles:?}");
    }

    /// En el remolque de unos troncos, el voladizo delantero llega al soporte:
    /// cambiarlo no mueve el eje delantero, que tiene su casilla.
    #[test]
    fn the_front_axle_of_a_log_trailer_has_its_own_field() {
        let logger = vehicle("ca-bc-camion-maderero");
        let longer = [
            ("u3.length", 7.77),
            ("u3.front_overhang", 3.98),
            ("u3.steer_axle.position", 0.6),
        ];
        let (custom, changes) = build(&logger, &draft_with(&logger, &longer), &[]).unwrap();
        assert_eq!(
            names(&changes),
            [
                "unit3.length",
                "unit3.front_overhang",
                "unit3.steer_axle.position"
            ]
        );
        let trailer = &custom.units[2];
        assert_eq!(trailer.steer_axle.as_ref().unwrap().position, 0.6);
        assert!((trailer.rear_axle.position - 5.35).abs() < 1e-9);
        let (custom, _) = build(&logger, &draft_with(&logger, &longer[..2]), &[]).unwrap();
        let axle = custom.units[2].steer_axle.as_ref().unwrap();
        assert_eq!(axle.position, 0.5);
    }

    /// Una copia del bus danés de 25 m cambia cuánto gira su último eje con la
    /// articulación.
    #[test]
    fn a_copy_edits_how_much_the_last_axle_steers_with_the_articulation() {
        let bus = vehicle("dk-vr-bus-biarticulado");
        let key = "u3.rear_steering.ratio";
        assert_eq!(Draft::of(&bus, &[]).numbers[key], 0.92);
        let (custom, changes) = build(&bus, &draft_with(&bus, &[(key, 0.5)]), &[]).unwrap();
        assert_eq!(names(&changes), ["unit3.rear_steering.ratio"]);
        assert_eq!(
            custom.units[2].rear_steering,
            Some(RearSteering::ByArticulation { ratio: 0.5 })
        );
        for ratio in [0.0, 2.5] {
            let err = build(&bus, &draft_with(&bus, &[(key, ratio)]), &[]).unwrap_err();
            assert!(err.contains("giro respecto de la articulación"), "{err}");
        }
    }

    fn vehicle(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    fn grader() -> Vehicle {
        builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap()
    }

    /// Una copia de la motoniveladora cambia la unión de su articulación y el
    /// tope de su bastidor en sus casillas; un tope que deja la marcha del eje
    /// delantero de través se rechaza.
    #[test]
    fn a_grader_copy_edits_its_joint_and_its_frame_articulation() {
        let grader = grader();
        let draft = Draft::of(&grader, &[]);
        assert_eq!(draft.numbers["u1.rear_steering.joint"], 5.292);
        assert_eq!(draft.numbers["u1.rear_steering.max_articulation"], 20.0);
        let keys: Vec<String> = measures(&grader).into_iter().map(|(k, _)| k).collect();
        assert!(!keys.iter().any(|k| k.contains("front_lock")), "{keys:?}");
        assert!(!keys.contains(&"max_articulation".to_string()), "{keys:?}");
        let edits = [
            ("u1.rear_steering.joint", 5.0),
            ("u1.rear_steering.max_articulation", 18.0),
        ];
        let (custom, changes) = build(&grader, &draft_with(&grader, &edits), &[]).unwrap();
        assert_eq!(
            names(&changes),
            ["rear_steering.joint", "rear_steering.max_articulation"]
        );
        assert_eq!(
            custom.units[0].rear_steering,
            Some(RearSteering::ArticulatedFrontSteer {
                joint: 5.0,
                max_articulation: 18_f64.to_radians(),
            })
        );
        let wide = [("u1.rear_steering.max_articulation", 40.0)];
        let err = build(&grader, &draft_with(&grader, &wide), &[]).unwrap_err();
        assert!(
            err.contains("ángulo máximo de articulación debe estar entre 0° y"),
            "{err}"
        );
        let labels = |def: &DialogDef| -> Vec<String> {
            fn all(controls: &[DialogControl], out: &mut Vec<String>) {
                for c in controls {
                    match c {
                        DialogControl::Number { label, .. } | DialogControl::Text { label, .. } => {
                            out.push(label.clone())
                        }
                        DialogControl::Row { controls, .. } => all(controls, out),
                        _ => {}
                    }
                }
            }
            let mut out = Vec::new();
            for row in &def.rows {
                all(&row.controls, &mut out);
            }
            out
        };
        let titles = labels(&dialog(&grader, &draft, None));
        for label in [
            "Unión de la articulación, detrás del eje delantero (m):",
            "Tope de la articulación del bastidor (°):",
            "Ángulo máximo de las ruedas delanteras en su bastidor (°):",
        ] {
            assert!(titles.iter().any(|t| t == label), "{label}: {titles:?}");
        }
        let english = crate::i18n::speaking(crate::i18n::Language::English, || {
            labels(&dialog(&grader, &draft, None))
        });
        for label in [
            "Frame articulation lock (°):",
            "Maximum front wheel angle on its frame (°):",
        ] {
            assert!(english.iter().any(|t| t == label), "{label}: {english:?}");
        }
    }

    use crate::i18n::{speaking, Language};

    /// Una copia hecha con el cuadro: su id, el idioma de Steerline al
    /// hacerla y lo que se escribe en sus casillas.
    type CopyMade<'a> = (&'a str, Language, &'a [(&'a str, String)]);

    /// Copias hechas con el cuadro, cada una de la anterior.
    fn copies(base: &Vehicle, edits: &[CopyMade]) -> Vec<Vehicle> {
        let mut taken = taken_ids(&builtin());
        let mut base = base.clone();
        let mut made = Vec::new();
        for (id, language, typed) in edits {
            let mut values = HashMap::from([
                ("id".to_string(), DialogValue::Text((*id).into())),
                ("name".to_string(), DialogValue::Text((*id).into())),
            ]);
            for (key, text) in *typed {
                values.insert((*key).to_string(), DialogValue::Text(text.clone()));
            }
            let copy = speaking(*language, || {
                let draft = read_response(&base, &values, &taken).unwrap();
                build(&base, &draft, &taken).unwrap().0
            });
            taken.push(copy.id.clone());
            base = copy.clone();
            made.push(copy);
        }
        made
    }

    fn library(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    /// La copia de una copia nombra también el vehículo de la biblioteca del
    /// que sale, en el idioma de esa copia. Así el tiempo de tope a tope del
    /// fabricante pasa por toda la cadena, aunque cada copia cambie la misma
    /// medida que la anterior y quite su fuente.
    #[test]
    fn a_copy_of_a_copy_names_the_library_vehicle_it_comes_from() {
        use steerline_engine::lock_to_lock::{for_vehicle, Basis};
        let width = |w: &str| [("u1.width", w.to_string())];
        let made = copies(
            &library("ficha-dumper-cat-745"),
            &[
                ("volquete-ancho", Language::Spanish, &width("3,9")),
                ("volquete-mas-ancho", Language::English, &width("4.0")),
                ("volquete-ancho-3", Language::Spanish, &width("4,1")),
            ],
        );
        for v in &made {
            let t = for_vehicle(v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
            assert_eq!((t.seconds, t.basis), (4.8, Basis::Maker), "{}", v.id);
        }
        // Las fuentes de copia que quedan en cada una: cada copia quita la de
        // la anterior, porque cambia la misma medida.
        let locators: Vec<Vec<&str>> = made
            .iter()
            .map(|v| {
                v.sources
                    .iter()
                    .map(|s| s.locator.as_str())
                    .filter(|l| l.starts_with("copia de") || l.starts_with("copy of"))
                    .collect()
            })
            .collect();
        assert_eq!(
            locators,
            [
                vec!["copia de «ficha-dumper-cat-745» con medidas cambiadas por el usuario"],
                vec!["copy of \"volquete-ancho\" (from \"ficha-dumper-cat-745\") with dimensions changed by the user"],
                vec!["copia de «volquete-mas-ancho» (de «ficha-dumper-cat-745») con medidas cambiadas por el usuario"],
            ]
        );
    }

    /// El valor de una clase se juzga por el tipo y el largo de la copia, no
    /// por los del vehículo del que sale: un Yaris alargado a 5,2 m ya no es
    /// un auto de las láminas, y un camión corto alargado a 9 m es un camión
    /// de ellas.
    #[test]
    fn a_copy_takes_a_class_value_by_its_own_length() {
        use steerline_engine::lock_to_lock::{for_vehicle, Basis};
        let longer = |base: &Vehicle, length: f64| {
            let unit = &base.units[0];
            let rear = unit.rear_overhang + length - unit.length;
            [
                ("u1.length", length.to_string()),
                ("u1.rear_overhang", rear.to_string()),
            ]
        };
        let yaris = library("ficha-automovil-toyota-yaris-2022");
        let hino = library("ficha-camion-hino-300-717-tolva");
        assert!(for_vehicle(&yaris).is_some());
        assert_eq!(for_vehicle(&hino), None);
        let long_yaris = copies(
            &yaris,
            &[("yaris-largo", Language::English, &longer(&yaris, 5.2))],
        );
        assert_eq!(long_yaris[0].units[0].length, 5.2);
        assert_eq!(for_vehicle(&long_yaris[0]), None);
        let made = copies(
            &hino,
            &[
                ("hino-igual", Language::Spanish, &[]),
                ("hino-largo", Language::English, &longer(&hino, 9.0)),
            ],
        );
        assert_eq!(for_vehicle(&made[0]), None);
        let t = for_vehicle(&made[1]).expect("el de los camiones");
        assert_eq!((t.seconds, t.basis), (6.0, Basis::Class));
    }
}
