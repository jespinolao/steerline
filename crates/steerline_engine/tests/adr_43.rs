//! La ADR 43/04 de Australia: todo vehículo gira, a cada lado, dentro de un
//! círculo de 25 m de diámetro como máximo, medido en «the extreme outer edge
//! of the tyre track at ground level» (*Vehicle Standard (Australian Design
//! Rule 43/04 – Vehicle Configuration and Dimensions) 2006*, compilación
//! n.º 7, del 30-01-2025, F2025C00109, cl. 5.1, p. 5). Los vehículos de
//! carretera de la biblioteca con ficha australiana lo cumplen: a giro
//! máximo, el borde exterior de su neumático delantero exterior pasa a
//! 12,50 m o menos del centro de giro. El modelo gira igual a los dos lados:
//! basta el giro a la izquierda. La cláusula limita el lado seguro de su giro:
//! una lectura de su ficha que llevara ese borde más allá de 12,50 m se limita
//! a que pase sobre 12,50 m, y su `derived` lo dice. Su cl. 5.2 pone todas las
//! partes de un bus articulado, salvo los espejos y los dispositivos de
//! señalización, dentro de un anillo de 12 m de radio exterior y 5,3 m de
//! radio interior: uno homologado en Australia iría en `eu_ring.rs`, con esos
//! radios. La biblioteca no tiene ninguno.

mod common;

use std::f64::consts::PI;

use common::vehicle;
use steerline_engine::kinematics::simulate;
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::preview;
use steerline_engine::{Variant, Vehicle};

/// El radio del círculo de la cl. 5.1, la mitad de sus 25 m.
const RADIUS: f64 = 12.50;

/// Holgura, en metros, de un giro limitado a ese círculo: su ángulo se
/// redondea hacia abajo, así que el borde pasa a lo sumo esto por fuera de
/// 12,50 m, como en `eu_ring.rs`.
const TOLERANCE: f64 = 0.001;

/// Los vehículos de carretera de la biblioteca con ficha australiana.
const AU_SHEETS: [&str; 7] = [
    "ficha-bus-fuso-rosa-lwb-standard",
    "ficha-bus-fuso-rosa-swb-22",
    "ficha-camion-hino-300-616-tolva-2525",
    "ficha-camion-hino-300-717-tolva",
    "ficha-furgon-iveco-daily-42s-3520-2026",
    "ficha-furgon-iveco-daily-42s-4100-2026",
    "ficha-tracto-hino-ss-2848",
];

/// Los vehículos con ficha australiana que la prueba deja fuera, cada uno con
/// su razón. Una máquina fuera de ruta, como un camión minero, no es un
/// vehículo de carretera: queda fuera de la ADR 43/04. El Cat 777 (05) es un
/// camión minero fuera de ruta («Off-Highway Truck», según el título de su
/// ficha); con el diámetro de su ficha leído en el centro de la huella, el
/// borde exterior de su neumático delantero exterior pasa a 13,02 m.
const OFF_ROAD: [&str; 1] = ["ficha-minero-cat-777-05"];

/// Los vehículos de la biblioteca con ficha australiana, los de alguna fuente
/// de la variante `OtherMarket` de Australia, ordenados.
fn with_an_australian_sheet() -> Vec<String> {
    let mut ids: Vec<String> = builtin()
        .into_iter()
        .filter(|v| {
            v.sources.iter().any(|s| {
                matches!(&s.variant, Variant::OtherMarket(market) if market.starts_with("Australia"))
            })
        })
        .map(|v| v.id)
        .collect();
    ids.sort();
    ids
}

/// El radio al que pasa, a giro máximo, el borde exterior del neumático
/// delantero exterior de `v`, medido desde el centro de giro en un giro a la
/// izquierda ya asentado: la traza de esa rueda (`Sweep::wheels`), como en
/// `published_radius.rs`. Sigue la convención de la biblioteca: la traza pone
/// el borde a medio neumático del centro de la rueda, en la dirección
/// transversal del vehículo, sin girar la rueda (`wheel_edges`, en
/// `src/sweep.rs`). Con la rueda girada, el borde pasaría algo más afuera, del
/// lado ancho: en el Hino 700 SS 2848, a unos 7,65 m en vez de 7,625 m.
fn outer_front_tyre(v: &Vehicle) -> f64 {
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 3.0 * 2.0 * PI,
        }],
    };
    let frames = simulate(v, &path, 0.01);
    let from = frames
        .iter()
        .position(|f| f.s > 2.0 * 2.0 * PI * radius)
        .expect("path long enough");
    let sw = preview(v, &frames, 5.0);
    // La traza 1: el borde exterior de la rueda delantera derecha, la
    // exterior al girar a la izquierda; el centro de giro está en (0, radius).
    sw.wheels[1][from..]
        .iter()
        .map(|p| p.0.hypot(p.1 - radius))
        .fold(0.0, f64::max)
}

/// El círculo de la cl. 5.1: a giro máximo, el borde exterior del neumático
/// delantero exterior pasa a 12,50 m o menos del centro de giro.
fn adr_43_check(v: &Vehicle) -> Result<(), String> {
    let edge = outer_front_tyre(v);
    if edge > RADIUS + TOLERANCE {
        return Err(format!(
            "{}: at full lock the outer edge of the outer front tyre passes at {edge:.4} m, outside the 12.50 m radius of ADR 43/04, cl. 5.1",
            v.id
        ));
    }
    Ok(())
}

/// Ningún vehículo con ficha australiana queda sin revisar: cada uno está en
/// `AU_SHEETS` o, por su razón, en `OFF_ROAD`, y ninguno en las dos listas.
#[test]
fn every_vehicle_with_an_australian_sheet_is_listed() {
    let mut listed: Vec<String> = AU_SHEETS
        .iter()
        .chain(OFF_ROAD.iter())
        .map(|id| id.to_string())
        .collect();
    listed.sort();
    assert_eq!(
        with_an_australian_sheet(),
        listed,
        "add each vehicle with an Australian sheet to AU_SHEETS, or to OFF_ROAD with its reason, and to only one of them"
    );
}

/// Cada vehículo de carretera con ficha australiana gira dentro del círculo de
/// la cl. 5.1.
#[test]
fn every_australian_road_vehicle_turns_within_the_adr_43_circle() {
    let failures: Vec<String> = AU_SHEETS
        .iter()
        .filter_map(|id| adr_43_check(&vehicle(id)).err())
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// La medida es la del borde exterior del neumático delantero exterior: en el
/// Hino 700 SS 2848, cuyo diámetro entre bordillos de 15,0 m se lee en el
/// centro de la huella, ese borde pasa a 7,625 m, como dice el `derived` de
/// su giro.
#[test]
fn the_check_measures_the_outer_edge_of_the_outer_front_tyre() {
    let edge = outer_front_tyre(&vehicle("ficha-tracto-hino-ss-2848"));
    assert!((7.62..7.63).contains(&edge), "{edge}");
}

/// Con solo 20° de dirección, el IVECO Daily 42S de batalla 4,10 m pasaría el
/// borde de su neumático delantero exterior a unos 12,9 m: fuera del círculo.
#[test]
fn a_vehicle_whose_tyre_leaves_the_circle_fails() {
    let mut van = vehicle("ficha-furgon-iveco-daily-42s-4100-2026");
    van.max_steer = 20f64.to_radians();
    let failure = adr_43_check(&van).unwrap_err();
    assert!(
        failure.contains("passes at 12.9") && failure.contains("ADR 43/04"),
        "{failure}"
    );
}
