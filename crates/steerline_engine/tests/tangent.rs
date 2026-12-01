mod common;

use steerline_engine::path::{end_pose, solve_tangent, Click, Pose, Segment, Solved};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};
const COROLLA: &str = "ficha-automovil-toyota-corolla-hatch-2023";

fn click(x: f64, y: f64) -> Click {
    Click { x, y }
}

fn min_radius() -> f64 {
    common::vehicle(COROLLA).min_front_axle_radius()
}

fn segments(solved: Solved) -> Vec<Segment> {
    match solved {
        Solved::Segments(s) => s,
        other => panic!("expected segments, got {other:?}"),
    }
}

fn miss(at: Pose, s: &[Segment], c: Click) -> f64 {
    let e = end_pose(at, s);
    (e.x - c.x).hypot(e.y - c.y)
}

const INSIDE: Solved = Solved::Rejected("inside the minimum turning circle");

#[test]
fn a_point_inside_the_turning_circle_is_refused() {
    let r = min_radius();
    assert_eq!(solve_tangent(ORIGIN, click(3.0, -6.0), r), INSIDE);
    assert_eq!(solve_tangent(ORIGIN, click(0.5, -2.0), r), INSIDE);
    assert_eq!(solve_tangent(ORIGIN, click(0.5, 2.0), r), INSIDE);
}

#[test]
fn a_wide_point_is_one_tangent_arc() {
    let c = click(20.0, -2.0);
    let s = segments(solve_tangent(ORIGIN, c, min_radius()));
    let d = c.x.hypot(c.y);
    let theta = (c.y / c.x).atan();
    match s[..] {
        [Segment::Arc { radius, .. }] => {
            assert!((radius - d / (2.0 * theta.abs().sin())).abs() < 1e-9)
        }
        _ => panic!("{s:?}"),
    }
    assert!(miss(ORIGIN, &s, c) < 1e-9);
}

#[test]
fn a_point_behind_or_too_close_is_refused() {
    let r = min_radius();
    assert!(matches!(
        solve_tangent(ORIGIN, click(-3.0, 1.0), r),
        Solved::Rejected("click behind the vehicle")
    ));
    assert!(matches!(
        solve_tangent(ORIGIN, click(0.001, 0.0), r),
        Solved::Rejected("click too close")
    ));
}

#[test]
fn a_parking_correction_is_accepted_unless_it_is_inside_the_turning_circle() {
    let r = min_radius();
    let first = click(5.0, -2.5);
    let s = segments(solve_tangent(ORIGIN, first, r));
    assert!(miss(ORIGIN, &s, first) < 1e-3);
    let arrival = end_pose(ORIGIN, &s);
    let mut refused = Vec::new();
    for deg in [2.0_f64, 5.0, 10.0, 20.0] {
        for dist in [2.0, 3.0, 5.0, 8.0] {
            let a = arrival.heading + deg.to_radians();
            let c = click(arrival.x + dist * a.cos(), arrival.y + dist * a.sin());
            match solve_tangent(arrival, c, r) {
                Solved::Segments(s) => assert!(miss(arrival, &s, c) < 1e-3, "{deg}° {dist} m"),
                other => {
                    assert_eq!(other, INSIDE);
                    // Exactly the ones whose tangent radius is below the minimum.
                    assert!(dist / (2.0 * deg.to_radians().sin()) < r);
                    refused.push((deg, dist));
                }
            }
        }
    }
    assert_eq!(refused, [(20.0, 2.0), (20.0, 3.0)]);
}

#[test]
fn a_ninety_degree_turn_uses_the_exact_minimum_radius() {
    let r = min_radius();
    let s = segments(solve_tangent(ORIGIN, click(r, -r), r));
    match s[..] {
        [Segment::Arc { radius, sweep }] => {
            assert!((radius - r).abs() < 1e-9);
            assert!((sweep + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        }
        _ => panic!("{s:?}"),
    }
}

#[test]
fn every_point_ahead_is_reached_unless_it_is_inside_the_turning_circle() {
    let r = min_radius();
    let mut accepted = 0;
    for h in [0.0, 1.0, -2.5] {
        let at = Pose {
            x: 4.0,
            y: -3.0,
            heading: h,
        };
        let (sin_h, cos_h) = h.sin_cos();
        for deg in -89..=89 {
            for dist in [0.5, 1.0, 2.0, 3.5, 5.0, 8.0, 12.0, 20.0, 40.0] {
                let a = h + f64::from(deg).to_radians();
                let c = click(at.x + dist * a.cos(), at.y + dist * a.sin());
                // Distance from the click to the centre of the turning circle
                // on its side.
                let left = -(c.x - at.x) * sin_h + (c.y - at.y) * cos_h;
                let side = if left > 0.0 { 1.0 } else { -1.0 };
                let (cx, cy) = (at.x - side * r * sin_h, at.y + side * r * cos_h);
                let from_centre = (c.x - cx).hypot(c.y - cy);
                let solved = solve_tangent(at, c, r);
                if left.abs() > 0.001 && from_centre < r - 1e-6 {
                    assert_eq!(solved, INSIDE, "{deg}° {dist} m");
                    continue;
                }
                let Solved::Segments(s) = solved else {
                    panic!("{deg}° {dist} m: {solved:?}");
                };
                accepted += 1;
                assert!(miss(at, &s, c) < 1e-6, "{deg}° {dist} m");
                for seg in &s {
                    if let Segment::Arc { radius, .. } = seg {
                        assert!(*radius >= r - 1e-9, "{deg}° {dist} m: {radius}");
                    }
                }
            }
        }
    }
    assert!(accepted > 1000);
}

#[test]
fn a_point_less_than_a_degree_off_the_heading_is_still_reached() {
    let r = min_radius();
    for deg in [0.1_f64, 0.5, 0.99, -0.1, -0.5, -0.99] {
        for dist in [10.0, 20.0, 30.0, 40.0] {
            let a = deg.to_radians();
            let c = click(dist * a.cos(), dist * a.sin());
            let s = segments(solve_tangent(ORIGIN, c, r));
            assert!(miss(ORIGIN, &s, c) < 1e-6, "{deg}° {dist} m");
        }
    }
}

#[test]
fn a_straight_needs_the_point_within_a_millimetre_of_the_heading_line() {
    let r = min_radius();
    let on = click(30.0, 0.001);
    let s = segments(solve_tangent(ORIGIN, on, r));
    assert!(matches!(s[..], [Segment::Straight { .. }]), "{s:?}");
    let off = click(30.0, 0.002);
    let s = segments(solve_tangent(ORIGIN, off, r));
    assert!(matches!(s[..], [Segment::Arc { .. }]), "{s:?}");
    assert!(miss(ORIGIN, &s, off) < 1e-6);
}
