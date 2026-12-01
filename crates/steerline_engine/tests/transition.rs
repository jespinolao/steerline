use steerline_engine::path::{end_pose, sample, transition_length, Path, Pose, Segment};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

/// Independent fine Euler integration of the bicycle equations: the body heading
/// theta turns by sin(delta) / L per metre and the front axle moves along theta + delta.
fn reference(start: Pose, length: f64, from: f64, to: f64, wheelbase: f64, n: usize) -> Pose {
    let h = length / n as f64;
    let (mut x, mut y, mut theta) = (start.x, start.y, start.heading - from);
    for i in 0..n {
        let s = i as f64 * h;
        let delta = from + (to - from) * s / length;
        x += h * (theta + delta).cos();
        y += h * (theta + delta).sin();
        theta += h * delta.sin() / wheelbase;
    }
    Pose {
        x,
        y,
        heading: theta + to,
    }
}

#[test]
fn transition_length_is_the_steer_change_over_the_rate() {
    assert_eq!(transition_length(0.0, 0.5, 0.25), 2.0);
    assert_eq!(transition_length(0.3, -0.2, 0.25), 2.0);
}

#[test]
fn a_transition_matches_a_fine_reference_integration() {
    let seg = Segment::Transition {
        length: 20.0,
        from_steer: 0.0,
        to_steer: 0.6,
        wheelbase: 6.0,
    };
    let got = end_pose(ORIGIN, &[seg]);
    let want = reference(ORIGIN, 20.0, 0.0, 0.6, 6.0, 2_000_000);
    assert!(
        (got.x - want.x).hypot(got.y - want.y) < 1e-4,
        "{got:?} {want:?}"
    );
    assert!(
        (got.heading - want.heading).abs() < 1e-6,
        "{got:?} {want:?}"
    );
}

#[test]
fn a_transition_and_its_reverse_end_with_body_and_path_aligned() {
    let wheelbase = 5.0;
    let up = Segment::Transition {
        length: 10.0,
        from_steer: 0.0,
        to_steer: 0.5,
        wheelbase,
    };
    let down = Segment::Transition {
        length: 10.0,
        from_steer: 0.5,
        to_steer: 0.0,
        wheelbase,
    };
    let end = end_pose(ORIGIN, &[up, down]);
    let mid = reference(ORIGIN, 10.0, 0.0, 0.5, wheelbase, 1_000_000);
    let fin = reference(mid, 10.0, 0.5, 0.0, wheelbase, 1_000_000);
    // delta ends at 0, so the path heading is the body heading.
    assert!((end.heading - fin.heading).abs() < 1e-6, "{end:?} {fin:?}");
}

#[test]
fn sample_walks_through_a_transition() {
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Straight { length: 3.0 },
            Segment::Transition {
                length: 8.0,
                from_steer: 0.0,
                to_steer: 0.4,
                wheelbase: 5.0,
            },
            Segment::Straight { length: 3.0 },
        ],
    };
    let pts = sample(&path, 0.05);
    for w in pts.windows(2).take(pts.len() - 2) {
        let d = (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
        assert!((d - 0.05).abs() < 1e-3, "gap {d}");
    }
    assert_eq!(*pts.last().unwrap(), end_pose(ORIGIN, &path.segments));
}
