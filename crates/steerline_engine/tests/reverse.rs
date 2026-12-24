//! Marcha atrás: el eje trasero de la primera unidad es el punto guía, el eje
//! delantero va rígido y las unidades arrastradas van empujadas.
mod common;

use common::vehicle;
use steerline_engine::free::Reverse;
use steerline_engine::kinematics::{lead_steer_after, simulate, steer_after, Frame};
use steerline_engine::path::{cusps, end_pose, length, Click, Path, Pose, Segment, Solved};
use steerline_engine::reverse::{rear_radius, solve};
use steerline_engine::sweep::{preview, sweep, unit_outline};
use steerline_engine::RearSteering;
use steerline_engine::Vehicle;

const STEP: f64 = 0.05;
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

fn front(v: &Vehicle, f: &Frame) -> (f64, f64) {
    let u = &f.units[0];
    let l = v.wheelbase();
    (
        u.axle.0 + l * u.heading.cos(),
        u.axle.1 + l * u.heading.sin(),
    )
}

#[test]
fn counterphase_reverses_to_the_physical_rear_axle_click_without_side_slip() {
    let mut v = vehicle("ficha-grua-tadano-gr-500exl");
    // Ejercita también un acoplamiento asimétrico, para distinguir ambos radios.
    let (front_lock, rear_lock) = (0.45, 0.22);
    v.units[0].rear_steering = Some(RearSteering::CounterPhase {
        front_lock,
        rear_lock,
        enabled: true,
    });
    let l = v.wheelbase();
    let r = v.min_rear_axle_radius();
    assert!(r < v.min_front_axle_radius());
    let click = Click { x: -l - r, y: -r };
    let reverse = segments(solve(
        &v,
        ORIGIN,
        0.0,
        click,
        Reverse::Follow { radius: None },
    ));
    let path = Path {
        start: ORIGIN,
        segments: reverse,
    };
    let frames = simulate(&v, &path, 0.01);
    assert_eq!(frames[0].steer, 0.0);
    let last = frames.last().unwrap();
    assert!((last.units[0].axle.0 - click.x).hypot(last.units[0].axle.1 - click.y) < 1e-9);
    assert!(last.steer < -0.9 * front_lock);
    for f in &frames {
        assert!(f.steer.abs() <= front_lock + 1e-10);
        assert!(v.rear_steer_angle(f.steer).abs() <= rear_lock + 1e-10);
    }
    // La cuerda de cada rueda apunta en sentido contrario a la marcha
    // de avance, tanto en el eje delantero como en el trasero físico.
    for pair in frames.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let steer = 0.5 * (a.steer + b.steer);
        let body = 0.5 * (a.units[0].heading + b.units[0].heading);
        for (from, to, angle) in [
            (a.units[0].axle, b.units[0].axle, v.rear_steer_angle(steer)),
            (front(&v, a), front(&v, b), steer),
        ] {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let (s, c) = (body + angle).sin_cos();
            assert!(dx * c + dy * s < 0.0);
            assert!((dy * c - dx * s).abs() / dx.hypot(dy) < 1e-5);
        }
    }
}

#[test]
fn a_reverse_segment_cannot_enable_another_vehicles_rear_steering() {
    let conventional = vehicle("redevu-auto-468");
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Reverse {
            wheelbase: conventional.wheelbase(),
            length: 5.0,
            curvature: 0.1,
            from_steer: 0.0,
            rear_ratio: 1.0,
            frame: None,
        }],
    };
    assert!(simulate(&conventional, &path, STEP).is_empty());
}

#[test]
fn counterphase_changes_direction_from_the_same_physical_axle_pose() {
    use steerline_engine::kinematics::steer_after;
    use steerline_engine::path::rear_guide_with_ratio;

    let mut v = vehicle("ficha-grua-tadano-gr-500exl");
    v.units[0].set_counterphase(true).unwrap();
    let mut path = Path {
        start: ORIGIN,
        segments: vec![Segment::Arc {
            radius: 12.0,
            sweep: 0.9,
        }],
    };
    let poses = simulate(&v, &path, STEP);
    let at_cusp = poses.last().unwrap().units[0];
    let front = end_pose(ORIGIN, &path.segments);
    let steer = steer_after(&v, ORIGIN, 0.0, &path.segments);
    let rear = rear_guide_with_ratio(front, steer, v.wheelbase(), v.rear_steer_ratio());
    assert!((rear.x - at_cusp.axle.0).hypot(rear.y - at_cusp.axle.1) < 1e-6);
    let click = Click {
        x: rear.x + 9.0 * rear.heading.cos(),
        y: rear.y + 9.0 * rear.heading.sin(),
    };
    let back = segments(solve(
        &v,
        front,
        steer,
        click,
        Reverse::Follow { radius: None },
    ));
    let exit_steer = steer_after(&v, front, steer, &back);
    // La consigna se endereza progresivamente sobre la recta guiada por las ruedas traseras.
    assert!(exit_steer.abs() < steer.abs() * 0.03);
    path.segments.extend(back);
    let frames = simulate(&v, &path, STEP);
    let first_back = frames.iter().position(|f| f.reverse).unwrap();
    assert_eq!(frames[first_back - 1].units[0], at_cusp);
    let end = &frames.last().unwrap().units[0];
    assert!((end.axle.0 - click.x).hypot(end.axle.1 - click.y) < 1e-8);
}

/// Un automóvil retrocede en un arco de radio fijo al mínimo: su eje trasero
/// va sobre el círculo de radio L / tan δ_máx, las ruedas delanteras al tope
/// y el eje delantero, rígido, en el círculo de radio √(r² + L²).
#[test]
fn a_rigid_car_reverses_on_an_arc_at_the_minimum_rear_radius() {
    let car = vehicle("redevu-auto-468");
    let l = car.wheelbase();
    let r = car.min_rear_axle_radius();
    assert!((r - l / car.max_steer.tan()).abs() < 1e-12);
    assert!(r < car.min_front_axle_radius());
    assert_eq!(rear_radius(&car, None), r);
    // El eje trasero en (−L; 0) retrocede hacia −X: su izquierda es −Y.
    let click = Click {
        x: -l - 5.0,
        y: -3.0,
    };
    let segs = segments(solve(
        &car,
        ORIGIN,
        0.0,
        click,
        Reverse::FixedArc { radius: None },
    ));
    let [Segment::Reverse {
        curvature,
        length: travel,
        from_steer,
        ..
    }] = segs[..]
    else {
        panic!("{segs:?}");
    };
    assert!((1.0 / curvature - r).abs() < 1e-9, "{curvature}");
    assert_eq!(from_steer, 0.0);
    let path = Path {
        start: ORIGIN,
        segments: segs.clone(),
    };
    let frames = simulate(&car, &path, STEP);
    assert!((frames.last().unwrap().s - travel).abs() < 1e-9);
    let centre = (-l, -r);
    let front_radius = (r * r + l * l).sqrt();
    for f in &frames[1..] {
        assert!(f.reverse);
        let rear = f.units[0].axle;
        let to_centre = (rear.0 - centre.0).hypot(rear.1 - centre.1);
        assert!((to_centre - r).abs() < 1e-9, "eje trasero a {to_centre} m");
        let (fx, fy) = front(&car, f);
        let to_centre = (fx - centre.0).hypot(fy - centre.1);
        assert!(
            (to_centre - front_radius).abs() < 1e-9,
            "eje delantero a {to_centre}"
        );
        // Ruedas al tope, giradas a la derecha: el eje trasero va a la derecha.
        assert!((f.steer + car.max_steer).abs() < 1e-12, "{}", f.steer);
    }
    // La carrocería va tangente al recorrido del eje trasero, mirando al revés.
    for w in frames[1..].windows(2) {
        let (a, b) = (w[0].units[0].axle, w[1].units[0].axle);
        let travel_heading = (b.1 - a.1).atan2(b.0 - a.0);
        let mid = (w[0].units[0].heading + w[1].units[0].heading) / 2.0;
        let off = (travel_heading - mid - std::f64::consts::PI).sin().abs();
        assert!(off < 1e-6, "{off}");
    }
    // Y el δ que deja el tramo es el del tope.
    let after = lead_steer_after(l, ORIGIN, 0.0, &segs);
    assert!((after + car.max_steer).abs() < 1e-9, "{after}");
}

/// En marcha atrás, el arco tangente del Libre no gira más cerrado que el
/// radio mínimo del eje trasero: un punto dentro de ese círculo se rechaza.
#[test]
fn a_reverse_follow_point_inside_the_rear_circle_is_refused() {
    let bus = vehicle("yutong-e12");
    let l = bus.wheelbase();
    let r = bus.min_rear_axle_radius();
    let rear = (-l, 0.0);
    // A 90° del eje trasero sobre su círculo mínimo: justo dentro y justo fuera.
    let on = |k: f64| Click {
        x: rear.0 - r * k,
        y: rear.1 + r * k,
    };
    let follow = Reverse::Follow { radius: None };
    assert!(matches!(
        solve(&bus, ORIGIN, 0.0, on(0.98), follow),
        Solved::Rejected(steerline_engine::reverse::INSIDE)
    ));
    let segs = segments(solve(&bus, ORIGIN, 0.0, on(1.02), follow));
    for seg in &segs {
        if let Segment::Reverse { curvature, .. } = *seg {
            assert!(1.0 / curvature.abs() >= r - 1e-9);
        }
    }
    let end = end_pose(ORIGIN, &segs);
    let body = end.heading - steerline_engine::path::reverse_steer(&segs[0]).unwrap();
    let back = (end.x - l * body.cos(), end.y - l * body.sin());
    let goal = on(1.02);
    assert!((back.0 - goal.x).hypot(back.1 - goal.y) < 1e-9, "{back:?}");
    // Un radio fijado mayor sube el del eje trasero: √(R² − L²).
    let set = rear_radius(&bus, Some(20.0));
    assert!((set - (400.0 - l * l).sqrt()).abs() < 1e-12);
    // Uno menor que el mínimo no baja de él.
    assert_eq!(rear_radius(&bus, Some(1.0)), r);
}

/// Un tracto con semirremolque, ya algo articulado, retrocede en recto: el
/// semirremolque empujado se cruza cada vez más (la articulación crece) y
/// termina plegado, lo que la huella avisa.
#[test]
fn a_pushed_semitrailer_jackknifes() {
    let truck = vehicle("aashto-wb-12");
    let l = truck.wheelbase();
    let mut segs = vec![
        Segment::Straight { length: 30.0 },
        Segment::Arc {
            radius: 40.0,
            sweep: 0.15,
        },
    ];
    let at = end_pose(ORIGIN, &segs);
    let steer = lead_steer_after(l, ORIGIN, 0.0, &segs);
    // Recto hacia atrás, por la línea de la carrocería.
    let guide = steerline_engine::path::rear_guide_with_ratio(at, steer, l, 0.0);
    let back = Click {
        x: guide.x + 60.0 * guide.heading.cos(),
        y: guide.y + 60.0 * guide.heading.sin(),
    };
    let reverse = segments(solve(&truck, at, steer, back, Reverse::Straight));
    assert_eq!(reverse.len(), 1);
    segs.extend(reverse);
    let path = Path {
        start: ORIGIN,
        segments: segs.clone(),
    };
    let forward: f64 = segs[..2].iter().map(length).sum();
    assert_eq!(cusps(&path), vec![forward]);
    let frames = simulate(&truck, &path, STEP);
    let backing: Vec<&Frame> = frames.iter().filter(|f| f.reverse).collect();
    let first = backing[0].articulation[0].abs();
    assert!(first > 1e-3 && first < 0.2, "{first}");
    // Crece sin parar mientras el semirremolque no pasa de 90°.
    let mut previous = first;
    for f in &backing {
        let a = f.articulation[0].abs();
        if previous < std::f64::consts::FRAC_PI_2 {
            assert!(a >= previous - 1e-9, "{a} < {previous} en s = {}", f.s);
        }
        previous = a;
    }
    let peak = backing
        .iter()
        .map(|f| f.articulation[0].abs())
        .fold(0.0, f64::max);
    assert!(peak > 2.0, "llegó a {}°", peak.to_degrees());
    // Plegado: la huella lo avisa.
    let sw = preview(&truck, &frames, 5.0);
    assert!(!sw.folded.is_empty(), "sin tramo plegado");
    assert!(sw.folded.iter().all(|&(a, _)| a >= forward - 1e-9));
}

/// El frente llega en la huella hasta donde el bus se devolvió, también si la
/// cúspide queda a un paso de donde empieza a avanzar en recta: al partir, o
/// mientras la carrocería se endereza después de una curva.
#[test]
fn the_footprint_reaches_a_cusp_one_step_into_a_straight() {
    let bus = vehicle("mercedes-benz-o500u");
    let back = |at: Pose, steer: f64, length: f64, turn: f64, how: Reverse| {
        let guide = bus.reverse_guide(at, steer);
        let (sin, cos) = (guide.heading + turn).sin_cos();
        let click = Click {
            x: guide.x + length * cos,
            y: guide.y + length * sin,
        };
        segments(solve(&bus, at, steer, click, how))
    };
    for (first, forward) in [(None, 0.05), (Some((8.0, 0.3)), 55.0)] {
        let mut segs = first.map_or(Vec::new(), |(length, turn)| {
            back(ORIGIN, 0.0, length, turn, Reverse::Follow { radius: None })
        });
        segs.push(Segment::Straight { length: forward });
        let at = end_pose(ORIGIN, &segs);
        let steer = steer_after(&bus, ORIGIN, 0.0, &segs);
        segs.extend(back(at, steer, 5.0, 0.0, Reverse::Straight));
        let path = Path {
            start: ORIGIN,
            segments: segs,
        };
        let frames = simulate(&bus, &path, STEP);
        let (sin, cos) = at.heading.sin_cos();
        let farthest = |points: &mut dyn Iterator<Item = (f64, f64)>| {
            points
                .map(|(x, y)| x * cos + y * sin)
                .fold(f64::MIN, f64::max)
        };
        let outlines = frames
            .iter()
            .flat_map(|f| unit_outline(&bus.units[0], &f.units[0]));
        let real = farthest(&mut { outlines });
        let swept = farthest(&mut sweep(&bus, &frames, 5.0).body.into_iter().flatten());
        assert!((real - swept).abs() < 1e-4, "{forward} m: {real} {swept}");
    }
}

/// Avanza 15 m y retrocede 10 m: hay una postura justo en la cúspide, la
/// huella cubre los dos sentidos y cada sentido tiene sus envolventes, sin
/// nada plegado.
#[test]
fn the_footprint_covers_both_directions_and_the_cusp_is_sampled() {
    let bus = vehicle("yutong-e12");
    let l = bus.wheelbase();
    let at = Pose {
        x: 15.0,
        y: 0.0,
        heading: 0.0,
    };
    let mut segs = vec![Segment::Straight { length: 15.0 }];
    let back = Click {
        x: 15.0 - l - 10.0,
        y: 0.0,
    };
    segs.extend(segments(solve(&bus, at, 0.0, back, Reverse::Straight)));
    let path = Path {
        start: ORIGIN,
        segments: segs,
    };
    let frames = simulate(&bus, &path, STEP);
    let cusp = frames
        .iter()
        .position(|f| (f.s - 15.0).abs() < 1e-12)
        .expect("una postura en la cúspide");
    assert!(!frames[cusp].reverse && frames[cusp + 1].reverse);
    let (x, y) = front(&bus, &frames[cusp]);
    assert!((x - 15.0).abs() < 1e-9 && y.abs() < 1e-9, "({x}; {y})");
    let (x, _) = front(&bus, frames.last().unwrap());
    assert!((x - 5.0).abs() < 1e-9, "{x}");
    let sw = sweep(&bus, &frames, 5.0);
    assert!(sw.folded.is_empty(), "{:?}", sw.folded);
    assert_eq!(sw.later_sides.len(), 1);
    let front_overhang = bus.units[0].front_overhang;
    let max_x = sw
        .body
        .iter()
        .flatten()
        .map(|p| p.0)
        .fold(f64::MIN, f64::max);
    assert!((max_x - (15.0 + front_overhang)).abs() < 1e-6, "{max_x}");
    // Las envolventes de la marcha atrás van a lo ancho de la carrocería.
    let (left, right) = &sw.later_sides[0];
    let half = bus.units[0].width / 2.0;
    for p in left.iter().chain(right) {
        assert!((p.1.abs() - half).abs() < 5e-3, "{p:?}");
    }
}
