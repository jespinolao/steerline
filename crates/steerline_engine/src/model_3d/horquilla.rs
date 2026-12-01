//! Generador del modelo 3D de la grúa horquilla contrapesada diésel Linde
//! H25 D (Serie 1202) para Steerline en Open CAD Studio.
//!
//! Sigue la vista lateral y la planta acotadas de la ficha VDI 2198 de Linde
//! (p. 6):
//! - las horquillas de 1,000 m bajadas, en posición de traslado, el
//!   portahorquillas ISO 2A de 1,150 m y el mástil de perfiles anidados
//!   (h1 = 2,288 m) con su cabezal y los dos cilindros de elevación detrás;
//! - los cilindros de inclinación sobre el techo, del cabezal del mástil a la
//!   viga delantera del techo protector;
//! - el techo protector de tubo curvado: pilar delantero inclinado, larguero
//!   que sube hacia atrás hasta h6 = 2,275 m y bajada trasera en dos
//!   montantes hasta el contrapeso, con travesaños transversales;
//! - la carrocería roja: costados planos hasta la línea de hombro y el
//!   contrapeso redondeado en planta (el contorno que da Wa = 2,415 m con
//!   b13 = 0,659 m), con el paso de rueda trasero y su forro oscuro, la
//!   rejilla, los pilotos redondos y el enganche atrás;
//! - el capó oscuro con el asiento y el apoyabrazos de mandos, el peldaño de
//!   entrada, los guardabarros delanteros y los neumáticos superelásticos.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{
    geom::{cross, dot, normalize_floored, sub},
    spec::Spec,
    Builder, Ctx, Hub, Point3, Wheel, WheelPaints,
};

/// Cotas de la ficha a las que se dibuja el modelo; se escalan a las de la
/// unidad.
const LENGTH: f64 = 3.699;
const WIDTH: f64 = 1.180;
const HEIGHT: f64 = 2.288;
/// Altura del techo protector (h6).
const ROOF_TOP: f64 = 2.275;
/// Centros de los ejes, desde las puntas de las horquillas.
const FRONT_AXLE: f64 = 1.4165;
const REAR_AXLE: f64 = 3.3215;
/// Medio ancho de la carrocería trasera (b2 / 2).
const BODY: f64 = 0.588;
/// Donde empieza el redondeo en planta del contrapeso.
const ROUND_FROM: f64 = 3.26;
/// Borde inferior de los costados rojos y del contrapeso detrás de las ruedas.
const SILL: f64 = 0.36;
const REAR_BOTTOM: f64 = 0.20;
/// Paso de rueda trasero: medio largo y altura del arco.
const ARCH_HALF: f64 = 0.345;
const ARCH_TOP: f64 = 0.635;
/// Hasta donde llega hacia dentro el forro del paso de rueda trasero (la
/// cara interior de los neumáticos traseros queda a 0,398 m).
const LINER_INNER: f64 = 0.392;
/// Capó oscuro: retranqueo bajo el contorno rojo y ancho de su costado.
const LID_INSET: f64 = 0.043;
const LID_SIDE: f64 = 0.545;
/// Techo protector: centro y ancho de los tubos de cada costado.
const FRAME_Y: [f64; 2] = [0.505, 0.555];

#[derive(Clone, Copy)]
struct ForkliftColors {
    /// Rojo Linde suavizado: costados y contrapeso.
    paint: [u8; 3],
    /// Gris antracita: mástil, techo protector, capó, bastidor y neumáticos.
    trim: [u8; 3],
    /// Acero gris medio: horquillas, portahorquillas y pedales.
    steel: [u8; 3],
    /// Llantas de acero.
    rim: [u8; 3],
    /// Pantalla del tablero.
    glass: [u8; 3],
    /// Vástagos, peldaño, moldura del zócalo, tuercas y bulón.
    chrome: [u8; 3],
    /// Focos de trabajo delanteros.
    headlamp: [u8; 3],
    /// Pilotos traseros redondos.
    taillamp: [u8; 3],
}

impl Default for ForkliftColors {
    fn default() -> Self {
        Self {
            paint: [204, 96, 88],
            trim: [74, 78, 84],
            steel: [112, 116, 122],
            rim: [150, 154, 160],
            glass: [170, 192, 208],
            chrome: [206, 210, 215],
            headlamp: [244, 246, 248],
            taillamp: [204, 62, 60],
        }
    }
}

/// Escala de las cotas de la ficha a las de la unidad.
#[derive(Clone, Copy)]
struct Scale([f64; 3]);

impl Scale {
    fn p(self, x: f64, y: f64, z: f64) -> Point3 {
        [x * self.0[0], y * self.0[1], z * self.0[2]]
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(ForkliftColors::default, |s| ForkliftColors {
        paint: s.colors.paint,
        trim: s.colors.trim,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
        ..ForkliftColors::default()
    });
    let s = Scale([c.l / LENGTH, c.w / WIDTH, c.h / HEIGHT]);

    bind_plan_split_at_forks(b, c, colors.paint, colors.steel);
    forks_and_mast(b, s, colors);
    overhead_guard(b, s, colors);
    body(b, s, colors);
    operator_station(b, s, colors);
    for &wheel in &c.wheels {
        // Llanta delantera de 8 tuercas y trasera de 5, como en la ficha.
        let bolts = if wheel.x < c.l * 0.5 { 8 } else { 5 };
        superelastic_wheel(b, wheel, colors, bolts);
    }

    (
        Hub::Plain(0),
        WheelPaints {
            tyre: colors.trim,
            rim: colors.rim,
        },
    )
}

/// Los puntos del contorno en planta quedan como vértices del modelo (la
/// planta y el modelo coinciden).
fn bind_plan_split_at_forks(b: &mut Builder, c: &Ctx, paint: [u8; 3], steel: [u8; 3]) {
    let fork_x_cut = 1.015 * (c.l / LENGTH);
    let m_paint = b.mesh(paint);
    let m_steel = b.mesh(steel);
    for outline in &c.bodies {
        for &(x, y) in &outline.points {
            if x <= fork_x_cut {
                b.vertex(m_steel, [x, y, 0.052 * (c.h / HEIGHT)]);
            } else {
                b.vertex(m_paint, [x, y, 0.58 * (c.h / HEIGHT)]);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Piezas básicas
// ---------------------------------------------------------------------------

/// Los dos costados de un tramo transversal del costado izquierdo.
fn sides(y: [f64; 2]) -> [[f64; 2]; 2] {
    [[y[0], y[1]], [-y[1], -y[0]]]
}

fn block(b: &mut Builder, s: Scale, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
    let (lo, hi) = (s.p(x[0], y[0], z[0]), s.p(x[1], y[1], z[1]));
    b.cuboid(rgb, [lo[0], hi[0]], [lo[1], hi[1]], [lo[2], hi[2]]);
}

/// Prisma de perfil convexo en el plano xz entre `y[0]` e `y[1]`, con las
/// cotas de la ficha llevadas a las de la unidad (`s`).
fn extrude_xz_scaled(b: &mut Builder, s: Scale, rgb: [u8; 3], xz: &[(f64, f64)], y: [f64; 2]) {
    let ring: Vec<Point3> = xz.iter().map(|&(x, z)| s.p(x, y[0], z)).collect();
    b.prism(rgb, &ring, [0.0, (y[1] - y[0]) * s.0[1], 0.0]);
}

/// Cilindro de `a` a `end` (puntos ya escalados), con sus dos tapas.
fn tube(b: &mut Builder, rgb: [u8; 3], a: Point3, end: Point3, radius: f64, sides: u32) {
    let d = sub(end, a);
    if dot(d, d) < 1e-18 {
        return;
    }
    let dir = normalize_floored(d);
    let up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = normalize_floored(cross(up, dir));
    let v = cross(dir, u);
    let n = sides.max(8);
    let ring_a: Vec<Point3> = (0..n)
        .map(|i| {
            let (sa, ca) = (TAU * f64::from(i) / f64::from(n)).sin_cos();
            [
                a[0] + radius * (ca * u[0] + sa * v[0]),
                a[1] + radius * (ca * u[1] + sa * v[1]),
                a[2] + radius * (ca * u[2] + sa * v[2]),
            ]
        })
        .collect();
    let ring_b: Vec<Point3> = ring_a
        .iter()
        .map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
        .collect();
    // La banda mira hacia fuera; cada tapa, hacia su extremo.
    b.band(rgb, &ring_a, &ring_b);
    b.cap(rgb, &ring_a, true);
    b.cap(rgb, &ring_b, false);
}

/// Perfil rectangular recto de `a` a `end` (puntos ya escalados): `wy` de
/// ancho transversal y `wz` de alto.
fn post(b: &mut Builder, rgb: [u8; 3], a: Point3, end: Point3, wy: f64, wz: f64) {
    let d = sub(end, a);
    if dot(d, d) < 1e-18 {
        return;
    }
    let dir = normalize_floored(d);
    let across = if dir[1].abs() > 0.92 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let k = dot(dir, across);
    let u = normalize_floored([
        across[0] - k * dir[0],
        across[1] - k * dir[1],
        across[2] - k * dir[2],
    ]);
    let v = cross(dir, u);
    let ring: Vec<Point3> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .iter()
        .map(|&(i, j)| {
            [
                a[0] + i * wy * u[0] + j * wz * v[0],
                a[1] + i * wy * u[1] + j * wz * v[1],
                a[2] + i * wy * u[2] + j * wz * v[2],
            ]
        })
        .collect();
    let top: Vec<Point3> = ring
        .iter()
        .map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
        .collect();
    b.band(rgb, &ring, &top);
    b.cap(rgb, &ring, true);
    b.cap(rgb, &top, false);
}

/// Polilínea del plano xz por `corners`, con cada esquina interior
/// redondeada por un arco de radio `radii[k]` en tramos de a lo más 10°.
fn rounded(corners: &[(f64, f64)], radii: &[f64]) -> Vec<(f64, f64)> {
    let unit = |a: (f64, f64), c: (f64, f64)| {
        let (dx, dz) = (c.0 - a.0, c.1 - a.1);
        let l = dx.hypot(dz).max(1e-12);
        (dx / l, dz / l)
    };
    let mut out = vec![corners[0]];
    for k in 1..corners.len() - 1 {
        let (p0, p1, p2) = (corners[k - 1], corners[k], corners[k + 1]);
        let (d1, d2) = (unit(p0, p1), unit(p1, p2));
        let turn = (d1.0 * d2.1 - d1.1 * d2.0).atan2(d1.0 * d2.0 + d1.1 * d2.1);
        let r = radii[k];
        if r <= 0.0 || turn.abs() < 1e-9 {
            out.push(p1);
            continue;
        }
        let back = r * (turn.abs() * 0.5).tan();
        let start = (p1.0 - d1.0 * back, p1.1 - d1.1 * back);
        let side = turn.signum();
        let centre = (start.0 - d1.1 * side * r, start.1 + d1.0 * side * r);
        let v = (start.0 - centre.0, start.1 - centre.1);
        let steps = (turn.abs() / 10f64.to_radians()).ceil().max(2.0) as usize;
        for i in 0..=steps {
            let (sa, ca) = (turn * i as f64 / steps as f64).sin_cos();
            out.push((
                centre.0 + v.0 * ca - v.1 * sa,
                centre.1 + v.0 * sa + v.1 * ca,
            ));
        }
    }
    out.push(corners[corners.len() - 1]);
    out
}

/// Perfil rectangular barrido por `path` (puntos de un plano perpendicular a
/// `up`, en cotas de la ficha). La sección va de `width[0]` a `width[1]` a lo
/// largo de `up` y, a lo largo de la normal n = tangente × `up`, de
/// `thick(i).0` a `thick(i).1` en el punto `i` (alargada en los codos). Los
/// tramos seguidos comparten vértices: un codo de tramos cortos se sombrea
/// liso y solo se ven las cuatro aristas largas y las tapas.
fn sweep(
    b: &mut Builder,
    s: Scale,
    rgb: [u8; 3],
    path: &[Point3],
    up: Point3,
    width: [f64; 2],
    thick: &dyn Fn(usize) -> (f64, f64),
) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let frame: Vec<(Point3, f64)> = (0..n)
        .map(|i| {
            let before = normalize_floored(sub(path[i.max(1)], path[i.max(1) - 1]));
            let after =
                normalize_floored(sub(path[(i + 1).min(n - 1)], path[(i + 1).min(n - 1) - 1]));
            let d = normalize_floored([
                before[0] + after[0],
                before[1] + after[1],
                before[2] + after[2],
            ]);
            (cross(d, up), 1.0 / dot(d, after).max(0.5))
        })
        .collect();
    let at = |i: usize, k: f64, w: f64| -> Point3 {
        let (n, m) = frame[i];
        let p = path[i];
        s.p(
            p[0] + n[0] * k * m + up[0] * w,
            p[1] + n[1] * k * m + up[1] * w,
            p[2] + n[2] * k * m + up[2] * w,
        )
    };
    let section = |i: usize| -> [Point3; 4] {
        let (lo, hi) = thick(i);
        [
            at(i, lo, width[0]),
            at(i, hi, width[0]),
            at(i, hi, width[1]),
            at(i, lo, width[1]),
        ]
    };
    let middle = |i: usize, j: usize| -> Point3 {
        let (a, c) = (section(i), section(j));
        let mut m = [0.0; 3];
        for p in a.iter().chain(c.iter()) {
            for (mk, pk) in m.iter_mut().zip(p) {
                *mk += pk / 8.0;
            }
        }
        m
    };
    for i in 0..n - 1 {
        let (a, c) = (section(i), section(i + 1));
        let inside = middle(i, i + 1);
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            b.convex_face(rgb, [a[k], a[k1], c[k1], c[k]], inside);
        }
    }
    for (i, j) in [(0, 1), (n - 1, n - 2)] {
        b.convex_face(rgb, section(i), middle(i, j));
    }
}

/// Barrido de espesor constante por una trayectoria del plano xz (`width`
/// a lo largo de y).
fn sweep_xz(
    b: &mut Builder,
    s: Scale,
    rgb: [u8; 3],
    path: &[(f64, f64)],
    width: [f64; 2],
    thickness: f64,
) {
    let points: Vec<Point3> = path.iter().map(|&(x, z)| [x, 0.0, z]).collect();
    let h = thickness * 0.5;
    sweep(b, s, rgb, &points, [0.0, 1.0, 0.0], width, &|_| (-h, h));
}

// ---------------------------------------------------------------------------
// Horquillas, portahorquillas, mástil y cilindros de inclinación
// ---------------------------------------------------------------------------

fn forks_and_mast(b: &mut Builder, s: Scale, col: ForkliftColors) {
    // Horquillas de 45 × 100 × 1 000 mm bajadas, en posición de traslado: hoja
    // de fondo plano con la punta afinada por arriba, talón curvo y caña
    // hasta la barra superior del portahorquillas, en una sola pieza.
    let fork: Vec<Point3> = rounded(
        &[
            (0.000, 0.0525),
            (0.150, 0.0525),
            (1.0225, 0.0525),
            (1.0225, 0.600),
        ],
        &[0.0, 0.0, 0.045, 0.0],
    )
    .into_iter()
    .map(|(x, z)| [x, 0.0, z])
    .collect();
    let thick = |i: usize| {
        if i == 0 {
            (-0.0225, -0.0065)
        } else {
            (-0.0225, 0.0225)
        }
    };
    for y in sides([0.235, 0.335]) {
        sweep(b, s, col.steel, &fork, [0.0, 1.0, 0.0], y, &thick);
    }

    // Portahorquillas ISO 2A de 1,150 m: barras superior e inferior, placas de
    // los extremos y la placa trasera baja entre los perfiles del mástil.
    for z in [[0.120, 0.195], [0.500, 0.580]] {
        block(b, s, col.steel, [1.045, 1.092], [-0.575, 0.575], z);
    }
    for y in sides([0.545, 0.575]) {
        block(b, s, col.steel, [1.045, 1.095], y, [0.120, 0.600]);
    }
    block(
        b,
        s,
        col.steel,
        [1.088, 1.104],
        [-0.280, 0.280],
        [0.120, 0.620],
    );

    // Mástil: perfiles exteriores en C (alma por fuera y alas hacia dentro)
    // con el perfil interior anidado, travesaños y cabezal con la nariz
    // redondeada.
    for sign in [-1.0, 1.0] {
        let y = |a: f64, c: f64| -> [f64; 2] {
            let (p, q) = (a * sign, c * sign);
            [p.min(q), p.max(q)]
        };
        block(
            b,
            s,
            col.trim,
            [1.100, 1.290],
            y(0.352, 0.375),
            [0.121, 2.200],
        );
        block(
            b,
            s,
            col.trim,
            [1.100, 1.128],
            y(0.300, 0.352),
            [0.121, 2.200],
        );
        block(
            b,
            s,
            col.trim,
            [1.262, 1.290],
            y(0.300, 0.352),
            [0.121, 2.200],
        );
        block(
            b,
            s,
            col.trim,
            [1.135, 1.255],
            y(0.272, 0.345),
            [0.150, 2.150],
        );
        // Ojo del cilindro de inclinación a cada lado del cabezal, con su
        // tapa clara.
        tube(
            b,
            col.trim,
            s.p(1.315, 0.375 * sign, 2.235),
            s.p(1.315, 0.432 * sign, 2.235),
            0.046,
            16,
        );
        tube(
            b,
            col.chrome,
            s.p(1.315, 0.432 * sign, 2.235),
            s.p(1.315, 0.438 * sign, 2.235),
            0.026,
            12,
        );
        // Cilindro de elevación detrás de cada perfil exterior.
        let yc = 0.320 * sign;
        tube(
            b,
            col.trim,
            s.p(1.330, yc, 0.180),
            s.p(1.330, yc, 1.320),
            0.034,
            12,
        );
        tube(
            b,
            col.chrome,
            s.p(1.330, yc, 1.300),
            s.p(1.330, yc, 2.150),
            0.021,
            10,
        );
    }
    block(
        b,
        s,
        col.trim,
        [1.128, 1.262],
        [-0.352, 0.352],
        [0.121, 0.215],
    );
    block(
        b,
        s,
        col.trim,
        [1.230, 1.262],
        [-0.352, 0.352],
        [1.200, 1.260],
    );
    block(
        b,
        s,
        col.trim,
        [1.135, 1.255],
        [-0.300, 0.300],
        [2.100, 2.150],
    );
    extrude_xz_scaled(
        b,
        s,
        col.trim,
        &[
            (1.100, 2.200),
            (1.100, 2.258),
            (1.128, HEIGHT),
            (1.300, HEIGHT),
            (1.335, 2.255),
            (1.335, 2.200),
        ],
        [-0.375, 0.375],
    );

    // Cilindros de inclinación sobre el techo: vástago desde el ojo del
    // cabezal y camisa hasta el soporte de la viga delantera del techo.
    for sign in [-1.0, 1.0] {
        let y = 0.405 * sign;
        tube(
            b,
            col.chrome,
            s.p(1.315, y, 2.235),
            s.p(1.520, y, 2.233),
            0.020,
            10,
        );
        tube(
            b,
            col.trim,
            s.p(1.500, y, 2.233),
            s.p(2.190, y, 2.226),
            0.034,
            12,
        );
        let yb = [
            (0.380 * sign).min(0.430 * sign),
            (0.380 * sign).max(0.430 * sign),
        ];
        block(b, s, col.trim, [2.120, 2.220], yb, [2.165, 2.250]);
    }
}

// ---------------------------------------------------------------------------
// Techo protector
// ---------------------------------------------------------------------------

/// Esquinas del eje del larguero del techo: sube hacia atrás de modo que la
/// cara superior del tubo (0,065 m), justo antes del codo trasero, quede en h6.
const RAIL_FRONT: (f64, f64) = (1.985, ROOF_TOP - 0.0905);
const RAIL_REAR: (f64, f64) = (2.890, ROOF_TOP - 0.0256);

/// Altura del eje del larguero del techo en `x` (tramo recto entre los codos).
fn roof_rail(x: f64) -> f64 {
    RAIL_FRONT.1 + (x - RAIL_FRONT.0) * (RAIL_REAR.1 - RAIL_FRONT.1) / (RAIL_REAR.0 - RAIL_FRONT.0)
}

fn overhead_guard(b: &mut Builder, s: Scale, col: ForkliftColors) {
    // Cada costado es un tubo continuo: pilar delantero desde el guardabarros,
    // codo al larguero que sube hacia atrás hasta h6 y codo a la bajada
    // trasera, que llega inclinada al contrapeso.
    let path = rounded(
        &[(1.500, 0.640), RAIL_FRONT, RAIL_REAR, (3.225, 1.110)],
        &[0.0, 0.15, 0.12, 0.0],
    );
    for y in sides(FRAME_Y) {
        sweep_xz(b, s, col.trim, &path, y, 0.065);
    }
    let yc = 0.5 * (FRAME_Y[0] + FRAME_Y[1]);
    for sign in [-1.0, 1.0] {
        let y = yc * sign;
        // Montante delantero de la bajada trasera y travesaño inferior que
        // cierra la ventana triangular sobre el contrapeso.
        post(
            b,
            col.trim,
            s.p(2.668, y, 2.200),
            s.p(2.805, y, 1.025),
            0.050,
            0.055,
        );
        post(
            b,
            col.trim,
            s.p(2.795, y, 1.105),
            s.p(3.200, y, 1.160),
            0.050,
            0.050,
        );
        // Foco de trabajo embutido en cada extremo de la viga delantera.
        let yl = [
            (0.440 * sign).min(0.490 * sign),
            (0.440 * sign).max(0.490 * sign),
        ];
        let zl = [roof_rail(2.106) - 0.020, roof_rail(2.106) + 0.020];
        block(b, s, col.headlamp, [2.056, 2.064], yl, zl);
    }
    // Vigas delantera y trasera entre los costados y travesaños finos del
    // techo transparente.
    let inner = [-FRAME_Y[0], FRAME_Y[0]];
    let bar = |x: f64, half: f64| [roof_rail(x) - half, roof_rail(x) + half];
    block(b, s, col.trim, [2.062, 2.150], inner, bar(2.106, 0.031));
    block(b, s, col.trim, [2.720, 2.800], inner, bar(2.760, 0.030));
    for x in [2.250, 2.370, 2.490, 2.610] {
        block(b, s, col.trim, [x - 0.014, x + 0.014], inner, bar(x, 0.018));
    }
}

// ---------------------------------------------------------------------------
// Carrocería roja, capó y contrapeso
// ---------------------------------------------------------------------------

/// Estación del contorno de la carrocería en planta, del costado izquierdo
/// (y ≥ 0): punto, normal hacia fuera, borde inferior, línea de hombro y si
/// el borde inferior es el del paso de rueda trasero.
#[derive(Clone, Copy)]
struct Station {
    x: f64,
    y: f64,
    nx: f64,
    ny: f64,
    bottom: f64,
    top: f64,
    arch: bool,
}

/// Línea de hombro (borde superior del rojo) detrás del canto delantero:
/// sube del costado al contrapeso.
fn shoulder(x: f64) -> f64 {
    let t = ((x - 2.31) / 0.80).clamp(0.0, 1.0);
    // Productos y no `powi`: en Windows, `powi` llama en debug al `pow` del
    // runtime de C y en release multiplica, y los dos redondean distinto. Con
    // productos, debug y release dan la misma malla.
    let s = 1.0 - t;
    1.062 - 0.157 * (s * s)
}

/// Borde del paso de rueda trasero en `x`: un arco casi rectangular que baja
/// casi a plomo a los dos lados de la rueda.
fn arch(x: f64) -> Option<f64> {
    let u = (x - REAR_AXLE).abs() / ARCH_HALF;
    // Productos y no `powi`, como en `shoulder`.
    (u < 1.0).then(|| 0.15 + (ARCH_TOP - 0.15) * (1.0 - (u * u) * (u * u)).powf(0.25))
}

/// Contorno en planta del contrapeso redondeado (el de la planta de la
/// ficha), de la cola (`a` = 0) al costado (`a` = π/2).
fn rear_outline(a: f64) -> (f64, f64) {
    let (sa, ca) = a.sin_cos();
    (
        ROUND_FROM + (LENGTH - ROUND_FROM) * ca.max(0.0).powf(0.85),
        BODY * sa.max(0.0).powf(0.92),
    )
}

fn rear_normal(a: f64) -> (f64, f64) {
    if a <= 1e-6 {
        return (1.0, 0.0);
    }
    if a >= FRAC_PI_2 - 1e-6 {
        return (0.0, 1.0);
    }
    let (x0, y0) = rear_outline(a - 1e-5);
    let (x1, y1) = rear_outline(a + 1e-5);
    let l = (x1 - x0).hypot(y1 - y0);
    ((y1 - y0) / l, (x0 - x1) / l)
}

/// Ángulo del contorno redondeado en el que el medio ancho vale `y`.
fn rear_angle(y: f64) -> f64 {
    (y / BODY).powf(1.0 / 0.92).asin()
}

fn stations() -> Vec<Station> {
    let mut out = Vec::new();
    let straight = |x: f64, top: f64, bottom: f64, arch: bool| Station {
        x,
        y: BODY,
        nx: 0.0,
        ny: 1.0,
        bottom,
        top,
        arch,
    };
    // Canto delantero del costado, detrás del peldaño: baja en curva.
    for (x, top) in [
        (2.215, 0.750),
        (2.240, 0.838),
        (2.270, 0.882),
        (2.310, 0.905),
    ] {
        out.push(straight(x, top, SILL, false));
    }
    for x in [
        2.40, 2.52, 2.64, 2.76, 2.88, 2.9795, 2.982, 2.987, 2.995, 3.005, 3.02, 3.04, 3.07, 3.11,
        3.16, 3.21,
    ] {
        let edge = arch(x).filter(|&z| z > SILL);
        out.push(straight(
            x,
            shoulder(x),
            edge.unwrap_or(SILL),
            edge.is_some(),
        ));
    }
    // Redondeo en planta, del costado (90°) a la cola (0°); el paso de rueda
    // baja a plomo justo detrás y por dentro del neumático.
    let mut angles: Vec<f64> = (0..15)
        .map(|k| (90.0 - 6.0 * f64::from(k)).to_radians())
        .collect();
    angles.extend([rear_angle(0.401), rear_angle(0.396), 0.0]);
    angles.sort_by(|p, q| q.total_cmp(p));
    for a in angles {
        let (x, y) = rear_outline(a);
        let (nx, ny) = rear_normal(a);
        let edge = (y > 0.40).then(|| arch(x)).flatten();
        out.push(Station {
            x,
            y,
            nx,
            ny,
            bottom: edge.unwrap_or(REAR_BOTTOM),
            top: shoulder(x),
            arch: edge.is_some(),
        });
    }
    out
}

/// Niveles (altura, retranqueo bajo el contorno) de la piel roja en una
/// estación: canto inferior recogido, costado a plomo y hombro que se curva
/// hacia el capó.
fn levels(st: &Station) -> [(f64, f64); 5] {
    let mid = (st.top - 0.10).min(0.78).max(st.bottom + 0.05);
    [
        (st.bottom, 0.016),
        (st.bottom + 0.025, 0.002),
        (mid, 0.002),
        (st.top - 0.06, 0.006),
        (st.top, 0.036),
    ]
}

/// Recorrido del contorno: costado derecho de delante atrás, la cola y el
/// costado izquierdo de atrás adelante (signo de y en cada estación).
fn around(list: &[Station]) -> Vec<(Station, f64)> {
    let mut out: Vec<(Station, f64)> = list.iter().map(|&st| (st, -1.0)).collect();
    out.extend(
        list.iter()
            .rev()
            .filter(|st| st.y > 1e-9)
            .map(|&st| (st, 1.0)),
    );
    out
}

fn smooth_max(a: f64, b: f64) -> f64 {
    0.5 * (a + b + ((a - b).powi(2) + 0.03f64.powi(2)).sqrt())
}

fn body(b: &mut Builder, s: Scale, col: ForkliftColors) {
    let list = stations();
    let ring = around(&list);
    let at = |st: &Station, sign: f64, z: f64, inset: f64| -> Point3 {
        s.p(st.x - st.nx * inset, sign * (st.y - st.ny * inset), z)
    };
    let axis = |x: f64, z: f64| s.p(x.clamp(2.2, ROUND_FROM), 0.0, z);

    // Piel roja de los costados y el contrapeso: una superficie continua de
    // vértices compartidos; solo se ven sus bordes (hombro, canto delantero y
    // borde inferior con el paso de rueda).
    for pair in ring.windows(2) {
        let ((s0, g0), (s1, g1)) = (pair[0], pair[1]);
        let (l0, l1) = (levels(&s0), levels(&s1));
        for k in 0..4 {
            let quad = [
                at(&s0, g0, l0[k].0, l0[k].1),
                at(&s1, g1, l1[k].0, l1[k].1),
                at(&s1, g1, l1[k + 1].0, l1[k + 1].1),
                at(&s0, g0, l0[k + 1].0, l0[k + 1].1),
            ];
            let z = 0.25 * (l0[k].0 + l0[k + 1].0 + l1[k].0 + l1[k + 1].0);
            b.convex_face(col.paint, quad, axis(0.5 * (s0.x + s1.x), z));
        }
        // Forro oscuro del paso de rueda trasero, del canto rojo a la cara
        // interior de los neumáticos: se ve desde fuera sobre la rueda.
        if s0.arch && s1.arch {
            let inner = |st: &Station, g: f64| s.p(st.x, g * LINER_INNER, st.bottom);
            let quad = [
                at(&s0, g0, s0.bottom, 0.016),
                at(&s1, g1, s1.bottom, 0.016),
                inner(&s1, g1),
                inner(&s0, g0),
            ];
            let mid = [
                0.25 * quad.iter().map(|p| p[0]).sum::<f64>(),
                0.25 * quad.iter().map(|p| p[1]).sum::<f64>(),
                0.25 * quad.iter().map(|p| p[2]).sum::<f64>(),
            ];
            let centre = s.p(REAR_AXLE, mid[1] / s.0[1], 0.29);
            let beyond = [2.0 * mid[0] - centre[0], mid[1], 2.0 * mid[2] - centre[2]];
            b.convex_face(col.trim, quad, beyond);
        }
    }
    // Vuelta del canto delantero de cada costado hacia dentro.
    for sign in [-1.0, 1.0] {
        let st = list[0];
        let l = levels(&st);
        for k in 0..4 {
            let quad = [
                at(&st, sign, l[k].0, l[k].1),
                at(&st, sign, l[k + 1].0, l[k + 1].1),
                at(&st, sign, l[k + 1].0, l[k + 1].1 + 0.045),
                at(&st, sign, l[k].0, l[k].1 + 0.045),
            ];
            b.convex_face(col.paint, quad, s.p(st.x + 0.1, 0.0, l[k].0));
        }
    }

    // Capó oscuro: tapa con el frente redondeado sobre el piso del puesto,
    // costados que asoman sobre el hombro rojo y cubierta del contrapeso.
    let lid_at = |x: f64, y: f64, bottom: f64, top: f64| Station {
        x,
        y,
        nx: 0.0,
        ny: 1.0,
        bottom,
        top,
        arch: false,
    };
    let mut lid_stations: Vec<Station> = [
        (2.100, 0.940),
        (2.106, 0.965),
        (2.120, 0.985),
        (2.140, 0.996),
        (2.165, 1.000),
    ]
    .iter()
    .map(|&(x, z)| lid_at(x, LID_SIDE, 0.70, z))
    .collect();
    for st in &list {
        let top = smooth_max(1.0, st.top + 0.04);
        lid_stations.push(if st.x < ROUND_FROM - 1e-9 {
            lid_at(st.x, LID_SIDE, 0.70, top)
        } else {
            lid_at(
                st.x - st.nx * LID_INSET,
                (st.y - st.ny * LID_INSET).max(0.0),
                0.86,
                top,
            )
        });
    }
    for pair in lid_stations.windows(2) {
        let (a, c) = (pair[0], pair[1]);
        let quad = [
            s.p(a.x, a.y, a.top),
            s.p(c.x, c.y, c.top),
            s.p(c.x, -c.y, c.top),
            s.p(a.x, -a.y, a.top),
        ];
        let z = 0.5 * (a.top + c.top);
        b.convex_face(col.trim, quad, s.p(0.5 * (a.x + c.x), 0.0, z - 0.3));
    }
    for pair in around(&lid_stations).windows(2) {
        let ((a, ga), (c, gc)) = (pair[0], pair[1]);
        let quad = [
            s.p(a.x, ga * a.y, a.bottom),
            s.p(c.x, gc * c.y, c.bottom),
            s.p(c.x, gc * c.y, c.top),
            s.p(a.x, ga * a.y, a.top),
        ];
        let z = 0.25 * (a.bottom + c.bottom + a.top + c.top);
        b.convex_face(col.trim, quad, axis(0.5 * (a.x + c.x), z));
    }
    let front = lid_stations[0];
    b.convex_face(
        col.trim,
        [
            s.p(front.x, -front.y, front.bottom),
            s.p(front.x, front.y, front.bottom),
            s.p(front.x, front.y, front.top),
            s.p(front.x, -front.y, front.top),
        ],
        s.p(front.x + 0.2, 0.0, 0.82),
    );
    // Lomo de la cubierta trasera del contrapeso.
    extrude_xz_scaled(
        b,
        s,
        col.trim,
        &[
            (3.200, 1.085),
            (3.250, 1.170),
            (3.440, 1.185),
            (3.530, 1.085),
        ],
        [-0.400, 0.400],
    );

    // Cola: rejilla de tres lamas que siguen el contorno redondeado, pilotos
    // redondos a sus lados y enganche de remolque con su bulón (h10 = 0,621 m).
    let grille: Vec<Point3> = (-8..=8)
        .map(|k| {
            let a = (3.0 * f64::from(k)).to_radians();
            let (x, y) = rear_outline(a.abs());
            [x, y * a.signum(), 0.0]
        })
        .collect();
    for z in [[0.866, 0.898], [0.910, 0.942], [0.954, 0.986]] {
        sweep(b, s, col.trim, &grille, [0.0, 0.0, 1.0], z, &|_| {
            (-0.030, 0.0)
        });
    }
    for sign in [-1.0, 1.0] {
        let a = rear_angle(0.305);
        let (x, y) = rear_outline(a);
        let (nx, ny) = rear_normal(a);
        tube(
            b,
            col.taillamp,
            s.p(x - nx * 0.030, sign * (y - ny * 0.030), 0.926),
            s.p(x, sign * y, 0.926),
            0.036,
            16,
        );
    }
    block(
        b,
        s,
        col.trim,
        [3.645, LENGTH],
        [-0.055, 0.055],
        [0.578, 0.672],
    );
    let pin = s.p(3.674, 0.0, 0.0);
    b.cylinder_z(
        col.chrome,
        (pin[0], pin[1]),
        [0.558 * s.0[2], 0.692 * s.0[2]],
        0.012,
        12,
    );

    // Costados: placa oscura con la moldura clara encima, moldura del zócalo
    // y peldaño de entrada.
    for y in sides([0.5835, 0.5885]) {
        extrude_xz_scaled(
            b,
            s,
            col.trim,
            &[
                (2.235, 0.470),
                (2.235, 0.770),
                (2.900, 0.800),
                (2.900, 0.745),
            ],
            y,
        );
        block(b, s, col.chrome, [2.400, 2.900], y, [0.812, 0.828]);
    }
    for y in sides([0.555, 0.584]) {
        block(b, s, col.chrome, [2.215, 2.975], y, [0.315, 0.352]);
    }
    for y in sides([0.470, 0.585]) {
        block(b, s, col.chrome, [1.810, 2.205], y, [0.420, 0.440]);
    }

    // Bastidor bajo los costados, soporte del peldaño, bloque interior del
    // contrapeso entre las ruedas traseras y eje trasero de dirección.
    block(
        b,
        s,
        col.trim,
        [2.215, 2.985],
        [-0.565, 0.565],
        [0.130, SILL],
    );
    block(
        b,
        s,
        col.trim,
        [1.730, 2.215],
        [-0.565, 0.565],
        [0.130, 0.420],
    );
    // El bloque interior se recorta en planta para quedar dentro de la cola
    // redondeada.
    let core: Vec<Point3> = [
        (2.985, -LINER_INNER),
        (3.530, -LINER_INNER),
        (3.620, -0.200),
        (3.620, 0.200),
        (3.530, LINER_INNER),
        (2.985, LINER_INNER),
    ]
    .iter()
    .map(|&(x, y)| s.p(x, y, REAR_BOTTOM))
    .collect();
    b.prism(col.trim, &core, [0.0, 0.0, (0.980 - REAR_BOTTOM) * s.0[2]]);
    tube(
        b,
        col.trim,
        s.p(REAR_AXLE, -0.398, 0.290),
        s.p(REAR_AXLE, 0.398, 0.290),
        0.050,
        12,
    );
}

// ---------------------------------------------------------------------------
// Puesto del operador y parte delantera
// ---------------------------------------------------------------------------

fn operator_station(b: &mut Builder, s: Scale, col: ForkliftColors) {
    // Guardabarros delanteros: arco sobre cada rueda hasta el peldaño.
    let fender: Vec<(f64, f64)> = (0..=22)
        .map(|k| {
            let a = (135.0 - 5.0 * f64::from(k)).to_radians();
            (FRONT_AXLE + 0.336 * a.cos(), 0.292 + 0.336 * a.sin())
        })
        .collect();
    for y in sides([0.372, WIDTH * 0.5]) {
        sweep_xz(b, s, col.trim, &fender, y, 0.028);
    }

    // Puente delantero, bastidor bajo el tablero, piso y paredes del hueco de
    // los pies sobre el peldaño.
    tube(
        b,
        col.trim,
        s.p(FRONT_AXLE, -0.382, 0.292),
        s.p(FRONT_AXLE, 0.382, 0.292),
        0.070,
        14,
    );
    block(
        b,
        s,
        col.trim,
        [1.300, 1.730],
        [-0.375, 0.375],
        [0.200, 0.640],
    );
    block(
        b,
        s,
        col.trim,
        [1.730, 2.215],
        [-0.470, 0.470],
        [0.420, 0.700],
    );
    block(
        b,
        s,
        col.trim,
        [1.700, 2.120],
        [-0.500, 0.500],
        [0.645, 0.700],
    );
    for y in [[-0.200, -0.120], [-0.080, 0.000]] {
        extrude_xz_scaled(
            b,
            s,
            col.steel,
            &[
                (1.760, 0.700),
                (1.860, 0.700),
                (1.870, 0.720),
                (1.780, 0.760),
            ],
            y,
        );
    }

    // Tablero entre los pilares con su pantalla, columna de dirección y
    // volante perpendicular a ella.
    extrude_xz_scaled(
        b,
        s,
        col.trim,
        &[
            (1.420, 0.620),
            (1.420, 0.960),
            (1.460, 1.045),
            (1.560, 1.085),
            (1.680, 1.075),
            (1.760, 0.990),
            (1.760, 0.645),
        ],
        [-0.470, 0.470],
    );
    block(
        b,
        s,
        col.glass,
        [1.640, 1.700],
        [-0.200, -0.060],
        [1.060, 1.115],
    );
    tube(
        b,
        col.trim,
        s.p(1.700, 0.0, 1.055),
        s.p(1.935, 0.0, 1.395),
        0.032,
        12,
    );
    steering_wheel(b, s, col, [1.955, 0.0, 1.425], 0.150);

    // Asiento con suspensión, respaldo alto y apoyabrazos derecho con las dos
    // palancas de mando.
    block(
        b,
        s,
        col.trim,
        [2.330, 2.610],
        [-0.190, 0.190],
        [0.990, 1.075],
    );
    extrude_xz_scaled(
        b,
        s,
        col.trim,
        &[
            (2.270, 1.075),
            (2.270, 1.120),
            (2.310, 1.155),
            (2.620, 1.160),
            (2.665, 1.130),
            (2.665, 1.075),
        ],
        [-0.235, 0.235],
    );
    extrude_xz_scaled(
        b,
        s,
        col.trim,
        &[
            (2.605, 1.130),
            (2.700, 1.130),
            (2.765, 1.520),
            (2.670, 1.535),
        ],
        [-0.225, 0.225],
    );
    block(
        b,
        s,
        col.trim,
        [2.200, 2.600],
        [-0.355, -0.245],
        [1.235, 1.290],
    );
    block(
        b,
        s,
        col.trim,
        [2.480, 2.560],
        [-0.330, -0.270],
        [1.000, 1.235],
    );
    for x in [2.255, 2.305] {
        tube(
            b,
            col.chrome,
            s.p(x, -0.300, 1.290),
            s.p(x, -0.300, 1.345),
            0.011,
            8,
        );
    }
}

/// Volante: aro toroidal perpendicular a la columna (55° sobre la
/// horizontal), dos radios y maza.
fn steering_wheel(b: &mut Builder, s: Scale, col: ForkliftColors, centre: Point3, radius: f64) {
    let tilt = (-55.0f64).to_radians();
    let (st, ct) = tilt.sin_cos();
    let u = [st, 0.0, ct];
    let v = [0.0, 1.0, 0.0];
    let n = [ct, 0.0, -st];
    let (major, minor, r_tube) = (16usize, 8usize, 0.014);
    let c = s.p(centre[0], centre[1], centre[2]);
    let rings: Vec<Vec<Point3>> = (0..major)
        .map(|i| {
            let (sa, ca) = (TAU * i as f64 / major as f64).sin_cos();
            let radial = [
                ca * u[0] + sa * v[0],
                ca * u[1] + sa * v[1],
                ca * u[2] + sa * v[2],
            ];
            let rc = [
                c[0] + radius * radial[0],
                c[1] + radius * radial[1],
                c[2] + radius * radial[2],
            ];
            (0..minor)
                .map(|k| {
                    let (sp, cp) = (TAU * k as f64 / minor as f64).sin_cos();
                    [
                        rc[0] + r_tube * (cp * radial[0] + sp * n[0]),
                        rc[1] + r_tube * (cp * radial[1] + sp * n[1]),
                        rc[2] + r_tube * (cp * radial[2] + sp * n[2]),
                    ]
                })
                .collect()
        })
        .collect();
    // De cada anillo al siguiente: la banda del toro mira hacia fuera.
    for i in 0..major {
        b.band(col.trim, &rings[i], &rings[(i + 1) % major]);
    }
    for sign in [-1.0, 1.0] {
        let end = [c[0], c[1] + sign * (radius - 0.008), c[2]];
        tube(b, col.trim, c, end, 0.012, 8);
    }
    tube(
        b,
        col.trim,
        [c[0] - 0.018 * n[0], c[1], c[2] - 0.018 * n[2]],
        [c[0] + 0.018 * n[0], c[1], c[2] + 0.018 * n[2]],
        0.042,
        12,
    );
}

/// Neumático superelástico de hombros redondeados sobre llanta de acero con
/// su disco, la maza y `bolts` tuercas.
fn superelastic_wheel(b: &mut Builder, wheel: Wheel, col: ForkliftColors, bolts: usize) {
    let r = wheel.radius;
    let (y0, y1) = (wheel.left, wheel.right);
    let outer_left = y1.abs() >= y0.abs();
    let (y_out, y_in) = if outer_left { (y1, y0) } else { (y0, y1) };
    let inward = if outer_left { -1.0 } else { 1.0 };
    let width = (y1 - y0).abs();
    let ch = (width * 0.09).min(0.018);
    let (r_sh, r_rim) = (r * 0.965, r * 0.54);
    let sides = 24usize;
    let circle = |radius: f64, y: f64| -> Vec<Point3> {
        (0..sides)
            .map(|i| {
                let a = TAU * (i as f64) / (sides as f64);
                [wheel.x + radius * a.cos(), y, r + radius * a.sin()]
            })
            .collect()
    };

    let c_out_rim = circle(r_rim, y_out + inward * 0.014);
    let c_out_sh = circle(r_sh, y_out);
    let c_out_tr = circle(r, y_out + inward * ch);
    let c_in_tr = circle(r, y_in - inward * ch);
    let c_in_sh = circle(r_sh, y_in);
    let c_in_rim = circle(r_rim, y_in);
    let rings = if outer_left {
        [c_out_rim, c_out_sh, c_out_tr, c_in_tr, c_in_sh, c_in_rim]
    } else {
        [c_in_rim, c_in_sh, c_in_tr, c_out_tr, c_out_sh, c_out_rim]
    };
    for pair in rings.windows(2) {
        b.band(col.trim, &pair[0], &pair[1]);
    }
    // Cara interior de la llanta, vuelta hacia el centro del vehículo.
    b.cap(col.trim, &circle(r_rim, y_in), !outer_left);

    let (r_dish, r_hub) = (r * 0.38, r * 0.19);
    let y_rim = y_out + inward * 0.014;
    let y_dish = y_out + inward * 0.032;
    let y_hub = y_out + inward * 0.008;
    let d0 = circle(r_rim, y_rim);
    let d1 = circle(r_dish, y_dish);
    let d2 = circle(r_hub, y_dish);
    let d3 = circle(r_hub * 0.88, y_hub);
    let inside = [wheel.x, y_in, r];
    for (ra, rb, rgb) in [
        (&d0, &d1, col.rim),
        (&d1, &d2, col.trim),
        (&d2, &d3, col.trim),
    ] {
        for i in 0..sides {
            let j = (i + 1) % sides;
            b.convex_face(rgb, [ra[i], ra[j], rb[j], rb[i]], inside);
        }
    }
    let mut cap = d3;
    if super::facing(&cap, inside) < 0.0 {
        cap.reverse();
    }
    b.polygon(col.rim, &cap, 31);

    for k in 0..bolts {
        let a = TAU * (k as f64) / (bolts as f64);
        let (bx, bz) = (wheel.x + r * 0.285 * a.cos(), r + r * 0.285 * a.sin());
        tube(
            b,
            col.chrome,
            [bx, y_dish, bz],
            [bx, y_dish - inward * 0.014, bz],
            r * 0.034,
            8,
        );
    }
}
