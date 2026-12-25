//! Generador 3D dedicado para maquinaria pesada de movimiento de tierras,
//! vialidad y minería subterránea (Lote 3):
//! - `ficha-cargador-cat-950gc`: Cargador frontal articulado Caterpillar 950 GC
//! - `ficha-dumper-cat-745`: Camión articulado 6×6 Caterpillar 745 (ADT)
//! - `ficha-motoniveladora-cat-140`: Motoniveladora Caterpillar 140
//! - `ficha-minero-epiroc-st14`: Cargador subterráneo LHD Epiroc Scooptram ST14
//! - `ficha-excavadora-cat-320`: Excavadora hidráulica sobre orugas Caterpillar 320

#![allow(clippy::approx_constant, clippy::too_many_arguments)]

use std::f64::consts::TAU;

use super::{
    geom::{centre_of, loft_rings, newell},
    spec::Spec,
    Builder, Ctx, Face, Half, Hub, Point3, WheelPaints,
};
use crate::RearSteering;

#[derive(Clone, Copy)]
struct EarthColors {
    paint: [u8; 3],
    livery: [u8; 3],
    trim: [u8; 3],
    steel: [u8; 3],
    glass: [u8; 3],
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

impl Default for EarthColors {
    fn default() -> Self {
        Self {
            paint: [234, 172, 28],
            livery: [52, 56, 62],
            trim: [36, 40, 46],
            steel: [88, 94, 104],
            glass: [52, 74, 88],
            chrome: [208, 214, 220],
            headlamp: [246, 250, 254],
            taillamp: [204, 38, 36],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(EarthColors::default, |s| EarthColors {
        paint: s.colors.paint,
        livery: s.colors.livery.unwrap_or([52, 56, 62]),
        trim: s.colors.trim,
        steel: [88, 94, 104],
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
    });

    bind_plan_on_frames(b, c, colors.trim);

    match c.id {
        "ficha-cargador-cat-950gc" => build_cat_950gc(b, c, colors),
        "ficha-dumper-cat-745" => build_cat_745(b, c, colors),
        "ficha-motoniveladora-cat-140" => build_cat_140(b, c, colors),
        "ficha-minero-epiroc-st14" => build_epiroc_st14(b, c, colors),
        _ => build_cat_320(b, c, colors),
    }
    b.on(Half::Front);

    (
        Hub::Steel,
        WheelPaints {
            tyre: colors.trim,
            rim: colors.paint,
        },
    )
}

/// Un vértice sobre cada punto del contorno en planta (la planta y el 3D
/// coinciden), con el bastidor que lleva ese punto en la planta.
fn bind_plan_on_frames(b: &mut Builder, c: &Ctx, rgb: [u8; 3]) {
    b.mesh(rgb);
    let z = (c.h * 0.42).clamp(0.45, 1.45);
    for outline in &c.bodies {
        for &(x, y) in &outline.points {
            b.on(c.half_at(x));
            let m = b.mesh(rgb);
            b.vertex(m, [x, y, z]);
        }
    }
    b.on(Half::Front);
}

/// Extrusión transversal cerrada de un polígono convexo `(x, z)` entre `y0` y `y1` (`y0 < y1`).
fn extrude_xz_convex(b: &mut Builder, rgb: [u8; 3], y0: f64, y1: f64, poly_xz: &[[f64; 2]]) {
    let ring = |y: f64| -> Vec<Point3> { poly_xz.iter().map(|&[x, z]| [x, y, z]).collect() };
    loft_rings(b, rgb, &[ring(y0), ring(y1)], true);
}

/// Neumático toroidal pesado con llanta sólida monótona en `y` y cubo reductor planetario exterior
/// (normales 100 % hacia afuera en vistas laterales y 3/4).
fn earthmover_wheel(
    b: &mut Builder,
    tyre_rgb: [u8; 3],
    rim_rgb: [u8; 3],
    hub_rgb: [u8; 3],
    xc: f64,
    y_in: f64,
    y_out: f64,
    r: f64,
) {
    let zc = r;
    let segs = 28usize;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..segs)
            .map(|i| {
                let a = (i as f64 / segs as f64) * TAU;
                [xc + rad * a.cos(), y, zc + rad * a.sin()]
            })
            .collect()
    };
    let sign = if y_out >= y_in { 1.0 } else { -1.0 };
    let w = (y_out - y_in).abs();
    let y0 = y_in;
    let y1 = y_in + sign * w * 0.10;
    let y2 = y_in + sign * w * 0.88;
    let y3 = y_out;
    let r_rim = r * 0.54;
    let r_bulge = r * 0.96;

    // Carcasa toroidal suave de caucho (toca exactamente z = 0)
    let tyre_sections = vec![
        ring(y0 + sign * w * 0.05, r_rim * 0.96),
        ring(y0, r * 0.80),
        ring(y1, r),
        ring(y2, r),
        ring(y3, r_bulge),
        ring(y3 - sign * w * 0.06, r_rim * 0.96),
    ];
    loft_rings(b, tyre_rgb, &tyre_sections, false);

    // Tambor sólido de llanta ordenado de menor a mayor `y` (tapas planas siempre hacia afuera)
    let (yr_a, yr_b) = (
        (y0 + sign * w * 0.08).min(y3 - sign * w * 0.16),
        (y0 + sign * w * 0.08).max(y3 - sign * w * 0.16),
    );
    loft_rings(
        b,
        rim_rgb,
        &[ring(yr_a, r_rim * 1.02), ring(yr_b, r_rim * 1.02)],
        true,
    );
    // Aro pestaña exterior de llanta
    let (yf_a, yf_b) = (
        (y3 - sign * w * 0.17).min(y3 - sign * w * 0.055),
        (y3 - sign * w * 0.17).max(y3 - sign * w * 0.055),
    );
    loft_rings(
        b,
        rim_rgb,
        &[ring(yf_a, r_rim * 0.86), ring(yf_b, r_rim * 1.02)],
        false,
    );

    // Cubo reductor planetario exterior
    let (yh_a, yh_b) = (
        (y3 - sign * w * 0.20).min(y3 - sign * w * 0.03),
        (y3 - sign * w * 0.20).max(y3 - sign * w * 0.03),
    );
    loft_rings(
        b,
        hub_rgb,
        &[ring(yh_a, r_rim * 0.48), ring(yh_b, r_rim * 0.44)],
        true,
    );
}

/// Cilindro o pasador hidráulico entre dos puntos 3D.
fn hydraulic_link(b: &mut Builder, rgb: [u8; 3], p0: Point3, p1: Point3, radius: f64, segs: usize) {
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let dz = p1[2] - p0[2];
    let len = (dx * dx + dy * dy + dz * dz).sqrt();
    if len < 1e-5 {
        return;
    }
    let ux = [dx / len, dy / len, dz / len];
    let ref_v = if ux[1].abs() < 0.85 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let mut vx = [
        ux[1] * ref_v[2] - ux[2] * ref_v[1],
        ux[2] * ref_v[0] - ux[0] * ref_v[2],
        ux[0] * ref_v[1] - ux[1] * ref_v[0],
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

/// Guardabarros curvo pesado suave continuo sobre neumático gigante, acotado a `[0, max_x]`.
fn curved_fender(
    b: &mut Builder,
    rgb: [u8; 3],
    xc: f64,
    r_in: f64,
    thick: f64,
    y0: f64,
    y1: f64,
    a_from: f64,
    a_to: f64,
    max_x: f64,
    zc: f64,
) {
    let steps = 10usize;
    let mut sections = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = a_from + (a_to - a_from) * (i as f64 / steps as f64);
        let x_i = (xc + r_in * a.cos()).clamp(0.0, max_x);
        let z_i = (zc + r_in * a.sin()).max(0.18);
        let x_o = (xc + (r_in + thick) * a.cos()).clamp(0.0, max_x);
        let z_o = (zc + (r_in + thick) * a.sin()).max(0.18);
        sections.push(vec![
            [x_i, y0, z_i],
            [x_o, y0, z_o],
            [x_o, y1, z_o],
            [x_i, y1, z_i],
        ]);
    }
    loft_rings(b, rgb, &sections, true);
}

/// Viga lateral perfilada por tramos convexos entre estaciones `[x, z_low, z_high]`.
fn profiled_beam(b: &mut Builder, rgb: [u8; 3], y0: f64, y1: f64, stations: &[[f64; 3]]) {
    for pair in stations.windows(2) {
        let ([x0, zl0, zh0], [x1, zl1, zh1]) = (pair[0], pair[1]);
        extrude_xz_convex(
            b,
            rgb,
            y0,
            y1,
            &[[x0, zl0], [x1, zl1], [x1, zh1], [x0, zh0]],
        );
    }
}

// ============================================================================
// 11. CATERPILLAR 950 GC · Cargador frontal articulado (8,238 × 2,927 × 3,596 m)
// ============================================================================

/// Cuadrilátero de `pts` con su normal hacia `outward`.
fn oriented_quad(pts: &[Point3], idx: [usize; 4], outward: Point3) -> Face {
    let n = newell(&idx.map(|i| pts[i]));
    if n[0] * outward[0] + n[1] * outward[1] + n[2] * outward[2] < 0.0 {
        Face::quad([idx[3], idx[2], idx[1], idx[0]])
    } else {
        Face::quad(idx)
    }
}

/// Loft entre secciones convexas con cada cara vuelta hacia fuera del centro
/// de su propio tramo (no del centro de toda la pieza): un brazo curvo, un
/// guardabarros o un capó redondeado conservan sus normales hacia fuera en
/// todo el largo. `lines` marca los vértices del anillo cuya arista a lo
/// largo se dibuja: el hombro de una superficie redondeada que, lisa, no
/// tendría contorno.
fn loft_local(
    b: &mut Builder,
    rgb: [u8; 3],
    sections: &[Vec<Point3>],
    cap_ends: bool,
    lines: &[usize],
) {
    if sections.len() < 2 {
        return;
    }
    let n = sections[0].len();
    if n < 3 || sections.iter().any(|s| s.len() != n) {
        return;
    }
    let centres: Vec<Point3> = sections.iter().map(|s| centre_of(s)).collect();
    let pts: Vec<Point3> = sections.iter().flatten().copied().collect();
    let mut faces = Vec::with_capacity((sections.len() - 1) * n);
    for s in 0..sections.len() - 1 {
        let (a0, b0) = (s * n, (s + 1) * n);
        let (ca, cb) = (centres[s], centres[s + 1]);
        let mid = [
            (ca[0] + cb[0]) * 0.5,
            (ca[1] + cb[1]) * 0.5,
            (ca[2] + cb[2]) * 0.5,
        ];
        for i in 0..n {
            let j = (i + 1) % n;
            let q = [pts[a0 + i], pts[a0 + j], pts[b0 + j], pts[b0 + i]];
            let (nm, fc) = (newell(&q), centre_of(&q));
            let out = [fc[0] - mid[0], fc[1] - mid[1], fc[2] - mid[2]];
            let flip = nm[0] * out[0] + nm[1] * out[1] + nm[2] * out[2] < 0.0;
            let mut face = Face::quad(if flip {
                [a0 + i, b0 + i, b0 + j, a0 + j]
            } else {
                [a0 + i, a0 + j, b0 + j, b0 + i]
            });
            // Aristas a lo largo por el vértice `i` y por el `j`.
            let (along_i, along_j) = if flip { (0, 2) } else { (3, 1) };
            if lines.contains(&i) {
                face.line |= 1 << along_i;
            }
            if lines.contains(&j) {
                face.line |= 1 << along_j;
            }
            faces.push(face);
        }
    }
    b.surface(rgb, &pts, faces);
    if cap_ends {
        let last = sections.len() - 1;
        for (ring, toward, group) in [
            (&sections[0], centres[1], 1u32),
            (&sections[last], centres[last - 1], 2u32),
        ] {
            let mut cap = ring.clone();
            if super::facing(&cap, toward) < 0.0 {
                cap.reverse();
            }
            b.polygon(rgb, &cap, group);
        }
    }
}

/// Placa curva de espesor `thick` a lo ancho, de `y0` a `y1`, que sigue el
/// perfil abierto `outer` (x, z) con el material hacia `cavity`, un punto del
/// hueco que rodea: cara exterior, cara interior y los dos cantos. Los
/// extremos a lo ancho quedan abiertos contra las placas laterales, que los
/// tapan; sus bordes dibujan la unión. `bevel` retrasa el canto del primer
/// punto (el filo de una cuchilla).
fn curved_plate_y(
    b: &mut Builder,
    rgb: [u8; 3],
    (y0, y1): (f64, f64),
    outer: &[[f64; 2]],
    thick: f64,
    cavity: [f64; 2],
    bevel: f64,
) {
    let m = outer.len();
    if m < 2 {
        return;
    }
    let normals: Vec<[f64; 2]> = outer
        .windows(2)
        .map(|w| {
            let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let len = dx.hypot(dz).max(1e-9);
            let nrm = [-dz / len, dx / len];
            let mid = [(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5];
            if nrm[0] * (cavity[0] - mid[0]) + nrm[1] * (cavity[1] - mid[1]) < 0.0 {
                [-nrm[0], -nrm[1]]
            } else {
                nrm
            }
        })
        .collect();
    let inner: Vec<[f64; 2]> = (0..m)
        .map(|k| {
            let nrm = if k == 0 {
                normals[0]
            } else if k == m - 1 {
                normals[m - 2]
            } else {
                // Inglete: el espesor se mantiene a ambos lados del vértice.
                let (a, c) = (normals[k - 1], normals[k]);
                let s = [a[0] + c[0], a[1] + c[1]];
                let l = s[0].hypot(s[1]).max(1e-9);
                let cos_half = ((s[0] * a[0] + s[1] * a[1]) / l).max(0.5);
                [s[0] / l / cos_half, s[1] / l / cos_half]
            };
            let shift = if k == 0 { bevel } else { 0.0 };
            [
                outer[k][0] + thick * nrm[0] + shift,
                outer[k][1] + thick * nrm[1],
            ]
        })
        .collect();
    let mut pts = Vec::with_capacity(4 * m);
    for (ring, y) in [(outer, y0), (outer, y1), (&inner[..], y0), (&inner[..], y1)] {
        pts.extend(ring.iter().map(|p| [p[0], y, p[1]]));
    }
    let mut faces = Vec::with_capacity(2 * m + 2);
    for (k, nrm) in normals.iter().enumerate() {
        faces.push(oriented_quad(
            &pts,
            [k, k + 1, m + k + 1, m + k],
            [-nrm[0], 0.0, -nrm[1]],
        ));
        faces.push(oriented_quad(
            &pts,
            [2 * m + k, 2 * m + k + 1, 3 * m + k + 1, 3 * m + k],
            [nrm[0], 0.0, nrm[1]],
        ));
    }
    let start = [outer[0][0] - outer[1][0], 0.0, outer[0][1] - outer[1][1]];
    faces.push(oriented_quad(&pts, [0, 2 * m, 3 * m, m], start));
    let end = [
        outer[m - 1][0] - outer[m - 2][0],
        0.0,
        outer[m - 1][1] - outer[m - 2][1],
    ];
    faces.push(oriented_quad(
        &pts,
        [m - 1, 3 * m - 1, 4 * m - 1, 2 * m - 1],
        end,
    ));
    b.surface(rgb, &pts, faces);
}

/// Guardabarros en arco sobre una rueda de centro (`xc`, `zc`): banda de radio
/// interior `r_in` y espesor `thick` entre los ángulos `from` y `to` (desde la
/// cola, hacia arriba) y a lo ancho de `y0` a `y1`.
fn arc_fender(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, zc): (f64, f64),
    (r_in, thick): (f64, f64),
    (from, to): (f64, f64),
    (y0, y1): (f64, f64),
) {
    let steps = 14usize;
    let sections: Vec<Vec<Point3>> = (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f64 / steps as f64;
            let (s, c) = a.sin_cos();
            let (r_out, x_in, x_out) = (r_in + thick, xc + r_in * c, xc + (r_in + thick) * c);
            let (z_in, z_out) = (zc + r_in * s, zc + r_out * s);
            vec![
                [x_in, y0, z_in],
                [x_out, y0, z_out],
                [x_out, y1, z_out],
                [x_in, y1, z_in],
            ]
        })
        .collect();
    loft_local(b, rgb, &sections, true, &[]);
}

/// Brazo de placa de `y0` a `y1` por estaciones (borde superior, borde
/// inferior), del extremo trasero al delantero.
fn plate_arm(
    b: &mut Builder,
    rgb: [u8; 3],
    (y0, y1): (f64, f64),
    stations: &[([f64; 2], [f64; 2])],
) {
    let sections: Vec<Vec<Point3>> = stations
        .iter()
        .map(|&(up, low)| {
            vec![
                [up[0], y0, up[1]],
                [up[0], y1, up[1]],
                [low[0], y1, low[1]],
                [low[0], y0, low[1]],
            ]
        })
        .collect();
    loft_local(b, rgb, &sections, true, &[]);
}

/// Cilindro vertical de `sides` lados, de radio `r`, con la tapa superior
/// inclinada (el punto más alto, `top`, hacia la cola): tubo de escape.
fn slanted_stack(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, yc): (f64, f64),
    r: f64,
    (bottom, top, drop): (f64, f64, f64),
    sides: usize,
) {
    let ring = |slant: bool| -> Vec<Point3> {
        (0..sides)
            .map(|i| {
                let a = TAU * i as f64 / sides as f64;
                let (s, c) = a.sin_cos();
                let z = if slant {
                    top - drop * 0.5 * (1.0 - c)
                } else {
                    bottom
                };
                [xc + r * c, yc + r * s, z]
            })
            .collect()
    };
    loft_local(b, rgb, &[ring(false), ring(true)], true, &[]);
}

/// Rueda de cargador de 40 lados entre `y_in` (hacia la máquina) y `y_out`:
/// banda de rodado plana con los hombros vivos a radio `r` (el contorno del
/// neumático se dibuja redondo en toda vista), flancos abultados, llanta
/// amarilla de tambor con su pestaña y cubo gris saliente.
fn loader_wheel(
    b: &mut Builder,
    (tyre, rim, hub): ([u8; 3], [u8; 3], [u8; 3]),
    xc: f64,
    (y_in, y_out): (f64, f64),
    r: f64,
) {
    let segs = 40usize;
    let sign = if y_out >= y_in { 1.0 } else { -1.0 };
    let w = (y_out - y_in).abs();
    let at = |t: f64| y_in + sign * w * t;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..segs)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / segs as f64).sin_cos();
                [xc + rad * c, y, r + rad * s]
            })
            .collect()
    };
    // Las caras miran hacia fuera del centro de la rueda (`loft_rings`): así
    // también los flancos, que vuelven hacia el eje.
    // Llanta de 25 pulgadas: el talón a 0,42 del radio exterior.
    let rubber = [
        ring(at(0.06), 0.42 * r),
        ring(at(0.0), 0.80 * r),
        ring(at(0.07), r),
        ring(at(0.93), r),
        ring(at(1.0), 0.80 * r),
        ring(at(0.96), 0.44 * r),
    ];
    loft_rings(b, tyre, &rubber, false);
    // Tambor de la llanta con la cara exterior a ras del talón, pestaña y cubo.
    let face = at(0.955);
    loft_rings(
        b,
        rim,
        &[ring(at(0.10), 0.45 * r), ring(face, 0.45 * r)],
        true,
    );
    loft_rings(
        b,
        rim,
        &[
            ring(face - sign * 0.004, 0.49 * r),
            ring(face + sign * 0.012, 0.45 * r),
        ],
        false,
    );
    loft_rings(
        b,
        hub,
        &[
            ring(face - sign * 0.02, 0.24 * r),
            ring(face + sign * 0.035, 0.21 * r),
        ],
        true,
    );
}

fn build_cat_950gc(b: &mut Builder, c: &Ctx, col: EarthColors) {
    let hw = c.half(); // 1,4635 m: cucharón de 2,927 m
    let (l, h) = (c.l, c.h); // 8,238 m y 3,596 m (tubo de escape)
    let x_front = c.unit.steer_axle.as_ref().map_or(2.937, |a| a.position);
    let x_rear = c.unit.rear_axle.position; // 6,237 m
    let r_tyre = c.wheels.first().map_or(0.8075, |w| w.radius); // 23,5-25: Ø 1,615 m

    // 1. Cuatro neumáticos 23,5-25 L3 en sus huellas de la planta, con llanta
    // amarilla y cubo gris; cada par, con el bastidor de su eje.
    for w in &c.wheels {
        let (y_in, y_out) = if w.left + w.right > 0.0 {
            (w.left, w.right)
        } else {
            (w.right, w.left)
        };
        b.on(c.half_at(w.x));
        loader_wheel(
            b,
            (col.trim, col.paint, col.steel),
            w.x,
            (y_in, y_out),
            w.radius,
        );
    }
    b.on(Half::Front);

    // 2. Cucharón de uso general de 3,10 m³ con cuchilla empernada, apoyado en
    // el suelo: dos placas laterales y la envolvente curva (piso, fondo y
    // reborde antiderrame) entre ellas.
    let side_plate = [
        [0.000, 0.000],
        [0.070, 0.600],
        [0.520, 1.040],
        [0.980, 1.400],
        [1.300, 1.430],
        [1.470, 1.150],
        [1.530, 0.660],
        [1.460, 0.300],
        [1.250, 0.075],
        [0.930, 0.000],
    ];
    let t_side = 0.035;
    for (ya, yb) in [(hw - t_side, hw), (-hw, -hw + t_side)] {
        extrude_xz_convex(b, col.paint, ya, yb, &side_plate);
    }
    let wrapper = [
        [0.000, 0.000],
        [0.500, 0.000],
        [0.920, 0.012],
        [1.230, 0.090],
        [1.430, 0.310],
        [1.500, 0.660],
        [1.445, 1.130],
        [1.285, 1.395],
        [0.990, 1.370],
    ];
    curved_plate_y(
        b,
        col.paint,
        (-hw + t_side, hw - t_side),
        &wrapper,
        0.05,
        [0.75, 0.70],
        0.12,
    );
    // Orejas de los pasadores de los brazos (abajo) y de la biela (arriba).
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.54, 0.76)
        } else {
            (-0.76, -0.54)
        };
        extrude_xz_convex(
            b,
            col.paint,
            ya,
            yb,
            &[[1.40, 0.16], [1.64, 0.22], [1.66, 0.48], [1.45, 0.58]],
        );
    }
    for side in [-1.0_f64, 1.0] {
        let (p0, p1) = ([1.60, side * 0.50, 0.36], [1.60, side * 0.80, 0.36]);
        hydraulic_link(b, col.paint, p0, p1, 0.075, 14);
    }
    extrude_xz_convex(
        b,
        col.paint,
        -0.13,
        0.13,
        &[[1.47, 1.00], [1.58, 1.03], [1.56, 1.25], [1.39, 1.30]],
    );

    // 3. Cinemática en Z: brazos de levante de placa curva sobre las ruedas,
    // tubo transversal, palanca central, cilindro de volteo sobre la torre,
    // biela al cucharón y cilindros de levante bajo los brazos.
    let arm = [
        ([3.66, 2.30], [3.66, 1.92]),
        ([3.20, 2.29], [3.20, 1.93]),
        ([2.80, 2.23], [2.80, 1.88]),
        ([2.45, 2.12], [2.47, 1.78]),
        ([2.18, 1.96], [2.27, 1.60]),
        ([1.98, 1.66], [2.10, 1.32]),
        ([1.80, 1.26], [1.95, 0.96]),
        ([1.66, 0.82], [1.82, 0.58]),
        ([1.56, 0.46], [1.72, 0.28]),
    ];
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.58, 0.72)
        } else {
            (-0.72, -0.58)
        };
        plate_arm(b, col.paint, (ya, yb), &arm);
        // Cilindro de levante: base en el bastidor y vástago al brazo.
        let y = side * 0.55;
        hydraulic_link(b, col.trim, [3.30, y, 1.02], [2.80, y, 1.46], 0.08, 12);
        hydraulic_link(b, col.chrome, [2.82, y, 1.45], [2.50, y, 1.78], 0.045, 10);
    }
    // Pasadores de la torre y de la base de los cilindros de levante.
    hydraulic_link(
        b,
        col.paint,
        [3.56, -0.74, 2.12],
        [3.56, 0.74, 2.12],
        0.11,
        14,
    );
    hydraulic_link(
        b,
        col.paint,
        [3.30, -0.64, 1.02],
        [3.30, 0.64, 1.02],
        0.09,
        12,
    );
    // Tubo transversal y palanca de volteo.
    hydraulic_link(
        b,
        col.paint,
        [2.22, -0.72, 1.80],
        [2.22, 0.72, 1.80],
        0.09,
        14,
    );
    extrude_xz_convex(
        b,
        col.paint,
        -0.07,
        0.07,
        &[[2.10, 1.42], [2.24, 1.40], [2.42, 2.36], [2.26, 2.42]],
    );
    hydraulic_link(b, col.trim, [3.60, 0.0, 2.24], [2.92, 0.0, 2.30], 0.09, 14);
    hydraulic_link(
        b,
        col.chrome,
        [2.94, 0.0, 2.30],
        [2.32, 0.0, 2.36],
        0.05,
        12,
    );
    hydraulic_link(b, col.paint, [2.16, 0.0, 1.50], [1.50, 0.0, 1.22], 0.06, 12);

    // 4. Bastidor delantero: largueros, torre de los brazos con sus focos,
    // eje y guardabarros sobre las ruedas delanteras.
    b.cuboid(col.paint, [2.25, 4.40], [-0.40, 0.40], [0.48, 1.30]);
    extrude_xz_convex(
        b,
        col.paint,
        -0.40,
        0.40,
        &[
            [3.15, 1.30],
            [3.95, 1.30],
            [3.95, 2.18],
            [3.80, 2.36],
            [3.42, 2.36],
            [3.15, 2.06],
        ],
    );
    hydraulic_link(
        b,
        col.paint,
        [x_front, -0.86, r_tyre],
        [x_front, 0.86, r_tyre],
        0.17,
        16,
    );
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.20, 0.34)
        } else {
            (-0.34, -0.20)
        };
        b.cuboid(col.trim, [3.38, 3.52], [ya, yb], [2.36, 2.50]);
        b.cuboid(
            col.headlamp,
            [3.37, 3.38],
            [ya + 0.02, yb - 0.02],
            [2.38, 2.48],
        );
        let (ya, yb) = if side > 0.0 {
            (0.80, 1.42)
        } else {
            (-1.42, -0.80)
        };
        arc_fender(
            b,
            col.paint,
            (x_front, r_tyre),
            (r_tyre + 0.09, 0.045),
            (50f64.to_radians(), 160f64.to_radians()),
            (ya, yb),
        );
        let (ya, yb) = if side > 0.0 {
            (0.40, 0.82)
        } else {
            (-0.82, -0.40)
        };
        b.cuboid(col.paint, [3.40, 3.55], [ya, yb], [1.30, 1.50]);
    }

    // 5. Articulación central (x = 4,587 m), del bastidor delantero, con sus
    // cilindros de dirección entre ambos bastidores, y bastidor trasero con
    // el eje, la plataforma de la cabina y su escala. Desde aquí, todo va con
    // el bastidor trasero: la cabina, el capó y el contrapeso.
    let x_joint = x_front + 1.650;
    b.cuboid(
        col.trim,
        [x_joint - 0.20, x_joint + 0.21],
        [-0.30, 0.30],
        [0.46, 1.30],
    );
    for side in [-1.0_f64, 1.0] {
        // El cuerpo (0,65 m) gira en su perno del bastidor delantero y el
        // vástago (0,57 m, 0,30 m de ellos dentro del cuerpo, donde no se
        // ve) en el del trasero, uno dentro del otro. A ±38° entre los pernos
        // hay de 0,577 a 1,163 m: el vástago nunca sale por detrás del cuerpo
        // y siempre entra en él más de 5 cm.
        let y = side * 0.45;
        let (front_pin, rear_pin) = ([4.10, y, 0.95], [5.02, y, 0.95]);
        b.pinned(front_pin, Half::Front, rear_pin);
        hydraulic_link(b, col.trim, front_pin, [4.75, y, 0.95], 0.055, 10);
        b.pinned(rear_pin, Half::Rear, front_pin);
        hydraulic_link(b, col.chrome, [4.45, y, 0.95], rear_pin, 0.032, 8);
    }
    b.on(Half::Rear);
    b.cuboid(col.paint, [4.78, 7.10], [-0.52, 0.52], [0.48, 1.30]);
    hydraulic_link(
        b,
        col.paint,
        [x_rear, -0.86, r_tyre],
        [x_rear, 0.86, r_tyre],
        0.17,
        16,
    );
    b.cuboid(col.paint, [4.80, 5.40], [-0.52, 0.52], [1.30, 1.52]);
    b.cuboid(col.paint, [4.12, 5.40], [-1.10, 1.10], [1.52, 1.72]);
    // Escalas de acceso a ambos costados, bajo la plataforma.
    for side in [-1.0_f64, 1.0] {
        let span = |a: f64, b: f64| if side > 0.0 { [a, b] } else { [-b, -a] };
        for xs in [[4.96, 5.00], [5.25, 5.29]] {
            b.cuboid(col.paint, xs, span(1.02, 1.08), [0.50, 1.62]);
        }
        for z in [0.60, 0.86, 1.12, 1.38] {
            b.cuboid(col.trim, [4.97, 5.28], span(0.98, 1.10), [z, z + 0.035]);
        }
    }

    // 6. Cabina ROPS: estructura gris oscura con vidrios claros, techo amarillo,
    // focos de trabajo, espejos, baliza y pasamanos.
    let cab = [
        [4.15, 1.72],
        [5.85, 1.72],
        [5.85, 3.38],
        [4.56, 3.38],
        [4.15, 1.98],
    ];
    extrude_xz_convex(b, col.trim, -0.80, 0.80, &cab);
    let inside_cab: Point3 = [5.0, 0.0, 2.6];
    // Parabrisas en el plano inclinado del frente, 6 mm por fuera.
    let (fa, fb) = ([4.15, 1.98], [4.56, 3.38]);
    let along = |z: f64| -> [f64; 2] {
        let t = (z - fa[1]) / (fb[1] - fa[1]);
        let (nx, nz) = (-(fb[1] - fa[1]), fb[0] - fa[0]);
        let len = nx.hypot(nz);
        [
            fa[0] + t * (fb[0] - fa[0]) + 0.006 * nx / len,
            z + 0.006 * nz / len,
        ]
    };
    let (lo, hi) = (along(2.04), along(3.31));
    b.convex_face(
        col.glass,
        [
            [lo[0], -0.72, lo[1]],
            [lo[0], 0.72, lo[1]],
            [hi[0], 0.72, hi[1]],
            [hi[0], -0.72, hi[1]],
        ],
        inside_cab,
    );
    for side in [-1.0_f64, 1.0] {
        let y = side * 0.806;
        b.convex_face(
            col.glass,
            [
                [4.300, y, 2.22],
                [5.260, y, 2.22],
                [5.260, y, 3.30],
                [4.617, y, 3.30],
            ],
            inside_cab,
        );
        b.convex_face(
            col.glass,
            [
                [5.34, y, 1.98],
                [5.77, y, 1.98],
                [5.77, y, 3.30],
                [5.34, y, 3.30],
            ],
            inside_cab,
        );
        // Espejos retrovisores en brazos desde los pilares delanteros.
        hydraulic_link(
            b,
            col.trim,
            [4.48, side * 0.79, 2.95],
            [4.48, side * 1.00, 2.95],
            0.018,
            8,
        );
        let (ya, yb) = if side > 0.0 {
            (0.98, 1.10)
        } else {
            (-1.10, -0.98)
        };
        b.cuboid(col.trim, [4.44, 4.52], [ya, yb], [2.62, 2.94]);
        // Focos de trabajo bajo el alero delantero del techo.
        let (ya, yb) = if side > 0.0 {
            (0.56, 0.72)
        } else {
            (-0.72, -0.56)
        };
        b.cuboid(col.headlamp, [4.46, 4.50], [ya, yb], [3.30, 3.38]);
    }
    b.convex_face(
        col.glass,
        [
            [5.856, -0.70, 2.30],
            [5.856, 0.70, 2.30],
            [5.856, 0.70, 3.30],
            [5.856, -0.70, 3.30],
        ],
        inside_cab,
    );
    b.cuboid(col.paint, [4.45, 5.93], [-0.86, 0.86], [3.38, 3.458]);
    b.cylinder_z(col.livery, (5.55, 0.40), [3.458, 3.555], 0.07, 12);
    // Pasamanos vertical junto a la puerta izquierda.
    hydraulic_link(b, col.trim, [5.91, 0.84, 1.75], [5.91, 0.84, 3.05], 0.02, 8);
    for z in [1.95, 2.90] {
        hydraulic_link(b, col.trim, [5.84, 0.84, z], [5.91, 0.84, z], 0.015, 6);
    }

    // 7. Capó trasero de hombros redondeados, bajando hacia la parrilla negra
    // de la cola, con rejillas laterales, tubo de escape, prefiltro de aire y
    // pasamanos.
    let (z_bottom, cab_rear) = (1.23, 5.86);
    let hood_ring = |x: f64, half: f64, top: f64| -> Vec<Point3> {
        vec![
            [x, -half, z_bottom],
            [x, half, z_bottom],
            [x, half, top - 0.16],
            [x, half - 0.04, top - 0.05],
            [x, half - 0.12, top],
            [x, -(half - 0.12), top],
            [x, -(half - 0.04), top - 0.05],
            [x, -half, top - 0.16],
        ]
    };
    let hood: Vec<Vec<Point3>> = [
        (cab_rear, 0.94, 2.568),
        (6.40, 0.94, 2.555),
        (7.00, 0.94, 2.530),
        (7.55, 0.94, 2.495),
        (7.85, 0.94, 2.455),
        (7.98, 0.925, 2.395),
        (8.05, 0.90, 2.300),
    ]
    .iter()
    .map(|&(x, half, top)| hood_ring(x, half, top))
    .collect();
    loft_local(b, col.paint, &hood, true, &[3, 6]);
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.94, 0.946)
        } else {
            (-0.946, -0.94)
        };
        b.cuboid(col.trim, [6.95, 7.42], [ya, yb], [1.48, 2.24]);
    }
    b.cuboid(col.trim, [8.05, 8.065], [-0.80, 0.80], [1.36, 2.18]);
    for k in 0..6 {
        let z = 1.46 + 0.12 * k as f64;
        b.cuboid(col.trim, [8.065, 8.085], [-0.74, 0.74], [z, z + 0.025]);
    }
    // Tubo de escape a la derecha, con su brida, y prefiltro a la izquierda.
    b.cylinder_z(col.trim, (6.67, -0.42), [2.50, 2.60], 0.11, 14);
    slanted_stack(b, col.trim, (6.67, -0.42), 0.075, (2.55, h, 0.06), 16);
    let precleaner: Vec<Vec<Point3>> = [(2.50, 0.12), (2.84, 0.12), (2.90, 0.105), (2.95, 0.06)]
        .iter()
        .map(|&(z, r)| {
            (0..14)
                .map(|i| {
                    let a = TAU * i as f64 / 14.0;
                    [6.05 + r * a.cos(), 0.42 + r * a.sin(), z]
                })
                .collect()
        })
        .collect();
    loft_local(b, col.trim, &precleaner, true, &[]);
    for side in [-1.0_f64, 1.0] {
        let y = side * 0.84;
        for x in [5.95, 6.30] {
            hydraulic_link(b, col.trim, [x, y, 2.50], [x, y, 3.02], 0.022, 8);
        }
        hydraulic_link(b, col.trim, [5.95, y, 3.02], [6.30, y, 3.02], 0.022, 8);
    }

    // 8. Guardabarros traseros en arco junto al capó.
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.935, 1.42)
        } else {
            (-1.42, -0.935)
        };
        arc_fender(
            b,
            col.paint,
            (x_rear, r_tyre),
            (r_tyre + 0.12, 0.05),
            (30f64.to_radians(), 165f64.to_radians()),
            (ya, yb),
        );
    }

    // 9. Contrapeso de la cola (2,131 m de ancho) con pilotos y enganche.
    extrude_xz_convex(
        b,
        col.paint,
        -1.066,
        1.066,
        &[
            [7.05, 0.72],
            [8.08, 0.72],
            [l - 0.013, 0.86],
            [l - 0.013, 1.225],
            [7.05, 1.225],
        ],
    );
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.86, 1.02)
        } else {
            (-1.02, -0.86)
        };
        b.cuboid(col.taillamp, [l - 0.038, l], [ya, yb], [1.08, 1.20]);
    }
    b.cuboid(col.trim, [l - 0.038, l], [-0.14, 0.14], [0.86, 1.00]);
}

// ============================================================================
// 12. CATERPILLAR 745 · Camión articulado 6×6 ADT (11,432 × 3,801 × 3,762 m)
// ============================================================================
/// Caterpillar 745 según la vista lateral de la ficha AEXQ3096-03:
/// bastidor delantero con capó inclinado, frente con parrilla negra y faros,
/// guardabarros sobre el eje delantero, cabina sobre él con espejos en brazos
/// y módulo de enfriamiento detrás; unión a `joint` m del eje delantero;
/// bastidor trasero con tándem de vigas oscilantes, cilindros de volteo y
/// tolva abierta con visera delantera y cola elevada. Medidas en m desde el
/// frente (x), el eje de la máquina (y) y el suelo (z).
fn build_cat_745(b: &mut Builder, c: &Ctx, col: EarthColors) {
    let l = c.l; // 11,432 m
    let hw = c.half(); // 1,9005 m: espejos
    let h = c.h; // 3,762 m: techo de la cabina
    let r_tyre = 0.9375; // 29.5R25 (Ø 1,875 m)
    let front = c.unit.steer_axle.as_ref();
    let x_front = front.map_or(3.418, |a| a.position);
    let (track, tyre) = front.map_or((2.687, 0.813), |a| (a.track, a.tyre_width));
    let (y_in, y_out) = ((track - tyre) * 0.5, (track + tyre) * 0.5);
    let x_bogie = c.unit.rear_axle.position; // centro del tándem, 8,991 m
    let (x_mid, x_rear) = (x_bogie - 0.983, x_bogie + 0.983);
    let x_joint = x_front
        + match c.unit.rear_steering {
            Some(RearSteering::ArticulatedSymmetric { joint: Some(j) }) => j,
            _ => 1.40,
        };
    let dark = col.livery;

    // 1. Seis neumáticos 29.5R25 de llanta amarilla con cubo planetario, y
    //    los tubos de sus ejes, con el bastidor de cada eje.
    for xc in [x_front, x_mid, x_rear] {
        b.on(c.half_at(xc));
        for side in [-1.0_f64, 1.0] {
            earthmover_wheel(
                b,
                col.trim,
                col.paint,
                col.steel,
                xc,
                side * y_in,
                side * y_out,
                r_tyre,
            );
        }
        hydraulic_link(
            b,
            col.trim,
            [xc, -y_in, r_tyre],
            [xc, y_in, r_tyre],
            0.20,
            12,
        );
    }
    b.on(Half::Front);

    // 2. Parachoques de ancho completo, frente inclinado, parrilla y faros.
    b.cuboid(col.paint, [0.025, 0.34], [-1.60, 1.60], [0.98, 1.42]);
    b.cuboid(col.trim, [0.06, 0.30], [-0.55, 0.55], [0.86, 0.98]);
    // Placa de remolque: lo más adelantado de la máquina (x = 0).
    b.cuboid(col.trim, [0.0, 0.06], [-0.16, 0.16], [1.05, 1.30]);
    extrude_xz_convex(
        b,
        col.paint,
        -1.28,
        1.28,
        &[[0.12, 1.42], [0.34, 1.42], [0.34, 2.50], [0.30, 2.50]],
    );
    // La cara frontal sube de x = 0,12 m (z = 1,42 m) a 0,30 m (z = 2,50 m).
    let face_x = |z: f64| 0.12 + (z - 1.42) * (0.18 / 1.08);
    let on_face = |z0: f64, z1: f64, proud: f64, depth: f64| -> [[f64; 2]; 4] {
        [
            [face_x(z0) - proud, z0],
            [face_x(z0) + depth, z0],
            [face_x(z1) + depth, z1],
            [face_x(z1) - proud, z1],
        ]
    };
    // Parrilla negra, algo por delante de la cara.
    extrude_xz_convex(b, dark, -0.64, 0.64, &on_face(1.52, 2.36, 0.03, 0.08));
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.82, 1.22)
        } else {
            (-1.22, -0.82)
        };
        // Faro en su caja negra y rejilla perforada bajo él.
        extrude_xz_convex(b, dark, ya, yb, &on_face(2.02, 2.32, 0.02, 0.08));
        extrude_xz_convex(
            b,
            col.headlamp,
            ya + 0.05,
            yb - 0.05,
            &on_face(2.08, 2.26, 0.035, 0.0),
        );
        extrude_xz_convex(b, dark, ya, yb, &on_face(1.58, 1.90, 0.02, 0.08));
    }

    // 3. Capó inclinado desde la nariz (z = 2,50 m) hasta la cabina (2,98 m).
    let hood = |x: f64, top: f64, half: f64| -> Vec<Point3> {
        vec![
            [x, -half, 1.42],
            [x, half, 1.42],
            [x, half, top - 0.30],
            [x, half - 0.22, top],
            [x, -half + 0.22, top],
            [x, -half, top - 0.30],
        ]
    };
    loft_rings(
        b,
        col.paint,
        &[
            hood(0.30, 2.50, 1.30),
            hood(1.10, 2.74, 1.32),
            hood(2.06, 2.98, 1.34),
        ],
        true,
    );
    // Banda negra sobre la nariz.
    extrude_xz_convex(
        b,
        dark,
        -0.95,
        0.95,
        &[[0.29, 2.40], [0.50, 2.46], [0.50, 2.53], [0.30, 2.51]],
    );

    // 4. Costados del bastidor delantero y guardabarros sobre el eje.
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (1.25, 1.685)
        } else {
            (-1.685, -1.25)
        };
        // Costado del motor con la línea que sube hacia la cabina.
        extrude_xz_convex(
            b,
            col.paint,
            ya,
            yb,
            &[[0.36, 1.00], [2.36, 1.00], [2.36, 2.04], [0.36, 1.48]],
        );
        let (fa, fb) = if side > 0.0 {
            (0.92, 1.685)
        } else {
            (-1.685, -0.92)
        };
        curved_fender(
            b,
            col.paint,
            x_front,
            r_tyre + 0.09,
            0.10,
            fa,
            fb,
            0.32,
            2.80,
            l,
            r_tyre,
        );
        // Faldón negro tras la rueda delantera.
        let (ma, mb) = if side > 0.0 {
            (1.00, 1.665)
        } else {
            (-1.665, -1.00)
        };
        b.cuboid(
            dark,
            [x_front + 1.00, x_front + 1.05],
            [ma, mb],
            [0.62, 1.30],
        );
    }

    // 5. Cabina sobre el eje delantero: zócalo negro, pilares, vidrios y techo.
    let (cx0, cx1, cw) = (2.02, 3.82, 0.95);
    b.cuboid(col.paint, [2.06, cx1], [-0.92, 0.92], [1.40, 2.15]);
    b.cuboid(dark, [cx0, cx1], [-cw, cw], [2.15, 2.64]);
    b.cuboid(
        col.paint,
        [cx0 - 0.04, cx1 + 0.04],
        [-1.00, 1.00],
        [3.62, h],
    );
    let inside_cab = [(cx0 + cx1) * 0.5, 0.0, 3.10];
    for side in [-1.0_f64, 1.0] {
        let (yp0, yp1) = if side > 0.0 {
            (cw - 0.10, cw)
        } else {
            (-cw, -cw + 0.10)
        };
        for (x0, x1) in [(cx0, cx0 + 0.10), (3.00, 3.08), (cx1 - 0.10, cx1)] {
            b.cuboid(dark, [x0, x1], [yp0, yp1], [2.64, 3.62]);
        }
        // Vidrios laterales, algo hundidos respecto de los pilares.
        let yg = side * (cw - 0.012);
        for (x0, x1) in [(cx0 + 0.10, 3.00), (3.08, cx1 - 0.10)] {
            b.convex_face(
                col.glass,
                [
                    [x0, yg, 2.64],
                    [x1, yg, 2.64],
                    [x1, yg, 3.62],
                    [x0, yg, 3.62],
                ],
                inside_cab,
            );
        }
        // Brazo y espejo: llegan al ancho total (3,801 m).
        hydraulic_link(
            b,
            col.trim,
            [cx0 + 0.05, side * (cw - 0.02), 3.46],
            [1.80, side * (hw - 0.14), 3.46],
            0.025,
            8,
        );
        let (ym0, ym1) = if side > 0.0 {
            (hw - 0.16, hw)
        } else {
            (-hw, -hw + 0.16)
        };
        b.cuboid(dark, [1.72, 1.86], [ym0, ym1], [3.02, 3.52]);
    }
    b.convex_face(
        col.glass,
        [
            [cx0 + 0.012, -cw + 0.10, 2.64],
            [cx0 + 0.012, cw - 0.10, 2.64],
            [cx0 + 0.012, cw - 0.10, 3.54],
            [cx0 + 0.012, -cw + 0.10, 3.54],
        ],
        inside_cab,
    );
    b.cuboid(dark, [cx0, cx0 + 0.10], [-cw, cw], [3.54, 3.62]);
    b.convex_face(
        col.glass,
        [
            [cx1 - 0.012, -cw + 0.10, 2.64],
            [cx1 - 0.012, cw - 0.10, 2.64],
            [cx1 - 0.012, cw - 0.10, 3.62],
            [cx1 - 0.012, -cw + 0.10, 3.62],
        ],
        inside_cab,
    );
    // Barandas negras sobre el capó, delante de la cabina.
    for side in [-1.0_f64, 1.0] {
        let y = side * 1.18;
        for x in [1.24, 1.98] {
            hydraulic_link(b, col.trim, [x, y, 2.70], [x, y, 3.24], 0.022, 8);
        }
        hydraulic_link(b, col.trim, [1.24, y, 3.22], [1.98, y, 3.22], 0.022, 8);
    }

    // 6. Módulo de enfriamiento tras la cabina y escape.
    b.cuboid(col.paint, [cx1, 4.70], [-0.98, 0.98], [1.50, 3.06]);
    for side in [-1.0_f64, 1.0] {
        let (yg0, yg1) = if side > 0.0 {
            (0.98, 0.995)
        } else {
            (-0.995, -0.98)
        };
        b.cuboid(dark, [3.96, 4.58], [yg0, yg1], [2.12, 2.94]);
    }
    hydraulic_link(
        b,
        col.trim,
        [4.46, -0.58, 3.06],
        [4.46, -0.58, 3.40],
        0.08,
        12,
    );

    // 7. Bastidores: largueros delanteros y unión, del bastidor delantero; tubo
    //    oscilante, bastidor trasero, vigas del tándem y cilindros de volteo,
    //    del trasero, que lleva también la tolva.
    b.cuboid(
        col.trim,
        [0.40, x_joint - 0.12],
        [-0.46, 0.46],
        [0.86, 1.42],
    );
    b.cuboid(
        dark,
        [x_joint - 0.16, x_joint + 0.16],
        [-0.42, 0.42],
        [0.78, 1.62],
    );
    b.on(Half::Rear);
    hydraulic_link(
        b,
        col.steel,
        [x_joint + 0.16, 0.0, 1.08],
        [x_joint + 1.05, 0.0, 1.08],
        0.24,
        16,
    );
    for side in [-1.0_f64, 1.0] {
        let (yr0, yr1) = if side > 0.0 {
            (0.42, 0.70)
        } else {
            (-0.70, -0.42)
        };
        profiled_beam(
            b,
            col.paint,
            yr0,
            yr1,
            &[
                [x_joint + 0.70, 0.92, 1.48],
                [x_mid - 0.40, 1.14, 1.78],
                [10.95, 1.20, 1.78],
            ],
        );
        let (yb0, yb1) = if side > 0.0 {
            (0.74, 0.90)
        } else {
            (-0.90, -0.74)
        };
        b.cuboid(
            col.paint,
            [x_mid - 0.34, x_rear + 0.34],
            [yb0, yb1],
            [0.66, 1.12],
        );
        let yc = side * 1.06;
        hydraulic_link(
            b,
            col.trim,
            [x_joint + 0.78, yc, 1.30],
            [6.60, yc, 1.62],
            0.10,
            12,
        );
        hydraulic_link(b, col.chrome, [6.60, yc, 1.62], [7.30, yc, 1.84], 0.058, 12);
        let yt = side * 0.78;
        b.cuboid(
            col.taillamp,
            [10.95, 11.01],
            [yt - 0.11, yt + 0.11],
            [1.42, 1.58],
        );
    }

    // 8. Tolva abierta: costados, frente inclinado con visera, piso y cola.
    let half_body = 1.711; // ancho de tolva 3,422 m
    let wall = 0.09;
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (half_body - wall, half_body)
        } else {
            (-half_body, -half_body + wall)
        };
        extrude_xz_convex(
            b,
            col.paint,
            ya,
            yb,
            &[
                [5.95, 1.90],
                [10.60, 1.88],
                [l, 2.40],
                [l, 3.04],
                [11.30, 3.20],
                [5.52, 3.26],
            ],
        );
        // Borde superior reforzado, repisa inferior y pliegue diagonal.
        let (yr0, yr1) = if side > 0.0 {
            (half_body, half_body + 0.035)
        } else {
            (-half_body - 0.035, -half_body)
        };
        profiled_beam(
            b,
            col.paint,
            yr0,
            yr1,
            &[[5.56, 3.12, 3.26], [11.28, 3.06, 3.20]],
        );
        profiled_beam(
            b,
            col.paint,
            yr0,
            yr1,
            &[[6.00, 1.90, 2.04], [10.55, 1.88, 2.02]],
        );
        profiled_beam(
            b,
            col.paint,
            yr0,
            yr1,
            &[[8.10, 2.36, 2.44], [10.98, 2.70, 2.78]],
        );
        // Placa «745» con su flecha roja.
        let (yd0, yd1) = if side > 0.0 {
            (half_body, half_body + 0.012)
        } else {
            (-half_body - 0.012, -half_body)
        };
        b.cuboid(dark, [6.00, 6.66], [yd0, yd1], [2.84, 3.04]);
        extrude_xz_convex(
            b,
            col.taillamp,
            yd0,
            yd1,
            &[[6.66, 2.84], [6.74, 2.94], [6.66, 3.04]],
        );
    }
    let inner = half_body - wall;
    extrude_xz_convex(
        b,
        col.paint,
        -inner,
        inner,
        &[[5.95, 1.90], [6.06, 1.90], [5.63, 3.26], [5.52, 3.26]],
    );
    extrude_xz_convex(
        b,
        col.paint,
        -inner,
        inner,
        &[[6.00, 1.88], [10.60, 1.86], [10.60, 1.96], [6.00, 1.98]],
    );
    extrude_xz_convex(
        b,
        col.paint,
        -inner,
        inner,
        &[[10.60, 1.86], [l, 2.38], [l, 2.48], [10.60, 1.96]],
    );
    // Visera: el frente de la tolva sigue hacia adelante y arriba sobre la unión.
    extrude_xz_convex(
        b,
        col.paint,
        -half_body,
        half_body,
        &[[5.46, 3.12], [5.68, 3.28], [5.12, 3.72], [4.98, 3.58]],
    );
}

// ============================================================================
// 13. CATERPILLAR 140 · Motoniveladora (10,297 × 3,658 × 3,476 m)
// ============================================================================

/// Rueda de motoniveladora de 32 lados entre `y_in` (hacia la máquina) y
/// `y_out`: la de cargador (`loader_wheel`) con menos vértices, banda de
/// rodado plana de hombros vivos, flancos abultados, llanta de tambor con su
/// pestaña y cubo; el tambor se tapa a ambos lados (por dentro se ve a
/// través del talón) y el cubo solo por fuera.
fn grader_wheel(
    b: &mut Builder,
    (tyre, rim): ([u8; 3], [u8; 3]),
    xc: f64,
    (y_in, y_out): (f64, f64),
    r: f64,
) {
    let segs = 32usize;
    let sign = if y_out >= y_in { 1.0 } else { -1.0 };
    let w = (y_out - y_in).abs();
    let at = |t: f64| y_in + sign * w * t;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..segs)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / segs as f64).sin_cos();
                [xc + rad * c, y, r + rad * s]
            })
            .collect()
    };
    let rubber = [
        ring(at(0.06), 0.42 * r),
        ring(at(0.0), 0.80 * r),
        ring(at(0.07), r),
        ring(at(0.93), r),
        ring(at(1.0), 0.80 * r),
        ring(at(0.96), 0.44 * r),
    ];
    loft_rings(b, tyre, &rubber, false);
    let centre: Point3 = [xc, at(0.5), r];
    let mut cap = |y: f64, rad: f64| {
        let mut pts = ring(y, rad);
        if super::facing(&pts, centre) < 0.0 {
            pts.reverse();
        }
        b.polygon(rim, &pts, 3);
    };
    let face = at(0.955);
    let hub = face + sign * 0.035;
    cap(at(0.10), 0.45 * r);
    cap(face, 0.45 * r);
    cap(hub, 0.21 * r);
    loft_rings(
        b,
        rim,
        &[ring(at(0.10), 0.45 * r), ring(face, 0.45 * r)],
        false,
    );
    loft_rings(
        b,
        rim,
        &[
            ring(face - sign * 0.004, 0.49 * r),
            ring(face + sign * 0.012, 0.45 * r),
        ],
        false,
    );
    loft_rings(
        b,
        rim,
        &[ring(face - sign * 0.02, 0.24 * r), ring(hub, 0.21 * r)],
        false,
    );
}

/// Sección de un cuerpo a lo largo de x, de `zb` a `zt` y de `±half` a lo
/// ancho, con los hombros de arriba redondeados en dos chaflanes (`ch`).
fn grader_ring(x: f64, half: f64, (zb, zt): (f64, f64), ch: f64) -> Vec<Point3> {
    vec![
        [x, -half, zb],
        [x, half, zb],
        [x, half, zt - ch],
        [x, half - 0.3 * ch, zt - 0.3 * ch],
        [x, half - ch, zt],
        [x, -(half - ch), zt],
        [x, -(half - 0.3 * ch), zt - 0.3 * ch],
        [x, -half, zt - ch],
    ]
}

/// Viga de sección rectangular (`yc ± half` a lo ancho, `depth` de alto bajo
/// el recorrido) que sigue el borde superior `path` (x, z).
fn grader_bent_beam(
    b: &mut Builder,
    rgb: [u8; 3],
    path: &[[f64; 2]],
    depth: f64,
    (yc, half): (f64, f64),
) {
    let sections: Vec<Vec<Point3>> = path
        .iter()
        .enumerate()
        .map(|(k, &[x, z])| {
            // Normal al recorrido, del lado de abajo, promediada en los codos.
            let (a, c) = (path[k.saturating_sub(1)], path[(k + 1).min(path.len() - 1)]);
            let (dx, dz) = (c[0] - a[0], c[1] - a[1]);
            let len = dx.hypot(dz).max(1e-9);
            let (nx, nz) = (dz / len, -dx / len);
            let (nx, nz) = if nz > 0.0 { (-nx, -nz) } else { (nx, nz) };
            let (bx, bz) = (x + depth * nx, z + depth * nz);
            vec![
                [x, yc - half, z],
                [x, yc + half, z],
                [bx, yc + half, bz],
                [bx, yc - half, bz],
            ]
        })
        .collect();
    loft_local(b, rgb, &sections, true, &[]);
}

/// Anillo horizontal (la tornamesa) de centro `(xc, yc)` entre los radios
/// `r_in` y `r_out` y las alturas `z0` y `z1`, con cada cara hacia fuera.
fn grader_annulus(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, yc): (f64, f64),
    (r_in, r_out): (f64, f64),
    (z0, z1): (f64, f64),
    segs: usize,
) {
    let mut pts: Vec<Point3> = Vec::with_capacity(4 * segs);
    for (rad, z) in [(r_out, z0), (r_out, z1), (r_in, z1), (r_in, z0)] {
        pts.extend((0..segs).map(|i| {
            let (s, c) = (TAU * i as f64 / segs as f64).sin_cos();
            [xc + rad * c, yc + rad * s, z]
        }));
    }
    let mut faces = Vec::with_capacity(4 * segs);
    for i in 0..segs {
        let j = (i + 1) % segs;
        let (s, c) = (TAU * (i as f64 + 0.5) / segs as f64).sin_cos();
        let n = segs;
        faces.push(oriented_quad(&pts, [i, j, n + j, n + i], [c, s, 0.0]));
        faces.push(oriented_quad(
            &pts,
            [n + i, n + j, 2 * n + j, 2 * n + i],
            [0.0, 0.0, 1.0],
        ));
        faces.push(oriented_quad(
            &pts,
            [2 * n + i, 2 * n + j, 3 * n + j, 3 * n + i],
            [-c, -s, 0.0],
        ));
        faces.push(oriented_quad(
            &pts,
            [3 * n + i, 3 * n + j, j, i],
            [0.0, 0.0, -1.0],
        ));
    }
    b.surface(rgb, &pts, faces);
}

/// Vidrio plano en el cuadrilátero `q`, 6 mm por fuera de su cara y vuelto
/// hacia fuera de `inside`.
fn grader_glass(b: &mut Builder, rgb: [u8; 3], q: [Point3; 4], inside: Point3) {
    let n = newell(&q);
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    let c = centre_of(&q);
    let toward = (c[0] - inside[0]) * n[0] + (c[1] - inside[1]) * n[1] + (c[2] - inside[2]) * n[2];
    let s = (if toward >= 0.0 { 0.006 } else { -0.006 }) / len;
    let q = q.map(|p| [p[0] + s * n[0], p[1] + s * n[1], p[2] + s * n[2]]);
    b.convex_face(rgb, q, inside);
}

/// Caterpillar 140 según la ficha AEXQ4601-00 (vista lateral acotada de la
/// p. 8 y vista trasera): placa empujadora delante de
/// las ruedas, morro amarillo, bastidor delantero negro en cuello de cisne
/// hasta la cabina, barra de tiro arqueada sobre el eje delantero, tornamesa
/// y hoja de 12 pies a escuadra con el filo a 2,564 m del eje delantero,
/// cilindros de levante sobre el bastidor, cabina negra de vidrios grandes
/// delante de la articulación, capó trasero con su parrilla negra, tándem con
/// guardabarros negros y escarificador trasero bajado hasta el largo. Con la
/// unión declarada (`RearSteering::ArticulatedFrontSteer`), el capó, el
/// tándem y el escarificador van con el bastidor trasero, y todo lo demás,
/// cabina incluida, con el delantero.
fn build_cat_140(b: &mut Builder, c: &Ctx, col: EarthColors) {
    let hw = c.half(); // 1,829 m: hoja de 12 pies (3,658 m)
    let (l, h) = (c.l, c.h); // 10,297 m y 3,476 m (altura con accesorios)
    let x_f = c.unit.steer_axle.as_ref().map_or(0.900, |a| a.position);
    let x_t = c.unit.rear_axle.position; // 7,036 m: centro del tándem
    let r = c.wheels.first().map_or(0.675, |w| w.radius); // 17,5R25
    let x_blade = x_f + 2.564; // filo de la hoja (cota 4)
    let x_hitch = x_f + 5.292; // articulación (cota 17)
    let x_frame_end = x_t + 2.099; // cola del bastidor trasero (cota 19)
    let z_cab_top = 3.454; // techo de la cabina (cota 1)
    let z_stack = 3.313; // tubo de escape (cota 10)
    let z_cyl = 3.044; // cilindros de levante (cota 9)
    let span = |s: f64, lo: f64, hi: f64| if s > 0.0 { [lo, hi] } else { [-hi, -lo] };

    // 1. Seis neumáticos 17,5R25 con llanta y cubo amarillos, eje delantero y
    // su pivote bajo la barra de tiro. Los del tándem van con el bastidor
    // trasero, aunque los delanteros empiecen por delante de la unión.
    for w in &c.wheels {
        let (y_in, y_out) = if w.left + w.right > 0.0 {
            (w.left, w.right)
        } else {
            (w.right, w.left)
        };
        b.on(if w.x > x_hitch {
            Half::Rear
        } else {
            Half::Front
        });
        grader_wheel(b, (col.trim, col.paint), w.x, (y_in, y_out), w.radius);
    }
    b.on(Half::Front);
    b.cuboid(
        col.paint,
        [x_f - 0.09, x_f + 0.09],
        [-0.86, 0.86],
        [r - 0.11, r + 0.09],
    );
    b.cuboid(
        col.paint,
        [x_f - 0.16, x_f + 0.16],
        [-0.20, 0.20],
        [r + 0.09, 1.50],
    );

    // 2. Placa empujadora delante de los neumáticos y su soporte.
    extrude_xz_convex(
        b,
        col.paint,
        -0.50,
        0.50,
        &[
            [0.0, 0.95],
            [0.16, 0.95],
            [0.16, 1.72],
            [0.035, 1.72],
            [0.0, 1.66],
        ],
    );
    b.cuboid(col.paint, [0.16, 0.36], [-0.30, 0.30], [1.00, 1.50]);

    // 3. Morro amarillo del bastidor delantero, con la barra de focos.
    let nose: Vec<Vec<Point3>> = [
        (0.16, 0.44, (1.48, 1.93), 0.12),
        (0.30, 0.50, (1.52, 2.01), 0.16),
        (0.85, 0.52, (1.62, 2.04), 0.16),
        (1.30, 0.48, (1.64, 2.06), 0.15),
        (1.70, 0.34, (1.66, 2.09), 0.10),
    ]
    .iter()
    .map(|&(x, half, z, ch)| grader_ring(x, half, z, ch))
    .collect();
    loft_local(b, col.paint, &nose, true, &[3, 6]);
    b.cuboid(col.trim, [1.14, 1.22], [-0.40, 0.40], [2.00, 2.12]);
    for s in [-1.0_f64, 1.0] {
        b.cuboid(col.trim, [1.05, 1.22], span(s, 0.26, 0.40), [2.08, 2.22]);
        b.cuboid(
            col.headlamp,
            [1.04, 1.05],
            span(s, 0.28, 0.38),
            [2.10, 2.20],
        );
    }

    // 4. Bastidor delantero negro: viga en cuello de cisne que sube hacia la
    // cabina y baja bajo ella hasta la articulación.
    extrude_profile_y(
        b,
        col.livery,
        &[
            [1.40, 1.66],
            [2.30, 1.71],
            [3.90, 1.73],
            [4.70, 1.43],
            [4.70, 2.38],
            [4.30, 2.35],
            [3.30, 2.26],
            [2.30, 2.16],
            [1.40, 2.06],
        ],
        -0.25,
        0.25,
    );
    extrude_profile_y(
        b,
        col.livery,
        &[
            [3.90, 1.73],
            [4.30, 1.36],
            [5.10, 0.78],
            [5.85, 0.48],
            [x_hitch + 0.10, 0.48],
            [x_hitch + 0.10, 1.43],
            [4.70, 1.43],
        ],
        -0.42,
        0.42,
    );
    // Cubo de la articulación entre ambos bastidores.
    b.cylinder_z(col.trim, (x_hitch, 0.0), [0.46, 1.10], 0.20, 16);

    // 5. Barra de tiro arqueada sobre el eje delantero, abierta en A hasta la
    // tornamesa de 1,530 m.
    let x_circle = x_blade - 0.16;
    grader_bent_beam(
        b,
        col.paint,
        &[
            [0.31, 1.22],
            [0.56, 1.50],
            [0.99, 1.62],
            [1.33, 1.62],
            [1.62, 1.50],
            [1.85, 1.12],
            [2.01, 1.00],
        ],
        0.15,
        (0.0, 0.14),
    );
    for s in [-1.0_f64, 1.0] {
        let arm = [
            [2.00, 0.0, 0.98],
            [x_circle - 0.40, s * 0.58, 1.00],
            [x_circle + 0.55, s * 0.60, 0.98],
        ];
        for pair in arm.windows(2) {
            let ring = |a: Point3| -> Vec<Point3> {
                vec![
                    [a[0], a[1] - 0.09, a[2] - 0.08],
                    [a[0], a[1] + 0.09, a[2] - 0.08],
                    [a[0], a[1] + 0.09, a[2] + 0.06],
                    [a[0], a[1] - 0.09, a[2] + 0.06],
                ]
            };
            loft_local(b, col.paint, &[ring(pair[0]), ring(pair[1])], true, &[]);
        }
    }
    grader_annulus(
        b,
        col.paint,
        (x_circle, 0.0),
        (0.62, 0.765),
        (0.80, 0.92),
        32,
    );

    // 6. Hoja vertedera de 12 pies a escuadra: placa curva de 0,556 m con
    // radio de 0,413 m, cuchilla gris al filo, refuerzo y brazos a la
    // tornamesa.
    let (z_edge, tall) = (0.20, 0.556);
    let sag = |z: f64| {
        let half_chord = tall * 0.5;
        let dz = z - (z_edge + half_chord);
        (0.413_f64.powi(2) - dz * dz).sqrt() - (0.413_f64.powi(2) - half_chord * half_chord).sqrt()
    };
    let level = |k: i32| z_edge + tall * f64::from(k) / 8.0;
    let mut blade: Vec<[f64; 2]> = (0..=8)
        .map(|k| [x_blade + 0.03 + sag(level(k)), level(k)])
        .collect();
    blade.extend((0..=8).rev().map(|k| [x_blade + sag(level(k)), level(k)]));
    extrude_profile_y(b, col.paint, &blade, -hw, hw);
    let edge_top = z_edge + 0.152;
    let mut cutting: Vec<[f64; 2]> = [z_edge, z_edge + 0.076, edge_top]
        .iter()
        .map(|&z| [x_blade + sag(z) + 0.004, z])
        .collect();
    cutting.extend(
        [edge_top, z_edge + 0.076, z_edge]
            .iter()
            .map(|&z| [x_blade + sag(z) - 0.012, z]),
    );
    extrude_profile_y(b, col.steel, &cutting, -hw + 0.003, hw - 0.003);
    b.cuboid(
        col.paint,
        [x_blade + 0.07, x_blade + 0.19],
        [-1.20, 1.20],
        [0.55, 0.70],
    );
    for s in [-1.0_f64, 1.0] {
        let y = span(s, 0.58, 0.70);
        extrude_xz_convex(
            b,
            col.paint,
            y[0],
            y[1],
            &[
                [x_circle - 0.10, 0.86],
                [x_circle + 0.14, 0.86],
                [x_blade + 0.20, z_edge + 0.40],
                [x_blade + 0.10, z_edge + 0.40],
            ],
        );
    }

    // 7. Cilindros de levante de la hoja: montura amarilla sobre la viga,
    // cuerpo negro desde lo alto, vástago hasta su oreja en la tornamesa y
    // cilindro de desplazamiento lateral.
    let x_cyl = x_circle - 0.20;
    b.cuboid(
        col.paint,
        [x_cyl - 0.16, x_cyl + 0.18],
        [-0.44, 0.44],
        [2.02, 2.38],
    );
    for s in [-1.0_f64, 1.0] {
        let top = [x_cyl, s * 0.52, z_cyl - 0.06];
        let mid = [x_cyl + 0.04, s * 0.60, 1.62];
        let low = [x_cyl + 0.08, s * 0.66, 1.00];
        hydraulic_link(b, col.trim, top, mid, 0.075, 12);
        b.cylinder_z(col.trim, (x_cyl, s * 0.52), [z_cyl - 0.06, z_cyl], 0.06, 12);
        hydraulic_link(b, col.chrome, mid, low, 0.038, 10);
        hydraulic_link(
            b,
            col.trim,
            [x_cyl, s * 0.44, 2.20],
            [x_cyl, s * 0.56, 2.20],
            0.09,
            12,
        );
        b.cuboid(
            col.paint,
            [x_cyl + 0.01, x_cyl + 0.15],
            span(s, 0.60, 0.72),
            [0.90, 1.04],
        );
    }
    let shift = [x_circle + 0.14, -0.40, 1.22];
    hydraulic_link(b, col.trim, [x_cyl + 0.22, 0.18, 1.76], shift, 0.055, 10);
    hydraulic_link(
        b,
        col.chrome,
        shift,
        [x_circle + 0.20, -0.62, 0.95],
        0.03,
        8,
    );

    // 8. Cabina negra delante de la articulación, con vidrios grandes, techo
    // con su equipo de aire, focos, espejos, pilotos y escala.
    let (x_cf_lo, x_cf_hi, x_cr_lo, x_cr_hi) = (4.66, 4.54, 6.10, 6.33);
    let (z_floor, z_roof) = (1.43, 3.26);
    let cab_half = 0.86;
    extrude_xz_convex(
        b,
        col.livery,
        -cab_half,
        cab_half,
        &[
            [x_cf_lo, z_floor],
            [x_cr_lo, z_floor],
            [x_cr_hi, z_roof],
            [x_cf_hi, z_roof],
        ],
    );
    let inside_cab: Point3 = [5.40, 0.0, 2.40];
    let front_at = |z: f64| x_cf_lo + (x_cf_hi - x_cf_lo) * (z - z_floor) / (z_roof - z_floor);
    let rear_at = |z: f64| x_cr_lo + (x_cr_hi - x_cr_lo) * (z - z_floor) / (z_roof - z_floor);
    // Parabrisas y luneta, en los planos inclinados del frente y de la cola.
    for (at, half, (za, zb)) in [
        (&front_at as &dyn Fn(f64) -> f64, 0.76, (1.56, 3.16)),
        (&rear_at as &dyn Fn(f64) -> f64, 0.72, (2.05, 3.14)),
    ] {
        grader_glass(
            b,
            col.glass,
            [
                [at(za), -half, za],
                [at(za), half, za],
                [at(zb), half, zb],
                [at(zb), -half, zb],
            ],
            inside_cab,
        );
    }
    for s in [-1.0_f64, 1.0] {
        // Vidrio lateral delantero (hasta el pilar B) y el de la puerta.
        let y = s * cab_half;
        for (xa, xb, za, zb) in [(4.78, 5.40, 1.56, 3.14), (5.52, 6.02, 1.56, 3.10)] {
            grader_glass(
                b,
                col.glass,
                [[xa, y, za], [xb, y, za], [xb, y, zb], [xa, y, zb]],
                inside_cab,
            );
        }
        // Espejo en su brazo desde el pilar delantero.
        hydraulic_link(
            b,
            col.trim,
            [4.62, s * 0.84, 3.00],
            [4.50, s * 1.10, 3.00],
            0.018,
            8,
        );
        b.cuboid(col.trim, [4.44, 4.54], span(s, 1.06, 1.16), [2.62, 3.04]);
        // Foco de trabajo bajo el alero del techo.
        b.cuboid(
            col.headlamp,
            [4.44, 4.46],
            span(s, 0.50, 0.66),
            [3.20, 3.26],
        );
        // Piloto rojo en la esquina trasera del techo: la altura con accesorios.
        b.cylinder_z(col.taillamp, (6.46, s * 0.78), [z_cab_top, h], 0.045, 10);
    }
    // Techo con alero y equipo de aire acondicionado detrás.
    extrude_xz_convex(
        b,
        col.livery,
        -0.92,
        0.92,
        &[
            [4.44, z_roof],
            [6.42, z_roof],
            [6.62, z_roof + 0.08],
            [6.62, z_cab_top - 0.03],
            [6.56, z_cab_top],
            [4.50, z_cab_top],
            [4.44, z_cab_top - 0.06],
        ],
    );
    // Escala de acceso bajo la puerta izquierda y pasamanos.
    for xs in [[4.86, 4.90], [5.20, 5.24]] {
        b.cuboid(col.trim, xs, [0.42, 0.46], [0.52, 1.43]);
    }
    for z in [0.62, 0.88, 1.14] {
        b.cuboid(col.trim, [4.86, 5.24], [0.40, 0.48], [z, z + 0.035]);
    }
    hydraulic_link(b, col.trim, [6.08, 0.88, 1.70], [6.26, 0.88, 2.90], 0.02, 8);

    // 9. Bastidor trasero, capó amarillo con rejillas, pasamanos y tubo de
    // escape, y parrilla negra de la cola con sus pilotos. Desde aquí, todo
    // va con el bastidor trasero.
    b.on(Half::Rear);
    b.cuboid(
        col.paint,
        [x_hitch + 0.10, x_frame_end],
        [-0.45, 0.45],
        [0.55, 1.07],
    );
    let (x_hood, x_tail) = (6.52, x_frame_end - 0.21);
    b.cuboid(
        col.livery,
        [x_cr_lo + 0.02, x_hood],
        [-0.70, 0.70],
        [1.07, 2.55],
    );
    let hood: Vec<Vec<Point3>> = [
        (x_hood, 2.58),
        (7.10, 2.575),
        (7.60, 2.55),
        (8.10, 2.50),
        (8.55, 2.43),
        (x_tail, 2.36),
    ]
    .iter()
    .map(|&(x, top)| grader_ring(x, 0.72, (1.07, top), 0.12))
    .collect();
    loft_local(b, col.paint, &hood, true, &[3, 6]);
    for s in [-1.0_f64, 1.0] {
        // Rejillas del costado, detrás del emblema.
        let y = span(s, 0.72, 0.726);
        b.cuboid(col.trim, [8.20, 8.48], y, [1.78, 2.30]);
        b.cuboid(col.trim, [8.20, 8.48], y, [1.52, 1.66]);
        for x in [7.70, 8.28] {
            hydraulic_link(
                b,
                col.trim,
                [x, s * 0.58, 2.40],
                [x, s * 0.58, 2.66],
                0.02,
                8,
            );
        }
        hydraulic_link(
            b,
            col.trim,
            [7.70, s * 0.58, 2.66],
            [8.28, s * 0.58, 2.66],
            0.02,
            8,
        );
    }
    extrude_xz_convex(
        b,
        col.livery,
        -0.66,
        0.66,
        &[
            [x_tail, 1.07],
            [x_tail + 0.20, 1.07],
            [x_tail + 0.27, 1.20],
            [x_tail + 0.27, 2.20],
            [x_tail + 0.18, 2.33],
            [x_tail, 2.36],
        ],
    );
    let back = [x_tail + 0.27, x_tail + 0.285];
    for k in 0..5 {
        let z = 1.36 + 0.16 * f64::from(k);
        b.cuboid(col.trim, back, [-0.54, 0.54], [z, z + 0.04]);
    }
    for s in [-1.0_f64, 1.0] {
        let lamp = [back[0], back[1] + 0.005];
        b.cuboid(col.taillamp, lamp, span(s, 0.48, 0.62), [2.02, 2.16]);
    }
    b.cylinder_z(col.trim, (7.24, -0.15), [2.55, 2.62], 0.10, 14);
    slanted_stack(b, col.trim, (7.24, -0.15), 0.07, (2.56, z_stack, 0.06), 16);

    // 10. Tándem: cajas oscilantes amarillas con su pivote y guardabarros
    // negros sobre cada neumático, sujetos al capó.
    let tandem: Vec<f64> = c
        .axles()
        .iter()
        .map(|w| w.x)
        .filter(|&x| x > x_hitch)
        .collect();
    let (x_ta, x_tb) = (
        tandem.first().copied().unwrap_or(x_t - 0.749),
        tandem.last().copied().unwrap_or(x_t + 0.749),
    );
    for s in [-1.0_f64, 1.0] {
        let y = span(s, 0.60, 0.80);
        extrude_xz_convex(
            b,
            col.paint,
            y[0],
            y[1],
            &[
                [x_ta - 0.30, 0.50],
                [x_ta - 0.12, 0.38],
                [x_tb + 0.12, 0.38],
                [x_tb + 0.30, 0.50],
                [x_tb + 0.30, 0.82],
                [x_ta - 0.30, 0.82],
            ],
        );
        hydraulic_link(
            b,
            col.trim,
            [x_t, s * 0.45, 0.66],
            [x_t, s * 0.60, 0.66],
            0.12,
            14,
        );
        for x in [x_ta, x_tb] {
            hydraulic_link(b, col.trim, [x, s * 0.80, r], [x, s * 0.84, r], 0.10, 14);
            let fy = span(s, 0.80, 1.30);
            arc_fender(
                b,
                col.trim,
                (x, r),
                (r + 0.07, 0.08),
                (20f64.to_radians(), 160f64.to_radians()),
                (fy[0], fy[1]),
            );
            b.cuboid(
                col.trim,
                [x - 0.05, x + 0.05],
                span(s, 0.68, 0.82),
                [r + 0.70, r + 0.80],
            );
        }
    }

    // 11. Escarificador trasero bajado: soportes en la cola del bastidor,
    // paralelogramo, viga porta vástagos, cinco vástagos y su cilindro.
    for s in [-1.0_f64, 1.0] {
        let y = span(s, 0.42, 0.56);
        extrude_xz_convex(
            b,
            col.paint,
            y[0],
            y[1],
            &[
                [x_frame_end - 0.20, 0.50],
                [x_frame_end, 0.50],
                [x_frame_end, 1.10],
                [x_frame_end - 0.20, 1.10],
            ],
        );
        let y = span(s, 0.48, 0.56);
        for arm in [
            [
                [x_frame_end, 0.92],
                [9.86, 0.90],
                [9.86, 1.02],
                [x_frame_end, 1.06],
            ],
            [
                [x_frame_end, 0.52],
                [9.86, 0.40],
                [9.86, 0.52],
                [x_frame_end, 0.64],
            ],
        ] {
            extrude_xz_convex(b, col.paint, y[0], y[1], &arm);
        }
    }
    b.cuboid(col.paint, [9.82, 10.06], [-1.07, 1.07], [0.38, 0.70]);
    b.cuboid(col.paint, [9.86, 10.02], [-0.60, 0.60], [0.70, 1.04]);
    for k in -2..=2 {
        let y = 0.523 * f64::from(k);
        extrude_profile_y(
            b,
            col.steel,
            &[
                [9.90, 0.74],
                [10.04, 0.74],
                [10.12, 0.40],
                [l, 0.02],
                [l - 0.10, 0.02],
                [10.02, 0.36],
            ],
            y - 0.035,
            y + 0.035,
        );
    }
    hydraulic_link(
        b,
        col.trim,
        [x_frame_end - 0.05, 0.0, 1.16],
        [9.55, 0.0, 0.98],
        0.065,
        12,
    );
    hydraulic_link(
        b,
        col.chrome,
        [9.55, 0.0, 0.98],
        [9.90, 0.0, 0.86],
        0.035,
        10,
    );
}

// ============================================================================
// 14. EPIROC SCOOPTRAM ST14 · Cargador subterráneo LHD (10,825 × 2,800 × 2,550 m)
// ============================================================================

/// Triángulos por orejas de un perfil plano simple `(x, z)`, convexo o no,
/// en el mismo sentido que el perfil.
fn ear_triangles(poly: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n.saturating_sub(2));
    if n < 3 {
        return out;
    }
    let cross = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let sign = signed_area(poly).signum();
    let mut left: Vec<usize> = (0..n).collect();
    while left.len() > 3 {
        let m = left.len();
        let ear = (0..m).find(|&k| {
            let (ia, ib, ic) = (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            sign * cross(a, b, c) > 1e-12
                && !left.iter().any(|&j| {
                    let p = poly[j];
                    j != ia
                        && j != ib
                        && j != ic
                        && p != a
                        && p != b
                        && p != c
                        && sign * cross(a, b, p) >= 0.0
                        && sign * cross(b, c, p) >= 0.0
                        && sign * cross(c, a, p) >= 0.0
                })
        });
        let Some(k) = ear else { break };
        out.push([left[(k + m - 1) % m], left[k], left[(k + 1) % m]]);
        left.remove(k);
    }
    if left.len() == 3 {
        out.push([left[0], left[1], left[2]]);
    }
    out
}

/// Doble del área con signo de un perfil `(x, z)` (positiva en sentido antihorario).
fn signed_area(poly: &[[f64; 2]]) -> f64 {
    (0..poly.len())
        .map(|i| {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            p[0] * q[1] - q[0] * p[1]
        })
        .sum()
}

/// Prisma de `y0` a `y1` (`y0 < y1`) de un perfil lateral `(x, z)` simple,
/// convexo o no: tapas planas por orejas y paredes que comparten vértices,
/// suaves en los arcos y vivas en las esquinas (`finish`).
fn extrude_profile_y(b: &mut Builder, rgb: [u8; 3], profile: &[[f64; 2]], y0: f64, y1: f64) {
    let n = profile.len();
    if n < 3 || y1 <= y0 {
        return;
    }
    let ccw = signed_area(profile) > 0.0;
    let mut points: Vec<Point3> = profile.iter().map(|&[x, z]| [x, y0, z]).collect();
    points.extend(profile.iter().map(|&[x, z]| [x, y1, z]));
    let mut faces = Vec::with_capacity(2 * n + n);
    // Un triángulo antihorario en (x, z) mira hacia −y.
    for [a, m, c] in ear_triangles(profile) {
        if ccw {
            faces.push(Face::triangle([a, m, c]));
            faces.push(Face::triangle([n + a, n + c, n + m]));
        } else {
            faces.push(Face::triangle([a, c, m]));
            faces.push(Face::triangle([n + a, n + m, n + c]));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(Face::quad(if ccw {
            [i, n + i, n + j, j]
        } else {
            [i, j, n + j, n + i]
        }));
    }
    b.surface(rgb, &points, faces);
}

/// Arco de circunferencia en el plano `(x, z)`, de `a0` a `a1` (radianes desde +x).
fn arc_xz(xc: f64, zc: f64, r: f64, a0: f64, a1: f64, steps: usize) -> Vec<[f64; 2]> {
    (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f64 / steps as f64;
            [xc + r * a.cos(), zc + r * a.sin()]
        })
        .collect()
}

/// Vidrio con su burlete oscuro en una cara plana de la cabina (`plane`, que
/// mira hacia `out` en x si `across_x`, si no en y): el burlete rodea el
/// vidrio y sobresale 1,5 cm; el vidrio, dentro de él, 0,8 cm.
fn cab_window(
    b: &mut Builder,
    seal: [u8; 3],
    glass: [u8; 3],
    across_x: bool,
    plane: f64,
    out: f64,
    u: [f64; 2],
    z: [f64; 2],
) {
    let depth = |d: f64| {
        let (a, c) = (plane - 0.005 * out, plane + d * out);
        [a.min(c), a.max(c)]
    };
    let s = 0.04;
    let mut put = |rgb: [u8; 3], u: [f64; 2], z: [f64; 2], d: f64| {
        if across_x {
            b.cuboid(rgb, depth(d), u, z);
        } else {
            b.cuboid(rgb, u, depth(d), z);
        }
    };
    put(seal, [u[0] - s, u[1] + s], [z[1], z[1] + s], 0.015);
    put(seal, [u[0] - s, u[1] + s], [z[0] - s, z[0]], 0.015);
    put(seal, [u[0] - s, u[0]], z, 0.015);
    put(seal, [u[1], u[1] + s], z, 0.015);
    put(glass, u, z, 0.008);
}

/// Scooptram ST14 según las vistas lateral y en planta de la ficha
/// 9851 2350 01: balde de 6,4 m³ en posición de
/// acarreo (labio a 1,935 m del suelo), bastidor delantero estrecho con la
/// torre, los dos brazos y el cilindro de volteo central, articulación a
/// 5,420 m, bastidor trasero bajo (capó a 1,960 m) con la cabina cerrada a la
/// izquierda y el estanque a la derecha, el motor detrás del eje y la
/// protección trasera gris con la parrilla del radiador.
fn build_epiroc_st14(b: &mut Builder, c: &Ctx, col: EarthColors) {
    let EarthColors {
        paint,
        livery,
        trim,
        steel,
        glass,
        chrome,
        headlamp,
        taillamp,
    } = col;
    let hw = c.half(); // 1,400 m: balde
    let r_tyre = 0.899; // 26,5 × 25 L5S, Ø 1,798 m con 27 mm de deflexión
    let x_front = c.unit.steer_axle.as_ref().map_or(3.585, |a| a.position);
    let x_rear = c.unit.rear_axle.position; // 7,440 m
    let x_joint = x_front + 1.835; // 5,420 m
    let edge = c
        .unit
        .steer_axle
        .as_ref()
        .map_or(1.320, |a| a.track / 2.0 + a.tyre_width / 2.0);
    let tyre_in = edge - c.unit.rear_axle.tyre_width; // 0,647 m

    // 1. Cuatro neumáticos lisos con llanta de acero gris y cubo planetario,
    //    con el bastidor de cada eje.
    for xc in [x_front, x_rear] {
        b.on(c.half_at(xc));
        for side in [-1.0_f64, 1.0] {
            earthmover_wheel(
                b,
                trim,
                livery,
                steel,
                xc,
                side * tyre_in,
                side * edge,
                r_tyre,
            );
        }
        hydraulic_link(
            b,
            livery,
            [xc, -(tyre_in + 0.02), r_tyre],
            [xc, tyre_in + 0.02, r_tyre],
            0.18,
            16,
        );
    }
    b.on(Half::Front);

    // 2. Balde en posición de acarreo: casco de piso, talón y respaldo
    //    entre dos placas laterales que sobresalen 1,5 cm de su contorno.
    let shell = [
        [0.015, 1.935],
        [1.215, 0.470],
        [1.385, 0.355],
        [1.595, 0.310],
        [1.915, 0.330],
        [2.135, 0.450],
        [2.285, 0.660],
        [2.375, 1.150],
        [2.415, 1.950],
        [2.345, 1.950],
        [2.307, 1.165],
        [2.221, 0.690],
        [2.093, 0.510],
        [1.905, 0.402],
        [1.610, 0.382],
        [1.425, 0.420],
        [1.269, 0.514],
        [0.069, 1.979],
    ];
    extrude_profile_y(b, paint, &shell, -(hw - 0.055), hw - 0.055);
    let cheek = [
        [0.000, 1.925],
        [1.200, 0.455],
        [1.375, 0.338],
        [1.593, 0.292],
        [1.920, 0.313],
        [2.149, 0.437],
        [2.302, 0.652],
        [2.392, 1.148],
        [2.432, 2.000],
        [0.045, 2.000],
    ];
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (hw - 0.060, hw)
        } else {
            (-hw, -(hw - 0.060))
        };
        extrude_profile_y(b, paint, &cheek, ya, yb);
    }

    // 3. Bastidor delantero estrecho (±0,57 m), torre de pivotes y articulación.
    b.cuboid(livery, [2.55, x_joint - 0.12], [-0.57, 0.57], [0.50, 1.20]);
    extrude_xz_convex(
        b,
        livery,
        -0.37,
        0.37,
        &[
            [4.30, 1.20],
            [x_joint - 0.12, 1.20],
            [x_joint - 0.12, 1.86],
            [5.05, 2.05],
            [4.55, 2.07],
            [4.30, 1.62],
        ],
    );
    b.cuboid(
        livery,
        [x_joint - 0.12, x_joint + 0.12],
        [-0.40, 0.40],
        [0.55, 1.55],
    );
    b.cuboid(
        livery,
        [x_joint - 0.22, x_joint + 0.22],
        [-0.32, 0.32],
        [1.55, 1.63],
    );
    b.cylinder_z(steel, (x_joint, 0.0), [1.63, 1.72], 0.09, 14);

    // 4. Brazos de levante en Z bajos, tubo transversal, cilindros de levante
    //    bajo los brazos y cilindro de volteo central con su biela al balde.
    let arm = [
        [4.80, 1.66, 2.07],
        [3.75, 1.78, 2.16],
        [3.00, 1.30, 1.84],
        [2.30, 0.80, 1.24],
    ];
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.365, 0.56)
        } else {
            (-0.56, -0.365)
        };
        profiled_beam(b, paint, ya, yb, &arm);
        let yc = side * 0.47;
        hydraulic_link(b, trim, [4.45, yc, 1.12], [3.95, yc, 1.45], 0.10, 14);
        hydraulic_link(b, chrome, [3.95, yc, 1.45], [3.40, yc, 1.74], 0.06, 12);
        // Faro de trabajo delantero sobre un poste en cada brazo.
        b.cuboid(livery, [4.17, 4.23], [yc - 0.03, yc + 0.03], [2.10, 2.31]);
        b.cuboid(trim, [4.08, 4.22], [yc - 0.07, yc + 0.07], [2.30, 2.42]);
        b.cuboid(
            headlamp,
            [4.072, 4.082],
            [yc - 0.055, yc + 0.055],
            [2.315, 2.405],
        );
    }
    hydraulic_link(b, steel, [4.70, -0.60, 1.88], [4.70, 0.60, 1.88], 0.07, 12);
    hydraulic_link(b, livery, [3.40, -0.57, 1.92], [3.40, 0.57, 1.92], 0.10, 14);
    hydraulic_link(b, trim, [5.00, 0.0, 2.08], [4.20, 0.0, 2.10], 0.12, 14);
    hydraulic_link(b, chrome, [4.20, 0.0, 2.10], [3.45, 0.0, 2.10], 0.07, 12);
    hydraulic_link(b, paint, [3.45, 0.0, 2.04], [2.38, 0.0, 1.93], 0.07, 12);

    // 5. Guardabarros delanteros sobre la mitad trasera y la corona del
    //    neumático, unidos al costado del bastidor.
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.565, edge)
        } else {
            (-edge, -0.565)
        };
        curved_fender(
            b,
            livery,
            x_front,
            r_tyre + 0.02,
            0.09,
            ya,
            yb,
            -20_f64.to_radians(),
            140_f64.to_radians(),
            c.l,
            r_tyre,
        );
    }

    // 6. Bastidor trasero: viga central, largueros entre las ruedas, bastidor
    //    inferior del motor con la salida de 13° y protección trasera gris.
    //    Desde aquí, todo va con él: el capó, la cabina y el estanque.
    b.on(Half::Rear);
    b.cuboid(livery, [x_joint + 0.12, 6.45], [-0.45, 0.355], [0.55, 1.40]);
    b.cuboid(livery, [6.45, 8.45], [-0.60, 0.60], [0.55, 1.25]);
    extrude_xz_convex(
        b,
        livery,
        -1.25,
        1.25,
        &[
            [8.45, 0.50],
            [9.20, 0.50],
            [10.07, 0.62],
            [10.07, 1.15],
            [8.45, 1.15],
        ],
    );
    let guard = |x: f64, half: f64, z0: f64, z1: f64| -> Vec<Point3> {
        vec![[x, -half, z0], [x, half, z0], [x, half, z1], [x, -half, z1]]
    };
    loft_rings(
        b,
        livery,
        &[
            guard(10.07, 1.25, 0.62, 1.96),
            guard(10.60, 1.02, 0.74, 1.90),
        ],
        true,
    );

    // 7. Capó amarillo del bastidor trasero, a 1,960 m, con el arco de la
    //    rueda trasera y su guardabarros gris.
    let r_arch = r_tyre + 0.10;
    let a0 = ((1.15 - r_tyre) / r_arch).asin();
    let mut hood = vec![[6.45, 1.96], [10.07, 1.96], [10.07, 1.15]];
    hood.extend(arc_xz(
        x_rear,
        r_tyre,
        r_arch,
        a0,
        std::f64::consts::PI - a0,
        16,
    ));
    hood.push([6.45, 1.15]);
    extrude_profile_y(b, paint, &hood, -1.25, 1.25);
    for side in [-1.0_f64, 1.0] {
        let (ya, yb) = if side > 0.0 {
            (0.62, edge)
        } else {
            (-edge, -0.62)
        };
        curved_fender(
            b,
            livery,
            x_rear,
            r_tyre + 0.02,
            0.09,
            ya,
            yb,
            a0 - 0.01,
            std::f64::consts::PI - a0 + 0.01,
            c.l,
            r_tyre,
        );
        let ys = side * 1.25;
        // Rejilla del capó y aberturas laterales del compartimiento del motor.
        b.cuboid(
            trim,
            [8.70, 9.85],
            [ys.min(ys + side * 0.006), ys.max(ys + side * 0.006)],
            [1.28, 1.82],
        );
        // Focos traseros: posición abajo y de trabajo arriba.
        let yl = side * 0.90;
        b.cuboid(
            taillamp,
            [10.598, 10.612],
            [yl - 0.06, yl + 0.06],
            [1.00, 1.12],
        );
        b.cuboid(
            headlamp,
            [10.598, 10.612],
            [yl - 0.06, yl + 0.06],
            [1.70, 1.80],
        );
    }
    b.cuboid(trim, [8.70, 9.95], [-0.80, 0.80], [1.955, 1.966]);
    // Parrilla del radiador en la cara trasera y enganche de remolque.
    b.cuboid(trim, [10.595, 10.612], [-0.80, 0.80], [0.98, 1.82]);
    for k in 0..6 {
        let y = -0.70 + 0.28 * k as f64;
        b.cuboid(livery, [10.612, 10.622], [y - 0.02, y + 0.02], [1.00, 1.80]);
    }
    b.cuboid(trim, [10.59, c.l], [-0.28, 0.28], [0.74, 0.94]);
    b.cylinder_z(steel, (10.74, 0.0), [0.70, 0.98], 0.04, 12);

    // 8. Cabina cerrada a la izquierda (+Y), apoyada en el bastidor trasero
    //    sobre la rueda, con techo a 2,550 m, vidrios con burlete y escalones.
    let (cy0, cy1) = (0.35, 1.30);
    let (cx0, cx1) = (x_joint + 0.12, 7.12);
    extrude_profile_y(
        b,
        paint,
        &[
            [cx0, 0.75],
            [6.45, 0.75],
            [6.45, 1.96],
            [cx1, 1.96],
            [cx1, 2.47],
            [cx0, 2.47],
        ],
        cy0,
        cy1,
    );
    b.cuboid(
        paint,
        [cx0 - 0.04, cx1 + 0.04],
        [cy0 - 0.04, cy1 + 0.03],
        [2.47, c.h],
    );
    // Parabrisas, ventana de la puerta, ventana trasera del costado,
    // luneta y ventana interior sobre el capó.
    cab_window(b, trim, glass, true, cx0, -1.0, [0.46, 1.19], [1.54, 2.37]);
    cab_window(
        b,
        trim,
        glass,
        false,
        cy1,
        1.0,
        [cx0 + 0.16, 6.32],
        [1.49, 2.37],
    );
    cab_window(
        b,
        trim,
        glass,
        false,
        cy1,
        1.0,
        [6.52, cx1 - 0.12],
        [2.06, 2.37],
    );
    cab_window(b, trim, glass, true, cx1, 1.0, [0.49, 1.16], [2.07, 2.37]);
    cab_window(
        b,
        trim,
        glass,
        false,
        cy0,
        -1.0,
        [cx0 + 0.16, cx1 - 0.16],
        [2.07, 2.37],
    );
    // Manilla, faros de la cabina y escalones de acceso.
    b.cuboid(chrome, [6.18, 6.30], [cy1, cy1 + 0.02], [1.30, 1.35]);
    for yl in [0.43, 1.22] {
        b.cuboid(
            headlamp,
            [cx0 - 0.04, cx0],
            [yl - 0.05, yl + 0.05],
            [2.42, 2.465],
        );
    }
    for z in [0.48, 0.78] {
        b.cuboid(trim, [5.72, 6.12], [cy1 - 0.005, 1.38], [z, z + 0.04]);
    }
    for x in [5.72, 6.09] {
        b.cuboid(trim, [x, x + 0.03], [1.34, 1.38], [0.48, 0.82]);
    }

    // 9. Estanque hidráulico a la derecha (−Y), con su panel gris.
    b.cuboid(paint, [cx0, 6.45], [-1.28, -0.45], [0.75, 1.96]);
    b.cuboid(livery, [5.66, 6.33], [-1.29, -1.275], [0.86, 1.36]);
}

// ============================================================================
// 15. CATERPILLAR 320 · Excavadora sobre orugas (9,530 × 2,980 × 3,160 m)
// ============================================================================

/// Contorno lateral de la pluma HD Reach de 5,7 m, de la punta al pie (vista
/// lateral acotada de la ficha AEXQ3755-01 en la postura de transporte): sube
/// recta desde la punta, sobre el pasador del brazo en (0,92; 1,48), hasta la
/// joroba a 2,95 m y baja curva al pie, detrás del frente de la cabina.
const CAT_320_BOOM: [[f64; 2]; 23] = [
    [0.80, 1.63],
    [1.10, 1.83],
    [1.60, 2.03],
    [2.40, 2.35],
    [3.10, 2.63],
    [3.70, 2.86],
    [4.25, 2.95],
    [4.85, 2.89],
    [5.45, 2.58],
    [5.95, 2.16],
    [6.30, 1.80],
    [6.45, 1.56],
    [6.36, 1.40],
    [6.15, 1.44],
    [5.60, 1.82],
    [5.00, 2.18],
    [4.30, 2.29],
    [3.60, 2.14],
    [2.60, 1.81],
    [1.60, 1.50],
    [1.10, 1.32],
    [0.86, 1.29],
    [0.73, 1.45],
];

/// Brazo HD R2.9B1 plegado bajo la pluma: su pie, con el pasador del cilindro
/// del brazo, es lo más adelantado de la máquina (x = 0); baja hacia atrás
/// hasta el pasador del balde en (3,62; 0,73).
const CAT_320_STICK: [[f64; 2]; 17] = [
    [0.0, 1.465],
    [0.06, 1.60],
    [0.40, 1.645],
    [0.85, 1.67],
    [1.20, 1.59],
    [1.70, 1.43],
    [2.60, 1.14],
    [3.40, 0.89],
    [3.70, 0.80],
    [3.77, 0.69],
    [3.62, 0.60],
    [2.60, 0.70],
    [1.60, 0.81],
    [1.00, 0.89],
    [0.70, 0.98],
    [0.40, 1.16],
    [0.06, 1.33],
];

/// Placas laterales del balde HD de 1,19 m³ recogido delante del carro, con
/// los dientes hacia arriba y la boca hacia el brazo.
const CAT_320_BUCKET_SIDE: [[f64; 2]; 13] = [
    [4.60, 1.90],
    [4.74, 1.90],
    [4.84, 1.70],
    [4.98, 1.42],
    [5.07, 1.12],
    [5.07, 0.76],
    [4.92, 0.56],
    [4.64, 0.52],
    [4.32, 0.62],
    [4.07, 0.76],
    [4.12, 0.92],
    [4.34, 1.20],
    [4.50, 1.52],
];

/// Banda de oruga de acero alrededor de la rueda guía (`x_front`) y la motriz
/// (`x_rear`), de `y0` a `y1`: `shoes` zapatas iguales con su garra, que
/// asoma `grouser` m sobre la placa hasta el radio `r_out` de los extremos
/// (apoyo en z = 0 y tramo superior a 2·`r_out`), y la cara interior de los
/// eslabones a `r_in`. Las garras dibujan a lo ancho cada zapata y, de
/// costado, el contorno dentado de la oruga.
fn excavator_track_band(
    b: &mut Builder,
    rgb: [u8; 3],
    (x_front, x_rear): (f64, f64),
    (r_out, r_in, grouser): (f64, f64, f64),
    (y0, y1): (f64, f64),
    shoes: usize,
) {
    let run = x_rear - x_front;
    let half_turn = std::f64::consts::PI * r_out;
    let perimeter = 2.0 * (run + half_turn);
    // Punto a la distancia `s` del contorno exterior (desde la rueda guía por
    // el tramo de apoyo), a `r` del eje de su extremo.
    let at = |s: f64, r: f64| -> [f64; 2] {
        let s = s.rem_euclid(perimeter);
        if s < run {
            [x_front + s, r_out - r]
        } else if s < run + half_turn {
            let (sa, ca) = ((s - run) / r_out).sin_cos();
            [x_rear + r * sa, r_out - r * ca]
        } else if s < 2.0 * run + half_turn {
            [x_rear - (s - run - half_turn), r_out + r]
        } else {
            let (sa, ca) = ((s - 2.0 * run - half_turn) / r_out).sin_cos();
            [x_front - r * sa, r_out + r * ca]
        }
    };
    let n = shoes;
    let pitch = perimeter / n as f64;
    let plate = r_out - grouser;
    // Cada zapata desde su junta (una en la mitad del tramo de apoyo): placa,
    // subida a la garra, garra y bajada.
    let outer: Vec<[f64; 2]> = (0..n)
        .flat_map(|k| {
            let s = run * 0.5 + pitch * k as f64;
            [
                at(s, plate),
                at(s + 0.2 * pitch, r_out),
                at(s + 0.5 * pitch, r_out),
                at(s + 0.7 * pitch, plate),
            ]
        })
        .collect();
    let inner: Vec<[f64; 2]> = (0..n)
        .map(|k| at(run * 0.5 + pitch * k as f64, r_in))
        .collect();
    let m = outer.len();
    let mut pts: Vec<Point3> = Vec::with_capacity(2 * (m + n));
    for y in [y0, y1] {
        pts.extend(outer.iter().map(|p| [p[0], y, p[1]]));
    }
    for y in [y0, y1] {
        pts.extend(inner.iter().map(|p| [p[0], y, p[1]]));
    }
    let (o0, o1, i0, i1) = (0, m, 2 * m, 2 * m + n);
    let mut faces = Vec::with_capacity(2 * m + 12 * n);
    // Normal hacia fuera de la banda junto a la junta `k`.
    let away = |k: usize| -> Point3 {
        let (o, i) = (outer[4 * k], inner[k]);
        [o[0] - i[0], 0.0, o[1] - i[1]]
    };
    for a in 0..m {
        let c = (a + 1) % m;
        let out = away(a / 4);
        // Cara de la zapata: sus aristas a lo ancho (1 y 3) son los quiebres
        // de la garra, que se dibujan.
        let mut face = oriented_quad(&pts, [o0 + a, o0 + c, o1 + c, o1 + a], out);
        face.line |= (1 << 1) | (1 << 3);
        faces.push(face);
    }
    for k in 0..n {
        let j = (k + 1) % n;
        let out = away(k);
        faces.push(oriented_quad(
            &pts,
            [i0 + k, i0 + j, i1 + j, i1 + k],
            [-out[0], 0.0, -out[2]],
        ));
        // Costados: abanico desde el eslabón `k` por el perfil de la zapata.
        for (ob, ib, side) in [(o0, i0, -1.0), (o1, i1, 1.0)] {
            let rim = [
                ob + 4 * k,
                ob + 4 * k + 1,
                ob + 4 * k + 2,
                ob + 4 * k + 3,
                ob + (4 * k + 4) % m,
                ib + j,
            ];
            for w in rim.windows(2) {
                let tri = [ib + k, w[0], w[1]];
                let nm = newell(&tri.map(|v| pts[v]));
                faces.push(Face::triangle(if nm[1] * side < 0.0 {
                    [tri[0], tri[2], tri[1]]
                } else {
                    tri
                }));
            }
        }
    }
    b.surface(rgb, &pts, faces);
}

/// Vidrio plano y convexo de una cara de la cabina: `corners` en el plano de
/// la cara, que mira hacia `out` (unitaria). Un burlete oscuro de 4 cm lo
/// rodea y sobresale 1,5 cm; el vidrio, dentro de él, 0,8 cm.
fn excavator_window(
    b: &mut Builder,
    seal: [u8; 3],
    glass: [u8; 3],
    corners: &[Point3],
    out: Point3,
) {
    let mut g = corners.to_vec();
    let nm = newell(&g);
    if nm[0] * out[0] + nm[1] * out[1] + nm[2] * out[2] < 0.0 {
        g.reverse();
    }
    let n = g.len();
    // Normal hacia fuera del lado de `a` a `c`, en el plano de la cara.
    let edge_out = |a: Point3, c: Point3| -> Point3 {
        let e = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let m = [
            e[1] * out[2] - e[2] * out[1],
            e[2] * out[0] - e[0] * out[2],
            e[0] * out[1] - e[1] * out[0],
        ];
        let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-12);
        [m[0] / l, m[1] / l, m[2] / l]
    };
    let band = 0.04;
    let rim: Vec<Point3> = (0..n)
        .map(|i| {
            let (p, a, c) = (g[(i + n - 1) % n], g[i], g[(i + 1) % n]);
            let (u, v) = (edge_out(p, a), edge_out(a, c));
            let k = band / (1.0 + u[0] * v[0] + u[1] * v[1] + u[2] * v[2]);
            [
                a[0] + (u[0] + v[0]) * k,
                a[1] + (u[1] + v[1]) * k,
                a[2] + (u[2] + v[2]) * k,
            ]
        })
        .collect();
    let lift = |p: Point3, d: f64| [p[0] + out[0] * d, p[1] + out[1] * d, p[2] + out[2] * d];
    for i in 0..n {
        let j = (i + 1) % n;
        let strip = [g[i], g[j], rim[j], rim[i]].map(|p| lift(p, -0.005));
        b.prism(seal, &strip, out.map(|c| c * 0.020));
    }
    let pane: Vec<Point3> = g.iter().map(|&p| lift(p, -0.005)).collect();
    b.prism(glass, &pane, out.map(|c| c * 0.013));
}

/// Loft entre anillos convexos con el mismo número de puntos, cada cara
/// vuelta hacia fuera del eje de su tramo, y tapas planas en el primero y el
/// último. Dibuja a lo largo las aristas de los puntos `columns` y, a lo
/// ancho, las de los anillos `levels`: los hombros y la línea de carácter de
/// una superficie que, lisa, no tendría contorno.
fn excavator_loft(
    b: &mut Builder,
    rgb: [u8; 3],
    rings: &[Vec<Point3>],
    columns: &[usize],
    levels: &[usize],
) {
    let n = rings[0].len();
    let centres: Vec<Point3> = rings.iter().map(|r| centre_of(r)).collect();
    let pts: Vec<Point3> = rings.iter().flatten().copied().collect();
    let mut faces = Vec::with_capacity((rings.len() - 1) * n);
    for s in 0..rings.len() - 1 {
        let (a0, b0) = (s * n, (s + 1) * n);
        let (ca, cb) = (centres[s], centres[s + 1]);
        let mid = [
            (ca[0] + cb[0]) * 0.5,
            (ca[1] + cb[1]) * 0.5,
            (ca[2] + cb[2]) * 0.5,
        ];
        for i in 0..n {
            let j = (i + 1) % n;
            let idx = [a0 + i, a0 + j, b0 + j, b0 + i];
            let q = idx.map(|k| pts[k]);
            let (nm, fc) = (newell(&q), centre_of(&q));
            let out = [fc[0] - mid[0], fc[1] - mid[1], fc[2] - mid[2]];
            let flip = nm[0] * out[0] + nm[1] * out[1] + nm[2] * out[2] < 0.0;
            let mut face = Face::quad(if flip {
                [idx[3], idx[2], idx[1], idx[0]]
            } else {
                idx
            });
            // A lo largo, la arista del punto `i` es la 3 y la del `j`, la 1;
            // a lo ancho, la del anillo `s` es la 0 (la 2 si se invirtió).
            if columns.contains(&i) {
                face.line |= 1 << 3;
            }
            if columns.contains(&j) {
                face.line |= 1 << 1;
            }
            if levels.contains(&s) {
                face.line |= 1 << if flip { 2 } else { 0 };
            }
            if levels.contains(&(s + 1)) {
                face.line |= 1 << if flip { 0 } else { 2 };
            }
            faces.push(face);
        }
    }
    b.surface(rgb, &pts, faces);
    let last = rings.len() - 1;
    for (ring, toward, group) in [
        (&rings[0], centres[1], 1u32),
        (&rings[last], centres[last - 1], 2u32),
    ] {
        let mut cap = ring.clone();
        if super::facing(&cap, toward) < 0.0 {
            cap.reverse();
        }
        b.polygon(rgb, &cap, group);
    }
}

/// Manguera de radio `radius` por la cúbica monótona en x que pasa por
/// `stations`, con un vértice de cada anillo hacia arriba: en la cumbre de la
/// curva llega justo a su z + `radius`.
fn excavator_hose(b: &mut Builder, rgb: [u8; 3], y: f64, stations: &[[f64; 2]], radius: f64) {
    let mut sorted = stations.to_vec();
    sorted.sort_by(|p, q| p[0].total_cmp(&q[0]));
    // Cada estación y dos puntos hasta la siguiente: la cumbre es uno de ellos.
    let mut path: Vec<[f64; 2]> = Vec::new();
    for w in sorted.windows(2) {
        for k in 0..3 {
            let x = w[0][0] + (w[1][0] - w[0][0]) * k as f64 / 3.0;
            path.push([x, super::curves::monotone(&sorted, x)]);
        }
    }
    path.push(sorted[sorted.len() - 1]);
    let crest = (0..path.len())
        .max_by(|&i, &j| path[i][1].total_cmp(&path[j][1]))
        .unwrap_or(0);
    let segs = 8usize;
    let rings: Vec<Vec<Point3>> = (0..path.len())
        .map(|k| {
            let (p, q) = (path[k.saturating_sub(1)], path[(k + 1).min(path.len() - 1)]);
            let (tx, tz) = (q[0] - p[0], q[1] - p[1]);
            let l = tx.hypot(tz).max(1e-12);
            // En el plano (x, z): `up` es la normal de la curva hacia arriba;
            // en la cumbre, la vertical.
            let (ux, uz) = if k == crest {
                (0.0, 1.0)
            } else {
                (-tz / l, tx / l)
            };
            let (ux, uz) = if uz < 0.0 { (-ux, -uz) } else { (ux, uz) };
            (0..segs)
                .map(|i| {
                    let a = TAU * i as f64 / segs as f64;
                    let (s, c) = a.sin_cos();
                    [
                        path[k][0] + radius * s * ux,
                        y + radius * c,
                        path[k][1] + radius * s * uz,
                    ]
                })
                .collect()
        })
        .collect();
    loft_local(b, rgb, &rings, true, &[]);
}

/// Pasador de eje transversal en (`x`, `z`), de `y0` a `y1`.
fn excavator_pin(b: &mut Builder, rgb: [u8; 3], (x, z): (f64, f64), (y0, y1): (f64, f64), r: f64) {
    hydraulic_link(b, rgb, [x, y0, z], [x, y1, z], r, 12);
}

/// Cilindro hidráulico de la base `base` al pasador `rod`: camisa oscura de
/// `barrel` m y vástago cromado hasta el pasador.
fn excavator_cylinder(
    b: &mut Builder,
    (trim, chrome): ([u8; 3], [u8; 3]),
    base: Point3,
    rod: Point3,
    barrel: f64,
    (r_barrel, r_rod): (f64, f64),
) {
    let d = [rod[0] - base[0], rod[1] - base[1], rod[2] - base[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let t = (barrel / len).min(1.0);
    let joint = [base[0] + d[0] * t, base[1] + d[1] * t, base[2] + d[2] * t];
    hydraulic_link(b, trim, base, joint, r_barrel, 16);
    hydraulic_link(b, chrome, joint, rod, r_rod, 12);
}

/// Caterpillar 320 en la postura de transporte de la ficha AEXQ3755-01 (vista
/// lateral acotada de la p. 5): carro de orugas
/// de acero con 49 zapatas por lado, bastidores, rueda guía adelante y
/// motriz atrás; tornamesa oscura; superestructura de 2,780 m con la cabina
/// de estructura negra a la izquierda, cajas y estanque a la derecha, capó y
/// contrapeso con la cola en arco de 2,830 m en torno al eje de giro; pluma
/// curva bajada hacia adelante, brazo plegado bajo ella y balde recogido
/// delante del carro con los dientes hacia arriba.
fn build_cat_320(b: &mut Builder, c: &Ctx, col: EarthColors) {
    let EarthColors {
        paint,
        livery,
        trim,
        steel,
        glass,
        chrome,
        headlamp,
        taillamp,
    } = col;
    let hw = c.half(); // 1,490 m sobre las zapatas
    let x_idler = c.unit.steer_axle.as_ref().map_or(4.875, |a| a.position);
    let x_sprocket = c.unit.rear_axle.position; // 8,525 m
    let x_swing = (x_idler + x_sprocket) * 0.5; // eje de giro, 6,700 m
    let tail = c.l - x_swing; // radio de giro de cola, 2,830 m
    let gauge = c.unit.rear_axle.track * 0.5; // 1,190 m
    let shoe = c.unit.rear_axle.tyre_width; // 0,600 m
    let (r_out, r_in) = (0.40, 0.27);
    let upper = 1.39; // semiancho de la superestructura (2,780 m)
    let pin = |b: &mut Builder, at: (f64, f64), half: f64| {
        excavator_pin(b, steel, at, (-half, half), 0.065);
    };

    // 1. Carro: orugas, bastidores, ruedas guía y motriz, centro y tornamesa.
    for side in [-1.0_f64, 1.0] {
        let yc = side * gauge;
        let (ya, yb) = (yc - shoe * 0.5, yc + shoe * 0.5);
        excavator_track_band(
            b,
            livery,
            (x_idler, x_sprocket),
            (r_out, r_in, 0.035),
            (ya.max(-hw), yb.min(hw)),
            49,
        );
        extrude_xz_convex(
            b,
            trim,
            yc - 0.22,
            yc + 0.22,
            &[
                [x_idler + 0.145, r_out - r_in + 0.01],
                [x_sprocket - 0.145, r_out - r_in + 0.01],
                [x_sprocket - 0.145, 0.50],
                [x_sprocket - 0.36, r_out + r_in - 0.015],
                [x_idler + 0.36, r_out + r_in - 0.015],
                [x_idler + 0.145, 0.50],
            ],
        );
        for x in [x_idler, x_sprocket] {
            hydraulic_link(
                b,
                steel,
                [x, yc - 0.10, r_out],
                [x, yc + 0.10, r_out],
                0.24,
                24,
            );
            hydraulic_link(
                b,
                trim,
                [x, yc + side * 0.09, r_out],
                [x, yc + side * 0.14, r_out],
                0.11,
                16,
            );
        }
    }
    b.cuboid(
        livery,
        [x_swing - 1.10, x_swing + 1.10],
        [-(gauge - 0.22), gauge - 0.22],
        [0.47, 0.78],
    );
    hydraulic_link(
        b,
        trim,
        [x_swing, 0.0, 0.77],
        [x_swing, 0.0, 1.06],
        0.72,
        32,
    );

    // 2. Plataforma, capó y contrapeso. La cola del contrapeso es un arco en
    // torno al eje de giro que llega al radio de giro de cola a 1,29 m del
    // suelo, con la línea de carácter a 1,40 m; sus esquinas, redondeadas.
    let x_deck = 5.40;
    b.cuboid(paint, [x_deck, 7.20], [-upper, upper], [1.05, 1.25]);
    let levels: [(f64, f64, f64); 12] = [
        (1.05, 0.11, upper),
        (1.12, 0.04, upper),
        (1.20, 0.01, upper),
        (1.29, 0.0, upper),
        (1.40, 0.02, upper),
        (1.80, 0.065, upper),
        (2.18, 0.12, upper),
        (2.30, 0.145, upper - 0.005),
        (2.36, 0.17, upper - 0.015),
        (2.40, 0.205, upper - 0.035),
        (2.43, 0.25, upper - 0.07),
        (2.45, 0.33, upper - 0.14),
    ];
    let (rho, fillet, arc) = (0.55, 4usize, 12usize);
    let rings: Vec<Vec<Point3>> = levels
        .iter()
        .map(|&(z, inset, w)| {
            let r = tail - inset;
            let front = if z <= 2.18 {
                7.20
            } else {
                7.20 + (z - 2.18) / 0.27 * 0.62
            };
            let cx = x_swing + ((r - rho).powi(2) - (w - rho).powi(2)).sqrt();
            let phi = (w - rho).atan2(cx - x_swing);
            let mut ring = vec![[front, w, z], [front, -w, z]];
            for k in 0..=fillet {
                let a = -std::f64::consts::FRAC_PI_2
                    + (std::f64::consts::FRAC_PI_2 - phi) * k as f64 / fillet as f64;
                ring.push([cx + rho * a.cos(), -(w - rho) + rho * a.sin(), z]);
            }
            for k in 1..arc {
                let a = -phi + 2.0 * phi * k as f64 / arc as f64;
                ring.push([x_swing + r * a.cos(), r * a.sin(), z]);
            }
            for k in 0..=fillet {
                let a = phi + (std::f64::consts::FRAC_PI_2 - phi) * k as f64 / fillet as f64;
                ring.push([cx + rho * a.cos(), (w - rho) + rho * a.sin(), z]);
            }
            ring
        })
        .collect();
    // Hombros de la cola (uniones de las esquinas con el arco) y línea de carácter.
    excavator_loft(b, paint, &rings, &[2 + fillet, 2 + fillet + arc], &[4]);
    // Rejilla del compartimiento del motor en el costado izquierdo.
    b.cuboid(
        trim,
        [7.98, 8.62],
        [upper - 0.005, upper + 0.01],
        [1.62, 2.24],
    );
    for z in [1.75, 1.88, 2.01, 2.14] {
        b.cuboid(
            paint,
            [8.02, 8.58],
            [upper + 0.01, upper + 0.02],
            [z - 0.025, z + 0.025],
        );
    }
    // Reflectores rojos en el labio del contrapeso, sobre el arco.
    for side in [-1.0_f64, 1.0] {
        let r = tail - 0.01;
        let a = side * (0.85_f64 / r).asin();
        let (n, t) = ([a.cos(), a.sin(), 0.0], [-a.sin(), a.cos(), 0.0]);
        let p = [x_swing + r * a.cos(), r * a.sin(), 1.21];
        let corner = |u: f64, v: f64| {
            [
                p[0] + t[0] * u - n[0] * 0.01,
                p[1] + t[1] * u - n[1] * 0.01,
                p[2] + v,
            ]
        };
        let ring = [
            corner(-0.13, -0.03),
            corner(0.13, -0.03),
            corner(0.13, 0.03),
            corner(-0.13, 0.03),
        ];
        b.prism(taillamp, &ring, n.map(|c| c * 0.02));
    }
    // Escape sobre el capó, a la derecha.
    hydraulic_link(b, trim, [8.42, -0.86, 2.44], [8.42, -0.86, 2.66], 0.06, 14);

    // 3. Cabina a la izquierda: estructura negra con el frente inclinado.
    let cab_front = |z: f64| 5.42 + 0.13 * (z - 1.25);
    let mut cab: Vec<[f64; 2]> = vec![[cab_front(1.25), 1.25]];
    {
        // Esquina delantera del techo: radio 0,15 m entre el frente y el techo.
        let (rho, roof) = (0.15, 2.96);
        let len = 0.13_f64.hypot(1.0);
        let (nx, nz) = (1.0 / len, -0.13 / len);
        let cz = roof - rho;
        let cx = 5.42 + (rho - (cz - 1.25) * nz) / nx;
        let a0 = (-nz).atan2(-nx);
        let a1 = std::f64::consts::FRAC_PI_2;
        for k in 0..=6 {
            let a = a0 + (a1 - a0) * k as f64 / 6.0;
            cab.push([cx + rho * a.cos(), cz + rho * a.sin()]);
        }
        for k in 0..=4 {
            let a = std::f64::consts::FRAC_PI_2 * (1.0 - k as f64 / 4.0);
            cab.push([7.06 + 0.12 * a.cos(), 2.84 + 0.12 * a.sin()]);
        }
        cab.push([7.18, 1.25]);
    }
    let (cab_in, cab_out) = (0.43, upper);
    extrude_profile_y(b, trim, &cab, cab_in, cab_out);
    let left = [0.0, 1.0, 0.0];
    excavator_window(
        b,
        trim,
        glass,
        &[
            [5.64, cab_out, 1.42],
            [6.46, cab_out, 1.42],
            [6.46, cab_out, 2.80],
            [5.82, cab_out, 2.80],
        ],
        left,
    );
    excavator_window(
        b,
        trim,
        glass,
        &[
            [6.56, cab_out, 1.45],
            [6.66, cab_out, 1.45],
            [7.04, cab_out, 2.32],
            [7.04, cab_out, 2.80],
            [6.56, cab_out, 2.80],
        ],
        left,
    );
    excavator_window(
        b,
        trim,
        glass,
        &[
            [5.70, cab_in, 1.90],
            [6.96, cab_in, 1.90],
            [6.96, cab_in, 2.80],
            [5.84, cab_in, 2.80],
        ],
        [0.0, -1.0, 0.0],
    );
    let len = 0.13_f64.hypot(1.0);
    let front_out = [-1.0 / len, 0.0, 0.13 / len];
    for (z0, z1) in [(1.38, 1.86), (1.95, 2.74)] {
        excavator_window(
            b,
            trim,
            glass,
            &[
                [cab_front(z0), cab_in + 0.09, z0],
                [cab_front(z0), cab_out - 0.08, z0],
                [cab_front(z1), cab_out - 0.08, z1],
                [cab_front(z1), cab_in + 0.09, z1],
            ],
            front_out,
        );
    }
    excavator_window(
        b,
        trim,
        glass,
        &[
            [7.18, cab_in + 0.12, 2.50],
            [7.18, cab_out - 0.12, 2.50],
            [7.18, cab_out - 0.12, 2.80],
            [7.18, cab_in + 0.12, 2.80],
        ],
        [1.0, 0.0, 0.0],
    );
    // Faro de trabajo sobre el techo, al frente.
    b.cuboid(trim, [5.86, 5.98], [1.12, 1.30], [2.955, 3.0]);
    b.cuboid(headlamp, [5.84, 5.86], [1.15, 1.27], [2.962, 2.993]);

    // 4. Costado derecho: caja delantera, escalones y estanque, con su pasamanos.
    b.cuboid(paint, [x_deck, 6.55], [-upper, -0.43], [1.25, 1.62]);
    b.cuboid(livery, [6.55, 7.20], [-upper, -0.95], [1.25, 1.66]);
    b.cuboid(paint, [6.55, 7.20], [-0.95, -0.43], [1.25, 1.95]);
    b.cuboid(
        headlamp,
        [x_deck - 0.02, x_deck],
        [-1.24, -1.06],
        [1.47, 1.55],
    );
    let rail = (-1.33, 0.022);
    for (x, z0) in [(6.42, 1.61), (7.56, 2.44)] {
        hydraulic_link(b, trim, [x, rail.0, z0], [x, rail.0, 2.928], rail.1, 8);
    }
    hydraulic_link(
        b,
        trim,
        [6.42, rail.0, 2.928],
        [7.56, rail.0, 2.928],
        rail.1,
        8,
    );
    hydraulic_link(
        b,
        trim,
        [6.42, rail.0, 2.30],
        [7.56, rail.0, 2.30],
        rail.1,
        8,
    );
    // Espejo en el poste delantero del pasamanos.
    b.cuboid(trim, [6.38, 6.42], [-1.38, -1.20], [2.70, 2.86]);

    // 5. Pluma con el pie entre la cabina y las cajas derechas.
    b.cuboid(paint, [5.86, 6.62], [-0.42, 0.42], [1.24, 1.60]);
    let boom = super::curves::closed(&CAT_320_BOOM, false, 4);
    extrude_profile_y(b, paint, &boom, -0.24, 0.24);
    pin(b, (0.92, 1.48), 0.26);
    // Cilindros de la pluma, a ambos costados, y sus pasadores.
    for side in [-1.0_f64, 1.0] {
        let y = side * 0.345;
        excavator_cylinder(
            b,
            (trim, chrome),
            [5.92, y, 1.48],
            [4.225, y, 2.734],
            1.15,
            (0.075, 0.045),
        );
    }
    pin(b, (4.225, 2.734), 0.43);
    // Cilindro del brazo sobre la pluma, con su soporte en la joroba.
    extrude_xz_convex(
        b,
        paint,
        -0.13,
        0.13,
        &[[3.18, 2.62], [3.62, 2.79], [3.56, 2.98], [3.30, 2.98]],
    );
    excavator_cylinder(
        b,
        (trim, chrome),
        [3.40, 0.0, 2.93],
        [0.13, 0.0, 1.50],
        1.70,
        (0.085, 0.05),
    );
    pin(b, (3.40, 2.93), 0.15);
    // Mangueras sobre la pluma: la más alta da la altura publicada.
    for (y, lift) in [(0.10, 0.0), (-0.10, -0.03)] {
        excavator_hose(
            b,
            trim,
            y,
            &[
                [3.40, 3.00],
                [3.50, 3.04 + lift],
                [3.70, 3.10 + lift],
                [3.95, c.h - 0.035 + lift],
                [4.15, 3.09 + lift],
                [4.50, 3.00],
                [5.00, 2.90],
                [5.60, 2.51],
            ],
            0.035,
        );
    }
    // Faro de trabajo en el costado izquierdo de la pluma.
    b.cuboid(trim, [5.12, 5.26], [0.24, 0.31], [2.30, 2.42]);
    b.cuboid(headlamp, [5.10, 5.12], [0.25, 0.30], [2.32, 2.40]);

    // 6. Brazo plegado, cilindro del balde, varillaje y balde.
    let stick = super::curves::closed(&CAT_320_STICK, false, 5);
    extrude_profile_y(b, paint, &stick, -0.19, 0.19);
    pin(b, (0.13, 1.50), 0.21);
    excavator_cylinder(
        b,
        (trim, chrome),
        [0.99, 0.0, 0.87],
        [3.41, 0.0, 0.10],
        1.50,
        (0.075, 0.045),
    );
    pin(b, (0.99, 0.87), 0.21);
    for side in [-1.0_f64, 1.0] {
        let (y0, y1) = (side * 0.20, side * 0.235);
        let (y0, y1) = (y0.min(y1), y0.max(y1));
        // Bielas del varillaje: al brazo y al balde.
        extrude_xz_convex(
            b,
            paint,
            y0,
            y1,
            &[[3.33, 0.05], [3.49, 0.08], [3.36, 0.78], [3.20, 0.75]],
        );
        extrude_xz_convex(
            b,
            paint,
            y0 - side * 0.035,
            y1 - side * 0.035,
            &[[3.36, 0.04], [3.50, 0.15], [4.04, 0.66], [3.94, 0.75]],
        );
        // Orejas del balde hasta el pasador del brazo.
        extrude_xz_convex(
            b,
            paint,
            y0,
            y1,
            &[
                [3.52, 0.66],
                [3.70, 0.60],
                [4.26, 0.68],
                [4.30, 0.92],
                [3.70, 0.87],
                [3.52, 0.80],
            ],
        );
    }
    pin(b, (3.41, 0.10), 0.26);
    pin(b, (3.28, 0.765), 0.26);
    pin(b, (3.62, 0.73), 0.26);
    pin(b, (3.99, 0.705), 0.26);
    let side_plate = super::curves::closed(&CAT_320_BUCKET_SIDE, false, 5);
    for side in [-1.0_f64, 1.0] {
        let (y0, y1) = (side * 0.58, side * 0.60);
        extrude_profile_y(b, paint, &side_plate, y0.min(y1), y0.max(y1));
    }
    // Envolvente del balde, del filo a la parte trasera de la boca.
    let wrapper: Vec<[f64; 2]> = side_plate
        .iter()
        .copied()
        .skip_while(|p| p[0] < 4.735)
        .take_while(|p| !(p[0] < 4.10 && p[1] > 0.84))
        .collect();
    curved_plate_y(b, paint, (-0.58, 0.58), &wrapper, 0.03, [4.55, 1.10], 0.0);
    for k in 0..5 {
        let y = -0.48 + 0.24 * k as f64;
        extrude_xz_convex(
            b,
            steel,
            y - 0.045,
            y + 0.045,
            &[[4.62, 1.86], [4.76, 1.86], [4.71, 1.99], [4.67, 1.99]],
        );
    }
}
