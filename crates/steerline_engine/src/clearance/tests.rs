//! Lo que se mide contra lo que barre de verdad el vehículo, en recorridos al
//! azar: contra la huella que se dibuja y contra pasos mucho más finos.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::*;
use crate::free::{solve_curve, FreeSteer, Reverse};
use crate::kinematics::{simulate, steer_after};
use crate::library::builtin;
use crate::path::{
    end_pose, is_reverse, length, solve_tangent, stop_and_steer, transition_length, Click, Path,
    Pose, Segment, Solved,
};
use crate::reverse;
use crate::sweep::{preview, sweep};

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

/// Cuántas veces se repite algo: pocas sin optimizar, que tarda veinte veces más.
const fn times(few: usize, many: usize) -> usize {
    if cfg!(debug_assertions) {
        few
    } else {
        many
    }
}

/// Números al azar entre 0 y 1, siempre los mismos.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as f64) / (1u64 << 31) as f64
    }

    fn between(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * self.roll()
    }
}

fn vehicle(id: &str) -> Vehicle {
    builtin().into_iter().find(|v| v.id == id).unwrap()
}

/// Unos clics al azar desde `start`: hacia adelante, por un arco tangente o girando
/// el volante, detenido o en marcha, y en marcha atrás, desde el eje trasero. Al
/// retroceder un remolque se cruza: una sola vez, y no más de 5 m.
fn wander(v: &Vehicle, start: Pose, dice: &mut Dice) -> Path {
    let r = v.min_front_axle_radius().max(4.0);
    let tows = v.units.len() > 1;
    let (mut at, mut steer, mut segments) = (start, 0.0, Vec::new());
    for _ in 0..2 + (dice.roll() * 4.0) as usize {
        let (back, how) = (dice.roll() < 0.35, dice.roll());
        if back && tows && segments.iter().any(is_reverse) {
            continue;
        }
        let (from, wide) = if back {
            (v.reverse_guide(at, steer), 0.8)
        } else {
            (at, 1.3)
        };
        let toward = from.heading + dice.between(-wide, wide);
        let away = dice.between(1.0, 1.0 + 2.0 * r);
        let click = Click {
            x: from.x + away * toward.cos(),
            y: from.y + away * toward.sin(),
        };
        let solved = if back {
            reverse::solve(v, at, steer, click, Reverse::Straight)
        } else if how < 0.4 {
            stop_and_steer(v, at, steer, click, None)
        } else if how < 0.6 || !v.steers_in_place() || v.is_rear_only() {
            solve_tangent(at, click, r)
        } else {
            let (wheelbase, lock) = (v.steering_wheelbase(), v.front_steer_limit());
            solve_curve(at, steer, click, wheelbase, lock, &FreeSteer::default())
        };
        let (Solved::Segments(more) | Solved::Clamped { segments: more, .. }) = solved else {
            continue;
        };
        let most = if back && tows { 5.0 } else { 40.0 };
        if more.iter().map(length).sum::<f64>() > most {
            continue;
        }
        steer = steer_after(v, at, steer, &more);
        at = end_pose(at, &more);
        segments.extend(more);
    }
    if segments.is_empty() {
        segments.push(Segment::Straight { length: 3.0 });
    }
    Path { start, segments }
}

/// Lo que separa a `x` de las piezas de `tracks`; 0 si lo cubren.
fn off(tracks: &[&Track], x: Point) -> f64 {
    let mut best = Closest::NONE;
    Search::new(tracks.to_vec()).nearest((x, x), 0.0, &mut best);
    best.off
}

/// Las piezas con que se dibuja la huella, sin los neumáticos.
fn drawn(footprint: &Footprint) -> Vec<&Track> {
    let tracks = footprint.tracks.iter();
    tracks
        .filter(|track| matches!(track.part, Part::Piece(_)) && !track.wheels)
        .collect()
}

/// Lo que separa a `x` del borde de `rings`.
fn border(rings: &[Vec<Point>], x: Point) -> f64 {
    let sides = rings
        .iter()
        .flat_map(|ring| ring.iter().zip(ring.iter().cycle().skip(1)));
    sides
        .map(|(a, b)| to_side(x, *a, (b.0 - a.0, b.1 - a.1)).0)
        .fold(f64::INFINITY, f64::min)
}

/// Dentro de la región par-impar de `rings`.
fn inside(rings: &[Vec<Point>], p: Point) -> bool {
    let mut inside = false;
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            if (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) > p.0 {
                inside = !inside;
            }
        }
    }
    inside
}

/// Medir contra las piezas, en su árbol, da lo mismo que contra el contorno de la
/// huella que se dibuja, a 0,01 mm: la distancia de un punto de afuera y lo que
/// se mete uno de adentro, en el origen y en un plano georreferenciado.
#[test]
fn the_pieces_measure_the_same_as_the_drawn_sweep() {
    let mut dice = Dice(5);
    for (round, id) in [
        "aashto-bus-12",
        "redevu-tracto-semirremolque",
        "ficha-bus-mercedes-benz-ecitaro-g",
        "ficha-horquilla-linde-h25d",
        "ficha-minicargador-bobcat-s650",
        "ficha-dumper-cat-745",
        "ficha-motoniveladora-cat-140",
        "ficha-portuario-kalmar-drg450",
        "ca-bc-camion-maderero",
    ]
    .into_iter()
    .enumerate()
    {
        let v = vehicle(id);
        let start = if round % 2 == 0 { ORIGIN } else { FAR };
        let path = wander(&v, start, &mut dice);
        let frames = simulate(&v, &path, 0.05);
        let rings = sweep(&v, &frames, 5.0).body;
        let footprint = Footprint::new(&v, &frames);
        let tracks = drawn(&footprint);
        let mut search = Search::new(tracks.clone());
        let mut within = 0;
        let points = times(15, 150);
        for _ in 0..points {
            let near = &frames[(dice.roll() * frames.len() as f64) as usize].units[0];
            let (ahead, left) = (dice.between(-0.8, 1.2), dice.between(-1.5, 1.5));
            let x = near.world_point(ahead * v.units[0].length, left * v.units[0].width);
            let edge = border(&rings, x);
            if inside(&rings, x) {
                within += 1;
                let side = Side {
                    line: (x, x),
                    radius: 0.0,
                };
                let deep = deepest(&mut search, &[(side, None)], None, &mut || {})
                    .unwrap()
                    .distance;
                assert!((deep + edge).abs() < 1e-5, "{id} {x:?}: {deep} / {edge}");
            } else {
                let got = off(&tracks, x);
                assert!((got - edge).abs() < 1e-5, "{id} {x:?}: {got} / {edge}");
            }
        }
        assert!(within > 0 && within < points, "{id}: {within}");
    }
}

/// El contorno de los neumáticos que asoman no deja ninguno afuera, y no se aparta de
/// ellos más de 1 cm, en recorridos al azar y en uno de 2 km.
#[test]
fn the_tyres_that_stick_out_have_their_outline() {
    let mut dice = Dice(11);
    let long = |k: i32| {
        let sweep = if k % 2 == 0 { 0.3 } else { -0.3 };
        Segment::Arc {
            radius: 400.0,
            sweep,
        }
    };
    for (id, start) in [
        ("aashto-bus-14", ORIGIN),
        ("redevu-tracto-semirremolque", FAR),
        ("aashto-bus-14", FAR),
    ] {
        let v = vehicle(id);
        let path = if id == "aashto-bus-14" && start == FAR {
            let segments = (0..17).map(long).collect();
            Path { start, segments }
        } else {
            wander(&v, start, &mut dice)
        };
        let footprint = Footprint::new(&v, &simulate(&v, &path, 0.05));
        let rings = footprint.tyres_outside(&|| {});
        let tracks = footprint.tracks.iter().filter(|track| track.body);
        let tyres: Vec<&Track> = tracks
            .filter(|track| matches!(track.part, Part::Tyre(..)))
            .collect();
        assert!(!tyres.is_empty() && !rings.is_empty(), "{id}");
        let mut points = Vec::new();
        for track in &tyres {
            let steps = track.part.steps().len();
            for _ in 0..times(40, 400) {
                let step = (dice.roll() * steps as f64) as usize;
                track.part.points(&track.poses, step, &mut points);
                for &x in &points {
                    assert!(inside(&rings, x) || border(&rings, x) < 1e-6, "{id} {x:?}");
                }
            }
        }
        for x in rings.iter().flatten().step_by(7) {
            assert!(off(&tyres, *x) < 0.01, "{id} {x:?}: {}", off(&tyres, *x));
        }
    }
}

/// Lo más hondo de un muro que entra al azar es lo que da medir cada milímetro
/// contra el contorno de la huella, y las marcas, los tramos que da medir cada
/// medio centímetro.
#[test]
fn a_wall_goes_as_deep_as_its_deepest_point() {
    let mut dice = Dice(23);
    for id in [
        "redevu-tracto-semirremolque",
        "ficha-cargador-cat-950gc",
        "aashto-su-9",
    ] {
        let v = vehicle(id);
        let path = wander(&v, ORIGIN, &mut dice);
        let frames = simulate(&v, &path, 0.05);
        let rings = sweep(&v, &frames, 5.0).body;
        let footprint = Footprint::new(&v, &frames);
        let mut search = Search::new(drawn(&footprint));
        let mut touched = 0;
        for _ in 0..times(6, 40) {
            let near = &frames[(dice.roll() * frames.len() as f64) as usize].units[0];
            let p = near.world_point(dice.between(-9.0, 9.0), dice.between(-4.0, 4.0));
            let (turn, long) = (dice.between(0.0, TAU), dice.between(1.0, 5.0));
            let q = (p.0 + long * turn.cos(), p.1 + long * turn.sin());
            let side = Side {
                line: (p, q),
                radius: dice.between(0.0, 0.1),
            };
            let signed = |t: f64| {
                let x = along(p, q, t);
                let edge = border(&rings, x);
                if inside(&rings, x) {
                    -edge
                } else {
                    edge
                }
            };
            let n = (long / 0.005).ceil();
            let samples: Vec<f64> = (0..=n as usize).map(|k| signed(k as f64 / n)).collect();
            let mut marks = Marks::default();
            search.marks(marks.of(side.line, side.radius + TOUCH, side.radius + 0.3));
            for (reach, spans) in [
                (side.radius + TOUCH, &marks.touched),
                (side.radius + 0.3, &marks.close),
            ] {
                let marked: f64 = spans.iter().map(|(a, b)| (b - a) * long).sum();
                let sampled = samples.iter().filter(|&&s| s <= reach).count() as f64 * 0.005;
                assert!(
                    (marked - sampled).abs() < 0.03,
                    "{id}: {marked} / {sampled}"
                );
            }
            if samples.iter().all(|&s| s > -0.002) {
                continue;
            }
            touched += 1;
            let fine = (long / 0.001).ceil();
            let deepest_sample = (0..=fine as usize)
                .map(|k| signed(k as f64 / fine))
                .fold(f64::INFINITY, f64::min);
            let got = deepest(&mut search, &[(side, None)], None, &mut || {})
                .unwrap()
                .distance
                + side.radius;
            assert!(
                (-6e-4..=2e-4).contains(&(got - deepest_sample)),
                "{id}: {got} / {deepest_sample}"
            );
        }
        assert!(touched > 1, "{id}: {touched}");
    }
}

/// Donde se pasa muchas veces por el mismo lugar, unir el borde por casillas cuesta más
/// que unirlo entero: se une entero en cuanto se ha gastado eso, y da lo mismo.
#[test]
fn the_edge_of_a_yard_is_joined_twice_at_most() {
    let v = vehicle("aashto-bus-12");
    let radius = 1.1 * v.min_front_axle_radius();
    let laps = (0..6).flat_map(|k| {
        let sweep = if k % 3 == 0 { -4.0 } else { 4.0 };
        [
            Segment::Arc { radius, sweep },
            Segment::Straight { length: 5.0 },
        ]
    });
    let path = Path {
        start: ORIGIN,
        segments: laps.collect(),
    };
    let frames = simulate(&v, &path, 0.05);
    let footprint = Footprint::new(&v, &frames);
    let mut search = Search::new(drawn(&footprint));
    let all = search.steps();
    let mut rest = || {};
    let mut borders = Borders {
        cells: HashMap::new(),
        joined: 0,
        rest: &mut rest,
    };
    let mut dice = Dice(3);
    let rings = sweep(&v, &frames, 5.0).body;
    for _ in 0..times(20, 200) {
        let pose = &frames[(dice.roll() * frames.len() as f64) as usize].units[0];
        let x = pose.world_point(dice.between(-2.0, 8.0), dice.between(-1.0, 1.0));
        // El más cercano a cualquier punto de un metro alrededor.
        let line = ((x.0 - 0.5, x.1), (x.0 + 0.5, x.1));
        let edges = borders.near(&mut search, line, None, 1.0).unwrap();
        let off = edges.iter().map(|&(a, edge)| to_side(x, a, edge).0);
        let (off, want) = (off.fold(f64::INFINITY, f64::min), border(&rings, x));
        assert!((off - want).abs() < 1e-5, "{x:?}: {off} / {want}");
    }
    // Lo gastado antes, la última casilla y el borde entero.
    let joined = borders.joined;
    assert!(all < joined && joined <= 3 * all, "{joined} de {all}");
}

/// Una caja metida entera en lo que barre un recorrido al azar, con marcha atrás y pasadas
/// que se montan, queda libre si se la corre lo que dice el número y 1 cm más, hacia donde
/// lo dice. De la carrocería, corrida la mitad no lo queda en ninguna de 8 direcciones.
#[test]
fn what_is_wholly_inside_comes_out_if_it_is_moved() {
    let mut dice = Dice(41);
    let mut boxes = [0; 2];
    for id in [
        "aashto-bus-12",
        "redevu-tracto-semirremolque",
        "aashto-su-9",
    ] {
        let v = vehicle(id);
        for _ in 0..times(4, 40) {
            let path = wander(&v, ORIGIN, &mut dice);
            let frames = simulate(&v, &path, 0.05);
            let footprint = Footprint::new(&v, &frames);
            for against in [Against::Body, Against::Wheels] {
                let tracks = footprint.tracks.iter().filter(|track| match against {
                    Against::Body => track.body,
                    Against::Wheels => track.wheels,
                });
                let tracks: Vec<&Track> = tracks.collect();
                let mut touching = Search::new(tracks.clone());
                let mut region = match against {
                    Against::Body => Search::new(tracks),
                    Against::Wheels => footprint.between(),
                };
                for _ in 0..10 {
                    let near = &frames[(dice.roll() * frames.len() as f64) as usize];
                    let near = near.units[(dice.roll() * near.units.len() as f64) as usize];
                    let at = near.world_point(dice.between(-3.0, 9.0), dice.between(-1.4, 1.4));
                    let (long, wide) = (dice.between(0.2, 4.0), dice.between(0.2, 1.8));
                    let (s, c) = dice.between(0.0, PI).sin_cos();
                    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
                    let corner = |k: usize| {
                        let (a, b) = (corners[k % 4].0 * long, corners[k % 4].1 * wide);
                        (at.0 + a * c - b * s, at.1 + a * s + b * c)
                    };
                    let car = [Obstacle {
                        points: (0..5).map(corner).collect(),
                        radius: 0.0,
                    }];
                    let found = chains(&mut region, None, car.iter().enumerate(), &mut || {});
                    if found.len() != 1 || !found[0].is_inside() {
                        continue;
                    }
                    let found = footprint.check(against, &car, 0.0).nearest.unwrap();
                    if found.distance > -0.05 {
                        continue;
                    }
                    boxes[against as usize] += 1;
                    let mut is_free = |x: f64, y: f64| {
                        let mut sides = car[0].points.windows(2);
                        sides.all(|w| {
                            let [p, q] = [w[0], w[1]].map(|p| (p.0 + x, p.1 + y));
                            !touching.touches(p, q, TOUCH)
                        })
                    };
                    let (from, to) = (found.on_obstacle, found.on_vehicle);
                    let by = 1.0 - 0.01 / found.distance;
                    let out = is_free(by * (to.0 - from.0), by * (to.1 - from.1));
                    assert!(out, "{id} {against:?} {at:?}: {found:?}");
                    // Entre las ruedas puede haber un hueco en que cabe justo, y no se ve.
                    for k in 0..if against == Against::Body { 8 } else { 0 } {
                        let (s, c) = (f64::from(k) * TAU / 8.0).sin_cos();
                        let half = -0.5 * found.distance;
                        let out = is_free(half * c, half * s);
                        assert!(!out, "{id} {against:?} {at:?}: {found:?}");
                    }
                }
            }
        }
    }
    let least = times(20, 200);
    assert!(boxes.iter().all(|&n| n > least), "{boxes:?}");
}

/// Lo más que se quedan cortas las piezas de `coarse` para cubrir las posturas de
/// `fine`, que son mucho más seguidas: la carrocería que se dibuja y los
/// neumáticos, en unas `poses` de ellas.
fn misses(coarse: &Footprint, fine: &Footprint, poses: usize) -> (f64, f64) {
    let wheels: Vec<&Track> = coarse.tracks.iter().filter(|track| track.wheels).collect();
    let bodies = drawn(coarse);
    let mut worst = (0.0f64, 0.0f64);
    let mut points = Vec::new();
    for track in &fine.tracks {
        let (against, worst) = if track.wheels {
            (&wheels, &mut worst.1)
        } else {
            (&bodies, &mut worst.0)
        };
        let last = track.part.steps().len() - 1;
        for step in (0..last).step_by(last / poses + 1).chain([last]) {
            let k = track.part.steps()[step].1 as usize;
            points.clear();
            track.part.at(&track.poses, step, k, &mut points);
            for &x in &points {
                *worst = worst.max(off(against, x));
            }
        }
    }
    worst
}

/// Ningún contacto que vea un paso de 4 mm queda callado, con marcha atrás y
/// giros detenidos: ni la carrocería ni los neumáticos se quedan cortos más de lo
/// que cubre `TOUCH`, con holgura.
#[test]
fn no_pose_of_a_finer_run_is_missed() {
    let mut dice = Dice(77);
    for id in [
        "aashto-p",
        "aashto-bus-12",
        "redevu-tracto-semirremolque",
        "ficha-bus-mercedes-benz-ecitaro-g",
        "dk-vr-bus-biarticulado",
        "ca-bc-camion-maderero",
        "ficha-horquilla-linde-h25d",
        "ficha-minicargador-bobcat-s650",
        "ficha-grua-tadano-gr-500exl",
        "ficha-dumper-cat-745",
        "ficha-motoniveladora-cat-140",
    ] {
        let v = vehicle(id);
        for _ in 0..times(1, 5) {
            let path = wander(&v, ORIGIN, &mut dice);
            let coarse = Footprint::new(&v, &simulate(&v, &path, 0.05));
            let fine = Footprint::new(&v, &simulate(&v, &path, 0.004));
            let (body, wheels) = misses(&coarse, &fine, 150);
            assert!(body < 0.7 * TOUCH, "{id}: carrocería, {} mm", body * 1e3);
            assert!(wheels < 0.7 * TOUCH, "{id}: ruedas, {} mm", wheels * 1e3);
        }
    }
}

/// Una motoniveladora que retrocede doblada pasa sus ruedas de un tope al otro
/// donde el bastidor le queda recto, y no en la postura de antes. En una curva que
/// recién empieza, los neumáticos del final van tan girados como llegan.
#[test]
fn the_tyres_turn_where_they_should() {
    let grader = vehicle("ficha-motoniveladora-cat-140");
    let back = |length: f64, from_steer: f64, side: f64| Segment::Reverse {
        length,
        curvature: side / grader.min_rear_axle_radius(),
        wheelbase: grader.wheelbase(),
        from_steer,
        rear_ratio: 0.0,
        frame: grader.frame_steer(),
    };
    let bent = steer_after(&grader, ORIGIN, 0.0, &[back(3.0, 0.0, 1.0)]);
    let straightens = vec![back(3.0, 0.0, 1.0), back(1.5, bent, -1.0)];
    let mut runs = vec![(grader.clone(), straightens, 3.0)];
    for id in ["aashto-p", "aashto-bus-12", "ficha-motoniveladora-cat-140"] {
        let v = vehicle(id);
        let arc = Segment::Arc {
            radius: v.min_front_axle_radius(),
            sweep: 0.13,
        };
        runs.push((v, vec![Segment::Straight { length: 1.0 }, arc], 0.8));
    }
    for (v, segments, from) in runs {
        let path = Path {
            start: ORIGIN,
            segments,
        };
        let swept = |step: f64| {
            let frames = simulate(&v, &path, step);
            let after = frames.partition_point(|f| f.s < from);
            Footprint::new(&v, &frames[after..])
        };
        let (_, wheels) = misses(&swept(0.05), &swept(0.004), 1000);
        assert!(wheels < 0.3 * TOUCH, "{}: {} mm", v.id, wheels * 1e3);
    }
}

/// Donde el volante cambia de sentido dentro de un paso, entre dos posturas, las
/// ruedas llegan más allá de como van en las dos: al girarlo en marcha, a un ritmo
/// por metro, y donde un arco sigue a otro para el otro lado. Tampoco se pierde si el
/// recorrido empieza o termina en ese paso.
#[test]
fn the_tyres_reach_where_the_steering_turns_back() {
    let straight = |length| Segment::Straight { length };
    let vehicles = [
        ("aashto-bus-12", false),
        ("ficha-minero-cat-798-ac", false),
        ("ficha-grua-tadano-gr-500exl", true),
        ("aashto-p", false),
        ("redevu-tracto-semirremolque", false),
    ];
    for (id, counterphase) in vehicles.into_iter().take(times(2, 5)) {
        let mut v = vehicle(id);
        if counterphase {
            v.units[0].set_counterphase(true).unwrap();
        }
        let most = 0.9 * v.front_steer_limit();
        let rate = FreeSteer::default().rate(v.front_steer_limit());
        let turn = |from_steer: f64, to_steer: f64| Segment::Transition {
            length: transition_length(from_steer, to_steer, rate),
            from_steer,
            to_steer,
            wheelbase: v.steering_wheelbase(),
        };
        let radius = 1.1 * v.min_front_axle_radius();
        let arc = |sweep| Segment::Arc { radius, sweep };
        for part in 0..times(2, 4) {
            // Dónde cae el cambio dentro de un paso.
            let first = straight(0.5 + 0.0125 * part as f64);
            for segments in [
                vec![first, turn(0.0, most), turn(most, -most), turn(-most, 0.0)],
                vec![first, arc(0.4), arc(-0.5), straight(1.0)],
            ] {
                let path = Path {
                    start: ORIGIN,
                    segments,
                };
                let (coarse, fine) = (simulate(&v, &path, 0.05), simulate(&v, &path, 0.002));
                // Las posturas entre dos de `coarse`.
                let between = |frames: &[Frame], first: usize, last: usize| {
                    let (from, to) = (coarse[first].s - 1e-9, coarse[last].s + 1e-9);
                    let from = frames.partition_point(|f| f.s < from);
                    let to = frames.partition_point(|f| f.s <= to);
                    Footprint::new(&v, &frames[from..to])
                };
                let mut change = 0.0;
                for segment in &path.segments[..path.segments.len() - 1] {
                    change += length(segment);
                    let at = coarse.partition_point(|f| f.s < change);
                    let step = between(&fine, at - 1, at);
                    for (first, last) in [(at - 5, at + 5), (at - 1, at + 5), (at - 5, at)] {
                        let (_, wheels) = misses(&between(&coarse, first, last), &step, 100);
                        assert!(
                            wheels < 0.5 * TOUCH,
                            "{id}, {part}, a {change:.2} m, de {first} a {last}: {} mm",
                            wheels * 1e3
                        );
                    }
                }
            }
        }
    }
}

/// Los pasos en que la carrocería va recta se juntan en uno; los de una rueda que
/// gira mientras tanto, no: faltaría lo que asoma en medio.
#[test]
fn a_tyre_that_turns_along_a_straight_run_is_not_missed() {
    let v = vehicle("aashto-bus-12");
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Straight { length: 5.0 }],
    };
    let mut frames = simulate(&v, &path, 0.05);
    for f in &mut frames {
        f.arrives = 0.5 * (PI * f.s / 5.0).sin();
    }
    let footprint = Footprint::new(&v, &frames);
    assert_eq!(drawn(&footprint)[0].part.steps().len(), 1);
    let wheels: Vec<&Track> = footprint.tracks.iter().filter(|t| t.wheels).collect();
    let mut corners = Vec::new();
    for track in &wheels {
        for k in 0..frames.len() {
            corners.clear();
            track.part.at(&track.poses, 0, k, &mut corners);
            for &x in &corners {
                let off = off(&wheels, x);
                assert!(off < 1e-9, "postura {k}: {off}");
            }
        }
    }
}

/// Los vehículos de la biblioteca, a tope: 90° a un lado y al otro entre dos
/// rectos.
#[test]
#[cfg_attr(debug_assertions, ignore = "largo: correr en release")]
fn no_vehicle_of_the_library_is_missed_at_full_lock() {
    let mut worst = [(0.0, String::new()), (0.0, String::new())];
    for v in builtin() {
        let radius = v.min_front_axle_radius();
        let arc = |sweep| Segment::Arc { radius, sweep };
        let path = Path {
            start: ORIGIN,
            segments: vec![
                Segment::Straight { length: 3.013 },
                arc(FRAC_PI_2),
                arc(-FRAC_PI_2),
                Segment::Straight { length: 5.0 },
            ],
        };
        let coarse = Footprint::new(&v, &simulate(&v, &path, 0.05));
        let fine = Footprint::new(&v, &simulate(&v, &path, 0.0025));
        let (body, wheels) = misses(&coarse, &fine, 50);
        for (worst, found) in worst.iter_mut().zip([body, wheels]) {
            if found > worst.0 {
                *worst = (found, v.id.clone());
            }
        }
    }
    let [body, wheels] = worst;
    eprintln!("carrocería: {body:?}; ruedas: {wheels:?}");
    assert!(body.0 < 0.7 * TOUCH, "{body:?}");
    assert!(wheels.0 < 0.7 * TOUCH, "{wheels:?}");
}

/// Las trazas que se dibujan van dentro de lo que pisan las ruedas, en toda la
/// biblioteca y con cada clase de dirección: los neumáticos están donde el dibujo
/// los pone, y giran hacia donde giran. La traza es la del eje equivalente; los de
/// su grupo van delante y detrás de él, y en una curva, un poco al costado, a lo
/// más 5 mm. No los dos ejes delanteros del camión B4-1 del DG-2018, a 0,85 m del
/// equivalente: ahí van hasta 6 cm al costado de una traza que ninguno sigue.
#[test]
fn the_drawn_wheel_traces_are_under_the_tyres() {
    for v in builtin().into_iter().step_by(times(5, 1)) {
        let r = 1.1 * v.min_front_axle_radius();
        let arc = |radius, sweep| Segment::Arc { radius, sweep };
        let path = Path {
            start: ORIGIN,
            segments: vec![
                Segment::Straight { length: 2.0 },
                arc(r, 0.8),
                arc(1.3 * r, -0.6),
                Segment::Straight { length: 2.0 },
            ],
        };
        let frames = simulate(&v, &path, 0.05);
        let traces = preview(&v, &frames, 5.0).wheels;
        let footprint = Footprint::new(&v, &frames);
        let tracks: Vec<&Track> = footprint.tracks.iter().filter(|t| t.wheels).collect();
        // Lejos de los extremos, que ahí un eje del grupo aún no pasa.
        let last = frames[frames.len() - 1].s;
        let followed = if v.id == "dg2018-b4-1" { 2 } else { 0 };
        for (i, trace) in traces.iter().enumerate().skip(followed) {
            let middle = trace.iter().zip(&frames);
            for (x, f) in middle
                .filter(|(_, f)| f.s > 2.0 && f.s < last - 2.0)
                .step_by(7)
            {
                let off = off(&tracks, *x);
                assert!(off < 0.005, "{} traza {i}, s {}: {off}", v.id, f.s);
            }
        }
    }
}

/// En un giro en régimen, cada rueda directriz rueda sin arrastrarse: su plano es
/// perpendicular a la recta que la une con el centro de giro, con dirección
/// delantera, trasera, en contrafase y con el bastidor doblado. Las de un eje que
/// gira en un remolque van paralelas, y lo que se aparta una lo compensa la otra.
#[test]
fn a_steered_tyre_points_along_its_circle() {
    let (mut steered, mut towed) = (0, 0);
    let library = builtin();
    let every = times(5, 1);
    let with_towed = ["ca-bc-camion-maderero", "dk-vr-bus-biarticulado"];
    let some = library.iter().enumerate();
    for (_, v) in some.filter(|(i, v)| i % every == 0 || with_towed.contains(&v.id.as_str())) {
        for side in [1.0, -1.0] {
            let radius = 1.1 * v.min_front_axle_radius();
            let sweep = side * 3.0 * TAU;
            let path = Path {
                start: ORIGIN,
                segments: vec![Segment::Arc { radius, sweep }],
            };
            let frames = simulate(v, &path, 0.05);
            let footprint = Footprint::new(v, &frames[frames.len() - 3..]);
            let mut pair = 0.0;
            for track in &footprint.tracks {
                let Part::Tyre(tyre, _) = &track.part else {
                    continue;
                };
                if !tyre.is_steered() {
                    continue;
                }
                let mut corners = Vec::new();
                tyre.at(&track.poses, 2, &mut corners);
                // De la esquina de atrás a la de adelante, y de su centro al del
                // giro.
                let (a, b, behind) = (corners[0], corners[2], corners[3]);
                let ahead = (a.0 - behind.0, a.1 - behind.1);
                let toward = (-(a.0 + b.0) / 2.0, side * radius - (a.1 + b.1) / 2.0);
                let off = (ahead.0 * toward.0 + ahead.1 * toward.1)
                    / (ahead.0.hypot(ahead.1) * toward.0.hypot(toward.1));
                if tyre.unit == 0 {
                    steered += 1;
                    let degrees = off.asin().to_degrees();
                    assert!(off.abs() < 2e-3, "{}: {degrees:.3}°", v.id);
                } else {
                    towed += 1;
                    pair += off;
                }
            }
            assert!(pair.abs() < 0.02, "{}, remolque: {pair}", v.id);
        }
    }
    // Dos por lado en casi todos.
    assert!(steered > times(340, 1700), "{steered}");
    assert!(towed >= 8, "{towed}");
}

/// Donde se montan dos pasadas que se cruzan a 20°, el costado que se sigue es el de la que
/// menos se aparta, y no el de la primera que se encuentra.
#[test]
fn the_side_followed_is_the_one_that_turns_least() {
    let v = vehicle("aashto-bus-12");
    let crossing = 20f64.to_radians();
    for at in [ORIGIN, FAR] {
        // Las dos van en recta, y la mitad de su recorrido cae en `at`.
        let pass = |turn: f64| {
            let heading = at.heading + turn;
            let start = Pose {
                x: at.x - 20.0 * heading.cos(),
                y: at.y - 20.0 * heading.sin(),
                heading,
            };
            let path = Path {
                start,
                segments: vec![Segment::Straight { length: 40.0 }],
            };
            Footprint::new(&v, &simulate(&v, &path, 0.05))
        };
        let both = Footprint::joined([pass(0.0), pass(crossing)]);
        let mut search = Search::new(drawn(&both));
        for turn in [0.0, crossing] {
            let heading = at.heading + turn;
            let way = (-heading.sin(), heading.cos());
            let side = search.follow((at.x, at.y), way);
            let same = side.0 * way.0 + side.1 * way.1;
            assert!(same > 0.9999, "{side:?} / {way:?}");
        }
    }
}

/// Una línea que entra por un costado sale por él en cualquier lugar, corrida de a poco
/// por donde empieza y donde termina una curva: ahí las piezas de un paso asoman un pelo
/// de las del siguiente, y la que más se acerca a la línea puede tenerla por delante. En
/// un giro a tope, además, lo que queda delante de una rueda queda al costado del vehículo.
#[test]
fn a_line_leaves_by_its_side_wherever_it_enters() {
    for id in [
        "redevu-auto-579",
        "yutong-e9",
        "aashto-wb-20",
        "lt-r3601-bus-2-pisos",
    ] {
        let v = vehicle(id);
        let long: f64 = v.units.iter().map(|unit| unit.length).sum();
        let radius = 1.01 * v.min_front_axle_radius();
        let segments = [
            Segment::Straight { length: long },
            Segment::Arc { radius, sweep: 3.3 },
            Segment::Straight { length: 2.0 * long },
        ];
        let path = Path {
            start: ORIGIN,
            segments: segments.to_vec(),
        };
        let footprint = Footprint::new(&v, &simulate(&v, &path, 0.05));
        let (mut body, mut between) = (footprint.filled(), footprint.between());
        // Por la izquierda, que es adentro del giro, y por la derecha.
        let (inner, outer) = ((0.8 * radius, 1.0), (-8.0, -1.0));
        // Al cabo de media vuelta, un semirremolque ya pasa junto al centro.
        for (from, sides) in [
            (long - 0.3, &[inner, outer][..]),
            (long + 3.0 * radius, &[outer]),
            (long + 3.3 * radius - 0.3, &[outer]),
        ] {
            for k in 0..times(150, 1000) {
                // Que caiga en cada parte de un paso, que mide 5 cm.
                let ahead = from + k as f64 * times(7, 1) as f64 * 0.0007;
                let at = end_pose(ORIGIN, &cut(&segments, ahead));
                let (sin, cos) = at.heading.sin_cos();
                let left = |by: f64| (at.x - by * sin, at.y + by * cos);
                for &(away, side) in sides {
                    let line = [Obstacle {
                        points: vec![left(away), left(0.0)],
                        radius: 0.0,
                    }];
                    for (name, region) in [("carrocería", &mut body), ("ruedas", &mut between)] {
                        let found = chains(region, None, line.iter().enumerate(), &mut || {});
                        let [chain] = &found[..] else {
                            panic!("{id}, {name}, a {ahead:.4} m: {found:?}");
                        };
                        let parts = chain.aimed(region).unwrap_or_default();
                        let mut ways = parts.iter().map(|&(_, way)| way);
                        let toward = (-side * sin, side * cos);
                        let all = !parts.is_empty() && ways.all(|way| faces(way, toward));
                        assert!(all, "{id}, {name}, a {ahead:.4} m: {parts:?}");
                    }
                }
            }
        }
    }
}

/// Los primeros `ahead` metros de `segments`.
fn cut(segments: &[Segment], mut ahead: f64) -> Vec<Segment> {
    let mut out = Vec::new();
    for segment in segments {
        let long = length(segment);
        let part = (ahead / long).min(1.0);
        out.push(match *segment {
            Segment::Straight { length } => Segment::Straight {
                length: part * length,
            },
            Segment::Arc { radius, sweep } => Segment::Arc {
                radius,
                sweep: part * sweep,
            },
            _ => unreachable!("solo rectos y arcos"),
        });
        ahead -= long;
        if ahead <= 0.0 {
            break;
        }
    }
    out
}
