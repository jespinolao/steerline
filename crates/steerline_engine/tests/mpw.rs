//! Liberia's design vehicles against the *Manual for Low Volume Roads*, part A, of
//! its Ministry of Public Works (MPW, 2019): the dimensions of its Table A.5.2
//! (p. 42), the widening of its curves (Table A.6.10, p. 64), its hairpin bends
//! (6.7.4, p. 66), its passing places (6.5.3, p. 56) and the smallest radii of its
//! curves (Table A.6.8, p. 63). Three rows of Table A.5.2 are vehicles of AASHTO,
//! rounded to the decimetre: the passenger car, the bus and the tractor with
//! semi-trailer. The library already has the first and the last, and of the three
//! only the bus is added, with the height of the buses that run in Liberia. The
//! manual draws none of its vehicles, and prints no other radius of their turns than
//! the one checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides, Design,
};
use common::{minimum_turn, steady_radii, vehicle};
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::side_view::straight_length;
use steerline_engine::vehicle::HeightBasis;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; and the drawn axles, from the front.
/// The bus takes the height of the buses that run in Liberia, and not the 3,2 m
/// that its row prints.
const DESIGNS: [Design; 2] = [
    Design {
        id: "lr-mpw-bus",
        row: "Single unit bus",
        length: 12.2,
        widths: &[2.4],
        heights: &[3.57],
        axles: &[2.1, 8.2],
        hitches: &[],
    },
    Design {
        id: "lr-mpw-camion",
        row: "Single unit truck (11 m long)",
        length: 11.0,
        widths: &[2.5],
        heights: &[3.8],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
];

/// Each name ends with «(MPW)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (MPW)");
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

/// The front overhang, the wheelbase and the rear overhang that Table A.5.2 prints
/// for each vehicle, in metres, in the order of `DESIGNS`.
const ROWS: [[f64; 3]; 2] = [[2.1, 6.1, 4.0], [1.5, 6.5, 3.0]];

#[test]
fn each_vehicle_keeps_its_printed_overhangs_and_wheelbase() {
    for (d, [front, wheelbase, rear]) in DESIGNS.iter().zip(ROWS) {
        let v = vehicle(d.id);
        let unit = &v.units[0];
        assert!(
            (front + wheelbase + rear - d.length).abs() < 1e-9,
            "{}",
            d.id
        );
        assert!((unit.front_overhang - front).abs() < 1e-9, "{}", d.id);
        assert!((v.wheelbase() - wheelbase).abs() < 1e-9, "{}", d.id);
        assert!((unit.rear_overhang - rear).abs() < 1e-9, "{}", d.id);
    }
}

/// The height that the table prints for each vehicle, in metres, in the order of
/// `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 2] = [3.2, 3.8];

/// The truck is as high as printed. The bus is higher, and says so: its row prints
/// the height of AASHTO's school bus.
#[test]
fn only_the_bus_is_higher_than_printed() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        let v = vehicle(d.id);
        let height = v.units[0].height.as_ref().unwrap();
        if d.id == "lr-mpw-bus" {
            assert!(height.metres > printed);
            assert_eq!(height.basis, Some(HeightBasis::Reference));
            let derived = height.derived.as_deref().unwrap_or_default();
            assert!(derived.starts_with("El manual imprime 3,2 m"), "{derived}");
        } else {
            assert_eq!(height.metres, printed, "{}", d.id);
            assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
        }
    }
}

/// The three rows of the table that are vehicles of AASHTO, each with the one of the
/// library that it rounds, as the manual prints them, in metres: front overhang,
/// distance from the first axle to the last, rear overhang, width, length and
/// minimum design turning radius.
const ROWS_OF_AASHTO: [(&str, [f64; 6]); 3] = [
    ("aashto-p", [0.9, 3.3, 1.5, 2.1, 5.8, 7.3]),
    ("aashto-s-bus-12", [2.1, 6.1, 4.0, 2.4, 12.2, 11.9]),
    ("aashto-wb-12", [0.9, 11.6, 1.4, 2.4, 13.9, 12.2]),
];

/// The largest gap between those figures and the vehicles of the library, in metres:
/// that of the wheelbase of the car, printed 3,3 m, and not 3,35.
const LARGEST_GAP: f64 = 0.05;

/// The manual does not say where it measures its radius. AASHTO measures its own at
/// the outer front wheel, and in these three rows it is the same radius, rounded:
/// so the radii of the table are read there.
#[test]
fn three_rows_of_the_table_are_vehicles_of_aashto() {
    let mut largest = 0.0_f64;
    for (id, printed) in ROWS_OF_AASHTO {
        let v = vehicle(id);
        let (first, last) = (&v.units[0], v.units.last().unwrap());
        let steer = first.steer_axle.as_ref().unwrap();
        let wheel = v.min_rear_axle_radius() + (steer.track + steer.tyre_width) / 2.0;
        let towed: f64 = v.units.iter().filter_map(|u| u.towed_from_hitch).sum();
        let model = [
            first.front_overhang,
            v.wheelbase() + towed,
            last.rear_overhang,
            first.width,
            straight_length(&v),
            wheel.hypot(v.wheelbase()),
        ];
        println!("{id}: {model:.3?} against {printed:?}");
        for (model, printed) in model.into_iter().zip(printed) {
            largest = largest.max((model - printed).abs());
        }
    }
    assert!((largest - LARGEST_GAP).abs() < 1e-6, "{largest} m");
}

/// The radii that AASHTO's plate prints for the 180° turn of its large school bus,
/// the S-BUS-12, in metres: the largest of the front corner and the smallest of the
/// inner side. `aashto-s-bus-12` quotes them, from the manual of Paraguay (2019,
/// Figura 3.1_118, p. 411).
const PLATE_OUTER: f64 = 12.86;
const PLATE_INNER: f64 = 7.71;

/// How far outside those two radii the front corner and the inner side of the bus
/// pass, in metres. Its row rounds that vehicle: it is 4 cm narrower, and its angle
/// comes out 0,35° smaller. It sweeps no less than the plate, only farther out.
/// Liberia's manual prints neither radius.
const OUTSIDE_THE_PLATE: (f64, f64) = (0.24, 0.14);

#[test]
fn the_bus_turns_outside_the_plate_of_the_vehicle_that_it_rounds() {
    let (bus, plate) = (vehicle("lr-mpw-bus"), vehicle("aashto-s-bus-12"));
    let smaller = (plate.max_steer - bus.max_steer).to_degrees();
    assert!((smaller - 0.35).abs() < 0.005, "{smaller:.4}°");
    let t = minimum_turn("lr-mpw-bus");
    println!("180°: {:.3} to {:.3} m", t.inner, t.outer);
    for (radius, printed, outside) in [
        (t.outer, PLATE_OUTER, OUTSIDE_THE_PLATE.0),
        (t.inner, PLATE_INNER, OUTSIDE_THE_PLATE.1),
    ] {
        let gap = radius - printed;
        assert!((gap - outside).abs() < 0.005, "{radius:.4} m");
    }
    assert!(t.outer - t.inner > PLATE_OUTER - PLATE_INNER);
}

/// Table A.6.10: how much wider a road with a single lane is made on a curve, by the
/// smallest radius of each of its bands, in metres, so that «the rear wheels of the
/// largest vehicles remain on the road» (6.6.3, p. 63).
const WIDENING: [(f64, f64); 2] = [(30.0, 1.0), (61.0, 0.6)];

/// The widening of the curves of less than 30 m, in metres, and the radius from which
/// it is enough for each vehicle, in the order of `DESIGNS`. A note of the table
/// sends the tightest ones to the hairpin bends.
const TIGHTEST_WIDENING: f64 = 1.5;
const ENOUGH_FROM: [f64; 2] = [13.15, 14.83];

/// With the centre of its front axle on the curve, the rear axle of each vehicle runs
/// nearer the centre by less than the widening.
#[test]
fn the_widening_of_the_curves_covers_what_the_vehicles_cut_in() {
    let cuts_in = |id: &str, radius: f64| {
        let v = vehicle(id);
        let (_, side) = steady_radii(&v, radius);
        radius - side - v.units[0].width / 2.0
    };
    for (d, from) in DESIGNS.iter().zip(ENOUGH_FROM) {
        for (radius, widening) in WIDENING {
            let model = cuts_in(d.id, radius);
            println!("{}, {radius} m: {model:.3} m of {widening} m", d.id);
            assert!(model < widening, "{}, {radius} m: {model:.4} m", d.id);
        }
        let model = cuts_in(d.id, from);
        assert!(
            (model - TIGHTEST_WIDENING).abs() < 0.002,
            "{}: {model:.4} m",
            d.id
        );
    }
}

/// A hairpin bend (6.7.4): the least radius of the centre line of the road and its
/// least width, in metres.
const HAIRPIN: (f64, f64) = (13.0, 8.0);

/// Both vehicles can hold that bend with the centre of their front axle on the centre
/// line of the road, and stay on it.
#[test]
fn the_vehicles_pass_a_hairpin_bend() {
    let (radius, half) = (HAIRPIN.0, HAIRPIN.1 / 2.0);
    for (d, tightest) in DESIGNS.iter().zip([10.89, 11.74]) {
        let v = vehicle(d.id);
        let own = v.min_front_axle_radius();
        assert!(
            (own - tightest).abs() < 0.005 && own < radius,
            "{}: {own:.4} m",
            d.id
        );
        let (corner, side) = steady_radii(&v, radius);
        println!("{}: {side:.3} to {corner:.3} m", d.id);
        assert!(side > radius - half && corner < radius + half, "{}", d.id);
    }
}

/// A passing place (6.5.3): its least trafficable width, and the least room between
/// the two vehicles that pass, in metres. It has room for two of 2,6 m.
const PASSING_PLACE: (f64, f64) = (6.3, 1.1);

#[test]
fn two_of_the_same_vehicle_fit_a_passing_place() {
    for d in &DESIGNS {
        let between = PASSING_PLACE.0 - 2.0 * vehicle(d.id).units[0].width;
        assert!(between >= PASSING_PLACE.1, "{}: {between:.2} m", d.id);
    }
}

/// Table A.6.8: the smallest radii of the curves of the paved roads: (speed, in km/h,
/// superelevation, radius, in metres).
const SMALLEST_RADII: [(f64, f64, f64); 6] = [
    (30.0, 0.03, 25.0),
    (40.0, 0.04, 50.0),
    (50.0, 0.05, 85.0),
    (60.0, 0.06, 125.0),
    (70.0, 0.07, 175.0),
    (80.0, 0.08, 230.0),
];

/// The manual prints no side friction, and the library has no table of Liberia. Those
/// radii come, to 3,4 m, out of AASHTO's, the one to choose on its paved roads.
#[test]
fn the_smallest_radii_of_the_paved_roads_come_out_of_aashto() {
    for (speed, slope, radius) in SMALLEST_RADII {
        let (f, beyond_the_table) = table_friction(Standard::Aashto, speed);
        assert!(!beyond_the_table, "{speed} km/h");
        let model = speed * speed / (127.0 * (slope + f));
        assert!((model - radius).abs() < 3.4, "{speed} km/h: {model:.1} m");
    }
}
