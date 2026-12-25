//! Piezas de un semirremolque (y de la cola de un camión): patas de apoyo,
//! defensa trasera y defensas laterales; la lanza de un remolque, y el
//! parabrisas del bote de un remolque de bote.

use super::{
    cabina::Palette,
    camion::wheels_of,
    casco::{rounded_box, tube, PART},
    geom::loft_outward,
    pesado::{Axles, Part},
    Builder, Ctx, Point3,
};
use crate::plan_view::{boat_windshield, drawbar_coupler, DRAWBAR_COUPLER, DRAWBAR_SPREAD};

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
        Part::Lanza {
            color,
            x,
            z,
            web,
            knee,
            rise,
            jack,
            body,
            ..
        } => drawbar(
            b,
            c,
            palette.of(*color),
            x * l,
            [z[0] * h, z[1] * h],
            Bar {
                web: *web,
                knee: *knee,
                rise: rise * h,
                jack: *jack,
                front: body.map_or(0.0, |v| v * l),
            },
        ),
        Part::Parabrisas {
            color,
            frame,
            x,
            u,
            z,
            rake,
            ..
        } => windshield(
            b,
            [palette.of(*color), palette.of(*frame)],
            [x[0] * l, x[1] * l],
            u * half,
            [z[0] * h, z[1] * h],
            *rake,
        ),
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
            let outer = u * half;
            let low = z.iter().fold(f64::INFINITY, |a, &v| a.min(v)) * h;
            for sign in [1.0, -1.0] {
                let wheels = wheels_of(c, Axles::Todos, sign);
                let wheels: Vec<_> = wheels.iter().map(|w| (w.x, w.radius)).collect();
                let [x0, x1] = between_wheels(&wheels, [x[0] * l, x[1] * l]);
                if x1 - x0 < 0.3 {
                    continue;
                }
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

/// El tramo más largo de `[x0, x1]` a 15 cm o más de `wheels` (el centro y el
/// radio de cada rueda, de adelante atrás): la ficha que hereda una defensa
/// lateral puede llevar los ejes en otro lugar, y la defensa los cruzaría.
fn between_wheels(wheels: &[(f64, f64)], [x0, x1]: [f64; 2]) -> [f64; 2] {
    const GAP: f64 = 0.15;
    let (mut longest, mut from) = ([x0, x0], x0);
    let mut keep = |a: f64, b: f64| {
        if b - a > longest[1] - longest[0] {
            longest = [a, b];
        }
    };
    for (x, radius) in wheels {
        keep(from, (x - radius - GAP).min(x1));
        from = from.max(x + radius + GAP);
    }
    keep(from, x1);
    longest
}

/// Los perfiles de una lanza (`Part::Lanza`), en metros: su ancho (`web`),
/// su codo, a `knee` del enganche, desde el que sube `rise` hasta su fin
/// (con `rise` 0, recta), si lleva gato (`jack`) y el frente de la caja a
/// la que llega (`front`, desde el frente de la unidad: 0, o su `body`).
struct Bar {
    web: f64,
    knee: f64,
    rise: f64,
    jack: bool,
    front: f64,
}

/// Lanza en A (`Part::Lanza`) de la unidad `c`: de su enganche, a
/// `front_overhang` del frente de la unidad (delante de él, o en él), al
/// frente de la caja (`Bar::front`), donde la V de la planta llega a su
/// semiancho; sin ese tramo no hay lanza. `end` es su fin (m desde el
/// frente de la unidad), `z` el alto de sus perfiles en el enganche y
/// `bar`, sus perfiles (`Bar`). El gato va solo si la lanza lo lleva y cabe
/// delante del frente de la caja.
fn drawbar(b: &mut Builder, c: &Ctx, rgb: [u8; 3], end: f64, z: [f64; 2], bar: Bar) {
    let Bar {
        web,
        knee,
        rise,
        jack,
        front,
    } = bar;
    let pivot = c.unit.front_overhang;
    // Del enganche al frente de la caja.
    let reach = front - pivot;
    if reach <= 0.0 {
        return;
    }
    let [z0, z1] = z;
    // Canto exterior de cada brazo: la V de la planta, del enganche (y = 0)
    // al frente de la caja, prolongada bajo ella.
    let spread = DRAWBAR_SPREAD * c.w;
    let outer = |x: f64| spread * (x - pivot) / reach;
    // Cuánto ha subido la lanza en `x`: nada hasta el codo y, desde él,
    // en línea recta hasta su fin.
    let bend = (pivot + knee).min(end);
    let lift = |x: f64| {
        if rise > 0.0 && x > bend {
            rise * ((x - bend) / (end - bend)).min(1.0)
        } else {
            0.0
        }
    };
    // Acoplador sobre la bola, con su cara delantera en el enganche, y la
    // palanca de su cierre encima (`drawbar_coupler`): tras él quedan a la
    // vista los brazos, que arrancan en su mitad, y el gato.
    let coupler = drawbar_coupler(reach);
    rounded_box(
        b,
        rgb,
        [pivot, pivot + coupler],
        [-DRAWBAR_COUPLER, DRAWBAR_COUPLER],
        [z0, z1 + 0.03],
        0.012,
    );
    rounded_box(
        b,
        rgb,
        [pivot + 0.06, pivot + 0.16],
        [-0.03, 0.03],
        [z1 + 0.03, z1 + 0.06],
        0.006,
    );
    // Brazos desde dentro del acoplador hasta su fin, y el travesaño que
    // los une sobre el bastidor. Un brazo acodado sigue sus secciones: en
    // su arranque, en el codo y en su fin.
    let start = pivot + coupler * 0.5;
    for sign in [1.0, -1.0] {
        if rise > 0.0 {
            let mut stations = vec![start];
            if bend > start && bend < end {
                stations.push(bend);
            }
            stations.push(end);
            let rings: Vec<Vec<Point3>> = stations
                .iter()
                .map(|&x| {
                    let (inner, edge, up) = (sign * (outer(x) - web), sign * outer(x), lift(x));
                    vec![
                        [x, inner, z0 + up],
                        [x, edge, z0 + up],
                        [x, edge, z1 + up],
                        [x, inner, z1 + up],
                    ]
                })
                .collect();
            loft_outward(b, rgb, &rings, &[0, 1, 2, 3], PART);
        } else {
            let ring = [
                [start, sign * (outer(start) - web), z0],
                [end, sign * (outer(end) - web), z0],
                [end, sign * outer(end), z0],
                [start, sign * outer(start), z0],
            ];
            b.prism(rgb, &ring, [0.0, 0.0, z1 - z0]);
        }
    }
    let up = lift(end);
    b.cuboid(
        rgb,
        [end - web, end],
        [-outer(end), outer(end)],
        [z0 + up, z1 + up],
    );
    // Gato de apoyo recogido tras el acoplador: su placa sobre los brazos,
    // la caña con su pie y la caja de la manivela arriba. La caña va 0,12 m
    // tras el acoplador, y su placa, de 0,12 m de largo, queda 0,06 m libre
    // de él. El gato ocupa hasta 0,06 m tras la caña, y solo se dibuja si
    // la lanza lo lleva y eso queda delante del frente de la caja: con el
    // acoplador de arriba, en una lanza de 0,30 m o más.
    let at = pivot + coupler + 0.12;
    if !jack || at + 0.06 > front {
        return;
    }
    let (z0, z1) = (z0 + lift(at), z1 + lift(at));
    let reach = outer(at) - 0.01;
    b.cuboid(
        rgb,
        [at - 0.06, at + 0.06],
        [-reach, reach],
        [z1, z1 + 0.012],
    );
    tube(b, rgb, [at, 0.0, z0 - 0.10], [at, 0.0, z1 + 0.24], 0.03, 12);
    b.cuboid(
        rgb,
        [at - 0.06, at + 0.06],
        [-0.06, 0.06],
        [z0 - 0.12, z0 - 0.10],
    );
    rounded_box(
        b,
        rgb,
        [at - 0.045, at + 0.045],
        [-0.045, 0.045],
        [z1 + 0.22, z1 + 0.30],
        0.008,
    );
    b.cuboid(
        rgb,
        [at - 0.012, at + 0.012],
        [0.045, 0.16],
        [z1 + 0.25, z1 + 0.274],
    );
}

/// Alto (m) de los perfiles del marco del parabrisas de un bote: el del pie
/// y el del borde.
const WINDSHIELD_FOOT: f64 = 0.045;
const WINDSHIELD_RAIL: f64 = 0.035;

/// Parabrisas envolvente de un bote (`Part::Parabrisas`): el vidrio, de
/// `glass`, sobre la curva de la planta (`plan_view::boat_windshield`), de su
/// pie, en `z[0]`, a su borde, en `z[1]`, retirado hacia dentro; y su marco,
/// de `frame`: un perfil al pie, otro en el borde y cinco parantes, en los
/// extremos, al centro y entre ellos. Uno más bajo que sus dos perfiles
/// juntos (0,08 m) no se dibuja.
fn windshield(
    b: &mut Builder,
    [glass, frame]: [[u8; 3]; 2],
    x: [f64; 2],
    y: f64,
    z: [f64; 2],
    rake: [f64; 2],
) {
    let [z0, z1] = z;
    // Su alto en metros se sabe solo aquí, con el de la unidad (la ficha da
    // fracciones de él): si no caben sus dos perfiles, uno sobre otro, el
    // del borde quedaría bajo el del pie, y no se dibuja, como la lanza sin
    // tramo delante del frente.
    if z1 - z0 < WINDSHIELD_FOOT + WINDSHIELD_RAIL {
        return;
    }
    let curve = boat_windshield(x, y, rake, 24);
    let n = curve.len();
    // Tangente en planta de la estación `i`, de un extremo al otro.
    let tangent = |i: usize| {
        let (a, c) = (curve[i.saturating_sub(1)].0, curve[(i + 1).min(n - 1)].0);
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let len = dx.hypot(dy);
        (dx / len, dy / len)
    };
    // El punto de la cara exterior del vidrio a la altura `at`, en la
    // estación `i`, corrido `out` hacia fuera (normal en planta) y `side` a lo
    // largo de la curva.
    let point = |i: usize, at: f64, out: f64, side: f64| -> Point3 {
        let ((px, py), (qx, qy)) = curve[i];
        let (tx, ty) = tangent(i);
        let t = (at - z0) / (z1 - z0);
        [
            px + (qx - px) * t - ty * out + tx * side,
            py + (qy - py) * t + tx * out + ty * side,
            at,
        ]
    };
    // Sólido a lo largo de la curva, entre las alturas `lo` y `hi`, de `out`
    // por fuera del vidrio a `inner` por dentro, `short` más corto en cada
    // extremo.
    let mut strip = |rgb: [u8; 3], [lo, hi]: [f64; 2], out: f64, inner: f64, short: f64| {
        let rings: Vec<Vec<Point3>> = (0..n)
            .map(|i| {
                let side = match i {
                    0 => short,
                    _ if i == n - 1 => -short,
                    _ => 0.0,
                };
                vec![
                    point(i, lo, out, side),
                    point(i, hi, out, side),
                    point(i, hi, -inner, side),
                    point(i, lo, -inner, side),
                ]
            })
            .collect();
        loft_outward(b, rgb, &rings, &[], PART);
    };
    // El vidrio, de 12 mm, entra en los perfiles, también en sus extremos.
    strip(glass, [z0, z1 - 0.015], 0.0, 0.012, 0.005);
    let (foot, rail) = (z0 + WINDSHIELD_FOOT, z1 - WINDSHIELD_RAIL);
    strip(frame, [z0, foot], 0.018, 0.030, 0.0);
    strip(frame, [rail, z1], 0.018, 0.030, 0.0);
    // Parantes entre los perfiles; los de los extremos cubren el canto del
    // vidrio.
    for (i, side) in [
        (0, [-0.01, 0.03]),
        (4, [-0.015, 0.015]),
        (n / 2, [-0.015, 0.015]),
        (n - 5, [-0.015, 0.015]),
        (n - 1, [-0.03, 0.01]),
    ] {
        let ring = [
            point(i, foot, 0.018, side[0]),
            point(i, foot, 0.018, side[1]),
            point(i, foot, -0.030, side[1]),
            point(i, foot, -0.030, side[0]),
        ];
        let (a, c) = (point(i, foot, 0.0, 0.0), point(i, rail, 0.0, 0.0));
        b.prism(frame, &ring, [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una defensa lateral que alcanza las ruedas queda en el tramo más largo
    /// entre ellas; una que no las alcanza, entera; y sin sitio, sin largo.
    #[test]
    fn a_side_guard_fits_between_the_wheels() {
        let wheels = [(2.0, 0.5), (6.0, 0.5), (7.3, 0.5)];
        for (guard, expected) in [
            ([1.0, 9.0], [2.65, 5.35]),
            ([3.0, 5.0], [3.0, 5.0]),
            ([5.0, 12.0], [7.95, 12.0]),
            ([5.6, 7.7], [5.6, 5.6]),
        ] {
            let found = between_wheels(&wheels, guard);
            let near = found
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 1e-9);
            assert!(near, "{guard:?}: {found:?}");
        }
    }
}
