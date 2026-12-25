//! Comandos de la línea de OCS: la palabra `STLN`, sola o seguida de la
//! acción. Las acciones se escriben en inglés en todos los idiomas, como los
//! comandos de OCS; los nombres en español de antes se siguen aceptando
//! escritos, y no se muestran.

use crate::drive::Mode;

/// Los prefijos de los comandos (`command_prefixes`). OCS anuncia como de un
/// complemento toda palabra que empieza por uno de sus prefijos (y la corre
/// primero en él) y busca por ellos. Ningún comando, alias ni nombre
/// traducido de OCS empieza por STLN, así que `STLN` no captura ninguno;
/// `parse` reclama solo la palabra entera.
///
/// Las entradas con espacio solo llevan a las sugerencias de OCS los
/// comandos que no tienen botón: las sugerencias ya tienen los ids de la
/// cinta. OCS compara cada prefijo con la primera palabra de la línea, así
/// que esas entradas no cambian adónde va una línea. El administrador de
/// complementos las muestra todas en «Commands:».
pub const PREFIXES: &[&str] = &["STLN", "STLN STEERING", "STLN TEMPLATE", "STLN STYLE"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// `STLN`: pregunta la acción; con Enter, conduce.
    Ask,
    /// `STLN DRIVE`: conducir el vehículo actual por el plano. Con un punto
    /// (`STLN DRIVE x,y,z`, la línea que envía la pregunta «Acción» al hacer
    /// clic), la conducción empieza en él.
    Drive,
    /// `STLN FOLLOW`: el vehículo actual recorre una línea ya dibujada.
    Follow,
    /// `STLN CONTINUE`: seguir una trayectoria desde donde terminó.
    Continue,
    /// `STLN BRANCH`: una trayectoria nueva que parte donde terminó otra,
    /// que no cambia.
    ContinueNew,
    /// `STLN COPY`: duplicar una trayectoria y continuar la copia.
    Copy,
    /// `STLN EDIT`: modificar los clics de una trayectoria.
    Edit,
    /// `STLN VEHICLE [id]`: rehacer una trayectoria dibujada con el
    /// vehículo `id` (sin él, el que se elija en la biblioteca).
    ChangeVehicle,
    /// `STLN UNCOUPLE`: desenganchar en un punto elegido una trayectoria de
    /// un vehículo articulado: desde ahí sigue solo el tractor.
    Uncouple,
    /// `STLN COUPLE`: vuelve a enganchar el remolque de una trayectoria
    /// desenganchada.
    Couple,
    /// `STLN DELETE`: quitar una trayectoria dibujada.
    Delete,
    /// `STLN REMOVE`: quitar el último tramo de una trayectoria dibujada.
    RemoveLast,
    /// `STLN SHEET`: poner la ficha del vehículo junto a una trayectoria.
    Stamp,
    /// `STLN SIMULATE [id]`: la trayectoria que se simula (la
    /// seleccionada o la que se elija) y su cuadro «Simular». Al elegirla,
    /// el comando envía `STLN SIMULATE <id>`, que abre el cuadro de esa
    /// trayectoria.
    Simulate,
    /// `STLN PROFILE`: el cuadro «Perfil de velocidad», la trayectoria y
    /// el punto de su gráfico.
    Profile,
    /// `STLN CLEARANCE [id]`: la trayectoria que se compara con soleras y obstáculos (la
    /// seleccionada o la que se elija) y su cuadro «Choques y holgura». Al elegirla, el
    /// comando envía `STLN CLEARANCE <id>`, que abre el cuadro de esa trayectoria.
    Clearance,
    /// `STLN 3D`: alternar las mallas a lo largo de una trayectoria.
    Model3d,
    /// `STLN TEMPLATE`: dibujar un giro estándar del vehículo actual.
    Template,
    /// `STLN CORNER`: un giro de cualquier ángulo con recto de entrada y
    /// de salida, y rótulos.
    Corner,
    /// `STLN STYLE`: el cuadro «Configuración de Steerline», como la
    /// tuerca; tiene el estilo de las trayectorias del dibujo.
    Style,
    /// `STLN SETTINGS`: el cuadro «Configuración de Steerline», con las
    /// unidades del dibujo y el estilo de las trayectorias.
    Settings,
    /// `STLN COMMANDS`: el cuadro con la lista de los comandos, solo para
    /// leerla.
    Commands,
    /// `STLN LIBRARY [id]`: lista los vehículos o fija el actual.
    Library,
    /// `STLN CUSTOM [id]`: definir un vehículo propio a partir del vehículo
    /// `id` (sin él, el actual).
    CustomVehicle,
    /// `STLN FREE` / `STLN STRAIGHT` / `STLN ARC`: retoma la conducción en
    /// curso en ese modo.
    Mode(Mode),
    /// `STLN STEERING`: el radio de giro del modo libre y del arco.
    Steering,
    /// `STLN REVERSE`: retoma la conducción en curso con el sentido de
    /// marcha cambiado, en el mismo modo.
    Reverse,
    /// `STLN RESUME`: la envía el cuadro Volante al cerrarse, para
    /// retomar la conducción guardada sin cambiar su modo. No figura en la
    /// lista de comandos.
    Resume,
    /// `STLN PICK <comando>:<vehículo>`: la envía el selector que se
    /// abre cuando el vehículo actual ya no está, para fijar el elegido y
    /// seguir con el comando. No figura en la lista de comandos.
    Pick,
    /// `STLN FINISH <n>`: la envía un comando interactivo al terminar,
    /// para escribir con el dibujo a mano (un paso de un comando interactivo
    /// no lo tiene) lo que dejó en el buzón con la generación `n`.
    Finish(Option<u64>),
}

/// Una acción: su nombre en inglés, el que lista el cuadro «Comandos» y el
/// que envía Steerline; los nombres en español de antes, que se siguen
/// aceptando escritos; y su comando.
struct Action {
    name: &'static str,
    spanish: &'static [&'static str],
    command: Command,
}

const fn action(name: &'static str, spanish: &'static [&'static str], command: Command) -> Action {
    Action {
        name,
        spanish,
        command,
    }
}

/// Las acciones, en el orden de la lista de comandos; las tres últimas las
/// envía Steerline y no figuran en ella. «CONTINUAR NUEVA», el nombre de
/// antes de BRANCH, tiene dos palabras: lo reconoce `parse`.
const ACTIONS: &[Action] = &[
    action("DRIVE", &["CONDUCIR"], Command::Drive),
    action("FOLLOW", &["SEGUIR"], Command::Follow),
    action("CONTINUE", &["CONTINUAR"], Command::Continue),
    action("BRANCH", &[], Command::ContinueNew),
    action("COPY", &["COPIAR"], Command::Copy),
    action("EDIT", &["EDITAR"], Command::Edit),
    action("REMOVE", &["QUITAR"], Command::RemoveLast),
    action("VEHICLE", &["VEHICULO", "VEHÍCULO"], Command::ChangeVehicle),
    action("UNCOUPLE", &["DESENGANCHAR"], Command::Uncouple),
    action("COUPLE", &["ENGANCHAR"], Command::Couple),
    action("FREE", &["LIBRE"], Command::Mode(Mode::Free)),
    action("STRAIGHT", &["RECTO"], Command::Mode(Mode::Straight)),
    action("ARC", &["ARCO"], Command::Mode(Mode::Arc)),
    action("REVERSE", &["ATRAS", "ATRÁS"], Command::Reverse),
    action("STEERING", &["VOLANTE"], Command::Steering),
    action("SHEET", &["FICHA"], Command::Stamp),
    action("SIMULATE", &["SIMULAR"], Command::Simulate),
    action("PROFILE", &["PERFIL"], Command::Profile),
    action("CLEARANCE", &["CHOQUES", "HOLGURA"], Command::Clearance),
    action("3D", &[], Command::Model3d),
    action("TEMPLATE", &["PLANTILLA"], Command::Template),
    action("CORNER", &["ESQUINA"], Command::Corner),
    action("STYLE", &["ESTILO"], Command::Style),
    action("DELETE", &["BORRAR"], Command::Delete),
    action("LIBRARY", &["BIBLIOTECA"], Command::Library),
    action("CUSTOM", &["PROPIO"], Command::CustomVehicle),
    action(
        "SETTINGS",
        &["CONFIGURACION", "CONFIGURACIÓN"],
        Command::Settings,
    ),
    action("COMMANDS", &["COMANDOS"], Command::Commands),
    action("PICK", &["ELEGIR"], Command::Pick),
    action("RESUME", &["RETOMAR"], Command::Resume),
    action("FINISH", &["TERMINAR"], Command::Finish(None)),
];

/// La acción de la palabra `word`, en inglés o en español, sin distinguir
/// mayúsculas.
fn find(word: &str) -> Option<&'static Action> {
    let word = word.to_uppercase();
    ACTIONS
        .iter()
        .find(|action| action.name == word || action.spanish.contains(&word.as_str()))
}

/// Si la acción la envía Steerline: no figura en la lista de comandos ni
/// se responde en la pregunta «Acción».
fn sent(action: &Action) -> bool {
    matches!(
        action.command,
        Command::Pick | Command::Resume | Command::Finish(_)
    )
}

/// La palabra en inglés de una acción de la lista de comandos, escrita en
/// inglés o en español, sin distinguir mayúsculas; `None` para las que envía
/// Steerline y para lo desconocido.
pub fn listed_action(word: &str) -> Option<&'static str> {
    find(word)
        .filter(|action| !sent(action))
        .map(|action| action.name)
}

/// Si la acción `action`, en inglés, pregunta después el id de un vehículo.
pub fn takes_vehicle_id(action: &str) -> bool {
    matches!(action, "LIBRARY" | "VEHICLE" | "CUSTOM")
}

/// El punto `x,y` o `x,y,z` (z = 0 si falta) de `STLN DRIVE x,y,z`, con punto
/// decimal; `None` si no lo es o si una coordenada no es finita.
pub fn start_point(argument: &str) -> Option<[f64; 3]> {
    let values = argument
        .split(',')
        .map(|value| value.parse::<f64>().ok().filter(|value| value.is_finite()))
        .collect::<Option<Vec<f64>>>()?;
    match values[..] {
        [x, y] => Some([x, y, 0.0]),
        [x, y, z] => Some([x, y, z]),
        _ => None,
    }
}

/// Comando con que un comando interactivo pide escribir lo que dejó en el buzón.
pub const FINISH: &str = "STLN FINISH";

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
    let Some(word) = words.next() else {
        return Some(Ok(Command::Ask));
    };
    let argument = words.next();
    if let Some(extra) = words.next() {
        return Some(Err(tr!("commands", "extra-word", word = extra)));
    }
    if word.eq_ignore_ascii_case("CONTINUAR")
        && argument.is_some_and(|a| a.eq_ignore_ascii_case("NUEVA"))
    {
        return Some(Ok(Command::ContinueNew));
    }
    let Some(action) = find(word) else {
        return Some(Err(tr!(
            "commands",
            "unknown",
            command = format!("STLN {}", word.to_uppercase())
        )));
    };
    let takes_argument = match action.command {
        Command::Drive => argument.is_some_and(|a| start_point(a).is_some()),
        Command::ChangeVehicle
        | Command::Simulate
        | Command::Clearance
        | Command::Library
        | Command::CustomVehicle
        | Command::Pick
        | Command::Finish(_) => true,
        _ => false,
    };
    if let (Some(extra), false) = (argument, takes_argument) {
        return Some(Err(tr!("commands", "extra-word", word = extra)));
    }
    Some(Ok(match action.command {
        Command::Finish(_) => Command::Finish(argument.and_then(|n| n.parse().ok())),
        command => command,
    }))
}

/// El texto que sigue a la acción (`STLN LIBRARY <id>`,
/// `STLN VEHICLE <id>`), si lo hay.
pub fn argument(input: &str) -> Option<&str> {
    input.split_whitespace().nth(2)
}

/// Los comandos que se escriben, cada uno como se escribe y con lo que hace
/// en una línea, en el idioma de Steerline: el cuadro «Comandos de
/// Steerline» (`commands_dialog`). Los comandos no se traducen: van en
/// inglés en todos los idiomas. Los que envía Steerline (`PICK`, `RESUME`,
/// `FINISH`) no figuran.
pub fn help() -> Vec<(&'static str, String)> {
    vec![
        ("STLN", tr!("help", "ask")),
        ("STLN DRIVE", tr!("help", "drive")),
        ("STLN FOLLOW", tr!("help", "follow")),
        ("STLN CONTINUE", tr!("help", "continue")),
        ("STLN BRANCH", tr!("help", "continue-new")),
        ("STLN COPY", tr!("help", "copy")),
        ("STLN EDIT", tr!("help", "edit")),
        ("STLN REMOVE", tr!("help", "remove-segment")),
        ("STLN VEHICLE [id]", tr!("help", "change-vehicle")),
        ("STLN UNCOUPLE", tr!("help", "uncouple")),
        ("STLN COUPLE", tr!("help", "couple")),
        ("STLN FREE", tr!("help", "free")),
        ("STLN STRAIGHT", tr!("help", "straight")),
        ("STLN ARC", tr!("help", "arc")),
        ("STLN REVERSE", tr!("help", "reverse")),
        ("STLN STEERING", tr!("help", "steering")),
        ("STLN SHEET", tr!("help", "sheet")),
        ("STLN SIMULATE", tr!("help", "simulate")),
        ("STLN PROFILE", tr!("help", "profile")),
        ("STLN CLEARANCE", tr!("help", "clearance")),
        ("STLN 3D", tr!("help", "view-3d")),
        ("STLN TEMPLATE", tr!("help", "template")),
        ("STLN CORNER", tr!("help", "corner")),
        ("STLN STYLE", tr!("help", "style")),
        ("STLN DELETE", tr!("help", "delete")),
        ("STLN LIBRARY [id]", tr!("help", "library")),
        ("STLN CUSTOM [id]", tr!("help", "custom")),
        ("STLN SETTINGS", tr!("help", "settings")),
        ("STLN COMMANDS", tr!("help", "commands")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los comandos se escriben con `STLN`: la palabra entera, sola o seguida
    /// de la acción en inglés, sin distinguir mayúsculas; `STLN` solo pregunta
    /// la acción. Ninguna otra palabra es de Steerline: ni `STL` ni
    /// `STEERLINE`, ni las que solo empiezan por STLN (`STLNX`), ni `STLOUT`,
    /// la exportación de OCS; `parse` no las reclama y OCS las corre como
    /// siempre. El prefijo declarado es `STLN`, con los tres comandos sin
    /// botón que se escriben enteros en las sugerencias de OCS.
    #[test]
    fn commands_are_written_with_stln_and_only_the_whole_word_is_claimed() {
        assert_eq!(parse("STLN"), Some(Ok(Command::Ask)));
        assert_eq!(parse("stln"), Some(Ok(Command::Ask)));
        assert_eq!(parse("STLN DRIVE"), Some(Ok(Command::Drive)));
        assert_eq!(parse("STLN REVERSE"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("Stln  continue "), Some(Ok(Command::Continue)));
        // Con `_` o `.` delante, como en un script: OCS los quita para
        // decidir que la línea es de Steerline (`registry.rs`, `advertises`)
        // y se la pasa así, sin quitarlos.
        assert_eq!(parse("_STLN REVERSE"), Some(Ok(Command::Reverse)));
        assert_eq!(parse(".STLN"), Some(Ok(Command::Ask)));
        assert_eq!(parse("._stln free"), Some(Ok(Command::Mode(Mode::Free))));
        for line in [
            "STL",
            "STL REVERSE",
            "_STL REVERSE",
            "STLOUT",
            "stlout C:/pieza.stl",
            "STLNX",
            "_STLNX",
            "STLN_REVERSE",
            "STLN-REVERSE",
            "STLNREVERSE",
            "STEERLINE",
            "STEERLINE REVERSE",
        ] {
            assert_eq!(parse(line), None, "{line}");
        }
        assert_eq!(parse("STLN FINISH 7"), Some(Ok(Command::Finish(Some(7)))));
        assert_eq!(
            PREFIXES,
            ["STLN", "STLN STEERING", "STLN TEMPLATE", "STLN STYLE"]
        );
    }

    #[test]
    fn only_stln_lines_are_claimed() {
        assert_eq!(parse("LINE"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("STLNX"), None);
    }

    #[test]
    fn actions_ignore_case_and_extra_spaces() {
        assert_eq!(parse("STLN"), Some(Ok(Command::Ask)));
        assert_eq!(parse("stln  continue "), Some(Ok(Command::Continue)));
        assert_eq!(parse("Stln vehicle"), Some(Ok(Command::ChangeVehicle)));
        assert_eq!(parse("STLN LIBRARY yutong-e12"), Some(Ok(Command::Library)));
        assert_eq!(parse(FINISH), Some(Ok(Command::Finish(None))));
    }

    /// Los nombres en español de antes se siguen aceptando escritos, en la
    /// línea completa, para quien ya los aprendió; la lista no los muestra.
    #[test]
    fn spanish_words_still_parse() {
        assert_eq!(parse("STLN PLANTILLA"), Some(Ok(Command::Template)));
        assert_eq!(
            parse("stln continuar nueva"),
            Some(Ok(Command::ContinueNew))
        );
        assert_eq!(parse("STLN VEHÍCULO e12"), Some(Ok(Command::ChangeVehicle)));
        assert_eq!(parse("STLN TERMINAR 3"), Some(Ok(Command::Finish(Some(3)))));
        assert_eq!(parse("STLN CONDUCIR"), Some(Ok(Command::Drive)));
        assert_eq!(parse("stln atrás"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("STLN ATRAS"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("stln configuración"), Some(Ok(Command::Settings)));
        assert_eq!(parse("STLN COMANDOS"), Some(Ok(Command::Commands)));
        assert_eq!(parse("STLN RETOMAR"), Some(Ok(Command::Resume)));
        assert_eq!(parse("STLN ELEGIR CONDUCIR:e12"), Some(Ok(Command::Pick)));
        assert!(help().iter().all(|(c, _)| !c.contains("PLANTILLA")));
    }

    /// `STLN DRIVE x,y,z` conduce desde ese punto: la envía la pregunta
    /// «Acción» con el punto de un clic. Otra cosa detrás de DRIVE sobra.
    #[test]
    fn drive_takes_an_optional_start_point() {
        assert_eq!(parse("STLN DRIVE 10,20.5,0"), Some(Ok(Command::Drive)));
        assert_eq!(start_point("10,20.5,0"), Some([10.0, 20.5, 0.0]));
        assert_eq!(start_point("-3,4"), Some([-3.0, 4.0, 0.0]));
        for bad in ["abc", "1,2,3,4", "1;2", "NaN,0", "1,2,inf"] {
            assert_eq!(start_point(bad), None, "{bad}");
        }
        assert!(matches!(parse("STLN DRIVE abc"), Some(Err(_))));
    }

    /// La palabra de una acción de la lista, en inglés, a partir del inglés o
    /// del español; las que envía Steerline no son acciones de la lista.
    #[test]
    fn listed_actions_come_from_english_or_spanish() {
        assert_eq!(listed_action("template"), Some("TEMPLATE"));
        assert_eq!(listed_action("Plantilla"), Some("TEMPLATE"));
        assert_eq!(listed_action("3d"), Some("3D"));
        assert_eq!(listed_action("atrás"), Some("REVERSE"));
        assert_eq!(listed_action("conducir"), Some("DRIVE"));
        for internal in [
            "PICK", "resume", "FINISH", "elegir", "retomar", "terminar", "volar",
        ] {
            assert_eq!(listed_action(internal), None, "{internal}");
        }
        assert!(
            takes_vehicle_id("LIBRARY")
                && takes_vehicle_id("VEHICLE")
                && takes_vehicle_id("CUSTOM")
        );
        assert!(!takes_vehicle_id("SIMULATE"));
    }

    /// Cada fila de la lista, salvo `STLN` solo, es `STLN <acción>` con la
    /// palabra en inglés que da `listed_action`.
    #[test]
    fn every_listed_word_is_its_own_english_action() {
        let list = help();
        let (first, rest) = list.split_first().expect("la lista no está vacía");
        assert_eq!(first.0, "STLN");
        for (command, _) in rest {
            let word = command
                .strip_prefix("STLN ")
                .expect(command)
                .trim_end_matches(" [id]");
            assert_eq!(listed_action(word), Some(word), "{command}");
        }
    }

    /// Si la lista de comandos tiene `command`, tal como se escribe.
    fn listed(command: &str) -> bool {
        help().iter().any(|(listed, _)| *listed == command)
    }

    #[test]
    fn the_continue_variants_parse_and_are_listed() {
        assert_eq!(parse("STLN BRANCH"), Some(Ok(Command::ContinueNew)));
        assert_eq!(parse("stln  branch "), Some(Ok(Command::ContinueNew)));
        assert_eq!(parse("STLN COPY"), Some(Ok(Command::Copy)));
        assert_eq!(parse("stln copy"), Some(Ok(Command::Copy)));
        // Cualquier otra palabra sobra, como en los demás comandos; el par
        // «CONTINUAR NUEVA» de antes es el único comando de dos palabras.
        assert!(matches!(parse("STLN CONTINUE x"), Some(Err(_))));
        assert!(matches!(parse("STLN CONTINUE NUEVA"), Some(Err(_))));
        assert!(matches!(parse("STLN BRANCH x"), Some(Err(_))));
        assert!(matches!(parse("STLN COPY x"), Some(Err(_))));
        assert!(matches!(parse("STLN EDIT NUEVA"), Some(Err(_))));
        assert!(listed("STLN BRANCH"));
        assert!(listed("STLN COPY"));
    }

    /// La lista de comandos de hoy: cada comando como se escribe, una vez y
    /// en este orden, con lo que hace en una línea.
    #[test]
    fn the_commands_list_keeps_its_commands_and_lines() {
        let want = [
            ("STLN", "Pide la acción; con Enter, conduce."),
            ("STLN DRIVE", "Conduce el vehículo actual por el plano."),
            (
                "STLN FOLLOW",
                "Recorre con el vehículo actual una línea ya dibujada.",
            ),
            (
                "STLN CONTINUE",
                "Continúa una trayectoria desde donde terminó.",
            ),
            (
                "STLN BRANCH",
                "Trayectoria nueva desde el final de otra, que no cambia.",
            ),
            ("STLN COPY", "Duplica una trayectoria y continúa la copia."),
            ("STLN EDIT", "Modifica los clics de una trayectoria."),
            (
                "STLN REMOVE",
                "Quita el último tramo de una trayectoria dibujada.",
            ),
            (
                "STLN VEHICLE [id]",
                "Rehace una trayectoria con ese vehículo o con uno de la biblioteca.",
            ),
            (
                "STLN UNCOUPLE",
                "Deja el remolque en un punto y sigue solo con el tractor.",
            ),
            (
                "STLN COUPLE",
                "Vuelve a enganchar el remolque de una trayectoria desenganchada.",
            ),
            (
                "STLN FREE",
                "Modo por defecto: el vehículo sigue al cursor.",
            ),
            (
                "STLN STRAIGHT",
                "Al conducir, cada punto sigue la dirección actual.",
            ),
            ("STLN ARC", "Arco de radio fijo; el punto fija su ángulo."),
            (
                "STLN REVERSE",
                "Al conducir, cambia entre marcha atrás y adelante.",
            ),
            (
                "STLN STEERING",
                "Ajuste avanzado: radio de giro del Libre y del Arco.",
            ),
            ("STLN SHEET", "Ficha del vehículo junto a la trayectoria."),
            (
                "STLN SIMULATE",
                "Simula una trayectoria con velocidad y la dibuja encima.",
            ),
            (
                "STLN PROFILE",
                "Velocidad de operación a lo largo de una trayectoria.",
            ),
            (
                "STLN CLEARANCE",
                "Marca dónde la trayectoria toca soleras u obstáculos.",
            ),
            (
                "STLN 3D",
                "Muestra u oculta los vehículos 3D sobre la trayectoria.",
            ),
            (
                "STLN TEMPLATE",
                "Giro estándar del vehículo, con sus radios rotulados.",
            ),
            (
                "STLN CORNER",
                "Giro de cualquier ángulo con entrada, salida y rótulos.",
            ),
            (
                "STLN STYLE",
                "Color, tipo de línea, grosor y relleno de las trayectorias.",
            ),
            ("STLN DELETE", "Quita una trayectoria dibujada."),
            ("STLN LIBRARY [id]", "Lista los vehículos o fija el actual."),
            (
                "STLN CUSTOM [id]",
                "Define un vehículo propio a partir de ese vehículo o el actual.",
            ),
            (
                "STLN SETTINGS",
                "Unidades del dibujo, norma de la fricción lateral y estilo de las trayectorias.",
            ),
            ("STLN COMMANDS", "Lista estos comandos."),
        ];
        let list = help();
        let got: Vec<(&str, &str)> = list.iter().map(|(c, t)| (*c, t.as_str())).collect();
        assert_eq!(got, want);
    }

    /// Cada comando de la lista, como se escribe (sin su `[id]` opcional), se
    /// reconoce, y como uno distinto de los demás. Los que envía Steerline
    /// no figuran, ni en inglés ni con sus nombres de antes.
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
        for sent in ["PICK", "RESUME", "FINISH", "ELEGIR", "RETOMAR", "TERMINAR"] {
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
            ("STLN", "Asks for the action; Enter drives.".to_string())
        );
        assert_eq!(
            english[1],
            (
                "STLN DRIVE",
                "Drives the current vehicle over the plan.".to_string()
            )
        );
        assert_eq!(
            english[2],
            (
                "STLN FOLLOW",
                "Drives the current vehicle along a line already drawn.".to_string()
            )
        );
        assert_eq!(
            english[9],
            (
                "STLN UNCOUPLE",
                "Leaves the trailer at a point and goes on with the tractor only.".to_string()
            )
        );
        assert_eq!(
            english[10],
            (
                "STLN COUPLE",
                "Recouples the trailer of an uncoupled path.".to_string()
            )
        );
    }

    /// `STLN FOLLOW`, el botón «Seguir línea», y su nombre en español.
    #[test]
    fn follow_is_a_command_in_english_and_in_spanish() {
        for typed in ["STLN FOLLOW", "stln follow", "STLN SEGUIR"] {
            assert_eq!(parse(typed), Some(Ok(Command::Follow)), "{typed}");
        }
        assert!(matches!(parse("STLN FOLLOW 3"), Some(Err(_))));
        assert_eq!(listed_action("seguir"), Some("FOLLOW"));
    }

    /// `STLN CLEARANCE`, el botón «Choques», con o sin el id de la trayectoria, y sus
    /// nombres en español.
    #[test]
    fn clearance_is_a_command_in_english_and_in_spanish() {
        for typed in [
            "STLN CLEARANCE",
            "stln clearance T1",
            "STLN CHOQUES",
            "STLN HOLGURA",
        ] {
            assert_eq!(parse(typed), Some(Ok(Command::Clearance)), "{typed}");
        }
        assert_eq!(argument("STLN CLEARANCE T1"), Some("T1"));
        assert!(matches!(parse("STLN CLEARANCE T1 x"), Some(Err(_))));
        assert_eq!(listed_action("choques"), Some("CLEARANCE"));
        assert!(!takes_vehicle_id("CLEARANCE"));
        assert!(listed("STLN CLEARANCE"));
    }

    /// `STLN COMMANDS`, el botón «Comandos» junto a la tuerca, abre la lista
    /// de los comandos, que lo incluye.
    #[test]
    fn commands_opens_the_commands_list_and_is_listed() {
        assert_eq!(parse("STLN COMMANDS"), Some(Ok(Command::Commands)));
        assert_eq!(parse("stln commands"), Some(Ok(Command::Commands)));
        assert!(matches!(parse("STLN COMMANDS x"), Some(Err(_))));
        assert!(listed("STLN COMMANDS"));
    }

    #[test]
    fn remove_removes_the_last_segment() {
        assert_eq!(parse("STLN REMOVE"), Some(Ok(Command::RemoveLast)));
        assert!(listed("STLN REMOVE"));
    }

    #[test]
    fn sheet_places_the_vehicle_stamp() {
        assert_eq!(parse("STLN SHEET"), Some(Ok(Command::Stamp)));
        assert!(matches!(parse("STLN SHEET x"), Some(Err(_))));
        assert!(listed("STLN SHEET"));
    }

    #[test]
    fn simulate_simulates_a_trajectory_and_is_listed() {
        assert_eq!(parse("STLN SIMULATE"), Some(Ok(Command::Simulate)));
        assert_eq!(parse("stln simulate"), Some(Ok(Command::Simulate)));
        // Con el id de la trayectoria elegida: lo envía el comando al elegirla.
        let line = "STLN SIMULATE TABC12345";
        assert_eq!(parse(line), Some(Ok(Command::Simulate)));
        assert_eq!(argument(line), Some("TABC12345"));
        assert!(matches!(
            parse("STLN SIMULATE TABC12345 TDEF"),
            Some(Err(_))
        ));
        assert!(listed("STLN SIMULATE"));
        // El nombre de antes de SIMULAR ya no existe.
        assert_ne!(parse("STLN REPRODUCIR"), Some(Ok(Command::Simulate)));
        assert!(help().iter().all(|(c, _)| !c.contains("REPRODUCIR")));
    }

    #[test]
    fn uncouple_uncouples_the_trailers_and_is_listed() {
        assert_eq!(parse("STLN UNCOUPLE"), Some(Ok(Command::Uncouple)));
        assert_eq!(parse("stln uncouple"), Some(Ok(Command::Uncouple)));
        assert!(matches!(parse("STLN UNCOUPLE x"), Some(Err(_))));
        assert!(listed("STLN UNCOUPLE"));
    }

    #[test]
    fn couple_couples_again_and_is_listed() {
        for line in ["STLN COUPLE", "stln couple", "STLN ENGANCHAR"] {
            assert_eq!(parse(line), Some(Ok(Command::Couple)), "{line}");
        }
        assert!(matches!(parse("STLN COUPLE x"), Some(Err(_))));
        assert!(listed("STLN COUPLE"));
    }

    #[test]
    fn profile_draws_a_speed_profile_and_is_listed() {
        assert_eq!(parse("STLN PROFILE"), Some(Ok(Command::Profile)));
        assert_eq!(parse("stln profile"), Some(Ok(Command::Profile)));
        assert!(matches!(parse("STLN PROFILE x"), Some(Err(_))));
        assert!(listed("STLN PROFILE"));
    }

    #[test]
    fn template_draws_a_standard_turn() {
        assert_eq!(parse("STLN TEMPLATE"), Some(Ok(Command::Template)));
        assert_eq!(parse("stln template"), Some(Ok(Command::Template)));
        assert!(matches!(parse("STLN TEMPLATE x"), Some(Err(_))));
        assert!(listed("STLN TEMPLATE"));
    }

    #[test]
    fn finish_carries_the_generation() {
        assert_eq!(parse(&finish_line(7)), Some(Ok(Command::Finish(Some(7)))));
        assert_eq!(parse("STLN FINISH 12"), Some(Ok(Command::Finish(Some(12)))));
        // A mano y sin un número válido: no termina nada (lo decide el buzón).
        assert_eq!(parse("STLN FINISH x"), Some(Ok(Command::Finish(None))));
    }

    #[test]
    fn change_vehicle_takes_an_optional_vehicle_id() {
        assert_eq!(
            parse("STLN VEHICLE yutong-e12"),
            Some(Ok(Command::ChangeVehicle))
        );
        assert_eq!(argument("STLN VEHICLE yutong-e12"), Some("yutong-e12"));
        assert_eq!(argument("STLN VEHICLE"), None);
        assert!(matches!(parse("STLN VEHICLE a b"), Some(Err(_))));
    }

    #[test]
    fn custom_vehicle_takes_an_optional_base_id() {
        assert_eq!(parse("STLN CUSTOM"), Some(Ok(Command::CustomVehicle)));
        assert_eq!(
            parse("STLN CUSTOM yutong-e9"),
            Some(Ok(Command::CustomVehicle))
        );
        assert_eq!(argument("STLN CUSTOM yutong-e9"), Some("yutong-e9"));
        assert_eq!(argument("STLN CUSTOM"), None);
        assert!(matches!(parse("STLN CUSTOM a b"), Some(Err(_))));
    }

    #[test]
    fn unknown_or_extra_words_are_reported() {
        assert_eq!(
            parse("stln volar"),
            Some(Err("Comando desconocido: STLN VOLAR.".to_string()))
        );
        assert!(matches!(parse("STLN DELETE todo"), Some(Err(_))));
        assert!(matches!(parse("STLN LIBRARY a b"), Some(Err(_))));
    }

    /// La ayuda (`AYUDA`) ya no es un comando: los comandos se listan en su
    /// propio cuadro (`STLN COMMANDS`). `STLN AYUDA` escrito es un comando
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
        assert_eq!(
            parse("STLN STRAIGHT"),
            Some(Ok(Command::Mode(Mode::Straight)))
        );
        assert_eq!(parse("stln arc"), Some(Ok(Command::Mode(Mode::Arc))));
        assert_eq!(parse("STLN FREE"), Some(Ok(Command::Mode(Mode::Free))));
        assert!(matches!(parse("STLN STRAIGHT ya"), Some(Err(_))));
    }

    #[test]
    fn steering_and_resume_parse_and_only_steering_is_listed() {
        assert_eq!(parse("STLN STEERING"), Some(Ok(Command::Steering)));
        assert_eq!(parse("stln resume"), Some(Ok(Command::Resume)));
        assert!(matches!(parse("STLN STEERING 5"), Some(Err(_))));
        assert!(listed("STLN STEERING"));
        assert!(help().iter().all(|(c, _)| !c.contains("RESUME")));
    }

    #[test]
    fn reverse_parses_and_is_listed() {
        assert_eq!(parse("STLN REVERSE"), Some(Ok(Command::Reverse)));
        assert_eq!(parse("stln reverse"), Some(Ok(Command::Reverse)));
        assert!(matches!(parse("STLN REVERSE ya"), Some(Err(_))));
        assert!(listed("STLN REVERSE"));
    }

    #[test]
    fn settings_opens_the_settings_and_is_listed() {
        assert_eq!(parse("STLN SETTINGS"), Some(Ok(Command::Settings)));
        assert_eq!(parse("stln settings"), Some(Ok(Command::Settings)));
        assert!(matches!(parse("STLN SETTINGS x"), Some(Err(_))));
        let help = help();
        let (_, text) = help
            .iter()
            .find(|(c, _)| *c == "STLN SETTINGS")
            .expect("SETTINGS en la lista");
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
        assert_eq!(argument("STLN LIBRARY yutong-e9"), Some("yutong-e9"));
        assert_eq!(argument("STLN LIBRARY"), None);
    }
}
