//! La geometría de una trayectoria a partir de sus clics: el recorrido, la
//! huella, lo que se dibuja de ella y su vista previa.
use std::borrow::Cow;

use ocs_plugin_api::host::PreviewWire;
use steerline_engine::free::{solve_curve, FreeSteer, Reverse, Steering};
use steerline_engine::kinematics::{simulate, simulate_from, units_at_from, Frame, UnitPose};
use steerline_engine::line;
pub use steerline_engine::path::fixed_arc_radius;
use steerline_engine::path::{
    cusps, end_pose, is_reverse, length, reverse_guide, reverse_steer, sample, solve_click,
    solve_fixed_arc, solve_tangent, solve_waypoint, stop_and_steer, Click, Path, Pose, Segment,
    Solved,
};
use steerline_engine::plan_view::{PlanPath, PlanView};
use steerline_engine::pursuit::{self, Settings};
use steerline_engine::reverse;
use steerline_engine::simulation::{
    simulate_with, stopped_turn_speeds, DrawnStep, Simulated, INVALID_SETTINGS, INVALID_STEPS,
    MISS_TOLERANCE, NO_CURVE, REVERSE,
};
use steerline_engine::speed::SpeedSettings;
use steerline_engine::sweep::{self, Sweep};
use steerline_engine::Vehicle;

use crate::store::Trajectory;

/// Paso de la simulación, en metros.
pub const STEP: f64 = 0.05;
/// Holgura de `s` al buscar los `Frame` de un tramo, en metros.
const S_EPS: f64 = 1e-6;
/// Color de vista previa de un tramo sobre la articulación máxima o plegado
/// (ACI 6, magenta).
const LIMIT_COLOR: [f32; 4] = [1.0, 0.0, 1.0, 1.0];
/// Color de vista previa (ACI 1, rojo) del arco limitado al radio mínimo y
/// de la línea hacia un punto al que no se puede llegar.
pub const WARNING_COLOR: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
/// Separación de los puntos del arco limitado en la vista previa, en metros.
const PREVIEW_ARC_STEP: f64 = 0.25;
/// Separación máxima (m) entre vértices de una transición en la polilínea.
const TRANSITION_VERTEX_STEP: f64 = 0.25;
/// Recorrido máximo, en metros, del tramo hacia el cursor que la vista
/// previa simula; más allá solo se muestra su eje.
pub const PREVIEW_REACH: f64 = 1000.0;
/// Puntos del eje del recorrido más allá de lo que se simula.
const PREVIEW_AXIS_POINTS: f64 = 200.0;
/// Hasta cuántos metros simula la vista previa a `STEP`: un recorrido más largo,
/// como el de una línea seguida, va a pasos más largos en proporción, hasta
/// ocho veces, y sin los puntos que no apartan sus líneas ni `THINNED` m, para
/// que mover el cursor cueste lo mismo.
const FINE_PREVIEW: f64 = 2000.0;
const THINNED: f64 = 0.005;
/// Cuántos puntos seguidos se quitan a lo más.
const THINNED_RUN: usize = 64;

/// Recorrido máximo, en metros, del tramo de un solo clic. Un clic más lejos
/// es un clic perdido, no un tramo que simular: dibujarlo costaría minutos.
pub const MAX_CLICK_TRAVEL: f64 = pursuit::MAX_TRAVEL;

/// Cuántos metros separan a lo más las siluetas de una línea que sigue el
/// vehículo (`line_stations`), y los puntos en que la simulación vuelve a
/// comparar con ella (`simulated_steps`).
const LINE_POSES_EVERY: f64 = 25.0;
/// En cuántas partes la dividen las siluetas si es más larga.
const MOST_LINE_POSES: f64 = 40.0;

/// El recorrido de `segments` (los de un clic) si pasa `MAX_CLICK_TRAVEL`.
pub fn too_long(segments: &[Segment]) -> Option<f64> {
    let travel: f64 = segments.iter().map(length).sum();
    (travel > MAX_CLICK_TRAVEL).then_some(travel)
}

/// Un clic con la forma de conducirlo.
pub type Step = (Click, Steering);

/// Los clics `clicks`, todos en modo arco.
#[cfg(test)]
pub fn arc_steps(clicks: &[Click]) -> Vec<Step> {
    clicks.iter().map(|&c| (c, Steering::Arc)).collect()
}

/// El rastro del paso `i` en `trails` (`Trajectory::trails`): vacío si no hay.
pub fn trail_of(trails: &[Vec<Click>], i: usize) -> &[Click] {
    trails.get(i).map_or(&[], Vec::as_slice)
}

/// Resuelve un clic desde `at`, con la dirección `steer` de la primera unidad:
/// el arco (o recto) tangente, o el giro libre. En modo arco la trayectoria del
/// eje delantero no depende de `steer`. Un `Waypoint` gira el volante
/// detenido desde `steer` y va con él fijo hasta el clic
/// (`path::stop_and_steer`); con articulación del bastidor, que no gira
/// detenida, es aquí el arco tangente, como el último clic, y hacia el clic
/// siguiente lo resuelve `toward`. No es para un paso `Pursuit`, que
/// necesita su rastro: `solve_step_on`.
pub fn solve_step(vehicle: &Vehicle, at: Pose, steer: f64, step: Step) -> Solved {
    debug_assert!(
        !matches!(
            step.1,
            Steering::Pursuit { .. }
                | Steering::Track { .. }
                | Steering::Line
                | Steering::Reverse(Reverse::Pursuit { .. })
        ),
        "un paso arrastrado se resuelve con su rastro (solve_step_on): {step:?}"
    );
    solve_step_on(vehicle, at, steer, step, &[])
}

/// `solve_step`, con el rastro `trail` del paso (`Trajectory::trails`): un paso
/// `Pursuit` persigue el rastro desde `at` y uno `Track` lo sigue, y terminan
/// en el clic (`pursuit::solve_planned`; sin rastro, como `Follow`); uno
/// `Line` recorre la línea del rastro y el clic (`line::solve`); los demás no
/// lo usan.
pub fn solve_step_on(
    vehicle: &Vehicle,
    at: Pose,
    steer: f64,
    step: Step,
    trail: &[Click],
) -> Solved {
    solve_step_planned(vehicle, at, steer, step, trail).0
}

/// `solve_step_on`, y el recorrido (m) del arrastre que un paso `Pursuit` deja
/// fuera porque desde el final de la persecución no se llegaba al clic
/// (`pursuit::solve_planned`); 0 en los demás pasos.
pub fn solve_step_planned(
    vehicle: &Vehicle,
    at: Pose,
    steer: f64,
    step: Step,
    trail: &[Click],
) -> (Solved, f64) {
    let pursue = |click, radius, reverse| {
        let settings = Settings::new(vehicle, radius, reverse);
        pursuit::solve_planned(vehicle, at, steer, trail, click, settings)
    };
    let solved = match step {
        (click, Steering::Pursuit { radius }) => return pursue(click, radius, false),
        (click, Steering::Track { radius }) => {
            let settings = Settings::track(vehicle, radius);
            return pursuit::solve_planned(vehicle, at, steer, trail, click, settings);
        }
        (click, Steering::Line) => line::solve(vehicle, at, trail, click),
        (click, Steering::Waypoint { radius }) => stop_and_steer(vehicle, at, steer, click, radius),
        (click, Steering::Reverse(Reverse::Pursuit { radius })) => {
            return pursue(click, radius, true)
        }
        (click, Steering::Arc) => solve_click(at, click, vehicle.min_front_axle_radius()),
        (click, Steering::FixedArc { radius }) => {
            solve_fixed_arc(at, click, fixed_arc_radius(vehicle, radius))
        }
        (click, Steering::Geometric { radius }) => {
            solve_tangent(at, click, fixed_arc_radius(vehicle, radius))
        }
        (click, Steering::Follow { radius }) => {
            solve_tangent(at, click, fixed_arc_radius(vehicle, radius))
        }
        (click, Steering::Free(free)) => {
            if vehicle.is_rear_only() {
                solve_tangent(at, click, free.radius_for(vehicle.min_front_axle_radius()))
            } else {
                solve_curve(
                    at,
                    steer,
                    click,
                    vehicle.steering_wheelbase(),
                    vehicle.front_steer_limit(),
                    &free,
                )
            }
        }
        (click, Steering::Reverse(how)) => reverse::solve(vehicle, at, steer, click, how),
    };
    (solved, 0.0)
}

/// La dirección δ con que parte el clic siguiente, tras `segments`, los de un
/// clic resuelto desde `at` con δ = `steer`, sea cual sea su modo: la que deja
/// el arrastre, que es la que verá `simulate`, sin pasar del tope del volante
/// (la rueda no gira más que su tope, y `solve_curve` rechaza un δ inicial
/// mayor). Es la única regla, al conducir, en la vista previa y al recalcular.
pub fn steer_after(vehicle: &Vehicle, at: Pose, steer: f64, segments: &[Segment]) -> f64 {
    steerline_engine::kinematics::steer_after(vehicle, at, steer, segments)
}

/// Los tramos de `solved` si hay (limitados o no).
fn segments_of(solved: Solved) -> Option<Vec<Segment>> {
    match solved {
        Solved::Segments(s) | Solved::Clamped { segments: s, .. } => Some(s),
        Solved::Rejected(_) => None,
    }
}

/// Los tramos de `solved`, sin copiarlos (`segments_of`).
fn solved_segments(solved: &Solved) -> Option<&[Segment]> {
    match solved {
        Solved::Segments(s) | Solved::Clamped { segments: s, .. } => Some(s.as_slice()),
        Solved::Rejected(_) => None,
    }
}

/// Por cada paso, con sus tramos (`solved_segments`), el recorrido (m) desde
/// el inicio hasta donde terminan; `None` el que no se conduce.
fn running_ends<'a>(steps: impl IntoIterator<Item = Option<&'a [Segment]>>) -> Vec<Option<f64>> {
    let mut travel = 0.0;
    steps
        .into_iter()
        .map(|segments| {
            travel += segments?.iter().map(length).sum::<f64>();
            Some(travel)
        })
        .collect()
}

/// El tramo de un clic Libre sin arrastre `step` (un `Steering::Waypoint`)
/// que parte de `at` con la dirección `steer`, resuelto de nuevo cuando el
/// clic siguiente `next` también lo es: llega a su punto con la tangente del
/// punto, o con el rumbo más cercano a ella desde el que `next` se alcanza
/// (`path::solve_waypoint`). Solo con articulación del bastidor, que no gira
/// detenida (`Vehicle::steers_in_place`): los demás vehículos giran el
/// volante detenido en cada clic, y su tramo no depende del siguiente. Los
/// tramos, dónde terminan y con qué dirección; `None` si el vehículo gira
/// detenido, si alguno no es `Waypoint` o si da lo mismo que `solved`, el
/// tramo que tenía como último clic. Es la única regla, al conducir, en la
/// vista previa y al resolver de nuevo una trayectoria (`walk`).
pub fn toward(
    vehicle: &Vehicle,
    at: Pose,
    steer: f64,
    step: Step,
    next: Step,
    solved: &[Segment],
) -> Option<(Vec<Segment>, Pose, f64)> {
    if vehicle.steers_in_place() {
        return None;
    }
    let (Steering::Waypoint { radius }, Steering::Waypoint { radius: then }) = (step.1, next.1)
    else {
        return None;
    };
    let limit = fixed_arc_radius(vehicle, radius);
    let next_limit = fixed_arc_radius(vehicle, then);
    // En la S, las ruedas pasan de un lado al otro a no más del ritmo de giro
    // por defecto del motor (5 km/h, 6 s de tope a tope).
    let reversal = FreeSteer::default().reversal_radius(vehicle.front_steer_limit());
    let again = solve_waypoint(at, step.0, next.0, limit, next_limit, reversal);
    let segments = segments_of(again)?;
    if segments == solved {
        return None;
    }
    let end_steer = steer_after(vehicle, at, steer, &segments);
    let end = end_pose(at, &segments);
    Some((segments, end, end_steer))
}

/// Un paso de `walk`: dónde parte el vehículo y con qué dirección, y cómo se
/// resolvió el paso al final.
#[derive(Debug, Clone, PartialEq)]
pub struct Walked {
    pub at: Pose,
    pub steer: f64,
    /// `Solved::Rejected` si ya no se alcanza: se salta.
    pub solved: Solved,
    /// El recorrido (m) del arrastre que un paso arrastrado deja fuera
    /// (`solve_step_planned`).
    pub left_out: f64,
}

/// Los pasos `steps`, con sus rastros `trails`, resueltos como al conducir
/// desde `start` con la dirección `start_steer`: cada uno desde donde quedó
/// el vehículo y con la dirección que dejó el anterior; uno que ya no se
/// alcanza se salta. Un clic Libre sin arrastre (`Steering::Waypoint`) gira
/// el volante detenido desde esa dirección (`solve_step`). Con articulación
/// del bastidor es primero el arco tangente, como el último clic al
/// conducir; si el paso siguiente que se alcanza es otro `Waypoint`, se
/// resuelve de nuevo hacia él (`toward`), siempre que desde ahí ese paso
/// también se alcance, como al dar ese clic. Uno por paso, en su orden.
pub fn walk(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
) -> Vec<Walked> {
    walk_until(vehicle, start, start_steer, steps, trails, |_, _| false)
}

/// El recorrido desde `start` de los pasos de `walk` que se alcanzan: el de
/// `solve_path_from` con los mismos pasos, sin resolverlos otra vez.
pub fn walked_path(start: Pose, walked: &[Walked]) -> Path {
    let segments = walked
        .iter()
        .filter_map(|w| segments_of(w.solved.clone()))
        .flatten()
        .collect();
    Path { start, segments }
}

/// Por cada clic del usuario (`nodes`, los pasos de `walked` en que terminan,
/// `Trajectory::node_ends`), el recorrido (m) desde el inicio hasta donde
/// termina (`ends_at`). Es lo que da `solve_path_nodes` con los mismos pasos,
/// sin resolverlos otra vez.
pub fn walked_ends(walked: &[Walked], nodes: &[usize]) -> Vec<Option<f64>> {
    let ends = running_ends(walked.iter().map(|w| solved_segments(&w.solved)));
    ends_at(&ends, nodes)
}

/// Un clic del usuario que el vehículo no alcanza.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Miss {
    /// Su paso.
    pub step: usize,
    /// Dónde está el punto que lo tenía que alcanzar (el centro del eje delantero
    /// o, en marcha atrás, el del trasero) cuando sigue hacia el clic siguiente.
    pub from: (f64, f64),
    pub click: Click,
}

/// Los clics del usuario (`nodes`, como en `walked_ends`) que `vehicle` no alcanza
/// al recorrer `steps` como en `walked`, en su orden: los que se salta y aquellos a los
/// que solo se acerca, porque piden un giro más cerrado que el mínimo. Una línea que se
/// acaba antes de que el vehículo pueda volver a ella (`Steering::Line`) termina donde
/// él quedó: no es un clic perdido.
pub fn misses(vehicle: &Vehicle, steps: &[Step], walked: &[Walked], nodes: &[usize]) -> Vec<Miss> {
    nodes
        .iter()
        .filter_map(|&step| {
            let (w, &(click, steering)) = (walked.get(step)?, steps.get(step)?);
            let driven = match &w.solved {
                Solved::Rejected(_) => &[][..],
                // Como al simular, llegar a menos de eso es llegar.
                Solved::Clamped { segments, miss }
                    if *miss > MISS_TOLERANCE && steering != Steering::Line =>
                {
                    segments
                }
                _ => return None,
            };
            let at = end_pose(w.at, driven);
            let guide = if steering.is_reverse() {
                vehicle.reverse_guide(at, steer_after(vehicle, w.at, w.steer, driven))
            } else {
                at
            };
            Some(Miss {
                step,
                from: (guide.x, guide.y),
                click,
            })
        })
        .collect()
}

/// `walk`, que termina en el primer paso que, con sus tramos, cumple `stop`, sin
/// seguir desde él: así un tramo de kilómetros no se arrastra entero para
/// saber la dirección con que parte el siguiente.
fn walk_until(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
    stop: impl Fn(Step, &[Segment]) -> bool,
) -> Vec<Walked> {
    let mut out: Vec<Walked> = Vec::with_capacity(steps.len());
    let (mut at, mut steer) = (start, start_steer);
    // El último `Waypoint` que se alcanzó, que el siguiente puede rehacer.
    let mut pending: Option<usize> = None;
    for (i, &step) in steps.iter().enumerate() {
        let trail = trail_of(trails, i);
        let resolved = pending.and_then(|p| {
            let before = &out[p];
            let solved = segments_of(before.solved.clone())?;
            let (again, end, end_steer) =
                toward(vehicle, before.at, before.steer, steps[p], step, &solved)?;
            let (next, left_out) = solve_step_planned(vehicle, end, end_steer, step, trail);
            matches!(next, Solved::Segments(_) | Solved::Clamped { .. })
                .then_some((p, again, end, end_steer, next, left_out))
        });
        if let Some((p, again, end, end_steer, next, left_out)) = resolved {
            out[p].solved = Solved::Segments(again);
            (at, steer) = (end, end_steer);
            let segments = segments_of(next.clone()).unwrap_or_default();
            out.push(Walked {
                at,
                steer,
                solved: next,
                left_out,
            });
            if stop(step, &segments) {
                return out;
            }
            steer = steer_after(vehicle, at, steer, &segments);
            at = end_pose(at, &segments);
            pending = matches!(step.1, Steering::Waypoint { .. }).then_some(i);
            continue;
        }
        let (solved, left_out) = solve_step_planned(vehicle, at, steer, step, trail);
        let from = (at, steer);
        if let Some(segments) = segments_of(solved.clone()) {
            if stop(step, &segments) {
                out.push(Walked {
                    at: from.0,
                    steer: from.1,
                    solved,
                    left_out,
                });
                return out;
            }
            steer = steer_after(vehicle, from.0, from.1, &segments);
            at = end_pose(from.0, &segments);
            pending = matches!(step.1, Steering::Waypoint { .. }).then_some(i);
        }
        out.push(Walked {
            at: from.0,
            steer: from.1,
            solved,
            left_out,
        });
    }
    out
}

/// El primer clic de `steps`, resueltos desde `start` como en `solve_path`,
/// cuyo tramo pasa `MAX_CLICK_TRAVEL`: su índice y su recorrido en metros. Sin
/// rastros (los pasos de una plantilla).
pub fn first_too_long(vehicle: &Vehicle, start: Pose, steps: &[Step]) -> Option<(usize, f64)> {
    first_too_long_from(vehicle, start, 0.0, steps, &[])
}

/// `first_too_long`, partiendo con la dirección `start_steer` y con los
/// rastros `trails` de los pasos (`Trajectory::trails`).
pub fn first_too_long_from(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
) -> Option<(usize, f64)> {
    // Una línea que se sigue tiene su propio largo máximo (`follow::broken`).
    let travel = |(_, steering): Step, segments: &[Segment]| match steering {
        Steering::Line => None,
        _ => too_long(segments),
    };
    walk_until(vehicle, start, start_steer, steps, trails, |step, s| {
        travel(step, s).is_some()
    })
    .into_iter()
    .zip(steps)
    .enumerate()
    .find_map(|(i, (w, &step))| Some((i, travel(step, &segments_of(w.solved)?)?)))
}

/// Por qué no se acepta un tramo de `travel` metros, sin la solicitud.
pub fn too_long_note(travel: f64) -> String {
    tr!(
        "geometry",
        "segment-too-long",
        travel = crate::i18n::fixed(travel, 0)
    )
}

/// El recorrido de `steps` desde `start`, con la dirección en 0: cada clic se
/// resuelve desde donde quedó el vehículo, y con la dirección que dejó, con el
/// anterior (tras un arco limitado, donde realmente llegó, no en el clic). Un
/// clic que ya no se puede conducir se salta. Sin rastros.
#[cfg(test)]
pub fn solve_path(vehicle: &Vehicle, start: Pose, steps: &[Step]) -> Path {
    solve_path_clicks(vehicle, start, steps).0
}

/// El recorrido de `t`: `solve_path_from` con sus pasos y sus rastros.
pub fn trajectory_path(t: &Trajectory) -> Path {
    solve_path_from(&t.vehicle, t.start, t.start_steer(), &t.steps(), &t.trails)
}

/// `solve_path`, partiendo con la dirección `start_steer` (la de una
/// trayectoria que sigue a otra: `Trajectory::start_steer`), con los rastros
/// `trails` de los pasos (`Trajectory::trails`).
pub fn solve_path_from(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
) -> Path {
    solve_path_ends(vehicle, start, start_steer, steps, trails).0
}

/// Las posturas del vehículo recorriendo `path`: desde `initial` si las hay
/// (una por unidad), y si no, alineado.
pub fn simulate_start(
    vehicle: &Vehicle,
    path: &Path,
    step: f64,
    initial: Option<&[UnitPose]>,
) -> Vec<Frame> {
    match initial {
        Some(units) => simulate_from(vehicle, path, step, units),
        None => simulate(vehicle, path, step),
    }
}

/// Cómo queda el vehículo de `t` al terminar su recorrido: la postura de cada
/// unidad (`Trajectory::initial_units`), con las unidades como las deja el
/// final, no alineadas. Desenganchada, la del tractor solo, que es el que
/// termina el recorrido. Vacío si el vehículo no se simula.
pub fn end_units(t: &Trajectory) -> Vec<[f64; 3]> {
    let (path, ends) = solve_path_nodes(
        &t.vehicle,
        t.start,
        t.start_steer(),
        &t.steps(),
        &t.trails,
        &t.node_ends(),
    );
    let initial = t.initial_poses();
    let parts = Parts::of(&t.vehicle, &path, initial.as_deref(), cut_of(t, &ends));
    parts
        .last()
        .map(|(_, frame)| {
            frame
                .units
                .iter()
                .map(|u| [u.axle.0, u.axle.1, u.heading])
                .collect()
        })
        .unwrap_or_default()
}

/// `solve_path` y, por cada clic que se conduce, el recorrido (m) desde el
/// inicio hasta donde terminan sus tramos.
#[cfg(test)]
pub fn solve_path_clicks(vehicle: &Vehicle, start: Pose, steps: &[Step]) -> (Path, Vec<f64>) {
    let (path, ends) = solve_path_ends(vehicle, start, 0.0, steps, &[]);
    (path, ends.into_iter().flatten().collect())
}

/// `solve_path` y, por cada clic de `steps`, el recorrido (m) desde el inicio
/// hasta donde terminan sus tramos; `None` el que no se conduce. Parte con la
/// dirección `start_steer`, con los rastros `trails` de los pasos.
fn solve_path_ends(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
) -> (Path, Vec<Option<f64>>) {
    path_and_ends(start, walk(vehicle, start, start_steer, steps, trails))
}

/// El recorrido desde `start` de los pasos de `walked` y, por cada uno, hasta dónde
/// llega (`running_ends`).
fn path_and_ends(start: Pose, walked: Vec<Walked>) -> (Path, Vec<Option<f64>>) {
    let ends = running_ends(walked.iter().map(|w| solved_segments(&w.solved)));
    let segments = walked
        .into_iter()
        .filter_map(|w| segments_of(w.solved))
        .flatten()
        .collect();
    (Path { start, segments }, ends)
}

/// `solve_path` y, por cada clic del usuario (`nodes`, los pasos de `steps` en que
/// terminan, `Trajectory::node_ends`), el recorrido (m) desde el inicio hasta
/// donde termina (`ends_at`). Parte con la dirección `start_steer`, con los
/// rastros `trails` de los pasos.
pub fn solve_path_nodes(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
    nodes: &[usize],
) -> (Path, Vec<Option<f64>>) {
    let (path, ends) = solve_path_ends(vehicle, start, start_steer, steps, trails);
    (path, ends_at(&ends, nodes))
}

/// De los finales `ends` de cada paso, el de cada clic del usuario, que termina en
/// el paso `nodes`. Si a ese no se llega, el del último paso de su rastro que se
/// conduce: el clic se acorta (`Steering::Follow`, de versiones anteriores).
/// `None` si no se conduce ninguno.
fn ends_at(ends: &[Option<f64>], nodes: &[usize]) -> Vec<Option<f64>> {
    let mut first = 0;
    nodes
        .iter()
        .map(|&i| {
            let own = ends.get(first..=i).unwrap_or_default();
            first = i + 1;
            own.iter().rev().find_map(|end| *end)
        })
        .collect()
}

/// El recorrido (m) de `t` desde el inicio hasta el final de cada clic del
/// usuario; `None` el que no se alcanza (`ends_at`).
pub fn click_ends(t: &Trajectory) -> Vec<Option<f64>> {
    let (steps, nodes) = (t.steps(), t.node_ends());
    solve_path_nodes(
        &t.vehicle,
        t.start,
        t.start_steer(),
        &steps,
        &t.trails,
        &nodes,
    )
    .1
}

/// El recorrido (m) desde el inicio hasta el nodo `k` (0 es el comienzo y k,
/// el final del clic k del usuario), con `ends` el recorrido hasta el final
/// de cada clic del usuario (`solve_path_nodes`): `None` si ese clic no se
/// conduce o no existe.
pub fn cut_from(ends: &[Option<f64>], k: usize) -> Option<f64> {
    if k == 0 {
        Some(0.0)
    } else {
        ends.get(k - 1).copied().flatten()
    }
}

/// Dónde se desengancha `t`, en m de recorrido, con `node_ends` el recorrido
/// hasta el final de cada clic del usuario (`solve_path_nodes`): su punto
/// (`Trajectory::uncoupled_at`) si el vehículo tiene remolques.
fn cut_of(t: &Trajectory, node_ends: &[Option<f64>]) -> Option<f64> {
    let k = t.uncoupled_at.filter(|_| t.vehicle.units.len() >= 2)?;
    cut_from(node_ends, k)
}

/// Dónde se desengancha `t`, en m de recorrido: `None` si no tiene punto, si
/// el vehículo es rígido o si el clic del punto no se conduce.
pub fn cut_at(t: &Trajectory) -> Option<f64> {
    t.uncoupled_at?;
    cut_of(t, &click_ends(t))
}

/// El recorrido dibujado de `steps` desde `start`, como `solve_path`, y cada
/// clic del usuario (los pasos de índice `nodes`) con el recorrido hasta su
/// final (`None` si no se conduce), como lo pide `simulate_with`. Los puntos del
/// rastro de un arrastre no cuentan: `simulate_with` mide, y numera, los clics del
/// usuario.
pub fn drawn_steps(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
    nodes: &[usize],
) -> (Path, Vec<DrawnStep>) {
    let (path, ends) = solve_path_nodes(vehicle, start, start_steer, steps, trails, nodes);
    let drawn = nodes
        .iter()
        .zip(ends)
        .map(|(&i, s_end)| DrawnStep {
            click: steps[i].0,
            s_end,
        })
        .collect();
    (path, drawn)
}

/// El recorrido dibujado de `t`, los pasos con que se simula y el recorrido
/// hasta el final de cada paso de `t`. Se simula por los clics del usuario
/// (`drawn_steps`) y, en las líneas que sigue, también por un punto cada
/// `LINE_POSES_EVERY` m: donde el volante no alcanza a girar lo que pide la
/// línea, el vehículo vuelve a partir de ella en el punto siguiente, y no recién
/// en su final.
fn simulated_steps(t: &Trajectory) -> (Path, Vec<DrawnStep>, Vec<Option<f64>>) {
    let steps = t.steps();
    let (drawn, step_ends) =
        solve_path_ends(&t.vehicle, t.start, t.start_steer(), &steps, &t.trails);
    let stations = divided(&followed_lines(&t.steering, &step_ends), LINE_POSES_EVERY);
    let mut on_lines = stations
        .iter()
        .copied()
        .zip(poses_at(&drawn, &stations))
        .peekable();
    let nodes = t.node_ends();
    // Un clic que se acortó termina donde lo dibujado, no en su último punto.
    let ends = ends_at(&step_ends, &nodes);
    let mut out = Vec::with_capacity(nodes.len() + stations.len());
    for (i, s_end) in nodes.into_iter().zip(ends) {
        while let Some((s, at)) = on_lines.next_if(|&(s, _)| s_end.is_some_and(|end| s < end)) {
            out.push(DrawnStep {
                click: Click { x: at.x, y: at.y },
                s_end: Some(s),
            });
        }
        out.push(DrawnStep {
            click: steps[i].0,
            s_end,
        });
    }
    (drawn, out, step_ends)
}

/// Las posturas del punto guía de `path` a los recorridos `stations` (m), que van
/// de menor a mayor.
fn poses_at(path: &Path, stations: &[f64]) -> Vec<Pose> {
    let (mut at, mut done, mut rest) = (path.start, 0.0, path.segments.as_slice());
    let mut poses = Vec::with_capacity(stations.len());
    for &s in stations {
        while let [segment, after @ ..] = rest {
            let long = length(segment);
            if done + long > s {
                break;
            }
            at = end_pose(at, std::slice::from_ref(segment));
            done += long;
            rest = after;
        }
        let part = &rest[..rest.len().min(1)];
        poses.push(end_pose(at, &truncated(part, s - done)));
    }
    poses
}

/// Los topes del perfil de velocidad de `t` con `settings`
/// (`speed::speed_profile_capped`): en cada clic que gira el volante en su
/// lugar, la mayor velocidad a la que Simular lo alcanza
/// (`simulation::stopped_turn_speeds`), con el tiempo de tope a tope de su
/// simulación (sin ella, la norma, 6 s), su margen de alcance y el peralte y
/// la fricción del perfil, hasta la velocidad máxima del perfil. Ninguno si
/// Simular no recorre la trayectoria (con marcha atrás, por ejemplo).
pub fn stopped_turn_caps(t: &Trajectory, settings: &SpeedSettings) -> Vec<(f64, f64)> {
    let (drawn, steps) = drawn_steps(
        &t.vehicle,
        t.start,
        t.start_steer(),
        &t.steps(),
        &t.trails,
        &t.node_ends(),
    );
    let simular = FreeSteer {
        radius: None,
        speed_kmh: settings.max_kmh,
        lock_to_lock_s: t
            .simulation
            .map_or(FreeSteer::default().lock_to_lock_s, |s| s.lock_to_lock_s),
        superelevation: settings.superelevation,
        friction: settings.friction,
        standard: settings.standard,
    };
    stopped_turn_speeds(&t.vehicle, &drawn, &steps, &simular, &t.simulation_options)
        .unwrap_or_default()
}

/// Los clics de una trayectoria resueltos de nuevo, como al conducir.
#[derive(Debug, Clone, PartialEq)]
pub struct Settled {
    /// Los clics que se alcanzan, en su orden, con su modo.
    pub steps: Vec<Step>,
    /// Los rastros de `steps`, como `Trajectory::trails`: vacío si no se dieron.
    pub trails: Vec<Vec<Click>>,
    /// Índice (en los clics dados) y motivo de cada clic que ya no se alcanza.
    pub dropped: Vec<(usize, &'static str)>,
    /// Índice de cada clic en arco cuyo tramo quedó limitado al radio mínimo y
    /// distancia, en metros, a la que termina de él.
    pub clamped: Vec<(usize, f64)>,
    /// Índice de cada clic arrastrado (`Steering::Pursuit`) que dejó fuera 1 m
    /// o más de su arrastre, porque desde el final de la persecución no se
    /// llegaba a él, y esos metros (`pursuit::solve_planned`).
    pub shortened: Vec<(usize, f64)>,
}

/// El recorrido (m) que un clic arrastrado tiene que dejar fuera de su arrastre
/// para que se avise.
pub const SHORTENED_NOTE: f64 = 1.0;

/// Resuelve `steps` desde `start` como al conducir: cada uno desde donde
/// quedó el vehículo, y con la dirección que dejó, con el anterior. Los que no
/// se alcanzan se quitan. Sin rastros.
#[cfg(test)]
pub fn settle(vehicle: &Vehicle, start: Pose, steps: &[Step]) -> Settled {
    settle_from(vehicle, start, 0.0, steps, &[])
}

/// `settle`, partiendo con la dirección `start_steer`, con los rastros
/// `trails` de los pasos (`Trajectory::trails`).
pub fn settle_from(
    vehicle: &Vehicle,
    start: Pose,
    start_steer: f64,
    steps: &[Step],
    trails: &[Vec<Click>],
) -> Settled {
    let mut out = Settled {
        steps: Vec::new(),
        trails: Vec::new(),
        dropped: Vec::new(),
        clamped: Vec::new(),
        shortened: Vec::new(),
    };
    let walked = walk(vehicle, start, start_steer, steps, trails);
    for (i, (&step, w)) in steps.iter().zip(walked).enumerate() {
        let trail = trail_of(trails, i);
        if w.left_out >= SHORTENED_NOTE && !matches!(w.solved, Solved::Rejected(_)) {
            out.shortened.push((i, w.left_out));
        }
        match w.solved {
            Solved::Segments(_) => {}
            Solved::Clamped { miss, .. } => out.clamped.push((i, miss)),
            Solved::Rejected(reason) => {
                out.dropped.push((i, reason));
                continue;
            }
        }
        out.steps.push(step);
        if !trails.is_empty() {
            out.trails.push(trail.to_vec());
        }
    }
    out
}

/// El recorrido que se dibuja: una polilínea `(x, y, bulge)` por tramo en un
/// mismo sentido de marcha, cortada en cada cúspide, del punto guía: el centro
/// del eje delantero hacia adelante (`path_polyline`) y el del eje trasero en
/// marcha atrás (`rear_polyline`). El eje delantero en marcha atrás se ve en
/// las trazas de sus ruedas.
pub fn path_polylines(path: &Path) -> Vec<Vec<(f64, f64, f64)>> {
    let mut out = Vec::new();
    let mut at = path.start;
    let mut rest = path.segments.as_slice();
    loop {
        let reverse = rest.first().is_some_and(is_reverse);
        let n = rest
            .iter()
            .position(|seg| is_reverse(seg) != reverse)
            .unwrap_or(rest.len());
        let (run, tail) = rest.split_at(n);
        out.push(if reverse {
            rear_polyline(at, run)
        } else {
            path_polyline(&Path {
                start: at,
                segments: run.to_vec(),
            })
        });
        at = end_pose(at, run);
        rest = tail;
        if rest.is_empty() {
            return out;
        }
    }
}

/// El recorrido del centro del eje trasero en los tramos de marcha atrás
/// `run`, que parten con el eje delantero en `at`: un vértice al inicio y al
/// final de cada tramo; el de un arco lleva bulge = tan(barrido/4), > 0 a la
/// izquierda de su marcha.
fn rear_polyline(at: Pose, run: &[Segment]) -> Vec<(f64, f64, f64)> {
    let mut out = Vec::with_capacity(run.len() + 1);
    let mut front = at;
    let mut last = None;
    for segment in run {
        if let Segment::Reverse {
            length,
            curvature,
            wheelbase,
            from_steer,
            rear_ratio,
            frame,
        } = *segment
        {
            let rear = reverse_guide(front, from_steer, wheelbase, rear_ratio, frame);
            out.push((rear.x, rear.y, (curvature * length / 4.0).tan()));
            last = reverse_steer(segment).map(|steer| (steer, wheelbase, rear_ratio, frame));
        }
        front = end_pose(front, std::slice::from_ref(segment));
    }
    if let Some((steer, wheelbase, rear_ratio, frame)) = last {
        let rear = reverse_guide(front, steer, wheelbase, rear_ratio, frame);
        out.push((rear.x, rear.y, 0.0));
    }
    out
}

/// Un tramo hacia adelante como polilínea `(x, y, bulge)` del centro del eje
/// delantero, en metros: un vértice al inicio y al final de cada tramo; el de
/// un arco lleva bulge = tan(barrido/4), > 0 a la izquierda. (La marcha
/// atrás se dibuja por el eje trasero: ver `path_polylines`.)
pub fn path_polyline(path: &Path) -> Vec<(f64, f64, f64)> {
    let mut at = path.start;
    let mut out = Vec::with_capacity(path.segments.len() + 1);
    for segment in &path.segments {
        let bulge = match *segment {
            Segment::Straight { .. } | Segment::Transition { .. } => 0.0,
            Segment::Arc { sweep, .. } => (sweep / 4.0).tan(),
            Segment::Reverse {
                rear_ratio, frame, ..
            } if rear_ratio > 0.0 || frame.is_some() => 0.0,
            // El eje delantero gira alrededor del mismo centro que el trasero,
            // lo mismo que la carrocería.
            Segment::Reverse {
                length, curvature, ..
            } => (curvature * length / 4.0).tan(),
            // El giro detenido no avanza: el quiebre queda en el vértice del clic.
            Segment::Pivot { .. } => {
                at = end_pose(at, std::slice::from_ref(segment));
                continue;
            }
        };
        out.push((at.x, at.y, bulge));
        if matches!(segment, Segment::Transition { .. })
            || matches!(segment, Segment::Reverse { rear_ratio, frame, .. }
                if *rear_ratio > 0.0 || frame.is_some())
        {
            // El recorrido delantero en contrafase, o con el bastidor que se
            // dobla, también puede variar de curvatura.
            let len = length(segment);
            let n = (len / TRANSITION_VERTEX_STEP).ceil().max(1.0) as usize;
            for i in 1..n {
                let part = truncated(std::slice::from_ref(segment), len * i as f64 / n as f64);
                let p = end_pose(at, &part);
                out.push((p.x, p.y, 0.0));
            }
        }
        at = end_pose(at, std::slice::from_ref(segment));
    }
    out.push((at.x, at.y, 0.0));
    out
}

/// `click_ends` y el recorrido de cada cúspide de `path` que no es el final
/// de un clic, en orden.
fn with_cusps(click_ends: &[f64], path: &Path) -> Vec<f64> {
    let mut stations = click_ends.to_vec();
    for s in cusps(path) {
        if !click_ends.iter().any(|&c| (c - s).abs() <= S_EPS) {
            stations.push(s);
        }
    }
    stations.sort_by(f64::total_cmp);
    stations
}

/// Lo que se dibuja de una trayectoria, con su huella exacta.
pub struct Geometry {
    /// Las posturas del recorrido. Desenganchada, las del vehículo entero
    /// hasta el punto y después las del tractor solo, con una unidad.
    pub frames: Vec<Frame>,
    pub sweep: Sweep,
    pub plans: Vec<PositionedPlan>,
    /// Una polilínea del recorrido por tramo en un mismo sentido (`path_polylines`).
    pub polylines: Vec<Vec<(f64, f64, f64)>>,
    pub arrows: Vec<Pose>,
    /// El recorrido del centro del eje delantero.
    pub path: Path,
    /// Los clics que el vehículo ya no alcanza.
    pub misses: Vec<Miss>,
}

/// Todas las líneas de la planta en una postura del recorrido.
pub struct PositionedPlan {
    pub s: f64,
    pub paths: Vec<PlanPath>,
    /// Las posturas de las unidades con que se dibujó la planta: los modelos
    /// 3D (`STLN 3D`) se colocan en ellas, así que van donde va la
    /// planta (inicio, clics, cúspides, avisos y los de Simular).
    pub units: Vec<UnitPose>,
    /// Los dos bastidores de una máquina de articulación central con la
    /// unión declarada (`Frame::halves`), con que se dibujó la planta: su
    /// modelo 3D se dobla en la unión como ella. Vacío en los demás.
    pub halves: Vec<UnitPose>,
    /// Si es solo una silueta de «Siluetas cada X m» de Estilo o de Choques, donde
    /// el vehículo pasa más cerca: no lleva modelo 3D.
    pub interval: bool,
    /// Si es la planta del conjunto estacionado en el punto de desenganche:
    /// hay a lo más una por trayectoria desenganchada, y siempre lleva modelo
    /// 3D.
    pub parked: bool,
}

impl PositionedPlan {
    /// La de `vehicle` en `frame`, una silueta que no es de un clic ni de un
    /// aviso: sin modelo 3D.
    pub fn aside(vehicle: &Vehicle, frame: &Frame) -> PositionedPlan {
        PositionedPlan {
            s: frame.s,
            paths: PlanView::new(vehicle).at_frame(frame),
            units: frame.units.clone(),
            halves: frame.halves.clone(),
            interval: true,
            parked: false,
        }
    }
}

/// Las posturas `frames` de un recorrido de `vehicle` (`Geometry::frames`,
/// `SimulatedStretch::frames`), partidas donde se desengancha: las del vehículo
/// entero y las del tractor solo.
pub fn uncoupled<'a>(vehicle: &Vehicle, frames: &'a [Frame]) -> (&'a [Frame], &'a [Frame]) {
    let whole = |f: &Frame| f.units.len() >= vehicle.units.len();
    frames.split_at(frames.partition_point(whole))
}

#[cfg(test)]
impl Geometry {
    /// La `s` de cada planta de `plans`, en su orden.
    pub fn frame_s(&self) -> Vec<f64> {
        self.plans.iter().map(|p| p.s).collect()
    }
}

/// El índice del `Frame` de `frames`, que van de menor a mayor `s`, cuya `s` está
/// más cerca de `s`; el primero, si hay varios.
fn nearest_frame(frames: &[Frame], s: f64) -> Option<usize> {
    let first_from = |s: f64| frames.partition_point(|f| f.s < s);
    let after = first_from(s);
    let before = after.checked_sub(1).map(|k| first_from(frames[k].s));
    match (before, frames.get(after)) {
        (Some(k), Some(next)) if s - frames[k].s <= next.s - s => Some(k),
        (before, None) => before,
        (_, Some(_)) => Some(after),
    }
}

/// Contornos de las posturas del vehículo colocadas exactamente en el inicio (s = 0)
/// y en cada clic dado (las distancias en `click_ends`), más la primera y la
/// última postura de cada tramo de `limit_ranges` (los tramos sobre la
/// articulación máxima o plegados, con sus `s`), para que ahí se vea el rojo
/// aunque caigan a mitad de un clic. Devuelve una planta por postura, en
/// orden creciente de `s`. Las estaciones de `click_ends` desde `main` son
/// las de «Siluetas cada X m» (`with_interval`): una planta que solo está
/// por ellas se marca `interval`.
fn plans_at_clicks(
    vehicle: &Vehicle,
    frames: &[Frame],
    click_ends: &[f64],
    main: usize,
    limit_ranges: &[(f64, f64)],
) -> Vec<PositionedPlan> {
    let main = main.min(click_ends.len());
    let mut kept: Vec<usize> = std::iter::once(0.0)
        .chain(click_ends[..main].iter().copied())
        .chain(limit_ranges.iter().flat_map(|&(a, b)| [a, b]))
        .filter_map(|s| nearest_frame(frames, s))
        .collect();
    kept.sort_unstable();
    kept.dedup();
    let mut picked: Vec<usize> = click_ends[main..]
        .iter()
        .filter_map(|&s| nearest_frame(frames, s))
        .chain(kept.iter().copied())
        .collect();
    picked.sort_unstable();
    picked.dedup();
    let plan = PlanView::new(vehicle);
    picked
        .into_iter()
        .map(|k| PositionedPlan {
            s: frames[k].s,
            paths: plan.at_frame(&frames[k]),
            units: frames[k].units.clone(),
            halves: frames[k].halves.clone(),
            interval: kept.binary_search(&k).is_err(),
            parked: false,
        })
        .collect()
}

/// Las distancias `every`, 2 · `every`, … del recorrido antes de su final
/// `travel` (m), donde se agregan siluetas; ninguna si `every` no es positivo.
pub fn interval_stations(travel: f64, every: f64) -> Vec<f64> {
    if !(every.is_finite() && every > 0.0 && travel.is_finite()) {
        return Vec::new();
    }
    (1..)
        .map(|k| f64::from(k) * every)
        .take_while(|&s| s < travel - S_EPS)
        .collect()
}

/// Entre qué metros del recorrido sigue el vehículo cada línea
/// (`Steering::Line`). `ends` es el recorrido hasta el final de cada paso de
/// `steering` (`solve_path_ends`).
fn followed_lines(steering: &[Steering], ends: &[Option<f64>]) -> Vec<(f64, f64)> {
    let mut lines = Vec::new();
    let mut from = 0.0;
    for (steering, end) in steering.iter().zip(ends) {
        if let Some(to) = *end {
            if *steering == Steering::Line {
                lines.push((from, to));
            }
            from = to;
        }
    }
    lines
}

/// Las estaciones que dividen cada una de `lines` por igual, a no más de `every`
/// m una de otra, sin sus extremos.
fn divided(lines: &[(f64, f64)], every: f64) -> Vec<f64> {
    lines
        .iter()
        .flat_map(|&(from, to)| {
            let parts = ((to - from) / every - 1e-9).ceil().max(1.0);
            (1..parts as usize).map(move |k| from + (to - from) * k as f64 / parts)
        })
        .collect()
}

/// Las estaciones (m de recorrido) de las siluetas intermedias de las líneas que
/// sigue el vehículo, que son un solo clic hasta su final: a no más de
/// `LINE_POSES_EVERY` m una de otra o, si suman más de lo que así cabe en
/// `MOST_LINE_POSES` partes, en esas partes. `steering` y `ends`, como en
/// `followed_lines`.
fn line_stations(steering: &[Steering], ends: &[Option<f64>]) -> Vec<f64> {
    let lines = followed_lines(steering, ends);
    let total: f64 = lines.iter().map(|(from, to)| to - from).sum();
    divided(&lines, (total / MOST_LINE_POSES).max(LINE_POSES_EVERY))
}

/// Las estaciones de las siluetas: `click_ends` y, de `interval`, las que
/// quedan a más de un paso de cálculo (`STEP`) del inicio, de un clic y de
/// los extremos de los tramos con aviso (`limit_ranges`), que ya tienen su
/// silueta: así no salen dos casi encimadas.
pub fn with_interval(
    click_ends: &[f64],
    limit_ranges: &[(f64, f64)],
    interval: &[f64],
) -> Vec<f64> {
    let taken: Vec<f64> = std::iter::once(0.0)
        .chain(click_ends.iter().copied())
        .chain(limit_ranges.iter().flat_map(|&(a, b)| [a, b]))
        .collect();
    click_ends
        .iter()
        .copied()
        .chain(
            interval
                .iter()
                .copied()
                .filter(|s| taken.iter().all(|t| (s - t).abs() > STEP + S_EPS)),
        )
        .collect()
}

/// Las posturas de un recorrido partido en su punto de desenganche: el
/// vehículo entero hasta el punto, donde sus unidades remolcadas quedan
/// estacionadas, y desde ahí el tractor solo (`Vehicle::without_trailers`)
/// por el resto del mismo recorrido. Sin punto, el vehículo entero en todo
/// el recorrido, como siempre.
struct Parts<'a> {
    vehicle: &'a Vehicle,
    /// El vehículo entero hasta el corte (o en todo el recorrido, si va enganchado).
    before: Vec<Frame>,
    /// El tractor desde el corte, con `s` del recorrido entero.
    after: Option<(Vehicle, Vec<Frame>)>,
}

impl<'a> Parts<'a> {
    /// `vehicle` por `path`, partiendo de las posturas `initial` (o
    /// alineado), y desenganchado a `cut` m del inicio. Va enganchado sin
    /// corte, con un corte más allá del final, con un vehículo rígido o si no
    /// se simula hasta el corte o desde él. En el comienzo (`cut` 0) el
    /// vehículo entero tiene una sola postura, la de partida; el tractor parte
    /// de su postura en el corte.
    fn of(
        vehicle: &'a Vehicle,
        path: &Path,
        initial: Option<&[UnitPose]>,
        cut: Option<f64>,
    ) -> Parts<'a> {
        Parts::every(STEP, vehicle, path, initial, cut)
    }

    /// `of`, con una postura cada `step` m.
    fn every(
        step: f64,
        vehicle: &'a Vehicle,
        path: &Path,
        initial: Option<&[UnitPose]>,
        cut: Option<f64>,
    ) -> Parts<'a> {
        let travel: f64 = path.segments.iter().map(length).sum();
        let split = cut
            .filter(|&c| c <= travel + S_EPS)
            .and_then(|c| Some((c, vehicle.without_trailers()?)));
        if let Some((c, tractor)) = split {
            let (first, rest) = split_at(path, c);
            let mut before = simulate_start(vehicle, &first, step, initial);
            if first.segments.is_empty() {
                // Sin recorrido, `simulate` da dos posturas iguales.
                before.truncate(1);
            }
            let at_cut = before.last().map(|last| (last.s, last.units[..1].to_vec()));
            if let Some((from, lead)) = at_cut {
                let mut after = simulate_from(&tractor, &rest, step, &lead);
                // El tractor tiene la unidad delantera del conjunto, así que
                // sigue donde este siguió. Si no diera posturas, el conjunto
                // entero hasta el final (abajo), el lado seguro.
                debug_assert!(!after.is_empty());
                if !after.is_empty() {
                    for frame in &mut after {
                        frame.s += from;
                    }
                    return Parts {
                        vehicle,
                        before,
                        after: Some((tractor, after)),
                    };
                }
            }
        }
        Parts {
            vehicle,
            before: simulate_start(vehicle, path, step, initial),
            after: None,
        }
    }

    /// Si va enganchado en todo el recorrido.
    fn is_coupled(&self) -> bool {
        self.after.is_none()
    }

    /// Todas las posturas, en orden: las del vehículo entero y después las
    /// del tractor, que repite la del corte con una sola unidad. Enganchado,
    /// sin copiarlas.
    fn frames(&self) -> Cow<'_, [Frame]> {
        match &self.after {
            None => Cow::Borrowed(self.before.as_slice()),
            Some((_, after)) => Cow::Owned(self.before.iter().chain(after).cloned().collect()),
        }
    }

    /// `frames`, sin copiarlas.
    fn into_frames(self) -> Vec<Frame> {
        let mut frames = self.before;
        frames.extend(self.after.into_iter().flat_map(|(_, after)| after));
        frames
    }

    /// El vehículo que termina el recorrido, el tractor si va desenganchado,
    /// y su última postura.
    fn last(&self) -> Option<(&Vehicle, &Frame)> {
        match &self.after {
            Some((tractor, frames)) => frames.last().map(|f| (tractor, f)),
            None => self.before.last().map(|f| (self.vehicle, f)),
        }
    }

    /// La huella de las posturas con `footprint` (`sweep::sweep`, o
    /// `sweep::preview` en las vistas previas), con contornos cada
    /// `frame_every` metros. Desenganchado, la del vehículo entero hasta el
    /// corte unida a la del tractor después (`sweep::joined`).
    fn sweep(&self, footprint: fn(&Vehicle, &[Frame], f64) -> Sweep, frame_every: f64) -> Sweep {
        let before = footprint(self.vehicle, &self.before, frame_every);
        let Some((tractor, after)) = &self.after else {
            return before;
        };
        let joined = sweep::joined(&before, &footprint(tractor, after, frame_every));
        // Desenganchado en el comienzo, el conjunto no se mueve: los
        // contornos de su única postura entran enteros en la huella (no en una
        // vista previa, que no tiene huella exacta).
        match self.before.as_slice() {
            [parked] if !joined.body.is_empty() => {
                let outlines = Sweep {
                    body: self
                        .vehicle
                        .units
                        .iter()
                        .zip(&parked.units)
                        .map(|(unit, pose)| sweep::unit_outline(unit, pose))
                        .collect(),
                    ..Sweep::default()
                };
                sweep::joined(&joined, &outlines)
            }
            _ => joined,
        }
    }

    /// Las plantas en las estaciones `stations` (las `main` primeras, de los
    /// clics y las cúspides) y en los extremos de los tramos con aviso
    /// `limit_ranges`, como `plans_at_clicks`. Desenganchado, en orden: las
    /// del vehículo entero antes del corte, la del conjunto estacionado en él
    /// (`PositionedPlan::parked`, siempre una) y las del tractor después; la
    /// primera del tractor, en el corte, no se repite.
    fn plans(
        &self,
        stations: &[f64],
        main: usize,
        limit_ranges: &[(f64, f64)],
    ) -> Vec<PositionedPlan> {
        let whole = plans_at_clicks(self.vehicle, &self.before, stations, main, limit_ranges);
        let (Some((tractor, after)), Some(parked)) = (&self.after, self.before.last()) else {
            return whole;
        };
        let cut = parked.s;
        let mut plans: Vec<PositionedPlan> =
            whole.into_iter().filter(|p| p.s < cut - S_EPS).collect();
        plans.push(PositionedPlan {
            s: cut,
            paths: PlanView::new(self.vehicle).at_frame(parked),
            units: parked.units.clone(),
            halves: parked.halves.clone(),
            interval: false,
            parked: true,
        });
        plans.extend(
            plans_at_clicks(tractor, after, stations, main, limit_ranges)
                .into_iter()
                .filter(|p| p.s > cut + S_EPS),
        );
        plans
    }
}

impl Geometry {
    /// Lo que se dibuja de `t`, con una silueta por clic del usuario.
    #[cfg(test)]
    pub fn of(t: &Trajectory) -> Geometry {
        Geometry::with_silhouettes_every(t, 0.0)
    }

    /// Lo que se dibuja de `t`: una silueta por clic del usuario y en los
    /// avisos y, si `every` es positivo, también una cada `every` metros de
    /// recorrido. Desenganchada, el vehículo entero hasta el punto, sus
    /// remolques estacionados ahí una vez y el tractor solo después (`Parts`).
    pub fn with_silhouettes_every(t: &Trajectory, every: f64) -> Geometry {
        // Una silueta y una flecha por clic del usuario, no por punto del rastro.
        let (steps, nodes) = (t.steps(), t.node_ends());
        let walked = walk(&t.vehicle, t.start, t.start_steer(), &steps, &t.trails);
        let misses = misses(&t.vehicle, &steps, &walked, &nodes);
        let (path, step_ends) = path_and_ends(t.start, walked);
        let node_ends = ends_at(&step_ends, &nodes);
        let cut = cut_of(t, &node_ends);
        let click_ends: Vec<f64> = node_ends.into_iter().flatten().collect();
        let initial = t.initial_poses();
        let parts = Parts::of(&t.vehicle, &path, initial.as_deref(), cut);
        let sweep = parts.sweep(sweep::sweep, crate::drive::DEFAULT_FRAME_EVERY);
        let limit_ranges: Vec<(f64, f64)> = sweep
            .over_articulation
            .iter()
            .chain(&sweep.folded)
            .copied()
            .collect();
        // Y una en cada cúspide, donde la marcha cambia de sentido.
        let travel: f64 = path.segments.iter().map(length).sum();
        let mut main = with_cusps(&click_ends, &path);
        // Y las de una línea seguida: con su modelo 3D, como las de los clics.
        main.extend(line_stations(&t.steering, &step_ends));
        let stations = with_interval(&main, &limit_ranges, &interval_stations(travel, every));
        let plans = parts.plans(&stations, main.len(), &limit_ranges);
        Geometry {
            polylines: path_polylines(&path),
            arrows: crate::arrows::arrow_poses(&path, &click_ends),
            frames: parts.into_frames(),
            sweep,
            plans,
            path,
            misses,
        }
    }
}

/// Un tramo de la simulación de una trayectoria (`Simulated::stretches`), con lo
/// que se dibuja de él.
pub struct SimulatedStretch {
    /// Las posturas del tramo, como `Geometry::frames`. Todas del tractor solo, si
    /// se desenganchó en uno anterior.
    pub frames: Vec<Frame>,
    /// La huella de cálculo del tramo.
    pub sweep: Sweep,
    /// Las plantas que se dibujan en los clics y avisos del tramo.
    pub plans: Vec<PositionedPlan>,
    /// El recorrido simulado del centro del eje delantero, en m.
    pub axle: Vec<(f64, f64)>,
    /// Las partes de `axle` con el volante limitado.
    pub limited: Vec<Vec<(f64, f64)>>,
}

/// La simulación de una trayectoria (`STLN SIMULATE`), lista para
/// dibujar.
pub struct Simulation {
    pub simulated: Simulated,
    /// Uno por tramo de `simulated.stretches`, en su orden.
    pub stretches: Vec<SimulatedStretch>,
}

/// El motivo con que `simulate_with` rechaza una simulación, para el usuario.
pub fn simulation_error(reason: &str) -> String {
    match reason {
        NO_CURVE => tr!("geometry", "no-curve"),
        INVALID_SETTINGS => tr!("geometry", "invalid-settings"),
        INVALID_STEPS => tr!("geometry", "clicks-do-not-match"),
        REVERSE => crate::edit::reverse_not_simulated(),
        _ => tr!("geometry", "not-simulated"),
    }
}

impl Simulation {
    /// Simula `t` con `settings`: el recorrido dibujado de sus clics,
    /// recorrido de nuevo con la velocidad y el volante de `settings`. El
    /// primer tramo parte alineado, como la trayectoria; cada tramo que
    /// vuelve a partir tras un clic no alcanzado parte con las unidades como
    /// las deja ahí la trayectoria dibujada. Desenganchada, como el dibujo
    /// (`Parts`): el tramo que contiene el punto (`host_stretch`) se parte en
    /// él, donde las unidades remolcadas quedan estacionadas; los tramos
    /// anteriores van enganchados y los siguientes, con el tractor solo. Si la
    /// simulación no llega al punto (un último clic no alcanzado), va
    /// enganchada entera.
    #[cfg(test)]
    pub fn of(t: &Trajectory, settings: &FreeSteer) -> Result<Simulation, String> {
        Simulation::with_silhouettes_every(t, settings, 0.0)
    }

    /// `of`, con una silueta más cada `every` metros de cada tramo simulado
    /// (ninguna si `every` no es positivo).
    pub fn with_silhouettes_every(
        t: &Trajectory,
        settings: &FreeSteer,
        every: f64,
    ) -> Result<Simulation, String> {
        let vehicle = &t.vehicle;
        let (drawn, steps, step_ends) = simulated_steps(t);
        let node_ends = ends_at(&step_ends, &t.node_ends());
        let simulated = simulate_with(vehicle, &drawn, &steps, settings, &t.simulation_options)
            .map_err(simulation_error)?;
        // Cada clic no alcanzado cierra un tramo con recorrido (el de ese
        // clic), así que el tramo k + 1 parte en el final del k-ésimo de ellos.
        let restarts: Vec<f64> = simulated
            .missed
            .iter()
            .map(|&i| steps[i].s_end.unwrap_or_default())
            .collect();
        let initial = t.initial_poses();
        let restart_units = units_at_from(vehicle, &drawn, STEP, initial.as_deref(), &restarts);
        // Desenganchada, el punto (en m de lo dibujado, en el final de su clic)
        // y el tramo simulado que lo contiene.
        let tractor = vehicle.without_trailers();
        let split = cut_of(t, &node_ends).map(|cut| (cut, host_stretch(&restarts, cut)));
        // Las siluetas de lo dibujado: las de los clics y las de las líneas.
        let mut drawn_plans = line_stations(&t.steering, &step_ends);
        drawn_plans.extend(node_ends.iter().flatten());
        let stretches = simulated
            .stretches
            .iter()
            .enumerate()
            .map(|(k, stretch)| {
                let (from, start) = match k.checked_sub(1) {
                    None => (0.0, initial.as_deref()),
                    Some(j) => (restarts[j], Some(restart_units[j].as_slice())),
                };
                let travel: f64 = stretch.segments.iter().map(length).sum();
                // Las `s` de las posturas, como las de `click_ends` y
                // `limited`, se miden desde el inicio del tramo.
                let parts = match (split, &tractor) {
                    // Después del tramo del punto, el tractor solo, desde su
                    // postura donde vuelve a partir.
                    (Some((_, host)), Some(tractor)) if k > host => Parts::of(
                        tractor,
                        stretch,
                        start.and_then(|units| units.get(..1)),
                        None,
                    ),
                    // El tramo del punto se parte en él.
                    (Some((cut, host)), _) if k == host => Parts::of(
                        vehicle,
                        stretch,
                        start,
                        Some((cut - from).clamp(0.0, travel)),
                    ),
                    // Antes del punto, o sin él, enganchado, como siempre.
                    _ => Parts::of(vehicle, stretch, start, None),
                };
                let main: Vec<f64> = drawn_plans
                    .iter()
                    .map(|s| s - from)
                    .filter(|&s| s > S_EPS && s <= travel + S_EPS)
                    .collect();
                let limited: Vec<(f64, f64)> = simulated
                    .limited
                    .iter()
                    .filter(|(i, _, _)| *i == k)
                    .map(|&(_, a, b)| (a, b))
                    .collect();
                simulated_stretch(parts, &main, &interval_stations(travel, every), &limited)
            })
            .collect();
        Ok(Simulation {
            simulated,
            stretches,
        })
    }
}

/// El tramo simulado que contiene el punto de desenganche, a `cut` m del
/// inicio de lo dibujado, con `restarts` donde vuelve a partir cada tramo
/// después del primero (en m de lo dibujado): el último que parte en el corte
/// o antes. Un corte en el final de un clic no alcanzado cae en el tramo que
/// vuelve a partir ahí. Si la simulación no llega al punto (un último clic no
/// alcanzado), ese tramo no existe y la simulación va enganchada entera.
fn host_stretch(restarts: &[f64], cut: f64) -> usize {
    restarts
        .iter()
        .rposition(|&r| r <= cut + S_EPS)
        .map_or(0, |j| j + 1)
}

/// Lo que se dibuja de un tramo simulado con las posturas de `parts` (partidas
/// en el punto de desenganche, si el tramo lo contiene), con sus siluetas
/// (los clics que terminan en él y las de una línea seguida) a `main` m de su
/// inicio, una más en cada estación de `interval` (ver `with_interval`) y el
/// volante limitado en `limited`.
fn simulated_stretch(
    parts: Parts,
    main: &[f64],
    interval: &[f64],
    limited: &[(f64, f64)],
) -> SimulatedStretch {
    let sweep = parts.sweep(sweep::sweep, crate::drive::DEFAULT_FRAME_EVERY);
    let limit_ranges: Vec<(f64, f64)> = sweep
        .over_articulation
        .iter()
        .chain(&sweep.folded)
        .copied()
        .collect();
    let stations = with_interval(main, &limit_ranges, interval);
    let plans = parts.plans(&stations, main.len(), &limit_ranges);
    let frames = parts.frames();
    let axle: Vec<(f64, f64)> = frames
        .iter()
        .map(|f| front_axle(parts.vehicle, f))
        .collect();
    // De la postura en `a` o antes a la postura en `b` o después: ningún
    // tramo limitado se pierde, por corto que sea.
    let last = frames.len().saturating_sub(1);
    let limited = limited
        .iter()
        .filter(|_| last > 0)
        .map(|&(a, b)| {
            let i = frames.iter().rposition(|f| f.s <= a + S_EPS).unwrap_or(0);
            let j = frames
                .iter()
                .position(|f| f.s >= b - S_EPS)
                .unwrap_or(last)
                .max(i + 1)
                .min(last);
            axle[i.min(j - 1)..=j].to_vec()
        })
        .collect();
    drop(frames);
    SimulatedStretch {
        frames: parts.into_frames(),
        sweep,
        plans,
        axle,
        limited,
    }
}

/// El punto guía en `frame`: el centro del eje delantero, o el del eje
/// trasero de la primera unidad si `reverse`.
fn guided(vehicle: &Vehicle, frame: &Frame, reverse: bool) -> (f64, f64) {
    if reverse {
        frame.units[0].axle
    } else {
        front_axle(vehicle, frame)
    }
}

/// El recorrido del punto guía en `frames`, una polilínea por tramo en un
/// mismo sentido de marcha: la cúspide cierra uno y abre el siguiente, cada
/// uno con su punto guía.
fn guided_traces(vehicle: &Vehicle, frames: &[Frame]) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    let mut from = 0;
    for k in 1..=frames.len() {
        if k == frames.len() || (k > 1 && frames[k].reverse != frames[k - 1].reverse) {
            let reverse = frames[k - 1].reverse;
            let to = k - 1;
            out.push(
                frames[from..=to]
                    .iter()
                    .map(|f| guided(vehicle, f, reverse))
                    .collect(),
            );
            from = to;
        }
    }
    out
}

/// Centro del eje delantero en cada `Frame`.
fn front_axle(vehicle: &Vehicle, frame: &Frame) -> (f64, f64) {
    let pose = &frame.units[0];
    let wheelbase = vehicle.wheelbase();
    (
        pose.axle.0 + wheelbase * pose.heading.cos(),
        pose.axle.1 + wheelbase * pose.heading.sin(),
    )
}

/// Vista en planta en la postura de `frame`, en unidades del dibujo.
fn vehicle_wires(plan: &PlanView, frame: &Frame, scale: f64) -> Vec<PreviewWire> {
    plan_wires(plan.at_frame(frame), scale)
}

/// Las líneas `paths` de una planta, en unidades del dibujo.
fn plan_wires(paths: Vec<PlanPath>, scale: f64) -> Vec<PreviewWire> {
    paths
        .into_iter()
        .map(|path| {
            let mut points: Vec<[f64; 3]> = path
                .points
                .into_iter()
                .map(|(x, y)| [x * scale, y * scale, 0.0])
                .collect();
            if path.closed {
                points.extend(points.first().copied());
            }
            PreviewWire::new(points)
        })
        .collect()
}

/// Vista previa del recorrido `path` de `vehicle`: la huella, el recorrido,
/// los tramos sobre los límites, las siluetas en los clics ya dados y el vehículo
/// activo en la posición final, en unidades del dibujo (`scale` unidades por metro).
pub fn path_wires_with_clicks(
    vehicle: &Vehicle,
    frame_every: f64,
    scale: f64,
    path: &Path,
    click_ends: &[f64],
) -> Vec<PreviewWire> {
    path_wires_from(vehicle, frame_every, scale, path, click_ends, None, None)
}

/// `points` sin los que quedan a no más de `THINNED` m del recto entre los que
/// los rodean.
fn thinned(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let off = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        let (d, q) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
        let size = (d.0 * d.0 + d.1 * d.1).max(f64::MIN_POSITIVE);
        let t = ((q.0 * d.0 + q.1 * d.1) / size).clamp(0.0, 1.0);
        (q.0 - d.0 * t).hypot(q.1 - d.1 * t)
    };
    let mut out: Vec<(f64, f64)> = points.first().copied().into_iter().collect();
    let mut from = 0;
    for k in 1..points.len() {
        let bends = || (from + 1..k).any(|j| off(points[j], points[from], points[k]) > THINNED);
        if k - from > THINNED_RUN || bends() {
            from = k - 1;
            out.push(points[from]);
        }
    }
    if points.len() > 1 {
        out.extend(points.last());
    }
    out
}

/// `path_wires_with_clicks`, con el vehículo partiendo en las posturas
/// `initial` en vez de alineado, y desenganchado a `cut` m del inicio de
/// `path`, como al dibujarlo (`Parts`): hasta ahí el vehículo entero, sus
/// unidades remolcadas estacionadas ahí una vez y desde ahí el tractor solo.
pub fn path_wires_from(
    vehicle: &Vehicle,
    frame_every: f64,
    scale: f64,
    path: &Path,
    click_ends: &[f64],
    initial: Option<&[UnitPose]>,
    cut: Option<f64>,
) -> Vec<PreviewWire> {
    let travel: f64 = path.segments.iter().map(length).sum();
    let step = STEP * (travel / FINE_PREVIEW).clamp(1.0, 8.0);
    let parts = Parts::every(step, vehicle, path, initial, cut);
    // El vehículo que termina el recorrido (el tractor, si va desenganchado)
    // y su última postura.
    let Some((ends_with, last)) = parts.last() else {
        return Vec::new();
    };
    let end_plan = PlanView::new(ends_with);
    let frames = parts.frames();
    let sw = parts.sweep(sweep::preview, frame_every);
    let line = |points: &[(f64, f64)], color| {
        let points = if travel > FINE_PREVIEW {
            Cow::Owned(thinned(points))
        } else {
            Cow::Borrowed(points)
        };
        let drawing = |&(x, y): &(f64, f64)| [x * scale, y * scale, 0.0];
        PreviewWire::Polyline {
            points: points.iter().map(drawing).collect(),
            color,
        }
    };
    let mut wires = vec![line(&sw.body_left, None), line(&sw.body_right, None)];
    for (left, right) in &sw.later_sides {
        wires.push(line(left, None));
        wires.push(line(right, None));
    }
    for trace in guided_traces(vehicle, &frames) {
        wires.push(line(&trace, None));
    }
    for &(a, b) in sw.over_articulation.iter().chain(&sw.folded) {
        let stretch: Vec<(f64, f64)> = frames
            .iter()
            .filter(|f| f.s >= a - S_EPS && f.s <= b + S_EPS)
            .map(|f| guided(vehicle, f, f.reverse))
            .collect();
        wires.push(line(&stretch, Some(LIMIT_COLOR)));
    }
    if parts.is_coupled() {
        // Enganchado, el vehículo que termina el recorrido es `vehicle`.
        // Silueta en el punto inicial (s = 0)
        if let Some(first) = frames.first() {
            wires.extend(vehicle_wires(&end_plan, first, scale));
        }
        // Siluetas en cada clic ya confirmado y en cada cúspide
        for s in with_cusps(click_ends, path) {
            if let Some(k) = nearest_frame(&frames, s) {
                wires.extend(vehicle_wires(&end_plan, &frames[k], scale));
            }
        }
    } else {
        // Desenganchado, las plantas del dibujo: el vehículo entero en el
        // inicio y en los clics y cúspides antes del punto, el conjunto
        // estacionado en él y el tractor solo en los de después.
        for plan in parts.plans(&with_cusps(click_ends, path), usize::MAX, &[]) {
            wires.extend(plan_wires(plan.paths, scale));
        }
    }
    // Silueta activa en la posición del cursor (fin provisional), la del
    // vehículo que termina el recorrido
    wires.extend(vehicle_wires(&end_plan, last, scale));
    wires
}

pub fn path_wires(
    vehicle: &Vehicle,
    frame_every: f64,
    scale: f64,
    path: &Path,
) -> Vec<PreviewWire> {
    path_wires_with_clicks(vehicle, frame_every, scale, path, &[])
}

/// Los primeros `reach` metros de `segments`.
pub fn truncated(segments: &[Segment], reach: f64) -> Vec<Segment> {
    let mut left = reach;
    let mut out = Vec::new();
    for &segment in segments {
        let len = length(&segment);
        if len <= left {
            out.push(segment);
            left -= len;
            continue;
        }
        out.push(match segment {
            Segment::Straight { .. } => Segment::Straight { length: left },
            Segment::Arc { radius, sweep } => Segment::Arc {
                radius,
                sweep: sweep.signum() * left / radius,
            },
            Segment::Transition {
                length: len,
                from_steer,
                to_steer,
                wheelbase,
            } => Segment::Transition {
                length: left,
                from_steer,
                to_steer: from_steer + (to_steer - from_steer) * left / len,
                wheelbase,
            },
            Segment::Reverse {
                curvature,
                wheelbase,
                from_steer,
                rear_ratio,
                frame,
                ..
            } => Segment::Reverse {
                length: left,
                curvature,
                wheelbase,
                from_steer,
                rear_ratio,
                frame,
            },
            // No tiene largo: siempre cabe entero, arriba.
            Segment::Pivot { .. } => segment,
        });
        break;
    }
    out
}

/// Los primeros `s` metros de `path` y el resto, que parte donde terminan
/// aquellos. Un giro detenido (`Pivot`) justo en `s` va al resto; el tramo
/// que cruza `s` se parte en dos. Solo corre con un vehículo con remolques
/// (`Parts::of`), cuya unidad 0 no admite contrafase, dirección solo trasera,
/// deslizamiento ni bastidor articulado (`RearSteering::validate` los reserva
/// a un solo cuerpo): sus tramos en marcha atrás llevan `rear_ratio` 0 y
/// ningún `frame`.
fn split_at(path: &Path, s: f64) -> (Path, Path) {
    let mut first = Vec::new();
    let mut rest = Vec::new();
    let mut travel = 0.0;
    for &segment in &path.segments {
        let len = length(&segment);
        if !rest.is_empty() {
            // Una vez en el resto, todo lo que sigue va al resto.
            rest.push(segment);
        } else if matches!(segment, Segment::Pivot { .. }) {
            if travel < s - S_EPS {
                first.push(segment);
            } else {
                rest.push(segment);
            }
        } else if travel + len <= s + S_EPS {
            first.push(segment);
        } else if travel >= s - S_EPS {
            rest.push(segment);
        } else {
            let left = s - travel;
            let head = truncated(&[segment], left)[0];
            let tail = match segment {
                Segment::Straight { .. } => Segment::Straight { length: len - left },
                Segment::Arc { radius, sweep } => Segment::Arc {
                    radius,
                    sweep: sweep.signum() * (len - left) / radius,
                },
                Segment::Transition {
                    from_steer,
                    to_steer,
                    wheelbase,
                    ..
                } => Segment::Transition {
                    length: len - left,
                    from_steer: from_steer + (to_steer - from_steer) * left / len,
                    to_steer,
                    wheelbase,
                },
                Segment::Reverse {
                    curvature,
                    wheelbase,
                    from_steer,
                    rear_ratio,
                    frame,
                    ..
                } => Segment::Reverse {
                    length: len - left,
                    curvature,
                    wheelbase,
                    // Sigue con la dirección con que termina el primer trozo.
                    from_steer: reverse_steer(&head).unwrap_or(from_steer),
                    rear_ratio,
                    frame,
                },
                // No tiene largo: no cruza `s` (arriba).
                Segment::Pivot { .. } => segment,
            };
            first.push(head);
            rest.push(tail);
        }
        travel += len;
    }
    let start = end_pose(path.start, &first);
    (
        Path {
            start: path.start,
            segments: first,
        },
        Path {
            start,
            segments: rest,
        },
    )
}

/// Vista previa de `path` como `path_wires`, simulando a lo más sus
/// primeros `reach` metros: si sigue más allá, su eje entero se ve como
/// una línea de `PREVIEW_AXIS_POINTS` puntos.
#[cfg(test)]
pub fn bounded_wires_with_clicks(
    vehicle: &Vehicle,
    frame_every: f64,
    scale: f64,
    path: &Path,
    reach: f64,
    click_ends: &[f64],
) -> Vec<PreviewWire> {
    bounded_wires_from(
        vehicle,
        frame_every,
        scale,
        path,
        reach,
        click_ends,
        None,
        None,
    )
}

/// `bounded_wires_with_clicks`, con el vehículo partiendo en las posturas
/// `initial` en vez de alineado, y desenganchado a `cut` m del inicio de
/// `path` (`path_wires_from`).
#[allow(clippy::too_many_arguments)]
pub fn bounded_wires_from(
    vehicle: &Vehicle,
    frame_every: f64,
    scale: f64,
    path: &Path,
    reach: f64,
    click_ends: &[f64],
    initial: Option<&[UnitPose]>,
    cut: Option<f64>,
) -> Vec<PreviewWire> {
    let travel: f64 = path.segments.iter().map(length).sum();
    if travel <= reach {
        return path_wires_from(vehicle, frame_every, scale, path, click_ends, initial, cut);
    }
    let near = Path {
        start: path.start,
        segments: truncated(&path.segments, reach),
    };
    // El corte se mide desde el mismo inicio: más allá de lo que se simula,
    // todo lo simulado va enganchado.
    let mut wires = path_wires_from(vehicle, frame_every, scale, &near, click_ends, initial, cut);
    let axis = sample(path, travel / PREVIEW_AXIS_POINTS);
    wires.push(PreviewWire::new(
        axis.iter()
            .map(|p| [p.x * scale, p.y * scale, 0.0])
            .collect(),
    ));
    wires
}

/// Marcas de vista previa de un clic en `click` resuelto como `solved`
/// desde `at`: el arco limitado al radio mínimo, o la línea hacia un punto
/// al que no se llega, en rojo. Nada si el tramo es normal.
pub fn click_wires(at: Pose, click: Click, solved: &Solved, scale: f64) -> Vec<PreviewWire> {
    let drawing = |x: f64, y: f64| [x * scale, y * scale, 0.0];
    match solved {
        Solved::Segments(_) => Vec::new(),
        Solved::Clamped { segments, .. } => {
            // Un arco de radio mínimo: a lo más media vuelta, corto.
            let arc = Path {
                start: at,
                segments: segments.clone(),
            };
            let points = sample(&arc, PREVIEW_ARC_STEP);
            vec![PreviewWire::Polyline {
                points: points.iter().map(|p| drawing(p.x, p.y)).collect(),
                color: Some(WARNING_COLOR),
            }]
        }
        Solved::Rejected(_) => vec![PreviewWire::line(
            drawing(at.x, at.y),
            drawing(click.x, click.y),
            Some(WARNING_COLOR),
        )],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};
    use steerline_engine::free::FreeSteer;
    use steerline_engine::kinematics::lead_steer_after;
    use steerline_engine::path::rear_guide_with_ratio;
    use steerline_engine::sweep::unit_outline;

    /// La vista previa de una línea de kilómetros va a pasos más largos: no
    /// pesa más que la de una de dos, termina en el mismo lugar y no se aparta.
    #[test]
    fn a_long_preview_is_as_light_as_a_short_one() {
        let library = steerline_engine::library::builtin();
        let v = library
            .into_iter()
            .find(|v| v.id == "mercedes-benz-o500u")
            .unwrap();
        let bends = |km: usize| {
            let bend = |k: usize| Segment::Arc {
                radius: 40.0,
                sweep: if k.is_multiple_of(2) { 1.25 } else { -1.25 },
            };
            Path {
                start: Pose {
                    x: 0.0,
                    y: 0.0,
                    heading: 0.0,
                },
                segments: (0..20 * km).map(bend).collect(),
            }
        };
        let points = |wires: &[PreviewWire]| -> usize {
            let count = |w: &PreviewWire| match w {
                PreviewWire::Polyline { points, .. } => points.len(),
                _ => 0,
            };
            wires.iter().map(count).sum()
        };
        let (short, long) = (bends(2), bends(8));
        let [near, far] = [&short, &long].map(|path| path_wires(&v, 5.0, 1.0, path));
        let (near, all) = (points(&near), points(&far));
        assert!(all < near + near / 10, "{near} {all}");
        let fine = simulate(&v, &long, STEP);
        let coarse = Parts::every(STEP * 4.0, &v, &long, None, None);
        let (a, b) = (fine.last().unwrap(), coarse.last().unwrap().1);
        let apart = |p: &UnitPose, q: &UnitPose| (p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1);
        assert!(apart(&a.units[0], &b.units[0]) < 0.01);
        // Un cuarto de vuelta sin los puntos que no la apartan.
        let on = |k: usize| (k as f64 * 0.05 / 40.0).sin_cos();
        let arc: Vec<(f64, f64)> = (0..1257)
            .map(on)
            .map(|(s, c)| (40.0 * s, 40.0 * c))
            .collect();
        let few = thinned(&arc);
        assert!(few.len() < 60, "{}", few.len());
        assert_eq!((few[0], few[few.len() - 1]), (arc[0], arc[1256]));
        for w in few.windows(2) {
            let mid = ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0);
            assert!((mid.0.hypot(mid.1) - 40.0).abs() < 0.006);
        }
        assert_eq!(thinned(&arc[..1]), arc[..1]);
        assert!(thinned(&[]).is_empty());
    }

    #[test]
    fn a_transition_is_cut_and_drawn_as_straight_vertices() {
        let t = Segment::Transition {
            length: 4.0,
            from_steer: 0.0,
            to_steer: 0.4,
            wheelbase: 5.0,
        };
        match truncated(&[t], 1.0)[..] {
            [Segment::Transition {
                length,
                to_steer,
                from_steer,
                ..
            }] => {
                assert_eq!(length, 1.0);
                assert_eq!(from_steer, 0.0);
                assert!((to_steer - 0.1).abs() < 1e-12);
            }
            ref other => panic!("{other:?}"),
        }
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![t],
        };
        let line = path_polyline(&path);
        assert_eq!(line.len(), 17);
        assert!(line.iter().all(|v| v.2 == 0.0));
        let end = end_pose(path.start, &path.segments);
        assert_eq!((line[16].0, line[16].1), (end.x, end.y));
    }

    /// Adelante 20 m y atrás 20 m en recto: el recorrido que se dibuja es una
    /// polilínea por sentido, la de la marcha atrás por el eje trasero, y sus
    /// flechas van sobre ella, apuntando hacia donde va el vehículo.
    #[test]
    fn the_reverse_run_is_drawn_by_the_rear_axle_with_its_arrows() {
        let v = bus();
        let l = v.wheelbase();
        let mut segments = vec![Segment::Straight { length: 20.0 }];
        let back = Click {
            x: 20.0 - l - 20.0,
            y: 0.0,
        };
        match reverse::solve(&v, pose(20.0, 0.0, 0.0), 0.0, back, Reverse::Straight) {
            Solved::Segments(s) => segments.extend(s),
            other => panic!("{other:?}"),
        }
        let path = Path {
            start: pose(0.0, 0.0, 0.0),
            segments,
        };
        let lines = path_polylines(&path);
        assert_eq!(lines.len(), 2, "{lines:?}");
        let near = |p: (f64, f64, f64), x: f64| (p.0 - x).abs() < 1e-9 && p.1.abs() < 1e-9;
        assert!(lines[0].len() == 2 && near(lines[0][0], 0.0) && near(lines[0][1], 20.0));
        assert!(
            lines[1].len() == 2 && near(lines[1][0], 20.0 - l),
            "{lines:?}"
        );
        assert!(
            near(lines[1][1], back.x),
            "el clic está en la línea: {lines:?}"
        );
        assert!(lines.iter().flatten().all(|v| v.2 == 0.0));
        let arrows = crate::arrows::arrow_poses(&path, &[20.0, 40.0]);
        let ahead = |a: &&Pose| a.heading.abs() < 1e-9;
        let behind = |a: &&Pose| (a.heading - PI).abs() < 1e-9;
        assert!(arrows.iter().all(|a| ahead(&a) || behind(&a)), "{arrows:?}");
        assert!(arrows.iter().filter(ahead).all(|a| a.x <= 20.0 + 1e-9));
        let backing: Vec<&Pose> = arrows.iter().filter(behind).collect();
        assert!(!backing.is_empty(), "{arrows:?}");
        // Sobre el recorrido del eje trasero, 10 m después de la cúspide en s = 30.
        assert!(backing
            .iter()
            .all(|a| a.y.abs() < 1e-9 && a.x <= 20.0 - l + 1e-9 && a.x >= back.x - 1e-9));
        assert!(backing
            .iter()
            .any(|a| (a.x - (20.0 - l - 10.0)).abs() < 1e-9));
    }

    /// En un arco de marcha atrás, la polilínea es el arco (bulge) que recorre
    /// de verdad el centro del eje trasero.
    #[test]
    fn a_reverse_arc_is_drawn_as_the_rear_axle_arc() {
        let v = bus();
        let l = v.wheelbase();
        let at = pose(0.0, 0.0, 0.0);
        let click = Click {
            x: -l - 8.0,
            y: -4.0,
        };
        let segments = match reverse::solve(&v, at, 0.0, click, Reverse::FixedArc { radius: None })
        {
            Solved::Segments(s) => s,
            other => panic!("{other:?}"),
        };
        let path = Path {
            start: at,
            segments: segments.clone(),
        };
        let lines = path_polylines(&path);
        assert_eq!(lines.len(), 1);
        let line = &lines[0];
        assert_eq!(line.len(), 2);
        assert!(
            (line[0].0 + l).abs() < 1e-9 && line[0].1.abs() < 1e-9,
            "{line:?}"
        );
        let (p0, p1, bulge) = ((line[0].0, line[0].1), (line[1].0, line[1].1), line[0].2);
        let (dx, dy) = (p1.0 - p0.0, p1.1 - p0.1);
        // El punto medio del arco del bulge: a la derecha de la cuerda si gira
        // en sentido antihorario.
        let sagitta = bulge / 2.0;
        let mid = (
            (p0.0 + p1.0) / 2.0 + sagitta * dy,
            (p0.1 + p1.1) / 2.0 - sagitta * dx,
        );
        let total: f64 = segments.iter().map(length).sum();
        let steer = reverse_steer(&segments[0]).unwrap();
        let half = rear_guide_with_ratio(
            end_pose(at, &truncated(&segments, total / 2.0)),
            steer,
            l,
            0.0,
        );
        assert!(
            (half.x - mid.0).hypot(half.y - mid.1) < 1e-9,
            "{half:?} / {mid:?}"
        );
    }

    #[test]
    fn truncated_keeps_at_most_the_given_travel() {
        let long_arc = Segment::Arc {
            radius: 1.0e6,
            sweep: FRAC_PI_2,
        };
        let short = vec![Segment::Straight { length: 10.0 }];
        assert_eq!(truncated(&short, 1000.0), short);
        assert_eq!(
            truncated(&[Segment::Straight { length: 5000.0 }], 1000.0),
            vec![Segment::Straight { length: 1000.0 }]
        );
        match truncated(&[long_arc], 1000.0)[..] {
            [Segment::Arc { radius, sweep }] => {
                assert_eq!(radius, 1.0e6);
                assert!((sweep - 1.0e-3).abs() < 1e-15, "{sweep}");
            }
            ref other => panic!("{other:?}"),
        }
        let right = truncated(
            &[
                Segment::Straight { length: 600.0 },
                Segment::Arc {
                    radius: 1000.0,
                    sweep: -PI,
                },
            ],
            1000.0,
        );
        assert_eq!(right.len(), 2);
        assert!(matches!(right[1], Segment::Arc { sweep, .. } if (sweep + 0.4).abs() < 1e-12));
    }

    fn bus() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.class == "B2")
            .unwrap()
    }

    fn pose(x: f64, y: f64, heading: f64) -> Pose {
        Pose { x, y, heading }
    }

    #[test]
    fn path_polyline_uses_signed_bulges() {
        let path = Path {
            start: pose(0.0, 0.0, 0.0),
            segments: vec![
                Segment::Straight { length: 10.0 },
                Segment::Arc {
                    radius: 10.0,
                    sweep: FRAC_PI_2,
                },
                Segment::Arc {
                    radius: 5.0,
                    sweep: -FRAC_PI_2,
                },
                Segment::Arc {
                    radius: 8.0,
                    sweep: 1.5 * PI,
                },
            ],
        };
        let poly = path_polyline(&path);
        assert_eq!(poly.len(), 5);
        assert_eq!(poly[0], (0.0, 0.0, 0.0));
        let close = |a: (f64, f64, f64), b: (f64, f64, f64)| {
            (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9 && (a.2 - b.2).abs() < 1e-12
        };
        // Izquierda 90°: bulge tan(22,5°).
        let b90 = (PI / 8.0).tan();
        assert!(close(poly[1], (10.0, 0.0, b90)), "{:?}", poly[1]);
        // Derecha 90°, negativo.
        assert!(close(poly[2], (20.0, 10.0, -b90)), "{:?}", poly[2]);
        // 270° a la izquierda: bulge mayor que 1.
        assert!(
            close(poly[3], (25.0, 15.0, (1.5 * PI / 4.0).tan())),
            "{:?}",
            poly[3]
        );
        assert!(poly[3].2 > 1.0);
        let end = end_pose(path.start, &path.segments);
        assert!(
            close(poly[4], (end.x, end.y, 0.0)),
            "{:?} vs {end:?}",
            poly[4]
        );
    }

    #[test]
    fn settle_drops_unreachable_clicks_and_reports_clamped_ones() {
        let v = bus();
        let r = v.min_front_axle_radius();
        let clicks = [
            Click { x: 20.0, y: 0.0 },
            // Detrás del vehículo: se quita.
            Click { x: 10.0, y: 0.0 },
            // 90° a la izquierda con un radio de 3 m: se limita al mínimo.
            Click { x: 23.0, y: 3.0 },
            // Recto desde donde quedó tras el arco limitado.
            Click {
                x: 20.0 + r,
                y: r + 10.0,
            },
        ];
        let steps = arc_steps(&clicks);
        let s = settle(&v, pose(0.0, 0.0, 0.0), &steps);
        assert_eq!(s.steps, vec![steps[0], steps[2], steps[3]]);
        assert_eq!(s.dropped, vec![(1, "click behind the vehicle")]);
        assert_eq!(s.clamped.len(), 1);
        assert_eq!(s.clamped[0].0, 2);
        assert!(s.clamped[0].1 > 1.0, "{:?}", s.clamped);
        // Lo que queda se conduce igual que el recorrido guardado.
        assert_eq!(
            solve_path(&v, pose(0.0, 0.0, 0.0), &s.steps),
            solve_path(&v, pose(0.0, 0.0, 0.0), &steps)
        );
    }

    /// What 3b1a00d's `solve_step` does for `Steering::Arc`: `solve_click` at
    /// the front axle's minimum radius. Its segments for a 90° click tighter
    /// than the minimum are the whole quarter turn at that radius, and the
    /// miss is reported.
    #[test]
    fn a_stored_arc_click_tighter_than_the_minimum_completes_the_sweep_at_the_minimum() {
        let v = bus();
        let r = v.min_front_axle_radius();
        let at = pose(20.0, 0.0, 0.0);
        let click = Click { x: 23.0, y: 3.0 };
        let Solved::Clamped { segments, miss } = solve_step(&v, at, 0.0, (click, Steering::Arc))
        else {
            panic!("expected a clamped arc");
        };
        assert_eq!(
            segments,
            vec![Segment::Arc {
                radius: r,
                sweep: std::f64::consts::FRAC_PI_2
            }]
        );
        let end = end_pose(at, &segments);
        assert!((miss - (end.x - 23.0).hypot(end.y - 3.0)).abs() < 1e-12);
        assert!(miss > 1.0, "{miss}");
    }

    #[test]
    fn a_stored_arc_trajectory_is_redone_with_the_segments_of_3b1a00d() {
        let v = bus();
        let r = v.min_front_axle_radius();
        let clicks = [
            Click { x: 20.0, y: 0.0 },
            Click { x: 30.0, y: 8.0 },
            Click { x: 23.0, y: 3.0 },
            Click { x: 40.0, y: 40.0 },
        ];
        let steps = arc_steps(&clicks);
        let path = solve_path(&v, pose(0.0, 0.0, 0.0), &steps);
        // Cada clic con `solve_click` al radio mínimo, uno tras otro.
        let mut at = pose(0.0, 0.0, 0.0);
        let mut expected = Vec::new();
        for c in clicks {
            if let Some(segs) = segments_of(solve_click(at, c, r)) {
                at = end_pose(at, &segs);
                expected.extend(segs);
            }
        }
        assert_eq!(path.segments, expected);
        assert!(path.segments.len() >= 3, "{:?}", path.segments);
    }

    #[test]
    fn a_fixed_arc_click_turns_by_the_angle_the_click_sets_at_the_given_radius() {
        let v = bus();
        let min = v.min_front_axle_radius();
        let at = pose(0.0, 0.0, 0.0);
        let click = Click {
            x: min + 5.0,
            y: min + 5.0,
        };
        // Sin radio: el mínimo del vehículo.
        let step = (click, Steering::FixedArc { radius: None });
        let Solved::Segments(segs) = solve_step(&v, at, 0.0, step) else {
            panic!()
        };
        assert!(matches!(segs[..], [Segment::Arc { radius, .. }] if radius == min));
        // Un radio menor que el mínimo sube al mínimo; uno mayor se respeta.
        let low = (
            click,
            Steering::FixedArc {
                radius: Some(min / 2.0),
            },
        );
        assert_eq!(solve_step(&v, at, 0.0, low), solve_step(&v, at, 0.0, step));
        let wide = (
            click,
            Steering::FixedArc {
                radius: Some(min * 2.0),
            },
        );
        let Solved::Segments(segs) = solve_step(&v, at, 0.0, wide) else {
            panic!()
        };
        assert!(matches!(segs[..], [Segment::Arc { radius, .. }] if radius == min * 2.0));
        // Mantiene la dirección como un arco: la que deja el arrastre.
        let Solved::Segments(segs) = solve_step(&v, at, 0.0, step) else {
            panic!()
        };
        assert_eq!(
            steer_after(&v, at, 0.0, &segs),
            lead_steer_after(v.wheelbase(), at, 0.0, &segs)
        );
    }

    #[test]
    fn the_wheel_angle_left_by_a_click_never_passes_the_lock() {
        let v = bus();
        let at = pose(0.0, 0.0, 0.0);
        // Un arco más cerrado que el mínimo pide más que el tope: se queda en él.
        let tight = [Segment::Arc {
            radius: v.min_front_axle_radius() * 0.5,
            sweep: 6.0,
        }];
        assert!(lead_steer_after(v.wheelbase(), at, 0.0, &tight) > v.max_steer);
        assert_eq!(steer_after(&v, at, 0.0, &tight), v.max_steer);
        let tight_right = [Segment::Arc {
            radius: v.min_front_axle_radius() * 0.5,
            sweep: -6.0,
        }];
        assert_eq!(steer_after(&v, at, 0.0, &tight_right), -v.max_steer);
    }

    #[test]
    fn one_plan_at_each_click() {
        let v = bus();
        let path = solve_path(
            &v,
            pose(0.0, 0.0, 0.0),
            &arc_steps(&[
                Click { x: 10.0, y: 0.0 },
                Click { x: 20.0, y: 5.0 },
                Click { x: 30.0, y: 5.0 },
            ]),
        );
        let frames = simulate(&v, &path, STEP);
        let click_ends = vec![10.0, 21.0, 31.0];
        let plans = plans_at_clicks(&v, &frames, &click_ends, click_ends.len(), &[]);
        assert_eq!(plans.len(), 4);
        assert!(plans.iter().all(|p| p.paths.len() > v.units.len()));
        assert_eq!(plans[0].s, 0.0);
    }

    #[test]
    fn a_limit_range_in_the_middle_of_a_click_keeps_its_red_outlines() {
        let mut v = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "redevu-bus-articulado-clase-c")
            .unwrap();
        v.max_articulation = Some(5f64.to_radians());
        // Un solo clic: un giro cerrado y después recto, así que la articulación
        // pasa el máximo en el giro y vuelve bajo él antes de terminar el clic.
        let path = Path {
            start: pose(0.0, 0.0, 0.0),
            segments: vec![
                Segment::Arc {
                    radius: v.min_front_axle_radius(),
                    sweep: FRAC_PI_2,
                },
                Segment::Straight { length: 60.0 },
            ],
        };
        let frames = simulate(&v, &path, STEP);
        let click_end = frames.last().unwrap().s;
        let sw = sweep::sweep(&v, &frames, 5.0);
        let (a, b) = *sw.over_articulation.first().expect("the limit is passed");
        assert!(a > 1.0 && b < click_end - 1.0, "({a}, {b}) en {click_end}");
        let ranges: Vec<(f64, f64)> = sw
            .over_articulation
            .iter()
            .chain(&sw.folded)
            .copied()
            .collect();
        let plans = plans_at_clicks(&v, &frames, &[click_end], 1, &ranges);
        assert!(plans.iter().all(|p| p.paths.len() > v.units.len()));
        let s: Vec<_> = plans.iter().map(|p| p.s).collect();
        assert!(s.windows(2).all(|w| w[1] > w[0]), "{s:?}");
        assert_eq!(s[0], 0.0);
        assert!(s.iter().any(|&x| (x - a).abs() < 1e-9), "{s:?}");
        assert!(s.iter().any(|&x| (x - b).abs() < 1e-9), "{s:?}");
        assert!((s.last().unwrap() - click_end).abs() < 1e-9);
    }

    /// Un clic termina donde termina el último de sus pasos que se conduce: el suyo
    /// o, si a ese no se llega, el de un punto de su rastro. Uno del que no se
    /// conduce ningún paso no termina en ninguna parte, tampoco en el anterior.
    #[test]
    fn a_click_ends_at_its_last_step_that_is_driven() {
        let ends = [
            Some(5.0),
            Some(9.0),
            Some(12.0),
            None,
            None,
            None,
            Some(20.0),
        ];
        assert_eq!(
            ends_at(&ends, &[1, 3, 5, 6]),
            [Some(9.0), Some(12.0), None, Some(20.0)]
        );
        assert!(ends_at(&ends, &[]).is_empty());
        // Más nodos que pasos, como en un registro que no cuadra.
        assert_eq!(ends_at(&ends[..2], &[1, 4]), [Some(9.0), None]);
    }

    fn free_step(x: f64, y: f64) -> Step {
        (Click { x, y }, Steering::Free(FreeSteer::default()))
    }

    #[test]
    fn an_arc_click_then_a_free_one_starts_from_the_arc_steer() {
        let v = bus();
        let start = pose(0.0, 0.0, 0.0);
        let first = (Click { x: 20.0, y: 8.0 }, Steering::Arc);
        let second = free_step(45.0, -5.0);
        let arc = segments_of(solve_step(&v, start, 0.0, first)).unwrap();
        let lead = lead_steer_after(v.wheelbase(), start, 0.0, &arc);
        assert!(lead.abs() > 1e-3, "{lead}");
        assert_eq!(steer_after(&v, start, 0.0, &arc), lead);
        let mid = end_pose(start, &arc);
        let free = segments_of(solve_step(&v, mid, lead, second)).unwrap();
        match free[0] {
            Segment::Transition { from_steer, .. } => assert!((from_steer - lead).abs() < 1e-12),
            ref other => panic!("{other:?}"),
        }
        let path = solve_path(&v, start, &[first, second]);
        let mut want = arc.clone();
        want.extend(free.iter().copied());
        assert_eq!(path.segments, want);
        let path = solve_path(&v, start, &[first, second]);
        let end = end_pose(start, &path.segments);
        assert!((end.x - 45.0).hypot(end.y + 5.0) < 1e-3, "{end:?}");
        assert_eq!(first_too_long(&v, start, &[first, second]), None);
    }

    #[test]
    fn a_free_sharp_turn_click_gets_arrows_only_every_10_m() {
        let v = bus();
        let start = pose(0.0, 0.0, 0.0);
        let (path, ends) = solve_path_clicks(&v, start, &[free_step(3.0, 19.0)]);
        let travel: f64 = path.segments.iter().map(length).sum();
        assert_eq!(ends.len(), 1);
        assert!((ends[0] - travel).abs() < 1e-9, "{ends:?} vs {travel}");
        // Una transición del volante y un arco que llega al punto.
        assert!(
            matches!(
                path.segments[..],
                [Segment::Transition { .. }, Segment::Arc { .. }]
            ),
            "{:?}",
            path.segments
        );
        assert!((travel - 23.79).abs() < 0.05, "{travel}");
        let turn = end_pose(start, &path.segments).heading;
        // Llega mirando a unos 141°: dentro de los 60° del rumbo al punto (81°).
        assert!((turn - 2.454).abs() < 0.01, "{turn}");
        let arrows = crate::arrows::arrow_poses(&path, &ends);
        let want = (travel / 10.0).floor() as usize;
        assert_eq!(arrows.len(), want, "{arrows:?}");
        for (k, a) in arrows.iter().enumerate() {
            let at = end_pose(start, &truncated(&path.segments, 10.0 * (k as f64 + 1.0)));
            assert!((a.x - at.x).hypot(a.y - at.y) < 1e-6, "{a:?} vs {at:?}");
        }
    }

    #[test]
    fn solve_path_clicks_ends_each_click_where_its_segments_end() {
        let v = bus();
        let start = pose(0.0, 0.0, 0.0);
        let steps = [
            free_step(20.0, 0.0),
            (Click { x: 40.0, y: 6.0 }, Steering::Arc),
            free_step(70.0, 12.0),
        ];
        let (path, ends) = solve_path_clicks(&v, start, &steps);
        assert_eq!(path, solve_path(&v, start, &steps));
        assert_eq!(ends.len(), 3);
        assert!((ends[0] - 20.0).abs() < 1e-9, "{ends:?}");
        assert!(ends.windows(2).all(|w| w[1] > w[0]), "{ends:?}");
        let travel: f64 = path.segments.iter().map(length).sum();
        assert!((ends[2] - travel).abs() < 1e-9, "{ends:?} vs {travel}");
    }

    #[test]
    fn settle_keeps_the_steering_of_kept_clicks() {
        let v = bus();
        let a = free_step(20.0, 0.0);
        let behind = free_step(5.0, 0.0);
        let c = (Click { x: 45.0, y: 5.0 }, Steering::Arc);
        let s = settle(&v, pose(0.0, 0.0, 0.0), &[a, behind, c]);
        assert_eq!(s.steps, vec![a, c]);
        assert_eq!(s.dropped.len(), 1);
        assert_eq!(s.dropped[0].0, 1);
        assert!(s.clamped.is_empty());
    }

    #[test]
    fn a_free_click_over_2_km_is_too_long() {
        let v = bus();
        let far = free_step(2500.0, 0.0);
        let (i, travel) = first_too_long(&v, pose(0.0, 0.0, 0.0), &[free_step(20.0, 0.0), far])
            .expect("too long");
        assert_eq!(i, 1);
        assert!(travel > MAX_CLICK_TRAVEL, "{travel}");
    }

    #[test]
    fn settle_drops_a_free_click_that_is_not_reachable_turning_then_straight() {
        let v = bus();
        let a = free_step(20.0, 0.0);
        // Dentro del círculo de giro del vehículo: no se alcanza girando y luego en recto.
        let inside = free_step(21.0, 2.0);
        let c = free_step(45.0, 5.0);
        let s = settle(&v, pose(0.0, 0.0, 0.0), &[a, inside, c]);
        assert_eq!(s.steps, vec![a, c]);
        assert_eq!(s.dropped, vec![(1, "not reachable turning then straight")]);
        assert!(s.clamped.is_empty());
    }

    /// A dragged trajectory of `bus()`: a trail out to the right and back to
    /// the left, with user clicks at steps 2, 5 and 8 (the rest are trail
    /// points). Each point is the end of a tangent arc no tighter than the
    /// minimum, as the drive records them: four gentle arcs to the right, then
    /// five tighter ones to the left.
    fn dragged() -> Trajectory {
        let r = bus().min_front_axle_radius();
        let arcs = [(2.0 * r, -0.15); 4]
            .into_iter()
            .chain([(1.2 * r, 0.35); 5]);
        let mut at = pose(0.0, 0.0, 0.0);
        let trail: Vec<Click> = arcs
            .map(|(radius, sweep)| {
                at = end_pose(at, &[Segment::Arc { radius, sweep }]);
                Click { x: at.x, y: at.y }
            })
            .collect();
        let follow = Steering::Follow { radius: None };
        Trajectory {
            id: "T1".into(),
            version: crate::store::FORMAT_VERSION,
            vehicle: bus(),
            meters_per_unit: 1.0,
            start: pose(0.0, 0.0, 0.0),
            steering: vec![follow; trail.len()],
            nodes: (0..trail.len()).map(|i| i % 3 == 2).collect(),
            clicks: trail,
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    /// The display style's silhouettes every X m join the cusp silhouette of a
    /// reverse manoeuvre; one within a step of the cusp is merged into it.
    #[test]
    fn interval_silhouettes_join_the_cusp_ones() {
        let v = bus();
        let l = v.wheelbase();
        let t = Trajectory {
            clicks: vec![
                Click { x: 20.02, y: 0.0 },
                Click {
                    x: 20.02 - l - 25.0,
                    y: 0.0,
                },
            ],
            steering: vec![Steering::Arc, Steering::Reverse(Reverse::Straight)],
            nodes: Vec::new(),
            ..dragged()
        };
        let path = solve_path(&t.vehicle, t.start, &t.steps());
        let cusp = cusps(&path);
        assert_eq!(cusp.len(), 1);
        assert!((cusp[0] - 20.02).abs() < 1e-9, "{cusp:?}");
        let travel: f64 = path.segments.iter().map(length).sum();
        let g = Geometry::with_silhouettes_every(&t, 10.0);
        let want = [0.0, 10.0, 20.02, 30.0, 40.0, travel];
        assert_eq!(g.frame_s().len(), want.len(), "{:?}", g.frame_s());
        for (s, w) in g.frame_s().iter().zip(want) {
            assert!((s - w).abs() <= STEP, "{s} contra {w}");
        }
        assert!(g.frame_s().windows(2).all(|w| w[1] - w[0] > STEP + 1e-9));
        assert_eq!(g.polylines.len(), 2, "one line per direction");
    }

    #[test]
    fn a_follow_step_is_the_geometric_tangent_arc_with_the_radius_limit() {
        let v = bus();
        let r = v.min_front_axle_radius();
        let at = pose(0.0, 0.0, 0.0);
        // Un punto abierto da el arco tangente que termina en él, como el
        // Libre geométrico; uno a menos de 1° del rumbo, también (no un recto).
        for open in [Click { x: 20.0, y: 4.0 }, Click { x: 30.0, y: 0.3 }] {
            let solved = solve_step(&v, at, 0.0, (open, Steering::Follow { radius: None }));
            assert_eq!(solved, solve_tangent(at, open, r));
            let Solved::Segments(segments) = solved else {
                panic!("{solved:?}")
            };
            let end = end_pose(at, &segments);
            assert!((end.x - open.x).hypot(end.y - open.y) < 1e-9, "{end:?}");
        }
        // Uno dentro del círculo del radio límite se rechaza: nunca un arco
        // limitado que pase de largo.
        let tight = Click { x: 2.0, y: 2.0 };
        for radius in [None, Some(r + 5.0), Some(r - 3.0)] {
            let solved = solve_step(&v, at, 0.0, (tight, Steering::Follow { radius }));
            assert_eq!(
                solved,
                Solved::Rejected("inside the minimum turning circle"),
                "{radius:?}"
            );
        }
        // El radio fijado rige: a 15 m de radio cabe en el mínimo, no en 20 m.
        let mid = Click { x: 12.0, y: 6.0 };
        assert!(matches!(
            solve_step(&v, at, 0.0, (mid, Steering::Follow { radius: None })),
            Solved::Segments(_)
        ));
        assert!(matches!(
            solve_step(&v, at, 0.0, (mid, Steering::Follow { radius: Some(20.0) })),
            Solved::Rejected(_)
        ));
        // Detrás también se rechaza.
        let behind = (Click { x: -5.0, y: 1.0 }, Steering::Follow { radius: None });
        assert!(matches!(
            solve_step(&v, at, 0.0, behind),
            Solved::Rejected(_)
        ));
    }

    #[test]
    fn a_tight_follow_step_is_dropped_when_settled() {
        let v = bus();
        let tight = (Click { x: 2.0, y: 2.0 }, Steering::Follow { radius: None });
        let s = settle(&v, pose(0.0, 0.0, 0.0), &[tight]);
        assert!(s.steps.is_empty() && s.clamped.is_empty());
        assert_eq!(s.dropped, vec![(0, "inside the minimum turning circle")]);
        let arc = (Click { x: 2.0, y: 2.0 }, Steering::Arc);
        assert_eq!(
            settle(&v, pose(0.0, 0.0, 0.0), &[arc]).clamped.len(),
            1,
            "el arco antiguo sigue avisando"
        );
    }

    #[test]
    fn a_follow_trail_never_turns_tighter_than_the_limit_and_goes_there_and_back() {
        let t = dragged();
        let r = t.vehicle.min_front_axle_radius();
        let path = solve_path(&t.vehicle, t.start, &t.steps());
        assert!(path
            .segments
            .iter()
            .all(|s| !matches!(s, Segment::Arc { radius, .. } if *radius < r - 1e-9)));
        let end = end_pose(path.start, &path.segments);
        assert!(end.heading.abs() > 1.0, "vuelve a la izquierda: {end:?}");
        assert!(
            solve_path_clicks(&t.vehicle, t.start, &t.steps()).1.len() == 9,
            "cada paso se conduce"
        );
    }

    /// Buscar la postura más cercana por la mitad da lo mismo que mirarlas todas,
    /// también con posturas repetidas, como las de un volante que gira detenido.
    #[test]
    fn the_nearest_frame_is_the_first_of_the_closest() {
        let frames: Vec<Frame> = [0.0, 0.05, 0.1, 0.1, 0.1, 0.15, 0.4, 0.4, 0.45]
            .into_iter()
            .map(|s| Frame {
                s,
                units: Vec::new(),
                steer: 0.0,
                arrives: 0.0,
                articulation: Vec::new(),
                reverse: false,
                halves: Vec::new(),
                pivot: None,
            })
            .collect();
        for k in -2..60 {
            let s = f64::from(k) * 0.0125;
            let off = |i: usize| (frames[i].s - s).abs();
            let expected = (0..frames.len()).min_by(|&a, &b| off(a).total_cmp(&off(b)));
            assert_eq!(nearest_frame(&frames, s), expected, "{s}");
        }
        assert_eq!(nearest_frame(&[], 1.0), None);
    }

    /// Las posturas de una sola pasada son las de cortar el recorrido en cada
    /// punto.
    #[test]
    fn the_poses_along_a_path_are_those_of_its_cuts() {
        let path = Path {
            start: pose(3.0, 4.0, 0.5),
            segments: vec![
                Segment::Straight { length: 10.0 },
                Segment::Arc {
                    radius: 12.0,
                    sweep: 1.0,
                },
                Segment::Straight { length: 5.0 },
            ],
        };
        let stations = [0.0, 4.0, 10.0, 10.5, 21.9, 22.0, 26.0, 27.0];
        for (at, s) in poses_at(&path, &stations).into_iter().zip(stations) {
            let cut = end_pose(path.start, &truncated(&path.segments, s));
            let apart = (at.x - cut.x).hypot(at.y - cut.y);
            assert!(
                apart < 1e-9 && (at.heading - cut.heading).abs() < 1e-12,
                "{s}"
            );
        }
    }

    /// Las siluetas de una línea seguida van solo en ella, aunque la
    /// trayectoria se continúe después, y son pocas aunque sea muy larga.
    #[test]
    fn a_followed_line_keeps_its_silhouettes_when_the_path_goes_on() {
        let line = Steering::Line;
        let free = Steering::Waypoint { radius: None };
        let alone = line_stations(&[line], &[Some(80.0)]);
        assert_eq!(alone, vec![20.0, 40.0, 60.0]);
        let on = line_stations(&[line, free, free], &[Some(80.0), None, Some(900.0)]);
        assert_eq!(on, alone);
        let after = line_stations(&[free, line], &[Some(10.0), Some(60.0)]);
        assert_eq!(after, vec![35.0]);
        assert!(line_stations(&[line, free], &[Some(4.0), Some(200.0)]).is_empty());
        for kilometres in [1.0, 5.0, 12.0] {
            let long = line_stations(&[line], &[Some(1000.0 * kilometres)]);
            assert_eq!(long.len(), 39, "{kilometres} km");
        }
    }

    #[test]
    fn interval_stations_fall_every_so_many_metres_before_the_end() {
        assert_eq!(interval_stations(25.0, 10.0), vec![10.0, 20.0]);
        assert_eq!(
            interval_stations(20.0, 10.0),
            vec![10.0],
            "el final ya tiene la suya"
        );
        assert_eq!(interval_stations(5.0, 10.0), Vec::<f64>::new());
        for every in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(interval_stations(100.0, every).is_empty(), "{every}");
        }
    }

    #[test]
    fn an_interval_station_within_a_step_of_a_click_or_warning_is_merged() {
        let interval = interval_stations(45.0, 10.0);
        assert_eq!(interval, vec![10.0, 20.0, 30.0, 40.0]);
        // El clic a 20,02 m ya tiene su silueta; el aviso de 29,97 a 33 m, la
        // suya en 29,97; el inicio, la suya.
        assert_eq!(
            with_interval(&[20.02, 45.0], &[(29.97, 33.0)], &interval),
            vec![20.02, 45.0, 10.0, 40.0]
        );
        // A más de un paso, se conserva.
        assert_eq!(
            with_interval(&[20.08], &[], &[0.04, 20.0]),
            vec![20.08, 20.0]
        );

        let straight = |clicks: &[(f64, f64)]| Trajectory {
            id: "T1".into(),
            version: crate::store::FORMAT_VERSION,
            vehicle: steerline_engine::library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: clicks.iter().map(|&(x, y)| Click { x, y }).collect(),
            steering: vec![Steering::Geometric { radius: None }; clicks.len()],
            nodes: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        };
        let t = straight(&[(20.02, 0.0), (45.0, 0.0)]);
        let g = Geometry::with_silhouettes_every(&t, 10.0);
        let want = [0.0, 10.0, 20.02, 30.0, 40.0, 45.0];
        assert_eq!(g.frame_s().len(), want.len(), "{:?}", g.frame_s());
        for (s, w) in g.frame_s().iter().zip(want) {
            assert!((s - w).abs() <= STEP, "{s} contra {w}");
        }
        assert!(
            g.frame_s().windows(2).all(|w| w[1] - w[0] > STEP + 1e-9),
            "ninguna casi encimada: {:?}",
            g.frame_s()
        );
    }

    #[test]
    fn interval_silhouettes_join_the_click_and_warning_ones() {
        let t = dragged();
        let by_click = Geometry::of(&t);
        let every = 4.0;
        let g = Geometry::with_silhouettes_every(&t, every);
        let travel: f64 = solve_path(&t.vehicle, t.start, &t.steps())
            .segments
            .iter()
            .map(length)
            .sum();
        // Cada silueta por clic sigue, y hay una cerca de cada múltiplo.
        for s in &by_click.frame_s() {
            assert!(g.frame_s().contains(s), "{s}: {:?}", g.frame_s());
        }
        for station in interval_stations(travel, every) {
            assert!(
                g.frame_s().iter().any(|s| (s - station).abs() <= STEP),
                "{station}: {:?}",
                g.frame_s()
            );
        }
        assert!(g.frame_s().len() > by_click.frame_s().len());
        assert!(g.frame_s().windows(2).all(|w| w[0] < w[1]));
        assert!(g
            .plans
            .iter()
            .all(|p| p.paths.len() > t.vehicle.units.len()));
        assert_eq!(g.arrows, by_click.arrows, "las flechas no cambian");
    }

    #[test]
    fn silhouettes_come_only_at_the_user_clicks() {
        let mut t = dragged();
        let g = Geometry::of(&t);
        let units = t.vehicle.units.len();
        // El inicio y los tres clics del usuario.
        assert_eq!(g.frame_s().len(), 1 + 3, "{:?}", g.frame_s());
        assert!(g.plans.iter().all(|p| p.paths.len() > units));
        let (path, ends) = solve_path_nodes(
            &t.vehicle,
            t.start,
            0.0,
            &t.steps(),
            &t.trails,
            &t.node_ends(),
        );
        assert_eq!(ends.len(), 3);
        for (s, end) in g.frame_s()[1..].iter().zip(&ends) {
            assert!((s - end.unwrap()).abs() <= STEP, "{s} contra {end:?}");
        }
        let total: f64 = path.segments.iter().map(length).sum();
        assert!((ends[2].unwrap() - total).abs() < 1e-9);
        // Sin la lista de nodos (formatos 1 a 7) hay una por paso.
        t.nodes.clear();
        assert_eq!(Geometry::of(&t).frame_s().len(), 1 + 9);
    }

    #[test]
    fn simulation_counts_the_user_clicks_not_the_trail_points() {
        let t = dragged();
        let ends = t.node_ends();
        let (path, drawn) = drawn_steps(&t.vehicle, t.start, 0.0, &t.steps(), &t.trails, &ends);
        assert_eq!(drawn.len(), 3);
        assert_eq!(drawn[0].click, t.clicks[2]);
        assert_eq!(drawn[2].click, t.clicks[8]);
        let total: f64 = path.segments.iter().map(length).sum();
        assert!((drawn[2].s_end.unwrap() - total).abs() < 1e-9);
        assert!(drawn.windows(2).all(|w| w[0].s_end < w[1].s_end));
        let sim = Simulation::of(&t, &FreeSteer::default()).expect("se simula");
        assert!(
            sim.simulated.missed.is_empty(),
            "{:?}",
            sim.simulated.missed
        );
        // A 60 km/h no se alcanza ninguno de los tres clics del usuario (índices de nodo).
        let fast = FreeSteer {
            speed_kmh: 60.0,
            ..FreeSteer::default()
        };
        let sim = Simulation::of(&t, &fast).expect("se simula");
        assert_eq!(sim.simulated.missed, vec![0usize, 1, 2]);
    }

    /// La Caterpillar 140, que dirige sus ruedas delanteras y dobla el
    /// bastidor, desde el origen hacia +X con un paso.
    fn grader_driving(click: Click, steering: Steering) -> Trajectory {
        let grader = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap();
        Trajectory {
            id: "T1".into(),
            version: crate::store::FORMAT_VERSION,
            vehicle: grader,
            meters_per_unit: 1.0,
            start: pose(0.0, 0.0, 0.0),
            steering: vec![steering],
            nodes: Vec::new(),
            clicks: vec![click],
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    /// La articulación (rad, sin signo) de una postura con los dos bastidores.
    fn bend(f: &Frame) -> f64 {
        (f.halves[0].heading - f.halves[1].heading).abs()
    }

    /// Cada postura de `frames` está en un tramo de `runs` si y solo si el
    /// bastidor pasa de `limit`; y hay alguna.
    fn assert_flagged_past(frames: &[Frame], runs: &[(f64, f64)], limit: f64) {
        assert!(frames.iter().any(|f| bend(f) > limit));
        for f in frames {
            let flagged = runs.iter().any(|&(a, b)| (a..=b).contains(&f.s));
            assert_eq!(
                flagged,
                bend(f) > limit + 1e-9,
                "s = {}: {}°",
                f.s,
                bend(f).to_degrees()
            );
        }
    }

    /// La vuelta en U de la motoniveladora en su giro mínimo deja el
    /// bastidor en su tope de 20° y no marca nada. Simularla a 10 km/h con
    /// 12 s de tope a tope, o a 5 km/h con 30 s, la lleva por un recorrido más
    /// cerrado mientras gira el volante: el bastidor pasa de 27,7° y de 32,7°,
    /// y esas posturas se marcan, y se dibujan, como las de un remolque que
    /// pasa su articulación máxima.
    #[test]
    fn a_simulated_grader_u_turn_flags_the_poses_past_its_articulation_stop() {
        let r = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap()
            .min_front_axle_radius();
        let t = grader_driving(
            Click { x: 0.0, y: 2.0 * r },
            Steering::FixedArc { radius: None },
        );
        let limit = t.vehicle.frame_steer().unwrap().max_articulation;
        let drawn = Geometry::of(&t);
        let drawn_most = drawn.frames.iter().map(bend).fold(0.0, f64::max);
        assert!(
            limit - drawn_most < 0.01f64.to_radians(),
            "{}°",
            drawn_most.to_degrees()
        );
        assert!(drawn_most <= limit + 1e-9);
        assert!(drawn.sweep.over_articulation.is_empty());
        for (speed_kmh, lock_to_lock_s, most) in [(10.0, 12.0, 27.7), (5.0, 30.0, 32.7)] {
            let settings = FreeSteer {
                speed_kmh,
                lock_to_lock_s,
                ..FreeSteer::default()
            };
            let sim = Simulation::of(&t, &settings).expect("se simula");
            // Un solo clic, un solo tramo, que parte como la trayectoria; sus
            // posturas, simuladas como las simula `Simulation`.
            let [stretch] = &sim.stretches[..] else {
                panic!("{speed_kmh} km/h: {} tramos", sim.stretches.len());
            };
            let initial = t.initial_poses();
            let frames = simulate_start(
                &t.vehicle,
                &sim.simulated.stretches[0],
                STEP,
                initial.as_deref(),
            );
            let worst = frames.iter().map(bend).fold(0.0, f64::max);
            assert!(
                (worst.to_degrees() - most).abs() < 0.05,
                "{speed_kmh} km/h: {}°",
                worst.to_degrees()
            );
            if frames.iter().any(|f| bend(f) > limit + 1e-9) {
                assert_flagged_past(&frames, &stretch.sweep.over_articulation, limit);
                // Una planta donde empieza cada tramo marcado.
                for &(from, _) in &stretch.sweep.over_articulation {
                    assert!(
                        stretch.plans.iter().any(|p| (p.s - from).abs() < 1e-9),
                        "{speed_kmh} km/h: sin planta en {from}"
                    );
                }
            }
        }
    }

    /// Un clic Libre de los de antes, con su curva suave, de la
    /// motoniveladora hacia (0, 9) con los ajustes de siempre: sus
    /// transiciones del volante doblan el bastidor hasta 70,0°, y esas
    /// posturas se marcan.
    #[test]
    fn an_old_libre_click_that_overbends_the_grader_is_flagged() {
        let t = grader_driving(
            Click { x: 0.0, y: 9.0 },
            Steering::Free(FreeSteer::default()),
        );
        let limit = t.vehicle.frame_steer().unwrap().max_articulation;
        let drawn = Geometry::of(&t);
        let worst = drawn.frames.iter().map(bend).fold(0.0, f64::max);
        assert!(
            (worst.to_degrees() - 70.0).abs() < 0.05,
            "{}°",
            worst.to_degrees()
        );
        assert_flagged_past(&drawn.frames, &drawn.sweep.over_articulation, limit);
        for &(from, _) in &drawn.sweep.over_articulation {
            assert!(
                drawn.plans.iter().any(|p| (p.s - from).abs() < 1e-9),
                "sin planta en {from}"
            );
        }
    }

    fn library(id: &str) -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == id)
            .unwrap()
    }

    /// El vehículo `id` de la biblioteca desde el origen hacia +X con los
    /// pasos `steps`, desenganchado en el nodo `at`.
    fn uncoupled(id: &str, steps: Vec<(Click, Steering)>, at: Option<usize>) -> Trajectory {
        let mut t = grader_driving(steps[0].0, steps[0].1);
        t.vehicle = library(id);
        t.set_steps(steps);
        t.uncoupled_at = at;
        t
    }

    /// La suma de las áreas con signo de los anillos `rings` (fórmula del
    /// cordón): los exteriores antihorarios suman y los huecos restan.
    fn area(rings: &[Vec<(f64, f64)>]) -> f64 {
        rings
            .iter()
            .map(|ring| {
                let n = ring.len();
                (0..n)
                    .map(|i| {
                        let (a, b) = (ring[i], ring[(i + 1) % n]);
                        a.0 * b.1 - b.0 * a.1
                    })
                    .sum::<f64>()
                    / 2.0
            })
            .sum()
    }

    /// Si `p` queda dentro de los anillos `rings`, por la regla par-impar.
    fn inside(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> bool {
        let mut odd = false;
        for ring in rings {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                if (a.1 > p.1) != (b.1 > p.1) {
                    let x = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    if p.0 < x {
                        odd = !odd;
                    }
                }
            }
        }
        odd
    }

    /// Un clic en modo arco en (`x`, `y`).
    fn arc_to(x: f64, y: f64) -> (Click, Steering) {
        (Click { x, y }, Steering::Arc)
    }

    #[test]
    fn split_at_cuts_each_kind_of_segment_where_asked() {
        let start = pose(1.0, 2.0, 0.3);
        let segments = vec![
            Segment::Straight { length: 10.0 },
            Segment::Arc {
                radius: 20.0,
                sweep: -0.5,
            },
            Segment::Transition {
                length: 10.0,
                from_steer: 0.0,
                to_steer: 0.3,
                wheelbase: 5.0,
            },
            Segment::Reverse {
                length: 10.0,
                curvature: 0.05,
                wheelbase: 5.0,
                from_steer: 0.1,
                rear_ratio: 0.0,
                frame: None,
            },
        ];
        let path = Path {
            start,
            segments: segments.clone(),
        };
        let travel: f64 = segments.iter().map(length).sum();
        let end = end_pose(start, &segments);
        let mut before = 0.0;
        for seg in &segments {
            let s = before + 4.0;
            let (a, b) = split_at(&path, s);
            let la: f64 = a.segments.iter().map(length).sum();
            let lb: f64 = b.segments.iter().map(length).sum();
            assert!(
                (la - s).abs() < 1e-9 && (la + lb - travel).abs() < 1e-9,
                "{seg:?}"
            );
            assert_eq!(a.start, start);
            assert_eq!(b.start, end_pose(a.start, &a.segments));
            let got = end_pose(b.start, &b.segments);
            assert!(
                (got.x - end.x).hypot(got.y - end.y) < 1e-6
                    && (got.heading - end.heading).abs() < 1e-6,
                "{seg:?}"
            );
            before += length(seg);
        }
        let pivot = Segment::Pivot {
            from_steer: 0.0,
            to_steer: 0.6,
            turn: 0.4,
        };
        let turning = Path {
            start,
            segments: vec![
                Segment::Straight { length: 10.0 },
                pivot,
                Segment::Straight { length: 5.0 },
            ],
        };
        let (a, b) = split_at(&turning, 10.0);
        assert_eq!((a.segments.len(), b.segments[0]), (1, pivot));
        let (a, b) = split_at(&turning, 12.0);
        assert_eq!(
            a.segments,
            vec![
                Segment::Straight { length: 10.0 },
                pivot,
                Segment::Straight { length: 2.0 }
            ]
        );
        assert_eq!(b.segments, vec![Segment::Straight { length: 3.0 }]);
        assert!(split_at(&path, 0.0).0.segments.is_empty());
        assert!(split_at(&path, travel).1.segments.is_empty());
    }

    #[test]
    fn an_uncoupled_drawing_parks_the_trailer_once_at_the_end_of_its_click() {
        let steps = vec![arc_to(30.0, 0.0), arc_to(50.0, 20.0)];
        let t = uncoupled("aashto-wb-19", steps, Some(1));
        let (_, ends) = solve_path_clicks(&t.vehicle, t.start, &t.steps());
        let cut = cut_at(&t).unwrap();
        assert!((cut - ends[0]).abs() < 1e-9);
        let g = Geometry::of(&t);
        let parked: Vec<&PositionedPlan> = g.plans.iter().filter(|p| p.parked).collect();
        assert_eq!(parked.len(), 1);
        assert!((parked[0].s - cut).abs() < 1e-6 && parked[0].units.len() == 2);
        for p in &g.plans {
            if p.s < cut - 1e-6 {
                assert_eq!(p.units.len(), 2, "{}", p.s)
            }
            if p.s > cut + 1e-6 {
                assert_eq!(p.units.len(), 1, "{}", p.s)
            }
        }
        assert!(g.plans.iter().any(|p| p.s > cut + 1.0));
        let tractor = t.vehicle.without_trailers().unwrap();
        let n = crate::draw::front_wheel_traces(&tractor).len();
        assert!(g.sweep.wheels[..n]
            .iter()
            .all(|w| w.len() == g.frames.len()));
        assert!(g.sweep.wheels[n..].iter().all(|w| w.len() < g.frames.len()));
        let alone = Trajectory {
            vehicle: tractor,
            uncoupled_at: None,
            ..t.clone()
        };
        let whole = Trajectory {
            uncoupled_at: None,
            ..t.clone()
        };
        let a = |t: &Trajectory| area(&Geometry::of(t).sweep.body);
        assert!(a(&alone) < a(&t) && a(&t) < a(&whole));
    }

    #[test]
    fn an_uncoupled_path_with_reverse_on_both_sides_of_the_point_parks_the_trailer_at_the_cut() {
        use steerline_engine::free::Reverse;
        let l = library("aashto-wb-19").wheelbase();
        // La marcha atrás en recto lleva el eje trasero al clic.
        let back = |x: f64| (Click { x, y: 0.0 }, Steering::Reverse(Reverse::Straight));
        let steps = vec![
            arc_to(30.0, 0.0),
            back(30.0 - l - 10.0),
            arc_to(50.0, 0.0),
            back(50.0 - l - 5.0),
        ];
        let t = uncoupled("aashto-wb-19", steps.clone(), Some(2));
        let whole = Geometry::of(&uncoupled("aashto-wb-19", steps, None));
        let g = Geometry::of(&t);
        let cut = cut_at(&t).unwrap();
        assert!(g.frames.iter().any(|f| f.reverse && f.s < cut - 1e-6));
        assert!(g.frames.iter().any(|f| f.reverse && f.s > cut + 1e-6));
        let parked = g.plans.iter().find(|p| p.parked).unwrap();
        assert_eq!(parked.units.len(), 2);
        let k = nearest_frame(&whole.frames, cut).unwrap();
        for (p, q) in parked.units.iter().zip(&whole.frames[k].units) {
            assert!(
                (p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 0.05
                    && (p.heading - q.heading).abs() < 0.01
            );
        }
        assert!(g
            .plans
            .iter()
            .filter(|p| p.s > cut + 1e-6)
            .all(|p| p.units.len() == 1));
    }

    #[test]
    fn uncoupling_at_the_start_parks_the_trailer_where_it_starts() {
        let first = uncoupled(
            "aashto-wb-19",
            vec![arc_to(10.0, 0.0), arc_to(40.0, 25.0)],
            None,
        );
        let end = end_pose(first.start, &trajectory_path(&first).segments);
        let units = end_units(&first);
        assert!((units[0][2] - units[1][2]).abs() > 1e-3, "parte girado");
        let (sin, cos) = end.heading.sin_cos();
        let mut t = uncoupled(
            "aashto-wb-19",
            vec![arc_to(end.x + 20.0 * cos, end.y + 20.0 * sin)],
            Some(0),
        );
        t.start = end;
        t.initial_units = units;
        let initial = t.initial_poses().unwrap();
        let g = Geometry::of(&t);
        let same = |p: &UnitPose, q: &UnitPose| {
            (p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-9
                && (p.heading - q.heading).abs() < 1e-9
        };
        assert!(g.plans[0].parked && g.plans[0].s == 0.0 && g.plans[0].units.len() == 2);
        assert!(g.plans[0]
            .units
            .iter()
            .zip(&initial)
            .all(|(p, q)| same(p, q)));
        assert!(g.plans[1..].iter().all(|p| !p.parked && p.units.len() == 1));
        assert!(same(
            &g.frames.iter().find(|f| f.units.len() == 1).unwrap().units[0],
            &initial[0]
        ));
        // El remolque estacionado está dentro de la huella (a 1 cm del borde).
        let trailer = unit_outline(&t.vehicle.units[1], &initial[1]);
        let n = trailer.len() as f64;
        let c = trailer
            .iter()
            .fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
        for &(x, y) in &trailer {
            let d = (c.0 - x).hypot(c.1 - y);
            assert!(
                inside(
                    &g.sweep.body,
                    (x + 0.01 * (c.0 - x) / d, y + 0.01 * (c.1 - y) / d)
                ),
                "({x}, {y})"
            );
        }
    }

    #[test]
    fn every_towed_unit_stays_parked_at_the_point() {
        let steps = vec![arc_to(30.0, 0.0), arc_to(60.0, 15.0)];
        let t = uncoupled("aashto-wb-20d", steps.clone(), Some(1));
        let whole = Geometry::of(&uncoupled("aashto-wb-20d", steps, None));
        let g = Geometry::of(&t);
        let cut = cut_at(&t).unwrap();
        let parked: Vec<&PositionedPlan> = g.plans.iter().filter(|p| p.parked).collect();
        assert_eq!((parked.len(), parked[0].units.len()), (1, 4));
        let k = nearest_frame(&whole.frames, cut).unwrap();
        for (p, q) in parked[0].units.iter().zip(&whole.frames[k].units) {
            assert!(
                (p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 0.05
                    && (p.heading - q.heading).abs() < 0.01
            );
        }
        assert!(g
            .plans
            .iter()
            .filter(|p| p.s > cut + 1e-6)
            .all(|p| p.units.len() == 1));
        let tractor = t.vehicle.without_trailers().unwrap();
        let full_length = g
            .sweep
            .wheels
            .iter()
            .filter(|w| w.len() == g.frames.len())
            .count();
        assert_eq!(full_length, crate::draw::front_wheel_traces(&tractor).len());
    }

    #[test]
    fn the_stretch_that_holds_the_cut_is_the_last_one_starting_at_or_before_it() {
        let restarts = [10.0, 20.0, 30.0];
        for (cut, host) in [
            (0.0, 0),
            (5.0, 0),
            (10.0, 1),
            (15.0, 1),
            (20.0, 2),
            (35.0, 3),
        ] {
            assert_eq!(host_stretch(&restarts, cut), host, "{cut}");
        }
        assert_eq!(host_stretch(&[], 7.0), 0);
    }

    #[test]
    fn an_uncoupled_simulation_parks_the_trailer_at_the_end_of_its_click() {
        let steps = vec![arc_to(30.0, 0.0), arc_to(60.0, 15.0)];
        let settings = FreeSteer::default();
        let coupled = uncoupled("aashto-wb-19", steps.clone(), None);
        let whole = Simulation::of(&coupled, &settings).unwrap();
        assert!(whole.simulated.missed.is_empty());
        let (_, drawn) = drawn_steps(
            &coupled.vehicle,
            coupled.start,
            coupled.start_steer(),
            &coupled.steps(),
            &coupled.trails,
            &coupled.node_ends(),
        );
        for k in [1, 0] {
            let u = Simulation::of(
                &uncoupled("aashto-wb-19", steps.clone(), Some(k)),
                &settings,
            )
            .unwrap();
            let cut = if k == 0 {
                0.0
            } else {
                drawn[k - 1].s_end.unwrap()
            };
            let plans: Vec<&PositionedPlan> = u.stretches.iter().flat_map(|s| &s.plans).collect();
            let parked: Vec<&&PositionedPlan> = plans.iter().filter(|p| p.parked).collect();
            assert_eq!(parked.len(), 1, "{k}");
            assert!(
                (parked[0].s - cut).abs() < 1e-6 && parked[0].units.len() == 2,
                "{k}"
            );
            assert!(
                plans
                    .iter()
                    .filter(|p| p.s > cut + 1e-6)
                    .all(|p| p.units.len() == 1),
                "{k}"
            );
            assert!(
                area(&u.stretches[0].sweep.body) < area(&whole.stretches[0].sweep.body),
                "{k}"
            );
        }
    }

    /// Desenganchada en el final de su último clic: las mismas plantas que
    /// enganchada, la última del conjunto estacionado, y la misma huella.
    #[test]
    fn uncoupling_at_the_last_click_parks_the_whole_combination_at_the_end() {
        let steps = vec![arc_to(30.0, 0.0), arc_to(50.0, 20.0)];
        let coupled = Geometry::of(&uncoupled("aashto-wb-19", steps.clone(), None));
        let g = Geometry::of(&uncoupled("aashto-wb-19", steps, Some(2)));
        assert_eq!(g.frame_s(), coupled.frame_s());
        let last = g.plans.last().unwrap();
        assert!(last.parked && last.units.len() == 2);
        assert_eq!(g.plans.iter().filter(|p| p.parked).count(), 1);
        let (a, b) = (area(&g.sweep.body), area(&coupled.sweep.body));
        assert!((a - b).abs() <= 1e-6 * b.abs(), "{a} / {b}");
    }

    /// La vista previa desenganchada dibuja una vez el conjunto estacionado
    /// en el punto, y su silueta activa es la del tractor solo.
    #[test]
    fn an_uncoupled_preview_draws_the_parked_combination_once_and_ends_with_the_tractor() {
        let steps = vec![arc_to(30.0, 0.0), arc_to(50.0, 20.0)];
        let t = uncoupled("aashto-wb-19", steps, Some(1));
        let (path, ends) = solve_path_clicks(&t.vehicle, t.start, &t.steps());
        let cut = cut_at(&t).unwrap();
        let wires = path_wires_from(&t.vehicle, 5.0, 1.0, &path, &ends, None, Some(cut));
        let parts = Parts::of(&t.vehicle, &path, None, Some(cut));
        let at_cut = parts.before.last().unwrap();
        assert!((at_cut.s - cut).abs() < 1e-6);
        let parked = vehicle_wires(&PlanView::new(&t.vehicle), at_cut, 1.0);
        let parked_text = format!("{parked:?}");
        let times = wires
            .windows(parked.len())
            .filter(|w| format!("{w:?}") == parked_text)
            .count();
        assert_eq!(times, 1);
        let (tractor, last) = parts.last().unwrap();
        assert_eq!(tractor.units.len(), 1);
        let active = vehicle_wires(&PlanView::new(tractor), last, 1.0);
        assert_eq!(
            format!("{:?}", &wires[wires.len() - active.len()..]),
            format!("{active:?}")
        );
    }

    /// Un WB-19 cuyo segundo clic gira el volante detenido (`Waypoint`), que
    /// Simular no alcanza, y dos clics más en recto, que sí alcanza.
    fn missing_its_second_click() -> Vec<(Click, Steering)> {
        let mut steps = vec![
            arc_to(20.0, 0.0),
            (
                Click { x: 40.0, y: 12.0 },
                Steering::Waypoint { radius: None },
            ),
        ];
        let start = pose(0.0, 0.0, 0.0);
        let path = solve_path(&library("aashto-wb-19"), start, &steps);
        let end = end_pose(start, &path.segments);
        let (sin, cos) = end.heading.sin_cos();
        let ahead = |d: f64| arc_to(end.x + d * cos, end.y + d * sin);
        steps.extend([ahead(20.0), ahead(40.0)]);
        steps
    }

    /// Simulada con un clic no alcanzado en medio, el tramo que contiene el
    /// punto se parte en él: en el final del clic no alcanzado (el tramo que
    /// vuelve a partir ahí), en un clic posterior (a sus metros desde que
    /// vuelve a partir) y antes del no alcanzado (los tramos siguientes, el
    /// tractor solo).
    #[test]
    fn an_uncoupled_simulation_with_a_missed_click_splits_the_stretch_that_holds_the_point() {
        let steps = missing_its_second_click();
        let settings = FreeSteer::default();
        let coupled = uncoupled("aashto-wb-19", steps.clone(), None);
        let (_, drawn) = drawn_steps(
            &coupled.vehicle,
            coupled.start,
            coupled.start_steer(),
            &coupled.steps(),
            &coupled.trails,
            &coupled.node_ends(),
        );
        let whole = Simulation::of(&coupled, &settings).unwrap();
        assert_eq!(whole.simulated.missed, vec![1]);
        assert_eq!(whole.stretches.len(), 2);
        let restarts: Vec<f64> = whole
            .simulated
            .missed
            .iter()
            .map(|&i| drawn[i].s_end.unwrap())
            .collect();
        for k in [1, 2, 3] {
            let cut = drawn[k - 1].s_end.unwrap();
            let host = host_stretch(&restarts, cut);
            let from = host.checked_sub(1).map_or(0.0, |j| restarts[j]);
            let u = Simulation::of(
                &uncoupled("aashto-wb-19", steps.clone(), Some(k)),
                &settings,
            )
            .unwrap();
            assert_eq!(u.stretches.len(), 2, "{k}");
            let parked: Vec<(usize, f64, usize)> = u
                .stretches
                .iter()
                .enumerate()
                .flat_map(|(i, s)| {
                    s.plans
                        .iter()
                        .filter(|p| p.parked)
                        .map(move |p| (i, p.s, p.units.len()))
                })
                .collect();
            assert_eq!(parked.len(), 1, "{k}: {parked:?}");
            let (stretch, at, units) = parked[0];
            assert_eq!((stretch, units), (host, 2), "{k}");
            assert!(
                (at - (cut - from)).abs() < 1e-6,
                "{k}: {at} / {}",
                cut - from
            );
            // Antes del punto, el conjunto; después, el tractor solo.
            for (i, s) in u.stretches.iter().enumerate() {
                for p in s.plans.iter().filter(|p| !p.parked) {
                    let with_trailer = i < host || (i == host && p.s < at);
                    let want = if with_trailer { 2 } else { 1 };
                    assert_eq!(p.units.len(), want, "{k}: tramo {i}, s = {}", p.s);
                }
            }
            match k {
                // En el final del clic no alcanzado: el corte cae en el
                // reinicio, al comienzo del tramo que vuelve a partir ahí.
                2 => assert!(host == 1 && cut == restarts[0] && at.abs() < 1e-9),
                // En un clic posterior: el tramo parte después del inicio.
                3 => assert!(host == 1 && from > 0.0 && at > 1.0),
                // Antes del no alcanzado: el tramo siguiente, el tractor solo.
                _ => assert_eq!(host, 0),
            }
        }
    }

    /// Con el punto en el final del último clic y ese clic no alcanzado, la
    /// simulación no llega al punto: va enganchada entera, sin conjunto
    /// estacionado. El dibujo sí lo estaciona.
    #[test]
    fn an_uncoupled_simulation_that_misses_its_last_click_stays_coupled() {
        let mut steps = missing_its_second_click();
        steps.truncate(2);
        let t = uncoupled("aashto-wb-19", steps, Some(2));
        let sim = Simulation::of(&t, &FreeSteer::default()).unwrap();
        assert_eq!(sim.simulated.missed, vec![1]);
        let plans: Vec<&PositionedPlan> = sim.stretches.iter().flat_map(|s| &s.plans).collect();
        assert!(!plans.is_empty());
        assert!(plans.iter().all(|p| !p.parked && p.units.len() == 2));
        let g = Geometry::of(&t);
        assert_eq!(g.plans.iter().filter(|p| p.parked).count(), 1);
    }

    /// Al resolver de nuevo una trayectoria (`walk`, como en Editar, Quitar,
    /// Vehículo y Continuar), cada clic Libre gira el volante detenido desde
    /// el que dejó el anterior; el primero, desde el de partida, el que deja
    /// la trayectoria que se continúa. Y pasa por su punto.
    #[test]
    fn walk_steers_libre_clicks_stopped_from_the_wheel_it_carries() {
        let v = library("redevu-bus-interurbano");
        let start = pose(0.0, 0.0, 0.0);
        let waypoint = Steering::Waypoint { radius: None };
        let steps = [
            (Click { x: 20.0, y: 6.0 }, waypoint),
            (Click { x: 40.0, y: 4.0 }, waypoint),
            (Click { x: 60.0, y: 12.0 }, waypoint),
        ];
        let walked = walk(&v, start, 0.2, &steps, &[]);
        let mut steer = 0.2;
        for (w, &(click, _)) in walked.iter().zip(&steps) {
            let Solved::Segments(s) = &w.solved else {
                panic!("{:?}", w.solved)
            };
            assert!((w.steer - steer).abs() < 1e-9, "{} / {steer}", w.steer);
            assert_eq!(
                w.solved,
                steerline_engine::path::stop_and_steer(&v, w.at, w.steer, click, None)
            );
            let Segment::Pivot { from_steer, .. } = s[0] else {
                panic!("{s:?}")
            };
            assert!((from_steer - w.steer).abs() < 1e-12);
            let end = end_pose(w.at, s);
            assert!((end.x - click.x).hypot(end.y - click.y) < 1e-9);
            steer = steer_after(&v, w.at, w.steer, s);
        }
    }

    /// Una máquina de articulación central no gira detenida (su bastidor se
    /// doblaría y movería la carrocería): sus clics Libre siguen llegando en
    /// S hacia el siguiente, sin giros detenidos.
    #[test]
    fn an_articulated_machine_still_arrives_in_s() {
        let v = library("ficha-cargador-cat-950gc");
        let start = pose(0.0, 0.0, 0.0);
        let waypoint = Steering::Waypoint { radius: None };
        let steps = [
            (Click { x: 12.0, y: -1.5 }, waypoint),
            (Click { x: 20.0, y: 0.0 }, waypoint),
        ];
        let walked = walk(&v, start, 0.0, &steps, &[]);
        let path = walked_path(start, &walked);
        assert!(!path
            .segments
            .iter()
            .any(|s| matches!(s, Segment::Pivot { .. })));
        let plain = solve_tangent(start, steps[0].0, v.min_front_axle_radius());
        assert_ne!(walked[0].solved, plain, "el primer clic se resuelve en S");
        let Solved::Segments(first) = &walked[0].solved else {
            panic!("{:?}", walked[0].solved)
        };
        assert!(end_pose(start, first).heading.abs() < 1e-6);
    }

    /// El perfil de velocidad de un dibujo Libre tiene tope solo en el clic
    /// que gira mucho el volante detenido (de 0,4° a 21°), no en el que lo
    /// gira poco: con la norma de 6 s de tope a tope, sin simulación, y el
    /// margen de alcance de la trayectoria.
    #[test]
    fn the_speed_profile_of_a_libre_drawing_is_capped_only_at_a_large_stopped_turn() {
        use steerline_engine::speed::SpeedSettings;
        let mut t = grader_driving(
            Click { x: 30.0, y: 0.2 },
            Steering::Waypoint { radius: None },
        );
        t.vehicle = library("redevu-bus-interurbano");
        t.clicks.push(Click { x: 40.0, y: 8.0 });
        t.steering.push(Steering::Waypoint { radius: None });
        let walked = walk(&t.vehicle, t.start, 0.0, &t.steps(), &[]);
        let Solved::Segments(first) = &walked[0].solved else {
            panic!("{:?}", walked[0].solved)
        };
        let station: f64 = first.iter().map(length).sum();
        let caps = stopped_turn_caps(&t, &SpeedSettings::default());
        assert_eq!(caps.len(), 1, "{caps:?}");
        assert!((caps[0].0 - station).abs() < 1e-6, "{caps:?} / {station}");
        assert!(caps[0].1 > 0.0 && caps[0].1 < 10.0, "{caps:?}");
    }
}
