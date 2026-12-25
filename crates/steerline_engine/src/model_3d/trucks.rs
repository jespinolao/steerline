//! Camiones, tolvas, tractos y semirremolques.

use super::{
    bodies::{boxed, corner_mirrors, profile, ramp, within},
    geom::lerp,
    loft::{Cell, Side},
    Body, Builder, Ctx, Outline, Wheel, BLACK, GLASS, HEADLAMP, RIM, TAILLAMP, WHITE,
};

const BOX: [u8; 3] = [226, 229, 232];
const CAB: [u8; 3] = [46, 94, 156];
const TRAY: [u8; 3] = [221, 132, 48];

/// Camión rígido, tolva o tracto: cabina adelantada y, detrás, la caja, la
/// tolva o el chasis con la quinta rueda.
pub(super) fn rigid(b: &mut Builder, c: &Ctx, body: Body) {
    let (l, h, half) = (c.l, c.h, c.half());
    let paint = if body == Body::Tipper { WHITE } else { CAB };
    b.mesh(paint);
    // Un contorno propio (con chaflán) no separa la cabina: se corta.
    let (cab, rest) = match &c.bodies[..] {
        [cab, rest, ..] => (cab.clone(), Some(rest.clone())),
        [main] => {
            let at = (2.3_f64).min(0.4 * l);
            (main.clip(main.from, at), Some(main.clip(at, main.to)))
        }
        [] => return,
    };
    let hc = if body == Body::Truck { 0.78 * h } else { h };
    cab_body(b, c, &cab, body, hc, paint);
    let Some(rest) = rest else { return };
    let rear_wheels: Vec<Wheel> = c.wheels.iter().copied().filter(|w| w.x > cab.to).collect();
    match body {
        Body::Tipper => {
            let floor = 0.47 * h;
            tray(b, c, &rest, floor, 0.84 * h);
            b.cuboid(
                BLACK,
                [rest.from + 0.05, l - 0.10],
                [-0.40 * half, 0.40 * half],
                [0.27 * h, floor + 0.01],
            );
            taillamps(b, l, half, floor - 0.13, floor - 0.04);
            fenders(b, half, &rear_wheels, floor - 0.02);
        }
        Body::Truck => {
            // La caja va sobre las ruedas, también con un neumático alto,
            // mientras quede alto para ella.
            let tyres = rear_wheels.iter().map(|w| 2.0 * w.radius + 0.10);
            let floor = tyres.fold(0.31 * h, f64::max).min(0.6 * h);
            cargo_box(b, &rest, floor, h);
            chassis(b, c, [cab.to - 0.10, l - 0.25], floor, &rear_wheels, cab.to);
        }
        _ => tractor_deck(b, c, &cab, &rest, &rear_wheels),
    }
}

fn cab_body(b: &mut Builder, c: &Ctx, cab: &Outline, body: Body, hc: f64, paint: [u8; 3]) {
    let half = c.half();
    let (w0, w1) = match body {
        Body::Tipper => (0.56, 0.86),
        Body::Truck => (0.53, 0.82),
        _ => (0.46, 0.69),
    };
    let (w0, w1) = (w0 * hc, w1 * hc);
    let length = cab.to - cab.from;
    let levels = [
        (0.97, 0.0),
        (0.99, 0.0),
        (1.0, 0.22 * hc),
        (1.0, 0.31 * hc),
        (1.0, w0),
        (0.985, w1),
        (0.955, w1 + 0.05 * hc),
        // Borde del techo redondeado.
        (0.925, 0.95 * hc),
        (0.89, 0.985 * hc),
        (0.5, 0.997 * hc),
        (0.0, hc),
    ];
    let tall = body == Body::Tractor;
    let front = [
        (cab.from, w0),
        (cab.from + 0.20, w1),
        (cab.from + 0.30, w1 + 0.05 * hc),
        (
            cab.from + if tall { 0.95_f64 } else { 0.42 }.min(length * 0.6),
            hc,
        ),
    ];
    let rake = cab.from + 0.20;
    let section = |x: f64| {
        let sill = c.sill(x, 0.14 * hc).min(w0 - 0.06 * hc);
        boxed(&levels, sill, 0.03 * hc, profile(&front, x))
    };
    let door = cab.from + (0.62 * length).min(length - 0.25);
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        let (x, u) = (cell.x, cell.u.abs());
        match cell.side {
            Side::Bottom => BLACK,
            Side::Front => match cell.edge {
                0 | 1 => BLACK,
                2 if u > 0.62 => HEADLAMP,
                3 if u < 0.58 => BLACK,
                _ => paint,
            },
            Side::Rear => paint,
            Side::Left | Side::Right => match cell.edge {
                0 | 1 => BLACK,
                2..=4 if within(x, door + 0.03, door + 0.05) => BLACK,
                4 if x < door => GLASS,
                5..=7 => paint,
                8 | 9 if x < rake && cell.z < w1 + 0.01 => GLASS,
                _ => paint,
            },
        }
    };
    let mut breaks = c.arch_breaks();
    breaks.extend(front.iter().map(|p| p.0));
    breaks.extend((1..5).map(|i| cab.from + 0.2 * f64::from(i) / 5.0));
    breaks.extend([door, door + 0.03, door + 0.05]);
    let columns = [-1.0, -0.8, -0.62, -0.58, 0.58, 0.62, 0.8, 1.0];
    b.loft(cab, &breaks, &columns, section, paint_cell);
    corner_mirrors(
        b,
        half,
        [cab.from, cab.from + 0.10],
        [w0 + 0.05 * hc, w1 - 0.08 * hc],
        0.32,
    );
}

/// Caja cerrada de carga, del piso `floor` a la altura `top`.
fn cargo_box(b: &mut Builder, outline: &Outline, floor: f64, top: f64) {
    let levels = [
        (0.985, floor),
        (1.0, floor + 0.05 * top),
        (1.0, top - 0.035 * top),
        (0.985, top),
        (0.0, top),
    ];
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        let u = cell.u.abs();
        match cell.side {
            Side::Bottom => BLACK,
            Side::Rear => match cell.edge {
                0 | 2 => RIM,
                _ if u > 0.965 => RIM,
                _ if u < 0.012 => BLACK,
                _ if within(u, 0.47, 0.50) => RIM,
                _ => BOX,
            },
            Side::Front => BOX,
            Side::Left | Side::Right => match cell.edge {
                0 | 2 => RIM,
                _ => BOX,
            },
        }
    };
    let columns = [
        -1.0, -0.965, -0.50, -0.47, -0.012, 0.012, 0.47, 0.50, 0.965, 1.0,
    ];
    b.loft(outline, &[], &columns, |_| levels.to_vec(), paint_cell);
}

/// Bastidor bajo la caja, parachoques trasero, focos, tapabarros y
/// barandas laterales.
fn chassis(b: &mut Builder, c: &Ctx, x: [f64; 2], floor: f64, rear: &[Wheel], cab_end: f64) {
    let (l, half) = (c.l, c.half());
    b.cuboid(BLACK, x, [-0.40 * half, 0.40 * half], [floor - 0.22, floor]);
    underride(b, l, half, floor);
    fenders(b, half, rear, floor - 0.02);
    // Barandas laterales entre la cabina y las ruedas traseras.
    let axles = c.axles();
    if let (Some(first), Some(last)) = (axles.first(), rear.first()) {
        let from = (first.x + first.reach() + 0.15).max(cab_end + 0.15);
        let to = last.x - last.reach() - 0.15;
        if to - from > 0.6 {
            for sign in [1.0, -1.0] {
                let (p, q) = (sign * (half - 0.06), sign * (half - 0.02));
                for z in [0.40, 0.62] {
                    b.cuboid(BLACK, [from, to], [p.min(q), p.max(q)], [z, z + 0.06]);
                }
            }
        }
    }
}

fn underride(b: &mut Builder, l: f64, half: f64, floor: f64) {
    b.cuboid(
        BLACK,
        [l - 0.18, l - 0.10],
        [-0.90 * half, 0.90 * half],
        [0.42, 0.54],
    );
    for sign in [1.0, -1.0] {
        let (p, q) = (sign * 0.30 * half, sign * 0.36 * half);
        b.cuboid(
            BLACK,
            [l - 0.17, l - 0.11],
            [p.min(q), p.max(q)],
            [0.54, floor],
        );
    }
    taillamps(b, l, half, floor - 0.12, floor - 0.03);
}

fn taillamps(b: &mut Builder, l: f64, half: f64, low: f64, high: f64) {
    for sign in [1.0, -1.0] {
        let (p, q) = (sign * 0.62 * half, sign * 0.86 * half);
        b.cuboid(TAILLAMP, [l - 0.06, l], [p.min(q), p.max(q)], [low, high]);
    }
}

/// Tapabarros sobre las ruedas traseras, dentro del ancho de la unidad, y
/// los faldones detrás del último eje.
fn fenders(b: &mut Builder, half: f64, rear: &[Wheel], ceiling: f64) {
    for side in [1.0, -1.0] {
        let group: Vec<&Wheel> = rear
            .iter()
            .filter(|w| (w.left + w.right) * side > 0.0)
            .collect();
        let (Some(first), Some(last)) = (
            group.iter().min_by(|a, b| a.x.total_cmp(&b.x)),
            group.iter().max_by(|a, b| a.x.total_cmp(&b.x)),
        ) else {
            continue;
        };
        let y = [first.left.max(-half), first.right.min(half)];
        let top = (first.radius * 2.0 + 0.07).min(ceiling);
        b.cuboid(
            BLACK,
            [first.x - first.radius - 0.08, last.x + last.radius + 0.08],
            y,
            [top - 0.03, top],
        );
        let flap = last.x + last.radius + 0.12;
        b.cuboid(BLACK, [flap, flap + 0.02], y, [0.18, top - 0.03]);
    }
}

/// Tolva abierta: piso, paredes y portalón, con nervaduras.
fn tray(b: &mut Builder, c: &Ctx, outline: &Outline, floor: f64, rim: f64) {
    let (from, to) = (outline.from, outline.to);
    let inside = floor + 0.06 * c.h;
    let depth = |x: f64| ramp(x, from + 0.05, from + 0.08).min(1.0 - ramp(x, to - 0.08, to - 0.05));
    let section = |x: f64| {
        let bottom = rim - depth(x) * (rim - inside);
        vec![
            (0.97, floor),
            (1.0, floor + 0.04 * c.h),
            (1.0, rim),
            (0.90, rim),
            (0.90, bottom),
            (0.0, bottom),
        ]
    };
    let ribs: Vec<f64> = [0.21, 0.42, 0.63, 0.84].map(|n| lerp(from, to, n)).to_vec();
    let paint_cell = |cell: &Cell| -> [u8; 3] {
        match cell.side {
            Side::Bottom => BLACK,
            Side::Front | Side::Rear => TRAY,
            Side::Left | Side::Right => match cell.edge {
                0 => BLACK,
                1 if ribs.iter().any(|&r| (cell.x - r).abs() < 0.03) => BLACK,
                3 | 4 if cell.z < rim - 0.01 => BLACK,
                _ => TRAY,
            },
        }
    };
    let mut breaks = vec![from + 0.05, from + 0.08, to - 0.08, to - 0.05];
    breaks.extend(ribs.iter().flat_map(|&r| [r - 0.03, r + 0.03]));
    b.loft(outline, &breaks, &[-1.0, 1.0], section, paint_cell);
}

fn tractor_deck(b: &mut Builder, c: &Ctx, cab: &Outline, frame: &Outline, rear: &[Wheel]) {
    let (l, h, half) = (c.l, c.h, c.half());
    let top = 0.285 * h;
    b.loft(
        frame,
        &[],
        &[-1.0, -0.55, 0.55, 1.0],
        |_| {
            vec![
                (0.85, 0.20 * h),
                (1.0, 0.215 * h),
                (1.0, 0.275 * h),
                (0.95, top),
                (0.0, top),
            ]
        },
        |cell| {
            if cell.side == Side::Rear && cell.edge == 1 && cell.u.abs() > 0.55 {
                TAILLAMP
            } else {
                BLACK
            }
        },
    );
    // Quinta rueda sobre el enganche. En un tracto propio más corto que la
    // cabina más el plato, queda a 0,5 m de la cola aunque pise la cabina
    // (`clamp` fallaría con los límites cruzados).
    let hitch = (c.unit.rear_axle.position + c.unit.hitch_from_rear_axle.unwrap_or(0.0))
        .max(frame.from + 0.5)
        .min(l - 0.5);
    let radius = (0.45_f64).min(0.5 * half);
    b.cylinder_z(RIM, (hitch, 0.0), [top - 0.01, top + 0.03], radius, 16);
    // Estanques de combustible en los rectángulos laterales de la planta.
    for tank in c
        .details
        .iter()
        .filter(|d| d.points.iter().all(|p| p.1.abs() >= 0.5 * half - 1e-9))
    {
        let (low, high) = tank.span_at((tank.from + tank.to) * 0.5);
        let radius = ((high - low) * 0.5).min(0.30);
        let centre = (low + high) * 0.5;
        b.cylinder_x(
            RIM,
            [tank.from, tank.to],
            (centre, 0.13 * h + 0.06),
            (radius, radius * 1.4),
            12,
        );
    }
    // Escapes verticales tras la cabina.
    for sign in [1.0, -1.0] {
        b.cylinder_z(
            RIM,
            (cab.to + 0.12, sign * 0.62 * half),
            [top, 0.80 * h],
            0.07,
            10,
        );
    }
    fenders(b, half, rear, top - 0.01);
}

pub(super) fn trailer(b: &mut Builder, c: &Ctx) {
    let (l, h, half) = (c.l, c.h, c.half());
    b.mesh(BOX);
    let main = &c.bodies[0];
    // Una carga sobre dos soportes: sin chasis, patas ni ruedas.
    if c.unit.is_load() {
        cargo_box(b, main, 0.45 * h, h);
        return;
    }
    // El remolque que la lleva: su bastidor y el soporte donde ella gira.
    if c.under_load {
        cargo_box(b, main, 0.40 * h, 0.55 * h);
        let bunk = c.unit.front_overhang;
        b.cuboid(
            BLACK,
            [(bunk - 0.1).max(0.0), (bunk + 0.1).min(l)],
            [-half, half],
            [0.55 * h, h],
        );
        return;
    }
    let floor = 0.31 * h;
    cargo_box(b, main, floor, h);
    b.cuboid(
        BLACK,
        [0.2, l - 0.25],
        [-0.40 * half, 0.40 * half],
        [floor - 0.22, floor],
    );
    // Patas de apoyo detrás del pivote.
    let legs = (c.unit.front_overhang + 1.6).min(0.4 * l);
    for sign in [1.0, -1.0] {
        let y = |a: f64, b: f64| {
            let (p, q) = (sign * a * half, sign * b * half);
            [p.min(q), p.max(q)]
        };
        b.cuboid(
            BLACK,
            [legs, legs + 0.12],
            y(0.36, 0.46),
            [0.14, floor - 0.20],
        );
        b.cuboid(
            BLACK,
            [legs - 0.06, legs + 0.18],
            y(0.33, 0.49),
            [0.10, 0.14],
        );
    }
    b.cuboid(
        BLACK,
        [legs + 0.03, legs + 0.09],
        [-0.36 * half, 0.36 * half],
        [0.42 * floor, 0.47 * floor],
    );
    underride(b, l, half, floor);
    let rear: Vec<Wheel> = c.wheels.clone();
    let flap_only: Vec<Wheel> = rear;
    for side in [1.0, -1.0] {
        if let Some(last) = flap_only
            .iter()
            .filter(|w| (w.left + w.right) * side > 0.0)
            .max_by(|a, b| a.x.total_cmp(&b.x))
        {
            let flap = last.x + last.radius + 0.12;
            if flap + 0.02 < l - 0.2 {
                let y = [last.left.max(-half), last.right.min(half)];
                b.cuboid(BLACK, [flap, flap + 0.02], y, [0.18, last.radius * 2.0]);
            }
        }
    }
}
