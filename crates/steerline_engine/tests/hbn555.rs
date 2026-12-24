//! Ukraine's design vehicles against its standard of at-grade intersections,
//! HBN V.2.3-37641918-555:2016 (Ministry of Infrastructure, reissued in 2022
//! with its change no. 1): the dimensions of Figure A.1 (p. 38), and the widths
//! that each vehicle sweeps in the turns of Table 4.2 (p. 10), with its two
//! radii. The table's radius is read in two ways, because no single one gives
//! its widths: at the inner side of the swept path, as the standard defines it
//! (3.1.5, pp. 4 and 5), on the car and the truck, and at the centre of the
//! front axle on the two buses and the two trucks with trailer. The first is
//! checked here, and the second, in tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, steady_rear_axles, vehicle};
use std::f64::consts::{FRAC_PI_2, PI};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The figure does not dimension the axles of each pair of the two trucks with
/// trailer, only their centre: they are read on it. The standard gives no
/// heights: each file says where its own come from.
const DESIGNS: [Design; 6] = [
    Design {
        id: "ua-hbn-automovil",
        row: "Легковий автомобіль",
        length: 5.79,
        widths: &[1.8],
        heights: &[1.99],
        axles: &[0.91, 4.26],
        hitches: &[],
    },
    Design {
        id: "ua-hbn-camion",
        row: "Вантажний автомобіль",
        length: 9.15,
        widths: &[2.6],
        heights: &[4.0],
        axles: &[1.22, 7.32],
        hitches: &[],
    },
    Design {
        id: "ua-hbn-bus-2-ejes",
        row: "Автобус міжміський, міський (односкладний)",
        length: 13.0,
        widths: &[2.6],
        heights: &[3.87],
        axles: &[2.7, 9.7],
        hitches: &[],
    },
    Design {
        id: "ua-hbn-bus-3-ejes",
        row: "Автобус далекого прямування",
        length: 14.5,
        widths: &[2.6],
        heights: &[4.0],
        axles: &[2.8, 10.1, 11.4],
        hitches: &[],
    },
    Design {
        id: "ua-hbn-camion-remolque-22",
        row: "Автопоїзд середній (з напівпричепом)",
        length: 22.0,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.4, 5.95, 7.45, 12.12, 13.48, 19.06, 20.34],
        hitches: &[9.6, 12.8],
    },
    Design {
        id: "ua-hbn-camion-remolque-25",
        row: "Автопоїзд важкий (з причепом)",
        length: 25.25,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.4, 6.85, 8.45, 13.68, 15.02, 21.79, 23.21],
        hitches: &[10.9, 14.35],
    },
];

/// Each name ends with «(HBN V.2.3-555)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (HBN V.2.3-555)");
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

/// The length of each unit, in metres, in the order of `DESIGNS`. The figure
/// prints that of a rigid vehicle. Those of the two trucks with trailer take in
/// what it draws without dimensioning, read on it: the body of the truck ends 0,04
/// and 0,17 m behind the coupling, and that of the trailer starts 2,16 m ahead of
/// the centre of its bogie. The bogie runs from the coupling to the edge of the
/// tyres of its second axle.
const UNITS: [&[f64]; 6] = [
    &[5.79],
    &[9.15],
    &[13.0],
    &[14.5],
    &[9.64, 4.38, 11.36],
    &[11.07, 4.62, 13.06],
];

/// Each unit keeps its length: the overall one alone would not see a body that
/// starts or ends in another place.
#[test]
fn each_unit_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(UNITS) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (unit, length) in units.iter().zip(lengths) {
            let drawn = unit.length;
            assert!((drawn - length).abs() < MM, "{}: {drawn} m", d.id);
        }
    }
}

/// The turns of Table 4.2, in gon: 200 gon are 180°.
const TURNS: [f64; 4] = [50.0, 70.0, 130.0, 200.0];

/// A row of the table: a vehicle, one of its two radii (Rп), and the width that
/// it sweeps (Дг) in each of `TURNS`, as the standard prints it and as the model
/// sweeps it, in metres. The smaller radius is that of full lock.
struct Row {
    id: &'static str,
    radius: f64,
    printed: [f64; 4],
    model: [f64; 4],
}

const TABLE: [Row; 12] = [
    Row {
        id: "ua-hbn-automovil",
        radius: 8.0,
        printed: [2.5, 2.6, 2.6, 2.8],
        model: [2.53, 2.61, 2.68, 2.69],
    },
    Row {
        id: "ua-hbn-automovil",
        radius: 6.0,
        printed: [2.4, 2.7, 2.8, 3.0],
        model: [2.62, 2.74, 2.86, 2.88],
    },
    Row {
        id: "ua-hbn-camion",
        radius: 10.0,
        printed: [3.6, 4.0, 4.5, 4.7],
        model: [4.01, 4.24, 4.51, 4.56],
    },
    Row {
        id: "ua-hbn-camion",
        radius: 8.0,
        printed: [3.8, 4.2, 4.7, 5.2],
        model: [4.1, 4.38, 4.75, 4.86],
    },
    Row {
        id: "ua-hbn-bus-2-ejes",
        radius: 12.0,
        printed: [3.9, 5.4, 5.9, 6.3],
        model: [4.9, 5.35, 5.99, 6.19],
    },
    Row {
        id: "ua-hbn-bus-2-ejes",
        radius: 10.0,
        printed: [4.8, 5.9, 6.5, 6.9],
        model: [5.05, 5.58, 6.45, 6.82],
    },
    Row {
        id: "ua-hbn-bus-3-ejes",
        radius: 13.0,
        printed: [5.0, 5.8, 6.2, 6.5],
        model: [5.16, 5.68, 6.45, 6.72],
    },
    Row {
        id: "ua-hbn-bus-3-ejes",
        radius: 11.0,
        printed: [5.3, 6.2, 6.8, 7.3],
        model: [5.31, 5.91, 6.93, 7.39],
    },
    Row {
        id: "ua-hbn-camion-remolque-22",
        radius: 12.0,
        printed: [4.8, 5.1, 6.3, 6.7],
        model: [4.94, 5.48, 6.42, 6.83],
    },
    Row {
        id: "ua-hbn-camion-remolque-22",
        radius: 10.0,
        printed: [5.0, 5.6, 6.9, 7.6],
        model: [5.08, 5.72, 6.99, 7.76],
    },
    Row {
        id: "ua-hbn-camion-remolque-25",
        radius: 12.0,
        printed: [5.2, 5.9, 7.4, 8.1],
        model: [5.41, 6.14, 7.56, 8.41],
    },
    Row {
        id: "ua-hbn-camion-remolque-25",
        radius: 10.0,
        printed: [5.6, 6.1, 8.2, 9.5],
        model: [5.55, 6.38, 8.23, 9.66],
    },
];

/// The two vehicles whose radius is read where the standard defines it: the
/// smallest of the inner curve of the swept path. The other four are read at the
/// centre of the front axle: with the defined radius they would sweep far less
/// than the table prints (`BY_THE_DEFINITION`). Finland's guide of intersections
/// measures there the radius of its templates, whose turns include these four,
/// and its modular truck is the longest of these vehicles.
const AT_THE_INNER_SIDE: [&str; 2] = ["ua-hbn-automovil", "ua-hbn-camion"];

/// The one width that is not compared, by its vehicle, its radius and its turn:
/// both editions of the standard print 3,9 m, where the same turn takes 4,8 m on
/// the smaller radius and the next one, 5,4 m. The model sweeps 4,90 m: it looks
/// like a misprint for 4,9.
const MISPRINT: (&str, f64, f64) = ("ua-hbn-bus-2-ejes", 12.0, 50.0);

/// The most that each vehicle sweeps less than the table prints: (its id, the
/// radius, the turn, the gap in metres). The truck with trailer of 22,00 m never
/// does. No angle gives the four widths of the truck: a larger one would sweep
/// more in every turn, and in the other three it already sweeps up to 0,30 m
/// more. The widths that the table prints for the two buses in the turn of
/// 70 gon stand out from those of the turns beside it, which the models sweep to
/// 0,25 m.
const NARROWER: [(&str, f64, f64, f64); 5] = [
    ("ua-hbn-camion", 8.0, 200.0, 0.34),
    ("ua-hbn-bus-2-ejes", 10.0, 70.0, 0.32),
    ("ua-hbn-bus-3-ejes", 11.0, 70.0, 0.29),
    ("ua-hbn-automovil", 6.0, 200.0, 0.12),
    ("ua-hbn-camion-remolque-25", 10.0, 50.0, 0.05),
];

/// The most that each one sweeps more than printed, on the safe side.
const WIDER: [(&str, f64, f64, f64); 6] = [
    ("ua-hbn-camion", 10.0, 50.0, 0.41),
    ("ua-hbn-camion-remolque-22", 12.0, 70.0, 0.38),
    ("ua-hbn-camion-remolque-25", 12.0, 200.0, 0.31),
    ("ua-hbn-bus-2-ejes", 10.0, 50.0, 0.25),
    ("ua-hbn-bus-3-ejes", 13.0, 130.0, 0.25),
    ("ua-hbn-automovil", 6.0, 50.0, 0.22),
];

/// How far a calculated width may be from its figure here, in metres: half the
/// centimetre to which it is rounded, and 2 mm of the calculation.
const ROUNDING: f64 = 0.007;

/// `v` in a turn of `gon` to the left around (0, 0): the centre of its front axle
/// runs on an arc of radius `radius` from the start, with the vehicle straight,
/// and leaves it along the tangent.
fn turn(v: &Vehicle, radius: f64, gon: f64) -> Vec<Frame> {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: -radius,
            heading: 0.0,
        },
        segments: vec![
            Segment::Arc {
                radius,
                sweep: gon * PI / 200.0,
            },
            Segment::Straight { length: 35.0 },
        ],
    };
    simulate(v, &path, 0.05)
}

/// The widest band that `v` sweeps in that turn, in metres, as the standard
/// measures it (formula A.1, p. 39: Дг = Rз − Rв): along a ray from the centre,
/// from the inner edge of the swept path to the outer one, on the widest of the
/// rays between the start of the turn and its end, one by degree.
fn swept_width(v: &Vehicle, radius: f64, gon: f64) -> f64 {
    // The sides of the bodies in each frame, and the way of each corner from one
    // frame to the next.
    let mut edges: Vec<[(f64, f64); 2]> = Vec::new();
    let mut before: Vec<Vec<(f64, f64)>> = Vec::new();
    for f in turn(v, radius, gon) {
        let bodies: Vec<Vec<(f64, f64)>> = v
            .units
            .iter()
            .zip(&f.units)
            .map(|(unit, pose)| unit_outline(unit, pose))
            .collect();
        for body in &bodies {
            edges.extend((0..body.len()).map(|i| [body[i], body[(i + 1) % body.len()]]));
        }
        for (from, to) in before.iter().flatten().zip(bodies.iter().flatten()) {
            edges.push([*from, *to]);
        }
        before = bodies;
    }
    let mut widest: f64 = 0.0;
    for degree in 0..=(gon * 0.9).round() as u32 {
        let (sin, cos) = (f64::from(degree).to_radians() - FRAC_PI_2).sin_cos();
        let (mut inner, mut outer) = (f64::INFINITY, 0.0_f64);
        for [a, b] in &edges {
            // On which side of the ray each end is, and how far along it.
            let (s, t) = (a.1 * cos - a.0 * sin, b.1 * cos - b.0 * sin);
            if (s > 0.0) == (t > 0.0) {
                continue;
            }
            let (p, q) = (a.0 * cos + a.1 * sin, b.0 * cos + b.1 * sin);
            let at = p + (q - p) * s / (s - t);
            if at > 0.0 {
                inner = inner.min(at);
                outer = outer.max(at);
            }
        }
        widest = widest.max(outer - inner);
    }
    widest
}

/// The radius of the centre of the front axle of `v`, a rigid vehicle, with its
/// inner side on `inner`.
fn with_its_inner_side_on(v: &Vehicle, inner: f64) -> f64 {
    (inner + v.units[0].width / 2.0).hypot(v.wheelbase())
}

/// The smaller radius of the table for `id`, that of full lock, and the widths
/// printed for it.
fn at_full_lock(id: &str) -> (f64, [f64; 4]) {
    TABLE
        .iter()
        .filter(|row| row.id == id)
        .map(|row| (row.radius, row.printed))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
}

/// With its radius read where `AT_THE_INNER_SIDE` says, each model sweeps the
/// widths of `TABLE`, and turns at full lock on the smaller one.
#[test]
fn each_model_sweeps_the_widths_of_the_table() {
    let mut failures = Vec::new();
    for row in &TABLE {
        let v = vehicle(row.id);
        let radius = if AT_THE_INNER_SIDE.contains(&row.id) {
            with_its_inner_side_on(&v, row.radius)
        } else {
            row.radius
        };
        if row.radius == at_full_lock(row.id).0 {
            let lock = v.min_front_axle_radius();
            assert!((lock - radius).abs() < 0.001, "{}: {lock:.4} m", row.id);
        }
        for (k, gon) in TURNS.into_iter().enumerate() {
            let swept = swept_width(&v, radius, gon);
            println!(
                "{}, {} m, {gon} gon: sweeps {swept:.4} m against {} m",
                row.id, row.radius, row.printed[k]
            );
            if (swept - row.model[k]).abs() > ROUNDING {
                failures.push(format!(
                    "{}, {} m, {gon} gon: {swept:.4} m",
                    row.id, row.radius
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The gaps between those widths and the printed ones are those of `NARROWER`
/// and `WIDER`, and no larger in any other turn.
#[test]
fn the_gaps_with_the_table_are_the_known_ones() {
    for d in &DESIGNS {
        // (Radius, turn, the model's width less the printed one).
        let mut gaps: Vec<(f64, f64, f64)> = Vec::new();
        for row in TABLE.iter().filter(|row| row.id == d.id) {
            for (k, gon) in TURNS.into_iter().enumerate() {
                if (row.id, row.radius, gon) != MISPRINT {
                    gaps.push((row.radius, gon, row.model[k] - row.printed[k]));
                }
            }
        }
        gaps.sort_by(|a, b| a.2.total_cmp(&b.2));
        let (least, most) = (gaps[0], gaps[gaps.len() - 1]);
        match NARROWER.iter().find(|g| g.0 == d.id) {
            Some(&(_, radius, gon, gap)) => {
                assert_eq!((least.0, least.1), (radius, gon), "{}", d.id);
                assert!((least.2 + gap).abs() < 1e-9, "{}: {:.3} m", d.id, least.2);
            }
            None => assert!(least.2 >= 0.0, "{}: {:.3} m", d.id, least.2),
        }
        let &(_, radius, gon, gap) = WIDER.iter().find(|g| g.0 == d.id).unwrap();
        assert_eq!((most.0, most.1), (radius, gon), "{}", d.id);
        assert!((most.2 - gap).abs() < 1e-9, "{}: {:.3} m", d.id, most.2);
    }
}

/// At full lock, the inner side of the car and of the truck runs on the printed
/// radius, or at most 1 mm outside it.
#[test]
fn the_inner_side_of_the_car_and_the_truck_is_on_the_radius() {
    for id in AT_THE_INNER_SIDE {
        let v = vehicle(id);
        let (printed, _) = at_full_lock(id);
        let inner = v.min_rear_axle_radius() - v.units[0].width / 2.0;
        println!("{id}: inner side on {inner:.5} m");
        assert!(
            (printed..printed + 0.001).contains(&inner),
            "{id}: {inner:.5} m"
        );
        let (_, swept) = steady_radii(&v, v.min_front_axle_radius());
        assert!((swept - inner).abs() < 0.001, "{id}: {swept:.5} m");
    }
}

/// The most that the car and the truck would sweep more than printed at full lock
/// with that radius at the centre of the front axle, as the other four, and the
/// least, in metres. It would also be a larger angle: 33,9° and 49,7°, and not
/// 25,9° and 33,3°.
const AT_THE_FRONT_AXLE: [(&str, f64, f64); 2] = [
    ("ua-hbn-automovil", 0.16, 0.31),
    ("ua-hbn-camion", 0.47, 0.64),
];

#[test]
fn read_at_the_front_axle_the_car_and_the_truck_would_sweep_more_than_printed() {
    for (id, least, most) in AT_THE_FRONT_AXLE {
        assert_over_the_table(id, at_full_lock(id).0, least, most);
    }
}

/// With the centre of its front axle on `radius`, `id` would sweep from `least`
/// to `most` metres more than the table prints for the turns of full lock.
fn assert_over_the_table(id: &str, radius: f64, least: f64, most: f64) {
    let (v, (_, widths)) = (vehicle(id), at_full_lock(id));
    let mut over: Vec<f64> = TURNS
        .into_iter()
        .zip(widths)
        .map(|(gon, printed)| swept_width(&v, radius, gon) - printed)
        .collect();
    println!("{id}: {over:.3?} m more than printed");
    over.sort_by(f64::total_cmp);
    assert!((over[0] - least).abs() < ROUNDING, "{id}: {over:?}");
    assert!((over[3] - most).abs() < ROUNDING, "{id}: {over:?}");
}

/// The least and the most that each vehicle would sweep more than printed at full
/// lock with that radius at the centre of its rear axle, in metres: Figure A.2
/// (p. 39) draws the path of its tractor there, without calling it Rп. In the
/// largest turn the car and the truck would come close to the table, but in the
/// other three they stray from it more than with the defined radius, and they
/// would turn with a larger angle, 29,2° and 37,3°. The other four would sweep up
/// to 0,98 m less.
const AT_THE_REAR_AXLE: [(&str, f64, f64); 6] = [
    ("ua-hbn-automovil", 0.0, 0.26),
    ("ua-hbn-camion", -0.12, 0.36),
    ("ua-hbn-bus-2-ejes", -0.76, 0.09),
    ("ua-hbn-bus-3-ejes", -0.74, -0.18),
    ("ua-hbn-camion-remolque-22", -0.49, -0.01),
    ("ua-hbn-camion-remolque-25", -0.98, 0.06),
];

#[test]
fn read_at_the_rear_axle_the_widths_stray_from_the_table() {
    for (id, least, most) in AT_THE_REAR_AXLE {
        let radius = at_full_lock(id).0.hypot(vehicle(id).wheelbase());
        assert_over_the_table(id, radius, least, most);
    }
}

/// What the other four would sweep in the turn of 200 gon with the radius that
/// the standard defines, the inner side of the whole vehicle on the smaller one,
/// in metres: 1,0 to 2,5 m less than the table prints.
const BY_THE_DEFINITION: [(&str, f64); 4] = [
    ("ua-hbn-bus-2-ejes", 5.87),
    ("ua-hbn-bus-3-ejes", 6.30),
    ("ua-hbn-camion-remolque-22", 6.08),
    ("ua-hbn-camion-remolque-25", 7.05),
];

/// How near the centre of the turn of 200 gon any side of `v` comes, in metres,
/// with the centre of its front axle on `radius`.
fn inner_radius(v: &Vehicle, radius: f64) -> f64 {
    let mut nearest = f64::INFINITY;
    for f in turn(v, radius, 200.0) {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let body = unit_outline(unit, pose);
            for (i, &(ax, ay)) in body.iter().enumerate() {
                let (bx, by) = body[(i + 1) % body.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let t = (-(ax * dx + ay * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                nearest = nearest.min((ax + t * dx).hypot(ay + t * dy));
            }
        }
    }
    nearest
}

#[test]
fn the_defined_radius_would_sweep_far_less_on_the_long_vehicles() {
    for (id, width) in BY_THE_DEFINITION {
        let (v, (radius, printed)) = (vehicle(id), at_full_lock(id));
        // The radius of the front axle that puts the inner side on it.
        let (mut low, mut high) = (radius, 40.0);
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if inner_radius(&v, middle) < radius {
                low = middle;
            } else {
                high = middle;
            }
        }
        let swept = swept_width(&v, high, 200.0);
        let less = printed[3] - swept;
        println!("{id}: sweeps {swept:.4} m, {less:.3} m less than printed");
        assert!((swept - width).abs() < ROUNDING, "{id}: {swept:.4} m");
        assert!((0.99..2.5).contains(&less), "{id}: {less:.3} m");
    }
}

/// Where the inner side of those four passes in the turn of 200 gon at full lock,
/// in metres from its centre: well inside the 10 and 11 m of the definition,
/// because the angle that sweeps the widths of the table is larger.
const INNER_SIDE: [(&str, f64); 4] = [
    ("ua-hbn-bus-2-ejes", 5.99),
    ("ua-hbn-bus-3-ejes", 6.51),
    ("ua-hbn-camion-remolque-22", 4.09),
    ("ua-hbn-camion-remolque-25", 2.23),
];

#[test]
fn the_long_vehicles_pass_inside_the_defined_radius() {
    for (id, expected) in INNER_SIDE {
        let inner = inner_radius(&vehicle(id), at_full_lock(id).0);
        println!("{id}: inner side at {inner:.4} m");
        assert!((inner - expected).abs() < ROUNDING, "{id}: {inner:.4} m");
    }
}

/// The most that those four would sweep more than printed if the turns of the
/// table were in degrees, as the edition of 2022 labels them, in metres. That of
/// 2016 left the unit blank.
const IN_DEGREES: f64 = 0.57;

/// In gon, all eight rows of the long vehicles come out closer to the table than
/// in degrees.
#[test]
fn the_turns_of_the_table_are_in_gon() {
    let mut most: f64 = 0.0;
    for row in TABLE.iter().filter(|r| !AT_THE_INNER_SIDE.contains(&r.id)) {
        let v = vehicle(row.id);
        let (mut in_gon, mut in_degrees) = (0.0, 0.0);
        for (k, turned) in TURNS.into_iter().enumerate() {
            if (row.id, row.radius, turned) == MISPRINT {
                continue;
            }
            let over = swept_width(&v, row.radius, turned / 0.9) - row.printed[k];
            most = most.max(over);
            in_degrees += over.powi(2);
            in_gon += (row.model[k] - row.printed[k]).powi(2);
        }
        println!(
            "{}, {} m: {in_gon:.3} in gon, {in_degrees:.3} in degrees",
            row.id, row.radius
        );
        assert!(in_gon < in_degrees, "{}, {} m", row.id, row.radius);
    }
    assert!((most - IN_DEGREES).abs() < ROUNDING, "{most:.4} m");
}

/// The most that the three-axle bus would sweep less than printed if it turned on
/// its drive axle, the first of its two rear ones, and not on their centre, in
/// metres: almost twice its gap in `NARROWER`.
const ON_THE_DRIVE_AXLE: f64 = 0.56;

#[test]
fn the_three_axle_bus_turns_on_the_centre_of_its_rear_axles() {
    let mut v = vehicle("ua-hbn-bus-3-ejes");
    v.units[0].rear_axle.position -= 0.65;
    v.units[0].rear_overhang += 0.65;
    let mut less: f64 = 0.0;
    for row in TABLE.iter().filter(|row| row.id == "ua-hbn-bus-3-ejes") {
        for (gon, printed) in TURNS.into_iter().zip(row.printed) {
            less = less.max(printed - swept_width(&v, row.radius, gon));
        }
    }
    println!("on its drive axle: up to {less:.4} m less than printed");
    assert!((less - ON_THE_DRIVE_AXLE).abs() < ROUNDING, "{less:.4} m");
}

/// The longest vehicle has the dimensions of the modular truck of Finland's guide
/// of intersections, one by one, and its angle at full lock.
#[test]
fn the_long_train_is_finlands_modular_truck() {
    let dimensions = |id: &str| {
        let v = vehicle(id);
        let last = v.units.len() - 1;
        let mut all = vec![
            v.units[0].front_overhang,
            v.wheelbase(),
            v.units[last].rear_overhang,
            v.max_steer,
        ];
        all.extend(v.units.iter().filter_map(|u| u.hitch_from_rear_axle));
        all.extend(v.units.iter().filter_map(|u| u.towed_from_hitch));
        all.extend(v.units.iter().map(|u| u.width));
        all
    };
    let ours = dimensions("ua-hbn-camion-remolque-25");
    let theirs = dimensions("fi-vayla-tren-modular");
    assert_eq!(ours.len(), theirs.len());
    for (a, b) in ours.iter().zip(&theirs) {
        assert!((a - b).abs() < 1e-6, "{ours:?} against {theirs:?}");
    }
}

/// The longest vehicle cannot hold the circle of its radius: it is that of a
/// short turn, like an intersection's. Every other vehicle holds its own.
#[test]
fn only_the_long_train_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        let long = d.id == "ua-hbn-camion-remolque-25";
        assert_eq!(steady.is_none(), long, "{}", d.id);
    }
}
