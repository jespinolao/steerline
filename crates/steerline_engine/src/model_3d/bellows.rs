//! Fuelle y articulación de un bus articulado con ficha de forma
//! (`spec::Bellows`). Se arma en cada postura entre la cola de una unidad y
//! el frente de la siguiente, con el ancho del fuelle de la planta: anillos
//! de sección rectangular con las esquinas superiores redondeadas, que
//! alternan un lomo y un valle (cada anillo, una línea visible), y bajo
//! ellos el plato del piso con el disco de la articulación.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{
    finish,
    geom::{dot, sub},
    spec, Builder, Mesh, Point3, UnitPose,
};

/// Lo que la ficha dice del fuelle, listo para cada postura.
#[derive(Clone, Debug)]
pub(super) struct Style {
    bottom: f64,
    top: f64,
    folds: usize,
    depth: f64,
    round: f64,
    rgb: [u8; 3],
    joint: bool,
}

impl Style {
    /// El fuelle de la ficha, si lo tiene.
    pub(super) fn of(spec: &spec::Spec) -> Option<Self> {
        let b = spec.bellows.as_ref()?;
        Some(Self {
            bottom: b.bottom,
            top: b.top,
            folds: b.folds.max(1),
            depth: b.depth.max(0.0),
            round: b.round.max(0.0),
            rgb: spec.colors.of(b.color.unwrap_or(spec::Role::Trim)),
            joint: b.joint,
        })
    }
}

/// Dónde va el fuelle: la cola de la unidad delantera (`front`, metros
/// hacia delante desde su eje trasero), el frente de la siguiente (`rear`,
/// desde el suyo), sus semianchos, la altura de la unidad más baja y el
/// enganche (detrás del eje trasero de la delantera).
pub(super) struct Ends {
    pub front: f64,
    pub rear: f64,
    pub widths: [f64; 2],
    pub height: f64,
    pub hitch: f64,
}

fn mix2(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// La malla del fuelle entre las dos unidades en sus posturas.
pub(super) fn mesh(style: &Style, ends: &Ends, previous: UnitPose, next: UnitPose) -> Mesh {
    let point = |pose: UnitPose, ahead: f64, left: f64| pose.world_point(ahead, left);
    let a = point(previous, ends.front, ends.widths[0]);
    let d = point(previous, ends.front, -ends.widths[0]);
    let b = point(next, ends.rear, ends.widths[1]);
    let c = point(next, ends.rear, -ends.widths[1]);
    let z0 = ends.height * style.bottom;
    let z1 = ends.height * style.top;
    let steps = 2 * style.folds;
    let mut builder = Builder::default();
    // Anillos: del pie izquierdo, sube, dobla por arriba y baja al pie
    // derecho. Los valles van hacia dentro y hacia abajo.
    let ring = |k: usize| -> Vec<Point3> {
        let t = k as f64 / steps as f64;
        let inset = if k % 2 == 1 { style.depth } else { 0.0 };
        let (left, right) = (mix2(a, b, t), mix2(d, c, t));
        let span = (right.0 - left.0).hypot(right.1 - left.1).max(1e-9);
        let dir = ((right.0 - left.0) / span, (right.1 - left.1) / span);
        let at = |s: f64, z: f64| -> Point3 { [left.0 + dir.0 * s, left.1 + dir.1 * s, z] };
        let (s0, s1) = (inset, span - inset);
        let top = z1 - inset;
        let r = style
            .round
            .min((s1 - s0) * 0.45)
            .min((top - z0) * 0.5)
            .max(0.0);
        let mut out = vec![at(s0, z0), at(s0, top - r)];
        for i in 1..=4 {
            let q = FRAC_PI_2 * f64::from(i) / 4.0;
            out.push(at(s0 + r * (1.0 - q.cos()), top - r + r * q.sin()));
        }
        for i in 0..=4 {
            let q = FRAC_PI_2 * f64::from(i) / 4.0;
            out.push(at(s1 - r + r * q.sin(), top - r + r * q.cos()));
        }
        out.push(at(s1, z0));
        out
    };
    let rings: Vec<Vec<Point3>> = (0..=steps).map(ring).collect();
    for k in 0..steps {
        let (p, q) = (&rings[k], &rings[k + 1]);
        // Eje del fuelle a media altura, para mirar hacia fuera.
        let axis = {
            let m = |r: &Vec<Point3>| {
                let (l, rr) = (r[0], r[r.len() - 1]);
                [(l[0] + rr[0]) * 0.5, (l[1] + rr[1]) * 0.5, (z0 + z1) * 0.5]
            };
            let (u, v) = (m(p), m(q));
            [
                (u[0] + v[0]) * 0.5,
                (u[1] + v[1]) * 0.5,
                (u[2] + v[2]) * 0.5,
            ]
        };
        for i in 0..p.len() - 1 {
            let quad = [p[i], p[i + 1], q[i + 1], q[i]];
            // Cada anillo es una línea: el lomo o el valle de un pliegue.
            let lines = [true, false, true, false];
            let n = super::face_normal(&super::Face::quad([0, 1, 2, 3]), &quad);
            let centre: Point3 =
                std::array::from_fn(|j| quad.iter().map(|v| v[j]).sum::<f64>() / 4.0);
            let out = dot(n, sub(centre, axis)) >= 0.0;
            if out {
                builder.polygon_with_lines(style.rgb, &quad, &lines, 0);
            } else {
                let rev = [quad[3], quad[2], quad[1], quad[0]];
                builder.polygon_with_lines(style.rgb, &rev, &[true, false, true, false], 0);
            }
        }
    }
    if style.joint {
        // Plato del piso bajo el fuelle y el disco de la articulación en el
        // enganche, debajo.
        let floor: Vec<Point3> = [a, b, c, d].iter().map(|p| [p.0, p.1, z0 - 0.03]).collect();
        builder.prism(style.rgb, &floor, [0.0, 0.0, 0.025]);
        let pivot = point(previous, -ends.hitch, 0.0);
        let radius = (ends.widths[0].min(ends.widths[1]) * 0.45).min(0.5);
        let disc: Vec<Point3> = (0..16)
            .map(|i| {
                let q = TAU * f64::from(i) / 16.0;
                [
                    pivot.0 + radius * q.cos(),
                    pivot.1 + radius * q.sin(),
                    (z0 - 0.12).max(0.02),
                ]
            })
            .collect();
        builder.prism(style.rgb, &disc, [0.0, 0.0, 0.08]);
    }
    let mut mesh = builder.meshes.pop().unwrap_or(Mesh {
        rgb: style.rgb,
        vertices: Vec::new(),
        faces: Vec::new(),
    });
    finish(&mut mesh);
    mesh
}
