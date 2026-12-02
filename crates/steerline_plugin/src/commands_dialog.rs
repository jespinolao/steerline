//! `STLN COMANDOS` (el botón «Comandos», junto a la tuerca): el cuadro
//! «Comandos de Steerline», con la lista de los comandos que se escriben y lo
//! que hace cada uno (`commands::help`), solo para leerla. No abre el buzón
//! ni escribe en el dibujo. Pulsado en medio de una conducción, que OCS deja
//! guardada para atender el botón, al cerrarse la retoma como el cuadro
//! Volante, con `STLN RETOMAR`.

use ocs_plugin_api::dialog::{DialogControl, DialogDef, DialogResponse, TextStyle, VerticalAlign};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};

/// `STLN COMANDOS`.
#[derive(Default)]
pub struct CommandsDialog {
    /// Hay una conducción guardada que retomar al cerrar el cuadro.
    resume: bool,
    closed: bool,
}

/// Un texto de la lista, sin id: nada que cambiar ni que el cuadro devuelva.
fn plain(text: String, style: TextStyle) -> DialogControl {
    DialogControl::StyledText {
        text,
        style,
        align_h: None,
    }
}

/// Una columna con los comandos como se escriben, destacados, y al lado otra
/// con lo que hace cada uno, una línea por comando. El cuadro de OCS no tiene
/// tablas de solo texto; dos columnas de textos de la misma altura quedan
/// alineadas fila a fila mientras ninguna línea se parta, y cada una cabe en
/// el ancho del cuadro.
fn commands_table() -> DialogControl {
    let (commands, texts): (Vec<_>, Vec<_>) = crate::commands::help()
        .into_iter()
        .map(|(command, text)| {
            (
                plain(command.to_string(), TextStyle::Strong),
                plain(text, TextStyle::Normal),
            )
        })
        .unzip();
    DialogControl::Row {
        controls: vec![
            DialogControl::column(commands),
            DialogControl::column(texts),
        ],
        align_h: None,
        align_v: Some(VerticalAlign::Top),
    }
}

impl CommandsDialog {
    /// El cuadro; con `resume`, retoma al cerrarse la conducción guardada.
    pub fn new(resume: bool) -> CommandsDialog {
        CommandsDialog {
            resume,
            closed: false,
        }
    }

    fn close(&mut self, accepted: bool) -> CommandStep {
        self.closed = true;
        match (self.resume, accepted) {
            (true, _) => CommandStep::Dispatch(crate::steering::RESUME.into()),
            (false, true) => CommandStep::Done,
            (false, false) => CommandStep::Cancel,
        }
    }

    fn dialog(&self) -> DialogDef {
        DialogDef::new(tr!("commands-dialog", "title"))
            .submit_label(tr!("common", "close"))
            // Sin botón Cancelar: el cuadro no tiene nada que deshacer.
            .cancel_label(String::new())
            .width(720.0)
            .with_control(commands_table())
    }
}

impl InteractiveCommand for CommandsDialog {
    fn prompt(&self) -> String {
        tr!("commands-dialog", "prompt")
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

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        self.close(matches!(response, DialogResponse::Submitted(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada comando del cuadro, como se escribe y con lo que hace. El cuadro
    /// es una fila con dos columnas de textos, arriba: la de los comandos,
    /// destacados, y la de lo que hace cada uno, una línea por comando.
    fn listed_commands(def: &DialogDef) -> Vec<(String, String)> {
        let [row] = def.rows.as_slice() else {
            panic!("una sola fila: {:?}", def.rows);
        };
        let [DialogControl::Row {
            controls,
            align_v: Some(VerticalAlign::Top),
            ..
        }] = row.controls.as_slice()
        else {
            panic!("dos columnas, arriba: {:?}", row.controls);
        };
        let [DialogControl::Column {
            controls: commands, ..
        }, DialogControl::Column {
            controls: texts, ..
        }] = controls.as_slice()
        else {
            panic!("dos columnas: {controls:?}");
        };
        assert_eq!(commands.len(), texts.len(), "una línea por comando");
        let text = |control: &DialogControl, wanted: TextStyle| match control {
            DialogControl::StyledText {
                text,
                style,
                align_h: None,
            } if *style == wanted => text.clone(),
            other => panic!("se esperaba un texto {wanted:?}: {other:?}"),
        };
        commands
            .iter()
            .zip(texts)
            .map(|(command, what)| {
                (
                    text(command, TextStyle::Strong),
                    text(what, TextStyle::Normal),
                )
            })
            .collect()
    }

    /// El cuadro es la lista de comandos (`commands::help`): cada comando que
    /// se escribe, una vez, con lo que hace en una línea. Un solo botón lo
    /// cierra; cerrarlo, con él o con Escape, termina el comando.
    #[test]
    fn the_dialog_lists_every_typed_command_with_what_it_does() {
        let mut dialog = CommandsDialog::default();
        let def = dialog.modal_dialog().expect("el cuadro se abre al empezar");
        assert_eq!(def.title, "Comandos de Steerline");
        assert_eq!(def.submit_label, "Cerrar");
        assert!(def.cancel_label.is_empty(), "sin Cancelar");
        let listed = listed_commands(&def);
        let list: Vec<(String, String)> = crate::commands::help()
            .into_iter()
            .map(|(command, text)| (command.to_string(), text))
            .collect();
        assert_eq!(listed, list);
        assert_eq!(listed.len(), 25);
        assert_eq!(
            listed[..2],
            [
                (
                    "STLN".to_string(),
                    "Conduce el vehículo actual por el plano.".to_string()
                ),
                (
                    "STLN CONTINUAR".to_string(),
                    "Sigue una trayectoria desde donde terminó.".to_string()
                ),
            ]
        );
        assert!(listed.iter().any(|(command, _)| command == "STLN COMANDOS"));
        assert!(dialog.prompt().contains("Comandos de Steerline"));
        assert!(matches!(
            dialog.on_dialog_response(DialogResponse::Submitted(Default::default())),
            CommandStep::Done
        ));
        assert!(dialog.modal_dialog().is_none());
        let mut dialog = CommandsDialog::default();
        assert!(matches!(
            dialog.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        assert!(dialog.modal_dialog().is_none());
        let mut dialog = CommandsDialog::default();
        assert!(matches!(dialog.on_enter(), CommandStep::Cancel));
        assert!(dialog.modal_dialog().is_none());
    }

    /// Con una conducción guardada que retomar, el cuadro la retoma al
    /// cerrarse, con su botón o con Escape, como Volante: con `STLN RETOMAR`.
    #[test]
    fn closing_resumes_a_kept_drive_with_retomar() {
        for response in [
            DialogResponse::Submitted(Default::default()),
            DialogResponse::Cancelled,
        ] {
            let mut dialog = CommandsDialog::new(true);
            assert!(dialog.modal_dialog().is_some());
            let step = dialog.on_dialog_response(response);
            assert!(
                matches!(&step, CommandStep::Dispatch(line) if line == crate::steering::RESUME),
                "{step:?}"
            );
            assert!(dialog.modal_dialog().is_none());
        }
    }

    /// Los comandos van en una columna y lo que hace cada uno en la de al
    /// lado, a la misma altura, como en la ayuda de antes. Quedan alineadas
    /// mientras ninguna línea se parta: cada una cabe en el ancho del cuadro,
    /// en cada idioma. Con la letra de Windows a 12 px, los comandos
    /// ocupan 175 px y la línea más larga (80 caracteres a lo sumo) unos 400,
    /// de los cerca de 670 útiles. Una letra china, japonesa o coreana ocupa
    /// lo que dos latinas: cuenta por dos.
    #[test]
    fn the_commands_and_what_they_do_stand_in_two_aligned_columns() {
        use crate::i18n::{is_cjk, speaking, Language};
        let open = || CommandsDialog::default().modal_dialog().unwrap();
        for def in Language::ALL.map(|language| speaking(language, open)) {
            assert_eq!(def.width, Some(720.0));
            let listed = listed_commands(&def);
            assert_eq!(listed.len(), crate::commands::help().len());
            for (command, text) in &listed {
                assert!(command.chars().count() <= 25, "{command}");
                let width: usize = text.chars().map(|c| if is_cjk(c) { 2 } else { 1 }).sum();
                assert!(width <= 80, "{command}: {text}");
                assert!(
                    text.ends_with(['.', '。']) && !text.contains(['\n', '(', '（']),
                    "{command}: {text}"
                );
            }
        }
    }

    /// En inglés, el cuadro se llama «Steerline commands» y lista los mismos
    /// comandos, sin traducir y en el mismo orden, con lo que hacen en
    /// inglés; su botón dice «Close».
    #[test]
    fn the_dialog_is_in_english_too() {
        use crate::i18n::{speaking, Language};
        let open = || CommandsDialog::default().modal_dialog().unwrap();
        let english = speaking(Language::English, open);
        assert_eq!(english.title, "Steerline commands");
        assert_eq!(english.submit_label, "Close");
        let (spanish, english) = (listed_commands(&open()), listed_commands(&english));
        assert_eq!(spanish.len(), english.len());
        for ((command, es), (command_en, en)) in spanish.iter().zip(&english) {
            assert_eq!(command, command_en);
            assert_ne!(es, en, "{command}");
        }
        assert_eq!(
            english[0],
            (
                "STLN".to_string(),
                "Drives the current vehicle over the plan.".to_string()
            )
        );
    }
}
