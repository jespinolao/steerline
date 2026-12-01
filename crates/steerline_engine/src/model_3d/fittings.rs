//! Piezas de los furgones y los buses fuera de la superficie de la
//! carrocería: espejos con brazo o pie, equipos sobre el techo y pisaderas.
//! Todas quedan dentro de la envolvente de cálculo de la unidad.

use super::{
    geom::{cross, lerp, sub},
    shell::{Shape, PARTS},
    spec::{Mirror, Pod, Role, Sides},
    Builder, Point3,
};

/// La dirección de `a`, dividida por su largo, o cero si es casi nula (no
/// es `geom::unit`, que deja `a` y multiplica por la inversa del largo).
fn unit_or_zero(a: Point3) -> Point3 {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if n > 1e-12 {
        a.map(|c| c / n)
    } else {
        [0.0; 3]
    }
}

/// Tubo de sección cuadrada de lado `size` de `p` a `q` (el brazo de un
/// espejo).
fn tube(b: &mut Builder, rgb: [u8; 3], p: Point3, q: Point3, size: f64) {
    let d = sub(q, p);
    let axis = unit_or_zero(d);
    if axis == [0.0; 3] {
        return;
    }
    let helper = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let a = unit_or_zero(cross(axis, helper));
    let c = cross(axis, a);
    let s = size * 0.5;
    let at =
        |i: f64, j: f64| -> Point3 { std::array::from_fn(|k| p[k] + s * (i * a[k] + j * c[k])) };
    let ring = [at(1.0, 1.0), at(-1.0, 1.0), at(-1.0, -1.0), at(1.0, -1.0)];
    b.prism(rgb, &ring, d);
}

/// Espejos exteriores: una carcasa redondeada (vista de lado, una
/// superelipse) desde el ancho de la unidad hacia dentro, sobre un brazo
/// (`arm`) o un pie corto hacia la carrocería.
pub(super) fn mirror(b: &mut Builder, shape: &Shape, m: &Mirror) {
    let (l, h) = (shape.l, shape.h);
    let half = shape.ctx.half();
    let (x0, x1) = (m.x * l, (m.x + m.length) * l);
    let (z0, z1) = (m.z * h, (m.z + m.height) * h);
    let cap = shape.spec.colors.of(m.color);
    let trim = shape.spec.colors.trim;
    let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let (ax, az) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
    let outline: Vec<(f64, f64)> = (0..16)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 16.0;
            let (s, c) = a.sin_cos();
            let e = 0.5;
            (
                cx + ax * c.signum() * c.abs().powf(e),
                cz + az * s.signum() * s.abs().powf(e),
            )
        })
        .collect();
    let depth = m.width.unwrap_or(0.08).clamp(0.02, half * 0.5);
    for sign in [1.0, -1.0] {
        let outer = half - 0.004;
        let inner = outer - depth;
        let ring = |y: f64, k: f64| -> Vec<Point3> {
            outline
                .iter()
                .map(|&(x, z)| [cx + (x - cx) * k, sign * y, cz + (z - cz) * k])
                .collect()
        };
        // Base oscura hacia dentro, carcasa y un remate algo menor afuera.
        let stations = [
            (inner, 0.9, trim),
            (lerp(inner, outer, 0.25), 1.0, cap),
            (lerp(inner, outer, 0.8), 1.0, cap),
            (outer, 0.88, cap),
        ];
        let rings: Vec<Vec<Point3>> = stations.iter().map(|&(y, k, _)| ring(y, k)).collect();
        for s in 0..rings.len() - 1 {
            let rgb = stations[s].2;
            let (a, c) = (&rings[s], &rings[s + 1]);
            for k in 0..a.len() {
                let j = (k + 1) % a.len();
                let mut quad = [a[k], a[j], c[j], c[k]];
                if sign > 0.0 {
                    quad.reverse();
                }
                b.polygon(rgb, &quad, PARTS);
            }
        }
        let mut end = rings[rings.len() - 1].clone();
        let mut base = rings[0].clone();
        if sign > 0.0 {
            end.reverse();
        } else {
            base.reverse();
        }
        b.polygon(cap, &end, PARTS);
        b.polygon(trim, &base, PARTS);
        // Brazo: de la carrocería a la carcasa; sin brazo, un pie hacia la
        // puerta bajo la carcasa.
        let arm: Vec<Point3> = m
            .arm
            .iter()
            .map(|q| [q[0] * l, sign * (q[1] * half).min(outer - 0.02), q[2] * h])
            .collect();
        if arm.len() >= 2 {
            for seg in arm.windows(2) {
                tube(b, trim, seg[0], seg[1], 0.035);
            }
        } else {
            let (_, edge) = shape.span(cx);
            let body = shape.section(cx)[super::shell::RAIL].0 * edge;
            let (sy0, sy1) = ((body - 0.03).min(inner - 0.02), inner + 0.01);
            let (sx0, sx1) = (lerp(x0, x1, 0.25), lerp(x0, x1, 0.6));
            let (sz0, sz1) = (z0 + (z1 - z0) * 0.1, z0 + (z1 - z0) * 0.3);
            let y = [sign * sy0, sign * sy1];
            b.cuboid(
                trim,
                [sx0, sx1],
                [y[0].min(y[1]), y[0].max(y[1])],
                [sz0, sz1],
            );
        }
    }
}

/// Equipos sobre el techo: cajas de esquinas redondeadas en planta y bordes
/// superiores redondeados, apoyadas en el techo (su base queda bajo él). Se
/// ven el contorno de su cara superior, sus juntas y sus rejillas.
pub(super) fn pods(b: &mut Builder, shape: &Shape) {
    for p in &shape.spec.pods {
        pod(b, shape, p);
    }
}

fn pod(b: &mut Builder, shape: &Shape, p: &Pod) {
    let (l, h) = (shape.l, shape.h);
    let half = shape.ctx.half();
    let rgb = shape.spec.colors.of(p.color.unwrap_or(Role::Paint));
    let trim = shape.spec.colors.trim;
    let (x0, x1) = (p.x[0] * l, p.x[1] * l);
    let wy = p.width * half;
    let rc = p.round.min(wy * 0.9).min((x1 - x0) * 0.45);
    let zt = p.top * h;
    // Base: bajo el techo en todo su contorno.
    let zb = (0..=8)
        .map(|k| shape.roof_at(lerp(x0, x1, k as f64 / 8.0), wy))
        .fold(f64::INFINITY, f64::min)
        - 0.02;
    let re = p.edge.min((zt - zb) * 0.6).min(wy * 0.4).max(0.0);
    // Estaciones: las esquinas redondeadas (seis pasos), las juntas y las
    // rejillas.
    let mut xs: Vec<f64> = Vec::new();
    for k in 0..=6 {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 / 6.0;
        let d = rc * (1.0 - a.cos());
        xs.extend([x0 + d, x1 - d]);
    }
    let seams: Vec<f64> = p.seams.iter().map(|&s| s * l).collect();
    let vents: Vec<[f64; 2]> = p.vents.iter().map(|v| [v[0] * l, v[1] * l]).collect();
    xs.extend(seams.iter().copied());
    xs.extend(vents.iter().flatten().copied());
    let steps = ((x1 - x0 - 2.0 * rc) / 0.5).ceil().max(1.0) as usize;
    xs.extend((1..steps).map(|k| lerp(x0 + rc, x1 - rc, k as f64 / steps as f64)));
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // Sección en x: semiancho y alto con las esquinas redondeadas en planta
    // y en los extremos, puntos de la mitad izquierda de la base al eje.
    let vent_w = 0.55;
    let section = |x: f64| -> Vec<(f64, f64)> {
        let d = (x - x0).min(x1 - x).max(0.0);
        let round = |r: f64| {
            if r <= 0.0 || d >= r {
                0.0
            } else {
                r - (r * r - (r - d) * (r - d)).max(0.0).sqrt()
            }
        };
        let w = wy - round(rc);
        let top = zt - round(re.min(rc.max(re)));
        let e = re.min((top - zb) * 0.8).min(w * 0.5);
        let mut out = vec![(w, zb), (w, top - e)];
        for k in 1..=3 {
            let a = std::f64::consts::FRAC_PI_2 * k as f64 / 3.0;
            out.push((w - e * (1.0 - a.cos()), top - e + e * a.sin()));
        }
        let inner = (w - e) * vent_w;
        out.push((inner, top));
        out.push((0.0, top));
        out
    };
    // Índices: 0 base, 1 inicio del borde, 4 fin del borde (contorno de la
    // cara superior), 5 borde de la rejilla, 6 eje.
    const EDGE_END: usize = 4;
    const VENT: usize = 5;
    let rings: Vec<(f64, Vec<(f64, f64)>)> = xs.iter().map(|&x| (x, section(x))).collect();
    let point = |x: f64, (t, z): (f64, f64), sign: f64| -> Point3 { [x, sign * t, z] };
    let in_vent = |a: f64, c: f64| vents.iter().any(|v| a >= v[0] - 1e-9 && c <= v[1] + 1e-9);
    let seam_at = |x: f64| seams.iter().any(|&s| (s - x).abs() < 1e-6);
    for k in 0..rings.len() - 1 {
        let ((xa, sa), (xc, sc)) = (&rings[k], &rings[k + 1]);
        let vent = in_vent(*xa, *xc);
        for i in 0..sa.len() - 1 {
            let colour = if vent && i == VENT { trim } else { rgb };
            // Líneas: a lo largo, el contorno de la cara superior; de
            // través, las juntas.
            let along = |s: usize| s == EDGE_END;
            let left = [
                point(*xa, sa[i], 1.0),
                point(*xa, sa[i + 1], 1.0),
                point(*xc, sc[i + 1], 1.0),
                point(*xc, sc[i], 1.0),
            ];
            let lines = [seam_at(*xa), along(i + 1), seam_at(*xc), along(i)];
            b.polygon_with_lines(colour, &left, &lines, PARTS);
            let right = [
                point(*xa, sa[i], -1.0),
                point(*xc, sc[i], -1.0),
                point(*xc, sc[i + 1], -1.0),
                point(*xa, sa[i + 1], -1.0),
            ];
            let lines = [along(i), seam_at(*xc), along(i + 1), seam_at(*xa)];
            b.polygon_with_lines(colour, &right, &lines, PARTS);
        }
    }
    // Tapas de los extremos (normal hacia fuera: -x adelante, +x atrás).
    for (k, front) in [(0, true), (rings.len() - 1, false)] {
        let (x, s) = &rings[k];
        for i in 0..s.len() - 1 {
            let (a, c) = (s[i], s[i + 1]);
            if (c.1 - a.1).abs() < 1e-9 && (c.0 - a.0).abs() < 1e-9 {
                continue;
            }
            let quad = if front {
                [
                    point(*x, a, 1.0),
                    point(*x, a, -1.0),
                    point(*x, c, -1.0),
                    point(*x, c, 1.0),
                ]
            } else {
                [
                    point(*x, a, 1.0),
                    point(*x, c, 1.0),
                    point(*x, c, -1.0),
                    point(*x, a, -1.0),
                ]
            };
            b.polygon(rgb, &quad, PARTS + 1);
        }
    }
}

/// Pisaderas y peldaños: cajas de aristas vivas.
pub(super) fn steps(b: &mut Builder, shape: &Shape) {
    let (l, h) = (shape.l, shape.h);
    let half = shape.ctx.half();
    for s in &shape.spec.steps {
        let rgb = shape.spec.colors.of(s.color.unwrap_or(Role::Trim));
        let x = [s.x[0] * l, s.x[1] * l];
        let z = [s.z[0] * h, s.z[1] * h];
        let y = |sign: f64| {
            let (a, c) = (sign * s.u[0] * half, sign * s.u[1] * half);
            [a.min(c), a.max(c)]
        };
        match s.sides {
            Sides::Both => {
                b.cuboid(rgb, x, y(1.0), z);
                b.cuboid(rgb, x, y(-1.0), z);
            }
            Sides::Left => b.cuboid(rgb, x, y(1.0), z),
            Sides::Right => b.cuboid(rgb, x, y(-1.0), z),
        }
    }
}
