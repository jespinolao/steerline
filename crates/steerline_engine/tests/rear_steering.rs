use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

use steerline_engine::free::{FreeSteer, Reverse};
use steerline_engine::kinematics::{
    simulate, simulate_from, steer_after, units_at_from, Frame, UnitPose,
};
use steerline_engine::library::builtin;
use steerline_engine::path::{
    cusps, end_pose, length, rear_guide_with_ratio, Click, Path, Pose, Segment, Solved,
};
use steerline_engine::plan_view::{PlanView, Role};
use steerline_engine::simulation::{simulate_with, DrawnStep, SimulationOptions};
use steerline_engine::{RearSteering, Vehicle};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

fn profile(id: &str) -> Vehicle {
    builtin().into_iter().find(|v| v.id == id).unwrap()
}

/// En estos perfiles cada eje equivalente representa un solo eje físico.
fn check_wheel_traces(vehicle: &Vehicle, frame: &Frame) {
    let preview = steerline_engine::sweep::preview(vehicle, std::slice::from_ref(frame), 5.0);
    let tyres: Vec<_> = PlanView::new(vehicle)
        .at_frame(frame)
        .into_iter()
        .filter(|p| p.role == Role::Tyre)
        .collect();
    assert_eq!(preview.wheels.len(), tyres.len());
    for (drawn, traces) in tyres
        .as_chunks::<2>()
        .0
        .iter()
        .zip(preview.wheels.as_chunks::<2>().0)
    {
        // La planta dibuja primero la rueda derecha, la huella enumera la izquierda.
        for (tyre, trace) in drawn.iter().rev().zip(traces) {
            let (a, b) = (tyre.points[1], tyre.points[2]);
            let (x, y) = trace[0];
            assert!((x - (a.0 + b.0) * 0.5).hypot(y - (a.1 + b.1) * 0.5) < 1e-9);
        }
    }
}

#[test]
fn tadano_matches_each_published_outer_wheel_radius_on_both_locks() {
    let mut crane = profile("ficha-grua-tadano-gr-500exl");
    assert_eq!(crane.rear_steer_ratio(), 0.0);
    let half_track = crane.units[0].steer_axle.as_ref().unwrap().track / 2.0;
    for (enabled, published) in [(false, 10.3), (true, 6.0)] {
        crane.units[0].set_counterphase(enabled).unwrap();
        for sign in [-1.0, 1.0] {
            let radius = crane.min_front_axle_radius();
            let path = Path {
                start: ORIGIN,
                segments: vec![Segment::Arc {
                    radius,
                    sweep: sign * 2.0 * TAU,
                }],
            };
            let frames = simulate(&crane, &path, 0.01);
            let frame = frames.last().unwrap();
            check_wheel_traces(&crane, frame);
            let (x, y) = frame.units[0].world_point(crane.wheelbase(), -sign * half_track);
            assert!((x.hypot(y - sign * radius) - published).abs() < 0.001);
            assert!((frame.steer - sign * crane.front_steer_limit()).abs() < 0.002);
            let rear = crane.rear_steer_angle(frame.steer);
            if enabled {
                // Safe side: the front wheels keep their two-wheel lock, and
                // the rear lock gives the published radius. Equal locks would
                // sweep a narrower footprint than the crane may.
                let Some(RearSteering::CounterPhase { rear_lock, .. }) =
                    crane.units[0].rear_steering
                else {
                    panic!("the crane steers its rear axle in counter-phase")
                };
                assert_eq!(crane.front_steer_limit(), crane.max_steer);
                assert!(rear_lock < crane.max_steer);
                assert!((rear + sign * rear_lock).abs() < 0.002);
                let tyres: Vec<_> = PlanView::new(&crane)
                    .at_frame(frame)
                    .into_iter()
                    .filter(|p| p.role == Role::Tyre)
                    .collect();
                assert_eq!(tyres.len(), 4);
                for (path, expected) in tyres.iter().zip([frame.steer, frame.steer, rear, rear]) {
                    let (a, b) = (path.points[0], path.points[3]);
                    let heading = (a.1 - b.1).atan2(a.0 - b.0);
                    assert!((heading - frame.units[0].heading - expected).sin().abs() < 1e-9);
                }
            } else {
                assert_eq!(rear, 0.0);
            }
        }
    }
}

#[test]
fn manitou_mt625_round_steer_puts_the_fork_corner_on_the_published_radius() {
    let mut tele = profile("ficha-manipulador-manitou-mt-625-h");
    assert_eq!(tele.rear_steer_ratio(), 0.0);
    tele.units[0].set_counterphase(true).unwrap();
    // Four-wheel steer turns both axles alike: the turning centre sits at
    // mid-wheelbase, as in the sheet's plan (S = 2,191 + 1,150 + 3,3105 m).
    let Some(RearSteering::CounterPhase {
        front_lock,
        rear_lock,
        ..
    }) = tele.units[0].rear_steering
    else {
        panic!("the MT 625 H steers both axles")
    };
    assert_eq!(front_lock, rear_lock);
    assert_eq!(tele.max_steer, front_lock);
    assert!((tele.steering_wheelbase() - tele.wheelbase() / 2.0).abs() < 1e-12);
    for sign in [-1.0, 1.0] {
        let radius = tele.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 4.0 * TAU,
            }],
        };
        let frames = simulate(&tele, &path, 0.01);
        let frame = frames.last().unwrap();
        check_wheel_traces(&tele, frame);
        assert!((frame.steer - sign * front_lock).abs() < 0.002);
        assert!((tele.rear_steer_angle(frame.steer) + frame.steer).abs() < 1e-12);
        let from_centre = |(x, y): (f64, f64)| x.hypot(y - sign * radius);
        // The plan's front corner, full width over the fork tips, passes on
        // the published fork radius V = 4,700 m, on the safe side.
        let fork = from_centre(frame.units[0].world_point(
            tele.wheelbase() + tele.units[0].front_overhang,
            -sign * (tele.units[0].width * 0.5),
        ));
        assert!((4.700..4.701).contains(&fork), "fork corner {fork}");
        // Both outer tyres run on one circle, outside V2 = 3,3105 m.
        let preview = steerline_engine::sweep::preview(&tele, std::slice::from_ref(frame), 5.0);
        let (front, rear) = if sign > 0.0 { (1, 3) } else { (0, 2) };
        let front = from_centre(preview.wheels[front][0]);
        let rear = from_centre(preview.wheels[rear][0]);
        assert!(
            (front - rear).abs() < 1e-6,
            "outer tyres {front} and {rear}"
        );
        assert!(front >= 3.3105, "outer tyre {front}");
    }
}

/// Schmidt Swingo 200+ (ficha 126_TFS_swingo-200): en dos y en cuatro
/// ruedas directrices, el centro del neumático delantero exterior pasa por
/// el radio entre soleras publicado (la ficha no dice en qué punto del
/// neumático: se lee al centro, el giro más abierto) y la esquina delantera,
/// por fuera del radio entre muros. En cuatro ruedas los topes guardan la
/// relación de los 48° y 24° de la ficha: el centro de giro queda donde lo
/// ponen las ruedas de la máquina, y la planta no pasa por dentro de ella en
/// una misma trayectoria del eje delantero.
#[test]
fn schmidt_swingo_200_turns_on_its_published_circles_about_the_published_centre() {
    let mut sweeper = profile("ficha-barredora-schmidt-swingo-200");
    assert_eq!(sweeper.rear_steer_ratio(), 0.0);
    let Some(RearSteering::CounterPhase { rear_lock, .. }) = sweeper.units[0].rear_steering else {
        panic!("the Swingo 200+ steers both axles")
    };
    let unit = sweeper.units[0].clone();
    let half_track = unit.rear_axle.track / 2.0;
    for (enabled, kerb_pub, wall_pub) in [(false, 3.175, 4.200), (true, 2.375, 3.550)] {
        sweeper.units[0].set_counterphase(enabled).unwrap();
        if enabled {
            let published = 24f64.to_radians().tan() / 48f64.to_radians().tan();
            assert!((sweeper.rear_steer_ratio() - published).abs() < 1e-5);
            // 1,820·tan 48° / (tan 48° + tan 24°) behind the front axle.
            assert!((sweeper.steering_wheelbase() - 1.29918).abs() < 1e-4);
        } else {
            assert_eq!(sweeper.steering_wheelbase(), sweeper.wheelbase());
        }
        for sign in [-1.0, 1.0] {
            let radius = sweeper.min_front_axle_radius();
            let path = Path {
                start: ORIGIN,
                segments: vec![Segment::Arc {
                    radius,
                    sweep: sign * 2.0 * TAU,
                }],
            };
            let frames = simulate(&sweeper, &path, 0.01);
            let frame = frames.last().unwrap();
            check_wheel_traces(&sweeper, frame);
            assert!((frame.steer - sign * sweeper.front_steer_limit()).abs() < 0.002);
            let rear = sweeper.rear_steer_angle(frame.steer);
            if enabled {
                assert!((rear + sign * rear_lock).abs() < 0.002);
            } else {
                assert_eq!(rear, 0.0);
            }
            let from_centre = |(x, y): (f64, f64)| x.hypot(y - sign * radius);
            let tyre =
                from_centre(frame.units[0].world_point(sweeper.wheelbase(), -sign * half_track));
            assert!(
                (kerb_pub..kerb_pub + 0.001).contains(&tyre),
                "4WS {enabled}, {sign}: outer front tyre centre {tyre} vs {kerb_pub}"
            );
            // The flank of that tyre passes about half a tyre wider.
            let sw = steerline_engine::sweep::preview(&sweeper, std::slice::from_ref(frame), 5.0);
            let flank = from_centre(sw.wheels[if sign > 0.0 { 1 } else { 0 }][0]);
            assert!(flank > tyre + 0.09, "4WS {enabled}, {sign}: flank {flank}");
            let corner = from_centre(frame.units[0].world_point(
                sweeper.wheelbase() + unit.front_overhang,
                -sign * unit.width / 2.0,
            ));
            assert!(
                corner >= wall_pub,
                "4WS {enabled}, {sign}: front corner {corner} < {wall_pub}"
            );
        }
    }
}

#[test]
fn manual_bogie_preserves_hitch_and_rolls_in_the_commanded_direction() {
    let mut rig = profile("aashto-wb-19");
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Straight { length: 145.0 }],
    };
    let passive = simulate(&rig, &path, 0.03);
    assert!(rig.units[1].set_manual_rear_steer(0.2).is_err());
    // The standard vehicle stays passive. This copy represents an imported
    // configuration with an independently steerable rear group.
    rig.units[1].rear_steering = Some(RearSteering::Manual {
        max_angle: 0.5,
        angle: 0.0,
    });
    rig.id = "prueba-bogie-direccional".into();
    assert_eq!(simulate(&rig, &path, 0.03), passive);
    let arm = rig.units[1].towed_from_hitch.unwrap();
    let hitch = rig.units[0].hitch_from_rear_axle.unwrap();
    for angle in [-0.3, 0.3] {
        rig.units[1].set_manual_rear_steer(angle).unwrap();
        let frames = simulate(&rig, &path, 0.03);
        check_wheel_traces(&rig, frames.last().unwrap());
        for pair in frames.windows(2) {
            let a = pair[0].units[1];
            let b = pair[1].units[1];
            let (x, y) = b.world_point(arm, 0.0);
            let (hx, hy) = pair[1].units[0].world_point(-hitch, 0.0);
            assert!((x - hx).hypot(y - hy) < 1e-9);
            let wheel_heading = 0.5 * (a.heading + b.heading) + angle;
            let lateral_slip = (b.axle.1 - a.axle.1) * wheel_heading.cos()
                - (b.axle.0 - a.axle.0) * wheel_heading.sin();
            assert!(lateral_slip.abs() < 1e-7);
        }
        let bogie = frames.last().unwrap().units[1];
        assert!((bogie.heading + angle).abs() < 1e-4);
        assert!((bogie.axle.1 - arm * angle.sin()).abs() < 0.002);
    }
}

#[test]
fn linde_h25d_steers_only_its_rear_axle_around_b13_and_clears_wa() {
    let forklift = profile("ficha-horquilla-linde-h25d");
    assert!(forklift.is_rear_only());
    assert!((forklift.min_front_axle_radius() - 0.659).abs() < 5e-5);
    for sign in [-1.0, 1.0] {
        let radius = forklift.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 4.0 * TAU,
            }],
        };
        let frames = simulate(&forklift, &path, 0.01);
        let frame = frames.last().unwrap();
        check_wheel_traces(&forklift, frame);
        assert!((frame.steer - sign * forklift.front_steer_limit()).abs() < 1e-6);
        let rear = forklift.rear_steer_angle(frame.steer);
        assert!((rear + frame.steer).abs() < 1e-12);
        let tyres: Vec<_> = PlanView::new(&forklift)
            .at_frame(frame)
            .into_iter()
            .filter(|p| p.role == Role::Tyre)
            .collect();
        assert_eq!(tyres.len(), 4);
        // Las ruedas motrices delanteras van fijas en 0°; las traseras giran a −steer.
        for (path, expected) in tyres.iter().zip([0.0, 0.0, rear, rear]) {
            let (a, b) = (path.points[0], path.points[3]);
            let heading = (a.1 - b.1).atan2(a.0 - b.0);
            assert!((heading - frame.units[0].heading - expected).sin().abs() < 1e-9);
        }
        // El extremo trasero exterior barre fuera de Wa = 2,415 m.
        let (rx, ry) = frame.units[0].world_point(
            -forklift.units[0].rear_overhang,
            -sign * (forklift.units[0].width * 0.5),
        );
        assert!(rx.hypot(ry - sign * radius) >= 2.415);
    }
}

/// The vehicles that steer only their rear axle: the reach stacker and the
/// forklift.
const REAR_ONLY: [&str; 2] = [
    "ficha-portuario-kalmar-drg450",
    "ficha-horquilla-linde-h25d",
];

/// An Arco at full lock entered from a straight: 5 m straight from the
/// origin, a quarter turn on the vehicle's minimum front-axle radius to the
/// side of `sign` and a 10 m straight exit. Also the exact pose of the centre
/// of the front axle at each travel, and where the arc starts and ends.
fn arco_from_a_straight(radius: f64, sign: f64) -> (Path, impl Fn(f64) -> Pose, f64, f64) {
    let approach = 5.0;
    let arc_end = approach + radius * FRAC_PI_2;
    let path = Path {
        start: ORIGIN,
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc {
                radius,
                sweep: sign * FRAC_PI_2,
            },
            Segment::Straight { length: 10.0 },
        ],
    };
    let front = move |s: f64| {
        if s <= approach {
            Pose {
                x: s,
                y: 0.0,
                heading: 0.0,
            }
        } else if s <= arc_end {
            let turned = sign * (s - approach) / radius;
            Pose {
                x: approach + sign * radius * turned.sin(),
                y: sign * radius * (1.0 - turned.cos()),
                heading: turned,
            }
        } else {
            Pose {
                x: approach + radius,
                y: sign * (radius + s - arc_end),
                heading: sign * FRAC_PI_2,
            }
        }
    };
    (path, front, approach, arc_end)
}

/// The fixed front wheels roll along the body, so the body is always tangent
/// to the path of the centre of the front axle, with the rear axle one
/// wheelbase behind it: `pose` is within 1e-9 of that.
fn assert_on_the_path(id: &str, pose: &UnitPose, front: Pose, wheelbase: f64, ctx: &str) {
    assert_near_the_path(id, pose, front, wheelbase, 1e-9, ctx);
}

/// `assert_on_the_path`, with the rear axle within `tolerance` metres.
fn assert_near_the_path(
    id: &str,
    pose: &UnitPose,
    front: Pose,
    wheelbase: f64,
    tolerance: f64,
    ctx: &str,
) {
    let (s, c) = front.heading.sin_cos();
    let (x, y) = (front.x - wheelbase * c, front.y - wheelbase * s);
    assert!(
        (pose.heading - front.heading).abs() < 1e-9,
        "{id} {ctx}: body heading {}° / path {}°",
        pose.heading.to_degrees(),
        front.heading.to_degrees()
    );
    assert!(
        (pose.axle.0 - x).hypot(pose.axle.1 - y) < tolerance,
        "{id} {ctx}: rear axle {:?} / ({x}, {y})",
        pose.axle
    );
}

/// The centre of the front axle after `s` metres of the guide along `path`
/// (the front axle forwards, the rear axle in reverse), from the path alone,
/// as `path::sample` places it. With the front wheels fixed, its heading is
/// the body's both ways.
fn front_at(path: &Path, s: f64) -> Pose {
    let (mut at, mut from) = (path.start, 0.0);
    for seg in &path.segments {
        let len = length(seg);
        if s <= from + len {
            let d = (s - from).max(0.0);
            let part = match *seg {
                Segment::Straight { .. } => Segment::Straight { length: d },
                Segment::Arc { radius, sweep } => Segment::Arc {
                    radius,
                    sweep: sweep.signum() * d / radius,
                },
                Segment::Reverse {
                    curvature,
                    wheelbase,
                    from_steer,
                    rear_ratio,
                    frame,
                    ..
                } => Segment::Reverse {
                    length: d,
                    curvature,
                    wheelbase,
                    from_steer,
                    rear_ratio,
                    frame,
                },
                Segment::Transition { .. } => unreachable!("no transitions here"),
                Segment::Pivot { .. } => unreachable!("no stopped turns here"),
            };
            return end_pose(at, &[part]);
        }
        at = end_pose(at, std::slice::from_ref(seg));
        from += len;
    }
    at
}

/// The steer of a rear-only vehicle on the step of travel `from` to `to` of
/// `path`, when the step lies on one segment: 0 on a straight and the lock
/// (`lock`) to its side on an arc of the minimum radius `radius`. `None` in
/// reverse, on another arc or across a change of segment.
fn steer_on(path: &Path, radius: f64, lock: f64, from: f64, to: f64) -> Option<f64> {
    let mut start = 0.0;
    for seg in &path.segments {
        let end = start + length(seg);
        if from >= start && to <= end {
            return match *seg {
                Segment::Straight { .. } => Some(0.0),
                Segment::Arc { radius: r, sweep } if r == radius => Some(sweep.signum() * lock),
                _ => None,
            };
        }
        start = end;
    }
    None
}

/// The frames of a rear-only vehicle `v` along `path`: every body on the path
/// (`front_at`; the rear axle within `tolerance` metres), forwards and in
/// reverse; every steer within the lock, and the lock or 0 on every step that
/// `steer_on` knows. The last body pose.
fn assert_rear_only_frames(
    v: &Vehicle,
    path: &Path,
    frames: &[Frame],
    tolerance: f64,
    ctx: &str,
) -> UnitPose {
    let id = v.id.as_str();
    let (lock, radius, wheelbase) = (
        v.front_steer_limit(),
        v.min_front_axle_radius(),
        v.wheelbase(),
    );
    for f in frames {
        let at = format!("{ctx}, s = {}", f.s);
        assert_near_the_path(
            id,
            &f.units[0],
            front_at(path, f.s),
            wheelbase,
            tolerance,
            &at,
        );
    }
    for w in frames.windows(2) {
        let (steer, at) = (w[1].steer, format!("{ctx}, s = {}", w[1].s));
        assert!(
            steer.abs() <= lock + 1e-9,
            "{id} {at}: steer {}° / lock {}°",
            steer.to_degrees(),
            lock.to_degrees()
        );
        if let Some(want) = steer_on(path, radius, lock, w[0].s, w[1].s) {
            assert!(
                (steer - want).abs() < 1e-9,
                "{id} {at}: steer {}° / {}°",
                steer.to_degrees(),
                want.to_degrees()
            );
        }
    }
    frames.last().expect("frames").units[0]
}

/// The same last pose at every step.
fn assert_same_end(id: &str, ends: &[UnitPose]) {
    for end in &ends[1..] {
        assert!(
            (end.axle.0 - ends[0].axle.0).hypot(end.axle.1 - ends[0].axle.1) < 1e-9
                && (end.heading - ends[0].heading).abs() < 1e-9,
            "{id}: {end:?} / {:?}",
            ends[0]
        );
    }
}

/// Steering only the rear axle, an Arco at full lock entered from a straight,
/// with a change of curvature between two samples: the steer is the lock on
/// every step inside the arc and 0 on every step of a straight, never beyond
/// the lock nor to the other side; the rear axle does not zigzag on the exit,
/// nor do the wheel traces; and every pose is the exact one, so the result is
/// the same at 5 cm, 1 cm and 2 mm (the forklift's own step is already below
/// 1 cm). The tractrix step of zero length that drove the body before
/// reflected it about each chord: an error born at a change of curvature
/// flipped sign every step and never died out (the Kalmar at 5 cm alternated
/// 74,5° / 54,2° in the arc and ±61,5° on the exit, its rear axle zigzagging
/// 2,8 cm).
#[test]
fn rear_only_steering_holds_the_lock_through_an_arco_entered_from_a_straight() {
    for id in REAR_ONLY {
        let v = profile(id);
        assert!(v.is_rear_only(), "{id}");
        let (lock, radius, wheelbase) = (
            v.front_steer_limit(),
            v.min_front_axle_radius(),
            v.wheelbase(),
        );
        for sign in [-1.0, 1.0] {
            let (path, front, approach, arc_end) = arco_from_a_straight(radius, sign);
            let mut ends = Vec::new();
            for step in [0.05, 0.01, 0.002] {
                let frames = simulate(&v, &path, step);
                let ctx = |s: f64| format!("{sign}, step {step}, s = {s}");
                for f in &frames {
                    assert_on_the_path(id, &f.units[0], front(f.s), wheelbase, &ctx(f.s));
                }
                assert!(frames[0].steer.abs() < 1e-9, "{id} {}", ctx(0.0));
                for w in frames.windows(2) {
                    let (from, to, steer) = (w[0].s, w[1].s, w[1].steer);
                    assert!(
                        steer.abs() <= lock + 1e-9 && steer * sign >= -1e-9,
                        "{id} {}: steer {}° / lock {}°",
                        ctx(to),
                        steer.to_degrees(),
                        lock.to_degrees()
                    );
                    if from >= approach && to <= arc_end {
                        assert!(
                            (steer - sign * lock).abs() < 1e-9,
                            "{id} {}: steer {}° in the arc",
                            ctx(to),
                            steer.to_degrees()
                        );
                    }
                    if to <= approach || from >= arc_end {
                        assert!(
                            steer.abs() < 1e-9,
                            "{id} {}: steer {}° on a straight",
                            ctx(to),
                            steer.to_degrees()
                        );
                    }
                }
                // On the exit every wheel trace runs along its own line.
                let preview = steerline_engine::sweep::preview(&v, &frames, 5.0);
                let exit = frames
                    .windows(2)
                    .position(|w| w[0].s >= arc_end)
                    .map(|k| k + 1)
                    .expect("frames on the exit");
                for trace in &preview.wheels {
                    let line = trace[exit].0;
                    for p in &trace[exit..] {
                        assert!(
                            (p.0 - line).abs() < 1e-9,
                            "{id} {}: wheel trace at {p:?} off x = {line}",
                            ctx(arc_end)
                        );
                    }
                }
                ends.push(frames.last().unwrap().units[0]);
            }
            for end in &ends[1..] {
                assert!(
                    (end.axle.0 - ends[0].axle.0).hypot(end.axle.1 - ends[0].axle.1) < 1e-9
                        && (end.heading - ends[0].heading).abs() < 1e-9,
                    "{id} {sign}: {end:?} / {:?}",
                    ends[0]
                );
            }
        }
    }
}

/// A start a fraction of a degree off the path, as `CONTINUAR NUEVA` saved
/// it from the last frame of the old kinematics: the first frame keeps it,
/// from the next one on the body is on the path, and the steer is always the
/// path's, never beyond the lock.
#[test]
fn a_rear_only_start_off_the_path_joins_it_at_the_first_step() {
    for id in REAR_ONLY {
        let v = profile(id);
        let (lock, radius, wheelbase) = (
            v.front_steer_limit(),
            v.min_front_axle_radius(),
            v.wheelbase(),
        );
        for sign in [-1.0, 1.0] {
            let (path, front, approach, arc_end) = arco_from_a_straight(radius, sign);
            let heading = sign * 0.2_f64.to_radians();
            let start = [UnitPose {
                axle: (-wheelbase * heading.cos(), -wheelbase * heading.sin()),
                heading,
            }];
            for step in [0.05, 0.01] {
                let frames = simulate_from(&v, &path, step, &start);
                assert_eq!(frames[0].units, start, "{id} {sign}, step {step}");
                for f in &frames[1..] {
                    let ctx = format!("{sign}, step {step}, s = {}", f.s);
                    assert_on_the_path(id, &f.units[0], front(f.s), wheelbase, &ctx);
                }
                for w in frames.windows(2) {
                    let steer = w[1].steer;
                    assert!(steer.abs() <= lock + 1e-9, "{id} {sign}: {steer}");
                    if w[1].s <= approach || w[0].s >= arc_end {
                        assert!(steer.abs() < 1e-9, "{id} {sign}, s = {}", w[1].s);
                    }
                }
            }
        }
    }
}

/// `units_at_from` carries the vehicle from the last pose before each
/// distance up to it: with rear-only steering, that last bit too leaves the
/// body tangent to the path, on the approach, in the arc and on the exit.
#[test]
fn rear_only_units_at_a_distance_are_on_the_path() {
    for id in REAR_ONLY {
        let v = profile(id);
        let (radius, wheelbase) = (v.min_front_axle_radius(), v.wheelbase());
        for sign in [-1.0, 1.0] {
            let (path, front, approach, arc_end) = arco_from_a_straight(radius, sign);
            let at = [
                approach - 1.234,
                approach + 0.001,
                0.5 * (approach + arc_end),
                arc_end + 0.0123,
                arc_end + 7.0,
            ];
            for step in [0.05, 0.01] {
                for (&s, units) in at.iter().zip(units_at_from(&v, &path, step, None, &at)) {
                    let ctx = format!("{sign}, step {step}, s = {s}");
                    assert_on_the_path(id, &units[0], front(s), wheelbase, &ctx);
                }
            }
        }
    }
}

/// Far from the origin (300 km east, 6 000 km north: a coordinate there is
/// good to a nanometre), an Arco at full lock entered from a straight whose
/// run ends a tenth of a nanometre after a sample. The rear wheels jump to
/// the lock where the arc starts, so the arc is sampled from there, and its
/// length is chosen for that. That last step is too short to measure its
/// turn and keeps the steer of the step before, the lock; the others measure
/// their turn by travel, not by coordinates, so every one is the lock in the
/// arc and 0 on the straight, and every body is on the path.
#[test]
fn rear_only_steering_holds_the_lock_far_from_the_origin() {
    let far = Pose {
        x: 3e5,
        y: 6e6,
        heading: 0.7,
    };
    for id in REAR_ONLY {
        let v = profile(id);
        let (lock, radius) = (v.front_steer_limit(), v.min_front_axle_radius());
        for step in [0.05, 0.01] {
            // The step `simulate` takes with this one.
            let probe = Path {
                start: far,
                segments: vec![Segment::Straight { length: 1.0 }],
            };
            let h = simulate(&v, &probe, step)[1].s;
            let approach = 5.0;
            let total = approach + ((9.0 - approach) / h).round() * h + 1e-10;
            for sign in [-1.0, 1.0] {
                let path = Path {
                    start: far,
                    segments: vec![
                        Segment::Straight { length: approach },
                        Segment::Arc {
                            radius,
                            sweep: sign * (total - approach) / radius,
                        },
                    ],
                };
                let frames = simulate(&v, &path, step);
                let [.., before, last] = frames.as_slice() else {
                    panic!("{id}: frames");
                };
                let ctx = format!("far, {sign}, step {step}");
                assert!(last.s - before.s < 1e-9, "{id} {ctx}: last step");
                assert_rear_only_frames(&v, &path, &frames, 1e-6, &ctx);
                assert!(
                    (last.steer - sign * lock).abs() < 1e-9,
                    "{id} {ctx}: last steer {}° / lock {}°",
                    last.steer.to_degrees(),
                    lock.to_degrees()
                );
            }
        }
    }
}

/// An S at full lock: from a straight into an arc on the minimum radius to
/// one side, straight on into another to the other side, and out on a
/// straight. The steer goes from one lock to the other on the one step that
/// crosses the inflection, without ringing, and the poses are the same at
/// 5 cm, 1 cm and 2 mm.
#[test]
fn rear_only_steering_holds_each_lock_through_an_s() {
    for id in REAR_ONLY {
        let v = profile(id);
        let radius = v.min_front_axle_radius();
        for sign in [-1.0, 1.0] {
            let path = Path {
                start: ORIGIN,
                segments: vec![
                    Segment::Straight { length: 4.003 },
                    Segment::Arc {
                        radius,
                        sweep: sign * FRAC_PI_3,
                    },
                    Segment::Arc {
                        radius,
                        sweep: -sign * FRAC_PI_3,
                    },
                    Segment::Straight { length: 5.0 },
                ],
            };
            let ends = [0.05, 0.01, 0.002].map(|step| {
                let frames = simulate(&v, &path, step);
                assert_rear_only_frames(&v, &path, &frames, 1e-9, &format!("S, {sign}, {step}"))
            });
            assert_same_end(id, &ends);
        }
    }
}

/// Forwards from a straight into an Arco at full lock to the side of `sign`;
/// back up, with the wheels still at the lock, first straight back along the
/// rear wheels and then on the tightest arc of the rear axle (as
/// `reverse::solve` solves the clicks); and forwards again into an Arco to
/// the other side: two cusps.
fn back_and_forth(v: &Vehicle, sign: f64) -> Path {
    let radius = v.min_front_axle_radius();
    let mut segments = vec![
        Segment::Straight { length: 3.007 },
        Segment::Arc {
            radius,
            sweep: sign * FRAC_PI_2,
        },
    ];
    let mut steer = steer_after(v, ORIGIN, 0.0, &segments);
    let mut at = end_pose(ORIGIN, &segments);
    for (back, side, how) in [
        (2.0, 0.0, Reverse::Straight),
        (2.0, sign * 1.5, Reverse::FixedArc { radius: None }),
    ] {
        // The rear axle and the way it backs: the rear-only mode (−1).
        let guide = rear_guide_with_ratio(at, steer, v.wheelbase(), -1.0);
        let (s, c) = guide.heading.sin_cos();
        let click = Click {
            x: guide.x + back * c - side * s,
            y: guide.y + back * s + side * c,
        };
        let Solved::Segments(reverse) = steerline_engine::reverse::solve(v, at, steer, click, how)
        else {
            panic!("{}: backing up to {click:?}", v.id)
        };
        steer = steer_after(v, at, steer, &reverse);
        at = end_pose(at, &reverse);
        segments.extend(reverse);
    }
    segments.extend([
        Segment::Straight { length: 2.003 },
        Segment::Arc {
            radius,
            sweep: -sign * FRAC_PI_2,
        },
        Segment::Straight { length: 4.0 },
    ]);
    Path {
        start: ORIGIN,
        segments,
    }
}

/// Through the two cusps of `back_and_forth`: forwards and in reverse every
/// body is on the path (in reverse the rear axle rides its arc and the front
/// axle a wheelbase ahead, the body on their line), the steer is within the
/// lock, at the lock in each Arco and 0 on each straight forwards, and the
/// poses are the same at 5 cm and 1 cm.
#[test]
fn rear_only_steering_backs_up_through_two_cusps_on_the_path() {
    for id in REAR_ONLY {
        let v = profile(id);
        for sign in [-1.0, 1.0] {
            let path = back_and_forth(&v, sign);
            assert_eq!(cusps(&path).len(), 2, "{id}");
            let ends = [0.05, 0.01].map(|step| {
                let frames = simulate(&v, &path, step);
                assert!(frames.iter().any(|f| f.reverse), "{id}");
                let ctx = format!("cusps, {sign}, {step}");
                assert_rear_only_frames(&v, &path, &frames, 1e-9, &ctx)
            });
            assert_same_end(id, &ends);
        }
    }
}

/// `SIMULAR` of an Arco drawn from a straight, at 1 km/h with 0,5 s from
/// lock to lock, slow enough for one stretch to reach every click within
/// 1 m: the simulated wheels turn in and back out at that rate, so the stretch
/// is a row of short arcs whose curvature changes between the samples of the
/// simulation. Simulated as the plugin draws it, every body is on the
/// stretch, the steer stays within the lock and rises to it and falls back
/// once, without ringing, and the poses are the same at 5 cm and 1 cm.
#[test]
fn a_rear_only_vehicle_is_simulated_on_its_stretch_without_ringing() {
    let settings = FreeSteer {
        speed_kmh: 1.0,
        lock_to_lock_s: 0.5,
        ..FreeSteer::default()
    };
    let options = SimulationOptions {
        miss_tolerance: 1.0,
    };
    for id in REAR_ONLY {
        let v = profile(id);
        for sign in [-1.0, 1.0] {
            let (drawn, front, approach, arc_end) =
                arco_from_a_straight(v.min_front_axle_radius(), sign);
            let steps: Vec<DrawnStep> = [approach, arc_end, arc_end + 10.0]
                .map(|s| {
                    let p = front(s);
                    DrawnStep {
                        click: Click { x: p.x, y: p.y },
                        s_end: Some(s),
                    }
                })
                .to_vec();
            let simulated = simulate_with(&v, &drawn, &steps, &settings, &options).unwrap();
            assert!(simulated.missed.is_empty(), "{id}: {:?}", simulated.missed);
            let [stretch] = simulated.stretches.as_slice() else {
                panic!("{id}: {} stretches", simulated.stretches.len())
            };
            let ends = [0.05, 0.01].map(|step| {
                let frames = simulate(&v, stretch, step);
                let ctx = format!("simulation, {sign}, {step}");
                // Turning in and back out: the steer changes direction once.
                let mut turns = 0;
                let mut was = 0.0;
                for w in frames.windows(2) {
                    let change = sign * (w[1].steer - w[0].steer);
                    if change.abs() > 1e-12 {
                        if was != 0.0 && change.signum() != was {
                            turns += 1;
                        }
                        was = change.signum();
                    }
                }
                assert_eq!(turns, 1, "{id} {ctx}: the steer turned back {turns} times");
                assert_rear_only_frames(&v, stretch, &frames, 1e-9, &ctx)
            });
            assert_same_end(id, &ends);
        }
    }
}

#[test]
fn bobcat_s650_skid_steers_with_non_pivoting_wheels_and_clears_bucket_radius() {
    let skid = profile("ficha-minicargador-bobcat-s650");
    assert!(skid.is_skid_steer());
    assert!((skid.steering_wheelbase() - skid.wheelbase() * 0.5).abs() < 1e-12);
    for sign in [-1.0, 1.0] {
        let radius = skid.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 4.0 * TAU,
            }],
        };
        let frames = simulate(&skid, &path, 0.01);
        let frame = frames.last().unwrap();
        check_wheel_traces(&skid, frame);
        let tyres: Vec<_> = PlanView::new(&skid)
            .at_frame(frame)
            .into_iter()
            .filter(|p| p.role == Role::Tyre)
            .collect();
        assert_eq!(tyres.len(), 4);
        // Las cuatro ruedas de un minicargador son fijas y paralelas al chasis.
        for path in &tyres {
            let (a, b) = (path.points[0], path.points[3]);
            let heading = (a.1 - b.1).atan2(a.0 - b.0);
            assert!((heading - frame.units[0].heading).sin().abs() < 1e-9);
        }
        let (bx, by) = frame.units[0].world_point(
            skid.wheelbase() + skid.units[0].front_overhang,
            -sign * (skid.units[0].width * 0.5),
        );
        let bucket_r = bx.hypot(by - sign * radius);
        // O = 2,106 m es el giro sobre el centro de la máquina, que el modelo
        // no hace: su giro más cerrado es en torno a un punto 0,150 m al
        // costado, con la esquina del cucharón en √(1,885² + 1,090²) = 2,178 m.
        assert!(bucket_r >= 2.106, "bucket clearance radius {bucket_r}");
        assert!(
            (2.177..=2.178).contains(&bucket_r),
            "bucket clearance radius {bucket_r}"
        );
    }
}

/// Dynapac CC1400 VI (manual 4812164501 rev. D y su página global): los dos
/// bastidores articulan en la unión a media batalla, a 0,985 m de cada
/// tambor, y los tambores reales de W = 1,380 m ruedan sobre un mismo radio,
/// con sus bordes en R1 = 4,370 m y R2 = 2,990 m. El off-set de serie corre
/// un bastidor hasta 50 mm al costado del otro: cada tambor de cálculo,
/// 0,050 m más ancho por lado, cubre la franja del tambor real corrido, a
/// cualquier lado.
#[test]
fn cat_320_pivots_on_its_stopped_inner_track_and_keeps_its_tail_in_the_plan() {
    let excavator = profile("ficha-excavadora-cat-320");
    assert!(excavator.is_skid_steer());
    let unit = &excavator.units[0];
    let half = excavator.wheelbase() * 0.5;
    assert!((excavator.steering_wheelbase() - half).abs() < 1e-12);
    // El eje de giro de la superestructura cae a media distancia entre las
    // ruedas guía y motriz: la cola del rectángulo es la del contrapeso, a
    // 2,830 m de él (radio de giro de cola), y su frente, el pie del brazo.
    assert!((half + unit.rear_overhang - 2.830).abs() < 1e-9);
    assert!((unit.front_overhang + half - (9.530 - 2.830)).abs() < 1e-9);
    let (gauge, width) = (unit.rear_axle.track * 0.5, unit.width * 0.5);
    for sign in [-1.0, 1.0] {
        let radius = excavator.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 3.0 * TAU,
            }],
        };
        let frames = simulate(&excavator, &path, 0.01);
        let frame = frames.last().unwrap();
        check_wheel_traces(&excavator, frame);
        let from_centre = |ahead: f64, left: f64| {
            let (x, y) = frame.units[0].world_point(ahead, left);
            x.hypot(y - sign * radius)
        };
        // Pivote: el centro de la oruga interior queda en el centro de giro.
        let pivot = from_centre(half, sign * gauge);
        assert!(
            pivot < 1e-3,
            "inner track centre {pivot} m off the turn centre"
        );
        // Esquinas exteriores: delantera √(6,700² + 2,680²) y trasera
        // √(2,830² + 2,680²). El contrapeso real, de 2,780 m de ancho y con su
        // cola en arco de 2,830 m en torno al eje de giro, queda por dentro.
        let front = from_centre(excavator.wheelbase() + unit.front_overhang, -sign * width);
        assert!((7.2160..=7.2165).contains(&front), "front corner {front}");
        let rear = from_centre(-unit.rear_overhang, -sign * width);
        assert!((3.8975..=3.8980).contains(&rear), "rear corner {rear}");
        let reach = (1.390_f64 / 2.830).asin();
        let counterweight = (0..=200)
            .map(|i| {
                let a = reach * (f64::from(i) / 100.0 - 1.0);
                from_centre(half - 2.830 * a.cos(), 2.830 * a.sin())
            })
            .fold(0.0, f64::max);
        assert!(counterweight < rear - 0.3, "counterweight {counterweight}");
    }
}

#[test]
fn dynapac_cc1400_bends_at_mid_wheelbase_and_covers_its_drum_offset() {
    let roller = profile("ficha-rodillo-dynapac-cc1400-vi");
    let unit = &roller.units[0];
    let (drum, offset) = (1.380_f64, 0.050_f64);
    assert_eq!(
        roller.declared_joint(),
        Some((0.985, roller.wheelbase() - 0.985))
    );
    assert!((roller.wheelbase() - 1.970).abs() < 1e-9);
    for axle in [unit.steer_axle.as_ref().unwrap(), &unit.rear_axle] {
        assert_eq!(axle.track, 0.0);
        assert!((axle.tyre_width - (drum + 2.0 * offset)).abs() < 1e-12);
    }
    // Los bastidores, con las horquillas (B sin ROPS, 1,510 m), corridos el
    // off-set a cualquier lado.
    assert!(unit.width >= 1.510 + 2.0 * offset - 1e-12);
    for sign in [-1.0, 1.0] {
        let radius = roller.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 3.0 * TAU,
            }],
        };
        let frames = simulate(&roller, &path, 0.01);
        let frame = frames.last().unwrap();
        let from_centre = |(x, y): (f64, f64)| x.hypot(y - sign * radius);
        let [front, rear] = [frame.halves[0], frame.halves[1]];
        // Los bastidores forman los ±30° de la página global:
        // 2·atan(0,985 / 3,680) = 29,97°.
        let bend = (front.heading - rear.heading).to_degrees();
        assert!((bend - sign * 29.97).abs() < 0.01, "articulación {bend}");
        // Ambos tambores ruedan sobre el mismo radio, y el tambor real deja
        // sus bordes en R1 y R2.
        let (front_radius, rear_radius) = (from_centre(front.axle), from_centre(rear.axle));
        assert!((front_radius - rear_radius).abs() < 1e-4);
        assert!((4.370..4.371).contains(&(front_radius + drum / 2.0)));
        assert!((front_radius - drum / 2.0 - 2.990).abs() < 1e-3);
        // Cada tambor de cálculo va fijo en su bastidor y sus dos bordes
        // coinciden con las trazas de barrido.
        let preview = steerline_engine::sweep::preview(&roller, std::slice::from_ref(frame), 5.0);
        let tyres: Vec<_> = PlanView::new(&roller)
            .at_frame(frame)
            .into_iter()
            .filter(|p| p.role == Role::Tyre)
            .collect();
        assert_eq!(tyres.len(), 2);
        assert_eq!(preview.wheels.len(), 4);
        for (idx, half) in [front, rear].into_iter().enumerate() {
            let drum = &tyres[idx];
            let (a, b) = (drum.points[0], drum.points[3]);
            let heading = (a.1 - b.1).atan2(a.0 - b.0);
            assert!((heading - half.heading).sin().abs() < 1e-9);
            let left_mid = (
                (drum.points[1].0 + drum.points[2].0) * 0.5,
                (drum.points[1].1 + drum.points[2].1) * 0.5,
            );
            let right_mid = (
                (drum.points[0].0 + drum.points[3].0) * 0.5,
                (drum.points[0].1 + drum.points[3].1) * 0.5,
            );
            let tl = preview.wheels[2 * idx][0];
            let tr = preview.wheels[2 * idx + 1][0];
            assert!((tl.0 - left_mid.0).hypot(tl.1 - left_mid.1) < 1e-9);
            assert!((tr.0 - right_mid.0).hypot(tr.1 - right_mid.1) < 1e-9);
        }
        // Con el off-set, el tambor real que no sigue la trayectoria (el
        // trasero al avanzar, el delantero en marcha atrás) rueda hasta
        // 0,050 m más afuera o más adentro: la huella lo cubre.
        let radii: Vec<f64> = preview.wheels.iter().map(|t| from_centre(t[0])).collect();
        let outer = radii.iter().copied().fold(0.0, f64::max);
        let inner = radii.iter().copied().fold(f64::INFINITY, f64::min);
        let (far, near) = (front_radius.max(rear_radius), front_radius.min(rear_radius));
        assert!(outer >= far + offset + drum / 2.0 - 1e-9, "{outer}");
        assert!(inner <= near - offset - drum / 2.0 + 1e-9, "{inner}");
        assert!((4.420..4.421).contains(&outer), "exterior {outer}");
        assert!((inner - 2.940).abs() < 1e-3, "interior {inner}");
    }
}

#[test]
fn cat_950gc_bends_at_its_hitch_and_covers_its_published_radii() {
    let loader = profile("ficha-cargador-cat-950gc");
    let unit = &loader.units[0];
    // Unión a 1,650 m del eje trasero en una batalla de 3,300 m.
    assert_eq!(
        loader.declared_joint(),
        Some((1.650, loader.wheelbase() - 1.650))
    );
    assert!((loader.wheelbase() - 3.300).abs() < 1e-9);
    for sign in [-1.0, 1.0] {
        let radius = loader.min_front_axle_radius();
        let path = Path {
            start: ORIGIN,
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 3.0 * TAU,
            }],
        };
        let frames = simulate(&loader, &path, 0.01);
        let frame = frames.last().unwrap();
        let from_centre = |(x, y): (f64, f64)| x.hypot(y - sign * radius);
        let [front, rear] = [frame.halves[0], frame.halves[1]];
        // Los bastidores forman los 38° del giro pleno de la ficha.
        let bend = (front.heading - rear.heading).to_degrees();
        assert!((bend - sign * 38.0).abs() < 0.05, "articulación {bend}");
        // Ruedas fijas en sus bastidores, con el centro de los ejes a medio
        // camino entre los radios de la ficha, 6,164 m por fuera y 3,419 m
        // por dentro de los neumáticos. Su ancho sobre neumáticos cargados,
        // 2,790 m, supera en 0,045 m la diferencia entre los dos radios: pasan
        // 0,0225 m más allá de cada uno.
        let preview = steerline_engine::sweep::preview(&loader, std::slice::from_ref(frame), 5.0);
        assert_eq!(preview.wheels.len(), 4);
        let radii: Vec<f64> = preview.wheels.iter().map(|t| from_centre(t[0])).collect();
        let outer = radii.iter().copied().fold(0.0, f64::max);
        let inner = radii.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            (outer - 6.1865).abs() < 0.001 && outer > 6.164,
            "exterior {outer}"
        );
        assert!(
            (inner - 3.3965).abs() < 0.001 && inner < 3.419,
            "interior {inner}"
        );
        // El cucharón pasa fuera del círculo libre publicado (13,819 m) y la
        // cola, fuera del radio al contrapeso (6,190 m).
        let half = unit.width / 2.0;
        let bucket = from_centre(front.world_point(unit.front_overhang, -sign * half));
        assert!(bucket >= 13.819 / 2.0, "cucharón {bucket}");
        let tail = from_centre(rear.world_point(-unit.rear_overhang, -sign * half));
        assert!(tail >= 6.190, "contrapeso {tail}");
    }
}

/// La Caterpillar 140 real en el giro más cerrado que admite su ficha: 20° de
/// articulación, Ackermann adelante y 7,5 m al flanco del neumático delantero
/// exterior (rueda interior a 51,4°). Radios del flanco del neumático
/// delantero exterior, del neumático trasero interior y de la punta interior
/// de la hoja (2,564 m detrás del eje delantero), girando a la izquierda.
fn real_cat_140() -> (f64, f64, f64) {
    let (a, b, bend) = (0.844_f64, 5.292_f64, 20f64.to_radians());
    let (track_f, track_r, tyre) = (2.138_f64, 2.087_f64, 0.445_f64);
    let (tandem, radius) = (0.749_f64, 0.675_f64);
    // En ejes del bastidor trasero: centro del tándem en el origen, x adelante.
    let real = |inner: f64| -> (f64, f64, f64) {
        let (s, c) = bend.sin_cos();
        let at =
            |ahead: f64, left: f64| (a + (b + ahead) * c - left * s, (b + ahead) * s + left * c);
        let (wi, wo) = (at(0.0, track_f / 2.0), at(0.0, -track_f / 2.0));
        let cy = wi.1 + wi.0 / (bend + inner).tan();
        let from = |p: (f64, f64)| p.0.hypot(p.1 - cy);
        (
            from(wo) + tyre / 2.0,
            (tandem - radius).hypot(cy - (track_r + tyre) / 2.0),
            from(at(-2.564, 3.658 / 2.0)),
        )
    };
    let (mut lo, mut hi) = (40f64.to_radians(), 60f64.to_radians());
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if real(mid).0 > 7.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (outer, rear, blade) = real(0.5 * (lo + hi));
    assert!((outer - 7.5).abs() < 1e-9);
    assert!((3.379..3.380).contains(&rear), "{rear}");
    (outer, rear, blade)
}

/// La Caterpillar 140 como era antes del formato 14, y como la conservan sus
/// trayectorias guardadas: un cuerpo rígido en contrafase, `front_lock` de
/// 49,215° y `rear_lock` de 13°, y 44,318° sin contrafase.
fn cat_140_in_counter_phase() -> Vehicle {
    let mut grader = profile("ficha-motoniveladora-cat-140");
    grader.max_steer = 0.773500;
    grader.units[0].rear_steering = Some(RearSteering::CounterPhase {
        front_lock: 0.858964,
        rear_lock: 0.226892,
        enabled: false,
    });
    assert_eq!(grader.validate(), Ok(()));
    grader
}

/// Lo más cerca y lo más lejos del centro de giro `centre` del contorno
/// `outline` (polígono cerrado): el punto más cercano de sus lados y el
/// vértice más lejano.
fn band(outline: &[(f64, f64)], centre: (f64, f64)) -> (f64, f64) {
    let from = |p: (f64, f64)| (p.0 - centre.0).hypot(p.1 - centre.1);
    let to_side = |p: (f64, f64), q: (f64, f64)| {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let t =
            (((centre.0 - p.0) * dx + (centre.1 - p.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        from((p.0 + t * dx, p.1 + t * dy))
    };
    let near = (0..outline.len())
        .map(|k| to_side(outline[k], outline[(k + 1) % outline.len()]))
        .fold(f64::INFINITY, f64::min);
    let far = outline.iter().map(|&p| from(p)).fold(0.0, f64::max);
    (near, far)
}

fn arc_from_origin(radius: f64, sweep: f64) -> Path {
    Path {
        start: ORIGIN,
        segments: vec![Segment::Arc { radius, sweep }],
    }
}

/// La Caterpillar 140 dobla el bastidor 20° en la articulación, 5,292 m
/// detrás del eje delantero y 0,844 m delante del centro del tándem, y gira
/// las ruedas delanteras en su bastidor: en su giro mínimo, los dos
/// bastidores, a todo el ancho de la hoja, barren de 3,206 a 8,646 m del
/// centro de giro. Cubren a la máquina real en el giro más cerrado que admite
/// la ficha (de 3,379 a 7,500 m, con la punta interior de la hoja a 3,422 m),
/// por dentro de la banda del cuerpo rígido en contrafase que la representaba
/// antes (de 2,585 a 8,671 m).
#[test]
fn cat_140_sweeps_the_real_grader_band_and_less_than_its_counter_phase_body() {
    let (real_outer, real_rear, real_blade) = real_cat_140();
    // El cuerpo rígido de antes, con la contrafase a tope.
    let mut before = cat_140_in_counter_phase();
    before.units[0].set_counterphase(true).unwrap();
    let turn = before.min_front_axle_radius();
    let frames = simulate(&before, &arc_from_origin(turn, 3.0 * TAU), 0.01);
    let outline =
        steerline_engine::sweep::unit_outline(&before.units[0], &frames.last().unwrap().units[0]);
    let (old_near, old_far) = band(&outline, (0.0, turn));
    assert!((old_near - 2.585).abs() < 1e-3, "{old_near}");
    assert!((old_far - 8.671).abs() < 1e-3, "{old_far}");

    let grader = profile("ficha-motoniveladora-cat-140");
    let unit = &grader.units[0];
    let (front_arm, rear_arm) = grader.declared_joint().unwrap();
    let half = unit.width / 2.0;
    for sign in [-1.0, 1.0] {
        let turn = grader.min_front_axle_radius();
        let frames = simulate(&grader, &arc_from_origin(turn, sign * 3.0 * TAU), 0.01);
        let end = frames.last().unwrap();
        let [lead, rear] = [end.halves[0], end.halves[1]];
        // Cada bastidor con todo el ancho: el delantero del frente a la
        // unión, el trasero de la unión a la cola.
        let rect = |pose: steerline_engine::kinematics::UnitPose, ahead: f64, behind: f64| {
            [
                pose.world_point(ahead, half),
                pose.world_point(ahead, -half),
                pose.world_point(-behind, -half),
                pose.world_point(-behind, half),
            ]
        };
        let centre = (0.0, sign * turn);
        let (front_near, front_far) = band(&rect(lead, unit.front_overhang, front_arm), centre);
        let (rear_near, rear_far) = band(&rect(rear, rear_arm, unit.rear_overhang), centre);
        let (near, far) = (front_near.min(rear_near), front_far.max(rear_far));
        assert!((near - 3.2063).abs() < 1e-3, "{near}");
        assert!((far - 8.6464).abs() < 1e-3, "{far}");
        // Nunca más angosta que la máquina real, por dentro ni por fuera.
        assert!(near <= real_rear.min(real_blade), "interior {near}");
        assert!(far >= real_outer, "exterior {far}");
        // Y dentro de la banda exagerada del cuerpo rígido.
        assert!(near > old_near && far < old_far, "{near} .. {far}");
    }
}

/// La Caterpillar 140 en contrafase que conservan las trayectorias guardadas
/// antes del formato 14 deja, en su giro mínimo, la rueda delantera exterior
/// por fuera y la trasera interior por dentro de las de la máquina real en el
/// giro más cerrado que admite la ficha (7,5 m al flanco del neumático
/// delantero exterior), y su contorno cubre ambas. Sin contrafase gira como la
/// máquina con el bastidor recto y la rueda interior a 50°.
#[test]
fn cat_140_counterphase_keeps_the_articulated_grader_inside_its_traces() {
    let (track_f, tyre) = (2.138_f64, 0.445_f64);
    let (real_outer, real_rear, real_blade) = real_cat_140();

    let mut grader = cat_140_in_counter_phase();
    let unit = grader.units[0].clone();
    // Sin contrafase: bastidor recto, rueda interior a 50° y Ackermann
    // respecto del centro del tándem.
    let wheelbase = grader.wheelbase();
    let cy = track_f / 2.0 + wheelbase / 50f64.to_radians().tan();
    let straight = wheelbase.hypot(cy + track_f / 2.0) + tyre / 2.0;
    for (mode, real_outer) in [(true, real_outer), (false, straight)] {
        grader.units[0].set_counterphase(mode).unwrap();
        for sign in [-1.0, 1.0] {
            let turn = grader.min_front_axle_radius();
            let path = Path {
                start: ORIGIN,
                segments: vec![Segment::Arc {
                    radius: turn,
                    sweep: sign * 3.0 * TAU,
                }],
            };
            let frames = simulate(&grader, &path, 0.01);
            let frame = frames.last().unwrap();
            let from_centre = |(x, y): (f64, f64)| x.hypot(y - sign * turn);
            let preview =
                steerline_engine::sweep::preview(&grader, std::slice::from_ref(frame), 5.0);
            let radii: Vec<f64> = preview.wheels.iter().map(|t| from_centre(t[0])).collect();
            let outer = radii.iter().copied().fold(0.0, f64::max);
            assert!(
                outer >= real_outer - 1e-4,
                "contrafase {mode}: rueda exterior {outer} dentro de {real_outer}"
            );
            if mode {
                let inner = radii.iter().copied().fold(f64::INFINITY, f64::min);
                assert!(
                    inner <= real_rear,
                    "rueda interior {inner} fuera de {real_rear}"
                );
                // El contorno: el punto más cercano de sus lados y el vértice
                // más lejano.
                let outline = steerline_engine::sweep::unit_outline(&unit, &frame.units[0]);
                let to_side = |p: (f64, f64), q: (f64, f64)| {
                    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                    let t = ((-p.0 * dx + (sign * turn - p.1) * dy) / (dx * dx + dy * dy))
                        .clamp(0.0, 1.0);
                    from_centre((p.0 + t * dx, p.1 + t * dy))
                };
                let near = (0..outline.len())
                    .map(|k| to_side(outline[k], outline[(k + 1) % outline.len()]))
                    .fold(f64::INFINITY, f64::min);
                let far = outline.iter().map(|&p| from_centre(p)).fold(0.0, f64::max);
                assert!(
                    near <= real_rear.min(real_blade),
                    "contorno interior {near}"
                );
                assert!(far >= real_outer, "contorno exterior {far}");
            }
        }
    }
}
