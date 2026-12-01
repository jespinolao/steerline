//! The Libre click re-solved once the next click is known
//! (`path::solve_waypoint`): it reaches its point with the heading closest to
//! the waypoint tangent, the direction from the point before to the point
//! after, with one or two arcs (an S when needed) no tighter than the limit.

mod common;

use steerline_engine::path::{
    end_pose, solve_arrival, solve_tangent, solve_waypoint, Click, Pose, Segment, Solved,
    INSIDE_CIRCLE,
};

const BUS: &str = "aashto-bus-12";
const CAR: &str = "redevu-auto-579";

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

fn min_radius(id: &str) -> f64 {
    common::vehicle(id).min_front_axle_radius()
}

/// The harmonic mean radius an S of `id` needs at its inflection
/// (`FreeSteer::reversal_radius` at the default steering rate).
fn reversal(id: &str) -> f64 {
    let v = common::vehicle(id);
    steerline_engine::free::FreeSteer::default().reversal_radius(v.front_steer_limit())
}

fn miss(at: Pose, s: &[Segment], c: Click) -> f64 {
    let e = end_pose(at, s);
    (e.x - c.x).hypot(e.y - c.y)
}

/// The tightest arc of `s` (∞ without arcs).
fn tightest(s: &[Segment]) -> f64 {
    s.iter()
        .filter_map(|seg| match *seg {
            Segment::Arc { radius, .. } => Some(radius),
            _ => None,
        })
        .fold(f64::INFINITY, f64::min)
}

/// The signs of the arcs of `s`, in order (+1 left, −1 right).
fn turns(s: &[Segment]) -> Vec<f64> {
    s.iter()
        .filter_map(|seg| match *seg {
            Segment::Arc { sweep, .. } => Some(sweep.signum()),
            _ => None,
        })
        .collect()
}

fn reached(solved: &Solved) -> bool {
    matches!(solved, Solved::Segments(_))
}

#[test]
fn a_waypoint_reaches_its_click_parallel_to_the_lane_with_an_s() {
    // Right of a cone, 12 m ahead and 1,5 m to the right, then back on the
    // lane at 20 m: the waypoint tangent is the lane, 0°. The S of two equal
    // arcs that does it needs R = (12² + 1,5²) / (4 · 1,5) = 24,375 m.
    let r = min_radius(BUS);
    let c = click(12.0, -1.5);
    let s = segments(solve_waypoint(
        ORIGIN,
        c,
        click(20.0, 0.0),
        r,
        r,
        reversal(BUS),
    ));
    assert!(miss(ORIGIN, &s, c) < 1e-9, "{s:?}");
    let end = end_pose(ORIGIN, &s);
    assert!(end.heading.abs() < 1e-6, "{}", end.heading.to_degrees());
    assert!(tightest(&s) >= r - 1e-9, "{s:?}");
    assert_eq!(turns(&s), [-1.0, 1.0], "right, then left: {s:?}");
}

#[test]
fn the_return_click_the_tangent_arc_refuses_is_reached_after_the_s() {
    let r = min_radius(BUS);
    let (c, next) = (click(12.0, -1.5), click(20.0, 0.0));
    // Today: one tangent arc to the cone leaves the bus turned −14,3° and
    // the point back on the lane falls inside its turning circle.
    let plain = segments(solve_tangent(ORIGIN, c, r));
    let turned = end_pose(ORIGIN, &plain);
    assert!(
        (turned.heading.to_degrees() + 14.25).abs() < 0.01,
        "{turned:?}"
    );
    assert_eq!(
        solve_tangent(turned, next, r),
        Solved::Rejected(INSIDE_CIRCLE)
    );
    // With the S, the bus is parallel to the lane at the cone and reaches it.
    let s = segments(solve_waypoint(ORIGIN, c, next, r, r, reversal(BUS)));
    let back = segments(solve_tangent(end_pose(ORIGIN, &s), next, r));
    let mut all = s.clone();
    all.extend(back);
    assert!(miss(ORIGIN, &all, next) < 1e-9);
    assert!(tightest(&all) >= r - 1e-9);
}

#[test]
fn an_unreachable_parallel_arrival_takes_the_closest_feasible_heading() {
    // 8 m ahead and 1,5 m to the right the bus cannot arrive parallel: the S
    // would need R = (8² + 1,5²) / 6 = 11,04 m < 11,53 m. It arrives with the
    // heading closest to 0° that it can, on its minimum radius.
    let r = min_radius(BUS);
    let (c, next) = (click(8.0, -1.5), click(16.0, 0.0));
    let plain = end_pose(ORIGIN, &segments(solve_tangent(ORIGIN, c, r))).heading;
    assert!(
        (plain.to_degrees() + 21.24).abs() < 0.01,
        "{}",
        plain.to_degrees()
    );
    let s = segments(solve_waypoint(ORIGIN, c, next, r, r, reversal(BUS)));
    assert!(miss(ORIGIN, &s, c) < 1e-9);
    let heading = end_pose(ORIGIN, &s).heading;
    assert!(
        heading > plain && heading < -1e-3,
        "{}",
        heading.to_degrees()
    );
    assert!((tightest(&s) - r).abs() < 1e-6, "{} / {r}", tightest(&s));
    // A tenth of a degree closer to the lane is out of reach.
    assert!(reached(&solve_arrival(
        ORIGIN,
        c,
        heading,
        r,
        reversal(BUS)
    )));
    assert!(!reached(&solve_arrival(
        ORIGIN,
        c,
        heading + 0.1f64.to_radians(),
        r,
        reversal(BUS)
    )));
    // And the point back on the lane, refused today, is reached.
    let turned = Pose {
        heading: plain,
        x: c.x,
        y: c.y,
    };
    assert!(!reached(&solve_tangent(turned, next, r)));
    assert!(reached(&solve_tangent(end_pose(ORIGIN, &s), next, r)));
}

#[test]
fn a_waypoint_never_refuses_what_the_tangent_arc_accepts() {
    for id in [BUS, CAR] {
        let r = min_radius(id);
        let (mut both, mut rescued) = (0, 0);
        for ahead in [3.0, 6.0, 10.0, 16.0, 25.0] {
            for side in [-6.0, -3.0, -1.5, -0.5, 0.0, 0.7, 2.0, 5.0] {
                let c = click(ahead, side);
                let Solved::Segments(plain) = solve_tangent(ORIGIN, c, r) else {
                    continue;
                };
                let arrival = end_pose(ORIGIN, &plain);
                for (fwd, lat) in [
                    (4.0, 0.0),
                    (8.0, 1.5),
                    (8.0, -1.5),
                    (15.0, 4.0),
                    (3.0, -2.0),
                ] {
                    let next = click(c.x + fwd, c.y + lat);
                    let ctx = format!("{id} ({ahead}; {side}) → ({}; {})", next.x, next.y);
                    let solved = solve_waypoint(ORIGIN, c, next, r, r, reversal(id));
                    let s = segments(solved);
                    assert!(miss(ORIGIN, &s, c) < 1e-9, "{ctx}: {s:?}");
                    assert!(tightest(&s) >= r - 1e-9, "{ctx}: {s:?}");
                    let then = solve_tangent(end_pose(ORIGIN, &s), next, r);
                    let today = solve_tangent(arrival, next, r);
                    if reached(&today) {
                        both += 1;
                        assert!(reached(&then), "{ctx}: {then:?}");
                        // Never a sharper turn toward the next point.
                        let turn = |solved: Solved| {
                            segments(solved)
                                .iter()
                                .map(|seg| match *seg {
                                    Segment::Arc { sweep, .. } => sweep.abs(),
                                    _ => 0.0,
                                })
                                .sum::<f64>()
                        };
                        assert!(turn(then.clone()) <= turn(today) + 1e-9, "{ctx}");
                    } else if reached(&then) {
                        rescued += 1;
                    }
                }
            }
        }
        assert!(both > 50, "{id}: {both}");
        assert!(rescued > 0, "{id}: no click refused today is reached");
    }
}

#[test]
fn a_waypoint_whose_tangent_is_the_arrival_of_the_tangent_arc_is_that_arc() {
    let r = min_radius(CAR);
    let c = click(10.0, 2.0);
    let plain = solve_tangent(ORIGIN, c, r);
    let arrival = end_pose(ORIGIN, &segments(plain.clone())).heading;
    // The point after lies on the line from the origin with that heading.
    let next = click(40.0 * arrival.cos(), 40.0 * arrival.sin());
    assert_eq!(solve_waypoint(ORIGIN, c, next, r, r, reversal(CAR)), plain);
}

#[test]
fn an_arrival_ends_at_the_click_with_its_heading() {
    let r = min_radius(CAR);
    let c = click(15.0, 3.0);
    for degrees in [-10.0f64, 0.0, 10.0, 21.8, 30.0] {
        let heading = degrees.to_radians();
        let s = segments(solve_arrival(ORIGIN, c, heading, r, 0.0));
        assert!(miss(ORIGIN, &s, c) < 1e-9, "{degrees}: {s:?}");
        let end = end_pose(ORIGIN, &s).heading;
        assert!(
            (end - heading).abs() < 1e-9,
            "{degrees}: {}",
            end.to_degrees()
        );
        assert!(tightest(&s) >= r - 1e-9, "{degrees}: {s:?}");
    }
    // Arriving at 90° to the left, 3 m off, is tighter than the car.
    assert!(!reached(&solve_arrival(
        ORIGIN,
        c,
        90f64.to_radians(),
        r,
        0.0
    )));
}

/// After a quarter turn to the right, a click straight ahead on the new
/// heading: the tangent arc already arrives lined up with it, and the
/// waypoint tangent (from the start to the next point, −66,5° with the
/// Yutong E12) would only add an S. It keeps the tangent arc.
#[test]
fn a_next_point_straight_ahead_of_the_arrival_keeps_the_tangent_arc() {
    let r = min_radius("yutong-e12");
    let c = click(r + 3.0, -(r + 3.0));
    let plain = solve_tangent(ORIGIN, c, r);
    let arrival = end_pose(ORIGIN, &segments(plain.clone()));
    assert!((arrival.heading.to_degrees() + 90.0).abs() < 1e-9);
    let next = click(
        arrival.x + 15.0 * arrival.heading.cos(),
        arrival.y + 15.0 * arrival.heading.sin(),
    );
    assert_eq!(
        solve_waypoint(ORIGIN, c, next, r, r, reversal("yutong-e12")),
        plain
    );
}

/// The steer of the drawn path (`kinematics::simulate`, at its stored
/// frames) at an S arrival never changes faster than the engine's default
/// steering rate, 5 km/h with 6 s lock to lock (`FreeSteer::default`): the
/// wheels go from one side to the other no faster than a driver can turn
/// them. Before this bound the car's S to a cone 8 m ahead turned its
/// wheels at 0,151 rad/m just after the inflection, over the 0,133 rad/m
/// it can.
#[test]
fn the_steer_at_an_s_inflection_turns_no_faster_than_the_default_rate() {
    use steerline_engine::free::FreeSteer;
    use steerline_engine::kinematics::simulate;
    use steerline_engine::path::Path;
    for id in [CAR, "yutong-e12", BUS] {
        let v = common::vehicle(id);
        let r = v.min_front_axle_radius();
        let lock = v.front_steer_limit();
        let rate = FreeSteer::default().rate(lock);
        let reversal = FreeSteer::default().reversal_radius(lock);
        for (a, b) in [(8.0, 8.0), (10.0, 6.0), (12.0, 8.0), (20.0, 20.0)] {
            let ctx = format!("{id} ({a}; -1,5) → ({}; 0)", a + b);
            let c = click(a, -1.5);
            let s = segments(solve_waypoint(ORIGIN, c, click(a + b, 0.0), r, r, reversal));
            assert!(miss(ORIGIN, &s, c) < 1e-9, "{ctx}");
            let frames = simulate(
                &v,
                &Path {
                    start: ORIGIN,
                    segments: s.clone(),
                },
                0.05,
            );
            let worst = frames
                .windows(2)
                .map(|w| ((w[1].steer - w[0].steer) / (w[1].s - w[0].s)).abs())
                .fold(0.0, f64::max);
            assert!(
                worst <= rate + 1e-9,
                "{ctx}: {worst:.4} > {rate:.4} rad/m: {s:?}"
            );
        }
    }
}

/// Where the bound at the inflection binds (cars, motorcycles), the best S
/// can be a straight joined to an arc. Its nearly straight arc used to come
/// out with a radius of 1e12 to 2e13 m, whose end `end_pose` cannot place
/// exactly: the car below missed its click by 3,2 mm.
#[test]
fn an_s_with_a_nearly_straight_arc_still_ends_on_its_click() {
    let r = min_radius(CAR);
    let at = Pose {
        x: -0.61,
        y: -4.74,
        heading: 2.974,
    };
    let (c, next) = (click(-37.17, 6.31), click(-48.04, 42.16));
    let s = segments(solve_waypoint(at, c, next, r, r, reversal(CAR)));
    assert!(miss(at, &s, c) < 1e-6, "{} m: {s:?}", miss(at, &s, c));
    assert!(tightest(&s) >= r - 1e-9);
}

/// A small fuzz of waypoints with the car, a motorcycle and the 12 m bus:
/// every click is reached within a micrometre.
#[test]
fn every_fuzzed_waypoint_ends_on_its_click() {
    let mut seed = 0x5EED_2026_1130u64;
    let mut next_f = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for id in [CAR, "ficha-moto-honda-pcx160", BUS] {
        let r = min_radius(id);
        let bound = reversal(id);
        let (mut reached_count, mut on_tangent) = (0, 0);
        for k in 0..1200 {
            // Half the cases with chords of 3 to 48 m, half of 100 to 300 m.
            let (base, spread) = if k % 2 == 0 {
                (3.0, 45.0)
            } else {
                (100.0, 200.0)
            };
            let at = Pose {
                x: 20.0 * next_f() - 10.0,
                y: 20.0 * next_f() - 10.0,
                heading: std::f64::consts::TAU * next_f(),
            };
            let (d1, b1) = (base + spread * next_f(), 2.6 * next_f() - 1.3);
            let c = click(
                at.x + d1 * (at.heading + b1).cos(),
                at.y + d1 * (at.heading + b1).sin(),
            );
            let (d2, b2) = (base + spread * next_f(), std::f64::consts::TAU * next_f());
            let next = click(c.x + d2 * b2.cos(), c.y + d2 * b2.sin());
            let ctx = format!("{id}: {at:?} → {c:?} → {next:?}");
            let Solved::Segments(s) = solve_waypoint(at, c, next, r, r, bound) else {
                continue;
            };
            reached_count += 1;
            let m = miss(at, &s, c);
            assert!(m < 1e-6, "{ctx}: {m} m, {s:?}");
            assert!(tightest(&s) >= r - 1e-9, "{ctx}: {s:?}");
            // When the waypoint tangent itself is reachable, keeps `next`
            // reachable and turns less toward it than the tangent arc, it is
            // the arrival.
            let tangent = (next.y - at.y).atan2(next.x - at.x);
            if let Solved::Segments(t) = solve_arrival(at, c, tangent, r, bound) {
                let turn = |from: Pose| match solve_tangent(from, next, r) {
                    Solved::Segments(s) => Some(s.iter().map(turned).sum::<f64>()),
                    _ => None,
                };
                let plain = segments(solve_tangent(at, c, r));
                let better = match (turn(end_pose(at, &t)), turn(end_pose(at, &plain))) {
                    (Some(new), Some(old)) => new < old,
                    (Some(_), None) => true,
                    _ => false,
                };
                if better {
                    on_tangent += 1;
                    let off = angle_between(end_pose(at, &s).heading, tangent);
                    assert!(
                        off < 1e-6,
                        "{ctx}: arrives {off:e} rad off its tangent, {s:?}"
                    );
                }
            }
        }
        assert!(reached_count > 400, "{id}: {reached_count}");
        assert!(on_tangent > 50, "{id}: {on_tangent}");
    }
}

/// How much `seg` turns, in absolute value (0 for a straight).
fn turned(seg: &Segment) -> f64 {
    match *seg {
        Segment::Arc { sweep, .. } => sweep.abs(),
        _ => 0.0,
    }
}

/// The angle (rad, 0 to π) between two headings.
fn angle_between(a: f64, b: f64) -> f64 {
    (a - b).sin().atan2((a - b).cos()).abs()
}

/// Every arrival that `solve_arrival` gives ends on its click with the
/// heading asked for, also on chords of 100 to 300 m: an S whose nearly
/// straight piece is written straight still meets both.
#[test]
fn every_fuzzed_arrival_meets_its_click_and_heading() {
    let mut seed = 0x5EED_2026_1201u64;
    let mut next_f = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for id in [CAR, "ficha-moto-honda-pcx160", BUS] {
        let r = min_radius(id);
        let bound = reversal(id);
        let mut met = 0;
        for k in 0..1200 {
            let (base, spread) = if k % 2 == 0 {
                (3.0, 45.0)
            } else {
                (100.0, 200.0)
            };
            let at = Pose {
                x: 0.0,
                y: 0.0,
                heading: std::f64::consts::TAU * next_f(),
            };
            let (d, b) = (base + spread * next_f(), 2.4 * next_f() - 1.2);
            let c = click(d * (at.heading + b).cos(), d * (at.heading + b).sin());
            let heading = at.heading + 2.0 * b + 0.8 * next_f() - 0.4;
            if let Solved::Segments(s) = solve_arrival(at, c, heading, r, bound) {
                met += 1;
                let ctx = format!("{id}: {at:?} → {c:?} at {heading}");
                assert!(miss(at, &s, c) < 1e-6, "{ctx}: {s:?}");
                let off = angle_between(end_pose(at, &s).heading, heading);
                assert!(off < 1e-6, "{ctx}: {off:e} rad off, {s:?}");
            }
        }
        assert!(met > 300, "{id}: {met}");
    }
}

/// The reviewer's car: a 296 m S whose best shape is a straight and an
/// arc. It arrives on its click with the waypoint tangent; with the nearly
/// straight piece rewritten as a straight and a tangent arc, it arrived
/// 2,1° off and bowed the next arc 1,3 m.
#[test]
fn a_long_s_arrives_with_its_waypoint_tangent() {
    let r = min_radius(CAR);
    let at = Pose {
        x: 0.0,
        y: 0.0,
        heading: 1.1696,
    };
    let (c, next) = (click(115.84, 273.12), click(155.66, 410.64));
    let s = segments(solve_waypoint(at, c, next, r, r, reversal(CAR)));
    assert!(miss(at, &s, c) < 1e-6, "{} m: {s:?}", miss(at, &s, c));
    let tangent = next.y.atan2(next.x);
    let off = angle_between(end_pose(at, &s).heading, tangent);
    assert!(off < 1e-6, "{off:e} rad off: {s:?}");
}
