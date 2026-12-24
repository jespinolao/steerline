//! Indonesia's design vehicles against the *Pedoman Desain Geometrik Jalan*
//! of Bina Marga (PDGJ, Pedoman No. 13/P/BM/2021): the dimensions of its Tabel
//! 5-9 (p. 61), its radii in the turns of 25° to 180°, and the angles that the
//! wheels reach in the templates of its Gambar 5-3 to 5-6 (pp. 62 to 65). Its
//! RPK, the radius of the centre of the front axle, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, vehicle};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::preview;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// Where the row does not add up, the source of the vehicle's dimensions says
/// how it was settled: the 7,26 m bus, the three-axle fire truck and the two
/// semi-trailers. The heights of the trucks and of the 6,17 m minibus are not the
/// table's, which are those of a chassis with its cab, nor are those of the two
/// combinations. The table gives none to the fire trucks. Each file says where its
/// own comes from.
const DESIGNS: [Design; 16] = [
    Design {
        id: "id-pdgj-automovil",
        row: "Toyota Avanza",
        length: 4.19,
        widths: &[1.66],
        heights: &[1.69],
        axles: &[0.75, 3.4],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-minibus-5",
        row: "Toyota Hiace",
        length: 5.38,
        widths: &[1.88],
        heights: &[2.29],
        axles: &[1.07, 4.18],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-minibus-6",
        row: "Isuzu ELF NLR 55 BLX",
        length: 6.17,
        widths: &[1.84],
        heights: &[2.59],
        axles: &[1.11, 4.47],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bomberos-2-ejes",
        row: "Truk Pemadam Kebakaran 2",
        length: 7.73,
        widths: &[2.4],
        heights: &[3.79],
        axles: &[1.25, 5.53],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bus-urbano-7",
        row: "Bus Angkutan Masal Sedang",
        length: 7.3,
        widths: &[2.15],
        heights: &[3.15],
        axles: &[1.24, 4.98],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bus-7",
        row: "Bus Mitsubishi Kecil",
        length: 7.26,
        widths: &[2.1],
        heights: &[3.3],
        axles: &[1.48, 5.26],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bus-8",
        row: "Bus Sedang Mitsubishi FE84GBC(4x2)",
        length: 7.68,
        widths: &[2.1],
        heights: &[3.05],
        axles: &[1.48, 5.33],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-camion-9",
        row: "Truk Hino 500 Cargo FG 260 JM (T1.2)",
        length: 8.85,
        widths: &[2.49],
        heights: &[3.79],
        axles: &[1.28, 6.36],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-camion-8",
        row: "Truk Isuzu Giga FVR 34 S 245 PS (T1.2)",
        length: 7.6,
        widths: &[2.49],
        heights: &[3.79],
        axles: &[1.25, 5.55],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bomberos-3-ejes",
        row: "Truk Pemadam Kebakaran 1",
        length: 9.93,
        widths: &[2.49],
        heights: &[3.98],
        axles: &[1.4, 6.0, 7.45],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bus-urbano-12",
        row: "Bus angkutan massal ukuran besar",
        length: 11.95,
        widths: &[2.5],
        heights: &[3.5],
        axles: &[2.46, 8.46],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-camion-3-ejes",
        row: "Truk Hino 500 Cargo FL 245 JW (T1.22)",
        length: 11.95,
        widths: &[2.49],
        heights: &[3.98],
        axles: &[1.28, 7.11, 8.46],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-camion-12",
        row: "Truk Isuzu Giga FVR 34 U (T1.2)",
        length: 11.95,
        widths: &[2.49],
        heights: &[3.79],
        axles: &[1.25, 7.85],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-bus-12",
        row: "Bus Besar",
        length: 12.1,
        widths: &[2.5],
        heights: &[3.4],
        axles: &[2.9, 8.7],
        hitches: &[],
    },
    Design {
        id: "id-pdgj-semirremolque-4-ejes",
        row: "Truk Gandengan Hino 4 sumbu (T1.2+2.2)",
        length: 16.2,
        widths: &[2.51, 2.51],
        heights: &[4.2, 4.2],
        axles: &[1.7, 6.0, 11.2, 12.5],
        hitches: &[5.8],
    },
    Design {
        id: "id-pdgj-semirremolque-6-ejes",
        row: "Truk Tempelan Hino 6 sumbu (T1.22+222)",
        length: 16.4,
        widths: &[2.5, 2.5],
        heights: &[4.2, 4.2],
        axles: &[1.2, 4.6, 5.8, 12.5, 13.8, 15.1],
        hitches: &[5.07],
    },
];

/// Each name ends with «(PDGJ)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (PDGJ)");
}

/// The side views draw the axles where the standard puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_standard() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its king pin or coupling goes.
#[test]
fn the_couplings_are_where_the_standard_puts_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The radii that each row of Tabel 5-9 prints, in metres: (id, «Rmaks», of the
/// outer front corner in the 180° turn, «Rmin», of the inner rear wheel in the
/// turns of `DEGREES`).
const TURNS: [(&str, f64, [f64; 5]); 16] = [
    ("id-pdgj-automovil", 5.82, [3.58, 3.40, 3.28, 3.19, 3.10]),
    ("id-pdgj-minibus-5", 6.95, [4.30, 4.09, 3.91, 3.91, 3.70]),
    ("id-pdgj-minibus-6", 7.92, [5.44, 5.26, 5.07, 5.07, 4.94]),
    (
        "id-pdgj-bomberos-2-ejes",
        8.31,
        [4.90, 4.60, 4.32, 4.19, 3.95],
    ),
    ("id-pdgj-bus-urbano-7", 7.35, [4.28, 3.98, 3.65, 3.55, 3.41]),
    ("id-pdgj-bus-7", 7.52, [4.37, 4.07, 3.76, 3.64, 3.50]),
    ("id-pdgj-bus-8", 7.73, [4.44, 4.16, 3.82, 3.71, 3.59]),
    ("id-pdgj-camion-9", 9.60, [5.99, 5.62, 5.23, 5.06, 4.86]),
    ("id-pdgj-camion-8", 8.38, [4.89, 4.59, 4.25, 4.10, 3.92]),
    (
        "id-pdgj-bomberos-3-ejes",
        9.93,
        [6.24, 5.89, 5.46, 5.36, 5.08],
    ),
    (
        "id-pdgj-bus-urbano-12",
        11.65,
        [7.36, 6.89, 6.30, 6.20, 5.99],
    ),
    (
        "id-pdgj-camion-3-ejes",
        11.83,
        [8.03, 7.60, 7.08, 6.83, 6.59],
    ),
    ("id-pdgj-camion-12", 11.95, [8.16, 7.75, 7.17, 6.97, 6.69]),
    ("id-pdgj-bus-12", 11.57, [7.05, 6.61, 6.13, 5.95, 5.74]),
    (
        "id-pdgj-semirremolque-4-ejes",
        11.64,
        [7.52, 6.94, 6.48, 5.84, 5.37],
    ),
    (
        "id-pdgj-semirremolque-6-ejes",
        11.84,
        [7.64, 6.86, 6.02, 4.70, 4.01],
    ),
];

/// The turns of the table.
const DEGREES: [f64; 5] = [25.0, 45.0, 90.0, 135.0, 180.0];

/// How far outside the printed «Rmaks» the outer front corner may pass, in
/// metres: 0,17 m at most, on the 6,17 m minibus.
const CORNER_OUTSIDE: f64 = 0.18;

/// The two 12 m buses, with the longest front overhangs, 2,46 and 2,90 m, whose
/// corners pass 0,26 and 0,35 m outside.
const LONG_FRONTS: [&str; 2] = ["id-pdgj-bus-urbano-12", "id-pdgj-bus-12"];
const LONG_FRONT_OUTSIDE: f64 = 0.36;

/// In the 180° turn with the centre of the front axle on the RPK, the outer
/// front corner passes on the printed «Rmaks» or outside it.
#[test]
fn the_front_corner_passes_on_the_printed_radius_or_outside_it() {
    for (id, outer, _) in TURNS {
        let over = minimum_turn(id).outer - outer;
        let most = if LONG_FRONTS.contains(&id) {
            LONG_FRONT_OUTSIDE
        } else {
            CORNER_OUTSIDE
        };
        assert!(
            (-0.005..=most).contains(&over),
            "{id}: {over:.3} m, {outer}"
        );
    }
}

/// A left turn of `degrees` from straight ahead, with the centre of the front
/// axle of `v` on its smallest circle, and `exit` metres straight after it.
fn turn(v: &Vehicle, degrees: f64, exit: f64) -> Path {
    let arc = Segment::Arc {
        radius: v.min_front_axle_radius(),
        sweep: degrees.to_radians(),
    };
    let mut segments = vec![arc];
    if exit > 0.0 {
        segments.push(Segment::Straight { length: exit });
    }
    Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments,
    }
}

/// How near the centre of that turn the wheels pass, in it or after it.
fn inner_wheel(v: &Vehicle, degrees: f64) -> f64 {
    let frames = simulate(v, &turn(v, degrees, 30.0), 0.01);
    preview(v, &frames, 5.0)
        .wheels
        .iter()
        .flatten()
        .map(|p| p.0.hypot(p.1 - v.min_front_axle_radius()))
        .fold(f64::INFINITY, f64::min)
}

/// How far outside a printed «Rmin» the inner rear wheel may pass, in metres:
/// 2 cm, on the 11,95 m city bus at 90°, and 1 cm on four others.
const WHEEL_OUTSIDE: f64 = 0.02;

/// The 5,38 m minibus passes 4 cm outside its own in the 180° turn: 3,74 m,
/// with 3,70 m printed.
const MINIBUS_UNREACHED: (&str, f64, f64) = ("id-pdgj-minibus-5", 180.0, 0.04);

/// How far inside it the wheel of a rigid vehicle may pass, on the safe side:
/// 0,24 m, on the three-axle fire truck at 135°.
const WHEEL_INSIDE: f64 = 0.25;

/// The two semi-trailers sweep more on the inside than the guide prints, above
/// all in the turn of 90°: metres inside «Rmin» in the turns of `DEGREES`. The
/// 5,37 m of the four-axle one at 180° check nothing, because its king pin, which
/// the guide does not give, was put where the model gives them. At 180°, 0,13 of
/// the 0,20 m of the six-axle one come from its dimensions, those of the table
/// and not the smaller ones of its figure.
const SEMI_TRAILERS_INSIDE: [(&str, [f64; 5]); 2] = [
    (
        "id-pdgj-semirremolque-4-ejes",
        [0.00, 0.02, 0.43, 0.24, 0.00],
    ),
    (
        "id-pdgj-semirremolque-6-ejes",
        [0.02, 0.10, 0.66, 0.27, 0.20],
    ),
];

/// With the centre of the front axle on the RPK, the inner rear wheel comes in
/// to the printed «Rmin» of each of the five turns or inside it.
#[test]
fn the_inner_wheel_comes_in_to_the_printed_radii() {
    for (id, _, inner) in TURNS {
        let v = vehicle(id);
        let semi = SEMI_TRAILERS_INSIDE.iter().find(|s| s.0 == id);
        for (k, (degrees, printed)) in DEGREES.into_iter().zip(inner).enumerate() {
            let short = inner_wheel(&v, degrees) - printed;
            let told = format!("{id}, {degrees}°: {short:+.3} m, {printed}");
            if let Some((_, inside)) = semi {
                assert!((short + inside[k]).abs() < 0.01, "{told}");
                continue;
            }
            let (minibus, at, unreached) = MINIBUS_UNREACHED;
            if (id, degrees) == (minibus, at) {
                assert!((short - unreached).abs() < 0.01, "{told}");
            } else {
                assert!((-WHEEL_INSIDE..WHEEL_OUTSIDE).contains(&short), "{told}");
            }
        }
    }
}

/// The radius of the path of the outer front wheel that Tabel 5-9 prints for each
/// row («RPM»), in metres, in the order of `TURNS`.
const WHEEL_RADII: [f64; 16] = [
    5.49, 6.44, 7.41, 7.77, 6.80, 6.86, 7.00, 9.08, 7.69, 9.31, 10.53, 11.11, 11.49, 10.23, 11.04,
    11.47,
];

/// How far outside the printed «Rmin» the inner rear wheel would pass at most in the
/// 180° turn if the vehicles turned on that radius, in metres: on the 11,95 m truck
/// of two axles. It asks for a smaller angle on fifteen of the sixteen, all but the
/// 6,17 m minibus, but it is that of a path that has not come to its steady turn
/// yet, and on it thirteen would sweep less on the inside than the guide prints. So
/// the library takes the RPK, an exception to the smaller angle.
const OUTSIDE_ON_THE_WHEEL_RADIUS: f64 = 0.29;

#[test]
fn on_the_radius_of_the_wheel_most_would_sweep_less_than_the_guide() {
    let (mut smaller, mut outside, mut most) = (0, 0, 0.0_f64);
    for ((id, _, inner), radius) in TURNS.into_iter().zip(WHEEL_RADII) {
        let mut v = vehicle(id);
        let taken = v.max_steer;
        let (l, half) = (v.wheelbase(), v.units[0].width / 2.0);
        v.max_steer = (l / ((radius * radius - l * l).sqrt() - half)).atan();
        let short = inner_wheel(&v, 180.0) - inner[4];
        let less = (taken - v.max_steer).to_degrees();
        println!("{id}: {less:+.3}° less, {short:+.3} m from «Rmin»");
        smaller += usize::from(less > 0.0);
        // Beyond the centimetre to which the table prints its radii.
        outside += usize::from(short > 0.01);
        most = most.max(short);
    }
    assert_eq!((smaller, outside), (15, 13));
    assert!(
        (most - OUTSIDE_ON_THE_WHEEL_RADIUS).abs() < 0.0075,
        "{most:.3} m"
    );
}

/// The angles of the front wheels at the end of the turns of 45°, 90° and 180°
/// that the four templates print («Sudut Kemudi»), in degrees.
const ANGLES: [(&str, [f64; 3]); 4] = [
    ("id-pdgj-automovil", [24.5, 31.2, 33.9]),
    ("id-pdgj-camion-9", [26.3, 35.0, 39.3]),
    ("id-pdgj-camion-12", [26.3, 34.9, 39.3]),
    ("id-pdgj-semirremolque-6-ejes", [19.6, 22.5, 23.0]),
];

/// The printed angles are not the steering stop: they are what the wheels
/// reach by the end of each turn, and those of the model, to 0,1°.
#[test]
fn the_wheels_reach_the_angles_of_the_templates() {
    for (id, printed) in ANGLES {
        let v = vehicle(id);
        for (degrees, angle) in [45.0_f64, 90.0, 180.0].into_iter().zip(printed) {
            let frames = simulate(&v, &turn(&v, degrees, 0.0), 0.01);
            let heading = frames.last().unwrap().units[0].heading;
            let steer = degrees - heading.to_degrees();
            assert!((steer - angle).abs() <= 0.1, "{id}, {degrees}: {steer:.2}");
        }
    }
}
