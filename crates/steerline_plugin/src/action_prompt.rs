//! `STLN` solo: la pregunta «Acción». En la línea de comandos de OCS el
//! Espacio envía la línea, así que la acción no se puede escribir detrás de
//! `STLN` sin un `>` delante. La pregunta la pide aparte, con una palabra que
//! Espacio o Enter envían, y arma la línea entera, como la escribiría el
//! usuario. Enter sin palabra conduce; un clic conduce desde ese punto.
//! `LIBRARY`, `VEHICLE` y `CUSTOM` preguntan después el id del vehículo.
//! Con `>` delante, la respuesta lleva más que la palabra y corre como esa
//! línea entera. La línea que envía encuentra la selección que había al
//! escribir `STLN`.

use std::sync::{Arc, Mutex, MutexGuard};

use codec::Handle;
use ocs_plugin_api::host::{CommandStep, HostApi, InteractiveCommand, InteractiveInputKind};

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
    /// La selección de cuando se escribió `STLN`.
    kept: Kept,
}

/// La selección de cuando se escribió `STLN`, en su pestaña, y dónde
/// guardarla para la línea que envíe la pregunta.
#[derive(Debug, Default)]
struct Kept {
    carry: Carry,
    tab: u64,
    handles: Vec<Handle>,
}

/// La selección guardada para la línea que envía la pregunta. OCS vacía la
/// selección antes de correr la línea que envía un comando de complemento
/// (`handle_script`); con lo guardado, la acción respondida en «Acción» ve
/// la misma selección que escrita en una línea (`>STLN SIMULATE`).
#[derive(Debug, Clone, Default)]
pub struct Carry(Arc<Mutex<Option<Carried>>>);

/// La selección guardada, con la línea y la pestaña para las que se guardó.
#[derive(Debug)]
struct Carried {
    tab: u64,
    line: String,
    handles: Vec<Handle>,
}

impl Carry {
    fn slot(&self) -> MutexGuard<'_, Option<Carried>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Antes de correr `line`, la siguiente línea de Steerline: si es la que
    /// envió la pregunta, en la misma pestaña, y OCS vació la selección, la
    /// vuelve a poner. Sea cual sea la línea, lo guardado se descarta.
    pub fn restore(&self, host: &mut dyn HostApi, line: &str) {
        let Some(carried) = self.slot().take() else {
            return;
        };
        if carried.tab == host.tab_id()
            && carried.line.eq_ignore_ascii_case(line.trim())
            && host.selection().is_empty()
        {
            // Si una entidad ya no está, OCS rechaza la selección entera, y
            // la acción sigue como sin selección.
            let _ = host.set_selection(&carried.handles);
        }
    }
}

impl ActionPrompt {
    /// La pregunta de `STLN` escrito en `host`, que guarda en `carry` la
    /// selección de ahora para la línea que envíe.
    pub fn keeping(host: &dyn HostApi, carry: &Carry) -> ActionPrompt {
        ActionPrompt {
            kept: Kept {
                carry: carry.clone(),
                tab: host.tab_id(),
                handles: host.selection(),
            },
            ..ActionPrompt::default()
        }
    }

    /// Envía `line`, con la selección guardada para ella.
    fn send(&self, line: String) -> CommandStep {
        if !self.kept.handles.is_empty() {
            *self.kept.carry.slot() = Some(Carried {
                tab: self.kept.tab,
                line: line.clone(),
                handles: self.kept.handles.clone(),
            });
        }
        CommandStep::Dispatch(line)
    }

    /// La línea de la acción `action`, sin nada más.
    fn run(&self, action: &str) -> CommandStep {
        self.send(format!("STLN {action}"))
    }
}

/// `text` en una sola línea, con un espacio entre sus palabras: OCS corre
/// lo que sigue a un salto de línea (Mayús+Enter en el id) como otro
/// comando.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// La línea que conduce desde `pt`, con las coordenadas como las escribe
/// Rust (con punto decimal), que `commands::start_point` vuelve a leer.
pub fn drive_from(pt: [f64; 3]) -> String {
    let [x, y, z] = pt;
    format!("STLN DRIVE {x},{y},{z}")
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
            Step::Action => {
                // Con `>` delante, la respuesta lleva más que la palabra.
                let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
                let rest = rest.trim();
                match commands::listed_action(word) {
                    // El id se pregunta aparte aunque venga escrito: en esta
                    // pregunta la calculadora de OCS cambia el texto
                    // (`dg2018-b3-1` llega como `dg2018-b2`).
                    Some(action) if commands::takes_vehicle_id(action) => {
                        self.note = None;
                        self.step = Step::VehicleId(action);
                        CommandStep::NeedPoint
                    }
                    Some(action) if rest.is_empty() => self.run(action),
                    // Como `>STLN <palabra> <resto>` en una línea.
                    Some(_) => {
                        self.send(format!("STLN {} {}", word.to_uppercase(), one_line(rest)))
                    }
                    None => {
                        let command = format!("STLN {}", word.to_uppercase());
                        self.note = Some(tr!("commands", "unknown", command = command));
                        CommandStep::NeedPoint
                    }
                }
            }
            Step::VehicleId(action) if text.is_empty() => self.run(action),
            Step::VehicleId(action) => self.send(format!("STLN {action} {}", one_line(text))),
        }
    }

    fn on_enter(&mut self) -> CommandStep {
        match self.step {
            Step::Action => self.run("DRIVE"),
            Step::VehicleId(action) => self.run(action),
        }
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        match self.step {
            Step::Action => self.send(drive_from(pt)),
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

    /// Con `>` delante, la respuesta lleva más que la palabra: corre `STLN`
    /// con todo, como `>STLN DRIVE 10,20` en una línea. LIBRARY, VEHICLE y
    /// CUSTOM preguntan el id aparte: en esta pregunta la calculadora de OCS
    /// cambia el texto (`dg2018-b3-1` llega como `dg2018-b2`, otro
    /// vehículo), y en la del id no.
    #[test]
    fn a_word_with_more_text_runs_the_whole_line() {
        assert_eq!(
            line(ActionPrompt::default().on_text_input("drive 10,20")),
            "STLN DRIVE 10,20"
        );
        let sent = line(ActionPrompt::default().on_text_input("continuar  nueva"));
        assert_eq!(parse(&sent), Some(Ok(Command::ContinueNew)), "{sent}");
        for text in ["LIBRARY dg2018-b2", "vehiculo e12", "custom propio-x"] {
            let mut prompt = ActionPrompt::default();
            let step = prompt.on_text_input(text);
            assert!(matches!(step, CommandStep::NeedPoint), "{text}: {step:?}");
            assert_eq!(prompt.prompt(), "Id del vehículo <ninguno>:", "{text}");
        }
        let mut prompt = ActionPrompt::default();
        prompt.on_text_input("volar alto");
        assert_eq!(
            prompt.prompt(),
            "Comando desconocido: STLN VOLAR. Acción <DRIVE>:"
        );
    }

    /// Un salto de línea en lo escrito (Mayús+Enter en el id) no parte la
    /// línea que se envía: OCS correría lo que sigue como otro comando.
    #[test]
    fn a_line_break_never_reaches_the_line() {
        let mut prompt = ActionPrompt::default();
        prompt.on_text_input("library");
        let sent = line(prompt.on_text_input("ficha-x\nERASE"));
        assert_eq!(sent, "STLN LIBRARY ficha-x ERASE");
        assert!(matches!(parse(&sent), Some(Err(_))), "{sent}");
        let sent = line(ActionPrompt::default().on_text_input("drive 1,2\r\nERASE"));
        assert_eq!(sent, "STLN DRIVE 1,2 ERASE");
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
