//! Automóviles, SUV, pickups, furgones y buses.

use super::{
    geom::lerp,
    loft::{Cell, Side},
    Body, Builder, Ctx, Outline, BLACK, GLASS, HEADLAMP, RIM, TAILLAMP, WHITE,
};
use crate::plan_view::{car_cabin, pickup_cabin, van_cab};

/// Rojo de los buses del transporte público de Santiago (Red).
pub(super) const RED: [u8; 3] = [206, 32, 40];
const GREY: [u8; 3] = [120, 128, 137];

/// Los buses urbanos de la Red: rojo y blanco, vidrios negros.
pub(super) const RED_BUSES: [&str; 6] = [
    "yutong-e12",
    "yutong-e9",
    "mercedes-benz-o500u",
    "redevu-bus-clase-a",
    "redevu-bus-clase-b",
    "redevu-bus-articulado-clase-c",
];

pub(super) fn ramp(x: f64, a: f64, b: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

pub(super) fn within(x: f64, a: f64, b: f64) -> bool {
    x > a && x < b
}

/// Curva suave por los puntos `(x, z)`: cúbica monótona por tramos, que no
/// pasa de los valores de sus puntos (un máximo queda en su punto). Fuera
/// de su largo no limita.
pub(super) fn profile(points: &[(f64, f64)], x: f64) -> f64 {
    let n = points.len();
    if n == 0 || x < points[0].0 || x > points[n - 1].0 {
        return f64::INFINITY;
    }
    let Some(k) = points.windows(2).position(|w| x <= w[1].0) else {
        return points[n - 1].1;
    };
    let ((x0, z0), (x1, z1)) = (points[k], points[k + 1]);
    if x1 - x0 <= 1e-12 {
        return z1;
    }
    let secant = |i: usize| {
        let ((a, p), (b, q)) = (points[i], points[i + 1]);
        if b - a <= 1e-12 {
            0.0
        } else {
            (q - p) / (b - a)
        }
    };
    // Pendientes de Fritsch y Butland: media armónica, cero en un extremo.
    let tangent = |i: usize| {
        if i == 0 {
            secant(0)
        } else if i + 1 == n {
            secant(n - 2)
        } else {
            let (a, b) = (secant(i - 1), secant(i));
            if a * b <= 0.0 {
                0.0
            } else {
                2.0 / (1.0 / a + 1.0 / b)
            }
        }
    };
    let d = x1 - x0;
    let s = (x - x0) / d;
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * z0
        + (s3 - 2.0 * s2 + s) * d * tangent(k)
        + (-2.0 * s3 + 3.0 * s2) * z1
        + (s3 - s2) * d * tangent(k + 1)
}

/// Sección de una carrocería de caja: `levels` de abajo hacia el centro del
/// techo. El primero baja o sube al borde inferior `sill` y el segundo lo
/// sigue a `trim` por encima; los demás no quedan bajo el anterior y todos
/// bajan al perfil del frente o de la cola `top`.
pub(super) fn boxed(levels: &[(f64, f64)], sill: f64, trim: f64, top: f64) -> Vec<(f64, f64)> {
    let mut out = levels.to_vec();
    out[0].1 = sill;
    out[1].1 = sill + trim;
    for k in 2..out.len() {
        out[k].1 = out[k].1.max(out[k - 1].1);
    }
    for p in &mut out {
        p.1 = p.1.min(top);
    }
    out
}

/// Espejos dentro del ancho de la unidad, en la esquina delantera.
pub(super) fn corner_mirrors(b: &mut Builder, half: f64, x: [f64; 2], z: [f64; 2], arm: f64) {
    for sign in [1.0, -1.0] {
        let y = |a: f64, b: f64| {
            let (p, q) = (sign * a, sign * b);
            [p.min(q), p.max(q)]
        };
        b.cuboid(BLACK, x, y(half - 0.075, half - 0.002), z);
        b.cuboid(
            BLACK,
            [x[0] + 0.02, x[0] + arm],
            y(half - 0.12, half - 0.03),
            [z[1] - 0.03, z[1]],
        );
    }
}

/// Carrocería de cada automóvil, SUV y pickup del catálogo: la forma de la
/// cola y cuántas puertas. Los demás (de diseño y propios) son sedanes, o
/// SUV y pickups de doble cabina según su carrocería.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// Cuatro puertas y maletero.
    Sedan,
    /// Techo hasta atrás y portalón casi vertical, sin maletero.
    Hatchback,
    /// Luneta larga e inclinada hasta una cola corta.
    Liftback,
    /// Cintura alta, cola inclinada y ventana trasera corta.
    CoupeCrossover,
    /// Dos puertas, capó largo y techo bajo.
    Coupe,
    /// Familiar: techo largo hasta un portalón vertical.
    Wagon,
    /// Dos volúmenes con portalón casi vertical.
    Suv,
    /// Pickup de cabina simple (dos puertas) y caja larga.
    SingleCab,
    /// Pickup de doble cabina (cuatro puertas) y caja corta.
    DoubleCab,
}

impl Style {
    pub(super) fn of(id: &str, body: Body) -> Self {
        match id {
            "ficha-automovil-toyota-auris"
            | "ficha-automovil-toyota-aygo-x"
            | "ficha-automovil-toyota-corolla-hatch-2023"
            | "ficha-automovil-toyota-yaris-2022" => Self::Hatchback,
            "ficha-automovil-toyota-prius-2021" => Self::Liftback,
            "ficha-suv-toyota-chr-2024" => Self::CoupeCrossover,
            "ficha-automovil-toyota-gt86-2017" => Self::Coupe,
            "ficha-automovil-toyota-corolla-touring-2023" => Self::Wagon,
            // El automóvil del P/T y del P/B de AASHTO es una F-150 de
            // cabina simple (su ficha de forma).
            "ficha-pickup-ford-f150-xl-2024" | "aashto-p-t" | "aashto-p-b" => Self::SingleCab,
            // Los automóviles de diseño de 5,79 m (REDEVU y AASHTO), de 5,80 m
            // (DNIT y Honduras), de 5,20 m (Austroads), este solo o con su
            // remolque, y de 5,50 m (Taiwán) se modelan como una Chevrolet
            // Suburban, los 4×4 de Kenia y de Mozambique, como la serie 70 de
            // Toyota, y los turismos de diseño de Japón, de Corea y de
            // China, de 2,0 m de alto, y los de las WR-D polacas, de la N100
            // noruega y de las Vejregler danesas, de más de 1,80 m, como el
            // Land Cruiser (sus fichas de forma), y también el de la HBN
            // ucraniana, de 5,79 m. El de la VGU, solo o con
            // su casa rodante, y el de los Países Bajos, solo o con su
            // remolque, y el de Chequia, como el Highlander.
            "redevu-auto-579"
            | "br-dnit-vp"
            | "au-austroads-automovil"
            | "au-austroads-automovil-remolque"
            | "se-vgu-automovil"
            | "se-vgu-automovil-casa-rodante"
            | "pl-wrd31-automovil"
            | "no-n100-automovil"
            | "tw-motc-automovil"
            | "aashto-p"
            | "ke-rdm-utilitario"
            | "dk-vr-automovil"
            | "nl-crow-automovil"
            | "nl-crow-automovil-caballos"
            | "nl-crow-automovil-remolque"
            | "nl-crow-automovil-bote"
            | "jp-kozorei-turismo"
            | "kr-gujo-turismo"
            | "id-pdgj-automovil"
            | "ie-dngeo-automovil"
            | "lv-lvc-automovil"
            | "il-hanchayot-automovil"
            | "za-redbook-automovil"
            | "cz-metodika-automovil"
            | "sk-ssc-automovil"
            | "is-vhr-automovil"
            | "gh-rdg-automovil"
            | "hn-soptravi-automovil"
            | "am-hhshn-automovil"
            | "mz-ane-utilitario"
            | "ua-hbn-automovil"
            | "tz-rgdm-automovil"
            | "zm-rda-automovil"
            | "zm-rda-utilitario"
            | "ng-fmw-automovil"
            | "mw-lvrm-automovil"
            | "lt-r3601-automovil"
            | "et-era-utilitario"
            | "ug-urdm-utilitario"
            | "ug-urdm-automovil"
            | "ss-mrb-utilitario"
            | "cn-jtg-d20-turismo" => Self::Suv,
            _ => match body {
                Body::Suv => Self::Suv,
                Body::Pickup => Self::DoubleCab,
                _ => Self::Sedan,
            },
        }
    }

    /// Puertas laterales del modelo, contando ambos lados.
    #[cfg(test)]
    pub(super) fn doors(self) -> usize {
        match self {
            Self::Coupe | Self::SingleCab => 2,
            _ => 4,
        }
    }
}

/// Bandas de la sección de un automóvil, de abajo hacia el techo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Band {
    /// Bajo de puerta y arco de rueda.
    Sill,
    /// Costado bajo, del zócalo redondeado al hombro (el ancho total).
    Lower,
    /// Altura de los faros.
    Lamp,
    /// Del faro a la línea de cintura, redondeado.
    Upper,
    /// Cornisa al pie de los vidrios.
    Belt,
    /// Vidrios laterales (o la pared interior de la caja de una pickup).
    Glass,
    /// Borde redondeado del techo y pilares.
    Rail,
    /// Techo, capó, maletero, parabrisas y luneta.
    Roof,
}

const CAR_BANDS: [Band; 17] = [
    Band::Sill,
    Band::Sill,
    Band::Lower,
    Band::Lower,
    Band::Lower,
    Band::Lamp,
    Band::Lamp,
    Band::Upper,
    Band::Upper,
    Band::Belt,
    Band::Glass,
    Band::Glass,
    Band::Rail,
    Band::Rail,
    Band::Roof,
    Band::Roof,
    Band::Roof,
];

/// Puntos de la curva de Bézier cuadrática de `a` a `b` con control `c`, sin
/// el primero.
fn bezier(out: &mut Vec<(f64, f64)>, a: (f64, f64), c: (f64, f64), b: (f64, f64), steps: u32) {
    for i in 1..=steps {
        let s = f64::from(i) / f64::from(steps);
        let (p, q, r) = ((1.0 - s) * (1.0 - s), 2.0 * (1.0 - s) * s, s * s);
        out.push((p * a.0 + q * c.0 + r * b.0, p * a.1 + q * c.1 + r * b.1));
    }
}

/// Espejo exterior: una carcasa de esquinas redondeadas que sale de `y_in`
/// a `y_out` (dentro del ancho de la unidad).
fn mirror(b: &mut Builder, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
    let (dx, dz) = ((x[1] - x[0]) * 0.3, (z[1] - z[0]) * 0.3);
    let ring = [
        [x[0] + dx, y[0], z[0]],
        [x[1] - dx, y[0], z[0]],
        [x[1], y[0], z[0] + dz],
        [x[1], y[0], z[1] - dz],
        [x[1] - dx, y[0], z[1]],
        [x[0] + dx, y[0], z[1]],
        [x[0], y[0], z[1] - dz],
        [x[0], y[0], z[0] + dz],
    ];
    b.prism(rgb, &ring, [0.0, y[1] - y[0], 0.0]);
}

pub(super) fn car(b: &mut Builder, c: &Ctx, body: Body) {
    let main = &c.bodies[0];
    let (l, h, half) = (c.l, c.h, c.half());
    let pickup = body == Body::Pickup;
    let suv = body == Body::Suv;
    let paint = match body {
        Body::Pickup => [92, 124, 150],
        Body::Suv => [70, 122, 118],
        _ if c.id.ends_with("gt86-2017") => [204, 72, 48],
        _ => [66, 120, 170],
    };
    b.mesh(paint);
    let style = Style::of(c.id, body);
    let (bed, cabin, glass) = if pickup {
        let (bed, cabin, glass) = pickup_cabin(style == Style::DoubleCab);
        (Some(bed * l), cabin, glass)
    } else {
        let (cabin, glass) = car_cabin(c.id);
        (None, cabin, glass)
    };
    let [xw, xr, plan_xb, xk] = cabin.map(|f| f * l);
    // El techo de un hatchback sigue más atrás que la cabina de la planta.
    let xb = if style == Style::Hatchback {
        lerp(plan_xb, xk, 0.15)
    } else {
        plan_xb
    };
    let [clear, sh, lamp, belt, nose] = match (body, style) {
        (_, Style::CoupeCrossover) => [0.13, 0.42, 0.51, 0.66, 0.53],
        (Body::Suv, _) => [0.13, 0.42, 0.51, 0.615, 0.53],
        (Body::Pickup, _) => [0.15, 0.45, 0.56, 0.635, 0.59],
        _ => [0.105, 0.38, 0.46, 0.63, 0.47],
    }
    .map(|f| f * h);
    let drop = 0.03 * h;
    let wtop = h - 0.085 * h;
    let cowl = belt + 0.006 * h;
    // Alto al fin de la luneta y en la cola.
    let (deck, tail) = match style {
        Style::SingleCab | Style::DoubleCab => (belt + drop, belt),
        Style::Sedan => (belt + 0.02 * h, belt - 0.04 * h),
        Style::Coupe => (belt + 0.10 * h, belt + 0.02 * h),
        Style::Hatchback => (0.76 * h, 0.68 * h),
        Style::Liftback => (0.70 * h, 0.64 * h),
        Style::CoupeCrossover => (0.74 * h, 0.68 * h),
        Style::Wagon => (0.72 * h, 0.66 * h),
        Style::Suv => (0.72 * h, 0.67 * h),
    };
    // Línea del techo en el eje, una curva suave por sus puntos: nariz
    // redondeada, capó, parabrisas, techo arqueado, luneta y cola según la
    // carrocería. El punto más alto es la altura total.
    let long_roof = matches!(style, Style::Wagon | Style::Suv);
    let crest = lerp(xr, xb, if long_roof { 0.35 } else { 0.45 });
    let mut knots = vec![
        (0.0, nose),
        (0.03 * l, nose + 0.45 * (cowl - nose)),
        (0.5 * xw, cowl - 0.12 * (cowl - nose)),
        (xw, cowl),
        (lerp(xw, xr, 0.5), lerp(cowl, h, 0.66)),
        (xr, h - 0.012 * h),
        (crest, h),
        (xb, h - if long_roof { 0.008 } else { 0.02 } * h),
    ];
    let glass_mid = match style {
        Style::Hatchback | Style::Wagon | Style::Suv => 0.35,
        Style::Sedan => 0.65,
        Style::SingleCab | Style::DoubleCab => 0.5,
        _ => 0.55,
    };
    knots.push((lerp(xb, xk, 0.5), lerp(h, deck, glass_mid)));
    knots.push((xk, deck));
    match style {
        Style::SingleCab | Style::DoubleCab => {}
        Style::Sedan => knots.extend([(lerp(xk, l, 0.7), deck - 0.01 * h), (l, tail)]),
        Style::Hatchback => knots.extend([(lerp(xk, l, 0.5), lerp(deck, tail, 0.35)), (l, tail)]),
        _ => knots.push((l, tail)),
    }
    let centre = |x: f64| {
        if pickup && x > xk {
            belt
        } else {
            profile(&knots, x)
        }
    };
    // Semiancho del techo y del vidrio (fracción del semiancho nominal): el
    // parabrisas, los laterales y la luneta siguen la misma cabina.
    let roof_width = |x: f64| {
        let [wind, top, rear] = glass;
        if x <= xw {
            wind * 0.92
        } else if x <= xr {
            lerp(wind * 0.92, top, ramp(x, xw, xr))
        } else if x <= xb {
            lerp(top, top * 0.97, ramp(x, xr, xb))
        } else if x <= xk {
            lerp(top * 0.97, rear * 0.9, ramp(x, xb, xk))
        } else {
            rear * 0.9
        }
    };
    // Caja de la pickup: frente y portalón, con su piso.
    let (bed_front, tailgate) = match bed {
        Some(bed) => ([bed + 0.004 * l, bed + 0.012 * l], [0.962 * l, 0.970 * l]),
        None => ([l * 2.0; 2], [l * 2.0; 2]),
    };
    let depth =
        |x: f64| ramp(x, bed_front[0], bed_front[1]).min(1.0 - ramp(x, tailgate[0], tailgate[1]));
    let floor = 0.47 * h;
    // Sección redondeada: zócalo y hombro curvos, cabina que se angosta hacia
    // un techo arqueado. Cada punto con t = 1 es el contorno de la planta.
    let section = |x: f64| {
        let (_, hw) = main.span_at(x);
        let sill = c.sill(x, clear).min(sh - 0.06 * h);
        let u = centre(x);
        let z5 = u - drop;
        let z4 = wtop.min(z5);
        let z3 = (belt + 0.012 * h).min(z4);
        let z2 = belt.min(z3);
        let z1b = lamp.min(z2);
        let z1 = sh.min(z1b);
        let z0b = (sill + 0.045 * h).min(z1);
        let z0 = sill.min(z0b);
        let mut out = vec![(0.88, z0)];
        bezier(&mut out, (0.88, z0), (0.95, z0), (0.975, z0b), 2);
        bezier(&mut out, (0.975, z0b), (1.0, z0b), (1.0, z1), 3);
        bezier(
            &mut out,
            (1.0, z1),
            (1.0, (z1 + z1b) * 0.5),
            (0.995, z1b),
            2,
        );
        bezier(&mut out, (0.995, z1b), (0.99, z2), (0.965, z2), 2);
        if pickup && x > xk {
            let inner = (0.875 * half / hw).min(0.96);
            let bottom = belt - depth(x) * (belt - floor);
            out.extend([
                (inner, belt),
                (inner, lerp(belt, bottom, 0.5)),
                (inner, bottom),
                (inner * 0.8, bottom),
                (inner * 0.6, bottom),
                (inner * 0.4, bottom),
                (inner * 0.2, bottom),
                (0.0, bottom),
            ]);
            return out;
        }
        let t3 = (0.93 * half / hw).min(0.96);
        let t5 = (roof_width(x) * half / hw).min(t3 - 0.04);
        let t4 = (t5 + 0.09 * half / hw).min(t3);
        out.push((t3, z3));
        bezier(
            &mut out,
            (t3, z3),
            ((t3 + t4) * 0.5 + 0.008, (z3 + z4) * 0.5),
            (t4, z4),
            2,
        );
        bezier(&mut out, (t4, z4), (lerp(t4, t5, 0.2), z5), (t5, z5), 2);
        for i in 1..=3 {
            let t = t5 * (1.0 - f64::from(i) / 3.0);
            out.push((t, u - (u - z5) * (t / t5).powi(2)));
        }
        out
    };
    // Vidrios laterales separados por los pilares B, C y D.
    let pillar = 0.07;
    let b_pillar = (xr + xb) * 0.5;
    let front = (xw, b_pillar - pillar * 0.5);
    let rear_door = |end: f64| (b_pillar + pillar * 0.5, end);
    let windows: Vec<(f64, f64)> = match style {
        Style::SingleCab => vec![(xw, xb - 0.02)],
        Style::DoubleCab => vec![front, rear_door(xb - 0.02)],
        Style::Coupe => {
            // Dos puertas: una ventana larga y un vidrio trasero fijo.
            let quarter = lerp(xr, xb, 0.78);
            vec![
                (xw, quarter - pillar * 0.5),
                (quarter + pillar * 0.5, lerp(xb, xk, 0.25)),
            ]
        }
        Style::Wagon | Style::Suv => {
            let c_pillar = lerp(b_pillar, xb, 0.72);
            vec![
                front,
                rear_door(c_pillar - pillar * 0.5),
                (c_pillar + pillar * 0.5, lerp(xb, xk, 0.5)),
            ]
        }
        Style::Sedan => vec![front, rear_door(lerp(xb, xk, 0.2))],
        Style::Hatchback => vec![front, rear_door(lerp(xb, xk, 0.1))],
        Style::Liftback => vec![front, rear_door(lerp(xb, xk, 0.3))],
        // Ventana trasera corta y pilar C grueso.
        Style::CoupeCrossover => vec![front, rear_door(lerp(b_pillar, xb, 0.85))],
    };
    let seam = |x: f64| bed.is_some_and(|bed| within(x, bed - 0.012 * l, bed - 0.004 * l));
    let in_bed = |cell: &Cell| pickup && cell.x > xk && cell.z < belt - 0.005;
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        let (x, u) = (cell.x, cell.u.abs());
        let band = CAR_BANDS[cell.edge.min(CAR_BANDS.len() - 1)];
        match cell.side {
            Side::Bottom => BLACK,
            Side::Front => match band {
                Band::Sill => BLACK,
                // Toma de aire baja, al medio del parachoques.
                Band::Lower if cell.edge == 3 && u < 0.5 => BLACK,
                Band::Lamp if u > 0.58 => HEADLAMP,
                Band::Lamp if u < 0.30 => BLACK,
                Band::Upper if pickup && u < 0.55 => BLACK,
                _ => paint,
            },
            Side::Rear => match band {
                Band::Sill => BLACK,
                Band::Lower if pickup => BLACK,
                Band::Lamp | Band::Upper if pickup && u > 0.84 => TAILLAMP,
                Band::Lamp if !pickup && u > 0.55 => TAILLAMP,
                _ => paint,
            },
            Side::Left | Side::Right => match band {
                Band::Sill if suv || pickup || c.near_arch(x, 0.04) => BLACK,
                Band::Lower | Band::Lamp | Band::Upper | Band::Belt if seam(x) => BLACK,
                Band::Lamp if x < 0.075 * l => HEADLAMP,
                Band::Lamp if !pickup && x > 0.945 * l => TAILLAMP,
                Band::Glass | Band::Rail | Band::Roof if in_bed(cell) => BLACK,
                // Solo donde el vidrio lateral tiene alto: al pie del
                // parabrisas el tramo queda tendido junto al pilar.
                Band::Glass
                    if cell.z > belt + 0.03 * h
                        && windows.iter().any(|&(a, b)| within(x, a, b)) =>
                {
                    GLASS
                }
                Band::Rail if long_roof && within(x, xr + 0.04, xb - 0.04) => BLACK,
                Band::Roof if within(x, xw, xr) || within(x, xb, xk) => GLASS,
                _ => paint,
            },
        }
    };
    // Estaciones parejas a lo largo, más los bordes de cada pieza.
    let mut breaks = c.arch_breaks();
    breaks.extend((1..36).map(|i| l * f64::from(i) / 36.0));
    for (a, b, steps) in [(0.0, 0.06 * l, 3), (xw, xr, 6), (xb, xk, 6)] {
        breaks.extend((1..steps).map(|i| lerp(a, b, f64::from(i) / f64::from(steps))));
    }
    breaks.extend(knots.iter().map(|k| k.0));
    breaks.extend([0.075 * l, 0.945 * l, xr + 0.04, xb - 0.04]);
    breaks.extend(windows.iter().flat_map(|&(a, b)| [a, b]));
    if let Some(bed) = bed {
        breaks.extend([bed - 0.012 * l, bed - 0.004 * l]);
        breaks.extend(bed_front);
        breaks.extend(tailgate);
    }
    let columns = [
        -1.0, -0.84, -0.58, -0.55, -0.30, 0.30, 0.55, 0.58, 0.84, 1.0,
    ];
    b.loft(main, &breaks, &columns, section, paint_cell);
    // Espejos en la puerta, al pie del parabrisas.
    let xm = xw + 0.015 * l;
    let (_, hw) = main.span_at(xm);
    let inner = (0.93 * half).min(0.96 * hw) - 0.03;
    let size = if suv || pickup { 0.085 } else { 0.075 } * h;
    for sign in [1.0, -1.0] {
        let (p, q) = (sign * inner, sign * (half - 0.004));
        mirror(
            b,
            if pickup { BLACK } else { paint },
            [xm, xm + 0.14],
            [p, q],
            [belt + 0.02 * h, belt + 0.02 * h + size],
        );
    }
}

/// Bandas de la sección del furgón.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VanBand {
    Sill,
    Lower,
    Lamp,
    Upper,
    Belt,
    Glass,
    Rail,
    Roof,
}

pub(super) fn van(b: &mut Builder, c: &Ctx) {
    let main = &c.bodies[0];
    let (l, h, half) = (c.l, c.h, c.half());
    let paint = WHITE;
    b.mesh(paint);
    let (nose, cab) = van_cab(l);
    let xw = nose * l + 0.05;
    let xt = xw + 0.58;
    let pillar_b = cab * l - 0.10;
    let high_roof = (cab * l + 0.25).min(0.6 * l);
    // Nariz, capó, parabrisas inclinado, visera y techo alto, en una curva.
    let top = [
        (0.0, 0.40 * h),
        (0.15, 0.435 * h),
        (xw, 0.475 * h),
        (xt, 0.765 * h),
        (xt + 0.12, 0.80 * h),
        (high_roof, h),
    ];
    let rear = [(l - 0.08, h), (l, 0.98 * h)];
    use VanBand as V;
    let levels: [(f64, f64, VanBand); 16] = [
        (0.94, 0.0, V::Sill),
        (0.975, 0.0, V::Lower),
        (0.995, 0.22 * h, V::Lower),
        (1.0, 0.33 * h, V::Lamp),
        (1.0, 0.40 * h, V::Upper),
        (0.997, 0.47 * h, V::Upper),
        (0.99, 0.50 * h, V::Belt),
        (0.982, 0.51 * h, V::Glass),
        (0.962, 0.64 * h, V::Glass),
        (0.94, 0.765 * h, V::Rail),
        (0.925, 0.90 * h, V::Rail),
        (0.90, 0.95 * h, V::Rail),
        (0.86, 0.975 * h, V::Roof),
        (0.6, 0.99 * h, V::Roof),
        (0.3, 0.998 * h, V::Roof),
        (0.0, h, V::Roof),
    ];
    let points: Vec<(f64, f64)> = levels.iter().map(|&(t, z, _)| (t, z)).collect();
    let section = |x: f64| {
        let sill = c.sill(x, 0.075 * h).min(0.27 * h);
        let limit = profile(&top, x).min(profile(&rear, x));
        boxed(&points, sill, 0.05 * h, limit)
    };
    // Puerta corrediza a la derecha: sus juntas y el riel.
    let slide = [cab * l + 0.08, cab * l + 1.38];
    let joint = |x: f64| slide.iter().any(|&d| (x - d).abs() < 0.012);
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        let (x, u) = (cell.x, cell.u.abs());
        let band = levels[cell.edge.min(levels.len() - 1)].2;
        match cell.side {
            Side::Bottom => BLACK,
            Side::Front => match band {
                V::Sill | V::Lower => BLACK,
                V::Lamp if u > 0.6 => HEADLAMP,
                V::Lamp => BLACK,
                _ => paint,
            },
            Side::Rear => match band {
                V::Sill | V::Lower => BLACK,
                V::Lamp | V::Upper if u > 0.9 => TAILLAMP,
                _ if u < 0.012 => BLACK,
                V::Glass if within(u, 0.12, 0.8) => GLASS,
                _ => paint,
            },
            Side::Left | Side::Right => match band {
                V::Sill if x < xw + 0.1 || x > l - 0.25 || c.near_arch(x, 0.03) => BLACK,
                V::Lower | V::Lamp | V::Upper | V::Belt | V::Glass if cell.right() && joint(x) => {
                    BLACK
                }
                V::Belt if cell.right() && within(x, slide[0], l - 0.3) => BLACK,
                V::Lamp if x < 0.06 * l => HEADLAMP,
                // Bajo el pilar delantero el tramo queda tendido: no es vidrio.
                V::Glass
                    if cell.z > 0.53 * h
                        && cell.z < profile(&top, x) - 0.02
                        && within(x, xw - 0.06, pillar_b) =>
                {
                    GLASS
                }
                V::Roof if within(x, xw, xt) => GLASS,
                _ => paint,
            },
        }
    };
    let mut breaks = c.arch_breaks();
    breaks.extend((1..30).map(|i| l * f64::from(i) / 30.0));
    breaks.extend(top.iter().chain(&rear).map(|p| p.0));
    breaks.extend((1..8).map(|i| lerp(xw, xt, f64::from(i) / 8.0)));
    breaks.extend((1..5).map(|i| lerp(0.0, xw, f64::from(i) / 5.0)));
    breaks.extend((1..6).map(|i| lerp(xt, high_roof, f64::from(i) / 6.0)));
    breaks.extend([xw - 0.06, xw + 0.1, pillar_b, l - 0.25, l - 0.3, 0.06 * l]);
    breaks.extend(slide.iter().flat_map(|&d| [d - 0.012, d + 0.012]));
    let columns = [
        -1.0, -0.9, -0.8, -0.6, -0.12, -0.012, 0.012, 0.12, 0.6, 0.8, 0.9, 1.0,
    ];
    b.loft(main, &breaks, &columns, section, paint_cell);
    // Espejos grandes junto al parante delantero.
    for sign in [1.0, -1.0] {
        mirror(
            b,
            BLACK,
            [xw + 0.05, xw + 0.17],
            [sign * half * 0.90, sign * (half - 0.003)],
            [0.55 * h, 0.73 * h],
        );
    }
}

pub(super) fn bus(b: &mut Builder, c: &Ctx) {
    let main = &c.bodies[0];
    let (l, h, half) = (c.l, c.h, c.half());
    let red = RED_BUSES.contains(&c.id);
    let rosa = matches!(
        c.id,
        "ficha-bus-fuso-rosa-swb-22" | "ficha-bus-fuso-rosa-lwb-standard"
    );
    let electric = matches!(c.id, "yutong-e12" | "yutong-e9");
    let (paint, skirt, glass) = if red {
        (RED, WHITE, BLACK)
    } else {
        (WHITE, GREY, GLASS)
    };
    b.mesh(paint);
    let equipment = c.details.get(1);
    let (w0, w1) = if rosa {
        (0.44, 0.80)
    } else if red {
        (0.34, 0.80)
    } else {
        (0.40, 0.81)
    };
    let (w0, w1) = (w0 * h, w1 * h);
    let roof = if equipment.is_some() {
        0.905 * h
    } else {
        0.994 * h
    };
    let crest = roof + 0.006 * h;
    let levels = [
        (0.975, 0.0),
        (0.99, 0.0),
        (1.0, 0.20 * h),
        (1.0, 0.27 * h),
        (1.0, w0),
        (1.0, w1),
        // Borde del techo redondeado.
        (0.995, w1 + 0.035 * h),
        (0.982, w1 + 0.07 * h),
        (0.962, roof - 0.012 * h),
        (0.93, roof),
        (0.6, roof + 0.004 * h),
        (0.0, crest),
    ];
    let front: Vec<(f64, f64)> = if !c.front {
        Vec::new()
    } else if rosa {
        vec![
            (0.0, 0.40 * h),
            (0.30, w0),
            (0.95, w1),
            (1.15, w1 + 0.05 * h),
            (1.45, crest),
        ]
    } else if red {
        vec![(0.0, 0.86 * h), (0.15, 0.89 * h), (0.40, crest)]
    } else {
        vec![(0.0, 0.85 * h), (0.20, 0.885 * h), (0.50, crest)]
    };
    let rake = front.last().map_or(0.0, |p| p.0);
    let back = if c.tail {
        vec![(l - 0.25, crest), (l, 0.90 * h)]
    } else {
        Vec::new()
    };
    let section = |x: f64| {
        let sill = c.sill(x, 0.10 * h).min(w0 - 0.03 * h);
        boxed(
            &levels,
            sill,
            0.035 * h,
            profile(&front, x).min(profile(&back, x)),
        )
    };
    let shoulder = if c.front {
        (0.60_f64).min(0.10 * l)
    } else {
        0.0
    };
    let doors = doors(c, red, rosa);
    let door_at = |x: f64| doors.iter().copied().find(|&(a, b)| within(x, a, b));
    // Pilares de las ventanas de los buses genéricos.
    let (first, last) = (shoulder + 0.8, l - 0.35);
    let count = ((last - first) / 1.35).round().max(1.0);
    let pitch = (last - first) / count;
    let pillars: Vec<f64> = if red {
        Vec::new()
    } else {
        (0..=count as usize)
            .map(|k| first + pitch * k as f64)
            .collect()
    };
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        let (x, u, z) = (cell.x, cell.u.abs(), cell.z);
        match cell.side {
            Side::Bottom => BLACK,
            Side::Front if c.front => match cell.edge {
                0 | 1 => skirt,
                2 if u > 0.70 => HEADLAMP,
                4 => glass,
                5 | 6 => BLACK,
                _ => paint,
            },
            Side::Rear if c.tail => match cell.edge {
                0 | 1 => skirt,
                2 | 3 if u > 0.72 => TAILLAMP,
                4 if red || u < 0.8 => glass,
                _ => paint,
            },
            Side::Front | Side::Rear => match cell.edge {
                0 | 1 => skirt,
                4 => glass,
                _ => paint,
            },
            Side::Left | Side::Right => {
                if let Some((a, b)) = door_at(x).filter(|_| cell.right()) {
                    let frame = x - a < 0.05 || b - x < 0.05 || (x - (a + b) * 0.5).abs() < 0.012;
                    return match cell.edge {
                        0 => BLACK,
                        1..=4 if frame => RIM,
                        1..=4 => BLACK,
                        _ => paint,
                    };
                }
                match cell.edge {
                    0 if c.near_arch(x, 0.06) => BLACK,
                    0 | 1 => skirt,
                    2 if c.tail && x > l - 0.05 => TAILLAMP,
                    e if e >= 4 && x < rake && z > w0 - 0.01 && z < w1 + 0.01 => glass,
                    4 if pillars.iter().any(|&p| (x - p).abs() < 0.045) => paint,
                    4 => glass,
                    5 if x < shoulder => BLACK,
                    _ => paint,
                }
            }
        }
    };
    let mut breaks = c.arch_breaks();
    breaks.extend(front.iter().chain(&back).map(|p| p.0));
    breaks.extend((1..8).map(|i| rake * f64::from(i) / 8.0));
    breaks.extend([shoulder, l - 0.05]);
    for &(a, b) in &doors {
        breaks.extend([
            a,
            a + 0.05,
            (a + b) * 0.5 - 0.012,
            (a + b) * 0.5 + 0.012,
            b - 0.05,
            b,
        ]);
    }
    breaks.extend(pillars.iter().flat_map(|&p| [p - 0.045, p + 0.045]));
    let columns = [-1.0, -0.8, -0.72, -0.70, 0.70, 0.72, 0.8, 1.0];
    b.loft(main, &breaks, &columns, section, paint_cell);

    // Equipos del techo: climatizador o baterías (buses eléctricos), hasta
    // la altura total.
    if let Some(eq) = equipment {
        let (from, to) = (eq.from, eq.to);
        let seams: Vec<f64> = if electric {
            (1..3).map(|i| lerp(from, to, f64::from(i) / 3.0)).collect()
        } else {
            Vec::new()
        };
        let fans: Vec<(f64, f64)> = if electric {
            Vec::new()
        } else {
            [0.22, 0.62]
                .map(|f| (lerp(from, to, f), lerp(from, to, f + 0.16)))
                .to_vec()
        };
        let module = |_: f64| -> Vec<(f64, f64)> {
            vec![
                (1.0, roof - 0.02),
                (1.0, h - 0.035 * h),
                (0.93, h),
                (0.0, h),
            ]
        };
        let mut module_breaks: Vec<f64> =
            seams.iter().flat_map(|&s| [s - 0.03, s + 0.03]).collect();
        module_breaks.extend(fans.iter().flat_map(|&(a, b)| [a, b]));
        b.loft(eq, &module_breaks, &[-1.0, 1.0], module, |cell| {
            let seam = seams.iter().any(|&s| (cell.x - s).abs() < 0.03);
            let fan = cell.edge == 2 && fans.iter().any(|&(a, b)| within(cell.x, a, b));
            if seam || fan {
                BLACK
            } else {
                paint
            }
        });
        if electric {
            // Climatizador delante de las baterías.
            let (a, z) = (0.20 * l, (0.33 * l).min(from - 0.2));
            let ac = Outline::rect([a, z], [-0.55 * half, 0.55 * half]);
            let ac_top = h - 0.05 * h;
            let grilles = [
                (lerp(a, z, 0.2), lerp(a, z, 0.4)),
                (lerp(a, z, 0.6), lerp(a, z, 0.8)),
            ];
            b.loft(
                &ac,
                &grilles
                    .iter()
                    .flat_map(|&(p, q)| [p, q])
                    .collect::<Vec<_>>(),
                &[-1.0, 1.0],
                |_| {
                    vec![
                        (1.0, roof - 0.02),
                        (1.0, ac_top - 0.03 * h),
                        (0.92, ac_top),
                        (0.0, ac_top),
                    ]
                },
                |cell| {
                    if cell.edge == 2 && grilles.iter().any(|&(p, q)| within(cell.x, p, q)) {
                        BLACK
                    } else {
                        paint
                    }
                },
            );
        } else {
            // Escotillas que no quedan bajo el equipo.
            for hatch in c.details.iter().skip(2) {
                if hatch.to < from || hatch.from > to {
                    let (right, left) = hatch.span_at((hatch.from + hatch.to) * 0.5);
                    b.cuboid(
                        RIM,
                        [hatch.from, hatch.to],
                        [right, left],
                        [crest - 0.01, crest + 0.03],
                    );
                }
            }
        }
    }
    if c.front && rosa {
        // Junto a la base del parabrisas inclinado.
        corner_mirrors(b, half, [0.50, 0.57], [0.50 * h, 0.64 * h], 0.25);
    } else if c.front {
        corner_mirrors(b, half, [0.0, 0.07], [0.55 * h, 0.70 * h], 0.30);
    }
}

/// Puertas del lado derecho, entre los pasos de rueda: dos o tres en un bus
/// urbano y una en los demás.
fn doors(c: &Ctx, urban: bool, rosa: bool) -> Vec<(f64, f64)> {
    let l = c.l;
    let arches: Vec<(f64, f64)> = c
        .axles()
        .iter()
        .map(|w| (w.x - w.reach() - 0.05, w.x + w.reach() + 0.05))
        .collect();
    let free =
        |a: f64, b: f64| a >= 0.25 && b <= l - 0.3 && arches.iter().all(|&(p, q)| b <= p || a >= q);
    let width: f64 = if rosa { 0.85 } else { 1.2 };
    let mut doors = Vec::new();
    if c.front {
        let end = arches
            .first()
            .map_or(0.30 + width, |a| (0.30 + width).min(a.0));
        if end - 0.30 >= 0.8 {
            doors.push((0.30, end));
        } else if let Some(&(_, q)) = arches.first() {
            if free(q + 0.05, q + 0.05 + width) {
                doors.push((q + 0.05, q + 0.05 + width));
            }
        }
    }
    if !urban {
        return doors;
    }
    if c.front && arches.len() >= 2 {
        let (gap_from, gap_to) = (arches[0].1, arches[1].0);
        let after = doors.last().map_or(0.0, |d| d.1 + 0.6);
        let middle = ((gap_from + gap_to) * 0.5).max(after + width * 0.5);
        let (a, b) = (middle - width * 0.5, middle + width * 0.5);
        if free(a, b) {
            doors.push((a, b));
        }
    }
    if !c.front {
        if let Some(&(p, _)) = arches.first() {
            let (a, b) = (p - 0.05 - width, p - 0.05);
            if free(a, b) && a >= 0.5 {
                doors.push((a, b));
            }
        }
    }
    if c.tail && (l > 10.5 || !c.front) {
        if let Some(&(_, q)) = arches.last() {
            let (a, b) = (q + 0.1, q + 0.1 + 1.1);
            if free(a, b) {
                doors.push((a, b));
            }
        }
    }
    doors
}
