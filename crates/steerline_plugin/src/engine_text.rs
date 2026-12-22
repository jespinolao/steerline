//! Los avisos del motor en el idioma de Steerline. El motor dice qué pasa
//! con un tipo (`VehicleError`, `RearSteeringError`, `FileError`,
//! `SaveError`), sin idioma; el complemento lo redacta con sus catálogos.
//!
//! Un aviso nombra los campos de dos maneras: el de un archivo de vehículo
//! con su rótulo y su clave, «voladizo trasero (rear_overhang)», para
//! encontrarla en el archivo; el del cuadro «Crear vehículo», solo con el
//! rótulo, y la unidad solo si el vehículo tiene varias.

use steerline_engine::library::{FileError, FileProblem, IoProblem, SaveError, TomlProblem};
use steerline_engine::{BodyError, RearSteeringError, Vehicle, VehicleError, MIN_REACH};

/// Cómo se nombran los campos y las unidades.
#[derive(Clone, Copy)]
enum Style {
    /// Un archivo de vehículo: «unidad 2: voladizo trasero (rear_overhang)».
    Files,
    /// El cuadro «Crear vehículo» de un vehículo de `units` unidades:
    /// «Unidad 2: voladizo trasero», sin unidad si es una sola.
    Dialog { units: usize },
}

/// El rótulo del campo `key` de los archivos de vehículo, si se conoce.
fn label(key: &str) -> Option<String> {
    Some(match key {
        "height.metres" => tr!("field", "height-metres"),
        "height.document" => tr!("field", "height-document"),
        "height.locator" => tr!("field", "height-locator"),
        "height.derived" => tr!("field", "height-derived"),
        "steer_axle.position" => tr!("field", "steer-axle-position"),
        "rear_axle.position" => tr!("field", "rear-axle-position"),
        "steer_axle.tyre_width" => tr!("field", "steer-axle-tyre"),
        "rear_axle.tyre_width" => tr!("field", "rear-axle-tyre"),
        "steer_axle.track" => tr!("field", "steer-axle-track"),
        "rear_axle.track" => tr!("field", "rear-axle-track"),
        "tyre_width" => tr!("field", "tyre-width"),
        "track" => tr!("field", "track"),
        "position" => tr!("field", "position"),
        "hitch_from_rear_axle" => tr!("field", "hitch"),
        "towed_from_hitch" => tr!("field", "towed"),
        "front_overhang" => tr!("field", "front-overhang"),
        "rear_overhang" => tr!("field", "rear-overhang"),
        "corner_chamfer" => tr!("field", "corner-chamfer"),
        "max_articulation" => tr!("field", "max-articulation"),
        "max_steer" => tr!("field", "max-steer"),
        "rear_steering" => tr!("field", "rear-steering"),
        "front_lock" => tr!("field", "front-lock"),
        "rear_lock" => tr!("field", "rear-lock"),
        "max_angle" => tr!("field", "max-angle"),
        "joint" => tr!("field", "joint"),
        "hitch" => tr!("field", "reach-hitch"),
        "ratio" => tr!("field", "articulation-ratio"),
        "steer_axle" => tr!("field", "steer-axle"),
        "rear_axle" => tr!("field", "rear-axle"),
        "wheelbase" => tr!("field", "wheelbase"),
        "length" => tr!("field", "length"),
        "width" => tr!("field", "width"),
        "body" => tr!("field", "body"),
        _ => return None,
    })
}

impl Style {
    /// El campo `key` nombrado en este estilo; uno que no se conoce, por su
    /// clave.
    fn field(self, key: &str) -> String {
        match (self, label(key)) {
            (Style::Files, Some(label)) => format!("{label} ({key})"),
            (Style::Dialog { .. }, Some(label)) => label,
            (_, None) => key.to_string(),
        }
    }

    /// `body`, un aviso de la unidad `unit` (desde 1), con la unidad delante.
    fn of_unit(self, unit: usize, body: String) -> String {
        match self {
            Style::Files => format!("{} {body}", tr!("engine", "unit-in-file", unit = unit)),
            Style::Dialog { units } if units > 1 => {
                format!("{} {body}", tr!("custom", "unit-prefix", unit = unit))
            }
            Style::Dialog { .. } => body,
        }
    }
}

/// `x` para un aviso, con el separador decimal del idioma; uno que no es
/// finito se dice con palabras.
fn number(x: f64) -> String {
    if x.is_nan() {
        tr!("engine", "not-a-number")
    } else if x.is_infinite() && x > 0.0 {
        tr!("engine", "infinity")
    } else if x.is_infinite() {
        tr!("engine", "minus-infinity")
    } else if x == 0.0 {
        "0".to_string()
    } else {
        crate::i18n::shortest(x)
    }
}

/// Un ángulo en radianes para un aviso, en grados con dos decimales.
fn degrees(x: f64) -> String {
    if x.is_finite() {
        format!("{}°", crate::i18n::fixed(x.to_degrees(), 2))
    } else {
        number(x)
    }
}

/// Lo que trae una medida opcional: «falta» o «vale x».
fn given(value: Option<f64>) -> String {
    match value {
        None => tr!("engine", "missing"),
        Some(x) => tr!("engine", "is", value = number(x)),
    }
}

fn rear_steering_in(style: Style, error: &RearSteeringError) -> String {
    use RearSteeringError as E;
    match error {
        E::RearOnlyNeedsRigid => tr!("engine", "rear-only-needs-rigid"),
        E::SkidSteerNeedsRigid => tr!("engine", "skid-steer-needs-rigid"),
        E::ArticulationNeedsOneBody => tr!("engine", "articulation-needs-one-body"),
        E::CounterPhaseNeedsRigid => tr!("engine", "counter-phase-needs-rigid"),
        E::FrontLockRange => tr!(
            "engine",
            "front-lock-range",
            field = style.field("front_lock")
        ),
        E::RearLockRange => tr!(
            "engine",
            "rear-lock-range",
            field = style.field("rear_lock")
        ),
        E::LockRatio => tr!("engine", "lock-ratio"),
        E::ArticulationRange { limit } => tr!(
            "engine",
            "articulation-range",
            field = style.field("max_articulation"),
            limit = degrees(*limit)
        ),
        E::ManualNeedsTowedUnit => tr!("engine", "manual-needs-towed-unit"),
        E::MaxAngleRange => tr!(
            "engine",
            "max-angle-range",
            field = style.field("max_angle")
        ),
        E::AngleOverLimit { angle, limit } => tr!(
            "engine",
            "angle-over-limit",
            angle = degrees(*angle),
            limit = degrees(*limit)
        ),
        E::ArticulationSteerNeedsTowedUnit => {
            tr!("engine", "articulation-steer-needs-towed-unit")
        }
        E::ArticulationSteerRange => tr!(
            "engine",
            "articulation-steer-range",
            field = style.field("ratio")
        ),
        E::ReachNeedsTrailer => tr!("engine", "reach-needs-trailer"),
        E::ReachRange => tr!(
            "engine",
            "reach-range",
            field = style.field("hitch"),
            reach = number(MIN_REACH)
        ),
        E::ReachBunk => tr!(
            "engine",
            "reach-bunk",
            hitch = style.field("hitch_from_rear_axle"),
            towed = style.field("towed_from_hitch"),
            axle = style.field("steer_axle")
        ),
        E::ReachTrailerSteering => tr!("engine", "reach-trailer-steering"),
        E::NoCounterPhase => tr!("engine", "no-counter-phase"),
        E::NoManual => tr!("engine", "no-manual"),
    }
}

/// `x` metros, sin los restos de redondeo de una suma (al micrómetro).
fn metres(x: f64) -> String {
    number(if x.is_finite() {
        (x * 1e6).round() / 1e6
    } else {
        x
    })
}

fn body_in(style: Style, error: &BodyError) -> String {
    match *error {
        BodyError::Part {
            part,
            from,
            to,
            width,
        } => tr!(
            "engine",
            "body-part",
            part = part,
            from = number(from),
            to = number(to),
            width = number(width)
        ),
        BodyError::Gap { at } => tr!("engine", "body-gap", at = metres(at)),
        BodyError::Width { widest, width } => tr!(
            "engine",
            "body-width",
            widest = number(widest),
            width_field = style.field("width"),
            width = number(width)
        ),
        BodyError::Chamfer => tr!(
            "engine",
            "body-chamfer",
            chamfer = style.field("corner_chamfer")
        ),
        BodyError::Wheels {
            axle,
            width,
            wheels,
        } => tr!(
            "engine",
            "body-wheels",
            axle = style.field(axle),
            width = metres(width),
            wheels = metres(wheels)
        ),
    }
}

fn vehicle_in(style: Style, error: &VehicleError) -> String {
    use VehicleError as E;
    let field = |key: &str| style.field(key);
    match error {
        E::NoUnits => tr!("engine", "no-units"),
        E::MaxSteer { value } => tr!(
            "engine",
            "max-steer",
            field = field("max_steer"),
            value = degrees(*value)
        ),
        E::MaxArticulation { value } => tr!(
            "engine",
            "max-articulation",
            field = field("max_articulation"),
            value = number(*value)
        ),
        E::RearSteering { unit, error } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "rear-steering",
                field = field("rear_steering"),
                error = rear_steering_in(style, error)
            ),
        ),
        E::NotFinite {
            unit,
            field: key,
            value,
        } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "not-finite",
                field = field(key),
                value = number(*value)
            ),
        ),
        E::NotPositive {
            unit,
            field: key,
            value,
        } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "not-positive",
                field = field(key),
                value = number(*value)
            ),
        ),
        E::Negative {
            unit,
            field: key,
            value,
        } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "negative",
                field = field(key),
                value = number(*value)
            ),
        ),
        E::Height { unit, value } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "height",
                field = field("height.metres"),
                value = number(*value)
            ),
        ),
        E::HeightSource { unit } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "height-source",
                document = field("height.document"),
                locator = field("height.locator")
            ),
        ),
        E::HeightRule { unit } => style.of_unit(
            *unit,
            tr!("engine", "height-rule", rule = field("height.derived")),
        ),
        E::MissingSteerAxle => style.of_unit(
            1,
            tr!("engine", "missing-steer-axle", field = field("steer_axle")),
        ),
        E::SteerAxleAtFront {
            position,
            front_overhang,
        } => style.of_unit(
            1,
            tr!(
                "engine",
                "steer-axle-at-front",
                position_field = field("steer_axle.position"),
                position = number(*position),
                front_field = field("front_overhang"),
                front = number(*front_overhang)
            ),
        ),
        E::Wheelbase { value } => style.of_unit(
            1,
            tr!(
                "engine",
                "wheelbase",
                field = tr!("field", "wheelbase"),
                value = number(*value)
            ),
        ),
        E::Joint { wheelbase, joint } => style.of_unit(
            1,
            tr!(
                "engine",
                "joint",
                field = field("rear_steering"),
                joint_field = field("joint"),
                wheelbase = number(*wheelbase),
                value = number(*joint)
            ),
        ),
        E::SteerAxleOnTowed { unit } => style.of_unit(
            *unit,
            tr!("engine", "steer-axle-on-towed", field = field("steer_axle")),
        ),
        E::GuidedAxle { unit } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "guided-axle",
                field = field("steer_axle"),
                least = number(MIN_REACH)
            ),
        ),
        E::TowedFront {
            unit,
            front_overhang,
            from_hitch,
        } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "towed-front",
                front_field = field("front_overhang"),
                front = number(*front_overhang),
                axle_field = field("rear_axle.position"),
                towed_field = field("towed_from_hitch"),
                from_hitch = number(*from_hitch)
            ),
        ),
        E::TowedFromHitch { unit, value } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "towed-from-hitch",
                field = field("towed_from_hitch"),
                given = given(*value)
            ),
        ),
        E::Hitch { unit, value } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "hitch",
                field = field("hitch_from_rear_axle"),
                next = (unit + 1),
                given = given(*value)
            ),
        ),
        E::Length {
            unit,
            total,
            length,
        } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "length",
                sum = tr!("field", "length-sum"),
                total = crate::i18n::fixed(*total, 3),
                length_field = field("length"),
                length = crate::i18n::fixed(*length, 3)
            ),
        ),
        E::Body { unit, error } => style.of_unit(
            *unit,
            tr!(
                "engine",
                "body",
                field = field("body"),
                error = body_in(style, error)
            ),
        ),
    }
}

/// Por qué no sirve un vehículo de un archivo o de un dibujo, con los campos
/// por su rótulo y su clave.
pub fn vehicle_error(error: &VehicleError) -> String {
    vehicle_in(Style::Files, error)
}

/// Por qué no cuadran las medidas que se escribieron en «Crear vehículo» a
/// partir de `base`, con los rótulos del cuadro.
pub fn vehicle_error_in_dialog(base: &Vehicle, error: &VehicleError) -> String {
    vehicle_in(
        Style::Dialog {
            units: base.units.len(),
        },
        error,
    )
}

/// Por qué no se cambió la dirección trasera de una unidad.
pub fn rear_steering_error(error: &RearSteeringError) -> String {
    rear_steering_in(Style::Files, error)
}

fn io(problem: &IoProblem) -> String {
    match problem {
        IoProblem::NotFound => tr!("engine", "io-not-found"),
        IoProblem::PermissionDenied => tr!("engine", "io-permission-denied"),
        IoProblem::AlreadyExists => tr!("engine", "io-already-exists"),
        IoProblem::NotADirectory => tr!("engine", "io-not-a-directory"),
        IoProblem::IsADirectory => tr!("engine", "io-is-a-directory"),
        IoProblem::StorageFull => tr!("engine", "io-storage-full"),
        IoProblem::ReadOnly => tr!("engine", "io-read-only"),
        IoProblem::NotUtf8 => tr!("engine", "io-not-utf8"),
        IoProblem::Other(Some(code)) => tr!("engine", "io-code", code = code.to_string()),
        IoProblem::Other(None) => tr!("engine", "io-other"),
    }
}

fn toml(problem: &TomlProblem) -> String {
    let field = |key: &str| Style::Files.field(key);
    match problem {
        TomlProblem::MissingField(key) => tr!("engine", "missing-field", field = field(key)),
        TomlProblem::DuplicateKey(key) => tr!("engine", "duplicate-key", field = field(key)),
        TomlProblem::NotANumber => tr!("engine", "not-a-number-value"),
        TomlProblem::WrongType => tr!("engine", "wrong-type"),
        TomlProblem::UnknownValue(value) => {
            tr!("engine", "unknown-value", value = value.as_str())
        }
        TomlProblem::Malformed => tr!("engine", "malformed"),
    }
}

/// Por qué no se leyó un archivo de la carpeta de vehículos del usuario:
/// «propio.toml: línea 7: falta el campo «voladizo trasero (rear_overhang)»».
pub fn file_error(error: &FileError) -> String {
    let problem = match &error.problem {
        FileProblem::Toml {
            line: Some(line),
            what,
        } => tr!("engine", "at-line", line = (*line), what = toml(what)),
        FileProblem::Toml { line: None, what } => toml(what),
        FileProblem::Invalid(error) => vehicle_error(error),
        FileProblem::ReadDir(why) => tr!("engine", "folder-unreadable", why = io(why)),
        FileProblem::Read(why) => tr!("engine", "file-unreadable", why = io(why)),
    };
    tr!(
        "engine",
        "prefixed",
        subject = error.file.to_string(),
        detail = problem
    )
}

/// Por qué no se guardó un vehículo propio.
pub fn save_error(error: &SaveError) -> String {
    match error {
        SaveError::ReservedId(id) => tr!("engine", "reserved-id", id = id.as_str()),
        SaveError::InvalidId(id) => tr!("engine", "invalid-id", id = id.as_str()),
        SaveError::Invalid { id, error } => tr!(
            "engine",
            "prefixed",
            subject = id.as_str(),
            detail = vehicle_error(error)
        ),
        SaveError::Serialize { id, message } => tr!(
            "engine",
            "prefixed",
            subject = id.as_str(),
            detail = message.as_str()
        ),
        SaveError::Exists(path) => tr!("engine", "file-exists", path = path.display().to_string()),
        SaveError::CreateDir { dir, why } => tr!(
            "engine",
            "folder-not-created",
            path = dir.display().to_string(),
            why = io(why)
        ),
        SaveError::Write { path, why } => tr!(
            "engine",
            "file-not-written",
            path = path.display().to_string(),
            why = io(why)
        ),
    }
}

#[cfg(test)]
mod tests {
    /// Un archivo y su problema se separan con los dos puntos de cada idioma:
    /// el francés deja un espacio antes, como en el resto de su catálogo; el
    /// italiano, el portugués, el polaco y el finlandés, no; el chino usa los
    /// de ancho completo, sin espacio, y el japonés y el coreano, los de OCS en
    /// esos idiomas.
    #[test]
    fn a_file_and_its_problem_are_separated_as_each_language_writes_it() {
        let joined = |language| {
            speaking(language, || {
                tr!("engine", "prefixed", subject = "propio.toml", detail = "x")
            })
        };
        assert_eq!(joined(Language::Spanish), "propio.toml: x");
        assert_eq!(joined(Language::English), "propio.toml: x");
        assert_eq!(joined(Language::German), "propio.toml: x");
        assert_eq!(joined(Language::French), "propio.toml : x");
        assert_eq!(joined(Language::Italian), "propio.toml: x");
        assert_eq!(joined(Language::Chinese), "propio.toml：x");
        assert_eq!(joined(Language::Japanese), "propio.toml: x");
        assert_eq!(joined(Language::Korean), "propio.toml: x");
        assert_eq!(joined(Language::Portuguese), "propio.toml: x");
        assert_eq!(joined(Language::Polish), "propio.toml: x");
        assert_eq!(joined(Language::Finnish), "propio.toml: x");
    }

    use super::*;
    use crate::i18n::{speaking, Language};
    use steerline_engine::library::builtin;

    fn e12() -> Vehicle {
        builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap()
    }

    /// Cada aviso del motor que se puede provocar en un vehículo, para
    /// leerlo en los dos idiomas.
    fn every_vehicle_error() -> Vec<VehicleError> {
        let base = e12();
        let mut errors = Vec::new();
        let mut check = |edit: &dyn Fn(&mut Vehicle)| {
            let mut v = base.clone();
            edit(&mut v);
            errors.push(v.validate().unwrap_err());
        };
        check(&|v| v.units.clear());
        check(&|v| v.max_steer = 1.5);
        check(&|v| v.max_articulation = Some(f64::NAN));
        check(&|v| v.units[0].rear_overhang = -1.5);
        check(&|v| v.units[0].corner_chamfer = -0.1);
        check(&|v| v.units[0].height.as_mut().unwrap().metres = f64::INFINITY);
        check(&|v| v.units[0].height.as_mut().unwrap().locator = None);
        check(&|v| v.units[0].steer_axle = None);
        check(&|v| v.units[0].steer_axle.as_mut().unwrap().position = 0.5);
        check(&|v| v.units[0].rear_axle.track = f64::NEG_INFINITY);
        check(&|v| {
            v.units[0].rear_steering = Some(steerline_engine::RearSteering::CounterPhase {
                front_lock: 1.5,
                rear_lock: 0.3,
                enabled: false,
            })
        });
        check(&|v| {
            v.units[0].rear_steering = Some(steerline_engine::RearSteering::ArticulatedFrontSteer {
                joint: 3.0,
                max_articulation: 1.5,
            })
        });
        check(&|v| v.units[0].length += 1.0);
        // Cada aviso de una planta de rectángulos (`Unit::body`).
        let kalmar = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        let mut body = |edit: &dyn Fn(&mut Vehicle)| {
            let mut v = kalmar.clone();
            edit(&mut v);
            errors.push(v.validate().unwrap_err());
        };
        body(&|v| v.units[0].body[0].width = f64::NAN);
        body(&|v| v.units[0].body[1].from = 3.0);
        body(&|v| v.units[0].width = 12.5);
        body(&|v| v.units[0].corner_chamfer = 0.1);
        body(&|v| v.units[0].body[1].width = 4.0);
        errors
    }

    /// Un aviso de una planta de rectángulos nombra la planta y lo que le
    /// falta, en los dos idiomas.
    #[test]
    fn a_body_plan_error_reads_in_both_languages() {
        let mut v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        v.units[0].body[1].from = 3.0;
        let gap = v.validate().unwrap_err();
        v.units[0].body[1].from = 2.438;
        v.units[0].body[1].width = 4.0;
        let wheels = v.validate().unwrap_err();
        assert_eq!(
            vehicle_error(&gap),
            "unidad 1: planta de rectángulos (body): ningún rectángulo cubre la unidad a 2,438 m de su frente"
        );
        assert_eq!(
            vehicle_error(&wheels),
            "unidad 1: planta de rectángulos (body): a la altura del eje delantero (steer_axle) mide 4 m, menos que sus ruedas (4,15 m)"
        );
        speaking(Language::English, || {
            assert_eq!(
                vehicle_error(&gap),
                "unit 1: body plan (body): no rectangle covers the unit 2.438 m behind its front"
            );
            assert_eq!(
                vehicle_error(&wheels),
                "unit 1: body plan (body): at the front axle (steer_axle) it is 4 m wide, narrower than its wheels (4.15 m)"
            );
        });
    }

    #[test]
    fn a_file_error_names_the_file_the_line_and_the_field_with_its_key() {
        let error = FileError {
            file: "propio.toml".into(),
            problem: FileProblem::Toml {
                line: Some(7),
                what: TomlProblem::MissingField("rear_overhang".into()),
            },
        };
        assert_eq!(
            file_error(&error),
            "propio.toml: línea 7: falta el campo «voladizo trasero (rear_overhang)»"
        );
        let english = speaking(Language::English, || file_error(&error));
        assert_eq!(
            english,
            "propio.toml: line 7: the field \"rear overhang (rear_overhang)\" is missing"
        );
    }

    #[test]
    fn a_vehicle_error_reads_as_today_in_spanish_and_in_english_with_points() {
        let mut v = e12();
        v.units[0].rear_overhang = -1.5;
        let error = v.validate().unwrap_err();
        assert_eq!(
            vehicle_error(&error),
            "unidad 1: voladizo trasero (rear_overhang) debe ser positivo (vale -1,5)"
        );
        assert_eq!(
            vehicle_error_in_dialog(&v, &error),
            "voladizo trasero debe ser positivo (vale -1,5)"
        );
        speaking(Language::English, || {
            assert_eq!(
                vehicle_error(&error),
                "unit 1: rear overhang (rear_overhang) must be positive (is -1.5)"
            );
            assert_eq!(
                vehicle_error_in_dialog(&v, &error),
                "rear overhang must be positive (is -1.5)"
            );
        });
    }

    /// Ningún aviso deja ver el texto de Rust o del motor: ni `None`, ni
    /// `NaN`, ni las claves solas de las unidades, en ningún idioma.
    #[test]
    fn every_vehicle_error_reads_in_both_languages() {
        let base = e12();
        for language in Language::ALL {
            speaking(language, || {
                for error in every_vehicle_error() {
                    for text in [
                        vehicle_error(&error),
                        vehicle_error_in_dialog(&base, &error),
                    ] {
                        assert!(!text.trim().is_empty(), "{error:?}");
                        for raw in ["None", "Some(", "NaN", "-inf", "units:", "unit 1:"] {
                            if language == Language::English && raw == "unit 1:" {
                                continue;
                            }
                            assert!(!text.contains(raw), "{language:?} {error:?}: {text}");
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn a_save_error_and_a_rear_steering_error_read_in_both_languages() {
        let exists = SaveError::Exists("C:/v/propio.toml".into());
        assert_eq!(save_error(&exists), "ya existe el archivo C:/v/propio.toml");
        let over = RearSteeringError::AngleOverLimit {
            angle: 31f64.to_radians(),
            limit: 30f64.to_radians(),
        };
        assert_eq!(
            rear_steering_error(&over),
            "el ángulo 31,00° supera el límite de ±30,00°"
        );
        speaking(Language::English, || {
            assert_eq!(
                save_error(&exists),
                "the file C:/v/propio.toml already exists"
            );
            assert_eq!(
                rear_steering_error(&over),
                "the angle 31.00° exceeds the limit of ±30.00°"
            );
        });
    }

    /// El tope de la articulación de una dirección delantera con articulación
    /// se dice con su rango, en los dos idiomas.
    #[test]
    fn the_frame_articulation_range_reads_in_both_languages() {
        let mut grader = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap();
        if let Some(steerline_engine::RearSteering::ArticulatedFrontSteer {
            max_articulation,
            ..
        }) = &mut grader.units[0].rear_steering
        {
            *max_articulation = 1.0;
        }
        let error = grader.validate().unwrap_err();
        let VehicleError::RearSteering {
            error: RearSteeringError::ArticulationRange { limit },
            ..
        } = error
        else {
            panic!("{error:?}");
        };
        let shown = crate::i18n::fixed(limit.to_degrees(), 2);
        assert_eq!(
            vehicle_error(&error),
            format!(
                "unidad 1: dirección trasera (rear_steering): ángulo máximo de articulación (max_articulation) debe estar entre 0° y {shown}° excluidos"
            )
        );
        assert_eq!(
            vehicle_error_in_dialog(&grader, &error),
            format!(
                "dirección trasera: ángulo máximo de articulación debe estar entre 0° y {shown}° excluidos"
            )
        );
        speaking(Language::English, || {
            let shown = crate::i18n::fixed(limit.to_degrees(), 2);
            assert_eq!(
                vehicle_error_in_dialog(&grader, &error),
                format!(
                    "rear steering: maximum articulation angle must be between 0° and {shown}°, both excluded"
                )
            );
        });
    }
}
