//! El clic Libre con el vehículo detenido (`path::stop_and_steer`): en el
//! clic el vehículo puede detenerse y girar el volante, hasta el tope; desde
//! ahí va con el volante fijo hasta el clic siguiente, un arco de volante
//! constante, que es una rotación rígida alrededor de un centro sobre la
//! línea del eje trasero. El recorrido del eje delantero puede quebrar en el
//! clic; la carrocería, no.

mod common;

use steerline_engine::free::{FreeSteer, Reverse};
use steerline_engine::kinematics::{simulate, simulate_from, steer_after, Frame, UnitPose};
use steerline_engine::path::{
    cusps, end_pose, length, solve_tangent, stop_and_steer, Click, Path, Pose, Segment, Solved,
    BEHIND, INSIDE_CIRCLE, TOO_CLOSE,
};
use steerline_engine::simulation::{
    simulate_with, stopped_turn_speeds, DrawnStep, SimulationOptions,
};
use steerline_engine::speed::{speed_profile, speed_profile_capped, SpeedProfile, SpeedSettings};
use steerline_engine::sweep::{preview, sweep};
use steerline_engine::Vehicle;

/// El bus interurbano de REDEVU: L = 7,62 m, tope 37,8°, radio mínimo del
/// eje delantero 12,43 m.
const BUS: &str = "redevu-bus-interurbano";
const LOADER: &str = "ficha-cargador-cat-950gc";
const FORKLIFT: &str = "ficha-horquilla-linde-h25d";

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
        other => panic!("se esperaban tramos: {other:?}"),
    }
}

fn miss(at: Pose, s: &[Segment], c: Click) -> f64 {
    let e = end_pose(at, s);
    (e.x - c.x).hypot(e.y - c.y)
}

/// El clic al que llega el eje delantero de `v`, alineado en el origen,
/// girando detenido a `delta` y avanzando con el volante fijo hasta que la
/// carrocería gira `sweep`.
fn click_for(v: &Vehicle, delta: f64, sweep: f64) -> Click {
    let radius = v.steering_wheelbase() / delta.sin().abs();
    let turned = Pose {
        heading: delta,
        ..ORIGIN
    };
    let end = end_pose(
        turned,
        &[Segment::Arc {
            radius,
            sweep: sweep.copysign(delta),
        }],
    );
    click(end.x, end.y)
}

/// El giro detenido y el arco de `s`, que tiene que ser `[Pivot, Arc]`.
fn pivot_and_arc(s: &[Segment]) -> ((f64, f64, f64), (f64, f64)) {
    match *s {
        [Segment::Pivot {
            from_steer,
            to_steer,
            turn,
        }, Segment::Arc { radius, sweep }] => ((from_steer, to_steer, turn), (radius, sweep)),
        _ => panic!("se esperaba un giro detenido y un arco: {s:?}"),
    }
}

/// Un clic a 8 m adelante y 6 m a la izquierda queda dentro del círculo de
/// giro del arco tangente (pediría 8,33 m de radio, menos que 12,43 m), pero
/// detenido el bus gira las ruedas a 22,4° y llega a él.
#[test]
fn a_click_inside_the_tangent_circle_is_reached_steering_stopped() {
    let bus = common::vehicle(BUS);
    let c = click(8.0, 6.0);
    assert_eq!(
        solve_tangent(ORIGIN, c, bus.min_front_axle_radius()),
        Solved::Rejected(INSIDE_CIRCLE)
    );
    let s = segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None));
    let l = bus.steering_wheelbase();
    // tan δ = 2L·sen α / (d + 2L·cos α), con d = 10 m y α = atan(6 / 8).
    let want = (2.0 * l * 0.6).atan2(10.0 + 2.0 * l * 0.8);
    assert!((want.to_degrees() - 22.39).abs() < 0.01, "{want}");
    let ((from, to, turn), (radius, sweep)) = pivot_and_arc(&s);
    assert_eq!(from, 0.0);
    assert!((to - want).abs() < 1e-12, "{to} / {want}");
    assert!((turn - want).abs() < 1e-12, "{turn}");
    assert!((radius - l / want.sin()).abs() < 1e-9, "{radius}");
    assert!(sweep > 0.0);
    assert!(miss(ORIGIN, &s, c) < 1e-9, "{s:?}");
}

/// Un clic que pide más que el tope se rechaza con el error de hoy; uno
/// detrás del vehículo, y uno demasiado cerca, también.
#[test]
fn a_click_beyond_the_lock_is_refused() {
    let bus = common::vehicle(BUS);
    // (3; 4): tan δ = 2L·0,8 / (5 + 2L·0,6), δ = 40,8° > 37,8°.
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, click(3.0, 4.0), None),
        Solved::Rejected(INSIDE_CIRCLE)
    );
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, click(-3.0, 1.0), None),
        Solved::Rejected(BEHIND)
    );
    // Lejos y casi de lado hacia atrás: con poco volante, más de media vuelta.
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, click(-30.0, 40.0), None),
        Solved::Rejected(BEHIND)
    );
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, click(0.005, 0.0), None),
        Solved::Rejected(TOO_CLOSE)
    );
}

/// Con el volante derecho y el clic sobre el rumbo, un recto y nada más: no
/// hay giro detenido de 0°.
#[test]
fn a_click_straight_ahead_adds_no_pivot() {
    let bus = common::vehicle(BUS);
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, click(20.0, 0.0), None),
        Solved::Segments(vec![Segment::Straight { length: 20.0 }])
    );
}

/// Con el radio del Volante (25 m: asen(7,62 / 25) = 17,7°), el giro
/// detenido no pasa del ángulo de ese radio.
#[test]
fn the_volante_radius_caps_the_stopped_steer() {
    let bus = common::vehicle(BUS);
    let (twenty, fifteen) = (20f64.to_radians(), 15f64.to_radians());
    let sweep = 30f64.to_radians();
    let far = click_for(&bus, twenty, sweep);
    let near = click_for(&bus, fifteen, sweep);
    assert_eq!(
        stop_and_steer(&bus, ORIGIN, 0.0, far, Some(25.0)),
        Solved::Rejected(INSIDE_CIRCLE)
    );
    let s = segments(stop_and_steer(&bus, ORIGIN, 0.0, far, None));
    assert!((pivot_and_arc(&s).0 .1 - twenty).abs() < 1e-9, "{s:?}");
    let s = segments(stop_and_steer(&bus, ORIGIN, 0.0, near, Some(25.0)));
    assert!((pivot_and_arc(&s).0 .1 - fifteen).abs() < 1e-9, "{s:?}");
    assert!(miss(ORIGIN, &s, near) < 1e-9);
}

/// Una máquina de articulación central no gira detenida: girar en el lugar
/// dobla su bastidor y mueve la carrocería, que el motor no modela. Su clic
/// es el arco tangente de siempre.
#[test]
fn an_articulated_machine_keeps_the_tangent_arc() {
    let loader = common::vehicle(LOADER);
    assert!(!loader.steers_in_place());
    assert!(common::vehicle(BUS).steers_in_place());
    let r = loader.min_front_axle_radius();
    for c in [click(10.0, 3.0), click(4.0, 3.0), click(30.0, -12.0)] {
        assert_eq!(
            stop_and_steer(&loader, ORIGIN, 0.1, c, None),
            solve_tangent(ORIGIN, c, r),
            "{c:?}"
        );
    }
}

/// Con dirección solo trasera las ruedas delanteras van fijas: con el volante
/// trasero fijo, el eje delantero va por el arco tangente. En el clic las
/// ruedas traseras giran detenidas, sin quiebre del recorrido.
#[test]
fn a_rear_only_machine_steers_its_rear_wheels_stopped_on_the_tangent_arc() {
    let fork = common::vehicle(FORKLIFT);
    assert!(fork.is_rear_only() && fork.steers_in_place());
    let r = fork.min_front_axle_radius();
    let c = click(4.0, 2.5);
    let tangent = segments(solve_tangent(ORIGIN, c, r));
    let s = segments(stop_and_steer(&fork, ORIGIN, 0.0, c, None));
    let ((from, to, turn), (radius, sweep)) = pivot_and_arc(&s);
    assert_eq!(&s[1..], &tangent[..]);
    assert_eq!((from, turn), (0.0, 0.0));
    let want = (fork.wheelbase() / radius).atan().copysign(sweep);
    assert!((to - want).abs() < 1e-12, "{to} / {want}");
    // Más cerrado que su radio mínimo (0,66 m), no: (0,2; 1) pide 0,52 m.
    assert!(r > 0.6 && r < 0.7, "{r}");
    assert_eq!(
        stop_and_steer(&fork, ORIGIN, 0.0, click(0.2, 1.0), None),
        Solved::Rejected(INSIDE_CIRCLE)
    );
}

// ---------------------------------------------------------------------------
// La cinemática, la simulación y el perfil de velocidad ante el giro detenido.

const STEP: f64 = 0.05;
const CAR: &str = "redevu-auto-579";
const SEMI: &str = "redevu-tracto-semirremolque";

/// El clic al que llega el eje delantero de `v` desde `at` (con la dirección
/// `steer`), girando detenido a `delta` y avanzando con el volante fijo hasta
/// que la carrocería gira `sweep`.
fn click_from(v: &Vehicle, at: Pose, steer: f64, delta: f64, sweep: f64) -> Click {
    let radius = v.steering_wheelbase() / delta.sin().abs();
    let turned = Pose {
        heading: at.heading - steer + delta,
        ..at
    };
    let end = end_pose(
        turned,
        &[Segment::Arc {
            radius,
            sweep: sweep.copysign(delta),
        }],
    );
    click(end.x, end.y)
}

/// Los tramos de los clics Libre `deltas` (dirección y giro de la carrocería
/// de cada uno) desde el origen, alineado, resueltos como al conducir: cada
/// uno desde donde quedó el vehículo y con la dirección que dejó. Devuelve
/// el recorrido y el recorrido (m) al final de cada clic.
fn libre(v: &Vehicle, deltas: &[(f64, f64)]) -> (Path, Vec<f64>) {
    let (mut at, mut steer) = (ORIGIN, 0.0);
    let mut path = Path {
        start: ORIGIN,
        segments: Vec::new(),
    };
    let mut ends = Vec::new();
    for &(delta, sweep) in deltas {
        let c = click_from(v, at, steer, delta, sweep);
        let s = segments(stop_and_steer(v, at, steer, c, None));
        assert!(miss(at, &s, c) < 1e-9, "{s:?}");
        steer = steer_after(v, at, steer, &s);
        at = end_pose(at, &s);
        path.segments.extend(s);
        ends.push(path.segments.iter().map(length).sum());
    }
    (path, ends)
}

/// El índice del único `Frame` en el recorrido `s`.
fn frame_at(frames: &[Frame], s: f64) -> usize {
    let at: Vec<usize> = (0..frames.len())
        .filter(|&k| (frames[k].s - s).abs() < 1e-9)
        .collect();
    assert_eq!(at.len(), 1, "postura en {s}: {at:?}");
    at[0]
}

/// El centro del eje delantero en `f`.
fn front(v: &Vehicle, f: &Frame) -> (f64, f64) {
    f.units[0].world_point(v.wheelbase(), 0.0)
}

/// Con el volante fijo la carrocería gira rígida alrededor de un centro
/// sobre la línea del eje trasero, a L / tan δ: todas las posturas del clic
/// lo tienen en el mismo punto y el volante no cambia.
#[test]
fn between_clicks_the_bus_turns_rigidly_about_its_centre() {
    let bus = common::vehicle(BUS);
    let delta = 25f64.to_radians();
    let c = click_for(&bus, delta, 60f64.to_radians());
    let s = segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None));
    let frames = simulate(
        &bus,
        &Path {
            start: ORIGIN,
            segments: s,
        },
        STEP,
    );
    let r = bus.steering_wheelbase() / delta.tan();
    let centre = |f: &Frame| f.units[0].world_point(0.0, r);
    let first = centre(&frames[0]);
    for f in &frames {
        let p = centre(f);
        assert!(
            (p.0 - first.0).hypot(p.1 - first.1) < 1e-6,
            "{}: {p:?} / {first:?}",
            f.s
        );
        assert!((f.steer - delta).abs() < 1e-6, "{}: {}", f.s, f.steer);
    }
    let (from, to) = frames[0].pivot.expect("el giro detenido al partir");
    assert_eq!(from, 0.0);
    assert!((to - delta).abs() < 1e-9);
    assert!(frames[1..].iter().all(|f| f.pivot.is_none()));
}

/// En el clic el recorrido del eje delantero quiebra (el volante salta de δ1
/// a δ2) y la carrocería no: su rumbo y el eje delantero siguen continuos, y
/// hay una postura justo en el clic, con el giro detenido.
#[test]
fn at_a_click_the_front_axle_path_kinks_and_the_body_does_not() {
    let bus = common::vehicle(BUS);
    let (d1, d2) = (10f64.to_radians(), -20f64.to_radians());
    let (path, ends) = libre(&bus, &[(d1, 20f64.to_radians()), (d2, 30f64.to_radians())]);
    let frames = simulate(&bus, &path, STEP);
    let k = frame_at(&frames, ends[0]);
    let (from, to) = frames[k].pivot.expect("el giro detenido en el clic");
    assert!(
        (from - d1).abs() < 1e-6 && (to - d2).abs() < 1e-6,
        "{from} → {to}"
    );
    // El rumbo del recorrido salta d2 − d1 en el clic.
    let n = path
        .segments
        .iter()
        .rposition(|s| matches!(s, Segment::Pivot { .. }))
        .expect("el giro del segundo clic");
    let before = end_pose(ORIGIN, &path.segments[..n]);
    let after = end_pose(ORIGIN, &path.segments[..=n]);
    assert!((after.heading - before.heading - (to - from)).abs() < 1e-12);
    // La carrocería gira a lo más lo de un paso, y el eje delantero no salta.
    let step = STEP * d2.sin().abs() / bus.wheelbase();
    for j in [k - 1, k] {
        let turned = (frames[j + 1].units[0].heading - frames[j].units[0].heading).abs();
        assert!(turned <= step + 1e-9, "{j}: {turned} > {step}");
        let (a, b) = (front(&bus, &frames[j]), front(&bus, &frames[j + 1]));
        assert!((a.0 - b.0).hypot(a.1 - b.1) <= STEP + 1e-9);
    }
    let c = front(&bus, &frames[k]);
    assert!(
        (c.0 - before.x).hypot(c.1 - before.y) < 1e-6,
        "{c:?} / {before:?}"
    );
    assert!((frames[k].steer - d1).abs() < 1e-6, "llega con δ1");
    assert!((frames[k + 1].steer - d2).abs() < 1e-6, "sigue con δ2");
}

/// Cada postura dice con qué dirección llega (`Frame::arrives`): donde gira
/// detenido, la de antes de girar, y en la siguiente ya la nueva; al partir de
/// donde quedó otro recorrido, la que traía, también en marcha atrás.
#[test]
fn each_pose_tells_the_steering_it_arrives_with() {
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} / {b}");
    let (bus, forklift) = (common::vehicle(BUS), common::vehicle(FORKLIFT));
    let (d1, d2) = (0.3, -0.4);
    let (turns, ends) = libre(&bus, &[(d1, 0.5), (d2, 0.6)]);
    // Con dirección solo trasera, el eje delantero va por un arco de L / tan δ.
    let arc = |delta: f64| Segment::Arc {
        radius: forklift.wheelbase() / delta.tan().abs(),
        sweep: delta.signum(),
    };
    let arcs = Path {
        start: ORIGIN,
        segments: vec![arc(d1), arc(d2)],
    };
    let end = length(&arcs.segments[0]);
    for (v, path, end) in [(&bus, &turns, ends[0]), (&forklift, &arcs, end)] {
        let frames = simulate(v, path, STEP);
        let k = frame_at(&frames, end);
        assert!(frames[k].pivot.is_some());
        near(frames[k].arrives, d1);
        for f in &frames[k + 1..] {
            near(f.arrives, d2);
        }
    }
    let (path, _) = libre(&bus, &[(0.3, 0.5)]);
    let end = simulate(&bus, &path, STEP).pop().expect("posturas");
    let at = end_pose(path.start, &path.segments);
    let steer = steer_after(&bus, ORIGIN, 0.0, &path.segments);
    let behind = bus.reverse_guide(at, steer);
    let (s, c) = behind.heading.sin_cos();
    let back = click(behind.x + 8.0 * c, behind.y + 8.0 * s);
    let how = Reverse::Follow { radius: None };
    let back = segments(steerline_engine::reverse::solve(&bus, at, steer, back, how));
    let path = Path {
        start: at,
        segments: back,
    };
    let frames = simulate_from(&bus, &path, STEP, &end.units);
    near(frames[0].arrives, 0.3);
    assert!(frames[0].pivot.is_some() && frames[1].reverse);
    near(frames[1].arrives, frames[1].steer);
    near(frames[1].arrives, 0.0);
}

/// Una S cerrada, a la derecha y a la izquierda casi al tope, con el
/// automóvil: la regla de la S (1/R1 + 1/R2 ≤ 2δ / (5 km/h · 6 s)) ya no
/// rige entre clics Libre. El volante salta de un lado al otro en el clic.
#[test]
fn a_tight_right_then_left_s_is_accepted() {
    let car = common::vehicle(CAR);
    let lock = car.front_steer_limit();
    let delta = 0.95 * lock;
    let sweep = 40f64.to_radians();
    let (path, ends) = libre(&car, &[(-delta, sweep), (delta, sweep)]);
    let r = car.steering_wheelbase() / delta.sin();
    let bound = 2.0 / FreeSteer::default().reversal_radius(lock);
    assert!(
        2.0 / r > bound,
        "la S pasa el límite de antes: {} ≤ {bound}",
        2.0 / r
    );
    let frames = simulate(&car, &path, STEP);
    let k = frame_at(&frames, ends[0]);
    assert!(
        (frames[k].steer + delta).abs() < 1e-6,
        "{}",
        frames[k].steer
    );
    assert!(
        (frames[k + 1].steer - delta).abs() < 1e-6,
        "{}",
        frames[k + 1].steer
    );
    let (from, to) = frames[k].pivot.expect("gira detenido en el clic");
    assert!((from + delta).abs() < 1e-6 && (to - delta).abs() < 1e-6);
}

/// Con un semirremolque, el tracto gira detenido y el remolque, que sigue al
/// enganche, no se entera: el enganche no se mueve en el clic y el rumbo del
/// remolque sigue continuo.
#[test]
fn a_tractor_semitrailer_follows_the_hitch_through_a_stopped_turn() {
    let semi = common::vehicle(SEMI);
    let (path, ends) = libre(
        &semi,
        &[
            (15f64.to_radians(), 25f64.to_radians()),
            (-25f64.to_radians(), 30f64.to_radians()),
        ],
    );
    let frames = simulate(&semi, &path, STEP);
    let k = frame_at(&frames, ends[0]);
    assert!(frames[k].pivot.is_some());
    let hitch_behind = semi.units[0].hitch_from_rear_axle.expect("enganche");
    let hitch = |f: &Frame| f.units[0].world_point(-hitch_behind, 0.0);
    for j in [k - 1, k] {
        let (a, b) = (hitch(&frames[j]), hitch(&frames[j + 1]));
        assert!((a.0 - b.0).hypot(a.1 - b.1) <= STEP + 1e-9, "{j}");
        let turned = (frames[j + 1].units[1].heading - frames[j].units[1].heading).abs();
        assert!(turned < 0.01, "{j}: el remolque gira {turned}");
    }
    if let Some(max) = semi.max_articulation {
        let worst = frames
            .iter()
            .map(|f| f.articulation[0].abs())
            .fold(0.0, f64::max);
        assert!(worst <= max, "{worst} > {max}");
    }
}

/// En marcha atrás, con dirección delantera, el clic Libre ya es un arco del
/// eje trasero con el volante fijo: el volante cambia en cada clic y queda
/// fijo entre ellos (así era antes de este cambio, y así sigue).
#[test]
fn reverse_libre_clicks_change_the_wheel_at_each_click() {
    let bus = common::vehicle(BUS);
    let follow = Reverse::Follow { radius: None };
    let first = segments(steerline_engine::reverse::solve(
        &bus,
        ORIGIN,
        0.0,
        click(-7.62 - 15.0, 4.0),
        follow,
    ));
    let steer = steer_after(&bus, ORIGIN, 0.0, &first);
    let at = end_pose(ORIGIN, &first);
    let guide = bus.reverse_guide(at, steer);
    let back = click(
        guide.x + 15.0 * guide.heading.cos() - 3.0 * guide.heading.sin(),
        guide.y + 15.0 * guide.heading.sin() + 3.0 * guide.heading.cos(),
    );
    let second = segments(steerline_engine::reverse::solve(
        &bus, at, steer, back, follow,
    ));
    let split: f64 = first.iter().map(length).sum();
    let mut all = first.clone();
    all.extend(second);
    let frames = simulate(
        &bus,
        &Path {
            start: ORIGIN,
            segments: all,
        },
        STEP,
    );
    let steady = |a: f64, b: f64| {
        let steers: Vec<f64> = frames
            .iter()
            .filter(|f| f.s > a + 1e-6 && f.s < b - 1e-6)
            .map(|f| f.steer)
            .collect();
        assert!(steers.len() > 10);
        let first = steers[0];
        assert!(
            steers.iter().all(|d| (d - first).abs() < 1e-9),
            "{steers:?}"
        );
        first
    };
    let total = frames.last().expect("posturas").s;
    let (one, two) = (steady(0.0, split), steady(split, total));
    assert!(
        one * two < 0.0,
        "el volante cambia de lado en el clic: {one} / {two}"
    );
    // Un clic dentro de su círculo de giro se rechaza, como siempre.
    assert_eq!(
        steerline_engine::reverse::solve(&bus, ORIGIN, 0.0, click(-7.62 - 3.0, 4.0), follow),
        Solved::Rejected(steerline_engine::reverse::INSIDE)
    );
}

/// Simular no gira detenido: a 5 km/h con 6 s de tope a tope, el volante no
/// salta 30° en el clic, va limitado desde ahí y el clic siguiente no se
/// alcanza, como hoy en todo lo que no puede seguir.
#[test]
fn simular_misses_where_the_drawing_steers_stopped() {
    let bus = common::vehicle(BUS);
    let delta = 30f64.to_radians();
    let radius = bus.steering_wheelbase() / delta.sin();
    let sweep = 40f64.to_radians();
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Straight { length: 20.0 },
            Segment::Pivot {
                from_steer: 0.0,
                to_steer: delta,
                turn: delta,
            },
            Segment::Arc { radius, sweep },
        ],
    };
    let step = |n: usize, s: f64| {
        let p = end_pose(ORIGIN, &path.segments[..n]);
        DrawnStep {
            click: click(p.x, p.y),
            s_end: Some(s),
        }
    };
    let steps = [step(1, 20.0), step(3, 20.0 + radius * sweep)];
    let sim = simulate_with(
        &bus,
        &path,
        &steps,
        &FreeSteer::default(),
        &SimulationOptions::default(),
    )
    .expect("simula");
    let (_, from, _) = sim.limited[0];
    assert!((from - 20.0).abs() < 0.06, "{:?}", sim.limited);
    assert_eq!(sim.missed, vec![1]);
}

/// Un giro detenido al partir: Simular parte alineado (la postura en s = 0 es
/// la de llegada, antes de girar) y el volante va limitado desde el inicio.
#[test]
fn simular_starts_aligned_before_a_stopped_turn() {
    let bus = common::vehicle(BUS);
    let c = click_for(&bus, 30f64.to_radians(), 40f64.to_radians());
    let s = segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None));
    let path = Path {
        start: ORIGIN,
        segments: s.clone(),
    };
    let steps = [DrawnStep {
        click: c,
        s_end: Some(s.iter().map(length).sum()),
    }];
    let sim = simulate_with(
        &bus,
        &path,
        &steps,
        &FreeSteer::default(),
        &SimulationOptions::default(),
    )
    .expect("simula");
    assert!(
        sim.limited.first().is_some_and(|&(_, a, _)| a < 1e-9),
        "{:?}",
        sim.limited
    );
}

/// Un recto de 20 m, el giro detenido de 0 a `delta` y 30 m con el volante
/// fijo, y otros 30 m en recto, con el bus; con sus dos clics: el final del
/// recto y el del arco.
fn stopped_turn(delta: f64) -> (Vehicle, Path, Vec<DrawnStep>) {
    let bus = common::vehicle(BUS);
    let radius = bus.steering_wheelbase() / delta.sin().abs();
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Straight { length: 20.0 },
            Segment::Pivot {
                from_steer: 0.0,
                to_steer: delta,
                turn: delta,
            },
            Segment::Arc {
                radius,
                sweep: (30.0 / radius).copysign(delta),
            },
            Segment::Straight { length: 30.0 },
        ],
    };
    let steps = [(1, 20.0), (3, 50.0), (4, 80.0)]
        .iter()
        .map(|&(n, s)| {
            let p = end_pose(ORIGIN, &path.segments[..n]);
            DrawnStep {
                click: click(p.x, p.y),
                s_end: Some(s),
            }
        })
        .collect();
    (bus, path, steps)
}

/// Los ajustes de Simular con los que el perfil busca su tope: la norma de
/// 6 s de tope a tope, hasta `kmh`.
fn up_to(kmh: f64) -> FreeSteer {
    FreeSteer {
        speed_kmh: kmh,
        ..FreeSteer::default()
    }
}

/// El perfil con el tope de cada giro detenido de `path`.
fn capped(v: &Vehicle, path: &Path, steps: &[DrawnStep]) -> SpeedProfile {
    let settings = SpeedSettings::default();
    let caps = stopped_turn_speeds(
        v,
        path,
        steps,
        &up_to(settings.max_kmh),
        &SimulationOptions::default(),
    )
    .expect("topes");
    speed_profile_capped(path, &settings, &caps).expect("perfil")
}

/// Un giro detenido de 0,18° se hace andando: el perfil no baja ahí.
#[test]
fn a_tiny_stopped_turn_does_not_lower_the_speed_profile() {
    let (bus, path, steps) = stopped_turn(0.18f64.to_radians());
    let profile = capped(&bus, &path, &steps);
    assert_eq!(
        profile,
        speed_profile(&path, &SpeedSettings::default()).unwrap()
    );
    assert!(
        profile.samples.iter().all(|&(_, v)| v == 50.0),
        "{profile:?}"
    );
}

/// Uno casi al tope solo se hace casi detenido: ahí el perfil llega a cerca de 0.
#[test]
fn a_stopped_turn_near_the_lock_brings_the_profile_to_about_zero() {
    let bus = common::vehicle(BUS);
    let (bus, path, steps) = stopped_turn(0.95 * bus.front_steer_limit());
    let profile = capped(&bus, &path, &steps);
    let at = profile.speed_at(20.0);
    assert!(at > 0.0 && at < 0.5, "{at} km/h");
    assert_eq!(profile.speed_at(5.0).min(1.0), 1.0, "antes frena, no para");
}

/// A la velocidad del perfil en el giro detenido, Simular alcanza el clic;
/// a una vez y media, no.
#[test]
fn simular_reaches_a_stopped_turn_at_the_profile_speed_and_not_half_as_fast_again() {
    let (bus, path, steps) = stopped_turn(20f64.to_radians());
    let at = capped(&bus, &path, &steps).speed_at(20.0);
    assert!(at > 0.0 && at < 20.0, "{at} km/h");
    let missed = |kmh: f64| {
        simulate_with(
            &bus,
            &path,
            &steps,
            &up_to(kmh),
            &SimulationOptions::default(),
        )
        .expect("simula")
        .missed
        .contains(&1)
    };
    assert!(!missed(at), "{at} km/h");
    assert!(missed(1.5 * at), "{} km/h", 1.5 * at);
}

/// El primer clic Libre desde la partida alineada gira detenido en s = 0: el
/// tope del perfil vale también ahí.
#[test]
fn a_stopped_turn_at_the_start_caps_the_profile_there() {
    let bus = common::vehicle(BUS);
    let c = click_for(&bus, 30f64.to_radians(), 40f64.to_radians());
    let mut segments = segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None));
    assert!(matches!(segments[0], Segment::Pivot { .. }));
    let arc: f64 = segments.iter().map(length).sum();
    segments.push(Segment::Straight { length: 50.0 });
    let path = Path {
        start: ORIGIN,
        segments,
    };
    let steps = [
        DrawnStep {
            click: c,
            s_end: Some(arc),
        },
        DrawnStep {
            click: {
                let end = end_pose(ORIGIN, &path.segments);
                click(end.x, end.y)
            },
            s_end: Some(arc + 50.0),
        },
    ];
    let profile = capped(&bus, &path, &steps);
    assert!(profile.samples[0].1 < 1.0, "{:?}", &profile.samples[..3]);
}

/// Un recorrido cortado justo tras un giro detenido (la vista previa corta
/// en el cursor): la última postura lleva el giro y no hay dos en el mismo
/// recorrido.
#[test]
fn a_path_ending_on_a_pivot_simulates() {
    let bus = common::vehicle(BUS);
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Arc {
                radius: 20.0,
                sweep: 0.3,
            },
            Segment::Pivot {
                from_steer: 0.2,
                to_steer: -0.4,
                turn: -0.6,
            },
        ],
    };
    let frames = simulate(&bus, &path, STEP);
    let last = frames.last().expect("posturas");
    assert_eq!(last.pivot, Some((0.2, -0.4)));
    assert!((last.s - 6.0).abs() < 1e-9, "{}", last.s);
    assert!(frames.windows(2).all(|w| w[1].s > w[0].s));
}

/// Un clic Libre tras una marcha atrás: una sola cúspide, y la postura de la
/// cúspide es la del giro detenido.
#[test]
fn a_libre_click_after_reversing_is_one_cusp() {
    let bus = common::vehicle(BUS);
    let back = segments(steerline_engine::reverse::solve(
        &bus,
        ORIGIN,
        0.0,
        click(-7.62 - 10.0, 0.0),
        Reverse::Straight,
    ));
    let steer = steer_after(&bus, ORIGIN, 0.0, &back);
    let at = end_pose(ORIGIN, &back);
    let c = click_from(&bus, at, steer, 20f64.to_radians(), 30f64.to_radians());
    let ahead = segments(stop_and_steer(&bus, at, steer, c, None));
    let cusp: f64 = back.iter().map(length).sum();
    let mut all = back;
    all.extend(ahead);
    let path = Path {
        start: ORIGIN,
        segments: all,
    };
    assert_eq!(cusps(&path).len(), 1);
    let frames = simulate(&bus, &path, STEP);
    let k = frame_at(&frames, cusp);
    assert!(frames[k].reverse && !frames[k + 1].reverse);
    assert!(frames[k].pivot.is_some());
}

// ---------------------------------------------------------------------------
// El neumático que gira en su lugar cuenta en la huella.

/// Holgura (m) al ver si un punto queda en la huella.
const SLACK: f64 = 1e-3;

/// El ángulo de un neumático a `ahead` m por delante de la recta del centro
/// de giro y `left` m a la izquierda, con la dirección de la bicicleta
/// `steer` y la base `base` (la distancia de esa recta al eje que da el
/// radio, R = base / tan δ): su plano es perpendicular a la recta que lo une
/// con el centro de giro (Ackermann).
fn ackermann(ahead: f64, left: f64, base: f64, steer: f64) -> f64 {
    let t = steer.tan();
    (ahead * t).atan2(base - left * t)
}

/// Las esquinas de un neumático de `length` × `width` centrado a `ahead` m
/// por delante del eje trasero de la unidad en `pose` y `left` m a la
/// izquierda, girado `angle`.
fn tyre(pose: &UnitPose, ahead: f64, left: f64, size: (f64, f64), angle: f64) -> Vec<(f64, f64)> {
    let (s, c) = angle.sin_cos();
    let (l, w) = (size.0 / 2.0, size.1 / 2.0);
    [(l, w), (l, -w), (-l, -w), (-l, w)]
        .iter()
        .map(|&(u, v)| pose.world_point(ahead + u * c - v * s, left + u * s + v * c))
        .collect()
}

/// Distancia de `p` al lado de `a` a `b`.
fn to_side(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// Vueltas de `ring` alrededor de `p`, en sentido antihorario.
fn winding(ring: &[(f64, f64)], p: (f64, f64)) -> i32 {
    let mut w = 0;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1);
        if a.1 <= p.1 && b.1 > p.1 && cross > 0.0 {
            w += 1;
        } else if a.1 > p.1 && b.1 <= p.1 && cross < 0.0 {
            w -= 1;
        }
    }
    w
}

/// Si `p` queda en los anillos `rings` (exteriores antihorarios y huecos
/// horarios, regla no nula) o a menos de `SLACK` de su borde.
fn covered(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> bool {
    let near = rings
        .iter()
        .any(|r| (0..r.len()).any(|i| to_side(p, r[i], r[(i + 1) % r.len()]) < SLACK));
    near || rings.iter().map(|r| winding(r, p)).sum::<i32>() != 0
}

/// Las posturas de `frames` sin sus giros detenidos.
fn without_pivots(frames: &[Frame]) -> Vec<Frame> {
    frames
        .iter()
        .map(|f| Frame {
            pivot: None,
            ..f.clone()
        })
        .collect()
}

/// El bus, detenido, gira las ruedas de 0 a 30° en su lugar: las esquinas de
/// cada neumático delantero (de 1 m por 0,30 m, el que dibuja su planta)
/// quedan en la huella, en sus dos ángulos de Ackermann. La del neumático
/// exterior que gira hacia afuera queda fuera de la huella de la carrocería
/// sola: el neumático la ensancha.
#[test]
fn the_tyre_turning_in_place_counts_in_the_footprint() {
    let bus = common::vehicle(BUS);
    let delta = 30f64.to_radians();
    let c = click_for(&bus, delta, 40f64.to_radians());
    let path = Path {
        start: ORIGIN,
        segments: segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None)),
    };
    let frames = simulate(&bus, &path, STEP);
    let unit = &bus.units[0];
    let axle = unit.steer_axle.as_ref().expect("eje direccional");
    let ahead = unit.rear_axle.position - axle.position;
    let l = bus.steering_wheelbase();
    let corners: Vec<(f64, f64)> = [1.0, -1.0]
        .iter()
        .flat_map(|side| {
            let left = side * axle.track / 2.0;
            [0.0, ackermann(ahead, left, l, delta)].map(|angle| {
                tyre(
                    &frames[0].units[0],
                    ahead,
                    left,
                    (1.0, axle.tyre_width),
                    angle,
                )
            })
        })
        .flatten()
        .collect();
    let body = sweep(&bus, &frames, 5.0).body;
    for &p in &corners {
        assert!(covered(&body, p), "{p:?} fuera de la huella");
    }
    let alone = sweep(&bus, &without_pivots(&frames), 5.0).body;
    assert!(
        corners.iter().any(|&p| !covered(&alone, p)),
        "el neumático no ensancha la huella"
    );
}

/// La envolvente de la vista previa también pasa por fuera del neumático
/// que gira en su lugar.
#[test]
fn the_preview_envelope_covers_the_tyre_in_place() {
    let bus = common::vehicle(BUS);
    let delta = 30f64.to_radians();
    let c = click_for(&bus, delta, 40f64.to_radians());
    let path = Path {
        start: ORIGIN,
        segments: segments(stop_and_steer(&bus, ORIGIN, 0.0, c, None)),
    };
    let frames = simulate(&bus, &path, STEP);
    let unit = &bus.units[0];
    let axle = unit.steer_axle.as_ref().expect("eje direccional");
    let ahead = unit.rear_axle.position - axle.position;
    let left = -axle.track / 2.0;
    let angle = ackermann(ahead, left, bus.steering_wheelbase(), delta);
    let outer = tyre(
        &frames[0].units[0],
        ahead,
        left,
        (1.0, axle.tyre_width),
        angle,
    );
    let sw = preview(&bus, &frames, 5.0);
    let mut ring = sw.body_left.clone();
    ring.extend(sw.body_right.iter().rev());
    for &p in &outer {
        assert!(covered(&[ring.clone()], p), "{p:?} fuera de la envolvente");
    }
}

/// Con dirección solo trasera, en el clic Libre las ruedas traseras giran en
/// su lugar sin quebrar el recorrido del eje delantero, y sus neumáticos
/// (de 0,58 m, los que dibuja su planta) quedan en la huella.
#[test]
fn a_rear_only_machine_turns_its_rear_tyres_in_place() {
    let fork = common::vehicle(FORKLIFT);
    let first = segments(stop_and_steer(&fork, ORIGIN, 0.0, click(3.0, 1.0), None));
    let steer = steer_after(&fork, ORIGIN, 0.0, &first);
    let at = end_pose(ORIGIN, &first);
    let back = end_pose(
        at,
        &[Segment::Arc {
            radius: 1.0,
            sweep: -60f64.to_radians(),
        }],
    );
    let second = segments(stop_and_steer(
        &fork,
        at,
        steer,
        click(back.x, back.y),
        None,
    ));
    let ((from, to, turn), _) = pivot_and_arc(&second);
    assert_eq!(turn, 0.0);
    assert!((from - steer).abs() < 1e-12);
    let station: f64 = first.iter().map(length).sum();
    let mut all = first;
    all.extend(second);
    let path = Path {
        start: ORIGIN,
        segments: all,
    };
    let frames = simulate(&fork, &path, STEP);
    let k = frame_at(&frames, station);
    assert_eq!(frames[k].pivot, Some((from, to)));
    let wheelbase = fork.wheelbase();
    let axle = &fork.units[0].rear_axle;
    let corners: Vec<(f64, f64)> = [1.0, -1.0]
        .iter()
        .flat_map(|side| {
            let left = side * axle.track / 2.0;
            // El centro de giro va sobre la recta del eje delantero.
            let angle = ackermann(-wheelbase, left, wheelbase, to);
            tyre(
                &frames[k].units[0],
                0.0,
                left,
                (0.58, axle.tyre_width),
                angle,
            )
        })
        .collect();
    let body = sweep(&fork, &frames, 5.0).body;
    for &p in &corners {
        assert!(covered(&body, p), "{p:?} fuera de la huella");
    }
    let alone = sweep(&fork, &without_pivots(&frames), 5.0).body;
    assert!(
        corners.iter().any(|&p| !covered(&alone, p)),
        "el neumático no ensancha la huella"
    );
}

/// Los clics Libre `points` desde el origen, alineado, como al conducir: cada
/// uno desde donde quedó el vehículo, girando detenido.
fn driven(v: &Vehicle, points: &[(f64, f64)]) -> Path {
    let (mut at, mut steer) = (ORIGIN, 0.0);
    let mut path = Path {
        start: ORIGIN,
        segments: Vec::new(),
    };
    for &(x, y) in points {
        let s = segments(stop_and_steer(v, at, steer, click(x, y), None));
        steer = steer_after(v, at, steer, &s);
        at = end_pose(at, &s);
        path.segments.extend(s);
    }
    path
}

/// Con dirección en contrafase o por deslizamiento, el eje trasero también
/// gira (o deriva) con el volante: en un giro detenido su recorrido quiebra.
/// Unos clics Libre suaves no dan avisos de vehículo plegado: el quiebre no
/// es un pliegue.
#[test]
fn steering_stopped_with_the_rear_axle_steering_raises_no_fold_warning() {
    let mut crane = common::vehicle("ficha-grua-tadano-gr-500exl");
    crane.units[0]
        .set_counterphase(true)
        .expect("contrafase de la grúa");
    let bobcat = common::vehicle("ficha-minicargador-bobcat-s650");
    for (v, points) in [
        (&crane, [(15.0, 3.0), (30.0, 3.0), (45.0, -2.0)]),
        (&bobcat, [(5.0, 1.0), (10.0, 1.0), (15.0, -1.0)]),
        (
            &common::vehicle(BUS),
            [(15.0, 3.0), (30.0, 3.0), (45.0, -2.0)],
        ),
    ] {
        let frames = simulate(v, &driven(v, &points), STEP);
        assert!(frames.iter().filter(|f| f.pivot.is_some()).count() >= 3);
        let sw = sweep(v, &frames, 5.0);
        assert!(sw.folded.is_empty(), "{}: {:?}", v.id, sw.folded);
    }
}

/// Las esquinas de los dos neumáticos delanteros del bus en `frame`, girados
/// en su ángulo de Ackermann para la dirección `steer`.
fn front_tyres(bus: &Vehicle, frame: &Frame, steer: f64) -> Vec<(f64, f64)> {
    let unit = &bus.units[0];
    let axle = unit.steer_axle.as_ref().expect("eje direccional");
    let ahead = unit.rear_axle.position - axle.position;
    [1.0, -1.0]
        .iter()
        .flat_map(|side| {
            let left = side * axle.track / 2.0;
            let angle = ackermann(ahead, left, bus.steering_wheelbase(), steer);
            tyre(&frame.units[0], ahead, left, (1.0, axle.tyre_width), angle)
        })
        .collect()
}

/// En marcha atrás con dirección delantera, el volante salta en cada clic
/// (cada uno va con el volante fijo de su curva) y al partir: ahí los
/// neumáticos delanteros giran en su lugar, y eso cuenta en la huella.
#[test]
fn reverse_clicks_count_the_tyre_turning_in_place() {
    let bus = common::vehicle(BUS);
    let follow = Reverse::Follow { radius: None };
    let first = segments(steerline_engine::reverse::solve(
        &bus,
        ORIGIN,
        0.0,
        click(-7.62 - 15.0, 4.0),
        follow,
    ));
    let steer = steer_after(&bus, ORIGIN, 0.0, &first);
    let at = end_pose(ORIGIN, &first);
    let guide = bus.reverse_guide(at, steer);
    let back = click(
        guide.x + 15.0 * guide.heading.cos() - 3.0 * guide.heading.sin(),
        guide.y + 15.0 * guide.heading.sin() + 3.0 * guide.heading.cos(),
    );
    let second = segments(steerline_engine::reverse::solve(
        &bus, at, steer, back, follow,
    ));
    let next = steer_after(&bus, at, steer, &second);
    let split: f64 = first.iter().map(length).sum();
    let mut all = first;
    all.extend(second);
    let frames = simulate(
        &bus,
        &Path {
            start: ORIGIN,
            segments: all,
        },
        STEP,
    );
    assert_eq!(frames[0].pivot.map(|p| p.0), Some(0.0), "al partir");
    let k = frame_at(&frames, split);
    let (from, to) = frames[k].pivot.expect("gira en su lugar en el clic");
    assert!((from - steer).abs() < 1e-9 && (to - next).abs() < 1e-9);
    let body = sweep(&bus, &frames, 5.0).body;
    for steer in [from, to] {
        for p in front_tyres(&bus, &frames[k], steer) {
            assert!(covered(&body, p), "{p:?} fuera de la huella");
        }
    }
}

/// Al cambiar de sentido el vehículo se detiene y las ruedas giran en su
/// lugar: de derechas, tras el recto, a las de la curva en marcha atrás.
#[test]
fn a_direction_change_counts_the_tyre_turning_in_place() {
    let bus = common::vehicle(BUS);
    let ahead = vec![Segment::Straight { length: 20.0 }];
    let at = end_pose(ORIGIN, &ahead);
    let back = segments(steerline_engine::reverse::solve(
        &bus,
        at,
        0.0,
        click(20.0 - 7.62 - 12.0, -3.0),
        Reverse::Follow { radius: None },
    ));
    let curve = steerline_engine::path::reverse_steer(&back[0]).expect("marcha atrás");
    assert!(curve.abs() > 0.1, "{curve}");
    let mut all = ahead;
    all.extend(back);
    let frames = simulate(
        &bus,
        &Path {
            start: ORIGIN,
            segments: all,
        },
        STEP,
    );
    let k = frame_at(&frames, 20.0);
    let (from, to) = frames[k].pivot.expect("gira en su lugar en la cúspide");
    assert!(
        from.abs() < 1e-9 && (to - curve).abs() < 1e-9,
        "{from} → {to}"
    );
    let body = sweep(&bus, &frames, 5.0).body;
    for p in front_tyres(&bus, &frames[k], curve) {
        assert!(covered(&body, p), "{p:?} fuera de la huella");
    }
}

/// Con dirección solo trasera, las ruedas traseras van al ángulo de la
/// curvatura del recorrido: donde un arco a tope sigue en recto, saltan en su
/// lugar de tope a derechas, y al partir, de derechas a tope.
#[test]
fn a_rear_only_machine_counts_its_rear_tyres_where_its_wheels_jump() {
    let fork = common::vehicle(FORKLIFT);
    let r = fork.min_front_axle_radius();
    let lock = fork.front_steer_limit();
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Arc {
                radius: r,
                sweep: 1.0,
            },
            Segment::Straight { length: 3.0 },
        ],
    };
    let frames = simulate(&fork, &path, STEP);
    let (start_from, start_to) = frames[0].pivot.expect("gira al partir");
    assert!(start_from == 0.0 && (start_to - lock).abs() < 1e-9);
    let k = frame_at(&frames, r);
    let (from, to) = frames[k].pivot.expect("gira donde el arco sigue en recto");
    assert!((from - lock).abs() < 1e-9 && to == 0.0, "{from} → {to}");
    let wheelbase = fork.wheelbase();
    let axle = &fork.units[0].rear_axle;
    let body = sweep(&fork, &frames, 5.0).body;
    for side in [1.0, -1.0] {
        let left = side * axle.track / 2.0;
        let angle = ackermann(-wheelbase, left, wheelbase, lock);
        for p in tyre(
            &frames[k].units[0],
            0.0,
            left,
            (0.58, axle.tyre_width),
            angle,
        ) {
            assert!(covered(&body, p), "{p:?} fuera de la huella");
        }
    }
}

/// «Continuar como nueva» con la grúa horquilla: la trayectoria nueva parte
/// de las unidades como las dejó la anterior, que termina a tope a la
/// derecha, y la dirección de sus ruedas traseras no se rehace de ellas (la
/// conducción y el registro guardado parten con 0). Su primer giro en el
/// lugar barre todo el recorrido del volante, de tope a tope: así cubre el
/// giro real, de tope a la derecha a tope a la izquierda.
#[test]
fn a_rear_only_machine_continued_as_new_sweeps_its_first_turn_from_lock_to_lock() {
    let fork = common::vehicle(FORKLIFT);
    let r = fork.min_front_axle_radius();
    let lock = fork.front_steer_limit();
    let before = Path {
        start: ORIGIN,
        segments: vec![Segment::Arc {
            radius: r,
            sweep: -1.0,
        }],
    };
    let units = simulate(&fork, &before, STEP)
        .last()
        .expect("posturas")
        .units
        .clone();
    let at = end_pose(ORIGIN, &before.segments);
    let left = end_pose(
        at,
        &[Segment::Arc {
            radius: r,
            sweep: 1.0,
        }],
    );
    let path = Path {
        start: at,
        segments: segments(stop_and_steer(&fork, at, 0.0, click(left.x, left.y), None)),
    };
    let frames = simulate_from(&fork, &path, STEP, &units);
    let (from, to) = frames[0].pivot.expect("gira al partir");
    assert!(
        from.min(to) <= -lock + 1e-9 && from.max(to) >= lock - 1e-9,
        "{from} → {to}"
    );
    let wheelbase = fork.wheelbase();
    let axle = &fork.units[0].rear_axle;
    let body = sweep(&fork, &frames, 5.0).body;
    for side in [1.0, -1.0] {
        let left = side * axle.track / 2.0;
        let angle = ackermann(-wheelbase, left, wheelbase, -lock);
        for p in tyre(
            &frames[0].units[0],
            0.0,
            left,
            (0.58, axle.tyre_width),
            angle,
        ) {
            assert!(covered(&body, p), "{p:?} fuera de la huella");
        }
    }
}

/// Un clic sobre la prolongación del mismo arco no gira detenido: la
/// dirección que deja el arrastre difiere de la del arco solo por el
/// redondeo, que lejos del origen (en coordenadas de un plano, aquí a 35 km
/// y 6 400 km) es de 5e-12 rad, y el tramo es el arco exacto hasta el clic,
/// sin un giro de nada.
#[test]
fn a_click_on_the_continuation_of_an_arc_adds_no_pivot() {
    let bus = common::vehicle(BUS);
    let delta = 20f64.to_radians();
    let radius = bus.steering_wheelbase() / delta.sin();
    let start = Pose {
        x: 35_025.195,
        y: 6_417_195.439,
        heading: 2.8,
    };
    let turned = Pose {
        heading: start.heading + delta,
        ..start
    };
    let c = end_pose(
        turned,
        &[Segment::Arc {
            radius,
            sweep: 60f64.to_radians(),
        }],
    );
    let first = segments(stop_and_steer(&bus, start, 0.0, click(c.x, c.y), None));
    let steer = steer_after(&bus, start, 0.0, &first);
    let at = end_pose(start, &first);
    let on = end_pose(at, &[Segment::Arc { radius, sweep: 0.8 }]);
    let s = segments(stop_and_steer(&bus, at, steer, click(on.x, on.y), None));
    assert!(
        !s.iter().any(|seg| matches!(seg, Segment::Pivot { .. })),
        "{} rad: {s:?}",
        steer - delta
    );
    assert!(miss(at, &s, click(on.x, on.y)) < 1e-9, "{s:?}");
}

/// La motoniveladora, de dirección delantera con articulación del bastidor,
/// tampoco gira detenida: su clic es el arco tangente.
#[test]
fn a_frame_steer_machine_keeps_the_tangent_arc() {
    let grader = common::vehicle("ficha-motoniveladora-cat-140");
    assert!(grader.frame_steer().is_some() && !grader.steers_in_place());
    let r = grader.min_front_axle_radius();
    for c in [click(12.0, 3.0), click(4.0, 3.0)] {
        assert_eq!(
            stop_and_steer(&grader, ORIGIN, 0.2, c, None),
            solve_tangent(ORIGIN, c, r),
            "{c:?}"
        );
    }
}

/// Un clic que pide justo el tope, o justo el ángulo del radio del Volante,
/// se acepta.
#[test]
fn a_click_exactly_at_the_lock_or_the_volante_angle_is_accepted() {
    let bus = common::vehicle(BUS);
    let lock = bus.front_steer_limit();
    let at_lock = segments(stop_and_steer(
        &bus,
        ORIGIN,
        0.0,
        click_for(&bus, lock, 40f64.to_radians()),
        None,
    ));
    assert!((pivot_and_arc(&at_lock).0 .1 - lock).abs() < 1e-9);
    let volante = 25.0;
    let angle = (bus.steering_wheelbase() / volante).asin();
    let at_angle = segments(stop_and_steer(
        &bus,
        ORIGIN,
        0.0,
        click_for(&bus, -angle, 40f64.to_radians()),
        Some(volante),
    ));
    assert!((pivot_and_arc(&at_angle).0 .1 + angle).abs() < 1e-9);
}

/// En contrafase, con el volante fijo, la grúa gira rígida alrededor de un
/// centro sobre la recta del eje virtual, y en el clic sus ruedas traseras
/// también giran en su lugar: las esquinas de sus neumáticos, en el ángulo
/// que les da la contrafase, quedan en la huella.
#[test]
fn a_counter_phase_crane_turns_rigidly_and_its_rear_tyres_turn_in_place() {
    let mut crane = common::vehicle("ficha-grua-tadano-gr-500exl");
    crane.units[0]
        .set_counterphase(true)
        .expect("contrafase de la grúa");
    let delta = 0.8 * crane.front_steer_limit();
    let s = segments(stop_and_steer(
        &crane,
        ORIGIN,
        0.0,
        click_for(&crane, delta, 40f64.to_radians()),
        None,
    ));
    let frames = simulate(
        &crane,
        &Path {
            start: ORIGIN,
            segments: s,
        },
        STEP,
    );
    let (wheelbase, effective) = (crane.wheelbase(), crane.steering_wheelbase());
    let centre = |f: &Frame| f.units[0].world_point(wheelbase - effective, effective / delta.tan());
    let first = centre(&frames[0]);
    for f in &frames {
        let p = centre(f);
        assert!(
            (p.0 - first.0).hypot(p.1 - first.1) < 1e-6,
            "{}: {p:?}",
            f.s
        );
        assert!((f.steer - delta).abs() < 1e-6, "{}: {}", f.s, f.steer);
    }
    let axle = &crane.units[0].rear_axle;
    let body = sweep(&crane, &frames, 5.0).body;
    for side in [1.0, -1.0] {
        let left = side * axle.track / 2.0;
        let angle = ackermann(-(wheelbase - effective), left, effective, delta);
        assert!(angle * delta < 0.0, "contrafase: {angle}");
        for p in tyre(
            &frames[0].units[0],
            0.0,
            left,
            (1.0, axle.tyre_width),
            angle,
        ) {
            assert!(covered(&body, p), "{p:?} fuera de la huella");
        }
    }
}
