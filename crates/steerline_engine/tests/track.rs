//! The Libre drag that follows the cursor path (`Law::Track`): the front
//! axle tracks the trail itself (its direction a little ahead and its
//! distance from it), so an S keeps its offset and the heading settles
//! without swinging. Drags recorded before keep the pure pursuit
//! (`Law::Pursuit`), which cuts a short S.

mod common;

use steerline_engine::path::{end_pose, sample, Click, Path, Pose, Segment, Solved};
use steerline_engine::pursuit::{solve_planned, Law, Pursuit, Settings};
use steerline_engine::Vehicle;

const BUS: &str = "aashto-bus-12";
const E12: &str = "yutong-e12";
const CAR: &str = "redevu-auto-579";
const O500U: &str = "mercedes-benz-o500u";

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

fn click(x: f64, y: f64) -> Click {
    Click { x, y }
}

fn segments(solved: Solved) -> Vec<Segment> {
    match solved {
        Solved::Segments(s) => s,
        other => panic!("expected segments, got {other:?}"),
    }
}

/// The cursor past a cone on the lane centre at x = 20: 1,5 m to its right
/// at the cone and back on the lane at x = 10 and x = 30, a smooth S.
fn cone(x: f64) -> f64 {
    let t = ((x - 10.0) / 20.0).clamp(0.0, 1.0);
    -1.5 * (std::f64::consts::PI * t).sin().powi(2)
}

/// A 3,25 m lane shift between x = 12 and x = 24, then straight.
fn lane(x: f64) -> f64 {
    let t = ((x - 12.0) / 12.0).clamp(0.0, 1.0);
    -3.25 * (3.0 * t * t - 2.0 * t * t * t)
}

/// The drag along `y(x)` from x = 0,05 to `to`, a cursor move every 5 cm,
/// recorded as the plugin does, and its click at the end.
fn dragged(v: &Vehicle, settings: Settings, to: f64, y: fn(f64) -> f64) -> (Pursuit, Click) {
    let mut p = Pursuit::new(v, ORIGIN, 0.0, settings);
    let n = (to / 0.05).round() as usize;
    for k in 1..=n {
        let x = 0.05 * k as f64;
        p.record(v, click(x, y(x)));
    }
    (p, click(to, y(to)))
}

/// The click planned on the recorded trail, checked against solving the
/// kept trail at once (the drive and a re-solved record agree).
fn driven(v: &Vehicle, settings: Settings, to: f64, y: fn(f64) -> f64) -> Vec<Segment> {
    let (p, last) = dragged(v, settings, to, y);
    let planned = p.plan(v, last);
    let incremental = segments(planned.solved(&p));
    let trail = &p.trail()[..planned.kept];
    let at_once = segments(solve_planned(v, ORIGIN, 0.0, trail, last, settings).0);
    assert_eq!(incremental, at_once, "{}", v.id);
    let end = end_pose(ORIGIN, &at_once);
    assert!((end.x - last.x).hypot(end.y - last.y) < 1e-9, "{end:?}");
    at_once
}

fn poses(segments: &[Segment]) -> Vec<Pose> {
    sample(
        &Path {
            start: ORIGIN,
            segments: segments.to_vec(),
        },
        0.05,
    )
}

fn tightest(segments: &[Segment]) -> f64 {
    segments
        .iter()
        .filter_map(|s| match *s {
            Segment::Arc { radius, .. } => Some(radius),
            _ => None,
        })
        .fold(f64::INFINITY, f64::min)
}

/// How often the curvature of the front axle changes sign along
/// `segments`; arcs wider than 1 km count as straight.
fn curvature_sign_changes(segments: &[Segment]) -> usize {
    let signs: Vec<f64> = segments
        .iter()
        .filter_map(|s| match *s {
            Segment::Arc { radius, sweep } if radius < 1000.0 => Some(sweep.signum()),
            _ => None,
        })
        .collect();
    signs.windows(2).filter(|w| w[0] != w[1]).count()
}

#[test]
fn a_dragged_s_around_a_cone_keeps_its_offset() {
    for id in [CAR, E12, BUS] {
        let v = common::vehicle(id);
        let s = driven(&v, Settings::track(&v, None), 50.0, cone);
        let p = poses(&s);
        let right = p.iter().map(|q| q.y).fold(f64::MAX, f64::min);
        let left = p.iter().map(|q| q.y).fold(f64::MIN, f64::max);
        assert!(right <= -1.45, "{id}: only {right:.3} m to the right");
        assert!(right >= -1.55, "{id}: {right:.3} m, past the cursor");
        assert!(left <= 0.05, "{id}: {left:.3} m to the left of the lane");
        assert!(tightest(&s) >= v.min_front_axle_radius() - 1e-9, "{id}");
        // Right into the S, left out of it, right to straighten: no more.
        assert!(
            curvature_sign_changes(&s) <= 2,
            "{id}: {} sign changes",
            curvature_sign_changes(&s)
        );
        let end = end_pose(ORIGIN, &s).heading.to_degrees();
        assert!(end.abs() < 1.0, "{id}: arrives at {end:.2}°");
    }
}

/// What drags recorded before do, and keep doing: the pure pursuit with
/// Ld = L cuts the same S.
#[test]
fn the_pursuit_of_old_drags_still_cuts_the_s() {
    for (id, cut) in [(CAR, -1.45), (BUS, -1.10)] {
        let v = common::vehicle(id);
        let s = driven(&v, Settings::new(&v, None, false), 50.0, cone);
        let right = poses(&s).iter().map(|q| q.y).fold(f64::MAX, f64::min);
        assert!(right > cut, "{id}: {right:.3}");
    }
}

/// The lane shift of the live test with the O 500 U: after the S the
/// heading settles on the new lane, less than 1° from 3 L after it on,
/// and changes sign at most twice; the click arrives on the lane.
#[test]
fn a_dragged_lane_shift_settles_without_swinging() {
    let v = common::vehicle(O500U);
    let s = driven(&v, Settings::track(&v, None), 60.0, lane);
    assert!(tightest(&s) >= v.min_front_axle_radius() - 1e-9);
    let settled = 24.0 + 3.0 * v.wheelbase();
    let mut pose = ORIGIN;
    let (mut flips, mut sign) = (0, 0.0);
    for segment in &s {
        pose = end_pose(pose, std::slice::from_ref(segment));
        let h = pose.heading.to_degrees();
        if pose.x >= settled {
            assert!(h.abs() < 1.0, "{h}° at x = {}", pose.x);
        }
        if pose.x >= 24.0 && h.abs() > 0.1 {
            if sign * h < 0.0 {
                flips += 1;
            }
            sign = h;
        }
    }
    assert!(flips <= 2, "{flips} sign changes");
    let deepest = poses(&s).iter().map(|q| q.y).fold(f64::MAX, f64::min);
    assert!(deepest >= -3.25 - 0.15, "{deepest}");
}

/// A cursor zigzagging tighter than the vehicle (steps of 0,3 m at ±60°)
/// never gives an arc tighter than the limit, and its click is reached.
#[test]
fn a_tight_zigzag_never_turns_tighter_than_the_limit() {
    for id in [O500U, E12, BUS, CAR] {
        let v = common::vehicle(id);
        let settings = Settings::track(&v, None);
        let mut p = Pursuit::new(&v, ORIGIN, 0.0, settings);
        let mut at = (0.0, 0.0);
        for k in 0..201 {
            let a = if k % 2 == 0 { 60.0f64 } else { -60.0 }.to_radians();
            at = (at.0 + 0.3 * a.cos(), at.1 + 0.3 * a.sin());
            p.record(&v, click(at.0, at.1));
        }
        let planned = p.plan(&v, click(at.0, at.1));
        let s = segments(planned.solved(&p));
        assert!(tightest(&s) >= v.min_front_axle_radius() - 1e-9, "{id}");
    }
}

/// The bay of the O 500 U: the cursor goes 8 m ahead and 2,5 m to the
/// right and on to 16 m; the bus enters the bay and ends on the click.
#[test]
fn a_dragged_bay_is_entered() {
    let v = common::vehicle(O500U);
    let settings = Settings::track(&v, None);
    let mut p = Pursuit::new(&v, ORIGIN, 0.0, settings);
    for k in 1..=200 {
        let t = k as f64 / 200.0;
        p.record(&v, click(8.0 * t, -2.5 * t));
    }
    for k in 1..=160 {
        p.record(&v, click(8.0 + 0.05 * k as f64, -2.5));
    }
    let last = click(16.0, -2.5);
    let s = segments(p.plan(&v, last).solved(&p));
    assert!(tightest(&s) >= v.min_front_axle_radius() - 1e-9);
    let end = end_pose(ORIGIN, &s);
    assert!((end.x - last.x).hypot(end.y - last.y) < 1e-9, "{end:?}");
    let deepest = poses(&s).iter().map(|q| q.y).fold(f64::MAX, f64::min);
    assert!(deepest <= -2.4, "{deepest}");
}

#[test]
fn track_settings_are_forward_with_the_vehicle_limit() {
    let v = common::vehicle(BUS);
    let s = Settings::track(&v, Some(30.0));
    assert_eq!(s.law, Law::Track);
    assert!(!s.reverse);
    assert_eq!(s.limit(&v), 30.0);
    assert_eq!(
        Settings::track(&v, Some(1.0)).limit(&v),
        v.min_front_axle_radius()
    );
    assert_eq!(Settings::new(&v, None, false).law, Law::Pursuit);
}

/// A small deterministic generator (64-bit LCG), for the jitter.
struct Lcg(u64);

impl Lcg {
    /// Uniform in [−1, 1).
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        2.0 * ((self.0 >> 11) as f64 / (1u64 << 53) as f64) - 1.0
    }
}

/// A hand moving the cursor straight along the lane, trembling up to 3 cm
/// to each side at every move: the front axle stays on the lane, within
/// 5 cm of it and 1° of its heading, without swinging.
#[test]
fn a_trembling_straight_cursor_gives_a_straight_path() {
    for id in [CAR, E12, BUS] {
        let v = common::vehicle(id);
        let settings = Settings::track(&v, None);
        let mut p = Pursuit::new(&v, ORIGIN, 0.0, settings);
        let mut rng = Lcg(0x5EED_2026_1129);
        for k in 1..=1000 {
            p.record(&v, click(0.05 * k as f64, 0.03 * rng.next()));
        }
        let last = click(50.0, 0.0);
        let s = segments(p.plan(&v, last).solved(&p));
        let worst = poses(&s).iter().map(|q| q.y.abs()).fold(0.0, f64::max);
        let turned = poses(&s)
            .iter()
            .map(|q| q.heading.to_degrees().abs())
            .fold(0.0, f64::max);
        assert!(worst <= 0.05, "{id}: {worst:.3} m off the lane");
        assert!(turned <= 1.0, "{id}: {turned:.2}°");
        let end = end_pose(ORIGIN, &s);
        assert!(
            (end.x - last.x).hypot(end.y - last.y) < 1e-9,
            "{id}: {end:?}"
        );
    }
}

/// The cone S of `a_dragged_s_around_a_cone_keeps_its_offset`, turned
/// 0,3 rad about the origin, with its points exactly on the curve: on the
/// straight parts the tracking error drops to rounding, and a step of
/// curvature 1e-16 (an arc of 4,5e15 m) used to stay in place, repeated up
/// to the 2 km of a click (8001 segments, 2048 m). It is a normal drag.
#[test]
fn a_drag_with_exact_points_off_the_axes_advances_on_its_straights() {
    let turn = 0.3f64;
    let (sin, cos) = turn.sin_cos();
    let rotated = |x: f64, y: f64| click(x * cos - y * sin, x * sin + y * cos);
    for id in [CAR, E12, BUS] {
        let v = common::vehicle(id);
        let settings = Settings::track(&v, None);
        let start = Pose {
            x: 0.0,
            y: 0.0,
            heading: turn,
        };
        let mut p = Pursuit::new(&v, start, 0.0, settings);
        for k in 1..=1000 {
            let x = 0.05 * k as f64;
            p.record(&v, rotated(x, cone(x)));
        }
        let last = rotated(50.0, 0.0);
        let s = segments(p.plan(&v, last).solved(&p));
        let travel: f64 = s.iter().map(steerline_engine::path::length).sum();
        assert!(travel < 51.0, "{id}: {travel:.1} m in {} segments", s.len());
        let end = end_pose(start, &s);
        assert!(
            (end.x - last.x).hypot(end.y - last.y) < 1e-9,
            "{id}: {end:?}"
        );
        // Back in the frame of the lane, the S keeps its offset.
        let right = sample(
            &Path {
                start,
                segments: s.clone(),
            },
            0.05,
        )
        .iter()
        .map(|q| -q.x * sin + q.y * cos)
        .fold(f64::MAX, f64::min);
        assert!(right <= -1.45, "{id}: {right:.3}");
    }
}
