//! Generador del modelo 3D del minicargador sobre neumáticos Bobcat S650
//! (folleto B-1963) para Steerline en Open CAD Studio.
//!
//! Sigue la vista lateral a escala del folleto (cotas B, E, F, G y N):
//! - cucharón estándar oscuro de N = 1,880 m con el filo en x = 0: piso,
//!   talón, respaldo, visera y mejillas, sobre el acople Bob-Tach y sus dos
//!   cilindros de volteo;
//! - brazos blancos de elevación vertical: bajan del pivote alto de las
//!   torres traseras (1,84 m) por el costado de la cabina y caen frente a
//!   ella hasta el acople, con su franja naranja, sus cilindros de elevación
//!   y un tubo transversal detrás de la cabina;
//! - cabina ROPS/FOPS gris oscura hasta B = 2,065 m, con puerta frontal de
//!   vidrio, rejillas laterales de malla, ventana trasera, lucarna en el
//!   techo y focos en las esquinas delanteras;
//! - compartimento trasero blanco con portalón naranja, placa oscura,
//!   pilotos en las esquinas altas y parachoques;
//! - cuatro neumáticos 12 × 16,5 redondos sobre llantas naranja de 8 tuercas,
//!   con los ejes donde los pone la cota O (1,310 y 2,460 m del filo).

use std::f64::consts::TAU;

use super::{
    geom::{cap_outward, centre_of},
    spec::Spec,
    Builder, Ctx, Hub, Point3, Wheel, WheelPaints,
};

#[derive(Clone, Copy)]
struct Paints {
    /// Blanco Bobcat: brazos, torres, panel frontal y compartimento trasero.
    white: [u8; 3],
    /// Naranja Bobcat suavizado: portalón, llantas y franjas.
    orange: [u8; 3],
    /// Gris oscuro: cabina, chasis, neumáticos y parachoques.
    dark: [u8; 3],
    /// Gris acero: cucharón, acople, peldaños y rejilla del motor.
    steel: [u8; 3],
    glass: [u8; 3],
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

impl Default for Paints {
    fn default() -> Self {
        Self {
            white: [238, 239, 240],
            orange: [228, 124, 76],
            dark: [58, 62, 68],
            steel: [80, 85, 92],
            glass: [172, 192, 206],
            chrome: [214, 218, 222],
            headlamp: [236, 240, 244],
            taillamp: [196, 70, 64],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let base = Paints::default();
    let paints = spec.map_or(base, |s| Paints {
        white: s.colors.paint,
        orange: s.colors.livery.unwrap_or(base.orange),
        dark: s.colors.trim,
        steel: base.steel,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
    });

    bind_plan_split_at_bucket(b, c, paints.white, paints.steel);
    let frame = Frame::of(c);
    build_bucket(b, &frame, paints);
    build_loader_frame(b, &frame, paints);
    build_lift_arms(b, &frame, paints);
    build_cab(b, &frame, paints);
    build_rear(b, &frame, paints);
    for &wheel in &c.wheels {
        build_wheel(b, wheel, paints);
    }

    (
        Hub::Plain(0),
        WheelPaints {
            tyre: paints.dark,
            rim: paints.orange,
        },
    )
}

/// Las medidas de la ficha (G = 3,474, N = 1,880 y B = 2,065 m) llevadas a
/// las de la unidad.
struct Frame {
    l: f64,
    w: f64,
    h: f64,
}

impl Frame {
    fn of(c: &Ctx) -> Self {
        Self {
            l: c.l / 3.474,
            w: c.w / 1.880,
            h: c.h / 2.065,
        }
    }

    fn x(&self, x: f64) -> f64 {
        x * self.l
    }

    fn y(&self, y: f64) -> f64 {
        y * self.w
    }

    fn z(&self, z: f64) -> f64 {
        z * self.h
    }

    fn p(&self, x: f64, y: f64, z: f64) -> Point3 {
        [self.x(x), self.y(y), self.z(z)]
    }

    /// Caja entre los intervalos dados (en las medidas de la ficha).
    fn cuboid(&self, b: &mut Builder, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
        b.cuboid(
            rgb,
            [self.x(x[0]), self.x(x[1])],
            [self.y(y[0].min(y[1])), self.y(y[0].max(y[1]))],
            [self.z(z[0]), self.z(z[1])],
        );
    }

    /// Prisma de perfil `xz` convexo entre las ordenadas `y`.
    fn extrude_xz_scaled(&self, b: &mut Builder, rgb: [u8; 3], xz: &[(f64, f64)], y: [f64; 2]) {
        let (y0, y1) = (self.y(y[0].min(y[1])), self.y(y[0].max(y[1])));
        let ring: Vec<Point3> = xz
            .iter()
            .map(|&(x, z)| [self.x(x), y0, self.z(z)])
            .collect();
        b.prism(rgb, &ring, [0.0, y1 - y0, 0.0]);
    }

    /// Los dos costados: `y` es el intervalo del lado izquierdo (y > 0).
    fn sides(y: [f64; 2]) -> [[f64; 2]; 2] {
        [y, [-y[1], -y[0]]]
    }
}

/// Puntos del contorno en planta, sobre los que el modelo deja un vértice
/// (la planta y el 3D coinciden).
fn bind_plan_split_at_bucket(b: &mut Builder, c: &Ctx, paint: [u8; 3], steel: [u8; 3]) {
    let bucket_cut = 0.785 * (c.l / 3.474);
    let m_paint = b.mesh(paint);
    let m_steel = b.mesh(steel);
    for outline in &c.bodies {
        for &(x, y) in &outline.points {
            if x <= bucket_cut {
                b.vertex(m_steel, [x, y, 0.18 * (c.h / 2.065)]);
            } else {
                b.vertex(m_paint, [x, y, 0.85 * (c.h / 2.065)]);
            }
        }
    }
}

/// Sólido de anillos de cuatro puntos unidos en orden (una viga o una
/// plancha barrida): cada cara mira hacia fuera de su tramo y dos tapas
/// cierran los extremos.
fn loft_quads(b: &mut Builder, rgb: [u8; 3], rings: &[[Point3; 4]]) {
    for pair in rings.windows(2) {
        let inside = centre_of(&[pair[0], pair[1]].concat());
        for i in 0..4 {
            let j = (i + 1) % 4;
            b.convex_face(
                rgb,
                [pair[0][i], pair[0][j], pair[1][j], pair[1][i]],
                inside,
            );
        }
    }
    let n = rings.len();
    b.convex_face(rgb, rings[0], centre_of(&rings[1]));
    b.convex_face(rgb, rings[n - 1], centre_of(&rings[n - 2]));
}

/// Anillos de una sección rectangular de alto `depth[k]` barrida por el
/// recorrido `path` del plano xz, entre las ordenadas `y`: en cada punto, la
/// sección es perpendicular a la bisectriz del recorrido (inglete en los
/// codos, de espesor constante).
fn swept_rings(path: &[(f64, f64)], depth: &[f64], y: [f64; 2]) -> Vec<[Point3; 4]> {
    let unit = |dx: f64, dz: f64| {
        let l = dx.hypot(dz);
        (dx / l, dz / l)
    };
    let n = path.len();
    (0..n)
        .map(|k| {
            let (px, pz) = path[k];
            let ahead = |i: usize| unit(path[i + 1].0 - path[i].0, path[i + 1].1 - path[i].1);
            let before = ahead(k.saturating_sub(1).min(n - 2));
            let after = ahead(k.min(n - 2));
            let t = unit(before.0 + after.0, before.1 + after.1);
            let (nx, nz) = (-t.1, t.0);
            let miter = (nx * -before.1 + nz * before.0).max(0.5);
            let half = depth[k] * 0.5 / miter;
            let low = (px - nx * half, pz - nz * half);
            let high = (px + nx * half, pz + nz * half);
            [
                [low.0, y[0], low.1],
                [low.0, y[1], low.1],
                [high.0, y[1], high.1],
                [high.0, y[0], high.1],
            ]
        })
        .collect()
}

/// Tubo de `sides` lados entre `a` y `end`, con sus tapas.
fn tube_between(b: &mut Builder, rgb: [u8; 3], a: Point3, end: Point3, radius: f64, sides: u32) {
    let d = [end[0] - a[0], end[1] - a[1], end[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-9 {
        return;
    }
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
    let ring_a: Vec<Point3> = (0..sides)
        .map(|i| {
            let (s, c) = (TAU * f64::from(i) / f64::from(sides)).sin_cos();
            std::array::from_fn(|k| a[k] + radius * (c * u[k] + s * v[k]))
        })
        .collect();
    let ring_b: Vec<Point3> = ring_a
        .iter()
        .map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])
        .collect();
    b.band(rgb, &ring_a, &ring_b);
    cap_outward(b, rgb, &ring_a, end);
    cap_outward(b, rgb, &ring_b, a);
}

/// Cilindro hidráulico: camisa de `a` a una fracción del largo y vástago
/// hasta `end`.
fn hydraulic_cylinder(
    b: &mut Builder,
    barrel: [u8; 3],
    rod: [u8; 3],
    a: Point3,
    end: Point3,
    fraction: f64,
    radii: (f64, f64),
) {
    let mid = std::array::from_fn(|k| a[k] + (end[k] - a[k]) * fraction);
    tube_between(b, barrel, a, mid, radii.0, 10);
    tube_between(b, rod, mid, end, radii.1, 8);
}

/// Cucharón estándar (x = 0 .. 0,735 m, ancho N): mejillas trapeciales,
/// piso con talón y respaldo de plancha, visera superior y cuchilla.
fn build_bucket(b: &mut Builder, f: &Frame, col: Paints) {
    let cheek = [
        (0.000, 0.000),
        (0.640, 0.000),
        (0.700, 0.050),
        (0.735, 0.120),
        (0.735, 0.530),
        (0.580, 0.555),
        (0.012, 0.045),
    ];
    for side in Frame::sides([0.926, 0.940]) {
        f.extrude_xz_scaled(b, col.steel, &cheek, side);
    }
    // Piso, talón y respaldo: plancha de 18 mm por dentro del perfil.
    let outer = [
        (0.010, 0.000),
        (0.640, 0.000),
        (0.700, 0.050),
        (0.735, 0.120),
        (0.735, 0.530),
    ];
    // La línea media de la plancha queda 9 mm hacia dentro del perfil, a la
    // izquierda del recorrido (sobre el piso y delante del respaldo).
    let rings = swept_rings(&outer, &[0.018; 5], [-0.926, 0.926]);
    let rings: Vec<[Point3; 4]> = rings
        .iter()
        .map(|ring| {
            let (low, high) = (ring[0], ring[3]);
            let shift = [(high[0] - low[0]) * 0.5, (high[2] - low[2]) * 0.5];
            ring.map(|p| f.p(p[0] + shift[0], p[1], p[2] + shift[1]))
        })
        .collect();
    loft_quads(b, col.steel, &rings);
    // Visera superior sobre el respaldo.
    let lip = [
        (0.585, 0.536),
        (0.735, 0.514),
        (0.735, 0.542),
        (0.585, 0.556),
    ];
    f.extrude_xz_scaled(b, col.steel, &lip, [-0.926, 0.926]);
    // Cuchilla empernada en el filo.
    let edge = [
        (0.000, 0.000),
        (0.150, 0.000),
        (0.150, 0.030),
        (0.000, 0.020),
    ];
    f.extrude_xz_scaled(b, col.steel, &edge, [-0.926, 0.926]);
}

/// Acople Bob-Tach, cilindros de volteo, panel frontal, chasis inferior y
/// largueros sobre las ruedas.
fn build_loader_frame(b: &mut Builder, f: &Frame, col: Paints) {
    // Placa del acople tras el respaldo del cucharón.
    f.cuboid(
        b,
        col.steel,
        [0.735, 0.800],
        [-0.480, 0.480],
        [0.100, 0.600],
    );
    // Panel frontal blanco bajo la puerta de la cabina.
    f.cuboid(
        b,
        col.white,
        [0.960, 1.190],
        [-0.465, 0.465],
        [0.600, 0.960],
    );
    // Peldaño oscuro sobre el acople.
    f.cuboid(b, col.dark, [0.880, 0.960], [-0.320, 0.320], [0.560, 0.600]);
    // Cilindros de volteo: de lo alto del panel frontal al acople.
    for y in [0.300, -0.300] {
        hydraulic_cylinder(
            b,
            col.dark,
            col.chrome,
            f.p(1.000, y, 0.985),
            f.p(0.790, y, 0.560),
            0.55,
            (0.045, 0.026),
        );
    }
    // Chasis inferior (cárteres de cadenas) entre los neumáticos.
    let tub = [
        (1.100, 0.207),
        (2.900, 0.207),
        (2.960, 0.300),
        (2.960, 0.600),
        (0.960, 0.600),
        (0.960, 0.360),
    ];
    f.extrude_xz_scaled(b, col.dark, &tub, [-0.575, 0.575]);
    // Largueros blancos sobre las ruedas, bajo la cabina y los brazos.
    for side in Frame::sides([0.465, 0.600]) {
        f.cuboid(b, col.white, [0.960, 2.660], side, [0.840, 0.960]);
    }
    // Manguetas de los ejes fijos, del chasis a cada rueda.
    for x in [1.310, 2.460] {
        for (from, to) in [(0.560, 0.640), (-0.560, -0.640)] {
            tube_between(
                b,
                col.dark,
                f.p(x, from, 0.414),
                f.p(x, to, 0.414),
                0.070,
                10,
            );
        }
    }
}

/// Brazos de elevación vertical, sus cilindros y los tubos transversales.
fn build_lift_arms(b: &mut Builder, f: &Frame, col: Paints) {
    // Línea media del brazo, del pivote bajo del acople al pivote alto de la
    // torre, con el alto de su sección (vista lateral a escala del folleto).
    let path = [
        (0.840, 0.300),
        (0.862, 0.640),
        (0.892, 0.860),
        (0.950, 0.975),
        (1.060, 1.050),
        (1.300, 1.130),
        (2.250, 1.430),
        (2.520, 1.560),
        (2.780, 1.720),
        (2.980, 1.815),
        (3.080, 1.840),
    ];
    let depth = [
        0.150, 0.160, 0.170, 0.190, 0.200, 0.200, 0.210, 0.210, 0.200, 0.190, 0.170,
    ];
    let scaled: Vec<(f64, f64)> = path.iter().map(|&(x, z)| (f.x(x), f.z(z))).collect();
    let deep: Vec<f64> = depth.iter().map(|&d| f.z(d)).collect();
    let centre_z = |x: f64| {
        let k = path
            .iter()
            .position(|p| p.0 >= x)
            .unwrap_or(path.len() - 1)
            .max(1);
        let (a, e) = (path[k - 1], path[k]);
        a.1 + (e.1 - a.1) * (x - a.0) / (e.0 - a.0)
    };
    for (side, sign) in Frame::sides([0.500, 0.620]).into_iter().zip([1.0, -1.0]) {
        let rings = swept_rings(&scaled, &deep, [f.y(side[0]), f.y(side[1])]);
        loft_quads(b, col.white, &rings);
        // Franja naranja en la cara exterior, bajo el canto superior.
        let stripe: Vec<(f64, f64)> = [1.400, 2.050]
            .iter()
            .flat_map(|&x| [(x, centre_z(x) + 0.030), (x, centre_z(x) + 0.072)])
            .collect();
        let stripe = [stripe[0], stripe[2], stripe[3], stripe[1]];
        let y_out = if sign > 0.0 { side[1] } else { side[0] };
        f.extrude_xz_scaled(b, col.orange, &stripe, [y_out, y_out + sign * 0.006]);
        // Cilindro de elevación: de la base de la torre al brazo.
        let y = 0.560 * sign;
        hydraulic_cylinder(
            b,
            col.dark,
            col.chrome,
            f.p(2.800, y, 0.900),
            f.p(2.200, y, centre_z(2.200) - 0.060),
            0.60,
            (0.050, 0.030),
        );
        // Pasadores de los pivotes delantero y trasero.
        for (x, z, reach) in [(0.840, 0.300, 0.640), (3.065, 1.835, 0.720)] {
            tube_between(
                b,
                col.chrome,
                f.p(x, 0.480 * sign, z),
                f.p(x, reach * sign, z),
                0.030,
                10,
            );
        }
    }
    // Tubo transversal entre los brazos, detrás de la cabina.
    tube_between(
        b,
        col.white,
        f.p(2.900, -0.500, 1.760),
        f.p(2.900, 0.500, 1.760),
        0.065,
        12,
    );
}

/// Cabina ROPS/FOPS: marco gris oscuro, puerta frontal de vidrio, rejillas
/// laterales de malla, ventana trasera, lucarna, focos y asiento.
fn build_cab(b: &mut Builder, f: &Frame, col: Paints) {
    let (front, rear, half) = (1.190, 2.260, 0.465);
    let (base, rail, roof) = (0.960, 1.940, 1.985);
    // Techo, con la lucarna entre sus largueros.
    f.cuboid(b, col.dark, [front, 1.380], [-half, half], [roof, 2.065]);
    f.cuboid(b, col.dark, [1.860, rear], [-half, half], [roof, 2.065]);
    for side in Frame::sides([0.300, half]) {
        f.cuboid(b, col.dark, [1.380, 1.860], side, [roof, 2.065]);
    }
    f.cuboid(
        b,
        col.glass,
        [1.380, 1.860],
        [-0.300, 0.300],
        [2.020, 2.035],
    );
    for y in [-0.150, 0.000, 0.150] {
        f.cuboid(
            b,
            col.dark,
            [1.380, 1.860],
            [y - 0.012, y + 0.012],
            [2.035, 2.058],
        );
    }
    for side in Frame::sides([0.395, half]) {
        // Pilares, zócalo y larguero alto de cada costado.
        f.cuboid(b, col.dark, [front, 1.270], side, [base, roof]);
        f.cuboid(b, col.dark, [2.180, rear], side, [base, roof]);
        f.cuboid(b, col.dark, [1.270, 2.180], side, [base, 1.080]);
        f.cuboid(b, col.dark, [1.270, 2.180], side, [rail, roof]);
    }
    for (side, sign) in Frame::sides([0.420, 0.428]).into_iter().zip([1.0, -1.0]) {
        // Rejilla de malla: fondo claro y barras oscuras, hundidas en el marco.
        f.cuboid(b, col.glass, [1.270, 2.180], side, [1.080, rail]);
        let bars = [0.436 * sign, 0.448 * sign];
        for i in 1..10 {
            let x = 1.270 + 0.910 * f64::from(i) / 10.0;
            f.cuboid(b, col.dark, [x - 0.007, x + 0.007], bars, [1.080, rail]);
        }
        for j in 1..9 {
            let z = 1.080 + 0.860 * f64::from(j) / 9.0;
            f.cuboid(b, col.dark, [1.270, 2.180], bars, [z - 0.007, z + 0.007]);
        }
        // Focos de trabajo en las esquinas delanteras del techo.
        let lamp = [0.310 * sign, 0.430 * sign];
        f.cuboid(b, col.dark, [1.150, 1.215], lamp, [1.900, 2.020]);
        f.cuboid(
            b,
            col.headlamp,
            [1.144, 1.150],
            [0.325 * sign, 0.415 * sign],
            [1.915, 2.005],
        );
    }
    // Puerta frontal: vidrio en su marco.
    f.cuboid(b, col.glass, [1.200, 1.210], [-0.370, 0.370], [1.000, rail]);
    f.cuboid(b, col.dark, [front, 1.215], [-0.395, 0.395], [rail, roof]);
    f.cuboid(b, col.dark, [front, 1.215], [-0.395, 0.395], [base, 1.000]);
    for side in Frame::sides([0.370, 0.395]) {
        f.cuboid(b, col.dark, [front, 1.215], side, [1.000, rail]);
    }
    // Pared trasera con su ventana.
    f.cuboid(b, col.dark, [2.240, rear], [-0.395, 0.395], [base, 1.420]);
    f.cuboid(b, col.dark, [2.240, rear], [-0.395, 0.395], [rail, roof]);
    for side in Frame::sides([0.360, 0.395]) {
        f.cuboid(b, col.dark, [2.240, rear], side, [1.420, rail]);
    }
    f.cuboid(b, col.glass, [2.244, 2.252], [-0.360, 0.360], [1.420, rail]);
    // Piso, asiento, respaldo y palancas de traslación.
    f.cuboid(b, col.dark, [front, rear], [-0.395, 0.395], [0.940, base]);
    f.cuboid(b, col.dark, [1.780, 2.150], [-0.240, 0.240], [0.980, 1.140]);
    let back = [
        (2.060, 1.140),
        (2.170, 1.140),
        (2.220, 1.620),
        (2.120, 1.620),
    ];
    f.extrude_xz_scaled(b, col.dark, &back, [-0.230, 0.230]);
    for y in [0.200, -0.200] {
        tube_between(
            b,
            col.steel,
            f.p(1.660, y, 1.000),
            f.p(1.620, y, 1.300),
            0.014,
            8,
        );
    }
}

/// Torres traseras, compartimento del motor, portalón naranja, pilotos y
/// parachoques.
fn build_rear(b: &mut Builder, f: &Frame, col: Paints) {
    // Torres blancas que llevan el pivote alto de los brazos.
    let tower = [
        (2.640, 0.860),
        (3.300, 0.860),
        (3.300, 1.340),
        (3.190, 1.860),
        (2.990, 1.930),
        (2.640, 1.120),
    ];
    for side in Frame::sides([0.560, 0.700]) {
        f.extrude_xz_scaled(b, col.white, &tower, side);
    }
    // Capó del motor entre las torres y caja trasera a todo el ancho.
    f.cuboid(
        b,
        col.white,
        [2.260, 2.880],
        [-0.550, 0.550],
        [0.600, 1.340],
    );
    f.cuboid(
        b,
        col.white,
        [2.880, 3.360],
        [-0.760, 0.760],
        [0.520, 1.340],
    );
    // Franja naranja de la placa del modelo en el costado de la caja.
    let badge = [
        (2.960, 0.980),
        (3.300, 0.980),
        (3.300, 1.220),
        (3.020, 1.220),
    ];
    for (side, sign) in [(0.760, 1.0), (-0.760, -1.0)] {
        f.extrude_xz_scaled(b, col.orange, &badge, [side, side + sign * 0.006]);
    }
    // Rejilla del radiador sobre el capó y escape.
    f.cuboid(
        b,
        col.steel,
        [2.420, 3.280],
        [-0.440, 0.440],
        [1.340, 1.360],
    );
    for k in 0..6 {
        let x = 2.470 + f64::from(k) * 0.135;
        f.cuboid(b, col.dark, [x, x + 0.070], [-0.400, 0.400], [1.360, 1.372]);
    }
    tube_between(
        b,
        col.dark,
        f.p(2.960, -0.300, 1.372),
        f.p(2.980, -0.300, 1.560),
        0.035,
        10,
    );
    // Bastidor trasero bajo la caja, con el ángulo de salida.
    let lower = [
        (2.885, 0.300),
        (3.050, 0.300),
        (3.300, 0.440),
        (3.300, 0.520),
        (2.885, 0.520),
    ];
    f.extrude_xz_scaled(b, col.dark, &lower, [-0.740, 0.740]);
    f.cuboid(b, col.dark, [3.300, 3.474], [-0.760, 0.760], [0.440, 0.520]);
    // Portalón naranja de esquinas achaflanadas, placa oscura y pilotos.
    let door: Vec<Point3> = [
        (3.360, -0.720),
        (3.430, -0.720),
        (3.465, -0.680),
        (3.465, 0.680),
        (3.430, 0.720),
        (3.360, 0.720),
    ]
    .iter()
    .map(|&(x, y)| f.p(x, y, 0.520))
    .collect();
    b.prism(col.orange, &door, [0.0, 0.0, f.z(1.320) - f.z(0.520)]);
    f.cuboid(b, col.dark, [3.465, 3.474], [-0.400, 0.400], [0.620, 0.860]);
    for sign in [1.0, -1.0] {
        f.cuboid(
            b,
            col.taillamp,
            [3.465, 3.474],
            [0.560 * sign, 0.640 * sign],
            [1.120, 1.260],
        );
        f.cuboid(
            b,
            col.headlamp,
            [3.465, 3.474],
            [0.500 * sign, 0.560 * sign],
            [1.120, 1.260],
        );
    }
}

/// Neumático 12 × 16,5 redondo (banda y flancos planos, con su canto vivo
/// en el radio exterior) sobre llanta naranja de plato hundido y 8 tuercas.
fn build_wheel(b: &mut Builder, wheel: Wheel, col: Paints) {
    let r = wheel.radius;
    let outer_left = wheel.right.abs() >= wheel.left.abs();
    let (y_out, y_in) = if outer_left {
        (wheel.right, wheel.left)
    } else {
        (wheel.left, wheel.right)
    };
    let inward = if outer_left { -1.0 } else { 1.0 };
    let sides = 32usize;
    let circle = |radius: f64, y: f64| -> Vec<Point3> {
        (0..sides)
            .map(|i| {
                let a = TAU * i as f64 / sides as f64;
                [wheel.x + radius * a.cos(), y, r + radius * a.sin()]
            })
            .collect()
    };
    let axis = [wheel.x, (y_out + y_in) * 0.5, r];
    // Desde muy adentro, las caras de la cara exterior miran hacia fuera.
    let deep_in = [wheel.x, y_out + inward * 2.0, r];
    let deep_out = [wheel.x, y_in - inward * 2.0, r];
    let ring_faces = |b: &mut Builder, rgb: [u8; 3], a: &[Point3], e: &[Point3], inside: Point3| {
        for i in 0..sides {
            let j = (i + 1) % sides;
            b.convex_face(rgb, [a[i], a[j], e[j], e[i]], inside);
        }
    };
    // Banda de rodadura y flanco interior.
    let tread_out = circle(r, y_out);
    let tread_in = circle(r, y_in);
    ring_faces(b, col.dark, &tread_out, &tread_in, axis);
    cap_outward(b, col.dark, &tread_in, deep_out);
    // Flanco exterior hasta la pestaña de la llanta.
    let r_flange = r * 0.62;
    let flange = circle(r_flange, y_out);
    ring_faces(b, col.dark, &tread_out, &flange, deep_in);
    // Llanta: pestaña, plato hundido y cubo.
    let lip = circle(r * 0.56, y_out + inward * 0.014);
    let dish = circle(r * 0.36, y_out + inward * 0.050);
    let hub = circle(r * 0.17, y_out + inward * 0.034);
    ring_faces(b, col.orange, &flange, &lip, deep_in);
    ring_faces(b, col.orange, &lip, &dish, deep_in);
    ring_faces(b, col.orange, &dish, &hub, deep_in);
    cap_outward(b, col.dark, &hub, deep_in);
    // Ocho tuercas sobre el plato.
    for k in 0..8 {
        let a = TAU * (f64::from(k) + 0.5) / 8.0;
        let (x, z) = (wheel.x + r * 0.27 * a.cos(), r + r * 0.27 * a.sin());
        let y_plate = y_out + inward * 0.042;
        tube_between(
            b,
            col.chrome,
            [x, y_plate, z],
            [x, y_plate - inward * 0.014, z],
            r * 0.028,
            8,
        );
    }
}
