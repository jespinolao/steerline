use std::f64::consts::{FRAC_PI_2, PI};
use std::time::{Duration, Instant};

use steerline_engine::kinematics::{
    lead_steer_after, simulate, simulate_from, units_at_from, Frame,
};
use steerline_engine::library::builtin;
use steerline_engine::path::{length, transition_length, Path, Pose, Segment};
use steerline_engine::{Axle, Source, Unit, Variant, Vehicle};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};
const STEP: f64 = 0.05;

fn axle(position: f64) -> Axle {
    Axle {
        position,
        track: 2.0,
        tyre_width: 0.3,
    }
}

fn synthetic_source() -> Source {
    Source {
        document: "vehículo sintético de prueba".into(),
        locator: "tests/kinematics.rs".into(),
        variant: Variant::Standard,
        fields: vec![],
        derived: None,
    }
}

/// Unidad tractora sintética: voladizos de 1 m y 2 m.
fn tractor(wheelbase: f64, hitch: Option<f64>) -> Unit {
    Unit {
        length: 1.0 + wheelbase + 2.0,
        width: 2.5,
        front_overhang: 1.0,
        rear_overhang: 2.0,
        height: None,
        corner_chamfer: 0.0,
        body: Vec::new(),
        steer_axle: Some(axle(1.0)),
        rear_axle: axle(1.0 + wheelbase),
        hitch_from_rear_axle: hitch,
        towed_from_hitch: None,
        rear_steering: None,
    }
}

fn vehicle(units: Vec<Unit>) -> Vehicle {
    let articulated = units.len() > 1;
    let v = Vehicle {
        id: "synthetic".into(),
        name: "Sintético".into(),
        class: "prueba".into(),
        units,
        max_steer: 45f64.to_radians(),
        max_articulation: articulated.then(|| 70f64.to_radians()),
        silhouette: None,
        sources: vec![synthetic_source()],
    };
    assert_eq!(v.validate(), Ok(()));
    v
}

fn rigid(wheelbase: f64) -> Vehicle {
    vehicle(vec![tractor(wheelbase, None)])
}

/// Tractor de 5 m entre ejes, enganche a 0.5 m del eje trasero y
/// semirremolque de 10 m del enganche a su eje.
fn articulated() -> Vehicle {
    let trailer = Unit {
        length: 12.0,
        width: 2.5,
        front_overhang: 1.0,
        rear_overhang: 1.0,
        height: None,
        corner_chamfer: 0.0,
        body: Vec::new(),
        steer_axle: None,
        rear_axle: axle(11.0),
        hitch_from_rear_axle: None,
        towed_from_hitch: Some(10.0),
        rear_steering: None,
    };
    vehicle(vec![tractor(5.0, Some(0.5)), trailer])
}

fn path(segments: Vec<Segment>) -> Path {
    Path {
        start: ORIGIN,
        segments,
    }
}

fn dist(p: (f64, f64), q: (f64, f64)) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

fn last(frames: &[Frame]) -> &Frame {
    frames.last().expect("frames")
}

#[test]
fn straight_keeps_the_rear_axle_on_the_line() {
    let v = rigid(6.0);
    let frames = simulate(&v, &path(vec![Segment::Straight { length: 30.0 }]), STEP);
    assert_eq!(frames[0].s, 0.0);
    let end = last(&frames);
    assert!((end.s - 30.0).abs() < 1e-9, "s = {}", end.s);
    let rear = &end.units[0];
    assert!((rear.axle.0 - 24.0).abs() < 1e-6, "x = {}", rear.axle.0);
    assert!(rear.axle.1.abs() < 1e-6, "y = {}", rear.axle.1);
    assert!(rear.heading.abs() < 1e-9);
    for f in &frames {
        assert!(f.units[0].axle.1.abs() < 1e-6 && f.steer.abs() < 1e-9);
    }
}

#[test]
fn starts_aligned_behind_the_path_start() {
    let v = articulated();
    let start = Pose {
        x: 3.0,
        y: -2.0,
        heading: FRAC_PI_2,
    };
    let frames = simulate(
        &v,
        &Path {
            start,
            segments: vec![Segment::Straight { length: 5.0 }],
        },
        STEP,
    );
    let first = &frames[0];
    // Eje trasero del tractor 5 m detrás; el del semirremolque, 0.5 + 10 m más atrás.
    assert!(dist(first.units[0].axle, (3.0, -7.0)) < 1e-9);
    assert!(dist(first.units[1].axle, (3.0, -17.5)) < 1e-9);
    for u in &first.units {
        assert!((u.heading - FRAC_PI_2).abs() < 1e-12);
    }
    assert_eq!(first.articulation, vec![0.0]);
}

/// Seguir desde las posturas en que un recorrido dejó al vehículo da lo
/// mismo que simular todo de una vez; desde las posturas alineadas, lo mismo
/// que `simulate`.
#[test]
fn simulating_from_given_poses_continues_where_the_vehicle_was_left() {
    let v = articulated();
    let radius = 15.0;
    let whole = path(vec![
        Segment::Straight { length: 10.0 },
        Segment::Arc {
            radius,
            sweep: 25.0 / radius,
        },
        Segment::Straight { length: 10.0 },
    ]);
    let all = simulate(&v, &whole, STEP);
    // Cortado a los 20 m (múltiplo del paso): 10 m de recto y 10 m de arco.
    let head = path(vec![
        Segment::Straight { length: 10.0 },
        Segment::Arc {
            radius,
            sweep: 10.0 / radius,
        },
    ]);
    let first = simulate(&v, &head, STEP);
    let at = steerline_engine::path::end_pose(head.start, &head.segments);
    let tail = Path {
        start: at,
        segments: vec![
            Segment::Arc {
                radius,
                sweep: 15.0 / radius,
            },
            Segment::Straight { length: 10.0 },
        ],
    };
    let rest = simulate_from(&v, &tail, STEP, &last(&first).units);
    assert_eq!(rest[0].units, last(&first).units);
    let (a, b) = (last(&all), last(&rest));
    for (p, q) in a.units.iter().zip(&b.units) {
        assert!(dist(p.axle, q.axle) < 1e-6, "{p:?} / {q:?}");
        assert!((p.heading - q.heading).abs() < 1e-6, "{p:?} / {q:?}");
    }
    // Partir alineado no es lo mismo: el semirremolque queda girado distinto.
    let aligned = simulate(&v, &tail, STEP);
    let gap = (last(&aligned).units[1].heading - b.units[1].heading).abs();
    assert!(gap > 1e-3, "{gap}");
    // Desde las posturas alineadas, igual que `simulate`.
    assert_eq!(simulate_from(&v, &tail, STEP, &aligned[0].units), aligned);
}

/// Las posturas a una distancia son las del final de la simulación de los
/// primeros metros del recorrido, caiga o no en un paso.
#[test]
fn the_units_at_a_distance_are_those_of_simulating_up_to_it() {
    let v = articulated();
    let radius = 15.0;
    let arc = |len: f64| Segment::Arc {
        radius,
        sweep: -len / radius,
    };
    let whole = path(vec![
        Segment::Straight { length: 10.0 },
        arc(25.0),
        Segment::Straight { length: 10.0 },
    ]);
    let total = 45.0;
    let at = [0.0, 7.0, 10.0, 17.123, 20.02, 34.999_99, total];
    let got = units_at_from(&v, &whole, STEP, None, &at);
    assert_eq!(got.len(), at.len());
    for (&s, units) in at.iter().zip(&got) {
        let head = if s <= 10.0 {
            vec![Segment::Straight { length: s }]
        } else if s <= 35.0 {
            vec![Segment::Straight { length: 10.0 }, arc(s - 10.0)]
        } else {
            vec![
                Segment::Straight { length: 10.0 },
                arc(25.0),
                Segment::Straight { length: s - 35.0 },
            ]
        };
        let frames = simulate(&v, &path(head), STEP);
        for (p, q) in last(&frames).units.iter().zip(units) {
            assert!(dist(p.axle, q.axle) < 1e-9, "s = {s}: {p:?} / {q:?}");
            assert!(
                (p.heading - q.heading).abs() < 1e-9,
                "s = {s}: {p:?} / {q:?}"
            );
        }
    }
}

/// After a cusp the units at a distance in the forward run are still those of
/// simulating up to it: the poses are found by their travel, not by an index
/// that the cusp would shift.
#[test]
fn the_units_at_a_distance_after_a_cusp_are_those_of_simulating_up_to_it() {
    let v = articulated();
    let radius = 15.0;
    let arc = |len: f64| Segment::Arc {
        radius,
        sweep: len / radius,
    };
    let back = Segment::Reverse {
        rear_ratio: 0.0,
        length: 6.021,
        curvature: 0.0,
        wheelbase: v.wheelbase(),
        from_steer: 0.0,
        frame: None,
    };
    let head = [Segment::Straight { length: 10.013 }, back];
    let before = 10.013 + 6.021;
    let mut segments = head.to_vec();
    segments.extend([Segment::Straight { length: 4.0 }, arc(20.0)]);
    let whole = path(segments);
    let at = [before + 1.017, before + 4.0, before + 13.333, before + 24.0];
    let got = units_at_from(&v, &whole, STEP, None, &at);
    assert_eq!(got.len(), at.len());
    for (&s, units) in at.iter().zip(&got) {
        let x = s - before;
        let mut prefix = head.to_vec();
        if x <= 4.0 {
            prefix.push(Segment::Straight { length: x });
        } else {
            prefix.extend([Segment::Straight { length: 4.0 }, arc(x - 4.0)]);
        }
        let frames = simulate(&v, &path(prefix), STEP);
        for (p, q) in last(&frames).units.iter().zip(units) {
            assert!(dist(p.axle, q.axle) < 1e-9, "s = {s}: {p:?} / {q:?}");
            assert!(
                (p.heading - q.heading).abs() < 1e-9,
                "s = {s}: {p:?} / {q:?}"
            );
        }
    }
}

#[test]
fn steady_circle_matches_the_analytic_rear_radius() {
    let v = rigid(6.0);
    let r = 15.0;
    let frames = simulate(
        &v,
        &path(vec![Segment::Arc {
            radius: r,
            sweep: 6.0 * PI,
        }]),
        STEP,
    );
    let centre = (0.0, r);
    let expected = (r * r - 36.0f64).sqrt();
    assert!((expected - 13.7477).abs() < 1e-4);
    let end = last(&frames);
    let rear_radius = dist(end.units[0].axle, centre);
    assert!(
        (rear_radius - expected).abs() < 0.01,
        "rear radius {rear_radius}"
    );
    // Dirección de la bicicleta en régimen: sen δ = L / R, a la izquierda.
    let steer = (6.0f64 / r).asin();
    assert!((end.steer - steer).abs() < 1e-3, "steer {}", end.steer);
}

#[test]
fn every_unit_keeps_its_distance_to_its_guide() {
    let v = articulated();
    let p = path(vec![
        Segment::Straight { length: 10.0 },
        Segment::Arc {
            radius: 15.0,
            sweep: FRAC_PI_2,
        },
        Segment::Arc {
            radius: 20.0,
            sweep: -FRAC_PI_2,
        },
    ]);
    let frames = simulate(&v, &p, STEP);
    let front = steerline_engine::path::sample(&p, STEP);
    assert_eq!(frames.len(), front.len());
    assert!(frames
        .iter()
        .all(|f| f.units.len() == v.units.len() && f.articulation.len() == v.units.len() - 1));
    for (f, g) in frames.iter().zip(&front) {
        let t = &f.units[0];
        assert!((dist(t.axle, (g.x, g.y)) - 5.0).abs() < 1e-9);
        let (s, c) = t.heading.sin_cos();
        let hitch = (t.axle.0 - 0.5 * c, t.axle.1 - 0.5 * s);
        assert!((dist(f.units[1].axle, hitch) - 10.0).abs() < 1e-9);
    }
}

#[test]
fn articulated_inner_path_is_tighter() {
    let p = path(vec![
        Segment::Straight { length: 20.0 },
        Segment::Arc {
            radius: 15.0,
            sweep: FRAC_PI_2,
        },
        Segment::Straight { length: 40.0 },
    ]);
    let centre = (20.0, 15.0);
    let min_radius = |v: &Vehicle| {
        simulate(v, &p, STEP)
            .iter()
            .map(|f| dist(f.units.last().unwrap().axle, centre))
            .fold(f64::INFINITY, f64::min)
    };
    let semi = min_radius(&articulated());
    let truck = min_radius(&rigid(5.0));
    assert!(semi < truck, "semitrailer {semi} vs rigid {truck}");
}

#[test]
fn articulation_angle_is_reported() {
    let v = articulated();
    let turn = |sweep: f64| {
        let p = path(vec![
            Segment::Straight { length: 20.0 },
            Segment::Arc {
                radius: 15.0,
                sweep,
            },
        ]);
        last(&simulate(&v, &p, STEP)).clone()
    };
    let left = turn(FRAC_PI_2);
    assert_eq!(left.articulation.len(), 1);
    let a = left.articulation[0];
    assert!(a > 0.0, "left turn articulation {a}");
    assert!((a - (left.units[0].heading - left.units[1].heading)).abs() < 1e-12);
    let right = turn(-FRAC_PI_2);
    assert!(
        (right.articulation[0] + a).abs() < 1e-9,
        "mirror {}",
        right.articulation[0]
    );
}

/// Sin la medida del enganche no se simula un vehículo a medias: en release
/// no hay `Frame`; en depuración falla la aserción de vehículo válido.
#[test]
#[cfg_attr(debug_assertions, should_panic(expected = "vehículo no válido"))]
fn invalid_vehicle_gives_no_frames() {
    let mut v = articulated();
    v.units[0].hitch_from_rear_axle = None;
    let frames = simulate(&v, &path(vec![Segment::Straight { length: 5.0 }]), STEP);
    assert!(frames.is_empty(), "{} frames", frames.len());
}

#[test]
fn rigid_vehicle_has_no_articulation() {
    let frames = simulate(
        &rigid(6.0),
        &path(vec![Segment::Arc {
            radius: 15.0,
            sweep: 1.0,
        }]),
        STEP,
    );
    assert!(frames
        .iter()
        .all(|f| f.units.len() == 1 && f.articulation.is_empty()));
}

#[test]
fn step_is_capped_by_the_wheelbase() {
    // 2 m entre ejes: paso máximo 0.02 m aunque se pida 0.05 m.
    let frames = simulate(
        &rigid(2.0),
        &path(vec![Segment::Straight { length: 1.0 }]),
        STEP,
    );
    assert_eq!(frames.len(), 51);
    assert!((frames[1].s - 0.02).abs() < 1e-12);
}

#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn preview_is_fast_on_a_long_path() {
    let v = articulated();
    let mut segments = Vec::new();
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        segments.push(Segment::Straight { length: 26.4 });
        segments.push(Segment::Arc {
            radius: 15.0,
            sweep: side * FRAC_PI_2,
        });
    }
    let p = path(segments);
    let total = 10.0 * (26.4 + 15.0 * FRAC_PI_2);
    assert!((total - 499.6).abs() < 1.0);
    let _ = simulate(&v, &p, STEP);
    let mut slowest = Duration::ZERO;
    for _ in 0..5 {
        let t = Instant::now();
        let frames = simulate(&v, &p, STEP);
        let took = t.elapsed();
        assert!(frames.len() > 9_000);
        slowest = slowest.max(took);
    }
    eprintln!("simulate 500 m: slowest of 5 runs {slowest:?}");
    assert!(slowest < Duration::from_millis(50), "took {slowest:?}");
}

#[test]
fn after_a_long_arc_the_lead_steer_is_the_steady_one() {
    let steer = lead_steer_after(
        6.0,
        ORIGIN,
        0.0,
        &[Segment::Arc {
            radius: 10.0,
            sweep: 3.0 * PI,
        }],
    );
    assert!((steer - (6.0f64 / 10.0).asin()).abs() < 1e-3, "{steer}");
}

#[test]
fn after_a_straight_from_aligned_the_lead_steer_is_zero() {
    let steer = lead_steer_after(6.0, ORIGIN, 0.0, &[Segment::Straight { length: 20.0 }]);
    assert!(steer.abs() < 1e-12, "{steer}");
}

/// Recorrido recto, transición 0 a 0,5, arco estable, transición de vuelta y recto;
/// devuelve el recorrido y los δ planificados por tramo.
fn planned_transition(wheelbase: f64) -> (Path, Vec<(f64, f64, f64, f64)>) {
    let t = transition_length(0.0, 0.5, 0.2);
    let segments = vec![
        Segment::Straight { length: 5.0 },
        Segment::Transition {
            length: t,
            from_steer: 0.0,
            to_steer: 0.5,
            wheelbase,
        },
        Segment::Arc {
            radius: wheelbase / 0.5f64.sin(),
            sweep: PI / 3.0,
        },
        Segment::Transition {
            length: t,
            from_steer: 0.5,
            to_steer: 0.0,
            wheelbase,
        },
        Segment::Straight { length: 10.0 },
    ];
    // (inicio, fin, δ al inicio, δ al final) de cada tramo.
    let deltas = [(0.0, 0.0), (0.0, 0.5), (0.5, 0.5), (0.5, 0.0), (0.0, 0.0)];
    let mut at = 0.0;
    let planned = segments
        .iter()
        .zip(deltas)
        .map(|(seg, (a, b))| {
            let start = at;
            at += length(seg);
            (start, at, a, b)
        })
        .collect();
    (path(segments), planned)
}

fn planned_steer(planned: &[(f64, f64, f64, f64)], s: f64) -> f64 {
    let &(start, end, a, b) = planned
        .iter()
        .find(|p| s <= p.1)
        .unwrap_or_else(|| planned.last().unwrap());
    a + (b - a) * (s - start) / (end - start)
}

fn assert_follows_planned_transition(vehicle: &Vehicle) {
    let (p, planned) = planned_transition(vehicle.wheelbase());
    let frames = simulate(vehicle, &p, STEP);
    assert!(frames.len() > 100);
    let tolerance = 0.1f64.to_radians();
    // `Frame::steer` es el ángulo medio del paso que llega al fotograma: se
    // compara con el planificado a la mitad de ese paso (el primero toma el suyo).
    for (k, f) in frames.iter().enumerate() {
        let (from, to) = if k == 0 {
            (frames[0].s, frames[1].s)
        } else {
            (frames[k - 1].s, f.s)
        };
        let want = planned_steer(&planned, (from + to) / 2.0);
        assert!(
            (f.steer - want).abs() < tolerance,
            "s = {}: steer {} vs planned {}",
            f.s,
            f.steer,
            want
        );
        // Y `Frame::arrives`, el de la postura misma.
        let want = planned_steer(&planned, f.s);
        assert!(
            (f.arrives - want).abs() < 1e-4,
            "s = {}: arrives {} vs planned {}",
            f.s,
            f.arrives,
            want
        );
    }
}

fn builtin_vehicle(id: &str) -> Vehicle {
    builtin().into_iter().find(|v| v.id == id).unwrap()
}

#[test]
fn simulate_follows_a_planned_transition() {
    assert_follows_planned_transition(&builtin_vehicle("yutong-e12"));
}

#[test]
fn simulate_follows_a_transition_on_the_articulated_bus() {
    assert_follows_planned_transition(&builtin_vehicle("redevu-bus-articulado-clase-c"));
}
