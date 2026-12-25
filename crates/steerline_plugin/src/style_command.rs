//! La sección «Estilo» del cuadro «Configuración de Steerline»
//! (`settings_command`, que abren la tuerca y `STLN STYLE`): el color,
//! el tipo de línea y el grosor de cada componente de las trayectorias, el
//! relleno de la huella y las siluetas por distancia. Al aceptar el cuadro,
//! un estilo nuevo se guarda en el dibujo y redibuja todas sus trayectorias
//! en un solo paso de deshacer.
//!
//! Los botones «Guardar como predeterminado» y «Usar el predeterminado»
//! guardan lo que muestra la sección en el archivo del usuario y lo cargan
//! en ella; nada cambia en el dibujo hasta aceptar el cuadro.

use std::collections::HashMap;
use std::path::PathBuf;

use ocs_plugin_api::dialog::{DialogControl, DialogEvent, DialogRow, DialogValue};

use crate::doc::Doc;
use crate::style::{
    self, Fill, Pen, Style, COMPONENTS, CONTINUOUS, MAX_TRANSPARENCY, PATTERNS, WEIGHTS,
};

const FILL: &str = "fill";
const TRANSPARENCY: &str = "fill_transparency";
const SPACING: &str = "hatch_spacing";
const EVERY: &str = "silhouettes_every";
/// Botón que guarda lo que muestra la sección como estilo predeterminado.
pub const SAVE_DEFAULT: &str = "save_default";
/// Botón que carga en la sección el estilo predeterminado.
pub const LOAD_DEFAULT: &str = "load_default";

/// Por capa, como lo escribe OCS en el idioma de Steerline.
fn by_layer() -> String {
    tr!("style-dialog", "by-layer")
}

/// Por capa con el nombre que usa OCS en todos los idiomas.
const BY_LAYER_KEY: &str = "ByLayer";

/// Las opciones del relleno, en el orden de `fill_index`: ninguno, sólido y
/// un achurado por cada uno de `PATTERNS`.
fn fill_options() -> Vec<String> {
    [tr!("style-dialog", "no-fill"), tr!("style-dialog", "solid")]
        .into_iter()
        .chain(
            PATTERNS
                .iter()
                .map(|&pattern| tr!("style-dialog", "hatch", pattern = pattern)),
        )
        .collect()
}

fn color_id(key: &str) -> String {
    format!("{key}_color")
}
fn linetype_id(key: &str) -> String {
    format!("{key}_linetype")
}
fn weight_id(key: &str) -> String {
    format!("{key}_weight")
}

/// Las opciones de grosor: por capa y los grosores de OCS en mm.
fn weight_options() -> Vec<String> {
    std::iter::once(by_layer())
        .chain(
            WEIGHTS
                .iter()
                .map(|&w| format!("{} mm", crate::i18n::fixed(f64::from(w) / 100.0, 2))),
        )
        .collect()
}

/// El índice de `fill` en `fill_options`.
fn fill_index(fill: &Fill) -> usize {
    match fill {
        Fill::None => 0,
        Fill::Solid => 1,
        Fill::Hatch { pattern } => PATTERNS
            .iter()
            .position(|p| p == pattern)
            .map_or(0, |i| 2 + i),
    }
}

/// La sección «Estilo»: lo que muestra y lo que se escribió en ella.
pub struct StyleSection {
    /// El estilo que muestra la sección.
    shown: Style,
    /// Lo escrito en el cuadro, que se vuelve a mostrar tras un rechazo.
    typed: Option<HashMap<String, DialogValue>>,
    /// Los tipos de línea del dibujo que se pueden elegir, además de por capa
    /// y continua.
    linetypes: Vec<String>,
    /// Por qué no se aceptó lo último, o no se pudo guardar o cargar el
    /// estilo predeterminado.
    error: Option<String>,
    /// El archivo del estilo predeterminado.
    default_file: Option<PathBuf>,
}

impl StyleSection {
    /// La sección con el estilo del dibujo (o el por defecto, todo por capa,
    /// si no tiene uno).
    pub fn of<D: Doc + ?Sized>(doc: &D, default_file: Option<PathBuf>) -> StyleSection {
        StyleSection {
            shown: style::for_drawing(doc),
            typed: None,
            linetypes: style::drawing_linetypes(doc.document()),
            error: None,
            default_file,
        }
    }

    /// Por qué no se aceptó lo último, si fue así.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Lo escrito en el cuadro `values` no sirve por `error`: la sección lo
    /// vuelve a mostrar, con la razón.
    pub fn refused(&mut self, values: HashMap<String, DialogValue>, error: String) {
        self.typed = Some(values);
        self.error = Some(error);
    }

    /// Las opciones de tipo de línea: por capa, continua y las del dibujo.
    fn linetype_options(&self) -> Vec<String> {
        [by_layer(), tr!("style-dialog", "continuous")]
            .into_iter()
            .chain(self.linetypes.iter().cloned())
            .collect()
    }

    /// El índice de `linetype` entre `linetype_options` (por capa si el
    /// dibujo no lo tiene).
    fn linetype_index(&self, linetype: Option<&str>) -> usize {
        match linetype {
            None => 0,
            Some(l) if l.eq_ignore_ascii_case(CONTINUOUS) => 1,
            Some(l) => self
                .linetypes
                .iter()
                .position(|n| n.eq_ignore_ascii_case(l))
                .map_or(0, |i| 2 + i),
        }
    }

    /// Lo que muestra el control `id`: lo escrito, si se rechazó, o `shown`.
    fn typed_or(&self, id: &str, shown: DialogValue) -> DialogValue {
        self.typed
            .as_ref()
            .and_then(|t| t.get(id).cloned())
            .unwrap_or(shown)
    }

    fn typed_text(&self, id: &str, shown: String) -> String {
        match self.typed_or(id, DialogValue::Text(shown.clone())) {
            DialogValue::Text(t) => t,
            _ => shown,
        }
    }

    fn typed_choice(&self, id: &str, shown: usize, options: &[String]) -> usize {
        match self.typed_or(id, DialogValue::Number(f64::NAN)) {
            DialogValue::Choice { index, .. } if index < options.len() => index,
            _ => shown,
        }
    }

    fn choice(&self, id: &str, label: &str, options: Vec<String>, shown: usize) -> DialogControl {
        DialogControl::Choice {
            id: id.into(),
            label: label.into(),
            default_index: self.typed_choice(id, shown, &options),
            options,
        }
    }

    /// La casilla del número `shown`, con el separador decimal del idioma
    /// (`steering::number`), o lo que se escribió en ella, si se rechazó.
    fn number(&self, id: &str, label: &str, shown: f64) -> DialogControl {
        DialogControl::Text {
            id: id.into(),
            label: label.into(),
            default: self.typed_text(id, crate::steering::typed_number(shown)),
        }
    }

    /// Las filas de la sección: cada componente con su rótulo y su color,
    /// tipo de línea y grosor; el relleno de la huella; las siluetas por
    /// distancia y los botones del estilo predeterminado.
    pub fn rows(&self) -> Vec<DialogRow> {
        let info = |text: String| {
            DialogRow::single(DialogControl::InfoText {
                text,
                align_h: None,
            })
        };
        let mut rows = Vec::new();
        for (component, key) in COMPONENTS {
            let pen = self.shown.pen(component);
            let color = pen.color.map_or_else(by_layer, |c| c.to_string());
            let weight = pen
                .weight
                .and_then(|w| WEIGHTS.iter().position(|&x| x == w))
                .map_or(0, |i| i + 1);
            rows.push(info(tr!(
                "style-dialog",
                "component",
                name = component.name()
            )));
            rows.push(DialogRow::new(vec![
                DialogControl::Text {
                    id: color_id(key),
                    label: tr!("style-dialog", "color"),
                    default: self.typed_text(&color_id(key), color),
                },
                self.choice(
                    &linetype_id(key),
                    &tr!("style-dialog", "linetype"),
                    self.linetype_options(),
                    self.linetype_index(pen.linetype.as_deref()),
                ),
                self.choice(
                    &weight_id(key),
                    &tr!("style-dialog", "lineweight"),
                    weight_options(),
                    weight,
                ),
            ]));
        }
        rows.push(info(tr!("style-dialog", "body-fill")));
        rows.push(DialogRow::new(vec![
            self.choice(
                FILL,
                &tr!("style-dialog", "fill"),
                fill_options(),
                fill_index(&self.shown.fill),
            ),
            self.number(
                TRANSPARENCY,
                &tr!("style-dialog", "transparency"),
                f64::from(self.shown.fill_transparency),
            ),
            self.number(
                SPACING,
                &tr!("style-dialog", "hatch-spacing"),
                self.shown.hatch_spacing,
            ),
        ]));
        rows.push(DialogRow::single(self.number(
            EVERY,
            &tr!("style-dialog", "silhouettes-every"),
            self.shown.silhouettes_every,
        )));
        rows.push(DialogRow::new(vec![
            DialogControl::Button {
                id: SAVE_DEFAULT.into(),
                label: tr!("style-dialog", "save-default"),
                action: None,
                align_h: None,
                width: None,
            },
            DialogControl::Button {
                id: LOAD_DEFAULT.into(),
                label: tr!("style-dialog", "load-default"),
                action: None,
                align_h: None,
                width: None,
            },
        ]));
        rows
    }

    /// El estilo que dice el cuadro con `values`, o por qué no sirve.
    pub fn read(&self, values: &HashMap<String, DialogValue>) -> Result<Style, String> {
        let choice = |id: &str| match values.get(id) {
            Some(DialogValue::Choice { index, .. }) => Some(*index),
            _ => None,
        };
        let mut out = Style::default();
        for (component, key) in COMPONENTS {
            let name = component.name();
            let color = match values.get(&color_id(key)) {
                Some(DialogValue::Text(t)) => color_of(t, &name)?,
                Some(DialogValue::Number(x)) => color_of(&format!("{x}"), &name)?,
                _ => None,
            };
            let options = self.linetype_options();
            let linetype = match choice(&linetype_id(key)) {
                None | Some(0) => None,
                Some(1) => Some(CONTINUOUS.to_string()),
                Some(i) if i < options.len() => Some(options[i].clone()),
                Some(_) => return Err(tr!("style-dialog", "pick-linetype", name = name)),
            };
            let weight = match choice(&weight_id(key)) {
                None | Some(0) => None,
                Some(i) if i <= WEIGHTS.len() => Some(WEIGHTS[i - 1]),
                Some(_) => return Err(tr!("style-dialog", "pick-lineweight", name = name)),
            };
            *out.pen_mut(component) = Pen {
                color,
                linetype,
                weight,
            };
        }
        out.fill = match choice(FILL) {
            None | Some(0) => Fill::None,
            Some(1) => Fill::Solid,
            Some(i) if i - 2 < PATTERNS.len() => Fill::Hatch {
                pattern: PATTERNS[i - 2].to_string(),
            },
            Some(_) => return Err(tr!("style-dialog", "pick-fill")),
        };
        let number = |id: &str, what: &str, shown: f64| match values.get(id) {
            None => Ok(shown),
            value => crate::steering::entered(value)
                .ok_or_else(|| tr!("steering", "not-a-number", what = what)),
        };
        let transparency = number(
            TRANSPARENCY,
            &tr!("style-dialog", "the-transparency"),
            f64::from(self.shown.fill_transparency),
        )?;
        if !(0.0..=f64::from(MAX_TRANSPARENCY)).contains(&transparency) {
            return Err(
                capitalized(&tr!("style", "transparency-range", max = MAX_TRANSPARENCY)) + ".",
            );
        }
        out.fill_transparency = transparency.round() as u8;
        out.hatch_spacing = number(
            SPACING,
            &tr!("style-dialog", "the-hatch-spacing"),
            self.shown.hatch_spacing,
        )?;
        out.silhouettes_every = number(
            EVERY,
            &tr!("style-dialog", "the-silhouettes-spacing"),
            self.shown.silhouettes_every,
        )?;
        match out.problem() {
            Some(problem) => Err(capitalized(&problem) + "."),
            None => Ok(out),
        }
    }

    /// Pone en la sección `style` (el predeterminado), sin los tipos de línea
    /// que el dibujo no tiene, que pasan a por capa.
    fn show_default(&mut self, mut style: Style) {
        for (component, _) in COMPONENTS {
            let pen = style.pen_mut(component);
            if let Some(l) = &pen.linetype {
                let known = l.eq_ignore_ascii_case(CONTINUOUS)
                    || self.linetypes.iter().any(|n| n.eq_ignore_ascii_case(l));
                if !known {
                    pen.linetype = None;
                }
            }
        }
        self.shown = style;
        self.typed = None;
        self.error = None;
    }

    /// Atiende un botón del estilo predeterminado: guarda lo que muestra el
    /// cuadro en `event` como predeterminado o carga el predeterminado en la
    /// sección. `true` si el botón era uno de los suyos: el cuadro se vuelve a
    /// armar con lo que muestra ahora la sección.
    pub fn on_action(&mut self, event: DialogEvent) -> bool {
        match event.control_id.as_str() {
            SAVE_DEFAULT => match self.read(&event.current_values) {
                Ok(style) => {
                    self.shown = style.clone();
                    self.typed = None;
                    self.error = None;
                    let saved = match &self.default_file {
                        Some(path) => style::write_default(path, &style),
                        None => Err(tr!("style-dialog", "no-user-folder")),
                    };
                    if let Err(error) = saved {
                        self.error = Some(error);
                    }
                }
                Err(error) => self.refused(event.current_values, error),
            },
            LOAD_DEFAULT => {
                let loaded = match &self.default_file {
                    Some(path) => style::read_default(path),
                    None => Err(tr!("style-dialog", "no-user-folder")),
                };
                match loaded {
                    Ok(style) => self.show_default(style),
                    Err(error) => self.refused(event.current_values, error),
                }
            }
            _ => return false,
        }
        true
    }
}

/// `text` con la primera letra en mayúscula.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// El color que es `text`: `None` por capa (vacío, por capa como lo
/// escribe OCS en el idioma de Steerline o `ByLayer`), o un índice de 1 a
/// 255.
fn color_of(text: &str, name: &str) -> Result<Option<u8>, String> {
    let t = text.trim();
    let compact = t.replace(' ', "");
    if t.is_empty()
        || compact.to_lowercase() == by_layer().replace(' ', "").to_lowercase()
        || compact.eq_ignore_ascii_case(BY_LAYER_KEY)
    {
        return Ok(None);
    }
    match t.parse::<u8>() {
        Ok(c) if c >= 1 => Ok(Some(c)),
        _ => Err(capitalized(&tr!("style", "bad-color", name = name)) + "."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::draw::{LAYER_BODY, LAYER_PATH, LAYER_SIMULATION, LAYER_VEHICLE, LAYER_WHEELS};
    use crate::edit::{apply, Change};
    use crate::mailbox::Mailbox;
    use crate::settings_command::SettingsCommand;
    use crate::store::{self, Trajectory};
    use codec::types::{Color, LineWeight, Transparency};
    use codec::{EntityType, Handle};
    use ocs_plugin_api::dialog::{DialogActionResponse, DialogDef, DialogResponse};
    use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
    use steerline_engine::free::{FreeSteer, Steering};
    use steerline_engine::path::{Click, Pose};
    use steerline_engine::side_friction::Standard;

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

    /// Las entidades de la trayectoria `id` en el dibujo.
    fn of<'a>(doc: &'a codec::Document, t: &Trajectory) -> Vec<&'a EntityType> {
        t.entities
            .iter()
            .filter_map(|&h| doc.get_entity(Handle::new(h)))
            .collect()
    }

    fn on<'a>(all: &[&'a EntityType], layer: &str) -> Vec<&'a EntityType> {
        all.iter()
            .copied()
            .filter(|e| e.common().layer == layer)
            .collect()
    }

    /// Los valores que muestran las casillas del cuadro.
    fn shown(def: &DialogDef) -> HashMap<String, DialogValue> {
        fn walk(c: &DialogControl, out: &mut HashMap<String, DialogValue>) {
            match c {
                DialogControl::Number { id, default, .. } => {
                    out.insert(id.clone(), DialogValue::Number(*default));
                }
                DialogControl::Text { id, default, .. } => {
                    out.insert(id.clone(), DialogValue::Text(default.clone()));
                }
                DialogControl::Choice {
                    id,
                    options,
                    default_index,
                    ..
                } => {
                    out.insert(
                        id.clone(),
                        DialogValue::Choice {
                            index: *default_index,
                            text: options[*default_index].clone(),
                        },
                    );
                }
                DialogControl::Row { controls, .. } => {
                    controls.iter().for_each(|c| walk(c, out));
                }
                _ => {}
            }
        }
        let mut out = HashMap::new();
        for row in &def.rows {
            row.controls.iter().for_each(|c| walk(c, &mut out));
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

    fn options(def: &DialogDef, wanted: &str) -> Vec<String> {
        def.rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Choice { id, options, .. } if id == wanted => Some(options.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no hay {wanted}"))
    }

    fn pick(def: &DialogDef, id: &str, text: &str) -> (String, DialogValue) {
        let index = options(def, id)
            .iter()
            .position(|o| o == text)
            .unwrap_or_else(|| panic!("{id} no tiene {text}"));
        (
            id.to_string(),
            DialogValue::Choice {
                index,
                text: text.into(),
            },
        )
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "steerline-style-command-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("estilo-predeterminado.json")
    }

    /// Lo que se elige en el cuadro en las pruebas.
    fn choices(def: &DialogDef) -> HashMap<String, DialogValue> {
        let mut values = shown(def);
        for (k, v) in [
            ("path_color", "5"),
            ("body_color", "1"),
            ("front_color", "3"),
            ("rear_color", "4"),
            ("silhouettes_color", "250"),
            ("simulation_color", "6"),
            ("clearance_color", "2"),
        ] {
            values.insert(k.into(), DialogValue::Text(v.into()));
        }
        for (id, text) in [
            ("path_linetype", "Continua"),
            ("body_linetype", "TRAZOS"),
            ("path_weight", "0,35 mm"),
            ("rear_weight", "0,18 mm"),
            ("silhouettes_weight", "0,30 mm"),
            ("simulation_weight", "0,25 mm"),
            ("fill", "Achurado ANSI31"),
        ] {
            let (k, v) = pick(def, id, text);
            values.insert(k, v);
        }
        values.insert(TRANSPARENCY.into(), DialogValue::Text("60".into()));
        values.insert(SPACING.into(), DialogValue::Text("0,5".into()));
        values.insert(EVERY.into(), DialogValue::Text("10".into()));
        values
    }

    /// Un dibujo con el tipo de línea TRAZOS.
    fn with_dashes() -> FakeDoc {
        let mut doc = FakeDoc::with_insunits(6);
        let mut dashed = codec::tables::LineType::new("TRAZOS");
        dashed.handle = doc.doc.allocate_handle();
        doc.doc.line_types.add(dashed).unwrap();
        doc
    }

    /// Acepta el cuadro con `values` y escribe lo que deja.
    fn apply_dialog(
        c: &mut SettingsCommand,
        mailbox: &Mailbox<Change>,
        doc: &mut FakeDoc,
        values: HashMap<String, DialogValue>,
    ) {
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        let CommandStep::Dispatch(line) = step else {
            panic!("se esperaba FINISH: {step:?}");
        };
        let Some(Ok(Command::Finish(generation))) = parse(&line) else {
            panic!("no es FINISH: {line}");
        };
        assert!(c.modal_dialog().is_none());
        apply(doc, mailbox.claim(generation, 0).unwrap()).unwrap();
    }

    #[test]
    fn old_drawings_without_a_style_draw_exactly_as_before() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        assert_eq!(style::load(&doc), Ok(None));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let geometry = crate::geometry::Geometry::of(&t);
        let expected = crate::draw::entities(
            &geometry.sweep,
            &geometry.plans,
            &geometry.polylines,
            &geometry.arrows,
            &t.id,
            1.0,
        );
        let all = of(&doc.doc, &t);
        assert_eq!(all.len(), expected.len());
        for (got, want) in all.iter().zip(&expected) {
            let (mut got, mut want) = ((*got).clone(), want.clone());
            for e in [&mut got, &mut want] {
                e.common_mut().handle = Handle::NULL;
                e.common_mut().owner_handle = Handle::NULL;
                e.common_mut().extended_data = Default::default();
                e.common_mut().layer_handle = None;
            }
            assert_eq!(got, want);
        }
        for e in &all {
            let c = e.common();
            assert!(matches!(e, EntityType::LwPolyline(_)), "sin relleno");
            assert!(c.color == Color::ByLayer || c.color == Color::Index(1));
            assert_eq!(c.linetype, "");
            assert_eq!(c.line_weight, LineWeight::ByLayer);
            assert_eq!(c.transparency, Transparency::ByLayer);
        }
        // Una planta en el inicio y en cada clic.
        let lines = steerline_engine::plan_view::PlanView::aligned(&t.vehicle).len();
        assert_eq!(on(&all, LAYER_VEHICLE).len(), 3 * lines);
    }

    #[test]
    fn the_dialog_opens_with_the_drawing_style_and_applies_it_to_every_trajectory_in_one_undo_step()
    {
        let mut doc = with_dashes();
        let a = drawn(&mut doc, trajectory(&[(30.0, 0.0), (60.0, 20.0)]));
        let b = drawn(&mut doc, trajectory(&[(0.0, 40.0)]));
        // Una trayectoria cuyas entidades se borraron a mano no vuelve.
        let gone = drawn(&mut doc, trajectory(&[(-30.0, 0.0)]));
        for h in &gone.entities {
            doc.doc.remove_entity(Handle::new(*h));
        }
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let def = c.modal_dialog().expect("el cuadro se abre al empezar");
        assert_eq!(def.title, "Configuración de Steerline");
        let values = shown(&def);
        assert_eq!(values["body_color"], DialogValue::Text("PorCapa".into()));
        assert_eq!(
            options(&def, "body_linetype"),
            vec!["PorCapa", "Continua", "TRAZOS"]
        );
        assert_eq!(values[EVERY], DialogValue::Text("0".into()));
        assert!(mailbox.is_empty());

        let groups = doc.undo_groups.len();
        apply_dialog(&mut c, &mailbox, &mut doc, choices(&def));
        assert_eq!(
            doc.undo_groups.len(),
            groups + 1,
            "un solo paso de deshacer"
        );
        assert_eq!(doc.open_groups, 0);
        let saved = style::load(&doc).unwrap().unwrap();
        assert_eq!(saved.path.color, Some(5));
        assert_eq!(saved.body.linetype.as_deref(), Some("TRAZOS"));
        assert_eq!(saved.silhouettes_every, 10.0);
        assert_eq!(
            saved.fill,
            Fill::Hatch {
                pattern: "ANSI31".into()
            }
        );
        assert!(of(&doc.doc, &gone).is_empty(), "no se resucita");
        for before in [&a, &b] {
            let t = store::load(&doc, &before.id).unwrap();
            assert_ne!(t.entities, before.entities, "redibujada");
            let all = of(&doc.doc, &t);
            for e in on(&all, LAYER_PATH) {
                assert_eq!(e.common().color, Color::Index(5));
                assert_eq!(e.common().linetype, CONTINUOUS);
                assert_eq!(e.common().line_weight, LineWeight::Value(35));
            }
            let body = on(&all, LAYER_BODY);
            let hatches: Vec<_> = body
                .iter()
                .filter(|e| matches!(e, EntityType::Hatch(_)))
                .collect();
            assert!(!hatches.is_empty(), "la huella lleva su achurado");
            for h in &hatches {
                assert_eq!(h.common().color, Color::Index(1));
                assert_eq!(h.common().transparency, Transparency::from_percent(0.6));
            }
            for e in body
                .iter()
                .filter(|e| matches!(e, EntityType::LwPolyline(_)))
            {
                assert_eq!(e.common().linetype, "TRAZOS");
            }
            let wheels = on(&all, LAYER_WHEELS);
            let colours: Vec<Color> = wheels.iter().map(|e| e.common().color).collect();
            assert_eq!(
                colours,
                vec![
                    Color::Index(3),
                    Color::Index(3),
                    Color::Index(4),
                    Color::Index(4)
                ]
            );
            assert_eq!(wheels[2].common().line_weight, LineWeight::Value(18));
            for e in on(&all, LAYER_VEHICLE) {
                assert!(
                    [Color::Index(250), Color::Index(1)].contains(&e.common().color),
                    "{:?}",
                    e.common().color
                );
                assert_eq!(e.common().line_weight, LineWeight::Value(30));
            }
        }
        // Lo elegido sobrevive a guardar el DWG y reabrirlo.
        let reopened = doc.saved();
        let t = store::load(&doc, &a.id).unwrap();
        let path = reopened.get_entity(Handle::new(t.entities[0])).unwrap();
        assert_eq!(path.common().layer, LAYER_PATH);
        assert_eq!(path.common().color, Color::Index(5));
        assert!(path.common().linetype.eq_ignore_ascii_case(CONTINUOUS));
        assert_eq!(path.common().line_weight, LineWeight::Value(35));
        let dashed = reopened
            .entities()
            .find(|e| e.common().layer == LAYER_BODY && matches!(e, EntityType::LwPolyline(_)))
            .unwrap();
        assert_eq!(dashed.common().linetype, "TRAZOS");
        let hatch = reopened
            .entities()
            .find_map(|e| match e {
                EntityType::Hatch(h) => Some(h),
                _ => None,
            })
            .expect("el achurado sobrevive");
        assert_eq!(hatch.pattern.name, "ANSI31");
        assert_eq!(hatch.common.transparency, Transparency::from_percent(0.6));
        assert!(!hatch.paths.is_empty());

        // El cuadro siguiente abre con el estilo del dibujo.
        let again = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let values = shown(&again.modal_dialog().unwrap());
        assert_eq!(values["path_color"], DialogValue::Text("5".into()));
        assert_eq!(values[EVERY], DialogValue::Text("10".into()));
        assert!(matches!(
            values["body_linetype"],
            DialogValue::Choice { index: 2, .. }
        ));
    }

    #[test]
    fn interval_silhouettes_are_added_to_the_ones_at_the_clicks() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(45.0, 0.0)]));
        let lines = steerline_engine::plan_view::PlanView::aligned(&t.vehicle).len();
        assert_eq!(on(&of(&doc.doc, &t), LAYER_VEHICLE).len(), 2 * lines);
        let style = Style {
            silhouettes_every: 10.0,
            ..Style::default()
        };
        apply(
            &mut doc,
            Change::Settings {
                units: None,
                standard: None,
                style: Some(style),
            },
        )
        .unwrap();
        let t = store::load(&doc, &t.id).unwrap();
        // El inicio, 10, 20, 30 y 40 m, y el clic a 45 m.
        assert_eq!(on(&of(&doc.doc, &t), LAYER_VEHICLE).len(), 6 * lines);
        let g = crate::geometry::Geometry::with_silhouettes_every(&t, 10.0);
        let want = [0.0, 10.0, 20.0, 30.0, 40.0, 45.0];
        assert_eq!(g.frame_s().len(), want.len(), "{:?}", g.frame_s());
        for (s, w) in g.frame_s().iter().zip(want) {
            assert!((s - w).abs() <= crate::geometry::STEP, "{s} contra {w}");
        }
    }

    #[test]
    fn the_simulation_takes_its_own_pen_and_keeps_its_red() {
        let mut doc = FakeDoc::with_insunits(6);
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0), (45.0, 15.0)]));
        let after = apply(
            &mut doc,
            Change::Simulate {
                before: t,
                settings: FreeSteer {
                    speed_kmh: 40.0,
                    lock_to_lock_s: 8.0,
                    ..FreeSteer::default()
                },
                options: Default::default(),
            },
        )
        .unwrap()
        .unwrap();
        let style = Style {
            simulation: Pen {
                color: Some(6),
                linetype: None,
                weight: Some(25),
            },
            ..Style::default()
        };
        apply(
            &mut doc,
            Change::Settings {
                units: None,
                standard: None,
                style: Some(style),
            },
        )
        .unwrap();
        let t = store::load(&doc, &after.id).unwrap();
        assert!(t.simulation.is_some(), "el estilo no borra la simulación");
        let all = of(&doc.doc, &t);
        let simulated = on(&all, LAYER_SIMULATION);
        assert!(!simulated.is_empty());
        for e in &simulated {
            assert!(
                [Color::Index(6), Color::Index(1)].contains(&e.common().color),
                "{:?}",
                e.common().color
            );
            assert_eq!(e.common().line_weight, LineWeight::Value(25));
        }
        assert!(simulated
            .iter()
            .any(|e| e.common().color == Color::Index(6)));
        // Lo demás sigue por capa.
        for e in on(&all, LAYER_PATH) {
            assert_eq!(e.common().color, Color::ByLayer);
        }
    }

    /// «Holgura», la última fila de los componentes, cambia el contorno que dibuja
    /// Choques. Sus trazos siguen midiendo un metro, y las marcas conservan su color y
    /// su ancho.
    #[test]
    fn the_clearance_outline_takes_its_own_pen_and_the_marks_do_not() {
        use crate::clearance::tests::{marks, wall, walls};
        use crate::clearance::Clearance;
        use crate::draw::{LAYER_CLASH, LAYER_CLEARANCE};
        let mut doc = with_dashes();
        let trazos = doc.doc.line_types.get_mut("TRAZOS").unwrap();
        trazos.add_element(codec::tables::LineTypeElement::dash(0.5));
        trazos.add_element(codec::tables::LineTypeElement::space(0.25));
        wall(&mut doc, "MURO", (10.0, 1.0), (20.0, 1.0));
        let mut t = trajectory(&[(30.0, 0.0)]);
        t.clearance = Some(Clearance {
            outline: true,
            ..walls()
        });
        let before = drawn(&mut doc, t);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let def = c.modal_dialog().unwrap();
        let rows = texts(&def);
        let last = rows.iter().position(|t| t == "Simulación:").unwrap();
        assert_eq!(rows[last + 1], "Holgura:");
        let mut values = shown(&def);
        let color = DialogValue::Text("5".into());
        assert!(values.insert("clearance_color".into(), color).is_some());
        for (id, text) in [
            ("clearance_linetype", "TRAZOS"),
            ("clearance_weight", "0,30 mm"),
        ] {
            let (id, value) = pick(&def, id, text);
            values.insert(id, value);
        }
        apply_dialog(&mut c, &mailbox, &mut doc, values);
        let t = store::load(&doc, &before.id).unwrap();
        let all = of(&doc.doc, &t);
        let outline = on(&all, LAYER_CLEARANCE);
        assert_eq!(outline.len(), 1);
        let common = outline[0].common();
        assert_eq!(common.color, Color::Index(5));
        assert_eq!(common.linetype, "TRAZOS");
        assert_eq!(common.line_weight, LineWeight::Value(30));
        assert!((common.linetype_scale - 2.0).abs() < 1e-9, "trazos de 1 m");
        let found = marks(&doc.doc, &t);
        assert_eq!((found.bands[0].0, found.bands[0].1), (1, 0.15));
        for mark in on(&all, LAYER_CLASH) {
            assert_eq!(mark.common().linetype, "");
            assert_eq!(mark.common().line_weight, LineWeight::ByLayer);
        }
    }

    #[test]
    fn a_bad_value_reopens_the_dialog_with_the_reason_and_what_was_typed() {
        let mut doc = FakeDoc::with_insunits(6);
        drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        for (key, value, why) in [
            (
                "body_color",
                DialogValue::Text("300".into()),
                "El color de «Carrocería (huella)»",
            ),
            (
                "path_color",
                DialogValue::Text("rojo".into()),
                "El color de «Recorrido",
            ),
            (
                EVERY,
                DialogValue::Text("0,5".into()),
                "Las siluetas por distancia",
            ),
            (
                TRANSPARENCY,
                DialogValue::Text("95".into()),
                "La transparencia",
            ),
            (
                SPACING,
                DialogValue::Text("0".into()),
                "La separación del achurado",
            ),
        ] {
            c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
            let mut values = shown(&c.modal_dialog().unwrap());
            values.insert(key.into(), value.clone());
            let step = c.on_dialog_response(DialogResponse::Submitted(values));
            assert!(matches!(step, CommandStep::NeedPoint));
            let def = c.modal_dialog().expect("vuelve a abrirse");
            let shown_texts = texts(&def);
            assert!(
                shown_texts
                    .iter()
                    .any(|t| t.starts_with(&format!("No se aplicó: {why}"))),
                "{shown_texts:?}"
            );
            assert_eq!(shown(&def)[key], value, "muestra lo escrito");
        }
        assert_eq!(style::load(&doc), Ok(None), "nada se guardó");
        // Cancelar no escribe nada.
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty());
    }

    #[test]
    fn the_default_is_saved_from_the_dialog_and_loaded_into_another_drawing() {
        let file = scratch("default");
        let mut doc = with_dashes();
        drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let mailbox = Mailbox::default();
        let mut c =
            SettingsCommand::start(&doc, mailbox.later(0), Some(file.clone()), Standard::Mop);
        let def = c.modal_dialog().unwrap();
        let event = |id: &str, values: HashMap<String, DialogValue>| DialogEvent {
            control_id: id.into(),
            action: "click".into(),
            value: None,
            current_values: values,
        };
        // Sin archivo todavía: lo dice y no cambia nada.
        let DialogActionResponse::ReplaceDialog(missing) =
            c.on_dialog_action(event(LOAD_DEFAULT, shown(&def)))
        else {
            panic!("se esperaba el cuadro de nuevo")
        };
        assert!(
            texts(&missing)
                .iter()
                .any(|t| t.starts_with("No se aplicó: No hay un estilo predeterminado")),
            "{:?}",
            texts(&missing)
        );
        let DialogActionResponse::ReplaceDialog(saved) =
            c.on_dialog_action(event(SAVE_DEFAULT, choices(&def)))
        else {
            panic!("se esperaba el cuadro de nuevo")
        };
        assert!(
            texts(&saved).iter().all(|t| !t.starts_with("No se aplicó")),
            "{:?}",
            texts(&saved)
        );
        let on_disk = style::read_default(&file).unwrap();
        assert_eq!(on_disk.path.color, Some(5));
        assert_eq!(on_disk.body.linetype.as_deref(), Some("TRAZOS"));
        assert!(
            mailbox.is_empty(),
            "guardar el predeterminado no toca el dibujo"
        );
        assert_eq!(style::load(&doc), Ok(None));

        // Otro dibujo, sin TRAZOS: el predeterminado se carga en el cuadro y
        // ese tipo de línea va por capa.
        let mut other = FakeDoc::with_insunits(6);
        drawn(&mut other, trajectory(&[(30.0, 0.0)]));
        let mut c =
            SettingsCommand::start(&other, mailbox.later(0), Some(file.clone()), Standard::Mop);
        let def = c.modal_dialog().unwrap();
        let DialogActionResponse::ReplaceDialog(loaded) =
            c.on_dialog_action(event(LOAD_DEFAULT, shown(&def)))
        else {
            panic!("se esperaba el cuadro de nuevo")
        };
        let values = shown(&loaded);
        assert_eq!(values["path_color"], DialogValue::Text("5".into()));
        assert!(matches!(
            values["body_linetype"],
            DialogValue::Choice { index: 0, .. }
        ));
        apply_dialog(&mut c, &mailbox, &mut other, values);
        let applied = style::load(&other).unwrap().unwrap();
        assert_eq!(applied.path.color, Some(5));
        assert_eq!(applied.body.linetype, None);
        assert_eq!(applied.silhouettes_every, 10.0);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn estilo_parses_and_is_listed() {
        assert_eq!(parse("STLN STYLE"), Some(Ok(Command::Style)));
        assert_eq!(parse("stln estilo"), Some(Ok(Command::Style)));
        assert!(matches!(parse("STLN STYLE x"), Some(Err(_))));
        assert!(crate::commands::help()
            .iter()
            .any(|(command, _)| *command == "STLN STYLE"));
    }

    #[test]
    fn a_linetype_the_drawing_lacks_goes_by_layer_without_a_message() {
        let mut doc = FakeDoc::with_insunits(6);
        assert!(doc.doc.line_types.remove(CONTINUOUS).is_some());
        let drawn_ids: Vec<String> = [(30.0, 0.0), (0.0, 40.0), (-30.0, 0.0)]
            .into_iter()
            .map(|click| drawn(&mut doc, trajectory(&[click])).id)
            .collect();
        doc.errors.clear();
        let style = Style {
            path: Pen {
                linetype: Some(CONTINUOUS.into()),
                ..Pen::default()
            },
            ..Style::default()
        };
        apply(
            &mut doc,
            Change::Settings {
                units: None,
                standard: None,
                style: Some(style),
            },
        )
        .unwrap();
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        // Y el recorrido va por capa, porque el dibujo no tiene ese tipo.
        for id in &drawn_ids {
            let t = store::load(&doc, id).unwrap();
            for e in on(&of(&doc.doc, &t), LAYER_PATH) {
                assert_eq!(e.common().linetype, "");
            }
        }
        // Una trayectoria sola, dibujada después, tampoco dice nada.
        drawn(&mut doc, trajectory(&[(30.0, 30.0)]));
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_style_can_be_applied_before_any_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        apply(
            &mut doc,
            Change::Settings {
                units: None,
                standard: None,
                style: Some(crate::style::tests::sample()),
            },
        )
        .unwrap();
        // La trayectoria siguiente ya se dibuja con él.
        let t = drawn(&mut doc, trajectory(&[(30.0, 0.0)]));
        let all = of(&doc.doc, &t);
        assert!(on(&all, LAYER_PATH)
            .iter()
            .all(|e| e.common().color == Color::Index(5)));
        assert!(on(&all, LAYER_BODY)
            .iter()
            .any(|e| matches!(e, EntityType::Hatch(_))));
    }
}
