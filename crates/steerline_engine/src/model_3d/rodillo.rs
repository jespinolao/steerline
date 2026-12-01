//! Generador del modelo 3D del rodillo tándem articulado Dynapac CC1400 VI
//! (manual de instrucciones 4812164501, revisión D) para Steerline en Open
//! CAD Studio.
//!
//! Sigue las vistas a escala del manual (pp. 17 y 19). La máquina real va
//! centrada en la unidad: su ancho de cálculo suma 0,050 m por lado para el
//! off-set de los bastidores, que el modelo no dibuja.
//! - Dos tambores de acero pulido de W = 1,380 m y Ø 0,882 m, con el plato
//!   oscuro hundido, el cubo y el motor de traslación a la vista.
//! - Cuatro horquillas fundidas rojas, algo adelantadas respecto del eje de
//!   su tambor, con su ventana, sus pernos y sus mangueras; llegan al ancho
//!   de la máquina, B = 1,505 m.
//! - Bastidor delantero gris oscuro que rodea el tambor bajo el capó, con
//!   el parachoques de los focos y las rejillas de malla.
//! - Capó blanco de esquinas redondeadas. Su panel superior gris baja en
//!   visera sobre la parrilla de lamas, entre los intermitentes ámbar, y
//!   cada costado lleva la franja roja «CC1400 VI».
//! - Unión de dirección a media batalla, con el pivote, el cilindro y el
//!   brazo rojo de bloqueo.
//! - Bastidor trasero con dos peldaños por costado y la plataforma blanca.
//!   Encima van el pedestal de dirección con su consola, el volante
//!   inclinado y el arco que lo protege; sobre el tambor trasero, la tapa
//!   blanca del riego entre dos cajas grises, con el asiento encima, y la
//!   caja trasera de los pilotos.
//! - ROPS plegable de dos postes, con la bisagra a media altura y el marco
//!   superior inclinado hacia delante hasta H1 = 2,740 m.
//! - Raspadores de barra blanca y labio oscuro sobre cada tambor.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{
    facing,
    geom::{cap_outward, centre_of, cross},
    spec::Spec,
    Builder, Ctx, Face, Half, Hub, Point3, WheelPaints,
};

/// Largo de cálculo (A + D), ancho de cálculo (B sin ROPS más el off-set a
/// cada lado) y alto con ROPS (H1).
const LENGTH: f64 = 2.852;
const WIDTH: f64 = 1.610;
const HEIGHT: f64 = 2.740;
/// Ejes de los tambores, desde el frente, y su radio (D / 2).
const AXLES: [f64; 2] = [0.441, 2.411];
const DRUM_R: f64 = 0.441;
/// Medio ancho del tambor real (W / 2).
const DRUM_HALF: f64 = 0.690;
/// Cara exterior (B / 2) e interior de las horquillas.
const YOKE_OUT: f64 = 0.7525;
const YOKE_IN: f64 = 0.700;
/// Unión de dirección, desde el frente (0,441 + 0,985 m).
const JOINT: f64 = 1.426;
/// Lados de los anillos de los tambores.
const DRUM_SIDES: usize = 32;

#[derive(Clone, Copy)]
struct Paints {
    /// Blanco Dynapac: capó, plataforma, pedestal de dirección y raspadores.
    white: [u8; 3],
    /// Rojo Dynapac suavizado: horquillas, franja del capó y brazo de bloqueo.
    red: [u8; 3],
    /// Gris oscuro de los bastidores, las cajas laterales y el ROPS.
    frame: [u8; 3],
    /// Gris medio del panel superior del capó, la consola y los paneles.
    panel: [u8; 3],
    /// Gris muy oscuro (no negro): asiento, labios, mallas y mangueras.
    dark: [u8; 3],
    /// Acero pulido de los tambores.
    steel: [u8; 3],
    /// Pernos, vástagos, motores y planchas de aluminio de los peldaños.
    chrome: [u8; 3],
    amber: [u8; 3],
    glass: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

impl Default for Paints {
    fn default() -> Self {
        Self {
            white: [238, 239, 240],
            red: [196, 70, 66],
            frame: [108, 112, 118],
            panel: [140, 144, 150],
            dark: [54, 58, 64],
            steel: [186, 191, 197],
            chrome: [214, 218, 222],
            amber: [232, 158, 70],
            glass: [172, 192, 206],
            headlamp: [236, 240, 244],
            taillamp: [196, 70, 64],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let base = Paints::default();
    let col = spec.map_or(base, |s| Paints {
        white: s.colors.paint,
        red: s.colors.livery.unwrap_or(base.red),
        dark: s.colors.trim,
        chrome: s.colors.chrome,
        glass: s.colors.glass,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
        ..base
    });
    let f = Frame::of(c);

    bind_plan_on_frames(b, c, &f, col);
    // Cada tambor, con sus horquillas y su raspador, va con su bastidor: el
    // delantero lleva además el capó; el trasero, la plataforma, el puesto
    // del operador y el ROPS (`Half`).
    for x in AXLES {
        b.on(c.half_at(x * f.l));
        build_drum(b, &f, x, col);
        for side in [1.0, -1.0] {
            build_yoke(b, &f, x, side, col);
        }
    }
    b.on(Half::Front);
    build_front_frame(b, &f, col);
    build_hood(b, &f, col);
    build_articulation(b, &f, col);
    b.on(Half::Rear);
    build_rear_frame(b, &f, col);
    build_operator_station(b, &f, col);
    build_rops(b, &f, col);
    for front in [true, false] {
        b.on(if front { Half::Front } else { Half::Rear });
        build_scraper(b, &f, front, col);
    }
    b.on(Half::Front);

    (
        Hub::Plain(0),
        WheelPaints {
            tyre: col.steel,
            rim: col.dark,
        },
    )
}

/// Las cotas de la máquina en metros (x desde el frente, y a la izquierda,
/// z desde el suelo) llevadas a las de la unidad.
struct Frame {
    l: f64,
    w: f64,
    h: f64,
}

impl Frame {
    fn of(c: &Ctx) -> Self {
        Self {
            l: c.l / LENGTH,
            w: c.w / WIDTH,
            h: c.h / HEIGHT,
        }
    }

    fn p(&self, x: f64, y: f64, z: f64) -> Point3 {
        [x * self.l, y * self.w, z * self.h]
    }

    fn cuboid(&self, b: &mut Builder, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
        b.cuboid(
            rgb,
            [x[0] * self.l, x[1] * self.l],
            [y[0].min(y[1]) * self.w, y[0].max(y[1]) * self.w],
            [z[0] * self.h, z[1] * self.h],
        );
    }

    /// Prisma del perfil `xz` (convexo, o estrellado desde su centro) entre
    /// las ordenadas `y`.
    fn extrude_xz_scaled(&self, b: &mut Builder, rgb: [u8; 3], xz: &[(f64, f64)], y: [f64; 2]) {
        let (y0, y1) = (y[0].min(y[1]), y[0].max(y[1]));
        let ring: Vec<Point3> = xz.iter().map(|&(x, z)| self.p(x, y0, z)).collect();
        b.prism(rgb, &ring, [0.0, (y1 - y0) * self.w, 0.0]);
    }

    /// Prisma de la planta `xy` entre las alturas `z`.
    fn extrude_xy(&self, b: &mut Builder, rgb: [u8; 3], xy: &[(f64, f64)], z: [f64; 2]) {
        let ring: Vec<Point3> = xy.iter().map(|&(x, y)| self.p(x, y, z[0])).collect();
        b.prism(rgb, &ring, [0.0, 0.0, (z[1] - z[0]) * self.h]);
    }

    /// Prisma de la sección `yz` entre las abscisas `x`.
    fn extrude_yz(&self, b: &mut Builder, rgb: [u8; 3], yz: &[(f64, f64)], x: [f64; 2]) {
        let ring: Vec<Point3> = yz.iter().map(|&(y, z)| self.p(x[0], y, z)).collect();
        b.prism(rgb, &ring, [(x[1] - x[0]) * self.l, 0.0, 0.0]);
    }

    /// Un costado y su simétrico: `y` es el intervalo del lado izquierdo.
    fn sides(y: [f64; 2]) -> [[f64; 2]; 2] {
        [y, [-y[1], -y[0]]]
    }
}

/// Puntos del contorno en planta, sobre los que el modelo deja un vértice
/// (la planta y el 3D coinciden): en las horquillas, la pintura roja; en el
/// resto, la de los bastidores. Cada uno va con el bastidor que lo lleva en
/// la planta.
fn bind_plan_on_frames(b: &mut Builder, c: &Ctx, f: &Frame, col: Paints) {
    b.mesh(col.red);
    b.mesh(col.frame);
    for outline in &c.bodies {
        for &(x, y) in &outline.points {
            b.on(c.half_at(x));
            if y.abs() > 0.78 * f.w {
                let m_yoke = b.mesh(col.red);
                b.vertex(m_yoke, [x, y, 0.62 * f.h]);
            } else {
                let m_frame = b.mesh(col.frame);
                b.vertex(m_frame, [x, y, 0.98 * f.h]);
            }
        }
    }
    b.on(Half::Front);
}

/// Caras entre dos anillos del mismo número de puntos; cada cara mira hacia
/// fuera del punto `inside(i)`.
fn ring_faces(
    b: &mut Builder,
    rgb: [u8; 3],
    a: &[Point3],
    e: &[Point3],
    inside: impl Fn(usize) -> Point3,
) {
    let n = a.len();
    for i in 0..n {
        let j = (i + 1) % n;
        b.convex_face(rgb, [a[i], a[j], e[j], e[i]], inside(i));
    }
}

/// Superficie con solo los puntos que usan sus caras.
fn compact_surface(b: &mut Builder, rgb: [u8; 3], points: &[Point3], faces: Vec<Face>) {
    let mut map = vec![usize::MAX; points.len()];
    let mut used = Vec::new();
    let faces: Vec<Face> = faces
        .into_iter()
        .map(|face| {
            face.remap(|v| {
                if map[v] == usize::MAX {
                    map[v] = used.len();
                    used.push(points[v]);
                }
                map[v]
            })
        })
        .collect();
    b.surface(rgb, &used, faces);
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
    let u = normalize_unguarded(cross(up, dir));
    let v = cross(dir, u);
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
    let mid: Point3 = std::array::from_fn(|k| (a[k] + end[k]) * 0.5);
    ring_faces(b, rgb, &ring_a, &ring_b, |_| mid);
    cap_outward(b, rgb, &ring_a, end);
    cap_outward(b, rgb, &ring_b, a);
}

/// La dirección de `a`, dividida por su largo exacto: el vector nulo da NaN
/// (no es `geom::normalize_floored`, que lo deja nulo).
fn normalize_unguarded(a: Point3) -> Point3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Sólido de anillos de cuatro puntos unidos en orden (un tubo de sección
/// rectangular barrido): cada cara mira hacia fuera de su tramo y dos tapas
/// cierran los extremos.
fn loft_quads(b: &mut Builder, rgb: [u8; 3], rings: &[[Point3; 4]]) {
    for pair in rings.windows(2) {
        let inside = centre_of(&[pair[0], pair[1]].concat());
        ring_faces(b, rgb, &pair[0], &pair[1], |_| inside);
    }
    let n = rings.len();
    cap_outward(b, rgb, &rings[0], centre_of(&rings[1]));
    cap_outward(b, rgb, &rings[n - 1], centre_of(&rings[n - 2]));
}

/// Chapa lateral de un bastidor alrededor de un tambor: la región entre el
/// arco de radio `radius` en torno al eje `axle` (ángulos `arc`, desde +x)
/// y el contorno `rim` (x, z), que encierra al eje y se ve entero desde él,
/// entre las ordenadas ±`half`.
struct Arch<'a> {
    axle: (f64, f64),
    radius: f64,
    arc: [f64; 2],
    rim: &'a [(f64, f64)],
    half: f64,
}

/// Sólido de una `Arch`: cada rayo desde el eje une un punto del arco con
/// el contorno (las caras del costado son convexas y coplanares, y el arco
/// queda como una curva limpia).
fn arch_plate(b: &mut Builder, f: &Frame, rgb: [u8; 3], arch: &Arch<'_>) {
    let (ax, az) = arch.axle;
    let steps = 18;
    let mut angles: Vec<f64> = (0..=steps)
        .map(|k| arch.arc[0] + (arch.arc[1] - arch.arc[0]) * f64::from(k) / f64::from(steps))
        .collect();
    for &(cx, cz) in arch.rim {
        let a = (cz - az).atan2(cx - ax);
        if a > arch.arc[0] + 1e-6 && a < arch.arc[1] - 1e-6 {
            angles.push(a);
        }
    }
    angles.sort_by(f64::total_cmp);
    // Punto del arco y salida del rayo por el contorno.
    let on_arc = |a: f64| (ax + arch.radius * a.cos(), az + arch.radius * a.sin());
    let on_rim = |a: f64| {
        let dir = a.sin_cos();
        let dir = (dir.1, dir.0);
        let n = arch.rim.len();
        let mut t = 0.0_f64;
        for i in 0..n {
            let p = arch.rim[i];
            let q = arch.rim[(i + 1) % n];
            let e = (q.0 - p.0, q.1 - p.1);
            let det = -dir.0 * e.1 + e.0 * dir.1;
            if det.abs() < 1e-12 {
                continue;
            }
            let w = (p.0 - ax, p.1 - az);
            let along = (-w.0 * e.1 + e.0 * w.1) / det;
            let share = (dir.0 * w.1 - dir.1 * w.0) / det;
            if (-1e-9..=1.0 + 1e-9).contains(&share) {
                t = t.max(along);
            }
        }
        (ax + t * dir.0, az + t * dir.1)
    };
    let inner: Vec<(f64, f64)> = angles.iter().map(|&a| on_arc(a)).collect();
    let outer: Vec<(f64, f64)> = angles.iter().map(|&a| on_rim(a)).collect();
    let at = |(x, z): (f64, f64), y: f64| f.p(x, y, z);
    let h = arch.half;
    let middle = f.p(ax, 0.0, az);
    for k in 0..angles.len() - 1 {
        let (i0, i1, o0, o1) = (inner[k], inner[k + 1], outer[k], outer[k + 1]);
        for y in [h, -h] {
            b.convex_face(rgb, [at(i0, y), at(i1, y), at(o1, y), at(o0, y)], middle);
        }
        // Cara del arco, vuelta hacia el tambor.
        let mid = 0.5 * (angles[k] + angles[k + 1]);
        let away = at((ax + 3.0 * mid.cos(), az + 3.0 * mid.sin()), 0.0);
        b.convex_face(rgb, [at(i0, h), at(i1, h), at(i1, -h), at(i0, -h)], away);
        // Borde del contorno, hacia fuera.
        b.convex_face(rgb, [at(o0, h), at(o1, h), at(o1, -h), at(o0, -h)], middle);
    }
    // Extremos del arco, si no llegan justo al borde.
    for k in [0, angles.len() - 1] {
        let (i, o) = (inner[k], outer[k]);
        if (i.0 - o.0).hypot(i.1 - o.1) > 1e-6 {
            let j = if k == 0 { 1 } else { k - 1 };
            let inside = at(
                (
                    0.5 * (inner[j].0 + outer[j].0),
                    0.5 * (inner[j].1 + outer[j].1),
                ),
                0.0,
            );
            b.convex_face(rgb, [at(i, h), at(o, h), at(o, -h), at(i, -h)], inside);
        }
    }
}

/// Tubo redondo a lo largo de la poligonal `path` (en un plano de normal
/// `plane`), con la sección perpendicular a la bisectriz de cada codo.
fn tube_path(b: &mut Builder, rgb: [u8; 3], path: &[Point3], plane: Point3, radius: f64) {
    let sides = 8u32;
    let n = path.len();
    let unit = |a: Point3, e: Point3| normalize_unguarded([e[0] - a[0], e[1] - a[1], e[2] - a[2]]);
    let rings: Vec<Vec<Point3>> = (0..n)
        .map(|k| {
            let before = unit(path[k.saturating_sub(1)], path[k.max(1).min(n - 1)]);
            let after = unit(path[k.min(n - 2)], path[(k + 1).min(n - 1)]);
            let t = normalize_unguarded([
                before[0] + after[0],
                before[1] + after[1],
                before[2] + after[2],
            ]);
            // `u` queda en el plano del recorrido y `v` fuera de él. En el
            // codo, la sección se estira a lo largo de `u` (inglete) para
            // conservar el radio de los tramos rectos.
            let u = normalize_unguarded(cross(t, plane));
            let v = cross(t, u);
            let stretch = 1.0 / (before[0] * t[0] + before[1] * t[1] + before[2] * t[2]).max(0.5);
            (0..sides)
                .map(|i| {
                    let (s, c) = (TAU * f64::from(i) / f64::from(sides)).sin_cos();
                    std::array::from_fn(|q| path[k][q] + radius * (c * u[q] * stretch + s * v[q]))
                })
                .collect()
        })
        .collect();
    for k in 0..n - 1 {
        let inside: Point3 = std::array::from_fn(|q| 0.5 * (path[k][q] + path[k + 1][q]));
        ring_faces(b, rgb, &rings[k], &rings[k + 1], |_| inside);
    }
    cap_outward(b, rgb, &rings[0], path[1]);
    cap_outward(b, rgb, &rings[n - 1], path[n - 2]);
}

/// Polígono cerrado con sus esquinas redondeadas: cada esquina `(u, v, r)`
/// lleva un arco tangente de radio `r` en `arc` tramos y cada lado recto
/// se parte en `split` tramos. Da una curva suave, sin quiebres, y dos
/// contornos con el mismo número de esquinas se unen punto a punto.
fn rounded_polygon(corners: &[(f64, f64, f64)], arc: usize, split: usize) -> Vec<(f64, f64)> {
    let n = corners.len();
    let unit = |dx: f64, dy: f64| {
        let l = dx.hypot(dy);
        (dx / l, dy / l)
    };
    let arcs: Vec<Vec<(f64, f64)>> = (0..n)
        .map(|i| {
            let (px, py, r) = corners[i];
            let (ax, ay, _) = corners[(i + n - 1) % n];
            let (cx, cy, _) = corners[(i + 1) % n];
            let d1 = unit(px - ax, py - ay);
            let d2 = unit(cx - px, cy - py);
            let turn = (d1.0 * d2.1 - d1.1 * d2.0).atan2(d1.0 * d2.0 + d1.1 * d2.1);
            let t = r * (turn.abs() * 0.5).tan();
            let start = (px - d1.0 * t, py - d1.1 * t);
            // Centro del arco, hacia dentro del giro.
            let normal = if turn > 0.0 {
                (-d1.1, d1.0)
            } else {
                (d1.1, -d1.0)
            };
            let centre = (start.0 + normal.0 * r, start.1 + normal.1 * r);
            let a0 = (start.1 - centre.1).atan2(start.0 - centre.0);
            (0..=arc)
                .map(|k| {
                    let a = a0 + turn * k as f64 / arc as f64;
                    (centre.0 + r * a.cos(), centre.1 + r * a.sin())
                })
                .collect()
        })
        .collect();
    let mut out = Vec::with_capacity(n * (arc + split));
    for i in 0..n {
        out.extend_from_slice(&arcs[i]);
        let from = *arcs[i].last().unwrap();
        let to = arcs[(i + 1) % n][0];
        for k in 1..split {
            let t = k as f64 / split as f64;
            out.push((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
        }
    }
    out
}

/// Tambor de acero de W = 1,380 m y Ø 0,882 m sobre el eje `xa`: manto
/// pulido, labio del borde, plato oscuro hundido, cubo y motor.
fn build_drum(b: &mut Builder, f: &Frame, xa: f64, col: Paints) {
    let za = DRUM_R;
    let ring = |r: f64, y: f64| -> Vec<Point3> {
        (0..DRUM_SIDES)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / DRUM_SIDES as f64).sin_cos();
                f.p(xa + r * c, y, za + r * s)
            })
            .collect()
    };
    let axis = f.p(xa, 0.0, za);
    let around = |i: usize, scale: f64, y: f64| -> Point3 {
        let a = TAU * (i as f64 + 0.5) / DRUM_SIDES as f64;
        f.p(xa + scale * a.cos(), y, za + scale * a.sin())
    };
    // Manto.
    let left = ring(DRUM_R, DRUM_HALF);
    let right = ring(DRUM_R, -DRUM_HALF);
    ring_faces(b, col.steel, &left, &right, |_| axis);
    for side in [1.0, -1.0] {
        let y = |m: f64| side * m;
        let deep = f.p(xa, -side * 2.5, za);
        let rim = ring(DRUM_R, y(DRUM_HALF));
        let lip = ring(0.95 * DRUM_R, y(DRUM_HALF));
        let wall = ring(0.95 * DRUM_R, y(0.668));
        let plate = ring(0.32 * DRUM_R, y(0.668));
        let boss = ring(0.32 * DRUM_R, y(YOKE_IN));
        // Labio del borde, pared del rebaje (mira al eje), plato, cubo.
        ring_faces(b, col.steel, &rim, &lip, |_| deep);
        ring_faces(b, col.dark, &lip, &wall, |i| around(i, 3.0, y(0.68)));
        ring_faces(b, col.dark, &wall, &plate, |_| deep);
        ring_faces(b, col.dark, &plate, &boss, |_| f.p(xa, y(0.68), za));
        cap_outward(b, col.dark, &boss, deep);
        // Motor de traslación, visto por la ventana de la horquilla.
        tube_between(
            b,
            col.chrome,
            f.p(xa, y(YOKE_IN), za),
            f.p(xa, y(0.745), za),
            0.072 * f.h,
            12,
        );
    }
}

/// Horquilla fundida de un costado del tambor `xa` (`side` = 1 a la
/// izquierda): plancha con su ventana, ala superior sobre el bastidor,
/// pernos y las dos mangueras del motor.
fn build_yoke(b: &mut Builder, f: &Frame, xa: f64, side: f64, col: Paints) {
    // Contornos en (adelante desde el eje del tambor, z), de la vista
    // lateral a escala: la horquilla queda algo adelantada respecto del eje.
    // Las dos curvas tienen sus esquinas en el mismo orden: la plancha las
    // une punto a punto.
    let outer = rounded_polygon(
        &[
            (-0.160, 1.090, 0.030),
            (0.275, 1.090, 0.030),
            (0.262, 0.700, 0.200),
            (0.240, 0.245, 0.060),
            (-0.175, 0.245, 0.060),
            (-0.228, 0.330, 0.080),
            (-0.228, 0.640, 0.200),
        ],
        4,
        2,
    );
    let window = rounded_polygon(
        &[
            (-0.030, 0.960, 0.040),
            (0.170, 0.960, 0.040),
            (0.160, 0.560, 0.100),
            (0.120, 0.335, 0.050),
            (-0.105, 0.335, 0.050),
            (-0.112, 0.420, 0.060),
            (-0.115, 0.560, 0.100),
        ],
        4,
        2,
    );
    let centre = (0.030, 0.640);
    let n = outer.len();
    let at = |(ahead, z): (f64, f64), y: f64| f.p(xa - ahead, side * y, z);
    let ring =
        |curve: &[(f64, f64)], y: f64| -> Vec<Point3> { curve.iter().map(|&p| at(p, y)).collect() };
    let (o_out, o_in) = (ring(&outer, YOKE_OUT), ring(&outer, YOKE_IN));
    let (w_out, w_in) = (ring(&window, YOKE_OUT), ring(&window, YOKE_IN));
    let mid = at(centre, (YOKE_OUT + YOKE_IN) * 0.5);
    // Caras de la plancha: la de fuera mira afuera y la de dentro al tambor.
    ring_faces(b, col.red, &o_out, &w_out, |_| at(centre, 0.0));
    ring_faces(b, col.red, &o_in, &w_in, |_| at(centre, 2.0));
    // Canto exterior y canto de la ventana.
    ring_faces(b, col.red, &o_out, &o_in, |_| mid);
    ring_faces(b, col.red, &w_out, &w_in, |i| {
        let (a, e) = (window[i], window[(i + 1) % n]);
        let away = (
            centre.0 + 3.0 * ((a.0 + e.0) * 0.5 - centre.0),
            centre.1 + 3.0 * ((a.1 + e.1) * 0.5 - centre.1),
        );
        at(away, (YOKE_OUT + YOKE_IN) * 0.5)
    });
    // Ala superior, empernada sobre el bastidor.
    let x_of = |ahead: f64| xa - ahead;
    f.cuboid(
        b,
        col.red,
        [x_of(0.262), x_of(-0.150)],
        [side * 0.615, side * YOKE_IN],
        [0.985, 1.088],
    );
    // Pernos del ala, sobre la cara exterior.
    for (ahead, z, r) in [(-0.085, 1.035, 0.024), (0.200, 1.035, 0.024)] {
        tube_between(
            b,
            col.chrome,
            f.p(x_of(ahead), side * YOKE_OUT, z),
            f.p(x_of(ahead), side * (YOKE_OUT + 0.008), z),
            r * f.h,
            6,
        );
    }
    // Mangueras del motor, por la ventana.
    for (low, high) in [(-0.010, 0.060), (0.035, 0.110)] {
        tube_between(
            b,
            col.dark,
            f.p(x_of(low), side * 0.724, 0.500),
            f.p(x_of(high), side * 0.724, 0.950),
            0.013 * f.h,
            8,
        );
    }
}

/// Bastidor delantero bajo el capó: parachoques con focos y rejillas de
/// malla, y la chapa que rodea el tambor hasta la cara de la unión.
fn build_front_frame(b: &mut Builder, f: &Frame, col: Paints) {
    // Parachoques: planta con las esquinas del capó.
    let bumper = [
        (0.030, -0.560),
        (0.050, -0.610),
        (0.080, -0.635),
        (0.150, -0.635),
        (0.150, 0.635),
        (0.080, 0.635),
        (0.050, 0.610),
        (0.030, 0.560),
    ];
    f.extrude_xy(b, col.frame, &bumper, [0.860, 1.050]);
    for y in Frame::sides([0.400, 0.540]) {
        // Foco rectangular en su marco.
        f.cuboid(b, col.dark, [0.024, 0.030], y, [0.885, 0.985]);
        let lens = [y[0] + 0.012, y[1] - 0.012];
        f.cuboid(b, col.headlamp, [0.021, 0.024], lens, [0.897, 0.973]);
    }
    for y in Frame::sides([0.040, 0.360]) {
        // Rejilla de malla, hundida en su marco.
        f.cuboid(b, col.dark, [0.026, 0.030], y, [0.884, 0.962]);
    }
    // Bastidor del tambor delantero: lo rodea 0,054 m por fuera, del
    // parachoques (x = 0,095 m) al despeje bajo la unión (0,250 m), y sube
    // justo hasta el borde del capó.
    let (ax, az) = (AXLES[0], DRUM_R);
    let radius = 0.495;
    let mut rim = vec![(0.095, 0.250), (1.300, 0.250)];
    rim.extend(
        HOOD.iter()
            .rev()
            .filter(|s| s.x >= 0.095 && s.x < 1.300)
            .map(|s| (s.x, s.bottom)),
    );
    rim.insert(2, (1.300, 1.040));
    arch_plate(
        b,
        f,
        col.frame,
        &Arch {
            axle: (ax, az),
            radius,
            arc: [
                ((0.250 - az) / radius).asin(),
                ((0.095 - ax) / radius).acos(),
            ],
            rim: &rim,
            half: 0.655,
        },
    );
    // Fondo bajo el vuelo trasero del capó.
    let floor = [
        (1.300, -0.655),
        (1.355, -0.645),
        (1.385, -0.622),
        (1.385, 0.622),
        (1.355, 0.645),
        (1.300, 0.655),
    ];
    f.extrude_xy(b, col.frame, &floor, [1.025, 1.040]);
    // Mirilla del aceite hidráulico en el costado derecho.
    tube_between(
        b,
        col.dark,
        f.p(1.150, -0.655, 0.700),
        f.p(1.150, -0.663, 0.700),
        0.028 * f.h,
        10,
    );
}

/// Estación del capó: abscisa, medio ancho, borde inferior, cumbrera y medio
/// ancho del panel superior gris.
struct Station {
    x: f64,
    half: f64,
    bottom: f64,
    crown: f64,
    panel: f64,
}

const HOOD: [Station; 18] = [
    station(0.035, 0.585, 1.050, 1.330, 0.300),
    station(0.045, 0.615, 1.050, 1.352, 0.300),
    station(0.065, 0.640, 1.050, 1.370, 0.300),
    station(0.095, 0.656, 1.052, 1.385, 0.302),
    station(0.140, 0.664, 1.090, 1.398, 0.305),
    station(0.200, 0.665, 1.118, 1.410, 0.312),
    station(0.300, 0.665, 1.120, 1.430, 0.328),
    station(0.450, 0.665, 1.120, 1.465, 0.352),
    station(0.600, 0.665, 1.120, 1.500, 0.375),
    station(0.680, 0.665, 1.112, 1.520, 0.386),
    station(0.760, 0.665, 1.078, 1.540, 0.396),
    station(0.840, 0.665, 1.046, 1.560, 0.405),
    station(0.950, 0.665, 1.040, 1.588, 0.415),
    station(1.120, 0.665, 1.040, 1.610, 0.425),
    station(1.240, 0.665, 1.040, 1.600, 0.428),
    station(1.310, 0.662, 1.040, 1.570, 0.428),
    station(1.355, 0.650, 1.040, 1.520, 0.428),
    station(1.390, 0.625, 1.040, 1.440, 0.428),
];

const fn station(x: f64, half: f64, bottom: f64, crown: f64, panel: f64) -> Station {
    Station {
        x,
        half,
        bottom,
        crown,
        panel,
    }
}

/// Medio perfil del capó en una estación, del borde inferior a la cumbrera
/// (y ≥ 0): costado vertical, hombro redondeado y techo apenas abombado.
/// Los primeros siete puntos son blancos; del séptimo a la cumbrera, el
/// panel gris.
fn hood_half_profile(s: &Station) -> [(f64, f64); 9] {
    let sag = 0.040;
    let r = (0.4 * (s.crown - s.bottom)).min(0.100);
    let shoulder = s.crown - sag - r;
    let roof = s.half - r;
    let top = |y: f64| s.crown - sag * (y / roof).powi(2);
    let arc = |deg: f64| {
        let a = deg.to_radians();
        (roof + r * a.cos(), shoulder + r * a.sin())
    };
    [
        (s.half, s.bottom),
        (s.half, s.bottom + 0.45 * (shoulder - s.bottom)),
        (s.half, shoulder),
        arc(30.0),
        arc(60.0),
        (roof, s.crown - sag),
        (s.panel, top(s.panel)),
        (s.panel * 0.5, top(s.panel * 0.5)),
        (0.0, s.crown),
    ]
}

/// Capó blanco con el panel superior gris, la visera sobre la parrilla de
/// lamas, los intermitentes ámbar y la franja roja de cada costado.
fn build_hood(b: &mut Builder, f: &Frame, col: Paints) {
    // Perfil completo de cada estación, de y = −medio ancho a +medio ancho:
    // 7 puntos blancos, el panel (puntos 6 a 10) y 7 blancos.
    let sections: Vec<Vec<Point3>> = HOOD
        .iter()
        .map(|s| {
            let half = hood_half_profile(s);
            half.iter()
                .map(|&(y, z)| f.p(s.x, -y, z))
                .chain(half.iter().rev().skip(1).map(|&(y, z)| f.p(s.x, y, z)))
                .collect()
        })
        .collect();
    let width = sections[0].len();
    let points: Vec<Point3> = sections.iter().flatten().copied().collect();
    let quads = |from: usize, to: usize| -> Vec<Face> {
        (0..HOOD.len() - 1)
            .flat_map(|k| {
                (from..to).map(move |i| {
                    Face::quad([
                        k * width + i,
                        (k + 1) * width + i,
                        (k + 1) * width + i + 1,
                        k * width + i + 1,
                    ])
                })
            })
            .collect()
    };
    let panel_from = 6;
    let panel_to = width - 7;
    let mut white = quads(0, panel_from);
    white.extend(quads(panel_to, width - 1));
    compact_surface(b, col.white, &points, white);
    compact_surface(b, col.panel, &points, quads(panel_from, panel_to));
    // Cara delantera y cara trasera, planas.
    let inside = f.p(0.700, 0.0, 1.250);
    cap_polygon(b, col.white, &sections[0], inside);
    cap_polygon(b, col.white, &sections[HOOD.len() - 1], inside);

    // Visera gris: el panel baja por la cara delantera hasta la parrilla.
    let front = &HOOD[0];
    let half = hood_half_profile(front);
    let visor_top: Vec<(f64, f64)> = half[6..]
        .iter()
        .map(|&(y, z)| (-y, z))
        .chain(half[6..].iter().rev().skip(1).copied())
        .collect();
    let mut visor = vec![(-front.panel, 1.170)];
    visor.extend(visor_top);
    visor.push((front.panel, 1.170));
    f.extrude_yz(b, col.panel, &visor, [front.x - 0.004, front.x]);
    // Parrilla: fondo oscuro y cuatro lamas.
    f.cuboid(
        b,
        col.dark,
        [front.x - 0.006, front.x - 0.004],
        [-0.255, 0.255],
        [1.190, 1.296],
    );
    for k in 0..4 {
        let z = 1.197 + 0.024 * f64::from(k);
        f.cuboid(
            b,
            col.panel,
            [front.x - 0.012, front.x - 0.004],
            [-0.245, 0.245],
            [z, z + 0.012],
        );
    }
    // Intermitentes ámbar en su nicho oscuro.
    for sign in [1.0, -1.0] {
        let y = sign * 0.430;
        f.cuboid(
            b,
            col.dark,
            [front.x - 0.003, front.x],
            [y - 0.042, y + 0.042],
            [1.208, 1.290],
        );
        tube_between(
            b,
            col.amber,
            f.p(front.x - 0.003, y, 1.249),
            f.p(front.x - 0.016, y, 1.249),
            0.030 * f.h,
            12,
        );
    }
    // Franja roja «CC1400 VI» y sus cuatro rayas en cada costado.
    let band = [
        (0.230, 1.200),
        (0.545, 1.200),
        (0.570, 1.285),
        (0.255, 1.285),
    ];
    let stripes = [0.590, 0.630, 0.670, 0.710].map(|x0| {
        [
            (x0, 1.200),
            (x0 + 0.018, 1.200),
            (x0 + 0.043, 1.285),
            (x0 + 0.025, 1.285),
        ]
    });
    for y in Frame::sides([0.665, 0.669]) {
        f.extrude_xz_scaled(b, col.red, &band, y);
        for stripe in &stripes {
            f.extrude_xz_scaled(b, col.red, stripe, y);
        }
    }
}

/// Tapa plana de un anillo convexo, vuelta hacia fuera de `inside`.
fn cap_polygon(b: &mut Builder, rgb: [u8; 3], ring: &[Point3], inside: Point3) {
    let mut ring = ring.to_vec();
    if facing(&ring, inside) < 0.0 {
        ring.reverse();
    }
    b.polygon(rgb, &ring, 0);
}

/// Unión de dirección a media batalla: pivote, orejetas de ambos
/// bastidores, cilindro de dirección, brazo rojo de bloqueo y mangueras.
/// El pivote, las orejetas que lo abrazan y el brazo de bloqueo van con el
/// bastidor delantero; la orejeta de en medio, con el trasero. El cilindro
/// y las mangueras van de un bastidor al otro (`Builder::pinned`,
/// `Builder::hose`).
fn build_articulation(b: &mut Builder, f: &Frame, col: Paints) {
    tube_between(
        b,
        col.frame,
        f.p(JOINT, 0.0, 0.340),
        f.p(JOINT, 0.0, 0.940),
        0.075 * f.l,
        14,
    );
    for z in [[0.340, 0.420], [0.860, 0.940]] {
        f.cuboid(b, col.frame, [1.270, JOINT + 0.060], [-0.150, 0.150], z);
    }
    b.on(Half::Rear);
    f.cuboid(
        b,
        col.frame,
        [JOINT - 0.040, 1.560],
        [-0.200, 0.200],
        [0.460, 0.800],
    );
    // Cilindro de dirección en el costado derecho, sobre la recta de sus
    // pernos: el cuerpo (0,20 m) gira en el de la orejeta trasera y el
    // vástago (0,265 m) en el del bastidor delantero, uno dentro del otro,
    // con lo que no se ve dentro del cuerpo. A ±30° entre los pernos hay de
    // 0,12 a 0,41 m: estirado, el vástago entra más de 5 cm en el cuerpo;
    // recogido, su punta queda dentro de la torre trasera y la boca del
    // cuerpo, dentro del bastidor delantero.
    let (rear_pin, front_pin) = ((1.560, -0.260), (1.300, -0.330));
    let pin = |(x, y): (f64, f64)| f.p(x, y, 0.640);
    let toward = |(x0, y0): (f64, f64), (x1, y1): (f64, f64), length: f64| {
        let t = length / (x1 - x0).hypot(y1 - y0);
        f.p(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, 0.640)
    };
    b.pinned(pin(rear_pin), Half::Rear, pin(front_pin));
    tube_between(
        b,
        col.dark,
        pin(rear_pin),
        toward(rear_pin, front_pin, 0.200),
        0.040 * f.h,
        10,
    );
    b.pinned(pin(front_pin), Half::Front, pin(rear_pin));
    tube_between(
        b,
        col.chrome,
        toward(front_pin, rear_pin, 0.265),
        pin(front_pin),
        0.022 * f.h,
        8,
    );
    // Brazo de bloqueo plegado contra el bastidor delantero.
    b.on(Half::Front);
    f.cuboid(b, col.red, [1.300, 1.322], [-0.585, -0.555], [0.440, 0.740]);
    // Mangueras del bastidor delantero a la orejeta trasera, estiradas
    // entre ambos anclajes.
    for y in [0.180, 0.240] {
        let (from, to) = (f.p(1.280, y, 0.980), f.p(1.560, y - 0.040, 0.980));
        b.hose(from, Half::Front, to);
        tube_between(b, col.dark, from, to, 0.016 * f.h, 8);
    }
}

/// Bastidor trasero: torre de peldaños, plataforma, marco alrededor del
/// tambor, cuerpo bajo el asiento (tapa blanca entre dos cajas laterales
/// grises) y caja trasera con los pilotos.
fn build_rear_frame(b: &mut Builder, f: &Frame, col: Paints) {
    // Núcleo de la torre de peldaños, entre los nichos de ambos costados.
    f.cuboid(
        b,
        col.frame,
        [1.530, 1.950],
        [-0.540, 0.540],
        [0.190, 1.020],
    );
    for y in Frame::sides([0.540, 0.660]) {
        // Pilares delante y detrás de los peldaños, bloque bajo y peldaño
        // intermedio, con sus planchas de aluminio.
        f.cuboid(b, col.frame, [1.530, 1.620], y, [0.190, 1.020]);
        f.cuboid(b, col.frame, [1.880, 1.950], y, [0.190, 1.020]);
        f.cuboid(b, col.frame, [1.620, 1.880], y, [0.190, 0.440]);
        f.cuboid(b, col.frame, [1.620, 1.880], y, [0.700, 0.740]);
        let tread = [y[0] + 0.015, y[1] - 0.005];
        for z in [0.440, 0.740] {
            f.cuboid(b, col.chrome, [1.628, 1.872], tread, [z, z + 0.006]);
        }
    }
    // Plataforma blanca con su plancha de aluminio.
    let deck = [
        (1.530, -0.560),
        (1.580, -0.620),
        (1.985, -0.620),
        (1.985, 0.620),
        (1.580, 0.620),
        (1.530, 0.560),
    ];
    f.extrude_xy(b, col.white, &deck, [1.020, 1.065]);
    f.cuboid(
        b,
        col.chrome,
        [1.575, 1.950],
        [-0.470, 0.470],
        [1.065, 1.071],
    );
    // Marco del tambor trasero: de la torre (x = 1,950 m) a la cola, por
    // encima del tambor; la barra del raspador queda detrás.
    let (ax, az) = (AXLES[1], DRUM_R);
    let radius = 0.495;
    arch_plate(
        b,
        f,
        col.frame,
        &Arch {
            axle: (ax, az),
            radius,
            arc: [
                ((2.780 - ax) / radius).acos(),
                ((1.950 - ax) / radius).acos(),
            ],
            rim: &[
                (1.950, 0.400),
                (2.780, 0.400),
                (2.780, 1.100),
                (1.950, 1.100),
            ],
            half: 0.660,
        },
    );
    // Bajo el asiento: tapa blanca de la bomba de riego entre dos cajas
    // laterales grises de esquinas redondeadas, con su panel.
    f.cuboid(
        b,
        col.white,
        [1.985, 2.600],
        [-0.460, 0.460],
        [1.065, 1.500],
    );
    let side_box = [
        (1.985, 1.065),
        (2.620, 1.065),
        (2.620, 1.490),
        (2.608, 1.517),
        (2.580, 1.530),
        (2.030, 1.530),
        (2.002, 1.520),
        (1.988, 1.500),
        (1.985, 1.470),
    ];
    let plate = [
        (2.040, 1.120),
        (2.570, 1.120),
        (2.570, 1.460),
        (2.040, 1.460),
    ];
    for (y, out) in Frame::sides([0.460, 0.640])
        .into_iter()
        .zip(Frame::sides([0.640, 0.646]))
    {
        f.extrude_xz_scaled(b, col.frame, &side_box, y);
        f.extrude_xz_scaled(b, col.panel, &plate, out);
    }
    // Tapón de llenado sobre la caja izquierda.
    tube_between(
        b,
        col.dark,
        f.p(2.550, 0.550, 1.530),
        f.p(2.550, 0.550, 1.565),
        0.040 * f.h,
        12,
    );
    // Relleno entre los postes del ROPS y caja trasera de los pilotos.
    f.cuboid(
        b,
        col.frame,
        [2.600, 2.725],
        [-0.480, 0.480],
        [1.065, 1.450],
    );
    let tail = [
        (2.720, 1.065),
        (2.830, 1.065),
        (2.830, 1.440),
        (2.815, 1.470),
        (2.785, 1.480),
        (2.720, 1.480),
    ];
    f.extrude_xz_scaled(b, col.frame, &tail, [-0.620, 0.620]);
    // Bajo la caja trasera, hasta el marco.
    f.cuboid(
        b,
        col.frame,
        [2.720, 2.780],
        [-0.620, 0.620],
        [0.900, 1.065],
    );
    for sign in [1.0, -1.0] {
        let y = |a: f64, e: f64| [sign * a, sign * e];
        f.cuboid(
            b,
            col.taillamp,
            [2.830, 2.836],
            y(0.430, 0.560),
            [1.320, 1.410],
        );
        f.cuboid(
            b,
            col.headlamp,
            [2.830, 2.836],
            y(0.320, 0.420),
            [1.320, 1.410],
        );
    }
}

/// Puesto del operador: pedestal de dirección con su consola, pantalla,
/// volante inclinado y el arco que lo protege, y el asiento sobre su base.
fn build_operator_station(b: &mut Builder, f: &Frame, col: Paints) {
    let pedestal = [
        (1.585, 1.065),
        (1.705, 1.065),
        (1.692, 1.480),
        (1.598, 1.480),
    ];
    f.extrude_xz_scaled(b, col.white, &pedestal, [-0.085, 0.085]);
    let console = [
        (1.555, 1.460),
        (1.735, 1.460),
        (1.770, 1.600),
        (1.700, 1.660),
        (1.575, 1.625),
    ];
    f.extrude_xz_scaled(b, col.panel, &console, [-0.170, 0.170]);
    // Pantalla en la cara trasera de la consola, mirando al asiento.
    let screen = [
        (1.758, 1.610),
        (1.712, 1.650),
        (1.715, 1.653),
        (1.761, 1.613),
    ];
    f.extrude_xz_scaled(b, col.glass, &screen, [-0.110, 0.110]);
    tube_between(
        b,
        col.dark,
        f.p(1.715, 0.0, 1.640),
        f.p(1.785, 0.0, 1.762),
        0.022 * f.h,
        10,
    );
    let tilt = 20f64.to_radians();
    build_steering_wheel(
        b,
        col.dark,
        f.p(1.785, 0.0, 1.765),
        [tilt.sin(), 0.0, tilt.cos()],
        0.175 * f.l,
        0.016 * f.h,
    );
    // Arco tubular delante del volante, de un costado de la consola al otro.
    let (x, leg, low, high, r) = (1.590, 0.330, 1.500, 1.850, 0.070);
    let mut guard = vec![f.p(x, leg, low), f.p(x, leg, high - r)];
    for k in 1..4 {
        let a = FRAC_PI_2 * f64::from(k) / 4.0;
        guard.push(f.p(x, leg - r + r * a.cos(), high - r + r * a.sin()));
    }
    guard.push(f.p(x, leg - r, high));
    guard.push(f.p(x, r - leg, high));
    for k in 1..4 {
        let a = FRAC_PI_2 + FRAC_PI_2 * f64::from(k) / 4.0;
        guard.push(f.p(x, r - leg + r * a.cos(), high - r + r * a.sin()));
    }
    guard.push(f.p(x, -leg, high - r));
    guard.push(f.p(x, -leg, low));
    tube_path(b, col.panel, &guard, [1.0, 0.0, 0.0], 0.016 * f.h);
    for y in Frame::sides([0.165, 0.345]) {
        f.cuboid(b, col.panel, [1.570, 1.610], y, [1.460, 1.500]);
    }

    // Asiento: base de corredera, cojín, respaldo alto con cabezal,
    // apoyabrazos y la palanca de avance a la derecha.
    f.cuboid(
        b,
        col.panel,
        [2.040, 2.440],
        [-0.300, 0.300],
        [1.498, 1.552],
    );
    let cushion = [
        (2.030, 1.550),
        (2.410, 1.550),
        (2.410, 1.650),
        (2.075, 1.672),
        (2.035, 1.645),
    ];
    f.extrude_xz_scaled(b, col.dark, &cushion, [-0.250, 0.250]);
    let back = [
        (2.370, 1.620),
        (2.480, 1.620),
        (2.545, 1.830),
        (2.530, 1.858),
        (2.490, 1.865),
        (2.440, 1.852),
    ];
    f.extrude_xz_scaled(b, col.dark, &back, [-0.240, 0.240]);
    for y in Frame::sides([0.250, 0.310]) {
        f.cuboid(b, col.dark, [2.120, 2.390], y, [1.735, 1.785]);
        f.cuboid(b, col.dark, [2.340, 2.380], y, [1.650, 1.735]);
    }
    tube_between(
        b,
        col.dark,
        f.p(2.120, -0.282, 1.570),
        f.p(2.100, -0.282, 1.800),
        0.010 * f.h,
        8,
    );
    tube_between(
        b,
        col.dark,
        f.p(2.100, -0.282, 1.795),
        f.p(2.100, -0.282, 1.830),
        0.020 * f.h,
        10,
    );
}

/// Volante: toro cerrado de eje `axis`.
fn build_steering_wheel(
    b: &mut Builder,
    rgb: [u8; 3],
    center: Point3,
    axis: Point3,
    major: f64,
    minor: f64,
) {
    let n = normalize_unguarded(axis);
    let u = [0.0, 1.0, 0.0];
    let v = cross(n, u);
    let (seg_u, seg_v) = (16usize, 8usize);
    let rings: Vec<Vec<Point3>> = (0..seg_u)
        .map(|iu| {
            let (st, ct) = (TAU * iu as f64 / seg_u as f64).sin_cos();
            let radial: Point3 = std::array::from_fn(|k| ct * u[k] + st * v[k]);
            let c: Point3 = std::array::from_fn(|k| center[k] + major * radial[k]);
            (0..seg_v)
                .map(|iv| {
                    let (sp, cp) = (TAU * iv as f64 / seg_v as f64).sin_cos();
                    std::array::from_fn(|k| c[k] + minor * (cp * radial[k] + sp * n[k]))
                })
                .collect()
        })
        .collect();
    for i in 0..seg_u {
        let j = (i + 1) % seg_u;
        let (st, ct) = (TAU * (i as f64 + 0.5) / seg_u as f64).sin_cos();
        let c: Point3 = std::array::from_fn(|k| center[k] + major * (ct * u[k] + st * v[k]));
        ring_faces(b, rgb, &rings[i], &rings[j], |_| c);
    }
}

/// ROPS plegable: dos postes verticales hasta la bisagra y el marco superior
/// inclinado hacia delante, de esquinas redondeadas, hasta H1.
fn build_rops(b: &mut Builder, f: &Frame, col: Paints) {
    let post_y = 0.555;
    let (width, depth) = (0.075, 0.090);
    let hinge = (2.670, 2.020);
    for sign in [1.0, -1.0] {
        let y = |a: f64| sign * a;
        f.cuboid(
            b,
            col.frame,
            [hinge.0 - depth * 0.5, hinge.0 + depth * 0.5],
            [y(post_y - width * 0.5), y(post_y + width * 0.5)],
            [1.065, 1.930],
        );
        // Bisagra de plegado con sus dos pernos.
        f.cuboid(
            b,
            col.frame,
            [2.610, 2.730],
            [y(0.505), y(0.605)],
            [1.900, 2.050],
        );
        for x in [2.640, 2.700] {
            tube_between(
                b,
                col.chrome,
                f.p(x, y(0.605), 1.975),
                f.p(x, y(0.614), 1.975),
                0.013 * f.h,
                6,
            );
        }
    }
    // Marco superior en el plano inclinado `lean` hacia delante: recorrido
    // (lateral, a lo largo del plano) con las esquinas redondeadas, y la
    // sección de `width` en el plano por `depth` fuera de él. El canto más
    // alto del travesaño queda en H1.
    let lean = 26f64.to_radians();
    let (sl, cl) = lean.sin_cos();
    let along = [-sl, 0.0, cl];
    let normal = [cl, 0.0, sl];
    let top = (HEIGHT - hinge.1 - width * 0.5 * cl - depth * 0.5 * sl) / cl;
    let radius = 0.170;
    // Recorrido (lateral, a lo largo del plano) con su tangente exacta: el
    // travesaño va justo de lado y su canto más alto queda en H1.
    let mut path: Vec<((f64, f64), (f64, f64))> = vec![
        ((post_y, 0.0), (0.0, 1.0)),
        ((post_y, top - radius), (0.0, 1.0)),
    ];
    let corners = [
        ((post_y - radius, top - radius), 0.0),
        ((radius - post_y, top - radius), FRAC_PI_2),
    ];
    for (n, (centre, from)) in corners.into_iter().enumerate() {
        for k in 1..=6 {
            let a = from + FRAC_PI_2 * f64::from(k) / 6.0;
            let (s, c) = a.sin_cos();
            path.push(((centre.0 + radius * c, centre.1 + radius * s), (-s, c)));
        }
        if n == 0 {
            path.push(((radius - post_y, top), (-1.0, 0.0)));
        }
    }
    path.push(((-post_y, 0.0), (0.0, -1.0)));
    let point =
        |(u, s): (f64, f64)| -> Point3 { [hinge.0 + s * along[0], u, hinge.1 + s * along[2]] };
    let rings: Vec<[Point3; 4]> = path
        .iter()
        .map(|&(at, (du, ds))| {
            let tangent = [ds * along[0], du, ds * along[2]];
            let in_plane = cross(normal, tangent);
            let c = point(at);
            let hw = width * 0.5;
            let hd = depth * 0.5;
            let corner = |a: f64, e: f64| -> Point3 {
                let q: Point3 =
                    std::array::from_fn(|i| c[i] + a * hw * in_plane[i] + e * hd * normal[i]);
                f.p(q[0], q[1], q[2])
            };
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ]
        })
        .collect();
    loft_quads(b, col.frame, &rings);
}

/// Raspador de un tambor: barra blanca transversal, labio oscuro contra el
/// manto y brazos al bastidor.
fn build_scraper(b: &mut Builder, f: &Frame, front: bool, col: Paints) {
    let x = |d: f64| if front { d } else { LENGTH - d };
    let span = |a: f64, e: f64| [x(a).min(x(e)), x(a).max(x(e))];
    f.cuboid(
        b,
        col.white,
        span(0.022, 0.062),
        [-0.690, 0.690],
        [0.742, 0.792],
    );
    let lip = [
        (0.052, 0.748),
        (0.062, 0.744),
        (0.096, 0.709),
        (0.088, 0.706),
    ]
    .map(|(d, z)| (x(d), z));
    f.extrude_xz_scaled(b, col.dark, &lip, [-0.680, 0.680]);
    let arm = [
        (0.030, 0.790),
        (0.062, 0.790),
        (0.165, 0.925),
        (0.130, 0.925),
    ]
    .map(|(d, z)| (x(d), z));
    for y in Frame::sides([0.585, 0.605]) {
        f.extrude_xz_scaled(b, col.dark, &arm, y);
    }
}
