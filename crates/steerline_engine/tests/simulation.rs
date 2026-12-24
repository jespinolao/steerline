mod common;

use std::f64::consts::FRAC_PI_2;

use steerline_engine::free::{solve_curve, FreeSteer, Steering};
use steerline_engine::kinematics::lead_steer_after;
use steerline_engine::path::{
    end_pose, fixed_arc_radius, length, solve_click, solve_fixed_arc, solve_tangent, Click, Path,
    Pose, Segment, Solved,
};
use steerline_engine::simulation::{
    simulate_with, DrawnStep, Simulated, SimulationOptions, INVALID_SETTINGS, INVALID_STEPS,
    MISS_TOLERANCE, NO_CURVE, REVERSE,
};
use steerline_engine::Vehicle;

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};
const COROLLA: &str = "ficha-automovil-toyota-corolla-hatch-2023";

fn click(x: f64, y: f64) -> Click {
    Click { x, y }
}

/// `simulate_with` with the default options.
fn simulate(
    v: &Vehicle,
    path: &Path,
    steps: &[DrawnStep],
    settings: &FreeSteer,
) -> Result<Simulated, &'static str> {
    simulate_with(v, path, steps, settings, &SimulationOptions::default())
}

/// A drawn click, with what the drawing gives for it.
struct Drawn {
    step: DrawnStep,
    /// Pose and wheel angle at the end of the click, if drawn.
    end: Option<(Pose, f64)>,
}

/// Draws `steps` from `start` as the plugin does (`geometry::solve_step`,
/// `steer_after` and `solve_path_clicks`): each click from where the
/// previous one left the vehicle, with its wheel angle; a refused click is
/// not drawn.
fn draw(v: &Vehicle, start: Pose, steps: &[(Click, Steering)]) -> (Path, Vec<Drawn>) {
    let (mut at, mut steer, mut travel) = (start, 0.0, 0.0);
    let mut path = Path {
        start,
        segments: Vec::new(),
    };
    let mut drawn = Vec::new();
    for &(click, steering) in steps {
        let solved = match steering {
            Steering::Arc => solve_click(at, click, v.min_front_axle_radius()),
            Steering::FixedArc { radius } => {
                solve_fixed_arc(at, click, fixed_arc_radius(v, radius))
            }
            Steering::Geometric { radius } => solve_tangent(at, click, fixed_arc_radius(v, radius)),
            // Sin rastro ni clic siguiente, los clics Libre son el arco tangente.
            Steering::Follow { radius }
            | Steering::Pursuit { radius }
            | Steering::Waypoint { radius }
            | Steering::Track { radius } => solve_tangent(at, click, fixed_arc_radius(v, radius)),
            Steering::Free(free) => {
                solve_curve(at, steer, click, v.wheelbase(), v.max_steer, &free)
            }
            Steering::Line => steerline_engine::line::solve(v, at, &[], click),
            Steering::Reverse(how) => steerline_engine::reverse::solve(v, at, steer, click, how),
        };
        let (s_end, end) = match solved {
            Solved::Segments(s) | Solved::Clamped { segments: s, .. } => {
                steer =
                    lead_steer_after(v.wheelbase(), at, steer, &s).clamp(-v.max_steer, v.max_steer);
                at = end_pose(at, &s);
                travel += s.iter().map(length).sum::<f64>();
                path.segments.extend(s);
                (Some(travel), Some((at, steer)))
            }
            Solved::Rejected(_) => (None, None),
        };
        drawn.push(Drawn {
            step: DrawnStep { click, s_end },
            end,
        });
    }
    (path, drawn)
}

/// A parking manoeuvre drawn in Libre with the Corolla: a right turn into
/// the bay at (5; −2,5), then twelve corrections, alternately left and
/// right, each from where the previous one ended: (angle off the heading,
/// distance). Every click is accepted (none is inside the minimum turning
/// circle).
const CORRECTIONS: [(f64, f64); 12] = [
    (25.0, 4.0),
    (20.0, 5.0),
    (30.0, 5.0),
    (10.0, 3.0),
    (25.0, 4.0),
    (5.0, 2.0),
    (20.0, 4.0),
    (2.0, 8.0),
    (30.0, 6.0),
    (10.0, 5.0),
    (25.0, 5.0),
    (5.0, 3.0),
];

/// Clicks of the parking manoeuvre missed at 5 km/h and 6 s.
const MISSED: [usize; 8] = [1, 2, 3, 4, 5, 6, 10, 11];
/// Clicks missed at 5 km/h and 6 s with a 0,2 m tolerance.
const WIDE_MISSED: [usize; 5] = [1, 2, 3, 4, 10];
/// Missed clicks at 5 km/h and 6 s for tolerances 0,01; 0,05; 0,2; 0,5 and 1 m.
const TOLERANCE_COUNTS: [usize; 5] = [9, 8, 5, 2, 2];
/// Deviation (m) of the parking manoeuvre at 5 km/h and 6 s.
const DEFAULT_DEVIATION: f64 = 0.971;
/// Bound (m) on the deviation of the parking manoeuvre at 1 km/h and 0,5 s,
/// where nothing limits the wheel (the spec asks for 0,05 m; it is 1,8e-5 m,
/// the discretisation of the playback).
const SLOW_DEVIATION: f64 = 1e-4;

fn parking() -> (Vehicle, Path, Vec<Drawn>) {
    let v = common::vehicle(COROLLA);
    let min = v.min_front_axle_radius();
    let mut clicks = vec![click(5.0, -2.5)];
    let first = solve_tangent(ORIGIN, clicks[0], min);
    let Solved::Segments(s) = first else {
        panic!("{first:?}")
    };
    let mut at = end_pose(ORIGIN, &s);
    for (i, &(deg, dist)) in CORRECTIONS.iter().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = at.heading + side * deg.to_radians();
        let c = click(at.x + dist * a.cos(), at.y + dist * a.sin());
        let solved = solve_tangent(at, c, min);
        let Solved::Segments(s) = solved else {
            panic!("{deg}° {dist} m: {solved:?}")
        };
        at = end_pose(at, &s);
        clicks.push(c);
    }
    let geometric = Steering::Geometric { radius: None };
    let steps: Vec<_> = clicks.iter().map(|&c| (c, geometric)).collect();
    let (path, drawn) = draw(&v, ORIGIN, &steps);
    assert_eq!(drawn.len(), 13);
    assert!(drawn.iter().all(|d| d.step.s_end.is_some()));
    (v, path, drawn)
}

fn slow_fast_steering() -> FreeSteer {
    FreeSteer {
        speed_kmh: 1.0,
        lock_to_lock_s: 0.5,
        ..FreeSteer::default()
    }
}

fn run(v: &Vehicle, path: &Path, drawn: &[Drawn], settings: &FreeSteer) -> Simulated {
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    simulate(v, path, &steps, settings).expect("valid settings")
}

fn distance(a: Pose, b: Pose) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// (length, from, to) of every segment of `r`, which are all transitions.
fn steers(r: &Simulated) -> Vec<(f64, f64, f64)> {
    r.stretches
        .iter()
        .flat_map(|s| &s.segments)
        .map(|seg| match *seg {
            Segment::Transition {
                length,
                from_steer,
                to_steer,
                ..
            } => (length, from_steer, to_steer),
            other => panic!("not a transition: {other:?}"),
        })
        .collect()
}

#[test]
fn slow_fast_steering_follows_the_drawn_path() {
    let (v, path, drawn) = parking();
    let r = run(&v, &path, &drawn, &slow_fast_steering());
    assert!(r.missed.is_empty(), "{:?}", r.missed);
    assert!(r.miss_lines.is_empty());
    assert!(r.limited.is_empty(), "{:?}", r.limited);
    assert_eq!(r.stretches.len(), 1);
    assert!(r.deviation < SLOW_DEVIATION, "{}", r.deviation);
}

#[test]
fn the_parking_path_is_limited_at_road_speed() {
    let (v, path, drawn) = parking();
    let r = run(&v, &path, &drawn, &FreeSteer::default());
    assert!(!r.limited.is_empty());
    assert_eq!(r.missed, MISSED);
    assert_eq!(r.miss_lines.len(), r.missed.len());
    for (&i, &(_, c)) in r.missed.iter().zip(&r.miss_lines) {
        assert_eq!(c, drawn[i].step.click);
    }
    assert!(
        (r.deviation - DEFAULT_DEVIATION).abs() < 1e-3,
        "{}",
        r.deviation
    );
}

#[test]
fn a_path_with_reverse_segments_is_not_simulated() {
    let v = common::vehicle(COROLLA);
    let forward = Segment::Straight { length: 20.0 };
    let back = Segment::Reverse {
        rear_ratio: 0.0,
        length: 8.0,
        curvature: 0.0,
        wheelbase: v.wheelbase(),
        from_steer: 0.0,
        frame: None,
    };
    let path = Path {
        start: ORIGIN,
        segments: vec![forward, back],
    };
    let steps = [
        DrawnStep {
            click: click(20.0, 0.0),
            s_end: Some(20.0),
        },
        DrawnStep {
            click: click(20.0 - v.wheelbase() - 8.0, 0.0),
            s_end: Some(28.0),
        },
    ];
    for options in [
        SimulationOptions::default(),
        SimulationOptions {
            miss_tolerance: 1.0,
        },
    ] {
        assert_eq!(
            simulate_with(&v, &path, &steps, &FreeSteer::default(), &options).unwrap_err(),
            REVERSE
        );
    }
    assert_eq!(
        simulate(&v, &path, &steps, &FreeSteer::default()).unwrap_err(),
        REVERSE
    );
}

#[test]
fn a_straight_path_simulates_exactly() {
    let v = common::vehicle(COROLLA);
    let steps = [
        (click(30.0, 0.0), Steering::Arc),
        // Behind the vehicle: not drawn, and skipped.
        (click(-50.0, 0.0), Steering::Arc),
        (click(42.5, 0.0), Steering::Geometric { radius: None }),
    ];
    let (path, drawn) = draw(&v, ORIGIN, &steps);
    assert!(drawn[1].step.s_end.is_none());
    let r = run(&v, &path, &drawn, &FreeSteer::default());
    assert!(r.missed.is_empty() && r.limited.is_empty());
    assert_eq!(r.stretches.len(), 1);
    let end = end_pose(r.stretches[0].start, &r.stretches[0].segments);
    assert!(distance(end, Pose { x: 42.5, ..ORIGIN }) < 1e-9);
    assert!(r.deviation < 1e-9, "{}", r.deviation);
}

#[test]
fn arcs_and_fixed_arcs_are_reached_with_slow_fast_steering() {
    // A fixed-radius arc ends off its click: a click is missed only when the
    // simulation strays from where the drawing went.
    let v = common::vehicle(COROLLA);
    let steps = [
        (click(10.0, 2.0), Steering::Arc),
        (click(20.0, 10.0), Steering::FixedArc { radius: None }),
        (click(25.0, 30.0), Steering::FixedArc { radius: Some(12.0) }),
        (click(26.0, 33.0), Steering::Arc),
    ];
    let (path, drawn) = draw(&v, ORIGIN, &steps);
    let off = |i: usize| {
        let (end, _) = drawn[i].end.unwrap();
        (end.x - steps[i].0.x).hypot(end.y - steps[i].0.y)
    };
    assert!(off(1) > 1.0 && off(2) > 1.0, "{} {}", off(1), off(2));
    let r = run(&v, &path, &drawn, &slow_fast_steering());
    assert!(r.missed.is_empty(), "{:?}", r.missed);
    assert!(r.limited.is_empty(), "{:?}", r.limited);
    assert!(r.deviation < 1e-4, "{}", r.deviation);
}

/// Arco and Recto clicks are played back under the same limits as Libre
/// ones: a minimum-radius Arco after a straight asks the wheel to turn
/// faster than 6 s lock to lock allows at 5 km/h, and is exact with a fast
/// wheel at 1 km/h.
#[test]
fn a_minimum_radius_arco_is_limited_at_the_defaults_and_exact_when_slow_and_fast() {
    let v = common::vehicle(COROLLA);
    let steps = [
        (click(10.0, 0.0), Steering::Arc),
        (click(15.0, 10.0), Steering::FixedArc { radius: None }),
        (click(15.0, 30.0), Steering::Arc),
    ];
    let (path, drawn) = draw(&v, ORIGIN, &steps);
    assert!(drawn.iter().all(|d| d.step.s_end.is_some()));
    let turn = &path.segments[1];
    assert!(
        matches!(*turn, Segment::Arc { radius, .. } if (radius - v.min_front_axle_radius()).abs() < 1e-9),
        "{turn:?}"
    );
    let at_defaults = run(&v, &path, &drawn, &FreeSteer::default());
    assert!(
        !at_defaults.limited.is_empty(),
        "the wheel is limited (red)"
    );
    assert!(at_defaults.deviation > 0.05, "{}", at_defaults.deviation);
    let slow = run(&v, &path, &drawn, &slow_fast_steering());
    assert!(slow.missed.is_empty(), "{:?}", slow.missed);
    assert!(slow.limited.is_empty(), "{:?}", slow.limited);
    assert!(slow.deviation < 1e-4, "{}", slow.deviation);
}

#[test]
fn the_speed_radius_caps_the_wheel() {
    // A 15 m arc at 30 km/h: the table gives a speed radius of about 25 m.
    // The wheel turns fast enough (0,5 s), so only the speed caps it.
    let v = common::vehicle(COROLLA);
    let settings = FreeSteer {
        speed_kmh: 30.0,
        lock_to_lock_s: 0.5,
        ..FreeSteer::default()
    };
    let speed_radius = settings.speed_radius();
    assert!(speed_radius > 20.0, "{speed_radius}");
    let limit = (v.wheelbase() / speed_radius).asin();
    let segments = vec![
        Segment::Straight { length: 10.0 },
        Segment::Arc {
            radius: 15.0,
            sweep: -FRAC_PI_2,
        },
        Segment::Straight { length: 20.0 },
    ];
    let path = Path {
        start: ORIGIN,
        segments: segments.clone(),
    };
    let mut steps = Vec::new();
    let mut travel = 0.0;
    for k in 1..=segments.len() {
        let e = end_pose(ORIGIN, &segments[..k]);
        travel += length(&segments[k - 1]);
        steps.push(DrawnStep {
            click: click(e.x, e.y),
            s_end: Some(travel),
        });
    }
    let r = simulate(&v, &path, &steps, &settings).unwrap();
    let arc = (10.0, 10.0 + 15.0 * FRAC_PI_2);
    assert!(
        r.limited
            .iter()
            .any(|&(_, from, to)| from < arc.1 && to > arc.0),
        "{:?}",
        r.limited
    );
    let widest = steers(&r)
        .iter()
        .map(|&(_, a, b)| a.abs().max(b.abs()))
        .fold(0.0, f64::max);
    assert!(widest <= limit + 1e-12, "{widest} > {limit}");
    assert!(
        widest > limit - 1e-9,
        "the cap is reached: {widest} < {limit}"
    );
}

#[test]
fn the_wheel_never_turns_faster_than_the_rate() {
    let (v, path, drawn) = parking();
    let settings = FreeSteer::default();
    let r = run(&v, &path, &drawn, &settings);
    let rate = settings.rate(v.max_steer);
    for (length, from, to) in steers(&r) {
        assert!((to - from).abs() <= rate * length + 1e-9);
    }
}

#[test]
fn a_missed_click_restarts_at_the_drawn_pose() {
    let (v, path, drawn) = parking();
    let r = run(&v, &path, &drawn, &FreeSteer::default());
    assert!(!r.missed.is_empty());
    // The stretch after a missed click starts at that click's drawn end,
    // with the drawn wheel angle there.
    let mut restarts = 0;
    for &i in &r.missed {
        let Some(next) = (i + 1..drawn.len()).find(|j| !r.missed.contains(j)) else {
            continue;
        };
        let (end, steer) = drawn[next - 1].end.unwrap();
        let stretch = r
            .stretches
            .iter()
            .find(|s| distance(s.start, end) < 1e-9)
            .unwrap_or_else(|| panic!("no stretch starts at the end of click {}", next - 1));
        let Segment::Transition { from_steer, .. } = stretch.segments[0] else {
            panic!("{:?}", stretch.segments[0]);
        };
        assert!((from_steer - steer).abs() < 1e-3, "{from_steer} {steer}");
        restarts += 1;
    }
    assert!(restarts > 0);
    assert_eq!(r.stretches.len(), restarts + 1);
}

#[test]
fn a_miss_line_runs_from_the_simulated_pose_to_the_click() {
    let (v, path, drawn) = parking();
    let r = run(&v, &path, &drawn, &FreeSteer::default());
    let (from, to) = r.miss_lines[0];
    let first = &r.stretches[0];
    assert!(distance(from, end_pose(first.start, &first.segments)) < 1e-12);
    assert_eq!(to, drawn[r.missed[0]].step.click);
}

#[test]
fn a_speed_that_allows_no_curve_is_refused() {
    let (v, path, drawn) = parking();
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    let no_grip = FreeSteer {
        superelevation: -0.10,
        friction: Some(0.05),
        ..FreeSteer::default()
    };
    assert_eq!(simulate(&v, &path, &steps, &no_grip), Err(NO_CURVE));
    let stopped = FreeSteer {
        speed_kmh: 0.0,
        ..FreeSteer::default()
    };
    assert_eq!(simulate(&v, &path, &steps, &stopped), Err(INVALID_SETTINGS));
}

#[test]
fn settings_must_be_positive_and_finite() {
    let (v, path, drawn) = parking();
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    let bad = [
        (-5.0, -6.0), // the signs would cancel in the rate
        (-5.0, 6.0),
        (5.0, -6.0),
        (5.0, 0.0),
        (f64::NAN, 6.0),
        (5.0, f64::INFINITY),
    ];
    for (speed_kmh, lock_to_lock_s) in bad {
        let settings = FreeSteer {
            speed_kmh,
            lock_to_lock_s,
            ..FreeSteer::default()
        };
        assert_eq!(
            simulate(&v, &path, &steps, &settings),
            Err(INVALID_SETTINGS),
            "{speed_kmh} km/h, {lock_to_lock_s} s"
        );
    }
}

#[test]
fn click_ends_must_be_finite_increasing_and_within_the_path() {
    let (v, path, drawn) = parking();
    let total: f64 = path.segments.iter().map(length).sum();
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    let with = |i: usize, s_end: f64| {
        let mut s = steps.clone();
        s[i].s_end = Some(s_end);
        simulate(&v, &path, &s, &FreeSteer::default())
    };
    let middle = steps[5].s_end.unwrap();
    assert_eq!(with(0, -1.0), Err(INVALID_STEPS));
    assert_eq!(with(0, f64::NAN), Err(INVALID_STEPS));
    assert_eq!(with(12, f64::INFINITY), Err(INVALID_STEPS));
    // Huge: refused before any grid is built.
    assert_eq!(with(12, 1e15), Err(INVALID_STEPS));
    assert_eq!(with(12, total + 1e-5), Err(INVALID_STEPS));
    // The sum of the clicks and that of the segments differ by nanometres on a
    // path of kilometres.
    assert!(with(12, total + 5e-9).is_ok());
    // Decreasing.
    assert_eq!(with(6, middle - 0.5), Err(INVALID_STEPS));
    // The real total, up to rounding, is accepted.
    assert!(with(12, total + 1e-10).is_ok());
}

fn run_with(
    v: &Vehicle,
    path: &Path,
    drawn: &[Drawn],
    settings: &FreeSteer,
    options: &SimulationOptions,
) -> Simulated {
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    simulate_with(v, path, &steps, settings, options).expect("valid settings")
}

#[test]
fn the_default_options_reproduce_the_plain_simulation_exactly() {
    let (v, path, drawn) = parking();
    let options = SimulationOptions::default();
    assert_eq!(options.miss_tolerance, MISS_TOLERANCE);
    for settings in [FreeSteer::default(), slow_fast_steering()] {
        assert_eq!(
            run_with(&v, &path, &drawn, &settings, &options),
            run(&v, &path, &drawn, &settings)
        );
    }
}

#[test]
fn the_miss_tolerance_decides_which_clicks_are_missed() {
    let (v, path, drawn) = parking();
    let at = |miss_tolerance: f64| {
        let options = SimulationOptions { miss_tolerance };
        run_with(&v, &path, &drawn, &FreeSteer::default(), &options)
    };
    assert_eq!(at(MISS_TOLERANCE).missed, MISSED);
    assert_eq!(at(0.2).missed, WIDE_MISSED);
}

#[test]
fn a_wider_miss_tolerance_never_misses_more_clicks() {
    let (v, path, drawn) = parking();
    let counts: Vec<usize> = [0.01, 0.05, 0.2, 0.5, 1.0]
        .iter()
        .map(|&miss_tolerance| {
            let options = SimulationOptions { miss_tolerance };
            run_with(&v, &path, &drawn, &FreeSteer::default(), &options)
                .missed
                .len()
        })
        .collect();
    assert_eq!(counts, TOLERANCE_COUNTS, "{counts:?}");
    assert!(counts.windows(2).all(|w| w[1] <= w[0]), "{counts:?}");
    assert!(counts[0] > counts[4]);
}

#[test]
fn the_miss_tolerance_must_be_positive_and_finite() {
    let (v, path, drawn) = parking();
    let steps: Vec<_> = drawn.iter().map(|d| d.step).collect();
    for miss_tolerance in [0.0, -0.05, f64::NAN, f64::INFINITY] {
        let options = SimulationOptions { miss_tolerance };
        assert_eq!(
            simulate_with(&v, &path, &steps, &FreeSteer::default(), &options),
            Err(INVALID_SETTINGS)
        );
    }
}
