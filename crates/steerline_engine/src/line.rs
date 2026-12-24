//! Una línea del dibujo que el vehículo recorre de punta a punta
//! (`Steering::Line`), con el centro del eje delantero sobre ella.
//!
//! La sigue como `pursuit::Law::Track` sigue el rastro del cursor: toma la
//! dirección de la línea un poco más adelante y corrige su distancia a ella
//! sin pasarse ni oscilar (se aparta alrededor de 1 cm al entrar a una curva de
//! 15 m de radio). Donde la línea gira más cerrada que el vehículo:
//!
//! - toma el giro por dentro, con un arco de su radio mínimo tangente a la
//!   línea antes y después de él, como lo toma un conductor (`Turn::inside`);
//! - si ese arco no cabe o pasaría lejos de la línea (un retorno más angosto
//!   que su círculo de giro, una esquina muy aguda), gira de más, se abre al
//!   otro lado y vuelve a ella con un arco al revés (`Turn::open`).
//!
//! Gira siempre hacia el lado de la línea, también en una vuelta en U o en un
//! rizo: los rumbos se miden seguidos (`Route::turned`), sin reducirlos a media
//! vuelta. Termina en el final de la línea o, si no llega a él, donde quedó. Se
//! rechaza una línea a la que el vehículo no vuelve (`LOST`).
//!
//! Los errores de dibujo no se recorren: un nudo de centímetros (`untangled`),
//! un gancho al final (`Route::unhooked`), una púa que vuelve sobre sus pasos
//! (`Route::unfolded`) o un escalón entre dos líneas mal unidas (`eased`).

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_3, PI, TAU};

use crate::path::{self, end_pose, Click, Pose, Segment, Solved, EXACT_RADIUS};
use crate::pursuit::{
    closest_along, distance, exact_tangent, point_along, wrap, Line, Settings, MIN_STEP,
};
use crate::vehicle::Vehicle;

/// Por qué se rechaza una línea: el vehículo no la puede seguir.
pub const LOST: &str = "line lost";
/// El recorrido (m) más largo que se calcula: una línea es un solo clic, por
/// larga que sea.
const LONGEST: f64 = 30_000.0;

/// A cuántos radios de giro de la línea se da por perdida. Al volver a una que
/// se dobla sobre sí misma, el vehículo llega a dos.
const REACH: f64 = 2.2;
/// A cuántos radios de la línea llega a lo más un giro abierto: los que pide
/// una línea doblada sobre sí misma.
const OPEN_REACH: f64 = 2.0;
/// Cuántos radios antes y después de donde va el vehículo se busca el punto de
/// la línea más cercano a él, para saber si la perdió.
const AROUND: f64 = 5.0;
/// El paso (m) con que se sigue la línea.
const STEP: f64 = MIN_STEP;
/// El largo ℓ (m) con que se corrige el rumbo: mira la dirección de la línea ℓ
/// más adelante y corrige la distancia a ella en 8 ℓ. Es más corto que en un
/// arrastre (`pursuit::Settings`) y no depende del vehículo: una línea dibujada
/// no tiembla como el cursor, y así todos van igual de pegados a ella.
const LENGTH: f64 = 0.5;
/// Un giro cuenta como más cerrado que el vehículo si su radio es menor que el
/// mínimo por más de esta proporción.
const TIGHT: f64 = 0.99;
/// Los radios, en radios mínimos del vehículo, con que toma un giro más cerrado
/// que él: uno un pelo mayor, que le deja corregir su distancia a la línea en la
/// curva, y si no cabe, el mínimo.
const RADII: [f64; 2] = [1.02, 1.0];
/// A cuántos radios de la línea pasa a lo más por dentro de un giro: lo que pide
/// una esquina viva de 110°.
const INSIDE_REACH: f64 = 0.75;
/// Se abre en vez de pasar por dentro si así se aparta de la línea menos de esta
/// proporción.
const OPEN_BELOW: f64 = 0.5;
/// Cuánto (m) se tiene que apartar de la línea el arco de un giro para que
/// cuente.
const COUNTS_FROM: f64 = 0.01;
/// Cuántos radios antes y después de un giro sale y llega a lo más, por dentro.
const INSIDE_LEG: f64 = 1.5;
/// Cuántos radios antes de un giro empieza a lo más a abrirse, y cuántos
/// después de él vuelve a lo más a la línea.
const OPEN_LEGS: (f64, f64) = (2.5, 4.0);
/// Los puntos desde los que se prueba abrirse, cada tantos radios.
const OPEN_EVERY: f64 = 0.25;
/// Cuántos radios de línea ahorra a lo más una S que toma dos giros juntos: más es
/// saltarse el tramo que los separa, como el de vuelta de un zigzag.
const SHORTCUT: f64 = 3.5;
/// Cuántos radios después de un giro que quedó como está dibujado vuelve el
/// vehículo a la línea: antes no puede empezar otro.
const RECOVERS: f64 = 2.0;
/// Desde cuántos radios antes del final se busca a lo más el arco que llega a él.
const FINISH: f64 = 6.0;
/// Un rizo de menos línea que esto (m) es un nudo: no se recorre.
const KNOT: f64 = 2.0;
/// A cuántos metros de sí misma se toca una línea que vuelve sobre sus pasos.
const TOUCHES: f64 = 0.1;
/// Un tramo final más corto que esto (m) y que un cuarto del radio, que se
/// desvía más de 60° de lo que trae la línea, es un gancho: no se recorre.
const HOOK: f64 = 1.0;
/// A cuántos metros de un doblez exacto se busca el giro que le da su lado.
const FOLDS: f64 = 20.0;
/// Cuánto (rad) se puede desviar del vehículo el recto que lo une a la línea.
const JOINS: f64 = 0.35;
/// Hasta cuántos metros se corre un extremo que prolonga la línea, aunque ella
/// vuelva a pasar por ahí, y a cuántos de ella un punto está encima (`trimmed`).
const EXTENDS: f64 = 10.0;
const ON_LINE: f64 = 1.0;
/// Los trozos de línea más cortos que esto (m) son restos de redondeo.
const CRUMB: f64 = 1e-4;

/// El recorrido del eje delantero, que está en `at`, por la línea de los puntos
/// `trail` hasta `click`, su final. Los puntos pueden estar a cualquier
/// distancia uno del otro. `Solved::Clamped` si termina a `miss` m del
/// final, porque la línea acaba en un giro más cerrado que el vehículo o justo
/// después.
pub fn solve(vehicle: &Vehicle, at: Pose, trail: &[Click], click: Click) -> Solved {
    let settings = Settings::track(vehicle, None);
    let radius = settings.limit(vehicle);
    let drawn = Route::new(untangled(dense(from_vehicle(at, trail, click))));
    let drawn = drawn.unhooked((radius / 4.0).min(HOOK));
    if drawn.turned.is_empty() || !(radius.is_finite() && radius > 0.0) {
        return Solved::Rejected(LOST);
    }
    // Con los giros cerrados cambiados o, si así la pierde, como están.
    let steps = [eased(&drawn, radius), drawn.clone()]
        .iter()
        .find_map(|route| follow(route, &drawn, at, settings.lookahead, radius));
    let Some(steps) = steps else {
        return Solved::Rejected(LOST);
    };
    let taken = |steps: &[Step]| steps.iter().filter_map(|s| s.by).collect::<Vec<_>>();
    if let Some((k, end)) = finish(&drawn, &steps, click, settings.lookahead, radius) {
        return Solved::Segments(joined(taken(&steps[..=k]).into_iter().chain(end)));
    }
    let segments = joined(taken(&steps));
    if segments.is_empty() {
        return Solved::Rejected(LOST);
    }
    Solved::Clamped {
        segments,
        miss: distance(steps[steps.len() - 1].place(), click),
    }
}

/// El arco tangente que lleva hasta `click`, el final de la línea `drawn`, y el
/// paso del que sale. De los pasos de los últimos `lookahead` m, el que deja una
/// curva más parecida a la de la línea. Si de ninguno se llega, el último de
/// los de más atrás que llega a no más de 90° de la línea, y solo si así se
/// salta menos línea de la que le falta al vehículo.
fn finish(
    drawn: &Route,
    steps: &[Step],
    click: Click,
    lookahead: f64,
    radius: f64,
) -> Option<(usize, Vec<Segment>)> {
    let last = steps.len() - 1;
    let laps = drawn.laps(steps[0].pose);
    let along = drawn.turned[drawn.turned.len() - 1] + laps;
    let back = |k: usize| (last - k) as f64 * STEP;
    // El arco desde el paso `k` y cuánto se desvía de la línea al llegar.
    let arc = |k: usize| {
        let Solved::Segments(end) = exact_tangent(steps[k].pose, click, radius) else {
            return None;
        };
        // A pocos centímetros del final, el arco exacto puede ser más cerrado
        // que el vehículo.
        let fits = end.iter().all(|s| match *s {
            Segment::Arc { radius: r, sweep } => r >= radius && sweep.abs() <= FRAC_PI_2,
            _ => true,
        });
        let off = (end_pose(steps[k].pose, &end).heading - along).abs();
        fits.then_some((off, end))
    };
    // Cuánto más curvo o más abierto que la línea es el arco desde cada paso.
    let mut best: Option<(f64, usize, Vec<Segment>)> = None;
    for k in (0..=last).rev().take_while(|&k| back(k) <= lookahead) {
        let Some((off, end)) = arc(k) else {
            continue;
        };
        let apart = off / distance(steps[k].place(), click).max(CRUMB);
        if best.as_ref().is_none_or(|b| apart < b.0) {
            best = Some((apart, k, end));
        }
        if apart <= 1.0 / EXACT_RADIUS {
            break;
        }
    }
    if let Some((_, k, end)) = best {
        return Some((k, end));
    }
    let far = (0..=last).rev().skip_while(|&k| back(k) <= lookahead);
    let (k, end) = far
        .take_while(|&k| back(k) <= FINISH * radius)
        .find_map(|k| {
            arc(k)
                .filter(|(off, _)| *off <= FRAC_PI_2)
                .map(|a| (k, a.1))
        })?;
    let path = Route::new(points_of(steps[k].pose, &end));
    let rest = &drawn.points[drawn.line().piece_of(steps[k].near)..];
    let skipped = path.strays(rest);
    let strays = Route::new(rest.iter().copied()).strays(&path.points);
    let misses = distance(steps[last].place(), click);
    (skipped.max(strays) < misses).then_some((k, end))
}

/// Puntos del recorrido `segments` desde `at`, a no más de `STEP` m uno del
/// otro.
fn points_of(at: Pose, segments: &[Segment]) -> Vec<Click> {
    let mut pose = at;
    let mut points = vec![Click { x: at.x, y: at.y }];
    for s in segments {
        let n = (path::length(s) / STEP).ceil().max(1.0);
        let part = match *s {
            Segment::Straight { length } => Segment::Straight { length: length / n },
            Segment::Arc { radius, sweep } => Segment::Arc {
                radius,
                sweep: sweep / n,
            },
            other => other,
        };
        for _ in 0..n as usize {
            pose = end_pose(pose, &[part]);
            points.push(Click {
                x: pose.x,
                y: pose.y,
            });
        }
    }
    points
}

/// Un paso del eje delantero por la línea: dónde queda, el tramo que lo llevó
/// ahí (el primero no lleva) y a cuántos metros de la línea dibujada va.
struct Step {
    pose: Pose,
    by: Option<Segment>,
    near: f64,
}

impl Step {
    fn place(&self) -> Click {
        Click {
            x: self.pose.x,
            y: self.pose.y,
        }
    }
}

/// Los pasos del eje delantero por `route`, la línea `drawn` con sus giros
/// cerrados cambiados (`eased`), desde `at` hasta quedar a un paso del final. La
/// regla de cada uno es la de `pursuit::Law::Track`. `None` si el vehículo se
/// aleja de la línea dibujada más de `REACH` radios.
fn follow(
    route: &Route,
    drawn: &Route,
    at: Pose,
    lookahead: f64,
    radius: f64,
) -> Option<Vec<Step>> {
    let line = route.line();
    let window = 2.0 * lookahead;
    // Un pelo menos que el límite, para que ningún arco quede bajo él por
    // redondeo.
    let sharpest = (1.0 - 1e-12) / radius;
    let laps = route.laps(at);
    let mut steps: Vec<Step> = Vec::new();
    let (mut pose, mut by, mut near) = (at, None, 0.0);
    loop {
        let here = Click {
            x: pose.x,
            y: pose.y,
        };
        near = closest_along(line, here, near, (near + window).min(line.end()));
        let on = point_along(line, near);
        let there = route.drawn_at(near);
        steps.push(Step {
            pose,
            by,
            near: there,
        });
        // Los giros cambiados pasan a `OPEN_REACH` radios de la línea a lo más:
        // cerca de ellos no hace falta medir.
        let lost = distance(on, here) > (REACH - OPEN_REACH) * radius && {
            let line = drawn.line();
            let (from, to) = (there - AROUND * radius, there + AROUND * radius);
            let nearest = closest_along(line, here, from.max(0.0), to.min(line.end()));
            distance(point_along(line, nearest), here) > REACH * radius
        };
        if lost || steps.len() as f64 * STEP > LONGEST {
            return None;
        }
        if line.end() - near <= STEP {
            return Some(steps);
        }
        let (sin, cos) = route.direction(near).sin_cos();
        let off = (pose.y - on.y) * cos - (pose.x - on.x) * sin;
        let ahead = route.direction((near + LENGTH).min(line.end()));
        let error = ahead + laps - (off / (8.0 * LENGTH)).atan() - pose.heading;
        let curvature = (error / LENGTH).clamp(-sharpest, sharpest);
        let segment = if curvature == 0.0 || 1.0 / curvature.abs() > EXACT_RADIUS {
            Segment::Straight { length: STEP }
        } else {
            Segment::Arc {
                radius: 1.0 / curvature.abs(),
                sweep: curvature * STEP,
            }
        };
        pose = end_pose(pose, &[segment]);
        by = Some(segment);
    }
}

/// El rastro `trail` de una línea que ahora va de `start` a `end`, porque se
/// movió uno de sus extremos: sin los puntos que quedaron más allá de él. Llega
/// hasta el más cercano; donde la línea vuelve a pasar casi igual de cerca,
/// hasta el del lado de ese extremo. Si el extremo se corrió hacia afuera, a
/// menos de 45° de como termina ahí la línea, la prolonga y no se quita ninguno,
/// salvo que esté a más de `EXTENDS` m y encima de la línea, que vuelve a pasar
/// por ahí: es un punto de ella.
pub fn trimmed(trail: &[Click], start: Click, end: Click) -> Vec<Click> {
    // Cuántos puntos quedan más allá de `at`, desde ese extremo hacia adentro.
    let beyond = |points: &mut dyn Iterator<Item = &Click>, at: Click| {
        let points: Vec<Click> = points.copied().collect();
        let apart: Vec<f64> = points.iter().map(|&p| distance(p, at)).collect();
        let least = apart.iter().copied().fold(f64::MAX, f64::min);
        if let [last, before, ..] = points[..] {
            let (u, v) = (
                (last.x - before.x, last.y - before.y),
                (at.x - last.x, at.y - last.y),
            );
            let outwards =
                u.0 * v.0 + u.1 * v.1 >= FRAC_1_SQRT_2 * distance(before, last) * apart[0];
            if outwards && (apart[0] <= EXTENDS || least > ON_LINE) {
                return 0;
            }
        }
        let mut k = apart.iter().position(|&d| d <= least + 1.0).unwrap_or(0);
        while apart.get(k + 1).is_some_and(|&d| d < apart[k]) {
            k += 1;
        }
        // El más cercano puede estar un poco más allá: tampoco cuenta.
        if k > 0 {
            k + 1
        } else {
            0
        }
    };
    let before = beyond(&mut trail.iter(), start);
    let after = beyond(&mut trail.iter().rev(), end);
    let kept = before..trail.len().saturating_sub(after);
    trail.get(kept).unwrap_or(&[]).to_vec()
}

/// Cuánta línea (m) le falta a la de `points` antes de su primer giro más
/// cerrado que `vehicle` para que alcance a tomarlo por dentro, partiendo de su
/// comienzo. En una cerrada, que parte donde sea, se retrocede eso.
pub fn short_of_a_turn(vehicle: &Vehicle, points: &[Click]) -> f64 {
    let radius = Settings::track(vehicle, None).limit(vehicle);
    if !(radius.is_finite() && radius > 0.0) {
        return 0.0;
    }
    let mut along = 0.0;
    let near = points.windows(2).take_while(|w| {
        along += distance(w[0], w[1]);
        along <= AROUND * radius
    });
    let near = points.iter().take(near.count() + 2).copied().collect();
    let route = Route::new(dense(near));
    let turns = route.tight(radius * TIGHT);
    let first = turns
        .into_iter()
        .find(|&t| route.asks(t, radius) >= COUNTS_FROM);
    let needs = |turn| route.legs(turn, RADII[0] * radius).0 - route.along[turn.0];
    first.map_or(0.0, |turn| needs(turn).max(0.0))
}

/// La línea que recorre un vehículo que está en `at`: la de los puntos `trail`
/// y `click`, desde él. Si está al lado de ella, no hay un recto que los una,
/// que sería una esquina: parte del punto que tiene al lado, y el vehículo se
/// acerca de a poco (`follow`).
fn from_vehicle(at: Pose, trail: &[Click], click: Click) -> Vec<Click> {
    let start = Click { x: at.x, y: at.y };
    let points = trail.iter().copied().chain([click]);
    let mut from = start;
    if let [a, b] = points.clone().take(2).collect::<Vec<_>>()[..] {
        let size = distance(a, b).max(CRUMB);
        let ahead = (start.x - a.x) * (b.x - a.x) + (start.y - a.y) * (b.y - a.y);
        let straight = (a.y - start.y).atan2(a.x - start.x);
        if ahead <= 0.0 && wrap(straight - at.heading).abs() > JOINS {
            from = between(a, b, ahead / (size * size));
        }
    }
    std::iter::once(from).chain(points).collect()
}

/// `points`, con más puntos entre los que están a más de `STEP` m uno del otro.
fn dense(points: Vec<Click>) -> Vec<Click> {
    let mut out: Vec<Click> = Vec::with_capacity(points.len());
    for point in points {
        if let Some(&last) = out.last() {
            let n = (distance(last, point) / STEP).ceil();
            // Hasta un punto que no es un número, o más lejos de lo que se
            // recorre, no se rellena.
            if n.is_finite() && n * STEP <= LONGEST {
                out.extend((1..n as usize).map(|k| between(last, point, k as f64 / n)));
            }
        }
        out.push(point);
    }
    out
}

/// El punto a `t` (de 0 a 1) del recto de `a` a `b`.
fn between(a: Click, b: Click, t: f64) -> Click {
    Click {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    }
}

/// `points` sin los rizos ni las púas de menos de `KNOT` m de línea, que son
/// errores de dibujo: donde la línea vuelve a pasar por el mismo lugar, más o
/// menos en la misma dirección, sigue desde la primera vez.
fn untangled(points: Vec<Click>) -> Vec<Click> {
    // Los puntos que quedan, cada uno con cuánta línea había hasta él.
    let mut out: Vec<(Click, f64)> = Vec::with_capacity(points.len());
    let mut along = 0.0;
    for point in points {
        let size = out.last().map_or(0.0, |&(last, _)| distance(last, point));
        if size.is_nan() {
            continue;
        }
        let from = along;
        along += size;
        // El primer tramo de los últimos `KNOT` m que toca el que llega a
        // `point`, y en qué parte.
        let recent = out.partition_point(|q| q.1 < from - KNOT);
        let found = (recent..out.len().saturating_sub(2)).find_map(|j| {
            let ((a, s), (b, _), (last, _)) = (out[j], out[j + 1], out[out.len() - 1]);
            let long = distance(a, b);
            let same = (point.x - last.x) * (b.x - a.x) + (point.y - last.y) * (b.y - a.y);
            // Una que vuelve en contra es un fondo de saco: se recorre.
            if same < -0.5 * size * long {
                return None;
            }
            let (gap, t, u) = meet((a, b), (last, point));
            let loops = from + u * size - (s + t * long);
            let touches = gap == 0.0 || (gap <= TOUCHES && loops > 4.0 * gap + STEP);
            (touches && loops > CRUMB && loops <= KNOT).then_some((j, t, s + t * long))
        });
        if let Some((j, t, s)) = found {
            let again = between(out[j].0, out[j + 1].0, t);
            out.truncate(j + 1);
            out.push((again, s));
        }
        out.push((point, along));
    }
    out.into_iter().map(|(p, _)| p).collect()
}

/// A cuántos metros pasan uno del otro los rectos `a` y `b`, y en qué parte de
/// cada uno (de 0 a 1).
fn meet(a: (Click, Click), b: (Click, Click)) -> (f64, f64, f64) {
    let vector = |p: Click, q: Click| (q.x - p.x, q.y - p.y);
    let (u, v, w) = (vector(a.0, a.1), vector(b.0, b.1), vector(a.0, b.0));
    let cross = |p: (f64, f64), q: (f64, f64)| p.0 * q.1 - p.1 * q.0;
    let (t, s) = (cross(w, v) / cross(u, v), cross(w, u) / cross(u, v));
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s) {
        return (0.0, t, s);
    }
    // Si no se cruzan, lo más cerca que pasan es en un extremo de uno de ellos.
    let foot = |p: Click, (q, d): (Click, (f64, f64))| {
        let to = vector(q, p);
        let t = ((to.0 * d.0 + to.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
        ((to.0 - d.0 * t).hypot(to.1 - d.1 * t), t)
    };
    let on_a = [(b.0, 0.0), (b.1, 1.0)].map(|(p, end)| {
        let (gap, t) = foot(p, (a.0, u));
        (gap, t, end)
    });
    let on_b = [(a.0, 0.0), (a.1, 1.0)].map(|(p, end)| {
        let (gap, t) = foot(p, (b.0, v));
        (gap, end, t)
    });
    on_a.into_iter()
        .chain(on_b)
        .min_by(|p, q| p.0.total_cmp(&q.0))
        .unwrap_or((f64::INFINITY, 0.0, 0.0))
}

/// `segments` con los rectos seguidos unidos en uno.
fn joined(segments: impl IntoIterator<Item = Segment>) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::new();
    for segment in segments {
        match (out.last_mut(), segment) {
            (Some(Segment::Straight { length }), Segment::Straight { length: more }) => {
                *length += more;
            }
            _ => out.push(segment),
        }
    }
    out
}

/// Una polilínea sin puntos repetidos, con su largo y su rumbo seguidos.
#[derive(Clone)]
struct Route {
    points: Vec<Click>,
    /// El largo (m) hasta cada punto.
    along: Vec<f64>,
    /// El rumbo (rad) de cada tramo: el del primero más lo que la línea gira
    /// hasta él.
    turned: Vec<f64>,
    /// A cuántos metros de la línea dibujada corresponde cada punto.
    drawn: Vec<f64>,
}

impl Route {
    /// La línea dibujada de `points`.
    fn new(points: impl IntoIterator<Item = Click>) -> Route {
        let mut route = Route::mapped(points.into_iter().map(|p| (p, 0.0)));
        route.drawn.clone_from(&route.along);
        route
    }

    /// La polilínea de `points`, cada uno con a cuántos metros de la línea
    /// dibujada corresponde.
    fn mapped(points: impl IntoIterator<Item = (Click, f64)>) -> Route {
        let mut route = Route {
            points: Vec::new(),
            along: Vec::new(),
            turned: Vec::new(),
            drawn: Vec::new(),
        };
        for (point, drawn) in points {
            let mut along = 0.0;
            if let Some(&last) = route.points.last() {
                let size = distance(last, point);
                if size.is_nan() || size <= CRUMB {
                    continue;
                }
                let heading = (point.y - last.y).atan2(point.x - last.x);
                route.turned.push(match route.turned.last() {
                    Some(&before) => before + wrap(heading - before),
                    None => heading,
                });
                along = route.along[route.along.len() - 1] + size;
            }
            route.points.push(point);
            route.along.push(along);
            route.drawn.push(drawn);
        }
        route.unfolded()
    }

    /// Un doblez exacto, de media vuelta justa, no tiene lado: va al contrario
    /// del giro de más de 90° más cercano a él, para que una línea que vuelve
    /// sobre sus pasos y sigue no sume una vuelta.
    fn unfolded(mut self) -> Route {
        let exact = |turn: f64| turn.abs() > PI - 1e-6;
        for k in 1..self.turned.len() {
            let turn = self.turn(k, k);
            if !exact(turn) {
                continue;
            }
            let apart = |j: usize| (self.along[j] - self.along[k]).abs();
            let sharp = |j: usize| self.turn(j, j).abs() > FRAC_PI_2;
            let before = (1..k).rev().take_while(|&j| apart(j) <= FOLDS);
            // Los dobleces exactos que siguen todavía no tienen lado.
            let after = (k + 1..self.turned.len()).take_while(|&j| apart(j) <= FOLDS);
            let other = (before.into_iter().find(|&j| sharp(j)).into_iter())
                .chain(
                    after
                        .into_iter()
                        .find(|&j| sharp(j) && !exact(self.turn(j, j))),
                )
                .min_by(|&a, &b| apart(a).total_cmp(&apart(b)));
            if other.is_some_and(|j| self.turn(j, j) * turn > 0.0) {
                for t in &mut self.turned[k..] {
                    *t -= TAU.copysign(turn);
                }
            }
        }
        self
    }

    /// Sin su gancho final de menos de `most` m, si lo tiene (`HOOK`).
    fn unhooked(self, most: f64) -> Route {
        let pieces = self.turned.len();
        let short = self
            .along
            .partition_point(|s| self.along[pieces] - s > most);
        let before = short.max(1) - 1;
        let hook = (short.max(1)..pieces)
            .find(|&k| (self.turned[k] - self.turned[before]).abs() > FRAC_PI_3);
        match hook {
            Some(k) if k > 1 => Route::new(self.points[..=k].iter().copied()),
            _ => self,
        }
    }

    /// Las vueltas enteras (rad) que el rumbo de `at`, en su comienzo, lleva de
    /// más.
    fn laps(&self, at: Pose) -> f64 {
        TAU * ((at.heading - self.turned[0]) / TAU).round()
    }

    /// Cuánto (m) se apartan a lo más `points` de ella.
    fn strays(&self, points: &[Click]) -> f64 {
        let line = self.line();
        let nearest = |p| point_along(line, closest_along(line, p, 0.0, line.end()));
        points
            .iter()
            .map(|&p| distance(nearest(p), p))
            .fold(0.0, f64::max)
    }

    /// A cuántos metros de la línea dibujada corresponde el punto a `s` m.
    fn drawn_at(&self, s: f64) -> f64 {
        let k = self.line().piece_of(s);
        let t = (s - self.along[k]) / (self.along[k + 1] - self.along[k]);
        self.drawn[k] + (self.drawn[k + 1] - self.drawn[k]) * t.clamp(0.0, 1.0)
    }

    fn line(&self) -> Line<'_> {
        Line::new(&self.points, &self.along)
    }

    /// El rumbo a `s` m, con la cuerda de ±`LENGTH` m, que suaviza los quiebres.
    fn direction(&self, s: f64) -> f64 {
        let line = self.line();
        let a = point_along(line, (s - LENGTH).max(0.0));
        let b = point_along(line, (s + LENGTH).min(line.end()));
        let here = self.turned[line.piece_of(s)];
        if distance(a, b) <= 1e-9 {
            return here;
        }
        here + wrap((b.y - a.y).atan2(b.x - a.x) - here)
    }

    /// Los giros de la línea más cerrados que `radius`: del primer vértice al
    /// último de cada uno (el vértice k va entre los tramos k − 1 y k). Dos
    /// seguidos hacia el mismo lado que no caben uno por uno, porque los arcos
    /// de ese radio que los reemplazarían se montan, son uno solo.
    fn tight(&self, radius: f64) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for k in 1..self.turned.len() {
            let length = (self.along[k + 1] - self.along[k - 1]) / 2.0;
            if self.turn(k, k).abs() * radius <= length {
                continue;
            }
            match out.last_mut() {
                Some(t) if t.1 + 1 == k && self.turn(k - 1, k - 1) * self.turn(k, k) > 0.0 => {
                    t.1 = k;
                }
                _ => out.push((k, k)),
            }
        }
        let mut joined: Vec<(usize, usize)> = Vec::with_capacity(out.len());
        for mut turn in out {
            while let Some(&before) = joined.last() {
                let same = self.turn(before.0, before.1) * self.turn(turn.0, turn.1) > 0.0;
                let apart = self.along[turn.0] - self.along[before.1];
                if !same || apart >= self.legs(before, radius).1 + self.legs(turn, radius).0 {
                    break;
                }
                turn.0 = before.0;
                joined.pop();
            }
            joined.push(turn);
        }
        joined
    }

    /// Cuánta línea (m) pide, antes del vértice `first` y después del `last`, el
    /// arco de `radius` tangente a ella que reemplaza el giro entre los dos: a
    /// radius · tan(θ/2) del cruce de los tramos de antes y de después. A lo
    /// más `INSIDE_LEG` radios, también si da media vuelta o más.
    fn legs(&self, (first, last): (usize, usize), radius: f64) -> (f64, f64) {
        let most = INSIDE_LEG * radius;
        let turn = self.turn(first, last).abs();
        if turn >= PI - 1e-3 {
            return (most, most);
        }
        let (a, b) = (self.points[first], self.points[last]);
        let (d, u, v) = (
            (b.x - a.x, b.y - a.y),
            self.turned[first - 1].sin_cos(),
            self.turned[last].sin_cos(),
        );
        // Del primer vértice al cruce, y del cruce al último.
        let cross = u.1 * v.0 - u.0 * v.1;
        let to = (d.0 * v.0 - d.1 * v.1) / cross;
        let from = (u.1 * d.1 - u.0 * d.0) / cross;
        let tangent = radius * (turn / 2.0).tan();
        let leg = |apart: f64| (tangent - apart).clamp(0.0, most);
        (leg(to), leg(from))
    }

    /// Cuánto (m) se aparta un giro que queda como está dibujado: lo que pide su
    /// esquina a un vehículo de radio mínimo `radius`.
    fn asks(&self, (first, last): (usize, usize), radius: f64) -> f64 {
        let half = self.turn(first, last).abs().min(2.0 * FRAC_PI_3) / 2.0;
        radius * (1.0 / half.cos() - 1.0)
    }

    /// Cuánto gira la línea del vértice `first` al `last`, los dos incluidos.
    fn turn(&self, first: usize, last: usize) -> f64 {
        self.turned[last] - self.turned[first - 1]
    }

    /// La paralela al tramo `k` a `side` m de él (> 0 a su izquierda): su primer
    /// punto y el vector hasta el último.
    fn parallel(&self, k: usize, side: f64) -> (Click, (f64, f64)) {
        let (a, b) = (self.points[k], self.points[k + 1]);
        let (sin, cos) = self.turned[k].sin_cos();
        let from = Click {
            x: a.x - sin * side,
            y: a.y + cos * side,
        };
        (from, (b.x - a.x, b.y - a.y))
    }

    /// Dónde (m) queda el punto `t` (de 0 a 1) del tramo `k`.
    fn at(&self, k: usize, t: f64) -> f64 {
        self.along[k] + (self.along[k + 1] - self.along[k]) * t
    }
}

/// `route` con cada giro más cerrado que el vehículo, de radio mínimo
/// `radius`, cambiado por uno que sí puede dar (`Turn`): por dentro o
/// abriéndose, el que menos se aparta de la línea. Dos seguidos a lados
/// contrarios que no caben uno por uno (un escalón, un cambio de pista), por una
/// S, si así se aparta menos. Queda igual donde no cabe ninguno: ahí el vehículo
/// hace lo que puede (`follow`).
fn eased(route: &Route, radius: f64) -> Route {
    let asks = |turn: (usize, usize)| route.asks(turn, radius);
    let turns: Vec<(usize, usize)> = route
        .tight(radius * TIGHT)
        .into_iter()
        .filter(|&turn| asks(turn) >= COUNTS_FROM)
        .collect();
    let first_of = |k: usize| turns.get(k).map_or(route.turned.len(), |t| t.0);
    let fits =
        |how: &dyn Fn(f64) -> Option<(f64, Turn)>| RADII.iter().find_map(|r| how(radius * r));
    let alone = |k: usize, room: Room| {
        let room = room.until(first_of(k + 1));
        let side = route.turn(turns[k].0, turns[k].1);
        let inside = fits(&|radius| Turn::inside(route, turns[k], room, radius));
        let open = fits(&|radius| Turn::open(route, turns[k], side, room, radius));
        match (inside, open) {
            (Some(inside), Some(open)) if open.0 < OPEN_BELOW * inside.0 => Some(open),
            (inside, open) => inside.or(open),
        }
    };
    let together = |k: usize, room: Room| {
        let (a, b) = (turns[k], *turns.get(k + 1)?);
        let side = route.turn(a.0, a.1);
        let apart = route.along[b.0] - route.along[a.1];
        let needs = route.legs(a, radius).1 + route.legs(b, radius).0;
        if side * route.turn(b.0, b.1) >= 0.0 || apart >= needs {
            return None;
        }
        let room = room.until(first_of(k + 2));
        fits(&|radius| {
            Turn::open(route, (a.0, b.1), side, room, radius)
                .filter(|(_, turn)| turn.arrives - turn.leaves - turn.length() <= SHORTCUT * radius)
        })
    };
    // Dónde puede ir el giro que sigue al `k`, cambiado por `turn` o igual.
    let after = |k: usize, room: Room, turn: Option<&Turn>| match turn {
        Some(turn) => Room::new(turn.arrives),
        None => Room {
            lost: (
                room.lost.0.min(route.along[turns[k].0]),
                route.along[turns[k].1] + RECOVERS * radius,
            ),
            ..room
        },
    };
    // Cuánto se aparta el giro `k` solo, y dónde puede ir el que sigue.
    let costs = |k: usize, room: Room| {
        if k >= turns.len() {
            return (0.0, room);
        }
        let one = alone(k, room);
        let turn = one.as_ref().map(|t| &t.1);
        let strays = one.as_ref().map_or(asks(turns[k]), |t| t.0);
        (strays, after(k, room, turn))
    };
    let drawn = |from: usize, to: usize| {
        let along = route.along[from..to].iter().copied();
        route.points[from..to].iter().copied().zip(along)
    };
    let mut points: Vec<(Click, f64)> = Vec::with_capacity(route.points.len());
    // El primer punto que falta copiar.
    let mut next = 0;
    let mut room = Room::new(0.0);
    let mut k = 0;
    while k < turns.len() {
        // Uno por uno o los dos juntos, con lo que cada opción deja para el que
        // sigue.
        let both = together(k, room).filter(|(strays, turn)| {
            let (first, then) = costs(k, room);
            let (second, then) = costs(k + 1, then);
            let apart = first.max(second).max(costs(k + 2, then).0);
            let next = costs(k + 2, after(k + 1, room, Some(turn))).0;
            strays.max(next) < apart
        });
        let used = 1 + usize::from(both.is_some());
        let easier = both.or_else(|| alone(k, room)).map(|(_, turn)| turn);
        room = after(k, room, easier.as_ref());
        if let Some(turn) = easier {
            points.extend(drawn(next, next.max(turn.from + 1)));
            points.extend(turn.points());
            next = turn.to + 1;
        }
        k += used;
    }
    points.extend(drawn(next, route.points.len()));
    Route::mapped(points)
}

/// Dónde puede ir un giro.
#[derive(Clone, Copy)]
struct Room {
    /// Desde dónde (m) queda línea, después del giro de antes.
    free: f64,
    /// Entre qué metros el vehículo va fuera de la línea, por un giro que quedó
    /// como está dibujado.
    lost: (f64, f64),
    /// El vértice en que empieza el giro que sigue.
    until: usize,
}

impl Room {
    fn new(free: f64) -> Room {
        Room {
            free,
            lost: (f64::MAX, f64::MIN),
            until: usize::MAX,
        }
    }

    fn until(self, until: usize) -> Room {
        Room { until, ..self }
    }

    /// Si un giro puede salir de la línea a `s` m.
    fn leaves(&self, s: f64) -> bool {
        s >= self.free && !(s > self.lost.0 - 1e-6 && s < self.lost.1)
    }
}

/// Si el punto `t` de un tramo cae en él (de 0 a 1), con holgura de redondeo:
/// el que cae justo entre dos tramos es de alguno.
fn within(t: f64) -> bool {
    (-1e-6..=1.0 + 1e-6).contains(&t)
}

/// Un arco: su centro, su radio, el rumbo con que sale y cuánto gira (rad, > 0 a
/// la izquierda).
#[derive(Clone, Copy)]
struct Bend {
    center: Click,
    radius: f64,
    heading: f64,
    sweep: f64,
}

impl Bend {
    /// Los puntos del arco, a no más de `every` m uno del otro.
    fn points(self, every: f64) -> impl Iterator<Item = Click> {
        let n = (self.radius * self.sweep.abs() / every).ceil().max(1.0) as usize;
        let side = self.sweep.signum() * self.radius;
        (0..=n).map(move |k| {
            let (sin, cos) = (self.heading + self.sweep * k as f64 / n as f64).sin_cos();
            Click {
                x: self.center.x + side * sin,
                y: self.center.y - side * cos,
            }
        })
    }
}

/// Lo que reemplaza un giro de la línea más cerrado que el vehículo.
struct Turn {
    /// El tramo de la línea del que sale y aquel al que llega.
    from: usize,
    to: usize,
    /// Dónde (m) sale de la línea y dónde llega a ella.
    leaves: f64,
    arrives: f64,
    bends: Vec<Bend>,
}

impl Turn {
    /// Su largo (m).
    fn length(&self) -> f64 {
        let long = |b: &Bend| b.radius * b.sweep.abs();
        self.bends.iter().map(long).sum()
    }

    /// Sus puntos, repartidos por igual en la parte de la línea que reemplaza.
    fn points(&self) -> Vec<(Click, f64)> {
        let points: Vec<Click> = self.bends.iter().flat_map(|b| b.points(MIN_STEP)).collect();
        let each = (self.arrives - self.leaves) / (points.len() - 1) as f64;
        (0..)
            .map(|k| self.leaves + each * f64::from(k))
            .zip(points)
            .map(|(s, p)| (p, s))
            .collect()
    }

    /// Por dentro: el arco de `radius` tangente a la línea antes y después del
    /// giro entre los vértices `first` y `last`. Su centro es el cruce de las
    /// paralelas a los dos tramos a `radius` de distancia, del lado del giro. Va
    /// con cuánto (m) se aparta de la línea; `None` si no cabe en `room` o pasa a
    /// más de `INSIDE_REACH` radios de ella.
    fn inside(
        route: &Route,
        (first, last): (usize, usize),
        room: Room,
        radius: f64,
    ) -> Option<(f64, Turn)> {
        let side = radius * route.turn(first, last).signum();
        for to in last..room.until {
            if route.along[to] - route.along[last] > INSIDE_LEG * radius {
                break;
            }
            let (q, v) = route.parallel(to, side);
            for from in (0..first).rev() {
                let end = route.along[from + 1];
                if end < room.free || route.along[first] - end > INSIDE_LEG * radius {
                    break;
                }
                let sweep = route.turned[to] - route.turned[from];
                if sweep * side <= 0.0 || sweep.abs() >= PI {
                    continue;
                }
                let (p, u) = route.parallel(from, side);
                let cross = u.0 * v.1 - u.1 * v.0;
                let between = (q.x - p.x, q.y - p.y);
                let leaves = (between.0 * v.1 - between.1 * v.0) / cross;
                let arrives = (between.0 * u.1 - between.1 * u.0) / cross;
                let s = route.at(from, leaves);
                if !within(leaves) || !within(arrives) || !room.leaves(s) {
                    continue;
                }
                let center = Click {
                    x: p.x + u.0 * leaves,
                    y: p.y + u.1 * leaves,
                };
                let strays = route.points[from + 1..=to]
                    .iter()
                    .map(|&p| (distance(p, center) - radius).abs())
                    .fold(0.0, f64::max);
                let turn = Turn {
                    from,
                    to,
                    leaves: s,
                    arrives: route.at(to, arrives),
                    bends: vec![Bend {
                        center,
                        radius,
                        heading: route.turned[from],
                        sweep,
                    }],
                };
                return (strays <= INSIDE_REACH * radius).then_some((strays, turn));
            }
        }
        None
    }

    /// Abriéndose: un arco de `radius` hacia el lado de `side` (> 0 a la
    /// izquierda) que gira más que la línea y otro al revés que vuelve a ella,
    /// tangente. Sale del punto antes del giro desde el que menos se aparta de la
    /// línea; los demás datos, como en `inside`. `None` si no cabe o se aparta
    /// más de `OPEN_REACH` radios.
    fn open(
        route: &Route,
        turn: (usize, usize),
        side: f64,
        room: Room,
        radius: f64,
    ) -> Option<(f64, Turn)> {
        let (first, leg) = (route.along[turn.0], OPEN_LEGS.0 * radius);
        let starts = (0..)
            .map(|k| first - f64::from(k) * OPEN_EVERY * radius)
            .take_while(|&s| s > room.free && first - s <= leg)
            .chain((first - room.free <= leg).then_some(room.free));
        starts
            .filter(|&s| room.leaves(s))
            .filter_map(|s| Turn::open_from(route, s, turn, side, room.until, radius))
            .map(|open| (open.strays(route, turn), open))
            .filter(|&(strays, _)| strays <= OPEN_REACH * radius + COUNTS_FROM)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// `open` desde el punto de la línea a `s` m: el primer tramo después del
    /// giro al que llega, antes del vértice `until`.
    fn open_from(
        route: &Route,
        s: f64,
        (first, last): (usize, usize),
        side: f64,
        until: usize,
        radius: f64,
    ) -> Option<Turn> {
        let line = route.line();
        let (from, start) = (line.piece_of(s).min(first - 1), point_along(line, s));
        let heading = route.turned[from];
        let side = radius * side.signum();
        let (sin, cos) = heading.sin_cos();
        let center = Click {
            x: start.x - sin * side,
            y: start.y + cos * side,
        };
        for to in last..until {
            if route.along[to] - route.along[last] > OPEN_LEGS.1 * radius {
                break;
            }
            // El segundo centro va por la paralela al tramo, del otro lado, a
            // dos radios del primero.
            let (q, v) = route.parallel(to, -side);
            let (dx, dy) = (q.x - center.x, q.y - center.y);
            let size = v.0 * v.0 + v.1 * v.1;
            let half = (dx * v.0 + dy * v.1) / size;
            let rest = half * half - (dx * dx + dy * dy - 4.0 * radius * radius) / size;
            if rest.is_nan() || rest < 0.0 {
                continue;
            }
            let arrives = rest.sqrt() - half;
            if !within(arrives) {
                continue;
            }
            let other = Click {
                x: q.x + v.0 * arrives,
                y: q.y + v.1 * arrives,
            };
            // El rumbo donde un arco pasa al otro, y cuánto gira de más.
            let between = (other.y - center.y).atan2(other.x - center.x);
            let passing = between + FRAC_PI_2.copysign(side);
            let more = wrap(passing - route.turned[to]);
            let sweep = route.turned[to] - heading + more;
            if more * side < 0.0 || sweep * side <= 0.0 || sweep.abs() >= TAU {
                continue;
            }
            return Some(Turn {
                from,
                to,
                leaves: s,
                arrives: route.at(to, arrives),
                bends: vec![
                    Bend {
                        center,
                        radius,
                        heading,
                        sweep,
                    },
                    Bend {
                        center: other,
                        radius,
                        heading: heading + sweep,
                        sweep: -more,
                    },
                ],
            });
        }
        None
    }

    /// Cuánto (m) se aparta a lo más de la línea, y la línea de él desde donde sale
    /// hasta el vértice `last`, el último del giro.
    fn strays(&self, route: &Route, (first, last): (usize, usize)) -> f64 {
        let own = Route::new(
            self.bends
                .iter()
                .flat_map(|b| b.points(b.radius * OPEN_EVERY / 2.0)),
        );
        let part = Route::new(route.points[self.from..=self.to + 1].iter().copied());
        let skipped = &route.points[first.min(self.from + 1)..=last];
        part.strays(&own.points).max(own.strays(skipped))
    }
}
