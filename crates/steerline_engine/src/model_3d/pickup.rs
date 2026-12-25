//! Pickups con ficha de forma: la cabina sale del generador de automóviles
//! (`car.rs`, recortado en la pared trasera de la cabina) y esto suma lo que
//! un automóvil no tiene:
//!
//! - la caja abierta: costados, tapas de los bordes, paredes interiores y
//!   piso, pasos de rueda interiores, pared delantera y portalón;
//! - la pared trasera de la cabina con su luneta y el hueco entre la cabina
//!   y la caja;
//! - el parachoques trasero con peldaño y el enganche;
//! - los bajos a la vista: largueros del chasis y rueda de repuesto;
//! - los refuerzos de plástico de los pasos de rueda y las manillas.
//!
//! Es un submódulo de `car.rs` (declarado allí con `#[path]`): usa sus
//! piezas internas (estaciones, secciones, celdas y piezas de la ficha), así
//! que la caja y el parachoques se recortan con las mismas piezas que la
//! cabina (pilotos, costuras y manilla del portalón, peldaño). Sin
//! `[pickup]` en la ficha, nada de esto corre y un automóvil queda igual.

use serde::Deserialize;

use super::super::{surface::GLASS_INSET, Outline, Wheel};
use super::{
    lerp, Band, Builder, Cell, Effect, Field, Point3, Poly, Region, Role, Shape, ShapeCurves, BELT,
    BODY, LINE, LOWER, NOSE, PARTS, PLAIN, POINTS, RAIL, SHOULDER, TAIL, UNDER, V,
};

/// Lo propio de una pickup en su ficha (`[pickup]`). `x` y `z` como en el
/// resto de la ficha (fracciones del largo desde el frente y de la altura);
/// `u`, en fracciones del semiancho de la unidad.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pickup {
    /// Hueco entre la cabina y la caja (x): la pared trasera de la cabina y
    /// el frente de la caja.
    pub gap: [f64; 2],
    /// Cara de atrás del portalón (x): la caja llega hasta ahí y el
    /// parachoques sigue hasta la cola.
    pub tail: f64,
    /// Espesor (m) de la pared delantera de la caja y del portalón.
    pub walls: [f64; 2],
    /// Paredes interiores de la caja (u): el borde de adentro de las tapas.
    pub inner: f64,
    /// Piso de la caja (z).
    pub floor: f64,
    /// Pasos de rueda dentro de la caja: su cara interior (u) y su techo
    /// (z).
    pub wheelhouse: [f64; 2],
    /// Luneta en la pared trasera de la cabina.
    #[serde(default)]
    pub back_window: Option<BackWindow>,
    /// Refuerzos de los pasos de rueda.
    #[serde(default)]
    pub flares: Vec<Flare>,
    pub bumper: Bumper,
    /// Manillas de las puertas y del portalón.
    #[serde(default)]
    pub handles: Vec<Handle>,
    #[serde(default)]
    pub hitch: Option<Hitch>,
    pub frame: Frame,
    #[serde(default)]
    pub spare: Option<Spare>,
}

/// Luneta: un rectángulo redondeado en la pared trasera de la cabina, con
/// su burlete oscuro y el vidrio hundido como los laterales.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BackWindow {
    /// Semiancho del vidrio (u), su borde de abajo y de arriba (z) y el radio
    /// de sus esquinas (m).
    pub u: f64,
    pub z: [f64; 2],
    pub round: f64,
}

/// Refuerzo de un paso de rueda: la franja del labio (entre el borde del
/// paso y la línea a `section.arch_lip`) en otro color, un plástico.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Flare {
    #[serde(default)]
    pub wheels: Axles,
    pub color: Role,
    /// Tramo que cubre a lo largo, en fracciones del semiancho del paso
    /// desde el eje: -1 es su borde delantero y 1 el trasero.
    #[serde(default = "Flare::whole")]
    pub span: [f64; 2],
}

impl Flare {
    fn whole() -> [f64; 2] {
        [-2.0, 2.0]
    }
}

/// Ruedas de un refuerzo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Axles {
    #[default]
    Todas,
    Delanteras,
    Traseras,
}

impl Axles {
    fn covers(self, rear: bool) -> bool {
        match self {
            Self::Todas => true,
            Self::Delanteras => !rear,
            Self::Traseras => rear,
        }
    }
}

/// Parachoques trasero con peldaño: de `from` (x) a la cola, con su cara
/// de arriba (el peldaño) en `top` y su borde de abajo en `bottom` (z). De
/// lado sigue el contorno en planta: dobla las esquinas de la cola.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bumper {
    pub from: f64,
    pub top: f64,
    pub bottom: f64,
    pub color: Role,
}

/// Manilla: una cápsula que sobresale 8 mm de la superficie. Con `x` va en
/// las puertas, a cada lado; sin ella, centrada en el portalón. Es una pieza
/// aparte: no corta la superficie de la puerta, que se sombrea pareja.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Handle {
    /// Centro (x, z), y su largo y alto (m).
    #[serde(default)]
    pub x: Option<f64>,
    pub z: f64,
    pub width: f64,
    pub height: f64,
    pub color: Role,
}

/// Enganche: el receptor cuadrado bajo el centro del parachoques, con su
/// travesaño hasta los largueros.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hitch {
    /// Alto de su centro (z) y lado del receptor (m).
    pub z: f64,
    pub size: f64,
}

/// Largueros del chasis bajo la carrocería, en el color de las molduras.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Frame {
    /// Tramo (x).
    pub x: [f64; 2],
    /// Cara de afuera de cada larguero (u) y su ancho (m).
    pub y: f64,
    pub width: f64,
    /// Borde de abajo y de arriba (z) bajo la cabina; tras el eje trasero
    /// suben `kick` (m).
    pub z: [f64; 2],
    #[serde(default)]
    pub kick: f64,
}

/// Rueda de repuesto colgada bajo la caja.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spare {
    /// Centro (x) y alto de su cara de abajo (z).
    pub x: f64,
    pub z: f64,
}

impl Pickup {
    /// Revisa que las medidas estén en orden y dentro de rango.
    pub(crate) fn check(&self) -> Result<(), String> {
        let unit = |v: f64| (0.0..=1.0).contains(&v);
        let [g0, g1] = self.gap;
        if !(0.0 < g0 && g0 < g1 && g1 < self.tail && self.tail <= 1.0) {
            return Err("pickup: debe ser 0 < gap[0] < gap[1] < tail <= 1".into());
        }
        if self.walls.iter().any(|&w| w <= 0.0) {
            return Err("pickup.walls: los espesores deben ser positivos".into());
        }
        if !(0.0 < self.inner && self.inner < 1.0) || !(0.0 < self.floor && self.floor < 1.0) {
            return Err("pickup: inner y floor deben quedar entre 0 y 1".into());
        }
        let [hu, hz] = self.wheelhouse;
        if !(0.0 < hu && hu <= self.inner) || !(self.floor..1.0).contains(&hz) {
            return Err("pickup.wheelhouse: [u, z] dentro de la caja, sobre el piso".into());
        }
        if self.flares.iter().any(|f| f.span[0] >= f.span[1]) {
            return Err("pickup.flares: span debe crecer".into());
        }
        if let Some(w) = &self.back_window {
            if !(0.0 < w.u && w.u < 1.0 && unit(w.z[0]) && w.z[0] < w.z[1] && unit(w.z[1]))
                || w.round < 0.0
            {
                return Err("pickup.back_window: u entre 0 y 1, z creciente, radio >= 0".into());
            }
        }
        let b = &self.bumper;
        if !(unit(b.from) && b.from < 1.0 && unit(b.bottom) && b.bottom < b.top && unit(b.top)) {
            return Err("pickup.bumper: from < 1 y bottom < top, entre 0 y 1".into());
        }
        let f = &self.frame;
        if !(unit(f.x[0]) && f.x[0] < f.x[1] && unit(f.x[1]))
            || !(unit(f.z[0]) && f.z[0] < f.z[1] && unit(f.z[1]))
            || !(0.0 < f.y && f.y <= 1.0 && f.width > 0.0 && f.kick >= 0.0)
        {
            return Err("pickup.frame: tramos crecientes entre 0 y 1, y ancho positivo".into());
        }
        for m in &self.handles {
            if !(unit(m.z) && m.x.is_none_or(unit) && m.width >= m.height && m.height > 0.0) {
                return Err("pickup.handles: x y z entre 0 y 1, largo >= alto > 0".into());
            }
        }
        if let Some(h) = &self.hitch {
            if !(unit(h.z) && h.size > 0.0) {
                return Err("pickup.hitch: z entre 0 y 1 y lado positivo".into());
            }
        }
        if let Some(s) = &self.spare {
            if !(unit(s.x) && unit(s.z)) {
                return Err("pickup.spare: x y z entre 0 y 1".into());
            }
        }
        Ok(())
    }
}

/// La pickup de la ficha, si la hay.
fn of<'a>(shape: &Shape<'a>) -> Option<&'a Pickup> {
    shape.spec.pickup.as_ref()
}

/// Paso entre las dos estaciones de un escalón (la cara de una pared).
const STEP: f64 = 0.002;

/// Puntas de los pasos de rueda: donde la media elipse de cada paso corta el
/// borde de abajo de la carrocería (x). Una estación justo ahí deja la
/// esquina en su lugar; entre dos estaciones del paso, una cuerda la
/// cortaría y se vería el forro oscuro por la cuña.
fn arch_ends(shape: &Shape) -> Vec<f64> {
    let mut out = Vec::new();
    for w in shape.ctx.axles() {
        let (a, top, base) = shape.arch_shape(&w);
        for side in [-1.0, 1.0] {
            let mut x = w.x + side * a;
            for _ in 0..6 {
                let low = shape.heights_with(x, false)[0];
                let u = ((low - base) / (top - base)).clamp(0.0, 1.0);
                x = w.x + side * a * (1.0 - u * u).sqrt();
            }
            out.push(x);
        }
    }
    out
}

/// Suma estaciones a una lista ordenada (sin repetir las que ya están).
fn insert(xs: &mut Vec<f64>, more: impl IntoIterator<Item = f64>) {
    xs.extend(more);
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
}

/// Estaciones de la cabina: las de la carrocería hasta su pared trasera,
/// que es la última; las puntas de los pasos de rueda que caen en ella, y
/// dos más en cada esquina redondeada de una pieza vista de lado (un vidrio
/// de lados rectos): sin ellas, la esquina se corta con una cuerda larga.
pub(super) fn cab_stations(shape: &Shape, fields: &[Field], xs: Vec<f64>) -> Vec<f64> {
    let Some(p) = of(shape) else { return xs };
    let end = p.gap[0] * shape.l;
    let mut out: Vec<f64> = xs.into_iter().filter(|&x| x <= end + 1e-6).collect();
    if out.last().is_none_or(|&x| x < end - 1e-6) {
        out.push(end);
    }
    let mut more = arch_ends(shape);
    for f in fields.iter().filter(|f| f.side.is_some() && f.round > 0.0) {
        let [lo, hi] = extent(f);
        let r = f.round.min((hi - lo) * 0.25);
        more.extend([lo + r * 0.3, lo + r, hi - r, hi - r * 0.3]);
    }
    insert(
        &mut out,
        more.into_iter().filter(|&x| x > 0.0 && x < end - 0.005),
    );
    out
}

/// Una pieza sin contornos, para armar las propias con sus mismas reglas.
fn blank() -> Region {
    let mut table = toml::Table::new();
    table.insert("name".into(), toml::Value::String("pickup".into()));
    toml::Value::Table(table)
        .try_into()
        .expect("una pieza con solo su nombre es válida")
}

/// Tramo a lo largo (m) de una pieza: el de su `x` y el de su contorno
/// lateral; sin ninguno, todo el largo.
fn extent(f: &Field) -> [f64; 2] {
    let mut out = f.x.unwrap_or([f64::NEG_INFINITY, f64::INFINITY]);
    if let Some(side) = &f.side {
        let (lo, hi) = side
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                (a.min(q[0]), b.max(q[0]))
            });
        out = [out[0].max(lo), out[1].min(hi)];
    }
    out
}

/// Labios y refuerzos de los pasos de rueda. El labio de las ruedas
/// delanteras queda en la cabina y el de las traseras en la caja (el hueco
/// lo corta), y una pieza que no entra en los labios (`arch_clear`) solo
/// esquiva los de su parte. Un refuerzo pinta la franja del labio, entre el
/// borde del paso y su línea, en su color.
pub(super) fn fields(shape: &Shape, fields: &mut Vec<Field>) {
    let Some(p) = of(shape) else { return };
    let (l, h, half) = (shape.l, shape.h, shape.ctx.half());
    let (cab, bed) = (p.gap[0] * l, p.gap[1] * l);
    let part = |c: [f64; 2]| {
        if c[0] > l * 0.5 {
            [bed, f64::INFINITY]
        } else {
            [f64::NEG_INFINITY, cab]
        }
    };
    for f in fields.iter_mut() {
        let outlined = f.side.is_some() || f.front.is_some() || f.rear.is_some();
        if let (Effect::Seam, Some((c, _)), false) = (f.effect, f.ellipse, outlined) {
            f.x = Some(part(c));
        }
        if !f.clear_of.is_empty() {
            let [lo, hi] = extent(f);
            f.clear_of.retain(|&(c, _)| {
                let [a, b] = part(c);
                hi > a && lo < b
            });
        }
    }
    let lip = shape.spec.section.arch_lip;
    if lip <= 0.0 {
        return;
    }
    for flare in &p.flares {
        for (c, axes) in shape.lips() {
            if !flare.wheels.covers(c[0] > l * 0.5) {
                continue;
            }
            // La franja llega medio milímetro antes de la línea del labio: su
            // borde de color no repite la costura.
            let reach = axes[0] - lip;
            let [lo, hi] = part(c);
            let mut f = Field::new(&blank(), l, half, h);
            f.effect = Effect::Paint(flare.color);
            f.band = Band::Lower;
            f.x = Some([
                (c[0] + reach * flare.span[0]).max(lo),
                (c[0] + reach * flare.span[1]).min(hi),
            ]);
            f.ellipse = Some((c, [axes[0] - 0.0005, axes[1] - 0.0005]));
            fields.push(f);
        }
    }
}

/// Paso de rueda trasero dentro de la caja: lleno entre `a` y `b` (x), con
/// rampas rectas de `ramp` en las puntas.
struct Housing {
    a: f64,
    b: f64,
    ramp: f64,
}

impl Housing {
    fn of(shape: &Shape, p: &Pickup) -> Option<Self> {
        let w = shape
            .ctx
            .axles()
            .into_iter()
            .rfind(|w| w.x > shape.l * 0.5)?;
        let (reach, _, _) = shape.arch_shape(&w);
        let front = p.gap[1] * shape.l + p.walls[0] + 0.12;
        let back = p.tail * shape.l - p.walls[1] - 0.12;
        let (a, b) = (
            (w.x - 0.9 * reach).max(front),
            (w.x + 0.9 * reach).min(back),
        );
        (b > a + 0.1).then_some(Self { a, b, ramp: 0.06 })
    }

    /// Cuánto entra el paso en `x`: 0 fuera, 1 en su tramo.
    fn at(&self, x: f64) -> f64 {
        ((x - self.a + self.ramp) / self.ramp)
            .min((self.b + self.ramp - x) / self.ramp)
            .clamp(0.0, 1.0)
    }

    fn stations(&self) -> [f64; 4] {
        [self.a - self.ramp, self.a, self.b, self.b + self.ramp]
    }
}

/// Sección de la caja en `x`: el costado de la carrocería hasta la cintura
/// (el borde de arriba de la caja), la tapa del borde y, adentro, la pared,
/// el paso de rueda y el piso. Cerrada (`closed`), el interior queda a la
/// altura de la tapa: la pared delantera y el portalón.
fn bed_section(
    shape: &Shape,
    p: &Pickup,
    main: &Outline,
    housing: Option<&Housing>,
    x: f64,
    closed: bool,
) -> [(f64, f64); POINTS] {
    let mut out = shape.section(x);
    let (_, w) = shape.span(main, x);
    let half = shape.ctx.half();
    let (tb, zc) = out[BELT];
    let t_in = (p.inner * half / w).min(tb - 0.01);
    let fill = housing.map_or(0.0, |hs| hs.at(x));
    let t_h = lerp(t_in, (p.wheelhouse[0] * half / w).min(t_in), fill);
    let z_f = (p.floor * shape.h).min(zc - 0.05);
    let z_h = (p.wheelhouse[1] * shape.h).clamp(z_f, zc - 0.02);
    out[BELT + 1] = (lerp(tb, t_in, 0.5), zc);
    out[RAIL] = (t_in, zc);
    let inside = if closed {
        [(t_in, zc), (t_h, zc), (t_h, zc), (t_h * 0.5, zc), (0.0, zc)]
    } else {
        [
            (t_in, z_h),
            (t_h, z_h),
            (t_h, z_f),
            (t_h * 0.5, z_f),
            (0.0, z_f),
        ]
    };
    out[RAIL + 1..].copy_from_slice(&inside);
    out
}

/// Apoya las filas del costado bajo el hombro, cada una a su altura, en el
/// costado de la sección `before`.
fn lay_side(section: &mut [(f64, f64); POINTS], before: &[(f64, f64); POINTS]) {
    for (t, z) in &mut section[..SHOULDER] {
        let above = (1..SHOULDER).find(|&k| before[k].1 >= *z);
        let k = above.unwrap_or(SHOULDER);
        let ((t0, z0), (t1, z1)) = (before[k - 1], before[k]);
        *t = lerp(t0, t1, ((*z - z0) / (z1 - z0).max(1e-9)).clamp(0.0, 1.0));
    }
}

/// Mitades izquierda y derecha de una sección `(t, z)` en `x`.
fn ring(shape: &Shape, main: &Outline, x: f64, section: &[(f64, f64)]) -> (Vec<V>, Vec<V>) {
    let (right, left) = shape.span(main, x);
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
}

/// Celdas entre dos anillos: cada tramo de la sección a cada lado, y el
/// bajo (molduras) entre los primeros puntos.
fn between(
    a: &(Vec<V>, Vec<V>),
    b: &(Vec<V>, Vec<V>),
    base: Role,
    group: &dyn Fn(usize) -> u32,
    line: &dyn Fn(usize) -> u8,
    cells: &mut Vec<Cell>,
) {
    let ((l0, r0), (l1, r1)) = (a, b);
    for i in 0..l0.len() - 1 {
        cells.push(Cell {
            poly: Poly {
                v: vec![l0[i], l0[i + 1], l1[i + 1], l1[i]],
                e: vec![PLAIN, line(i + 1), PLAIN, line(i)],
            },
            base,
            group: group(i),
        });
        cells.push(Cell {
            poly: Poly {
                v: vec![r0[i], r1[i], r1[i + 1], r0[i + 1]],
                e: vec![line(i), PLAIN, line(i + 1), PLAIN],
            },
            base,
            group: group(i),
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

/// Tapa plana de un anillo (de frente si `front`), en franjas y columnas
/// para que los contornos de las piezas la recorten con detalle.
fn cap(ring: &(Vec<V>, Vec<V>), front: bool, base: Role, group: u32, cells: &mut Vec<Cell>) {
    let (left, right) = ring;
    let at = |i: usize, u: f64| super::lerp_v(&left[i], &right[i], u);
    let columns = 8;
    for i in 0..left.len() - 1 {
        if (left[i + 1].p[2] - left[i].p[2]).abs() < 1e-6 {
            continue;
        }
        for col in 0..columns {
            let (u0, u1) = (
                col as f64 / columns as f64,
                (col + 1) as f64 / columns as f64,
            );
            let v = if front {
                vec![at(i, u0), at(i, u1), at(i + 1, u1), at(i + 1, u0)]
            } else {
                vec![at(i, u0), at(i + 1, u0), at(i + 1, u1), at(i, u1)]
            };
            cells.push(Cell {
                poly: Poly {
                    v,
                    e: vec![PLAIN; 4],
                },
                base,
                group,
            });
        }
    }
}

/// La caja y el parachoques trasero, como celdas de la carrocería (las
/// piezas de la ficha los recortan igual que a la cabina).
pub(super) fn bed(shape: &Shape, main: &Outline, fields: &[Field], cells: &mut Vec<Cell>) {
    let Some(p) = of(shape) else { return };
    let l = shape.l;
    let (x0, x1) = (p.gap[1] * l, p.tail * l);
    let (f0, t0) = (x0 + p.walls[0], x1 - p.walls[1]);
    let closed = |x: f64| x < f0 - 1e-9 || x > t0 + 1e-9;
    let housing = Housing::of(shape, p);
    // Las estaciones de la carrocería en la caja (los vértices del contorno
    // en planta, el paso de rueda, las puntas de las piezas), los escalones
    // de la pared delantera y del portalón, y las rampas del paso interior.
    let mut xs: Vec<f64> = shape
        .stations(main, fields)
        .into_iter()
        .filter(|&x| x > x0 && x < x1)
        .collect();
    xs.extend([x0, f0 - STEP, f0, t0, t0 + STEP, x1]);
    // El escalón del borde de abajo sobre el frente del parachoques y las
    // puntas del paso de rueda.
    let step = p.bumper.from * l;
    xs.extend([step - STEP, step]);
    xs.extend(arch_ends(shape).into_iter().filter(|&x| x > x0 + 0.005));
    if let Some(hs) = &housing {
        xs.extend(hs.stations());
    }
    xs.retain(|&x| (x0..=x1).contains(&x));
    insert(&mut xs, []);
    let mut sections: Vec<[(f64, f64); POINTS]> = xs
        .iter()
        .map(|&x| bed_section(shape, p, main, housing.as_ref(), x, closed(x)))
        .collect();
    // Donde el zócalo sube sobre el parachoques, el costado sigue como venía:
    // sus filas suben con él, y si cada una llevara consigo su ancho, ese
    // escalón lo torcería en una franja angosta y se vería su arista.
    let rises = |k: &usize| xs[*k] > step - 0.05 && sections[*k][0].1 > sections[k - 1][0].1 + 0.02;
    if let Some(k) = (1..xs.len()).find(rises) {
        let before = sections[k - 1];
        for section in &mut sections[k..] {
            lay_side(section, &before);
        }
    }
    let rings: Vec<(Vec<V>, Vec<V>)> = xs
        .iter()
        .zip(&sections)
        .map(|(&x, section)| ring(shape, main, x, section))
        .collect();
    let crease = shape.spec.section.shoulder_crease;
    let group = |i: usize| if i < SHOULDER && crease { LOWER } else { BODY };
    for k in 0..rings.len() - 1 {
        // El borde de adentro de las tapas es una línea solo sobre la caja
        // abierta: sobre la pared delantera y el portalón sigue la tapa.
        let open = !closed(xs[k]) && !closed(xs[k + 1]);
        let line = |s: usize| {
            if s == BELT || (s == RAIL && open) {
                LINE
            } else {
                PLAIN
            }
        };
        between(&rings[k], &rings[k + 1], Role::Paint, &group, &line, cells);
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        cap(first, true, Role::Paint, NOSE, cells);
        cap(last, false, Role::Paint, TAIL, cells);
    }
    bumper(shape, p, main, cells);
}

/// Parachoques trasero: una viga que sigue el contorno en planta (dobla las
/// esquinas de la cola), con su peldaño arriba, su cara de atrás en la cola
/// y un chaflán abajo. Su cara delantera queda al ras del escalón de la caja
/// (que baja hasta su peldaño) y su esquina de abajo es redonda.
fn bumper(shape: &Shape, p: &Pickup, main: &Outline, cells: &mut Vec<Cell>) {
    let b = &p.bumper;
    let (l, h) = (shape.l, shape.h);
    let (x0, x1) = (b.from * l, l);
    let (zb, zt) = (b.bottom * h, b.top * h);
    let nose = (0.035_f64).min((x1 - x0) * 0.3).min((zt - zb) * 0.4);
    let bottom = |x: f64| {
        let u = ((x0 + nose - x) / nose).clamp(0.0, 1.0);
        zb + nose * (1.0 - (1.0 - u * u).sqrt())
    };
    let mut xs: Vec<f64> = main
        .points
        .iter()
        .map(|q| q.0)
        .filter(|&x| x > x0 && x < x1)
        .collect();
    xs.extend([x0, x1]);
    // La esquina redonda cambia rápido junto al frente: más estaciones ahí.
    xs.extend([0.04, 0.15, 0.32, 0.55, 1.0].map(|s| x0 + nose * s));
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    // Relleno parejo: no más de 12 cm entre estaciones (los extremos, justos:
    // la cara de atrás queda en la cola).
    let mut filled = vec![xs[0]];
    for w in xs.windows(2) {
        let steps = ((w[1] - w[0]) / 0.12).ceil().max(1.0) as usize;
        for k in 1..steps {
            filled.push(lerp(w[0], w[1], k as f64 / steps as f64));
        }
        filled.push(w[1]);
    }
    let rings: Vec<(Vec<V>, Vec<V>)> = filled
        .iter()
        .map(|&x| {
            let (_, w) = shape.span(main, x);
            let low = bottom(x);
            let lip = (0.06_f64).min((zt - low) * 0.5);
            let section = [
                (1.0 - (lip * 1.6 / w).min(0.3), low),
                (1.0, low + lip * 0.5),
                (1.0, zt),
                (0.0, zt),
            ];
            ring(shape, main, x, &section)
        })
        .collect();
    let group = |_: usize| PARTS;
    let line = |_: usize| PLAIN;
    for pair in rings.windows(2) {
        between(&pair[0], &pair[1], b.color, &group, &line, cells);
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        cap(first, true, b.color, PARTS, cells);
        cap(last, false, b.color, TAIL, cells);
    }
}

/// Rectángulo redondeado de semiejes `a` y `b` (y, z) y radio `r`, centrado
/// en `c`, en sentido antihorario: seis tramos por esquina, desde abajo a la
/// izquierda del vehículo.
fn rounded(c: [f64; 2], a: f64, b: f64, r: f64) -> Vec<[f64; 2]> {
    let r = r.min(a).min(b);
    let corners = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
    let mut out = Vec::new();
    for (k, (sy, sz)) in corners.into_iter().enumerate() {
        let centre = [c[0] + sy * (a - r), c[1] + sz * (b - r)];
        for step in 0..=6 {
            let angle = (-90.0 + 90.0 * k as f64 + 15.0 * f64::from(step)).to_radians();
            out.push([centre[0] + r * angle.cos(), centre[1] + r * angle.sin()]);
        }
    }
    out
}

/// Ángulo (desde el eje y, antihorario) de `p` alrededor de `c`, en (y, z).
fn angle(c: [f64; 2], p: [f64; 2]) -> f64 {
    (p[1] - c[1]).atan2(p[0] - c[0])
}

/// Pared trasera de la cabina de una pickup: una cara plana del borde de la
/// carrocería hasta el burlete de la luneta (un rectángulo redondeado), el
/// burlete oscuro que baja hasta el vidrio y el vidrio, hundido como los
/// laterales. Reemplaza la tapa de la cola de la carrocería; devuelve
/// `false` (y no hace nada) si la ficha no tiene luneta de pickup.
pub(super) fn cab_back(b: &mut Builder, shape: &Shape, ring: &(Vec<V>, Vec<V>)) -> bool {
    let Some(window) = of(shape).and_then(|p| p.back_window.as_ref()) else {
        return false;
    };
    let colors = &shape.spec.colors;
    let (left, right) = ring;
    let x = left[0].p[0];
    let half = shape.ctx.half();
    // Borde de la pared: la mitad izquierda de abajo hacia arriba y la
    // derecha de vuelta (antihorario en (y, z) visto desde atrás).
    let mut outer: Vec<[f64; 2]> = Vec::new();
    for v in left.iter().chain(right.iter().rev()) {
        let q = [v.p[1], v.p[2]];
        if outer
            .last()
            .is_none_or(|o: &[f64; 2]| (o[0] - q[0]).hypot(o[1] - q[1]) > 1e-9)
        {
            outer.push(q);
        }
    }
    while outer.len() > 1 && {
        let (a, z) = (outer[0], outer[outer.len() - 1]);
        (a[0] - z[0]).hypot(a[1] - z[1]) < 1e-9
    } {
        outer.pop();
    }
    let h = shape.h;
    let (z0, z1) = (window.z[0] * h, window.z[1] * h);
    let centre = [0.0, (z0 + z1) * 0.5];
    let (a, bz) = (window.u * half, (z1 - z0) * 0.5);
    let seal = 0.02;
    let glass = rounded(centre, a, bz, window.round);
    let rim = rounded(centre, a + seal, bz + seal, window.round + seal);
    // Cara plana entre el borde y el burlete: se avanza por los dos bordes
    // en orden de ángulo alrededor del centro de la luneta (los dos dan una
    // vuelta, antihoraria, desde el primer punto del borde).
    let (tau, pi) = (std::f64::consts::TAU, std::f64::consts::PI);
    let (n, m) = (outer.len(), rim.len());
    let turn =
        |from: [f64; 2], to: [f64; 2]| (angle(centre, to) - angle(centre, from)).rem_euclid(tau);
    let mut ot = vec![0.0];
    for k in 1..=n {
        ot.push(ot[k - 1] + turn(outer[k - 1], outer[k % n]));
    }
    let offset = |k: usize| (turn(outer[0], rim[k]) + pi).rem_euclid(tau) - pi;
    let first = (0..m)
        .min_by(|&p, &q| offset(p).abs().total_cmp(&offset(q).abs()))
        .unwrap_or(0);
    let rim_at = |k: usize| rim[(first + k) % m];
    let mut rt = vec![offset(first)];
    for k in 1..=m {
        rt.push(rt[k - 1] + turn(rim_at(k - 1), rim_at(k)));
    }
    let point = |q: [f64; 2]| [x, q[0], q[1]];
    let behind = [x - 1.0, 0.0, centre[1]];
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        let tri = if j == m || (i < n && ot[i + 1] <= rt[j + 1]) {
            i += 1;
            [outer[i - 1], outer[i % n], rim_at(j)]
        } else {
            j += 1;
            [outer[i % n], rim_at(j), rim_at(j - 1)]
        };
        facing(b, colors.paint, tri.map(point).to_vec(), behind, TAIL, true);
    }
    // Burlete (de la pared al vidrio hundido) y vidrio.
    let sunk = x - GLASS_INSET;
    for k in 0..glass.len() {
        let n = (k + 1) % glass.len();
        let quad = vec![
            point(rim[k]),
            point(rim[n]),
            [sunk, glass[n][0], glass[n][1]],
            [sunk, glass[k][0], glass[k][1]],
        ];
        facing(b, colors.trim, quad, [x - 1.0, 0.0, centre[1]], TAIL, true);
    }
    let pane: Vec<Point3> = glass.iter().map(|q| [sunk, q[0], q[1]]).collect();
    facing(b, colors.glass, pane, behind, TAIL, true);
    true
}

/// Polígono plano con la normal hacia fuera de `inside`, con sus aristas
/// visibles (`shown`) u ocultas, en el grupo `group`.
fn facing(
    b: &mut Builder,
    rgb: [u8; 3],
    mut points: Vec<Point3>,
    inside: Point3,
    group: u32,
    shown: bool,
) {
    let n = points.len();
    let mut normal = [0.0; 3];
    for k in 0..n {
        let (a, c) = (points[k], points[(k + 1) % n]);
        normal[0] += (a[1] - c[1]) * (a[2] + c[2]);
        normal[1] += (a[2] - c[2]) * (a[0] + c[0]);
        normal[2] += (a[0] - c[0]) * (a[1] + c[1]);
    }
    let centre = points.iter().fold([0.0; 3], |s, q| {
        [
            s[0] + q[0] / n as f64,
            s[1] + q[1] / n as f64,
            s[2] + q[2] / n as f64,
        ]
    });
    let out = [
        centre[0] - inside[0],
        centre[1] - inside[1],
        centre[2] - inside[2],
    ];
    if normal[0] * out[0] + normal[1] * out[1] + normal[2] * out[2] < 0.0 {
        points.reverse();
    }
    if shown {
        b.polygon(rgb, &points, group);
    } else {
        b.hidden_polygon(rgb, &points, group);
    }
}

/// Bajos y piezas sueltas: el fondo oscuro del hueco entre la cabina y la
/// caja, los largueros, la rueda de repuesto, el enganche y las manillas.
pub(super) fn parts(b: &mut Builder, shape: &Shape, main: &Outline) {
    let Some(p) = of(shape) else { return };
    let trim = shape.spec.colors.trim;
    gap_floor(b, shape, main, p, trim);
    frame(b, shape, p, trim);
    if let Some(s) = &p.spare {
        spare(b, shape, s, trim);
    }
    if let Some(hitch) = &p.hitch {
        receiver(b, shape, p, hitch, trim);
    }
    for m in &p.handles {
        handle(b, shape, main, p, m);
    }
}

/// Contorno de una cápsula de largo `width` y alto `height` centrada en
/// `(a, z)` de un plano: dos medias vueltas de 8 tramos.
fn capsule(a: f64, z: f64, width: f64, height: f64) -> Vec<[f64; 2]> {
    let r = height * 0.5;
    let reach = (width * 0.5 - r).max(0.0);
    let mut out = Vec::new();
    for (centre, from) in [(a + reach, -90.0_f64), (a - reach, 90.0)] {
        for k in 0..=8 {
            let t = (from + 180.0 * f64::from(k) / 8.0).to_radians();
            out.push([centre + r * t.cos(), z + r * t.sin()]);
        }
    }
    out
}

/// Semiancho (m) de la superficie de la carrocería en `x` a la altura `z`,
/// por los puntos del costado de su sección.
fn surface(shape: &Shape, main: &Outline, x: f64, z: f64) -> f64 {
    let section = shape.section(x);
    let (_, w) = shape.span(main, x);
    let side = &section[..=BELT];
    let k = side
        .windows(2)
        .position(|s| z <= s[1].1)
        .unwrap_or(side.len() - 2);
    let (a, c) = (side[k], side[k + 1]);
    let t = if c.1 - a.1 > 1e-9 {
        lerp(a.0, c.0, ((z - a.1) / (c.1 - a.1)).clamp(0.0, 1.0))
    } else {
        a.0
    };
    t * w
}

/// Manilla: una cápsula que sobresale 8 mm (nace 4 mm adentro, sin cara a
/// la vista contra la carrocería), en el portalón o en una puerta de cada
/// lado.
fn handle(b: &mut Builder, shape: &Shape, main: &Outline, p: &Pickup, m: &Handle) {
    let rgb = shape.spec.colors.of(m.color);
    let zc = m.z * shape.h;
    let Some(xf) = m.x else {
        let x = p.tail * shape.l;
        let ring: Vec<Point3> = capsule(0.0, zc, m.width, m.height)
            .into_iter()
            .map(|q| [x - 0.004, q[0], q[1]])
            .collect();
        b.prism(rgb, &ring, [0.012, 0.0, 0.0]);
        return;
    };
    let x = xf * shape.l;
    let y = surface(shape, main, x, zc);
    for sign in [1.0, -1.0] {
        let ring: Vec<Point3> = capsule(x, zc, m.width, m.height)
            .into_iter()
            .map(|q| [q[0], sign * (y - 0.004), q[1]])
            .collect();
        b.prism(rgb, &ring, [0.0, sign * 0.012, 0.0]);
    }
}

/// Fondo del hueco entre la cabina y la caja: sus caras de lado y de arriba,
/// oscuras y unos centímetros hacia dentro, sin aristas (se ve como una
/// ranura oscura).
fn gap_floor(b: &mut Builder, shape: &Shape, main: &Outline, p: &Pickup, rgb: [u8; 3]) {
    let (x0, x1) = (p.gap[0] * shape.l + 0.001, p.gap[1] * shape.l - 0.001);
    if x1 <= x0 {
        return;
    }
    let middle = (x0 + x1) * 0.5;
    let (_, w) = shape.span(main, middle);
    let [lower, _, belt, _, _] = shape.heights(middle);
    let (z0, z1) = (lower + 0.01, belt - 0.015);
    let y = (w - 0.07).max(0.1);
    if z1 <= z0 {
        return;
    }
    let inside = [middle, 0.0, (z0 + z1) * 0.5];
    for s in [1.0, -1.0] {
        let points = vec![
            [x0, s * y, z0],
            [x1, s * y, z0],
            [x1, s * y, z1],
            [x0, s * y, z1],
        ];
        facing(b, rgb, points, inside, PARTS, false);
    }
    let top = vec![[x0, y, z1], [x1, y, z1], [x1, -y, z1], [x0, -y, z1]];
    facing(b, rgb, top, inside, PARTS, false);
}

/// Prisma de lados rectos: el cuadrilátero convexo `profile` (x, z) entre
/// `y[0]` e `y[1]`.
fn slab(b: &mut Builder, rgb: [u8; 3], profile: [[f64; 2]; 4], y: [f64; 2]) {
    let ring: Vec<Point3> = profile.iter().map(|q| [q[0], y[0], q[1]]).collect();
    b.prism(rgb, &ring, [0.0, y[1] - y[0], 0.0]);
}

/// Eje trasero (la rueda más atrás).
fn rear_wheel(shape: &Shape) -> Option<Wheel> {
    shape.ctx.axles().into_iter().last()
}

/// Largueros: de frente a cola bajo la carrocería, más altos tras el eje
/// trasero (una rampa tapada por la rueda).
fn frame(b: &mut Builder, shape: &Shape, p: &Pickup, rgb: [u8; 3]) {
    let f = &p.frame;
    let (l, h, half) = (shape.l, shape.h, shape.ctx.half());
    let (x0, x1) = (f.x[0] * l, f.x[1] * l);
    let (z0, z1) = (f.z[0] * h, f.z[1] * h);
    let outer = f.y * half;
    let inner = (outer - f.width).max(0.02);
    let axle = rear_wheel(shape).map_or((x0 + x1) * 0.5, |w| w.x);
    let (ka, kb) = ((axle - 0.25).max(x0), (axle + 0.25).min(x1));
    let k = f.kick;
    for y in [[inner, outer], [-outer, -inner]] {
        if ka > x0 {
            slab(b, rgb, [[x0, z0], [ka, z0], [ka, z1], [x0, z1]], y);
        }
        if kb > ka {
            slab(b, rgb, [[ka, z0], [kb, z0 + k], [kb, z1 + k], [ka, z1]], y);
        }
        if x1 > kb {
            slab(
                b,
                rgb,
                [[kb, z0 + k], [x1, z0 + k], [x1, z1 + k], [kb, z1 + k]],
                y,
            );
        }
    }
}

/// Rueda de repuesto: un neumático tendido bajo la caja, del tamaño de los
/// de atrás.
fn spare(b: &mut Builder, shape: &Shape, s: &Spare, rgb: [u8; 3]) {
    let Some(w) = rear_wheel(shape) else { return };
    let width = (w.right - w.left).abs().min(0.35);
    let z = s.z * shape.h;
    b.cylinder_z(rgb, (s.x * shape.l, 0.0), [z, z + width], w.radius, 20);
}

/// Enganche: el receptor cuadrado (hueco, con su boca oscura atrás) bajo el
/// centro del parachoques y su travesaño entre los largueros.
fn receiver(b: &mut Builder, shape: &Shape, p: &Pickup, hitch: &Hitch, rgb: [u8; 3]) {
    let (l, h, half) = (shape.l, shape.h, shape.ctx.half());
    let (zc, s) = (hitch.z * h, hitch.size * 0.5);
    let back = l - 0.004;
    let front = l - 0.32;
    // Travesaño: de larguero a larguero, delante del receptor.
    let reach = p.frame.y * half;
    b.cuboid(
        rgb,
        [front, front + 0.07],
        [-reach, reach],
        [zc - s * 1.2, zc + s * 1.2],
    );
    // Tubo del receptor: cuatro caras a lo largo y su borde atrás.
    let wall = (s * 0.25).min(0.012);
    let corners = |r: f64| [[r, r], [-r, r], [-r, -r], [r, -r]];
    let (outer, inner) = (corners(s), corners(s - wall));
    for k in 0..4 {
        let (a, c) = (outer[k], outer[(k + 1) % 4]);
        b.convex_face(
            rgb,
            [
                [front + 0.07, a[0], zc + a[1]],
                [back, a[0], zc + a[1]],
                [back, c[0], zc + c[1]],
                [front + 0.07, c[0], zc + c[1]],
            ],
            [(front + back) * 0.5, 0.0, zc],
        );
        let (ia, ic) = (inner[k], inner[(k + 1) % 4]);
        b.convex_face(
            rgb,
            [
                [back, a[0], zc + a[1]],
                [back, c[0], zc + c[1]],
                [back, ic[0], zc + ic[1]],
                [back, ia[0], zc + ia[1]],
            ],
            [back - 0.05, 0.0, zc],
        );
        // Pared de adentro de la boca, hasta su fondo: mira al eje del tubo
        // (el material queda del lado de afuera).
        let depth = back - 0.05;
        let material = [depth, (ia[0] + ic[0]) * 2.0, zc + (ia[1] + ic[1]) * 2.0];
        b.convex_face(
            super::super::BLACK,
            [
                [back, ia[0], zc + ia[1]],
                [back, ic[0], zc + ic[1]],
                [depth, ic[0], zc + ic[1]],
                [depth, ia[0], zc + ia[1]],
            ],
            material,
        );
    }
    let depth = back - 0.05;
    b.convex_face(
        super::super::BLACK,
        [
            [depth, inner[0][0], zc + inner[0][1]],
            [depth, inner[1][0], zc + inner[1][1]],
            [depth, inner[2][0], zc + inner[2][1]],
            [depth, inner[3][0], zc + inner[3][1]],
        ],
        [depth - 0.05, 0.0, zc],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sobre el escalón del zócalo las filas suben, pero quedan en el costado
    /// de antes de él; el hombro y lo de arriba no cambian.
    #[test]
    fn the_side_over_a_step_keeps_its_shape() {
        let mut before = [(1.0, 1.2); POINTS];
        before[..SHOULDER].copy_from_slice(&[(0.90, 0.4), (0.94, 0.6), (0.96, 0.8), (0.98, 1.0)]);
        let mut section = [(1.0, 1.21); POINTS];
        section[..SHOULDER].copy_from_slice(&[(0.90, 0.7), (0.94, 0.8), (0.96, 0.9), (0.98, 1.1)]);
        lay_side(&mut section, &before);
        let expected = [
            (0.95, 0.7),
            (0.96, 0.8),
            (0.97, 0.9),
            (0.99, 1.1),
            (1.0, 1.21),
        ];
        for (p, q) in section.iter().zip(expected) {
            assert!((p.0 - q.0).abs() < 1e-9 && p.1 == q.1, "{p:?} {q:?}");
        }
    }
}
