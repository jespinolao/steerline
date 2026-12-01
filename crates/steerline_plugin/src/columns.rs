//! Columnas de la lista de vehículos de la biblioteca: cuáles se muestran, en
//! qué orden, y el archivo del usuario donde se recuerda la elección.
//!
//! El cuadro del host no tiene una lista de solo lectura con columnas (su
//! `Table` es editable), así que cada opción del selector «Vehículo» se arma
//! con los valores de las columnas elegidas, separados por « · ».

use std::fs;
use std::path::{Path, PathBuf};

use steerline_engine::{side_view::straight_length, Vehicle};

use crate::{select_dialog::vehicle_category, units::decimal};

/// Una columna que la lista puede mostrar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Name,
    Source,
    Category,
    Length,
    Width,
    Wheelbase,
    TurningRadius,
    Steer,
    Units,
}

/// Todas las columnas, en el orden en que el cuadro «Columnas» las ofrece.
pub const ALL: [Column; 9] = [
    Column::Name,
    Column::Source,
    Column::Category,
    Column::Length,
    Column::Width,
    Column::Wheelbase,
    Column::TurningRadius,
    Column::Steer,
    Column::Units,
];

/// Las columnas de fábrica: solo el nombre, como era la lista antes.
pub fn defaults() -> Vec<Column> {
    vec![Column::Name]
}

impl Column {
    /// Clave estable con la que se guarda en el archivo.
    pub fn key(self) -> &'static str {
        match self {
            Column::Name => "nombre",
            Column::Source => "fuente",
            Column::Category => "categoria",
            Column::Length => "largo",
            Column::Width => "ancho",
            Column::Wheelbase => "entre-ejes",
            Column::TurningRadius => "radio-giro",
            Column::Steer => "direccion",
            Column::Units => "unidades",
        }
    }

    pub fn label(self) -> String {
        match self {
            Column::Name => tr!("columns", "name"),
            Column::Source => tr!("columns", "source"),
            Column::Category => tr!("columns", "category"),
            Column::Length => tr!("columns", "length"),
            Column::Width => tr!("columns", "width"),
            Column::Wheelbase => tr!("columns", "wheelbase"),
            Column::TurningRadius => tr!("columns", "turning-radius"),
            Column::Steer => tr!("columns", "steer"),
            Column::Units => tr!("columns", "units"),
        }
    }

    fn from_key(key: &str) -> Option<Column> {
        // «radio-exterior» es la clave que tuvo esta columna antes.
        let key = if key == "radio-exterior" {
            "radio-giro"
        } else {
            key
        };
        ALL.into_iter().find(|c| c.key() == key)
    }

    /// El valor de esta columna para `vehicle`. `name` es el nombre ya
    /// desambiguado que muestra la lista.
    pub fn value(self, vehicle: &Vehicle, name: &str) -> String {
        match self {
            Column::Name => name.into(),
            Column::Source => vehicle
                .sources
                .first()
                .map_or_else(|| "—".into(), |s| s.document.clone()),
            Column::Category => vehicle_category(vehicle).label(),
            Column::Length => format!("{} m", decimal(straight_length(vehicle))),
            Column::Width => {
                let width = vehicle.units.iter().map(|u| u.width).fold(0.0, f64::max);
                format!("{} m", decimal(width))
            }
            Column::Wheelbase => format!("{} m", decimal(vehicle.wheelbase())),
            Column::TurningRadius => format!("{} m", decimal(turning_radius(vehicle))),
            Column::Steer => {
                format!(
                    "{}°",
                    crate::i18n::fixed(vehicle.wheel_steer_limit().to_degrees(), 1)
                )
            }
            Column::Units => vehicle.units.len().to_string(),
        }
    }
}

/// Radio al borde del neumático delantero exterior en el modo seleccionado.
/// El centro instantáneo cae sobre la perpendicular al eje virtual sin deriva.
pub fn turning_radius(vehicle: &Vehicle) -> f64 {
    let u = &vehicle.units[0];
    let front = u.steer_axle.as_ref().unwrap_or(&u.rear_axle);
    // Con dirección delantera y articulación, el flanco sobre la recta del eje
    // del bastidor delantero, a tope las ruedas y la articulación.
    if let Some(frame) = vehicle.frame_steer() {
        return frame.full_lock_radius(0.0, -(front.track + front.tyre_width) / 2.0);
    }
    // Sin dirección delantera (solo trasera) o con el eje delantero fijo en su
    // bastidor (articulación central con la unión declarada), la recta del
    // eje pasa por el centro de giro.
    if vehicle.is_rear_only() || vehicle.declared_joint().is_some() {
        return vehicle.min_front_axle_radius() + (front.track + front.tyre_width) / 2.0;
    }
    let wheelbase = vehicle.steering_wheelbase();
    let lock = vehicle.front_steer_limit();
    let rear_radius = wheelbase / lock.tan();
    if vehicle.rear_steer_ratio() == 0.0 || vehicle.is_skid_steer() {
        return (rear_radius + (front.track + front.tyre_width) / 2.0).hypot(wheelbase);
    }
    // En contrafase la traza desplaza el flanco en la normal de la rueda girada.
    let (sin, cos) = lock.sin_cos();
    let half_tyre = front.tyre_width / 2.0;
    (rear_radius + front.track / 2.0 + half_tyre * cos).hypot(wheelbase + half_tyre * sin)
}

/// El texto de una opción de la lista: los valores de `columns` separados por
/// « · ». Sin columnas, solo el nombre.
pub fn row_text(columns: &[Column], vehicle: &Vehicle, name: &str) -> String {
    if columns.is_empty() {
        return name.into();
    }
    columns
        .iter()
        .map(|c| c.value(vehicle, name))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Columnas a partir del texto guardado: una clave por línea, en orden. Las
/// claves desconocidas y las repetidas se ignoran; sin ninguna válida, las de
/// fábrica.
pub fn parse(text: &str) -> Vec<Column> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out: Vec<Column> = Vec::new();
    for column in text.lines().filter_map(|l| Column::from_key(l.trim())) {
        if !out.contains(&column) {
            out.push(column);
        }
    }
    if out.is_empty() {
        defaults()
    } else {
        out
    }
}

pub fn render(columns: &[Column]) -> String {
    columns.iter().map(|c| format!("{}\n", c.key())).collect()
}

/// `…/steerline-ocs/columnas-biblioteca.txt`, junto a `vehiculo-actual.txt`.
pub fn path() -> Option<PathBuf> {
    let vehicles = steerline_engine::library::user_dir()?;
    Some(vehicles.parent()?.join("columnas-biblioteca.txt"))
}

/// Las columnas guardadas en `path`; las de fábrica si no hay archivo.
pub fn read(path: &Path) -> Vec<Column> {
    fs::read_to_string(path).map_or_else(|_| defaults(), |t| parse(&t))
}

/// Guarda `columns` en `path` (a un temporal que luego lo reemplaza).
pub fn write(path: &Path, columns: &[Column]) -> Result<(), String> {
    let temp = path.with_extension("txt.tmp");
    let saved = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&temp, render(columns)))
        .and_then(|()| fs::rename(&temp, path));
    saved.map_err(|_| {
        let _ = fs::remove_file(&temp);
        tr!("columns", "not-saved", path = path.display().to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use steerline_engine::library::builtin;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("steerline-columns-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn e12() -> Vehicle {
        builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap()
    }

    #[test]
    fn defaults_show_only_the_name() {
        assert_eq!(defaults(), [Column::Name]);
        assert_eq!(row_text(&defaults(), &e12(), "Bus"), "Bus");
        assert_eq!(row_text(&[], &e12(), "Bus"), "Bus");
    }

    #[test]
    fn chosen_columns_are_applied_in_order() {
        let v = e12();
        let text = row_text(&[Column::Length, Column::Name, Column::Units], &v, "Bus");
        assert_eq!(text, "12,17 m · Bus · 1");
        let text = row_text(&[Column::Wheelbase, Column::Steer], &v, "Bus");
        assert!(text.starts_with("6,00 m · "), "{text}");
        assert!(text.ends_with('°'), "{text}");
    }

    #[test]
    fn the_turning_radius_is_larger_than_the_front_axle_radius() {
        for v in builtin() {
            assert!(
                turning_radius(&v) > v.min_front_axle_radius() - 1e-9,
                "{}",
                v.id
            );
        }
    }

    #[test]
    fn turning_radius_matches_the_drawn_outer_tyre_in_each_crane_mode() {
        use steerline_engine::kinematics::{Frame, UnitPose};

        let mut v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-grua-tadano-gr-500exl")
            .unwrap();
        for enabled in [false, true] {
            v.units[0].set_counterphase(enabled).unwrap();
            for sign in [-1.0, 1.0] {
                let steer = sign * v.front_steer_limit();
                let frame = Frame {
                    s: 0.0,
                    units: vec![UnitPose {
                        axle: (0.0, 0.0),
                        heading: 0.0,
                    }],
                    steer,
                    articulation: vec![],
                    reverse: false,
                    halves: Vec::new(),
                    pivot: None,
                };
                let icr = (
                    v.wheelbase() - v.steering_wheelbase(),
                    v.steering_wheelbase() / steer.tan(),
                );
                let traces = steerline_engine::sweep::preview(&v, &[frame], 5.0).wheels;
                let (x, y) = traces[usize::from(sign > 0.0)][0];
                assert!((turning_radius(&v) - (x - icr.0).hypot(y - icr.1)).abs() < 1e-9);
            }
        }
    }

    /// Both sheets give a radius without saying where on the tyre: the
    /// library reads it at the centre of the outer front tyre's contact, so
    /// the column, at the tyre's outer edge, passes half a tyre wider:
    /// hypot(sqrt(R² − L²) + w/2, L).
    #[test]
    fn the_turning_radius_puts_the_published_one_at_the_tyre_centre() {
        for (id, published) in [
            ("ficha-automovil-toyota-corolla-hatch-2023", 5.20),
            ("yutong-e12", 10.00),
        ] {
            let v = builtin().into_iter().find(|v| v.id == id).unwrap();
            let unit = &v.units[0];
            let tyre = unit.steer_axle.as_ref().unwrap().tyre_width;
            let l = v.wheelbase();
            let edge = ((published * published - l * l).sqrt() + tyre / 2.0).hypot(l);
            assert!(
                (turning_radius(&v) - edge).abs() < 1e-3,
                "{id}: {} en vez de {edge}",
                turning_radius(&v)
            );
        }
        let v = e12();
        assert_eq!(
            row_text(
                &[Column::Name, Column::TurningRadius, Column::Length],
                &v,
                "Bus"
            ),
            "Bus · 10,12 m · 12,17 m"
        );
    }

    #[test]
    fn the_previous_key_and_a_byte_order_mark_are_read() {
        assert_eq!(
            parse("\u{feff}radio-exterior\nlargo\n"),
            [Column::TurningRadius, Column::Length]
        );
        assert_eq!(parse("\u{feff}ancho\r\n"), [Column::Width]);
    }

    #[test]
    fn a_failed_save_says_where_it_could_not_write() {
        let dir = scratch("unwritable");
        fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("archivo");
        fs::write(&blocker, "no es una carpeta").unwrap();
        let error = write(&blocker.join("columnas-biblioteca.txt"), &[Column::Name]).unwrap_err();
        assert!(
            error.starts_with("No se pudieron recordar las columnas"),
            "{error}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_and_repeated_columns_are_ignored() {
        assert_eq!(
            parse("largo\nfutura\n\n  nombre \nlargo\n"),
            [Column::Length, Column::Name]
        );
        assert_eq!(parse("futura\n???\n"), defaults());
        assert_eq!(parse(""), defaults());
    }

    #[test]
    fn the_choice_persists() {
        let dir = scratch("persist");
        let file = dir.join("sub").join("columnas-biblioteca.txt");
        assert_eq!(read(&file), defaults());
        let chosen = [Column::Category, Column::TurningRadius, Column::Name];
        write(&file, &chosen).unwrap();
        assert_eq!(read(&file), chosen);
        let _ = fs::remove_dir_all(&dir);
    }

    /// El radio de la motoniveladora en la lista es el del flanco que dibuja
    /// su traza de la rueda delantera exterior a tope (7,682 m), y su
    /// dirección, el tope de sus ruedas en su bastidor.
    #[test]
    fn the_grader_turning_radius_is_its_drawn_outer_front_tyre() {
        use steerline_engine::kinematics::simulate;
        use steerline_engine::path::{Path, Pose, Segment};
        let v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap();
        let radius = v.min_front_axle_radius();
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: 3.0 * std::f64::consts::TAU,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        let last = frames.last().unwrap();
        let traces = steerline_engine::sweep::preview(&v, std::slice::from_ref(last), 5.0).wheels;
        let (x, y) = traces[1][0];
        let drawn = x.hypot(y - radius);
        assert!((turning_radius(&v) - drawn).abs() < 1e-6, "{drawn}");
        assert!((turning_radius(&v) - 7.6822).abs() < 1e-4);
        assert_eq!(Column::Steer.value(&v, "Cat"), "40,9°");
        assert_eq!(Column::TurningRadius.value(&v, "Cat"), "7,68 m");
    }
}
