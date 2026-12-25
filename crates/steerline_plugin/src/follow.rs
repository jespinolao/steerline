//! `STLN FOLLOW`: el vehículo actual recorre una línea ya dibujada (una
//! línea, un arco, una polilínea, una spline o una alineación civil), con el
//! centro de su eje delantero sobre ella, desde el extremo más cercano al clic
//! hasta el otro.
//!
//! La línea entra entera, por larga que sea, en un clic que la recorre
//! (`Steering::Line`), como su rastro. Lo que queda es una trayectoria como las demás: se continúa, se
//! simula, cambia de vehículo y lleva sus modelos 3D. No guarda de qué objeto
//! salió: si la línea cambia, se sigue de nuevo.

use std::collections::HashSet;
use std::f64::consts::{PI, TAU};

use codec::{EntityType, Handle};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef};
use steerline_engine::free::Steering;
use steerline_engine::line;
use steerline_engine::path::{Click, Pose};
use steerline_engine::pursuit::MIN_STEP;
use steerline_engine::simulation::SimulationOptions;
use steerline_engine::Vehicle;

use crate::curves::{between, civil_alignment, courses, length, smooth, Course, Point, Run};
use crate::doc::Doc;
use crate::drive::DEFAULT_FRAME_EVERY;
use crate::edit::{asking, Change};
use crate::geometry;
use crate::mailbox::Ticket;
use crate::store::{self, Trajectory};

/// La separación (m) de los puntos con que se recorre una curva.
const FINE: f64 = 0.01;
/// Cada cuántos metros va un punto del rastro de un clic.
const EVERY: f64 = MIN_STEP;
/// Cuánto (m) pasa a lo más de un vértice de la línea el arco que lo redondea
/// (`rounded`).
const ROUNDS: f64 = 0.05;
/// A cuántos metros uno del otro los dos extremos de una línea son el mismo
/// punto, y la línea se cierra.
const MEETS: f64 = 0.001;
/// Cuánto (rad) se puede desviar el comienzo de una línea del rumbo de su
/// primer medio metro: más es un tramo diminuto que no cuenta (`departure`).
const STRAY_START: f64 = 0.25;
/// El largo máximo (km) de una línea para un vehículo de una unidad
/// (`longest`).
pub const MAX_KM: f64 = 12.0;

/// Si el vehículo puede seguir el objeto `entity`: una línea, un arco, una
/// polilínea, una spline o una alineación civil. De lo que dibuja Steerline,
/// solo el recorrido de una trayectoria, que queda encima de la línea que se
/// siguió.
fn is_line(entity: &EntityType) -> bool {
    let line = matches!(
        entity,
        EntityType::Line(_)
            | EntityType::Arc(_)
            | EntityType::LwPolyline(_)
            | EntityType::Polyline(_)
            | EntityType::Polyline2D(_)
            | EntityType::Polyline3D(_)
            | EntityType::Spline(_)
    ) || civil_alignment(entity).is_some();
    let own_path = match entity {
        EntityType::LwPolyline(p) => !p.is_closed && p.common.layer == crate::draw::LAYER_PATH,
        _ => false,
    };
    line && (own_path || store::id_of(entity).is_none())
}

impl Course {
    /// El mismo camino, corrido `by`.
    fn moved(mut self, by: Point) -> Course {
        for p in &mut self.run.points {
            *p = [p[0] + by[0], p[1] + by[1]];
        }
        self
    }

    /// El punto del camino más cercano a `near`: su tramo, él mismo, a cuánto
    /// queda y el vector del tramo.
    fn nearest(&self, near: Point) -> Option<(usize, Point, f64, Point)> {
        self.run
            .points
            .windows(2)
            .enumerate()
            .filter_map(|(i, w)| {
                let v = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                let size = v[0] * v[0] + v[1] * v[1];
                if size <= 0.0 {
                    return None;
                }
                let t = ((near[0] - w[0][0]) * v[0] + (near[1] - w[0][1]) * v[1]) / size;
                let t = t.clamp(0.0, 1.0);
                let at = [w[0][0] + v[0] * t, w[0][1] + v[1] * t];
                Some((i, at, between(near, at), v))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// El camino desde donde quedó el clic `near`: desde el extremo más
    /// cercano a él a lo largo del camino o, si se cierra, desde él mismo, en
    /// el sentido en que se dibujó. También se cierra uno cuyos extremos están a
    /// menos de `meets`, aunque el objeto no lo diga.
    fn starting_near(self, near: Point, meets: f64) -> Course {
        let Some((i, at, _, v)) = self.nearest(near) else {
            return self;
        };
        let points = &self.run.points;
        let ends = between(points[0], points[points.len() - 1]);
        if self.closed || (ends <= meets && length(points) > 2.0 * meets) {
            return self.lap_from(i, at, v);
        }
        let before = length(&points[..=i]) + between(points[i], at);
        if before <= length(points) / 2.0 {
            return self;
        }
        let back = |v: Point| [-v[0], -v[1]];
        Course {
            run: Run {
                points: points.iter().rev().copied().collect(),
                leaves: back(self.run.arrives),
                arrives: back(self.run.leaves),
            },
            closed: false,
        }
    }

    /// La vuelta de un camino cerrado desde `at`, un punto de su tramo `i`, de
    /// dirección `v`.
    fn lap_from(&self, i: usize, at: Point, v: Point) -> Course {
        let points = &self.run.points;
        let size = v[0].hypot(v[1]);
        let along = [v[0] / size, v[1] / size];
        let mut turned = vec![at];
        turned.extend(&points[i + 1..]);
        turned.extend(&points[1..=i]);
        turned.push(at);
        Course {
            run: Run {
                points: turned,
                leaves: along,
                arrives: along,
            },
            closed: true,
        }
    }

    /// El camino cerrado, desde donde `vehicle` alcanza a tomar su primer giro:
    /// si el comienzo quedó tan cerca de él que el arco no cabe
    /// (`line::short_of_a_turn`), desde lo que falta más atrás. Igual si no cabe
    /// en la vuelta, como en una más chica que su círculo de giro.
    fn with_room(self, vehicle: &Vehicle, meters_per_unit: f64) -> Course {
        if !self.closed {
            return self;
        }
        let total = length(&self.run.points);
        let mut back = 0.0;
        let mut lap = self.clone();
        // Más atrás, el giro que sigue puede ser otro: se mira de nuevo.
        for _ in 0..8 {
            let near: Vec<Click> = lap
                .run
                .points
                .iter()
                .map(|p| meters(*p, meters_per_unit))
                .collect();
            let short = line::short_of_a_turn(vehicle, &near) / meters_per_unit;
            if short <= 0.0 {
                return lap;
            }
            back += short;
            let Some((i, at, v)) = self.behind(back).filter(|_| back < total / 2.0) else {
                break;
            };
            lap = self.lap_from(i, at, v);
        }
        self
    }

    /// El punto del camino a `back` de su final, con su tramo y la dirección de
    /// este.
    fn behind(&self, back: f64) -> Option<(usize, Point, Point)> {
        let mut left = back;
        for (i, w) in self.run.points.windows(2).enumerate().rev() {
            let (v, size) = ([w[1][0] - w[0][0], w[1][1] - w[0][1]], between(w[0], w[1]));
            if size > 0.0 && left <= size {
                let t = 1.0 - left / size;
                return Some((i, [w[0][0] + v[0] * t, w[0][1] + v[1] * t], v));
            }
            left -= size;
        }
        None
    }
}

/// El punto `p` (unidades del dibujo), en metros.
fn meters(p: Point, meters_per_unit: f64) -> Click {
    Click {
        x: p[0] * meters_per_unit,
        y: p[1] * meters_per_unit,
    }
}

/// El largo máximo (km) de la línea que sigue `vehicle`. El cálculo de la huella
/// crece con las unidades, y OCS cierra un complemento que lo hace esperar 30 s,
/// o 2 s en una vista previa.
fn longest(vehicle: &Vehicle) -> f64 {
    (MAX_KM / vehicle.units.len().max(1) as f64).floor()
}

/// Por qué `vehicle` no puede seguir una línea de `metres`, si es muy larga.
fn too_long(vehicle: &Vehicle, metres: f64) -> Option<String> {
    // Como se escribe, con un decimal: el error no dice «12,0» de un máximo de 12.
    let km = (metres / 100.0).round() / 10.0;
    let most = longest(vehicle);
    (km > most).then(|| {
        tr!(
            "follow",
            "too-long",
            length = crate::i18n::fixed(km, 1),
            max = crate::i18n::fixed(most, 0)
        )
    })
}

/// Por qué no se acepta `t` si las líneas que sigue ya no son las que eran: una
/// que quedó muy larga para su vehículo, o que él no puede seguir y saldría de
/// ella. `dropped` son los pasos que `geometry::settle_from` deja fuera.
pub fn broken(t: &Trajectory, dropped: &[(usize, &'static str)]) -> Option<String> {
    let line = |i: usize| t.steering.get(i) == Some(&Steering::Line);
    let mut from = Click {
        x: t.start.x,
        y: t.start.y,
    };
    let mut metres = 0.0;
    for (i, &click) in t.clicks.iter().enumerate() {
        let trail = geometry::trail_of(&t.trails, i).iter().copied();
        for p in trail.chain([click]) {
            if line(i) {
                metres += (p.x - from.x).hypot(p.y - from.y);
            }
            from = p;
        }
    }
    let lost = dropped.iter().any(|&(i, _)| line(i));
    too_long(&t.vehicle, metres).or_else(|| lost.then(cannot_follow))
}

/// El camino de `all` que pasa más cerca de `near`.
fn closest(all: Vec<Course>, near: Point) -> Option<Course> {
    let far = |c: &Course| c.nearest(near).map_or(f64::MAX, |n| n.2);
    all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// La línea que ya sigue la trayectoria `t`, en las unidades del dibujo: la de
/// sus clics, si todos la recorren (`Steering::Line`).
fn followed(t: &Trajectory) -> Option<Course> {
    if t.clicks.is_empty() || t.steering != vec![Steering::Line; t.clicks.len()] {
        return None;
    }
    let start = Click {
        x: t.start.x,
        y: t.start.y,
    };
    let points = std::iter::once(start)
        .chain(t.clicks.iter().enumerate().flat_map(|(i, &click)| {
            let trail = geometry::trail_of(&t.trails, i).iter().copied();
            trail.chain([click])
        }))
        .map(|c| [c.x / t.meters_per_unit, c.y / t.meters_per_unit])
        .collect();
    let end = t.clicks[t.clicks.len() - 1];
    let gap = (end.x - t.start.x).hypot(end.y - t.start.y);
    Some(Course {
        run: Run {
            leaves: [t.start.heading.cos(), t.start.heading.sin()],
            ..smooth(points)?
        },
        // `departure` deja fuera hasta medio metro del comienzo de una cerrada.
        closed: gap <= 2.0 * EVERY + MEETS,
    })
}

/// Cuánto corrió OCS el recorrido `entity` (COPY o MOVE) desde donde Steerline
/// dibujó el de `t`, en unidades del dibujo. `None` si no es ese recorrido, corrido
/// entero: uno que OCS giró, escaló o reflejó, o el de una trayectoria que cambió
/// después de la copia, no vale por la línea de su registro.
fn shift(entity: &EntityType, t: &Trajectory) -> Option<Point> {
    let EntityType::LwPolyline(p) = entity else {
        return None;
    };
    let k = t.meters_per_unit;
    let drawn = geometry::path_polyline(&geometry::trajectory_path(t));
    let off = |(i, v): (usize, &codec::entities::LwVertex)| {
        let d = drawn.get(i)?;
        Some([v.location.x - d.0 / k, v.location.y - d.1 / k])
    };
    let first = off((0, p.vertices.first()?))?;
    let whole = p.vertices.len() == drawn.len()
        && p.vertices
            .iter()
            .enumerate()
            .all(|v| off(v).is_some_and(|o| between(o, first) * k <= MEETS));
    whole.then_some(first)
}

/// `points` (m) con sus vértices redondeados: en cada uno, el arco más abierto
/// que no pasa a más de `ROUNDS` m de él ni sale antes del medio de sus dos
/// tramos. Una curva dibujada con rectos cortos vuelve a ser una curva; si no,
/// el vehículo giraría de golpe en cada vértice, y su perfil de velocidad
/// frenaría en todos. Una esquina viva queda como está.
fn rounded(points: &[Click]) -> Vec<Click> {
    let to = |a: Click, b: Click| (b.y - a.y).atan2(b.x - a.x);
    let size = |a: Click, b: Click| (b.x - a.x).hypot(b.y - a.y);
    let mut out = Vec::with_capacity(points.len());
    out.extend(points.first());
    for w in points.windows(3) {
        let (a, b, c) = (w[0], w[1], w[2]);
        let turn = wrap(to(b, c) - to(a, b));
        let half = turn.abs() / 2.0;
        // Del vértice a donde el arco toca los tramos.
        let widest = ROUNDS * half.tan() / (1.0 / half.cos() - 1.0);
        let leg = widest.min(size(a, b).min(size(b, c)) / 2.0);
        if turn.abs() < 1e-6 || leg < EVERY / 2.0 {
            out.push(b);
            continue;
        }
        let radius = leg / half.tan();
        let n = (radius * turn.abs() / EVERY).ceil().max(1.0);
        let (sin, cos) = to(a, b).sin_cos();
        let mut at = Click {
            x: b.x - leg * cos,
            y: b.y - leg * sin,
        };
        out.push(at);
        let (each, chord) = (turn / n, 2.0 * radius * (turn.abs() / n / 2.0).sin());
        for k in 0..n as usize {
            let (sin, cos) = (to(a, b) + each * (k as f64 + 0.5)).sin_cos();
            at = Click {
                x: at.x + chord * cos,
                y: at.y + chord * sin,
            };
            out.push(at);
        }
    }
    out.extend(points.last());
    out
}

/// El rastro del clic que recorre `points` (m) hasta su final: los puntos de en
/// medio, a `EVERY` uno del otro.
fn trail(points: &[Click]) -> Vec<Click> {
    let size = |w: &[Click]| (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
    let total: f64 = points.windows(2).map(size).sum();
    let n = (total / EVERY).floor().max(1.0);
    let (mut out, mut k, mut done) = (Vec::with_capacity(n as usize), 1.0, 0.0);
    for w in points.windows(2) {
        let long = size(w);
        while k < n && total * k / n <= done + long {
            let t = (total * k / n - done) / long;
            out.push(Click {
                x: w[0].x + (w[1].x - w[0].x) * t,
                y: w[0].y + (w[1].y - w[0].y) * t,
            });
            k += 1.0;
        }
        done += long;
    }
    out
}

/// Un ángulo (rad) entre −π y π.
fn wrap(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// De dónde y con qué rumbo parte el vehículo en la línea de `course`, que
/// empieza en `start` y sigue por `trail` (m), a `EVERY` uno del otro, y cuántos
/// de esos puntos quedan atrás. Parte del comienzo, con la dirección con que
/// sale la línea; si lo primero es un tramo diminuto que se desvía de lo que
/// sigue, como los que dejan dos polilíneas mal unidas, ese tramo no cuenta:
/// parte medio metro más adelante.
fn departure(course: &Course, start: Click, trail: &[Click]) -> (Pose, usize) {
    let leaves = course.run.leaves[1].atan2(course.run.leaves[0]);
    let to = |a: Click, b: Click| (b.y - a.y).atan2(b.x - a.x);
    let (at, heading, behind) = match *trail {
        [_, half, next, after, ..]
            if wrap(to(half, next) - leaves).abs() > STRAY_START
                && wrap(to(next, after) - to(half, next)).abs() <= STRAY_START =>
        {
            (half, to(half, next), 2)
        }
        _ => (start, leaves, 0),
    };
    let pose = Pose {
        x: at.x,
        y: at.y,
        heading,
    };
    (pose, behind)
}

/// La trayectoria de `vehicle` por el objeto `line` de `doc`, desde su extremo
/// más cercano a `near` (unidades del dibujo). El recorrido de una trayectoria
/// que ya sigue una línea, que queda encima de ella, vale por la línea.
pub fn trajectory<D: Doc + ?Sized>(
    doc: &D,
    line: Handle,
    near: [f64; 3],
    vehicle: Vehicle,
) -> Result<Trajectory, String> {
    let meters_per_unit = crate::units::for_new_trajectory(doc);
    let near = [near[0], near[1]];
    let entity = doc
        .document()
        .get_entity(line)
        .filter(|entity| is_line(entity))
        .ok_or_else(not_a_line)?;
    let own = store::id_of(entity)
        .and_then(|id| store::load(doc, &id).ok())
        .and_then(|t| Some(followed(&t)?.moved(shift(entity, &t)?)));
    let measured = |fine: f64| {
        let course = match &own {
            Some(course) => Some(course.clone()),
            None => closest(courses(entity, fine), near),
        }
        .ok_or_else(not_a_line)?;
        match too_long(&vehicle, length(&course.run.points) * meters_per_unit) {
            Some(why) => Err(why),
            None => Ok(course),
        }
    };
    // Primero a grandes rasgos: una línea desmedida, como la de un plano en
    // milímetros leído en metros, no se alcanza a dividir en puntos.
    measured(f64::INFINITY)?;
    let course = measured(FINE / meters_per_unit)?
        .starting_near(near, MEETS / meters_per_unit)
        .with_room(&vehicle, meters_per_unit);
    let points = course.run.points.iter();
    let points: Vec<Click> = points.map(|p| meters(*p, meters_per_unit)).collect();
    let points = rounded(&points);
    let mut trail = trail(&points);
    let (start, behind) = departure(&course, points[0], &trail);
    trail.drain(..behind);
    let (step, trails) = ((points[points.len() - 1], Steering::Line), vec![trail]);
    let settled = geometry::settle_from(&vehicle, start, 0.0, &[step], &trails);
    if !settled.dropped.is_empty() {
        return Err(cannot_follow());
    }
    Ok(Trajectory {
        id: String::new(),
        version: store::FORMAT_VERSION,
        vehicle,
        meters_per_unit,
        start,
        clicks: vec![step.0],
        steering: vec![step.1],
        nodes: Vec::new(),
        trails,
        frame_every: DEFAULT_FRAME_EVERY,
        entities: Vec::new(),
        stamp: None,
        template: None,
        simulation: None,
        simulation_options: SimulationOptions::default(),
        profile: None,
        initial_units: Vec::new(),
        model_3d: false,
        uncoupled_at: None,
        clearance: None,
    })
}

fn not_a_line() -> String {
    tr!("follow", "not-a-line")
}

fn cannot_follow() -> String {
    tr!("follow", "cannot-follow")
}

/// `STLN FOLLOW`: elegir la línea que recorre el vehículo actual.
pub struct Follow {
    /// Los objetos del dibujo que el vehículo puede seguir.
    lines: HashSet<Handle>,
    vehicle: Vehicle,
    note: Option<String>,
    ticket: Ticket<Change>,
}

impl Follow {
    /// Las líneas del dibujo se anotan ahora, porque al elegir una el comando
    /// ya no tiene el dibujo a mano.
    pub fn start<D: Doc + ?Sized>(doc: &D, vehicle: Vehicle, ticket: Ticket<Change>) -> Follow {
        Follow {
            lines: doc
                .document()
                .entities()
                .filter(|entity| is_line(entity))
                .map(|entity| entity.common().handle)
                .collect(),
            vehicle,
            note: None,
            ticket,
        }
    }
}

impl InteractiveCommand for Follow {
    fn prompt(&self) -> String {
        asking(&self.note, &tr!("follow", "pick-line"))
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        self.note = Some(not_a_line());
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn needs_object_pick(&self) -> bool {
        true
    }

    fn on_object_pick(&mut self, handle: Handle, pt: [f64; 3]) -> CommandStep {
        if !self.lines.contains(&handle) {
            self.note = Some(not_a_line());
            return CommandStep::NeedPoint;
        }
        self.note = None;
        self.ticket.post(Change::Follow {
            line: handle,
            near: pt,
            vehicle: self.vehicle.clone(),
        })
    }

    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{self, Command};
    use crate::curves::{bulged, through_pieces, turn};
    use crate::doc::fake::FakeDoc;
    use crate::edit::apply;
    use crate::mailbox::Mailbox;
    use codec::classes::civil::AlignmentPiece;
    use codec::entities::{
        Arc, Circle, Line, LwPolyline, Polyline, Polyline2D, Polyline3D, Spline, Vertex2D,
        Vertex3D, VertexFlags,
    };
    use codec::types::{Vector2, Vector3};
    use std::f64::consts::FRAC_PI_2;
    use steerline_engine::free::FreeSteer;
    use steerline_engine::library::builtin;

    const BUS: &str = "mercedes-benz-o500u";

    fn vehicle(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    fn v3(x: f64, y: f64) -> Vector3 {
        Vector3::new(x, y, 0.0)
    }

    fn metric() -> FakeDoc {
        FakeDoc::with_insunits(6)
    }

    fn add(doc: &mut FakeDoc, entity: EntityType) -> Handle {
        doc.doc.add_entity(entity).unwrap()
    }

    fn line(from: (f64, f64), to: (f64, f64)) -> EntityType {
        EntityType::Line(Line::from_points(v3(from.0, from.1), v3(to.0, to.1)))
    }

    fn polyline(vertices: &[(f64, f64, f64)], closed: bool) -> LwPolyline {
        let mut p = LwPolyline::new();
        for &(x, y, bulge) in vertices {
            p.add_point_with_bulge(Vector2::new(x, y), bulge);
        }
        p.is_closed = closed;
        p
    }

    /// El ejemplo del pedido 3397 de OCS: 30 m al este, una esquina de 15 m de
    /// radio a la derecha y 30 m al sur.
    fn corner() -> LwPolyline {
        let quarter = -(PI / 8.0).tan();
        polyline(
            &[
                (0.0, 0.0, 0.0),
                (30.0, 0.0, quarter),
                (45.0, -15.0, 0.0),
                (45.0, -45.0, 0.0),
            ],
            false,
        )
    }

    /// Cuánto se aparta a lo más el recorrido de `t` de `course` (m).
    fn deviation(t: &Trajectory, course: &Course) -> f64 {
        let path = geometry::trajectory_path(t);
        let drawn: Vec<Point> = geometry::path_polyline(&path)
            .iter()
            .map(|&(x, y, _)| [x, y])
            .collect();
        drawn
            .iter()
            .map(|&p| {
                course
                    .run
                    .points
                    .windows(2)
                    .map(|w| {
                        let v = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                        let size = (v[0] * v[0] + v[1] * v[1]).max(1e-18);
                        let t = ((p[0] - w[0][0]) * v[0] + (p[1] - w[0][1]) * v[1]) / size;
                        let t = t.clamp(0.0, 1.0);
                        between(p, [w[0][0] + v[0] * t, w[0][1] + v[1] * t])
                    })
                    .fold(f64::MAX, f64::min)
            })
            .fold(0.0, f64::max)
    }

    /// El camino de un objeto que es una sola línea.
    fn course(entity: &EntityType, fine: f64) -> Option<Course> {
        let mut all = courses(entity, fine);
        assert!(all.len() < 2, "{}", all.len());
        all.pop()
    }

    fn close(a: f64, b: f64, e: f64) {
        assert!((a - b).abs() < e, "{a} != {b}");
    }

    /// El seno del ángulo de la dirección `a` a la `b`.
    fn cross_of(a: Point, b: Point) -> f64 {
        a[0] * b[1] - a[1] * b[0]
    }

    #[test]
    fn a_line_is_driven_from_the_end_nearest_to_the_pick() {
        let mut doc = metric();
        let h = add(&mut doc, line((10.0, 5.0), (50.0, 5.0)));
        let t = trajectory(&doc, h, [18.0, 5.1, 0.0], vehicle(BUS)).unwrap();
        assert_eq!((t.start.x, t.start.y, t.start.heading), (10.0, 5.0, 0.0));
        assert_eq!(t.clicks, [Click { x: 50.0, y: 5.0 }]);
        assert_eq!(t.steering, [Steering::Line]);
        let t = trajectory(&doc, h, [42.0, 5.1, 0.0], vehicle(BUS)).unwrap();
        assert_eq!((t.start.x, t.start.y), (50.0, 5.0));
        close(t.start.heading.abs(), PI, 1e-12);
        assert_eq!(t.clicks, [Click { x: 10.0, y: 5.0 }]);
    }

    /// En una línea que casi se cierra, cuenta lo que falta a lo largo de
    /// ella y no en recto.
    #[test]
    fn the_nearest_end_is_measured_along_the_line() {
        let p = polyline(
            &[
                (0.0, 0.0, 0.0),
                (60.0, 0.0, 1.0),
                (60.0, 40.0, 0.0),
                (4.0, 40.0, 0.0),
                (4.0, 6.0, 0.0),
            ],
            false,
        );
        let course = course(&EntityType::LwPolyline(p), FINE).unwrap();
        // Más cerca en recto del último punto, pero al principio del camino.
        let first = course.clone().starting_near([10.0, 0.0], MEETS);
        assert_eq!(first.run.points[0], [0.0, 0.0]);
        let last = course.starting_near([4.0, 10.0], MEETS);
        assert_eq!(last.run.points[0], [4.0, 6.0]);
        close(last.run.leaves[1], 1.0, 1e-12);
    }

    #[test]
    fn the_front_axle_stays_on_the_line_where_the_vehicle_can_turn() {
        for id in [BUS, "nl-crow-automovil", "nl-crow-semirremolque"] {
            let mut doc = metric();
            let p = EntityType::LwPolyline(corner());
            let course = course(&p, FINE).unwrap();
            close(length(&course.run.points), 60.0 + 7.5 * PI, 1e-3);
            let h = add(&mut doc, p);
            let t = trajectory(&doc, h, [1.0, 0.0, 0.0], vehicle(id)).unwrap();
            let far = deviation(&t, &course);
            assert!(far < 0.04, "{id}: {far:.3} m");
            let end =
                steerline_engine::path::end_pose(t.start, &geometry::trajectory_path(&t).segments);
            close(end.x, 45.0, 1e-6);
            close(end.y, -45.0, 1e-6);
        }
    }

    /// Con otro vehículo (`STLN VEHICLE`), la misma trayectoria recorre la misma
    /// línea: el auto toma la esquina que el bus no podía, y al revés.
    #[test]
    fn another_vehicle_drives_the_same_line() {
        let quarter = -(PI / 8.0).tan();
        let p = polyline(
            &[
                (0.0, 0.0, 0.0),
                (30.0, 0.0, quarter),
                (38.0, -8.0, 0.0),
                (38.0, -48.0, 0.0),
            ],
            false,
        );
        let mut doc = metric();
        let p = EntityType::LwPolyline(p);
        let course = course(&p, FINE).unwrap();
        let h = add(&mut doc, p);
        let far = |t: &Trajectory| deviation(t, &course);
        let bus = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
        let car = trajectory(&doc, h, [0.0; 3], vehicle("nl-crow-automovil")).unwrap();
        assert!(far(&bus) > 0.5 && far(&car) < 0.03);
        let car_after = Trajectory {
            vehicle: car.vehicle.clone(),
            ..bus.clone()
        };
        assert!(far(&car_after) < 0.03, "{}", far(&car_after));
        let bus_after = Trajectory {
            vehicle: bus.vehicle.clone(),
            ..car
        };
        close(far(&bus_after), far(&bus), 0.05);
    }

    /// Una esquina de 8 m es más cerrada que el bus (9,83 m): no la fuerza, la toma
    /// por dentro con su radio mínimo y vuelve a la línea.
    #[test]
    fn a_corner_tighter_than_the_vehicle_is_taken_on_the_inside() {
        let quarter = -(PI / 8.0).tan();
        let p = polyline(
            &[
                (0.0, 0.0, 0.0),
                (30.0, 0.0, quarter),
                (38.0, -8.0, 0.0),
                (38.0, -48.0, 0.0),
            ],
            false,
        );
        let mut doc = metric();
        let p = EntityType::LwPolyline(p);
        let course = course(&p, FINE).unwrap();
        let h = add(&mut doc, p);
        let bus = vehicle(BUS);
        let t = trajectory(&doc, h, [0.0, 0.0, 0.0], bus.clone()).unwrap();
        let far = deviation(&t, &course);
        assert!((0.5..1.0).contains(&far), "{far:.3} m");
        let tightest = geometry::trajectory_path(&t)
            .segments
            .iter()
            .filter_map(|s| match s {
                steerline_engine::path::Segment::Arc { radius, .. } => Some(*radius),
                _ => None,
            })
            .fold(f64::MAX, f64::min);
        assert!(
            tightest >= bus.min_front_axle_radius() - 1e-6,
            "{tightest} m"
        );
        let end =
            steerline_engine::path::end_pose(t.start, &geometry::trajectory_path(&t).segments);
        close(end.x, 38.0, 1e-6);
        close(end.heading.sin(), -1.0, 1e-3);
    }

    #[test]
    fn an_arc_keeps_its_ends_and_its_directions() {
        let a = Arc::from_center_radius_angles(v3(10.0, 20.0), 30.0, 0.0, FRAC_PI_2);
        let c = course(&EntityType::Arc(a.clone()), FINE).unwrap();
        let last = *c.run.points.last().unwrap();
        close(c.run.points[0][0], 40.0, 1e-9);
        close(last[1], 50.0, 1e-9);
        close(length(&c.run.points), 15.0 * PI, 1e-4);
        close(c.run.leaves[1], 1.0, 1e-12);
        close(c.run.arrives[0], -1.0, 1e-12);
        // De un extremo al otro pasando por el ángulo 0.
        let over = Arc::from_center_radius_angles(v3(0.0, 0.0), 10.0, 1.5 * PI, FRAC_PI_2);
        let c = course(&EntityType::Arc(over), FINE).unwrap();
        close(length(&c.run.points), 10.0 * PI, 1e-4);
        // Uno reflejado (normal −Z) se ve en planta del otro lado del eje Y, y
        // se recorre en el otro sentido.
        let mirrored = Arc {
            normal: Vector3::new(0.0, 0.0, -1.0),
            ..a
        };
        let c = course(&EntityType::Arc(mirrored), FINE).unwrap();
        close(c.run.points[0][0], -40.0, 1e-9);
        close(c.run.points[0][1], 20.0, 1e-9);
        close(c.run.arrives[0], 1.0, 1e-12);
    }

    /// Un `bulge` de 1 es media vuelta a la izquierda; uno mayor, más de media.
    #[test]
    fn a_bulge_turns_to_its_side() {
        let half = bulged([0.0, 0.0], [20.0, 0.0], 1.0, FINE).unwrap();
        let lowest = half.points.iter().map(|p| p[1]).fold(0.0, f64::min);
        close(lowest, -10.0, 1e-3);
        close(half.leaves[1], -1.0, 1e-9);
        close(half.arrives[1], 1.0, 1e-9);
        let right = bulged([0.0, 0.0], [20.0, 0.0], -1.0, FINE).unwrap();
        close(right.leaves[1], 1.0, 1e-9);
        let most = bulged([0.0, 0.0], [20.0, 0.0], 2.0, FINE).unwrap();
        let lowest = most.points.iter().map(|p| p[1]).fold(0.0, f64::min);
        // La flecha de un arco es bulge × cuerda / 2.
        close(lowest, -20.0, 1e-3);
        assert!(bulged([3.0, 4.0], [3.0, 4.0], 0.0, FINE).is_none());
    }

    #[test]
    fn a_closed_polyline_goes_once_around_from_the_pick() {
        // Una rotonda de 20 m de radio, en dos medias vueltas a la izquierda.
        let p = polyline(&[(-20.0, 0.0, 1.0), (20.0, 0.0, 1.0)], true);
        let mut doc = metric();
        let p = EntityType::LwPolyline(p);
        let course = course(&p, FINE).unwrap();
        close(length(&course.run.points), 40.0 * PI, 1e-3);
        let h = add(&mut doc, p);
        let t = trajectory(&doc, h, [0.0, 21.0, 0.0], vehicle(BUS)).unwrap();
        close(t.start.x, 0.0, 0.01);
        close(t.start.y, 20.0, 1e-4);
        close(t.start.heading.abs(), PI, 1e-3);
        let last = t.clicks.last().unwrap();
        close(last.x, t.start.x, 1e-9);
        close(last.y, t.start.y, 1e-9);
        assert!(deviation(&t, &course) < 0.05);
    }

    /// Una manzana se recorre igual desde cualquier lugar: si el clic cae tan
    /// cerca de una esquina que el arco no cabe, el vehículo parte de más atrás.
    #[test]
    fn a_closed_line_picked_before_a_corner_starts_with_room() {
        for (id, side) in [(BUS, 60.0), (BUS, 25.0), ("nl-crow-semirremolque", 80.0)] {
            let corners = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
            let p = polyline(&corners.map(|(x, y)| (x, y, 0.0)), true);
            let mut doc = metric();
            let p = EntityType::LwPolyline(p);
            let course = course(&p, FINE).unwrap();
            let h = add(&mut doc, p);
            let from = |x: f64| trajectory(&doc, h, [x, 0.1, 0.0], vehicle(id)).unwrap();
            let half = from(side / 2.0);
            close(half.start.x, side / 2.0, 1e-9);
            let usual = deviation(&half, &course);
            for before in [0.2, 1.0, 3.0, 6.0, 9.0] {
                let t = from(side - before);
                let far = deviation(&t, &course);
                assert!(
                    far < usual + 0.02,
                    "{id}, {side}, {before}: {far:.2} m, {usual:.2}"
                );
                let back = side - before - t.start.x;
                let room = 1.02 * t.vehicle.min_front_axle_radius();
                close(back, (room - before).max(0.0), 0.02);
                close(t.start.y, 0.0, 1e-9);
                let last = t.clicks[0];
                close(last.x, t.start.x, 1e-9);
                close(last.y, t.start.y, 1e-9);
            }
        }
        // Una vuelta más chica que el círculo de giro parte del clic, como sea.
        let small = polyline(&[(-3.0, 0.0, 1.0), (3.0, 0.0, 1.0)], true);
        let small = course(&EntityType::LwPolyline(small), FINE).unwrap();
        let bus = vehicle(BUS);
        let lap = small.starting_near([0.0, 3.1], MEETS);
        let start = lap.run.points[0];
        assert_eq!(lap.with_room(&bus, 1.0).run.points[0], start);
    }

    /// Una spline cúbica por sus puntos de control: la de un solo tramo es una
    /// curva de Bézier.
    #[test]
    fn a_spline_follows_its_control_points() {
        let s = Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![v3(0.0, 0.0), v3(20.0, 0.0), v3(40.0, 20.0), v3(60.0, 20.0)],
            ..Spline::new()
        };
        let c = course(&EntityType::Spline(s.clone()), FINE).unwrap();
        assert!(!c.closed);
        assert_eq!(c.run.points[0], [0.0, 0.0]);
        assert_eq!(*c.run.points.last().unwrap(), [60.0, 20.0]);
        let middle = c
            .run
            .points
            .iter()
            .map(|p| (p[0] - 30.0).hypot(p[1] - 10.0))
            .fold(f64::MAX, f64::min);
        assert!(middle < 0.01, "{middle}");
        close(c.run.leaves[1], 0.0, 1e-3);
        // Con pesos iguales, la misma; con nudos que no cuadran, ninguna.
        let weighted = Spline {
            weights: vec![2.0; 4],
            ..s.clone()
        };
        let same = course(&EntityType::Spline(weighted), FINE).unwrap();
        close(length(&same.run.points), length(&c.run.points), 1e-9);
        let broken = Spline {
            knots: vec![0.0, 1.0],
            ..s
        };
        assert!(course(&EntityType::Spline(broken), FINE).is_none());
    }

    /// Los pesos cuentan: con los suyos, tres puntos de control dan un cuarto
    /// de círculo exacto.
    #[test]
    fn a_rational_spline_is_a_circle() {
        let s = Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            control_points: vec![v3(30.0, 0.0), v3(30.0, 30.0), v3(0.0, 30.0)],
            weights: vec![1.0, 0.5f64.sqrt(), 1.0],
            ..Spline::new()
        };
        let c = course(&EntityType::Spline(s), FINE).unwrap();
        for p in &c.run.points {
            close(p[0].hypot(p[1]), 30.0, 1e-9);
        }
        close(length(&c.run.points), 15.0 * PI, 1e-4);
    }

    /// Una spline que solo guarda sus puntos de ajuste pasa por todos ellos, y
    /// tres puntos en línea dan un recto.
    #[test]
    fn a_spline_with_only_fit_points_passes_through_them() {
        let fit = [v3(0.0, 0.0), v3(20.0, 5.0), v3(40.0, -5.0), v3(60.0, 0.0)];
        let s = Spline {
            fit_points: fit.to_vec(),
            ..Spline::new()
        };
        let c = course(&EntityType::Spline(s), FINE).unwrap();
        for p in fit {
            let far = c
                .run
                .points
                .iter()
                .map(|q| between(*q, [p.x, p.y]))
                .fold(f64::MAX, f64::min);
            assert!(far < 1e-9, "{p:?}: {far}");
        }
        let straight = Spline {
            fit_points: vec![v3(0.0, 0.0), v3(10.0, 10.0), v3(40.0, 40.0)],
            ..Spline::new()
        };
        let c = course(&EntityType::Spline(straight), FINE).unwrap();
        close(length(&c.run.points), 40.0 * 2f64.sqrt(), 1e-9);
        // Con tangentes, sale y llega por ellas.
        let tangents = Spline {
            fit_points: vec![v3(0.0, 0.0), v3(40.0, 0.0)],
            begin_tangent: v3(0.0, 1.0),
            end_tangent: v3(0.0, -1.0),
            ..Spline::new()
        };
        let c = course(&EntityType::Spline(tangents), FINE).unwrap();
        close(c.run.leaves[1], 1.0, 1e-2);
        close(c.run.arrives[1], -1.0, 1e-2);
    }

    /// Cómo reparte la spline sus nudos entre los puntos de ajuste cambia la
    /// curva: por la cuerda, por su raíz o parejo, pasa por el punto de una
    /// esquina de 10 y 40 m con una dirección distinta.
    #[test]
    fn a_spline_keeps_its_knot_parameterization() {
        for (parameterization, slope) in [(0, 0.25f64), (1, 1.0), (2, 4.0)] {
            let s = Spline {
                fit_points: vec![v3(0.0, 0.0), v3(10.0, 0.0), v3(10.0, 40.0)],
                knot_parameterization: parameterization,
                ..Spline::new()
            };
            let points = course(&EntityType::Spline(s), FINE).unwrap().run.points;
            let at = points
                .iter()
                .position(|p| between(*p, [10.0, 0.0]) < 1e-9)
                .unwrap();
            let (a, b) = (points[at - 1], points[at + 1]);
            let angle = (b[1] - a[1]).atan2(b[0] - a[0]);
            close(angle, slope.atan(), 1e-3);
        }
    }

    /// Una polilínea suavizada guarda también su polígono de control, que no es
    /// del camino.
    #[test]
    fn a_smoothed_polyline_is_driven_by_its_curve() {
        let control = VertexFlags::SPLINE_CONTROL;
        let vertices = [
            (0.0, 0.0, control),
            (0.0, 0.0, VertexFlags::SPLINE_VERTEX),
            (20.0, 0.0, VertexFlags::SPLINE_VERTEX),
            (40.0, 0.0, VertexFlags::SPLINE_VERTEX),
            (20.0, 50.0, control),
            (40.0, 0.0, control),
        ];
        let mut flat = Polyline2D::new();
        let mut heavy = Polyline::new();
        let mut spatial = Polyline3D::from_points(vertices.map(|(x, y, _)| v3(x, y)).to_vec());
        for (i, (x, y, flags)) in vertices.into_iter().enumerate() {
            let mut vertex = Vertex2D::new(v3(x, y));
            vertex.flags = flags;
            flat.add_vertex(vertex);
            let mut vertex = Vertex3D::new(v3(x, y));
            vertex.flags = flags;
            heavy.add_vertex(vertex);
            spatial.vertices[i].flags = i32::from(flags.bits());
        }
        for entity in [
            EntityType::Polyline2D(flat),
            EntityType::Polyline(heavy),
            EntityType::Polyline3D(spatial),
        ] {
            let c = course(&entity, FINE).unwrap();
            assert_eq!(c.run.points, [[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]]);
        }
    }

    /// De una spline periódica, un DWG guarda un solo período, con un nudo más
    /// que puntos de control: es una curva cerrada y sin quiebres. Con los
    /// puntos en un círculo, otro casi del mismo radio.
    #[test]
    fn a_periodic_spline_keeps_a_single_period() {
        let step = TAU / 12.0;
        let mut s = Spline {
            degree: 3,
            knots: (0..=12).map(f64::from).collect(),
            control_points: (0..12)
                .map(|k| f64::from(k) * step)
                .map(|a| v3(30.0 * a.cos(), 30.0 * a.sin()))
                .collect(),
            ..Spline::new()
        };
        s.flags.periodic = true;
        let c = course(&EntityType::Spline(s), FINE).unwrap();
        let points = &c.run.points;
        assert!(c.closed);
        assert!(between(points[0], points[points.len() - 1]) < 1e-9);
        // En cada nudo, los pesos de un punto y sus dos vecinos son 4, 1 y 1.
        let radius = 30.0 * (4.0 + 2.0 * step.cos()) / 6.0;
        for p in points {
            close(p[0].hypot(p[1]), radius, 0.02);
        }
        close(length(points), TAU * radius, 0.1);
        close(cross_of(c.run.arrives, c.run.leaves), 0.0, 1e-3);
    }

    /// Una spline de ajuste que OCS cierra es periódica: tampoco tiene quiebre
    /// donde se cierra. Una solo cerrada, sí: vuelve a su comienzo.
    #[test]
    fn a_closed_fit_spline_has_no_kink() {
        let round = |k: i32| {
            let a = f64::from(k) * TAU / 8.0;
            v3(30.0 * a.cos(), 30.0 * a.sin())
        };
        let mut s = Spline {
            fit_points: (0..8).map(round).collect(),
            ..Spline::new()
        };
        s.flags.periodic = true;
        let c = course(&EntityType::Spline(s.clone()), FINE).unwrap();
        for p in &c.run.points {
            close(p[0].hypot(p[1]), 30.0, 0.04);
        }
        close(cross_of(c.run.arrives, c.run.leaves), 0.0, 1e-3);
        s.flags.periodic = false;
        s.flags.closed = true;
        let c = course(&EntityType::Spline(s), FINE).unwrap();
        assert!(c.closed);
        close(c.run.points[c.run.points.len() - 1][0], 30.0, 1e-9);
        assert!(cross_of(c.run.arrives, c.run.leaves).abs() > 0.02);
    }

    /// Con los puntos a distintas distancias, la curva es la que dibuja OCS
    /// 2026.52, que pasa por estos tres puntos entre los de ajuste.
    #[test]
    fn a_closed_fit_spline_is_the_one_that_ocs_draws() {
        let fit = [
            (0.0, 0.0),
            (80.0, 0.0),
            (100.0, 20.0),
            (80.0, 40.0),
            (0.0, 40.0),
            (-20.0, 20.0),
        ];
        let mut s = Spline {
            fit_points: fit.map(|(x, y)| v3(x, y)).to_vec(),
            ..Spline::new()
        };
        s.flags.periodic = true;
        let c = course(&EntityType::Spline(s), FINE).unwrap();
        for p in [[40.931, -14.378], [37.460, 53.588], [-10.824, 28.344]] {
            let far = c.nearest(p).unwrap().2;
            assert!(far < 0.01, "{p:?}: {far:.3} m");
        }
    }

    /// Una alineación que la biblioteca del dibujo no sabe resolver entera
    /// queda en varios caminos: el vehículo sigue el que se eligió, sin cruzar
    /// el hueco. Una pieza que termina con un punto repetido, a milímetros, no
    /// quiebra el camino.
    #[test]
    fn an_alignment_with_a_gap_is_two_lines() {
        let spiral: Vec<Point> = (0..=20)
            .map(|k| f64::from(k) * 2.0)
            .map(|s| [100.0 + s, s.powi(3) / (6.0 * 40.0 * 60.0)])
            .collect();
        let mut repeated = spiral.clone();
        repeated.push([140.0, 4.4444 + 0.003]);
        let line = |a: Point, b: Point| (AlignmentPiece::Line, 0.0, vec![a, b]);
        let whole = |spiral: Vec<Point>| {
            through_pieces(
                &[
                    line([0.0, 0.0], [100.0, 0.0]),
                    (AlignmentPiece::Spiral, 0.0, spiral),
                ],
                FINE,
            )
        };
        let (one, other) = (whole(spiral), whole(repeated));
        assert_eq!((one.len(), other.len()), (1, 1));
        for p in other[0].run.points.iter().step_by(20) {
            let far = one[0].nearest(*p).unwrap().2;
            assert!(far < 0.004, "{far:.4} m");
        }
        let two = through_pieces(
            &[
                line([0.0, 0.0], [50.0, 0.0]),
                line([50.0, 0.0], [80.0, 0.0]),
                line([80.0, 6.0], [200.0, 6.0]),
            ],
            FINE,
        );
        assert_eq!(two.len(), 2);
        close(length(&two[0].run.points), 80.0, 1e-9);
        let picked = closest(two, [90.0, 5.9]).unwrap();
        assert_eq!(picked.run.points, [[80.0, 6.0], [200.0, 6.0]]);
    }

    /// El eje de un camino, como objeto civil de OCS: con sus rectos, una curva
    /// circular y otra con clotoides, el vehículo va por él.
    #[test]
    fn a_civil_alignment_is_driven_like_a_line() {
        use codec::classes::civil::create::{add_alignment_with_curves, VertexCurve};
        let corners = [(0.0, 0.0), (120.0, 0.0), (220.0, 100.0), (360.0, 100.0)];
        let curves = [
            VertexCurve::Arc(60.0),
            VertexCurve::SpiralCurveSpiral {
                spiral_in: 20.0,
                radius: 60.0,
                spiral_out: 20.0,
            },
        ];
        let mut doc = metric();
        let vertices = corners.map(|(x, y)| Vector2::new(x, y));
        let h = add_alignment_with_curves(&mut doc.doc, "Eje", &vertices, &curves, None).unwrap();
        let entity = doc.doc.get_entity(h).unwrap().clone();
        assert!(is_line(&entity));
        let course = course(&entity, FINE).unwrap();
        let points = &course.run.points;
        close(points[0][0], 0.0, 1e-6);
        close(points.last().unwrap()[0], 360.0, 1e-6);
        close(course.run.leaves[0], 1.0, 1e-9);
        close(course.run.arrives[0], 1.0, 1e-6);
        // Sin quiebres: ni la curva ni las clotoides quedan en cuerdas.
        let sharpest = points
            .windows(3)
            .filter(|w| between(w[0], w[1]) > 1e-9 && between(w[1], w[2]) > 1e-9)
            .map(|w| turn(w[0], w[1], w[2]).abs())
            .fold(0.0, f64::max);
        assert!(sharpest < 1e-3, "{sharpest}");
        let t = trajectory(&doc, h, [1.0, 0.0, 0.0], vehicle(BUS)).unwrap();
        let far = deviation(&t, &course);
        assert!(far < 0.03, "{far:.3} m");
        assert!(
            Follow::start(&doc, vehicle(BUS), Mailbox::default().open(0))
                .lines
                .contains(&h)
        );
    }

    /// Una polilínea dibujada por el revés (con su normal hacia −Z, como la que
    /// deja una simetría) es la que se ve: sus curvas giran al otro lado.
    #[test]
    fn a_mirrored_polyline_is_driven_as_it_looks() {
        let mut mirrored = corner();
        mirrored.normal = Vector3::new(0.0, 0.0, -1.0);
        let seen = course(&EntityType::LwPolyline(mirrored), FINE).unwrap();
        let own = course(&EntityType::LwPolyline(corner()), FINE).unwrap();
        assert_eq!(seen.run.points.len(), own.run.points.len());
        for (p, q) in seen.run.points.iter().zip(&own.run.points) {
            close(p[0], -q[0], 1e-9);
            close(p[1], q[1], 1e-9);
        }
        close(seen.run.leaves[0], -1.0, 1e-12);
        close(seen.run.arrives[1], -1.0, 1e-9);
    }

    /// Un tramo diminuto al comienzo, como los que dejan dos polilíneas mal
    /// unidas, no da el rumbo con que parte el vehículo.
    #[test]
    fn a_tiny_first_piece_does_not_turn_the_vehicle() {
        for first in [
            (0.0, 1e-7),
            (0.0, 0.02),
            (-0.01, 0.0),
            (0.1, 0.2),
            (-0.1, -0.3),
            (0.0, 0.45),
            (-0.3, 0.0),
        ] {
            let p = polyline(
                &[
                    (0.0, 0.0, 0.0),
                    (first.0, first.1, 0.0),
                    (60.0, first.1, 0.0),
                ],
                false,
            );
            let mut doc = metric();
            let p = EntityType::LwPolyline(p);
            let course = course(&p, FINE).unwrap();
            let h = add(&mut doc, p);
            let t = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
            close(t.start.heading, 0.0, 0.1);
            assert!(t.start.x.abs() < 0.51, "{first:?}: {}", t.start.x);
            let far = deviation(&t, &course);
            assert!(far < 0.03, "{first:?}: {far:.3} m");
        }
    }

    /// Una rotonda cuyo final toca su comienzo es cerrada, aunque el objeto no lo
    /// diga: parte del clic, en el sentido en que se dibujó.
    #[test]
    fn a_line_that_meets_its_start_is_closed() {
        let p = polyline(
            &[(20.0, 0.0, 1.0), (-20.0, 0.0, 1.0), (20.0, 0.0005, 0.0)],
            false,
        );
        let mut doc = metric();
        let h = add(&mut doc, EntityType::LwPolyline(p));
        for (near, heading) in [([0.0, 20.1, 0.0], PI), ([0.0, -20.1, 0.0], 0.0)] {
            let t = trajectory(&doc, h, near, vehicle(BUS)).unwrap();
            close(t.start.x, 0.0, 0.01);
            close(t.start.y.abs(), 20.0, 0.01);
            close(wrap(t.start.heading - heading), 0.0, 0.01);
            let long: f64 = geometry::trajectory_path(&t)
                .segments
                .iter()
                .map(steerline_engine::path::length)
                .sum();
            close(long, TAU * 20.0, 0.5);
        }
    }

    /// Al hacer clic otra vez en la línea, OCS da el recorrido que quedó encima
    /// de ella: el otro vehículo sigue la línea, y no el recorrido del primero,
    /// que tomó la esquina por dentro.
    #[test]
    fn the_path_of_a_followed_line_stands_for_the_line() {
        let p = polyline(
            &[(0.0, 0.0, 0.0), (60.0, 0.0, 0.0), (60.0, 60.0, 0.0)],
            false,
        );
        let mut doc = metric();
        let p = EntityType::LwPolyline(p);
        let course = course(&p, FINE).unwrap();
        let h = add(&mut doc, p);
        let truck = vehicle("aashto-wb-28d");
        let first = trajectory(&doc, h, [0.0; 3], truck.clone()).unwrap();
        let first = apply(&mut doc, Change::New(first)).unwrap().unwrap();
        let path = doc
            .doc
            .entities()
            .find(|e| e.common().layer == crate::draw::LAYER_PATH && is_line(e))
            .unwrap()
            .common()
            .handle;
        assert_ne!(path, h);
        let corner = |t: &Trajectory| {
            let trail = &t.trails[0];
            trail
                .iter()
                .map(|c| between([c.x, c.y], [60.0, 0.0]))
                .fold(f64::MAX, f64::min)
        };
        let again = trajectory(&doc, path, [0.0; 3], vehicle(BUS)).unwrap();
        assert!(corner(&again) < 0.2, "{:.2} m", corner(&again));
        let straight = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
        close(
            deviation(&again, &course),
            deviation(&straight, &course),
            0.1,
        );
        // Continuada, su recorrido ya no es solo la línea: se sigue el dibujado.
        let mut longer = first.clone();
        longer.clicks.push(Click { x: 60.0, y: 90.0 });
        longer.steering.push(Steering::Waypoint { radius: None });
        longer.trails.push(Vec::new());
        assert!(followed(&first).is_some() && followed(&longer).is_none());
    }

    /// El recorrido de una línea seguida que OCS copió o movió vale por esa línea,
    /// corrida con él; uno que giró o escaló se sigue como quedó dibujado.
    #[test]
    fn a_copied_path_is_followed_where_it_is() {
        let corner = [(0.0, 0.0), (60.0, 0.0), (60.0, 60.0)];
        let mut doc = metric();
        let p = polyline(&corner.map(|(x, y)| (x, y, 0.0)), false);
        let h = add(&mut doc, EntityType::LwPolyline(p));
        let truck = trajectory(&doc, h, [0.0; 3], vehicle("aashto-wb-28d")).unwrap();
        apply(&mut doc, Change::New(truck)).unwrap().unwrap();
        let path = doc
            .doc
            .entities()
            .find(|e| e.common().layer == crate::draw::LAYER_PATH && is_line(e))
            .unwrap()
            .clone();
        let mut copied = |change: &dyn Fn(f64, f64) -> (f64, f64)| {
            let EntityType::LwPolyline(mut copy) = path.clone() else {
                panic!("{path:?}");
            };
            for v in &mut copy.vertices {
                (v.location.x, v.location.y) = change(v.location.x, v.location.y);
            }
            copy.common.handle = Handle::NULL;
            let from = change(0.0, 0.0);
            let h = add(&mut doc, EntityType::LwPolyline(copy));
            let t = trajectory(&doc, h, [from.0, from.1, 0.0], vehicle(BUS)).unwrap();
            let last = *t.clicks.last().unwrap();
            let to = change(60.0, 60.0);
            close(between([t.start.x, t.start.y], [from.0, from.1]), 0.0, 1e-6);
            close(between([last.x, last.y], [to.0, to.1]), 0.0, 1e-6);
            // Cuánto pasa de la esquina de la línea.
            let middle = change(60.0, 0.0);
            t.trails[0]
                .iter()
                .map(|p| between([p.x, p.y], [middle.0, middle.1]))
                .fold(f64::MAX, f64::min)
        };
        let moved = copied(&|x, y| (x + 200.0, y - 30.0));
        assert!(moved < 0.2, "{moved:.2} m");
        let turned = copied(&|x, y| (-y, x));
        assert!(turned > 3.0, "{turned:.2} m");
        let scaled = copied(&|x, y| (2.0 * x, 2.0 * y));
        assert!(scaled > 6.0, "{scaled:.2} m");
    }

    /// Una línea cerrada sigue siéndolo cuando otro vehículo la toma por el
    /// recorrido del primero, aunque este haya partido en una esquina.
    #[test]
    fn the_path_of_a_closed_line_is_closed() {
        let square = [(0.0, 0.0), (60.0, 0.0), (60.0, 60.0), (0.0, 60.0)];
        for near in [[60.0, 0.0, 0.0], [61.0, -1.0, 0.0], [30.0, 0.0, 0.0]] {
            let mut doc = metric();
            let p = polyline(&square.map(|(x, y)| (x, y, 0.0)), true);
            let h = add(&mut doc, EntityType::LwPolyline(p));
            let first = trajectory(&doc, h, near, vehicle(BUS)).unwrap();
            apply(&mut doc, Change::New(first)).unwrap().unwrap();
            let path = doc
                .doc
                .entities()
                .find(|e| e.common().layer == crate::draw::LAYER_PATH && is_line(e))
                .unwrap()
                .common()
                .handle;
            let car = vehicle("nl-crow-automovil");
            let t = trajectory(&doc, path, [0.0, 30.0, 0.0], car).unwrap();
            close(between([t.start.x, t.start.y], [0.0, 30.0]), 0.0, 0.05);
            close(t.start.heading, -FRAC_PI_2, 1e-3);
        }
    }

    #[test]
    fn a_3d_polyline_is_driven_in_plan() {
        let p = Polyline3D::from_points(vec![
            Vector3::new(0.0, 0.0, 100.0),
            Vector3::new(30.0, 0.0, 103.0),
            Vector3::new(60.0, 0.0, 101.0),
        ]);
        let c = course(&EntityType::Polyline3D(p), FINE).unwrap();
        close(length(&c.run.points), 60.0, 1e-12);
    }

    /// Un dibujo en milímetros da la misma trayectoria que uno en metros.
    #[test]
    fn the_units_of_the_drawing_count() {
        let mut metres = metric();
        let h = add(&mut metres, EntityType::LwPolyline(corner()));
        let a = trajectory(&metres, h, [0.0; 3], vehicle(BUS)).unwrap();
        let mut p = corner();
        for v in &mut p.vertices {
            v.location.x *= 1000.0;
            v.location.y *= 1000.0;
        }
        let mut millimetres = FakeDoc::with_insunits(4);
        let h = add(&mut millimetres, EntityType::LwPolyline(p));
        let b = trajectory(&millimetres, h, [0.0; 3], vehicle(BUS)).unwrap();
        assert_eq!(a.trails[0].len(), b.trails[0].len());
        for (p, q) in a.trails[0].iter().zip(&b.trails[0]) {
            close(p.x, q.x, 1e-6);
            close(p.y, q.y, 1e-6);
        }
    }

    /// Las siluetas se reparten por la línea, a no más de 25 m; en una larga,
    /// van más separadas. Son del dibujo: el vehículo sigue la línea entera.
    #[test]
    fn the_silhouettes_are_spread_along_the_line() {
        let mut doc = metric();
        let mut poses = |entity: EntityType| {
            let h = add(&mut doc, entity);
            let t = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
            let g = geometry::Geometry::of(&t);
            assert!(g.plans.iter().all(|p| !p.interval), "con su modelo 3D");
            (t.clicks.len(), g.frame_s())
        };
        let (clicks, at) = poses(line((0.0, 0.0), (20.0, 0.0)));
        assert_eq!((clicks, at.len()), (1, 2));
        let (clicks, at) = poses(EntityType::LwPolyline(corner()));
        assert_eq!((clicks, at.len()), (1, 5), "{at:?}");
        for w in at.windows(2) {
            close(w[1] - w[0], (60.0 + 7.5 * PI) / 4.0, 0.1);
        }
        let (_, at) = poses(line((0.0, 0.0), (900.0, 0.0)));
        assert_eq!(at.len(), 37);
        let (clicks, at) = poses(line((0.0, 0.0), (2400.0, 0.0)));
        assert_eq!((clicks, at.len()), (1, 41), "{at:?}");
    }

    /// Al simularla, la línea conserva sus siluetas, y sus modelos 3D con ellas.
    #[test]
    fn a_simulated_line_keeps_its_silhouettes() {
        let mut doc = metric();
        let h = add(&mut doc, EntityType::LwPolyline(corner()));
        let t = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
        let slow = FreeSteer {
            speed_kmh: 10.0,
            ..FreeSteer::default()
        };
        let simulated = geometry::Simulation::of(&t, &slow).unwrap();
        let plans: Vec<_> = simulated.stretches.iter().flat_map(|s| &s.plans).collect();
        assert_eq!(plans.len(), geometry::Geometry::of(&t).plans.len());
        assert!(plans.iter().all(|p| !p.interval), "con su modelo 3D");
    }

    /// Una línea de kilómetros también es un solo clic, y se guarda y se lee así.
    #[test]
    fn a_long_line_is_a_single_click() {
        let sixth = (PI / 12.0).tan();
        let end = [1540.0 + 300.0 * (PI / 3.0).sin(), 150.0];
        let p = polyline(
            &[
                (0.0, 0.0, 0.0),
                (1540.0, 0.0, sixth),
                (end[0], end[1], 0.0),
                (end[0] + 725.0, end[1] + 725.0 * 3f64.sqrt(), 0.0),
            ],
            false,
        );
        let mut doc = metric();
        let p = EntityType::LwPolyline(p);
        let course = course(&p, FINE).unwrap();
        let h = add(&mut doc, p);
        let t = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
        assert_eq!((t.clicks.len(), t.trails.len()), (1, 1));
        assert!(deviation(&t, &course) < 0.04);
        let t = apply(&mut doc, Change::New(t)).unwrap().unwrap();
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
    }

    /// Lo que se aparta la simulación no depende del largo de la línea: vuelve a
    /// partir de ella cada 25 m a lo más, aunque sus siluetas vayan más separadas.
    #[test]
    fn a_long_line_is_simulated_like_a_short_one() {
        let quarter = (PI / 8.0).tan();
        let fast = FreeSteer {
            speed_kmh: 50.0,
            ..FreeSteer::default()
        };
        let far = |pairs: usize| {
            let mut vertices = vec![(0.0, 0.0, 0.0)];
            for k in 0..pairs {
                // 200 m a la derecha, una curva de 80 m, 200 m hacia arriba y otra.
                let (x, y) = (360.0 * k as f64, 360.0 * k as f64);
                vertices.push((x + 200.0, y, quarter));
                vertices.push((x + 280.0, y + 80.0, 0.0));
                vertices.push((x + 280.0, y + 280.0, -quarter));
                vertices.push((x + 360.0, y + 360.0, 0.0));
            }
            let p = EntityType::LwPolyline(polyline(&vertices, false));
            let course = course(&p, 0.5).unwrap();
            let mut doc = metric();
            let h = add(&mut doc, p);
            let t = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap();
            let simulated = geometry::Simulation::of(&t, &fast).unwrap();
            let axle = simulated.stretches.iter().flat_map(|s| &s.axle).step_by(20);
            axle.map(|&(x, y)| course.nearest([x, y]).unwrap().2)
                .fold(0.0, f64::max)
        };
        for pairs in [1, 5] {
            let far = far(pairs);
            assert!(far < 2.0, "{pairs}: {far:.2} m");
        }
    }

    /// Cuantas más unidades tiene el vehículo, más corta es la línea más larga
    /// que puede seguir.
    #[test]
    fn a_line_too_long_is_refused() {
        let mut doc = metric();
        let h = add(&mut doc, line((0.0, 0.0), (83_560.0, 0.0)));
        for (id, most) in [
            (BUS, 12),
            ("nl-crow-semirremolque", 6),
            ("aashto-wb-28d", 3),
        ] {
            let error = trajectory(&doc, h, [0.0; 3], vehicle(id)).unwrap_err();
            let expected = format!("La línea mide 83,6 km: el máximo es {most} km.");
            assert_eq!(error, expected, "{id}");
        }
        // El error no dice «12,0» de un máximo de 12.
        let truck = vehicle("aashto-wb-28d");
        assert_eq!(too_long(&truck, 3049.0), None);
        let error = too_long(&truck, 3051.0).unwrap();
        assert_eq!(error, "La línea mide 3,1 km: el máximo es 3 km.");
    }

    /// Una curva dibujada con rectos cortos se recorre como la curva que era, sin
    /// girar de golpe en cada vértice.
    #[test]
    fn a_curve_drawn_with_short_chords_is_driven_as_a_curve() {
        let radius = 100.0;
        for (chord, at_least) in [(1.0, 95.0), (5.0, 95.0), (10.0, 39.0)] {
            let each = chord / radius;
            let mut at = [0.0, 0.0];
            let mut vertices = vec![(-50.0, 0.0, 0.0), (0.0, 0.0, 0.0)];
            for k in 0..(FRAC_PI_2 / each) as i32 {
                let angle = each * (f64::from(k) + 0.5);
                at = [at[0] + chord * angle.cos(), at[1] + chord * angle.sin()];
                vertices.push((at[0], at[1], 0.0));
            }
            let p = EntityType::LwPolyline(polyline(&vertices, false));
            let course = course(&p, FINE).unwrap();
            let mut doc = metric();
            let h = add(&mut doc, p);
            let t = trajectory(&doc, h, [-50.0, 0.0, 0.0], vehicle(BUS)).unwrap();
            let far = deviation(&t, &course);
            assert!(far < ROUNDS + 0.01, "{chord} m: {far:.3} m");
            let tightest = geometry::trajectory_path(&t)
                .segments
                .iter()
                .filter_map(|s| match s {
                    steerline_engine::path::Segment::Arc { radius, .. } => Some(*radius),
                    _ => None,
                })
                .fold(f64::MAX, f64::min);
            assert!(tightest > at_least, "{chord} m: {tightest:.1} m");
        }
    }

    /// Redondear no mueve una esquina viva ni una curva que ya lo era.
    #[test]
    fn only_gentle_vertices_are_rounded() {
        let at = |x: f64, y: f64| Click { x, y };
        let corner = [at(0.0, 0.0), at(50.0, 0.0), at(50.0, 50.0)];
        assert_eq!(rounded(&corner), corner);
        let fold = [at(0.0, 0.0), at(50.0, 0.0), at(20.0, 0.0)];
        assert_eq!(rounded(&fold), fold);
        let straight = [at(0.0, 0.0), at(50.0, 0.0), at(80.0, 0.0)];
        assert_eq!(rounded(&straight), straight);
        let arc: Vec<Click> = (0..500)
            .map(|k| f64::from(k) * 0.001)
            .map(|a| at(10.0 * a.cos(), 10.0 * a.sin()))
            .collect();
        assert_eq!(rounded(&arc), arc);
        let gentle = rounded(&[at(0.0, 0.0), at(50.0, 0.0), at(100.0, 5.0)]);
        assert!(gentle.len() > 5);
        let past = gentle.iter().map(|p| between([p.x, p.y], [50.0, 0.0]));
        let past = past.fold(f64::MAX, f64::min);
        assert!((ROUNDS - 1e-6..ROUNDS + 0.1).contains(&past), "{past:.3} m");
    }

    /// Una polilínea con mil curvas de kilómetros, como la de un plano en
    /// milímetros leído en metros: se rechaza sin dividirla en puntos, que no
    /// cabrían en la memoria.
    #[test]
    fn an_enormous_line_is_refused_before_dividing_it() {
        let vertices: Vec<_> = (0..1000)
            .map(|k| (10_000.0 * f64::from(k), 0.0, 0.5))
            .collect();
        let mut doc = metric();
        let h = add(&mut doc, EntityType::LwPolyline(polyline(&vertices, false)));
        let started = std::time::Instant::now();
        let error = trajectory(&doc, h, [0.0; 3], vehicle(BUS)).unwrap_err();
        assert!(error.starts_with("La línea mide 11"), "{error}");
        assert!(started.elapsed().as_secs() < 5, "{:?}", started.elapsed());
    }

    #[test]
    fn what_is_not_a_line_is_refused() {
        let mut doc = metric();
        let circle = add(&mut doc, EntityType::Circle(Circle::new()));
        let point = add(&mut doc, line((5.0, 5.0), (5.0, 5.0)));
        for h in [circle, point, Handle::new(0xBEEF)] {
            assert_eq!(
                trajectory(&doc, h, [0.0; 3], vehicle(BUS)),
                Err(not_a_line())
            );
        }
        let short = add(&mut doc, line((0.0, 0.0), (0.0005, 0.0)));
        assert_eq!(
            trajectory(&doc, short, [0.0; 3], vehicle(BUS)),
            Err(tr!("follow", "cannot-follow"))
        );
    }

    /// El comando: pide la línea, repite la pregunta si se elige otra cosa y,
    /// con una línea, deja en el buzón lo que hay que dibujar.
    #[test]
    fn the_command_draws_the_path_of_the_picked_line() {
        let mut doc = metric();
        let axis = add(&mut doc, EntityType::LwPolyline(corner()));
        let circle = add(&mut doc, EntityType::Circle(Circle::new()));
        let mailbox = Mailbox::default();
        let mut command = Follow::start(&doc, vehicle(BUS), mailbox.open(0));
        assert!(command.needs_object_pick());
        let ask = command.prompt();
        assert!(matches!(
            command.on_object_pick(circle, [0.0; 3]),
            CommandStep::NeedPoint
        ));
        assert!(command.prompt().starts_with(&not_a_line()));
        assert!(command.prompt().ends_with(&ask));
        let generation = match command.on_object_pick(axis, [45.0, -44.0, 0.0]) {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(Command::Finish(generation))) => generation,
                other => panic!("{line}: {other:?}"),
            },
            _ => panic!("no dejó nada que dibujar"),
        };
        let change = mailbox.claim(generation, 0).unwrap();
        let t = apply(&mut doc, change).unwrap().unwrap();
        assert!(!t.entities.is_empty() && !t.id.is_empty());
        assert_eq!((t.start.x, t.start.y), (45.0, -45.0), "desde el clic");
        assert_eq!(doc.undo_groups.len(), 1, "un solo paso de deshacer");
        // La línea sigue en el dibujo, y ahora también se puede seguir el
        // recorrido que quedó encima de ella, pero no la huella.
        let again = Follow::start(&doc, vehicle(BUS), mailbox.open(0));
        assert!(again.lines.contains(&axis));
        assert_eq!(again.lines.len(), 2, "{:?}", again.lines);
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
    }

    /// La marca de un clic que el vehículo no alcanza está en la capa del
    /// recorrido, pero no es parte de él: no se puede seguir.
    #[test]
    fn the_mark_of_a_missed_click_cannot_be_followed() {
        let mut doc = metric();
        let axis = add(&mut doc, line((0.0, 0.0), (80.0, 0.0)));
        let mut t = trajectory(&doc, axis, [0.0; 3], vehicle(BUS)).unwrap();
        t.clicks.push(Click { x: 40.0, y: 0.0 });
        t.steering.push(Steering::Waypoint { radius: None });
        t.trails.push(Vec::new());
        let t = apply(&mut doc, Change::New(t)).unwrap().unwrap();
        let marks: Vec<&EntityType> = t
            .entities
            .iter()
            .filter_map(|&h| doc.doc.get_entity(Handle::new(h)))
            .filter(|e| matches!(e, EntityType::Line(_)))
            .collect();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].common().layer, crate::draw::LAYER_PATH);
        assert!(!is_line(marks[0]));
    }
}
