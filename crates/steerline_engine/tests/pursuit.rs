mod common;

use steerline_engine::path::{
    end_pose, rear_guide_with_ratio, reverse_steer, Click, Pose, Segment, Solved,
};
use steerline_engine::pursuit::{solve_planned, Pursuit, Settings};
use steerline_engine::Vehicle;

const BUS: &str = "mercedes-benz-o500u";

fn click(x: f64, y: f64) -> Click {
    Click { x, y }
}

fn segments(solved: Solved) -> Vec<Segment> {
    match solved {
        Solved::Segments(s) => s,
        other => panic!("expected segments, got {other:?}"),
    }
}

/// A 3.25 m lane shift between x = 12 and x = 24, then straight.
fn lane(x: f64) -> f64 {
    let t = ((x - 12.0) / 12.0).clamp(0.0, 1.0);
    -3.25 * (3.0 * t * t - 2.0 * t * t * t)
}

/// The cursor moves every 5 cm along the lane shift from x = 0.05 to `to`,
/// with a wobble back over the trail at x = 30 (so the trail rewinds once).
fn cursor(to: f64) -> Vec<Click> {
    let mut out = Vec::new();
    let n = (to / 0.05).round() as usize;
    for k in 1..=n {
        let x = 0.05 * k as f64;
        out.push(click(x, lane(x)));
        if k == 600 {
            for back in 1..=40 {
                let x = 30.0 - 0.05 * back as f64;
                out.push(click(x, lane(x)));
            }
            for again in 1..=40 {
                let x = 28.0 + 0.05 * again as f64;
                out.push(click(x, lane(x)));
            }
        }
    }
    out
}

fn arc_radii_at_least(segments: &[Segment], radius: f64) {
    for segment in segments {
        match *segment {
            Segment::Arc { radius: r, .. } => assert!(r >= radius - 1e-9, "{r} < {radius}"),
            Segment::Reverse { curvature, .. } => {
                assert!(curvature.abs() <= 1.0 / (radius - 1e-9), "{curvature}")
            }
            _ => {}
        }
    }
}

/// Recording the cursor point by point (with its rewinds) and planning the
/// click gives exactly what solving the recorded trail at once gives: the
/// drive's preview, the click and a re-solved record agree.
#[test]
fn recording_the_trail_and_solving_it_at_once_agree() {
    let v = common::vehicle(BUS);
    let start = Pose {
        x: 0.0,
        y: 0.0,
        heading: 0.0,
    };
    for reverse in [false, true] {
        let settings = Settings::new(&v, None, reverse);
        let (at, steer) = if reverse {
            // Backing up: facing +X, the rear axle goes towards −X from x = 0.
            let at = Pose {
                x: v.wheelbase(),
                y: 0.0,
                heading: 0.0,
            };
            (at, 0.0)
        } else {
            (start, 0.0)
        };
        let mut p = Pursuit::new(&v, at, steer, settings);
        let flip = |c: Click| if reverse { click(-c.x, c.y) } else { c };
        for c in cursor(50.0) {
            p.record(&v, flip(c));
        }
        let last = flip(click(50.0, -3.25));
        let planned = p.plan(&v, last);
        assert_eq!(planned.dropped, 0.0, "reverse {reverse}");
        let incremental = segments(planned.solved(&p));
        let trail = &p.trail()[..planned.kept];
        let at_once = segments(solve_planned(&v, at, steer, trail, last, settings).0);
        assert_eq!(incremental, at_once, "reverse {reverse}");
        let limit = settings.limit(&v);
        arc_radii_at_least(&at_once, limit);
        let end = end_pose(at, &at_once);
        let guide = if reverse {
            let steer = reverse_steer(at_once.last().unwrap()).unwrap();
            rear_guide_with_ratio(end, steer, v.wheelbase(), 0.0)
        } else {
            end
        };
        assert!(
            (guide.x - last.x).hypot(guide.y - last.y) <= 1e-3,
            "reverse {reverse}: {guide:?}"
        );
    }
}

/// A different start (a moved earlier point, another vehicle) is absorbed by
/// the pursuit: it still settles on the lane and ends on the click.
#[test]
fn a_perturbed_start_is_absorbed() {
    let v: Vehicle = common::vehicle(BUS);
    let settings = Settings::new(&v, None, false);
    let mut p = Pursuit::new(
        &v,
        Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        0.0,
        settings,
    );
    for c in cursor(60.0) {
        p.record(&v, c);
    }
    let trail = p.trail().to_vec();
    let last = click(60.0, -3.25);
    for (dy, dh) in [(0.0, 0.0), (0.5, 0.0), (-1.0, 0.0), (0.0, 2.0), (0.3, -2.0)] {
        let at = Pose {
            x: 0.0,
            y: dy,
            heading: f64::to_radians(dh),
        };
        let all = segments(solve_planned(&v, at, 0.0, &trail, last, settings).0);
        arc_radii_at_least(&all, settings.limit(&v));
        let mut pose = at;
        let mut flips = 0;
        let mut sign = 0.0;
        for segment in &all[..all.len() - 1] {
            pose = end_pose(pose, std::slice::from_ref(segment));
            let h = pose.heading.to_degrees();
            if pose.x >= 24.0 + 3.0 * v.wheelbase() {
                assert!(h.abs() < 1.0, "{dy} {dh}: {h}° at x = {}", pose.x);
            }
            if pose.x >= 24.0 && h.abs() > 0.1 {
                if sign * h < 0.0 {
                    flips += 1;
                }
                sign = h;
            }
        }
        assert!(flips <= 2, "{dy} {dh}: {flips} sign changes");
        let end = end_pose(at, &all);
        assert!((end.x - last.x).hypot(end.y - last.y) <= 1e-3, "{end:?}");
    }
}

/// Without a trail, a pursuit click is the tangent arc (`Follow`).
#[test]
fn without_a_trail_it_is_the_tangent_arc() {
    let v = common::vehicle(BUS);
    let at = Pose {
        x: 1.0,
        y: 2.0,
        heading: 0.3,
    };
    for reverse in [false, true] {
        let settings = Settings::new(&v, Some(15.0), reverse);
        let target = if reverse {
            click(-20.0, -4.0)
        } else {
            click(25.0, 9.0)
        };
        assert_eq!(
            solve_planned(&v, at, 0.1, &[], target, settings).0,
            settings.follow(&v, at, 0.1, target)
        );
    }
}

/// The settings come from the vehicle: Ld = L (at least 1 m), step
/// max(0.25 m, L/20), and the limit is the set radius, never below the minimum.
#[test]
fn settings_follow_the_vehicle() {
    let v = common::vehicle(BUS);
    let s = Settings::new(&v, Some(1.0), false);
    assert_eq!(s.lookahead, v.wheelbase().max(1.0));
    assert_eq!(s.step, (v.wheelbase() / 20.0).max(0.25));
    assert_eq!(s.limit(&v), v.min_front_axle_radius());
    assert_eq!(Settings::new(&v, Some(30.0), false).limit(&v), 30.0);
    assert_eq!(
        Settings::new(&v, None, true).limit(&v),
        v.min_rear_axle_radius()
    );
}

/// A small deterministic generator (64-bit LCG), for the random cases.
struct Lcg(u64);

impl Lcg {
    /// Uniform in [0, 1).
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }
}

/// Random drags (wandering cursors that turn, go back over the trail and
/// loop) with several vehicles, forward and in reverse, and clicks at the
/// cursor, behind it and beside it: planning the click on the recorded
/// trail gives exactly what solving its stored trail at once gives, segments
/// and what it leaves out.
#[test]
fn random_drags_plan_as_they_solve_at_once() {
    let vehicles = [
        BUS,
        "yutong-e12",
        "ficha-automovil-toyota-corolla-hatch-2023",
        "redevu-tracto-semirremolque",
    ];
    let mut rng = Lcg(0x5EED_2026_1119);
    let mut cases = 0;
    let mut backed_off = 0;
    let mut rewound = 0;
    for id in vehicles {
        let v = common::vehicle(id);
        for reverse in [false, true] {
            for _ in 0..6 {
                let settings = Settings::new(&v, None, reverse);
                let at = Pose {
                    x: if reverse { v.wheelbase() } else { 0.0 },
                    y: 0.0,
                    heading: 0.0,
                };
                let sign = if reverse { -1.0 } else { 1.0 };
                let mut p = Pursuit::new(&v, at, 0.0, settings);
                let (mut x, mut y, mut h) = (0.0, 0.0, 0.0f64);
                for k in 0..600 {
                    // The heading wanders; now and then the cursor goes back.
                    h += rng.between(-0.12, 0.12);
                    let back = rng.next() < 0.03;
                    let run = rng.between(0.02, 0.4) * if back { -6.0 } else { 1.0 };
                    x += run * h.cos();
                    y += run * h.sin();
                    p.record(&v, click(sign * x, y));
                    if k % 50 != 49 {
                        continue;
                    }
                    let (sin, cos) = h.sin_cos();
                    let side = rng.between(-12.0, 12.0);
                    let behind = rng.between(1.0, 10.0);
                    for target in [
                        click(sign * x, y),
                        click(sign * (x - behind * cos), y - behind * sin),
                        click(sign * (x - side * sin), y + side * cos),
                    ] {
                        let planned = p.plan(&v, target);
                        let trail = &p.trail()[..planned.kept];
                        let (at_once, dropped) =
                            solve_planned(&v, at, 0.0, trail, target, settings);
                        assert_eq!(planned.solved(&p), at_once, "{id} {reverse} {k}");
                        assert_eq!(planned.dropped, dropped, "{id} {reverse} {k}");
                        cases += 1;
                        backed_off += usize::from(dropped >= 1.0);
                        rewound += usize::from(planned.kept < p.trail().len());
                    }
                }
            }
        }
    }
    eprintln!("{cases} clicks: {backed_off} back off, {rewound} rewind the trail");
    // The cases cover backing off and clicks that rewind the trail.
    assert!(cases >= 500, "{cases}");
    assert!(backed_off > 10, "{backed_off}");
    assert!(rewound > 10, "{rewound}");
}
