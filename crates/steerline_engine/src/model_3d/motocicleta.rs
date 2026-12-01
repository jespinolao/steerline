//! Generador del modelo 3D detallado de motocicletas de dos ruedas para
//! Steerline en Open CAD Studio (`Yamaha New MT-03`, `Honda PCX160` y
//! `Honda CRF250L`, además de respaldo paramétrico para motocicletas propias).
//!
//! La **Yamaha New MT-03**:
//! - Neumáticos radiales `110/70 R17` y `140/70 R17` de corona redonda, llantas
//!   Icon Blue de cinco rayos en Y, disco delantero de `Ø 298 mm` con su cáliper
//!   y trasero de `Ø 220 mm` a la derecha, y corona y cadena a la izquierda.
//! - Horquilla invertida negra con barras plateadas, tijas, manubrio cónico
//!   hasta el ancho publicado, manetas, depósito del freno a la altura
//!   publicada (`1,075 m`, sin espejos) y tablero LCD.
//! - Máscara facetada con dos cejas LED y proyector central, estanque de `14 L`
//!   con tomas laterales de panel gris mate, boca negra y franja celeste, chasis
//!   diamante negro a la vista, motor bicilíndrico de `321 cm³` con dos colectores
//!   y silenciador a la derecha, asiento escalonado, colín corto y portapatente
//!   colgante hasta el largo total (`2,090 m`).

#![allow(clippy::too_many_arguments, clippy::approx_constant)]

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{
    geom::{
        add, average, bind_plan_at, cross, dot, extrude_xz, face_outward, loft_outward, mix, mul,
        revolve_outward, sub, turn, unit,
    },
    spec::Spec,
    Builder, Ctx, Face, Hub, Point3, Wheel, WheelPaints,
};

#[derive(Clone, Copy)]
struct MotoColors {
    paint: [u8; 3],    // Pintura principal (Icon Blue / Matte Starry Blue / Extreme Red)
    white: [u8; 3],    // Librea blanca (portanúmeros y protectores CRF250L)
    trim: [u8; 3],     // Negro mate / caucho / chasis / asiento
    steel: [u8; 3],    // Gris titanio / cárter / tapas / cadena / basculante aluminio
    glass: [u8; 3],    // Pantalla LCD de instrumentos / parabrisas ahumado
    chrome: [u8; 3],   // Barras cromadas, aros, rayos, discos de freno y colectores
    headlamp: [u8; 3], // LED / halógeno delantero y DRL
    taillamp: [u8; 3], // Luz trasera LED
}

impl Default for MotoColors {
    fn default() -> Self {
        Self {
            paint: [28, 90, 194],
            white: [240, 242, 245],
            trim: [36, 40, 46],
            steel: [92, 98, 108],
            glass: [68, 96, 122],
            chrome: [206, 212, 218],
            headlamp: [244, 246, 250],
            taillamp: [204, 38, 42],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(MotoColors::default, |s| MotoColors {
        paint: s.colors.paint,
        white: s.colors.livery.unwrap_or([240, 242, 245]),
        trim: s.colors.trim,
        steel: [92, 98, 108],
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
    });

    let kind = spec
        .and_then(|s| s.motocicleta.as_ref())
        .and_then(|m| m.kind.as_deref())
        .unwrap_or("");
    let is_tricycle = c.id == "ficha-triciclo-honda-gyro-canopy"
        || kind == "triciclo"
        || c.unit.rear_axle.track > 0.0;
    let is_scooter = !is_tricycle && (c.id == "ficha-moto-honda-pcx160" || kind == "scooter");
    let is_enduro = !is_tricycle && (c.id == "ficha-moto-honda-crf250l" || kind == "enduro");

    bind_plan_at(b, c, colors.paint, (c.h * 0.55).clamp(0.35, 0.75));
    if is_tricycle {
        build_honda_gyro_canopy(b, c, colors);
    } else if is_scooter {
        build_honda_pcx160(b, c, colors);
    } else if is_enduro {
        build_honda_crf250l(b, c, colors);
    } else {
        build_yamaha_mt03(b, c, colors);
    }

    (
        Hub::Spokes(5),
        WheelPaints {
            tyre: colors.trim,
            rim: if is_tricycle || is_enduro {
                colors.chrome
            } else if is_scooter {
                colors.steel
            } else {
                colors.paint
            },
        },
    )
}

/// Placa curva extruida a lo largo de Y en `[y0, y1]` con sombreado Gouraud continuo.
fn curved_plate_y(
    b: &mut Builder,
    rgb: [u8; 3],
    outer: &[(f64, f64)],
    inner: &[(f64, f64)],
    y: [f64; 2],
) {
    let n = outer.len();
    if n < 2 || inner.len() != n {
        return;
    }
    let [y0, y1] = y;
    let cy = (y0 + y1) * 0.5;
    let mut cx = 0.0;
    let mut cz = 0.0;
    for i in 0..n {
        cx += (outer[i].0 + inner[i].0) / (2.0 * n as f64);
        cz += (outer[i].1 + inner[i].1) / (2.0 * n as f64);
    }

    let add_skin = |b: &mut Builder, pts: &[(f64, f64)], ref_pts: &[(f64, f64)]| {
        let mut verts = Vec::with_capacity(2 * n);
        for &(x, z) in pts {
            verts.push([x, y0, z]);
        }
        for &(x, z) in pts {
            verts.push([x, y1, z]);
        }
        let mid = n / 2;
        let i0 = mid.saturating_sub(1);
        let i1 = (i0 + 1).min(n - 1);
        let p0 = verts[i0];
        let p1 = verts[i1];
        let p2 = verts[n + i1];
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let norm = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let out_dir = [
            (pts[i0].0 + pts[i1].0) * 0.5 - (ref_pts[i0].0 + ref_pts[i1].0) * 0.5,
            0.0,
            (pts[i0].1 + pts[i1].1) * 0.5 - (ref_pts[i0].1 + ref_pts[i1].1) * 0.5,
        ];
        let flip = norm[0] * out_dir[0] + norm[2] * out_dir[2] < 0.0;
        let faces = (0..n - 1).map(|i| {
            Face::quad(if flip {
                [i, n + i, n + i + 1, i + 1]
            } else {
                [i, i + 1, n + i + 1, n + i]
            })
        });
        b.surface(rgb, &verts, faces);
    };

    add_skin(b, outer, inner);
    add_skin(b, inner, outer);

    let inside = [cx, cy, cz];
    b.convex_face(
        rgb,
        [
            [outer[0].0, y0, outer[0].1],
            [inner[0].0, y0, inner[0].1],
            [inner[0].0, y1, inner[0].1],
            [outer[0].0, y1, outer[0].1],
        ],
        inside,
    );
    b.convex_face(
        rgb,
        [
            [outer[n - 1].0, y0, outer[n - 1].1],
            [outer[n - 1].0, y1, outer[n - 1].1],
            [inner[n - 1].0, y1, inner[n - 1].1],
            [inner[n - 1].0, y0, inner[n - 1].1],
        ],
        inside,
    );

    for &(ys, ny_sign) in &[(y0, -1.0_f64), (y1, 1.0_f64)] {
        let mut verts = Vec::with_capacity(2 * n);
        for &(x, z) in outer {
            verts.push([x, ys, z]);
        }
        for &(x, z) in inner {
            verts.push([x, ys, z]);
        }
        let faces = (0..n - 1).map(|i| {
            let p0 = verts[i];
            let p1 = verts[i + 1];
            let p2 = verts[n + i + 1];
            let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let ny = u[2] * v[0] - u[0] * v[2];
            Face::quad(if ny * ny_sign >= 0.0 {
                [i, i + 1, n + i + 1, n + i]
            } else {
                [i, n + i, n + i + 1, i + 1]
            })
        });
        b.surface(rgb, &verts, faces);
    }
}

/// Fila de la tabla `rows` (`[x, a, b, ...]`) en `x`: cada columna por una
/// cúbica monótona (suave, sin pasar de sus puntos).
fn row<const K: usize>(rows: &[[f64; K]], x: f64) -> [f64; K] {
    let mut out = [x; K];
    for (col, value) in out.iter_mut().enumerate().skip(1) {
        let points: Vec<[f64; 2]> = rows.iter().map(|r| [r[0], r[col]]).collect();
        *value = super::curves::monotone(&points, x);
    }
    out
}

/// Placa plana de contorno convexo `xz` (en el plano lateral) entre `y[0]` e
/// `y[1]`, con el contorno redondeado en `steps` tramos por lado (1: vivo).
fn plate(b: &mut Builder, rgb: [u8; 3], xz: &[[f64; 2]], y: [f64; 2], steps: usize) {
    let outline = super::curves::closed(xz, steps < 2, steps.max(1));
    let ring: Vec<Point3> = outline.iter().map(|p| [p[0], y[0], p[1]]).collect();
    b.prism(rgb, &ring, [0.0, y[1] - y[0], 0.0]);
}

/// Superficie de revolución alrededor del eje Y por (`xc`, `zc`): el perfil
/// abierto `profile` (`[y, radio]`) en `n` meridianos. Sus caras miran lejos
/// de `core` (un punto `[y, radio]` dentro del perfil) y los paralelos
/// `lines` quedan visibles. Los meridianos de 0°, 90°, 180° y 270° caen
/// exactos: el radio mayor toca el suelo y el largo sin redondeo.
fn revolve(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, zc): (f64, f64),
    profile: &[[f64; 2]],
    n: usize,
    core: [f64; 2],
    lines: &[usize],
) {
    let quarter = n / 4;
    let point = |p: [f64; 2], k: usize| -> Point3 {
        let (s, c) = if n.is_multiple_of(4) && k.is_multiple_of(quarter) {
            match (k / quarter) % 4 {
                0 => (0.0, 1.0),
                1 => (1.0, 0.0),
                2 => (0.0, -1.0),
                _ => (-1.0, 0.0),
            }
        } else {
            (TAU * k as f64 / n as f64).sin_cos()
        };
        [xc + p[1] * c, p[0], (zc + p[1] * s).max(0.0)]
    };
    for i in 0..profile.len().saturating_sub(1) {
        let (li, lo) = (lines.contains(&i), lines.contains(&(i + 1)));
        for k in 0..n {
            let j = (k + 1) % n;
            let q = [
                point(profile[i], k),
                point(profile[i], j),
                point(profile[i + 1], j),
                point(profile[i + 1], k),
            ];
            let (s, c) = (TAU * (k as f64 + 0.5) / n as f64).sin_cos();
            let inside = [xc + core[1] * c, core[0], zc + core[1] * s];
            if super::facing(&q, inside) >= 0.0 {
                b.polygon_with_lines(rgb, &q, &[li, false, lo, false], 0);
            } else {
                b.polygon_with_lines(rgb, &[q[3], q[2], q[1], q[0]], &[lo, false, li, false], 0);
            }
        }
    }
}

/// Sólido de seis caras planas: la base `p[0..4]` y el techo `p[4..8]`, cada
/// `p[4 + i]` sobre `p[i]`.
fn hexa(b: &mut Builder, rgb: [u8; 3], p: [Point3; 8]) {
    let inside = average(&p);
    for q in [
        [p[0], p[1], p[2], p[3]],
        [p[4], p[5], p[6], p[7]],
        [p[0], p[1], p[5], p[4]],
        [p[1], p[2], p[6], p[5]],
        [p[2], p[3], p[7], p[6]],
        [p[3], p[0], p[4], p[7]],
    ] {
        b.convex_face(rgb, q, inside);
    }
}

/// Barra recta de sección rectangular de `a` a `e`: ancho `w[0]` en `a` y
/// `w[1]` en `e`, perpendicular a `refax`, y espesor `d` a lo largo de él.
fn rect_bar(
    b: &mut Builder,
    rgb: [u8; 3],
    a: Point3,
    e: Point3,
    w: [f64; 2],
    d: f64,
    refax: Point3,
) {
    let t = unit(sub(e, a));
    let u = unit(cross(t, refax));
    let v = cross(t, u);
    let corner = |p: Point3, half: f64, su: f64, sv: f64| {
        add(p, add(mul(u, su * half), mul(v, sv * d * 0.5)))
    };
    let (ha, he) = (w[0] * 0.5, w[1] * 0.5);
    hexa(
        b,
        rgb,
        [
            corner(a, ha, -1.0, -1.0),
            corner(a, ha, 1.0, -1.0),
            corner(e, he, 1.0, -1.0),
            corner(e, he, -1.0, -1.0),
            corner(a, ha, -1.0, 1.0),
            corner(a, ha, 1.0, 1.0),
            corner(e, he, 1.0, 1.0),
            corner(e, he, -1.0, 1.0),
        ],
    );
}

// ===========================================================================
// YAMAHA NEW MT-03: PIEZAS PROPIAS (solo las usa `build_yamaha_mt03`)
// ===========================================================================

/// Celeste de la franja «MT-03» de las tomas laterales, suavizado.
const MT03_CYAN: [u8; 3] = [128, 192, 224];

/// Curva suave por los puntos `ctrl` (Catmull-Rom uniforme) con `per` tramos
/// entre dos de ellos: pasa por todos.
fn mt03_spline(ctrl: &[Point3], per: usize) -> Vec<Point3> {
    let n = ctrl.len();
    if n < 3 || per < 2 {
        return ctrl.to_vec();
    }
    let mut out = Vec::with_capacity((n - 1) * per + 1);
    for i in 0..n - 1 {
        let (p1, p2) = (ctrl[i], ctrl[i + 1]);
        let p0 = if i == 0 {
            add(p1, sub(p1, p2))
        } else {
            ctrl[i - 1]
        };
        let p3 = if i + 2 < n {
            ctrl[i + 2]
        } else {
            add(p2, sub(p2, p1))
        };
        for s in 0..per {
            let t = s as f64 / per as f64;
            let (t2, t3) = (t * t, t * t * t);
            out.push(std::array::from_fn(|k| {
                0.5 * (2.0 * p1[k]
                    + (p2[k] - p0[k]) * t
                    + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2
                    + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t3)
            }));
        }
    }
    out.push(ctrl[n - 1]);
    out
}

/// Tubo liso por los puntos `path` (radio `radius[i]` en cada uno) con tapas
/// en los extremos. `refax` orienta las secciones: con `lines`, las dos
/// generatrices perpendiculares a `refax` (el contorno del tubo mirado a lo
/// largo de `refax`; de lado si es Y) quedan como líneas visibles.
fn mt03_pipe(
    b: &mut Builder,
    rgb: [u8; 3],
    path: &[Point3],
    radius: &[f64],
    sides: usize,
    lines: bool,
    refax: Point3,
) {
    let m = path.len();
    if m < 2 || radius.len() != m {
        return;
    }
    let n = sides.max(6);
    let rings: Vec<Vec<Point3>> = (0..m)
        .map(|i| {
            let t = unit(sub(path[(i + 1).min(m - 1)], path[i.saturating_sub(1)]));
            let mut u = cross(t, refax);
            if dot(u, u) < 0.04 {
                u = cross(t, [1.0, 0.0, 0.0]);
            }
            let u = unit(u);
            let v = cross(t, u);
            (0..n)
                .map(|k| {
                    let (s, c) = (TAU * k as f64 / n as f64).sin_cos();
                    add(path[i], add(mul(u, radius[i] * c), mul(v, radius[i] * s)))
                })
                .collect()
        })
        .collect();
    for i in 0..m - 1 {
        let (a, c) = (&rings[i], &rings[i + 1]);
        for k in 0..n {
            let j = (k + 1) % n;
            let line = lines && (j == 0 || j == n / 2);
            b.polygon_with_lines(
                rgb,
                &[a[k], a[j], c[j], c[k]],
                &[false, line, false, false],
                0,
            );
        }
    }
    b.cap(rgb, &rings[0], true);
    b.cap(rgb, &rings[m - 1], false);
}

/// Tubo recto de `a` a `e` (contorno lateral visible si `lines`); los
/// delgados, de ocho lados.
fn mt03_tube(b: &mut Builder, rgb: [u8; 3], a: Point3, e: Point3, r: f64, lines: bool) {
    let sides = if r < 0.015 { 8 } else { 10 };
    mt03_pipe(b, rgb, &[a, e], &[r, r], sides, lines, [0.0, 1.0, 0.0]);
}

/// Panel de contorno convexo `xz` con la cara interior en `y_in` y la
/// exterior en el plano `y = y0 + gx (x - x0) + gz (z - z0)` (`plane` es
/// `[y0, x0, z0, gx, gz]`): una placa que se inclina hacia el estanque.
fn mt03_shell(
    b: &mut Builder,
    rgb: [u8; 3],
    xz: &[[f64; 2]],
    y_in: f64,
    plane: [f64; 5],
    steps: usize,
) {
    let outline = super::curves::closed(xz, steps < 2, steps.max(1));
    let outer_y =
        |q: &[f64; 2]| plane[0] + plane[3] * (q[0] - plane[1]) + plane[4] * (q[1] - plane[2]);
    let inner: Vec<Point3> = outline.iter().map(|q| [q[0], y_in, q[1]]).collect();
    let outer: Vec<Point3> = outline.iter().map(|q| [q[0], outer_y(q), q[1]]).collect();
    mt03_loft(b, rgb, &[inner, outer], &[], [Some(rgb), Some(rgb)]);
}

/// Superficie lisa por las secciones cerradas `rings` (el mismo número de
/// puntos y el mismo sentido en todas), con las generatrices `lines` visibles
/// y, si se dan, tapas planas del color indicado en el primer y el último
/// anillo.
fn mt03_loft(
    b: &mut Builder,
    rgb: [u8; 3],
    rings: &[Vec<Point3>],
    lines: &[usize],
    caps: [Option<[u8; 3]>; 2],
) {
    let m = rings.len();
    if m < 2 {
        return;
    }
    let n = rings[0].len();
    let middle = mix(average(&rings[0]), average(&rings[1]), 0.5);
    let flip = super::facing(
        &[rings[0][0], rings[0][1], rings[1][1], rings[1][0]],
        middle,
    ) < 0.0;
    for s in 0..m - 1 {
        let (a, c) = (&rings[s], &rings[s + 1]);
        for k in 0..n {
            let j = (k + 1) % n;
            if flip {
                b.polygon_with_lines(
                    rgb,
                    &[a[k], c[k], c[j], a[j]],
                    &[lines.contains(&k), false, false, false],
                    0,
                );
            } else {
                b.polygon_with_lines(
                    rgb,
                    &[a[k], a[j], c[j], c[k]],
                    &[false, lines.contains(&j), false, false],
                    0,
                );
            }
        }
    }
    for (end, next, cap) in [(0, 1, caps[0]), (m - 1, m - 2, caps[1])] {
        if let Some(cap_rgb) = cap {
            let ring = &rings[end];
            b.cap(
                cap_rgb,
                ring,
                super::facing(ring, average(&rings[next])) < 0.0,
            );
        }
    }
}

/// Estaciones equiespaciadas de `x0` a `x1`, a no más de `step`.
fn mt03_stations(x0: f64, x1: f64, step: f64) -> Vec<f64> {
    let n = ((x1 - x0) / step).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| x0 + (x1 - x0) * i as f64 / n as f64)
        .collect()
}

/// Sección cerrada en el plano `x`: la curva suave por los puntos `yz`.
fn mt03_section(x: f64, yz: &[[f64; 2]], steps: usize) -> Vec<Point3> {
    super::curves::closed(yz, false, steps)
        .into_iter()
        .map(|p| [x, p[0], p[1]])
        .collect()
}

/// Anillo plano con espesor (disco de freno, corona) entre los radios `r` y
/// el ancho `y`, alrededor del eje de la rueda.
fn mt03_annulus(b: &mut Builder, rgb: [u8; 3], c: (f64, f64), r: [f64; 2], y: [f64; 2]) {
    revolve(
        b,
        rgb,
        c,
        &[
            [y[0], r[1]],
            [y[1], r[1]],
            [y[1], r[0]],
            [y[0], r[0]],
            [y[0], r[1]],
        ],
        24,
        [(y[0] + y[1]) * 0.5, (r[0] + r[1]) * 0.5],
        &[],
    );
}

/// Bloque de un cáliper de freno sobre el disco: en el ángulo `a` (desde
/// atrás hacia arriba) y el radio `rho` del eje de la rueda, entre `y[0]` e
/// `y[1]`.
fn mt03_caliper(b: &mut Builder, rgb: [u8; 3], c: (f64, f64), a: f64, rho: f64, y: [f64; 2]) {
    let (s, co) = a.sin_cos();
    let centre = |dt: f64, dr: f64, yy: f64| -> Point3 {
        [
            c.0 + (rho + dr) * co - dt * s,
            yy,
            c.1 + (rho + dr) * s + dt * co,
        ]
    };
    let (t, r) = (0.046, 0.026);
    hexa(
        b,
        rgb,
        [
            centre(-t, -r, y[0]),
            centre(t, -r, y[0]),
            centre(t, r, y[0]),
            centre(-t, r, y[0]),
            centre(-t, -r, y[1]),
            centre(t, -r, y[1]),
            centre(t, r, y[1]),
            centre(-t, r, y[1]),
        ],
    );
}

/// Rueda de la MT-03: neumático radial de corona redonda (toca el suelo y el
/// largo exactos), llanta de aleación de cinco rayos en Y (diez brazos hasta
/// el aro), maza, disco de freno con su cáliper a la derecha (−Y) y, atrás, la
/// corona de la cadena a la izquierda (+Y).
fn mt03_wheel(b: &mut Builder, w: Wheel, col: MotoColors, front: bool) {
    let (xc, r) = (w.x, w.radius);
    let c = (xc, r);
    let yc = (w.left + w.right) * 0.5;
    let hw = (w.right - w.left) * 0.5;
    let n = 40;
    // Neumático: la pestaña de la llanta de 17" está a 0,226 m del eje.
    let rj = 0.226_f64.min(r * 0.8);
    let hr = hw * 0.70;
    let tyre = [
        [yc - hr, rj],
        [yc - hw, rj + 0.42 * (r - rj)],
        [yc - 0.72 * hw, r - 0.17 * (r - rj)],
        [yc, r],
        [yc + 0.72 * hw, r - 0.17 * (r - rj)],
        [yc + hw, rj + 0.42 * (r - rj)],
        [yc + hr, rj],
    ];
    revolve(b, col.trim, c, &tyre, n, [yc, (r + rj) * 0.5], &[3]);
    // Llanta: pestañas y garganta.
    let rl = rj - 0.014;
    let rim = [[yc + hr, rj], [yc + hr, rl], [yc - hr, rl], [yc - hr, rj]];
    revolve(b, col.paint, c, &rim, n, [yc, rj - 0.004], &[]);
    // Cinco rayos en Y: cada uno se abre junto a la maza en dos brazos que
    // llegan al aro (diez apoyos).
    let polar = |rho: f64, a: f64, y: f64| -> Point3 { [xc + rho * a.cos(), y, r + rho * a.sin()] };
    let y_axis = [0.0, 1.0, 0.0];
    let (r_hub, r_end) = (0.050, rl - 0.004);
    for k in 0..5 {
        let a = FRAC_PI_2 + TAU * k as f64 / 5.0;
        for side in [-1.0_f64, 1.0] {
            rect_bar(
                b,
                col.paint,
                polar(r_hub * 0.85, a + side * 0.10, yc),
                polar(r_end, a + side * 0.28, yc),
                [0.020, 0.018],
                0.020,
                y_axis,
            );
        }
    }
    let hub = if front { 0.046 } else { 0.058 };
    mt03_pipe(
        b,
        col.paint,
        &[[xc, yc - hub, r], [xc, yc + hub, r]],
        &[r_hub, r_hub],
        10,
        false,
        [1.0, 0.0, 0.0],
    );
    // Disco de freno a la derecha con su soporte flotante y su cáliper.
    let (disc, y_disc) = if front {
        ([0.098, 0.149_f64.min(r * 0.6)], [yc - 0.067, yc - 0.062])
    } else {
        ([0.070, 0.110_f64.min(r * 0.5)], [yc - 0.080, yc - 0.075])
    };
    mt03_annulus(b, col.chrome, c, disc, y_disc);
    for k in 0..5 {
        let a = 0.3 + TAU * k as f64 / 5.0;
        rect_bar(
            b,
            col.trim,
            polar(r_hub * 0.9, a, y_disc[1] + 0.003),
            polar(disc[0] + 0.006, a + 0.22, y_disc[1] + 0.003),
            [0.016, 0.014],
            0.006,
            y_axis,
        );
    }
    if front {
        mt03_caliper(
            b,
            col.trim,
            c,
            0.62,
            disc[1] - 0.022,
            [yc - 0.090, yc - 0.044],
        );
    } else {
        // Corona de la cadena a la izquierda.
        mt03_annulus(b, col.steel, c, [0.060, 0.108], [yc + 0.074, yc + 0.079]);
    }
}

fn build_yamaha_mt03(b: &mut Builder, c: &Ctx, col: MotoColors) {
    let l = c.l; // 2,090 m
    let h = c.h; // 1,075 m (ficha europea, sin espejos)
    let half = c.half(); // extremos del manubrio
    let scale_l = l / 2.090;
    let scale_h = h / 1.075;
    let sx = |x: f64| x * scale_l;
    let sz = |z: f64| z * scale_h;
    let p = |x: f64, y: f64, z: f64| -> Point3 { [sx(x), y, sz(z)] };
    let xz =
        |pts: &[[f64; 2]]| -> Vec<[f64; 2]> { pts.iter().map(|q| [sx(q[0]), sz(q[1])]).collect() };
    // Segundo color de la ficha (`livery`): gris azulado mate de la máscara,
    // el tapabarros y los paneles de las tomas.
    let matte = col.white;
    let y_axis = [0.0, 1.0, 0.0];
    let x_axis = [1.0, 0.0, 0.0];
    let z_axis = [0.0, 0.0, 1.0];

    let fw = c.wheels.first().copied().unwrap_or(Wheel {
        x: sx(0.293),
        radius: 0.293,
        left: -0.055,
        right: 0.055,
    });
    let rw = c.wheels.get(1).copied().unwrap_or(Wheel {
        x: sx(1.673),
        radius: 0.314,
        left: -0.070,
        right: 0.070,
    });
    let (xf, rf, xr, rr) = (fw.x, fw.radius, rw.x, rw.radius);

    // =========================================================================
    // 1. RUEDAS DE 17": 110/70 R17 Y 140/70 R17, LLANTAS DE CINCO RAYOS EN Y
    // =========================================================================
    mt03_wheel(b, fw, col, true);
    mt03_wheel(b, rw, col, false);

    // =========================================================================
    // 2. HORQUILLA INVERTIDA, TIJAS, MANUBRIO, TABLERO
    // =========================================================================
    // La horquilla se inclina 20° desde la vertical (la ficha publica 25° de
    // lanzamiento del eje).
    let rake = 20.0_f64.to_radians();
    let (rs, rc) = rake.sin_cos();
    let fork = |s: f64, back: f64, y: f64| -> Point3 {
        let s = s * scale_h;
        [xf + 0.016 + s * rs + back * rc, y, rf + s * rc - back * rs]
    };
    for sy in [-1.0_f64, 1.0] {
        let y = sy * 0.093;
        mt03_tube(
            b,
            col.trim,
            fork(-0.035, 0.0, y),
            fork(0.10, 0.0, y),
            0.023,
            true,
        );
        mt03_tube(
            b,
            col.chrome,
            fork(0.10, 0.0, y),
            fork(0.24, 0.0, y),
            0.0185,
            true,
        );
        mt03_tube(
            b,
            col.trim,
            fork(0.24, 0.0, y),
            fork(0.712, 0.0, y),
            0.026,
            true,
        );
    }
    mt03_pipe(
        b,
        col.steel,
        &[[xf, -0.118, rf], [xf, 0.118, rf]],
        &[0.010, 0.010],
        10,
        false,
        x_axis,
    );
    for (s0, s1) in [(0.490, 0.525), (0.672, 0.696)] {
        let corner = fork;
        hexa(
            b,
            col.trim,
            [
                corner(s0, -0.012, -0.118),
                corner(s0, 0.075, -0.118),
                corner(s0, 0.075, 0.118),
                corner(s0, -0.012, 0.118),
                corner(s1, -0.012, -0.118),
                corner(s1, 0.075, -0.118),
                corner(s1, 0.075, 0.118),
                corner(s1, -0.012, 0.118),
            ],
        );
    }

    // Manubrio cónico negro sobre dos torretas; los contrapesos llegan justo
    // al ancho total (eje Y puro: su tapa cae en y = ±half).
    let top = fork(0.696, 0.050, 0.0);
    for sy in [-1.0_f64, 1.0] {
        mt03_pipe(
            b,
            col.trim,
            &[[top[0], sy * 0.045, top[2]], p(0.598, sy * 0.045, 0.986)],
            &[0.015, 0.015],
            10,
            false,
            x_axis,
        );
    }
    let bar_ctrl: Vec<Point3> = [
        (0.645, -0.245, 1.020),
        (0.618, -0.185, 1.006),
        (0.600, -0.100, 0.994),
        (0.598, 0.0, 0.990),
        (0.600, 0.100, 0.994),
        (0.618, 0.185, 1.006),
        (0.645, 0.245, 1.020),
    ]
    .iter()
    .map(|&(x, y, z)| p(x, y, z))
    .collect();
    let bar = mt03_spline(&bar_ctrl, 2);
    let bar_r = vec![0.0125; bar.len()];
    mt03_pipe(b, col.trim, &bar, &bar_r, 10, false, z_axis);
    for sy in [-1.0_f64, 1.0] {
        let grip0 = p(0.645, sy * 0.245, 1.020);
        let grip1 = p(0.690, sy * 0.345, 1.030);
        mt03_pipe(
            b,
            col.trim,
            &[grip0, grip1],
            &[0.017, 0.017],
            12,
            false,
            z_axis,
        );
        mt03_pipe(
            b,
            col.steel,
            &[grip1, [grip1[0], sy * half, grip1[2]]],
            &[0.0145, 0.0145],
            12,
            false,
            z_axis,
        );
        // Comandos de luces y bocina junto al puño, y manetas de freno y embrague.
        let (y0, y1) = (sy * 0.214, sy * 0.248);
        b.cuboid(
            col.trim,
            [sx(0.626), sx(0.668)],
            [y0.min(y1), y0.max(y1)],
            [sz(1.002), sz(1.040)],
        );
        rect_bar(
            b,
            col.steel,
            p(0.634, sy * 0.232, 1.014),
            p(0.608, sy * 0.340, 1.004),
            [0.016, 0.013],
            0.007,
            x_axis,
        );
    }
    // Depósito del freno delantero (derecha): su tapa es la altura total.
    mt03_pipe(
        b,
        col.trim,
        &[p(0.622, -0.154, 0.996), p(0.630, -0.154, 1.030)],
        &[0.008, 0.008],
        8,
        false,
        y_axis,
    );
    b.cuboid(
        col.trim,
        [sx(0.614), sx(0.652)],
        [-0.173, -0.135],
        [h - sz(0.045), h],
    );
    // Tablero LCD inclinado hacia el piloto.
    let (ns, nc) = 35.0_f64.to_radians().sin_cos();
    let normal = [nc, 0.0, ns];
    let upward = [-ns, 0.0, nc];
    let screen = p(0.546, 0.0, 1.008);
    let dash = |depth: f64, up: f64, y: f64| -> Point3 {
        add(
            screen,
            add(mul(normal, depth), add(mul(upward, up), [0.0, y, 0.0])),
        )
    };
    hexa(
        b,
        col.trim,
        [
            dash(-0.034, -0.036, -0.070),
            dash(-0.034, -0.036, 0.070),
            dash(-0.034, 0.036, 0.070),
            dash(-0.034, 0.036, -0.070),
            dash(0.0, -0.036, -0.070),
            dash(0.0, -0.036, 0.070),
            dash(0.0, 0.036, 0.070),
            dash(0.0, 0.036, -0.070),
        ],
    );
    hexa(
        b,
        col.glass,
        [
            dash(-0.002, -0.026, -0.054),
            dash(-0.002, -0.026, 0.054),
            dash(-0.002, 0.027, 0.054),
            dash(-0.002, 0.027, -0.054),
            dash(0.003, -0.026, -0.054),
            dash(0.003, -0.026, 0.054),
            dash(0.003, 0.027, 0.054),
            dash(0.003, 0.027, -0.054),
        ],
    );

    // =========================================================================
    // 3. MÁSCARA «TWIN-EYE»: DOS CEJAS LED Y PROYECTOR CENTRAL
    // =========================================================================
    // [x, z bajo, z alto, semiancho arriba, semiancho abajo]
    let mask_rows = [
        [0.395, 0.866, 0.906, 0.014, 0.008],
        [0.410, 0.852, 0.936, 0.046, 0.020],
        [0.432, 0.842, 0.962, 0.072, 0.030],
        [0.460, 0.836, 0.982, 0.088, 0.036],
        [0.495, 0.834, 0.992, 0.094, 0.040],
        [0.530, 0.840, 0.986, 0.088, 0.042],
    ];
    // Sección facetada: fondo, flanco bajo (donde van las cejas), flanco
    // alto y lomo; sus quiebres son aristas vivas.
    let mask_section = |x: f64| -> [[f64; 2]; 7] {
        let [_, zb, zt, ht, hb] = row(&mask_rows, x);
        let zm = zb + 0.55 * (zt - zb);
        [
            [0.0, zb],
            [hb, zb + 0.15 * (zt - zb)],
            [ht, zm],
            [0.9 * ht, zt],
            [-0.9 * ht, zt],
            [-ht, zm],
            [-hb, zb + 0.15 * (zt - zb)],
        ]
    };
    let mask: Vec<Vec<Point3>> = mt03_stations(0.395, 0.530, 0.015)
        .into_iter()
        .map(|x| mask_section(x).iter().map(|q| p(x, q[0], q[1])).collect())
        .collect();
    mt03_loft(b, matte, &mask, &[2, 3, 4, 5], [Some(matte), Some(matte)]);
    for sy in [-1.0_f64, 1.0] {
        // Ceja LED: franja delgada en el flanco bajo de la máscara, apenas
        // por fuera de su superficie.
        let eye = |x: f64, t: f64, out: f64| -> Point3 {
            let q = mask_section(x);
            let (lo, hi) = (q[1], q[2]);
            let (dy, dz) = (hi[0] - lo[0], hi[1] - lo[1]);
            let len = dy.hypot(dz).max(1e-9);
            p(
                x,
                sy * (lo[0] + dy * t + dz / len * out),
                lo[1] + dz * t - dy / len * out,
            )
        };
        hexa(
            b,
            col.headlamp,
            [
                eye(0.412, 0.40, -0.002),
                eye(0.452, 0.40, -0.002),
                eye(0.452, 0.70, -0.002),
                eye(0.412, 0.70, -0.002),
                eye(0.412, 0.40, 0.003),
                eye(0.452, 0.40, 0.003),
                eye(0.452, 0.70, 0.003),
                eye(0.412, 0.70, 0.003),
            ],
        );
    }
    // Cuerpo negro bajo la máscara con el proyector LED redondo.
    hexa(
        b,
        col.trim,
        [
            p(0.436, -0.036, 0.768),
            p(0.500, -0.050, 0.768),
            p(0.500, 0.050, 0.768),
            p(0.436, 0.036, 0.768),
            p(0.426, -0.040, 0.842),
            p(0.500, -0.054, 0.842),
            p(0.500, 0.054, 0.842),
            p(0.426, 0.040, 0.842),
        ],
    );
    mt03_tube(
        b,
        col.trim,
        p(0.418, 0.0, 0.795),
        p(0.440, 0.0, 0.795),
        0.031,
        false,
    );
    mt03_tube(
        b,
        col.headlamp,
        p(0.412, 0.0, 0.795),
        p(0.420, 0.0, 0.795),
        0.024,
        false,
    );

    // =========================================================================
    // 4. ESTANQUE DE 14 L, TOMAS DE AIRE LATERALES Y CUBIERTAS DEL RADIADOR
    // =========================================================================
    // [x, z bajo, z alto, semiancho del hombro]
    let tank_rows = [
        [0.665, 0.860, 0.952, 0.105],
        [0.700, 0.820, 0.978, 0.150],
        [0.760, 0.770, 0.994, 0.178],
        [0.840, 0.715, 0.998, 0.186],
        [0.920, 0.665, 0.986, 0.180],
        [0.990, 0.630, 0.950, 0.160],
        [1.040, 0.615, 0.905, 0.138],
        [1.085, 0.640, 0.860, 0.115],
        [1.105, 0.700, 0.835, 0.095],
    ];
    let tank: Vec<Vec<Point3>> = mt03_stations(0.665, 1.105, 0.034)
        .into_iter()
        .map(|x| {
            let [_, zb, zt, hw] = row(&tank_rows, x);
            let zs = zt - 0.075;
            let zm = (zb + zs) * 0.5;
            mt03_section(
                sx(x),
                &[
                    [0.0, sz(zb)],
                    [0.62 * hw, sz(zb + 0.012)],
                    [0.86 * hw, sz(zm)],
                    [hw, sz(zs)],
                    [0.72 * hw, sz(zt - 0.018)],
                    [0.0, sz(zt)],
                    [-0.72 * hw, sz(zt - 0.018)],
                    [-hw, sz(zs)],
                    [-0.86 * hw, sz(zm)],
                    [-0.62 * hw, sz(zb + 0.012)],
                ],
                2,
            )
        })
        .collect();
    mt03_loft(
        b,
        col.paint,
        &tank,
        &[6, 10, 14],
        [Some(col.paint), Some(col.paint)],
    );

    for sy in [-1.0_f64, 1.0] {
        let ys = |lo: f64, hi: f64| -> [f64; 2] {
            let (lo, hi) = (sy * lo, sy * hi);
            [lo.min(hi), lo.max(hi)]
        };
        // Panel gris mate de la toma (inclinado hacia el estanque), su boca
        // negra, el ala azul que la corona, la franja azul trasera y la
        // franja celeste «MT-03».
        let lean = |y0: f64| [sy * y0, sx(0.550), sz(0.700), -sy * 0.13, -sy * 0.05];
        let panel = xz(&[
            [0.566, 0.935],
            [0.538, 0.712],
            [0.620, 0.676],
            [0.700, 0.668],
            [0.780, 0.760],
            [0.818, 0.862],
        ]);
        mt03_shell(b, col.trim, &panel, sy * 0.120, lean(0.202), 2);
        mt03_shell(b, matte, &panel, sy * 0.196, lean(0.214), 2);
        mt03_shell(
            b,
            col.paint,
            &xz(&[
                [0.560, 0.926],
                [0.818, 0.854],
                [0.842, 0.884],
                [0.582, 0.962],
            ]),
            sy * 0.120,
            lean(0.219),
            1,
        );
        mt03_shell(
            b,
            col.paint,
            &xz(&[
                [0.700, 0.660],
                [0.742, 0.648],
                [0.852, 0.858],
                [0.815, 0.866],
            ]),
            sy * 0.120,
            lean(0.218),
            1,
        );
        mt03_shell(
            b,
            MT03_CYAN,
            &xz(&[
                [0.556, 0.738],
                [0.782, 0.798],
                [0.786, 0.814],
                [0.560, 0.754],
            ]),
            sy * 0.150,
            lean(0.2155),
            1,
        );
        // Cubierta negra del radiador bajo la toma.
        plate(
            b,
            col.trim,
            &xz(&[
                [0.548, 0.712],
                [0.570, 0.640],
                [0.640, 0.525],
                [0.700, 0.515],
                [0.735, 0.600],
                [0.700, 0.668],
            ]),
            ys(0.168, 0.178),
            2,
        );
    }
    // Radiador entre las cubiertas.
    plate(
        b,
        col.trim,
        &xz(&[
            [0.600, 0.730],
            [0.628, 0.470],
            [0.660, 0.470],
            [0.634, 0.735],
        ]),
        [-0.168, 0.168],
        1,
    );

    // =========================================================================
    // 5. CHASIS DIAMANTE A LA VISTA, MOTOR BICILÍNDRICO Y ESCAPE
    // =========================================================================
    // Pipa de dirección.
    mt03_tube(
        b,
        col.trim,
        fork(0.44, 0.060, 0.0),
        fork(0.70, 0.060, 0.0),
        0.028,
        false,
    );
    for sy in [-1.0_f64, 1.0] {
        // Larguero principal: de la pipa de dirección al eje del basculante.
        let spar: Vec<Point3> = [
            (0.605, 0.060, 0.870),
            (0.760, 0.110, 0.790),
            (0.900, 0.118, 0.660),
            (1.030, 0.118, 0.540),
            (1.090, 0.112, 0.470),
        ]
        .iter()
        .map(|&(x, y, z)| p(x, sy * y, z))
        .collect();
        let spar = mt03_spline(&spar, 3);
        let spar_r = vec![0.019; spar.len()];
        mt03_pipe(b, col.trim, &spar, &spar_r, 10, true, y_axis);
        // Placas del eje del basculante.
        let ys = |lo: f64, hi: f64| -> [f64; 2] {
            let (lo, hi) = (sy * lo, sy * hi);
            [lo.min(hi), lo.max(hi)]
        };
        plate(
            b,
            col.trim,
            &xz(&[
                [1.000, 0.470],
                [1.040, 0.300],
                [1.120, 0.280],
                [1.165, 0.400],
                [1.130, 0.600],
                [1.030, 0.610],
            ]),
            ys(0.100, 0.122),
            2,
        );
        // Subchasis: largueros bajo el asiento y tirantes inferiores.
        mt03_tube(
            b,
            col.trim,
            p(1.050, sy * 0.085, 0.770),
            p(1.840, sy * 0.058, 0.870),
            0.012,
            true,
        );
        mt03_tube(
            b,
            col.trim,
            p(1.110, sy * 0.112, 0.590),
            p(1.540, sy * 0.085, 0.820),
            0.013,
            true,
        );
        // Tapa lateral negra bajo el asiento del piloto.
        plate(
            b,
            col.trim,
            &xz(&[
                [1.060, 0.760],
                [1.110, 0.620],
                [1.250, 0.660],
                [1.430, 0.790],
                [1.400, 0.830],
                [1.100, 0.800],
            ]),
            ys(0.098, 0.110),
            2,
        );
        // Estriberas del piloto con su talonera de aluminio y del pasajero
        // con su soporte.
        mt03_pipe(
            b,
            col.trim,
            &[p(1.095, sy * 0.122, 0.330), p(1.095, sy * 0.205, 0.330)],
            &[0.012, 0.012],
            8,
            false,
            z_axis,
        );
        plate(
            b,
            col.chrome,
            &xz(&[
                [1.015, 0.360],
                [1.110, 0.350],
                [1.135, 0.480],
                [1.060, 0.515],
            ]),
            ys(0.122, 0.128),
            2,
        );
        plate(
            b,
            col.trim,
            &xz(&[
                [1.440, 0.805],
                [1.545, 0.805],
                [1.558, 0.560],
                [1.515, 0.545],
            ]),
            ys(0.100, 0.110),
            1,
        );
        mt03_pipe(
            b,
            col.trim,
            &[p(1.535, sy * 0.108, 0.555), p(1.535, sy * 0.185, 0.555)],
            &[0.011, 0.011],
            8,
            false,
            z_axis,
        );
    }
    mt03_pipe(
        b,
        col.steel,
        &[p(1.100, -0.128, 0.420), p(1.100, 0.128, 0.420)],
        &[0.016, 0.016],
        10,
        false,
        x_axis,
    );

    // Motor de 321 cm³: cárter, cilindros inclinados, culata y tapas.
    plate(
        b,
        col.steel,
        &xz(&[
            [0.700, 0.300],
            [0.745, 0.215],
            [0.880, 0.180],
            [1.040, 0.195],
            [1.105, 0.270],
            [1.110, 0.420],
            [1.020, 0.500],
            [0.860, 0.500],
            [0.720, 0.450],
        ]),
        [-0.125, 0.125],
        2,
    );
    plate(
        b,
        col.trim,
        &xz(&[
            [0.700, 0.440],
            [0.880, 0.480],
            [0.850, 0.640],
            [0.650, 0.600],
        ]),
        [-0.112, 0.112],
        1,
    );
    plate(
        b,
        col.steel,
        &xz(&[
            [0.650, 0.600],
            [0.850, 0.640],
            [0.835, 0.700],
            [0.630, 0.665],
        ]),
        [-0.105, 0.105],
        1,
    );
    mt03_pipe(
        b,
        col.trim,
        &[p(0.880, 0.120, 0.330), p(0.880, 0.150, 0.330)],
        &[0.075, 0.075],
        18,
        false,
        x_axis,
    );
    mt03_pipe(
        b,
        col.trim,
        &[p(0.900, -0.120, 0.335), p(0.900, -0.152, 0.335)],
        &[0.085, 0.085],
        18,
        false,
        x_axis,
    );
    // Precámara del escape bajo el motor (despeje 0,160 m).
    plate(
        b,
        col.trim,
        &xz(&[
            [0.700, 0.230],
            [0.760, 0.165],
            [1.020, 0.160],
            [1.070, 0.215],
            [1.000, 0.250],
            [0.760, 0.255],
        ]),
        [-0.110, 0.110],
        2,
    );
    // Dos colectores negros que bajan por delante del motor.
    for sy in [-1.0_f64, 1.0] {
        let header: Vec<Point3> = [
            (0.655, 0.040, 0.610),
            (0.626, 0.044, 0.520),
            (0.628, 0.046, 0.400),
            (0.656, 0.040, 0.292),
            (0.725, 0.028, 0.215),
        ]
        .iter()
        .map(|&(x, y, z)| p(x, sy * y, z))
        .collect();
        let header = mt03_spline(&header, 2);
        let header_r = vec![0.017; header.len()];
        mt03_pipe(b, col.trim, &header, &header_r, 8, true, y_axis);
    }
    // Silenciador a la derecha, bajo y por fuera del basculante, con su tapa
    // de aluminio.
    let muffler = [
        p(1.000, -0.095, 0.205),
        p(1.150, -0.140, 0.270),
        p(1.560, -0.176, 0.440),
    ];
    mt03_pipe(
        b,
        col.trim,
        &muffler,
        &[0.034, 0.050, 0.058],
        14,
        true,
        y_axis,
    );
    mt03_pipe(
        b,
        col.chrome,
        &[muffler[2], p(1.636, -0.182, 0.472)],
        &[0.058, 0.050],
        14,
        true,
        y_axis,
    );
    mt03_pipe(
        b,
        col.trim,
        &[p(1.636, -0.182, 0.472), p(1.652, -0.183, 0.479)],
        &[0.026, 0.026],
        12,
        false,
        y_axis,
    );

    // =========================================================================
    // 6. ASIENTO ESCALONADO, COLÍN CORTO, BASCULANTE, CADENA Y PORTAPATENTE
    // =========================================================================
    // [x, z bajo, z alto, semiancho]
    let seat_rows = [
        [1.060, 0.800, 0.858, 0.095],
        [1.110, 0.765, 0.818, 0.125],
        [1.200, 0.738, 0.788, 0.142],
        [1.300, 0.742, 0.792, 0.140],
        [1.390, 0.762, 0.822, 0.128],
        [1.460, 0.800, 0.876, 0.112],
    ];
    let pillion_rows = [
        [1.470, 0.860, 0.935, 0.085],
        [1.520, 0.880, 0.960, 0.098],
        [1.650, 0.890, 0.968, 0.095],
        [1.780, 0.900, 0.970, 0.082],
        [1.840, 0.915, 0.960, 0.058],
    ];
    let tail_rows = [
        [1.440, 0.790, 0.880, 0.112],
        [1.600, 0.820, 0.895, 0.100],
        [1.760, 0.855, 0.912, 0.078],
        [1.870, 0.890, 0.935, 0.050],
        [1.905, 0.912, 0.945, 0.030],
    ];
    let cushion = |x: f64, zb: f64, zt: f64, hw: f64| -> Vec<Point3> {
        mt03_section(
            sx(x),
            &[
                [0.0, sz(zb)],
                [hw, sz(zb + 0.30 * (zt - zb))],
                [0.78 * hw, sz(zt - 0.006)],
                [0.0, sz(zt)],
                [-0.78 * hw, sz(zt - 0.006)],
                [-hw, sz(zb + 0.30 * (zt - zb))],
            ],
            2,
        )
    };
    for (rows, step, rgb) in [
        (&seat_rows[..], 0.040, col.trim),
        (&pillion_rows[..], 0.045, col.trim),
        (&tail_rows[..], 0.045, col.trim),
    ] {
        let x0 = rows[0][0];
        let x1 = rows[rows.len() - 1][0];
        let rings: Vec<Vec<Point3>> = mt03_stations(x0, x1, step)
            .into_iter()
            .map(|x| {
                let [_, zb, zt, hw] = row(rows, x);
                cushion(x, zb, zt, hw)
            })
            .collect();
        mt03_loft(b, rgb, &rings, &[6], [Some(rgb), Some(rgb)]);
    }
    // Piloto LED en la punta del colín y franja azul a cada lado.
    hexa(
        b,
        col.taillamp,
        [
            p(1.880, -0.040, 0.900),
            p(1.912, -0.026, 0.918),
            p(1.912, 0.026, 0.918),
            p(1.880, 0.040, 0.900),
            p(1.885, -0.040, 0.950),
            p(1.920, -0.024, 0.946),
            p(1.920, 0.024, 0.946),
            p(1.885, 0.040, 0.950),
        ],
    );
    let tail_hw = |x: f64| row(&tail_rows, x)[3];
    for sy in [-1.0_f64, 1.0] {
        let side = |x: f64, z: f64, out: f64| p(x, sy * (tail_hw(x) + out), z);
        hexa(
            b,
            col.paint,
            [
                side(1.500, 0.842, -0.006),
                side(1.760, 0.872, -0.006),
                side(1.760, 0.888, -0.006),
                side(1.500, 0.866, -0.006),
                side(1.500, 0.842, 0.003),
                side(1.760, 0.872, 0.003),
                side(1.760, 0.888, 0.003),
                side(1.500, 0.866, 0.003),
            ],
        );
    }

    // Portapatente: brazo bajo el colín, intermitentes y soporte inclinado
    // cuyo borde inferior es el extremo trasero (x = l).
    rect_bar(
        b,
        col.trim,
        p(1.740, 0.0, 0.842),
        p(1.995, 0.0, 0.800),
        [0.036, 0.028],
        0.074,
        y_axis,
    );
    mt03_pipe(
        b,
        col.trim,
        &[p(1.995, -0.105, 0.800), p(1.995, 0.105, 0.800)],
        &[0.009, 0.009],
        10,
        false,
        x_axis,
    );
    for sy in [-1.0_f64, 1.0] {
        mt03_pipe(
            b,
            col.headlamp,
            &[p(2.000, sy * 0.105, 0.800), p(2.044, sy * 0.105, 0.800)],
            &[0.014, 0.014],
            12,
            false,
            y_axis,
        );
    }
    hexa(
        b,
        col.trim,
        [
            p(1.958, -0.062, 0.808),
            p(1.982, -0.062, 0.815),
            [l, -0.048, sz(0.484)],
            p(2.066, -0.048, 0.476),
            p(1.958, 0.062, 0.808),
            p(1.982, 0.062, 0.815),
            [l, 0.048, sz(0.484)],
            p(2.066, 0.048, 0.476),
        ],
    );

    // Basculante de caja negro, eje trasero, tensores y cadena a la izquierda.
    for sy in [-1.0_f64, 1.0] {
        let arm: Vec<Vec<Point3>> = mt03_stations(sx(1.100), xr + 0.020, 0.06)
            .into_iter()
            .map(|x| {
                let t = (x - sx(1.100)) / (xr + 0.020 - sx(1.100));
                let zc = sz(0.420) + (rr - sz(0.420)) * t;
                let hh = 0.044 - 0.018 * t;
                let (y0, y1) = (sy * 0.092, sy * 0.120);
                vec![
                    [x, y0, zc - hh],
                    [x, y1, zc - hh],
                    [x, y1, zc + hh],
                    [x, y0, zc + hh],
                ]
            })
            .collect();
        mt03_loft(b, col.trim, &arm, &[], [Some(col.trim), Some(col.trim)]);
        let (y0, y1) = (sy * 0.120, sy * 0.127);
        b.cuboid(
            col.steel,
            [xr - 0.030, xr + 0.026],
            [y0.min(y1), y0.max(y1)],
            [rr - 0.018, rr + 0.018],
        );
    }
    mt03_pipe(
        b,
        col.steel,
        &[[xr, -0.128, rr], [xr, 0.128, rr]],
        &[0.012, 0.012],
        10,
        false,
        x_axis,
    );
    mt03_pipe(
        b,
        col.steel,
        &[p(1.060, 0.075, 0.360), p(1.060, 0.095, 0.360)],
        &[0.042, 0.042],
        16,
        false,
        x_axis,
    );
    for (z0, z1) in [(sz(0.402), rr + 0.106), (sz(0.318), rr - 0.106)] {
        rect_bar(
            b,
            col.steel,
            [sx(1.060), 0.084, z0],
            [xr, 0.084, z1],
            [0.010, 0.010],
            0.012,
            y_axis,
        );
    }

    // =========================================================================
    // 7. TAPABARROS DELANTERO GRIS MATE CON SUS PANELES SOBRE LA HORQUILLA
    // =========================================================================
    // Sobre la horquilla el tapabarros se ensancha y sus costados bajan hacia
    // el eje por fuera de las barras.
    let fender: Vec<Vec<Point3>> = [
        52.0, 60.0, 66.0, 72.0, 80.0, 88.0, 96.0, 102.0, 108.0, 116.0, 126.0, 138.0, 150.0, 158.0,
    ]
    .into_iter()
    .map(|deg: f64| {
        let phi = deg.to_radians();
        let k = (deg - 52.0) / 106.0;
        let rho = rf + 0.020 + 0.022 * k * k;
        let ramp = |a: f64, b: f64| ((deg - a) / (b - a)).clamp(0.0, 1.0);
        let wing = ramp(62.0, 74.0) * (1.0 - ramp(100.0, 112.0));
        let wing = wing * wing * (3.0 - 2.0 * wing);
        let hw = 0.068 + 0.056 * wing;
        let skirt = 0.022 + 0.218 * wing;
        let at = |y: f64, r: f64| -> Point3 { [xf - r * phi.cos(), y, rf + r * phi.sin()] };
        let t = 0.005;
        vec![
            at(hw, rho - skirt),
            at(hw, rho - 0.004),
            at(0.55 * hw, rho + 0.010),
            at(0.0, rho + 0.013),
            at(-0.55 * hw, rho + 0.010),
            at(-hw, rho - 0.004),
            at(-hw, rho - skirt),
            at(-hw + t, rho - skirt),
            at(-hw + t, rho - 0.008),
            at(0.0, rho + 0.008),
            at(hw - t, rho - 0.008),
            at(hw - t, rho - skirt),
        ]
    })
    .collect();
    mt03_loft(b, matte, &fender, &[], [Some(matte), Some(matte)]);
}

// ===========================================================================
// HONDA PCX160 (8BK-KF47): PIEZAS PROPIAS (las usa `build_honda_pcx160`; las
// genéricas, también el Gyro Canopy)
// ===========================================================================

/// Estaciones de `x0` a `x1`, a no más de `step`, con los cortes `cuts`
/// (bordes de color) exactos.
fn pcx_stations(x0: f64, x1: f64, step: f64, cuts: &[f64]) -> Vec<f64> {
    let n = ((x1 - x0) / step).ceil().max(1.0) as usize;
    let inside = |x: f64| x > x0 + 1e-9 && x < x1 - 1e-9;
    let mut xs: Vec<f64> = (0..=n)
        .map(|i| x0 + (x1 - x0) * i as f64 / n as f64)
        .filter(|&x| !inside(x) || cuts.iter().all(|cut| (x - cut).abs() > step * 0.4))
        .collect();
    xs.extend(cuts.iter().copied().filter(|&cut| inside(cut)));
    xs.sort_by(f64::total_cmp);
    xs
}

/// Anillo de una sección: la media sección `half` (`[y, z]`, de la quilla en
/// `y = 0` por el costado izquierdo hasta el lomo en `y = 0`) y su reflejo a
/// la derecha, cada punto en la `x` que da `x_at(z)`.
fn pcx_ring(half: &[[f64; 2]], x_at: &dyn Fn(f64) -> f64) -> Vec<Point3> {
    let n = half.len();
    let mut ring: Vec<Point3> = half.iter().map(|p| [x_at(p[1]), p[0], p[1]]).collect();
    ring.extend(
        half[1..n - 1]
            .iter()
            .rev()
            .map(|p| [x_at(p[1]), -p[0], p[1]]),
    );
    ring
}

/// Tramo de la media sección (de `n` puntos) que forma la celda `k` de un
/// anillo de `pcx_ring`: el costado derecho repite el izquierdo.
fn pcx_half_segment(k: usize, n: usize) -> usize {
    if k < n - 1 {
        k
    } else {
        2 * n - 3 - k
    }
}

/// Índices, en un anillo de `pcx_ring`, de los puntos `points` de la media
/// sección (de `n` puntos) y de sus reflejos.
fn pcx_line_ids(points: &[usize], n: usize) -> Vec<usize> {
    let mut ids = Vec::new();
    for &p in points {
        ids.push(p);
        if p > 0 && p + 1 < n {
            ids.push(2 * n - 2 - p);
        }
    }
    ids
}

/// Superficie por los anillos cerrados `rings` (el mismo número de puntos y
/// el mismo sentido en todos): la celda del tramo `s` entre los puntos `k` y
/// `k + 1` toma el color `paint(s, k)`. Las generatrices `lines` y los anillos
/// `ring_lines` quedan como líneas visibles; los extremos llevan tapas planas
/// del color indicado.
fn pcx_loft(
    b: &mut Builder,
    rings: &[Vec<Point3>],
    paint: &dyn Fn(usize, usize) -> [u8; 3],
    lines: &[usize],
    ring_lines: &[usize],
    caps: [Option<[u8; 3]>; 2],
) {
    let m = rings.len();
    if m < 2 {
        return;
    }
    let n = rings[0].len();
    // Sentido: las celdas del primer tramo, sumadas, miran lejos de su eje.
    let middle = mix(average(&rings[0]), average(&rings[1]), 0.5);
    let outward: f64 = (0..n)
        .map(|k| {
            let j = (k + 1) % n;
            super::facing(
                &[rings[0][k], rings[0][j], rings[1][j], rings[1][k]],
                middle,
            )
        })
        .sum();
    let flip = outward < 0.0;
    for s in 0..m - 1 {
        let (a, c) = (&rings[s], &rings[s + 1]);
        let (ring_a, ring_c) = (ring_lines.contains(&s), ring_lines.contains(&(s + 1)));
        for k in 0..n {
            let j = (k + 1) % n;
            let (lk, lj) = (lines.contains(&k), lines.contains(&j));
            if flip {
                b.polygon_with_lines(
                    paint(s, k),
                    &[a[k], c[k], c[j], a[j]],
                    &[lk, ring_c, lj, ring_a],
                    0,
                );
            } else {
                b.polygon_with_lines(
                    paint(s, k),
                    &[a[k], a[j], c[j], c[k]],
                    &[ring_a, lj, ring_c, lk],
                    0,
                );
            }
        }
    }
    for (end, next, cap) in [(0, 1, caps[0]), (m - 1, m - 2, caps[1])] {
        if let Some(rgb) = cap {
            let ring = &rings[end];
            b.cap(rgb, ring, super::facing(ring, average(&rings[next])) < 0.0);
        }
    }
}

/// Tubo liso por los puntos `path` (radio `radius[i]` en cada uno) con tapas.
/// Con `outline`, las dos generatrices del contorno mirado a lo largo de
/// `refax` se ven; los anillos `ring_lines`, también.
fn pcx_pipe(
    b: &mut Builder,
    rgb: [u8; 3],
    path: &[Point3],
    radius: &[f64],
    sides: usize,
    outline: bool,
    refax: Point3,
    ring_lines: &[usize],
) {
    let m = path.len();
    if m < 2 || radius.len() != m {
        return;
    }
    let n = sides.max(6);
    let rings: Vec<Vec<Point3>> = (0..m)
        .map(|i| {
            let t = unit(sub(path[(i + 1).min(m - 1)], path[i.saturating_sub(1)]));
            let mut u = cross(t, refax);
            if dot(u, u) < 0.04 {
                u = cross(t, [1.0, 0.0, 0.0]);
            }
            let u = unit(u);
            let v = cross(t, u);
            (0..n)
                .map(|k| {
                    let (s, c) = (TAU * k as f64 / n as f64).sin_cos();
                    add(path[i], add(mul(u, radius[i] * c), mul(v, radius[i] * s)))
                })
                .collect()
        })
        .collect();
    let lines: Vec<usize> = if outline { vec![0, n / 2] } else { Vec::new() };
    pcx_loft(
        b,
        &rings,
        &|_, _| rgb,
        &lines,
        ring_lines,
        [Some(rgb), Some(rgb)],
    );
}

/// Guardabarros: la sección cerrada `section` (`[y, dρ]`) barrida en arco
/// alrededor del eje de la rueda (`xc`, `zc`), a `rho + dρ` del eje, desde el
/// ángulo `a0` hasta `a1` (0 hacia atrás, π/2 arriba) en `steps` tramos; las
/// generatrices `lines` se ven.
fn pcx_arc_shell(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, zc): (f64, f64),
    rho: f64,
    section: &[[f64; 2]],
    (a0, a1): (f64, f64),
    steps: usize,
    lines: &[usize],
) {
    let rings: Vec<Vec<Point3>> = (0..=steps)
        .map(|i| {
            let (s, c) = (a0 + (a1 - a0) * i as f64 / steps as f64).sin_cos();
            section
                .iter()
                .map(|p| [xc + (rho + p[1]) * c, p[0], zc + (rho + p[1]) * s])
                .collect()
        })
        .collect();
    pcx_loft(b, &rings, &|_, _| rgb, lines, &[], [Some(rgb), Some(rgb)]);
}

/// Lámina cerrada con espesor: la cara de delante es la rejilla `grid` (filas
/// de abajo arriba) y la de atrás, la misma corrida en `back`; los cantos
/// cierran el contorno.
fn pcx_sheet(b: &mut Builder, rgb: [u8; 3], grid: &[Vec<Point3>], back: Point3) {
    let (rows, cols) = (grid.len(), grid[0].len());
    let behind = |p: Point3| add(p, back);
    let quad = |b: &mut Builder, q: [Point3; 4], away: Point3| {
        if super::facing(&q, away) >= 0.0 {
            b.polygon(rgb, &q, 0);
        } else {
            b.polygon(rgb, &[q[3], q[2], q[1], q[0]], 0);
        }
    };
    for i in 0..rows - 1 {
        for j in 0..cols - 1 {
            let q = [
                grid[i][j],
                grid[i][j + 1],
                grid[i + 1][j + 1],
                grid[i + 1][j],
            ];
            let c = average(&q);
            quad(b, q, add(c, mul(back, 4.0)));
            quad(b, q.map(behind), add(c, mul(back, -3.0)));
        }
    }
    let mut border: Vec<Point3> = (0..cols).map(|j| grid[0][j]).collect();
    border.extend((1..rows).map(|i| grid[i][cols - 1]));
    border.extend((0..cols - 1).rev().map(|j| grid[rows - 1][j]));
    border.extend((1..rows - 1).rev().map(|i| grid[i][0]));
    let centre = add(average(&border), mul(back, 0.5));
    for k in 0..border.len() {
        let (p, q) = (border[k], border[(k + 1) % border.len()]);
        quad(b, [p, q, behind(q), behind(p)], centre);
    }
}

/// Rueda del PCX160 con el eje en `xc`: neumático de radio `r` y medio ancho
/// `hw` sobre la pestaña de la llanta a `rim` del eje (corona redonda que toca
/// el suelo y, delante, el frente), llanta de aleación oscura de cinco rayos
/// en Y, maza, y disco de freno con su soporte y su cáliper: delante a la
/// izquierda (+Y), detrás a la derecha (−Y), al otro lado de la transmisión.
fn pcx_wheel(b: &mut Builder, col: MotoColors, xc: f64, r: f64, hw: f64, rim: f64, front: bool) {
    let c = (xc, r);
    let n = 32;
    let hr = hw * 0.70;
    let tyre = [
        [-hr, rim],
        [-hw, rim + 0.42 * (r - rim)],
        [-0.74 * hw, r - 0.16 * (r - rim)],
        [0.0, r],
        [0.74 * hw, r - 0.16 * (r - rim)],
        [hw, rim + 0.42 * (r - rim)],
        [hr, rim],
    ];
    revolve(b, col.trim, c, &tyre, n, [0.0, (r + rim) * 0.5], &[3]);
    let lip = rim - 0.012;
    revolve(
        b,
        col.steel,
        c,
        &[[hr, rim], [hr, lip], [-hr, lip], [-hr, rim]],
        n,
        [0.0, rim - 0.006],
        &[],
    );
    // Cinco rayos en Y: un tronco junto a la maza que se abre en dos brazos
    // hasta el aro.
    let polar = |rho: f64, a: f64, y: f64| -> Point3 { [xc + rho * a.cos(), y, r + rho * a.sin()] };
    let y_axis = [0.0, 1.0, 0.0];
    let (r_hub, r_fork, r_end) = (0.040, 0.092, lip - 0.003);
    for k in 0..5 {
        let a = FRAC_PI_2 + TAU * k as f64 / 5.0;
        rect_bar(
            b,
            col.steel,
            polar(r_hub * 0.8, a, 0.0),
            polar(r_fork, a, 0.0),
            [0.030, 0.026],
            0.022,
            y_axis,
        );
        for side in [-1.0_f64, 1.0] {
            rect_bar(
                b,
                col.steel,
                polar(r_fork - 0.008, a + side * 0.07, 0.0),
                polar(r_end, a + side * 0.23, 0.0),
                [0.018, 0.015],
                0.020,
                y_axis,
            );
        }
    }
    // Maza hasta el disco y disco de freno sobre cinco brazos.
    let (d_in, d_out) = (0.070, 0.110_f64.min(rim - 0.03));
    let (y_disc, y_hub) = if front {
        ([0.046, 0.051], [-0.044, 0.050])
    } else {
        ([-0.057, -0.052], [-0.056, 0.052])
    };
    pcx_pipe(
        b,
        col.steel,
        &[[xc, y_hub[0], r], [xc, y_hub[1], r]],
        &[r_hub, r_hub],
        12,
        false,
        [1.0, 0.0, 0.0],
        &[],
    );
    revolve(
        b,
        col.chrome,
        c,
        &[
            [y_disc[0], d_out],
            [y_disc[1], d_out],
            [y_disc[1], d_in],
            [y_disc[0], d_in],
            [y_disc[0], d_out],
        ],
        24,
        [(y_disc[0] + y_disc[1]) * 0.5, (d_in + d_out) * 0.5],
        &[],
    );
    let y_carrier = (y_disc[0] + y_disc[1]) * 0.5;
    for k in 0..5 {
        let a = 0.3 + TAU * k as f64 / 5.0;
        rect_bar(
            b,
            col.steel,
            polar(r_hub * 0.85, a, y_carrier),
            polar(d_in + 0.008, a + 0.18, y_carrier),
            [0.016, 0.013],
            0.007,
            y_axis,
        );
    }
    // Cáliper: delante detrás de la barra de la horquilla, detrás por delante
    // del eje, sobre el brazo derecho.
    let (a, y_cal): (f64, [f64; 2]) = if front {
        (1.05, [0.040, 0.082])
    } else {
        (2.55, [-0.086, -0.046])
    };
    let (s, co) = a.sin_cos();
    let rho = d_out - 0.012;
    let at = |dt: f64, dr: f64, y: f64| -> Point3 {
        [
            xc + (rho + dr) * co - dt * s,
            y,
            r + (rho + dr) * s + dt * co,
        ]
    };
    let (t, dr) = (0.040, 0.022);
    hexa(
        b,
        col.trim,
        [
            at(-t, -dr, y_cal[0]),
            at(t, -dr, y_cal[0]),
            at(t, dr, y_cal[0]),
            at(-t, dr, y_cal[0]),
            at(-t, -dr, y_cal[1]),
            at(t, -dr, y_cal[1]),
            at(t, dr, y_cal[1]),
            at(-t, dr, y_cal[1]),
        ],
    );
}

/// Carenado frontal del PCX160: media sección en cada estación, de la quilla
/// al lomo. Columnas: x, y del canto inferior, y/z del pliegue bajo, y/z del
/// costado, y/z del hombro, y/z del borde bajo de la franja LED, y/z del borde
/// alto de la franja (y del marco del parabrisas), y/z del borde del marco
/// bajo el parabrisas y z del lomo.
const PCX_COWL: [[f64; 15]; 11] = [
    [
        0.122, 0.010, 0.020, 0.650, 0.026, 0.668, 0.026, 0.684, 0.022, 0.693, 0.016, 0.698, 0.008,
        0.690, 0.690,
    ],
    [
        0.140, 0.040, 0.060, 0.628, 0.072, 0.660, 0.070, 0.686, 0.060, 0.697, 0.046, 0.703, 0.030,
        0.690, 0.692,
    ],
    [
        0.160, 0.070, 0.098, 0.616, 0.118, 0.662, 0.114, 0.700, 0.098, 0.712, 0.075, 0.718, 0.044,
        0.682, 0.712,
    ],
    [
        0.200, 0.115, 0.155, 0.604, 0.180, 0.668, 0.176, 0.735, 0.150, 0.755, 0.118, 0.764, 0.052,
        0.676, 0.758,
    ],
    [
        0.260, 0.150, 0.192, 0.596, 0.212, 0.676, 0.208, 0.785, 0.180, 0.810, 0.150, 0.820, 0.072,
        0.743, 0.826,
    ],
    [
        0.320, 0.172, 0.214, 0.592, 0.228, 0.686, 0.224, 0.832, 0.200, 0.862, 0.170, 0.872, 0.086,
        0.812, 0.894,
    ],
    [
        0.380, 0.188, 0.230, 0.585, 0.240, 0.695, 0.234, 0.870, 0.214, 0.902, 0.188, 0.914, 0.098,
        0.880, 0.955,
    ],
    [
        0.440, 0.198, 0.236, 0.540, 0.244, 0.705, 0.240, 0.900, 0.222, 0.935, 0.200, 0.948, 0.109,
        0.950, 0.968,
    ],
    [
        0.500, 0.204, 0.238, 0.440, 0.246, 0.712, 0.242, 0.918, 0.226, 0.952, 0.206, 0.964, 0.120,
        0.972, 0.978,
    ],
    [
        0.560, 0.205, 0.238, 0.420, 0.246, 0.716, 0.243, 0.925, 0.228, 0.960, 0.208, 0.970, 0.122,
        0.978, 0.983,
    ],
    [
        0.600, 0.205, 0.236, 0.420, 0.244, 0.716, 0.241, 0.928, 0.226, 0.962, 0.206, 0.972, 0.120,
        0.980, 0.985,
    ],
];

/// Quilla del carenado: sobre el guardabarros delantero, luego el paso de la
/// rueda (a unos 5 cm del neumático) y detrás de la rueda, a la altura de los
/// reposapiés.
const PCX_COWL_KEEL: [[f64; 2]; 14] = [
    [0.122, 0.640],
    [0.140, 0.618],
    [0.160, 0.603],
    [0.200, 0.590],
    [0.260, 0.578],
    [0.320, 0.570],
    [0.360, 0.562],
    [0.400, 0.535],
    [0.440, 0.492],
    [0.470, 0.447],
    [0.490, 0.407],
    [0.505, 0.378],
    [0.5146, 0.355],
    [0.600, 0.355],
];

/// Carrocería trasera (bajo el asiento hasta la punta del colín): media
/// sección en cada estación. Columnas: x, z/y del fondo, z/y del pliegue bajo,
/// z/y del costado, z/y del pliegue alto, z/y del canto bajo el asiento, z/y
/// del lomo y z del eje.
const PCX_TAIL: [[f64; 14]; 12] = [
    [
        0.900, 0.560, 0.030, 0.575, 0.050, 0.600, 0.060, 0.625, 0.058, 0.640, 0.050, 0.645, 0.025,
        0.647,
    ],
    [
        0.950, 0.470, 0.100, 0.490, 0.170, 0.560, 0.196, 0.645, 0.198, 0.678, 0.178, 0.686, 0.088,
        0.690,
    ],
    [
        1.000, 0.440, 0.130, 0.462, 0.204, 0.560, 0.220, 0.665, 0.214, 0.700, 0.188, 0.709, 0.095,
        0.713,
    ],
    [
        1.060, 0.440, 0.140, 0.464, 0.212, 0.572, 0.226, 0.680, 0.218, 0.714, 0.190, 0.723, 0.095,
        0.727,
    ],
    [
        1.150, 0.450, 0.142, 0.474, 0.214, 0.590, 0.228, 0.696, 0.220, 0.728, 0.192, 0.738, 0.095,
        0.742,
    ],
    [
        1.300, 0.485, 0.142, 0.512, 0.216, 0.622, 0.230, 0.726, 0.220, 0.762, 0.192, 0.772, 0.095,
        0.776,
    ],
    [
        1.450, 0.530, 0.140, 0.556, 0.214, 0.656, 0.228, 0.756, 0.216, 0.800, 0.190, 0.811, 0.095,
        0.815,
    ],
    [
        1.580, 0.575, 0.130, 0.598, 0.198, 0.684, 0.208, 0.775, 0.196, 0.822, 0.172, 0.834, 0.086,
        0.838,
    ],
    [
        1.690, 0.625, 0.108, 0.645, 0.166, 0.712, 0.174, 0.789, 0.164, 0.838, 0.140, 0.851, 0.070,
        0.855,
    ],
    [
        1.790, 0.700, 0.072, 0.712, 0.118, 0.752, 0.124, 0.800, 0.116, 0.851, 0.096, 0.864, 0.048,
        0.868,
    ],
    [
        1.860, 0.770, 0.040, 0.778, 0.066, 0.796, 0.072, 0.825, 0.068, 0.862, 0.056, 0.872, 0.030,
        0.875,
    ],
    [
        1.905, 0.836, 0.010, 0.840, 0.016, 0.848, 0.018, 0.858, 0.018, 0.870, 0.014, 0.874, 0.007,
        0.875,
    ],
];

/// Asiento: x, z y medio ancho de la base y z del lomo. La punta asoma sobre
/// el túnel, el piloto va a la altura de asiento publicada (0,764 m) y el
/// pasajero, un escalón más arriba.
const PCX_SEAT: [[f64; 4]; 12] = [
    [0.855, 0.560, 0.050, 0.600],
    [0.880, 0.585, 0.105, 0.660],
    [0.920, 0.630, 0.150, 0.722],
    [0.960, 0.668, 0.178, 0.752],
    [1.000, 0.690, 0.190, 0.762],
    [1.100, 0.710, 0.195, 0.764],
    [1.200, 0.728, 0.196, 0.766],
    [1.300, 0.752, 0.196, 0.806],
    [1.450, 0.790, 0.194, 0.856],
    [1.580, 0.812, 0.176, 0.861],
    [1.690, 0.828, 0.144, 0.862],
    [1.735, 0.834, 0.126, 0.857],
];

/// Cubierta del manubrio con el tablero: x, medio ancho, z de abajo y de arriba.
const PCX_COVER: [[f64; 4]; 6] = [
    [0.560, 0.030, 0.978, 1.000],
    [0.590, 0.080, 0.962, 1.030],
    [0.630, 0.110, 0.958, 1.044],
    [0.680, 0.118, 0.960, 1.050],
    [0.720, 0.105, 0.966, 1.046],
    [0.745, 0.060, 0.982, 1.030],
];

/// Generador 3D del scooter **Honda PCX160 (`8BK-KF47`, enero de 2025)**,
/// según el plano acotado de Honda: `1,935 × 0,740 × 1,125 m` (el ancho en
/// los extremos del manubrio y el alto en el borde del parabrisas; los
/// espejos quedan fuera de ambos y no se dibujan), batalla `1,315 m`, despeje
/// `0,135 m`, asiento a `0,764 m` y neumáticos `110/70-14` y `130/70-13` con
/// su radio real (la planta acorta el suyo).
fn build_honda_pcx160(b: &mut Builder, c: &Ctx, col: MotoColors) {
    let (l, h, half) = (c.l, c.h, c.half());
    let (paint, trim, glass, chrome, steel) =
        (col.paint, col.trim, col.glass, col.chrome, col.steel);
    let y_axis = [0.0, 1.0, 0.0];

    // Ruedas: el frente es la banda del neumático delantero (voladizo = radio
    // nominal del 110/70-14) y el 130/70-13 mide 0,256 m de radio.
    let xf = c.unit.steer_axle.as_ref().map_or(0.255, |a| a.position);
    let xr = c.unit.rear_axle.position;
    let (rf, rr) = (xf, 0.256);
    let wf = c.unit.steer_axle.as_ref().map_or(0.110, |a| a.tyre_width) * 0.5;
    let wr = c.unit.rear_axle.tyre_width * 0.5;
    pcx_wheel(b, col, xf, rf, wf, 0.180, true);
    pcx_wheel(b, col, xr, rr, wr, 0.168, false);

    // Horquilla telescópica negra al lanzamiento de 26,5° y eje delantero.
    let rake = 26.5_f64.to_radians();
    let up = [rake.sin(), 0.0, rake.cos()];
    for s in [-1.0_f64, 1.0] {
        let foot = [xf, s * 0.078, rf];
        let along = |t: f64| add(foot, mul(up, t));
        pcx_pipe(
            b,
            trim,
            &[along(-0.025), along(0.215)],
            &[0.021, 0.021],
            12,
            true,
            y_axis,
            &[],
        );
        pcx_pipe(
            b,
            trim,
            &[along(0.205), along(0.42)],
            &[0.0165, 0.0165],
            10,
            true,
            y_axis,
            &[],
        );
    }
    pcx_pipe(
        b,
        steel,
        &[[xf, -0.098, rf], [xf, 0.098, rf]],
        &[0.011, 0.011],
        8,
        false,
        [1.0, 0.0, 0.0],
        &[],
    );

    // Guardabarros delantero con sus dos pliegues.
    pcx_arc_shell(
        b,
        paint,
        (xf, rf),
        rf,
        &[
            [-0.078, 0.010],
            [-0.075, 0.030],
            [-0.055, 0.044],
            [0.0, 0.048],
            [0.055, 0.044],
            [0.075, 0.030],
            [0.078, 0.010],
            [0.0, 0.013],
        ],
        (140.0_f64.to_radians(), 58.0_f64.to_radians()),
        16,
        &[2, 4],
    );

    // Carenado frontal facetado hasta el escudo interior oscuro (inclinado
    // hacia el piloto y hundido a la altura de las rodillas): faros LED en la
    // nariz, franjas LED en los bordes altos y marco oscuro del parabrisas; la
    // quilla oscura cubre la rueda.
    let shield = |xs: f64, z: f64| -> f64 {
        let t = ((xs - 0.53) / 0.07).clamp(0.0, 1.0);
        let knee = (-((z - 0.66) / 0.15).powi(2)).exp();
        xs + t * t * (3.0 - 2.0 * t) * (0.1475 * (0.97 - z) - 0.075 * knee)
    };
    let cowl_x = pcx_stations(0.122, 0.600, 0.015, &[0.195, 0.44]);
    let cowl: Vec<Vec<Point3>> = cowl_x
        .iter()
        .map(|&xs| {
            let r = row(&PCX_COWL, xs);
            let keel = super::curves::monotone(&PCX_COWL_KEEL, xs);
            let section = [
                [0.0, keel],
                [r[1], keel],
                [r[2], r[3]],
                [r[4], r[5]],
                [r[6], r[7]],
                [r[8], r[9]],
                [r[10], r[11]],
                [r[12], r[13]],
                [0.0, r[14]],
            ];
            pcx_ring(&section, &|z| shield(xs, z))
        })
        .collect();
    let cowl_mid: Vec<f64> = cowl_x.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &cowl,
        &|s, k| match pcx_half_segment(k, 9) {
            0 | 6 | 7 => trim,
            2 | 3 if cowl_mid[s] < 0.195 => col.headlamp,
            5 if cowl_mid[s] < 0.44 => col.headlamp,
            _ => paint,
        },
        &pcx_line_ids(&[2, 3, 4], 9),
        &[],
        [Some(trim), Some(trim)],
    );

    // Parabrisas ahumado: curvo, más ancho arriba, con el borde superior en el
    // alto publicado.
    let (nu, nv) = (8usize, 8usize);
    let screen: Vec<Vec<Point3>> = (0..=nv)
        .map(|i| {
            (0..=nu)
                .map(|j| {
                    let u = -1.0 + 2.0 * j as f64 / nu as f64;
                    let v = (1.0 - 0.07 * u.powi(4)) * i as f64 / nv as f64;
                    let w = 0.040 + 0.090 * v.powf(0.6);
                    [
                        0.126 + 0.374 * v + 0.060 * u * u,
                        u * w,
                        h - (h - 0.700) * (1.0 - v) - 0.015 * u * u,
                    ]
                })
                .collect()
        })
        .collect();
    pcx_sheet(b, glass, &screen, [0.0037, 0.0, -0.0033]);

    // Cubierta del manubrio con el tablero, manubrio, comandos, puños,
    // contrapesos hasta el ancho publicado y manetas de freno. Sin espejos:
    // suben y abren fuera del alto y del ancho publicados.
    let cover_x = pcx_stations(0.560, 0.745, 0.012, &[0.640, 0.712]);
    let cover: Vec<Vec<Point3>> = cover_x
        .iter()
        .map(|&xs| {
            let [_, w, lo, hi] = row(&PCX_COVER, xs);
            let hh = hi - lo;
            let section = [
                [0.0, lo],
                [0.7 * w, lo + 0.004],
                [w, lo + 0.35 * hh],
                [0.95 * w, hi - 0.012],
                [0.6 * w, hi],
                [0.0, hi + 0.002],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    let cover_mid: Vec<f64> = cover_x.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &cover,
        &|s, k| match pcx_half_segment(k, 6) {
            3 | 4 if (0.640..0.712).contains(&cover_mid[s]) => glass,
            _ => trim,
        },
        &pcx_line_ids(&[2], 6),
        &[],
        [Some(trim), Some(trim)],
    );
    pcx_pipe(
        b,
        trim,
        &[[0.758, -0.252, 0.998], [0.758, 0.252, 0.998]],
        &[0.011, 0.011],
        8,
        false,
        [1.0, 0.0, 0.0],
        &[],
    );
    for s in [-1.0_f64, 1.0] {
        let (y0, y1) = (s * 0.195, s * 0.250);
        b.cuboid(
            trim,
            [0.735, 0.782],
            [y0.min(y1), y0.max(y1)],
            [0.978, 1.024],
        );
        let grip = [0.765, s * 0.250, 0.998];
        let grip_end = [0.765, s * 0.355, 0.998];
        pcx_pipe(
            b,
            trim,
            &[grip, grip_end],
            &[0.0175, 0.0175],
            10,
            true,
            [1.0, 0.0, 0.0],
            &[],
        );
        pcx_pipe(
            b,
            chrome,
            &[grip_end, [0.765, s * half, 0.998]],
            &[0.0165, 0.0165],
            10,
            false,
            [1.0, 0.0, 0.0],
            &[],
        );
        rect_bar(
            b,
            chrome,
            [0.735, s * 0.240, 1.008],
            [0.745, s * 0.345, 0.985],
            [0.016, 0.012],
            0.008,
            [0.0, 0.0, 1.0],
        );
    }

    // Piso: faldón inferior pintado, franja oscura del reposapiés, reposapiés
    // y túnel central (paredes oscuras, lomo pintado), con el despeje
    // publicado de 0,135 m.
    let floor = [
        [0.0, 0.135],
        [0.115, 0.135],
        [0.195, 0.188],
        [0.218, 0.262],
        [0.229, 0.335],
        [0.226, 0.362],
        [0.098, 0.360],
        [0.090, 0.452],
        [0.078, 0.518],
        [0.042, 0.547],
        [0.0, 0.553],
    ];
    let floor_end = [
        [0.0, 0.200],
        [0.090, 0.200],
        [0.165, 0.238],
        [0.198, 0.290],
        [0.214, 0.343],
        [0.214, 0.362],
        [0.098, 0.360],
        [0.090, 0.452],
        [0.078, 0.518],
        [0.042, 0.547],
        [0.0, 0.553],
    ];
    let floor_rings: Vec<Vec<Point3>> = [(0.515, &floor), (1.060, &floor), (1.150, &floor_end)]
        .iter()
        .map(|&(xs, section)| pcx_ring(section, &|_| xs))
        .collect();
    pcx_loft(
        b,
        &floor_rings,
        &|_, k| match pcx_half_segment(k, 11) {
            1 | 2 | 7 | 8 | 9 => paint,
            _ => trim,
        },
        &pcx_line_ids(&[2, 4, 8], 11),
        &[],
        [Some(paint), Some(trim)],
    );
    b.cuboid(trim, [0.5115, 0.5165], [-0.085, 0.085], [0.140, 0.355]);

    // Carrocería trasera bajo el asiento hasta el colín, con el piloto rojo
    // alrededor de la punta.
    let tail_x = pcx_stations(0.900, 1.905, 0.025, &[1.790]);
    let tail: Vec<Vec<Point3>> = tail_x
        .iter()
        .map(|&xs| {
            let r = row(&PCX_TAIL, xs);
            let section = [
                [0.0, r[1]],
                [r[2], r[1]],
                [r[4], r[3]],
                [r[6], r[5]],
                [r[8], r[7]],
                [r[10], r[9]],
                [r[12], r[11]],
                [0.0, r[13]],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    let tail_mid: Vec<f64> = tail_x.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &tail,
        &|s, k| match pcx_half_segment(k, 8) {
            0 => trim,
            3 if tail_mid[s] > 1.790 => col.taillamp,
            _ => paint,
        },
        &pcx_line_ids(&[2, 3, 4, 5], 8),
        &[],
        [Some(paint), Some(col.taillamp)],
    );

    // Asiento escalonado sobre la carrocería.
    let seat_x = pcx_stations(0.855, 1.735, 0.025, &[]);
    let seat: Vec<Vec<Point3>> = seat_x
        .iter()
        .map(|&xs| {
            let [_, zb, yb, top] = row(&PCX_SEAT, xs);
            let section = [
                [0.0, zb],
                [yb, zb],
                [yb + 0.006, zb + 0.4 * (top - zb)],
                [yb - 0.004, top - 0.018],
                [0.55 * (yb - 0.004), top - 0.003],
                [0.0, top],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &seat,
        &|_, _| trim,
        &pcx_line_ids(&[3], 6),
        &[],
        [Some(trim), Some(trim)],
    );

    // Embellecedores claros a los costados, sobre el borde bajo de la carrocería.
    for s in [-1.0_f64, 1.0] {
        let (y0, y1) = (s * 0.212, s * 0.226);
        plate(
            b,
            chrome,
            &[
                [1.080, 0.480],
                [1.130, 0.452],
                [1.222, 0.512],
                [1.198, 0.538],
            ],
            [y0.min(y1), y0.max(y1)],
            1,
        );
    }

    // Guardabarros interior sobre la rueda trasera y guardabarros trasero
    // colgante hasta el largo total.
    pcx_arc_shell(
        b,
        trim,
        (xr, rr),
        rr,
        &[
            [-0.078, 0.028],
            [-0.074, 0.050],
            [-0.050, 0.064],
            [0.0, 0.068],
            [0.050, 0.064],
            [0.074, 0.050],
            [0.078, 0.028],
            [0.0, 0.032],
        ],
        (35.0_f64.to_radians(), 150.0_f64.to_radians()),
        14,
        &[],
    );
    plate(
        b,
        trim,
        &[
            [1.700, 0.712],
            [1.765, 0.705],
            [l, 0.345],
            [l - 0.004, 0.322],
            [1.910, 0.318],
            [1.720, 0.650],
        ],
        [-0.060, 0.060],
        1,
    );

    // Motor, transmisión CVT a la izquierda (+Y) con la caja del filtro de
    // aire, brazo derecho, radiador y silenciador a la derecha (−Y).
    b.cuboid(trim, [0.985, 1.290], [-0.105, 0.105], [0.165, 0.460]);
    plate(
        b,
        steel,
        &[
            [1.020, 0.255],
            [1.070, 0.330],
            [1.180, 0.372],
            [1.360, 0.382],
            [1.520, 0.356],
            [1.610, 0.315],
            [1.640, 0.256],
            [1.610, 0.198],
            [1.520, 0.168],
            [1.300, 0.158],
            [1.120, 0.168],
            [1.045, 0.200],
        ],
        [0.072, 0.176],
        3,
    );
    plate(
        b,
        trim,
        &[
            [1.235, 0.372],
            [1.500, 0.352],
            [1.530, 0.400],
            [1.470, 0.448],
            [1.270, 0.452],
            [1.220, 0.410],
        ],
        [0.072, 0.162],
        2,
    );
    rect_bar(
        b,
        steel,
        [1.235, -0.112, 0.245],
        [xr + 0.008, -0.090, rr],
        [0.034, 0.028],
        0.020,
        y_axis,
    );
    rect_bar(
        b,
        steel,
        [1.505, -0.104, 0.250],
        [1.548, -0.112, 0.340],
        [0.026, 0.022],
        0.018,
        y_axis,
    );
    plate(
        b,
        trim,
        &[
            [1.020, 0.200],
            [1.250, 0.198],
            [1.268, 0.340],
            [1.040, 0.372],
        ],
        [-0.168, -0.112],
        1,
    );
    let exhaust = [
        [1.000, -0.040, 0.170],
        [1.080, -0.090, 0.165],
        [1.150, -0.150, 0.200],
        [1.185, -0.178, 0.245],
    ];
    pcx_pipe(b, steel, &exhaust, &[0.016; 4], 8, false, y_axis, &[]);
    let muffler: Vec<Vec<Point3>> = [
        (0.0, 0.040, 0.032),
        (0.08, 0.062, 0.050),
        (0.25, 0.066, 0.052),
        (0.85, 0.066, 0.052),
        (0.94, 0.061, 0.049),
        (1.0, 0.057, 0.045),
    ]
    .iter()
    .map(|&(t, hh, hw)| {
        let (x, y, z) = (1.175 + 0.600 * t, -0.182, 0.252 + 0.218 * t);
        [
            (0.0, -hh),
            (0.7 * hw, -hh),
            (hw, -0.6 * hh),
            (hw, 0.6 * hh),
            (0.7 * hw, hh),
            (0.0, hh),
            (-0.7 * hw, hh),
            (-hw, 0.6 * hh),
            (-hw, -0.6 * hh),
            (-0.7 * hw, -hh),
        ]
        .iter()
        .map(|&(dy, dz)| [x, y + dy, z + dz])
        .collect()
    })
    .collect();
    pcx_loft(
        b,
        &muffler,
        &|s, _| if s == 4 { chrome } else { trim },
        &[3, 7],
        &[],
        [Some(trim), Some(chrome)],
    );

    // Dos amortiguadores traseros: vástago claro y resorte negro.
    for s in [-1.0_f64, 1.0] {
        let lo = [1.548, s * 0.112, 0.335];
        let hi = [1.466, s * 0.112, 0.625];
        pcx_pipe(b, steel, &[lo, hi], &[0.010, 0.010], 8, false, y_axis, &[]);
        let (coils, per) = (8usize, 4usize);
        let rings = coils * per;
        let path: Vec<Point3> = (0..=rings)
            .map(|i| mix(lo, hi, 0.12 + 0.74 * i as f64 / rings as f64))
            .collect();
        let radius: Vec<f64> = (0..=rings)
            .map(|i| 0.0205 + 0.0035 * (TAU * i as f64 / per as f64).cos())
            .collect();
        let peaks: Vec<usize> = (0..=coils).map(|k| k * per).collect();
        pcx_pipe(b, trim, &path, &radius, 8, false, y_axis, &peaks);
    }
}

// ---------------------------------------------------------------------------
// Honda CRF250L (JBK-MD38, abril de 2012)
// ---------------------------------------------------------------------------

/// Plata del bastidor de doble viga, del subchasis, del basculante y de las tapas del motor.
const CRF_FRAME: [u8; 3] = [188, 192, 198];
/// Gris del motor, de las pinzas de freno, de las orejetas del eje y del amortiguador.
const CRF_ENGINE: [u8; 3] = [138, 143, 150];
/// Dorado suave de las barras exteriores de la horquilla invertida.
const CRF_GOLD: [u8; 3] = [204, 176, 112];
/// Ámbar suave de los cuatro intermitentes.
const CRF_AMBER: [u8; 3] = [228, 166, 92];

/// Casco delgado entre las polilíneas abiertas `outer[s]` e `inner[s]` de cada
/// estación `s` (todas con el mismo número de puntos): cara exterior, cara
/// interior, cantos y las dos tapas extremas. `marks` deja visibles líneas
/// longitudinales de la cara exterior en esos índices.
fn crf_shell(
    b: &mut Builder,
    rgb: [u8; 3],
    outer: &[Vec<Point3>],
    inner: &[Vec<Point3>],
    marks: &[usize],
    group: u32,
) {
    let st = outer.len();
    if st < 2 || inner.len() != st {
        return;
    }
    let m = outer[0].len();
    if m < 2 || outer.iter().chain(inner).any(|p| p.len() != m) {
        return;
    }
    for s in 0..st - 1 {
        for k in 0..m - 1 {
            let o = [
                outer[s][k],
                outer[s][k + 1],
                outer[s + 1][k + 1],
                outer[s + 1][k],
            ];
            let i = [
                inner[s][k],
                inner[s][k + 1],
                inner[s + 1][k + 1],
                inner[s + 1][k],
            ];
            let lines = [false, marks.contains(&(k + 1)), false, marks.contains(&k)];
            face_outward(b, rgb, &o, &lines, average(&i), group);
            face_outward(b, rgb, &i, &[false; 4], average(&o), group);
        }
        for (k, near) in [(0, 1), (m - 1, m - 2)] {
            let edge = [outer[s][k], outer[s + 1][k], inner[s + 1][k], inner[s][k]];
            let inside = average(&[
                outer[s][near],
                outer[s + 1][near],
                inner[s + 1][near],
                inner[s][near],
            ]);
            face_outward(b, rgb, &edge, &[false; 4], inside, group);
        }
    }
    for (s, next) in [(0, 1), (st - 1, st - 2)] {
        for k in 0..m - 1 {
            let cap = [outer[s][k], outer[s][k + 1], inner[s][k + 1], inner[s][k]];
            let inside = average(&[
                outer[next][k],
                outer[next][k + 1],
                inner[next][k + 1],
                inner[next][k],
            ]);
            face_outward(b, rgb, &cap, &[false; 4], inside, group);
        }
    }
}

/// Tubo a lo largo de la polilínea `pts` (radio `radii[i]` en cada punto):
/// anillos perpendiculares a la tangente media con un marco que avanza sin
/// girar, tapas planas y las generatrices `marks` visibles (la 0 mira hacia
/// arriba, o hacia delante en un tubo vertical).
fn crf_pipe(
    b: &mut Builder,
    rgb: [u8; 3],
    pts: &[Point3],
    radii: &[f64],
    sides: usize,
    marks: &[usize],
    group: u32,
) {
    let n = pts.len();
    if n < 2 || radii.len() != n || sides < 3 {
        return;
    }
    let seg = |i: usize| unit(sub(pts[i + 1], pts[i]));
    let tangents: Vec<Point3> = (0..n)
        .map(|i| {
            if i == 0 {
                seg(0)
            } else if i + 1 == n {
                seg(n - 2)
            } else {
                unit(add(seg(i - 1), seg(i)))
            }
        })
        .collect();
    let t0 = tangents[0];
    let up = if t0[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [-1.0, 0.0, 0.0]
    };
    let mut u = unit(sub(up, mul(t0, dot(up, t0))));
    let mut rings = Vec::with_capacity(n);
    for ((&t, &at), &r) in tangents.iter().zip(pts).zip(radii) {
        u = unit(sub(u, mul(t, dot(u, t))));
        let v = cross(t, u);
        rings.push(
            (0..sides)
                .map(|k| {
                    let (c, s) = turn(k, sides);
                    add(at, add(mul(u, r * c), mul(v, r * s)))
                })
                .collect::<Vec<Point3>>(),
        );
    }
    loft_outward(b, rgb, &rings, marks, group);
}

/// Disco plano de eje Y entre `y[0]` e `y[1]`, del radio `r_in` (oculto en la
/// maza) al borde exterior: circular o de `waves` pétalos de `amp` de
/// profundidad.
fn crf_disc(
    b: &mut Builder,
    rgb: [u8; 3],
    centre: (f64, f64),
    radii: (f64, f64),
    waves: usize,
    amp: f64,
    y: [f64; 2],
    group: u32,
) {
    let (xc, zc) = centre;
    let (r_in, r_out) = radii;
    let n = if waves == 0 { 24 } else { waves * 4 };
    let ym = (y[0] + y[1]) * 0.5;
    let rim = |k: usize| -> f64 {
        if waves == 0 {
            r_out
        } else {
            let a = TAU * (k % n) as f64 / n as f64;
            r_out - amp * 0.5 * (1.0 - (waves as f64 * a).cos())
        }
    };
    let at = |k: usize, rho: f64, yy: f64| -> Point3 {
        let (c, s) = turn(k, n);
        [xc + rho * c, yy, zc + rho * s]
    };
    let axis = [xc, ym, zc];
    for k in 0..n {
        let j = k + 1;
        for &yy in &y {
            let face = [
                at(k, r_in, yy),
                at(j, r_in, yy),
                at(j, rim(j), yy),
                at(k, rim(k), yy),
            ];
            face_outward(b, rgb, &face, &[false; 4], axis, group);
        }
        let edge = [
            at(k, rim(k), y[0]),
            at(j, rim(j), y[0]),
            at(j, rim(j), y[1]),
            at(k, rim(k), y[1]),
        ];
        face_outward(b, rgb, &edge, &[false; 4], axis, group);
    }
}

/// Medidas de una rueda de rayos de la CRF250L (metros).
#[derive(Clone, Copy)]
struct CrfWheel {
    /// Centro (x desde el frente) y radio exterior del neumático.
    xc: f64,
    r: f64,
    /// Media sección del neumático y media anchura del aro.
    hw: f64,
    rim_hw: f64,
    /// Radio del asiento del talón del aro (21 o 18 pulgadas).
    rim: f64,
    /// Radio de las bridas de la maza y su media anchura.
    hub: f64,
    hub_hw: f64,
    /// Radio del disco y su lado (+1 izquierda, −1 derecha).
    disc: f64,
    disc_side: f64,
    rear: bool,
}

/// Rueda de rayos de la CRF250L centrada en `y = 0`: neumático de tacos de
/// hombro cuadrado (toca `z = 0` y `x = xc − r` exactos), aro de aluminio, maza,
/// 36 rayos cruzados (18 por brida), disco ondulado con su pinza y, atrás, la
/// corona de la cadena a la izquierda.
fn crf_wheel(b: &mut Builder, col: MotoColors, w: CrfWheel) {
    let n = 36;
    let centre = (w.xc, w.r);
    let zc = w.r;
    let rim = w.rim.min(w.r * 0.82);
    let bead = rim + 0.006;
    let flank = rim + (w.r - rim) * 0.52;
    revolve_outward(
        b,
        col.trim,
        centre,
        &[
            (bead, -w.rim_hw),
            (flank, -w.hw),
            (w.r - 0.010, -w.hw * 0.95),
            (w.r, -w.hw * 0.74),
            (w.r, w.hw * 0.74),
            (w.r - 0.010, w.hw * 0.95),
            (flank, w.hw),
            (bead, w.rim_hw),
        ],
        n,
        false,
        &[3, 4],
        ((w.r + rim) * 0.5, 0.0),
        201,
    );
    let well = rim - 0.024;
    revolve_outward(
        b,
        col.chrome,
        centre,
        &[
            (bead, -w.rim_hw),
            (well, -w.rim_hw * 0.8),
            (well, w.rim_hw * 0.8),
            (bead, w.rim_hw),
        ],
        n,
        false,
        &[],
        (rim - 0.004, 0.0),
        202,
    );
    for j in 0..36 {
        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
        let a_rim = TAU * (j as f64 + 0.5) / 36.0;
        let a_hub = a_rim + if (j / 2) % 2 == 0 { 0.62 } else { -0.62 };
        let hub = [
            w.xc + w.hub * a_hub.cos(),
            side * w.hub_hw,
            zc + w.hub * a_hub.sin(),
        ];
        let tip = [
            w.xc + (well + 0.002) * a_rim.cos(),
            side * 0.004,
            zc + (well + 0.002) * a_rim.sin(),
        ];
        let across = mul(unit(cross(sub(tip, hub), [0.0, 1.0, 0.0])), 0.0016);
        let ribbon = [
            sub(hub, across),
            add(hub, across),
            add(tip, across),
            sub(tip, across),
        ];
        face_outward(b, col.chrome, &ribbon, &[true; 4], [w.xc, 0.0, zc], 203);
    }
    let (hr, hh) = (w.hub, w.hub_hw);
    revolve_outward(
        b,
        CRF_FRAME,
        centre,
        &[
            (0.013, -hh - 0.012),
            (hr, -hh),
            (hr * 0.7, -hh + 0.010),
            (hr * 0.7, hh - 0.010),
            (hr, hh),
            (0.013, hh + 0.012),
        ],
        12,
        true,
        &[],
        (hr * 0.45, 0.0),
        204,
    );
    let ds = w.disc_side;
    let (ya, yb) = (ds * (hh + 0.014), ds * (hh + 0.018));
    crf_disc(
        b,
        col.chrome,
        centre,
        (0.040, w.disc),
        8,
        0.008,
        [ya.min(yb), ya.max(yb)],
        205,
    );
    // Pinza: detrás de la barra izquierda adelante; sobre el basculante, por delante del eje, atrás.
    let a = if w.rear { 2.10_f64 } else { 0.35_f64 };
    let (cx, cz) = (w.xc + w.disc * 0.8 * a.cos(), zc + w.disc * 0.8 * a.sin());
    let (ca, cb) = (ds * (hh + 0.004), ds * (hh + 0.036));
    b.cuboid(
        CRF_ENGINE,
        [cx - 0.030, cx + 0.030],
        [ca.min(cb), ca.max(cb)],
        [cz - 0.024, cz + 0.024],
    );
    if w.rear {
        crf_disc(
            b,
            col.chrome,
            centre,
            (0.045, 0.100),
            0,
            0.0,
            [hh + 0.016, hh + 0.021],
            206,
        );
    }
}

/// Generador 3D de la motocicleta doble propósito **Honda CRF250L (`JBK-MD38`, 2012)**
/// sobre su plano acotado: `2,195 × 0,815 × 1,195 m` (el alto
/// publicado llega al borde de la careta del faro, sin espejos), batalla `1,445 m`,
/// despeje `0,255 m`, asiento a `0,875 m` y ruedas de rayos de `21"` y `18"`.
fn build_honda_crf250l(b: &mut Builder, c: &Ctx, col: MotoColors) {
    let l = c.l;
    let h = c.h;
    let half = c.half();
    let (kx, ky, kz) = (l / 2.195, half / 0.4075, h / 1.195);
    let p = |x: f64, y: f64, z: f64| -> Point3 { [x * kx, y * ky, z * kz] };
    let f = |table: &[[f64; 2]], x: f64| super::curves::monotone(table, x);
    let span = |from: f64, to: f64, count: usize| -> Vec<f64> {
        (0..=count)
            .map(|i| from + (to - from) * i as f64 / count as f64)
            .collect()
    };

    // =========================================================================
    // 1. RUEDAS DE RAYOS 3.00-21 Y 120/80-18 (radio real, posición del croquis)
    // =========================================================================
    let fw = c.wheels.first().copied();
    let rw = c.wheels.get(1).copied();
    let xf = fw.map_or(0.339 * kx, |w| w.x);
    let xr = rw.map_or(1.784 * kx, |w| w.x);
    let rf = (0.339 * kz).min(xf);
    let rr = (0.325 * kz).min(l - xr);
    crf_wheel(
        b,
        col,
        CrfWheel {
            xc: xf,
            r: rf,
            hw: fw.map_or(0.038, |w| (w.right - w.left) * 0.5),
            rim_hw: 0.021,
            rim: 0.2667 * kz,
            hub: 0.040,
            hub_hw: 0.044,
            disc: 0.128 * kz,
            disc_side: 1.0,
            rear: false,
        },
    );
    crf_wheel(
        b,
        col,
        CrfWheel {
            xc: xr,
            r: rr,
            hw: rw.map_or(0.060, |w| (w.right - w.left) * 0.5),
            rim_hw: 0.028,
            rim: 0.2286 * kz,
            hub: 0.052,
            hub_hw: 0.056,
            disc: 0.110 * kz,
            disc_side: -1.0,
            rear: true,
        },
    );

    // =========================================================================
    // 2. HORQUILLA INVERTIDA DE 27°35′ (BARRAS DORADAS, PROTECTORES BLANCOS),
    //    TIJAS, PIPA DE DIRECCIÓN Y GUARDABARROS DELANTERO ALTO
    // =========================================================================
    let (se, ce) = (27.0_f64 + 35.0 / 60.0).to_radians().sin_cos();
    // `t` metros por las barras desde el eje delantero y `s` hacia atrás, perpendicular a ellas.
    let fk =
        |t: f64, s: f64, y: f64| -> Point3 { [xf + t * se + s * ce, y * ky, rf + t * ce - s * se] };
    crf_pipe(
        b,
        col.chrome,
        &[[xf, -0.128 * ky, rf], [xf, 0.128 * ky, rf]],
        &[0.010, 0.010],
        8,
        &[],
        301,
    );
    for sg in [-1.0_f64, 1.0] {
        let yl = sg * 0.096;
        crf_pipe(
            b,
            CRF_ENGINE,
            &[fk(-0.032, 0.0, yl), fk(0.075, 0.0, yl)],
            &[0.026, 0.026],
            10,
            &[0, 5],
            302,
        );
        crf_pipe(
            b,
            col.chrome,
            &[fk(0.06, 0.0, yl), fk(0.40, 0.0, yl)],
            &[0.0215, 0.0215],
            10,
            &[0, 5],
            303,
        );
        crf_pipe(
            b,
            CRF_GOLD,
            &[fk(0.36, 0.0, yl), fk(0.835, 0.0, yl)],
            &[0.0285, 0.0285],
            12,
            &[0, 6],
            304,
        );
        crf_pipe(
            b,
            col.chrome,
            &[fk(0.835, 0.0, yl), fk(0.885, 0.0, yl)],
            &[0.021, 0.021],
            10,
            &[],
            305,
        );
        // Protector blanco de la barra interior: envuelve su frente y sus costados.
        let ahead = [-ce, 0.0, se];
        let (mut outer, mut inner) = (Vec::new(), Vec::new());
        for t in [0.035, 0.19, 0.345] {
            let axis = fk(t, 0.0, yl);
            let arc = |r: f64| -> Vec<Point3> {
                (0..7)
                    .map(|i| {
                        let th = (-105.0 + 35.0 * i as f64).to_radians();
                        add(
                            axis,
                            [
                                ahead[0] * r * th.cos(),
                                r * th.sin(),
                                ahead[2] * r * th.cos(),
                            ],
                        )
                    })
                    .collect()
            };
            outer.push(arc(0.0305));
            inner.push(arc(0.0265));
        }
        crf_shell(b, col.white, &outer, &inner, &[], 306);
    }
    for (t0, t1) in [(0.685, 0.720), (0.835, 0.862)] {
        let clamp: Vec<(f64, f64)> = [
            fk(t0, -0.036, 0.0),
            fk(t0, 0.090, 0.0),
            fk(t1, 0.090, 0.0),
            fk(t1, -0.036, 0.0),
        ]
        .iter()
        .map(|q| (q[0], q[2]))
        .collect();
        extrude_xz(b, col.chrome, &clamp, [-0.128 * ky, 0.128 * ky]);
    }
    crf_pipe(
        b,
        CRF_FRAME,
        &[fk(0.700, 0.057, 0.0), fk(0.845, 0.057, 0.0)],
        &[0.031, 0.031],
        12,
        &[0, 6],
        307,
    );

    // Guardabarros delantero alto: pico rojo bajo la tija inferior, de hombros marcados.
    let fender_top: &[[f64; 2]] = &[
        [0.10, 0.790],
        [0.18, 0.832],
        [0.26, 0.868],
        [0.34, 0.898],
        [0.42, 0.922],
        [0.50, 0.938],
        [0.58, 0.948],
        [0.64, 0.951],
        [0.70, 0.945],
    ];
    let fender_depth: &[[f64; 2]] = &[
        [0.10, 0.010],
        [0.18, 0.022],
        [0.26, 0.032],
        [0.34, 0.040],
        [0.42, 0.047],
        [0.50, 0.053],
        [0.58, 0.058],
        [0.64, 0.060],
        [0.70, 0.056],
    ];
    let fender_half: &[[f64; 2]] = &[
        [0.10, 0.018],
        [0.18, 0.034],
        [0.26, 0.046],
        [0.34, 0.054],
        [0.42, 0.059],
        [0.50, 0.062],
        [0.58, 0.063],
        [0.64, 0.062],
        [0.70, 0.058],
    ];
    let (mut outer, mut inner) = (Vec::new(), Vec::new());
    for x in span(0.10, 0.70, 10) {
        let (zt, d, w) = (f(fender_top, x), f(fender_depth, x), f(fender_half, x));
        let th = 0.004_f64.min(w * 0.3);
        // (fracción del ancho, altura) del canto del faldón a la cresta.
        let half_section = [
            (1.0, zt - d),
            (1.0, zt - 0.40 * d),
            (0.93, zt - 0.10 * d),
            (0.80, zt - 0.02 * d),
        ];
        let mut o = Vec::with_capacity(9);
        let mut i = Vec::with_capacity(9);
        for (k, &(fy, z)) in half_section.iter().enumerate() {
            o.push(p(x, fy * w, z));
            i.push(p(x, fy * (w - th), if k == 0 { z } else { z - th }));
        }
        o.push(p(x, 0.0, zt));
        i.push(p(x, 0.0, zt - th));
        for (k, &(fy, z)) in half_section.iter().enumerate().rev() {
            o.push(p(x, -fy * w, z));
            i.push(p(x, -fy * (w - th), if k == 0 { z } else { z - th }));
        }
        outer.push(o);
        inner.push(i);
    }
    crf_shell(b, col.paint, &outer, &inner, &[3, 5], 308);

    // =========================================================================
    // 3. CARETA BLANCA DEL FARO (SU BORDE SUPERIOR ES EL ALTO TOTAL), FARO,
    //    INTERMITENTES, TABLERO, MANILLAR Y PUÑOS HASTA EL ANCHO TOTAL
    // =========================================================================
    let cowl_half: &[[f64; 2]] = &[[0.955, 0.070], [1.04, 0.095], [1.13, 0.114], [1.195, 0.122]];
    let cowl_depth: &[[f64; 2]] = &[[0.955, 0.085], [1.195, 0.115]];
    let face_x = |z: f64| 0.488 + (z - 0.955) * 0.45;
    let (mut outer, mut inner) = (Vec::new(), Vec::new());
    for z in [0.955, 0.995, 1.040, 1.085, 1.130, 1.170, 1.195] {
        let (w, dd, x0) = (f(cowl_half, z), f(cowl_depth, z), face_x(z));
        let th = 0.004;
        // (fracción del ancho, retroceso desde el frente) del borde trasero al centro.
        let half_section = [(0.97, dd), (1.0, 0.55 * dd), (0.95, 0.012), (0.75, 0.002)];
        let mut o = Vec::with_capacity(9);
        let mut i = Vec::with_capacity(9);
        for &(fy, back) in &half_section {
            o.push(p(x0 + back, fy * w, z));
            i.push(p(x0 + back + th, fy * (w - th), z));
        }
        o.push(p(x0, 0.0, z));
        i.push(p(x0 + th, 0.0, z));
        for &(fy, back) in half_section.iter().rev() {
            o.push(p(x0 + back, -fy * w, z));
            i.push(p(x0 + back + th, -fy * (w - th), z));
        }
        outer.push(o);
        inner.push(i);
    }
    crf_shell(b, col.white, &outer, &inner, &[2, 6], 401);
    // Carcasa oscura del faro entre la careta y las barras.
    extrude_xz(
        b,
        col.trim,
        &[
            (0.560 * kx, 0.975 * kz),
            (0.690 * kx, 0.975 * kz),
            (0.735 * kx, 1.105 * kz),
            (0.640 * kx, 1.150 * kz),
        ],
        [-0.064 * ky, 0.064 * ky],
    );
    // Faro pentagonal sobre la cara inclinada de la careta, con su marco oscuro.
    let up = unit([0.45, 0.0, 1.0]);
    let forward = [-up[2], 0.0, up[0]];
    let lamp_at = [face_x(1.040), 0.0, 1.040];
    let pentagon = [
        (0.050, 0.068),
        (0.050, -0.068),
        (-0.014, -0.068),
        (-0.058, 0.0),
        (-0.014, 0.068),
    ];
    let lamp = |scale: f64, off: f64| -> Vec<Point3> {
        pentagon
            .iter()
            .map(|&(a, v)| {
                let q = add(
                    add(lamp_at, mul(up, a * scale)),
                    add([0.0, v * scale, 0.0], mul(forward, off)),
                );
                p(q[0], q[1], q[2])
            })
            .collect()
    };
    let depth = |d: f64| -> Point3 {
        let q = mul(forward, d);
        p(q[0], q[1], q[2])
    };
    b.prism(col.trim, &lamp(1.12, -0.006), depth(0.009));
    b.prism(col.headlamp, &lamp(1.0, 0.001), depth(0.004));
    for sg in [-1.0_f64, 1.0] {
        crf_pipe(
            b,
            col.trim,
            &[p(0.600, sg * 0.086, 1.035), p(0.600, sg * 0.150, 1.035)],
            &[0.0065, 0.0065],
            8,
            &[],
            402,
        );
        crf_pipe(
            b,
            CRF_AMBER,
            &[
                p(0.600, sg * 0.146, 1.035),
                p(0.594, sg * 0.178, 1.036),
                p(0.588, sg * 0.200, 1.037),
            ],
            &[0.014, 0.020, 0.016],
            8,
            &[0, 4],
            403,
        );
    }
    // Tablero digital tras la careta.
    b.cuboid(
        col.trim,
        [0.655 * kx, 0.725 * kx],
        [-0.064 * ky, 0.064 * ky],
        [1.108 * kz, 1.165 * kz],
    );
    b.cuboid(
        col.glass,
        [0.667 * kx, 0.713 * kx],
        [-0.050 * ky, 0.050 * ky],
        [1.165 * kz, 1.171 * kz],
    );
    // Manillar ancho (sin travesaño) que se abre y retrocede hacia los puños.
    let bar_half = [
        (0.860, 0.330, 1.166),
        (0.852, 0.270, 1.162),
        (0.818, 0.200, 1.152),
        (0.786, 0.120, 1.143),
    ];
    let mut bar: Vec<Point3> = bar_half.iter().map(|&(x, y, z)| p(x, y, z)).collect();
    bar.push(p(0.774, 0.0, 1.140));
    bar.extend(bar_half.iter().rev().map(|&(x, y, z)| p(x, -y, z)));
    let bar_radii = vec![0.011; bar.len()];
    crf_pipe(b, col.trim, &bar, &bar_radii, 8, &[0, 4], 404);
    for sg in [-1.0_f64, 1.0] {
        crf_pipe(
            b,
            col.trim,
            &[p(0.860, sg * 0.290, 1.166), p(0.860, sg * 0.398, 1.166)],
            &[0.016, 0.016],
            10,
            &[0, 5],
            405,
        );
        crf_pipe(
            b,
            col.chrome,
            &[p(0.860, sg * 0.397, 1.166), p(0.860, sg * 0.4075, 1.166)],
            &[0.0135, 0.0135],
            10,
            &[],
            406,
        );
        let (ya, yb) = (sg * 0.252 * ky, sg * 0.288 * ky);
        b.cuboid(
            col.trim,
            [0.838 * kx, 0.878 * kx],
            [ya.min(yb), ya.max(yb)],
            [1.146 * kz, 1.182 * kz],
        );
        crf_pipe(
            b,
            col.chrome,
            &[
                p(0.846, sg * 0.262, 1.168),
                p(0.808, sg * 0.300, 1.162),
                p(0.820, sg * 0.385, 1.158),
            ],
            &[0.0055, 0.0055, 0.0055],
            8,
            &[],
            407,
        );
        let (ya, yb) = (sg * 0.026 * ky, sg * 0.052 * ky);
        b.cuboid(
            col.chrome,
            [0.752 * kx, 0.792 * kx],
            [ya.min(yb), ya.max(yb)],
            [1.104 * kz, 1.150 * kz],
        );
    }
    // Bomba del freno delantero a la derecha.
    b.cuboid(
        col.trim,
        [0.826 * kx, 0.862 * kx],
        [-0.246 * ky, -0.206 * ky],
        [1.158 * kz, 1.186 * kz],
    );

    // =========================================================================
    // 4. ESTANQUE NEGRO, ALETAS DEL RADIADOR ROJAS Y BLANCAS, ASIENTO ROJO
    //    (0,875 m), TAPAS LATERALES Y COLÍN BLANCOS, PILOTO E INTERMITENTES
    // =========================================================================
    let tank_top: &[[f64; 2]] = &[
        [0.745, 0.990],
        [0.80, 1.022],
        [0.87, 1.042],
        [0.94, 1.046],
        [1.00, 1.030],
        [1.07, 0.995],
    ];
    let tank_half: &[[f64; 2]] = &[
        [0.745, 0.060],
        [0.80, 0.088],
        [0.87, 0.104],
        [0.94, 0.106],
        [1.00, 0.094],
        [1.07, 0.064],
    ];
    let rings: Vec<Vec<Point3>> = span(0.745, 1.07, 8)
        .into_iter()
        .map(|x| {
            let (zt, wt) = (f(tank_top, x), f(tank_half, x));
            let (wb, zb) = (wt + 0.012, 0.860);
            [
                (0.0, zt),
                (0.55 * wt, zt - 0.004),
                (wt, zt - 0.028),
                (wb, zt - 0.090),
                (0.9 * wb, zb),
                (-0.9 * wb, zb),
                (-wb, zt - 0.090),
                (-wt, zt - 0.028),
                (-0.55 * wt, zt - 0.004),
            ]
            .iter()
            .map(|&(y, z)| p(x, y, z))
            .collect()
        })
        .collect();
    loft_outward(b, col.trim, &rings, &[2, 7], 501);
    crf_pipe(
        b,
        col.chrome,
        &[p(0.905, 0.0, 1.036), p(0.905, 0.0, 1.060)],
        &[0.030, 0.030],
        14,
        &[],
        502,
    );
    extrude_xz(
        b,
        CRF_ENGINE,
        &[
            (0.732 * kx, 0.640 * kz),
            (0.772 * kx, 0.636 * kz),
            (0.802 * kx, 0.900 * kz),
            (0.762 * kx, 0.906 * kz),
        ],
        [-0.120 * ky, 0.120 * ky],
    );

    // Aletas del radiador: el frente y lo alto en rojo, lo bajo y lo trasero en blanco,
    // con el corte en diagonal de la gráfica de fábrica.
    let shroud_bottom: &[[f64; 2]] = &[
        [0.635, 0.668],
        [0.66, 0.640],
        [0.70, 0.626],
        [0.74, 0.645],
        [0.79, 0.688],
        [0.84, 0.732],
        [0.90, 0.770],
        [0.96, 0.790],
        [1.01, 0.805],
        [1.06, 0.815],
    ];
    let shroud_top: &[[f64; 2]] = &[
        [0.635, 0.742],
        [0.66, 0.828],
        [0.70, 0.905],
        [0.74, 0.962],
        [0.79, 1.000],
        [0.84, 1.018],
        [0.90, 1.028],
        [0.96, 0.998],
        [1.01, 0.965],
        [1.06, 0.935],
    ];
    let shroud_yb: &[[f64; 2]] = &[
        [0.635, 0.150],
        [0.70, 0.168],
        [0.80, 0.158],
        [0.90, 0.146],
        [1.06, 0.138],
    ];
    let shroud_ym: &[[f64; 2]] = &[
        [0.635, 0.168],
        [0.70, 0.205],
        [0.80, 0.200],
        [0.90, 0.176],
        [1.06, 0.150],
    ];
    let shroud_yt: &[[f64; 2]] = &[
        [0.635, 0.160],
        [0.70, 0.165],
        [0.75, 0.135],
        [0.80, 0.093],
        [0.90, 0.106],
        [1.00, 0.118],
        [1.06, 0.125],
    ];
    // Fracción de altura donde el rojo da paso al blanco.
    let split = |x: f64| -> f64 {
        if x <= 0.73 {
            0.0
        } else if x >= 0.93 {
            1.0
        } else {
            let zb = f(shroud_bottom, x);
            let zt = f(shroud_top, x);
            ((0.66 + (x - 0.73) * (0.36 / 0.20) - zb) / (zt - zb)).clamp(0.0, 1.0)
        }
    };
    let stations = [
        0.635, 0.67, 0.70, 0.73, 0.77, 0.81, 0.85, 0.89, 0.93, 0.98, 1.02, 1.06,
    ];
    for sg in [-1.0_f64, 1.0] {
        let section = |x: f64, t0: f64, t1: f64| -> (Vec<Point3>, Vec<Point3>) {
            let (zb, zt) = (f(shroud_bottom, x), f(shroud_top, x));
            let (yb, ym, yt) = (f(shroud_yb, x), f(shroud_ym, x), f(shroud_yt, x));
            let yc = 2.0 * ym - (yb + yt) * 0.5;
            let mut o = Vec::with_capacity(4);
            let mut i = Vec::with_capacity(4);
            for k in 0..4 {
                let t = t0 + (t1 - t0) * k as f64 / 3.0;
                let y = (1.0 - t) * (1.0 - t) * yb + 2.0 * t * (1.0 - t) * yc + t * t * yt;
                let z = zb + (zt - zb) * t;
                o.push(p(x, sg * y, z));
                i.push(p(x, sg * (y - 0.005), z));
            }
            (o, i)
        };
        for (rgb, from, to, upper) in [
            (col.paint, 0.635, 0.93, true),
            (col.white, 0.73, 1.06, false),
        ] {
            let (mut outer, mut inner) = (Vec::new(), Vec::new());
            for &x in stations
                .iter()
                .filter(|&&x| x >= from - 1e-9 && x <= to + 1e-9)
            {
                let cut = split(x);
                let (o, i) = if upper {
                    section(x, cut, 1.0)
                } else {
                    section(x, 0.0, cut)
                };
                outer.push(o);
                inner.push(i);
            }
            crf_shell(b, rgb, &outer, &inner, &[], 503);
        }
    }

    // Asiento largo y plano en rojo: sube sobre el estanque y baja a 0,875 m.
    let seat_top: &[[f64; 2]] = &[
        [0.97, 1.052],
        [1.02, 1.036],
        [1.08, 0.996],
        [1.15, 0.932],
        [1.22, 0.890],
        [1.29, 0.875],
        [1.38, 0.883],
        [1.48, 0.901],
        [1.58, 0.921],
        [1.68, 0.941],
        [1.745, 0.950],
    ];
    let seat_bottom: &[[f64; 2]] = &[
        [0.97, 1.024],
        [1.02, 0.992],
        [1.08, 0.940],
        [1.15, 0.872],
        [1.22, 0.830],
        [1.29, 0.815],
        [1.38, 0.818],
        [1.48, 0.836],
        [1.58, 0.860],
        [1.68, 0.888],
        [1.745, 0.905],
    ];
    let seat_half: &[[f64; 2]] = &[
        [0.97, 0.026],
        [1.02, 0.052],
        [1.08, 0.074],
        [1.15, 0.090],
        [1.25, 0.102],
        [1.40, 0.108],
        [1.55, 0.106],
        [1.68, 0.096],
        [1.745, 0.088],
    ];
    // Sección de asiento y colín: lomo apenas curvo, hombros marcados y fondo plano.
    let saddle = |x: f64, zt: f64, zb: f64, wt: f64| -> Vec<Point3> {
        let wb = wt + 0.010;
        [
            (0.0, zt),
            (0.6 * wt, zt - 0.004),
            (wt, zt - 0.014),
            (wb, zb + 0.008),
            (0.85 * wb, zb),
            (-0.85 * wb, zb),
            (-wb, zb + 0.008),
            (-wt, zt - 0.014),
            (-0.6 * wt, zt - 0.004),
        ]
        .iter()
        .map(|&(y, z)| p(x, y, z))
        .collect()
    };
    let rings: Vec<Vec<Point3>> = span(0.97, 1.745, 13)
        .into_iter()
        .map(|x| saddle(x, f(seat_top, x), f(seat_bottom, x), f(seat_half, x)))
        .collect();
    loft_outward(b, col.paint, &rings, &[2, 7], 601);

    // Tapas laterales blancas bajo el asiento (su borde alto queda dentro del asiento);
    // a la derecha su borde inferior libra el silenciador.
    let side_low: &[[f64; 2]] = &[
        [1.03, 0.830],
        [1.08, 0.700],
        [1.14, 0.615],
        [1.22, 0.604],
        [1.32, 0.612],
        [1.44, 0.645],
        [1.56, 0.700],
        [1.68, 0.770],
        [1.80, 0.845],
    ];
    let muffler_a = [1.455, -0.150, 0.650];
    let muffler_b = [1.945, -0.150, 0.858];
    let muffler_top = |x: f64| {
        muffler_a[2]
            + (x - muffler_a[0]) * (muffler_b[2] - muffler_a[2]) / (muffler_b[0] - muffler_a[0])
            + 0.070
    };
    for sg in [-1.0_f64, 1.0] {
        let (mut outer, mut inner) = (Vec::new(), Vec::new());
        for x in span(1.03, 1.80, 11) {
            let under = x.min(1.745);
            let mut zt = f(seat_bottom, under) + 0.010;
            if x < 1.065 {
                // Su frente queda tras la aleta del radiador.
                zt = zt.min(f(shroud_top, x) - 0.010);
            }
            let mut zb = f(side_low, x);
            if sg < 0.0 && x > 1.40 {
                zb = zb.max(muffler_top(x));
            }
            let (yb, ym, yt) = (0.124, 0.140, (f(seat_half, under) - 0.002).min(0.106));
            let yc = 2.0 * ym - (yb + yt) * 0.5;
            let mut o = Vec::with_capacity(4);
            let mut i = Vec::with_capacity(4);
            for k in 0..4 {
                let t = k as f64 / 3.0;
                let y = (1.0 - t) * (1.0 - t) * yb + 2.0 * t * (1.0 - t) * yc + t * t * yt;
                let z = zb + (zt - zb) * t;
                o.push(p(x, sg * y, z));
                i.push(p(x, sg * (y - 0.005), z));
            }
            outer.push(o);
            inner.push(i);
        }
        crf_shell(b, col.white, &outer, &inner, &[], 602);
    }
    // Caja del filtro y guardabarros interior negros entre las tapas.
    extrude_xz(
        b,
        col.trim,
        &[
            (1.10 * kx, 0.700 * kz),
            (1.40 * kx, 0.680 * kz),
            (1.62 * kx, 0.780 * kz),
            (1.62 * kx, 0.800 * kz),
            (1.10 * kx, 0.800 * kz),
        ],
        [-0.100 * ky, 0.100 * ky],
    );

    // Colín blanco que monta sobre el final del asiento y remata en el piloto.
    let tail_top: &[[f64; 2]] = &[
        [1.72, 0.956],
        [1.78, 0.966],
        [1.86, 0.976],
        [1.94, 0.986],
        [2.02, 0.996],
        [2.08, 1.000],
        [2.12, 0.992],
        [2.15, 0.966],
    ];
    let tail_bottom: &[[f64; 2]] = &[
        [1.72, 0.900],
        [1.80, 0.906],
        [1.90, 0.914],
        [2.00, 0.921],
        [2.08, 0.926],
        [2.15, 0.930],
    ];
    let tail_half: &[[f64; 2]] = &[
        [1.72, 0.100],
        [1.80, 0.094],
        [1.90, 0.085],
        [2.00, 0.074],
        [2.08, 0.063],
        [2.15, 0.052],
    ];
    let rings: Vec<Vec<Point3>> = span(1.72, 2.15, 11)
        .into_iter()
        .map(|x| saddle(x, f(tail_top, x), f(tail_bottom, x), f(tail_half, x)))
        .collect();
    loft_outward(b, col.white, &rings, &[2, 7], 603);
    b.cuboid(
        col.taillamp,
        [2.126 * kx, 2.158 * kx],
        [-0.042 * ky, 0.042 * ky],
        [0.934 * kz, 0.962 * kz],
    );
    for sg in [-1.0_f64, 1.0] {
        crf_pipe(
            b,
            col.trim,
            &[p(2.035, sg * 0.050, 0.918), p(2.035, sg * 0.112, 0.918)],
            &[0.006, 0.006],
            8,
            &[],
            604,
        );
        crf_pipe(
            b,
            CRF_AMBER,
            &[
                p(2.035, sg * 0.108, 0.918),
                p(2.040, sg * 0.132, 0.919),
                p(2.046, sg * 0.152, 0.920),
            ],
            &[0.013, 0.018, 0.015],
            8,
            &[0, 4],
            605,
        );
    }
    // Portapatente negro colgado bajo el colín hasta el largo total y su placa.
    extrude_xz(
        b,
        col.trim,
        &[
            (1.985 * kx, 0.912 * kz),
            (2.105 * kx, 0.924 * kz),
            (l, 0.632 * kz),
        ],
        [-0.062 * ky, 0.062 * ky],
    );
    let (ea, eb): ([f64; 2], [f64; 2]) = ([2.105, 0.924], [2.195, 0.632]);
    let normal = {
        let (dx, dz) = (eb[0] - ea[0], eb[1] - ea[1]);
        let len = dx.hypot(dz);
        (-dz / len, dx / len)
    };
    let along_edge = |t: f64, off: f64, y: f64| -> Point3 {
        p(
            ea[0] + (eb[0] - ea[0]) * t + normal.0 * off,
            y,
            ea[1] + (eb[1] - ea[1]) * t + normal.1 * off,
        )
    };
    b.prism(
        col.white,
        &[
            along_edge(0.40, 0.001, -0.080),
            along_edge(0.90, 0.001, -0.080),
            along_edge(0.90, 0.001, 0.080),
            along_edge(0.40, 0.001, 0.080),
        ],
        sub(along_edge(0.0, 0.004, 0.0), along_edge(0.0, 0.001, 0.0)),
    );

    // =========================================================================
    // 5. BASTIDOR DE DOBLE VIGA, MOTOR DOHC DE 249 cm³, CUBRECÁRTER (0,255 m),
    //    ESCAPE A LA DERECHA, BASCULANTE PRO-LINK, CADENA Y ESTRIBERAS
    // =========================================================================
    for sg in [-1.0_f64, 1.0] {
        let spar = [
            p(0.722, sg * 0.035, 0.935),
            p(0.860, sg * 0.092, 0.880),
            p(1.000, sg * 0.096, 0.820),
            p(1.160, sg * 0.096, 0.680),
            p(1.250, sg * 0.100, 0.560),
        ];
        crf_pipe(b, CRF_FRAME, &spar, &[0.020; 5], 8, &[0, 4], 801);
        let (ya, yb) = (sg * 0.096 * ky, sg * 0.124 * ky);
        extrude_xz(
            b,
            CRF_FRAME,
            &[
                (1.215 * kx, 0.640 * kz),
                (1.300 * kx, 0.645 * kz),
                (1.355 * kx, 0.520 * kz),
                (1.350 * kx, 0.340 * kz),
                (1.280 * kx, 0.300 * kz),
                (1.215 * kx, 0.420 * kz),
            ],
            [ya.min(yb), ya.max(yb)],
        );
        let cradle = [
            p(0.772, 0.0, 0.405),
            p(0.795, sg * 0.045, 0.335),
            p(0.880, sg * 0.070, 0.292),
            p(1.120, sg * 0.078, 0.290),
            p(1.260, sg * 0.090, 0.320),
            p(1.300, sg * 0.100, 0.380),
        ];
        crf_pipe(b, CRF_FRAME, &cradle, &[0.0145; 6], 8, &[0, 4], 802);
        let upper = [
            p(1.080, sg * 0.100, 0.820),
            p(1.400, sg * 0.085, 0.842),
            p(1.600, sg * 0.078, 0.866),
            p(1.800, sg * 0.072, 0.895),
        ];
        crf_pipe(b, CRF_FRAME, &upper, &[0.011; 4], 8, &[0, 4], 803);
        let strut = [
            p(1.240, sg * 0.106, 0.585),
            p(1.480, sg * 0.090, 0.720),
            p(1.720, sg * 0.078, 0.872),
        ];
        crf_pipe(b, CRF_FRAME, &strut, &[0.011; 3], 8, &[0, 4], 804);
        // Estriberas del piloto y del acompañante.
        crf_pipe(
            b,
            CRF_FRAME,
            &[p(1.255, sg * 0.115, 0.385), p(1.255, sg * 0.205, 0.385)],
            &[0.013, 0.013],
            8,
            &[0, 4],
            805,
        );
        crf_pipe(
            b,
            CRF_FRAME,
            &[p(1.520, sg * 0.088, 0.548), p(1.520, sg * 0.160, 0.552)],
            &[0.010, 0.010],
            8,
            &[0, 4],
            806,
        );
        // Brazo del basculante de aluminio, ahusado hacia el eje trasero.
        let (ya, yb) = (sg * 0.088 * ky, sg * 0.118 * ky);
        extrude_xz(
            b,
            CRF_FRAME,
            &[
                (1.305 * kx, 0.418 * kz),
                (1.390 * kx, 0.392 * kz),
                (1.800 * kx, 0.302 * kz),
                (1.826 * kx, 0.325 * kz),
                (1.800 * kx, 0.350 * kz),
                (1.390 * kx, 0.482 * kz),
                (1.305 * kx, 0.474 * kz),
            ],
            [ya.min(yb), ya.max(yb)],
        );
    }
    crf_pipe(
        b,
        CRF_FRAME,
        &[
            p(0.680, 0.0, 0.860),
            p(0.712, 0.0, 0.700),
            p(0.742, 0.0, 0.520),
            p(0.772, 0.0, 0.405),
        ],
        &[0.020; 4],
        8,
        &[0, 4],
        807,
    );
    // Pedal de freno a la derecha, cambio y caballete lateral a la izquierda.
    crf_pipe(
        b,
        CRF_FRAME,
        &[
            p(1.250, -0.130, 0.362),
            p(1.150, -0.152, 0.330),
            p(1.080, -0.156, 0.328),
        ],
        &[0.007; 3],
        8,
        &[],
        808,
    );
    crf_pipe(
        b,
        CRF_FRAME,
        &[
            p(1.215, 0.115, 0.415),
            p(1.140, 0.134, 0.350),
            p(1.105, 0.140, 0.340),
        ],
        &[0.007; 3],
        8,
        &[],
        809,
    );
    crf_pipe(
        b,
        CRF_FRAME,
        &[p(1.230, 0.128, 0.330), p(1.470, 0.118, 0.350)],
        &[0.010, 0.010],
        8,
        &[0, 4],
        810,
    );
    extrude_xz(
        b,
        CRF_FRAME,
        &[
            (1.400 * kx, 0.395 * kz),
            (1.460 * kx, 0.385 * kz),
            (1.460 * kx, 0.470 * kz),
            (1.400 * kx, 0.478 * kz),
        ],
        [-0.090 * ky, 0.090 * ky],
    );
    crf_pipe(
        b,
        col.chrome,
        &[p(1.330, -0.130, 0.446), p(1.330, 0.130, 0.446)],
        &[0.016, 0.016],
        10,
        &[],
        811,
    );
    crf_pipe(
        b,
        col.chrome,
        &[[xr, -0.128 * ky, rr], [xr, 0.128 * ky, rr]],
        &[0.011, 0.011],
        8,
        &[],
        812,
    );
    // Monoamortiguador Pro-Link con su resorte oscuro.
    crf_pipe(
        b,
        CRF_ENGINE,
        &[p(1.262, 0.0, 0.800), p(1.345, 0.0, 0.420)],
        &[0.022, 0.022],
        10,
        &[0, 5],
        813,
    );
    crf_pipe(
        b,
        col.trim,
        &[p(1.270, 0.0, 0.745), p(1.330, 0.0, 0.500)],
        &[0.034, 0.034],
        10,
        &[0, 5],
        814,
    );
    // Cadena a la izquierda, del piñón a la corona, y tapa del piñón.
    for dz in [0.047, -0.047] {
        crf_pipe(
            b,
            col.trim,
            &[
                p(1.268, 0.076, 0.405 + dz),
                [xr, 0.076 * ky, rr + dz.signum() * 0.101 * kz],
            ],
            &[0.0075, 0.0075],
            8,
            &[0, 4],
            815,
        );
    }
    b.cuboid(
        col.trim,
        [1.205 * kx, 1.300 * kx],
        [0.098 * ky, 0.122 * ky],
        [0.360 * kz, 0.470 * kz],
    );

    // Motor monocilíndrico: cárter, tapas de embrague (derecha) y del alternador
    // (izquierda), cilindro, culata y tapa de válvulas.
    extrude_xz(
        b,
        CRF_ENGINE,
        &[
            (0.885 * kx, 0.405 * kz),
            (0.925 * kx, 0.318 * kz),
            (1.020 * kx, 0.290 * kz),
            (1.200 * kx, 0.292 * kz),
            (1.300 * kx, 0.340 * kz),
            (1.318 * kx, 0.455 * kz),
            (1.250 * kx, 0.545 * kz),
            (1.060 * kx, 0.565 * kz),
            (0.905 * kx, 0.520 * kz),
        ],
        [-0.098 * ky, 0.098 * ky],
    );
    crf_pipe(
        b,
        CRF_FRAME,
        &[p(1.170, -0.096, 0.420), p(1.170, -0.128, 0.420)],
        &[0.088, 0.088],
        16,
        &[],
        816,
    );
    crf_pipe(
        b,
        CRF_FRAME,
        &[p(1.050, 0.096, 0.410), p(1.050, 0.124, 0.410)],
        &[0.080, 0.080],
        16,
        &[],
        817,
    );
    extrude_xz(
        b,
        CRF_ENGINE,
        &[
            (0.905 * kx, 0.545 * kz),
            (1.075 * kx, 0.550 * kz),
            (1.045 * kx, 0.712 * kz),
            (0.872 * kx, 0.705 * kz),
        ],
        [-0.072 * ky, 0.072 * ky],
    );
    extrude_xz(
        b,
        CRF_ENGINE,
        &[
            (0.868 * kx, 0.700 * kz),
            (1.050 * kx, 0.708 * kz),
            (1.040 * kx, 0.790 * kz),
            (0.872 * kx, 0.790 * kz),
        ],
        [-0.082 * ky, 0.082 * ky],
    );
    extrude_xz(
        b,
        col.trim,
        &[
            (0.885 * kx, 0.790 * kz),
            (1.025 * kx, 0.790 * kz),
            (1.010 * kx, 0.828 * kz),
            (0.900 * kx, 0.826 * kz),
        ],
        [-0.066 * ky, 0.066 * ky],
    );
    // Manguera del radiador por delante del motor.
    crf_pipe(
        b,
        col.trim,
        &[
            p(0.745, -0.045, 0.655),
            p(0.722, -0.050, 0.560),
            p(0.732, -0.055, 0.470),
            p(0.782, -0.058, 0.430),
            p(0.850, -0.060, 0.448),
            p(0.900, -0.062, 0.460),
        ],
        &[0.0135; 6],
        8,
        &[0, 4],
        818,
    );
    // Cubrecárter de aluminio: su punto más bajo es el despeje publicado.
    curved_plate_y(
        b,
        col.chrome,
        &[
            (0.832 * kx, 0.392 * kz),
            (0.872 * kx, 0.305 * kz),
            (0.940 * kx, 0.264 * kz),
            (1.040 * kx, 0.255 * kz),
            (1.230 * kx, 0.255 * kz),
            (1.300 * kx, 0.282 * kz),
        ],
        &[
            (0.840 * kx, 0.396 * kz),
            (0.879 * kx, 0.312 * kz),
            (0.945 * kx, 0.272 * kz),
            (1.040 * kx, 0.263 * kz),
            (1.228 * kx, 0.263 * kz),
            (1.293 * kx, 0.288 * kz),
        ],
        [-0.098 * ky, 0.098 * ky],
    );
    // Escape: colector por delante y bajo el motor hasta el silenciador cónico derecho.
    let header: Vec<Point3> = [
        (0.880, -0.035, 0.680),
        (0.845, -0.070, 0.625),
        (0.812, -0.092, 0.540),
        (0.800, -0.105, 0.440),
        (0.818, -0.115, 0.355),
        (0.880, -0.125, 0.305),
        (1.000, -0.130, 0.292),
        (1.150, -0.132, 0.298),
        (1.270, -0.132, 0.330),
        (1.360, -0.140, 0.450),
        (1.410, -0.145, 0.560),
        (1.460, -0.150, 0.650),
    ]
    .iter()
    .map(|&(x, y, z)| p(x, y, z))
    .collect();
    let header_radii = vec![0.0175; header.len()];
    crf_pipe(b, col.chrome, &header, &header_radii, 10, &[0, 5], 819);
    let muffler = |t: f64| -> Point3 {
        let q = add(muffler_a, mul(sub(muffler_b, muffler_a), t));
        p(q[0], q[1], q[2])
    };
    crf_pipe(
        b,
        col.trim,
        &[
            muffler(0.0),
            muffler(0.08),
            muffler(0.30),
            muffler(0.70),
            muffler(0.96),
            muffler(1.0),
        ],
        &[0.034, 0.050, 0.058, 0.064, 0.064, 0.061],
        16,
        &[0, 8],
        820,
    );
    crf_pipe(
        b,
        col.chrome,
        &[muffler(0.998), muffler(1.055)],
        &[0.058, 0.050],
        16,
        &[],
        821,
    );
    crf_pipe(
        b,
        col.trim,
        &[muffler(1.05), muffler(1.075)],
        &[0.017, 0.017],
        10,
        &[],
        822,
    );
}

// ===========================================================================
// HONDA GYRO CANOPY (2BH-TA03): PIEZAS PROPIAS (solo las usa
// `build_honda_gyro_canopy`; las superficies salen de las piezas del PCX160)
// ===========================================================================

/// Ámbar suave de los intermitentes.
const GYRO_AMBER: [u8; 3] = [228, 166, 92];
/// Gris aluminio del motor, del eje trasero, de los tambores de freno, de los
/// amortiguadores y del interior de la llanta delantera.
const GYRO_METAL: [u8; 3] = [150, 155, 162];

/// Fracciones del medio ancho de los puntos del frente del carenado, del
/// parabrisas y del techo: el borde bajo del parabrisas cae sobre la tapa del
/// carenado y el alto sobre el canto delantero del techo.
const GYRO_SPAN: [f64; 6] = [0.0, 0.35, 0.60, 0.82, 0.95, 1.0];

/// Carenado delantero por alturas: z, x del frente en el eje, medio ancho y x
/// del borde trasero en el costado, donde empieza el escudo interior oscuro.
const GYRO_COWL: [[f64; 4]; 13] = [
    [0.575, 0.232, 0.228, 0.360],
    [0.600, 0.220, 0.230, 0.362],
    [0.625, 0.212, 0.232, 0.364],
    [0.666, 0.214, 0.234, 0.370],
    [0.700, 0.220, 0.236, 0.377],
    [0.731, 0.228, 0.237, 0.385],
    [0.780, 0.243, 0.240, 0.397],
    [0.850, 0.256, 0.255, 0.417],
    [0.900, 0.268, 0.262, 0.431],
    [0.950, 0.284, 0.258, 0.446],
    [0.990, 0.302, 0.251, 0.464],
    [1.010, 0.309, 0.248, 0.478],
    [1.025, 0.312, 0.245, 0.490],
];

/// Escudo interior oscuro por alturas: z, x de la cara delantera (detrás de
/// la rueda abajo), x de la cara de las rodillas (baja curva hasta el piso) y
/// medio ancho; arriba, la repisa.
const GYRO_SHIELD: [[f64; 4]; 11] = [
    [0.262, 0.545, 0.735, 0.230],
    [0.300, 0.535, 0.698, 0.230],
    [0.350, 0.512, 0.670, 0.230],
    [0.420, 0.482, 0.638, 0.230],
    [0.480, 0.445, 0.618, 0.230],
    [0.540, 0.400, 0.606, 0.230],
    [0.600, 0.330, 0.603, 0.224],
    [0.670, 0.330, 0.604, 0.228],
    [0.750, 0.330, 0.624, 0.233],
    [0.815, 0.330, 0.648, 0.243],
    [0.865, 0.330, 0.652, 0.249],
];

/// Piernas blancas del escudo a los lados de la rueda: z, x del frente y x del
/// borde con el escudo oscuro en el costado.
const GYRO_LEG: [[f64; 3]; 7] = [
    [0.262, 0.490, 0.560],
    [0.300, 0.440, 0.500],
    [0.350, 0.390, 0.452],
    [0.420, 0.330, 0.420],
    [0.500, 0.275, 0.392],
    [0.560, 0.248, 0.370],
    [0.590, 0.240, 0.366],
];

/// Piso: media sección (y, z) del fondo en el eje al tapete, con el faldón
/// blanco y el borde alto del costado.
const GYRO_FLOOR: [[f64; 2]; 8] = [
    [0.0, 0.205],
    [0.200, 0.205],
    [0.238, 0.222],
    [0.244, 0.262],
    [0.236, 0.276],
    [0.214, 0.272],
    [0.205, 0.262],
    [0.0, 0.262],
];

/// Caja oscura bajo el asiento por alturas: z, x del frente (cóncavo hasta el
/// piso), x de atrás (dentro de la espina) y medio ancho.
const GYRO_SEAT_BASE: [[f64; 4]; 9] = [
    [0.262, 0.975, 1.120, 0.190],
    [0.300, 0.995, 1.150, 0.192],
    [0.330, 1.010, 1.185, 0.192],
    [0.370, 1.040, 1.225, 0.192],
    [0.420, 1.049, 1.268, 0.192],
    [0.470, 1.042, 1.310, 0.190],
    [0.520, 1.011, 1.350, 0.188],
    [0.570, 0.972, 1.385, 0.185],
    [0.612, 0.950, 1.400, 0.180],
];

/// Espina blanca del bastidor, del final del piso al respaldo: x y z del borde
/// delantero alto y x y z del trasero bajo, en el costado.
const GYRO_SPINE: [[f64; 4]; 8] = [
    [1.020, 0.272, 0.985, 0.215],
    [1.060, 0.300, 1.050, 0.222],
    [1.110, 0.345, 1.115, 0.255],
    [1.160, 0.400, 1.175, 0.300],
    [1.215, 0.462, 1.235, 0.355],
    [1.275, 0.532, 1.300, 0.420],
    [1.330, 0.597, 1.360, 0.480],
    [1.395, 0.660, 1.430, 0.520],
];

/// Asiento: x, z y medio ancho de la base y z del lomo, a la altura de asiento
/// publicada (0,700 m) en el medio.
const GYRO_SEAT: [[f64; 4]; 10] = [
    [0.900, 0.612, 0.055, 0.648],
    [0.915, 0.604, 0.105, 0.674],
    [0.940, 0.600, 0.135, 0.695],
    [0.980, 0.598, 0.150, 0.706],
    [1.060, 0.598, 0.160, 0.704],
    [1.160, 0.598, 0.166, 0.701],
    [1.240, 0.600, 0.170, 0.711],
    [1.290, 0.602, 0.170, 0.726],
    [1.322, 0.606, 0.166, 0.736],
    [1.340, 0.612, 0.158, 0.738],
];

/// Cola blanca bajo la plataforma: x, z del fondo y medio ancho.
const GYRO_TAIL: [[f64; 3]; 7] = [
    [1.420, 0.508, 0.210],
    [1.500, 0.522, 0.210],
    [1.600, 0.545, 0.209],
    [1.700, 0.570, 0.207],
    [1.780, 0.588, 0.204],
    [1.830, 0.598, 0.200],
    [1.850, 0.604, 0.196],
];

/// Carrocería trasera fija (motor, diferencial y guardabarros de las dos
/// ruedas): x, z del lomo y z del borde bajo del costado, que sube en arco
/// sobre cada rueda.
const GYRO_MODULE: [[f64; 3]; 12] = [
    [1.300, 0.360, 0.295],
    [1.330, 0.420, 0.282],
    [1.370, 0.478, 0.268],
    [1.400, 0.498, 0.256],
    [1.450, 0.505, 0.240],
    [1.480, 0.505, 0.272],
    [1.520, 0.505, 0.318],
    [1.580, 0.505, 0.348],
    [1.657, 0.502, 0.362],
    [1.730, 0.488, 0.348],
    [1.775, 0.455, 0.322],
    [1.800, 0.420, 0.300],
];

/// Guardabarros delantero: x, z del lomo, z del borde bajo de los costados y
/// medio ancho; la punta es el pico delantero.
const GYRO_FENDER: [[f64; 4]; 10] = [
    [0.055, 0.447, 0.440, 0.030],
    [0.070, 0.468, 0.415, 0.050],
    [0.095, 0.497, 0.390, 0.066],
    [0.130, 0.526, 0.372, 0.077],
    [0.170, 0.546, 0.362, 0.082],
    [0.220, 0.560, 0.357, 0.084],
    [0.280, 0.569, 0.356, 0.085],
    [0.340, 0.574, 0.360, 0.085],
    [0.400, 0.576, 0.370, 0.085],
    [0.430, 0.576, 0.380, 0.085],
];

/// Cubierta del manubrio con el tablero: x, medio ancho, z de abajo y de
/// arriba.
const GYRO_COVER: [[f64; 4]; 6] = [
    [0.505, 0.040, 0.862, 0.930],
    [0.530, 0.085, 0.858, 0.972],
    [0.575, 0.108, 0.858, 0.995],
    [0.625, 0.112, 0.860, 1.006],
    [0.660, 0.100, 0.868, 1.004],
    [0.680, 0.065, 0.885, 0.992],
];

/// Parabrisas del borde bajo (0) al techo (1): avance normalizado en x y en z
/// por el eje y junto a los pilares.
const GYRO_SCREEN: [[f64; 5]; 9] = [
    [0.000, 0.000, 0.000, 0.000, 0.000],
    [0.125, 0.142, 0.181, 0.070, 0.107],
    [0.250, 0.283, 0.362, 0.155, 0.232],
    [0.375, 0.425, 0.543, 0.254, 0.375],
    [0.500, 0.538, 0.683, 0.366, 0.518],
    [0.625, 0.652, 0.804, 0.507, 0.661],
    [0.750, 0.766, 0.895, 0.676, 0.804],
    [0.875, 0.907, 0.964, 0.859, 0.920],
    [1.000, 1.000, 1.000, 1.000, 1.000],
];

fn gyro_smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Anillo en planta a la altura `z`: el medio contorno `half` (`[x, y]`, del
/// frente en el eje por el costado izquierdo hasta atrás en el eje) y su
/// reflejo a la derecha, con el mismo orden que `pcx_ring`.
fn gyro_plan_ring(half: &[[f64; 2]], z: f64) -> Vec<Point3> {
    let n = half.len();
    let mut ring: Vec<Point3> = half.iter().map(|p| [p[0], p[1], z]).collect();
    ring.extend(half[1..n - 1].iter().rev().map(|p| [p[0], -p[1], z]));
    ring
}

/// Rueda delantera: neumático `100/100-12` de radio `r` y medio ancho `hw`
/// sobre la pestaña de la llanta a `rim` del eje, llanta de aluminio de cinco
/// rayos anchos y tambor de freno con su plato a la derecha (−Y).
fn gyro_front_wheel(b: &mut Builder, col: MotoColors, xc: f64, r: f64, hw: f64, rim: f64) {
    let c = (xc, r);
    let n = 32;
    let hr = hw * 0.70;
    let tyre = [
        [-hr, rim],
        [-hw, rim + 0.42 * (r - rim)],
        [-0.74 * hw, r - 0.16 * (r - rim)],
        [0.0, r],
        [0.74 * hw, r - 0.16 * (r - rim)],
        [hw, rim + 0.42 * (r - rim)],
        [hr, rim],
    ];
    revolve(b, col.trim, c, &tyre, n, [0.0, (r + rim) * 0.5], &[3]);
    // Pestañas claras de la llanta y su interior oscuro, que se ve entre los
    // rayos.
    let lip = rim - 0.012;
    for s in [-1.0_f64, 1.0] {
        revolve(
            b,
            col.chrome,
            c,
            &[[s * hr, rim], [s * hr, lip]],
            n,
            [0.0, (rim + lip) * 0.5],
            &[],
        );
    }
    revolve(
        b,
        col.trim,
        c,
        &[[hr, lip], [-hr, lip]],
        n,
        [0.0, lip + 0.006],
        &[],
    );
    let polar = |rho: f64, a: f64, y: f64| -> Point3 { [xc + rho * a.cos(), y, r + rho * a.sin()] };
    let y_axis = [0.0, 1.0, 0.0];
    for k in 0..5 {
        let a = FRAC_PI_2 + TAU * k as f64 / 5.0;
        rect_bar(
            b,
            col.chrome,
            polar(0.064, a, 0.0),
            polar(lip - 0.002, a, 0.0),
            [0.046, 0.034],
            0.026,
            y_axis,
        );
    }
    let x_axis = [1.0, 0.0, 0.0];
    pcx_pipe(
        b,
        col.chrome,
        &[[xc, -0.048, r], [xc, 0.046, r]],
        &[0.074, 0.074],
        20,
        false,
        x_axis,
        &[],
    );
    pcx_pipe(
        b,
        GYRO_METAL,
        &[[xc, -0.058, r], [xc, -0.048, r]],
        &[0.068, 0.068],
        20,
        false,
        x_axis,
        &[],
    );
    pcx_pipe(
        b,
        col.chrome,
        &[[xc, -0.070, r], [xc, -0.058, r]],
        &[0.013, 0.013],
        8,
        false,
        x_axis,
        &[],
    );
    rect_bar(
        b,
        col.trim,
        [xc, -0.061, r],
        [xc - 0.048, -0.061, r + 0.070],
        [0.022, 0.016],
        0.008,
        y_axis,
    );
}

/// Rueda trasera `130/70-8` con el eje en (`xc`, `yc`): neumático de radio
/// `r` y medio ancho `hw` sobre la pestaña a `rim`, y llanta de aluminio de
/// disco con la cara hundida, la maza y la tuerca del eje por fuera.
fn gyro_rear_wheel(b: &mut Builder, col: MotoColors, xc: f64, yc: f64, r: f64, hw: f64, rim: f64) {
    let c = (xc, r);
    let n = 24;
    let s = yc.signum();
    let hr = hw * 0.72;
    let tyre: Vec<[f64; 2]> = [
        [-hr, rim],
        [-hw, rim + 0.42 * (r - rim)],
        [-0.76 * hw, r - 0.14 * (r - rim)],
        [0.0, r],
        [0.76 * hw, r - 0.14 * (r - rim)],
        [hw, rim + 0.42 * (r - rim)],
        [hr, rim],
    ]
    .iter()
    .map(|p| [yc + p[0], p[1]])
    .collect();
    revolve(b, col.trim, c, &tyre, n, [yc, (r + rim) * 0.5], &[3]);
    let out = |dy: f64| yc + s * (hr - dy);
    revolve(
        b,
        col.chrome,
        c,
        &[
            [out(0.0), rim],
            [out(0.006), rim - 0.010],
            [out(0.020), rim - 0.020],
            [out(0.022), 0.052],
            [out(0.012), 0.040],
            [out(0.012), 0.0],
        ],
        n,
        [yc, rim * 0.5],
        &[1, 3],
    );
    revolve(
        b,
        col.chrome,
        c,
        &[[yc - s * hr, rim], [yc - s * hr, 0.0]],
        n,
        [yc, rim * 0.5],
        &[],
    );
    pcx_pipe(
        b,
        GYRO_METAL,
        &[[xc, out(0.012), r], [xc, out(0.0), r]],
        &[0.016, 0.016],
        8,
        false,
        [1.0, 0.0, 0.0],
        &[],
    );
}

/// Generador 3D del triciclo de reparto **Honda Gyro Canopy (`2BH-TA03`)**:
/// `1,895 × 0,660 × 1,690 m` (el ancho en la carrocería trasera; los espejos
/// abren fuera de él y no se dibujan), batalla `1,410 m`, trocha trasera
/// `0,495 m`, asiento a `0,700 m`, despeje de `0,085 m` bajo el motor y
/// neumáticos `100/100-12` y `130/70-8` con su radio real (la planta acorta el
/// delantero). La parte delantera (carenado, parabrisas, techo, asiento,
/// respaldo y plataforma) se inclina en las curvas sobre la carrocería trasera
/// fija con el motor y las dos ruedas; el modelo la dibuja vertical.
fn build_honda_gyro_canopy(b: &mut Builder, c: &Ctx, col: MotoColors) {
    let (l, h, half) = (c.l, c.h, c.half());
    let (paint, trim, glass, chrome) = (col.paint, col.trim, col.glass, col.chrome);
    // Gris plata del techo: el segundo color de la ficha.
    let roof = col.white;
    let x_axis = [1.0, 0.0, 0.0];
    let y_axis = [0.0, 1.0, 0.0];
    let z_axis = [0.0, 0.0, 1.0];

    // Ruedas: el frente es la banda del neumático delantero (voladizo = radio
    // nominal del 100/100-12, redondeado hacia arriba) y el 130/70-8 mide
    // 0,193 m de radio.
    let xf = c.unit.steer_axle.as_ref().map_or(0.253, |a| a.position);
    let xr = c.unit.rear_axle.position;
    let (rf, rr) = (xf, 0.193);
    let wf = c.unit.steer_axle.as_ref().map_or(0.100, |a| a.tyre_width) * 0.5;
    let wr = c.unit.rear_axle.tyre_width * 0.5;
    let yr = c.unit.rear_axle.track * 0.5;
    gyro_front_wheel(b, col, xf, rf, wf, 0.160);
    for s in [-1.0_f64, 1.0] {
        gyro_rear_wheel(b, col, xr, s * yr, rr, wr, 0.112);
    }

    // Suspensión delantera de bieleta inferior: barras negras, bieleta hasta
    // el eje y amortiguador por delante.
    for s in [-1.0_f64, 1.0] {
        let y = s * 0.068;
        let pivot = [0.205, y, 0.290];
        pcx_pipe(
            b,
            trim,
            &[[0.352, y, 0.560], pivot],
            &[0.016, 0.016],
            10,
            true,
            y_axis,
            &[],
        );
        rect_bar(b, trim, pivot, [xf, y, rf], [0.034, 0.030], 0.016, y_axis);
        pcx_pipe(
            b,
            trim,
            &[[0.178, y, 0.392], [0.196, y, 0.300]],
            &[0.013, 0.013],
            8,
            false,
            y_axis,
            &[],
        );
    }
    pcx_pipe(
        b,
        GYRO_METAL,
        &[[xf, -0.076, rf], [xf, 0.076, rf]],
        &[0.009, 0.009],
        8,
        false,
        x_axis,
        &[],
    );

    // Guardabarros delantero envolvente, con su pico, sobre la mitad alta de
    // la rueda.
    let fender_x = pcx_stations(0.055, 0.430, 0.025, &[]);
    let fender: Vec<Vec<Point3>> = fender_x
        .iter()
        .map(|&xs| {
            let [_, zt, zl, w] = row(&GYRO_FENDER, xs);
            let k = ((zt - zl) / 0.10).clamp(0.0, 1.0);
            let section = [
                [0.0, zl],
                [0.85 * w, zl],
                [w, zl + 0.012 * k],
                [w, zt - 0.045 * k],
                [0.92 * w, zt - 0.016 * k],
                [0.60 * w, zt - 0.004 * k],
                [0.0, zt],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &fender,
        &|_, _| paint,
        &pcx_line_ids(&[3], 7),
        &[],
        [Some(paint), Some(paint)],
    );

    // Carenado delantero blanco: frente casi plano con dos faros en las
    // esquinas bajas, costados hasta el escudo oscuro y tapa en U bajo el
    // parabrisas.
    let cowl_half = |z: f64| -> Vec<[f64; 2]> {
        let [_, x0, w, x1] = row(&GYRO_COWL, z);
        let t = gyro_smooth((z - 0.93) / 0.095);
        let mut half: Vec<[f64; 2]> = GYRO_SPAN
            .iter()
            .zip([0.0, 0.003, 0.012, 0.032, 0.065, 0.100])
            .map(|(&f, lo)| [x0 + lo + (0.156 * f * f - lo) * t, f * w])
            .collect();
        half.extend([
            [x1 - 0.010, w],
            [x1, w - 0.010],
            [x1 + 0.004, 0.5 * w],
            [x1 + 0.004, 0.0],
        ]);
        half
    };
    let cowl_z = pcx_stations(0.575, 1.025, 0.032, &[0.672, 0.790]);
    let cowl: Vec<Vec<Point3>> = cowl_z
        .iter()
        .map(|&z| gyro_plan_ring(&cowl_half(z), z))
        .collect();
    let cowl_mid: Vec<f64> = cowl_z.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &cowl,
        &|s, k| match pcx_half_segment(k, 10) {
            2..=4 if (0.672..0.790).contains(&cowl_mid[s]) => col.headlamp,
            7 | 8 => trim,
            _ => paint,
        },
        &pcx_line_ids(&[4], 10),
        &[],
        [Some(trim), Some(trim)],
    );
    // Cuatro ranuras entre los faros.
    let front_at = |z: f64| row(&GYRO_COWL, z)[1];
    for k in 0..4 {
        let yc = -0.033 + 0.022 * k as f64;
        let (xa, xb) = (front_at(0.672), front_at(0.714));
        let (y0, y1) = (yc - 0.004, yc + 0.004);
        hexa(
            b,
            trim,
            [
                [xa - 0.002, y0, 0.672],
                [xa + 0.006, y0, 0.672],
                [xa + 0.006, y1, 0.672],
                [xa - 0.002, y1, 0.672],
                [xb - 0.002, y0, 0.714],
                [xb + 0.006, y0, 0.714],
                [xb + 0.006, y1, 0.714],
                [xb - 0.002, y1, 0.714],
            ],
        );
    }
    // Intermitentes ámbar en los costados altos y soportes oscuros de los
    // pilares del parabrisas detrás de ellos.
    let width_at = |z: f64| row(&GYRO_COWL, z)[2];
    for s in [-1.0_f64, 1.0] {
        let w = width_at(0.924);
        let (y0, y1) = (s * (w - 0.010), s * (w + 0.005));
        b.cuboid(
            GYRO_AMBER,
            [0.336, 0.390],
            [y0.min(y1), y0.max(y1)],
            [0.882, 0.966],
        );
        let corner = |x: f64, z: f64, out: f64| [x, s * (width_at(z) + out), z];
        hexa(
            b,
            trim,
            [
                corner(0.398, 0.872, -0.006),
                corner(0.446, 0.872, -0.006),
                corner(0.474, 1.024, -0.006),
                corner(0.424, 1.024, -0.006),
                corner(0.398, 0.872, 0.005),
                corner(0.446, 0.872, 0.005),
                corner(0.474, 1.024, 0.005),
                corner(0.424, 1.024, 0.005),
            ],
        );
    }

    // Escudo interior oscuro con la repisa, piernas blancas a los lados de la
    // rueda y piso con faldón blanco.
    let shield_z = pcx_stations(0.262, 0.865, 0.045, &[0.600]);
    let shield: Vec<Vec<Point3>> = shield_z
        .iter()
        .map(|&z| {
            let [_, x0, x1, w] = row(&GYRO_SHIELD, z);
            let half = [
                [x0, 0.0],
                [x0, 0.55 * w],
                [x0 + 0.012, 0.92 * w],
                [x0 + 0.035, w],
                [x1 - 0.035, w],
                [x1 - 0.010, 0.92 * w],
                [x1, 0.55 * w],
                [x1, 0.0],
            ];
            gyro_plan_ring(&half, z)
        })
        .collect();
    pcx_loft(b, &shield, &|_, _| trim, &[], &[], [Some(trim), Some(trim)]);
    let leg_z = pcx_stations(0.262, 0.590, 0.040, &[]);
    for s in [-1.0_f64, 1.0] {
        let rings: Vec<Vec<Point3>> = leg_z
            .iter()
            .map(|&z| {
                let [_, x0, x1] = row(&GYRO_LEG, z);
                let back = (x1 + 0.030).max(row(&GYRO_SHIELD, z)[1] + 0.020);
                // Arriba, el ancho y la esquina redonda del carenado.
                let w = 0.236 - 0.007 * ((z - 0.262) / 0.328).clamp(0.0, 1.0);
                let k = ((x1 - x0 - 0.012) / 0.100).min(1.0);
                let yi = 0.115;
                [
                    [x0 + 0.010, yi],
                    [x0 + 0.012 * k, 0.60 * w],
                    [x0 + 0.032 * k, 0.82 * w],
                    [x0 + 0.065 * k, 0.95 * w],
                    [x0 + 0.100 * k, w],
                    [x1, w],
                    [back, w - 0.012],
                    [back, yi],
                ]
                .iter()
                .map(|p| [p[0], s * p[1], z])
                .collect()
            })
            .collect();
        pcx_loft(
            b,
            &rings,
            &|_, k| if k == 7 { trim } else { paint },
            &[],
            &[],
            [Some(paint), Some(paint)],
        );
        rect_bar(
            b,
            trim,
            [0.508, s * 0.238, 0.318],
            [0.582, s * 0.238, 0.222],
            [0.030, 0.030],
            0.020,
            y_axis,
        );
    }
    let floor: Vec<Vec<Point3>> = [0.500, 1.070]
        .iter()
        .map(|&xs| pcx_ring(&GYRO_FLOOR, &|_| xs))
        .collect();
    pcx_loft(
        b,
        &floor,
        &|_, k| match pcx_half_segment(k, 8) {
            2..=4 => paint,
            _ => trim,
        },
        &pcx_line_ids(&[2, 3], 8),
        &[],
        [Some(trim), Some(trim)],
    );
    b.cuboid(trim, [0.640, 1.100], [-0.050, 0.050], [0.172, 0.206]);

    // Parabrisas: del borde de la tapa del carenado al canto delantero del
    // techo, curvo en planta (el eje adelante de los pilares) y en el perfil.
    let roof_crest = |x: f64| {
        super::curves::monotone(
            &[
                [0.745, 1.628],
                [0.800, 1.642],
                [0.900, 1.659],
                [1.000, 1.671],
                [1.100, 1.680],
                [1.200, 1.686],
                [1.300, h],
                [1.488, h],
            ],
            x,
        )
    };
    let [z_base, x_base, w_base, _] = row(&GYRO_COWL, 1.025);
    // El techo vuela un poco a los lados del borde alto del parabrisas, que
    // apoya en su canto delantero siguiendo su bóveda.
    let (x_top, w_top, w_roof, camber): (f64, f64, f64, f64) = (0.745, 0.266, 0.282, 0.022);
    let z_top = roof_crest(x_top);
    let screen_camber = camber * (w_top / w_roof).powi(2);
    let screen_at = |u: f64, v: f64| -> Point3 {
        let [_, mx, mz, sx, sz] = row(&GYRO_SCREEN, v);
        let g = u * u;
        let (fx, fz) = (mx + (sx - mx) * g, mz + (sz - mz) * g);
        let bottom = [x_base + 0.156 * g, u * w_base, z_base];
        let top = [x_top, u * w_top, z_top - screen_camber * g];
        [
            bottom[0] + (top[0] - bottom[0]) * fx,
            bottom[1] + (top[1] - bottom[1]) * fz,
            bottom[2] + (top[2] - bottom[2]) * fz,
        ]
    };
    let screen_u: Vec<f64> = GYRO_SPAN
        .iter()
        .rev()
        .map(|f| -f)
        .chain(GYRO_SPAN[1..].iter().copied())
        .collect();
    let screen: Vec<Vec<Point3>> = (0..=8)
        .map(|i| {
            screen_u
                .iter()
                .map(|&u| screen_at(u, i as f64 / 8.0))
                .collect()
        })
        .collect();
    pcx_sheet(b, glass, &screen, [0.005, 0.0, -0.003]);
    // Pilares oscuros del parabrisas, del carenado al techo.
    for s in [-1.0_f64, 1.0] {
        // Arriba entra en el canto del techo sin asomar sobre él.
        let mut path: Vec<Point3> = vec![[0.474, s * 0.247, 0.985]];
        path.extend((0..8).map(|i| add(screen_at(s, i as f64 / 8.0), [0.004, s * 0.006, 0.0])));
        path.push(add(screen_at(s, 1.0), [0.004, s * 0.006, -0.020]));
        let radii = vec![0.015; path.len()];
        pcx_pipe(b, trim, &path, &radii, 10, true, y_axis, &[]);
    }
    // Limpiaparabrisas de doble brazo: pivote en el frente del carenado, a la
    // izquierda del eje, y escobilla sobre el vidrio.
    let normal = |u: f64, v: f64| -> Point3 {
        let du = sub(screen_at(u + 0.01, v), screen_at(u - 0.01, v));
        let dv = sub(screen_at(u, v + 0.01), screen_at(u, v - 0.01));
        let n = unit(cross(du, dv));
        if n[0] > 0.0 {
            mul(n, -1.0)
        } else {
            n
        }
    };
    let on_screen = |u: f64, v: f64, d: f64| add(screen_at(u, v), mul(normal(u, v), d));
    let pivot = [0.256, 0.020, 0.892];
    b.cuboid(trim, [0.250, 0.272], [0.004, 0.036], [0.876, 0.908]);
    for (lift, end) in [(0.0, 0.30), (0.012, 0.38)] {
        pcx_pipe(
            b,
            trim,
            &[
                add(pivot, [0.0, lift, lift]),
                on_screen(0.10 + lift, 0.03, 0.014),
                on_screen(0.10 + 0.56 * end, 0.10 + 0.40 * end, 0.016),
            ],
            &[0.006, 0.006, 0.006],
            6,
            false,
            y_axis,
            &[],
        );
    }
    rect_bar(
        b,
        trim,
        on_screen(0.10, 0.10, 0.012),
        on_screen(0.66, 0.50, 0.012),
        [0.014, 0.012],
        0.010,
        normal(0.38, 0.30),
    );

    // Techo plata con su bóveda: del canto delantero (sobre el parabrisas) a la
    // punta trasera, en el alto publicado; por debajo, gris oscuro.
    let roof_x = [
        0.745, 0.800, 0.880, 0.960, 1.050, 1.150, 1.250, 1.350, 1.430, 1.488,
    ];
    let roof_rings: Vec<Vec<Point3>> = roof_x
        .iter()
        .map(|&xs| {
            let zc = roof_crest(xs);
            let top = |f: f64| zc - camber * f * f;
            // Lámina de 26 mm con la misma bóveda por debajo.
            let mut section: Vec<[f64; 2]> = GYRO_SPAN
                .iter()
                .map(|&f| [f * w_roof, top(f) - 0.026])
                .collect();
            section.extend(GYRO_SPAN.iter().rev().map(|&f| [f * w_roof, top(f)]));
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &roof_rings,
        &|_, k| {
            if pcx_half_segment(k, 12) < 5 {
                trim
            } else {
                roof
            }
        },
        &pcx_line_ids(&[5, 6], 12),
        &[],
        [Some(roof), Some(roof)],
    );

    // Cubierta del manubrio con el tablero, puños y manetas. Sin espejos:
    // abren fuera del ancho publicado.
    let cover_x = pcx_stations(0.505, 0.680, 0.018, &[0.570, 0.640]);
    let cover: Vec<Vec<Point3>> = cover_x
        .iter()
        .map(|&xs| {
            let [_, w, lo, hi] = row(&GYRO_COVER, xs);
            let hh = hi - lo;
            let section = [
                [0.0, lo],
                [0.7 * w, lo + 0.004],
                [w, lo + 0.35 * hh],
                [0.95 * w, hi - 0.012],
                [0.6 * w, hi],
                [0.0, hi + 0.002],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    let cover_mid: Vec<f64> = cover_x.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &cover,
        &|s, k| match pcx_half_segment(k, 6) {
            4 if (0.570..0.640).contains(&cover_mid[s]) => glass,
            _ => trim,
        },
        &pcx_line_ids(&[2], 6),
        &[],
        [Some(trim), Some(trim)],
    );
    for s in [-1.0_f64, 1.0] {
        pcx_pipe(
            b,
            trim,
            &[[0.660, s * 0.100, 0.990], [0.660, s * 0.262, 0.990]],
            &[0.016, 0.016],
            10,
            true,
            x_axis,
            &[],
        );
        pcx_pipe(
            b,
            chrome,
            &[[0.660, s * 0.262, 0.990], [0.660, s * 0.278, 0.990]],
            &[0.017, 0.017],
            10,
            false,
            x_axis,
            &[],
        );
        rect_bar(
            b,
            chrome,
            [0.640, s * 0.118, 1.002],
            [0.648, s * 0.236, 0.986],
            [0.016, 0.011],
            0.007,
            z_axis,
        );
    }

    // Caja oscura bajo el asiento, espina blanca del bastidor hasta el
    // respaldo y asiento a la altura publicada.
    let base_z = pcx_stations(0.262, 0.612, 0.040, &[]);
    let seat_base: Vec<Vec<Point3>> = base_z
        .iter()
        .map(|&z| {
            let [_, x0, x1, w] = row(&GYRO_SEAT_BASE, z);
            let half = [
                [x0, 0.0],
                [x0 + 0.004, 0.55 * w],
                [x0 + 0.018, 0.88 * w],
                [x0 + 0.045, w],
                [x1 - 0.030, w],
                [x1, 0.80 * w],
                [x1, 0.0],
            ];
            gyro_plan_ring(&half, z)
        })
        .collect();
    pcx_loft(
        b,
        &seat_base,
        &|_, _| trim,
        &[],
        &[],
        [Some(trim), Some(trim)],
    );
    let spine: Vec<Vec<Point3>> = GYRO_SPINE
        .iter()
        .map(|&[xu, zu, xl, zl]| {
            let w = 0.210;
            vec![[xu, w, zu], [xl, w, zl], [xl, -w, zl], [xu, -w, zu]]
        })
        .collect();
    pcx_loft(
        b,
        &spine,
        &|_, _| paint,
        &[],
        &[],
        [Some(paint), Some(paint)],
    );
    let seat_x = pcx_stations(0.900, 1.340, 0.030, &[]);
    let seat: Vec<Vec<Point3>> = seat_x
        .iter()
        .map(|&xs| {
            let [_, zb, yb, top] = row(&GYRO_SEAT, xs);
            let section = [
                [0.0, zb],
                [yb, zb],
                [yb + 0.006, zb + 0.4 * (top - zb)],
                [yb - 0.006, top - 0.016],
                [0.55 * (yb - 0.006), top - 0.003],
                [0.0, top],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &seat,
        &|_, _| trim,
        &pcx_line_ids(&[3], 6),
        &[],
        [Some(trim), Some(trim)],
    );

    // Respaldo: cojín oscuro hacia el conductor y marco blanco atrás, con
    // cuatro nervios en la cara trasera.
    let back_x = [1.310, 1.318, 1.390, 1.437, 1.445];
    let backrest: Vec<Vec<Point3>> = back_x
        .iter()
        .map(|&xs| {
            let edge = !(1.316..=1.440).contains(&xs);
            let (w, zt) = if edge { (0.222, 1.025) } else { (0.230, 1.035) };
            let r = 0.050;
            let mut section = vec![[0.0, 0.600], [w, 0.600]];
            for a in [0.0_f64, 30.0, 60.0, 90.0] {
                let a = a.to_radians();
                section.push([w - r + r * a.cos(), zt - r + r * a.sin()]);
            }
            section.push([0.0, zt]);
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &backrest,
        &|s, _| if s < 2 { trim } else { paint },
        &[],
        &[],
        [Some(trim), Some(paint)],
    );
    for k in 0..4 {
        let z = 0.700 + 0.075 * k as f64;
        b.cuboid(paint, [1.445, 1.452], [-0.175, 0.175], [z, z + 0.022]);
    }
    // Dos tubos negros del respaldo al techo con su travesaño acolchado.
    let pillar_top = roof_crest(1.372) - 0.026;
    for s in [-1.0_f64, 1.0] {
        pcx_pipe(
            b,
            trim,
            &[[1.372, s * 0.088, 1.020], [1.372, s * 0.088, pillar_top]],
            &[0.017, 0.017],
            10,
            true,
            y_axis,
            &[],
        );
        let (y0, y1) = (s * 0.060, s * 0.116);
        b.cuboid(
            trim,
            [1.346, 1.398],
            [y0.min(y1), y0.max(y1)],
            [pillar_top - 0.020, pillar_top + 0.004],
        );
    }
    pcx_pipe(
        b,
        trim,
        &[[1.372, -0.124, 1.465], [1.372, 0.124, 1.465]],
        &[0.034, 0.034],
        14,
        true,
        x_axis,
        &[],
    );

    // Cola blanca y plataforma de carga hasta el largo total, con su reborde,
    // nervios, ganchos y asas; debajo, la barra de luces y la patente.
    let tail: Vec<Vec<Point3>> = GYRO_TAIL
        .iter()
        .map(|&[xs, zb, w]| {
            let section = [
                [0.0, zb],
                [0.70 * w, zb],
                [w, zb + 0.028],
                [w, 0.640],
                [0.0, 0.640],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &tail,
        &|_, _| paint,
        &pcx_line_ids(&[2], 5),
        &[],
        [Some(paint), Some(paint)],
    );
    let deck_w = 0.290;
    let deck: Vec<Vec<Point3>> = [(1.440, 0.660), (1.875, 0.660), (1.877, 0.677), (l, 0.677)]
        .iter()
        .map(|&(xs, floor)| {
            let w = deck_w;
            let lip = if floor < 0.670 { 0.668 } else { 0.677 };
            let section = [
                [0.0, 0.628],
                [w - 0.010, 0.628],
                [w, 0.638],
                [w, 0.673],
                [w - 0.004, 0.677],
                [w - 0.016, 0.677],
                [w - 0.020, lip],
                [w - 0.024, floor],
                [0.0, floor],
            ];
            pcx_ring(&section, &|_| xs)
        })
        .collect();
    pcx_loft(
        b,
        &deck,
        &|_, _| paint,
        &pcx_line_ids(&[3, 5], 9),
        &[],
        [Some(paint), Some(paint)],
    );
    for k in 0..4 {
        let x = 1.530 + 0.090 * k as f64;
        b.cuboid(
            paint,
            [x - 0.012, x + 0.012],
            [-0.250, 0.250],
            [0.659, 0.666],
        );
    }
    for s in [-1.0_f64, 1.0] {
        for x in [1.525, 1.760] {
            rect_bar(
                b,
                trim,
                [x, s * 0.295, 0.660],
                [x, s * 0.295, 0.612],
                [0.010, 0.010],
                0.010,
                x_axis,
            );
        }
        let (y0, y1) = (s * 0.288, s * 0.298);
        plate(
            b,
            trim,
            &[
                [1.560, 0.634],
                [1.690, 0.634],
                [1.690, 0.655],
                [1.560, 0.655],
            ],
            [y0.min(y1), y0.max(y1)],
            1,
        );
    }
    b.cuboid(trim, [1.832, 1.880], [-0.215, 0.215], [0.566, 0.628]);
    for s in [-1.0_f64, 1.0] {
        let (y0, y1) = (s * 0.142, s * 0.212);
        b.cuboid(
            GYRO_AMBER,
            [1.880, 1.892],
            [y0.min(y1), y0.max(y1)],
            [0.570, 0.624],
        );
    }
    b.cuboid(
        col.taillamp,
        [1.880, 1.892],
        [-0.138, 0.138],
        [0.572, 0.622],
    );
    rect_bar(
        b,
        trim,
        [1.872, 0.0, 0.562],
        [1.852, 0.0, 0.452],
        [0.170, 0.170],
        0.008,
        x_axis,
    );

    // Carrocería trasera fija sobre las dos ruedas: costados con su arco,
    // huecos de rueda oscuros sobre los neumáticos, cubierta superior oscura y
    // guardabarros que envuelven la parte trasera de cada neumático.
    let module_half = |xs: f64| -> [[f64; 2]; 10] {
        let [_, zt, zs] = row(&GYRO_MODULE, xs);
        // Techo del hueco sobre el neumático, con holgura; el fondo entre las
        // ruedas no pasa de él y la pared interior no se da vuelta.
        let dx = xs - xr;
        let tyre_top = if dx.abs() < rr {
            rr + (rr * rr - dx * dx).sqrt() + 0.020
        } else {
            0.0
        };
        let zc = zs.max(tyre_top);
        let zm = zs.min(0.270);
        let e1 = (0.25 * (zt - zs)).min(0.012);
        let e2 = (0.40 * (zt - zs)).min(0.050);
        [
            [0.0, zm],
            [0.150, zm],
            [0.170, zc],
            [half - 0.014, zc],
            [half - 0.012, zs],
            [half, zs + e1],
            [half, zt - e2],
            [half - 0.018, zt - 0.3 * e2],
            [half - 0.060, zt],
            [0.0, zt],
        ]
    };
    let module_x = pcx_stations(1.300, 1.800, 0.030, &[1.390, 1.450, 1.470, 1.760]);
    let module: Vec<Vec<Point3>> = module_x
        .iter()
        .map(|&xs| pcx_ring(&module_half(xs), &|_| xs))
        .collect();
    let module_mid: Vec<f64> = module_x.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
    pcx_loft(
        b,
        &module,
        &|s, k| match pcx_half_segment(k, 10) {
            0..=3 => trim,
            7 | 8 if (1.390..1.760).contains(&module_mid[s]) => trim,
            _ => paint,
        },
        &pcx_line_ids(&[5, 6], 10),
        &[],
        [Some(paint), None],
    );
    // Cara trasera: su contorno es cóncavo en los huecos de las ruedas, así
    // que se cierra en piezas convexas.
    let x_end = *module_x.last().unwrap_or(&1.800);
    let p = module_half(x_end);
    let inside = [x_end - 0.050, 0.0, 0.350];
    for s in [-1.0_f64, 1.0] {
        for piece in [
            vec![0, 1, 2, 9],
            vec![9, 2, 8],
            vec![2, 3, 7, 8],
            vec![3, 4, 5, 6, 7],
        ] {
            let mut pts: Vec<Point3> = piece
                .iter()
                .map(|&i| [x_end, s * p[i][0], p[i][1]])
                .collect();
            if super::facing(&pts, inside) < 0.0 {
                pts.reverse();
            }
            b.polygon(paint, &pts, 0);
        }
    }
    // Guardabarros sobre la parte trasera de cada neumático.
    for s in [-1.0_f64, 1.0] {
        let (y0, y1) = (s * 0.168, s * (half - 0.010));
        pcx_arc_shell(
            b,
            paint,
            (xr, rr),
            rr,
            &[[y0, 0.020], [y1, 0.020], [y1, 0.036], [y0, 0.036]],
            (62.0_f64.to_radians(), 10.0_f64.to_radians()),
            12,
            &[],
        );
    }

    // Motor de 49 cm³ y transmisión bajo la carrocería trasera, en el despeje
    // publicado, eje trasero con el diferencial y dos amortiguadores.
    plate(
        b,
        trim,
        &[
            [1.180, 0.112],
            [1.300, 0.085],
            [1.420, 0.088],
            [1.420, 0.240],
            [1.230, 0.230],
            [1.170, 0.180],
        ],
        [-0.120, 0.090],
        1,
    );
    plate(
        b,
        GYRO_METAL,
        &[
            [1.420, 0.088],
            [1.520, 0.090],
            [1.640, 0.130],
            [1.660, 0.180],
            [1.600, 0.260],
            [1.420, 0.285],
        ],
        [-0.120, 0.090],
        1,
    );
    pcx_pipe(
        b,
        GYRO_METAL,
        &[[xr, -0.172, rr], [xr, 0.172, rr]],
        &[0.032, 0.032],
        12,
        false,
        x_axis,
        &[],
    );
    pcx_pipe(
        b,
        GYRO_METAL,
        &[[xr, -0.040, rr], [xr, 0.070, rr]],
        &[0.060, 0.060],
        14,
        false,
        x_axis,
        &[],
    );
    for s in [-1.0_f64, 1.0] {
        pcx_pipe(
            b,
            GYRO_METAL,
            &[[1.300, s * 0.105, 0.175], [1.355, s * 0.105, 0.420]],
            &[0.014, 0.014],
            8,
            false,
            y_axis,
            &[],
        );
    }
}
