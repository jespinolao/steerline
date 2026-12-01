//! Superficies barridas a lo largo de la unidad: una sección transversal en
//! cada estación del contorno en planta y un color por celda. Así las
//! ventanas, puertas, pilares y franjas de pintura son parte de la misma
//! superficie (sin caras superpuestas que se disputen el mismo plano).

use super::{
    geom::{cross, mix, sub},
    Builder, Outline, Point3,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Bottom,
    Front,
    Rear,
}

/// Una celda de la superficie, para elegir su color.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    pub side: Side,
    /// Lados: el tramo de la sección del punto `edge` al siguiente. Tapas: el
    /// peldaño entre los puntos `edge` y `edge + 1` de ambos lados.
    pub edge: usize,
    /// Centro de la celda, en metros desde el frente de la unidad.
    pub x: f64,
    pub z: f64,
    /// Tapas: posición lateral, de -1 (derecha) a 1 (izquierda).
    pub u: f64,
}

impl Cell {
    /// Lado derecho del vehículo (el de las puertas de un bus).
    pub fn right(&self) -> bool {
        self.side == Side::Right
    }
}

/// Estaciones: las de los vértices del contorno (fijas, nunca se funden) y
/// los cortes de las piezas pintadas.
fn stations(outline: &Outline, breaks: &[f64]) -> Vec<(f64, bool)> {
    let mut hard: Vec<f64> = outline.points.iter().map(|p| p.0).collect();
    hard.sort_by(f64::total_cmp);
    hard.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let mut all: Vec<(f64, bool)> = hard.iter().map(|&x| (x, true)).collect();
    for &x in breaks {
        if x > outline.from + 1e-4
            && x < outline.to - 1e-4
            && all.iter().all(|&(s, _)| (s - x).abs() > 1e-4)
        {
            all.push((x, false));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

fn norm(a: Point3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub(super) fn area(q: &[Point3; 4]) -> f64 {
    0.5 * norm(cross(sub(q[2], q[0]), sub(q[3], q[1])))
}

/// `q` está sobre la recta de `p` a `r`.
fn collinear(p: Point3, q: Point3, r: Point3) -> bool {
    norm(cross(sub(q, p), sub(r, p))) <= 1e-9 * (norm(sub(r, p)) + 1e-9)
}

impl Builder {
    /// Barre `section(x)` por las estaciones del contorno. La sección da
    /// puntos `(t, z)` del lado izquierdo, de abajo hacia el centro del techo
    /// (el último con `t = 0`): `t` es la fracción del semiancho del contorno
    /// en esa estación, así que un punto con `t = 1` es el contorno mismo. El
    /// lado derecho es su reflejo. Las z no bajan de un punto al siguiente.
    /// `columns` (de -1 a 1) parte los peldaños de las tapas para pintar
    /// faros, parrillas y puertas.
    pub(super) fn loft(
        &mut self,
        outline: &Outline,
        breaks: &[f64],
        columns: &[f64],
        section: impl Fn(f64) -> Vec<(f64, f64)>,
        paint: impl Fn(&Cell) -> [u8; 3],
    ) {
        let stations = stations(outline, breaks);
        let rings: Vec<Vec<Point3>> = stations
            .iter()
            .map(|&(x, _)| {
                let (right, left) = outline.span_at(x);
                let s = section(x);
                // Anillo cerrado: L0..Ln-1 subiendo y Rn-1..R0 bajando.
                s.iter()
                    .map(|&(t, z)| [x, t * left, z])
                    .chain(s.iter().rev().map(|&(t, z)| [x, t * right, z]))
                    .collect()
            })
            .collect();
        let n = rings[0].len() / 2;
        let m = 2 * n;
        for e in 0..m {
            let (side, edge) = if e + 1 < n {
                (Side::Left, e)
            } else if e + 1 == n {
                // El tramo del techo une dos puntos con t = 0: no tiene área.
                (Side::Left, n - 1)
            } else if e + 1 < m {
                (Side::Right, m - 2 - e)
            } else {
                (Side::Bottom, 0)
            };
            let a = |k: usize| rings[k][e];
            let b = |k: usize| rings[k][(e + 1) % m];
            let colour = |k: usize| {
                let q = [a(k), b(k), b(k + 1), a(k + 1)];
                paint(&Cell {
                    side,
                    edge,
                    x: (stations[k].0 + stations[k + 1].0) * 0.5,
                    z: q.iter().map(|p| p[2]).sum::<f64>() / 4.0,
                    u: if side == Side::Right { -1.0 } else { 1.0 },
                })
            };
            let mut start = 0;
            let mut rgb = colour(0);
            for k in 1..stations.len() {
                let last = k + 1 == stations.len();
                let next = (!last).then(|| colour(k));
                let merge = next == Some(rgb)
                    && !stations[k].1
                    && collinear(a(start), a(k), a(k + 1))
                    && collinear(b(start), b(k), b(k + 1));
                if merge {
                    continue;
                }
                self.face(rgb, [a(start), b(start), b(k), a(k)]);
                if let Some(next) = next {
                    start = k;
                    rgb = next;
                }
            }
        }
        for (k, side) in [(0, Side::Front), (stations.len() - 1, Side::Rear)] {
            let ring = &rings[k];
            let left = |j: usize| ring[j];
            let right = |j: usize| ring[m - 1 - j];
            for j in 0..n - 1 {
                let at = |level: usize, u: f64| mix(right(level), left(level), (u + 1.0) * 0.5);
                let z = (left(j)[2] + left(j + 1)[2]) * 0.5;
                let colour = |c: usize| {
                    paint(&Cell {
                        side,
                        edge: j,
                        x: stations[k].0,
                        z,
                        u: (columns[c] + columns[c + 1]) * 0.5,
                    })
                };
                let mut start = 0;
                let mut rgb = colour(0);
                for c in 1..=columns.len() - 1 {
                    let next = (c + 1 < columns.len()).then(|| colour(c));
                    if next == Some(rgb) {
                        continue;
                    }
                    let (u0, u1) = (columns[start], columns[c]);
                    let quad = if side == Side::Front {
                        [at(j, u0), at(j + 1, u0), at(j + 1, u1), at(j, u1)]
                    } else {
                        [at(j, u0), at(j, u1), at(j + 1, u1), at(j + 1, u0)]
                    };
                    self.face(rgb, quad);
                    if let Some(next) = next {
                        start = c;
                        rgb = next;
                    }
                }
            }
        }
    }
}
