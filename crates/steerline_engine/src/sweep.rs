//! Huella de barrido: contorno exacto de la carrocería, envolventes a cada
//! lado para la vista previa, trazas de las ruedas y contornos del vehículo
//! para dibujar, a partir de los `Frame` de la cinemática.
//!
//! La huella que se dibuja es `Sweep::body`: la unión, sobre cada pieza
//! convexa de cada unidad (su contorno o, con una planta de rectángulos,
//! cada rectángulo de `Unit::body`) y cada par de `Frame` seguidos, de la
//! envolvente convexa de sus dos posturas (la región que barre la pieza en
//! ese paso; con pasos de 5 cm, los arcos de las esquinas se apartan de ella
//! menos de 1 mm). Los pasos seguidos en que la unidad avanza en recta van
//! juntos, en una sola envolvente (`straight_runs`). La unión la hace
//! `i_overlay` y es exacta aunque la huella se superponga consigo misma.
//!
//! Las envolventes izquierda y derecha son más rápidas y sirven para la vista
//! previa. Son aproximadas cuando la huella se superpone consigo misma (el
//! semirremolque casi girando sobre su eje, o vueltas muy cerradas): pueden
//! quedar más estrechas aunque `folded` no lo marque. Se miden respecto de la línea de referencia: el recorrido
//! del eje trasero de la última unidad, prolongado en recta antes del inicio y
//! después del final. Con ejes fijos es el recorrido que va más por dentro en
//! las curvas, así que todo punto del vehículo le queda del lado de afuera o,
//! por dentro, a no más de media anchura: la proyección no se pliega aunque una
//! unidad arrastrada pase por el centro de la curva que traza el eje delantero.
//! Unos ejes dirigidos pueden ir más por fuera y quebrar su recorrido al
//! retomar la marcha: ver `Reference::locate`. Cada
//! punto del contorno se proyecta sobre esa línea: estación (metros a lo largo
//! de ella) y desplazamiento lateral, > 0 a la izquierda del sentido de
//! marcha. La envolvente izquierda es, en cada estación, el punto más a la
//! izquierda que la alcanza; la derecha, el más a la derecha. Izquierda y
//! derecha, y no exterior e interior, porque en una S el lado de afuera de la
//! curva cambia.
//!
//! Se siguen solo los puntos del contorno que pueden formar el borde de la
//! huella (ver `foot_along`), más el contorno entero donde hace falta
//! (ver `envelopes`). Para no dejar huecos entre las posiciones muestreadas,
//! cada punto seguido se une en recta con su posición en el `Frame` siguiente
//! (su traza), y cada contorno entero, punto con punto vecino.
//! Las estaciones se reparten en casillas de `BIN`. En cada límite de casilla
//! se toma el punto extremo de esas uniones; dentro de cada casilla, el casco
//! hacia afuera de los puntos que caen en ella y de los dos extremos de sus
//! límites. Así la envolvente pasa afuera de todo punto y de toda unión, y
//! solo une puntos del contorno o de esas uniones, nunca los promedia: la
//! huella no se estrecha. Al inicio y al final, cada envolvente termina en el
//! contorno del primer o del último `Frame`, que cierra la huella.
//!
//! Con marcha atrás, cada tramo seguido en un mismo sentido de marcha tiene
//! sus propias envolventes y su propia línea de referencia (la cúspide entra
//! en los dos): una línea que vuelve sobre sí misma no sirve para proyectar.
//! La huella exacta `body` une todos los pasos, en los dos sentidos.
//!
//! Si un punto cae donde la proyección se pliega (más allá del centro de
//! curvatura de la línea de referencia, lo que solo pasa con la última unidad
//! casi girando sobre su eje), no se puede ubicar entre dos envolventes: no
//! entra en ellas y su tramo de `s` queda en `Sweep::folded`, para avisarlo.
//!
//! La lanza telescópica de un camión maderero, que puede asomar entre dos
//! carrocerías, entra solo en el contorno exacto.

use std::sync::Arc;

use i_overlay::core::fill_rule::FillRule;
use i_overlay::float::simplify::SimplifyShape;

use crate::kinematics::{rear_axle_steer, wrap, Frame, Pole, UnitPose};
use crate::plan_view::{tyre_diameters, POLE_HALF};
use crate::side_view::{front_group, rear_group};
use crate::vehicle::{Axle, BodyPart, RearSteering, Unit, Vehicle};

/// Separación máxima entre los puntos de un contorno entero, en metros.
const EDGE_STEP: f64 = 0.1;
/// Desde este largo, en metros, la unión de un punto seguido con el del `Frame`
/// siguiente se parte en tramos de `EDGE_STEP` (`join`): el avance de un paso
/// queda muy por debajo.
const LONG_UNION: f64 = 0.5;
/// Ancho de las casillas de estación de las envolventes, en metros.
const BIN: f64 = 0.05;
/// Separación mínima entre los vértices de la línea de referencia, en metros.
const REF_SPACING: f64 = 0.02;
/// Holgura en `s` al elegir los `Frame` que se dibujan, en metros.
const S_EPS: f64 = 1e-6;
/// Giros de rumbo menores que esto (rad) entre dos `Frame` cuentan como nulos: en
/// un paso de 5 cm, los de una curva de 5.000 km de radio. En las coordenadas de
/// un plano georreferenciado, el redondeo ya da unos 2e-10 rad por paso: contado
/// como giro, cambiaba de lado a cada paso, y un recto tardaba segundos.
const NO_TURN: f64 = 1e-8;
/// Distancia del polo de un paso sin giro, en metros: casi en el infinito, y no
/// tan lejos que el redondeo de la dirección del paso, en esas coordenadas,
/// corra el pie (`foot_along`) metros por el costado.
const FAR: f64 = 1e6;
/// Holgura (rad) sobre el tope de la articulación de una dirección delantera
/// con articulación, que el giro mínimo alcanza con su redondeo.
const ARTICULATION_SLACK: f64 = 1e-9;
/// Holgura de la fracción `t` de un tramo de la línea de referencia.
const T_EPS: f64 = 1e-9;
/// Un punto cuyo desplazamiento lateral pasa de esta fracción del radio de
/// curvatura de la línea de referencia, de su lado, cuenta como plegado.
const FOLD_MARGIN: f64 = 0.05;
/// Cuánto (m) se puede apartar de una recta el movimiento de una unidad para
/// que lo que barre en ella se una de una sola vez (`straight_runs`).
const STRAIGHT: f64 = 1e-5;
/// Paso angular máximo (rad) con que se sigue un neumático que gira en su
/// lugar (`Frame::pivot`): 2°.
const TYRE_TURN_STEP: f64 = std::f64::consts::PI / 90.0;

/// Un neumático en planta: un rectángulo de su diámetro
/// (`plan_view::tyre_diameters`) por su ancho.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tyre {
    /// Su centro, en m por delante del eje trasero de su unidad y a la
    /// izquierda.
    pub ahead: f64,
    pub left: f64,
    /// Su largo (el diámetro) y su ancho, en m.
    pub length: f64,
    pub width: f64,
}

impl Tyre {
    /// Sus esquinas en los ejes de su unidad, girado `angle` alrededor de su
    /// centro y agrandado `grow` veces desde él.
    pub(crate) fn corners(&self, angle: f64, grow: f64) -> [(f64, f64); 4] {
        let (half_length, half_width) = (grow * self.length / 2.0, grow * self.width / 2.0);
        let (s, c) = angle.sin_cos();
        [
            (half_length, half_width),
            (half_length, -half_width),
            (-half_length, -half_width),
            (-half_length, half_width),
        ]
        .map(|(u, v)| (self.ahead + u * c - v * s, self.left + u * s + v * c))
    }

    /// Sus esquinas, con la unidad en `pose`, en los ángulos por los que pasa al
    /// girar en su lugar de `from` a `to`: a no más de `TYRE_TURN_STEP` uno del
    /// otro, del primero al último. Cada rectángulo va agrandado desde su centro
    /// en 1 / cos(paso / 2): así la cuerda entre dos posiciones seguidas de una
    /// esquina pasa por fuera de su arco, y la envolvente convexa de dos
    /// rectángulos seguidos cubre todo lo que el neumático barre entre ellos
    /// (del lado seguro).
    pub(crate) fn turning(&self, pose: &UnitPose, from: f64, to: f64) -> Vec<[(f64, f64); 4]> {
        let n = ((to - from).abs() / TYRE_TURN_STEP).ceil().max(1.0) as usize;
        let step = (to - from) / n as f64;
        let grow = 1.0 / (step / 2.0).cos();
        (0..=n)
            .map(|i| {
                self.corners(from + step * i as f64, grow)
                    .map(|(ahead, left)| pose.world_point(ahead, left))
            })
            .collect()
    }
}

/// Un neumático de la primera unidad que gira con el volante.
#[derive(Debug, Clone, Copy)]
struct SteeredTyre {
    tyre: Tyre,
    /// Su distancia (m) por delante de la recta del centro de giro.
    lever: f64,
}

/// Los neumáticos que giran cuando el vehículo gira el volante detenido
/// (`Frame::pivot`): con dirección delantera, también en contrafase, los del
/// eje direccional, en cada eje de su grupo (`front_group`), y en contrafase
/// también los del eje trasero (`rear_group`); con dirección solo trasera,
/// los del eje trasero. Por deslizamiento ninguno, porque sus ruedas no
/// giran, ni con articulación del bastidor, que no gira detenida. Cada uno
/// gira alrededor de su centro.
struct Steered {
    tyres: Vec<SteeredTyre>,
    /// La distancia de la recta del centro de giro al eje cuyo centro da el
    /// radio de la dirección de la bicicleta, R = base / tan δ: la batalla
    /// virtual con dirección delantera (el centro de giro va sobre la recta
    /// del eje virtual) y la batalla con dirección solo trasera (sobre la del
    /// eje delantero).
    base: f64,
}

impl Steered {
    fn of(vehicle: &Vehicle) -> Self {
        let none = Steered {
            tyres: Vec::new(),
            base: 1.0,
        };
        if vehicle.is_skid_steer() || !vehicle.steers_in_place() {
            return none;
        }
        let Some(unit) = vehicle.units.first() else {
            return none;
        };
        let (front_length, rear_length) = tyre_diameters(vehicle, 0);
        let wheelbase = vehicle.wheelbase();
        let rear_only = vehicle.is_rear_only();
        // La recta del centro de giro, en m por delante del eje trasero.
        let (line, base) = if rear_only {
            (wheelbase, wheelbase)
        } else {
            let l = vehicle.steering_wheelbase();
            (wheelbase - l, l)
        };
        let mut tyres = Vec::new();
        let mut add = |axle: &Axle, ahead: f64, length: f64| {
            let sides: &[f64] = if axle.track == 0.0 {
                &[0.0]
            } else {
                &[1.0, -1.0]
            };
            for side in sides {
                tyres.push(SteeredTyre {
                    tyre: Tyre {
                        ahead,
                        left: side * axle.track / 2.0,
                        length,
                        width: axle.tyre_width,
                    },
                    lever: ahead - line,
                });
            }
        };
        if !rear_only {
            if let Some(axle) = &unit.steer_axle {
                for offset in front_group(&vehicle.id, 0) {
                    let ahead = unit.rear_axle.position - (axle.position + offset);
                    add(axle, ahead, front_length);
                }
            }
        }
        if rear_only || vehicle.rear_steer_ratio() != 0.0 {
            for offset in rear_group(&vehicle.id, 0) {
                add(&unit.rear_axle, -offset, rear_length);
            }
        }
        Steered { tyres, base }
    }

    /// Las esquinas de `tyre`, con la unidad en `pose`, en los ángulos por los
    /// que pasa al girar en su lugar de la dirección `from` a la `to`
    /// (`Tyre::turning`).
    fn turn(
        &self,
        tyre: &SteeredTyre,
        pose: &UnitPose,
        from: f64,
        to: f64,
    ) -> Vec<[(f64, f64); 4]> {
        let angle = |steer| ackermann(tyre.lever, self.base, tyre.tyre.left, steer);
        tyre.tyre.turning(pose, angle(from), angle(to))
    }
}

/// El ángulo de un neumático con la dirección de la bicicleta `steer`: su plano
/// es perpendicular a la recta que lo une con el centro de giro (Ackermann), a
/// R = `base` / tan δ de la recta de los ejes. `lever` es su distancia por
/// delante de la recta del centro de giro y `left`, a la izquierda del eje de la
/// carrocería.
pub(crate) fn ackermann(lever: f64, base: f64, left: f64, steer: f64) -> f64 {
    let t = steer.tan();
    (lever * t).atan2(base - left * t)
}

/// Una polilínea abierta, en metros.
pub type Polyline = Vec<(f64, f64)>;

/// Huella de un recorrido. Coordenadas del dibujo, en metros.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sweep {
    /// Contorno exacto de la huella de la carrocería (ver el comentario del
    /// módulo): anillos cerrados (el último vértice se une con el primero, sin
    /// repetirlo); cada exterior, antihorario, va seguido de sus huecos,
    /// horarios. Es lo que se dibuja. Vacío en `preview`.
    pub body: Vec<Vec<(f64, f64)>>,
    /// Envolvente de la carrocería a la izquierda del sentido de marcha,
    /// polilínea del inicio al final, para la vista previa (aproximada cuando
    /// la huella se superpone consigo misma; ver el comentario del módulo).
    pub body_left: Vec<(f64, f64)>,
    /// Envolvente de la carrocería a la derecha del sentido de marcha.
    pub body_right: Vec<(f64, f64)>,
    /// Con cúspides (marcha atrás), las envolventes izquierda y derecha de
    /// cada tramo en un mismo sentido después del primero, en orden; las del
    /// primero son `body_left` y `body_right`. También empieza otro tramo en
    /// cada giro detenido de un vehículo cuya línea de referencia quiebra ahí
    /// (`kinks_when_stopped`). Vacío sin cúspides ni esos giros.
    pub later_sides: Vec<(Polyline, Polyline)>,
    /// Una traza por rueda, un punto por `Frame`: por unidad (de adelante
    /// hacia atrás; una carga sobre soportes no lleva ruedas), por eje (el
    /// direccional antes que el trasero), primero la izquierda y luego la
    /// derecha. Sigue el centro del flanco exterior del
    /// neumático. Con dirección trasera activa o en un eje que guía una
    /// lanza, el semiancho del neumático se mide en la normal a la rueda
    /// girada. Con articulación central y la
    /// unión declarada, son las ruedas de los dos bastidores reales
    /// (`Frame::halves`), fijas en ellos.
    pub wheels: Vec<Vec<(f64, f64)>>,
    /// Contornos para dibujar (polígonos cerrados, ver `unit_outline`): uno
    /// por unidad, de adelante hacia atrás, en el primer `Frame`, cada
    /// `frame_every` metros de `s` y en el último.
    pub frames: Vec<Vec<(f64, f64)>>,
    /// Tramos `(s inicial, s final)` en que alguna articulación pasa de
    /// `max_articulation`; del primer al último `Frame` que la pasan.
    pub over_articulation: Vec<(f64, f64)>,
    /// Tramos `(s inicial, s final)` en que algún punto del contorno no se
    /// pudo ubicar entre las envolventes (ver el comentario del módulo): ahí
    /// las envolventes pueden quedar más estrechas que la huella real y hay
    /// que avisarlo. Vacío mientras la última unidad no gire casi sobre su eje
    /// ni el vehículo se cruce.
    pub folded: Vec<(f64, f64)>,
}

/// Calcula la huella de `frames` (de `simulate`) para `vehicle`, con su
/// contorno exacto `body`.
///
/// Un vehículo que no pasa `Vehicle::validate`, o un `Frame` al que le falta
/// una unidad, no da huella (y en depuración falla una aserción): nunca se
/// dibuja una huella a medias.
pub fn sweep(vehicle: &Vehicle, frames: &[Frame], frame_every: f64) -> Sweep {
    let mut sweep = preview(vehicle, frames, frame_every);
    if !frames.is_empty() && !sweep.body_left.is_empty() {
        sweep.body = match halves(vehicle, frames) {
            Some((stand_in, frames)) => body(&stand_in, &frames),
            None => body(vehicle, frames),
        };
    }
    sweep
}

/// Una máquina de articulación central con la unión declarada se dibuja con
/// sus dos bastidores reales (`Frame::halves`): como un vehículo de dos
/// unidades sin dirección propia, la delantera del frente a la unión con el
/// eje delantero y la trasera de la unión a la cola con el eje trasero, cada
/// una con todo el ancho. Entre ambas, la huella cubre la unión como el
/// fuelle de un articulado. Con dirección delantera y articulación, la unión
/// tiene su tope, como el enganche de un remolque: las posturas que lo pasan
/// van en `Sweep::over_articulation`. Una planta de rectángulos se reparte
/// entre los dos en la unión. Un chaflán es de las esquinas de la máquina, no
/// de la unión: cada bastidor se alarga ahí lo que mide, y las esquinas que
/// corta quedan dentro del otro. `None` en los demás vehículos.
pub(crate) fn halves(vehicle: &Vehicle, frames: &[Frame]) -> Option<(Vehicle, Vec<Frame>)> {
    let (front_arm, rear_arm) = vehicle.declared_joint()?;
    if !frames.iter().all(|f| f.halves.len() == 2) {
        return None;
    }
    let unit = &vehicle.units[0];
    let front_axle = unit.steer_axle.clone()?;
    let half = |length: f64, axle: Axle, hitch, towed, body| Unit {
        length,
        height: None,
        front_overhang: 0.0,
        rear_overhang: 0.0,
        steer_axle: None,
        rear_axle: axle,
        rear_steering: None,
        hitch_from_rear_axle: hitch,
        towed_from_hitch: towed,
        body,
        ..unit.clone()
    };
    let joint = unit.front_overhang + front_arm;
    let chamfer = unit.corner_chamfer.min(unit.width / 2.0);
    let front = half(
        joint + chamfer,
        Axle {
            position: unit.front_overhang,
            ..front_axle
        },
        Some(front_arm),
        None,
        clipped(&unit.body, 0.0, joint, joint),
    );
    let rear_length = rear_arm + unit.rear_overhang;
    let rear = half(
        chamfer + rear_length,
        Axle {
            position: chamfer + rear_arm,
            ..unit.rear_axle.clone()
        },
        None,
        Some(rear_arm),
        clipped(&unit.body, joint, unit.length, rear_length),
    );
    // En el giro mínimo el bastidor queda justo en su tope, hasta 1e-14 rad
    // más por el redondeo: la holgura no lo marca.
    let stand_in = Vehicle {
        units: vec![front, rear],
        max_articulation: vehicle
            .frame_steer()
            .map(|frame| frame.max_articulation + ARTICULATION_SLACK),
        ..vehicle.clone()
    };
    let frames = frames
        .iter()
        .map(|f| Frame {
            units: f.halves.clone(),
            steer: 0.0,
            arrives: 0.0,
            articulation: vec![wrap(f.halves[0].heading - f.halves[1].heading)],
            halves: Vec::new(),
            ..f.clone()
        })
        .collect();
    Some((stand_in, frames))
}

/// Los rectángulos de `body` entre `from` y `to` metros detrás del frente de
/// su unidad, medidos desde `from`, para una pieza de `length` metros: el que
/// pasa por un corte empieza en el frente de la pieza o termina en su cola.
fn clipped(body: &[BodyPart], from: f64, to: f64, length: f64) -> Vec<BodyPart> {
    body.iter()
        .filter(|part| part.to > from && part.from < to)
        .map(|part| BodyPart {
            from: if part.from <= from {
                0.0
            } else {
                part.from - from
            },
            to: if part.to >= to {
                length
            } else {
                part.to - from
            },
            width: part.width,
        })
        .collect()
}

/// Como `sweep`, sin el contorno exacto (`body` queda vacío): para la vista
/// previa, que se recalcula con cada movimiento del cursor.
pub fn preview(vehicle: &Vehicle, frames: &[Frame], frame_every: f64) -> Sweep {
    let valid = vehicle.validate();
    debug_assert!(valid.is_ok(), "sweep: vehículo no válido: {valid:?}");
    let complete = frames.iter().all(|f| f.units.len() == vehicle.units.len());
    debug_assert!(complete, "sweep: un Frame no trae todas las unidades");
    if valid.is_err() || !complete || frames.is_empty() {
        return Sweep::default();
    }
    if let Some((stand_in, frames)) = halves(vehicle, frames) {
        return parts(&stand_in, &frames, frame_every);
    }
    parts(vehicle, frames, frame_every)
}

/// Huella de un recorrido partido en una postura: `before` es la del vehículo
/// completo hasta el corte y `after` la de sus primeras unidades desde el
/// corte, con sus `s` ya desplazadas al recorrido entero; las dos, del mismo
/// tipo (`sweep` o `preview`). El contorno es la
/// unión de los dos (vacío si los dos lo están, como en `preview`). Las
/// envolventes `body_left` y `body_right` son las de `before`; las de `after`
/// pasan a `later_sides`, como un tramo más. De cada rueda, la traza de
/// `before` sigue con la de `after`; las de los remolques, que no siguen,
/// quedan solo con la de `before`. Una huella vacía deja la otra tal cual.
pub fn joined(before: &Sweep, after: &Sweep) -> Sweep {
    if *before == Sweep::default() {
        return after.clone();
    }
    if *after == Sweep::default() {
        return before.clone();
    }
    // Las trazas de `after` son las de las primeras unidades de `before`: una
    // de más se perdería.
    debug_assert!(after.wheels.len() <= before.wheels.len());
    let rings: Vec<Vec<[f64; 2]>> = before
        .body
        .iter()
        .chain(&after.body)
        .map(|ring| ring.iter().map(|&(x, y)| [x, y]).collect())
        .collect();
    let body = if rings.is_empty() {
        Vec::new()
    } else {
        union(&rings)
            .into_iter()
            .map(|ring| ring.into_iter().map(|[x, y]| (x, y)).collect())
            .collect()
    };
    let mut later_sides = before.later_sides.clone();
    if !after.body_left.is_empty() {
        later_sides.push((after.body_left.clone(), after.body_right.clone()));
    }
    later_sides.extend(after.later_sides.iter().cloned());
    let wheels = before
        .wheels
        .iter()
        .enumerate()
        .map(|(i, trace)| {
            let mut trace = trace.clone();
            if let Some(next) = after.wheels.get(i) {
                trace.extend_from_slice(next);
            }
            trace
        })
        .collect();
    Sweep {
        body,
        body_left: before.body_left.clone(),
        body_right: before.body_right.clone(),
        later_sides,
        wheels,
        frames: [before.frames.clone(), after.frames.clone()].concat(),
        over_articulation: [
            before.over_articulation.clone(),
            after.over_articulation.clone(),
        ]
        .concat(),
        folded: [before.folded.clone(), after.folded.clone()].concat(),
    }
}

/// `preview` de un vehículo ya validado.
fn parts(vehicle: &Vehicle, frames: &[Frame], frame_every: f64) -> Sweep {
    let mut runs = reference_runs(vehicle, frames)
        .into_iter()
        .map(|(a, b)| envelopes(vehicle, &frames[a..=b], frames[b].reverse));
    let first = runs.next().expect("al menos un tramo");
    let mut folded = first.folded;
    let mut later_sides = Vec::new();
    for run in runs {
        folded.extend(run.folded);
        later_sides.push((run.left, run.right));
    }
    Sweep {
        body: Vec::new(),
        body_left: first.left,
        body_right: first.right,
        later_sides,
        wheels: wheels(vehicle, frames),
        frames: outlines(vehicle, frames, frame_every),
        over_articulation: over_articulation(vehicle, frames),
        folded,
    }
}

/// Índices (primero, último) de los `Frame` de cada tramo con su propia
/// línea de referencia: uno por sentido de marcha (dos tramos seguidos
/// comparten la cúspide, que es el último `Frame` del primero) y, si el
/// recorrido de la línea de referencia quiebra al girar detenido
/// (`kinks_when_stopped`), también uno entre dos giros detenidos, que
/// comparten el `Frame` del giro. Siempre hay al menos uno.
fn reference_runs(vehicle: &Vehicle, frames: &[Frame]) -> Vec<(usize, usize)> {
    let last = frames.len() - 1;
    let mut ends: Vec<usize> = (1..frames.len())
        .filter(|&k| frames[k].reverse != frames[k - 1].reverse)
        .map(|k| k - 1)
        .collect();
    if kinks_when_stopped(vehicle) {
        ends.extend((1..last).filter(|&k| frames[k].pivot.is_some()));
        ends.sort_unstable();
        ends.dedup();
    }
    let mut out = Vec::with_capacity(ends.len() + 1);
    let mut from = 0;
    for end in ends {
        out.push((from, end));
        from = end;
    }
    out.push((from, last));
    out
}

/// Si el recorrido de la línea de referencia (el eje trasero de la última
/// unidad) quiebra cuando el vehículo gira el volante detenido en un clic
/// Libre: en un vehículo de una unidad cuyo eje trasero no avanza según la
/// carrocería, porque también gira (contrafase) o deriva (por deslizamiento,
/// articulación central). Con dirección delantera el eje trasero va tangente
/// a la carrocería, que no salta, y un remolque sigue al enganche, que
/// tampoco. Con dirección solo trasera el eje trasero quiebra también donde
/// la curvatura cambia, en todo modo, como siempre: ahí no se corta, para no
/// partir las envolventes de un arrastre en cada arco.
fn kinks_when_stopped(vehicle: &Vehicle) -> bool {
    vehicle.units.len() == 1
        && !vehicle.is_rear_only()
        && (vehicle.wheelbase() - vehicle.steering_wheelbase()).abs() > 1e-12
}

/// Contorno exacto de la huella: la unión, sobre cada pieza del vehículo
/// (`Pieces`) y cada uno de sus pasos, de la envolvente convexa de sus dos
/// posturas.
fn body(vehicle: &Vehicle, frames: &[Frame]) -> Vec<Vec<(f64, f64)>> {
    let pieces = Pieces::of(vehicle, frames);
    let mut points = Vec::new();
    let mut hulls = Vec::new();
    for piece in &pieces.all {
        hulls.extend(
            (0..piece.steps.len()).map(|step| piece.hull(&pieces.poses, step, &mut points)),
        );
    }
    union_of(&hulls, &mut || {})
}

/// La unión de unas envolventes convexas, en el orden del recorrido.
///
/// Unir todo de una vez es casi cuadrático: cada envolvente se superpone con
/// cientos de vecinas. Se une por tandas de pasos seguidos y luego de a pares,
/// como un árbol: cada unión solo ve lo que queda del borde. Llama a `rest` antes
/// de cada una: con cientos de miles tarda segundos.
pub(crate) fn union_of(hulls: &[Vec<[f64; 2]>], rest: &mut dyn FnMut()) -> Vec<Vec<(f64, f64)>> {
    let mut join = |rings: &[Vec<[f64; 2]>]| {
        rest();
        union(rings)
    };
    let mut level: Vec<Rings> = hulls.chunks(UNION_BATCH).map(&mut join).collect();
    while level.len() > 1 {
        level = level.chunks(2).map(|pair| join(&pair.concat())).collect();
    }
    level
        .pop()
        .unwrap_or_default()
        .into_iter()
        .map(|ring| ring.into_iter().map(|[x, y]| (x, y)).collect())
        .collect()
}

/// Las piezas convexas de un vehículo en un recorrido: lo que barren es la
/// huella que se dibuja (`body`), y contra ellas se miden los choques
/// (`clearance`), para que lo que se mide sea lo que se ve.
pub(crate) struct Pieces {
    pub poses: Poses,
    pub all: Vec<Piece>,
    /// Por unidad, los pasos con que se barren sus piezas (`straight_runs`).
    pub steps: Vec<Steps>,
}

/// Los pasos de una pieza, en orden de recorrido: de qué `Frame` a cuál.
pub(crate) type Steps = Arc<[(u32, u32)]>;

/// Una pieza convexa y sus pasos.
pub(crate) struct Piece {
    shape: Shape,
    pub steps: Steps,
}

/// De dónde salen los vértices de una pieza en una postura.
enum Shape {
    /// Fijos en una unidad, o los de una en la que tira y los de otra en la que
    /// sigue: la unidad de cada uno y su lugar en ella.
    Fixed(Vec<(usize, (f64, f64))>),
    /// Las esquinas de una lanza telescópica.
    Pole(Pole),
    /// Los de cada paso, ya ubicados.
    Placed(Vec<Vec<(f64, f64)>>),
}

impl Pieces {
    /// - Cada pieza convexa de cada unidad (`parts_local`).
    /// - En cada articulación, las esquinas traseras de una unidad con las
    ///   delanteras de la que arrastra. Cubren el espacio entre dos carrocerías
    ///   que una pieza real une (el fuelle de un bus articulado): ninguna
    ///   carrocería pasa sobre ese espacio al comienzo de un recorrido más corto
    ///   que él, así que sin ellas la huella lo dejaría fuera. Solo pueden
    ///   ensanchar la huella.
    /// - Cada lanza telescópica, de su enganche al eje que guía: en una curva
    ///   asoma entre la unidad que tira y el remolque.
    /// - Donde el vehículo gira el volante detenido, cada neumático que gira, que
    ///   barre en su lugar lo que no barre la carrocería.
    ///
    /// Los pasos seguidos en que las unidades avanzan en recta van en una sola
    /// envolvente (`straight_runs`). En una recta inclinada, las de cada paso
    /// tienen los lados casi en línea, y no exactos por el redondeo: unirlas una
    /// por una deja miles de vértices y tarda segundos por kilómetro.
    pub(crate) fn of(vehicle: &Vehicle, frames: &[Frame]) -> Self {
        let local: Vec<Vec<(f64, f64)>> = vehicle.units.iter().map(outline_local).collect();
        let runs = |units: &[(usize, f64)]| -> Steps {
            let runs = straight_runs(frames, units).into_iter();
            runs.map(|(from, to)| (from as u32, to as u32)).collect()
        };
        let mut all = Vec::new();
        let mut steps = Vec::with_capacity(local.len());
        for (i, unit) in vehicle.units.iter().enumerate() {
            let own = runs(&[(i, reach(&local[i]))]);
            all.extend(parts_local(unit).into_iter().map(|part| Piece {
                shape: Shape::Fixed(part.into_iter().map(|q| (i, q)).collect()),
                steps: own.clone(),
            }));
            steps.push(own);
        }
        for (i, pair) in vehicle.units.windows(2).enumerate() {
            let (lead, towed) = (&pair[0], &pair[1]);
            // El remolque de una carga va debajo de ella: no las une nada más
            // que su lanza, abajo.
            if lead.is_load() {
                continue;
            }
            // Los vértices de la cola de una y del frente de la otra, chaflanes
            // incluidos.
            let rear = lead.rear_axle.position - lead.length + lead.corner_chamfer + 1e-9;
            let front = towed.rear_axle.position - towed.corner_chamfer - 1e-9;
            let tail = local[i].iter().filter(|q| q.0 <= rear).map(|&q| (i, q));
            let nose = local[i + 1].iter().filter(|q| q.0 >= front);
            all.push(Piece {
                shape: Shape::Fixed(tail.chain(nose.map(|&q| (i + 1, q))).collect()),
                steps: runs(&[(i, reach(&local[i])), (i + 1, reach(&local[i + 1]))]),
            });
        }
        let units: Vec<(usize, f64)> = local.iter().map(|o| reach(o)).enumerate().collect();
        all.extend(Pole::all(vehicle).into_iter().map(|pole| Piece {
            shape: Shape::Pole(pole),
            steps: runs(&units),
        }));
        let steered = &Steered::of(vehicle);
        let stops = frames.iter().enumerate();
        let turns = stops.filter_map(|(k, f)| Some((k, &f.units[0], f.pivot?)));
        all.extend(Piece::turning(turns.flat_map(|(k, pose, (from, to))| {
            let tyres = steered.tyres.iter();
            tyres.map(move |tyre| (k, steered.turn(tyre, pose, from, to)))
        })));
        Pieces {
            poses: Poses::new(frames),
            all,
            steps,
        }
    }
}

impl Piece {
    /// Lo que barren en su lugar los neumáticos que giran con el vehículo
    /// detenido, en orden de recorrido: por giro, en qué `Frame` y las esquinas
    /// del neumático en cada ángulo por el que pasa (`Steered::turn`). `None` si
    /// no gira ninguno.
    pub(crate) fn turning(
        turns: impl Iterator<Item = (usize, Vec<[(f64, f64); 4]>)>,
    ) -> Option<Piece> {
        let (mut placed, mut steps) = (Vec::new(), Vec::new());
        for (k, corners) in turns {
            for pair in corners.windows(2) {
                placed.push([pair[0], pair[1]].concat());
                steps.push((k as u32, k as u32));
            }
        }
        (!placed.is_empty()).then(|| Piece {
            shape: Shape::Placed(placed),
            steps: steps.into(),
        })
    }

    /// La unidad que la lleva; de las que unen dos, la que tira.
    pub(crate) fn unit(&self) -> usize {
        match &self.shape {
            Shape::Fixed(ends) => ends.first().map_or(0, |end| end.0),
            Shape::Pole(pole) => pole.anchors()[0].0,
            Shape::Placed(_) => 0,
        }
    }

    /// Si se mueve con el vehículo; no, lo que barre un neumático detenido.
    pub(crate) fn rolls(&self) -> bool {
        !matches!(self.shape, Shape::Placed(_))
    }

    /// Suma a `out` sus vértices en el `Frame` `k`, uno de los del paso `step`.
    pub(crate) fn at(&self, poses: &Poses, step: usize, k: usize, out: &mut Vec<(f64, f64)>) {
        match &self.shape {
            Shape::Fixed(ends) => out.extend(ends.iter().map(|&(unit, q)| poses.place(k, unit, q))),
            Shape::Pole(pole) => {
                let ends = pole.anchors().map(|(unit, q)| poses.place(k, unit, q));
                out.extend(Pole::bar(ends, POLE_HALF, [0.0, 1.0]));
            }
            Shape::Placed(placed) => out.extend_from_slice(&placed[step]),
        }
    }

    /// Deja en `out` los vértices de sus dos posturas en el paso `step`.
    pub(crate) fn points(&self, poses: &Poses, step: usize, out: &mut Vec<(f64, f64)>) {
        out.clear();
        let (from, to) = self.steps[step];
        self.at(poses, step, from as usize, out);
        if self.rolls() {
            self.at(poses, step, to as usize, out);
        }
    }

    /// Lo que barre en el paso `step`: la envolvente convexa de sus dos posturas,
    /// antihoraria.
    fn hull(&self, poses: &Poses, step: usize, points: &mut Vec<(f64, f64)>) -> Vec<[f64; 2]> {
        self.points(poses, step, points);
        convex_hull(points)
    }
}

/// Las posturas de las unidades en cada `Frame`, con el seno y el coseno de su
/// rumbo: ubicar un punto en una no los calcula de nuevo.
pub(crate) struct Poses {
    /// Cuántas unidades lleva cada `Frame`.
    units: usize,
    /// El eje (x, y), el seno y el coseno de cada una.
    all: Vec<[f64; 4]>,
}

impl Poses {
    pub(crate) fn new(frames: &[Frame]) -> Self {
        let units = frames.iter().flat_map(|f| &f.units);
        Poses {
            units: frames.first().map_or(0, |f| f.units.len()),
            all: units
                .map(|pose| {
                    let (sin, cos) = pose.heading.sin_cos();
                    [pose.axle.0, pose.axle.1, sin, cos]
                })
                .collect(),
        }
    }

    /// El eje (x, y), el seno y el coseno del rumbo de la unidad `unit` en el
    /// `Frame` `k`.
    pub(crate) fn of(&self, k: usize, unit: usize) -> [f64; 4] {
        self.all[k * self.units + unit]
    }

    /// Un punto de la unidad `unit` (`ahead` por delante de su eje trasero,
    /// `left` a la izquierda) en el `Frame` `k`, en coordenadas del dibujo.
    pub(crate) fn place(&self, k: usize, unit: usize, (ahead, left): (f64, f64)) -> (f64, f64) {
        let [x, y, sin, cos] = self.of(k, unit);
        (x + ahead * cos - left * sin, y + ahead * sin + left * cos)
    }
}

/// La distancia (m) del eje trasero de una unidad al punto más lejano de su
/// contorno `outline`.
fn reach(outline: &[(f64, f64)]) -> f64 {
    outline.iter().map(|p| p.0.hypot(p.1)).fold(0.0, f64::max)
}

/// Los `Frame` de `frames`, por tramos (el primero y el último de cada uno, que
/// es también el primero del siguiente), en los que cada unidad de `units` (su
/// índice y su alcance, `reach`) avanza en recta y en un mismo sentido: ningún
/// punto de ella se aparta más de `STRAIGHT` de la recta entre sus posiciones al
/// comienzo y al final. Lo que barre ahí es, con esa holgura, la envolvente
/// convexa de esas dos posturas. Un paso en curva es un tramo; con un solo
/// `Frame`, él mismo.
fn straight_runs(frames: &[Frame], units: &[(usize, f64)]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    while from + 1 < frames.len() {
        let mut open = vec![None; units.len()];
        let mut to = from + 1;
        if advances(frames, from, to, units, &mut open) {
            while to + 1 < frames.len() && advances(frames, from, to + 1, units, &mut open) {
                to += 1;
            }
        }
        out.push((from, to));
        from = to;
    }
    if frames.len() == 1 {
        out.push((0, 0));
    }
    out
}

/// Por dónde puede seguir avanzando en recta una unidad.
#[derive(Clone, Copy)]
struct Cone {
    /// El rumbo de su primer paso, y cuánto (rad) hacia cada lado de él.
    toward: f64,
    low: f64,
    high: f64,
    /// A cuánto (m) del comienzo va.
    far: f64,
}

/// Si el tramo de `straight_runs` que parte en `from` puede llegar hasta `to`,
/// con las direcciones `open` que dejan los `Frame` de en medio (`None` antes del
/// primero), que reduce.
fn advances(
    frames: &[Frame],
    from: usize,
    to: usize,
    units: &[(usize, f64)],
    open: &mut [Option<Cone>],
) -> bool {
    // Un punto se aparta lo que se aparta el eje, más lo que gira hasta ahí la
    // unidad y lo que gira hasta el final: un tercio de `STRAIGHT` cada cosa.
    let each = STRAIGHT / 3.0;
    units.iter().zip(open).all(|(&(i, reach), open)| {
        let (a, b) = (&frames[from].units[i], &frames[to].units[i]);
        if wrap(b.heading - a.heading).abs() * reach > each {
            return false;
        }
        let (x, y) = (b.axle.0 - a.axle.0, b.axle.1 - a.axle.1);
        let far = x.hypot(y);
        if far <= each {
            // Sin moverse sigue; si ya se había alejado, volvió desde una
            // cúspide, y su postura en ella no puede quedar fuera.
            return open.is_none();
        }
        let (toward, slack) = (y.atan2(x), each / far);
        let Some(cone) = open else {
            *open = Some(Cone {
                toward,
                low: -slack,
                high: slack,
                far,
            });
            return true;
        };
        let off = wrap(toward - cone.toward);
        // De vuelta por la misma recta (una cúspide) empieza otro tramo.
        let goes_on = far >= cone.far && (cone.low..=cone.high).contains(&off);
        *cone = Cone {
            toward: cone.toward,
            low: cone.low.max(off - slack),
            high: cone.high.min(off + slack),
            far,
        };
        goes_on
    })
}

/// Anillos para `i_overlay`: exteriores antihorarios y huecos horarios.
type Rings = Vec<Vec<[f64; 2]>>;

/// Envolventes de pasos seguidos que se unen juntas en la primera tanda.
const UNION_BATCH: usize = 4;

/// Unión de `rings` (exteriores antihorarios, huecos horarios): con la regla
/// de relleno no nula, un punto queda dentro si lo cubre algún exterior sin
/// que un hueco del mismo anillo lo descuente.
fn union(rings: &[Vec<[f64; 2]>]) -> Rings {
    rings
        .simplify_shape(FillRule::NonZero)
        .into_iter()
        .flatten()
        .collect()
}

/// Envolvente convexa de `points`, antihoraria, por cadena monótona
/// (ordena `points`).
pub(crate) fn convex_hull(points: &mut [(f64, f64)]) -> Vec<[f64; 2]> {
    let mut hull = Vec::with_capacity(points.len() + 1);
    convex_hull_into(points, &mut hull);
    hull
}

/// `convex_hull`, en `hull`.
pub(crate) fn convex_hull_into(points: &mut [(f64, f64)], hull: &mut Vec<[f64; 2]>) {
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turns_left = |h: &[[f64; 2]], p: (f64, f64)| {
        let (o, a) = (h[h.len() - 2], h[h.len() - 1]);
        (a[0] - o[0]) * (p.1 - o[1]) - (a[1] - o[1]) * (p.0 - o[0]) > 0.0
    };
    hull.clear();
    // Cadena inferior, de izquierda a derecha.
    for &p in points.iter() {
        while hull.len() >= 2 && !turns_left(hull, p) {
            hull.pop();
        }
        hull.push([p.0, p.1]);
    }
    // Cadena superior, de derecha a izquierda, sin tocar la inferior.
    let floor = hull.len() + 1;
    for &p in points.iter().rev().skip(1) {
        while hull.len() >= floor && !turns_left(hull, p) {
            hull.pop();
        }
        hull.push([p.0, p.1]);
    }
    hull.pop();
}

/// Contorno de una unidad en su postura: polígono cerrado (el último vértice
/// se une con el primero, sin repetirlo), antihorario desde la esquina
/// delantera derecha. Las esquinas llevan un chaflán a 45° de
/// `corner_chamfer` metros por lado (0 = esquinas vivas, cuatro vértices).
/// Con una planta de rectángulos (`Unit::body`), su contorno escalonado, de
/// esquinas vivas.
pub fn unit_outline(unit: &Unit, pose: &UnitPose) -> Vec<(f64, f64)> {
    outline_local(unit)
        .into_iter()
        .map(|(ahead, left)| pose.world_point(ahead, left))
        .collect()
}

/// Contorno en coordenadas de la unidad: metros por delante del eje trasero
/// y a la izquierda del eje de la carrocería.
pub(crate) fn outline_local(unit: &Unit) -> Vec<(f64, f64)> {
    if !unit.body.is_empty() {
        return stepped_outline(unit);
    }
    let front = unit.rear_axle.position;
    let rear = unit.rear_axle.position - unit.length;
    let half = unit.width / 2.0;
    let c = unit
        .corner_chamfer
        .min(unit.width / 2.0)
        .min(unit.length / 2.0);
    let corners = [
        (front - c, -half),
        (front, -(half - c)),
        (front, half - c),
        (front - c, half),
        (rear + c, half),
        (rear, half - c),
        (rear, -(half - c)),
        (rear + c, -half),
    ];
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(corners.len());
    for p in corners {
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Contorno de una planta de rectángulos (`Unit::body`) en coordenadas de
/// la unidad, antihorario desde la esquina delantera derecha: por la
/// izquierda, de adelante hacia atrás, cada tramo con el ancho del
/// rectángulo más ancho que lo cubre, y de vuelta por la derecha. Dos tramos
/// seguidos del mismo ancho son uno.
fn stepped_outline(unit: &Unit) -> Vec<(f64, f64)> {
    let ahead = |x: f64| unit.rear_axle.position - x;
    let left: Vec<(f64, f64)> = unit
        .body_steps()
        .into_iter()
        .flat_map(|(from, to, width)| [(ahead(from), width / 2.0), (ahead(to), width / 2.0)])
        .collect();
    let corners = left
        .first()
        .map(|&(x, y)| (x, -y))
        .into_iter()
        .chain(left.iter().copied())
        .chain(left.iter().rev().map(|&(x, y)| (x, -y)));
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(2 * left.len() + 1);
    for p in corners {
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    if out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    out
}

/// Las piezas convexas de la planta de una unidad, en coordenadas de la
/// unidad: su contorno (con su chaflán) o, con una planta de rectángulos,
/// cada rectángulo de `Unit::body`. Lo que barre la unidad es la unión de lo
/// que barren sus piezas.
pub(crate) fn parts_local(unit: &Unit) -> Vec<Vec<(f64, f64)>> {
    if unit.body.is_empty() {
        return vec![outline_local(unit)];
    }
    unit.body
        .iter()
        .map(|part| {
            let front = unit.rear_axle.position - part.from;
            let rear = unit.rear_axle.position - part.to;
            let half = part.width / 2.0;
            vec![(front, -half), (front, half), (rear, half), (rear, -half)]
        })
        .collect()
}

/// Puntos de un polígono cerrado a no más de `step` entre sí, con sus vértices.
fn densify(poly: &[(f64, f64)], step: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            out.push(lerp(a, b, k as f64 / n as f64));
        }
    }
    out
}

fn lerp(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
}

/// Polo (centro de giro) del movimiento de una unidad de la postura `from` a
/// la `to`, en coordenadas del dibujo. Sin giro, un punto muy lejano en la
/// perpendicular al avance.
fn pole(from: &UnitPose, to: &UnitPose) -> (f64, f64) {
    let (wx, wy) = (to.axle.0 - from.axle.0, to.axle.1 - from.axle.1);
    let mid = (from.axle.0 + wx / 2.0, from.axle.1 + wy / 2.0);
    let turn = to.heading - from.heading;
    if turn.abs() < NO_TURN {
        let len = wx.hypot(wy);
        let (px, py) = if len > 0.0 {
            (-wy / len, wx / len)
        } else {
            let (s, c) = from.heading.sin_cos();
            (-s, c)
        };
        return (mid.0 + FAR * px, mid.1 + FAR * py);
    }
    // El polo está sobre la mediatriz de la cuerda del eje, a
    // |cuerda| / (2·tan(giro/2)) de su punto medio, a la izquierda si gira a
    // la izquierda.
    let k = 1.0 / (2.0 * (turn / 2.0).tan());
    (mid.0 - k * wy, mid.1 + k * wx)
}

/// Fracción de la arista de `a` a `b` donde cae el pie de la perpendicular
/// desde el polo `pole` (fuera de [0, 1] si cae fuera de la arista).
///
/// En cada `Frame` se siguen los vértices de cada unidad y, en cada arista,
/// ese pie. La unidad gira, en cada instante, alrededor de su polo. El borde
/// de la huella lo forman las trazas de los vértices y, en cada arista, la del
/// punto cuya velocidad es paralela a la arista: el pie de la perpendicular
/// desde el polo, cuando cae dentro de la arista. En los lados, como el polo
/// está sobre la recta del eje trasero, ese pie es el punto a la altura del
/// eje; en un chaflán que pasa a la altura del eje, se mueve por el chaflán.
/// Un pie que cae fuera de su arista se lleva al vértice más cercano. (Los
/// pies en aristas que miran en sentido contrario al polo son los puntos más
/// cercanos al polo de esas aristas y quedan dentro de la huella; seguirlos
/// no la cambia.)
fn foot_along(a: (f64, f64), b: (f64, f64), pole: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    ((pole.0 - a.0) * dx + (pole.1 - a.1) * dy) / (dx * dx + dy * dy)
}

/// `[k · unidades + i]`: el contorno entero de la unidad `i` entra en el
/// `Frame` `k`: el primero, el último y aquel en que el giro de la unidad
/// cambia de sentido respecto del último giro no nulo.
fn whole_outline_frames(frames: &[Frame]) -> Vec<bool> {
    let units = frames[0].units.len();
    let mut whole = vec![false; frames.len() * units];
    whole[..units].fill(true);
    whole[(frames.len() - 1) * units..].fill(true);
    let mut turning = vec![0.0; units];
    for (k, pair) in frames.windows(2).enumerate() {
        for (i, (before, after)) in pair[0].units.iter().zip(&pair[1].units).enumerate() {
            let turn = after.heading - before.heading;
            if turn.abs() < NO_TURN {
                continue;
            }
            if turn.signum() == -turning[i] {
                whole[k * units + i] = true;
                whole[(k + 1) * units + i] = true;
            }
            turning[i] = turn.signum();
        }
    }
    whole
}

/// Tramos `(s inicial, s final)` de los `Frame` marcados, seguidos.
fn runs(frames: &[Frame], marked: impl Fn(usize) -> bool) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut run: Option<(f64, f64)> = None;
    for (k, f) in frames.iter().enumerate() {
        if marked(k) {
            run = Some(run.map_or((f.s, f.s), |(start, _)| (start, f.s)));
        } else if let Some(r) = run.take() {
            out.push(r);
        }
    }
    out.extend(run);
    out
}

/// Envolventes de la carrocería y tramos plegados.
struct Envelopes {
    left: Vec<(f64, f64)>,
    right: Vec<(f64, f64)>,
    folded: Vec<(f64, f64)>,
}

/// Envolventes izquierda y derecha de la carrocería.
///
/// En cada `Frame` se siguen los puntos que dice `foot_along`. El contorno
/// entero entra, además, en el primer y el último `Frame` (cierran la huella)
/// y donde el giro de una unidad cambia de sentido: en ese instante la unidad
/// avanza sin girar y cada punto de sus lados se mueve a lo largo del lado,
/// así que el lado completo es borde de la huella (en una S, por ejemplo).
fn envelopes(vehicle: &Vehicle, frames: &[Frame], reverse: bool) -> Envelopes {
    let reference = Reference::new(vehicle, frames, reverse);
    let steered = Steered::of(vehicle);
    let local: Vec<Vec<(f64, f64)>> = vehicle.units.iter().map(outline_local).collect();
    let dense: Vec<Vec<(f64, f64)>> = local.iter().map(|o| densify(o, EDGE_STEP)).collect();
    let whole = whole_outline_frames(frames);
    let count = local.iter().map(|o| 2 * o.len()).sum();
    // Metros del último eje al eje trasero de cada unidad, por la cadena de
    // enganches: con el vehículo recto, un punto `ahead` metros por delante de
    // ese eje tiene su pie en la estación del último eje más los dos.
    let mut chain = vec![0.0; vehicle.units.len()];
    for (i, pair) in vehicle.units.windows(2).enumerate().rev() {
        let hitch = pair[0].hitch_from_rear_axle.unwrap_or(0.0);
        chain[i] = chain[i + 1] + pair[1].towed_from_hitch.unwrap_or(0.0) + hitch;
    }
    let onward = if reverse { -1.0 } else { 1.0 };
    let mut tail_hint = 0;
    let mut acc = Extremes::new(reference.length());
    let mut hints = vec![0usize; count];
    let mut prev: Vec<Sample> = Vec::with_capacity(count);
    let mut cur: Vec<Sample> = Vec::with_capacity(count);
    // Pie llevado a un vértice: la casilla de ese vértice en `cur`. Si en dos
    // `Frame` seguidos es el mismo, su traza repite la del vértice.
    let mut prev_repeat: Vec<Option<usize>> = Vec::with_capacity(count);
    let mut repeat: Vec<Option<usize>> = Vec::with_capacity(count);
    let mut corners: Vec<(f64, f64)> = Vec::new();
    let mut ring: Vec<Sample> = Vec::new();
    let mut folded = vec![false; frames.len()];
    for (k, frame) in frames.iter().enumerate() {
        cur.clear();
        repeat.clear();
        let tail = reference.project(frame.units[chain.len() - 1].axle, &mut tail_hint);
        let crossed = frame
            .articulation
            .iter()
            .any(|bend| bend.abs() > std::f64::consts::FRAC_PI_2);
        let station =
            |unit: usize, ahead: f64| (!crossed).then(|| tail.s + onward * (chain[unit] + ahead));
        for (i, pose) in frame.units.iter().enumerate() {
            let step_pole = match (frames.get(k + 1), k.checked_sub(1)) {
                (Some(next), _) => pole(pose, &next.units[i]),
                (None, Some(before)) => pole(&frames[before].units[i], pose),
                (None, None) => pole(pose, pose),
            };
            let (sin, cos) = pose.heading.sin_cos();
            let at = |(ahead, left): (f64, f64)| {
                (
                    pose.axle.0 + ahead * cos - left * sin,
                    pose.axle.1 + ahead * sin + left * cos,
                )
            };
            corners.clear();
            corners.extend(local[i].iter().map(|&q| at(q)));
            // Vértice j en first + 2j; pie de la arista j en first + 2j + 1.
            let first = cur.len();
            let n = corners.len();
            let mut add = |x: Sample, acc: &mut Extremes| {
                if x.ok {
                    acc.point(x);
                } else {
                    folded[k] = true;
                }
            };
            for (j, &c) in corners.iter().enumerate() {
                let ahead = local[i][j].0;
                let x = reference.locate(c, &mut hints[first + 2 * j], station(i, ahead));
                add(x, &mut acc);
                cur.push(x);
                cur.push(x);
                repeat.push(None);
                repeat.push(None);
            }
            // Un pie fuera de su arista repite la muestra del vértice.
            for j in 0..n {
                let (a, b) = (corners[j], corners[(j + 1) % n]);
                let t = foot_along(a, b, step_pole);
                let slot = first + 2 * j + 1;
                let vertex = if t <= 0.0 {
                    Some(first + 2 * j)
                } else if t >= 1.0 {
                    Some(first + 2 * ((j + 1) % n))
                } else {
                    None
                };
                repeat[slot] = vertex;
                cur[slot] = match vertex {
                    Some(v) => {
                        hints[slot] = hints[v];
                        cur[v]
                    }
                    None => {
                        let ahead = lerp(local[i][j], local[i][(j + 1) % n], t).0;
                        let foot = lerp(a, b, t);
                        let x = reference.locate(foot, &mut hints[slot], station(i, ahead));
                        add(x, &mut acc);
                        x
                    }
                };
            }
            if whole[k * frame.units.len() + i] {
                let mut hint = hints[first];
                ring.clear();
                ring.extend(
                    dense[i]
                        .iter()
                        .map(|&q| reference.locate(at(q), &mut hint, station(i, q.0))),
                );
                for (j, &a) in ring.iter().enumerate() {
                    if a.ok {
                        acc.point(a);
                        acc.segment(a, ring[(j + 1) % ring.len()]);
                    } else {
                        folded[k] = true;
                    }
                }
            }
        }
        // Los neumáticos que giran en su lugar: cada rectángulo, con sus
        // lados, y las cuerdas de cada esquina de un ángulo al siguiente.
        if let Some((from, to)) = frame.pivot {
            let mut hint = hints[0];
            for tyre in &steered.tyres {
                let expected = station(0, tyre.tyre.ahead);
                let mut turned: Vec<[Sample; 4]> = Vec::new();
                for corners in steered.turn(tyre, &frame.units[0], from, to) {
                    let mut rect = [None; 4];
                    for (slot, p) in rect.iter_mut().zip(corners) {
                        *slot = Some(reference.locate(p, &mut hint, expected));
                    }
                    turned.push(rect.map(|x| x.expect("cuatro esquinas")));
                }
                for (j, rect) in turned.iter().enumerate() {
                    for (m, &x) in rect.iter().enumerate() {
                        if x.ok {
                            acc.point(x);
                        } else {
                            folded[k] = true;
                        }
                        acc.segment(x, rect[(m + 1) % 4]);
                        if let Some(next) = turned.get(j + 1) {
                            acc.segment(x, next[m]);
                        }
                    }
                }
            }
        }
        if k > 0 {
            for (j, (&a, &b)) in prev.iter().zip(&cur).enumerate() {
                if repeat[j].is_none() || prev_repeat[j] != repeat[j] {
                    join(&reference, &mut acc, a, b, hints[j]);
                }
            }
        }
        std::mem::swap(&mut prev, &mut cur);
        std::mem::swap(&mut prev_repeat, &mut repeat);
    }
    Envelopes {
        left: acc.polyline(LEFT),
        right: acc.polyline(RIGHT),
        folded: runs(frames, |k| folded[k]),
    }
}

/// Une `a`, un punto seguido, con `b`, el mismo en el `Frame` siguiente, cuyo
/// tramo de la línea de referencia es `hint`. `Extremes::segment` toma la unión
/// por recta en (estación, desplazamiento), que en una corta es la del plano. En
/// una larga, junto a una línea de referencia en curva, no: el pie de un lado
/// salta de una esquina a la otra cuando una unidad que no gira sobre la línea
/// de su eje (unos troncos sobre dos soportes, un remolque con el eje dirigido)
/// cambia de sentido de giro. Esa va por tramos de `EDGE_STEP`.
fn join(reference: &Reference, acc: &mut Extremes, a: Sample, b: Sample, mut hint: usize) {
    let length = (b.p.0 - a.p.0).hypot(b.p.1 - a.p.1);
    if length <= LONG_UNION {
        acc.segment(a, b);
        return;
    }
    let steps = (length / EDGE_STEP).ceil();
    let mut last = b;
    for k in 1..steps as usize {
        let part = k as f64 / steps;
        let expected = b.s + part * (a.s - b.s);
        let x = reference.locate(lerp(b.p, a.p, part), &mut hint, Some(expected));
        acc.segment(last, x);
        last = x;
    }
    acc.segment(last, a);
}

/// Punto del contorno con su estación `s` y desplazamiento lateral `d`;
/// `ok` es falso si cae donde la proyección se pliega.
#[derive(Debug, Clone, Copy)]
struct Sample {
    s: f64,
    d: f64,
    p: (f64, f64),
    ok: bool,
}

const LEFT: usize = 0;
const RIGHT: usize = 1;

/// Desplazamiento hacia el lado `side`: `d` a la izquierda, `−d` a la derecha.
fn out_of(side: usize, x: &Sample) -> f64 {
    if side == LEFT {
        x.d
    } else {
        -x.d
    }
}

/// `x` queda estrictamente afuera de la recta de `a` a `b`, en el plano
/// (estación, desplazamiento hacia `side`).
fn beyond(side: usize, a: &Sample, b: &Sample, x: &Sample) -> bool {
    let (ea, eb, ex) = (out_of(side, a), out_of(side, b), out_of(side, x));
    (ex - ea) * (b.s - a.s) > (eb - ea) * (x.s - a.s)
}

/// Puntos extremos a la izquierda (`d` máximo) y a la derecha (`d` mínimo).
struct Extremes {
    /// Por casilla `j` (estaciones en `[j·BIN, (j + 1)·BIN)`) y lado: casco
    /// hacia afuera de los puntos que caen en ella, en orden de estación.
    inside: Vec<[Vec<Sample>; 2]>,
    /// Por límite `j` (estación `j·BIN`) y lado: extremo de las uniones que lo cruzan.
    boundary: Vec<[Option<Sample>; 2]>,
}

impl Extremes {
    fn new(length: f64) -> Self {
        let bins = (length / BIN).floor() as usize + 1;
        Extremes {
            inside: vec![[Vec::new(), Vec::new()]; bins],
            boundary: vec![[None; 2]; bins + 1],
        }
    }

    fn point(&mut self, x: Sample) {
        let j = ((x.s / BIN).floor().max(0.0) as usize).min(self.inside.len() - 1);
        for side in [LEFT, RIGHT] {
            // Los extremos de los límites solo crecen: un punto que no pasa
            // del menor de los dos ya no entrará en el casco final.
            if let (Some(a), Some(b)) = (&self.boundary[j][side], &self.boundary[j + 1][side]) {
                if out_of(side, &x) <= out_of(side, a).min(out_of(side, b)) {
                    continue;
                }
            }
            insert(&mut self.inside[j][side], x, side);
        }
    }

    /// Une `a` y `b` en recta y toma el punto en cada límite de casilla que
    /// cruza. Una unión con un extremo plegado no entra.
    fn segment(&mut self, a: Sample, b: Sample) {
        if !(a.ok && b.ok) {
            return;
        }
        let (lo, hi) = if a.s <= b.s { (a, b) } else { (b, a) };
        let span = hi.s - lo.s;
        if span.is_nan() || span <= 0.0 {
            return;
        }
        let first = (lo.s / BIN).ceil().max(0.0) as usize;
        let last = ((hi.s / BIN).floor().max(0.0) as usize).min(self.boundary.len() - 1);
        for j in first..=last {
            let s = j as f64 * BIN;
            let t = (s - lo.s) / span;
            let x = Sample {
                s,
                d: lo.d + t * (hi.d - lo.d),
                p: lerp(lo.p, hi.p, t),
                ok: true,
            };
            keep(&mut self.boundary[j], x);
        }
    }

    /// Envolvente de un lado, en orden de estación: en cada casilla, el casco
    /// hacia afuera de sus puntos y de los extremos de sus dos límites. Queda
    /// afuera de todo punto de la casilla y de todo tramo de unión que la
    /// recorre, porque cada tramo va de un límite o un punto a otro.
    fn polyline(&self, side: usize) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = Vec::new();
        let mut set = Vec::new();
        for (j, inside) in self.inside.iter().enumerate() {
            set.clear();
            set.extend(self.boundary[j][side]);
            set.extend_from_slice(&inside[side]);
            set.extend(self.boundary[j + 1][side]);
            for x in hull(&set, side) {
                if out.last() != Some(&x.p) {
                    out.push(x.p);
                }
            }
        }
        out
    }
}

/// Suma `x` al casco `chain` (hacia afuera del lado `side`, en orden de
/// estación) y quita los puntos que deja adentro. A igual estación queda el
/// más afuera.
fn insert(chain: &mut Vec<Sample>, x: Sample, side: usize) {
    let mut k = chain.iter().position(|c| c.s > x.s).unwrap_or(chain.len());
    if k > 0 && chain[k - 1].s == x.s {
        if out_of(side, &chain[k - 1]) >= out_of(side, &x) {
            return;
        }
        chain.remove(k - 1);
        k -= 1;
    } else if k > 0 && k < chain.len() && !beyond(side, &chain[k - 1], &chain[k], &x) {
        return;
    }
    chain.insert(k, x);
    while k + 2 < chain.len() && !beyond(side, &chain[k], &chain[k + 2], &chain[k + 1]) {
        chain.remove(k + 1);
    }
    while k >= 2 && !beyond(side, &chain[k - 2], &chain[k], &chain[k - 1]) {
        chain.remove(k - 1);
        k -= 1;
    }
}

/// Casco hacia afuera del lado `side` de `points`, en orden de estación.
fn hull(points: &[Sample], side: usize) -> Vec<Sample> {
    let mut chain = Vec::with_capacity(points.len());
    for &x in points {
        insert(&mut chain, x, side);
    }
    chain
}

fn keep(slot: &mut [Option<Sample>; 2], x: Sample) {
    if slot[LEFT].is_none_or(|c| x.d > c.d) {
        slot[LEFT] = Some(x);
    }
    if slot[RIGHT].is_none_or(|c| x.d < c.d) {
        slot[RIGHT] = Some(x);
    }
}

/// Recorrido del centro del eje trasero de la última unidad, como polilínea
/// con vértices cada `REF_SPACING` como mínimo, prolongado en recta antes del
/// inicio y después del final (con la marcha de ese eje) para que todo el
/// vehículo se proyecte.
struct Reference {
    points: Vec<(f64, f64)>,
    station: Vec<f64>,
    /// Normal unitaria hacia la izquierda en cada vértice: bisectriz de sus tramos.
    normal: Vec<(f64, f64)>,
    /// Ejes propios de cada tramo, para proyectar sin recalcularlos.
    frames: Vec<SegmentFrame>,
}

/// Tramo de la línea de referencia: largo, dirección unitaria y normales de
/// sus dos vértices en coordenadas del tramo (a lo largo, a la izquierda).
#[derive(Clone, Copy)]
struct SegmentFrame {
    len: f64,
    u: (f64, f64),
    start_normal: (f64, f64),
    end_normal: (f64, f64),
}

impl Reference {
    fn new(vehicle: &Vehicle, frames: &[Frame], reverse: bool) -> Self {
        let tail = vehicle.units.len() - 1;
        // Más que todo el largo del vehículo, enganches incluidos.
        let reach: f64 = vehicle
            .units
            .iter()
            .map(|u| {
                u.length
                    + u.hitch_from_rear_axle.unwrap_or(0.0).abs()
                    + u.towed_from_hitch.unwrap_or(0.0)
            })
            .sum();
        let extension = 2.0 * reach + 1.0;
        let first = &frames[0].units[tail];
        let end = &frames[frames.len() - 1].units[tail];
        let dist = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1);
        // El sentido de marcha de la última unidad.
        let back = if reverse { std::f64::consts::PI } else { 0.0 };
        // La marcha del último eje: el rumbo de su unidad y lo que giran sus
        // ruedas respecto de ella.
        let course =
            |f: &Frame| f.units[tail].heading + rear_axle_steer(vehicle, tail, &f.units) + back;
        // La prolongación del inicio, abajo, en el primer lugar.
        let mut points = vec![first.axle, first.axle];
        for f in &frames[1..] {
            let p = f.units[tail].axle;
            if dist(p, points[points.len() - 1]) >= REF_SPACING {
                points.push(p);
            }
        }
        if dist(end.axle, points[points.len() - 1]) > 0.0 {
            if points.len() > 2 {
                points.pop();
            }
            points.push(end.axle);
        }
        // Las prolongaciones van con la marcha de su eje. En un borde con un
        // giro detenido que quiebra el recorrido del eje
        // (`kinks_when_stopped`), con la marcha del eje en el tramo: así el
        // quiebre queda fuera de la línea.
        let kinks = kinks_when_stopped(vehicle);
        let unit = |a: (f64, f64), b: (f64, f64)| {
            let l = dist(a, b);
            ((b.0 - a.0) / l, (b.1 - a.1) / l)
        };
        let n = points.len();
        let (sin0, cos0) = course(&frames[0]).sin_cos();
        let start = if kinks && frames[0].pivot.is_some() && n > 2 {
            unit(points[1], points[2])
        } else {
            (cos0, sin0)
        };
        points[0] = (
            first.axle.0 - extension * start.0,
            first.axle.1 - extension * start.1,
        );
        let (sin1, cos1) = course(&frames[frames.len() - 1]).sin_cos();
        let finish = if kinks && frames[frames.len() - 1].pivot.is_some() && n > 2 {
            unit(points[n - 2], points[n - 1])
        } else {
            (cos1, sin1)
        };
        points.push((
            end.axle.0 + extension * finish.0,
            end.axle.1 + extension * finish.1,
        ));
        let mut station = Vec::with_capacity(points.len());
        let mut along = 0.0;
        for (i, &p) in points.iter().enumerate() {
            if i > 0 {
                along += dist(p, points[i - 1]);
            }
            station.push(along);
        }
        let left_of = |i: usize| {
            let (a, b) = (points[i], points[i + 1]);
            let len = dist(a, b);
            (-(b.1 - a.1) / len, (b.0 - a.0) / len)
        };
        let last = points.len() - 1;
        let normal = (0..points.len())
            .map(|k| {
                if k == 0 {
                    left_of(0)
                } else if k == last {
                    left_of(last - 1)
                } else {
                    let (m, n) = (left_of(k - 1), left_of(k));
                    let (x, y) = (m.0 + n.0, m.1 + n.1);
                    let len = x.hypot(y);
                    (x / len, y / len)
                }
            })
            .collect::<Vec<_>>();
        let frames = (0..last)
            .map(|i| {
                let len = station[i + 1] - station[i];
                let (a, b) = (points[i], points[i + 1]);
                let u = ((b.0 - a.0) / len, (b.1 - a.1) / len);
                let local = |v: (f64, f64)| (v.0 * u.0 + v.1 * u.1, -v.0 * u.1 + v.1 * u.0);
                SegmentFrame {
                    len,
                    u,
                    start_normal: local(normal[i]),
                    end_normal: local(normal[i + 1]),
                }
            })
            .collect();
        Reference {
            points,
            station,
            normal,
            frames,
        }
    }

    fn length(&self) -> f64 {
        self.station[self.station.len() - 1]
    }

    /// Estación y desplazamiento lateral (> 0 a la izquierda) de `p`. El pie
    /// de `p` está sobre la polilínea donde la normal, interpolada entre las
    /// de los vértices, pasa por `p`: así la estación es continua también del
    /// lado de adentro de las curvas (con el pie más cercano saltaría en cada
    /// vértice). Busca el tramo andando desde `hint` (el tramo de ese mismo
    /// punto en el `Frame` anterior) y deja allí el tramo encontrado.
    ///
    /// La muestra sale con `ok` falso si `p` no tiene un pie bien definido:
    /// no hay tramo cuya normal pase por él, o queda del lado de adentro a más
    /// de `1 − FOLD_MARGIN` del radio de curvatura (ahí las normales se cruzan
    /// y la proyección se pliega).
    fn project(&self, p: (f64, f64), hint: &mut usize) -> Sample {
        let segments = self.points.len() - 1;
        let mut i = (*hint).min(segments - 1);
        let mut moved = 0i8;
        let raw = loop {
            let t = self.along(i, p);
            if t < 0.0 && i > 0 && moved <= 0 {
                i -= 1;
                moved = -1;
            } else if t > 1.0 && i + 1 < segments && moved >= 0 {
                i += 1;
                moved = 1;
            } else {
                break t;
            }
        };
        *hint = i;
        let t = raw.clamp(0.0, 1.0);
        let foot = lerp(self.points[i], self.points[i + 1], t);
        let n = lerp(self.normal[i], self.normal[i + 1], t);
        let (dx, dy) = (p.0 - foot.0, p.1 - foot.1);
        let distance = (dx * dx + dy * dy).sqrt();
        let d = if dx * n.0 + dy * n.1 < 0.0 {
            -distance
        } else {
            distance
        };
        let SegmentFrame {
            len,
            start_normal: na,
            end_normal: nb,
            ..
        } = self.frames[i];
        // Jacobiano de (t, d) ↦ punto, en coordenadas del tramo: se anula
        // donde las normales vecinas se cruzan.
        let n_t = lerp(na, nb, t);
        let jacobian = (len + d * (nb.0 - na.0)) * n_t.1 - d * (nb.1 - na.1) * n_t.0;
        let ok = (-T_EPS..=1.0 + T_EPS).contains(&raw) && jacobian > FOLD_MARGIN * len;
        Sample {
            s: self.station[i] + t * (self.station[i + 1] - self.station[i]),
            d,
            p,
            ok,
        }
    }

    /// `project` y, si la búsqueda desde `hint` se detiene antes de un pie
    /// válido, otra desde la estación `expected`. Donde la línea quiebra (el
    /// recorrido de unos ejes dirigidos al retomar la marcha), un punto de más
    /// adelante del vehículo queda más allá del centro de curvatura del
    /// quiebre, y desde el inicio la búsqueda no lo pasa; su pie está más allá,
    /// cerca de donde lo pone la cadena de enganches. Si tampoco ahí tiene uno,
    /// la línea se pliega de verdad. Sin `expected` (el vehículo cruzado, con
    /// una unidad a más de 90° de la que la arrastra), no hay otra búsqueda; y
    /// `hint` queda donde se detuvo la primera, así que al cruzarse el punto se
    /// declara plegado.
    fn locate(&self, p: (f64, f64), hint: &mut usize, expected: Option<f64>) -> Sample {
        let found = self.project(p, hint);
        let Some(expected) = expected.filter(|_| !found.ok) else {
            return found;
        };
        let after = self.station.partition_point(|&s| s <= expected);
        let mut from = after.clamp(1, self.station.len() - 1) - 1;
        let again = self.project(p, &mut from);
        if again.ok {
            again
        } else {
            found
        }
    }

    /// Fracción `t` del tramo `i` cuya normal interpolada pasa por `p` (fuera
    /// de [0, 1] si `p` corresponde a otro tramo).
    fn along(&self, i: usize, p: (f64, f64)) -> f64 {
        let a = self.points[i];
        let SegmentFrame {
            len,
            u,
            start_normal: na,
            end_normal: nb,
        } = self.frames[i];
        let (px, py) = (p.0 - a.0, p.1 - a.1);
        let (x, y) = (px * u.0 + py * u.1, -px * u.1 + py * u.0);
        let (dx, dy) = (nb.0 - na.0, nb.1 - na.1);
        // (na + t·Δn) paralela a (x − t·len, y): c2·t² + c1·t + c0 = 0.
        let c2 = dy * len;
        let c1 = dx * y + na.1 * len - dy * x;
        let c0 = na.0 * y - na.1 * x;
        let disc = c1 * c1 - 4.0 * c2 * c0;
        if disc < 0.0 {
            return -c0 / c1;
        }
        // Raíz que tiende a −c0/c1 cuando c2 → 0.
        let q = c1 + c1.signum() * disc.sqrt();
        if q == 0.0 {
            0.0
        } else {
            -2.0 * c0 / q
        }
    }
}

/// Puntos medios de los flancos exteriores izquierdo y derecho. El centro
/// de cada neumático queda a media vía, cualquiera que sea su orientación.
fn wheel_edges(axle: &Axle, ahead: f64, angle: f64) -> [(f64, f64); 2] {
    if angle == 0.0 {
        let side = axle.outer_edge();
        return [(ahead, side), (ahead, -side)];
    }
    let (s, c) = angle.sin_cos();
    let half_tyre = axle.tyre_width * 0.5;
    let offset = half_tyre * s;
    let side = axle.track * 0.5 + half_tyre * c;
    [(ahead - offset, side), (ahead + offset, -side)]
}

/// Trazas de las ruedas, en el orden que documenta `Sweep::wheels`.
fn wheels(vehicle: &Vehicle, frames: &[Frame]) -> Vec<Vec<(f64, f64)>> {
    let lead = &vehicle.units[0];
    let rear_only = vehicle.is_rear_only();
    let ratio = vehicle.rear_steer_ratio();
    let coordinated_front = lead
        .steer_axle
        .as_ref()
        .filter(|_| ratio != 0.0 && !vehicle.is_skid_steer());
    let mut axles = Vec::new();
    // Los ejes dirigidos por la articulación: su lugar en `axles` y su unidad.
    let mut articulated = Vec::new();
    // Los que guía una lanza: su lugar en `axles`, el eje, lo que va por
    // delante del trasero y la lanza.
    let mut guided = Vec::new();
    let mut poles = Pole::all(vehicle).into_iter().peekable();
    for (i, unit) in vehicle.units.iter().enumerate() {
        // Una carga sobre soportes no lleva ruedas.
        if unit.is_load() {
            continue;
        }
        if matches!(
            unit.rear_steering,
            Some(RearSteering::ByArticulation { .. })
        ) {
            articulated.push((axles.len() + usize::from(unit.steer_axle.is_some()), i));
        }
        let pole = poles.next_if(|pole| pole.trailer() == i);
        if let Some(axle) = &unit.steer_axle {
            let ahead = unit.rear_axle.position - axle.position;
            if let Some(pole) = pole {
                guided.push((axles.len(), axle, ahead, pole));
            }
            axles.push((i, wheel_edges(axle, ahead, 0.0)));
        }
        axles.push((
            i,
            wheel_edges(&unit.rear_axle, 0.0, unit.manual_rear_steer()),
        ));
    }
    let mut traces: Vec<Vec<(f64, f64)>> = (0..2 * axles.len())
        .map(|_| Vec::with_capacity(frames.len()))
        .collect();
    let mut turned = vec![(0.0, 0.0); vehicle.units.len()];
    for f in frames {
        if rear_only {
            axles[1].1 = wheel_edges(&lead.rear_axle, 0.0, -f.steer);
        } else if let Some(front) = coordinated_front {
            axles[0].1 = wheel_edges(front, lead.rear_axle.position - front.position, f.steer);
            let rear_angle = -(ratio * f.steer.tan()).atan();
            axles[1].1 = wheel_edges(&lead.rear_axle, 0.0, rear_angle);
        }
        for &(slot, i) in &articulated {
            let angle = rear_axle_steer(vehicle, i, &f.units);
            axles[slot].1 = wheel_edges(&vehicle.units[i].rear_axle, 0.0, angle);
        }
        for (slot, axle, ahead, pole) in &guided {
            let angle = pole.steer(&f.units).unwrap_or(0.0);
            axles[*slot].1 = wheel_edges(axle, *ahead, angle);
        }
        for (t, u) in turned.iter_mut().zip(&f.units) {
            *t = u.heading.sin_cos();
        }
        for (pair, &(i, edges)) in traces.as_chunks_mut::<2>().0.iter_mut().zip(&axles) {
            let ((s, c), axle) = (turned[i], f.units[i].axle);
            for (trace, (ahead, left)) in pair.iter_mut().zip(edges) {
                trace.push((axle.0 + ahead * c - left * s, axle.1 + ahead * s + left * c));
            }
        }
    }
    traces
}

/// Contornos del primer `Frame`, del primero que llega a cada múltiplo de
/// `every` metros de recorrido y del último.
fn outlines(vehicle: &Vehicle, frames: &[Frame], every: f64) -> Vec<Vec<(f64, f64)>> {
    let last = frames.len() - 1;
    let s0 = frames[0].s;
    let total = frames[last].s - s0;
    let mut picked = vec![0];
    if every.is_finite() && every > 0.0 {
        let mut next = every;
        for (k, f) in frames.iter().enumerate().take(last).skip(1) {
            let along = f.s - s0;
            if next >= total - S_EPS {
                break;
            }
            if along >= next - S_EPS {
                picked.push(k);
                next = ((along + S_EPS) / every).floor() * every + every;
            }
        }
    }
    if last > 0 {
        picked.push(last);
    }
    picked
        .into_iter()
        .flat_map(|k| {
            vehicle
                .units
                .iter()
                .zip(&frames[k].units)
                .map(|(u, pose)| unit_outline(u, pose))
        })
        .collect()
}

/// Tramos de `s` con alguna articulación sobre el máximo del vehículo.
fn over_articulation(vehicle: &Vehicle, frames: &[Frame]) -> Vec<(f64, f64)> {
    let Some(max) = vehicle.max_articulation else {
        return Vec::new();
    };
    runs(frames, |k| {
        frames[k].articulation.iter().any(|a| a.abs() > max)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinematics::simulate;
    use crate::path::{Path, Pose, Segment};

    /// Una unidad con su eje en `at(x)`, cada 5 cm de x, 5 m.
    fn moving(at: fn(f64) -> (f64, f64, f64)) -> Vec<Frame> {
        (0..=100)
            .map(|k| {
                let s = f64::from(k) * 0.05;
                let (x, y, heading) = at(s);
                Frame {
                    s,
                    units: vec![UnitPose {
                        axle: (x, y),
                        heading,
                    }],
                    steer: 0.0,
                    arrives: 0.0,
                    articulation: Vec::new(),
                    reverse: false,
                    halves: Vec::new(),
                    pivot: None,
                }
            })
            .collect()
    }

    /// Los pasos se unen solo si la unidad avanza sin girar ni desviarse, y en un
    /// mismo sentido: cada cosa por sí sola los separa.
    #[test]
    fn straight_runs_need_a_straight_path_and_a_steady_heading() {
        let runs = |frames: &[Frame]| straight_runs(frames, &[(0, 10.0)]);
        let straight = moving(|s| (0.8 * s, 0.6 * s, 0.3));
        assert_eq!(runs(&straight), [(0, 100)]);
        assert_eq!(runs(&straight[..1]), [(0, 0)]);
        assert_eq!(runs(&straight[..2]), [(0, 1)]);
        let drifting = moving(|s| (s, s * s / 20.0, 0.3));
        assert_eq!(runs(&drifting).len(), 100);
        let turning = moving(|s| (s, 0.0, s / 10.0));
        assert_eq!(runs(&turning).len(), 100);
        let spinning = moving(|s| (0.0, 0.0, s / 10.0));
        assert_eq!(runs(&spinning).len(), 100);
        let back = moving(|s| (2.5 - (s - 2.5).abs(), 0.0, 0.0));
        assert_eq!(runs(&back), [(0, 50), (50, 100)]);
        // También si el tramo empieza a un paso de donde vuelve.
        assert_eq!(runs(&back[49..=51]), [(0, 1), (1, 2)]);
        let corner = moving(|s| {
            if s < 2.0 {
                (s, 0.0, 0.0)
            } else {
                (2.0, s - 2.0, 0.0)
            }
        });
        assert_eq!(runs(&corner), [(0, 40), (40, 100)]);
    }

    /// En las coordenadas de un plano georreferenciado, el redondeo gira cada
    /// unidad unos 2e-10 rad por paso. En un recto, eso no cuenta como un giro
    /// que cambia de sentido, ni corre el pie de los costados lejos del eje.
    #[test]
    fn rounding_far_from_the_origin_is_not_a_turn() {
        let library = crate::library::builtin();
        let v = library.iter().find(|v| v.id == "aashto-wb-33d").unwrap();
        for heading in [0.0, 0.61, 2.2, -1.1] {
            let path = Path {
                start: Pose {
                    x: 345_678.123,
                    y: 6_298_765.432,
                    heading,
                },
                segments: vec![Segment::Straight { length: 100.0 }],
            };
            let frames = simulate(v, &path, 0.05);
            let whole = whole_outline_frames(&frames);
            let marked = whole.iter().filter(|&&whole| whole).count();
            assert_eq!(marked, 2 * v.units.len(), "{heading}: solo los extremos");
            for pair in frames.windows(2) {
                for (a, b) in pair[0].units.iter().zip(&pair[1].units) {
                    let (sin, cos) = a.heading.sin_cos();
                    let (x, y) = pole(a, b);
                    let foot = (x - a.axle.0) * cos + (y - a.axle.1) * sin;
                    assert!(foot.abs() < 0.2, "{heading}: a {foot} m del eje");
                }
            }
        }
    }

    /// Una curva muy abierta se une por tramos en que ningún punto se aparta más
    /// de `STRAIGHT` de la recta entre sus extremos.
    #[test]
    fn a_very_wide_curve_is_joined_within_the_tolerance() {
        const RADIUS: f64 = 1e6;
        let wide = moving(|s| (s, s * s / (2.0 * RADIUS), s / RADIUS));
        let runs = straight_runs(&wide, &[(0, 10.0)]);
        assert!((2..100).contains(&runs.len()), "{}", runs.len());
        for (from, to) in runs {
            let turned = wide[to].units[0].heading - wide[from].units[0].heading;
            let long = wide[to].s - wide[from].s;
            assert!(10.0 * turned + long * long / (8.0 * RADIUS) <= STRAIGHT);
        }
    }
}
