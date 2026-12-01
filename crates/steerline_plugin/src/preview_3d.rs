//! Cámara y sombreado de la vista de biblioteca.

use std::{collections::BTreeMap, fmt::Write};
use steerline_engine::model_3d::{Mesh, Point3};

const WIDTH: usize = 620;
const HEIGHT: usize = 220;

pub fn append_faces(svg: &mut String, meshes: &[Mesh], elevation_degrees: f64) {
    let Some(camera) = Camera::fit(meshes, elevation_degrees) else {
        return;
    };
    let mut image = Raster::new();
    for mesh in meshes {
        let projected: Vec<_> = mesh.vertices.iter().map(|&p| camera.project(p)).collect();
        for face in &mesh.faces {
            let indices = face.indices();
            for pair in indices[1..].windows(2) {
                let ids = [indices[0], pair[0], pair[1]];
                let [a, b, c] = ids.map(|id| mesh.vertices[id]);
                let n = normal(a, b, c);
                if dot(n, camera.eye) <= 1e-10 {
                    continue;
                }
                let light = [0.34, 0.38, 0.86];
                let diffuse = dot(n, light).max(0.0) / dot(n, n).sqrt();
                let shade = 0.68 + 0.34 * diffuse;
                let rgb = mesh
                    .rgb
                    .map(|x| (f64::from(x) * shade).min(255.0).round() as u8);
                image.triangle(ids.map(|id| projected[id]), rgb);
            }
        }
    }
    image.append_svg(svg);
}

struct Camera {
    right: Point3,
    down: Point3,
    eye: Point3,
    center: [f64; 2],
    scale: f64,
}

impl Camera {
    fn fit(meshes: &[Mesh], elevation_degrees: f64) -> Option<Self> {
        let (s, c) = 62.0_f64.to_radians().sin_cos();
        let (up, horizontal) = elevation_degrees.to_radians().sin_cos();
        let right = [-s, c, 0.0];
        let down = [up * c, up * s, -horizontal];
        let eye = [horizontal * c, horizontal * s, up];
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for &p in meshes.iter().flat_map(|mesh| &mesh.vertices) {
            for (axis, value) in [dot(p, right), dot(p, down)].into_iter().enumerate() {
                min[axis] = min[axis].min(value);
                max[axis] = max[axis].max(value);
            }
        }
        let spans = [max[0] - min[0], max[1] - min[1]];
        if spans.iter().any(|&s| s <= 0.0 || !s.is_finite()) {
            return None;
        }
        Some(Self {
            right,
            down,
            eye,
            center: [(max[0] + min[0]) * 0.5, (max[1] + min[1]) * 0.5],
            scale: (530.0 / spans[0]).min(175.0 / spans[1]),
        })
    }

    fn project(&self, p: Point3) -> Point3 {
        [
            WIDTH as f64 * 0.5 + (dot(p, self.right) - self.center[0]) * self.scale,
            HEIGHT as f64 * 0.5 + (dot(p, self.down) - self.center[1]) * self.scale,
            dot(p, self.eye),
        ]
    }
}

struct Raster {
    colors: Vec<[u8; 3]>,
    depth: Vec<f64>,
}

impl Raster {
    fn new() -> Self {
        Self {
            colors: vec![[0; 3]; WIDTH * HEIGHT],
            depth: vec![f64::NEG_INFINITY; WIDTH * HEIGHT],
        }
    }

    /// La profundidad por píxel resuelve los cruces entre piezas, incluso
    /// cuando un techo o una cabina tapa solo parte de otra cara.
    fn triangle(&mut self, [a, b, c]: [Point3; 3], rgb: [u8; 3]) {
        let edge = |u: Point3, v: Point3, x: f64, y: f64| {
            (v[0] - u[0]) * (y - u[1]) - (v[1] - u[1]) * (x - u[0])
        };
        let area = edge(a, b, c[0], c[1]);
        if area.abs() < 1e-9 {
            return;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor() as usize;
        let y0 = a[1].min(b[1]).min(c[1]).floor() as usize;
        let x1 = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(WIDTH);
        let y1 = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(HEIGHT);
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let a_weight = edge(b, c, px, py) / area;
                let b_weight = edge(c, a, px, py) / area;
                let c_weight = edge(a, b, px, py) / area;
                if a_weight.min(b_weight).min(c_weight) < -1e-8 {
                    continue;
                }
                let z = a_weight * a[2] + b_weight * b[2] + c_weight * c[2];
                let i = y * WIDTH + x;
                if z > self.depth[i] {
                    self.depth[i] = z;
                    self.colors[i] = rgb;
                }
            }
        }
    }

    /// OCS dibuja rutas SVG. Emite tramos agrupados por color para conservar
    /// la visibilidad que resolvió el búfer, sin incrustar una imagen raster.
    fn append_svg(&self, svg: &mut String) {
        let mut spans = BTreeMap::<[u8; 3], String>::new();
        for (y, row) in self.colors.as_chunks::<WIDTH>().0.iter().enumerate() {
            let mut x = 0;
            for run in row.chunk_by(|left, right| left == right) {
                if run[0] != [0; 3] {
                    let path = spans.entry(run[0]).or_default();
                    write!(path, "M{x} {y}h{}v1H{x}z", run.len()).unwrap();
                }
                x += run.len();
            }
        }
        svg.push_str(r#"<g id="modelo-3d" shape-rendering="crispEdges">"#);
        for ([r, g, b], path) in spans {
            write!(svg, r##"<path fill="#{r:02x}{g:02x}{b:02x}" d="{path}"/>"##).unwrap();
        }
        svg.push_str("</g>");
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normal(a: Point3, b: Point3, c: Point3) -> Point3 {
    let [ux, uy, uz] = std::array::from_fn(|i| b[i] - a[i]);
    let [vx, vy, vz] = std::array::from_fn(|i| c[i] - a[i]);
    [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
}
