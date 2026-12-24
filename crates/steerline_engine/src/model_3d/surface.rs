//! Lo que comparten las carrocerías con ficha de forma que se barren
//! estación por estación: la de los automóviles (`car`, con las pickups) y la
//! de los furgones y buses (`shell`). Sus vértices y sus trozos con la clase
//! de cada arista, la línea del borde del techo, el efecto de las piezas de
//! la ficha, el máximo suave que las redondea y la distancia a una elipse, el
//! hundimiento de costuras y vidrios, y las curvas de la ficha en metros con
//! los pasos de rueda.

use std::collections::{HashMap, HashSet};

use super::{
    curves::monotone,
    geom::{key, lerp},
    spec::{Curve, Role, Spec},
    Edge, Point3, Wheel,
};

/// Vértice de la superficie: posición y lugar en la sección (índice
/// fraccionario de sus puntos).
#[derive(Clone, Copy, Debug)]
pub(super) struct V {
    pub p: Point3,
    pub s: f64,
}

/// El vértice a la fracción `t` de `a` a `b`.
pub(super) fn lerp_v(a: &V, b: &V, t: f64) -> V {
    V {
        p: std::array::from_fn(|i| lerp(a.p[i], b.p[i], t)),
        s: lerp(a.s, b.s, t),
    }
}

/// Orden fijo de dos vértices, para que el corte de una arista dé el mismo
/// punto desde las dos caras que la comparten.
pub(super) fn before(a: &V, b: &V) -> bool {
    for i in 0..3 {
        match a.p[i].total_cmp(&b.p[i]) {
            std::cmp::Ordering::Less => return true,
            std::cmp::Ordering::Greater => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    a.s <= b.s
}

/// Arista común de un trozo.
pub(super) const PLAIN: u8 = 0;
/// Línea visible sobre una superficie suave (cintura, borde del techo).
pub(super) const LINE: u8 = 1;
/// Costura: línea visible con un surco de unos milímetros.
pub(super) const GROOVE: u8 = 2;
/// Barra de una parrilla: un surco más hondo, que se lee como barra.
pub(super) const BAR: u8 = 3;

/// Polígono convexo con la clase de cada arista (de un vértice al
/// siguiente).
#[derive(Clone, Debug)]
pub(super) struct Poly {
    pub v: Vec<V>,
    pub e: Vec<u8>,
}

/// Trozo de superficie de un color, ya recortado.
pub(super) struct Piece {
    pub poly: Poly,
    pub role: Role,
    pub group: u32,
}

impl Piece {
    /// La clase de cada arista del trozo en la malla.
    pub fn edges(&self) -> Vec<Edge> {
        let edge = |&class: &u8| match class {
            PLAIN => Edge::Plain,
            GROOVE => Edge::Seam,
            _ => Edge::Line,
        };
        self.poly.e.iter().map(edge).collect()
    }
}

/// Área (m²) de un trozo.
pub(super) fn area(poly: &Poly) -> f64 {
    let mut n = [0.0; 3];
    let k = poly.v.len();
    for i in 0..k {
        let (a, b) = (poly.v[i].p, poly.v[(i + 1) % k].p);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() * 0.5
}

/// Línea del borde del techo del lado izquierdo, muestreada en x: los
/// pilares y el marco sobre los vidrios laterales se miden desde ella.
pub(super) struct RailLine {
    pub points: Vec<Point3>,
    pub x0: f64,
    pub dx: f64,
}

impl RailLine {
    /// Distancia de `p` (con su |y|) a la línea.
    pub fn distance(&self, p: Point3) -> f64 {
        let n = self.points.len();
        if n < 2 {
            return f64::INFINITY;
        }
        let q = [p[0], p[1].abs(), p[2]];
        // Solo los tramos cercanos en x (la línea avanza en x).
        let reach = 0.25;
        let first = (((q[0] - reach - self.x0) / self.dx).floor().max(0.0) as usize).min(n - 2);
        let last = (((q[0] + reach - self.x0) / self.dx).ceil().max(0.0) as usize).min(n - 2);
        let mut best = f64::INFINITY;
        for k in first..=last {
            let (a, b) = (self.points[k], self.points[k + 1]);
            let e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let w = [q[0] - a[0], q[1] - a[1], q[2] - a[2]];
            let len2 = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
            let t = if len2 > 0.0 {
                ((w[0] * e[0] + w[1] * e[1] + w[2] * e[2]) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = [w[0] - e[0] * t, w[1] - e[1] * t, w[2] - e[2] * t];
            best = best.min(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
        }
        best.sqrt()
    }
}

/// Máximo suave: redondea con radio `r` la esquina donde dos límites se
/// cruzan (con `r` = 0 es el máximo).
pub(super) fn smooth_max(a: f64, b: f64, r: f64) -> f64 {
    if r <= 0.0 || !a.is_finite() || !b.is_finite() {
        return a.max(b);
    }
    (a + b + ((a - b) * (a - b) + r * r).sqrt()) * 0.5 - r * 0.5
}

/// Distancia aproximada (m) a la elipse de centro `c` y semiejes `axes` en
/// la vista lateral: negativa dentro.
pub(super) fn ellipse_distance(c: [f64; 2], axes: [f64; 2], x: f64, z: f64) -> f64 {
    let (u, v) = ((x - c[0]) / axes[0], (z - c[1]) / axes[1]);
    (u.hypot(v) - 1.0) * axes[0].min(axes[1])
}

/// Lo que hace una pieza dentro de su contorno: pintar un color o separar
/// la superficie (una costura: solo se ve su línea).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Paint(Role),
    Seam,
}

/// Normales (sin normalizar) de la superficie en los vértices de los trozos
/// que cumplen `pick`, por posición.
fn normals_at(pieces: &[Piece], pick: impl Fn(&Piece) -> bool) -> HashMap<[u64; 3], Point3> {
    let mut normals = HashMap::new();
    for piece in pieces.iter().filter(|p| pick(p)) {
        let pts: Vec<Point3> = piece.poly.v.iter().map(|v| v.p).collect();
        let mut n = [0.0; 3];
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        for &p in &pts {
            let e: &mut Point3 = normals.entry(key(p)).or_insert([0.0; 3]);
            for c in 0..3 {
                e[c] += n[c];
            }
        }
    }
    normals
}

/// Mueve los vértices en `normals` hacia dentro `depth` metros a lo largo de
/// su normal, en todos los trozos que los comparten.
fn sink(pieces: &mut [Piece], normals: &HashMap<[u64; 3], Point3>, depth: f64) {
    for piece in pieces.iter_mut() {
        for v in &mut piece.poly.v {
            if let Some(n) = normals.get(&key(v.p)) {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if length > 1e-14 {
                    v.p = std::array::from_fn(|c| v.p[c] - n[c] / length * depth);
                }
            }
        }
    }
}

/// Hondura del surco de una costura: la línea queda en un pliegue de más de
/// un grado (OCS no dibuja una arista más plana entre dos caras), salvo entre
/// caras anchas, donde `finish` separa sus dos lados.
const GROOVE_DEPTH: f64 = 0.003;

/// Hondura del surco de una barra de parrilla: la luz cambia a cada lado y
/// la barra se ve también en la vista sombreada lejana.
const BAR_DEPTH: f64 = 0.008;

/// Hunde las costuras: los vértices de sus líneas bajan `GROOVE_DEPTH` (las
/// barras de parrilla, `BAR_DEPTH`) a lo largo de la normal de la superficie.
/// Una barra solo se hunde donde la superficie mira al frente o atrás: en
/// la esquina del frente, vista de lado, mellaría el contorno.
pub(super) fn groove_seams(pieces: &mut [Piece]) {
    for (class, depth) in [(GROOVE, GROOVE_DEPTH), (BAR, BAR_DEPTH)] {
        let mut on_seam = HashSet::new();
        for piece in pieces.iter() {
            let n = piece.poly.v.len();
            for k in 0..n {
                if piece.poly.e[k] == class {
                    on_seam.insert(key(piece.poly.v[k].p));
                    on_seam.insert(key(piece.poly.v[(k + 1) % n].p));
                }
            }
        }
        let mut normals = normals_at(pieces, |p| p.role != Role::Glass);
        normals.retain(|k, n| {
            let facing = class != BAR
                || n[0].abs() >= 0.7 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            on_seam.contains(k) && facing
        });
        sink(pieces, &normals, depth);
    }
}

/// Hundimiento de los vidrios bajo la superficie: el borde interior de su
/// marco baja con ellos y queda como una cara de retorno inclinada.
pub(super) const GLASS_INSET: f64 = 0.014;

/// Hunde los vértices de los vidrios (y los de las piezas vecinas que los
/// comparten, el borde interior del marco) a lo largo de la normal del
/// vidrio: el borde se lee como un escalón y no como un cambio de color.
pub(super) fn inset_glass(pieces: &mut [Piece]) {
    let normals = normals_at(pieces, |p| p.role == Role::Glass);
    sink(pieces, &normals, GLASS_INSET);
}

/// Las curvas de la ficha en metros de una carrocería con ficha (el `Shape`
/// de `car` y el de `shell`): una curva en `x` y los pasos de rueda en la
/// vista lateral.
pub(super) trait ShapeCurves {
    /// La ficha de la carrocería.
    fn spec(&self) -> &Spec;
    /// El largo y la altura de la unidad (m).
    fn size(&self) -> (f64, f64);
    /// Las ruedas de la unidad.
    fn wheels(&self) -> &[Wheel];

    /// La curva `points` de la ficha en `x` (m desde el frente).
    fn curve(&self, points: &Curve, x: f64) -> f64 {
        monotone(points, x / self.size().0)
    }

    /// Paso de rueda de `w` en la vista lateral: media elipse que nace del
    /// zócalo y pasa a la altura del eje tan ancha como el arco del radio de
    /// la ficha (semieje horizontal, altura de la cima, altura de la base).
    fn arch_shape(&self, w: &Wheel) -> (f64, f64, f64) {
        let (spec, h) = (self.spec(), self.size().1);
        let r = w.radius * spec.section.arch;
        let top = w.radius + r;
        let base = (h * self.curve(&spec.profile.lower, w.x)).min(w.radius * 0.9);
        let k = ((w.radius - base) / (top - base)).clamp(0.0, 0.95);
        (r / (1.0 - k * k).sqrt(), top, base)
    }

    /// Altura del paso de rueda en `x` (o 0 fuera de las ruedas).
    fn arch(&self, x: f64) -> f64 {
        self.wheels()
            .iter()
            .filter_map(|w| {
                let (a, top, base) = self.arch_shape(w);
                let u = (x - w.x) / a;
                (u.abs() < 1.0).then(|| base + (top - base) * (1.0 - u * u).sqrt())
            })
            .fold(0.0, f64::max)
    }

    /// Cuánto queda recto el costado sobre un paso de rueda en `x`: 1 sobre
    /// la rueda y su labio, 0 lejos de ella, con una transición suave a lo
    /// largo.
    fn arch_blend(&self, x: f64) -> f64 {
        // Recto en todo el paso y su labio (sin el redondeo del zócalo, que
        // ahí se vería como una mancha oscura junto al borde); la transición
        // va en los 25 cm siguientes.
        let lip = self.spec().section.arch_lip;
        self.wheels()
            .iter()
            .map(|w| {
                let (a, _, _) = self.arch_shape(w);
                let reach = a + lip + 0.02;
                let t = ((reach + 0.25 - (x - w.x).abs()) / 0.25).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            })
            .fold(0.0, f64::max)
    }

    /// Labios de los pasos de rueda: (centro, semiejes) de cada eje.
    fn lips(&self) -> Vec<([f64; 2], [f64; 2])> {
        let lip = self.spec().section.arch_lip;
        let mut out: Vec<([f64; 2], [f64; 2])> = Vec::new();
        for w in self.wheels() {
            if out.iter().all(|(c, _)| (c[0] - w.x).abs() > 1e-6) {
                let (a, top, base) = self.arch_shape(w);
                out.push(([w.x, base], [a + lip, top - base + lip]));
            }
        }
        out
    }
}
