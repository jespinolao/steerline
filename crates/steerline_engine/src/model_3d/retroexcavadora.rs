//! Generador de los modelos 3D de las retroexcavadoras de Steerline en Open
//! CAD Studio: la CASE 580N Series 2 (`build_case`) y la John Deere 310SL MFWD
//! (`build_deere`), cada una dibujada de las láminas de dimensiones de su
//! fabricante con las piezas comunes de este archivo: planchas curvas, brazos
//! de placa, cilindros hidráulicos, vidrios planos y ruedas de neumático liso.

#![allow(clippy::too_many_arguments)]

use std::f64::consts::TAU;

use super::{
    geom::{bind_plan_at, centre_of, cross, extrude_xz, newell, normalize_floored},
    spec::Spec,
    Builder, Ctx, Face, Hub, Point3, WheelPaints,
};

#[derive(Clone, Copy)]
struct BackhoeColors {
    paint: [u8; 3],    // Pintura de la marca: Power Tan de CASE o amarillo John Deere
    trim: [u8; 3],     // Gris oscuro de la cabina, los brazos, los guardabarros y los neumáticos
    steel: [u8; 3],    // Gris acero de llantas, dientes, cuchillas y pisaderas
    glass: [u8; 3],    // Vidrio gris azulado claro
    chrome: [u8; 3],   // Vástagos hidráulicos y pasadores de articulación
    headlamp: [u8; 3], // Focos de trabajo
    taillamp: [u8; 3], // Pilotos traseros, franja reflectante y traba de servicio
    amber: [u8; 3],    // Balizas y luces ámbar del techo
}

impl Default for BackhoeColors {
    fn default() -> Self {
        Self {
            paint: [226, 138, 34],
            trim: [44, 47, 52],
            steel: [86, 92, 100],
            glass: [166, 194, 214],
            chrome: [218, 222, 228],
            headlamp: [244, 246, 248],
            taillamp: [204, 54, 50],
            amber: [236, 162, 34],
        }
    }
}

/// Construye el modelo 3D de una retroexcavadora: la John Deere si su ficha
/// de forma lo dice (`brand = "deere"`), si no la CASE.
pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(BackhoeColors::default, |s| BackhoeColors {
        paint: s.colors.paint,
        trim: s.colors.trim,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
        ..BackhoeColors::default()
    });
    let livery = spec.and_then(|s| s.colors.livery);
    let deere = spec
        .and_then(|s| s.retroexcavadora.as_ref())
        .and_then(|r| r.brand.as_deref())
        == Some("deere");
    if deere {
        return build_deere(
            b,
            c,
            BackhoeColors {
                steel: DEERE_STEEL,
                amber: livery.unwrap_or(DEERE_AMBER),
                ..colors
            },
        );
    }
    build_case(
        b,
        c,
        BackhoeColors {
            steel: CASE_STEEL,
            amber: livery.unwrap_or(CASE_AMBER),
            ..colors
        },
    )
}

/// Placa curva maciza extruida a lo largo de Y en `[y0, y1]`, permitiendo un color
/// distinto para la cara cóncava interior (`inner_rgb`, útil para que el interior
/// hueco de los baldes contraste nítidamente con la cáscara exterior!).
fn curved_shell_y(
    b: &mut Builder,
    outer_rgb: [u8; 3],
    inner_rgb: [u8; 3],
    outer: &[(f64, f64)],
    inner: &[(f64, f64)],
    y: [f64; 2],
) {
    let n = outer.len();
    if n < 2 || inner.len() != n {
        return;
    }
    let [y0, y1] = y;
    let cy = (y0 + y1) * 0.5;
    let mut cx = 0.0;
    let mut cz = 0.0;
    for i in 0..n {
        cx += (outer[i].0 + inner[i].0) / (2.0 * n as f64);
        cz += (outer[i].1 + inner[i].1) / (2.0 * n as f64);
    }

    let add_skin = |b: &mut Builder, rgb: [u8; 3], pts: &[(f64, f64)], ref_pts: &[(f64, f64)]| {
        let mut verts = Vec::with_capacity(2 * n);
        for &(x, z) in pts {
            verts.push([x, y0, z]);
        }
        for &(x, z) in pts {
            verts.push([x, y1, z]);
        }
        let mid = n / 2;
        let i0 = mid.saturating_sub(1);
        let i1 = (i0 + 1).min(n - 1);
        let p0 = verts[i0];
        let p1 = verts[i1];
        let p2 = verts[n + i1];
        let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let norm = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let out_dir = [
            (pts[i0].0 + pts[i1].0) * 0.5 - (ref_pts[i0].0 + ref_pts[i1].0) * 0.5,
            0.0,
            (pts[i0].1 + pts[i1].1) * 0.5 - (ref_pts[i0].1 + ref_pts[i1].1) * 0.5,
        ];
        let flip = norm[0] * out_dir[0] + norm[2] * out_dir[2] < 0.0;
        let faces = (0..n - 1).map(|i| {
            let quad = if flip {
                [i, n + i, n + i + 1, i + 1]
            } else {
                [i, i + 1, n + i + 1, n + i]
            };
            Face::quad(quad)
        });
        b.surface(rgb, &verts, faces);
    };

    add_skin(b, outer_rgb, outer, inner);
    add_skin(b, inner_rgb, inner, outer);

    let inside = [cx, cy, cz];
    b.convex_face(
        outer_rgb,
        [
            [outer[0].0, y0, outer[0].1],
            [inner[0].0, y0, inner[0].1],
            [inner[0].0, y1, inner[0].1],
            [outer[0].0, y1, outer[0].1],
        ],
        inside,
    );
    b.convex_face(
        outer_rgb,
        [
            [outer[n - 1].0, y0, outer[n - 1].1],
            [outer[n - 1].0, y1, outer[n - 1].1],
            [inner[n - 1].0, y1, inner[n - 1].1],
            [inner[n - 1].0, y0, inner[n - 1].1],
        ],
        inside,
    );

    for &(ys, ny_sign) in &[(y0, -1.0_f64), (y1, 1.0_f64)] {
        let mut verts = Vec::with_capacity(2 * n);
        for &(x, z) in outer {
            verts.push([x, ys, z]);
        }
        for &(x, z) in inner {
            verts.push([x, ys, z]);
        }
        let faces = (0..n - 1).map(|i| {
            let p0 = verts[i];
            let p1 = verts[i + 1];
            let p2 = verts[n + i + 1];
            let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let ny = u[2] * v[0] - u[0] * v[2];
            if ny * ny_sign >= 0.0 {
                Face::quad([i, i + 1, n + i + 1, n + i])
            } else {
                Face::quad([i, n + i, n + i + 1, i + 1])
            }
        });
        b.surface(outer_rgb, &verts, faces);
    }
}

/// Malla reglada / loft suave sobre una grilla `rows × cols` de puntos 3D,
/// orientando las normales hacia afuera respecto del punto interior `inside`.
fn smooth_patch(b: &mut Builder, rgb: [u8; 3], grid: &[Vec<Point3>], inside: Point3) {
    let rows = grid.len();
    if rows < 2 || grid[0].len() < 2 {
        return;
    }
    let cols = grid[0].len();
    let mut verts = Vec::with_capacity(rows * cols);
    for r in grid {
        verts.extend_from_slice(r);
    }
    // Orientación según la celda central
    let rm = (rows - 1) / 2;
    let cm = (cols - 1) / 2;
    let a = grid[rm][cm];
    let p1 = grid[rm][cm + 1];
    let p2 = grid[rm + 1][cm + 1];
    let u = [p1[0] - a[0], p1[1] - a[1], p1[2] - a[2]];
    let v = [p2[0] - a[0], p2[1] - a[1], p2[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let out = [a[0] - inside[0], a[1] - inside[1], a[2] - inside[2]];
    let flip = n[0] * out[0] + n[1] * out[1] + n[2] * out[2] < 0.0;

    let mut faces = Vec::with_capacity((rows - 1) * (cols - 1));
    for r in 0..rows - 1 {
        for c in 0..cols - 1 {
            let i00 = r * cols + c;
            let i01 = r * cols + c + 1;
            let i11 = (r + 1) * cols + c + 1;
            let i10 = (r + 1) * cols + c;
            faces.push(Face::quad(if flip {
                [i00, i10, i11, i01]
            } else {
                [i00, i01, i11, i10]
            }));
        }
    }
    b.surface(rgb, &verts, faces);
}

/// Viga prismática orientada en el plano XZ desde `a` hasta `end`.
fn tapered_beam_xz(
    b: &mut Builder,
    rgb: [u8; 3],
    a: (f64, f64),
    ha: f64,
    end: (f64, f64),
    hb: f64,
    y: [f64; 2],
) {
    let dx = end.0 - a.0;
    let dz = end.1 - a.1;
    let len = dx.hypot(dz);
    if len < 1e-9 {
        return;
    }
    let nx = -dz / len;
    let nz = dx / len;
    let ring = [
        (a.0 - nx * ha * 0.5, a.1 - nz * ha * 0.5),
        (end.0 - nx * hb * 0.5, end.1 - nz * hb * 0.5),
        (end.0 + nx * hb * 0.5, end.1 + nz * hb * 0.5),
        (a.0 + nx * ha * 0.5, a.1 + nz * ha * 0.5),
    ];
    extrude_xz(b, rgb, &ring, y);
}

/// Loft entre secciones del mismo número de puntos, con líneas a lo largo
/// (no es `geom::loft_rings`). Cada cara mira hacia fuera del centro de su
/// tramo (`local`: un brazo curvo, un guardabarros) o del centro de toda la
/// pieza (un neumático). `lines` marca los puntos del anillo cuya arista a lo
/// largo se dibuja: el contorno de una superficie redondeada, que lisa no lo
/// tendría. Con `caps`, tapas planas en los extremos.
fn loft_lined(
    b: &mut Builder,
    rgb: [u8; 3],
    sections: &[Vec<Point3>],
    caps: bool,
    local: bool,
    lines: &[usize],
) {
    if sections.len() < 2 {
        return;
    }
    let n = sections[0].len();
    if n < 3 || sections.iter().any(|s| s.len() != n) {
        return;
    }
    let centres: Vec<Point3> = sections.iter().map(|s| centre_of(s)).collect();
    let whole = centre_of(&centres);
    let pts: Vec<Point3> = sections.iter().flatten().copied().collect();
    let mut faces = Vec::with_capacity((sections.len() - 1) * n);
    for s in 0..sections.len() - 1 {
        let (a0, b0) = (s * n, (s + 1) * n);
        let mid = if local {
            let (ca, cb) = (centres[s], centres[s + 1]);
            [
                (ca[0] + cb[0]) * 0.5,
                (ca[1] + cb[1]) * 0.5,
                (ca[2] + cb[2]) * 0.5,
            ]
        } else {
            whole
        };
        for i in 0..n {
            let j = (i + 1) % n;
            let q = [pts[a0 + i], pts[a0 + j], pts[b0 + j], pts[b0 + i]];
            let (nm, fc) = (newell(&q), centre_of(&q));
            let out = [fc[0] - mid[0], fc[1] - mid[1], fc[2] - mid[2]];
            let flip = nm[0] * out[0] + nm[1] * out[1] + nm[2] * out[2] < 0.0;
            let mut face = Face::quad(if flip {
                [a0 + i, b0 + i, b0 + j, a0 + j]
            } else {
                [a0 + i, a0 + j, b0 + j, b0 + i]
            });
            // Aristas a lo largo por el punto `i` y por el `j`.
            let (along_i, along_j) = if flip { (0, 2) } else { (3, 1) };
            if lines.contains(&i) {
                face.line |= 1 << along_i;
            }
            if lines.contains(&j) {
                face.line |= 1 << along_j;
            }
            faces.push(face);
        }
    }
    b.surface(rgb, &pts, faces);
    if caps {
        let last = sections.len() - 1;
        for (ring, toward, group) in [
            (&sections[0], centres[1], 1u32),
            (&sections[last], centres[last - 1], 2u32),
        ] {
            let mut cap = ring.clone();
            if super::facing(&cap, toward) < 0.0 {
                cap.reverse();
            }
            b.polygon(rgb, &cap, group);
        }
    }
}

/// Placa de `y0` a `y1` del polígono convexo `poly` (x, z).
fn slab(b: &mut Builder, rgb: [u8; 3], (y0, y1): (f64, f64), poly: &[[f64; 2]]) {
    let ring = |y: f64| -> Vec<Point3> { poly.iter().map(|&[x, z]| [x, y, z]).collect() };
    loft_lined(b, rgb, &[ring(y0), ring(y1)], true, true, &[]);
}

/// Brazo de placa de `y0` a `y1` por estaciones (borde superior, borde
/// inferior) a lo largo.
fn plate(b: &mut Builder, rgb: [u8; 3], (y0, y1): (f64, f64), stations: &[([f64; 2], [f64; 2])]) {
    let sections: Vec<Vec<Point3>> = stations
        .iter()
        .map(|&(up, low)| {
            vec![
                [up[0], y0, up[1]],
                [up[0], y1, up[1]],
                [low[0], y1, low[1]],
                [low[0], y0, low[1]],
            ]
        })
        .collect();
    loft_lined(b, rgb, &sections, true, true, &[]);
}

/// Estaciones (borde superior, borde inferior) de una pieza curva del plano
/// xz: su eje `(x, z, peralte)` por puntos, con el peralte repartido a ambos
/// lados de la normal del eje (la que mira a la izquierda del avance).
fn spine(axis: &[(f64, f64, f64)]) -> Vec<([f64; 2], [f64; 2])> {
    let n = axis.len();
    (0..n)
        .map(|i| {
            let (p, q) = (axis[i.saturating_sub(1)], axis[(i + 1).min(n - 1)]);
            let (dx, dz) = (q.0 - p.0, q.1 - p.1);
            let len = dx.hypot(dz).max(1e-9);
            let (nx, nz) = (-dz / len, dx / len);
            let (x, z, depth) = axis[i];
            let half = depth * 0.5;
            (
                [x + nx * half, z + nz * half],
                [x - nx * half, z - nz * half],
            )
        })
        .collect()
}

/// Cilindro de `sides` lados y radio `r` entre `p0` y `p1`, con sus tapas.
/// Fuera del eje y, dibuja a lo largo las dos aristas del plano xz (el
/// contorno del cilindro en la vista lateral).
fn rod(b: &mut Builder, rgb: [u8; 3], p0: Point3, p1: Point3, r: f64, sides: usize) {
    let u = normalize_floored([p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]]);
    let along_y = u[1].abs() > 0.85;
    let v = normalize_floored(cross(
        u,
        if along_y {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        },
    ));
    let w = cross(u, v);
    let ring = |c: Point3| -> Vec<Point3> {
        (0..sides)
            .map(|i| {
                let (s, co) = (TAU * i as f64 / sides as f64).sin_cos();
                [
                    c[0] + r * (co * v[0] + s * w[0]),
                    c[1] + r * (co * v[1] + s * w[1]),
                    c[2] + r * (co * v[2] + s * w[2]),
                ]
            })
            .collect()
    };
    let lines: &[usize] = if along_y { &[] } else { &[0, sides / 2] };
    loft_lined(b, rgb, &[ring(p0), ring(p1)], true, true, lines);
}

/// Cilindro hidráulico: camisa oscura de `p0` al 55 % y vástago cromado
/// hasta `p1`.
fn cylinder(b: &mut Builder, col: BackhoeColors, p0: Point3, p1: Point3, r: f64) {
    let m = [
        p0[0] + (p1[0] - p0[0]) * 0.55,
        p0[1] + (p1[1] - p0[1]) * 0.55,
        p0[2] + (p1[2] - p0[2]) * 0.55,
    ];
    rod(b, col.trim, p0, m, r, 12);
    rod(b, col.chrome, m, p1, r * 0.58, 10);
}

/// Viga de sección rectangular entre dos puntos: `wide` en la dirección de
/// x (perpendicular a la viga) y `thick` a través.
fn beam(b: &mut Builder, rgb: [u8; 3], p0: Point3, p1: Point3, (wide, thick): (f64, f64)) {
    let u = normalize_floored([p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]]);
    let v = normalize_floored(cross(u, [1.0, 0.0, 0.0]));
    let w = cross(u, v);
    let ring = |c: Point3| -> Vec<Point3> {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .iter()
            .map(|&(a, t)| {
                std::array::from_fn(|k| c[k] + a * wide * 0.5 * w[k] + t * thick * 0.5 * v[k])
            })
            .collect()
    };
    loft_lined(b, rgb, &[ring(p0), ring(p1)], true, true, &[]);
}

/// Banda en arco sobre una rueda de centro (`xc`, `zc`): radio interior
/// `r_in` y espesor `thick`, entre los ángulos `from` y `to` (desde la cola,
/// hacia arriba) y a lo ancho de `y0` a `y1`.
fn arc_band(
    b: &mut Builder,
    rgb: [u8; 3],
    (xc, zc): (f64, f64),
    (r_in, thick): (f64, f64),
    (from, to): (f64, f64),
    (y0, y1): (f64, f64),
) {
    let steps = 16usize;
    let sections: Vec<Vec<Point3>> = (0..=steps)
        .map(|i| {
            let (s, c) = (from + (to - from) * i as f64 / steps as f64).sin_cos();
            let r_out = r_in + thick;
            vec![
                [xc + r_in * c, y0, zc + r_in * s],
                [xc + r_out * c, y0, zc + r_out * s],
                [xc + r_out * c, y1, zc + r_out * s],
                [xc + r_in * c, y1, zc + r_in * s],
            ]
        })
        .collect();
    loft_lined(b, rgb, &sections, true, true, &[]);
}

/// Vidrio plano del cuadrilátero `q`, en una grilla de 6 × 6 celdas
/// coplanares: solo su borde se dibuja.
fn pane(b: &mut Builder, rgb: [u8; 3], q: [Point3; 4], inside: Point3) {
    let cells = 6;
    let grid: Vec<Vec<Point3>> = (0..=cells)
        .map(|r| {
            let v = r as f64 / cells as f64;
            (0..=cells)
                .map(|c| {
                    let u = c as f64 / cells as f64;
                    std::array::from_fn(|k| {
                        let bottom = q[0][k] + (q[1][k] - q[0][k]) * u;
                        let top = q[3][k] + (q[2][k] - q[3][k]) * u;
                        bottom + (top - bottom) * v
                    })
                })
                .collect()
        })
        .collect();
    smooth_patch(b, rgb, &grid, inside);
}

/// Perfil de la cara interior de una plancha curva: `outer` desplazado
/// `thick` hacia `cavity`, con inglete en cada vértice (el espesor se
/// mantiene a ambos lados).
fn inner_profile(outer: &[(f64, f64)], thick: f64, cavity: (f64, f64)) -> Vec<(f64, f64)> {
    let m = outer.len();
    let normals: Vec<(f64, f64)> = outer
        .windows(2)
        .map(|w| {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = dx.hypot(dz).max(1e-9);
            let n = (-dz / len, dx / len);
            let mid = ((w[0].0 + w[1].0) * 0.5, (w[0].1 + w[1].1) * 0.5);
            if n.0 * (cavity.0 - mid.0) + n.1 * (cavity.1 - mid.1) < 0.0 {
                (-n.0, -n.1)
            } else {
                n
            }
        })
        .collect();
    (0..m)
        .map(|k| {
            let n = if k == 0 {
                normals[0]
            } else if k == m - 1 {
                normals[m - 2]
            } else {
                let (a, c) = (normals[k - 1], normals[k]);
                let s = (a.0 + c.0, a.1 + c.1);
                let l = s.0.hypot(s.1).max(1e-9);
                let cos_half = ((s.0 * a.0 + s.1 * a.1) / l).max(0.5);
                (s.0 / l / cos_half, s.1 / l / cos_half)
            };
            (outer[k].0 + thick * n.0, outer[k].1 + thick * n.1)
        })
        .collect()
}

/// Rueda de retroexcavadora: neumático liso de hombros redondeados (contorno
/// redondo en toda vista, sin tacos), llanta de tambor con su pestaña y cubo
/// planetario, en los colores `(neumático, llanta, cubo)`. `rim` es el radio
/// del aro sobre el del neumático y `y_in`, el lado de la máquina.
fn rubber_wheel(
    b: &mut Builder,
    (tyre, rim_rgb, hub): ([u8; 3], [u8; 3], [u8; 3]),
    xc: f64,
    (y_in, y_out): (f64, f64),
    r: f64,
    rim: f64,
    segs: usize,
) {
    let sign = if y_out >= y_in { 1.0 } else { -1.0 };
    let w = (y_out - y_in).abs();
    let at = |t: f64| y_in + sign * w * t;
    let ring = |y: f64, rad: f64| -> Vec<Point3> {
        (0..segs)
            .map(|i| {
                let (s, c) = (TAU * i as f64 / segs as f64).sin_cos();
                [xc + rad * c, y, r + rad * s]
            })
            .collect()
    };
    let rubber = [
        ring(at(0.06), rim * r),
        ring(at(0.0), 0.80 * r),
        ring(at(0.08), r),
        ring(at(0.36), r),
        ring(at(0.64), r),
        ring(at(0.92), r),
        ring(at(1.0), 0.80 * r),
        ring(at(0.95), rim * 1.03 * r),
    ];
    loft_lined(b, tyre, &rubber, false, false, &[]);
    // Tambor de la llanta con su cara hundida, pestaña y cubo.
    let face = at(0.84);
    loft_lined(
        b,
        rim_rgb,
        &[ring(at(0.10), rim * r), ring(face, rim * r)],
        true,
        false,
        &[],
    );
    loft_lined(
        b,
        rim_rgb,
        &[
            ring(at(0.95) - sign * 0.004, rim * 1.03 * r),
            ring(face, rim * 0.97 * r),
        ],
        false,
        false,
        &[],
    );
    loft_lined(
        b,
        hub,
        &[ring(face - sign * 0.02, 0.24 * r), ring(at(0.97), 0.20 * r)],
        true,
        false,
        &[],
    );
}

/// Eje `(x, z, peralte)` de un brazo de cargadora en cuello de cisne: tramo
/// recto desde la torre, codo en curva de Bézier tangente a ambos tramos,
/// que empieza a `bend.0` del vértice `corner` hacia la torre y termina a
/// `bend.1` hacia el pasador del balde, y tramo recto hasta ese pasador. El
/// peralte es `depth.0` en la torre y baja `depth.1` hasta el pasador.
fn gooseneck(
    tower: (f64, f64),
    corner: (f64, f64),
    hinge: (f64, f64),
    bend: (f64, f64),
    depth: (f64, f64),
) -> Vec<(f64, f64, f64)> {
    let toward = |from: (f64, f64), to: (f64, f64), d: f64| -> (f64, f64) {
        let (dx, dz) = (to.0 - from.0, to.1 - from.1);
        let len = dx.hypot(dz);
        (from.0 + dx / len * d, from.1 + dz / len * d)
    };
    let (k1, k2) = (toward(corner, tower, bend.0), toward(corner, hinge, bend.1));
    let mut axis: Vec<(f64, f64)> = (0..4)
        .map(|i| {
            let t = i as f64 / 4.0;
            (
                tower.0 + (k1.0 - tower.0) * t,
                tower.1 + (k1.1 - tower.1) * t,
            )
        })
        .collect();
    axis.extend((0..6).map(|i| {
        let t = i as f64 / 6.0;
        let u = 1.0 - t;
        (
            u * u * k1.0 + 2.0 * u * t * corner.0 + t * t * k2.0,
            u * u * k1.1 + 2.0 * u * t * corner.1 + t * t * k2.1,
        )
    }));
    axis.extend((0..=3).map(|i| {
        let t = i as f64 / 3.0;
        (k2.0 + (hinge.0 - k2.0) * t, k2.1 + (hinge.1 - k2.1) * t)
    }));
    let last = (axis.len() - 1) as f64;
    axis.iter()
        .enumerate()
        .map(|(i, &(x, z))| (x, z, depth.0 - depth.1 * i as f64 / last))
        .collect()
}

// =============================================================================
// CASE 580N SERIES 2 · 4×4
// =============================================================================

/// Gris acero de las llantas, del interior de los cucharones, de los dientes
/// y de las pisaderas de la CASE.
const CASE_STEEL: [u8; 3] = [104, 108, 115];
/// Baliza ámbar del techo, si la ficha de forma no la da en `livery`.
const CASE_AMBER: [u8; 3] = [238, 168, 74];

/// CASE 580N Series 2 · 4×4 en la postura de las láminas de dimensiones de
/// la ficha CCEEO296: cucharón de uso general de 93″ apoyado en el suelo,
/// retroexcavadora plegada con la pluma alta y el brazo hacia atrás, y
/// estabilizadores recogidos. Pintura Power Tan en brazos, capó, pluma y
/// brazo; gris oscuro en la cabina, el techo, los guardabarros, el chasis,
/// los cucharones y los estabilizadores. Medidas en m desde el filo del
/// cucharón (x), el eje de la máquina (y, a la izquierda) y el suelo (z).
fn build_case(b: &mut Builder, c: &Ctx, col: BackhoeColors) -> (Hub, WheelPaints) {
    bind_plan_at(b, c, col.paint, 0.72);
    let (l, h, hw) = (c.l, c.h, c.half());
    let xf = c.unit.steer_axle.as_ref().map_or(2.080, |a| a.position);
    let xr = c.unit.rear_axle.position;
    let radius = |x: f64, or: f64| {
        c.wheels
            .iter()
            .find(|w| (w.x - x).abs() < 0.2)
            .map_or(or, |w| w.radius)
    };
    let (rf, rr) = (radius(xf, 0.4155), radius(xr, 0.657));
    // Centro de giro de la pluma, 1,115 m detrás del eje trasero (cota N).
    let xs = xr + 1.115;
    let span = |s: f64, a: f64, z: f64| if s > 0.0 { (a, z) } else { (-z, -a) };

    // 1. Ruedas: neumáticos 12 × 16,5 delante y 19,5L × 24 detrás.
    for w in &c.wheels {
        let (y_in, y_out) = if w.left + w.right > 0.0 {
            (w.left, w.right)
        } else {
            (w.right, w.left)
        };
        let segs = if w.radius > 0.5 { 32 } else { 28 };
        // Aro de 24″ en el 19,5L × 24 (Ø 1,314 m) y de 16,5″ en el 12 × 16,5
        // (Ø 0,831 m).
        let rim = if w.radius > 0.5 { 0.47 } else { 0.51 };
        rubber_wheel(
            b,
            (col.trim, col.steel, col.trim),
            w.x,
            (y_in, y_out),
            w.radius,
            rim,
            segs,
        );
    }

    // 2. Cucharón de uso general de 93″ apoyado en el suelo: envolvente
    // (piso, talón, respaldo y reborde) entre dos placas laterales, dientes
    // atornillados en el filo y orejas de los pasadores.
    let wrap = [
        (0.10, 0.0),
        (0.42, 0.0),
        (0.68, 0.014),
        (0.83, 0.075),
        (0.93, 0.20),
        (0.975, 0.40),
        (0.965, 0.62),
        (0.915, 0.80),
        (0.83, 0.925),
        (0.70, 0.975),
        (0.58, 0.975),
    ];
    let t_side = 0.035;
    let inner = inner_profile(&wrap, 0.03, (0.55, 0.55));
    curved_shell_y(
        b,
        col.trim,
        col.steel,
        &wrap,
        &inner,
        [-hw + t_side, hw - t_side],
    );
    let side_plate: Vec<[f64; 2]> = wrap.iter().map(|&(x, z)| [x, z]).collect();
    for s in [-1.0, 1.0] {
        slab(b, col.trim, span(s, hw - t_side, hw), &side_plate);
    }
    for k in 0..8 {
        let y = -hw + 0.16 + (2.0 * hw - 0.32) * k as f64 / 7.0;
        slab(
            b,
            col.steel,
            (y - 0.036, y + 0.036),
            &[[0.0, 0.004], [0.20, 0.0], [0.21, 0.05], [0.0, 0.024]],
        );
    }
    for s in [-1.0, 1.0] {
        // Oreja del pasador del brazo (abajo) y de la biela (arriba).
        slab(
            b,
            col.trim,
            span(s, 0.45, 0.49),
            &[[0.93, 0.14], [1.10, 0.22], [1.10, 0.40], [0.99, 0.48]],
        );
        slab(
            b,
            col.trim,
            span(s, 0.662, 0.70),
            &[[0.93, 0.78], [1.06, 0.80], [1.06, 0.93], [0.90, 0.95]],
        );
        rod(
            b,
            col.chrome,
            [1.04, s * 0.44, 0.30],
            [1.04, s * 0.63, 0.30],
            0.03,
            10,
        );
        rod(
            b,
            col.chrome,
            [0.99, s * 0.60, 0.86],
            [0.99, s * 0.71, 0.86],
            0.03,
            10,
        );
    }

    // 3. Brazos de levante: placa curva desde la torre, junto a la cabina,
    // hasta el pasador del cucharón; tubo transversal, torre, cilindros de
    // levante bajo los brazos y, encima, el volteo de cilindros invertidos
    // con su palanca y su biela.
    // Eje del brazo (lámina de la cargadora, p. 7): tramo recto desde la
    // torre, codo sobre el frente de la rueda delantera (curva de Bézier
    // tangente a ambos tramos) y tramo casi vertical hasta el pasador; el
    // peralte baja de 0,22 a 0,16 m.
    let arm = spine(&gooseneck(
        (3.08, 1.59),
        (1.33, 1.36),
        (1.065, 0.29),
        (0.36, 0.34),
        (0.22, 0.06),
    ));
    for s in [-1.0, 1.0] {
        plate(b, col.paint, span(s, 0.51, 0.61), &arm);
        slab(
            b,
            col.trim,
            span(s, 0.40, 0.505),
            &[
                [2.84, 0.94],
                [3.12, 0.94],
                [3.12, 1.82],
                [3.00, 1.90],
                [2.88, 1.82],
            ],
        );
        rod(
            b,
            col.chrome,
            [3.00, s * 0.40, 1.58],
            [3.00, s * 0.645, 1.58],
            0.035,
            10,
        );
        // Cilindro de levante: base en una oreja del chasis y vástago al brazo.
        slab(
            b,
            col.trim,
            span(s, 0.36, 0.40),
            &[[2.40, 0.80], [2.52, 0.80], [2.52, 0.96], [2.40, 0.96]],
        );
        cylinder(
            b,
            col,
            [2.46, s * 0.455, 0.88],
            [1.80, s * 0.455, 1.35],
            0.055,
        );
        // Volteo: palanca sobre el codo del brazo, biela al cucharón y
        // cilindro invertido casi horizontal desde lo alto de la torre.
        let (low, top) = ((1.36, 0.98), (1.56, 1.84));
        tapered_beam_xz(b, col.trim, low, 0.11, top, 0.09, {
            let (a, z) = span(s, 0.615, 0.665);
            [a, z]
        });
        tapered_beam_xz(b, col.trim, low, 0.07, (0.99, 0.86), 0.07, {
            let (a, z) = span(s, 0.62, 0.66);
            [a, z]
        });
        rod(
            b,
            col.chrome,
            [1.458, s * 0.50, 1.401],
            [1.458, s * 0.675, 1.401],
            0.03,
            10,
        );
        slab(
            b,
            col.trim,
            span(s, 0.505, 0.70),
            &[[2.90, 1.74], [3.04, 1.74], [3.04, 1.90], [2.92, 1.90]],
        );
        cylinder(
            b,
            col,
            [2.96, s * 0.64, 1.82],
            [top.0, s * 0.64, top.1],
            0.055,
        );
    }
    rod(
        b,
        col.paint,
        [1.56, -0.51, 1.38],
        [1.56, 0.51, 1.38],
        0.07,
        14,
    );

    // 4. Capó Power Tan de hombros redondeados, bajando hacia la parrilla
    // negra del frente; franja reflectante roja a cada lado, parachoques,
    // chasis y ejes.
    let hood_ring = |x: f64, top: f64| -> Vec<Point3> {
        let (half, zb) = (0.40, 0.94);
        vec![
            [x, -half, zb],
            [x, half, zb],
            [x, half, top - 0.13],
            [x, half - 0.045, top - 0.035],
            [x, half - 0.12, top],
            [x, -(half - 0.12), top],
            [x, -(half - 0.045), top - 0.035],
            [x, -half, top - 0.13],
        ]
    };
    let hood: Vec<Vec<Point3>> = [
        (1.76, 1.55),
        (1.80, 1.60),
        (2.10, 1.67),
        (2.50, 1.75),
        (2.85, 1.83),
        (3.13, 1.88),
    ]
    .iter()
    .map(|&(x, top)| hood_ring(x, top))
    .collect();
    loft_lined(b, col.paint, &hood, true, true, &[3, 6]);
    b.cuboid(col.trim, [1.735, 1.765], [-0.35, 0.35], [0.98, 1.46]);
    for k in 0..4 {
        let z = 1.06 + 0.10 * k as f64;
        b.cuboid(col.steel, [1.725, 1.735], [-0.30, 0.30], [z, z + 0.03]);
    }
    for s in [-1.0, 1.0] {
        let (a, z) = span(s, 0.400, 0.405);
        b.cuboid(col.taillamp, [2.25, 2.95], [a, z], [1.27, 1.32]);
    }
    b.cuboid(col.trim, [1.62, 1.78], [-0.44, 0.44], [0.50, 0.94]);
    b.cuboid(col.trim, [1.62, 5.10], [-0.36, 0.36], [0.48, 0.94]);
    rod(b, col.trim, [xf, -0.70, rf], [xf, 0.70, rf], 0.085, 12);
    b.cuboid(
        col.trim,
        [xf - 0.15, xf + 0.15],
        [-0.20, 0.20],
        [rf - 0.14, rf + 0.14],
    );
    rod(b, col.trim, [xr, -0.56, rr], [xr, 0.56, rr], 0.12, 12);
    b.cuboid(
        col.trim,
        [xr - 0.20, xr + 0.20],
        [-0.24, 0.24],
        [rr - 0.20, rr + 0.20],
    );
    // Caja de pisadera bajo la puerta izquierda y estanque a la derecha.
    for s in [-1.0, 1.0] {
        let (a, z) = span(s, 0.36, 0.80);
        b.cuboid(col.trim, [2.70, 3.52], [a, z], [0.50, 1.02]);
    }
    b.cuboid(col.steel, [2.84, 3.36], [0.80, 0.84], [0.62, 0.66]);

    // 5. Guardabarros traseros en arco.
    for s in [-1.0, 1.0] {
        arc_band(
            b,
            col.trim,
            (xr, rr),
            (rr + 0.07, 0.045),
            (18f64.to_radians(), 155f64.to_radians()),
            span(s, 0.52, 1.07),
        );
    }

    // 6. Cabina ROPS/FOPS cerrada (techo a 2,717 m): cuerpo gris oscuro con
    // vidrios claros por fuera, puerta con travesaño, techo con alero,
    // focos, baliza, espejos, escape y prefiltro.
    let h_cab = 2.717_f64.min(h - 0.30);
    let (cx0, cx1, half_cab) = (3.15, 4.86, 0.64);
    let (z_floor, z_waist, z_eave) = (1.02, 1.46, 2.56);
    slab(
        b,
        col.trim,
        (-half_cab, half_cab),
        &[
            [cx0 - 0.02, z_floor],
            [3.50, z_floor],
            [3.50, z_waist],
            [cx0, z_waist],
        ],
    );
    b.cuboid(col.trim, [3.50, cx1], [-0.50, 0.50], [z_floor, z_waist]);
    slab(
        b,
        col.trim,
        (-half_cab, half_cab),
        &[
            [cx0, z_waist],
            [cx1, z_waist],
            [cx1, z_eave],
            [cx0 + 0.07, z_eave],
        ],
    );
    let inside: Point3 = [(cx0 + cx1) * 0.5, 0.0, 2.0];
    let front_x = |z: f64| cx0 + 0.07 * (z - z_waist) / (z_eave - z_waist);
    for s in [-1.0, 1.0] {
        let y = s * (half_cab + 0.005);
        for q in [
            [[3.21, 1.08], [3.45, 1.08], [3.45, 1.41], [3.21, 1.41]],
            [
                [front_x(1.53) + 0.07, 1.53],
                [3.98, 1.53],
                [3.98, 2.48],
                [front_x(2.48) + 0.07, 2.48],
            ],
            [[4.06, 1.53], [4.78, 1.53], [4.78, 2.48], [4.06, 2.48]],
        ] {
            pane(b, col.glass, q.map(|[x, z]| [x, y, z]), inside);
        }
    }
    // Parabrisas en el plano inclinado del frente y luneta trasera.
    let (nx, nz) = {
        let (dx, dz) = (0.07_f64, z_eave - z_waist);
        let len = dx.hypot(dz);
        (-dz / len, dx / len)
    };
    let wind = |y: f64, z: f64| -> Point3 { [front_x(z) + 0.005 * nx, y, z + 0.005 * nz] };
    pane(
        b,
        col.glass,
        [
            wind(-0.56, 1.60),
            wind(0.56, 1.60),
            wind(0.56, 2.48),
            wind(-0.56, 2.48),
        ],
        inside,
    );
    pane(
        b,
        col.glass,
        [
            [cx1 + 0.005, -0.56, 1.53],
            [cx1 + 0.005, 0.56, 1.53],
            [cx1 + 0.005, 0.56, 2.48],
            [cx1 + 0.005, -0.56, 2.48],
        ],
        inside,
    );
    // Techo con alero y biseles.
    let roof_ring = |x: f64, inset: f64| -> Vec<Point3> {
        let hy = 0.74 - inset;
        let edge = 2.655 - inset * 0.5;
        vec![
            [x, -hy, z_eave],
            [x, hy, z_eave],
            [x, hy, edge],
            [x, hy - 0.06, h_cab - inset * 0.3],
            [x, -(hy - 0.06), h_cab - inset * 0.3],
            [x, -hy, edge],
        ]
    };
    let roof: Vec<Vec<Point3>> = [(3.04, 0.05), (3.10, 0.0), (4.90, 0.0), (4.96, 0.05)]
        .iter()
        .map(|&(x, inset)| roof_ring(x, inset))
        .collect();
    loft_lined(b, col.trim, &roof, true, true, &[]);
    for (a, z) in [(0.14, 0.26), (0.46, 0.58)] {
        for s in [-1.0, 1.0] {
            let (y0, y1) = span(s, a, z);
            b.cuboid(col.headlamp, [3.035, 3.045], [y0, y1], [2.585, 2.625]);
        }
    }
    for s in [-1.0, 1.0] {
        let (y0, y1) = span(s, 0.40, 0.52);
        b.cuboid(col.headlamp, [4.955, 4.965], [y0, y1], [2.585, 2.625]);
        // Focos delanteros en los pilares, pilotos traseros y espejos.
        let (y0, y1) = span(s, 0.50, 0.60);
        b.cuboid(col.headlamp, [3.12, 3.20], [y0, y1], [2.06, 2.16]);
        let (y0, y1) = span(s, 0.46, 0.60);
        b.cuboid(col.taillamp, [cx1, cx1 + 0.015], [y0, y1], [1.50, 1.58]);
        rod(
            b,
            col.trim,
            [3.20, s * half_cab, 2.32],
            [3.10, s * 0.90, 2.34],
            0.014,
            8,
        );
        let (y0, y1) = span(s, 0.86, 0.98);
        b.cuboid(col.trim, [3.06, 3.12], [y0, y1], [2.12, 2.40]);
    }
    rod(
        b,
        col.amber,
        [3.36, 0.30, h_cab - 0.01],
        [3.36, 0.30, h_cab + 0.09],
        0.065,
        12,
    );
    // Tubo de escape sobre la torre izquierda, delante del pilar de la
    // cabina, con la boca biselada a 2,623 m (la altura de la ficha), y
    // prefiltro de aire sobre el capó.
    let stack = |z: f64, slant: f64| -> Vec<Point3> {
        (0..14)
            .map(|i| {
                let (s, co) = (TAU * i as f64 / 14.0).sin_cos();
                [
                    2.95 + 0.055 * co,
                    0.445 + 0.055 * s,
                    z - slant * 0.5 * (1.0 - co),
                ]
            })
            .collect()
    };
    loft_lined(
        b,
        col.trim,
        &[stack(1.78, 0.0), stack(2.623, 0.08)],
        true,
        true,
        &[0, 7],
    );
    rod(
        b,
        col.trim,
        [2.62, 0.16, 1.70],
        [2.62, 0.16, 1.92],
        0.075,
        14,
    );

    // 7. Bastidor trasero, torre de giro Power Tan con su pivote y
    // estabilizadores de ala recogidos, con sus zapatas y cilindros.
    b.cuboid(col.trim, [4.40, 5.16], [-0.40, 0.40], [0.56, 1.22]);
    slab(
        b,
        col.paint,
        (-0.25, 0.25),
        &[
            [5.08, 0.66],
            [6.02, 0.62],
            [6.10, 0.92],
            [6.00, 1.12],
            [5.70, 1.36],
            [5.20, 1.46],
        ],
    );
    for s in [-1.0, 1.0] {
        let (p0, p1) = ([xs - 0.30, s * 0.42, 0.66], [xs - 0.04, s * 0.76, 1.84]);
        beam(b, col.trim, p0, p1, (0.15, 0.10));
        let (y0, y1) = span(s, 0.76, 0.86);
        b.cuboid(col.trim, [xs - 0.19, xs + 0.11], [y0, y1], [1.70, 2.00]);
        let on_leg = |t: f64| -> Point3 { std::array::from_fn(|k| p0[k] + (p1[k] - p0[k]) * t) };
        cylinder(b, col, [xs - 0.40, s * 0.36, 1.20], on_leg(0.75), 0.045);
    }

    // 8. Pluma Power Tan desde el pie, atrás en la torre, alta e inclinada
    // hacia la cabina como en la lámina de CASE, con su nudo en lo más alto
    // (3,368 m) y el cilindro de la pluma por detrás.
    let boom_axis = [
        (xs + 0.46, 0.84, 0.28),
        (xs + 0.40, 1.34, 0.34),
        (xs + 0.28, 1.84, 0.38),
        (xs + 0.12, 2.32, 0.38),
        (xs - 0.06, 2.72, 0.34),
        (xs - 0.24, 3.02, 0.30),
        (xs - 0.36, 3.17, 0.28),
    ];
    plate(b, col.paint, (-0.13, 0.13), &spine(&boom_axis));
    let knot = (xs - 0.36, h - 0.198);
    let knot_ring: Vec<[f64; 2]> = (0..12)
        .map(|i| {
            let a = TAU * i as f64 / 12.0;
            if i == 3 {
                [knot.0, h]
            } else {
                [knot.0 + 0.198 * a.cos(), knot.1 + 0.198 * a.sin()]
            }
        })
        .collect();
    slab(b, col.paint, (-0.15, 0.15), &knot_ring);
    rod(
        b,
        col.chrome,
        [knot.0, -0.17, knot.1],
        [knot.0, 0.17, knot.1],
        0.035,
        10,
    );
    rod(
        b,
        col.chrome,
        [xs + 0.46, -0.27, 0.84],
        [xs + 0.46, 0.27, 0.84],
        0.035,
        10,
    );
    cylinder(
        b,
        col,
        [xs + 0.71, 0.0, 0.98],
        [xs + 0.40, 0.0, 2.30],
        0.065,
    );

    // 9. Brazo de excavación hacia atrás y abajo, con su palanca sobre el
    // nudo, el cilindro del brazo a lo largo de la pluma y el del cucharón
    // sobre el brazo.
    let d0 = knot;
    let d1 = (l - 0.19, 2.16);
    let (ux, uz) = {
        let (dx, dz) = (d1.0 - d0.0, d1.1 - d0.1);
        let len = dx.hypot(dz);
        (dx / len, dz / len)
    };
    let length = (d1.0 - d0.0).hypot(d1.1 - d0.1);
    let (nx, nz) = (-uz, ux);
    let along =
        |s: f64, off: f64| -> [f64; 2] { [d0.0 + ux * s + nx * off, d0.1 + uz * s + nz * off] };
    let dipper: Vec<([f64; 2], [f64; 2])> = [
        (-0.16, -0.08, 0.08),
        (0.0, -0.15, 0.15),
        (0.55, -0.16, 0.13),
        (length * 0.75, -0.12, 0.10),
        (length, -0.09, 0.08),
    ]
    .iter()
    .map(|&(s, lo, hi)| (along(s, hi), along(s, lo)))
    .collect();
    plate(b, col.paint, (-0.10, 0.10), &dipper);
    let lever = along(-0.16, 0.0);
    cylinder(
        b,
        col,
        [xs + 0.06, 0.0, 1.86],
        [lever[0], 0.0, lever[1]],
        0.06,
    );
    let knuckle = (l - 0.05, d1.1 + 0.10);
    let c0 = along(0.35, 0.20);
    cylinder(
        b,
        col,
        [c0[0], 0.0, c0[1]],
        [knuckle.0, 0.0, knuckle.1],
        0.05,
    );

    // 10. Cucharón trasero universal de 30″ plegado bajo el brazo: plancha en
    // J abierta hacia la pluma, placas laterales, dientes, bielas y el nudo
    // de las bielas en la cola (7,119 m).
    let jb = [
        (d1.0 + 0.06, d1.1 - 0.05),
        (d1.0 + 0.13, d1.1 - 0.20),
        (d1.0 + 0.15, d1.1 - 0.38),
        (d1.0 + 0.10, d1.1 - 0.56),
        (d1.0 - 0.02, d1.1 - 0.70),
        (d1.0 - 0.20, d1.1 - 0.78),
        (d1.0 - 0.42, d1.1 - 0.78),
        (d1.0 - 0.62, d1.1 - 0.70),
        (d1.0 - 0.76, d1.1 - 0.56),
        (d1.0 - 0.84, d1.1 - 0.40),
    ];
    let bk = 0.381;
    let jb_inner = inner_profile(&jb, 0.025, (d1.0 - 0.33, d1.1 - 0.40));
    curved_shell_y(
        b,
        col.trim,
        col.steel,
        &jb,
        &jb_inner,
        [-bk + 0.025, bk - 0.025],
    );
    let jb_side: Vec<[f64; 2]> = jb.iter().map(|&(x, z)| [x, z]).collect();
    for s in [-1.0, 1.0] {
        slab(b, col.trim, span(s, bk - 0.025, bk), &jb_side);
    }
    let lip = jb[9];
    let (tx, tz) = {
        let (dx, dz) = (lip.0 - jb[8].0, lip.1 - jb[8].1);
        let len = dx.hypot(dz);
        (dx / len, dz / len)
    };
    for k in 0..5 {
        let y = -0.30 + 0.15 * k as f64;
        tapered_beam_xz(
            b,
            col.steel,
            lip,
            0.05,
            (lip.0 + tx * 0.14, lip.1 + tz * 0.14),
            0.02,
            [y - 0.025, y + 0.025],
        );
    }
    // Orejas del cucharón por fuera del brazo (±0,10 m), bielas guía desde los
    // costados del brazo y bielas de empuje por fuera de las orejas.
    let ear = (d1.0 + 0.06, d1.1 - 0.02);
    for s in [-1.0, 1.0] {
        slab(
            b,
            col.trim,
            span(s, 0.105, 0.145),
            &[
                [d1.0 - 0.10, d1.1 - 0.10],
                [d1.0 + 0.12, d1.1 - 0.14],
                [d1.0 + 0.12, d1.1 + 0.06],
                [d1.0 - 0.06, d1.1 + 0.08],
            ],
        );
        let (y0, y1) = span(s, 0.102, 0.132);
        tapered_beam_xz(
            b,
            col.trim,
            (d1.0 - 0.30, d1.1 + 0.12),
            0.07,
            knuckle,
            0.07,
            [y0, y1],
        );
        let (y0, y1) = span(s, 0.148, 0.178);
        tapered_beam_xz(b, col.trim, knuckle, 0.07, ear, 0.07, [y0, y1]);
    }
    slab(
        b,
        col.trim,
        (-0.18, 0.18),
        &[
            [knuckle.0 - 0.06, knuckle.1 - 0.06],
            [l, knuckle.1 - 0.035],
            [l, knuckle.1 + 0.035],
            [knuckle.0 - 0.06, knuckle.1 + 0.06],
        ],
    );
    for (x, z, half) in [
        (d1.0, d1.1, 0.40),
        (knuckle.0, knuckle.1, 0.20),
        (ear.0, ear.1, 0.20),
    ] {
        rod(b, col.chrome, [x, -half, z], [x, half, z], 0.03, 10);
    }

    (
        Hub::Steel,
        WheelPaints {
            tyre: col.trim,
            rim: col.steel,
        },
    )
}

// =============================================================================
// JOHN DEERE 310SL · MFWD
// =============================================================================

/// Gris acero de la cuchilla del balde, de los dientes del cucharón, de las
/// barras de la parrilla y de la pisadera de la Deere.
const DEERE_STEEL: [u8; 3] = [104, 108, 115];
/// Luces ámbar de las esquinas delanteras del techo, si la ficha de forma no
/// las da en `livery`.
const DEERE_AMBER: [u8; 3] = [238, 168, 74];

/// John Deere 310SL MFWD en la postura de la lámina de dimensiones de la
/// ficha de Deere (p. 20): balde reforzado de 0,86 m³ apoyado en el suelo,
/// retroexcavadora plegada para el transporte (pluma alta, brazo colgando
/// hacia atrás y cucharón recogido bajo él) y estabilizadores recogidos.
/// Amarillo en el capó, el chasis, las torres y los cilindros de levante, los
/// baldes, la torre de giro, los estabilizadores, el techo y las llantas;
/// gris oscuro en los brazos de la cargadora, la pluma, el brazo, la cabina,
/// los guardabarros, la cubierta y la parrilla del capó y los neumáticos.
/// Medidas en m desde la cuchilla del balde (x), el eje de la máquina (y, a
/// la izquierda) y el suelo (z).
fn build_deere(b: &mut Builder, c: &Ctx, col: BackhoeColors) -> (Hub, WheelPaints) {
    bind_plan_at(b, c, col.paint, 0.72);
    let (l, h) = (c.l, c.h);
    let xf = c.unit.steer_axle.as_ref().map_or(1.960, |a| a.position);
    let xr = c.unit.rear_axle.position;
    let radius = |x: f64, or: f64| {
        c.wheels
            .iter()
            .find(|w| (w.x - x).abs() < 0.2)
            .map_or(or, |w| w.radius)
    };
    let (rf, rr) = (radius(xf, 0.483), radius(xr, 0.657));
    let span = |s: f64, a: f64, z: f64| if s > 0.0 { (a, z) } else { (-z, -a) };
    let ys = |s: f64, a: f64, z: f64| -> [f64; 2] {
        let (p, q) = span(s, a, z);
        [p, q]
    };

    // 1. Ruedas: neumáticos 12,5/80-18 delante y 19,5L-24 detrás, en llantas
    // amarillas de aro de 18″ y de 24″.
    for w in &c.wheels {
        let (y_in, y_out) = if w.left + w.right > 0.0 {
            (w.left, w.right)
        } else {
            (w.right, w.left)
        };
        let segs = if w.radius > 0.5 { 32 } else { 28 };
        rubber_wheel(
            b,
            (col.trim, col.paint, col.paint),
            w.x,
            (y_in, y_out),
            w.radius,
            0.47,
            segs,
        );
    }

    // 2. Balde reforzado de 0,86 m³ y 2,184 m apoyado en el suelo: envolvente
    // (piso, talón, respaldo inclinado y reborde) entre dos placas laterales,
    // cuchilla empernada en el filo (x = 0) y orejas de los pasadores del
    // brazo (abajo) y de la biela (arriba).
    let hb = 1.092;
    let wrap = [
        (0.10, 0.0),
        (0.42, 0.0),
        (0.64, 0.014),
        (0.77, 0.06),
        (0.85, 0.15),
        (0.885, 0.27),
        (0.85, 0.45),
        (0.78, 0.65),
        (0.71, 0.83),
        (0.665, 0.925),
        (0.52, 0.935),
        (0.38, 0.93),
    ];
    let t_side = 0.035;
    let inner = inner_profile(&wrap, 0.03, (0.50, 0.50));
    curved_shell_y(
        b,
        col.paint,
        col.paint,
        &wrap,
        &inner,
        [-hb + t_side, hb - t_side],
    );
    let side: Vec<[f64; 2]> = std::iter::once([0.0, 0.0])
        .chain(wrap[1..].iter().map(|&(x, z)| [x, z]))
        .collect();
    for s in [-1.0, 1.0] {
        slab(b, col.paint, span(s, hb - t_side, hb), &side);
    }
    slab(
        b,
        col.steel,
        (-hb + t_side, hb - t_side),
        &[[0.0, 0.0], [0.22, 0.0], [0.22, 0.03], [0.0, 0.016]],
    );
    let (pin_arm, pin_link) = ((0.95, 0.30), (0.84, 0.70));
    for s in [-1.0, 1.0] {
        slab(
            b,
            col.paint,
            span(s, 0.60, 0.64),
            &[[0.88, 0.20], [1.02, 0.21], [1.03, 0.38], [0.88, 0.38]],
        );
        slab(
            b,
            col.paint,
            span(s, 0.035, 0.075),
            &[[0.81, 0.58], [0.93, 0.62], [0.93, 0.78], [0.73, 0.80]],
        );
        rod(
            b,
            col.chrome,
            [pin_arm.0, s * 0.48, pin_arm.1],
            [pin_arm.0, s * 0.66, pin_arm.1],
            0.03,
            10,
        );
    }

    // 3. Cargadora: brazos gris oscuro en cuello de cisne desde las torres
    // amarillas junto a la cabina, por el costado del capó y el codo frente a
    // la parrilla, hasta el pasador del balde; cilindros de levante amarillos
    // casi horizontales bajo los brazos bajados; tubo transversal y, al
    // centro, la palanca alta frente a la parrilla con su biela al balde y el
    // cilindro único del balde desde lo alto del capó. Traba roja de
    // servicio bajo el brazo izquierdo.
    let tower = (2.77, 1.63);
    let arm = spine(&gooseneck(
        tower,
        (1.44, 1.16),
        pin_arm,
        (0.36, 0.28),
        (0.18, 0.0),
    ));
    let (low, mid, top) = ((1.12, 0.88), (0.98, 1.24), (1.03, 1.90));
    for s in [-1.0, 1.0] {
        plate(b, col.trim, span(s, 0.50, 0.60), &arm);
        slab(
            b,
            col.paint,
            span(s, 0.42, 0.50),
            &[
                [2.52, 0.95],
                [2.98, 0.95],
                [2.98, 1.70],
                [2.86, 1.80],
                [2.70, 1.78],
            ],
        );
        rod(
            b,
            col.chrome,
            [tower.0, s * 0.42, tower.1],
            [tower.0, s * 0.64, tower.1],
            0.035,
            10,
        );
        let (base, end) = ([2.66, s * 0.475, 1.00], [1.64, s * 0.475, 1.04]);
        let m: Point3 = std::array::from_fn(|k| base[k] + (end[k] - base[k]) * 0.62);
        rod(b, col.paint, base, m, 0.055, 12);
        rod(b, col.chrome, m, end, 0.032, 10);
        slab(
            b,
            col.trim,
            span(s, 0.45, 0.50),
            &[[1.56, 0.98], [1.72, 0.98], [1.74, 1.22], [1.58, 1.18]],
        );
        tapered_beam_xz(b, col.trim, low, 0.12, mid, 0.11, ys(s, 0.045, 0.085));
        tapered_beam_xz(b, col.trim, mid, 0.11, top, 0.09, ys(s, 0.045, 0.085));
    }
    rod(
        b,
        col.trim,
        [1.24, -0.50, 0.90],
        [1.24, 0.50, 0.90],
        0.065,
        14,
    );
    slab(
        b,
        col.trim,
        (-0.045, 0.045),
        &[[1.08, 0.82], [1.28, 0.84], [1.30, 0.96], [1.12, 0.95]],
    );
    tapered_beam_xz(b, col.trim, mid, 0.08, pin_link, 0.07, [-0.03, 0.03]);
    slab(
        b,
        col.trim,
        (-0.06, 0.06),
        &[[1.40, 1.44], [1.52, 1.44], [1.52, 1.60], [1.42, 1.60]],
    );
    cylinder(
        b,
        col,
        [1.45, 0.0, 1.53],
        [top.0 + 0.02, 0.0, top.1 - 0.03],
        0.055,
    );
    for (p, half) in [(low, 0.10), (mid, 0.10), (top, 0.10), (pin_link, 0.09)] {
        rod(
            b,
            col.chrome,
            [p.0, -half, p.1],
            [p.0, half, p.1],
            0.028,
            10,
        );
    }
    slab(
        b,
        col.taillamp,
        (0.51, 0.57),
        &[[1.74, 1.13], [2.36, 1.34], [2.36, 1.40], [1.74, 1.19]],
    );

    // 4. Capó: costados amarillos y cubierta gris oscuro de hombros
    // redondeados que sube hacia la cabina, parrilla oscura al frente y dos
    // rejillas por costado; parachoques, chasis y ejes.
    let hood_top = |x: f64| 1.60 + (x - 1.46) * 0.23;
    let hh = 0.42;
    let stations = [(1.46, 0.05), (1.52, 0.0), (3.03, 0.0)];
    let mut sides: Vec<Vec<Point3>> = Vec::new();
    let mut deck: Vec<Vec<Point3>> = Vec::new();
    for &(x, drop) in &stations {
        let top = hood_top(x) - drop;
        let zs = top - 0.16;
        sides.push(vec![
            [x, -hh, 0.94],
            [x, hh, 0.94],
            [x, hh, zs],
            [x, -hh, zs],
        ]);
        deck.push(vec![
            [x, -hh, zs],
            [x, hh, zs],
            [x, hh, top - 0.09],
            [x, hh - 0.03, top - 0.03],
            [x, hh - 0.10, top],
            [x, -(hh - 0.10), top],
            [x, -(hh - 0.03), top - 0.03],
            [x, -hh, top - 0.09],
        ]);
    }
    loft_lined(b, col.paint, &sides, true, true, &[]);
    loft_lined(b, col.trim, &deck, true, true, &[3, 6]);
    let grille_top = hood_top(1.46) - 0.08;
    b.cuboid(col.trim, [1.43, 1.47], [-0.41, 0.41], [0.97, grille_top]);
    for k in 0..4 {
        let z = 1.06 + 0.10 * k as f64;
        b.cuboid(col.steel, [1.423, 1.43], [-0.36, 0.36], [z, z + 0.03]);
    }
    for s in [-1.0, 1.0] {
        for z in [1.10, 1.28] {
            b.cuboid(col.trim, [2.05, 2.21], ys(s, hh, hh + 0.006), [z, z + 0.12]);
        }
    }
    b.cuboid(col.paint, [1.40, 1.62], [-0.44, 0.44], [0.52, 0.96]);
    b.cuboid(col.paint, [1.55, 4.70], [-0.36, 0.36], [0.48, 0.96]);
    rod(b, col.trim, [xf, -0.70, rf], [xf, 0.70, rf], 0.085, 12);
    b.cuboid(
        col.trim,
        [xf - 0.15, xf + 0.15],
        [-0.20, 0.20],
        [rf - 0.14, rf + 0.14],
    );
    rod(b, col.trim, [xr, -0.62, rr], [xr, 0.62, rr], 0.12, 12);
    b.cuboid(
        col.trim,
        [xr - 0.20, xr + 0.20],
        [-0.24, 0.24],
        [rr - 0.20, rr + 0.20],
    );
    // Caja amarilla de los peldaños bajo cada puerta, con su pisadera.
    for s in [-1.0, 1.0] {
        b.cuboid(col.paint, [2.62, 3.40], ys(s, 0.36, 0.78), [0.42, 1.00]);
        b.cuboid(col.steel, [2.78, 3.28], ys(s, 0.78, 0.786), [0.50, 0.57]);
    }

    // 5. Cabina cerrada gris oscuro de vidrios planos: puerta con travesaño,
    // ventana trasera sobre el guardabarros, parabrisas y luneta; techo
    // amarillo a 2,79 m (cota D) con focos de trabajo, luces ámbar y
    // pilotos; espejos y escape delante del pilar derecho.
    let h_cab = 2.79_f64.min(h - 0.30);
    let (cx0, cx1, half_cab) = (3.04, 4.92, 0.76);
    let (z_floor, z_eave) = (1.00, 2.62);
    let lean = 0.10 / (z_eave - z_floor);
    let front_x = |z: f64| cx0 + lean * (z - z_floor);
    let rear_x = |z: f64| cx1 - 0.04 * (z - z_floor) / (z_eave - z_floor);
    slab(
        b,
        col.trim,
        (-half_cab, half_cab),
        &[
            [cx0, z_floor],
            [cx1, z_floor],
            [rear_x(z_eave), z_eave],
            [front_x(z_eave), z_eave],
        ],
    );
    let inside: Point3 = [(cx0 + cx1) * 0.5, 0.0, 1.9];
    for s in [-1.0, 1.0] {
        let y = s * (half_cab + 0.005);
        for q in [
            [
                [front_x(1.14) + 0.07, 1.14],
                [3.50, 1.14],
                [3.50, 1.76],
                [front_x(1.76) + 0.07, 1.76],
            ],
            [[3.50, 1.14], [3.88, 1.42], [3.88, 1.76], [3.50, 1.76]],
            [
                [front_x(1.84) + 0.07, 1.84],
                [3.88, 1.84],
                [3.88, 2.56],
                [front_x(2.56) + 0.07, 2.56],
            ],
            [[3.98, 1.50], [4.84, 1.50], [4.84, 2.56], [3.98, 2.56]],
        ] {
            pane(b, col.glass, q.map(|[x, z]| [x, y, z]), inside);
        }
    }
    let (nx, nz) = {
        let (dx, dz) = (lean * (z_eave - z_floor), z_eave - z_floor);
        let len = dx.hypot(dz);
        (-dz / len, dx / len)
    };
    let wind = |y: f64, z: f64| -> Point3 { [front_x(z) + 0.005 * nx, y, z + 0.005 * nz] };
    pane(
        b,
        col.glass,
        [
            wind(-0.66, 1.14),
            wind(0.66, 1.14),
            wind(0.66, 2.56),
            wind(-0.66, 2.56),
        ],
        inside,
    );
    let back = |y: f64, z: f64| -> Point3 { [rear_x(z) + 0.005, y, z] };
    pane(
        b,
        col.glass,
        [
            back(-0.64, 1.50),
            back(0.64, 1.50),
            back(0.64, 2.56),
            back(-0.64, 2.56),
        ],
        inside,
    );
    let roof_ring = |x: f64, inset: f64| -> Vec<Point3> {
        let hy = 0.78 - inset;
        let edge = 2.72 - inset * 0.5;
        vec![
            [x, -hy, z_eave],
            [x, hy, z_eave],
            [x, hy, edge],
            [x, hy - 0.06, h_cab - inset * 0.3],
            [x, -(hy - 0.06), h_cab - inset * 0.3],
            [x, -hy, edge],
        ]
    };
    let roof: Vec<Vec<Point3>> = [(2.98, 0.05), (3.02, 0.0), (4.90, 0.0), (4.94, 0.05)]
        .iter()
        .map(|&(x, inset)| roof_ring(x, inset))
        .collect();
    loft_lined(b, col.paint, &roof, true, true, &[]);
    for s in [-1.0, 1.0] {
        b.cuboid(
            col.headlamp,
            [2.972, 2.982],
            ys(s, 0.16, 0.30),
            [2.645, 2.695],
        );
        b.cuboid(col.amber, [2.972, 2.982], ys(s, 0.56, 0.70), [2.645, 2.695]);
        b.cuboid(
            col.taillamp,
            [4.938, 4.948],
            ys(s, 0.50, 0.68),
            [2.645, 2.695],
        );
        b.cuboid(
            col.headlamp,
            [4.938, 4.948],
            ys(s, 0.20, 0.36),
            [2.645, 2.695],
        );
        rod(
            b,
            col.trim,
            [front_x(2.30) + 0.02, s * half_cab, 2.30],
            [3.06, s * 0.92, 2.34],
            0.014,
            8,
        );
        b.cuboid(col.trim, [3.02, 3.08], ys(s, 0.88, 0.98), [2.12, 2.40]);
    }
    let stack = |z: f64, slant: f64| -> Vec<Point3> {
        (0..14)
            .map(|i| {
                let (s, co) = (TAU * i as f64 / 14.0).sin_cos();
                [
                    2.86 + 0.055 * co,
                    -0.30 + 0.055 * s,
                    z - slant * 0.5 * (1.0 - co),
                ]
            })
            .collect()
    };
    loft_lined(
        b,
        col.trim,
        &[stack(hood_top(2.86) - 0.04, 0.0), stack(2.74, 0.08)],
        true,
        true,
        &[0, 7],
    );

    // 6. Guardabarros traseros en arco, del costado de la cabina al flanco
    // del neumático.
    for s in [-1.0, 1.0] {
        arc_band(
            b,
            col.trim,
            (xr, rr),
            (rr + 0.075, 0.05),
            (16f64.to_radians(), 160f64.to_radians()),
            span(s, 0.56, 1.095),
        );
    }

    // 7. Bastidor trasero y torre de giro amarillos, con el eje de giro 1,06 m
    // detrás del eje trasero (H − G = 6,58 − 5,52 m), y estabilizadores
    // recogidos: patas amarillas, cilindros y zapatas a 2,18 m de ancho
    // (cota K).
    let xs = xr + 1.06;
    b.cuboid(col.paint, [4.40, xs - 0.15], [-0.42, 0.42], [0.52, 1.20]);
    slab(
        b,
        col.paint,
        (-0.27, 0.27),
        &[
            [xs - 0.21, 0.60],
            [xs + 0.45, 0.52],
            [xs + 0.61, 0.80],
            [xs + 0.49, 1.08],
            [xs + 0.13, 1.22],
            [xs - 0.17, 1.18],
        ],
    );
    for s in [-1.0, 1.0] {
        let (p0, p1) = ([xs - 0.24, s * 0.40, 0.78], [xs - 0.10, s * 0.93, 1.42]);
        beam(b, col.paint, p0, p1, (0.16, 0.12));
        b.cuboid(
            col.paint,
            [xs - 0.27, xs + 0.09],
            ys(s, 0.93, 1.06),
            [1.24, 1.66],
        );
        b.cuboid(
            col.trim,
            [xs - 0.24, xs + 0.06],
            ys(s, 1.06, 1.09),
            [1.27, 1.63],
        );
        let on_leg = |t: f64| -> Point3 { std::array::from_fn(|k| p0[k] + (p1[k] - p0[k]) * t) };
        cylinder(b, col, [xs - 0.36, s * 0.34, 1.14], on_leg(0.85), 0.045);
    }

    // 8. Pluma gris oscuro desde su pie en la torre, casi vertical, con el
    // frente abombado y el codo vuelto hacia atrás; su cilindro por delante,
    // de la torre a la oreja del frente, y sobre la oreja la base del
    // cilindro del brazo.
    let boom_axis = [
        (xs + 0.53, 0.72, 0.24),
        (xs + 0.47, 1.15, 0.34),
        (xs + 0.39, 1.62, 0.44),
        (xs + 0.35, 2.05, 0.50),
        (xs + 0.38, 2.45, 0.46),
        (xs + 0.49, 2.76, 0.38),
        (xs + 0.63, 2.95, 0.30),
        (xs + 0.74, 3.02, 0.26),
    ];
    plate(b, col.trim, (-0.15, 0.15), &spine(&boom_axis));
    let knee = (xs + 0.74, 3.02);
    let knot: Vec<[f64; 2]> = (0..12)
        .map(|i| {
            let a = TAU * i as f64 / 12.0;
            [knee.0 + 0.17 * a.cos(), knee.1 + 0.17 * a.sin()]
        })
        .collect();
    slab(b, col.trim, (-0.155, 0.155), &knot);
    slab(
        b,
        col.trim,
        (-0.06, 0.06),
        &[
            [xs + 0.09, 1.95],
            [xs + 0.17, 2.46],
            [xs + 0.03, 2.46],
            [xs - 0.15, 2.12],
        ],
    );
    cylinder(
        b,
        col,
        [xs + 0.19, 0.0, 1.10],
        [xs - 0.09, 0.0, 2.18],
        0.065,
    );

    // 9. Brazo colgando del codo hacia atrás y abajo hasta el pasador del
    // cucharón. Su cabeza, sobre el codo, es lo más alto de la máquina en
    // transporte (cota O): su arista alta llega justo a esa altura.
    let d1 = (xs + 1.52, 1.21);
    let length = (d1.0 - knee.0).hypot(d1.1 - knee.1);
    let (ux, uz) = ((d1.0 - knee.0) / length, (d1.1 - knee.1) / length);
    let (nx, nz) = (-uz, ux);
    let along =
        |s: f64, off: f64| -> [f64; 2] { [knee.0 + ux * s + nx * off, knee.1 + uz * s + nz * off] };
    let head = 0.10;
    let s_head = (h - knee.1 - nz * head) / -uz;
    let mut dipper: Vec<([f64; 2], [f64; 2])> = [
        (-s_head, -0.11, head),
        (0.0, -0.15, 0.15),
        (0.45, -0.15, 0.13),
        (length * 0.72, -0.11, 0.10),
        (length, -0.09, 0.08),
    ]
    .iter()
    .map(|&(s, lo, hi)| (along(s, hi), along(s, lo)))
    .collect();
    dipper[0].0[1] = h;
    plate(b, col.trim, (-0.10, 0.10), &dipper);
    let nose = along(-0.36, 0.0);
    let boss: Vec<[f64; 2]> = (0..12)
        .map(|i| {
            let a = TAU * i as f64 / 12.0;
            [nose[0] + 0.08 * a.cos(), nose[1] + 0.08 * a.sin()]
        })
        .collect();
    slab(b, col.trim, (-0.105, 0.105), &boss);
    cylinder(
        b,
        col,
        [xs + 0.09, 0.0, 2.40],
        [nose[0], 0.0, nose[1]],
        0.06,
    );
    let knuckle = (l - 0.05, 1.50);
    slab(
        b,
        col.trim,
        (-0.05, 0.05),
        &[
            along(0.22, 0.12),
            along(0.48, 0.12),
            along(0.42, 0.22),
            along(0.28, 0.22),
        ],
    );
    let c0 = along(0.35, 0.18);
    cylinder(
        b,
        col,
        [c0[0], 0.0, c0[1]],
        [knuckle.0, 0.0, knuckle.1],
        0.05,
    );

    // 10. Cucharón trasero de 610 mm recogido bajo el brazo: plancha en J
    // abierta hacia la pluma con los dientes arriba, placas laterales,
    // orejas, bielas guía desde el brazo, bielas de empuje y su nudo en la
    // cola (7,28 m, cota B).
    let jb = [
        (d1.0 + 0.20, d1.1 - 0.01),
        (d1.0 + 0.13, d1.1 - 0.13),
        (d1.0 - 0.01, d1.1 - 0.21),
        (d1.0 - 0.19, d1.1 - 0.23),
        (d1.0 - 0.35, d1.1 - 0.19),
        (d1.0 - 0.49, d1.1 - 0.09),
        (d1.0 - 0.58, d1.1 + 0.07),
        (d1.0 - 0.63, d1.1 + 0.25),
        (d1.0 - 0.65, d1.1 + 0.45),
        (d1.0 - 0.65, d1.1 + 0.65),
    ];
    let bk = 0.305;
    let jb_inner = inner_profile(&jb, 0.025, (d1.0 - 0.30, d1.1 + 0.25));
    curved_shell_y(
        b,
        col.paint,
        col.paint,
        &jb,
        &jb_inner,
        [-bk + 0.025, bk - 0.025],
    );
    let jb_side: Vec<[f64; 2]> = jb.iter().map(|&(x, z)| [x, z]).collect();
    for s in [-1.0, 1.0] {
        slab(b, col.paint, span(s, bk - 0.025, bk), &jb_side);
    }
    let lip = jb[9];
    let (tx, tz) = {
        let (dx, dz) = (lip.0 - jb[8].0, lip.1 - jb[8].1);
        let len = dx.hypot(dz);
        (dx / len, dz / len)
    };
    for k in 0..5 {
        let y = -0.24 + 0.12 * k as f64;
        tapered_beam_xz(
            b,
            col.steel,
            lip,
            0.05,
            (lip.0 + tx * 0.13, lip.1 + tz * 0.13),
            0.02,
            [y - 0.022, y + 0.022],
        );
    }
    let ear = (d1.0 + 0.20, d1.1 + 0.03);
    let guide = along(length - 0.32, 0.06);
    for s in [-1.0, 1.0] {
        slab(
            b,
            col.paint,
            span(s, 0.105, 0.145),
            &[
                [d1.0 - 0.10, d1.1 - 0.12],
                [d1.0 + 0.26, d1.1 - 0.10],
                [d1.0 + 0.26, d1.1 + 0.10],
                [d1.0 - 0.06, d1.1 + 0.10],
            ],
        );
        tapered_beam_xz(
            b,
            col.trim,
            (guide[0], guide[1]),
            0.07,
            knuckle,
            0.07,
            ys(s, 0.102, 0.132),
        );
        tapered_beam_xz(b, col.trim, knuckle, 0.07, ear, 0.07, ys(s, 0.148, 0.178));
    }
    slab(
        b,
        col.trim,
        (-0.18, 0.18),
        &[
            [knuckle.0 - 0.06, knuckle.1 - 0.06],
            [l, knuckle.1 - 0.035],
            [l, knuckle.1 + 0.035],
            [knuckle.0 - 0.06, knuckle.1 + 0.06],
        ],
    );
    for (x, z, half) in [
        (xs + 0.51, 0.82, 0.29),
        (knee.0, knee.1, 0.17),
        (nose[0], nose[1], 0.12),
        (d1.0, d1.1, 0.16),
        (knuckle.0, knuckle.1, 0.20),
        (ear.0, ear.1, 0.20),
    ] {
        rod(b, col.chrome, [x, -half, z], [x, half, z], 0.03, 10);
    }

    (
        Hub::Steel,
        WheelPaints {
            tyre: col.trim,
            rim: col.paint,
        },
    )
}
