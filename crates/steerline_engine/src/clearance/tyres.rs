//! Los neumáticos de un vehículo, para las líneas que no pueden pisar: cada uno
//! es el rectángulo de su diámetro por su ancho, en su eje real y girado como va
//! en cada postura.
//!
//! Las trazas que se dibujan (`Sweep::wheels`) no sirven para eso: son una línea
//! por rueda, la de su flanco exterior, y solo del eje equivalente de cada
//! grupo.

use std::f64::consts::{FRAC_PI_2, PI};
use std::rc::Rc;
use std::sync::Arc;

use super::convex::depth;
use super::Point;
use crate::frame_steer::FrameSteer;
use crate::kinematics::{rear_axle_steer, Frame, Pole, UnitPose};
use crate::library::origin;
use crate::model_3d::spec::inner_duals;
use crate::plan_view::{on_tracks, tyre_diameters};
use crate::side_view::{front_group, rear_group};
use crate::sweep::{ackermann, parts_local, Piece, Pieces, Poses, Steps, Tyre as Plan};
use crate::vehicle::{Axle, Vehicle};

/// En un paso más corto que esto (m) no se mide cuánto gira una rueda por metro.
const SHORT: f64 = 1e-4;
/// Dos ángulos a menos de esto (rad) son el mismo: lo que se mueve la punta de un
/// neumático es menos de una centésima de milímetro.
const SAME_ANGLE: f32 = 1e-5;
/// El ancho (m) desde el que un neumático trasero ya cuenta sus dos gemelos, y lo
/// que los separa: como los dibuja su modelo 3D.
const DUAL_WIDTH: f64 = 0.40;
const DUAL_GAP: f64 = 0.03;

/// Un neumático en marcha.
pub(super) struct Tyre {
    /// La unidad que lo lleva: su lugar entre las posturas.
    pub unit: usize,
    plan: Plan,
    /// Por `Frame`, los dos ángulos (rad, respecto de su unidad) entre los que va
    /// al llegar, y los dos entre los que va al salir. Vacío si va fijo.
    turns: Vec<[f32; 4]>,
}

impl Tyre {
    /// Cuánto queda por delante del eje de su unidad.
    pub(super) fn ahead(&self) -> f64 {
        self.plan.ahead
    }

    /// El medio de su costado de adentro, en el `Frame` `k`.
    pub(super) fn inside(&self, poses: &Poses, k: usize) -> Point {
        let (ahead, left) = (self.plan.ahead, self.plan.left);
        let left = left.signum() * (left.abs() - self.plan.width / 2.0).max(0.0);
        poses.place(k, self.unit, (ahead, left))
    }

    /// Si gira respecto de su unidad.
    #[cfg(test)]
    pub(super) fn is_steered(&self) -> bool {
        !self.turns.is_empty()
    }

    /// Suma a `out` sus esquinas en el `Frame` `k`, en cada uno de `angles`, con el
    /// neumático agrandado `grow` veces.
    fn turned(&self, poses: &Poses, k: usize, angles: &[f32], grow: f64, out: &mut Vec<Point>) {
        for (i, &angle) in angles.iter().enumerate() {
            if !angles[..i].contains(&angle) {
                let corners = self.plan.corners(f64::from(angle), grow);
                out.extend(corners.map(|q| poses.place(k, self.unit, q)));
            }
        }
    }

    /// Suma a `out` sus esquinas en las dos posturas de un paso: como sale de
    /// una y como llega a la otra. Si gira entre las dos, va agrandado como en
    /// `Plan::turning`, para que su envolvente cubra el arco de cada esquina.
    pub(super) fn points(&self, poses: &Poses, step: (u32, u32), out: &mut Vec<Point>) {
        let (from, to) = (step.0 as usize, step.1 as usize);
        if self.turns.is_empty() {
            self.turned(poses, from, &[0.0], 1.0, out);
            self.turned(poses, to, &[0.0], 1.0, out);
            return;
        }
        let arrives = &self.turns[to][..2];
        if from == to {
            // Una sola postura: lo que gire en ella va aparte (`of`).
            return self.turned(poses, to, arrives, 1.0, out);
        }
        let leaves = &self.turns[from][2..];
        let angles = || leaves.iter().chain(arrives).copied();
        let most = angles().fold(f32::NEG_INFINITY, f32::max);
        let least = angles().fold(f32::INFINITY, f32::min);
        let grow = 1.0 / (f64::from(most - least) / 2.0).cos();
        self.turned(poses, from, leaves, grow, out);
        self.turned(poses, to, arrives, grow, out);
    }

    /// Suma a `out` sus esquinas en el `Frame` `k`, como llega y como sale.
    pub(super) fn at(&self, poses: &Poses, k: usize, out: &mut Vec<Point>) {
        let turns = self.turns.get(k).map_or(&[0.0][..], |turns| &turns[..]);
        self.turned(poses, k, turns, 1.0, out);
    }
}

/// Lo que gira un neumático (rad) respecto de su unidad.
enum Turn<'a> {
    Fixed,
    /// Según la dirección de la bicicleta de la primera unidad (como
    /// `Frame::steer`) y su lugar a la izquierda del eje de la carrocería.
    Steer(Box<dyn Fn(f64, f64) -> f64 + 'a>),
    /// Según las posturas de las unidades.
    Units(Box<ByUnits<'a>>),
}

type ByUnits<'a> = dyn Fn(&[UnitPose]) -> f64 + 'a;

/// Los neumáticos de un eje real, o de cada uno de los de un grupo.
struct Wheels<'a> {
    unit: usize,
    /// Dónde va, en m por delante del eje de su unidad.
    ahead: f64,
    axle: &'a Axle,
    /// Su largo, en m.
    length: f64,
    /// Si lleva dos neumáticos por lado.
    duals: bool,
    turn: Turn<'a>,
}

/// Un neumático que rueda, sus pasos y si puede asomar de la carrocería.
type Rolling = (Tyre, Steps, bool);

/// Lo que barren los neumáticos de `vehicle` por `frames`: los que ruedan, por eje, y
/// lo que barren al girar con el vehículo detenido. `pieces` son las piezas de su
/// huella y `moved`, el vehículo que las lleva y sus posturas: los mismos o, en una
/// máquina que se dibuja con sus dos bastidores, los de `sweep::halves`.
pub(super) fn of(
    vehicle: &Vehicle,
    frames: &[Frame],
    pieces: &Pieces,
    moved: (&Vehicle, &[Frame]),
) -> (Vec<Vec<Rolling>>, Option<Piece>) {
    // El eje de un grupo y el tamaño del neumático se buscan por el id de la
    // biblioteca: una copia del usuario lleva los del vehículo del que salió.
    let named = Vehicle {
        id: origin(vehicle).unwrap_or(&vehicle.id).to_string(),
        ..vehicle.clone()
    };
    let steering = Steering::of(vehicle, frames);
    let mut rolling = Vec::new();
    let mut turned = Vec::new();
    for wheels in axles(&named) {
        let sides: &[f64] = if wheels.axle.track == 0.0 {
            &[0.0]
        } else {
            &[1.0, -1.0]
        };
        // Con gemelos, el de adentro también: el rectángulo de los dos.
        let single = wheels.axle.tyre_width;
        let width = if wheels.duals {
            2.0 * single + DUAL_GAP
        } else {
            single
        };
        let mut axle = Vec::with_capacity(sides.len());
        for side in sides {
            let plan = Plan {
                ahead: wheels.ahead,
                left: side * (wheels.axle.track + single - width) / 2.0,
                length: wheels.length,
                width,
            };
            let turns = turns(&wheels.turn, plan.left, frames, &steering);
            if let Turn::Steer(angle) = &wheels.turn {
                for &(k, from, to) in &steering.stops {
                    let pose = moved.1[k].units[wheels.unit];
                    let (from, to) = (angle(from, plan.left), angle(to, plan.left));
                    turned.push((k, plan.turning(&pose, from, to)));
                }
            }
            let steps = steady(&pieces.steps[wheels.unit], &turns);
            let sticks_out = sticks_out(&plan, turns.is_empty(), moved.0, wheels.unit);
            let tyre = Tyre {
                unit: wheels.unit,
                plan,
                turns,
            };
            axle.push((tyre, steps, sticks_out));
        }
        rolling.push(axle);
    }
    turned.sort_by_key(|&(k, _)| k);
    (rolling, Piece::turning(turned.into_iter()))
}

/// Los ejes reales de `vehicle`, con sus neumáticos.
fn axles(vehicle: &Vehicle) -> Vec<Wheels<'_>> {
    let halves = vehicle.declared_joint().is_some();
    let frame = vehicle.frame_steer();
    let duals = inner_duals(vehicle.catalogue_id());
    // Con dirección delantera, el centro de giro va en la recta del eje virtual, a
    // `base` del delantero; con dirección solo trasera, en la del delantero.
    let wheelbase = vehicle.wheelbase();
    let (line, base) = if vehicle.is_rear_only() {
        (wheelbase, wheelbase)
    } else {
        let base = vehicle.steering_wheelbase();
        (wheelbase - base, base)
    };
    let ratio = vehicle.rear_steer_ratio();
    let steered = |ahead: f64| -> Turn {
        if vehicle.is_articulated_symmetric() {
            // Sin la unión declarada se dibuja como un cuerpo cuyos ejes giran
            // enteros, el delantero con la dirección y el trasero al revés.
            let sign = if ahead > 0.0 { 1.0 } else { -ratio };
            return Turn::Steer(Box::new(move |steer, _| (sign * steer.tan()).atan()));
        }
        Turn::Steer(Box::new(move |steer, left| {
            ackermann(ahead - line, base, left, steer)
        }))
    };
    let mut out = Vec::new();
    for (i, unit) in vehicle.units.iter().enumerate() {
        // Una carga sobre soportes no lleva ruedas.
        if unit.is_load() {
            continue;
        }
        let (front_length, rear_length) = tyre_diameters(vehicle, i);
        // Los ejes de un grupo, si caben todos en la unidad; si no, el
        // equivalente, como en la vista en planta.
        let group = |axle: &Axle, offsets: &'static [f64], length: f64| -> &'static [f64] {
            let fits = |x: f64| x >= length / 2.0 && x <= unit.length - length / 2.0;
            if offsets.iter().all(|offset| fits(axle.position + offset)) {
                offsets
            } else {
                &[0.0]
            }
        };
        if let Some(axle) = &unit.steer_axle {
            let to_rear = unit.rear_axle.position - axle.position;
            if i == 0 && on_tracks(vehicle) {
                // Cada oruga apoya entera, de una rueda a la otra.
                out.push(Wheels {
                    unit: 0,
                    ahead: to_rear / 2.0,
                    axle,
                    length: to_rear + front_length,
                    duals: false,
                    turn: Turn::Fixed,
                });
                continue;
            }
            let pole = Pole::all(vehicle).into_iter().find(|p| p.trailer() == i);
            let pole = pole.map(Rc::new);
            for offset in group(axle, front_group(&vehicle.id, i), front_length) {
                let ahead = to_rear - offset;
                let turn = if let Some(pole) = pole.clone() {
                    Turn::Units(Box::new(move |units| pole.steer(units).unwrap_or(0.0)))
                } else if let Some(frame) = frame {
                    // Las ruedas giran respecto de su bastidor, alrededor del
                    // centro de giro del eje en el giro estable con ese ángulo.
                    Turn::Steer(Box::new(move |steer, left| {
                        let psi = frame.total(steer);
                        let (sin, cos) = frame.split(psi).1.sin_cos();
                        let curvature = psi.signum() / frame.front_radius(psi);
                        sin.atan2(cos - left * curvature)
                    }))
                } else if i > 0 || halves || vehicle.is_rear_only() || vehicle.is_skid_steer() {
                    Turn::Fixed
                } else {
                    steered(ahead)
                };
                out.push(Wheels {
                    unit: i,
                    // Un bastidor delantero va por su propio eje.
                    ahead: if halves { -offset } else { ahead },
                    axle,
                    length: front_length,
                    duals: false,
                    turn,
                });
            }
        }
        for offset in group(&unit.rear_axle, rear_group(&vehicle.id, i), rear_length) {
            let turn = if i > 0 && unit.rear_steering.is_some() {
                Turn::Units(Box::new(move |units| rear_axle_steer(vehicle, i, units)))
            } else if i == 0 && !halves && (vehicle.is_rear_only() || ratio != 0.0) {
                if vehicle.is_skid_steer() {
                    Turn::Fixed
                } else {
                    steered(-offset)
                }
            } else {
                Turn::Fixed
            };
            out.push(Wheels {
                unit: if halves { 1 } else { i },
                ahead: -offset,
                axle: &unit.rear_axle,
                length: rear_length,
                duals: duals && unit.rear_axle.tyre_width < DUAL_WIDTH,
                turn,
            });
        }
    }
    out
}

/// Hacia dónde van las ruedas en cada postura, en ángulos de la bicicleta como
/// `Frame::steer`.
struct Steering {
    /// Por `Frame`, la dirección con que llegan y la dirección con que salen.
    ends: Vec<(f64, f64)>,
    /// Dónde giran en su lugar: en qué `Frame`, y de qué dirección a cuál.
    stops: Vec<(usize, f64, f64)>,
}

impl Steering {
    fn of(vehicle: &Vehicle, frames: &[Frame]) -> Self {
        let leaves = |f: &Frame| f.pivot.map_or(f.arrives, |(_, to)| to);
        let mut ends: Vec<(f64, f64)> = frames.iter().map(|f| (f.arrives, leaves(f))).collect();
        let pivots = frames.iter().enumerate();
        let pivots = pivots.filter_map(|(k, f)| f.pivot.map(|(from, to)| (k, from, to)));
        let mut stops: Vec<(usize, f64, f64)> = pivots.collect();
        if let (true, [first, next, ..]) = (vehicle.is_rear_only(), frames) {
            // Aunque antes barra de tope a tope (`kinematics::simulate_from`),
            // sale con la dirección de su primer tramo, que avanzando es una sola.
            ends[0].1 = if next.reverse { first } else { next }.arrives;
        }
        if let Some(frame) = vehicle.frame_steer() {
            jumps(&frame, frames, &mut ends, &mut stops);
        }
        Steering { ends, stops }
    }
}

/// Una motoniveladora que retrocede pone de una vez sus ruedas como pide cada
/// curva, sin que la postura lo diga: donde parte cada tramo o, si retrocede
/// doblada, donde el bastidor le queda recto. Hasta ahí van en su tope, y esa
/// postura ya trae la dirección nueva.
fn jumps(
    frame: &FrameSteer,
    frames: &[Frame],
    ends: &mut [(f64, f64)],
    stops: &mut Vec<(usize, f64, f64)>,
) {
    /// Un bastidor que se dobla menos que esto (rad) está recto: donde queda
    /// recto se busca a 0,05 mm, y ahí lleva todavía hasta 2e-5.
    const STRAIGHT: f64 = 3e-5;
    let bent = |steer: f64| steer.abs() > frame.max_steer + STRAIGHT;
    for (k, pair) in frames.windows(2).enumerate() {
        let (here, next) = (pair[0].arrives, pair[1].arrives);
        if !pair[1].reverse || here == next {
            continue;
        }
        if !bent(here) {
            // Si van a pasar de su tope, hasta él: el resto lo da el bastidor.
            ends[k].1 = next.clamp(-frame.max_steer, frame.max_steer);
            stops.push((k, here, ends[k].1));
        } else if !bent(next) {
            ends[k + 1].0 = frame.max_steer.copysign(here);
            stops.push((k + 1, ends[k + 1].0, next));
        }
    }
}

/// Entre qué ángulos está un neumático en cada `Frame`, al llegar y al salir;
/// vacío si va fijo.
///
/// Dentro de un paso el volante puede cambiar de golpe lo que gira, y hasta de
/// sentido: la rueda no va entonces en línea de un ángulo al otro, y el del
/// quiebre (`kink`) va en las dos posturas del paso.
fn turns(turn: &Turn, left: f64, frames: &[Frame], steering: &Steering) -> Vec<[f32; 4]> {
    let angle = match turn {
        Turn::Fixed => return Vec::new(),
        Turn::Units(angle) => {
            let own = frames.iter().map(|f| angle(&f.units) as f32);
            return own.map(|angle| [angle; 4]).collect();
        }
        Turn::Steer(angle) => |steer| angle(steer, left),
    };
    let ends = steering.ends.iter();
    let ends: Vec<(f64, f64)> = ends.map(|&(a, b)| (angle(a), angle(b))).collect();
    let mut out: Vec<[f32; 4]> = ends
        .iter()
        .map(|&(arrives, leaves)| [arrives, arrives, leaves, leaves].map(|x| x as f32))
        .collect();
    let long = |k: usize| frames[k].s - frames[k - 1].s;
    // Cuánto gira por metro en el paso que llega a `k`, si se puede medir.
    let rate = |k: usize| {
        let measured = (1..frames.len()).contains(&k) && long(k) > SHORT;
        measured.then(|| (ends[k].0 - ends[k - 1].1) / long(k))
    };
    let rolls_through = |k: usize| ends[k].0 == ends[k].1;
    for k in 1..frames.len() {
        let before = rate(k - 1).filter(|_| rolls_through(k - 1));
        let after = rate(k + 1).filter(|_| rolls_through(k));
        if let Some(kink) = kink((ends[k - 1].1, ends[k].0), long(k), before, after) {
            out[k - 1][3] = kink as f32;
            out[k][1] = kink as f32;
        }
    }
    out
}

/// En un paso de `long` metros en que una rueda va del ángulo `from` al `to`, el
/// que lleva donde cambia de golpe lo que gira por metro: antes, como en el paso
/// anterior (`before`); después, como en el siguiente (`after`). Si falta uno de
/// los dos, el cambio puede estar en cualquier parte, y es el que más se aparta.
/// `None` si gira parejo.
fn kink((from, to): (f64, f64), long: f64, before: Option<f64>, after: Option<f64>) -> Option<f64> {
    let (at, angle) = match (before, after) {
        (Some(before), Some(after)) => {
            let at = (to - from - after * long) / (before - after);
            (at > 0.0 && at < long).then_some((at, from + before * at))?
        }
        (Some(before), None) => (long, from + before * long),
        (None, Some(after)) => (0.0, to - after * long),
        (None, None) => return None,
    };
    let even = from + (to - from) * at / long;
    ((angle - even).abs() > f64::from(SAME_ANGLE)).then_some(angle)
}

/// Los pasos de un neumático: los de su unidad, y uno por uno donde su ángulo
/// cambia dentro de alguno.
fn steady(steps: &Steps, turns: &[[f32; 4]]) -> Steps {
    if turns.is_empty() {
        return steps.clone();
    }
    let still = |from: usize, to: usize| {
        let first = turns[from][2];
        let between = turns[from + 1..to].iter().flatten();
        let mut angles = turns[from][2..]
            .iter()
            .chain(between)
            .chain(&turns[to][..2]);
        angles.all(|angle| (angle - first).abs() < SAME_ANGLE)
    };
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(steps.len());
    for &(from, to) in steps.iter() {
        if to <= from + 1 || still(from as usize, to as usize) {
            out.push((from, to));
        } else {
            out.extend((from..to).map(|k| (k, k + 1)));
        }
    }
    Arc::from(out)
}

/// Los pasos en que varios neumáticos van parejos: los de cada uno (`steps`),
/// cortados donde se corta alguno.
pub(super) fn together(steps: &[Steps]) -> Steps {
    let ends = steps.iter().flat_map(|steps| steps.iter());
    let mut ends: Vec<u32> = ends.flat_map(|&(from, to)| [from, to]).collect();
    ends.sort_unstable();
    ends.dedup();
    if let [only] = ends[..] {
        return Arc::from([(only, only)]);
    }
    ends.windows(2).map(|w| (w[0], w[1])).collect()
}

/// Los pasos `steps` de un eje de la unidad `unit`, partidos en pasadas: seguidos, y sin
/// girar entre todos más de 135°. Se montan una en otra: lo que pase mientras el eje gira
/// 90° o menos cabe entero en alguna.
pub(super) fn passes(steps: &Steps, poses: &Poses, unit: usize) -> Vec<Steps> {
    const MOST: f64 = 0.75 * PI;
    const OVER: f64 = FRAC_PI_2;
    // El rumbo de cada paso, sin saltos de una vuelta.
    let mut before: Option<(f64, Point)> = None;
    let headings = steps.iter().map(|&(from, _)| {
        let [_, _, s, c] = poses.of(from as usize, unit);
        let turned = before.map_or(0.0, |(turned, (c0, s0))| {
            turned + (c0 * s - s0 * c).atan2(c0 * c + s0 * s)
        });
        before = Some((turned, (c, s)));
        turned
    });
    let headings: Vec<f64> = headings.collect();
    // Cuántos seguidos no giran entre todos más que `most`.
    let run = |all: &mut dyn Iterator<Item = &f64>, most: f64| {
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let run = all.take_while(|&&x| {
            (low, high) = (low.min(x), high.max(x));
            high - low <= most
        });
        run.count()
    };
    let (mut out, mut first): (Vec<Steps>, usize) = (Vec::new(), 0);
    loop {
        let end = first + run(&mut headings[first..].iter(), MOST);
        out.push(Arc::from(&steps[first..end]));
        if end >= steps.len() {
            return out;
        }
        first = end + 1 - run(&mut headings[first..=end].iter().rev(), OVER);
    }
}

/// Si el neumático `plan` de la unidad `unit` puede asomar de la planta con que
/// se calcula su huella: si, en algún ángulo, no cabe en una de sus piezas.
fn sticks_out(plan: &Plan, fixed: bool, vehicle: &Vehicle, unit: usize) -> bool {
    /// Lo que se le perdona al redondeo, en metros.
    const EVEN: f64 = 1e-9;
    let parts = parts_local(&vehicle.units[unit]);
    !parts.iter().any(|part| {
        let part: Vec<[f64; 2]> = part.iter().map(|&(x, y)| [x, y]).collect();
        if fixed {
            let mut corners = plan.corners(0.0, 1.0).into_iter();
            corners.all(|q| depth(&part, q) >= -EVEN)
        } else {
            depth(&part, (plan.ahead, plan.left)) >= plan.length.hypot(plan.width) / 2.0
        }
    })
}
