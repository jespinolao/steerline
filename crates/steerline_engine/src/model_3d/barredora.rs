//! Generador del modelo 3D de la barredora compacta Schmidt Swingo 200+ con
//! el sistema de 2 cepillos (`ficha-barredora-schmidt-swingo-200`).
//!
//! Sigue la vista lateral del folleto de Aebi Schmidt (126_PFS_swingo-200,
//! p. 5). `x` corre desde el frente de los cepillos hacia atrás, `y` hacia la
//! izquierda y `z` hacia arriba:
//! - Cabina de 0,52 a 1,885 m sobre la rueda delantera: marco gris oscuro;
//!   parabrisas y vidrio inferior hasta el piso, separados por el travesaño
//!   del tablero; puerta con vidrio superior e inferior; ventanilla trasera
//!   alta; vidrios hundidos con su escalón; tres faros en cada esquina,
//!   espejos en brazos y techo con visera y focos de trabajo.
//! - Tolva blanca de 1,885 a 4,36 m con las dos juntas inclinadas de cada
//!   costado, escotilla redonda, esquinas traseras redondeadas, rejilla y
//!   columnas de pilotos atrás; tapa de aluminio que sube hacia la cola hasta
//!   su punta, a 4,58 m.
//! - Bajos gris antracita con pasos de rueda y forros oscuros, franja oscura
//!   bajo la tolva y parachoques trasero.
//! - Dos cepillos de 0,850 m recogidos al frente, el derecho adelantado y el
//!   izquierdo 0,30 m más atrás, con cerdas azules, plato oscuro y motor;
//!   boca de aspiración entre las ruedas delanteras.
//! - Ruedas 225/70 R15 con llanta de acero plateada.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{facing, geom::bind_plan_at, spec::Spec, Builder, Ctx, Hub, Point3, WheelPaints};

#[derive(Clone, Copy)]
struct Colors {
    /// Tolva blanca.
    body: [u8; 3],
    /// Bajos gris antracita.
    lower: [u8; 3],
    /// Marco de la cabina, techo, franja, parachoques, forros y neumáticos.
    trim: [u8; 3],
    glass: [u8; 3],
    /// Tapa de aluminio de la tolva y llantas.
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
    amber: [u8; 3],
    /// Cerdas de los cepillos.
    bristle: [u8; 3],
    /// Motores de los cepillos y boca de aspiración.
    steel: [u8; 3],
}

/// Tolva blanca, bajos y cabina gris antracita, como en la ficha.
const DEFAULT_COLORS: Colors = Colors {
    body: [236, 238, 237],
    lower: [104, 109, 116],
    trim: [70, 74, 80],
    glass: [172, 194, 210],
    chrome: [206, 210, 214],
    headlamp: [240, 244, 248],
    taillamp: [204, 60, 60],
    amber: [236, 170, 70],
    bristle: [104, 146, 198],
    steel: [138, 144, 152],
};

/// Cabina: frente, fondo y medio ancho.
const CAB_FRONT: f64 = 0.52;
const CAB_REAR: f64 = 1.885;
const CAB_HALF: f64 = 0.62;
/// Chaflán de las esquinas delanteras: termina en `CAB_CORNER_X` en el
/// costado y en `CAB_CORNER_Y` en el frente.
const CAB_CORNER_X: f64 = 0.58;
const CAB_CORNER_Y: f64 = 0.56;
/// Borde inferior de la cabina delante del paso de rueda, borde alto de
/// los vidrios y alto del marco, bajo el techo delgado.
const CAB_FLOOR: f64 = 0.55;
const GLASS_TOP: f64 = 1.87;
const CAB_TOP: f64 = 1.91;
/// Medio ancho del vano de los forros de los pasos de rueda.
const LINER_Y: f64 = 0.40;
/// Radio de los pasos de rueda.
const ARCH: f64 = 0.47;
/// El vidrio queda así de hundido bajo el marco.
const GLASS_DEPTH: f64 = 0.02;
/// Puerta (vidrios) y ventanilla trasera de los costados, en x.
const DOOR: [f64; 2] = [0.64, 1.40];
const REAR_WINDOW: [f64; 2] = [1.53, 1.83];
/// Medio ancho de los vidrios del frente.
const WINDSCREEN_HALF: f64 = 0.48;

/// Tolva: frente, fondo, medio ancho, radio de las esquinas traseras y
/// altos del fondo, del hombro y de la tapa.
const HOPPER_FRONT: f64 = CAB_REAR;
const HOPPER_REAR: f64 = 4.36;
const HOPPER_HALF: f64 = 0.645;
const HOPPER_CORNER: f64 = 0.12;
const HOPPER_BOTTOM: f64 = 1.03;
const HOPPER_SHOULDER: f64 = 1.84;
const HOPPER_TOP: f64 = 1.87;
/// Juntas inclinadas de los costados de la tolva: (x abajo, x arriba).
const FRONT_SEAM: (f64, f64) = (2.180, 2.524);
const REAR_SEAM: (f64, f64) = (3.660, 4.200);

/// Bajos: fondo, borde inferior, franja oscura y medio ancho.
const LOWER_REAR: f64 = 4.37;
const LOWER_BOTTOM: f64 = 0.36;
const BAND: [f64; 2] = [0.89, 1.03];
const LOWER_HALF: f64 = 0.635;

/// Cepillos: radio de las puntas de las cerdas y del plato, centro en y y
/// retraso del izquierdo.
const BRUSH_TIP: f64 = 0.425;
const BRUSH_PLATE: f64 = 0.265;
const BRUSH_Y: f64 = 0.225;
const BRUSH_STAGGER: f64 = 0.30;
const BRUSH_LIFT: f64 = 0.05;

/// Grupos de suavizado: los paneles de grupos distintos no comparten
/// vértices y su borde común se ve.
const G_CAB_FRONT: u32 = 11;
const G_CAB_CORNER: u32 = 12;
const G_CAB_RIGHT: u32 = 13;
const G_CAB_LEFT: u32 = 14;
const G_CAB_BACK: u32 = 15;
const G_REVEAL: u32 = 16;
const G_FLOOR: u32 = 17;
const G_LINER: u32 = 18;
const G_HOPPER_FRONT: u32 = 21;
const G_HOPPER_A: u32 = 22;
const G_HOPPER_B: u32 = 23;
const G_HOPPER_C: u32 = 24;
const G_LID: u32 = 25;
const G_LOWER_SIDE: u32 = 31;
const G_LOWER_END: u32 = 32;
const G_LOWER_BOTTOM: u32 = 33;

/// Medidas de la unidad que usa el modelo.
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
            x_front: c.unit.steer_axle.as_ref().map_or(1.627, |a| a.position),
            x_rear: c.unit.rear_axle.position,
            r_tyre: c.wheels.first().map_or(0.348, |w| w.radius),
        }
    }

    /// Altura del paso de rueda del eje en `axle` sobre `x`, si `x` cae en él.
    fn arch(&self, axle: f64, x: f64) -> Option<f64> {
        let dx = x - axle;
        (dx.abs() < ARCH).then(|| self.r_tyre + (ARCH * ARCH - dx * dx).sqrt())
    }

    /// Borde inferior de la cabina: el piso o el paso de la rueda delantera.
    fn cab_floor(&self, x: f64) -> f64 {
        self.arch(self.x_front, x)
            .map_or(CAB_FLOOR, |z| z.max(CAB_FLOOR))
    }

    /// Donde el paso de la rueda delantera corta el piso de la cabina.
    fn arch_start(&self) -> f64 {
        let rise = CAB_FLOOR - self.r_tyre;
        self.x_front - (ARCH * ARCH - rise * rise).sqrt()
    }

    /// Estaciones `(x, z)` del paso de rueda del eje en `axle` entre `from` y
    /// `to`, en `steps` tramos de ángulo parejo.
    fn arch_stations(&self, axle: f64, from: f64, to: f64, steps: usize) -> Vec<(f64, f64)> {
        let angle = |x: f64| ((x - axle) / ARCH).clamp(-1.0, 1.0).acos();
        let (a0, a1) = (angle(from), angle(to));
        (0..=steps)
            .map(|i| {
                let a = a0 + (a1 - a0) * i as f64 / steps as f64;
                let x = if i == 0 {
                    from
                } else if i == steps {
                    to
                } else {
                    axle + ARCH * a.cos()
                };
                (x, self.r_tyre + ARCH * a.sin())
            })
            .collect()
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let col = spec.map_or(DEFAULT_COLORS, |s| Colors {
        body: s.colors.paint,
        lower: s.colors.livery.unwrap_or(DEFAULT_COLORS.lower),
        trim: s.colors.trim,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
        ..DEFAULT_COLORS
    });
    let g = Geometry::of(c);

    bind_plan_at(b, c, col.body, 0.55);
    brushes(b, &g, col);
    cab(b, &g, col);
    cab_fittings(b, col);
    hopper(b, col);
    lid(b, &g, col);
    lower_body(b, &g, col);
    rear_fittings(b, col);
    let paints = WheelPaints {
        tyre: col.trim,
        rim: col.chrome,
    };
    for &wheel in &c.wheels {
        b.wheel(wheel, Hub::Steel, paints);
    }
    (Hub::Steel, paints)
}

/// Polígono plano y convexo del grupo `group`, vuelto hacia fuera de `inside`.
fn panel(b: &mut Builder, rgb: [u8; 3], points: &[Point3], inside: Point3, group: u32) {
    let mut points = points.to_vec();
    if facing(&points, inside) < 0.0 {
        points.reverse();
    }
    b.polygon(rgb, &points, group);
}

/// Une anillos cerrados consecutivos del mismo número de puntos con
/// cuadriláteros vueltos hacia fuera del centro de cada tramo.
fn loft(b: &mut Builder, rgb: [u8; 3], rings: &[Vec<Point3>], group: u32) {
    for pair in rings.windows(2) {
        let (a, c) = (&pair[0], &pair[1]);
        let n = a.len();
        let centre = centroid(a.iter().chain(c.iter()));
        for i in 0..n {
            let j = (i + 1) % n;
            panel(b, rgb, &[a[i], a[j], c[j], c[i]], centre, group);
        }
    }
}

fn centroid<'a>(points: impl Iterator<Item = &'a Point3>) -> Point3 {
    let (mut sum, mut count) = ([0.0; 3], 0.0);
    for p in points {
        for (s, v) in sum.iter_mut().zip(p) {
            *s += v;
        }
        count += 1.0;
    }
    sum.map(|s| s / count)
}

/// Barra de sección cuadrada (aristas vivas) de `a` a `end`.
fn bar(b: &mut Builder, rgb: [u8; 3], a: Point3, end: Point3, half: f64) {
    let d = [end[0] - a[0], end[1] - a[1], end[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len < 1e-9 {
        return;
    }
    let dir = d.map(|v| v / len);
    let up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cross = |p: Point3, q: Point3| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let u = cross(up, dir);
    let ul = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = u.map(|v| v / ul);
    let v = cross(dir, u);
    let ring = |p: Point3| -> Vec<Point3> {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(s, t)| std::array::from_fn(|k| p[k] + half * (s * u[k] + t * v[k])))
            .collect()
    };
    let (r0, r1) = (ring(a), ring(end));
    let middle = centroid([a, end].iter());
    panel(b, rgb, &r0, middle, 0);
    panel(b, rgb, &r1, middle, 0);
    loft(b, rgb, &[r0, r1], 0);
}

/// Disco plano de `sides` lados en el plano xz, en `y`, vuelto hacia el lado
/// de `y` (fuera del costado).
fn side_disc(b: &mut Builder, rgb: [u8; 3], centre: (f64, f64), y: f64, radius: f64, sides: u32) {
    let ring: Vec<Point3> = (0..sides)
        .map(|i| {
            let a = TAU * f64::from(i) / f64::from(sides);
            [centre.0 + radius * a.cos(), y, centre.1 + radius * a.sin()]
        })
        .collect();
    panel(b, rgb, &ring, [centre.0, 0.0, centre.1], 0);
}

/// Los dos cepillos recogidos al frente, su soporte y la boca de aspiración.
fn brushes(b: &mut Builder, g: &Geometry, col: Colors) {
    // Soporte central bajo el frente de la cabina y placa de montaje.
    b.cuboid(col.trim, [0.50, 0.58], [-0.40, 0.40], [0.30, CAB_FLOOR]);
    b.cuboid(col.trim, [0.58, 0.70], [-0.12, 0.12], [0.30, 0.46]);
    for (side, delay) in [(-1.0, 0.0), (1.0, BRUSH_STAGGER)] {
        let (xc, yc) = (BRUSH_TIP + delay, side * BRUSH_Y);
        brush(b, col, xc, yc);
        // Brazo del motor al soporte.
        bar(
            b,
            col.trim,
            [xc + 0.03, yc, BRUSH_LIFT + 0.33],
            [0.64, side * 0.11, 0.42],
            0.022,
        );
    }
    // Boca de aspiración arrastrada, entre las ruedas delanteras, con su
    // conducto hasta el piso de la cabina.
    let mouth = [g.x_front - 0.36, g.x_front - 0.10];
    b.cuboid(col.steel, mouth, [-0.32, 0.32], [0.03, 0.15]);
    b.cuboid(
        col.trim,
        [mouth[1], mouth[1] + 0.03],
        [-0.32, 0.32],
        [0.02, 0.13],
    );
    b.cuboid(
        col.trim,
        [mouth[0] + 0.06, mouth[0] + 0.20],
        [-0.12, 0.12],
        [0.15, CAB_FLOOR],
    );
}

/// Un cepillo de 0,850 m: cerdas acampanadas, plato oscuro y motor.
fn brush(b: &mut Builder, col: Colors, xc: f64, yc: f64) {
    let n = 32;
    let ring = |r: f64, z: f64| -> Vec<Point3> {
        (0..n)
            .map(|i| {
                let a = TAU * f64::from(i) / f64::from(n);
                [xc + r * a.cos(), yc + r * a.sin(), z]
            })
            .collect()
    };
    let z_plate = BRUSH_LIFT + 0.19;
    let tips = ring(BRUSH_TIP, BRUSH_LIFT);
    let top = ring(BRUSH_PLATE - 0.005, z_plate);
    b.band(col.bristle, &tips, &top);
    b.cap(col.bristle, &tips, true);
    b.cylinder_z(
        col.trim,
        (xc, yc),
        [z_plate, z_plate + 0.03],
        BRUSH_PLATE,
        n,
    );
    b.cylinder_z(
        col.steel,
        (xc + 0.03, yc),
        [z_plate + 0.03, z_plate + 0.15],
        0.065,
        16,
    );
    b.cylinder_z(
        col.trim,
        (xc + 0.03, yc),
        [z_plate + 0.15, z_plate + 0.18],
        0.075,
        16,
    );
}

/// Un punto de la malla de la cabina: su posición en planta, su normal hacia
/// dentro y la altura de cada fila.
#[derive(Clone, Copy)]
struct Column {
    x: f64,
    y: f64,
    inward: (f64, f64),
    z: [f64; 7],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Front,
    Corner,
    Right,
    Left,
    Back,
}

impl Side {
    fn group(self) -> u32 {
        match self {
            Self::Front => G_CAB_FRONT,
            Self::Corner => G_CAB_CORNER,
            Self::Right => G_CAB_RIGHT,
            Self::Left => G_CAB_LEFT,
            Self::Back => G_CAB_BACK,
        }
    }
}

/// Alto del borde inferior del vidrio bajo de la puerta: sube hacia atrás
/// sobre el paso de rueda.
fn door_sill(x: f64) -> f64 {
    let t = ((x - DOOR[0]) / (DOOR[1] - DOOR[0])).clamp(0.0, 1.0);
    0.70 + 0.22 * t
}

/// La cabina: una malla de columnas alrededor de su contorno y siete filas,
/// con los vidrios hundidos en los vanos del marco.
fn cab(b: &mut Builder, g: &Geometry, col: Colors) {
    // Filas del costado: piso, borde del vidrio bajo, travesaño de la puerta,
    // borde de la ventanilla trasera, borde alto de los vidrios y del marco.
    let side_rows = |x: f64| {
        [
            g.cab_floor(x),
            door_sill(x),
            1.36,
            1.43,
            1.46,
            GLASS_TOP,
            CAB_TOP,
        ]
    };
    let side_col = |x: f64, sign: f64| Column {
        x,
        y: sign * CAB_HALF,
        inward: (0.0, -sign),
        z: side_rows(x),
    };
    let back_col = |y: f64| Column {
        x: CAB_REAR,
        y,
        inward: (-1.0, 0.0),
        z: side_rows(CAB_REAR),
    };
    // Filas del frente: piso, vidrio bajo, travesaño del tablero,
    // parabrisas y marco.
    let front_col = |y: f64| Column {
        x: CAB_FRONT,
        y,
        inward: (1.0, 0.0),
        z: [CAB_FLOOR, 0.60, 0.90, 0.97, 1.38, GLASS_TOP, CAB_TOP],
    };
    let mut side_x = vec![
        CAB_CORNER_X,
        DOOR[0],
        0.70,
        0.86,
        1.02,
        1.16,
        g.arch_start(),
        1.25,
        1.33,
        DOOR[1],
        1.47,
        REAR_WINDOW[0],
        1.60,
        1.68,
        1.76,
        REAR_WINDOW[1],
        CAB_REAR,
    ];
    side_x.sort_by(f64::total_cmp);
    let front_y = [
        CAB_CORNER_Y,
        WINDSCREEN_HALF,
        0.30,
        0.10,
        -0.10,
        -0.30,
        -WINDSCREEN_HALF,
        -CAB_CORNER_Y,
    ];
    // Contorno antihorario visto desde arriba: costado derecho, fondo,
    // costado izquierdo y frente. `sides[i]` es la cara del tramo que sale
    // de la columna `i`.
    let mut cols: Vec<Column> = Vec::new();
    let mut sides: Vec<Side> = Vec::new();
    for &x in &side_x {
        cols.push(side_col(x, -1.0));
        sides.push(Side::Right);
    }
    *sides.last_mut().unwrap() = Side::Back;
    for y in [-LINER_Y, LINER_Y] {
        cols.push(back_col(y));
        sides.push(Side::Back);
    }
    for &x in side_x.iter().rev() {
        cols.push(side_col(x, 1.0));
        sides.push(Side::Left);
    }
    *sides.last_mut().unwrap() = Side::Corner;
    for &y in &front_y {
        cols.push(front_col(y));
        sides.push(Side::Front);
    }
    *sides.last_mut().unwrap() = Side::Corner;

    let n = cols.len();
    let rows = 7;
    let inside: Point3 = [(CAB_FRONT + CAB_REAR) * 0.5, 0.0, 1.2];
    let outer = |c: usize, r: usize| -> Point3 {
        let k = &cols[c % n];
        [k.x, k.y, k.z[r]]
    };
    let inner = |c: usize, r: usize| -> Point3 {
        let k = &cols[c % n];
        [
            k.x + k.inward.0 * GLASS_DEPTH,
            k.y + k.inward.1 * GLASS_DEPTH,
            k.z[r],
        ]
    };
    let glass = |s: usize, r: usize| -> bool {
        let s = s % n;
        let (a, c) = (&cols[s], &cols[(s + 1) % n]);
        let within = |v0: f64, v1: f64, span: [f64; 2]| {
            v0.min(v1) >= span[0] - 1e-9 && v0.max(v1) <= span[1] + 1e-9
        };
        match sides[s] {
            Side::Front => {
                within(a.y, c.y, [-WINDSCREEN_HALF, WINDSCREEN_HALF]) && matches!(r, 1 | 3 | 4)
            }
            Side::Right | Side::Left => {
                (within(a.x, c.x, DOOR) && matches!(r, 1 | 3 | 4))
                    || (within(a.x, c.x, REAR_WINDOW) && r == 4)
            }
            Side::Corner | Side::Back => false,
        }
    };
    for (s, side) in sides.iter().enumerate() {
        for r in 0..rows - 1 {
            if glass(s, r) {
                let quad = [
                    inner(s, r),
                    inner(s + 1, r),
                    inner(s + 1, r + 1),
                    inner(s, r + 1),
                ];
                panel(b, col.glass, &quad, inside, 0);
                // Escalón entre el marco y el vidrio en cada borde del vano.
                let centre = centroid(quad.iter());
                let mut reveal = |a: (usize, usize), c: (usize, usize)| {
                    let q = [
                        outer(a.0, a.1),
                        outer(c.0, c.1),
                        inner(c.0, c.1),
                        inner(a.0, a.1),
                    ];
                    let mid = centroid(q.iter());
                    let away: Point3 = std::array::from_fn(|k| 2.0 * mid[k] - centre[k]);
                    panel(b, col.trim, &q, away, G_REVEAL);
                };
                if r == 0 || !glass(s, r - 1) {
                    reveal((s, r), (s + 1, r));
                }
                if r + 2 == rows || !glass(s, r + 1) {
                    reveal((s, r + 1), (s + 1, r + 1));
                }
                if !glass(s + n - 1, r) {
                    reveal((s, r), (s, r + 1));
                }
                if !glass(s + 1, r) {
                    reveal((s + 1, r), (s + 1, r + 1));
                }
            } else {
                let quad = [
                    outer(s, r),
                    outer(s + 1, r),
                    outer(s + 1, r + 1),
                    outer(s, r + 1),
                ];
                panel(b, col.trim, &quad, inside, side.group());
            }
        }
    }
    // Techo del marco, bajo el módulo del techo.
    let top: Vec<Point3> = (0..n).map(|c| outer(c, rows - 1)).collect();
    b.cap(col.trim, &top, false);

    // Piso delante del paso de rueda y entre los forros.
    let x_arch = g.arch_start();
    let z = CAB_FLOOR;
    let below: Point3 = [1.2, 0.0, 1.0];
    for sign in [-1.0_f64, 1.0] {
        panel(
            b,
            col.trim,
            &[
                [CAB_FRONT, sign * LINER_Y, z],
                [x_arch, sign * LINER_Y, z],
                [x_arch, sign * CAB_HALF, z],
                [CAB_CORNER_X, sign * CAB_HALF, z],
                [CAB_FRONT, sign * CAB_CORNER_Y, z],
            ],
            below,
            G_FLOOR,
        );
    }
    panel(
        b,
        col.trim,
        &[
            [CAB_FRONT, -LINER_Y, z],
            [CAB_REAR, -LINER_Y, z],
            [CAB_REAR, LINER_Y, z],
            [CAB_FRONT, LINER_Y, z],
        ],
        below,
        G_FLOOR,
    );
    let z_back = g.cab_floor(CAB_REAR);
    panel(
        b,
        col.trim,
        &[
            [CAB_REAR, -LINER_Y, z],
            [CAB_REAR, LINER_Y, z],
            [CAB_REAR, LINER_Y, z_back],
            [CAB_REAR, -LINER_Y, z_back],
        ],
        [1.0, 0.0, 0.65],
        G_FLOOR,
    );
    // Forro del paso de la rueda delantera bajo la cabina.
    let stations: Vec<(f64, f64)> = side_x
        .iter()
        .filter(|&&x| x >= x_arch - 1e-9)
        .map(|&x| (x, g.cab_floor(x)))
        .collect();
    liner(b, col.trim, g, &stations, CAB_HALF, CAB_FLOOR, g.x_front);
}

/// Forro oscuro de un paso de rueda: techo del arco entre el costado
/// (`half`) y el vano (`LINER_Y`), y la pared interior hasta `floor`.
fn liner(
    b: &mut Builder,
    rgb: [u8; 3],
    g: &Geometry,
    stations: &[(f64, f64)],
    half: f64,
    floor: f64,
    axle: f64,
) {
    for sign in [-1.0_f64, 1.0] {
        for pair in stations.windows(2) {
            let ((x0, z0), (x1, z1)) = (pair[0], pair[1]);
            panel(
                b,
                rgb,
                &[
                    [x0, sign * half, z0],
                    [x1, sign * half, z1],
                    [x1, sign * LINER_Y, z1],
                    [x0, sign * LINER_Y, z0],
                ],
                [axle, sign * (half + LINER_Y) * 0.5, g.r_tyre + ARCH + 0.5],
                G_LINER,
            );
            if z0.max(z1) > floor + 1e-6 {
                panel(
                    b,
                    rgb,
                    &[
                        [x0, sign * LINER_Y, floor.min(z0)],
                        [x1, sign * LINER_Y, floor.min(z1)],
                        [x1, sign * LINER_Y, z1],
                        [x0, sign * LINER_Y, z0],
                    ],
                    [axle, 0.0, g.r_tyre],
                    G_LINER,
                );
            }
        }
    }
}

/// Techo, faros, espejos y manillas de la cabina.
fn cab_fittings(b: &mut Builder, col: Colors) {
    // Techo delgado hasta la altura total, con su visera delantera.
    let ring: Vec<Point3> = [
        (0.49, CAB_TOP),
        (CAB_REAR, CAB_TOP),
        (CAB_REAR, 1.975),
        (1.865, 1.99),
        (0.515, 1.99),
        (0.49, 1.962),
    ]
    .iter()
    .map(|&(x, z)| [x, -0.60, z])
    .collect();
    b.prism(col.trim, &ring, [0.0, 1.20, 0.0]);
    b.cuboid(col.trim, [0.49, CAB_FRONT], [-0.58, 0.58], [1.88, CAB_TOP]);
    for sign in [-1.0_f64, 1.0] {
        // Focos de trabajo en la visera.
        b.cylinder_x(
            col.headlamp,
            [0.482, 0.49],
            (sign * 0.36, 1.921),
            (0.034, 0.034),
            16,
        );
        // Grupo de tres faros en cada esquina delantera.
        let y = [sign * 0.49, sign * 0.585];
        b.cuboid(
            col.trim,
            [0.47, 0.545],
            [y[0].min(y[1]), y[0].max(y[1])],
            [1.00, 1.34],
        );
        for (z, rgb) in [
            (1.28, col.headlamp),
            (1.18, col.headlamp),
            (1.075, col.amber),
        ] {
            b.cylinder_x(rgb, [0.462, 0.47], (sign * 0.5375, z), (0.032, 0.032), 12);
        }
        // Luces diurnas en el travesaño del tablero.
        let d = [sign * 0.34, sign * 0.46];
        b.cuboid(
            col.headlamp,
            [0.512, 0.52],
            [d[0].min(d[1]), d[0].max(d[1])],
            [0.92, 0.95],
        );
        // Espejo en su brazo, dentro del ancho.
        bar(
            b,
            col.trim,
            [0.56, sign * 0.60, 1.84],
            [0.43, sign * 0.615, 1.77],
            0.012,
        );
        let m = [sign * 0.555, sign * 0.645];
        b.cuboid(
            col.trim,
            [0.40, 0.45],
            [m[0].min(m[1]), m[0].max(m[1])],
            [1.50, 1.78],
        );
        // Manilla de la puerta y peldaño bajo ella.
        let h = [sign * 0.62, sign * 0.632];
        b.cuboid(
            col.trim,
            [1.33, 1.36],
            [h[0].min(h[1]), h[0].max(h[1])],
            [1.10, 1.28],
        );
        let s = [sign * 0.47, sign * 0.615];
        b.cuboid(
            col.trim,
            [0.80, 1.10],
            [s[0].min(s[1]), s[0].max(s[1])],
            [0.42, CAB_FLOOR],
        );
    }
}

/// Tolva blanca: costados con sus dos juntas inclinadas, esquinas traseras
/// redondeadas, hombro biselado y techo bajo la tapa.
fn hopper(b: &mut Builder, col: Colors) {
    let (z0, z1) = (HOPPER_BOTTOM, HOPPER_SHOULDER);
    let inside: Point3 = [3.1, 0.0, 1.45];
    let corner_x = HOPPER_REAR - HOPPER_CORNER;
    let corner_y = HOPPER_HALF - HOPPER_CORNER;
    let arc = |sign: f64, radius: f64, z: f64| -> Vec<Point3> {
        // De la cara del costado a la trasera, 6 tramos.
        (0..=6)
            .map(|i| {
                let a = FRAC_PI_2 * f64::from(i) / 6.0;
                [
                    corner_x + radius * a.sin(),
                    sign * (corner_y + radius * a.cos()),
                    z,
                ]
            })
            .collect()
    };
    for sign in [-1.0_f64, 1.0] {
        let y = sign * HOPPER_HALF;
        let p = |x: f64, z: f64| [x, y, z];
        panel(
            b,
            col.body,
            &[
                p(HOPPER_FRONT, z0),
                p(FRONT_SEAM.0, z0),
                p(FRONT_SEAM.1, z1),
                p(HOPPER_FRONT, z1),
            ],
            inside,
            G_HOPPER_A,
        );
        panel(
            b,
            col.body,
            &[
                p(FRONT_SEAM.0, z0),
                p(REAR_SEAM.0, z0),
                p(REAR_SEAM.1, z1),
                p(FRONT_SEAM.1, z1),
            ],
            inside,
            G_HOPPER_B,
        );
        panel(
            b,
            col.body,
            &[
                p(REAR_SEAM.0, z0),
                p(corner_x, z0),
                p(corner_x, z1),
                p(REAR_SEAM.1, z1),
            ],
            inside,
            G_HOPPER_C,
        );
        // Esquina trasera redondeada, suave con el costado y la trasera.
        let (low, high) = (arc(sign, HOPPER_CORNER, z0), arc(sign, HOPPER_CORNER, z1));
        let centre = [corner_x, sign * corner_y, (z0 + z1) * 0.5];
        for (l, h) in low.windows(2).zip(high.windows(2)) {
            panel(b, col.body, &[l[0], l[1], h[1], h[0]], centre, G_HOPPER_C);
        }
        // Escotilla redonda y tapa del agua.
        side_disc(
            b,
            col.trim,
            (2.95, 1.58),
            sign * (HOPPER_HALF + 0.0015),
            0.11,
            24,
        );
        side_disc(
            b,
            col.trim,
            (2.31, 1.12),
            sign * (HOPPER_HALF + 0.0015),
            0.045,
            16,
        );
    }
    // Trasera y frente.
    let rear = |y: f64, z: f64| [HOPPER_REAR, y, z];
    panel(
        b,
        col.body,
        &[
            rear(-corner_y, z0),
            rear(corner_y, z0),
            rear(corner_y, z1),
            rear(-corner_y, z1),
        ],
        inside,
        G_HOPPER_C,
    );
    let front = |y: f64, z: f64| [HOPPER_FRONT, y, z];
    panel(
        b,
        col.body,
        &[
            front(-HOPPER_HALF, z0),
            front(HOPPER_HALF, z0),
            front(HOPPER_HALF, z1),
            front(-HOPPER_HALF, z1),
        ],
        inside,
        G_HOPPER_FRONT,
    );
    // Hombro biselado (arista viva con el costado, suave con el techo).
    let ring = |inset: f64, z: f64| -> Vec<Point3> {
        let mut r = vec![[HOPPER_FRONT + inset, -(HOPPER_HALF - inset), z]];
        r.extend(arc(-1.0, HOPPER_CORNER - inset, z));
        let mut left = arc(1.0, HOPPER_CORNER - inset, z);
        left.reverse();
        r.extend(left);
        r.push([HOPPER_FRONT + inset, HOPPER_HALF - inset, z]);
        r
    };
    let (shoulder, top) = (ring(0.0, z1), ring(0.04, HOPPER_TOP));
    for i in 0..shoulder.len() {
        let j = (i + 1) % shoulder.len();
        panel(
            b,
            col.body,
            &[shoulder[i], shoulder[j], top[j], top[i]],
            inside,
            0,
        );
    }
    b.cap(col.body, &top, false);
}

/// Tapa de aluminio de la tolva: casi plana, sube hacia la cola y sale en
/// punta sobre la trasera hasta el largo total y la altura total.
fn lid(b: &mut Builder, g: &Geometry, col: Colors) {
    let sections = [
        (1.92, 0.600, 1.871, 1.935),
        (4.05, 0.600, 1.871, 1.945),
        (HOPPER_REAR, 0.585, 1.876, 1.962),
        (g.l, 0.550, 1.966, g.h),
    ];
    let rings: Vec<Vec<Point3>> = sections
        .iter()
        .map(|&(x, half, zb, zt)| {
            vec![[x, -half, zb], [x, half, zb], [x, half, zt], [x, -half, zt]]
        })
        .collect();
    loft(b, col.chrome, &rings, G_LID);
    let middle = centroid(rings.iter().flatten());
    panel(b, col.chrome, &rings[0], middle, G_LID);
    panel(b, col.chrome, &rings[rings.len() - 1], middle, G_LID);
}

/// Bajos gris antracita con los pasos de rueda y sus forros, franja oscura
/// bajo la tolva y fondo.
fn lower_body(b: &mut Builder, g: &Geometry, col: Colors) {
    let reach = (ARCH * ARCH - (LOWER_BOTTOM - g.r_tyre).powi(2)).sqrt();
    let front_end = g.x_front + reach;
    let (rear_start, rear_end) = (g.x_rear - reach, g.x_rear + reach);
    // Estaciones del borde inferior: el resto del paso delantero tras la
    // cabina, el tramo recto, el paso trasero y la cola con su chaflán.
    let front_arch = g.arch_stations(g.x_front, HOPPER_FRONT, front_end, 4);
    let rear_arch = g.arch_stations(g.x_rear, rear_start, rear_end, 14);
    let mut stations: Vec<(f64, f64)> = front_arch.clone();
    stations.extend([(2.40, LOWER_BOTTOM), (2.70, LOWER_BOTTOM)]);
    stations.extend(rear_arch.iter().copied());
    stations.extend([
        (4.10, LOWER_BOTTOM),
        (4.31, LOWER_BOTTOM),
        (LOWER_REAR, 0.42),
    ]);
    let inside: Point3 = [3.0, 0.0, 0.6];
    for sign in [-1.0_f64, 1.0] {
        let y = sign * LOWER_HALF;
        for pair in stations.windows(2) {
            let ((x0, z0), (x1, z1)) = (pair[0], pair[1]);
            panel(
                b,
                col.lower,
                &[[x0, y, z0], [x1, y, z1], [x1, y, BAND[0]], [x0, y, BAND[0]]],
                inside,
                G_LOWER_SIDE,
            );
        }
        // Fila de agujeros redondos del faldón entre las ruedas.
        for k in 0..5 {
            let x = front_end + 0.14 + 0.16 * f64::from(k);
            side_disc(
                b,
                col.trim,
                (x, 0.62),
                sign * (LOWER_HALF + 0.0015),
                0.028,
                12,
            );
        }
    }
    // Cola y su chaflán inferior.
    let end = |x: f64, y: f64, z: f64| [x, y, z];
    panel(
        b,
        col.lower,
        &[
            end(LOWER_REAR, -LOWER_HALF, 0.42),
            end(LOWER_REAR, LOWER_HALF, 0.42),
            end(LOWER_REAR, LOWER_HALF, BAND[0]),
            end(LOWER_REAR, -LOWER_HALF, BAND[0]),
        ],
        inside,
        G_LOWER_END,
    );
    panel(
        b,
        col.lower,
        &[
            end(4.31, -LOWER_HALF, LOWER_BOTTOM),
            end(4.31, LOWER_HALF, LOWER_BOTTOM),
            end(LOWER_REAR, LOWER_HALF, 0.42),
            end(LOWER_REAR, -LOWER_HALF, 0.42),
        ],
        inside,
        G_LOWER_END,
    );
    // Fondo entre los pasos de rueda y detrás del trasero.
    for (x0, x1) in [(front_end, rear_start), (rear_end, 4.31)] {
        panel(
            b,
            col.lower,
            &[
                [x0, -LOWER_HALF, LOWER_BOTTOM],
                [x1, -LOWER_HALF, LOWER_BOTTOM],
                [x1, LOWER_HALF, LOWER_BOTTOM],
                [x0, LOWER_HALF, LOWER_BOTTOM],
            ],
            inside,
            G_LOWER_BOTTOM,
        );
    }
    for (x0, x1) in [(HOPPER_FRONT, front_end), (rear_start, rear_end)] {
        panel(
            b,
            col.lower,
            &[
                [x0, -LINER_Y, LOWER_BOTTOM],
                [x1, -LINER_Y, LOWER_BOTTOM],
                [x1, LINER_Y, LOWER_BOTTOM],
                [x0, LINER_Y, LOWER_BOTTOM],
            ],
            inside,
            G_LOWER_BOTTOM,
        );
    }
    liner(
        b,
        col.trim,
        g,
        &front_arch,
        LOWER_HALF,
        LOWER_BOTTOM,
        g.x_front,
    );
    liner(
        b,
        col.trim,
        g,
        &rear_arch,
        LOWER_HALF,
        LOWER_BOTTOM,
        g.x_rear,
    );
    // Franja oscura bajo la tolva, con las esquinas traseras achaflanadas:
    // toca el ancho de la unidad.
    let half = g.half;
    let ring: Vec<Point3> = [
        (HOPPER_FRONT, -half),
        (4.31, -half),
        (LOWER_REAR, -(half - 0.06)),
        (LOWER_REAR, half - 0.06),
        (4.31, half),
        (HOPPER_FRONT, half),
    ]
    .iter()
    .map(|&(x, y)| [x, y, BAND[0]])
    .collect();
    b.prism(col.trim, &ring, [0.0, 0.0, BAND[1] - BAND[0]]);
}

/// Parachoques, placa, columnas de pilotos y rejilla de la trasera.
fn rear_fittings(b: &mut Builder, col: Colors) {
    b.cuboid(col.trim, [4.30, 4.40], [-0.56, 0.56], [LOWER_BOTTOM, 0.52]);
    b.cuboid(col.headlamp, [4.40, 4.405], [-0.17, 0.17], [0.39, 0.49]);
    // Rejilla del filtro en la puerta trasera.
    b.cuboid(col.steel, [HOPPER_REAR, 4.368], [-0.36, 0.36], [1.14, 1.72]);
    for sign in [-1.0_f64, 1.0] {
        let y = [sign * 0.47, sign * 0.60];
        b.cuboid(
            col.trim,
            [4.33, 4.39],
            [y[0].min(y[1]), y[0].max(y[1])],
            [1.12, 1.62],
        );
        for (z, rgb) in [
            (1.55, col.taillamp),
            (1.44, col.amber),
            (1.33, col.taillamp),
            (1.22, col.taillamp),
        ] {
            b.cylinder_x(rgb, [4.39, 4.398], (sign * 0.535, z), (0.032, 0.032), 12);
        }
        // Reflectante del parachoques.
        let r = [sign * 0.42, sign * 0.52];
        b.cuboid(
            col.taillamp,
            [4.40, 4.404],
            [r[0].min(r[1]), r[0].max(r[1])],
            [0.42, 0.47],
        );
    }
}
