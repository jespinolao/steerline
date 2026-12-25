//! Las líneas del dibujo, vistas en planta y divididas en rectos: líneas, arcos,
//! polilíneas, splines y alineaciones civiles.

use std::f64::consts::TAU;

use codec::classes::arch::ArchEntityData;
use codec::classes::civil::AlignmentPiece;
use codec::entities::{ExtendedEntityData, Spline, VertexFlags};
use codec::types::Vector3;
use codec::EntityType;

/// En cuántas partes se divide a lo más una curva.
const MOST: usize = 200_000;
/// La separación entre dos piezas de una alineación (unidades del dibujo) desde
/// la que hay un hueco entre ellas: el doble de la holgura con que las resuelve
/// la biblioteca del dibujo.
const GAP: f64 = 0.02;

pub type Point = [f64; 2];

/// Una curva por puntos, con las direcciones de sus extremos: con la que sale
/// del primero y con la que llega al último, como vectores.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub points: Vec<Point>,
    pub leaves: Point,
    pub arrives: Point,
}

/// El camino de un objeto del dibujo, en las unidades del dibujo.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub run: Run,
    pub closed: bool,
}

/// Los datos de `entity`, si es una alineación civil: el eje de un camino.
pub fn civil_alignment(entity: &EntityType) -> Option<&ArchEntityData> {
    let EntityType::Extended(extended) = entity else {
        return None;
    };
    match &extended.data {
        ExtendedEntityData::Arch(data) if data.dxf_name == "AECC_ALIGNMENT" => Some(data),
        _ => None,
    }
}

/// Las piezas en planta de una alineación: sus rectos, sus curvas con su
/// curvatura (> 0 a la izquierda) y sus clotoides, cada una con sus puntos, en
/// el orden de los kilómetros.
fn pieces(alignment: &ArchEntityData) -> Vec<(AlignmentPiece, f64, Vec<Point>)> {
    alignment
        .alignment_pieces_with_curvature()
        .into_iter()
        .map(|(kind, curvature, points)| {
            (kind, curvature, points.iter().map(|p| [p.x, p.y]).collect())
        })
        .collect()
}

/// Los caminos de las piezas de una alineación: uno, o varios si hay huecos
/// entre ellas, donde la biblioteca del dibujo no sabe resolver un elemento.
pub fn through_pieces(pieces: &[(AlignmentPiece, f64, Vec<Point>)], fine: f64) -> Vec<Course> {
    let mut runs: Vec<Vec<(f64, f64, f64)>> = vec![Vec::new()];
    for (kind, curvature, points) in pieces {
        // El final de una pieza puede venir repetido, a un pelo.
        let mut distinct: Vec<Point> = Vec::with_capacity(points.len());
        for (k, &p) in points.iter().enumerate() {
            let near = if k + 1 == points.len() { GAP } else { 1e-6 };
            match distinct.last_mut() {
                Some(q) if between(p, *q) > near => distinct.push(p),
                Some(q) if k > 1 => *q = p,
                Some(_) => {}
                None => distinct.push(p),
            }
        }
        let turns: Vec<f64> = distinct
            .windows(3)
            .map(|w| turn(w[0], w[1], w[2]))
            .collect();
        for (i, p) in distinct.iter().enumerate() {
            let chord = distinct.get(i + 1).map_or(0.0, |&q| between(*p, q));
            // Cuánto gira el camino en la cuerda que sale de aquí.
            let sweep = match kind {
                AlignmentPiece::Line => 0.0,
                AlignmentPiece::Curve if curvature.abs() > 1e-12 => {
                    let side = turns.iter().sum::<f64>();
                    let side = if side == 0.0 { *curvature } else { side };
                    2.0 * (chord * curvature.abs() / 2.0).min(1.0).asin() * side.signum()
                }
                // En una clotoide el giro cambia parejo: el de una cuerda, la
                // media de los de sus dos puntas.
                _ => match (i.checked_sub(1).and_then(|b| turns.get(b)), turns.get(i)) {
                    (Some(before), Some(after)) => (before + after) / 2.0,
                    (None, Some(&next)) => {
                        next - turns.get(i + 1).map_or(0.0, |after| (after - next) / 2.0)
                    }
                    (Some(&last), None) => {
                        let before = i.checked_sub(2).and_then(|b| turns.get(b));
                        last + before.map_or(0.0, |before| (last - before) / 2.0)
                    }
                    (None, None) => 0.0,
                },
            };
            let vertex = (p[0], p[1], (sweep / 4.0).tan());
            let last = runs.len() - 1;
            match runs[last].last_mut() {
                Some(v) if between([v.0, v.1], *p) <= 1e-6 => *v = vertex,
                Some(v) if i == 0 && between([v.0, v.1], *p) > GAP => runs.push(vec![vertex]),
                _ => runs[last].push(vertex),
            }
        }
    }
    runs.iter()
        .filter_map(|vertices| through(vertices, false, fine))
        .collect()
}

/// Cuánto gira el camino en `b`, de `a` a `c` (rad, > 0 a la izquierda).
pub fn turn(a: Point, b: Point, c: Point) -> f64 {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
    (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
}

/// El plano en que un objeto guarda sus coordenadas, por el algoritmo del eje
/// arbitrario del DXF: sus ejes, en coordenadas del mundo.
struct Plane([[f64; 3]; 3]);

impl Plane {
    fn of(normal: Vector3) -> Plane {
        let size = (normal.x.powi(2) + normal.y.powi(2) + normal.z.powi(2)).sqrt();
        if !(size.is_finite() && size > 1e-12) {
            return Plane([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        }
        let n = [normal.x / size, normal.y / size, normal.z / size];
        let near_z = n[0].abs() < 1.0 / 64.0 && n[1].abs() < 1.0 / 64.0;
        let x = unit(cross(
            if near_z {
                [0.0, 1.0, 0.0]
            } else {
                [0.0, 0.0, 1.0]
            },
            n,
        ));
        Plane([x, unit(cross(n, x)), n])
    }

    /// El punto (o el vector) `p` del plano, visto en planta.
    fn flat(&self, p: [f64; 3]) -> Point {
        let along = |k: usize| (0..3).map(|i| p[i] * self.0[i][k]).sum();
        [along(0), along(1)]
    }

    fn run(&self, run: Run, elevation: f64) -> Run {
        let vector = |v: Point| self.flat([v[0], v[1], 0.0]);
        Run {
            points: run
                .points
                .iter()
                .map(|p| self.flat([p[0], p[1], elevation]))
                .collect(),
            leaves: vector(run.leaves),
            arrives: vector(run.arrives),
        }
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let size = (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt();
    v.map(|c| c / size)
}

pub fn between(a: Point, b: Point) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// En cuántas partes se divide una curva de largo `length` para que sus puntos
/// queden a `fine` uno del otro.
fn parts(length: f64, fine: f64) -> usize {
    ((length / fine).ceil() as usize).clamp(8, MOST)
}

/// Los caminos de `entity`, con los puntos de sus curvas a `fine` uno del otro:
/// uno solo, salvo el de una alineación con huecos. Vacío si no es una línea que
/// se pueda seguir o no tiene largo.
pub fn courses(entity: &EntityType, fine: f64) -> Vec<Course> {
    let all = match civil_alignment(entity) {
        Some(alignment) => through_pieces(&pieces(alignment), fine),
        None => single(entity, fine).into_iter().collect(),
    };
    all.into_iter()
        .filter(|course| {
            let points = &course.run.points;
            points.iter().flatten().all(|c| c.is_finite()) && length(points) > 0.0
        })
        .collect()
}

/// El camino de `entity`, si es una línea, un arco, una polilínea o una spline.
fn single(entity: &EntityType, fine: f64) -> Option<Course> {
    let bits = |flags: VertexFlags| flags.bits() & VertexFlags::SPLINE_CONTROL.bits() == 0;
    Some(match entity {
        EntityType::Line(l) => through(
            &[(l.start.x, l.start.y, 0.0), (l.end.x, l.end.y, 0.0)],
            false,
            fine,
        )?,
        EntityType::Arc(a) => {
            let sweep = (a.end_angle - a.start_angle).rem_euclid(TAU);
            let run = arc(
                [a.center.x, a.center.y],
                a.radius,
                a.start_angle,
                sweep,
                fine,
            );
            Course {
                run: Plane::of(a.normal).run(run, a.center.z),
                closed: false,
            }
        }
        EntityType::LwPolyline(p) => {
            let vertices: Vec<_> = p
                .vertices
                .iter()
                .map(|v| (v.location.x, v.location.y, v.bulge))
                .collect();
            let course = through(&vertices, p.is_closed, fine)?;
            Course {
                run: Plane::of(p.normal).run(course.run, p.elevation),
                ..course
            }
        }
        // Los vértices del polígono de control de una polilínea suavizada no
        // son del camino: el camino pasa por los que calculó quien la suavizó.
        EntityType::Polyline2D(p) => {
            let vertices: Vec<_> = p
                .vertices
                .iter()
                .filter(|v| bits(v.flags))
                .map(|v| (v.location.x, v.location.y, v.bulge))
                .collect();
            let course = through(&vertices, p.flags.is_closed(), fine)?;
            Course {
                run: Plane::of(p.normal).run(course.run, p.elevation),
                ..course
            }
        }
        EntityType::Polyline(p) => {
            let vertices: Vec<_> = p
                .vertices
                .iter()
                .filter(|v| bits(v.flags))
                .map(|v| (v.location.x, v.location.y, 0.0))
                .collect();
            through(&vertices, p.flags.is_closed(), fine)?
        }
        EntityType::Polyline3D(p) => {
            let control = i32::from(VertexFlags::SPLINE_CONTROL.bits());
            let vertices: Vec<_> = p
                .vertices
                .iter()
                .filter(|v| v.flags & control == 0)
                .map(|v| (v.position.x, v.position.y, 0.0))
                .collect();
            through(&vertices, p.is_closed(), fine)?
        }
        EntityType::Spline(s) => {
            let closed = s.flags.closed || s.flags.periodic;
            let mut points = by_points(s, fine)?;
            // OCS une con un recto los extremos de una cerrada que no se tocan.
            if closed && points.last() != points.first() {
                points.push(points[0]);
            }
            Course {
                run: smooth(points)?,
                closed,
            }
        }
        _ => return None,
    })
}

pub fn length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| between(w[0], w[1])).sum()
}

/// El camino que pasa por `vertices` (x, y, `bulge` del tramo que sale de
/// cada uno); los vértices repetidos no cuentan.
fn through(vertices: &[(f64, f64, f64)], closed: bool, fine: f64) -> Option<Course> {
    let mut run: Option<Run> = None;
    let last = vertices.len().checked_sub(1)?;
    for i in 0..if closed { last + 1 } else { last } {
        let (a, b) = (vertices[i], vertices[(i + 1) % vertices.len()]);
        let Some(next) = bulged([a.0, a.1], [b.0, b.1], a.2, fine) else {
            continue;
        };
        match &mut run {
            None => run = Some(next),
            Some(run) => {
                run.points.extend(&next.points[1..]);
                run.arrives = next.arrives;
            }
        }
    }
    Some(Course { run: run?, closed })
}

/// El tramo de una polilínea de `a` a `b`: un recto, o el arco de su `bulge`
/// (la tangente de un cuarto de su ángulo, > 0 a la izquierda). `None` si no
/// tiene largo.
pub fn bulged(a: Point, b: Point, bulge: f64, fine: f64) -> Option<Run> {
    let chord = between(a, b);
    if chord <= 0.0 {
        return None;
    }
    let along = [(b[0] - a[0]) / chord, (b[1] - a[1]) / chord];
    if bulge.abs() < 1e-9 {
        return Some(Run {
            points: vec![a, b],
            leaves: along,
            arrives: along,
        });
    }
    let half = 2.0 * bulge.atan();
    let radius = chord / (2.0 * half.sin().abs());
    // Desde el medio de la cuerda, a su izquierda.
    let height = chord / (2.0 * half.tan());
    let center = [
        (a[0] + b[0]) / 2.0 - along[1] * height,
        (a[1] + b[1]) / 2.0 + along[0] * height,
    ];
    let from = (a[1] - center[1]).atan2(a[0] - center[0]);
    let mut run = arc(center, radius, from, 2.0 * half, fine);
    run.points[0] = a;
    *run.points.last_mut()? = b;
    Some(run)
}

fn arc(center: Point, radius: f64, from: f64, sweep: f64, fine: f64) -> Run {
    let n = parts(radius * sweep.abs(), fine);
    let direction = |angle: f64| {
        let side = sweep.signum();
        [-side * angle.sin(), side * angle.cos()]
    };
    Run {
        points: (0..=n)
            .map(|k| {
                let angle = from + sweep * k as f64 / n as f64;
                [
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ]
            })
            .collect(),
        leaves: direction(from),
        arrives: direction(from + sweep),
    }
}

/// Una curva suave por sus puntos: las direcciones de sus extremos son las de
/// sus primeros y sus últimos dos puntos distintos.
pub fn smooth(points: Vec<Point>) -> Option<Run> {
    let direction = |mut pairs: Box<dyn Iterator<Item = &[Point]> + '_>| {
        let w = pairs.find(|w| between(w[0], w[1]) > 0.0)?;
        let size = between(w[0], w[1]);
        Some([(w[1][0] - w[0][0]) / size, (w[1][1] - w[0][1]) / size])
    };
    let leaves = direction(Box::new(points.windows(2)))?;
    let arrives = direction(Box::new(points.windows(2).rev()))?;
    Some(Run {
        points,
        leaves,
        arrives,
    })
}

/// Los puntos de una spline, vistos en planta: por sus puntos de control o, si
/// solo guarda sus puntos de ajuste, por ellos.
fn by_points(s: &Spline, fine: f64) -> Option<Vec<Point>> {
    let degree = usize::try_from(s.degree).ok().filter(|&d| d >= 1)?;
    if s.control_points.len() > degree || s.fit_points.is_empty() {
        by_controls(s, degree, fine)
    } else {
        by_fit(s, fine)
    }
}

/// La spline racional de sus puntos de control, por el algoritmo de De Boor en
/// coordenadas homogéneas. De una periódica, un DWG guarda un solo período, con
/// un nudo más que puntos: los primeros puntos se repiten al final, y los nudos
/// siguen un período más allá de cada lado.
fn by_controls(s: &Spline, degree: usize, fine: f64) -> Option<Vec<Point>> {
    let own = s.control_points.len();
    let period = if s.flags.periodic && own >= degree && s.knots.len() == own + 1 {
        s.knots[own] - s.knots[0]
    } else {
        0.0
    };
    let (n, knots) = if period > 0.0 {
        let before = s.knots[own - degree..own].iter().map(|k| k - period);
        let after = s.knots[1..=degree].iter().map(|k| k + period);
        let knots: Vec<f64> = before.chain(s.knots.iter().copied()).chain(after).collect();
        (own + degree, knots)
    } else {
        (own, s.knots.clone())
    };
    let ordered = knots.windows(2).all(|w| w[0] <= w[1]);
    if knots.len() != n + degree + 1 || !ordered || !knots.iter().all(|k| k.is_finite()) {
        return None;
    }
    let weight = |i: usize| match s.weights.get(i) {
        Some(&w) if s.weights.len() == own && w > 0.0 => w,
        _ => 1.0,
    };
    let at = |span: usize, u: f64| {
        let mut d: Vec<[f64; 3]> = (0..=degree)
            .map(|j| {
                let i = (span - degree + j) % own;
                let (p, w) = (s.control_points[i], weight(i));
                [p.x * w, p.y * w, w]
            })
            .collect();
        for r in 1..=degree {
            for j in (r..=degree).rev() {
                let i = span - degree + j;
                let width = knots[i + degree + 1 - r] - knots[i];
                let t = if width > 0.0 {
                    (u - knots[i]) / width
                } else {
                    0.0
                };
                let before = d[j - 1];
                for (c, b) in d[j].iter_mut().zip(before) {
                    *c = b + (*c - b) * t;
                }
            }
        }
        let [x, y, w] = d[degree];
        [x / w, y / w]
    };
    let mut points = Vec::new();
    for span in degree..n {
        let (a, b) = (knots[span], knots[span + 1]);
        if b > a {
            sample(&mut points, fine, |t| at(span, a + (b - a) * t));
        }
    }
    (points.len() > 1).then_some(points)
}

/// La spline cúbica que pasa por los puntos de ajuste, como la dibuja OCS: con
/// las tangentes de sus extremos, natural sin ellas o, si es periódica, con las
/// pendientes que OCS le da (`as_ocs_closes`). No cuenta la tolerancia de ajuste.
fn by_fit(s: &Spline, fine: f64) -> Option<Vec<Point>> {
    let mut p: Vec<[f64; 3]> = s.fit_points.iter().map(|p| [p.x, p.y, p.z]).collect();
    if (s.flags.closed || s.flags.periodic) && p.first() != p.last() {
        p.push(p[0]);
    }
    let n = p.len();
    if n < 2 {
        return None;
    }
    let spans: Vec<f64> = p
        .windows(2)
        .map(|w| {
            let far = (0..3).map(|k| (w[1][k] - w[0][k]).powi(2)).sum::<f64>();
            let far = far.sqrt().max(1e-9);
            match s.knot_parameterization {
                1 => far.sqrt(),
                2 => 1.0,
                _ => far,
            }
        })
        .collect();
    let tangent = |v: Vector3| {
        let v = [v.x, v.y, v.z];
        (v.iter().map(|c| c * c).sum::<f64>() > 1e-18).then_some(v)
    };
    let rate =
        |i: usize| -> [f64; 3] { std::array::from_fn(|k| (p[i + 1][k] - p[i][k]) / spans[i]) };
    let mix = |a: f64, u: [f64; 3], b: f64, v: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|k| a * u[k] + b * v[k])
    };
    // La pendiente en cada punto sale de las de sus vecinos, con más peso ella
    // que ellas: se ajustan por turnos hasta que ninguna cambia.
    let cyclic = s.flags.periodic && n > 3;
    if cyclic {
        let mut slope = as_ocs_closes(&p[..n - 1], &spans)?;
        slope.push(slope[0]);
        return Some(hermite(&p, &spans, &slope, fine));
    }
    let mut slope = vec![[0.0; 3]; n];
    for _ in 0..80 {
        for i in 0..n {
            let ends = |before: usize, after: usize| {
                let (a, b) = (spans[before], spans[after]);
                let wanted = mix(3.0 * b, rate(before), 3.0 * a, rate(after));
                let around = mix(b, slope[before], a, slope[(after + 1) % n]);
                mix(0.5 / (a + b), wanted, -0.5 / (a + b), around)
            };
            slope[i] = if 0 < i && i < n - 1 {
                ends(i - 1, i)
            } else {
                let (given, near, other) = if i == 0 {
                    (s.begin_tangent, 0, 1)
                } else {
                    (s.end_tangent, n - 2, n - 2)
                };
                tangent(given).unwrap_or_else(|| mix(1.5, rate(near), -0.5, slope[other]))
            };
        }
    }
    Some(hermite(&p, &spans, &slope, fine))
}

/// La curva por los puntos `p`, con la pendiente `slope` en cada uno.
fn hermite(p: &[[f64; 3]], spans: &[f64], slope: &[[f64; 3]], fine: f64) -> Vec<Point> {
    let mut points = Vec::new();
    for i in 0..p.len() - 1 {
        let h = spans[i];
        sample(&mut points, fine, |t| {
            let (t2, t3) = (t * t, t * t * t);
            std::array::from_fn(|k| {
                (2.0 * t3 - 3.0 * t2 + 1.0) * p[i][k]
                    + (t3 - 2.0 * t2 + t) * h * slope[i][k]
                    + (3.0 * t2 - 2.0 * t3) * p[i + 1][k]
                    + (t3 - t2) * h * slope[i + 1][k]
            })
        });
    }
    points
}

/// Las pendientes en los puntos `p` de una spline de ajuste periódica, con el
/// sistema que resuelve OCS 2026.52 (`interpolate_periodic`): lleva cambiados
/// entre sí los dos términos de las esquinas de la matriz (el peso del último
/// punto en el primero, y al revés), así que donde se cierra la curvatura salta
/// si el primer tramo y el penúltimo no miden lo mismo. Revisar con cada OCS.
/// Se resuelve de una vez: dos barridos de la matriz tridiagonal y la corrección
/// de Sherman y Morrison.
fn as_ocs_closes(p: &[[f64; 3]], spans: &[f64]) -> Option<Vec<[f64; 3]>> {
    let n = p.len();
    let before = |i: usize| (i + n - 1) % n;
    let diagonal = |i: usize| 2.0 * (spans[before(i)] + spans[i]);
    let (alpha, beta, gamma) = (spans[0], spans[n - 2], -diagonal(0));
    let sweep = |mut d: Vec<[f64; 3]>| {
        let mut upper = vec![0.0; n];
        for i in 0..n {
            let mut pivot = diagonal(i);
            if i == 0 {
                pivot -= gamma;
            } else {
                pivot -= spans[i] * upper[i - 1];
                let above = d[i - 1];
                for (c, a) in d[i].iter_mut().zip(above) {
                    *c -= spans[i] * a;
                }
            }
            if i == n - 1 {
                pivot -= alpha * beta / gamma;
            }
            upper[i] = spans[before(i)] / pivot;
            d[i] = d[i].map(|c| c / pivot);
        }
        for i in (0..n - 1).rev() {
            let below = d[i + 1];
            for (c, b) in d[i].iter_mut().zip(below) {
                *c -= upper[i] * b;
            }
        }
        d
    };
    let wanted = |i: usize| -> [f64; 3] {
        let (a, b, last, next) = (spans[before(i)], spans[i], p[before(i)], p[(i + 1) % n]);
        std::array::from_fn(|k| 3.0 * (b * (p[i][k] - last[k]) / a + a * (next[k] - p[i][k]) / b))
    };
    let mut slope = sweep((0..n).map(wanted).collect());
    let mut corner = vec![[0.0; 3]; n];
    (corner[0], corner[n - 1]) = ([gamma; 3], [alpha; 3]);
    let corner = sweep(corner);
    let of = |v: &[[f64; 3]], k: usize| v[0][k] + beta * v[n - 1][k] / gamma;
    let factor: [f64; 3] = std::array::from_fn(|k| of(&slope, k) / (1.0 + of(&corner, k)));
    for (s, c) in slope.iter_mut().zip(&corner) {
        *s = std::array::from_fn(|k| s[k] - factor[k] * c[k]);
    }
    slope
        .iter()
        .flatten()
        .all(|c| c.is_finite())
        .then_some(slope)
}

/// Agrega a `points` los de la curva `at` (t de 0 a 1), a no más de unos
/// `fine` uno del otro; el primero, solo si `points` está vacío.
fn sample(points: &mut Vec<Point>, fine: f64, at: impl Fn(f64) -> Point) {
    let rough: Vec<Point> = (0..=16).map(|k| at(f64::from(k) / 16.0)).collect();
    let n = parts(length(&rough), fine);
    let first = usize::from(!points.is_empty());
    points.extend((first..=n).map(|k| at(k as f64 / n as f64)));
}
