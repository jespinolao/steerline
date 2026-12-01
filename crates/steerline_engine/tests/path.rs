use steerline_engine::path::{
    arc_degrees, end_pose, sample, solve_click, solve_fixed_arc, Click, Path, Pose, Segment, Solved,
};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

fn click(x: f64, y: f64) -> Click {
    Click { x, y }
}

fn finite(s: &[Segment], at: Pose) -> bool {
    let e = end_pose(at, s);
    e.x.is_finite() && e.y.is_finite() && e.heading.is_finite()
}

#[test]
fn a_click_ahead_is_a_straight() {
    match solve_click(ORIGIN, click(10.0, 0.05), 12.0) {
        Solved::Segments(s) => match s[..] {
            [Segment::Straight { length }] => assert!((length - 10.0).abs() < 1e-9),
            _ => panic!("expected one straight, got {s:?}"),
        },
        other => panic!("expected segments, got {other:?}"),
    }
}

#[test]
fn a_quarter_turn_click_gives_the_tangent_arc() {
    let Solved::Segments(s) = solve_click(ORIGIN, click(10.0, 10.0), 5.0) else {
        panic!("expected segments");
    };
    let [Segment::Arc { radius, sweep }] = s[..] else {
        panic!("expected one arc, got {s:?}");
    };
    assert!((radius - 10.0).abs() < 1e-9);
    assert!((sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    let e = end_pose(ORIGIN, &s);
    assert!((e.x - 10.0).abs() < 1e-9 && (e.y - 10.0).abs() < 1e-9);
    assert!((e.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

#[test]
fn a_tight_click_is_clamped_to_the_minimum_radius() {
    let Solved::Clamped { segments, miss } = solve_click(ORIGIN, click(10.0, 10.0), 12.0) else {
        panic!("expected clamped");
    };
    let [Segment::Arc { radius, sweep }] = segments[..] else {
        panic!("expected one arc, got {segments:?}");
    };
    assert!((radius - 12.0).abs() < 1e-9);
    assert!((sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    let e = end_pose(ORIGIN, &segments);
    assert!((e.x - 12.0).abs() < 1e-9 && (e.y - 12.0).abs() < 1e-9);
    assert!((e.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!((miss - 2.8284).abs() < 1e-4);
}

#[test]
fn a_right_turn_click_sweeps_negative() {
    let Solved::Segments(s) = solve_click(ORIGIN, click(10.0, -10.0), 5.0) else {
        panic!("expected segments");
    };
    let e = end_pose(ORIGIN, &s);
    assert!((e.x - 10.0).abs() < 1e-9 && (e.y + 10.0).abs() < 1e-9);
    assert!((e.heading + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

#[test]
fn undrivable_clicks_are_rejected() {
    for c in [
        click(0.0, 0.0),
        click(-5.0, 0.0),
        click(-1.0, 5.0),
        click(0.005, 0.0),
        click(0.005, 0.0001),
    ] {
        assert!(
            matches!(solve_click(ORIGIN, c, 12.0), Solved::Rejected(_)),
            "{c:?}"
        );
    }
}

#[test]
fn degenerate_input_never_yields_nan() {
    let inputs = [
        (ORIGIN, click(f64::NAN, 1.0), 12.0),
        (ORIGIN, click(1.0, f64::INFINITY), 12.0),
        (ORIGIN, click(10.0, 10.0), 0.0),
        (ORIGIN, click(10.0, 10.0), f64::NAN),
        (ORIGIN, click(-10.0, 1e-12), 12.0),
        (
            Pose {
                x: 1e300,
                y: 0.0,
                heading: 0.0,
            },
            click(1e300, 1e-300),
            12.0,
        ),
    ];
    for (at, c, r) in inputs {
        match solve_click(at, c, r) {
            Solved::Rejected(_) => {}
            Solved::Segments(s) => assert!(finite(&s, at)),
            Solved::Clamped { segments, miss } => {
                assert!(miss.is_finite() && finite(&segments, at))
            }
        }
    }
}

#[test]
fn sampling_keeps_the_step() {
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Straight { length: 10.0 }],
    };
    let poses = sample(&path, 0.1);
    assert_eq!(poses.len(), 101);
    let last = poses[100];
    assert!((last.x - 10.0).abs() < 1e-9 && last.y.abs() < 1e-9);
}

#[test]
fn sampling_an_arc_ends_at_the_end_pose() {
    let segments = vec![
        Segment::Straight { length: 3.0 },
        Segment::Arc {
            radius: 8.0,
            sweep: 1.2,
        },
    ];
    let path = Path {
        start: ORIGIN,
        segments: segments.clone(),
    };
    let poses = sample(&path, 0.25);
    let e = end_pose(ORIGIN, &segments);
    let l = poses[poses.len() - 1];
    assert!(
        (l.x - e.x).abs() < 1e-9
            && (l.y - e.y).abs() < 1e-9
            && (l.heading - e.heading).abs() < 1e-9
    );
    for w in poses.windows(2) {
        assert!((w[1].x - w[0].x).hypot(w[1].y - w[0].y) <= 0.25 + 1e-9);
    }
}

#[test]
fn sampling_with_a_bad_step_returns_start_and_end_only() {
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Straight { length: 2.0 }],
    };
    for step in [0.0, -1.0, f64::NAN] {
        assert_eq!(sample(&path, step).len(), 2);
    }
}

/// Un solo arco de `solve_fixed_arc`: su radio y su barrido.
fn fixed(at: Pose, c: Click, radius: f64) -> (f64, f64) {
    match solve_fixed_arc(at, c, radius) {
        Solved::Segments(s) => match s[..] {
            [Segment::Arc { radius, sweep }] => (radius, sweep),
            _ => panic!("expected one arc, got {s:?}"),
        },
        other => panic!("expected segments, got {other:?}"),
    }
}

#[test]
fn a_fixed_arc_of_90_degrees_at_the_given_radius_ends_at_90_degrees() {
    // Centro en (0, 6): el clic está a 90° de la salida, en (6, 6) respecto de él.
    let (radius, sweep) = fixed(ORIGIN, click(6.0, 6.0), 6.0);
    assert_eq!(radius, 6.0);
    assert!(
        (sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "{sweep}"
    );
    let Solved::Segments(s) = solve_fixed_arc(ORIGIN, click(6.0, 6.0), 6.0) else {
        panic!()
    };
    let end = end_pose(ORIGIN, &s);
    assert!(
        (end.x - 6.0).abs() < 1e-9 && (end.y - 6.0).abs() < 1e-9,
        "{end:?}"
    );
    assert!((end.heading - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
}

#[test]
fn a_fixed_arc_ends_on_its_circle_at_the_bearing_of_the_click() {
    // El clic está fuera del círculo: el arco termina en el círculo, no en el clic.
    let (radius, sweep) = fixed(ORIGIN, click(20.0, 20.0), 5.0);
    assert_eq!(radius, 5.0);
    // Desde el centro (0, 5), el clic está a 45° de la horizontal.
    let expected = (15.0f64).atan2(20.0) + std::f64::consts::FRAC_PI_2;
    assert!((sweep - expected).abs() < 1e-12, "{sweep} vs {expected}");
    let Solved::Segments(s) = solve_fixed_arc(ORIGIN, click(20.0, 20.0), 5.0) else {
        panic!()
    };
    let end = end_pose(ORIGIN, &s);
    let bearing = (end.y - 5.0).atan2(end.x).to_degrees();
    let wanted = (15.0f64).atan2(20.0).to_degrees();
    assert!((bearing - wanted).abs() < 1e-9, "{bearing} vs {wanted}");
    assert!(((end.x).hypot(end.y - 5.0) - 5.0).abs() < 1e-9);
}

#[test]
fn a_fixed_arc_click_within_one_degree_of_the_heading_is_straight() {
    match solve_fixed_arc(ORIGIN, click(10.0, 0.05), 6.0) {
        Solved::Segments(s) => match s[..] {
            [Segment::Straight { length }] => assert!((length - 10.0).abs() < 1e-9),
            _ => panic!("expected one straight, got {s:?}"),
        },
        other => panic!("expected segments, got {other:?}"),
    }
    assert_eq!(arc_degrees(ORIGIN, click(10.0, 0.05), 6.0), 0.0);
}

#[test]
fn a_fixed_arc_can_sweep_359_degrees() {
    // Centro (0, 5); el punto a 359° del inicio, contra el sentido de giro.
    let a0 = -std::f64::consts::FRAC_PI_2;
    let a = a0 + 359.0f64.to_radians();
    let c = click(5.0 * a.cos(), 5.0 + 5.0 * a.sin());
    let (_, sweep) = fixed(ORIGIN, c, 5.0);
    assert!(
        (sweep.to_degrees() - 359.0).abs() < 1e-9,
        "{}",
        sweep.to_degrees()
    );
    assert!((arc_degrees(ORIGIN, c, 5.0) - 359.0).abs() < 1e-9);
}

#[test]
fn the_fixed_arc_side_is_the_side_of_the_click() {
    let (_, left) = fixed(ORIGIN, click(6.0, 6.0), 6.0);
    let (_, right) = fixed(ORIGIN, click(6.0, -6.0), 6.0);
    assert!(left > 0.0 && right < 0.0, "{left} {right}");
    assert!((left + right).abs() < 1e-12);
    // Una vuelta casi completa por el lado del clic: el clic a la derecha y
    // por detrás gira a la derecha.
    let (_, behind) = fixed(ORIGIN, click(-3.0, -2.0), 6.0);
    assert!(
        behind < 0.0 && behind > -2.0 * std::f64::consts::PI,
        "{behind}"
    );
}

#[test]
fn the_shown_fixed_arc_angle_is_the_sweep() {
    for c in [
        click(6.0, 6.0),
        click(20.0, 20.0),
        click(-3.0, 2.0),
        click(4.0, -9.0),
    ] {
        let (_, sweep) = fixed(ORIGIN, c, 5.0);
        assert!(
            (arc_degrees(ORIGIN, c, 5.0) - sweep.abs().to_degrees()).abs() < 1e-9,
            "{c:?}"
        );
    }
}

#[test]
fn a_fixed_arc_rejects_a_click_on_the_start_or_the_centre_or_bad_input() {
    assert!(matches!(
        solve_fixed_arc(ORIGIN, click(0.001, 0.0), 6.0),
        Solved::Rejected(_)
    ));
    assert!(matches!(
        solve_fixed_arc(ORIGIN, click(0.0, 6.0), 6.0),
        Solved::Rejected(_)
    ));
    assert!(matches!(
        solve_fixed_arc(ORIGIN, click(6.0, 6.0), 0.0),
        Solved::Rejected(_)
    ));
    assert!(matches!(
        solve_fixed_arc(ORIGIN, click(f64::NAN, 6.0), 6.0),
        Solved::Rejected(_)
    ));
}
