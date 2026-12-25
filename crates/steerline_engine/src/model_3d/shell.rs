//! Furgones y buses con ficha de forma (`spec::Spec`): carrocerías de caja.
//!
//! Como en los automóviles (`car`), la carrocería se barre estación por
//! estación con una sección de puntos fijos que siguen las curvas del perfil
//! lateral y de la planta, y las piezas de la ficha (vidrios, pilares,
//! puertas, faros, franjas de la librea) se recortan sobre esa misma
//! superficie. Cambia la sección: el costado sube recto hasta el borde del
//! techo (`profile.rail`), que se redondea con un radio fijo
//! (`shell.roof_radius`) hasta un techo casi plano; en el capó y el
//! parabrisas de un furgón ese radio es el de sus bordes. Las tapas del
//! frente y de la cola son caras planas: el frente de un bus, las puertas
//! traseras de un furgón.
//!
//! Además de lo de los automóviles, una pieza puede ir a un solo lado
//! (`sides`: las puertas de un bus, la puerta corrediza de un furgón),
//! pintarse solo en una tapa (`cap`), partirse con montantes verticales
//! (`mullions`, en x) o cortes en la vista frontal o trasera (`splits`, en u),
//! e ir entre las dos primeras ruedas (`between_axles`: las bodegas).
//! Los bajos no se pintan. Los espejos con brazo, los equipos del techo y las
//! pisaderas van en `fittings`.

use std::f64::consts::FRAC_PI_2;

use super::{
    curves::{closed, monotone, signed_distance},
    fittings,
    geom::lerp,
    spec::{Band, Curve, Region, RimStyle, Role, Shell, Sides, Spec},
    surface::{
        before, clip, ellipse_distance, inside, lerp_v, relief, smooth_max, Effect, Piece, Poly,
        RailLine, ShapeCurves, BAR, GROOVE, LINE, PLAIN, V,
    },
    Builder, Ctx, Hub, Outline, Point3, Wheel,
};

/// Segmentos del borde redondeado del techo (un cuarto de círculo) y de la
/// comba del techo hasta el eje.
const ARC: usize = 4;
const CROWN: usize = 3;
/// Puntos de la mitad izquierda de la sección, de abajo hacia el eje del
/// techo.
pub(super) const POINTS: usize = 9 + ARC + CROWN;
/// Índices de la sección: hombro, cintura, borde del techo y fin de su
/// redondeo (donde empieza el techo).
const SHOULDER: usize = 4;
const BELT: usize = 6;
pub(super) const RAIL: usize = 8;
pub(super) const ROOF: usize = RAIL + ARC;
/// Grupos de suavizado: sus bordes son líneas visibles.
const LOWER: u32 = 1;
const BODY: u32 = 2;
const UNDER: u32 = 3;
const NOSE: u32 = 4;
const TAIL: u32 = 5;
pub(super) const PARTS: u32 = 6;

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
    ellipse: Option<([f64; 2], [f64; 2])>,
    clear_of: Vec<([f64; 2], [f64; 2])>,
    below: Option<f64>,
    bar: bool,
    sharp: bool,
    arch_clear: bool,
    middle: f64,
    /// Solo a un lado: 1 el izquierdo (y > 0), -1 el derecho, 0 los dos.
    hand: f64,
    /// Solo en la tapa de este grupo (`NOSE` o `TAIL`).
    cap: Option<u32>,
    /// Montante o corte: eje (0 en x, 1 en y), posición (m) y ancho (m; con
    /// 0, el semiespacio hasta la posición, cuyo borde es la línea).
    cut: Option<(usize, f64, f64)>,
    /// La pieza de la ficha (su índice): los trozos de dentro de su contorno
    /// quedan marcados con él.
    region: Option<usize>,
    /// Solo recorta los trozos marcados por esta pieza (sus barras, sus
    /// montantes y sus cortes, sin volver a evaluar el contorno de la pieza,
    /// que a lo largo de su propio borde daría cortes al azar).
    only: Option<usize>,
}

impl Field {
    fn new(r: &Region, l: f64, half: f64, h: f64) -> Self {
        let outline = |c: &Option<Curve>, sx: f64| {
            c.as_ref().map(|c| {
                let scaled: Vec<[f64; 2]> = c.iter().map(|q| [q[0] * sx, q[1] * h]).collect();
                closed(&scaled, r.sharp, 10)
            })
        };
        let cap = match (r.cap, r.front.is_some(), r.rear.is_some()) {
            (true, true, _) => Some(NOSE),
            (true, false, true) => Some(TAIL),
            _ => None,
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
            below: None,
            bar: false,
            sharp: r.sharp,
            arch_clear: r.arch_clear,
            middle: l * 0.5,
            hand: match r.sides {
                Sides::Both => 0.0,
                Sides::Left => 1.0,
                Sides::Right => -1.0,
            },
            cap,
            cut: None,
            region: None,
            only: None,
        }
    }

    fn seam(r: &Region, l: f64, half: f64, h: f64) -> Self {
        let mut f = Self::new(r, l, half, h);
        f.effect = Effect::Seam;
        f
    }

    /// Labio de un paso de rueda: una costura en la elipse.
    fn lip(ellipse: ([f64; 2], [f64; 2]), l: f64) -> Self {
        Self {
            effect: Effect::Seam,
            band: Band::Lower,
            x: None,
            front: None,
            rear: None,
            side: None,
            rail_clear: None,
            round: 0.0,
            grow: 0.0,
            ellipse: Some(ellipse),
            clear_of: Vec::new(),
            below: None,
            bar: false,
            sharp: false,
            arch_clear: false,
            middle: l * 0.5,
            hand: 0.0,
            cap: None,
            cut: None,
            region: None,
            only: None,
        }
    }

    /// Una barra, un montante o un corte de la pieza `index`: solo su
    /// semiespacio o su franja, sobre los trozos marcados por la pieza.
    fn on_region(index: usize, l: f64) -> Self {
        let mut f = Self::lip(([0.0, 0.0], [1.0, 1.0]), l);
        f.ellipse = None;
        f.band = Band::Any;
        f.only = Some(index);
        f
    }

    /// El punto está sobre la línea propia de la pieza: la barra de una
    /// parrilla o el montante o corte (los demás, siempre).
    fn on_line(&self, v: &V) -> bool {
        if let Some(top) = self.below {
            return (v.p[2] - top).abs() < 1e-4;
        }
        match self.cut {
            Some((axis, at, width)) if width <= 0.0 => (v.p[axis] - at).abs() < 1e-4,
            _ => true,
        }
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
        // El lado va con un máximo simple: un término lejano en el máximo
        // suave correría todo el borde de la pieza (r / 2).
        let mut f = f - self.grow;
        if self.hand != 0.0 {
            f = f.max(-self.hand * y);
        }
        if let Some((axis, at, width)) = self.cut {
            let c = v.p[axis];
            f = f.max(if width > 0.0 {
                (c - at).abs() - width * 0.5
            } else {
                c - at
            });
        }
        f
    }

    /// La celda de la sección que va del punto `s - 0.5` al `s + 0.5` está
    /// en el tramo de la pieza. Se decide por celda (sus bordes son puntos
    /// de la sección): un tramo nunca corta una celda ni deja una línea en
    /// su borde.
    fn in_band(&self, s: f64) -> bool {
        let (belt, top) = (BELT as f64, RAIL as f64);
        match self.band {
            Band::Any => true,
            Band::Lower => s <= belt,
            Band::Rocker => s <= 1.0,
            Band::Doors => s >= 1.0 && s <= belt,
            Band::Side => s >= belt && s <= top,
            Band::Top => s >= top,
        }
    }
}

/// Las piezas de la ficha, en orden: cada una precedida por su marco negro
/// (la misma pieza ensanchada) y seguida por sus barras de parrilla, sus
/// montantes y sus cortes.
fn fields_of(spec: &Spec, l: f64, half: f64, h: f64) -> Vec<Field> {
    let mut fields: Vec<Field> = Vec::new();
    for (index, r) in spec.regions.iter().enumerate() {
        let mut main = if r.color.is_some() {
            if r.frame > 0.0 {
                let mut frame = Field::new(r, l, half, h);
                frame.effect = Effect::Paint(Role::Trim);
                frame.grow = r.frame;
                fields.push(frame);
            }
            Field::new(r, l, half, h)
        } else {
            Field::seam(r, l, half, h)
        };
        main.region = Some(index);
        fields.push(main);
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
                let mut bar = Field::on_region(index, l);
                bar.effect = Effect::Seam;
                bar.below = Some(lerp(low, high, k as f64 / r.stripes as f64) * h);
                bar.bar = true;
                fields.push(bar);
            }
        }
        let cuts = r
            .mullions
            .iter()
            .map(|&m| (0, m * l))
            .chain(r.splits.iter().map(|&s| (1, s * half)));
        for (axis, at) in cuts {
            let mut cut = Field::on_region(index, l);
            cut.effect = if r.mullion > 0.0 {
                Effect::Paint(Role::Trim)
            } else {
                Effect::Seam
            };
            cut.cut = Some((axis, at, r.mullion));
            fields.push(cut);
        }
    }
    fields
}

/// Las curvas de la ficha en metros, para una unidad de largo `l`, altura
/// `h` y ruedas `ctx.wheels`.
pub(super) struct Shape<'a> {
    pub spec: &'a Spec,
    pub ctx: &'a Ctx<'a>,
    pub l: f64,
    pub h: f64,
    main: &'a Outline,
    /// Semiancho izquierdo del contorno en planta por sus vértices, para
    /// interpolarlo suave (`None` si el contorno no es un flanco simple).
    flank: Option<Vec<[f64; 2]>>,
    opts: Shell,
}

impl Shape<'_> {
    /// Semianchos (derecho, izquierdo) del contorno en planta en `x`.
    pub fn span(&self, x: f64) -> (f64, f64) {
        match &self.flank {
            Some(flank) => {
                let y = monotone(flank, x);
                (-y, y)
            }
            None => self.main.span_at(x),
        }
    }

    /// Alturas en `x`: bajo, hombro, cintura, borde del techo y techo.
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
        let mut lower = h * self.curve(&p.lower, x);
        if arches {
            lower = lower.max(self.arch(x));
        }
        // El hombro sube sobre el paso de rueda si hace falta (hasta la
        // cintura): el paso despeja todo el neumático, sin una franja de
        // pintura sobre él.
        let shoulder = (h * self.curve(&p.shoulder, x))
            .max(lower + 0.02 * h)
            .min(belt);
        let lower = lower.min(shoulder - 0.02 * h).max(0.0);
        [lower, shoulder, belt, rail, top]
    }

    pub fn heights(&self, x: f64) -> [f64; 5] {
        self.heights_with(x, true)
    }

    /// Sección en `x`: puntos `(t, z)` de la mitad izquierda, de abajo hacia
    /// el eje del techo; `t` es la fracción del semiancho del contorno.
    pub fn section(&self, x: f64) -> [(f64, f64); POINTS] {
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
        // Sobre un paso de rueda el costado baja recto hasta el labio.
        let flush = self.arch_blend(x);
        let mut out = [(0.0, 0.0); POINTS];
        // (Sobre el paso, el borde baja casi a plomo: un chaflán ahí dejaría
        // una segunda línea junto al borde del paso.)
        out[0] = (lerp(s.rocker, 0.995, flush), zl);
        out[1] = (
            lerp(lerp(s.rocker, t_low, 0.8), 0.996, flush),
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
        out[7] = (lerp(tb, tr, 0.5), lerp(zb, zr, 0.5));
        out[RAIL] = (tr, zr);
        // Borde del techo: un cuarto de círculo (aplastado si el techo está
        // más cerca del borde que el radio), y la comba hasta el eje.
        let w = self.span(x).1.max(1e-6);
        let r = self.opts.roof_radius.max(0.0);
        let rx = r.min(0.45 * tr * w) / w;
        // Alto del redondeo: el radio, o lo que haya hasta el techo, con
        // una transición suave (un mínimo dejaría un quiebre en su línea).
        let rz = if r > 0.0 {
            r * ((zt - zr).max(0.0) / r).tanh()
        } else {
            0.0
        };
        for k in 1..=ARC {
            let a = FRAC_PI_2 * k as f64 / ARC as f64;
            out[RAIL + k] = (tr - rx * (1.0 - a.cos()), zr + rz * a.sin());
        }
        let (t_end, z_end) = out[ROOF];
        for k in 1..=CROWN {
            let f = 1.0 - k as f64 / CROWN as f64;
            out[ROOF + k] = (t_end * f, z_end + (zt - z_end) * (1.0 - f * f));
        }
        for k in 1..POINTS {
            out[k].1 = out[k].1.max(out[k - 1].1);
        }
        out
    }

    /// Altura de la carrocería en `x` a `y` metros del eje (sobre el techo:
    /// la sección en ese punto; fuera de él, el borde del techo).
    pub fn roof_at(&self, x: f64, y: f64) -> f64 {
        let section = self.section(x);
        let w = self.span(x).1.max(1e-6);
        let t = y.abs() / w;
        for k in RAIL..POINTS - 1 {
            let (a, b) = (section[k], section[k + 1]);
            if t <= a.0 && t >= b.0 {
                let f = if a.0 - b.0 > 1e-12 {
                    (a.0 - t) / (a.0 - b.0)
                } else {
                    0.0
                };
                return lerp(a.1, b.1, f);
            }
        }
        if t > section[RAIL].0 {
            section[RAIL].1
        } else {
            section[POINTS - 1].1
        }
    }

    /// La ficha con sus piezas `between_axles` ya en su lugar, en fracciones
    /// del largo como las demás, o `None` si no lleva ninguna.
    fn placed(&self) -> Option<Spec> {
        let axles = self.ctx.axles();
        let [first, next, ..] = axles.as_slice() else {
            return None;
        };
        if !self.spec.regions.iter().any(|r| r.between_axles) {
            return None;
        }
        let from = first.x + self.arch_shape(first).0;
        let to = next.x - self.arch_shape(next).0;
        let mut spec = self.spec.clone();
        for r in spec.regions.iter_mut().filter(|r| r.between_axles) {
            let side = r.side.iter_mut().flatten().map(|q| &mut q[0]);
            for x in side.chain(&mut r.mullions) {
                *x = lerp(from, to, *x) / self.l;
            }
        }
        Some(spec)
    }

    /// Estaciones: los vértices del contorno, los puntos de las curvas, los
    /// bordes de las piezas y, donde el perfil cambia rápido, más.
    fn stations(&self, fields: &[Field]) -> Vec<f64> {
        let (l, spec) = (self.l, self.spec);
        let mut hard: Vec<f64> = self.main.points.iter().map(|q| q.0).collect();
        hard.extend([0.0, l]);
        if let Some(top) = spec
            .profile
            .upper
            .iter()
            .max_by(|a, b| a[1].total_cmp(&b[1]))
        {
            hard.push(top[0] * l);
        }
        // Las puntas de cada paso de rueda (donde nace del zócalo) quedan
        // siempre: sin ellas el zócalo subiría en rampa hasta el paso.
        for w in self.ctx.axles() {
            let (a, _, _) = self.arch_shape(&w);
            hard.extend([w.x - a, w.x + a]);
        }
        hard.retain(|&x| (0.0..=l).contains(&x));
        hard.sort_by(f64::total_cmp);
        hard.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let mut xs: Vec<f64> = Vec::new();
        for f in fields.iter().filter(|f| f.band == Band::Top) {
            if let Some([a, b]) = f.x {
                xs.extend([a, b]);
            }
        }
        // El paso de rueda en pasos parejos de su media elipse, de no más de
        // 8 cm de arco (o de `section.arch_step`; al menos cada 15 grados):
        // su borde y su labio quedan como curvas parejas.
        let step = if spec.section.arch_step > 0.0 {
            spec.section.arch_step
        } else {
            0.08
        };
        let mut arches: Vec<(f64, f64)> = Vec::new();
        for w in self.ctx.axles() {
            let (a, top, base) = self.arch_shape(&w);
            let arc = std::f64::consts::PI * (a + (top - base)) * 0.5;
            let n = ((arc / step).ceil() as usize).max(12);
            let at: Vec<f64> = (0..=n)
                .map(|k| w.x - a * (std::f64::consts::PI * k as f64 / n as f64).cos())
                .collect();
            for (k, &x) in at.iter().enumerate() {
                let gap = if k == 0 || k == n {
                    continue;
                } else {
                    0.4 * (x - at[k - 1]).min(at[k + 1] - x)
                };
                arches.push((x, gap));
            }
        }
        // Las piezas vistas de lado tienen una estación en cada punta de su
        // contorno (y del de su marco); una corta y redondeada (una
        // manilla, un faro), cinco más por dentro para sus puntas redondas.
        for f in fields {
            if let Some(side) = &f.side {
                let (lo, hi) = side
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                        (a.min(q[0]), b.max(q[0]))
                    });
                xs.extend([lo - f.grow, hi + f.grow]);
                if !f.sharp && f.effect != Effect::Seam && f.cut.is_none() && hi - lo < 0.3 {
                    arches.extend([0.04, 0.18, 0.5, 0.82, 0.96].map(|t| (lerp(lo, hi, t), 0.003)));
                }
            }
        }
        for r in spec.regions.iter().filter(|r| r.sharp) {
            if let Some(side) = &r.side {
                xs.extend(side.iter().map(|q| q[0] * l));
            }
        }
        // Donde la línea de una pieza que no entra en los labios llega a un
        // labio, una estación justo ahí.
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
        // Un montante con ancho, una estación por su medio (más angosto que
        // una celda, no tocaría ningún vértice). Va primero: la de otra pieza
        // o la de un paso de rueda, a unos milímetros, se la quitaría.
        let bars: Vec<(f64, f64)> = fields
            .iter()
            .filter_map(|f| f.cut)
            .filter(|&(axis, at, width)| axis == 0 && width > 0.0 && at > 0.0 && at < l)
            .map(|(_, at, width)| (at, width))
            .collect();
        for &(at, width) in &bars {
            merge(&mut kept, at, width * 0.5);
        }
        // Los pasos de una rueda le dejan más lugar a un montante que entre
        // sí: con uno a cada lado a unos milímetros, el vidrio hundido de una
        // ventana quebraría la chapa bajo su montante.
        for (x, gap) in arches {
            if bars.iter().all(|&(at, _)| (at - x).abs() >= 1.75 * gap) {
                merge(&mut kept, x, gap);
            }
        }
        for x in xs {
            merge(&mut kept, x, 0.012);
        }
        // Relleno parejo: no más de 50 cm entre estaciones (donde el perfil
        // se curva, el refinamiento de abajo pone más).
        kept.sort_by(f64::total_cmp);
        let mut filled = vec![kept[0]];
        for w in kept.windows(2) {
            let steps = ((w[1] - w[0]) / 0.50).ceil().max(1.0) as usize;
            for k in 1..steps {
                filled.push(lerp(w[0], w[1], k as f64 / steps as f64));
            }
            filled.push(w[1]);
        }
        let mut xs = filled;
        // Más estaciones donde el perfil o la planta se curvan.
        let curves = |x: f64| {
            let [a, b, c, d, e] = self.heights_with(x, false);
            [a, b, c, d, e, self.span(x).1]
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
                if off > 0.003 && b - a > 0.01 {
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

    fn wheels(&self) -> &[Wheel] {
        &self.ctx.wheels
    }
}

/// Celda de la superficie con su color base, su grupo de suavizado y
/// cuáles de sus aristas van a lo largo de la sección (verticales en el
/// costado y en las tapas).
struct Cell {
    poly: Poly,
    base: Role,
    group: u32,
    vertical: [bool; 4],
}

/// Fracciones de `p0` a `p1` en el medio de cada tramo del segmento que
/// queda dentro del polígono sin tocar sus puntas.
fn inside_midpoints(poly: &[[f64; 2]], p0: [f64; 2], p1: [f64; 2]) -> Vec<f64> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let d = [p1[0] - p0[0], p1[1] - p0[1]];
    let mut ts: Vec<f64> = Vec::new();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let den = d[0] * e[1] - d[1] * e[0];
        if den.abs() < 1e-15 {
            continue;
        }
        let w = [a[0] - p0[0], a[1] - p0[1]];
        let t = (w[0] * e[1] - w[1] * e[0]) / den;
        let u = (w[0] * d[1] - w[1] * d[0]) / den;
        if (0.0..1.0).contains(&u) && t > 0.0 && t < 1.0 {
            ts.push(t);
        }
    }
    ts.sort_by(f64::total_cmp);
    let mut inside = signed_distance(poly, p0) < 0.0;
    let mut out = Vec::new();
    let mut prev = 0.0;
    for &t in &ts {
        if inside && prev > 0.0 {
            out.push((prev + t) * 0.5);
        }
        inside = !inside;
        prev = t;
    }
    out
}

/// Puntos donde partir la arista `a`-`b` (a lo largo de la sección) de una
/// celda del grupo `group`: el medio de cada tramo de ella que cae dentro
/// del contorno de una pieza sin tocar sus puntas. Así una pieza más chica
/// que la celda (una manilla, un riel delgado, un faro redondo) queda con un
/// vértice dentro y se recorta. Dependen solo de la arista: las dos celdas
/// que la comparten la parten en los mismos puntos.
fn edge_splits(fields: &[Field], a: &V, b: &V, group: u32) -> Vec<(f64, V)> {
    let flip = !before(a, b);
    let (lo, hi) = if flip { (b, a) } else { (a, b) };
    let x = (lo.p[0] + hi.p[0]) * 0.5;
    let y = (lo.p[1] + hi.p[1]) * 0.5;
    let mut ts: Vec<f64> = Vec::new();
    for f in fields {
        if f.cap.is_some_and(|g| g != group) || f.hand * y < 0.0 {
            continue;
        }
        if f.x.is_some_and(|[p, q]| x < p || x > q) {
            continue;
        }
        if let Some(poly) = &f.side {
            ts.extend(inside_midpoints(
                poly,
                [lo.p[0], lo.p[2]],
                [hi.p[0], hi.p[2]],
            ));
        }
        let face = if x <= f.middle { &f.front } else { &f.rear };
        if let Some(poly) = face {
            ts.extend(inside_midpoints(
                poly,
                [lo.p[1].abs(), lo.p[2]],
                [hi.p[1].abs(), hi.p[2]],
            ));
        }
    }
    ts.retain(|&t| t > 1e-3 && t < 1.0 - 1e-3);
    ts.sort_by(f64::total_cmp);
    ts.dedup_by(|p, q| (*p - *q).abs() < 1e-3);
    let mut out: Vec<(f64, V)> = ts
        .into_iter()
        .map(|t| (if flip { 1.0 - t } else { t }, lerp_v(lo, hi, t)))
        .collect();
    if flip {
        out.reverse();
    }
    out
}

/// La celda partida en peldaños entre sus dos aristas verticales, por los
/// puntos de corte de cada una (`edge_splits`): cuadriláteros cuando ambas
/// tienen un punto a la misma altura relativa, triángulos si no. Cada trozo
/// queda cruzado a lo más una vez por el borde de una pieza chica, y el corte
/// lo sigue. Los trozos giran como la celda y las aristas que caen sobre las
/// de la celda guardan su clase.
fn ladder(cell: &Cell, fields: &[Field]) -> Vec<Poly> {
    let poly = &cell.poly;
    let n = poly.v.len();
    let Some(va) = (0..n).find(|&k| cell.vertical[k]) else {
        return vec![poly.clone()];
    };
    if n != 4 || cell.group == UNDER || !cell.vertical[(va + 2) % 4] {
        return vec![poly.clone()];
    }
    let vb = (va + 2) % 4;
    let chain = |k: usize| -> Vec<(f64, V)> {
        let (a, b) = (poly.v[k], poly.v[(k + 1) % 4]);
        let mut out = vec![(0.0, a)];
        out.extend(edge_splits(fields, &a, &b, cell.group));
        out.push((1.0, b));
        out
    };
    let a = chain(va);
    let mut b = chain(vb);
    if a.len() == 2 && b.len() == 2 {
        return vec![poly.clone()];
    }
    // B al revés: ambas cadenas van del lado de la arista `vb + 1` al de la
    // `va + 1`.
    b.reverse();
    for q in &mut b {
        q.0 = 1.0 - q.0;
    }
    let (ea, eb) = (poly.e[va], poly.e[vb]);
    let (top, bottom) = (poly.e[(va + 1) % 4], poly.e[(vb + 1) % 4]);
    let (m, k) = (a.len() - 1, b.len() - 1);
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < m || j < k {
        let step_a = i < m && (j == k || a[i + 1].0 <= b[j + 1].0 + 1e-9);
        let step_b = j < k && (i == m || b[j + 1].0 <= a[i + 1].0 + 1e-9);
        let first = i == 0 && j == 0;
        let (ni, nj) = (i + usize::from(step_a), j + usize::from(step_b));
        let last = ni == m && nj == k;
        let mut v = vec![a[i].1];
        let mut e = Vec::new();
        if step_a {
            v.push(a[ni].1);
            e.push(ea);
        }
        e.push(if last { top } else { PLAIN });
        if step_b {
            v.push(b[nj].1);
            e.push(eb);
        }
        v.push(b[j].1);
        e.push(if first { bottom } else { PLAIN });
        out.push(Poly { v, e });
        (i, j) = (ni, nj);
    }
    out
}

/// Recorta las piezas de la ficha sobre la celda. Los bajos no se pintan;
/// una pieza de una tapa solo recorta las celdas de esa tapa.
fn cut(fields: &[Field], rail: &RailLine, cell: &Cell, out: &mut Vec<Piece>) {
    let mut pieces: Vec<(Poly, Role, Option<usize>)> = ladder(cell, fields)
        .into_iter()
        .map(|p| (p, cell.base, None))
        .collect();
    // Lugar de la celda en la sección: el medio de sus puntos.
    let s = cell.poly.v.iter().map(|v| v.s).sum::<f64>() / cell.poly.v.len() as f64;
    for field in fields {
        if cell.group == UNDER || field.cap.is_some_and(|g| g != cell.group) || !field.in_band(s) {
            continue;
        }
        let mut next = Vec::with_capacity(pieces.len() + 1);
        for (poly, role, tag) in pieces {
            if field.only.is_some_and(|r| tag != Some(r)) {
                next.push((poly, role, tag));
                continue;
            }
            let fs: Vec<f64> = poly.v.iter().map(|v| field.eval(v, rail)).collect();
            let (painted, marked) = match field.effect {
                Effect::Paint(new) if field.only.is_some() => (new, tag),
                Effect::Paint(new) => (new, field.region),
                Effect::Seam => (role, field.region.or(tag)),
            };
            if fs.iter().all(|&v| inside(v)) {
                next.push((poly, painted, marked));
            } else if !fs.iter().any(|&v| inside(v)) {
                next.push((poly, role, tag));
            } else {
                let chord = match field.effect {
                    Effect::Paint(_) => PLAIN,
                    Effect::Seam if field.bar => BAR,
                    Effect::Seam => GROOVE,
                };
                let eval = |v: &V| field.eval(v, rail);
                let keep = |v: &V| field.on_line(v);
                let [within, without] = clip(&poly, &fs, &eval, chord, &keep);
                next.extend(within.into_iter().map(|p| (p, painted, marked)));
                next.extend(without.into_iter().map(|p| (p, role, tag)));
            }
        }
        pieces = next;
    }
    // Las piezas cromadas y los faros de los costados se sombrean de una
    // pieza aunque crucen el hombro.
    out.extend(pieces.into_iter().map(|(poly, role, _)| Piece {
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

/// Columnas parejas de las tapas del frente y de la cola.
const COLUMNS: usize = 10;

/// Columnas de una tapa (fracciones de izquierda a derecha de su anillo, de
/// semiancho `w` en el hombro): las parejas, una por el medio de cada pieza
/// de la tapa (a cada lado) y una en cada corte.
fn cap_columns(fields: &[Field], w: f64, front: bool) -> Vec<f64> {
    let w = w.abs().max(1e-6);
    let group = if front { NOSE } else { TAIL };
    let mut ys: Vec<f64> = Vec::new();
    for f in fields {
        if f.cap.is_some_and(|g| g != group) {
            continue;
        }
        if let Some(poly) = if front { &f.front } else { &f.rear } {
            let (lo, hi) = poly
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                    (a.min(q[0]), b.max(q[0]))
                });
            let mid = (lo.max(0.0) + hi.min(w)) * 0.5;
            ys.extend([mid, -mid]);
        }
        if let Some((1, at, _)) = f.cut {
            ys.push(at);
        }
    }
    let mut out: Vec<f64> = (0..=COLUMNS).map(|c| c as f64 / COLUMNS as f64).collect();
    out.extend(
        ys.into_iter()
            .map(|y| (1.0 - y / w) * 0.5)
            .filter(|u| *u > 0.0 && *u < 1.0),
    );
    out.sort_by(f64::total_cmp);
    out.dedup_by(|p, q| (*p - *q).abs() < 0.008);
    // La última es siempre el borde de la tapa: sin ella quedaría abierta.
    if let Some(last) = out.last_mut() {
        *last = 1.0;
    }
    out
}

/// La carrocería del furgón o del bus de la ficha; devuelve la llanta.
pub(super) fn build(b: &mut Builder, c: &Ctx, spec: &Spec) -> Hub {
    let (l, h, half) = (c.l, c.h, c.half());
    let main = &c.bodies[0];
    b.mesh(spec.colors.paint);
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
    let opts = spec.shell.clone().unwrap_or_default();
    let shape = |spec| Shape {
        spec,
        ctx: c,
        l,
        h,
        main,
        flank: flank.clone(),
        opts: opts.clone(),
    };
    let placed = shape(spec).placed();
    let spec = placed.as_ref().unwrap_or(spec);
    let shape = shape(spec);
    let mut fields = fields_of(spec, l, half, h);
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
    for &lip in &lips {
        fields.push(Field::lip(lip, l));
    }
    let rail = match (spec.profile.rail.first(), spec.profile.rail.last()) {
        (Some(a), Some(z)) => {
            let (x0, x1) = (a[0] * l, z[0] * l);
            let count = (((x1 - x0) / 0.015).ceil() as usize).max(1);
            let dx = (x1 - x0) / count as f64;
            let points = (0..=count)
                .map(|k| {
                    let x = x0 + dx * k as f64;
                    let (_, w) = shape.span(x);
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
    let xs = shape.stations(&fields);
    let rings: Vec<(Vec<V>, Vec<V>)> = xs
        .iter()
        .map(|&x| {
            let (right, left) = shape.span(x);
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
    let group_of = |segment: usize| {
        if segment < SHOULDER && spec.section.shoulder_crease {
            LOWER
        } else {
            BODY
        }
    };
    let line_at = |s: usize| {
        let shown = (s == BELT && shape.opts.belt_line)
            || (s == RAIL && shape.opts.rail_line)
            || (s == ROOF && shape.opts.roof_line);
        if shown {
            LINE
        } else {
            PLAIN
        }
    };
    let mut cells: Vec<Cell> = Vec::new();
    for k in 0..rings.len() - 1 {
        let ((l0, r0), (l1, r1)) = (&rings[k], &rings[k + 1]);
        for i in 0..POINTS - 1 {
            let group = group_of(i);
            cells.push(Cell {
                poly: Poly {
                    v: vec![l0[i], l0[i + 1], l1[i + 1], l1[i]],
                    e: vec![PLAIN, line_at(i + 1), PLAIN, line_at(i)],
                },
                base: Role::Paint,
                group,
                vertical: [true, false, true, false],
            });
            cells.push(Cell {
                poly: Poly {
                    v: vec![r0[i], r1[i], r1[i + 1], r0[i + 1]],
                    e: vec![line_at(i), PLAIN, line_at(i + 1), PLAIN],
                },
                base: Role::Paint,
                group,
                vertical: [false, true, false, true],
            });
        }
        cells.push(Cell {
            poly: Poly {
                v: vec![l0[0], l1[0], r1[0], r0[0]],
                e: vec![PLAIN; 4],
            },
            base: Role::Trim,
            group: UNDER,
            vertical: [false; 4],
        });
    }
    // Tapas del frente y de la cola, en franjas y columnas: las parejas y
    // una por el medio de cada pieza de la tapa (y en cada corte).
    for (k, front) in [(0, true), (rings.len() - 1, false)] {
        let (left, right) = &rings[k];
        let at = |i: usize, u: f64| lerp_v(&left[i], &right[i], u);
        let columns = cap_columns(&fields, left[SHOULDER].p[1], front);
        for i in 0..POINTS - 1 {
            if (left[i + 1].p[2] - left[i].p[2]).abs() < 1e-6 {
                continue;
            }
            for col in columns.windows(2) {
                let (u0, u1) = (col[0], col[1]);
                let (points, vertical) = if front {
                    (
                        vec![at(i, u0), at(i, u1), at(i + 1, u1), at(i + 1, u0)],
                        [false, true, false, true],
                    )
                } else {
                    (
                        vec![at(i, u0), at(i + 1, u0), at(i + 1, u1), at(i, u1)],
                        [true, false, true, false],
                    )
                };
                cells.push(Cell {
                    poly: Poly {
                        v: points,
                        e: vec![PLAIN; 4],
                    },
                    base: Role::Paint,
                    group: if front { NOSE } else { TAIL },
                    vertical,
                });
            }
        }
    }
    let mut pieces: Vec<Piece> = Vec::new();
    for cell in &cells {
        cut(&fields, &rail, cell, &mut pieces);
    }
    relief(&mut pieces, &main.points, &[]);
    for piece in &pieces {
        let mut points: Vec<Point3> = piece.poly.v.iter().map(|v| v.p).collect();
        let mut edges = piece.edges();
        // El abanico de caras parte de su esquina más marcada: desde un punto
        // sobre un lado recto (el corte que comparte con la celda vecina)
        // saldría un triángulo sin área.
        let apex = sharpest(&points);
        points.rotate_left(apex);
        edges.rotate_left(apex);
        b.polygon_with_edges(spec.colors.of(piece.role), &points, &edges, piece.group);
    }
    if let Some(m) = &spec.mirror {
        fittings::mirror(b, &shape, m);
    }
    fittings::pods(b, &shape);
    fittings::steps(b, &shape);
    wheel_wells(b, &shape);
    if spec.wheels.cover {
        Hub::Cover
    } else {
        match spec.wheels.rim {
            RimStyle::Rayos => Hub::Spokes(spec.wheels.spokes.clamp(3, 12)),
            RimStyle::Acero => Hub::Steel,
            RimStyle::Tractor => Hub::Farm,
        }
    }
}

/// El punto del polígono donde su borde dobla más (el largo del producto
/// cruz de sus dos lados, relativo a su largo).
fn sharpest(points: &[Point3]) -> usize {
    let n = points.len();
    let turn = |k: usize| {
        let (a, b, c) = (points[(k + n - 1) % n], points[k], points[(k + 1) % n]);
        let (u, w) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - b[0], c[1] - b[1], c[2] - b[2]],
        );
        let x = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let len = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        len(x) / (len(u) * len(w)).max(1e-30)
    };
    (0..n)
        .max_by(|&a, &b| turn(a).total_cmp(&turn(b)))
        .unwrap_or(0)
}

/// Paso de rueda: un panel oscuro tras cada neumático que cierra el hueco
/// del paso. Sus aristas no se ven: el borde del paso ya es la línea.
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
            let z = (base + (top - base) * angle.sin()).max(floor).min(shape.h);
            points.push([x.clamp(0.0, shape.l), y, z]);
        }
        if sign < 0.0 {
            points.reverse();
        }
        b.hidden_polygon(trim, &points, PARTS);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        curves::monotone,
        spec::{self, Sides},
        Mesh, Point3, VehicleModel,
    };
    use crate::{library::builtin, Vehicle};

    fn vehicle(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    /// El frente del vehículo: su x más grande.
    fn nose(meshes: &[Mesh]) -> f64 {
        (meshes.iter().flat_map(|m| &m.vertices))
            .map(|p| p[0])
            .fold(f64::MIN, f64::max)
    }

    /// Aristas visibles de la malla, como pares de puntos.
    fn shown(mesh: &Mesh) -> Vec<(Point3, Point3)> {
        let mut out = Vec::new();
        for face in &mesh.faces {
            let ids = face.indices();
            for k in 0..ids.len() {
                if face.edge_visible(k) {
                    out.push((
                        mesh.vertices[ids[k]],
                        mesh.vertices[ids[(k + 1) % ids.len()]],
                    ));
                }
            }
        }
        out
    }

    /// La puerta del motor de los autocares (una costura de la ficha del
    /// BUS-12, que heredan muchos) se ve entera a cada lado que la lleva, como
    /// la dibuja OCS, y sus cierres y los de la rejilla no siguen más allá.
    #[test]
    fn the_engine_door_of_a_coach_is_drawn_whole() {
        let cos1 = 1f64.to_radians().cos();
        let mut coaches = 0;
        for v in builtin() {
            let Some(spec) = spec::for_vehicle(v.catalogue_id()) else {
                continue;
            };
            let region = |name: &str| spec.regions.iter().find(|r| r.name == name);
            let outline = |r: &spec::Region| -> Option<[[f64; 2]; 2]> {
                let side = r.side.as_ref()?;
                let (l, h) = (v.units[0].length, v.units[0].height.as_ref()?.metres);
                Some([
                    [side[0][0] * l, side[2][0] * l],
                    [side[0][1] * h, side[2][1] * h],
                ])
            };
            let (Some(cover), Some(grille)) = (
                region("puerta del motor"),
                region("rejilla del radiador").and_then(outline),
            ) else {
                continue;
            };
            let door = outline(cover).unwrap();
            coaches += 1;
            let meshes = VehicleModel::aligned(&v).unwrap();
            let nose = nose(&meshes);
            // Las aristas que se dibujan junto a la puerta: `[x, z]` de sus
            // puntas y su lado.
            let mut edges: Vec<([f64; 2], [f64; 2], bool)> = Vec::new();
            for mesh in &meshes {
                let mut faces = std::collections::HashMap::new();
                for face in &mesh.faces {
                    let ids = face.indices();
                    for k in 0..ids.len() {
                        let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
                        let sides: &mut Vec<_> = faces.entry((a.min(b), a.max(b))).or_default();
                        sides.push((
                            super::super::face_normal(face, &mesh.vertices),
                            face.edge_visible(k),
                        ));
                    }
                }
                for ((a, b), sides) in faces {
                    let smooth = sides.len() == 2
                        && (0..3).map(|c| sides[0].0[c] * sides[1].0[c]).sum::<f64>() >= cos1;
                    if smooth || !sides.iter().any(|s| s.1) {
                        continue;
                    }
                    let (p, q) = (mesh.vertices[a], mesh.vertices[b]);
                    edges.push(([nose - p[0], p[2]], [nose - q[0], q[2]], p[1] > 0.0));
                }
            }
            // Los tramos dibujados sobre la recta `axis` = `at` (0, x; 1, z).
            let along = |left: bool, axis: usize, at: f64, from: f64, to: f64| {
                let mut spans: Vec<[f64; 2]> = edges
                    .iter()
                    .filter(|e| {
                        e.2 == left && [e.0, e.1].iter().all(|p| (p[axis] - at).abs() < 0.008)
                    })
                    .map(|e| {
                        [
                            e.0[1 - axis].min(e.1[1 - axis]),
                            e.0[1 - axis].max(e.1[1 - axis]),
                        ]
                    })
                    .filter(|s| s[1] > from - 0.2 && s[0] < to + 0.2)
                    .collect();
                spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
                spans
            };
            for left in [true, false] {
                if cover.sides == if left { Sides::Right } else { Sides::Left } {
                    continue;
                }
                for (axis, k) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let [from, to] = door[1 - axis];
                    let mut end = from;
                    for [a, b] in along(left, axis, door[axis][k], from, to) {
                        if a < end + 0.01 {
                            end = end.max(b);
                        }
                    }
                    assert!(
                        end > to - 0.01,
                        "{}: borde {axis}{k} cortado en {end:.3} m de {to:.3}",
                        v.id
                    );
                }
                for part in [door, grille] {
                    let [from, to] = part[1];
                    for x in part[0] {
                        for [a, b] in along(left, 0, x, from, to) {
                            assert!(
                                a > door[1][0] - 0.01 && b < door[1][1] + 0.01,
                                "{}: un trazo suelto en x = {x:.3} m, de {a:.3} a {b:.3} m",
                                v.id
                            );
                        }
                    }
                }
            }
        }
        assert!(coaches > 20, "{coaches}");
    }

    /// Cada montante con ancho de un furgón o un bus se ve: alguna estación de
    /// su malla cae dentro de él, aunque a unos milímetros pase el borde de
    /// otra pieza o un paso de rueda.
    #[test]
    fn every_bar_of_a_bus_reaches_the_mesh() {
        let mut bars = 0;
        for v in builtin() {
            let regions = spec::for_vehicle(v.catalogue_id()).map_or(&[][..], |s| &s.regions);
            let (l, meshes) = (v.units[0].length, VehicleModel::aligned(&v).unwrap());
            let nose = nose(&meshes);
            for r in regions
                .iter()
                .filter(|r| r.mullion > 0.0 && !r.between_axles)
            {
                for at in r.mullions.iter().map(|m| m * l) {
                    bars += 1;
                    let inside = |p: &Point3| (nose - p[0] - at).abs() < r.mullion * 0.5;
                    assert!(
                        meshes.iter().flat_map(|m| &m.vertices).any(inside),
                        "{}, «{}»: el montante de {at:.3} m",
                        v.id,
                        r.name
                    );
                }
            }
        }
        assert!(bars > 700, "{bars}");
    }

    /// Las barras de una pieza de costado de un furgón o un bus se dibujan de
    /// lado a lado de su contorno, también si la pieza no lleva color (la toma
    /// de aire de los Eletra).
    #[test]
    fn every_slat_of_a_side_grille_is_drawn_whole() {
        let mut slats = 0;
        for v in builtin() {
            let Some(spec) = spec::for_vehicle(v.catalogue_id()) else {
                continue;
            };
            if spec.heavy.is_some() || spec.pickup.is_some() {
                continue;
            }
            let (l, h) = (
                v.units[0].length,
                v.units[0].height.as_ref().unwrap().metres,
            );
            let grilles: Vec<_> = spec
                .regions
                .iter()
                .filter(|r| r.stripes > 1 && r.sharp && r.front.is_none() && r.rear.is_none())
                .collect();
            if grilles.is_empty() {
                continue;
            }
            let meshes = VehicleModel::aligned(&v).unwrap();
            let nose = nose(&meshes);
            for r in grilles {
                let side = r.side.as_ref().unwrap();
                let zs = side.iter().map(|q| q[1]);
                let (low, high) = (
                    zs.clone().fold(f64::MAX, f64::min),
                    zs.fold(f64::MIN, f64::max),
                );
                for k in 1..r.stripes {
                    let z = (low + (high - low) * k as f64 / r.stripes as f64) * h;
                    // Donde el contorno pasa por esa altura.
                    let mut xs: Vec<f64> = (0..side.len())
                        .filter_map(|i| {
                            let (a, b) = (side[i], side[(i + 1) % side.len()]);
                            let (za, zb) = (a[1] * h, b[1] * h);
                            ((za > z) != (zb > z))
                                .then(|| (a[0] + (b[0] - a[0]) * (z - za) / (zb - za)) * l)
                        })
                        .collect();
                    xs.sort_by(f64::total_cmp);
                    let (from, to) = (xs[0].max(0.0), xs[xs.len() - 1].min(l));
                    for left in [true, false] {
                        let on_side = match r.sides {
                            Sides::Both => true,
                            Sides::Left => left,
                            Sides::Right => !left,
                        };
                        if !on_side {
                            continue;
                        }
                        slats += 1;
                        let mut drawn: Vec<(f64, f64)> = Vec::new();
                        for m in &meshes {
                            for f in &m.faces {
                                let ids = f.indices();
                                for e in (0..ids.len()).filter(|&e| f.edge_visible(e)) {
                                    let (a, b) =
                                        (m.vertices[ids[e]], m.vertices[ids[(e + 1) % ids.len()]]);
                                    let level = |p: Point3| {
                                        (p[2] - z).abs() < 0.01
                                            && (p[1] > 0.0) == left
                                            && p[1].abs() > 0.5
                                    };
                                    if level(a) && level(b) {
                                        let (p, q) = (nose - a[0], nose - b[0]);
                                        drawn.push((p.min(q), p.max(q)));
                                    }
                                }
                            }
                        }
                        let steps = 40;
                        let seen = (0..steps)
                            .map(|i| from + (to - from) * (i as f64 + 0.5) / steps as f64)
                            .filter(|x| drawn.iter().any(|d| d.0 - 1e-3 <= *x && *x <= d.1 + 1e-3))
                            .count();
                        assert!(
                            seen * 10 >= steps * 9,
                            "{}, «{}»: la barra {k} a {z:.3} m se dibuja en {seen} de {steps} puntos",
                            v.id,
                            r.name
                        );
                    }
                }
            }
        }
        assert!(slats > 10, "{slats}");
    }

    /// Las bodegas de un autocar (`between_axles`) van entre la primera rueda
    /// y la siguiente en cada ficha que las hereda, y a los dos costados: sus
    /// juntas, barras oscuras angostas, no caen sobre un paso de rueda.
    #[test]
    fn the_luggage_bays_of_a_coach_fit_between_its_wheels() {
        let mut coaches = 0;
        for v in builtin() {
            let Some(spec) = spec::for_vehicle(v.catalogue_id()) else {
                continue;
            };
            let Some(bays) = spec
                .regions
                .iter()
                .find(|r| r.between_axles && r.mullion > 0.0)
            else {
                continue;
            };
            coaches += 1;
            let meshes = VehicleModel::aligned(&v).unwrap();
            let (nose, u) = (nose(&meshes), &v.units[0]);
            let z = 0.38 * u.height.as_ref().unwrap().metres;
            let first = u.steer_axle.as_ref().unwrap().position;
            let trim = meshes.iter().find(|m| m.rgb == spec.colors.trim).unwrap();
            // Donde cada neumático toca el suelo.
            let tyres: Vec<f64> = (meshes.iter().flat_map(|m| &m.vertices))
                .filter(|p| p[2] < 0.01)
                .map(|p| nose - p[0])
                .collect();
            for left in [true, false] {
                let mut joints: Vec<f64> = trim
                    .faces
                    .iter()
                    .filter_map(|f| {
                        let at = |c: usize| f.indices().iter().map(move |&i| trim.vertices[i][c]);
                        let ends = |c| {
                            (
                                at(c).fold(f64::MAX, f64::min),
                                at(c).fold(f64::MIN, f64::max),
                            )
                        };
                        let ((x0, x1), (y0, y1), (z0, z1)) = (ends(0), ends(1), ends(2));
                        let side = if left { y0 > 0.8 } else { y1 < -0.8 };
                        let x = nose - (x0 + x1) * 0.5;
                        let thin = x1 - x0 < 0.02 && z0 < z && z1 > z;
                        (side && thin && x > first && x < u.length * 0.8).then_some(x)
                    })
                    .collect();
                joints.sort_by(f64::total_cmp);
                joints.dedup_by(|a, b| (*a - *b).abs() < 0.02);
                assert_eq!(joints.len(), bays.mullions.len(), "{}: {joints:.2?}", v.id);
                for x in joints {
                    assert!(
                        tyres.iter().all(|w| (x - w).abs() > 0.4),
                        "{}: una junta en {x:.2} m, sobre una rueda",
                        v.id
                    );
                }
            }
        }
        assert!(coaches > 20, "{coaches}");
    }

    /// El furgón de su ficha: la pintura primero y sus colores; los vidrios
    /// hundidos (solo tocan la pintura en la cintura, al pie del vidrio de la
    /// puerta); la puerta corrediza, solo a la derecha; y la manilla de la
    /// puerta, más chica que una celda de la superficie, recortada a ambos
    /// lados.
    #[test]
    fn the_daily_van_follows_its_shape_spec() {
        let id = "ficha-furgon-iveco-daily-42s-3520-2026";
        let v = vehicle(id);
        let spec = spec::for_vehicle(id).expect("ficha de forma");
        assert!(spec
            .colors
            .paint_note
            .contains("color de catálogo del modelo"));
        let meshes = VehicleModel::aligned(&v).unwrap();
        assert_eq!(meshes[0].rgb, spec.colors.paint);
        let mesh = |rgb: [u8; 3]| meshes.iter().find(|m| m.rgb == rgb).expect("malla");
        let (paint, glass, trim) = (
            mesh(spec.colors.paint),
            mesh(spec.colors.glass),
            mesh(spec.colors.trim),
        );
        let (l, h) = (
            v.units[0].length,
            v.units[0].height.as_ref().unwrap().metres,
        );
        let front = meshes
            .iter()
            .flat_map(|m| &m.vertices)
            .map(|p| p[0])
            .fold(f64::NEG_INFINITY, f64::max);
        let keys = |m: &Mesh| -> std::collections::HashSet<[u64; 3]> {
            m.vertices.iter().map(|p| p.map(f64::to_bits)).collect()
        };
        for key in keys(paint).intersection(&keys(glass)) {
            let p = key.map(f64::from_bits);
            let belt = h * monotone(&spec.profile.belt, (front - p[0]) / l);
            assert!((p[2] - belt).abs() < 0.03, "{p:?} cintura {belt}");
        }
        // Borde delantero de la puerta corrediza: líneas a la derecha, no a
        // la izquierda.
        let door = 0.388 * l;
        let on_door = |sign: f64| {
            shown(paint)
                .iter()
                .filter(|(a, b)| {
                    [a, b].iter().all(|p| {
                        (front - p[0] - door).abs() < 0.01
                            && p[1] * sign > 0.0
                            && (0.3 * h..0.9 * h).contains(&p[2])
                    })
                })
                .count()
        };
        assert!(on_door(-1.0) > 0, "sin puerta corrediza a la derecha");
        assert_eq!(on_door(1.0), 0, "puerta corrediza a la izquierda");
        // La manilla de la puerta delantera, a cada lado.
        for sign in [1.0, -1.0] {
            let handle = trim.faces.iter().any(|f| {
                f.indices().iter().all(|&i| {
                    let p = trim.vertices[i];
                    let x = (front - p[0]) / l;
                    (0.34..0.376).contains(&x)
                        && (0.505 * h..0.537 * h).contains(&p[2])
                        && p[1] * sign > 0.9
                })
            });
            assert!(handle, "sin manilla al lado {sign}");
        }
    }

    /// El bus articulado de su ficha: la unidad trasera toma su ficha de
    /// `units` (sin las piezas de la delantera, como su espejo) y el fuelle es
    /// el de la ficha: del color `trim`, con sus pliegues como líneas, la
    /// articulación bajo él y no más de 14 mallas por postura.
    #[test]
    fn the_articulated_bus_has_its_rear_unit_and_bellows() {
        let id = "redevu-bus-articulado-clase-c";
        let v = vehicle(id);
        let spec = spec::for_vehicle(id).expect("ficha de forma");
        assert_eq!(spec.unit_specs.len(), 1);
        let rear = spec::for_unit(id, 1).expect("ficha de la unidad trasera");
        assert!(rear.mirror.is_none() && spec.mirror.is_some());
        assert!(rear.bellows.is_none());
        let model = VehicleModel::new(&v).unwrap();
        assert!(model.meshes_per_pose() <= 14, "{}", model.meshes_per_pose());
        assert_eq!(model.units[1][0].rgb, rear.colors.paint);
        let meshes = VehicleModel::aligned(&v).unwrap();
        let bellows = meshes.last().unwrap();
        assert_eq!(bellows.rgb, spec.colors.trim);
        let style = spec.bellows.as_ref().unwrap();
        let h = v.units[0].height.as_ref().unwrap().metres;
        // Cada anillo del fuelle es una línea: muchas aristas visibles.
        assert!(
            shown(bellows).len() > 2 * style.folds * 20,
            "{}",
            shown(bellows).len()
        );
        // La articulación queda bajo el fuelle, sobre el suelo.
        let low = bellows
            .vertices
            .iter()
            .map(|p| p[2])
            .fold(f64::INFINITY, f64::min);
        assert!(low > 0.0 && low < style.bottom * h - 0.05, "{low}");
    }
}
