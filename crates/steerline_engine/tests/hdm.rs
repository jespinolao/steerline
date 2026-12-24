//! California's design vehicles against the *Highway Design Manual* (HDM) of
//! Caltrans, its department of transportation (7th edition, chapters 400 and 500
//! of September 2023): the dimensions of the vehicle diagrams of Figures 404.5A to
//! 404.5G (pp. 400-19 to 400-25) and the turns of their templates, drawn to scale,
//! whose radius is that of the outer front wheel where the curve begins; and the
//! lane widths of the ramps for trucks (Table 504.3, p. 500-17). The «Steering Lock
//! Angle» is also in tests/published_radius.rs, and the time from lock to lock, in
//! tests/lock_to_lock.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn_of, steady_rear_axles, vehicle};
use std::f64::consts::{FRAC_PI_2, PI};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The manual gives no heights: they are those of vehicles sold or used in
/// California (docs/alturas-vehiculos.md). It draws the axles of each tandem and
/// dimensions their centre: those of the tractors and of the two rigid buses
/// are read to scale on its plans, 4,2 ft apart, and those of the semi-trailers
/// stand 4 ft apart, twice the 2 ft between the centre and the last axle.
const DESIGNS: [Design; 5] = [
    Design {
        id: "us-ca-hdm-semirremolque-staa",
        row: "STAA Design Vehicle",
        length: 21.946,
        widths: &[2.591, 2.591],
        heights: &[4.1, 4.12],
        axles: &[1.219, 7.589, 8.869, 20.116, 21.336],
        hitches: &[8.229],
    },
    Design {
        id: "us-ca-hdm-semirremolque-legal",
        row: "California Legal Design Vehicle",
        length: 19.812,
        widths: &[2.591, 2.591],
        heights: &[4.1, 4.12],
        axles: &[0.914, 6.37, 7.65, 17.982, 19.202],
        hitches: &[7.01],
    },
    Design {
        id: "us-ca-hdm-bus-12",
        row: "40-Foot Bus Design Vehicle",
        length: 12.192,
        widths: &[2.591],
        heights: &[3.56],
        axles: &[2.134, 9.114, 10.394],
        hitches: &[],
    },
    Design {
        id: "us-ca-hdm-bus-14",
        row: "45-Foot Bus & Motorhome Design Vehicle",
        length: 13.716,
        widths: &[2.591],
        heights: &[4.07],
        axles: &[1.893, 9.94, 11.22],
        hitches: &[],
    },
    Design {
        id: "us-ca-hdm-bus-articulado",
        row: "60-Foot Articulated Bus Design Vehicle",
        length: 18.288,
        widths: &[2.591, 2.591],
        heights: &[3.42, 3.42],
        axles: &[2.621, 9.327, 15.24],
        hitches: &[11.217],
    },
];

/// Each name ends with «(HDM)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (HDM)");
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

/// A foot, in metres.
const FOOT: f64 = 0.3048;

/// Half the 8,5 ft that every axle measures «from outside face of tires» (Index
/// 404.5, p. 400-18): from the centre of the front axle to the outer face of the
/// outer front tyre, in feet.
const HALF_TRACK: f64 = 4.25;

const STAA: &str = "us-ca-hdm-semirremolque-staa";
const LEGAL: &str = "us-ca-hdm-semirremolque-legal";
const BUS_40: &str = "us-ca-hdm-bus-12";
const BUS_45: &str = "us-ca-hdm-bus-14";
const ARTICULATED: &str = "us-ca-hdm-bus-articulado";

/// The length of each body, in feet, in the order of `DESIGNS`: the bus, the
/// semi-trailers and the two bodies of the articulated bus, as their figures
/// print them, and the tractors, as printed up to the centre of their tandem.
const BODIES: [&[f64]; 5] = [
    &[27.0, 48.0],
    &[23.0, 45.0],
    &[40.0],
    &[45.0],
    &[34.8, 21.2],
];

/// The tail of the tractors behind the centre of their tandem, in metres, which
/// the figures do not dimension: that of AASHTO's WB-19 and WB-20.
const TAIL: f64 = 1.35;

/// Each body is as long as its figure prints it, to the millimetre.
#[test]
fn each_body_keeps_its_printed_length() {
    for (d, printed) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), printed.len(), "{}", d.id);
        for (n, (u, feet)) in units.iter().zip(printed).enumerate() {
            let tractor = n == 0 && [STAA, LEGAL].contains(&d.id);
            let tail = if tractor { TAIL } else { 0.0 };
            let gap = u.length - tail - feet * FOOT;
            assert!(gap.abs() < 0.001, "{}: {} m", d.id, u.length);
        }
    }
}

/// A turning template: its printed radius, in feet, and, read to scale on its
/// image, in metres, in the turn of 180°, the smallest radius of the outer face
/// of the outer front tyre, the smallest of the inner side of the body and the
/// largest of its outer front corner; and the widest that the body sweeps, along
/// the radius, in the turns of 90° and 180°.
struct Template {
    figure: &'static str,
    id: &'static str,
    radius: f64,
    tyre: f64,
    inner: f64,
    corner: f64,
    swept: [f64; 2],
}

const TEMPLATES: [Template; 7] = [
    Template {
        figure: "404.5A",
        id: STAA,
        radius: 56.16,
        tyre: 16.99,
        inner: 7.02,
        corner: 17.53,
        swept: [8.34, 10.5],
    },
    Template {
        figure: "404.5B",
        id: STAA,
        radius: 67.0,
        tyre: 20.33,
        inner: 11.77,
        corner: 20.79,
        swept: [7.72, 9.02],
    },
    Template {
        figure: "404.5C",
        id: LEGAL,
        radius: 49.4,
        tyre: 14.94,
        inner: 5.24,
        corner: 15.34,
        swept: [7.88, 10.1],
    },
    Template {
        figure: "404.5D",
        id: LEGAL,
        radius: 60.0,
        tyre: 18.22,
        inner: 9.98,
        corner: 18.55,
        swept: [7.28, 8.56],
    },
    Template {
        figure: "404.5E",
        id: BUS_40,
        radius: 42.4,
        tyre: 12.65,
        inner: 7.58,
        corner: 14.02,
        swept: [5.84, 6.43],
    },
    Template {
        figure: "404.5F",
        id: BUS_45,
        radius: 45.1,
        tyre: 13.43,
        inner: 7.8,
        corner: 14.71,
        swept: [6.16, 6.91],
    },
    Template {
        figure: "404.5G",
        id: ARTICULATED,
        radius: 39.8,
        tyre: 11.89,
        inner: 6.51,
        corner: 13.54,
        swept: [6.27, 7.01],
    },
];

/// How far from its template a model may run, in metres: half a pixel. The
/// templates are images of 7 to 8 cm a pixel. The farthest, 3,4 cm, is the width
/// that the articulated bus sweeps in the turn of 180°.
const READING: f64 = 0.035;

/// The template at full lock, the smallest one, of the vehicle `id`.
fn smallest(id: &str) -> &'static Template {
    TEMPLATES.iter().find(|t| t.id == id).unwrap()
}

/// The vehicle of a template, with the angle of its radius: that of full lock
/// on the smallest one of each vehicle, and less on the wider ones of the two
/// tractor-semitrailers.
fn on_template(t: &Template) -> Vehicle {
    let mut v = vehicle(t.id);
    let steer = (v.wheelbase() / ((t.radius - HALF_TRACK) * FOOT)).asin();
    v.max_steer = v.max_steer.min(steer);
    v
}

/// From the centre of the front axle of `v` to the outer face of its outer
/// front tyre, in metres.
fn half_track(v: &Vehicle) -> f64 {
    let axle = v.units[0].steer_axle.as_ref().unwrap();
    (axle.track + axle.tyre_width) / 2.0
}

/// A left turn of `angle` at full lock, between two straights; centre (0,
/// `v.min_front_axle_radius()`), after 40 m.
fn turn(v: &Vehicle, angle: f64) -> Path {
    Path {
        start: Pose {
            x: -40.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: 40.0 },
            Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: angle,
            },
            Segment::Straight { length: 50.0 },
        ],
    }
}

/// The widest that the body of `v` sweeps in a turn of `angle` at full lock,
/// measured along the radius, as Index 62.4(22) (p. 60-7) defines the swept width:
/// on each radius of the turn, one every half degree, from the nearest point that
/// the bodies cover to the farthest.
fn widest_swept(v: &Vehicle, angle: f64) -> f64 {
    let radius = v.min_front_axle_radius();
    let rays: Vec<(f64, f64)> = (0..=(2.0 * angle.to_degrees()).round() as u32)
        .map(|k| (f64::from(k) / 2.0).to_radians().sin_cos())
        .collect();
    let mut reach = vec![(f64::INFINITY, 0.0_f64); rays.len()];
    for f in simulate(v, &turn(v, angle), 0.01) {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(unit, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                let (bx, by) = corners[(i + 1) % corners.len()];
                let ((ax, ay), (bx, by)) = ((ax, ay - radius), (bx, by - radius));
                for (&(sin, cos), (near, far)) in rays.iter().zip(&mut reach) {
                    // How far each end of the side is from the line of the ray.
                    let (a, b) = (ax * cos + ay * sin, bx * cos + by * sin);
                    if (a > 0.0) == (b > 0.0) {
                        continue;
                    }
                    let t = a / (a - b);
                    let along = (ax + t * (bx - ax)) * sin - (ay + t * (by - ay)) * cos;
                    if along > 0.0 {
                        *near = near.min(along);
                        *far = far.max(along);
                    }
                }
            }
        }
    }
    reach
        .into_iter()
        .map(|(near, far)| far - near)
        .fold(0.0, f64::max)
}

/// The radius of the outer face of the outer front tyre of `v` along a turn of
/// `angle` at full lock, from where the curve begins to where it ends.
fn outer_front_tyre(v: &Vehicle, angle: f64) -> Vec<f64> {
    let radius = v.min_front_axle_radius();
    let (from, to) = (40.0 - 1e-6, 40.0 + radius * angle + 1e-6);
    simulate(v, &turn(v, angle), 0.01)
        .iter()
        .filter(|f| (from..to).contains(&f.s))
        .map(|f| f.units[0].world_point(v.wheelbase(), -half_track(v)))
        .map(|(x, y)| x.hypot(y - radius))
        .collect()
}

/// Where the curve begins the vehicle is still straight and its front axle
/// points to the centre: there the outer face of the outer front tyre is on the
/// printed radius, with up to 1 mm outside. Then the wheel closes in, and once it
/// holds its lock it runs from 0,12 to 0,34 m inside that radius.
#[test]
fn the_outer_front_wheel_begins_the_curve_on_the_printed_radius() {
    for (id, closes_in) in [
        (STAA, 0.124),
        (LEGAL, 0.123),
        (BUS_40, 0.288),
        (BUS_45, 0.337),
        (ARTICULATED, 0.251),
    ] {
        let printed = smallest(id).radius * FOOT;
        // Two whole circles: the wheels have long held their lock at the end.
        let radii = outer_front_tyre(&vehicle(id), 4.0 * PI);
        let outside = radii[0] - printed;
        assert!((0.0..0.001).contains(&outside), "{id}: {outside:.4} m");
        let inside = printed - radii.last().unwrap();
        assert!((inside - closes_in).abs() < 0.001, "{id}: {inside:.4} m");
    }
}

/// The two figures that each template prints are those of one turn: within the
/// decimals of both, asin(L / (R − 4,25 ft)) is the «Steering Lock Angle». The
/// radius asks for the smaller of the two, by up to 0,07°.
#[test]
fn the_printed_radius_and_the_printed_angle_are_one_turn() {
    for (id, degrees, half_digit) in [
        (STAA, 26.3, 0.005),
        (LEGAL, 26.3, 0.05),
        (BUS_40, 41.0, 0.05),
        (BUS_45, 44.3, 0.05),
        (ARTICULATED, 38.3, 0.05),
    ] {
        let v = vehicle(id);
        let of = |radius: f64| {
            let sine = v.wheelbase() / ((radius - HALF_TRACK) * FOOT);
            sine.asin().to_degrees()
        };
        let radius = smallest(id).radius;
        let (least, most) = (of(radius + half_digit), of(radius - half_digit));
        assert!(
            least < degrees + 0.05 && degrees - 0.05 < most,
            "{id}: {least:.3}° to {most:.3}°"
        );
        let short = degrees - v.max_steer.to_degrees();
        assert!((0.0..0.07).contains(&short), "{id}: {short:.4}°");
    }
}

/// Each model runs on the curves of its templates: the outer front tyre, the
/// inner side and the outer front corner of the body, and the widths it sweeps.
#[test]
fn each_model_runs_on_its_templates() {
    let mut failures = Vec::new();
    for t in &TEMPLATES {
        let v = on_template(t);
        let tyre = outer_front_tyre(&v, PI)
            .into_iter()
            .fold(f64::MAX, f64::min);
        let half_circle = minimum_turn_of(&v);
        let [quarter, half] = [FRAC_PI_2, PI].map(|angle| widest_swept(&v, angle));
        for (what, model, drawn) in [
            ("outer front tyre", tyre, t.tyre),
            ("inner side", half_circle.inner, t.inner),
            ("front corner", half_circle.outer, t.corner),
            ("swept in 90°", quarter, t.swept[0]),
            ("swept in 180°", half, t.swept[1]),
        ] {
            println!("{}, {what}: {model:.3} m against {drawn} m", t.figure);
            if (model - drawn).abs() > READING {
                failures.push(format!("{}, {what}: {model:.3}, not {drawn} m", t.figure));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The STAA Design Vehicle sweeps the widths of the six turns of Figure 404.5A,
/// from 30° to 180°, read as the others, in metres.
#[test]
fn the_staa_sweeps_the_widths_of_its_six_turns() {
    let v = vehicle(STAA);
    for (degrees, drawn) in [
        (30.0_f64, 5.24),
        (60.0, 7.05),
        (90.0, 8.34),
        (120.0, 9.28),
        (150.0, 9.98),
        (180.0, 10.50),
    ] {
        let model = widest_swept(&v, degrees.to_radians());
        println!("{degrees}°: {model:.3} m against {drawn} m");
        assert!((model - drawn).abs() <= READING, "{degrees}°: {model:.3} m");
    }
}

/// Table 504.3 «Ramp Widening for Trucks» (p. 500-17): the smallest radius of
/// each row, along the outer edge of the lane, and the width of that lane, in feet;
/// and the room that the tyres of the STAA Design Vehicle leave in it, in metres.
/// The first row, «<150», has no smallest radius and is left out; the last one
/// starts just past 350 ft.
const RAMPS: [(f64, f64, f64); 6] = [
    (150.0, 17.0, 0.23),
    (180.0, 16.0, 0.35),
    (210.0, 15.0, 0.33),
    (250.0, 14.0, 0.30),
    (300.0, 13.0, 0.23),
    (350.0, 12.0, 0.09),
];

/// The table widens the lane «to accommodate large truck wheel paths» (Index
/// 504.3(1)(b), p. 500-16): with the outer front tyre along the edge, the tyres of
/// the two tractor-semitrailers stay inside the lane of each of those rows, and
/// the California Legal one leaves more room.
#[test]
fn the_ramp_lanes_hold_the_tyres_of_the_two_tractor_semitrailers() {
    for (radius, lane, expected) in RAMPS {
        let edge = radius * FOOT;
        let [staa, legal] = [STAA, LEGAL].map(|id| {
            let v = vehicle(id);
            let rear = (edge.powi(2) - v.wheelbase().powi(2)).sqrt() - half_track(&v);
            let last = *steady_rear_axles(&v, rear).unwrap().last().unwrap();
            let axle = &v.units[1].rear_axle;
            let tyres = edge - (last - (axle.track + axle.tyre_width) / 2.0);
            lane * FOOT - tyres
        });
        println!("{radius} ft: {staa:.3} and {legal:.3} m free");
        assert!((staa - expected).abs() < 0.006, "{radius} ft: {staa:.3} m");
        assert!(legal > staa, "{radius} ft: {legal:.3} m");
    }
}

/// The file takes the «Articulating Angle» of each figure, «the maximum angle
/// between the tractor and semitrailer» (Index 404.5(7), p. 400-26), and every
/// joint can hold the circle of full lock without reaching it. The California
/// Legal one comes within 0,2° of its 70°.
#[test]
fn each_joint_holds_its_circle_within_the_printed_articulating_angle() {
    for (id, printed, held) in [
        (STAA, 70.0, 61.77),
        (LEGAL, 70.0, 69.84),
        (ARTICULATED, 50.0, 40.00),
    ] {
        let v = vehicle(id);
        let limit = v.max_articulation.unwrap().to_degrees();
        assert!((0.0..1e-4).contains(&(printed - limit)), "{id}: {limit}°");
        let rear = v.min_rear_axle_radius();
        let hitch = v.units[0].hitch_from_rear_axle.unwrap();
        let towed = v.units[1].towed_from_hitch.unwrap();
        let steady = hitch.atan2(rear) + (towed / rear.hypot(hitch)).asin();
        let steady = steady.to_degrees();
        assert!((steady - held).abs() < 0.01, "{id}: {steady:.3}°");
        let reached = minimum_turn_of(&v).articulation;
        assert!(reached <= steady && steady < limit, "{id}: {reached:.2}°");
    }
    for id in [BUS_40, BUS_45] {
        assert_eq!(vehicle(id).max_articulation, None, "{id}");
    }
}

/// The manual takes its 40-foot bus and its articulated bus from AASHTO (pp.
/// 400-17 and 400-18): they are the library's CITY-BUS and A-BUS, whose metric
/// table rounds to the centimetre, on a larger turning radius.
#[test]
fn the_two_buses_from_aashto_keep_its_dimensions() {
    for (id, aashto) in [(BUS_40, "aashto-city-bus"), (ARTICULATED, "aashto-a-bus")] {
        let (v, other) = (vehicle(id), vehicle(aashto));
        assert_eq!(v.units.len(), other.units.len());
        for (a, b) in v.units.iter().zip(&other.units) {
            for (x, y) in [
                (a.length, b.length),
                (a.width, b.width),
                (a.front_overhang, b.front_overhang),
                (a.rear_overhang, b.rear_overhang),
                (a.rear_axle.position, b.rear_axle.position),
                (
                    a.hitch_from_rear_axle.unwrap_or(0.0),
                    b.hitch_from_rear_axle.unwrap_or(0.0),
                ),
            ] {
                assert!((x - y).abs() < 0.005, "{id}: {x} against {y} m");
            }
        }
        assert!(v.max_steer < other.max_steer, "{id}");
    }
}
