//! Armenia's design vehicles against its construction norms for roads, HHShN
//! 32-01-2022, *Avtomobilayin chanaparhner* (consolidated text in force since 20
//! February 2025): the dimensions of its Tables 65 and 66, the three radii of its
//! Table 68, the turns of its Figures 1 to 5, and the lanes that its Tables 12 and
//! 27 size for the truck with trailer. The minimum turning radius, on the outer
//! face of the outer front wheel, is checked in tests/published_radius.rs.

mod common;

use std::f64::consts::PI;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The tails of the truck and of the semi-trailer are those of the dimensioned
/// drawings, 3,40 and 2,92 m, which add up to the printed lengths: Table 66 prints
/// 3,70 and 2,98 m (`TAILS_SHORTER`). The standard does not dimension the coupling
/// of the trailer: it stands where the side views of Table 65 and Figure 5 end the
/// drawbar, under the box of the truck, 1,70 m behind its last axle, read with the
/// 6,20 m from that axle to the trailer's front one as scale. The standard gives no
/// heights: they are those of the makers' sheets that each file quotes, never above
/// the 4,0 m of the legal maximum.
const DESIGNS: [Design; 5] = [
    Design {
        id: "am-hhshn-automovil",
        row: "Մարդատար ավտոմեքենա",
        length: 4.9,
        widths: &[1.9],
        heights: &[1.95],
        axles: &[0.9, 3.8],
        hitches: &[],
    },
    Design {
        id: "am-hhshn-bus",
        row: "Ավտոբուս",
        length: 15.0,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[2.6, 9.5, 10.8],
        hitches: &[],
    },
    Design {
        id: "am-hhshn-camion",
        row: "Բեռնատար ավտոմեքենա",
        length: 12.0,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[1.5, 7.2, 8.6],
        hitches: &[],
    },
    Design {
        id: "am-hhshn-semirremolque",
        row: "Ավտոգնացք, բաղկացած թամբային քարշակից և կիսակցորդից",
        length: 16.5,
        widths: &[2.5, 2.5],
        heights: &[4.0, 4.0],
        axles: &[1.43, 5.23, 10.92, 12.25, 13.58],
        hitches: &[4.5],
    },
    Design {
        id: "am-hhshn-camion-remolque",
        row: "Ավտոգնացք, բաղկացած բեռնատարից և կցորդից",
        length: 19.8,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.5, 7.2, 8.6, 14.8, 19.1],
        hitches: &[10.3, 14.8],
    },
];

/// Each name ends with «(HHShN 32-01)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (HHShN 32-01)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. The standard
/// prints all but two: that of the tractor, read to scale on its two side views,
/// and that of the front axle of the trailer with its drawbar, the 4,50 m from the
/// coupling to the axle and the 0,54 m to the edge of its tyres.
const BODIES: [&[f64]; 5] = [&[4.9], &[15.0], &[12.0], &[6.09, 13.61], &[12.0, 5.04, 7.6]];

/// Each body keeps its length: the overall one alone would not show a box that
/// lost its front.
#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (u, length) in units.iter().zip(lengths) {
            assert!((u.length - length).abs() < MM, "{}: {} m", d.id, u.length);
        }
    }
}

/// The 180° turn of each vehicle, in metres. But for the first, the figures come
/// out stretched, 3 to 7 % taller than wide: they are read with the scale of their
/// bar across, and along, with that of the length of the plan, or of the truck in
/// that of Figure 5.
struct Turn {
    id: &'static str,
    /// Table 68: the radius of the front wheel, the outer one and the inner one.
    printed: [f64; 3],
    /// The same three in the model. They are no distances to the centre at full
    /// lock, but half the width of each trace, on the line of the front axle where
    /// the turn starts: so the figures measure them, to scale. The inner ones of
    /// the truck and of the semi-trailer are the distance to the centre.
    model: [f64; 3],
    /// The radius of the circle of the centre of the front axle: the one that fits
    /// the traces of the figure, to scale, and that of the model.
    axle: (f64, f64),
    /// The widest that it sweeps: read on the figure, to scale, and in the model.
    widest: (f64, f64),
}

const TURNS: [Turn; 5] = [
    Turn {
        id: "am-hhshn-automovil",
        printed: [6.55, 6.85, 4.42],
        model: [6.52, 6.83, 4.35],
        axle: (5.75, 5.71),
        widest: (3.02, 3.01),
    },
    Turn {
        id: "am-hhshn-bus",
        printed: [10.32, 11.52, 6.4],
        model: [10.41, 11.73, 6.67],
        axle: (9.36, 9.43),
        widest: (6.89, 6.79),
    },
    Turn {
        id: "am-hhshn-camion",
        printed: [11.07, 11.82, 6.15],
        model: [11.09, 11.71, 6.6],
        axle: (10.11, 10.08),
        widest: (5.71, 5.39),
    },
    Turn {
        id: "am-hhshn-semirremolque",
        printed: [9.69, 10.19, 6.2],
        model: [9.62, 10.07, 2.28],
        axle: (8.54, 8.55),
        widest: (8.09, 8.05),
    },
    Turn {
        id: "am-hhshn-camion-remolque",
        printed: [12.06, 12.63, 8.5],
        model: [12.05, 12.64, 7.71],
        axle: (10.94, 11.02),
        widest: (6.64, 7.06),
    },
];

/// The vehicles whose inner radius is the distance to the centre.
const FROM_THE_CENTRE: [&str; 2] = ["am-hhshn-camion", "am-hhshn-semirremolque"];

/// The farthest from its printed radii that a model traces, but for the gaps named
/// below, in metres: the wheel of the bus, outside. Three front wheels trace 0,01 to
/// 0,07 m inside their printed radius, those of the car and of the two combinations
/// (`LESS_ON_THE_TRACE`).
const RADII_APART: f64 = 0.09;

/// How far inside their printed outer radius the truck and the semi-trailer trace, in
/// metres. The gaps stay in sight here.
const TRUCK_OUTER_INSIDE: f64 = 0.11;
const SEMITRAILER_OUTER_INSIDE: f64 = 0.12;

/// How much less those three would turn with half the width of the trace of their
/// wheel on that radius, as the figures measure it, in degrees; the other two would
/// turn more. The library puts the outer face of the wheel on it, as on almost
/// every design vehicle read at that wheel. The gaps stay in sight here.
const LESS_ON_THE_TRACE: [(&str, f64); 3] = [
    ("am-hhshn-automovil", 0.16),
    ("am-hhshn-semirremolque", 0.23),
    ("am-hhshn-camion-remolque", 0.02),
];

/// How far outside its printed outer and inner radii the bus traces, in metres.
/// Its figure measures them on a line that runs some 0,4 m ahead of the centre of
/// the turn that its traces draw: there, the inner gap is half as wide.
const BUS_OUTER_OUTSIDE: f64 = 0.21;
const BUS_INNER_OUTSIDE: f64 = 0.27;

/// How far outside its printed inner radius the truck passes, in metres: the plan
/// of its figure draws the centre of its two rear axles 6,83 m behind the front
/// one, and not at the 6,40 m that the standard dimensions three times.
const TRUCK_INNER_OUTSIDE: f64 = 0.45;

/// How far inside its printed inner radius the semi-trailer passes, in metres. The
/// 6,20 m of the table are not those of its figure, whose trace comes to 2,2 m
/// from the centre, to scale: they seem a misprint of 2,20 m.
const SEMITRAILER_INNER_INSIDE: f64 = 3.92;

/// How far inside its printed inner radius the truck with trailer traces, in
/// metres: it is the cost of its coupling, under the box of the truck. Its figure
/// does not reach the 8,50 m printed either: it draws them at 7,95 m, to scale.
const TRAIN_INNER_INSIDE: f64 = 0.79;

/// How far apart the circle of the front axle of a model and the one that fits
/// its figure may be, in metres: the widest gap is that of the truck with
/// trailer, 0,08 m outside.
const CIRCLES_APART: f64 = 0.08;

/// How much less than its figure the truck sweeps, in metres: the plan of Figure 3,
/// with which its traces were drawn, does not keep the standard's own dimensions,
/// which govern (`the_plan_of_figure_3_sweeps_wider`).
const TRUCK_NARROWER: f64 = 0.32;

/// How much more than its figure the truck with trailer sweeps, in metres: its
/// coupling stands under the box of the truck, as in the side views, and not at its
/// tail, as in the plan of Figure 5 (`the_coupling_of_the_plan_sweeps_less`).
const TRAIN_WIDER: f64 = 0.42;

/// How much less than its figure the bus sweeps, in metres: the figure fits a
/// wheelbase of 7,0 m, and not of 6,90
/// (`the_figure_of_the_bus_fits_a_longer_wheelbase`).
const BUS_NARROWER: f64 = 0.10;

/// The farthest from the width of its figure that any other sweeps, in metres: the
/// semi-trailer, less.
const WIDTHS_APART: f64 = 0.04;

/// The turns that each figure draws, in degrees.
const SWEEPS: [f64; 6] = [30.0, 60.0, 90.0, 120.0, 150.0, 180.0];

/// How near the centre each vehicle comes in those turns, in metres: (id, the
/// inner outline of its figure, read to scale, and that of the model). The figure
/// of the bus is measured from the centre of the turn that its traces draw, 0,42 m
/// behind its cross.
const INNER: [(&str, [f64; 6], [f64; 6]); 5] = [
    (
        "am-hhshn-automovil",
        [4.35, 4.15, 4.05, 4.01, 4.0, 4.01],
        [4.36, 4.15, 4.05, 4.01, 3.99, 3.98],
    ),
    (
        "am-hhshn-bus",
        [6.96, 6.27, 5.83, 5.5, 5.33, 5.21],
        [7.1, 6.41, 5.96, 5.68, 5.49, 5.37],
    ),
    (
        "am-hhshn-camion",
        [7.75, 7.11, 6.69, 6.44, 6.32, 6.29],
        [7.86, 7.29, 6.96, 6.77, 6.66, 6.6],
    ),
    (
        "am-hhshn-semirremolque",
        [5.8, 4.73, 3.88, 3.23, 2.68, 2.22],
        [5.85, 4.76, 3.92, 3.25, 2.72, 2.28],
    ),
    (
        "am-hhshn-camion-remolque",
        [8.37, 7.5, 6.95, 6.58, 6.33, 6.19],
        [8.34, 7.38, 6.73, 6.31, 6.03, 5.85],
    ),
];

/// The vehicles that pass farther from the centre than the inner outline of their
/// figures, and by how much at most, in metres: the bus, whose figure fits another
/// wheelbase and a smaller circle
/// (`the_figure_of_the_bus_fits_a_longer_wheelbase`), and the truck, for the same
/// reason as in `TRUCK_NARROWER`. In the 90° turn, by 0,13 and 0,27 m.
const INNER_OUTSIDE: [(&str, f64); 2] = [("am-hhshn-bus", 0.18), ("am-hhshn-camion", 0.34)];

/// How much nearer the centre than the inner outline of its figure the truck with
/// trailer passes at most, in metres, for the same reason as in `TRAIN_WIDER`: in
/// the 180° turn. In that of 90°, by 0,22 m.
const TRAIN_INNER_NEARER: f64 = 0.34;

/// How far apart the two may be on the others, in metres: the widest gap is that
/// of the semi-trailer, 0,06 m outside.
const INNER_APART: f64 = 0.06;

/// The straight lines before and after the turn, in metres.
const APPROACH: f64 = 40.0;

/// How far from (0, 0), in the direction `u`, the line through it crosses the
/// segment from `a` to `b`, if it does: less than 0 on the other side.
fn crossing(a: (f64, f64), b: (f64, f64), u: (f64, f64)) -> Option<f64> {
    let (p, q) = (u.0 * a.1 - u.1 * a.0, u.0 * b.1 - u.1 * b.0);
    if (p > 0.0) == (q > 0.0) {
        return None;
    }
    let t = p / (p - q);
    let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    Some(x * u.0 + y * u.1)
}

/// The distance from (0, 0) to the segment from `a` to `b`.
fn from_centre(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let along = -(a.0 * dx + a.1 * dy) / (dx * dx + dy * dy);
    let t = along.clamp(0.0, 1.0);
    (a.0 + t * dx).hypot(a.1 + t * dy)
}

/// A side of a body in one pose, or the path of one of its corners since the pose
/// before: how far along the path, and its two ends.
type Line = (f64, (f64, f64), (f64, f64));

/// A turn of the figures, to the left around (0, 0): the centre of the front axle
/// comes along a straight line, goes round `degrees` of its smallest circle from
/// the start of the turn, and leaves along another straight line.
fn drive(v: &Vehicle, degrees: f64) -> Vec<Frame> {
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: -APPROACH,
            y: -radius,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: APPROACH },
            Segment::Arc {
                radius,
                sweep: degrees.to_radians(),
            },
            Segment::Straight { length: APPROACH },
        ],
    };
    simulate(v, &path, 0.01)
}

/// Every side of the bodies of `v` and every path of their corners in `frames`.
fn lines(v: &Vehicle, frames: &[Frame]) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut before: Vec<(f64, f64)> = Vec::new();
    for f in frames {
        let mut corners = Vec::new();
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let outline = unit_outline(unit, pose);
            for (i, &a) in outline.iter().enumerate() {
                lines.push((f.s, a, outline[(i + 1) % outline.len()]));
            }
            corners.extend(outline);
        }
        lines.extend(before.iter().zip(&corners).map(|(&a, &b)| (f.s, a, b)));
        before = corners;
    }
    lines
}

/// How near (0, 0) the bodies pass from the start of the turn on.
fn nearest(lines: &[Line]) -> f64 {
    lines
        .iter()
        .filter(|line| line.0 >= APPROACH)
        .map(|&(_, a, b)| from_centre(a, b))
        .fold(f64::INFINITY, f64::min)
}

/// What a vehicle traces in the 180° turn, in metres.
struct Traces {
    /// Half the width, on the line of the front axle where the turn starts, of
    /// three traces: that of the middle of the outer front tyre, which the figures
    /// draw, the outer outline and the inner one.
    half_widths: [f64; 3],
    /// How near the centre of the turn it passes.
    nearest: f64,
    /// The widest that it sweeps, on lines from that centre every 5°, from the
    /// middle of the turn to its end.
    widest: f64,
}

/// The line of the front axle where the turn starts, from the centre: the vehicle
/// crosses it on its way in, and on its way out, beyond the centre.
const START: (f64, f64) = (0.0, -1.0);

/// Half the width of the trace of the middle of the outer front tyre of `v` in
/// `frames`, on that line, in metres.
fn wheel_trace(v: &Vehicle, frames: &[Frame]) -> f64 {
    let half_track = v.units[0].steer_axle.as_ref().unwrap().track / 2.0;
    let tyre: Vec<(f64, f64)> = frames
        .iter()
        .map(|f| f.units[0].world_point(v.wheelbase(), -half_track))
        .collect();
    let crossed: Vec<f64> = tyre
        .windows(2)
        .filter_map(|w| crossing(w[0], w[1], START))
        .collect();
    (crossed[0] - crossed[crossed.len() - 1]) / 2.0
}

/// What `v` traces in the 180° turn of the figures.
fn half_turn(v: &Vehicle) -> Traces {
    let frames = drive(v, 180.0);
    let lines = lines(v, &frames);
    let wheel = wheel_trace(v, &frames);
    // The farthest and the nearest point of the bodies on that line, on each side
    // of the centre, and on the rays.
    let widen = |band: &mut (f64, f64), d: f64| *band = (band.0.max(d), band.1.min(d));
    let mut sides = [(0.0_f64, f64::INFINITY); 2];
    for d in lines.iter().filter_map(|&(_, a, b)| crossing(a, b, START)) {
        widen(&mut sides[usize::from(d < 0.0)], d.abs());
    }
    let mut widest = 0.0_f64;
    for ray in (18..36).map(|k| f64::from(k * 5).to_radians()) {
        let ray = (ray.sin(), -ray.cos());
        let mut band = (0.0, f64::INFINITY);
        for &(_, a, b) in lines.iter().filter(|line| line.0 >= APPROACH) {
            if let Some(d) = crossing(a, b, ray).filter(|d| *d > 0.0) {
                widen(&mut band, d);
            }
        }
        widest = widest.max(band.0 - band.1);
    }
    let [enters, leaves] = sides;
    Traces {
        half_widths: [
            wheel,
            (enters.0 + leaves.0) / 2.0,
            (enters.1 + leaves.1) / 2.0,
        ],
        nearest: nearest(&lines),
        widest,
    }
}

/// Each vehicle drives the turn of its figure at full lock from its start: it
/// traces the three radii of Table 68, the centre of its front axle follows the
/// circle that fits the figure, and it sweeps the width that the figure draws,
/// but for the gaps named above.
#[test]
fn each_vehicle_drives_the_turn_of_its_figure() {
    let (mut radii_apart, mut widths_apart) = (0.0_f64, 0.0_f64);
    for turn in &TURNS {
        let id = turn.id;
        let v = vehicle(id);
        let t = half_turn(&v);
        let inner = if FROM_THE_CENTRE.contains(&id) {
            t.nearest
        } else {
            t.half_widths[2]
        };
        let traced = [t.half_widths[0], t.half_widths[1], inner];
        let axle = v.min_front_axle_radius();
        println!(
            "{id}: {traced:.4?} m, axle on {axle:.4} m, sweeps {:.4} m",
            t.widest
        );
        let known = match id {
            "am-hhshn-bus" => [None, Some(BUS_OUTER_OUTSIDE), Some(BUS_INNER_OUTSIDE)],
            "am-hhshn-camion" => [None, Some(-TRUCK_OUTER_INSIDE), Some(TRUCK_INNER_OUTSIDE)],
            "am-hhshn-semirremolque" => [
                None,
                Some(-SEMITRAILER_OUTER_INSIDE),
                Some(-SEMITRAILER_INNER_INSIDE),
            ],
            "am-hhshn-camion-remolque" => [None, None, Some(-TRAIN_INNER_INSIDE)],
            _ => [None; 3],
        };
        for (((t, model), printed), known) in
            traced.iter().zip(turn.model).zip(turn.printed).zip(known)
        {
            assert!((t - model).abs() < 0.0075, "{id}: {t:.4} m, not {model}");
            let gap = model - printed;
            match known {
                Some(known) => assert!((gap - known).abs() < 1e-9, "{id}: {gap:.2} m"),
                None => radii_apart = radii_apart.max(gap.abs()),
            }
        }
        let (drawn, model) = turn.axle;
        assert!((axle - model).abs() < 0.0075, "{id}: {axle:.4} m");
        assert!((model - drawn).abs() < CIRCLES_APART + 1e-9, "{id}");
        let (drawn, model) = turn.widest;
        assert!((t.widest - model).abs() < 0.0075, "{id}: {:.4} m", t.widest);
        let narrower = drawn - model;
        let known = match id {
            "am-hhshn-camion" => Some(TRUCK_NARROWER),
            "am-hhshn-bus" => Some(BUS_NARROWER),
            "am-hhshn-camion-remolque" => Some(-TRAIN_WIDER),
            _ => None,
        };
        match known {
            Some(known) => assert!((narrower - known).abs() < 1e-9, "{id}"),
            None => widths_apart = widths_apart.max(narrower.abs()),
        }
    }
    for (apart, known) in [(radii_apart, RADII_APART), (widths_apart, WIDTHS_APART)] {
        assert!((apart - known).abs() < 1e-9, "{apart:.2} m, not {known} m");
    }
}

/// With the trace of its wheel on the printed radius, each vehicle would turn that
/// much less, or more.
#[test]
fn on_the_trace_of_their_wheel_three_vehicles_would_turn_less() {
    for turn in &TURNS {
        let v = vehicle(turn.id);
        let (mut low, mut high) = (0.95 * v.max_steer, 1.05 * v.max_steer);
        for _ in 0..12 {
            let mut other = v.clone();
            other.max_steer = (low + high) / 2.0;
            // The trace opens as the angle closes.
            if wheel_trace(&other, &drive(&other, 180.0)) > turn.printed[0] {
                low = other.max_steer;
            } else {
                high = other.max_steer;
            }
        }
        let less = (v.max_steer - low).to_degrees();
        println!("{}: {less:+.3}° less on the trace", turn.id);
        match LESS_ON_THE_TRACE.iter().find(|l| l.0 == turn.id) {
            Some(&(_, known)) => assert!((less - known).abs() < 0.0075, "{}: {less:.4}°", turn.id),
            None => assert!(less < 0.0, "{}: {less:.4}°", turn.id),
        }
    }
}

/// In the six turns of its figure, from 30° to 180°, each vehicle comes as near
/// the centre as the inner outline drawn, but for the gaps named above.
#[test]
fn each_vehicle_keeps_the_inner_outline_of_its_six_turns() {
    for (id, drawn, model) in INNER {
        let v = vehicle(id);
        let mut widest = 0.0_f64;
        for ((degrees, drawn), model) in SWEEPS.into_iter().zip(drawn).zip(model) {
            let near = nearest(&lines(&v, &drive(&v, degrees)));
            println!("{id}, {degrees}°: {near:.4} m, drawn at {drawn} m");
            assert!((near - model).abs() < 0.0075, "{id}, {degrees}°: {near:.4}");
            let gap = model - drawn;
            if gap.abs() > widest.abs() {
                widest = gap;
            }
        }
        let outside = INNER_OUTSIDE.iter().find(|n| n.0 == id).map(|n| n.1);
        let nearer = (id == "am-hhshn-camion-remolque").then_some(-TRAIN_INNER_NEARER);
        match outside.or(nearer) {
            Some(known) => assert!((widest - known).abs() < 1e-9, "{id}: {widest:.2}"),
            None => assert!(widest.abs() < INNER_APART + 1e-9, "{id}: {widest:.2}"),
        }
    }
}

/// How far the inner outline of `v` is at most from that of the figure of `id`, in
/// its six turns, in metres.
fn farthest_from_its_figure(id: &str, v: &Vehicle) -> f64 {
    let (_, drawn, _) = INNER.iter().find(|i| i.0 == id).unwrap();
    SWEEPS
        .iter()
        .zip(drawn)
        .map(|(&degrees, d)| (nearest(&lines(v, &drive(v, degrees))) - d).abs())
        .fold(0.0, f64::max)
}

/// Moves the rear axle of the first unit of `v` `back` metres towards its tail,
/// with the outer face of its outer front wheel still on `radius` at full lock.
fn move_rear_axle(v: &mut Vehicle, back: f64, radius: f64) {
    let unit = &mut v.units[0];
    unit.rear_axle.position += back;
    unit.rear_overhang -= back;
    let half = unit.width / 2.0;
    let l = v.wheelbase();
    v.max_steer = (l / ((radius * radius - l * l).sqrt() - half)).atan();
}

/// Table 66 prints the tail of the truck and that of the semi-trailer longer than the
/// dimensioned drawings: (vehicle id, how far behind the last axle the row puts the
/// tail, how long the vehicle would then be, and not the 12,00 and 16,50 m that the
/// row prints, and how much less the tail swings out where the drawings put it), in
/// metres: going into the turn of its figure, and with the wheels at full lock before
/// it moves. The gaps stay in sight here.
const TAILS_SHORTER: [(&str, f64, f64, [f64; 2]); 2] = [
    ("am-hhshn-camion", 3.70, 12.30, [0.08, 0.13]),
    ("am-hhshn-semirremolque", 2.98, 16.56, [0.02, 0.02]),
];

/// The tail of each one, with the overhang of the drawings and with that of the table.
#[test]
fn two_tails_swing_out_less_than_with_the_overhang_of_their_row() {
    for (id, row, length, less) in TAILS_SHORTER {
        let design = DESIGNS.iter().find(|d| d.id == id).unwrap();
        let longer = row - (design.length - design.axles[design.axles.len() - 1]);
        assert!((design.length + longer - length).abs() < MM, "{id}");
        let v = vehicle(id);
        let radius = v.min_front_axle_radius();
        // From rest along x, with the wheels turned before it moves.
        let from_rest = Path {
            start: Pose {
                x: 0.0,
                y: -radius,
                heading: 0.0,
            },
            segments: vec![
                Segment::Pivot {
                    from_steer: 0.0,
                    to_steer: v.max_steer,
                    turn: v.max_steer,
                },
                Segment::Arc { radius, sweep: PI },
            ],
        };
        let turns = [drive(&v, 180.0), simulate(&v, &from_rest, 0.01)];
        let last = v.units.last().unwrap();
        let half = last.width / 2.0;
        for (frames, less) in turns.iter().zip(less) {
            // How far the tail goes past the line of the side before the turn.
            let swing = |overhang: f64| {
                frames
                    .iter()
                    .map(|f| f.units.last().unwrap().world_point(-overhang, -half).1)
                    .map(|y| -radius - half - y)
                    .fold(0.0, f64::max)
            };
            let here = swing(last.rear_overhang);
            let there = swing(last.rear_overhang + longer);
            println!("{id}: {here:.3} m, and {there:.3} m with the overhang of its row");
            assert!((there - here - less).abs() < 0.0075, "{id}: {here:.3} m");
        }
    }
}

/// With the plan that Figure 3 draws, read to scale, the truck sweeps as much as
/// the figure: `TRUCK_NARROWER` is the gap between the standard's drawing and its
/// dimensions. The figure draws the centre of the rear axles 0,43 m farther back.
/// In the six turns, the inner outline of that plan keeps within 0,11 m of the one
/// drawn.
#[test]
fn the_plan_of_figure_3_sweeps_wider() {
    let mut truck = vehicle("am-hhshn-camion");
    move_rear_axle(&mut truck, 0.43, 11.07);
    let t = half_turn(&truck);
    println!("truck: {:.4} m, {:.4} m wide", t.nearest, t.widest);
    assert!((t.nearest - 6.33).abs() < 0.0075, "{:.4} m", t.nearest);
    assert!((t.widest - 5.72).abs() < 0.0075, "{:.4} m", t.widest);
    let apart = farthest_from_its_figure("am-hhshn-camion", &truck);
    assert!((apart - 0.11).abs() < 0.0075, "{apart:.4} m");
}

/// Why the trailer does not hang where the plan of Figure 5 draws its coupling, at
/// the tail of the truck, 3,40 m behind its last axle. With the printed dimensions,
/// it would sweep 5,95 m there, 0,69 m less than the figure, and pass up to 0,77 m
/// farther from the centre than its inner outline, though half the width of its
/// inner trace would be 8,44 m, near the 8,50 m printed. That plan does not keep
/// the dimensions: it draws the centre of the rear axles of the truck 0,38 m
/// farther back, a drawbar of 3,60 m and a trailer of 8,55 m, with its rear axle
/// 4,95 m behind the front one, some 23 m in all and not 19,80. As drawn, it sweeps
/// 6,93 m, and its inner outlines keep within 0,17 m of those of the figure. Of the
/// two places where the standard draws the coupling, the library takes the one of
/// the side views, which gives the larger footprint.
#[test]
fn the_coupling_of_the_plan_sweeps_less() {
    let id = "am-hhshn-camion-remolque";
    let mut train = vehicle(id);
    // The last axle of the truck stands 0,70 m behind its equivalent one, and the
    // front axle of the trailer, 6,20 m behind that last one.
    train.units[0].hitch_from_rear_axle = Some(0.70 + 3.40);
    let towed = 6.20 - 3.40;
    let drawbar = &mut train.units[1];
    drawbar.towed_from_hitch = Some(towed);
    drawbar.rear_axle.position = towed;
    drawbar.length = towed + drawbar.rear_overhang;
    let t = half_turn(&train);
    let apart = farthest_from_its_figure(id, &train);
    println!(
        "at the tail: {:.4} m, {:.4} m wide, {apart:.4} m apart",
        t.half_widths[2], t.widest
    );
    assert!((t.widest - 5.95).abs() < 0.0075, "{:.4} m", t.widest);
    let inner = t.half_widths[2];
    assert!((inner - 8.44).abs() < 0.0075, "{inner:.4} m");
    assert!((apart - 0.77).abs() < 0.0075, "{apart:.4} m");

    move_rear_axle(&mut train, 0.38, 12.06);
    train.units[0].hitch_from_rear_axle = Some(train.units[0].rear_overhang);
    // The drawbar with its axle, and the box: from the coupling or the front axle
    // to the rear one, and what stands ahead and behind.
    for (unit, towed, ahead, behind) in [(1, 3.60, 0.0, 0.54), (2, 4.95, 1.215, 2.385)] {
        let u = &mut train.units[unit];
        u.towed_from_hitch = Some(towed);
        u.front_overhang = ahead;
        u.rear_axle.position = ahead + towed;
        u.rear_overhang = behind;
        u.length = ahead + towed + behind;
    }
    let t = half_turn(&train);
    let apart = farthest_from_its_figure(id, &train);
    println!("as drawn: {:.4} m wide, {apart:.4} m apart", t.widest);
    assert!((t.widest - 6.93).abs() < 0.0075, "{:.4} m", t.widest);
    assert!((apart - 0.17).abs() < 0.0075, "{apart:.4} m");
}

/// The bus turns on the second of its three axles: its figure draws the tyres of
/// the third one turned some 10° against the front ones, and those of the second
/// one along the body. Turning on the middle of both, 0,65 m farther back, it
/// would sweep 0,50 m more than the figure.
#[test]
fn the_bus_turns_on_the_second_of_its_axles() {
    let mut bus = vehicle("am-hhshn-bus");
    move_rear_axle(&mut bus, 0.65, 10.32);
    let t = half_turn(&bus);
    println!("{:.4} m wide", t.widest);
    assert!((t.widest - 6.89 - 0.50).abs() < 0.0075, "{:.4} m", t.widest);
}

/// The figure of the bus fits a wheelbase of 7,0 m, and not the 6,90 m of its
/// dimensions, and a circle of 9,36 m for the centre of its front axle, and not of
/// 9,43: with both, the model keeps within 0,06 m of the inner outline drawn in the
/// six turns, and sweeps the width of the figure.
#[test]
fn the_figure_of_the_bus_fits_a_longer_wheelbase() {
    let mut bus = vehicle("am-hhshn-bus");
    move_rear_axle(&mut bus, 0.10, 10.32);
    bus.max_steer = (bus.wheelbase() / 9.36).asin();
    let apart = farthest_from_its_figure("am-hhshn-bus", &bus);
    let widest = half_turn(&bus).widest;
    println!("{apart:.4} m apart, {widest:.4} m wide");
    assert!((apart - 0.06).abs() < 0.0075, "{apart:.4} m");
    assert!((widest - 6.91).abs() < 0.0075, "{widest:.4} m");
}

/// The outer and the inner radius that `v` sweeps in a steady turn with its first
/// rear axle on `rear`, its farthest corner and its nearest side.
fn ring(v: &Vehicle, rear: f64) -> (f64, f64) {
    let axles = steady_rear_axles(v, rear).expect("a circle that it can hold");
    let (mut outer, mut inner) = (0.0_f64, f64::INFINITY);
    for (r, u) in axles.iter().zip(&v.units) {
        let half = u.width / 2.0;
        let ahead = u.rear_axle.position;
        outer = outer.max((r + half).hypot(ahead.max(u.length - ahead)));
        inner = inner.min(r - half);
    }
    (outer, inner)
}

/// The tightest steady turn of `v` that `fits`: its outer and its inner radius. A
/// wider turn than one that fits also does.
fn tightest(v: &Vehicle, fits: impl Fn((f64, f64)) -> bool) -> (f64, f64) {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 400.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if fits(ring(v, middle)) {
            high = middle;
        } else {
            low = middle;
        }
    }
    ring(v, high)
}

/// Table 27: the radius of the inner edge of the carriageway of a one-lane ramp,
/// with no room to pass a stopped vehicle, and its width for the truck with
/// trailer («A 20»), in metres.
const RAMPS: [(f64, f64); 7] = [
    (15.0, 6.0),
    (25.0, 5.5),
    (30.0, 5.4),
    (40.0, 5.2),
    (50.0, 5.1),
    (60.0, 5.0),
    (150.0, 4.5),
];

/// Table 12: the radius of the main curve of a hairpin bend, taken on its centre
/// line, and the widths of the lanes inside it and outside it for the same
/// vehicle, in metres: a lane of 3,0 m and its widening. With the wider lanes of
/// the table, the sum is the same.
const HAIRPINS: [(f64, f64, f64); 8] = [
    (15.0, 6.5, 6.0),
    (20.0, 6.0, 5.75),
    (25.0, 5.75, 5.5),
    (30.0, 5.5, 5.4),
    (35.0, 5.4, 5.3),
    (40.0, 5.3, 5.2),
    (45.0, 5.2, 5.15),
    (50.0, 5.15, 5.1),
];

/// The least and the most room that the truck with trailer leaves free in those
/// lanes, in metres: in the inner lane of the 15 m hairpin and in the ramp of
/// 60 m. The tables give lanes, without saying how much room they leave.
const ROOM: (f64, f64) = (0.21, 1.74);

/// In a steady turn, the truck with trailer stays inside every lane that the
/// standard sizes for it.
#[test]
fn the_truck_with_trailer_fits_the_lanes_sized_for_it() {
    let v = vehicle("am-hhshn-camion-remolque");
    let inside = |r: f64| tightest(&v, |(outer, _)| outer >= r);
    let outside = |r: f64| tightest(&v, |(_, inner)| inner >= r);
    let mut rooms = Vec::new();
    for (r, width) in RAMPS {
        rooms.push((r, width, outside(r)));
    }
    for (r, inner_lane, outer_lane) in HAIRPINS {
        rooms.push((r, inner_lane, inside(r)));
        rooms.push((r, outer_lane, outside(r)));
    }
    let (mut least, mut most) = (f64::INFINITY, 0.0_f64);
    for (r, width, (outer, inner)) in rooms {
        let room = width - (outer - inner);
        println!("{r} m: sweeps {:.3} m of {width} m", outer - inner);
        (least, most) = (least.min(room), most.max(room));
    }
    println!("from {least:.4} to {most:.4} m free");
    assert!((least - ROOM.0).abs() < 0.0075, "{least:.4} m");
    assert!((most - ROOM.1).abs() < 0.0075, "{most:.4} m");
}

/// The semi-trailer cannot hold the circle of its radius: it is that of a short
/// turn, like the one of its figure. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(
            steady.is_none(),
            d.id == "am-hhshn-semirremolque",
            "{}",
            d.id
        );
    }
}
