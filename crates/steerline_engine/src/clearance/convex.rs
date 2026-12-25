//! Un segmento contra una convexa: qué parte de él queda cerca, a qué distancia
//! pasa y cuánto entra un punto. Las convexas van en antihorario; un punto suelto
//! es un segmento de largo cero.

use super::Point;

/// Partes de un segmento, de 0 a 1, separadas y en orden.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Spans(Vec<(f64, f64)>);

/// Dos partes a menos de esto una de otra son la misma: dos piezas que se tocan
/// en un lado quedan, por el redondeo, a un pelo.
const SLIT: f64 = 1e-9;

impl Spans {
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.0.iter().copied()
    }

    /// Suma la parte `(from, to)`, unida con las que toca.
    pub(super) fn add(&mut self, (mut from, mut to): (f64, f64)) {
        let first = self.0.partition_point(|x| x.1 + SLIT < from);
        let mut last = first;
        while let Some(x) = self.0.get(last).filter(|x| x.0 <= to + SLIT) {
            (from, to) = (from.min(x.0), to.max(x.1));
            last += 1;
        }
        self.0.splice(first..last, [(from, to)]);
    }

    /// Si ya cubre toda la parte `(from, to)`.
    pub(super) fn covers(&self, (from, to): (f64, f64)) -> bool {
        let i = self.0.partition_point(|x| x.1 < to);
        self.0.get(i).is_some_and(|x| x.0 <= from)
    }

    /// Dónde termina la parte que tiene a `t` antes de su final.
    pub(super) fn end(&self, t: f64) -> Option<f64> {
        let i = self.0.partition_point(|x| x.1 <= t);
        self.0.get(i).filter(|x| x.0 <= t).map(|x| x.1)
    }

    /// Lo suyo que no está en `other`.
    pub(super) fn without(&self, other: &Spans) -> Spans {
        let mut out = Vec::new();
        for (mut from, to) in self.iter() {
            for (a, b) in other.iter() {
                if b <= from || a >= to {
                    continue;
                }
                if a > from {
                    out.push((from, a));
                }
                from = b;
            }
            if from < to {
                out.push((from, to));
            }
        }
        Spans(out)
    }
}

fn cross(a: Point, b: Point) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn dot(a: Point, b: Point) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

/// Los lados de `hull`: de qué vértice sale cada uno y cuánto avanza.
fn sides(hull: &[[f64; 2]]) -> impl Iterator<Item = (Point, Point)> + '_ {
    (0..hull.len()).map(|i| {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        ((a[0], a[1]), (b[0] - a[0], b[1] - a[1]))
    })
}

/// El punto de `p`–`q` a la parte `t` (de 0 a 1).
pub(super) fn along(p: Point, q: Point, t: f64) -> Point {
    // En los extremos, los suyos exactos.
    if t >= 1.0 {
        return q;
    }
    (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1))
}

/// La parte de `p`–`q`, de 0 a 1, dentro de `hull`.
fn inside(hull: &[[f64; 2]], p: Point, q: Point) -> Option<(f64, f64)> {
    let d = (q.0 - p.0, q.1 - p.1);
    let (mut from, mut to) = (0.0f64, 1.0f64);
    for (a, side) in sides(hull) {
        // A la izquierda del lado: `at + t · slope` ≥ 0.
        let (at, slope) = (cross(side, (p.0 - a.0, p.1 - a.1)), cross(side, d));
        if slope > 0.0 {
            from = from.max(-at / slope);
        } else if slope < 0.0 {
            to = to.min(-at / slope);
        } else if at < 0.0 {
            return None;
        }
    }
    (from <= to).then_some((from, to))
}

/// La parte de `p`–`q`, de 0 a 1, a no más de `reach` m de `hull`. Es una sola,
/// porque una convexa agrandada también es convexa: la unión de ella misma, de
/// una franja junto a cada lado y de un disco en cada vértice.
pub(super) fn within(hull: &[[f64; 2]], p: Point, q: Point, reach: f64) -> Option<(f64, f64)> {
    let d = (q.0 - p.0, q.1 - p.1);
    let long = dot(d, d);
    if long == 0.0 {
        return (distance(hull, p, q).0 <= reach).then_some((0.0, 1.0));
    }
    let mut found: Option<(f64, f64)> = None;
    let mut add = |from: f64, to: f64| {
        let (from, to) = (from.max(0.0), to.min(1.0));
        if from <= to {
            let (a, b) = found.unwrap_or((from, to));
            found = Some((a.min(from), b.max(to)));
        }
    };
    if let Some((from, to)) = inside(hull, p, q) {
        add(from, to);
    }
    if reach > 0.0 {
        for (a, side) in sides(hull) {
            let w = (p.0 - a.0, p.1 - a.1);
            // El disco del vértice: la cuerda de la recta de `p` a `q` en él.
            let off = cross(d, w);
            let half = reach * reach - off * off / long;
            if half >= 0.0 {
                let (middle, half) = (-dot(w, d) / long, (half / long).sqrt());
                add(middle - half, middle + half);
            }
            // La franja del lado, hacia afuera: su derecha.
            let length = side.0.hypot(side.1);
            if length == 0.0 {
                continue;
            }
            let along = (side.0 / length, side.1 / length);
            let (mut from, mut to) = (0.0f64, 1.0f64);
            let mut keep = |at: f64, slope: f64, limit: f64| {
                // 0 ≤ at + t · slope ≤ limit.
                if slope == 0.0 {
                    if at < 0.0 || at > limit {
                        to = f64::NEG_INFINITY;
                    }
                    return;
                }
                let (x, y) = (-at / slope, (limit - at) / slope);
                from = from.max(x.min(y));
                to = to.min(x.max(y));
            };
            keep(dot(w, along), dot(d, along), length);
            keep(cross(w, along), cross(d, along), reach);
            add(from, to);
        }
    }
    found
}

/// La distancia de `x` al segmento que sale de `a` y avanza `side`, y el punto de
/// él más cercano.
pub(super) fn to_side(x: Point, a: Point, side: Point) -> (f64, Point) {
    let long = dot(side, side);
    let w = (x.0 - a.0, x.1 - a.1);
    let t = if long > 0.0 {
        (dot(w, side) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let on = (a.0 + t * side.0, a.1 + t * side.1);
    ((x.0 - on.0).hypot(x.1 - on.1), on)
}

/// La distancia de `hull` a `p`–`q`, en qué parte de él (de 0 a 1) y en qué
/// punto de la convexa. Si se tocan, 0, en el medio de lo que comparten.
pub(super) fn distance(hull: &[[f64; 2]], p: Point, q: Point) -> (f64, f64, Point) {
    if hull.len() > 2 {
        if let Some((from, to)) = inside(hull, p, q) {
            let t = (from + to) / 2.0;
            return (0.0, t, along(p, q, t));
        }
    }
    let d = (q.0 - p.0, q.1 - p.1);
    let mut best = (f64::INFINITY, 0.0, p);
    let mut keep = |distance: f64, t: f64, on: Point| {
        if distance < best.0 {
            best = (distance, t, on);
        }
    };
    let long = dot(d, d);
    for (a, side) in sides(hull) {
        let (near, on) = to_side(p, a, side);
        keep(near, 0.0, on);
        if long > 0.0 {
            let (near, on) = to_side(q, a, side);
            keep(near, 1.0, on);
            let (near, on) = to_side(a, p, d);
            keep(near, dot((on.0 - p.0, on.1 - p.1), d) / long, a);
        }
    }
    best
}

/// A cuánto queda `x` de `hull`, por fuera, y hacia dónde (a un metro); y si le queda
/// frente a un lado, y no frente a un vértice. `None` si está dentro.
pub(super) fn beside(hull: &[[f64; 2]], x: Point) -> Option<(f64, Point, bool)> {
    let facing = sides(hull).find_map(|(a, side)| {
        let (w, length) = ((x.0 - a.0, x.1 - a.1), side.0.hypot(side.1));
        let out = (side.1 / length, -side.0 / length);
        let (off, along) = (dot(out, w), dot(side, w) / length);
        (off > 0.0 && (0.0..=length).contains(&along)).then_some((off, out, true))
    });
    facing.or_else(|| {
        let (off, _, on) = distance(hull, x, x);
        (off > 0.0).then(|| (off, ((x.0 - on.0) / off, (x.1 - on.1) / off), false))
    })
}

/// Cuánto entra `x` en `hull`: a cuánto queda de su lado más cercano. Negativo
/// si está afuera: lo que lo deja afuera el lado que más lo hace.
pub(super) fn depth(hull: &[[f64; 2]], x: Point) -> f64 {
    entered(hull, x).0
}

/// Hacia adentro de `hull` desde su lado más cercano a `x`, a un metro.
pub(super) fn inward(hull: &[[f64; 2]], x: Point) -> Point {
    entered(hull, x).1
}

/// `depth` e `inward`.
fn entered(hull: &[[f64; 2]], x: Point) -> (f64, Point) {
    let lengths = sides(hull).map(|(a, side)| (a, side, side.0.hypot(side.1)));
    lengths
        .filter(|&(_, _, length)| length > 0.0)
        .map(|(a, side, length)| {
            let left = (-side.1 / length, side.0 / length);
            (dot(left, (x.0 - a.0, x.1 - a.1)), left)
        })
        .fold(
            (f64::INFINITY, (0.0, 0.0)),
            |a, b| if b.0 < a.0 { b } else { a },
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];

    fn close(got: Option<(f64, f64)>, want: Option<(f64, f64)>) {
        match (got, want) {
            (Some(a), Some(b)) => assert!(
                (a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12,
                "{a:?} / {b:?}"
            ),
            (a, b) => assert_eq!(a, b),
        }
    }

    /// Un cuadrado de 2 m: lo que un segmento tiene dentro, a 0,5 m de un lado,
    /// a 0,5 m de una esquina (el disco) y a exactamente esa distancia.
    #[test]
    fn a_segment_is_within_reach_of_a_square_in_one_piece() {
        let at = |p, q, reach| within(&SQUARE, p, q, reach);
        close(at((-1.0, 1.0), (3.0, 1.0), 0.0), Some((0.25, 0.75)));
        close(at((-1.0, 1.0), (3.0, 1.0), 0.5), Some((0.125, 0.875)));
        close(at((-1.0, 2.3), (3.0, 2.3), 0.0), None);
        // A 0,3 m sobre el lado de arriba, el disco de 0,5 m asoma 0,4 m.
        close(at((-1.0, 2.3), (3.0, 2.3), 0.5), Some((0.15, 0.85)));
        close(at((-1.0, 2.5), (3.0, 2.5), 0.5), Some((0.25, 0.75)));
        close(at((-1.0, 2.5001), (3.0, 2.5001), 0.5), None);
        // Un segmento entero dentro, y un punto.
        close(at((0.5, 0.5), (1.5, 1.5), 0.0), Some((0.0, 1.0)));
        close(at((2.3, 2.4), (2.3, 2.4), 0.5), Some((0.0, 1.0)));
        close(at((2.3, 2.4), (2.3, 2.4), 0.499), None);
    }

    #[test]
    fn the_distance_and_the_depth_of_a_square() {
        assert_eq!(
            distance(&SQUARE, (5.0, 6.0), (6.0, 6.0)),
            (5.0, 0.0, (2.0, 2.0))
        );
        assert_eq!(
            distance(&SQUARE, (4.0, 2.0), (2.0, 4.0)),
            (f64::sqrt(2.0), 0.5, (2.0, 2.0))
        );
        // Un vértice de uno frente al medio de un lado del otro.
        assert_eq!(
            distance(&SQUARE, (3.0, 1.0), (5.0, 9.0)),
            (1.0, 0.0, (2.0, 1.0))
        );
        assert_eq!(distance(&SQUARE, (-1.0, 1.0), (3.0, 1.0)).0, 0.0);
        assert_eq!(beside(&SQUARE, (0.5, 5.0)), Some((3.0, (0.0, 1.0), true)));
        let corner = beside(&SQUARE, (5.0, 6.0));
        assert_eq!(corner, Some((5.0, (0.6, 0.8), false)));
        assert_eq!(beside(&SQUARE, (0.5, 1.0)), None);
        assert_eq!(depth(&SQUARE, (0.5, 1.0)), 0.5);
        assert_eq!(depth(&SQUARE, (2.5, 1.0)), -0.5);
        assert_eq!(inward(&SQUARE, (2.0, 1.0)), (-1.0, 0.0));
        assert_eq!(inward(&SQUARE, (0.7, 0.0)), (0.0, 1.0));
    }

    #[test]
    fn spans_join_and_leave_out() {
        let mut spans = Spans::default();
        for x in [(0.5, 0.6), (0.1, 0.2), (0.7, 0.9), (0.2, 0.3), (0.58, 0.71)] {
            spans.add(x);
        }
        assert_eq!(spans.0, [(0.1, 0.3), (0.5, 0.9)]);
        assert!(spans.covers((0.55, 0.85)) && !spans.covers((0.25, 0.55)));
        let mut out = Spans::default();
        out.add((0.2, 0.55));
        out.add((0.6, 0.65));
        assert_eq!(
            spans.without(&out).0,
            [(0.1, 0.2), (0.55, 0.6), (0.65, 0.9)]
        );
        assert_eq!(spans.without(&spans).0, []);
    }
}
