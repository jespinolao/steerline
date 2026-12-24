//! Los troncos de los camiones madereros de Columbia Británica y de Alberta, sobre
//! dos soportes giratorios, y el remolque que lleva su parte de atrás, guiado por
//! una lanza telescópica (`RearSteering::Reach`): hacia adelante y en marcha
//! atrás, cada eje del remolque rueda hacia donde apunta, los dos soportes no
//! se acercan ni se alejan, y las posturas son las de un cálculo aparte.
mod common;

use std::f64::consts::PI;

use common::vehicle;
use steerline_engine::free::Reverse;
use steerline_engine::kinematics::{simulate, simulate_from, Frame};
use steerline_engine::path::{Click, Path, Pose, Segment, Solved};
use steerline_engine::plan_view::{PlanView, Role};
use steerline_engine::reverse::solve;
use steerline_engine::sweep::sweep;
use steerline_engine::{RearSteering, RearSteeringError, Vehicle, VehicleError};

const LOGGERS: [&str; 3] = [
    "ca-bc-camion-maderero",
    "ca-bc-tracto-maderero",
    "ca-ab-hgdg-tracto-maderero",
];
const STEP: f64 = 0.02;
/// Un rumbo cualquiera, lejos de 0: el del remolque se mide respecto del de
/// la unidad que tira, no del norte del plano.
const HEADING: f64 = 2.0;

type Point = (f64, f64);

/// Los troncos: su lugar en el vehículo, los metros entre sus dos soportes y
/// los del de la unidad que tira al enganche de la lanza.
fn logs(v: &Vehicle) -> (usize, f64, f64) {
    let k = v
        .units
        .iter()
        .position(|u| u.is_load())
        .unwrap_or_else(|| panic!("{}: sin troncos", v.id));
    let Some(RearSteering::Reach { hitch }) = v.units[k].rear_steering else {
        unreachable!("una carga lleva la lanza");
    };
    (k, v.units[k].towed_from_hitch.unwrap(), hitch)
}

/// El soporte de los troncos en la unidad que tira y el enganche de la lanza.
fn towing(v: &Vehicle, f: &Frame) -> [Point; 2] {
    let (k, _, reach) = logs(v);
    let bunk = v.units[k - 1].hitch_from_rear_axle.unwrap();
    [bunk, bunk + reach].map(|behind| f.units[k - 1].world_point(-behind, 0.0))
}

/// Los ejes del remolque: el centro de cada uno y adónde apunta. El que guía
/// la lanza, a su enganche; el trasero de un remolque con eje delantero,
/// hacia el frente de su unidad.
fn axles(v: &Vehicle, f: &Frame) -> Vec<(Point, Point)> {
    let (k, ..) = logs(v);
    let (trailer, pose) = (&v.units[k + 1], &f.units[k + 1]);
    let hitch = towing(v, f)[1];
    match &trailer.steer_axle {
        Some(lead) => {
            let ahead = trailer.rear_axle.position - lead.position;
            vec![
                (pose.world_point(ahead, 0.0), hitch),
                (pose.axle, pose.world_point(1.0, 0.0)),
            ]
        }
        None => vec![(pose.axle, hitch)],
    }
}

fn between(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

/// Lo peor de `frames`: el ángulo, en radianes, entre lo que avanza un eje del
/// remolque en un paso y adonde apunta, y lo que los soportes se apartan de su
/// sitio, en metros.
fn worst(v: &Vehicle, frames: &[Frame]) -> (f64, f64) {
    let (k, length, _) = logs(v);
    let (mut slip, mut apart) = (0.0_f64, 0.0_f64);
    for pair in frames.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        for ((pa, ta), (pb, tb)) in axles(v, a).into_iter().zip(axles(v, b)) {
            let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
            let (from, to) = (between(pa, pb), between(ta, tb));
            let (rx, ry) = (to.0 - from.0, to.1 - from.1);
            if dx.hypot(dy) > 1e-4 {
                // Hacia adelante o hacia atrás: la recta, sin su sentido.
                let sine = (rx * dy - ry * dx) / (rx.hypot(ry) * dx.hypot(dy));
                slip = slip.max(sine.abs().asin());
            }
        }
        let front = towing(v, b)[0];
        let rear = b.units[k].axle;
        let under = v.units[k + 1].towed_from_hitch.unwrap();
        let carried = b.units[k + 1].world_point(under, 0.0);
        apart = apart
            .max(((front.0 - rear.0).hypot(front.1 - rear.1) - length).abs())
            .max((carried.0 - rear.0).hypot(carried.1 - rear.1));
    }
    (slip, apart)
}

fn start() -> Pose {
    Pose {
        x: 12.0,
        y: -7.0,
        heading: HEADING,
    }
}

fn driven(v: &Vehicle, segments: Vec<Segment>, step: f64) -> Vec<Frame> {
    let path = Path {
        start: start(),
        segments,
    };
    simulate(v, &path, step)
}

/// Un clic en marcha atrás a `back` metros del eje delantero y `left` a su
/// izquierda.
fn behind(v: &Vehicle, back: f64, left: f64) -> Vec<Frame> {
    let at = start();
    let (sin, cos) = at.heading.sin_cos();
    let click = Click {
        x: at.x - back * cos - left * sin,
        y: at.y - back * sin + left * cos,
    };
    let Solved::Segments(segments) = solve(v, at, 0.0, click, Reverse::Follow { radius: None })
    else {
        panic!("{}: el clic no se alcanza en marcha atrás", v.id);
    };
    let frames = driven(v, segments, STEP);
    assert!(frames.last().unwrap().reverse);
    frames
}

#[test]
fn every_axle_of_the_trailer_rolls_where_it_points() {
    for id in LOGGERS {
        let v = vehicle(id);
        let radius = v.min_front_axle_radius();
        for side in [1.0, -1.0] {
            let turn = vec![
                Segment::Straight { length: 8.0 },
                Segment::Arc {
                    radius,
                    sweep: side * 2.6,
                },
                Segment::Straight { length: 25.0 },
            ];
            let (slip, apart) = worst(&v, &driven(&v, turn, STEP));
            println!("{id}: {slip:e} rad, {apart:e} m");
            assert!(slip < 1e-5, "{id}: resbala {slip} rad");
            assert!(apart < 1e-9, "{id}: los soportes se apartan {apart} m");
        }
    }
}

/// En recta y hacia atrás, el remolque sigue recto detrás del camión, sea cual
/// sea el rumbo.
#[test]
fn the_trailer_backs_straight_whatever_the_heading() {
    for id in LOGGERS {
        let v = vehicle(id);
        for f in &behind(&v, v.wheelbase() + 6.0, 0.0) {
            for a in &f.articulation {
                assert!(a.abs() < 1e-9, "{id}: se dobla {a} rad");
            }
        }
    }
}

#[test]
fn every_axle_of_the_trailer_rolls_where_it_points_in_reverse() {
    for id in LOGGERS {
        let v = vehicle(id);
        // Más atrás, el conjunto empujado se pliega.
        for left in [0.8, -0.8] {
            let frames = behind(&v, v.wheelbase() + 4.5, left);
            let (slip, apart) = worst(&v, &frames);
            println!("{id}: {slip:e} rad, {apart:e} m");
            assert!(slip < 1e-5, "{id}: resbala {slip} rad en marcha atrás");
            assert!(apart < 1e-9, "{id}: los soportes se apartan {apart} m");
        }
    }
}

/// Los rumbos de las unidades, en grados desde el de partida, al terminar el
/// arco y 12 m después, con el centro del eje delantero en 6 m de recta, un
/// arco a tope y otra recta: (vehículo, grados del arco, rumbos). Los da un
/// cálculo aparte: una ecuación por eje, que no avanza de costado, con
/// Runge-Kutta y un paso de 2 mm. El remolque del LG3 se aparta de los troncos
/// hasta 20,3° en el giro de 90° y 28,9° en el de 180°.
const HEADINGS: [(&str, f64, [&[f64]; 2]); 4] = [
    (
        LOGGERS[0],
        90.0,
        [&[59.5816, 33.3931, 15.2843], &[84.6694, 71.3735, 57.2077]],
    ),
    (
        LOGGERS[0],
        180.0,
        [
            &[147.2423, 110.0918, 81.5194],
            &[174.2376, 157.8343, 140.0104],
        ],
    ),
    (
        LOGGERS[1],
        90.0,
        [
            &[63.0791, 37.4845, 24.5975, 14.4969],
            &[86.4128, 74.0127, 60.8093, 50.4803],
        ],
    ),
    (
        LOGGERS[1],
        180.0,
        [
            &[151.7659, 118.0035, 90.934, 72.1286],
            &[176.2311, 161.7631, 141.2553, 126.0635],
        ],
    ),
];

#[test]
fn the_units_head_where_a_separate_calculation_puts_them() {
    for (id, degrees, headings) in HEADINGS {
        let v = vehicle(id);
        let radius = v.min_front_axle_radius();
        let sweep = degrees.to_radians();
        let turn = vec![
            Segment::Straight { length: 6.0 },
            Segment::Arc { radius, sweep },
            Segment::Straight { length: 12.0 },
        ];
        let frames = driven(&v, turn, 0.005);
        let end = 6.0 + radius * sweep;
        for (s, expected) in [end, end + 12.0].into_iter().zip(headings) {
            let k = frames
                .partition_point(|f| f.s < s)
                .clamp(1, frames.len() - 1);
            let (a, b) = (&frames[k - 1], &frames[k]);
            let part = (s - a.s) / (b.s - a.s);
            assert_eq!(a.units.len(), expected.len(), "{id}");
            for ((a, b), want) in a.units.iter().zip(&b.units).zip(expected) {
                let heading = a.heading + part * (b.heading - a.heading) - HEADING;
                let off = heading.to_degrees() - want;
                assert!(off.abs() < 0.002, "{id}: {off}° de {want}° en {s} m");
            }
        }
    }
}

/// Los troncos no llevan ruedas: ni trazas en la huella ni neumáticos en la
/// planta, que dibuja la lanza entre su enganche y el eje que guía.
#[test]
fn the_logs_have_no_wheels_and_the_plan_draws_the_reach() {
    for (id, drawn_tyres) in LOGGERS.into_iter().zip([12, 14, 14]) {
        let v = vehicle(id);
        let radius = v.min_front_axle_radius();
        let turn = vec![Segment::Arc { radius, sweep: 1.2 }];
        let frames = driven(&v, turn, 0.05);
        let axled = v.units.iter().filter(|u| !u.is_load());
        let axles: usize = axled.map(|u| 1 + usize::from(u.steer_axle.is_some())).sum();
        assert_eq!(sweep(&v, &frames, 5.0).wheels.len(), 2 * axles, "{id}");
        let end = frames.last().unwrap();
        let drawn = PlanView::new(&v).at_frame(end);
        let pole = drawn.last().unwrap();
        let [a, b, c, d] = pole.points[..] else {
            panic!("{id}: la lanza no es un rectángulo");
        };
        let ends = [between(a, d), between(b, c)];
        let guided = self::axles(&v, end)[0].0;
        for (drawn, want) in ends.into_iter().zip([towing(&v, end)[1], guided]) {
            let off = (drawn.0 - want.0).hypot(drawn.1 - want.1);
            assert!(off < 1e-9, "{id}: la lanza termina a {off} m");
        }
        let tyres = drawn.iter().filter(|p| p.role == Role::Tyre).count();
        assert_eq!(tyres, drawn_tyres, "{id}");
    }
}

/// La carga va entre la unidad que tira y su remolque, que gira en su soporte
/// trasero, y la lanza mide al menos 0,5 m hasta el eje que guía.
#[test]
fn the_load_goes_between_the_towing_unit_and_its_trailer() {
    let refused = |id: &str, unit: usize, error, edit: &dyn Fn(&mut Vehicle)| {
        let mut v = vehicle(id);
        edit(&mut v);
        let refusal = VehicleError::RearSteering { unit, error };
        assert_eq!(v.validate(), Err(refusal), "{id}");
    };
    let [lg3, lg5, _] = LOGGERS;
    let reach = |hitch| Some(RearSteering::Reach { hitch });
    refused(lg3, 1, RearSteeringError::ReachNeedsTrailer, &|v| {
        v.units[0].rear_steering = reach(2.0)
    });
    refused(lg5, 4, RearSteeringError::ReachNeedsTrailer, &|v| {
        v.units[3].rear_steering = reach(2.0)
    });
    // Del soporte de adelante al eje que guía: 10,35 − 3,28 m en el LG3, cuyo
    // eje delantero va 3,28 m antes del otro soporte.
    for hitch in [0.0, -1.0, f64::NAN, 10.35 - 3.28 - 0.49] {
        refused(lg3, 2, RearSteeringError::ReachRange, &|v| {
            v.units[1].rear_steering = reach(hitch)
        });
    }
    for hitch in [10.35 - 3.28 - 0.51, 10.35 - 3.28 - 0.50] {
        let mut v = vehicle(lg3);
        v.units[1].rear_steering = reach(hitch);
        assert_eq!(v.validate(), Ok(()), "{hitch}");
    }
    // El remolque gira en el soporte: ni detrás de él, ni con sus ejes lejos
    // si no lleva uno delantero.
    refused(lg3, 2, RearSteeringError::ReachBunk, &|v| {
        v.units[1].hitch_from_rear_axle = Some(0.3)
    });
    refused(lg5, 3, RearSteeringError::ReachBunk, &|v| {
        let trailer = &mut v.units[3];
        trailer.towed_from_hitch = Some(0.4);
        trailer.rear_axle.position += 0.4;
        trailer.rear_overhang -= 0.4;
    });
    // Una carga no va sobre otra, y su remolque rueda adonde lo lleva la
    // lanza: no lleva dirección propia.
    refused(lg5, 3, RearSteeringError::ReachNeedsTrailer, &|v| {
        let mut logs = v.units[2].clone();
        logs.steer_axle = v.units[0].steer_axle.clone();
        logs.steer_axle.as_mut().unwrap().position = 4.2;
        v.units.insert(3, logs);
    });
    for steering in [
        RearSteering::Manual {
            max_angle: 0.5,
            angle: 0.1,
        },
        RearSteering::ByArticulation { ratio: 0.9 },
    ] {
        for (id, trailer) in [(lg3, 3), (lg5, 4)] {
            refused(id, trailer, RearSteeringError::ReachTrailerSteering, &|v| {
                v.units[trailer - 1].rear_steering = Some(steering)
            });
        }
    }
    // El eje que guía la lanza va en el soporte o delante de él, y a 0,5 m o
    // más del trasero.
    let axles = |front: f64, behind: f64| {
        let mut v = vehicle(lg3);
        let trailer = &mut v.units[2];
        trailer.steer_axle.as_mut().unwrap().position = front;
        trailer.rear_axle.position = trailer.front_overhang + behind;
        trailer.towed_from_hitch = Some(behind);
        trailer.length = trailer.front_overhang + behind + trailer.rear_overhang;
        v.validate()
    };
    assert_eq!(axles(3.78, 1.37), Ok(()));
    assert_eq!(axles(3.28, 0.0), Ok(()));
    for (front, behind) in [(4.0, 1.37), (3.78, 0.0), (3.77, 0.0), (3.78, 0.49)] {
        let refusal = Err(VehicleError::GuidedAxle { unit: 3 });
        assert_eq!(axles(front, behind), refusal, "{front} y {behind} m");
    }
    // La carga no lleva neumáticos: ni de ancho negativo.
    let mut v = vehicle(lg3);
    v.units[1].rear_axle.tyre_width = -5.0;
    let refusal = VehicleError::Negative {
        unit: 2,
        field: "rear_axle.tyre_width",
        value: -5.0,
    };
    assert_eq!(v.validate(), Err(refusal));
}

/// La lanza asoma entre el camión y el remolque al doblar en marcha atrás y al
/// partir doblado: la huella la cubre.
#[test]
fn the_footprint_covers_the_reach() {
    for id in LOGGERS {
        let v = vehicle(id);
        let backed = behind(&v, v.wheelbase() + 5.0, 1.0);
        let radius = v.min_front_axle_radius();
        let bent = driven(&v, vec![Segment::Arc { radius, sweep: 2.0 }], STEP);
        let pose = bent.last().unwrap();
        let lead = &v.units[0];
        let ahead = lead.rear_axle.position - lead.front_overhang;
        let front = pose.units[0].world_point(ahead, 0.0);
        let onward = Path {
            start: Pose {
                x: front.0,
                y: front.1,
                heading: pose.units[0].heading,
            },
            segments: vec![Segment::Straight { length: 2.0 }],
        };
        let resumed = simulate_from(&v, &onward, STEP, &pose.units);
        let plan = PlanView::new(&v);
        for (what, frames) in [("atrás", backed), ("desde doblado", resumed)] {
            let body = sweep(&v, &frames, 5.0).body;
            for f in frames.iter().step_by(10) {
                let drawn = plan.at_frame(f);
                let corners = &drawn.last().unwrap().points;
                for (i, &a) in corners.iter().enumerate() {
                    let b = corners[(i + 1) % 4];
                    for k in 0..20 {
                        let t = f64::from(k) / 20.0;
                        let p = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                        let out = outside(&body, p);
                        assert!(out < 1e-6, "{id} {what}, {} m: la lanza sale {out} m", f.s);
                    }
                }
            }
        }
    }
}

/// Metros de `p` a la región de `rings` (exteriores antihorarios y huecos
/// horarios); 0 si queda dentro.
fn outside(rings: &[Vec<Point>], p: Point) -> f64 {
    let mut turns = 0;
    let mut near = f64::INFINITY;
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let left = dx * (p.1 - a.1) - dy * (p.0 - a.0);
            turns += i32::from(a.1 <= p.1 && b.1 > p.1 && left > 0.0);
            turns -= i32::from(a.1 > p.1 && b.1 <= p.1 && left < 0.0);
            let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
            let t = t.clamp(0.0, 1.0);
            near = near.min((a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1));
        }
    }
    if turns == 0 {
        near
    } else {
        0.0
    }
}

/// El eje delantero del remolque gira con la lanza: en la planta y en las
/// trazas, sus ruedas miran al enganche.
#[test]
fn the_guided_axle_turns_with_the_reach() {
    let v = vehicle(LOGGERS[0]);
    let radius = v.min_front_axle_radius();
    let frames = driven(&v, vec![Segment::Arc { radius, sweep: PI }], 0.05);
    let end = frames.last().unwrap();
    let (centre, hitch) = axles(&v, end)[0];
    let aim = (hitch.1 - centre.1).atan2(hitch.0 - centre.0);
    let trailer = &v.units[2];
    let axle = trailer.steer_axle.as_ref().unwrap();
    let turned = (aim - end.units[2].heading).sin().asin();
    assert!(
        turned.abs() > 20_f64.to_radians(),
        "{}°",
        turned.to_degrees()
    );
    // Las trazas: la mitad del flanco de afuera de cada rueda, que gira sobre
    // su centro, a media vía.
    let wheels = sweep(&v, &frames, 5.0).wheels;
    let ahead = trailer.rear_axle.position - axle.position;
    for (trace, side) in wheels[4..6].iter().zip([1.0, -1.0]) {
        let hub = end.units[2].world_point(ahead, side * axle.track / 2.0);
        let half = side * axle.tyre_width / 2.0;
        let want = (hub.0 - half * aim.sin(), hub.1 + half * aim.cos());
        let at = trace.last().unwrap();
        let off = (at.0 - want.0).hypot(at.1 - want.1);
        assert!(off < 1e-9, "la traza va a {off} m");
    }
    // La planta: los costados de sus neumáticos.
    let drawn = PlanView::new(&v).at_frame(end);
    let guided = drawn.iter().filter(|p| p.role == Role::Tyre).filter(|p| {
        let (x, y) = between(p.points[0], p.points[2]);
        (x - centre.0).hypot(y - centre.1) < axle.track / 2.0 + 1e-6
    });
    let mut seen = 0;
    for tyre in guided {
        let along = tyre.points.windows(2).any(|w| {
            let side = (w[1].1 - w[0].1).atan2(w[1].0 - w[0].0);
            (side - aim).sin().abs() < 1e-9
        });
        assert!(along, "un neumático no mira al enganche");
        seen += 1;
    }
    assert_eq!(seen, 2);
}
