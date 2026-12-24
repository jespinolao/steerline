//! Malawi's design vehicles against the *Low Volume Roads Manual* of its Ministry
//! of Transport and Public Works and its Roads Authority (LVRM, volume 2, July
//! 2020): the dimensions of its two Tables 3-1 (pp. A 3-3 and B 3-6), the radii
//! of the wheel paths of its Table 3-2 (the same pages), the turning templates of
//! its Figures 3-1 and 3-2 (p. A 3-4), and what it says of the curves of its
//! roads: their widening (Table 6-9, p. A 6-11), the smallest hairpin bend (p. A
//! 6-13) and the turning roadway for a bus (p. B 8-14). The minimum turning radius
//! of each vehicle is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides, Design,
};
use std::f64::consts::FRAC_PI_2;

use common::{minimum_turn, steady_radii, vehicle};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; and the drawn axles, from the front.
/// The car takes the height of a real 4x4, and not the 1,2 m that its row prints,
/// and the 0,20 m that its row falls short of its length go ahead of its front
/// axle. The truck is as wide as in the first table, 2,6 m; the second gives 2,5.
const DESIGNS: [Design; 3] = [
    Design {
        id: "mw-lvrm-automovil",
        row: "Passenger car",
        length: 5.0,
        widths: &[1.8],
        heights: &[2.12],
        axles: &[0.9, 4.0],
        hitches: &[],
    },
    Design {
        id: "mw-lvrm-camion",
        row: "Single unit truck",
        length: 9.1,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "mw-lvrm-bus",
        row: "Single unit bus",
        length: 12.3,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
];

/// Each name ends with «(LVRM)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (LVRM)");
}

/// The side views draw the axles where the standard puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_standard() {
    assert_side_view_axles(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The front overhang, the wheelbase and the rear overhang that both Tables 3-1
/// print for each vehicle, in metres, in the order of `DESIGNS`.
const ROWS: [[f64; 3]; 3] = [[0.7, 3.1, 1.0], [1.2, 6.1, 1.8], [2.1, 7.6, 2.6]];

/// How far the row of the car falls short of its printed length, 5,0 m, in
/// metres. They go in its front overhang, where they widen the turn more than at
/// the rear; the wheelbase keeps the printed 3,1 m.
const MISSING_ON_THE_CAR: f64 = 0.20;

#[test]
fn each_vehicle_keeps_its_printed_overhangs_and_wheelbase() {
    for (d, [front, wheelbase, rear]) in DESIGNS.iter().zip(ROWS) {
        let v = vehicle(d.id);
        let unit = &v.units[0];
        let missing = d.length - (front + wheelbase + rear);
        let expected = match d.id {
            "mw-lvrm-automovil" => MISSING_ON_THE_CAR,
            _ => 0.0,
        };
        assert!((missing - expected).abs() < 1e-9, "{}: {missing} m", d.id);
        assert!(
            (unit.front_overhang - front - missing).abs() < 1e-9,
            "{}",
            d.id
        );
        assert!((v.wheelbase() - wheelbase).abs() < 1e-9, "{}", d.id);
        assert!((unit.rear_overhang - rear).abs() < 1e-9, "{}", d.id);
    }
}

/// The height that the first Table 3-1 prints for each vehicle, in metres, in the
/// order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 3] = [1.2, 4.3, 4.3];

/// The truck and the bus are as high as printed. The car, the only light vehicle
/// of the manual, takes the height of a 4x4 sold in Malawi, and says so.
#[test]
fn only_the_car_is_higher_than_printed() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        let v = vehicle(d.id);
        let height = v.units[0].height.as_ref().unwrap();
        if d.id == "mw-lvrm-automovil" {
            assert!(height.metres > printed);
            assert_eq!(height.basis, Some(HeightBasis::Reference));
            let derived = height.derived.as_deref().unwrap_or_default();
            assert!(derived.starts_with("El manual imprime 1,2 m"), "{derived}");
        } else {
            assert_eq!(height.metres, printed, "{}", d.id);
            assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
        }
    }
}

/// Table 3-2: the radii of the paths of the outer and of the inner wheel of each
/// vehicle, and how much farther than the outer one its note leaves clear for the
/// front overhang, in metres.
const WHEEL_PATHS: [(&str, f64, f64, f64); 3] = [
    ("mw-lvrm-automovil", 6.2, 4.4, 0.5),
    ("mw-lvrm-camion", 12.8, 8.64, 0.5),
    ("mw-lvrm-bus", 13.1, 7.8, 1.0),
];

/// How far outside the printed inner radius the inner side of the bus passes, in
/// metres: in a steady turn, and in a turn of 180°, which ends before the bus gets
/// there. With the wheels at the sides of the body, the two radii of its row are
/// not those of one angle, and the smaller angle, that of the outer wheel,
/// governs. The gaps stay in sight here.
const BUS_INNER_UNREACHED: f64 = 0.27;
const BUS_INNER_UNREACHED_IN_180: f64 = 0.35;

/// The same for the truck, whose two radii are those of one angle.
const TRUCK_INNER: f64 = 0.01;
const TRUCK_INNER_IN_180: f64 = 0.03;

/// The car passes inside its inner radius, though it turns on the 6,8 m of Table
/// 3-1, 0,60 m wider than Table 3-2. Those 4,4 m are also those of its template,
/// which draws a longer car.
const CAR_INNER: f64 = -0.15;
const CAR_INNER_IN_180: f64 = -0.14;

/// How far outside the clear space of the note the front corner of each passes at
/// full lock, in metres: on the car, by the radius it takes; on the truck and on
/// the bus, by their front overhangs, which ask for more than the note leaves.
const BEYOND_THE_CLEAR_SPACE: [f64; 3] = [0.55, 0.11, 0.32];

/// At full lock, each vehicle against its row of Table 3-2.
#[test]
fn at_full_lock_each_vehicle_keeps_its_gaps_to_the_wheel_paths() {
    let inner_gaps = [
        (CAR_INNER, CAR_INNER_IN_180),
        (TRUCK_INNER, TRUCK_INNER_IN_180),
        (BUS_INNER_UNREACHED, BUS_INNER_UNREACHED_IN_180),
    ];
    for (n, (id, wheel, inner, clear)) in WHEEL_PATHS.into_iter().enumerate() {
        let v = vehicle(id);
        let (corner, side) = steady_radii(&v, v.min_front_axle_radius());
        let t = minimum_turn(id);
        println!(
            "{id}: {side:.3} to {corner:.3} m, and in 180°, {:.3} to {:.3} m",
            t.inner, t.outer
        );
        for (radius, gap) in [(side, inner_gaps[n].0), (t.inner, inner_gaps[n].1)] {
            assert!((radius - inner - gap).abs() < 0.005, "{id}: {radius:.4} m");
        }
        let beyond = corner - wheel - clear;
        assert!(
            (beyond - BEYOND_THE_CLEAR_SPACE[n]).abs() < 0.005,
            "{id}: {beyond:.4} m"
        );
    }
}

/// How near the centre of a turn of 90° at full lock the inner side of the bus
/// passes, in metres. The manual prints no radius for so short a turn, which ends
/// long before the rear of the bus closes in.
const BUS_INNER_IN_90: f64 = 8.56;

#[test]
fn in_a_turn_of_90_degrees_the_bus_stays_farther_out() {
    let v = vehicle("mw-lvrm-bus");
    let (approach, radius) = (40.0, v.min_front_axle_radius());
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc {
                radius,
                sweep: FRAC_PI_2,
            },
            Segment::Straight { length: approach },
        ],
    };
    // The side is nearest at the rear axle.
    let half = v.units[0].width / 2.0;
    let nearest = simulate(&v, &path, 0.01)
        .iter()
        .filter(|f| f.s >= approach)
        .map(|f| {
            let (x, y) = f.units[0].world_point(0.0, half);
            x.hypot(y - radius)
        })
        .fold(f64::INFINITY, f64::min);
    println!("in 90°: {nearest:.3} m");
    assert!((nearest - BUS_INNER_IN_90).abs() < 0.005, "{nearest:.4} m");
}

/// `id` with its outer front wheel on `radius` at full lock.
fn turning_on(id: &str, radius: f64) -> Vehicle {
    let mut v = vehicle(id);
    let (l, half) = (v.wheelbase(), v.units[0].width / 2.0);
    v.max_steer = (l / ((radius * radius - l * l).sqrt() - half)).atan();
    v
}

/// The bus sweeps no less than its printed figures leave, 14,1 - 7,8 = 6,3 m, in a
/// steady turn, and 0,04 m less in one of 180°.
const BUS_SWEPT: (f64, f64) = (6.35, 6.26);

/// On the smaller radius that Table 3-1 gives it, 12,8 m, the bus would pass near
/// the printed figures: 0,10 m inside the inner one, and with its corner 0,05 m
/// outside the clear space of the note. The larger radius asks for the smaller
/// angle, which governs.
#[test]
fn on_the_radius_of_table_3_1_the_bus_would_reach_its_inner_path() {
    let t = minimum_turn("mw-lvrm-bus");
    let v = vehicle("mw-lvrm-bus");
    let (corner, side) = steady_radii(&v, v.min_front_axle_radius());
    assert!((corner - side - BUS_SWEPT.0).abs() < 0.005);
    assert!((t.outer - t.inner - BUS_SWEPT.1).abs() < 0.005);
    let tighter = turning_on("mw-lvrm-bus", 12.8);
    let (corner, side) = steady_radii(&tighter, tighter.min_front_axle_radius());
    println!("on 12,8 m: {side:.3} to {corner:.3} m");
    assert!((side - 7.70).abs() < 0.005, "{side:.4} m");
    assert!((corner - 14.15).abs() < 0.005, "{corner:.4} m");
    assert!(tighter.max_steer > v.max_steer);
}

/// Figures 3-1 and 3-2: the turning templates are not those of the vehicles of the
/// tables, but those of AASHTO's P and SU, 2,13 and 2,44 m wide, which the library
/// already has, and which give the radii of the templates to 2 cm: the largest gap
/// is the outer path of the P, 1,6 cm. (id, the radius of the centre of the front
/// axle, that of the outer path of the body and that of its inner one, in metres.)
const TEMPLATES: [(&str, f64, f64, f64); 2] = [
    ("aashto-p", 6.40, 7.77, 4.39),
    ("aashto-su-9", 11.58, 13.26, 8.64),
];

#[test]
fn the_templates_are_those_of_aashto() {
    for (id, centre, outer, inner) in TEMPLATES {
        let t = minimum_turn(id);
        println!(
            "{id}: {:.3}, {:.3} and {:.3} m",
            t.centreline, t.outer, t.inner
        );
        assert!((t.centreline - centre).abs() < 0.01, "{id}");
        assert!((t.outer - outer).abs() < 0.02, "{id}: {:.3} m", t.outer);
        assert!((t.inner - inner).abs() < 0.01, "{id}: {:.3} m", t.inner);
    }
}

/// Table 6-9: how much wider a road with a single lane is made on a curve, by the
/// radius of the curve, in metres, so that «the rear wheels of the largest vehicle
/// remain on the road» (6.3.13, p. A 6-10).
const WIDENING: [(f64, f64); 4] = [(20.0, 1.5), (30.0, 1.0), (40.0, 0.75), (60.0, 0.5)];

/// With the centre of its front axle on the curve, the rear axle of the bus runs
/// nearer the centre by the widening of the table, or by up to 2,2 cm less; the
/// truck asks for less.
#[test]
fn the_curves_are_widened_by_what_the_bus_cuts_in() {
    let cuts_in = |id: &str, radius: f64| {
        let v = vehicle(id);
        let (_, side) = steady_radii(&v, radius);
        radius - side - v.units[0].width / 2.0
    };
    for (radius, widening) in WIDENING {
        let bus = cuts_in("mw-lvrm-bus", radius);
        let truck = cuts_in("mw-lvrm-camion", radius);
        println!("{radius} m: {widening} m, the bus {bus:.3} m, the truck {truck:.3} m");
        assert!(
            (-0.022..=0.001).contains(&(bus - widening)),
            "{radius} m: {bus:.4}"
        );
        assert!(truck < bus);
    }
}

/// The smallest radius of the centre line of a hairpin bend (6.4.5), in metres:
/// the one that lets the design vehicles through.
const HAIRPIN: f64 = 13.0;

/// A turning roadway for a bus (8.4.3): its inner radius and its width, in metres.
const TURNING_ROADWAY: (f64, f64) = (25.0, 6.0);

/// Every vehicle can hold the smallest hairpin bend with the centre of its front
/// axle, and the bus fits the turning roadway made for it.
#[test]
fn the_vehicles_pass_where_the_manual_says_they_do() {
    for (d, expected) in DESIGNS.iter().zip([6.01, 11.67, 12.06]) {
        let radius = vehicle(d.id).min_front_axle_radius();
        assert!((radius - expected).abs() < 0.005, "{}: {radius:.4} m", d.id);
        assert!(radius < HAIRPIN, "{}", d.id);
    }
    let v = vehicle("mw-lvrm-bus");
    let (inner, width) = TURNING_ROADWAY;
    let rear = inner + v.units[0].width / 2.0;
    let (corner, side) = steady_radii(&v, rear.hypot(v.wheelbase()));
    println!("the bus: {side:.3} to {corner:.3} m");
    assert!((side - inner).abs() < 0.001, "{side:.4} m");
    assert!((corner - side - 4.255).abs() < 0.001 && corner - side < width);
}
