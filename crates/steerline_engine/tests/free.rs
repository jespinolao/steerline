use std::f64::consts::PI;
use std::time::Instant;

use steerline_engine::free::{solve_curve, solve_free, FreeSteer, Steering, NOT_REACHABLE};
use steerline_engine::kinematics::{lead_steer_after, simulate};
use steerline_engine::library::builtin;
use steerline_engine::path::{end_pose, transition_length, Click, Path, Pose, Segment, Solved};
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::Vehicle;

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

/// Click mesh: every 3 m from 3 m to 60 m, every 5° from −85° to 85°.
fn mesh() -> Vec<Click> {
    let mut out = Vec::new();
    for d in (3..=60).step_by(3).map(f64::from) {
        for k in -17..=17 {
            let a = (5.0 * k as f64).to_radians();
            out.push(Click {
                x: d * a.cos(),
                y: d * a.sin(),
            });
        }
    }
    out
}

fn vehicle(id: &str) -> Vehicle {
    builtin().into_iter().find(|v| v.id == id).unwrap()
}

fn end(at: Pose, segs: &[Segment]) -> Pose {
    end_pose(at, segs)
}

fn miss(at: Pose, segs: &[Segment], p: Click) -> f64 {
    let e = end(at, segs);
    (e.x - p.x).hypot(e.y - p.y)
}

fn solve(v: &Vehicle, steer: f64, p: Click, free: &FreeSteer) -> Solved {
    solve_free(ORIGIN, steer, p, v.wheelbase(), v.max_steer, free)
}

fn segments(s: Solved) -> Vec<Segment> {
    match s {
        Solved::Segments(s) => s,
        other => panic!("expected segments, got {other:?}"),
    }
}

/// Steer angles a segment holds: both ends of a transition, the steady angle of an arc.
fn steers(seg: &Segment, wheelbase: f64) -> Vec<f64> {
    match *seg {
        Segment::Transition {
            from_steer,
            to_steer,
            ..
        } => vec![from_steer, to_steer],
        Segment::Arc { radius, .. } => vec![(wheelbase / radius).asin()],
        Segment::Straight { .. } => vec![0.0],
        Segment::Reverse { .. } => unreachable!("el Libre con velocidad no da marcha atrás"),
        Segment::Pivot { .. } => unreachable!("el Libre con velocidad no gira detenido"),
    }
}

#[test]
fn free_steer_defaults_and_rate() {
    let f = FreeSteer::default();
    assert_eq!(f.radius, None);
    assert_eq!(f.speed_kmh, 5.0);
    assert_eq!(f.lock_to_lock_s, 6.0);
    assert!((f.rate(0.6) - 2.0 * 0.6 / (5.0 / 3.6 * 6.0)).abs() < 1e-12);
    let r10 = FreeSteer {
        radius: Some(10.0),
        ..f
    };
    let r20 = FreeSteer {
        radius: Some(20.0),
        ..f
    };
    assert_eq!(r10.radius_for(12.0), 12.0);
    assert_eq!(r20.radius_for(12.0), 20.0);
    assert_eq!(f.radius_for(12.0), 12.0);
    assert_eq!(Steering::default(), Steering::Arc);
}

/// Checks one accepted free click from ORIGIN with the wheel straight at the start.
fn check_free_click(v: &Vehicle, free: &FreeSteer, p: Click, segs: &[Segment]) {
    let l = v.wheelbase();
    let r = free.radius_for(v.min_front_axle_radius());
    let dm = (l / r).asin();
    let rate = free.rate(v.max_steer);
    let ctx = format!("{} r={r:.3} v={} {p:?}: {segs:?}", v.id, free.speed_kmh);
    assert!(miss(ORIGIN, segs, p) < 1e-3, "{ctx}");
    let last_steered = segs
        .iter()
        .rev()
        .find(|s| !matches!(s, Segment::Straight { .. }));
    if let Some(seg) = last_steered {
        assert!(
            matches!(seg, Segment::Transition { to_steer, .. } if *to_steer == 0.0),
            "{ctx}"
        );
    }
    if let Some(Segment::Straight { length }) = segs.last() {
        assert!(*length > 0.0, "{ctx}");
        let s = end(ORIGIN, &segs[..segs.len() - 1]);
        let (dx, dy) = (p.x - s.x, p.y - s.y);
        let (sh, ch) = s.heading.sin_cos();
        let angle = (ch * dy - sh * dx).atan2(ch * dx + sh * dy);
        assert!(angle.abs() < 1e-6, "{ctx}: angle {angle}");
    }
    // The turn goes to the point's side (its lateral offset from heading 0 is
    // p.y) and changes the heading by less than half a turn.
    let side = p.y.signum();
    let exit_peak = segs.iter().rev().find_map(|s| match *s {
        Segment::Transition { from_steer, .. } => Some(from_steer),
        _ => None,
    });
    if let Some(peak) = exit_peak {
        assert!(peak * side > 0.0, "{ctx}: peak {peak} on the wrong side");
    }
    let turn = end(ORIGIN, segs).heading - ORIGIN.heading;
    assert!(turn.abs() < PI, "{ctx}: turned {turn}");
    for seg in segs {
        for d in steers(seg, l) {
            assert!(d.abs() <= dm + 1e-12, "{ctx}: steer {d}");
        }
        match *seg {
            Segment::Arc { sweep, .. } => {
                assert!(sweep * side > 0.0, "{ctx}: arc on the wrong side");
            }
            Segment::Transition {
                length,
                from_steer,
                to_steer,
                wheelbase,
            } => {
                assert!(length > 0.0, "{ctx}");
                assert_eq!(wheelbase, l, "{ctx}");
                let want = transition_length(from_steer, to_steer, rate);
                assert!((length - want).abs() < 1e-9, "{ctx}");
            }
            Segment::Straight { .. } => {}
            Segment::Reverse { .. } => panic!("{ctx}: el Libre con velocidad no da marcha atrás"),
            Segment::Pivot { .. } => panic!("{ctx}: el Libre con velocidad no gira detenido"),
        }
    }
}

const VEHICLES: [&str; 3] = ["yutong-e12", "redevu-auto-579", "aashto-wb-19"];

/// The default time at `speed_kmh`, with no radius set and with 1.5 times the minimum.
fn settings(v: &Vehicle, speed_kmh: f64) -> [FreeSteer; 2] {
    let min = v.min_front_axle_radius();
    [None, Some(1.5 * min)].map(|radius| FreeSteer {
        radius,
        speed_kmh,
        ..FreeSteer::default()
    })
}

#[test]
fn every_accepted_click_ends_on_the_point_with_the_wheel_straight() {
    let points = mesh();
    for id in VEHICLES {
        let v = vehicle(id);
        for free in settings(&v, FreeSteer::default().speed_kmh) {
            let (mut far, mut far_ok) = (0, 0);
            for &p in &points {
                let far_point = p.x.hypot(p.y) >= 20.0 - 1e-9;
                far += far_point as usize;
                match solve(&v, 0.0, p, &free) {
                    Solved::Segments(segs) => {
                        far_ok += far_point as usize;
                        check_free_click(&v, &free, p, &segs);
                    }
                    Solved::Rejected(why) => assert!(!why.is_empty()),
                    other => panic!("{id} {p:?}: never clamped, got {other:?}"),
                }
            }
            assert!(
                2 * far_ok >= far,
                "{id} {free:?}: only {far_ok} of {far} far points accepted"
            );
        }
    }
}

#[test]
fn at_higher_speeds_clicks_are_refused_or_reached_on_their_side() {
    let points: Vec<Click> = mesh().into_iter().step_by(4).collect();
    for id in VEHICLES {
        let v = vehicle(id);
        for speed in [20.0, 60.0] {
            for free in settings(&v, speed) {
                for &p in &points {
                    match solve(&v, 0.0, p, &free) {
                        Solved::Segments(segs) => check_free_click(&v, &free, p, &segs),
                        Solved::Rejected(why) => assert!(!why.is_empty()),
                        other => panic!("{id} {p:?}: never clamped, got {other:?}"),
                    }
                }
            }
        }
    }
}

/// Clicks that once came back as loops of 280° to 325° to the wrong side.
#[test]
fn a_point_is_never_reached_by_a_loop_to_the_other_side() {
    let v = vehicle("yutong-e12");
    for (speed, p) in [
        (20.0, Click { x: 3.61, y: 11.44 }),
        (
            60.0,
            Click {
                x: 26.61,
                y: -13.85,
            },
        ),
        (60.0, Click { x: 9.13, y: 11.90 }),
    ] {
        let free = FreeSteer {
            speed_kmh: speed,
            ..FreeSteer::default()
        };
        match solve(&v, 0.0, p, &free) {
            Solved::Segments(segs) => check_free_click(&v, &free, p, &segs),
            other => assert_eq!(
                other,
                Solved::Rejected("not reachable turning then straight"),
                "{speed} km/h {p:?}"
            ),
        }
    }
}

#[test]
fn a_point_almost_ahead_is_two_transitions_without_arc() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let p = Click { x: 30.0, y: 1.0 };
    let segs = segments(solve(&v, 0.0, p, &free));
    let [Segment::Transition {
        from_steer: a0,
        to_steer: a1,
        ..
    }, Segment::Transition {
        from_steer: b0,
        to_steer: b1,
        ..
    }, Segment::Straight { .. }] = segs[..]
    else {
        panic!("expected transition, transition, straight: {segs:?}");
    };
    assert_eq!(a0, 0.0);
    assert_eq!(a1, b0);
    assert_eq!(b1, 0.0);
    let dm = (v.wheelbase() / free.radius_for(v.min_front_axle_radius())).asin();
    assert!(a1 > 0.0 && a1 < dm, "{segs:?}");
    assert!(miss(ORIGIN, &segs, p) < 1e-3);
}

#[test]
fn a_sharp_point_uses_the_set_radius() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let p = Click { x: 15.0, y: 25.0 };
    let segs = segments(solve(&v, 0.0, p, &free));
    let r = free.radius_for(v.min_front_axle_radius());
    assert!(
        segs.iter().any(|s| matches!(
            s,
            Segment::Arc { radius, sweep } if (radius - r).abs() < 1e-9 && *sweep > 0.0
        )),
        "{segs:?}"
    );
    assert!(miss(ORIGIN, &segs, p) < 1e-3);
}

/// Checks a click accepted with the wheel at +0.4 and the point on the right:
/// the first ramp unwinds through zero to a negative peak, never a left arc.
fn check_leaving_a_left_arc(segs: &[Segment], p: Click) {
    let Segment::Transition {
        from_steer,
        to_steer,
        ..
    } = segs[0]
    else {
        panic!("expected a transition first: {segs:?}");
    };
    assert_eq!(from_steer, 0.4);
    assert!(to_steer < 0.0, "{segs:?}");
    assert!(
        segs.iter()
            .all(|s| !matches!(s, Segment::Arc { sweep, .. } if *sweep > 0.0)),
        "{segs:?}"
    );
    assert!(end(ORIGIN, segs).heading.abs() < PI, "{segs:?}");
    assert!(miss(ORIGIN, segs, p) < 1e-3, "{segs:?}");
}

#[test]
fn leaving_an_arc_the_ramp_crosses_zero() {
    let v = vehicle("yutong-e12");
    let p = Click { x: 25.0, y: -12.0 };
    let segs = segments(solve(&v, 0.4, p, &FreeSteer::default()));
    check_leaving_a_left_arc(&segs, p);
}

#[test]
fn leaving_an_arc_a_near_point_on_the_right_never_turns_left() {
    let v = vehicle("yutong-e12");
    let p = Click { x: 5.95, y: -0.78 };
    match solve(&v, 0.4, p, &FreeSteer::default()) {
        Solved::Segments(segs) => check_leaving_a_left_arc(&segs, p),
        other => assert_eq!(
            other,
            Solved::Rejected("not reachable turning then straight")
        ),
    }
}

#[test]
fn a_point_inside_the_turn_is_refused() {
    let v = vehicle("yutong-e12");
    let got = solve(&v, 0.0, Click { x: 2.0, y: 6.0 }, &FreeSteer::default());
    assert_eq!(got, Solved::Rejected("not reachable turning then straight"));
    assert_eq!(got, Solved::Rejected(NOT_REACHABLE));
}

#[test]
fn behind_and_too_close_are_refused_as_today() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    assert_eq!(
        solve(&v, 0.0, Click { x: -5.0, y: 1.0 }, &free),
        Solved::Rejected("click behind the vehicle")
    );
    assert_eq!(
        solve(&v, 0.0, Click { x: 0.005, y: 0.0 }, &free),
        Solved::Rejected("click too close")
    );
}

#[test]
fn bad_rates_are_non_finite_input() {
    let v = vehicle("yutong-e12");
    let p = Click { x: 20.0, y: 10.0 };
    for free in [
        FreeSteer {
            speed_kmh: 0.0,
            ..FreeSteer::default()
        },
        FreeSteer {
            lock_to_lock_s: -1.0,
            ..FreeSteer::default()
        },
        FreeSteer {
            speed_kmh: f64::NAN,
            ..FreeSteer::default()
        },
        FreeSteer {
            lock_to_lock_s: f64::INFINITY,
            ..FreeSteer::default()
        },
    ] {
        assert_eq!(
            solve(&v, 0.0, p, &free),
            Solved::Rejected("non-finite input"),
            "{free:?}"
        );
    }
    assert_eq!(
        solve(&v, f64::NAN, p, &FreeSteer::default()),
        Solved::Rejected("non-finite input")
    );
}

#[test]
fn high_speed_refuses_near_points_but_reaches_far_ones() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer {
        speed_kmh: 60.0,
        ..FreeSteer::default()
    };
    assert_eq!(
        solve(&v, 0.0, Click { x: 10.0, y: 8.0 }, &free),
        Solved::Rejected("not reachable turning then straight")
    );
    let p = Click { x: 150.0, y: 60.0 };
    let segs = segments(solve(&v, 0.0, p, &free));
    assert!(miss(ORIGIN, &segs, p) < 1e-3, "{segs:?}");
}

#[test]
fn instant_steering_tends_to_the_rear_axle_tangent() {
    let v = vehicle("yutong-e12");
    let l = v.wheelbase();
    let free = FreeSteer {
        lock_to_lock_s: 1e-4,
        ..FreeSteer::default()
    };
    let r = free.radius_for(v.min_front_axle_radius());
    let p = Click { x: 40.0, y: 30.0 };
    let segs = segments(solve(&v, 0.0, p, &free));
    let frames = simulate(
        &v,
        &Path {
            start: ORIGIN,
            segments: segs.clone(),
        },
        0.01,
    );
    let got = frames.last().unwrap().units[0].axle;

    // Closed construction: the rear axle starts at (-L, 0) and turns left on a
    // circle of radius rho around (-L, rho); it leaves that circle on the tangent
    // through P and stops L short of P.
    let rho = (r * r - l * l).sqrt();
    let (cx, cy) = (-l, rho);
    let (wx, wy) = (p.x - cx, p.y - cy);
    let psi = wy.atan2(wx) - (rho / wx.hypot(wy)).acos();
    let (ux, uy) = (-psi.sin(), psi.cos());
    let want = (p.x - l * ux, p.y - l * uy);
    let diff = (got.0 - want.0).hypot(got.1 - want.1);
    assert!(
        diff < 1e-3,
        "rear axle {got:?} vs {want:?} ({diff} m): {segs:?}"
    );
}

#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn solving_is_fast() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let points = mesh();
    let n = 1000;
    let t = Instant::now();
    for k in 0..n {
        std::hint::black_box(solve(&v, 0.0, points[k % points.len()], &free));
    }
    let each = t.elapsed().as_secs_f64() / n as f64;
    assert!(each < 5e-3, "{:.3} ms per click", each * 1e3);
}

#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn solving_a_curve_is_fast() {
    // Con el volante girado se prueban también las curvas que enderezan primero.
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let points = mesh();
    let n = 1000;
    let t = Instant::now();
    for k in 0..n {
        let steer = [0.0, -0.4 * v.max_steer, 0.9 * v.max_steer][k % 3];
        let p = points[k % points.len()];
        std::hint::black_box(curve(&v, ORIGIN, steer, p, &free));
    }
    let each = t.elapsed().as_secs_f64() / n as f64;
    assert!(each < 20e-3, "{:.3} ms per click", each * 1e3);
}

#[test]
fn a_point_less_than_a_degree_off_the_heading_is_reached_exactly() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    for d in [20.0, 50.0] {
        for deg in [0.3_f64, 0.9, -0.3, -0.9] {
            let a = deg.to_radians();
            let p = Click {
                x: d * a.cos(),
                y: d * a.sin(),
            };
            let segs = segments(solve(&v, 0.0, p, &free));
            assert!(
                miss(ORIGIN, &segs, p) < 1e-3,
                "{d} m {deg}°: missed by {} with {segs:?}",
                miss(ORIGIN, &segs, p)
            );
            check_free_click(&v, &free, p, &segs);
        }
    }
}

#[test]
fn a_point_on_the_heading_is_a_single_straight() {
    let v = vehicle("yutong-e12");
    let p = Click { x: 35.0, y: 0.0 };
    let segs = segments(solve(&v, 0.0, p, &FreeSteer::default()));
    assert_eq!(segs, vec![Segment::Straight { length: 35.0 }]);
}

#[test]
fn the_speed_radius_is_v_squared_over_127_e_plus_f() {
    let table = FreeSteer {
        speed_kmh: 30.0,
        ..FreeSteer::default()
    };
    let (f30, over) = table_friction(Standard::Mop, 30.0);
    assert!(!over);
    assert!((table.speed_radius() - 900.0 / (127.0 * f30)).abs() < 1e-9);
    let banked = FreeSteer {
        speed_kmh: 60.0,
        superelevation: 0.06,
        friction: Some(0.15),
        ..FreeSteer::default()
    };
    assert!((banked.speed_radius() - 3600.0 / (127.0 * 0.21)).abs() < 1e-9);
    let dead = FreeSteer {
        superelevation: -0.1,
        friction: Some(0.1),
        ..FreeSteer::default()
    };
    assert_eq!(dead.speed_radius(), f64::INFINITY);
}

#[test]
fn the_radius_used_is_the_largest() {
    let v = vehicle("yutong-e12");
    let min = v.min_front_axle_radius();
    let fast = FreeSteer {
        speed_kmh: 50.0,
        ..FreeSteer::default()
    };
    let rv = fast.speed_radius();
    assert!(rv > min);
    assert_eq!(fast.radius_for(min), rv);
    let wider = FreeSteer {
        radius: Some(2.0 * rv),
        ..fast
    };
    assert_eq!(wider.radius_for(min), 2.0 * rv);
    assert_eq!(FreeSteer::default().radius_for(min), min);
}

#[test]
fn a_free_click_at_speed_never_turns_tighter_than_the_speed_radius() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer {
        speed_kmh: 50.0,
        ..FreeSteer::default()
    };
    let rv = free.speed_radius();
    let segs = segments(solve(&v, 0.0, Click { x: 150.0, y: 60.0 }, &free));
    let mut arcs = 0;
    for s in &segs {
        if let Segment::Arc { radius, .. } = *s {
            arcs += 1;
            assert!(radius >= rv - 1e-9, "arc {radius} tighter than {rv}");
        }
    }
    assert!(arcs > 0);
}

#[test]
fn a_non_positive_e_plus_f_is_refused() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer {
        superelevation: -0.1,
        friction: Some(0.05),
        ..FreeSteer::default()
    };
    match solve(&v, 0.0, Click { x: 20.0, y: 10.0 }, &free) {
        Solved::Rejected(why) => assert_eq!(why, "non-finite input"),
        other => panic!("expected a rejection, got {other:?}"),
    }
}

#[test]
fn an_old_free_steer_reads_with_the_defaults() {
    // A stored value from before these fields: no radius, speed and time only.
    let old = "speed_kmh = 5.0
lock_to_lock_s = 6.0
";
    let got: FreeSteer = toml::from_str(old).unwrap();
    assert_eq!(got.superelevation, 0.0);
    assert_eq!(got.friction, None);
    assert_eq!(got, FreeSteer::default());
}

fn curve(v: &Vehicle, at: Pose, steer: f64, p: Click, free: &FreeSteer) -> Solved {
    solve_curve(at, steer, p, v.wheelbase(), v.max_steer, free)
}

fn ang(deg: f64) -> Click {
    Click {
        x: 50.0 * deg.to_radians().cos(),
        y: 50.0 * deg.to_radians().sin(),
    }
}

/// Arc radius of the curve (its last segment).
fn arc_radius(segs: &[Segment]) -> f64 {
    match segs.last() {
        Some(Segment::Arc { radius, .. }) => *radius,
        other => panic!("expected a final arc, got {other:?}"),
    }
}

#[test]
fn a_point_almost_ahead_gives_a_wide_curve() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let p = ang(2.0);
    let segs = segments(curve(&v, ORIGIN, 0.0, p, &free));
    assert!(
        !segs.iter().any(|s| matches!(s, Segment::Straight { .. })),
        "{segs:?}"
    );
    assert!(
        arc_radius(&segs) > 5.0 * v.min_front_axle_radius(),
        "{segs:?}"
    );
    assert!(miss(ORIGIN, &segs, p) < 1e-3);
}

#[test]
fn only_a_point_on_the_heading_is_a_straight() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let on = Click { x: 30.0, y: 0.0 };
    let segs = segments(curve(&v, ORIGIN, 0.0, on, &free));
    assert!(matches!(segs[..], [Segment::Straight { .. }]), "{segs:?}");
    // 0.5 degrees off the heading is still reached exactly, by a curve.
    let p = ang(0.5);
    let segs = segments(curve(&v, ORIGIN, 0.0, p, &free));
    assert!(!matches!(segs[..], [Segment::Straight { .. }]), "{segs:?}");
    assert!(miss(ORIGIN, &segs, p) < 1e-3, "{segs:?}");
}

#[test]
fn an_abeam_point_is_reached_facing_it() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    for deg in [90.0, 75.0] {
        let p = ang(deg);
        let got = curve(&v, ORIGIN, 0.0, p, &free);
        assert_eq!(got, solve(&v, 0.0, p, &free), "{deg}");
        let segs = segments(got);
        let e = end(ORIGIN, &segs);
        assert!(miss(ORIGIN, &segs, p) < 1e-3, "{deg}");
        // The final straight points at the click from the end of the turn, a few
        // degrees off the bearing from the start.
        assert!(
            (e.heading - deg.to_radians()).abs() < 5.0_f64.to_radians(),
            "{deg}: {e:?}"
        );
    }
    let p = ang(40.0);
    let segs = segments(curve(&v, ORIGIN, 0.0, p, &free));
    assert!(matches!(segs.last(), Some(Segment::Arc { .. })), "{segs:?}");
}

/// Largest lateral distance (m) of the path outside the band between the start
/// and the click, measured across the start heading.
fn excursion(segs: &[Segment], p: Click) -> f64 {
    let path = Path {
        start: ORIGIN,
        segments: segs.to_vec(),
    };
    let (lo, hi) = (p.y.min(0.0), p.y.max(0.0));
    steerline_engine::path::sample(&path, 0.1)
        .iter()
        .map(|q| (lo - q.y).max(q.y - hi).max(0.0))
        .fold(0.0, f64::max)
}

#[test]
fn a_turned_wheel_does_not_hook_past_the_point() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    for (steer, x, y) in [
        (0.5, 50.0, -2.0),
        (0.5, 40.0, -1.0),
        (0.5, 50.0, 1.0),
        (-0.7, 50.0, 0.0),
    ] {
        let p = Click { x, y };
        let ctx = format!("steer {steer} {p:?}");
        if let Solved::Segments(segs) = curve(&v, ORIGIN, steer, p, &free) {
            assert!(miss(ORIGIN, &segs, p) < 1e-3, "{ctx}");
            let limit = 0.5_f64.max(0.05 * x.hypot(y));
            assert!(
                excursion(&segs, p) <= limit + 1e-6,
                "{ctx}: {}",
                excursion(&segs, p)
            );
        }
    }
}

#[test]
fn a_wheel_beyond_the_steering_limit_is_refused() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    for steer in [v.max_steer + 0.01, 1e6, -1e6, f64::NAN] {
        assert!(
            matches!(
                curve(&v, ORIGIN, steer, ang(10.0), &free),
                Solved::Rejected(_)
            ),
            "{steer}"
        );
    }
}

#[test]
fn the_curvature_follows_the_point() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let radii: Vec<f64> = [2.0, 5.0, 10.0, 20.0]
        .iter()
        .map(|&a| arc_radius(&segments(curve(&v, ORIGIN, 0.0, ang(a), &free))))
        .collect();
    assert!(radii.windows(2).all(|w| w[1] < w[0]), "{radii:?}");
}

#[test]
fn a_sharp_point_falls_back_to_turn_then_straight() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    // Full lock to the left and a point far to the left: no curve of at least
    // the minimum radius reaches it, but turning then straight does.
    let steer = v.max_steer;
    let p = Click { x: 1.83, y: 20.92 };
    let got = curve(&v, ORIGIN, steer, p, &free);
    assert_eq!(got, solve(&v, steer, p, &free));
    let segs = segments(got);
    assert!(miss(ORIGIN, &segs, p) < 1e-3);
}

#[test]
fn arriving_keeps_the_wheel_turned() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let segs = segments(curve(&v, ORIGIN, 0.0, ang(10.0), &free));
    let Some(Segment::Transition { to_steer, .. }) = segs.first() else {
        panic!("expected a leading transition: {segs:?}");
    };
    assert!(*to_steer > 0.0, "{segs:?}");
    assert!(matches!(segs.last(), Some(Segment::Arc { sweep, .. }) if *sweep > 0.0));
    let r = arc_radius(&segs);
    assert!((v.wheelbase() / r - to_steer.sin()).abs() < 1e-9);
}

/// Steer angle left by the last arc of `segs`.
fn arrival_steer(v: &Vehicle, segs: &[Segment]) -> f64 {
    match segs.last() {
        Some(Segment::Arc { radius, sweep }) => (v.wheelbase() / radius).asin().copysign(*sweep),
        other => panic!("expected a final arc, got {other:?}"),
    }
}

#[test]
fn two_clicks_make_a_lane_change() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    let dm = (v.wheelbase() / free.radius_for(v.min_front_axle_radius())).asin();
    let p1 = Click { x: 20.0, y: 1.75 };
    let s1 = segments(curve(&v, ORIGIN, 0.0, p1, &free));
    let at1 = end(ORIGIN, &s1);
    let steer1 = arrival_steer(&v, &s1);
    let p2 = Click { x: 40.0, y: 3.5 };
    let s2 = segments(curve(&v, at1, steer1, p2, &free));
    assert!(miss(at1, &s2, p2) < 1e-3, "{s2:?}");
    for seg in s1.iter().chain(&s2) {
        for d in steers(seg, v.wheelbase()) {
            assert!(d.abs() <= dm + 1e-12, "{seg:?}");
        }
    }
    // No zigzag: the lateral position only goes up, within 5 cm, from 0 to 3.5.
    let mut ys = Vec::new();
    for (start, segs) in [(ORIGIN, &s1), (at1, &s2)] {
        let path = Path {
            start,
            segments: segs.clone(),
        };
        ys.extend(
            steerline_engine::path::sample(&path, 0.1)
                .iter()
                .map(|q| q.y),
        );
    }
    assert!(ys.windows(2).all(|w| w[1] >= w[0] - 0.05), "{ys:?}");
    assert!(ys.iter().all(|&y| (-0.05..=3.55).contains(&y)), "{ys:?}");
    let at2 = end(at1, &s2);
    assert!(
        at2.heading.abs() < 5.0_f64.to_radians(),
        "heading {}",
        at2.heading
    );
    // A third click straight ahead (a single arc arrives facing 2 * bearing -
    // heading, so it cannot straighten fully) turns the heading back towards 0.
    let p3 = Click { x: 70.0, y: 3.5 };
    let s3 = segments(curve(&v, at2, arrival_steer(&v, &s2), p3, &free));
    assert!(miss(at2, &s3, p3) < 1e-3, "{s3:?}");
    let h3 = end(at2, &s3).heading;
    assert!(h3.abs() < at2.heading.abs(), "heading {h3}");
}

#[test]
fn unreachable_is_refused_without_panic() {
    let v = vehicle("yutong-e12");
    let free = FreeSteer::default();
    for p in [
        Click { x: -10.0, y: 0.0 },
        Click { x: 0.0, y: 0.0 },
        Click { x: 0.001, y: 0.0 },
        Click {
            x: f64::NAN,
            y: 1.0,
        },
    ] {
        assert!(
            matches!(curve(&v, ORIGIN, 0.0, p, &free), Solved::Rejected(_)),
            "{p:?}"
        );
    }
    let bad = FreeSteer {
        speed_kmh: 0.0,
        ..free
    };
    assert!(matches!(
        curve(&v, ORIGIN, 0.0, ang(10.0), &bad),
        Solved::Rejected(_)
    ));
}

#[test]
fn every_accepted_curve_ends_on_the_point_within_the_steering_limit() {
    let mut accepted = 0;
    for id in VEHICLES {
        let v = vehicle(id);
        let l = v.wheelbase();
        for free in settings(&v, 5.0) {
            let dm = (l / free.radius_for(v.min_front_axle_radius())).asin();
            for steer in [0.0, -0.4 * dm, dm] {
                for p in mesh() {
                    let got = curve(&v, ORIGIN, steer, p, &free);
                    let ctx = format!("{id} {free:?} steer={steer} {p:?}");
                    let segs = match got {
                        Solved::Segments(s) => s,
                        Solved::Rejected(_) => continue,
                        other => panic!("{ctx}: {other:?}"),
                    };
                    accepted += 1;
                    assert!(miss(ORIGIN, &segs, p) < 1e-3, "{ctx}: {segs:?}");
                    check_wheel(&v, &free, steer, &segs, &ctx);
                    for seg in &segs {
                        for d in steers(seg, l) {
                            assert!(d.abs() <= dm + 1e-9, "{ctx}: {seg:?}");
                        }
                    }
                    let turn = end(ORIGIN, &segs).heading;
                    assert!(turn.abs() < PI, "{ctx}: turned {turn}");
                    let bearing = p.y.atan2(p.x);
                    let arrival = (turn - bearing).sin().atan2((turn - bearing).cos());
                    assert!(arrival.abs() <= PI / 3.0 + 1e-9, "{ctx}: arrival {arrival}");
                }
            }
        }
    }
    assert!(accepted > 1000, "only {accepted} accepted");
}

/// The arrival pose and wheel angle of a sharp Libre turn to the right from
/// the origin (the probe's case B): the point 3 m beyond the minimum-radius
/// quarter circle.
fn after_a_right_turn(v: &Vehicle, free: &FreeSteer) -> (Pose, f64) {
    let r = v.min_front_axle_radius();
    let p = Click {
        x: r + 3.0,
        y: -r - 3.0,
    };
    let segs = segments(curve(v, ORIGIN, 0.0, p, free));
    let steer =
        lead_steer_after(v.wheelbase(), ORIGIN, 0.0, &segs).clamp(-v.max_steer, v.max_steer);
    (end(ORIGIN, &segs), steer)
}

/// The point `ahead` m along the heading of `at` and `left` m to its left.
fn ahead_of(at: Pose, ahead: f64, left: f64) -> Click {
    let (s, c) = at.heading.sin_cos();
    Click {
        x: at.x + ahead * c - left * s,
        y: at.y + ahead * s + left * c,
    }
}

/// Largest distance (m) of the front-axle path of `segs` from `at` to the
/// chord from `at` to `p`, on either side.
fn off_chord(at: Pose, segs: &[Segment], p: Click) -> f64 {
    let path = Path {
        start: at,
        segments: segs.to_vec(),
    };
    let (dx, dy) = (p.x - at.x, p.y - at.y);
    let l = dx.hypot(dy);
    steerline_engine::path::sample(&path, 0.05)
        .iter()
        .map(|q| (((q.x - at.x) * dy - (q.y - at.y) * dx) / l).abs())
        .fold(0.0, f64::max)
}

/// The wheel angle along `segs` from `steer` is continuous and never turns
/// faster than `rate`: a transition starts where the wheel is, an arc holds
/// asin(L / R), and on a straight the wheel returns on its own as the front
/// axle goes straight (dδ/ds = −sin δ / L), which must not pass the rate.
/// Returns the angle at the end.
fn check_wheel(v: &Vehicle, free: &FreeSteer, steer: f64, segs: &[Segment], ctx: &str) -> f64 {
    let l = v.wheelbase();
    let rate = free.rate(v.max_steer);
    let mut d = steer;
    for seg in segs {
        match *seg {
            Segment::Transition {
                from_steer,
                to_steer,
                ..
            } => {
                assert!(
                    (from_steer - d).abs() < 1e-9,
                    "{ctx}: {from_steer} after {d}"
                );
                d = to_steer;
            }
            Segment::Arc { radius, sweep } => {
                let hold = (l / radius).asin().copysign(sweep);
                assert!((hold - d).abs() < 1e-9, "{ctx}: arc at {hold} after {d}");
            }
            Segment::Straight { length } => {
                assert!(d.sin().abs() / l <= rate + 1e-9, "{ctx}: straight from {d}");
                d = 2.0 * ((d / 2.0).tan() * (-length / l).exp()).atan();
            }
            Segment::Reverse { .. } => unreachable!("el Libre con velocidad no da marcha atrás"),
            Segment::Pivot { .. } => unreachable!("el Libre con velocidad no gira detenido"),
        }
    }
    d
}

#[test]
fn after_a_turn_a_point_ahead_on_the_new_heading_is_reached_without_an_s() {
    let free = FreeSteer::default();
    for id in ["yutong-e12", "redevu-bus-clase-b"] {
        let v = vehicle(id);
        let (at, steer) = after_a_right_turn(&v, &free);
        assert!(
            steer < -0.3,
            "{id}: the turn leaves the wheel turned ({steer})"
        );
        for ahead in [15.0, 25.0, 40.0] {
            let p = ahead_of(at, ahead, 0.0);
            let ctx = format!("{id} {ahead} m");
            let segs = segments(curve(&v, at, steer, p, &free));
            assert!(miss(at, &segs, p) < 1e-3, "{ctx}: {segs:?}");
            check_wheel(&v, &free, steer, &segs, &ctx);
            let off = off_chord(at, &segs, p);
            assert!(off <= 0.10, "{ctx}: {off} m off the chord, {segs:?}");
        }
    }
}

/// Largest lateral distance (m) of the path of `segs` from `at` outside the
/// band between `at` and `p`, measured across the heading of `at`.
fn band_excursion(at: Pose, segs: &[Segment], p: Click) -> f64 {
    let path = Path {
        start: at,
        segments: segs.to_vec(),
    };
    let (s, c) = at.heading.sin_cos();
    let lateral = |x: f64, y: f64| -(x - at.x) * s + (y - at.y) * c;
    let target = lateral(p.x, p.y);
    let (lo, hi) = (target.min(0.0), target.max(0.0));
    steerline_engine::path::sample(&path, 0.05)
        .iter()
        .map(|q| {
            let y = lateral(q.x, q.y);
            (lo - y).max(y - hi).max(0.0)
        })
        .fold(0.0, f64::max)
}

#[test]
fn after_a_turn_a_point_near_the_new_heading_is_reached_within_its_band() {
    let free = FreeSteer::default();
    for id in ["yutong-e12", "redevu-bus-clase-b"] {
        let v = vehicle(id);
        let (at, steer) = after_a_right_turn(&v, &free);
        for (ahead, left) in [(25.0, 0.5), (25.0, -0.5), (40.0, 1.5), (40.0, -1.5)] {
            let p = ahead_of(at, ahead, left);
            let ctx = format!("{id} {ahead} m, {left} m");
            let segs = segments(curve(&v, at, steer, p, &free));
            assert!(miss(at, &segs, p) < 1e-3, "{ctx}: {segs:?}");
            check_wheel(&v, &free, steer, &segs, &ctx);
            let out = band_excursion(at, &segs, p);
            assert!(out <= 0.10, "{ctx}: {out} m outside the band, {segs:?}");
        }
    }
}

#[test]
fn a_wheel_too_turned_to_return_on_a_straight_first_straightens_at_its_rate() {
    // A car at full lock: sin δ / L passes the rate at 5 km/h, so the wheel
    // first comes back at the rate (a transition), then the curve. The path
    // stays within the shift of straightening the wheel from δ0 to 0 plus 0,10 m.
    let free = FreeSteer::default();
    let v = vehicle("redevu-auto-579");
    let l = v.wheelbase();
    let rate = free.rate(v.max_steer);
    let steer = -v.max_steer;
    assert!(
        steer.sin().abs() / l > rate,
        "the case needs a wheel past the rate"
    );
    let unwind = [Segment::Transition {
        length: transition_length(steer, 0.0, rate),
        from_steer: steer,
        to_steer: 0.0,
        wheelbase: l,
    }];
    for ahead in [15.0, 25.0, 40.0] {
        let p = ahead_of(ORIGIN, ahead, 0.0);
        let ctx = format!("{ahead} m");
        let segs = segments(curve(&v, ORIGIN, steer, p, &free));
        assert!(miss(ORIGIN, &segs, p) < 1e-3, "{ctx}: {segs:?}");
        check_wheel(&v, &free, steer, &segs, &ctx);
        let shift = off_chord(ORIGIN, &unwind, p);
        let off = off_chord(ORIGIN, &segs, p);
        assert!(
            off <= shift + 0.10,
            "{ctx}: {off} m off the chord (shift {shift}), {segs:?}"
        );
    }
}
