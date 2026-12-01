//! Piezas de un semirremolque (y de la cola de un camión): patas de apoyo,
//! defensa trasera y defensas laterales.

use super::{
    cabina::Palette,
    casco::{rounded_box, tube},
    pesado::Part,
    Builder, Ctx,
};

pub(super) fn part(b: &mut Builder, c: &Ctx, part: &Part, palette: &Palette) {
    let (l, h, half) = (c.l, c.h, c.half());
    match part {
        Part::Patas { color, x, u, z, .. } => {
            let rgb = palette.of(*color);
            let (xc, z0, z1) = (x * l, z[0] * h, z[1] * h);
            let y = u * half;
            for sign in [1.0, -1.0] {
                let yc = sign * y;
                // Pata telescópica: caña exterior arriba, interior abajo.
                rounded_box(
                    b,
                    rgb,
                    [xc - 0.07, xc + 0.07],
                    [yc - 0.07, yc + 0.07],
                    [z0 + 0.32, z1],
                    0.01,
                );
                rounded_box(
                    b,
                    rgb,
                    [xc - 0.05, xc + 0.05],
                    [yc - 0.05, yc + 0.05],
                    [z0 + 0.04, z0 + 0.36],
                    0.008,
                );
                // Pie.
                rounded_box(
                    b,
                    rgb,
                    [xc - 0.13, xc + 0.13],
                    [yc - 0.11, yc + 0.11],
                    [z0, z0 + 0.045],
                    0.01,
                );
                // Diagonal hacia delante hasta el piso.
                tube(
                    b,
                    rgb,
                    [xc + 0.02, yc, z0 + 0.55],
                    [xc - 0.55, yc, z1 - 0.02],
                    0.025,
                    8,
                );
            }
            // Travesaño entre las patas y la manivela.
            let mid = z0 + (z1 - z0) * 0.55;
            rounded_box(
                b,
                rgb,
                [xc - 0.03, xc + 0.03],
                [-y, y],
                [mid - 0.03, mid + 0.03],
                0.008,
            );
            tube(
                b,
                rgb,
                [xc, -y - 0.07, mid + 0.12],
                [xc, -y - 0.17, mid + 0.12],
                0.018,
                8,
            );
            rounded_box(
                b,
                rgb,
                [xc - 0.02, xc + 0.02],
                [-y - 0.19, -y - 0.15],
                [mid - 0.1, mid + 0.14],
                0.008,
            );
        }
        Part::Defensa {
            color,
            x,
            u,
            z,
            top,
            ..
        } => {
            let rgb = palette.of(*color);
            let (x0, x1, y) = (x[0] * l, x[1] * l, u * half);
            rounded_box(b, rgb, [x0, x1], [-y, y], [z[0] * h, z[1] * h], 0.012);
            for sign in [1.0, -1.0] {
                let yc = sign * y * 0.62;
                rounded_box(
                    b,
                    rgb,
                    [x0 + 0.01, x1 - 0.01],
                    [yc - 0.04, yc + 0.04],
                    [z[1] * h, top * h],
                    0.008,
                );
            }
        }
        Part::Baranda {
            color,
            x,
            z,
            u,
            top,
            ..
        } => {
            let rgb = palette.of(*color);
            let (x0, x1, outer) = (x[0] * l, x[1] * l, u * half);
            let low = z.iter().fold(f64::INFINITY, |a, &v| a.min(v)) * h;
            for sign in [1.0, -1.0] {
                let y = [sign * (outer - 0.05), sign * outer];
                let y = [y[0].min(y[1]), y[0].max(y[1])];
                for &zk in z {
                    rounded_box(b, rgb, [x0, x1], y, [zk * h - 0.07, zk * h], 0.01);
                }
                let posts = (((x1 - x0) / 1.6).ceil() as usize).max(1);
                for k in 0..=posts {
                    let at = x0 + (x1 - x0 - 0.05) * k as f64 / posts as f64;
                    rounded_box(b, rgb, [at, at + 0.05], y, [low - 0.07, top * h], 0.0);
                }
            }
        }
        _ => {}
    }
}
