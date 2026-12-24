mod common;

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use steerline_engine::free::{solve_free, FreeSteer, Reverse};
use steerline_engine::kinematics::{simulate, simulate_from, steer_after, Frame, UnitPose};
use steerline_engine::path::{
    end_pose, length, stop_and_steer, Click, Path, Pose, Segment, Solved,
};
use steerline_engine::reverse::solve as solve_reverse;
use steerline_engine::sweep::{joined, preview, sweep, unit_outline, Sweep};
use steerline_engine::{Axle, BodyPart, Source, Unit, Variant, Vehicle};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};
const STEP: f64 = 0.05;

fn axle(position: f64, track: f64, tyre_width: f64) -> Axle {
    Axle {
        position,
        track,
        tyre_width,
    }
}

fn synthetic_source() -> Source {
    Source {
        document: "vehículo sintético de prueba".into(),
        locator: "tests/sweep.rs".into(),
        variant: Variant::Standard,
        fields: vec![],
        derived: None,
    }
}

fn vehicle(units: Vec<Unit>, max_steer_deg: f64, max_articulation_deg: Option<f64>) -> Vehicle {
    let v = Vehicle {
        id: "synthetic".into(),
        name: "Sintético".into(),
        class: "prueba".into(),
        units,
        max_steer: max_steer_deg.to_radians(),
        max_articulation: max_articulation_deg.map(f64::to_radians),
        silhouette: None,
        sources: vec![synthetic_source()],
    };
    assert_eq!(v.validate(), Ok(()));
    v
}

/// Bus rígido sintético de 12.17 m: 6 m entre ejes, voladizos de 2.74 m y
/// 3.43 m, 2.55 m de ancho, vías de 2.153 m y 1.874 m, neumáticos de 0.295 m.
fn bus() -> Vehicle {
    vehicle(
        vec![Unit {
            length: 12.170,
            width: 2.550,
            front_overhang: 2.740,
            rear_overhang: 3.430,
            height: None,
            corner_chamfer: 0.0,
            body: Vec::new(),
            steer_axle: Some(axle(2.740, 2.153, 0.295)),
            rear_axle: axle(8.740, 1.874, 0.295),
            hitch_from_rear_axle: None,
            towed_from_hitch: None,
            rear_steering: None,
        }],
        53.0,
        None,
    )
}

/// Tractor de 5 m entre ejes, enganche 0.5 m detrás de su eje trasero, y
/// semirremolque de 12 m con su eje a 10 m del enganche; chaflanes de 0.3 m.
fn articulated(max_articulation_deg: f64) -> Vehicle {
    let tractor = Unit {
        length: 8.0,
        width: 2.5,
        front_overhang: 1.0,
        rear_overhang: 2.0,
        height: None,
        corner_chamfer: 0.3,
        body: Vec::new(),
        steer_axle: Some(axle(1.0, 2.0, 0.3)),
        rear_axle: axle(6.0, 1.8, 0.3),
        hitch_from_rear_axle: Some(0.5),
        towed_from_hitch: None,
        rear_steering: None,
    };
    let trailer = Unit {
        length: 12.0,
        width: 2.5,
        front_overhang: 1.0,
        rear_overhang: 1.0,
        height: None,
        corner_chamfer: 0.3,
        body: Vec::new(),
        steer_axle: None,
        rear_axle: axle(11.0, 1.8, 0.3),
        hitch_from_rear_axle: None,
        towed_from_hitch: Some(10.0),
        rear_steering: None,
    };
    vehicle(vec![tractor, trailer], 45.0, Some(max_articulation_deg))
}

/// Articulado cuyo semirremolque tiene un chaflán de 1.2 m, más largo que su
/// voladizo trasero de 1 m: el eje queda a la altura del chaflán.
fn chamfer_past_the_axle() -> Vehicle {
    let mut v = articulated(70.0);
    v.units[1].corner_chamfer = 1.2;
    v
}

fn run(v: &Vehicle, segments: Vec<Segment>, frame_every: f64) -> (Vec<Frame>, Sweep) {
    let path = Path {
        start: ORIGIN,
        segments,
    };
    let frames = simulate(v, &path, STEP);
    let sw = sweep(v, &frames, frame_every);
    (frames, sw)
}

fn dist(p: (f64, f64), q: (f64, f64)) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

/// Vértices de una polilínea cuya distancia al final, medida sobre ella, está
/// entre `from_end.0` y `from_end.1` metros.
fn near_the_end(line: &[(f64, f64)], from_end: (f64, f64)) -> Vec<(f64, f64)> {
    let mut left = 0.0;
    let mut out = Vec::new();
    for (i, &p) in line.iter().enumerate().rev() {
        if i + 1 < line.len() {
            left += dist(p, line[i + 1]);
        }
        if left >= from_end.0 && left <= from_end.1 {
            out.push(p);
        }
    }
    out
}

#[test]
fn straight_sweep_is_the_body_width() {
    let (_, sw) = run(&bus(), vec![Segment::Straight { length: 20.0 }], 5.0);
    assert!(!sw.body_left.is_empty() && !sw.body_right.is_empty());
    // Recto sobre +X: la izquierda de la marcha es +Y.
    for p in &sw.body_left {
        assert!((p.1 - 1.275).abs() < 0.0025, "left {p:?}");
    }
    for p in &sw.body_right {
        assert!((p.1 + 1.275).abs() < 0.0025, "right {p:?}");
    }
    let gap = |a: &[(f64, f64)], b: &[(f64, f64)]| {
        a.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max)
            - b.iter().map(|p| p.1).fold(f64::INFINITY, f64::min)
    };
    assert!((gap(&sw.body_left, &sw.body_right) - 2.550).abs() < 0.005);
    // Del final de la cola inicial (x = −9.43) al frente final (x = 22.74).
    let xs = sw.body_left.iter().map(|p| p.0);
    let (lo, hi) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
        (lo.min(x), hi.max(x))
    });
    assert!(
        (lo + 9.43).abs() < 1e-6 && (hi - 22.74).abs() < 1e-6,
        "{lo} {hi}"
    );
}

/// A long straight in any direction, far from the origin as in a survey
/// drawing, sweeps a plain rectangle. Joining it step by step left thousands of
/// nearly collinear vertices and took seconds per kilometre.
#[test]
fn an_oblique_straight_sweeps_a_rectangle() {
    for v in [bus(), articulated(50.0)] {
        for heading in [0.0, 0.61, 2.2, -1.1] {
            let path = Path {
                start: Pose {
                    x: 345_678.123,
                    y: 6_298_765.432,
                    heading,
                },
                segments: vec![Segment::Straight { length: 1000.0 }],
            };
            let frames = simulate(&v, &path, 0.05);
            let body = sweep(&v, &frames, 1.0).body;
            assert_eq!(body.len(), 1, "{heading}");
            let ring = &body[0];
            assert!(ring.len() <= 24, "{heading}: {} vertices", ring.len());
            let (x, y) = ring[0];
            let area: f64 = (0..ring.len())
                .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
                .map(|(p, q)| (p.0 - x) * (q.1 - y) - (q.0 - x) * (p.1 - y))
                .sum::<f64>()
                / 2.0;
            // From the tail of the last unit to the front of the first.
            let (front, last) = (&frames[0].units[0], v.units.len() - 1);
            let rear = &frames[0].units[last];
            let unit = &v.units[last];
            let vehicle = dist(front.axle, rear.axle) + v.units[0].rear_axle.position
                - unit.rear_axle.position
                + unit.length;
            let swept = v.units[0].width * (1000.0 + vehicle);
            // Less its chamfers.
            assert!((area - swept).abs() < 0.2, "{heading}: {area} {swept}");
        }
    }
}

/// How far (m) `p` is from the plain rectangle of `unit` at `pose`; 0 inside.
fn off_the_outline(unit: &Unit, pose: &UnitPose, p: (f64, f64)) -> f64 {
    let (s, c) = pose.heading.sin_cos();
    let (dx, dy) = (p.0 - pose.axle.0, p.1 - pose.axle.1);
    let (ahead, left) = (dx * c + dy * s, -dx * s + dy * c);
    let front = unit.rear_axle.position;
    let along = (ahead - front).max(front - unit.length - ahead).max(0.0);
    along.hypot((left.abs() - unit.width / 2.0).max(0.0))
}

/// Straights swept at once do not widen the sweep: every point of its edge is
/// on the vehicle at some moment, to `SLIVER`, also in a curve almost straight.
#[test]
fn straights_between_curves_do_not_widen_the_sweep() {
    let v = bus();
    let arc = |radius: f64, degrees: f64| Segment::Arc {
        radius,
        sweep: degrees.to_radians(),
    };
    let segments = vec![
        Segment::Straight { length: 40.0 },
        arc(12.0, 90.0),
        Segment::Straight { length: 60.0 },
        arc(400.0, -5.0),
        Segment::Straight { length: 30.0 },
        arc(15.0, -60.0),
        Segment::Straight { length: 50.0 },
    ];
    let (frames, sw) = run(&v, segments, 1.0);
    let mut worst: f64 = 0.0;
    for ring in &sw.body {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let n = (dist(a, b) / 2.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = k as f64 / n as f64;
                let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let off = frames
                    .iter()
                    .map(|f| off_the_outline(&v.units[0], &f.units[0], p))
                    .fold(f64::MAX, f64::min);
                worst = worst.max(off);
            }
        }
    }
    assert!(worst < SLIVER, "{worst}");
}

/// Giro a la izquierda: el lado de afuera de la curva es la derecha de la
/// marcha, `body_right`.
#[test]
fn steady_circle_outer_corner() {
    let r = 15.0;
    let (_, sw) = run(
        &bus(),
        vec![Segment::Arc {
            radius: r,
            sweep: 4.0 * PI,
        }],
        5.0,
    );
    let centre = (0.0, r);
    let rear = (r * r - 6.0f64 * 6.0).sqrt();
    // Esquina delantera exterior: media anchura hacia afuera del eje trasero
    // y 6 + 2.74 m por delante de él.
    let expected = (rear + 2.55 / 2.0).hypot(6.0 + 2.74);
    assert!((expected - 17.3801).abs() < 1e-4, "{expected}");
    // Última vuelta, sin los 5 m finales (el frente del vehículo al terminar).
    let last_turn = near_the_end(&sw.body_right, (5.0, TAU * expected));
    assert!(last_turn.len() > 1000, "{} vertices", last_turn.len());
    for p in last_turn {
        let radius = dist(p, centre);
        assert!((radius - expected).abs() < 0.02, "outer radius {radius}");
        assert!(radius >= expected - 0.005, "outer radius {radius}");
    }
}

/// Las trazas siguen el borde exterior del neumático: vía/2 + ancho/2 del
/// centro del eje, la elección más ancha. En un giro a la izquierda la rueda
/// trasera interior es la izquierda.
#[test]
fn steady_circle_inner_wheel() {
    let r = 15.0;
    let (frames, sw) = run(
        &bus(),
        vec![Segment::Arc {
            radius: r,
            sweep: 4.0 * PI,
        }],
        5.0,
    );
    // Rueda delantera izquierda y derecha, trasera izquierda y derecha.
    assert_eq!(sw.wheels.len(), 4);
    let inner_rear = &sw.wheels[2];
    assert_eq!(inner_rear.len(), frames.len());
    let expected = (r * r - 6.0f64 * 6.0).sqrt() - (1.874 / 2.0 + 0.295 / 2.0);
    let per_turn = (TAU * r / STEP) as usize;
    for &p in &inner_rear[inner_rear.len() - per_turn..] {
        let radius = dist(p, (0.0, r));
        assert!(
            (radius - expected).abs() < 0.02,
            "inner wheel radius {radius}"
        );
    }
}

#[test]
fn frames_include_start_and_end() {
    let (frames, sw) = run(&bus(), vec![Segment::Straight { length: 20.0 }], 5.0);
    assert_eq!(sw.frames.len(), 5);
    let v = bus();
    assert_eq!(sw.frames[0], unit_outline(&v.units[0], &frames[0].units[0]));
    let end = frames.last().unwrap();
    assert_eq!(sw.frames[4], unit_outline(&v.units[0], &end.units[0]));
    // El frente (x del eje delantero + voladizo) cada 5 m.
    for (i, outline) in sw.frames.iter().enumerate() {
        let front = outline
            .iter()
            .map(|p| p.0)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            (front - (2.74 + 5.0 * i as f64)).abs() < 1e-6,
            "{i}: {front}"
        );
    }
    // Un vehículo articulado da un contorno por unidad en cada posición.
    let (_, sw) = run(
        &articulated(70.0),
        vec![Segment::Straight { length: 20.0 }],
        5.0,
    );
    assert_eq!(sw.frames.len(), 10);
}

#[test]
fn chamfer_cuts_the_corners_at_45_degrees() {
    let v = articulated(70.0);
    let pose = UnitPose {
        axle: (0.0, 0.0),
        heading: 0.0,
    };
    // Tractor: frente 6 m delante del eje trasero, cola 2 m detrás.
    let outline = unit_outline(&v.units[0], &pose);
    let expected = [
        (5.7, -1.25),
        (6.0, -0.95),
        (6.0, 0.95),
        (5.7, 1.25),
        (-1.7, 1.25),
        (-2.0, 0.95),
        (-2.0, -0.95),
        (-1.7, -1.25),
    ];
    assert_eq!(outline.len(), expected.len());
    for (p, q) in outline.iter().zip(expected) {
        assert!(dist(*p, q) < 1e-9, "{p:?} vs {q:?}");
    }
    // Sin chaflán, cuatro esquinas.
    let bus = bus();
    assert_eq!(unit_outline(&bus.units[0], &pose).len(), 4);
}

#[test]
fn one_wheel_path_per_side_and_axle() {
    let (frames, sw) = run(&bus(), vec![Segment::Straight { length: 10.0 }], 5.0);
    let front = (2.153 + 0.295) / 2.0;
    let rear = (1.874 + 0.295) / 2.0;
    for (trace, y) in sw.wheels.iter().zip([front, -front, rear, -rear]) {
        assert_eq!(trace.len(), frames.len());
        assert!(trace.iter().all(|p| (p.1 - y).abs() < 1e-9), "{y}");
    }
    // Eje delantero sobre el recorrido (parte en x = 0), trasero 6 m detrás.
    assert!(sw.wheels[0][0].0.abs() < 1e-9 && (sw.wheels[2][0].0 + 6.0).abs() < 1e-9);
    let (frames, sw) = run(
        &articulated(70.0),
        vec![Segment::Straight { length: 10.0 }],
        5.0,
    );
    assert_eq!(sw.wheels.len(), 6);
    assert!(sw.wheels.iter().all(|t| t.len() == frames.len()));
}

#[test]
fn over_articulation_marks_the_excess() {
    let v = articulated(10.0);
    let (frames, sw) = run(
        &v,
        vec![
            Segment::Straight { length: 20.0 },
            Segment::Arc {
                radius: 15.0,
                sweep: FRAC_PI_2,
            },
            Segment::Straight { length: 40.0 },
        ],
        5.0,
    );
    let max = v.max_articulation.unwrap();
    assert!(!sw.over_articulation.is_empty());
    for f in &frames {
        let over = f.articulation.iter().any(|a| a.abs() > max);
        let marked = sw
            .over_articulation
            .iter()
            .any(|&(a, b)| f.s >= a && f.s <= b);
        assert_eq!(over, marked, "s = {}", f.s);
    }
    let (_, sw) = run(
        &articulated(70.0),
        vec![Segment::Arc {
            radius: 15.0,
            sweep: FRAC_PI_2,
        }],
        5.0,
    );
    assert!(sw.over_articulation.is_empty());
    let (_, sw) = run(
        &bus(),
        vec![Segment::Arc {
            radius: 15.0,
            sweep: FRAC_PI_2,
        }],
        5.0,
    );
    assert!(sw.over_articulation.is_empty());
}

/// Región entre las envolventes: `body_left` hacia adelante y `body_right` de
/// vuelta. Las aristas se agrupan en columnas de X para contar cruces con un
/// rayo vertical. El conteo de cruces solo sirve en un anillo simple, así que
/// `new` exige que ninguna arista corte a otra.
struct Region {
    edges: Vec<((f64, f64), (f64, f64))>,
    columns: HashMap<i64, Vec<usize>>,
}

const COLUMN: f64 = 0.1;
const TOLERANCE: f64 = 0.005;
/// Paso de la simulación que sirve de verdad: más fino que el de `sweep`.
const FINE: f64 = 0.002;

fn column(x: f64) -> i64 {
    (x / COLUMN).floor() as i64
}

fn segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    dist(p, (a.0 + t * dx, a.1 + t * dy))
}

/// Las aristas `a`–`b` y `c`–`d` se cortan en un punto interior de ambas.
fn cross_properly(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let turn = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0
}

impl Region {
    fn new(name: &str, sw: &Sweep) -> Self {
        let ring: Vec<(f64, f64)> = sw
            .body_left
            .iter()
            .chain(sw.body_right.iter().rev())
            .copied()
            .collect();
        let n = ring.len();
        assert!(n >= 3, "{name}: anillo de {n} vértices");
        let region = Region::from_rings(&[ring]);
        let (edges, columns) = (&region.edges, &region.columns);
        for near in columns.values() {
            for (x, &i) in near.iter().enumerate() {
                for &j in &near[x + 1..] {
                    let (a, b) = edges[i];
                    let (c, d) = edges[j];
                    assert!(
                        !cross_properly(a, b, c, d),
                        "{name}: el anillo de las envolventes no es simple (aristas {i} y {j} en {a:?})"
                    );
                }
            }
        }
        region
    }

    /// Región de anillos cerrados que no se cortan (exteriores y huecos):
    /// dentro es donde un rayo cruza un número impar de aristas.
    fn from_rings(rings: &[Vec<(f64, f64)>]) -> Self {
        let mut edges = Vec::new();
        for ring in rings {
            let n = ring.len();
            edges.extend((0..n).map(|i| (ring[i], ring[(i + 1) % n])));
        }
        let mut columns: HashMap<i64, Vec<usize>> = HashMap::new();
        for (i, (a, b)) in edges.iter().enumerate() {
            for c in column(a.0.min(b.0) - TOLERANCE)..=column(a.0.max(b.0) + TOLERANCE) {
                columns.entry(c).or_default().push(i);
            }
        }
        Region { edges, columns }
    }

    /// Cuánto queda `p` fuera de la región, en metros (0 si está dentro).
    fn outside_by(&self, p: (f64, f64)) -> f64 {
        let Some(near) = self.columns.get(&column(p.0)) else {
            return f64::INFINITY;
        };
        let mut crossings = 0;
        for &i in near {
            let (a, b) = self.edges[i];
            if (a.0 > p.0) != (b.0 > p.0) && a.1 + (p.0 - a.0) * (b.1 - a.1) / (b.0 - a.0) > p.1 {
                crossings += 1;
            }
        }
        if crossings % 2 == 1 {
            return 0.0;
        }
        near.iter()
            .map(|&i| segment_distance(p, self.edges[i].0, self.edges[i].1))
            .fold(f64::INFINITY, f64::min)
    }
}

/// Puntos del contorno de cada unidad: sus vértices y puntos a no más de
/// `spacing` entre sí.
fn outline_points(v: &Vehicle, f: &Frame, spacing: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (unit, pose) in v.units.iter().zip(&f.units) {
        let poly = unit_outline(unit, pose);
        for (i, &a) in poly.iter().enumerate() {
            let b = poly[(i + 1) % poly.len()];
            let n = (dist(a, b) / spacing).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = k as f64 / n as f64;
                out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            }
        }
    }
    out
}

/// Peor punto del contorno del vehículo simulado con paso `FINE`
/// (posiciones entre los `Frame` de la huella incluidas), salvo en los `s`
/// que `skip` descarta: cuánto queda fuera de `region`, dónde y en qué `s`.
fn worst_outside(
    v: &Vehicle,
    path: &Path,
    region: &Region,
    skip: impl Fn(f64) -> bool,
) -> (f64, (f64, f64), f64) {
    let mut worst = (0.0, (0.0, 0.0), 0.0);
    for f in simulate(v, path, FINE) {
        if skip(f.s) {
            continue;
        }
        for p in outline_points(v, &f, 0.1) {
            let out = region.outside_by(p);
            if out > worst.0 {
                worst = (out, p, f.s);
            }
        }
    }
    worst
}

fn assert_within(name: &str, what: &str, worst: (f64, (f64, f64), f64)) {
    assert!(
        worst.0 <= TOLERANCE,
        "{name} ({what}): {:?} (s = {}) queda {} m fuera",
        worst.1,
        worst.2,
        worst.0
    );
}

/// Todo punto del contorno, con paso `FINE`, cae dentro del contorno exacto
/// `body` o a no más de 5 mm de él, sin excepciones.
fn assert_body_contains(name: &str, v: &Vehicle, segments: Vec<Segment>) -> Sweep {
    let path = Path {
        start: ORIGIN,
        segments,
    };
    let sw = sweep(v, &simulate(v, &path, STEP), 5.0);
    assert!(!sw.body.is_empty(), "{name}: sin contorno");
    let body = Region::from_rings(&sw.body);
    assert_within(name, "body", worst_outside(v, &path, &body, |_| false));
    sw
}

/// Como `assert_body_contains` y, además, todo punto del contorno cae entre
/// las envolventes izquierda y derecha o a no más de 5 mm de ellas, salvo en
/// los tramos que `folded` declara.
fn assert_contained(name: &str, v: &Vehicle, segments: Vec<Segment>) -> Sweep {
    let sw = assert_body_contains(name, v, segments.clone());
    let path = Path {
        start: ORIGIN,
        segments,
    };
    let envelopes = Region::new(name, &sw);
    let declared = |s: f64| {
        sw.folded
            .iter()
            .any(|&(a, b)| s >= a - STEP && s <= b + STEP)
    };
    assert_within(
        name,
        "envelopes",
        worst_outside(v, &path, &envelopes, declared),
    );
    sw
}

fn s_curve(radius: f64) -> Vec<Segment> {
    vec![
        Segment::Straight { length: 20.0 },
        Segment::Arc {
            radius,
            sweep: FRAC_PI_2,
        },
        Segment::Arc {
            radius,
            sweep: -FRAC_PI_2,
        },
        Segment::Straight { length: 20.0 },
    ]
}

fn hairpin(radius: f64) -> Vec<Segment> {
    vec![
        Segment::Straight { length: 20.0 },
        Segment::Arc { radius, sweep: PI },
        Segment::Straight { length: 20.0 },
    ]
}

/// Empieza en curva, con el vehículo todavía recto detrás del inicio.
fn start_in_arc(radius: f64, degrees: f64) -> Vec<Segment> {
    vec![Segment::Arc {
        radius,
        sweep: degrees.to_radians(),
    }]
}

/// En una S el lado de afuera de la curva cambia de lado.
#[test]
fn outlines_stay_within_the_envelopes_on_s_curves() {
    for (name, v, segments) in [
        ("bus S R 15", bus(), s_curve(15.0)),
        ("bus S R 8", bus(), s_curve(8.0)),
        ("articulated S R 15", articulated(70.0), s_curve(15.0)),
    ] {
        let sw = assert_contained(name, &v, segments);
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
    }
}

/// El contorno inicial y el final no quedan perpendiculares al recorrido.
#[test]
fn outlines_stay_within_the_envelopes_starting_and_ending_in_a_curve() {
    let in_a_curve = vec![
        Segment::Arc {
            radius: 15.0,
            sweep: FRAC_PI_2,
        },
        Segment::Arc {
            radius: 10.0,
            sweep: -FRAC_PI_2,
        },
    ];
    for (name, v) in [
        ("bus in a curve", bus()),
        ("articulated in a curve", articulated(70.0)),
        ("chamfer past the axle", chamfer_past_the_axle()),
    ] {
        let sw = assert_contained(name, &v, in_a_curve.clone());
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
    }
}

/// Los troncos de un camión maderero, cuyos ejes van en otra unidad, y el
/// último eje de un bus que gira con la articulación: la huella los cubre
/// también si el recorrido empieza y termina en curva, y nada se declara
/// plegado.
#[test]
fn outlines_stay_within_the_envelopes_with_steered_trailers() {
    for id in [
        "ca-bc-camion-maderero",
        "ca-bc-tracto-maderero",
        "ca-ab-hgdg-tracto-maderero",
        "dk-vr-bus-biarticulado",
    ] {
        let v = common::vehicle(id);
        let r = v.min_front_axle_radius();
        for (path, segments) in [
            ("from an arc", start_in_arc(r, 100.0)),
            ("S", s_curve(1.2 * r)),
        ] {
            let name = format!("{id} {path}");
            let sw = assert_contained(&name, &v, segments);
            assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
        }
    }
}

/// Atrás unos metros y adelante otra vez: al retomar la marcha, el recorrido
/// del último eje parte con un quiebre, que no es un pliegue. Las envolventes
/// de cada tramo cubren cada contorno y nada se declara plegado.
#[test]
fn outlines_stay_within_the_envelopes_after_backing_up() {
    let bus = "dk-vr-bus-biarticulado";
    // Lo que gira antes, en grados, y los metros atrás y al lado.
    for (id, degrees, back, aside) in [
        (bus, 0.0, 3.0, 0.15),
        (bus, 0.0, 3.0, 0.2),
        (bus, 29.0, 4.0, 0.0),
        (bus, 57.0, 2.0, 0.0),
        ("ca-bc-camion-maderero", 29.0, 4.0, 0.0),
        ("ca-bc-tracto-maderero", 29.0, 4.0, 0.0),
        ("redevu-bus-articulado-clase-c", 57.0, 4.0, 0.0),
    ] {
        let name = format!("{id}: {degrees}°, atrás {back} m y {aside} al lado");
        let v = common::vehicle(id);
        let r = v.min_front_axle_radius();
        let mut segments = vec![Segment::Straight { length: 30.0 }];
        if degrees > 0.0 {
            segments.push(Segment::Arc {
                radius: 1.5 * r,
                sweep: f64::to_radians(degrees),
            });
        }
        // Un punto a `ahead` metros del eje delantero y `left` a su izquierda,
        // en los ejes de la carrocería.
        let seen = |at: Pose, steer: f64, ahead: f64, left: f64| {
            let (sin, cos) = (at.heading - steer).sin_cos();
            Click {
                x: at.x + ahead * cos - left * sin,
                y: at.y + ahead * sin + left * cos,
            }
        };
        let (mut at, mut steer) = (
            end_pose(ORIGIN, &segments),
            steer_after(&v, ORIGIN, 0.0, &segments),
        );
        for (leg, ahead, left) in [
            ("atrás", -v.wheelbase() - back, aside),
            ("adelante", 1.5 * r, 0.3 * r),
            ("adelante", 1.5 * r, -0.2 * r),
        ] {
            let click = seen(at, steer, ahead, left);
            let solved = if ahead < 0.0 {
                solve_reverse(&v, at, steer, click, Reverse::Straight)
            } else {
                stop_and_steer(&v, at, steer, click, None)
            };
            let (Solved::Segments(more) | Solved::Clamped { segments: more, .. }) = solved else {
                panic!("{name}: el tramo {leg} no tiene solución");
            };
            steer = steer_after(&v, at, steer, &more);
            at = end_pose(at, &more);
            segments.extend(more);
        }
        let sw = assert_body_contains(&name, &v, segments.clone());
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
        assert_eq!(sw.later_sides.len(), 2, "{name}");
        let sides = std::iter::once((&sw.body_left, &sw.body_right));
        let later = sw.later_sides.iter().map(|(left, right)| (left, right));
        let legs: Vec<Region> = sides
            .chain(later)
            .map(|(left, right)| {
                let back = right.iter().rev();
                Region::from_rings(&[left.iter().chain(back).copied().collect()])
            })
            .collect();
        let path = Path {
            start: ORIGIN,
            segments,
        };
        for f in simulate(&v, &path, STEP) {
            for p in outline_points(&v, &f, 0.2) {
                let out = legs.iter().map(|leg| leg.outside_by(p));
                let out = out.fold(f64::INFINITY, f64::min);
                assert!(
                    out <= TOLERANCE,
                    "{name}: {p:?} (s = {}) queda {out} m fuera",
                    f.s
                );
            }
        }
    }
}

/// El semirremolque pasa por el centro de la curva del eje delantero.
#[test]
fn outlines_stay_within_the_envelopes_when_the_trailer_cuts_inside() {
    for (name, segments) in [
        ("articulated from an arc 143° R 8", start_in_arc(8.0, 143.0)),
        ("articulated hairpin R 9", hairpin(9.0)),
        (
            "articulated from an arc 143° R 7.1",
            start_in_arc(7.1, 143.0),
        ),
    ] {
        let sw = assert_contained(name, &articulated(70.0), segments);
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
    }
}

#[test]
fn outlines_stay_within_the_envelopes_at_the_minimum_radius() {
    let v = bus();
    let r = v.min_front_axle_radius();
    for (name, segments) in [
        ("bus hairpin at R min", hairpin(r)),
        ("bus S at R min", s_curve(r)),
    ] {
        let sw = assert_contained(name, &v, segments);
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
    }
}

/// Muy por encima de su articulación máxima (129°), el semirremolque termina
/// girando casi sobre su eje y la huella deja de caber entre dos envolventes
/// (el anillo que forman se cruza): esos tramos se declaran en `folded`.
#[test]
fn a_trailer_folding_over_its_axle_is_declared() {
    let v = articulated(70.0);
    let path = Path {
        start: ORIGIN,
        segments: start_in_arc(7.1, 270.0),
    };
    let frames = simulate(&v, &path, STEP);
    let sw = assert_body_contains("jackknife 270° R 7.1", &v, path.segments.clone());
    let total = frames.last().unwrap().s;
    assert!(!sw.folded.is_empty());
    assert!(sw
        .folded
        .iter()
        .all(|&(a, b)| 0.0 <= a && a <= b && b <= total));
    assert!(!sw.over_articulation.is_empty());
}

/// Recorridos en que la huella se superpone consigo misma: el contorno
/// exacto `body` contiene todo contorno, aunque las envolventes no puedan.
#[test]
fn body_contains_every_outline_when_the_sweep_overlaps_itself() {
    let v = articulated(70.0);
    for (name, segments) in [
        (
            "articulated from an arc 200° R 7.1",
            start_in_arc(7.1, 200.0),
        ),
        (
            "articulated from an arc 270° R 7.1",
            start_in_arc(7.1, 270.0),
        ),
        ("articulated from an arc 210° R 8", start_in_arc(8.0, 210.0)),
        ("articulated double hairpin R 7.1", double_hairpin(7.1)),
        ("articulated double hairpin R 7.2", double_hairpin(7.2)),
    ] {
        assert_body_contains(name, &v, segments);
    }
}

fn double_hairpin(radius: f64) -> Vec<Segment> {
    vec![
        Segment::Straight { length: 20.0 },
        Segment::Arc { radius, sweep: PI },
        Segment::Arc { radius, sweep: -PI },
        Segment::Straight { length: 20.0 },
    ]
}

/// Bus de prueba con otro voladizo delantero y otro giro máximo.
fn bus_overhang(front_overhang: f64, max_steer_deg: f64) -> Vehicle {
    let mut v = bus();
    let extra = front_overhang - 2.74;
    v.units[0].length += extra;
    v.units[0].front_overhang = front_overhang;
    v.units[0].steer_axle.as_mut().unwrap().position = front_overhang;
    v.units[0].rear_axle.position += extra;
    v.max_steer = max_steer_deg.to_radians();
    assert_eq!(v.validate(), Ok(()));
    v
}

/// Recorridos de los sondeos de la revisión de la Tarea 5, para `body`.
/// Largos: en depuración tardan minutos, así que corren en release.
#[test]
#[cfg_attr(debug_assertions, ignore = "largo: correr en release")]
fn body_contains_every_outline_on_the_review_probes() {
    let mut cases: Vec<(String, Vehicle, Vec<Segment>)> = Vec::new();
    for (name, v) in [
        ("bus", bus()),
        ("bus fo4", bus_overhang(4.0, 53.0)),
        ("bus fo6", bus_overhang(6.0, 53.0)),
        ("bus fo2.74 steer60", bus_overhang(2.74, 60.0)),
        ("bus fo4 steer60", bus_overhang(4.0, 60.0)),
    ] {
        let r = v.min_front_axle_radius();
        cases.push((format!("{name} S R min"), v.clone(), s_curve(r)));
        cases.push((format!("{name} hairpin R min"), v.clone(), hairpin(r)));
        cases.push((
            format!("{name} double hairpin R min"),
            v.clone(),
            double_hairpin(r),
        ));
        let there_and_back = vec![
            Segment::Arc {
                radius: r,
                sweep: 200f64.to_radians(),
            },
            Segment::Arc {
                radius: r,
                sweep: -200f64.to_radians(),
            },
        ];
        cases.push((format!("{name} 200° then -200°"), v, there_and_back));
    }
    let a = articulated(70.0);
    for r in [9.0, 8.0, 7.5, 7.4, 7.3, 7.2, 7.1] {
        cases.push((format!("articulated S R {r}"), a.clone(), s_curve(r)));
        cases.push((
            format!("articulated double hairpin R {r}"),
            a.clone(),
            double_hairpin(r),
        ));
    }
    cases.push((
        "articulated 180° then -180° R 7.1".into(),
        a.clone(),
        vec![
            Segment::Arc {
                radius: 7.1,
                sweep: PI,
            },
            Segment::Arc {
                radius: 7.1,
                sweep: -PI,
            },
        ],
    ));
    for deg in [150.0, 160.0, 170.0, 180.0, 190.0, 200.0, 270.0] {
        cases.push((
            format!("articulated from an arc {deg}° R 7.1"),
            a.clone(),
            start_in_arc(7.1, deg),
        ));
    }
    for deg in [150.0, 170.0, 190.0, 210.0] {
        cases.push((
            format!("articulated from an arc {deg}° R 8"),
            a.clone(),
            start_in_arc(8.0, deg),
        ));
    }
    for (name, v, segments) in cases {
        assert_body_contains(&name, &v, segments);
    }
}

fn long_path() -> Path {
    let mut segments = Vec::new();
    for i in 0..10 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        segments.push(Segment::Straight { length: 26.4 });
        segments.push(Segment::Arc {
            radius: 15.0,
            sweep: side * FRAC_PI_2,
        });
    }
    Path {
        start: ORIGIN,
        segments,
    }
}

/// Recorrido de clics libres encadenados desde el origen: cada uno parte con
/// el volante derecho, que es como deja el anterior.
fn free_segments(v: &Vehicle, points: &[(f64, f64)]) -> Vec<Segment> {
    let free = FreeSteer::default();
    let mut at = ORIGIN;
    let mut all = Vec::new();
    for &(x, y) in points {
        let click = Click { x, y };
        let solved = solve_free(at, 0.0, click, v.wheelbase(), v.max_steer, &free);
        let Solved::Segments(s) = solved else {
            panic!("clic libre ({x}, {y}) no resuelto desde {at:?}: {solved:?}");
        };
        at = end_pose(at, &s);
        all.extend(s);
    }
    all
}

/// Con clics libres (transiciones de volante), todo contorno cae dentro de la
/// huella con la misma tolerancia que en los recorridos de arcos.
#[test]
fn every_outline_is_inside_the_free_footprint() {
    let clicks = [(30.0, 5.0), (45.0, 30.0), (30.0, 55.0), (20.0, 80.0)];
    for (name, v) in [("E12", bus()), ("articulated", articulated(70.0))] {
        let segments = free_segments(&v, &clicks);
        assert!(
            segments
                .iter()
                .any(|s| matches!(s, Segment::Transition { .. })),
            "{name}: sin transiciones"
        );
        assert_contained(&format!("free {name}"), &v, segments);
    }
}

/// Foco de revisión 4: la vista previa simula y barre 500 m (envolventes, sin
/// `body`) en menos de 50 ms.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn preview_sweep_is_fast_on_a_long_path() {
    let v = articulated(70.0);
    let path = long_path();
    let _ = preview(&v, &simulate(&v, &path, STEP), 5.0);
    let mut slowest = std::time::Duration::ZERO;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let frames = simulate(&v, &path, STEP);
        let sw = preview(&v, &frames, 5.0);
        let took = t.elapsed();
        assert!(frames.len() > 9_000 && !sw.body_left.is_empty() && sw.body.is_empty());
        slowest = slowest.max(took);
    }
    eprintln!("simulate + preview 500 m: slowest of 5 runs {slowest:?}");
    assert!(
        slowest < std::time::Duration::from_millis(50),
        "took {slowest:?}"
    );
}

/// La huella completa con su contorno exacto, para 500 m, en menos de 1 s.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn full_sweep_with_body_is_under_a_second() {
    let v = articulated(70.0);
    let frames = simulate(&v, &long_path(), STEP);
    let mut slowest = std::time::Duration::ZERO;
    let mut rings = 0;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let sw = sweep(&v, &frames, 5.0);
        slowest = slowest.max(t.elapsed());
        rings = sw.body.len();
    }
    eprintln!("sweep with body 500 m: slowest of 3 runs {slowest:?}, {rings} rings");
    assert!(rings > 0);
    assert!(
        slowest < std::time::Duration::from_secs(1),
        "took {slowest:?}"
    );
}

/// Un clic libre de unos 200 m: resolverlo más la vista previa, desde el
/// reposo, en menos de 50 ms (spec 6.5). La vista previa de una trayectoria
/// larga crece con sus cuadros, igual que en el modo Arco.
#[test]
#[ignore = "tiempo: correr en release con --ignored"]
fn free_preview_is_fast() {
    for (name, v) in [("E12", bus()), ("articulated", articulated(70.0))] {
        let click = Click { x: 190.0, y: 60.0 };
        let free = FreeSteer::default();
        let run_once = || {
            let Solved::Segments(segments) =
                solve_free(ORIGIN, 0.0, click, v.wheelbase(), v.max_steer, &free)
            else {
                panic!("{name}: clic libre no resuelto");
            };
            let path = Path {
                start: ORIGIN,
                segments,
            };
            let frames = simulate(&v, &path, STEP);
            let sw = preview(&v, &frames, 5.0);
            assert!(!sw.body_left.is_empty() && sw.body.is_empty());
            path.segments.iter().map(length).sum::<f64>()
        };
        let _ = run_once();
        let mut slowest = std::time::Duration::ZERO;
        let mut metres = 0.0;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            metres = run_once();
            slowest = slowest.max(t.elapsed());
        }
        eprintln!(
            "{name}: solve + simulate + preview {metres:.0} m: slowest of 5 runs {slowest:?}"
        );
        assert!(metres > 190.0, "{name}: recorrido de {metres} m");
        assert!(
            slowest < std::time::Duration::from_millis(50),
            "{name}: took {slowest:?}"
        );
    }
}

/// El bus de prueba con una planta en T: un frente de 4 m de ancho y 2 m de
/// fondo y, detrás, su carrocería de 2,55 m hasta la cola.
fn t_bus() -> Vehicle {
    let mut v = bus();
    let unit = &mut v.units[0];
    unit.width = 4.0;
    unit.body = vec![
        BodyPart {
            from: 0.0,
            to: 2.0,
            width: 4.0,
        },
        BodyPart {
            from: 2.0,
            to: 12.17,
            width: 2.55,
        },
    ];
    assert_eq!(v.validate(), Ok(()));
    v
}

/// El contorno de una planta en T son sus ocho esquinas, antihorario desde
/// la delantera derecha: el frente, el escalón, la carrocería y la cola.
#[test]
fn a_t_shaped_body_has_the_outline_of_its_rectangles() {
    let pose = UnitPose {
        axle: (0.0, 0.0),
        heading: 0.0,
    };
    // Eje trasero a 8,74 m del frente: el escalón a 6,74 m delante de él y
    // la cola a 3,43 m detrás.
    let expected = [
        (8.74, -2.0),
        (8.74, 2.0),
        (6.74, 2.0),
        (6.74, 1.275),
        (-3.43, 1.275),
        (-3.43, -1.275),
        (6.74, -1.275),
        (6.74, -2.0),
    ];
    let outline = unit_outline(&t_bus().units[0], &pose);
    assert_eq!(outline.len(), expected.len(), "{outline:?}");
    for (p, q) in outline.iter().zip(expected) {
        assert!(dist(*p, q) < 1e-9, "{p:?} vs {q:?}");
    }
    // Dos rectángulos seguidos del mismo ancho son uno solo: cuatro esquinas.
    let mut v = bus();
    v.units[0].body = vec![
        BodyPart {
            from: 0.0,
            to: 5.0,
            width: 2.55,
        },
        BodyPart {
            from: 5.0,
            to: 12.17,
            width: 2.55,
        },
    ];
    assert_eq!(v.validate(), Ok(()));
    assert_eq!(
        unit_outline(&v.units[0], &pose),
        unit_outline(&bus().units[0], &pose)
    );
}

/// La huella de una planta en T contiene la T en todas sus posturas, entre
/// las envolventes y dentro del contorno exacto.
#[test]
fn a_t_shaped_body_stays_inside_its_sweep() {
    let v = t_bus();
    let r = v.min_front_axle_radius();
    for (name, segments) in [
        ("T S R 8", s_curve(8.0)),
        ("T hairpin at R min", hairpin(r)),
        ("T from an arc 120° R 10", start_in_arc(10.0, 120.0)),
    ] {
        let sw = assert_contained(name, &v, segments);
        assert!(sw.folded.is_empty(), "{name}: {:?}", sw.folded);
    }
}

/// Cuánto puede salir la huella de lo que barre el vehículo, en metros: entre
/// dos `Frame` seguidos, la envolvente convexa de una pieza larga que gira
/// rellena hacia el centro de giro una franja de poco más de 1 cm (en el bus
/// de prueba en S de 8 m, 1,3 cm), como en toda unidad rectangular: del lado
/// seguro.
const SLIVER: f64 = 0.03;

/// Cuánto queda `p` fuera de la planta de `unit` en la postura `pose`, en
/// metros (0 dentro): la distancia al más cercano de sus rectángulos.
fn outside_the_body(unit: &Unit, pose: &UnitPose, p: (f64, f64)) -> f64 {
    let (s, c) = pose.heading.sin_cos();
    let (dx, dy) = (p.0 - pose.axle.0, p.1 - pose.axle.1);
    let (ahead, left) = (dx * c + dy * s, -dx * s + dy * c);
    let x = unit.rear_axle.position - ahead;
    unit.body
        .iter()
        .map(|part| {
            let along = (part.from - x).max(x - part.to).max(0.0);
            let across = (left.abs() - part.width / 2.0).max(0.0);
            along.hypot(across)
        })
        .fold(f64::INFINITY, f64::min)
}

/// La huella de una planta en T no es más ancha que la T: cada vértice de su
/// contorno exacto está sobre la T en alguna de sus posturas con paso `FINE`
/// (las posturas entre los `Frame` de la huella incluidas), a no más de
/// `SLIVER`. Una envolvente convexa de la T llenaría los rincones del
/// escalón y saldría más de 20 cm por fuera.
#[test]
fn the_sweep_of_a_t_shaped_body_is_no_wider_than_the_t() {
    let v = t_bus();
    let r = v.min_front_axle_radius();
    let reach = v.units[0].length;
    for (name, segments) in [
        ("T S R 8", s_curve(8.0)),
        ("T hairpin at R min", hairpin(r)),
    ] {
        let path = Path {
            start: ORIGIN,
            segments: segments.clone(),
        };
        let fine = simulate(&v, &path, FINE);
        let (_, sw) = run(&v, segments, 5.0);
        assert!(!sw.body.is_empty(), "{name}");
        let mut worst = (0.0, (0.0, 0.0));
        for &p in sw.body.iter().flatten() {
            let out = fine
                .iter()
                .map(|f| &f.units[0])
                .filter(|pose| dist(pose.axle, p) <= reach)
                .map(|pose| outside_the_body(&v.units[0], pose, p))
                .fold(f64::INFINITY, f64::min);
            if out > worst.0 {
                worst = (out, p);
            }
        }
        assert!(
            worst.0 <= SLIVER,
            "{name}: el vértice {:?} queda {} m fuera de la T",
            worst.1,
            worst.0
        );
    }
}

/// Una planta de un solo rectángulo del largo por el ancho de la unidad es
/// la de siempre: la huella es la misma, número por número, en un rígido,
/// en un articulado y en una máquina de articulación central con la unión
/// declarada, cuyos dos bastidores se barren por separado.
#[test]
fn a_body_of_one_whole_rectangle_sweeps_like_the_plain_unit() {
    let mut loader = steerline_engine::library::builtin()
        .into_iter()
        .find(|v| v.id == "ficha-cargador-cat-950gc")
        .unwrap();
    assert!(loader.declared_joint().is_some());
    loader.units[0].corner_chamfer = 0.0;
    let mut rig = articulated(70.0);
    for unit in &mut rig.units {
        unit.corner_chamfer = 0.0;
    }
    for (name, plain) in [("bus", bus()), ("articulated", rig), ("loader", loader)] {
        let mut whole = plain.clone();
        for unit in &mut whole.units {
            unit.body = vec![BodyPart {
                from: 0.0,
                to: unit.length,
                width: unit.width,
            }];
        }
        assert_eq!(whole.validate(), Ok(()), "{name}");
        let r = plain.min_front_axle_radius();
        let segments = s_curve(1.5 * r);
        let (_, before) = run(&plain, segments.clone(), 5.0);
        let (_, after) = run(&whole, segments, 5.0);
        assert!(!before.body.is_empty(), "{name}");
        assert_eq!(after, before, "{name}");
    }
}

/// Las ruedas de un vehículo con planta de rectángulos quedan dentro de su
/// huella: en un giro de 90° a tope que parte en la curva, a cada lado, cada
/// esquina de cada neumático de la planta dibujada (los directrices, girados
/// a tope) cae en el contorno exacto `body` en cada postura, con paso de
/// 1 cm. El reach stacker gira solo las ruedas traseras, 68,19°: sus
/// neumáticos de 1,670 × 0,528 m llegan a 2,173 m del eje longitudinal, más
/// que la máquina (B / 2 = 2,075 m).
#[test]
fn the_tyres_of_a_body_plan_stay_inside_its_sweep_at_full_lock() {
    use steerline_engine::plan_view::{PlanView, Role};
    let planned: Vec<Vehicle> = steerline_engine::library::builtin()
        .into_iter()
        .filter(|v| v.units.iter().any(|u| !u.body.is_empty()))
        .collect();
    assert!(!planned.is_empty());
    for v in planned {
        let plan = PlanView::new(&v);
        let r = v.min_front_axle_radius();
        for turn in [FRAC_PI_2, -FRAC_PI_2] {
            let path = Path {
                start: ORIGIN,
                segments: vec![Segment::Arc {
                    radius: r,
                    sweep: turn,
                }],
            };
            let frames = simulate(&v, &path, 0.01);
            let sw = sweep(&v, &frames, 5.0);
            let body = Region::from_rings(&sw.body);
            let mut worst = (0.0, (0.0, 0.0), 0.0);
            for f in &frames {
                let tyres = plan
                    .at_frame(f)
                    .into_iter()
                    .filter(|p| p.role == Role::Tyre);
                for p in tyres.flat_map(|p| p.points) {
                    let out = body.outside_by(p);
                    if out > worst.0 {
                        worst = (out, p, f.s);
                    }
                }
            }
            assert!(
                worst.0 <= 1e-3,
                "{} ({turn:+.3} rad): la esquina de neumático {:?} (s = {}) queda {} m fuera de la huella",
                v.id,
                worst.1,
                worst.2,
                worst.0
            );
        }
    }
}

#[test]
fn joined_sweep_is_the_combination_up_to_the_cut_and_the_tractor_after() {
    let v = articulated(70.0);
    let tractor = v.without_trailers().unwrap();
    let a = Path {
        start: ORIGIN,
        segments: vec![Segment::Straight { length: 20.0 }],
    };
    let b = Path {
        start: end_pose(ORIGIN, &a.segments),
        segments: vec![Segment::Arc {
            radius: 12.0,
            sweep: FRAC_PI_2,
        }],
    };
    let before = simulate(&v, &a, STEP);
    let cut = before.last().unwrap().clone();
    let mut after = simulate_from(&tractor, &b, STEP, &cut.units[..1]);
    for f in &mut after {
        f.s += cut.s;
    }
    let (sa, sb) = (sweep(&v, &before, 5.0), sweep(&tractor, &after, 5.0));
    let j = joined(&sa, &sb);
    let region = Region::from_rings(&j.body);
    assert_within(
        "unidos",
        "conjunto",
        worst_outside(&v, &a, &region, |_| false),
    );
    assert_within(
        "unidos",
        "tractor",
        worst_outside(&tractor, &b, &region, |_| false),
    );
    // El remolque no siguió: donde lo deja el recorrido entero queda fuera.
    let whole = Path {
        start: ORIGIN,
        segments: [a.segments.clone(), b.segments.clone()].concat(),
    };
    let end = simulate(&v, &whole, STEP).last().unwrap().clone();
    assert!(unit_outline(&v.units[1], &end.units[1])
        .iter()
        .any(|&p| region.outside_by(p) > 0.5));
    for (i, trace) in j.wheels.iter().enumerate() {
        let want = sa.wheels[i].len() + sb.wheels.get(i).map_or(0, Vec::len);
        assert_eq!(trace.len(), want, "traza {i}");
    }
    assert_eq!(
        (&j.body_left, &j.body_right),
        (&sa.body_left, &sa.body_right)
    );
    assert_eq!(
        j.later_sides.len(),
        sa.later_sides.len() + 1 + sb.later_sides.len()
    );
    assert_eq!(j.frames.len(), sa.frames.len() + sb.frames.len());
}

#[test]
fn joined_with_an_empty_sweep_is_the_other() {
    let (_, s) = run(
        &articulated(70.0),
        vec![Segment::Straight { length: 10.0 }],
        5.0,
    );
    assert_eq!(joined(&Sweep::default(), &s), s);
    assert_eq!(joined(&s, &Sweep::default()), s);
}
