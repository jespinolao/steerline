//! `STLN CLEARANCE`: la trayectoria que se compara con las soleras y los obstáculos
//! del dibujo, y su cuadro «Choques y holgura»: las capas de unas y de otros, la
//! separación que se les pide y si se dibuja la holgura. Al aceptarlo, la trayectoria
//! se redibuja con sus marcas (`clearance`).
//!
//! Como en `SIMULATE`, primero la trayectoria y después el cuadro, que trae lo que ella
//! ya compara: al elegirla, el comando termina y envía `STLN CLEARANCE <id>`. «Elegir
//! en el dibujo» cierra el cuadro, pide un objeto y vuelve con su capa en la lista. De
//! qué capa es lo que se tocó se ve en el dibujo, que un paso de un comando interactivo
//! no tiene: el comando guarda el clic (`Clicked`) y envía la misma línea, que sigue
//! donde iba.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use codec::tables::normalize_name;
use codec::Handle;
use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogRow,
    DialogValue, HorizontalAlign,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef};

use crate::clearance::{self, Clearance, Gaps};
use crate::doc::Doc;
use crate::edit::{asking, pick_an_entity, Catalog, Change};
use crate::mailbox::Ticket;
use crate::obstacles;
use crate::steering::{parsed, text, typed_number};
use crate::store::Trajectory;

const OUTLINE: &str = "outline";

/// Alto de cada lista: unas seis capas a la vista.
const LIST_HEIGHT: f32 = 140.0;

/// Con qué se compara la trayectoria: cada una de las dos listas del cuadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Curb,
    Obstacle,
}

impl Kind {
    const ALL: [Kind; 2] = [Kind::Curb, Kind::Obstacle];

    /// El id de su lista de capas.
    fn list(self) -> &'static str {
        match self {
            Kind::Curb => "curbs",
            Kind::Obstacle => "obstacles",
        }
    }

    /// El de su botón «Elegir en el dibujo».
    fn button(self) -> &'static str {
        match self {
            Kind::Curb => "pick-curb",
            Kind::Obstacle => "pick-obstacle",
        }
    }

    /// El de la casilla de su separación.
    fn gap(self) -> &'static str {
        match self {
            Kind::Curb => "curb-gap",
            Kind::Obstacle => "obstacle-gap",
        }
    }
}

/// Lo que muestra el cuadro. Las dos listas y las dos separaciones van en el orden de
/// `Kind`.
#[derive(Debug, Clone, Default, PartialEq)]
struct Form {
    /// Las capas del dibujo con alguna línea, en orden alfabético.
    offered: Vec<String>,
    /// Las elegidas. Una que ya no se ofrece sigue elegida hasta que se la quite.
    chosen: [Vec<String>; 2],
    /// Las separaciones, como están escritas.
    gaps: [String; 2],
    outline: bool,
}

/// La separación `metres` como se escribe en su casilla: al centímetro, si no tiene
/// más decimales.
fn gap_text(metres: f64) -> String {
    let cents = metres * 100.0;
    if (cents - cents.round()).abs() < 1e-6 {
        crate::i18n::fixed(metres, 2)
    } else {
        typed_number(metres)
    }
}

/// La capa `name` como se llama en `offered`: el dibujo no distingue mayúsculas.
fn named<'a>(offered: &'a [String], name: &str) -> Option<&'a String> {
    let same = |layer: &&String| normalize_name(layer) == normalize_name(name);
    offered.iter().find(same)
}

impl Form {
    fn of(clearance: &Clearance, offered: Vec<String>) -> Form {
        let known = |name: &String| named(&offered, name).unwrap_or(name).clone();
        Form {
            chosen: [&clearance.curbs, &clearance.obstacles]
                .map(|names| names.iter().map(known).collect()),
            gaps: [clearance.gaps.curbs, clearance.gaps.obstacles].map(gap_text),
            outline: clearance.outline,
            offered,
        }
    }

    /// Con lo que abre el cuadro de `t`: lo que ella ya compara; si no compara nada, lo
    /// último que se eligió en el dibujo, de lo que quede en él, y si tampoco, solo las
    /// separaciones `gaps` del usuario.
    fn opening<D: Doc + ?Sized>(doc: &D, t: &Trajectory, gaps: Gaps) -> Form {
        let offered = obstacles::layers(doc.document());
        if let Some(own) = &t.clearance {
            return Form::of(own, offered);
        }
        let mut last = clearance::load(doc).unwrap_or(Clearance {
            gaps,
            ..Clearance::default()
        });
        for layers in [&mut last.curbs, &mut last.obstacles] {
            layers.retain(|layer| named(&offered, layer).is_some());
        }
        Form::of(&last, offered)
    }

    /// La lista de `kind`, con lo elegido arriba para que se vea sin buscarlo.
    fn list(&self, kind: Kind) -> DialogControl {
        let chosen = &self.chosen[kind as usize];
        let rest = self.offered.iter().filter(|layer| !chosen.contains(layer));
        DialogControl::ListBox {
            id: kind.list().into(),
            label: match kind {
                Kind::Curb => tr!("clearance", "curbs"),
                Kind::Obstacle => tr!("clearance", "obstacles"),
            },
            options: chosen.iter().chain(rest).cloned().collect(),
            default_selected: (0..chosen.len()).collect(),
            multi_select: true,
            height: Some(LIST_HEIGHT),
        }
    }

    /// El cuadro y, si la hay, la razón por la que no se aceptó.
    fn dialog(&self, error: Option<&str>) -> DialogDef {
        let mut def = DialogDef::new(tr!("clearance", "title"))
            .submit_label(tr!("common", "ok"))
            .cancel_label(tr!("common", "cancel"))
            .width(520.0);
        if let Some(error) = error {
            def = def.with_control(DialogControl::InfoText {
                text: error.into(),
                align_h: None,
            });
        }
        for kind in Kind::ALL {
            let button = DialogControl::Button {
                id: kind.button().into(),
                label: tr!("clearance", "pick"),
                action: None,
                align_h: None,
                width: None,
            };
            def = def
                .with_control(self.list(kind))
                .with_row(DialogRow::single(button).with_align_h(HorizontalAlign::Right));
        }
        for (kind, label) in [
            (Kind::Curb, tr!("clearance", "curb-gap")),
            (Kind::Obstacle, tr!("clearance", "obstacle-gap")),
        ] {
            let typed = self.gaps[kind as usize].clone();
            def = def.with_control(text(kind.gap(), &label, typed));
        }
        def.with_control(DialogControl::Checkbox {
            id: OUTLINE.into(),
            label: tr!("clearance", "outline"),
            default: self.outline,
        })
    }

    /// Toma lo que quedó en el cuadro al cerrarse.
    fn take(&mut self, values: &HashMap<String, DialogValue>) {
        for kind in Kind::ALL {
            if let Some(DialogValue::MultiChoice { texts, .. }) = values.get(kind.list()) {
                self.chosen[kind as usize].clone_from(texts);
            }
            if let Some(DialogValue::Text(typed)) = values.get(kind.gap()) {
                self.gaps[kind as usize].clone_from(typed);
            }
        }
        if let Some(DialogValue::Bool(outline)) = values.get(OUTLINE) {
            self.outline = *outline;
        }
    }

    /// Lo que pide el cuadro; sin ninguna capa, nada. Un error si una separación no es
    /// un número de 0 a 10.
    fn clearance(&self) -> Result<Option<Clearance>, String> {
        let [curbs, obstacles] = self.chosen.clone();
        if curbs.is_empty() && obstacles.is_empty() {
            return Ok(None);
        }
        let gaps = match [&self.gaps[0], &self.gaps[1]].map(|typed| parsed(typed)) {
            [Some(curbs), Some(obstacles)] => Some(Gaps { curbs, obstacles }),
            _ => None,
        };
        let gaps = gaps
            .filter(Gaps::are_valid)
            .ok_or_else(|| tr!("clearance", "gap-range"))?;
        Ok(Some(Clearance {
            curbs,
            obstacles,
            gaps,
            outline: self.outline,
        }))
    }
}

/// Un clic en el dibujo que espera a la línea que se envió con él, para agregar su capa
/// a la lista `kind` del cuadro `form`.
pub struct Click {
    kind: Kind,
    handle: Handle,
    /// Dónde, en unidades del dibujo.
    at: (f64, f64),
    path: String,
    form: Form,
    ticket: Ticket<Change>,
}

impl Click {
    /// Si lo espera `STLN CLEARANCE <id>` en el dibujo `tab`: es de esa trayectoria y
    /// ningún otro comando de Steerline empezó después.
    pub fn is_for(&self, tab: u64, id: &str) -> bool {
        self.ticket.is_current() && self.ticket.tab() == tab && self.path == id
    }
}

/// Donde deja el comando el clic que espera.
pub type Clicked = Arc<Mutex<Option<Click>>>;

/// La línea que abre el cuadro de la trayectoria `id`.
pub(crate) fn clearance_line(id: &str) -> String {
    format!("STLN CLEARANCE {id}")
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Elegir la trayectoria.
    Path,
    /// El cuadro abierto.
    Dialog,
    /// Elegir en el dibujo algo de la capa que se agrega a una lista.
    Layer(Kind),
    /// Terminado o cancelado.
    Closed,
}

/// `STLN CLEARANCE [id]`.
pub struct ClearanceCommand {
    catalog: Catalog,
    stage: Stage,
    /// La trayectoria del cuadro. Mientras se pide, ninguna.
    path: Option<Trajectory>,
    form: Form,
    /// Por qué no se aceptó el cuadro.
    error: Option<String>,
    /// El aviso del último clic, delante de lo que se pide.
    note: Option<String>,
    /// El botón que acaba de cerrar el cuadro.
    pressed: Option<Kind>,
    clicked: Clicked,
    ticket: Ticket<Change>,
}

impl ClearanceCommand {
    /// `STLN CLEARANCE`: con una trayectoria seleccionada, su cuadro; si no, primero
    /// pide la trayectoria. Sin trayectorias en el dibujo, no empieza. `gaps` son las
    /// separaciones del usuario.
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        gaps: Gaps,
        clicked: Clicked,
        ticket: Ticket<Change>,
    ) -> Result<ClearanceCommand, String> {
        let catalog = Catalog::load_some(doc)?;
        let path = catalog.selected(&doc.selection()).cloned();
        let form = path.as_ref().map(|t| Form::opening(doc, t, gaps));
        Ok(ClearanceCommand {
            catalog,
            stage: if path.is_some() {
                Stage::Dialog
            } else {
                Stage::Path
            },
            path,
            form: form.unwrap_or_default(),
            error: None,
            note: None,
            pressed: None,
            clicked,
            ticket,
        })
    }

    /// `STLN CLEARANCE <id>`: el cuadro de la trayectoria `id` o, con el clic que se
    /// envió con la línea, el que se había cerrado para hacerlo, con esa capa en su
    /// lista. Si lo que se tocó no trae ninguna línea, se vuelve a pedir.
    pub fn for_path<D: Doc + ?Sized>(
        doc: &mut D,
        id: &str,
        gaps: Gaps,
        click: Option<Click>,
        clicked: Clicked,
        ticket: Ticket<Change>,
    ) -> Result<ClearanceCommand, String> {
        let path = Catalog::load_one(doc, id)?;
        let (mut stage, mut note) = (Stage::Dialog, None);
        let form = match click {
            None => Form::opening(doc, &path, gaps),
            Some(click) => {
                let offered = obstacles::layers(doc.document());
                let touched = obstacles::layer_at(doc.document(), click.handle, click.at);
                let layer = touched.as_deref();
                let layer = layer.and_then(|name| named(&offered, name).cloned());
                let mut form = Form {
                    offered,
                    ..click.form
                };
                let chosen = &mut form.chosen[click.kind as usize];
                match layer {
                    Some(layer) if !chosen.contains(&layer) => chosen.push(layer),
                    Some(_) => {}
                    None => {
                        stage = Stage::Layer(click.kind);
                        note = Some(match touched {
                            Some(name) => tr!("clearance", "layer-missing", layer = name.as_str()),
                            None => tr!("clearance", "picked-unread"),
                        });
                    }
                }
                form
            }
        };
        Ok(ClearanceCommand {
            catalog: Catalog::default(),
            stage,
            path: Some(path),
            form,
            error: None,
            note,
            pressed: None,
            clicked,
            ticket,
        })
    }

    /// Lo que pide el cuadro aceptado. Sin ninguna capa, quita lo que la trayectoria
    /// comparaba; si no comparaba nada, es un error.
    fn asked(&self) -> Result<Option<Clearance>, String> {
        let asked = self.form.clearance()?;
        let has = self.path.as_ref().is_some_and(|t| t.clearance.is_some());
        if asked.is_none() && !has {
            return Err(tr!("clearance", "nothing-chosen"));
        }
        Ok(asked)
    }
}

impl InteractiveCommand for ClearanceCommand {
    fn prompt(&self) -> String {
        match self.stage {
            Stage::Path => asking(&self.note, &tr!("common", "pick-the-path")),
            Stage::Layer(Kind::Curb) => asking(&self.note, &tr!("clearance", "pick-curb")),
            Stage::Layer(Kind::Obstacle) => asking(&self.note, &tr!("clearance", "pick-obstacle")),
            Stage::Dialog | Stage::Closed => tr!("clearance", "prompt"),
        }
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = (self.stage == Stage::Path).then(pick_an_entity);
        CommandStep::NeedPoint
    }

    /// Al elegir en el dibujo, vuelve al cuadro sin elegir nada; si no, termina.
    fn on_enter(&mut self) -> CommandStep {
        if matches!(self.stage, Stage::Layer(_)) {
            self.stage = Stage::Dialog;
            return CommandStep::NeedPoint;
        }
        self.stage = Stage::Closed;
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (self.stage == Stage::Dialog).then(|| self.form.dialog(self.error.as_deref()))
    }

    /// Los botones cierran el cuadro, que entrega cómo quedó, para elegir en el dibujo.
    /// A lo demás se contesta que nada cambia: lo que se contesta con `None`, OCS lo
    /// vuelve a mandar.
    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        let mut kinds = Kind::ALL.into_iter();
        self.pressed = kinds.find(|kind| kind.button() == event.control_id);
        match self.pressed {
            Some(_) => DialogActionResponse::Submit,
            None => DialogActionResponse::UpdateValues(HashMap::new()),
        }
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            self.stage = Stage::Closed;
            return CommandStep::Cancel;
        };
        self.form.take(&values);
        (self.error, self.note) = (None, None);
        if let Some(kind) = self.pressed.take() {
            self.stage = Stage::Layer(kind);
            return CommandStep::NeedPoint;
        }
        match self.asked() {
            Ok(clearance) => {
                self.stage = Stage::Closed;
                let Some(before) = self.path.take() else {
                    return CommandStep::Cancel;
                };
                self.ticket.post(Change::Clearance { before, clearance })
            }
            Err(error) => {
                self.error = Some(error);
                CommandStep::NeedPoint
            }
        }
    }

    fn needs_object_pick(&self) -> bool {
        matches!(self.stage, Stage::Path | Stage::Layer(_))
    }

    /// La trayectoria elegida, o lo que se tocó para una lista, termina el comando con
    /// la línea que abre el cuadro.
    fn on_object_pick(&mut self, handle: Handle, pt: [f64; 3]) -> CommandStep {
        let line = match (self.stage, &self.path) {
            (Stage::Path, _) => match self.catalog.picked(handle) {
                Ok(t) => clearance_line(&t.id),
                Err(why) => {
                    self.note = Some(why);
                    return CommandStep::NeedPoint;
                }
            },
            (Stage::Layer(kind), Some(t)) => {
                let click = Click {
                    kind,
                    handle,
                    at: (pt[0], pt[1]),
                    path: t.id.clone(),
                    form: self.form.clone(),
                    ticket: self.ticket.clone(),
                };
                *self.clicked.lock().unwrap_or_else(|e| e.into_inner()) = Some(click);
                clearance_line(&t.id)
            }
            _ => return CommandStep::NeedPoint,
        };
        self.stage = Stage::Closed;
        CommandStep::Dispatch(line)
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clearance::tests::{marks, path, put, side, wall, BUS};
    use crate::commands::{parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::draw::LAYER_CLASH;
    use crate::edit::apply;
    use crate::i18n::{speaking, Language};
    use crate::tests::as_shown;
    use crate::Steerline;
    use codec::entities::{Insert, Line, Text};
    use codec::tables::BlockRecord;
    use codec::types::Vector3;
    use codec::EntityType;

    /// Un dibujo con una trayectoria recta, un muro a 0,10 m de su costado y una
    /// solera al otro lado.
    fn street() -> (FakeDoc, Trajectory) {
        let mut doc = FakeDoc::with_insunits(6);
        let y = side() + 0.1;
        wall(&mut doc, "MURO", (10.0, y), (30.0, y));
        wall(&mut doc, "SOLERA", (10.0, -4.0), (30.0, -4.0));
        let t = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])));
        (doc, t.unwrap().unwrap())
    }

    /// `STLN CLEARANCE <id>` en `doc`.
    fn on(plugin: &Steerline, doc: &mut FakeDoc, id: &str) -> ClearanceCommand {
        plugin.clearance_command(doc, 0, Some(id)).unwrap()
    }

    /// La línea que envía `step`.
    fn line(step: CommandStep) -> String {
        match step {
            CommandStep::Dispatch(line) => line,
            other => panic!("se esperaba una línea: {other:?}"),
        }
    }

    /// Lo que hace `STLN FINISH` con lo que dejó `step`.
    fn finish(
        plugin: &Steerline,
        doc: &mut FakeDoc,
        step: CommandStep,
    ) -> Result<Trajectory, String> {
        let line = line(step);
        let Some(Ok(Command::Finish(generation))) = parse(&line) else {
            panic!("{line}");
        };
        let change = plugin.pending.claim(generation, 0).unwrap();
        apply(doc, change).map(Option::unwrap)
    }

    /// Lo que se ve en el cuadro, un control por línea.
    fn seen(def: &DialogDef) -> Vec<String> {
        let controls = def.rows.iter().flat_map(|r| &r.controls);
        let shown = controls.map(|control| match control {
            DialogControl::InfoText { text, .. } => text.clone(),
            DialogControl::ListBox {
                label,
                options,
                default_selected,
                multi_select: true,
                ..
            } => format!("{label} {options:?} {default_selected:?}"),
            DialogControl::Button { label, .. } => format!("[{label}]"),
            DialogControl::Text { label, default, .. } => format!("{label} {default}"),
            DialogControl::Checkbox { label, default, .. } => format!("{label}: {default}"),
            other => panic!("{other:?}"),
        });
        shown.collect()
    }

    /// Las capas elegidas en la lista `kind` del cuadro.
    fn chosen(def: &DialogDef, kind: Kind) -> Vec<String> {
        match as_shown(def).remove(kind.list()) {
            Some(DialogValue::MultiChoice { texts, .. }) => texts,
            other => panic!("{other:?}"),
        }
    }

    /// Lo que envía OCS con las capas `layers` elegidas en la lista `kind`.
    fn choose(values: &mut HashMap<String, DialogValue>, kind: Kind, layers: &[&str]) {
        let texts: Vec<String> = layers.iter().map(|l| l.to_string()).collect();
        let indices = (0..texts.len()).collect();
        let value = DialogValue::MultiChoice { indices, texts };
        assert!(values.insert(kind.list().into(), value).is_some());
    }

    fn write(values: &mut HashMap<String, DialogValue>, id: &str, typed: &str) {
        let value = DialogValue::Text(typed.into());
        assert!(values.insert(id.into(), value).is_some());
    }

    /// Pulsar el botón «Elegir en el dibujo» de `kind` con el cuadro como está en
    /// `values`, como lo corre OCS.
    fn press(
        command: &mut ClearanceCommand,
        kind: Kind,
        values: HashMap<String, DialogValue>,
    ) -> CommandStep {
        let event = DialogEvent {
            control_id: kind.button().into(),
            action: "click".into(),
            value: None,
            current_values: values.clone(),
        };
        let answer = command.on_dialog_action(event);
        assert_eq!(answer, DialogActionResponse::Submit);
        command.on_dialog_response(DialogResponse::Submitted(values))
    }

    /// El cuadro, de arriba abajo: cada lista con su botón, las dos separaciones, que
    /// parten en 0 y en 0,30 m, y la holgura sin marcar. Ofrece las capas con líneas.
    #[test]
    fn the_dialog_has_two_lists_two_clearances_and_the_outline() {
        let (mut doc, t) = street();
        let command = on(&Steerline::default(), &mut doc, &t.id);
        assert_eq!(command.prompt(), "Complete el cuadro «Choques y holgura»:");
        assert!(!command.needs_object_pick());
        let def = command.modal_dialog().unwrap();
        assert_eq!(def.title, "Choques y holgura");
        assert_eq!(def.submit_label, "Aceptar");
        assert_eq!(def.cancel_label, "Cancelar");
        assert_eq!(
            seen(&def),
            [
                r#"Soleras o bordillos (ruedas) ["MURO", "SOLERA"] []"#,
                "[Elegir en el dibujo]",
                r#"Muros y obstáculos (carrocería) ["MURO", "SOLERA"] []"#,
                "[Elegir en el dibujo]",
                "Separación a soleras (m): 0,00",
                "Separación a obstáculos (m): 0,30",
                "Dibujar la holgura: false",
            ]
        );
    }

    /// En inglés, con las palabras que da la guía. La casilla no dice «outline», que
    /// en ese catálogo es la silueta del vehículo.
    #[test]
    fn the_dialog_in_english_reads_as_the_guide_says() {
        let (mut doc, t) = street();
        let (def, prompt) = speaking(Language::English, || {
            let command = on(&Steerline::default(), &mut doc, &t.id);
            (command.modal_dialog().unwrap(), command.prompt())
        });
        assert_eq!(def.title, "Collisions and clearance");
        assert_eq!(prompt, r#"Complete the "Collisions and clearance" dialog:"#);
        assert_eq!(
            seen(&def),
            [
                r#"Curbs (wheels) ["MURO", "SOLERA"] []"#,
                "[Select in the drawing]",
                r#"Walls and obstacles (body) ["MURO", "SOLERA"] []"#,
                "[Select in the drawing]",
                "Clearance to curbs (m): 0.00",
                "Clearance to obstacles (m): 0.30",
                "Draw the clearance: false",
            ]
        );
    }

    /// Una separación se muestra al centímetro o, si tiene más decimales, entera.
    #[test]
    fn a_clearance_is_shown_to_the_centimetre_or_whole() {
        for (metres, want) in [
            (0.0, "0,00"),
            (0.3, "0,30"),
            (0.125, "0,125"),
            (10.0, "10,00"),
        ] {
            assert_eq!(gap_text(metres), want);
        }
    }

    /// Con una trayectoria seleccionada, su cuadro; si no, se pide, y la elegida
    /// termina el comando con la línea que lo abre.
    #[test]
    fn a_selected_path_opens_its_dialog_and_otherwise_it_is_asked_for() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        doc.selected = vec![Handle::new(t.entities[0])];
        let command = plugin.clearance_command(&mut doc, 0, None).unwrap();
        assert!(command.modal_dialog().is_some());

        doc.selected.clear();
        let mut command = plugin.clearance_command(&mut doc, 0, None).unwrap();
        assert!(command.modal_dialog().is_none() && command.needs_object_pick());
        assert_eq!(command.prompt(), "Elija la trayectoria:");
        assert!(matches!(
            command.on_point([1.0, 1.0, 0.0]),
            CommandStep::NeedPoint
        ));
        assert_eq!(
            command.prompt(),
            "Elija una entidad de una trayectoria. Elija la trayectoria:"
        );
        let muro = doc.doc.entities().next().unwrap().common().handle;
        let step = command.on_object_pick(muro, [20.0, 1.4, 0.0]);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert_eq!(
            command.prompt(),
            "No es una trayectoria de Steerline. Elija la trayectoria:"
        );
        let step = command.on_object_pick(Handle::new(t.entities[0]), [0.0; 3]);
        assert_eq!(line(step), format!("STLN CLEARANCE {}", t.id));
        assert!(command.modal_dialog().is_none() && !command.needs_object_pick());

        let error = plugin.clearance_command(&mut doc, 0, Some("T9")).err();
        assert!(error.unwrap().contains("T9"));
        let mut empty = FakeDoc::with_insunits(6);
        assert!(plugin.clearance_command(&mut empty, 0, None).is_err());
    }

    /// Todo lo que pasa en el cuadro se contesta: con `None`, OCS lo vuelve a mandar.
    #[test]
    fn no_action_of_the_dialog_is_left_without_an_answer() {
        let (mut doc, t) = street();
        let mut command = on(&Steerline::default(), &mut doc, &t.id);
        let def = command.modal_dialog().unwrap();
        let values = as_shown(&def);
        let mut buttons = 0;
        for control in def.rows.iter().flat_map(|r| &r.controls) {
            let id = control.id().unwrap();
            for action in ["change", "select", "toggle", "click"] {
                let answer = command.on_dialog_action(DialogEvent {
                    control_id: id.into(),
                    action: action.into(),
                    value: values.get(id).cloned(),
                    current_values: values.clone(),
                });
                if matches!(control, DialogControl::Button { .. }) {
                    assert_eq!(answer, DialogActionResponse::Submit, "{id}");
                    buttons += 1;
                } else {
                    let same = DialogActionResponse::UpdateValues(HashMap::new());
                    assert_eq!(answer, same, "{id}: {action}");
                }
            }
        }
        assert_eq!(buttons, 8, "los cuatro de cada botón");
    }

    /// Un bloque con dos líneas, en las capas «BORDE» y «EJE», puesto en (`x`, 0): a 5
    /// y a 6 m sobre el eje X.
    fn street_block(doc: &mut FakeDoc, x: f64) -> Handle {
        let at = |x: f64, y: f64| Vector3::new(x, y, 0.0);
        let mut record = BlockRecord::new("CALLE");
        record.handle = doc.doc.allocate_handle();
        let owner = record.handle;
        doc.doc.block_records.add(record).unwrap();
        for (layer, y) in [("BORDE", 5.0), ("EJE", 6.0)] {
            let mut line = Line::from_points(at(0.0, y), at(9.0, y));
            line.common.owner_handle = owner;
            put(doc, EntityType::Line(line), layer);
        }
        let insert = Insert::new("CALLE", at(x, 0.0));
        put(doc, EntityType::Insert(insert), "0")
    }

    /// «Elegir en el dibujo» cierra el cuadro, pide un objeto y vuelve con su capa en la
    /// lista de ese botón y lo demás como estaba, también lo que se escribió a medias.
    /// Dentro de un bloque, es la capa de la línea que se tocó.
    #[test]
    fn a_layer_is_taken_from_the_drawing_and_the_dialog_comes_back() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let block = street_block(&mut doc, 12.0);
        let muro = doc.doc.entities().next().unwrap().common().handle;
        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Curb, &["SOLERA"]);
        write(&mut values, Kind::Curb.gap(), "0,");
        write(&mut values, Kind::Obstacle.gap(), "0,45");
        values.insert(OUTLINE.into(), DialogValue::Bool(true));

        let step = press(&mut command, Kind::Obstacle, values);
        assert!(matches!(step, CommandStep::NeedPoint));
        assert!(command.modal_dialog().is_none() && command.needs_object_pick());
        assert_eq!(command.prompt(), "Elija un obstáculo:");
        // Un clic en el vacío vuelve a pedirlo.
        assert!(matches!(
            command.on_point([0.0, 30.0, 0.0]),
            CommandStep::NeedPoint
        ));
        assert_eq!(command.prompt(), "Elija un obstáculo:");
        let next = line(command.on_object_pick(muro, [20.0, 1.4, 0.0]));
        assert_eq!(next, format!("STLN CLEARANCE {}", t.id));
        assert!(!command.needs_object_pick());

        let mut command = on(&plugin, &mut doc, &t.id);
        let def = command.modal_dialog().unwrap();
        assert_eq!(
            seen(&def),
            [
                r#"Soleras o bordillos (ruedas) ["SOLERA", "BORDE", "EJE", "MURO"] [0]"#,
                "[Elegir en el dibujo]",
                r#"Muros y obstáculos (carrocería) ["MURO", "BORDE", "EJE", "SOLERA"] [0]"#,
                "[Elegir en el dibujo]",
                "Separación a soleras (m): 0,",
                "Separación a obstáculos (m): 0,45",
                "Dibujar la holgura: true",
            ]
        );
        for (y, layer) in [(5.2, "BORDE"), (5.9, "EJE")] {
            let step = press(&mut command, Kind::Curb, as_shown(&def));
            assert!(matches!(step, CommandStep::NeedPoint));
            assert_eq!(command.prompt(), "Elija una solera:");
            line(command.on_object_pick(block, [15.0, y, 0.0]));
            command = on(&plugin, &mut doc, &t.id);
            let def = command.modal_dialog().unwrap();
            assert_eq!(chosen(&def, Kind::Curb), ["SOLERA", layer]);
            assert_eq!(chosen(&def, Kind::Obstacle), ["MURO"]);
        }
        // Una que ya está no se repite.
        let shown = as_shown(&command.modal_dialog().unwrap());
        press(&mut command, Kind::Obstacle, shown);
        line(command.on_object_pick(muro, [20.0, 1.4, 0.0]));
        let def = on(&plugin, &mut doc, &t.id).modal_dialog().unwrap();
        assert_eq!(chosen(&def, Kind::Obstacle), ["MURO"]);
    }

    /// Con Enter, en vez de elegir, se vuelve al cuadro como estaba.
    #[test]
    fn enter_goes_back_to_the_dialog_without_choosing() {
        let (mut doc, t) = street();
        let mut command = on(&Steerline::default(), &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Obstacle, &["MURO"]);
        press(&mut command, Kind::Curb, values);
        assert!(matches!(command.on_enter(), CommandStep::NeedPoint));
        assert!(!command.needs_object_pick());
        let def = command.modal_dialog().unwrap();
        assert_eq!(chosen(&def, Kind::Obstacle), ["MURO"]);
        assert!(chosen(&def, Kind::Curb).is_empty());
        assert!(matches!(command.on_enter(), CommandStep::Cancel));
        assert!(command.modal_dialog().is_none());
    }

    /// Un objeto que no trae ninguna línea que comparar, como un texto de una capa
    /// que solo tiene textos o lo que dibujó Steerline, no elige su capa: se dice cuál es,
    /// si es del dibujo, y se vuelve a pedir.
    #[test]
    fn an_object_without_lines_is_asked_for_again() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let text = Text::with_value("CALLE", Vector3::new(5.0, 9.0, 0.0));
        let text = put(&mut doc, EntityType::Text(text), "TEXTOS");
        let muro = doc.doc.entities().next().unwrap().common().handle;
        for (nothing, why) in [
            (text, "La capa TEXTOS no tiene líneas a la vista."),
            (
                Handle::new(t.entities[0]),
                "Ese objeto no se puede comparar.",
            ),
        ] {
            let mut command = on(&plugin, &mut doc, &t.id);
            let mut values = as_shown(&command.modal_dialog().unwrap());
            write(&mut values, Kind::Curb.gap(), "0,2");
            press(&mut command, Kind::Obstacle, values);
            line(command.on_object_pick(nothing, [5.0, 9.0, 0.0]));
            let mut command = on(&plugin, &mut doc, &t.id);
            assert!(command.modal_dialog().is_none() && command.needs_object_pick());
            assert_eq!(command.prompt(), format!("{why} Elija un obstáculo:"));
            line(command.on_object_pick(muro, [20.0, 1.4, 0.0]));
            let def = on(&plugin, &mut doc, &t.id).modal_dialog().unwrap();
            assert_eq!(chosen(&def, Kind::Obstacle), ["MURO"]);
            assert!(seen(&def).contains(&"Separación a soleras (m): 0,2".to_string()));
        }
    }

    /// Un clic sirve una vez y solo a la línea que se envió con él: en su trayectoria,
    /// en su dibujo y sin otro comando de Steerline entre medio.
    #[test]
    fn a_click_only_serves_the_line_sent_with_it() {
        let (mut doc, t) = street();
        let other = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])));
        let other = other.unwrap().unwrap();
        let muro = doc.doc.entities().next().unwrap().common().handle;
        let plugin = Steerline::default();
        let clicked = |doc: &mut FakeDoc| {
            let mut command = on(&plugin, doc, &t.id);
            let values = as_shown(&command.modal_dialog().unwrap());
            press(&mut command, Kind::Obstacle, values);
            line(command.on_object_pick(muro, [20.0, 1.4, 0.0]));
        };
        let picked = |doc: &mut FakeDoc, tab: u64, id: &str| {
            let command = plugin.clearance_command(doc, tab, Some(id)).unwrap();
            chosen(&command.modal_dialog().unwrap(), Kind::Obstacle)
        };
        clicked(&mut doc);
        assert_eq!(picked(&mut doc, 0, &t.id), ["MURO"]);
        assert!(picked(&mut doc, 0, &t.id).is_empty(), "una sola vez");
        clicked(&mut doc);
        assert!(
            picked(&mut doc, 0, &other.id).is_empty(),
            "otra trayectoria"
        );
        clicked(&mut doc);
        assert!(picked(&mut doc, 7, &t.id).is_empty(), "otro dibujo");
        clicked(&mut doc);
        let _ = plugin.pending.open(0);
        assert!(picked(&mut doc, 0, &t.id).is_empty(), "otro comando");
    }

    /// Una separación que no es un número de 0 a 10 se rechaza, y el cuadro vuelve con
    /// lo que se escribió; con coma o con punto, da igual.
    #[test]
    fn a_wrong_clearance_is_refused_and_shown_as_it_was_typed() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        for (kind, typed) in [
            (Kind::Curb, "-0,1"),
            (Kind::Curb, ""),
            (Kind::Obstacle, "10,01"),
            (Kind::Obstacle, "treinta"),
        ] {
            let mut command = on(&plugin, &mut doc, &t.id);
            let mut values = as_shown(&command.modal_dialog().unwrap());
            choose(&mut values, Kind::Obstacle, &["MURO"]);
            write(&mut values, kind.gap(), typed);
            let step = command.on_dialog_response(DialogResponse::Submitted(values));
            assert!(matches!(step, CommandStep::NeedPoint), "{typed}: {step:?}");
            let def = command.modal_dialog().unwrap();
            assert_eq!(seen(&def)[0], "La separación debe ir de 0 a 10 m.");
            let shown = as_shown(&def);
            assert_eq!(
                shown.get(kind.gap()),
                Some(&DialogValue::Text(typed.into()))
            );
            assert_eq!(chosen(&def, Kind::Obstacle), ["MURO"]);
            assert!(plugin.pending.is_empty());
            // La razón se dice una vez: al volver de elegir en el dibujo ya no está.
            press(&mut command, Kind::Curb, as_shown(&def));
            assert!(matches!(command.on_enter(), CommandStep::NeedPoint));
            assert_eq!(seen(&command.modal_dialog().unwrap()), seen(&def)[1..]);
        }
        for (typed, metres) in [("0", 0.0), ("10", 10.0), ("0,25", 0.25), ("0.25", 0.25)] {
            let mut command = on(&plugin, &mut doc, &t.id);
            let mut values = as_shown(&command.modal_dialog().unwrap());
            choose(&mut values, Kind::Obstacle, &["MURO"]);
            write(&mut values, Kind::Obstacle.gap(), typed);
            let step = command.on_dialog_response(DialogResponse::Submitted(values));
            let line = line(step);
            let Some(Ok(Command::Finish(generation))) = parse(&line) else {
                panic!("{line}");
            };
            let Ok(Change::Clearance {
                clearance: Some(clearance),
                ..
            }) = plugin.pending.claim(generation, 0)
            else {
                panic!("{typed}");
            };
            assert_eq!(clearance.gaps.obstacles, metres);
        }
    }

    /// Al aceptar, la trayectoria queda con sus marcas y el dibujo recuerda lo elegido,
    /// en un solo paso de deshacer.
    #[test]
    fn accepting_marks_the_path_and_the_drawing_remembers_the_choice() {
        let (mut doc, t) = street();
        doc.undoable = true;
        let plugin = Steerline::default();
        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Curb, &["SOLERA"]);
        choose(&mut values, Kind::Obstacle, &["MURO"]);
        write(&mut values, Kind::Curb.gap(), "0,1");
        values.insert(OUTLINE.into(), DialogValue::Bool(true));
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        assert!(command.modal_dialog().is_none());
        let marked = finish(&plugin, &mut doc, step).unwrap();
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let want = Clearance {
            curbs: vec!["SOLERA".into()],
            obstacles: vec!["MURO".into()],
            gaps: Gaps {
                curbs: 0.1,
                obstacles: 0.3,
            },
            outline: true,
        };
        assert_eq!(marked.clearance, Some(want.clone()));
        assert_eq!(marks(&doc.doc, &marked).labels.len(), 2);
        assert_eq!(clearance::load(&doc), Some(want));
        doc.undo();
        assert_eq!(crate::store::load(&doc, &t.id).unwrap(), t);
        assert_eq!(clearance::load(&doc), None);
        assert!(doc.before_groups.is_empty(), "un solo paso");
    }

    /// Con las dos listas vacías, la revisión que tenía la trayectoria se quita, con sus
    /// marcas; a una que no tiene, se le pide elegir algo.
    #[test]
    fn with_both_lists_empty_the_check_is_removed() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        let step = command.on_dialog_response(DialogResponse::Submitted(values.clone()));
        assert!(matches!(step, CommandStep::NeedPoint));
        let def = command.modal_dialog().unwrap();
        assert_eq!(seen(&def)[0], "Elija soleras u obstáculos.");
        choose(&mut values, Kind::Obstacle, &["MURO"]);
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        let marked = finish(&plugin, &mut doc, step).unwrap();
        assert!(marked.clearance.is_some());

        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Obstacle, &[]);
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        let plain = finish(&plugin, &mut doc, step).unwrap();
        assert_eq!(plain.clearance, None);
        assert!(!doc.doc.entities().any(|e| e.common().layer == LAYER_CLASH));
        // El dibujo recuerda lo último que se eligió, no que se quitó.
        assert!(clearance::load(&doc).is_some());
    }

    /// El cuadro abre con lo que tiene la trayectoria; si no tiene nada, con lo último
    /// que se eligió en el dibujo, de lo que quede en él, y si tampoco, con las
    /// separaciones del usuario.
    #[test]
    fn the_dialog_opens_with_the_path_then_the_drawing_then_the_user() {
        let folder = std::env::temp_dir().join(format!(
            "steerline-choques-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let memory = folder.join("vehiculo.txt");
        let mine = Gaps {
            curbs: 0.05,
            obstacles: 0.5,
        };
        clearance::write_default(&memory.with_file_name(clearance::FILE), mine).unwrap();
        let plugin = Steerline::remembering(Some(memory));
        let (mut doc, t) = street();
        let other = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])));
        let other = other.unwrap().unwrap();
        let open = |doc: &mut FakeDoc, id: &str| on(&plugin, doc, id).modal_dialog().unwrap();
        let gaps = |def: &DialogDef| {
            let mut shown = as_shown(def);
            Kind::ALL.map(|kind| match shown.remove(kind.gap()) {
                Some(DialogValue::Text(typed)) => typed,
                other => panic!("{other:?}"),
            })
        };
        let def = open(&mut doc, &t.id);
        assert_eq!(gaps(&def), ["0,05", "0,50"], "las del usuario");
        assert!(chosen(&def, Kind::Curb).is_empty() && chosen(&def, Kind::Obstacle).is_empty());

        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&def);
        choose(&mut values, Kind::Curb, &["SOLERA"]);
        choose(&mut values, Kind::Obstacle, &["MURO", "SOLERA"]);
        write(&mut values, Kind::Obstacle.gap(), "0,7");
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        finish(&plugin, &mut doc, step).unwrap();
        let def = open(&mut doc, &other.id);
        assert_eq!(gaps(&def), ["0,05", "0,70"], "las del dibujo");
        assert_eq!(chosen(&def, Kind::Curb), ["SOLERA"]);
        assert_eq!(chosen(&def, Kind::Obstacle), ["MURO", "SOLERA"]);

        // Sin nada en la capa, a otra trayectoria no se le ofrece; la que la tenía la
        // conserva, elegida y arriba.
        let muro = doc.doc.entities().next().unwrap().common().handle;
        assert!(doc.doc.remove_entity(muro).is_some());
        let def = open(&mut doc, &other.id);
        assert_eq!(chosen(&def, Kind::Obstacle), ["SOLERA"]);
        assert!(!seen(&def)[2].contains("MURO"), "{:?}", seen(&def));
        let def = open(&mut doc, &t.id);
        assert_eq!(
            seen(&def)[2],
            r#"Muros y obstáculos (carrocería) ["MURO", "SOLERA"] [0, 1]"#
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// El dibujo no distingue mayúsculas en el nombre de una capa: la elegida es la que
    /// se ofrece, y no otra más.
    #[test]
    fn a_layer_whose_name_changed_case_is_the_same() {
        let clearance = Clearance {
            obstacles: vec!["Muro".into(), "CIERRO".into()],
            ..Clearance::default()
        };
        let offered = vec!["MURO".to_string(), "SOLERA".to_string()];
        let form = Form::of(&clearance, offered);
        assert_eq!(form.chosen[Kind::Obstacle as usize], ["MURO", "CIERRO"]);
        assert_eq!(
            seen(&form.dialog(None))[2],
            r#"Muros y obstáculos (carrocería) ["MURO", "CIERRO", "SOLERA"] [0, 1]"#
        );
    }

    /// Si la trayectoria cambió mientras el cuadro estaba abierto, no se pisa.
    #[test]
    fn a_path_that_changed_meanwhile_is_not_overwritten() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Obstacle, &["MURO"]);
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        let at = steerline_engine::path::Click { x: 0.0, y: -30.0 };
        let changed = apply(&mut doc, Change::Stamp { before: t, at });
        let changed = changed.unwrap().unwrap();
        assert!(finish(&plugin, &mut doc, step).is_err());
        assert_eq!(crate::store::load(&doc, &changed.id).unwrap(), changed);
        assert_eq!(clearance::load(&doc), None);
    }

    /// Una revisión que no tiene nada que comparar es un error y no cambia nada: ni la
    /// trayectoria, ni sus marcas, ni lo que recuerda el dibujo.
    #[test]
    fn a_check_with_nothing_to_compare_changes_nothing() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let accept = |doc: &mut FakeDoc, layer: &str| {
            let mut command = on(&plugin, doc, &t.id);
            let mut values = as_shown(&command.modal_dialog().unwrap());
            choose(&mut values, Kind::Curb, &[]);
            choose(&mut values, Kind::Obstacle, &[layer]);
            let step = command.on_dialog_response(DialogResponse::Submitted(values));
            finish(&plugin, doc, step)
        };
        let marked = accept(&mut doc, "MURO").unwrap();
        let before = marks(&doc.doc, &marked);
        let count = doc.doc.entities().count();
        let error = accept(&mut doc, "CIERRO").unwrap_err();
        assert_eq!(
            error,
            "La capa CIERRO no tiene líneas a la vista. No hay líneas en las capas elegidas."
        );
        assert_eq!(crate::store::load(&doc, &t.id).unwrap(), marked);
        assert_eq!(marks(&doc.doc, &marked), before);
        assert_eq!(doc.doc.entities().count(), count);
        let remembered = clearance::load(&doc).unwrap();
        assert_eq!(remembered.obstacles, ["MURO"]);
    }

    /// Si falta solo una parte, la revisión se hace con lo demás y se dice qué falta.
    #[test]
    fn a_check_with_a_part_missing_is_made_and_says_so() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let mut command = on(&plugin, &mut doc, &t.id);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        choose(&mut values, Kind::Obstacle, &["MURO", "CIERRO"]);
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        let marked = finish(&plugin, &mut doc, step).unwrap();
        assert_eq!(doc.errors, ["La capa CIERRO no tiene líneas a la vista."]);
        assert_eq!(marks(&doc.doc, &marked).texts(), [(30, "0,10 m")]);
    }

    /// Cancelar el cuadro termina sin dejar nada.
    #[test]
    fn cancelling_leaves_nothing() {
        let (mut doc, t) = street();
        let plugin = Steerline::default();
        let mut command = on(&plugin, &mut doc, &t.id);
        let step = command.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(step, CommandStep::Cancel));
        assert!(command.modal_dialog().is_none() && plugin.pending.is_empty());
    }
}
