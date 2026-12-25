//! Choques y holgura (`clearance`): qué partes de una línea toca un vehículo,
//! cuáles quedan a menos de la separación pedida y cuánto mide la distancia
//! menor. Los casos exactos se calculan a mano, en el origen y en las
//! coordenadas de un plano georreferenciado.
mod common;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use steerline_engine::clearance::{
    comes_back, outline, parked, Against, Check, Footprint, Nearest, Obstacle, Point, TOUCH,
};
use steerline_engine::kinematics::{simulate, simulate_from, steer_after, Frame};
use steerline_engine::path::{stop_and_steer, Click, Path, Pose, Segment, Solved};
use steerline_engine::sweep::sweep;
use steerline_engine::{Axle, Source, Unit, Variant, Vehicle};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};
const FAR: Pose = Pose {
    x: 345_678.123,
    y: 6_298_765.432,
    heading: 0.61,
};
const STEP: f64 = 0.05;

fn axle(position: f64, track: f64) -> Axle {
    Axle {
        position,
        track,
        tyre_width: 0.3,
    }
}

fn vehicle(units: Vec<Unit>) -> Vehicle {
    let v = Vehicle {
        id: "synthetic".into(),
        name: "Sintético".into(),
        class: "prueba".into(),
        units,
        max_steer: 50f64.to_radians(),
        max_articulation: None,
        silhouette: None,
        sources: vec![Source {
            document: "vehículo sintético de prueba".into(),
            locator: "tests/clearance.rs".into(),
            variant: Variant::Standard,
            fields: vec![],
            derived: None,
        }],
    };
    assert_eq!(v.validate(), Ok(()));
    v
}

/// Un bus de 12 × 2,50 m: el eje delantero a 2,60 m del frente, 6 m entre ejes y
/// 3,40 m de voladizo trasero. Sus neumáticos, de 1 × 0,30 m, llegan a 1,20 m
/// del eje de la carrocería delante y a 1,10 m detrás.
fn bus() -> Vehicle {
    vehicle(vec![Unit {
        length: 12.0,
        width: 2.5,
        front_overhang: 2.6,
        rear_overhang: 3.4,
        height: None,
        corner_chamfer: 0.0,
        body: Vec::new(),
        steer_axle: Some(axle(2.6, 2.1)),
        rear_axle: axle(8.6, 1.9),
        hitch_from_rear_axle: None,
        towed_from_hitch: None,
        rear_steering: None,
    }])
}
/// Del eje delantero del bus al frente, y del eje delantero a la cola.
const NOSE: f64 = 2.6;
const TAIL: f64 = 9.4;
const HALF: f64 = 1.25;

/// Un tractor de 8 m, con 5 m entre ejes y el enganche 0,5 m detrás del trasero,
/// y un semirremolque de 12 m, con su eje a 10 m del enganche y el frente 1 m
/// delante de él. Los dos, de 2,50 m de ancho.
fn rig() -> Vehicle {
    let tractor = Unit {
        length: 8.0,
        width: 2.5,
        front_overhang: 1.0,
        rear_overhang: 2.0,
        height: None,
        corner_chamfer: 0.0,
        body: Vec::new(),
        steer_axle: Some(axle(1.0, 2.0)),
        rear_axle: axle(6.0, 1.8),
        hitch_from_rear_axle: Some(0.5),
        towed_from_hitch: None,
        rear_steering: None,
    };
    let trailer = Unit {
        length: 12.0,
        front_overhang: 1.0,
        rear_overhang: 1.0,
        steer_axle: None,
        rear_axle: axle(11.0, 1.8),
        hitch_from_rear_axle: None,
        towed_from_hitch: Some(10.0),
        ..tractor.clone()
    };
    vehicle(vec![tractor, trailer])
}

fn drive(v: &Vehicle, start: Pose, segments: &[Segment]) -> Vec<Frame> {
    let path = Path {
        start,
        segments: segments.to_vec(),
    };
    simulate(v, &path, STEP)
}

fn straight(length: f64) -> Segment {
    Segment::Straight { length }
}

fn arc(radius: f64, sweep: f64) -> Segment {
    Segment::Arc { radius, sweep }
}

/// El punto `(ahead, left)` de los ejes de `start`, en el dibujo.
fn place(start: Pose, (ahead, left): Point) -> Point {
    let (s, c) = start.heading.sin_cos();
    (
        start.x + ahead * c - left * s,
        start.y + ahead * s + left * c,
    )
}

/// Un punto del dibujo en los ejes de `start`.
fn seen(start: Pose, p: Point) -> Point {
    let (s, c) = start.heading.sin_cos();
    let (x, y) = (p.0 - start.x, p.1 - start.y);
    (x * c + y * s, -x * s + y * c)
}

fn wall(start: Pose, points: &[Point]) -> Obstacle {
    Obstacle {
        points: points.iter().map(|&p| place(start, p)).collect(),
        radius: 0.0,
    }
}

fn post(start: Pose, at: Point, radius: f64) -> Obstacle {
    Obstacle {
        points: vec![place(start, at)],
        radius,
    }
}

fn dist(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

#[track_caller]
fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "{got} / {want}");
}

#[track_caller]
fn close_to(got: Point, want: Point) {
    assert!(dist(got, want) < 1e-6, "{got:?} / {want:?}");
}

/// La distancia menor, y que sus dos puntos están a esa distancia.
#[track_caller]
fn nearest(check: &Check) -> Nearest {
    let nearest = check.nearest.expect("una distancia menor");
    let apart = dist(nearest.on_vehicle, nearest.on_obstacle);
    assert!((apart - nearest.distance.abs()).abs() < 1e-6, "{nearest:?}");
    nearest
}

/// Un muro paralelo a un recto, a 0,40 m del costado: de la esquina de la cola a
/// la del frente mide eso, y se marca desde donde entra en el arco de la
/// separación de una hasta donde sale del de la otra.
#[test]
fn a_wall_beside_a_straight_run_is_measured_from_the_side() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let side = wall(start, &[(-30.0, HALF + 0.4), (80.0, HALF + 0.4)]);
        for (gap, reach) in [(0.0, None), (0.39, None), (0.5, Some(0.5 - TOUCH))] {
            let check = footprint.check(Against::Body, std::slice::from_ref(&side), gap);
            let nearest = nearest(&check);
            close(nearest.distance, 0.4);
            close(seen(start, nearest.on_vehicle).1, HALF);
            close(seen(start, nearest.on_obstacle).1, HALF + 0.4);
            assert!(check.touched.is_empty());
            let Some(reach) = reach else {
                assert!(check.near.is_empty(), "{gap}: {:?}", check.near);
                continue;
            };
            let ahead = f64::sqrt(reach * reach - 0.4 * 0.4);
            let [run] = &check.near[..] else {
                panic!("{:?}", check.near);
            };
            close_to(run[0], place(start, (-TAIL - ahead, HALF + 0.4)));
            let end = place(start, (50.0 + NOSE + ahead, HALF + 0.4));
            close_to(run[run.len() - 1], end);
        }
    }
}

/// Un poste entero dentro de la huella: se mete lo que le falta hasta el costado
/// más cercano, más su radio.
#[test]
fn a_post_wholly_inside_the_sweep() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        for radius in [0.0, 0.15] {
            let check = footprint.check(Against::Body, &[post(start, (20.0, 0.5), radius)], 0.3);
            assert_eq!(check.touched, [vec![place(start, (20.0, 0.5))]]);
            assert!(check.near.is_empty());
            let nearest = nearest(&check);
            close(nearest.distance, -(HALF - 0.5 + radius));
            close_to(seen(start, nearest.on_vehicle), (20.0, HALF));
            close_to(seen(start, nearest.on_obstacle), (20.0, 0.5 - radius));
            // En esa postura el poste está bajo la carrocería, a esa distancia de
            // su costado o más de su frente y de su cola.
            let front = frames[nearest.frame].s + NOSE;
            assert!(
                (20.75 - 1e-6..=20.0 + 12.0 - 0.75).contains(&front),
                "{front}"
            );
        }
    }
}

/// Un muro que cruza la huella entero: se toca de lado a lado, queda cerca a los
/// dos lados, y se mete todo el ancho que cruza.
#[test]
fn a_wall_right_across_the_sweep() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let across = wall(start, &[(20.0, -5.0), (20.0, 5.0)]);
        let check = footprint.check(Against::Body, &[across], 0.3);
        let [run] = &check.touched[..] else {
            panic!("{:?}", check.touched);
        };
        assert_eq!(run.len(), 2);
        close_to(seen(start, run[0]), (20.0, -HALF - TOUCH));
        close_to(seen(start, run[1]), (20.0, HALF + TOUCH));
        let near = HALF + 0.3 - TOUCH;
        let ends: Vec<(f64, f64)> = check
            .near
            .iter()
            .map(|run| (seen(start, run[0]).1, seen(start, run[1]).1))
            .collect();
        assert_eq!(ends.len(), 2);
        for ((from, to), (a, b)) in ends
            .into_iter()
            .zip([(-near, -HALF - TOUCH), (HALF + TOUCH, near)])
        {
            close(from, a);
            close(to, b);
        }
        let nearest = nearest(&check);
        close(nearest.distance, -2.0 * HALF);
        let ends = [nearest.on_obstacle, nearest.on_vehicle].map(|p| seen(start, p));
        close(ends[0].1.abs(), HALF);
        close_to(ends[1], (20.0, -ends[0].1));
    }
}

/// El que cruza el frente donde el recorrido termina, o la cola donde parte, se mete lo
/// que queda detrás de él: un camión que retrocede hasta pasar 10 cm un andén se mete 10
/// cm, y no su ancho. Más adentro, el ancho queda más a mano.
#[test]
fn a_wall_across_the_end_of_the_run_goes_in_what_is_past_it() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        for past in [0.0, 0.0003, 0.1, 1.5, 2.4, 2.6, 6.0] {
            for at in [50.0 + NOSE - past, past - TAIL] {
                let across = wall(start, &[(at, -5.0), (at, 5.0)]);
                let check = footprint.check(Against::Body, &[across], 0.0);
                close(nearest(&check).distance, -f64::min(past, 2.0 * HALF));
            }
        }
    }
}

/// El que queda un poco sesgado entra por el frente, o por la cola, y sale por un costado:
/// también se mete lo que queda pasado de él, y no lo que le falta hasta ese costado, que
/// puede ser todo el ancho. Si el costado le queda más a mano, hasta él.
#[test]
fn a_wall_askew_at_the_end_of_the_run_goes_in_what_is_past_it() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let depth = |against: Against, points: &[Point]| {
            nearest(&footprint.check(against, &[wall(start, points)], 0.0)).distance
        };
        // El frente y la cola: hasta dónde llegan, y sus esquinas izquierdas.
        for (against, at, ahead, left) in [
            (Against::Body, 50.0 + NOSE, 1.0, HALF),
            (Against::Body, -TAIL, -1.0, HALF),
            (Against::Wheels, 50.5, 1.0, 1.2),
            (Against::Wheels, -6.5, -1.0, 1.1),
        ] {
            for (degrees, past) in [(0.5, 0.02), (2.0, 0.05), (5.0, 0.2), (5.0, 0.01)] {
                // Esa esquina lo pasa eso, y la derecha no llega.
                let slope = f64::to_radians(degrees).tan();
                let line = |y: f64| (at - ahead * (past - (left - y) * slope), y);
                // Uno corto se corre también a través de él, que es algo menos.
                let least = past * f64::to_radians(degrees).cos();
                for by in [3.0, 9.0] {
                    let got = depth(against, &[line(-by), line(by)]);
                    let what = format!("{degrees}°, {past}, {by}: {got}");
                    assert!((-past - 1e-6..=-least + 1e-6).contains(&got), "{what}");
                }
            }
        }
        // Entra por el frente, sigue 20 m a lo largo y sale por la izquierda.
        let along = [(60.0, 0.9), (32.0, 0.9), (32.0, 4.0)];
        close(depth(Against::Body, &along), 0.9 - HALF);
    }
}

/// Al dar la vuelta en tres movimientos, la nariz de un camión pasa de un muro donde cambia de
/// sentido. El muro entra por el costado izquierdo de la ida y sale por el derecho de la marcha
/// atrás, que ahí miran a unos 90° uno del otro: va de lado a lado, y se mete lo que la nariz lo
/// pasa, y no lo que le falta hasta uno de los dos.
#[test]
fn a_wall_the_nose_goes_past_where_it_turns_back() {
    let v = common::vehicle("aashto-su-9");
    let unit = &v.units[0];
    let ahead = unit.rear_axle.position;
    let half = unit.width / 2.0;
    for (start, side) in [(ORIGIN, 1.0), (FAR, -1.0)] {
        for turned in [0.7, 0.9, 1.1, 1.3] {
            let go = [
                straight(15.0),
                arc(v.min_front_axle_radius(), side * turned),
            ];
            let back = Segment::Reverse {
                length: 7.0,
                curvature: -side / v.min_rear_axle_radius(),
                wheelbase: v.wheelbase(),
                from_steer: steer_after(&v, start, 0.0, &go),
                rear_ratio: 0.0,
                frame: None,
            };
            let frames = drive(&v, start, &[go[0], go[1], back]);
            let footprint = Footprint::new(&v, &frames);
            let cusp = frames.iter().rfind(|f| !f.reverse).unwrap().units[0];
            for degrees in [-10.0, -5.0, 0.0, 5.0, 10.0] {
                // Hacia dónde mira el muro, y la esquina que llega más lejos hacia ahí.
                let (s, c) = (cusp.heading + side * f64::to_radians(degrees)).sin_cos();
                let far = |p: &Point| (p.0 - start.x) * c + (p.1 - start.y) * s;
                let corners = frames
                    .iter()
                    .flat_map(|f| [half, -half].map(|left| f.units[0].world_point(ahead, left)));
                let last = corners.max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                for past in [0.05, 0.3, 0.8] {
                    let at =
                        |along: f64| (last.0 - past * c - along * s, last.1 - past * s + along * c);
                    let line = Obstacle {
                        points: vec![at(-30.0), at(30.0)],
                        radius: 0.0,
                    };
                    let got = nearest(&footprint.check(Against::Body, &[line], 0.0)).distance;
                    let what = format!("{side}, {turned} rad, {degrees}°, {past}: {got}");
                    assert!((-1.02 * past - 0.01..=-0.5 * past).contains(&got), "{what}");
                }
            }
        }
    }
}

/// Donde un automóvil da la vuelta en tres movimientos se cruzan muchas pasadas, y el costado
/// por donde sale una línea se puede perder al seguirlo desde una punta y no desde la otra. El
/// número no depende de hacia dónde va dibujada.
#[test]
fn a_line_across_a_turn_in_three_moves_says_the_same_drawn_backwards() {
    let v = common::vehicle("aashto-p");
    let lock = 0.93 * v.max_steer;
    let radius = v.wheelbase() / lock.sin();
    let turn = |from_steer: f64, to_steer: f64| Segment::Pivot {
        from_steer,
        to_steer,
        turn: to_steer - from_steer,
    };
    for (first, back, last, points) in [
        (
            0.828,
            5.62,
            1.376,
            [(-3.67, -1.7), (0.45, 1.84), (-2.52, 4.17)],
        ),
        (
            1.109,
            3.54,
            1.442,
            [(1.64, 8.12), (2.42, 5.25), (-1.66, 2.9)],
        ),
    ] {
        let go = [straight(12.0), turn(0.0, lock), arc(radius, first)];
        let back = Segment::Reverse {
            length: back,
            curvature: 1.0 / (1.1 * v.min_rear_axle_radius()),
            wheelbase: v.wheelbase(),
            from_steer: lock,
            rear_ratio: 0.0,
            frame: None,
        };
        let to = steer_after(&v, ORIGIN, 0.0, &[go[0], go[1], go[2], back]);
        let more = [back, turn(to, lock), arc(radius, last), turn(lock, 0.0)];
        let frames = drive(&v, ORIGIN, &[&go[..], &more, &[straight(20.0)]].concat());
        let footprint = Footprint::new(&v, &frames);
        let line = points.map(|(x, y): Point| (12.0 + x, y));
        let mut back = line;
        back.reverse();
        for against in [Against::Wheels, Against::Body] {
            let depth = |points: &[Point]| {
                nearest(&footprint.check(against, &[wall(ORIGIN, points)], 0.0)).distance
            };
            let (a, b) = (depth(&line), depth(&back));
            assert!((a - b).abs() < 0.02, "{against:?} {line:?}: {a} / {b}");
        }
    }
}

/// `obstacle` corrido lo que dice `nearest`, hacia donde lo dice, y un pelo más.
fn moved(obstacle: &Obstacle, nearest: &Nearest) -> Obstacle {
    let (from, to) = (nearest.on_obstacle, nearest.on_vehicle);
    let by = 1.0 + 0.001 / dist(from, to);
    let (x, y) = (by * (to.0 - from.0), by * (to.1 - from.1));
    Obstacle {
        points: obstacle.points.iter().map(|p| (p.0 + x, p.1 + y)).collect(),
        radius: obstacle.radius,
    }
}

/// El contorno de una caja de `long` por `wide` m, de lado a lo largo de la marcha,
/// con su centro en `at`.
fn ring(start: Pose, at: Point, long: f64, wide: f64) -> Obstacle {
    let (a, b) = (long / 2.0, wide / 2.0);
    let corners = [(-a, -b), (a, -b), (a, b), (-a, b), (-a, -b)];
    wall(start, &corners.map(|(x, y)| (at.0 + x, at.1 + y)))
}

/// Lo que queda entero dentro de la huella, como un automóvil estacionado, se mete lo
/// que hay que correrlo para que salga entero por un costado. Lo que le falta a cada
/// punto suyo para llegar al borde más cercano es menos: corrido eso, el vehículo lo
/// seguiría tocando.
#[test]
fn what_is_wholly_inside_says_how_far_it_has_to_move() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        for (left, long, wide) in [
            (0.2, 4.4, 1.8),
            (-0.1, 1.0, 1.0),
            (0.0, 0.4, 0.4),
            (0.9, 1.0, 0.4),
        ] {
            let car = ring(start, (20.0, left), long, wide);
            let check = |line: Obstacle| footprint.check(Against::Body, &[line], 0.0);
            let nearest = nearest(&check(car.clone()));
            close(nearest.distance, -(HALF - f64::abs(left) + wide / 2.0));
            assert!(check(moved(&car, &nearest)).touched.is_empty(), "{left}");
        }
    }
}

/// Un camión estacionado de través, que asoma por los dos lados, se corre entero, y no solo
/// lo que tiene adentro. Mide 6,8 m de punta a punta, y da lo mismo hacia dónde vaya el plano.
#[test]
fn what_is_moved_whole_does_not_depend_on_the_heading() {
    for k in 0..8 {
        let start = Pose {
            heading: f64::from(k) * TAU / 16.0,
            ..FAR
        };
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let truck = ring(start, (20.0, 0.6), 2.4, 6.4);
        let check = |line: Obstacle| footprint.check(Against::Body, &[line], 0.0);
        let found = nearest(&check(truck.clone()));
        close(found.distance, -(HALF + 3.2 - 0.6));
        assert!(check(moved(&truck, &found)).touched.is_empty(), "{k}");
    }
}

/// Un muro que solo roza el costado con una punta: se toca, y no se mete nada.
#[test]
fn a_wall_that_only_grazes_the_side() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let tip = wall(start, &[(20.0, HALF), (21.0, HALF + 1.0)]);
        let check = footprint.check(Against::Body, &[tip], 0.0);
        let [run] = &check.touched[..] else {
            panic!("{:?}", check.touched);
        };
        assert!(
            run.len() == 2 && dist(run[0], run[1]) < 2.0 * TOUCH,
            "{run:?}"
        );
        close_to(run[0], place(start, (20.0, HALF)));
        close(nearest(&check).distance, 0.0);
        // Y uno que va pegado al costado se toca en todo su largo.
        let along = wall(start, &[(5.0, HALF), (25.0, HALF)]);
        let check = footprint.check(Against::Body, &[along], 0.0);
        close(dist(check.touched[0][0], check.touched[0][1]), 20.0);
        close(nearest(&check).distance, 0.0);
    }
}

/// Un muro a exactamente la separación pedida no sale marcado, y uno 1 mm más
/// cerca, sí: en recta y junto a la esquina de afuera de un giro.
#[test]
fn a_wall_at_exactly_the_clearance_is_free() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let near = |left: f64| {
            let wall = wall(start, &[(5.0, left), (25.0, left)]);
            footprint.check(Against::Body, &[wall], 0.3)
        };
        let exact = near(HALF + 0.3);
        assert!(exact.near.is_empty() && exact.touched.is_empty());
        close(nearest(&exact).distance, 0.3);
        assert_eq!(near(HALF + 0.299).near.len(), 1);
    }
    // La segunda vuelta de un círculo: al partir, la cola asoma de él.
    let r = 15.0;
    let frames = drive(&bus(), ORIGIN, &[arc(r, 2.1 * TAU)]);
    let second = frames.partition_point(|f| f.s < TAU * r);
    let footprint = Footprint::new(&bus(), &frames[second..]);
    let outer = (6.0 + NOSE).hypot(f64::sqrt(r * r - 36.0) + HALF);
    for k in 0..40 {
        let (s, c) = (PI + f64::from(k) * TAU / 40.0).sin_cos();
        let at = |radius: f64| post(ORIGIN, (radius * c, r + radius * s), 0.0);
        let check = |radius| footprint.check(Against::Body, &[at(radius)], 0.3);
        assert!(check(outer + 0.3).near.is_empty(), "{k}");
        assert_eq!(check(outer + 0.299).near.len(), 1, "{k}");
    }
}

/// Un poste mide hasta su borde, no hasta su centro: puede tocar sin que el
/// centro entre.
#[test]
fn a_post_is_measured_to_its_edge() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let at = |left: f64, radius: f64| {
        footprint.check(Against::Body, &[post(ORIGIN, (30.0, left), radius)], 0.3)
    };
    let free = at(-HALF - 0.45, 0.1);
    close(nearest(&free).distance, 0.35);
    close_to(nearest(&free).on_obstacle, (30.0, -HALF - 0.35));
    close_to(nearest(&free).on_vehicle, (30.0, -HALF));
    assert!(free.near.is_empty() && free.touched.is_empty());
    let near = at(-HALF - 0.35, 0.1);
    assert_eq!(near.near, [vec![(30.0, -HALF - 0.35)]]);
    let touched = at(-HALF - 0.08, 0.1);
    assert_eq!(touched.touched, [vec![(30.0, -HALF - 0.08)]]);
    assert!(touched.near.is_empty());
    close(nearest(&touched).distance, -0.02);
    close_to(nearest(&touched).on_obstacle, (30.0, -HALF + 0.02));
}

/// Una línea con ancho justo sobre el borde se mete su medio ancho: el punto de
/// ella queda hacia adentro, y no en el mismo del vehículo, también si el redondeo
/// la deja un pelo afuera.
#[test]
fn a_wide_line_right_on_the_edge_goes_in_by_half_its_width() {
    for k in 0..12 {
        let turn = f64::from(k);
        let start = Pose {
            x: 100.3 * turn,
            y: -70.7 * turn,
            heading: 0.7 * turn,
        };
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        // El costado, y las esquinas de la cola y de una rueda trasera al partir.
        for (against, at) in [
            (Against::Body, (20.0, HALF)),
            (Against::Body, (-TAIL, -HALF)),
            (Against::Wheels, (-6.5, 0.8)),
        ] {
            let check = footprint.check(against, &[post(start, at, 0.15)], 0.3);
            let nearest = nearest(&check);
            close(nearest.distance, -0.15);
            // Ese punto lo cubre el vehículo.
            let (ahead, left) = seen(start, nearest.on_obstacle);
            let inside = post(start, (ahead, left), 0.0);
            let inside = footprint.check(against, &[inside], 0.0);
            assert_eq!(inside.touched.len(), 1, "{nearest:?}");
        }
    }
}

/// Una solera la pisan las ruedas, no la carrocería: bajo el voladizo se queda
/// libre, y entre las ruedas también, a lo que las separa de la de atrás.
#[test]
fn a_kerb_is_for_the_wheels_and_a_wall_for_the_body() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let kerb = |left: f64| [wall(ORIGIN, &[(-30.0, left), (80.0, left)])];
    let under = footprint.check(Against::Wheels, &kerb(1.23), 0.0);
    close(nearest(&under).distance, 0.03);
    assert!(under.touched.is_empty());
    close(
        nearest(&footprint.check(Against::Body, &kerb(1.23), 0.0)).distance,
        -0.02,
    );
    // El borde de adentro de la rueda de atrás, a 0,80 m del eje.
    let between = footprint.check(Against::Wheels, &kerb(0.0), 0.0);
    close(nearest(&between).distance, 0.8);
    // Pisada por las dos ruedas del costado: de donde parte la de atrás a donde
    // termina la de adelante, y se mete hasta la mitad de la delantera.
    let on = footprint.check(Against::Wheels, &kerb(-1.05), 0.0);
    let [run] = &on.touched[..] else {
        panic!("{:?}", on.touched);
    };
    close_to(run[0], (-6.5 - TOUCH, -1.05));
    close_to(run[1], (50.5 + TOUCH, -1.05));
    close(nearest(&on).distance, -0.15);
}

/// Una rueda que pasa al otro lado de una solera se mete hasta su costado de
/// afuera, y la solera se marca de un cruce al otro, también donde le queda al
/// vehículo entre las ruedas y ninguna la toca. Da lo mismo que venga entera, en
/// trozos o con las puntas a unos centímetros.
#[test]
fn a_wheel_that_goes_over_a_kerb_says_how_far() {
    // El costado de afuera de la rueda delantera va a 1,20 m, y el de la trasera,
    // a 1,10 m; la solera se mete hasta 0,40 m del eje de la carrocería.
    let points = [(10.0, -3.0), (16.0, -0.4), (20.0, -0.4), (26.0, -3.0)];
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let whole = vec![wall(start, &points)];
        let parts: Vec<Obstacle> = points.windows(2).map(|w| wall(start, w)).collect();
        let backwards = parts.iter().rev().map(|part| Obstacle {
            points: part.points.iter().rev().copied().collect(),
            radius: 0.0,
        });
        let short = |(a, b): (Point, Point)| {
            let by = 0.02 / dist(a, b);
            let at = |t: f64| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
            [at(by), at(1.0 - by)]
        };
        let loose = points.windows(2).map(|w| wall(start, &short((w[0], w[1]))));
        for (kerb, missing) in [
            (whole, 0.0),
            (parts.clone(), 0.0),
            (backwards.collect(), 0.0),
            (loose.collect(), 0.08),
        ] {
            let check = footprint.check(Against::Wheels, &kerb, 0.0);
            let nearest = nearest(&check);
            close(nearest.distance, -0.8);
            close(seen(start, nearest.on_vehicle).1, -1.2);
            close(seen(start, nearest.on_obstacle).1, -0.4);
            assert!(check.near.is_empty());
            // De donde entra a donde sale: dos lados inclinados y el recto.
            let slope = dist((10.0, -3.0), (16.0, -0.4)) / 2.6;
            let marked: f64 = check
                .touched
                .iter()
                .flat_map(|run| run.windows(2))
                .map(|w| dist(w[0], w[1]))
                .sum();
            let want = 2.0 * (0.8 + TOUCH) * slope + 4.0 - missing;
            assert!((marked - want).abs() < 0.002, "{marked} / {want}");
        }
    }
}

/// Donde un eje parte, lo que se mete una solera se mide igual hasta el costado de afuera de
/// su rueda, aunque termine un poco más atrás, donde ya no hay más que lo que queda entre él y
/// el siguiente. También con gemelas, que son más anchas.
#[test]
fn a_kerb_where_an_axle_sets_off_goes_in_to_the_outer_side_of_its_wheel() {
    let mut twin = rig();
    for unit in &mut twin.units {
        (unit.rear_axle.track, unit.rear_axle.tyre_width) = (1.4, 0.7);
    }
    for v in [rig(), twin] {
        for start in [ORIGIN, FAR] {
            let frames = drive(&v, start, &[straight(3.0)]);
            let footprint = Footprint::new(&v, &frames);
            for side in [1.0, -1.0] {
                // Las traseras del tractor llegan a 1,05 m, y parten a 5,50 m del eje delantero.
                let kerb = wall(start, &[(-2.9, 1.65 * side), (-5.6, -0.95 * side)]);
                let nearest = nearest(&footprint.check(Against::Wheels, &[kerb], 0.0));
                close(nearest.distance, -1.05 - 0.95);
            }
        }
    }
}

/// Si gira las ruedas detenido antes de partir, ese costado es el de la rueda ya girada: el
/// neumático de adelante queda más afuera que en recto.
#[test]
fn a_kerb_where_a_wheel_turns_on_the_spot_goes_in_to_its_turned_side() {
    let click = Click { x: 9.0, y: 8.0 };
    let (Solved::Segments(segments) | Solved::Clamped { segments, .. }) =
        stop_and_steer(&bus(), ORIGIN, 0.0, click, None)
    else {
        panic!("sin solución");
    };
    let frames = drive(&bus(), ORIGIN, &segments);
    let (from, to) = frames[0].pivot.expect("gira detenido");
    assert!(from == 0.0 && to > 0.3);
    // La pisa la rueda trasera derecha, que parte más atrás, y se va hacia afuera junto a la
    // delantera, a 1,5 m de su eje.
    let kerb = wall(ORIGIN, &[(-5.2, -1.0), (-1.5, -1.0), (-1.5, -3.0)]);
    let check = Footprint::new(&bus(), &frames).check(Against::Wheels, &[kerb], 0.0);
    // El costado: de la trasera a la esquina de atrás de la delantera, girada lo suyo.
    let turned = f64::atan2(6.0 * to.tan(), 6.0 + 1.05 * to.tan());
    let (s, c) = turned.sin_cos();
    let front = (-0.5 * c + 0.15 * s, -1.05 - 0.5 * s - 0.15 * c);
    let deep = to_side((-1.5, -1.0), (-5.5, -1.1), front);
    let nearest = nearest(&check);
    assert!(deep > 0.3, "{deep}");
    assert!(
        (nearest.distance + deep).abs() < 0.01,
        "{nearest:?} / {deep}"
    );
}

/// Y donde termina, hasta el suyo, aunque le quede más a mano el de otro eje más angosto, que
/// sigue más adelante.
#[test]
fn a_kerb_where_an_axle_stops_goes_in_to_its_own_side() {
    let mut v = bus();
    v.units[0].steer_axle = Some(axle(2.6, 1.5));
    v.units[0].rear_axle = axle(8.6, 2.2);
    for start in [ORIGIN, FAR] {
        let footprint = Footprint::new(&v, &drive(&v, start, &[straight(30.0)]));
        for side in [1.0, -1.0] {
            // Las ruedas de atrás llegan a 1,25 m y paran a 24,50 m; las de adelante, a 0,90.
            let kerb = wall(start, &[(23.0, 3.0 * side), (24.3, -0.5 * side)]);
            let nearest = nearest(&footprint.check(Against::Wheels, &[kerb], 0.0));
            close(nearest.distance, -1.25 - 0.5);
        }
    }
}

/// Con las ruedas de atrás a tope, el eje trasero de una grúa horquilla va casi de
/// costado: el borde de afuera del giro es igual uno de sus costados, y una solera que
/// entra por él se marca entera y se mide hasta él.
#[test]
fn a_kerb_is_measured_to_the_side_of_a_wheel_that_steers_behind() {
    for (id, deep) in [
        ("ficha-portuario-kalmar-drg450", 1.5),
        ("ficha-horquilla-linde-h25d", 0.8),
    ] {
        let v = common::vehicle(id);
        let r = v.min_front_axle_radius();
        let frames = drive(&v, ORIGIN, &[arc(r, 2.1 * TAU)]);
        let steady = frames.partition_point(|f| f.s < TAU * r);
        let footprint = Footprint::new(&v, &frames[steady..]);
        for k in 0..5 {
            let (s, c) = (f64::from(k) * TAU / 5.0).sin_cos();
            let at = |radius: f64| (radius * c, r + radius * s);
            let check =
                |points: &[Point]| footprint.check(Against::Wheels, &[wall(ORIGIN, points)], 0.0);
            // Por dónde pasa la rueda de afuera.
            let outer = 20.0 - nearest(&check(&[at(20.0)])).distance;
            let kerb = check(&[at(outer + 1.0), at(outer - deep)]);
            let off = nearest(&kerb).distance + deep;
            assert!(off.abs() < 0.002, "{id}, {k}: {off}");
            let [run] = &kerb.touched[..] else {
                panic!("{id}, {k}: {:?}", kerb.touched);
            };
            assert!((dist(run[0], run[1]) - deep).abs() < 0.002, "{id}, {k}");
        }
    }
}

/// Lo que pasa entre las ruedas sin que ninguna lo cruce no cuenta, aunque se
/// pise otra solera: una línea suelta, o una isla entera bajo el vehículo. Si a la
/// isla la roza una rueda por dentro, se mete hasta el costado de adentro.
#[test]
fn what_goes_between_the_wheels_is_not_gone_over() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let grazed = wall(ORIGIN, &[(10.0, -1.15), (20.0, -1.15)]);
    let between = wall(ORIGIN, &[(30.0, 0.1), (35.0, 0.1)]);
    let check = footprint.check(Against::Wheels, &[grazed, between], 0.0);
    close(nearest(&check).distance, -0.05);
    assert_eq!(check.touched.len(), 1, "{:?}", check.touched);

    let island = |left: f64| {
        let ring = [(20.0, -0.2), (30.0, -0.2), (30.0, left), (20.0, left)];
        [wall(ORIGIN, &[&ring[..], &ring[..1]].concat())]
    };
    let free = footprint.check(Against::Wheels, &island(0.7), 0.0);
    close(nearest(&free).distance, 0.1);
    assert!(free.touched.is_empty());
    // Las ruedas de la izquierda barren de 0,80 a 1,20 m. También si la isla llega casi
    // al costado de afuera hay que correrla hasta el de adentro.
    for reach in [0.85, 1.0, 1.1, 1.19] {
        let rubbed = footprint.check(Against::Wheels, &island(reach), 0.0);
        close(nearest(&rubbed).distance, 0.8 - reach);
        close(nearest(&rubbed).on_vehicle.1, 0.8);
        // Da lo mismo si viene en cuatro líneas sueltas, a 1 cm una de otra.
        let [ring] = island(reach);
        let sides = ring.points.windows(2).map(|w| {
            let part = 0.005 / dist(w[0], w[1]);
            let at = |t: f64| {
                (
                    w[0].0 + t * (w[1].0 - w[0].0),
                    w[0].1 + t * (w[1].1 - w[0].1),
                )
            };
            wall(ORIGIN, &[at(part), at(1.0 - part)])
        });
        let sides: Vec<Obstacle> = sides.collect();
        let apart = footprint.check(Against::Wheels, &sides, 0.0);
        close(nearest(&apart).distance, 0.8 - reach);
        let left = rubbed
            .touched
            .iter()
            .flatten()
            .all(|p| p.1 >= 0.8 - TOUCH - 1e-9);
        assert!(left, "{:?}", rubbed.touched);
    }
}

/// Una isla que queda entera entre los costados de las ruedas y alguna pisa: si cabe
/// entre las de un lado y las del otro, se mete lo que haya que correrla para dejarla
/// ahí; si no, para sacarla por afuera. Lo que le falta a cada punto suyo para salir de
/// debajo de un neumático es a lo más la mitad del ancho de él.
#[test]
fn an_island_under_the_wheels_says_how_far_it_has_to_move() {
    // Los neumáticos de un lado barren de 0,80 a 1,20 m del eje de la carrocería.
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        for (from, to, want) in [
            (-1.0, 0.7, 1.9),
            (-0.5, 1.15, 1.7),
            (-1.0, 0.2, 0.2),
            (-1.15, 0.0, 0.35),
            (-1.1, -0.9, 0.3),
        ] {
            let island = ring(start, (20.0, (from + to) / 2.0), 6.0, to - from);
            let check = |line: Obstacle| footprint.check(Against::Wheels, &[line], 0.0);
            let nearest = nearest(&check(island.clone()));
            close(nearest.distance, -want);
            assert!(check(moved(&island, &nearest)).touched.is_empty(), "{from}");
        }
    }
}

/// Un refugio de 3 × 2 m en una esquina, debajo del semirremolque, cuyas ruedas lo cruzan:
/// se marca entero, también lo que ninguna pisa. Corrido lo que dice queda libre, y
/// corrido un 5 % menos, no lo queda en ninguna dirección.
#[test]
fn an_island_a_trailer_goes_over_in_a_corner() {
    let v = rig();
    let turn = [straight(12.0), arc(12.0, -FRAC_PI_2), straight(12.0)];
    let frames = drive(&v, ORIGIN, &turn);
    let footprint = Footprint::new(&v, &frames);
    let corner = Pose {
        x: 19.0,
        y: -5.0,
        heading: -FRAC_PI_4,
    };
    let island = ring(corner, (0.0, 0.0), 3.0, 2.0);
    for against in [Against::Wheels, Against::Body] {
        let check = |line: Obstacle| footprint.check(against, &[line], 0.0);
        let whole = check(island.clone());
        let marked = whole.touched.iter().flat_map(|run| run.windows(2));
        close(marked.map(|w| dist(w[0], w[1])).sum(), 10.0);
        let found = nearest(&whole);
        assert!(found.distance < -1.5, "{against:?}: {found:?}");
        let after = check(moved(&island, &found));
        assert!(after.touched.is_empty(), "{against:?}: {found:?}");
        for k in 0..36 {
            let (s, c) = (f64::from(k) * TAU / 36.0).sin_cos();
            let by = -found.distance * [0.95, 0.6, 0.3][k as usize % 3];
            let points = island.points.iter().map(|p| (p.0 + by * c, p.1 + by * s));
            let less = Obstacle {
                points: points.collect(),
                radius: 0.0,
            };
            assert!(!check(less).touched.is_empty(), "{by} de {found:?}");
        }
    }
}

/// Una línea larga bajo las ruedas que sigue al vehículo por una curva se corre en cada
/// lugar hacia su costado, y no entera hacia uno: el borde de una pista de rotonda sobre
/// el que un bus da media vuelta, de punta a punta de su recorrido.
#[test]
fn a_long_line_along_a_curve_goes_in_what_it_has_to_give_way() {
    let r = 15.0;
    let frames = drive(&bus(), ORIGIN, &[arc(r, 2.4 * PI)]);
    let second = frames.partition_point(|f| f.s < TAU * r - 20.0);
    let footprint = Footprint::new(&bus(), &frames[second..]);
    // Por dónde pasa la rueda delantera de afuera, que va de lado a su radio.
    let rear = f64::sqrt(r * r - 36.0);
    let outer = (6f64.hypot(rear + 1.05) + 0.15).hypot(0.5);
    let circle = |radius: f64| {
        let points = (0..=720).map(|k| {
            let (s, c) = (f64::from(k) * TAU / 720.0).sin_cos();
            (radius * c, r + radius * s)
        });
        Obstacle {
            points: points.collect(),
            radius: 0.0,
        }
    };
    let check = footprint.check(Against::Wheels, &[circle(outer - 0.1)], 0.0);
    let got = nearest(&check).distance;
    assert!((-0.11..=-0.09).contains(&got), "{got}");
}

/// La misma solera, en trozos a 3 cm uno de otro y dibujados en los dos sentidos, cede lo
/// mismo: se sigue de uno al siguiente también por el último lado, que mide 4 cm.
#[test]
fn a_long_line_in_pieces_gives_way_like_a_whole_one() {
    let r = 15.0;
    let frames = drive(&bus(), ORIGIN, &[arc(r, 2.4 * PI)]);
    let steady = frames.partition_point(|f| f.s < 0.4 * PI * r);
    let footprint = Footprint::new(&bus(), &frames[steady..]);
    // Más de media vuelta de solera, por donde va la rueda trasera de afuera.
    let radius = f64::sqrt(r * r - 36.0) + 1.0;
    let piece = |k: u32| -> Vec<Point> {
        let turn = 1.2 * PI / 6.0;
        let (from, to) = (f64::from(k) * turn, f64::from(k + 1) * turn - 0.03 / radius);
        let short = 0.04 / radius;
        let middle = (1..12).map(|i| from + f64::from(i) * (to - from) / 12.0);
        let turns = [from, from + short].into_iter().chain(middle);
        let turns = turns.chain([to - short, to]);
        let points = turns.map(|turn| (radius * turn.sin(), r - radius * turn.cos()));
        points.collect()
    };
    let whole = Obstacle {
        points: (0..6).flat_map(piece).collect(),
        radius: 0.0,
    };
    let parts = |k: u32| {
        let mut points = piece(k);
        if k % 2 == 1 {
            points.reverse();
        }
        Obstacle {
            points,
            radius: 0.0,
        }
    };
    let parts: Vec<Obstacle> = (0..6).map(parts).collect();
    let deep = |lines: &[Obstacle]| {
        let check = footprint.check(Against::Wheels, lines, 0.0);
        nearest(&check).distance
    };
    let (whole, parts) = (deep(&[whole]), deep(&parts));
    assert!(
        whole > -1.5 && (parts - whole).abs() < 0.01,
        "{parts} / {whole}"
    );
}

/// La solera de una esquina que un cargador de bastidor articulado pisa de punta a punta: cede
/// en cada lugar hacia su costado, lo que se mete su punto más hondo, y da lo mismo hacia dónde
/// vaya dibujada. Seguido desde una sola punta, el costado puede perderse por el camino.
#[test]
fn a_long_kerb_under_a_loader_says_the_same_drawn_backwards() {
    let v = common::vehicle("ficha-cargador-cat-950gc");
    let (first, r, off) = (10.533, 8.534, 1.182);
    let frames = drive(
        &v,
        ORIGIN,
        &[straight(first), arc(r, FRAC_PI_2), straight(14.0)],
    );
    let footprint = Footprint::new(&v, &frames);
    let mut kerb = vec![(-7.2, off)];
    kerb.extend((0..=22).map(|k| {
        let (s, c) = (f64::from(k) * FRAC_PI_2 / 22.0).sin_cos();
        (first + (r - off) * s, r - (r - off) * c)
    }));
    kerb.push((first + r - off, r + 13.1));
    let depth = |points: &[Point]| {
        nearest(&footprint.check(Against::Wheels, &[wall(ORIGIN, points)], 0.0)).distance
    };
    let there = depth(&kerb);
    kerb.reverse();
    let back = depth(&kerb);
    assert!((there - back).abs() < 0.002, "{there} / {back}");
    assert!((-0.33..-0.3).contains(&there), "{there}");
}

/// Lo que se mete un muro se mide hacia el costado por donde sale, y no hasta otro borde
/// que mire hacia allá del lado contrario: el de adentro de una rueda que va separada de
/// la carrocería, o el de otra pasada del mismo recorrido, con un hueco entre las dos.
#[test]
fn a_wall_is_measured_toward_the_side_it_leaves_by() {
    let from_the_left = |footprint: &Footprint, tip: f64| {
        let wall = wall(ORIGIN, &[(20.0, 5.0), (20.0, tip)]);
        nearest(&footprint.check(Against::Body, &[wall], 0.0))
    };
    // Las delanteras, de 1,30 a 1,60 m del eje; el costado, a 1,25 m.
    let mut wide = bus();
    let axle = wide.units[0].steer_axle.as_mut().unwrap();
    axle.track = 2.9;
    let footprint = Footprint::new(&wide, &drive(&wide, ORIGIN, &[straight(50.0)]));
    for tip in [0.5, 0.0, -0.5, -0.9, -1.2] {
        let nearest = from_the_left(&footprint, tip);
        close(nearest.distance, tip - 1.6);
        close_to(nearest.on_vehicle, (20.0, 1.6));
    }
    // Otra pasada a 3 m, con 0,50 m entre las dos.
    let at = |y: f64| {
        let start = Pose { y, ..ORIGIN };
        Footprint::new(&bus(), &drive(&bus(), start, &[straight(50.0)]))
    };
    let both = Footprint::joined([at(0.0), at(-3.0)]);
    for tip in [0.5, 0.0, -0.5, -0.9, -1.2] {
        close(from_the_left(&both, tip).distance, tip - HALF);
    }
}

/// Donde se cruzan dos pasadas, el borde dobla de un costado de una a uno de la otra. Un
/// muro que entra por el costado de adentro de un giro, y llega casi a la esquina que hace
/// el de afuera con otra pasada, se mide hasta el de adentro, y no hasta ella.
#[test]
fn a_wall_is_not_measured_to_the_corner_of_two_passes() {
    let r = 15.0;
    let frames = drive(&bus(), ORIGIN, &[arc(r, 1.5 * TAU)]);
    let steady = &frames[frames.partition_point(|f| f.s < PI * r)..];
    let rear = f64::sqrt(r * r - 36.0);
    let tyre = (6f64.hypot(rear + 1.05) + 0.15).hypot(0.5);
    for (against, half, inner, outer) in [
        (
            Against::Body,
            HALF,
            rear - HALF,
            (6.0 + NOSE).hypot(rear + HALF),
        ),
        (Against::Wheels, 1.2, rear - 1.1, tyre),
    ] {
        // La otra llega de afuera, cada vez 7 mm más allá: el último lado del borde del giro
        // antes de la esquina mide de nada a 6 cm.
        for k in 0..30 {
            let x = 8.0 + 0.007 * f64::from(k);
            let up = Pose {
                x,
                y: -40.0,
                heading: FRAC_PI_2,
            };
            let up = drive(&bus(), up, &[straight(48.0)]);
            let both = [steady, &up].map(|frames| Footprint::new(&bus(), frames));
            let both = Footprint::joined(both);
            let turn = ((x - half) / outer).asin() - 0.15 / outer;
            let at = |radius: f64| (radius * turn.sin(), r - radius * turn.cos());
            let wall = wall(ORIGIN, &[at(inner - 2.0), at(outer - 0.3)]);
            let found = nearest(&both.check(against, &[wall], 0.0));
            let off = found.distance + outer - 0.3 - inner;
            assert!((-0.012..0.002).contains(&off), "{against:?} {k}: {found:?}");
        }
    }
}

/// Un muro que entra por abajo y termina junto a la esquina de arriba de dos pasadas que se
/// cruzan se mide hacia abajo: el costado de la segunda que nace en esa esquina da casi de
/// través, y para llegar a él habría que subir.
#[test]
fn a_wall_is_not_measured_away_from_the_side_it_leaves_by() {
    for start in [ORIGIN, FAR] {
        let pass = |(x, y): Point, turn: f64| {
            let at = place(start, (x, y));
            let start = Pose {
                x: at.0,
                y: at.1,
                heading: start.heading + turn,
            };
            Footprint::new(&bus(), &drive(&bus(), start, &[straight(50.0)]))
        };
        for (against, half) in [(Against::Body, HALF), (Against::Wheels, 1.2)] {
            for degrees in [80.0f64, 88.0, 90.0, 92.0, 100.0, 115.0, 130.0] {
                // La segunda sube, y cruza el eje de la primera a los 25 m.
                let turn = degrees.to_radians();
                let (s, c) = turn.sin_cos();
                let up = pass((25.0 - 25.0 * c, -25.0 * s), turn);
                let both = Footprint::joined([pass((0.0, 0.0), 0.0), up]);
                // Las esquinas a la izquierda de la segunda: la de arriba y la de abajo.
                let above = 25.0 + half * (1.0 - c) / s * c - half * s;
                let below = 25.0 - half * (1.0 + c) / s * c - half * s;
                let tip = (above + 0.45, half - 0.25);
                let wall = wall(start, &[(above - 6.0, -4.0), tip]);
                let found = nearest(&both.check(against, &[wall], 0.0));
                let off = found.distance + dist(tip, (tip.0.min(below), -half));
                assert!(off.abs() < 1e-3, "{against:?} {degrees}°: {found:?}");
                close(seen(start, found.on_vehicle).1, -half);
            }
        }
    }
}

/// Un muro que cruza una pasada de arriba abajo y termina bajo otra que se le junta en ángulo
/// se mete el ancho de la primera, también si del último metro el medio ya está bajo la
/// segunda, que tiene más cerca la esquina de las dos: el costado se sigue hasta donde cambia.
#[test]
fn a_wall_that_ends_under_a_second_pass_goes_in_the_width_of_the_first() {
    for start in [ORIGIN, FAR] {
        let pass = |(x, y): Point, turn: f64| {
            let at = place(start, (x, y));
            let start = Pose {
                x: at.0,
                y: at.1,
                heading: start.heading + turn,
            };
            Footprint::new(&bus(), &drive(&bus(), start, &[straight(50.0)]))
        };
        for (degrees, beyond) in [(25.0f64, 0.6), (50.0, 1.2)] {
            // La segunda sube, y cruza el eje de la primera a los 30 m.
            let turn = degrees.to_radians();
            let (s, c) = turn.sin_cos();
            let up = pass((30.0 - 30.0 * c, -30.0 * s), turn);
            let both = Footprint::joined([pass((0.0, 0.0), 0.0), up]);
            for (against, half) in [(Against::Body, HALF), (Against::Wheels, 1.2)] {
                let corner = 30.0 - half * (1.0 + c) / s * c - half * s;
                let x = corner + beyond;
                let wall = wall(start, &[(x, 4.0), (x, 1.01 - 2.0 * half - 0.27)]);
                let deep = -nearest(&both.check(against, &[wall], 0.0)).distance;
                let width = 2.0 * half;
                assert!(
                    (width - 0.06..width + 0.08).contains(&deep),
                    "{against:?} {degrees}°: {deep}"
                );
            }
        }
    }
}

/// Donde dos pasadas se cruzan de través, el costado de una no sigue en ninguno de los de la
/// otra. Una casa que asoma entre las dos, y que entra y sale por el mismo costado de una,
/// llega bajo la otra: el número dice lo que hay que correrla para que quede libre de ambas.
#[test]
fn a_house_on_the_corner_of_two_crossing_passes() {
    for start in [ORIGIN, FAR] {
        let pass = |(x, y): Point, turn: f64| {
            let at = place(start, (x, y));
            let start = Pose {
                x: at.0,
                y: at.1,
                heading: start.heading + turn,
            };
            Footprint::new(&bus(), &drive(&bus(), start, &[straight(50.0)]))
        };
        for degrees in [84.0f64, 90.0, 96.0] {
            // La segunda sube, y cruza el eje de la primera a los 25 m.
            let turn = degrees.to_radians();
            let (s, c) = turn.sin_cos();
            let up = pass((25.0 - 25.0 * c, -25.0 * s), turn);
            let both = Footprint::joined([pass((0.0, 0.0), 0.0), up]);
            let corners = [(22.9, 4.6), (25.3, 4.9), (26.7, -0.8), (24.6, -0.9)];
            let corners = corners.map(|(x, y)| (x + y * c / s, y));
            let house = wall(start, &[&corners[..], &corners[..1]].concat());
            for against in [Against::Body, Against::Wheels] {
                let check = |line: Obstacle| both.check(against, &[line], 0.0);
                let found = nearest(&check(house.clone()));
                // Con 1 cm de juego: puede salir de sesgo, y 1 mm no la aparta lo que mide `TOUCH`.
                let (from, to) = (found.on_obstacle, found.on_vehicle);
                let by = 1.0 + 0.01 / dist(from, to);
                let (x, y) = (by * (to.0 - from.0), by * (to.1 - from.1));
                let points = house.points.iter().map(|p| (p.0 + x, p.1 + y));
                let points = points.collect();
                let after = check(Obstacle {
                    points,
                    ..house.clone()
                });
                let free = after.touched.is_empty();
                assert!(free, "{against:?} {degrees}°: {found:?}");
            }
        }
    }
}

/// Una casa que asoma entre dos pasadas que se cruzan se corre en diagonal, y el número es el
/// de la mejor dirección: a 5° una de otra, ninguna pide un 5 % menos.
#[test]
fn a_house_between_two_passes_is_moved_the_shortest_way() {
    let pass = |start: Pose| Footprint::new(&bus(), &drive(&bus(), start, &[straight(50.0)]));
    let up = Pose {
        x: 25.0,
        y: -25.0,
        heading: FRAC_PI_2,
    };
    let both = Footprint::joined([pass(ORIGIN), pass(up)]);
    // Lo que se mete en la que sube y lo que se mete en la otra.
    for (across, below) in [(2.0, 1.53), (1.5, 1.95), (0.9, 2.1), (1.7, 1.7)] {
        let (x, y) = (25.0 - HALF + across, HALF - below);
        let corners = [(x, y), (x, y + 3.0), (x - 2.6, y + 3.0), (x - 2.6, y)];
        let house = wall(ORIGIN, &[&corners[..], &corners[..1]].concat());
        let found = nearest(&both.check(Against::Body, &[house], 0.0));
        let part = -found.distance / f64::hypot(across, below);
        assert!((0.999..1.05).contains(&part), "{across} {below}: {found:?}");
    }
}

/// Una solera que corre a lo largo bajo una rueda, y no sale por ningún costado, se
/// mete hasta el de afuera de esa rueda, aunque el de adentro quede más cerca: es lo
/// que la rueda va por la vereda.
#[test]
fn a_kerb_along_under_a_wheel_goes_in_to_its_outer_side() {
    // Las ruedas delanteras van de 0,90 a 1,20 m del eje de la carrocería, y las
    // traseras, de 0,80 a 1,10 m.
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        for side in [1.0, -1.0] {
            for (from, to) in [(-30.0, 80.0), (10.0, 20.0)] {
                for off in [1.15, 1.1, 0.95, 0.85] {
                    // Con un vértice a 2 cm de cada punta, que no la cierra.
                    let along = [from, from + 0.02, to - 0.02, to];
                    let kerb = wall(start, &along.map(|x| (x, side * off)));
                    let nearest = nearest(&footprint.check(Against::Wheels, &[kerb], 0.0));
                    close(nearest.distance, off - 1.2);
                    close(seen(start, nearest.on_vehicle).1, side * 1.2);
                }
            }
        }
    }
}

/// Las barras de una rejilla tienen la punta junto a la de la barra de al lado, pero no es la
/// misma línea que sigue: cada una se mete lo que hay que correrla, como si fuera sola.
#[test]
fn the_bars_of_a_grate_are_not_one_line() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let bar = |x: f64| wall(ORIGIN, &[(x, -3.4), (x, 2.6)]);
    for against in [Against::Body, Against::Wheels] {
        let depth = |lines: &[Obstacle]| nearest(&footprint.check(against, lines, 0.0)).distance;
        let one = depth(&[bar(20.0)]);
        let grate: Vec<Obstacle> = (0..300).map(|k| bar(20.0 + 0.04 * f64::from(k))).collect();
        let all = depth(&grate);
        assert!(
            one < -3.7 && (all - one).abs() < 0.02,
            "{against:?}: {all} / {one}"
        );
    }
}

/// Lo que cruza la huella de lado a lado se mete lo mismo entero que en trozos: una solera
/// corta se corre con los que le quedan afuera, y de una larga, solo lo que tiene adentro.
#[test]
fn a_line_in_pieces_is_moved_like_a_whole_one() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let footprint = Footprint::new(&bus(), &frames);
        let bent = |k: u32| {
            let (s, c) = (-0.5 + 1.6 * f64::from(k) / 12.0).sin_cos();
            (20.0 + 4.0 * c, 4.0 * s)
        };
        let long = |k: u32| (25.0, 5.0 * f64::from(k) - 30.0);
        let bent: Vec<Point> = (0..=12).map(bent).collect();
        let long: Vec<Point> = (0..=12).map(long).collect();
        for against in [Against::Body, Against::Wheels] {
            let depth = |lines: &[Obstacle]| -> f64 {
                nearest(&footprint.check(against, lines, 0.0)).distance
            };
            for (name, points) in [("en arco", &bent), ("larga", &long)] {
                let whole = depth(&[wall(start, points)]);
                let parts = points.windows(2).map(|side| wall(start, side));
                let parts = depth(&parts.collect::<Vec<_>>());
                assert!(
                    (parts - whole).abs() < 1e-6,
                    "{against:?}, {name}: {parts} / {whole}"
                );
            }
        }
    }
}

/// Una solera dibujada dos veces, una encima de la otra, no da una vuelta: sigue abierta, y
/// tiene que quedar por fuera de la rueda, no entre ella y la del otro lado. Tampoco la
/// cierran un poste en cada punta, ni una polilínea cerrada que vuelve sobre sí misma. Y
/// da lo mismo si las dos no tienen los mismos vértices.
#[test]
fn a_kerb_drawn_twice_is_not_an_island() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let (a, middle, b) = ((10.0, 0.85), (14.0, 0.85), (20.0, 0.85));
    let kerbs = |lines: &[&[Point]]| -> Vec<Obstacle> {
        lines.iter().map(|points| wall(ORIGIN, points)).collect()
    };
    let posts = [a, b].map(|end| post(ORIGIN, end, 0.0));
    let [less, more] = [-1e-9, 1e-9].map(|by| [a, b].map(|(x, y)| (x, y + 5e-7 + by)));
    let ends = [(10.02, 0.85), (12.0, 0.85), (18.0, 0.85), (19.98, 0.85)];
    for (how, lines) in [
        ("una vez", kerbs(&[&[a, b]])),
        ("dos veces", kerbs(&[&[a, b], &[a, b]])),
        ("al revés", kerbs(&[&[a, b], &[b, a]])),
        ("tres veces", kerbs(&[&[a, b], &[a, b], &[a, b]])),
        (
            "y en trozos",
            kerbs(&[&[a, middle], &[a, middle, b], &[middle, b]]),
        ),
        ("de vuelta", kerbs(&[&[a, b, a]])),
        ("con un vértice más", kerbs(&[&[a, b], &[a, middle, b]])),
        (
            "y en trozos, con un vértice más",
            kerbs(&[&[a, b], &[a, middle], &[middle, b]]),
        ),
        (
            "de vuelta, con un vértice más",
            kerbs(&[&[a, b, middle, a]]),
        ),
        ("con postes", [kerbs(&[&[a, b]]), posts.to_vec()].concat()),
        // La misma, llevada a su lugar por dos caminos: difieren en el redondeo.
        ("con otro redondeo", kerbs(&[&less, &more])),
        // Casi igual: solo le recortaron las puntas.
        (
            "con las puntas recortadas",
            kerbs(&[&[a, ends[1], ends[2], b], &ends]),
        ),
    ] {
        let nearest = nearest(&footprint.check(Against::Wheels, &lines, 0.0));
        assert!((nearest.distance + 0.35).abs() < 1e-6, "{how}: {nearest:?}");
    }
    // Una curva, partida de dos maneras: las cuerdas de una no caen sobre las de la otra.
    let round = |parts: usize| -> Vec<Point> {
        let at = |k: usize| -0.1 + 0.2 * k as f64 / parts as f64;
        let on = |t: f64| (15.0 + 30.0 * t.sin(), 30.85 - 30.0 * t.cos());
        (0..=parts).map(|k| on(at(k))).collect()
    };
    let once = nearest(&footprint.check(Against::Wheels, &kerbs(&[&round(12)]), 0.0));
    let twice = kerbs(&[&round(12), &round(31)]);
    let twice = nearest(&footprint.check(Against::Wheels, &twice, 0.0));
    assert!(
        twice.distance < -0.3 && (twice.distance - once.distance).abs() < 0.005,
        "{once:?} / {twice:?}"
    );
    // Una isla dibujada dos veces sigue siendo una isla.
    let island = ring(ORIGIN, (15.0, 0.4), 3.0, 1.0);
    let once = nearest(&footprint.check(Against::Wheels, std::slice::from_ref(&island), 0.0));
    let twice = [island.clone(), island];
    let twice = nearest(&footprint.check(Against::Wheels, &twice, 0.0));
    assert!(once.distance < 0.0, "{once:?}");
    assert!((twice.distance - once.distance).abs() < 1e-9, "{twice:?}");
}

/// Una isla en punta, como la de un ramal, sigue siendo una isla, aunque junto a la punta sus
/// dos costados casi se toquen: entre las ruedas cabe, y la que un eje cruza se marca entera.
/// También si está dibujada dos veces, con otros vértices.
#[test]
fn a_pointed_island_is_an_island() {
    // Dos arcos de `parts` cuerdas, de `long` m entre las puntas y `wide` de ancho.
    let pointed = |long: f64, wide: f64, parts: u32| -> Vec<Point> {
        let r = (long * long / 4.0 + wide * wide / 4.0) / wide;
        let most = (long / 2.0 / r).asin();
        let on = |k: u32| {
            let t = most * (2.0 * f64::from(k) / f64::from(parts) - 1.0);
            (r * t.sin(), r * t.cos() - r + wide / 2.0)
        };
        let above = (0..=parts).map(on);
        let below = (0..parts).rev().map(|k| (on(k).0, -on(k).1));
        let mut ring: Vec<Point> = above.chain(below).collect();
        let last = ring.len() - 1;
        ring[last] = ring[0];
        ring
    };
    // Entre las ruedas del bus, que por dentro llegan a 0,80 m, le sobran 5 cm.
    let straight = Footprint::new(&bus(), &drive(&bus(), ORIGIN, &[straight(50.0)]));
    let place = |ring: Vec<Point>| -> Vec<Point> {
        let moved = ring.iter().map(|p| (25.0 + p.0, 0.65 + p.1));
        moved.collect()
    };
    let island = |parts: u32| wall(ORIGIN, &place(pointed(3.0, 0.4, parts)));
    for (how, lines) in [
        ("una vez", vec![island(60)]),
        ("dos veces", vec![island(60), island(60)]),
        ("con otros vértices", vec![island(60), island(44)]),
    ] {
        let nearest = nearest(&straight.check(Against::Wheels, &lines, 0.0));
        assert!((nearest.distance + 0.05).abs() < 1e-3, "{how}: {nearest:?}");
    }
    // En pleno giro solo la cruza una rueda delantera, como en la prueba que sigue.
    let turn = [
        self::straight(20.0),
        arc(12.0, FRAC_PI_2),
        self::straight(20.0),
    ];
    let footprint = Footprint::new(&rig(), &drive(&rig(), ORIGIN, &turn));
    let (s, c) = (-FRAC_PI_2 + 0.6).sin_cos();
    let across = |(out, along): Point| {
        let out = 11.1 + out;
        (20.0 + out * c - along * s, 12.0 + out * s + along * c)
    };
    let ring: Vec<Point> = pointed(1.0, 0.3, 40).into_iter().map(across).collect();
    let long: f64 = ring.windows(2).map(|w| dist(w[0], w[1])).sum();
    let check = footprint.check(Against::Wheels, &[wall(ORIGIN, &ring)], 0.0);
    let marked = check.touched.iter().flat_map(|run| run.windows(2));
    close(marked.map(|w| dist(w[0], w[1])).sum(), long);
}

/// En pleno giro, una rueda delantera pasa por el medio de una isla que queda entera
/// entre lo que barren las ruedas: el semirremolque va varios metros más adentro. La
/// isla se marca entera, y el número dice cuánto hay que correrla para que no la pise esa
/// ni ninguna otra.
#[test]
fn an_island_that_only_an_inner_wheel_goes_over() {
    let v = rig();
    let turn = [straight(20.0), arc(12.0, FRAC_PI_2), straight(20.0)];
    for start in [ORIGIN, FAR] {
        let frames = drive(&v, start, &turn);
        let footprint = Footprint::new(&v, &frames);
        // Alrededor del centro del giro, la rueda va de 10,9 a 11,3 m; la isla, de
        // 1,2 × 1 m, de 10,60 a 11,60 m, sin llegar a las traseras del tractor.
        let place = |out: f64, along: f64| {
            let (s, c) = (-FRAC_PI_2 + 0.6).sin_cos();
            (20.0 + out * c - along * s, 12.0 + out * s + along * c)
        };
        let ring = [(10.6, -0.6), (11.6, -0.6), (11.6, 0.6), (10.6, 0.6)];
        let ring: Vec<Point> = ring.iter().map(|&(out, along)| place(out, along)).collect();
        let island = wall(start, &[&ring[..], &ring[..1]].concat());
        let check = footprint.check(Against::Wheels, std::slice::from_ref(&island), 0.0);
        let nearest = nearest(&check);
        // El costado de afuera de la rueda, girada como va.
        let trace = frames.iter().map(|f| {
            let t = f.arrives.tan();
            let (s, c) = (5.0 * t).atan2(5.0 - t).sin_cos();
            f.units[0].world_point(5.0 - 0.15 * s, 1.0 + 0.15 * c)
        });
        let trace: Vec<Point> = trace.collect();
        let off = |p: Point| {
            let sides = trace.windows(2).map(|w| to_side(p, w[0], w[1]));
            sides.fold(f64::INFINITY, f64::min)
        };
        let deep = off(island.points[1]).max(off(island.points[2]));
        assert!(deep > 0.6);
        assert!(nearest.distance < 0.002 - deep, "{nearest:?} / {deep}");
        let after = footprint.check(Against::Wheels, &[moved(&island, &nearest)], 0.0);
        assert!(after.touched.is_empty(), "{nearest:?}");
        let marked = check.touched.iter().flat_map(|run| run.windows(2));
        close(marked.map(|w| dist(w[0], w[1])).sum(), 4.4);
    }
}

/// Una solera suelta que cruza una rueda del semirremolque, y queda entera entre lo que
/// barren todas, se marca desde ahí hasta su punta, también donde no la toca ninguna.
#[test]
fn a_loose_kerb_that_a_single_axle_goes_over_is_marked_to_its_end() {
    let v = rig();
    for start in [ORIGIN, FAR] {
        for side in [1.0, -1.0] {
            let frames = drive(&v, start, &[arc(14.0, 1.5 * TAU * side)]);
            let footprint = Footprint::new(&v, &frames);
            // Atraviesa el eje del semirremolque en una postura, desde su medio hasta 0,40 m
            // más afuera que sus ruedas, que llegan a 1,05 m.
            let axle = frames[frames.len() / 2].units[1];
            let at = |out: f64| axle.world_point(0.0, -out * side);
            let kerb = Obstacle {
                points: vec![at(0.0), at(1.45)],
                radius: 0.0,
            };
            let check = footprint.check(Against::Wheels, &[kerb], 0.0);
            for k in 0..=100 {
                let x = at(0.0105 * f64::from(k));
                let runs = check.touched.iter().flat_map(|run| run.windows(2));
                let off = runs.map(|w| to_side(x, w[0], w[1])).fold(9.0, f64::min);
                assert!(off < 0.001, "{k}: {off}, {:?}", check.touched);
            }
        }
    }
}

/// Una solera en trozos sale del vehículo también si el hueco entre dos de ellos cae
/// justo en su costado.
#[test]
fn a_gap_right_at_the_side_does_not_hide_where_a_kerb_leaves() {
    let footprint = |v: &Vehicle| Footprint::new(v, &drive(v, ORIGIN, &[straight(50.0)]));
    let bus = footprint(&bus());
    // Entra por el costado derecho y termina entre las ruedas, a 0,40 m del eje de la
    // carrocería: a 0,80 m del costado de afuera de la rueda delantera.
    let (a, b) = ((10.0, -3.0), (16.0, -0.4));
    let at = |left: f64| {
        let t = (left - a.1) / (b.1 - a.1);
        (a.0 + t * (b.0 - a.0), left)
    };
    let whole = [wall(ORIGIN, &[a, b])];
    let want = nearest(&bus.check(Against::Wheels, &whole, 0.0));
    close(want.distance, -0.8);
    for (out, into) in [(1.205, 1.19), (1.21, 1.2), (1.2001, 1.1999)] {
        let parts = [wall(ORIGIN, &[a, at(-out)]), wall(ORIGIN, &[b, at(-into)])];
        for parts in [parts.clone(), [parts[1].clone(), parts[0].clone()]] {
            let check = bus.check(Against::Wheels, &parts, 0.0);
            close(nearest(&check).distance, -0.8);
            let marked = check.touched.iter().flatten();
            let deepest = marked.map(|p| p.1).fold(-9.0, f64::max);
            close(deepest, -0.4);
        }
    }
    // Y un muro, que sin eso se mide al costado que quede más cerca.
    let (a, b) = ((10.0, -3.0), (20.0, 0.75));
    let at = |left: f64| {
        let t = (left - a.1) / (b.1 - a.1);
        (a.0 + t * (b.0 - a.0), left)
    };
    let parts = [
        wall(ORIGIN, &[a, at(-HALF - 0.005)]),
        wall(ORIGIN, &[at(-HALF + 0.005), b]),
    ];
    let check = bus.check(Against::Body, &parts, 0.0);
    close(nearest(&check).distance, -HALF - 0.75);
}

/// Un arco abierto de solera que viene en trocitos, como los de un arco explotado, sigue
/// abierto aunque las dos puntas de cada uno queden a menos de lo que se perdona entre dos
/// líneas: no es una isla, y no puede quedar entre las ruedas. Un círculo entero, sí.
#[test]
fn an_open_kerb_in_tiny_parts_is_not_an_island() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    // Los neumáticos de la izquierda barren de 0,80 a 1,20 m del eje de la carrocería.
    for r in [0.15, 0.3] {
        for n in [8, 16, 64] {
            for (turn, want) in [(FRAC_PI_2, 0.5), (TAU, 2.0 * r - 0.1)] {
                let points: Vec<Point> = (0..=n)
                    .map(|k| {
                        let (s, c) = (turn * f64::from(k) / f64::from(n)).sin_cos();
                        (20.0 + r * s, 0.7 + r * (1.0 - c))
                    })
                    .collect();
                let parts: Vec<Obstacle> = points.windows(2).map(|w| wall(ORIGIN, w)).collect();
                for lines in [vec![wall(ORIGIN, &points)], parts] {
                    let got = nearest(&footprint.check(Against::Wheels, &lines, 0.0)).distance;
                    let what = format!("{r} {n} {turn:.2}, {} líneas: {got}", lines.len());
                    assert!((got + want).abs() < 0.005, "{what}");
                }
            }
        }
    }
}

/// Una isla que pisan las ruedas de otra pasada, y queda entera entre lo que barren las
/// dos, se marca entera. Cabe entre las ruedas de la primera: se mete lo que hay que
/// correrla para dejarla ahí.
#[test]
fn an_island_that_another_pass_runs_over() {
    let beside = |y: f64| {
        let frames = drive(&bus(), Pose { y, ..ORIGIN }, &[straight(50.0)]);
        Footprint::new(&bus(), &frames)
    };
    // Las ruedas de la primera van de 0,80 a 1,20 m del eje, a los dos lados; las derechas
    // de la segunda, de 0,30 a 0,70 m.
    let both = Footprint::joined([beside(0.0), beside(1.5)]);
    let island = ring(ORIGIN, (22.0, 0.375), 4.0, 0.75);
    let check = both.check(Against::Wheels, &[island], 0.0);
    close(nearest(&check).distance, -0.45);
    let [run] = &check.touched[..] else {
        panic!("{:?}", check.touched);
    };
    assert_eq!((run.len(), run[0]), (5, run[4]));
}

/// De una solera que cruza una rueda y un poste que roza otra manda el que más se mete,
/// también si del poste solo entra el borde.
#[test]
fn a_post_rubbed_deeper_than_a_kerb_is_gone_over_wins() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let kerb = wall(ORIGIN, &[(10.0, -3.0), (15.0, -1.15), (20.0, -3.0)]);
    let post = post(ORIGIN, (30.0, 0.7), 0.25);
    let depth = |lines: &[Obstacle]| {
        let check = footprint.check(Against::Wheels, lines, 0.0);
        nearest(&check).distance
    };
    close(depth(std::slice::from_ref(&kerb)), -0.05);
    close(depth(std::slice::from_ref(&post)), -0.15);
    close(depth(&[kerb, post]), -0.15);
}

/// Una isla que pisa una rueda a la ida, y que a la vuelta, 0,40 m más allá, queda entera
/// entre las ruedas. Se marca entera, y como no cabe entre las de las dos pasadas, hay que
/// sacarla por afuera de ellas.
#[test]
fn an_island_that_only_one_pass_goes_over() {
    for start in [ORIGIN, FAR] {
        for side in [-1.0, 1.0] {
            let footprint = Footprint::new(&bus(), &there_and_back(start, side, 0.045));
            // Los neumáticos llegan a 1,20 m del eje a la ida, y a 1,60 m a la vuelta.
            let (near, far) = (0.2 * side, 1.5 * side);
            let corners = [(39.5, near), (40.5, near), (40.5, far), (39.5, far)];
            let island = wall(start, &[&corners[..], &corners[..1]].concat());
            let check = |line: Obstacle| footprint.check(Against::Wheels, &[line], 0.0);
            let found = check(island.clone());
            let run = |run: &Vec<Point>| run.windows(2).map(|w| dist(w[0], w[1])).sum::<f64>();
            close(found.touched.iter().map(run).sum(), 4.6);
            let nearest = nearest(&found);
            assert!((nearest.distance + 1.4).abs() < 0.03, "{nearest:?}");
            assert!(check(moved(&island, &nearest)).touched.is_empty());
        }
    }
}

/// En una esquina, las ruedas del semirremolque se suben a la vereda lo que hay
/// de la solera a su costado: lo que da medir a mano, cada centímetro, contra por
/// dónde va ese costado.
#[test]
fn a_trailer_that_cuts_a_corner_says_by_how_much() {
    let v = rig();
    let turn = [straight(30.0), arc(12.0, -FRAC_PI_2), straight(30.0)];
    let frames = drive(&v, ORIGIN, &turn);
    let footprint = Footprint::new(&v, &frames);
    // La solera va a 1,75 m del eje del recto, con una esquina de 8 m de radio.
    let (r, off) = (8.0, 1.75);
    let centre = (30.0 + 12.0 - off - r, -off - r);
    let round = (0..=90).map(|d| f64::from(90 - d).to_radians().sin_cos());
    let mut kerb = vec![(0.0, -off)];
    kerb.extend(round.map(|(s, c)| (centre.0 + r * c, centre.1 + r * s)));
    kerb.push((30.0 + 12.0 - off, -60.0));
    // Por dónde va el costado derecho de las ruedas del semirremolque.
    let trace: Vec<Point> = frames
        .iter()
        .map(|f| f.units[1].world_point(0.0, -1.05))
        .collect();
    let mut worst = 0.0f64;
    for w in kerb.windows(2) {
        let n = (dist(w[0], w[1]) / 0.01).ceil();
        for k in 0..n as usize {
            let t = k as f64 / n;
            let p = (
                w[0].0 + t * (w[1].0 - w[0].0),
                w[0].1 + t * (w[1].1 - w[0].1),
            );
            // Solo si quedó a la izquierda de la rueda.
            let sides = trace.windows(2).map(|q| {
                let (dx, dy) = (q[1].0 - q[0].0, q[1].1 - q[0].1);
                (
                    to_side(p, q[0], q[1]),
                    dx * (p.1 - q[0].1) - dy * (p.0 - q[0].0),
                )
            });
            let (near, left) = sides.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            if left > 0.0 && p.0 > 20.0 && p.1 > -30.0 {
                worst = worst.max(near);
            }
        }
    }
    assert!(worst > 1.0, "{worst}");
    let check = footprint.check(Against::Wheels, &[wall(ORIGIN, &kerb)], 0.0);
    let nearest = nearest(&check);
    let got = -nearest.distance;
    assert!(
        (worst - 1e-3..worst + 0.002).contains(&got),
        "{got} / {worst}"
    );
    // La postura es la de la rueda en su punto más lejano de la solera.
    let pose = &frames[nearest.frame].units[1];
    let wheel = pose.world_point(0.0, -1.05);
    assert!(dist(wheel, nearest.on_vehicle) < 0.51, "{wheel:?}");
}

/// Dos recorridos se comparan como uno: un poste metido en los dos se mete hasta el
/// borde de lo que barren entre ambos, y la postura se cuenta desde la primera del
/// primero.
#[test]
fn two_paths_are_compared_as_one() {
    let beside = |y: f64| drive(&bus(), Pose { y, ..ORIGIN }, &[straight(50.0)]);
    let (near, far) = (beside(0.0), beside(2.0));
    let one = |frames: &[Frame]| Footprint::new(&bus(), frames);
    let both = Footprint::joined([one(&near), one(&far)]);
    let measure = |footprint: &Footprint, at: Point| {
        let check = footprint.check(Against::Body, &[post(ORIGIN, at, 0.0)], 0.0);
        nearest(&check)
    };
    let middle = (20.0, 1.0);
    close(measure(&one(&near), middle).distance, -0.25);
    close(measure(&one(&far), middle).distance, -0.25);
    close(measure(&both, middle).distance, -2.25);
    let aside = (20.0, 2.0 + HALF + 0.4);
    let (alone, joined) = (measure(&one(&far), aside), measure(&both, aside));
    close(joined.distance, 0.4);
    assert_eq!(joined.frame, near.len() + alone.frame);
    // Y por las ruedas: una solera que cruzan las del segundo.
    let kerb = [wall(ORIGIN, &[(10.0, 4.0), (16.0, 1.5), (26.0, 4.0)])];
    let own = nearest(&one(&far).check(Against::Wheels, &kerb, 0.0));
    let joined = nearest(&both.check(Against::Wheels, &kerb, 0.0));
    close(own.distance, -1.7);
    close(joined.distance, -1.7);
    assert_eq!(joined.frame, near.len() + own.frame);
}

/// Un vehículo que va y vuelve por la misma pista: el borde sigue casi derecho de un
/// costado de la ida a uno de la vuelta, que es el contrario. Un muro que se mete 0,20 m
/// por cualquiera de los dos se mide hasta él, también si la vuelta pasa justo sobre la
/// ida.
#[test]
fn a_path_that_comes_back_along_itself_has_both_sides() {
    let go = drive(&bus(), ORIGIN, &[straight(50.0)]);
    for degrees in [0.0, 0.02, 1.0, 2.5, -2.5] {
        // Se cruzan a mitad de camino.
        let turn = f64::to_radians(degrees);
        let start = Pose {
            x: 25.0 + 25.0 * turn.cos(),
            y: 25.0 * turn.sin(),
            heading: PI + turn,
        };
        let back = drive(&bus(), start, &[straight(50.0)]);
        let both = [&go, &back].map(|frames| Footprint::new(&bus(), frames));
        let both = Footprint::joined(both);
        for (against, half) in [(Against::Body, HALF), (Against::Wheels, 1.2)] {
            for k in 0..12 {
                let x = 2.0 + 3.9 * f64::from(k);
                for side in [1.0, -1.0] {
                    // Hasta dónde llega ahí cada pasada.
                    let other = (x - 25.0) * turn.tan() * side + half / turn.cos();
                    let edge = other.max(half);
                    let wall = wall(ORIGIN, &[(x, side * 6.0), (x, side * (edge - 0.2))]);
                    let check = both.check(against, &[wall], 0.0);
                    let off = nearest(&check).distance + 0.2;
                    assert!(off.abs() < 0.001, "{against:?}, {degrees}°, {x:.1}: {off}");
                }
            }
        }
    }
}

/// El bus va 100 m derecho, da la vuelta y vuelve por la misma calle `turn` rad inclinado
/// hacia el costado `side` (1, el izquierdo de la ida), que cruza a los 50 m.
fn there_and_back(start: Pose, side: f64, turn: f64) -> Vec<Frame> {
    let a = PI / 3.0;
    let segments = [
        straight(100.0),
        arc(9.0, -a * side),
        arc(9.0, (PI + 2.0 * a) * side),
        straight(50.0 * turn / a.sin()),
        arc(9.0, (-a - turn) * side),
        straight(120.0),
    ];
    drive(&bus(), start, &segments)
}

/// Donde el borde pasa casi derecho de la ida a la vuelta, que se cruzan a 2,6°, cambia de
/// costado: el derecho de una sigue en el izquierdo de la otra.
#[test]
fn a_border_that_goes_on_straight_can_change_sides() {
    for (start, side) in [(ORIGIN, -1.0), (FAR, 1.0)] {
        let frames = there_and_back(start, side, 0.045);
        let footprint = Footprint::new(&bus(), &frames);
        let back = frames[frames.len() - 1].units[0];
        let ((x, y), heading) = (back.axle, back.heading);
        let back = Pose { x, y, heading };
        let mut walls = 0;
        for x in (0..60).map(f64::from) {
            // Un muro que entra 0,10 m donde la vuelta se asoma más que eso.
            let on = |y: f64| seen(back, place(start, (x, y))).1.abs() <= HALF;
            let mut to = (0..6000).map(|k| side * f64::from(k) * 0.001);
            let Some(edge) = to.rfind(|&y| on(y)) else {
                continue;
            };
            if edge.abs() < HALF + 0.15 {
                continue;
            }
            let tip = edge - 0.1 * side;
            let wall = wall(start, &[(x, 8.0 * side), (x, tip)]);
            let nearest = nearest(&footprint.check(Against::Body, &[wall], 0.0));
            assert!((nearest.distance + 0.1).abs() < 0.01, "{x} {nearest:?}");
            walls += 1;
        }
        assert!(walls > 10, "{walls}");
    }
}

/// En una calle que se recorre de ida y vuelta, cada borde es el costado derecho de una
/// pasada y el izquierdo de la otra. Una línea se mete hasta el borde por donde sale: la
/// punta de un muro y la esquina de una casa, lo que haya que correrlas para que no las
/// toque ninguna de las dos pasadas.
#[test]
fn a_line_in_a_street_driven_both_ways_goes_in_to_where_it_leaves() {
    for (start, bends, turn) in [(ORIGIN, 1.0, 0.0), (FAR, -1.0, 0.01), (FAR, 1.0, 0.045)] {
        let frames = there_and_back(start, bends, turn);
        let footprint = Footprint::new(&bus(), &frames);
        let back = frames[frames.len() - 1].units[0];
        let ((x, y), heading) = (back.axle, back.heading);
        let back = Pose { x, y, heading };
        let (body, wheels) = ((Against::Body, HALF), (Against::Wheels, 1.2));
        for (x, by, (against, half)) in [
            (20.0, 0.8, body),
            (20.0, 2.1, wheels),
            (52.0, 0.8, wheels),
            (52.0, 2.1, body),
        ] {
            for side in [-1.0, 1.0] {
                let (tip, far) = ((x, side * (half - by)), 9.0 * side);
                let points = if side == bends {
                    vec![(x, far), tip]
                } else {
                    vec![(x, far), tip, (x + 1.5, tip.1), (x + 1.5, far)]
                };
                // Lo que falta para que la deje libre la ida, y la vuelta.
                let on_return = side * seen(back, place(start, tip)).1;
                let want = by.max(half + on_return);
                let found = footprint.check(against, &[wall(start, &points)], 0.0);
                let by = -nearest(&found).distance;
                // La otra esquina de la casa se mete hasta 7 cm más.
                let most = want + 1.5 * turn + 0.02;
                let what = format!("{against:?} {turn} {tip:?}: {by} y no {want}");
                assert!((want - 0.02..most).contains(&by), "{what}");
            }
        }
    }
}

/// La postura es la que pasa más cerca: la esquina de la cola parte junto a un
/// poste, la del frente llega a otro, y un tercero queda a mitad de un recto que
/// se calcula de una vez.
#[test]
fn the_nearest_pose_is_the_one_beside_the_obstacle() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let frame = |at: Point| {
        let check = footprint.check(Against::Body, &[post(ORIGIN, at, 0.0)], 0.0);
        nearest(&check).frame
    };
    assert_eq!(frame((-TAIL - 1.0, HALF + 1.0)), 0);
    assert_eq!(frame((50.0 + NOSE + 1.0, HALF + 1.0)), frames.len() - 1);
    // La esquina delantera pasa por ahí, la primera, en s = 20.
    let s = frames[frame((20.0 + NOSE, -HALF - 0.5))].s;
    assert!((20.0 - 1e-6..20.0 + STEP).contains(&s), "{s}");
}

/// En régimen, la huella de un círculo mide lo que se calcula a mano: por fuera a
/// 0,05 mm, y por dentro, donde la envolvente de dos posturas rellena una cuña, a
/// lo más 1 cm de más.
#[test]
fn a_steady_turn_measures_what_it_should() {
    let r = 15.0;
    let laps = |v: &Vehicle| {
        let frames = drive(v, ORIGIN, &[arc(r, 4.0 * TAU)]);
        let last = frames.partition_point(|f| f.s < 3.0 * TAU * r - 1.0);
        Footprint::new(v, &frames[last..])
    };
    let bus = laps(&bus());
    let rear = f64::sqrt(r * r - 36.0);
    let rig = laps(&rig());
    // El eje trasero del tractor, el enganche y el eje del semirremolque.
    let hitch = f64::sqrt(r * r - 25.0).hypot(0.5);
    let trailer = f64::sqrt(hitch * hitch - 100.0);
    // El neumático delantero de afuera va perpendicular a la recta que lo une con
    // el centro, y su esquina es lo que pasa más lejos.
    let tyre = (6f64.hypot(rear + 1.05) + 0.15).hypot(0.5);
    for (name, footprint, against, radius, outside, slack) in [
        (
            "esquina",
            &bus,
            Against::Body,
            (6.0 + NOSE).hypot(rear + HALF),
            true,
            5e-5,
        ),
        ("costado", &bus, Against::Body, rear - HALF, false, 0.01),
        ("rueda delantera", &bus, Against::Wheels, tyre, true, 5e-5),
        (
            "rueda trasera",
            &bus,
            Against::Wheels,
            rear - 1.1,
            false,
            0.002,
        ),
        (
            "semirremolque",
            &rig,
            Against::Body,
            trailer - HALF,
            false,
            0.01,
        ),
        (
            "su rueda",
            &rig,
            Against::Wheels,
            trailer - 1.05,
            false,
            0.002,
        ),
    ] {
        for k in 0..60 {
            let (s, c) = (f64::from(k) * TAU / 60.0 + 0.01).sin_cos();
            let away = if outside { 0.2 } else { -0.2 };
            let at = ((radius + away) * c, r + (radius + away) * s);
            let check = footprint.check(against, &[post(ORIGIN, at, 0.0)], 0.0);
            let off = nearest(&check).distance - 0.2;
            assert!(
                (-slack..=5e-5).contains(&off),
                "{name} {k}: {} mm",
                off * 1e3
            );
        }
    }
}

/// Al girar el volante detenido, la esquina de un neumático delantero va por un
/// círculo alrededor de su centro, y la solera junto a él lo cuenta. El paso que
/// sigue sale con la rueda ya girada.
#[test]
fn a_tyre_that_turns_on_the_spot_sweeps_its_circle() {
    let v = bus();
    let click = Click { x: 9.0, y: 8.0 };
    let (Solved::Segments(segments) | Solved::Clamped { segments, .. }) =
        stop_and_steer(&v, ORIGIN, 0.0, click, None)
    else {
        panic!("sin solución");
    };
    let frames = drive(&v, ORIGIN, &segments);
    let (from, to) = frames[0].pivot.expect("gira detenido");
    assert!(from == 0.0 && to > 0.3);
    let still = Footprint::new(&v, &frames[..1]);
    // El neumático izquierdo, con su centro a 1,05 m del eje.
    let (corner, angle) = (0.5f64.hypot(0.15), 0.15f64.atan2(0.5));
    for degrees in [0.0f64, 5.0, 15.0] {
        let (s, c) = (angle + degrees.to_radians()).sin_cos();
        let at = ((corner + 0.1) * c, 1.05 + (corner + 0.1) * s);
        let check = still.check(Against::Wheels, &[post(ORIGIN, at, 0.0)], 0.0);
        let off = nearest(&check).distance - 0.1;
        assert!((-2e-4..=1e-6).contains(&off), "{degrees}: {off}");
        assert_eq!(nearest(&check).frame, 0);
    }
    // La punta de adentro sale en la dirección en que va: 0,3 m más allá de su
    // lugar ya girada, en la recta de su costado.
    let moving = Footprint::new(&v, &frames[..12]);
    let turned = f64::atan2(6.0 * to.tan(), 6.0 - 1.05 * to.tan());
    let (s, c) = turned.sin_cos();
    let along = |ahead: f64, left: f64| (ahead * c - left * s, 1.05 + ahead * s + left * c);
    let check = moving.check(
        Against::Wheels,
        &[post(ORIGIN, along(0.65, 0.12), 0.0)],
        0.0,
    );
    assert_eq!(check.touched.len(), 1, "{:?}", check.nearest);
}

/// Cada eje de un tándem apoya en su lugar, con sus ruedas gemelas: el rígido de
/// tres ejes de AASHTO los lleva 0,61 m delante y detrás del equivalente, y el
/// neumático de adentro, a 3 cm del de afuera. Una copia del usuario, con otro
/// id, los conserva.
#[test]
fn every_axle_of_a_tandem_counts_with_its_dual_tyres() {
    let v = common::vehicle("aashto-su-12");
    let mut copy = v.clone();
    copy.id = "mi-camion".into();
    copy.sources.push(Source {
        document: "medidas del usuario".into(),
        locator: "copia de «aashto-su-12» con medidas cambiadas por el usuario".into(),
        variant: Variant::Standard,
        fields: vec![],
        derived: None,
    });
    let base = v.wheelbase();
    let (track, wide) = (v.units[0].rear_axle.track, v.units[0].rear_axle.tyre_width);
    for v in [v, copy] {
        // Quieto: una sola postura, con el eje equivalente en (−base, 0).
        let frames = drive(&v, ORIGIN, &[straight(1.0)]);
        let footprint = Footprint::new(&v, &frames[..1]);
        let at = |ahead: f64, left: f64| {
            let post = post(ORIGIN, (ahead - base, left), 0.0);
            nearest(&footprint.check(Against::Wheels, &[post], 0.0)).distance
        };
        // Medio metro de largo de neumático a cada lado de cada eje.
        close(at(-0.61 - 0.5 - 0.2, track / 2.0), 0.2);
        close(at(0.61 + 0.5 + 0.2, -track / 2.0), 0.2);
        close(at(0.0, track / 2.0), 0.11);
        // Hacia adentro, los dos gemelos y lo que los separa.
        let inner = track / 2.0 - wide / 2.0 - 0.03 - wide;
        close(at(-0.61, inner - 0.1), 0.1);
        assert!(at(-0.61, inner + 0.05) < 0.0);
    }
}

/// Una oruga apoya entera, de su rueda guía a la motriz.
#[test]
fn a_crawler_stands_on_its_whole_track() {
    let v = common::vehicle("ficha-excavadora-cat-320");
    let frames = drive(&v, ORIGIN, &[straight(1.0)]);
    let footprint = Footprint::new(&v, &frames[..1]);
    let at = |ahead: f64| {
        let post = post(ORIGIN, (ahead, 1.19), 0.0);
        nearest(&footprint.check(Against::Wheels, &[post], 0.0)).distance
    };
    // De 0,40 m delante del eje delantero a 0,40 m detrás del trasero (4,45 m).
    close(at(0.6), 0.2);
    close(at(-3.65 - 0.6), 0.2);
    close(at(-1.825), -0.3);
}

/// Una rueda que asoma de la carrocería cuenta para un muro: al girar, y en los
/// vehículos de norma cuya vía pasa del costado. En los demás, en recta, no.
#[test]
fn a_wheel_that_sticks_out_counts_for_a_wall() {
    let aside = |v: &Vehicle| {
        let frames = drive(v, ORIGIN, &[straight(30.0)]);
        let far = v.units[0].width / 2.0 + 1.0;
        let wall = wall(ORIGIN, &[(5.0, far), (20.0, far)]);
        let check = Footprint::new(v, &frames).check(Against::Body, &[wall], 0.0);
        1.0 - nearest(&check).distance
    };
    close(aside(&bus()), 0.0);
    // La delantera del bus de AASHTO, a 1,5175 m; el costado, a 1,295 m.
    close(aside(&common::vehicle("aashto-bus-12")), 1.5175 - 1.295);
    // Al terminar un giro a tope, la punta de la rueda de adentro sale del
    // costado: con el bus a la vista, 0,5 m por el seno de lo que gira.
    let v = bus();
    let r = v.min_front_axle_radius();
    let frames = drive(&v, ORIGIN, &[arc(r, 3.0 * TAU)]);
    let end = frames[frames.len() - 1].units[0];
    let steer = v.max_steer;
    let turned = f64::atan2(6.0 * steer.tan(), 6.0 - 1.05 * steer.tan());
    let tip = 1.05 + 0.5 * turned.sin() + 0.15 * turned.cos();
    let ahead = 6.0 + 0.5 * turned.cos() - 0.15 * turned.sin();
    let at = |left: f64| Obstacle {
        points: vec![end.world_point(ahead, left)],
        radius: 0.0,
    };
    let last = Footprint::new(&v, &frames[frames.len() - 1..]);
    let off = |left| nearest(&last.check(Against::Body, &[at(left)], 0.0)).distance;
    assert!(tip > HALF + 0.1, "{tip}");
    assert!(off(tip - 0.02) < 0.0);
    close(off(tip + 0.05), 0.05);
}

/// La cara de adentro de una rueda derecha que asoma no es el costado izquierdo: un muro
/// que entra por la izquierda y llega casi a ella se mide hasta el otro lado del vehículo.
#[test]
fn the_inner_face_of_a_wheel_that_sticks_out_is_no_side() {
    let v = common::vehicle("aashto-bus-12");
    let r = v.min_front_axle_radius();
    let frames = drive(&v, ORIGIN, &[arc(r, 1.2)]);
    let last = &frames[frames.len() - 1..];
    let footprint = Footprint::new(&v, last);
    let (base, half) = (v.wheelbase(), v.units[0].width / 2.0);
    // Por detrás del eje delantero, que girado a la izquierda saca por la derecha la
    // parte de atrás de su rueda.
    for behind in [0.7, 0.8, 1.0, 1.4] {
        let at = |left: f64| last[0].units[0].world_point(base - behind, left);
        let line = Obstacle {
            points: vec![at(3.0), at(-half + 0.05)],
            radius: 0.0,
        };
        let check = footprint.check(Against::Body, &[line], 0.0);
        close(nearest(&check).distance, -(2.0 * half - 0.05));
    }
}

/// Los tramos marcados siguen de un lado de la línea al otro, y en una línea
/// cerrada también por donde se cierra. Los lados sin largo no los cortan.
#[test]
fn a_marked_run_goes_on_round_the_vertices() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let check = |points: &[Point]| footprint.check(Against::Body, &[wall(ORIGIN, points)], 0.0);
    // Entra, dobla dos veces adentro y sale.
    let inside = check(&[
        (10.0, 3.0),
        (10.0, 0.0),
        (10.0, 0.0),
        (12.0, 0.0),
        (14.0, 1.0),
        (14.0, 3.0),
    ]);
    let [run] = &inside.touched[..] else {
        panic!("{:?}", inside.touched);
    };
    assert_eq!(run.len(), 5, "{run:?}");
    close_to(run[0], (10.0, HALF + TOUCH));
    assert_eq!(run[1..4], [(10.0, 0.0), (12.0, 0.0), (14.0, 1.0)]);
    close_to(run[4], (14.0, HALF + TOUCH));
    close(nearest(&inside).distance, -HALF);
    // Un rombo que se cierra adentro, con dos puntas afuera: dos tramos.
    let rhombus = check(&[
        (20.0, 1.0),
        (22.0, 3.0),
        (24.0, 1.0),
        (22.0, -3.0),
        (20.0, 1.0),
    ]);
    let mut lengths: Vec<usize> = rhombus.touched.iter().map(Vec::len).collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [3, 3], "{:?}", rhombus.touched);
    assert!(rhombus.touched.iter().any(|run| run[1] == (20.0, 1.0)));
    // Entero adentro: la línea completa.
    let closed = [(30.0, 0.0), (31.0, 0.0), (31.0, 0.5), (30.0, 0.0)];
    assert_eq!(check(&closed).touched, [closed.to_vec()]);
}

/// Sin líneas no hay distancia, y sin posturas tampoco: quien lo lee no puede
/// darlo por libre.
#[test]
fn nothing_to_compare_gives_no_distance() {
    let v = bus();
    let frames = drive(&v, ORIGIN, &[straight(5.0)]);
    let footprint = Footprint::new(&v, &frames);
    assert_eq!(footprint.check(Against::Body, &[], 0.3), Check::default());
    let none = Footprint::new(&v, &[]);
    let post = post(ORIGIN, (0.0, 0.0), 0.1);
    assert_eq!(none.check(Against::Body, &[post], 0.3), Check::default());
    let [x0, y0, x1, y1] = none.bounds();
    assert!(x0 > x1 && y0 > y1);
    // La caja de un recto: de la cola al frente, de costado a costado; y la de
    // uno inclinado, de una esquina a otra.
    let bounds = footprint.bounds();
    for (got, want) in bounds.into_iter().zip([-TAIL, -HALF, 5.0 + NOSE, HALF]) {
        close(got, want);
    }
    let bounds = Footprint::new(&v, &drive(&v, FAR, &[straight(5.0)])).bounds();
    let corners = [
        place(FAR, (-TAIL, HALF)).0,
        place(FAR, (-TAIL, -HALF)).1,
        place(FAR, (5.0 + NOSE, -HALF)).0,
        place(FAR, (5.0 + NOSE, HALF)).1,
    ];
    for (got, want) in bounds.into_iter().zip(corners) {
        close(got, want);
    }
}

/// Un punto sin coordenadas finitas corta la línea ahí, y lo demás se compara. Si no
/// queda nada, no hay distancia: quien lo lee no puede darlo por libre.
#[test]
fn a_point_without_finite_coordinates_cuts_the_line_there() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let check = |points: Vec<Point>| {
        let line = Obstacle {
            points,
            radius: 0.0,
        };
        footprint.check(Against::Body, &[line], 0.3)
    };
    let within = (20.0, 0.0);
    for lost in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for p in [(lost, 0.0), (20.0, lost), (lost, lost)] {
            assert_eq!(check(vec![p]), Check::default(), "{p:?}");
            assert_eq!(check(vec![p, p]), Check::default(), "{p:?}");
            // De un punto suelto queda ese punto.
            for points in [vec![within, p], vec![p, within, p]] {
                assert_eq!(check(points).touched, [vec![within]], "{p:?}");
            }
            // Un lado cruza la huella, y otro queda a 0,20 m de ella. El que cruza
            // termina adentro, y no sigue en el otro.
            let near = HALF + 0.2;
            let line = [(9.0, -5.0), within, p, (20.0, near), (30.0, near)];
            let got = check(line.to_vec());
            assert_eq!((got.touched.len(), got.near.len()), (1, 2), "{p:?}");
            assert_eq!(got.touched[0][1..], [within]);
            assert_eq!(got.near[1], line[3..]);
            close(nearest(&got).distance, -HALF);
        }
    }
}

/// Un radio que no es positivo no cuenta: restado, alejaría la línea y callaría un
/// choque.
#[test]
fn a_radius_that_is_not_positive_is_none() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let check =
        |radius: f64| footprint.check(Against::Body, &[post(ORIGIN, (20.0, 1.0), radius)], 0.3);
    let want = check(0.0);
    assert_eq!(want.touched.len(), 1);
    for radius in [-5.0, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(check(radius), want, "{radius}");
    }
}

/// Mover y girar todo el dibujo, partir una línea en más tramos o recorrerla al
/// revés no cambia el resultado, y una separación mayor marca todo lo que
/// marcaba una menor.
#[test]
fn the_result_does_not_depend_on_how_it_is_drawn() {
    let v = rig();
    let r = 1.2 * v.min_front_axle_radius();
    let segments = [
        straight(8.0),
        arc(r, 1.6),
        arc(1.4 * r, -1.1),
        straight(6.0),
    ];
    let line: Vec<Point> = (0..60)
        .map(|k| {
            let t = f64::from(k) / 59.0;
            (-8.0 + 40.0 * t, 4.5 + 9.0 * t + 1.5 * (9.0 * t).sin())
        })
        .collect();
    let length = |runs: &[Vec<Point>]| -> f64 {
        let sides = runs.iter().flat_map(|run| run.windows(2));
        sides.map(|w| dist(w[0], w[1])).sum()
    };
    let measured = |start: Pose, line: &[Point], gap: f64| {
        let footprint = Footprint::new(&v, &drive(&v, start, &segments));
        let check = footprint.check(Against::Body, &[wall(start, line)], gap);
        let nearest = nearest(&check);
        [
            nearest.distance,
            length(&check.touched),
            length(&check.near),
            nearest.frame as f64,
        ]
    };
    let want = measured(ORIGIN, &line, 0.5);
    assert!(want[0] < -0.2 && want[1] > 0.5 && want[2] > 0.2, "{want:?}");
    let split: Vec<Point> = line
        .windows(2)
        .flat_map(|w| {
            let part = |t: f64| {
                (
                    w[0].0 + t * (w[1].0 - w[0].0),
                    w[0].1 + t * (w[1].1 - w[0].1),
                )
            };
            [part(0.0), part(0.3), part(0.7)]
        })
        .chain(line.last().copied())
        .collect();
    let back: Vec<Point> = line.iter().rev().copied().collect();
    for (name, start, line) in [
        ("movido", FAR, &line),
        ("partido", ORIGIN, &split),
        ("al revés", ORIGIN, &back),
    ] {
        let got = measured(start, line, 0.5);
        for (a, b) in got.iter().zip(&want) {
            assert!((a - b).abs() < 1e-5, "{name}: {got:?} / {want:?}");
        }
    }
    let mut before = want[1];
    for gap in [0.1, 0.3, 0.5, 1.0, 2.0] {
        let [distance, touched, near, _] = measured(ORIGIN, &line, gap);
        close(distance, want[0]);
        assert!(touched + near >= before - 1e-9, "{gap}");
        before = touched + near;
    }
}

/// Desenganchado, el tractor parte encima del semirremolque que deja: 0,5 m bajo
/// su frente y 2 m de cola, así que a los 2,55 m ya se separó 5 cm. Si solo se
/// aleja, no hay choque; si da la vuelta y vuelve, lo toca.
#[test]
fn the_units_left_behind_are_an_obstacle_on_the_way_back() {
    let v = rig();
    let tractor = v.without_trailers().unwrap();
    let before = drive(&v, ORIGIN, &[straight(30.0)]);
    let cut = before.last().unwrap();
    let left = parked(&v, cut);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].points.len(), 5);
    assert_eq!(left[0].points[0], left[0].points[4]);
    let start = Pose { x: 30.0, ..ORIGIN };
    let alone = |segments: &[Segment]| {
        let path = Path {
            start,
            segments: segments.to_vec(),
        };
        simulate_from(&tractor, &path, STEP, &cut.units[..1])
    };
    let away = alone(&[straight(40.0)]);
    assert_eq!(comes_back(&tractor, &away, &left), None);
    assert_eq!(comes_back(&tractor, &away[..20], &left), None);
    let r = tractor.min_front_axle_radius();
    let back = alone(&[
        straight(3.0),
        arc(r, PI),
        straight(8.0),
        arc(r, FRAC_PI_2),
        straight(12.0),
    ]);
    let from = comes_back(&tractor, &back, &left).expect("vuelve");
    assert!(back[from].s > 2.55, "{}", back[from].s);
    let check = |frames: &[Frame]| {
        let footprint = Footprint::new(&tractor, frames);
        nearest(&footprint.check(Against::Body, &left, 0.3)).distance
    };
    assert!(check(&back[from..]) < -0.5);
    // Hasta ahí solo se aleja: lo que se tocaría es de donde partió.
    let apart = back.partition_point(|f| f.s <= 2.56);
    assert!(apart < from && check(&back[apart..=from]) > 0.05);
}

/// De lo que se deja cuenta también la lanza, que llega del frente de la caja al
/// enganche, y la rueda que asoma del costado: el tractor que vuelve las toca
/// aunque pase libre de la caja.
#[test]
fn the_drawbar_and_the_wheels_left_behind_count_too() {
    let mut v = rig();
    // Un camión con el enganche en la cola, y un remolque con 2 m de lanza.
    v.units[0].hitch_from_rear_axle = Some(2.0);
    let trailer = &mut v.units[1];
    trailer.front_overhang = -2.0;
    trailer.length = 7.0;
    trailer.rear_axle.position = 6.0;
    trailer.towed_from_hitch = Some(8.0);
    // Sus ruedas llegan a 1,45 m del eje; el costado, a 1,25 m.
    trailer.rear_axle.track = 2.6;
    assert_eq!(v.validate(), Ok(()));
    let tractor = v.without_trailers().unwrap();
    // El enganche queda en el origen, y el frente de la caja, 2 m detrás.
    let coupled = drive(&v, Pose { x: 7.0, ..ORIGIN }, &[straight(1.0)]);
    let left = parked(&v, &coupled[0]);
    // Uno pasa por delante de la caja, a 0,30 m, y otro a lo largo, a 0,10 m.
    let pass = |x: f64, y: f64, heading: f64| {
        let frames = drive(&tractor, Pose { x, y, heading }, &[straight(30.0)]);
        let footprint = Footprint::new(&tractor, &frames);
        let check = footprint.check(Against::Body, &left, 0.0);
        assert_eq!(check.touched.is_empty(), nearest(&check).distance > 0.0);
        nearest(&check).distance
    };
    let across = |ahead: f64| pass(-2.0 + ahead + HALF, -15.0, FRAC_PI_2);
    // La lanza entra por un costado del tractor, y su punta queda a 1,70 m de él.
    close(across(0.3), -1.7);
    close(across(2.1), 0.1);
    let along = |aside: f64| pass(-15.0, HALF + aside + HALF, 0.0);
    close(along(0.1), -0.1);
    close(along(0.25), 0.05);
}

/// El área con signo de un anillo: positiva en uno antihorario.
fn area(ring: &[Point]) -> f64 {
    let next = ring.iter().cycle().skip(1);
    let sides = ring.iter().zip(next);
    sides.map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum::<f64>() / 2.0
}

/// La distancia de `p` al lado `a`–`b`.
fn to_side(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, (a.0 + t * dx, a.1 + t * dy))
}

/// Lo menos y lo más que se apartan de los bordes de `body` los de `out`, medido
/// en sus vértices y en el medio de cada lado.
fn off_the_edge(body: &[Vec<Point>], out: &[Vec<Point>]) -> (f64, f64) {
    // Los lados de la huella por casillas de 12 m, más que la mayor separación,
    // para no compararlos todos.
    const CELL: f64 = 12.0;
    let cell = |p: Point| ((p.0 / CELL).floor() as i64, (p.1 / CELL).floor() as i64);
    let mut sides = std::collections::HashMap::<(i64, i64), Vec<(Point, Point)>>::new();
    for ring in body {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            let (p, q) = (cell(a), cell(b));
            for x in p.0.min(q.0) - 1..=p.0.max(q.0) + 1 {
                for y in p.1.min(q.1) - 1..=p.1.max(q.1) + 1 {
                    sides.entry((x, y)).or_default().push((a, b));
                }
            }
        }
    }
    let (mut least, mut most) = (f64::INFINITY, 0.0f64);
    for ring in out {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            for p in [a, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)] {
                let near = sides.get(&cell(p)).into_iter().flatten();
                let off = near
                    .map(|&(a, b)| to_side(p, a, b))
                    .fold(f64::INFINITY, f64::min);
                (least, most) = (least.min(off), most.max(off));
            }
        }
    }
    (least, most)
}

/// La holgura de un recto es su rectángulo con las esquinas redondas.
#[test]
fn the_outline_of_a_straight_run_is_a_rounded_rectangle() {
    for start in [ORIGIN, FAR] {
        let frames = drive(&bus(), start, &[straight(50.0)]);
        let body = sweep(&bus(), &frames, 5.0).body;
        for gap in [0.05, 0.3, 2.0, 10.0] {
            let out = outline(&body, gap);
            let [ring] = &out[..] else {
                panic!("{gap}: {} anillos", out.len());
            };
            let (length, width) = (62.0, 2.0 * HALF);
            let want = length * width + 2.0 * gap * (length + width) + PI * gap * gap;
            let moved: Vec<Point> = ring.iter().map(|&p| seen(start, p)).collect();
            assert!((area(&moved) / want - 1.0).abs() < 2e-3, "{gap}");
            let (least, most) = off_the_edge(&body, &out);
            assert!(least > gap - 1e-6, "{gap}: {least}");
            assert!(most < gap + 0.0025, "{gap}: {most}");
        }
        // Sin una separación que sirva, la huella misma.
        for gap in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(outline(&body, gap), body);
        }
    }
    assert!(outline(&[], 0.3).is_empty());
    // Ni con un anillo que no lo es.
    let lost = [vec![(0.0, 0.0), (f64::NAN, 1.0), (1.0, 0.0)]];
    assert_eq!(outline(&lost, 0.3).len(), 1);
}

/// La holgura de un círculo achica el hueco del centro lo que mide, y si no cabe
/// lo cierra. Nunca pasa por dentro de la separación.
#[test]
fn the_outline_shrinks_the_holes() {
    let v = bus();
    let r = 12.0;
    let frames = drive(&v, ORIGIN, &[arc(r, 1.5 * TAU)]);
    let body = sweep(&v, &frames, 5.0).body;
    assert_eq!(body.len(), 2, "un anillo con su hueco");
    let hole = f64::sqrt(r * r - 36.0) - HALF;
    for gap in [0.3, 1.0] {
        let out = outline(&body, gap);
        let holes: Vec<&Vec<Point>> = out.iter().filter(|ring| area(ring) < 0.0).collect();
        assert_eq!((out.len(), holes.len()), (2, 1));
        let radii = holes[0].iter().map(|&p| dist(p, (0.0, r)));
        let (least, most) = radii.fold((f64::INFINITY, 0.0f64), |(a, b), x| (a.min(x), b.max(x)));
        assert!(
            least > hole - gap - 0.015 && most < hole - gap + 1e-3,
            "{least} {most}"
        );
        let (least, most) = off_the_edge(&body, &out);
        assert!(
            least > gap - 1e-6 && most < gap + 0.002,
            "{gap}: {least} {most}"
        );
    }
    assert_eq!(outline(&body, hole + 0.1).len(), 1);
}

/// En un recorrido de kilómetros la holgura tampoco se mete: con los enteros de
/// 32 bits de la biblioteca, salían tramos que tocaban la huella.
#[test]
fn the_outline_of_a_long_run_keeps_its_distance() {
    // Una franja de 2,50 m por un camino de 6 km, con un vértice cada 25 cm.
    let mut segments = Vec::new();
    for k in 0..32 {
        let side = if k % 2 == 0 { 0.3 } else { -0.3 };
        segments.extend([straight(100.0), arc(300.0, side)]);
    }
    let path = Path {
        start: FAR,
        segments,
    };
    let line = steerline_engine::path::sample(&path, 0.25);
    let side = |left: f64| {
        let line = line.iter();
        line.map(move |p| (p.x - left * p.heading.sin(), p.y + left * p.heading.cos()))
    };
    let band: Vec<Point> = side(-HALF).chain(side(HALF).rev()).collect();
    assert!(area(&band.iter().map(|&p| seen(FAR, p)).collect::<Vec<_>>()) > 0.0);
    let body = [band];
    for gap in [0.3, 1.0] {
        let out = outline(&body, gap);
        assert_eq!(out.len(), 1, "{gap}");
        let (least, most) = off_the_edge(&body, &out);
        assert!(
            least > gap - 1e-5 && most < gap + 0.002,
            "{gap}: {least} {most}"
        );
    }
}

/// Un recorrido urbano de `turns` cuadras: 26,4 m de recto y un giro de 90° de
/// 15 m de radio, a un lado y al otro.
fn streets(turns: usize) -> Vec<Segment> {
    (0..turns)
        .flat_map(|k| {
            let side = if k % 2 == 0 { FRAC_PI_2 } else { -FRAC_PI_2 };
            [straight(26.4), arc(15.0, side)]
        })
        .collect()
}

/// Líneas de `n` lados en total a los dos lados del recorrido, a entre `near` y
/// `far` m de él.
fn beside(path: &Path, n: usize, every: f64, (near, far): (f64, f64)) -> Vec<Obstacle> {
    let line = steerline_engine::path::sample(path, every);
    let rows = n.div_ceil(line.len() - 1);
    (0..rows)
        .map(|k| {
            let part = if rows > 1 {
                k as f64 / (rows - 1) as f64
            } else {
                0.0
            };
            let off = near + part * (far - near);
            let off = if k % 2 == 0 { off } else { -off };
            let aside = |p: &Pose| (p.x - off * p.heading.sin(), p.y + off * p.heading.cos());
            Obstacle {
                points: line.iter().map(aside).collect(),
                radius: 0.0,
            }
        })
        .collect()
}

/// De muchas líneas metidas manda la más honda, aunque cientos la tapen: un bus que
/// serpentea sobre una de través cada 20 cm, donde todas entran medio ancho, vuelve
/// y cruza su propia huella sobre una más. Ahí el borde más cercano son las
/// esquinas del cruce. Y entre las que cruzan de lado a lado, la que lo hace donde barre
/// más ancho.
#[test]
fn the_deepest_of_many_lines_is_found() {
    let mut segments: Vec<Segment> = (0..4)
        .map(|k| arc(150.0, if k % 3 == 0 { 0.2 } else { -0.2 }))
        .collect();
    segments.extend([arc(15.0, 1.5 * PI), straight(40.0)]);
    let path = Path {
        start: ORIGIN,
        segments,
    };
    let frames = simulate(&bus(), &path, STEP);
    let footprint = Footprint::new(&bus(), &frames);
    let line = steerline_engine::path::sample(&path, 0.2);
    // Donde el último recto cruza lo que ya se recorrió.
    let end = line[line.len() - 1];
    let crossing = line[..600]
        .iter()
        .min_by(|a, b| (a.x - end.x).abs().total_cmp(&(b.x - end.x).abs()))
        .unwrap();
    let around = |p: &Pose, turn: f64, from: f64, to: f64| {
        let (s, c) = (p.heading + turn).sin_cos();
        let ends = [from, to].map(|along| (p.x + along * c, p.y + along * s));
        wall(ORIGIN, &ends)
    };
    let mut walls: Vec<Obstacle> = line[..460]
        .iter()
        .map(|p| around(p, FRAC_PI_2, 0.0, 3.0))
        .collect();
    walls.push(around(crossing, 0.8, -0.3, 0.3));
    let deep = |walls: &[Obstacle]| {
        let check = footprint.check(Against::Body, walls, 0.0);
        nearest(&check).distance
    };
    let (alone, all) = (deep(&walls[460..]), deep(&walls));
    assert!(alone < -1.6 && deep(&walls[..460]) > -1.4, "{alone}");
    assert!((all - alone).abs() < 1.5e-4, "{all} / {alone}");

    // En el giro de 15 m barre 0,9 m más que en los de 150.
    let across = |p: &Pose| around(p, FRAC_PI_2, -5.0, 5.0);
    let mut walls: Vec<Obstacle> = line[..460].iter().map(across).collect();
    walls.push(across(&line[800]));
    let (alone, all) = (deep(&walls[460..]), deep(&walls));
    assert!(alone < -3.2 && deep(&walls[..460]) > -2.8, "{alone}");
    assert!((all - alone).abs() < 1.5e-4, "{all} / {alone}");
}

/// Entre cientos de muros que se meten casi lo mismo, el número es el del que se mete
/// más, aunque sea por menos de un milímetro: puede ser el que cambia el centímetro que
/// se escribe.
#[test]
fn the_deepest_of_many_alike_is_not_rounded_down() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let tip = |k: usize, deep: f64| {
        let x = 5.0 + 0.1 * k as f64;
        wall(ORIGIN, &[(x, HALF - deep), (x, 3.0)])
    };
    for (at, most) in [(1, 0.0809), (201, 0.0804), (398, 0.0806)] {
        let deep = |k: usize| if k == at { most } else { 0.08 };
        let walls: Vec<Obstacle> = (0..400).map(|k| tip(k, deep(k))).collect();
        let nearest = nearest(&footprint.check(Against::Body, &walls, 0.0));
        let short = most + nearest.distance;
        assert!(short.abs() < 1.5e-4, "{at}: faltan {} mm", short * 1e3);
    }
}

/// `n` rayas sueltas, como las de un achurado o unas juntas de pavimento: de hasta
/// 6 m, hacia cualquier lado y a no más de 6 m del recorrido.
fn dashes(path: &Path, n: usize) -> Vec<Obstacle> {
    let line = steerline_engine::path::sample(path, 0.5);
    let mut dice = 7u64;
    let mut roll = || {
        dice = dice
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (dice >> 33) as f64 / (1u64 << 31) as f64
    };
    (0..n)
        .map(|_| {
            let p = line[(roll() * line.len() as f64) as usize];
            let from = place(p, (0.0, 12.0 * roll() - 6.0));
            let (s, c) = (TAU * roll()).sin_cos();
            let long = 0.2 + 5.8 * roll();
            Obstacle {
                points: vec![from, (from.0 + long * c, from.1 + long * s)],
                radius: 0.0,
            }
        })
        .collect()
}

/// De dos muros que entran por un costado manda el más hondo, también si pasa junto al
/// frente de la última postura: corrida hacia adelante, su punta sale por ahí antes que
/// por el costado, y no por eso se mete menos.
#[test]
fn a_wall_beside_the_last_pose_is_not_dismissed() {
    let frames = drive(&bus(), ORIGIN, &[straight(50.0)]);
    let footprint = Footprint::new(&bus(), &frames);
    let going_in = |x: f64, by: f64| wall(ORIGIN, &[(x, 3.0), (x, HALF - by)]);
    for k in 0..40 {
        let ahead = 50.0 + NOSE - 0.01 * f64::from(k);
        for (deep, other) in [(0.7, 0.6), (0.7, 0.65), (0.95, 0.6)] {
            let walls = [going_in(20.0, other), going_in(ahead, deep)];
            let check = footprint.check(Against::Body, &walls, 0.0);
            let off = nearest(&check).distance + deep;
            assert!(
                off.abs() < 0.0011,
                "a {ahead:.2} m, {deep} y {other}: {off}"
            );
        }
    }
}

/// Lo que tarda: 100 m de calle con unos 2400 lados, y 10 km con 100 000, todos
/// a pocos metros del vehículo. Las dos clases de línea, y la holgura. Cinco veces más con
/// decenas de líneas metidas en la huella de punta a punta, y ocho en lo peor: con todos
/// los lados sueltos, y la mitad atravesados en ella.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn checking_is_fast() {
    for (id, turns, sides, every, limit) in [
        ("aashto-bus-12", 2, 2400, 0.25, 0.2),
        ("redevu-tracto-semirremolque", 2, 2400, 0.25, 0.2),
        ("aashto-bus-12", 200, 100_000, 0.5, 10.0),
        ("redevu-tracto-semirremolque", 200, 100_000, 0.5, 10.0),
    ] {
        let v = common::vehicle(id);
        let path = Path {
            start: FAR,
            segments: streets(turns),
        };
        let frames = simulate(&v, &path, STEP);
        for (name, obstacles, limit) in [
            ("libre", beside(&path, sides, every, (4.5, 9.0)), limit),
            (
                "choca",
                beside(&path, sides, every, (0.4, 6.0)),
                5.0 * limit,
            ),
            ("cruza", dashes(&path, sides), 8.0 * limit),
        ] {
            let clock = std::time::Instant::now();
            let footprint = Footprint::new(&v, &frames);
            let built = clock.elapsed();
            let kerbs = footprint.check(Against::Wheels, &obstacles, 0.3);
            let wheels = clock.elapsed() - built;
            let walls = footprint.check(Against::Body, &obstacles, 0.3);
            let took = clock.elapsed();
            eprintln!(
                "{id}, {} posturas, {name}: {took:.1?} (árboles {built:.1?}, ruedas {wheels:.1?}, carrocería {:.1?}); {:.3} y {:.3} m",
                frames.len(),
                took - built - wheels,
                kerbs.nearest.unwrap().distance,
                walls.nearest.unwrap().distance,
            );
            assert!(took.as_secs_f64() < limit, "{id} {name}: {took:?}");
        }
        if turns < 100 {
            let body = sweep(&v, &frames, 5.0).body;
            let clock = std::time::Instant::now();
            let out = outline(&body, 0.3);
            eprintln!("  holgura: {:.1?}, {} anillos", clock.elapsed(), out.len());
        }
    }
}

/// Lo peor que puede traer un plano se resuelve en segundos, sin pasar más que unos pocos
/// sin dar señales: un camión que da vueltas en un patio, miles de vértices en 5 cm, como
/// los de un detalle dibujado a otra escala, y una sola línea de cientos de miles.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn the_worst_drawings_take_seconds() {
    let timed = |name: &str, footprint: &Footprint, lines: &[Obstacle], limit: f64| {
        for against in [Against::Wheels, Against::Body] {
            let clock = std::time::Instant::now();
            let (last, most) = (std::cell::Cell::new(clock), std::cell::Cell::new(0.0f64));
            let rest = || {
                most.set(most.get().max(last.get().elapsed().as_secs_f64()));
                last.set(std::time::Instant::now());
            };
            let check = footprint.check_resting(against, lines, 0.3, &rest);
            rest();
            let (took, quiet) = (clock.elapsed().as_secs_f64(), most.get());
            let deep = nearest(&check).distance;
            eprintln!("{name}, {against:?}: {took:.1} s, {quiet:.1} s callado; {deep:.3} m");
            assert!(
                took < limit && quiet < 3.0,
                "{name}: {took:.1} s, {quiet:.1} s"
            );
        }
    };
    let v = common::vehicle("aashto-wb-20");
    let r = 1.05 * v.min_front_axle_radius();
    let laps = (0..8).flat_map(|k| {
        let side = if k % 3 == 0 { -1.0 } else { 1.0 };
        [arc(r, side * 4.0), straight(6.0)]
    });
    let yard = Footprint::new(&v, &drive(&v, ORIGIN, &laps.collect::<Vec<_>>()));
    let [x0, y0, x1, y1] = yard.bounds();
    // Cien muros que entran por abajo y terminan en cualquier parte.
    let part = |k: usize, by: f64| (k as f64 * by).fract();
    let walls: Vec<Obstacle> = (0..100)
        .map(|k| {
            let end = (
                x0 + (x1 - x0) * part(k, 0.618_034),
                y0 + (y1 - y0) * part(k, 0.754_878),
            );
            wall(
                ORIGIN,
                &[(x0 + (x1 - x0) * part(k, 0.414_214), y0 - 5.0), end],
            )
        })
        .collect();
    timed("un patio", &yard, &walls, 15.0);

    let street = Footprint::new(&bus(), &drive(&bus(), ORIGIN, &[straight(50.0)]));
    let dots: Vec<Point> = (0..40_000)
        .map(|k| {
            (
                20.0 + 0.05 * part(k, 0.618_034),
                0.9 + 0.05 * part(k, 0.754_878),
            )
        })
        .collect();
    timed(
        "40 000 vértices juntos",
        &street,
        &[wall(ORIGIN, &dots)],
        10.0,
    );
    // Lo mismo, en líneas sueltas.
    let loose: Vec<Obstacle> = dots.windows(2).map(|side| wall(ORIGIN, side)).collect();
    timed("40 000 líneas en 5 cm", &street, &loose, 10.0);
    // Y en varias casillas, cada una de su lado.
    let at = |k: u32| 0.001 * f64::from(k);
    let grid: Vec<Obstacle> = (0..120 * 120)
        .map(|k| (20.0 + at(k % 120), 0.9 + at(k / 120)))
        .map(|(x, y)| wall(ORIGIN, &[(x, y), (x + 0.001, y + 0.0004)]))
        .collect();
    timed("14 400 líneas en 12 cm", &street, &grid, 10.0);
    let long: Vec<Point> = (0..300_000)
        .map(|k| {
            (
                50.0 * f64::from(k) / 3e5,
                0.9 + 0.3 * (0.37 * f64::from(k)).sin(),
            )
        })
        .collect();
    timed(
        "300 000 vértices a lo largo",
        &street,
        &[wall(ORIGIN, &long)],
        40.0,
    );
}

/// Un plano puede traer miles de barras atravesadas en la huella, casi tocándose, como las de
/// una rejilla o las de un achurado descompuesto.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn the_bars_of_many_grates_take_seconds() {
    let footprint = Footprint::new(&bus(), &drive(&bus(), ORIGIN, &[straight(500.0)]));
    let bars: Vec<Obstacle> = (0..28_000)
        .map(|k| {
            let x = 15.0 + 12.0 * f64::from(k / 700) + 0.01 * f64::from(k % 700);
            wall(ORIGIN, &[(x, -1.8), (x, 1.8)])
        })
        .collect();
    for (against, side) in [(Against::Wheels, 1.2), (Against::Body, HALF)] {
        let clock = std::time::Instant::now();
        let deep = nearest(&footprint.check(against, &bars, 0.3)).distance;
        let took = clock.elapsed().as_secs_f64();
        eprintln!("40 rejillas de 700 barras, {against:?}: {took:.1} s; {deep:.3} m");
        assert!((deep + 1.8 + side).abs() < 0.02, "{against:?}: {deep}");
        assert!(took < 10.0, "{against:?}: {took:.1} s");
    }
}
