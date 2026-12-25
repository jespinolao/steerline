//! `STLN SETTINGS` (la tuerca al final de la cinta) y `STLN STYLE`: el
//! cuadro «Configuración de Steerline», con tres secciones: las unidades del
//! dibujo de las trayectorias nuevas, la norma de la fricción lateral
//! (`crate::standard`) y el estilo de las trayectorias
//! (`style_command::StyleSection`). La lista de los comandos tiene su propio
//! cuadro (`commands_dialog`). Al aceptarlo, la sección cuyas
//! casillas cambiaron se guarda en el dibujo, en un solo paso de deshacer
//! (lo escribe `STLN FINISH <n>`, como los demás comandos): las
//! unidades y la norma, sin redibujar nada (`INSUNITS` no cambia, y cada
//! simulación y cada perfil guardan su norma), y el estilo, que redibuja
//! todas las trayectorias. Una vez guardada, la norma elegida queda además
//! como la predeterminada de los dibujos que no tienen una (lo escribe
//! `Steerline::finish`). Una sección que sigue como se abrió queda
//! como estaba guardada, aunque el cuadro no pudiera mostrarla tal cual.
//!
//! El cuadro abre el buzón solo si alguna sección cambió: cancelado, o
//! aceptado como se abrió, termina sin tocar nada, ni la conducción guardada,
//! que Libre, Recto, Arco y Marcha atrás retoman después.

use std::collections::HashMap;
use std::path::PathBuf;

use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogValue,
    TextStyle,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::side_friction::Standard;

use crate::doc::Doc;
use crate::edit::Change;
use crate::mailbox::Later;
use crate::standard;
use crate::style_command::StyleSection;
use crate::units::{self, Choice};

/// La lista de las unidades en el cuadro.
pub const UNITS: &str = "units";
/// La lista de las normas en el cuadro.
pub const STANDARD: &str = "standard";

/// `STLN SETTINGS` y `STLN STYLE`.
pub struct SettingsCommand {
    /// La opción de las unidades que muestra el cuadro.
    selected: Choice,
    /// La norma que muestra el cuadro.
    standard: Standard,
    /// La sección del estilo.
    style: StyleSection,
    /// Lo que mostraba cada casilla del cuadro al abrirse.
    opened: HashMap<String, DialogValue>,
    closed: bool,
    /// El buzón, que se abre solo si alguna sección cambió.
    mailbox: Later<Change>,
}

/// La opción que dice `value`, si es una de la lista.
fn chosen(value: Option<&DialogValue>) -> Option<Choice> {
    match value {
        Some(DialogValue::Choice { index, .. }) => Choice::all().get(*index).copied(),
        _ => None,
    }
}

/// La norma que dice `value`, si es una de la lista.
fn chosen_standard(value: Option<&DialogValue>) -> Option<Standard> {
    match value {
        Some(DialogValue::Choice { index, .. }) => Standard::ALL.get(*index).copied(),
        _ => None,
    }
}

/// Lo que muestra cada casilla de `def`, como lo enviaría OCS.
fn values_of(def: &DialogDef) -> HashMap<String, DialogValue> {
    fn walk(c: &DialogControl, out: &mut HashMap<String, DialogValue>) {
        match c {
            DialogControl::Text { id, default, .. } => {
                out.insert(id.clone(), DialogValue::Text(default.clone()));
            }
            DialogControl::Number { id, default, .. } => {
                out.insert(id.clone(), DialogValue::Number(*default));
            }
            DialogControl::Choice {
                id,
                options,
                default_index,
                ..
            } => {
                let text = options.get(*default_index).cloned().unwrap_or_default();
                out.insert(
                    id.clone(),
                    DialogValue::Choice {
                        index: *default_index,
                        text,
                    },
                );
            }
            DialogControl::Row { controls, .. } | DialogControl::Column { controls, .. } => {
                controls.iter().for_each(|c| walk(c, out))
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

/// Si el valor `a` de una casilla dice lo mismo que `b`: la misma opción, o el
/// mismo texto sin los espacios de los bordes, o el mismo número.
fn same(a: &DialogValue, b: &DialogValue) -> bool {
    match (a, b) {
        (DialogValue::Choice { index: x, .. }, DialogValue::Choice { index: y, .. }) => x == y,
        (DialogValue::Text(x), DialogValue::Text(y)) => {
            x.trim() == y.trim()
                || matches!(
                    (crate::i18n::parse_number(x), crate::i18n::parse_number(y)),
                    (Some(p), Some(q)) if p == q
                )
        }
        _ => a == b,
    }
}

/// El título de una sección del cuadro.
fn heading(text: String) -> DialogControl {
    DialogControl::StyledText {
        text,
        style: TextStyle::Heading,
        align_h: None,
    }
}

impl SettingsCommand {
    /// El comando, con el cuadro abierto con lo guardado en `doc`: las
    /// unidades (o «Según el dibujo», si no hay nada o no se puede leer), la
    /// norma (o, si no hay una que se pueda leer, `default_standard`) y el
    /// estilo (o todo por capa). `default_file` es el archivo del estilo
    /// predeterminado. `mailbox` se abre solo si alguna sección cambia.
    pub fn start<D: Doc + ?Sized>(
        doc: &D,
        mailbox: Later<Change>,
        default_file: Option<PathBuf>,
        default_standard: Standard,
    ) -> SettingsCommand {
        let mut command = SettingsCommand {
            selected: units::load(doc).unwrap_or_default(),
            standard: standard::of_drawing(doc, default_standard).unwrap_or(default_standard),
            style: StyleSection::of(doc, default_file),
            opened: HashMap::new(),
            closed: false,
            mailbox,
        };
        command.opened = values_of(&command.dialog());
        command
    }

    /// Si las casillas de `values` que elige `section` dicen lo que mostraban
    /// al abrirse el cuadro.
    fn kept(&self, values: &HashMap<String, DialogValue>, section: impl Fn(&str) -> bool) -> bool {
        self.opened
            .iter()
            .filter(|(id, _)| section(id))
            .all(|(id, shown)| values.get(id).is_none_or(|v| same(v, shown)))
    }

    fn dialog(&self) -> DialogDef {
        let mut def = DialogDef::new(tr!("settings", "title"))
            .submit_label(tr!("common", "ok"))
            .cancel_label(tr!("common", "cancel"))
            // Cabe entera cada opción de las filas de tres listas.
            .width(820.0);
        if let Some(error) = self.style.error() {
            def = def.with_control(DialogControl::InfoText {
                text: tr!("style-dialog", "not-applied", error = error),
                align_h: None,
            });
        }
        def = def
            .with_control(heading(tr!("settings", "units")))
            .with_control(DialogControl::Choice {
                id: UNITS.into(),
                label: tr!("settings", "drawing-units"),
                options: Choice::all().iter().map(|c| c.label()).collect(),
                default_index: Choice::all()
                    .iter()
                    .position(|c| *c == self.selected)
                    .unwrap_or(0),
            })
            .with_control(heading(tr!("settings", "standard")))
            .with_control(DialogControl::Choice {
                id: STANDARD.into(),
                label: tr!("settings", "side-friction-table"),
                options: Standard::ALL.map(standard::option_name).to_vec(),
                default_index: Standard::ALL
                    .iter()
                    .position(|&s| s == self.standard)
                    .unwrap_or(0),
            })
            .with_control(heading(tr!("settings", "style")));
        self.style.rows().into_iter().fold(def, DialogDef::with_row)
    }

    /// Las unidades y la norma elegidas en `values`, que el cuadro vuelve a
    /// mostrar.
    fn remember_choices(&mut self, values: &HashMap<String, DialogValue>) {
        if let Some(choice) = chosen(values.get(UNITS)) {
            self.selected = choice;
        }
        if let Some(chosen) = chosen_standard(values.get(STANDARD)) {
            self.standard = chosen;
        }
    }
}

impl InteractiveCommand for SettingsCommand {
    fn prompt(&self) -> String {
        tr!("settings", "prompt")
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        self.closed = true;
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (!self.closed).then(|| self.dialog())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        self.remember_choices(&event.current_values);
        if self.style.on_action(event) {
            DialogActionResponse::ReplaceDialog(Box::new(self.dialog()))
        } else {
            DialogActionResponse::None
        }
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        let DialogResponse::Submitted(values) = response else {
            self.closed = true;
            return CommandStep::Cancel;
        };
        self.remember_choices(&values);
        // Solo se escribe la sección cuyas casillas cambiaron.
        let units = (!self.kept(&values, |id| id == UNITS)).then_some(self.selected);
        let standard = (!self.kept(&values, |id| id == STANDARD)).then_some(self.standard);
        let style = if self.kept(&values, |id| id != UNITS && id != STANDARD) {
            None
        } else {
            match self.style.read(&values) {
                Ok(style) => Some(style),
                Err(error) => {
                    self.style.refused(values, error);
                    return CommandStep::NeedPoint;
                }
            }
        };
        self.closed = true;
        if units.is_none() && standard.is_none() && style.is_none() {
            // Nada que guardar: sin abrir el buzón, la conducción guardada
            // sigue.
            return CommandStep::Done;
        }
        self.mailbox.post(Change::Settings {
            units,
            standard,
            style,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{parse, Command};
    use crate::doc::fake::FakeDoc;
    use crate::edit::{apply, UNDO_LABEL};
    use crate::mailbox::Mailbox;
    use crate::store::XRecordStore;
    use ocs_plugin_api::dialog::{DialogActionResponse, DialogEvent, TextStyle};
    use std::collections::HashMap;

    /// Un dibujo con una calle de `width` unidades de largo.
    fn street(insunits: i16, width: f64) -> FakeDoc {
        use codec::types::Vector3;
        let mut doc = FakeDoc::with_insunits(insunits);
        let line = codec::entities::Line::from_points(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(width, 0.0, 0.0),
        );
        doc.doc.add_entity(codec::EntityType::Line(line)).unwrap();
        doc
    }

    /// Cada control del cuadro, con los de sus filas, en orden.
    fn controls(def: &DialogDef) -> Vec<&DialogControl> {
        fn walk<'a>(c: &'a DialogControl, out: &mut Vec<&'a DialogControl>) {
            match c {
                DialogControl::Row { controls, .. } | DialogControl::Column { controls, .. } => {
                    controls.iter().for_each(|c| walk(c, out))
                }
                _ => out.push(c),
            }
        }
        let mut out = Vec::new();
        for row in &def.rows {
            row.controls.iter().for_each(|c| walk(c, &mut out));
        }
        out
    }

    /// Los títulos de las secciones del cuadro, en orden.
    fn headings(def: &DialogDef) -> Vec<String> {
        controls(def)
            .into_iter()
            .filter_map(|c| match c {
                DialogControl::StyledText {
                    text,
                    style: TextStyle::Heading,
                    ..
                } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Los textos sin control (avisos y rótulos de grupo) del cuadro.
    fn infos(def: &DialogDef) -> Vec<String> {
        controls(def)
            .into_iter()
            .filter_map(|c| match c {
                DialogControl::InfoText { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// La posición de «Metros» en la lista.
    const METRES: usize = 3;

    /// Las opciones de la lista de unidades y la elegida.
    fn units_choice(def: &DialogDef) -> (Vec<String>, usize) {
        controls(def)
            .into_iter()
            .find_map(|c| match c {
                DialogControl::Choice {
                    id,
                    options,
                    default_index,
                    ..
                } if id == UNITS => Some((options.clone(), *default_index)),
                _ => None,
            })
            .expect("la lista de unidades")
    }

    /// Lo que muestra cada casilla del cuadro, como lo enviaría OCS al
    /// aceptarlo.
    fn shown(def: &DialogDef) -> HashMap<String, DialogValue> {
        controls(def)
            .into_iter()
            .filter_map(|c| match c {
                DialogControl::Text { id, default, .. } => {
                    Some((id.clone(), DialogValue::Text(default.clone())))
                }
                DialogControl::Number { id, default, .. } => {
                    Some((id.clone(), DialogValue::Number(*default)))
                }
                DialogControl::Choice {
                    id,
                    options,
                    default_index,
                    ..
                } => Some((
                    id.clone(),
                    DialogValue::Choice {
                        index: *default_index,
                        text: options[*default_index].clone(),
                    },
                )),
                _ => None,
            })
            .collect()
    }

    fn with_units(
        mut values: HashMap<String, DialogValue>,
        index: usize,
    ) -> HashMap<String, DialogValue> {
        values.insert(
            UNITS.to_string(),
            DialogValue::Choice {
                index,
                text: String::new(),
            },
        );
        values
    }

    /// Acepta el cuadro con `values` y escribe lo que deja, como `STLN
    /// FINISH <n>`. Sin cambios, el comando termina sin dejar nada.
    fn submit(
        c: &mut SettingsCommand,
        mailbox: &Mailbox<Change>,
        doc: &mut FakeDoc,
        values: HashMap<String, DialogValue>,
    ) -> Result<(), String> {
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(c.modal_dialog().is_none(), "el cuadro se cierra");
        let line = match step {
            CommandStep::Dispatch(line) => line,
            CommandStep::Done => {
                assert!(mailbox.is_empty());
                return Ok(());
            }
            other => panic!("se esperaba FINISH o el final: {other:?}"),
        };
        let Some(Ok(Command::Finish(generation))) = parse(&line) else {
            panic!("no es FINISH: {line}");
        };
        apply(doc, mailbox.claim(generation, 0).unwrap()).map(|_| ())
    }

    /// El rótulo, las opciones y la elegida de la lista de las normas.
    fn standard_choice(def: &DialogDef) -> (String, Vec<String>, usize) {
        controls(def)
            .into_iter()
            .find_map(|c| match c {
                DialogControl::Choice {
                    id,
                    label,
                    options,
                    default_index,
                } if id == STANDARD => Some((label.clone(), options.clone(), *default_index)),
                _ => None,
            })
            .expect("la lista de las normas")
    }

    fn with_standard(
        mut values: HashMap<String, DialogValue>,
        index: usize,
    ) -> HashMap<String, DialogValue> {
        values.insert(
            STANDARD.to_string(),
            DialogValue::Choice {
                index,
                text: String::new(),
            },
        );
        values
    }

    /// La lista de las normas abre con la del dibujo o, si no tiene una que
    /// se pueda leer, con la predeterminada que recibe.
    #[test]
    fn the_standard_list_opens_on_the_drawings_or_the_default() {
        let open = |doc: &FakeDoc, default| {
            SettingsCommand::start(doc, Mailbox::default().later(0), None, default)
                .modal_dialog()
                .unwrap()
        };
        let mut doc = street(4, 800.0);
        let (label, options, index) = standard_choice(&open(&doc, Standard::Mop));
        assert_eq!(label, "Tabla de fricción lateral:");
        assert_eq!(
            options,
            [
                "MOP (Chile)",
                "AASHTO (EE. UU.)",
                "Norma 3.1-IC (España)",
                "Sétra 2006, confort (Francia)",
                "DM 2001 extraurbane (Italia)",
                "DM 2001 urbane (Italia)",
                "Kozorei (Japón)",
                "Gujo Gyuchik (Corea)",
                "CJJ 37-2012 (China)",
                "NOM-004-SEDATU-2023 (México)",
                "SCT 2018, intersecciones (México)",
                "DG-2018 (Perú)",
                "DNER 1999 (Brasil)",
                "MRWA 2026 (Australia Occidental)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Suecia)",
                "LO 30/2013 (Finlandia)",
                "WR-D-24-2 (Polonia)",
                "N-V120 (Noruega)",
                "MOTC 2026 (Taiwán)",
                "Vejregler 2023 (Dinamarca)",
                "BC MoTI 2019 (Canadá)",
                "RDM 1.3 (Kenia)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesia)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (Sudáfrica)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mozambique)",
                "HDM 2023 (California)",
                "RGDM 2011 (Tanzania)",
                "RDA 2019 (Zambia)",
                "LVRM 2020 (Malaui)",
                "ERA 2013 (Etiopía)",
                "MRB 2013 sin pavimentar (Sudán del Sur)"
            ]
        );
        assert_eq!(index, 0);
        assert_eq!(
            standard_choice(&open(&doc, Standard::Aashto)).2,
            1,
            "la predeterminada"
        );
        standard::save(&mut doc, Standard::Es31Ic).unwrap();
        assert_eq!(
            standard_choice(&open(&doc, Standard::Aashto)).2,
            2,
            "la del dibujo manda"
        );
    }

    /// Elegir otra norma la guarda en el dibujo, en un solo paso de deshacer
    /// y sin tocar las unidades ni el estilo.
    #[test]
    fn choosing_a_standard_saves_it_in_one_undo_step() {
        let mut doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let values = with_standard(shown(&c.modal_dialog().unwrap()), 2);
        submit(&mut c, &mailbox, &mut doc, values).unwrap();
        assert_eq!(standard::load(&doc), Ok(Some(Standard::Es31Ic)));
        assert!(doc.modified, "el dibujo queda modificado");
        assert_eq!(doc.undo_groups, [UNDO_LABEL]);
        assert_eq!(
            units::load(&doc),
            Ok(Choice::Drawing),
            "las unidades no cambian"
        );
        assert_eq!(crate::style::load(&doc), Ok(None), "ni el estilo");
        // El cuadro siguiente abre con lo guardado.
        let again = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert_eq!(standard_choice(&again.modal_dialog().unwrap()).2, 2);
    }

    /// La norma que queda como se abrió no se escribe, aunque el dibujo no
    /// tenga una: el dibujo sigue a la predeterminada.
    #[test]
    fn a_standard_left_as_opened_writes_nothing() {
        let mut doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Aashto);
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
        assert_eq!(standard::load(&doc), Ok(None));
        assert!(!doc.modified);
    }

    /// Una tabla que guardó una versión más nueva no se puede mostrar: la
    /// lista abre con la predeterminada. Aceptar el cuadro sin tocar la
    /// lista, aunque cambien las unidades, deja la tabla del dibujo como
    /// estaba; elegir otra la reemplaza.
    #[test]
    fn a_table_saved_by_a_newer_steerline_stays_until_another_is_chosen() {
        use crate::standard::Unreadable;
        let mut doc = street(4, 800.0);
        standard::save_text(&mut doc, r#"{"version":1,"standard":"otra"}"#);
        let mailbox = Mailbox::default();
        let open =
            |doc: &FakeDoc| SettingsCommand::start(doc, mailbox.later(0), None, Standard::Aashto);
        let mut c = open(&doc);
        let def = c.modal_dialog().unwrap();
        assert_eq!(standard_choice(&def).2, 1, "la predeterminada");
        submit(&mut c, &mailbox, &mut doc, shown(&def)).unwrap();
        assert_eq!(standard::load(&doc), Err(Unreadable::Newer));
        assert!(!doc.modified);
        // Solo las unidades.
        accept(&mut open(&doc), &mailbox, &mut doc, METRES).unwrap();
        assert_eq!(units::load(&doc), Ok(Choice::Fixed(6)));
        assert_eq!(standard::load(&doc), Err(Unreadable::Newer));
        // Otra tabla.
        let mut c = open(&doc);
        let values = with_standard(shown(&c.modal_dialog().unwrap()), 2);
        submit(&mut c, &mailbox, &mut doc, values).unwrap();
        assert_eq!(standard::load(&doc), Ok(Some(Standard::Es31Ic)));
    }

    /// Acepta el cuadro como se abrió, con la opción `index` de las unidades.
    fn accept(
        c: &mut SettingsCommand,
        mailbox: &Mailbox<Change>,
        doc: &mut FakeDoc,
        index: usize,
    ) -> Result<(), String> {
        let values = with_units(shown(&c.modal_dialog().unwrap()), index);
        submit(c, mailbox, doc, values)
    }

    /// El cuadro tiene tres secciones: las unidades, la norma de la fricción
    /// lateral y, debajo, el estilo de las trayectorias, con sus botones del
    /// estilo predeterminado. La lista de los comandos tiene su propio cuadro.
    #[test]
    fn the_dialog_has_the_units_the_standard_and_the_style_sections() {
        let doc = street(4, 800.0);
        let c = SettingsCommand::start(&doc, Mailbox::default().later(0), None, Standard::Mop);
        let def = c.modal_dialog().expect("el cuadro se abre al empezar");
        assert_eq!(def.title, "Configuración de Steerline");
        assert_eq!(def.submit_label, "Aceptar");
        assert_eq!(headings(&def), ["Unidades", "Norma", "Estilo"]);
        let (options, index) = units_choice(&def);
        assert_eq!(
            options,
            [
                "Según el dibujo",
                "Milímetros",
                "Centímetros",
                "Metros",
                "Kilómetros",
                "Pulgadas",
                "Pies",
                "Millas",
                "Yardas",
            ]
        );
        assert_eq!(index, 0, "sin nada guardado, según el dibujo");
        // Las unidades van en su sección, antes que el estilo.
        let all = controls(&def);
        let at = |wanted: &str| {
            all.iter()
                .position(|c| c.id() == Some(wanted))
                .unwrap_or_else(|| panic!("no está {wanted}"))
        };
        let section = |title: &str| {
            all.iter()
                .position(|c| matches!(c, DialogControl::StyledText { text, .. } if text == title))
                .unwrap()
        };
        assert!(section("Unidades") < at(UNITS) && at(UNITS) < section("Estilo"));
        for id in [
            "path_color",
            "body_linetype",
            "simulation_weight",
            "fill",
            "fill_transparency",
            "hatch_spacing",
            "silhouettes_every",
            crate::style_command::SAVE_DEFAULT,
            crate::style_command::LOAD_DEFAULT,
        ] {
            assert!(at(id) > section("Estilo"), "{id}");
        }
        // Sin avisos: solo los rótulos de los grupos del estilo.
        assert!(
            infos(&def)
                .iter()
                .all(|t| t.ends_with(':') && !t.starts_with("No se")),
            "{:?}",
            infos(&def)
        );
        assert!(
            c.prompt().contains("Configuración de Steerline"),
            "{}",
            c.prompt()
        );
    }

    /// En inglés, las mismas secciones.
    #[test]
    fn the_sections_are_named_in_english_too() {
        use crate::i18n::{speaking, Language};
        let doc = street(4, 800.0);
        let def = speaking(Language::English, || {
            SettingsCommand::start(&doc, Mailbox::default().later(0), None, Standard::Mop)
                .modal_dialog()
                .unwrap()
        });
        assert_eq!(def.title, "Steerline settings");
        assert_eq!(def.submit_label, "OK");
        assert_eq!(headings(&def), ["Units", "Standard", "Style"]);
    }

    /// En las filas de tres controles, las listas muestran enteras las
    /// opciones de Steerline en cada idioma: OCS corta con «…» lo que no
    /// cabe, y los dos achurados («ANSI31» y «ANSI37») se verían iguales, como
    /// en un cuadro de 720 px. OCS quita al ancho 28 px de los bordes, 10 de
    /// la barra de desplazamiento y 12 entre los controles; a cada lista, 118
    /// del rótulo, 12 de los márgenes y 9 de la flecha. Con la letra de
    /// Windows a 12 px, una letra latina ocupa unos 6,2 px en estos textos, y
    /// una china, japonesa o coreana, lo que dos.
    #[test]
    fn the_lists_of_a_row_of_three_show_their_whole_options() {
        use crate::i18n::{is_cjk, speaking, Language};
        let doc = street(4, 800.0);
        let cut = |def: &DialogDef, width: f32| -> Vec<String> {
            let list = (width - 28.0 - 10.0 - 2.0 * 12.0) / 3.0 - 118.0 - 12.0 - 9.0;
            def.rows
                .iter()
                .filter(|row| row.controls.len() == 3)
                .flat_map(|row| &row.controls)
                .filter_map(|c| match c {
                    DialogControl::Choice { options, .. } => Some(options),
                    _ => None,
                })
                .flatten()
                .filter(|option| {
                    let letters: usize =
                        option.chars().map(|c| if is_cjk(c) { 2 } else { 1 }).sum();
                    letters as f32 * 6.2 > list
                })
                .cloned()
                .collect()
        };
        for language in Language::ALL {
            let def = speaking(language, || {
                SettingsCommand::start(&doc, Mailbox::default().later(0), None, Standard::Mop)
                    .modal_dialog()
                    .unwrap()
            });
            let width = def.width.expect("un ancho propio");
            assert!(cut(&def, width).is_empty(), "{:?}", cut(&def, width));
            if language == Language::Spanish {
                assert!(cut(&def, 720.0).contains(&"Achurado ANSI31".to_string()));
            }
        }
    }

    /// `STLN STYLE` se sigue escribiendo; abre el cuadro de la tuerca
    /// (`Steerline::dispatch`), que tiene el estilo.
    #[test]
    fn estilo_still_parses_and_the_gear_dialog_has_the_style() {
        assert_eq!(parse("STLN STYLE"), Some(Ok(Command::Style)));
        assert_eq!(parse("stln estilo"), Some(Ok(Command::Style)));
        let doc = street(4, 800.0);
        let gear = crate::Steerline::default()
            .settings_command(&doc, 0)
            .modal_dialog()
            .unwrap();
        assert_eq!(headings(&gear), ["Unidades", "Norma", "Estilo"]);
    }

    #[test]
    fn accepting_saves_the_choice_in_one_undo_step_and_marks_the_drawing_modified() {
        let mut doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert!(mailbox.is_empty(), "abrir el cuadro no escribe nada");
        accept(&mut c, &mailbox, &mut doc, METRES).unwrap();
        assert_eq!(units::load(&doc), Ok(Choice::Fixed(6)));
        assert!(doc.modified, "el dibujo queda modificado");
        assert_eq!(doc.undo_groups, [UNDO_LABEL]);
        assert_eq!(doc.open_groups, 0);
        assert_eq!(doc.insunits(), 4, "INSUNITS no se toca");
        // El estilo, que no cambió, no se guarda.
        assert_eq!(crate::style::load(&doc), Ok(None));
        // El cuadro siguiente abre con lo guardado.
        let again = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert_eq!(units_choice(&again.modal_dialog().unwrap()).1, METRES);
    }

    #[test]
    fn going_back_to_the_drawing_units_is_saved_too() {
        let mut doc = street(4, 800.0);
        units::save(&mut doc, Choice::Fixed(6)).unwrap();
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert_eq!(units_choice(&c.modal_dialog().unwrap()).1, METRES);
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
        assert_eq!(units::load(&doc), Ok(Choice::Drawing));
        assert!(doc.modified);
        // Sin unidad declarada, en metros.
        let mut doc = street(0, 300.0);
        units::save(&mut doc, Choice::Fixed(5)).unwrap();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
    }

    /// Aceptado sin cambios, el cuadro termina sin `STLN FINISH`: no
    /// deja nada en el buzón ni abre una generación nueva, así que lo que el
    /// comando anterior dejó vigente (una conducción guardada) sigue así.
    #[test]
    fn accepting_unchanged_ends_without_terminar() {
        let doc = street(6, 300.0);
        let mailbox = Mailbox::default();
        let earlier = mailbox.open(0);
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let values = shown(&c.modal_dialog().unwrap());
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::Done), "{step:?}");
        assert!(c.modal_dialog().is_none(), "el cuadro se cierra");
        assert!(mailbox.is_empty());
        assert!(earlier.is_current(), "el buzón no se abrió");
    }

    #[test]
    fn accepting_without_a_change_writes_nothing() {
        let mut doc = street(6, 300.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
        assert!(!doc.modified);
        assert!(doc.undo_groups.is_empty());
        assert!(
            doc.list(&["STEERLINE", "SETTINGS"]).is_err(),
            "no se creó ningún registro"
        );
        assert_eq!(crate::style::load(&doc), Ok(None), "ni el del estilo");
        // Con un estilo guardado, tampoco.
        let mut doc = street(6, 300.0);
        crate::style::save(&mut doc, &crate::style::tests::sample()).unwrap();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
        assert!(!doc.modified);
        assert!(doc.undo_groups.is_empty());
    }

    /// Las unidades y el estilo que cambian juntos se escriben en un solo
    /// paso de deshacer.
    #[test]
    fn changing_the_units_and_the_style_writes_both_in_one_undo_step() {
        let mut doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let mut values = with_units(shown(&c.modal_dialog().unwrap()), METRES);
        values.insert("path_color".into(), DialogValue::Text("5".into()));
        submit(&mut c, &mailbox, &mut doc, values).unwrap();
        assert_eq!(units::load(&doc), Ok(Choice::Fixed(6)));
        assert_eq!(
            crate::style::load(&doc).unwrap().map(|s| s.path.color),
            Some(Some(5))
        );
        assert_eq!(doc.undo_groups, [UNDO_LABEL], "un solo paso de deshacer");
        assert_eq!(doc.open_groups, 0);
        assert!(doc.modified);
    }

    /// Un estilo que no sirve vuelve a abrir el cuadro con la razón, lo
    /// escrito y las unidades elegidas; no escribe nada.
    #[test]
    fn a_refused_style_reopens_the_dialog_with_the_units_chosen() {
        let doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let mut values = with_units(shown(&c.modal_dialog().unwrap()), METRES);
        values.insert("body_color".into(), DialogValue::Text("300".into()));
        let step = c.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert!(mailbox.is_empty());
        let def = c.modal_dialog().expect("vuelve a abrirse");
        assert!(
            infos(&def)
                .iter()
                .any(|t| t.starts_with("No se aplicó: El color de «Carrocería (huella)»")),
            "{:?}",
            infos(&def)
        );
        assert_eq!(units_choice(&def).1, METRES);
        assert_eq!(shown(&def)["body_color"], DialogValue::Text("300".into()));
    }

    /// Los botones del estilo predeterminado rehacen el cuadro sin perder
    /// las unidades elegidas.
    #[test]
    fn the_default_style_buttons_keep_the_units_chosen() {
        let doc = street(4, 800.0);
        let mut c = SettingsCommand::start(&doc, Mailbox::default().later(0), None, Standard::Mop);
        let values = with_units(shown(&c.modal_dialog().unwrap()), METRES);
        let response = c.on_dialog_action(DialogEvent {
            control_id: crate::style_command::LOAD_DEFAULT.into(),
            action: "click".into(),
            value: None,
            current_values: values,
        });
        let DialogActionResponse::ReplaceDialog(def) = response else {
            panic!("se esperaba el cuadro de nuevo: {response:?}");
        };
        assert_eq!(units_choice(&def).1, METRES);
        assert_eq!(headings(&def), ["Unidades", "Norma", "Estilo"]);
    }

    #[test]
    fn cancelling_writes_nothing() {
        let doc = street(4, 800.0);
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty());
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        assert!(c.modal_dialog().is_none());
        assert!(mailbox.is_empty());
    }

    #[test]
    fn a_failed_save_says_why_and_leaves_the_drawing_unmodified() {
        let mut doc = street(4, 800.0);
        doc.refuse_records = true;
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let error = accept(&mut c, &mailbox, &mut doc, METRES).unwrap_err();
        assert!(
            error.starts_with("No se pudo guardar la configuración"),
            "{error}"
        );
        assert!(!doc.modified);
        assert_eq!(doc.open_groups, 0);
        doc.refuse_records = false;
        assert_eq!(units::load(&doc), Ok(Choice::Drawing));
    }

    /// Un registro de unidades que no se lee abre en «Según el dibujo», como
    /// rige; aceptar sin tocar las unidades lo deja como está (cada sección
    /// queda como se guardó si no se cambió), y elegir una lo reemplaza.
    #[test]
    fn a_setting_that_cannot_be_read_opens_on_the_drawing_units_and_is_replaced_on_choosing() {
        let mut doc = street(6, 300.0);
        doc.create(
            &["STEERLINE", "SETTINGS"],
            "UNITS",
            vec![codec::objects::XRecordEntry::string(1, "{")],
        )
        .unwrap();
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let def = c.modal_dialog().unwrap();
        assert_eq!(units_choice(&def).1, 0);
        // Sin notas: los mismos textos que con un registro que se lee.
        let readable = SettingsCommand::start(
            &street(6, 300.0),
            Mailbox::default().later(0),
            None,
            Standard::Mop,
        );
        assert_eq!(infos(&def), infos(&readable.modal_dialog().unwrap()));
        accept(&mut c, &mailbox, &mut doc, 0).unwrap();
        assert!(units::load(&doc).is_err(), "sin tocar, queda como estaba");
        assert!(!doc.modified);
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        accept(&mut c, &mailbox, &mut doc, METRES).unwrap();
        assert_eq!(units::load(&doc), Ok(Choice::Fixed(6)), "se reemplazó");
        assert!(doc.modified);
    }

    /// El registro del estilo tal como está en el dibujo.
    fn style_record(doc: &FakeDoc) -> Vec<codec::objects::XRecordEntry> {
        doc.read(&["STEERLINE"], crate::style::RECORD).unwrap()
    }

    /// Dibujos con un estilo guardado que la sección no muestra tal cual: uno
    /// que no se lee, uno de una versión más nueva, uno con un tipo de línea
    /// que el dibujo no tiene y uno con más decimales de los que se muestran.
    fn with_odd_styles() -> Vec<(&'static str, FakeDoc)> {
        use crate::style::{Pen, Style};
        use codec::objects::XRecordEntry;
        let record = |entries: Vec<XRecordEntry>| {
            let mut doc = street(4, 800.0);
            doc.create(&["STEERLINE"], crate::style::RECORD, entries)
                .unwrap();
            doc
        };
        let saved = |style: Style| {
            let mut doc = street(4, 800.0);
            crate::style::save(&mut doc, &style).unwrap();
            doc
        };
        vec![
            ("no se lee", record(vec![XRecordEntry::string(1, "{")])),
            (
                "más nuevo",
                record(vec![XRecordEntry::string(1, r#"{"version":99}"#)]),
            ),
            (
                "tipo de línea que falta",
                saved(Style {
                    path: Pen {
                        linetype: Some("TRAZOS".into()),
                        ..Pen::default()
                    },
                    ..Style::default()
                }),
            ),
            (
                "más decimales",
                saved(Style {
                    hatch_spacing: 0.123456,
                    ..Style::default()
                }),
            ),
        ]
    }

    /// Cambiar solo las unidades no toca el estilo guardado, aunque la
    /// sección no pueda mostrarlo tal cual.
    #[test]
    fn changing_only_the_units_leaves_the_saved_style_as_it_is() {
        for (case, mut doc) in with_odd_styles() {
            let before = style_record(&doc);
            let mailbox = Mailbox::default();
            let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
            accept(&mut c, &mailbox, &mut doc, METRES).unwrap();
            assert_eq!(units::load(&doc), Ok(Choice::Fixed(6)), "{case}");
            assert_eq!(style_record(&doc), before, "{case}");
            assert_eq!(doc.undo_groups, [UNDO_LABEL], "{case}");
        }
    }

    /// Aceptar sin cambiar nada no escribe nada, tampoco con esos estilos.
    #[test]
    fn accepting_unchanged_leaves_a_style_the_dialog_cannot_show() {
        for (case, mut doc) in with_odd_styles() {
            let before = style_record(&doc);
            let mailbox = Mailbox::default();
            let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
            accept(&mut c, &mailbox, &mut doc, 0).unwrap();
            assert_eq!(style_record(&doc), before, "{case}");
            assert!(!doc.modified, "{case}");
            assert!(doc.undo_groups.is_empty(), "{case}");
        }
    }

    /// Cambiar solo el estilo (como desde `STLN STYLE`) no toca un
    /// registro de unidades que no se lee.
    #[test]
    fn changing_only_the_style_leaves_the_units_record_as_it_is() {
        let mut doc = street(4, 800.0);
        let broken = vec![codec::objects::XRecordEntry::string(1, "{")];
        doc.create(&["STEERLINE", "SETTINGS"], "UNITS", broken.clone())
            .unwrap();
        let mailbox = Mailbox::default();
        let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
        let mut values = shown(&c.modal_dialog().unwrap());
        values.insert("path_color".into(), DialogValue::Text("5".into()));
        submit(&mut c, &mailbox, &mut doc, values).unwrap();
        assert_eq!(
            crate::style::load(&doc).unwrap().map(|s| s.path.color),
            Some(Some(5))
        );
        assert_eq!(
            doc.read(&["STEERLINE", "SETTINGS"], "UNITS").unwrap(),
            broken
        );
    }

    /// Un campo devuelto a lo que mostraba no es un cambio; el mismo número
    /// escrito de otra forma, tampoco.
    #[test]
    fn a_field_put_back_as_it_was_is_not_a_change() {
        for (case, mut doc) in with_odd_styles() {
            let before = style_record(&doc);
            let mailbox = Mailbox::default();
            let mut c = SettingsCommand::start(&doc, mailbox.later(0), None, Standard::Mop);
            let mut values = shown(&c.modal_dialog().unwrap());
            let DialogValue::Text(spacing) = values["hatch_spacing"].clone() else {
                panic!("la separación del achurado");
            };
            values.insert(
                "hatch_spacing".into(),
                DialogValue::Text(format!(" {} ", spacing.replace(',', "."))),
            );
            submit(&mut c, &mailbox, &mut doc, values).unwrap();
            assert_eq!(style_record(&doc), before, "{case}");
            assert!(!doc.modified, "{case}");
        }
    }
}
