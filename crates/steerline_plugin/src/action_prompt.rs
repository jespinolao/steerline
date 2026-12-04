//! `STLN` solo: la pregunta «Acción». En la línea de comandos de OCS el
//! Espacio envía la línea, así que la acción no se puede escribir detrás de
//! `STLN` sin un `>` delante. La pregunta la pide aparte, con una palabra que
//! Espacio o Enter envían, y arma la línea entera, como la escribiría el
//! usuario. Enter sin palabra conduce; un clic conduce desde ese punto.
//! `LIBRARY`, `VEHICLE` y `CUSTOM` preguntan después el id del vehículo.

use ocs_plugin_api::host::{CommandStep, InteractiveCommand, InteractiveInputKind};

use crate::commands;
use crate::edit::asking;

/// Lo que pregunta `ActionPrompt`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Step {
    /// La acción, con una palabra.
    #[default]
    Action,
    /// El id del vehículo de la acción `LIBRARY`, `VEHICLE` o `CUSTOM`.
    VehicleId(&'static str),
}

/// `STLN`: la pregunta «Acción».
#[derive(Debug, Default)]
pub struct ActionPrompt {
    step: Step,
    /// El error de la última palabra, delante de la pregunta.
    note: Option<String>,
}

/// La línea que conduce desde `pt`, con las coordenadas como las escribe
/// Rust (con punto decimal), que `commands::start_point` vuelve a leer.
pub fn drive_from(pt: [f64; 3]) -> String {
    let [x, y, z] = pt;
    format!("STLN DRIVE {x},{y},{z}")
}

/// La línea de la acción `action`, sin nada más.
fn run(action: &str) -> CommandStep {
    CommandStep::Dispatch(format!("STLN {action}"))
}

impl InteractiveCommand for ActionPrompt {
    fn prompt(&self) -> String {
        match self.step {
            Step::Action => asking(&self.note, &tr!("commands", "action")),
            Step::VehicleId(_) => tr!("commands", "vehicle-id"),
        }
    }

    fn input_kind(&self) -> InteractiveInputKind {
        match self.step {
            Step::Action => InteractiveInputKind::SingleToken,
            // El id llega tal cual: sin la calculadora de OCS y con sus
            // mayúsculas (`@CONTRAFASE`).
            Step::VehicleId(_) => InteractiveInputKind::FreeText,
        }
    }

    fn on_text_input(&mut self, text: &str) -> CommandStep {
        let text = text.trim();
        match self.step {
            Step::Action => match commands::listed_action(text) {
                Some(action) if commands::takes_vehicle_id(action) => {
                    self.note = None;
                    self.step = Step::VehicleId(action);
                    CommandStep::NeedPoint
                }
                Some(action) => run(action),
                None => {
                    let command = format!("STLN {}", text.to_uppercase());
                    self.note = Some(tr!("commands", "unknown", command = command));
                    CommandStep::NeedPoint
                }
            },
            Step::VehicleId(action) if text.is_empty() => run(action),
            Step::VehicleId(action) => CommandStep::Dispatch(format!("STLN {action} {text}")),
        }
    }

    fn on_enter(&mut self) -> CommandStep {
        match self.step {
            Step::Action => run("DRIVE"),
            Step::VehicleId(action) => run(action),
        }
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        match self.step {
            Step::Action => CommandStep::Dispatch(drive_from(pt)),
            Step::VehicleId(_) => CommandStep::NeedPoint,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{argument, help, parse, start_point, Command};

    /// La línea que envía `step`.
    fn line(step: CommandStep) -> String {
        match step {
            CommandStep::Dispatch(line) => line,
            other => panic!("se esperaba una línea: {other:?}"),
        }
    }

    /// `STLN` solo pregunta la acción con una palabra; entre `< >`, la que
    /// corre Enter.
    #[test]
    fn stln_alone_asks_the_action_with_drive_as_default() {
        let prompt = ActionPrompt::default();
        assert_eq!(prompt.prompt(), "Acción <DRIVE>:");
        assert_eq!(prompt.input_kind(), InteractiveInputKind::SingleToken);
    }

    /// La palabra, en inglés o en español y sin distinguir mayúsculas, envía
    /// la línea de su acción, en inglés.
    #[test]
    fn a_word_runs_its_command() {
        for (word, expected) in [
            ("template", "STLN TEMPLATE"),
            ("plantilla", "STLN TEMPLATE"),
            ("3d", "STLN 3D"),
            ("free", "STLN FREE"),
        ] {
            let sent = line(ActionPrompt::default().on_text_input(word));
            assert_eq!(sent, expected, "{word}");
        }
    }

    /// Enter sin palabra conduce.
    #[test]
    fn enter_drives() {
        assert_eq!(line(ActionPrompt::default().on_enter()), "STLN DRIVE");
    }

    /// Un clic conduce desde ese punto: la línea lo lleva, y el lector lo
    /// vuelve a leer igual.
    #[test]
    fn a_click_drives_from_that_point() {
        let sent = line(ActionPrompt::default().on_point([10.0, 20.5, 0.0]));
        assert_eq!(sent, "STLN DRIVE 10,20.5,0");
        assert_eq!(parse(&sent), Some(Ok(Command::Drive)));
        assert_eq!(
            argument(&sent).and_then(start_point),
            Some([10.0, 20.5, 0.0])
        );
    }

    /// Una palabra que no es una acción deja el error delante de la misma
    /// pregunta, que se responde igual; si la siguiente pregunta el id del
    /// vehículo, el error ya no se muestra.
    #[test]
    fn an_unknown_word_is_reported_and_asked_again() {
        let mut prompt = ActionPrompt::default();
        let step = prompt.on_text_input("volar");
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert_eq!(
            prompt.prompt(),
            "Comando desconocido: STLN VOLAR. Acción <DRIVE>:"
        );
        assert_eq!(prompt.input_kind(), InteractiveInputKind::SingleToken);
        assert_eq!(line(prompt.on_text_input("copy")), "STLN COPY");

        let mut prompt = ActionPrompt::default();
        prompt.on_text_input("volar");
        let step = prompt.on_text_input("library");
        assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
        assert_eq!(prompt.prompt(), "Id del vehículo <ninguno>:");
    }

    /// Las líneas que envía Steerline no se responden en la pregunta: no
    /// figuran en la lista de comandos.
    #[test]
    fn internal_commands_are_not_actions() {
        for word in ["finish", "resume", "pick", "terminar"] {
            let mut prompt = ActionPrompt::default();
            let step = prompt.on_text_input(word);
            assert!(matches!(step, CommandStep::NeedPoint), "{word}: {step:?}");
            assert_eq!(
                prompt.prompt(),
                format!(
                    "Comando desconocido: STLN {}. Acción <DRIVE>:",
                    word.to_uppercase()
                )
            );
        }
    }

    /// LIBRARY, VEHICLE y CUSTOM preguntan después el id del vehículo, que
    /// se escribe tal cual; Enter sigue sin él.
    #[test]
    fn library_vehicle_and_custom_ask_the_vehicle_id() {
        for (word, expected) in [
            ("library", "STLN LIBRARY"),
            ("vehiculo", "STLN VEHICLE"),
            ("propio", "STLN CUSTOM"),
        ] {
            let mut prompt = ActionPrompt::default();
            let step = prompt.on_text_input(word);
            assert!(matches!(step, CommandStep::NeedPoint), "{word}: {step:?}");
            assert_eq!(prompt.prompt(), "Id del vehículo <ninguno>:", "{word}");
            assert_eq!(
                prompt.input_kind(),
                InteractiveInputKind::FreeText,
                "{word}"
            );
            assert_eq!(line(prompt.on_enter()), expected, "{word}");
        }
    }

    /// El id llega a la línea con sus mayúsculas y sus signos; solo pierde
    /// los espacios de los extremos.
    #[test]
    fn the_vehicle_id_reaches_the_line_unchanged() {
        let mut prompt = ActionPrompt::default();
        prompt.on_text_input("custom");
        assert_eq!(
            line(prompt.on_text_input(" Propio-Mi-Bus@CONTRAFASE ")),
            "STLN CUSTOM Propio-Mi-Bus@CONTRAFASE"
        );
    }

    /// Cada comando de la lista se puede responder en la pregunta, y la
    /// línea que envía es ese mismo comando.
    #[test]
    fn every_listed_action_can_be_answered() {
        let rows = help();
        for (command, _) in rows.iter().filter(|(command, _)| *command != "STLN") {
            let command = command.trim_end_matches(" [id]");
            let word = command.strip_prefix("STLN ").expect(command);
            let mut prompt = ActionPrompt::default();
            let step = match prompt.on_text_input(word) {
                CommandStep::NeedPoint => prompt.on_enter(),
                step => step,
            };
            let sent = line(step);
            assert!(matches!(parse(command), Some(Ok(_))), "{command}");
            assert_eq!(parse(&sent), parse(command), "{command}: {sent}");
        }
    }
}
