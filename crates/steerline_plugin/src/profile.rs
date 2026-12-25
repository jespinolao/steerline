//! `STLN PROFILE`: el perfil de velocidad de una trayectoria dibujada.
//!
//! Primero el cuadro «Perfil de velocidad» (velocidad máxima e inicial,
//! aceleración, desaceleración, peralte, fricción y separación de las
//! marcas), después la trayectoria y, al final, el punto donde va el
//! gráfico. El perfil (`steerline_engine::speed`) se guarda con la
//! trayectoria y se dibuja en `STEERLINE-VELOCIDAD`: marcas a lo largo del
//! recorrido con su velocidad, el gráfico v(s) y una tabla con los ajustes.
//! Como los demás comandos, deja el cambio en el buzón y pide `STLN
//! FINISH <n>`, en un solo paso de deshacer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use codec::entities::{LwPolyline, LwVertex, Text, TextHorizontalAlignment, TextVerticalAlignment};
use codec::types::{Color, Vector2, Vector3};
use codec::{EntityType, Handle};
use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogValue,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef};
use serde::{Deserialize, Serialize};
use steerline_engine::path::{sample, Click, Path};
use steerline_engine::side_friction::Standard;
use steerline_engine::speed::{SpeedProfile, SpeedSettings};

use crate::doc::Doc;
use crate::draw::{tag, LAYER_SPEED};
use crate::edit::{Catalog, Change};
use crate::mailbox::Ticket;
use crate::steering::{
    entered, friction_row, keep_typed, number, positive, read_friction, read_superelevation,
    readable, table_friction_update, text, typed_number, value, with_table_friction, written,
    FRICTION, FRICTION_RANGE, SUPERELEVATION, SUPERELEVATION_RANGE,
};
use crate::units::{decimal, in_metres};

/// El perfil de velocidad guardado con una trayectoria.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub settings: SpeedSettings,
    /// Separación (m de recorrido) de las marcas de velocidad.
    pub marks_every: f64,
    /// Origen de los ejes del gráfico (s = 0, v = 0), en metros.
    pub at: Click,
}

/// Separación de las marcas por defecto, en m.
pub const DEFAULT_MARKS_EVERY: f64 = 10.0;
/// La menor separación de las marcas, en m.
const MIN_MARKS_EVERY: f64 = 1.0;

/// Los últimos ajustes aceptados en el cuadro en esta sesión, con la
/// separación de las marcas.
pub type LastSettings = Arc<Mutex<Option<(SpeedSettings, f64)>>>;

const MAX: &str = "max_kmh";
const START: &str = "start_kmh";
const ACCEL: &str = "accel_ms2";
const DECEL: &str = "decel_ms2";
const MARKS: &str = "marks_every";

/// Por qué no sirve `profile` tal como se guarda, o `None`: ajustes que el
/// motor rechaza o fuera de los rangos del cuadro, marcas a menos de 1 m o un
/// punto que no es un número.
pub fn problem(profile: &Profile) -> Option<String> {
    let s = &profile.settings;
    // Holgura de redondeo: el cuadro guarda el peralte en % entre 100.
    let within = |x: f64, (low, high): (f64, f64), scale: f64| {
        x >= low / scale - 1e-9 && x <= high / scale + 1e-9
    };
    if s.problem().is_some()
        || !within(s.superelevation, SUPERELEVATION_RANGE, 100.0)
        || !s.friction.is_none_or(|f| within(f, FRICTION_RANGE, 1.0))
    {
        Some(tr!("profile", "settings-out-of-range"))
    } else if !(profile.marks_every.is_finite() && profile.marks_every >= MIN_MARKS_EVERY) {
        Some(tr!("profile", "marks-too-close"))
    } else if !(profile.at.x.is_finite() && profile.at.y.is_finite()) {
        Some(tr!("profile", "point-not-a-number"))
    } else {
        None
    }
}

/// Por qué una trayectoria con marcha atrás no tiene perfil de velocidad.
pub fn reverse_no_profile() -> String {
    tr!("profile", "reverse")
}

/// Lo que muestran las casillas del cuadro.
#[derive(Debug, Clone, PartialEq)]
struct Fields {
    max: f64,
    start: f64,
    accel: f64,
    decel: f64,
    superelevation: String,
    friction: String,
    marks: f64,
}

impl Fields {
    fn of(settings: &SpeedSettings, marks: f64) -> Fields {
        Fields {
            max: settings.max_kmh,
            start: settings.start_kmh,
            accel: settings.accel_ms2,
            decel: settings.decel_ms2,
            superelevation: typed_number(settings.superelevation * 100.0),
            friction: settings.friction.map(typed_number).unwrap_or_default(),
            marks,
        }
    }

    /// Lo escrito en `values`, para volver a mostrarlo tras un rechazo: cada
    /// casilla que se lee reemplaza la de `self`.
    fn typed(&self, values: &HashMap<String, DialogValue>) -> Fields {
        let number = |key: &str, old: f64| entered(values.get(key)).unwrap_or(old);
        Fields {
            max: number(MAX, self.max),
            start: number(START, self.start),
            accel: number(ACCEL, self.accel),
            decel: number(DECEL, self.decel),
            superelevation: written(values, SUPERELEVATION),
            friction: written(values, FRICTION),
            marks: number(MARKS, self.marks),
        }
    }
}

/// El cuadro «Perfil de velocidad» con `fields`, la fricción de la tabla de
/// `standard` y, si la hay, la razón por la que el intento anterior no se
/// aceptó.
fn dialog(fields: &Fields, error: Option<&str>, standard: Standard) -> DialogDef {
    let mut def = DialogDef::new(tr!("profile", "title"))
        .submit_label(tr!("common", "ok"))
        .cancel_label(tr!("common", "cancel"))
        .width(520.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("profile", "not-drawn", error = error),
            align_h: None,
        });
    }
    def.with_control(number(MAX, &tr!("profile", "max-speed"), fields.max))
        .with_control(number(START, &tr!("profile", "start-speed"), fields.start))
        .with_control(number(ACCEL, &tr!("profile", "acceleration"), fields.accel))
        .with_control(number(DECEL, &tr!("profile", "deceleration"), fields.decel))
        .with_control(text(
            SUPERELEVATION,
            &tr!("simulate", "superelevation"),
            fields.superelevation.clone(),
        ))
        // La fricción de la tabla, a su lado, a la velocidad máxima.
        .with_row(friction_row(fields.friction.clone(), fields.max, standard))
        .with_control(number(MARKS, &tr!("profile", "marks-every"), fields.marks))
}

/// Lee los ajustes y la separación de las marcas que el usuario envió; la
/// fricción vacía es la de la tabla de `standard`, que queda en los ajustes.
fn read(
    values: &HashMap<String, DialogValue>,
    standard: Standard,
) -> Result<(SpeedSettings, f64), String> {
    let max_kmh = positive(values, MAX, &tr!("profile", "the-max-speed"))?;
    let start_kmh = value(values, START, &tr!("profile", "the-start-speed"))?;
    if start_kmh < 0.0 {
        return Err(tr!("profile", "negative-start"));
    }
    if start_kmh > max_kmh {
        return Err(tr!(
            "profile",
            "start-above-max",
            start = readable(start_kmh),
            max = readable(max_kmh)
        ));
    }
    let accel_ms2 = positive(values, ACCEL, &tr!("profile", "the-acceleration"))?;
    let decel_ms2 = positive(values, DECEL, &tr!("profile", "the-deceleration"))?;
    let pct = read_superelevation(values, SUPERELEVATION)?;
    let friction = read_friction(values, FRICTION)?;
    if let Some(f) = friction {
        if pct / 100.0 + f <= 0.0 {
            return Err(tr!(
                "steering",
                "no-curve",
                superelevation = readable(pct),
                friction = readable(f)
            ));
        }
    }
    let marks = positive(values, MARKS, &tr!("profile", "the-marks-spacing"))?;
    if marks < MIN_MARKS_EVERY {
        return Err(tr!("profile", "marks-minimum"));
    }
    Ok((
        SpeedSettings {
            max_kmh,
            start_kmh,
            accel_ms2,
            decel_ms2,
            superelevation: pct / 100.0,
            friction,
            standard,
        },
        marks,
    ))
}

/// Una velocidad como se rotula: en km/h enteros, truncada hacia abajo, así
/// que lo rotulado nunca pasa de lo calculado (el motor deja exacta la
/// velocidad que fija la máxima o una curva).
fn whole(kmh: f64) -> String {
    format!("{:.0}", kmh.floor().max(0.0))
}

/// Alto del texto, en metros.
const TEXT_HEIGHT: f64 = 0.5;
/// Media marca de velocidad, a cada lado del recorrido, en metros.
const MARK_HALF: f64 = 1.5;
/// Del final de la marca a su texto, en metros.
const MARK_GAP: f64 = 0.3;
/// Ancho y alto del gráfico, en metros.
const GRAPH_WIDTH: f64 = 40.0;
const GRAPH_HEIGHT: f64 = 16.0;
/// Largo de las marcas de los ejes, en metros.
const TICK: f64 = 0.3;
/// Del eje a los números de sus marcas, en metros.
const LABEL_GAP: f64 = 0.2;
/// Marcas que tiene a lo más cada eje (más el cero).
const MAX_TICKS: f64 = 8.0;
/// Del eje horizontal a la primera línea de la tabla, y entre líneas, en m.
const TABLE_TOP: f64 = 3.5;
const TABLE_PITCH: f64 = 0.8;

/// El paso de 1, 2 o 5 por una potencia de 10 que divide `span` en a lo más
/// `MAX_TICKS` partes, nunca menos de 1.
fn tick_step(span: f64) -> f64 {
    let rough = (span / MAX_TICKS).max(1.0);
    let power = 10f64.powf(rough.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|k| k * power)
        .find(|&step| step >= rough - 1e-9)
        .unwrap_or(10.0 * power)
}

/// Dibujante del perfil: pasa metros a coordenadas del dibujo y etiqueta
/// cada entidad.
struct Pen<'a> {
    id: &'a str,
    scale: f64,
    out: Vec<EntityType>,
}

impl Pen<'_> {
    fn point(&self, (x, y): (f64, f64)) -> Vector3 {
        Vector3::new(x * self.scale, y * self.scale, 0.0)
    }

    fn line(&mut self, points: &[(f64, f64)]) {
        let mut polyline = LwPolyline::new();
        tag(&mut polyline.common, LAYER_SPEED, Color::ByLayer, self.id);
        polyline.vertices = points
            .iter()
            .map(|&(x, y)| LwVertex::with_bulge(Vector2::new(x * self.scale, y * self.scale), 0.0))
            .collect();
        self.out.push(EntityType::LwPolyline(polyline));
    }

    fn text(
        &mut self,
        value: String,
        at: (f64, f64),
        rotation: f64,
        align: (TextHorizontalAlignment, TextVerticalAlignment),
    ) {
        let anchor = self.point(at);
        let mut text = Text::with_value(value, anchor).with_height(TEXT_HEIGHT * self.scale);
        text.rotation = rotation;
        text.horizontal_alignment = align.0;
        text.vertical_alignment = align.1;
        text.alignment_point = Some(anchor);
        tag(&mut text.common, LAYER_SPEED, Color::ByLayer, self.id);
        self.out.push(EntityType::Text(text));
    }
}

/// Las entidades del perfil `speeds` de `path`, en `STEERLINE-VELOCIDAD` y
/// con la XDATA de `trajectory_id`, con coordenadas por `scale` (unidades
/// del dibujo por metro):
///
/// - una marca perpendicular al recorrido cada `profile.marks_every` m (desde
///   el inicio), con su velocidad «NN km/h» pasado su extremo izquierdo,
///   leída al derecho;
/// - el gráfico, con el origen de sus ejes en `profile.at`: los ejes con sus
///   marcas y números (m y km/h), la línea v(s) y el título «Perfil de
///   velocidad – {vehicle}»;
/// - bajo el gráfico, la tabla: velocidad máxima y mínima del perfil,
///   aceleración, desaceleración, peralte y fricción.
///
/// Las velocidades se rotulan en km/h enteros, hacia abajo. Los textos, en el
/// idioma de lo que se dibuja (`i18n::drawing`), como el nombre `vehicle`.
pub fn profile_entities(
    profile: &Profile,
    speeds: &SpeedProfile,
    path: &Path,
    vehicle: &str,
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    crate::i18n::drawing(|| drawn(profile, speeds, path, vehicle, trajectory_id, scale))
}

/// `profile_entities` en el idioma de Steerline.
fn drawn(
    profile: &Profile,
    speeds: &SpeedProfile,
    path: &Path,
    vehicle: &str,
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    use TextHorizontalAlignment as H;
    use TextVerticalAlignment as V;
    let mut pen = Pen {
        id: trajectory_id,
        scale,
        out: Vec::new(),
    };
    let total = speeds.samples.last().map_or(0.0, |&(s, _)| s);

    // Marcas: `sample` da una pose cada `marks_every` m y el final, que es
    // marca solo si cae en un múltiplo.
    let every = profile.marks_every;
    let poses = sample(path, every);
    let count = poses.len();
    for (k, pose) in poses.into_iter().enumerate() {
        let s = k as f64 * every;
        if k + 1 == count && (s - total).abs() > 1e-6 {
            break;
        }
        let (sin, cos) = pose.heading.sin_cos();
        let (nx, ny) = (-sin, cos);
        let end = |d: f64| (pose.x + d * nx, pose.y + d * ny);
        pen.line(&[end(-MARK_HALF), end(MARK_HALF)]);
        let outward = pose.heading + std::f64::consts::FRAC_PI_2;
        let (rotation, h) = if outward.cos() >= -1e-9 {
            (outward, H::Left)
        } else {
            (outward + std::f64::consts::PI, H::Right)
        };
        pen.text(
            format!("{} km/h", whole(speeds.speed_at(s))),
            end(MARK_HALF + MARK_GAP),
            rotation,
            (h, V::Middle),
        );
    }

    // El gráfico.
    let (ox, oy) = (profile.at.x, profile.at.y);
    let top = (profile.settings.max_kmh.max(speeds.max_kmh) / 10.0)
        .ceil()
        .max(1.0)
        * 10.0;
    let x_of = |s: f64| {
        ox + if total > 0.0 {
            s / total * GRAPH_WIDTH
        } else {
            0.0
        }
    };
    let y_of = |v: f64| oy + v / top * GRAPH_HEIGHT;
    pen.line(&[(ox, oy), (ox + GRAPH_WIDTH, oy)]);
    pen.line(&[(ox, oy), (ox, oy + GRAPH_HEIGHT)]);
    let step = tick_step(total);
    let mut k = 0.0;
    while k * step <= total + 1e-9 {
        let x = x_of(k * step);
        pen.line(&[(x, oy), (x, oy - TICK)]);
        pen.text(
            format!("{:.0}", k * step),
            (x, oy - TICK - LABEL_GAP),
            0.0,
            (H::Center, V::Top),
        );
        k += 1.0;
    }
    let step = tick_step(top);
    let mut k = 0.0;
    while k * step <= top + 1e-9 {
        let y = y_of(k * step);
        pen.line(&[(ox, y), (ox - TICK, y)]);
        pen.text(
            format!("{:.0}", k * step),
            (ox - TICK - LABEL_GAP, y),
            0.0,
            (H::Right, V::Middle),
        );
        k += 1.0;
    }
    pen.text(
        tr!("profile", "axis-distance"),
        (
            ox + GRAPH_WIDTH / 2.0,
            oy - TICK - LABEL_GAP - 1.6 * TEXT_HEIGHT,
        ),
        0.0,
        (H::Center, V::Top),
    );
    pen.text(
        tr!("profile", "axis-speed"),
        (
            ox - TICK - LABEL_GAP - 4.0 * TEXT_HEIGHT,
            oy + GRAPH_HEIGHT / 2.0,
        ),
        std::f64::consts::FRAC_PI_2,
        (H::Center, V::Bottom),
    );
    pen.text(
        tr!("profile", "graph-title", vehicle = vehicle),
        (ox, oy + GRAPH_HEIGHT + 2.0 * TEXT_HEIGHT),
        0.0,
        (H::Left, V::Bottom),
    );
    // La línea v(s), sin las muestras de en medio de un tramo de velocidad
    // constante.
    let samples = &speeds.samples;
    let line: Vec<(f64, f64)> = samples
        .iter()
        .enumerate()
        .filter(|&(i, &(_, v))| {
            i == 0
                || i + 1 == samples.len()
                || (samples[i - 1].1 - v).abs() > 1e-9
                || (samples[i + 1].1 - v).abs() > 1e-9
        })
        .map(|(_, &(s, v))| (x_of(s), y_of(v)))
        .collect();
    pen.line(&line);

    let settings = &profile.settings;
    let lines = [
        tr!("profile", "table-max", value = whole(speeds.max_kmh)),
        tr!("profile", "table-min", value = whole(speeds.min_kmh)),
        tr!(
            "profile",
            "table-acceleration",
            value = decimal(settings.accel_ms2)
        ),
        tr!(
            "profile",
            "table-deceleration",
            value = decimal(settings.decel_ms2)
        ),
        tr!(
            "profile",
            "table-superelevation",
            value = crate::i18n::fixed(settings.superelevation * 100.0, 1)
        ),
        match settings.friction {
            Some(f) => tr!("profile", "table-friction", value = decimal(f)),
            None => tr!(
                "profile",
                "table-friction-from-table",
                standard = crate::standard::short_name(settings.standard)
            ),
        },
    ];
    for (k, line) in lines.into_iter().enumerate() {
        pen.text(
            line,
            (ox, oy - TABLE_TOP - k as f64 * TABLE_PITCH),
            0.0,
            (H::Left, V::Baseline),
        );
    }
    pen.out
}

/// Aviso al dar un punto cuando se pide elegir una entidad.
fn pick_an_entity() -> String {
    tr!("profile", "pick-an-entity")
}

#[derive(Debug, Clone, PartialEq)]
enum Stage {
    /// El cuadro abierto.
    Dialog,
    /// Elegir la trayectoria.
    Pick,
    /// Elegir el punto del gráfico de la trayectoria elegida, tal como está
    /// guardada.
    Place(Box<crate::store::Trajectory>),
    /// Terminado o cancelado.
    Closed,
}

/// `STLN PROFILE`.
pub struct ProfileCommand {
    catalog: Catalog,
    stage: Stage,
    /// Lo que muestra el cuadro.
    fields: Fields,
    /// Los ajustes aceptados.
    accepted: Option<(SpeedSettings, f64)>,
    error: Option<String>,
    /// Lo escrito en el cuadro rechazado, que vuelve a mostrarse tal cual.
    typed: Option<HashMap<String, DialogValue>>,
    note: Option<String>,
    last: LastSettings,
    ticket: Ticket<Change>,
    /// La norma del dibujo: la de la fricción de la tabla.
    standard: Standard,
}

impl ProfileCommand {
    /// El comando, con el cuadro abierto con los últimos ajustes aceptados en
    /// la sesión o, si no hay, los de siempre, y la fricción de la tabla de
    /// `standard`, la norma del dibujo. Sin trayectorias en el dibujo, no
    /// empieza.
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        last: LastSettings,
        ticket: Ticket<Change>,
        standard: Standard,
    ) -> Result<ProfileCommand, String> {
        let catalog = Catalog::load_some(doc)?;
        let (settings, marks) = last
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .unwrap_or((SpeedSettings::default(), DEFAULT_MARKS_EVERY));
        Ok(ProfileCommand {
            catalog,
            stage: Stage::Dialog,
            fields: Fields::of(&settings, marks),
            accepted: None,
            error: None,
            typed: None,
            note: None,
            last,
            ticket,
            standard,
        })
    }
}

impl InteractiveCommand for ProfileCommand {
    fn prompt(&self) -> String {
        let ask = match self.stage {
            Stage::Dialog | Stage::Closed => return tr!("profile", "prompt"),
            Stage::Pick => tr!("common", "pick-the-path"),
            Stage::Place(_) => tr!("profile", "graph-point"),
        };
        match &self.note {
            Some(note) => format!("{note} {ask}"),
            None => ask,
        }
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let Stage::Place(before) = &self.stage else {
            if self.stage == Stage::Pick {
                self.note = Some(pick_an_entity());
            }
            return CommandStep::NeedPoint;
        };
        let Some((settings, marks_every)) = self.accepted else {
            return CommandStep::NeedPoint;
        };
        // Se guarda en metros, como los clics.
        let Some(at) = in_metres(pt, before.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        let before = (**before).clone();
        self.stage = Stage::Closed;
        self.ticket.post(Change::Profile {
            before,
            profile: Profile {
                settings,
                marks_every,
                at,
            },
        })
    }

    fn on_enter(&mut self) -> CommandStep {
        self.stage = Stage::Closed;
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (self.stage == Stage::Dialog).then(|| {
            let def = dialog(&self.fields, self.error.as_deref(), self.standard);
            match &self.typed {
                Some(typed) => {
                    with_table_friction(keep_typed(def, Some(typed)), MAX, self.standard)
                }
                None => def,
            }
        })
    }

    /// La fricción de la tabla junto a la casilla de la fricción sigue a la
    /// velocidad máxima mientras se escribe.
    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        table_friction_update(&event, MAX, self.standard).unwrap_or(DialogActionResponse::None)
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            self.stage = Stage::Closed;
            return CommandStep::Cancel;
        };
        match read(&values, self.standard) {
            Ok((settings, marks)) => {
                self.fields = Fields::of(&settings, marks);
                self.accepted = Some((settings, marks));
                *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some((settings, marks));
                self.error = None;
                self.typed = None;
                self.stage = Stage::Pick;
            }
            Err(error) => {
                self.fields = self.fields.typed(&values);
                self.error = Some(error);
                self.typed = Some(values);
            }
        }
        CommandStep::NeedPoint
    }

    fn needs_object_pick(&self) -> bool {
        self.stage == Stage::Pick
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        if self.stage != Stage::Pick {
            return CommandStep::NeedPoint;
        }
        self.note = None;
        match self.catalog.picked(handle) {
            // Como en Simular: se vuelve a pedir la entidad.
            Ok(t) if t.has_reverse() => self.note = Some(reverse_no_profile()),
            Ok(t) => self.stage = Stage::Place(Box::new(t.clone())),
            Err(why) => self.note = Some(why),
        }
        CommandStep::NeedPoint
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::edit::{apply, ChangeVehicle, Delete, EditNodes, RemoveLast};
    use crate::mailbox::Mailbox;
    use crate::store::{self, Trajectory};
    use steerline_engine::free::Steering;
    use steerline_engine::path::{Pose, Segment};
    use steerline_engine::speed::speed_profile;

    fn trajectory(clicks: &[(f64, f64)]) -> Trajectory {
        Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: steerline_engine::library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: clicks.iter().map(|&(x, y)| Click { x, y }).collect(),
            steering: vec![Steering::Geometric { radius: None }; clicks.len()],
            nodes: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    fn drawn(doc: &mut FakeDoc, t: Trajectory) -> Trajectory {
        apply(doc, Change::New(t)).unwrap().unwrap()
    }

    /// Los valores por defecto de las casillas del cuadro.
    fn shown(def: &DialogDef) -> HashMap<String, DialogValue> {
        let mut out = HashMap::new();
        for row in &def.rows {
            for c in &row.controls {
                match c {
                    DialogControl::Number { id, default, .. } => {
                        out.insert(id.clone(), DialogValue::Number(*default));
                    }
                    DialogControl::Text { id, default, .. } => {
                        out.insert(id.clone(), DialogValue::Text(default.clone()));
                    }
                    _ => {}
                }
            }
        }
        out
    }

    fn infos(def: &DialogDef) -> Vec<String> {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Acepta el cuadro de `c` con `change` aplicado a lo que muestra.
    fn accept(c: &mut ProfileCommand, change: &[(&str, DialogValue)]) {
        let mut values = shown(&c.modal_dialog().expect("el cuadro está abierto"));
        for (k, v) in change {
            values.insert(k.to_string(), v.clone());
        }
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(c.modal_dialog().is_none(), "el cuadro no se vuelve a abrir");
        assert!(c.needs_object_pick());
    }

    /// Escribe lo que dejó el comando.
    fn finish(step: CommandStep, mailbox: &Mailbox<Change>, doc: &mut FakeDoc) -> Trajectory {
        let CommandStep::Dispatch(line) = step else {
            panic!("se esperaba FINISH: {step:?}");
        };
        let Some(Ok(Command::Finish(generation))) = parse(&line) else {
            panic!("no es FINISH: {line}");
        };
        apply(doc, mailbox.claim(generation, 0).unwrap())
            .unwrap()
            .unwrap()
    }

    /// El perfil de `t` con los ajustes de siempre (y `change`), con el
    /// gráfico en `at` (unidades del dibujo).
    fn profiled(
        doc: &mut FakeDoc,
        t: &Trajectory,
        change: &[(&str, DialogValue)],
        at: (f64, f64),
    ) -> Trajectory {
        let mailbox = Mailbox::default();
        let mut c =
            ProfileCommand::start(doc, LastSettings::default(), mailbox.open(0), Standard::Mop)
                .unwrap();
        accept(&mut c, change);
        assert!(matches!(
            c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]),
            CommandStep::NeedPoint
        ));
        let step = c.on_point([at.0, at.1, 0.0]);
        finish(step, &mailbox, doc)
    }

    /// Las entidades del dibujo en `STEERLINE-VELOCIDAD`.
    fn on_layer(doc: &FakeDoc) -> Vec<&EntityType> {
        doc.doc
            .entities()
            .filter(|e| e.common().layer == LAYER_SPEED)
            .collect()
    }

    fn texts<'a>(all: impl IntoIterator<Item = &'a EntityType>) -> Vec<&'a Text> {
        all.into_iter()
            .filter_map(|e| match e {
                EntityType::Text(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    /// Los textos de las marcas de velocidad: «NN km/h».
    fn marks<'a>(all: impl IntoIterator<Item = &'a EntityType>) -> Vec<String> {
        texts(all)
            .into_iter()
            .map(|t| t.value.clone())
            .filter(|v| {
                v.strip_suffix(" km/h")
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            })
            .collect()
    }

    /// Junto a la fricción vacía, la de la tabla a la velocidad máxima, que
    /// la sigue mientras se escribe; con una fricción fijada, nada.
    #[test]
    fn the_table_friction_is_shown_at_the_max_speed_and_follows_it() {
        use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent};
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mut c = ProfileCommand::start(
            &mut doc,
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .unwrap();
        let def = c.modal_dialog().unwrap();
        let table = def
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Label { id, text, .. } if id == crate::steering::TABLE_FRICTION => {
                    Some(text.clone())
                }
                _ => None,
            })
            .expect("la fricción de la tabla");
        assert_eq!(table, "0,19 (MOP, 50 km/h)");
        let mut change = |control: &str, value: &str| {
            let mut values = shown(&def);
            values.insert(control.into(), DialogValue::Text(value.into()));
            c.on_dialog_action(DialogEvent {
                control_id: control.into(),
                action: "change".into(),
                value: Some(DialogValue::Text(value.into())),
                current_values: values,
            })
        };
        let update = |text: &str| {
            DialogActionResponse::UpdateValues(HashMap::from([(
                crate::steering::TABLE_FRICTION.to_string(),
                DialogValue::Text(text.into()),
            )]))
        };
        assert_eq!(change(MAX, "100"), update("0,105 (MOP, 100 km/h)"));
        assert_eq!(change(FRICTION, "0,2"), update(""));
        assert_eq!(change(START, "20"), DialogActionResponse::None);
    }

    /// El perfil toma la norma del dibujo: la nota la nombra y los ajustes
    /// guardados la llevan.
    #[test]
    fn the_profile_takes_the_standard_of_the_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let mut c = ProfileCommand::start(
            &mut doc,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Aashto,
        )
        .unwrap();
        let def = c.modal_dialog().unwrap();
        let note = def
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Label { id, text, .. } if id == crate::steering::TABLE_FRICTION => {
                    Some(text.clone())
                }
                _ => None,
            });
        assert_eq!(note.as_deref(), Some("0,19 (AASHTO, 50 km/h)"));
        accept(&mut c, &[]);
        c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        let r = finish(c.on_point([100.0, -50.0, 0.0]), &mailbox, &mut doc);
        assert_eq!(r.profile.unwrap().settings.standard, Standard::Aashto);
    }

    #[test]
    fn the_dialog_comes_first_then_the_trajectory_then_the_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c =
            ProfileCommand::start(&mut doc, last.clone(), mailbox.open(0), Standard::Mop).unwrap();
        assert!(!c.needs_object_pick(), "primero el cuadro");
        assert!(
            c.prompt().contains("«Perfil de velocidad»"),
            "{}",
            c.prompt()
        );
        let def = c.modal_dialog().expect("el cuadro se abre al empezar");
        assert_eq!(def.title, "Perfil de velocidad");
        let values = shown(&def);
        assert_eq!(values[MAX], DialogValue::Text("50".into()));
        assert_eq!(values[START], DialogValue::Text("50".into()));
        assert_eq!(values[ACCEL], DialogValue::Text("0,47".into()));
        assert_eq!(values[DECEL], DialogValue::Text("1,4".into()));
        assert_eq!(values[SUPERELEVATION], DialogValue::Text("0".into()));
        assert_eq!(values[FRICTION], DialogValue::Text(String::new()));
        assert_eq!(values[MARKS], DialogValue::Text("10".into()));
        accept(&mut c, &[]);
        assert!(
            c.prompt().starts_with("Elija la trayectoria"),
            "{}",
            c.prompt()
        );
        // Un punto en vez de una entidad no sirve.
        assert!(matches!(c.on_point([0.0; 3]), CommandStep::NeedPoint));
        assert!(c.prompt().starts_with(&pick_an_entity()), "{}", c.prompt());
        assert!(matches!(
            c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]),
            CommandStep::NeedPoint
        ));
        assert!(!c.needs_object_pick());
        assert!(
            c.prompt().starts_with("Punto del gráfico"),
            "{}",
            c.prompt()
        );
        assert!(mailbox.is_empty(), "nada que escribir antes del punto");
        let groups = doc.undo_groups.len();
        let step = c.on_point([100.0, -50.0, 0.0]);
        let r = finish(step, &mailbox, &mut doc);

        let expected = Profile {
            settings: SpeedSettings::default(),
            marks_every: 10.0,
            at: Click { x: 100.0, y: -50.0 },
        };
        assert_eq!(r.profile, Some(expected));
        assert_eq!(store::load(&doc, &t.id).unwrap(), r);
        assert_eq!(
            *last.lock().unwrap(),
            Some((SpeedSettings::default(), 10.0))
        );
        let speed = on_layer(&doc);
        assert!(!speed.is_empty());
        for e in &speed {
            assert!(r.entities.contains(&e.common().handle.value()));
            assert_eq!(store::id_of(e).as_deref(), Some(t.id.as_str()));
        }
        assert!(!marks(speed.iter().copied()).is_empty());
        // Un solo paso de deshacer.
        assert_eq!(doc.undo_groups.len(), groups + 1);
        assert_eq!(doc.open_groups, 0);
        assert!(doc.doc.layers.contains(LAYER_SPEED));
    }

    /// Lo escrito que no es un número vuelve tal cual tras el rechazo.
    #[test]
    fn a_refused_dialog_shows_the_text_that_is_not_a_number() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mut c = ProfileCommand::start(
            &mut doc,
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .unwrap();
        let mut values = shown(&c.modal_dialog().unwrap());
        values.insert(MAX.into(), DialogValue::Text("rápido".into()));
        values.insert(MARKS.into(), DialogValue::Text("a menudo".into()));
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::NeedPoint));
        let again = shown(&c.modal_dialog().expect("vuelve a abrirse"));
        assert_eq!(again[MAX], DialogValue::Text("rápido".into()));
        assert_eq!(again[MARKS], DialogValue::Text("a menudo".into()));
    }

    #[test]
    fn a_refused_dialog_reopens_with_the_reason_and_what_was_typed() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c =
            ProfileCommand::start(&mut doc, last.clone(), mailbox.open(0), Standard::Mop).unwrap();
        let cases: Vec<(Vec<(&str, DialogValue)>, &str)> = vec![
            (
                vec![(START, DialogValue::Text("60".into()))],
                "No se dibujó: La velocidad inicial (60 km/h) no puede pasar de la máxima \
                 (50 km/h).",
            ),
            (
                vec![(MARKS, DialogValue::Text("0,5".into()))],
                "No se dibujó: Las marcas deben ir cada 1 m o más.",
            ),
            (
                vec![(ACCEL, DialogValue::Text("0".into()))],
                "No se dibujó: La aceleración debe ser mayor que cero.",
            ),
            (
                vec![(SUPERELEVATION, DialogValue::Text("12".into()))],
                "No se dibujó: El peralte (12 %) debe estar entre -10 y 10 %.",
            ),
            (
                vec![
                    (SUPERELEVATION, DialogValue::Text("-10".into())),
                    (FRICTION, DialogValue::Text("0.05".into())),
                ],
                "No se dibujó: El peralte (-10 %) y la fricción (0,05) suman cero o menos.",
            ),
        ];
        for (change, reason) in cases {
            let mut values = shown(&c.modal_dialog().unwrap());
            values.insert(MAX.into(), DialogValue::Text("50".into()));
            values.insert(START.into(), DialogValue::Text("50".into()));
            values.insert(ACCEL.into(), DialogValue::Text("0,47".into()));
            values.insert(MARKS.into(), DialogValue::Text("10".into()));
            values.insert(SUPERELEVATION.into(), DialogValue::Text("0".into()));
            values.insert(FRICTION.into(), DialogValue::Text(String::new()));
            for (k, v) in &change {
                values.insert(k.to_string(), v.clone());
            }
            let step = c.on_dialog_response(DialogResponse::Submitted(values));
            assert!(matches!(step, CommandStep::NeedPoint));
            assert!(!c.needs_object_pick());
            let def = c.modal_dialog().expect("vuelve a abrirse");
            assert!(infos(&def).iter().any(|i| i == reason), "{:?}", infos(&def));
            let shown = shown(&def);
            for (k, v) in &change {
                assert_eq!(&shown[*k], v, "{k}");
            }
        }
        assert_eq!(*last.lock().unwrap(), None, "no se aceptó");
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty(), "nada que escribir");
        assert_eq!(store::load(&doc, &t.id).unwrap().profile, None);
    }

    #[test]
    fn the_dialog_opens_with_the_last_settings_of_the_session() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c =
            ProfileCommand::start(&mut doc, last.clone(), mailbox.open(0), Standard::Mop).unwrap();
        accept(
            &mut c,
            &[
                (MAX, DialogValue::Text("30".into())),
                (START, DialogValue::Text("0".into())),
                (SUPERELEVATION, DialogValue::Text("4".into())),
                (FRICTION, DialogValue::Text("0,2".into())),
                (MARKS, DialogValue::Text("5".into())),
            ],
        );
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        let again = ProfileCommand::start(&mut doc, last, mailbox.open(0), Standard::Mop).unwrap();
        let values = shown(&again.modal_dialog().unwrap());
        assert_eq!(values[MAX], DialogValue::Text("30".into()));
        assert_eq!(values[START], DialogValue::Text("0".into()));
        assert_eq!(values[SUPERELEVATION], DialogValue::Text("4".into()));
        assert_eq!(values[FRICTION], DialogValue::Text("0,2".into()));
        assert_eq!(values[MARKS], DialogValue::Text("5".into()));
    }

    #[test]
    fn without_trajectories_perfil_does_not_start() {
        let mut doc = FakeDoc::with_insunits(6);
        let error = ProfileCommand::start(
            &mut doc,
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .err()
        .unwrap();
        assert_eq!(error, "El dibujo no tiene trayectorias de Steerline.");
    }

    fn straight(length: f64) -> Path {
        Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Straight { length }],
        }
    }

    fn profile_at(settings: SpeedSettings, marks_every: f64, at: (f64, f64)) -> Profile {
        Profile {
            settings,
            marks_every,
            at: Click { x: at.0, y: at.1 },
        }
    }

    #[test]
    fn the_marks_go_every_n_metres_across_the_path_with_their_whole_speed() {
        let path = straight(100.0);
        let settings = SpeedSettings {
            start_kmh: 0.0,
            ..SpeedSettings::default()
        };
        let speeds = speed_profile(&path, &settings).unwrap();
        let all = profile_entities(
            &profile_at(settings, 10.0, (0.0, -40.0)),
            &speeds,
            &path,
            "Bus",
            "T1",
            1.0,
        );
        let found = marks(&all);
        // De 0 a 100 m, cada 10 m: 11 marcas, la primera parada.
        assert_eq!(found.len(), 11, "{found:?}");
        assert_eq!(found[0], "0 km/h");
        for (k, text) in found.iter().enumerate() {
            let shown: f64 = text.strip_suffix(" km/h").unwrap().parse().unwrap();
            let real = speeds.speed_at(k as f64 * 10.0);
            assert!(
                shown <= real + 1e-9 && shown > real - 1.0,
                "{k}: {shown} / {real}"
            );
        }
        // Cada marca cruza el recorrido (y = 0) en su s, perpendicular a él.
        let crossing: Vec<f64> = all
            .iter()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p)
                    if p.vertices.len() == 2
                        && (p.vertices[0].location.x - p.vertices[1].location.x).abs() < 1e-9
                        && p.vertices[0].location.y < 0.0
                        && p.vertices[1].location.y > 0.0 =>
                {
                    Some(p.vertices[0].location.x)
                }
                _ => None,
            })
            .collect();
        assert_eq!(crossing.len(), 11, "{crossing:?}");
        for (k, x) in crossing.iter().enumerate() {
            assert!((x - 10.0 * k as f64).abs() < 1e-9, "{x}");
        }
        // Un final que no cae en un múltiplo no lleva marca.
        let path = straight(95.0);
        let speeds = speed_profile(&path, &settings).unwrap();
        let all = profile_entities(
            &profile_at(settings, 10.0, (0.0, -40.0)),
            &speeds,
            &path,
            "Bus",
            "T1",
            1.0,
        );
        assert_eq!(marks(&all).len(), 10);
    }

    #[test]
    fn mark_texts_read_the_right_way_up() {
        for heading in [0.0, 1.0, 2.0, 3.0, -2.5, -1.0] {
            let mut path = straight(30.0);
            path.start.heading = heading;
            let settings = SpeedSettings::default();
            let speeds = speed_profile(&path, &settings).unwrap();
            let all = profile_entities(
                &profile_at(settings, 10.0, (0.0, -40.0)),
                &speeds,
                &path,
                "Bus",
                "T1",
                1.0,
            );
            for t in texts(&all) {
                assert!(t.rotation.cos() >= -1e-9, "{heading}: {}", t.rotation);
            }
        }
    }

    #[test]
    fn the_graph_has_its_origin_at_the_point_with_axes_title_and_table() {
        let path = straight(200.0);
        let settings = SpeedSettings {
            start_kmh: 20.0,
            superelevation: 0.04,
            friction: Some(0.15),
            ..SpeedSettings::default()
        };
        let speeds = speed_profile(&path, &settings).unwrap();
        let at = (500.0, 300.0);
        let all = profile_entities(
            &profile_at(settings, 10.0, at),
            &speeds,
            &path,
            "Yutong E12",
            "T1",
            1.0,
        );
        let values: Vec<String> = texts(&all).iter().map(|t| t.value.clone()).collect();
        for wanted in [
            "Perfil de velocidad – Yutong E12",
            "Recorrido (m)",
            "Velocidad (km/h)",
            "Vmáx: 50 km/h",
            "Vmín: 20 km/h",
            "Aceleración: 0,47 m/s²",
            "Desaceleración: 1,40 m/s²",
            "Peralte: 4,0 %",
            "Fricción: 0,15",
            "0",
            "200",
            "50",
        ] {
            assert!(
                values.iter().any(|v| v == wanted),
                "falta «{wanted}»: {values:?}"
            );
        }
        // Los dos ejes salen del punto: el de recorrido a lo ancho y el de
        // velocidad a lo alto.
        let axes: Vec<(f64, f64)> = all
            .iter()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p) if p.vertices.len() == 2 => {
                    let (a, b) = (&p.vertices[0].location, &p.vertices[1].location);
                    (a.x == at.0 && a.y == at.1).then_some((b.x - a.x, b.y - a.y))
                }
                _ => None,
            })
            .filter(|&(dx, dy)| dx > TICK || dy > TICK)
            .collect();
        assert_eq!(axes, vec![(GRAPH_WIDTH, 0.0), (0.0, GRAPH_HEIGHT)]);
        // La línea v(s) parte en (origen, 20 km/h) y termina en (ancho, 50 km/h).
        let curve = all
            .iter()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p) if p.vertices.len() > 2 => Some(p),
                _ => None,
            })
            .next()
            .expect("la línea v(s)");
        let first = &curve.vertices[0].location;
        let last = &curve.vertices.last().unwrap().location;
        assert!((first.x - at.0).abs() < 1e-9);
        assert!((first.y - (at.1 + 20.0 / 50.0 * GRAPH_HEIGHT)).abs() < 1e-9);
        assert!((last.x - (at.0 + GRAPH_WIDTH)).abs() < 1e-9);
        assert!((last.y - (at.1 + GRAPH_HEIGHT)).abs() < 1e-9);
        for e in &all {
            assert_eq!(e.common().layer, LAYER_SPEED);
            assert_eq!(store::id_of(e).as_deref(), Some("T1"));
        }
        let table = texts(&all)
            .into_iter()
            .find(|t| t.value == "Fricción: 0,15")
            .unwrap();
        assert!(
            table.insertion_point.y < at.1,
            "la tabla va bajo el gráfico"
        );
    }

    /// La tabla dibujada nombra la norma de la fricción del perfil.
    #[test]
    fn the_table_says_the_friction_comes_from_the_table_of_its_standard() {
        let path = straight(50.0);
        for (standard, line) in [
            (Standard::Mop, "Fricción: según la tabla MOP"),
            (Standard::Aashto, "Fricción: según la tabla AASHTO"),
            (Standard::Es31Ic, "Fricción: según la tabla 3.1-IC"),
            (Standard::FrSetra2006, "Fricción: según la tabla Sétra 2006"),
            (
                Standard::ItExtraurban,
                "Fricción: según la tabla DM 2001 extraurbane",
            ),
            (Standard::ItUrban, "Fricción: según la tabla DM 2001 urbane"),
            (Standard::JpKozorei, "Fricción: según la tabla Kozorei"),
            (Standard::KrGujo, "Fricción: según la tabla Gujo Gyuchik"),
            (Standard::CnCjj37, "Fricción: según la tabla CJJ 37-2012"),
            (
                Standard::MxNom004,
                "Fricción: según la tabla NOM-004-SEDATU-2023",
            ),
            (Standard::MxSct2018, "Fricción: según la tabla SCT 2018"),
            (Standard::PeDg2018, "Fricción: según la tabla DG-2018"),
            (Standard::BrDner1999, "Fricción: según la tabla DNER 1999"),
            (Standard::AuMrwa2026, "Fricción: según la tabla MRWA 2026"),
            (
                Standard::AuAustroads2026,
                "Fricción: según la tabla Austroads 2026",
            ),
            (Standard::SeVgu2024, "Fricción: según la tabla VGU 2024"),
            (Standard::FiLo30, "Fricción: según la tabla LO 30/2013"),
            (Standard::PlWrd24, "Fricción: según la tabla WR-D-24-2"),
            (Standard::NoV120, "Fricción: según la tabla N-V120"),
            (Standard::TwMotc2026, "Fricción: según la tabla MOTC 2026"),
            (
                Standard::DkVejregler2023,
                "Fricción: según la tabla Vejregler 2023",
            ),
            (
                Standard::CaBcMoti2019,
                "Fricción: según la tabla BC MoTI 2019",
            ),
            (Standard::KeRdm2025, "Fricción: según la tabla RDM 1.3"),
            (Standard::PyMopc2019, "Fricción: según la tabla MOPC 2019"),
            (Standard::IdPdgj2021, "Fricción: según la tabla PDGJ 2021"),
            (
                Standard::IlHanchayot2020,
                "Fricción: según la tabla Hanchayot 2020",
            ),
            (
                Standard::ZaRedBook2000,
                "Fricción: según la tabla Red Book 2000",
            ),
            (Standard::GhRdg2023, "Fricción: según la tabla RDG 2023"),
            (
                Standard::HnSoptravi1996,
                "Fricción: según la tabla SOPTRAVI 1996",
            ),
            (
                Standard::AmHhshn2022,
                "Fricción: según la tabla HHShN 32-01",
            ),
            (Standard::MzAne2019, "Fricción: según la tabla ANE 2019"),
            (Standard::UsCaHdm2023, "Fricción: según la tabla HDM 2023"),
            (Standard::TzRgdm2011, "Fricción: según la tabla RGDM 2011"),
            (Standard::ZmRda2019, "Fricción: según la tabla RDA 2019"),
            (Standard::MwLvrm2020, "Fricción: según la tabla LVRM 2020"),
            (Standard::EtEra2013, "Fricción: según la tabla ERA 2013"),
            (
                Standard::SsMrb2013,
                "Fricción: según la tabla MRB 2013 sin pavimentar",
            ),
        ] {
            let settings = SpeedSettings {
                standard,
                ..SpeedSettings::default()
            };
            let speeds = speed_profile(&path, &settings).unwrap();
            let all = profile_entities(
                &profile_at(settings, 10.0, (0.0, 0.0)),
                &speeds,
                &path,
                "Bus",
                "T1",
                1.0,
            );
            let values: Vec<String> = texts(&all).iter().map(|t| t.value.clone()).collect();
            assert!(values.contains(&line.to_string()), "{values:?}");
            assert!(values.contains(&"Peralte: 0,0 %".to_string()));
        }
    }

    /// En chino, japonés y coreano, el perfil se dibuja como en inglés: sus
    /// rótulos, su tabla y sus números.
    #[test]
    fn a_language_not_written_in_latin_script_draws_the_profile_in_english() {
        use crate::i18n::{speaking, Language};
        let path = straight(200.0);
        let drawn = |language| {
            speaking(language, || {
                [
                    SpeedSettings {
                        start_kmh: 20.0,
                        superelevation: 0.04,
                        friction: Some(0.15),
                        ..SpeedSettings::default()
                    },
                    SpeedSettings {
                        standard: Standard::JpKozorei,
                        ..SpeedSettings::default()
                    },
                ]
                .map(|settings| {
                    let speeds = speed_profile(&path, &settings).unwrap();
                    let profile = profile_at(settings, 10.0, (0.0, -40.0));
                    let all = profile_entities(&profile, &speeds, &path, "Bus", "T1", 1.0);
                    texts(&all)
                        .iter()
                        .map(|t| t.value.clone())
                        .collect::<Vec<_>>()
                })
            })
        };
        let english = drawn(Language::English);
        assert!(
            english[0].iter().any(|t| t == "Vmax: 50 km/h"),
            "{:?}",
            english[0]
        );
        for language in [Language::Chinese, Language::Japanese, Language::Korean] {
            assert_eq!(drawn(language), english, "{language:?}");
        }
    }

    #[test]
    fn a_millimetre_drawing_scales_the_profile() {
        let path = straight(100.0);
        let settings = SpeedSettings::default();
        let speeds = speed_profile(&path, &settings).unwrap();
        let profile = profile_at(settings, 10.0, (10.0, -40.0));
        let metres = profile_entities(&profile, &speeds, &path, "Bus", "T1", 1.0);
        let millimetres = profile_entities(&profile, &speeds, &path, "Bus", "T1", 1000.0);
        assert_eq!(metres.len(), millimetres.len());
        for (m, mm) in texts(&metres).into_iter().zip(texts(&millimetres)) {
            assert!((mm.insertion_point.x - 1000.0 * m.insertion_point.x).abs() < 1e-6);
            assert!((mm.insertion_point.y - 1000.0 * m.insertion_point.y).abs() < 1e-6);
            assert!((mm.height - 1000.0 * m.height).abs() < 1e-9);
        }
    }

    #[test]
    fn the_axes_carry_at_most_a_handful_of_ticks() {
        for span in [0.6, 3.0, 47.0, 100.0, 1234.0, 20_000.0] {
            let step = tick_step(span);
            assert!(step >= 1.0);
            assert!(span / step <= MAX_TICKS + 1e-9, "{span}: {step}");
        }
        assert_eq!(tick_step(100.0), 20.0);
        assert_eq!(tick_step(50.0), 10.0);
    }

    /// `doc` dibuja el perfil de `t` y su registro lo guarda tal cual.
    fn still_profiled(doc: &FakeDoc, t: &Trajectory, profile: Profile) {
        assert_eq!(t.profile, Some(profile));
        assert_eq!(store::load(doc, &t.id).unwrap().profile, Some(profile));
        let speed = on_layer(doc);
        assert!(!marks(speed.iter().copied()).is_empty());
        for e in &speed {
            assert!(
                t.entities.contains(&e.common().handle.value()),
                "quedó una vieja"
            );
        }
        assert_eq!(
            doc.doc.entities().count(),
            t.entities.len(),
            "solo las entidades nuevas"
        );
    }

    #[test]
    fn editar_vehiculo_quitar_and_a_redraw_keep_the_profile() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(
            &mut doc,
            trajectory(&[(30.0, 0.0), (60.0, 20.0), (90.0, 20.0)]),
        );
        let t = profiled(
            &mut doc,
            &t,
            &[(START, DialogValue::Text("0".into()))],
            (0.0, -60.0),
        );
        let profile = t.profile.unwrap();
        still_profiled(&doc, &t, profile);

        // Volver a dibujarla desde el registro.
        let t = crate::edit::redraw(&mut doc, &t).unwrap();
        still_profiled(&doc, &t, profile);

        // EDIT: mover el punto final.
        let mailbox = Mailbox::default();
        let mut e = EditNodes::start(&mut doc, mailbox.open(0)).unwrap();
        e.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        e.on_point([90.0, 20.0, 0.0]);
        let groups = doc.undo_groups.len();
        let t = finish(e.on_point([95.0, 25.0, 0.0]), &mailbox, &mut doc);
        assert_eq!(doc.undo_groups.len(), groups + 1);
        assert_eq!(t.clicks[2], Click { x: 95.0, y: 25.0 });
        still_profiled(&doc, &t, profile);

        // VEHICLE.
        let other = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id != t.vehicle.id)
            .unwrap();
        let mut c = ChangeVehicle::start(&mut doc, other.clone(), mailbox.open(0)).unwrap();
        let t = finish(
            c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]),
            &mailbox,
            &mut doc,
        );
        assert_eq!(t.vehicle, other);
        still_profiled(&doc, &t, profile);
        let title = format!("Perfil de velocidad – {}", other.name);
        assert!(texts(on_layer(&doc)).iter().any(|x| x.value == title));

        // REMOVE.
        let mut r = RemoveLast::start(&mut doc, mailbox.open(0)).unwrap();
        let t = finish(
            r.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]),
            &mailbox,
            &mut doc,
        );
        assert_eq!(t.clicks.len(), 2);
        still_profiled(&doc, &t, profile);
    }

    #[test]
    fn a_second_profile_replaces_the_first() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let first = profiled(&mut doc, &t, &[], (0.0, -60.0));
        let second = profiled(
            &mut doc,
            &first,
            &[
                (MAX, DialogValue::Text("30".into())),
                (START, DialogValue::Text("30".into())),
            ],
            (100.0, -60.0),
        );
        let profile = second.profile.unwrap();
        assert_eq!(profile.settings.max_kmh, 30.0);
        assert_eq!(profile.at, Click { x: 100.0, y: -60.0 });
        still_profiled(&doc, &second, profile);
        let titles = texts(on_layer(&doc))
            .iter()
            .filter(|x| x.value.starts_with("Perfil de velocidad – "))
            .count();
        assert_eq!(titles, 1, "un solo gráfico");
    }

    #[test]
    fn borrar_removes_the_profile_in_one_undo_step() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let t = profiled(&mut doc, &t, &[], (0.0, -60.0));
        assert!(!on_layer(&doc).is_empty());
        let mailbox = Mailbox::default();
        let mut d = Delete::start(&mut doc, mailbox.open(0)).unwrap();
        // Elegir una entidad del perfil también encuentra la trayectoria.
        let handle = on_layer(&doc)[0].common().handle;
        let step = d.on_object_pick(handle, [0.0; 3]);
        let CommandStep::Dispatch(line) = step else {
            panic!("{step:?}");
        };
        let Some(Ok(Command::Finish(generation))) = parse(&line) else {
            panic!("{line}");
        };
        let groups = doc.undo_groups.len();
        assert_eq!(
            apply(&mut doc, mailbox.claim(generation, 0).unwrap()),
            Ok(None)
        );
        assert_eq!(doc.undo_groups.len(), groups + 1);
        assert!(on_layer(&doc).is_empty());
        assert_eq!(doc.doc.entities().count(), 0);
        assert!(store::load(&doc, &t.id).is_err());
    }

    #[test]
    fn a_millimetre_drawing_stores_the_point_in_metres() {
        let mut doc = FakeDoc::with_insunits(4);
        let mut t = trajectory(&[(30.0, 0.0)]);
        t.meters_per_unit = 0.001;
        let t = drawn(&mut doc, t);
        let r = profiled(&mut doc, &t, &[], (5000.0, -20000.0));
        assert_eq!(r.profile.unwrap().at, Click { x: 5.0, y: -20.0 });
    }

    #[test]
    fn a_profile_that_cannot_be_computed_is_dropped_with_a_warning() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let bad = Profile {
            settings: SpeedSettings {
                superelevation: -0.1,
                friction: Some(0.05),
                ..SpeedSettings::default()
            },
            marks_every: 10.0,
            at: Click { x: 0.0, y: -60.0 },
        };
        let with_bad = Trajectory {
            profile: Some(bad),
            ..t.clone()
        };
        let r = crate::edit::redraw(&mut doc, &with_bad).expect("la trayectoria se dibuja");
        assert_eq!(r.profile, None);
        assert_eq!(store::load(&doc, &t.id).unwrap().profile, None);
        assert!(on_layer(&doc).is_empty());
        assert!(!r.entities.is_empty());
        assert_eq!(doc.doc.entities().count(), r.entities.len());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// A trajectory with reverse clicks has no speed profile: picking it says
    /// so and asks again, and nothing is written.
    #[test]
    fn a_trajectory_with_reverse_steps_gets_no_profile() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory(&[(30.0, 0.0), (10.0, 0.0)]);
        t.steering[1] = Steering::Reverse(Reverse::Straight);
        let t = drawn(&mut doc, t);
        assert!(t.has_reverse());
        let groups = doc.undo_groups.len();
        let mailbox = Mailbox::default();
        let mut c = ProfileCommand::start(
            &mut doc,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .unwrap();
        accept(&mut c, &[]);
        let step = c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(c.needs_object_pick(), "it asks for an entity again");
        assert!(
            c.prompt().starts_with(&reverse_no_profile()),
            "{}",
            c.prompt()
        );
        assert!(mailbox.is_empty());
        // And if the change comes anyway, it is refused without touching the
        // drawing.
        let error = apply(
            &mut doc,
            Change::Profile {
                before: t.clone(),
                profile: Profile {
                    settings: SpeedSettings::default(),
                    marks_every: 10.0,
                    at: Click { x: 0.0, y: -30.0 },
                },
            },
        )
        .unwrap_err();
        assert_eq!(error, reverse_no_profile());
        assert_eq!(doc.undo_groups.len(), groups);
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
        assert!(on_layer(&doc).is_empty());
    }

    /// A profiled trajectory that gains a reverse step (continued with Atrás)
    /// loses its profile when redrawn, with the reason.
    #[test]
    fn a_profile_is_dropped_when_the_trajectory_gains_a_reverse_step() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let r = profiled(&mut doc, &t, &[], (0.0, -60.0));
        assert!(r.profile.is_some());
        let mut backed = r.clone();
        let mut steps = backed.steps();
        steps.push((
            Click { x: 40.0, y: 5.0 },
            Steering::Reverse(Reverse::Straight),
        ));
        backed.set_steps(steps);
        assert!(backed.has_reverse());
        let after = crate::edit::redraw(&mut doc, &backed).expect("it is drawn");
        assert_eq!(after.profile, None);
        assert_eq!(store::load(&doc, &t.id).unwrap().profile, None);
        assert!(on_layer(&doc).is_empty());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_template_gets_a_profile_and_stays_a_template() {
        use crate::template::{template_clicks, Side, Template};
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory(&[]);
        let template = Template {
            angle_deg: 90,
            side: Side::Right,
            radius: None,
            ..Template::default()
        };
        t.set_steps(
            template_clicks(&t.vehicle, t.start, &template)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        t.template = Some(template);
        let t = drawn(&mut doc, t);
        // Entra a 50 km/h: frena y la curva del giro, al radio mínimo, manda.
        let r = profiled(&mut doc, &t, &[], (0.0, -60.0));
        assert_eq!(r.template, Some(template));
        assert!(r.profile.is_some());
        still_profiled(&doc, &r, r.profile.unwrap());
    }

    #[test]
    fn a_speed_at_a_limit_is_labelled_whole_and_never_above() {
        assert_eq!(whole(50.0), "50");
        assert_eq!(whole(49.999_999_9), "49");
        assert_eq!(whole(21.7), "21");
        assert_eq!(whole(0.0), "0");
        // El motor deja exacta la velocidad que fija la máxima.
        let path = straight(500.0);
        let settings = SpeedSettings {
            start_kmh: 0.0,
            ..SpeedSettings::default()
        };
        let speeds = speed_profile(&path, &settings).unwrap();
        assert_eq!(speeds.max_kmh, 50.0);
    }

    #[test]
    fn a_stored_profile_out_of_range_is_damaged() {
        let good = Profile {
            settings: SpeedSettings::default(),
            marks_every: 10.0,
            at: Click { x: 0.0, y: 0.0 },
        };
        assert_eq!(problem(&good), None);
        for bad in [
            Profile {
                marks_every: 0.5,
                ..good
            },
            Profile {
                at: Click {
                    x: f64::NAN,
                    y: 0.0,
                },
                ..good
            },
            Profile {
                settings: SpeedSettings {
                    superelevation: 0.2,
                    ..good.settings
                },
                ..good
            },
            Profile {
                settings: SpeedSettings {
                    friction: Some(0.9),
                    ..good.settings
                },
                ..good
            },
            Profile {
                settings: SpeedSettings {
                    start_kmh: 80.0,
                    ..good.settings
                },
                ..good
            },
        ] {
            assert!(problem(&bad).is_some(), "{bad:?}");
        }
    }
}
