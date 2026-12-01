//! Generador 3D dedicado para vehículos de emergencia urbana. La ambulancia
//! Sprinter 419 CDI L3H2 no pasa por aquí: es un furgón de techo alto con su
//! ficha de forma de caja (`shell`).
//! - `ficha-bomberos-rosenbauer-l32a-xs`: carro escala Rosenbauer L32A-XS de
//!   32 m sobre Mercedes-Benz Econic 2635 L 6×2/4 ENA. La cabina baja y los
//!   cofres de persiana son cascos de su ficha de vehículo pesado (`[heavy]`,
//!   `camion::build`); aquí van la cesta HR-MF 500 sobre la cabina, el brazo
//!   articulado, la escala de cinco tramos en celosía, la torreta con sus
//!   cilindros, los estabilizadores, los espejos Econic y las balizas.

#![allow(clippy::approx_constant, clippy::too_many_arguments)]

use super::{
    casco::{arc_band, lathe, rounded_box, tube, PART},
    geom::bind_plan_at,
    pesado::Heavy,
    spec::Spec,
    Builder, Ctx, Hub, WheelPaints,
};

/// Id del carro escala (`build_rosenbauer_l32a_xs`).
const ROSENBAUER: &str = "ficha-bomberos-rosenbauer-l32a-xs";

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    // La escala Rosenbauer: cabina Econic y cofres de su ficha de vehículo
    // pesado (`[heavy]`, como los camiones), y encima su equipo de escala.
    if c.id == ROSENBAUER {
        if let Some((spec, heavy)) = spec.and_then(|s| Some((s, s.heavy.as_ref()?))) {
            bind_plan_at(b, c, spec.colors.paint, (c.h * 0.45).clamp(0.6, 1.5));
            let wheels = super::camion::build(b, c, spec, heavy, 0);
            build_rosenbauer_l32a_xs(b, c, spec, heavy);
            return wheels;
        }
    }
    // Sin su ficha de vehículo pesado (una ficha de tiempo de ejecución sin
    // `[heavy]`): el camión rígido genérico.
    super::trucks::rigid(b, c, super::Body::Truck);
    (
        Hub::Steel,
        WheelPaints {
            tyre: super::BLACK,
            rim: super::RIM,
        },
    )
}

// ============================================================================
// CABINA COMPARTIDA MERCEDES-BENZ ECONIC LOW-ENTRY (02_rosenbauer_l32a & 03_recolector_econic)
// - Puerta de conductor izquierda (+Y) con costura, manilla, escalón y gran cristal
// - Puerta plegable acristalada de piso bajo a la derecha (-Y) de z = 0,44 a 2,34 m!
// - Parrilla trapezoidal Econic de lamas, faros integrados en parachoques y espejos dobles.
// ============================================================================
// ============================================================================
// 2. ROSENBAUER L32A-XS sobre MB Econic 2635 L 6×2/4 ENA (10,350 × 2,500 × 3,300 m)
//    La cabina baja (frente a 1,200 m, 2,28 m de largo, techo a 2,38 m) y los
//    cofres son cascos de la ficha `[heavy]`. Aquí, en metros desde el frente:
//    la cesta HR-MF 500 sobre la cabina (x = 0 .. 1,30, sobresale 1,20 m), el
//    brazo articulado, la escala de cinco tramos en celosía de aluminio
//    (x = 1,40 .. 10,18), su apoyo tras la cabina, la torreta sobre el eje de
//    arrastre con sus dos cilindros, el puesto de mando, los estabilizadores
//    en H, los espejos Econic y las balizas azules.
// ============================================================================
fn build_rosenbauer_l32a_xs(b: &mut Builder, c: &Ctx, spec: &Spec, heavy: &Heavy) {
    let col = &spec.colors;
    let red = col.paint;
    let white = col.livery.unwrap_or([236, 238, 238]);
    let (trim, chrome, headlamp) = (col.trim, col.chrome, col.headlamp);
    let (metal, chassis) = (heavy.colors.metal, heavy.colors.chassis);
    let beacon = [112, 150, 210];
    let h = c.h;
    let sides = [1.0_f64, -1.0];
    // Intervalo [a, b] reflejado al lado `s`.
    let ys = |s: f64, a: f64, b: f64| [(s * a).min(s * b), (s * a).max(s * b)];

    // 1. Espejos Econic: cabezal vertical ante el pilar delantero, con dos
    //    brazos hasta la cabina, dentro del ancho.
    for s in sides {
        rounded_box(
            b,
            trim,
            [1.13, 1.23],
            ys(s, 1.13, 1.245),
            [1.52, 2.08],
            0.03,
        );
        tube(
            b,
            trim,
            [1.19, s * 1.19, 2.02],
            [1.30, s * 1.12, 2.14],
            0.016,
            8,
        );
        tube(
            b,
            trim,
            [1.19, s * 1.19, 1.58],
            [1.27, s * 1.15, 1.48],
            0.016,
            8,
        );
    }
    // Destelladores azules en el frontal y balizas sobre el techo de la cabina.
    for s in sides {
        b.cuboid(beacon, [1.188, 1.212], ys(s, 0.30, 0.44), [0.98, 1.04]);
        b.cuboid(beacon, [1.50, 1.78], ys(s, 0.66, 1.06), [2.33, 2.47]);
    }

    // 2. Guardabarros del eje delantero, que sigue tras la cabina.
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
                ys(s, 0.93, 1.21),
                0.30,
                1.40,
                10,
            );
        }
    }

    // Persianas de aluminio del armario y de los cofres: marco oscuro y
    // lamas apiladas (cada junta, una línea), con la barra de apertura
    // abajo, hasta el ancho del vehículo, 2 cm por fuera de sus cascos.
    let half = c.half();
    let face = 0.984 * half;
    for s in sides {
        for (x0, x1, z0, z1, slats) in [
            (3.76, 4.54, 0.50, 2.23, 8),
            (4.66, 6.26, 0.50, 1.55, 5),
            (6.38, 8.98, 1.25, 1.55, 2),
            (9.14, 10.23, 0.50, 1.55, 5),
        ] {
            b.cuboid(
                trim,
                [x0 - 0.015, x1 + 0.015],
                ys(s, face - 0.01, half - 0.008),
                [z0 - 0.015, z1 + 0.015],
            );
            // Barra de apertura abajo y, sobre ella, las lamas.
            let bar = z0 + 0.06;
            b.cuboid(trim, [x0, x1], ys(s, half - 0.008, half), [z0, bar]);
            let step = (z1 - bar) / f64::from(slats);
            for k in 0..slats {
                let za = bar + f64::from(k) * step;
                b.cuboid(metal, [x0, x1], ys(s, half - 0.008, half), [za, za + step]);
            }
        }
    }

    // 3. Apoyo de la escala sobre el armario delantero.
    for s in sides {
        b.cuboid(trim, [3.82, 4.06], ys(s, 0.30, 0.50), [2.28, 2.47]);
    }
    b.cuboid(trim, [3.84, 4.04], [-0.50, 0.50], [2.41, 2.47]);

    // 4. Escala de cinco tramos plegada: el tramo exterior en celosía
    //    (largueros, montantes y diagonales), el interior asomando, y los
    //    peldaños; el talón rojo sobre el cojinete de la torreta.
    let (xa, xb) = (1.40, 10.18);
    let (z0, z1) = (2.47, 3.04);
    let bays = 14;
    let pitch = (xb - xa - 0.20) / f64::from(bays);
    for s in sides {
        // Larguero inferior y pasamanos del tramo exterior.
        b.cuboid(metal, [xa, xb], ys(s, 0.46, 0.55), [z0, z0 + 0.11]);
        b.cuboid(
            metal,
            [xa + 0.05, xb - 0.05],
            ys(s, 0.475, 0.535),
            [z1 - 0.06, z1],
        );
        // Tramos interiores.
        b.cuboid(
            metal,
            [xa + 0.10, xb - 0.45],
            ys(s, 0.36, 0.44),
            [z0 + 0.05, z0 + 0.15],
        );
        b.cuboid(
            metal,
            [xa + 0.10, xb - 0.45],
            ys(s, 0.37, 0.43),
            [z1 - 0.16, z1 - 0.11],
        );
        for k in 0..=bays {
            let x = xa + 0.10 + f64::from(k) * pitch;
            b.cuboid(
                metal,
                [x - 0.025, x + 0.025],
                ys(s, 0.48, 0.53),
                [z0 + 0.11, z1 - 0.06],
            );
            if k < bays {
                let (lo, hi) = if k % 2 == 0 {
                    (x, x + pitch)
                } else {
                    (x + pitch, x)
                };
                tube(
                    b,
                    metal,
                    [lo + 0.02, s * 0.505, z0 + 0.12],
                    [hi - 0.02, s * 0.505, z1 - 0.07],
                    0.016,
                    6,
                );
            }
        }
        // Talón de la escala: tapas rojas sobre el cojinete.
        b.cuboid(red, [9.60, xb], ys(s, 0.55, 0.60), [z0, z0 + 0.32]);
    }
    let rungs = 20;
    for k in 0..rungs {
        let x = 1.65 + f64::from(k) * (9.90 - 1.65) / f64::from(rungs - 1);
        b.cuboid(
            metal,
            [x - 0.02, x + 0.02],
            [-0.46, 0.46],
            [z0 + 0.05, z0 + 0.09],
        );
    }

    // 5. Cesta HR-MF 500: piso, paneles blancos con galones rojos al frente,
    //    pasamanos y montantes de aluminio (su borde superior da la altura
    //    total), focos de rescate y el brazo articulado hasta la escala.
    let (cz0, cz1) = (2.42, h);
    b.cuboid(trim, [0.0, 1.30], [-0.90, 0.90], [cz0, cz0 + 0.06]);
    b.cuboid(white, [0.012, 0.06], [-0.90, 0.90], [cz0 + 0.06, 3.12]);
    for s in sides {
        b.cuboid(white, [0.06, 1.30], ys(s, 0.85, 0.90), [cz0 + 0.06, 3.12]);
        // Galones: dos franjas a 45° en cada mitad del panel frontal.
        for (y_low, z_top) in [(0.86, 3.00), (0.50, 2.86)] {
            let run = z_top - (cz0 + 0.10);
            let q = [
                [0.006, s * y_low, cz0 + 0.10],
                [0.006, s * (y_low - 0.12), cz0 + 0.10],
                [0.006, s * (y_low - 0.12 - run), z_top],
                [0.006, s * (y_low - run), z_top],
            ];
            b.convex_face(red, q, [0.5, s * 0.4, 2.8]);
        }
        b.cuboid(headlamp, [0.0, 0.012], ys(s, 0.30, 0.48), [3.02, 3.10]);
        // Montantes y pasamanos.
        for x in [0.0, 0.62, 1.24] {
            b.cuboid(metal, [x, x + 0.06], ys(s, 0.84, 0.90), [3.12, cz1 - 0.06]);
        }
        b.cuboid(metal, [0.0, 1.30], ys(s, 0.84, 0.90), [cz1 - 0.06, cz1]);
    }
    b.cuboid(metal, [0.0, 0.06], [-0.84, 0.84], [cz1 - 0.06, cz1]);
    b.cuboid(metal, [1.24, 1.30], [-0.84, 0.84], [cz1 - 0.06, cz1]);
    b.cuboid(white, [1.25, 1.30], [-0.85, 0.85], [cz0 + 0.06, 2.80]);
    b.cuboid(trim, [1.30, 1.50], [-0.30, 0.30], [2.48, 2.64]);
    rounded_box(b, red, [1.44, 2.80], [-0.22, 0.22], [2.56, 2.84], 0.04);

    // 6. Torreta sobre el eje de arrastre: corona de giro, plataforma, dos
    //    placas laterales hasta el cojinete de la escala, puesto de mando a
    //    la izquierda y los cilindros de elevación bajo la escala.
    let (xt, zt) = (8.45, 1.60);
    lathe(
        b,
        trim,
        [xt, 0.0, zt],
        [0.0, 0.0, 1.0],
        &[(0.0, 0.80), (0.20, 0.80)],
        28,
        PART,
    );
    rounded_box(
        b,
        red,
        [7.75, 9.95],
        [-0.58, 0.58],
        [zt + 0.20, zt + 0.40],
        0.04,
    );
    for s in sides {
        let y0 = if s > 0.0 { 0.58 } else { -0.70 };
        let plate = [
            [7.90, y0, zt + 0.20],
            [9.95, y0, zt + 0.20],
            [9.95, y0, 2.42],
            [9.30, y0, 2.42],
        ];
        b.prism(red, &plate, [0.0, 0.12, 0.0]);
        // Cilindro de elevación y su vástago, hasta la escala.
        tube(
            b,
            trim,
            [8.05, s * 0.36, 1.98],
            [7.15, s * 0.36, 2.30],
            0.075,
            12,
        );
        tube(
            b,
            chrome,
            [7.15, s * 0.36, 2.30],
            [6.55, s * 0.36, 2.44],
            0.045,
            10,
        );
        b.cuboid(trim, [6.40, 6.70], ys(s, 0.30, 0.42), [2.40, z0]);
    }
    lathe(
        b,
        trim,
        [9.70, -0.72, 2.40],
        [0.0, 1.44, 0.0],
        &[(0.0, 0.10), (1.44, 0.10)],
        14,
        PART,
    );
    // Puesto de mando: consola y respaldo al costado izquierdo.
    b.cuboid(trim, [7.90, 8.40], [0.72, 1.10], [zt + 0.20, 2.18]);
    b.cuboid(trim, [8.45, 8.60], [0.74, 1.08], [zt + 0.20, 2.32]);

    // 7. Estabilizadores en H tras la cabina y en la cola: viga y cajas de
    //    los gatos, bajo la carrocería.
    for (x0, x1) in [(3.72, 4.08), (9.63, 9.99)] {
        b.cuboid(chassis, [x0 + 0.04, x1 - 0.04], [-1.18, 1.18], [0.28, 0.46]);
        for s in sides {
            b.cuboid(trim, [x0, x1], ys(s, 1.00, 1.22), [0.16, 0.46]);
        }
    }

    // 8. Balizas azules en las esquinas traseras del techo de los cofres.
    for s in sides {
        b.cuboid(beacon, [10.07, 10.29], ys(s, 0.92, 1.16), [1.58, 1.74]);
    }
}
