//! Camiones, tractos y semirremolques con ficha de forma (`pesado::Heavy`):
//! los cascos de la unidad (`cabina`), sus piezas del bastidor, de la carga y
//! del semirremolque (`remolque`), y sus ruedas.

use super::{
    cabina::{self, Palette},
    casco::{arc_band, lathe, rounded_box, tube, PART},
    pesado::{Axis, Axles, Heavy, Part, Side},
    remolque,
    spec::{RimStyle, Spec},
    Builder, Ctx, Hub, Point3, Wheel, WheelPaints,
};

/// La unidad `index` de la ficha; devuelve la llanta y los colores de sus
/// ruedas.
pub(super) fn build(
    b: &mut Builder,
    c: &Ctx,
    spec: &Spec,
    heavy: &Heavy,
    index: usize,
) -> (Hub, WheelPaints) {
    let palette = Palette::new(spec, heavy);
    if let Some(first) = heavy.shells.iter().find(|s| s.unit == index) {
        b.mesh(palette.of(first.color));
    }
    cabina::build(b, c, heavy, index, &palette);
    for part in heavy.parts.iter().filter(|p| p.unit() == index) {
        build_part(b, c, part, &palette);
    }
    let paints = WheelPaints {
        tyre: palette.trim,
        rim: palette.of(heavy.wheels.color),
    };
    let hub = match heavy.wheels.rim {
        RimStyle::Acero => Hub::Steel,
        RimStyle::Tractor => Hub::Farm,
        RimStyle::Rayos => Hub::Spokes(heavy.wheels.spokes.clamp(3, 12)),
    };
    if heavy.wheels.inner_duals {
        inner_duals(b, c, paints);
    }
    (hub, paints)
}

/// Neumático gemelo por dentro de cada rueda trasera de huella simple: su
/// banda de rodado con hombros redondeados y una cara lisa a cada lado (la
/// llanta queda tras el neumático de fuera). También las del antetren
/// convertidor del WB-20D (`logistica_especial`).
pub(super) fn inner_duals(b: &mut Builder, c: &Ctx, paints: WheelPaints) {
    let steer = c.unit.steer_axle.as_ref().map(|a| a.position);
    for &w in &c.wheels {
        let width = w.right - w.left;
        if width >= 0.40 || steer.is_some_and(|s| (s - w.x).abs() < 1e-6) {
            continue;
        }
        let gap = 0.03;
        let left = w.left + w.right > 0.0;
        let [y0, y1] = if left {
            [w.left - gap - width, w.left - gap]
        } else {
            [w.right + gap, w.right + gap + width]
        };
        let r = w.radius;
        let shoulder = (width * 0.12).min(r * 0.08);
        lathe(
            b,
            paints.tyre,
            [w.x, y0, r],
            [0.0, 1.0, 0.0],
            &[
                (0.0, r * 0.72),
                (0.0, r - shoulder),
                (shoulder, r),
                (y1 - y0 - shoulder, r),
                (y1 - y0, r - shoulder),
                (y1 - y0, r * 0.72),
            ],
            24,
            PART,
        );
        // El fondo de la llanta, oscuro, por dentro.
        let mid = (y0 + y1) * 0.5;
        tube(
            b,
            paints.tyre,
            [w.x, mid - width * 0.45, r],
            [w.x, mid + width * 0.45, r],
            r * 0.72,
            16,
        );
    }
}

/// Hasta dónde llega hacia fuera (m desde el eje) lo que cuelga junto a las
/// ruedas de `group`: el semiancho de la unidad o, bajo una carrocería que
/// sigue a ese ancho más allá de ellas, un centímetro menos. En el mismo
/// plano del costado, los dos se verían a la vez, a manchas.
fn hung(c: &Ctx, group: &[Wheel]) -> f64 {
    let half = c.half();
    let wide = |x: f64| {
        let over = c.bodies.iter().filter(|b| (b.from..=b.to).contains(&x));
        over.map(|b| b.span_at(x).1).fold(0.0, f64::max) > half - 0.005
    };
    let beyond = |w: &Wheel| [w.x - w.radius - 0.1, w.x + w.radius + 0.1];
    let ends = [
        group.first().map(|w| beyond(w)[0]),
        group.last().map(|w| beyond(w)[1]),
    ];
    if ends.into_iter().flatten().all(wide) {
        half - 0.01
    } else {
        half
    }
}

/// Los lados (signo de y) de una pieza.
fn sides(side: Side) -> &'static [f64] {
    match side {
        Side::Ambos => &[1.0, -1.0],
        Side::Izquierda => &[1.0],
        Side::Derecha => &[-1.0],
    }
}

/// Ruedas de un lado (`sign`) de los ejes pedidos, de adelante hacia atrás.
pub(super) fn wheels_of(c: &Ctx, axles: Axles, sign: f64) -> Vec<Wheel> {
    let steer = c.unit.steer_axle.as_ref().map(|a| a.position);
    let mut out: Vec<Wheel> = c
        .wheels
        .iter()
        .copied()
        .filter(|w| (w.left + w.right) * sign > 0.0)
        .filter(|w| {
            let front = steer.is_some_and(|s| (s - w.x).abs() < 1e-6);
            match axles {
                Axles::Traseros => !front,
                Axles::Delanteros => front,
                Axles::Todos => true,
            }
        })
        .collect();
    out.sort_by(|a, b| a.x.total_cmp(&b.x));
    out
}

fn build_part(b: &mut Builder, c: &Ctx, part: &Part, palette: &Palette) {
    let (l, h, half) = (c.l, c.h, c.half());
    match part {
        Part::Caja {
            color,
            x,
            u,
            z,
            round,
            pair,
            ..
        } => {
            let rgb = palette.of(*color);
            let (x, z) = ([x[0] * l, x[1] * l], [z[0] * h, z[1] * h]);
            rounded_box(b, rgb, x, [u[0] * half, u[1] * half], z, *round);
            if *pair {
                rounded_box(b, rgb, x, [-u[1] * half, -u[0] * half], z, *round);
            }
        }
        Part::Cilindro {
            color,
            axis,
            center,
            span,
            radius,
            pair,
            domed,
            ..
        } => {
            let rgb = palette.of(*color);
            let signs: &[f64] = if *pair { &[1.0, -1.0] } else { &[1.0] };
            for &sign in signs {
                let (from, to) = match axis {
                    Axis::X => {
                        let (y, z) = (center[0] * half * sign, center[1] * h);
                        ([span[0] * l, y, z], [span[1] * l, y, z])
                    }
                    Axis::Y => {
                        let (x, z) = (center[0] * l, center[1] * h);
                        ([x, span[0] * half * sign, z], [x, span[1] * half * sign, z])
                    }
                    Axis::Z => {
                        let (x, y) = (center[0] * l, center[1] * half * sign);
                        ([x, y, span[0] * h], [x, y, span[1] * h])
                    }
                };
                if *domed {
                    capsule(b, rgb, from, to, *radius);
                } else {
                    tube(b, rgb, from, to, *radius, 20);
                }
            }
        }
        Part::Bastidor {
            color,
            x,
            z,
            half: outer,
            web,
            ..
        } => {
            let rgb = palette.of(*color);
            let (x, z) = ([x[0] * l, x[1] * l], [z[0] * h, z[1] * h]);
            for sign in [1.0, -1.0] {
                let y = [sign * (outer - web), sign * outer];
                b.cuboid(rgb, x, [y[0].min(y[1]), y[0].max(y[1])], z);
            }
            // Travesaños de los extremos y uno cada metro y medio.
            let inner = outer - web;
            let count = ((x[1] - x[0]) / 1.5).floor().max(1.0) as usize;
            for k in 0..=count {
                let at = x[0] + (x[1] - x[0] - 0.08) * k as f64 / count as f64;
                let height = (z[1] - z[0]) * 0.6;
                let mid = (z[0] + z[1]) * 0.5;
                b.cuboid(
                    rgb,
                    [at, at + 0.08],
                    [-inner, inner],
                    [mid - height * 0.5, mid + height * 0.5],
                );
            }
        }
        Part::Estanque {
            color,
            x,
            u,
            z,
            radius,
            side,
            rectangular,
            ..
        } => {
            let rgb = palette.of(*color);
            let strap = palette.of(super::pesado::Paint::Chassis);
            let (x0, x1, zc, r) = (x[0] * l, x[1] * l, z * h, *radius);
            for &sign in sides(*side) {
                let y = u * half * sign;
                if *rectangular {
                    rounded_box(b, rgb, [x0, x1], [y - r, y + r], [zc - r, zc + r], r * 0.35);
                } else {
                    lathe(
                        b,
                        rgb,
                        [x0, y, zc],
                        [1.0, 0.0, 0.0],
                        &[(0.0, r), (x1 - x0, r)],
                        20,
                        PART,
                    );
                }
                // Zunchos y la tapa de carga.
                for t in [0.22, 0.78] {
                    let at = x0 + (x1 - x0) * t;
                    if *rectangular {
                        rounded_box(
                            b,
                            strap,
                            [at - 0.025, at + 0.025],
                            [y - r - 0.006, y + r + 0.006],
                            [zc - r - 0.006, zc + r + 0.006],
                            r * 0.35,
                        );
                    } else {
                        tube(
                            b,
                            strap,
                            [at - 0.025, y, zc],
                            [at + 0.025, y, zc],
                            r + 0.008,
                            24,
                        );
                    }
                }
                let cap = x0 + (x1 - x0) * 0.85;
                tube(
                    b,
                    strap,
                    [cap, y, zc + r - 0.01],
                    [cap, y, zc + r + 0.03],
                    0.045,
                    12,
                );
            }
        }
        Part::Filtro {
            color,
            x,
            u,
            z,
            radius,
            side,
            ..
        } => {
            let rgb = palette.of(*color);
            let band = palette.trim;
            let (z0, z1, r) = (z[0] * h, z[1] * h, *radius);
            for &sign in sides(*side) {
                let (cx, cy) = (x * l, u * half * sign);
                lathe(
                    b,
                    rgb,
                    [cx, cy, z0],
                    [0.0, 0.0, 1.0],
                    &[
                        (0.0, r * 0.92),
                        (0.03, r),
                        (z1 - z0 - 0.10, r),
                        (z1 - z0 - 0.04, r * 0.82),
                        (z1 - z0, 0.0),
                    ],
                    20,
                    PART,
                );
                let at = z0 + (z1 - z0) * 0.35;
                tube(b, band, [cx, cy, at], [cx, cy, at + 0.05], r + 0.006, 20);
            }
        }
        Part::Escape {
            color,
            x,
            u,
            z,
            radius,
            side,
            ..
        } => {
            let rgb = palette.of(*color);
            let (z0, z1, r) = (z[0] * h, z[1] * h, *radius);
            for &sign in sides(*side) {
                let (cx, cy) = (x * l, u * half * sign);
                tube(b, rgb, [cx, cy, z0], [cx, cy, z1], r, 16);
                // Protector térmico en el tramo medio.
                let (a, d) = (z0 + (z1 - z0) * 0.30, z0 + (z1 - z0) * 0.70);
                tube(b, rgb, [cx, cy, a], [cx, cy, d], r * 1.6, 20);
            }
        }
        Part::Espejo {
            color,
            x,
            z,
            u,
            size,
            arm,
            ..
        } => {
            let rgb = palette.of(*color);
            let [sx, sy, sz] = *size;
            let (x0, z0, outer) = (x * l, z * h, u * half);
            for sign in [1.0, -1.0] {
                let y = [sign * (outer - sy), sign * outer];
                rounded_box(
                    b,
                    rgb,
                    [x0, x0 + sx],
                    [y[0].min(y[1]), y[0].max(y[1])],
                    [z0, z0 + sz],
                    (sx.min(sy) * 0.3).min(0.03),
                );
                // Brazos hasta la cabina, arriba y abajo.
                let xm = x0 + sx * 0.5;
                for zk in [z0 + sz * 0.85, z0 + sz * 0.12] {
                    tube(
                        b,
                        rgb,
                        [xm, sign * arm * half, zk],
                        [xm, sign * (outer - sy * 0.5), zk],
                        0.012,
                        8,
                    );
                }
            }
        }
        Part::Peldanos {
            color,
            x,
            z,
            u,
            depth,
            top,
            ..
        } => {
            let rgb = palette.of(*color);
            // Tras la rueda, si caían sobre ella: la ficha que hereda una
            // cabina puede llevar el eje más atrás.
            let over = wheels_of(c, Axles::Todos, 1.0)
                .into_iter()
                .find(|w| x[0] * l < w.x + w.radius && x[1] * l > w.x);
            let back = over.map_or(0.0, |w| w.x + w.radius + 0.10 - x[0] * l);
            let (x0, x1, outer) = (x[0] * l + back, x[1] * l + back, u * half);
            let low = z.iter().fold(f64::INFINITY, |a, &v| a.min(v)) * h - 0.035;
            let high = z.iter().fold(f64::NEG_INFINITY, |a, &v| a.max(v)) * h;
            let top = top.map_or(high + 0.05, |t| t * h).max(high);
            for sign in [1.0, -1.0] {
                let y = |a: f64, b: f64| {
                    let (p, q) = (sign * a, sign * b);
                    [p.min(q), p.max(q)]
                };
                // Placa de fondo y costados hasta donde se sujeta.
                b.cuboid(
                    rgb,
                    [x0, x1],
                    y(outer - depth, outer - depth + 0.02),
                    [low, top],
                );
                for xe in [x0, x1 - 0.02] {
                    b.cuboid(
                        rgb,
                        [xe, xe + 0.02],
                        y(outer - depth + 0.02, outer - 0.01),
                        [low, top],
                    );
                }
                for &zk in z {
                    b.cuboid(
                        rgb,
                        [x0 + 0.02, x1 - 0.02],
                        y(outer - depth + 0.02, outer),
                        [zk * h - 0.035, zk * h],
                    );
                }
            }
        }
        Part::Guardabarros {
            color,
            axles,
            flat,
            width,
            clear,
            sweep,
            ..
        } => {
            let rgb = palette.of(*color);
            for sign in [1.0, -1.0] {
                let group = wheels_of(c, *axles, sign);
                if group.is_empty() {
                    continue;
                }
                let side = hung(c, &group);
                let outer_of = |w: &Wheel| {
                    let edge = if sign > 0.0 { w.right } else { -w.left };
                    edge.min(side)
                };
                let span = |w: &Wheel| {
                    let o = outer_of(w);
                    let inner = o - width.unwrap_or(w.right - w.left + 0.04);
                    let (p, q) = (sign * inner, sign * o);
                    [p.min(q), p.max(q)]
                };
                if *flat {
                    let (first, last) = (group[0], group[group.len() - 1]);
                    let top = group.iter().map(|w| 2.0 * w.radius).fold(0.0, f64::max) + clear;
                    let y = span(&first);
                    let (xa, xb) = (first.x - first.radius - 0.06, last.x + last.radius + 0.06);
                    rounded_box(b, rgb, [xa, xb], y, [top, top + 0.025], 0.006);
                    for xe in [xa, xb - 0.025] {
                        b.cuboid(rgb, [xe, xe + 0.025], y, [top - 0.22, top]);
                    }
                } else {
                    let half_sweep = sweep.to_radians() * 0.5;
                    for w in &group {
                        let r = w.radius + clear;
                        arc_band(
                            b,
                            rgb,
                            (w.x, w.radius),
                            [r, r + 0.014],
                            span(w),
                            std::f64::consts::FRAC_PI_2 + half_sweep,
                            std::f64::consts::FRAC_PI_2 - half_sweep,
                            10,
                        );
                    }
                }
            }
        }
        Part::Faldones {
            color,
            axles,
            bottom,
            ..
        } => {
            let rgb = palette.of(*color);
            for sign in [1.0, -1.0] {
                let group = wheels_of(c, *axles, sign);
                let Some(last) = group.last() else { continue };
                // Tras el neumático, a 10 cm o lo que deje la cola.
                let x0 = (last.x + last.radius + 0.10).min(l - 0.02);
                if x0 < last.x + last.radius + 0.02 {
                    continue;
                }
                let side = hung(c, &group);
                let (lo, hi) = (last.left.max(-side), last.right.min(side));
                let top = 2.0 * last.radius + 0.06;
                b.cuboid(rgb, [x0, x0 + 0.015], [lo, hi], [bottom * h, top]);
                // Colgador desde el borde interior hacia el bastidor.
                let inner = if sign > 0.0 { lo } else { hi };
                let toward = inner - sign * 0.30;
                b.cuboid(
                    rgb,
                    [x0 - 0.03, x0 + 0.015],
                    [inner.min(toward), inner.max(toward)],
                    [top - 0.04, top],
                );
            }
        }
        Part::QuintaRueda {
            color,
            x,
            z,
            radius,
            ..
        } => {
            let rgb = palette.of(*color);
            let at = x.map_or(
                c.unit.rear_axle.position + c.unit.hitch_from_rear_axle.unwrap_or(0.0),
                |v| v * l,
            );
            let (top, r) = (z * h, *radius);
            let at = at.clamp(r, l - r);
            lathe(
                b,
                rgb,
                [at, 0.0, top - 0.07],
                [0.0, 0.0, 1.0],
                &[(0.0, r * 0.9), (0.05, r), (0.07, r)],
                28,
                PART,
            );
            // Ranura de la tornamesa hacia atrás.
            b.cuboid(
                palette.trim,
                [at + r * 0.2, at + r],
                [-0.05, 0.05],
                [top - 0.069, top + 0.003],
            );
            // Base y soportes sobre el bastidor.
            b.cuboid(
                rgb,
                [at - r * 0.8, at + r * 0.8],
                [-r * 0.85, r * 0.85],
                [top - 0.22, top - 0.07],
            );
        }
        Part::Volteo {
            color,
            x,
            z,
            radius,
            ..
        } => {
            let rgb = palette.of(*color);
            let (from, to) = ([x[0] * l, 0.0, z[0] * h], [x[1] * l, 0.0, z[1] * h]);
            let at =
                |t: f64| -> [f64; 3] { std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t) };
            for (a, d, k) in [(0.0, 0.46, 1.0), (0.42, 0.76, 0.8), (0.72, 1.0, 0.62)] {
                tube(b, rgb, at(a), at(d), radius * k, 16);
            }
        }
        Part::Tolva {
            color,
            x,
            z,
            u,
            guard,
            posts,
            ..
        } => tipper(
            b,
            palette.of(*color),
            [x[0] * l, x[1] * l],
            [z[0] * h, z[1] * h],
            u * half,
            guard.map(|g| g * h),
            *posts,
        ),
        Part::Hoja {
            color, outline, z, ..
        } => {
            if let Some(plan) = c.bodies.get(*outline) {
                plough_blade(
                    b,
                    palette.of(*color),
                    palette.of(super::pesado::Paint::Chassis),
                    &plan.points,
                    [z[0] * h, z[1] * h],
                );
            }
        }
        Part::Patas { .. }
        | Part::Lanza { .. }
        | Part::Parabrisas { .. }
        | Part::Defensa { .. }
        | Part::Baranda { .. } => remolque::part(b, c, part, palette),
    }
}

/// Hoja quitanieves: una plancha de 5 cm, cóncava hacia delante, con su
/// cuchilla (`edge`) abajo. `plan`, su contorno en planta, da en cada costado
/// el frente y la espalda de la hoja: con uno más atrás, va oblicua.
fn plough_blade(
    b: &mut Builder,
    rgb: [u8; 3],
    edge: [u8; 3],
    plan: &[(f64, f64)],
    [z0, z1]: [f64; 2],
) {
    const STEPS: usize = 10;
    let thick = 0.05;
    // El frente, la espalda y la y del costado izquierdo (`sign` > 0) o del
    // derecho.
    let end = |sign: f64| -> ([f64; 2], f64) {
        plan.iter().filter(|p| p.1 * sign > 0.0).fold(
            ([f64::INFINITY, f64::NEG_INFINITY], 0.0),
            |([front, back], _), &(x, y)| ([front.min(x), back.max(x)], y),
        )
    };
    let (left, right) = (end(1.0), end(-1.0));
    if !(left.0[0].is_finite() && right.0[0].is_finite()) {
        return;
    }
    // La cara de delante y la de detrás en la altura `k`: los labios llegan
    // al frente y el medio, a la espalda.
    let section = |k: usize, [front, back]: [f64; 2]| -> (f64, f64, f64) {
        let t = k as f64 / STEPS as f64;
        let deep = (back - front - thick) * (1.0 - (2.0 * t - 1.0).powi(2));
        (front + deep, front + deep + thick, z0 + (z1 - z0) * t)
    };
    let side = |k: usize, sign: f64| -> [Point3; 2] {
        let (ends, y) = if sign > 0.0 { left } else { right };
        let (f, r, z) = section(k, ends);
        [[f, y, z], [r, y, z]]
    };
    for k in 0..STEPS {
        let rgb = if k == 0 { edge } else { rgb };
        let ([lf0, lr0], [lf1, lr1]) = (side(k, 1.0), side(k + 1, 1.0));
        let ([rf0, rr0], [rf1, rr1]) = (side(k, -1.0), side(k + 1, -1.0));
        let inside: Point3 = std::array::from_fn(|i| {
            [lf0, lr0, lf1, lr1, rf0, rr0, rf1, rr1]
                .iter()
                .map(|p| p[i])
                .sum::<f64>()
                / 8.0
        });
        b.convex_face(rgb, [lf0, rf0, rf1, lf1], inside);
        b.convex_face(rgb, [lr0, rr0, rr1, lr1], inside);
        b.convex_face(rgb, [lf0, lr0, lr1, lf1], inside);
        b.convex_face(rgb, [rf0, rr0, rr1, rf1], inside);
        if k == 0 {
            b.convex_face(rgb, [lf0, lr0, rr0, rf0], inside);
        }
        if k + 1 == STEPS {
            b.convex_face(rgb, [lf1, lr1, rr1, rf1], inside);
        }
    }
}

/// Cilindro de extremos redondeados (casquetes de un cuarto del radio).
fn capsule(b: &mut Builder, rgb: [u8; 3], from: [f64; 3], to: [f64; 3], r: f64) {
    let d: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
    let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let cap = (r * 0.5).min(length * 0.25);
    let mut profile = vec![(0.0, 0.0)];
    for k in 1..=4 {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 / 4.0;
        profile.push((cap * (1.0 - a.cos()), r * a.sin()));
    }
    for k in (0..4).rev() {
        let a = std::f64::consts::FRAC_PI_2 * k as f64 / 4.0;
        profile.push((length - cap * (1.0 - a.cos()), r * a.sin()));
    }
    lathe(b, rgb, from, d, &profile, 20, PART);
}

/// Tolva de paneles: frontal, barandas con postes y largueros de borde, y
/// portalón con sus bisagras arriba.
fn tipper(
    b: &mut Builder,
    rgb: [u8; 3],
    [x0, x1]: [f64; 2],
    [floor, rim]: [f64; 2],
    outer: f64,
    guard: Option<f64>,
    posts: usize,
) {
    let t = 0.04;
    let proud = 0.03;
    let panel = outer - proud;
    // Frontal (con el protector de la cabina) y portalón.
    let front_top = guard.unwrap_or(rim).max(rim);
    rounded_box(
        b,
        rgb,
        [x0, x0 + t],
        [-outer, outer],
        [floor, front_top],
        0.008,
    );
    rounded_box(
        b,
        rgb,
        [x1 - t, x1],
        [-panel, panel],
        [floor + 0.01, rim],
        0.008,
    );
    for sign in [1.0, -1.0] {
        let y = |a: f64, c: f64| {
            let (p, q) = (sign * a, sign * c);
            [p.min(q), p.max(q)]
        };
        // Baranda: panel, largueros de borde arriba y abajo, y postes.
        rounded_box(
            b,
            rgb,
            [x0 + t, x1 - t],
            y(panel - t, panel),
            [floor, rim - 0.05],
            0.006,
        );
        rounded_box(
            b,
            rgb,
            [x0 + t, x1],
            y(panel - t, outer),
            [rim - 0.06, rim],
            0.01,
        );
        rounded_box(
            b,
            rgb,
            [x0 + t, x1],
            y(panel - t, outer),
            [floor, floor + 0.06],
            0.01,
        );
        let count = posts.max(2);
        for k in 0..count {
            let at = x0 + t + (x1 - x0 - 2.0 * t - 0.06) * (k as f64 + 0.5) / count as f64;
            rounded_box(
                b,
                rgb,
                [at, at + 0.06],
                y(panel, outer - 0.004),
                [floor + 0.06, rim - 0.06],
                0.006,
            );
        }
        // Bisagra del portalón, arriba.
        tube(
            b,
            rgb,
            [x1 - 0.03, sign * (panel - 0.02), rim + 0.02],
            [x1 - 0.03, sign * (panel - 0.12), rim + 0.02],
            0.025,
            12,
        );
    }
}
