//! British Columbia's design vehicles against the *BC Supplement to TAC
//! Geometric Design Guide* of its Ministry of Transportation (April 2019): the
//! dimensions of its Figures 720.A, 720.B and 720.D to 720.G (pp. 720-4 to
//! 720-7) and the turns of its Table 720.C (p. 720-3). Their turning radii are
//! checked in tests/published_radius.rs, and the telescoping reach of the two
//! logging trucks, in tests/reach.rs.

mod common;

use std::f64::consts::PI;

use common::design::{
    assert_couplings, assert_side_view_axles, assert_wheels_at_the_sides, Design, MM,
};
use common::vehicle;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_view::straight_length;
use steerline_engine::Vehicle;

/// Each vehicle as the supplement gives it: `row`, its class; the overall
/// length; the width of each unit; the heights, which the supplement does not
/// give; the drawn axles and the king pins, couplings and log bunks, from the
/// front. The figures give one axle per group, at its centre: a pair is drawn
/// 1,22 m apart, but the WB-24's, whose last axle runs 0,7 m behind the
/// centre (p. 720-3).
const DESIGNS: [Design; 7] = [
    // The logs of the two logging trucks are a unit of their own, on two
    // bunks: the second is their trailer's, whose axles run under them.
    Design {
        id: "ca-bc-camion-maderero",
        row: "Tri-Axle Trailer Logging Truck (LG3)",
        length: 21.78,
        widths: &[2.6, 2.6, 2.6],
        heights: &[3.48, 4.15, 1.85],
        axles: &[1.10, 7.29, 8.51, 14.65, 18.69, 19.91],
        hitches: &[7.58, 17.93],
    },
    Design {
        id: "ca-bc-tracto-maderero",
        row: "Tractor Tandem Jeep / Pole Trailer (LG5)",
        length: 22.67,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[3.48, 1.85, 4.15, 1.85],
        axles: &[1.10, 6.39, 7.61, 12.66, 13.88, 20.21, 21.43],
        hitches: &[6.68, 10.02, 20.82],
    },
    Design {
        id: "ca-bc-semirremolque-wb15",
        row: "WB-15 Tractor Semi-Trailer (W15)",
        length: 19.55,
        widths: &[2.6, 2.6],
        heights: &[4.10, 4.12],
        axles: &[0.90, 5.79, 7.01, 16.79, 18.01],
        hitches: &[6.40],
    },
    Design {
        id: "ca-bc-semirremolque-wb24",
        row: "WB-24 (W24)",
        length: 34.70,
        widths: &[2.6, 2.6],
        heights: &[4.10, 4.15],
        axles: &[1.00, 6.99, 8.21, 24.5, 25.9],
        hitches: &[7.60],
    },
    Design {
        id: "ca-bc-doble-rmd31",
        row: "Rocky Mountain Double (RMD31)",
        length: 31.00,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.10, 4.12, 1.25, 4.12],
        axles: &[1.00, 5.39, 6.61, 17.89, 19.11, 22.4, 29.9],
        hitches: &[6.00, 20.3, 22.4],
    },
    Design {
        id: "ca-bc-doble-rmd32",
        row: "Rocky Mountain Double (RMD32)",
        length: 32.00,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.10, 4.12, 1.25, 4.12],
        axles: &[1.00, 5.39, 6.61, 17.89, 19.11, 22.4, 30.9],
        hitches: &[6.00, 20.3, 22.4],
    },
    Design {
        id: "ca-bc-doble-tpd41",
        row: "Turnpike Double (TPD41)",
        length: 40.97,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.10, 4.12, 1.25, 4.12],
        axles: &[1.32, 6.91, 8.13, 19.41, 20.63, 25.17, 26.39, 37.67, 38.89],
        hitches: &[7.52, 22.71, 25.78],
    },
];

/// The figure of each vehicle, as its sources quote it: the titles of the last
/// four also name the program that drew them.
const FIGURES: [&str; 7] = [
    "Figure 720.A «LLT Design Vehicle",
    "Figure 720.A «LLT Design Vehicle",
    "Figure 720.B «WB-15 (BC) Design Vehicle»",
    "Figure 720.D «W24 … Design Vehicle Schematic»",
    "Figure 720.E «RMD31 … Design Vehicle Schematic»",
    "Figure 720.F «RMD32 … Design Vehicle Schematic»",
    "Figure 720.G «TPD41 … Design Vehicle Schematic»",
];

/// Each name ends with «(BC MoTI)», a source quotes the figure of each
/// vehicle, and each keeps its length and widths, and its heights.
#[test]
fn the_design_vehicles_keep_the_supplements_figures() {
    for (d, figure) in DESIGNS.iter().zip(FIGURES) {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(" (BC MoTI)"), "{}: {}", d.id, v.name);
        assert_eq!(v.class, d.row, "{}", d.id);
        assert!(
            v.sources.iter().any(|s| s.locator.contains(figure)),
            "{}: no source quotes «{figure}»",
            d.id
        );
        assert!((straight_length(&v) - d.length).abs() < MM, "{}", d.id);
        let widths: Vec<f64> = v.units.iter().map(|u| u.width).collect();
        assert_eq!(widths, d.widths, "{}", d.id);
        let heights: Vec<f64> = v
            .units
            .iter()
            .map(|u| u.height.as_ref().unwrap().metres)
            .collect();
        assert_eq!(heights, d.heights, "{}", d.id);
    }
}

/// The side views draw the axles where the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its figure puts its king pin, its coupling or
/// the bunk its logs rest on.
#[test]
fn the_couplings_are_where_the_figures_put_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// How near the centre of a left turn of `degrees`, with the centre of the
/// front axle on `radius`, the inner wheel of the last axle passes, in metres.
fn nearest(v: &Vehicle, radius: f64, degrees: f64) -> f64 {
    let approach = 60.0;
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
                sweep: degrees.to_radians(),
            },
            Segment::Straight { length: 60.0 },
        ],
    };
    let last = v.units.len() - 1;
    let axle = &v.units[last].rear_axle;
    let half = (axle.track + axle.tyre_width) / 2.0;
    simulate(v, &path, 0.02)
        .iter()
        .filter(|f| f.s >= approach)
        .map(|f| {
            let (x, y) = f.units[last].world_point(0.0, half);
            x.hypot(y - radius)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The smallest radii of Table 720.C, in metres, at the centre of the front
/// axle, for a 90° and for a 180° turn.
const TURNS: [(&str, f64, f64); 4] = [
    ("ca-bc-semirremolque-wb24", 13.0, 16.8),
    ("ca-bc-doble-rmd31", 11.9, 14.9),
    ("ca-bc-doble-rmd32", 11.9, 14.9),
    ("ca-bc-doble-tpd41", 13.4, 17.1),
];

/// How much larger the angle of the first radius is than that of the second, in
/// degrees, in the order of `TURNS`: the library takes the larger one, and a turn of
/// 180° is to be driven on the second radius. The gap stays in sight here.
const LARGER_THAN_FOR_180: [f64; 4] = [7.38, 5.24, 5.24, 6.30];

/// The smaller radius, that of the 90° turn, is the stop of their wheels.
#[test]
fn the_centre_of_the_front_axle_turns_on_the_radius_of_the_table() {
    for ((id, centre, for_180), larger) in TURNS.into_iter().zip(LARGER_THAN_FOR_180) {
        let v = vehicle(id);
        let model = v.min_front_axle_radius();
        println!("{id}: {model:.3} m against {centre} m");
        assert!((model - centre).abs() < 0.001, "{id}: {model:.3}");
        let more = (v.max_steer - (v.wheelbase() / for_180).asin()).to_degrees();
        assert!((more - larger).abs() < 0.0075, "{id}: {more:.3}° more");
    }
}

/// «It is recommended that the minimum turn radius results in about 3 m of
/// distance between the centre point of the turn and the inside rear-most
/// trailer axle assembly» (p. 720-3): on the radii of the table, the inner
/// wheel of the last axle passes 3 to 4 m from the centre, in both turns.
#[test]
fn the_last_axle_passes_about_three_metres_from_the_centre() {
    for (id, quarter, half) in TURNS {
        let v = vehicle(id);
        for (radius, degrees) in [(quarter, 90.0), (half, 180.0)] {
            let near = nearest(&v, radius, degrees);
            println!("{id}: {near:.2} m in {degrees}° on {radius} m");
            assert!((3.0..=4.0).contains(&near), "{id}: {near:.2} m");
        }
    }
}

/// In the steady turn on 13,60 m, the rear bunk of the LG3 runs on the circle
/// that its geometry gives. Its reach is hitched 2,76 m behind the truck's rear
/// axles and stretches until its two bunks, the truck's 0,32 m ahead of those
/// axles and the trailer's 1,37 m ahead of its pair, are 10,35 m apart; the
/// pair runs 4,65 m behind the axle that the reach guides.
#[test]
fn the_rear_bunk_of_the_lg3_runs_on_the_circle_of_its_geometry() {
    let v = vehicle("ca-bc-camion-maderero");
    let truck = v.min_rear_axle_radius();
    // With a reach of `reach` metres from its hitch to the axle it guides: the
    // circle of the rear bunk, and how far that bunk is from the truck's.
    let with = |reach: f64| {
        let front = (truck.hypot(2.76).powi(2) - reach * reach).sqrt();
        let rear = (front * front - 4.65 * 4.65).sqrt();
        let (bunk, ahead) = (rear.hypot(1.37), truck.hypot(0.32));
        let behind = |metres: f64, radius: f64| (metres / radius).atan();
        let angle =
            behind(0.32, truck) + behind(2.76, truck) + behind(reach, front) + behind(4.65, rear)
                - behind(1.37, rear);
        let apart = ahead * ahead + bunk * bunk - 2.0 * ahead * bunk * angle.cos();
        (bunk, apart.sqrt())
    };
    let (mut short, mut long) = (3.0, 7.0);
    for _ in 0..60 {
        let reach = (short + long) / 2.0;
        if with(reach).1 < 10.35 {
            short = reach;
        } else {
            long = reach;
        }
    }
    let (circle, apart) = with(short);
    assert!((apart - 10.35).abs() < 1e-9, "{apart}");
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 8.0 * PI,
        }],
    };
    let frames = simulate(&v, &path, 0.02);
    let (x, y) = frames.last().unwrap().units[1].axle;
    let model = x.hypot(y - radius);
    println!("rear bunk {model:.4} m against {circle:.4} m");
    assert!((model - circle).abs() < 0.001, "{model} / {circle}");
}
