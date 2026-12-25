//! Dirección delantera con articulación del bastidor: la Caterpillar 140 gira
//! primero sus ruedas delanteras y, con ellas a tope, dobla el bastidor; el
//! tándem, sin dirección, sigue a la unión. Hacia adelante la guía es el
//! centro del eje delantero; en marcha atrás, el centro del tándem.
mod common;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use common::vehicle;
use steerline_engine::free::Reverse;
use steerline_engine::kinematics::{simulate, simulate_from, steer_after, Frame};
use steerline_engine::path::{end_pose, Click, Path, Pose, Segment, Solved};
use steerline_engine::plan_view::{PlanView, Role};
use steerline_engine::reverse::solve;
use steerline_engine::Vehicle;

const GRADER: &str = "ficha-motoniveladora-cat-140";
const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

fn segments(solved: Solved) -> Vec<Segment> {
    match solved {
        Solved::Segments(s) => s,
        other => panic!("{other:?}"),
    }
}

fn arc(radius: f64, sweep: f64) -> Path {
    Path {
        start: ORIGIN,
        segments: vec![Segment::Arc { radius, sweep }],
    }
}

/// La articulación de una postura: el rumbo del bastidor delantero menos el
/// del trasero.
fn bend(f: &Frame) -> f64 {
    f.halves[0].heading - f.halves[1].heading
}

/// El giro del eje delantero respecto de su bastidor: la marcha de su centro
/// (la del cuerpo equivalente más su ángulo) menos el rumbo del bastidor.
fn wheels(f: &Frame) -> f64 {
    f.units[0].heading + f.steer - f.halves[0].heading
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

#[test]
fn short_of_the_wheel_stop_the_grader_is_the_rigid_machine_with_its_frame_straight() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    // Un arco que las ruedas dan solas: 12 m > L / sen δ = 9,377 m.
    let radius = 12.0;
    assert!(radius > grader.wheelbase() / grader.max_steer.sin());
    let path = arc(radius, 2.0 * TAU);
    let frames = simulate(&grader, &path, 0.05);
    let rigid = Vehicle {
        units: vec![steerline_engine::Unit {
            rear_steering: None,
            ..grader.units[0].clone()
        }],
        ..grader.clone()
    };
    let same = simulate(&rigid, &path, 0.05);
    assert_eq!(frames.len(), same.len());
    for (f, r) in frames.iter().zip(&same) {
        assert_eq!(bend(f), 0.0, "s = {}", f.s);
        // El bastidor trasero es el cuerpo rígido, con el tándem en su eje.
        assert!(distance(f.halves[1].axle, r.units[0].axle) < 1e-9);
        assert!((f.halves[1].heading - r.units[0].heading).abs() < 1e-12);
        assert!(distance(f.units[0].axle, r.units[0].axle) < 1e-9);
        assert!(wheels(f).abs() <= frame.max_steer);
    }
    let last = frames.last().unwrap();
    let rear = distance(last.halves[1].axle, (0.0, radius));
    let want = (radius * radius - grader.wheelbase().powi(2)).sqrt();
    assert!((rear - want).abs() < 1e-3, "{rear} / {want}");
}

#[test]
fn at_full_lock_the_wheels_and_the_frame_sit_on_their_stops_about_the_tandem_line() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    for sign in [-1.0, 1.0] {
        let radius = grader.min_front_axle_radius();
        let frames = simulate(&grader, &arc(radius, sign * 3.0 * TAU), 0.01);
        let centre = (0.0, sign * radius);
        let f = frames.last().unwrap();
        let [lead, rear] = [f.halves[0], f.halves[1]];
        assert!(
            (bend(f) - sign * frame.max_articulation).abs() < 1e-6,
            "{}",
            bend(f)
        );
        assert!(
            (wheels(f) - sign * frame.max_steer).abs() < 1e-9,
            "{}",
            wheels(f)
        );
        // El eje delantero va por el recorrido y el tándem gira en su radio
        // mínimo, con el centro de giro sobre la recta de su eje.
        assert!((distance(lead.axle, centre) - radius).abs() < 1e-9);
        let tandem = distance(rear.axle, centre);
        assert!(
            (tandem - grader.min_rear_axle_radius()).abs() < 1e-4,
            "{tandem}"
        );
        let (s, c) = rear.heading.sin_cos();
        let along = (centre.0 - rear.axle.0) * c + (centre.1 - rear.axle.1) * s;
        assert!(along.abs() < 1e-4, "{along}");
        // Los dos bastidores se tocan en la unión.
        let joint = lead.world_point(-frame.front_arm, 0.0);
        assert!(distance(joint, rear.world_point(frame.rear_arm, 0.0)) < 1e-9);
        // La ficha: 7,5 m al centro del neumático delantero exterior.
        let track = grader.units[0].steer_axle.as_ref().unwrap().track;
        let outer = distance(lead.world_point(0.0, -sign * track / 2.0), centre);
        assert!((7.5..7.5001).contains(&outer), "{outer}");
        // Nunca más que los topes en todo el giro.
        for f in &frames {
            assert!(
                bend(f).abs() <= frame.max_articulation + 1e-9,
                "{}",
                bend(f)
            );
            assert!(wheels(f).abs() <= frame.max_steer + 1e-9, "{}", wheels(f));
        }
    }
}

#[test]
fn between_the_stops_the_frame_bends_only_as_much_as_the_turn_needs() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let radius = 8.0;
    assert!(radius < grader.wheelbase() / grader.max_steer.sin());
    let frames = simulate(&grader, &arc(radius, 2.0 * TAU), 0.01);
    let f = frames.last().unwrap();
    // Las ruedas a tope y la articulación que da ese radio:
    // R = (a cos α + c) / sen(α + δ).
    let alpha = bend(f);
    let (a, c) = (frame.front_arm, frame.rear_arm);
    let want = (a * alpha.cos() + c) / (alpha + frame.max_steer).sin();
    assert!((want - radius).abs() < 1e-5, "{alpha}: {want}");
    assert!(alpha > 0.0 && alpha < frame.max_articulation);
    assert!((wheels(f) - frame.max_steer).abs() < 1e-9);
    let tandem = distance(f.halves[1].axle, (0.0, radius));
    assert!(
        (tandem - frame.rear_radius_for_front(radius)).abs() < 1e-4,
        "{tandem}"
    );
}

#[test]
fn after_a_tight_turn_the_frame_straightens_before_the_wheels() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Arc {
                radius: grader.min_front_axle_radius(),
                sweep: PI,
            },
            Segment::Straight { length: 40.0 },
        ],
    };
    let frames = simulate(&grader, &path, 0.05);
    let turned = PI * grader.min_front_axle_radius();
    let mut straight_from = None;
    for f in frames.iter().filter(|f| f.s > turned) {
        if bend(f) == 0.0 {
            straight_from.get_or_insert(f.s);
        } else {
            // Mientras el bastidor esté doblado, las ruedas siguen a tope.
            assert!(straight_from.is_none(), "s = {}", f.s);
            assert!((wheels(f) - frame.max_steer).abs() < 1e-9);
        }
    }
    let from = straight_from.expect("se endereza");
    // El tándem, a 0,844 m de la unión, se alinea en menos de un metro.
    assert!(from - turned < 1.0, "{}", from - turned);
    let last = frames.last().unwrap();
    assert!(wheels(last).abs() < 0.01, "{}", wheels(last));
}

#[test]
fn the_steer_a_click_leaves_is_the_one_its_drawing_ends_with() {
    let grader = vehicle(GRADER);
    for segments in [
        vec![Segment::Arc {
            radius: grader.min_front_axle_radius(),
            sweep: 1.3,
        }],
        vec![
            Segment::Arc {
                radius: 8.0,
                sweep: -1.0,
            },
            Segment::Straight { length: 3.0 },
        ],
        vec![Segment::Arc {
            radius: 15.0,
            sweep: 0.6,
        }],
    ] {
        let path = Path {
            start: ORIGIN,
            segments: segments.clone(),
        };
        let frames = simulate(&grader, &path, 0.05);
        let drawn = frames.last().unwrap().steer;
        let solved = steer_after(&grader, ORIGIN, 0.0, &segments);
        assert!((drawn - solved).abs() < 1e-9, "{drawn} / {solved}");
        assert!(solved.abs() <= grader.front_steer_limit());
    }
}

/// Un clic de marcha atrás tras media vuelta a tope: el tándem retrocede
/// desde donde quedó, sin saltar, y por el recorrido de la guía.
#[test]
fn backing_up_after_a_tight_turn_starts_from_the_tandem_and_follows_its_line() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let ahead = vec![Segment::Arc {
        radius: grader.min_front_axle_radius(),
        sweep: PI,
    }];
    let at = end_pose(ORIGIN, &ahead);
    let steer = steer_after(&grader, ORIGIN, 0.0, &ahead);
    let guide = grader.reverse_guide(at, steer);
    let forward = simulate(
        &grader,
        &Path {
            start: ORIGIN,
            segments: ahead.clone(),
        },
        0.05,
    );
    let before = forward.last().unwrap().halves[1];
    assert!(distance((guide.x, guide.y), before.axle) < 1e-3);
    for how in [
        Reverse::FixedArc { radius: None },
        Reverse::Follow { radius: None },
    ] {
        // Un punto detrás del tándem, hacia la derecha de su marcha.
        let (s, c) = guide.heading.sin_cos();
        let click = Click {
            x: guide.x + 9.0 * c + 4.0 * s,
            y: guide.y + 9.0 * s - 4.0 * c,
        };
        let back = segments(solve(&grader, at, steer, click, how));
        assert!(back
            .iter()
            .all(|s| matches!(s, Segment::Reverse { frame: Some(f), .. } if *f == frame)));
        let mut all = ahead.clone();
        all.extend(back.iter().copied());
        let frames = simulate(
            &grader,
            &Path {
                start: ORIGIN,
                segments: all,
            },
            0.05,
        );
        assert!(!frames.is_empty());
        let cusp = frames.iter().position(|f| f.reverse).unwrap();
        // Sin salto en la cúspide: los dos bastidores siguen donde estaban y
        // dan el primer paso de 5 cm del tándem (el eje delantero, más lejos
        // del centro de giro, se mueve 6,6 cm).
        for (a, b) in frames[cusp - 1].halves.iter().zip(&frames[cusp].halves) {
            assert!(distance(a.axle, b.axle) < 0.07, "{a:?} / {b:?}");
            assert!((a.heading - b.heading).abs() < 0.015, "{a:?} / {b:?}");
        }
        // El tándem va por la línea de la guía: el arco del clic.
        let line = steerline_engine::path::sample(
            &Path {
                start: guide,
                segments: rear_arcs(&back),
            },
            0.01,
        );
        for f in &frames[cusp..] {
            let tandem = f.halves[1].axle;
            let near = line
                .iter()
                .map(|p| distance((p.x, p.y), tandem))
                .fold(f64::INFINITY, f64::min);
            assert!(near < 0.01, "s = {}: {near}", f.s);
            assert!(bend(f).abs() <= frame.max_articulation + 1e-9);
            assert!(wheels(f).abs() <= frame.max_steer + 1e-9);
        }
    }
}

/// Los arcos del centro del tándem de unos tramos de marcha atrás.
fn rear_arcs(reverse: &[Segment]) -> Vec<Segment> {
    reverse
        .iter()
        .map(|s| match *s {
            Segment::Reverse {
                length, curvature, ..
            } if curvature != 0.0 => Segment::Arc {
                radius: 1.0 / curvature.abs(),
                sweep: curvature * length,
            },
            Segment::Reverse { length, .. } => Segment::Straight { length },
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn backing_up_on_the_tightest_tandem_circle_bends_the_frame_to_its_stop() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    for sign in [-1.0, 1.0] {
        // El tándem retrocede tres cuartos de vuelta en su radio mínimo
        // (23,8 m): la articulación se acerca sola a su tope, sin pasarlo.
        let guide = grader.reverse_guide(ORIGIN, 0.0);
        let (s, c) = guide.heading.sin_cos();
        let r = grader.min_rear_axle_radius();
        let centre = (guide.x - sign * r * s, guide.y + sign * r * c);
        let (from_x, from_y) = (guide.x - centre.0, guide.y - centre.1);
        let (rs, rc) = (sign * 1.5 * PI).sin_cos();
        let click = Click {
            x: centre.0 + from_x * rc - from_y * rs,
            y: centre.1 + from_x * rs + from_y * rc,
        };
        let back = segments(solve(
            &grader,
            ORIGIN,
            0.0,
            click,
            Reverse::FixedArc { radius: None },
        ));
        let frames = simulate(
            &grader,
            &Path {
                start: ORIGIN,
                segments: back,
            },
            0.05,
        );
        let last = frames.last().unwrap();
        for f in &frames {
            assert!(bend(f).abs() <= frame.max_articulation + 1e-9);
        }
        assert!(
            (bend(last) + sign * frame.max_articulation).abs() < 0.02,
            "{} / {}",
            bend(last),
            frame.max_articulation
        );
    }
}

/// Seguir desde donde quedó otra trayectoria: los bastidores parten como
/// estaban.
#[test]
fn continuing_from_a_bent_grader_starts_with_its_frames_where_they_were() {
    let grader = vehicle(GRADER);
    let first = arc(grader.min_front_axle_radius(), 2.0);
    let frames = simulate(&grader, &first, 0.05);
    let end = frames.last().unwrap();
    assert!(bend(end).abs() > 0.1);
    let next = Path {
        start: end_pose(first.start, &first.segments),
        segments: vec![Segment::Straight { length: 5.0 }],
    };
    let more = simulate_from(&grader, &next, 0.05, &end.units);
    for (a, b) in end.halves.iter().zip(&more[0].halves) {
        assert!(distance(a.axle, b.axle) < 1e-9, "{a:?} / {b:?}");
        assert!((a.heading - b.heading).abs() < 1e-9, "{a:?} / {b:?}");
    }
}

/// Si el recorrido del eje delantero es más cerrado que el giro mínimo, como
/// en una transición del volante rápida (su curvatura es sen δ / L + dδ/ds),
/// el bastidor se dobla más allá de su tope. Esas posturas se marcan como las
/// de un remolque que pasa su articulación máxima
/// (`Sweep::over_articulation`), y solo esas: en el giro mínimo, con el
/// bastidor justo en su tope, no se marca ninguna.
#[test]
fn a_frame_bent_past_its_stop_is_flagged_and_one_on_its_stop_is_not() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let radius = grader.min_front_axle_radius();
    let flagged = |runs: &[(f64, f64)], s: f64| runs.iter().any(|&(a, b)| (a..=b).contains(&s));
    let tight = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Transition {
                length: 16.0,
                from_steer: 0.0,
                to_steer: grader.front_steer_limit(),
                wheelbase: grader.wheelbase(),
            },
            Segment::Arc { radius, sweep: PI },
        ],
    };
    let frames = simulate(&grader, &tight, 0.05);
    let runs = steerline_engine::sweep::preview(&grader, &frames, 5.0).over_articulation;
    let most = frames.iter().map(|f| bend(f).abs()).fold(0.0, f64::max);
    assert!(most.to_degrees() > 40.0, "{}°", most.to_degrees());
    for f in &frames {
        let over = bend(f).abs() > frame.max_articulation + 1e-9;
        assert_eq!(
            flagged(&runs, f.s),
            over,
            "s = {}: {}°",
            f.s,
            bend(f).to_degrees()
        );
    }
    // En sus topes: tres vueltas en el giro mínimo, una S de tope a tope y,
    // tras un recto, otra vuelta.
    let lock = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Arc {
                radius,
                sweep: 3.0 * TAU,
            },
            Segment::Arc { radius, sweep: -PI },
            Segment::Straight { length: 10.0 },
            Segment::Arc { radius, sweep: TAU },
        ],
    };
    for step in [0.01, 0.05] {
        let frames = simulate(&grader, &lock, step);
        assert!(frames
            .iter()
            .any(|f| (bend(f).abs() - frame.max_articulation).abs() < 1e-6));
        let sweep = steerline_engine::sweep::preview(&grader, &frames, 5.0);
        assert!(
            sweep.over_articulation.is_empty(),
            "{:?}",
            sweep.over_articulation
        );
    }
}

/// Dentro de la región par-impar de `rings`, o a no más de 5 mm de un borde.
fn covered(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> bool {
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    for ring in rings {
        let n = ring.len();
        for k in 0..n {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            if (a.0 > p.0) != (b.0 > p.0) && a.1 + (p.0 - a.0) * (b.1 - a.1) / (b.0 - a.0) > p.1 {
                inside = !inside;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            nearest = nearest.min((a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1));
        }
    }
    inside || nearest <= 0.005
}

/// La cabina va entera con el bastidor delantero, como en el modelo 3D: con
/// el bastidor en su tope, a cada lado, la planta hasta la cola del techo de
/// la cabina (6,62 m del frente, 0,43 m detrás de la unión), con el
/// rectángulo de la cabina, sigue al bastidor delantero, y desde el capó
/// (6,63 m), al trasero; y la huella cubre toda la planta.
#[test]
fn the_cab_rides_whole_on_the_front_frame_when_the_grader_bends() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let unit = &grader.units[0];
    let front = unit.steer_axle.as_ref().unwrap().position;
    let rear = unit.rear_axle.position;
    let joint = unit.front_overhang + frame.front_arm;
    let (cab_rear, hood) = (0.643 * unit.length, 0.644 * unit.length);
    assert!(cab_rear - joint > 0.42, "{}", cab_rear - joint);
    let straight = PlanView::aligned(&grader);
    let view = PlanView::new(&grader);
    for sign in [1.0, -1.0] {
        let frames = simulate(
            &grader,
            &arc(grader.min_front_axle_radius(), sign * 3.0 * TAU),
            0.05,
        );
        let f = frames.last().unwrap();
        assert!((bend(f).abs() - frame.max_articulation).abs() < 1e-6);
        let bent = view.at_frame(f);
        assert_eq!(bent.len(), straight.len());
        // Las esquinas traseras de la cabina y de su techo, a cada lado.
        let mut behind_the_joint = 0;
        for (a, b) in straight.iter().zip(&bent) {
            assert_eq!(a.points.len(), b.points.len());
            if a.role == Role::Tyre {
                continue;
            }
            for (&(ax, y), &at) in a.points.iter().zip(&b.points) {
                let x = -ax;
                let expected = if x <= cab_rear + 1e-9 {
                    behind_the_joint += usize::from(x > joint);
                    f.halves[0].world_point(front - x, y)
                } else if x >= hood - 1e-9 {
                    f.halves[1].world_point(rear - x, y)
                } else {
                    continue;
                };
                assert!(
                    distance(expected, at) < 1e-9,
                    "{sign}: ({x}, {y}) a {} m",
                    distance(expected, at)
                );
            }
        }
        assert_eq!(behind_the_joint, 4);
        let body = steerline_engine::sweep::sweep(&grader, &frames, 5.0).body;
        for &p in bent.iter().flat_map(|p| &p.points) {
            assert!(covered(&body, p), "{sign}: {p:?} fuera de la huella");
        }
    }
}

/// Al salir de un giro a tope por un recto, el eje delantero avanza sin girar:
/// con las ruedas en su tope, el bastidor trasero se alinea como la tractriz de
/// la unión, tan(ψ / 2) = tan(ψ₀ / 2) · exp(−s / c), hasta que la articulación
/// llega a cero; desde ahí el bastidor va recto y son las ruedas las que se
/// enderezan, con la batalla entera, tan(ψ / 2) = tan(δ / 2) · exp(−s / L). Hay
/// una postura donde pasa de una a la otra, con el bastidor recto y las ruedas
/// en su tope.
#[test]
fn leaving_a_full_lock_turn_the_frame_straightens_like_a_tractrix() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let radius = grader.min_front_axle_radius();
    for (sign, turns) in [(1.0, 3.0), (-1.0, 3.013)] {
        let path = Path {
            start: ORIGIN,
            segments: vec![
                Segment::Arc {
                    radius,
                    sweep: sign * turns * TAU,
                },
                Segment::Straight { length: 12.0 },
            ],
        };
        let frames = simulate(&grader, &path, 0.05);
        let turned = turns * TAU * radius;
        let decay =
            |from: f64, s: f64, arm: f64| 2.0 * ((from / 2.0).tan() * (-s / arm).exp()).atan();
        let (lock, stop) = (frame.full_lock(), frame.max_steer);
        let straight = frame.rear_arm * ((lock / 2.0).tan() / (stop / 2.0).tan()).ln();
        for f in frames.iter().filter(|f| f.s >= turned - 1e-9) {
            let s = f.s - turned;
            let (alpha, delta) = if s < straight {
                (decay(lock, s, frame.rear_arm) - stop, stop)
            } else {
                (0.0, decay(stop, s - straight, frame.wheelbase()))
            };
            let (got, wheel) = (sign * bend(f), sign * wheels(f));
            assert!((got - alpha).abs() < 5e-4, "a {s} m: {got} / {alpha}");
            assert!((wheel - delta).abs() < 5e-4, "a {s} m: {wheel} / {delta}");
        }
        let at = frames
            .iter()
            .find(|f| (f.s - turned - straight).abs() < 1e-3)
            .expect("una postura donde el bastidor queda recto");
        assert!(bend(at).abs() < 1e-9 && (sign * wheels(at) - stop).abs() < 1e-9);
    }
}

/// Cuánto queda `p` fuera de la región par-impar de `rings`, en metros.
fn outside(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> f64 {
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    for ring in rings {
        for (k, &a) in ring.iter().enumerate() {
            let b = ring[(k + 1) % ring.len()];
            if (a.0 > p.0) != (b.0 > p.0) && a.1 + (p.0 - a.0) * (b.1 - a.1) / (b.0 - a.0) > p.1 {
                inside = !inside;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            nearest = nearest.min((a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1));
        }
    }
    if inside {
        0.0
    } else {
        nearest
    }
}

/// La huella de paso 5 cm cubre la de paso 5 mm, a lo más a 0,3 mm, también
/// donde cambia de golpe cuánto gira un bastidor: en el comienzo de cada curva,
/// donde las ruedas llegan a su tope y el bastidor empieza a doblarse, y donde
/// vuelve a quedar recto, avanzando y en marcha atrás.
#[test]
fn the_sweep_misses_nothing_where_the_frame_starts_or_stops_bending() {
    let grader = vehicle(GRADER);
    let frame = grader.frame_steer().unwrap();
    let radius = grader.min_front_axle_radius();
    let straight = |length| Segment::Straight { length };
    let arc = |radius, sweep| Segment::Arc { radius, sweep };
    // `ahead` y después tramos de marcha atrás del centro del tándem, con las
    // curvaturas dadas.
    let back = |ahead: &[Segment], curvatures: &[f64]| {
        let mut segments = ahead.to_vec();
        let mut from_steer = steer_after(&grader, ORIGIN, 0.0, ahead);
        for &curvature in curvatures {
            let segment = Segment::Reverse {
                length: 5.017,
                curvature,
                wheelbase: grader.wheelbase(),
                from_steer,
                rear_ratio: 0.0,
                frame: Some(frame),
            };
            from_steer = steerline_engine::path::reverse_steer(&segment).unwrap();
            segments.push(segment);
        }
        segments
    };
    let tight = 1.0 / grader.min_rear_axle_radius();
    let cases = [
        (
            "90°",
            vec![straight(6.013), arc(radius, FRAC_PI_2), straight(10.0)],
        ),
        (
            "S",
            vec![
                straight(6.021),
                arc(radius, FRAC_PI_2),
                arc(radius, -FRAC_PI_2),
                straight(10.0),
            ],
        ),
        (
            "de un radio al otro",
            vec![straight(4.0), arc(8.0, 1.0), arc(15.0, 0.5), arc(7.0, 0.7)],
        ),
        (
            "atrás, recto y curva",
            back(&[], &[0.0, tight, 0.0, -tight]),
        ),
        (
            "atrás después de un giro a tope",
            back(&[arc(radius, 2.0)], &[0.0, tight, -tight]),
        ),
    ];
    for (name, segments) in cases {
        let path = Path {
            start: ORIGIN,
            segments,
        };
        let swept = |step| {
            let frames = simulate(&grader, &path, step);
            steerline_engine::sweep::sweep(&grader, &frames, 5.0).body
        };
        let (coarse, fine) = (swept(0.05), swept(0.005));
        let worst = fine
            .iter()
            .flatten()
            .map(|&p| (outside(&coarse, p), p))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        assert!(
            worst.0 < 3e-4,
            "{name}: faltan {} mm en {:?}",
            worst.0 * 1e3,
            worst.1
        );
    }
}
