//! Mallas en metros para la biblioteca y para las posturas de la cinemática.
//!
//! Cada unidad se arma en su croquis de planta (x desde el frente hacia la
//! cola, y a la izquierda, z hacia arriba) dentro de su envolvente de
//! cálculo: el largo, el ancho y la altura de la unidad. Solo las ruedas
//! salen del ancho, donde la planta ya las pone. Los automóviles con ficha
//! de forma (`models3d/`) siguen su ficha; los demás, las carrocerías
//! genéricas. No hay rótulos ni marcas. Una máquina de articulación central
//! con la unión declarada lleva cada pieza entera con uno de sus dos
//! bastidores y se dobla en la unión como su planta (`VehicleModel::at_halves`);
//! sus cilindros de dirección y mangueras van de un bastidor al otro (`Link`).
//!
//! Cada malla comparte los vértices de sus superficies suaves (el sombreado
//! de OCS promedia en ellos las normales) y los separa en los pliegues. Solo
//! se ven las aristas de contorno, pliegues y bordes de color: las interiores
//! de una superficie suave quedan ocultas en la vista alámbrica.

use std::f64::consts::TAU;

use crate::{
    kinematics::{aligned_units, Pole, UnitPose},
    plan_view::{PlanPath, PlanView, Role, DRAWBAR_SPREAD, POLE_HALF},
    Silhouette, Unit, Vehicle,
};
use geom::{cross, dot, mix, sub, HashMap, HashSet};

mod barredora;
mod bellows;
mod bodies;
mod cabina;
mod camion;
mod car;
mod casco;
mod ciclos;
mod curves;
mod emergencia;
mod fittings;
mod geom;
mod grua;
mod horquilla;
mod loft;
mod logistica_especial;
mod manipulador;
mod minero;
mod minicargador;
mod motocicleta;
pub mod pesado;
mod remolque;
mod retroexcavadora;
mod rodillo;
mod shell;
pub mod spec;
mod surface;
mod tierra_mineria;
mod trucks;
mod urbano_pesado;

pub type Point3 = [f64; 3];
type Point = (f64, f64);

/// Cara de tres o cuatro vértices. Cada arista, de un vértice al siguiente,
/// se ve o queda oculta en la vista alámbrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    corners: [usize; 4],
    count: u8,
    /// Bit `k`: la arista que sale del vértice `k` se ve.
    visible: u8,
    /// Bit `k`: esa arista es una línea de la carrocería (cintura, borde del
    /// techo, costura) y se ve aunque la compartan dos caras.
    line: u8,
    /// Bit `k`: esa línea es una costura (`Edge::Seam`).
    seam: u8,
}

/// Cómo va la arista de un polígono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    /// Sin línea: se ve solo si es contorno o pliegue.
    Plain,
    /// Línea de la carrocería: se pierde donde la superficie es lisa.
    Line,
    /// Costura: se ve entera, aun entre dos caras casi en un plano.
    Seam,
}

impl Face {
    /// Triángulo con sus tres aristas visibles.
    pub fn triangle(corners: [usize; 3]) -> Self {
        Self {
            corners: [corners[0], corners[1], corners[2], 0],
            count: 3,
            visible: 0b111,
            line: 0,
            seam: 0,
        }
    }

    /// Cuadrilátero con sus cuatro aristas visibles.
    pub fn quad(corners: [usize; 4]) -> Self {
        Self {
            corners,
            count: 4,
            visible: 0b1111,
            line: 0,
            seam: 0,
        }
    }

    pub fn indices(&self) -> &[usize] {
        &self.corners[..usize::from(self.count)]
    }

    /// La arista del vértice `k` al siguiente se dibuja en la vista
    /// alámbrica.
    pub fn edge_visible(&self, k: usize) -> bool {
        self.visible & (1 << k) != 0
    }

    /// La misma cara con otros índices (y las mismas aristas visibles).
    pub fn remap(&self, mut index: impl FnMut(usize) -> usize) -> Self {
        let mut out = *self;
        for k in 0..usize::from(self.count) {
            out.corners[k] = index(self.corners[k]);
        }
        out
    }

    fn set_edge(&mut self, k: usize, visible: bool) {
        if visible {
            self.visible |= 1 << k;
        } else {
            self.visible &= !(1 << k);
        }
    }

    /// La arista de la cara entre los vértices `a` y `b`.
    fn edge_between(&self, a: usize, b: usize) -> Option<usize> {
        let ids = self.indices();
        (0..ids.len()).find(|&k| {
            let edge = [ids[k], ids[(k + 1) % ids.len()]];
            edge == [a, b] || edge == [b, a]
        })
    }

    /// Si la arista entre los vértices `a` y `b` es una costura de la cara.
    fn seam_between(&self, a: usize, b: usize) -> bool {
        self.edge_between(a, b)
            .is_some_and(|k| self.seam & (1 << k) != 0)
    }

    /// Los vecinos del vértice `v` en la cara: el anterior y el siguiente.
    fn around(&self, v: usize) -> [usize; 2] {
        let ids = self.indices();
        let k = ids.iter().position(|&i| i == v).unwrap_or(0);
        [
            ids[(k + ids.len() - 1) % ids.len()],
            ids[(k + 1) % ids.len()],
        ]
    }

    fn reverse(&mut self) {
        // Al invertir el orden, la arista que salía del vértice k sale ahora
        // del que la cerraba.
        let n = usize::from(self.count);
        let (visible, line, seam) = (self.visible, self.line, self.seam);
        self.corners[..n].reverse();
        self.visible = 0;
        self.line = 0;
        self.seam = 0;
        for k in 0..n {
            // La arista (c[k], c[k+1]) invertida es (c'[n-2-k], c'[n-1-k]).
            let to = (2 * n - 2 - k) % n;
            self.visible |= ((visible >> k) & 1) << to;
            self.line |= ((line >> k) & 1) << to;
            self.seam |= ((seam >> k) & 1) << to;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub rgb: [u8; 3],
    pub vertices: Vec<Point3>,
    pub faces: Vec<Face>,
}

impl Mesh {
    /// La unidad usa el eje trasero como origen, igual que el motor de giro.
    pub fn placed_at(&self, pose: UnitPose) -> impl Iterator<Item = Point3> + '_ {
        self.vertices.iter().map(move |&[ahead, left, z]| {
            let (x, y) = pose.world_point(ahead, left);
            [x, y, z]
        })
    }
}

/// Neumáticos, bajos, parachoques, parrillas y, en los buses de la Red, los
/// vidrios polarizados.
const BLACK: [u8; 3] = [27, 30, 34];
/// Vidrio oscuro de automóviles, furgones, camiones y buses genéricos.
const GLASS: [u8; 3] = [40, 58, 72];
/// Llantas, marcos de puertas, estanques y rieles de aluminio.
const RIM: [u8; 3] = [198, 204, 209];
const HEADLAMP: [u8; 3] = [190, 211, 224];
const TAILLAMP: [u8; 3] = [184, 32, 38];
const WHITE: [u8; 3] = [238, 240, 241];

/// Bastidor de una máquina de articulación central con la unión declarada
/// (`Frame::halves`): cada pieza va entera con uno de los dos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Half {
    #[default]
    Front,
    Rear,
}

impl Half {
    fn other(self) -> Self {
        match self {
            Self::Front => Self::Rear,
            Self::Rear => Self::Front,
        }
    }
}

/// Cómo va una pieza de una máquina de articulación central con la unión
/// declarada: entera con uno de sus dos bastidores, o entre ellos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attach {
    Frame(Half),
    /// La pieza que une los bastidores de índice dado (`Builder::links`).
    Link(usize),
}

impl Default for Attach {
    fn default() -> Self {
        Self::Frame(Half::Front)
    }
}

/// Una pieza que une los dos bastidores, como en la máquina real: el cuerpo
/// o el vástago de un cilindro de dirección gira en su perno `pin`, del
/// bastidor `half`, para apuntar siempre al anclaje `toward`, del otro, así
/// que el vástago entra y sale del cuerpo; una manguera (`stretch`) va de
/// `pin` a `toward` y se estira entre ambos.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Link {
    pin: Point3,
    toward: Point3,
    half: Half,
    stretch: bool,
}

#[derive(Default)]
struct Builder {
    meshes: Vec<Mesh>,
    /// Vértices ya puestos en cada malla, para compartirlos entre caras del
    /// mismo grupo de suavizado.
    lookup: Vec<HashMap<([u64; 3], u32), usize>>,
    /// Cómo va cada malla: con la unión declarada, cada color tiene una
    /// malla por bastidor y por pieza entre ellos, que no comparten vértices.
    attach: Vec<Attach>,
    /// Las piezas entre los dos bastidores (`pinned`, `hose`).
    links: Vec<Link>,
    /// Si las piezas pueden ir con el bastidor trasero o entre ambos
    /// (`Ctx::split`).
    split: bool,
    /// Cómo van las piezas que se agregan (`on`, `pinned`, `hose`).
    current: Attach,
}

/// Un vértice a menos de esto, en metros, del plano de un corte
/// (`split_faces_at`) cuenta como sobre él.
const CUT_EPS: f64 = 1e-9;

/// Parte en el plano `x = at` cada cara de `mesh` que lo cruza en sus dos
/// partes, con un vértice nuevo sobre el plano en cada arista que lo cruza
/// (el mismo para las dos caras de la arista). Las aristas del corte van
/// ocultas y las demás conservan las marcas de la arista de la que salen;
/// una parte de más de cuatro vértices va en un abanico.
fn split_faces_at(mesh: &mut Mesh, at: f64) {
    let side = |p: &Point3| -> i8 {
        if p[0] < at - CUT_EPS {
            -1
        } else if p[0] > at + CUT_EPS {
            1
        } else {
            0
        }
    };
    let mut cuts: HashMap<(usize, usize), usize> = HashMap::default();
    for face in std::mem::take(&mut mesh.faces) {
        let ids: Vec<usize> = face.indices().to_vec();
        let sides: Vec<i8> = ids.iter().map(|&i| side(&mesh.vertices[i])).collect();
        if !(sides.contains(&-1) && sides.contains(&1)) {
            mesh.faces.push(face);
            continue;
        }
        let n = ids.len();
        for keep in [-1, 1] {
            // Cada vértice de la parte, con las marcas (se ve, es línea, es
            // costura) de la arista que sale de él dentro de la parte.
            let mut piece: Vec<(usize, [bool; 3])> = Vec::with_capacity(n + 1);
            for k in 0..n {
                let (a, b) = (ids[k], ids[(k + 1) % n]);
                let (sa, sb) = (sides[k], sides[(k + 1) % n]);
                let marks = [face.visible, face.line, face.seam].map(|m| m & (1 << k) != 0);
                if sa == keep || sa == 0 {
                    // Desde un vértice sobre el plano hacia el otro lado, la
                    // parte sigue por el corte.
                    let along = !(sa == 0 && sb == -keep);
                    piece.push((a, marks.map(|m| along && m)));
                }
                if sa * sb == -1 {
                    let vertices = &mut mesh.vertices;
                    let cut = *cuts.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let (p, q) = (vertices[a], vertices[b]);
                        let t = (at - p[0]) / (q[0] - p[0]);
                        vertices.push([at, p[1] + t * (q[1] - p[1]), p[2] + t * (q[2] - p[2])]);
                        vertices.len() - 1
                    });
                    let along = sb == keep;
                    piece.push((cut, marks.map(|m| along && m)));
                }
            }
            mesh.faces.extend(fan(&piece));
        }
    }
}

/// Las caras de un polígono dado por sus vértices, cada uno con las marcas
/// (se ve, es línea, es costura) de la arista que sale de él: en abanico
/// desde el primero, cuadriláteros y, si sobra un lado, un triángulo. Las
/// diagonales del abanico van ocultas.
fn fan(polygon: &[(usize, [bool; 3])]) -> Vec<Face> {
    let n = polygon.len();
    let mut out = Vec::new();
    let mut k = 1;
    while k + 1 < n {
        let corners: Vec<usize> = if k + 2 < n {
            vec![0, k, k + 1, k + 2]
        } else {
            vec![0, k, k + 1]
        };
        let m = corners.len();
        let mut face = Face {
            corners: [0; 4],
            count: m as u8,
            visible: 0,
            line: 0,
            seam: 0,
        };
        for (j, &c) in corners.iter().enumerate() {
            face.corners[j] = polygon[c].0;
            let next = corners[(j + 1) % m];
            if next == c + 1 || (c == n - 1 && next == 0) {
                let [visible, line, seam] = polygon[c].1.map(|m| u8::from(m) << j);
                face.visible |= visible;
                face.line |= line;
                face.seam |= seam;
            }
        }
        out.push(face);
        k += 2;
    }
    out
}

/// De qué vértice del polígono parte su abanico de caras: del primero, salvo
/// que así una cara quede de canto (la de tres puntos de un mismo lado, con el
/// del medio hundido en una costura o en un vidrio), quebrada contra el
/// polígono más que medio pliegue (`CREASE_DEGREES`): contra la de la celda
/// vecina llegaría a uno, y `finish` dejaría a la vista un trazo suelto.
/// Entonces, del primero que no deja ninguna así o, si no lo hay, ninguna más
/// quebrada que un pliegue. Tampoco una sin área, la de tres puntos en línea:
/// sobre una esquina viva, `finish` no separaría sus dos lados.
fn fan_start(ids: &[usize], vertices: &[Point3]) -> usize {
    let n = ids.len();
    if n < 5 {
        return 0;
    }
    let whole = newell(ids, vertices);
    let clean = |start: usize, cos: f64, solid: bool| {
        let at = |k: usize| ids[(start + k) % n];
        (1..n - 1).step_by(2).all(|k| {
            let corners = [at(0), at(k), at(k + 1), at(k + 2)];
            let normal = newell(&corners[..(n - k + 1).min(4)], vertices);
            (dot(normal, normal) == 0.0 && !solid) || dot(normal, whole) >= cos
        })
    };
    let bends = [CREASE_DEGREES / 2.0, CREASE_DEGREES].map(|angle| angle.to_radians().cos());
    [true, false]
        .into_iter()
        .flat_map(|solid| bends.map(|cos| (cos, solid)))
        .find_map(|(cos, solid)| (0..n).find(|&start| clean(start, cos, solid)))
        .unwrap_or(0)
}

/// Normal unitaria de Newell de la cara (cero si no tiene área).
fn face_normal(face: &Face, vertices: &[Point3]) -> Point3 {
    newell(face.indices(), vertices)
}

/// Normal unitaria de Newell del polígono `ids` (cero si no tiene área).
fn newell(ids: &[usize], vertices: &[Point3]) -> Point3 {
    let mut n = [0.0; 3];
    for k in 0..ids.len() {
        let (a, b) = (vertices[ids[k]], vertices[ids[(k + 1) % ids.len()]]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let length = dot(n, n).sqrt();
    if length > 1e-14 {
        n.map(|c| c / length)
    } else {
        [0.0; 3]
    }
}

/// Ángulo de pliegue: dos caras que se encuentran más quebradas que esto
/// no comparten el vértice (arista viva en el sombreado).
const CREASE_DEGREES: f64 = 50.0;

/// Un pliegue de menos de esto, apenas sobre `CREASE_DEGREES`, no se dibuja si
/// se desvanece (`faded_creases`).
const FAINT_DEGREES: f64 = 50.2;

/// OCS no dibuja la arista entre dos caras que se quiebran menos que esto.
const FLAT_DEGREES: f64 = 1.0;

/// Lo más largo (m) que se une de una línea perdida (`join_lines`): a la del capó
/// de un furgón le faltan 15 cm para llegar al faro.
const LINE_GAP: f64 = 0.16;

/// Las caras, sin `f`, que tienen los vértices `a` y `b`; `incident` da las de
/// cada vértice.
fn across(
    incident: &[Vec<usize>],
    f: usize,
    [a, b]: [usize; 2],
) -> impl Iterator<Item = usize> + '_ {
    let beside = incident[a].iter().copied();
    beside.filter(move |g| *g != f && incident[b].contains(g))
}

/// Pasa a costura los tramos cortos, de hasta `LINE_GAP`, en que se pierde una
/// línea que sigue a la vista: ahí las dos caras se quiebran menos que
/// `FLAT_DEGREES`, y se vería cortada. Las puntas del tramo dan a la línea, que
/// sigue más o menos derecha, o al borde de su color, y al menos una, a la
/// línea: si solo tocan otras, de través, la suya no se ve en ninguna parte. La
/// arista en que la línea vuelve a verse pasa también a costura: una sola no
/// separa sus dos lados en la punta (`finish`).
fn join_lines(mesh: &mut Mesh, normals: &[Point3], incident: &[Vec<usize>]) {
    let cos_flat = FLAT_DEGREES.to_radians().cos();
    // Adónde va cada línea que sale de un vértice, y si ahí se pierde.
    let mut lines: Vec<Vec<(usize, bool)>> = vec![Vec::new(); incident.len()];
    for (f, face) in mesh.faces.iter().enumerate() {
        let ids = face.indices();
        for k in (0..ids.len()).filter(|k| face.line & (1 << k) != 0) {
            let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
            if lines[a].iter().all(|l| l.0 != b) {
                let level = |g| dot(normals[f], normals[g]) >= cos_flat;
                let lost = face.seam & (1 << k) == 0 && across(incident, f, [a, b]).any(level);
                lines[a].push((b, lost));
                lines[b].push((a, lost));
            }
        }
    }
    let step = |a: usize, b: usize| sub(mesh.vertices[b], mesh.vertices[a]);
    let on_border = |v: usize| {
        incident[v].iter().any(|&f| {
            let mut ends = mesh.faces[f].around(v).into_iter();
            ends.any(|w| across(incident, f, [v, w]).next().is_none())
        })
    };
    let mut met = vec![false; incident.len()];
    let mut seams: Vec<(usize, usize)> = Vec::new();
    for start in 0..incident.len() {
        if met[start] || lines[start].iter().all(|l| !l.1) {
            continue;
        }
        // El tramo entero, desde uno de sus vértices.
        met[start] = true;
        let (mut run, mut next) = (vec![start], 0);
        let (mut edges, mut length) = (Vec::new(), 0.0);
        while let Some(&v) = run.get(next) {
            next += 1;
            for &(w, _) in lines[v].iter().filter(|l| l.1) {
                // Se llega a cada arista desde sus dos puntas.
                if v < w {
                    edges.push((v, w));
                    length += dot(step(v, w), step(v, w)).sqrt();
                }
                if !met[w] {
                    met[w] = true;
                    run.push(w);
                }
            }
        }
        let (mut whole, mut beyond) = (length <= LINE_GAP, Vec::new());
        for &v in &run {
            let mut lost = lines[v].iter().filter(|l| l.1);
            let (Some(&(u, _)), None) = (lost.next(), lost.next()) else {
                continue;
            };
            let ahead = |l: &&(usize, bool)| {
                !l.1 && dot(geom::unit(step(u, v)), geom::unit(step(v, l.0))) > 0.5
            };
            match lines[v].iter().find(ahead) {
                Some(&(w, _)) => beyond.push((v, w)),
                None => whole &= on_border(v),
            }
        }
        if whole && !beyond.is_empty() {
            seams.extend(edges.into_iter().chain(beyond));
        }
    }
    for (a, b) in seams {
        for &f in &incident[a] {
            let face = &mut mesh.faces[f];
            if let Some(k) = face.edge_between(a, b) {
                face.line |= 1 << k;
                face.seam |= 1 << k;
            }
        }
    }
}

/// Las aristas de los pliegues apenas marcados, de menos de `FAINT_DEGREES`,
/// que terminan en el aire: rayas sueltas, como la del montante junto a la
/// puerta de un bus, que solo dobla sobre el dintel. Una punta queda en el aire
/// si no llega a ella nada más que se vea: el borde de su color, una línea ni un
/// pliegue franco.
fn faded_creases(
    mesh: &Mesh,
    normals: &[Point3],
    incident: &[Vec<usize>],
) -> HashSet<(usize, usize)> {
    let [crease, faint] = [CREASE_DEGREES, FAINT_DEGREES].map(|a| a.to_radians().cos());
    let bend = |f: usize, g: usize| dot(normals[f], normals[g]);
    // Adónde va cada uno de esos pliegues que sale de un vértice.
    let mut folds: HashMap<usize, Vec<usize>> = HashMap::default();
    for (f, face) in mesh.faces.iter().enumerate() {
        let ids = face.indices();
        for k in 0..ids.len() {
            let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
            let slight = |g| (faint..crease).contains(&bend(f, g));
            // La otra cara recorre la arista al revés.
            if a < b && across(incident, f, [a, b]).any(slight) {
                folds.entry(a).or_default().push(b);
                folds.entry(b).or_default().push(a);
            }
        }
    }
    let held = |v: usize| {
        incident[v].iter().any(|&f| {
            let face = &mesh.faces[f];
            face.around(v).into_iter().any(|w| {
                let line = |k: usize| face.line & (1 << k) != 0;
                let mut beside = across(incident, f, [v, w]).peekable();
                face.edge_between(v, w).is_some_and(line)
                    || beside.peek().is_none()
                    || beside.any(|g| bend(f, g) < faint)
            })
        })
    };
    // Desde cada punta en el aire, hasta donde el pliegue se junta con algo.
    let mut out = HashSet::default();
    let mut ends: Vec<usize> = folds.keys().copied().collect();
    while let Some(v) = ends.pop() {
        let [w] = folds[&v][..] else { continue };
        if !held(v) {
            out.insert((v.min(w), v.max(w)));
            folds.insert(v, Vec::new());
            folds.entry(w).and_modify(|l| l.retain(|&u| u != v));
            ends.push(w);
        }
    }
    out
}

/// Deja la malla lista para OCS: separa los vértices donde dos caras se
/// encuentran en un pliegue de más de `CREASE_DEGREES` (el sombreado
/// promedia las normales solo en los vértices compartidos), salvo los que se
/// desvanecen (`faded_creases`), y marca visibles solo las aristas que usa una
/// sola cara: contornos, pliegues y bordes de color. Las interiores de una
/// superficie suave quedan ocultas. Una costura que pasa entre dos caras a menos
/// de `FLAT_DEGREES` (su surco es de pocos milímetros y las caras de un costado,
/// anchas) también separa sus vértices: OCS la dibujaría cortada. Y lo mismo los
/// tramos cortos en que se pierde una línea (`join_lines`).
fn finish(mesh: &mut Mesh) {
    let normals: Vec<Point3> = mesh
        .faces
        .iter()
        .map(|f| face_normal(f, &mesh.vertices))
        .collect();
    let mut incident: Vec<Vec<usize>> = vec![Vec::new(); mesh.vertices.len()];
    for (f, face) in mesh.faces.iter().enumerate() {
        for &v in face.indices() {
            incident[v].push(f);
        }
    }
    join_lines(mesh, &normals, &incident);
    let faded = faded_creases(mesh, &normals, &incident);
    let cos_crease = CREASE_DEGREES.to_radians().cos();
    let cos_flat = FLAT_DEGREES.to_radians().cos();
    // Los vértices de las costuras que OCS no dibujaría.
    let mut flat = vec![false; mesh.vertices.len()];
    for (f, face) in mesh.faces.iter().enumerate() {
        let ids = face.indices();
        for k in (0..ids.len()).filter(|k| face.seam & (1 << k) != 0) {
            let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
            let level = |g| dot(normals[f], normals[g]) >= cos_flat;
            if across(&incident, f, [a, b]).any(level) {
                flat[a] = true;
                flat[b] = true;
            }
        }
    }
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    // Solo los vértices originales: sus copias ya quedan separadas.
    for (v, faces) in incident.into_iter().enumerate() {
        if faces.len() < 2 {
            continue;
        }
        // Unión de las caras suaves que comparten una arista en `v`.
        let mut parent: Vec<usize> = (0..faces.len()).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        for a in 0..faces.len() {
            for b in a + 1..faces.len() {
                let (pa, pb) = (normals[faces[a]], normals[faces[b]]);
                let (fa, fb) = (&mesh.faces[faces[a]], &mesh.faces[faces[b]]);
                let nb = fb.around(v);
                let cut = |w| flat[v] && (fa.seam_between(v, w) || fb.seam_between(v, w));
                let shared = |w: &usize| nb.contains(w) && !cut(*w);
                let Some(w) = fa.around(v).into_iter().find(shared) else {
                    continue;
                };
                let degenerate = dot(pa, pa) == 0.0 || dot(pb, pb) == 0.0;
                if degenerate || dot(pa, pb) >= cos_crease || faded.contains(&key(v, w)) {
                    let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                    parent[ra.max(rb)] = ra.min(rb);
                }
            }
        }
        let mut copies: HashMap<usize, usize> = HashMap::default();
        for (i, &f) in faces.iter().enumerate() {
            let r = root(&mut parent, i);
            if r == root(&mut parent, 0) {
                continue;
            }
            let copy = *copies.entry(r).or_insert_with(|| {
                let p = mesh.vertices[v];
                mesh.vertices.push(p);
                mesh.vertices.len() - 1
            });
            mesh.faces[f] = mesh.faces[f].remap(|i| if i == v { copy } else { i });
        }
    }
    // Aristas por sus dos vértices: una que usa una sola cara (o más de
    // dos) es contorno o pliegue y se ve, salvo que su cara la oculte.
    let mut uses: HashMap<(usize, usize), u32> = HashMap::default();
    for face in &mesh.faces {
        let ids = face.indices();
        for k in 0..ids.len() {
            *uses
                .entry(key(ids[k], ids[(k + 1) % ids.len()]))
                .or_default() += 1;
        }
    }
    for face in &mut mesh.faces {
        let ids: Vec<usize> = face.indices().to_vec();
        for k in 0..ids.len() {
            let count = uses[&key(ids[k], ids[(k + 1) % ids.len()])];
            let shown = face.edge_visible(k);
            let line = face.line & (1 << k) != 0;
            face.set_edge(k, (shown && count != 2) || line);
        }
    }
}

impl Builder {
    /// La malla del color `rgb` de las piezas que se agregan, en su bastidor
    /// o entre ambos (se crea la primera vez).
    fn mesh(&mut self, rgb: [u8; 3]) -> usize {
        let current = self.current;
        if let Some(index) = self
            .meshes
            .iter()
            .zip(&self.attach)
            .position(|(mesh, &a)| mesh.rgb == rgb && a == current)
        {
            return index;
        }
        self.meshes.push(Mesh {
            rgb,
            vertices: Vec::new(),
            faces: Vec::new(),
        });
        self.lookup.push(HashMap::default());
        self.attach.push(current);
        self.meshes.len() - 1
    }

    /// Las piezas que se agregan desde ahora van enteras con el bastidor
    /// `half` de la articulación central. Sin la unión declarada, todas van
    /// juntas, con la postura de la unidad.
    fn on(&mut self, half: Half) {
        if self.split {
            self.current = Attach::Frame(half);
        }
    }

    /// Las piezas que se agregan desde ahora (el cuerpo o el vástago de un
    /// cilindro de dirección, a lo largo de la recta de sus pernos) giran en
    /// `pin`, del bastidor `half`, para apuntar siempre a `toward`, del otro
    /// (`Link`). Sin la unión declarada, van con la unidad.
    fn pinned(&mut self, pin: Point3, half: Half, toward: Point3) {
        self.link(Link {
            pin,
            toward,
            half,
            stretch: false,
        });
    }

    /// Las piezas que se agregan desde ahora (una manguera, de `from` a
    /// `to`) van de `from`, del bastidor `half`, a `to`, del otro, y se
    /// estiran entre ambos (`Link`). Sin la unión declarada, van con la
    /// unidad.
    fn hose(&mut self, from: Point3, half: Half, to: Point3) {
        self.link(Link {
            pin: from,
            toward: to,
            half,
            stretch: true,
        });
    }

    fn link(&mut self, link: Link) {
        if self.split {
            self.links.push(link);
            self.current = Attach::Link(self.links.len() - 1);
        }
    }

    fn vertex(&mut self, mesh: usize, p: Point3) -> usize {
        self.vertex_in(mesh, p, 0)
    }

    /// Ciñe las mallas hechas hasta ahora a los tramos `steps` de una planta
    /// de rectángulos (`Unit::body_steps`, en metros desde el frente): parte
    /// sus caras en el límite entre cada dos tramos (`split_faces_at`) y lleva
    /// cada vértice, de lado, al semiancho del tramo donde está o, en un
    /// límite, al del más angosto de los dos que toca. Así cada cara queda en
    /// un tramo y dentro de su ancho. Los vértices movidos ya no se comparten
    /// con las caras que se agreguen después.
    fn fit_to_steps(&mut self, steps: &[(f64, f64, f64)]) {
        for (mesh, lookup) in self.meshes.iter_mut().zip(&mut self.lookup) {
            for pair in steps.windows(2) {
                split_faces_at(mesh, pair[0].1);
            }
            for vertex in &mut mesh.vertices {
                let x = vertex[0];
                let half = steps
                    .iter()
                    .filter(|&&(from, to, _)| from - CUT_EPS <= x && x <= to + CUT_EPS)
                    .map(|&(_, _, width)| width / 2.0)
                    .fold(f64::INFINITY, f64::min);
                if half.is_finite() {
                    vertex[1] = vertex[1].clamp(-half, half);
                }
            }
            lookup.clear();
        }
    }

    /// El vértice en `p` del grupo de suavizado `group`: las caras de un
    /// mismo grupo lo comparten (normal promediada); otro grupo tiene el suyo
    /// (pliegue).
    fn vertex_in(&mut self, mesh: usize, p: Point3, group: u32) -> usize {
        let key = (p.map(|c| (c + 0.0).to_bits()), group);
        let vertices = &mut self.meshes[mesh].vertices;
        *self.lookup[mesh].entry(key).or_insert_with(|| {
            vertices.push(p);
            vertices.len() - 1
        })
    }

    fn surface(&mut self, rgb: [u8; 3], points: &[Point3], faces: impl IntoIterator<Item = Face>) {
        let mesh = self.mesh(rgb);
        let ids: Vec<usize> = points.iter().map(|&p| self.vertex(mesh, p)).collect();
        self.meshes[mesh]
            .faces
            .extend(faces.into_iter().map(|face| face.remap(|v| ids[v])));
    }

    /// Como `polygon`, pero sin aristas visibles en la vista alámbrica.
    fn hidden_polygon(&mut self, rgb: [u8; 3], points: &[Point3], group: u32) {
        let mesh = self.mesh(rgb);
        let from = self.meshes[mesh].faces.len();
        self.polygon(rgb, points, group);
        for face in &mut self.meshes[mesh].faces[from..] {
            face.visible = 0;
            face.line = 0;
            face.seam = 0;
        }
    }

    /// Un polígono plano y convexo (de 3 o más vértices, en el orden de su
    /// normal hacia fuera) del grupo `group`, en triángulos y cuadriláteros.
    fn polygon(&mut self, rgb: [u8; 3], points: &[Point3], group: u32) {
        self.polygon_with_lines(rgb, points, &vec![false; points.len()], group);
    }

    /// Como `polygon`; `lines[k]` marca la arista del punto `k` al siguiente
    /// como línea de la carrocería (se ve aunque la compartan dos caras).
    fn polygon_with_lines(&mut self, rgb: [u8; 3], points: &[Point3], lines: &[bool], group: u32) {
        let edge = |&line: &bool| if line { Edge::Line } else { Edge::Plain };
        let edges: Vec<Edge> = lines.iter().map(edge).collect();
        self.polygon_with_edges(rgb, points, &edges, group);
    }

    /// Como `polygon`; `edges[k]` es la clase de la arista del punto `k` al
    /// siguiente.
    fn polygon_with_edges(&mut self, rgb: [u8; 3], points: &[Point3], edges: &[Edge], group: u32) {
        let mesh = self.mesh(rgb);
        let mut ids: Vec<usize> = Vec::with_capacity(points.len());
        let mut marks: Vec<Edge> = Vec::with_capacity(points.len());
        for (k, &p) in points.iter().enumerate() {
            let id = self.vertex_in(mesh, p, group);
            let edge = edges.get(k).copied().unwrap_or(Edge::Plain);
            // Un punto repetido acorta la arista anterior: queda la suya.
            if ids.last() == Some(&id) {
                if let Some(last) = marks.last_mut() {
                    *last = edge;
                }
                continue;
            }
            ids.push(id);
            marks.push(edge);
        }
        while ids.len() > 1 && ids.first() == ids.last() {
            ids.pop();
            marks.pop();
        }
        let n = ids.len();
        if n < 3 {
            return;
        }
        let start = fan_start(&ids, &self.meshes[mesh].vertices);
        ids.rotate_left(start);
        marks.rotate_left(start);
        let faces = &mut self.meshes[mesh].faces;
        // Abanico de cuadriláteros desde el primer vértice; queda un
        // triángulo si sobra un lado. Las aristas del borde del polígono
        // llevan su marca; las diagonales del abanico, no.
        let border = |a: usize, b: usize| -> Edge {
            if b == a + 1 {
                marks[a]
            } else if a == n - 1 && b == 0 {
                marks[n - 1]
            } else {
                Edge::Plain
            }
        };
        let mut k = 1;
        while k + 1 < n {
            let corners: Vec<usize> = if k + 2 < n {
                vec![0, k, k + 1, k + 2]
            } else {
                vec![0, k, k + 1]
            };
            let mut face = if corners.len() == 4 {
                Face::quad([ids[0], ids[k], ids[k + 1], ids[k + 2]])
            } else {
                Face::triangle([ids[0], ids[k], ids[k + 1]])
            };
            for e in 0..corners.len() {
                let edge = border(corners[e], corners[(e + 1) % corners.len()]);
                face.line |= u8::from(edge != Edge::Plain) << e;
                face.seam |= u8::from(edge == Edge::Seam) << e;
            }
            faces.push(face);
            k += corners.len() - 2;
        }
    }

    /// Una cara plana en el orden dado (su normal, por la mano derecha, mira
    /// hacia fuera). Sin área se omite; con dos vértices iguales queda en
    /// triángulo.
    fn face(&mut self, rgb: [u8; 3], q: [Point3; 4]) {
        if loft::area(&q) < 1e-10 {
            return;
        }
        let mesh = self.mesh(rgb);
        let mut ids: Vec<usize> = q.iter().map(|&p| self.vertex(mesh, p)).collect();
        ids.dedup();
        if ids.len() > 1 && ids.first() == ids.last() {
            ids.pop();
        }
        let face = match ids[..] {
            [a, b, c, d] => Face::quad([a, b, c, d]),
            [a, b, c] => Face::triangle([a, b, c]),
            _ => return,
        };
        self.meshes[mesh].faces.push(face);
    }

    /// Cara de un sólido convexo, vuelta hacia fuera de `inside`.
    fn convex_face(&mut self, rgb: [u8; 3], mut q: [Point3; 4], inside: Point3) {
        // Normal de Newell: vale también con un vértice repetido.
        let mut n = [0.0; 3];
        for i in 0..4 {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let centre = q.iter().fold([0.0; 3], |c, p| {
            [c[0] + p[0] / 4.0, c[1] + p[1] / 4.0, c[2] + p[2] / 4.0]
        });
        if dot(n, sub(centre, inside)) < 0.0 {
            q.reverse();
        }
        self.face(rgb, q);
    }

    /// Prisma recto: el polígono convexo `ring` desplazado por `along`.
    fn prism(&mut self, rgb: [u8; 3], ring: &[Point3], along: Point3) {
        let top: Vec<Point3> = ring
            .iter()
            .map(|p| [p[0] + along[0], p[1] + along[1], p[2] + along[2]])
            .collect();
        let count = ring.len() as f64;
        let mut inside = [0.0; 3];
        for p in ring {
            for a in 0..3 {
                inside[a] += (p[a] + along[a] * 0.5) / count;
            }
        }
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            self.convex_face(rgb, [ring[i], ring[j], top[j], top[i]], inside);
        }
        for cap in [ring, &top[..]] {
            let centre = cap.iter().fold([0.0; 3], |c, p| {
                [
                    c[0] + p[0] / count,
                    c[1] + p[1] / count,
                    c[2] + p[2] / count,
                ]
            });
            for i in 0..cap.len() {
                let j = (i + 1) % cap.len();
                self.convex_face(rgb, [centre, cap[i], cap[j], cap[j]], inside);
            }
        }
    }

    fn cuboid(&mut self, rgb: [u8; 3], x: [f64; 2], y: [f64; 2], z: [f64; 2]) {
        let ring = [
            [x[0], y[0], z[0]],
            [x[1], y[0], z[0]],
            [x[1], y[1], z[0]],
            [x[0], y[1], z[0]],
        ];
        self.prism(rgb, &ring, [0.0, 0.0, z[1] - z[0]]);
    }

    /// Cilindro (o elipse) de eje x, entre `x[0]` y `x[1]`.
    fn cylinder_x(&mut self, rgb: [u8; 3], x: [f64; 2], centre: Point, radii: Point, sides: u32) {
        let ring: Vec<Point3> = (0..sides)
            .map(|i| {
                let a = TAU * f64::from(i) / f64::from(sides);
                [
                    x[0],
                    centre.0 + radii.0 * a.cos(),
                    centre.1 + radii.1 * a.sin(),
                ]
            })
            .collect();
        self.prism(rgb, &ring, [x[1] - x[0], 0.0, 0.0]);
    }

    /// Cilindro vertical, entre `z[0]` y `z[1]`.
    fn cylinder_z(&mut self, rgb: [u8; 3], centre: Point, z: [f64; 2], radius: f64, sides: u32) {
        let ring: Vec<Point3> = (0..sides)
            .map(|i| {
                let a = TAU * f64::from(i) / f64::from(sides);
                [
                    centre.0 + radius * a.cos(),
                    centre.1 + radius * a.sin(),
                    z[0],
                ]
            })
            .collect();
        self.prism(rgb, &ring, [0.0, 0.0, z[1] - z[0]]);
    }

    fn cap(&mut self, rgb: [u8; 3], vertices: &[Point3], reverse: bool) {
        let mut points = Vec::with_capacity(vertices.len() + 1);
        let mut center = [0.0; 3];
        for p in vertices {
            for a in 0..3 {
                center[a] += p[a] / vertices.len() as f64;
            }
        }
        points.push(center);
        points.extend_from_slice(vertices);
        self.surface(
            rgb,
            &points,
            (0..vertices.len()).map(|i| {
                let a = i + 1;
                let b = (i + 1) % vertices.len() + 1;
                Face::triangle(if reverse { [0, b, a] } else { [0, a, b] })
            }),
        );
    }

    /// Cierra el anillo entre dos secciones con el mismo número de puntos.
    fn band(&mut self, rgb: [u8; 3], lower: &[Point3], upper: &[Point3]) {
        let n = lower.len();
        let points: Vec<Point3> = lower.iter().chain(upper).copied().collect();
        self.surface(
            rgb,
            &points,
            (0..n).map(|i| {
                let j = (i + 1) % n;
                Face::quad([i, j, n + j, n + i])
            }),
        );
    }

    /// La rueda llena el rectángulo de su neumático en planta. Uno ancho
    /// (rueda doble) se dibuja como dos neumáticos con una ranura entre ellos.
    fn wheel(&mut self, wheel: Wheel, hub: Hub, paints: WheelPaints) {
        let width = wheel.right - wheel.left;
        let outer_right = wheel.left + wheel.right > 0.0;
        // Un neumático agrícola solo llega a 0,65 m; uno de carretera, a menos
        // de 0,40 m.
        let single = if hub == Hub::Farm { 0.70 } else { 0.40 };
        if width >= single {
            let gap = (width * 0.08).min(0.05);
            let each = (width - gap) * 0.5;
            // El neumático de dentro queda tras el de fuera: su llanta, lisa.
            let inner = Hub::Plain(hub.sides());
            let (first, second) = if outer_right {
                (inner, hub)
            } else {
                (hub, inner)
            };
            self.tyre(
                wheel,
                [wheel.left, wheel.left + each],
                outer_right,
                first,
                paints,
            );
            self.tyre(
                wheel,
                [wheel.right - each, wheel.right],
                outer_right,
                second,
                paints,
            );
        } else {
            self.tyre(wheel, [wheel.left, wheel.right], outer_right, hub, paints);
        }
    }

    /// Neumático de hombros redondeados y, en la cara exterior, flanco,
    /// pestaña de la llanta y una cara rebajada: rayos de aleación o disco de
    /// acero con perforaciones y tuercas.
    fn tyre(
        &mut self,
        wheel: Wheel,
        [y0, y1]: [f64; 2],
        outer_right: bool,
        hub: Hub,
        paints: WheelPaints,
    ) {
        let WheelPaints { tyre, rim } = paints;
        let sides = hub.sides();
        let r = wheel.radius;
        let ring = |y: f64, radius: f64| -> Vec<Point3> {
            (0..sides)
                .map(|i| {
                    let angle = TAU * i as f64 / sides as f64 + TAU / 4.0;
                    [wheel.x + radius * angle.cos(), y, r + radius * angle.sin()]
                })
                .collect()
        };
        let width = y1 - y0;
        let tread = (ring(y1, r), ring(y0, r));
        // Banda de rodado: la normal mira hacia fuera cuando el anillo de
        // mayor y va primero.
        self.band(tyre, &tread.0, &tread.1);
        let (outer, inner, y, inward) = if outer_right {
            (tread.0, tread.1, y1, -1.0)
        } else {
            (tread.1, tread.0, y0, 1.0)
        };
        self.cap(tyre, &inner, !outer_right);
        let annulus = |builder: &mut Self,
                       from: &[Point3],
                       to: &[Point3],
                       paint: &dyn Fn(usize) -> [u8; 3]| {
            for i in 0..sides {
                let j = (i + 1) % sides;
                // Del anillo menor al mayor, la cara mira hacia +y.
                let mut q = [to[i], to[j], from[j], from[i]];
                if !outer_right {
                    q.reverse();
                }
                builder.face(paint(i), q);
            }
        };
        let farm = hub == Hub::Farm;
        let dish = if farm {
            width * 0.25
        } else {
            (width * 0.10).min(0.03)
        };
        // La cara de la llanta baja desde la pestaña hacia el cubo (un
        // disco cóncavo), sin pared interior.
        let (flange, bead) = if farm { (0.56, 0.52) } else { (0.73, 0.68) };
        let barrel = ring(y, r * bead);
        annulus(self, &outer, &ring(y, r * flange), &|_| tyre);
        annulus(self, &ring(y, r * flange), &barrel, &|_| rim);
        let face = |radius: f64, depth: f64| ring(y + inward * dish * depth, r * radius);
        match hub {
            Hub::Spokes(count) => {
                let period = sides / count as usize;
                let a = face(0.28, 0.5);
                // Rayos delgados entre ventanas anchas (con muchos rayos, un
                // sector de cada período); el cubo, macizo.
                let spoke = |i: usize| {
                    let k = i % period;
                    if period <= 3 {
                        k == 0
                    } else {
                        k == 0 || k + 1 == period
                    }
                };
                annulus(self, &barrel, &a, &|i| if spoke(i) { rim } else { tyre });
                self.cap(rim, &a, outer_right);
            }
            Hub::Steel => {
                // Disco de acero: un anillo de ranuras ovaladas parejas (huecos
                // por los que se ve el interior oscuro del neumático), el plato
                // del cubo con sus tuercas y una tapa central.
                let (a, b, c) = (face(0.60, 0.8), face(0.40, 1.0), face(0.16, 1.0));
                annulus(self, &barrel, &a, &|_| rim);
                let plate = y + inward * dish;
                let inside: Point3 = [wheel.x, plate + inward * 0.5, r];
                let per = sides / STEEL_SLOTS;
                let at = |radius: f64, angle: f64, y: f64| -> Point3 {
                    [wheel.x + radius * angle.cos(), y, r + radius * angle.sin()]
                };
                for k in 0..STEEL_SLOTS {
                    let s0 = k * per;
                    // Borde del sector: el arco exterior y el interior de vuelta.
                    let mut edge: Vec<Point3> = (0..=per).map(|i| a[(s0 + i) % sides]).collect();
                    edge.extend((0..=per).rev().map(|i| b[(s0 + i) % sides]));
                    let mid = TAU * (s0 as f64 + per as f64 * 0.5) / sides as f64 + TAU / 4.0;
                    let centre = at(r * 0.50, mid, y + inward * dish * 0.9);
                    let (tangent, radial) = ([-mid.sin(), mid.cos()], [mid.cos(), mid.sin()]);
                    let (long, short) = (r * 0.17, r * 0.065);
                    // Óvalo con un punto por cada punto del borde, en la misma
                    // dirección desde su centro: la franja entre ambos no se
                    // cruza.
                    let oval: Vec<Point3> = edge
                        .iter()
                        .map(|p| {
                            let (dx, dz) = (p[0] - centre[0], p[2] - centre[2]);
                            let (u, v) = (
                                dx * tangent[0] + dz * tangent[1],
                                dx * radial[0] + dz * radial[1],
                            );
                            let phi = v.atan2(u);
                            [
                                centre[0]
                                    + long * phi.cos() * tangent[0]
                                    + short * phi.sin() * radial[0],
                                centre[1],
                                centre[2]
                                    + long * phi.cos() * tangent[1]
                                    + short * phi.sin() * radial[1],
                            ]
                        })
                        .collect();
                    for j in 0..edge.len() {
                        let n = (j + 1) % edge.len();
                        self.convex_face(rim, [edge[j], edge[n], oval[n], oval[j]], inside);
                    }
                }
                annulus(self, &b, &c, &|_| rim);
                self.cap(rim, &c, outer_right);
                // Tuercas redondas entre las ranuras y la tapa central: discos
                // algo por delante del plato (se ve su contorno).
                let nuts = if r < 0.45 { 6 } else { 8 };
                let disc =
                    |builder: &mut Self, cx: f64, cz: f64, radius: f64, sides: u32, rise: f64| {
                        let mut ring: Vec<Point3> = (0..sides)
                            .map(|i| {
                                let t = TAU * f64::from(i) / f64::from(sides);
                                [
                                    cx + radius * t.cos(),
                                    plate - inward * rise,
                                    cz + radius * t.sin(),
                                ]
                            })
                            .collect();
                        if facing(&ring, inside) < 0.0 {
                            ring.reverse();
                        }
                        builder.polygon(rim, &ring, 0);
                    };
                for k in 0..nuts {
                    let t = TAU * (k as f64 + 0.5) / nuts as f64 + TAU / 4.0;
                    disc(
                        self,
                        wheel.x + r * 0.28 * t.cos(),
                        r + r * 0.28 * t.sin(),
                        r * 0.045,
                        6,
                        0.006,
                    );
                }
                disc(self, wheel.x, r, r * 0.11, 12, 0.012);
            }
            Hub::Plain(_) => self.cap(rim, &barrel, outer_right),
            Hub::Farm => {
                // Tambor hondo, el hueco oscuro entre la llanta y su disco, el
                // disco, que sale hacia el cubo, su cara y el cubo.
                let rings = [
                    (0.50, 1.0, rim),
                    (0.42, 1.0, tyre),
                    (0.30, 0.35, rim),
                    (0.15, 0.35, rim),
                    (0.13, 0.05, rim),
                ];
                let mut from = barrel;
                for (radius, depth, rgb) in rings {
                    let to = face(radius, depth);
                    annulus(self, &from, &to, &|_| rgb);
                    from = to;
                }
                self.cap(rim, &from, outer_right);
            }
            Hub::Cover => {
                // Disco abombado hacia fuera hasta una tapa central con su
                // aro oscuro.
                let (a, b, c) = (face(0.62, 0.6), face(0.30, 0.15), face(0.26, 0.1));
                annulus(self, &barrel, &a, &|_| rim);
                annulus(self, &a, &b, &|_| rim);
                annulus(self, &b, &c, &|_| tyre);
                self.cap(rim, &c, outer_right);
            }
        }
    }
}

/// Colores de una rueda: neumático (y ventanas de la llanta) y llanta.
#[derive(Clone, Copy, Debug)]
struct WheelPaints {
    tyre: [u8; 3],
    rim: [u8; 3],
}

/// Cara exterior de la llanta: rayos de aleación (cuántos) o disco de acero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hub {
    Spokes(u32),
    Steel,
    /// Tapa lisa de bus: un disco con su tapa central.
    Cover,
    /// Llanta lisa, con estos lados: la del neumático de dentro de un par,
    /// tapada por el de fuera.
    Plain(usize),
    /// Llanta honda y chica de un tractor agrícola o de su remolque, bajo un
    /// solo neumático ancho.
    Farm,
}

impl Hub {
    /// Lados de los anillos de la rueda.
    fn sides(self) -> usize {
        match self {
            // Con muchos rayos, tres lados por rayo bastan.
            Self::Spokes(count) if count >= 8 => 3 * count as usize,
            Self::Spokes(count) => 6 * count as usize,
            Self::Steel => 4 * STEEL_SLOTS,
            Self::Cover | Self::Farm => 32,
            Self::Plain(sides) => sides,
        }
    }
}

/// Ranuras del disco de una llanta de acero.
const STEEL_SLOTS: usize = 6;

/// Signo de la normal de los puntos (por la mano derecha) respecto de la
/// dirección que se aleja de `inside`: positivo si mira hacia fuera.
fn facing(points: &[Point3], inside: Point3) -> f64 {
    let mut n = [0.0; 3];
    let mut c = [0.0; 3];
    for k in 0..points.len() {
        let (a, b) = (points[k], points[(k + 1) % points.len()]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        for i in 0..3 {
            c[i] += a[i] / points.len() as f64;
        }
    }
    dot(n, sub(c, inside))
}

#[derive(Clone, Debug)]
struct Outline {
    points: Vec<Point>,
    from: f64,
    to: f64,
}

impl Outline {
    fn new(points: &[Point]) -> Self {
        let mut points = points.to_vec();
        // Las tapas del plano local usan el sentido antihorario.
        let area: f64 = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .map(|(&(x, y), &(a, b))| x * b - y * a)
            .sum();
        if area < 0.0 {
            points.reverse();
        }
        let (from, to) = points
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| {
                (a.min(p.0), b.max(p.0))
            });
        Self { points, from, to }
    }

    fn rect(x: [f64; 2], y: [f64; 2]) -> Self {
        Self::new(&[(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])])
    }

    /// Lados derecho e izquierdo (y mínimo y máximo) del contorno en `x`.
    /// En un vértice da su ordenada exacta.
    fn span_at(&self, x: f64) -> (f64, f64) {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for (&a, &b) in self.points.iter().zip(self.points.iter().cycle().skip(1)) {
            let y = if x == a.0 {
                a.1
            } else if x == b.0 {
                b.1
            } else if x > a.0.min(b.0) && x < a.0.max(b.0) {
                a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
            } else {
                continue;
            };
            low = low.min(y);
            high = high.max(y);
        }
        (low, high)
    }

    /// La parte del contorno entre `from` y `to`, con los cortes como vértices.
    fn clip(&self, from: f64, to: f64) -> Self {
        let cut = |points: &[Point], at: f64, keep_ahead: bool| {
            let inside = |p: Point| if keep_ahead { p.0 <= at } else { p.0 >= at };
            let mut out = Vec::new();
            for (i, &a) in points.iter().enumerate() {
                let b = points[(i + 1) % points.len()];
                if inside(a) {
                    out.push(a);
                }
                if inside(a) != inside(b) && a.0 != b.0 {
                    out.push((at, a.1 + (b.1 - a.1) * (at - a.0) / (b.0 - a.0)));
                }
            }
            out
        };
        let behind = cut(&self.points, from, false);
        Self::new(&cut(&behind, to, true))
    }
}

#[derive(Clone, Copy, Debug)]
struct Wheel {
    x: f64,
    radius: f64,
    left: f64,
    right: f64,
}

impl Wheel {
    /// La rueda de la sección del neumático en planta: un rectángulo de
    /// cuatro esquinas. Cualquier otra forma toma su rectángulo envolvente, y
    /// una sin puntos (o que no son números) no es rueda: `None`.
    fn of(path: &PlanPath) -> Option<Self> {
        if let [(start, first), (_, second), (end, _), _] = path.points[..] {
            return Some(Self {
                x: (start + end) * 0.5,
                radius: (end - start) * 0.5,
                left: first.min(second),
                right: first.max(second),
            });
        }
        let (x0, x1, y0, y1) = path.points.iter().fold(
            (
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ),
            |(x0, x1, y0, y1), &(x, y)| (x0.min(x), x1.max(x), y0.min(y), y1.max(y)),
        );
        (x0.is_finite() && x1.is_finite() && y0.is_finite() && y1.is_finite()).then_some(Self {
            x: (x0 + x1) * 0.5,
            radius: (x1 - x0) * 0.5,
            left: y0,
            right: y1,
        })
    }

    /// Mitad del largo del paso de rueda.
    fn reach(self) -> f64 {
        self.radius * 1.12
    }

    /// Altura del borde del paso de rueda en `x`, si `x` está sobre la rueda.
    fn opening(self, x: f64) -> Option<f64> {
        let dx = x - self.x;
        (dx.abs() < self.reach()).then(|| self.radius + (self.reach().powi(2) - dx * dx).sqrt())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Body {
    Car,
    Suv,
    Pickup,
    Van,
    Tipper,
    Bus,
    Truck,
    Tractor,
    Trailer,
    Minero,
    Grua,
    Retroexcavadora,
    Manipulador,
    Barredora,
    Horquilla,
    Minicargador,
    Rodillo,
    Motocicleta,
    Ciclo,
    Emergencia,
    UrbanoPesado,
    LogisticaEspecial,
    TierraMineria,
}

impl Body {
    fn of(vehicle: &Vehicle, index: usize) -> Self {
        let id = vehicle.catalogue_id();
        // De los vehículos con antetren convertidor, solo él tiene generador
        // propio: sus otras unidades siguen su ficha de forma pesada.
        if id == "ficha-portuario-kalmar-drg450" || crate::side_view::is_converter_dolly(id, index)
        {
            return Self::LogisticaEspecial;
        }
        if matches!(
            id,
            "ficha-cargador-cat-950gc"
                | "ficha-dumper-cat-745"
                | "ficha-motoniveladora-cat-140"
                | "ficha-minero-epiroc-st14"
                | "ficha-excavadora-cat-320"
        ) {
            return Self::TierraMineria;
        }
        if index == 0 {
            // Un vehículo sin remolques toma el modelo de su completo.
            match id {
                // El automóvil del P/T y del P/B de AASHTO arrastra su
                // remolque como camioneta, con la ficha de forma de la F-150, y
                // el de Alberta es una camioneta también solo.
                "ficha-pickup-ford-f150-xl-2024"
                | "ficha-pickup-toyota-hilux-hl3"
                | "aashto-p-t"
                | "aashto-p-b"
                | "ca-ab-hgdg-automovil"
                | "ca-ab-hgdg-automovil-casa-rodante" => return Self::Pickup,
                // La ambulancia es un furgón Sprinter de techo alto con su
                // ficha de forma de caja.
                "ficha-furgon-iveco-daily-42s-3520-2026"
                | "ficha-furgon-iveco-daily-42s-4100-2026"
                | "ficha-ambulancia-sprinter-419"
                | "nl-crow-ambulancia"
                | "es31ic-furgon"
                | "jp-kozorei-vehiculo-pequeno"
                | "lv-lvc-furgon"
                | "sk-ssc-furgon"
                | "gh-rdg-furgon"
                | "lt-r3601-furgon"
                | "kr-gujo-vehiculo-pequeno" => return Self::Van,
                "ficha-camion-hino-300-616-tolva-2525" | "ficha-camion-hino-300-717-tolva" => {
                    return Self::Tipper
                }
                // Las máquinas especiales se modelan a las medidas de su
                // ficha: un vehículo propio hecho de una de ellas (otro id,
                // otras medidas) toma la carrocería genérica de su silueta.
                "ficha-minero-cat-777-05" | "ficha-minero-cat-798-ac" => return Self::Minero,
                "ficha-grua-tadano-gr-500exl" => return Self::Grua,
                "ficha-retroexcavadora-case-580n-s2" | "ficha-retroexcavadora-deere-310sl" => {
                    return Self::Retroexcavadora
                }
                "ficha-manipulador-manitou-mt-625-h" => return Self::Manipulador,
                "ficha-barredora-schmidt-swingo-200" => return Self::Barredora,
                "ficha-horquilla-linde-h25d" => return Self::Horquilla,
                "ficha-minicargador-bobcat-s650" => return Self::Minicargador,
                "ficha-rodillo-dynapac-cc1400-vi" => return Self::Rodillo,
                "ficha-bicicleta" => return Self::Ciclo,
                "ficha-bomberos-rosenbauer-l32a-xs" => return Self::Emergencia,
                "ficha-camion-recolector-econic-faun" | "ficha-camion-mixer-arocs-3236" => {
                    return Self::UrbanoPesado
                }
                "ficha-moto-yamaha-mt03"
                | "ficha-moto-honda-pcx160"
                | "ficha-moto-honda-crf250l"
                | "ficha-triciclo-honda-gyro-canopy" => return Self::Motocicleta,
                // El scooter de movilidad no es un automóvil, aunque lleve su
                // silueta: sigue los cascos y las piezas de su ficha, como
                // los vehículos pesados.
                "nl-crow-scooter-movilidad" => return Self::Truck,
                _ => {}
            }
            if vehicle.silhouette_kind() == Silhouette::Auto
                && vehicle.units[0]
                    .steer_axle
                    .as_ref()
                    .is_some_and(|a| a.track == 0.0)
            {
                return Self::Motocicleta;
            }
        }
        // El remolque de bote de la casa rodante MH/B de AASHTO es un
        // remolque, no una unidad de bus: sigue los cascos de su ficha.
        if (id, index) == ("aashto-mh-b", 1) {
            return Self::Trailer;
        }
        match (vehicle.silhouette_kind(), index) {
            (Silhouette::Auto, 0) if id.starts_with("ficha-suv") => Self::Suv,
            (Silhouette::Auto, 0) => Self::Car,
            (Silhouette::Bus | Silhouette::BusArticulado, _) => Self::Bus,
            (Silhouette::Camion, 0) => Self::Truck,
            (Silhouette::Semirremolque, 0) => Self::Tractor,
            _ => Self::Trailer,
        }
    }
}

/// Lo que cada carrocería necesita de su unidad, en el croquis de planta.
struct Ctx<'a> {
    id: &'a str,
    unit: &'a Unit,
    l: f64,
    w: f64,
    h: f64,
    /// Primera unidad del vehículo (la que lleva el frente).
    front: bool,
    /// Última unidad del vehículo dibujado (la que lleva la cola).
    tail: bool,
    /// El remolque que lleva una carga sobre su soporte (`Unit::is_load`).
    under_load: bool,
    wheels: Vec<Wheel>,
    bodies: Vec<Outline>,
    /// Contornos cerrados de detalle de la planta, en su orden.
    details: Vec<Outline>,
    /// Con la unión declarada, hasta qué `x` desde el frente la planta va
    /// con el bastidor delantero (`PlanView::split`): las piezas van con el
    /// bastidor delantero o el trasero (`Builder::on`).
    split: Option<f64>,
}

impl Ctx<'_> {
    fn half(&self) -> f64 {
        self.w * 0.5
    }

    /// El bastidor de lo que está en `x`, con la regla de la planta: hasta
    /// `split`, el delantero.
    fn half_at(&self, x: f64) -> Half {
        match self.split {
            Some(split) if x > split => Half::Rear,
            _ => Half::Front,
        }
    }

    /// Borde inferior de la carrocería en `x`: `clear` sobre el suelo, o el
    /// paso de rueda sobre una rueda.
    fn sill(&self, x: f64, clear: f64) -> f64 {
        self.wheels
            .iter()
            .filter_map(|w| w.opening(x))
            .fold(clear, f64::max)
    }

    /// Una rueda por posición a lo largo de la unidad.
    fn axles(&self) -> Vec<Wheel> {
        let mut out: Vec<Wheel> = Vec::new();
        for &w in &self.wheels {
            if out.iter().all(|o| (o.x - w.x).abs() > 1e-6) {
                out.push(w);
            }
        }
        out.sort_by(|a, b| a.x.total_cmp(&b.x));
        out
    }

    fn near_arch(&self, x: f64, margin: f64) -> bool {
        self.wheels
            .iter()
            .any(|w| (x - w.x).abs() < w.reach() + margin)
    }

    /// Estaciones que redondean los pasos de rueda.
    fn arch_breaks(&self) -> Vec<f64> {
        self.axles()
            .iter()
            .flat_map(|w| {
                [
                    -1.0, -0.93, -0.8, -0.6, -0.33, 0.0, 0.33, 0.6, 0.8, 0.93, 1.0,
                ]
                .map(|p| w.x + w.reach() * p)
            })
            .collect()
    }
}

/// Una malla local por material de cada unidad. Se construye una sola vez
/// y se reutiliza en las posturas de una trayectoria.
pub struct VehicleModel {
    pub units: Vec<Vec<Mesh>>,
    bellows: Vec<Bellows>,
    /// Las lanzas telescópicas (`RearSteering::Reach`).
    poles: Vec<Pole>,
    /// Una máquina de articulación central con la unión declarada, cuyo
    /// modelo lleva sus piezas en sus dos bastidores (`at_halves`).
    halves: Option<Halves>,
}

/// Los dos bastidores del modelo de una máquina de articulación central.
struct Halves {
    /// Del eje trasero al delantero (m): el bastidor delantero va con la
    /// postura de su eje.
    wheelbase: f64,
    /// Por malla de la unidad, sus tramos de vértices en orden: desde qué
    /// vértice y cómo va cada uno (hasta el siguiente o el final).
    segments: Vec<Vec<(usize, Attach)>>,
    /// Las piezas entre los dos bastidores (`Attach::Link`), en las
    /// coordenadas de la unidad.
    links: Vec<Link>,
}

/// Una pieza entre los dos bastidores en una postura: gira en su perno, ya
/// en la postura de su bastidor, hasta apuntar al otro anclaje.
struct LinkPose {
    pin: Point3,
    /// El giro mínimo de `from` a `to`.
    turn: [[f64; 3]; 3],
    /// La dirección del perno al otro anclaje, tal como la deja el bastidor
    /// del perno, y la que tiene en la postura.
    from: Point3,
    to: Point3,
    /// Cuánto se estira a lo largo de esa dirección (1 si no se estira).
    stretch: f64,
}

impl LinkPose {
    /// `frame` pone un punto en la postura de un bastidor.
    fn new(link: &Link, frame: impl Fn(Point3, Half) -> Point3) -> Self {
        let pin = frame(link.pin, link.half);
        let rigid = sub(frame(link.toward, link.half), pin);
        let reach = sub(frame(link.toward, link.half.other()), pin);
        let (from, to) = (link_direction(rigid), link_direction(reach));
        let rigid_length = dot(rigid, rigid).sqrt();
        Self {
            pin,
            turn: rotation(from, to),
            from,
            to,
            stretch: if link.stretch && rigid_length > 0.0 {
                dot(reach, reach).sqrt() / rigid_length
            } else {
                1.0
            },
        }
    }

    /// `p`, ya en la postura del bastidor del perno, en la de la pieza.
    fn place(&self, p: Point3) -> Point3 {
        let q = sub(p, self.pin);
        let longer = dot(q, self.from) * (self.stretch - 1.0);
        std::array::from_fn(|i| self.pin[i] + dot(self.turn[i], q) + longer * self.to[i])
    }
}

/// La dirección de `a`, dividida por su largo exacto: nula si `a` lo es
/// (una pieza entre los bastidores con sus dos anclajes en el mismo punto,
/// que falla en depuración). No es `geom::unit`, que multiplica por la
/// inversa del largo.
fn link_direction(a: Point3) -> Point3 {
    let length = dot(a, a).sqrt();
    debug_assert!(
        length > 1e-9,
        "una pieza entre los bastidores tiene sus dos anclajes en el mismo punto"
    );
    if length > 0.0 {
        a.map(|c| c / length)
    } else {
        a
    }
}

/// El giro mínimo que lleva la dirección unitaria `a` a la `b`, por filas.
/// Si son opuestas (una pieza entre los bastidores que tendría que girar
/// media vuelta, que falla en depuración) o una es nula, no gira.
fn rotation(a: Point3, b: Point3) -> [[f64; 3]; 3] {
    let c = dot(a, b);
    debug_assert!(
        c > -1.0 + 1e-9,
        "una pieza entre los bastidores apunta al revés de su anclaje"
    );
    if c.is_nan() || c <= -1.0 + 1e-9 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let v = cross(a, b);
    let k = 1.0 / (1.0 + c);
    // I + [v]× + [v]×² / (1 + a·b), con [v]×² = v vᵀ − |v|² I.
    let skew = [[0.0, -v[2], v[1]], [v[2], 0.0, -v[0]], [-v[1], v[0], 0.0]];
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let identity = if i == j { 1.0 - k * dot(v, v) } else { 0.0 };
            identity + skew[i][j] + k * v[i] * v[j]
        })
    })
}

impl Halves {
    /// Las mallas `meshes` de la unidad, con el bastidor delantero en
    /// `front`, el trasero en `rear` y cada pieza entre ellos en su postura.
    fn place(&self, meshes: &[Mesh], front: UnitPose, rear: UnitPose) -> Vec<Mesh> {
        let frame = |[ahead, left, z]: Point3, half: Half| -> Point3 {
            let (x, y) = match half {
                Half::Front => front.world_point(ahead - self.wheelbase, left),
                Half::Rear => rear.world_point(ahead, left),
            };
            [x, y, z]
        };
        let links: Vec<LinkPose> = self.links.iter().map(|l| LinkPose::new(l, frame)).collect();
        meshes
            .iter()
            .zip(&self.segments)
            .map(|(m, segments)| {
                let mut vertices = Vec::with_capacity(m.vertices.len());
                for (s, &(from, attach)) in segments.iter().enumerate() {
                    let to = segments.get(s + 1).map_or(m.vertices.len(), |next| next.0);
                    vertices.extend(m.vertices[from..to].iter().map(|&p| match attach {
                        Attach::Frame(half) => frame(p, half),
                        Attach::Link(i) => links[i].place(frame(p, self.links[i].half)),
                    }));
                }
                Mesh {
                    rgb: m.rgb,
                    vertices,
                    faces: m.faces.clone(),
                }
            })
            .collect()
    }
}

/// Lo que da `build_unit`: las mallas de la unidad y, con la unión
/// declarada, sus tramos y sus piezas entre bastidores (`Halves`).
struct Built {
    meshes: Vec<Mesh>,
    segments: Vec<Vec<(usize, Attach)>>,
    links: Vec<Link>,
}

impl VehicleModel {
    /// Las cotas deben estar declaradas en todas las unidades.
    pub fn new(vehicle: &Vehicle) -> Option<Self> {
        if vehicle.units.is_empty() || vehicle.units.iter().any(|u| u.height.is_none()) {
            return None;
        }
        let plan = PlanView::new(vehicle);
        let mut built: Vec<Built> = vehicle
            .units
            .iter()
            .enumerate()
            .map(|(index, unit)| build_unit(vehicle, unit, index, &plan))
            .collect();
        // Solo la unidad única de una articulación central puede llevar
        // piezas en el bastidor trasero o entre ambos.
        let halves = built
            .first_mut()
            .filter(|b| {
                b.segments
                    .iter()
                    .flatten()
                    .any(|&(_, attach)| attach != Attach::Frame(Half::Front))
            })
            .map(|b| Halves {
                wheelbase: vehicle.wheelbase(),
                segments: std::mem::take(&mut b.segments),
                links: std::mem::take(&mut b.links),
            });
        let units = built.into_iter().map(|b| b.meshes).collect();
        let bellows = if vehicle.silhouette_kind() == Silhouette::BusArticulado {
            vehicle
                .units
                .windows(2)
                .map(|pair| {
                    let style =
                        spec::for_vehicle(vehicle.catalogue_id()).and_then(bellows::Style::of);
                    Bellows::new(&pair[0], &pair[1], style)
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(Self {
            units,
            bellows,
            poles: Pole::all(vehicle),
            halves,
        })
    }

    /// Cuántas mallas da `at` en cada postura.
    pub fn meshes_per_pose(&self) -> usize {
        self.units.iter().map(Vec::len).sum::<usize>() + self.bellows.len() + self.poles.len()
    }

    pub fn aligned(vehicle: &Vehicle) -> Option<Vec<Mesh>> {
        let model = Self::new(vehicle)?;
        Some(model.at(&aligned_units(vehicle)).collect())
    }

    /// Las mallas con cada unidad en su postura de `poses`, rígida.
    pub fn at<'a>(&'a self, poses: &'a [UnitPose]) -> impl Iterator<Item = Mesh> + 'a {
        self.at_halves(poses, &[])
    }

    /// Como `at`, y una máquina de articulación central con la unión
    /// declarada, con cada bastidor y sus piezas en su postura de `halves`
    /// (las de `Frame::halves`, con que se dibuja la planta: ver
    /// `PlanView::at_frame`), y cada cilindro y manguera entre ellos de un
    /// anclaje al otro (`Link`). Sin ellas (`halves` vacío), o en cualquier
    /// otro vehículo, es `at`.
    pub fn at_halves<'a>(
        &'a self,
        units: &'a [UnitPose],
        halves: &'a [UnitPose],
    ) -> impl Iterator<Item = Mesh> + 'a {
        let bent: Option<Vec<Mesh>> = match (&self.halves, halves, self.units.first()) {
            (Some(split), &[front, rear], Some(meshes)) => Some(split.place(meshes, front, rear)),
            _ => None,
        };
        // La unidad de los bastidores ya va en `bent`; las demás, rígidas.
        let placed = usize::from(bent.is_some());
        bent.into_iter()
            .flatten()
            .chain(
                self.units
                    .iter()
                    .zip(units)
                    .skip(placed)
                    .flat_map(|(meshes, &pose)| {
                        meshes.iter().map(move |m| Mesh {
                            rgb: m.rgb,
                            vertices: m.placed_at(pose).collect(),
                            faces: m.faces.clone(),
                        })
                    }),
            )
            .chain(
                self.bellows
                    .iter()
                    .zip(units.windows(2))
                    .map(|(link, pair)| link.at(pair[0], pair[1])),
            )
            .chain(
                self.poles
                    .iter()
                    .filter_map(|pole| pole.ends(units).map(pole_mesh)),
            )
    }
}

/// Revisión de un modelo para las herramientas, con los criterios de las
/// pruebas: tamaño, envolvente de cálculo y avisos.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// En la postura alineada (todas las unidades).
    pub vertices: usize,
    pub faces: usize,
    /// Aristas visibles, contadas por cara (como las escribe el POLYFACE).
    pub visible_edges: usize,
    pub meshes_per_pose: usize,
    /// Vértices fuera de la envolvente de su unidad (largo, alto y ancho;
    /// una rueda puede salir del ancho dentro de su neumático en planta).
    pub outside: usize,
    /// El modelo llega a los extremos de la envolvente de cada unidad, con
    /// la tolerancia de las pruebas (1e-8 m): frente y cola, un costado, el
    /// suelo y la altura.
    pub touches_length: bool,
    pub touches_width: bool,
    pub touches_height: bool,
    /// Puntos del contorno en planta de la carrocería sin un vértice del
    /// modelo encima (la planta y el 3D deben coincidir).
    pub missing_plan_points: usize,
    pub warnings: Vec<String>,
}

/// Tolerancia de las pruebas de la envolvente (m).
const ENVELOPE_TOLERANCE: f64 = 1e-8;

/// El tramo delante del frente de la unidad `index` que puede ocupar su
/// lanza: en una unidad arrastrada cuyo enganche queda delante de su frente
/// (voladizo delantero negativo) y cuya ficha de forma pesada (la que sigue
/// el modelo, `spec::for_vehicle`) declara una lanza en esa unidad
/// (`pesado::Part::Lanza` con su `unit`), su largo hasta el enganche y su
/// semiancho, el de la V de la planta en el frente. Queda dentro del largo
/// del vehículo. Una unidad sin lanza en su ficha (la segunda unidad de un
/// bus articulado) no tiene ese tramo.
fn drawbar_room(vehicle: &Vehicle, index: usize) -> Option<(f64, f64)> {
    let unit = vehicle.units.get(index)?;
    let drawbar = spec::for_vehicle(vehicle.catalogue_id())
        .and_then(|s| s.heavy.as_ref())
        .is_some_and(|heavy| {
            heavy
                .parts
                .iter()
                .any(|p| matches!(p, pesado::Part::Lanza { .. }) && p.unit() == index)
        });
    (index > 0 && unit.front_overhang < 0.0 && drawbar)
        .then(|| (-unit.front_overhang, DRAWBAR_SPREAD * unit.width))
}

/// Vértices y aristas visibles por unidad: 8 000 y 9 000; una unidad de un
/// bus (más larga, con ventanas, puertas y equipos del techo), 13 500 y
/// 9 000; una unidad de un vehículo pesado con ficha de forma (cabina con sus
/// vidrios hundidos, chasis, estanques y ruedas gemelas), 16 000 y 18 000.
const UNIT_BUDGET: (usize, usize) = (8000, 9000);
const BUS_UNIT_BUDGET: (usize, usize) = (13_500, 9000);
const HEAVY_UNIT_BUDGET: (usize, usize) = (16_000, 18_000);

/// Presupuesto (vértices, aristas visibles) del modelo del vehículo.
pub fn budget(vehicle: &Vehicle) -> (usize, usize) {
    let heavy = spec::for_vehicle(vehicle.catalogue_id()).is_some_and(|s| s.heavy.is_some());
    (0..vehicle.units.len())
        .map(|index| {
            if heavy {
                HEAVY_UNIT_BUDGET
            } else if Body::of(vehicle, index) == Body::Bus {
                BUS_UNIT_BUDGET
            } else {
                UNIT_BUDGET
            }
        })
        .fold((0, 0), |(v, e), (a, b)| (v + a, e + b))
}

/// Revisa el modelo del vehículo como las pruebas (`None` sin alturas).
pub fn report(vehicle: &Vehicle) -> Option<Report> {
    let model = VehicleModel::new(vehicle)?;
    let meshes = VehicleModel::aligned(vehicle)?;
    let plan = PlanView::new(vehicle);
    let e = ENVELOPE_TOLERANCE;
    let mut r = Report {
        meshes_per_pose: model.meshes_per_pose(),
        touches_length: true,
        touches_width: true,
        touches_height: true,
        ..Report::default()
    };
    for (index, (unit, unit_meshes)) in vehicle.units.iter().zip(&model.units).enumerate() {
        let h = unit.height.as_ref()?.metres;
        let front = unit.rear_axle.position;
        let room = drawbar_room(vehicle, index);
        let paths = plan.unit_paths(index);
        let tyres: Vec<Wheel> = paths
            .iter()
            .filter(|p| p.role == Role::Tyre)
            .filter_map(Wheel::of)
            .collect();
        let points = || unit_meshes.iter().flat_map(|m| &m.vertices);
        for &[x, y, z] in points() {
            // Delante del frente, solo la lanza hasta su enganche.
            let drawbar =
                room.is_some_and(|(reach, half)| x <= front + reach + e && y.abs() <= half + e);
            let along = (x <= front + e || drawbar) && x >= front - unit.length - e;
            let up = (-e..=h + e).contains(&z);
            let across = y.abs() <= unit.width / 2.0 + e
                || tyres.iter().any(|w| {
                    (front - x - w.x).abs() <= w.radius + e && y >= w.left - e && y <= w.right + e
                });
            if !(along && up && across) {
                r.outside += 1;
            }
        }
        let any = |test: &dyn Fn(&Point3) -> bool| points().any(test);
        r.touches_length &= any(&|p| (p[0] - front).abs() < e)
            && any(&|p| (p[0] - (front - unit.length)).abs() < e);
        r.touches_width &= any(&|p| (p[1].abs() - unit.width / 2.0).abs() < e);
        // Una carga va sobre sus soportes: no llega al suelo.
        r.touches_height &=
            (unit.is_load() || any(&|p| p[2].abs() < e)) && any(&|p| (p[2] - h).abs() < e);
        for &(x, y) in paths
            .iter()
            .filter(|p| p.role == Role::Body)
            .flat_map(|p| &p.points)
        {
            if !any(&|p| (front - x - p[0]).abs() < e && (y - p[1]).abs() < e) {
                r.missing_plan_points += 1;
            }
        }
    }
    let mut total_edges = 0;
    for mesh in &meshes {
        r.vertices += mesh.vertices.len();
        r.faces += mesh.faces.len();
        let shown: usize = mesh
            .faces
            .iter()
            .map(|f| {
                (0..f.indices().len())
                    .filter(|&k| f.edge_visible(k))
                    .count()
            })
            .sum();
        r.visible_edges += shown;
        total_edges += mesh.faces.iter().map(|f| f.indices().len()).sum::<usize>();
        if shown == 0 {
            r.warnings.push(format!(
                "la malla {:?} no tiene aristas visibles (OCS dibujaría todos sus triángulos)",
                mesh.rgb
            ));
        }
        if mesh.vertices.len() > i16::MAX as usize {
            r.warnings.push(format!(
                "la malla {:?} pasa de {} vértices",
                mesh.rgb,
                i16::MAX
            ));
        }
        let repeated = mesh.faces.iter().any(|f| {
            let mut ids = f.indices().to_vec();
            ids.sort_unstable();
            ids.windows(2).any(|w| w[0] == w[1])
        });
        if repeated {
            r.warnings.push(format!(
                "la malla {:?} tiene una cara con un vértice repetido",
                mesh.rgb
            ));
        }
    }
    let (vertex_budget, edge_budget) = budget(vehicle);
    if r.vertices > vertex_budget {
        r.warnings.push(format!(
            "{} vértices: más de {vertex_budget} en el vehículo",
            r.vertices
        ));
    }
    if r.visible_edges > edge_budget {
        r.warnings.push(format!(
            "{} aristas visibles: más de {edge_budget} en el vehículo",
            r.visible_edges
        ));
    }
    if r.visible_edges * 2 > total_edges {
        r.warnings.push(format!(
            "{} de {total_edges} aristas visibles: más de la mitad",
            r.visible_edges
        ));
    }
    let max_meshes = 14.max(7 * vehicle.units.len());
    if !(6..=max_meshes).contains(&r.meshes_per_pose) {
        r.warnings.push(format!(
            "{} mallas por postura (deben ser de 6 a {max_meshes})",
            r.meshes_per_pose
        ));
    }
    if r.outside > 0 {
        r.warnings
            .push(format!("{} vértices fuera de la envolvente", r.outside));
    }
    for (touches, what) in [
        (r.touches_length, "el largo (frente y cola)"),
        (r.touches_width, "el ancho"),
        (r.touches_height, "el suelo y la altura"),
    ] {
        if !touches {
            r.warnings.push(format!("no llega a {what}"));
        }
    }
    if r.missing_plan_points > 0 {
        r.warnings.push(format!(
            "{} puntos del contorno en planta sin vértice encima",
            r.missing_plan_points
        ));
    }
    Some(r)
}

/// Una lanza telescópica entre sus dos extremos: la barra y, en la mitad del
/// remolque, el tubo por el que corre.
fn pole_mesh(ends: [(f64, f64); 2]) -> Mesh {
    let mut builder = Builder::default();
    for (half, part, z) in [
        (POLE_HALF - 0.02, [0.0, 0.5], [0.90, 1.02]),
        (POLE_HALF, [0.5, 1.0], [0.88, 1.04]),
    ] {
        let ring = Pole::bar(ends, half, part).map(|(x, y)| [x, y, z[0]]);
        builder.prism(BLACK, &ring, [0.0, 0.0, z[1] - z[0]]);
    }
    let mut mesh = builder.meshes.pop().expect("una lanza tiene su malla");
    finish(&mut mesh);
    mesh
}

struct Bellows {
    front: f64,
    rear: f64,
    widths: [f64; 2],
    height: f64,
    /// Enganche, detrás del eje trasero de la unidad delantera (m).
    hitch: f64,
    /// El fuelle de la ficha de forma del vehículo, si la tiene.
    style: Option<bellows::Style>,
}

impl Bellows {
    fn new(previous: &Unit, next: &Unit, style: Option<bellows::Style>) -> Self {
        Self {
            front: previous.rear_axle.position - previous.length,
            rear: next.rear_axle.position,
            widths: [previous.width * 0.40, next.width * 0.40],
            height: previous
                .height
                .as_ref()
                .unwrap()
                .metres
                .min(next.height.as_ref().unwrap().metres),
            hitch: previous
                .hitch_from_rear_axle
                .unwrap_or(previous.length - previous.rear_axle.position),
            style,
        }
    }

    fn at(&self, previous: UnitPose, next: UnitPose) -> Mesh {
        if let Some(style) = &self.style {
            let ends = bellows::Ends {
                front: self.front,
                rear: self.rear,
                widths: self.widths,
                height: self.height,
                hitch: self.hitch,
            };
            return bellows::mesh(style, &ends, previous, next);
        }
        let front = |sign| previous.world_point(self.front, sign * self.widths[0]);
        let rear = |sign| next.world_point(self.rear, sign * self.widths[1]);
        let (a, b, c, d) = (front(1.0), rear(1.0), rear(-1.0), front(-1.0));
        let mut builder = Builder::default();
        // Los pliegues siguen el cuadrilátero que une ambas unidades. Sus
        // extremos quedan dentro del ancho del fuelle en planta.
        let section = |index: u8| {
            let t = f64::from(index) / 12.0;
            let inset = if index.is_multiple_of(2) { 0.0 } else { 0.035 };
            let l = mix([a.0, a.1, 0.0], [b.0, b.1, 0.0], t);
            let r = mix([d.0, d.1, 0.0], [c.0, c.1, 0.0], t);
            let [lx, ly, _] = mix(l, r, inset);
            let [rx, ry, _] = mix(r, l, inset);
            let z = self.height * (0.88 - inset);
            [
                [lx, ly, self.height * 0.19],
                [rx, ry, self.height * 0.19],
                [rx, ry, z],
                [lx, ly, z],
            ]
        };
        for i in 0..12 {
            builder.band(BLACK, &section(i), &section(i + 1));
        }
        let mut mesh = builder.meshes.pop().unwrap();
        finish(&mut mesh);
        mesh
    }
}

/// Las mallas de la unidad `index` y, en una articulación central con la
/// unión declarada, cómo va cada tramo de sus vértices (`Attach`) y sus
/// piezas entre los bastidores.
fn build_unit(vehicle: &Vehicle, unit: &Unit, index: usize, plan: &PlanView) -> Built {
    let paths = plan.unit_paths(index);
    let closed = |role| {
        paths
            .iter()
            .filter(move |p| p.role == role && p.closed)
            .map(|p| Outline::new(&p.points))
    };
    let ctx = Ctx {
        id: vehicle.catalogue_id(),
        unit,
        l: unit.length,
        w: unit.width,
        h: unit.height.as_ref().unwrap().metres,
        front: index == 0,
        tail: index + 1 == vehicle.units.len(),
        under_load: index > 0 && vehicle.units[index - 1].is_load(),
        wheels: paths
            .iter()
            .filter(|p| p.role == Role::Tyre)
            .filter_map(Wheel::of)
            .collect(),
        bodies: closed(Role::Body).collect(),
        details: closed(Role::Detail).collect(),
        // Como en la planta: solo la unidad única de una máquina con la
        // unión declarada.
        split: plan
            .split()
            .filter(|_| index == 0 && vehicle.units.len() == 1),
    };
    let mut builder = Builder {
        split: ctx.split.is_some(),
        ..Builder::default()
    };
    let body = Body::of(vehicle, index);
    // Un automóvil con ficha de forma propia sigue su ficha, también cuando
    // arrastra un remolque (los automóviles con remolque de AASHTO); los
    // demás, las carrocerías genéricas.
    let own = matches!(body, Body::Car | Body::Suv | Body::Pickup)
        .then(|| spec::for_vehicle(ctx.id))
        .flatten()
        .filter(|_| !ctx.bodies.is_empty());
    // Un camión, tracto o semirremolque con ficha de forma pesada sigue sus
    // cascos y piezas.
    let heavy = matches!(
        body,
        Body::Tipper | Body::Truck | Body::Tractor | Body::Trailer
    )
    .then(|| spec::for_vehicle(ctx.id))
    .flatten()
    .and_then(|s| Some((s, s.heavy.as_ref()?)))
    .filter(|_| !ctx.bodies.is_empty());
    // Un furgón o un bus con ficha (cada unidad de un articulado, la suya)
    // es una carrocería de caja.
    let boxed = matches!(body, Body::Van | Body::Bus)
        .then(|| spec::for_unit(ctx.id, index))
        .flatten()
        .filter(|_| !ctx.bodies.is_empty());
    let (hub, paints) = if let Some(spec) = own {
        let paints = WheelPaints {
            tyre: spec.colors.trim,
            rim: spec.colors.chrome,
        };
        (car::build(&mut builder, &ctx, spec), paints)
    } else if let Some((spec, heavy)) = heavy {
        camion::build(&mut builder, &ctx, spec, heavy, index)
    } else if let Some(spec) = boxed {
        let paints = WheelPaints {
            tyre: spec.colors.trim,
            rim: spec.colors.chrome,
        };
        (shell::build(&mut builder, &ctx, spec), paints)
    } else if body == Body::Minero {
        let spec = spec::for_vehicle(ctx.id);
        minero::build(&mut builder, &ctx, spec)
    } else if body == Body::Grua {
        let spec = spec::for_vehicle(ctx.id);
        grua::build(&mut builder, &ctx, spec)
    } else if body == Body::Retroexcavadora {
        let spec = spec::for_vehicle(ctx.id);
        retroexcavadora::build(&mut builder, &ctx, spec)
    } else if body == Body::Manipulador {
        let spec = spec::for_vehicle(ctx.id);
        manipulador::build(&mut builder, &ctx, spec)
    } else if body == Body::Barredora {
        let spec = spec::for_vehicle(ctx.id);
        barredora::build(&mut builder, &ctx, spec)
    } else if body == Body::Horquilla {
        let spec = spec::for_vehicle(ctx.id);
        horquilla::build(&mut builder, &ctx, spec)
    } else if body == Body::Minicargador {
        let spec = spec::for_vehicle(ctx.id);
        minicargador::build(&mut builder, &ctx, spec)
    } else if body == Body::Rodillo {
        let spec = spec::for_vehicle(ctx.id);
        rodillo::build(&mut builder, &ctx, spec)
    } else if body == Body::Motocicleta {
        let spec = spec::for_vehicle(ctx.id);
        motocicleta::build(&mut builder, &ctx, spec)
    } else if body == Body::Ciclo {
        let spec = spec::for_vehicle(ctx.id);
        ciclos::build(&mut builder, &ctx, spec)
    } else if body == Body::Emergencia {
        let spec = spec::for_vehicle(ctx.id);
        emergencia::build(&mut builder, &ctx, spec)
    } else if body == Body::UrbanoPesado {
        let spec = spec::for_vehicle(ctx.id);
        urbano_pesado::build(&mut builder, &ctx, spec)
    } else if body == Body::LogisticaEspecial {
        let spec = spec::for_vehicle(ctx.id);
        logistica_especial::build(&mut builder, &ctx, spec, index)
    } else if body == Body::TierraMineria {
        let spec = spec::for_vehicle(ctx.id);
        tierra_mineria::build(&mut builder, &ctx, spec)
    } else {
        let paints = WheelPaints {
            tyre: BLACK,
            rim: RIM,
        };
        match body {
            Body::Car | Body::Suv | Body::Pickup => bodies::car(&mut builder, &ctx, body),
            Body::Van => bodies::van(&mut builder, &ctx),
            Body::Bus => bodies::bus(&mut builder, &ctx),
            Body::Tipper | Body::Truck | Body::Tractor => trucks::rigid(&mut builder, &ctx, body),
            Body::Trailer => trucks::trailer(&mut builder, &ctx),
            Body::Grua
            | Body::Minero
            | Body::Retroexcavadora
            | Body::Manipulador
            | Body::Barredora
            | Body::Horquilla
            | Body::Minicargador
            | Body::Rodillo
            | Body::Motocicleta
            | Body::Ciclo
            | Body::Emergencia
            | Body::UrbanoPesado
            | Body::LogisticaEspecial
            | Body::TierraMineria => unreachable!(),
        }
        // La carrocería genérica se hace a todo el ancho de la unidad; con
        // una planta de rectángulos (`Unit::body`) se ciñe a ella
        // (`Builder::fit_to_steps`). Las ruedas van aparte.
        let steps = unit.body_steps();
        if !steps.is_empty() {
            builder.fit_to_steps(&steps);
        }
        // Llantas de aleación de cinco rayos en los automóviles y de seis
        // en SUV y pickups; disco de acero en furgones, buses y camiones.
        let hub = match body {
            Body::Car => Hub::Spokes(5),
            Body::Suv | Body::Pickup => Hub::Spokes(6),
            _ => Hub::Steel,
        };
        (hub, paints)
    };
    let custom_wheels = matches!(
        body,
        Body::Retroexcavadora
            | Body::Manipulador
            | Body::Barredora
            | Body::Horquilla
            | Body::Minicargador
            | Body::Rodillo
            | Body::Motocicleta
            | Body::Ciclo
            | Body::TierraMineria
    ) || ctx.id == "ficha-portuario-kalmar-drg450";
    if !custom_wheels {
        for &wheel in &ctx.wheels {
            builder.wheel(wheel, hub, paints);
        }
    }
    // Se invierte x porque el croquis parte en el frente y la postura
    // mide metros hacia delante desde el eje trasero.
    for mesh in &mut builder.meshes {
        for vertex in &mut mesh.vertices {
            vertex[0] = unit.rear_axle.position - vertex[0];
        }
        for face in &mut mesh.faces {
            face.reverse();
        }
        finish(mesh);
    }
    // Una malla por color, en el orden en que aparece, por tramos: los
    // vértices del bastidor delantero, los del trasero y los de cada pieza
    // entre ambos.
    let order = |attach: &Attach| match attach {
        Attach::Frame(Half::Front) => 0,
        Attach::Frame(Half::Rear) => 1,
        Attach::Link(i) => 2 + i,
    };
    let mut colours: Vec<Vec<(Attach, Mesh)>> = Vec::new();
    for (mesh, attach) in builder.meshes.into_iter().zip(builder.attach) {
        match colours.iter_mut().find(|parts| parts[0].1.rgb == mesh.rgb) {
            Some(parts) => parts.push((attach, mesh)),
            None => colours.push(vec![(attach, mesh)]),
        }
    }
    let mut built = Built {
        meshes: Vec::new(),
        segments: Vec::new(),
        links: builder
            .links
            .into_iter()
            .map(|link| {
                let flip = |[x, y, z]: Point3| [unit.rear_axle.position - x, y, z];
                Link {
                    pin: flip(link.pin),
                    toward: flip(link.toward),
                    ..link
                }
            })
            .collect(),
    };
    for mut parts in colours {
        parts.sort_by_key(|(attach, _)| order(attach));
        let mut mesh = Mesh {
            rgb: parts[0].1.rgb,
            vertices: Vec::new(),
            faces: Vec::new(),
        };
        let mut segments = Vec::with_capacity(parts.len());
        for (attach, part) in parts {
            let offset = mesh.vertices.len();
            segments.push((offset, attach));
            mesh.faces
                .extend(part.faces.iter().map(|f| f.remap(|i| i + offset)));
            mesh.vertices.extend(part.vertices);
        }
        // Sin caras (solo los vértices de la planta), no se dibuja.
        if !mesh.faces.is_empty() {
            built.meshes.push(mesh);
            built.segments.push(segments);
        }
    }
    built
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        kinematics::{simulate, Frame},
        library::builtin,
        path::{Path, Pose, Segment},
        HeightBasis,
    };

    #[test]
    fn catalogue_has_3d_geometry_at_every_documented_height() {
        let vehicles = builtin();
        assert_eq!(vehicles.len(), 446);
        for v in vehicles {
            let model = VehicleModel::new(&v).unwrap_or_else(|| panic!("{}", v.id));
            let plan = PlanView::new(&v);
            for (index, (unit, meshes)) in v.units.iter().zip(model.units).enumerate() {
                let height = unit.height.as_ref().unwrap();
                // Cada altura de la biblioteca dice su documento y dónde está
                // el valor; una de referencia, también su regla.
                let basis = height.basis.unwrap_or_else(|| panic!("{}", v.id));
                assert_ne!(basis, HeightBasis::Declared, "{}", v.id);
                assert!(
                    height.document.as_deref().is_some_and(|d| !d.is_empty()),
                    "{}",
                    v.id
                );
                // Dónde está el valor en su documento: página, tabla o fila.
                let locator = height.locator.as_deref().unwrap_or_default();
                assert!(!locator.is_empty(), "{}", v.id);
                if basis == HeightBasis::Reference {
                    assert!(height.derived.is_some(), "{}", v.id);
                }
                if v.id.starts_with("ficha-") || v.id.starts_with("yutong-") {
                    assert_eq!(basis, HeightBasis::Published);
                }
                // Unos troncos no llevan ruedas ni pintura: su madera y sus
                // soportes.
                let fewest = if unit.is_load() { 2 } else { 4 };
                assert!(meshes.len() >= fewest, "{} unidad {index}", v.id);
                let mut low = f64::INFINITY;
                let mut high = f64::NEG_INFINITY;
                let plan_paths = plan.unit_paths(index);
                let half_width = plan_paths
                    .iter()
                    .flat_map(|p| &p.points)
                    .map(|&(_, y)| y.abs())
                    .fold(0.0, f64::max);
                let nominal_front = unit.rear_axle.position;
                // La lanza de un remolque llega a su enganche (`drawbar_room`).
                let reach = drawbar_room(&v, index).map_or(0.0, |(reach, _)| reach);
                for mesh in &meshes {
                    assert!(mesh.vertices.len() <= i16::MAX as usize);
                    for face in &mesh.faces {
                        assert!(face.indices().iter().all(|&i| i < mesh.vertices.len()));
                    }
                    for &[x, y, z] in &mesh.vertices {
                        assert!(x.is_finite() && y.is_finite() && z.is_finite(), "{}", v.id);
                        assert!(
                            (nominal_front - unit.length - 1e-8..=nominal_front + reach + 1e-8)
                                .contains(&x),
                            "{} x={x}",
                            v.id
                        );
                        assert!(y.abs() <= half_width + 1e-8, "{} y={y}", v.id);
                        low = low.min(z);
                        high = high.max(z);
                    }
                }
                if unit.is_load() {
                    assert!(low > 1.0, "{} zmin={low}", v.id);
                } else {
                    assert!(low.abs() < 1e-8, "{} zmin={low}", v.id);
                }
                assert!((high - height.metres).abs() < 1e-8, "{} zmax={high}", v.id);
                for &(x, y) in plan_paths
                    .iter()
                    .filter(|p| p.role == Role::Body)
                    .flat_map(|p| &p.points)
                {
                    assert!(
                        meshes.iter().flat_map(|m| &m.vertices).any(|p| {
                            (nominal_front - x - p[0]).abs() < 1e-8 && (y - p[1]).abs() < 1e-8
                        }),
                        "{} planta ({x}, {y})",
                        v.id
                    );
                }
            }
        }
    }

    /// La lanza telescópica de un maderero va de su enganche, en la cola del
    /// camión, al eje que guía, delante de su remolque: con el conjunto en
    /// recta mide 3,99 m, y si el remolque queda desenganchado, no se dibuja.
    #[test]
    fn the_reach_of_a_logging_truck_spans_from_its_hitch_to_the_axle_it_guides() {
        let truck = builtin()
            .into_iter()
            .find(|v| v.id == "ca-bc-camion-maderero")
            .unwrap();
        let model = VehicleModel::new(&truck).unwrap();
        let poses = aligned_units(&truck);
        let meshes: Vec<Mesh> = model.at(&poses).collect();
        assert_eq!(meshes.len(), model.meshes_per_pose());
        let xs = |m: &Mesh| -> (f64, f64) {
            let x = m.vertices.iter().map(|p| p[0]);
            (
                x.clone().fold(f64::INFINITY, f64::min),
                x.fold(f64::NEG_INFINITY, f64::max),
            )
        };
        // Con el frente en x = 0, el camión mide 10,66 m, y el eje delantero
        // de su remolque va a 14,65 m.
        let (guided, hitch) = xs(meshes.last().unwrap());
        assert!((hitch + 10.66).abs() < 1e-9, "{hitch}");
        assert!((guided + 14.65).abs() < 1e-9, "{guided}");
        let alone = model.at(&poses[..1]).count();
        assert_eq!(alone, model.units[0].len());
    }

    #[test]
    fn articulated_units_and_bellows_use_the_same_poses_as_the_plan() {
        let bus = builtin()
            .into_iter()
            .find(|v| v.id == "redevu-bus-articulado-clase-c")
            .unwrap();
        let model = VehicleModel::new(&bus).unwrap();
        let poses = [
            UnitPose {
                axle: (30.0, 10.0),
                heading: 0.8,
            },
            UnitPose {
                axle: (22.0, 6.0),
                heading: 0.2,
            },
        ];
        let result: Vec<_> = model.at(&poses).collect();
        let rear = &result[model.units[0].len()];
        let v = model.units[1][0].vertices[0];
        let (x, y) = poses[1].world_point(v[0], v[1]);
        assert_eq!(rear.vertices[0], [x, y, v[2]]);
        let plan = PlanView::new(&bus).at(&poses);
        let connector = &plan[PlanView::new(&bus).unit_paths(0).len()];
        let bellows = result.last().unwrap();
        assert_eq!(connector.points.len(), 4);
        for &(x, y) in &connector.points {
            assert!(bellows
                .vertices
                .iter()
                .any(|p| (p[0] - x).hypot(p[1] - y) < 1e-8));
        }
    }

    /// Las máquinas de articulación central de la biblioteca y la
    /// motoniveladora, que dirige sus ruedas delanteras y dobla el bastidor:
    /// con la unión declarada, su planta y su huella van con sus dos
    /// bastidores (`Frame::halves`).
    const FRAME_STEERED: [&str; 5] = [
        "ficha-cargador-cat-950gc",
        "ficha-dumper-cat-745",
        "ficha-minero-epiroc-st14",
        "ficha-motoniveladora-cat-140",
        "ficha-rodillo-dynapac-cc1400-vi",
    ];

    /// La articulación (grados) con que se prueba cada máquina doblada: 25°,
    /// o los tres cuartos de su tope si dobla menos (la motoniveladora, 20°).
    fn bend_target(v: &Vehicle) -> f64 {
        v.frame_steer()
            .map_or(25.0, |frame| 0.75 * frame.max_articulation.to_degrees())
    }

    /// La postura de `v` con sus dos bastidores a `bend_target` (o la más
    /// cercana) a lo largo de media vuelta a la izquierda en su radio
    /// mínimo; sin bastidores, la última.
    fn bent(v: &Vehicle) -> Frame {
        bent_by(v, bend_target(v))
    }

    /// Como `bent`, con los bastidores a `degrees` grados: a la izquierda si
    /// es positivo, a la derecha si es negativo; a 0°, la postura de partida.
    fn bent_by(v: &Vehicle, degrees: f64) -> Frame {
        let path = Path {
            start: Pose {
                x: 6.0,
                y: -3.0,
                heading: 0.7,
            },
            segments: vec![Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: if degrees < 0.0 {
                    -std::f64::consts::PI
                } else {
                    std::f64::consts::PI
                },
            }],
        };
        let off = |f: &Frame| match f.halves[..] {
            [front, rear] => (front.heading - rear.heading - degrees.to_radians()).abs(),
            _ => 0.0,
        };
        simulate(v, &path, 0.02)
            .into_iter()
            .rev()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap()
    }

    /// La postura de `v` con sus bastidores tan doblados como pueden ir, a la
    /// izquierda si `side` es positivo y si no a la derecha: en giro estable,
    /// tras vuelta y media a su radio mínimo.
    fn bent_most(v: &Vehicle, side: f64) -> Frame {
        let path = Path {
            start: Pose {
                x: 6.0,
                y: -3.0,
                heading: 0.7,
            },
            segments: vec![Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: side.signum() * 3.0 * std::f64::consts::PI,
            }],
        };
        let bend = |f: &Frame| (f.halves[0].heading - f.halves[1].heading).abs();
        simulate(v, &path, 0.02)
            .into_iter()
            .max_by(|a, b| bend(a).total_cmp(&bend(b)))
            .unwrap()
    }

    /// Las piezas entre los dos bastidores del modelo (`Attach::Link`): por
    /// cada una, su malla, sus vértices y cómo va.
    fn links_of(model: &VehicleModel) -> Vec<(usize, std::ops::Range<usize>, Link)> {
        let Some(split) = &model.halves else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (k, (mesh, segments)) in model.units[0].iter().zip(&split.segments).enumerate() {
            for (s, &(from, attach)) in segments.iter().enumerate() {
                if let Attach::Link(i) = attach {
                    let to = segments
                        .get(s + 1)
                        .map_or(mesh.vertices.len(), |next| next.0);
                    out.push((k, from..to, split.links[i]));
                }
            }
        }
        out
    }

    /// Los cilindros de dirección y las mangueras que unen los dos bastidores
    /// llegan a sus anclajes en toda postura, a 0°, a ±25° (±15° en la
    /// motoniveladora, `bend_target`) y en la articulación máxima de la
    /// máquina a cada lado: el cuerpo de cada
    /// cilindro sale de su perno en un bastidor y el vástago del suyo en el
    /// otro, uno dentro del otro sobre la recta entre ambos pernos, con el
    /// vástago al menos 5 cm dentro del cuerpo; cada manguera va de un
    /// anclaje al otro.
    #[test]
    fn cylinders_and_hoses_reach_their_mounts_on_both_frames() {
        // Cuerpo y vástago de los dos cilindros del cargador; del cilindro
        // del rodillo y sus dos mangueras. El camión, el minero y la
        // motoniveladora no llevan piezas entre los bastidores.
        let parts = [4, 0, 0, 0, 4];
        let norm = |p: Point3| dot(p, p).sqrt();
        for (id, parts) in FRAME_STEERED.into_iter().zip(parts) {
            let v = builtin().into_iter().find(|v| v.id == id).unwrap();
            let model = VehicleModel::new(&v).unwrap();
            let links = links_of(&model);
            assert_eq!(links.len(), parts, "{id}");
            let w = v.wheelbase();
            // Las posturas a 0° y ±25°, con su ángulo, y las de la
            // articulación máxima a cada lado: más de 29°, o casi el tope de
            // la motoniveladora, que dobla hasta 20°.
            let target = bend_target(&v);
            let most = v
                .frame_steer()
                .map_or(29.0, |frame| frame.max_articulation.to_degrees() - 0.5);
            let mut poses: Vec<(Frame, Option<f64>)> = [0.0, target, -target]
                .into_iter()
                .map(|degrees| (bent_by(&v, degrees), Some(degrees)))
                .collect();
            poses.extend([1.0, -1.0].map(|side| (bent_most(&v, side), None)));
            let mut least = f64::INFINITY;
            for (f, target) in &poses {
                let [front, rear] = [f.halves[0], f.halves[1]];
                let degrees = (front.heading - rear.heading).to_degrees();
                match target {
                    Some(target) => assert!((degrees - target).abs() < 0.5, "{id}: {degrees}°"),
                    None => assert!(degrees.abs() > most, "{id}: máxima a {degrees}°"),
                }
                // Cada anclaje, en la postura de su bastidor.
                let mount = |p: Point3, half: Half| {
                    let (x, y) = match half {
                        Half::Front => front.world_point(p[0] - w, p[1]),
                        Half::Rear => rear.world_point(p[0], p[1]),
                    };
                    [x, y, p[2]]
                };
                let placed: Vec<Mesh> = model.at_halves(&f.units, &f.halves).collect();
                // Por pieza: sus anclajes y lo que llega desde su perno.
                let mut reach = Vec::new();
                for (k, range, link) in &links {
                    let pin = mount(link.pin, link.half);
                    let other = mount(link.toward, link.half.other());
                    let length = norm(sub(other, pin));
                    let axis = sub(other, pin).map(|c| c / length);
                    // Su radio, en el modelo recto, en torno a la recta de
                    // sus anclajes.
                    let straight =
                        sub(link.toward, link.pin).map(|c| c / norm(sub(link.toward, link.pin)));
                    let off = |q: Point3, axis: Point3| {
                        let along = dot(q, axis);
                        (along, norm(sub(q, axis.map(|c| c * along))))
                    };
                    let radius = model.units[0][*k].vertices[range.clone()]
                        .iter()
                        .map(|&p| off(sub(p, link.pin), straight).1)
                        .fold(0.0, f64::max);
                    let points: Vec<(f64, f64, Point3)> = placed[*k].vertices[range.clone()]
                        .iter()
                        .map(|&p| {
                            let (along, out) = off(sub(p, pin), axis);
                            (along, out, p)
                        })
                        .collect();
                    let at = format!("{id} a {degrees:.1}°: {link:?}");
                    for &(along, out, _) in &points {
                        assert!(
                            out <= radius + 1e-9,
                            "{at}: a {out} m de la recta (radio {radius})"
                        );
                        assert!(along >= -1e-9, "{at}: detrás del perno ({along})");
                    }
                    // El extremo del perno, centrado en él; el de una
                    // manguera, también en el otro anclaje.
                    let centred = |at_along: f64| {
                        let ring: Vec<Point3> = points
                            .iter()
                            .filter(|p| (p.0 - at_along).abs() < 1e-9)
                            .map(|p| p.2)
                            .collect();
                        let n = ring.len() as f64;
                        ring.iter().fold([0.0; 3], |c, p| {
                            [c[0] + p[0] / n, c[1] + p[1] / n, c[2] + p[2] / n]
                        })
                    };
                    let gap = |c: Point3, p: Point3| norm(sub(c, p));
                    assert!(gap(centred(0.0), pin) < 1e-9, "{at}: el perno");
                    let far = points.iter().map(|p| p.0).fold(0.0, f64::max);
                    if link.stretch {
                        assert!((far - length).abs() < 1e-9, "{at}: largo {far} de {length}");
                        assert!(gap(centred(far), other) < 1e-9, "{at}: el otro anclaje");
                    }
                    reach.push((*link, far, length));
                }
                // Cada cuerpo con su vástago: los pernos de uno son los del
                // otro, y entre ambos cubren la distancia entre ellos con el
                // vástago al menos 5 cm dentro del cuerpo.
                let cylinders = reach.iter().filter(|r| !r.0.stretch).count();
                let mut pairs = 0;
                for (a, far_a, length) in reach.iter().filter(|r| !r.0.stretch) {
                    for (b, far_b, _) in reach.iter().filter(|r| !r.0.stretch) {
                        if a.pin == b.toward && a.toward == b.pin && a.half != b.half {
                            let inside = far_a + far_b - length;
                            assert!(
                                inside >= 0.05 - 1e-9,
                                "{id} a {degrees:.1}°: el vástago entra {inside} m en el cuerpo"
                            );
                            least = least.min(inside);
                            pairs += 1;
                        }
                    }
                }
                assert_eq!(pairs, cylinders, "{id}: cada cuerpo con su vástago");
            }
            if least.is_finite() {
                let most = poses
                    .iter()
                    .map(|(f, _)| (f.halves[0].heading - f.halves[1].heading).to_degrees())
                    .fold(0.0, |m: f64, d| m.max(d.abs()));
                eprintln!("{id}: hasta {most:.1}°, el vástago entra al menos {least:.3} m");
            }
        }
    }

    /// Una pieza entre los bastidores con sus dos anclajes en el mismo punto
    /// falla en depuración; optimizada, queda rígida con su bastidor, sin
    /// NaN.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "mismo punto"))]
    fn a_link_with_both_mounts_on_one_point_fails_clearly() {
        let link = Link {
            pin: [1.0, 0.0, 0.5],
            toward: [1.0, 0.0, 0.5],
            half: Half::Front,
            stretch: true,
        };
        let pose = LinkPose::new(&link, |p, _| p);
        assert_eq!(pose.place([1.2, 0.1, 0.6]), [1.2, 0.1, 0.6]);
    }

    /// Una pieza entre los bastidores que tendría que girar media vuelta
    /// para llegar a su anclaje falla en depuración; optimizada, queda
    /// rígida con su bastidor, sin NaN.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "al revés"))]
    fn a_link_flipped_against_its_mount_fails_clearly() {
        let link = Link {
            pin: [0.0; 3],
            toward: [1.0, 0.0, 0.0],
            half: Half::Front,
            stretch: false,
        };
        // El otro bastidor deja el anclaje al otro lado del perno.
        let pose = LinkPose::new(&link, |p, half| match half {
            Half::Front => p,
            Half::Rear => p.map(|c| -c),
        });
        assert_eq!(pose.place([0.5, 0.1, 0.0]), [0.5, 0.1, 0.0]);
    }

    /// Cuánto queda `p` fuera del polígono convexo `ring`: 0 si está dentro.
    fn outside_convex(ring: &[Point], p: Point) -> f64 {
        let area: f64 = (0..ring.len())
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        (0..ring.len())
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                // Positivo hacia fuera del lado `a`–`b`.
                -area.signum() * (dx * (p.1 - a.1) - dy * (p.0 - a.0)) / dx.hypot(dy)
            })
            .fold(0.0, f64::max)
    }

    /// Cada máquina de articulación central se dobla en la unión como su
    /// planta (`PlanView::at_frame`): cada punto del contorno de la planta,
    /// del bastidor delantero o del trasero, tiene un vértice del modelo
    /// encima, y lo que el modelo pone sobre un neumático de la planta va con
    /// ese neumático, dentro de su rectángulo.
    #[test]
    fn frame_steered_machines_bend_at_the_joint_like_their_plan() {
        for id in FRAME_STEERED {
            let v = builtin().into_iter().find(|v| v.id == id).unwrap();
            let f = bent(&v);
            let bend = (f.halves[0].heading - f.halves[1].heading).to_degrees();
            assert!((bend - bend_target(&v)).abs() < 0.5, "{id}: {bend}°");
            let model = VehicleModel::new(&v).unwrap();
            let placed: Vec<Mesh> = model.at_halves(&f.units, &f.halves).collect();
            assert_eq!(placed.len(), model.units[0].len(), "{id}");
            let view = PlanView::new(&v);
            let plan = view.at_frame(&f);
            for &(x, y) in plan
                .iter()
                .filter(|p| p.role == Role::Body)
                .flat_map(|p| &p.points)
            {
                assert!(
                    placed
                        .iter()
                        .flat_map(|m| &m.vertices)
                        .any(|p| (p[0] - x).hypot(p[1] - y) < 1e-8),
                    "{id}: planta ({x}, {y})"
                );
            }
            // Los neumáticos de la planta local y los de la postura, en el
            // mismo orden.
            let rear = v.units[0].rear_axle.position;
            let joint = v.units[0].front_overhang + v.declared_joint().unwrap().0;
            let segments = &model.halves.as_ref().unwrap().segments;
            // Cómo va el vértice `i` de la malla `k`: el último tramo que
            // empieza en él o antes.
            let attach = |k: usize, i: usize| {
                segments[k]
                    .iter()
                    .rev()
                    .find(|&&(from, _)| from <= i)
                    .map_or(Attach::default(), |&(_, attach)| attach)
            };
            let local = view.unit_paths(0).iter().filter(|p| p.role == Role::Tyre);
            let world = plan.iter().filter(|p| p.role == Role::Tyre);
            let mut over_tyres = 0;
            for (tyre, quad) in local.zip(world) {
                let w = Wheel::of(tyre).unwrap();
                for (k, (mesh, at)) in model.units[0].iter().zip(&placed).enumerate() {
                    for (i, (p, q)) in mesh.vertices.iter().zip(&at.vertices).enumerate() {
                        let x = rear - p[0];
                        // Una pieza del otro bastidor puede pasar por encima
                        // del neumático: la cabina de la motoniveladora, con
                        // el delantero, sobre las ruedas delanteras del tándem.
                        let own = if w.x > joint { Half::Rear } else { Half::Front };
                        let other_frame =
                            matches!(attach(k, i), Attach::Frame(half) if half != own);
                        if other_frame && p[2] > 2.0 * w.radius {
                            continue;
                        }
                        if (x - w.x).abs() < w.radius - 1e-6
                            && p[1] > w.left + 1e-6
                            && p[1] < w.right - 1e-6
                        {
                            let out = outside_convex(&quad.points, (q[0], q[1]));
                            assert!(out < 1e-8, "{id}: {p:?} a {out} m del neumático");
                            over_tyres += 1;
                        }
                    }
                }
            }
            assert!(over_tyres > 100, "{id}: {over_tyres}");
        }
    }

    /// Solo esas cuatro se doblan: cualquier otro vehículo, de la biblioteca
    /// o propio (también uno hecho de una de ellas, que toma la carrocería
    /// genérica aunque sus posturas traigan bastidores), da en una postura de
    /// giro las mismas mallas, bit a bit, con sus bastidores que con las
    /// posturas de sus unidades, como antes.
    #[test]
    fn only_frame_steered_machines_bend_and_every_other_model_is_placed_as_before() {
        let mut all = catalogue_and_custom();
        for id in FRAME_STEERED {
            let mut own = builtin().into_iter().find(|v| v.id == id).unwrap();
            own.id = format!("propio-{id}");
            all.push(own);
        }
        let bits = |m: Mesh| {
            let vertices: Vec<[u64; 3]> = m.vertices.iter().map(|p| p.map(f64::to_bits)).collect();
            (m.rgb, vertices, m.faces)
        };
        let mut bending = Vec::new();
        for v in &all {
            let model = VehicleModel::new(v).unwrap();
            let f = bent(v);
            let with_halves: Vec<_> = model.at_halves(&f.units, &f.halves).map(bits).collect();
            let rigid: Vec<_> = model.at(&f.units).map(bits).collect();
            if with_halves != rigid {
                bending.push(v.id.as_str());
            }
        }
        assert_eq!(bending, FRAME_STEERED);
    }

    #[test]
    fn an_uncoupled_vehicle_is_its_catalogue_model_without_the_trailers() {
        let (mut checked, mut tractors) = (0, 0);
        for full in builtin().into_iter().filter(|v| v.units.len() > 1) {
            let alone = full.without_trailers().unwrap();
            assert_eq!(alone.catalogue_id(), full.id);
            let whole = VehicleModel::new(&full).unwrap();
            let lead = VehicleModel::new(&alone).unwrap_or_else(|| panic!("{}", alone.id));
            assert_eq!(lead.units.len(), 1, "{}", alone.id);
            assert!(lead.bellows.is_empty(), "{}", alone.id);
            let same = |a: &[Mesh], b: &[Mesh]| {
                a.len() == b.len()
                    && a.iter().zip(b).all(|(m, n)| {
                        m.rgb == n.rgb && m.vertices == n.vertices && m.faces == n.faces
                    })
            };
            // El tracto solo es el mismo tracto. La unidad delantera de un bus
            // articulado cierra su cola sin el fuelle, como su planta
            // (`PlanView`), pero conserva su carrocería y su color.
            if full.silhouette_kind() == Silhouette::Semirremolque {
                assert!(same(&lead.units[0], &whole.units[0]), "{}", alone.id);
                tractors += 1;
            } else {
                assert_eq!(lead.units[0][0].rgb, whole.units[0][0].rgb, "{}", alone.id);
            }
            checked += 1;
        }
        assert!(checked >= 6 && tractors >= 4, "{checked} {tractors}");
    }

    #[test]
    fn a_tyre_that_is_not_a_rectangle_takes_its_bounding_box_and_an_empty_one_is_skipped() {
        let path = |points: Vec<Point>| PlanPath {
            points,
            closed: true,
            role: Role::Tyre,
        };
        let w = Wheel::of(&path(vec![(1.0, 0.2), (1.2, 0.5), (0.6, 0.4)])).unwrap();
        assert!((w.x - 0.9).abs() < 1e-12 && (w.radius - 0.3).abs() < 1e-12);
        assert_eq!((w.left, w.right), (0.2, 0.5));
        assert!(Wheel::of(&path(Vec::new())).is_none());
        assert!(Wheel::of(&path(vec![(f64::NAN, 0.0)])).is_none());
    }

    /// Los vehículos de la biblioteca y uno propio de cada carrocería
    /// genérica (sin modelo de catálogo), algunos con chaflán.
    fn catalogue_and_custom() -> Vec<Vehicle> {
        let library = builtin();
        let mut all = library.clone();
        for (base, chamfer) in [
            ("redevu-auto-468", 0.0),
            ("mercedes-benz-o500u", 0.0),
            ("redevu-camion-2-ejes", 0.0),
            ("aashto-wb-12", 0.0),
            ("redevu-bus-articulado-clase-c", 0.0),
            ("redevu-bus-clase-a", 0.4),
            ("redevu-camion-2-ejes", 0.5),
            ("redevu-auto-579", 0.3),
        ] {
            let mut v = library.iter().find(|v| v.id == base).unwrap().clone();
            v.id = format!("propio-{}", all.len());
            for u in &mut v.units {
                u.corner_chamfer = chamfer;
            }
            all.push(v);
        }
        // A user's tractor shorter than any cab the generic model draws: the
        // fifth wheel and the frame must still fit, without a panic.
        let mut short = library
            .iter()
            .find(|v| v.id == "aashto-wb-12")
            .unwrap()
            .clone();
        short.id = format!("propio-{}", all.len());
        let tractor = &mut short.units[0];
        tractor.length = 1.2;
        tractor.front_overhang = 0.2;
        tractor.rear_overhang = 0.3;
        tractor.steer_axle.as_mut().unwrap().position = 0.2;
        tractor.rear_axle.position = 0.9;
        short.validate().expect("a valid custom vehicle");
        all.push(short);
        // A user's truck barely taller than its tyres: its cargo box still
        // stays under its height.
        let mut low = library
            .iter()
            .find(|v| v.id == "redevu-camion-2-ejes")
            .unwrap()
            .clone();
        low.id = format!("propio-{}", all.len());
        low.units[0].height = Some(crate::BodyHeight::declared(1.05));
        low.validate().expect("a valid low truck");
        all.push(low);
        // A user's truck whose front is 1 m wider than its body behind (a body
        // plan, `Unit::body`): its generic model keeps to that plan.
        let mut wide_front = library
            .iter()
            .find(|v| v.id == "redevu-camion-2-ejes")
            .unwrap()
            .clone();
        wide_front.id = format!("propio-{}", all.len());
        let truck = &mut wide_front.units[0];
        let (length, width) = (truck.length, truck.width);
        truck.width = width + 1.0;
        truck.body = vec![
            crate::BodyPart {
                from: 0.0,
                to: 2.0,
                width: width + 1.0,
            },
            crate::BodyPart {
                from: 2.0,
                to: length,
                width,
            },
        ];
        wide_front.validate().expect("a valid body plan");
        all.push(wide_front);
        // The same truck with its front 5 m 0,6 m wider: the step falls along
        // the cargo box, whose faces cross it.
        let mut long_front = library
            .iter()
            .find(|v| v.id == "redevu-camion-2-ejes")
            .unwrap()
            .clone();
        long_front.id = format!("propio-{}", all.len());
        let truck = &mut long_front.units[0];
        let (length, width) = (truck.length, truck.width);
        truck.width = width + 0.6;
        truck.body = vec![
            crate::BodyPart {
                from: 0.0,
                to: 5.0,
                width: width + 0.6,
            },
            crate::BodyPart {
                from: 5.0,
                to: length,
                width,
            },
        ];
        long_front.validate().expect("a valid body plan");
        all.push(long_front);
        all
    }

    /// Color del vidrio del vehículo: el de su ficha de forma o el común.
    fn glass_of(v: &Vehicle) -> [u8; 3] {
        spec::for_vehicle(v.catalogue_id()).map_or(GLASS, |s| s.colors.glass)
    }

    fn normal(mesh: &Mesh, face: &Face) -> Point3 {
        let i = face.indices();
        let [a, b, c] = [i[0], i[1], i[2]].map(|k| mesh.vertices[k]);
        let (u, v) = (sub(b, a), sub(c, a));
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    }

    /// Todo queda en la envolvente de cálculo de su unidad: el largo, la
    /// altura y el ancho de su planta en cada punto (con una planta de
    /// rectángulos, `Unit::body`, el de ella ahí). Solo una rueda sale del
    /// ancho, y solo dentro del rectángulo de su neumático en planta; y
    /// solo la lanza de un remolque sale de su frente, hasta su enganche y
    /// dentro del semiancho de la V en el frente (`drawbar_room`).
    #[test]
    fn every_vertex_stays_in_its_unit_envelope() {
        for v in catalogue_and_custom() {
            let model = VehicleModel::new(&v).unwrap_or_else(|| panic!("{}", v.id));
            let plan = PlanView::new(&v);
            for (index, (unit, meshes)) in v.units.iter().zip(&model.units).enumerate() {
                let height = unit.height.as_ref().unwrap().metres;
                let front = unit.rear_axle.position;
                let room = drawbar_room(&v, index);
                let tyres: Vec<Wheel> = plan
                    .unit_paths(index)
                    .iter()
                    .filter(|p| p.role == Role::Tyre)
                    .filter_map(Wheel::of)
                    .collect();
                for &[x, y, z] in meshes.iter().flat_map(|m| &m.vertices) {
                    let e = 1e-8;
                    assert!((-e..=height + e).contains(&z), "{} z={z}", v.id);
                    if x > front + e {
                        let (reach, half) = room.unwrap_or_else(|| panic!("{} x={x}", v.id));
                        assert!(
                            x <= front + reach + e && y.abs() <= half + e,
                            "{} unidad {index}: ({x}, {y}, {z}) fuera de la lanza",
                            v.id
                        );
                        continue;
                    }
                    assert!(x >= front - unit.length - e, "{} x={x}", v.id);
                    let local = front - x;
                    let width = [local - e, local, local + e]
                        .into_iter()
                        .map(|x| unit.width_at(x))
                        .fold(0.0, f64::max);
                    if y.abs() > width / 2.0 + e {
                        assert!(
                            tyres.iter().any(|w| {
                                (local - w.x).abs() <= w.radius + e
                                    && y >= w.left - e
                                    && y <= w.right + e
                            }),
                            "{} unidad {index}: ({x}, {y}, {z}) fuera del ancho",
                            v.id
                        );
                    }
                }
            }
        }
    }

    /// Solo una unidad cuya ficha de forma declara su lanza tiene el tramo
    /// delante de su frente (`drawbar_room`), hasta su enganche: los
    /// remolques del P/T, del P/B y del MH/B de AASHTO y el del tren de
    /// carretera de la 3.1-IC. La segunda unidad de un bus articulado, con
    /// su enganche también delante de su frente, no lo tiene, ni un
    /// semirremolque cuya ficha pesada no declara lanza, aunque su enganche
    /// quede delante de su frente.
    #[test]
    fn only_a_drawbar_declared_in_the_sheet_has_room_ahead_of_its_unit() {
        let library = builtin();
        let towed = |id: &str| {
            let v = library.iter().find(|v| v.id == id).unwrap();
            (v.units[1].front_overhang, drawbar_room(v, 1))
        };
        for id in [
            "aashto-p-t",
            "aashto-p-b",
            "aashto-mh-b",
            "es31ic-tren-de-carretera",
        ] {
            let (overhang, room) = towed(id);
            assert_eq!(room.map(|(reach, _)| reach), Some(-overhang), "{id}");
        }
        for id in ["redevu-bus-articulado-clase-c", "es31ic-autobus-articulado"] {
            let (overhang, room) = towed(id);
            assert!(overhang < 0.0 && room.is_none(), "{id}");
        }
        let mut semi = library
            .iter()
            .find(|v| v.id == "aashto-wb-20d")
            .unwrap()
            .clone();
        semi.units[1].front_overhang = -1.0;
        assert!(drawbar_room(&semi, 1).is_none());
    }

    /// La lanza del tren de carretera de la 3.1-IC, sin gato, va recta del
    /// enganche a su codo, bajo los largueros del camión: nada en ese tramo
    /// pasa de la palanca del acoplador, 0,06 m sobre sus perfiles. Desde el
    /// codo sube hasta su fin, donde su travesaño toca por debajo los
    /// largueros del remolque (a menos de 1 mm).
    #[test]
    fn the_road_train_drawbar_runs_straight_to_its_knee_and_then_rises() {
        let v = builtin()
            .into_iter()
            .find(|v| v.id == "es31ic-tren-de-carretera")
            .unwrap();
        let heavy = spec::for_vehicle(v.catalogue_id())
            .and_then(|s| s.heavy.as_ref())
            .unwrap();
        let (end, z, knee, rise, jack) = heavy
            .parts
            .iter()
            .find_map(|p| match p {
                pesado::Part::Lanza {
                    unit: 1,
                    x,
                    z,
                    knee,
                    rise,
                    jack,
                    ..
                } => Some((*x, *z, *knee, *rise, *jack)),
                _ => None,
            })
            .unwrap();
        assert!(!jack && knee > 0.0 && rise > 0.0);
        let rails = heavy
            .parts
            .iter()
            .find_map(|p| match p {
                pesado::Part::Bastidor { unit: 1, z, .. } => Some(z[0]),
                _ => None,
            })
            .unwrap();
        let unit = &v.units[1];
        let (l, h) = (unit.length, unit.height.as_ref().unwrap().metres);
        let gap = (rails - (z[1] + rise)) * h;
        assert!((0.0..0.001).contains(&gap), "{gap}");
        let front = unit.rear_axle.position;
        let hitch = front - unit.front_overhang;
        let bend = hitch - knee;
        let model = VehicleModel::new(&v).unwrap();
        let points: Vec<[f64; 3]> = model.units[1]
            .iter()
            .flat_map(|m| m.vertices.iter().copied())
            .collect();
        let e = 1e-6;
        for &[x, y, zv] in points.iter().filter(|p| p[0] > front + e) {
            assert!(zv >= z[0] * h - e, "({x}, {y}, {zv}) bajo la lanza");
            if x >= bend - e {
                assert!(zv <= z[1] * h + 0.06 + e, "({x}, {y}, {zv}) sobre la lanza");
            }
        }
        let has = |x: f64, zv: f64| {
            points
                .iter()
                .any(|p| (p[0] - x).abs() < e && (p[2] - zv).abs() < e)
        };
        assert!(has(bend, z[1] * h), "el codo");
        assert!(has(front - end * l, (z[1] + rise) * h), "el fin");
    }

    /// Ninguna parte del modelo de una unidad con planta de rectángulos
    /// (`Unit::body`) sale de ella: ni sus vértices ni el interior de sus
    /// caras, muestreado en cada una (una cara que cruza un escalón de la
    /// planta saldría de ella aunque sus vértices no salgan). Solo las ruedas
    /// salen del ancho, dentro del rectángulo de su neumático en planta, y la
    /// lanza de un remolque, del frente (`drawbar_room`).
    #[test]
    fn no_face_leaves_its_body_plan() {
        let planned: Vec<Vehicle> = catalogue_and_custom()
            .into_iter()
            .filter(|v| v.units.iter().any(|u| !u.body.is_empty()))
            .collect();
        assert!(planned.len() >= 3);
        for v in planned {
            let model = VehicleModel::new(&v).unwrap();
            let plan = PlanView::new(&v);
            for (index, (unit, meshes)) in v.units.iter().zip(&model.units).enumerate() {
                let front = unit.rear_axle.position;
                let room = drawbar_room(&v, index);
                let tyres: Vec<Wheel> = plan
                    .unit_paths(index)
                    .iter()
                    .filter(|p| p.role == Role::Tyre)
                    .filter_map(Wheel::of)
                    .collect();
                let e = 1e-8;
                let mut worst = (0.0, [0.0; 3]);
                for mesh in meshes {
                    for face in &mesh.faces {
                        let ids = face.indices();
                        let corner = |k: usize| mesh.vertices[ids[k]];
                        for k in 1..ids.len() - 1 {
                            let [a, b, c] = [corner(0), corner(k), corner(k + 1)];
                            const N: usize = 8;
                            for i in 0..=N {
                                for j in 0..=N - i {
                                    let (u, w) = (i as f64 / N as f64, j as f64 / N as f64);
                                    let p: Point3 = std::array::from_fn(|d| {
                                        a[d] + u * (b[d] - a[d]) + w * (c[d] - a[d])
                                    });
                                    let local = front - p[0];
                                    let width = [local - e, local, local + e]
                                        .into_iter()
                                        .map(|x| unit.width_at(x))
                                        .fold(0.0, f64::max);
                                    let out = p[1].abs() - width / 2.0;
                                    let tyre = tyres.iter().any(|t| {
                                        (local - t.x).abs() <= t.radius + e
                                            && p[1] >= t.left - e
                                            && p[1] <= t.right + e
                                    });
                                    let drawbar = room.is_some_and(|(reach, half)| {
                                        (-reach - e..=e).contains(&local) && p[1].abs() <= half + e
                                    });
                                    if out > worst.0 && !tyre && !drawbar {
                                        worst = (out, p);
                                    }
                                }
                            }
                        }
                    }
                }
                assert!(
                    worst.0 <= e,
                    "{} unidad {index}: {:?} queda {} m fuera de su planta",
                    v.id,
                    worst.1,
                    worst.0
                );
            }
        }
    }

    /// El modelo del reach stacker sigue su planta en T (`Unit::body`): el
    /// contenedor es el rectángulo más ancho del frente, de su fondo y su
    /// ancho, en cualquier orden que vengan. Con otro fondo, el modelo lo
    /// sigue; sin planta en T (una trayectoria de antes), el de siempre, el
    /// contenedor ISO de 2,438 m a todo el ancho.
    #[test]
    fn the_reach_stacker_model_follows_its_body_plan() {
        let kalmar = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        let blue = spec::for_vehicle(&kalmar.id)
            .and_then(|s| s.colors.livery)
            .unwrap();
        let mut deeper = kalmar.clone();
        deeper.units[0].body[0].to = 2.6;
        deeper.units[0].body[1].from = 2.6;
        assert_eq!(deeper.validate(), Ok(()));
        let mut shuffled = kalmar.clone();
        shuffled.units[0].body.reverse();
        let mut before = kalmar.clone();
        before.units[0].body.clear();
        for (v, depth) in [
            (&kalmar, 2.438),
            (&deeper, 2.6),
            (&shuffled, 2.438),
            (&before, 2.438),
        ] {
            let model = VehicleModel::new(v).unwrap();
            let front = v.units[0].rear_axle.position;
            let container: Vec<Point3> = model.units[0]
                .iter()
                .filter(|m| m.rgb == blue)
                .flat_map(|m| m.vertices.iter().copied())
                .collect();
            assert!(!container.is_empty());
            let (near, far, side) = container.iter().fold(
                (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64),
                |(a, b, c), p| (a.min(front - p[0]), b.max(front - p[0]), c.max(p[1].abs())),
            );
            assert!(
                near.abs() < 1e-9 && (far - depth).abs() < 1e-9 && (side - 6.096).abs() < 1e-9,
                "{depth}: {near} {far} {side}"
            );
        }
    }

    /// Una postura no pasa de su presupuesto de vértices ni de 14 mallas, o de
    /// 7 por unidad si son más (en la biblioteca, de 6 a 34: de 5 a 33 posturas
    /// en las 200 mallas de una trayectoria), y ninguna cara repite un vértice.
    #[test]
    fn every_pose_keeps_a_bounded_mesh() {
        for v in catalogue_and_custom() {
            let model = VehicleModel::new(&v).unwrap();
            let meshes = VehicleModel::aligned(&v).unwrap();
            let vertices: usize = meshes.iter().map(|m| m.vertices.len()).sum();
            // Hasta 8 000 por unidad (13 500 en un bus; el más cargado, el de
            // Armenia, unos 13 100): un automóvil con ficha de
            // forma lleva sus vidrios hundidos, costuras y pliegues (vértices
            // separados). Una unidad pesada con ficha, hasta 16 000 (`budget`).
            let (budget, _) = budget(&v);
            assert!(vertices <= budget, "{} {vertices}", v.id);
            let max_meshes = 14.max(7 * v.units.len());
            assert!(
                (6..=max_meshes).contains(&model.meshes_per_pose()),
                "{} {}",
                v.id,
                model.meshes_per_pose()
            );
            for mesh in &meshes {
                for face in &mesh.faces {
                    let ids = face.indices();
                    assert!(ids.iter().all(|&i| i < mesh.vertices.len()));
                    let mut unique = ids.to_vec();
                    unique.sort_unstable();
                    unique.dedup();
                    assert_eq!(unique.len(), ids.len(), "{}: vértice repetido", v.id);
                }
            }
        }
    }

    /// Los buses urbanos de la Red: techo y equipos rojos hasta la altura
    /// total, faldón blanco, banda de ventanas negra a ambos lados y
    /// parabrisas negro. Los demás buses no llevan el rojo. Un bus con ficha
    /// de forma toma de ella el rojo, el blanco (`livery`) y el vidrio gris
    /// oscuro; su banda de ventanas, de vidrios con pilares, va de la
    /// cintura (bajo 0,42 de la altura) a lo alto de las ventanas (sobre
    /// 0,82), y el contorno oscuro de su parabrisas llega al frente.
    #[test]
    fn urban_buses_wear_the_red_livery() {
        let mut red = 0;
        for v in builtin() {
            let model = VehicleModel::new(&v).unwrap();
            for (index, (unit, meshes)) in v.units.iter().zip(&model.units).enumerate() {
                let h = unit.height.as_ref().unwrap().metres;
                let colour = |rgb| meshes.iter().find(|m| m.rgb == rgb);
                if !bodies::RED_BUSES.contains(&v.id.as_str()) {
                    assert!(colour(bodies::RED).is_none(), "{}", v.id);
                    continue;
                }
                assert_eq!(Body::of(&v, index), Body::Bus, "{}", v.id);
                let middle = unit.rear_axle.position - unit.length * 0.5;
                if let Some(s) = spec::for_unit(v.catalogue_id(), index) {
                    let c = &s.colors;
                    let livery = c.livery.expect("blanco de la librea");
                    let paint = colour(c.paint).expect("rojo");
                    let white = colour(livery).expect("blanco");
                    let glass = colour(c.glass).expect("vidrio");
                    let trim = colour(c.trim).expect("contorno");
                    assert_eq!(meshes[0].rgb, c.paint, "{}", v.id);
                    assert!(c.paint[0] > c.paint[1] + 80 && c.paint[0] > c.paint[2] + 80);
                    assert!(livery.iter().all(|&k| k > 220), "{}", v.id);
                    assert!(c.glass.iter().all(|&k| k < 130), "{}", v.id);
                    assert!(paint.vertices.iter().any(|p| p[2] >= h - 1e-9), "{}", v.id);
                    assert!(white.vertices.iter().all(|p| p[2] <= 0.36 * h), "{}", v.id);
                    assert!(colour(GLASS).is_none(), "{}: vidrios oscuros", v.id);
                    for side in [1.0, -1.0] {
                        let zs: Vec<(f64, f64)> = glass
                            .faces
                            .iter()
                            .filter_map(|face| {
                                let points: Vec<Point3> =
                                    face.indices().iter().map(|&i| glass.vertices[i]).collect();
                                let (x0, x1, z0, z1) = points.iter().fold(
                                    (
                                        f64::INFINITY,
                                        f64::NEG_INFINITY,
                                        f64::INFINITY,
                                        f64::NEG_INFINITY,
                                    ),
                                    |r, p| {
                                        (r.0.min(p[0]), r.1.max(p[0]), r.2.min(p[2]), r.3.max(p[2]))
                                    },
                                );
                                (points.iter().all(|p| p[1] * side > unit.width * 0.45)
                                    && x0 <= middle + 0.3
                                    && x1 >= middle - 0.3)
                                    .then_some((z0, z1))
                            })
                            .collect();
                        assert!(zs.iter().any(|z| z.0 <= 0.42 * h), "{} {side}", v.id);
                        assert!(zs.iter().any(|z| z.1 >= 0.82 * h), "{} {side}", v.id);
                    }
                    if index == 0 {
                        let front = unit.rear_axle.position;
                        assert!(
                            trim.vertices
                                .iter()
                                .any(|p| (p[0] - front).abs() < 1e-9 && p[2] > 0.75 * h),
                            "{}",
                            v.id
                        );
                    }
                    red += 1;
                    continue;
                }
                let paint = colour(bodies::RED).expect("rojo");
                let white = colour(WHITE).expect("blanco");
                let black = colour(BLACK).expect("negro");
                assert_eq!(meshes[0].rgb, bodies::RED, "{}", v.id);
                assert!(paint.vertices.iter().any(|p| p[2] >= h - 1e-9), "{}", v.id);
                assert!(white.vertices.iter().all(|p| p[2] <= 0.36 * h), "{}", v.id);
                assert!(colour(GLASS).is_none(), "{}: vidrios negros", v.id);
                // Banda negra en el medio de cada lado, de la base a lo alto
                // de las ventanas.
                for side in [1.0, -1.0] {
                    assert!(
                        black.faces.iter().any(|face| {
                            let points: Vec<Point3> =
                                face.indices().iter().map(|&i| black.vertices[i]).collect();
                            let range = |a: usize| {
                                points
                                    .iter()
                                    .fold((f64::INFINITY, f64::NEG_INFINITY), |r, p| {
                                        (r.0.min(p[a]), r.1.max(p[a]))
                                    })
                            };
                            let ((x0, x1), (z0, z1)) = (range(0), range(2));
                            points.iter().all(|p| p[1] * side > unit.width * 0.45)
                                && x0 <= middle
                                && x1 >= middle
                                && z0 <= 0.36 * h
                                && z1 >= 0.78 * h
                        }),
                        "{} {side}",
                        v.id
                    );
                }
                if index == 0 {
                    let front = unit.rear_axle.position;
                    assert!(
                        black
                            .vertices
                            .iter()
                            .any(|p| (p[0] - front).abs() < 1e-9 && p[2] > 0.75 * h),
                        "{}",
                        v.id
                    );
                }
                red += 1;
            }
        }
        assert_eq!(red, 7);
    }

    /// Automóviles, SUV, pickups y furgones: un parabrisas inclinado bajo el
    /// techo, más angosto que la carrocería y dentro de los vidrios laterales
    /// (la cabina se angosta hacia arriba).
    #[test]
    fn cars_and_vans_have_a_raked_windshield_narrower_than_the_body() {
        let mut checked = 0;
        for v in catalogue_and_custom() {
            if !matches!(
                Body::of(&v, 0),
                Body::Car | Body::Suv | Body::Pickup | Body::Van
            ) {
                continue;
            }
            let model = VehicleModel::new(&v).unwrap();
            let unit = &v.units[0];
            let h = unit.height.as_ref().unwrap().metres;
            let glass = model.units[0]
                .iter()
                .find(|m| m.rgb == glass_of(&v))
                .expect("vidrio");
            let (mut half_width, mut faces, mut low, mut high) =
                (0.0_f64, 0, f64::INFINITY, f64::NEG_INFINITY);
            let mut side = 0.0_f64;
            for face in &glass.faces {
                let n = normal(glass, face);
                let length = dot(n, n).sqrt();
                let points = face.indices().iter().map(|&i| glass.vertices[i]);
                if n[0] > 0.3 * length && n[2] > 0.3 * length && n[1].abs() < 0.35 * length {
                    faces += 1;
                    for p in points {
                        half_width = half_width.max(p[1].abs());
                        low = low.min(p[2]);
                        high = high.max(p[2]);
                    }
                } else if n[1].abs() > 0.7 * length {
                    side = side.max(points.map(|p| p[1].abs()).fold(0.0, f64::max));
                }
            }
            assert!(faces > 0, "{}", v.id);
            // Un todoterreno de vidrios verticales (Land Cruiser) lleva el
            // parabrisas casi tan ancho como la carrocería: hasta el 92 %.
            assert!(
                half_width < 0.92 * unit.width / 2.0,
                "{} {half_width}",
                v.id
            );
            assert!(half_width < side, "{} {half_width} {side}", v.id);
            assert!(low > 0.4 * h && high <= h + 1e-9, "{} {low} {high}", v.id);
            checked += 1;
        }
        assert!(checked >= 20, "{checked}");
    }

    /// Altura más alta del modelo de la unidad delantera entre `from` y `to`
    /// (fracciones del largo, desde el frente).
    fn top_between(v: &Vehicle, from: f64, to: f64) -> f64 {
        let unit = &v.units[0];
        let model = VehicleModel::new(v).unwrap();
        model.units[0]
            .iter()
            .flat_map(|m| &m.vertices)
            .filter(|p| {
                let x = (unit.rear_axle.position - p[0]) / unit.length;
                (from..=to).contains(&x)
            })
            .map(|p| p[2])
            .fold(0.0, f64::max)
    }

    /// Cada automóvil lleva su carrocería: los hatchbacks, el liftback, el
    /// crossover, el familiar y los SUV no tienen el escalón del maletero
    /// (cerca de la cola el techo sigue alto); los sedanes sí.
    #[test]
    fn only_sedans_have_a_trunk_step() {
        let mut checked = 0;
        for v in builtin() {
            let body = Body::of(&v, 0);
            if !matches!(body, Body::Car | Body::Suv) {
                continue;
            }
            let h = v.units[0].height.as_ref().unwrap().metres;
            let tail = top_between(&v, 0.90, 0.95) / h;
            match bodies::Style::of(&v.id, body) {
                // Un sedán actual lleva la tapa del maletero alta (el de
                // 4,68 m sigue al Corolla sedán: 0,75 del alto).
                bodies::Style::Sedan => assert!(tail < 0.76, "{} {tail}", v.id),
                bodies::Style::Coupe => {}
                _ => assert!(tail > 0.69, "{} {tail}", v.id),
            }
            checked += 1;
        }
        assert_eq!(checked, 59);
    }

    /// Puertas de cada automóvil: el GT86, la F-150 de cabina simple y los
    /// automóviles del P/T y del P/B de AASHTO, que tienen su forma, tienen
    /// dos; la Hilux de doble cabina y los demás, cuatro. Con ficha de forma
    /// las declara la ficha (sus vidrios laterales pueden ser una sola pieza
    /// con los pilares pintados encima); sin ficha se cuentan las ventanas
    /// largas (de 45 cm o más) del lado izquierdo, una por puerta.
    #[test]
    fn coupes_and_single_cabs_have_two_doors() {
        let mut two = Vec::new();
        for v in builtin() {
            let body = Body::of(&v, 0);
            if !matches!(body, Body::Car | Body::Suv | Body::Pickup) {
                continue;
            }
            let style = bodies::Style::of(&v.id, body);
            let doors = match spec::for_vehicle(v.catalogue_id()) {
                Some(spec) => spec.doors,
                None => {
                    let model = VehicleModel::new(&v).unwrap();
                    let glass = model.units[0]
                        .iter()
                        .find(|m| m.rgb == glass_of(&v))
                        .unwrap();
                    let mut spans: Vec<(f64, f64)> = glass
                        .faces
                        .iter()
                        .filter(|face| {
                            let n = normal(glass, face);
                            n[1] > 0.7 * dot(n, n).sqrt()
                        })
                        .map(|face| {
                            face.indices().iter().fold(
                                (f64::INFINITY, f64::NEG_INFINITY),
                                |r, &i| {
                                    (r.0.min(glass.vertices[i][0]), r.1.max(glass.vertices[i][0]))
                                },
                            )
                        })
                        .collect();
                    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut windows: Vec<(f64, f64)> = Vec::new();
                    for (a, b) in spans {
                        match windows.last_mut() {
                            Some(last) if a <= last.1 + 0.02 => last.1 = last.1.max(b),
                            _ => windows.push((a, b)),
                        }
                    }
                    // El familiar y los SUV suman un vidrio fijo largo tras
                    // la puerta trasera.
                    let quarter =
                        usize::from(matches!(style, bodies::Style::Wagon | bodies::Style::Suv));
                    let long = windows.iter().filter(|w| w.1 - w.0 >= 0.45).count();
                    (long - quarter) * 2
                }
            };
            assert_eq!(doors, style.doors(), "{}", v.id);
            if doors == 2 {
                two.push(v.id.clone());
            }
        }
        assert_eq!(
            two,
            [
                "aashto-p-t",
                "aashto-p-b",
                "ficha-automovil-toyota-gt86-2017",
                "ficha-pickup-ford-f150-xl-2024"
            ]
        );
    }

    /// Al invertir una cara, cada arista oculta sigue oculta (la que unía
    /// los mismos dos vértices), y cada costura sigue siéndolo.
    #[test]
    fn reversing_a_face_keeps_each_edge_flag_on_its_vertices() {
        let mut face = Face::quad([10, 11, 12, 13]);
        face.set_edge(0, false);
        face.set_edge(2, false);
        face.seam = 0b0010;
        let edges = |f: &Face| -> Vec<(usize, usize, bool, bool)> {
            let ids = f.indices();
            (0..ids.len())
                .map(|k| {
                    let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
                    (a.min(b), a.max(b), f.edge_visible(k), f.seam_between(a, b))
                })
                .collect()
        };
        let mut before = edges(&face);
        face.reverse();
        let mut after = edges(&face);
        before.sort_unstable();
        after.sort_unstable();
        assert_eq!(before, after);
        let mut triangle = Face::triangle([1, 2, 3]);
        triangle.set_edge(1, false);
        let mut before = edges(&triangle);
        triangle.reverse();
        let mut after = edges(&triangle);
        before.sort_unstable();
        after.sort_unstable();
        assert_eq!(before, after);
    }

    /// `finish` oculta las aristas interiores de una superficie suave, separa
    /// los vértices en un pliegue (un cubo: sus aristas quedan visibles) y
    /// respeta una arista que la cara ya ocultaba.
    #[test]
    fn finish_hides_smooth_interior_edges_and_keeps_creases_and_outlines() {
        // Una tira curva de 8 cuadriláteros: interior suave.
        let mut strip = Mesh {
            rgb: [1, 2, 3],
            vertices: Vec::new(),
            faces: Vec::new(),
        };
        for k in 0..=8 {
            let a = f64::from(k) * 0.1;
            strip.vertices.push([a.cos(), a.sin(), 0.0]);
            strip.vertices.push([a.cos(), a.sin(), 1.0]);
        }
        for k in 0..8 {
            let i = 2 * k;
            strip.faces.push(Face::quad([i, i + 2, i + 3, i + 1]));
        }
        finish(&mut strip);
        assert_eq!(
            strip.vertices.len(),
            18,
            "una superficie suave no se separa"
        );
        let visible: usize = strip
            .faces
            .iter()
            .map(|f| (0..4).filter(|&k| f.edge_visible(k)).count())
            .sum();
        // El contorno: 8 + 8 aristas largas y las dos de los extremos.
        assert_eq!(visible, 18);
        // Un cubo: cada vértice queda en tres (uno por cara) y se ven sus 24
        // aristas (cada una desde sus dos caras).
        let mut b = Builder::default();
        b.cuboid([9, 9, 9], [0.0, 1.0], [0.0, 1.0], [0.0, 1.0]);
        let mut cube = b.meshes.pop().unwrap();
        finish(&mut cube);
        let visible: usize = cube
            .faces
            .iter()
            .map(|f| {
                (0..f.indices().len())
                    .filter(|&k| f.edge_visible(k))
                    .count()
            })
            .sum();
        assert!(cube.vertices.len() >= 24, "{}", cube.vertices.len());
        assert!(visible >= 24, "{visible}");
    }

    /// Una costura se ve entera aunque pase entre dos caras casi en un plano
    /// (un surco de 3 mm entre caras de 0,4 m, a 0,86 grados), que OCS
    /// dibujaría sin ella: `finish` separa sus dos lados. Una línea de estilo
    /// queda dentro de la superficie y ahí se pierde.
    #[test]
    fn a_seam_between_almost_flat_faces_separates_them() {
        for (edge, vertices) in [(Edge::Plain, 6), (Edge::Line, 6), (Edge::Seam, 8)] {
            let mut b = Builder::default();
            for (x, k) in [([0.0, 0.4], 1), ([0.4, 0.8], 3)] {
                let y = x.map(|x| if x == 0.4 { -0.003 } else { 0.0 });
                let points = [
                    [x[0], y[0], 0.0],
                    [x[1], y[1], 0.0],
                    [x[1], y[1], 1.0],
                    [x[0], y[0], 1.0],
                ];
                let mut edges = [Edge::Plain; 4];
                edges[k] = edge;
                b.polygon_with_edges([9, 9, 9], &points, &edges, 0);
            }
            let mut mesh = b.meshes.pop().unwrap();
            assert_eq!(mesh.vertices.len(), 6);
            finish(&mut mesh);
            assert_eq!(mesh.vertices.len(), vertices, "{edge:?}");
        }
    }

    /// Cuánto (m) de la recta en la que cae `on` dibuja OCS: las aristas visibles,
    /// menos la que comparten dos caras a menos de `FLAT_DEGREES`.
    fn drawn(mesh: &Mesh, on: impl Fn(&Point3) -> bool) -> f64 {
        let cos_flat = FLAT_DEGREES.to_radians().cos();
        let mut sides: HashMap<(usize, usize), Vec<(usize, bool)>> = HashMap::default();
        for (f, face) in mesh.faces.iter().enumerate() {
            let ids = face.indices();
            for k in 0..ids.len() {
                let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
                let side = (f, face.edge_visible(k));
                sides.entry((a.min(b), a.max(b))).or_default().push(side);
            }
        }
        // Donde la malla está separada, la misma arista viene dos veces.
        let mut spans: HashMap<_, f64> = HashMap::default();
        for ((a, b), side) in sides {
            let [p, q] = [a, b].map(|v| mesh.vertices[v]);
            let normal = |f: usize| face_normal(&mesh.faces[f], &mesh.vertices);
            let smooth = match side[..] {
                [(f, _), (g, _)] => dot(normal(f), normal(g)) >= cos_flat,
                _ => false,
            };
            if side.iter().any(|s| s.1) && !smooth && on(&p) && on(&q) {
                let (i, j) = (geom::key(p), geom::key(q));
                let length = dot(sub(q, p), sub(q, p)).sqrt();
                spans.insert((i.min(j), i.max(j)), length);
            }
        }
        spans.into_values().sum()
    }

    /// Una línea entre dos chapas que doblan 3 grados se ve entera aunque en un
    /// tramo corto no doblen nada, siga después, a la vista o como costura, o
    /// termine ahí la chapa. Se pierde un tramo más largo que `LINE_GAP`, uno en
    /// que la línea termina en medio de la chapa y uno que solo toca otras líneas
    /// de través, como la del chaflán de una cama baja.
    #[test]
    fn a_line_that_goes_on_is_not_cut_short() {
        // Cuánto se dibuja (mm). Cada tramo: hasta dónde llega, cuánto doblan ahí
        // las chapas y la clase de su línea; `posts`, la de los lados.
        let line = |start: f64, runs: &[(f64, f64, Edge)], posts: Edge| -> f64 {
            let mut b = Builder::default();
            let mut from = (0.0, start);
            for &(x, y, class) in runs {
                let foot = [[from.0, 0.0, 1.0], [x, 0.0, 1.0]];
                let low = [[from.0, 0.0, 0.0], [x, 0.0, 0.0], foot[1], foot[0]];
                let high = [foot[0], foot[1], [x, y, 2.0], [from.0, from.1, 2.0]];
                for (points, k) in [(low, 2), (high, 0)] {
                    let mut edges = [posts; 4];
                    edges[k] = class;
                    b.polygon_with_edges([9, 9, 9], &points, &edges, 0);
                }
                from = (x, y);
            }
            let mut mesh = b.meshes.pop().unwrap();
            finish(&mut mesh);
            (drawn(&mesh, |p| p[1] == 0.0 && p[2] == 1.0) * 1e3).round()
        };
        use Edge::{Line, Plain, Seam};
        let bend = 0.1;
        let (seen, short, long) = ((0.5, 0.0, Line), (0.6, 0.0, Line), (0.7, 0.0, Line));
        assert_eq!(line(bend, &[seen, short, (1.1, bend, Line)], Plain), 1100.0);
        assert_eq!(line(0.0, &[(0.5, 0.0, Seam), short], Plain), 600.0);
        assert_eq!(line(bend, &[seen, short], Plain), 600.0);
        assert_eq!(line(bend, &[seen, long, (1.2, bend, Line)], Plain), 1000.0);
        assert_eq!(line(bend, &[seen, short, (0.7, 0.0, Plain)], Plain), 500.0);
        assert_eq!(line(0.0, &[(0.1, 0.0, Line)], Line), 0.0);
    }

    /// El canto de un montante de 6 cm entre dos vidrios hundidos dobla 50,03
    /// grados, apenas un pliegue: se dibuja de punta a punta. El de junto a una
    /// puerta, que tiene vidrio a un lado solo sobre el dintel, no se dibuja en
    /// ninguno de sus tramos: sería media raya, que termina en el aire. Sí se
    /// dibuja si termina en la línea del dintel o si bajo él sigue un pliegue
    /// franco.
    #[test]
    fn a_faint_crease_that_fades_is_not_drawn() {
        // Cuánto se dibuja del canto (m), de 3 m de alto. `door`: lo que se hunde
        // el borde del vidrio de la puerta, por metro de alto; `lintel`, la clase
        // de la arista del dintel, a 1 m.
        let crease = |door: [f64; 4], lintel: Edge| -> f64 {
            let mut b = Builder::default();
            for k in 0..3 {
                let (low, high) = (k as f64, k as f64 + 1.0);
                let ridge = [[0.03, 0.0, low], [0.03, 0.0, high]];
                let left = [[0.0, 0.014, low], ridge[0], ridge[1], [0.0, 0.014, high]];
                let right = [
                    ridge[0],
                    [0.06, door[k], low],
                    [0.06, door[k + 1], high],
                    ridge[1],
                ];
                let mut edges = [Edge::Plain; 4];
                match k {
                    0 => edges[2] = lintel,
                    1 => edges[0] = lintel,
                    _ => {}
                }
                for side in [left, right] {
                    b.polygon_with_edges([9, 9, 9], &side, &edges, 0);
                }
            }
            let mut mesh = b.meshes.pop().unwrap();
            finish(&mut mesh);
            drawn(&mesh, |p| p[0] == 0.03)
        };
        let glass = 0.014;
        assert_eq!(crease([glass; 4], Edge::Plain), 3.0);
        assert_eq!(crease([0.0, glass, glass, glass], Edge::Plain), 0.0);
        assert_eq!(crease([0.0, glass, glass, glass], Edge::Line), 2.0);
        assert_eq!(crease([0.05, 0.05, glass, glass], Edge::Plain), 3.0);
    }

    /// Un vehículo guardado conserva el id de la biblioteca con las medidas que
    /// tenía: su ficha de forma puede pedir un casco que cae fuera de su planta,
    /// detrás de un contorno o delante de él. El modelo se arma sin ese casco.
    #[test]
    fn a_saved_vehicle_of_other_sizes_still_gets_its_model() {
        for (id, scale) in [("se-vgu-bomberos-escala", 1.4), ("dg2018-t3s2s2", 0.7)] {
            let mut v = builtin().into_iter().find(|v| v.id == id).unwrap();
            for u in &mut v.units {
                let mut along = vec![&mut u.length, &mut u.front_overhang];
                along.extend([&mut u.rear_overhang, &mut u.rear_axle.position]);
                along.extend(u.steer_axle.as_mut().map(|a| &mut a.position));
                along.extend(&mut u.hitch_from_rear_axle);
                along.extend(&mut u.towed_from_hitch);
                along.extend(u.body.iter_mut().flat_map(|p| [&mut p.from, &mut p.to]));
                for metres in along {
                    *metres *= scale;
                }
            }
            v.validate().expect("un vehículo válido");
            let model = VehicleModel::new(&v).unwrap();
            assert!(model.units.iter().all(|meshes| !meshes.is_empty()), "{id}");
        }
    }

    /// Un polígono con un punto hundido 3 mm a media altura de un lado (el de
    /// la celda vecina, en el surco de una costura) no deja una cara de canto
    /// entre los tres puntos de ese lado, cuyo contorno se vería.
    #[test]
    fn no_face_of_a_polygon_stands_on_edge() {
        let points = [
            [0.0, 0.0, 0.0],
            [0.2, 0.0, 0.0],
            [0.2, 0.0, 0.5],
            [0.0, 0.0, 0.5],
            [0.0, 0.003, 0.2],
        ];
        let mut b = Builder::default();
        b.polygon([9, 9, 9], &points, 0);
        let mut mesh = b.meshes.pop().unwrap();
        for face in &mesh.faces {
            let normal = face_normal(face, &mesh.vertices);
            assert!(normal[1].abs() > 0.99, "{face:?} {normal:?}");
        }
        finish(&mut mesh);
        assert_eq!(mesh.vertices.len(), 5);
    }

    /// Toda costura de un modelo se dibuja: ninguna queda en la arista que
    /// comparten dos caras a menos de `FLAT_DEGREES`, que OCS omite (salvo un
    /// resto de menos de un milímetro, que no se ve).
    #[test]
    fn every_seam_of_every_model_is_drawn() {
        let cos_flat = FLAT_DEGREES.to_radians().cos();
        let mut seams = 0;
        for v in builtin() {
            for mesh in VehicleModel::aligned(&v).unwrap() {
                let mut sides: HashMap<(usize, usize), Vec<(usize, bool)>> = HashMap::default();
                for (f, face) in mesh.faces.iter().enumerate() {
                    let ids = face.indices();
                    for k in 0..ids.len() {
                        let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
                        let side = (f, face.seam & (1 << k) != 0);
                        sides.entry((a.min(b), a.max(b))).or_default().push(side);
                    }
                }
                for ((a, b), side) in sides {
                    if side.iter().all(|s| !s.1) {
                        continue;
                    }
                    seams += 1;
                    let along = sub(mesh.vertices[b], mesh.vertices[a]);
                    if dot(along, along) < 1e-6 {
                        continue;
                    }
                    let &[(f, _), (g, _)] = side.as_slice() else {
                        continue;
                    };
                    let [m, n] = [f, g].map(|f| face_normal(&mesh.faces[f], &mesh.vertices));
                    assert!(
                        dot(m, n) < cos_flat,
                        "{}: de {:.3?} a {:.3?}",
                        v.id,
                        mesh.vertices[a],
                        mesh.vertices[b]
                    );
                }
            }
        }
        assert!(seams > 10_000, "{seams}");
    }

    /// Todo vidrio de un modelo con ficha toca lo que lo rodea. Va hundido en
    /// la carrocería, la cabina o la casa rodante, y donde su vecina no lo
    /// sigue queda una rendija por la que se ve el fondo: así quedaba el borde
    /// de una pieza a medias, justo sobre una línea de la malla.
    #[test]
    fn the_glass_of_every_model_touches_the_parts_around_it() {
        const REACH: f64 = 0.04;
        /// Lo más que un vidrio queda de lo que lo rodea: el de una máquina va
        /// puesto a 6 mm sobre su pared.
        const LAID: f64 = 0.0065;
        let to_edge = |p: Point3, a: Point3, b: Point3| {
            let (d, w) = (geom::sub(b, a), geom::sub(p, a));
            let t = (dot(w, d) / dot(d, d).max(1e-18)).clamp(0.0, 1.0);
            let off = geom::sub(w, geom::mul(d, t));
            dot(off, off).sqrt()
        };
        // La distancia a un triángulo: a su plano si el punto cae sobre él y,
        // si no, a su borde.
        let to_face = |p: Point3, t: &[Point3; 3]| {
            let n = cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            let over = (0..3).all(|k| {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                dot(cross(geom::sub(b, a), geom::sub(p, a)), n) >= 0.0
            });
            if over {
                dot(geom::sub(p, t[0]), n).abs() / dot(n, n).sqrt().max(1e-18)
            } else {
                (0..3)
                    .map(|k| to_edge(p, t[k], t[(k + 1) % 3]))
                    .fold(f64::INFINITY, f64::min)
            }
        };
        let mut glazed = 0;
        let mut slits = Vec::new();
        for v in builtin() {
            let Some(spec) = spec::for_vehicle(v.catalogue_id()) else {
                continue;
            };
            // Las balizas y claraboyas del techo van sobre él, no en un vano.
            let on_roof = |p: Point3| {
                let (x, y) = (
                    -p[0] / v.units[0].length,
                    p[1].abs() / v.units[0].width * 2.0,
                );
                spec.pods.iter().any(|pod| {
                    pod.color == Some(spec::Role::Glass)
                        && (pod.x[0] - 0.01..pod.x[1] + 0.01).contains(&x)
                        && y < pod.width + 0.01
                })
            };
            // Todas las caras y, por la posición de sus extremos, las aristas
            // de los vidrios (las de una sola cara son su borde).
            let mut edges = HashMap::default();
            let mut around: Vec<([Point3; 3], bool)> = Vec::new();
            for mesh in VehicleModel::aligned(&v).unwrap() {
                for face in &mesh.faces {
                    let p: Vec<Point3> = face.indices().iter().map(|&i| mesh.vertices[i]).collect();
                    let glass = mesh.rgb == spec.colors.glass;
                    around.extend((2..p.len()).map(|k| ([p[0], p[k - 1], p[k]], glass)));
                    if !glass {
                        continue;
                    }
                    for k in 0..p.len() {
                        let (a, b) = (p[k], p[(k + 1) % p.len()]);
                        let (i, j) = (geom::key(a), geom::key(b));
                        edges.entry((i.min(j), i.max(j))).or_insert((a, b, 0)).2 += 1;
                    }
                }
            }
            glazed += edges.len();
            for (a, b, _) in edges.into_values().filter(|e| e.2 % 2 == 1) {
                let length = to_edge(b, a, a);
                if length < 0.01 || on_roof(a) {
                    continue;
                }
                let beside: Vec<_> = around
                    .iter()
                    .filter(|(t, glass)| {
                        // Sin la cara del vidrio que lleva la arista.
                        !(*glass && t.contains(&a) && t.contains(&b))
                            && (0..3).all(|c| {
                                t.iter().any(|q| q[c] < a[c].max(b[c]) + REACH)
                                    && t.iter().any(|q| q[c] > a[c].min(b[c]) - REACH)
                            })
                    })
                    .collect();
                // La distancia de unos puntos de la arista a lo más cercano.
                let steps = (length / 0.02).ceil() as usize;
                let gap = (0..steps)
                    .map(|k| {
                        let t = (k as f64 + 0.5) / steps as f64;
                        let p: Point3 = std::array::from_fn(|c| geom::lerp(a[c], b[c], t));
                        beside
                            .iter()
                            .map(|(t, _)| to_face(p, t))
                            .fold(f64::INFINITY, f64::min)
                    })
                    .filter(|d| *d < REACH)
                    .fold(0.0, f64::max);
                if gap > LAID {
                    slits.push(format!(
                        "{}: {:.1} mm, de {a:.3?} a {b:.3?}",
                        v.id,
                        gap * 1e3
                    ));
                }
            }
        }
        assert!(glazed > 10_000, "{glazed}");
        assert!(
            slits.is_empty(),
            "{} rendijas:\n{}",
            slits.len(),
            slits.join("\n")
        );
    }

    /// Vista alámbrica limpia: cada malla muestra alguna arista (OCS dibuja
    /// todos los triángulos de una malla sin aristas visibles), las aristas
    /// visibles son pocas frente a todas y su número por postura queda
    /// acotado.
    #[test]
    fn every_mesh_shows_only_a_bounded_set_of_feature_edges() {
        for v in catalogue_and_custom() {
            let meshes = VehicleModel::aligned(&v).unwrap();
            let (mut visible, mut total) = (0usize, 0usize);
            for mesh in &meshes {
                let shown: usize = mesh
                    .faces
                    .iter()
                    .map(|f| {
                        (0..f.indices().len())
                            .filter(|&k| f.edge_visible(k))
                            .count()
                    })
                    .sum();
                assert!(
                    shown > 0,
                    "{}: malla {:?} sin aristas visibles",
                    v.id,
                    mesh.rgb
                );
                visible += shown;
                total += mesh.faces.iter().map(|f| f.indices().len()).sum::<usize>();
            }
            assert!(visible * 2 <= total, "{}: {visible} de {total}", v.id);
            assert!(visible <= budget(&v).1, "{}: {visible}", v.id);
        }
    }

    /// Un vehículo propio hecho de una máquina especial conserva su clase
    /// pero no su modelo, hecho a las medidas de la ficha: toma la carrocería
    /// genérica de su silueta, que sigue a sus medidas (aquí, la mitad de la
    /// altura).
    #[test]
    fn a_custom_vehicle_made_from_a_special_machine_takes_the_generic_body() {
        for base in [
            "ficha-minero-cat-777-05",
            "ficha-minero-cat-798-ac",
            "ficha-grua-tadano-gr-500exl",
        ] {
            let mut v = builtin().into_iter().find(|v| v.id == base).unwrap();
            assert!(matches!(Body::of(&v, 0), Body::Minero | Body::Grua));
            v.id = "propio-maquina".into();
            assert_eq!(Body::of(&v, 0), Body::Truck, "{base}");
            let unit = &mut v.units[0];
            let height = unit.height.as_mut().unwrap();
            height.metres *= 0.5;
            let top = height.metres;
            let model = VehicleModel::new(&v).unwrap();
            let high = model.units[0]
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|p| p[2])
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((high - top).abs() < 1e-8, "{base}: {high} {top}");
        }
    }

    /// El Corolla Hatchback sigue su ficha de forma: sus colores, el vidrio
    /// hundido bajo la superficie, las líneas de carrocería visibles y las
    /// superficies suaves con vértices compartidos (el sombreado de OCS
    /// promedia ahí las normales).
    #[test]
    fn the_corolla_hatchback_follows_its_shape_spec() {
        let id = "ficha-automovil-toyota-corolla-hatch-2023";
        let v = builtin().into_iter().find(|v| v.id == id).unwrap();
        let spec = spec::for_vehicle(id).expect("ficha de forma");
        assert!(spec
            .colors
            .paint_note
            .contains("color de catálogo del modelo"));
        let meshes = VehicleModel::aligned(&v).unwrap();
        let mesh = |rgb: [u8; 3]| meshes.iter().find(|m| m.rgb == rgb).expect("malla");
        let (paint, glass) = (mesh(spec.colors.paint), mesh(spec.colors.glass));
        assert_eq!(meshes[0].rgb, spec.colors.paint);
        for rgb in [
            spec.colors.trim,
            spec.colors.chrome,
            spec.colors.headlamp,
            spec.colors.taillamp,
        ] {
            mesh(rgb);
        }
        // Los vidrios quedan hundidos: solo tocan la pintura en la cintura (al
        // pie de los vidrios laterales, las caras que cierran el escalón); en
        // lo demás los separa su marco.
        let at = |m: &Mesh| -> std::collections::HashSet<[u64; 3]> {
            m.vertices.iter().map(|p| p.map(f64::to_bits)).collect()
        };
        let (painted, glazed) = (at(paint), at(glass));
        let (l, h) = (
            v.units[0].length,
            v.units[0].height.as_ref().unwrap().metres,
        );
        let front = meshes
            .iter()
            .flat_map(|m| &m.vertices)
            .map(|p| p[0])
            .fold(f64::NEG_INFINITY, f64::max);
        for key in painted.intersection(&glazed) {
            let p = key.map(f64::from_bits);
            let belt = h * curves::monotone(&spec.profile.belt, (front - p[0]) / l);
            assert!((p[2] - belt).abs() < 0.03, "{p:?} cintura {belt}");
        }
        // Superficies suaves: la pintura comparte sus vértices entre caras.
        let corners: usize = paint.faces.iter().map(|f| f.indices().len()).sum();
        assert!(
            paint.vertices.len() * 2 < corners,
            "{} {corners}",
            paint.vertices.len()
        );
    }

    /// La planta de la hormigonera pone su superestructura donde la pone su
    /// modelo 3D, del que sale su vista lateral: el contorno tras la cabina
    /// empieza en la cara delantera del estanque de agua, y el rectángulo de
    /// la tolva cubre el borde de goma de la tolva del modelo.
    #[test]
    fn the_mixer_plan_places_its_superstructure_where_the_3d_model_does() {
        let id = "ficha-camion-mixer-arocs-3236";
        let v = builtin().into_iter().find(|v| v.id == id).unwrap();
        let spec = spec::for_vehicle(id).expect("ficha de forma");
        let cargo = spec.heavy.as_ref().unwrap().colors.cargo;
        let unit = &v.units[0];
        let front = unit.rear_axle.position;
        let height = unit.height.as_ref().unwrap().metres;
        let model = VehicleModel::new(&v).unwrap();
        // Metros desde el frente de los vértices de color `rgb` sobre `z`.
        let from_front = |rgb: [u8; 3], z: f64| -> Vec<f64> {
            model.units[0]
                .iter()
                .filter(|m| m.rgb == rgb)
                .flat_map(|m| &m.vertices)
                .filter(|p| p[2] > z)
                .map(|p| front - p[0])
                .collect()
        };
        let low = |xs: &[f64]| xs.iter().copied().fold(f64::INFINITY, f64::min);
        let high = |xs: &[f64]| xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        // La superestructura, del color de la carga: del estanque de agua a
        // la canaleta. El borde de goma de la tolva es lo único tan alto.
        let superstructure = from_front(cargo, 0.0);
        let rim = from_front(spec.colors.trim, height - 0.07);
        assert!(!superstructure.is_empty() && !rim.is_empty());
        let paths = PlanView::new(&v).unit_paths(0).to_vec();
        let xs = |p: &PlanPath| -> Vec<f64> { p.points.iter().map(|q| q.0).collect() };
        let body = paths
            .iter()
            .find(|p| p.role == Role::Body && (high(&xs(p)) - unit.length).abs() < 1e-9)
            .expect("contorno de la planta hasta la cola");
        assert!(
            (low(&xs(body)) - low(&superstructure)).abs() < 0.01,
            "la planta empieza en {} m y el modelo en {} m",
            low(&xs(body)),
            low(&superstructure)
        );
        assert!(
            paths.iter().any(|p| p.role == Role::Detail
                && p.closed
                && (low(&xs(p)) - low(&rim)).abs() < 0.01
                && (high(&xs(p)) - high(&rim)).abs() < 0.01),
            "tolva del modelo de {} a {} m",
            low(&rim),
            high(&rim)
        );
    }
}
