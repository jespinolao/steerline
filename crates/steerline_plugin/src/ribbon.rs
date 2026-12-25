//! Cinta de Steerline: pestaña «Steerline» con los comandos `STLN`.

use ocs_plugin_api::ribbon::{
    CadModule, IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef, FOLLOW_CHOSEN,
};
use std::sync::OnceLock;

// Íconos en el estilo de los de OCS: grilla de 32 px (botones grandes) o 16 px
// (pequeños), trazo de 1 px, geometría en blanco (#ffffff) y acento en azul
// (#4a9eff); OCS recolorea ambos según el tema.
macro_rules! icon {
    ($name:literal) => {
        IconKind::Svg(include_bytes!(concat!("../icons/", $name, ".svg")))
    };
}

/// El id del menú de Continuar (no es un comando).
const CONTINUE_MENU: &str = "STEERLINE-CONTINUAR-MENU";
/// El id del menú de Editar (no es un comando).
const EDIT_MENU: &str = "STEERLINE-EDITAR-MENU";

/// Un rótulo de la cinta en el idioma de Steerline. OCS los toma como
/// `&'static str`: la cinta se arma una sola vez y dura lo que el complemento.
fn text(label: String) -> &'static str {
    Box::leak(label.into_boxed_str())
}

fn tool(id: &'static str, label: String, icon: IconKind) -> ToolDef {
    ToolDef {
        id,
        label: text(label),
        icon,
        event: ModuleEvent::Command(id.into()),
    }
}

/// Un corte de columna entre botones pequeños. OCS los apila de a tres por
/// columna y cierra la columna en curso al llegar a un ítem grande
/// (ui/ribbon/mod.rs, `render_group`); la API 81 no tiene un corte propio.
/// Una grilla sin columnas cuenta como grande y OCS la dibuja como una fila
/// vacía, sin ancho (ui/ribbon/widgets.rs, `large_item`): sin botón, ícono,
/// contorno, ayuda emergente, tecla ni menú, y nada que pulsar. Solo suma el
/// espacio de 2 px que OCS deja entre dos ítems.
fn column_break() -> RibbonItem {
    RibbonItem::ToolGrid { columns: vec![] }
}

fn large(id: &'static str, label: String, icon: IconKind) -> RibbonItem {
    RibbonItem::LargeTool(tool(id, label, icon))
}

fn labeled(id: &'static str, label: String, icon: IconKind) -> RibbonItem {
    RibbonItem::LabeledTool(tool(id, label, icon))
}

/// Los grupos de la cinta, armados en el idioma de Steerline.
pub(crate) fn groups() -> Vec<RibbonGroup> {
    vec![
        RibbonGroup {
            title: text(tr!("ribbon", "vehicle")),
            tools: vec![
                large(
                    "STLN LIBRARY",
                    tr!("ribbon", "library"),
                    icon!("biblioteca"),
                ),
                large(
                    "STLN CUSTOM",
                    tr!("ribbon", "create-vehicle"),
                    icon!("propio"),
                ),
            ],
        },
        RibbonGroup {
            title: text(tr!("ribbon", "path")),
            tools: vec![
                large("STLN DRIVE", tr!("ribbon", "drive"), icon!("conducir")),
                large("STLN FOLLOW", tr!("ribbon", "follow"), icon!("seguir")),
                RibbonItem::LargeDropdown {
                    // Su propio id: la cinta guarda con él el ítem elegido, y no
                    // es un comando. La cara corre el último ítem elegido
                    // (widgets.rs, render_large_dropdown); con el rótulo vacío
                    // conserva el ícono de Continuar y el rótulo y la ayuda
                    // nombran el ítem elegido.
                    id: CONTINUE_MENU,
                    label: "",
                    icon: icon!("continuar"),
                    items: vec![
                        (
                            "STLN CONTINUE",
                            text(tr!("ribbon", "continue")),
                            icon!("continuar_menu"),
                        ),
                        (
                            "STLN BRANCH",
                            text(tr!("ribbon", "continue-as-new")),
                            icon!("continuar_nueva"),
                        ),
                        (
                            "STLN COPY",
                            text(tr!("ribbon", "copy-and-continue")),
                            icon!("copiar"),
                        ),
                    ],
                    default: "STLN CONTINUE",
                },
                large("STLN CORNER", tr!("ribbon", "corner"), icon!("esquina")),
                // Libre y Recto en una columna; Arco y Marcha atrás en la
                // siguiente, sin espacio libre bajo Marcha atrás sola.
                labeled("STLN FREE", tr!("ribbon", "free"), icon!("libre")),
                labeled("STLN STRAIGHT", tr!("ribbon", "straight"), icon!("recto")),
                column_break(),
                labeled("STLN ARC", tr!("ribbon", "arc"), icon!("arco")),
                labeled("STLN REVERSE", tr!("ribbon", "reverse"), icon!("atras")),
                RibbonItem::LargeDropdown {
                    // Como el de Continuar: su propio id, que no es un
                    // comando, y la cara corre el último ítem elegido; la
                    // cinta de OCS no tiene un menú sin ítem recordado ni una
                    // cara fija. Para no correr nunca otro comando sin
                    // decirlo (y menos Borrar), la cara muestra el ícono y el
                    // nombre del ítem que corre (widgets.rs,
                    // render_large_dropdown), a 32 px como en el menú.
                    id: EDIT_MENU,
                    label: FOLLOW_CHOSEN,
                    icon: icon!("editar"),
                    items: vec![
                        ("STLN EDIT", text(tr!("ribbon", "edit")), icon!("editar")),
                        (
                            "STLN REMOVE",
                            text(tr!("ribbon", "remove-segment")),
                            icon!("quitar"),
                        ),
                        (
                            "STLN UNCOUPLE",
                            text(tr!("ribbon", "uncouple")),
                            icon!("desenganchar"),
                        ),
                        (
                            "STLN COUPLE",
                            text(tr!("ribbon", "couple")),
                            icon!("enganchar"),
                        ),
                        // El que destruye, al final. borrar.svg deriva del ícono
                        // de borrar de Open CAD Studio (GPL-3.0), modificado en
                        // 2026.
                        (
                            "STLN DELETE",
                            text(tr!("ribbon", "delete")),
                            icon!("borrar"),
                        ),
                    ],
                    default: "STLN EDIT",
                },
                large(
                    "STLN VEHICLE",
                    tr!("ribbon", "change-vehicle"),
                    icon!("cambiar"),
                ),
                large("STLN SHEET", tr!("ribbon", "sheet"), icon!("ficha")),
                large("STLN SIMULATE", tr!("ribbon", "simulate"), icon!("simular")),
                large("STLN PROFILE", tr!("ribbon", "profile"), icon!("perfil")),
                large(
                    "STLN CLEARANCE",
                    tr!("ribbon", "clearance"),
                    icon!("holgura"),
                ),
                large("STLN 3D", tr!("ribbon", "view-3d"), icon!("modelo-3d")),
            ],
        },
        // Al final de la cinta, dos botones grandes como los de Vehículo: la
        // tuerca (las unidades, la norma y el estilo) y, a su lado, la lista
        // de los comandos.
        RibbonGroup {
            title: text(tr!("ribbon", "settings")),
            tools: vec![
                large(
                    "STLN SETTINGS",
                    tr!("ribbon", "settings"),
                    icon!("configuracion"),
                ),
                large(
                    "STLN COMMANDS",
                    tr!("ribbon", "commands"),
                    icon!("comandos"),
                ),
            ],
        },
    ]
}

pub struct SteerlineRibbon;

impl CadModule for SteerlineRibbon {
    fn id(&self) -> &'static str {
        "cl.steerline"
    }
    fn title(&self) -> &'static str {
        "Steerline"
    }
    fn ribbon_groups(&self) -> &[RibbonGroup] {
        static GROUPS: OnceLock<Vec<RibbonGroup>> = OnceLock::new();
        GROUPS.get_or_init(groups)
    }
}

/// Comandos que lanza la cinta (las pruebas comprueban que todos se reconocen).
#[cfg(test)]
pub fn command_ids() -> Vec<&'static str> {
    let mut ids = vec![];
    for group in SteerlineRibbon.ribbon_groups() {
        for item in &group.tools {
            match item {
                RibbonItem::LargeTool(t) | RibbonItem::LabeledTool(t) => ids.push(t.id),
                RibbonItem::LargeDropdown { items, .. } => {
                    ids.extend(items.iter().map(|(id, _, _)| *id))
                }
                _ => {}
            }
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada ícono de la cinta con el tamaño en que lo dibuja OCS: 32 px los
    /// botones grandes, 16 px los pequeños con rótulo.
    fn icons() -> Vec<(&'static [u8], u32)> {
        let mut out = vec![];
        let mut push = |icon: &IconKind, size: u32| match icon {
            IconKind::Svg(bytes) => out.push((*bytes, size)),
            IconKind::Glyph(glyph) => panic!("Glifo de texto en vez de ícono: {glyph}"),
        };
        for group in SteerlineRibbon.ribbon_groups() {
            for item in &group.tools {
                match item {
                    RibbonItem::LargeTool(t) => push(&t.icon, 32),
                    RibbonItem::LabeledTool(t) => push(&t.icon, 16),
                    // Con el rótulo vacío, la cara del botón con su ícono y
                    // cada ítem del menú a 16 px. Con un rótulo, la cara
                    // muestra el ícono del ítem elegido, a 32 px, como el
                    // menú.
                    RibbonItem::LargeDropdown {
                        label, icon, items, ..
                    } => {
                        push(icon, 32);
                        let item = if label.is_empty() { 16 } else { 32 };
                        for (_, _, icon) in items {
                            push(icon, item);
                        }
                    }
                    // El corte de columna no tiene ícono.
                    RibbonItem::ToolGrid { columns } if columns.is_empty() => {}
                    _ => panic!("Ítem inesperado en la cinta"),
                }
            }
        }
        out
    }

    /// Lo que impide que OCS adapte el ícono al tema, o `None`. OCS cambia
    /// cada `#` seguido de dígitos hexadecimales si es un color que conoce;
    /// aquí se exigen exactamente blanco y azul de acento (y el fondo), y
    /// blanco y negro cortos solo dentro de una máscara, donde dan forma y
    /// no color. Todo `fill=` o `stroke=` es uno de esos, `none` o la máscara.
    fn colour_problem(svg: &str) -> Option<String> {
        let themed = ["#ffffff", "#4a9eff", "#1a1a1a"];
        let masks: Vec<(usize, usize)> = svg
            .match_indices("<mask")
            .map(|(start, _)| (start, start + svg[start..].find("</mask>").unwrap_or(0)))
            .collect();
        for (i, _) in svg.match_indices('#') {
            let hex: String = svg[i + 1..]
                .chars()
                .take_while(char::is_ascii_hexdigit)
                .collect();
            if hex.is_empty() {
                if !svg[i..].starts_with("#m1)") {
                    return Some(format!("referencia desconocida en {i}"));
                }
                continue;
            }
            let token = format!("#{hex}");
            let in_mask = masks.iter().any(|&(a, b)| a < i && i < b);
            let ok = themed.contains(&token.as_str())
                || (in_mask && (token == "#fff" || token == "#000"));
            if !ok {
                return Some(token);
            }
        }
        for attr in ["fill=\"", "stroke=\""] {
            for (i, _) in svg.match_indices(attr) {
                let value = &svg[i + attr.len()..];
                let value = &value[..value.find('"').unwrap_or(0)];
                if !(value.starts_with('#') || value == "none" || value == "url(#m1)") {
                    return Some(format!("{attr}{value}"));
                }
            }
        }
        None
    }

    #[test]
    fn the_colour_check_catches_what_the_host_would_not_retint() {
        let ok = "<svg><defs><mask id=\"m1\"><path fill=\"#fff\"/><path fill=\"#000\"/>\
                  </mask></defs><g mask=\"url(#m1)\"><path stroke=\"#ffffff\"/></g>\
                  <path fill=\"#4a9eff\"/><path fill=\"none\"/></svg>";
        assert_eq!(colour_problem(ok), None);
        for bad in [
            "<path stroke=\"#ffffff80\"/>",
            "<path fill=\"#4a9eff00\"/>",
            "<path fill=\"#fff\"/>",
            "<path stroke=\"black\"/>",
            "<path fill=\"currentColor\"/>",
            "<path fill=\"#e05050\"/>",
        ] {
            assert!(colour_problem(bad).is_some(), "{bad}");
        }
    }

    /// Los íconos siguen el estilo de los de OCS: grilla de 16 o 32 px,
    /// trazo de 1 px sin redondear y solo colores que OCS adapta al tema.
    #[test]
    fn icons_follow_the_host_icon_style() {
        for (bytes, size) in icons() {
            let text = std::str::from_utf8(bytes).unwrap();
            let header = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{size}\" height=\"{size}\" \
                 viewBox=\"0 0 {size} {size}\" stroke-width=\"1\" stroke-linecap=\"butt\" \
                 stroke-linejoin=\"miter\">"
            );
            assert!(text.starts_with(&header), "{text}");
            assert!(text.trim_end().ends_with("</svg>") && bytes.len() < 8 * 1024);
            for word in [
                "<text",
                "<image",
                "<script",
                "href=\"http",
                "style=",
                "round",
            ] {
                assert!(!text.contains(word), "{word}: {text}");
            }
            assert_eq!(colour_problem(text), None, "{text}");
            // El ajustador de OCS a la grilla rechaza todo elemento que no
            // conozca, un comentario incluido, y dibuja el ícono escalado.
            for tag in text.split('<').skip(1) {
                let name = tag
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
                    .next()
                    .unwrap_or_default();
                assert!(
                    ["svg", "path", "g", "defs", "mask", "clipPath"].contains(&name),
                    "{name}: {text}"
                );
            }
        }
    }

    /// Cada botón y cada ítem de menú corre un comando `STLN …` completo,
    /// sin pregunta: Conducir corre `STLN DRIVE`, no `STLN` solo.
    #[test]
    fn every_ribbon_command_is_an_stln_command() {
        for id in command_ids() {
            assert!(id.starts_with("STLN "), "{id}");
        }
    }

    /// Cada id de la cinta es `STLN` y su acción en inglés, la que lista el
    /// cuadro «Comandos».
    #[test]
    fn every_ribbon_id_is_stln_and_its_english_action() {
        for id in command_ids() {
            let word = id.strip_prefix("STLN ").expect(id);
            assert_eq!(crate::commands::listed_action(word), Some(word), "{id}");
        }
        assert!(command_ids().contains(&"STLN DRIVE"));
    }

    #[test]
    fn the_ribbon_has_no_frames_dropdown_nor_volante_nor_plantilla() {
        let ids = command_ids();
        for id in ["STLN STEERING", "STLN TEMPLATE"] {
            assert!(!ids.contains(&id), "{id}: {ids:?}");
        }
        assert!(ids.iter().all(|id| !id.contains("CUADROS")), "{ids:?}");
        // Los menús de la cinta son el de Continuar y el de Editar.
        let menus: Vec<&str> = SteerlineRibbon
            .ribbon_groups()
            .iter()
            .flat_map(|g| &g.tools)
            .filter_map(|item| match item {
                RibbonItem::LargeDropdown { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(menus, [CONTINUE_MENU, EDIT_MENU]);
    }

    /// El menú `menu` de la cinta: su rótulo, sus ítems y el ítem por defecto.
    fn menu(
        menu: &str,
    ) -> (
        &'static str,
        Vec<(&'static str, &'static str, IconKind)>,
        &'static str,
    ) {
        SteerlineRibbon
            .ribbon_groups()
            .iter()
            .flat_map(|g| &g.tools)
            .find_map(|item| match item {
                RibbonItem::LargeDropdown {
                    id,
                    label,
                    items,
                    default,
                    ..
                } if *id == menu => Some((*label, items.clone(), *default)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no está el menú {menu}"))
    }

    #[test]
    fn continuar_has_a_menu_with_the_new_and_copy_variants() {
        let (label, items, default) = menu(CONTINUE_MENU);
        let id = CONTINUE_MENU;
        // El id del menú no es un comando (con él la cinta guarda el ítem
        // elegido), y el rótulo vacío deja la cara con el ícono de Continuar
        // y el rótulo del ítem elegido (widgets.rs, render_large_dropdown).
        assert_eq!((id, label), (CONTINUE_MENU, ""));
        assert!(matches!(crate::commands::parse(id), Some(Err(_)) | None));
        // Hasta que se elija otro ítem, la cara corre Continuar; después,
        // el último elegido.
        assert_eq!(default, "STLN CONTINUE");
        assert_eq!(items[0].0, default);
        let commands: Vec<_> = items.iter().map(|(c, _, _)| *c).collect();
        assert_eq!(commands, ["STLN CONTINUE", "STLN BRANCH", "STLN COPY"]);
        // Cada ítem es un comando que Steerline reconoce.
        for command in commands {
            assert!(
                matches!(crate::commands::parse(command), Some(Ok(_))),
                "{command}"
            );
        }
    }

    /// Editar, Quitar tramo, Desenganchar, Enganchar y Borrar van en un solo
    /// menú, como Continuar: su id no es un comando y la cara corre el último
    /// ítem elegido (al empezar, Editar). Borrar, el que destruye, va al final.
    #[test]
    fn editar_has_a_menu_with_remove_uncouple_couple_and_delete() {
        use crate::i18n::{speaking, Language};
        let (label, items, default) = menu(EDIT_MENU);
        assert_eq!(label, FOLLOW_CHOSEN);
        assert!(matches!(
            crate::commands::parse(EDIT_MENU),
            Some(Err(_)) | None
        ));
        assert_eq!(default, "STLN EDIT");
        let listed: Vec<_> = items.iter().map(|(c, l, _)| (*c, *l)).collect();
        assert_eq!(
            listed,
            [
                ("STLN EDIT", "Editar"),
                ("STLN REMOVE", "Quitar tramo"),
                ("STLN UNCOUPLE", "Desenganchar"),
                ("STLN COUPLE", "Enganchar"),
                ("STLN DELETE", "Borrar"),
            ]
        );
        // Con el ícono de su botón de antes.
        let icons: Vec<&[u8]> = items
            .iter()
            .map(|(_, _, icon)| match icon {
                IconKind::Svg(bytes) => *bytes,
                IconKind::Glyph(glyph) => panic!("Glifo de texto en vez de ícono: {glyph}"),
            })
            .collect();
        let want: [&[u8]; 5] = [
            include_bytes!("../icons/editar.svg"),
            include_bytes!("../icons/quitar.svg"),
            include_bytes!("../icons/desenganchar.svg"),
            include_bytes!("../icons/enganchar.svg"),
            include_bytes!("../icons/borrar.svg"),
        ];
        assert_eq!(icons, want);
        for (command, _) in &listed {
            assert!(
                matches!(crate::commands::parse(command), Some(Ok(_))),
                "{command}"
            );
        }
        // Ninguno queda además como botón suelto.
        for group in SteerlineRibbon.ribbon_groups() {
            for item in &group.tools {
                if let RibbonItem::LargeTool(t) | RibbonItem::LabeledTool(t) = item {
                    assert!(!listed.iter().any(|(c, _)| *c == t.id), "{}", t.id);
                }
            }
        }
        // En inglés.
        let english = speaking(Language::English, groups);
        let (label, items) = english
            .iter()
            .flat_map(|g| &g.tools)
            .find_map(|item| match item {
                RibbonItem::LargeDropdown {
                    id, label, items, ..
                } if *id == EDIT_MENU => Some((*label, items.clone())),
                _ => None,
            })
            .unwrap();
        assert_eq!(label, FOLLOW_CHOSEN);
        let labels: Vec<_> = items.iter().map(|(_, l, _)| *l).collect();
        assert_eq!(
            labels,
            ["Edit", "Remove segment", "Uncouple", "Couple", "Delete"]
        );
    }

    /// La cara del menú Editar corre el último ítem elegido, y la API de la
    /// cinta de OCS no tiene un menú sin ítem recordado ni una cara fija: la
    /// cara muestra el ícono y el nombre de ese ítem (`FOLLOW_CHOSEN`), así
    /// que nunca corre otro comando, ni Borrar, sin decirlo. Cada ítem tiene
    /// su propio nombre y su propio ícono.
    #[test]
    fn the_edit_menu_face_names_the_item_it_runs() {
        let (label, items, _) = menu(EDIT_MENU);
        assert_eq!(label, FOLLOW_CHOSEN, "la cara dice lo que corre");
        for (i, (command, name, icon)) in items.iter().enumerate() {
            for (other, other_name, other_icon) in &items[i + 1..] {
                assert_ne!(name, other_name, "{command} / {other}");
                let svg = |icon: &IconKind| match icon {
                    IconKind::Svg(bytes) => *bytes,
                    IconKind::Glyph(glyph) => panic!("Glifo de texto en vez de ícono: {glyph}"),
                };
                assert_ne!(svg(icon), svg(other_icon), "{command} / {other}");
            }
        }
    }

    #[test]
    fn the_drive_group_has_the_mode_buttons() {
        let ids = command_ids();
        for id in ["STLN FREE", "STLN STRAIGHT", "STLN ARC"] {
            assert!(ids.contains(&id), "{id}: {ids:?}");
        }
    }

    /// La marcha atrás, un botón pequeño con rótulo tras Arco: «Marcha
    /// atrás», que no se confunde con deshacer; en inglés, «Reverse».
    #[test]
    fn the_drive_group_has_the_reverse_gear_button_after_the_modes() {
        use crate::i18n::{speaking, Language};
        let ids = command_ids();
        let at = |id| ids.iter().position(|&i| i == id).unwrap();
        assert_eq!(at("STLN REVERSE"), at("STLN ARC") + 1, "{ids:?}");
        let reverse = |groups: &[RibbonGroup]| {
            groups[1].tools.iter().find_map(|item| match item {
                RibbonItem::LabeledTool(t) if t.id == "STLN REVERSE" => Some(t.label),
                _ => None,
            })
        };
        assert_eq!(
            reverse(SteerlineRibbon.ribbon_groups()),
            Some("Marcha atrás")
        );
        assert_eq!(
            reverse(&speaking(Language::English, groups)),
            Some("Reverse")
        );
    }

    #[test]
    fn the_trajectory_group_can_simulate_a_trajectory() {
        let trajectory = &SteerlineRibbon.ribbon_groups()[1];
        assert!(trajectory.tools.iter().any(|item| matches!(
            item,
            RibbonItem::LargeTool(t) if t.id == "STLN SIMULATE" && t.label == "Simular"
        )));
    }

    #[test]
    fn the_trajectory_group_can_uncouple_the_trailers() {
        let (_, items, _) = menu(EDIT_MENU);
        assert!(items
            .iter()
            .any(|(id, label, _)| *id == "STLN UNCOUPLE" && *label == "Desenganchar"));
    }

    /// El estilo se elige en el cuadro de la tuerca: la cinta no tiene un
    /// botón «Estilo», y `STLN STYLE` escrito sigue valiendo.
    #[test]
    fn the_style_is_set_from_the_gear_and_has_no_button() {
        let ids = command_ids();
        assert!(!ids.contains(&"STLN STYLE"), "{ids:?}");
        assert!(matches!(
            crate::commands::parse("STLN STYLE"),
            Some(Ok(crate::commands::Command::Style))
        ));
    }

    /// «Vista 3D» pone o quita los modelos 3D de una trayectoria.
    #[test]
    fn the_trajectory_group_has_the_3d_view() {
        let trajectory = &SteerlineRibbon.ribbon_groups()[1];
        assert!(trajectory.tools.iter().any(|item| matches!(
            item,
            RibbonItem::LargeTool(t) if t.id == "STLN 3D" && t.label == "Vista 3D"
        )));
    }

    #[test]
    fn the_trajectory_group_can_draw_a_speed_profile() {
        let trajectory = &SteerlineRibbon.ribbon_groups()[1];
        assert!(trajectory.tools.iter().any(|item| matches!(
            item,
            RibbonItem::LargeTool(t) if t.id == "STLN PROFILE" && t.label == "Perfil"
        )));
    }

    /// «Choques», entre «Perfil» y «Vista 3D».
    #[test]
    fn the_trajectory_group_can_check_the_clearance() {
        let trajectory = &SteerlineRibbon.ribbon_groups()[1];
        let buttons = trajectory.tools.iter().filter_map(|item| match item {
            RibbonItem::LargeTool(t) => Some((t.id, t.label)),
            _ => None,
        });
        let buttons: Vec<_> = buttons.collect();
        assert_eq!(
            buttons[buttons.len() - 3..],
            [
                ("STLN PROFILE", "Perfil"),
                ("STLN CLEARANCE", "Choques"),
                ("STLN 3D", "Vista 3D"),
            ]
        );
    }

    #[test]
    fn the_trajectory_group_has_the_corner_button() {
        let trajectory = &SteerlineRibbon.ribbon_groups()[1];
        assert!(trajectory.tools.iter().any(|item| matches!(
            item,
            RibbonItem::LargeTool(t) if t.id == "STLN CORNER" && t.label == "Esquina"
        )));
        assert!(matches!(
            crate::commands::parse("STLN CORNER"),
            Some(Ok(crate::commands::Command::Corner))
        ));
        assert!(crate::commands::help()
            .iter()
            .any(|(command, _)| *command == "STLN CORNER"));
    }

    #[test]
    fn the_trajectory_group_can_remove_the_last_segment() {
        assert!(command_ids().contains(&"STLN REMOVE"));
    }

    /// Cada botón y cada ítem de menú: comando, rótulo e ícono.
    fn tools(groups: &[RibbonGroup]) -> Vec<(&'static str, &'static str, &'static [u8])> {
        let svg = |icon: &IconKind| match icon {
            IconKind::Svg(bytes) => *bytes,
            IconKind::Glyph(glyph) => panic!("Glifo de texto en vez de ícono: {glyph}"),
        };
        let mut out = vec![];
        for group in groups {
            for item in &group.tools {
                match item {
                    RibbonItem::LargeTool(t) | RibbonItem::LabeledTool(t) => {
                        out.push((t.id, t.label, svg(&t.icon)))
                    }
                    RibbonItem::LargeDropdown { items, .. } => out.extend(
                        items
                            .iter()
                            .map(|(id, label, icon)| (*id, *label, svg(icon))),
                    ),
                    // El corte de columna no es un botón.
                    RibbonItem::ToolGrid { columns } if columns.is_empty() => {}
                    _ => panic!("Ítem inesperado en la cinta"),
                }
            }
        }
        out
    }

    /// La cinta se arma en cada idioma con los mismos comandos e íconos;
    /// cambian los rótulos, que conservan su salto de línea.
    #[test]
    fn the_ribbon_builds_in_every_language() {
        use crate::i18n::{speaking, Language};
        let titles = |groups: &[RibbonGroup]| groups.iter().map(|g| g.title).collect::<Vec<_>>();
        assert_eq!(
            titles(&groups()),
            ["Vehículo", "Trayectoria", "Configuración"]
        );
        let english = speaking(Language::English, groups);
        assert_eq!(titles(&english), ["Vehicle", "Path", "Settings"]);
        let spanish = tools(&groups());
        let label = |tools: &[(&str, &'static str, &[u8])], id: &str| {
            tools.iter().find(|t| t.0 == id).unwrap().1
        };
        // Los rótulos de algunos botones, en el orden de `Language::ALL`.
        let expected = [
            (
                "STLN CUSTOM",
                [
                    "Crear\nvehículo",
                    "Create\nvehicle",
                    "Créer un\nvéhicule",
                    "Fahrzeug\nerstellen",
                    "Crea\nveicolo",
                    "创建\n车辆",
                    "車両を\n作成",
                    "차량\n만들기",
                    "Criar\nveículo",
                    "Utwórz\npojazd",
                    "Luo\najoneuvo",
                ],
            ),
            // Un ítem de menú, en una sola línea.
            (
                "STLN REMOVE",
                [
                    "Quitar tramo",
                    "Remove segment",
                    "Retirer un tronçon",
                    "Abschnitt entfernen",
                    "Rimuovi tratto",
                    "删除轨迹段",
                    "区間を削除",
                    "구간 삭제",
                    "Remover trecho",
                    "Usuń odcinek",
                    "Poista osuus",
                ],
            ),
            (
                "STLN VEHICLE",
                [
                    "Cambiar\nvehículo",
                    "Change\nvehicle",
                    "Changer de\nvéhicule",
                    "Fahrzeug\nwechseln",
                    "Cambia\nveicolo",
                    "更换\n车辆",
                    "車両を\n変更",
                    "차량\n변경",
                    "Trocar\nveículo",
                    "Zmień\npojazd",
                    "Vaihda\najoneuvo",
                ],
            ),
            (
                "STLN DRIVE",
                [
                    "Conducir", "Drive", "Conduire", "Fahren", "Conduci", "驾驶", "走行", "주행",
                    "Conduzir", "Jedź", "Aja",
                ],
            ),
            (
                "STLN CLEARANCE",
                [
                    "Choques",
                    "Clearance",
                    "Collisions",
                    "Kollisionen",
                    "Collisioni",
                    "碰撞检查",
                    "接触チェック",
                    "충돌 검사",
                    "Colisões",
                    "Przejezdność",
                    "Liikkumisvara",
                ],
            ),
            (
                "STLN 3D",
                [
                    "Vista 3D",
                    "3D view",
                    "Vue 3D",
                    "3D-Ansicht",
                    "Vista 3D",
                    "三维视图",
                    "3D ビュー",
                    "3D 보기",
                    "Vista 3D",
                    "Widok 3D",
                    "3D-näkymä",
                ],
            ),
            (
                "STLN SETTINGS",
                [
                    "Configuración",
                    "Settings",
                    "Paramètres",
                    "Einstellungen",
                    "Impostazioni",
                    "设置",
                    "設定",
                    "설정",
                    "Configurações",
                    "Ustawienia",
                    "Asetukset",
                ],
            ),
            (
                "STLN COMMANDS",
                [
                    "Comandos",
                    "Commands",
                    "Commandes",
                    "Befehle",
                    "Comandi",
                    "命令",
                    "コマンド",
                    "명령",
                    "Comandos",
                    "Polecenia",
                    "Komennot",
                ],
            ),
        ];
        for (i, language) in Language::ALL.into_iter().enumerate() {
            let tag = language.tag();
            let built = tools(&speaking(language, groups));
            assert_eq!(spanish.len(), built.len(), "{tag}");
            for ((id, es, icon), (built_id, text, built_icon)) in spanish.iter().zip(&built) {
                assert_eq!((id, icon), (built_id, built_icon), "{tag}");
                assert!(!text.trim().is_empty(), "{tag} {id}");
                assert_eq!(
                    es.lines().count(),
                    text.lines().count(),
                    "{tag} {id}: {es:?} / {text:?}"
                );
            }
            for (id, labels) in &expected {
                assert_eq!(label(&built, id), labels[i], "{tag} {id}");
            }
        }
        // «Libre» y «3D» son las únicas que podrían coincidir entre el
        // castellano y el inglés: no lo hacen.
        for ((id, es, _), (_, en, _)) in spanish.iter().zip(&tools(&english)) {
            assert_ne!(es, en, "{id}");
        }
    }

    /// Sin el grupo «Ayuda»: los comandos se listan en el cuadro de la tuerca.
    #[test]
    fn the_groups_match_the_design() {
        let titles: Vec<_> = SteerlineRibbon
            .ribbon_groups()
            .iter()
            .map(|g| g.title)
            .collect();
        assert_eq!(titles, ["Vehículo", "Trayectoria", "Configuración"]);
    }

    /// Las columnas de botones pequeños de `group` como las arma OCS en un
    /// panel a lo ancho (ui/ribbon/mod.rs, `render_group`): de a tres por
    /// columna, y un ítem grande (un botón o un menú grande, una grilla)
    /// cierra la columna en curso. Cada columna, con los comandos de sus
    /// botones.
    fn small_columns(group: &RibbonGroup) -> Vec<Vec<&'static str>> {
        let mut columns = vec![];
        let mut column = vec![];
        for item in &group.tools {
            let small = match item {
                RibbonItem::Tool(t) | RibbonItem::LabeledTool(t) => Some(t.id),
                RibbonItem::Dropdown { id, .. } | RibbonItem::LabeledDropdown { id, .. } => {
                    Some(*id)
                }
                _ => None,
            };
            match small {
                Some(id) => column.push(id),
                None if !column.is_empty() => columns.push(std::mem::take(&mut column)),
                None => {}
            }
            if column.len() == 3 {
                columns.push(std::mem::take(&mut column));
            }
        }
        if !column.is_empty() {
            columns.push(column);
        }
        columns
    }

    /// Libre y Recto van en una columna, y Arco y Marcha atrás en la
    /// siguiente: entre Recto y Arco, un corte de columna (una grilla sin
    /// columnas, que OCS toma por un ítem grande y no dibuja), sin espacio
    /// libre bajo Marcha atrás sola. En cada idioma.
    #[test]
    fn the_mode_buttons_go_in_two_columns_of_two() {
        use crate::i18n::{speaking, Language};
        let translated: Vec<_> = Language::ALL
            .into_iter()
            .map(|language| speaking(language, groups))
            .collect();
        let built = std::iter::once(SteerlineRibbon.ribbon_groups())
            .chain(translated.iter().map(Vec::as_slice));
        for groups in built {
            let trajectory = &groups[1];
            let free = trajectory
                .tools
                .iter()
                .position(|item| matches!(item, RibbonItem::LabeledTool(t) if t.id == "STLN FREE"))
                .expect("el botón Libre");
            let shape: Vec<&str> = trajectory.tools[free..free + 5]
                .iter()
                .map(|item| match item {
                    RibbonItem::LabeledTool(t) => t.id,
                    RibbonItem::ToolGrid { columns } if columns.is_empty() => "|",
                    _ => "?",
                })
                .collect();
            assert_eq!(
                shape,
                [
                    "STLN FREE",
                    "STLN STRAIGHT",
                    "|",
                    "STLN ARC",
                    "STLN REVERSE"
                ]
            );
            assert_eq!(
                small_columns(trajectory),
                [["STLN FREE", "STLN STRAIGHT"], ["STLN ARC", "STLN REVERSE"]]
            );
        }
    }

    /// El grupo del final de la cinta tiene dos botones grandes, como el de
    /// Vehículo: la tuerca, que abre la configuración (las unidades, la norma
    /// y el estilo de las trayectorias), y a su lado «Comandos», que abre la
    /// lista de los comandos.
    #[test]
    fn the_settings_group_has_the_gear_and_the_commands_button() {
        let groups = SteerlineRibbon.ribbon_groups();
        let last = groups.last().unwrap();
        assert_eq!(last.title, "Configuración");
        let [RibbonItem::LargeTool(gear), RibbonItem::LargeTool(list)] = last.tools.as_slice()
        else {
            panic!("el grupo Configuración tiene dos botones grandes");
        };
        assert_eq!((gear.id, gear.label), ("STLN SETTINGS", "Configuración"));
        let gear_icon = &include_bytes!("../icons/configuracion.svg")[..];
        assert!(matches!(&gear.icon, IconKind::Svg(bytes) if *bytes == gear_icon));
        assert!(matches!(
            crate::commands::parse(gear.id),
            Some(Ok(crate::commands::Command::Settings))
        ));
        assert_eq!((list.id, list.label), ("STLN COMMANDS", "Comandos"));
        let list_icon = &include_bytes!("../icons/comandos.svg")[..];
        assert!(matches!(&list.icon, IconKind::Svg(bytes) if *bytes == list_icon));
        assert!(matches!(crate::commands::parse(list.id), Some(Ok(_))));
        let listed = |id: &str| crate::commands::help().iter().any(|(c, _)| *c == id);
        assert!(listed("STLN SETTINGS") && listed("STLN COMMANDS"));
    }
}
