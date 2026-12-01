//! Generador 3D dedicado para camiones municipales y de obra:
//! - `ficha-camion-recolector-econic-faun`: recolector FAUN VARIOPRESS 22 m³
//!   sobre Mercedes-Benz Econic 2630 L 6×2/4 ENA. La cabina alta Econic, la
//!   caja, el portón y el alzacontenedores son cascos de su ficha de vehículo
//!   pesado (`[heavy]`, `camion::build`); aquí van el paso de rueda delantero
//!   tras la cabina, los cilindros del portón, el peine y los topes de goma
//!   del alzacontenedores, los estribos traseros y las balizas.
//! - `ficha-camion-mixer-arocs-3236`: hormigonera Liebherr HTM 905 sobre
//!   Mercedes-Benz Arocs 3236 B 8×4/4. La cabina corta ClassicSpace, el
//!   bastidor y sus piezas son de su ficha de vehículo pesado (`[heavy]`,
//!   `camion::build`); aquí van el tambor, el estanque de agua, los soportes,
//!   la tolva, la canaleta, la escalera y los guardabarros.

#![allow(clippy::approx_constant, clippy::too_many_arguments)]

use std::f64::consts::TAU;

use super::{
    casco::{arc_band, emit, lathe, rounded_box, tube, PART},
    geom::{bind_plan_at, loft_rings},
    pesado::Heavy,
    spec::Spec,
    Builder, Ctx, Hub, Point3, WheelPaints,
};

/// Id del recolector FAUN (`build_faun_equipment`).
const ECONIC_FAUN: &str = "ficha-camion-recolector-econic-faun";

/// Id de la hormigonera Arocs (`build_liebherr_mixer`).
const AROCS_MIXER: &str = "ficha-camion-mixer-arocs-3236";

#[derive(Clone, Copy)]
struct UrbanoColors {
    paint: [u8; 3],
    trim: [u8; 3],
    chrome: [u8; 3],
}

impl Default for UrbanoColors {
    fn default() -> Self {
        Self {
            paint: [232, 126, 24],
            trim: [42, 46, 52],
            chrome: [198, 204, 210],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    // Altura de los vértices de la planta.
    let plan_z = (c.h * 0.42).clamp(0.7, 1.6);
    // El recolector FAUN: cabina Econic, caja, portón y alzacontenedores de
    // su ficha de vehículo pesado (`[heavy]`, como los camiones), y su equipo.
    if c.id == ECONIC_FAUN {
        if let Some((spec, heavy)) = spec.and_then(|s| Some((s, s.heavy.as_ref()?))) {
            bind_plan_at(b, c, spec.colors.paint, plan_z);
            let wheels = super::camion::build(b, c, spec, heavy, 0);
            build_faun_equipment(b, c, spec, heavy);
            return wheels;
        }
    }
    // La hormigonera: cabina Arocs, bastidor y piezas de su ficha de vehículo
    // pesado (`[heavy]`), y el mezclador Liebherr.
    if c.id == AROCS_MIXER {
        if let Some((spec, heavy)) = spec.and_then(|s| Some((s, s.heavy.as_ref()?))) {
            bind_plan_at(b, c, spec.colors.paint, plan_z);
            let wheels = super::camion::build(b, c, spec, heavy, 0);
            build_liebherr_mixer(b, c, spec, heavy);
            return wheels;
        }
    }
    let colors = spec.map_or_else(UrbanoColors::default, |s| UrbanoColors {
        paint: s.colors.paint,
        trim: s.colors.trim,
        chrome: s.colors.chrome,
    });

    // Sin su ficha `[heavy]` (que ambos traen siempre), un vehículo de este
    // generador solo conserva la planta.
    bind_plan_at(b, c, colors.paint, plan_z);

    (
        Hub::Steel,
        WheelPaints {
            tyre: colors.trim,
            rim: colors.chrome,
        },
    )
}

// ============================================================================
// 3. MERCEDES-BENZ ECONIC 2630 L 6×2/4 ENA · Recolector FAUN VARIOPRESS 22 m³
//    (10,68 × 2,55 × 3,50 m). La cabina alta, la caja, el portón con su
//    arista inclinada, el alzacontenedores, el bastidor, la toma de aire, el
//    escape, el estanque, la baranda lateral, los guardabarros y los espejos
//    son cascos y piezas de la ficha `[heavy]`. Aquí, en metros desde el
//    frente: el paso de rueda delantero que sigue tras la cabina, los
//    cilindros de apertura del portón, el peine y los topes de goma del
//    alzacontenedores, los estribos traseros plegados y las balizas ámbar.
// ============================================================================
fn build_faun_equipment(b: &mut Builder, c: &Ctx, spec: &Spec, heavy: &Heavy) {
    let col = &spec.colors;
    let (trim, chrome, rubber) = (col.trim, col.chrome, col.taillamp);
    let chassis = heavy.colors.chassis;
    let amber = [236, 190, 112];
    let h = c.h;
    let sides = [1.0_f64, -1.0];
    // Intervalo [a, b] reflejado al lado `s`.
    let ys = |s: f64, a: f64, b: f64| [(s * a).min(s * b), (s * a).max(s * b)];

    // 1. Paso de rueda delantero: la cabina termina sobre la rueda y el
    //    guardabarros sigue tras ella.
    if let Some(front) = c.unit.steer_axle.as_ref().map(|a| a.position) {
        let r = c
            .wheels
            .iter()
            .find(|w| (w.x - front).abs() < 1e-6)
            .map_or(0.538, |w| w.radius);
        for s in sides {
            arc_band(
                b,
                trim,
                (front, r),
                [r + 0.06, r + 0.10],
                ys(s, 0.96, 1.215),
                0.30,
                1.26,
                10,
            );
        }
    }

    // 2. Cilindros de apertura del portón, sobre los costados junto a la
    //    arista inclinada (camisa y vástago).
    for s in sides {
        let y = s * 1.2495;
        tube(b, chassis, [7.20, y, 2.80], [7.66, y, 2.44], 0.025, 12);
        tube(b, chrome, [7.66, y, 2.44], [8.04, y, 2.14], 0.016, 10);
    }

    // 3. Peine del alzacontenedores y topes de goma, más delgados en la punta,
    //    hasta la cola.
    let l = c.l;
    rounded_box(b, amber, [9.58, 9.80], [-0.55, 0.55], [0.48, 0.90], 0.02);
    for s in sides {
        let [y0, y1] = ys(s, 0.57, 0.83);
        let ring =
            |x: f64, z0: f64, z1: f64| vec![[x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]];
        loft_rings(
            b,
            rubber,
            &[ring(10.08, 0.78, 0.97), ring(l, 0.84, 0.91)],
            true,
        );
    }

    // 4. Estribos traseros plegados en las esquinas bajas del portón.
    for s in sides {
        rounded_box(
            b,
            chassis,
            [9.40, 9.52],
            ys(s, 0.93, 1.19),
            [0.40, 0.86],
            0.015,
        );
    }

    // 5. Balizas ámbar: dos sobre el techo de la cabina y dos sobre el
    //    portón, que llegan a la altura de la unidad.
    for s in sides {
        for (x, y, z0, z1) in [(0.55, 0.92, 2.82, 2.93), (9.30, 1.05, 3.43, h)] {
            let r = 0.075;
            lathe(
                b,
                amber,
                [x, s * y, z0],
                [0.0, 0.0, 1.0],
                &[(0.0, r), ((z1 - z0) * 0.75, r), (z1 - z0, r * 0.55)],
                16,
                PART,
            );
        }
    }
}

// ============================================================================
// 4. MERCEDES-BENZ AROCS 3236 B 8×4/4 · Hormigonera Liebherr HTM 905
//    (9,80 × 2,50 × 3,84 m). La cabina corta ClassicSpace, el bastidor y el
//    bastidor auxiliar, los estanques, los espejos, los peldaños, los
//    pilotos, la defensa y los faldones son cascos y piezas de la ficha
//    `[heavy]`. Aquí, en metros desde el frente: el tambor de 16 m³ (cono
//    delantero, virola, cono trasero, cuello y boca, con sus costuras) y su
//    anillo de rodadura, el reductor y su soporte, el estanque de agua
//    transversal tras la cabina, el soporte trasero con sus rodillos, la
//    tolva con su borde de goma, el embudo y la canaleta plegada hasta la
//    cola, la escalera con su plataforma y los guardabarros (el del primer
//    eje sigue tras la cabina; el del tándem es uno solo). La escalera y la
//    canaleta sobresalen del bastidor, que termina 1,0 m detrás del último
//    eje, y la canaleta llega a la cola. El estanque de agua queda 0,44 m
//    detrás de la cabina.
// ============================================================================

/// Grupos de suavizado de las piezas del mezclador: cada tramo del tambor y
/// del estanque de agua lleva el suyo, para que su costura se vea.
const MIXER_GROUP: u32 = 40;

/// Base ortonormal perpendicular a `d` (la misma de `casco::lathe`).
fn mixer_frame(d: Point3) -> (Point3, Point3) {
    let cross = |a: Point3, c: Point3| -> Point3 {
        [
            a[1] * c[2] - a[2] * c[1],
            a[2] * c[0] - a[0] * c[2],
            a[0] * c[1] - a[1] * c[0],
        ]
    };
    let pick = if d[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = cross(d, pick);
    let lu = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = u.map(|c| c / lu);
    (u, cross(d, u))
}

/// Anillo de `sides` puntos de radio `r` a `t` metros sobre el eje unitario
/// `d` que sale de `origin`.
fn mixer_ring(origin: Point3, d: Point3, t: f64, r: f64, sides: usize) -> Vec<Point3> {
    let (u, v) = mixer_frame(d);
    (0..sides)
        .map(|k| {
            let a = TAU * k as f64 / sides as f64;
            let (s, c) = a.sin_cos();
            std::array::from_fn(|i| origin[i] + d[i] * t + (u[i] * c + v[i] * s) * r)
        })
        .collect()
}

/// Cuerpo de revolución como `casco::lathe`, pero con las tapas que se
/// pidan: un tramo que sigue a otro no lleva tapa entre ambos, y la costura
/// entre dos grupos de suavizado queda como línea visible.
fn revolve(
    b: &mut Builder,
    rgb: [u8; 3],
    origin: Point3,
    d: Point3,
    profile: &[(f64, f64)],
    sides: usize,
    group: u32,
    [cap_first, cap_last]: [bool; 2],
) {
    let rings: Vec<Vec<Point3>> = profile
        .iter()
        .map(|&(t, r)| mixer_ring(origin, d, t, r, sides))
        .collect();
    for (w, p) in rings.windows(2).zip(profile.windows(2)) {
        for k in 0..sides {
            let j = (k + 1) % sides;
            let mut quad = vec![w[0][k], w[0][j], w[1][j], w[1][k]];
            if p[1].0 < p[0].0 {
                quad.reverse();
            }
            emit(b, rgb, &quad, &[false; 4], group);
        }
    }
    let (first, last) = (profile[0], profile[profile.len() - 1]);
    if cap_first && first.1 > 1e-9 {
        let mut cap = rings[0].clone();
        if last.0 > first.0 {
            cap.reverse();
        }
        emit(b, rgb, &cap, &vec![false; sides], group + 100);
    }
    if cap_last && last.1 > 1e-9 {
        let mut cap = rings[rings.len() - 1].clone();
        if last.0 < first.0 {
            cap.reverse();
        }
        emit(b, rgb, &cap, &vec![false; sides], group + 100);
    }
}

/// Caja hueca de anillos (`rings`, de abajo arriba o a lo largo de la
/// pieza): sus caras laterales y, si se piden, las tapas de los extremos.
fn shell_of_rings(b: &mut Builder, rgb: [u8; 3], rings: &[Vec<Point3>], group: u32, caps: bool) {
    let centre: Point3 = {
        let n = rings.iter().map(Vec::len).sum::<usize>() as f64;
        let mut c = [0.0; 3];
        for p in rings.iter().flatten() {
            for i in 0..3 {
                c[i] += p[i] / n;
            }
        }
        c
    };
    for w in rings.windows(2) {
        let n = w[0].len();
        for k in 0..n {
            let j = (k + 1) % n;
            let mut quad = vec![w[0][k], w[0][j], w[1][j], w[1][k]];
            if super::facing(&quad, centre) < 0.0 {
                quad.reverse();
            }
            emit(b, rgb, &quad, &[false; 4], group);
        }
    }
    if caps {
        for (k, ring) in [&rings[0], &rings[rings.len() - 1]].into_iter().enumerate() {
            let mut cap = ring.clone();
            if super::facing(&cap, centre) < 0.0 {
                cap.reverse();
            }
            emit(b, rgb, &cap, &vec![false; cap.len()], group + 1 + k as u32);
        }
    }
}

/// Rectángulo de esquinas redondeadas (radio `r`) en x–y a la altura `z`,
/// de `x0` a `x1` y de −`hy` a `hy`, con `n` puntos por esquina.
fn rounded_ring(x0: f64, x1: f64, hy: f64, z: f64, r: f64, n: usize) -> Vec<Point3> {
    let r = r.min((x1 - x0) * 0.45).min(hy * 0.9);
    let corners = [
        (x1 - r, hy - r, 0.0),
        (x0 + r, hy - r, 0.5),
        (x0 + r, -hy + r, 1.0),
        (x1 - r, -hy + r, 1.5),
    ];
    let mut out = Vec::with_capacity(4 * n);
    for (cx, cy, start) in corners {
        for k in 0..n {
            let a = std::f64::consts::PI * (start + 0.5 * k as f64 / (n - 1) as f64);
            out.push([cx + r * a.cos(), cy + r * a.sin(), z]);
        }
    }
    out
}

fn build_liebherr_mixer(b: &mut Builder, c: &Ctx, spec: &Spec, heavy: &Heavy) {
    let (l, h) = (c.l, c.h);
    let cargo = heavy.colors.cargo;
    let chassis = heavy.colors.chassis;
    let metal = heavy.colors.metal;
    let trim = spec.colors.trim;
    let sides = [1.0_f64, -1.0];
    // Intervalo [a, b] reflejado al lado `s`.
    let ys = |s: f64, a: f64, b: f64| [(s * a).min(s * b), (s * a).max(s * b)];
    // Cara superior del bastidor auxiliar del mezclador (pieza `bastidor`).
    let frame_top = 1.27;

    // 1. Tambor: eje inclinado 8° que sube hacia la cola; su anillo de
    //    rodadura, al fin del cono trasero y cerca de la boca, es lo más alto
    //    y llega a la altura de la unidad.
    let tilt = 8f64.to_radians();
    let (st, ct) = tilt.sin_cos();
    let d = [ct, 0.0, st];
    let sections: [&[(f64, f64)]; 5] = [
        &[
            (0.0, 0.62),
            (0.12, 0.76),
            (0.30, 0.90),
            (0.55, 1.03),
            (0.80, 1.115),
            (1.0, 1.16),
        ],
        &[(1.0, 1.16), (2.0, 1.16)],
        &[(2.0, 1.16), (4.85, 0.74)],
        &[(4.85, 0.74), (5.10, 0.72)],
        &[(5.10, 0.72), (5.65, 0.50)],
    ];
    let ring = [(4.88, 0.79), (5.06, 0.79)];
    let reach = sections
        .iter()
        .flat_map(|s| s.iter())
        .chain(&ring)
        .map(|&(t, r)| t * st + r * ct)
        .fold(f64::MIN, f64::max);
    let x0 = 2.80;
    let origin = [x0, 0.0, h - reach];
    let on_axis = |t: f64| -> Point3 { std::array::from_fn(|i| origin[i] + d[i] * t) };
    for (k, profile) in sections.iter().enumerate() {
        revolve(
            b,
            cargo,
            origin,
            d,
            profile,
            32,
            MIXER_GROUP + k as u32,
            [k == 0, false],
        );
    }
    // Boca de descarga, oscura, apenas dentro del cuello.
    let mouth = mixer_ring(origin, d, 5.64, 0.495, 32);
    emit(b, trim, &mouth, &[false; 32], MIXER_GROUP + 10);
    // Anillo de rodadura sobre el fin del cono trasero.
    revolve(
        b,
        metal,
        origin,
        d,
        &ring,
        32,
        MIXER_GROUP + 11,
        [true, true],
    );

    // 2. Reductor en la tapa delantera y su soporte sobre el bastidor
    //    auxiliar.
    revolve(
        b,
        chassis,
        origin,
        d,
        &[(-0.34, 0.20), (-0.30, 0.26), (-0.04, 0.26), (0.0, 0.34)],
        24,
        MIXER_GROUP + 12,
        [true, true],
    );
    rounded_box(
        b,
        cargo,
        [2.44, 2.74],
        [-0.40, 0.40],
        [frame_top, 2.16],
        0.04,
    );

    // 3. Estanque de agua transversal tras la cabina, con sus casquetes y
    //    zunchos.
    // Su cara delantera, a 1,620 + 0,44 = 2,06 m del frente.
    let (tx, tz, tr) = (2.35, 2.88, 0.29);
    let tank_origin = [tx, -1.0, tz];
    let across = [0.0, 1.0, 0.0];
    let dome = |from: f64, to: f64| -> Vec<(f64, f64)> {
        (0..=5)
            .map(|k| {
                let a = std::f64::consts::FRAC_PI_2 * k as f64 / 5.0;
                let t = from + (to - from) * (1.0 - a.cos());
                (t, tr * a.sin())
            })
            .collect()
    };
    revolve(
        b,
        cargo,
        tank_origin,
        across,
        &dome(0.0, 0.20),
        24,
        MIXER_GROUP + 13,
        [false, false],
    );
    revolve(
        b,
        cargo,
        tank_origin,
        across,
        &[(0.20, tr), (1.80, tr)],
        24,
        MIXER_GROUP + 14,
        [false, false],
    );
    revolve(
        b,
        cargo,
        tank_origin,
        across,
        &dome(2.0, 1.80),
        24,
        MIXER_GROUP + 15,
        [false, false],
    );
    for y in [0.40, 1.60] {
        revolve(
            b,
            chassis,
            tank_origin,
            across,
            &[(y - 0.03, tr + 0.012), (y + 0.03, tr + 0.012)],
            24,
            MIXER_GROUP + 16,
            [true, true],
        );
    }
    // Silla del estanque sobre el soporte del reductor.
    rounded_box(
        b,
        cargo,
        [2.26, 2.46],
        [-0.34, 0.34],
        [2.16, tz - 0.20],
        0.03,
    );

    // 4. Soporte trasero: dos patas en A por lado hasta los rodillos que
    //    cargan el anillo de rodadura, y dos postes hasta la tolva.
    let ring_t = 4.97;
    let lean = 38f64.to_radians();
    for s in sides {
        let out = [st * lean.cos(), s * lean.sin(), -ct * lean.cos()];
        let centre: Point3 = std::array::from_fn(|i| on_axis(ring_t)[i] + out[i] * 0.90);
        let half_width: Point3 = d.map(|v| v * 0.06);
        revolve(
            b,
            metal,
            std::array::from_fn(|i| centre[i] - half_width[i]),
            d,
            &[(0.0, 0.11), (0.12, 0.11)],
            16,
            MIXER_GROUP + 17,
            [true, true],
        );
        for foot in [centre[0] - 0.45, centre[0] + 0.45] {
            tube(
                b,
                cargo,
                [foot, s * 0.40, frame_top],
                [centre[0], centre[1] - s * 0.07, centre[2] - 0.08],
                0.065,
                12,
            );
        }
        tube(
            b,
            cargo,
            [8.46, s * 0.45, frame_top],
            [8.46, s * 0.45, 3.62],
            0.05,
            12,
        );
    }
    let feet = on_axis(ring_t)[0];
    rounded_box(
        b,
        cargo,
        [feet - 0.55, 8.52],
        [-0.42, 0.42],
        [frame_top, frame_top + 0.08],
        0.0,
    );

    // 5. Tolva de carga sobre la boca, con su borde de goma y su fondo
    //    oscuro.
    let mouth_c = on_axis(5.65);
    let hopper = [
        rounded_ring(mouth_c[0] - 0.12, mouth_c[0] + 0.20, 0.28, 3.25, 0.08, 4),
        rounded_ring(
            mouth_c[0] - 0.30,
            mouth_c[0] + 0.56,
            0.56,
            h - 0.065,
            0.12,
            4,
        ),
        rounded_ring(
            mouth_c[0] - 0.32,
            mouth_c[0] + 0.58,
            0.58,
            h - 0.025,
            0.12,
            4,
        ),
    ];
    shell_of_rings(b, cargo, &hopper[..2], MIXER_GROUP + 18, false);
    shell_of_rings(b, trim, &hopper[1..], MIXER_GROUP + 20, false);
    let inside = rounded_ring(
        mouth_c[0] - 0.30,
        mouth_c[0] + 0.56,
        0.56,
        h - 0.045,
        0.12,
        4,
    );
    emit(
        b,
        trim,
        &inside,
        &vec![false; inside.len()],
        MIXER_GROUP + 22,
    );
    let mut bottom = hopper[0].clone();
    bottom.reverse();
    emit(
        b,
        cargo,
        &bottom,
        &vec![false; bottom.len()],
        MIXER_GROUP + 23,
    );

    // 6. Embudo bajo la boca y canaleta plegada hacia atrás hasta la cola.
    let funnel = [
        rounded_ring(mouth_c[0] - 0.02, mouth_c[0] + 0.46, 0.40, 2.80, 0.06, 3),
        rounded_ring(mouth_c[0] + 0.10, mouth_c[0] + 0.36, 0.22, 2.36, 0.04, 3),
    ];
    shell_of_rings(b, cargo, &funnel, MIXER_GROUP + 24, true);
    let pivot = (mouth_c[0] + 0.23, 2.36);
    let section = |x: f64, z: f64| -> Vec<Point3> {
        [
            (-0.22, 0.0),
            (-0.22, -0.20),
            (0.22, -0.20),
            (0.22, 0.0),
            (0.19, 0.0),
            (0.19, -0.17),
            (-0.19, -0.17),
            (-0.19, 0.0),
        ]
        .iter()
        .map(|&(y, dz)| [x, y, z + dz])
        .collect()
    };
    let chute = [section(pivot.0, pivot.1), section(l, 1.55)];
    shell_of_rings(b, cargo, &chute, MIXER_GROUP + 28, true);

    // 7. Escalera trasera a la izquierda de la tolva, plataforma y baranda.
    let lx = l - 0.34;
    for y in [0.62, 0.96] {
        tube(b, metal, [lx, y, frame_top], [lx, y, 3.50], 0.022, 10);
    }
    let mut z = 1.55;
    while z < 3.40 {
        tube(b, metal, [lx, 0.62, z], [lx, 0.96, z], 0.016, 8);
        z += 0.30;
    }
    rounded_box(
        b,
        metal,
        [lx - 0.32, lx + 0.06],
        [0.62, 1.00],
        [3.20, 3.24],
        0.0,
    );
    for x in [lx - 0.30, lx + 0.02] {
        tube(b, metal, [x, 0.98, 3.24], [x, 0.98, 3.76], 0.018, 8);
    }
    tube(
        b,
        metal,
        [lx - 0.30, 0.98, 3.76],
        [lx + 0.02, 0.98, 3.76],
        0.018,
        8,
    );

    // 8. Guardabarros: el del primer eje sigue tras la cabina; el del
    //    segundo eje es un arco, y el del tándem, uno solo con su tramo
    //    recto entre las ruedas.
    let axles: Vec<(f64, f64)> = {
        let mut v: Vec<(f64, f64)> = c
            .wheels
            .iter()
            .filter(|w| w.left + w.right > 0.0)
            .map(|w| (w.x, w.radius))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-6);
        v
    };
    if let [(x1, r1), (x2, r2), (x3, r3), (x4, r4)] = axles[..] {
        for s in sides {
            arc_band(
                b,
                trim,
                (x1, r1),
                [r1 + 0.05, r1 + 0.14],
                ys(s, 0.96, 1.20),
                0.30,
                1.40,
                8,
            );
            arc_band(
                b,
                trim,
                (x2, r2),
                [r2 + 0.05, r2 + 0.14],
                ys(s, 0.86, 1.25),
                0.26,
                2.88,
                16,
            );
            let half_pi = std::f64::consts::FRAC_PI_2;
            arc_band(
                b,
                trim,
                (x3, r3),
                [r3 + 0.05, r3 + 0.14],
                ys(s, 0.53, 1.25),
                half_pi,
                2.88,
                10,
            );
            arc_band(
                b,
                trim,
                (x4, r4),
                [r4 + 0.05, r4 + 0.14],
                ys(s, 0.53, 1.25),
                0.26,
                half_pi,
                10,
            );
            let top = r3 + r3.max(r4) + 0.05;
            rounded_box(b, trim, [x3, x4], ys(s, 0.53, 1.25), [top, top + 0.09], 0.0);
        }
    }
}
