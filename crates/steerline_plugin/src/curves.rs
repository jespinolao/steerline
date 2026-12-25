//! Las líneas del dibujo, vistas en planta y divididas en rectos.
//!
//! `courses` da el camino que recorre un vehículo (`STLN FOLLOW`): una línea, un
//! arco, una polilínea, una spline o una alineación civil, con los puntos de sus
//! curvas a la misma distancia uno del otro. `strokes` da lo que se ve de un
//! objeto y no se puede tocar: también los círculos, las elipses, el ancho de las
//! polilíneas y los contornos, con los rectos que haga falta para no apartarse de
//! la curva más que una flecha.

use std::cell::OnceCell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use codec::classes::arch::ArchEntityData;
use codec::classes::civil::AlignmentPiece;
use codec::entities::{
    BoundaryEdge, BoundaryPath, BoundaryPathFlags, ExtendedEntityData, Hatch, HatchStyleType,
    MLine, MLineFlags, MLineJustification, MLineSegment, Polyline2D, PolylineFlags, Spline,
    Vertex2D, VertexFlags,
};
use codec::objects::{MLineStyle, ObjectType};
use codec::types::{Transform, Vector2, Vector3};
use codec::{CadDocument, EntityType, Handle};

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
    joined(pieces)
        .iter()
        .filter_map(|vertices| through(vertices, false, fine))
        .collect()
}

/// Los vértices (x, y, `bulge`) de esos caminos.
fn joined(pieces: &[(AlignmentPiece, f64, Vec<Point>)]) -> Vec<Vec<(f64, f64, f64)>> {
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
    runs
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
    let (center, radius, from, sweep) = bend(a, b, bulge);
    let mut run = arc(center, radius, from, sweep, fine);
    run.points[0] = a;
    *run.points.last_mut()? = b;
    Some(run)
}

/// El arco del `bulge` de un tramo con largo, de `a` a `b`: su centro, su radio,
/// el ángulo de `a` y cuánto gira (> 0 a la izquierda).
fn bend(a: Point, b: Point, bulge: f64) -> (Point, f64, f64, f64) {
    let chord = between(a, b);
    let along = [(b[0] - a[0]) / chord, (b[1] - a[1]) / chord];
    let half = 2.0 * bulge.atan();
    let radius = chord / (2.0 * half.sin().abs());
    // Desde el medio de la cuerda, a su izquierda.
    let height = chord / (2.0 * half.tan());
    let center = [
        (a[0] + b[0]) / 2.0 - along[1] * height,
        (a[1] + b[1]) / 2.0 + along[0] * height,
    ];
    let from = (a[1] - center[1]).atan2(a[0] - center[0]);
    (center, radius, from, 2.0 * half)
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

/// La spline racional de sus puntos de control.
fn by_controls(s: &Spline, degree: usize, fine: f64) -> Option<Vec<Point>> {
    let curve = Nurbs::of(s, degree, |p| [p.x, p.y])?;
    let mut points = Vec::new();
    for (span, a, b) in curve.spans() {
        sample(&mut points, fine, |t| curve.at(span, a + (b - a) * t));
    }
    (points.len() > 1).then_some(points)
}

/// Una spline racional, vista en planta.
struct Nurbs {
    degree: usize,
    knots: Vec<f64>,
    /// Cada punto de control, por su peso, y su peso.
    points: Vec<[f64; 3]>,
}

impl Nurbs {
    /// La de los puntos de control de `s`, vistos en planta por `seen`. De una
    /// periódica, un DWG guarda un solo período, con un nudo más que puntos: los
    /// primeros puntos se repiten al final, y los nudos siguen un período más
    /// allá de cada lado. `None` si los nudos no cuadran con los puntos.
    fn of(s: &Spline, degree: usize, seen: impl Fn(Vector3) -> Point) -> Option<Nurbs> {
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
        let weighed = |(i, p): (usize, &Vector3)| {
            let ([x, y], w) = (seen(*p), weight(i));
            [x * w, y * w, w]
        };
        Some(Nurbs {
            degree,
            points: s.control_points.iter().enumerate().map(weighed).collect(),
            knots,
        })
    }

    /// Sus tramos con largo, entre dos nudos: cuál es, y de qué a qué valor va.
    fn spans(&self) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        let last = self.knots.len() - self.degree - 1;
        (self.degree..last)
            .map(|span| (span, self.knots[span], self.knots[span + 1]))
            .filter(|(_, a, b)| b > a)
    }

    /// Los puntos de control del tramo `span`, que lo encierran.
    fn controls(&self, span: usize) -> impl Iterator<Item = [f64; 3]> + '_ {
        (span - self.degree..=span).map(|i| self.points[i % self.points.len()])
    }

    /// El punto del tramo `span` en `u`, por el algoritmo de De Boor en
    /// coordenadas homogéneas.
    fn at(&self, span: usize, u: f64) -> Point {
        let (degree, knots) = (self.degree, &self.knots);
        let mut d: Vec<[f64; 3]> = self.controls(span).collect();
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
    }
}

/// La spline cúbica que pasa por los puntos de ajuste.
fn by_fit(s: &Spline, fine: f64) -> Option<Vec<Point>> {
    let fitted = fitted(s)?;
    let flat = |v: [f64; 3]| [v[0], v[1]];
    let mut points = Vec::new();
    for i in 0..fitted.spans.len() {
        sample(&mut points, fine, |t| fitted.at(i, t, flat, flat));
    }
    Some(points)
}

/// Una curva cúbica por sus puntos, con su pendiente en cada uno.
struct Fitted {
    points: Vec<[f64; 3]>,
    spans: Vec<f64>,
    slope: Vec<[f64; 3]>,
}

impl Fitted {
    /// El punto de su tramo `i` en `t`, de 0 a 1, vista en planta: `at` lleva a
    /// ella los puntos, y `along`, las pendientes.
    fn at(
        &self,
        i: usize,
        t: f64,
        at: impl Fn([f64; 3]) -> Point,
        along: impl Fn([f64; 3]) -> Point,
    ) -> Point {
        let (t2, t3, h) = (t * t, t * t * t, self.spans[i]);
        let (p, q) = (at(self.points[i]), at(self.points[i + 1]));
        let (u, v) = (along(self.slope[i]), along(self.slope[i + 1]));
        std::array::from_fn(|k| {
            (2.0 * t3 - 3.0 * t2 + 1.0) * p[k]
                + (t3 - 2.0 * t2 + t) * h * u[k]
                + (3.0 * t2 - 2.0 * t3) * q[k]
                + (t3 - t2) * h * v[k]
        })
    }
}

/// La spline cúbica de los puntos de ajuste de `s`, como la dibuja OCS: con las
/// tangentes de sus extremos, natural sin ellas o, si es periódica, con las
/// pendientes que OCS le da (`as_ocs_closes`). No cuenta la tolerancia de ajuste, que
/// OCS usa para simplificarla.
fn fitted(s: &Spline) -> Option<Fitted> {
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
        return Some(Fitted {
            points: p,
            spans,
            slope,
        });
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
    Some(Fitted {
        points: p,
        spans,
        slope,
    })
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

// --- Los trazos de un objeto ---

/// Hasta cuánto (m) pueden separarse dos puntas que son la misma: lo que deja el
/// redondeo lejos del origen.
const MEET: f64 = 1e-6;
/// Lo que el redondeo mueve a lo más un punto de una curva, por unidad de su mayor
/// coordenada: varias veces el paso entre dos números seguidos.
const ROUNDED: f64 = 16.0 * f64::EPSILON;
/// Hasta qué coordenada (m) se sigue una recta sin fin.
const FAR: f64 = 1e9;
/// Cuánto se alarga a lo más la punta de una esquina en una polilínea con ancho,
/// en medios anchos: OCS deja sin punta las más cerradas.
const MITRE: f64 = 8.0;
/// Hasta qué ancho (unidades del dibujo) una polilínea no tiene ancho.
const THIN: f64 = 1e-9;

/// Todo el plano.
pub const EVERYWHERE: [f64; 4] = [
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
    f64::INFINITY,
    f64::INFINITY,
];

/// Un trazo: rectos seguidos, en planta y en metros.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    pub points: Vec<Point>,
    /// Cuánto (m) puede apartarse de ellos la curva que eran.
    pub sagitta: f64,
}

/// En cuántos rectos se parte una curva.
#[derive(Debug, Clone, Copy)]
pub enum Fine {
    /// En los que hagan falta para que no se aparte de ellos más que esto (m).
    Sagitta(f64),
    /// En estos.
    Parts(usize),
}

impl Fine {
    /// En cuántos, si uno solo se aparta `whole`: la flecha baja con el cuadrado
    /// de las partes.
    fn parts(self, whole: f64) -> usize {
        match self {
            Fine::Sagitta(most) => ((whole / most).sqrt().ceil() as usize).clamp(1, MOST),
            Fine::Parts(n) => n,
        }
    }

    /// Lo que se aparta de esos `n` rectos. Si se pidió una flecha, es ella: así
    /// todas las curvas seguidas de un objeto son un solo trazo.
    fn sagitta(self, whole: f64, n: usize) -> f64 {
        let own = whole / (n * n) as f64;
        match self {
            Fine::Sagitta(most) => own.max(most),
            Fine::Parts(_) => own,
        }
    }
}

/// De donde está guardado un objeto (el espacio modelo o un bloque) a la planta,
/// en metros.
#[derive(Debug, Clone, Copy)]
pub struct Place([[f64; 4]; 2]);

impl Place {
    /// `to_world` lleva de las coordenadas del objeto a las del dibujo.
    pub fn new(to_world: &Transform, meters_per_unit: f64) -> Place {
        let row = |k: usize| to_world.matrix.m[k].map(|c| c * meters_per_unit);
        Place([row(0), row(1)])
    }

    pub fn point(&self, p: Vector3) -> Point {
        let v = self.vector(p);
        [v[0] + self.0[0][3], v[1] + self.0[1][3]]
    }

    fn vector(&self, v: Vector3) -> Point {
        self.0.map(|r| r[0] * v.x + r[1] * v.y + r[2] * v.z)
    }

    /// Cuánto crece, a lo más, un largo al llevarlo a la planta.
    fn stretch(&self) -> f64 {
        let squares = self
            .0
            .iter()
            .map(|r| r[0] * r[0] + r[1] * r[1] + r[2] * r[2]);
        squares.sum::<f64>().sqrt()
    }
}

/// El plano en que está dibujado un objeto, visto en planta y en metros.
struct Flat {
    origin: Point,
    x: Point,
    y: Point,
}

impl Flat {
    fn of(place: &Place, normal: Vector3, elevation: f64) -> Flat {
        let Plane(axes) = Plane::of(normal);
        let [x, y, n] = axes.map(|[x, y, z]| Vector3::new(x, y, z));
        Flat {
            origin: place.point(n * elevation),
            x: place.vector(x),
            y: place.vector(y),
        }
    }

    fn at(&self, p: Point) -> Point {
        let v = self.vector(p);
        [v[0] + self.origin[0], v[1] + self.origin[1]]
    }

    fn vector(&self, v: Point) -> Point {
        std::array::from_fn(|k| self.x[k] * v[0] + self.y[k] * v[1])
    }

    fn round(&self, center: Point, radius: f64) -> Round {
        Round {
            center: self.at(center),
            u: self.vector([radius, 0.0]),
            v: self.vector([0.0, radius]),
        }
    }
}

/// Un círculo visto en planta, que puede ser una elipse: `center` + `u`·cos +
/// `v`·sen.
struct Round {
    center: Point,
    u: Point,
    v: Point,
}

impl Round {
    fn at(&self, angle: f64) -> Point {
        let (sin, cos) = angle.sin_cos();
        std::array::from_fn(|k| self.center[k] + self.u[k] * cos + self.v[k] * sin)
    }

    /// Sus semiejes: el menor y el mayor.
    fn sizes(&self) -> [f64; 2] {
        let dot = |a: Point, b: Point| a[0] * b[0] + a[1] * b[1];
        let (uu, vv, uv) = (
            dot(self.u, self.u),
            dot(self.v, self.v),
            dot(self.u, self.v),
        );
        let (middle, apart) = ((uu + vv) / 2.0, ((uu - vv) / 2.0).hypot(uv));
        [
            (middle - apart).max(0.0).sqrt(),
            (middle + apart).max(0.0).sqrt(),
        ]
    }
}

/// Cuánto gira un arco entre dos ángulos a `angle` uno del otro. El mismo ángulo
/// en las dos puntas es una vuelta entera, y no un arco sin largo.
fn turned(angle: f64) -> f64 {
    match angle.rem_euclid(TAU) {
        turn if turn < 1e-9 => TAU,
        turn => turn,
    }
}

/// Cuánto gira una elipse entre dos parámetros a `angle` uno del otro. Una vuelta o
/// más es entera: el final de una entera puede venir redondeado hacia arriba, como
/// 6,28319 en un DXF.
fn around(angle: f64) -> f64 {
    if angle >= TAU {
        TAU
    } else {
        turned(angle)
    }
}

/// `entity`, si es un arco, un círculo o una elipse, visto en planta: desde qué
/// ángulo y cuánto gira.
fn round_of(entity: &EntityType, place: &Place) -> Option<(Round, f64, f64)> {
    let planar = |normal: Vector3, center: Vector3, radius: f64| {
        Flat::of(place, normal, center.z).round([center.x, center.y], radius)
    };
    Some(match entity {
        EntityType::Arc(a) => (
            planar(a.normal, a.center, a.radius),
            a.start_angle,
            turned(a.end_angle - a.start_angle),
        ),
        EntityType::Circle(c) => (planar(c.normal, c.center, c.radius), 0.0, TAU),
        // Una elipse, al revés que los otros dos, ya está en el espacio.
        EntityType::Ellipse(e) => {
            let Plane([.., n]) = Plane::of(e.normal);
            let minor = Vector3::new(n[0], n[1], n[2]).cross(&e.major_axis) * e.minor_axis_ratio;
            let round = Round {
                center: place.point(e.center),
                u: place.vector(e.major_axis),
                v: place.vector(minor),
            };
            let turn = around(e.end_parameter - e.start_parameter);
            (round, e.start_parameter, turn)
        }
        _ => return None,
    })
}

/// El centro y el radio (m) de `entity`, si en planta es un círculo entero. `None` si
/// su centro no se sabe: así cuenta entre lo que no se puede leer (`strokes`).
pub fn circle(entity: &EntityType, place: &Place) -> Option<(Point, f64)> {
    let (round, _, turn) = round_of(entity, place)?;
    let [least, most] = round.sizes();
    let is_round = turn == TAU && most > 0.0 && most - least <= 1e-9 * most;
    let is_upright = lean(entity, place) == [0.0; 2];
    let is_placed = round.center.iter().all(|c| c.is_finite());
    (is_round && is_upright && is_placed).then_some((round.center, most))
}

/// Lo mismo de lo que dibujan `strokes`, si su borde de afuera es un círculo: el de un
/// relleno redondo, o el que hace una polilínea, con ancho o sin él. `None` si pasa de
/// `most` m de radio.
pub fn disc(strokes: &[Stroke], most: f64) -> Option<(Point, f64)> {
    let points = || strokes.iter().flat_map(|s| &s.points).copied();
    let start = points().next()?;
    // Las esquinas quedan sobre el círculo: por tres de ellas pasa uno solo.
    let farthest =
        |from: &dyn Fn(Point) -> f64| points().max_by(|a, b| from(*a).total_cmp(&from(*b)));
    let a = farthest(&|p| between(start, p))?;
    if between(start, a) > 2.0 * most + MEET {
        return None;
    }
    let b = farthest(&|p| between(a, p))?;
    let c = farthest(&|p| between(a, p).min(between(b, p)))?;
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
    let twice = 2.0 * (u[0] * v[1] - u[1] * v[0]);
    let [uu, vv] = [u, v].map(|w| w[0] * w[0] + w[1] * w[1]);
    let center = [
        a[0] + (uu * v[1] - vv * u[1]) / twice,
        a[1] + (vv * u[0] - uu * v[0]) / twice,
    ];
    let radius = between(center, a);
    // Los rectos que van por él dan la vuelta entera, y los demás quedan dentro.
    let mut turned = 0.0;
    for stroke in strokes {
        for w in stroke.points.windows(2) {
            let [from, to] = [w[0], w[1]].map(|p| between(center, p) - radius);
            if from > MEET || to > MEET {
                return None;
            }
            let middle = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
            let sagitta = radius - between(center, middle);
            if from.min(to) >= -MEET && sagitta <= stroke.sagitta + MEET {
                turned += 2.0 * (between(w[0], w[1]) / (2.0 * radius)).min(1.0).asin();
            }
        }
    }
    (radius <= most && turned >= TAU - 1e-3).then_some((center, radius))
}

/// Cuánto se corre en planta un borde de `entity` del otro, si tiene espesor: nada, si
/// está a plomo.
fn lean(entity: &EntityType, place: &Place) -> Point {
    let (thickness, normal) = match entity {
        EntityType::Line(l) => (l.thickness, l.normal),
        EntityType::Arc(a) => (a.thickness, a.normal),
        EntityType::Circle(c) => (c.thickness, c.normal),
        EntityType::LwPolyline(p) => (p.thickness, p.normal),
        EntityType::Polyline2D(p) => (p.thickness, p.normal),
        EntityType::Solid(s) => (s.thickness, s.normal),
        _ => return [0.0; 2],
    };
    let Plane([.., n]) = Plane::of(normal);
    let lean = place.vector(Vector3::new(n[0], n[1], n[2]) * thickness);
    if lean[0].hypot(lean[1]) > MEET {
        lean
    } else {
        [0.0; 2]
    }
}

/// Si la caja de `points`, con `margin` (m) alrededor, no toca `zone`.
pub fn misses(points: &[Point], margin: f64, zone: [f64; 4]) -> bool {
    (0..2).any(|k| {
        points.iter().all(|p| p[k] + margin < zone[k])
            || points.iter().all(|p| p[k] - margin > zone[k + 2])
    })
}

/// Los trazos de `entity` que tocan `zone` ([x mínimo, y mínimo, x máximo, y
/// máximo], en metros), y si se pudo leer entero. Un sólido, una imagen o un
/// objeto de otro programa no tienen líneas que leer.
pub fn strokes(
    doc: &CadDocument,
    entity: &EntityType,
    place: &Place,
    zone: [f64; 4],
    fine: Fine,
) -> (Vec<Stroke>, bool) {
    let mut out = Strokes {
        zone,
        fine,
        lean: lean(entity, place),
        found: Vec::new(),
        torn: false,
    };
    out.entity(doc, entity, place);
    (out.found, !out.torn)
}

/// Los de `strokes` que tocan `zone`.
pub fn near(strokes: &[Stroke], zone: [f64; 4]) -> Vec<Stroke> {
    let mut out = Strokes {
        zone,
        fine: Fine::Parts(1),
        lean: [0.0; 2],
        found: Vec::new(),
        torn: false,
    };
    for stroke in strokes {
        for w in stroke.points.windows(2) {
            out.chord(w[0], w[1], stroke.sagitta);
        }
    }
    out.found
}

/// Si `entity` es un relleno: sus trazos rodean lo que se ve pintado.
pub fn is_fill(entity: &EntityType) -> bool {
    match entity {
        EntityType::Hatch(_) | EntityType::Solid(_) | EntityType::Face3D(_) => true,
        EntityType::LwPolyline(p) => {
            p.constant_width > 0.0
                || p.vertices
                    .iter()
                    .any(|v| v.start_width > 0.0 || v.end_width > 0.0)
        }
        EntityType::Polyline2D(p) => {
            p.start_width > 0.0
                || p.end_width > 0.0
                || p.vertices
                    .iter()
                    .any(|v| v.start_width > 0.0 || v.end_width > 0.0)
        }
        _ => false,
    }
}

/// A cuánto queda `p` del recto `side`.
pub fn to_side(p: Point, [a, b]: [Point; 2]) -> f64 {
    let v = [b[0] - a[0], b[1] - a[1]];
    let size = v[0] * v[0] + v[1] * v[1];
    let t = if size > 0.0 {
        (((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / size).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a[0] + v[0] * t - p[0]).hypot(a[1] + v[1] * t - p[1])
}

/// Un contorno cerrado, por sus lados, en metros: el de un recorte o el de un
/// relleno, que puede tener huecos.
pub struct Ring {
    pub sides: Vec<[Point; 2]>,
    /// Su caja: [x mínimo, y mínimo, x máximo, y máximo].
    area: [f64; 4],
}

impl Ring {
    pub fn new(sides: Vec<[Point; 2]>) -> Ring {
        let (most, least) = (f64::INFINITY, f64::NEG_INFINITY);
        let corners = sides.iter().flatten();
        let area = corners.fold([most, most, least, least], |a, p| {
            let [x, y] = *p;
            [a[0].min(x), a[1].min(y), a[2].max(x), a[3].max(y)]
        });
        Ring { sides, area }
    }

    /// El que forman los rectos de `strokes`.
    pub fn along(strokes: &[Stroke]) -> Ring {
        let sides = strokes.iter().flat_map(|s| s.points.windows(2));
        Ring::new(sides.map(|w| [w[0], w[1]]).collect())
    }

    /// Si `p` está dentro, o en el borde.
    pub fn holds(&self, p: Point) -> bool {
        let crosses = |[a, b]: &&[Point; 2]| {
            (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        };
        !misses(&[p], MEET, self.area)
            && (self.sides.iter().filter(crosses).count() % 2 == 1 || self.far(p) <= MEET)
    }

    /// A cuánto queda `p` del borde.
    pub fn far(&self, p: Point) -> f64 {
        let far = self.sides.iter().map(|side| to_side(p, *side));
        far.fold(f64::INFINITY, f64::min)
    }

    /// Si rodea a `inner`, que no lo cruza pero puede tocarlo.
    fn surrounds(&self, inner: &Ring) -> bool {
        let mut corners = inner.sides.iter().map(|[a, _]| *a);
        let apart = corners.find(|p| misses(&[*p], MEET, self.area) || self.far(*p) > MEET);
        apart.is_some_and(|p| self.holds(p))
    }
}

/// Un tramo de una polilínea en su plano, con medio ancho en cada punta.
struct Leg {
    from: Point,
    to: Point,
    bulge: f64,
    half: [f64; 2],
}

impl Leg {
    fn is_straight(&self) -> bool {
        self.bulge.abs() < 1e-9
    }

    /// La dirección de su comienzo a su final.
    fn along(&self) -> Point {
        let size = between(self.from, self.to);
        std::array::from_fn(|k| (self.to[k] - self.from[k]) / size)
    }

    /// El punto de su costado `side` (1, el izquierdo; −1, el derecho; 0, su
    /// centro) a la fracción `t` de su giro, si es un arco.
    fn on_side(&self, side: f64, t: f64) -> Point {
        let (center, radius, from, sweep) = bend(self.from, self.to, self.bulge);
        let half = self.half[0] + (self.half[1] - self.half[0]) * t;
        // A la izquierda de un arco que gira a la izquierda está su centro.
        let radius = (radius - side * sweep.signum() * half).max(0.0);
        let (sin, cos) = (from + sweep * t).sin_cos();
        [center[0] + radius * cos, center[1] + radius * sin]
    }

    /// Las dos puntas de su costado `side`.
    fn ends(&self, side: f64) -> [Point; 2] {
        if !self.is_straight() {
            return [self.on_side(side, 0.0), self.on_side(side, 1.0)];
        }
        let u = self.along();
        let aside = |p: Point, half: f64| [p[0] - side * half * u[1], p[1] + side * half * u[0]];
        [aside(self.from, self.half[0]), aside(self.to, self.half[1])]
    }
}

/// Los trazos de un objeto, a medida que se leen. Lo que queda fuera de la zona
/// se descarta antes de partir sus curvas.
struct Strokes {
    zone: [f64; 4],
    fine: Fine,
    /// Cuánto se corre en planta el otro borde de lo que se lee (`lean`).
    lean: Point,
    found: Vec<Stroke>,
    /// Si algo no se pudo leer.
    torn: bool,
}

impl Strokes {
    fn entity(&mut self, doc: &CadDocument, entity: &EntityType, place: &Place) {
        if let Some((round, from, sweep)) = round_of(entity, place) {
            return self.arc(&round, from, sweep, None);
        }
        let mesh = PolylineFlags::POLYGON_MESH | PolylineFlags::POLYFACE_MESH;
        match entity {
            EntityType::Line(l) => self.chord(place.point(l.start), place.point(l.end), 0.0),
            EntityType::Ray(r) => self.endless(place, r.base_point, r.direction, 0.0),
            EntityType::XLine(x) => {
                self.endless(place, x.base_point, x.direction, f64::NEG_INFINITY);
            }
            EntityType::LwPolyline(p) => {
                let vertices: Vec<_> = p
                    .vertices
                    .iter()
                    .map(|v| (v.location.x, v.location.y, v.bulge))
                    .collect();
                // Un tramo sin ancho propio en ninguna punta tiene el de la polilínea.
                let widths = |i: usize| {
                    let v = &p.vertices[i];
                    let own = [v.start_width, v.end_width];
                    let is_wide = own.iter().any(|width| *width > THIN);
                    (if is_wide { own } else { [p.constant_width; 2] }).map(halved)
                };
                let flat = Flat::of(place, p.normal, p.elevation);
                self.polyline(&flat, &vertices, widths, p.is_closed);
            }
            EntityType::Polyline2D(p) => {
                let kept = in_sight(p);
                let vertices: Vec<_> = kept
                    .iter()
                    .map(|v| (v.location.x, v.location.y, v.bulge))
                    .collect();
                // Cada punta sin ancho propio tiene el de la polilínea.
                let widths = |i: usize| {
                    let v = kept[i];
                    let ends = [(v.start_width, p.start_width), (v.end_width, p.end_width)];
                    ends.map(|(own, all)| halved(if own > THIN { own } else { all }))
                };
                let flat = Flat::of(place, p.normal, p.elevation);
                self.polyline(&flat, &vertices, widths, p.flags.is_closed());
            }
            EntityType::Polyline(p) if p.flags.bits() & mesh.bits() == 0 => {
                let points = p.vertices.iter().map(|v| v.location);
                self.through(place, points, p.flags.is_closed());
            }
            // De una suavizada se ven solo los vértices que calculó quien la suavizó.
            EntityType::Polyline3D(p) if !p.flags.is_3d_mesh && !p.flags.is_polyface_mesh => {
                let is_curve =
                    |flags: i32| flags & i32::from(VertexFlags::SPLINE_VERTEX.bits()) != 0;
                let is_smooth = p.vertices.iter().any(|v| is_curve(v.flags));
                let kept = p
                    .vertices
                    .iter()
                    .filter(|v| !is_smooth || is_curve(v.flags));
                self.through(place, kept.map(|v| v.position), p.is_closed());
            }
            EntityType::Spline(s) => self.whole_spline(place, s),
            EntityType::Helix(h) => self.whole_spline(place, &h.spline),
            EntityType::Solid(s) => {
                let corner = |p: Vector3| Flat::of(place, s.normal, p.z).at([p.x, p.y]);
                self.ring(s.boundary_corners().into_iter().map(corner).collect());
            }
            // Con sus bordes ocultos: el contorno de la cara es el mismo.
            EntityType::Face3D(f) => {
                self.ring(f.corners().into_iter().map(|p| place.point(p)).collect());
            }
            EntityType::Hatch(h) => self.hatch(place, h),
            EntityType::MLine(m) => self.multiline(doc, place, m),
            _ => match civil_alignment(entity) {
                Some(alignment) => {
                    let flat = Flat::of(place, Vector3::UNIT_Z, 0.0);
                    let runs = joined(&pieces(alignment));
                    for run in &runs {
                        self.polyline(&flat, run, |_| [0.0; 2], false);
                    }
                    // Donde hay un hueco, la biblioteca no supo resolver algo.
                    self.torn |= runs.iter().filter(|run| run.len() > 1).count() != 1;
                }
                None => self.torn = true,
            },
        }
    }

    /// El recto de `a` a `b`, que se aparta `sagitta` de lo dibujado. Si tiene espesor
    /// y no está a plomo, también el de su otro borde y los que los unen.
    fn chord(&mut self, a: Point, b: Point, sagitta: f64) {
        self.push(a, b, sagitta);
        if self.lean != [0.0; 2] {
            let [c, d] = [a, b].map(|p| [p[0] + self.lean[0], p[1] + self.lean[1]]);
            for (from, to, sagitta) in [(c, d, sagitta), (a, c, 0.0), (b, d, 0.0)] {
                self.push(from, to, sagitta);
            }
        }
    }

    /// Si lo que está a `margin` de `points`, y su otro borde, queda fuera de la zona.
    fn misses(&self, points: &[Point], margin: f64) -> bool {
        misses(points, margin + self.lean[0].hypot(self.lean[1]), self.zone)
    }

    /// Un recto: sigue el último trazo, si empieza donde ese termina.
    fn push(&mut self, a: Point, b: Point, sagitta: f64) {
        if !a.iter().chain(&b).all(|c| c.is_finite()) {
            self.torn = true;
            return;
        }
        if a == b || misses(&[a, b], sagitta, self.zone) {
            return;
        }
        let joins = |s: &&mut Stroke| s.sagitta == sagitta && s.points.last() == Some(&a);
        match self.found.last_mut().filter(joins) {
            Some(last) => last.points.push(b),
            None => self.found.push(Stroke {
                points: vec![a, b],
                sagitta,
            }),
        }
    }

    /// El arco de `round` desde el ángulo `from`, que gira `sweep`; `ends` son sus
    /// puntas, si se conocen mejor que por la cuenta.
    fn arc(&mut self, round: &Round, from: f64, sweep: f64, ends: Option<[Point; 2]>) {
        let [_, most] = round.sizes();
        let numbers = [round.center[0], round.center[1], most, from, sweep];
        if !numbers.iter().all(|c| c.is_finite()) {
            self.torn = true;
            return;
        }
        if self.misses(&[round.center], most) {
            return;
        }
        let entire = sweep.abs() >= TAU;
        let whole = most * sweep * sweep / 8.0;
        let quarters = (sweep.abs() / FRAC_PI_2).ceil().max(1.0) as usize;
        let n = self.fine.parts(whole).max(quarters);
        // Una vuelta entera pasa por las puntas de sus dos ejes.
        let n = if entire { n.next_multiple_of(4) } else { n };
        let sagitta = self.fine.sagitta(whole, n);
        let [start, end] = ends.unwrap_or_else(|| {
            let start = round.at(from);
            [
                start,
                if entire {
                    start
                } else {
                    round.at(from + sweep)
                },
            ]
        });
        let mut last = start;
        for k in 1..=n {
            let next = if k == n {
                end
            } else {
                round.at(from + sweep * k as f64 / n as f64)
            };
            self.chord(last, next, sagitta);
            last = next;
        }
    }

    /// La curva suave `at`, para t de 0 a 1, de la que lo dibujado se aparta `stray`.
    fn curve(&mut self, stray: f64, at: impl Fn(f64) -> Point) {
        const ROUGH: usize = 16;
        let rough: [Point; ROUGH + 1] = std::array::from_fn(|k| at(k as f64 / ROUGH as f64));
        if !rough.iter().flatten().all(|c| c.is_finite()) {
            self.torn = true;
            return;
        }
        // Un recto se aparta de la curva a lo más un octavo de su segunda
        // derivada, que se mide en cada tres puntos seguidos; la mitad más cubre
        // lo que cambia entre ellos.
        let second = |w: &[Point]| {
            let bent = |k: usize| w[0][k] - 2.0 * w[1][k] + w[2][k];
            bent(0).hypot(bent(1))
        };
        let part = 1.5 * rough.windows(3).map(second).fold(0.0, f64::max) / 8.0;
        if self.misses(&rough, part + stray) {
            return;
        }
        let whole = part * (ROUGH * ROUGH) as f64;
        let n = self.fine.parts(whole);
        // Nunca menos que lo que deja el redondeo: una recta se partiría sin fin.
        let largest = rough.iter().flatten().map(|c| c.abs()).fold(0.0, f64::max);
        let sagitta = self.fine.sagitta(whole, n).max(ROUNDED * largest);
        let part = |k: usize| k as f64 / n as f64;
        let mut last = rough[0];
        let mut spare = MOST;
        for k in 1..=n {
            let next = at(part(k));
            let (t, ends) = ([part(k - 1), part(k)], [last, next]);
            self.split(&at, t, ends, [sagitta, stray], &mut spare);
            last = next;
        }
        self.torn |= spare == 0;
    }

    /// La curva `at` entre los valores `t`, en que pasa por `ends`: un recto o, donde a
    /// medio camino se aparta de él más que `sagitta`, los de sus dos mitades. Así una
    /// spline con pesos muy distintos se parte más donde dobla. Lo dibujado se aparta
    /// de ella hasta `stray`. `spare` es cuántas veces más se puede partir.
    fn split(
        &mut self,
        at: &impl Fn(f64) -> Point,
        t: [f64; 2],
        ends: [Point; 2],
        [sagitta, stray]: [f64; 2],
        spare: &mut usize,
    ) {
        let half = (t[0] + t[1]) / 2.0;
        let middle = at(half);
        let is_far = to_side(middle, ends) > sagitta && t[0] < half && half < t[1];
        if is_far && *spare > 0 {
            *spare -= 1;
            let most = [sagitta, stray];
            self.split(at, [t[0], half], [ends[0], middle], most, spare);
            self.split(at, [half, t[1]], [middle, ends[1]], most, spare);
        } else {
            self.chord(ends[0], ends[1], sagitta + stray);
        }
    }

    /// La recta que pasa por `base`, donde cruza la zona; `from` es 0 si empieza en
    /// `base`.
    fn endless(&mut self, place: &Place, base: Vector3, direction: Vector3, from: f64) {
        let (base, along) = (place.point(base), place.vector(direction));
        let (mut start, mut end) = (from, f64::INFINITY);
        for k in 0..2 {
            let (low, high) = (self.zone[k].max(-FAR), self.zone[k + 2].min(FAR));
            if along[k] == 0.0 {
                if base[k] < low || base[k] > high {
                    return;
                }
                continue;
            }
            let (a, b) = ((low - base[k]) / along[k], (high - base[k]) / along[k]);
            (start, end) = (start.max(a.min(b)), end.min(a.max(b)));
        }
        // Vista de punta, es un punto.
        if along == [0.0; 2] || end < start {
            return;
        }
        let at = |t: f64| [base[0] + along[0] * t, base[1] + along[1] * t];
        self.chord(at(start), at(end), 0.0);
    }

    /// Los rectos que pasan por `points`.
    fn through(&mut self, place: &Place, points: impl Iterator<Item = Vector3>, closed: bool) {
        let points: Vec<Point> = points.map(|p| place.point(p)).collect();
        for w in points.windows(2) {
            self.chord(w[0], w[1], 0.0);
        }
        if let (true, Some(&first), Some(&last)) = (closed, points.first(), points.last()) {
            self.chord(last, first, 0.0);
        }
    }

    /// El contorno de esquinas `corners`.
    fn ring(&mut self, corners: Vec<Point>) {
        for (i, &a) in corners.iter().enumerate() {
            self.chord(a, corners[(i + 1) % corners.len()], 0.0);
        }
    }

    /// La polilínea de `vertices` (x, y, `bulge`) en el plano `flat`, con los medios
    /// anchos que da `half` al tramo que sale de cada uno: su línea o, donde es
    /// ancha, el contorno de su franja.
    fn polyline(
        &mut self,
        flat: &Flat,
        vertices: &[(f64, f64, f64)],
        half: impl Fn(usize) -> [f64; 2],
        closed: bool,
    ) {
        let n = vertices.len();
        let legs: Vec<Leg> = (0..if closed { n } else { n.saturating_sub(1) })
            .map(|i| {
                let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                Leg {
                    from: [a.0, a.1],
                    to: [b.0, b.1],
                    bulge: a.2,
                    half: half(i),
                }
            })
            .filter(|leg| leg.from != leg.to)
            .collect();
        if legs.iter().all(|leg| leg.half == [0.0; 2]) {
            for leg in &legs {
                self.side(flat, leg, 0.0, [leg.from, leg.to]);
            }
            return;
        }
        let next = |i: usize| match i + 1 {
            j if j < legs.len() => Some(j),
            _ => closed.then_some(0),
        };
        let mut sides = [1.0, -1.0]
            .map(|side| -> Vec<[Point; 2]> { legs.iter().map(|leg| leg.ends(side)).collect() });
        // Dos tramos rectos terminan en la punta de su esquina.
        for i in 0..legs.len() {
            let Some(j) = next(i) else {
                continue;
            };
            let tips = mitre(&legs[i], &legs[j]).into_iter().flatten();
            for (side, tip) in sides.iter_mut().zip(tips) {
                (side[i][1], side[j][0]) = (tip, tip);
            }
        }
        // El contorno queda siempre cerrado, para saber qué hay dentro: un tramo sin
        // ancho va y vuelve por su línea.
        for (ends, side) in sides.iter().zip([1.0, -1.0]) {
            for (leg, ends) in legs.iter().zip(ends) {
                self.side(flat, leg, side, *ends);
            }
        }
        // Lo que falta para cerrarlo: una tapa en cada extremo y, de un tramo al otro,
        // un bisel si alguno es un arco, o sus dos tapas si son rectos y no hay punta.
        let cap = |i: usize, end: usize| [sides[0][i][end], sides[1][i][end]];
        let mut rest: Vec<[Point; 2]> = Vec::new();
        for i in 0..legs.len() {
            let Some(j) = next(i) else {
                rest.extend([cap(0, 0), cap(i, 1)]);
                continue;
            };
            if !(legs[i].is_straight() && legs[j].is_straight()) {
                rest.extend(sides.iter().map(|side| [side[i][1], side[j][0]]));
            } else if mitre(&legs[i], &legs[j]).is_none() {
                rest.extend([cap(i, 1), cap(j, 0)]);
            }
        }
        for [a, b] in rest.into_iter().map(|cap| cap.map(|p| flat.at(p))) {
            if between(a, b) > MEET {
                self.chord(a, b, 0.0);
            }
        }
    }

    /// El costado `side` de `leg` (`Leg::on_side`), entre las puntas `ends`.
    fn side(&mut self, flat: &Flat, leg: &Leg, side: f64, ends: [Point; 2]) {
        let ends = ends.map(|p| flat.at(p));
        if leg.is_straight() {
            return self.chord(ends[0], ends[1], 0.0);
        }
        if side != 0.0 && leg.half[0] != leg.half[1] {
            return self.curve(0.0, |t| flat.at(leg.on_side(side, t)));
        }
        let (center, radius, from, sweep) = bend(leg.from, leg.to, leg.bulge);
        let radius = (radius - side * sweep.signum() * leg.half[0]).max(0.0);
        self.arc(&flat.round(center, radius), from, sweep, Some(ends));
    }

    fn whole_spline(&mut self, place: &Place, s: &Spline) {
        let point = |p: [f64; 3]| place.point(Vector3::new(p[0], p[1], p[2]));
        let vector = |v: [f64; 3]| place.vector(Vector3::new(v[0], v[1], v[2]));
        // Con la tolerancia, OCS simplifica la curva de ajuste, si no es periódica.
        let loose = if s.flags.periodic {
            0.0
        } else {
            s.fit_tolerance
        };
        let stray = loose.max(0.0) * place.stretch();
        self.torn |= self.spline(s, stray, point, vector).is_none();
    }

    /// La spline `s`, con sus puntos y sus pendientes llevados a la planta por `at` y
    /// `along`; devuelve sus puntas. Si es la de unos puntos de ajuste, lo dibujado se
    /// aparta de ella hasta `stray`. `None` si sus datos no dan una curva.
    fn spline(
        &mut self,
        s: &Spline,
        stray: f64,
        at: impl Fn([f64; 3]) -> Point,
        along: impl Fn([f64; 3]) -> Point,
    ) -> Option<[Point; 2]> {
        let degree = usize::try_from(s.degree).ok().filter(|&d| d >= 1)?;
        let by_controls = s.control_points.len() > degree || s.fit_points.is_empty();
        let nurbs = by_controls
            .then(|| Nurbs::of(s, degree, |p| at([p.x, p.y, p.z])))
            .flatten();
        let ends = if let Some(nurbs) = nurbs {
            let spans: Vec<_> = nurbs.spans().collect();
            for &(span, a, b) in &spans {
                let hull: Vec<Point> = nurbs
                    .controls(span)
                    .map(|[x, y, w]| [x / w, y / w])
                    .collect();
                if !misses(&hull, 0.0, self.zone) {
                    self.curve(0.0, |t| nurbs.at(span, a + (b - a) * t));
                }
            }
            let (first, last) = (spans.first()?, spans.last()?);
            [nurbs.at(first.0, first.1), nurbs.at(last.0, last.2)]
        } else {
            let fitted = fitted(s)?;
            for i in 0..fitted.spans.len() {
                self.curve(stray, |t| fitted.at(i, t, &at, &along));
            }
            [at(fitted.points[0]), at(*fitted.points.last()?)]
        };
        // OCS une con un recto los extremos de una cerrada que no se tocan.
        if (s.flags.closed || s.flags.periodic) && between(ends[0], ends[1]) > MEET {
            self.chord(ends[1], ends[0], 0.0);
        }
        Some(ends)
    }

    /// El contorno de un sombreado: el de afuera y el de sus huecos, los que muestra su
    /// estilo de islas. OCS mira las marcas de cada uno y, donde no bastan, cuántos lo
    /// rodean.
    fn hatch(&mut self, place: &Place, hatch: &Hatch) {
        let flat = Flat::of(place, hatch.normal, hatch.elevation);
        // El recuadro que rodea un texto no es de su contorno. De un color liso, OCS
        // deja sin rellenar un contorno marcado como abierto.
        let text = BoundaryPathFlags::TEXTBOX.bits() | BoundaryPathFlags::TEXT_ISLAND.bits();
        let is_color = hatch.is_solid || hatch.gradient_color.is_enabled();
        let paths: Vec<&BoundaryPath> = hatch
            .paths
            .iter()
            .filter(|p| p.flags.bits() & text == 0 && !p.edges.is_empty())
            .filter(|p| !(is_color && p.flags.is_not_closed()))
            .collect();
        let external = BoundaryPathFlags::EXTERNAL.bits();
        let outermost = external | BoundaryPathFlags::OUTERMOST.bits();
        let marks = match hatch.style {
            HatchStyleType::Normal => outermost | BoundaryPathFlags::DERIVED.bits(),
            HatchStyleType::Outer => outermost,
            HatchStyleType::Ignore => external,
        };
        let is_marked = |path: &&BoundaryPath| path.flags.bits() & marks != 0;
        let unmarked = !paths.iter().any(is_marked);
        let rings = OnceCell::new();
        let depth = |i: usize| {
            let rings: &Vec<Ring> =
                rings.get_or_init(|| paths.iter().map(|p| ring(&flat, p)).collect());
            rings.iter().filter(|r| r.surrounds(&rings[i])).count()
        };
        for (i, path) in paths.iter().enumerate() {
            let before = std::mem::take(&mut self.found);
            self.path(&flat, path);
            let own = std::mem::replace(&mut self.found, before);
            let is_seen = is_marked(path)
                || match hatch.style {
                    HatchStyleType::Normal => unmarked || depth(i) <= 1,
                    HatchStyleType::Outer => depth(i) <= 1,
                    HatchStyleType::Ignore => unmarked && depth(i) == 0,
                };
            if is_seen {
                self.found.extend(own);
            }
        }
    }

    /// Un contorno de un sombreado, en el plano `flat`. El relleno se cierra aunque sus
    /// bordes no se toquen.
    fn path(&mut self, flat: &Flat, path: &BoundaryPath) {
        let mut ends = Vec::with_capacity(path.edges.len());
        for edge in &path.edges {
            match self.edge(flat, edge) {
                Some(own) => ends.push(own),
                None => self.torn = true,
            }
        }
        let mut joints = joints(ends);
        joints.retain(|[a, b]| !meet(*a, *b));
        for &[a, b] in &joints {
            // El que va de un contorno a otro y vuelve no encierra nada.
            if !joints.iter().any(|[c, d]| meet(*c, b) && meet(*d, a)) {
                self.chord(a, b, 0.0);
            }
        }
    }

    /// Un borde del contorno de un sombreado en el plano `flat`; devuelve sus
    /// puntas, en planta. `None` si no se entiende.
    fn edge(&mut self, flat: &Flat, edge: &BoundaryEdge) -> Option<[Point; 2]> {
        let xy = |p: Vector2| [p.x, p.y];
        // Uno que gira como el reloj va de menos su primer ángulo a menos el
        // segundo.
        let mut turn = |round: Round, from: f64, sweep: f64, left: bool| {
            let side = if left { 1.0 } else { -1.0 };
            let (from, sweep) = (side * from, side * sweep);
            self.arc(&round, from, sweep, None);
            [round.at(from), round.at(from + sweep)]
        };
        match edge {
            BoundaryEdge::Line(l) => {
                let ends = [flat.at(xy(l.start)), flat.at(xy(l.end))];
                self.chord(ends[0], ends[1], 0.0);
                Some(ends)
            }
            BoundaryEdge::CircularArc(a) => {
                let round = flat.round(xy(a.center), a.radius);
                let sweep = turned(a.end_angle - a.start_angle);
                Some(turn(round, a.start_angle, sweep, a.counter_clockwise))
            }
            BoundaryEdge::EllipticArc(e) => {
                let major = xy(e.major_axis_endpoint);
                let minor = [-major[1], major[0]].map(|c| c * e.minor_axis_ratio);
                let round = Round {
                    center: flat.at(xy(e.center)),
                    u: flat.vector(major),
                    v: flat.vector(minor),
                };
                let sweep = around(e.end_angle - e.start_angle);
                Some(turn(round, e.start_angle, sweep, e.counter_clockwise))
            }
            BoundaryEdge::Spline(s) => {
                let mut spline = Spline {
                    degree: s.degree,
                    knots: s.knots.clone(),
                    control_points: s
                        .control_points
                        .iter()
                        .map(|p| Vector3::new(p.x, p.y, 0.0))
                        .collect(),
                    fit_points: s
                        .fit_points
                        .iter()
                        .map(|p| Vector3::new(p.x, p.y, 0.0))
                        .collect(),
                    begin_tangent: Vector3::new(s.start_tangent.x, s.start_tangent.y, 0.0),
                    end_tangent: Vector3::new(s.end_tangent.x, s.end_tangent.y, 0.0),
                    ..Spline::new()
                };
                spline.flags.periodic = s.periodic;
                // El peso de un punto de control va en su tercera coordenada.
                if s.rational {
                    spline.weights = s.control_points.iter().map(|p| p.z).collect();
                }
                let point = |p: [f64; 3]| flat.at([p[0], p[1]]);
                self.spline(&spline, 0.0, point, |v| flat.vector([v[0], v[1]]))
            }
            BoundaryEdge::Polyline(p) => {
                let vertices: Vec<_> = p.vertices.iter().map(|v| (v.x, v.y, v.z)).collect();
                self.polyline(flat, &vertices, |_| [0.0; 2], p.is_closed);
                let (first, last) = (vertices.first()?, vertices.last()?);
                let last = if p.is_closed { first } else { last };
                Some([first, last].map(|v| flat.at([v.0, v.1])))
            }
        }
    }

    /// Las partes rellenas de un tramo de una multilínea, por sus cuatro lados; `sides`
    /// son las líneas de sus costados: de dónde a dónde van, y sus cortes.
    fn filling(&mut self, place: &Place, sides: [(Vector3, Vector3, &MLineSegment); 2]) {
        let mut cuts = vec![[1.0; 2]];
        for (a, b, segment) in &sides {
            let size = (*b - *a).length();
            let own = segment.area_fill_parameters.chunks(2);
            cuts.extend(own.map(|cut| [cut[0] / size, cut.get(1).map_or(1.0, |end| end / size)]));
        }
        cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut from = 0.0;
        for [start, end] in cuts {
            let to = start.min(1.0);
            if to > from {
                let [p, q] =
                    sides.map(|(a, b, _)| [from, to].map(|t| place.point(a + (b - a) * t)));
                for [a, b] in [p, q, [p[0], q[0]], [p[1], q[1]]] {
                    self.chord(a, b, 0.0);
                }
            }
            from = end.max(from);
        }
    }

    /// Una multilínea: cada línea de su estilo, con sus cortes, sus juntas y sus tapas,
    /// y hasta dónde llega su relleno.
    fn multiline(&mut self, doc: &CadDocument, place: &Place, m: &MLine) {
        let style = multiline_style(doc, m);
        let kept = |segments: &[MLineSegment]| {
            let filled = segments.iter().filter(|s| !s.parameters.is_empty());
            filled.count()
        };
        let stored = m.vertices.iter().map(|v| kept(&v.segments)).max();
        let stored = stored.unwrap_or(0);
        // Sin su estilo, como dentro de una referencia externa, las líneas son las
        // que guarda el objeto; si no guarda ninguna, las dos del estilo corriente.
        let offsets: Vec<f64> = match style {
            Some(style) if !style.elements.is_empty() => {
                style.elements.iter().map(|e| e.offset).collect()
            }
            _ if stored > 0 => Vec::new(),
            _ => vec![0.5, -0.5],
        };
        let count = offsets.len().max(stored);
        let shift = match m.justification {
            MLineJustification::Top => -offsets.iter().copied().fold(f64::MIN, f64::max),
            MLineJustification::Bottom => -offsets.iter().copied().fold(f64::MAX, f64::min),
            MLineJustification::Zero => 0.0,
        };
        let (n, closed) = (m.vertices.len(), m.is_closed());
        // A cuánto de su vértice, por su inglete, pasa cada línea: lo que guarda
        // el objeto o, si no lo guarda, lo que dice su estilo.
        let far = |vertex: usize, line: usize| -> Option<f64> {
            let v = &m.vertices[vertex];
            let own = v.segments.get(line).and_then(|s| s.parameters.first());
            own.copied().or_else(|| {
                let across = m.normal.normalize().cross(&v.direction.normalize());
                let slant = v.miter.normalize().dot(&across);
                let slant = slant.signum() * slant.abs().max(1e-9);
                Some((offsets.get(line)? + shift) * m.scale_factor / slant)
            })
        };
        let at = |vertex: usize, line: usize| -> Option<Vector3> {
            let v = &m.vertices[vertex];
            let p = v.position + v.miter * far(vertex, line)?;
            // En las puntas, las líneas terminan en el ángulo que diga el estilo.
            let angle = match style {
                Some(style) if !closed && vertex == 0 => style.start_angle,
                Some(style) if !closed && vertex + 1 == n => style.end_angle,
                _ => return Some(p),
            };
            let along = v.direction.normalize();
            let across = m.normal.normalize().cross(&along);
            let slope = angle.tan();
            Some(match slope.abs() > 1e-9 {
                true => p + along * ((p - v.position).dot(&across) / slope),
                false => p,
            })
        };
        for line in 0..count {
            for i in 0..if closed { n } else { n.saturating_sub(1) } {
                let (Some(a), Some(b)) = (at(i, line), at((i + 1) % n, line)) else {
                    self.torn = true;
                    continue;
                };
                let size = (b - a).length();
                let cuts = m.vertices[i].segments.get(line);
                let cuts = cuts.map_or(&[][..], |s| &s.parameters);
                if !size.is_finite() || !cuts.iter().all(|c| c.is_finite()) {
                    self.torn = true;
                    continue;
                }
                for [from, to] in uncut(cuts, size) {
                    let [p, q] = [from, to].map(|t| place.point(a + (b - a) * (t / size)));
                    self.chord(p, q, 0.0);
                }
            }
        }
        let Some(style) = style else {
            return;
        };
        let flags = &style.flags;
        let is_filled = flags.fill_on && doc.header.fill_mode;
        // Las líneas en un vértice, de un costado al otro: cuál es y por dónde pasa.
        let tips = |vertex: usize| -> Vec<(usize, Vector3)> {
            let tips = (0..count).filter_map(|line| {
                let tip = at(vertex, line)?;
                Some((far(vertex, line)?, (line, tip)))
            });
            let mut tips: Vec<(f64, (usize, Vector3))> = tips.collect();
            tips.sort_by(|a, b| a.0.total_cmp(&b.0));
            tips.into_iter().map(|(_, tip)| tip).collect()
        };
        let corners = if closed { 0..n } else { 1..n.saturating_sub(1) };
        for vertex in corners.filter(|_| flags.display_joints) {
            if let [(_, first), .., (_, last)] = tips(vertex)[..] {
                self.chord(place.point(first), place.point(last), 0.0);
            }
        }
        // El relleno tiene cortes propios, y termina en ellos aunque no haya línea.
        for i in (0..if closed { n } else { n.saturating_sub(1) }).filter(|_| is_filled) {
            let [(low, _), .., (high, _)] = tips(i)[..] else {
                continue;
            };
            let sides = [low, high].map(|line| {
                let segment = m.vertices[i].segments.get(line)?;
                Some((at(i, line)?, at((i + 1) % n, line)?, segment))
            });
            let [Some(low), Some(high)] = sides else {
                continue;
            };
            let is_cut =
                |s: &MLineSegment| s.parameters.len() > 2 || !s.area_fill_parameters.is_empty();
            if is_cut(low.2) || is_cut(high.2) {
                self.filling(place, [low, high]);
            }
        }
        if closed || n < 2 {
            return;
        }
        for (vertex, out, hidden, square, round, inner) in [
            (
                0,
                -1.0,
                MLineFlags::NO_START_CAPS,
                flags.start_square_cap,
                flags.start_round_cap,
                flags.start_inner_arcs_cap,
            ),
            (
                n - 1,
                1.0,
                MLineFlags::NO_END_CAPS,
                flags.end_square_cap,
                flags.end_round_cap,
                flags.end_inner_arcs_cap,
            ),
        ] {
            let tips = tips(vertex);
            let (Some(&(_, first)), Some(&(_, last))) = (tips.first(), tips.last()) else {
                continue;
            };
            let hidden = m.flags.contains(hidden);
            // Un relleno también termina en la punta, tenga o no tapa.
            if (square && !hidden) || is_filled {
                self.chord(place.point(first), place.point(last), 0.0);
            }
            let out = m.vertices[vertex].direction.normalize() * out;
            let mut bow = |a: Vector3, b: Vector3| {
                let u = (a - b) * 0.5;
                let round = Round {
                    center: place.point((a + b) * 0.5),
                    u: place.vector(u),
                    v: place.vector(out * u.length()),
                };
                self.arc(&round, 0.0, PI, None);
            };
            if round && !hidden {
                bow(first, last);
            }
            if inner && !hidden && count > 2 {
                tips.windows(2).for_each(|w| bow(w[0].1, w[1].1));
            }
        }
    }
}

/// Los rectos que van de un borde a otro de un contorno hasta cerrarlo; `edges` son las
/// puntas de cada uno. Pueden venir en cualquier orden y sentido: como OCS, se parte
/// del primero, y se agrega siempre el que tenga una punta más cerca.
fn joints(mut edges: Vec<[Point; 2]>) -> Vec<[Point; 2]> {
    edges.reverse();
    let Some([mut head, mut tail]) = edges.pop() else {
        return Vec::new();
    };
    let mut joints = Vec::with_capacity(edges.len() + 1);
    while let Some(&[start, end]) = edges.last() {
        // Lo corriente es que cada uno siga donde termina el anterior.
        let ways = [(start, end), (end, start)];
        if let Some((_, far)) = ways.into_iter().find(|(near, _)| meet(tail, *near)) {
            edges.pop();
            tail = far;
            continue;
        }
        let (mut least, mut nearest) = (f64::INFINITY, (edges.len() - 1, true, start, end));
        for (k, &[a, b]) in edges.iter().enumerate().rev() {
            for (goes_on, near, far) in [(true, a, b), (true, b, a), (false, b, a), (false, a, b)] {
                let from = if goes_on { tail } else { head };
                let gap = (near[0] - from[0]).powi(2) + (near[1] - from[1]).powi(2);
                if gap < least {
                    (least, nearest) = (gap, (k, goes_on, near, far));
                }
            }
        }
        let (k, goes_on, near, far) = nearest;
        edges.remove(k);
        if goes_on {
            joints.push([tail, near]);
            tail = far;
        } else {
            joints.push([near, head]);
            head = far;
        }
    }
    joints.push([tail, head]);
    joints
}

/// Si `a` y `b` son la misma punta.
fn meet(a: Point, b: Point) -> bool {
    (0..2).all(|k| (a[k] - b[k]).abs() <= MEET)
}

/// El contorno `path` de un sombreado entero, a grandes rasgos.
fn ring(flat: &Flat, path: &BoundaryPath) -> Ring {
    let mut out = Strokes {
        zone: EVERYWHERE,
        fine: Fine::Parts(8),
        lean: [0.0; 2],
        found: Vec::new(),
        torn: false,
    };
    out.path(flat, path);
    Ring::along(&out.found)
}

/// Los vértices de una polilínea en el plano que se ven: los de su polígono de control
/// no, si están los que calculó quien la suavizó.
fn in_sight(p: &Polyline2D) -> Vec<&Vertex2D> {
    let fitted = VertexFlags::SPLINE_VERTEX.bits() | VertexFlags::EXTRA_VERTEX.bits();
    let has = |v: &Vertex2D, flags: u8| v.flags.bits() & flags != 0;
    let is_fitted = p.vertices.iter().any(|v| has(v, fitted));
    let control = VertexFlags::SPLINE_CONTROL.bits();
    let kept = p
        .vertices
        .iter()
        .filter(|v| !(is_fitted && has(v, control)));
    kept.collect()
}

/// Medio ancho de una polilínea, a partir del entero.
fn halved(width: f64) -> f64 {
    if width > THIN {
        width / 2.0
    } else {
        0.0
    }
}

/// La punta de la esquina entre dos tramos rectos seguidos del mismo ancho: la de su
/// costado izquierdo y la del derecho. `None` si no la tienen.
fn mitre(before: &Leg, after: &Leg) -> Option<[Point; 2]> {
    let half = before.half[1];
    let alike = (after.half[0] - half).abs() <= 1e-3 * half;
    if half <= 0.0 || !alike || !(before.is_straight() && after.is_straight()) {
        return None;
    }
    let (u, v) = (before.along(), after.along());
    let (cos, sin) = (u[0] * v[0] + u[1] * v[1], u[0] * v[1] - u[1] * v[0]);
    // La tangente de medio giro es lo que se alarga la punta.
    if 1.0 + cos < 1e-9 || (sin / (1.0 + cos)).abs() > MITRE {
        return None;
    }
    let k = half / (1.0 + cos);
    let tip = [-k * (u[1] + v[1]), k * (u[0] + v[0])];
    let at = before.to;
    Some([1.0, -1.0].map(|side| [at[0] + side * tip[0], at[1] + side * tip[1]]))
}

/// El estilo de la multilínea `m`: por su identificador o, si no lo tiene, por su
/// nombre entre los del dibujo.
fn multiline_style<'a>(doc: &'a CadDocument, m: &MLine) -> Option<&'a MLineStyle> {
    let style = |h: Handle| match doc.objects.get(&h)? {
        ObjectType::MLineStyle(style) => Some(style),
        _ => None,
    };
    m.style_handle.and_then(style).or_else(|| {
        let styles = doc.header.acad_mlinestyle_dict_handle;
        let ObjectType::Dictionary(styles) = doc.objects.get(&styles)? else {
            return None;
        };
        style(styles.get(&m.style_name)?)
    })
}

/// Las partes dibujadas de un tramo de largo `size` de una línea de una
/// multilínea. `parameters` guarda, después de la distancia de la línea, dónde
/// empieza, y luego lo que mide cada parte dibujada y cada corte, por turnos.
fn uncut(parameters: &[f64], size: f64) -> Vec<[f64; 2]> {
    let Some((start, lengths)) = parameters.get(1..).and_then(|p| p.split_first()) else {
        return vec![[0.0, size]];
    };
    let mut at = start.clamp(0.0, size);
    let mut parts = Vec::new();
    for (k, length) in lengths.iter().enumerate() {
        let next = (at + length.max(0.0)).clamp(0.0, size);
        if k % 2 == 0 {
            parts.push([at, next]);
        }
        at = next;
    }
    // Lo que falta hasta el final sigue el turno.
    if lengths.len() % 2 == 0 {
        parts.push([at, size]);
    }
    parts.retain(|[from, to]| to > from);
    parts
}
