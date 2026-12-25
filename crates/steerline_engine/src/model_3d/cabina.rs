//! Cascos de la ficha de un vehículo pesado (`pesado::Shell`): cabina, capó,
//! litera, parachoques, caja o piso de carga, en el croquis de su unidad.
//!
//! Un casco que sigue un contorno de la planta (`outline`) pasa por cada
//! punto de él en su hombro: la planta y el modelo 3D coinciden. Sus regiones
//! se pasan a metros en su vista y se recortan sobre él (`casco::Hull`).

use super::{
    casco::{below, grow, rounded_rect, Effect, Field, Half, Hull, View, P2},
    curves::closed,
    pesado::{self, Heavy, Paint, Shell},
    spec::Spec,
    Builder, Ctx, Outline,
};

/// Colores de la ficha por su papel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    paint: [u8; 3],
    cargo: [u8; 3],
    pub trim: [u8; 3],
    chassis: [u8; 3],
    metal: [u8; 3],
    chrome: [u8; 3],
    glass: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

impl Palette {
    pub fn new(spec: &Spec, heavy: &Heavy) -> Self {
        let c = &spec.colors;
        Self {
            paint: c.paint,
            cargo: heavy.colors.cargo,
            trim: c.trim,
            chassis: heavy.colors.chassis,
            metal: heavy.colors.metal,
            chrome: c.chrome,
            glass: c.glass,
            headlamp: c.headlamp,
            taillamp: c.taillamp,
        }
    }

    pub fn of(&self, p: Paint) -> [u8; 3] {
        match p {
            Paint::Paint => self.paint,
            Paint::Cargo => self.cargo,
            Paint::Trim => self.trim,
            Paint::Chassis => self.chassis,
            Paint::Metal => self.metal,
            Paint::Chrome => self.chrome,
            Paint::Glass => self.glass,
            Paint::Headlamp => self.headlamp,
            Paint::Taillamp => self.taillamp,
        }
    }
}

/// Flanco izquierdo de un contorno de la planta: sus puntos con y > 0, de
/// adelante hacia atrás.
fn flank(outline: &Outline) -> Vec<P2> {
    let mut points: Vec<P2> = outline
        .points
        .iter()
        .filter(|q| q.1 > 1e-9)
        .map(|q| [q.0, q.1])
        .collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    points
}

/// Hundimiento por omisión de un vidrio (m).
const GLASS_INSET: f64 = 0.014;

/// Los cascos de la unidad `index`.
pub(super) fn build(b: &mut Builder, c: &Ctx, heavy: &Heavy, index: usize, palette: &Palette) {
    for shell in heavy.shells.iter().filter(|s| s.unit == index) {
        if let Some(hull) = hull(c, shell, palette) {
            hull.build(b);
        }
    }
}

/// El casco de la ficha en metros, o `None` si su contorno no está en la
/// planta de la unidad o su tramo cae fuera de él.
fn hull(c: &Ctx, s: &Shell, palette: &Palette) -> Option<Hull> {
    let (l, h, half) = (c.l, c.h, c.half());
    let half_outline = match s.outline {
        Some(k) => {
            let outline = c.bodies.get(k)?;
            let base = Half::from_flank(&flank(outline))?;
            match s.x {
                Some([from, to]) => base.clip_rounded(from * l, to * l, s.corners)?,
                None => base,
            }
        }
        None => {
            let [from, to] = s.x?;
            Half::rect([from * l, to * l], s.half? * half, s.corners)
        }
    };
    let z = [s.z[0] * h, s.z[1] * h];
    let mut hull = Hull::new(half_outline, z, palette.of(s.color), palette.trim);
    hull.shoulder = s.shoulder.map_or(z[0], |v| v * h);
    hull.front = s.front.iter().map(|q| [q[0] * h, q[1]]).collect();
    hull.rear = s.rear.iter().map(|q| [q[0] * h, q[1]]).collect();
    hull.width = s.width.iter().map(|q| [q[0] * h, q[1]]).collect();
    hull.round = s.round;
    // Un rectángulo propio rematado detrás (esquina o borde redondeado) muestra
    // su punta, como un deflector: sus dos esquinas ceden por igual. La de un
    // capó, que iría a dar a la cabina, termina en su cara (`Hull::ring`).
    hull.yields = s.outline.is_none() && (s.corners[1] > 0.0 || s.round[2] > 0.0);
    hull.crown = s.crown;
    hull.open = s.open;
    hull.floor = s.floor;
    hull.edges = s.edges;
    hull.lines = s.lines.iter().map(|v| v * h).collect();
    hull.seams = s.seams.iter().map(|v| v * l).collect();
    for r in &s.regions {
        hull.fields.extend(fields(r, l, half, h, palette));
    }
    // Pasos de rueda sobre las ruedas que caen bajo el casco.
    if let Some(factor) = s.arch {
        let (x0, x1) = (
            c.l * s.x.map_or(0.0, |x| x[0]),
            c.l * s.x.map_or(1.0, |x| x[1]),
        );
        let mut seen: Vec<f64> = Vec::new();
        for w in c.wheels.iter().filter(|w| w.left + w.right > 0.0) {
            if w.x <= x0 || w.x >= x1 || seen.iter().any(|x| (x - w.x).abs() < 1e-6) {
                continue;
            }
            seen.push(w.x);
            let r = w.radius * factor;
            let disc = |r: f64| -> Vec<P2> {
                let mut poly: Vec<P2> = (0..=30)
                    .map(|k| {
                        let a = std::f64::consts::PI * k as f64 / 30.0;
                        [w.x + r * a.cos(), w.radius + r * a.sin()]
                    })
                    .collect();
                poly.push([w.x - r, -1.0]);
                poly.push([w.x + r, -1.0]);
                poly
            };
            if s.flare > 0.0 {
                hull.fields.push(Field::new(
                    Effect::Paint(palette.trim),
                    View::Side,
                    disc(r + s.flare),
                    0.0,
                ));
            }
            hull.fields
                .push(Field::new(Effect::Hole, View::Side, disc(r), 0.0));
            hull.arches.push((w.x, w.radius, r, w.left - 0.01));
        }
    }
    Some(hull)
}

/// Las regiones de la ficha en metros: el burlete, la región y sus barras.
fn fields(r: &pesado::Region, l: f64, half: f64, h: f64, palette: &Palette) -> Vec<Field> {
    let view = match r.view {
        pesado::View::Front => View::Front,
        pesado::View::Side => View::Side,
        pesado::View::Rear => View::Rear,
        pesado::View::Top => View::Top,
    };
    // Escala de cada coordenada de la vista.
    let (sa, sb) = match view {
        View::Front | View::Rear => (half, h),
        View::Side => (l, h),
        View::Top => (l, half),
    };
    let shape = |grown: f64| -> Vec<P2> {
        if let Some([a0, a1, b0, b1]) = r.rect {
            rounded_rect(
                [a0 * sa - grown, a1 * sa + grown],
                [b0 * sb - grown, b1 * sb + grown],
                r.round + grown,
            )
        } else {
            let points: Vec<[f64; 2]> = r
                .outline
                .as_ref()
                .map(|o| o.iter().map(|q| [q[0] * sa, q[1] * sb]).collect())
                .unwrap_or_default();
            let smooth = closed(&points, r.sharp, 6);
            if grown > 0.0 {
                grow(&smooth, grown)
            } else {
                smooth
            }
        }
    };
    let poly = shape(0.0);
    if poly.len() < 3 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if r.frame > 0.0 && !r.hole {
        out.push(Field::new(
            Effect::Paint(palette.trim),
            view,
            shape(r.frame),
            0.0,
        ));
    }
    let effect = if r.hole {
        Effect::Hole
    } else {
        match r.color {
            Some(p) => Effect::Paint(palette.of(p)),
            None => Effect::Seam,
        }
    };
    let sink = r.inset.unwrap_or(if r.color == Some(Paint::Glass) {
        GLASS_INSET
    } else {
        0.0
    });
    let bbox = Field::new(effect, view, poly.clone(), sink).bbox();
    out.push(Field::new(effect, view, poly.clone(), sink));
    if r.bars > 1 && view != View::Top {
        for k in 1..r.bars {
            let top = bbox[2] + (bbox[3] - bbox[2]) * k as f64 / r.bars as f64;
            let part = below(&poly, top);
            if part.len() >= 3 {
                out.push(Field::new(Effect::Seam, view, part, 0.0));
            }
        }
    }
    // A un solo lado (la puerta de una casa rodante): 1 el izquierdo y −1 el
    // derecho.
    let hand = match r.side {
        pesado::Side::Ambos => 0.0,
        pesado::Side::Izquierda => 1.0,
        pesado::Side::Derecha => -1.0,
    };
    for f in &mut out {
        f.hand = hand;
    }
    out
}
