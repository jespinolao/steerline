//! `STLN SIMULATE`: la trayectoria dibujada que se simula y su
//! cuadro «Simular» (velocidad, volante, peralte y fricción); al
//! aceptarlo, se simula con esos ajustes. La simulación se guarda con la
//! trayectoria y se dibuja encima, en `STEERLINE-SIMULACION`.
//!
//! Primero la trayectoria y después el cuadro, que así trae el tiempo de
//! tope a tope de su vehículo (`lock_to_lock_choice`). OCS abre el cuadro de
//! un comando de complemento solo al empezarlo o tras otro cuadro: al elegir
//! la trayectoria, el comando termina y envía `STLN SIMULATE <id>`,
//! que empieza con el cuadro de esa trayectoria. Con una trayectoria
//! seleccionada al empezar, el cuadro es el suyo, sin pedirla, como en
//! `VEHICLE`. Escribe como los demás: deja el cambio en el buzón y pide
//! `STLN FINISH <n>`, en un solo paso de deshacer.

use std::sync::{Arc, Mutex};

use codec::Handle;
use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogDef, DialogEvent, DialogResponse, DialogValue,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef};
use std::collections::HashMap;
use steerline_engine::free::FreeSteer;
use steerline_engine::side_friction::Standard;
use steerline_engine::simulation::{SimulationOptions, MISS_TOLERANCE_RANGE};

use crate::doc::Doc;
use crate::edit::{reverse_not_simulated, template_not_simulated, Catalog, Change};
use crate::lock_to_lock_choice::{LockToLockChoice, LockToLockSource};
use crate::mailbox::Ticket;
use crate::steering::{
    entered, keep_typed, number, read_speed, shown, speed_dialog, table_friction_update,
    typed_speed, with_table_friction, SPEED,
};

/// Los últimos ajustes y opciones aceptados en el cuadro «Simular» en esta
/// sesión, con la fuente del tiempo de tope a tope.
pub type LastSettings = Arc<Mutex<Option<(FreeSteer, SimulationOptions, LockToLockSource)>>>;

const MISS_TOLERANCE: &str = "miss_tolerance";

/// Un número como se lee en un aviso: sin ceros de más y con el separador
/// decimal del idioma.
fn readable(x: f64) -> String {
    crate::i18n::shortest(shown(x))
}

/// El cuadro «Simular»: el de velocidad y volante más, al final, la
/// opción avanzada de simulación: el margen de alcance de `options`.
fn simulate_dialog(
    settings: &FreeSteer,
    options: &SimulationOptions,
    error: Option<&str>,
) -> DialogDef {
    speed_dialog(settings, error).with_control(number(
        MISS_TOLERANCE,
        &tr!("simulate", "miss-tolerance"),
        options.miss_tolerance,
    ))
}

/// Las opciones enviadas en `values`; el margen ausente es el de siempre.
/// El margen debe estar entre 0,01 y 1 m.
fn read_options(values: &HashMap<String, DialogValue>) -> Result<SimulationOptions, String> {
    let defaults = SimulationOptions::default();
    let miss_tolerance = match values.get(MISS_TOLERANCE) {
        None => defaults.miss_tolerance,
        value => entered(value).ok_or_else(|| tr!("simulate", "miss-tolerance-not-a-number"))?,
    };
    let (low, high) = MISS_TOLERANCE_RANGE;
    // Holgura de redondeo en los bordes, como el resto de los rangos.
    if !(low - 1e-9..=high + 1e-9).contains(&miss_tolerance) {
        return Err(tr!(
            "simulate",
            "miss-tolerance-range",
            value = readable(miss_tolerance),
            low = readable(low),
            high = readable(high)
        ));
    }
    Ok(SimulationOptions { miss_tolerance })
}

/// Lo que se escribió de las opciones, para volver a mostrarlo tras un
/// rechazo: lo que se lee reemplaza lo de `before`.
fn typed_options(
    values: &HashMap<String, DialogValue>,
    before: &SimulationOptions,
) -> SimulationOptions {
    SimulationOptions {
        miss_tolerance: entered(values.get(MISS_TOLERANCE)).unwrap_or(before.miss_tolerance),
    }
}

/// Error al dar un punto cuando se pide elegir una entidad.
fn pick_an_entity() -> String {
    tr!("common", "pick-an-entity")
}

/// Por qué no se simula `t`: es una plantilla o tiene marcha atrás.
fn not_simulated(t: &crate::store::Trajectory) -> Option<String> {
    if t.template.is_some() {
        Some(template_not_simulated())
    } else if t.has_reverse() {
        Some(reverse_not_simulated())
    } else {
        None
    }
}

/// La línea que abre el cuadro de la trayectoria `id`.
pub(crate) fn simulate_line(id: &str) -> String {
    format!("STLN SIMULATE {id}")
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Elegir la trayectoria.
    Pick,
    /// El cuadro «Simular» de la trayectoria abierto.
    Dialog,
    /// Terminado o cancelado: nada más que mostrar.
    Closed,
}

/// `STLN SIMULATE [id]`.
pub struct SimulateCommand {
    catalog: Catalog,
    stage: Stage,
    /// La trayectoria que se simula: la seleccionada al empezar o la de
    /// `id`. Mientras se pide, ninguna.
    path: Option<crate::store::Trajectory>,
    /// Lo que muestra el cuadro: los ajustes de partida o, tras un rechazo,
    /// lo que se escribió.
    settings: FreeSteer,
    options: SimulationOptions,
    /// La fuente del tiempo de tope a tope que muestra el cuadro.
    source: LockToLockSource,
    /// La lista de esa fuente, según el vehículo de `path`.
    lock_to_lock: LockToLockChoice,
    error: Option<String>,
    /// Lo escrito en el cuadro rechazado, que vuelve a mostrarse tal cual.
    typed: Option<HashMap<String, DialogValue>>,
    note: Option<String>,
    last: LastSettings,
    ticket: Ticket<Change>,
}

impl SimulateCommand {
    /// `STLN SIMULATE`: con una trayectoria seleccionada que se
    /// simula, su cuadro; si no, primero pide la trayectoria. Sin
    /// trayectorias en el dibujo, no empieza.
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        last: LastSettings,
        ticket: Ticket<Change>,
        standard: Standard,
    ) -> Result<SimulateCommand, String> {
        let catalog = Catalog::load_some(doc)?;
        let selected = catalog
            .selected(&doc.selection())
            .filter(|t| not_simulated(t).is_none())
            .cloned();
        Ok(SimulateCommand::with(
            catalog, selected, last, ticket, standard,
        ))
    }

    /// `STLN SIMULATE <id>`, la que envía `start` al elegir la
    /// trayectoria: el cuadro de la trayectoria `id`. Lee solo esa: `start`
    /// ya avisó de las demás que no se pueden leer. No empieza si no está en
    /// el dibujo, no se puede leer o no se simula.
    pub fn for_path<D: Doc + ?Sized>(
        doc: &mut D,
        id: &str,
        last: LastSettings,
        ticket: Ticket<Change>,
        standard: Standard,
    ) -> Result<SimulateCommand, String> {
        let path = Catalog::load_one(doc, id)?;
        if let Some(why) = not_simulated(&path) {
            return Err(why);
        }
        Ok(SimulateCommand::with(
            Catalog::default(),
            Some(path),
            last,
            ticket,
            standard,
        ))
    }

    /// El cuadro de `path` o, sin ella, el comando que la pide. El cuadro
    /// abre con los últimos ajustes aceptados en la sesión (`last`) o, si no
    /// hay, los de siempre (5 km/h, la norma de 6 s, peralte 0 % y la
    /// fricción de la tabla), y con el tiempo de tope a tope de la fuente
    /// recordada para el vehículo de `path`. La fricción de la tabla es la
    /// de `standard`, la norma del dibujo.
    fn with(
        catalog: Catalog,
        path: Option<crate::store::Trajectory>,
        last: LastSettings,
        ticket: Ticket<Change>,
        standard: Standard,
    ) -> SimulateCommand {
        let (mut settings, options, remembered) = last
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .unwrap_or_default();
        let lock_to_lock = path.as_ref().map_or_else(LockToLockChoice::default, |t| {
            LockToLockChoice::of(&t.vehicle)
        });
        let (seconds, source) = lock_to_lock.opening(remembered, settings.lock_to_lock_s);
        settings.lock_to_lock_s = seconds;
        settings.standard = standard;
        SimulateCommand {
            catalog,
            stage: if path.is_some() {
                Stage::Dialog
            } else {
                Stage::Pick
            },
            path,
            settings,
            options,
            source,
            lock_to_lock,
            error: None,
            typed: None,
            note: None,
            last,
            ticket,
        }
    }
}

impl InteractiveCommand for SimulateCommand {
    fn prompt(&self) -> String {
        match self.stage {
            Stage::Dialog | Stage::Closed => tr!("simulate", "prompt"),
            Stage::Pick => {
                let ask = tr!("common", "pick-the-path");
                match &self.note {
                    Some(note) => format!("{note} {ask}"),
                    None => ask,
                }
            }
        }
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        if self.stage == Stage::Pick {
            self.note = Some(pick_an_entity());
        }
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        self.stage = Stage::Closed;
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (self.stage == Stage::Dialog).then(|| {
            let def = simulate_dialog(&self.settings, &self.options, self.error.as_deref());
            let def = match &self.typed {
                Some(typed) => {
                    with_table_friction(keep_typed(def, Some(typed)), SPEED, self.settings.standard)
                }
                None => def,
            };
            self.lock_to_lock.beside_the_seconds(def, self.source)
        })
    }

    /// Mientras se escribe o se elige, la fricción de la tabla junto a la
    /// casilla de la fricción sigue a la velocidad, y la lista de la fuente
    /// del tiempo de tope a tope y su casilla se siguen una a la otra.
    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        self.lock_to_lock
            .on_action(&event)
            .or_else(|| table_friction_update(&event, SPEED, self.settings.standard))
            .unwrap_or(DialogActionResponse::None)
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            self.stage = Stage::Closed;
            return CommandStep::Cancel;
        };
        let read = read_speed(&values, self.settings.standard);
        match read.and_then(|s| Ok((s, read_options(&values)?))) {
            Ok((settings, options)) => {
                let source = self.lock_to_lock.read(&values, settings.lock_to_lock_s);
                *self.last.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some((settings, options, source));
                self.stage = Stage::Closed;
                let Some(before) = self.path.take() else {
                    return CommandStep::Cancel;
                };
                self.ticket.post(Change::Simulate {
                    before,
                    settings,
                    options,
                })
            }
            Err(error) => {
                self.settings = typed_speed(&values, &self.settings);
                self.options = typed_options(&values, &self.options);
                self.source = self
                    .lock_to_lock
                    .read(&values, self.settings.lock_to_lock_s);
                self.error = Some(error);
                self.typed = Some(values);
                CommandStep::NeedPoint
            }
        }
    }

    fn needs_object_pick(&self) -> bool {
        self.stage == Stage::Pick
    }

    /// La trayectoria elegida termina el comando con la línea que abre su
    /// cuadro; una que no se simula deja la razón y la vuelve a pedir.
    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        if self.stage != Stage::Pick {
            return CommandStep::NeedPoint;
        }
        let picked = self
            .catalog
            .picked(handle)
            .and_then(|t| not_simulated(t).map_or(Ok(t), Err));
        match picked {
            Ok(t) => {
                let line = simulate_line(&t.id);
                self.stage = Stage::Closed;
                CommandStep::Dispatch(line)
            }
            Err(why) => {
                self.note = Some(why);
                CommandStep::NeedPoint
            }
        }
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{argument, parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::edit::apply;
    use crate::lock_to_lock_choice::{LockToLockSource, BASIS};
    use crate::mailbox::Mailbox;
    use crate::store::{self, Trajectory};
    use crate::template::{template_clicks, Side, Template};
    use ocs_plugin_api::dialog::{DialogControl, DialogValue};
    use std::collections::HashMap;
    use steerline_engine::free::Steering;
    use steerline_engine::path::{Click, Pose};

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
        }
    }

    /// La trayectoria de `clicks` con el vehículo `id` de la biblioteca.
    fn trajectory_of(id: &str, clicks: &[(f64, f64)]) -> Trajectory {
        Trajectory {
            vehicle: steerline_engine::library::builtin()
                .into_iter()
                .find(|v| v.id == id)
                .unwrap(),
            ..trajectory(clicks)
        }
    }

    /// Una plantilla de giro de 90° del vehículo `id`.
    fn template_of(id: &str) -> Trajectory {
        let mut t = trajectory_of(id, &[]);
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
        t
    }

    fn drawn(doc: &mut FakeDoc, t: Trajectory) -> Trajectory {
        apply(doc, Change::New(t)).unwrap().unwrap()
    }

    /// Lo que muestra cada casilla del cuadro, como lo envía OCS al aceptarlo.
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
                    DialogControl::Checkbox { id, default, .. } => {
                        out.insert(id.clone(), DialogValue::Bool(*default));
                    }
                    DialogControl::Choice {
                        id,
                        options,
                        default_index,
                        ..
                    } => {
                        let text = options[*default_index].clone();
                        let index = *default_index;
                        out.insert(id.clone(), DialogValue::Choice { index, text });
                    }
                    _ => {}
                }
            }
        }
        out
    }

    fn texts(def: &DialogDef) -> Vec<String> {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// El texto que muestra la casilla `wanted`, que no se escribe.
    fn label_text(def: &DialogDef, wanted: &str) -> String {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Label { id, text, .. } if id == wanted => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no está {wanted}"))
    }

    /// Lo que pide `c` al elegir la trayectoria `t`: abrir su cuadro con
    /// `STLN SIMULATE <id>`. El comando termina.
    fn pick(c: &mut SimulateCommand, t: &Trajectory) -> String {
        let step = c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        let CommandStep::Dispatch(line) = step else {
            panic!("se esperaba SIMULATE <id>: {step:?}");
        };
        assert_eq!(parse(&line), Some(Ok(Command::Simulate)), "{line}");
        assert_eq!(argument(&line), Some(t.id.as_str()), "{line}");
        assert!(c.modal_dialog().is_none() && !c.needs_object_pick());
        line
    }

    /// El cuadro «Simular» de `t` por el camino de siempre: sin nada
    /// seleccionado, el comando pide la trayectoria y, al elegir `t`, lo que
    /// envía abre el cuadro de `t`.
    fn dialog_for(
        doc: &mut FakeDoc,
        t: &Trajectory,
        last: &LastSettings,
        mailbox: &Mailbox<Change>,
    ) -> SimulateCommand {
        let mut c =
            SimulateCommand::start(doc, last.clone(), mailbox.open(0), Standard::Mop).unwrap();
        assert!(c.modal_dialog().is_none(), "primero la trayectoria");
        assert!(c.needs_object_pick());
        assert_eq!(c.prompt(), "Elija la trayectoria:");
        let line = pick(&mut c, t);
        let id = argument(&line).unwrap();
        let c = SimulateCommand::for_path(doc, id, last.clone(), mailbox.open(0), Standard::Mop)
            .unwrap();
        assert!(!c.needs_object_pick(), "la trayectoria ya está elegida");
        assert!(c.prompt().contains("«Simular»"), "{}", c.prompt());
        assert!(c.modal_dialog().is_some(), "el cuadro se abre al empezar");
        c
    }

    /// Acepta el cuadro de `c` con `change` aplicado a lo que muestra: el
    /// comando simula su trayectoria (deja el cambio en el buzón).
    fn accept(c: &mut SimulateCommand, change: &[(&str, DialogValue)]) -> CommandStep {
        let mut values = shown(&c.modal_dialog().expect("el cuadro está abierto"));
        for (k, v) in change {
            values.insert(k.to_string(), v.clone());
        }
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(c.modal_dialog().is_none(), "el cuadro no se vuelve a abrir");
        assert!(!c.needs_object_pick(), "no se pide otra trayectoria");
        step
    }

    /// Escribe lo que dejó el comando al aceptar el cuadro.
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

    /// Sin nada seleccionado, primero se elige la trayectoria y después se
    /// abre su cuadro; al aceptarlo, se simula.
    #[test]
    fn the_pick_comes_first_then_the_dialog_simulates_the_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        let def = c.modal_dialog().unwrap();
        assert_eq!(def.title, "Simular");
        let values = shown(&def);
        assert_eq!(values["speed_kmh"], DialogValue::Text("5".into()));
        assert_eq!(values["lock_to_lock_s"], DialogValue::Text("6".into()));
        assert!(mailbox.is_empty(), "nada que escribir antes de aceptar");
        let r = finish(accept(&mut c, &[]), &mailbox, &mut doc);
        assert_eq!(r.simulation, Some(FreeSteer::default()));
        assert_eq!(store::load(&doc, &t.id).unwrap(), r);
        assert_eq!(
            *last.lock().unwrap(),
            Some((
                FreeSteer::default(),
                SimulationOptions::default(),
                LockToLockSource::Standard
            ))
        );
    }

    /// Escape al pedir la trayectoria o en el cuadro no cambia nada.
    #[test]
    fn cancelling_the_pick_or_the_dialog_changes_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c =
            SimulateCommand::start(&mut doc, last.clone(), mailbox.open(0), Standard::Mop).unwrap();
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        assert!(c.modal_dialog().is_none());
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty(), "nada que escribir");
        assert_eq!(*last.lock().unwrap(), None);
        assert_eq!(store::load(&doc, &t.id).unwrap().simulation, None);
    }

    /// La nota y la simulación toman la norma del dibujo, no la de los
    /// últimos ajustes de la sesión.
    #[test]
    fn the_note_and_the_simulation_take_the_standard_of_the_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::new(std::sync::Mutex::new(Some((
            FreeSteer {
                speed_kmh: 60.0,
                ..FreeSteer::default()
            },
            SimulationOptions::default(),
            LockToLockSource::Standard,
        ))));
        let mut c =
            SimulateCommand::for_path(&mut doc, &t.id, last, mailbox.open(0), Standard::Es31Ic)
                .unwrap();
        let def = c.modal_dialog().unwrap();
        assert_eq!(
            label_text(&def, crate::steering::TABLE_FRICTION),
            "0,151 (3.1-IC, 60 km/h)"
        );
        let after = finish(accept(&mut c, &[]), &mailbox, &mut doc);
        let settings = after.simulation.expect("simulada");
        assert_eq!(settings.standard, Standard::Es31Ic);
        assert_eq!(settings.friction, None);
        assert!((settings.speed_radius() - 3600.0 / (127.0 * 0.151)).abs() < 1e-9);
    }

    /// Junto a la fricción vacía, la de la tabla a la velocidad del cuadro,
    /// que sigue a la velocidad mientras se escribe.
    #[test]
    fn the_table_friction_is_shown_and_follows_the_speed() {
        use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent};
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let last = LastSettings::new(std::sync::Mutex::new(Some((
            FreeSteer {
                speed_kmh: 30.0,
                ..FreeSteer::default()
            },
            SimulationOptions::default(),
            LockToLockSource::Standard,
        ))));
        let mut c = dialog_for(&mut doc, &t, &last, &Mailbox::default());
        let def = c.modal_dialog().unwrap();
        assert_eq!(
            label_text(&def, crate::steering::TABLE_FRICTION),
            "0,28 (MOP, 30 km/h)"
        );
        let mut values = shown(&def);
        values.insert("speed_kmh".into(), DialogValue::Text("60".into()));
        let response = c.on_dialog_action(DialogEvent {
            control_id: "speed_kmh".into(),
            action: "change".into(),
            value: Some(DialogValue::Text("60".into())),
            current_values: values,
        });
        assert_eq!(
            response,
            DialogActionResponse::UpdateValues(HashMap::from([(
                crate::steering::TABLE_FRICTION.to_string(),
                DialogValue::Text("0,17 (MOP, 60 km/h)".into())
            )]))
        );
    }

    #[test]
    fn the_dialog_offers_an_advanced_miss_margin() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let c = dialog_for(&mut doc, &t, &LastSettings::default(), &Mailbox::default());
        let def = c.modal_dialog().unwrap();
        let values = shown(&def);
        // Con coma decimal, como se escribe en castellano; el rango lo comprueba
        // `read_options`.
        assert_eq!(values[MISS_TOLERANCE], DialogValue::Text("0,05".into()));
        let controls: Vec<_> = def.rows.iter().flat_map(|r| &r.controls).collect();
        assert!(controls.iter().any(|c| matches!(c,
            DialogControl::Text { id, label, .. }
                if id == MISS_TOLERANCE && label.contains("Margen de alcance (m)"))));
        // El margen avanzado es lo último del cuadro.
        let last_control = controls
            .iter()
            .rev()
            .find(|c| !matches!(c, DialogControl::InfoText { .. }));
        assert!(
            matches!(last_control, Some(DialogControl::Text { id, .. }) if id == MISS_TOLERANCE)
        );
    }

    #[test]
    fn the_accepted_options_are_simulated_stored_and_remembered() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        let step = accept(
            &mut c,
            &[(MISS_TOLERANCE, DialogValue::Text("0,25".into()))],
        );
        let r = finish(step, &mailbox, &mut doc);
        let options = SimulationOptions {
            miss_tolerance: 0.25,
        };
        assert_eq!(r.simulation_options, options);
        assert_eq!(
            store::load(&doc, &t.id).unwrap().simulation_options,
            options
        );
        assert_eq!(
            *last.lock().unwrap(),
            Some((FreeSteer::default(), options, LockToLockSource::Standard))
        );
        // La siguiente vez el cuadro abre con ellas (la trayectoria
        // simulada tiene entidades nuevas).
        let again = dialog_for(&mut doc, &r, &last, &mailbox);
        let values = shown(&again.modal_dialog().unwrap());
        assert_eq!(values[MISS_TOLERANCE], DialogValue::Text("0,25".into()));
    }

    #[test]
    fn a_miss_margin_out_of_range_is_refused_and_the_dialog_reopens_with_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        for bad in [0.005, 1.5, -1.0, 0.0] {
            let mut values = shown(&c.modal_dialog().unwrap());
            let typed = DialogValue::Text(crate::i18n::shortest(bad));
            values.insert(MISS_TOLERANCE.into(), typed.clone());
            let step = c.on_dialog_response(DialogResponse::Submitted(values));
            assert!(matches!(step, CommandStep::NeedPoint));
            assert!(!c.needs_object_pick(), "{bad}");
            let def = c.modal_dialog().expect("vuelve a abrirse");
            assert!(
                texts(&def)
                    .iter()
                    .any(|t| t.starts_with("No se simuló: El margen de alcance")
                        && t.contains("entre 0,01 y 1 m")),
                "{bad}: {:?}",
                texts(&def)
            );
            let shown = shown(&def);
            assert_eq!(shown[MISS_TOLERANCE], typed);
            assert_eq!(*last.lock().unwrap(), None, "no se aceptó");
        }
        // Los bordes valen.
        for ok in [0.01, 1.0] {
            let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
            let typed = DialogValue::Text(crate::i18n::shortest(ok));
            let step = accept(&mut c, &[(MISS_TOLERANCE, typed)]);
            assert!(matches!(step, CommandStep::Dispatch(_)), "{ok}: {step:?}");
        }
    }

    #[test]
    fn the_dialog_opens_with_the_last_settings_of_the_session() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        accept(
            &mut c,
            &[
                ("speed_kmh", DialogValue::Text("25".into())),
                ("superelevation_pct", DialogValue::Text("4".into())),
            ],
        );
        // Los ajustes aceptados quedan para el siguiente cuadro.
        let again = dialog_for(&mut doc, &t, &last, &mailbox);
        let values = shown(&again.modal_dialog().unwrap());
        assert_eq!(values["speed_kmh"], DialogValue::Text("25".into()));
        assert_eq!(values["superelevation_pct"], DialogValue::Text("4".into()));
    }

    /// Lo escrito que no es un número vuelve tal cual tras el rechazo, y la
    /// fricción de la tabla, sin una velocidad que leer, no dice nada.
    #[test]
    fn a_refused_dialog_shows_the_text_that_is_not_a_number() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mut c = dialog_for(&mut doc, &t, &LastSettings::default(), &Mailbox::default());
        let mut values = shown(&c.modal_dialog().unwrap());
        values.insert("speed_kmh".into(), DialogValue::Text("rápido".into()));
        values.insert(MISS_TOLERANCE.into(), DialogValue::Text("poco".into()));
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::NeedPoint));
        let def = c.modal_dialog().expect("vuelve a abrirse");
        let again = shown(&def);
        assert_eq!(again["speed_kmh"], DialogValue::Text("rápido".into()));
        assert_eq!(again[MISS_TOLERANCE], DialogValue::Text("poco".into()));
        assert_eq!(label_text(&def, crate::steering::TABLE_FRICTION), "");
    }

    #[test]
    fn a_refused_dialog_reopens_with_the_reason_and_what_was_typed() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        let mut values = shown(&c.modal_dialog().unwrap());
        values.insert("speed_kmh".into(), DialogValue::Text("40".into()));
        values.insert("lock_to_lock_s".into(), DialogValue::Text("0".into()));
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(!c.needs_object_pick());
        let def = c.modal_dialog().expect("vuelve a abrirse");
        assert!(
            texts(&def)
                .iter()
                .any(|t| t.starts_with("No se simuló: El tiempo de tope a tope")),
            "{:?}",
            texts(&def)
        );
        assert_eq!(shown(&def)["speed_kmh"], DialogValue::Text("40".into()));
        assert_eq!(*last.lock().unwrap(), None, "no se aceptó");
        // Cancelar no escribe nada.
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty(), "nada que escribir");
        assert_eq!(store::load(&doc, &t.id).unwrap().simulation, None);
    }

    /// Una trayectoria con marcha atrás todavía no se simula: elegirla lo
    /// avisa y vuelve a pedir la entidad; nada se escribe.
    #[test]
    fn a_trajectory_with_reverse_steps_is_not_simulated() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory(&[(30.0, 0.0), (10.0, 0.0)]);
        t.steering[1] = Steering::Reverse(Reverse::Straight);
        let t = drawn(&mut doc, t);
        assert!(t.has_reverse());
        let mailbox = Mailbox::default();
        let mut c = SimulateCommand::start(
            &mut doc,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .unwrap();
        let step = c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(
            c.prompt().starts_with("No se simula con marcha atrás."),
            "{}",
            c.prompt()
        );
        assert!(c.needs_object_pick(), "sigue pidiendo una entidad");
        assert!(mailbox.is_empty());
        // Por su id, tampoco.
        let error = SimulateCommand::for_path(
            &mut doc,
            &t.id,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .err()
        .unwrap();
        assert_eq!(error, crate::edit::reverse_not_simulated());
        // Y si el cambio llega igual, se rechaza sin tocar el dibujo.
        let error = apply(
            &mut doc,
            Change::Simulate {
                before: t.clone(),
                settings: FreeSteer::default(),
                options: Default::default(),
            },
        )
        .unwrap_err();
        assert_eq!(error, crate::edit::reverse_not_simulated());
        assert_eq!(store::load(&doc, &t.id).unwrap().simulation, None);
    }

    /// A damaged record with a simulation and reverse steps is still drawn:
    /// the simulation is dropped, with the reason, as a bad speed profile is.
    #[test]
    fn a_stored_simulation_with_reverse_steps_is_dropped_on_redraw() {
        use steerline_engine::free::Reverse;
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = trajectory(&[(30.0, 0.0), (10.0, 0.0)]);
        t.steering[1] = Steering::Reverse(Reverse::Straight);
        let t = drawn(&mut doc, t);
        let damaged = store::Trajectory {
            simulation: Some(FreeSteer::default()),
            ..t.clone()
        };
        let r = crate::edit::redraw(&mut doc, &damaged).expect("it is drawn");
        assert_eq!(r.simulation, None);
        assert_eq!(store::load(&doc, &t.id).unwrap().simulation, None);
        assert!(!r.entities.is_empty());
        assert!(doc
            .doc
            .entities()
            .all(|e| e.common().layer != crate::draw::LAYER_SIMULATION));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_template_pick_gets_the_note_and_asks_again() {
        let mut doc = FakeDoc::with_insunits(6);
        let plain = drawn(&mut doc, trajectory(&[(30.0, 60.0)]));
        let t = drawn(&mut doc, template_of("yutong-e12"));
        let mailbox = Mailbox::default();
        let mut c = SimulateCommand::start(
            &mut doc,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .unwrap();
        let step = c.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(
            c.prompt().starts_with(&template_not_simulated()),
            "{}",
            c.prompt()
        );
        assert!(c.needs_object_pick(), "sigue pidiendo una entidad");
        assert!(mailbox.is_empty());
        // Un punto en vez de una entidad tampoco sirve.
        c.on_point([0.0; 3]);
        assert!(c.prompt().starts_with(&pick_an_entity()), "{}", c.prompt());
        pick(&mut c, &plain);
        // Por su id, la plantilla tampoco.
        let error = SimulateCommand::for_path(
            &mut doc,
            &t.id,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .err()
        .unwrap();
        assert_eq!(error, template_not_simulated());
    }

    #[test]
    fn without_trajectories_simular_does_not_start() {
        let mut doc = FakeDoc::with_insunits(6);
        let error = SimulateCommand::start(
            &mut doc,
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .err()
        .unwrap();
        assert_eq!(error, "El dibujo no tiene trayectorias de Steerline.");
    }

    /// `STLN SIMULATE <id>` con un id que no está en el dibujo no
    /// empieza.
    #[test]
    fn an_id_that_is_not_in_the_drawing_is_refused() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let error = SimulateCommand::for_path(
            &mut doc,
            "TNOESTA",
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .err()
        .unwrap();
        assert_eq!(error, "No hay una trayectoria TNOESTA en el dibujo.");
    }

    /// Una trayectoria que no se puede leer se avisa una sola vez: al pedir
    /// la trayectoria, y no de nuevo al abrir el cuadro de la elegida. Su
    /// propio id se rechaza con la razón.
    #[test]
    fn an_unreadable_path_is_reported_once() {
        let mut doc = FakeDoc::with_insunits(6);
        let good = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let mut bad = drawn(&mut doc, trajectory(&[(0.0, 30.0), (20.0, 60.0)]));
        bad.vehicle.units[0].rear_overhang = -1.5;
        store::save(&mut doc, &bad).unwrap();
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let c = dialog_for(&mut doc, &good, &last, &mailbox);
        assert_eq!(doc.errors.len(), 1, "{:?}", doc.errors);
        assert!(doc.errors[0].contains(&bad.id), "{:?}", doc.errors);
        assert!(c.modal_dialog().is_some());
        let error =
            SimulateCommand::for_path(&mut doc, &bad.id, last, mailbox.open(0), Standard::Mop)
                .err()
                .unwrap();
        assert!(
            error.contains(&bad.id) && error.contains("voladizo trasero"),
            "{error}"
        );
        assert_eq!(doc.errors.len(), 1, "{:?}", doc.errors);
    }

    /// Las opciones de la lista de la fuente del tiempo de tope a tope y la
    /// elegida.
    fn basis(def: &DialogDef) -> (Vec<String>, usize) {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Choice {
                    id,
                    options,
                    default_index,
                    ..
                } if id == BASIS => Some((options.clone(), *default_index)),
                _ => None,
            })
            .expect("la lista de la fuente del tiempo")
    }

    /// Un cambio en la casilla `control` del cuadro abierto de `c`, con lo que
    /// muestran las demás.
    fn changed(c: &mut SimulateCommand, control: &str, value: DialogValue) -> DialogActionResponse {
        let current_values = shown(&c.modal_dialog().expect("el cuadro está abierto"));
        c.on_dialog_action(DialogEvent {
            control_id: control.into(),
            action: "change".into(),
            value: Some(value),
            current_values,
        })
    }

    /// El cuadro abre en la norma, 6 s, a 5 km/h. Elegir el vehículo escribe
    /// su tiempo en la casilla como se escribe en castellano, «4,8», y la
    /// trayectoria se simula con él; escribir en la casilla elige «Otro».
    /// El cuadro siguiente abre en el vehículo.
    #[test]
    fn the_dialog_opens_on_the_standard_and_the_vehicle_fills_the_seconds() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(
            &mut doc,
            trajectory_of("ficha-dumper-cat-745", &[(30.0, 0.0), (60.0, 20.0)]),
        );
        let mailbox = Mailbox::default();
        let last = LastSettings::default();
        let mut c = dialog_for(&mut doc, &t, &last, &mailbox);
        let def = c.modal_dialog().unwrap();
        assert_eq!(
            basis(&def),
            (
                vec!["Norma: 6 s".into(), "Vehículo: 4,8 s".into(), "Otro".into()],
                0
            )
        );
        let values = shown(&def);
        assert_eq!(values["speed_kmh"], DialogValue::Text("5".into()));
        assert_eq!(values["lock_to_lock_s"], DialogValue::Text("6".into()));
        let vehicle = DialogValue::Choice {
            index: 1,
            text: "Vehículo: 4,8 s".into(),
        };
        assert_eq!(
            changed(&mut c, BASIS, vehicle.clone()),
            DialogActionResponse::UpdateValues(HashMap::from([(
                "lock_to_lock_s".to_string(),
                DialogValue::Text("4,8".into())
            )]))
        );
        let step = accept(
            &mut c,
            &[
                ("lock_to_lock_s", DialogValue::Text("4,8".into())),
                (BASIS, vehicle),
            ],
        );
        let r = finish(step, &mailbox, &mut doc);
        assert_eq!(r.simulation.map(|s| s.lock_to_lock_s), Some(4.8));
        assert_eq!(
            last.lock().unwrap().map(|(_, _, source)| source),
            Some(LockToLockSource::Vehicle)
        );

        let mut again = dialog_for(&mut doc, &r, &last, &mailbox);
        let def = again.modal_dialog().unwrap();
        assert_eq!(basis(&def).1, 1, "abre en el vehículo");
        assert_eq!(
            shown(&def)["lock_to_lock_s"],
            DialogValue::Text("4,8".into())
        );
        let typed = changed(&mut again, "lock_to_lock_s", DialogValue::Text("5".into()));
        assert_eq!(
            typed,
            DialogActionResponse::UpdateValues(HashMap::from([(
                BASIS.to_string(),
                DialogValue::Choice {
                    index: 2,
                    text: "Otro".into()
                }
            )]))
        );
        // La velocidad sigue moviendo la fricción de la tabla.
        let speed = changed(&mut again, "speed_kmh", DialogValue::Text("60".into()));
        assert_eq!(
            speed,
            DialogActionResponse::UpdateValues(HashMap::from([(
                crate::steering::TABLE_FRICTION.to_string(),
                DialogValue::Text("0,17 (MOP, 60 km/h)".into())
            )]))
        );
    }

    /// Tras un rechazo, la casilla del tiempo y la lista vuelven como se
    /// enviaron, como las demás casillas.
    #[test]
    fn a_refused_dialog_keeps_the_seconds_and_the_list_as_sent() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(
            &mut doc,
            trajectory_of("ficha-dumper-cat-745", &[(30.0, 0.0), (60.0, 20.0)]),
        );
        let mut c = dialog_for(&mut doc, &t, &LastSettings::default(), &Mailbox::default());
        for (seconds, listed, index) in [("4,8", 1, 1), ("4,80", 1, 1), ("5,5", 2, 2)] {
            let mut values = shown(&c.modal_dialog().unwrap());
            values.insert("lock_to_lock_s".into(), DialogValue::Text(seconds.into()));
            let choice = DialogValue::Choice {
                index: listed,
                text: String::new(),
            };
            values.insert(BASIS.into(), choice);
            values.insert("friction".into(), DialogValue::Text("mucha".into()));
            let step = c.on_dialog_response(DialogResponse::Submitted(values));
            assert!(matches!(step, CommandStep::NeedPoint));
            let def = c.modal_dialog().expect("vuelve a abrirse");
            assert_eq!(
                shown(&def)["lock_to_lock_s"],
                DialogValue::Text(seconds.into()),
                "{seconds}"
            );
            assert_eq!(basis(&def).1, index, "{seconds}");
        }
    }

    /// Un vehículo sin tiempo publicado no tiene «Vehículo»: la lista trae la
    /// norma y otro. Si lo recordado era el vehículo, abre en la norma; con
    /// otro vehículo que sí tiene tiempo, en el suyo.
    #[test]
    fn without_a_published_time_the_list_has_the_standard_and_other() {
        let mut doc = FakeDoc::with_insunits(6);
        let mining = drawn(
            &mut doc,
            trajectory_of("ficha-minero-cat-777-05", &[(30.0, 0.0), (60.0, 20.0)]),
        );
        let car = drawn(
            &mut doc,
            trajectory_of(
                "ficha-automovil-toyota-yaris-2022",
                &[(20.0, 0.0), (40.0, 10.0)],
            ),
        );
        let mailbox = Mailbox::default();
        let remembered = FreeSteer {
            speed_kmh: 8.0,
            lock_to_lock_s: 4.8,
            ..FreeSteer::default()
        };
        let last = LastSettings::new(std::sync::Mutex::new(Some((
            remembered,
            SimulationOptions::default(),
            LockToLockSource::Vehicle,
        ))));
        let c = dialog_for(&mut doc, &mining, &last, &mailbox);
        let def = c.modal_dialog().unwrap();
        assert_eq!(basis(&def), (vec!["Norma: 6 s".into(), "Otro".into()], 0));
        let values = shown(&def);
        assert_eq!(values["lock_to_lock_s"], DialogValue::Text("6".into()));
        assert_eq!(
            values["speed_kmh"],
            DialogValue::Text("8".into()),
            "lo demás sigue"
        );
        let c = dialog_for(&mut doc, &car, &last, &mailbox);
        let def = c.modal_dialog().unwrap();
        assert_eq!(basis(&def).1, 1, "el vehículo");
        assert_eq!(shown(&def)["lock_to_lock_s"], DialogValue::Text("4".into()));
        // «Otro» se recuerda con su tiempo.
        *last.lock().unwrap() = Some((
            FreeSteer {
                lock_to_lock_s: 5.5,
                ..FreeSteer::default()
            },
            SimulationOptions::default(),
            LockToLockSource::Other,
        ));
        let c = dialog_for(&mut doc, &mining, &last, &mailbox);
        let def = c.modal_dialog().unwrap();
        assert_eq!(basis(&def).1, 1, "otro");
        assert_eq!(
            shown(&def)["lock_to_lock_s"],
            DialogValue::Text("5,5".into())
        );
    }

    /// Con una trayectoria seleccionada al empezar, el cuadro es el suyo, sin
    /// pedirla, y al aceptarlo se simula esa.
    #[test]
    fn the_selected_trajectory_goes_straight_to_its_dialog() {
        let mut doc = FakeDoc::with_insunits(6);
        let cat = drawn(
            &mut doc,
            trajectory_of("ficha-dumper-cat-745", &[(30.0, 0.0), (60.0, 20.0)]),
        );
        let car = drawn(
            &mut doc,
            trajectory_of(
                "ficha-automovil-toyota-yaris-2022",
                &[(20.0, 0.0), (40.0, 10.0)],
            ),
        );
        doc.selected = vec![Handle::new(car.entities[0])];
        let mailbox = Mailbox::default();
        let mut c = SimulateCommand::start(
            &mut doc,
            LastSettings::default(),
            mailbox.open(0),
            Standard::Mop,
        )
        .unwrap();
        assert!(!c.needs_object_pick(), "no se pide la trayectoria");
        let def = c.modal_dialog().expect("el cuadro de la seleccionada");
        assert_eq!(basis(&def).0, ["Norma: 6 s", "Vehículo: 4 s", "Otro"]);
        let r = finish(
            accept(&mut c, &[("lock_to_lock_s", DialogValue::Text("4".into()))]),
            &mailbox,
            &mut doc,
        );
        assert_eq!(r.id, car.id);
        assert_eq!(r.simulation.map(|s| s.lock_to_lock_s), Some(4.0));
        assert_eq!(store::load(&doc, &cat.id).unwrap().simulation, None);
    }

    /// Una plantilla seleccionada no se simula: no cuenta, y se pide la
    /// trayectoria.
    #[test]
    fn a_selected_template_is_not_taken() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(
            &mut doc,
            trajectory_of("ficha-dumper-cat-745", &[(30.0, 0.0), (60.0, 20.0)]),
        );
        let t = drawn(&mut doc, template_of("ficha-automovil-toyota-yaris-2022"));
        doc.selected = vec![Handle::new(t.entities[0])];
        let c = SimulateCommand::start(
            &mut doc,
            LastSettings::default(),
            Mailbox::default().open(0),
            Standard::Mop,
        )
        .unwrap();
        assert!(c.modal_dialog().is_none());
        assert!(c.needs_object_pick());
        assert_eq!(c.prompt(), "Elija la trayectoria:");
    }
}
