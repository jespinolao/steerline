//! Generador del modelo 3D del manipulador telescópico compacto
//! Manitou MT 625 H para Steerline en Open CAD Studio.
//!
//! Sigue las vistas acotadas de la lámina FT026EN_C_1014 (lateral, frontal,
//! trasera y planta). `x` corre desde las puntas de las horquillas hacia
//! atrás, `y` hacia la izquierda y `z` hacia arriba:
//! - Cabina a la izquierda, de 0,075 a 0,870 m del eje (cota J) y de 2,55 a
//!   4,20 m: parabrisas muy inclinado, techo a 1,920 m (cota U1), puerta con
//!   vidrio sobre la cintura, vidrio lateral trasero que baja en diagonal y
//!   vidrios hundidos con su escalón en un marco gris oscuro.
//! - Pluma de dos tramos de 0,29 m de ancho, a la derecha de la cabina: tramo
//!   exterior rojo desde la boca (2,10 m) hasta el pivote en la torre
//!   trasera; tramo interior y cabezal oscuros que bajan en diagonal hasta el
//!   enganche del portahorquillas.
//! - Horquillas de 1,200 × 0,125 × 0,045 m con 1,015 m por fuera (cota K) y
//!   portahorquillas de 1,08 m.
//! - Capó del motor a la derecha, torre trasera con el pivote de la pluma y
//!   contrapeso rojos, guardabarros oscuros y neumáticos 12-16.5 redondos con
//!   llanta plateada.

#![allow(clippy::too_many_arguments)]

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::{
    geom::{bind_plan_at, extrude_xz},
    spec::Spec,
    Builder, Ctx, Hub, Point3, Wheel, WheelPaints,
};

#[derive(Clone, Copy)]
struct Colors {
    paint: [u8; 3],
    trim: [u8; 3],
    glass: [u8; 3],
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
    amber: [u8; 3],
}

/// Rojo Manitou suavizado, marcos gris oscuro y vidrio gris azulado claro.
const DEFAULT_COLORS: Colors = Colors {
    paint: [200, 70, 64],
    trim: [64, 68, 74],
    glass: [172, 194, 210],
    chrome: [214, 217, 221],
    headlamp: [240, 244, 248],
    taillamp: [204, 60, 60],
    amber: [236, 170, 70],
};

/// Cabina: costados derecho e izquierdo (cota J = 0,797 m).
const CAB_Y: [f64; 2] = [0.075, 0.870];
/// Pluma: eje y ancho en planta, a la derecha de la cabina.
const BOOM_Y: f64 = -0.106;
const BOOM_W: f64 = 0.29;
/// Boca del tramo exterior y techo de la pluma en ella.
const BOOM_MOUTH: f64 = 2.10;
const BOOM_TOP: f64 = 1.21;
/// Pendiente del techo de la pluma hacia el pivote trasero.
const BOOM_SLOPE: f64 = 0.069;
/// Radio del recorte de la cabina sobre cada rueda.
const CAB_ARCH: f64 = 0.52;

struct Geometry {
    l: f64,
    h: f64,
    half: f64,
    x_front: f64,
    x_rear: f64,
    r_tyre: f64,
}

impl Geometry {
    fn of(c: &Ctx) -> Self {
        Self {
            l: c.l,
            h: c.h,
            half: c.half(),
            x_front: c.unit.steer_axle.as_ref().map_or(2.191, |a| a.position),
            x_rear: c.unit.rear_axle.position,
            r_tyre: c.wheels.first().map_or(0.4155, |w| w.radius),
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let col = spec.map_or(DEFAULT_COLORS, |s| Colors {
        paint: s.colors.paint,
        trim: s.colors.trim,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
        amber: DEFAULT_COLORS.amber,
    });
    let g = Geometry::of(c);

    bind_plan_at(b, c, col.paint, 0.72);
    forks_and_carriage(b, col);
    boom(b, col);
    chassis(b, &g, col);
    cab(b, &g, col);
    hood(b, &g, col);
    rear(b, &g, col);
    for &wheel in &c.wheels {
        tyre_12_16_5(b, wheel, col);
    }
    (
        Hub::Steel,
        WheelPaints {
            tyre: col.trim,
            rim: col.chrome,
        },
    )
}

/// Placa curva (guardabarros) entre los arcos `outer` e `inner` del plano xz,
/// extruida en `y`.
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
    let mid = |p: (f64, f64), q: (f64, f64)| ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
    let ym = (y[0] + y[1]) * 0.5;
    for i in 0..n - 1 {
        let (o0, o1, i0, i1) = (outer[i], outer[i + 1], inner[i], inner[i + 1]);
        let c = mid(mid(o0, o1), mid(i0, i1));
        // Cara exterior e interior del arco, de lado a lado: cada una mira
        // en contra del punto reflejado al otro lado del espesor.
        let below = mid(i0, i1);
        let above = mid(o0, o1);
        let toward =
            |p: (f64, f64), from: (f64, f64)| [p.0 + (p.0 - from.0), ym, p.1 + (p.1 - from.1)];
        b.convex_face(
            rgb,
            [
                [o0.0, y[0], o0.1],
                [o1.0, y[0], o1.1],
                [o1.0, y[1], o1.1],
                [o0.0, y[1], o0.1],
            ],
            toward(below, above),
        );
        b.convex_face(
            rgb,
            [
                [i0.0, y[0], i0.1],
                [i1.0, y[0], i1.1],
                [i1.0, y[1], i1.1],
                [i0.0, y[1], i0.1],
            ],
            toward(above, below),
        );
        for ys in y {
            b.convex_face(
                rgb,
                [
                    [o0.0, ys, o0.1],
                    [o1.0, ys, o1.1],
                    [i1.0, ys, i1.1],
                    [i0.0, ys, i0.1],
                ],
                [c.0, 2.0 * ym - ys, c.1],
            );
        }
    }
    // Extremos del arco, mirando hacia fuera de la placa.
    for k in [0, n - 1] {
        let next = if k == 0 { 1 } else { n - 2 };
        let towards = (
            (outer[next].0 + inner[next].0) * 0.5,
            (outer[next].1 + inner[next].1) * 0.5,
        );
        b.convex_face(
            rgb,
            [
                [outer[k].0, y[0], outer[k].1],
                [outer[k].0, y[1], outer[k].1],
                [inner[k].0, y[1], inner[k].1],
                [inner[k].0, y[0], inner[k].1],
            ],
            [towards.0, ym, towards.1],
        );
    }
}

/// Viga de sección rectangular (aristas vivas) entre los centros `a` y `end`
/// del plano xz, de alturas `ha` y `hb`, entre `y[0]` e `y[1]`.
fn box_beam(
    b: &mut Builder,
    rgb: [u8; 3],
    a: (f64, f64),
    ha: f64,
    end: (f64, f64),
    hb: f64,
    y: [f64; 2],
) {
    let dx = end.0 - a.0;
    let dz = end.1 - a.1;
    let len = dx.hypot(dz);
    if len < 1e-9 {
        return;
    }
    let (nx, nz) = (-dz / len, dx / len);
    let ring_at = |p: (f64, f64), h: f64| -> Vec<Point3> {
        let hh = h * 0.5;
        [(y[0], -hh), (y[1], -hh), (y[1], hh), (y[0], hh)]
            .into_iter()
            .map(|(yy, d)| [p.0 + nx * d, yy, p.1 + nz * d])
            .collect()
    };
    let r0 = ring_at(a, ha);
    let r1 = ring_at(end, hb);
    b.band(rgb, &r0, &r1);
    b.cap(rgb, &r0, false);
    b.cap(rgb, &r1, true);
}

fn tube_between(b: &mut Builder, rgb: [u8; 3], a: Point3, end: Point3, radius: f64, sides: u32) {
    let d = [end[0] - a[0], end[1] - a[1], end[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-9 {
        return;
    }
    let n = sides.max(8);
    let dir = [d[0] / len, d[1] / len, d[2] / len];
    let up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let ux = up[1] * dir[2] - up[2] * dir[1];
    let uy = up[2] * dir[0] - up[0] * dir[2];
    let uz = up[0] * dir[1] - up[1] * dir[0];
    let ulen = (ux * ux + uy * uy + uz * uz).sqrt();
    let u = [ux / ulen, uy / ulen, uz / ulen];
    let v = [
        dir[1] * u[2] - dir[2] * u[1],
        dir[2] * u[0] - dir[0] * u[2],
        dir[0] * u[1] - dir[1] * u[0],
    ];
    let ring_a: Vec<Point3> = (0..n)
        .map(|i| {
            let ang = TAU * f64::from(i) / f64::from(n);
            let (s, c) = ang.sin_cos();
            [
                a[0] + radius * (c * u[0] + s * v[0]),
                a[1] + radius * (c * u[1] + s * v[1]),
                a[2] + radius * (c * u[2] + s * v[2]),
            ]
        })
        .collect();
    let ring_b: Vec<Point3> = ring_a
        .iter()
        .map(|&p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
        .collect();
    b.band(rgb, &ring_a, &ring_b);
    b.cap(rgb, &ring_a, false);
    b.cap(rgb, &ring_b, true);
}

/// Cilindro hidráulico: camisa de `a` a una fracción del largo y vástago
/// hasta `end`.
fn hydraulic_cylinder(
    b: &mut Builder,
    barrel_rgb: [u8; 3],
    rod_rgb: [u8; 3],
    a: Point3,
    end: Point3,
    barrel_frac: f64,
    r_barrel: f64,
    r_rod: f64,
) {
    let mid = [
        a[0] + (end[0] - a[0]) * barrel_frac,
        a[1] + (end[1] - a[1]) * barrel_frac,
        a[2] + (end[2] - a[2]) * barrel_frac,
    ];
    tube_between(b, barrel_rgb, a, mid, r_barrel, 12);
    tube_between(b, rod_rgb, mid, end, r_rod, 10);
}

/// Altura mínima libre sobre los pasos de rueda: ningún bajo de la
/// carrocería entra en el guardabarros.
fn wheel_arch_floor_z(x: f64, g: &Geometry, z_mid: f64) -> f64 {
    let r_clear = g.r_tyre + 0.10;
    let mut z = z_mid;
    for ax in [g.x_front, g.x_rear] {
        let dx = (x - ax).abs();
        if dx < r_clear {
            z = z.max(g.r_tyre + (r_clear * r_clear - dx * dx).sqrt());
        }
    }
    z
}

/// Horquillas forjadas (1,200 × 0,125 × 0,045 m, 1,015 m por fuera) y
/// portahorquillas con su enganche al cabezal de la pluma.
fn forks_and_carriage(b: &mut Builder, col: Colors) {
    const FORK: f64 = 1.200;
    const THICK: f64 = 0.045;
    const WIDTH: f64 = 0.125;
    const SPREAD: f64 = 1.015;
    const SHANK: f64 = 0.632;
    let heel = FORK + THICK;
    for side in [-1.0, 1.0] {
        let yc = side * (SPREAD - WIDTH) * 0.5;
        let y = [yc - WIDTH * 0.5, yc + WIDTH * 0.5];
        // Hoja con la punta afinada sobre el suelo.
        extrude_xz(
            b,
            col.trim,
            &[
                (0.0, 0.0),
                (heel, 0.0),
                (heel, THICK),
                (0.24, THICK),
                (0.0, 0.014),
            ],
            y,
        );
        // Talón vertical y gancho sobre la barra superior.
        extrude_xz(
            b,
            col.trim,
            &[(FORK, THICK), (heel, THICK), (heel, SHANK), (FORK, SHANK)],
            y,
        );
        extrude_xz(
            b,
            col.trim,
            &[
                (heel, SHANK - 0.06),
                (heel + 0.05, SHANK - 0.06),
                (heel + 0.05, SHANK),
                (heel, SHANK),
            ],
            y,
        );
    }

    // Portahorquillas de 1,08 m: barras superior e inferior, montantes y
    // placa central.
    let cx = [heel, heel + 0.07];
    let hw = 0.54;
    b.cuboid(col.trim, cx, [-hw, hw], [0.52, 0.62]);
    b.cuboid(col.trim, cx, [-hw, hw], [0.10, 0.20]);
    for side in [-1.0, 1.0] {
        let y = if side > 0.0 {
            [hw - 0.05, hw]
        } else {
            [-hw, -hw + 0.05]
        };
        b.cuboid(col.trim, cx, y, [0.20, 0.52]);
    }
    b.cuboid(
        col.trim,
        [heel + 0.01, heel + 0.06],
        [BOOM_Y - 0.17, BOOM_Y + 0.17],
        [0.20, 0.52],
    );
    // Orejas del enganche rápido y sus pasadores.
    for dy in [-0.13, 0.13] {
        let y = BOOM_Y + dy;
        extrude_xz(
            b,
            col.trim,
            &[
                (heel + 0.07, 0.12),
                (1.52, 0.12),
                (1.62, 0.25),
                (1.55, 0.62),
                (heel + 0.07, 0.66),
            ],
            [y - 0.016, y + 0.016],
        );
    }
    for (x, z) in [(1.555, 0.21), (1.545, 0.575)] {
        tube_between(
            b,
            col.chrome,
            [x, BOOM_Y - 0.165, z],
            [x, BOOM_Y + 0.165, z],
            0.022,
            10,
        );
    }
}

/// Techo de la pluma en `x`.
fn boom_top(x: f64) -> f64 {
    BOOM_TOP + (x - BOOM_MOUTH) * BOOM_SLOPE
}

/// Pluma de dos tramos: exterior roja, interior y cabezal oscuros, cilindro
/// de levante y pivote en la torre trasera.
fn boom(b: &mut Builder, col: Colors) {
    let y = [BOOM_Y - BOOM_W * 0.5, BOOM_Y + BOOM_W * 0.5];
    let x_end = 4.86;
    let (d_front, d_rear) = (0.27, 0.30);
    box_beam(
        b,
        col.paint,
        (BOOM_MOUTH, boom_top(BOOM_MOUTH) - d_front * 0.5),
        d_front,
        (x_end, boom_top(x_end) - d_rear * 0.5),
        d_rear,
        y,
    );
    // Collar de patines en la boca.
    let collar = 0.29;
    let (c0, c1) = (BOOM_MOUTH - 0.02, BOOM_MOUTH + 0.07);
    box_beam(
        b,
        col.trim,
        (c0, boom_top(c0) + 0.008 - collar * 0.5),
        collar,
        (c1, boom_top(c1) + 0.008 - collar * 0.5),
        collar,
        [y[0] - 0.01, y[1] + 0.01],
    );
    // Tramo interior retraído, que asoma por la boca.
    let inner = 0.22;
    let (i0, i1) = (1.86, BOOM_MOUTH + 0.05);
    let centre = |x: f64| boom_top(x) - d_front * 0.5;
    box_beam(
        b,
        col.trim,
        (i0, centre(i0)),
        inner,
        (i1, centre(i1)),
        inner,
        [BOOM_Y - 0.11, BOOM_Y + 0.11],
    );
    // Cabezal: baja en diagonal desde el tramo interior hasta el enganche.
    extrude_xz(
        b,
        col.trim,
        &[
            (1.80, 1.17),
            (1.62, 0.80),
            (1.50, 0.50),
            (1.46, 0.30),
            (1.60, 0.16),
            (1.98, 0.95),
            (1.98, 1.17),
        ],
        [BOOM_Y - 0.10, BOOM_Y + 0.10],
    );
    // Cilindro de levante bajo la pluma, entre el chasis y el tramo exterior.
    hydraulic_cylinder(
        b,
        col.trim,
        col.chrome,
        [3.25, BOOM_Y, 0.62],
        [2.56, BOOM_Y, boom_top(2.56) - d_front + 0.02],
        0.55,
        0.065,
        0.036,
    );
    // Pasador del pivote trasero, asomado a ambos lados de la torre.
    tube_between(
        b,
        col.chrome,
        [4.78, -0.37, 1.24],
        [4.78, 0.37, 1.24],
        0.035,
        12,
    );
}

/// Bastidor, ejes, guardabarros y peldaño.
fn chassis(b: &mut Builder, g: &Geometry, col: Colors) {
    let r = g.r_tyre;
    // Bastidor central rojo, hasta el contrapeso (asoma bajo la cabina en
    // la vista lateral), y frente rojo bajo el cabezal de la pluma.
    b.cuboid(col.paint, [2.30, 4.90], [-0.40, 0.40], [0.30, 0.64]);
    b.cuboid(col.paint, [1.96, 2.40], [-0.42, 0.42], [0.55, 0.86]);
    // Ejes: carcasa central y trompetas hasta las ruedas.
    for ax in [g.x_front, g.x_rear] {
        b.cuboid(
            col.trim,
            [ax - 0.14, ax + 0.14],
            [-0.30, 0.30],
            [r - 0.16, r + 0.12],
        );
        tube_between(b, col.trim, [ax, -0.585, r], [ax, 0.585, r], 0.075, 12);
    }
    // Guardabarros oscuros sobre las cuatro ruedas, a todo el ancho, con su
    // soporte desde la trompeta del eje.
    let (r_in, r_out) = (r + 0.040, r + 0.075);
    let n = 14usize;
    for (ax, a0, a1) in [(g.x_front, 155.0_f64, 30.0_f64), (g.x_rear, 160.0, 20.0)] {
        let (a0, a1) = (a0.to_radians(), a1.to_radians());
        let arc = |rad: f64| -> Vec<(f64, f64)> {
            (0..=n)
                .map(|i| {
                    let a = a0 + (a1 - a0) * (i as f64 / n as f64);
                    (ax + rad * a.cos(), r + rad * a.sin())
                })
                .collect()
        };
        let (outer, inner) = (arc(r_out), arc(r_in));
        for side in [-1.0, 1.0] {
            let y = if side > 0.0 {
                [g.half - 0.335, g.half]
            } else {
                [-g.half, -g.half + 0.335]
            };
            curved_plate_y(b, col.trim, &outer, &inner, y);
            let post = if side > 0.0 {
                [0.530, 0.575]
            } else {
                [-0.575, -0.530]
            };
            b.cuboid(
                col.trim,
                [ax - 0.03, ax + 0.03],
                post,
                [r, r + r_in + 0.005],
            );
        }
    }
    // Peldaño bajo la puerta.
    b.cuboid(col.trim, [3.00, 3.45], [0.66, 0.90], [0.34, 0.39]);
    // Depósito lateral derecho entre las ruedas.
    b.cuboid(col.trim, [2.78, 3.92], [-0.87, -0.42], [0.36, 0.76]);
}

/// Contorno lateral de la cabina (x, z), en sentido antihorario, con los
/// tramos del parabrisas y del vidrio trasero (índices de sus aristas).
struct CabProfile {
    points: Vec<(f64, f64)>,
    windscreen: [usize; 2],
    rear_window: [usize; 2],
}

fn cab_profile(g: &Geometry) -> CabProfile {
    let r = g.r_tyre;
    let bottom = 0.39;
    let mut p: Vec<(f64, f64)> = Vec::new();
    let front_x = g.x_front + CAB_ARCH;
    let rear_x = g.x_rear - CAB_ARCH;
    p.push((front_x, bottom));
    p.push((rear_x, bottom));
    // Recorte sobre la rueda trasera.
    let rear_end = 128.0_f64.to_radians();
    for k in 0..=6 {
        let a = PI + (rear_end - PI) * (k as f64 / 6.0);
        p.push((g.x_rear + CAB_ARCH * a.cos(), r + CAB_ARCH * a.sin()));
    }
    // Costado trasero, esquina del techo y techo.
    p.extend([
        (4.190, 0.950),
        (4.198, 1.100),
        (4.200, 1.270),
        (4.195, 1.450),
        (4.178, 1.600),
        (4.140, 1.720),
        (4.075, 1.830),
        (3.980, 1.905),
        (3.700, 1.920),
        (3.400, 1.917),
        (3.150, 1.905),
        (3.050, 1.870),
        (2.990, 1.820),
        (2.880, 1.700),
        (2.770, 1.550),
        (2.670, 1.380),
        (2.600, 1.200),
        (2.565, 1.040),
        (2.555, 0.900),
    ]);
    let rear_window = [index_of(&p, (4.200, 1.270)), index_of(&p, (4.140, 1.720))];
    // El parabrisas va de la nariz (z = 1,04 m) al travesaño del techo.
    let windscreen = [index_of(&p, (2.990, 1.820)), index_of(&p, (2.565, 1.040))];
    // Recorte sobre la rueda delantera, de la nariz al bajo.
    let nose_a = ((2.550 - g.x_front) / CAB_ARCH).clamp(-1.0, 1.0).acos();
    for k in 0..=6 {
        let a = nose_a * (1.0 - k as f64 / 6.0);
        p.push((g.x_front + CAB_ARCH * a.cos(), r + CAB_ARCH * a.sin()));
    }
    CabProfile {
        points: p,
        windscreen,
        rear_window,
    }
}

fn index_of(points: &[(f64, f64)], p: (f64, f64)) -> usize {
    points
        .iter()
        .position(|&q| (q.0 - p.0).abs() < 1e-12 && (q.1 - p.1).abs() < 1e-12)
        .expect("punto del contorno de la cabina")
}

/// Normal hacia dentro (izquierda del recorrido antihorario) de cada vértice.
fn inward_normals(p: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let prev = p[(i + n - 1) % n];
            let next = p[(i + 1) % n];
            let left = |a: (f64, f64), c: (f64, f64)| {
                let (dx, dz) = (c.0 - a.0, c.1 - a.1);
                let len = dx.hypot(dz).max(1e-12);
                (-dz / len, dx / len)
            };
            let (a, c) = (left(prev, p[i]), left(p[i], next));
            let (nx, nz) = (a.0 + c.0, a.1 + c.1);
            let len = nx.hypot(nz).max(1e-12);
            (nx / len, nz / len)
        })
        .collect()
}

/// Cabina panorámica a la izquierda: contorno de chapa y marcos gris oscuro,
/// parabrisas, vidrio trasero y vidrios laterales hundidos con su escalón,
/// manilla y baliza.
fn cab(b: &mut Builder, g: &Geometry, col: Colors) {
    let prof = cab_profile(g);
    let p = &prof.points;
    let n = p.len();
    let normals = inward_normals(p);
    let [y_in, y_out] = CAB_Y;
    let frame = 0.045;
    let depth = 0.018;
    let in_glass = |i: usize, range: [usize; 2]| {
        let [a, z] = if range[0] <= range[1] {
            range
        } else {
            [range[1], range[0]]
        };
        i >= a && i < z
    };
    let is_glass = |i: usize| in_glass(i, prof.windscreen) || in_glass(i, prof.rear_window);
    let at = |q: (f64, f64), y: f64| -> Point3 { [q.0, y, q.1] };
    let sunk =
        |i: usize| -> (f64, f64) { (p[i].0 + normals[i].0 * depth, p[i].1 + normals[i].1 * depth) };
    let inner_of = |i: usize, j: usize, y: f64| -> Point3 {
        let m = ((p[i].0 + p[j].0) * 0.5, (p[i].1 + p[j].1) * 0.5);
        let nm = (normals[i].0 + normals[j].0, normals[i].1 + normals[j].1);
        [m.0 + nm.0 * 0.2, y, m.1 + nm.1 * 0.2]
    };

    // Contorno: piso, recortes, nariz, techo y costado trasero.
    let (ya, yb) = (y_in + frame, y_out - frame);
    let ym = (y_in + y_out) * 0.5;
    for i in 0..n {
        let j = (i + 1) % n;
        if !is_glass(i) {
            b.convex_face(
                col.trim,
                [
                    at(p[i], y_in),
                    at(p[j], y_in),
                    at(p[j], y_out),
                    at(p[i], y_out),
                ],
                inner_of(i, j, ym),
            );
            continue;
        }
        let (si, sj) = (sunk(i), sunk(j));
        b.convex_face(
            col.trim,
            [at(p[i], y_in), at(p[j], y_in), at(p[j], ya), at(p[i], ya)],
            inner_of(i, j, (y_in + ya) * 0.5),
        );
        b.convex_face(
            col.trim,
            [at(p[i], yb), at(p[j], yb), at(p[j], y_out), at(p[i], y_out)],
            inner_of(i, j, (yb + y_out) * 0.5),
        );
        b.convex_face(
            col.glass,
            [at(si, ya), at(sj, ya), at(sj, yb), at(si, yb)],
            inner_of(i, j, ym),
        );
        // Escalón a cada lado del vidrio.
        let mid = |q: (f64, f64), s: (f64, f64)| ((q.0 + s.0) * 0.5, (q.1 + s.1) * 0.5);
        let c = mid(mid(p[i], p[j]), mid(si, sj));
        b.convex_face(
            col.trim,
            [at(p[i], ya), at(p[j], ya), at(sj, ya), at(si, ya)],
            [c.0, ya - 1.0, c.1],
        );
        b.convex_face(
            col.trim,
            [at(p[i], yb), at(p[j], yb), at(sj, yb), at(si, yb)],
            [c.0, yb + 1.0, c.1],
        );
    }
    // Escalón en los extremos de cada vidrio del contorno: mira hacia el
    // vidrio, en contra del vértice vecino que queda fuera de él.
    for range in [prof.windscreen, prof.rear_window] {
        let (a, z) = (range[0].min(range[1]), range[0].max(range[1]));
        for (k, away) in [(a, (a + n - 1) % n), (z, (z + 1) % n)] {
            let s = sunk(k);
            b.convex_face(
                col.trim,
                [at(p[k], ya), at(p[k], yb), at(s, yb), at(s, ya)],
                [p[away].0, ym, p[away].1],
            );
        }
    }

    // Costados: izquierdo con la puerta y el vidrio trasero, derecho junto
    // a la pluma.
    let door = vec![
        (2.628, 1.060),
        (3.150, 1.140),
        (3.660, 1.215),
        (3.660, 1.860),
        (3.150, 1.850),
        (3.028, 1.800),
        (2.928, 1.690),
        (2.818, 1.540),
        (2.723, 1.370),
        (2.658, 1.200),
    ];
    let quarter = vec![
        (3.735, 0.700),
        (4.130, 1.060),
        (4.140, 1.250),
        (4.135, 1.430),
        (4.115, 1.580),
        (4.075, 1.700),
        (4.010, 1.800),
        (3.930, 1.855),
        (3.735, 1.862),
    ];
    let door_edge = door[2].0;
    side_panel(
        b,
        col,
        y_out,
        1.0,
        p,
        &[door, quarter],
        depth,
        Some(door_edge),
    );
    let right_front = vec![
        (2.668, 1.150),
        (3.660, 1.150),
        (3.660, 1.860),
        (3.150, 1.850),
        (3.028, 1.800),
        (2.928, 1.690),
        (2.818, 1.540),
        (2.723, 1.370),
        (2.683, 1.250),
    ];
    let right_rear = vec![
        (3.735, 1.150),
        (4.140, 1.150),
        (4.135, 1.430),
        (4.115, 1.580),
        (4.075, 1.700),
        (4.010, 1.800),
        (3.930, 1.855),
        (3.735, 1.862),
    ];
    side_panel(
        b,
        col,
        y_in,
        -1.0,
        p,
        &[right_front, right_rear],
        depth,
        None,
    );

    // Manilla de la puerta y faro de trabajo en la nariz izquierda.
    b.cuboid(
        col.chrome,
        [3.47, 3.57],
        [y_out, y_out + 0.014],
        [0.97, 0.995],
    );
    b.cuboid(col.trim, [2.50, 2.59], [0.62, 0.76], [0.96, 1.08]);
    b.cuboid(col.headlamp, [2.46, 2.50], [0.635, 0.745], [0.975, 1.065]);

    // Baliza giratoria sobre el techo, hasta la altura total (cota U2).
    let (bx, by) = (3.605, 0.72);
    b.cylinder_z(col.trim, (bx, by), [1.90, 1.955], 0.065, 16);
    b.cylinder_z(col.amber, (bx, by), [1.955, g.h], 0.055, 16);
}

/// Costado plano de la cabina en `y = plane`, con la normal hacia `outward`
/// (±1): el contorno `outer` (x, z) menos los vidrios `holes`, en franjas
/// verticales que comparten sus vértices (sin vértices en T); los vidrios,
/// hundidos `depth` con su escalón. Con `seam`, la chapa delante de esa `x`
/// (la puerta) no comparte vértices con la de detrás: su borde se ve.
fn side_panel(
    b: &mut Builder,
    col: Colors,
    plane: f64,
    outward: f64,
    outer: &[(f64, f64)],
    holes: &[Vec<(f64, f64)>],
    depth: f64,
    seam: Option<f64>,
) {
    let mut edges: Vec<[(f64, f64); 2]> = Vec::new();
    let mut xs: Vec<f64> = Vec::new();
    for poly in std::iter::once(outer).chain(holes.iter().map(Vec::as_slice)) {
        for k in 0..poly.len() {
            let (a, c) = (poly[k], poly[(k + 1) % poly.len()]);
            xs.push(a.0);
            if a.0 < c.0 {
                edges.push([a, c]);
            } else if c.0 < a.0 {
                edges.push([c, a]);
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let z_at = |e: &[(f64, f64); 2], x: f64| -> f64 {
        if x == e[0].0 {
            e[0].1
        } else if x == e[1].0 {
            e[1].1
        } else {
            e[0].1 + (x - e[0].0) * (e[1].1 - e[0].1) / (e[1].0 - e[0].0)
        }
    };
    // Cruces de cada franja, ordenados de abajo hacia arriba.
    let slabs: Vec<Vec<(f64, f64)>> = xs
        .windows(2)
        .map(|w| {
            let mut cross: Vec<(f64, f64)> = edges
                .iter()
                .filter(|e| e[0].0 <= w[0] && e[1].0 >= w[1])
                .map(|e| (z_at(e, w[0]), z_at(e, w[1])))
                .collect();
            cross.sort_by(|p, q| (p.0 + p.1).total_cmp(&(q.0 + q.1)));
            cross
        })
        .collect();
    // Puntos de cada borde de franja: los de las dos franjas vecinas.
    let mut marks: Vec<Vec<f64>> = vec![Vec::new(); xs.len()];
    for (s, cross) in slabs.iter().enumerate() {
        for &(za, zb) in cross {
            marks[s].push(za);
            marks[s + 1].push(zb);
        }
    }
    for m in &mut marks {
        m.sort_by(f64::total_cmp);
        m.dedup();
    }
    let glass_plane = plane - outward * depth;
    for (s, cross) in slabs.iter().enumerate() {
        let x = [xs[s], xs[s + 1]];
        for k in 0..cross.len().saturating_sub(1) {
            let (lo, hi) = (cross[k], cross[k + 1]);
            let pick = |m: &[f64], a: f64, c: f64| -> Vec<f64> {
                m.iter().copied().filter(|&z| z >= a && z <= c).collect()
            };
            let left = pick(&marks[s], lo.0, hi.0);
            let right = pick(&marks[s + 1], lo.1, hi.1);
            if left.is_empty() || right.is_empty() {
                continue;
            }
            let glass = k % 2 == 1;
            let (rgb, y) = if glass {
                (col.glass, glass_plane)
            } else {
                (col.trim, plane)
            };
            let door = seam.is_some_and(|s| x[1] <= s);
            zip(b, rgb, x, &left, &right, y, outward, u32::from(door));
        }
    }
    // Escalón alrededor de cada vidrio, mirando hacia su interior.
    for hole in holes {
        let area: f64 = (0..hole.len())
            .map(|k| {
                let (a, c) = (hole[k], hole[(k + 1) % hole.len()]);
                a.0 * c.1 - c.0 * a.1
            })
            .sum();
        let ccw = area > 0.0;
        for k in 0..hole.len() {
            let (a, c) = (hole[k], hole[(k + 1) % hole.len()]);
            let (dx, dz) = if ccw {
                (c.0 - a.0, c.1 - a.1)
            } else {
                (a.0 - c.0, a.1 - c.1)
            };
            let len = dx.hypot(dz).max(1e-12);
            // Fuera del vidrio: a la derecha del recorrido antihorario.
            let mx = (a.0 + c.0) * 0.5 + dz / len * 0.05;
            let mz = (a.1 + c.1) * 0.5 - dx / len * 0.05;
            b.convex_face(
                col.trim,
                [
                    [a.0, plane, a.1],
                    [c.0, plane, c.1],
                    [c.0, glass_plane, c.1],
                    [a.0, glass_plane, a.1],
                ],
                [mx, (plane + glass_plane) * 0.5, mz],
            );
        }
    }
}

/// Franja entre dos bordes verticales en `x[0]` y `x[1]` con sus puntos
/// (de abajo hacia arriba), en triángulos que avanzan por ambos bordes, con
/// la normal hacia `outward` (±y) y del grupo de suavizado `group`.
fn zip(
    b: &mut Builder,
    rgb: [u8; 3],
    x: [f64; 2],
    left: &[f64],
    right: &[f64],
    y: f64,
    outward: f64,
    group: u32,
) {
    let t = |v: &[f64], i: usize| -> f64 {
        let span = v[v.len() - 1] - v[0];
        if span > 0.0 {
            (v[i] - v[0]) / span
        } else {
            1.0
        }
    };
    let (mut i, mut j) = (0usize, 0usize);
    while i + 1 < left.len() || j + 1 < right.len() {
        let take_left = if i + 1 >= left.len() {
            false
        } else if j + 1 >= right.len() {
            true
        } else {
            t(left, i + 1) <= t(right, j + 1)
        };
        let (p, q) = ([x[0], y, left[i]], [x[1], y, right[j]]);
        let r = if take_left {
            [x[0], y, left[i + 1]]
        } else {
            [x[1], y, right[j + 1]]
        };
        // Componente y de (q − p) × (r − p): su signo, el de `outward`.
        let ny = (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]);
        if ny.abs() > 1e-12 {
            let tri = if ny * outward > 0.0 {
                [p, q, r]
            } else {
                [p, r, q]
            };
            b.polygon(rgb, &tri, group);
        }
        if take_left {
            i += 1;
        } else {
            j += 1;
        }
    }
}

/// Capó del motor a la derecha de la pluma, con rejilla lateral, faro,
/// espejo en mástil y prefiltro de aire.
fn hood(b: &mut Builder, g: &Geometry, col: Colors) {
    let y_in = -0.27;
    // (x, bajo, techo, costado exterior)
    let stations: &[(f64, f64, f64, f64)] = &[
        (2.28, 0.95, 1.06, 0.80),
        (2.40, 0.92, 1.20, 0.86),
        (2.60, 0.92, 1.26, 0.88),
        (2.80, 0.75, 1.28, 0.88),
        (3.40, 0.75, 1.30, 0.88),
        (3.95, 0.75, 1.30, 0.88),
        (4.15, 0.92, 1.30, 0.88),
        (4.30, 0.92, 1.30, 0.86),
    ];
    let rings: Vec<Vec<Point3>> = stations
        .iter()
        .map(|&(x, zb_raw, zt, out)| {
            let zb = wheel_arch_floor_z(x, g, zb_raw);
            let yo = -out;
            let ym = (yo + y_in) * 0.5;
            let z_sh = zb + (zt - zb) * 0.66;
            vec![
                [x, yo + 0.03, zb],
                [x, yo, z_sh],
                [x, yo + 0.07, zt - 0.035],
                [x, ym, zt],
                [x, y_in, zt - 0.02],
                [x, y_in, zb],
            ]
        })
        .collect();
    for i in 0..rings.len() - 1 {
        b.band(col.paint, &rings[i + 1], &rings[i]);
    }
    b.cap(col.paint, &rings[0], true);
    b.cap(col.paint, &rings[rings.len() - 1], false);
    // Rejilla lateral oscura.
    b.cuboid(col.trim, [3.30, 3.90], [-0.885, -0.868], [1.00, 1.17]);
    // Faro y luz de giro en la esquina delantera del capó.
    b.cuboid(col.headlamp, [2.24, 2.31], [-0.80, -0.62], [1.00, 1.09]);
    b.cuboid(col.amber, [2.25, 2.31], [-0.62, -0.57], [1.00, 1.09]);
    // Espejo derecho en su mástil (vista lateral: 1,26 a 1,67 m).
    tube_between(
        b,
        col.trim,
        [2.33, -0.80, 1.08],
        [2.18, -0.84, 1.30],
        0.014,
        8,
    );
    b.cuboid(col.trim, [2.13, 2.19], [-0.905, -0.79], [1.26, 1.67]);
    // Prefiltro de aire sobre el capó, atrás.
    b.cylinder_z(col.trim, (4.10, -0.62), [1.27, 1.36], 0.07, 12);
    b.cylinder_z(col.trim, (4.10, -0.62), [1.36, 1.39], 0.085, 12);
}

/// Torre trasera con el pivote de la pluma, contrapeso, enganche y pilotos
/// en sus brazos.
fn rear(b: &mut Builder, g: &Geometry, col: Colors) {
    let l = g.l;
    extrude_xz(
        b,
        col.paint,
        &[
            (4.22, 0.62),
            (l, 0.62),
            (l, 1.38),
            (l - 0.044, 1.425),
            (l - 0.144, 1.44),
            (4.22, 1.37),
        ],
        [-0.35, 0.35],
    );
    // Contrapeso con las esquinas inferiores redondeadas (vista trasera).
    let ring: Vec<Point3> = [
        (-0.39, 0.70),
        (-0.39, 0.52),
        (-0.37, 0.45),
        (-0.31, 0.405),
        (-0.22, 0.39),
        (0.22, 0.39),
        (0.31, 0.405),
        (0.37, 0.45),
        (0.39, 0.52),
        (0.39, 0.70),
    ]
    .iter()
    .map(|&(y, z)| [4.86, y, z])
    .collect();
    b.prism(col.paint, &ring, [l - 0.03 - 4.86, 0.0, 0.0]);
    // Boca de enganche que asoma del contrapeso y su pasador.
    b.cuboid(col.trim, [l - 0.07, l - 0.001], [-0.11, 0.11], [0.50, 0.60]);
    b.cylinder_z(col.chrome, (l - 0.035, 0.0), [0.47, 0.63], 0.016, 10);
    // Pilotos traseros en brazos a ambos lados de la torre.
    for side in [-1.0, 1.0] {
        let arm = if side > 0.0 {
            [0.35, 0.47]
        } else {
            [-0.47, -0.35]
        };
        b.cuboid(col.trim, [4.99, 5.05], arm, [0.995, 1.045]);
        let (lamp, turn): ([f64; 2], [f64; 2]) = if side > 0.0 {
            ([0.47, 0.61], [0.61, 0.68])
        } else {
            ([-0.61, -0.47], [-0.68, -0.61])
        };
        b.cuboid(
            col.trim,
            [4.98, 5.04],
            [lamp[0].min(turn[0]), lamp[1].max(turn[1])],
            [0.97, 1.07],
        );
        b.cuboid(col.taillamp, [5.04, 5.07], lamp, [0.98, 1.06]);
        b.cuboid(col.amber, [5.04, 5.07], turn, [0.98, 1.06]);
    }
}

/// Neumático 12-16.5 redondo con hombros, flanco, llanta plateada de plato
/// hundido, cubo oscuro y ocho tuercas.
fn tyre_12_16_5(b: &mut Builder, wheel: Wheel, col: Colors) {
    let r = wheel.radius;
    let (y0, y1) = (wheel.left, wheel.right);
    let w = y1 - y0;
    let outer_right = y0 + y1 > 0.0;
    let sides = 32usize;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..sides)
            .map(|i| {
                let a = TAU * i as f64 / sides as f64 + FRAC_PI_2;
                [wheel.x + rad * a.cos(), y, r + rad * a.sin()]
            })
            .collect()
    };
    let (y_out, y_in, inward) = if outer_right {
        (y1, y0, -1.0)
    } else {
        (y0, y1, 1.0)
    };
    let bevel = (w * 0.12).min(0.04);
    let r_shoulder = r - bevel * 0.6;
    let r_rim = r * 0.56;
    let band_out = |b: &mut Builder, a: &[Point3], c: &[Point3], rgb: [u8; 3]| {
        if outer_right {
            b.band(rgb, a, c);
        } else {
            b.band(rgb, c, a);
        }
    };
    let in_side = ring(y_in, r_shoulder);
    let in_tread = ring(y_in - inward * bevel, r);
    let out_tread = ring(y_out + inward * bevel, r);
    let out_side = ring(y_out, r_shoulder);
    let rim_outer = ring(y_out + inward * 0.012, r_rim);
    let rim_lip = ring(y_out + inward * (w * 0.12), r_rim * 0.90);
    let rim_dish = ring(y_out + inward * (w * 0.26), r_rim * 0.55);
    band_out(b, &out_tread, &in_tread, col.trim);
    band_out(b, &out_side, &out_tread, col.trim);
    band_out(b, &in_tread, &in_side, col.trim);
    b.cap(col.trim, &in_side, !outer_right);
    band_out(b, &rim_outer, &out_side, col.trim);
    band_out(b, &rim_lip, &rim_outer, col.chrome);
    band_out(b, &rim_dish, &rim_lip, col.chrome);
    b.cap(col.chrome, &rim_dish, outer_right);

    // Cubo oscuro que asoma del plato.
    let hub = |y: f64, rad: f64| -> Vec<Point3> {
        (0..16)
            .map(|i| {
                let a = TAU * i as f64 / 16.0 + FRAC_PI_2;
                [wheel.x + rad * a.cos(), y, r + rad * a.sin()]
            })
            .collect()
    };
    let y_dish = y_out + inward * (w * 0.26);
    let hub_base = hub(y_dish + inward * 0.002, r_rim * 0.34);
    let hub_tip = hub(y_out + inward * (w * 0.12), r_rim * 0.28);
    band_out(b, &hub_tip, &hub_base, col.trim);
    b.cap(col.trim, &hub_tip, outer_right);
    // Ocho tuercas sobre el plato.
    let r_bolt = r_rim * 0.44;
    let y_bolt = y_dish - inward * 0.006;
    for k in 0..8 {
        let a = TAU * (k as f64) / 8.0 + PI / 8.0;
        let (bx, bz) = (wheel.x + r_bolt * a.cos(), r + r_bolt * a.sin());
        let hex: Vec<Point3> = (0..6)
            .map(|i| {
                let t = TAU * (i as f64) / 6.0;
                [bx + 0.012 * t.cos(), y_bolt, bz + 0.012 * t.sin()]
            })
            .collect();
        b.cap(col.trim, &hex, outer_right);
    }
}
