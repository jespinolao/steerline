//! Cascos de chapa de los vehículos pesados: cabinas, capós, literas,
//! parachoques, cajas, tolvas y estanques.
//!
//! Un casco se barre en altura. En cada nivel (z) su planta es un contorno
//! simétrico de cinco tramos: cara delantera, esquina delantera, costado,
//! esquina trasera y cara trasera. En el hombro esa planta es la del contorno
//! que sigue (pasa por cada punto de la planta del vehículo); en los demás
//! niveles los perfiles retiran las caras, angostan el costado y redondean el
//! borde del techo. Arriba lo cierra el techo, que baja en anillos hasta un
//! espinazo central, o queda abierto; abajo, si se pide, una tapa.
//!
//! Las regiones (vidrios con su burlete, puertas, parrillas, faros, huecos) se
//! recortan sobre esa misma superficie. Cada celda se parte por el contorno
//! de cada región, y el corte sigue los puntos del contorno que caen dentro
//! de la celda, no una cuerda entre sus bordes: las líneas son curvas parejas
//! con celdas grandes. Los cortes de una arista compartida salen iguales desde
//! las dos celdas (se buscan siempre en el mismo sentido), y la esquina de una
//! región que cae en el borde de la celda de al lado es también un punto de ella
//! (`stitch`): la malla no tiene uniones en T. Las aristas visibles son el
//! contorno del casco, los cambios de color, las costuras (hundidas 6 mm) y las
//! líneas pedidas.

use std::f64::consts::{FRAC_PI_2, PI};

use super::{
    curves::monotone,
    geom::{add, cross, dot, key, mix, newell, sub, weld, HashMap, HashSet},
    Builder, Edge, Face, Point3, CREASE_DEGREES,
};

pub(super) type P2 = [f64; 2];

/// Vista de una región.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    /// (|y|, z): la cara delantera y sus esquinas.
    Front,
    /// (x, z): las esquinas y los costados.
    Side,
    /// (|y|, z): la cara trasera y sus esquinas.
    Rear,
    /// (x, |y|): el techo.
    Top,
}

/// Lo que hace una región dentro de su contorno.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Effect {
    Paint([u8; 3]),
    Hole,
    Seam,
}

/// Región lista para recortar: un contorno cerrado en metros en su vista.
#[derive(Clone, Debug)]
pub(super) struct Field {
    pub effect: Effect,
    pub view: View,
    pub poly: Vec<P2>,
    /// Hundimiento (m) de lo que queda dentro (negativo: sobresale).
    pub sink: f64,
    /// Lado en que va: 0, los dos; 1, solo el izquierdo (y > 0); −1, solo
    /// el derecho (la puerta de una casa rodante).
    pub hand: f64,
    bbox: [f64; 4],
}

impl Field {
    pub fn new(effect: Effect, view: View, poly: Vec<P2>, sink: f64) -> Self {
        let bbox = poly.iter().fold(
            [
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].max(p[0]),
                    b[2].min(p[1]),
                    b[3].max(p[1]),
                ]
            },
        );
        Self {
            effect,
            view,
            poly,
            sink,
            hand: 0.0,
            bbox,
        }
    }

    pub fn bbox(&self) -> [f64; 4] {
        self.bbox
    }

    /// La región llega a la celda: se ve en su vista y su caja, con un metro
    /// de holgura, alcanza alguna esquina de la celda.
    fn reaches(&self, cell: &Cell) -> bool {
        if !cell.applies(self.view) {
            return false;
        }
        let b = self.bbox;
        cell.c.iter().any(|&p| {
            let q = view_of(self.view, p);
            q[0] >= b[0] - 1.0 && q[0] <= b[1] + 1.0 && q[1] >= b[2] - 1.0 && q[1] <= b[3] + 1.0
        })
    }

    /// El punto (en la vista) queda dentro del contorno.
    fn contains(&self, q: P2) -> bool {
        let b = self.bbox;
        if q[0] < b[0] || q[0] > b[1] || q[1] < b[2] || q[1] > b[3] {
            return false;
        }
        let n = self.poly.len();
        let mut inside = false;
        for i in 0..n {
            let a = self.poly[i];
            let c = self.poly[(i + 1) % n];
            if (a[1] > q[1]) != (c[1] > q[1]) {
                let x = a[0] + (q[1] - a[1]) * (c[0] - a[0]) / (c[1] - a[1]);
                if q[0] < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Posición (índice de tramo más fracción) del punto más cercano del
    /// contorno a `q`.
    fn locate(&self, q: P2) -> f64 {
        let n = self.poly.len();
        let mut best = (f64::INFINITY, 0.0);
        for i in 0..n {
            let a = self.poly[i];
            let c = self.poly[(i + 1) % n];
            let (ex, ey) = (c[0] - a[0], c[1] - a[1]);
            let len2 = ex * ex + ey * ey;
            let t = if len2 > 0.0 {
                (((q[0] - a[0]) * ex + (q[1] - a[1]) * ey) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = (q[0] - a[0] - ex * t).hypot(q[1] - a[1] - ey * t);
            if d < best.0 {
                best = (d, i as f64 + t);
            }
        }
        best.1
    }
}

/// Coordenadas de un punto del lado izquierdo en la vista.
fn view_of(view: View, p: Point3) -> P2 {
    match view {
        View::Front | View::Rear => [p[1].abs(), p[2]],
        View::Side => [p[0], p[2]],
        View::Top => [p[0], p[1].abs()],
    }
}

/// Rectángulo de esquinas redondeadas (radio `r`, m) como contorno cerrado:
/// cada esquina en tramos de no más de 1 cm y 15 grados.
pub(super) fn rounded_rect(a: [f64; 2], b: [f64; 2], r: f64) -> Vec<P2> {
    let r = r.min((a[1] - a[0]) * 0.5).min((b[1] - b[0]) * 0.5).max(0.0);
    if r <= 1e-9 {
        return vec![[a[0], b[0]], [a[1], b[0]], [a[1], b[1]], [a[0], b[1]]];
    }
    let steps = ((r * FRAC_PI_2 / 0.01).ceil() as usize).clamp(2, 6);
    let mut out = Vec::with_capacity(4 * (steps + 1));
    let corners = [
        ([a[1] - r, b[0] + r], -FRAC_PI_2),
        ([a[1] - r, b[1] - r], 0.0),
        ([a[0] + r, b[1] - r], FRAC_PI_2),
        ([a[0] + r, b[0] + r], PI),
    ];
    for (c, start) in corners {
        for k in 0..=steps {
            let t = start + FRAC_PI_2 * k as f64 / steps as f64;
            out.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
        }
    }
    out
}

/// El contorno desplazado `d` metros hacia fuera (por la normal media de
/// cada punto).
pub(super) fn grow(poly: &[P2], d: f64) -> Vec<P2> {
    let n = poly.len();
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum();
    let ccw = if area >= 0.0 { 1.0 } else { -1.0 };
    (0..n)
        .map(|i| {
            let (p, q, r) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
            let normal = |a: P2, b: P2| {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dy).max(1e-12);
                [dy / l * ccw, -dx / l * ccw]
            };
            let (n1, n2) = (normal(p, q), normal(q, r));
            let m = [n1[0] + n2[0], n1[1] + n2[1]];
            let l = m[0].hypot(m[1]).max(1e-12);
            // La normal media alarga el desplazamiento en una esquina viva.
            let cos = (m[0] * n1[0] + m[1] * n1[1]) / l;
            let k = d / cos.max(0.3);
            [q[0] + m[0] / l * k, q[1] + m[1] / l * k]
        })
        .collect()
}

/// La parte del contorno bajo la recta z = `top` (Sutherland-Hodgman).
pub(super) fn below(poly: &[P2], top: f64) -> Vec<P2> {
    let n = poly.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let (ia, ib) = (a[1] <= top, b[1] <= top);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let t = (top - a[1]) / (b[1] - a[1]);
            out.push([a[0] + (b[0] - a[0]) * t, top]);
        }
    }
    out
}

/// Esquina en planta del medio contorno izquierdo.
#[derive(Clone, Debug)]
enum Corner {
    /// Cuarto de elipse de centro `c` y semiejes `axes`, del ángulo `from`
    /// al `to`; `marks` son los ángulos de los puntos de la planta.
    Ellipse {
        c: P2,
        axes: P2,
        from: f64,
        to: f64,
        marks: Vec<f64>,
    },
    /// Polilínea por puntos de la planta.
    Poly(Vec<P2>),
}

impl Corner {
    fn point(&self, p: f64) -> P2 {
        match self {
            Corner::Ellipse {
                c, axes, from, to, ..
            } => {
                let a = from + (to - from) * p;
                [c[0] + axes[0] * a.cos(), c[1] + axes[1] * a.sin()]
            }
            Corner::Poly(points) => {
                let n = points.len();
                if n == 1 {
                    return points[0];
                }
                let s = p.clamp(0.0, 1.0) * (n - 1) as f64;
                let k = (s.floor() as usize).min(n - 2);
                let t = s - k as f64;
                // Catmull-Rom uniforme entre los puntos k y k + 1.
                let at = |i: isize| points[i.clamp(0, n as isize - 1) as usize];
                let (p0, p1, p2, p3) = (
                    at(k as isize - 1),
                    at(k as isize),
                    at(k as isize + 1),
                    at(k as isize + 2),
                );
                let (t2, t3) = (t * t, t * t * t);
                // Entre dos puntos muy juntos, con otro lejano al lado, la
                // curva retrocedería en x: sus tangentes se acortan (sin
                // cambiar de dirección) a tres veces el tramo.
                let step = p2[0] - p1[0];
                let (m1, m2) = (0.5 * (p2[0] - p0[0]), 0.5 * (p3[0] - p1[0]));
                let (a, b) = (m1 + m2 - 2.0 * step, 3.0 * step - 2.0 * m1 - m2);
                if a > 0.0 && b < 0.0 && -b < 3.0 * a && b * b > 3.0 * a * m1 {
                    let (k1, k2) = ((3.0 * step / m1).min(1.0), (3.0 * step / m2).min(1.0));
                    return std::array::from_fn(|i| {
                        let (m1, m2) = (0.5 * (p2[i] - p0[i]) * k1, 0.5 * (p3[i] - p1[i]) * k2);
                        p1[i]
                            + m1 * t
                            + (3.0 * (p2[i] - p1[i]) - 2.0 * m1 - m2) * t2
                            + (2.0 * (p1[i] - p2[i]) + m1 + m2) * t3
                    });
                }
                std::array::from_fn(|i| {
                    0.5 * (2.0 * p1[i]
                        + (p2[i] - p0[i]) * t
                        + (2.0 * p0[i] - 5.0 * p1[i] + 4.0 * p2[i] - p3[i]) * t2
                        + (3.0 * p1[i] - p0[i] - 3.0 * p2[i] + p3[i]) * t3)
                })
            }
        }
    }

    /// Parámetros de las columnas: los puntos de la planta y más, con
    /// pasos de no más de `step` radianes.
    fn columns(&self, step: f64) -> Vec<f64> {
        let mut out = vec![0.0, 0.5, 1.0];
        match self {
            Corner::Ellipse {
                from, to, marks, ..
            } => {
                let span = to - from;
                out.extend(marks.iter().map(|m| (m - from) / span));
                let count = (span.abs() / step).ceil().max(1.0) as usize;
                out.extend((1..count).map(|k| k as f64 / count as f64));
            }
            Corner::Poly(points) => {
                let n = points.len().max(2) - 1;
                for k in 0..=2 * n {
                    out.push(k as f64 / (2 * n) as f64);
                }
            }
        }
        out.retain(|p| (0.0..=1.0).contains(p));
        sorted(out, 1e-6)
    }
}

fn sorted(mut v: Vec<f64>, tolerance: f64) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < tolerance);
    v
}

/// Una esquina por sus puntos de la planta: cuarto de elipse si todos caen
/// en el de centro (`c`) y semiejes (`axes`) que unen sus extremos.
fn corner_of(points: &[P2], front: bool) -> Option<Corner> {
    if points.len() < 2 {
        return None;
    }
    let (first, last) = (points[0], points[points.len() - 1]);
    let (c, axes, from, to) = if front {
        (
            [last[0], first[1]],
            [last[0] - first[0], last[1] - first[1]],
            PI,
            FRAC_PI_2,
        )
    } else {
        (
            [first[0], last[1]],
            [last[0] - first[0], first[1] - last[1]],
            FRAC_PI_2,
            0.0,
        )
    };
    if points.len() >= 3 && axes[0] > 1e-6 && axes[1] > 1e-6 {
        let on = points.iter().all(|p| {
            let (u, v) = ((p[0] - c[0]) / axes[0], (p[1] - c[1]) / axes[1]);
            (u * u + v * v - 1.0).abs() < 1e-6
        });
        if on {
            let marks = points
                .iter()
                .map(|p| ((p[1] - c[1]) / axes[1]).atan2((p[0] - c[0]) / axes[0]))
                .collect();
            return Some(Corner::Ellipse {
                c,
                axes,
                from,
                to,
                marks,
            });
        }
    }
    Some(Corner::Poly(points.to_vec()))
}

/// Medio contorno en planta (lado izquierdo) en el hombro.
#[derive(Clone, Debug)]
pub(super) struct Half {
    /// Cara delantera: x y semiancho.
    x0: f64,
    y0: f64,
    front: Option<Corner>,
    /// Costado recto: de xs0 a xs1, con semiancho `w`.
    xs0: f64,
    xs1: f64,
    w: f64,
    rear: Option<Corner>,
    /// Cara trasera: x y semiancho.
    x1: f64,
    y1: f64,
}

impl Half {
    /// Desde el flanco izquierdo de un contorno de la planta: sus puntos con
    /// y > 0, de adelante hacia atrás (la cara delantera va de su primer
    /// punto al eje, la trasera de su último punto al eje).
    pub fn from_flank(flank: &[P2]) -> Option<Self> {
        if flank.len() < 2 {
            return None;
        }
        let w = flank.iter().map(|p| p[1]).fold(0.0, f64::max);
        let i0 = flank.iter().position(|p| p[1] >= w - 1e-9)?;
        let i1 = flank.iter().rposition(|p| p[1] >= w - 1e-9)?;
        let front = (i0 > 0).then(|| corner_of(&flank[..=i0], true)).flatten();
        let rear = (i1 + 1 < flank.len())
            .then(|| corner_of(&flank[i1..], false))
            .flatten();
        let (first, last) = (flank[0], flank[flank.len() - 1]);
        Some(Self {
            x0: first[0],
            y0: first[1],
            front,
            xs0: flank[i0][0],
            xs1: flank[i1][0],
            w,
            rear,
            x1: last[0],
            y1: last[1],
        })
    }

    /// Rectángulo propio de `x` y semiancho `w`, con esquinas de radios
    /// `corners` (delante y detrás).
    pub fn rect(x: [f64; 2], w: f64, corners: [f64; 2]) -> Self {
        let length = x[1] - x[0];
        let rf = corners[0].clamp(0.0, w.min(length * 0.5));
        let rr = corners[1].clamp(0.0, w.min(length * 0.5));
        let circle = |c: P2, r: f64, from: f64, to: f64| Corner::Ellipse {
            c,
            axes: [r, r],
            from,
            to,
            marks: Vec::new(),
        };
        Self {
            x0: x[0],
            y0: w - rf,
            front: (rf > 1e-6).then(|| circle([x[0] + rf, w - rf], rf, PI, FRAC_PI_2)),
            xs0: x[0] + rf,
            xs1: x[1] - rr,
            w,
            rear: (rr > 1e-6).then(|| circle([x[1] - rr, w - rr], rr, FRAC_PI_2, 0.0)),
            x1: x[1],
            y1: w - rr,
        }
    }

    /// Recorta el contorno al tramo `[from, to]` en x: la cara delantera
    /// pasa a `from` y la trasera a `to`. Un extremo cortado en el costado
    /// recto toma una esquina redonda de radio `corners[0]` delante o
    /// `corners[1]` detrás (m). `None` si el tramo cae fuera del contorno, como
    /// puede en un vehículo guardado, que conserva el id de la biblioteca con
    /// otras medidas que las de su ficha.
    pub fn clip_rounded(&self, from: f64, to: f64, corners: [f64; 2]) -> Option<Self> {
        if from >= self.x1 || to <= self.x0 {
            return None;
        }
        let mut out = self.clone();
        // Un corte a menos de 1 mm de un extremo (una fracción redondeada en
        // la ficha) no lo mueve: el punto de la planta queda.
        if from > self.x0 + 0.001 {
            out.cut_front(from)?;
            let r = corners[0].min(out.w * 0.9).min((out.xs1 - out.xs0) * 0.45);
            if out.front.is_none() && r > 1e-6 && out.xs1 > out.xs0 {
                out.y0 = out.w - r;
                out.xs0 = from + r;
                out.front = Some(Corner::Ellipse {
                    c: [from + r, out.w - r],
                    axes: [r, r],
                    from: PI,
                    to: FRAC_PI_2,
                    marks: Vec::new(),
                });
            }
        }
        if to < self.x1 - 0.001 {
            out.cut_rear(to)?;
            let r = corners[1].min(out.w * 0.9).min((out.xs1 - out.xs0) * 0.45);
            if out.rear.is_none() && r > 1e-6 && out.xs1 > out.xs0 {
                out.y1 = out.w - r;
                out.xs1 = to - r;
                out.rear = Some(Corner::Ellipse {
                    c: [to - r, out.w - r],
                    axes: [r, r],
                    from: FRAC_PI_2,
                    to: 0.0,
                    marks: Vec::new(),
                });
            }
        }
        Some(out)
    }

    /// Semiancho del contorno en `x` y el parámetro de esquina, si cae en
    /// ella.
    fn find(corner: &Corner, x: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        let up = corner.point(1.0)[0] >= corner.point(0.0)[0];
        for _ in 0..60 {
            let mid = (lo + hi) * 0.5;
            if (corner.point(mid)[0] < x) == up {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) * 0.5
    }

    /// La cara delantera pasa a `from`. `None` si queda detrás de un contorno
    /// sin esquina trasera.
    fn cut_front(&mut self, from: f64) -> Option<()> {
        if let Some(corner) = self.front.clone() {
            if from < self.xs0 {
                let p = Self::find(&corner, from);
                let q = corner.point(p);
                self.x0 = from;
                self.y0 = q[1];
                self.front = Some(sub_corner(&corner, p, 1.0));
                return Some(());
            }
        }
        if from <= self.xs1 {
            self.x0 = from;
            self.y0 = self.w;
            self.front = None;
            self.xs0 = from;
            return Some(());
        }
        // En la esquina trasera.
        let corner = self.rear.clone()?;
        let p = Self::find(&corner, from);
        let q = corner.point(p);
        self.x0 = from;
        self.y0 = q[1];
        self.w = q[1];
        self.front = None;
        self.xs0 = from;
        self.xs1 = from;
        self.rear = Some(sub_corner(&corner, p, 1.0));
        Some(())
    }

    /// La cara trasera pasa a `to`. `None` si queda delante de un contorno sin
    /// esquina delantera.
    fn cut_rear(&mut self, to: f64) -> Option<()> {
        if let Some(corner) = self.rear.clone() {
            if to > self.xs1 {
                let p = Self::find(&corner, to);
                let q = corner.point(p);
                self.x1 = to;
                self.y1 = q[1];
                self.rear = Some(sub_corner(&corner, 0.0, p));
                return Some(());
            }
        }
        if to >= self.xs0 {
            self.x1 = to;
            self.y1 = self.w;
            self.rear = None;
            self.xs1 = to;
            return Some(());
        }
        // En la esquina delantera.
        let corner = self.front.clone()?;
        let p = Self::find(&corner, to);
        let q = corner.point(p);
        self.x1 = to;
        self.y1 = q[1];
        self.w = q[1];
        self.rear = None;
        self.xs0 = to;
        self.xs1 = to;
        self.front = Some(sub_corner(&corner, 0.0, p));
        Some(())
    }
}

/// La parte `[a, b]` de una esquina.
fn sub_corner(corner: &Corner, a: f64, b: f64) -> Corner {
    match corner {
        Corner::Ellipse {
            c,
            axes,
            from,
            to,
            marks,
        } => {
            let (f, t) = (from + (to - from) * a, from + (to - from) * b);
            let (lo, hi) = (f.min(t), f.max(t));
            Corner::Ellipse {
                c: *c,
                axes: *axes,
                from: f,
                to: t,
                marks: marks
                    .iter()
                    .copied()
                    .filter(|m| *m > lo + 1e-9 && *m < hi - 1e-9)
                    .collect(),
            }
        }
        Corner::Poly(points) => {
            let n = points.len() - 1;
            let mut out = vec![corner.point(a)];
            for (k, p) in points.iter().enumerate() {
                let s = k as f64 / n as f64;
                if s > a + 1e-9 && s < b - 1e-9 {
                    out.push(*p);
                }
            }
            out.push(corner.point(b));
            Corner::Poly(out)
        }
    }
}

/// Tramo del contorno: el parámetro global `a` va de 0 a 5 por la cara
/// delantera, la esquina delantera, el costado, la esquina trasera y la cara
/// trasera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Front,
    FrontCorner,
    Side,
    RearCorner,
    Rear,
}

fn zone_of(a: f64) -> Zone {
    if a < 1.0 {
        Zone::Front
    } else if a < 2.0 {
        Zone::FrontCorner
    } else if a < 3.0 {
        Zone::Side
    } else if a < 4.0 {
        Zone::RearCorner
    } else {
        Zone::Rear
    }
}

/// Casco listo para construir (todo en metros, en el croquis de la unidad).
#[derive(Clone, Debug)]
pub(super) struct Hull {
    pub half: Half,
    pub z: [f64; 2],
    pub shoulder: f64,
    /// Perfiles `[z, valor]`: retiro delantero y trasero (m) y semiancho
    /// (fracción).
    pub front: Vec<P2>,
    pub rear: Vec<P2>,
    pub width: Vec<P2>,
    /// Radios del borde del techo (delante, costados, detrás) y de la base.
    pub round: [f64; 3],
    pub round_bottom: f64,
    pub crown: f64,
    pub open: bool,
    pub floor: bool,
    pub edges: bool,
    /// Líneas horizontales (z, m).
    pub lines: Vec<f64>,
    pub paint: [u8; 3],
    /// Color del burlete de los vidrios y de los forros de los pasos.
    pub trim: [u8; 3],
    pub fields: Vec<Field>,
    /// Pasos de rueda: (centro en x, radio del neumático, radio del paso,
    /// cara interior del neumático en y).
    pub arches: Vec<(f64, f64, f64, f64)>,
    /// Paso máximo (m) entre columnas y entre niveles.
    pub spacing: f64,
    /// Paso máximo (radianes) en las esquinas.
    pub corner_step: f64,
    /// Desplazamiento lateral (m) del casco entero: uno fuera del eje.
    pub offset: f64,
    /// Costuras verticales en los costados (x, m): los paneles de una caja.
    pub seams: Vec<f64>,
    /// Las esquinas ceden en los niveles donde no caben (`squeezed`).
    pub yields: bool,
}

/// Holgura (m) bajo la que un punto de un nivel está en su lugar.
const SLACK: f64 = 1e-6;
/// Largo (m) de la cumbre de un casco cuyas caras se encuentran.
const RIDGE: f64 = 0.002;

impl Hull {
    pub fn new(half: Half, z: [f64; 2], paint: [u8; 3], trim: [u8; 3]) -> Self {
        Self {
            half,
            z,
            shoulder: z[0],
            front: Vec::new(),
            rear: Vec::new(),
            width: Vec::new(),
            round: [0.0; 3],
            round_bottom: 0.0,
            crown: 0.0,
            open: false,
            floor: false,
            edges: true,
            lines: Vec::new(),
            paint,
            trim,
            fields: Vec::new(),
            arches: Vec::new(),
            spacing: 0.5,
            corner_step: 15f64.to_radians(),
            offset: 0.0,
            seams: Vec::new(),
            yields: false,
        }
    }

    /// Cumbre de las paredes: donde empieza el techo (bajo el bombeo).
    fn wall_top(&self) -> f64 {
        self.z[1] - self.crown
    }

    fn profile(points: &[P2], z: f64, default: f64) -> f64 {
        if points.is_empty() {
            default
        } else {
            monotone(points, z)
        }
    }

    /// Hundimiento del borde redondeado de radio `r` a la altura `z`.
    fn inset(&self, r: f64, z: f64) -> f64 {
        let mut i = 0.0;
        let top = self.wall_top();
        if r > 1e-9 && z > top - r {
            let d = (z - (top - r)).min(r);
            i += r - (r * r - d * d).max(0.0).sqrt();
        }
        let rb = self.round_bottom;
        if rb > 1e-9 && z < self.z[0] + rb {
            let d = (self.z[0] + rb - z).min(rb);
            i += rb - (rb * rb - d * d).max(0.0).sqrt();
        }
        i
    }

    /// El punto del costado del casco a la altura `z` que queda más cerca de
    /// `x`: su x y su semiancho.
    fn flank(&self, x: f64, z: f64) -> P2 {
        let cols: Vec<f64> = (0..=100).map(|k| k as f64 * 0.05).collect();
        let ring = self.ring(&cols, z);
        let xs = ring.iter().map(|p| p[0]);
        let from = xs.clone().fold(f64::INFINITY, f64::min);
        let x = x.max(from).min(xs.fold(from, f64::max));
        let side = ring
            .windows(2)
            .filter(|w| (w[0][0]..=w[1][0]).contains(&x))
            .map(|w| {
                let t = (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-12);
                w[0][1] + (w[1][1] - w[0][1]) * t.min(1.0)
            })
            .fold(0.0, f64::max);
        [x, side]
    }

    /// Punto del casco en el parámetro `a` y la altura `z` (lado izquierdo).
    /// Los retiros desplazan las caras y sus esquinas; el borde redondeado
    /// del techo (y de la base) mete cada cara hacia dentro, y una esquina se
    /// achica en sus dos sentidos (el contorno interior de un rectángulo
    /// redondeado). Lo que aun así no cabe en el nivel lo termina `ring`.
    fn at(&self, a: f64, z: f64) -> Point3 {
        let h = &self.half;
        let df = Self::profile(&self.front, z, 0.0).max(0.0);
        let dr = Self::profile(&self.rear, z, 0.0).max(0.0);
        let s = Self::profile(&self.width, z, 1.0).clamp(0.0, 1.0);
        let [rf, rs, rr] = self.round;
        let (i_f, i_s, i_r) = (self.inset(rf, z), self.inset(rs, z), self.inset(rr, z));
        if let Some([x, y]) = self.squeezed(a, [df, dr, s], [i_f, i_s, i_r]) {
            return [x, y, z];
        }
        let p = match zone_of(a) {
            Zone::Front => [h.x0 + df + i_f, a * h.y0 * s],
            Zone::FrontCorner => match &h.front {
                Some(Corner::Ellipse {
                    c, axes, from, to, ..
                }) => {
                    let t = from + (to - from) * (a - 1.0);
                    let (ax, ay) = ((axes[0] - i_f).max(0.002), (axes[1] * s - i_s).max(0.002));
                    [c[0] + df + ax * t.cos(), c[1] * s + ay * t.sin()]
                }
                Some(corner) => {
                    let q = self.drawn_in(corner.point(a - 1.0), [h.x0, h.y0], h.xs0, [i_f, i_s]);
                    [q[0] + df, q[1] * s - q[2]]
                }
                None => [h.xs0 + df, h.w * s - i_s],
            },
            Zone::Side => {
                let t = a - 2.0;
                [h.xs0 + df + (h.xs1 - dr - h.xs0 - df) * t, h.w * s - i_s]
            }
            Zone::RearCorner => match &h.rear {
                Some(Corner::Ellipse {
                    c, axes, from, to, ..
                }) => {
                    let t = from + (to - from) * (a - 3.0);
                    let (ax, ay) = ((axes[0] - i_r).max(0.002), (axes[1] * s - i_s).max(0.002));
                    [c[0] - dr + ax * t.cos(), c[1] * s + ay * t.sin()]
                }
                Some(corner) => {
                    let q = self.drawn_in(corner.point(a - 3.0), [h.x1, h.y1], h.xs1, [-i_r, i_s]);
                    [q[0] - dr, q[1] * s - q[2]]
                }
                None => [h.xs1 - dr, h.w * s - i_s],
            },
            Zone::Rear => [h.x1 - dr - i_r, (5.0 - a).max(0.0) * h.y1 * s],
        };
        [p[0], p[1].max(0.0), z]
    }

    /// Punto de un nivel que se cruzaría consigo mismo: sus caras dejan menos
    /// largo que sus esquinas (la punta de un deflector), o el borde del techo
    /// se redondea en un extremo sin esquina. Cada una pide su radio o, si es
    /// mayor, ese redondeo, y las dos se acortan en x por igual hasta caber.
    /// `None` si caben o si el casco no cede: el nivel lo termina `ring`.
    fn squeezed(&self, a: f64, [df, dr, s]: [f64; 3], [i_f, i_s, i_r]: [f64; 3]) -> Option<P2> {
        let h = &self.half;
        let (front, rear) = (h.x0 + df, h.x1 - dr);
        let (rf, rr) = (h.xs0 - h.x0, h.x1 - h.xs1);
        let bare = |r: f64, i: f64| r < 1e-6 && i.min(i_s) > 1e-9;
        let fits = rf + rr <= rear - front + 1e-9 && !bare(rf, i_f) && !bare(rr, i_r);
        if !self.yields || fits {
            return None;
        }
        let (rf, rr) = (rf.max(i_f), rr.max(i_r));
        let k = ((rear - front) / (rf + rr)).clamp(0.0, 1.0);
        let (x0, x1) = (front + i_f * k, rear - i_r * k);
        // Donde se tocan, un mismo punto: la malla queda unida.
        let xs0 = front + rf * k;
        let xs1 = if k < 1.0 { xs0 } else { rear - rr };
        let w = h.w * s - i_s;
        let (y0, y1) = ((h.y0 * s).min(w), (h.y1 * s).min(w));
        let corner = |x: f64, y: f64, side: f64, t: f64| {
            let (sin, cos) = (t * FRAC_PI_2).sin_cos();
            [side + (x - side) * cos, w - (w - y) * (1.0 - sin)]
        };
        Some(match zone_of(a) {
            Zone::Front => [x0, a * y0],
            Zone::FrontCorner => corner(x0, y0, xs0, a - 1.0),
            Zone::Side => [xs0 + (xs1 - xs0) * (a - 2.0), w],
            Zone::RearCorner => corner(x1, y1, xs1, 4.0 - a),
            Zone::Rear => [x1, (5.0 - a).max(0.0) * y1],
        })
    }

    /// Punto `q` de una esquina por puntos con el borde redondeado, que la
    /// mete `inset` (en x y en y). Se achica en sus dos sentidos, como una de
    /// elipse: todo en x donde nace, en su cara (`face`), y todo en y donde
    /// llega al costado (en `side`). Correrla por su normal la plegaría donde
    /// se curva más que el borde. Devuelve su x, su semiancho y cuánto se mete.
    fn drawn_in(&self, q: P2, face: P2, side: f64, inset: P2) -> [f64; 3] {
        let along = |v: f64, from: f64, to: f64| {
            if (to - from).abs() > 1e-9 {
                ((v - from) / (to - from)).clamp(0.0, 1.0)
            } else {
                1.0
            }
        };
        [
            q[0] + inset[0] * (1.0 - along(q[0], face[0], side)),
            q[1],
            inset[1] * along(q[1], face[1], self.half.w),
        ]
    }

    /// Niveles de las paredes, de la base a la cumbre de las paredes.
    fn levels(&self) -> Vec<f64> {
        let (z0, z1) = (self.z[0], self.wall_top());
        let shoulder = self.shoulder.clamp(z0, z1);
        let hard = [z0, z1, shoulder];
        let mut zs: Vec<f64> = hard.to_vec();
        for curve in [&self.front, &self.rear, &self.width] {
            zs.extend(curve.iter().map(|q| q[0]));
        }
        zs.extend(&self.lines);
        for &z in &self.lines {
            zs.extend([z - GROOVE_STRIP, z + GROOVE_STRIP]);
        }
        for r in self.round.iter().copied() {
            if r > 1e-9 {
                for k in 0..=4 {
                    let t = FRAC_PI_2 * k as f64 / 4.0;
                    zs.push(z1 - r * (1.0 - t.sin()));
                }
            }
        }
        let rb = self.round_bottom;
        if rb > 1e-9 {
            for k in 0..=4 {
                let t = FRAC_PI_2 * k as f64 / 4.0;
                zs.push(z0 + rb * (1.0 - t.sin()));
            }
        }
        zs.retain(|z| (z0..=z1).contains(z));
        // Niveles a menos de 8 mm se funden; los extremos y el hombro quedan.
        zs.sort_by(f64::total_cmp);
        let mut kept: Vec<f64> = Vec::new();
        for z in zs {
            let is_hard = hard.contains(&z);
            match kept.last() {
                Some(&last) if z - last < 0.008 => {
                    if is_hard && !hard.contains(&last) {
                        kept.pop();
                        kept.push(z);
                    }
                }
                _ => kept.push(z),
            }
        }
        let mut zs = kept;
        // Relleno parejo.
        let mut filled = vec![zs[0]];
        for w in zs.windows(2) {
            let steps = ((w[1] - w[0]) / self.spacing).ceil().max(1.0) as usize;
            for k in 1..steps {
                filled.push(w[0] + (w[1] - w[0]) * k as f64 / steps as f64);
            }
            filled.push(w[1]);
        }
        zs = filled;
        // Cada región necesita un nodo de la malla dentro (si no, una arista
        // con sus dos puntas fuera no la ve): un nivel por su medio si
        // ninguno cae en su alto.
        let mut extra: Vec<f64> = Vec::new();
        for f in self.fields.iter().filter(|f| f.view != View::Top) {
            let (lo, hi) = (f.bbox[2].max(z0), f.bbox[3].min(z1));
            if hi > lo && !zs.iter().any(|&z| z > lo && z < hi) {
                extra.push((lo + hi) * 0.5);
            }
        }
        if !extra.is_empty() {
            zs.extend(extra);
            zs.sort_by(f64::total_cmp);
            zs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        }
        // Más niveles donde la forma se curva entre dos de ellos.
        let probes = [0.0, 0.5, 1.5, 2.5, 3.5, 4.0];
        for _ in 0..4 {
            let mut refined = vec![zs[0]];
            for w in zs.windows(2) {
                let (a, b) = (w[0], w[1]);
                let m = (a + b) * 0.5;
                let off = probes
                    .iter()
                    .map(|&p| {
                        let (pa, pb, pm) = (self.at(p, a), self.at(p, b), self.at(p, m));
                        (0..2)
                            .map(|i| (pm[i] - (pa[i] + pb[i]) * 0.5).abs())
                            .fold(0.0, f64::max)
                    })
                    .fold(0.0, f64::max);
                if off > 0.003 && b - a > 0.012 {
                    refined.push(m);
                }
                refined.push(b);
            }
            if refined.len() == zs.len() {
                break;
            }
            zs = refined;
        }
        // Donde la cara delantera alcanza a la trasera (un capó que muere al
        // pie del parabrisas), la pieza termina, con una cumbre de `RIDGE`.
        let ends = |z: f64| self.at(5.0, z)[0] - self.at(0.0, z)[0] < RIDGE;
        if let Some(k) = zs.iter().position(|&z| ends(z)).filter(|&k| k > 0) {
            let (mut lo, mut hi) = (zs[k - 1], zs[k]);
            for _ in 0..40 {
                let mid = (lo + hi) * 0.5;
                if ends(mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            zs.truncate(k);
            zs.push(lo);
        }
        zs
    }

    /// Columnas (parámetro global `a`) de medio contorno y cuáles son fijas
    /// (bordes de los tramos, puntos de la planta y líneas de las esquinas).
    fn columns(&self) -> Vec<f64> {
        let h = &self.half;
        let mut hard: Vec<f64> = vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
        let mut soft: Vec<f64> = Vec::new();
        let fill = |from: f64, to: f64, length: f64, cols: &mut Vec<f64>| {
            let steps = (length / self.spacing).ceil().max(1.0) as usize;
            for k in 1..steps {
                cols.push(from + (to - from) * k as f64 / steps as f64);
            }
        };
        fill(0.0, 1.0, h.y0, &mut soft);
        fill(2.0, 3.0, h.xs1 - h.xs0, &mut soft);
        fill(4.0, 5.0, h.y1, &mut soft);
        for (corner, base) in [(&h.front, 1.0), (&h.rear, 3.0)] {
            if let Some(c) = corner {
                hard.push(base + 0.5);
                if let Corner::Ellipse {
                    from, to, marks, ..
                } = c
                {
                    hard.extend(marks.iter().map(|m| base + (m - from) / (to - from)));
                } else if let Corner::Poly(points) = c {
                    let n = points.len().max(2) - 1;
                    hard.extend((0..=n).map(|k| base + k as f64 / n as f64));
                }
                soft.extend(c.columns(self.corner_step).iter().map(|p| base + p));
            }
        }
        hard.extend(self.seam_columns());
        let strips: Vec<f64> = self
            .seams
            .iter()
            .flat_map(|&x| [x - GROOVE_STRIP, x + GROOVE_STRIP])
            .collect();
        hard.extend(self.side_columns(&strips));
        hard.retain(|a| (0.0..=5.0).contains(a));
        soft.retain(|a| (0.0..=5.0).contains(a));
        let hard = sorted(hard, 1e-12);
        let mut all: Vec<(f64, bool)> = hard
            .iter()
            .map(|&a| (a, true))
            .chain(soft.into_iter().map(|a| (a, false)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Una columna libre a menos de 1 cm de otra se omite.
        let at = |a: f64| self.at(a, self.shoulder);
        let near = |a: f64, b: f64| {
            let (p, q) = (at(a), at(b));
            (p[0] - q[0]).hypot(p[1] - q[1]) < 0.01
        };
        let mut kept: Vec<f64> = Vec::new();
        for (a, fixed) in all {
            if kept.last().is_some_and(|&last| (last - a).abs() < 1e-12) {
                continue;
            }
            if !fixed {
                let close_before = kept.last().is_some_and(|&last| near(last, a));
                let close_after = hard.iter().find(|&&b| b > a).is_some_and(|&b| near(a, b));
                if close_before || close_after {
                    continue;
                }
            }
            kept.push(a);
        }
        // Cada región necesita una columna dentro de su ancho (en la cara,
        // |y|; en el costado, x): si ninguna cae en él, una por su medio.
        let mut extra: Vec<f64> = Vec::new();
        for f in &self.fields {
            let (lo, hi) = (f.bbox[0].max(0.0), f.bbox[1]);
            let mid = (lo + hi) * 0.5;
            // El tramo de la vista y la columna de su medio.
            let (zone, at_mid): ([f64; 2], Option<f64>) = match f.view {
                View::Front => ([0.0, 1.0], (h.y0 > 1e-9 && mid < h.y0).then(|| mid / h.y0)),
                View::Rear => (
                    [4.0, 5.0],
                    (h.y1 > 1e-9 && mid < h.y1).then(|| 5.0 - mid / h.y1),
                ),
                View::Side => (
                    [2.0, 3.0],
                    (h.xs1 - h.xs0 > 1e-9 && mid > h.xs0 && mid < h.xs1)
                        .then(|| 2.0 + (mid - h.xs0) / (h.xs1 - h.xs0)),
                ),
                View::Top => continue,
            };
            let coordinate = |a: f64| {
                let p = self.at(a, self.shoulder);
                if f.view == View::Side {
                    p[0]
                } else {
                    p[1]
                }
            };
            let covered = kept.iter().any(|&a| {
                (zone[0]..=zone[1]).contains(&a) && coordinate(a) > lo && coordinate(a) < hi
            });
            if !covered {
                extra.extend(at_mid);
            }
        }
        if !extra.is_empty() {
            kept.extend(extra);
            kept.sort_by(f64::total_cmp);
            kept.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        }
        kept
    }

    /// Columnas de las costuras verticales (en el costado recto).
    fn seam_columns(&self) -> Vec<f64> {
        self.side_columns(&self.seams)
    }

    /// Columnas del costado recto en estas x.
    fn side_columns(&self, xs: &[f64]) -> Vec<f64> {
        let h = &self.half;
        xs.iter()
            .filter(|&&x| h.xs1 - h.xs0 > 1e-9 && x > h.xs0 + 1e-6 && x < h.xs1 - 1e-6)
            .map(|&x| 2.0 + (x - h.xs0) / (h.xs1 - h.xs0))
            .collect()
    }

    /// Los puntos del nivel `z` en las columnas `cols`, de la cara delantera a
    /// la trasera. El contorno siempre avanza y no sale de sus caras ni de su
    /// costado: una esquina que pasa de la cara de enfrente (la de un capó
    /// contra la cabina), que el redondeo del borde se come entera o que
    /// encuentra a la otra termina en ese encuentro. Lo que sobra de ella va
    /// al mismo punto: la malla sigue unida. Un nivel en su lugar no cambia.
    fn ring(&self, cols: &[f64], z: f64) -> Vec<Point3> {
        let raw: Vec<Point3> = cols.iter().map(|&a| self.at(a, z)).collect();
        let [c0, s0, s1, c1] = [1.0, 2.0, 3.0, 4.0].map(|a| cols.partition_point(|&c| c < a));
        let (x0, x1) = (raw[0][0], raw[raw.len() - 1][0]);
        // Lo más ancho es el costado, salvo en un contorno por puntos, que
        // puede angostarse hacia su corte.
        let by_points = |c: &Option<Corner>| matches!(c, Some(Corner::Poly(_)));
        let w = if by_points(&self.half.front) || by_points(&self.half.rear) {
            raw[c0..=s1].iter().map(|p| p[1]).fold(0.0, f64::max)
        } else {
            raw[s0][1]
        };
        let over = raw[s0][0] > raw[s1][0] + SLACK;
        let within = |p: &Point3| p[0] >= x0 - SLACK && p[0] <= x1 + SLACK;
        if !over && raw[c0..c1].iter().all(within) && raw.iter().all(|p| p[1] <= w + SLACK) {
            return raw;
        }
        // Semiancho del tramo `a`–`b` en `x`, y hasta dónde llega el nivel:
        // el costado o, si las esquinas se pasan una a otra, la trasera.
        let cross = |a: Point3, b: Point3, x: f64| {
            if b[0] - a[0] > 1e-12 {
                a[1] + (b[1] - a[1]) * ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0)
            } else {
                b[1]
            }
        };
        let limit = |x: f64| {
            let tail = raw[s1..=c1].windows(2).find(|q| x <= q[1][0]);
            match tail {
                Some(q) if over && x >= q[0][0] => cross(q[0], q[1], x).min(w),
                _ => w,
            }
        };
        // Donde el contorno deja la cara delantera, si alguna columna sale por
        // delante de ella, y donde llega a la trasera.
        let ahead = (c0..s1).rev().find(|&k| raw[k][0] < x0 - SLACK);
        let start = ahead.map(|k| [x0, cross(raw[k], raw[k + 1], x0).min(limit(x0)), z]);
        let mut end: Option<Point3> = None;
        let mut ring = raw.clone();
        for k in c0..c1 {
            let p = raw[k];
            if end.is_none() && p[0] >= x1 - SLACK && ahead.is_none_or(|a| k > a) {
                let y = if k > c0 {
                    cross(raw[k - 1], p, x1)
                } else {
                    p[1]
                };
                end = Some([x1, y.min(limit(x1)), z]);
            }
            ring[k] = match (start, end) {
                (Some(e), _) if ahead >= Some(k) || p[0] <= x0 + SLACK => e,
                (_, Some(e)) => e,
                _ if k > c0 && p[0] < ring[k - 1][0] => ring[k - 1],
                _ => [p[0], p[1].min(limit(p[0])), z],
            };
        }
        // Las caras, hasta donde el contorno las deja y las alcanza.
        for (faces, edge) in [(0..c0, start), (c1..raw.len(), end)] {
            for p in &mut ring[faces] {
                p[1] = p[1].min(edge.map_or(w, |e| e[1]));
            }
        }
        // Dos puntos que solo aparta el redondeo de la cuenta son uno: entre
        // ellos quedaría una cara sin área.
        for k in 1..ring.len() - 1 {
            let (p, q) = (ring[k - 1], ring[k]);
            if (q[0] - p[0]).abs() < SLACK && (q[1] - p[1]).abs() < SLACK {
                ring[k] = p;
            }
        }
        ring
    }

    /// Las celdas del casco (lado izquierdo), sus niveles y los polígonos
    /// interiores del techo y de la tapa (con `true` el del techo).
    #[allow(clippy::type_complexity)]
    fn cells(&self) -> (Vec<f64>, Vec<Cell>, Vec<(Vec<Point3>, bool)>) {
        let cols = self.columns();
        let levels = self.levels();
        let rings: Vec<Vec<Point3>> = levels.iter().map(|&z| self.ring(&cols, z)).collect();
        let top = levels.len() - 1;
        let lines: HashSet<usize> = self
            .lines
            .iter()
            .filter_map(|z| levels.iter().position(|l| (l - z).abs() < 0.005))
            .collect();
        // La línea del medio de una esquina; donde esta se recogió en un punto,
        // la del filo que queda en su lugar.
        let middles: Vec<usize> = (0..cols.len())
            .filter(|&j| self.edges && (cols[j] == 1.5 || cols[j] == 3.5))
            .collect();
        let corner_line = |i: usize, j: usize| {
            let same =
                |&m: &usize| rings[i][j] == rings[i][m] && rings[i + 1][j] == rings[i + 1][m];
            middles.iter().any(same)
        };
        let seam_cols = self.seam_columns();
        let seam = |a: f64| seam_cols.iter().any(|s| (s - a).abs() < 1e-12);
        let mut cells: Vec<Cell> = Vec::new();
        // Paredes.
        for i in 0..top {
            for j in 0..cols.len() - 1 {
                let (a0, a1) = (cols[j], cols[j + 1]);
                let c = [
                    rings[i][j],
                    rings[i][j + 1],
                    rings[i + 1][j + 1],
                    rings[i + 1][j],
                ];
                let mut e = [PLAIN; 4];
                if lines.contains(&i) && i > 0 {
                    e[0] = GROOVE;
                }
                if lines.contains(&(i + 1)) && i + 1 < top {
                    e[2] = GROOVE;
                }
                if corner_line(i, j + 1) {
                    e[1] = LINE;
                }
                if corner_line(i, j) {
                    e[3] = LINE;
                }
                if seam(a1) {
                    e[1] = GROOVE;
                }
                if seam(a0) {
                    e[3] = GROOVE;
                }
                if i + 1 == top && self.edges && !self.open {
                    e[2] = LINE;
                }
                if i == 0 && self.edges && self.floor {
                    e[0] = LINE;
                }
                cells.push(Cell {
                    c,
                    e,
                    zone: zone_of((a0 + a1) * 0.5),
                    roof: false,
                    group: WALL,
                });
            }
        }
        // Techo y tapa inferior: dos anillos hacia el espinazo y, dentro,
        // un polígono plano (sin abanicos degenerados en el centro).
        let caps: Vec<(usize, bool)> = [(top, !self.open), (0, self.floor)]
            .into_iter()
            .filter(|c| c.1)
            .collect();
        let mut inner_caps: Vec<(Vec<Point3>, bool)> = Vec::new();
        for (level, _) in caps {
            let (z, roof) = (levels[level], level > 0);
            let ring = &rings[level];
            let (xf, xr) = (ring[0][0], ring[ring.len() - 1][0]);
            let w = ring.iter().map(|p| p[1]).fold(0.0, f64::max).max(1e-3);
            let mid = (xf + xr) * 0.5;
            let (xa, xb) = ((xf + w).min(mid), (xr - w).max(mid));
            let spine = |k: usize, p: Point3| -> [f64; 2] {
                match zone_of(cols[k]) {
                    Zone::Front => [xa, 0.0],
                    Zone::Rear => [xb, 0.0],
                    _ => [p[0].clamp(xa, xb), 0.0],
                }
            };
            // El bombeo llega entero al polígono interior (la cumbre).
            let lift = |t: f64| {
                let s = (t / 0.6).min(1.0);
                if roof {
                    self.crown * (1.0 - (1.0 - s) * (1.0 - s))
                } else {
                    0.0
                }
            };
            let ring_at = |t: f64| -> Vec<Point3> {
                ring.iter()
                    .enumerate()
                    .map(|(k, &p)| {
                        let s = spine(k, p);
                        [p[0] + (s[0] - p[0]) * t, p[1] * (1.0 - t), z + lift(t)]
                    })
                    .collect()
            };
            let steps = [0.0, 0.3, 0.6];
            let from = cells.len();
            for r in 0..steps.len() - 1 {
                let (lo, hi) = (ring_at(steps[r]), ring_at(steps[r + 1]));
                for j in 0..cols.len() - 1 {
                    let c = if roof {
                        [lo[j], lo[j + 1], hi[j + 1], hi[j]]
                    } else {
                        [lo[j], hi[j], hi[j + 1], lo[j + 1]]
                    };
                    let mut e = [PLAIN; 4];
                    if r == 0 && self.edges {
                        e[if roof { 0 } else { 3 }] = LINE;
                    }
                    cells.push(Cell {
                        c,
                        e,
                        zone: zone_of((cols[j] + cols[j + 1]) * 0.5),
                        roof,
                        group: if roof { WALL } else { FLOOR },
                    });
                }
            }
            // El polígono interior: el lado izquierdo de adelante hacia
            // atrás y el derecho de vuelta (giro horario visto desde arriba).
            // En un contorno con cintura los anillos volcarían celdas: la tapa,
            // si es plana, va entera en ese polígono.
            let waist = self.crown == 0.0 && cells[from..].iter().any(Cell::turned);
            let last = ring_at(if waist { 0.0 } else { steps[steps.len() - 1] });
            if waist {
                cells.truncate(from);
            }
            let mut polygon: Vec<Point3> = last.clone();
            polygon.extend(
                last.iter()
                    .rev()
                    .skip(1)
                    .take(last.len().saturating_sub(2))
                    .map(|p| [p[0], -p[1] + 0.0, p[2]]),
            );
            inner_caps.push((polygon, roof));
        }
        (levels, cells, inner_caps)
    }

    /// Construye el casco en `b`.
    pub fn build(&self, b: &mut Builder) {
        #[cfg(test)]
        tests::record(self);
        let (levels, cells, mut inner_caps) = self.cells();
        // Recorte por las regiones, en ambos lados.
        let mut all: Vec<Piece> = Vec::new();
        for cell in &cells {
            all.extend(
                cut_sides(&self.fields, cell, self.paint)
                    .into_iter()
                    .map(|(p, _)| p),
            );
        }
        let before = sink_pieces(&mut all, &mut inner_caps);
        let shift = |p: Point3| [p[0], p[1] + self.offset, p[2]];
        for (p, original) in all.iter().zip(&before) {
            let Some(rgb) = p.paint else { continue };
            let edges: Vec<Edge> = p.e.iter().map(|&e| edge_of(e)).collect();
            let v: Vec<Point3> = p.v.iter().map(|&q| shift(q)).collect();
            let plan = original.as_deref().unwrap_or(&p.v);
            emit_piece(b, rgb, &v, plan, &edges, p.group);
        }
        for (polygon, roof) in &inner_caps {
            let mut v: Vec<Point3> = polygon.iter().map(|&q| shift(q)).collect();
            if *roof {
                v.reverse();
            }
            let group = if *roof { WALL } else { FLOOR };
            emit(b, self.paint, &v, &vec![false; v.len()], group);
        }
        // Forros oscuros tras los pasos de rueda (sin aristas visibles): de
        // la base del casco al arco, un poco mayores que el paso, tras el
        // costado del casco y sin pasar de sus extremos. Una rueda que no queda
        // bajo él no lo lleva.
        for &(x, radius, r, y) in &self.arches {
            let floor = levels[0];
            let [over, side] = self.flank(x, radius + r);
            if over != x {
                continue;
            }
            let y = y.min(side - 0.005);
            let steps = 24;
            let mut outline: Vec<Point3> = Vec::new();
            for k in 0..=steps {
                let t = PI * (1.0 - k as f64 / steps as f64);
                let z = radius + (r + 0.02) * t.sin();
                if z >= floor {
                    let [x, side] = self.flank(x + (r + 0.02) * t.cos(), z);
                    outline.push([x, y.min(side - 0.005).max(0.0), z]);
                }
            }
            if outline.len() >= 3 {
                // Del frente a la cola por arriba: normal hacia +y.
                let left: Vec<Point3> = outline.iter().map(|&p| shift(p)).collect();
                let mut right: Vec<Point3> =
                    outline.iter().map(|p| shift([p[0], -p[1], p[2]])).collect();
                right.reverse();
                b.hidden_polygon(self.trim, &left, ARCH);
                b.hidden_polygon(self.trim, &right, ARCH);
            }
        }
    }
}

/// Grupos de suavizado del casco.
const WALL: u32 = 11;
const FLOOR: u32 = 12;
const ARCH: u32 = 13;

/// Clases de arista: común, línea visible y costura (hundida).
const PLAIN: u8 = 0;
const LINE: u8 = 1;
const GROOVE: u8 = 2;

/// Cómo va en la malla una arista de la clase `class`.
fn edge_of(class: u8) -> Edge {
    match class {
        LINE => Edge::Line,
        GROOVE => Edge::Seam,
        _ => Edge::Plain,
    }
}

/// Celda del casco (lado izquierdo): cuatro esquinas en el orden de los
/// parámetros (normal hacia dentro), la clase de sus aristas y su tramo.
struct Cell {
    c: [Point3; 4],
    e: [u8; 4],
    zone: Zone,
    roof: bool,
    group: u32,
}

impl Cell {
    /// Punto del cuadrilátero bilineal en (s, t).
    fn bilinear(&self, s: f64, t: f64) -> Point3 {
        let [c00, c10, c11, c01] = self.c;
        std::array::from_fn(|i| {
            let lo = c00[i] + (c10[i] - c00[i]) * s;
            let hi = c01[i] + (c11[i] - c01[i]) * s;
            lo + (hi - lo) * t
        })
    }

    /// (s, t) del punto de la celda que se ve en `q` desde `view`, si cae
    /// dentro de ella (a más de `MARGIN` de su borde).
    fn inverse(&self, view: View, q: P2) -> Option<(f64, f64)> {
        let (s, t) = self.solve(view, q)?;
        let inner = MARGIN..=1.0 - MARGIN;
        (inner.contains(&s) && inner.contains(&t)).then_some((s, t))
    }

    /// (s, t) del punto del cuadrilátero bilineal que se ve en `q` desde
    /// `view` (Newton sobre el mapa bilineal), dentro o fuera de la celda.
    fn solve(&self, view: View, q: P2) -> Option<(f64, f64)> {
        let v: [P2; 4] = self.c.map(|p| view_of(view, p));
        let [v00, v10, v11, v01] = v;
        let (mut s, mut t) = (0.5, 0.5);
        for _ in 0..12 {
            let f: P2 = std::array::from_fn(|i| {
                let lo = v00[i] + (v10[i] - v00[i]) * s;
                let hi = v01[i] + (v11[i] - v01[i]) * s;
                lo + (hi - lo) * t - q[i]
            });
            let ds: P2 = std::array::from_fn(|i| {
                (v10[i] - v00[i]) + (v11[i] - v10[i] - v01[i] + v00[i]) * t
            });
            let dt: P2 = std::array::from_fn(|i| {
                (v01[i] - v00[i]) + (v11[i] - v10[i] - v01[i] + v00[i]) * s
            });
            let det = ds[0] * dt[1] - ds[1] * dt[0];
            if det.abs() < 1e-14 {
                return None;
            }
            let step_s = (f[0] * dt[1] - f[1] * dt[0]) / det;
            let step_t = (ds[0] * f[1] - ds[1] * f[0]) / det;
            s = (s - step_s).clamp(-1.0, 2.0);
            t = (t - step_t).clamp(-1.0, 2.0);
            if step_s.abs() < 1e-12 && step_t.abs() < 1e-12 {
                break;
            }
        }
        Some((s, t))
    }

    /// Una celda del techo o de la tapa que mira hacia dentro del casco (las
    /// de las paredes no se miran).
    fn turned(&self) -> bool {
        let up = newell(&self.c)[2];
        (self.roof && up > 1e-9) || (self.group == FLOOR && up < -1e-9)
    }

    fn applies(&self, view: View) -> bool {
        if self.roof {
            return view == View::Top;
        }
        match view {
            View::Front => matches!(self.zone, Zone::Front | Zone::FrontCorner),
            View::Side => matches!(self.zone, Zone::FrontCorner | Zone::Side | Zone::RearCorner),
            View::Rear => matches!(self.zone, Zone::Rear | Zone::RearCorner),
            View::Top => false,
        }
    }
}

/// Trozo de superficie de un color (o hueco, sin color).
#[derive(Clone, Debug)]
struct Piece {
    v: Vec<Point3>,
    e: Vec<u8>,
    paint: Option<[u8; 3]>,
    sink: f64,
    group: u32,
}

/// El trozo de una celda en el lado izquierdo y su reflejo en el derecho,
/// ambos con la normal hacia fuera.
fn sides(p: &Piece) -> [Piece; 2] {
    // Las celdas giran con la normal hacia dentro en el lado izquierdo: se
    // invierten. Al invertir, la arista que salía del punto k sale del que
    // la cerraba.
    let mut left = p.clone();
    left.v.reverse();
    left.e.reverse();
    left.e.rotate_left(1);
    // El reflejo invierte el giro: el lado derecho queda hacia fuera.
    let mut right = p.clone();
    for v in &mut right.v {
        v[1] = -v[1] + 0.0;
    }
    [left, right]
}

/// Orden fijo de dos puntos, para que un corte salga igual desde las dos
/// celdas que comparten la arista.
fn before(a: &Point3, b: &Point3) -> bool {
    for i in 0..3 {
        match a[i].total_cmp(&b[i]) {
            std::cmp::Ordering::Less => return true,
            std::cmp::Ordering::Greater => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    true
}

/// Donde la arista `a`–`b` cruza el contorno (bisección, en un sentido fijo).
fn crossing(a: Point3, b: Point3, field: &Field) -> Point3 {
    let (p, q) = if before(&a, &b) { (a, b) } else { (b, a) };
    let inside_p = field.contains(view_of(field.view, p));
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let mid = (lo + hi) * 0.5;
        if field.contains(view_of(field.view, mix(p, q, mid))) == inside_p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    mix(p, q, (lo + hi) * 0.5)
}

/// Índices de los puntos del contorno (de `n`) estrictamente entre las
/// posiciones `s0` y `s1`, avanzando (`forward`) o retrocediendo.
fn between(n: usize, s0: f64, s1: f64, forward: bool) -> Vec<usize> {
    let size = n as f64;
    let mut out = Vec::new();
    if forward {
        let mut k = (s0.floor() as usize + 1) % n;
        let total = (s1 - s0).rem_euclid(size);
        let mut d = (k as f64 - s0).rem_euclid(size);
        while d < total - 1e-9 && out.len() < n {
            out.push(k);
            k = (k + 1) % n;
            d += 1.0;
        }
    } else {
        let mut k = if s0.fract() > 1e-12 {
            s0.floor() as usize % n
        } else {
            (s0 as usize + n - 1) % n
        };
        let total = (s0 - s1).rem_euclid(size);
        let mut d = (s0 - k as f64).rem_euclid(size);
        while d < total - 1e-9 && out.len() < n {
            out.push(k);
            k = (k + n - 1) % n;
            d += 1.0;
        }
    }
    out
}

/// Desvío (m) bajo el que un corte sigue el contorno (más fino no se ve).
const FAITHFUL: f64 = 1e-4;
/// Fracción de la celda junto a su borde: un punto ahí cae en el borde.
const MARGIN: f64 = 1e-4;

/// Parte el trozo por el contorno: (dentro, fuera). El corte sigue el
/// contorno dentro de la celda: cada corte con una arista del trozo se une
/// con el siguiente a lo largo del contorno por los puntos de este que caen
/// en la celda (varias pasadas del contorno por la celda incluidas).
///
/// Los cortes salen de los puntos del trozo que cambian de lado y sus
/// parejas, de los tramos del contorno que caen en la celda. Eso basta con
/// el trozo igual a la celda y el contorno lejos de su borde. Si no (dos
/// contornos en una celda, un tramo que entra y sale por una misma arista,
/// un punto del contorno en el borde de la celda) y el resultado no sigue
/// el contorno, se corta de nuevo de forma exacta (`exact`).
fn clip(piece: &Piece, field: &Field, cell: &Cell, chord: u8) -> (Vec<Piece>, Vec<Piece>) {
    let n = piece.v.len();
    let inside: Vec<bool> = piece
        .v
        .iter()
        .map(|p| field.contains(view_of(field.view, *p)))
        .collect();
    let edges: Vec<usize> = (0..n)
        .filter(|&i| inside[i] != inside[(i + 1) % n])
        .collect();
    // La tapa inferior se ve de canto en la vista de una región: queda como
    // estaba.
    let shape: Vec<P2> = piece.v.iter().map(|p| view_of(field.view, *p)).collect();
    let corners = cell.c.map(|p| view_of(field.view, p));
    let span = (0..4)
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            (b[0] - a[0]).hypot(b[1] - a[1])
        })
        .fold(0.0, f64::max);
    let flat = area2(&corners).abs() <= 1e-9 * span * span;
    // Un tramo que entra y sale por una misma arista no cambia el lado de
    // sus puntas: sus cruces no salen de ellas.
    let hidden = !flat
        && (0..n).any(|i| {
            let j = (i + 1) % n;
            changes(piece.v[i], piece.v[j], field) > usize::from(inside[i] != inside[j])
        });
    if hidden {
        if let Some(out) = exact(piece, field, cell, chord, &inside) {
            #[cfg(test)]
            tests::note_exact();
            return out;
        }
    }
    if edges.is_empty() {
        return if inside[0] {
            (vec![piece.clone()], Vec::new())
        } else {
            (Vec::new(), vec![piece.clone()])
        };
    }
    let m = edges.len();
    let cuts: Vec<Point3> = edges
        .iter()
        .map(|&i| crossing(piece.v[i], piece.v[(i + 1) % n], field))
        .collect();
    let along: Vec<f64> = cuts
        .iter()
        .map(|c| field.locate(view_of(field.view, *c)))
        .collect();
    // Pares de cortes unidos por el contorno dentro de la celda.
    let count = field.poly.len();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| along[a].total_cmp(&along[b]));
    let arc = |a: usize, b: usize| -> Option<Vec<Point3>> {
        let points = between(count, along[a], along[b], true);
        let mapped: Option<Vec<Point3>> = points
            .iter()
            .map(|&k| {
                cell.inverse(field.view, field.poly[k])
                    .map(|(s, t)| cell.bilinear(s, t))
            })
            .collect();
        let mapped = mapped?;
        // El tramo entre los cortes debe caer en la celda.
        let span = (along[b] - along[a]).rem_euclid(count as f64);
        let mid = (along[a] + span * 0.5).rem_euclid(count as f64);
        let k = mid.floor() as usize % count;
        let (p, q) = (field.poly[k], field.poly[(k + 1) % count]);
        let t = mid - mid.floor();
        let probe = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        cell.inverse(field.view, probe)?;
        Some(mapped)
    };
    let mut partner = vec![usize::MAX; m];
    let mut paths: Vec<Vec<Point3>> = vec![Vec::new(); m];
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let mut paired = false;
    if m.is_multiple_of(2) {
        for shift in [0, 1] {
            partner.iter_mut().for_each(|p| *p = usize::MAX);
            pairs.clear();
            let mut ok = true;
            for k in (0..m).step_by(2) {
                let (a, b) = (order[(k + shift) % m], order[(k + 1 + shift) % m]);
                match arc(a, b) {
                    Some(points) => {
                        partner[a] = b;
                        partner[b] = a;
                        let mut back = points.clone();
                        back.reverse();
                        paths[a] = points;
                        paths[b] = back;
                        pairs.push((a, b));
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                paired = true;
                break;
            }
        }
    }
    // Que un tramo caiga en la celda no dice que caiga en el trozo (otro
    // contorno pudo partir la celda antes), y una cuerda solo sirve donde
    // el contorno va recto: si no, el corte exacto.
    let faithful = flat
        || if paired {
            pairs
                .iter()
                .all(|&(a, b)| !leaves(&shape, &field.poly, along[a], along[b]))
        } else {
            m == 2
                && follows(
                    &shape,
                    &field.poly,
                    [view_of(field.view, cuts[0]), view_of(field.view, cuts[1])],
                    [along[0], along[1]],
                )
        };
    if !faithful {
        if let Some(out) = exact(piece, field, cell, chord, &inside) {
            #[cfg(test)]
            tests::note_exact();
            return out;
        }
    }
    if !paired {
        // Sin un camino claro por la celda: cuerdas entre los cortes.
        let (mut iv, mut ie, mut ov, mut oe) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut k = 0;
        for i in 0..n {
            let j = (i + 1) % n;
            if inside[i] {
                iv.push(piece.v[i]);
                ie.push(piece.e[i]);
            } else {
                ov.push(piece.v[i]);
                oe.push(piece.e[i]);
            }
            if inside[i] != inside[j] {
                let c = cuts[k];
                k += 1;
                iv.push(c);
                ie.push(if inside[i] { chord } else { piece.e[i] });
                ov.push(c);
                oe.push(if inside[i] { piece.e[i] } else { chord });
            }
        }
        return (
            kept(made(piece, iv, ie)).into_iter().collect(),
            kept(made(piece, ov, oe)).into_iter().collect(),
        );
    }
    let enters: Vec<bool> = edges.iter().map(|&i| inside[(i + 1) % n]).collect();
    let cut = Cut {
        at: &edges,
        points: &cuts,
        enters: &enters,
        partner: &partner,
        paths: &paths,
        chord,
    };
    (walk(piece, &cut, true), walk(piece, &cut, false))
}

/// El corte exacto del trozo: todos los cruces del contorno con sus aristas
/// (`flips`: también los de un tramo que entra y sale por una misma
/// arista), cada tramo del contorno entre dos cruces probado contra el
/// trozo y no contra la celda, y de cada tramo que cae en él, sus puntos.
/// `None` si los cruces no concuerdan con el lado de los puntos del trozo,
/// ningún emparejamiento deja los tramos en él, o los trozos no lo cubren
/// una sola vez.
fn exact(
    piece: &Piece,
    field: &Field,
    cell: &Cell,
    chord: u8,
    inside: &[bool],
) -> Option<(Vec<Piece>, Vec<Piece>)> {
    let n = piece.v.len();
    let count = field.poly.len();
    let (mut at, mut points, mut along, mut enters) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        let j = (i + 1) % n;
        let found = flips(piece.v[i], piece.v[j], field);
        if found.len() % 2 != usize::from(inside[i] != inside[j]) {
            return None;
        }
        let mut side = inside[i];
        for p in found {
            side = !side;
            at.push(i);
            points.push(p);
            along.push(field.locate(view_of(field.view, p)));
            enters.push(side);
        }
    }
    let m = points.len();
    if m == 0 {
        return None;
    }
    let shape: Vec<P2> = piece.v.iter().map(|p| view_of(field.view, *p)).collect();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| along[a].total_cmp(&along[b]));
    // Los tramos entre cortes seguidos van uno dentro del trozo y otro
    // fuera: las parejas son las de los tramos de dentro.
    let pairs: Vec<(usize, usize)> = [0, 1].into_iter().find_map(|shift| {
        let pairs: Vec<(usize, usize)> = (0..m)
            .step_by(2)
            .map(|k| (order[(k + shift) % m], order[(k + 1 + shift) % m]))
            .collect();
        pairs
            .iter()
            .all(|&(a, b)| !leaves(&shape, &field.poly, along[a], along[b]))
            .then_some(pairs)
    })?;
    let mut partner = vec![usize::MAX; m];
    let mut paths: Vec<Vec<Point3>> = vec![Vec::new(); m];
    let inner = MARGIN..=1.0 - MARGIN;
    let border = -MARGIN..=1.0 + MARGIN;
    for (a, b) in pairs {
        let ends = [points[a], points[b]].map(|p| view_of(field.view, p));
        // Un punto en el borde de la celda junto a un corte es el corte; uno
        // lejos de él (una esquina del contorno sobre el borde) queda, un
        // poco dentro: la celda vecina no tiene ese punto en su borde.
        let route: Vec<Point3> = between(count, along[a], along[b], true)
            .into_iter()
            .filter_map(|k| {
                let q = field.poly[k];
                let (s, t) = cell.solve(field.view, q)?;
                if inner.contains(&s) && inner.contains(&t) {
                    return Some(cell.bilinear(s, t));
                }
                let near = ends
                    .iter()
                    .any(|e| (e[0] - q[0]).hypot(e[1] - q[1]) <= FAITHFUL);
                (!near && border.contains(&s) && border.contains(&t)).then(|| {
                    cell.bilinear(s.clamp(MARGIN, 1.0 - MARGIN), t.clamp(MARGIN, 1.0 - MARGIN))
                })
            })
            .collect();
        partner[a] = b;
        partner[b] = a;
        let mut back = route.clone();
        back.reverse();
        paths[a] = route;
        paths[b] = back;
    }
    let cut = Cut {
        at: &at,
        points: &points,
        enters: &enters,
        partner: &partner,
        paths: &paths,
        chord,
    };
    let (inner, outer) = (walk(piece, &cut, true), walk(piece, &cut, false));
    // Los trozos cubren el trozo una sola vez; un contorno que se cruza
    // consigo mismo los arma mal (se solapan): entonces queda el corte de
    // antes.
    let total: f64 = inner.iter().chain(&outer).map(|p| area(&p.v)).sum();
    let whole = area(&piece.v);
    ((total - whole).abs() <= (1e-3 * whole).max(1e-9)).then_some((inner, outer))
}

/// Cortes de un trozo por un contorno, en el orden de su borde (varios en
/// una arista van en su orden): la arista de cada uno, su punto, si el
/// borde entra en el contorno en él, su pareja y el camino por el contorno
/// hasta ella.
struct Cut<'a> {
    at: &'a [usize],
    points: &'a [Point3],
    enters: &'a [bool],
    partner: &'a [usize],
    paths: &'a [Vec<Point3>],
    chord: u8,
}

/// Recorre los polígonos de un lado (`enter`: los de dentro): desde un
/// corte por el borde del trozo hasta el corte siguiente, y de él por el
/// contorno a su pareja.
fn walk(piece: &Piece, cut: &Cut, enter: bool) -> Vec<Piece> {
    let (n, m) = (piece.v.len(), cut.points.len());
    let mut seen = vec![false; m];
    let mut out = Vec::new();
    for start in 0..m {
        if seen[start] || cut.enters[start] != enter {
            continue;
        }
        let (mut v, mut e) = (Vec::new(), Vec::new());
        let mut cur = start;
        for _ in 0..=m {
            seen[cur] = true;
            let i = cut.at[cur];
            v.push(cut.points[cur]);
            e.push(piece.e[i]);
            let next = (cur + 1) % m;
            let stop = cut.at[next];
            // Los puntos del trozo entre este corte y el siguiente, por el
            // borde: ninguno si el siguiente sigue más adelante en la misma
            // arista (`next > cur`, `stop == i`); si está en otra arista, de
            // la que sigue a esta hasta la suya; y si da la vuelta al trozo
            // (`next < cur`: el siguiente es el primer corte), todo el borde
            // aunque caiga en esta misma arista, más atrás.
            if next < cur || stop != i {
                let mut j = (i + 1) % n;
                loop {
                    v.push(piece.v[j]);
                    e.push(piece.e[j]);
                    if j == stop {
                        break;
                    }
                    j = (j + 1) % n;
                }
            }
            seen[next] = true;
            v.push(cut.points[next]);
            e.push(cut.chord);
            for p in &cut.paths[next] {
                v.push(*p);
                e.push(cut.chord);
            }
            cur = cut.partner[next];
            if cur == start {
                break;
            }
        }
        if let Some(p) = kept(made(piece, v, e)) {
            out.push(p);
        }
    }
    out
}

/// Un trozo con los puntos y aristas dados y lo demás de `piece`.
fn made(piece: &Piece, v: Vec<Point3>, e: Vec<u8>) -> Piece {
    Piece {
        v,
        e,
        paint: piece.paint,
        sink: piece.sink,
        group: piece.group,
    }
}

/// El trozo, si tiene área.
fn kept(p: Piece) -> Option<Piece> {
    (p.v.len() >= 3 && area(&p.v) > 1e-10).then_some(p)
}

/// El lado del contorno (con la regla de `Field::contains`) a lo largo del
/// segmento `p`–`q`: fracciones desde `p` y el lado en ellas. Los cruces del
/// contorno con el segmento (intersección de segmentos) lo parten en
/// tramos y se mira el lado del medio de cada uno. Un roce (el contorno
/// entra y sale apartándose del segmento menos de `FAITHFUL`) cuenta como
/// dos cruces, como cualquiera: las dos celdas que comparten la arista los
/// ven iguales, y la del otro lado se pinta hasta ella.
fn sides_along(p: Point3, q: Point3, field: &Field) -> Vec<(f64, bool)> {
    let (u, w) = (view_of(field.view, p), view_of(field.view, q));
    let poly = &field.poly;
    let count = poly.len();
    let bbox = field.bbox;
    let apart = u[0].max(w[0]) < bbox[0]
        || u[0].min(w[0]) > bbox[1]
        || u[1].max(w[1]) < bbox[2]
        || u[1].min(w[1]) > bbox[3];
    let mut found: Vec<f64> = Vec::new();
    let d = [w[0] - u[0], w[1] - u[1]];
    for k in (0..count).filter(|_| !apart) {
        let (c, e) = (poly[k], poly[(k + 1) % count]);
        let f = [e[0] - c[0], e[1] - c[1]];
        let den = d[0] * f[1] - d[1] * f[0];
        if den == 0.0 {
            continue;
        }
        let g = [c[0] - u[0], c[1] - u[1]];
        let t = (g[0] * f[1] - g[1] * f[0]) / den;
        let s = (g[0] * d[1] - g[1] * d[0]) / den;
        if t > 0.0 && t < 1.0 && (0.0..1.0).contains(&s) {
            found.push(t);
        }
    }
    found.sort_by(f64::total_cmp);
    let side = |t: f64| field.contains(view_of(field.view, mix(p, q, t)));
    let mut samples: Vec<(f64, bool)> = Vec::with_capacity(found.len() + 3);
    samples.push((0.0, field.contains(u)));
    let mut from = 0.0;
    for to in found.into_iter().chain([1.0]) {
        let mid = (from + to) * 0.5;
        samples.push((mid, side(mid)));
        from = to;
    }
    samples.push((1.0, field.contains(w)));
    samples
}

/// Cuántas veces cambia de lado del contorno la arista `a`–`b` (ninguna
/// si no toca la caja de la región).
fn changes(a: Point3, b: Point3, field: &Field) -> usize {
    let (u, w) = (view_of(field.view, a), view_of(field.view, b));
    let bbox = field.bbox;
    if u[0].max(w[0]) < bbox[0]
        || u[0].min(w[0]) > bbox[1]
        || u[1].max(w[1]) < bbox[2]
        || u[1].min(w[1]) > bbox[3]
    {
        return 0;
    }
    let (p, q) = if before(&a, &b) { (a, b) } else { (b, a) };
    sides_along(p, q, field)
        .windows(2)
        .filter(|w| w[0].1 != w[1].1)
        .count()
}

/// Los puntos de la arista `a`–`b` donde cambia de lado del contorno, de
/// `a` a `b` (`sides_along`): cada cambio por bisección entre dos muestras,
/// siempre en el mismo sentido de la arista (las dos celdas que la
/// comparten ven los mismos puntos). Un único cambio es el de `crossing`,
/// el mismo de un corte sin tramos ocultos.
fn flips(a: Point3, b: Point3, field: &Field) -> Vec<Point3> {
    let flip = !before(&a, &b);
    let (p, q) = if flip { (b, a) } else { (a, b) };
    let samples = sides_along(p, q, field);
    let turns: Vec<usize> = (0..samples.len() - 1)
        .filter(|&k| samples[k].1 != samples[k + 1].1)
        .collect();
    let mut out: Vec<Point3> = if turns.len() == 1 {
        vec![crossing(p, q, field)]
    } else {
        turns
            .iter()
            .map(|&k| {
                let state = samples[k].1;
                let (mut lo, mut hi) = (samples[k].0, samples[k + 1].0);
                for _ in 0..40 {
                    let mid = (lo + hi) * 0.5;
                    if field.contains(view_of(field.view, mix(p, q, mid))) == state {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                mix(p, q, (lo + hi) * 0.5)
            })
            .collect()
    };
    if flip {
        out.reverse();
    }
    out
}

/// El tramo del contorno de la posición `s0` a la `s1` (hacia adelante)
/// sale del trozo de borde `shape` (en la vista): lo dice, de su punto
/// medio y sus puntos, el más alejado del borde del trozo, si lo está a más
/// de `FAITHFUL` (un tramo que corre por el borde no sale).
fn leaves(shape: &[P2], poly: &[P2], s0: f64, s1: f64) -> bool {
    let count = poly.len();
    let span = (s1 - s0).rem_euclid(count as f64);
    std::iter::once(point_at(poly, s0 + span * 0.5))
        .chain(between(count, s0, s1, true).into_iter().map(|k| poly[k]))
        .map(|q| (distance_to(shape, q), q))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .is_some_and(|(d, q)| d > FAITHFUL && !encloses(shape, q))
}

/// La cuerda entre dos cortes (`ends`, en la vista; `along`, sus
/// posiciones en el contorno) sigue el contorno: el tramo entre ellos que
/// queda en el trozo se aparta de ella menos de `FAITHFUL`. Si ninguno de
/// los dos tramos sale del trozo, la cuerda queda; si salen los dos,
/// faltan cortes.
fn follows(shape: &[P2], poly: &[P2], ends: [P2; 2], along: [f64; 2]) -> bool {
    let [a, b] = along;
    let (s0, s1) = match (leaves(shape, poly, a, b), leaves(shape, poly, b, a)) {
        (false, true) => (a, b),
        (true, false) => (b, a),
        (false, false) => return true,
        (true, true) => return false,
    };
    between(poly.len(), s0, s1, true)
        .into_iter()
        .all(|k| distance_to(&ends, poly[k]) <= FAITHFUL)
}

/// El punto del contorno en la posición `s` (índice de tramo más fracción).
fn point_at(poly: &[P2], s: f64) -> P2 {
    let count = poly.len();
    let s = s.rem_euclid(count as f64);
    let k = s.floor() as usize % count;
    let t = s - s.floor();
    let (a, b) = (poly[k], poly[(k + 1) % count]);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Distancia (m) de `q` al borde del polígono cerrado.
fn distance_to(poly: &[P2], q: P2) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, c) = (poly[i], poly[(i + 1) % n]);
            let (ex, ey) = (c[0] - a[0], c[1] - a[1]);
            let len2 = ex * ex + ey * ey;
            let t = if len2 > 0.0 {
                (((q[0] - a[0]) * ex + (q[1] - a[1]) * ey) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (q[0] - a[0] - ex * t).hypot(q[1] - a[1] - ey * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// El polígono cerrado encierra `q` (regla par-impar).
fn encloses(poly: &[P2], q: P2) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let a = poly[i];
        let c = poly[(i + 1) % n];
        if (a[1] > q[1]) != (c[1] > q[1]) {
            let x = a[0] + (q[1] - a[1]) * (c[0] - a[0]) / (c[1] - a[1]);
            if q[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Área con signo de un polígono plano.
fn area2(poly: &[P2]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, c) = (poly[i], poly[(i + 1) % n]);
            a[0] * c[1] - a[1] * c[0]
        })
        .sum::<f64>()
        * 0.5
}

/// Área (m²) de un polígono en el espacio.
fn area(v: &[Point3]) -> f64 {
    let n = newell(v);
    (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() * 0.5
}

/// Recorta las regiones sobre la celda: cada una pinta, abre un hueco o deja
/// su costura.
fn cut(fields: &[Field], cell: &Cell, paint: [u8; 3], out: &mut Vec<Piece>) {
    let mut pieces = vec![Piece {
        v: cell.c.to_vec(),
        e: cell.e.to_vec(),
        paint: Some(paint),
        sink: 0.0,
        group: cell.group,
    }];
    for field in fields.iter().filter(|f| f.reaches(cell)) {
        let chord = if field.effect == Effect::Seam {
            GROOVE
        } else {
            PLAIN
        };
        let mut next = Vec::with_capacity(pieces.len() + 1);
        for piece in pieces {
            if piece.paint.is_none() {
                next.push(piece);
                continue;
            }
            let (inside, outside) = clip(&piece, field, cell, chord);
            for mut p in inside {
                match field.effect {
                    Effect::Paint(rgb) => {
                        p.paint = Some(rgb);
                        p.sink = field.sink;
                    }
                    Effect::Hole => p.paint = None,
                    Effect::Seam => {}
                }
                next.push(p);
            }
            next.extend(outside);
        }
        pieces = next;
    }
    out.extend(pieces);
}

/// Los trozos de la celda recortada por las regiones, en los dos lados del
/// casco, con si van en el izquierdo (y > 0): cada trozo y su reflejo. Donde
/// llega una región de un solo lado (`Field::hand`: la puerta de una casa
/// rodante), cada lado se recorta con las suyas.
fn cut_sides(fields: &[Field], cell: &Cell, paint: [u8; 3]) -> Vec<(Piece, bool)> {
    let mut out = Vec::new();
    if !fields.iter().any(|f| f.hand != 0.0 && f.reaches(cell)) {
        let mut pieces = Vec::new();
        cut(fields, cell, paint, &mut pieces);
        for p in &pieces {
            let [left, right] = sides(p);
            out.push((left, true));
            out.push((right, false));
        }
        return out;
    }
    for (hand, on_left) in [(1.0, true), (-1.0, false)] {
        let own: Vec<Field> = fields
            .iter()
            .filter(|f| f.hand == 0.0 || f.hand * hand > 0.0)
            .cloned()
            .collect();
        let mut pieces = Vec::new();
        cut(&own, cell, paint, &mut pieces);
        for p in &pieces {
            let [left, right] = sides(p);
            out.push(if on_left {
                (left, true)
            } else {
                (right, false)
            });
        }
    }
    out
}

/// Hondura de las costuras: la línea queda en un pliegue de más de un grado
/// (OCS no dibuja una arista más plana entre dos caras) aun entre caras de
/// medio metro.
const GROOVE_DEPTH: f64 = 0.006;
/// Ancho de la franja a cada lado de una costura pedida (líneas y costuras
/// de la ficha): el surco queda angosto y su línea, nítida.
const GROOVE_STRIP: f64 = 0.03;

/// Distancia (m) bajo la que dos puntos son uno solo: donde el contorno de un
/// vidrio pasa justo por una línea de la malla, el burlete de un lado no
/// bajaría con el vidrio del otro y entre los dos quedaría una rendija.
const WELD: f64 = 1e-7;

/// Distancia (m) bajo la que se juntan dos puntos ya casados: la esquina de una
/// región a un pelo de una línea de la malla. Entre los dos solo cabe una
/// astilla, que al hundirse se quiebra y se ve a lo largo de toda la línea.
const NEAR: f64 = 1e-3;

/// Pone en cada arista los puntos de todos los trozos que caen en ella, a menos
/// de `FAITHFUL`: la esquina de una región justo en el borde de la celda de al
/// lado. Sin ese punto las aristas de los dos trozos no casan, la malla queda
/// abierta y OCS dibuja ahí una línea que no es nada (o se ve una rendija, si el
/// punto baja). También los del propio trozo, donde su borde va y vuelve por una
/// misma línea.
fn stitch(pieces: &mut [Piece]) {
    const GRID: f64 = 0.05;
    let cube = |p: Point3| p.map(|x| (x / GRID).floor() as i64);
    let mut points: HashMap<[i64; 3], Vec<Point3>> = HashMap::default();
    let mut seen: HashSet<[u64; 3]> = HashSet::default();
    let drawn = |p: &&mut Piece| p.paint.is_some();
    for &v in pieces.iter_mut().filter(drawn).flat_map(|p| &p.v) {
        if seen.insert(key(v)) {
            points.entry(cube(v)).or_default().push(v);
        }
    }
    for p in pieces.iter_mut().filter(drawn) {
        let mut k = 0;
        while k < p.v.len() {
            let (a, b) = (p.v[k], p.v[(k + 1) % p.v.len()]);
            let (d, class) = (sub(b, a), p.e[k]);
            let length = dot(d, d).sqrt();
            let low = cube(std::array::from_fn(|i| a[i].min(b[i]) - WELD));
            let high = cube(std::array::from_fn(|i| a[i].max(b[i]) + WELD));
            let mut on: Vec<(f64, Point3)> = Vec::new();
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        for &q in points.get(&[x, y, z]).into_iter().flatten() {
                            let along = dot(sub(q, a), d) / length;
                            let off = cross(sub(q, a), d);
                            if along > WELD
                                && along < length - WELD
                                && dot(off, off).sqrt() <= FAITHFUL * length
                            {
                                on.push((along, q));
                            }
                        }
                    }
                }
            }
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            k += 1 + on.len();
            let at = k - on.len();
            p.e.splice(at..at, on.iter().map(|_| class));
            p.v.splice(at..at, on.into_iter().map(|(_, q)| q));
        }
    }
}

/// Hunde los trozos con `sink` (vidrios, parrillas) a lo largo de su normal
/// (los vecinos que comparten esos vértices bajan con ellos: el borde queda
/// como un escalón) y luego las costuras. Devuelve, de cada trozo que se
/// movió, sus puntos de antes (de cada trozo: dos puntos que bajan al mismo
/// sitio, o uno que baja donde está otro, no se confunden). Los puntos de los
/// paños lisos de las tapas, `caps`, se juntan con los de los trozos.
fn sink_pieces(pieces: &mut [Piece], caps: &mut [(Vec<Point3>, bool)]) -> Vec<Option<Vec<Point3>>> {
    weld(pieces.iter_mut().flat_map(|p| &mut p.v), WELD);
    stitch(pieces);
    let points = pieces.iter_mut().flat_map(|p| &mut p.v);
    weld(points.chain(caps.iter_mut().flat_map(|c| &mut c.0)), NEAR);
    let mut depth: HashMap<[u64; 3], (Point3, f64)> = HashMap::default();
    let sunk = |p: &&Piece| p.sink != 0.0 && p.paint.is_some();
    for p in pieces.iter().filter(sunk) {
        let n = newell(&p.v);
        for v in &p.v {
            let e = depth.entry(key(*v)).or_insert(([0.0; 3], 0.0));
            for (a, b) in e.0.iter_mut().zip(n) {
                *a += b;
            }
            if e.1.abs() < p.sink.abs() {
                e.1 = p.sink;
            }
        }
    }
    // Dos puntos a menos de 8 mm bajan en una misma dirección, la suma de las
    // suyas, cada una una vez: cada uno en la suya, la tira angosta que hay entre
    // ellos (la de un parabrisas que dobla apenas la esquina) se quebraría y se
    // vería, y en la de uno de los dos, un borde recto quedaría en zigzag.
    let mut once = HashSet::default();
    let points: Vec<Point3> = pieces
        .iter()
        .filter(sunk)
        .flat_map(|p| p.v.clone())
        .filter(|p| once.insert(key(*p)))
        .collect();
    let mut mates = points.clone();
    weld(mates.iter_mut(), 8e-3);
    let mut along: HashMap<[u64; 3], Point3> = HashMap::default();
    for (p, mate) in points.iter().zip(&mates) {
        let sum = along.entry(key(*mate)).or_insert([0.0; 3]);
        *sum = add(*sum, depth[&key(*p)].0);
    }
    for (p, mate) in points.iter().zip(&mates) {
        let sum = along[&key(*mate)];
        depth.entry(key(*p)).and_modify(|e| e.0 = sum);
    }
    let mut grooves: HashSet<[u64; 3]> = HashSet::default();
    for p in pieces.iter() {
        let n = p.v.len();
        for k in 0..n {
            if p.e[k] == GROOVE {
                grooves.insert(key(p.v[k]));
                grooves.insert(key(p.v[(k + 1) % n]));
            }
        }
    }
    let mut sides: HashMap<[u64; 3], Vec<Point3>> = HashMap::default();
    for p in pieces.iter().filter(|p| p.paint.is_some()) {
        let n = newell(&p.v);
        for v in &p.v {
            let k = key(*v);
            if grooves.contains(&k) {
                sides.entry(k).or_default().push(n);
            }
        }
    }
    // Por una esquina viva la costura ya se ve, y hundida la mellaría.
    let cos = CREASE_DEGREES.to_radians().cos();
    sides.retain(|_, n| {
        let smooth = |a: Point3, b: Point3| dot(a, b) >= cos * (dot(a, a) * dot(b, b)).sqrt();
        n.iter().all(|&a| n.iter().all(|&b| smooth(a, b)))
    });
    let sum = |n: Vec<Point3>| n.into_iter().fold([0.0; 3], add);
    let normals: HashMap<[u64; 3], Point3> = sides.into_iter().map(|(k, n)| (k, sum(n))).collect();
    let mut before: Vec<Option<Vec<Point3>>> = Vec::with_capacity(pieces.len());
    for p in pieces.iter_mut() {
        let mut original: Option<Vec<Point3>> = None;
        for i in 0..p.v.len() {
            let v = &p.v[i];
            let k = key(*v);
            let mut moved = *v;
            if let Some(&(n, d)) = depth.get(&k) {
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if l > 1e-14 {
                    moved = std::array::from_fn(|c| moved[c] - n[c] / l * d);
                }
            }
            if let Some(n) = normals.get(&k) {
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if l > 1e-14 {
                    moved = std::array::from_fn(|c| moved[c] - n[c] / l * GROOVE_DEPTH);
                }
            }
            if moved != *v {
                // Al mover su primer punto, el trozo aún está como antes.
                original.get_or_insert_with(|| p.v.clone());
                p.v[i] = moved;
            }
        }
        before.push(original);
    }
    before
}

/// Pone el polígono (normal hacia fuera) en la malla `rgb`, en cuadriláteros
/// si es convexo y en triángulos (corte de orejas) si no; `lines[k]` marca la
/// arista del punto `k` al siguiente como línea visible.
pub(super) fn emit(b: &mut Builder, rgb: [u8; 3], pts: &[Point3], lines: &[bool], group: u32) {
    let edge = |&line: &bool| if line { Edge::Line } else { Edge::Plain };
    let edges: Vec<Edge> = lines.iter().map(edge).collect();
    if let Some(facet) = Facet::new(b, rgb, [pts, pts], &edges, group) {
        facet.push(b, &faces(&facet.flat));
    }
}

/// Como `emit`, para un trozo del casco ya hundido (`pts`; `plan`, sus
/// puntos antes de hundirlo).
fn emit_piece(
    b: &mut Builder,
    rgb: [u8; 3],
    pts: &[Point3],
    plan: &[Point3],
    edges: &[Edge],
    group: u32,
) {
    for ring in outlines(plan, edges) {
        let (ring, edges): (Vec<usize>, Vec<Edge>) = ring.into_iter().unzip();
        let [pts, plan] = [pts, plan].map(|q| ring.iter().map(|&k| q[k]).collect::<Vec<_>>());
        if let Some(facet) = Facet::new(b, rgb, [&pts, &plan], &edges, group) {
            facet.push(b, &piece_faces(&facet));
        }
    }
}

/// Los polígonos de un trozo (`plan`, sus puntos antes de hundirlo): los índices
/// de sus puntos y cómo va la arista que sale de cada uno. Es uno, salvo donde
/// un contorno corre por el borde de la celda: ahí el borde del trozo puede ir y
/// volver por la misma línea, y sus caras se taparían unas a otras. Las dos
/// pasadas llevan los mismos puntos (`stitch`): el borde se parte en ellos, y la
/// vuelta que no encierra nada, o que gira al revés, no tiene caras.
fn outlines(plan: &[Point3], edges: &[Edge]) -> Vec<Vec<(usize, Edge)>> {
    let area =
        |ring: &[(usize, Edge)]| newell(&ring.iter().map(|q| plan[q.0]).collect::<Vec<Point3>>());
    let ring: Vec<(usize, Edge)> = edges.iter().copied().enumerate().collect();
    let whole = area(&ring);
    let mut out = Vec::new();
    let mut left = vec![ring];
    while let Some(ring) = left.pop() {
        let n = ring.len();
        let same = |&(i, j): &(usize, usize)| key(plan[ring[i].0]) == key(plan[ring[j].0]);
        let mut pairs = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
        match pairs.find(same) {
            Some((i, j)) => {
                left.push([&ring[..i], &ring[j..]].concat());
                left.push(ring[i..j].to_vec());
            }
            None if n >= 3 && dot(area(&ring), whole) > 0.0 => out.push(ring),
            None => {}
        }
    }
    out
}

/// Las caras de un trozo del casco ya hundido. Una cara casi sin ancho con un
/// punto hundido y otro no queda tumbada, quebrada contra la vecina más que un
/// pliegue (`CREASE_DEGREES`): la arista entre ellas se vería, cruzando el
/// trozo. Solo entonces se prueban otras, según el trozo sin hundir y hundido:
/// sin caras angostas (Delaunay) y con las diagonales más cortas (por si el
/// pliegue no se puede evitar). Quedan las que cubren el trozo entero y dejan
/// menos aristas plegadas a la vista.
fn piece_faces(facet: &Facet) -> Vec<Vec<usize>> {
    let mut out = faces(&facet.flat);
    let mut worst = facet.folded(&out);
    if worst > 0.0 {
        let others = [&facet.flat, &facet.sunk].into_iter().flat_map(|shape| {
            [delaunay(shape, faces(shape)), short_ears(shape)].map(|other| (shape, other))
        });
        for (shape, other) in others {
            if !whole(shape, &other) {
                continue;
            }
            let length = facet.folded(&other);
            if length < worst {
                worst = length;
                out = other;
            }
        }
    }
    out
}

/// Las caras cubren el polígono plano (con giro antihorario) sin huecos ni
/// solapes: n − 2 triángulos, ninguno al revés, que suman su área.
fn whole(flat: &[P2], faces: &[Vec<usize>]) -> bool {
    let area = area2(flat);
    let sum: f64 = faces
        .iter()
        .map(|f| cross_2d(flat[f[0]], flat[f[1]], flat[f[2]]) * 0.5)
        .sum();
    faces.len() + 2 == flat.len()
        && faces
            .iter()
            .all(|f| f.len() == 3 && cross_2d(flat[f[0]], flat[f[1]], flat[f[2]]) > 0.0)
        && (sum - area).abs() <= 1e-9 * area.abs()
}

/// Polígono listo para su malla: sus vértices en ella (sin repetidos
/// seguidos), cómo va la arista de cada uno al siguiente, sus puntos y la
/// proyección de los de antes de hundirlo (con giro antihorario): ahí no se
/// cruza consigo mismo, y las caras salen de ella.
struct Facet {
    mesh: usize,
    ids: Vec<usize>,
    marks: Vec<Edge>,
    kept: Vec<Point3>,
    flat: Vec<P2>,
    /// La de los ya hundidos, en el mismo plano.
    sunk: Vec<P2>,
}

/// Doble del área con signo del triángulo `a`, `c`, `d`.
fn cross_2d(a: P2, c: P2, d: P2) -> f64 {
    (c[0] - a[0]) * (d[1] - a[1]) - (c[1] - a[1]) * (d[0] - a[0])
}

impl Facet {
    /// `plan` son los puntos antes de hundirlos. Un trozo casi sin ancho antes
    /// de hundirse va por los que tiene ya hundido.
    fn new(
        b: &mut Builder,
        rgb: [u8; 3],
        [pts, plan]: [&[Point3]; 2],
        edges: &[Edge],
        group: u32,
    ) -> Option<Self> {
        let mesh = b.mesh(rgb);
        let mut ids: Vec<usize> = Vec::with_capacity(pts.len());
        let mut from: Vec<usize> = Vec::with_capacity(pts.len());
        let mut marks: Vec<Edge> = Vec::with_capacity(pts.len());
        let mut kept: Vec<Point3> = Vec::with_capacity(pts.len());
        for (k, &p) in pts.iter().enumerate() {
            let id = b.vertex_in(mesh, p, group);
            let edge = edges.get(k).copied().unwrap_or(Edge::Plain);
            if ids.last() == Some(&id) {
                if let Some(last) = marks.last_mut() {
                    *last = edge;
                }
                continue;
            }
            ids.push(id);
            from.push(k);
            marks.push(edge);
            kept.push(p);
        }
        while ids.len() > 1 && ids.first() == ids.last() {
            ids.pop();
            from.pop();
            marks.pop();
            kept.pop();
        }
        if ids.len() < 3 {
            return None;
        }
        let before: Vec<Point3> = from.iter().map(|&k| plan[k]).collect();
        let wide = |v: &[Point3]| {
            let to = |q: &Point3| sub(*q, v[0]);
            let long = v.iter().map(|q| dot(to(q), to(q))).fold(0.0, f64::max);
            let n = newell(v);
            dot(n, n).sqrt() > 1e-3 * long
        };
        let shape = if wide(&before) { &before } else { &kept };
        let normal = newell(shape);
        if dot(normal, normal).sqrt() < 1e-12 {
            return None;
        }
        // Plano de proyección: el de la normal.
        let axis = (0..3)
            .max_by(|&a, &c| normal[a].abs().total_cmp(&normal[c].abs()))
            .unwrap_or(2);
        let (u, v) = match axis {
            0 => (1, 2),
            1 => (2, 0),
            _ => (0, 1),
        };
        let sign = normal[axis].signum();
        let project = |pts: &[Point3]| pts.iter().map(|p| [p[u], p[v] * sign]).collect();
        let (flat, sunk): (Vec<P2>, Vec<P2>) = (project(shape), project(&kept));
        Some(Self {
            mesh,
            ids,
            marks,
            kept,
            flat,
            sunk,
        })
    }

    /// Largo (m) de las aristas entre dos caras que se quiebran más que un
    /// pliegue (`CREASE_DEGREES`): las que se verían cruzando el trozo.
    fn folded(&self, faces: &[Vec<usize>]) -> f64 {
        if faces.len() < 2 {
            return 0.0;
        }
        let unit = |face: &[usize]| -> Option<Point3> {
            let mut n = [0.0; 3];
            for k in 0..face.len() {
                let (a, b) = (self.kept[face[k]], self.kept[face[(k + 1) % face.len()]]);
                n[0] += (a[1] - b[1]) * (a[2] + b[2]);
                n[1] += (a[2] - b[2]) * (a[0] + b[0]);
                n[2] += (a[0] - b[0]) * (a[1] + b[1]);
            }
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            (l > 1e-14).then(|| n.map(|c| c / l))
        };
        let normals: Vec<Option<Point3>> = faces.iter().map(|f| unit(f)).collect();
        let cos = CREASE_DEGREES.to_radians().cos();
        // Las aristas por sus puntas: dos seguidas iguales son una arista
        // entre dos caras.
        let mut edges: Vec<(usize, usize, usize)> = faces
            .iter()
            .enumerate()
            .flat_map(|(i, f)| {
                (0..f.len()).map(move |k| {
                    let (a, c) = (f[k], f[(k + 1) % f.len()]);
                    (a.min(c), a.max(c), i)
                })
            })
            .collect();
        edges.sort_unstable();
        let mut length = 0.0;
        for w in edges.windows(2) {
            let ((a, c, i), (a2, c2, j)) = (w[0], w[1]);
            if (a, c) != (a2, c2) {
                continue;
            }
            if let (Some(p), Some(q)) = (normals[i], normals[j]) {
                if p[0] * q[0] + p[1] * q[1] + p[2] * q[2] < cos {
                    let (u, v) = (self.kept[a], self.kept[c]);
                    length += (0..3).map(|i| (v[i] - u[i]).powi(2)).sum::<f64>().sqrt();
                }
            }
        }
        length
    }

    /// Pone las caras en la malla, con las líneas del borde.
    fn push(&self, b: &mut Builder, faces: &[Vec<usize>]) {
        let (n, ids) = (self.ids.len(), &self.ids);
        let border = |a: usize, c: usize| -> Edge {
            if c == (a + 1) % n {
                self.marks[a]
            } else {
                Edge::Plain
            }
        };
        let out = &mut b.meshes[self.mesh].faces;
        for corners in faces {
            // Una cara con un vértice repetido (un polígono que se toca) no va.
            let mut unique: Vec<usize> = corners.iter().map(|&k| ids[k]).collect();
            unique.sort_unstable();
            unique.dedup();
            if unique.len() < corners.len() {
                continue;
            }
            let mut face = if corners.len() == 4 {
                Face::quad([
                    ids[corners[0]],
                    ids[corners[1]],
                    ids[corners[2]],
                    ids[corners[3]],
                ])
            } else {
                Face::triangle([ids[corners[0]], ids[corners[1]], ids[corners[2]]])
            };
            for e in 0..corners.len() {
                let edge = border(corners[e], corners[(e + 1) % corners.len()]);
                face.line |= u8::from(edge != Edge::Plain) << e;
                face.seam |= u8::from(edge == Edge::Seam) << e;
            }
            out.push(face);
        }
    }
}

/// Las caras de un polígono plano con giro antihorario (índices de sus
/// puntos): en cuadriláteros si es convexo y en triángulos (corte de orejas)
/// si no. Ninguna queda sin área: la que pondrían tres puntos en línea sobre
/// una esquina viva juntaría las dos paredes, y se sombrearían como una.
fn faces(flat: &[P2]) -> Vec<Vec<usize>> {
    let n = flat.len();
    let convex = (0..n).all(|k| {
        let (a, c, d) = (flat[k], flat[(k + 1) % n], flat[(k + 2) % n]);
        (c[0] - a[0]) * (d[1] - c[1]) - (c[1] - a[1]) * (d[0] - c[0]) >= -1e-12
    });
    // Lo que ocupa una cara frente al cuadrado de su largo.
    let solid = |face: &[usize]| {
        let pts: Vec<P2> = face.iter().map(|&k| flat[k]).collect();
        let span = |q: &P2| (q[0] - pts[0][0]).hypot(q[1] - pts[0][1]);
        let long = pts.iter().map(span).fold(0.0, f64::max);
        area2(&pts).abs() > 1e-9 * long * long
    };
    if convex {
        // Un abanico desde el primer punto que no deja caras sin área.
        let fan = |start: usize| -> Vec<Vec<usize>> {
            let at = |k: usize| (start + k) % n;
            (1..n - 1)
                .step_by(2)
                .map(|k| match k + 2 < n {
                    true => vec![at(0), at(k), at(k + 1), at(k + 2)],
                    false => vec![at(0), at(k), at(k + 1)],
                })
                .collect()
        };
        if let Some(out) = (0..n).map(fan).find(|f| f.iter().all(|f| solid(f))) {
            return out;
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    // Corte de orejas.
    let mut left: Vec<usize> = (0..n).collect();
    let mut guard = 0;
    while left.len() > 3 && guard < 10 * n {
        guard += 1;
        let m = left.len();
        let mut clipped = false;
        for k in 0..m {
            let (i0, i1, i2) = (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
            let (a, c, d) = (flat[i0], flat[i1], flat[i2]);
            if cross_2d(a, c, d) <= 1e-14 {
                continue;
            }
            let blocked = left.iter().any(|&j| {
                if j == i0 || j == i1 || j == i2 {
                    return false;
                }
                let p = flat[j];
                cross_2d(a, c, p) > -1e-14
                    && cross_2d(c, d, p) > -1e-14
                    && cross_2d(d, a, p) > -1e-14
            });
            // Ni deja en línea lo que queda.
            let rest: Vec<usize> = left.iter().copied().filter(|&j| j != i1).collect();
            if blocked || !solid(&rest) {
                continue;
            }
            out.push(vec![i0, i1, i2]);
            left.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if left.len() == 3 {
        out.push(vec![left[0], left[1], left[2]]);
    } else if left.len() > 3 {
        // Un polígono degenerado: abanico.
        for k in 1..left.len() - 1 {
            out.push(vec![left[0], left[k], left[k + 1]]);
        }
    }
    out
}

/// Las caras de un polígono plano (`flat`, con giro antihorario) en
/// triángulos (los cuadriláteros por su diagonal desde el primer punto),
/// con las diagonales (no las aristas del polígono) giradas hasta que ningún
/// triángulo tenga dentro de su círculo el punto opuesto de su vecino:
/// Delaunay, sin caras angostas donde el polígono lo permite.
fn delaunay(flat: &[P2], faces: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let n = flat.len();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for face in &faces {
        for k in 1..face.len() - 1 {
            tris.push([face[0], face[k], face[k + 1]]);
        }
    }
    let side = |a: usize, c: usize| c == (a + 1) % n || a == (c + 1) % n;
    // El punto `d` cae dentro del círculo de `a`, `c`, `e` (antihorario).
    let incircle = |a: P2, c: P2, e: P2, d: P2| {
        let (ax, ay) = (a[0] - d[0], a[1] - d[1]);
        let (cx, cy) = (c[0] - d[0], c[1] - d[1]);
        let (ex, ey) = (e[0] - d[0], e[1] - d[1]);
        (ax * ax + ay * ay) * (cx * ey - cy * ex) - (cx * cx + cy * cy) * (ax * ey - ay * ex)
            + (ex * ex + ey * ey) * (ax * cy - ay * cx)
    };
    let scale = flat
        .iter()
        .map(|p| p[0].abs().max(p[1].abs()))
        .fold(0.0, f64::max)
        .max(1e-9);
    let tolerance = 1e-12 * scale.powi(4);
    for _ in 0..4 * n * n {
        let mut owner: HashMap<(usize, usize), Vec<usize>> = HashMap::default();
        for (i, t) in tris.iter().enumerate() {
            for k in 0..3 {
                let (a, c) = (t[k], t[(k + 1) % 3]);
                owner.entry((a.min(c), a.max(c))).or_default().push(i);
            }
        }
        let mut edges: Vec<(usize, usize)> = owner.keys().copied().collect();
        edges.sort_unstable();
        let flip = edges.into_iter().find_map(|(a, c)| {
            let &[i, j] = owner[&(a, c)].as_slice() else {
                return None;
            };
            if side(a, c) {
                return None;
            }
            let apex = |t: [usize; 3]| t.into_iter().find(|&k| k != a && k != c);
            let (p, q) = (apex(tris[i])?, apex(tris[j])?);
            // a, c, p antihorario; q al otro lado de a–c.
            let (a, c) = if cross_2d(flat[a], flat[c], flat[p]) > 0.0 {
                (a, c)
            } else {
                (c, a)
            };
            let convex = cross_2d(flat[a], flat[q], flat[p]) > 0.0
                && cross_2d(flat[q], flat[c], flat[p]) > 0.0;
            (convex && incircle(flat[a], flat[c], flat[p], flat[q]) > tolerance).then_some((
                i,
                j,
                [a, q, p],
                [q, c, p],
            ))
        });
        let Some((i, j, first, second)) = flip else {
            break;
        };
        tris[i] = first;
        tris[j] = second;
    }
    tris.into_iter().map(|t| t.to_vec()).collect()
}

/// Las caras de un polígono plano (`flat`, con giro antihorario) en
/// triángulos por corte de orejas, siempre la de diagonal más corta: un
/// pliegue que no se puede evitar queda en la arista más corta posible.
fn short_ears(flat: &[P2]) -> Vec<Vec<usize>> {
    let n = flat.len();
    let mut left: Vec<usize> = (0..n).collect();
    let mut out: Vec<Vec<usize>> = Vec::new();
    while left.len() > 3 {
        let m = left.len();
        let ear = (0..m)
            .filter(|&k| {
                let (i0, i1, i2) = (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
                let (a, c, d) = (flat[i0], flat[i1], flat[i2]);
                cross_2d(a, c, d) > 1e-14
                    && !left.iter().any(|&j| {
                        j != i0
                            && j != i1
                            && j != i2
                            && cross_2d(a, c, flat[j]) > -1e-14
                            && cross_2d(c, d, flat[j]) > -1e-14
                            && cross_2d(d, a, flat[j]) > -1e-14
                    })
            })
            .min_by(|&x, &y| {
                let span = |k: usize| {
                    let (a, d) = (flat[left[(k + m - 1) % m]], flat[left[(k + 1) % m]]);
                    (d[0] - a[0]).hypot(d[1] - a[1])
                };
                span(x).total_cmp(&span(y))
            });
        let Some(k) = ear else {
            break;
        };
        out.push(vec![left[(k + m - 1) % m], left[k], left[(k + 1) % m]]);
        left.remove(k);
    }
    // Sin oreja (un polígono degenerado): abanico, como `faces`.
    for k in 1..left.len() - 1 {
        out.push(vec![left[0], left[k], left[k + 1]]);
    }
    out
}

/// Grupo de suavizado de las piezas.
pub(super) const PART: u32 = 14;

/// Caja de aristas redondeadas con radio `r` (m); sin radio, de aristas
/// vivas. Sus esquinas y bordes llevan línea.
pub(super) fn rounded_box(
    b: &mut Builder,
    rgb: [u8; 3],
    x: [f64; 2],
    y: [f64; 2],
    z: [f64; 2],
    r: f64,
) {
    let (lo_x, hi_x) = (x[0].min(x[1]), x[0].max(x[1]));
    let (lo_y, hi_y) = (y[0].min(y[1]), y[0].max(y[1]));
    let (lo_z, hi_z) = (z[0].min(z[1]), z[0].max(z[1]));
    let r = r
        .min((hi_x - lo_x) * 0.4)
        .min((hi_y - lo_y) * 0.4)
        .min((hi_z - lo_z) * 0.4);
    // Un radio de menos de 3 cm apenas se lee: arista viva (y pocos
    // vértices).
    if r < 0.03 {
        b.cuboid(rgb, [lo_x, hi_x], [lo_y, hi_y], [lo_z, hi_z]);
        return;
    }
    let w = (hi_y - lo_y) * 0.5;
    let mut hull = Hull::new(Half::rect([lo_x, hi_x], w, [r, r]), [lo_z, hi_z], rgb, rgb);
    hull.round = [r, r, r];
    hull.round_bottom = r;
    hull.floor = true;
    hull.offset = (lo_y + hi_y) * 0.5;
    hull.corner_step = 30f64.to_radians();
    hull.spacing = 0.6;
    hull.build(b);
}

/// Base ortonormal perpendicular a `d`.
fn frame_of(d: Point3) -> (Point3, Point3) {
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-12);
    let d = d.map(|c| c / l);
    let pick = if d[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cross = |a: Point3, c: Point3| -> Point3 {
        [
            a[1] * c[2] - a[2] * c[1],
            a[2] * c[0] - a[0] * c[2],
            a[0] * c[1] - a[1] * c[0],
        ]
    };
    let u = cross(d, pick);
    let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = u.map(|c| c / lu);
    (u, cross(d, u))
}

/// Cuerpo de revolución alrededor del eje de `origin` a `origin + axis`:
/// `profile` da (avance en m sobre el eje, radio) de un extremo al otro; un
/// radio cero cierra en punta. Superficie suave; una arista viva entre dos
/// tramos (más de 50 grados) queda visible.
pub(super) fn lathe(
    b: &mut Builder,
    rgb: [u8; 3],
    origin: Point3,
    axis: Point3,
    profile: &[(f64, f64)],
    sides: usize,
    group: u32,
) {
    let l = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if l < 1e-12 || profile.len() < 2 {
        return;
    }
    let d = axis.map(|c| c / l);
    let (u, v) = frame_of(d);
    let ring = |(t, r): (f64, f64)| -> Vec<Point3> {
        (0..sides)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / sides as f64;
                let (s, c) = a.sin_cos();
                std::array::from_fn(|i| origin[i] + d[i] * t + (u[i] * c + v[i] * s) * r)
            })
            .collect()
    };
    let rings: Vec<Vec<Point3>> = profile.iter().map(|&q| ring(q)).collect();
    for w in rings.windows(2).zip(profile.windows(2)) {
        let ((a, c), (pa, pc)) = ((&w.0[0], &w.0[1]), (w.1[0], w.1[1]));
        for k in 0..sides {
            let j = (k + 1) % sides;
            // Avanzando sobre el eje, el giro de u a v deja la normal hacia
            // fuera con este orden.
            let mut quad = vec![a[k], a[j], c[j], c[k]];
            if pc.0 < pa.0 {
                quad.reverse();
            }
            emit(b, rgb, &quad, &[false; 4], group);
        }
    }
    // Tapas planas en los extremos con radio.
    let (first, last) = (profile[0], profile[profile.len() - 1]);
    if first.1 > 1e-9 {
        let mut cap = rings[0].clone();
        if last.0 > first.0 {
            cap.reverse();
        }
        emit(b, rgb, &cap, &vec![false; sides], group + 100);
    }
    if last.1 > 1e-9 {
        let mut cap = rings[rings.len() - 1].clone();
        if last.0 < first.0 {
            cap.reverse();
        }
        emit(b, rgb, &cap, &vec![false; sides], group + 100);
    }
}

/// Tubo (cilindro) de `from` a `to`, de radio `r`, con tapas.
pub(super) fn tube(b: &mut Builder, rgb: [u8; 3], from: Point3, to: Point3, r: f64, sides: usize) {
    let d: Point3 = std::array::from_fn(|i| to[i] - from[i]);
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    lathe(b, rgb, from, d, &[(0.0, r), (l, r)], sides, PART);
}

/// Banda curva (un guardabarros): la sección `[r0, r1]` (radios, m) por
/// `[y0, y1]` barrida alrededor del eje y por (`cx`, `cz`), de `from` a `to`
/// (ángulos en radianes desde +x hacia arriba, en el plano x–z).
#[allow(clippy::too_many_arguments)]
pub(super) fn arc_band(
    b: &mut Builder,
    rgb: [u8; 3],
    (cx, cz): (f64, f64),
    [r0, r1]: [f64; 2],
    [y0, y1]: [f64; 2],
    from: f64,
    to: f64,
    steps: usize,
) {
    let at = |a: f64, r: f64, y: f64| -> Point3 { [cx + r * a.cos(), y, cz + r * a.sin()] };
    let angles: Vec<f64> = (0..=steps)
        .map(|k| from + (to - from) * k as f64 / steps as f64)
        .collect();
    // Las cuatro caras de la sección, cada una suave a lo largo del arco.
    let section = [(r1, y0), (r1, y1), (r0, y1), (r0, y0)];
    for side in 0..4 {
        let (p, q) = (section[side], section[(side + 1) % 4]);
        for w in angles.windows(2) {
            let mut quad = vec![
                at(w[0], p.0, p.1),
                at(w[0], q.0, q.1),
                at(w[1], q.0, q.1),
                at(w[1], p.0, p.1),
            ];
            if to < from {
                quad.reverse();
            }
            emit(b, rgb, &quad, &[false; 4], PART + 1 + side as u32);
        }
    }
    // Tapas en los extremos.
    for (k, &a) in [from, to].iter().enumerate() {
        let mut cap: Vec<Point3> = section.iter().map(|&(r, y)| at(a, r, y)).collect();
        if (k == 0) == (to > from) {
            cap.reverse();
        }
        emit(b, rgb, &cap, &[false; 4], PART + 5);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::{
        library::builtin,
        model_3d::{face_normal, finish, VehicleModel},
    };

    thread_local! {
        /// Los cascos que se construyen mientras se registran (`hulls_of`).
        static BUILT: RefCell<Option<Vec<Hull>>> = const { RefCell::new(None) };
    }

    thread_local! {
        /// Cortes exactos que usó `clip` mientras se cuentan.
        static EXACT: RefCell<usize> = const { RefCell::new(0) };
    }

    pub(super) fn note_exact() {
        EXACT.with(|e| *e.borrow_mut() += 1);
    }

    pub(super) fn record(hull: &Hull) {
        BUILT.with(|b| {
            if let Some(list) = b.borrow_mut().as_mut() {
                list.push(hull.clone());
            }
        });
    }

    /// Los cascos que construye `f`.
    fn hulls_of(f: impl FnOnce()) -> Vec<Hull> {
        BUILT.with(|b| *b.borrow_mut() = Some(Vec::new()));
        f();
        BUILT.with(|b| b.borrow_mut().take().unwrap_or_default())
    }

    fn segment_distance(p: Point3, a: Point3, b: Point3) -> f64 {
        let e: Point3 = std::array::from_fn(|i| b[i] - a[i]);
        let w: Point3 = std::array::from_fn(|i| p[i] - a[i]);
        let l2: f64 = e.iter().map(|c| c * c).sum();
        let t = if l2 > 0.0 {
            (w.iter().zip(&e).map(|(a, b)| a * b).sum::<f64>() / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (0..3)
            .map(|i| (w[i] - e[i] * t).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// Arista que se dibuja en el lado izquierdo del casco (puntas sin
    /// hundir) y cuánto se aparta (m) de los bordes de su celda y de los
    /// contornos de las regiones que la recortan.
    struct Drawn {
        from: Point3,
        to: Point3,
        off: f64,
        /// Arista del borde de un trozo (no una diagonal de su
        /// triangulación).
        border: bool,
        /// Cuánto se quiebran en ella (grados) sus dos caras, ya hundidas (0 si
        /// el color termina ahí).
        bend: f64,
    }

    /// Los trozos del casco en ambos lados, como los recorta `build`, con su
    /// celda y si van en el lado izquierdo.
    #[allow(clippy::type_complexity)]
    fn pieces_of(hull: &Hull) -> (Vec<Cell>, Vec<Piece>, Vec<(usize, bool)>) {
        let (_, cells, _) = hull.cells();
        let mut all: Vec<Piece> = Vec::new();
        let mut owner: Vec<(usize, bool)> = Vec::new();
        for (i, cell) in cells.iter().enumerate() {
            for (piece, left) in cut_sides(&hull.fields, cell, hull.paint) {
                all.push(piece);
                owner.push((i, left));
            }
        }
        (cells, all, owner)
    }

    /// Hunde los trozos y los devuelve como estaban justo antes.
    fn sunk(pieces: &mut [Piece]) -> Vec<Piece> {
        let before = sink_pieces(pieces, &mut []);
        let plan = |(p, v): (&Piece, Option<Vec<Point3>>)| Piece {
            v: v.unwrap_or_else(|| p.v.clone()),
            ..p.clone()
        };
        pieces.iter().zip(before).map(plan).collect()
    }

    /// Las aristas que el casco dibuja en su lado izquierdo, como las ve OCS
    /// (no dibuja la arista entre dos caras a menos de 1 grado), con lo que
    /// se apartan de lo que hay en su celda: sus cuatro bordes y los
    /// contornos de las regiones que la recortan.
    fn drawn_edges(hull: &Hull) -> Vec<Drawn> {
        let (cells, mut all, owner) = pieces_of(hull);
        let flat = sunk(&mut all);
        let mut borders: HashSet<([u64; 3], [u64; 3])> = HashSet::default();
        for p in &flat {
            for k in 0..p.v.len() {
                let (a, c) = (key(p.v[k]), key(p.v[(k + 1) % p.v.len()]));
                borders.insert((a.min(c), a.max(c)));
            }
        }
        let mut back: HashMap<[u64; 3], Point3> = HashMap::default();
        for (p, q) in flat.iter().zip(&all) {
            for (a, b) in p.v.iter().zip(&q.v) {
                back.insert(key(*b), *a);
            }
        }
        let mut b = Builder::default();
        let mut faces: Vec<Vec<(usize, bool)>> = Vec::new();
        for ((p, &o), plan) in all.iter().zip(&owner).zip(&flat) {
            let Some(rgb) = p.paint else { continue };
            let edges: Vec<Edge> = p.e.iter().map(|&e| edge_of(e)).collect();
            let mesh = b.mesh(rgb);
            let before = b.meshes[mesh].faces.len();
            emit_piece(&mut b, rgb, &p.v, &plan.v, &edges, p.group);
            if faces.len() <= mesh {
                faces.resize(mesh + 1, Vec::new());
            }
            let added = b.meshes[mesh].faces.len() - before;
            faces[mesh].extend(std::iter::repeat_n(o, added));
        }
        let cos1 = 1f64.to_radians().cos();
        let mut out = Vec::new();
        for (m, mesh) in b.meshes.iter_mut().enumerate() {
            finish(mesh);
            let normals: Vec<Point3> = mesh
                .faces
                .iter()
                .map(|f| face_normal(f, &mesh.vertices))
                .collect();
            let mut uses: HashMap<(usize, usize), Vec<usize>> = HashMap::default();
            for (f, face) in mesh.faces.iter().enumerate() {
                let ids = face.indices();
                for k in 0..ids.len() {
                    let (a, c) = (ids[k], ids[(k + 1) % ids.len()]);
                    uses.entry((a.min(c), a.max(c))).or_default().push(f);
                }
            }
            // Por la posición de sus puntas: `finish` separa los dos lados de un
            // pliegue.
            let mut sides: HashMap<([u64; 3], [u64; 3]), Vec<Point3>> = HashMap::default();
            for (face, n) in mesh.faces.iter().zip(&normals) {
                let ids = face.indices();
                for k in 0..ids.len() {
                    let ends = [ids[k], ids[(k + 1) % ids.len()]];
                    let [a, c] = ends.map(|v| key(mesh.vertices[v]));
                    sides.entry((a.min(c), a.max(c))).or_default().push(*n);
                }
            }
            for (f, face) in mesh.faces.iter().enumerate() {
                let (cell, left) = faces[m][f];
                if !left {
                    continue;
                }
                let ids = face.indices();
                for k in 0..ids.len() {
                    if !face.edge_visible(k) {
                        continue;
                    }
                    let (a, c) = (ids[k], ids[(k + 1) % ids.len()]);
                    if let [f0, f1] = uses[&(a.min(c), a.max(c))][..] {
                        let (n0, n1) = (normals[f0], normals[f1]);
                        if (n0[0] * n1[0] + n0[1] * n1[1] + n0[2] * n1[2]).abs() >= cos1 {
                            continue;
                        }
                    }
                    let (p, q) = (back[&key(mesh.vertices[a])], back[&key(mesh.vertices[c])]);
                    let samples = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| mix(p, q, t));
                    let owner = &cells[cell];
                    let grid = (0..4)
                        .map(|e| {
                            let (g0, g1) = (owner.c[e], owner.c[(e + 1) % 4]);
                            samples
                                .iter()
                                .map(|&s| segment_distance(s, g0, g1))
                                .fold(0.0, f64::max)
                        })
                        .fold(f64::INFINITY, f64::min);
                    let contour = hull
                        .fields
                        .iter()
                        .filter(|f| owner.applies(f.view))
                        .map(|f| {
                            samples
                                .iter()
                                .map(|&s| distance_to(&f.poly, view_of(f.view, s)))
                                .fold(0.0, f64::max)
                        })
                        .fold(f64::INFINITY, f64::min);
                    let (kp, kq) = (key(p), key(q));
                    let [sa, sc] = [a, c].map(|v| key(mesh.vertices[v]));
                    let bend = match sides[&(sa.min(sc), sa.max(sc))][..] {
                        [n0, n1] => dot(n0, n1).clamp(-1.0, 1.0).acos().to_degrees(),
                        _ => 0.0,
                    };
                    out.push(Drawn {
                        from: p,
                        to: q,
                        off: grid.min(contour),
                        border: borders.contains(&(kp.min(kq), kp.max(kq))),
                        bend,
                    });
                }
            }
        }
        out
    }

    /// Celda plana del costado (en y = 1), de `x` por `z`.
    fn wall(x: [f64; 2], z: [f64; 2]) -> Cell {
        let y = 1.0;
        Cell {
            c: [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ],
            e: [PLAIN; 4],
            zone: Zone::Side,
            roof: false,
            group: WALL,
        }
    }

    const BASE: [u8; 3] = [200, 200, 200];
    const RED: [u8; 3] = [200, 40, 40];
    const BLUE: [u8; 3] = [40, 40, 200];

    /// Los trozos de la celda recortada por las regiones (de pintura en la
    /// vista del costado) y el área (m²) de cada color.
    fn painted(cell: &Cell, regions: &[([u8; 3], Vec<P2>)]) -> HashMap<[u8; 3], f64> {
        let fields: Vec<Field> = regions
            .iter()
            .map(|(rgb, poly)| Field::new(Effect::Paint(*rgb), View::Side, poly.clone(), 0.0))
            .collect();
        let mut pieces = Vec::new();
        cut(&fields, cell, BASE, &mut pieces);
        let mut out: HashMap<[u8; 3], f64> = HashMap::default();
        for p in &pieces {
            *out.entry(p.paint.unwrap()).or_default() += area(&p.v);
        }
        out
    }

    /// Área (m²) del contorno dentro del rectángulo `x` por `z`
    /// (Sutherland-Hodgman).
    fn clipped_area(poly: &[P2], x: [f64; 2], z: [f64; 2]) -> f64 {
        let mut out = poly.to_vec();
        for (axis, value, above) in [
            (0, x[0], true),
            (0, x[1], false),
            (1, z[0], true),
            (1, z[1], false),
        ] {
            let keep = |p: P2| (p[axis] >= value) == above;
            let input = std::mem::take(&mut out);
            for i in 0..input.len() {
                let (a, b) = (input[i], input[(i + 1) % input.len()]);
                if keep(a) {
                    out.push(a);
                }
                if keep(a) != keep(b) {
                    let t = (value - a[axis]) / (b[axis] - a[axis]);
                    out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                }
            }
        }
        area2(&out).abs()
    }

    /// El fin de la esquina redondeada de un faro cae a 3,8 micras bajo el
    /// borde de arriba de la celda, junto al corte de su costado. Ese punto
    /// cae en el borde de la celda, pero el tramo del contorno sigue en
    /// ella: la esquina sigue el contorno, no una cuerda. Del área solo falta
    /// la astilla entre el corte y ese punto (que es el corte): 4e-9 m².
    #[test]
    fn a_contour_point_beside_a_cut_keeps_the_rounded_corner() {
        let (x, z) = ([0.4856, 0.9711], [0.475, 0.6300038]);
        let lamp = rounded_rect([0.735, 1.2383], [0.568, 0.812], 0.062);
        let area = painted(&wall(x, z), &[(RED, lamp.clone())]);
        let expected = clipped_area(&lamp, x, z);
        assert!(
            (area[&RED] - expected).abs() < 1e-8,
            "{} m², no {expected} m²",
            area[&RED]
        );
    }

    /// Una región entra a la celda por una arista y sale por la misma, con
    /// las dos puntas de la arista fuera (y las cuatro esquinas de la celda
    /// fuera): también la corta.
    #[test]
    fn a_region_that_pokes_through_one_edge_is_cut_there() {
        let (x, z) = ([0.0, 1.0], [0.0, 1.0]);
        let frame = rounded_rect([0.3, 1.2], [0.2, 0.6], 0.05);
        let area = painted(&wall(x, z), &[(RED, frame.clone())]);
        let expected = clipped_area(&frame, x, z);
        let red = area.get(&RED).copied().unwrap_or(0.0);
        assert!((red - expected).abs() < 1e-9, "{red} m², no {expected} m²");
    }

    /// Dos contornos en una celda: el segundo se corta contra el trozo que
    /// dejó el primero. Su tramo que pasa por la región del primero cae en
    /// la celda, pero no en ese trozo.
    #[test]
    fn a_second_outline_is_cut_against_the_piece_the_first_left() {
        let (x, z) = ([0.0, 1.0], [0.0, 1.0]);
        let first = rounded_rect([0.4, 2.0], [0.4, 2.0], 0.0);
        let second = rounded_rect([0.2, 0.6], [0.2, 0.6], 0.0);
        let area = painted(&wall(x, z), &[(RED, first), (BLUE, second)]);
        for (rgb, expected) in [(BLUE, 0.16), (RED, 0.32), (BASE, 0.52)] {
            assert!(
                (area[&rgb] - expected).abs() < 1e-9,
                "{rgb:?}: {} m², no {expected}",
                area[&rgb]
            );
        }
    }

    /// El borde de arriba de una región va justo por el borde de arriba de
    /// la celda y su esquina cae en él: la esquina queda, `MARGIN` dentro de
    /// la celda (la vecina no tiene ese punto en su borde), y no una cuerda.
    /// Lo pintado es el rectángulo de 0,6 m² menos el triángulo entre la
    /// esquina metida y el borde.
    #[test]
    fn a_region_edge_along_the_cell_border_keeps_its_corner() {
        let (x, z) = ([0.0, 1.0], [0.0, 1.0]);
        let band = rounded_rect([-0.5, 0.6], [-0.5, 1.0], 0.0);
        let area = painted(&wall(x, z), &[(RED, band)]);
        let expected = 0.6 - 0.5 * 0.6 * MARGIN;
        assert!(
            (area[&RED] - expected).abs() < 1e-9,
            "{} m², no {expected} m²",
            area[&RED]
        );
    }

    /// Un contorno que entra y sale por el borde de arriba de la celda y se
    /// mete 5 mm en ella la corta por el contorno, aunque sus cruces no
    /// salgan del lado de las esquinas (todas quedan fuera).
    #[test]
    fn a_shallow_dip_through_one_edge_is_cut_by_the_contour() {
        let (x, z) = ([0.0, 1.0], [0.0, 1.0]);
        let poly = vec![[0.3, 1.2], [0.5, 0.995], [0.7, 1.2], [0.7, 1.5], [0.3, 1.5]];
        let area = painted(&wall(x, z), &[(RED, poly.clone())]);
        let expected = clipped_area(&poly, x, z);
        let red = area.get(&RED).copied().unwrap_or(0.0);
        assert!(
            expected > 2e-5 && (red - expected).abs() < 1e-11,
            "{red} m², no {expected} m²"
        );
    }

    /// El borde de abajo de un panel de esquinas redondeadas va bajo el borde
    /// que comparten dos celdas: 0,05 mm (un roce largo, como el de un panel
    /// sobre un parachoques) o 5 mm. Las dos celdas lo cortan igual, en
    /// cualquier lugar del borde: tienen los mismos puntos en él (ningún
    /// vértice suelto) y la de arriba se pinta hasta él (lo del panel en
    /// ella, exacto). La de abajo pinta lo del panel en ella: exacto a 5 mm;
    /// del roce, una astilla que no pasa del borde ni de los dos cruces (su
    /// hondo, que pone `MARGIN`, la prueba no lo mira).
    #[test]
    fn a_contour_that_grazes_a_shared_edge_is_cut_alike_in_both_cells() {
        let below = wall([0.0, 1.0], [0.0, 1.0]);
        let above = wall([0.0, 1.0], [1.0, 2.0]);
        let total = |pieces: &[Vec<Point3>]| pieces.iter().map(|v| area(v)).sum::<f64>();
        for (depth, cx) in [
            (0.5 * FAITHFUL, 0.5),
            (0.5 * FAITHFUL, 0.25),
            (0.005, 0.5),
            (0.005, 0.25),
        ] {
            let case = format!("{depth} m bajo el borde, en x = {cx}");
            let panel = rounded_rect([cx - 0.2, cx + 0.2], [1.0 - depth, 2.5], 0.05);
            let field = Field::new(Effect::Paint(RED), View::Side, panel.clone(), 0.0);
            let (mut red, mut on_edge) = (Vec::new(), Vec::new());
            for cell in [&below, &above] {
                let mut pieces = Vec::new();
                cut(std::slice::from_ref(&field), cell, BASE, &mut pieces);
                red.push(
                    pieces
                        .iter()
                        .filter(|p| p.paint == Some(RED))
                        .map(|p| p.v.clone())
                        .collect::<Vec<_>>(),
                );
                let mut xs: Vec<f64> = pieces
                    .iter()
                    .flat_map(|p| &p.v)
                    .filter(|q| q[2] == 1.0)
                    .map(|q| q[0])
                    .collect();
                xs.sort_by(f64::total_cmp);
                xs.dedup();
                on_edge.push(xs);
            }
            assert_eq!(on_edge[0].len(), 4, "{case}: las esquinas y los dos cruces");
            assert_eq!(on_edge[0], on_edge[1], "{case}");
            let expected = clipped_area(&panel, [0.0, 1.0], [1.0, 2.0]);
            let painted = total(&red[1]);
            assert!(
                (painted - expected).abs() < 1e-11,
                "{case}: {painted} m², no {expected} m²"
            );
            let crossings = on_edge[0][1]..=on_edge[0][2];
            let sliver = total(&red[0]);
            assert!(
                sliver > 0.0
                    && red[0]
                        .iter()
                        .flatten()
                        .all(|q| q[2] <= 1.0 && crossings.contains(&q[0])),
                "{case}: {sliver} m²"
            );
            if depth > FAITHFUL {
                let expected = clipped_area(&panel, [0.0, 1.0], [0.0, 1.0]);
                assert!(
                    (sliver - expected).abs() < 1e-11,
                    "{case}: {sliver} m², no {expected} m²"
                );
            }
        }
    }

    /// Un contorno que pasa justo por una esquina de la celda no hace ahí un
    /// cruce de ninguna de sus dos aristas: la esquina queda del lado que
    /// dice `Field::contains`, como antes del corte exacto, y el corte no
    /// pasa al exacto. Un rombo que solo toca la esquina deja la celda tal
    /// cual; un triángulo cuyo borde es la diagonal de la celda (por dos
    /// esquinas) la parte en dos mitades.
    #[test]
    fn a_contour_through_a_cell_corner_is_not_a_crossing() {
        let cell = wall([0.0, 1.0], [0.0, 1.0]);
        EXACT.with(|e| *e.borrow_mut() = 0);
        let rhombus = vec![[1.0, 1.0], [1.5, 1.5], [1.0, 2.0], [0.5, 1.5]];
        let field = Field::new(Effect::Paint(RED), View::Side, rhombus, 0.0);
        let mut pieces = Vec::new();
        cut(&[field], &cell, BASE, &mut pieces);
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].paint, Some(BASE));
        assert_eq!(pieces[0].v, cell.c.to_vec());
        let half = vec![[-1.0, -1.0], [2.0, 2.0], [2.0, -1.0]];
        let area = painted(&cell, &[(RED, half)]);
        assert!((area[&RED] - 0.5).abs() < 1e-9, "{} m²", area[&RED]);
        assert!((area[&BASE] - 0.5).abs() < 1e-9, "{} m²", area[&BASE]);
        assert_eq!(EXACT.with(|e| *e.borrow()), 0);
    }

    /// Una celda de 10 micras de ancho (una astilla) cruzada por una región
    /// que la entra y sale por sus dos costados se corta sin perder ni
    /// repetir área.
    #[test]
    fn a_sliver_cell_is_cut_without_losing_area() {
        let (x, z) = ([0.5, 0.50001], [0.0, 1.0]);
        let lamp = rounded_rect([0.2, 0.8], [0.3, 0.7], 0.05);
        let area = painted(&wall(x, z), &[(RED, lamp.clone())]);
        let expected = clipped_area(&lamp, x, z);
        let red = area.get(&RED).copied().unwrap_or(0.0);
        assert!((red - expected).abs() < 1e-12, "{red} m², no {expected} m²");
        assert!((red + area[&BASE] - 1e-5).abs() < 1e-15);
    }

    /// Un contorno que se cruza consigo mismo (una esquina cóncava agrandada
    /// por `grow` puede hacerlo) arma trozos que se solapan: `exact` no los
    /// da y queda el corte de antes, por cuerdas entre los cortes. Sus trozos
    /// solo tienen puntos del borde de la celda y la cubren una sola vez.
    #[test]
    fn a_self_crossing_outline_keeps_the_chord_cut() {
        let cell = wall([0.0, 1.0], [0.0, 1.0]);
        let eight = vec![[0.5, -0.5], [0.5, 1.5], [1.5, 0.5], [-0.5, 0.5]];
        let field = Field::new(Effect::Paint(RED), View::Side, eight, 0.0);
        let piece = Piece {
            v: cell.c.to_vec(),
            e: cell.e.to_vec(),
            paint: Some(BASE),
            sink: 0.0,
            group: WALL,
        };
        let inside: Vec<bool> = piece
            .v
            .iter()
            .map(|p| field.contains(view_of(field.view, *p)))
            .collect();
        assert!(exact(&piece, &field, &cell, PLAIN, &inside).is_none());
        let (inner, outer) = clip(&piece, &field, &cell, PLAIN);
        assert!(!inner.is_empty() && !outer.is_empty());
        let total: f64 = inner.iter().chain(&outer).map(|p| area(&p.v)).sum();
        assert!((total - 1.0).abs() < 1e-12, "{total}");
        let border = |q: &Point3| q[0].min(1.0 - q[0]).min(q[2]).min(1.0 - q[2]) < 1e-12;
        assert!(inner.iter().chain(&outer).all(|p| p.v.iter().all(border)));
    }

    /// Un punto de un vidrio que baja justo donde está un punto de otro
    /// trozo que no se mueve no los confunde: cada trozo guarda sus propios
    /// puntos de antes.
    #[test]
    fn sinking_keeps_each_piece_own_points() {
        let glass = Piece {
            v: vec![
                [0.0, 1.0, 0.0],
                [0.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, 0.0],
            ],
            e: vec![PLAIN; 4],
            paint: Some(BLUE),
            sink: 0.014,
            group: WALL,
        };
        let mut alone = vec![glass.clone()];
        sink_pieces(&mut alone, &mut []);
        let landing = alone[0].v[0];
        assert_ne!(landing, glass.v[0]);
        let plain = Piece {
            v: vec![landing, [-1.0, landing[1], 1.0], [-1.0, landing[1], 0.0]],
            e: vec![PLAIN; 3],
            paint: Some(BASE),
            sink: 0.0,
            group: WALL,
        };
        let mut pieces = vec![glass.clone(), plain.clone()];
        let before = sink_pieces(&mut pieces, &mut []);
        assert_eq!(pieces[0].v, alone[0].v);
        assert_eq!(pieces[1].v, plain.v);
        assert_eq!(before[0].as_deref(), Some(&glass.v[..]));
        assert_eq!(before[1], None);
    }

    /// Un tramo que cae entero delante o detrás del contorno, como puede en un
    /// vehículo guardado de otras medidas que las de su ficha, no da un casco: su
    /// cara delantera quedaría detrás de la trasera.
    #[test]
    fn a_stretch_off_the_outline_gives_no_hull() {
        for corner in [0.0, 0.3] {
            let half = Half::rect([1.0, 3.0], 1.2, [corner; 2]);
            let clipped = |from, to| half.clip_rounded(from, to, [0.0; 2]);
            assert_eq!(clipped(2.0, 4.0).map(|h| [h.x0, h.x1]), Some([2.0, 3.0]));
            assert_eq!(clipped(0.0, 2.0).map(|h| [h.x0, h.x1]), Some([1.0, 2.0]));
            assert!(clipped(0.0, 1.0).is_none() && clipped(3.0, 4.0).is_none());
            assert!(clipped(-1.0, 0.0).is_none() && clipped(5.0, 6.0).is_none());
        }
    }

    /// El borde recto de un vidrio, a 2 mm de una línea de la malla en que el
    /// vidrio dobla, baja derecho, empiece donde empiece cada trozo: el pie de la
    /// pantalla de un scooter quedaba en zigzag.
    #[test]
    fn a_straight_border_of_sunk_glass_stays_straight() {
        let glass = |corners: [(f64, f64); 4]| {
            let at = |(x, z)| [x, if z == 0.0 { 0.999 } else { 1.0 }, z];
            Piece {
                v: corners.map(at).to_vec(),
                e: vec![PLAIN; 4],
                paint: Some(BLUE),
                sink: 0.004,
                group: WALL,
            }
        };
        let mut pieces = vec![
            glass([(0.0, 0.0), (0.0, 0.002), (0.1, 0.002), (0.1, 0.0)]),
            glass([(0.2, 0.002), (0.2, 0.0), (0.1, 0.0), (0.1, 0.002)]),
            glass([(0.0, 0.002), (0.0, 0.1), (0.1, 0.1), (0.1, 0.002)]),
            glass([(0.1, 0.002), (0.1, 0.1), (0.2, 0.1), (0.2, 0.002)]),
        ];
        sink_pieces(&mut pieces, &mut []);
        let foot = [(0, 0), (0, 3), (1, 1)].map(|(p, k): (usize, usize)| pieces[p].v[k][2]);
        assert!(foot[0] != 0.0);
        assert!(foot.iter().all(|z| (z - foot[0]).abs() < 1e-12), "{foot:?}");
    }

    /// Un trozo pintado en el plano `y` = 1, por sus puntos `(x, z)`.
    fn upright(points: &[(f64, f64)], class: u8) -> Piece {
        Piece {
            v: points.iter().map(|&(x, z)| [x, 1.0, z]).collect(),
            e: vec![class; points.len()],
            paint: Some(BASE),
            sink: 0.0,
            group: WALL,
        }
    }

    /// La esquina de una región en el borde de la celda de al lado es también
    /// un punto de esa celda, y su arista conserva la clase en los dos tramos.
    #[test]
    fn a_corner_on_the_next_cell_border_is_its_point_too() {
        let mut pieces = vec![
            upright(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)], LINE),
            upright(&[(1.0, 0.0), (1.0, 0.4), (2.0, 0.4), (2.0, 0.0)], PLAIN),
            upright(&[(1.0, 0.4), (1.0, 1.0), (2.0, 1.0), (2.0, 0.4)], PLAIN),
        ];
        let others = pieces[1..].to_vec();
        stitch(&mut pieces);
        let expected = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.4), (1.0, 0.0)];
        let expected = upright(&expected, LINE);
        assert_eq!((&pieces[0].v, &pieces[0].e), (&expected.v, &expected.e));
        for (p, q) in pieces[1..].iter().zip(&others) {
            assert_eq!(p.v, q.v);
        }
    }

    /// Dos puntos a menos de un milímetro son uno solo, en todos los trozos.
    #[test]
    fn no_sliver_is_left_between_two_close_points() {
        let mut pieces = vec![
            upright(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)], PLAIN),
            upright(
                &[(1.0, 0.0), (1.0, 1.0), (1.0006, 1.0), (1.0006, 0.0)],
                PLAIN,
            ),
            upright(
                &[(1.0006, 0.0), (1.0006, 1.0), (2.0, 1.0), (2.0, 0.0)],
                PLAIN,
            ),
        ];
        sink_pieces(&mut pieces, &mut []);
        assert_eq!(pieces[0].v[2..], [pieces[2].v[1], pieces[2].v[0]]);
    }

    /// Los polígonos de un trozo, por sus puntos y cómo va cada arista.
    fn outlines_of(piece: Piece) -> Vec<Vec<(Point3, Edge)>> {
        let mut pieces = [piece];
        stitch(&mut pieces);
        let [p] = pieces;
        let edges: Vec<Edge> = p.e.iter().map(|&e| edge_of(e)).collect();
        let rings = outlines(&p.v, &edges).into_iter();
        let at = |ring: Vec<(usize, Edge)>| ring.iter().map(|&(k, e)| (p.v[k], e)).collect();
        rings.map(at).collect()
    }

    /// El borde de un trozo que va y vuelve por la misma línea, o a un pelo de
    /// ella, pierde esa púa; cada arista conserva su marca.
    #[test]
    fn a_zero_width_spur_leaves_the_outline() {
        for back in [0.0, 5e-5] {
            // De (0, 1) baja a la punta (0, −1) y vuelve a subir.
            let points = [(0.0, 1.0), (0.0, -1.0), (back, 2.0), (1.0, 2.0), (1.0, 1.0)];
            let mut piece = upright(&points, PLAIN);
            piece.e = vec![PLAIN, GROOVE, PLAIN, LINE, PLAIN];
            let square = [
                ([0.0, 1.0, 1.0], Edge::Seam),
                ([back, 1.0, 2.0], Edge::Plain),
                ([1.0, 1.0, 2.0], Edge::Line),
                ([1.0, 1.0, 1.0], Edge::Plain),
            ];
            assert_eq!(outlines_of(piece), [square]);
        }
    }

    /// Un trozo cuyo borde pasa dos veces por una línea, con cuerpo en los dos
    /// extremos de ella, queda en dos polígonos.
    #[test]
    fn a_piece_that_touches_itself_splits_there() {
        let points = [
            (0.0, 0.0),
            (0.0, 1.0),
            (0.0, 2.0),
            (1.0, 2.0),
            (1.0, 3.0),
            (0.0, 3.0),
            (0.0, 0.5),
            (-1.0, 0.5),
            (-1.0, 0.0),
        ];
        let found = outlines_of(upright(&points, PLAIN));
        let square = |[x, z]: [f64; 2], side: f64| {
            let near = |v: f64, a: f64| (a..=a + side).contains(&v);
            let inside = |q: &(Point3, Edge)| near(q.0[0], x) && near(q.0[2], z);
            found
                .iter()
                .any(|ring| ring.len() == 4 && ring.iter().all(inside))
        };
        // El cuadrado de abajo y el de arriba, sin el tramo que los une.
        assert_eq!(found.len(), 2);
        assert!(
            square([-1.0, 0.0], 1.0) && square([0.0, 2.0], 1.0),
            "{found:?}"
        );
    }

    /// Los polígonos de los trozos que se dibujan (`outlines`), hundidos y como
    /// estaban antes (`plans`).
    fn rings_of(pieces: &[Piece], plans: &[Piece]) -> Vec<(Vec<Point3>, Vec<Point3>)> {
        let mut out = Vec::new();
        for (p, plan) in pieces.iter().zip(plans).filter(|(p, _)| p.paint.is_some()) {
            for ring in outlines(&plan.v, &vec![Edge::Plain; p.v.len()]) {
                let at = |q: &Piece| ring.iter().map(|&(k, _)| q.v[k]).collect();
                out.push((at(p), at(plan)));
            }
        }
        out
    }

    /// Los vehículos con cascos de regiones (los de ficha pesada).
    fn heavy() -> Vec<crate::Vehicle> {
        builtin()
            .into_iter()
            .filter(|v| {
                super::super::spec::for_vehicle(v.catalogue_id()).is_some_and(|s| s.heavy.is_some())
            })
            .collect()
    }

    /// El corte exacto corre solo donde el de siempre no sigue el contorno: unas
    /// seis veces por vehículo con cascos de regiones. El tope deja lugar para
    /// fichas nuevas, no para que corra en cada celda (hay miles).
    #[test]
    fn exact_cuts_stay_few() {
        let vehicles = heavy();
        assert_eq!(vehicles.len(), 215);
        EXACT.with(|e| *e.borrow_mut() = 0);
        for v in &vehicles {
            VehicleModel::new(v).unwrap();
        }
        let cuts = EXACT.with(|e| *e.borrow());
        let n = vehicles.len();
        eprintln!("cortes exactos en los {n} vehículos pesados: {cuts}");
        assert!((1..=7 * n).contains(&cuts), "{cuts} cortes exactos en {n}");
    }

    /// Los modelos de los vehículos con cascos de regiones se arman, en
    /// promedio, en menos de 35 ms cada uno, y ninguno en más de 150 ms: el
    /// primer tope crece con la biblioteca, y el segundo ve a uno solo que se
    /// vuelva lento. Medidos uno por uno con la máquina en reposo, los 41 de
    /// antes de los de Austroads y de la RTS 18 sumaban 1,01 s: los 32 de
    /// antes del DG-2018 y del DNIT, 0,77 s, y ninguno de aquellos nueve
    /// pasaba de 31 ms; el más lento, el MH/B de AASHTO, tarda 83 ms.
    #[test]
    #[ignore = "tiempo: correr en release con --ignored"]
    fn heavy_models_build_fast() {
        let vehicles = heavy();
        let n = vehicles.len();
        let mut total = std::time::Duration::ZERO;
        let mut slowest = (std::time::Duration::ZERO, "");
        for v in &vehicles {
            let mut best = std::time::Duration::MAX;
            for _ in 0..3 {
                let t = std::time::Instant::now();
                VehicleModel::new(v).unwrap();
                best = best.min(t.elapsed());
            }
            total += best;
            if best > slowest.0 {
                slowest = (best, v.catalogue_id());
            }
        }
        let (slow, id) = slowest;
        eprintln!("{n} modelos pesados en {total:?}; el más lento, {id}: {slow:?}");
        let budget = std::time::Duration::from_millis(35) * n as u32;
        assert!(
            total < budget,
            "{total:?} en {n} vehículos (tope {budget:?})"
        );
        assert!(
            slow < std::time::Duration::from_millis(150),
            "{id}: {slow:?}"
        );
    }

    /// El burlete de la esquina de un vidrio (un trozo de un casco de la
    /// biblioteca): su borde de dentro baja 14 mm con el vidrio. Sus caras
    /// por corte de orejas dejan una casi sin ancho que se tumba, y su
    /// arista se vería; las caras del trozo no se pliegan. Sin hundir, las
    /// caras son las de siempre.
    #[test]
    fn a_seal_band_around_a_sunk_glass_corner_does_not_fold() {
        let (outer, inner) = (1.295, 1.281);
        let band = |sunk: f64| -> Vec<Point3> {
            let mut pts: Vec<Point3> = [
                (0.8184, 2.0000, sunk),
                (0.8184, 2.0200, outer),
                (0.6884, 2.0200, outer),
                (0.6683, 2.0168, outer),
                (0.6487, 2.0068, outer),
                (0.6332, 1.9913, outer),
                (0.6232, 1.9717, outer),
                (0.6200, 1.9516, outer),
                (0.6200, 1.8250, outer),
                (0.6400, 1.8250, sunk),
                (0.6400, 1.9500, sunk),
                (0.6424, 1.9654, sunk),
                (0.6495, 1.9794, sunk),
                (0.6606, 1.9904, sunk),
                (0.6745, 1.9975, sunk),
                (0.6900, 2.0000, sunk),
            ]
            .map(|(x, z, y)| [x, y, z])
            .to_vec();
            // El lado izquierdo, con la normal hacia fuera.
            pts.reverse();
            pts
        };
        let mut b = Builder::default();
        let (sunk, flat) = (band(inner), band(outer));
        let facet = Facet::new(&mut b, BASE, [&sunk, &flat], &[], WALL).unwrap();
        assert!(facet.folded(&faces(&facet.flat)) > 0.0);
        assert_eq!(facet.folded(&piece_faces(&facet)), 0.0);
        let facet = Facet::new(&mut b, BASE, [&flat, &flat], &[], WALL).unwrap();
        assert_eq!(piece_faces(&facet), faces(&facet.flat));
    }

    /// Los puntos del contorno de las costuras del lado izquierdo por donde no
    /// pasa ninguna línea, salvo los que caen en un hueco (un paso de rueda) o
    /// bajo una región que se pinta después (el burlete de una ventana).
    fn half_drawn(hull: &Hull, drawn: &[Drawn]) -> Vec<P2> {
        let (_, cells, _) = hull.cells();
        let mut out = Vec::new();
        for (i, f) in hull.fields.iter().enumerate() {
            if f.effect != Effect::Seam || f.hand < 0.0 {
                continue;
            }
            let lines: Vec<[P2; 2]> = drawn
                .iter()
                .map(|d| [d.from, d.to].map(|p| view_of(f.view, p)))
                .collect();
            let covered = |at: P2| {
                hull.fields.iter().enumerate().any(|(j, g)| {
                    let over = match g.effect {
                        Effect::Hole => true,
                        Effect::Paint(_) => j > i,
                        Effect::Seam => false,
                    };
                    over && g.view == f.view && (g.contains(at) || distance_to(&g.poly, at) < 0.01)
                })
            };
            let on = |at: P2| {
                cells.iter().any(|c| {
                    let inside =
                        |(s, t): (f64, f64)| (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t);
                    c.applies(f.view) && c.solve(f.view, at).is_some_and(inside)
                })
            };
            for (k, &p) in f.poly.iter().enumerate() {
                let q = f.poly[(k + 1) % f.poly.len()];
                let steps = ((q[0] - p[0]).hypot(q[1] - p[1]) / 0.02).ceil().max(1.0);
                for s in 0..steps as usize {
                    let t = (s as f64 + 0.5) / steps;
                    let at = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                    let near = |l: &[P2; 2]| distance_to(l, at) < 3e-3;
                    if !lines.iter().any(near) && !covered(at) && on(at) {
                        out.push(at);
                    }
                }
            }
        }
        out
    }

    /// Un pliegue del remate del cabezal de la cosechadora: de lo alto de una
    /// punta a la esquina alta del surco de al lado, que baja 12 cm. Es una línea
    /// de la forma, porque sus dos caras doblan más de `CREASE_DEGREES` (unos 70
    /// grados), pero no corre por la malla ni por un contorno.
    fn snout_fold(hull: &Hull, d: &Drawn) -> bool {
        let top = |p: Point3| (p[2] - hull.z[1]).abs() < 1e-9;
        let groove = |p: Point3| {
            hull.fields.iter().filter(|f| f.sink > 0.1).any(|f| {
                let (at, high) = (view_of(f.view, p), f.bbox()[3]);
                let mut corners = f.poly.iter().filter(|q| q[1] == high);
                corners.any(|q| (q[0] - at[0]).hypot(q[1] - at[1]) < 1e-9)
            })
        };
        let joins = |p: Point3, q: Point3| top(p) && groove(q);
        !d.border && d.bend > CREASE_DEGREES && (joins(d.from, d.to) || joins(d.to, d.from))
    }

    /// Lo que dibujan los cascos de la biblioteca corre por los bordes de
    /// sus celdas o por el contorno de una región: el contorno de una región
    /// a menos de 2 mm de él (`NEAR` junta sus puntos con los de la malla, a
    /// lo más un milímetro en cada eje); una diagonal de la triangulación que se
    /// ve, a menos de 2 cm. Esas diagonales quedan donde un punto hundido de
    /// un burlete o de una costura pasa por encima de otro que no se hunde,
    /// a menos de un milímetro: ninguna triangulación evita el pliegue. La única
    /// excepción son los seis pliegues del remate del cabezal de la cosechadora
    /// (`snout_fold`). Las caras de cada trozo son las de siempre o lo cubren
    /// entero, con menos aristas plegadas a la vista. Y cada costura (una puerta,
    /// una tapa) se dibuja entera (`half_drawn`).
    #[test]
    fn hulls_draw_only_their_mesh_lines_and_region_outlines() {
        let mut faults = Vec::new();
        let mut folds = 0;
        for v in builtin() {
            let hulls = hulls_of(|| {
                VehicleModel::new(&v).unwrap();
            });
            for (k, hull) in hulls
                .iter()
                .enumerate()
                .filter(|(_, h)| !h.fields.is_empty())
            {
                let (_, mut pieces, _) = pieces_of(hull);
                let plans = sunk(&mut pieces);
                let mut b = Builder::default();
                for (p, plan) in rings_of(&pieces, &plans) {
                    let Some(facet) = Facet::new(&mut b, BASE, [&p, &plan], &[], WALL) else {
                        continue;
                    };
                    let (first, chosen) = (faces(&facet.flat), piece_faces(&facet));
                    let shapes = [&facet.flat, &facet.sunk];
                    assert!(
                        chosen == first
                            || (shapes.iter().any(|shape| whole(shape, &chosen))
                                && facet.folded(&chosen) < facet.folded(&first)),
                        "{} casco {k}: {p:?}",
                        v.id
                    );
                    // Las caras cubren el trozo una sola vez.
                    let over = shapes.map(|shape| {
                        let areas = chosen.iter().map(|f| {
                            let corners: Vec<P2> = f.iter().map(|&k| shape[k]).collect();
                            area2(&corners).abs()
                        });
                        areas.sum::<f64>() - area2(shape).abs()
                    });
                    if over.iter().all(|o| *o > 1e-4) {
                        faults.push(format!("{} casco {k}, {over:?} m² de más", v.id));
                    }
                }
                let drawn = drawn_edges(hull);
                let half = half_drawn(hull, &drawn);
                if !half.is_empty() {
                    faults.push(format!("{} casco {k}, a medias: {half:.3?}", v.id));
                }
                let header = v.id == "nl-crow-cosechadora" && k == 0;
                for d in &drawn {
                    if header && snout_fold(hull, d) {
                        folds += 1;
                    } else if d.off > if d.border { 2.0 * NEAR } else { 0.02 } {
                        faults.push(format!(
                            "{} casco {k}: {:?} a {:?}, a {:.4} m de una línea{}",
                            v.id,
                            d.from,
                            d.to,
                            d.off,
                            if d.border { " (contorno)" } else { "" }
                        ));
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
        // Cada pliegue sale por sus dos caras.
        assert_eq!(folds, 2 * 6, "los pliegues del remate del cabezal");
    }

    /// El medio contorno de un nivel, de la cara delantera a la trasera, se
    /// cruza consigo mismo a más de una micra o va al revés.
    fn crosses(line: &[P2]) -> bool {
        // `c` y `d` quedan a uno y otro lado de la recta `a`–`b`.
        let parted = |a: P2, b: P2, c: P2, d: P2| {
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
            let (u, v) = (cross_2d(a, b, c) / l, cross_2d(a, b, d) / l);
            u * v < 0.0 && u.abs().min(v.abs()) > 1e-6
        };
        let n = line.len() - 1;
        line[n][0] < line[0][0] - 1e-6
            || (0..n).any(|i| {
                let (a, b) = (line[i], line[i + 1]);
                (i + 2..n).any(|j| {
                    let (c, d) = (line[j], line[j + 1]);
                    parted(a, b, c, d) && parted(c, d, a, b)
                })
            })
    }

    /// Qué tiene mal el contorno de un nivel, de la cara delantera a la
    /// trasera (`w`, el semiancho de su costado), o `None` si está limpio.
    fn fault(ring: &[Point3], w: f64) -> Option<&'static str> {
        let slack = SLACK * 1.001;
        let (x0, x1) = (ring[0][0], ring[ring.len() - 1][0]);
        let line: Vec<P2> = ring.iter().map(|p| [p[0], p[1]]).collect();
        // Sube y baja por la misma recta.
        let retraces = |q: &[P2]| {
            q[0][0] == q[1][0]
                && q[1][0] == q[2][0]
                && (q[1][1] - q[0][1]) * (q[2][1] - q[1][1]) < 0.0
        };
        if x1 < x0 {
            Some("la cara trasera queda delante de la delantera")
        } else if line.iter().any(|p| p[0] < x0 - slack || p[0] > x1 + slack) {
            Some("una esquina sale de su cara")
        } else if line.iter().any(|p| p[1] > w + slack) {
            Some("es más ancho que su costado")
        } else if line.windows(2).any(|q| q[1][0] < q[0][0] - slack) {
            Some("retrocede")
        } else if crosses(&line) || line.windows(3).any(retraces) {
            Some("se cruza consigo mismo")
        } else {
            None
        }
    }

    /// Ningún nivel de ningún casco se cruza consigo mismo, retrocede ni sale
    /// de sus caras o de su costado, y ninguna celda de su techo o de su tapa
    /// queda vuelta: ni en los cascos con rectángulo propio (un deflector), ni
    /// en los que siguen el contorno de la planta (un capó, un parachoques),
    /// ni en las cajas redondeadas de las piezas. Un nivel que ya estaba
    /// limpio conserva sus puntos, bit a bit.
    #[test]
    fn no_level_of_any_hull_crosses_itself() {
        let mut faults: Vec<String> = Vec::new();
        let (mut shells, mut boxes) = (0, 0);
        for v in builtin() {
            let heavy = super::super::spec::for_vehicle(v.catalogue_id())
                .and_then(|s| s.heavy.as_ref())
                .map_or(&[][..], |h| &h.shells);
            let mut names = (0..v.units.len())
                .flat_map(|unit| heavy.iter().filter(move |s| s.unit == unit))
                .map(|s| s.name.as_str());
            for hull in hulls_of(|| {
                VehicleModel::new(&v).unwrap();
            }) {
                // Los cascos de la ficha van en su orden; solo las cajas
                // redondeadas de las piezas redondean su base.
                let name = if hull.round_bottom == 0.0 {
                    shells += 1;
                    names.next().expect("un casco de la ficha").to_string()
                } else {
                    boxes += 1;
                    let (x, z) = ([hull.half.x0, hull.half.x1], hull.z);
                    format!("caja de x {x:.2?} y z {z:.2?} m")
                };
                let cols = hull.columns();
                // Lo más ancho de sus esquinas por puntos, en la planta.
                let widest = cols
                    .iter()
                    .filter_map(|&a| match (zone_of(a), &hull.half.front, &hull.half.rear) {
                        (Zone::FrontCorner, Some(c @ Corner::Poly(_)), _) => Some(c.point(a - 1.0)),
                        (Zone::RearCorner, _, Some(c @ Corner::Poly(_))) => Some(c.point(a - 3.0)),
                        _ => None,
                    })
                    .map(|p| p[1])
                    .fold(0.0, f64::max);
                let mut bad: Vec<String> = Vec::new();
                for z in hull.levels() {
                    let ring = hull.ring(&cols, z);
                    let raw: Vec<Point3> = cols.iter().map(|&a| hull.at(a, z)).collect();
                    // Un contorno por puntos puede angostarse hacia su corte.
                    let w = hull.at(2.0, z)[1].max(widest * Hull::profile(&hull.width, z, 1.0));
                    if let Some(what) = fault(&ring, w) {
                        bad.push(format!("a {z:.3} m {what}"));
                    } else if fault(&raw, w).is_none() && ring != raw {
                        bad.push(format!("a {z:.3} m estaba limpio y cambia"));
                    }
                }
                let turned = hull.cells().1.iter().filter(|c| c.turned()).count();
                if turned > 0 {
                    bad.push(format!("{turned} celdas vueltas en el techo o la tapa"));
                }
                if !bad.is_empty() {
                    faults.push(format!("{}, «{name}»: {}", v.id, bad.join("; ")));
                }
            }
            assert_eq!(names.next(), None, "{}: un casco sin construir", v.id);
        }
        assert!(
            shells > 600 && boxes > 150,
            "{shells} cascos y {boxes} cajas"
        );
        assert!(
            faults.is_empty(),
            "{}:\n{}",
            faults.len(),
            faults.join("\n")
        );
    }
}
