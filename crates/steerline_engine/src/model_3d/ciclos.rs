//! Generador 3D dedicado para ciclos urbanos:
//! - `ficha-bicicleta`: bicicleta estándar de diseño (1,800 × 0,750 × 1,165 m)
//!   dibujada como la Trek Verve Equipped en talla L sobre su geometría:
//!   cuadro de aluminio, horquilla de suspensión, potencia alta y manubrio
//!   curvo, guardabarros, portabultos con luz, candado de aro, caballete,
//!   protector del plato, cassette con su cambio y ruedas de 32 rayos con
//!   neumáticos 700x40.

#![allow(clippy::too_many_arguments)]

use std::f64::consts::TAU;

use super::{
    geom::{
        add, average, bind_plan_at, cross, dot, face_outward, loft_outward, mul, revolve_outward,
        sub, turn, unit,
    },
    spec::Spec,
    Builder, Ctx, Hub, Point3, WheelPaints,
};

#[derive(Clone, Copy)]
struct CicloColors {
    paint: [u8; 3],
    trim: [u8; 3],
    steel: [u8; 3],
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

impl Default for CicloColors {
    fn default() -> Self {
        Self {
            paint: [46, 104, 164],
            trim: [34, 38, 44],
            steel: [88, 94, 104],
            chrome: [204, 210, 216],
            headlamp: [244, 246, 248],
            taillamp: [202, 40, 40],
        }
    }
}

pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(CicloColors::default, |s| CicloColors {
        paint: s.colors.paint,
        trim: s.colors.trim,
        steel: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
    });

    bind_plan_at(b, c, colors.trim, (c.h * 0.45).clamp(0.32, 0.65));
    build_city_bicycle(b, c, colors);

    (
        Hub::Spokes(6),
        WheelPaints {
            tyre: colors.trim,
            rim: colors.chrome,
        },
    )
}

// ---------------------------------------------------------------------------
// Bicicleta estándar: Trek Verve Equipped, talla L
// ---------------------------------------------------------------------------

/// Rueda 700C de la Verve Equipped centrada en `y = 0`: neumático Bontrager
/// H2 Comp 700x40 (40-622) de radio `r` (toca `z = 0` exacto), aro de doble
/// pared, 32 rayos cruzados, maza y disco de 160 mm a la izquierda; la
/// trasera lleva a la derecha el cassette de 9 coronas (11-46).
fn cb_wheel(b: &mut Builder, col: CicloColors, xc: f64, r: f64, rear: bool) {
    let n = 36;
    let centre = (xc, r);
    let group = if rear { 520 } else { 500 };
    let (hw, bead, rim_hw) = (0.020, 0.311, 0.0122);
    let flank = bead + (r - bead) * 0.5;
    revolve_outward(
        b,
        col.trim,
        centre,
        &[
            (bead + 0.003, -rim_hw),
            (flank, -hw),
            (r - 0.010, -hw * 0.86),
            (r, -hw * 0.45),
            (r, hw * 0.45),
            (r - 0.010, hw * 0.86),
            (flank, hw),
            (bead + 0.003, rim_hw),
        ],
        n,
        false,
        &[3, 4],
        ((r + bead) * 0.5, 0.0),
        group,
    );
    let well = bead - 0.018;
    revolve_outward(
        b,
        col.steel,
        centre,
        &[
            (bead + 0.003, -rim_hw),
            (well, -rim_hw * 0.7),
            (well, rim_hw * 0.7),
            (bead + 0.003, rim_hw),
        ],
        n,
        false,
        &[],
        (bead - 0.006, 0.0),
        group + 1,
    );
    // Maza entre las bridas de los rayos (la trasera, corrida a la izquierda
    // por el cassette) y su eje de 100 o 135 mm.
    let (right, left, axle) = if rear {
        (-0.022, 0.034, 0.0675)
    } else {
        (-0.034, 0.034, 0.050)
    };
    revolve_outward(
        b,
        col.trim,
        centre,
        &[
            (0.006, -axle),
            (0.011, -axle),
            (0.011, right - 0.003),
            (0.024, right - 0.003),
            (0.024, left + 0.003),
            (0.011, left + 0.003),
            (0.011, axle),
            (0.006, axle),
        ],
        10,
        true,
        &[],
        (0.009, 0.0),
        group + 2,
    );
    // 32 rayos cruzados, alternados entre las dos bridas.
    for j in 0..32 {
        let side_y = if j % 2 == 0 { left } else { right };
        let a_rim = TAU * (j as f64 + 0.5) / 32.0;
        let a_hub = a_rim + if (j / 2) % 2 == 0 { 0.62 } else { -0.62 };
        let hub = [xc + 0.022 * a_hub.cos(), side_y, r + 0.022 * a_hub.sin()];
        let tip = [
            xc + (well + 0.002) * a_rim.cos(),
            side_y.signum() * 0.003,
            r + (well + 0.002) * a_rim.sin(),
        ];
        let across = mul(unit(cross(sub(tip, hub), [0.0, 1.0, 0.0])), 0.0011);
        let ribbon = [
            sub(hub, across),
            add(hub, across),
            add(tip, across),
            sub(tip, across),
        ];
        face_outward(b, col.steel, &ribbon, &[true; 4], [xc, 0.0, r], group + 3);
    }
    // Disco de 160 mm a la izquierda, sobre la maza.
    let (y0, y1) = if rear { (0.046, 0.048) } else { (0.041, 0.043) };
    revolve_outward(
        b,
        col.chrome,
        centre,
        &[(0.020, y0), (0.080, y0), (0.080, y1), (0.020, y1)],
        20,
        true,
        &[],
        (0.050, (y0 + y1) * 0.5),
        group + 4,
    );
    if rear {
        // Cassette LINKGLIDE 11-46: un cono con el canto de cada corona (un
        // quiebre de 0,4 mm a cada lado lo marca).
        revolve_outward(
            b,
            col.steel,
            centre,
            &[
                (0.012, -0.026),
                (0.093, -0.026),
                (0.093, -0.030),
                (0.08299, -0.03395),
                (0.07258, -0.03677),
                (0.0627, -0.04109),
                (0.0523, -0.04391),
                (0.04242, -0.04823),
                (0.03201, -0.05105),
                (0.022, -0.0550),
                (0.012, -0.0550),
            ],
            20,
            true,
            &[3, 4, 5, 6, 7, 8],
            (0.040, -0.040),
            group + 5,
        );
    }
}

/// Sillín Bontrager Boulevard (27 cm de largo, 19 de ancho) con la nariz en
/// `nose`, la cola en `tail` y la cima en `top`: secciones acolchadas de la
/// nariz estrecha a la cola ancha.
fn cb_saddle(b: &mut Builder, rgb: [u8; 3], nose: f64, tail: f64, top: f64) {
    // (fracción del largo, media anchura, cima bajo `top`, espesor)
    let stations = [
        (0.0, 0.018, 0.024, 0.026),
        (0.10, 0.030, 0.014, 0.036),
        (0.30, 0.044, 0.006, 0.046),
        (0.52, 0.074, 0.002, 0.054),
        (0.74, 0.094, 0.0, 0.058),
        (0.91, 0.096, 0.003, 0.056),
        (1.0, 0.082, 0.012, 0.046),
    ];
    let n = 12;
    let rings: Vec<Vec<Point3>> = stations
        .iter()
        .map(|&(f, half, drop, thick)| {
            let x = nose + (tail - nose) * f;
            let zc = top - drop - thick * 0.5;
            (0..n)
                .map(|k| {
                    let (c, s) = turn(k, n);
                    let lift = if s > 0.0 { s.powf(0.6) } else { s };
                    [x, half * c, zc + thick * 0.5 * lift]
                })
                .collect()
        })
        .collect();
    loft_outward(b, rgb, &rings, &[0, 3, 6, 9], 660);
}

/// Trek Verve Equipped en talla L (`1,800 × 0,750 × 1,165 m`), bicicleta de
/// ciudad equipada sobre la geometría oficial: ejes a 0,3485 y 1,4515 m del
/// frente, eje pedalier 0,062 m bajo los ejes, pipa a 70,5° con su extremo a
/// 0,392 m (reach) y 0,634 m (stack) del eje pedalier, tubo de sillín a 72,0°
/// de 0,485 m y la horquilla paralela a la dirección. El ancho de cálculo es
/// el del ciclista (0,750 m); la bicicleta llega a los 0,644 m de sus puños.
fn build_city_bicycle(b: &mut Builder, c: &Ctx, col: CicloColors) {
    let l = c.l; // 1,800
    let h = c.h; // 1,165: lo alto de los puños
    let xf = c.unit.steer_axle.as_ref().map_or(0.350, |a| a.position);
    let xr = c.unit.rear_axle.position;
    // Neumáticos 700x40 de 0,3485 m de radio: el delantero toca el frente y
    // el trasero, la cola.
    let rt = xf;
    let za = rt;

    // 1. Ruedas.
    cb_wheel(b, col, xf, rt, false);
    cb_wheel(b, col, xr, rt, true);

    // 2. Cuadro de aluminio: pipa cónica, tubo superior inclinado, diagonal
    // hidroformada, tubo de sillín, caja del pedalier, vainas, tirantes y
    // punteras. Cada tubo que entra en otro termina adelgazado dentro de él.
    let bb = [xr - 0.466, 0.0, za - 0.062];
    let (sh, ch) = 70.5_f64.to_radians().sin_cos();
    let head = [ch, 0.0, sh];
    let ht_top = [bb[0] - 0.392, 0.0, bb[2] + 0.634];
    let on_head = |s: f64| -> Point3 { add(ht_top, mul(head, s)) };
    let (ss, cs) = 72.0_f64.to_radians().sin_cos();
    let seat = [cs, 0.0, ss];
    let on_seat = |s: f64| -> Point3 { add(bb, mul(seat, s)) };
    let at_seat_z = |z: f64| -> Point3 { on_seat((z - bb[2]) / seat[2]) };
    let ht_len = 0.160;
    bl_pipe(
        b,
        col.paint,
        &[on_head(-ht_len), on_head(0.0)],
        &[(0.0275, 0.0275), (0.0235, 0.0235)],
        12,
        600,
    );
    let tube =
        |b: &mut Builder, from: Point3, to: Point3, ends: [f64; 2], r: [(f64, f64); 2], g: u32| {
            let d = unit(sub(to, from));
            bl_pipe(
                b,
                col.paint,
                &[
                    from,
                    add(from, mul(d, ends[0])),
                    sub(to, mul(d, ends[1])),
                    to,
                ],
                &[(0.004, 0.003), r[0], r[1], (0.004, 0.003)],
                10,
                g,
            );
        };
    // Tubo superior de la pipa al tubo de sillín, bajo el tope de este.
    tube(
        b,
        on_head(-0.030),
        on_seat(0.437),
        [0.019, 0.014],
        [(0.0205, 0.0175), (0.0195, 0.0170)],
        601,
    );
    // Diagonal ovalada de la parte baja de la pipa al eje pedalier.
    tube(
        b,
        on_head(-0.120),
        bb,
        [0.022, 0.017],
        [(0.0290, 0.0240), (0.0255, 0.0225)],
        602,
    );
    bl_pipe(
        b,
        col.paint,
        &[bb, on_seat(0.017), on_seat(0.485)],
        &[(0.006, 0.006), (0.0175, 0.0175), (0.0175, 0.0175)],
        12,
        603,
    );
    bl_rod(
        b,
        col.paint,
        [bb[0], -0.034, bb[2]],
        [bb[0], 0.034, bb[2]],
        0.021,
        12,
        604,
    );
    let stay_top = on_seat(0.420);
    let stay_mid = |x: f64| -> f64 {
        stay_top[2] + (x - stay_top[0]) / (xr - 0.010 - stay_top[0]) * (za + 0.012 - stay_top[2])
    };
    for side in [-1.0_f64, 1.0] {
        bl_curve(
            b,
            col.paint,
            &[
                ([bb[0], side * 0.012, bb[2]], (0.005, 0.004)),
                (
                    [bb[0] + 0.017, side * 0.020, bb[2] + 0.002],
                    (0.0115, 0.0090),
                ),
                ([xr - 0.150, side * 0.055, za - 0.020], (0.0105, 0.0085)),
                ([xr - 0.012, side * 0.064, za - 0.002], (0.0090, 0.0070)),
            ],
            8,
            605,
        );
        bl_curve(
            b,
            col.paint,
            &[
                ([stay_top[0], side * 0.006, stay_top[2]], (0.004, 0.003)),
                (
                    [stay_top[0] + 0.010, side * 0.010, stay_top[2] - 0.008],
                    (0.0085, 0.0075),
                ),
                (
                    [xr - 0.150, side * 0.050, stay_mid(xr - 0.150)],
                    (0.0080, 0.0070),
                ),
                ([xr - 0.010, side * 0.064, za + 0.012], (0.0075, 0.0065)),
            ],
            8,
            606,
        );
        b.cuboid(
            col.paint,
            [xr - 0.020, xr + 0.016],
            [
                (side * 0.058).min(side * 0.071),
                (side * 0.058).max(side * 0.071),
            ],
            [za - 0.026, za + 0.030],
        );
    }

    // 3. Dirección y horquilla de suspensión SR Suntour NEX (50 mm): tazas
    // de la dirección, corona bajo la pipa, barras plateadas y botellas
    // negras hasta las punteras del eje (100 mm), con la pinza del freno a la
    // izquierda.
    bl_rod(b, col.trim, on_head(0.0), on_head(0.012), 0.0245, 10, 610);
    bl_rod(
        b,
        col.trim,
        on_head(-ht_len - 0.012),
        on_head(-ht_len),
        0.0285,
        12,
        611,
    );
    let leg = |z: f64| -> f64 { xf + (z - za) / head[2] * head[0] };
    let crown = on_head(-ht_len - 0.030);
    let crown_x = (crown[0] + leg(crown[2])) * 0.5;
    bl_pipe(
        b,
        col.trim,
        &[[crown_x, -0.080, crown[2]], [crown_x, 0.080, crown[2]]],
        &[(0.016, 0.031), (0.016, 0.031)],
        12,
        612,
    );
    for side in [-1.0_f64, 1.0] {
        bl_rod(
            b,
            col.chrome,
            [leg(0.640), side * 0.060, 0.640],
            [leg(crown[2]), side * 0.060, crown[2]],
            0.0145,
            12,
            613,
        );
        bl_pipe(
            b,
            col.trim,
            &[
                [leg(za - 0.012), side * 0.056, za - 0.012],
                [leg(za + 0.060), side * 0.058, za + 0.060],
                [leg(0.655), side * 0.060, 0.655],
            ],
            &[(0.0110, 0.0100), (0.0160, 0.0150), (0.0190, 0.0190)],
            12,
            614,
        );
    }
    b.cuboid(col.trim, [0.392, 0.424], [0.034, 0.056], [0.388, 0.430]);

    // 4. Potencia regulable sobre la abrazadera de la dirección, manubrio
    // de 0,630 m con su subida y curva hacia atrás, puños ergonómicos con su
    // anillo de cierre (lo alto de los puños es el alto total), manetas de
    // freno hidráulico y mando del cambio.
    bl_rod(b, col.trim, on_head(0.012), on_head(0.078), 0.0195, 10, 620);
    let grip_r = 0.0165;
    let bar_z = h - grip_r;
    let clamp = [ht_top[0] - 0.044, 0.0, bar_z - 0.040];
    let s0 = on_head(0.050);
    let d = unit(sub(clamp, s0));
    bl_pipe(
        b,
        col.trim,
        &[s0, add(s0, mul(d, 0.022)), sub(clamp, mul(d, 0.024)), clamp],
        &[
            (0.006, 0.006),
            (0.0175, 0.016),
            (0.0175, 0.016),
            (0.008, 0.008),
        ],
        12,
        621,
    );
    bl_rod(
        b,
        col.trim,
        [clamp[0], -0.023, clamp[2]],
        [clamp[0], 0.023, clamp[2]],
        0.0215,
        12,
        622,
    );
    // (atrás de la abrazadera, media anchura, subida, radio)
    let half_bar = [
        (0.130, 0.315, 0.040, 0.0111),
        (0.080, 0.200, 0.040, 0.0111),
        (0.050, 0.160, 0.034, 0.0120),
        (0.022, 0.115, 0.018, 0.0140),
        (0.004, 0.070, 0.004, 0.0155),
        (0.0, 0.025, 0.0, 0.0159),
    ];
    let bar: Vec<(Point3, (f64, f64))> = half_bar
        .iter()
        .map(|&(back, y, up, r)| ([clamp[0] + back, y, clamp[2] + up], (r, r)))
        .chain(
            half_bar
                .iter()
                .rev()
                .map(|&(back, y, up, r)| ([clamp[0] + back, -y, clamp[2] + up], (r, r))),
        )
        .collect();
    bl_curve(b, col.trim, &bar, 8, 623);
    let along = |y: f64| -> f64 { clamp[0] + 0.080 + (y - 0.200) / 0.115 * 0.050 };
    for side in [-1.0_f64, 1.0] {
        bl_rod(
            b,
            col.trim,
            [along(0.190), side * 0.190, bar_z],
            [along(0.322), side * 0.322, bar_z],
            grip_r,
            12,
            624,
        );
        bl_rod(
            b,
            col.chrome,
            [along(0.183), side * 0.183, bar_z],
            [along(0.191), side * 0.191, bar_z],
            0.0160,
            12,
            625,
        );
        b.cuboid(
            col.trim,
            [clamp[0] + 0.052, clamp[0] + 0.082],
            [
                (side * 0.160).min(side * 0.180),
                (side * 0.160).max(side * 0.180),
            ],
            [bar_z - 0.024, bar_z - 0.004],
        );
        bl_curve(
            b,
            col.chrome,
            &[
                (
                    [clamp[0] + 0.056, side * 0.176, bar_z - 0.016],
                    (0.0050, 0.0040),
                ),
                (
                    [clamp[0] + 0.036, side * 0.210, bar_z - 0.030],
                    (0.0050, 0.0040),
                ),
                (
                    [clamp[0] + 0.040, side * 0.285, bar_z - 0.036],
                    (0.0045, 0.0035),
                ),
            ],
            8,
            626,
        );
    }
    b.cuboid(
        col.trim,
        [clamp[0] + 0.074, clamp[0] + 0.104],
        [-0.154, -0.134],
        [bar_z - 0.038, bar_z - 0.012],
    );

    // 5. Tija de suspensión con su abrazadera y sillín Boulevard.
    bl_rod(b, col.trim, on_seat(0.471), on_seat(0.491), 0.0205, 10, 630);
    let post_top = at_seat_z(0.905);
    let spring_top = at_seat_z(0.935);
    let head_top = at_seat_z(0.957);
    bl_rod(b, col.trim, on_seat(0.440), post_top, 0.0136, 10, 631);
    bl_rod(b, col.chrome, post_top, spring_top, 0.0165, 10, 632);
    bl_rod(b, col.trim, spring_top, head_top, 0.0175, 10, 633);
    b.cuboid(
        col.trim,
        [head_top[0] - 0.034, head_top[0] + 0.034],
        [-0.020, 0.020],
        [0.955, 0.977],
    );
    let saddle_top = 1.030;
    cb_saddle(
        b,
        col.trim,
        head_top[0] - 0.128,
        head_top[0] + 0.142,
        saddle_top,
    );

    // 6. Portabultos de aluminio: largueros con el gancho delantero y el
    // lazo trasero en una pieza, dos varillas y dos travesaños, tres
    // tirantes por lado a las punteras y la luz trasera bajo su extremo.
    let rack_z = 0.768;
    let rack_front = xr - 0.120;
    let rack_rear = xr + 0.235;
    let half_rack = [
        (rack_front - 0.012, 0.070, rack_z + 0.028),
        (rack_front, 0.070, rack_z + 0.004),
        (rack_front + 0.040, 0.070, rack_z),
        (rack_rear - 0.050, 0.070, rack_z),
        (rack_rear - 0.012, 0.064, rack_z),
        (rack_rear, 0.040, rack_z),
    ];
    let rail: Vec<(Point3, (f64, f64))> = half_rack
        .iter()
        .map(|&(x, y, z)| ([x, y, z], (0.0055, 0.0055)))
        .chain(std::iter::once((
            [rack_rear + 0.004, 0.0, rack_z],
            (0.0055, 0.0055),
        )))
        .chain(
            half_rack
                .iter()
                .rev()
                .map(|&(x, y, z)| ([x, -y, z], (0.0055, 0.0055))),
        )
        .collect();
    bl_curve(b, col.trim, &rail, 6, 640);
    for y in [-0.024, 0.024] {
        bl_rod(
            b,
            col.trim,
            [rack_front + 0.030, y, rack_z],
            [rack_rear - 0.010, y, rack_z],
            0.0040,
            8,
            641,
        );
    }
    for x in [rack_front + 0.040, rack_rear - 0.090] {
        bl_rod(
            b,
            col.trim,
            [x, -0.070, rack_z],
            [x, 0.070, rack_z],
            0.0045,
            8,
            642,
        );
    }
    for side in [-1.0_f64, 1.0] {
        let eyelet = [xr + 0.014, side * 0.078, za - 0.012];
        for top_x in [xr - 0.015, xr + 0.060, rack_rear - 0.020] {
            bl_rod(
                b,
                col.trim,
                [top_x, side * 0.070, rack_z - 0.004],
                eyelet,
                0.0048,
                6,
                643,
            );
        }
    }
    b.cuboid(
        col.trim,
        [rack_rear - 0.010, rack_rear + 0.020],
        [-0.032, 0.032],
        [rack_z - 0.064, rack_z - 0.004],
    );
    b.cuboid(
        col.taillamp,
        [rack_rear + 0.020, rack_rear + 0.026],
        [-0.026, 0.026],
        [rack_z - 0.058, rack_z - 0.020],
    );

    // 7. Guardabarros SKS: el delantero de delante de lo alto hasta bajo el
    // eje por detrás; el trasero del tubo de sillín al largo exacto. Una
    // varilla por lado a cada puntera.
    let guard = rt + 0.012;
    bl_mudguard(b, col.trim, (xf, za), guard, 0.027, 0.006, 0.11, -1.73, 650);
    let tail = -((l - xr) / (guard + 0.006 + 0.002)).asin();
    bl_mudguard(b, col.trim, (xr, za), guard, 0.027, 0.006, 1.05, tail, 651);
    let rim_of = |xc: f64, theta: f64, side: f64| -> Point3 {
        let (s, c) = theta.sin_cos();
        [
            xc - (guard + 0.002) * s,
            side * 0.024,
            za + (guard + 0.002) * c,
        ]
    };
    for side in [-1.0_f64, 1.0] {
        bl_rod(
            b,
            col.trim,
            rim_of(xf, -1.30, side),
            [xf + 0.006, side * 0.058, za - 0.004],
            0.0025,
            6,
            652,
        );
        bl_rod(
            b,
            col.trim,
            rim_of(xr, -0.80, side),
            [xr + 0.004, side * 0.070, za - 0.024],
            0.0025,
            6,
            653,
        );
    }

    // 8. Transmisión a la derecha: plato de 40 dientes con su protector de
    // aro y cinco brazos, eje, bielas de 170 mm (la derecha adelante),
    // pedales de plataforma, cadena y cambio trasero de jaula larga; disco y
    // pinza traseros a la izquierda.
    let centre = (bb[0], bb[2]);
    let ring_y = -0.047;
    revolve_outward(
        b,
        col.steel,
        centre,
        &[
            (0.064, ring_y - 0.0015),
            (0.082, ring_y - 0.0015),
            (0.082, ring_y + 0.0015),
            (0.064, ring_y + 0.0015),
        ],
        24,
        true,
        &[],
        (0.073, ring_y),
        660,
    );
    let guard_y = -0.054;
    for (inner, outer, g) in [(0.080, 0.089, 661), (0.018, 0.032, 662)] {
        revolve_outward(
            b,
            col.trim,
            centre,
            &[
                (inner, guard_y - 0.003),
                (outer, guard_y - 0.003),
                (outer, guard_y + 0.003),
                (inner, guard_y + 0.003),
            ],
            if g == 661 { 24 } else { 12 },
            true,
            &[],
            ((inner + outer) * 0.5, guard_y),
            g,
        );
    }
    for k in 0..5 {
        let a = TAU * (k as f64 + 0.25) / 5.0;
        let (sa, ca) = a.sin_cos();
        bl_pipe(
            b,
            col.trim,
            &[
                [bb[0] + 0.030 * ca, guard_y, bb[2] + 0.030 * sa],
                [bb[0] + 0.081 * ca, guard_y, bb[2] + 0.081 * sa],
            ],
            &[(0.0075, 0.0025), (0.0060, 0.0025)],
            6,
            663,
        );
    }
    bl_rod(
        b,
        col.steel,
        [bb[0], -0.062, bb[2]],
        [bb[0], 0.062, bb[2]],
        0.011,
        10,
        664,
    );
    for side in [-1.0_f64, 1.0] {
        let x_pedal = bb[0] + side * 0.170;
        bl_pipe(
            b,
            col.trim,
            &[[bb[0], side * 0.062, bb[2]], [x_pedal, side * 0.070, bb[2]]],
            &[(0.014, 0.008), (0.010, 0.007)],
            8,
            665,
        );
        b.cuboid(
            col.trim,
            [x_pedal - 0.048, x_pedal + 0.048],
            [
                (side * 0.078).min(side * 0.170),
                (side * 0.078).max(side * 0.170),
            ],
            [bb[2] - 0.011, bb[2] + 0.011],
        );
    }
    let upper_jockey = [xr + 0.012, -0.061, za - 0.072];
    let lower_jockey = [xr - 0.022, -0.061, za - 0.160];
    bl_pipe(
        b,
        col.trim,
        &[
            [xr + 0.008, -0.074, za - 0.010],
            [xr + 0.018, -0.072, za - 0.058],
        ],
        &[(0.011, 0.009), (0.011, 0.009)],
        8,
        670,
    );
    bl_pipe(
        b,
        col.trim,
        &[
            [upper_jockey[0], -0.068, upper_jockey[2]],
            [lower_jockey[0], -0.068, lower_jockey[2]],
        ],
        &[(0.021, 0.0025), (0.021, 0.0025)],
        10,
        671,
    );
    for jockey in [upper_jockey, lower_jockey] {
        revolve_outward(
            b,
            col.steel,
            (jockey[0], jockey[2]),
            &[
                (0.004, -0.064),
                (0.016, -0.064),
                (0.016, -0.058),
                (0.004, -0.058),
            ],
            12,
            true,
            &[],
            (0.010, -0.061),
            672,
        );
    }
    let chain = |b: &mut Builder, from: Point3, to: Point3| {
        bl_pipe(
            b,
            col.steel,
            &[from, to],
            &[(0.004, 0.003), (0.004, 0.003)],
            6,
            673,
        );
    };
    chain(
        b,
        [bb[0], ring_y, bb[2] + 0.0815],
        [xr, -0.0405, za + 0.0645],
    );
    chain(
        b,
        [xr - 0.004, -0.044, za - 0.0640],
        [upper_jockey[0] - 0.015, -0.058, upper_jockey[2] + 0.004],
    );
    chain(
        b,
        [lower_jockey[0] + 0.004, -0.058, lower_jockey[2] - 0.016],
        [bb[0], ring_y, bb[2] - 0.0815],
    );
    b.cuboid(
        col.trim,
        [xr - 0.072, xr - 0.040],
        [0.040, 0.062],
        [za - 0.078, za - 0.036],
    );

    // 9. Candado de aro sobre los tirantes, delante de la rueda trasera: dos
    // costados curvos a los lados del neumático y el puente sobre él.
    let lock_arc = |theta: f64, rho: f64, y: f64| -> Point3 {
        let (s, c) = theta.sin_cos();
        [xr - rho * s, y, za + rho * c]
    };
    for side in [-1.0_f64, 1.0] {
        bl_pipe(
            b,
            col.trim,
            &[0.62, 0.78, 0.94].map(|t| lock_arc(t, 0.352, side * 0.040)),
            &[(0.060, 0.006); 3],
            8,
            690,
        );
    }
    bl_pipe(
        b,
        col.trim,
        &[lock_arc(0.78, 0.400, -0.046), lock_arc(0.78, 0.400, 0.046)],
        &[(0.012, 0.030); 2],
        8,
        691,
    );

    // 10. Caballete trasero de aluminio plegado hacia atrás por la
    // izquierda, luz delantera sobre la corona con su soporte.
    bl_pipe(
        b,
        col.chrome,
        &[
            [xr + 0.010, 0.072, za - 0.020],
            [xr + 0.120, 0.080, za - 0.028],
            [xr + 0.235, 0.088, za - 0.036],
        ],
        &[(0.011, 0.008), (0.010, 0.0075), (0.009, 0.007)],
        8,
        680,
    );
    b.cuboid(
        col.chrome,
        [xr + 0.222, xr + 0.252],
        [0.080, 0.102],
        [za - 0.050, za - 0.032],
    );
    bl_rod(
        b,
        col.trim,
        [0.472, 0.0, 0.778],
        [crown_x - 0.012, 0.0, crown[2]],
        0.006,
        8,
        681,
    );
    b.cuboid(col.trim, [0.432, 0.478], [-0.024, 0.024], [0.765, 0.805]);
    b.cuboid(
        col.headlamp,
        [0.427, 0.432],
        [-0.019, 0.019],
        [0.771, 0.799],
    );
}

// ---------------------------------------------------------------------------
// Utilidades de mallado
// ---------------------------------------------------------------------------

/// Tubo de sección elíptica a lo largo de la polilínea `pts`, con semiejes
/// `radii[i] = (a, c)`: `a` según un marco que avanza sin girar y que parte
/// hacia arriba (hacia delante en un tubo vertical), `c` de través. Se ven
/// las dos generatrices de `a` (el contorno de lado) y los bordes de las tapas.
fn bl_pipe(
    b: &mut Builder,
    rgb: [u8; 3],
    pts: &[Point3],
    radii: &[(f64, f64)],
    sides: usize,
    group: u32,
) {
    bl_pipe_framed(b, rgb, pts, radii, sides, group, false);
}

/// Como `bl_pipe`; con `upright`, el semieje `a` sigue en cada anillo la
/// vertical proyectada (el marco de un tubo que sube y baja sin torcerse,
/// igual en sus dos mitades simétricas).
fn bl_pipe_framed(
    b: &mut Builder,
    rgb: [u8; 3],
    pts: &[Point3],
    radii: &[(f64, f64)],
    sides: usize,
    group: u32,
    upright: bool,
) {
    let n = pts.len();
    if n < 2 || radii.len() != n || sides < 4 {
        return;
    }
    let seg = |i: usize| unit(sub(pts[i + 1], pts[i]));
    let tangents: Vec<Point3> = (0..n)
        .map(|i| {
            if i == 0 {
                seg(0)
            } else if i + 1 == n {
                seg(n - 2)
            } else {
                unit(add(seg(i - 1), seg(i)))
            }
        })
        .collect();
    let t0 = tangents[0];
    let up = if t0[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [-1.0, 0.0, 0.0]
    };
    let mut u = unit(sub(up, mul(t0, dot(up, t0))));
    let mut rings = Vec::with_capacity(n);
    for ((&t, &at), &(ra, rc)) in tangents.iter().zip(pts).zip(radii) {
        let carried = unit(sub(u, mul(t, dot(u, t))));
        u = if upright && t[2].abs() < 0.97 {
            let vertical = unit(sub([0.0, 0.0, 1.0], mul(t, t[2])));
            if dot(vertical, carried) < 0.0 {
                mul(vertical, -1.0)
            } else {
                vertical
            }
        } else {
            carried
        };
        let v = cross(t, u);
        rings.push(
            (0..sides)
                .map(|k| {
                    let (c, s) = turn(k, sides);
                    add(at, add(mul(u, ra * c), mul(v, rc * s)))
                })
                .collect::<Vec<Point3>>(),
        );
    }
    loft_outward(b, rgb, &rings, &[0, sides / 2], group);
}

/// Tubo recto de sección circular.
fn bl_rod(b: &mut Builder, rgb: [u8; 3], a: Point3, e: Point3, r: f64, sides: usize, group: u32) {
    bl_pipe(b, rgb, &[a, e], &[(r, r), (r, r)], sides, group);
}

/// Tubo a lo largo de la curva de Catmull-Rom centrípeta que pasa por los
/// puntos de control `ctrl` (cada uno con sus semiejes): cada tramo se divide
/// según lo que gira, para que las curvas se lean suaves y las rectas queden
/// con pocos anillos.
fn bl_curve(
    b: &mut Builder,
    rgb: [u8; 3],
    ctrl: &[(Point3, (f64, f64))],
    sides: usize,
    group: u32,
) {
    let (pts, radii) = bl_spline(ctrl);
    bl_pipe(b, rgb, &pts, &radii, sides, group);
}

/// Puntos y semiejes de la curva de Catmull-Rom centrípeta por `ctrl`.
fn bl_spline(ctrl: &[(Point3, (f64, f64))]) -> (Vec<Point3>, Vec<(f64, f64)>) {
    let n = ctrl.len();
    if n < 3 {
        return (
            ctrl.iter().map(|c| c.0).collect(),
            ctrl.iter().map(|c| c.1).collect(),
        );
    }
    let at = |i: isize| -> Point3 {
        if i < 0 {
            sub(mul(ctrl[0].0, 2.0), ctrl[1].0)
        } else if i as usize >= n {
            sub(mul(ctrl[n - 1].0, 2.0), ctrl[n - 2].0)
        } else {
            ctrl[i as usize].0
        }
    };
    let knot = |a: Point3, c: Point3| dot(sub(c, a), sub(c, a)).sqrt().sqrt().max(1e-6);
    let mut pts = Vec::new();
    let mut radii = Vec::new();
    for i in 0..n - 1 {
        let k = i as isize;
        let (p0, p1, p2, p3) = (at(k - 1), at(k), at(k + 1), at(k + 2));
        let t1 = knot(p0, p1);
        let t2 = t1 + knot(p1, p2);
        let t3 = t2 + knot(p2, p3);
        let turn = dot(unit(sub(p1, p0)), unit(sub(p3, p2)))
            .clamp(-1.0, 1.0)
            .acos();
        let per = ((turn.to_degrees() / 12.0).ceil() as usize).clamp(1, 5);
        for s in 0..per {
            let f = s as f64 / per as f64;
            let t = t1 + (t2 - t1) * f;
            let mix = |a: Point3, c: Point3, ta: f64, tc: f64| {
                add(mul(a, (tc - t) / (tc - ta)), mul(c, (t - ta) / (tc - ta)))
            };
            let a1 = mix(p0, p1, 0.0, t1);
            let a2 = mix(p1, p2, t1, t2);
            let a3 = mix(p2, p3, t2, t3);
            let b1 = mix(a1, a2, 0.0, t2);
            let b2 = mix(a2, a3, t1, t3);
            pts.push(mix(b1, b2, t1, t2));
            let (ra, rc) = (ctrl[i].1, ctrl[i + 1].1);
            radii.push((ra.0 + (rc.0 - ra.0) * f, ra.1 + (rc.1 - ra.1) * f));
        }
    }
    pts.push(ctrl[n - 1].0);
    radii.push(ctrl[n - 1].1);
    (pts, radii)
}

/// Casco delgado entre las polilíneas abiertas `outer[s]` e `inner[s]` de cada
/// estación (todas con el mismo número de puntos): caras exterior e interior,
/// cantos y tapas; las aristas de los cantos se ven.
fn bl_shell(
    b: &mut Builder,
    rgb: [u8; 3],
    outer: &[Vec<Point3>],
    inner: &[Vec<Point3>],
    group: u32,
) {
    let st = outer.len();
    if st < 2 || inner.len() != st {
        return;
    }
    let m = outer[0].len();
    if m < 2 || outer.iter().chain(inner).any(|p| p.len() != m) {
        return;
    }
    for s in 0..st - 1 {
        for k in 0..m - 1 {
            let o = [
                outer[s][k],
                outer[s][k + 1],
                outer[s + 1][k + 1],
                outer[s + 1][k],
            ];
            let i = [
                inner[s][k],
                inner[s][k + 1],
                inner[s + 1][k + 1],
                inner[s + 1][k],
            ];
            face_outward(b, rgb, &o, &[false; 4], average(&i), group);
            face_outward(b, rgb, &i, &[false; 4], average(&o), group);
        }
        for (k, near) in [(0, 1), (m - 1, m - 2)] {
            let edge = [outer[s][k], outer[s + 1][k], inner[s + 1][k], inner[s][k]];
            let inside = average(&[
                outer[s][near],
                outer[s + 1][near],
                inner[s + 1][near],
                inner[s][near],
            ]);
            face_outward(b, rgb, &edge, &[false; 4], inside, group);
        }
    }
    for (s, next) in [(0, 1), (st - 1, st - 2)] {
        for k in 0..m - 1 {
            let cap = [outer[s][k], outer[s][k + 1], inner[s][k + 1], inner[s][k]];
            let inside = average(&[
                outer[next][k],
                outer[next][k + 1],
                inner[next][k + 1],
                inner[next][k],
            ]);
            face_outward(b, rgb, &cap, &[false; 4], inside, group);
        }
    }
}

/// Guardabarros alrededor del eje y que pasa por `centre` (x, z): banda de
/// sección abombada (radio interior `r_in`, media anchura `half`, comba
/// `crown`) entre los ángulos `from` y `to` (radianes desde arriba,
/// positivos hacia el frente).
fn bl_mudguard(
    b: &mut Builder,
    rgb: [u8; 3],
    centre: (f64, f64),
    r_in: f64,
    half: f64,
    crown: f64,
    from: f64,
    to: f64,
    group: u32,
) {
    let (xc, zc) = centre;
    let steps = (((to - from).abs() / 0.13).ceil() as usize).max(4);
    let across = [-1.0, -0.5, 0.0, 0.5, 1.0];
    let ring = |theta: f64, extra: f64| -> Vec<Point3> {
        let (s, c) = theta.sin_cos();
        across
            .iter()
            .map(|&t| {
                let rho = r_in + crown * (1.0 - t * t) + extra;
                [xc - rho * s, half * t, zc + rho * c]
            })
            .collect()
    };
    let stations: Vec<f64> = (0..=steps)
        .map(|i| from + (to - from) * i as f64 / steps as f64)
        .collect();
    let outer: Vec<Vec<Point3>> = stations.iter().map(|&t| ring(t, 0.002)).collect();
    let inner: Vec<Vec<Point3>> = stations.iter().map(|&t| ring(t, 0.0)).collect();
    bl_shell(b, rgb, &outer, &inner, group);
}
