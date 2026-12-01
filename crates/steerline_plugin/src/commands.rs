//! Comandos de la línea de OCS: la palabra `STLN`, sola o seguida de la acción.

use crate::drive::Mode;

/// El prefijo de los comandos. OCS anuncia como de un complemento toda
/// palabra que empieza por uno de sus prefijos (y la corre primero en él), lo
/// muestra en su administrador de complementos y busca por él. Ningún comando,
/// alias ni nombre traducido de OCS empieza por STLN, así que no captura
/// ninguno; `parse` reclama solo la palabra entera.
pub const PREFIXES: &[&str] = &["STLN"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// `STLN`: conducir el vehículo actual por el plano.
    Drive,
    /// `STLN CONTINUAR`: seguir una trayectoria desde donde terminó.
    Continue,
    /// `STLN CONTINUAR NUEVA`: una trayectoria nueva que parte donde
    /// terminó otra, que no cambia.
    ContinueNew,
    /// `STLN COPIAR`: duplicar una trayectoria y continuar la copia.
    Copy,
    /// `STLN EDITAR`: modificar los clics de una trayectoria.
    Edit,
    /// `STLN VEHICULO [id]`: rehacer una trayectoria dibujada con el
    /// vehículo `id` (sin él, el que se elija en la biblioteca).
    ChangeVehicle,
    /// `STLN DESENGANCHAR`: rehacer una trayectoria de un vehículo
    /// articulado solo con su unidad delantera.
    Uncouple,
    /// `STLN BORRAR`: quitar una trayectoria dibujada.
    Delete,
    /// `STLN QUITAR`: quitar el último tramo de una trayectoria dibujada.
    RemoveLast,
    /// `STLN FICHA`: poner la ficha del vehículo junto a una trayectoria.
    Stamp,
    /// `STLN SIMULAR [id]`: la trayectoria que se simula (la
    /// seleccionada o la que se elija) y su cuadro «Simular». Al elegirla,
    /// el comando envía `STLN SIMULAR <id>`, que abre el cuadro de esa
    /// trayectoria: OCS abre el cuadro de un comando al empezarlo.
    Simulate,
    /// `STLN PERFIL`: el cuadro «Perfil de velocidad», la trayectoria y
    /// el punto de su gráfico.
    Profile,
    /// `STLN 3D`: alternar las mallas a lo largo de una trayectoria.
    Model3d,
    /// `STLN PLANTILLA`: dibujar un giro estándar del vehículo actual.
    Template,
    /// `STLN ESQUINA`: un giro de cualquier ángulo con recto de entrada y
    /// de salida, y rótulos.
    Corner,
    /// `STLN ESTILO`: el cuadro «Configuración de Steerline», como la
    /// tuerca; tiene el estilo de las trayectorias del dibujo.
    Style,
    /// `STLN CONFIGURACION` (también `CONFIGURACIÓN`): el cuadro
    /// «Configuración de Steerline», con las unidades del dibujo y el estilo
    /// de las trayectorias.
    Settings,
    /// `STLN COMANDOS`: el cuadro con la lista de los comandos, solo para
    /// leerla.
    Commands,
    /// `STLN BIBLIOTECA [id]`: lista los vehículos o fija el actual.
    Library,
    /// `STLN PROPIO [id]`: definir un vehículo propio a partir del vehículo
    /// `id` (sin él, el actual).
    CustomVehicle,
    /// `STLN LIBRE` / `STLN RECTO` / `STLN ARCO`: retoma la conducción en curso en
    /// ese modo.
    Mode(Mode),
    /// `STLN VOLANTE`: el radio de giro del modo libre y del arco.
    Steering,
    /// `STLN ATRAS` (también `ATRÁS`): retoma la conducción en curso con
    /// el sentido de marcha cambiado, en el mismo modo.
    Reverse,
    /// `STLN RETOMAR`: la envía el cuadro Volante al cerrarse, para
    /// retomar la conducción guardada sin cambiar su modo. No figura en la
    /// lista de comandos.
    Resume,
    /// `STLN ELEGIR <comando>:<vehículo>`: la envía el selector que se
    /// abre cuando el vehículo actual ya no está, para fijar el elegido y
    /// seguir con el comando. No figura en la lista de comandos.
    Pick,
    /// `STLN TERMINAR <n>`: la envía un comando interactivo al terminar,
    /// para escribir con el dibujo a mano (un paso de un comando interactivo
    /// no lo tiene) lo que dejó en el buzón con la generación `n`.
    Finish(Option<u64>),
}

/// Comando con que un comando interactivo pide escribir lo que dejó en el buzón.
pub const FINISH: &str = "STLN TERMINAR";

/// La línea que pide escribir lo que dejó el comando de la generación `generation`.
pub fn finish_line(generation: u64) -> String {
    format!("{FINISH} {generation}")
}

/// `None` si la línea no es de Steerline; `Some(Err)` si lo es pero no se reconoce.
/// Un `_` o un `.` delante de `STLN` (en un script) no cuenta, como para OCS,
/// que con ellos ya la toma por de Steerline.
pub fn parse(input: &str) -> Option<Result<Command, String>> {
    let mut words = input.split_whitespace();
    if !words
        .next()?
        .trim_start_matches(['_', '.'])
        .eq_ignore_ascii_case("STLN")
    {
        return None;
    }
    let action = words.next().map(str::to_uppercase);
    let argument = words.next();
    if let Some(extra) = words.next() {
        return Some(Err(tr!("commands", "extra-word", word = extra)));
    }
    let takes_argument = matches!(
        action.as_deref(),
        Some("BIBLIOTECA" | "VEHICULO" | "VEHÍCULO" | "TERMINAR" | "PROPIO" | "ELEGIR" | "SIMULAR")
    );
    let continue_new = action.as_deref() == Some("CONTINUAR")
        && argument.is_some_and(|a| a.eq_ignore_ascii_case("NUEVA"));
    if let (Some(extra), false, false) = (argument, takes_argument, continue_new) {
        return Some(Err(tr!("commands", "extra-word", word = extra)));
    }
    Some(match action.as_deref() {
        None => Ok(Command::Drive),
        Some("CONTINUAR") if continue_new => Ok(Command::ContinueNew),
        Some("CONTINUAR") => Ok(Command::Continue),
        Some("COPIAR") => Ok(Command::Copy),
        Some("EDITAR") => Ok(Command::Edit),
        Some("VEHICULO" | "VEHÍCULO") => Ok(Command::ChangeVehicle),
        Some("DESENGANCHAR") => Ok(Command::Uncouple),
        Some("BORRAR") => Ok(Command::Delete),
        Some("QUITAR") => Ok(Command::RemoveLast),
        Some("FICHA") => Ok(Command::Stamp),
        Some("SIMULAR") => Ok(Command::Simulate),
        Some("PERFIL") => Ok(Command::Profile),
        Some("3D") => Ok(Command::Model3d),
        Some("PLANTILLA") => Ok(Command::Template),
        Some("ESQUINA") => Ok(Command::Corner),
        Some("ESTILO") => Ok(Command::Style),
        Some("CONFIGURACION" | "CONFIGURACIÓN") => Ok(Command::Settings),
        Some("COMANDOS") => Ok(Command::Commands),
        Some("BIBLIOTECA") => Ok(Command::Library),
        Some("PROPIO") => Ok(Command::CustomVehicle),
        Some("ELEGIR") => Ok(Command::Pick),
        Some("VOLANTE") => Ok(Command::Steering),
        Some("RETOMAR") => Ok(Command::Resume),
        Some("RECTO") => Ok(Command::Mode(Mode::Straight)),
        Some("ARCO") => Ok(Command::Mode(Mode::Arc)),
        Some("LIBRE") => Ok(Command::Mode(Mode::Free)),
        Some("ATRAS" | "ATRÁS") => Ok(Command::Reverse),
        Some("TERMINAR") => Ok(Command::Finish(argument.and_then(|n| n.parse().ok()))),
        Some(other) => Err(tr!(
            "commands",
            "unknown",
            command = format!("STLN {other}")
        )),
    })
}

/// El texto que sigue a la acción (`STLN BIBLIOTECA <id>`,
/// `STLN VEHICULO <id>`), si lo hay.
pub fn argument(input: &str) -> Option<&str> {
    input.split_whitespace().nth(2)
}

/// Los comandos que se escriben, cada uno como se escribe y con lo que hace
/// en una línea, en el idioma de Steerline: el cuadro «Comandos de
/// Steerline» (`commands_dialog`). Los comandos no se traducen. Los que envía Steerline
/// (`ELEGIR`, `RETOMAR`, `TERMINAR`) no figuran.
pub fn help() -> Vec<(&'static str, String)> {
    vec![
        ("STLN", tr!("help", "drive")),
        ("STLN CONTINUAR", tr!("help", "continue")),
        ("STLN CONTINUAR NUEVA", tr!("help", "continue-new")),
        ("STLN COPIAR", tr!("help", "copy")),
        ("STLN EDITAR", tr!("help", "edit")),
        ("STLN QUITAR", tr!("help", "remove-segment")),
        ("STLN VEHICULO [id]", tr!("help", "change-vehicle")),
        ("STLN DESENGANCHAR", tr!("help", "uncouple")),
        ("STLN LIBRE", tr!("help", "free")),
        ("STLN RECTO", tr!("help", "straight")),
        ("STLN ARCO", tr!("help", "arc")),
        ("STLN ATRAS", tr!("help", "reverse")),
        ("STLN VOLANTE", tr!("help", "steering")),
        ("STLN FICHA", tr!("help", "sheet")),
        ("STLN SIMULAR", tr!("help", "simulate")),
        ("STLN PERFIL", tr!("help", "profile")),
        ("STLN 3D", tr!("help", "view-3d")),
        ("STLN PLANTILLA", tr!("help", "template")),
        ("STLN ESQUINA", tr!("help", "corner")),
        ("STLN ESTILO", tr!("help", "style")),
        ("STLN BORRAR", tr!("help", "delete")),
        ("STLN BIBLIOTECA [id]", tr!("help", "library")),
        ("STLN PROPIO [id]", tr!("help", "custom")),
        ("STLN CONFIGURACION", tr!("help", "settings")),
        ("STLN COMANDOS", tr!("help", "commands")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los comandos se escriben con `STLN`: la palabra entera, sola o seguida
    /// de la acción, sin distinguir mayúsculas. Ninguna otra palabra es de
    /// Steerline: ni `STL` ni `STEERLINE`, ni las que solo empiezan por STLN
    /// (`STLNX`), ni `STLOUT`, la exportación de OCS; `parse` no las reclama
    /// y OCS las corre como siempre. El prefijo declarado es `STLN`.
    #[test]
    fn commands_are_written_with_stln_and_only_the_whole_word_is_claimed() {
        assert_eq!(parse("STLN"), Some(Ok(Command::Drive)));
        assert_eq!(parse("stln"), Some(Ok(Command::Drive)));
        assert_eq!(parse("STLN ATRAS"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("Stln  continuar "), Some(Ok(Command::Continue)));
        // Con `_` o `.` delante, como en un script: OCS los quita para
        // decidir que la línea es de Steerline (`registry.rs`, `advertises`)
        // y se la pasa así, sin quitarlos.
        assert_eq!(parse("_STLN ATRAS"), Some(Ok(Command::Reverse)));
        assert_eq!(parse(".STLN"), Some(Ok(Command::Drive)));
        assert_eq!(parse("._stln libre"), Some(Ok(Command::Mode(Mode::Free))));
        for line in [
            "STL",
            "STL ATRAS",
            "_STL ATRAS",
            "STLOUT",
            "stlout C:/pieza.stl",
            "STLNX",
            "_STLNX",
            "STLN_ATRAS",
            "STLN-ATRAS",
            "STLNATRAS",
            "STEERLINE",
            "STEERLINE ATRAS",
        ] {
            assert_eq!(parse(line), None, "{line}");
        }
        assert_eq!(finish_line(7), "STLN TERMINAR 7");
        assert_eq!(PREFIXES, ["STLN"]);
    }

    #[test]
    fn only_stln_lines_are_claimed() {
        assert_eq!(parse("LINE"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("STLNX"), None);
    }

    #[test]
    fn actions_ignore_case_and_extra_spaces() {
        assert_eq!(parse("STLN"), Some(Ok(Command::Drive)));
        assert_eq!(parse("stln  continuar "), Some(Ok(Command::Continue)));
        assert_eq!(parse("Stln vehículo"), Some(Ok(Command::ChangeVehicle)));
        assert_eq!(
            parse("STLN BIBLIOTECA yutong-e12"),
            Some(Ok(Command::Library))
        );
        assert_eq!(parse(FINISH), Some(Ok(Command::Finish(None))));
    }

    /// Si la lista de comandos tiene `command`, tal como se escribe.
    fn listed(command: &str) -> bool {
        help().iter().any(|(listed, _)| *listed == command)
    }

    #[test]
    fn the_continue_variants_parse_and_are_listed() {
        assert_eq!(
            parse("STLN CONTINUAR NUEVA"),
            Some(Ok(Command::ContinueNew))
        );
        assert_eq!(
            parse("stln  continuar  nueva "),
            Some(Ok(Command::ContinueNew))
        );
        assert_eq!(parse("STLN COPIAR"), Some(Ok(Command::Copy)));
        assert_eq!(parse("stln copiar"), Some(Ok(Command::Copy)));
        // Cualquier otra palabra sobra, como en los demás comandos.
        assert!(matches!(parse("STLN CONTINUAR x"), Some(Err(_))));
        assert!(matches!(parse("STLN COPIAR x"), Some(Err(_))));
        assert!(matches!(parse("STLN EDITAR NUEVA"), Some(Err(_))));
        assert!(listed("STLN CONTINUAR NUEVA"));
        assert!(listed("STLN COPIAR"));
    }

    /// La lista de comandos de hoy: cada comando como se escribe, una vez y
    /// en este orden, con lo que hace en una línea.
    #[test]
    fn the_commands_list_keeps_its_commands_and_lines() {
        let want = [
            ("STLN", "Conduce el vehículo actual por el plano."),
            (
                "STLN CONTINUAR",
                "Sigue una trayectoria desde donde terminó.",
            ),
            (
                "STLN CONTINUAR NUEVA",
                "Trayectoria nueva desde el final de otra, que no cambia.",
            ),
            ("STLN COPIAR", "Duplica una trayectoria y sigue la copia."),
            ("STLN EDITAR", "Modifica los clics de una trayectoria."),
            (
                "STLN QUITAR",
                "Quita el último tramo de una trayectoria dibujada.",
            ),
            (
                "STLN VEHICULO [id]",
                "Rehace una trayectoria con ese vehículo o con uno de la biblioteca.",
            ),
            (
                "STLN DESENGANCHAR",
                "Rehace una trayectoria articulada solo con el tractor.",
            ),
            (
                "STLN LIBRE",
                "Modo por defecto: el vehículo sigue al cursor.",
            ),
            (
                "STLN RECTO",
                "Al conducir, cada punto sigue la dirección actual.",
            ),
            ("STLN ARCO", "Arco de radio fijo; el punto fija su ángulo."),
            (
                "STLN ATRAS",
                "Al conducir, cambia entre marcha atrás y adelante.",
            ),
            (
                "STLN VOLANTE",
                "Ajuste avanzado: radio de giro del Libre y del Arco.",
            ),
            ("STLN FICHA", "Ficha del vehículo junto a la trayectoria."),
            (
                "STLN SIMULAR",
                "Simula una trayectoria con velocidad y la dibuja encima.",
            ),
            (
                "STLN PERFIL",
                "Velocidad de operación a lo largo de una trayectoria.",
            ),
            (
                "STLN 3D",
                "Muestra u oculta los vehículos 3D sobre la trayectoria.",
            ),
            (
                "STLN PLANTILLA",
                "Giro estándar del vehículo, con sus radios rotulados.",
            ),
            (
                "STLN ESQUINA",
                "Giro de cualquier ángulo con entrada, salida y rótulos.",
            ),
            (
                "STLN ESTILO",
                "Color, tipo de línea, grosor y relleno de las trayectorias.",
            ),
            ("STLN BORRAR", "Quita una trayectoria dibujada."),
            (
                "STLN BIBLIOTECA [id]",
                "Lista los vehículos o fija el actual.",
            ),
            (
                "STLN PROPIO [id]",
                "Define un vehículo propio a partir de ese vehículo o el actual.",
            ),
            (
                "STLN CONFIGURACION",
                "Unidades del dibujo, norma de la fricción lateral y estilo de las trayectorias.",
            ),
            ("STLN COMANDOS", "Lista estos comandos."),
        ];
        let list = help();
        let got: Vec<(&str, &str)> = list.iter().map(|(c, t)| (*c, t.as_str())).collect();
        assert_eq!(got, want);
    }

    /// Cada comando de la lista, como se escribe (sin su `[id]` opcional), se
    /// reconoce, y como uno distinto de los demás. Los que envía Steerline
    /// no figuran.
    #[test]
    fn every_listed_command_parses_and_is_listed_once() {
        let parsed: Vec<Command> = help()
            .iter()
            .map(
                |(command, _)| match parse(command.trim_end_matches(" [id]")) {
                    Some(Ok(parsed)) => parsed,
                    other => panic!("{command}: {other:?}"),
                },
            )
            .collect();
        for (i, command) in parsed.iter().enumerate() {
            assert!(!parsed[i + 1..].contains(command), "{command:?} repetido");
        }
        for sent in ["ELEGIR", "RETOMAR", "TERMINAR"] {
            assert!(help().iter().all(|(c, _)| !c.contains(sent)), "{sent}");
        }
    }

    /// En inglés, la lista tiene los mismos comandos, sin traducir y en el
    /// mismo orden, con lo que hacen en inglés.
    #[test]
    fn the_commands_list_in_english_has_the_same_commands() {
        use crate::i18n::{speaking, Language};
        let spanish = help();
        let english = speaking(Language::English, help);
        assert_eq!(spanish.len(), english.len());
        for ((command, es), (command_en, en)) in spanish.iter().zip(&english) {
            assert_eq!(command, command_en);
            assert_ne!(es, en, "{command}");
        }
        assert_eq!(
            english[0],
            (
                "STLN",
                "Drives the current vehicle over the plan.".to_string()
            )
        );
        assert_eq!(
            english[7],
            (
                "STLN DESENGANCHAR",
                "Redoes an articulated path with the tractor only.".to_string()
            )
        );
    }

    /// `STLN COMANDOS`, el botón «Comandos» junto a la tuerca, abre la lista
    /// de los comandos, que lo incluye.
    #[test]
    fn comandos_opens_the_commands_list_and_is_listed() {
        assert_eq!(parse("STLN COMANDOS"), Some(Ok(Command::Commands)));
        assert_eq!(parse("stln comandos"), Some(Ok(Command::Commands)));
        assert!(matches!(parse("STLN COMANDOS x"), Some(Err(_))));
        assert!(listed("STLN COMANDOS"));
    }

    #[test]
    fn quitar_removes_the_last_segment() {
        assert_eq!(parse("STLN QUITAR"), Some(Ok(Command::RemoveLast)));
        assert!(listed("STLN QUITAR"));
    }

    #[test]
    fn ficha_places_the_vehicle_stamp() {
        assert_eq!(parse("STLN FICHA"), Some(Ok(Command::Stamp)));
        assert!(matches!(parse("STLN FICHA x"), Some(Err(_))));
        assert!(listed("STLN FICHA"));
    }

    #[test]
    fn simular_simulates_a_trajectory_and_is_listed() {
        assert_eq!(parse("STLN SIMULAR"), Some(Ok(Command::Simulate)));
        assert_eq!(parse("stln simular"), Some(Ok(Command::Simulate)));
        // Con el id de la trayectoria elegida: lo envía el comando al elegirla.
        let line = "STLN SIMULAR TABC12345";
        assert_eq!(parse(line), Some(Ok(Command::Simulate)));
        assert_eq!(argument(line), Some("TABC12345"));
        assert!(matches!(parse("STLN SIMULAR TABC12345 TDEF"), Some(Err(_))));
        assert!(listed("STLN SIMULAR"));
        // El nombre anterior ya no existe.
        assert_ne!(parse("STLN REPRODUCIR"), Some(Ok(Command::Simulate)));
        assert!(help().iter().all(|(c, _)| !c.contains("REPRODUCIR")));
    }

    #[test]
    fn desenganchar_uncouples_the_trailers_and_is_listed() {
        assert_eq!(parse("STLN DESENGANCHAR"), Some(Ok(Command::Uncouple)));
        assert_eq!(parse("stln desenganchar"), Some(Ok(Command::Uncouple)));
        assert!(matches!(parse("STLN DESENGANCHAR x"), Some(Err(_))));
        assert!(listed("STLN DESENGANCHAR"));
    }

    #[test]
    fn perfil_draws_a_speed_profile_and_is_listed() {
        assert_eq!(parse("STLN PERFIL"), Some(Ok(Command::Profile)));
        assert_eq!(parse("stln perfil"), Some(Ok(Command::Profile)));
        assert!(matches!(parse("STLN PERFIL x"), Some(Err(_))));
        assert!(listed("STLN PERFIL"));
    }

    #[test]
    fn plantilla_draws_a_standard_turn() {
        assert_eq!(parse("STLN PLANTILLA"), Some(Ok(Command::Template)));
        assert_eq!(parse("stln plantilla"), Some(Ok(Command::Template)));
        assert!(matches!(parse("STLN PLANTILLA x"), Some(Err(_))));
        assert!(listed("STLN PLANTILLA"));
    }

    #[test]
    fn finish_carries_the_generation() {
        assert_eq!(parse(&finish_line(7)), Some(Ok(Command::Finish(Some(7)))));
        assert_eq!(
            parse("STLN TERMINAR 12"),
            Some(Ok(Command::Finish(Some(12))))
        );
        // A mano y sin un número válido: no termina nada (lo decide el buzón).
        assert_eq!(parse("STLN TERMINAR x"), Some(Ok(Command::Finish(None))));
    }

    #[test]
    fn change_vehicle_takes_an_optional_vehicle_id() {
        assert_eq!(
            parse("STLN VEHICULO yutong-e12"),
            Some(Ok(Command::ChangeVehicle))
        );
        assert_eq!(argument("STLN VEHICULO yutong-e12"), Some("yutong-e12"));
        assert_eq!(argument("STLN VEHICULO"), None);
        assert!(matches!(parse("STLN VEHICULO a b"), Some(Err(_))));
    }

    #[test]
    fn custom_vehicle_takes_an_optional_base_id() {
        assert_eq!(parse("STLN PROPIO"), Some(Ok(Command::CustomVehicle)));
        assert_eq!(
            parse("STLN PROPIO yutong-e9"),
            Some(Ok(Command::CustomVehicle))
        );
        assert_eq!(argument("STLN PROPIO yutong-e9"), Some("yutong-e9"));
        assert_eq!(argument("STLN PROPIO"), None);
        assert!(matches!(parse("STLN PROPIO a b"), Some(Err(_))));
    }

    #[test]
    fn unknown_or_extra_words_are_reported() {
        assert!(matches!(parse("STLN VOLAR"), Some(Err(_))));
        assert!(matches!(parse("STLN BORRAR todo"), Some(Err(_))));
        assert!(matches!(parse("STLN BIBLIOTECA a b"), Some(Err(_))));
    }

    /// La ayuda (`AYUDA`) ya no es un comando: los comandos se listan en su
    /// propio cuadro (`STLN COMANDOS`). `STLN AYUDA` escrito es un comando
    /// desconocido, y ni la cinta ni la lista de comandos lo tienen.
    #[test]
    fn ayuda_is_no_longer_a_command() {
        for line in ["STLN AYUDA", "stln ayuda", "Stln Ayuda"] {
            assert_eq!(
                parse(line),
                Some(Err("Comando desconocido: STLN AYUDA.".to_string())),
                "{line}"
            );
        }
        assert!(matches!(parse("STLN AYUDA x"), Some(Err(_))));
        let ids = crate::ribbon::command_ids();
        assert!(ids.iter().all(|id| !id.contains("AYUDA")), "{ids:?}");
        assert!(help().iter().all(|(c, _)| !c.contains("AYUDA")));
    }

    #[test]
    fn cuadros_is_no_longer_a_command() {
        let Some(Err(message)) = parse("STLN CUADROS") else {
            panic!("STLN CUADROS debía rechazarse");
        };
        assert!(message.starts_with("Comando desconocido"), "{message}");
        for line in ["STLN CUADROS 2,5", "STLN CUADROS 0"] {
            assert!(matches!(parse(line), Some(Err(_))), "{line}");
        }
        assert!(help().iter().all(|(c, _)| !c.contains("CUADROS")));
    }

    #[test]
    fn straight_and_arc_set_the_drive_mode() {
        assert_eq!(parse("STLN RECTO"), Some(Ok(Command::Mode(Mode::Straight))));
        assert_eq!(parse("stln arco"), Some(Ok(Command::Mode(Mode::Arc))));
        assert_eq!(parse("STLN LIBRE"), Some(Ok(Command::Mode(Mode::Free))));
        assert!(matches!(parse("STLN RECTO ya"), Some(Err(_))));
    }

    #[test]
    fn volante_and_retomar_parse_and_only_volante_is_listed() {
        assert_eq!(parse("STLN VOLANTE"), Some(Ok(Command::Steering)));
        assert_eq!(parse("stln retomar"), Some(Ok(Command::Resume)));
        assert!(matches!(parse("STLN VOLANTE 5"), Some(Err(_))));
        assert!(listed("STLN VOLANTE"));
        assert!(help().iter().all(|(c, _)| !c.contains("RETOMAR")));
    }

    #[test]
    fn atras_parses_with_or_without_the_accent_and_is_listed() {
        assert_eq!(parse("STLN ATRAS"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("stln atrás"), Some(Ok(Command::Reverse)));
        assert!(matches!(parse("STLN ATRAS ya"), Some(Err(_))));
        assert!(listed("STLN ATRAS"));
    }

    #[test]
    fn configuracion_opens_the_settings_with_or_without_the_accent_and_is_listed() {
        assert_eq!(parse("STLN CONFIGURACION"), Some(Ok(Command::Settings)));
        assert_eq!(parse("stln configuración"), Some(Ok(Command::Settings)));
        assert!(matches!(parse("STLN CONFIGURACION x"), Some(Err(_))));
        let help = help();
        let (_, text) = help
            .iter()
            .find(|(c, _)| *c == "STLN CONFIGURACION")
            .expect("CONFIGURACION en la lista");
        // El cuadro tiene las unidades y el estilo de las trayectorias.
        assert!(
            text.contains("Unidades") && text.contains("estilo"),
            "{text}"
        );
    }

    #[test]
    fn every_ribbon_command_parses() {
        for id in crate::ribbon::command_ids() {
            assert!(matches!(parse(id), Some(Ok(_))), "{id}");
        }
    }

    #[test]
    fn library_argument_is_the_third_word() {
        assert_eq!(argument("STLN BIBLIOTECA yutong-e9"), Some("yutong-e9"));
        assert_eq!(argument("STLN BIBLIOTECA"), None);
    }
}
