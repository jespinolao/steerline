//! Nigeria's design vehicles against the *Highway Manual* of its Federal Ministry
//! of Works, part 1, volume I, *Geometric Design* (2013): the dimensions of its
//! Table 3 (p. 2-11), the widths of its turning roadways (Table 30, p. 4-15), the
//! widening of its curves (Table 16, p. 3-27), the lane of its loop ramps (5.9.6,
//! p. 5-33) and the edges of its right turns (4.1.5, pp. 4-13 and 4-14). The
//! minimum turning radii of its Table 4 (p. 2-11) are checked in
//! tests/published_radius.rs, at the outer front wheel. The manual prints no
//! turning templates: what it gives are widths of pavement, with clearances that
//! it does not give apart, and radii of corners. None of them is for the bus.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, steady_radii, steady_rear_axles, vehicle};
use std::f64::consts::FRAC_PI_2;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_friction::Standard;
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// Table 3 prints no length: it is the sum of its dimensions, and the text gives
/// the 17 m of the WB-15 (p. 2-10). Nor does the manual give the height of any of
/// them: those here come from the documents that each file cites.
const DESIGNS: [Design; 4] = [
    Design {
        id: "ng-fmw-automovil",
        row: "Passenger car (P)",
        length: 4.8,
        widths: &[1.8],
        heights: &[1.99],
        axles: &[0.7, 3.8],
        hitches: &[],
    },
    Design {
        id: "ng-fmw-camion",
        row: "Single Unit (SU)",
        length: 9.1,
        widths: &[2.5],
        heights: &[4.1],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "ng-fmw-bus",
        row: "Single Unit Bus (BUS)",
        length: 12.3,
        widths: &[2.6],
        heights: &[3.95],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "ng-fmw-semirremolque",
        row: "Semi-Trailer (WB – 15)",
        length: 17.0,
        widths: &[2.5, 2.5],
        heights: &[4.3, 4.3],
        axles: &[0.9, 7.0, 16.4],
        hitches: &[7.0],
    },
];

/// Each name ends with «(FMW)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (FMW)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. The manual gives
/// neither the tail of the tractor nor the front of the semi-trailer: they go
/// 1,35 m behind its axle and 0,91 m ahead of its king pin, as on AASHTO's WB-12.
const BODIES: [&[f64]; 4] = [&[4.8], &[9.1], &[12.3], &[8.35, 10.91]];

/// Each body is as long as its row adds up to, and the two ends that the manual
/// does not give are those of the WB-12.
#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (u, length) in units.iter().zip(lengths) {
            assert!((u.length - length).abs() < MM, "{}: {} m", d.id, u.length);
        }
    }
    let (wb15, wb12) = (vehicle("ng-fmw-semirremolque"), vehicle("aashto-wb-12"));
    let ends = |v: &Vehicle| (v.units[0].rear_overhang, v.units[1].front_overhang);
    assert_eq!(ends(&wb15), ends(&wb12));
}

/// The two heights that the manual prints (p. 2-12), in metres, neither of them
/// that of a design vehicle: the 15th percentile of a passenger car, for the
/// sight distances, and the limit of the traffic regulations.
const LOW_CAR: f64 = 1.3;
const TRAFFIC_LIMIT: f64 = 3.353;

/// The limit of the federal regulations of 2018 on goods vehicles, with their
/// load, in metres. The trucks follow it; it does not apply to buses.
const GOODS_LIMIT: f64 = 4.5;

/// How far over the limit of the traffic regulations the bus is, in metres. The
/// 12 m coaches of Yutong's dealer there are 3,82 m high or more, and it takes the
/// height of the tallest one. The exception stays in sight here.
const BUS_OVER_THE_LIMIT: f64 = 0.597;

/// The car is higher than the one of the sight distances, the bus is over the
/// limit of the traffic regulations, and the trucks keep to that of 2018.
#[test]
fn the_heights_against_the_limits_of_the_country() {
    for d in &DESIGNS {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            assert_eq!(height.basis, Some(HeightBasis::Reference), "{}", d.id);
            let over = height.metres - TRAFFIC_LIMIT;
            match d.id {
                "ng-fmw-automovil" => assert!(over < 0.0 && height.metres > LOW_CAR),
                "ng-fmw-bus" => assert!((over - BUS_OVER_THE_LIMIT).abs() < 1e-9),
                _ => assert!(over > 0.0 && height.metres <= GOODS_LIMIT, "{}", d.id),
            }
        }
    }
}

/// How near the centre of its 180° turn at full lock the side of the
/// semi-trailer comes, in metres, and the widest angle at its king pin, in
/// degrees. The manual gives no limit to that angle.
const SEMI_TRAILER_IN_180: (f64, f64) = (1.27, 63.4);

/// The tractor-semitrailer cannot hold the circle of its radius: it is that of a
/// short turn, like an intersection's, and in a longer one the semi-trailer closes
/// in to the centre. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), d.id == "ng-fmw-semirremolque", "{}", d.id);
    }
    let t = minimum_turn("ng-fmw-semirremolque");
    println!("inner {:.4} m, {:.3}°", t.inner, t.articulation);
    assert!((t.inner - SEMI_TRAILER_IN_180.0).abs() < 0.0075);
    assert!((t.articulation - SEMI_TRAILER_IN_180.1).abs() < 0.075);
}

/// Outer and inner radius of the ring that `v` sweeps in a steady turn with its
/// first rear axle on `rear`: its farthest corner and its nearest side, or `None`
/// on a circle that its trailer cannot hold.
fn ring(v: &Vehicle, rear: f64) -> Option<(f64, f64)> {
    let axles = steady_rear_axles(v, rear)?;
    let (mut outer, mut inner) = (0.0_f64, f64::INFINITY);
    for (r, u) in axles.iter().zip(&v.units) {
        let half = u.width / 2.0;
        let ahead = u.rear_axle.position;
        outer = outer.max((r + half).hypot(ahead.max(u.length - ahead)));
        inner = inner.min(r - half);
    }
    Some((outer, inner))
}

/// The radius of the first rear axle of `v` in the steady turn whose inner side
/// passes on `edge`.
fn with_its_side_on(v: &Vehicle, edge: f64) -> f64 {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 400.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if ring(v, middle).is_some_and(|(_, inner)| inner >= edge) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// How wide `v` sweeps in a steady turn with the centre of its front axle on
/// `radius`.
fn swept_on(v: &Vehicle, radius: f64) -> f64 {
    let rear = (radius * radius - v.wheelbase() * v.wheelbase()).sqrt();
    let (outer, inner) = ring(v, rear).unwrap();
    outer - inner
}

const FOOT: f64 = 0.3048;

/// «Case 1» of Table 30 (p. 4-15), one lane with no room to pass a stalled
/// vehicle: the radius of the inner edge of the roadway, and its width for the P,
/// the SU and the WB-15, in metres. The table prints 13 and 12 for the P under
/// «In Meters»: they are feet, because the two lanes of its «Case 3» take 7,9 m at
/// most. It has no column for the bus.
const ROADWAYS: [(f64, [f64; 3]); 8] = [
    (15.0, [13.0 * FOOT, 3.5, 7.9]),
    (22.5, [13.0 * FOOT, 5.2, 6.7]),
    (30.0, [13.0 * FOOT, 4.9, 6.4]),
    (45.0, [12.0 * FOOT, 4.9, 5.8]),
    (60.0, [12.0 * FOOT, 4.9, 5.2]),
    (90.0, [12.0 * FOOT, 4.6, 5.2]),
    (120.0, [12.0 * FOOT, 4.6, 4.9]),
    (150.0, [12.0 * FOOT, 4.6, 4.9]),
];

/// What each one leaves free on those roadways with its inner side on the edge, in
/// metres. The first width of the SU is a misprint: 3,5 m, less than the 5,2 m of
/// the next curve, which is wider. The SU sweeps 0,46 m more.
const ROOM_ON_THE_ROADWAYS: [(&str, [f64; 8]); 3] = [
    (
        "ng-fmw-automovil",
        [1.74, 1.87, 1.94, 1.70, 1.74, 1.78, 1.80, 1.81],
    ),
    (
        "ng-fmw-camion",
        [-0.46, 1.66, 1.59, 1.84, 1.98, 1.81, 1.88, 1.93],
    ),
    (
        "ng-fmw-semirremolque",
        [1.69, 1.51, 1.80, 1.85, 1.60, 1.95, 1.84, 1.95],
    ),
];

/// Each vehicle fits the turning roadways of its column, but for the misprint.
#[test]
fn each_vehicle_fits_the_turning_roadways() {
    for (column, (id, rooms)) in ROOM_ON_THE_ROADWAYS.into_iter().enumerate() {
        let v = vehicle(id);
        for ((edge, widths), told) in ROADWAYS.into_iter().zip(rooms) {
            let (outer, inner) = ring(&v, with_its_side_on(&v, edge)).unwrap();
            let room = widths[column] - (outer - inner);
            println!(
                "{id}, {edge} m: sweeps {:.4} m, {room:.4} m free",
                outer - inner
            );
            assert!((inner - edge).abs() < 0.001, "{id}, {edge} m: {inner:.4}");
            assert!((room - told).abs() < 0.0075, "{id}, {edge} m: {room:.4}");
        }
    }
}

/// Table 16 (p. 3-27), «for WB-15 design vehicle»: the widening of a travelled way
/// of 7,2 m at 50 km/h, by the radius of the curve, in metres. The row that it
/// labels «200» between those of 2500 and 1500 m is that of 2000 m.
const WIDENING: [(f64, f64); 23] = [
    (70.0, 2.3),
    (80.0, 2.0),
    (90.0, 1.8),
    (100.0, 1.6),
    (110.0, 1.5),
    (120.0, 1.4),
    (130.0, 1.3),
    (140.0, 1.2),
    (150.0, 1.1),
    (200.0, 0.8),
    (250.0, 0.6),
    (300.0, 0.5),
    (400.0, 0.4),
    (500.0, 0.3),
    (600.0, 0.2),
    (700.0, 0.2),
    (800.0, 0.1),
    (900.0, 0.1),
    (1000.0, 0.1),
    (1500.0, 0.0),
    (2000.0, 0.0),
    (2500.0, 0.0),
    (3000.0, 0.0),
];

/// How much less than that widening two WB-15, one on each lane, take over their
/// own width at most, in metres, on 70 m; and how much more, on 1500 m. From
/// 600 m on the table prints 0,2 m or less, which may be disregarded (its note),
/// and what they take is up to that much more, but on 700 m.
const WIDENING_TO_SPARE: f64 = 0.34;
const WIDENING_SHORT: f64 = 0.09;

/// Up to 500 m of radius, two WB-15 take less than the widening of the table.
#[test]
fn two_semi_trailers_fit_the_widening_of_the_curves() {
    let v = vehicle("ng-fmw-semirremolque");
    let width = v.units[0].width;
    let (mut spare, mut short) = (0.0_f64, 0.0_f64);
    for (radius, printed) in WIDENING {
        let left = printed - 2.0 * (swept_on(&v, radius) - width);
        println!("{radius} m: {left:+.4} m of {printed} m left");
        if radius <= 500.0 {
            assert!(left > 0.0, "{radius} m: {left:.4} m");
        }
        spare = spare.max(left);
        short = short.max(-left);
    }
    assert!((spare - WIDENING_TO_SPARE).abs() < 0.005, "{spare:.4} m");
    assert!((short - WIDENING_SHORT).abs() < 0.005, "{short:.4} m");
}

/// The lane that «a semi-trailer would require» on a loop ramp of 50 m (5.9.6,
/// p. 5-33), and what the WB-15 leaves free on it, in metres. The manual does not
/// say how much of it is clearance.
const LOOP_RAMP: (f64, f64) = (50.0, 5.07);
const ROOM_ON_THE_LOOP: f64 = 1.19;

#[test]
fn the_semi_trailer_fits_the_lane_of_a_loop_ramp() {
    let (radius, lane) = LOOP_RAMP;
    let room = lane - swept_on(&vehicle("ng-fmw-semirremolque"), radius);
    println!("{room:.4} m free");
    assert!((room - ROOM_ON_THE_LOOP).abs() < 0.0075, "{room:.4} m");
}

/// The lanes between which the WB-15 turns right (p. 4-14), in metres.
const LANE: f64 = 3.65;

/// Right turns (4.1.5): the radius that the manual gives each vehicle, in metres,
/// put on the inner edge of the pavement; what its model leaves free on each side
/// with that edge, and the tightest edge with which it stays in its lanes. The
/// radius of the P is the least one «in all cases»; that of the SU, the one of
/// minor intersections (both, p. 4-13), and that of the WB-15 is approximate
/// (p. 4-14). The manual puts the last one on the inner edge, and does not say where
/// the other two go. Nor does it say the angle of the turn or, for the P and the SU,
/// the width of the lanes: a turn of 90° at full lock between the lanes of the WB-15
/// is an assumption here.
const RIGHT_TURNS: [(&str, f64, f64, f64); 3] = [
    ("ng-fmw-automovil", 10.0, 0.76, 1.27),
    ("ng-fmw-camion", 17.0, 0.18, 12.67),
    ("ng-fmw-semirremolque", 30.0, 0.20, 24.04),
];

type Points = Vec<(f64, f64)>;

/// The inner side of `v` and the outer corners of its units all along a right
/// turn of 90° at full lock, from the centre of the arc of its front axle.
fn right_turn(v: &Vehicle) -> (Points, Points) {
    let radius = v.min_front_axle_radius();
    let run = 45.0;
    let path = Path {
        start: Pose {
            x: -radius,
            y: -run,
            heading: FRAC_PI_2,
        },
        segments: vec![
            Segment::Straight { length: run },
            Segment::Arc {
                radius,
                sweep: -FRAC_PI_2,
            },
            Segment::Straight { length: run },
        ],
    };
    let (mut inner, mut outer) = (Vec::new(), Vec::new());
    for f in simulate(v, &path, 0.05) {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let half = unit.width / 2.0;
            let along = |n: u32| unit.length * f64::from(n) / 48.0 - unit.rear_overhang;
            inner.extend((0..=48).map(|n| pose.world_point(along(n), -half)));
            outer.extend([0, 48].map(|n| pose.world_point(along(n), half)));
        }
    }
    (inner, outer)
}

/// What a turn leaves free on each side between two lanes of `LANE` whose inner
/// edge is a curve of radius `edge` around (0, 0), where it leaves the same on both:
/// the turn moves along the diagonal of the corner.
fn room_between((inner, outer): &(Points, Points), edge: f64) -> f64 {
    let free = |shift: f64| {
        let to_the_edge = inner.iter().map(|&(x, y)| {
            let (x, y) = (x + shift, y - shift);
            if y <= 0.0 {
                -edge - x
            } else if x >= 0.0 {
                y - edge
            } else {
                x.hypot(y) - edge
            }
        });
        let to_the_lines = outer.iter().map(|&(x, y)| edge + LANE + shift + x.min(-y));
        (
            to_the_edge.fold(f64::INFINITY, f64::min),
            to_the_lines.fold(f64::INFINITY, f64::min),
        )
    };
    let (mut low, mut high) = (-60.0, 60.0);
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        let (to_the_edge, to_the_lines) = free(middle);
        if to_the_edge > to_the_lines {
            low = middle;
        } else {
            high = middle;
        }
    }
    let (to_the_edge, to_the_lines) = free(low);
    to_the_edge.min(to_the_lines)
}

/// Each vehicle turns right with the edge that the manual gives it, and with a
/// tighter one.
#[test]
fn each_vehicle_turns_right_with_the_edge_of_the_manual() {
    for (id, edge, room, tightest) in RIGHT_TURNS {
        let turn = right_turn(&vehicle(id));
        let left = room_between(&turn, edge);
        let (mut low, mut high) = (0.5, edge);
        for _ in 0..16 {
            let middle = (low + high) / 2.0;
            if room_between(&turn, middle) >= 0.0 {
                high = middle;
            } else {
                low = middle;
            }
        }
        println!("{id}: {left:.4} m on each side of {edge} m; fits from {high:.3} m");
        assert!((left - room).abs() < 0.0075, "{id}: {left:.4} m");
        assert!((high - tightest).abs() < 0.02, "{id}: from {high:.3} m");
    }
}

/// The simulation sweeps the rings that these tests compute, with the inner side
/// on an edge of 15 m, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_rings() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = with_its_side_on(&v, 15.0);
        let (outer, inner) = ring(&v, rear).unwrap();
        let (o, i) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: {i:.4} to {o:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}

/// Table 10 (pp. 3-12 and 3-13): the largest side friction by design speed, the
/// same with any superelevation.
const SIDE_FRICTION: [(f64, f64); 9] = [
    (50.0, 0.19),
    (60.0, 0.17),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.11),
    (120.0, 0.09),
    (130.0, 0.08),
];

/// The manual adopts the side friction of AASHTO (pp. 3-11 and 3-15), and prints
/// its values: Nigeria has no table of its own.
#[test]
fn the_side_friction_of_the_manual_is_that_of_aashto() {
    let aashto = Standard::Aashto.table();
    for row in SIDE_FRICTION {
        assert!(aashto.contains(&row), "{} km/h", row.0);
    }
    assert_eq!(aashto.last(), SIDE_FRICTION.last());
}
