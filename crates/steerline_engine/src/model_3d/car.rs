//! Automóviles con ficha de forma (`spec::Spec`).
//!
//! La carrocería se barre estación por estación con una sección de puntos
//! fijos (zócalo, hombro, cintura, vidrio lateral, borde del techo y techo)
//! que siguen las curvas del perfil lateral y de la planta; el ancho en cada
//! estación es el del contorno en planta del vehículo. Vidrios, pilares,
//! faros, parrillas y molduras se recortan sobre esa misma superficie con
//! sus contornos: son caras coplanares de otro color que reemplazan las de
//! la pintura (no se superponen).

use std::f64::consts::FRAC_PI_2;

use super::{
    curves::{closed, monotone, signed_distance},
    geom::lerp,
    spec::{Band, Region, Role, Spec},
    surface::{
        area, before, ellipse_distance, groove_seams, inset_glass, lerp_v, smooth_max, Effect,
        Piece, Poly, RailLine, ShapeCurves, BAR, GROOVE, LINE, PLAIN, V,
    },
    Builder, Ctx, Hub, Point3,
};
use crate::model_3d::spec::{Curve, RimStyle};

/// Pickups: la caja, el parachoques y los bajos, sobre esta carrocería (un
/// submódulo, para usar sus piezas internas).
#[path = "pickup.rs"]
pub(super) mod pickup;

/// Puntos de la mitad izquierda de la sección, de abajo hacia el eje del
/// techo.
const POINTS: usize = 14;
/// Índices de la sección: hombro, cintura y borde del techo.
const SHOULDER: usize = 4;
const BELT: usize = 6;
const RAIL: usize = 8;
/// Metros por paso del índice de la sección, para combinar el tramo de la
/// sección con los contornos: empinado, para que el tramo solo corte en
/// sus bordes y no aplane el campo dentro de él.
const BAND_SCALE: f64 = 0.5;

/// Grupos de suavizado: los vértices se separan entre grupos, así que sus
/// bordes son líneas visibles (hombro, cintura, borde del techo, zócalo y
/// tapas). Las costuras de la ficha suman un bit desde `SEAM_BIT`.
const LOWER: u32 = 1;
const BODY: u32 = 2;
const UNDER: u32 = 3;
const NOSE: u32 = 4;
const TAIL: u32 = 5;
const PARTS: u32 = 6;

/// Punto donde el campo cruza cero en la arista `a`–`b`, buscado sobre el
/// campo mismo (bisección): los contornos quedan en su lugar aunque el campo
/// no sea lineal dentro de una celda grande.
fn crossing(a: &V, fa: f64, b: &V, fb: f64, field: &dyn Fn(&V) -> f64) -> V {
    let (a, fa, b) = if before(a, b) { (a, fa, b) } else { (b, fb, a) };
    let inside_a = fa <= 0.0;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..22 {
        let mid = (lo + hi) * 0.5;
        if (field(&lerp_v(a, b, mid)) <= 0.0) == inside_a {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lerp_v(a, b, (lo + hi) * 0.5)
}

/// Parte el polígono en lo de dentro (campo ≤ 0) y lo de fuera; el corte
/// queda como arista `chord` en ambos.
fn clip(poly: &Poly, f: &[f64], field: &dyn Fn(&V) -> f64, chord: u8) -> (Poly, Poly) {
    let n = poly.v.len();
    let mut inside = Poly {
        v: Vec::with_capacity(n + 2),
        e: Vec::with_capacity(n + 2),
    };
    let mut outside = inside.clone();
    for i in 0..n {
        let j = (i + 1) % n;
        let (ia, ib) = (f[i] <= 0.0, f[j] <= 0.0);
        let edge = poly.e[i];
        if ia {
            inside.v.push(poly.v[i]);
            inside.e.push(edge);
        } else {
            outside.v.push(poly.v[i]);
            outside.e.push(edge);
        }
        if ia != ib {
            let c = crossing(&poly.v[i], f[i], &poly.v[j], f[j], field);
            // Del corte, el lado que sale sigue por el borde de la celda y el
            // que queda recorre el corte.
            inside.v.push(c);
            inside.e.push(if ia { chord } else { edge });
            outside.v.push(c);
            outside.e.push(if ia { edge } else { chord });
        }
    }
    (inside, outside)
}

/// Pieza de la ficha lista para evaluar en metros.
#[derive(Clone)]
struct Field {
    effect: Effect,
    band: Band,
    x: Option<[f64; 2]>,
    front: Option<Vec<[f64; 2]>>,
    rear: Option<Vec<[f64; 2]>>,
    side: Option<Vec<[f64; 2]>>,
    rail_clear: Option<f64>,
    round: f64,
    /// La pieza ensanchada en estos metros (su marco).
    grow: f64,
    /// Elipse en la vista lateral: centro `(x, z)` y semiejes.
    ellipse: Option<([f64; 2], [f64; 2])>,
    /// Fuera de los labios de los pasos de rueda: (centro, semiejes) de
    /// cada uno.
    clear_of: Vec<([f64; 2], [f64; 2])>,
    /// Solo bajo esta altura (las barras de una parrilla).
    below: Option<f64>,
    /// Es una barra de parrilla (su línea va en un surco más hondo).
    bar: bool,
    /// Contornos de lados rectos.
    sharp: bool,
    /// No entra en los labios de los pasos de rueda.
    arch_clear: bool,
    middle: f64,
}

impl Field {
    fn new(r: &Region, l: f64, half: f64, h: f64) -> Self {
        let outline = |c: &Option<Curve>, sx: f64| {
            c.as_ref().map(|c| {
                let scaled: Vec<[f64; 2]> = c.iter().map(|q| [q[0] * sx, q[1] * h]).collect();
                closed(&scaled, r.sharp, 10)
            })
        };
        Self {
            effect: Effect::Paint(r.color.unwrap_or(Role::Paint)),
            band: r.band,
            x: r.x.map(|[a, b]| [a * l, b * l]),
            front: outline(&r.front, half),
            rear: outline(&r.rear, half),
            side: outline(&r.side, l),
            rail_clear: r.rail_clear,
            round: r.round,
            grow: 0.0,
            ellipse: None,
            clear_of: Vec::new(),
            arch_clear: r.arch_clear,
            below: None,
            bar: false,
            sharp: r.sharp,
            middle: l * 0.5,
        }
    }

    /// Una costura sobre la pieza `r`: solo su línea.
    fn seam(r: &Region, l: f64, half: f64, h: f64) -> Self {
        let mut f = Self::new(r, l, half, h);
        f.effect = Effect::Seam;
        f
    }

    /// Negativo dentro de la pieza.
    fn eval(&self, v: &V, rail: &RailLine) -> f64 {
        let [x, y, z] = v.p;
        let mut f = f64::NEG_INFINITY;
        let mut add = |term: f64| f = smooth_max(f, term, self.round);
        if let Some([a, b]) = self.x {
            add(a - x);
            add(x - b);
        }
        if let Some(poly) = &self.front {
            add(signed_distance(poly, [y.abs(), z]));
            add(x - self.middle);
        }
        if let Some(poly) = &self.rear {
            add(signed_distance(poly, [y.abs(), z]));
            add(self.middle - x);
        }
        if let Some(poly) = &self.side {
            add(signed_distance(poly, [x, z]));
        }
        if let Some(clear) = self.rail_clear {
            add(clear - rail.distance(v.p));
        }
        if let Some((c, axes)) = self.ellipse {
            add(ellipse_distance(c, axes, x, z));
        }
        for &(c, axes) in &self.clear_of {
            add(-ellipse_distance(c, axes, x, z));
        }
        if let Some(top) = self.below {
            add(z - top);
        }
        let f = f - self.grow;
        let (belt, top) = (BELT as f64, RAIL as f64);
        let band = match self.band {
            Band::Any => f64::NEG_INFINITY,
            Band::Lower => v.s - belt,
            Band::Rocker => v.s - 1.0,
            Band::Doors => (1.0 - v.s).max(v.s - belt),
            Band::Side => (belt - v.s).max(v.s - top),
            Band::Top => top - v.s,
        };
        f.max(band * BAND_SCALE)
    }
}

/// Las curvas de la ficha en metros, para una unidad de largo `l`, altura
/// `h` y ruedas `ctx.wheels`.
struct Shape<'a> {
    spec: &'a Spec,
    ctx: &'a Ctx<'a>,
    l: f64,
    h: f64,
    /// Semiancho izquierdo del contorno en planta por sus vértices, para
    /// interpolarlo suave (`None` si el contorno no es un flanco simple).
    flank: Option<Vec<[f64; 2]>>,
}

impl Shape<'_> {
    /// Semianchos (derecho, izquierdo) en `x`: el contorno en planta,
    /// interpolado con la cúbica monótona por sus vértices para que la
    /// carrocería no tenga quiebres entre ellos (pasa por cada vértice y no
    /// pasa del ancho de la unidad).
    fn span(&self, outline: &super::Outline, x: f64) -> (f64, f64) {
        match &self.flank {
            Some(flank) => {
                let y = monotone(flank, x);
                (-y, y)
            }
            None => outline.span_at(x),
        }
    }

    /// Alturas en `x`: bajo, hombro, cintura, borde del techo y techo. Con
    /// `arches`, el bajo sube al paso de rueda.
    fn heights_with(&self, x: f64, arches: bool) -> [f64; 5] {
        let p = &self.spec.profile;
        let h = self.h;
        let top = h * self.curve(&p.upper, x);
        let belt = (h * self.curve(&p.belt, x)).min(top);
        let n = x / self.l;
        let rail = match (p.rail.first(), p.rail.last()) {
            (Some(a), Some(b)) if n >= a[0] && n <= b[0] => {
                (h * self.curve(&p.rail, x)).clamp(belt, top)
            }
            _ => belt,
        };
        let shoulder = (h * self.curve(&p.shoulder, x)).min(belt);
        let mut lower = h * self.curve(&p.lower, x);
        if arches {
            lower = lower.max(self.arch(x));
        }
        let lower = lower.min(shoulder - 0.02 * h).max(0.0);
        [lower, shoulder, belt, rail, top]
    }

    fn heights(&self, x: f64) -> [f64; 5] {
        self.heights_with(x, true)
    }

    /// Sección en `x`: puntos `(t, z)` de la mitad izquierda, de abajo hacia
    /// el eje del techo; `t` es la fracción del semiancho del contorno.
    fn section(&self, x: f64) -> [(f64, f64); POINTS] {
        let s = &self.spec.section;
        let [zl, zs, zb, zr, zt] = self.heights(x);
        let tb = self.curve(&self.spec.plan.belt, x).min(1.0);
        let tr = if zr > zb + 1e-9 {
            self.curve(&self.spec.plan.rail, x).min(tb)
        } else {
            tb
        };
        let tuck = (s.tuck * self.h).min((zs - zl) * 0.6);
        let t_low = 1.0 - s.lower_inset;
        // Sobre un paso de rueda el costado baja recto hasta el labio (un
        // guardabarros): sin el redondeo del zócalo, que ahí quedaría mirando
        // al suelo.
        let flush = self.arch_blend(x);
        let mut out = [(0.0, 0.0); POINTS];
        out[0] = (lerp(s.rocker, 0.975, flush), zl);
        out[1] = (
            lerp(lerp(s.rocker, t_low, 0.8), 0.99, flush),
            zl + tuck * 0.4,
        );
        out[2] = (lerp(t_low, 0.997, flush), lerp(zl + tuck, zs, 0.3));
        out[3] = (
            lerp(lerp(t_low, 1.0, 0.75), 0.999, flush),
            lerp(zl + tuck, zs, 0.68),
        );
        out[SHOULDER] = (1.0, zs);
        out[5] = (lerp(1.0, tb, 0.4), lerp(zs, zb, 0.55));
        out[BELT] = (tb, zb);
        // Vidrio lateral, apenas abombado hacia fuera.
        let bulge = (zr - zb) / self.h * 0.03;
        out[7] = (lerp(tb, tr, 0.5) + bulge, lerp(zb, zr, 0.5));
        out[RAIL] = (tr, zr);
        // Techo (o capó, parabrisas, luneta): un cuarto de superelipse del
        // borde del techo al eje.
        let e = 2.0 / s.crown.max(1.0);
        for k in 1..=POINTS - 1 - RAIL {
            let a = FRAC_PI_2 * k as f64 / (POINTS - 1 - RAIL) as f64;
            let (sin, cos) = a.sin_cos();
            let t = tr * cos.max(0.0).powf(e);
            let z = zr + (zt - zr) * sin.max(0.0).powf(e);
            out[RAIL + k] = (if k == POINTS - 1 - RAIL { 0.0 } else { t }, z);
        }
        // Las alturas no bajan de un punto al siguiente.
        for k in 1..POINTS {
            out[k].1 = out[k].1.max(out[k - 1].1);
        }
        out
    }

    /// Estaciones: los vértices del contorno, los puntos de las curvas, los
    /// bordes de las piezas y, donde el perfil cambia rápido, más.
    fn stations(&self, outline: &super::Outline, fields: &[Field]) -> Vec<f64> {
        let (l, spec) = (self.l, self.spec);
        // Los vértices del contorno quedan siempre (la planta pasa por ellos).
        let mut hard: Vec<f64> = outline.points.iter().map(|q| q.0).collect();
        hard.extend([0.0, l]);
        // El punto más alto del techo: el modelo llega justo a la altura.
        if let Some(top) = spec
            .profile
            .upper
            .iter()
            .max_by(|a, b| a[1].total_cmp(&b[1]))
        {
            hard.push(top[0] * l);
        }
        hard.retain(|&x| (0.0..=l).contains(&x));
        hard.sort_by(f64::total_cmp);
        hard.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        // Bordes rectos de las piezas de arriba (base y techo del parabrisas,
        // luneta) y del paso de rueda.
        let mut xs: Vec<f64> = Vec::new();

        for f in fields.iter().filter(|f| f.band == Band::Top) {
            if let Some([a, b]) = f.x {
                xs.extend([a, b]);
            }
        }
        // El paso de rueda cada 15 grados de su media elipse: su borde y su
        // labio quedan como curvas parejas, también en sus tramos casi
        // verticales. Una estación cercana (a menos de 0,4 del paso entre
        // dos de ellas) sirve igual; las puntas van justas.
        let mut arches: Vec<(f64, f64)> = Vec::new();
        for w in self.ctx.axles() {
            let (a, _, _) = self.arch_shape(&w);
            let at: Vec<f64> = (0..=12)
                .map(|k| w.x - a * (std::f64::consts::PI * k as f64 / 12.0).cos())
                .collect();
            for (k, &x) in at.iter().enumerate() {
                let gap = if k == 0 || k == 12 {
                    0.004
                } else {
                    0.4 * (x - at[k - 1]).min(at[k + 1] - x)
                };
                arches.push((x, gap));
            }
        }
        // Las piezas vistas de lado (pilares, cierres, manillas, vidrios)
        // tienen una estación en cada punta de su contorno (y del de su
        // marco): una pieza más angosta que una celda no se pierde entre dos
        // estaciones. Las de lados rectos, también en cada vértice; una
        // corta y redondeada (una manilla), cinco más por dentro para sus
        // puntas redondas. (Una pieza que no toca ninguna esquina de una celda
        // no se ve: la punta de un vidrio lateral se forma donde su borde
        // llega a la cintura, una línea de la sección.)
        for f in fields {
            if let Some(side) = &f.side {
                let (lo, hi) = side
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                        (a.min(q[0]), b.max(q[0]))
                    });
                xs.extend([lo - f.grow, hi + f.grow]);
                if !f.sharp && f.effect != Effect::Seam && hi - lo < 0.3 {
                    arches.extend([0.04, 0.18, 0.5, 0.82, 0.96].map(|t| (lerp(lo, hi, t), 0.003)));
                }
            }
        }
        for r in spec.regions.iter().filter(|r| r.sharp) {
            if let Some(side) = &r.side {
                xs.extend(side.iter().map(|q| q[0] * l));
            }
        }
        // Donde la línea de una pieza que no entra en los labios de los pasos
        // de rueda llega a un labio, dobla: una estación justo ahí deja la
        // esquina en su lugar (una celda la cortaría con una cuerda).
        for f in fields {
            let Some(side) = &f.side else { continue };
            for &(c, axes) in &f.clear_of {
                let at = |q: &[f64; 2]| ellipse_distance(c, axes, q[0], q[1]);
                for (k, a) in side.iter().enumerate() {
                    let b = &side[(k + 1) % side.len()];
                    let (fa, fb) = (at(a), at(b));
                    if (fa <= 0.0) == (fb <= 0.0) {
                        continue;
                    }
                    let (mut lo, mut hi) = (0.0, 1.0);
                    for _ in 0..30 {
                        let mid = (lo + hi) * 0.5;
                        let q = [lerp(a[0], b[0], mid), lerp(a[1], b[1], mid)];
                        if (at(&q) <= 0.0) == (fa <= 0.0) {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    let t = (lo + hi) * 0.5;
                    // Solo sobre la base del paso (la elipse sigue bajo el
                    // zócalo, donde no hay carrocería).
                    if lerp(a[1], b[1], t) > c[1] {
                        xs.push(lerp(a[0], b[0], t));
                    }
                }
            }
        }
        xs.retain(|&x| x > 0.0 && x < l);
        xs.sort_by(f64::total_cmp);
        arches.retain(|&(x, _)| x > 0.0 && x < l);
        let mut kept = hard;
        let merge = |kept: &mut Vec<f64>, x: f64, gap: f64| {
            if kept.iter().all(|&k| (k - x).abs() >= gap) {
                kept.push(x);
            }
        };
        for (x, gap) in arches {
            merge(&mut kept, x, gap);
        }
        for x in xs {
            merge(&mut kept, x, 0.012);
        }
        // Relleno parejo: no más de 36 cm entre estaciones (donde el costado
        // se curva, el refinamiento de abajo pone más).
        kept.sort_by(f64::total_cmp);
        let mut filled = vec![kept[0]];
        for w in kept.windows(2) {
            let steps = ((w[1] - w[0]) / 0.36).ceil().max(1.0) as usize;
            for k in 1..steps {
                filled.push(lerp(w[0], w[1], k as f64 / steps as f64));
            }
            filled.push(w[1]);
        }
        let mut xs = filled;
        // Más estaciones donde el perfil o la planta se curvan: donde la
        // cuerda entre dos estaciones se aparta de la curva (sin contar el
        // paso de rueda), medido de través a la cuerda: una pendiente recta
        // no las necesita, y un frente casi vertical tampoco por subir rápido.
        let curves = |x: f64| {
            let [a, b, c, d, e] = self.heights_with(x, false);
            [a, b, c, d, e, self.span(outline, x).1]
        };
        for _ in 0..5 {
            let mut refined = vec![xs[0]];
            for w in xs.windows(2) {
                let (a, b) = (w[0], w[1]);
                let m = (a + b) * 0.5;
                let (ca, cb, cm) = (curves(a), curves(b), curves(m));
                let off = (0..6)
                    .map(|k| {
                        let rise = cb[k] - ca[k];
                        (cm[k] - (ca[k] + cb[k]) * 0.5).abs() * (b - a) / (b - a).hypot(rise)
                    })
                    .fold(0.0, f64::max);
                if off > 0.005 && b - a > 0.01 {
                    refined.push(m);
                }
                refined.push(b);
            }
            if refined.len() == xs.len() {
                break;
            }
            xs = refined;
        }
        xs
    }
}

impl ShapeCurves for Shape<'_> {
    fn spec(&self) -> &Spec {
        self.spec
    }

    fn size(&self) -> (f64, f64) {
        (self.l, self.h)
    }

    fn wheels(&self) -> &[super::Wheel] {
        &self.ctx.wheels
    }
}

/// Celda de la superficie con su color base, su grupo de suavizado y la
/// clase de sus aristas.
struct Cell {
    poly: Poly,
    base: Role,
    group: u32,
}

/// Recorta las piezas de la ficha sobre la celda: una pieza de color pinta
/// lo que queda dentro; una costura solo deja su línea (los vértices se
/// comparten: el sombreado sigue continuo a través de ella).
fn cut(fields: &[Field], rail: &RailLine, cell: &Cell, out: &mut Vec<Piece>) {
    let mut pieces = vec![(cell.poly.clone(), cell.base)];
    for field in fields {
        let mut next = Vec::with_capacity(pieces.len() + 1);
        for (poly, role) in pieces {
            let fs: Vec<f64> = poly.v.iter().map(|v| field.eval(v, rail)).collect();
            let painted = match field.effect {
                Effect::Paint(new) => new,
                Effect::Seam => role,
            };
            if fs.iter().all(|&v| v <= 0.0) {
                next.push((poly, painted));
            } else if fs.iter().all(|&v| v > 0.0) {
                next.push((poly, role));
            } else {
                let chord = match field.effect {
                    Effect::Paint(_) => PLAIN,
                    Effect::Seam if field.bar => BAR,
                    Effect::Seam => GROOVE,
                };
                let (inside, outside) = clip(&poly, &fs, &|v: &V| field.eval(v, rail), chord);
                // Un trozo sin superficie (el corte justo en una esquina, como
                // el pie de un vidrio en la cintura) no queda.
                if inside.v.len() >= 3 && area(&inside) > 1e-9 {
                    next.push((inside, painted));
                }
                if outside.v.len() >= 3 && area(&outside) > 1e-9 {
                    next.push((outside, role));
                }
            }
        }
        pieces = next;
    }
    // Las piezas cromadas y los faros se sombrean de una pieza aunque crucen
    // el hombro (una manilla sobre la línea del hombro no queda en dos tonos).
    out.extend(pieces.into_iter().map(|(poly, role)| Piece {
        poly,
        role,
        group: match role {
            Role::Chrome | Role::Headlamp | Role::Taillamp
                if cell.group != NOSE && cell.group != TAIL =>
            {
                PARTS
            }
            _ => cell.group,
        },
    }));
}

/// La carrocería del automóvil de la ficha; devuelve la llanta.
pub(super) fn build(b: &mut Builder, c: &Ctx, spec: &Spec) -> Hub {
    let (l, h, half) = (c.l, c.h, c.half());
    let main = &c.bodies[0];
    b.mesh(spec.colors.paint);
    // Flanco izquierdo del contorno: sus vértices, con x creciente.
    let mut flank: Vec<[f64; 2]> = main
        .points
        .iter()
        .filter(|q| q.1 > 1e-9)
        .map(|q| [q.0, q.1])
        .collect();
    flank.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let symmetric = main.points.iter().all(|q| {
        let (r, left) = main.span_at(q.0);
        (r + left).abs() < 1e-9
    });
    let flank = (symmetric && flank.len() >= 2 && flank.windows(2).all(|w| w[1][0] > w[0][0]))
        .then_some(flank);
    let shape = Shape {
        spec,
        ctx: c,
        l,
        h,
        flank,
    };
    // Cada pieza con marco va precedida por su marco negro (la misma pieza
    // ensanchada, que la pieza misma tapa luego por dentro). Una pieza sin
    // color es una costura; una con barras suma una costura por barra.
    let mut fields: Vec<Field> = Vec::new();
    for r in &spec.regions {
        if r.color.is_none() {
            fields.push(Field::seam(r, l, half, h));
            continue;
        }
        if r.frame > 0.0 {
            let mut frame = Field::new(r, l, half, h);
            frame.effect = Effect::Paint(Role::Trim);
            frame.grow = r.frame;
            fields.push(frame);
        }
        fields.push(Field::new(r, l, half, h));
        if r.stripes > 1 {
            let zs: Vec<f64> = [&r.front, &r.rear, &r.side]
                .into_iter()
                .flatten()
                .flat_map(|c| c.iter().map(|q| q[1]))
                .collect();
            let (low, high) = zs
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &z| {
                    (a.min(z), b.max(z))
                });
            for k in 1..r.stripes {
                let mut bar = Field::seam(r, l, half, h);
                bar.below = Some(lerp(low, high, k as f64 / r.stripes as f64) * h);
                bar.bar = true;
                fields.push(bar);
            }
        }
    }
    // Labio de cada paso de rueda: una línea paralela al borde, a
    // `arch_lip`, del zócalo al zócalo. Las piezas con `arch_clear` no entran.
    let lips = if spec.section.arch_lip > 0.0 {
        shape.lips()
    } else {
        Vec::new()
    };
    for field in &mut fields {
        if field.clear_of.is_empty() && field.arch_clear {
            field.clear_of = lips.clone();
        }
    }
    for &(c, axes) in &lips {
        fields.push(Field {
            effect: Effect::Seam,
            band: Band::Lower,
            x: None,
            front: None,
            rear: None,
            side: None,
            rail_clear: None,
            round: 0.0,
            grow: 0.0,
            ellipse: Some((c, axes)),
            clear_of: Vec::new(),
            arch_clear: false,
            below: None,
            bar: false,
            sharp: false,
            middle: l * 0.5,
        });
    }
    pickup::fields(&shape, &mut fields);
    // Línea del borde del techo (del lado izquierdo), cada 1,5 cm.
    let rail = match (spec.profile.rail.first(), spec.profile.rail.last()) {
        (Some(a), Some(z)) => {
            let (x0, x1) = (a[0] * l, z[0] * l);
            let count = (((x1 - x0) / 0.015).ceil() as usize).max(1);
            let dx = (x1 - x0) / count as f64;
            let points = (0..=count)
                .map(|k| {
                    let x = x0 + dx * k as f64;
                    let (_, w) = shape.span(main, x);
                    let (t, z) = shape.section(x)[RAIL];
                    [x, t * w, z]
                })
                .collect();
            RailLine { points, x0, dx }
        }
        _ => RailLine {
            points: Vec::new(),
            x0: 0.0,
            dx: 1.0,
        },
    };
    let xs = pickup::cab_stations(&shape, &fields, shape.stations(main, &fields));
    // Anillos: mitad izquierda y derecha de cada estación.
    let rings: Vec<(Vec<V>, Vec<V>)> = xs
        .iter()
        .map(|&x| {
            let (right, left) = shape.span(main, x);
            let section = shape.section(x);
            let side = |w: f64| -> Vec<V> {
                section
                    .iter()
                    .enumerate()
                    .map(|(k, &(t, z))| V {
                        p: [x, t * w + 0.0, z],
                        s: k as f64,
                    })
                    .collect()
            };
            (side(left), side(right))
        })
        .collect();
    // El hombro es una arista viva (separa grupos de suavizado); la cintura
    // y el borde del techo son líneas visibles sobre vértices compartidos.
    let group_of = |segment: usize| {
        if segment < SHOULDER && spec.section.shoulder_crease {
            LOWER
        } else {
            BODY
        }
    };
    let line_at = |s: usize| if s == BELT || s == RAIL { LINE } else { PLAIN };
    let mut cells: Vec<Cell> = Vec::new();
    for k in 0..rings.len() - 1 {
        let ((l0, r0), (l1, r1)) = (&rings[k], &rings[k + 1]);
        for i in 0..POINTS - 1 {
            let group = group_of(i);
            // Aristas: subida en la estación k, a lo largo en i + 1, bajada en
            // k + 1 y a lo largo en i.
            cells.push(Cell {
                poly: Poly {
                    v: vec![l0[i], l0[i + 1], l1[i + 1], l1[i]],
                    e: vec![PLAIN, line_at(i + 1), PLAIN, line_at(i)],
                },
                base: Role::Paint,
                group,
            });
            cells.push(Cell {
                poly: Poly {
                    v: vec![r0[i], r1[i], r1[i + 1], r0[i + 1]],
                    e: vec![line_at(i), PLAIN, line_at(i + 1), PLAIN],
                },
                base: Role::Paint,
                group,
            });
        }
        cells.push(Cell {
            poly: Poly {
                v: vec![l0[0], l1[0], r1[0], r0[0]],
                e: vec![PLAIN; 4],
            },
            base: Role::Trim,
            group: UNDER,
        });
    }
    // Tapas del frente y de la cola, en franjas y columnas para que los
    // contornos de las piezas las recorten con detalle.
    let columns = 8;
    for (k, front) in [(0, true), (rings.len() - 1, false)] {
        // La pared trasera de la cabina de una pickup, con su luneta, va
        // aparte.
        if !front && pickup::cab_back(b, &shape, &rings[k]) {
            continue;
        }
        let (left, right) = &rings[k];
        let at = |i: usize, u: f64| lerp_v(&left[i], &right[i], u);
        for i in 0..POINTS - 1 {
            // Una franja sin alto (donde el techo baja hasta la tapa) no
            // tiene superficie: solo sumaría vértices sobre su borde.
            if (left[i + 1].p[2] - left[i].p[2]).abs() < 1e-6 {
                continue;
            }
            for col in 0..columns {
                let (u0, u1) = (
                    col as f64 / columns as f64,
                    (col + 1) as f64 / columns as f64,
                );
                let points = if front {
                    vec![at(i, u0), at(i, u1), at(i + 1, u1), at(i + 1, u0)]
                } else {
                    vec![at(i, u0), at(i + 1, u0), at(i + 1, u1), at(i, u1)]
                };
                cells.push(Cell {
                    poly: Poly {
                        v: points,
                        e: vec![PLAIN; 4],
                    },
                    base: Role::Paint,
                    group: if front { NOSE } else { TAIL },
                });
            }
        }
    }
    pickup::bed(&shape, main, &fields, &mut cells);
    let mut pieces: Vec<Piece> = Vec::new();
    for cell in &cells {
        cut(&fields, &rail, cell, &mut pieces);
    }
    inset_glass(&mut pieces);
    groove_seams(&mut pieces);
    for piece in &pieces {
        let points: Vec<Point3> = piece.poly.v.iter().map(|v| v.p).collect();
        let lines: Vec<bool> = piece.poly.e.iter().map(|&e| e != PLAIN).collect();
        b.polygon_with_lines(spec.colors.of(piece.role), &points, &lines, piece.group);
    }
    if let Some(m) = &spec.mirror {
        mirror(b, &shape, main, m);
    }
    if let Some(s) = &spec.spoiler {
        spoiler(b, &shape, main, s);
    }
    for rack in &shape.spec.pods {
        roof_rack(b, &shape, rack);
    }
    wheel_wells(b, &shape);
    pickup::parts(b, &shape, main);
    match spec.wheels.rim {
        RimStyle::Rayos => Hub::Spokes(spec.wheels.spokes.clamp(3, 12)),
        RimStyle::Acero => Hub::Steel,
        RimStyle::Tractor => Hub::Farm,
    }
}

/// Espejo: carcasa redondeada del color de la ficha sobre una base negra,
/// que sale de la puerta hasta el ancho de la unidad, con su pie.
fn mirror(b: &mut Builder, shape: &Shape, main: &super::Outline, m: &super::spec::Mirror) {
    let (l, h) = (shape.l, shape.h);
    let x0 = m.x * l;
    let x1 = x0 + m.length * l;
    let z0 = m.z * h;
    let z1 = z0 + m.height * h;
    let cap = shape.spec.colors.of(m.color);
    let trim = shape.spec.colors.trim;
    // Contorno de la carcasa en (x, z): superelipse, más llena atrás.
    let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let (ax, az) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
    let outline: Vec<(f64, f64)> = (0..12)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 12.0;
            let (s, c) = a.sin_cos();
            let e = 0.7;
            (
                cx + ax * c.signum() * c.abs().powf(e),
                cz + az * s.signum() * s.abs().powf(e),
            )
        })
        .collect();
    for sign in [1.0, -1.0] {
        let (_, edge) = shape.span(main, cx);
        let belt = shape.curve(&shape.spec.plan.belt, cx) * edge;
        let outer = edge - 0.004;
        let inner = (belt - 0.02).min(outer - 0.06);
        // Anillos a lo largo de y: base negra junto a la puerta, carcasa y
        // un remate más chico afuera.
        let ring = |y: f64, k: f64| -> Vec<Point3> {
            outline
                .iter()
                .map(|&(x, z)| [cx + (x - cx) * k, sign * y, cz + (z - cz) * k])
                .collect()
        };
        let stations = [
            (inner, 0.92, trim),
            (lerp(inner, outer, 0.3), 1.0, cap),
            (lerp(inner, outer, 0.85), 1.0, cap),
            (outer, 0.86, cap),
        ];
        let rings: Vec<Vec<Point3>> = stations.iter().map(|&(y, k, _)| ring(y, k)).collect();
        for s in 0..rings.len() - 1 {
            let rgb = stations[s].2;
            let (a, c) = (&rings[s], &rings[s + 1]);
            for k in 0..a.len() {
                let j = (k + 1) % a.len();
                let quad = [a[k], a[j], c[j], c[k]];
                b.polygon(rgb, &oriented(quad, sign), PARTS);
            }
        }
        // El anillo gira con su normal hacia -y: la tapa exterior del lado
        // izquierdo se invierte, y la interior del derecho.
        let mut end = rings[rings.len() - 1].clone();
        let mut base = rings[0].clone();
        if sign > 0.0 {
            end.reverse();
        } else {
            base.reverse();
        }
        b.polygon(cap, &end, PARTS);
        b.polygon(trim, &base, PARTS);
        // Pie hacia la puerta, bajo la carcasa.
        let (sx0, sx1) = (lerp(x0, x1, 0.15), lerp(x0, x1, 0.5));
        let (sy0, sy1) = (belt - 0.04, inner + 0.01);
        let (sz0, sz1) = (z0 - (z1 - z0) * 0.25, cz);
        if sy1 > sy0 {
            stalk(b, trim, [sx0, sx1], [sign * sy0, sign * sy1], [sz0, sz1]);
        }
    }
}

/// Un costado de la carcasa del espejo, con su normal hacia fuera: del
/// anillo interior al exterior gira al revés en el lado izquierdo.
fn oriented(mut quad: [Point3; 4], sign: f64) -> Vec<Point3> {
    if sign > 0.0 {
        quad.reverse();
    }
    quad.to_vec()
}

fn stalk(b: &mut Builder, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
    let (ya, yb) = (y[0].min(y[1]), y[0].max(y[1]));
    let p = |i: usize, j: usize, k: usize| [x[i], [ya, yb][j], z[k]];
    let faces = [
        [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)],
        [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
    ];
    for f in faces {
        b.polygon(rgb, &f, PARTS);
    }
}

/// Alerón sobre la luneta: prolonga el techo desde `from` hasta `to` (x),
/// con el ancho y la curva del borde del techo en `from`. Nace del techo con
/// espesor cero; su cara inferior sigue al techo hasta que la luneta baja y
/// deja ver la ranura bajo la punta.
fn spoiler(b: &mut Builder, shape: &Shape, main: &super::Outline, s: &super::spec::Spoiler) {
    let (l, h) = (shape.l, shape.h);
    let rgb = shape.spec.colors.of(s.color);
    let x0 = s.from * l;
    let section = shape.section(x0);
    let (_, w) = shape.span(main, x0);
    // Parte alta de la sección del techo en `from` (borde del techo al eje).
    let roof: Vec<(f64, f64)> = section[RAIL..].iter().map(|&(t, z)| (t * w, z)).collect();
    let top0 = roof[roof.len() - 1].1;
    let steps = 5;
    let rings: Vec<Vec<Point3>> = (0..=steps)
        .map(|k| {
            let t = k as f64 / steps as f64;
            let x = lerp(s.from, s.to, t) * l;
            let top = lerp(top0, s.top * h, t);
            // Cara inferior: el techo hasta `lift`, luego una recta que sube
            // hasta la punta.
            let lift = s.lift * l;
            let body = shape.heights(x)[4];
            let under = if x <= lift {
                body
            } else {
                let base = shape.heights(lift)[4];
                lerp(base, s.bottom * h, (x - lift) / (s.to * l - lift))
            };
            let bottom = under.max(body).min(top);
            let (lift, thick) = (top0 - top, top - bottom);
            // Borde izquierdo abajo, cara superior hasta el borde derecho,
            // y la cara inferior de vuelta: gira con la normal hacia +x.
            let mut ring: Vec<Point3> = Vec::new();
            for &(y, z) in &roof {
                ring.push([x, y + 0.0, z - lift]);
            }
            for &(y, z) in roof[..roof.len() - 1].iter().rev() {
                ring.push([x, -y, z - lift]);
            }
            for &(y, z) in &roof[..roof.len() - 1] {
                ring.push([x, -y, z - lift - thick]);
            }
            for &(y, z) in roof.iter().rev() {
                ring.push([x, y + 0.0, z - lift - thick]);
            }
            ring
        })
        .collect();
    // Cada anillo va de izquierda a derecha por arriba y vuelve por abajo
    // (antihorario visto desde atrás): las caras entre anillos miran hacia
    // fuera.
    for k in 0..steps {
        let (a, c) = (&rings[k], &rings[k + 1]);
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            b.polygon(rgb, &[a[i], a[j], c[j], c[i]], PARTS);
        }
    }
    // El anillo gira con la normal hacia +x: es la cara de la punta.
    b.polygon(rgb, &rings[steps], PARTS);
}

/// Parrilla de techo (`pods` de la ficha): una bandeja de tubos hasta el alto
/// de la pieza, con dos barras alrededor, los travesaños del piso y sus patas,
/// que bajan al borde del techo.
fn roof_rack(b: &mut Builder, shape: &Shape, rack: &super::spec::Pod) {
    /// Lado de los tubos y alto del borde de la bandeja (m).
    const TUBE: f64 = 0.03;
    const RIM: f64 = 0.13;
    let rgb = shape.spec.colors.of(rack.color.unwrap_or(Role::Trim));
    let [x0, x1] = rack.x.map(|x| x * shape.l);
    let half = rack.width * shape.ctx.half();
    let top = rack.top * shape.h;
    let floor = top - RIM;
    let sides = [[-half, TUBE - half], [half - TUBE, half]];
    let across = [TUBE - half, half - TUBE];
    for z in [[floor, floor + TUBE], [top - TUBE, top]] {
        for y in sides {
            b.cuboid(rgb, [x0, x1], y, z);
        }
        for x in [x0, x1 - TUBE] {
            b.cuboid(rgb, [x, x + TUBE], across, z);
        }
    }
    let at = |k: u32, of: u32| lerp(x0, x1 - TUBE, f64::from(k) / f64::from(of));
    for x in (0..=4).map(|k| at(k, 4)) {
        let roof = shape.section(x)[RAIL].1;
        for y in sides {
            b.cuboid(rgb, [x, x + TUBE], y, [roof, top - TUBE]);
        }
    }
    for x in (1..12).map(|k| at(k, 12)) {
        b.cuboid(rgb, [x, x + TUBE], across, [floor, floor + TUBE]);
    }
}

/// Paso de rueda: un panel oscuro tras cada neumático que cierra el hueco
/// del paso (se ve oscuro en vez de atravesar el auto). Es algo mayor que el
/// paso (la carrocería tapa el sobrante, sin rendijas junto al borde) y no
/// baja del borde inferior de la carrocería. Sus aristas no se ven: el borde
/// del paso ya es la línea.
fn wheel_wells(b: &mut Builder, shape: &Shape) {
    let trim = shape.spec.colors.trim;
    let grow = 0.025;
    for w in &shape.ctx.wheels {
        let (a, top, base) = shape.arch_shape(w);
        let (a, top) = (a + grow, top + grow);
        let sign = if w.left + w.right > 0.0 { 1.0 } else { -1.0 };
        let y = sign * (w.left.abs().min(w.right.abs()) - 0.015);
        let steps = 16;
        let mut points: Vec<Point3> = Vec::new();
        for k in 0..=steps {
            let angle = std::f64::consts::PI * (1.0 - k as f64 / steps as f64);
            let x = w.x + a * angle.cos();
            let floor = shape.heights_with(x, false)[0];
            let z = (base + (top - base) * angle.sin()).max(floor);
            points.push([x, y, z]);
        }
        if sign < 0.0 {
            points.reverse();
        }
        b.hidden_polygon(trim, &points, PARTS);
    }
}
