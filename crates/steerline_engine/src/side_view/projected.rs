//! Vista lateral generada desde el modelo 3D (`VehicleModel`), la misma
//! malla que se ve en 3D: se proyecta sobre el plano del costado izquierdo
//! (el frente a la izquierda), se quedan las aristas que el 3D dibuja
//! (pliegues, bordes de color y líneas) y el contorno aparente de sus
//! superficies, se quitan las líneas ocultas y lo que queda se une en
//! polilíneas y arcos limpios. Las ruedas son círculos sobre sus ejes.

use std::{
    collections::HashMap,
    f64::consts::{PI, TAU},
};

use super::{Placed, Stroke};
use crate::{
    kinematics::UnitPose,
    model_3d::{Mesh, VehicleModel},
    plan_view::{PlanView, Role},
    Silhouette, Vehicle,
};

type Point = (f64, f64);

/// Un punto de la vista: `u` desde el frente hacia la cola, `v` desde el
/// suelo y `d` hacia el observador (el costado izquierdo del vehículo).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point3 {
    u: f64,
    v: f64,
    d: f64,
}

impl Point3 {
    fn flat(self) -> Point {
        (self.u, self.v)
    }
}

/// Lo que una pieza debe estar por delante de una línea para taparla (m).
const DEPTH: f64 = 1e-4;
/// Lo que un triángulo que tapa se agranda hacia fuera de su borde (m): una
/// línea de detrás que corre sobre el borde común de dos triángulos de
/// delante queda tapada; una de su mismo plano, no (`DEPTH`).
const GROW: f64 = 1e-6;
/// Un triángulo cuya altura menor es menos que esto (m) no se agranda.
const THIN: f64 = 1e-5;
/// Tramo visible más corto que se conserva (m).
const MIN_PIECE: f64 = 2e-4;
/// Dos puntos a menos de esto son el mismo (m).
const SNAP: f64 = 1e-6;
/// Dos caras que comparten una arista y difieren en menos de esto no la
/// muestran, como en OCS (grados).
const COPLANAR_DEGREES: f64 = 1.0;
/// Lo que se aparta del tramo el punto con que se mira si a un lado de él
/// hay vehículo (m).
const SIDE_PROBE: f64 = 1e-4;
/// Lo que un vértice puede apartarse del arco que lo reemplaza (m).
const ARC_TOLERANCE: f64 = 5e-5;
/// Lo que un vértice puede apartarse de la recta entre sus vecinos para
/// quitarlo (m).
const STRAIGHT_TOLERANCE: f64 = 2e-5;
/// Tramo más corto de una polilínea (m).
const MIN_SEGMENT: f64 = 1e-4;
/// Una polilínea suelta más corta que esto no se dibuja (m).
const MIN_STROKE: f64 = 0.01;
/// Lo que un arco puede apartarse de las líneas del modelo que reemplaza
/// (m): la flecha de cada una de sus cuerdas.
const ARC_SAGITTA: f64 = 2e-3;
/// Las cuerdas de un arco abarcan ángulos parejos, como las de una
/// circunferencia teselada: el mayor es a lo más esto por el menor.
const EVEN_STEPS: f64 = 1.25;
/// Lo que una polilínea puede doblar, a lo más, donde la cruza otra para
/// seguir por el mismo trazo (grados).
const THROUGH_DEGREES: f64 = 90.0;
/// Un hueco oculto más corto que esto no corta una línea (m): lo que tapa una
/// pieza delgada, como un rayo o un peldaño, no se ve a ninguna escala.
const GAP: f64 = 3e-3;
/// Dos tramos casi paralelos a menos de esto se dibujan como uno (m): a
/// cualquier escala de dibujo son la misma línea, como los dos bordes de un
/// rayo o los de una costura.
const NEAR: f64 = 6e-3;
/// Seno del ángulo bajo el cual dos tramos son casi paralelos.
const PARALLEL: f64 = 0.05;
/// Lo que se mueve, a lo más, el extremo cortado de un tramo para unirlo al
/// del tramo que lo cubre (m).
const JOIN: f64 = 5e-5;

/// La vista lateral generada: trazos, el contorno aparente (que repasa
/// tramos de los trazos) y su alto.
pub(super) struct Drawing {
    pub strokes: Vec<Stroke>,
    pub outline: Vec<Stroke>,
    pub height: f64,
}

/// La vista de `vehicle`, con sus unidades donde las pone `layout`, desde su
/// modelo 3D. `None` sin modelo (alguna unidad sin altura).
pub(super) fn draw(vehicle: &Vehicle, placed: &[Placed<'_>]) -> Option<Drawing> {
    Some(project(vehicle, placed, &VehicleModel::new(vehicle)?))
}

/// La vista de `vehicle` desde su modelo 3D ya armado, `model`.
pub(super) fn project(vehicle: &Vehicle, placed: &[Placed<'_>], model: &VehicleModel) -> Drawing {
    project_with(vehicle, placed, model, true)
}

/// Como `project`; sin `arcs`, todo en tramos rectos, sin unir los repetidos
/// ni quitar las polilíneas cortas: las líneas del modelo que los arcos
/// reemplazan (las pruebas comparan ambas).
fn project_with(
    vehicle: &Vehicle,
    placed: &[Placed<'_>],
    model: &VehicleModel,
    arcs: bool,
) -> Drawing {
    let mut covers = Vec::new();
    let mut edges = Vec::new();
    let mut first_face = 0;
    for (mesh, pts) in view_meshes(placed, model) {
        mesh_covers(&mesh, &pts, first_face, &mut covers);
        mesh_edges(&mesh, &pts, first_face, &mut edges);
        first_face += mesh.faces.len() as u32;
    }
    let wheels = wheels(vehicle, placed, &edges);
    let mut rings = Rings::new(&wheels, &edges);
    let mut occluders = Occluders::new(covers);
    let mut straight = Vec::new();
    for (k, edge) in edges.iter().enumerate() {
        let (p, q) = (edge.p, edge.q);
        for (t0, t1) in occluders.visible(edge) {
            let at = |t: f64| (p.u + (q.u - p.u) * t, p.v + (q.v - p.v) * t);
            let (a, b) = (at(t0), at(t1));
            if edge.outer {
                let on = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let open = occluders.open_sides(a, b).into_iter();
                straight.extend(open.map(|(s0, s1)| (on(s0), on(s1))));
                continue;
            }
            match rings.of_edge[k] {
                Some(ring) => rings.seen(ring, a, b),
                None => straight.push((a, b)),
            }
        }
    }
    let per_wheel = if vehicle.silhouette_kind() == Silhouette::Auto {
        2
    } else {
        3
    };
    // Lo que ocupa el vehículo: ningún arco sale de ahí (ni baja del suelo).
    let top = vehicle
        .units
        .iter()
        .filter_map(|u| u.height.as_ref())
        .map(|h| h.metres)
        .fold(0.0, f64::max);
    let bounds = [0.0, 0.0, super::total_length(placed), top];
    let (circles, ring_arcs, ring_lines) = rings.finish(&wheels, per_wheel, arcs, bounds);
    straight.extend(ring_lines);
    let straight = if arcs {
        merge_doubles(straight)
    } else {
        straight
    };
    let mut pieces: Vec<Piece> = straight
        .into_iter()
        .map(|(a, b)| Piece::line(a, b))
        .collect();
    pieces.extend(ring_arcs);
    // Cada tramo con su clase: contorno aparente (lo que tiene vehículo a un
    // solo lado) o no.
    let mut parts: Vec<Part> = Vec::new();
    for piece in pieces {
        if piece.bulge != 0.0 {
            // Un arco es contorno si a un lado de su punto medio no hay
            // vehículo, como un tramo recto.
            let (dx, dy) = (piece.b.0 - piece.a.0, piece.b.1 - piece.a.1);
            let middle = (
                (piece.a.0 + piece.b.0) / 2.0 + dy * piece.bulge / 2.0,
                (piece.a.1 + piece.b.1) / 2.0 - dx * piece.bulge / 2.0,
            );
            let chord = dx.hypot(dy).max(SNAP);
            let (nu, nv) = (dy / chord * SIDE_PROBE, -dx / chord * SIDE_PROBE);
            let open = !occluders.filled((middle.0 + nu, middle.1 + nv))
                || !occluders.filled((middle.0 - nu, middle.1 - nv));
            parts.push((piece, open));
            continue;
        }
        let length = (piece.b.0 - piece.a.0).hypot(piece.b.1 - piece.a.1);
        let at = |t: f64| {
            (
                piece.a.0 + (piece.b.0 - piece.a.0) * t,
                piece.a.1 + (piece.b.1 - piece.a.1) * t,
            )
        };
        // Las partes con y sin vehículo a un lado; una más corta que un tramo
        // visible va con la anterior (o, la primera, con la siguiente).
        let mut sides: Vec<(f64, f64, bool)> = Vec::new();
        let mut from = 0.0;
        for (t0, t1) in occluders.open_sides(piece.a, piece.b) {
            if t0 > from {
                sides.push((from, t0, false));
            }
            sides.push((t0, t1, true));
            from = t1;
        }
        if from < 1.0 {
            sides.push((from, 1.0, false));
        }
        let min = MIN_PIECE / length.max(SNAP);
        let mut joined: Vec<(f64, f64, bool)> = Vec::new();
        for part in sides {
            let first_is_short = joined.len() == 1 && joined[0].1 - joined[0].0 < min;
            match joined.last_mut() {
                Some(last) if part.1 - part.0 < min => last.1 = part.1,
                Some(last) if first_is_short => *last = (last.0, part.1, part.2),
                _ => joined.push(part),
            }
        }
        for (t0, t1, open) in joined {
            let part = Piece::line(
                if t0 == 0.0 { piece.a } else { at(t0) },
                if t1 == 1.0 { piece.b } else { at(t1) },
            );
            parts.push((part, open));
        }
    }
    // Las polilíneas de los trazos, que siguen de un tramo al otro sin mirar
    // su clase (la ficha dibuja todas igual), y las del contorno, solo con
    // sus tramos: la previsualización lo repasa más grueso.
    let polylines = |pieces: &[Piece]| -> Vec<Chain> {
        let mut chains: Vec<Chain> = link(pieces)
            .into_iter()
            .map(|chain| chain.simplified(arcs, bounds))
            .filter(|c| !arcs || c.length() >= MIN_STROKE)
            .collect();
        chains.sort_by(|a, b| {
            b.length()
                .total_cmp(&a.length())
                .then(a.points[0].0.total_cmp(&b.points[0].0))
                .then(a.points[0].1.total_cmp(&b.points[0].1))
        });
        chains
    };
    let all: Vec<Piece> = parts.iter().map(|&(piece, _)| piece).collect();
    let open: Vec<Piece> = parts
        .iter()
        .filter(|&&(_, open)| open)
        .map(|&(piece, _)| piece)
        .collect();
    let chains = polylines(&all);
    let outline: Vec<Stroke> = polylines(&open).iter().map(Chain::stroke).collect();
    let mut height: f64 = 0.0;
    let mut strokes = Vec::with_capacity(chains.len() + circles.len());
    for chain in chains {
        // Con lo que suben sus arcos.
        let n = chain.points.len();
        for k in 0..n {
            let next = chain.points[(k + 1) % n];
            let bulge = if chain.closed || k + 1 < n {
                chain.bulges[k]
            } else {
                0.0
            };
            height = height.max(arc_extent(chain.points[k], next, bulge)[3]);
        }
        strokes.push(chain.stroke());
    }
    for (centre, radius) in circles {
        height = height.max(centre.1 + radius);
        strokes.push(Stroke::Circle {
            center: centre,
            radius,
        });
    }
    Drawing {
        strokes,
        outline,
        height,
    }
}

/// Las mallas del modelo con cada unidad donde la pone `layout`, y sus
/// vértices en la vista: x del mundo hacia el frente (u = −x) e y a la
/// izquierda (hacia el observador).
fn view_meshes(placed: &[Placed<'_>], model: &VehicleModel) -> Vec<(Mesh, Vec<Point3>)> {
    let poses: Vec<UnitPose> = placed
        .iter()
        .map(|p| UnitPose {
            axle: (-(p.front + p.unit.rear_axle.position), 0.0),
            heading: 0.0,
        })
        .collect();
    model
        .at(&poses)
        .map(|mesh| {
            let pts = mesh
                .vertices
                .iter()
                .map(|&[x, y, z]| Point3 { u: -x, v: z, d: y })
                .collect();
            (mesh, pts)
        })
        .collect()
}

/// Una rueda en la vista, apoyada en el suelo: su centro y su radio.
#[derive(Clone, Copy, Debug)]
struct Wheel {
    centre: Point,
    radius: f64,
}

/// Las ruedas del modelo 3D, una por eje dibujado (`Placed::drawing_axles`,
/// donde también las pone la planta): al alto del centro común de sus
/// anillos, que es su radio. Sin anillos que lo muestren, la rueda de la
/// planta.
fn wheels(vehicle: &Vehicle, placed: &[Placed<'_>], edges: &[Edge]) -> Vec<Wheel> {
    let plan = PlanView::new(vehicle);
    let mut out = Vec::new();
    for (index, p) in placed.iter().enumerate() {
        let tyres: Vec<(f64, f64)> = plan
            .unit_paths(index)
            .iter()
            .filter(|path| path.role == Role::Tyre)
            .map(|path| {
                let (x0, x1) = path
                    .points
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &(x, _)| {
                        (a.min(x), b.max(x))
                    });
                (p.front + (x0 + x1) / 2.0, (x1 - x0) / 2.0)
            })
            .collect();
        for x in p.drawing_axles() {
            let plan_radius = tyres
                .iter()
                .find(|t| (t.0 - x).abs() < 1e-6)
                .map_or(super::HEAVY_WHEEL_RADIUS, |t| t.1);
            let radius = centre_height(x, plan_radius, edges).unwrap_or(plan_radius);
            out.push(Wheel {
                centre: (x, radius),
                radius,
            });
        }
    }
    out
}

/// El alto del centro de la rueda del eje en `x`: donde cortan la vertical
/// de `x` las mediatrices de más cuerdas de anillos que caben en una rueda
/// apoyada en el suelo, si entre ellas está el neumático.
fn centre_height(x: f64, plan_radius: f64, edges: &[Edge]) -> Option<f64> {
    let window = (3.0 * plan_radius).max(1.5);
    let mut votes: Vec<(f64, f64)> = edges
        .iter()
        .filter_map(|e| {
            let (a, b) = (e.p.flat(), e.q.flat());
            if (a.0 - x).abs() > window || (b.0 - x).abs() > window {
                return None;
            }
            let dv = b.1 - a.1;
            if dv.abs() < 1e-9 {
                return None;
            }
            let (mu, mv) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let v = mv - (x - mu) * (b.0 - a.0) / dv;
            let rho = (a.0 - x).hypot(a.1 - v);
            let chord = (b.0 - a.0).hypot(b.1 - a.1);
            (v > 0.02 && v < window && rho >= 0.02 * v && rho <= v * (1.0 + 1e-6) && chord < rho)
                .then_some((v, rho))
        })
        .collect();
    votes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<(usize, f64)> = None;
    let mut i = 0;
    while i < votes.len() {
        let mut j = i + 1;
        while j < votes.len() && votes[j].0 - votes[i].0 < 1e-6 {
            j += 1;
        }
        let tyre = votes[i..j].iter().map(|v| v.1).fold(0.0, f64::max);
        let count = j - i;
        if count >= 12 && tyre >= 0.95 * votes[i].0 && best.is_none_or(|b| count > b.0) {
            best = Some((count, votes[(i + j) / 2].0));
        }
        i = j;
    }
    best.map(|b| b.1)
}

/// Triángulo que tapa: su proyección (antihoraria) y el plano de su
/// profundidad, `d = plane[0] + plane[1] u + plane[2] v`.
struct Cover {
    corners: [Point; 3],
    plane: [f64; 3],
    nearest: f64,
    bbox: [f64; 4],
    /// La cara de la que sale (número de todo el modelo).
    face: u32,
    /// Lo que se agranda (`GROW`; nada si es tan delgado que agrandarlo lo
    /// estiraría más allá de sus puntas).
    grow: f64,
}

/// Arista candidata: sus extremos en la vista y las caras (hasta dos) que
/// la tienen, que no la tapan aunque no sean planas.
#[derive(Clone, Copy, Debug)]
struct Edge {
    p: Point3,
    q: Point3,
    faces: [u32; 2],
    /// Un doblez que solo muestran los triángulos de caras que no son planas:
    /// se dibuja donde a un lado no hay vehículo, como contorno.
    outer: bool,
}

/// Los triángulos de `mesh` que tapan (los que no quedan de canto).
fn mesh_covers(mesh: &Mesh, pts: &[Point3], first_face: u32, out: &mut Vec<Cover>) {
    for (f, face) in mesh.faces.iter().enumerate() {
        let ids = face.indices();
        for k in 1..ids.len() - 1 {
            let (a, mut b, mut c) = (pts[ids[0]], pts[ids[k]], pts[ids[k + 1]]);
            let mut area = (b.u - a.u) * (c.v - a.v) - (b.v - a.v) * (c.u - a.u);
            if area.abs() < 1e-12 {
                continue;
            }
            if area < 0.0 {
                std::mem::swap(&mut b, &mut c);
                area = -area;
            }
            let ku = ((b.d - a.d) * (c.v - a.v) - (b.v - a.v) * (c.d - a.d)) / area;
            let kv = ((b.u - a.u) * (c.d - a.d) - (b.d - a.d) * (c.u - a.u)) / area;
            let longest = (b.u - a.u)
                .hypot(b.v - a.v)
                .max((c.u - b.u).hypot(c.v - b.v))
                .max((a.u - c.u).hypot(a.v - c.v));
            out.push(Cover {
                grow: if area / longest >= THIN { GROW } else { 0.0 },
                corners: [a.flat(), b.flat(), c.flat()],
                plane: [a.d - ku * a.u - kv * a.v, ku, kv],
                nearest: a.d.max(b.d).max(c.d),
                bbox: [
                    a.u.min(b.u).min(c.u),
                    a.v.min(b.v).min(c.v),
                    a.u.max(b.u).max(c.u),
                    a.v.max(b.v).max(c.v),
                ],
                face: first_face + f as u32,
            });
        }
    }
}

/// Normal unitaria de Newell de la cara `ids` (cero si no tiene área), en
/// (u, v, d), que es un sistema directo.
fn normal(ids: &[usize], pts: &[Point3]) -> [f64; 3] {
    let mut n = [0.0; 3];
    for k in 0..ids.len() {
        let (a, b) = (pts[ids[k]], pts[ids[(k + 1) % ids.len()]]);
        n[0] += (a.v - b.v) * (a.d + b.d);
        n[1] += (a.d - b.d) * (a.u + b.u);
        n[2] += (a.u - b.u) * (a.v + b.v);
    }
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 1e-14 {
        n.map(|c| c / len)
    } else {
        [0.0; 3]
    }
}

/// Por arista (sus dos vértices): cuántos triángulos la usan y los dos
/// primeros, con su cara, el número de la arista en ella (`DIAGONAL` si es una
/// diagonal de la cara) y su tercer vértice.
type EdgeUses = HashMap<(usize, usize), (u32, [(u32, u8, usize); 2])>;

/// Una arista interior de una cara de cuatro vértices.
const DIAGONAL: u8 = u8::MAX;

/// Las aristas de `mesh` que pueden verse de lado: las visibles del 3D
/// (salvo entre dos caras casi coplanares, que OCS no dibuja) y el contorno
/// aparente, donde la superficie se dobla sobre sí misma vista de lado o una
/// cara queda de canto. Una cara de cuatro vértices que no es plana puede
/// doblarse por su diagonal.
fn mesh_edges(mesh: &Mesh, pts: &[Point3], first_face: u32, out: &mut Vec<Edge>) {
    let normals: Vec<[f64; 3]> = mesh
        .faces
        .iter()
        .map(|f| normal(f.indices(), pts))
        .collect();
    let mut uses: EdgeUses = HashMap::with_capacity(mesh.faces.len() * 2);
    for (f, face) in mesh.faces.iter().enumerate() {
        let ids = face.indices();
        let n = ids.len();
        for t in 1..n - 1 {
            let first = if t == 1 { 0 } else { DIAGONAL };
            let last = if t == n - 2 { n as u8 - 1 } else { DIAGONAL };
            let sides = [
                (ids[0], ids[t], first, ids[t + 1]),
                (ids[t], ids[t + 1], t as u8, ids[0]),
                (ids[t + 1], ids[0], last, ids[t]),
            ];
            for (i, j, k, third) in sides {
                let entry = uses
                    .entry((i.min(j), i.max(j)))
                    .or_insert((0, [(0, 0, 0); 2]));
                if entry.0 < 2 {
                    entry.1[entry.0 as usize] = (f as u32, k, third);
                }
                entry.0 += 1;
            }
        }
    }
    let cos_flat = COPLANAR_DEGREES.to_radians().cos();
    let edge_on = |f: usize| normals[f] != [0.0; 3] && normals[f][2].abs() < 1e-9;
    // De qué lado de la arista (i, j) queda en la vista el vértice `k`, y de
    // cuál la cara `f`.
    let beside = |k: usize, i: usize, j: usize| -> f64 {
        let (a, b, c) = (pts[i], pts[j], pts[k]);
        (b.u - a.u) * (c.v - a.v) - (b.v - a.v) * (c.u - a.u)
    };
    let side = |f: usize, i: usize, j: usize| -> f64 {
        let others = mesh.faces[f]
            .indices()
            .iter()
            .filter(|&&k| k != i && k != j);
        others
            .map(|&k| beside(k, i, j))
            .max_by(|x, y| x.abs().total_cmp(&y.abs()))
            .unwrap_or(0.0)
    };
    let mut keys: Vec<_> = uses.into_iter().collect();
    keys.sort_unstable_by_key(|(k, _)| *k);
    for ((i, j), (count, faces)) in keys {
        let (a, b) = (pts[i], pts[j]);
        if (a.u - b.u).hypot(a.v - b.v) < SNAP {
            continue;
        }
        let shown = faces[..(count as usize).min(2)]
            .iter()
            .any(|&(f, k, _)| k != DIAGONAL && mesh.faces[f as usize].edge_visible(usize::from(k)));
        let pair = count == 2;
        let (f1, f2) = (faces[0].0 as usize, faces[1].0 as usize);
        let flat = pair && {
            let (n1, n2) = (normals[f1], normals[f2]);
            let dot = n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2];
            n1 != [0.0; 3] && n2 != [0.0; 3] && dot.abs() >= cos_flat
        };
        let contour = pair
            && f1 != f2
            && (edge_on(f1) || edge_on(f2) || side(f1, i, j) * side(f2, i, j) > 0.0);
        let drawn = (shown && !flat) || contour;
        // Los dos triángulos junto a la arista, del mismo lado: la superficie
        // se dobla en ella, aunque sus caras no sean planas.
        let folds = pair && beside(faces[0].2, i, j) * beside(faces[1].2, i, j) > 0.0;
        if drawn || folds {
            let own = |n: usize| {
                if n < count as usize {
                    first_face + faces[n].0
                } else {
                    u32::MAX
                }
            };
            out.push(Edge {
                p: a,
                q: b,
                faces: [own(0), own(1)],
                outer: !drawn,
            });
        }
    }
}

/// Los triángulos que tapan, en una grilla sobre la vista.
struct Occluders {
    covers: Vec<Cover>,
    origin: Point,
    cell: f64,
    cols: usize,
    rows: usize,
    /// Por celda, el rango de `ids` con sus triángulos.
    starts: Vec<u32>,
    ids: Vec<u32>,
    /// La consulta en que se miró cada triángulo por última vez.
    stamp: Vec<u32>,
    query: u32,
}

impl Occluders {
    fn new(covers: Vec<Cover>) -> Self {
        let mut bbox = covers.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, c| {
                [
                    b[0].min(c.bbox[0]),
                    b[1].min(c.bbox[1]),
                    b[2].max(c.bbox[2]),
                    b[3].max(c.bbox[3]),
                ]
            },
        );
        if covers.is_empty() {
            bbox = [0.0, 0.0, 1.0, 1.0];
        }
        let cell = (bbox[2] - bbox[0]).max(bbox[3] - bbox[1]).max(1e-3) / 200.0;
        let cols = ((bbox[2] - bbox[0]) / cell) as usize + 1;
        let rows = ((bbox[3] - bbox[1]) / cell) as usize + 1;
        let mut grid = Self {
            covers: Vec::new(),
            origin: (bbox[0], bbox[1]),
            cell,
            cols,
            rows,
            starts: Vec::new(),
            ids: Vec::new(),
            stamp: vec![0; covers.len()],
            query: 0,
        };
        let mut counts = vec![0u32; cols * rows + 1];
        for c in &covers {
            grid.each_cell(c.bbox, |cell| counts[cell + 1] += 1);
        }
        for i in 1..counts.len() {
            counts[i] += counts[i - 1];
        }
        let mut fill = counts.clone();
        let mut ids = vec![0u32; counts[cols * rows] as usize];
        for (k, c) in covers.iter().enumerate() {
            grid.each_cell(c.bbox, |cell| {
                ids[fill[cell] as usize] = k as u32;
                fill[cell] += 1;
            });
        }
        grid.starts = counts;
        grid.ids = ids;
        grid.covers = covers;
        grid
    }

    /// Las celdas que toca el rectángulo `[u0, v0, u1, v1]`: columnas y
    /// filas, de la primera a la última.
    fn cells(&self, bbox: [f64; 4]) -> ([usize; 2], [usize; 2]) {
        let index = |x: f64, o: f64, n: usize| (((x - o) / self.cell).max(0.0) as usize).min(n - 1);
        (
            [
                index(bbox[0], self.origin.0, self.cols),
                index(bbox[2], self.origin.0, self.cols),
            ],
            [
                index(bbox[1], self.origin.1, self.rows),
                index(bbox[3], self.origin.1, self.rows),
            ],
        )
    }

    /// Cada celda que toca el rectángulo `bbox`.
    fn each_cell(&self, bbox: [f64; 4], mut f: impl FnMut(usize)) {
        let ([c0, c1], [r0, r1]) = self.cells(bbox);
        for r in r0..=r1 {
            for c in c0..=c1 {
                f(r * self.cols + c);
            }
        }
    }

    /// Los triángulos que pueden tocar el rectángulo `bbox`, una vez cada uno.
    fn near(&mut self, bbox: [f64; 4]) -> Vec<usize> {
        self.query = self.query.wrapping_add(1);
        if self.query == 0 {
            self.stamp.fill(0);
            self.query = 1;
        }
        let ([c0, c1], [r0, r1]) = self.cells(bbox);
        let mut found = Vec::new();
        for r in r0..=r1 {
            for col in c0..=c1 {
                let cell = r * self.cols + col;
                let range = self.starts[cell] as usize..self.starts[cell + 1] as usize;
                for &id in &self.ids[range] {
                    let id = id as usize;
                    if self.stamp[id] == self.query {
                        continue;
                    }
                    self.stamp[id] = self.query;
                    let c = &self.covers[id].bbox;
                    if c[0] <= bbox[2] && c[2] >= bbox[0] && c[1] <= bbox[3] && c[3] >= bbox[1] {
                        found.push(id);
                    }
                }
            }
        }
        found
    }

    /// Los tramos (t0, t1) de la arista `edge` que no tapa ningún triángulo
    /// de otra cara.
    fn visible(&mut self, edge: &Edge) -> Vec<(f64, f64)> {
        let (p, q) = (edge.p, edge.q);
        let length = (q.u - p.u).hypot(q.v - p.v);
        if length < SNAP {
            return Vec::new();
        }
        let far = p.d.min(q.d);
        let bbox = [p.u.min(q.u), p.v.min(q.v), p.u.max(q.u), p.v.max(q.v)];
        let mut hidden: Vec<(f64, f64)> = Vec::new();
        for id in self.near(bbox) {
            let c = &self.covers[id];
            if c.nearest <= far + DEPTH || edge.faces.contains(&c.face) {
                continue;
            }
            if let Some(span) = covered(c, p, q, true) {
                // Tapada entera por un triángulo: nada que ver.
                if span.0 <= 0.0 && span.1 >= 1.0 {
                    return Vec::new();
                }
                hidden.push(span);
            }
        }
        // Un hueco más corto que `GAP` no corta la línea.
        let mut hidden = union(&mut hidden);
        hidden.retain(|(a, b)| (b - a) * length >= GAP);
        let mut out = complement(&mut hidden);
        out.retain(|(a, b)| (b - a) * length >= MIN_PIECE);
        out
    }

    /// Si `p` cae dentro de algún triángulo (en la vista, sin profundidad).
    fn filled(&mut self, p: Point) -> bool {
        self.near([p.0, p.1, p.0, p.1]).into_iter().any(|id| {
            let c = &self.covers[id];
            (0..3).all(|k| {
                let (e0, e1) = (c.corners[k], c.corners[(k + 1) % 3]);
                (e1.0 - e0.0) * (p.1 - e0.1) - (e1.1 - e0.1) * (p.0 - e0.0) > 0.0
            })
        })
    }

    /// Los tramos (t0, t1) de `a`–`b` que tienen a algún lado una parte sin
    /// vehículo: el contorno aparente.
    fn open_sides(&mut self, a: Point, b: Point) -> Vec<(f64, f64)> {
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        if length < SNAP {
            return Vec::new();
        }
        let (nu, nv) = (
            -(b.1 - a.1) / length * SIDE_PROBE,
            (b.0 - a.0) / length * SIDE_PROBE,
        );
        let mut open: Vec<(f64, f64)> = Vec::new();
        for sign in [1.0, -1.0] {
            let p = Point3 {
                u: a.0 + sign * nu,
                v: a.1 + sign * nv,
                d: 0.0,
            };
            let q = Point3 {
                u: b.0 + sign * nu,
                v: b.1 + sign * nv,
                d: 0.0,
            };
            let bbox = [p.u.min(q.u), p.v.min(q.v), p.u.max(q.u), p.v.max(q.v)];
            let mut filled: Vec<(f64, f64)> = self
                .near(bbox)
                .into_iter()
                .filter_map(|id| covered(&self.covers[id], p, q, false))
                .collect();
            open.extend(complement(&mut filled));
        }
        let mut merged = union(&mut open);
        let min = MIN_PIECE / length;
        merged.retain(|(a, b)| b - a >= min);
        merged
    }
}

/// Une los intervalos de `spans`, ordenados.
fn union(spans: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for &(a, b) in spans.iter() {
        match out.last_mut() {
            // Los que se tocan, aunque sea por una diferencia de redondeo.
            Some(last) if a <= last.1 + 1e-9 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// Lo que queda de (0, 1) fuera de `spans`.
fn complement(spans: &mut [(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut at = 0.0;
    for (a, b) in union(spans) {
        if a > at {
            out.push((at, a));
        }
        at = at.max(b);
    }
    if at < 1.0 {
        out.push((at, 1.0));
    }
    out
}

/// El tramo (t0, t1) de `p`–`q` dentro del triángulo `c` (agrandado en
/// `GROW`) y, con `depth`, detrás de su plano.
fn covered(c: &Cover, p: Point3, q: Point3, depth: bool) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    let (du, dv) = (q.u - p.u, q.v - p.v);
    // f0 + t df > 0.
    let mut keep = |f0: f64, df: f64| -> bool {
        if df.abs() < 1e-18 {
            return f0 > 0.0;
        }
        let t = -f0 / df;
        if df > 0.0 {
            lo = lo.max(t);
        } else {
            hi = hi.min(t);
        }
        lo < hi
    };
    for k in 0..3 {
        let (e0, e1) = (c.corners[k], c.corners[(k + 1) % 3]);
        let (ex, ey) = (e1.0 - e0.0, e1.1 - e0.1);
        let f0 = ex * (p.v - e0.1) - ey * (p.u - e0.0) + c.grow * ex.hypot(ey);
        if !keep(f0, ex * dv - ey * du) {
            return None;
        }
    }
    // Y dentro de su rectángulo agrandado igual, que acota las puntas.
    let g = c.grow;
    if !(keep(p.u - c.bbox[0] + g, du)
        && keep(c.bbox[2] + g - p.u, -du)
        && keep(p.v - c.bbox[1] + g, dv)
        && keep(c.bbox[3] + g - p.v, -dv))
    {
        return None;
    }
    if depth {
        let [k0, ku, kv] = c.plane;
        let g0 = k0 + ku * p.u + kv * p.v - p.d - DEPTH;
        if !keep(g0, ku * du + kv * dv - (q.d - p.d)) {
            return None;
        }
    }
    Some((lo, hi))
}

/// Un tramo con su clase: si es contorno aparente.
type Part = (Piece, bool);

/// Lo que dejan los anillos de las ruedas: círculos (centro y radio), arcos
/// y tramos rectos.
type RingStrokes = (Vec<(Point, f64)>, Vec<Piece>, Vec<(Point, Point)>);

/// Tramo de la vista de `a` a `b`: recto o, con `bulge`, un arco.
#[derive(Clone, Copy, Debug)]
struct Piece {
    a: Point,
    b: Point,
    bulge: f64,
}

impl Piece {
    fn line(a: Point, b: Point) -> Self {
        Self { a, b, bulge: 0.0 }
    }
}

/// Un anillo de una rueda (o un arco concéntrico con ella, como el paso de
/// rueda): las aristas cuyos extremos quedan a la misma distancia de su
/// centro, como intervalos de ángulo antihorarios desde el eje u.
struct Ring {
    wheel: usize,
    radius: f64,
    /// Lo que cubren sus cuerdas en el modelo y lo que se ve de ellas, en
    /// ángulos y en los tramos rectos de las cuerdas.
    model: Vec<(f64, f64)>,
    seen: Vec<(f64, f64)>,
    pieces: Vec<(Point, Point)>,
}

/// Los anillos de las ruedas y a cuál pertenece cada arista.
struct Rings {
    rings: Vec<Ring>,
    of_edge: Vec<Option<usize>>,
    centres: Vec<Point>,
}

/// El intervalo antihorario de `a` a `b` alrededor de `c` (por el lado
/// corto) y su radio, si `a` y `b` quedan a la misma distancia de `c`.
fn arc_span(c: Point, a: Point, b: Point) -> Option<(f64, (f64, f64))> {
    let (ua, ub) = ((a.0 - c.0, a.1 - c.1), (b.0 - c.0, b.1 - c.1));
    let (ra, rb) = (ua.0.hypot(ua.1), ub.0.hypot(ub.1));
    let rho = (ra + rb) / 2.0;
    if (ra - rb).abs() > 1e-6 * rho.max(1.0) {
        return None;
    }
    let sweep = (ua.0 * ub.1 - ua.1 * ub.0).atan2(ua.0 * ub.0 + ua.1 * ub.1);
    if sweep.abs() < 1e-9 || sweep.abs() > PI / 3.0 {
        return None;
    }
    let start = (ua.1.atan2(ua.0) + sweep.min(0.0)).rem_euclid(TAU);
    Some((rho, (start, start + sweep.abs())))
}

/// Las cuerdas distintas de `spans`: la misma cuerda de dos mallas o de los
/// dos costados va una vez.
fn distinct(spans: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = spans.to_vec();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-7 && (a.1 - b.1).abs() < 1e-7);
    out
}

/// Si el arco que parte en el ángulo `start` y barre `sweep` (antihorario
/// +) pasa por el ángulo `angle`.
fn sweeps_over(start: f64, sweep: f64, angle: f64) -> bool {
    let (lo, hi) = if sweep >= 0.0 {
        (start, start + sweep)
    } else {
        (start + sweep, start)
    };
    angle + ((lo - angle) / TAU).ceil() * TAU <= hi
}

/// El rectángulo que ocupa el tramo de `a` a `b` con `bulge` (recto si es
/// nulo): [x mín, y mín, x máx, y máx].
fn arc_extent(a: Point, b: Point, bulge: f64) -> [f64; 4] {
    let mut out = [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)];
    if bulge == 0.0 {
        return out;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let middle = (
        (a.0 + b.0) / 2.0 + dy * bulge / 2.0,
        (a.1 + b.1) / 2.0 - dx * bulge / 2.0,
    );
    let Some((c, r)) = circle(a, middle, b) else {
        return out;
    };
    let (start, sweep) = ((a.1 - c.1).atan2(a.0 - c.0), 4.0 * bulge.atan());
    if sweeps_over(start, sweep, 0.0) {
        out[2] = out[2].max(c.0 + r);
    }
    if sweeps_over(start, sweep, PI / 2.0) {
        out[3] = out[3].max(c.1 + r);
    }
    if sweeps_over(start, sweep, PI) {
        out[0] = out[0].min(c.0 - r);
    }
    if sweeps_over(start, sweep, -PI / 2.0) {
        out[1] = out[1].min(c.1 - r);
    }
    out
}

/// Si el rectángulo `extent` queda dentro de `bounds`.
fn within(extent: [f64; 4], bounds: [f64; 4]) -> bool {
    extent[0] >= bounds[0] - SNAP
        && extent[1] >= bounds[1] - SNAP
        && extent[2] <= bounds[2] + SNAP
        && extent[3] <= bounds[3] + SNAP
}

/// Une intervalos de ángulo (de 0 a 2π, o que pasan de 2π): los que dan la
/// vuelta se parten en 2π y lo que cruza el ángulo cero queda en uno solo
/// que pasa de 2π.
fn union_angles(spans: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut split: Vec<(f64, f64)> = Vec::new();
    for &(a, b) in spans {
        if b > TAU {
            split.push((a, TAU));
            split.push((0.0, b - TAU));
        } else {
            split.push((a, b));
        }
    }
    let mut merged = union(&mut split);
    if merged.len() > 1 && merged[0].0 <= 1e-9 && merged.last().is_some_and(|m| m.1 >= TAU - 1e-9) {
        let first = merged.remove(0);
        merged.last_mut().unwrap().1 = TAU + first.1;
    }
    merged
}

impl Rings {
    /// Los anillos de `edges` (de tres cuerdas o más) alrededor de cada rueda,
    /// hasta 1,6 veces su radio.
    fn new(wheels: &[Wheel], edges: &[Edge]) -> Self {
        let mut rings: Vec<Ring> = Vec::new();
        let mut of_edge: Vec<Option<usize>> = vec![None; edges.len()];
        for (k, e) in edges.iter().enumerate() {
            let (a, b) = (e.p.flat(), e.q.flat());
            for (w, wheel) in wheels.iter().enumerate() {
                let reach = 1.6 * wheel.radius;
                if (a.0 - wheel.centre.0).abs() > reach || (b.0 - wheel.centre.0).abs() > reach {
                    continue;
                }
                let Some((rho, span)) = arc_span(wheel.centre, a, b) else {
                    continue;
                };
                if rho < 0.02 * wheel.radius || rho > reach {
                    continue;
                }
                let ring = match rings
                    .iter()
                    .position(|r| r.wheel == w && (r.radius - rho).abs() < 1e-5)
                {
                    Some(r) => r,
                    None => {
                        rings.push(Ring {
                            wheel: w,
                            radius: rho,
                            model: Vec::new(),
                            seen: Vec::new(),
                            pieces: Vec::new(),
                        });
                        rings.len() - 1
                    }
                };
                rings[ring].model.push(span);
                of_edge[k] = Some(ring);
                break;
            }
        }
        // Menos de tres cuerdas distintas no hacen un anillo (la misma cuerda
        // de dos mallas o de los dos costados cuenta una vez): quedan como
        // rectas.
        let distinct: Vec<usize> = rings.iter().map(|r| distinct(&r.model).len()).collect();
        for slot in &mut of_edge {
            if slot.is_some_and(|r| distinct[r] < 3) {
                *slot = None;
            }
        }
        Self {
            rings,
            of_edge,
            centres: wheels.iter().map(|w| w.centre).collect(),
        }
    }

    /// Se ve el tramo `a`–`b` de una cuerda del anillo `ring`.
    fn seen(&mut self, ring: usize, a: Point, b: Point) {
        let r = &mut self.rings[ring];
        let c = self.centres[r.wheel];
        let (ua, ub) = ((a.0 - c.0, a.1 - c.1), (b.0 - c.0, b.1 - c.1));
        let sweep = (ua.0 * ub.1 - ua.1 * ub.0).atan2(ua.0 * ub.0 + ua.1 * ub.1);
        if sweep.abs() < 1e-12 {
            return;
        }
        let start = (ua.1.atan2(ua.0) + sweep.min(0.0)).rem_euclid(TAU);
        r.seen.push((start, start + sweep.abs()));
        r.pieces.push((a, b));
    }

    /// Los círculos de cada rueda: el neumático y, hasta `per_wheel`, el
    /// anillo entero mayor y el menor dentro de él (la llanta y el cubo); y
    /// lo que se ve de los demás anillos, en arcos (con `as_arcs`) o en los
    /// tramos rectos de sus cuerdas.
    /// Un anillo va en arcos solo si sus cuerdas abarcan ángulos parejos y
    /// ninguna se aparta del arco más de `ARC_SAGITTA`, y si sus arcos quedan
    /// dentro de `bounds`.
    fn finish(
        self,
        wheels: &[Wheel],
        per_wheel: usize,
        as_arcs: bool,
        bounds: [f64; 4],
    ) -> RingStrokes {
        let mut circles = Vec::new();
        let mut arcs = Vec::new();
        let mut lines = Vec::new();
        for (w, wheel) in wheels.iter().enumerate() {
            let (c, r) = (wheel.centre, wheel.radius);
            let mine: Vec<&Ring> = self.rings.iter().filter(|ring| ring.wheel == w).collect();
            let whole = |ring: &Ring| {
                let m = union_angles(&ring.model);
                m.len() == 1 && m[0].1 - m[0].0 >= TAU - 1e-6
            };
            let mut inner: Vec<&Ring> = mine
                .iter()
                .copied()
                .filter(|ring| ring.radius < 0.97 * r && whole(ring))
                .collect();
            inner.sort_by(|a, b| b.radius.total_cmp(&a.radius));
            let mut chosen: Vec<f64> = Vec::new();
            if per_wheel >= 2 {
                if let Some(first) = inner.first() {
                    chosen.push(first.radius);
                }
            }
            if per_wheel >= 3 && inner.len() >= 2 {
                chosen.push(inner[inner.len() - 1].radius);
            }
            // Si faltan, los anillos de la rueda que dan al menos media
            // vuelta, del menor (el cubo) al mayor; y si aún faltan, los de
            // siempre.
            let mut halves: Vec<&Ring> = mine
                .iter()
                .copied()
                .filter(|ring| {
                    let covered: f64 = union_angles(&ring.model).iter().map(|s| s.1 - s.0).sum();
                    ring.radius < 0.97 * r && !whole(ring) && covered >= PI
                })
                .collect();
            halves.sort_by(|a, b| a.radius.total_cmp(&b.radius));
            for ring in halves {
                if chosen.len() + 1 < per_wheel {
                    chosen.push(ring.radius);
                }
            }
            for f in [0.62, 0.22] {
                if chosen.len() + 1 < per_wheel {
                    chosen.push(f * r);
                }
            }
            circles.push((c, r));
            circles.extend(chosen.iter().map(|&rho| (c, rho)));
            for ring in mine {
                let tyre = ring.radius >= 0.97 * r && ring.radius <= r * (1.0 + 1e-6);
                if tyre || chosen.contains(&ring.radius) {
                    continue;
                }
                let steps: Vec<f64> = distinct(&ring.model).iter().map(|s| s.1 - s.0).collect();
                let widest = steps.iter().copied().fold(0.0, f64::max);
                let narrowest = steps.iter().copied().fold(f64::INFINITY, f64::min);
                let fine = ring.radius * (1.0 - (widest / 2.0).cos()) <= ARC_SAGITTA
                    && widest <= narrowest * EVEN_STEPS;
                let mut pieces = Vec::new();
                for (a, b) in union_angles(&ring.seen) {
                    if (b - a) * ring.radius < MIN_PIECE {
                        continue;
                    }
                    let n = ((b - a) / (PI / 2.0)).ceil().max(1.0) as usize;
                    let step = (b - a) / n as f64;
                    let rho = ring.radius;
                    for k in 0..n {
                        let (t0, t1) = (a + step * k as f64, a + step * (k + 1) as f64);
                        pieces.push(Piece {
                            a: (c.0 + rho * t0.cos(), c.1 + rho * t0.sin()),
                            b: (c.0 + rho * t1.cos(), c.1 + rho * t1.sin()),
                            bulge: (step / 4.0).tan(),
                        });
                    }
                }
                let inside = pieces
                    .iter()
                    .all(|p| within(arc_extent(p.a, p.b, p.bulge), bounds));
                if as_arcs && fine && inside {
                    arcs.extend(pieces);
                } else {
                    lines.extend(&ring.pieces);
                }
            }
        }
        (circles, arcs, lines)
    }
}

/// Los tramos rectos sin repetir: un tramo que corre sobre otro más largo,
/// casi paralelo y a menos de `NEAR` (la misma arista de dos mallas o de los
/// dos costados, o dos aristas que casi coinciden), pierde esa parte; lo que
/// queda de él empieza o termina en un extremo del otro si está a menos de
/// `JOIN`, para que sigan unidos. Un tramo diminuto es casi paralelo también
/// si, a lo largo de él, se aparta del otro a lo más `JOIN`: su ángulo es
/// ruido.
fn merge_doubles(segments: Vec<(Point, Point)>) -> Vec<(Point, Point)> {
    let mut items: Vec<(Point, Point, f64)> = segments
        .into_iter()
        .map(|(a, b)| (a, b, (b.0 - a.0).hypot(b.1 - a.1)))
        .filter(|s| s.2 >= SNAP)
        .collect();
    items.sort_by(|x, y| {
        y.2.total_cmp(&x.2)
            .then(x.0 .0.total_cmp(&y.0 .0))
            .then(x.0 .1.total_cmp(&y.0 .1))
            .then(x.1 .0.total_cmp(&y.1 .0))
            .then(x.1 .1.total_cmp(&y.1 .1))
    });
    let cell = 0.1;
    let key = |p: Point| ((p.0 / cell).floor() as i64, (p.1 / cell).floor() as i64);
    let mut kept: Vec<(Point, Point)> = Vec::new();
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let near_cells = |grid: &HashMap<(i64, i64), Vec<usize>>, lo: Point, hi: Point| {
        let (k0, k1) = (key(lo), key(hi));
        let mut found: Vec<usize> = Vec::new();
        for i in k0.0..=k1.0 {
            for j in k0.1..=k1.1 {
                if let Some(list) = grid.get(&(i, j)) {
                    found.extend(list);
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    };
    for (a, b, length) in items {
        let lo = (a.0.min(b.0) - 2.0 * NEAR, a.1.min(b.1) - 2.0 * NEAR);
        let hi = (a.0.max(b.0) + 2.0 * NEAR, a.1.max(b.1) + 2.0 * NEAR);
        let near = near_cells(&grid, lo, hi);
        let dir = ((b.0 - a.0) / length, (b.1 - a.1) / length);
        let mut covered: Vec<(f64, f64)> = Vec::new();
        let mut covering: Vec<usize> = Vec::new();
        for &k in &near {
            let (p, q) = kept[k];
            let reach = (q.0 - p.0).hypot(q.1 - p.1);
            let along = ((q.0 - p.0) / reach, (q.1 - p.1) / reach);
            let sine = (dir.0 * along.1 - dir.1 * along.0).abs();
            if sine > PARALLEL && sine * length.min(reach) > JOIN {
                continue;
            }
            // De `a` a `b`: la distancia a la recta del otro (con signo) y
            // el avance sobre ella, lineales en t.
            let side = |x: Point| along.0 * (x.1 - p.1) - along.1 * (x.0 - p.0);
            let ahead = |x: Point| along.0 * (x.0 - p.0) + along.1 * (x.1 - p.1);
            let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
            let mut within = |f0: f64, f1: f64, min: f64, max: f64| {
                let df = f1 - f0;
                if df.abs() < 1e-15 {
                    if f0 < min || f0 > max {
                        t1 = -1.0;
                    }
                    return;
                }
                let (u0, u1) = ((min - f0) / df, (max - f0) / df);
                t0 = t0.max(u0.min(u1));
                t1 = t1.min(u0.max(u1));
            };
            within(side(a), side(b), -NEAR, NEAR);
            within(ahead(a), ahead(b), 0.0, reach);
            if (t1 - t0) * length > SNAP {
                covered.push((t0, t1));
                covering.push(k);
            }
        }
        let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        // Un extremo cortado junto al extremo de un tramo que lo cubre pasa
        // a ser ese.
        let ends: Vec<Point> = covering
            .iter()
            .flat_map(|&k| [kept[k].0, kept[k].1])
            .collect();
        let joined = |x: Point, rest: f64| {
            ends.iter()
                .map(|&e| (e, (e.0 - x.0).hypot(e.1 - x.1)))
                .filter(|(_, d)| *d <= JOIN.min(0.02 * rest))
                .min_by(|m, n| m.1.total_cmp(&n.1))
                .map_or(x, |(e, _)| e)
        };
        for (t0, t1) in complement(&mut covered) {
            let rest = (t1 - t0) * length;
            if rest < MIN_PIECE {
                continue;
            }
            // Sin acercarlo a otra línea ni torcerlo: se mueve a lo más
            // `JOIN` y 0,02 de su largo.
            let p0 = if t0 > 0.0 { joined(at(t0), rest) } else { a };
            let p1 = if t1 < 1.0 { joined(at(t1), rest) } else { b };
            if (p1.0 - p0.0).hypot(p1.1 - p0.1) < MIN_PIECE {
                continue;
            }
            let index = kept.len();
            kept.push((p0, p1));
            let (k0, k1) = (
                key((p0.0.min(p1.0), p0.1.min(p1.1))),
                key((p0.0.max(p1.0), p0.1.max(p1.1))),
            );
            for i in k0.0..=k1.0 {
                for j in k0.1..=k1.1 {
                    grid.entry((i, j)).or_default().push(index);
                }
            }
        }
    }
    kept
}

/// Polilínea de la vista: sus puntos y el bulge de cada uno hacia el
/// siguiente.
#[derive(Clone, Debug)]
struct Chain {
    points: Vec<Point>,
    bulges: Vec<f64>,
    closed: bool,
}

impl Chain {
    /// La polilínea como trazo de la vista.
    fn stroke(&self) -> Stroke {
        Stroke::Path {
            vertices: self
                .points
                .iter()
                .zip(&self.bulges)
                .map(|(&(x, y), &b)| (x, y, b))
                .collect(),
            closed: self.closed,
        }
    }

    fn length(&self) -> f64 {
        let n = self.points.len();
        let segments = if self.closed { n } else { n - 1 };
        (0..segments)
            .map(|i| {
                let (a, b) = (self.points[i], self.points[(i + 1) % n]);
                let chord = (b.0 - a.0).hypot(b.1 - a.1);
                let bulge = self.bulges[i];
                if bulge == 0.0 {
                    chord
                } else {
                    let angle = 4.0 * bulge.atan();
                    chord / (2.0 * (angle / 2.0).sin()).abs() * angle.abs()
                }
            })
            .sum()
    }

    /// La misma polilínea sin vértices de más: los que quedan sobre la recta
    /// de sus vecinos se quitan, y donde cuatro o más vértices seguidos caen
    /// en una circunferencia, sus tramos pasan a ser arcos de ella.
    fn simplified(mut self, arcs: bool, bounds: [f64; 4]) -> Self {
        self.drop_tiny();
        self.drop_straight();
        if arcs {
            self.fit_arcs(bounds);
        }
        self
    }

    /// Quita los tramos más cortos que `MIN_SEGMENT`: su punto final se une
    /// al inicial, y el tramo que sale de él toma el lugar de los dos con su
    /// bulge. El último de una polilínea abierta queda donde está, y en una
    /// cerrada el lado de cierre se quita con su punto inicial: el tramo que
    /// llegaba a él cierra la polilínea.
    fn drop_tiny(&mut self) {
        let mut k = 0;
        while self.points.len() > 2 {
            let n = self.points.len();
            let segments = if self.closed { n } else { n - 1 };
            if k >= segments {
                break;
            }
            let (p, q) = (self.points[k], self.points[(k + 1) % n]);
            if (q.0 - p.0).hypot(q.1 - p.1) >= MIN_SEGMENT {
                k += 1;
                continue;
            }
            if k + 1 == n || (!self.closed && k + 1 == n - 1) {
                // El último tramo (o el de cierre): se quita su punto inicial.
                self.points.remove(k);
                self.bulges.remove(k);
            } else {
                self.points.remove(k + 1);
                self.bulges.remove(k);
            }
        }
    }

    fn drop_straight(&mut self) {
        let mut k = 1;
        loop {
            let n = self.points.len();
            let last = if self.closed { n } else { n - 1 };
            if n < 3 || k >= last {
                break;
            }
            let prev = k - 1;
            let next = (k + 1) % n;
            let (a, b, c) = (self.points[prev], self.points[k], self.points[next]);
            let straight = self.bulges[prev] == 0.0 && self.bulges[k] == 0.0;
            let len = (c.0 - a.0).hypot(c.1 - a.1);
            let along = ((b.0 - a.0) * (c.0 - a.0) + (b.1 - a.1) * (c.1 - a.1)) / len.max(1e-12);
            let off =
                ((c.0 - a.0) * (b.1 - a.1) - (c.1 - a.1) * (b.0 - a.0)).abs() / len.max(1e-12);
            let between = along > 0.0 && along < len;
            let same = (b.0 - a.0).hypot(b.1 - a.1) < SNAP;
            if straight && (same || (len > SNAP && between && off < STRAIGHT_TOLERANCE)) {
                self.points.remove(k);
                self.bulges.remove(k);
            } else {
                k += 1;
            }
        }
    }

    /// Donde cuatro o más vértices seguidos caen en una circunferencia, con
    /// ángulos parejos (`EVEN_STEPS`) y cuerdas que no se apartan de ella más
    /// de `ARC_SAGITTA`, sus tramos pasan a ser arcos de ella, si no salen de
    /// `bounds`.
    fn fit_arcs(&mut self, bounds: [f64; 4]) {
        let n = self.points.len();
        let segments = if self.closed { n } else { n - 1 };
        if segments < 3 {
            return;
        }
        let point = |i: usize| self.points[i % n];
        let mut i = 0;
        while i + 3 <= segments {
            if self.bulges[i] != 0.0 {
                i += 1;
                continue;
            }
            let mut best: Option<(usize, Point, f64)> = None;
            let mut j = i + 3;
            while j <= segments && (i..j).all(|s| self.bulges[s] == 0.0) {
                let (a, m, b) = (point(i), point((i + j) / 2), point(j));
                let Some((centre, radius)) = circle(a, m, b) else {
                    break;
                };
                if !(0.005..=40.0).contains(&radius) {
                    break;
                }
                let turn = |s: usize| {
                    let (p, q) = (point(s), point(s + 1));
                    let (up, uq) = (
                        (p.0 - centre.0, p.1 - centre.1),
                        (q.0 - centre.0, q.1 - centre.1),
                    );
                    (up.0 * uq.1 - up.1 * uq.0).atan2(up.0 * uq.0 + up.1 * uq.1)
                };
                let first = turn(i).signum();
                let steps: Vec<f64> = (i..j).map(|s| turn(s).abs()).collect();
                let widest = steps.iter().copied().fold(0.0, f64::max);
                let narrowest = steps.iter().copied().fold(f64::INFINITY, f64::min);
                let fits = (i..=j).all(|s| {
                    let p = point(s);
                    ((p.0 - centre.0).hypot(p.1 - centre.1) - radius).abs() <= ARC_TOLERANCE
                }) && (i..j).all(|s| {
                    let t = turn(s);
                    t.signum() == first && t.abs() <= 40f64.to_radians() && t.abs() > 1e-6
                }) && widest <= narrowest * EVEN_STEPS
                    && radius * (1.0 - (widest / 2.0).cos()) <= ARC_SAGITTA
                    && (i..j).all(|s| {
                        let extent = arc_extent(point(s), point(s + 1), (turn(s) / 4.0).tan());
                        within(extent, bounds)
                    });
                if !fits {
                    break;
                }
                best = Some((j, centre, radius));
                j += 1;
            }
            match best {
                Some((end, centre, _)) => {
                    for s in i..end {
                        let (p, q) = (point(s), point(s + 1));
                        let (up, uq) = (
                            (p.0 - centre.0, p.1 - centre.1),
                            (q.0 - centre.0, q.1 - centre.1),
                        );
                        let sweep = (up.0 * uq.1 - up.1 * uq.0).atan2(up.0 * uq.0 + up.1 * uq.1);
                        self.bulges[s] = (sweep / 4.0).tan();
                    }
                    i = end;
                }
                None => i += 1,
            }
        }
    }
}

/// La circunferencia por `a`, `b` y `c`: centro y radio (`None` si están en
/// línea).
fn circle(a: Point, b: Point, c: Point) -> Option<(Point, f64)> {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d.abs() < 1e-15 {
        return None;
    }
    let (a2, b2, c2) = (
        a.0 * a.0 + a.1 * a.1,
        b.0 * b.0 + b.1 * b.1,
        c.0 * c.0 + c.1 * c.1,
    );
    let ux = (a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d;
    let uy = (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d;
    Some(((ux, uy), (a.0 - ux).hypot(a.1 - uy)))
}

/// Los mismos tramos, con cada recta partida donde termina otro tramo sobre
/// ella (una T): así el que llega puede seguir por ella en una sola
/// polilínea. El dibujo no cambia.
fn split_at_ends(pieces: &[Piece]) -> Vec<Piece> {
    let cell = 0.05;
    let key = |p: Point| ((p.0 / cell).floor() as i64, (p.1 / cell).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (k, piece) in pieces.iter().enumerate() {
        if piece.bulge != 0.0 {
            continue;
        }
        let (lo, hi) = (
            key((piece.a.0.min(piece.b.0), piece.a.1.min(piece.b.1))),
            key((piece.a.0.max(piece.b.0), piece.a.1.max(piece.b.1))),
        );
        for i in lo.0..=hi.0 {
            for j in lo.1..=hi.1 {
                grid.entry((i, j)).or_default().push(k);
            }
        }
    }
    // Por recta, dónde se parte: el avance (0 a 1) y el extremo que llega.
    let mut cuts: Vec<Vec<(f64, Point)>> = vec![Vec::new(); pieces.len()];
    for piece in pieces {
        for end in [piece.a, piece.b] {
            for &k in grid.get(&key(end)).into_iter().flatten() {
                let Piece { a, b, .. } = pieces[k];
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let length = dx.hypot(dy);
                if length < 2.0 * SNAP {
                    continue;
                }
                let along = ((end.0 - a.0) * dx + (end.1 - a.1) * dy) / length;
                let off = ((end.0 - a.0) * dy - (end.1 - a.1) * dx).abs() / length;
                if off <= 2.0 * SNAP && along > SNAP && along < length - SNAP {
                    cuts[k].push((along / length, end));
                }
            }
        }
    }
    let mut out = Vec::with_capacity(pieces.len());
    for (piece, mut at) in pieces.iter().zip(cuts) {
        if at.is_empty() {
            out.push(*piece);
            continue;
        }
        at.sort_by(|x, y| x.0.total_cmp(&y.0));
        at.dedup_by(|x, y| (x.1 .0 - y.1 .0).hypot(x.1 .1 - y.1 .1) <= SNAP);
        let mut from = piece.a;
        for (_, point) in at {
            out.push(Piece::line(from, point));
            from = point;
        }
        out.push(Piece::line(from, piece.b));
    }
    out
}

/// Une los tramos que comparten un extremo en polilíneas: cada una sigue
/// mientras su punto lo comparten solo dos tramos; donde llegan más, siguen
/// de largo los pares que siguen más derecho (si doblan a lo más
/// `THROUGH_DEGREES`) y los demás terminan ahí.
fn link(pieces: &[Piece]) -> Vec<Chain> {
    let pieces = &split_at_ends(pieces);
    let mut nodes: Vec<Point> = Vec::new();
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let cell = 4.0 * SNAP;
    let mut node = |p: Point| -> usize {
        let key = ((p.0 / cell).floor() as i64, (p.1 / cell).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(list) = grid.get(&(key.0 + dx, key.1 + dy)) {
                    for &n in list {
                        let q = nodes[n];
                        if (q.0 - p.0).hypot(q.1 - p.1) <= SNAP {
                            return n;
                        }
                    }
                }
            }
        }
        nodes.push(p);
        grid.entry(key).or_default().push(nodes.len() - 1);
        nodes.len() - 1
    };
    let ends: Vec<(usize, usize)> = pieces.iter().map(|p| (node(p.a), node(p.b))).collect();
    // Un tramo igual a otro entre los mismos dos puntos (dos rectas, o dos
    // arcos del mismo lado) es el mismo trazo: va una vez.
    let mut seen: HashMap<(usize, usize, i64), usize> = HashMap::new();
    let mut used = vec![false; pieces.len()];
    for (k, &(a, b)) in ends.iter().enumerate() {
        let bulge = if a <= b {
            pieces[k].bulge
        } else {
            -pieces[k].bulge
        };
        let key = (a.min(b), a.max(b), (bulge * 1e6).round() as i64);
        if a == b || seen.insert(key, k).is_some() {
            used[k] = true;
        }
    }
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (k, &(a, b)) in ends.iter().enumerate() {
        if !used[k] {
            at[a].push(k);
            at[b].push(k);
        }
    }
    // La dirección con que el tramo `k` sale de su extremo en `node` (la
    // tangente de un arco).
    let leaving = |k: usize, node: usize| -> Point {
        let p = pieces[k];
        let (from, to, bulge) = if ends[k].0 == node {
            (p.a, p.b, p.bulge)
        } else {
            (p.b, p.a, -p.bulge)
        };
        let turn = -2.0 * bulge.atan();
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = dx.hypot(dy).max(1e-12);
        let (s, c) = turn.sin_cos();
        ((dx * c - dy * s) / length, (dx * s + dy * c) / length)
    };
    let cos_through = THROUGH_DEGREES.to_radians().cos();
    // El extremo del tramo `k` que está en `node`: 0 el inicial, 1 el final.
    let side = |k: usize, node: usize| usize::from(ends[k].0 != node);
    // Con qué tramo sigue cada uno por cada extremo: en un punto de dos, con
    // el otro; donde llegan más, los pares más derechos primero.
    let mut partner: Vec<[Option<usize>; 2]> = vec![[None, None]; pieces.len()];
    for (node, list) in at.iter().enumerate() {
        if let [i, j] = list[..] {
            partner[i][side(i, node)] = Some(j);
            partner[j][side(j, node)] = Some(i);
            continue;
        }
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (x, &i) in list.iter().enumerate() {
            for &j in &list[x + 1..] {
                let (a, b) = (leaving(i, node), leaving(j, node));
                // Los dos salen del punto: seguir derecho es 1.
                let straight = -(a.0 * b.0 + a.1 * b.1);
                if straight >= cos_through {
                    pairs.push((straight, i, j));
                }
            }
        }
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i, j) in pairs {
            if partner[i][side(i, node)].is_none() && partner[j][side(j, node)].is_none() {
                partner[i][side(i, node)] = Some(j);
                partner[j][side(j, node)] = Some(i);
            }
        }
    }
    // El tramo que sigue al `k` en `node`, si queda libre.
    let next = |used: &[bool], k: usize, node: usize| -> Option<usize> {
        partner[k][side(k, node)].filter(|&o| !used[o])
    };
    let mut out = Vec::new();
    for start in 0..pieces.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        // Hacia delante desde `b` y luego hacia atrás desde `a`.
        let mut forward: Vec<(usize, bool)> = vec![(start, true)];
        let mut tip = ends[start].1;
        let mut last = start;
        while let Some(k) = next(&used, last, tip) {
            used[k] = true;
            let ahead = ends[k].0 == tip;
            forward.push((k, ahead));
            tip = if ahead { ends[k].1 } else { ends[k].0 };
            last = k;
        }
        // Vuelve al inicio del primero, y sigue con él: un lazo.
        let closed =
            last != start && tip == ends[start].0 && partner[last][side(last, tip)] == Some(start);
        let mut backward: Vec<(usize, bool)> = Vec::new();
        if !closed {
            let mut tail = ends[start].0;
            let mut first = start;
            while let Some(k) = next(&used, first, tail) {
                used[k] = true;
                let ahead = ends[k].1 == tail;
                backward.push((k, ahead));
                tail = if ahead { ends[k].0 } else { ends[k].1 };
                first = k;
            }
        }
        backward.reverse();
        let order: Vec<(usize, bool)> = backward.into_iter().chain(forward).collect();
        let mut points = Vec::with_capacity(order.len() + 1);
        let mut bulges = Vec::with_capacity(order.len() + 1);
        for &(k, ahead) in &order {
            let p = pieces[k];
            let (from, bulge) = if ahead {
                (p.a, p.bulge)
            } else {
                (p.b, -p.bulge)
            };
            points.push(from);
            bulges.push(bulge);
        }
        if !closed {
            let &(k, ahead) = order.last().unwrap();
            let p = pieces[k];
            points.push(if ahead { p.b } else { p.a });
            bulges.push(0.0);
        }
        // Un lazo de dos puntos (una recta y un arco, o dos arcos) se parte
        // en la mitad de un arco: toda polilínea cerrada tiene tres o más.
        if closed && points.len() == 2 {
            let k = if bulges[0].abs() >= bulges[1].abs() {
                0
            } else {
                1
            };
            let (p, q, b) = (points[k], points[(k + 1) % 2], bulges[k]);
            let half = (b.atan() / 2.0).tan();
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let middle = (
                (p.0 + q.0) / 2.0 + dy * b / 2.0,
                (p.1 + q.1) / 2.0 - dx * b / 2.0,
            );
            points.insert(k + 1, middle);
            bulges[k] = half;
            bulges.insert(k + 1, half);
        }
        out.push(Chain {
            points,
            bulges,
            closed,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        library::builtin,
        model_3d::Face,
        side_view::{layout, side_view, SideView},
    };

    /// Centro, radio y barrido (antihorario +) del arco de `a` a `b` con
    /// `bulge`.
    fn arc_of(a: Point, b: Point, bulge: f64) -> (Point, f64, f64) {
        let sweep = 4.0 * bulge.atan();
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        // El punto medio del arco: a la derecha de la cuerda con bulge +.
        let middle = (
            (a.0 + b.0) / 2.0 + dy * bulge / 2.0,
            (a.1 + b.1) / 2.0 - dx * bulge / 2.0,
        );
        let (centre, radius) = circle(a, middle, b).expect("un arco no es recto");
        (centre, radius, sweep)
    }

    /// `n` + 1 puntos del arco de `a` a `b` con `bulge`.
    fn arc_points(a: Point, b: Point, bulge: f64, n: usize) -> Vec<Point> {
        let (c, r, sweep) = arc_of(a, b, bulge);
        let start = (a.1 - c.1).atan2(a.0 - c.0);
        (0..=n)
            .map(|k| {
                let t = start + sweep * k as f64 / n as f64;
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            })
            .collect()
    }

    fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let d2 = dx * dx + dy * dy;
        let t = if d2 > 0.0 {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / d2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    /// Los tramos de las polilíneas de `strokes`: (desde, hasta, bulge).
    fn segments(strokes: &[Stroke]) -> Vec<(Point, Point, f64)> {
        let mut out = Vec::new();
        for stroke in strokes {
            if let Stroke::Path { vertices, closed } = stroke {
                let n = vertices.len();
                for i in 0..if *closed { n } else { n - 1 } {
                    let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                    out.push(((a.0, a.1), (b.0, b.1), a.2));
                }
            }
        }
        out
    }

    /// Ningún arco se aparta más de 3 mm de las líneas del modelo que
    /// reemplaza (las de la misma vista toda en tramos rectos), ni pasa bajo
    /// el suelo: en toda la biblioteca.
    #[test]
    fn no_arc_leaves_its_source_lines_nor_goes_below_the_ground() {
        let mut bowing = 0;
        let mut beyond = Vec::new();
        for vehicle in builtin() {
            let Some(model) = VehicleModel::new(&vehicle) else {
                continue;
            };
            let placed = layout(&vehicle);
            let curved = project_with(&vehicle, &placed, &model, true);
            let straight = project_with(&vehicle, &placed, &model, false);
            let cell = 0.05;
            let key = |p: Point| ((p.0 / cell).floor() as i64, (p.1 / cell).floor() as i64);
            let mut grid: HashMap<(i64, i64), Vec<(Point, Point)>> = HashMap::new();
            for (a, b, bulge) in segments(&straight.strokes) {
                assert_eq!(bulge, 0.0, "{}: un arco sin arcos", vehicle.id);
                let (k0, k1) = (
                    key((a.0.min(b.0), a.1.min(b.1))),
                    key((a.0.max(b.0), a.1.max(b.1))),
                );
                for i in k0.0..=k1.0 {
                    for j in k0.1..=k1.1 {
                        grid.entry((i, j)).or_default().push((a, b));
                    }
                }
            }
            let nearest = |p: Point| {
                let k = key(p);
                let mut best = f64::INFINITY;
                for i in k.0 - 1..=k.0 + 1 {
                    for j in k.1 - 1..=k.1 + 1 {
                        for &(a, b) in grid.get(&(i, j)).into_iter().flatten() {
                            best = best.min(segment_distance(p, a, b));
                        }
                    }
                }
                best
            };
            for (a, b, bulge) in segments(&curved.strokes) {
                assert!(a.1 >= -1e-9 && b.1 >= -1e-9, "{}: {a:?}", vehicle.id);
                if bulge == 0.0 {
                    continue;
                }
                let points = arc_points(a, b, bulge, 32);
                let deviation = points.iter().map(|&p| nearest(p)).fold(0.0, f64::max);
                let lowest = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                if deviation > 0.01 {
                    bowing += 1;
                }
                if deviation > 3e-3 || lowest < -1e-6 {
                    beyond.push((vehicle.id.clone(), deviation, lowest));
                }
            }
        }
        eprintln!(
            "arcos a más de 10 mm de sus líneas: {bowing}; a más de 3 mm: {}",
            beyond.len()
        );
        assert!(
            beyond.is_empty(),
            "{} arcos: {:?}",
            beyond.len(),
            &beyond[..beyond.len().min(8)]
        );
    }

    /// La misma cuerda recta repetida (dos mallas o los dos costados) no es
    /// un anillo de la rueda aunque sus extremos queden a la misma distancia
    /// de su centro; tres cuerdas distintas de una circunferencia, sí.
    #[test]
    fn copies_of_one_straight_chord_do_not_make_a_ring() {
        let wheel = Wheel {
            centre: (0.0, 0.5),
            radius: 0.5,
        };
        let edge = |a: Point, b: Point, d: f64, face: u32| Edge {
            p: Point3 { u: a.0, v: a.1, d },
            q: Point3 { u: b.0, v: b.1, d },
            faces: [face, u32::MAX],
            outer: false,
        };
        // Un guardabarros recto sobre la rueda, simétrico respecto de su eje.
        let (a, b) = ((-0.2, 1.1), (0.2, 1.1));
        let copies = [edge(a, b, 1.0, 0), edge(a, b, 1.0, 1), edge(b, a, -1.0, 2)];
        let rings = Rings::new(&[wheel], &copies);
        assert!(rings.of_edge.iter().all(Option::is_none));
        // Tres lados seguidos de un polígono de 24 lados alrededor del centro.
        let at = |k: f64| {
            let t = k * TAU / 24.0;
            (0.3 * t.cos(), 0.5 + 0.3 * t.sin())
        };
        let sides: Vec<Edge> = (0..3)
            .map(|k| edge(at(f64::from(k)), at(f64::from(k) + 1.0), 1.0, k))
            .collect();
        let rings = Rings::new(&[wheel], &sides);
        assert!(rings.of_edge.iter().all(Option::is_some));
    }

    /// Donde una línea termina sobre otra que sigue derecho, la que sigue
    /// derecho pasa de largo en una sola polilínea y la otra termina ahí,
    /// aunque se empiece a unir por ella: si la siguiera la primera,
    /// enderezarla la montaría sobre la que sigue.
    #[test]
    fn a_straight_line_runs_through_where_another_ends() {
        let v = (1.0, 0.5);
        let w = (1.00026, 0.5 - 1.67e-5);
        let pieces = [
            Piece::line(v, w),
            Piece::line(w, (1.00026, 0.45)),
            Piece::line((0.988, 0.5), v),
            Piece::line(v, (1.4, 0.5)),
        ];
        let chains: Vec<Chain> = link(&pieces)
            .into_iter()
            .map(|c| c.simplified(true, [0.0, 0.0, 2.0, 1.0]))
            .collect();
        let through = chains.iter().any(|c| {
            let mut ends = [c.points[0], *c.points.last().unwrap()];
            ends.sort_by(|a, b| a.0.total_cmp(&b.0));
            c.points.len() == 2 && ends == [(0.988, 0.5), (1.4, 0.5)]
        });
        let points: Vec<&Vec<Point>> = chains.iter().map(|c| &c.points).collect();
        assert!(through, "{points:?}");
    }

    /// Dos tramos diminutos que salen del mismo punto casi juntos (a 20 µm
    /// en su otro extremo) son la misma línea aunque su ángulo difiera en
    /// tres grados: queda uno, y la línea sigue de un extremo al otro en una
    /// sola polilínea. (De una pickup de la biblioteca.)
    #[test]
    fn a_tiny_fork_is_one_line() {
        let u = (2.5680959938162533, 1.58839486755674);
        let q = (2.5681256897515627, 1.4877942921614447);
        let spur = (2.568124922582459, 1.4874449011359712);
        let a = (2.5681058298450177, 1.4874449004580708);
        let b = (2.5681142865325497, 1.249266377598006);
        let kept = merge_doubles(vec![(u, q), (q, spur), (q, a), (a, b)]);
        assert_eq!(kept.len(), 3, "{kept:?}");
        let pieces: Vec<Piece> = kept.iter().map(|&(p, q)| Piece::line(p, q)).collect();
        assert_eq!(link(&pieces).len(), 1);
    }

    /// Un lado de cierre diminuto se quita sin correr los bulges de los
    /// demás: cada lado que queda conserva el suyo.
    #[test]
    fn a_tiny_closing_side_keeps_the_bulges_of_the_others() {
        let mut chain = Chain {
            points: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 5e-5)],
            bulges: vec![0.1, 0.2, 0.3, 0.4, 0.0],
            closed: true,
        };
        chain.drop_tiny();
        assert_eq!(chain.points.len(), 4);
        let side = |p: Point, q: Point| {
            (0..4)
                .find(|&k| chain.points[k] == p && chain.points[(k + 1) % 4] == q)
                .map(|k| chain.bulges[k])
        };
        assert_eq!(side((0.0, 0.0), (1.0, 0.0)), Some(0.1));
        assert_eq!(side((1.0, 0.0), (1.0, 1.0)), Some(0.2));
        assert_eq!(side((1.0, 1.0), (0.0, 1.0)), Some(0.3));
        // El que llegaba al lado diminuto cierra la polilínea con su bulge.
        assert_eq!(side((0.0, 1.0), (0.0, 0.0)), Some(0.4));
    }

    /// Un arco de una rueda o de su paso que tiene vacío a un lado es parte
    /// del contorno, como un tramo recto: el contorno grueso no se corta en
    /// los pasos de rueda. El contorno lo repasa con un arco de su mismo
    /// centro y radio que pasa por su punto medio.
    #[test]
    fn ring_arcs_with_nothing_beside_them_are_outline() {
        let mut open_arcs = 0;
        for vehicle in builtin() {
            let Some(model) = VehicleModel::new(&vehicle) else {
                continue;
            };
            let placed = layout(&vehicle);
            let drawing = project(&vehicle, &placed, &model);
            let mut covers = Vec::new();
            for (k, (mesh, pts)) in view_meshes(&placed, &model).into_iter().enumerate() {
                mesh_covers(&mesh, &pts, k as u32, &mut covers);
            }
            let filled = |p: Point| {
                covers.iter().any(|c| {
                    (0..3).all(|k| {
                        let (e0, e1) = (c.corners[k], c.corners[(k + 1) % 3]);
                        (e1.0 - e0.0) * (p.1 - e0.1) - (e1.1 - e0.1) * (p.0 - e0.0) > 0.0
                    })
                })
            };
            let wheels: Vec<Point> = drawing
                .strokes
                .iter()
                .filter_map(|s| match *s {
                    Stroke::Circle { center, .. } => Some(center),
                    Stroke::Path { .. } => None,
                })
                .collect();
            let outline = segments(&drawing.outline);
            for stroke in &drawing.strokes {
                for (a, b, bulge) in segments(std::slice::from_ref(stroke)) {
                    if bulge == 0.0 {
                        continue;
                    }
                    let (c, _, sweep) = arc_of(a, b, bulge);
                    if !wheels.iter().any(|w| (w.0 - c.0).hypot(w.1 - c.1) < 1e-6) {
                        continue;
                    }
                    let middle = (a.1 - c.1).atan2(a.0 - c.0) + sweep / 2.0;
                    let r = (a.0 - c.0).hypot(a.1 - c.1);
                    let probe =
                        |dr: f64| (c.0 + (r + dr) * middle.cos(), c.1 + (r + dr) * middle.sin());
                    if filled(probe(SIDE_PROBE)) && filled(probe(-SIDE_PROBE)) {
                        continue;
                    }
                    open_arcs += 1;
                    let traced = outline.iter().any(|&(p, q, bulge)| {
                        if bulge == 0.0 {
                            return false;
                        }
                        let (centre, radius, sweep) = arc_of(p, q, bulge);
                        (centre.0 - c.0).hypot(centre.1 - c.1) < 1e-3
                            && (radius - r).abs() < 1e-3
                            && sweeps_over((p.1 - centre.1).atan2(p.0 - centre.0), sweep, middle)
                    });
                    assert!(
                        traced,
                        "{}: el arco {a:?}-{b:?} tiene vacío al lado y no es contorno",
                        vehicle.id
                    );
                }
            }
        }
        assert!(open_arcs > 0);
    }

    fn vehicle(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    /// Los vértices de todas las polilíneas del perfil.
    fn points(view: &SideView) -> Vec<(f64, f64)> {
        view.strokes
            .iter()
            .flat_map(|s| match s {
                Stroke::Path { vertices, .. } => vertices.iter().map(|&(x, y, _)| (x, y)).collect(),
                Stroke::Circle { .. } => Vec::new(),
            })
            .collect()
    }

    /// Centro y radio de cada neumático: el círculo que apoya en el suelo.
    fn tyres(view: &SideView) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = view
            .strokes
            .iter()
            .filter_map(|s| match *s {
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } if (y - radius).abs() < 1e-9 => Some((x, radius)),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    fn has(points: &[(f64, f64)], p: (f64, f64)) -> bool {
        points
            .iter()
            .any(|q| (q.0 - p.0).abs() < 1e-6 && (q.1 - p.1).abs() < 1e-6)
    }

    /// El perfil del Manitou MT 625 H sigue las cotas de su modelo 3D: la
    /// baliza llega al alto publicado (2,054 m) sobre el techo de la
    /// cabina, a 1,920 m; las horquillas de 1,200 m apoyan en el suelo desde
    /// la punta, con el talón hasta 1,245 m; y las dos ruedas 12-16.5
    /// apoyan bajo los ejes de la ficha.
    #[test]
    fn the_telehandler_profile_follows_its_3d_model() {
        let view = side_view(&vehicle("ficha-manipulador-manitou-mt-625-h"));
        assert!((view.height - 2.054).abs() < 1e-9, "{}", view.height);
        let p = points(&view);
        assert!(has(&p, (0.0, 0.0)) && has(&p, (1.245, 0.0)) && has(&p, (1.2, 0.045)));
        let roof = p
            .iter()
            .filter(|q| (2.6..3.53).contains(&q.0))
            .map(|q| q.1)
            .fold(0.0, f64::max);
        assert!((roof - 1.920).abs() < 0.004, "techo {roof}");
        let t = tyres(&view);
        assert_eq!(t.len(), 2);
        for (&(x, r), axle) in t.iter().zip([2.191, 4.491]) {
            assert!(
                (x - axle).abs() < 1e-9 && (r - 0.4155).abs() < 1e-9,
                "{x} {r}"
            );
        }
    }

    /// El Kenworth T880 llega a su alto publicado, 3,815 m, con la punta de
    /// su chimenea vertical, la cota de la vista lateral del libro de
    /// carroceros de Kenworth: el perfil del conjunto con la cama baja y el
    /// del tracto solo dan ese alto, y su modelo 3D llega a él sin pasarlo.
    #[test]
    fn the_kenworth_reaches_its_published_height_with_its_exhaust_stack() {
        let full = vehicle("ficha-camabaja-tracto-fontaine-55t");
        let published = full.units[0].height.as_ref().unwrap().metres;
        assert!((published - 3.815).abs() < 1e-9, "{published}");
        for v in [full.clone(), full.without_trailers().unwrap()] {
            let view = side_view(&v);
            assert!(
                (view.height - published).abs() < 1e-9,
                "{}: {}",
                v.id,
                view.height
            );
            let top = crate::model_3d::VehicleModel::aligned(&v)
                .unwrap()
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|p| p[2])
                .fold(f64::NEG_INFINITY, f64::max);
            assert!((top - published).abs() < 1e-8, "{}: 3D {top}", v.id);
        }
    }

    /// La diagonal por la que dobla una cara que no es plana se dibuja donde es
    /// contorno, sin vehículo al otro lado, y no delante de una pared.
    #[test]
    fn a_folded_face_shows_its_diagonal_only_on_the_outline() {
        let v = vehicle("aashto-su-9");
        let placed = layout(&v);
        let drawn = |wall: bool| -> f64 {
            // La diagonal 0–2, vertical, con los otros dos puntos a un mismo lado.
            let (foot, top) = ([0.0, 1.0, 1.0], [0.0, 1.0, 2.0]);
            let mut vertices = vec![foot, [0.5, 1.2, 1.0], top, [0.5, 0.8, 2.0]];
            let mut faces = vec![Face::quad([0, 1, 2, 3])];
            if wall {
                let corner = |x: f64, z: f64| [x, 0.0, z];
                vertices.extend([corner(-1.0, 0.5), corner(1.0, 0.5)]);
                vertices.extend([corner(1.0, 2.5), corner(-1.0, 2.5)]);
                faces.push(Face::quad([4, 5, 6, 7]));
            }
            let mut model = VehicleModel::new(&v).unwrap();
            model.units = vec![vec![Mesh {
                rgb: [9, 9, 9],
                vertices,
                faces,
            }]];
            let u = view_meshes(&placed, &model)[0].1[0].u;
            let on = |p: &Point| (p.0 - u).abs() < 1e-6;
            let strokes = segments(&project_with(&v, &placed, &model, false).strokes);
            let along = strokes.iter().filter(|(a, b, _)| on(a) && on(b));
            along.map(|(a, b, _)| (a.1 - b.1).abs()).sum()
        };
        assert!((drawn(false) - 1.0).abs() < 1e-6);
        assert_eq!(drawn(true), 0.0);
    }

    /// La caja del T3-S3 del DG-2018 se ve cerrada por delante y por detrás:
    /// sus dos cantos, de 2,72 m, se dibujan enteros. Tapa su costura la chapa
    /// nervada, y el contorno pasa por la diagonal de caras que no son planas.
    #[test]
    fn a_corrugated_box_is_closed_at_both_ends() {
        let v = vehicle("dg2018-t3s3");
        let trailer = &layout(&v)[1];
        let strokes = segments(&side_view(&v).strokes);
        for end in [trailer.front, trailer.front + trailer.unit.length] {
            let edge = strokes
                .iter()
                .filter(|(a, b, _)| [a, b].iter().all(|p| (p.0 - end).abs() < 0.01 && p.1 > 1.2));
            let mut spans: Vec<(f64, f64)> =
                edge.map(|(a, b, _)| (a.1.min(b.1), a.1.max(b.1))).collect();
            let drawn: f64 = union(&mut spans).iter().map(|(a, b)| b - a).sum();
            assert!(drawn > 2.7, "x = {end:.2} m: {drawn:.2} m");
        }
    }

    /// El perfil de la cama baja Fontaine sigue a su modelo 3D: tras el
    /// tracto nada pasa del alto publicado de la cama baja (2,032 m, la caja
    /// hidráulica sobre el cuello); la cama queda a 22" (0,559 m) y el puente
    /// trasero a 41" (1,041 m), sin las rampas que se alzaban sobre la cola;
    /// y las tres ruedas del trídem, de 0,96 m, apoyan bajo sus ejes.
    #[test]
    fn the_lowboy_profile_follows_its_3d_model() {
        let v = vehicle("ficha-camabaja-tracto-fontaine-55t");
        let placed = crate::side_view::layout(&v);
        let (tractor, trailer) = (&placed[0], &placed[1]);
        let view = side_view(&v);
        let p = points(&view);
        let highest = |from: f64| {
            p.iter()
                .filter(|q| q.0 > from)
                .map(|q| q.1)
                .fold(0.0, f64::max)
        };
        let behind = tractor.front + tractor.unit.length;
        assert!(
            (highest(behind) - 2.032).abs() < 1e-9,
            "{}",
            highest(behind)
        );
        let bridge = highest(trailer.front + 11.98);
        assert!((bridge - 1.041).abs() < 1e-3, "puente {bridge}");
        assert!(has(&p, (trailer.front + 0.229 * 15.85, 0.2751 * 2.032)));
        let wheels: Vec<_> = tyres(&view).into_iter().filter(|t| t.0 > behind).collect();
        let axles = trailer.drawing_axles();
        assert_eq!(wheels.len(), axles.len());
        for ((x, r), axle) in wheels.into_iter().zip(axles) {
            assert!(
                (x - axle).abs() < 1e-9 && (r - 0.48).abs() < 1e-9,
                "{x} {r}"
            );
        }
    }

    /// El perfil del Scooptram ST14 sigue a su modelo 3D: el techo de la
    /// cabina al alto publicado (2,550 m); el balde en acarreo con su frente
    /// en x = 0 a 1,925 m y su fondo a 0,29 m; el capó trasero a 1,960 m; y
    /// los neumáticos lisos de 1,798 m bajo los ejes de la ficha.
    #[test]
    fn the_underground_loader_profile_follows_its_3d_model() {
        let view = side_view(&vehicle("ficha-minero-epiroc-st14"));
        assert!((view.height - 2.55).abs() < 1e-9, "{}", view.height);
        let p = points(&view);
        assert!(has(&p, (0.0, 1.925)) && has(&p, (10.07, 1.96)));
        let floor = p
            .iter()
            .filter(|q| q.0 < 2.5)
            .map(|q| q.1)
            .fold(f64::INFINITY, f64::min);
        assert!((floor - 0.292).abs() < 0.01, "fondo del balde {floor}");
        let t = tyres(&view);
        assert_eq!(t.len(), 2);
        for (&(x, r), axle) in t.iter().zip([3.585, 7.440]) {
            assert!(
                (x - axle).abs() < 1e-9 && (r - 0.899).abs() < 1e-9,
                "{x} {r}"
            );
        }
    }

    /// El perfil de la Swingo 200+ dibuja sus dos cepillos como en su modelo
    /// 3D: conos de cerdas de 0,850 m con las puntas a 0,05 m del suelo, el
    /// derecho desde el frente (x = 0) y el izquierdo, más cercano, desde
    /// 0,30 m; la tapa de la tolva llega en punta a la cola y al alto
    /// publicado, y las ruedas 225/70 R15 apoyan bajo los ejes de la ficha.
    #[test]
    fn the_sweeper_profile_draws_its_two_brushes() {
        let view = side_view(&vehicle("ficha-barredora-schmidt-swingo-200"));
        assert!((view.height - 1.99).abs() < 1e-9, "{}", view.height);
        let p = points(&view);
        for corner in [(0.0, 0.05), (0.30, 0.05), (1.15, 0.05), (4.58, 1.99)] {
            assert!(has(&p, corner), "{corner:?}");
        }
        let t = tyres(&view);
        assert_eq!(t.len(), 2);
        for (&(x, r), axle) in t.iter().zip([1.627, 3.447]) {
            assert!(
                (x - axle).abs() < 1e-9 && (r - 0.348).abs() < 1e-9,
                "{x} {r}"
            );
        }
    }
}
