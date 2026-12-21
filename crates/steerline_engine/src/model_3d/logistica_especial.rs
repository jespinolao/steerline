//! Generador 3D dedicado para combinaciones logísticas especiales, portuarias y de
//! transporte pesado:
//! - `aashto-wb-20d`: el antetren convertidor («converter dolly») de un eje del
//!   doble semirremolque AASHTO WB-20D [WB-67D], con la forma de los de Wabash y
//!   Silver Eagle. Su tracto y sus semirremolques siguen la ficha de forma
//!   pesada (`camion`), como los demás tractos con semirremolque.
//! - `mx-sct-de-2545` y `mx-sct-de-2970`: el antetren convertidor de dos ejes
//!   de los tractos con semirremolque y remolque de la SCT, el mismo con el
//!   tándem; lo demás, también con su ficha de forma pesada.
//! - `dg2018-t3s2s1s2` y `dg2018-c2r1`: el antetren convertidor de un eje del
//!   semirremolque remolque y del remolque simple del DG-2018, el del WB-20D
//!   con su cola más atrás; lo demás, también con su ficha de forma pesada.
//! - `au-austroads-tren-tipo-1`: el dolly de dos ejes del tren de carretera
//!   tipo I de Austroads, el mismo con su tándem y su lanza de 5,00 m; lo
//!   demás, también con su ficha de forma pesada.
//! - `ficha-portuario-kalmar-drg450`: el reach stacker Kalmar DRG450-60S5 en la
//!   postura de transporte, con un contenedor ISO de 40 pies atravesado
//!   adelante: ruedas gemelas delanteras bajo guardabarros curvos, cabina EGO
//!   entre los dos cilindros de levante, torres traseras con el pivote, pluma
//!   de caja con su cabezal, rotador, spreader y contrapeso con la placa de la
//!   cola.

#![allow(clippy::approx_constant, clippy::too_many_arguments)]

use std::f64::consts::TAU;

use super::{
    cabina::Palette,
    camion::inner_duals,
    casco::{lathe, rounded_box, tube, PART},
    geom::loft_rings,
    pesado::Paint,
    spec::Spec,
    Builder, Ctx, Face, Hub, Point3, WheelPaints,
};
use crate::plan_view::{reach_stacker_container, reach_stacker_flank};

/// Colores del Kalmar: los de su ficha de forma y, aclarados como ellos, los
/// de catálogo que la ficha no lleva: el gris negro RAL 7021 de la pluma, el
/// spreader y los ejes, el gris hierro RAL 7011 de la cabina y las llantas y
/// el ámbar de la baliza y los intermitentes.
#[derive(Clone, Copy)]
struct KalmarColors {
    red: [u8; 3],
    container: [u8; 3],
    dark: [u8; 3],
    boom: [u8; 3],
    cab: [u8; 3],
    glass: [u8; 3],
    metal: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
    amber: [u8; 3],
}

impl KalmarColors {
    fn of(spec: Option<&Spec>) -> Self {
        let mut colors = Self {
            red: [206, 88, 80],
            container: [146, 170, 196],
            dark: [62, 66, 72],
            boom: [122, 127, 134],
            cab: [150, 156, 162],
            glass: [146, 166, 182],
            metal: [204, 208, 212],
            headlamp: [244, 248, 252],
            taillamp: [214, 104, 96],
            amber: [226, 174, 84],
        };
        if let Some(s) = spec {
            colors.red = s.colors.paint;
            colors.container = s.colors.livery.unwrap_or(colors.container);
            colors.dark = s.colors.trim;
            colors.glass = s.colors.glass;
            colors.metal = s.colors.chrome;
            colors.headlamp = s.colors.headlamp;
            colors.taillamp = s.colors.taillamp;
        }
        colors
    }
}

pub(super) fn build(
    b: &mut Builder,
    c: &Ctx,
    spec: Option<&Spec>,
    index: usize,
) -> (Hub, WheelPaints) {
    // Del WB-20D, del DE-2545, del DE-2970, del T3S2S1S2 y del C2R1 del
    // DG-2018 y del tren de carretera tipo I de Austroads solo llega aquí su
    // antetren convertidor (`is_converter_dolly`).
    if crate::side_view::is_converter_dolly(c.id, index) {
        return build_converter_dolly(b, c, spec, index);
    }
    let colors = KalmarColors::of(spec);
    build_kalmar_reachstacker(b, c, colors);
    (
        Hub::Steel,
        WheelPaints {
            tyre: colors.dark,
            rim: colors.cab,
        },
    )
}

/// El intervalo de `a` a `b` del lado `sign` (+1 a la izquierda), ordenado.
fn span(sign: f64, a: f64, b: f64) -> [f64; 2] {
    let (p, q) = (sign * a, sign * b);
    [p.min(q), p.max(q)]
}

/// Prisma del polígono convexo `poly_xz` entre `y0` e `y1` (en cualquier
/// orden), hecho con `loft_rings` (no es `geom::extrude_xz`, un prisma).
fn extrude_xz_lofted(b: &mut Builder, rgb: [u8; 3], y0: f64, y1: f64, poly_xz: &[[f64; 2]]) {
    let ya = y0.min(y1);
    let yb = y0.max(y1);
    let r = |y: f64| -> Vec<Point3> { poly_xz.iter().map(|&[x, z]| [x, y, z]).collect() };
    loft_rings(b, rgb, &[r(ya), r(yb)], true);
}

fn cyl_link(b: &mut Builder, rgb: [u8; 3], p0: Point3, p1: Point3, radius: f64, segs: usize) {
    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-5 {
        return;
    }
    let ux = [d[0] / len, d[1] / len, d[2] / len];
    let rv = if ux[1].abs() < 0.85 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let mut vx = [
        ux[1] * rv[2] - ux[2] * rv[1],
        ux[2] * rv[0] - ux[0] * rv[2],
        ux[0] * rv[1] - ux[1] * rv[0],
    ];
    let vl = (vx[0] * vx[0] + vx[1] * vx[1] + vx[2] * vx[2]).sqrt();
    vx = [vx[0] / vl, vx[1] / vl, vx[2] / vl];
    let wx = [
        ux[1] * vx[2] - ux[2] * vx[1],
        ux[2] * vx[0] - ux[0] * vx[2],
        ux[0] * vx[1] - ux[1] * vx[0],
    ];
    let ring = |base: Point3| -> Vec<Point3> {
        (0..segs)
            .map(|i| {
                let a = (i as f64 / segs as f64) * TAU;
                let (ca, sa) = (a.cos() * radius, a.sin() * radius);
                [
                    base[0] + vx[0] * ca + wx[0] * sa,
                    base[1] + vx[1] * ca + wx[1] * sa,
                    base[2] + vx[2] * ca + wx[2] * sa,
                ]
            })
            .collect()
    };
    loft_rings(b, rgb, &[ring(p0), ring(p1)], true);
}

/// Neumático portuario toroidal suave con llanta sólida monótona en `y` y
/// cubo reductor exterior. La llanta de 25 pulgadas de un 18.00-25 mide unos
/// 0,38 radios del neumático: con su pestaña, 0,42.
fn port_wheel_smooth(
    b: &mut Builder,
    xc: f64,
    radius: f64,
    y_range: [f64; 2],
    tyre_rgb: [u8; 3],
    rim_rgb: [u8; 3],
    hub_rgb: [u8; 3],
) {
    let zc = radius;
    let ya = y_range[0].min(y_range[1]);
    let yb = y_range[0].max(y_range[1]);
    let w = yb - ya;
    let r_rim = radius * 0.42;
    let n_around = 32usize;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..n_around)
            .map(|i| {
                let th = TAU * (i as f64) / (n_around as f64);
                [xc + rad * th.sin(), y, (zc - rad * th.cos()).max(0.0)]
            })
            .collect()
    };
    let tyre_sections = vec![
        ring(ya + w * 0.06, r_rim * 0.96),
        ring(ya, radius * 0.84),
        ring(ya + w * 0.12, radius),
        ring(yb - w * 0.12, radius),
        ring(yb, radius * 0.84),
        ring(yb - w * 0.06, r_rim * 0.96),
    ];
    loft_rings(b, tyre_rgb, &tyre_sections, false);

    // Tambor de llanta monótono ordenado `ya < yb` (normales siempre hacia afuera).
    loft_rings(
        b,
        rim_rgb,
        &[
            ring(ya + w * 0.08, r_rim * 1.02),
            ring(yb - w * 0.08, r_rim * 1.02),
        ],
        true,
    );
    // Cubo planetario exterior en ambos flancos.
    loft_rings(
        b,
        hub_rgb,
        &[
            ring(ya + w * 0.03, r_rim * 0.44),
            ring(yb - w * 0.03, r_rim * 0.44),
        ],
        true,
    );
}

// ============================================================================
// AASHTO WB-20D, SCT DE-2545 y DE-2970 y DG-2018 · antetren convertidor
// ============================================================================

/// Altura del ojo de la lanza (m): las 34 pulgadas de los antetrenes
/// convertidores de Wabash y Silver Eagle.
const DOLLY_EYE_HEIGHT: f64 = 0.864;

/// Unidad 2 del WB-20D, de un eje, y del DE-2545 y del DE-2970, de dos, y
/// del DG-2018 la unidad 2 del T3S2S1S2 y la 1 del C2R1, de un eje:
/// antetren convertidor («converter dolly») con la forma de los de Wabash y
/// Silver Eagle (acero galvanizado): ojo de enganche con su caja amortiguada,
/// lanza en A de dos perfiles hasta el primer eje, pata de apoyo, bastidor
/// bajo la quinta rueda (sobre el eje equivalente: el eje o el centro del
/// tándem), ballestas en cada eje, guardabarros planos sobre las ruedas
/// gemelas con sus faldones y barra trasera con un piloto en cada punta.
/// Toma los colores de la ficha de forma pesada del vehículo (la del tracto y
/// los semirremolques). La placa del ojo, el fin de la lanza, los
/// guardabarros y los pilotos pasan por los puntos de su planta
/// (`plan_view::models::commercial::converter_dolly` y
/// `tandem_converter_dolly`).
fn build_converter_dolly(
    b: &mut Builder,
    c: &Ctx,
    spec: Option<&Spec>,
    index: usize,
) -> (Hub, WheelPaints) {
    let heavy = spec.and_then(|s| s.heavy.as_ref().map(|h| (s, h)));
    let palette = heavy.map(|(s, h)| Palette::new(s, h));
    let of = |p: Paint, fallback: [u8; 3]| palette.map_or(fallback, |q| q.of(p));
    let steel = of(Paint::Metal, [200, 204, 208]);
    let dark = of(Paint::Chassis, [94, 98, 104]);
    let trim = of(Paint::Trim, [84, 88, 94]);
    let lamp = of(Paint::Taillamp, [206, 108, 108]);
    let paints = WheelPaints {
        tyre: trim,
        rim: heavy.map_or(steel, |(_, h)| of(h.wheels.color, steel)),
    };

    // Flanco izquierdo de la planta, de adelante hacia atrás: la placa del
    // ojo, el fin de la lanza, el frente y la cola de los guardabarros y la
    // punta de la barra trasera.
    let (l, h, w) = (c.l, c.h, c.half());
    let mut flank: Vec<(f64, f64)> = c
        .bodies
        .first()
        .map(|o| o.points.iter().copied().filter(|p| p.1 > 1e-9).collect())
        .unwrap_or_default();
    flank.sort_by(|p, q| p.0.total_cmp(&q.0));
    let [eye, bar, fender_front, fender_rear, tail] = match flank[..] {
        [p0, p1, p2, p3, p4] => [p0, p1, p2, p3, p4],
        _ => [
            (0.0, 0.08 * w),
            (0.55 * l, 0.38 * w),
            (0.58 * l, w),
            (0.98 * l, w),
            (l, 0.44 * w),
        ],
    };
    // El eje equivalente y los ejes de su grupo (`side_view::rear_group`):
    // el mismo con un eje.
    let axle = c.unit.rear_axle.position;
    let axles: Vec<f64> = crate::side_view::rear_group(c.id, index)
        .iter()
        .map(|d| axle + d)
        .collect();
    let (first, last) = (axles[0], axles[axles.len() - 1]);
    let r = c.wheels.first().map_or(0.49, |wheel| wheel.radius);
    let z_eye = DOLLY_EYE_HEIGHT;

    // Ojo de enganche: placa con el ojo (oscuro) y su caja amortiguada.
    b.cuboid(
        steel,
        [eye.0, eye.0 + 0.16],
        [-eye.1, eye.1],
        [z_eye - 0.029, z_eye + 0.029],
    );
    lathe(
        b,
        trim,
        [eye.0 + 0.075, 0.0, z_eye + 0.029],
        [0.0, 0.0, 1.0],
        &[(0.0, 0.045), (0.004, 0.045)],
        16,
        PART,
    );
    rounded_box(
        b,
        steel,
        [eye.0 + 0.14, eye.0 + 0.40],
        [-0.115, 0.115],
        [z_eye - 0.074, z_eye + 0.076],
        0.035,
    );

    // Lanza en A: dos perfiles de 9,5 cm desde la caja del ojo hasta el
    // travesaño delantero, con el canto exterior sobre la planta.
    let outer = |x: f64| eye.1 + (bar.1 - eye.1) * (x - eye.0) / (bar.0 - eye.0);
    let (x0, x1) = (eye.0 + 0.38, bar.0);
    let (zl0, zl1) = (z_eye - 0.06, z_eye + 0.065);
    for sign in [1.0, -1.0] {
        let ring = [
            [x0, sign * (outer(x0) - 0.095), zl0],
            [x1, sign * (outer(x1) - 0.095), zl0],
            [x1, sign * outer(x1), zl0],
            [x0, sign * outer(x0), zl0],
        ];
        b.prism(steel, &ring, [0.0, 0.0, zl1 - zl0]);
    }
    // Pata de apoyo recogida bajo la lanza, con su travesaño.
    let xl = eye.0 + 0.55;
    let reach = outer(xl) - 0.085;
    b.cuboid(
        steel,
        [xl - 0.04, xl + 0.04],
        [-reach, reach],
        [zl0 - 0.04, zl0],
    );
    tube(b, steel, [xl, 0.0, zl0 - 0.04], [xl, 0.0, 0.32], 0.03, 12);
    b.cuboid(trim, [xl - 0.07, xl + 0.07], [-0.06, 0.06], [0.28, 0.32]);

    // Bastidor: travesaño delantero, largueros, travesaños bajo la quinta
    // rueda y barra trasera con un piloto en cada punta.
    let (zf0, zf1) = (z_eye - 0.064, z_eye + 0.086);
    b.cuboid(steel, [bar.0, bar.0 + 0.10], [-bar.1, bar.1], [zf0, zf1]);
    let span = |sign: f64, a: f64, d: f64| {
        let (p, q) = (sign * a, sign * d);
        [p.min(q), p.max(q)]
    };
    for sign in [1.0, -1.0] {
        b.cuboid(
            steel,
            [bar.0 + 0.10, tail.0 - 0.08],
            span(sign, bar.1 - 0.09, bar.1),
            [zf0, zf1],
        );
    }
    for dx in [-0.33, 0.25] {
        b.cuboid(
            steel,
            [axle + dx, axle + dx + 0.08],
            [-(bar.1 - 0.09), bar.1 - 0.09],
            [zf1 - 0.10, zf1],
        );
    }
    let bar_half = tail.1 - 0.11;
    b.cuboid(
        steel,
        [tail.0 - 0.10, tail.0],
        [-bar_half, bar_half],
        [zf0 - 0.14, zf0],
    );
    for sign in [1.0, -1.0] {
        b.cuboid(
            lamp,
            [tail.0 - 0.08, tail.0],
            span(sign, bar_half, tail.1),
            [zf0 - 0.14, zf0],
        );
    }

    // Ejes y ballestas bajo los largueros, con sus colgadores.
    for &x in &axles {
        tube(b, dark, [x, -0.70, r], [x, 0.70, r], 0.065, 16);
    }
    for sign in [1.0, -1.0] {
        let y = span(sign, bar.1 - 0.085, bar.1 - 0.005);
        for &x in &axles {
            b.cuboid(dark, [x - 0.42, x + 0.42], y, [r + 0.065, r + 0.165]);
            for dx in [-0.42, 0.36] {
                b.cuboid(dark, [x + dx, x + dx + 0.06], y, [r + 0.165, zf0]);
            }
        }
    }

    // Quinta rueda de 36 pulgadas sobre el eje: placa con su ranura (el
    // punto más alto de la unidad), base y soportes sobre los travesaños.
    let rq = 0.457;
    lathe(
        b,
        dark,
        [axle, 0.0, h - 0.073],
        [0.0, 0.0, 1.0],
        &[(0.0, rq * 0.9), (0.05, rq), (0.07, rq)],
        28,
        PART,
    );
    b.cuboid(
        trim,
        [axle + rq * 0.2, axle + rq],
        [-0.05, 0.05],
        [h - 0.072, h],
    );
    b.cuboid(
        dark,
        [axle - rq * 0.8, axle + rq * 0.8],
        [-rq * 0.85, rq * 0.85],
        [h - 0.22, h - 0.073],
    );
    for sign in [1.0, -1.0] {
        b.cuboid(
            steel,
            [axle - 0.30, axle + 0.30],
            span(sign, 0.28, 0.36),
            [zf1, h - 0.22],
        );
    }

    // Guardabarros planos sobre las ruedas gemelas (sus esquinas exteriores
    // son las de la planta), con su labio, sus soportes y los faldones.
    let top = 2.0 * r + 0.07;
    let inner = fender_front.1 - 0.675;
    for sign in [1.0, -1.0] {
        b.cuboid(
            steel,
            [fender_front.0, fender_rear.0],
            span(sign, inner, fender_front.1),
            [top, top + 0.02],
        );
        b.cuboid(
            steel,
            [fender_front.0, fender_rear.0],
            span(sign, fender_front.1 - 0.02, fender_front.1),
            [top - 0.05, top],
        );
        for x in [first - 0.30, last + 0.24] {
            b.cuboid(
                steel,
                [x, x + 0.06],
                span(sign, bar.1, inner + 0.02),
                [zf1 - 0.03, top],
            );
        }
        b.cuboid(
            trim,
            [fender_rear.0, fender_rear.0 + 0.012],
            span(sign, inner + 0.04, fender_front.1 - 0.01),
            [0.20, top],
        );
    }

    inner_duals(b, c, paints);
    (Hub::Steel, paints)
}

// ============================================================================
// Kalmar DRG450-60S5 · reach stacker con un contenedor ISO de 40 pies
// ============================================================================

/// Alto del contenedor ISO 1AA (8 pies 6 pulgadas) y de su fondo sobre el
/// suelo en la postura de transporte: su techo queda bajo el spreader. Su
/// fondo y su ancho en la planta son los del primer rectángulo de la planta
/// de la unidad (`reach_stacker_container`).
const CONTAINER_HEIGHT: f64 = 2.591;
const CONTAINER_FLOOR: f64 = 0.65;
/// Bajo del chasis y su cubierta entre los ejes.
const SILL: f64 = 0.55;
const DECK: f64 = 1.95;
/// Bajo y lomo de la pluma exterior (el lomo es el alto de la ficha, H3).
const BOOM_BOTTOM: f64 = 3.86;

/// Banda curva de espesor constante alrededor de un eje paralelo a `y` en
/// `centre` (`[x, z]`): radios `radii` (interior y exterior), de `y[0]` a
/// `y[1]` y de `angles[0]` a `angles[1]` radianes desde lo alto (positivo
/// hacia atrás), en `steps` tramos. Sus caras miran hacia fuera de la banda.
fn arc_band(
    b: &mut Builder,
    rgb: [u8; 3],
    centre: [f64; 2],
    radii: [f64; 2],
    y: [f64; 2],
    angles: [f64; 2],
    steps: usize,
) {
    let at = |r: f64, t: f64, y: f64| -> Point3 {
        [centre[0] + r * t.sin(), y, centre[1] + r * t.cos()]
    };
    let [ri, ro] = radii;
    let [ya, yb] = [y[0].min(y[1]), y[0].max(y[1])];
    let t = |k: usize| angles[0] + (angles[1] - angles[0]) * k as f64 / steps as f64;
    let mut points = Vec::new();
    let mut faces = Vec::new();
    let mut quad = |q: [Point3; 4]| {
        let n = points.len();
        points.extend_from_slice(&q);
        faces.push(Face::quad([n, n + 1, n + 2, n + 3]));
    };
    for k in 0..steps {
        let (t0, t1) = (t(k), t(k + 1));
        // Exterior e interior.
        quad([
            at(ro, t0, ya),
            at(ro, t1, ya),
            at(ro, t1, yb),
            at(ro, t0, yb),
        ]);
        quad([
            at(ri, t0, ya),
            at(ri, t0, yb),
            at(ri, t1, yb),
            at(ri, t1, ya),
        ]);
        // Costados.
        quad([
            at(ri, t0, ya),
            at(ri, t1, ya),
            at(ro, t1, ya),
            at(ro, t0, ya),
        ]);
        quad([
            at(ri, t0, yb),
            at(ro, t0, yb),
            at(ro, t1, yb),
            at(ri, t1, yb),
        ]);
    }
    // Puntas.
    let (t0, t1) = (angles[0], angles[1]);
    quad([
        at(ri, t0, ya),
        at(ro, t0, ya),
        at(ro, t0, yb),
        at(ri, t0, yb),
    ]);
    quad([
        at(ri, t1, ya),
        at(ri, t1, yb),
        at(ro, t1, yb),
        at(ro, t1, ya),
    ]);
    b.surface(rgb, &points, faces);
}

/// Cara plana `[x0, x1] × [z0, z1]` a la altura `y`, vuelta hacia `+y` si
/// `sign` es positivo.
fn side_face(b: &mut Builder, rgb: [u8; 3], sign: f64, y: f64, x: [f64; 2], z: [f64; 2]) {
    let q = [
        [x[0], y, z[0]],
        [x[1], y, z[0]],
        [x[1], y, z[1]],
        [x[0], y, z[1]],
    ];
    let inside = [(x[0] + x[1]) * 0.5, y - sign, (z[0] + z[1]) * 0.5];
    b.convex_face(rgb, q, inside);
}

/// Kalmar DRG450-60S5 en la postura de transporte, en metros desde el frente
/// (la cara delantera del contenedor) hacia atrás (`x`), a la izquierda (`y`)
/// y desde el suelo (`z`):
/// - ruedas 18.00-25 de la planta: gemelas en el eje motriz delantero, bajo
///   guardabarros curvos con sus faros, y simples en el eje trasero
///   directriz, bajo el contrapeso;
/// - chasis rojo angosto entre las ruedas delanteras y de 2,80 m entre los
///   ejes, con su peldaño y su escalerilla; capó del motor y contrapeso de
///   borde superior redondeado, con la placa de la cola y sus pilotos;
/// - cabina EGO de gris hierro, con los vidrios hundidos entre sus pilares,
///   entre los dos cilindros de levante, que suben desde el chasis detrás de
///   las ruedas delanteras hasta la ménsula de la pluma, y barandas a sus
///   costados;
/// - torres traseras con el pasador del pivote, pluma de caja horizontal (su
///   lomo es el alto de la ficha), pluma interior y cabezal con sus focos;
/// - rotador, spreader telescópico con sus vigas extremas sobre las esquinas
///   del contenedor, y el contenedor ISO 1AA de 40 pies con sus esquineros,
///   largueros, ondas en los costados y las puertas con cuatro barras de
///   cierre en su extremo izquierdo.
///
/// El contorno de la planta (`reach_stacker_flank`) pasa por las puntas de
/// los guardabarros, las esquinas del chasis y del contrapeso y la placa de
/// la cola; el del contenedor, el primer rectángulo de la planta de cálculo
/// (`reach_stacker_container`), por sus esquineros.
fn build_kalmar_reachstacker(b: &mut Builder, c: &Ctx, col: KalmarColors) {
    let (l, h) = (c.l, c.h);
    let unit = c.unit;
    let (depth, container_width) = reach_stacker_container(unit);
    let half = container_width / 2.0;
    let xf = unit
        .steer_axle
        .as_ref()
        .map_or(unit.front_overhang, |a| a.position);
    let xr = unit.rear_axle.position;
    let [fender_front, fender_rear, chassis_front, chassis_rear, weight_front, chamfer, tail] =
        reach_stacker_flank(unit);
    let radius = c.wheels.first().map_or(0.835, |w| w.radius);

    // 1. Ruedas: el par gemelo delantero son dos neumáticos con la separación
    // entre ellos; los traseros, simples.
    let tyre = unit.rear_axle.tyre_width;
    for wheel in &c.wheels {
        let tyres = if wheel.right - wheel.left > 1.6 * tyre {
            vec![
                [wheel.left, wheel.left + tyre],
                [wheel.right - tyre, wheel.right],
            ]
        } else {
            vec![[wheel.left, wheel.right]]
        };
        for y in tyres {
            port_wheel_smooth(b, wheel.x, wheel.radius, y, col.dark, col.cab, col.boom);
        }
    }

    // 2. Guardabarros curvos sobre las ruedas gemelas, de 0,04 m de espesor,
    // con sus puntas en las de la planta, y un faro en cada uno.
    let outer = radius + 0.115;
    let reach = [
        -((xf - fender_front.0) / outer).asin(),
        ((fender_rear.0 - xf) / outer).asin(),
    ];
    for sign in [1.0, -1.0] {
        arc_band(
            b,
            col.red,
            [xf, radius],
            [radius + 0.075, outer],
            span(sign, 0.90, fender_front.1),
            reach,
            14,
        );
        b.cuboid(
            col.headlamp,
            [xf - 0.62, xf - 0.52],
            span(sign, 1.72, 1.96),
            [1.53, 1.66],
        );
    }

    // 3. Chasis: frente angosto entre las ruedas gemelas (sus flancos
    // interiores quedan a 0,955 m), con el logotipo; diferencial del eje
    // motriz; cuerpo entre los ejes, de 2,60 m bajo la cubierta, con el
    // estanque de combustible y el hidráulico a cada costado hasta la planta,
    // el peldaño largo y la escalerilla de la izquierda; núcleo entre las
    // ruedas traseras con el eje directriz.
    b.cuboid(
        col.red,
        [fender_front.0, chassis_front.0],
        [-0.90, 0.90],
        [SILL, 1.85],
    );
    b.cuboid(
        col.metal,
        [fender_front.0 - 0.02, fender_front.0],
        [-0.42, 0.42],
        [1.42, 1.62],
    );
    b.cuboid(
        col.boom,
        [xf - 0.32, xf + 0.32],
        [-0.70, 0.70],
        [0.40, SILL],
    );
    let core = chassis_front.1 - 0.10;
    b.cuboid(
        col.red,
        [chassis_front.0, chassis_rear.0],
        [-core, core],
        [SILL, DECK],
    );
    let tanks = [[chassis_front.0, xf + 3.05], [xf + 3.15, chassis_rear.0]];
    for sign in [1.0, -1.0] {
        for xs in tanks {
            b.cuboid(col.red, xs, span(sign, core, chassis_front.1), [0.70, 1.78]);
        }
        b.cuboid(
            col.dark,
            [chassis_front.0 + 0.10, chassis_rear.0 - 0.15],
            span(sign, core, chassis_front.1 + 0.05),
            [SILL, SILL + 0.06],
        );
    }
    let ladder = [chassis_front.0 + 0.06, chassis_front.0 + 0.46];
    let rail = span(1.0, chassis_front.1, chassis_front.1 + 0.07);
    for x in ladder {
        b.cuboid(col.dark, [x - 0.02, x + 0.02], rail, [SILL + 0.06, DECK]);
    }
    for z in [0.92, 1.26, 1.60] {
        b.cuboid(
            col.dark,
            [ladder[0] + 0.02, ladder[1] - 0.02],
            rail,
            [z, z + 0.05],
        );
    }
    b.cuboid(
        col.red,
        [chassis_rear.0, xr + 0.92],
        [-0.95, 0.95],
        [1.00, 1.80],
    );
    b.cuboid(
        col.boom,
        [xr - 0.16, xr + 0.16],
        [-1.03, 1.03],
        [0.66, 1.00],
    );

    // 4. Contrapeso: el cuerpo sobre las ruedas traseras, con el borde
    // superior redondeado (un bisel de 0,15 m, más suave que un pliegue), y
    // el bloque tras ellas, con el chaflán de la cola de la planta; capó del
    // motor entre la cabina y el contrapeso.
    let w = weight_front.1;
    let back = l - 0.02;
    let cut = w - (back - chamfer.0);
    let plan = |front: f64| -> [[f64; 2]; 6] {
        [
            [front, -w],
            [chamfer.0, -w],
            [back, -cut],
            [back, cut],
            [chamfer.0, w],
            [front, w],
        ]
    };
    let ring =
        |p: &[[f64; 2]], z: f64| -> Vec<Point3> { p.iter().map(|q| [q[0], q[1], z]).collect() };
    let body = plan(weight_front.0);
    let bevel = 0.15;
    let taper = bevel * (std::f64::consts::FRAC_PI_8).tan();
    let top = [
        [weight_front.0 + bevel, -(w - bevel)],
        [chamfer.0 - taper, -(w - bevel)],
        [back - bevel, -(cut - taper)],
        [back - bevel, cut - taper],
        [chamfer.0 - taper, w - bevel],
        [weight_front.0 + bevel, w - bevel],
    ];
    loft_rings(
        b,
        col.red,
        &[ring(&body, 1.80), ring(&body, 2.30), ring(&top, 2.45)],
        true,
    );
    b.prism(
        col.red,
        &ring(&plan(xr + 0.92), SILL),
        [0.0, 0.0, 1.80 - SILL],
    );
    b.cuboid(
        col.red,
        [xf + 3.30, weight_front.0],
        [-1.20, 1.20],
        [DECK, 2.35],
    );

    // Placa de la cola (las franjas de advertencia) hasta la planta, logotipo,
    // pilotos, intermitentes y luces de marcha atrás.
    b.prism(
        col.metal,
        &[
            [back, -cut, 0.82],
            [l, -tail.1, 0.82],
            [l, tail.1, 0.82],
            [back, cut, 0.82],
        ],
        [0.0, 0.0, 0.40],
    );
    b.cuboid(col.metal, [back, l], [-0.34, 0.34], [1.55, 1.95]);
    for sign in [1.0, -1.0] {
        b.cuboid(
            col.taillamp,
            [back, l],
            span(sign, 1.10, 1.38),
            [1.32, 1.46],
        );
        b.cuboid(col.amber, [back, l], span(sign, 0.86, 1.04), [1.32, 1.46]);
        b.cuboid(
            col.headlamp,
            [back, l],
            span(sign, 0.62, 0.80),
            [1.32, 1.46],
        );
    }

    // 5. Cabina EGO: faldón, pilares de esquina y de la puerta, techo con su
    // alero, vidrios hundidos 0,03 m y la baliza en el techo.
    let (x0, x1, wc) = (xf + 1.50, xf + 3.25, 0.78);
    let (belt, roof, crown) = (2.32, 3.40, 3.48);
    let post = 0.08;
    let door = x0 + 0.95;
    b.cuboid(col.cab, [x0, x1], [-wc, wc], [DECK, belt]);
    b.cuboid(
        col.cab,
        [x0 - 0.05, x1 + 0.03],
        [-(wc + 0.03), wc + 0.03],
        [roof, crown],
    );
    for sign in [1.0, -1.0] {
        for xa in [x0, door, x1 - post] {
            b.cuboid(
                col.cab,
                [xa, xa + post],
                span(sign, wc - post, wc),
                [belt, roof],
            );
        }
    }
    let inside = [(x0 + x1) * 0.5, 0.0, (belt + roof) * 0.5];
    let inset = 0.03;
    for x in [x0 + inset, x1 - inset] {
        b.convex_face(
            col.glass,
            [
                [x, -(wc - post), belt],
                [x, wc - post, belt],
                [x, wc - post, roof],
                [x, -(wc - post), roof],
            ],
            inside,
        );
    }
    for sign in [1.0, -1.0] {
        let y = sign * (wc - inset);
        for xs in [[x0 + post, door], [door + post, x1 - post]] {
            side_face(b, col.glass, sign, y, xs, [belt, roof]);
        }
    }
    b.cylinder_z(
        col.amber,
        (x1 - 0.25, 0.45),
        [crown, crown + 0.14],
        0.07,
        12,
    );

    // Baranda de la plataforma de acceso, a la izquierda de la cabina (la
    // ficha: «platform & hand rails (LHS)»), detrás del soporte del cilindro.
    let y = core - 0.04;
    for x in [xf + 1.45, xf + 3.40] {
        cyl_link(b, col.dark, [x, y, DECK], [x, y, 2.95], 0.025, 8);
    }
    for z in [2.45, 2.93] {
        cyl_link(b, col.dark, [xf + 1.45, y, z], [xf + 3.40, y, z], 0.025, 8);
    }

    // 6. Cilindros de levante, por fuera de la cabina: soporte en el chasis,
    // camisa y vástago hasta la ménsula bajo la pluma.
    let foot = [xf + 1.15, 2.15];
    let head = [xf + 2.60, BOOM_BOTTOM - 0.06];
    let split = [
        foot[0] + (head[0] - foot[0]) * 0.62,
        foot[1] + (head[1] - foot[1]) * 0.62,
    ];
    for sign in [1.0, -1.0] {
        let y = sign * 1.08;
        b.cuboid(
            col.red,
            [xf + 0.95, xf + 1.35],
            [y - 0.16, y + 0.16],
            [DECK, 2.25],
        );
        cyl_link(
            b,
            col.boom,
            [foot[0], y, foot[1]],
            [split[0], y, split[1]],
            0.13,
            16,
        );
        cyl_link(
            b,
            col.metal,
            [split[0], y, split[1]],
            [head[0], y, head[1]],
            0.08,
            16,
        );
    }
    b.cuboid(
        col.boom,
        [head[0] - 0.22, head[0] + 0.22],
        [-1.24, 1.24],
        [BOOM_BOTTOM - 0.18, BOOM_BOTTOM],
    );

    // 7. Torres traseras, orejas de la pluma y pasador del pivote.
    let pivot = [xr - 0.39, 3.75];
    for sign in [1.0, -1.0] {
        extrude_xz_lofted(
            b,
            col.red,
            sign * 0.62,
            sign * 0.98,
            &[
                [xr - 1.45, 2.35],
                [xr - 0.05, 2.35],
                [xr - 0.15, 3.95],
                [xr - 0.70, 3.95],
            ],
        );
        b.cuboid(
            col.boom,
            [pivot[0] - 0.22, pivot[0] + 0.22],
            span(sign, 0.50, 0.60),
            [pivot[1] - 0.16, BOOM_BOTTOM],
        );
    }
    cyl_link(
        b,
        col.metal,
        [pivot[0], -1.04, pivot[1]],
        [pivot[0], 1.04, pivot[1]],
        0.10,
        16,
    );

    // 8. Pluma exterior horizontal, con el bajo de la cola biselado; pluma
    // interior, cabezal con sus focos, portamangueras a la izquierda.
    let boom_front = xf - 0.25;
    extrude_xz_lofted(
        b,
        col.boom,
        -0.50,
        0.50,
        &[
            [boom_front, BOOM_BOTTOM],
            [xr - 0.30, BOOM_BOTTOM],
            [xr + 0.05, 4.06],
            [xr + 0.05, h],
            [boom_front, h],
        ],
    );
    b.cuboid(
        col.boom,
        [1.55, boom_front + 0.40],
        [-0.42, 0.42],
        [3.94, 4.52],
    );
    extrude_xz_lofted(
        b,
        col.boom,
        -0.42,
        0.42,
        &[
            [1.60, 4.52],
            [1.05, 4.46],
            [0.72, 4.18],
            [0.72, 3.84],
            [1.55, 3.84],
            [1.60, 3.94],
        ],
    );
    for sign in [1.0, -1.0] {
        b.cuboid(
            col.headlamp,
            [0.70, 0.74],
            span(sign, 0.16, 0.32),
            [4.00, 4.10],
        );
    }
    b.cuboid(
        col.dark,
        [boom_front + 0.60, xr - 1.60],
        [0.50, 0.54],
        [4.18, 4.26],
    );

    // 9. Rotador bajo el cabezal, sobre el centro del contenedor, y spreader:
    // bastidor central, brazos telescópicos y vigas extremas sobre las
    // esquinas del contenedor.
    let xc = depth * 0.5;
    let floor = CONTAINER_FLOOR;
    let lid = floor + CONTAINER_HEIGHT;
    b.cuboid(
        col.boom,
        [xc - 0.30, xc + 0.30],
        [-0.40, 0.40],
        [3.56, 3.84],
    );
    b.cylinder_z(col.dark, (xc, 0.0), [3.50, 3.56], 0.48, 24);
    b.cuboid(col.boom, [0.80, 1.64], [-2.10, 2.10], [lid, 3.50]);
    b.cuboid(
        col.boom,
        [0.92, 1.52],
        [-(half - 0.176), half - 0.176],
        [lid + 0.05, lid + 0.22],
    );
    for sign in [1.0, -1.0] {
        b.cuboid(
            col.boom,
            [0.0, depth],
            span(sign, half - 0.176, half),
            [lid, lid + 0.23],
        );
    }

    // 10. Contenedor ISO 1AA de 40 pies: caja con los costados 0,014 m por
    // dentro de las crestas de sus ondas y el techo y el piso 4 mm por dentro
    // de los esquineros; esquineros, postes, largueros superiores e
    // inferiores, ondas de los costados cada 0,56 m y, en el extremo
    // izquierdo, las puertas con su junta y cuatro barras de cierre.
    let skin = 0.014;
    let end = half - 0.016;
    b.cuboid(
        col.container,
        [skin, depth - skin],
        [-end, end],
        [floor + 0.004, lid - 0.004],
    );
    for sign in [1.0, -1.0] {
        let y_casting = span(sign, half - 0.178, half);
        for xs in [[0.0, 0.18], [depth - 0.18, depth]] {
            for zs in [[floor, floor + 0.12], [lid - 0.12, lid]] {
                b.cuboid(col.metal, xs, y_casting, zs);
            }
        }
        for xs in [[0.0, 0.16], [depth - 0.16, depth]] {
            b.cuboid(col.container, xs, y_casting, [floor + 0.12, lid - 0.12]);
        }
    }
    let inner = half - 0.178;
    for xs in [[0.0, 0.10], [depth - 0.10, depth]] {
        b.cuboid(col.container, xs, [-inner, inner], [lid - 0.13, lid]);
        b.cuboid(col.container, xs, [-inner, inner], [floor, floor + 0.15]);
    }
    let waves = [floor + 0.15, lid - 0.13];
    let count = ((2.0 * (inner - 0.20)) / 0.56).floor() as i32;
    for k in 0..=count {
        let y0 = (f64::from(k) - f64::from(count) * 0.5) * 0.56 - 0.07;
        let y1 = y0 + 0.14;
        for (x, x_in, sign) in [(0.0, skin, -1.0), (depth, depth - skin, 1.0)] {
            let q = [
                [x, y0, waves[0]],
                [x, y1, waves[0]],
                [x, y1, waves[1]],
                [x, y0, waves[1]],
            ];
            b.convex_face(col.container, q, [x - sign, y0, waves[0]]);
            for (y, s) in [(y0, -1.0), (y1, 1.0)] {
                let flank = [
                    [x, y, waves[0]],
                    [x_in, y, waves[0]],
                    [x_in, y, waves[1]],
                    [x, y, waves[1]],
                ];
                b.convex_face(col.container, flank, [x, y - s, waves[0]]);
            }
        }
    }
    let doors = [floor + 0.12, lid - 0.12];
    b.cuboid(
        col.dark,
        [xc - 0.005, xc + 0.005],
        [end, end + 0.006],
        doors,
    );
    for x in [0.42, 0.86, depth - 0.90, depth - 0.46] {
        b.cuboid(
            col.metal,
            [x, x + 0.04],
            [end, half],
            [floor + 0.20, lid - 0.20],
        );
    }
}
