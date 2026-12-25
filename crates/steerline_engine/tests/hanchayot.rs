//! Israel's design vehicles against the guidelines for the design of urban
//! streets of its ministries of Construction and Housing and of Transport,
//! *Hanchayot le-tichnun rechovot be-arim: tnuat rechev menoi* (2nd edition,
//! October 2020): the dimensions of its Table 2.1 (p. 36), and the 180° turns of
//! its Figures 2.2 to 2.10 (pp. 37 to 45), with the swept width and the distance
//! from the trace of the outer front wheel to the outer path that each one
//! prints. The outer turning radius, traced by the front corner of the body, is
//! checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, steady_radii, steady_rear_axles, vehicle};
use std::f64::consts::{FRAC_PI_2, PI};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// Table 2.1 gives the wheelbase of the semi-trailers, and that of the truck
/// with trailer; the figures dimension the other units. The standard gives no
/// heights, only the legal maximum of trucks and buses, 4,0 m: they are those of
/// its own drawings, of other guidelines of the ministry of Transport and of the
/// sheets of an Israeli bodybuilder, and the front axle of the trailer takes that
/// of a converter dolly. The axles of each pair are read to scale on the plans.
const DESIGNS: [Design; 9] = [
    Design {
        id: "il-hanchayot-automovil",
        row: "פרטי ומסחרי קל (P)",
        length: 5.0,
        widths: &[2.0],
        heights: &[2.0],
        axles: &[1.0, 3.8],
        hitches: &[],
    },
    Design {
        id: "il-hanchayot-vehiculo-servicio",
        row: "רכב שירות (SV)",
        length: 9.5,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.8, 7.2],
        hitches: &[],
    },
    Design {
        id: "il-hanchayot-camion",
        row: "משאית עירונית (SU)",
        length: 9.0,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.2, 7.2],
        hitches: &[],
    },
    Design {
        id: "il-hanchayot-bus",
        row: "אוטובוס (BUS)",
        length: 12.0,
        widths: &[2.55],
        heights: &[3.35],
        axles: &[2.7, 8.7],
        hitches: &[],
    },
    Design {
        id: "il-hanchayot-bus-articulado",
        row: "אוטובוס מפרקי רגיל (A-BUS)",
        length: 17.95,
        widths: &[2.55, 2.55],
        heights: &[3.33, 3.33],
        axles: &[2.7, 7.8, 14.55],
        hitches: &[9.5],
    },
    Design {
        id: "il-hanchayot-bus-articulado-largo",
        row: "אוטובוס מפרקי ארוך (כולל תאו״מ – BRT)",
        length: 18.75,
        widths: &[2.55, 2.55],
        heights: &[3.33, 3.33],
        axles: &[2.75, 8.6, 15.35],
        hitches: &[10.3],
    },
    Design {
        id: "il-hanchayot-semirremolque-wb12",
        row: "רכב משא מורכב (WB-12)",
        length: 14.1,
        widths: &[2.55, 2.55],
        heights: &[4.3, 4.3],
        axles: &[0.9, 4.7, 13.1],
        hitches: &[4.7],
    },
    Design {
        id: "il-hanchayot-semirremolque-wb15",
        row: "רכב משא מורכב ארוך (WB-15)",
        length: 17.6,
        widths: &[2.55, 2.55],
        heights: &[4.3, 4.3],
        axles: &[1.3, 5.365, 6.635, 15.315, 16.585],
        hitches: &[6.0],
    },
    Design {
        id: "il-hanchayot-camion-remolque",
        row: "רכב משא מחובר (WB-15)",
        length: 18.75,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.3, 6.21, 7.49, 12.05, 17.55],
        hitches: &[9.75, 12.05],
    },
];

/// Each name ends with «(Hanchayot)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (Hanchayot)");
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

/// The 180° turn of each vehicle, in metres: what the standard prints and what
/// the model does, which are also the figures of its file.
struct Turn {
    id: &'static str,
    /// The outer turning radius of Table 2.1, which the figure labels too.
    radius: f64,
    /// The inner radius of Table 2.1, and that of the inner side of the model at
    /// full lock.
    inner: (f64, f64),
    /// The swept width of the figure, and the widest that the model sweeps at
    /// full lock.
    width: (f64, f64),
    /// The radius of the line that the centre of the front axle follows in the
    /// figure, read to scale, and the largest of the front corner of the model on
    /// that line.
    guide: (f64, f64),
    /// The ends of the dimension of the swept width in the figure, from the
    /// centre of the turn, read to scale, and what the model sweeps along it on
    /// that line.
    line: [(f64, f64); 2],
    along: f64,
    /// How far the outer path passes from the trace of the outer front wheel in
    /// the figure, and the front corner of the model on that line.
    nose: (f64, f64),
}

// The 3,14 m that the car sweeps are a width, not pi.
#[allow(clippy::approx_constant)]
const TURNS: [Turn; 9] = [
    Turn {
        id: "il-hanchayot-automovil",
        radius: 6.85,
        inner: (3.65, 3.71),
        width: (3.2, 3.14),
        guide: (5.41, 6.79),
        line: [(3.06, 1.95), (5.72, 3.48)],
        along: 3.15,
        nose: (0.55, 0.5),
    },
    Turn {
        id: "il-hanchayot-vehiculo-servicio",
        radius: 9.5,
        inner: (3.8, 3.81),
        width: (5.7, 5.68),
        guide: (7.47, 9.65),
        line: [(2.46, 3.16), (6.12, 7.34)],
        along: 5.57,
        nose: (1.1, 1.22),
    },
    Turn {
        id: "il-hanchayot-camion",
        radius: 12.5,
        inner: (7.7, 7.69),
        width: (4.8, 4.8),
        guide: (10.46, 12.19),
        line: [(0.04, 7.43), (0.22, 12.12)],
        along: 4.75,
        nose: (0.65, 0.66),
    },
    Turn {
        id: "il-hanchayot-bus",
        radius: 12.5,
        inner: (5.3, 6.48),
        width: (5.6, 6.01),
        guide: (10.45, 13.12),
        line: [(0.24, 7.41), (0.4, 12.93)],
        along: 5.63,
        nose: (1.55, 1.6),
    },
    Turn {
        id: "il-hanchayot-bus-articulado",
        radius: 12.5,
        inner: (5.3, 5.84),
        width: (6.35, 6.66),
        guide: (10.2, 12.76),
        line: [(0.23, 6.39), (0.65, 12.62)],
        along: 6.32,
        nose: (1.5, 1.44),
    },
    Turn {
        id: "il-hanchayot-bus-articulado-largo",
        radius: 12.5,
        inner: (5.3, 5.1),
        width: (6.85, 7.38),
        guide: (10.19, 12.9),
        line: [(0.33, 5.92), (0.36, 12.75)],
        along: 6.89,
        nose: (1.65, 1.63),
    },
    Turn {
        id: "il-hanchayot-semirremolque-wb12",
        radius: 12.5,
        inner: (5.3, 5.31),
        width: (7.1, 7.19),
        guide: (10.59, 12.11),
        line: [(0.25, 5.09), (0.83, 12.06)],
        along: 7.03,
        nose: (0.3, 0.32),
    },
    Turn {
        id: "il-hanchayot-semirremolque-wb15",
        radius: 12.5,
        inner: (5.3, 2.97),
        width: (8.85, 9.53),
        guide: (10.7, 12.43),
        line: [(-1.31, 3.57), (-0.43, 12.38)],
        along: 8.85,
        nose: (0.55, 0.57),
    },
    Turn {
        id: "il-hanchayot-camion-remolque",
        radius: 12.5,
        inner: (5.3, 6.31),
        width: (6.55, 6.19),
        guide: (9.08, 10.88),
        line: [(-0.06, 4.32), (-0.17, 10.8)],
        along: 6.49,
        nose: (0.7, 0.76),
    },
];

/// The standard rounds its radii and widths to 5 cm: the model may fall this
/// much short of them, in metres.
const ROUNDING: f64 = 0.06;

/// How much narrower than printed the truck with trailer sweeps at full lock, in
/// metres. Its figure labels R = 12,50 m and draws a tighter turn, whose corner
/// runs at 10,88 m: the printed width is that of the turn it draws, in which the
/// model sweeps it, to 6 cm. The printed radius asks for the smaller angle, and
/// governs. The gap stays in sight here.
const TRAILER_NARROWER: f64 = 0.36;

/// The inner radius that Table 2.1 prints for all but the first three vehicles is
/// not theirs, but the smallest that the traffic regulations allow with an outer
/// one of 12,50 m (its note 5).
const LEGAL_INNER: f64 = 5.30;

/// The two vehicles whose inner side passes nearer the centre than that at full
/// lock, and by how much, in metres. The figure of the long semi-trailer draws it
/// inside too (`LONG_SEMI_TRAILER_INNER`), though it labels its inner path
/// R = 5,30 m: its own 8,85 m leave 3,65 m inside its 12,50 m.
const INSIDE_THE_LEGAL_INNER: [(&str, f64); 2] = [
    ("il-hanchayot-bus-articulado-largo", 0.20),
    ("il-hanchayot-semirremolque-wb15", 2.33),
];

/// How near the centre of the turn the inner path of the long semi-trailer comes
/// in its figure, read to scale, and that of the model on the same line, in
/// metres.
const LONG_SEMI_TRAILER_INNER: (f64, f64) = (2.83, 2.85);

/// The four vehicles whose figure draws a wider turn than the radius it labels:
/// how far outside that radius its line puts the front corner, in metres; how much
/// smaller the angle of that line would be, in degrees; and how much more room than
/// the model at full lock its 180° turn takes from side to side, in metres. The
/// printed radius governs: 12,50 m is the largest that the traffic regulations allow
/// (note 1 of Table 2.1), and only on its 9,50 m does the service vehicle give the
/// inner radius and the width printed. The gaps stay in sight here.
const DRAWN_WIDER: [(&str, f64, f64, f64); 4] = [
    ("il-hanchayot-vehiculo-servicio", 0.15, 1.35, 0.32),
    ("il-hanchayot-bus", 0.62, 2.88, 1.30),
    ("il-hanchayot-bus-articulado", 0.26, 0.99, 0.56),
    ("il-hanchayot-bus-articulado-largo", 0.40, 1.85, 0.84),
];

/// At full lock, with its front corner on the printed radius, each model sweeps
/// the width of its figure, to its rounding, or more, but for the truck with
/// trailer (`TRAILER_NARROWER`). Its inner side passes on the inner radius of the
/// table where it is the vehicle's own.
#[test]
fn at_full_lock_each_model_sweeps_the_width_of_its_figure() {
    for turn in &TURNS {
        let id = turn.id;
        let t = minimum_turn(id);
        let swept = t.outer - t.inner;
        println!("{id}: inner {:.4} m, sweeps {swept:.4} m", t.inner);
        assert!((t.inner - turn.inner.1).abs() < 0.0075, "{id}");
        assert!((swept - turn.width.1).abs() < 0.0075, "{id}");
        let narrower = turn.width.0 - turn.width.1;
        if id == "il-hanchayot-camion-remolque" {
            assert!((narrower - TRAILER_NARROWER).abs() < 1e-9, "{id}");
        } else {
            assert!(narrower < ROUNDING + 1e-9, "{id}: {narrower:.2} m narrower");
        }
        let inside = turn.inner.0 - turn.inner.1;
        if turn.inner.0 != LEGAL_INNER {
            assert!(inside.abs() < ROUNDING + 1e-9, "{id}: {inside:.2} m inside");
        } else if let Some((_, known)) = INSIDE_THE_LEGAL_INNER.iter().find(|k| k.0 == id) {
            assert!((inside - known).abs() < 1e-9, "{id}: {inside:.2} m inside");
        } else {
            assert!(inside < 0.0, "{id}: {inside:.2} m inside");
        }
    }
}

/// The long semi-trailer cannot hold the circle of its radius: it is that of a
/// short turn, like the one of its figure. Every other vehicle holds its own, and
/// two of them come nearer the centre in it than in the 180° turn: the long
/// articulated bus, to 4,90 m, and the short semi-trailer, to 4,70 m.
#[test]
fn only_the_long_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        let long = d.id == "il-hanchayot-semirremolque-wb15";
        assert_eq!(steady.is_none(), long, "{}", d.id);
    }
    for (id, inner) in [
        ("il-hanchayot-bus-articulado-largo", 4.90),
        ("il-hanchayot-semirremolque-wb12", 4.70),
    ] {
        let v = vehicle(id);
        let (_, side) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: {side:.4} m in a steady turn");
        assert!((side - inner).abs() < 0.0075, "{id}: {side:.4} m");
    }
}

/// The straight line before the turn of the figures, in metres.
const APPROACH: f64 = 5.0;

/// The turn that the figures draw, to the right around (0, 0): the centre of the
/// front axle goes up a straight line, along half a circle of radius `guide` and
/// down another straight line.
fn turn_of_the_figure(v: &Vehicle, guide: f64) -> Vec<Frame> {
    let path = Path {
        start: Pose {
            x: -guide,
            y: -APPROACH,
            heading: FRAC_PI_2,
        },
        segments: vec![
            Segment::Straight { length: APPROACH },
            Segment::Arc {
                radius: guide,
                sweep: -PI,
            },
            Segment::Straight { length: 20.0 },
        ],
    };
    simulate(v, &path, 0.01)
}

/// Along the half circle of radius `guide`, the largest distance from its centre
/// to the outer front corner of `v`, and the largest from that corner to the
/// circle of the outer face of its outer front wheel.
fn front_of(v: &Vehicle, frames: &[Frame], guide: f64) -> (f64, f64) {
    let front = &v.units[0];
    let half = front.width / 2.0;
    let turning = APPROACH..=APPROACH + PI * guide;
    let (mut corner, mut nose) = (0.0_f64, 0.0_f64);
    for f in frames.iter().filter(|f| turning.contains(&f.s)) {
        // To the right, the outer side is the left one.
        let from_centre = |ahead: f64| {
            let (x, y) = f.units[0].world_point(ahead, half);
            x.hypot(y)
        };
        let c = from_centre(front.rear_axle.position);
        corner = corner.max(c);
        nose = nose.max(c - from_centre(v.wheelbase()));
    }
    (corner, nose)
}

/// How wide `v` sweeps along `line`, from its inner end to its outer one: where
/// the sides of its units cross it, up to 2 m beyond its ends. The other side of
/// the turn crosses it farther away.
fn swept_along(v: &Vehicle, frames: &[Frame], line: [(f64, f64); 2]) -> f64 {
    let [from, to] = line;
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    // Metres along the line and to one side of it.
    let on_line = |p: (f64, f64)| {
        let (x, y) = (p.0 - from.0, p.1 - from.1);
        ((x * dx + y * dy) / length, (x * dy - y * dx) / length)
    };
    let near = -2.0..=length + 2.0;
    let (mut inner, mut outer) = (f64::INFINITY, f64::NEG_INFINITY);
    for f in frames {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners: Vec<_> = unit_outline(unit, pose).into_iter().map(on_line).collect();
            for (i, &(s, a)) in corners.iter().enumerate() {
                let (t, b) = corners[(i + 1) % corners.len()];
                if (a > 0.0) == (b > 0.0) {
                    continue;
                }
                let x = s + (t - s) * a / (a - b);
                if near.contains(&x) {
                    inner = inner.min(x);
                    outer = outer.max(x);
                }
            }
        }
    }
    outer - inner
}

/// How near the centre of the turn the sides of `v` come in it.
fn nearest_side(v: &Vehicle, frames: &[Frame]) -> f64 {
    let mut nearest = f64::INFINITY;
    for f in frames {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(unit, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                let (bx, by) = corners[(i + 1) % corners.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let t = (-(ax * dx + ay * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                nearest = nearest.min((ax + t * dx).hypot(ay + t * dy));
            }
        }
    }
    nearest
}

/// The room that the turn of the figures takes from side to side, across its two
/// straight lines, with the centre of the front axle on `guide`.
fn side_to_side(v: &Vehicle, guide: f64) -> f64 {
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    for f in turn_of_the_figure(v, guide) {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            for (x, _) in unit_outline(unit, pose) {
                left = left.min(x);
                right = right.max(x);
            }
        }
    }
    right - left
}

/// The line of every other figure puts the front corner inside the printed
/// radius, which then asks for the smaller of the two angles.
#[test]
fn only_four_figures_draw_a_wider_turn_than_they_label() {
    for turn in &TURNS {
        let id = turn.id;
        let v = vehicle(id);
        let (line, corner) = turn.guide;
        let outside = corner - turn.radius;
        let smaller = (v.max_steer - (v.wheelbase() / line).asin()).to_degrees();
        println!("{id}: corner {outside:.2} m outside, angle {smaller:.2}° smaller");
        let Some((_, known, angle, room)) = DRAWN_WIDER.iter().find(|k| k.0 == id) else {
            assert!(outside < 0.0, "{id}: {outside:.2} m outside");
            assert!(smaller < 0.0, "{id}: {smaller:.2}° smaller");
            continue;
        };
        assert!(
            (outside - known).abs() < 1e-9,
            "{id}: {outside:.2} m outside"
        );
        assert!(
            (smaller - angle).abs() < 0.0075,
            "{id}: {smaller:.3}° smaller"
        );
        let more = side_to_side(&v, line) - side_to_side(&v, v.min_front_axle_radius());
        println!("{id}: {more:.4} m more room from side to side");
        assert!((more - room).abs() < 0.0075, "{id}: {more:.4} m more room");
    }
}

/// How much narrower than printed the service vehicle sweeps in the turn of its
/// figure, in metres: the 5,70 m that it prints measure 5,6 m on its own drawing.
/// The 1,10 m of its nose come out 0,12 m larger. The gaps stay in sight here.
const SERVICE_VEHICLE_NARROWER: f64 = 0.13;
const SERVICE_VEHICLE_NOSE: f64 = 0.12;

/// With the centre of its front axle on the line that its figure draws, each
/// model sweeps the printed width along its dimension, to 7 cm, and its front
/// corner passes at the printed distance from the trace of the wheel, to 6 cm,
/// but for the service vehicle. The lines do not put the corners on the radius
/// that the figures label: from 1,62 m inside it, on the truck with trailer, to
/// 0,62 m outside, on the bus (`DRAWN_WIDER`).
#[test]
fn on_the_line_of_its_figure_each_model_sweeps_its_width() {
    for turn in &TURNS {
        let id = turn.id;
        let v = vehicle(id);
        let (radius, corner) = turn.guide;
        let frames = turn_of_the_figure(&v, radius);
        let (model_corner, model_nose) = front_of(&v, &frames, radius);
        let along = swept_along(&v, &frames, turn.line);
        println!("{id}: corner {model_corner:.4}, nose {model_nose:.4}, along {along:.4} m");
        assert!((model_corner - corner).abs() < 0.0075, "{id}");
        assert!((model_nose - turn.nose.1).abs() < 0.0075, "{id}");
        assert!((along - turn.along).abs() < 0.0075, "{id}");
        if id == "il-hanchayot-semirremolque-wb15" {
            let inner = nearest_side(&v, &frames);
            println!("{id}: inner {inner:.4} m");
            assert!((inner - LONG_SEMI_TRAILER_INNER.1).abs() < 0.0075, "{id}");
        }
        let narrower = turn.width.0 - turn.along;
        let longer = turn.nose.1 - turn.nose.0;
        if id == "il-hanchayot-vehiculo-servicio" {
            assert!((narrower - SERVICE_VEHICLE_NARROWER).abs() < 1e-9, "{id}");
            assert!((longer - SERVICE_VEHICLE_NOSE).abs() < 1e-9, "{id}");
        } else {
            assert!(
                narrower.abs() < 0.07 + 1e-9,
                "{id}: {narrower:.2} m narrower"
            );
            assert!(longer.abs() < 0.06 + 1e-9, "{id}: {longer:.2} m longer");
        }
    }
}
