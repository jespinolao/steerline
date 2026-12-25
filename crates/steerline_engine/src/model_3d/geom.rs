//! Geometría que comparten varios generadores 3D: los mapas por posición, la
//! interpolación, las operaciones de vectores, la clave de un punto, la normal
//! de Newell, el centro de unos puntos, el paso exacto de una vuelta, las tapas
//! y los sólidos por secciones, de revolución y de perfil, y los vértices de la
//! planta.

use std::f64::consts::TAU;

use super::{facing, Builder, Ctx, Face, Point3};

/// El hash de una clave de enteros: los bits de un punto, su cubo, los índices
/// de una arista. El de la biblioteca estándar, a prueba de claves
/// malintencionadas, cuesta aquí varias veces más.
#[derive(Clone, Copy, Default)]
pub(super) struct Quick(u64);

impl std::hash::Hasher for Quick {
    fn finish(&self) -> u64 {
        (self.0 ^ (self.0 >> 32)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
    }

    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }

    fn write_u64(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_u32(&mut self, word: u32) {
        self.write_u64(u64::from(word));
    }

    fn write_usize(&mut self, word: usize) {
        self.write_u64(word as u64);
    }
}

/// Un mapa y un conjunto con ese hash.
pub(super) type HashMap<K, V> =
    std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;
pub(super) type HashSet<K> = std::collections::HashSet<K, std::hash::BuildHasherDefault<Quick>>;

/// Interpolación lineal de `a` a `b`.
pub(super) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Suma `a + b`.
pub(super) fn add(a: Point3, b: Point3) -> Point3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Resta `a - b`.
pub(super) fn sub(a: Point3, b: Point3) -> Point3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// El vector `a` por el número `k`.
pub(super) fn mul(a: Point3, k: f64) -> Point3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// El punto a la fracción `t` de `a` a `b`.
pub(super) fn mix(a: Point3, b: Point3, t: f64) -> Point3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Producto escalar `a · b`.
pub(super) fn dot(a: Point3, b: Point3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// La dirección de `a`, o `a` misma si es casi nula.
pub(super) fn unit(a: Point3) -> Point3 {
    let n = dot(a, a).sqrt();
    if n < 1e-12 {
        a
    } else {
        mul(a, 1.0 / n)
    }
}

/// La dirección de `v`, dividida por su largo, que no baja de 1e-12: el
/// vector nulo queda nulo.
pub(super) fn normalize_floored(v: Point3) -> Point3 {
    let len = dot(v, v).sqrt().max(1e-12);
    [v[0] / len, v[1] / len, v[2] / len]
}

/// Producto cruz `a × b`.
pub(super) fn cross(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Clave de un punto por los bits de sus coordenadas (`-0.0` cuenta como
/// `0.0`).
pub(super) fn key(p: Point3) -> [u64; 3] {
    p.map(|c| (c + 0.0).to_bits())
}

/// Junta los puntos que casi coinciden: los que quedan a `reach` (m) o menos
/// de otro pasan a ser él. El mismo cruce, calculado desde dos celdas, cae a un
/// pelo uno de otro, y las aristas de las dos no casarían.
pub(super) fn weld<'a>(points: impl Iterator<Item = &'a mut Point3>, reach: f64) {
    let grid = 50.0 * reach;
    let mut seen: HashMap<[i64; 3], Vec<Point3>> = HashMap::default();
    for v in points {
        let near = |q: &Point3| (0..3).all(|i| (q[i] - v[i]).abs() <= reach);
        // Junto al borde de su cubo, también los vecinos.
        let cube = |d: f64| v.map(|x| ((x + d) / grid).floor() as i64);
        let (low, high) = (cube(-reach), cube(reach));
        let found = (0..8).find_map(|k| {
            let at = std::array::from_fn(|i| if k >> i & 1 == 0 { low[i] } else { high[i] });
            seen.get(&at)?.iter().find(|q| near(q)).copied()
        });
        match found {
            Some(q) => *v = q,
            None => seen.entry(cube(0.0)).or_default().push(*v),
        }
    }
}

/// Normal de Newell (sin normalizar) de un polígono.
pub(super) fn newell(q: &[Point3]) -> Point3 {
    let mut n = [0.0; 3];
    for k in 0..q.len() {
        let (p, r) = (q[k], q[(k + 1) % q.len()]);
        n[0] += (p[1] - r[1]) * (p[2] + r[2]);
        n[1] += (p[2] - r[2]) * (p[0] + r[0]);
        n[2] += (p[0] - r[0]) * (p[1] + r[1]);
    }
    n
}

/// Promedio de los puntos.
pub(super) fn centre_of(points: &[Point3]) -> Point3 {
    let n = points.len() as f64;
    points.iter().fold([0.0; 3], |c, p| {
        [c[0] + p[0] / n, c[1] + p[1] / n, c[2] + p[2] / n]
    })
}

/// Promedio de los puntos, sumando cada uno por la inversa de su número
/// (cero sin puntos). No es `centre_of`, que divide: pueden diferir en el
/// último bit.
pub(super) fn average(pts: &[Point3]) -> Point3 {
    let k = 1.0 / pts.len().max(1) as f64;
    pts.iter().fold([0.0; 3], |c, p| add(c, mul(*p, k)))
}

/// Coseno y seno del paso `k` de `n` por vuelta, exactos en los cuatro
/// puntos cardinales (las ruedas tocan el suelo y el frente sin redondeo).
pub(super) fn turn(k: usize, n: usize) -> (f64, f64) {
    let k = k % n;
    if (4 * k).is_multiple_of(n) {
        [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][4 * k / n]
    } else {
        let a = TAU * k as f64 / n as f64;
        (a.cos(), a.sin())
    }
}

/// Sólido por las secciones cerradas `sections`, todas con el mismo número
/// de puntos (al menos tres): cada cara entre dos secciones mira hacia fuera
/// del centro de todos sus puntos y, con `cap_ends`, tapas planas cierran la
/// primera y la última.
pub(super) fn loft_rings(b: &mut Builder, rgb: [u8; 3], sections: &[Vec<Point3>], cap_ends: bool) {
    if sections.len() < 2 {
        return;
    }
    let n = sections[0].len();
    if n < 3 || sections.iter().any(|s| s.len() != n) {
        return;
    }
    let mut pts = Vec::with_capacity(sections.len() * n);
    for s in sections {
        pts.extend_from_slice(s);
    }
    let mut centre = [0.0; 3];
    let inv = 1.0 / (pts.len() as f64);
    for p in &pts {
        centre[0] += p[0] * inv;
        centre[1] += p[1] * inv;
        centre[2] += p[2] * inv;
    }
    let mut faces = Vec::new();
    for s in 0..sections.len() - 1 {
        let a0 = s * n;
        let b0 = (s + 1) * n;
        for i in 0..n {
            let j = (i + 1) % n;
            let q = [pts[a0 + i], pts[a0 + j], pts[b0 + j], pts[b0 + i]];
            let mut nm = [0.0; 3];
            for k in 0..4 {
                let (p, r) = (q[k], q[(k + 1) % 4]);
                nm[0] += (p[1] - r[1]) * (p[2] + r[2]);
                nm[1] += (p[2] - r[2]) * (p[0] + r[0]);
                nm[2] += (p[0] - r[0]) * (p[1] + r[1]);
            }
            let fc = [
                (q[0][0] + q[1][0] + q[2][0] + q[3][0]) * 0.25 - centre[0],
                (q[0][1] + q[1][1] + q[2][1] + q[3][1]) * 0.25 - centre[1],
                (q[0][2] + q[1][2] + q[2][2] + q[3][2]) * 0.25 - centre[2],
            ];
            let flip = nm[0] * fc[0] + nm[1] * fc[1] + nm[2] * fc[2] < 0.0;
            faces.push(Face::quad(if flip {
                [a0 + i, b0 + i, b0 + j, a0 + j]
            } else {
                [a0 + i, a0 + j, b0 + j, b0 + i]
            }));
        }
    }
    b.surface(rgb, &pts, faces);
    if cap_ends {
        for (g, ring) in [(1u32, &sections[0]), (2u32, sections.last().unwrap())] {
            let mut cap = ring.clone();
            if facing(&cap, centre) < 0.0 {
                cap.reverse();
            }
            b.polygon(rgb, &cap, g);
        }
    }
}

/// Tapa plana del anillo `ring`, vuelta hacia fuera de `inside`.
pub(super) fn cap_outward(b: &mut Builder, rgb: [u8; 3], ring: &[Point3], inside: Point3) {
    b.cap(rgb, ring, facing(ring, inside) < 0.0);
}

/// Prisma de perfil convexo `xz` entre `y[0]` e `y[1]`.
pub(super) fn extrude_xz(b: &mut Builder, rgb: [u8; 3], xz: &[(f64, f64)], y: [f64; 2]) {
    let ring: Vec<Point3> = xz.iter().map(|&(x, z)| [x, y[0], z]).collect();
    b.prism(rgb, &ring, [0.0, y[1] - y[0], 0.0]);
}

/// Polígono plano y convexo con su normal hacia fuera de `inside`; `lines[k]`
/// deja visible la arista del punto `k` al siguiente aunque la compartan dos
/// caras.
pub(super) fn face_outward(
    b: &mut Builder,
    rgb: [u8; 3],
    pts: &[Point3],
    lines: &[bool],
    inside: Point3,
    group: u32,
) {
    let m = pts.len();
    if m < 3 || lines.len() != m {
        return;
    }
    let mut n = [0.0; 3];
    for k in 0..m {
        let (a, c) = (pts[k], pts[(k + 1) % m]);
        n[0] += (a[1] - c[1]) * (a[2] + c[2]);
        n[1] += (a[2] - c[2]) * (a[0] + c[0]);
        n[2] += (a[0] - c[0]) * (a[1] + c[1]);
    }
    if dot(n, sub(average(pts), inside)) >= 0.0 {
        b.polygon_with_lines(rgb, pts, lines, group);
    } else {
        let reversed: Vec<Point3> = pts.iter().rev().copied().collect();
        let flags: Vec<bool> = (0..m)
            .map(|k| {
                if k + 1 < m {
                    lines[m - 2 - k]
                } else {
                    lines[m - 1]
                }
            })
            .collect();
        b.polygon_with_lines(rgb, &reversed, &flags, group);
    }
}

/// Sólido por anillos cerrados de secciones convexas (todos con el mismo
/// número de puntos): caras hacia fuera de su eje, tapas planas en los dos
/// extremos y las generatrices de los índices `marks` visibles.
pub(super) fn loft_outward(
    b: &mut Builder,
    rgb: [u8; 3],
    rings: &[Vec<Point3>],
    marks: &[usize],
    group: u32,
) {
    let st = rings.len();
    if st < 2
        || rings
            .iter()
            .any(|r| r.len() != rings[0].len() || r.len() < 3)
    {
        return;
    }
    let m = rings[0].len();
    let centres: Vec<Point3> = rings.iter().map(|r| average(r)).collect();
    for s in 0..st - 1 {
        let inside = mul(add(centres[s], centres[s + 1]), 0.5);
        for k in 0..m {
            let j = (k + 1) % m;
            let quad = [rings[s][k], rings[s][j], rings[s + 1][j], rings[s + 1][k]];
            let lines = [false, marks.contains(&j), false, marks.contains(&k)];
            face_outward(b, rgb, &quad, &lines, inside, group);
        }
    }
    for (s, next) in [(0, 1), (st - 1, st - 2)] {
        for k in 0..m {
            let tri = [centres[s], rings[s][k], rings[s][(k + 1) % m]];
            face_outward(b, rgb, &tri, &[false; 3], centres[next], group);
        }
    }
}

/// Superficie de revolución alrededor del eje y que pasa por `centre` (x, z):
/// el perfil `(radio, y)` girado en `n` pasos, con las caras hacia fuera del
/// punto `inside` del perfil; se ven los anillos de los índices `marks` (y,
/// en un perfil abierto, los de sus extremos).
#[allow(clippy::too_many_arguments)]
pub(super) fn revolve_outward(
    b: &mut Builder,
    rgb: [u8; 3],
    centre: (f64, f64),
    profile: &[(f64, f64)],
    n: usize,
    closed: bool,
    marks: &[usize],
    inside: (f64, f64),
    group: u32,
) {
    let (xc, zc) = centre;
    let at = |(rho, y): (f64, f64), k: usize| -> Point3 {
        let (c, s) = turn(k, n);
        [xc + rho * c, y, (zc + rho * s).max(0.0)]
    };
    let count = profile.len();
    let segments = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    for j in 0..segments {
        let next = (j + 1) % count;
        for k in 0..n {
            let quad = [
                at(profile[j], k),
                at(profile[j], k + 1),
                at(profile[next], k + 1),
                at(profile[next], k),
            ];
            let (c0, s0) = turn(k, n);
            let (c1, s1) = turn(k + 1, n);
            let reference = [
                xc + inside.0 * (c0 + c1) * 0.5,
                inside.1,
                zc + inside.0 * (s0 + s1) * 0.5,
            ];
            let lines = [marks.contains(&j), false, marks.contains(&next), false];
            face_outward(b, rgb, &quad, &lines, reference, group);
        }
    }
}

/// Los vértices de la planta, a la altura `z` y en una malla del color
/// `rgb`: la revisión busca cada punto de su contorno.
pub(super) fn bind_plan_at(b: &mut Builder, c: &Ctx, rgb: [u8; 3], z: f64) {
    let m = b.mesh(rgb);
    for outline in &c.bodies {
        for &(x, y) in &outline.points {
            b.vertex(m, [x, y, z]);
        }
    }
}
