//! `STLN TEMPLATE`: el cuadro «Plantilla de giro» (ángulo, lado y
//! radio), luego el punto inicial y la dirección, y una trayectoria nueva con
//! la marca de plantilla. Escribe como `Drive`: deja el trabajo en el buzón y
//! pide `STLN FINISH <n>`, así que deshacer y terminar se comportan igual.
//!
//! El ángulo y el lado son listas desplegables (`DialogControl::Choice`): el
//! ángulo solo admite los de `ANGLES`. El radio es un número en metros.

use std::collections::HashMap;

use ocs_plugin_api::dialog::{DialogControl, DialogDef, DialogResponse, DialogValue};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::free::Steering;
use steerline_engine::path::Pose;
use steerline_engine::Vehicle;

use crate::doc::Doc;
use crate::drive::MIN_DIRECTION;
use crate::edit::Change;
use crate::geometry::{first_too_long, Step};
use crate::mailbox::Ticket;
use crate::steering::{entered, keep_typed, number, radius_or_minimum, shown};
use crate::store::{self, Trajectory};
use crate::template::{template_clicks, Side, Template};
use crate::units::{self, decimal};

/// Los ángulos de giro que ofrece el cuadro, en grados.
pub const ANGLES: [u16; 7] = [30, 45, 60, 90, 120, 150, 180];
/// Posición de 90° en `ANGLES`: el ángulo por defecto.
const DEFAULT_ANGLE: usize = 3;
/// Posición de la derecha en `SIDES`: el lado por defecto.
const DEFAULT_SIDE: usize = 1;
/// Los lados, en el orden de la lista.
const SIDES: [Side; 2] = [Side::Left, Side::Right];

/// Cómo se rotula `side` en la lista.
fn side_label(side: Side) -> String {
    match side {
        Side::Left => tr!("template-dialog", "left"),
        Side::Right => tr!("template-dialog", "right"),
    }
}

fn side_options() -> Vec<String> {
    SIDES.iter().map(|&side| side_label(side)).collect()
}

const ANGLE: &str = "angle";
const SIDE: &str = "side";
const RADIUS: &str = "radius";
const ENTRY: &str = "entry";
const EXIT: &str = "exit";
const LABELS: &str = "labels";

/// Cuántas respuestas tiene «Rótulos» en el cuadro de la esquina: sí y no.
const LABEL_CHOICES: usize = 2;

/// Las respuestas de «Rótulos», en el orden de la lista: sí y no.
fn label_options() -> Vec<String> {
    vec![tr!("template-dialog", "yes"), tr!("template-dialog", "no")]
}

/// Un largo de recto de la esquina no puede ser menor que esto (m).
const MIN_LEG: f64 = 0.1;

/// El menor ángulo de una esquina, en grados. El piso del motor es 2°: un
/// clic a menos de 1° del rumbo (la mitad del barrido) se toma por un recto.
/// Con 3° el clic queda a 1,5°, con holgura.
pub(crate) const MIN_CORNER_ANGLE: f64 = 3.0;

/// Lo que muestran las casillas: posición del ángulo en `ANGLES`, del lado en
/// `SIDES` y radio (m). Las de la esquina agregan el ángulo en grados, los
/// largos de entrada y de salida (m) y la posición de «Rótulos» en
/// `LABEL_CHOICES`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fields {
    angle: usize,
    side: usize,
    radius: f64,
    angle_deg: f64,
    entry: f64,
    exit: f64,
    labels: usize,
}

impl Fields {
    fn initial(vehicle: &Vehicle) -> Fields {
        let length = crate::template::vehicle_length(vehicle);
        Fields {
            angle: DEFAULT_ANGLE,
            side: DEFAULT_SIDE,
            radius: vehicle.min_front_axle_radius(),
            angle_deg: 90.0,
            entry: shown(length),
            exit: shown(2.0 * length),
            labels: 0,
        }
    }
}

/// El cuadro «Giro en esquina»: cualquier ángulo de 1 a 180°, el lado, el
/// radio, los largos de entrada y de salida, y si lleva rótulos.
fn corner_dialog(fields: &Fields, error: Option<&str>) -> DialogDef {
    let mut def = DialogDef::new(tr!("template-dialog", "corner-title"))
        .submit_label(tr!("common", "ok"))
        .cancel_label(tr!("common", "cancel"))
        .width(480.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("template-dialog", "not-drawn", error = error),
            align_h: None,
        });
    }
    def.with_control(number(
        ANGLE,
        &tr!("template-dialog", "turn-angle"),
        fields.angle_deg,
    ))
    .with_control(DialogControl::Choice {
        id: SIDE.into(),
        label: tr!("template-dialog", "side"),
        options: side_options(),
        default_index: fields.side,
    })
    .with_control(number(
        RADIUS,
        &tr!("template-dialog", "radius"),
        fields.radius,
    ))
    .with_control(number(
        ENTRY,
        &tr!("template-dialog", "entry"),
        fields.entry,
    ))
    .with_control(number(EXIT, &tr!("template-dialog", "exit"), fields.exit))
    .with_control(DialogControl::Choice {
        id: LABELS.into(),
        label: tr!("template-dialog", "labels"),
        options: label_options(),
        default_index: fields.labels,
    })
}

fn dialog(fields: &Fields, error: Option<&str>) -> DialogDef {
    let mut def = DialogDef::new(tr!("template-dialog", "template-title"))
        .submit_label(tr!("common", "ok"))
        .cancel_label(tr!("common", "cancel"))
        .width(480.0);
    if let Some(error) = error {
        def = def.with_control(DialogControl::InfoText {
            text: tr!("template-dialog", "not-drawn", error = error),
            align_h: None,
        });
    }
    def.with_control(DialogControl::Choice {
        id: ANGLE.into(),
        label: tr!("template-dialog", "angle"),
        options: ANGLES.iter().map(|a| a.to_string()).collect(),
        default_index: fields.angle,
    })
    .with_control(DialogControl::Choice {
        id: SIDE.into(),
        label: tr!("template-dialog", "side"),
        options: side_options(),
        default_index: fields.side,
    })
    .with_control(number(
        RADIUS,
        &tr!("template-dialog", "radius"),
        fields.radius,
    ))
}

/// La posición en `ANGLES` de lo que envió el cuadro: la posición elegida en
/// la lista o, también, el ángulo en grados como número. Otra cosa se rechaza.
fn angle_index(value: Option<&DialogValue>) -> Result<usize, String> {
    let listed = || {
        ANGLES
            .iter()
            .map(|a| format!("{a}°"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match value {
        Some(DialogValue::Choice { index, .. }) if *index < ANGLES.len() => Ok(*index),
        Some(DialogValue::Number(x)) if x.is_finite() => ANGLES
            .iter()
            .position(|a| (f64::from(*a) - x).abs() < 1e-9)
            .ok_or_else(|| {
                tr!(
                    "template-dialog",
                    "angle-not-listed",
                    angle = angle_text(*x),
                    angles = listed()
                )
            }),
        _ => Err(tr!("template-dialog", "angle-listed", angles = listed())),
    }
}

fn side_index(value: Option<&DialogValue>) -> Result<usize, String> {
    match value {
        Some(DialogValue::Choice { index, .. }) if *index < SIDES.len() => Ok(*index),
        _ => Err(tr!("template-dialog", "bad-side")),
    }
}

fn radius_value(values: &HashMap<String, DialogValue>) -> Result<f64, String> {
    entered(values.get(RADIUS)).ok_or_else(|| tr!("template-dialog", "radius-not-a-number"))
}

/// Lee lo que el usuario envió. Un radio a medio centímetro del mínimo o
/// menos queda como `None` (el mínimo del vehículo); uno menor se rechaza, y
/// también el que haría un tramo de más de 2 km (el arco, o cada mitad si el
/// giro pasa de 90°, o el recto de salida).
fn read(values: &HashMap<String, DialogValue>, vehicle: &Vehicle) -> Result<Template, String> {
    let angle = angle_index(values.get(ANGLE))?;
    let side = side_index(values.get(SIDE))?;
    let typed_radius = radius_value(values)?;
    let template = Template {
        angle_deg: ANGLES[angle],
        side: SIDES[side],
        radius: radius_or_minimum(typed_radius, vehicle.min_front_axle_radius())?,
        ..Template::default()
    };
    if let Some(travel) = too_long(vehicle, &template) {
        return Err(tr!(
            "template-dialog",
            "too-long",
            radius = decimal(typed_radius),
            travel = crate::i18n::fixed(travel, 0)
        ));
    }
    Ok(template)
}

/// El largo de la casilla `id`; `what` es el sujeto de los avisos: «La
/// distancia de entrada».
fn leg_value(values: &HashMap<String, DialogValue>, id: &str, what: &str) -> Result<f64, String> {
    match entered(values.get(id)) {
        Some(x) if x < MIN_LEG => Err(tr!(
            "template-dialog",
            "leg-too-short",
            what = what,
            value = decimal(x),
            min = decimal(MIN_LEG)
        )),
        Some(x) => Ok(x),
        None => Err(tr!("steering", "not-a-number", what = what)),
    }
}

/// Un ángulo para un aviso: con dos decimales, o sin ellos si son cero.
fn angle_text(x: f64) -> String {
    let text = decimal(x);
    match text.strip_suffix("00") {
        Some(whole) if whole.ends_with([',', '.']) => whole[..whole.len() - 1].to_string(),
        _ => text,
    }
}

fn degrees_value(values: &HashMap<String, DialogValue>) -> Result<u16, String> {
    match entered(values.get(ANGLE)) {
        Some(x) => {
            let whole = x.round();
            if (x - whole).abs() > 1e-9 {
                Err(tr!(
                    "template-dialog",
                    "angle-not-whole",
                    angle = decimal(x)
                ))
            } else if !(MIN_CORNER_ANGLE..=180.0).contains(&whole) {
                Err(tr!(
                    "template-dialog",
                    "angle-range",
                    angle = angle_text(x),
                    low = crate::i18n::shortest(MIN_CORNER_ANGLE)
                ))
            } else {
                Ok(whole as u16)
            }
        }
        None => Err(tr!(
            "template-dialog",
            "angle-not-a-number",
            low = crate::i18n::shortest(MIN_CORNER_ANGLE)
        )),
    }
}

fn labels_index(value: Option<&DialogValue>) -> Result<usize, String> {
    match value {
        Some(DialogValue::Choice { index, .. }) if *index < LABEL_CHOICES => Ok(*index),
        _ => Err(tr!("template-dialog", "bad-labels")),
    }
}

/// El recorrido del primer tramo de `template` que pasa de 2 km, si lo hay;
/// no depende de dónde empiece.
fn too_long(vehicle: &Vehicle, template: &Template) -> Option<f64> {
    let probe = Pose {
        x: 0.0,
        y: 0.0,
        heading: 0.0,
    };
    let steps: Vec<Step> = template_clicks(vehicle, probe, template)
        .into_iter()
        .map(|c| (c, Steering::Arc))
        .collect();
    first_too_long(vehicle, probe, &steps).map(|(_, travel)| travel)
}

/// Lee el cuadro de la esquina. El radio nunca baja del mínimo del vehículo
/// (uno menor se rechaza; a medio centímetro del mínimo queda como el mínimo).
fn read_corner(
    values: &HashMap<String, DialogValue>,
    vehicle: &Vehicle,
) -> Result<Template, String> {
    let angle_deg = degrees_value(values)?;
    let side = side_index(values.get(SIDE))?;
    let typed_radius = radius_value(values)?;
    let template = Template {
        angle_deg,
        side: SIDES[side],
        radius: radius_or_minimum(typed_radius, vehicle.min_front_axle_radius())?,
        entry: Some(leg_value(
            values,
            ENTRY,
            &tr!("template-dialog", "the-entry"),
        )?),
        exit: Some(leg_value(
            values,
            EXIT,
            &tr!("template-dialog", "the-exit"),
        )?),
        labels: labels_index(values.get(LABELS))? == 0,
        corner: true,
    };
    if let Some(travel) = too_long(vehicle, &template) {
        return Err(tr!(
            "template-dialog",
            "corner-too-long",
            radius = decimal(typed_radius),
            travel = crate::i18n::fixed(travel, 0)
        ));
    }
    Ok(template)
}

/// Lo enviado en `values`, casilla a casilla; donde no hay un valor válido,
/// lo de `before`.
fn typed(values: &HashMap<String, DialogValue>, before: &Fields) -> Fields {
    Fields {
        angle: angle_index(values.get(ANGLE)).unwrap_or(before.angle),
        side: side_index(values.get(SIDE)).unwrap_or(before.side),
        radius: radius_value(values).unwrap_or(before.radius),
        angle_deg: entered(values.get(ANGLE)).unwrap_or(before.angle_deg),
        entry: entered(values.get(ENTRY)).unwrap_or(before.entry),
        exit: entered(values.get(EXIT)).unwrap_or(before.exit),
        labels: labels_index(values.get(LABELS)).unwrap_or(before.labels),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    Dialog,
    Start,
    Direction,
}

/// `STLN TEMPLATE`.
pub struct TemplateCommand {
    vehicle: Vehicle,
    meters_per_unit: f64,
    frame_every: f64,
    ticket: Ticket<Change>,
    stage: Stage,
    /// Lo que mostrar en las casillas: lo inicial o, tras un rechazo, lo que
    /// el usuario escribió.
    shown: Fields,
    error: Option<String>,
    /// Lo escrito en el cuadro rechazado, que vuelve a mostrarse tal cual.
    typed: Option<HashMap<String, DialogValue>>,
    template: Option<Template>,
    start: Option<Pose>,
    /// `STLN CORNER` en vez de `STLN TEMPLATE`.
    corner: bool,
    /// Error que va delante de la siguiente solicitud.
    note: Option<String>,
}

impl TemplateCommand {
    /// La plantilla de `vehicle` en el dibujo `doc`, en las unidades de una
    /// trayectoria nueva (`units::for_new_trajectory`).
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        vehicle: Vehicle,
        frame_every: f64,
        ticket: Ticket<Change>,
    ) -> TemplateCommand {
        TemplateCommand::begin(doc, vehicle, frame_every, ticket, false)
    }

    /// `STLN CORNER`: el mismo comando con el cuadro «Giro en esquina».
    pub fn start_corner<D: Doc + ?Sized>(
        doc: &mut D,
        vehicle: Vehicle,
        frame_every: f64,
        ticket: Ticket<Change>,
    ) -> TemplateCommand {
        TemplateCommand::begin(doc, vehicle, frame_every, ticket, true)
    }

    fn begin<D: Doc + ?Sized>(
        doc: &mut D,
        vehicle: Vehicle,
        frame_every: f64,
        ticket: Ticket<Change>,
        corner: bool,
    ) -> TemplateCommand {
        let meters_per_unit = units::for_new_trajectory(doc);
        TemplateCommand {
            shown: Fields::initial(&vehicle),
            corner,
            vehicle,
            meters_per_unit,
            frame_every,
            ticket,
            stage: Stage::Dialog,
            error: None,
            typed: None,
            template: None,
            start: None,
            note: None,
        }
    }

    /// La trayectoria nueva: los clics de la plantilla, todos en arco.
    fn trajectory(&self, template: Template, start: Pose) -> Trajectory {
        let clicks = template_clicks(&self.vehicle, start, &template);
        Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: self.vehicle.clone(),
            meters_per_unit: self.meters_per_unit,
            start,
            steering: vec![Steering::Arc; clicks.len()],
            nodes: Vec::new(),
            clicks,
            frame_every: self.frame_every,
            entities: Vec::new(),
            stamp: None,
            template: Some(template),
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
}

impl InteractiveCommand for TemplateCommand {
    fn prompt(&self) -> String {
        let ask = match self.stage {
            Stage::Dialog if self.corner => tr!("template-dialog", "corner-prompt"),
            Stage::Dialog => tr!("template-dialog", "template-prompt"),
            Stage::Start => tr!("template-dialog", "start-point"),
            Stage::Direction => tr!("template-dialog", "start-direction"),
        };
        match &self.note {
            Some(note) => format!("{note} {ask}"),
            None => ask,
        }
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        let Some(click) = units::in_metres(pt, self.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        match self.stage {
            Stage::Dialog => {}
            Stage::Start => {
                self.start = Some(Pose {
                    x: click.x,
                    y: click.y,
                    heading: 0.0,
                });
                self.stage = Stage::Direction;
            }
            Stage::Direction => {
                let (Some(mut start), Some(template)) = (self.start, self.template) else {
                    return CommandStep::Cancel;
                };
                let (dx, dy) = (click.x - start.x, click.y - start.y);
                if dx.hypot(dy) < MIN_DIRECTION {
                    self.note = Some(tr!("drive", "too-close-to-start"));
                } else {
                    start.heading = dy.atan2(dx);
                    return self
                        .ticket
                        .post(Change::New(self.trajectory(template, start)));
                }
            }
        }
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (self.stage == Stage::Dialog).then(|| {
            let make = if self.corner { corner_dialog } else { dialog };
            keep_typed(
                make(&self.shown, self.error.as_deref()),
                self.typed.as_ref(),
            )
        })
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            return CommandStep::Cancel;
        };
        let read = if self.corner { read_corner } else { read };
        match read(&values, &self.vehicle) {
            Ok(template) => {
                self.template = Some(template);
                self.error = None;
                self.typed = None;
                self.stage = Stage::Start;
            }
            Err(error) => {
                self.shown = typed(&values, &self.shown);
                self.error = Some(error);
                self.typed = Some(values);
            }
        }
        CommandStep::NeedPoint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{self, Command};
    use crate::doc::fake::FakeDoc;
    use crate::draw::LAYER_TEMPLATE;
    use crate::edit;
    use crate::mailbox::Mailbox;

    fn vehicle() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap()
    }

    fn choice(index: usize) -> DialogValue {
        DialogValue::Choice {
            index,
            text: String::new(),
        }
    }

    fn values(angle: usize, side: usize, radius: f64) -> HashMap<String, DialogValue> {
        HashMap::from([
            (ANGLE.to_string(), choice(angle)),
            (SIDE.to_string(), choice(side)),
            (
                RADIUS.to_string(),
                DialogValue::Text(crate::i18n::shortest(radius)),
            ),
        ])
    }

    /// Lo que el cuadro enviaría sin tocar nada.
    fn untouched(v: &Vehicle) -> HashMap<String, DialogValue> {
        values(
            DEFAULT_ANGLE,
            DEFAULT_SIDE,
            shown(v.min_front_axle_radius()),
        )
    }

    fn controls(def: &DialogDef) -> Vec<DialogControl> {
        def.rows
            .iter()
            .flat_map(|r| r.controls.iter().cloned())
            .collect()
    }

    fn command(doc: &mut FakeDoc, out: &Mailbox<Change>) -> TemplateCommand {
        TemplateCommand::start(doc, vehicle(), 5.0, out.open(0))
    }

    fn submitted(c: &mut TemplateCommand, v: HashMap<String, DialogValue>) -> CommandStep {
        c.on_dialog_response(DialogResponse::Submitted(v))
    }

    fn pt(x: f64, y: f64) -> [f64; 3] {
        [x, y, 0.0]
    }

    #[test]
    fn the_dialog_offers_angle_side_and_radius_with_the_defaults() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let c = command(&mut doc, &Mailbox::default());
        let def = c.modal_dialog().expect("el cuadro se abre primero");
        assert_eq!(def.title, "Plantilla de giro");
        let found = controls(&def);
        let angle = found.iter().find_map(|c| match c {
            DialogControl::Choice {
                label,
                options,
                default_index,
                ..
            } if label.contains("Ángulo (°)") => Some((options.clone(), *default_index)),
            _ => None,
        });
        let (options, default) = angle.expect("Ángulo (°)");
        assert_eq!(options, ["30", "45", "60", "90", "120", "150", "180"]);
        assert_eq!(options[default], "90");
        let side = found.iter().find_map(|c| match c {
            DialogControl::Choice {
                label,
                options,
                default_index,
                ..
            } if label.contains("Lado") => Some((options.clone(), *default_index)),
            _ => None,
        });
        let (options, default) = side.expect("Lado");
        assert_eq!(options, ["Izquierda", "Derecha"]);
        assert_eq!(options[default], "Derecha");
        let radius = found.iter().find_map(|c| match c {
            DialogControl::Text { label, default, .. } if label.contains("Radio (m)") => {
                crate::i18n::parse_number(default)
            }
            _ => None,
        });
        let radius = radius.expect("Radio (m)");
        assert!((radius - shown(v.min_front_axle_radius())).abs() < 1e-12);
    }

    #[test]
    fn untouched_the_dialog_reads_as_90_right_at_the_minimum() {
        let v = vehicle();
        assert_eq!(
            read(&untouched(&v), &v),
            Ok(Template {
                angle_deg: 90,
                side: Side::Right,
                radius: None,
                ..Template::default()
            })
        );
    }

    #[test]
    fn a_radius_within_half_a_centimetre_of_the_minimum_is_the_minimum() {
        let v = vehicle();
        let min = v.min_front_axle_radius();
        for radius in [min, min + 0.004, min - 0.004] {
            let t = read(&values(0, 0, radius), &v).unwrap();
            assert_eq!(t.radius, None, "{radius}");
        }
        let t = read(&values(0, 0, min + 0.5), &v).unwrap();
        assert_eq!(t.radius, Some(min + 0.5));
        assert_eq!(t.angle_deg, 30);
        assert_eq!(t.side, Side::Left);
    }

    #[test]
    fn a_radius_under_the_minimum_is_refused_with_the_reason() {
        let v = vehicle();
        let error = read(&values(3, 1, v.min_front_axle_radius() - 0.5), &v).unwrap_err();
        assert!(error.contains("menor que el mínimo"), "{error}");
    }

    #[test]
    fn an_angle_outside_the_list_is_refused() {
        let v = vehicle();
        let mut bad = values(3, 1, 10.0);
        bad.insert(ANGLE.into(), choice(7));
        assert!(read(&bad, &v).unwrap_err().contains("30°, 45°"));
        bad.insert(ANGLE.into(), DialogValue::Number(75.0));
        assert!(read(&bad, &v).unwrap_err().contains("75°"));
        bad.insert(ANGLE.into(), DialogValue::Number(120.0));
        assert_eq!(read(&bad, &v).unwrap().angle_deg, 120);
        bad.remove(ANGLE);
        assert!(read(&bad, &v).is_err());
    }

    #[test]
    fn a_radius_that_makes_a_click_pass_2_km_is_refused() {
        let v = vehicle();
        // 90°: un solo arco de r · π/2.
        let error = read(&values(3, 1, 1500.0), &v).unwrap_err();
        assert!(
            error.contains("2 km") && error.contains("1500,00"),
            "{error}"
        );
        assert_eq!(error.matches("tramo").count(), 1, "{error}");
        assert!(!error.contains("  "), "{error:?}");
        // Más de 90°: cada mitad es un clic, así que 180° admite el mismo radio
        // que 90° con la mitad de arco.
        assert!(read(&values(6, 1, 1200.0), &v).is_ok());
        assert!(read(&values(6, 1, 1500.0), &v).is_err());
        assert!(read(&values(3, 0, 1e9), &v).is_err());
        assert!(read(&values(3, 0, 1200.0), &v).is_ok());
    }

    /// El texto que trae la casilla `wanted` de `def`.
    fn text_of(def: &DialogDef, wanted: &str) -> String {
        controls(def)
            .into_iter()
            .find_map(|c| match c {
                DialogControl::Text { id, default, .. } if id == wanted => Some(default),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no está {wanted}"))
    }

    /// Lo escrito que no es un número vuelve tal cual tras el rechazo, en la
    /// plantilla y en la esquina.
    #[test]
    fn a_refusal_shows_the_text_that_is_not_a_number() {
        let mut doc = FakeDoc::with_insunits(6);
        let v = vehicle();
        let mut c = TemplateCommand::start(&mut doc, v.clone(), 5.0, Mailbox::default().open(0));
        let mut typed = untouched(&v);
        typed.insert(RADIUS.into(), DialogValue::Text("cerrado".into()));
        submitted(&mut c, typed);
        assert_eq!(text_of(&c.modal_dialog().unwrap(), RADIUS), "cerrado");
        let mut c = corner_command(&mut doc, &Mailbox::default());
        let mut typed = corner_values(60.0, 0, v.min_front_axle_radius(), 8.0, 9.0, 1);
        typed.insert(ENTRY.into(), DialogValue::Text("larga".into()));
        typed.insert(ANGLE.into(), DialogValue::Text("recto".into()));
        submitted(&mut c, typed);
        let def = c.modal_dialog().unwrap();
        assert_eq!(text_of(&def, ENTRY), "larga");
        assert_eq!(text_of(&def, ANGLE), "recto");
    }

    #[test]
    fn a_refusal_reopens_the_dialog_with_what_was_typed() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        assert!(matches!(
            submitted(&mut c, values(0, 0, 3.0)),
            CommandStep::NeedPoint
        ));
        let def = c.modal_dialog().expect("vuelve a abrirse");
        let found = controls(&def);
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::InfoText { text, .. } if text.contains("No se dibujó") && text.contains("menor")
        )));
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::Choice { id, default_index: 0, .. } if id == ANGLE
        )));
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::Choice { id, default_index: 0, .. } if id == SIDE
        )));
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::Text { id, default, .. } if id == RADIUS && default == "3"
        )));
        assert!(c.prompt().contains("Complete el cuadro"));
    }

    #[test]
    fn after_the_dialog_it_asks_for_the_start_and_the_direction_and_posts_a_template() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        assert!(matches!(
            submitted(&mut c, values(4, 0, 12.0)),
            CommandStep::NeedPoint
        ));
        assert!(c.modal_dialog().is_none());
        assert_eq!(c.prompt(), "Punto inicial:");
        assert!(matches!(c.on_point(pt(5.0, 2.0)), CommandStep::NeedPoint));
        assert_eq!(c.prompt(), "Dirección inicial:");
        // El mismo punto no da dirección.
        assert!(matches!(c.on_point(pt(5.0, 2.0)), CommandStep::NeedPoint));
        assert!(c.prompt().contains("demasiado cerca"), "{}", c.prompt());
        let step = c.on_point(pt(5.0, 12.0));
        let CommandStep::Dispatch(line) = step else {
            panic!("debía pedir terminar: {step:?}");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("«{line}» no es FINISH");
        };
        let Change::New(t) = out.claim(generation, 0).expect("quedó en el buzón") else {
            panic!("debía ser una trayectoria nueva");
        };
        let template = Template {
            angle_deg: 120,
            side: Side::Left,
            radius: Some(12.0),
            ..Template::default()
        };
        assert_eq!(t.template, Some(template));
        assert_eq!(t.vehicle, v);
        assert!((t.start.x - 5.0).abs() < 1e-12 && (t.start.y - 2.0).abs() < 1e-12);
        assert!((t.start.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(t.clicks, template_clicks(&v, t.start, &template));
        assert_eq!(t.steering, vec![Steering::Arc; t.clicks.len()]);
        assert_eq!(t.version, store::FORMAT_VERSION);
        assert!(t.stamp.is_none() && t.entities.is_empty());

        // Se dibuja con sus rótulos, en un solo paso de deshacer.
        let groups = doc.undo_groups.len();
        let drawn = edit::apply(&mut doc, Change::New(t)).unwrap().unwrap();
        assert_eq!(drawn.template, Some(template));
        assert_eq!(doc.undo_groups.len(), groups + 1);
        let labels: Vec<String> = doc
            .document()
            .entities()
            .filter_map(|e| match e {
                codec::EntityType::Text(t) => Some(t.value.clone()),
                _ => None,
            })
            .collect();
        for name in ["R rueda ext.", "R carrocería ext.", "R interior"] {
            assert!(labels.iter().any(|l| l.starts_with(name)), "{labels:?}");
        }
        assert!(LAYER_TEMPLATE.starts_with("STEERLINE"));
    }

    #[test]
    fn nothing_is_announced_after_the_dialog() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let mut c = command(&mut doc, &Mailbox::default());
        submitted(&mut c, untouched(&v));
        assert_eq!(c.prompt(), "Punto inicial:");
    }

    #[test]
    fn an_invalid_point_is_refused_and_asked_again() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let mut c = command(&mut doc, &Mailbox::default());
        submitted(&mut c, untouched(&v));
        let ask = "Punto inicial:";
        for _ in 0..2 {
            assert!(matches!(
                c.on_point(pt(f64::NAN, 0.0)),
                CommandStep::NeedPoint
            ));
            assert_eq!(c.prompt(), format!("El punto no es válido. {ask}"));
        }
        // A valid point then moves on to the direction.
        c.on_point(pt(0.0, 0.0));
        assert_eq!(c.prompt(), "Dirección inicial:");
    }

    #[test]
    fn a_millimetre_drawing_gives_the_start_in_metres() {
        let mut doc = FakeDoc::with_insunits(4);
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        submitted(&mut c, values(3, 1, 12.0));
        c.on_point(pt(10_000.0, 4_000.0));
        let CommandStep::Dispatch(line) = c.on_point(pt(10_000.0, 14_000.0)) else {
            panic!("debía pedir terminar");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let Change::New(t) = out.claim(generation, 0).unwrap() else {
            panic!("nueva");
        };
        assert!((t.start.x - 10.0).abs() < 1e-9 && (t.start.y - 4.0).abs() < 1e-9);
        assert!((t.meters_per_unit - 0.001).abs() < 1e-12);
    }

    /// Con «Metros» elegido en Configuración, la plantilla de un dibujo que
    /// declara milímetros va en metros.
    #[test]
    fn a_unit_chosen_in_the_settings_gives_the_template_its_scale() {
        let mut doc = FakeDoc::with_insunits(4);
        crate::units::save(&mut doc, crate::units::Choice::Fixed(6)).unwrap();
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        submitted(&mut c, values(3, 1, 12.0));
        c.on_point(pt(10.0, 4.0));
        let CommandStep::Dispatch(line) = c.on_point(pt(10.0, 14.0)) else {
            panic!("debía pedir terminar");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let Change::New(t) = out.claim(generation, 0).unwrap() else {
            panic!("nueva");
        };
        assert_eq!(t.meters_per_unit, 1.0);
        assert!((t.start.x - 10.0).abs() < 1e-9 && (t.start.y - 4.0).abs() < 1e-9);
    }

    #[test]
    fn cancelling_the_dialog_draws_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        assert!(out.claim(None, 0).is_err());
        assert_eq!(doc.document().entities().count(), 0);
    }

    #[test]
    fn enter_before_the_direction_cancels() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = command(&mut doc, &out);
        submitted(&mut c, untouched(&v));
        c.on_point(pt(0.0, 0.0));
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        assert_eq!(doc.document().entities().count(), 0);
    }

    fn corner_values(
        angle: f64,
        side: usize,
        radius: f64,
        entry: f64,
        exit: f64,
        labels: usize,
    ) -> HashMap<String, DialogValue> {
        HashMap::from([
            (
                ANGLE.to_string(),
                DialogValue::Text(crate::i18n::shortest(angle)),
            ),
            (SIDE.to_string(), choice(side)),
            (
                RADIUS.to_string(),
                DialogValue::Text(crate::i18n::shortest(radius)),
            ),
            (
                ENTRY.to_string(),
                DialogValue::Text(crate::i18n::shortest(entry)),
            ),
            (
                EXIT.to_string(),
                DialogValue::Text(crate::i18n::shortest(exit)),
            ),
            (LABELS.to_string(), choice(labels)),
        ])
    }

    fn corner_command(doc: &mut FakeDoc, out: &Mailbox<Change>) -> TemplateCommand {
        TemplateCommand::start_corner(doc, vehicle(), 5.0, out.open(0))
    }

    #[test]
    fn the_corner_dialog_comes_first_with_its_six_controls_and_defaults() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let c = corner_command(&mut doc, &Mailbox::default());
        assert!(c.prompt().contains("Giro en esquina"));
        let def = c.modal_dialog().expect("el cuadro se abre primero");
        assert_eq!(def.title, "Giro en esquina");
        let found = controls(&def);
        // Casillas de texto con el número escrito; el rango del ángulo lo
        // comprueba `degrees_value` (de 3 a 180°, ver más abajo).
        let number = |label: &str| {
            found.iter().find_map(|c| match c {
                DialogControl::Text {
                    label: l, default, ..
                } if l.contains(label) => crate::i18n::parse_number(default),
                _ => None,
            })
        };
        assert_eq!(number("Ángulo de giro (°)"), Some(90.0));
        let radius = number("Radio (m)").unwrap();
        assert!((radius - shown(v.min_front_axle_radius())).abs() < 1e-12);
        let length = crate::template::vehicle_length(&v);
        let entry = number("Distancia de entrada (m)").unwrap();
        let exit = number("Distancia de salida (m)").unwrap();
        assert!((entry - shown(length)).abs() < 1e-12);
        assert!((exit - shown(2.0 * length)).abs() < 1e-12);
        let choice_of = |label: &str| {
            found.iter().find_map(|c| match c {
                DialogControl::Choice {
                    label: l,
                    options,
                    default_index,
                    ..
                } if l.contains(label) => Some((options.clone(), *default_index)),
                _ => None,
            })
        };
        assert_eq!(
            choice_of("Lado"),
            Some((vec!["Izquierda".into(), "Derecha".into()], 1))
        );
        assert_eq!(
            choice_of("Rótulos"),
            Some((vec!["Sí".into(), "No".into()], 0))
        );
    }

    #[test]
    fn a_corner_reads_any_angle_and_both_lengths() {
        let v = vehicle();
        let t = read_corner(&corner_values(37.0, 0, 20.0, 7.5, 3.25, 0), &v).unwrap();
        assert_eq!(
            t,
            Template {
                angle_deg: 37,
                side: Side::Left,
                radius: Some(20.0),
                entry: Some(7.5),
                exit: Some(3.25),
                labels: true,
                corner: true,
            }
        );
        let t = read_corner(
            &corner_values(180.0, 1, v.min_front_axle_radius(), 5.0, 5.0, 1),
            &v,
        )
        .unwrap();
        assert_eq!((t.radius, t.labels, t.side), (None, false, Side::Right));
    }

    #[test]
    fn a_corner_refuses_what_cannot_be_built() {
        let v = vehicle();
        let min = v.min_front_axle_radius();
        let bad = |values| read_corner(&values, &v).unwrap_err();
        assert!(bad(corner_values(90.0, 1, min - 1.0, 5.0, 5.0, 0)).contains("menor que el mínimo"));
        assert!(bad(corner_values(0.0, 1, min, 5.0, 5.0, 0)).contains("entre 3° y 180°"));
        assert!(bad(corner_values(2.0, 1, min, 5.0, 5.0, 0)).contains("entre 3° y 180°"));
        assert!(bad(corner_values(181.0, 1, min, 5.0, 5.0, 0)).contains("entre 3° y 180°"));
        assert_eq!(
            read_corner(&corner_values(3.0, 1, min, 5.0, 5.0, 0), &v)
                .unwrap()
                .angle_deg,
            3
        );
        assert!(bad(corner_values(45.5, 1, min, 5.0, 5.0, 0)).contains("entero"));
        assert!(bad(corner_values(90.0, 1, min, 0.0, 5.0, 0)).contains("entrada"));
        assert!(bad(corner_values(90.0, 1, min, 5.0, -2.0, 0)).contains("salida"));
        assert!(bad(corner_values(90.0, 1, min, 5.0, 3000.0, 0)).contains("2 km"));
        assert!(bad(corner_values(90.0, 1, 1500.0, 5.0, 5.0, 0)).contains("2 km"));
        let mut missing = corner_values(90.0, 1, min, 5.0, 5.0, 0);
        missing.remove(ENTRY);
        assert!(bad(missing).contains("entrada"));
    }

    #[test]
    fn a_corner_refusal_reopens_the_dialog_with_what_was_typed() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut c = corner_command(&mut doc, &Mailbox::default());
        submitted(&mut c, corner_values(60.0, 0, 3.0, 8.0, 9.0, 1));
        let found = controls(&c.modal_dialog().expect("vuelve a abrirse"));
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::InfoText { text, .. } if text.contains("No se dibujó") && text.contains("menor")
        )));
        for (id, want) in [(ANGLE, 60.0), (RADIUS, 3.0), (ENTRY, 8.0), (EXIT, 9.0)] {
            assert!(
                found.iter().any(|c| matches!(
                    c,
                    DialogControl::Text { id: i, default, .. }
                        if i == id && crate::i18n::parse_number(default) == Some(want)
                )),
                "{id}"
            );
        }
        assert!(found.iter().any(|c| matches!(
            c,
            DialogControl::Choice { id, default_index: 1, .. } if id == LABELS
        )));
    }

    #[test]
    fn a_corner_is_drawn_with_its_labels_in_one_undo_step() {
        let v = vehicle();
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = corner_command(&mut doc, &out);
        submitted(&mut c, corner_values(60.0, 0, 15.0, 10.0, 6.0, 0));
        assert_eq!(c.prompt(), "Punto inicial:");
        c.on_point(pt(5.0, 2.0));
        let CommandStep::Dispatch(line) = c.on_point(pt(5.0, 12.0)) else {
            panic!("debía pedir terminar");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let Change::New(t) = out.claim(generation, 0).unwrap() else {
            panic!("nueva");
        };
        let template = t.template.unwrap();
        assert!(template.corner && template.labels);
        assert_eq!(t.clicks, template_clicks(&v, t.start, &template));
        let groups = doc.undo_groups.len();
        edit::apply(&mut doc, Change::New(t)).unwrap().unwrap();
        assert_eq!(doc.undo_groups.len(), groups + 1);
        let labels: Vec<String> = doc
            .document()
            .entities()
            .filter_map(|e| match e {
                codec::EntityType::Text(t) => Some(t.value.clone()),
                _ => None,
            })
            .collect();
        for starts in [
            "Giro de 60°",
            "R eje delantero 15,00 m",
            "R rueda tras. int. ",
            "Entrada 10,00 m",
            "Salida 6,00 m",
            "R rueda ext.",
            "R carrocería ext.",
            "R interior",
        ] {
            assert!(
                labels.iter().any(|l| l.starts_with(starts)),
                "{starts}: {labels:?}"
            );
        }
    }

    #[test]
    fn a_corner_without_labels_draws_only_the_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let mut c = corner_command(&mut doc, &out);
        submitted(&mut c, corner_values(90.0, 1, 20.0, 10.0, 10.0, 1));
        c.on_point(pt(0.0, 0.0));
        let CommandStep::Dispatch(line) = c.on_point(pt(10.0, 0.0)) else {
            panic!("terminar");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let change = out.claim(generation, 0).unwrap();
        edit::apply(&mut doc, change).unwrap().unwrap();
        assert!(doc
            .document()
            .entities()
            .all(|e| e.common().layer != LAYER_TEMPLATE));
    }
}
