//! Cinemática de baja velocidad (modelo de bicicleta): el eje trasero de cada
//! unidad sigue a su punto guía como una tractriz, a distancia constante.
//! El punto guía de la primera unidad es el centro de su eje delantero; el de
//! cada unidad arrastrada, el enganche de la anterior.
//!
//! Con dirección exclusivamente trasera la primera unidad tampoco se arrastra:
//! sus ruedas delanteras van fijas, así que el centro de su eje delantero
//! avanza según el rumbo de la carrocería, y la carrocería es en cada postura
//! la tangente del recorrido (`on_path`).
//!
//! En marcha atrás (`Segment::Reverse`) la primera unidad no se arrastra: su
//! eje trasero va sobre el recorrido del tramo y la carrocería, rígida y
//! tangente a él con dirección delantera. En contrafase, su rumbo difiere
//! de la tangente del eje trasero en el ángulo de las ruedas traseras.
//! Las unidades arrastradas siguen con la misma
//! tractriz, pero empujadas: una desviación pequeña crece (el remolque se
//! cruza) y no se corrige, como en la realidad sin un conductor que la
//! corrija.

mod reach;
mod steered_trailer;

use std::f64::consts::PI;

pub(crate) use self::reach::Pole;
use self::reach::Reach;
use crate::frame_steer::FrameSteer;
use crate::path::{
    end_pose, is_reverse, poses_at, reverse_steer, sample_runs, sample_runs_turning, Path, Pose,
    Sampled, Segment, SAME_PLACE,
};
use crate::vehicle::{RearSteering, Vehicle, MAX_ARTICULATION_STEER};

/// Paso máximo de integración, en metros.
const MAX_STEP: f64 = 0.05;
/// Paso mínimo, para que un paso pedido diminuto no reserve memoria sin fin.
const MIN_STEP: f64 = 1e-3;
/// Lo más que gira (rad) entre dos `Frame` un bastidor de una máquina que se
/// dibuja con los dos (`Frame::halves`). El que va detrás de la unión, a poco
/// más de un metro de ella, se endereza o se dobla hasta 2° en 5 cm: con pasos
/// así de abiertos quedaba a 3 mm de su lugar.
const SWING: f64 = 0.005;

/// Postura de una unidad: centro de su eje trasero y rumbo de la carrocería
/// (del eje trasero hacia su punto guía), en radianes y sin reducir a ±π.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitPose {
    pub axle: (f64, f64),
    pub heading: f64,
}

impl UnitPose {
    /// Coordenadas del dibujo de un punto por delante y a la izquierda del eje trasero.
    pub fn world_point(self, ahead: f64, left: f64) -> (f64, f64) {
        let (s, c) = self.heading.sin_cos();
        (
            self.axle.0 + ahead * c - left * s,
            self.axle.1 + ahead * s + left * c,
        )
    }
}

/// Posturas con las unidades alineadas y la nariz en el origen.
pub(crate) fn aligned_units(vehicle: &Vehicle) -> Vec<UnitPose> {
    let Some(front) = vehicle.units.first().and_then(|u| u.steer_axle.as_ref()) else {
        return Vec::new();
    };
    initial_pose(
        &chain(vehicle, vehicle.wheelbase()),
        -front.position,
        0.0,
        0.0,
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Distancia recorrida por el punto guía, en metros: el centro del eje
    /// delantero hacia adelante y el del eje trasero de la primera unidad en
    /// marcha atrás.
    pub s: f64,
    /// Una postura por unidad, de adelante hacia atrás.
    pub units: Vec<UnitPose>,
    /// Ángulo de dirección de la bicicleta en la primera unidad; > 0 a la izquierda.
    pub steer: f64,
    /// El mismo ángulo justo al llegar a esta postura; en la de partida, el que
    /// traía o, con dirección solo trasera, el de su primer tramo. Avanzando,
    /// `steer` es el de la mitad del paso con que se llegó, y donde el volante gira,
    /// las ruedas van medio paso más allá.
    pub arrives: f64,
    /// `articulation[i]`: rumbo de la unidad i menos el de la unidad i + 1, en (−π, π].
    pub articulation: Vec<f64>,
    /// Si se llegó a esta postura en marcha atrás. Una cúspide es la última
    /// postura de un sentido: la siguiente ya va en el otro. La postura 0, la
    /// de partida, lleva el sentido del primer tramo.
    pub reverse: bool,
    /// Con articulación central y la unión declarada
    /// (`Vehicle::declared_joint`), los dos bastidores reales: el delantero,
    /// con el centro de su eje y su rumbo, y el trasero, con el del suyo. El
    /// que va adelante en el sentido de marcha sigue el recorrido sin derivar
    /// (avanzando, el eje delantero; en marcha atrás, el trasero) y el otro
    /// sigue a la unión como un remolque. Con dirección delantera y
    /// articulación (`Vehicle::frame_steer`), el delantero va girado respecto
    /// de la marcha de su eje lo que giran sus ruedas, y los dos salen del giro
    /// total de la máquina (`FrameSteer::frames`). Vacío en los demás
    /// vehículos.
    pub halves: Vec<UnitPose>,
    /// En esta postura el vehículo se detiene y gira el volante en su lugar
    /// (un clic Libre, `Segment::Pivot`), de `.0` a `.1`, ángulos de la
    /// bicicleta como `steer`, antes de seguir; `None` si no. La postura es
    /// la de llegada: su `steer` es el de antes de girar, salvo en la postura
    /// de partida, que lleva ya la dirección del primer tramo.
    pub pivot: Option<(f64, f64)>,
}

/// Los dos bastidores de una articulación central (`Frame::halves`).
#[derive(Clone, Copy)]
struct Halves {
    /// Distancias de la unión a los ejes delantero y trasero.
    arms: (f64, f64),
    front: UnitPose,
    rear: UnitPose,
}

impl Halves {
    /// Con el eje delantero en `front` y los bastidores girados `front_turn`
    /// y `rear_turn` respecto de `body`.
    fn new(arms: (f64, f64), front: (f64, f64), body: f64, turns: (f64, f64)) -> Self {
        let front = UnitPose {
            axle: front,
            heading: body + turns.0,
        };
        let joint = front.world_point(-arms.0, 0.0);
        let rear_heading = body + turns.1;
        let (s, c) = rear_heading.sin_cos();
        Self {
            arms,
            front,
            rear: UnitPose {
                axle: (joint.0 - arms.1 * c, joint.1 - arms.1 * s),
                heading: rear_heading,
            },
        }
    }

    fn joint(&self) -> (f64, f64) {
        self.front.world_point(-self.arms.0, 0.0)
    }

    /// Avanzando: el eje delantero en `front`, en su rumbo de marcha, y el
    /// trasero tras la unión.
    fn forward(&mut self, front: Pose) {
        let before = self.joint();
        self.front = UnitPose {
            axle: (front.x, front.y),
            heading: self.front.heading + wrap(front.heading - self.front.heading),
        };
        let after = self.joint();
        follow(&mut self.rear, before, after, self.arms.1);
    }

    /// En marcha atrás: el eje trasero en `rear` (rumbo del bastidor) y el
    /// delantero tras la unión, empujado.
    fn backward(&mut self, rear: UnitPose) {
        let before = self.joint();
        self.rear = UnitPose {
            axle: rear.axle,
            heading: self.rear.heading + wrap(rear.heading - self.rear.heading),
        };
        let joint = self.rear.world_point(self.arms.1, 0.0);
        // Visto desde la unión, el eje delantero va detrás: rumbo + π.
        let mut trailing = UnitPose {
            axle: self.front.axle,
            heading: self.front.heading + PI,
        };
        follow(&mut trailing, before, joint, self.arms.0);
        self.front = UnitPose {
            axle: trailing.axle,
            heading: trailing.heading - PI,
        };
    }

    fn poses(&self) -> Vec<UnitPose> {
        vec![self.front, self.rear]
    }
}

/// Unidad conectada a la cadena: distancia de su punto guía al eje trasero y,
/// si arrastra a la siguiente, metros del enganche detrás de su eje trasero.
struct Link {
    guide_to_axle: f64,
    /// Distancia de la guía al eje virtual a lo largo del cual rueda la carrocería.
    effective_length: f64,
    rolling: Rolling,
    hitch_behind: f64,
}

/// Cómo rueda una unidad tras su guía.
enum Rolling {
    /// Con sus ejes traseros fijos, o en contrafase con los delanteros.
    Straight,
    /// Con los ejes traseros girados a mano (`RearSteering::Manual`).
    Held(f64),
    /// Con los ejes girados tantas veces la articulación
    /// (`RearSteering::ByArticulation`).
    ByArticulation(f64),
    /// La carga de una lanza telescópica, que se mueve junto con el remolque
    /// que la lleva, la unidad siguiente.
    OnReach(Reach),
}

/// Simula el vehículo a lo largo del recorrido del centro del eje delantero.
///
/// El paso es `min(step, 0.05 m, distancia entre ejes / 100)`, nunca menor que
/// 1 mm; `step` solo puede afinarlo. Hay un `Frame` por posición muestreada,
/// desde el inicio hasta el final exacto, con todas las unidades del vehículo.
/// Una máquina que se dibuja con sus dos bastidores (`Frame::halves`) lleva
/// más: uno en cada punto donde uno de ellos cambia de golpe lo que gira (el
/// comienzo de cada tramo del recorrido y, con dirección delantera, donde el
/// bastidor empieza a doblarse o queda recto), porque entre dos pasos la huella
/// cortaría las esquinas que doblan ahí, y los que hagan falta para que ninguno
/// gire más de `SWING` de uno al siguiente.
/// El vehículo parte alineado detrás del inicio, con su rumbo.
/// Un vehículo que no pasa `Vehicle::validate` no da ningún `Frame` (y en
/// depuración, además, falla una aserción): nunca se simula un vehículo a medias.
pub fn simulate(vehicle: &Vehicle, path: &Path, step: f64) -> Vec<Frame> {
    run(vehicle, path, step, None)
}

/// `simulate`, con el vehículo partiendo en las posturas `units` (una por
/// unidad, de adelante hacia atrás, como las de un `Frame`) en vez de
/// alineado: para seguir un recorrido que empieza donde otro dejó al
/// vehículo, con sus unidades giradas. El centro del eje delantero de la
/// primera unidad debe quedar en el inicio de `path`. Con un número de
/// posturas que no es el de unidades no da ningún `Frame` (y en depuración
/// falla una aserción).
pub fn simulate_from(vehicle: &Vehicle, path: &Path, step: f64, units: &[UnitPose]) -> Vec<Frame> {
    debug_assert_eq!(
        units.len(),
        vehicle.units.len(),
        "simulate_from: una postura por unidad"
    );
    if units.len() != vehicle.units.len() {
        return Vec::new();
    }
    run(vehicle, path, step, Some(units))
}

/// `simulate` desde las posturas `start`, o alineado sin ellas.
fn run(vehicle: &Vehicle, path: &Path, step: f64, start: Option<&[UnitPose]>) -> Vec<Frame> {
    let valid = vehicle.validate();
    debug_assert!(valid.is_ok(), "simulate: vehículo no válido: {valid:?}");
    if valid.is_err() {
        return Vec::new();
    }
    let ratio = vehicle.reverse_rear_ratio();
    let frame = vehicle.frame_steer();
    // Un tramo de retroceso guarda la dirección con la que se resolvió.
    // La trayectoria de otro modo o vehículo requiere volver a resolver sus clics.
    if path.segments.iter().any(|segment| {
        matches!(segment, Segment::Reverse { rear_ratio, frame: steered, .. }
            if !rear_ratio.is_finite()
                || (*rear_ratio - ratio).abs() > 8.0 * f64::EPSILON * ratio.abs().max(1.0)
                || *steered != frame)
    }) {
        return Vec::new();
    }
    let wheelbase = vehicle.wheelbase();
    let h = step_size(vehicle.steering_wheelbase().max(wheelbase * 0.25), step);

    let turn = |i| turn_in_place(vehicle, &path.segments, i);
    if let Some(frame) = frame {
        // Las posturas dadas traen el giro en su cuerpo equivalente; si no, el
        // bastidor y las ruedas parten rectos.
        let psi = start.map_or(0.0, |units| {
            frame.total(wrap(path.start.heading - units[0].heading))
        });
        return closer(|also| {
            let guides = sample_runs_turning(path, h, Some(also), turn);
            run_frame_steer(frame, path.start, &guides, psi)
        });
    }
    let mut frames = if vehicle.declared_joint().is_some() {
        closer(|also| {
            let guides = sample_runs_turning(path, h, Some(also), turn);
            run_guides(vehicle, path.start, &guides, start)
        })
    } else {
        let guides = sample_runs_turning(path, h, None, turn);
        run_guides(vehicle, path.start, &guides, start)
    };
    // Con dirección solo trasera, la dirección de partida no se rehace de las
    // posturas dadas (continuar como nueva, o el registro de una trayectoria
    // que siguió a otra): la carrocería va tangente al recorrido con
    // cualquier ángulo de las ruedas traseras. Del lado seguro, su primer
    // giro en el lugar barre todo el recorrido del volante, de tope a tope.
    if vehicle.is_rear_only() && start.is_some() {
        if let Some(first) = frames.first_mut() {
            let lock = vehicle.front_steer_limit();
            first.pivot = Some((-lock, lock));
        }
    }
    frames
}

/// Las posturas de una máquina que se dibuja con sus dos bastidores: las que da
/// `drive` y, si alguno gira más de `SWING` entre dos de ellas, las que da con
/// más muestras ahí, a esas distancias (m desde el inicio). Donde cambia de
/// sentido, el que pasa a ir adelante se pone de una vez en su recorrido, y el de
/// atrás también si parte en marcha atrás: la primera de más va pegada a esa
/// postura, para que la huella llegue hasta ahí.
fn closer(drive: impl Fn(&[f64]) -> Vec<Frame>) -> Vec<Frame> {
    /// A cuántos metros de ella.
    const BESIDE: f64 = 1e-4;
    let frames = drive(&[]);
    let mut also = Vec::new();
    for (k, pair) in frames.windows(2).enumerate() {
        let (a, b) = (&pair[0], &pair[1]);
        let halves = a.halves.iter().zip(&b.halves);
        let swing = halves
            .map(|(a, b)| (b.heading - a.heading).abs())
            .fold(0.0, f64::max);
        let (parts, long) = ((swing / SWING).ceil(), b.s - a.s);
        let placed = a.reverse != b.reverse || k == 0 && b.reverse;
        let first = usize::from(!placed);
        let more = (first..parts as usize).map(|k| long * k as f64 / parts);
        also.extend(more.map(|at| a.s + at.max(BESIDE).min(long)));
    }
    if also.is_empty() {
        return frames;
    }
    drive(&also)
}

/// `run` por las muestras `guides` de un recorrido que parte en `from`, sin
/// dirección delantera con articulación del bastidor (`run_frame_steer`).
fn run_guides(
    vehicle: &Vehicle,
    from: Pose,
    guides: &[Sampled],
    start: Option<&[UnitPose]>,
) -> Vec<Frame> {
    let ratio = vehicle.reverse_rear_ratio();
    let rear_only = vehicle.is_rear_only();
    let wheelbase = vehicle.wheelbase();
    let links = chain(vehicle, wheelbase);
    let initial_reverse = guides.first().and_then(|g| g.reverse);
    let initial_steer = initial_reverse.filter(|_| ratio > 0.0);
    let mut units = match start {
        Some(units) => units.to_vec(),
        None => initial_pose(
            &links,
            from.x,
            from.y,
            from.heading - initial_steer.unwrap_or(0.0),
        ),
    };
    let mut frames = Vec::with_capacity(guides.len());
    let mut steer = 0.0;
    // Los bastidores reales parten con el eje delantero en el inicio, girados
    // respecto de la carrocería como sus ruedas en el cuerpo equivalente.
    let rear_turn = |delta: f64| -(ratio * delta.tan()).atan();
    let mut halves = vehicle.declared_joint().map(|arms| {
        let body = units[0].heading;
        let delta = wrap(from.heading - body);
        Halves::new(arms, (from.x, from.y), body, (delta, rear_turn(delta)))
    });
    for (k, g) in guides.iter().enumerate() {
        if k > 0 {
            steer = match g.reverse {
                Some(delta) => {
                    back_up(&mut units, &links, g.pose, delta, wheelbase, ratio < 0.0);
                    if let Some(h) = &mut halves {
                        h.backward(UnitPose {
                            axle: units[0].axle,
                            heading: units[0].heading + rear_turn(delta),
                        });
                    }
                    delta
                }
                None => {
                    let prev = &guides[k - 1].pose;
                    if let Some(h) = &mut halves {
                        h.forward(g.pose);
                    }
                    if rear_only {
                        on_path(&mut units[0], g.pose, wheelbase);
                        let turned = wrap(g.pose.heading - prev.heading);
                        rear_only_steer(wheelbase, g.s - guides[k - 1].s, turned)
                    } else {
                        let (from, to) = ((prev.x, prev.y), (g.pose.x, g.pose.y));
                        drag(&mut units, &links, from, to, UNTOWED)
                    }
                    .unwrap_or(steer)
                }
            };
        }
        let articulation = units
            .windows(2)
            .map(|w| wrap(w[0].heading - w[1].heading))
            .collect();
        // Avanzando, y al partir, el rumbo del recorrido es el de las ruedas
        // delanteras; en marcha atrás la dirección ya es la de la postura.
        let arrives = if rear_only || (k > 0 && g.reverse.is_some()) {
            steer
        } else {
            wrap(g.pose.heading - units[0].heading)
        };
        frames.push(Frame {
            s: g.s,
            units: units.clone(),
            steer,
            arrives,
            articulation,
            reverse: g.reverse.is_some(),
            halves: halves.as_ref().map_or_else(Vec::new, Halves::poses),
            pivot: g.pivot,
        });
    }
    // La dirección del primer tramo ya está puesta al partir.
    if frames.len() > 1 {
        frames[0].steer = initial_reverse
            .filter(|_| ratio != 0.0)
            .unwrap_or(frames[1].steer);
        if rear_only {
            frames[0].arrives = frames[0].steer;
        }
    }
    frames
}

/// Bajo esta diferencia (rad) de dirección no hay giro en el lugar.
const TURN_EPS: f64 = 1e-12;

/// El giro de las ruedas en el lugar, (de, a) en ángulos de la bicicleta como
/// `Frame::steer`, al empezar el tramo `i` de `segments` de `vehicle`, fuera
/// de los `Segment::Pivot` (que lo dicen ellos): donde la dirección salta sin
/// avanzar. En marcha atrás con dirección solo delantera (sin contrafase ni
/// articulación del bastidor), cada tramo lleva fijo el volante de su curva
/// desde que empieza, y parte con el de antes (`from_steer`): salta en cada
/// clic y en cada cambio de sentido. Con dirección solo trasera, hacia
/// adelante, las ruedas traseras van al ángulo de la curvatura de cada
/// tramo, así que saltan donde la curvatura cambia; al partir, desde derechas
/// (desde posturas dadas, `run` barre de tope a tope). Los demás vehículos y
/// tramos giran mientras avanzan.
fn turn_in_place(vehicle: &Vehicle, segments: &[Segment], i: usize) -> Option<(f64, f64)> {
    let seg = segments.get(i)?;
    let before = i.checked_sub(1).map(|k| &segments[k]);
    if matches!(before, Some(Segment::Pivot { .. })) {
        return None;
    }
    let (from, to) = match *seg {
        Segment::Reverse {
            from_steer,
            rear_ratio: 0.0,
            frame: None,
            ..
        } => (from_steer, reverse_steer(seg)?),
        _ if vehicle.is_rear_only() && !is_reverse(seg) => {
            let held = |s: &Segment| match *s {
                Segment::Straight { .. } => Some(0.0),
                Segment::Arc { radius, sweep } if radius > 0.0 && sweep != 0.0 => {
                    let lock = vehicle.front_steer_limit();
                    Some(
                        (vehicle.wheelbase() / radius)
                            .atan()
                            .copysign(sweep)
                            .clamp(-lock, lock),
                    )
                }
                Segment::Arc { .. } => Some(0.0),
                Segment::Reverse { .. } => reverse_steer(s),
                Segment::Transition { .. } | Segment::Pivot { .. } => None,
            };
            let from = match before {
                Some(prev) => held(prev)?,
                None => 0.0,
            };
            (from, held(seg)?)
        }
        _ => return None,
    };
    ((to - from).abs() > TURN_EPS).then_some((from, to))
}

/// `run` de una máquina de dirección delantera con articulación del bastidor
/// (`FrameSteer`) por las muestras `guides` de un recorrido que parte en
/// `start` con el giro total `psi`. El giro total ψ lleva
/// todo el vehículo: hacia adelante se integra (`FrameSteer::step`) y en
/// marcha atrás lo da su tramo (`FrameSteer::reverse`, en el ángulo
/// equivalente de la muestra). Cada `Frame` lleva los dos bastidores y el
/// cuerpo rígido equivalente, que comparte el eje delantero y gira el ángulo
/// equivalente (`FrameSteer::body`): con él sigue otra trayectoria
/// (`simulate_from`) y se resuelve la siguiente.
fn run_frame_steer(frame: FrameSteer, start: Pose, guides: &[Sampled], mut psi: f64) -> Vec<Frame> {
    let posed = |s: f64, at: Pose, psi: f64| Frame {
        s,
        units: vec![frame.body(at, psi)],
        steer: frame.equivalent(psi),
        arrives: frame.equivalent(psi),
        articulation: Vec::new(),
        reverse: false,
        halves: frame.frames(at, psi).to_vec(),
        pivot: None,
    };
    let mut frames = Vec::with_capacity(guides.len());
    let mut before = (0.0, start);
    for (k, g) in guides.iter().enumerate() {
        let at = if k == 0 {
            start
        } else {
            psi = match g.reverse {
                Some(steer) => frame.total(steer),
                None => {
                    let (from, front) = before;
                    let (turned, switch) = frame.step(front, psi, g.pose);
                    // Donde empieza a doblarse o queda recto, otra postura.
                    if let Some(switch) = switch {
                        let s = from + switch.part * (g.s - from);
                        if s - from > SAME_PLACE && g.s - s > SAME_PLACE {
                            frames.push(posed(s, switch.front, switch.psi));
                        }
                    }
                    turned
                }
            };
            g.pose
        };
        before = (g.s, at);
        frames.push(Frame {
            reverse: g.reverse.is_some(),
            pivot: g.pivot,
            ..posed(g.s, at, psi)
        });
    }
    frames
}

/// Las posturas de las unidades al llegar el centro del eje delantero a cada
/// distancia de `at` (m desde el inicio de `path`, en orden creciente y
/// dentro de él), con el vehículo partiendo en las posturas `start` (como en
/// `simulate_from`) o, sin ellas, alineado: las del último `Frame` de
/// `simulate_from` o `simulate` sobre los primeros `at[i]` metros de `path`,
/// con el mismo paso, pero simulando `path` una sola vez. Sirven para seguir
/// desde ahí con `simulate_from`. Las posturas se buscan por su recorrido
/// (`Frame::s`), así que las de más de cada cúspide no corren los índices; el
/// último trecho se recorre hacia adelante, como en `simulate`, así que `at`
/// debe caer en un tramo de avance (los usa la simulación, que no admite la
/// marcha atrás).
pub fn units_at_from(
    vehicle: &Vehicle,
    path: &Path,
    step: f64,
    start: Option<&[UnitPose]>,
    at: &[f64],
) -> Vec<Vec<UnitPose>> {
    let frames = match start {
        Some(units) => simulate_from(vehicle, path, step, units),
        None => simulate(vehicle, path, step),
    };
    if frames.is_empty() {
        return Vec::new();
    }
    let wheelbase = vehicle.wheelbase();
    let links = chain(vehicle, wheelbase);
    let rear_only = vehicle.is_rear_only();
    let ends = poses_at(path, at);
    if let Some(frame) = vehicle.frame_steer() {
        // El último trecho, con el giro total de la máquina.
        return at
            .iter()
            .zip(ends)
            .map(|(&s, end)| {
                if s <= 0.0 {
                    return frames[0].units.clone();
                }
                let before = frames.partition_point(|f| f.s < s - 1e-9);
                let f = &frames[before.saturating_sub(1).min(frames.len() - 1)];
                let body = f.units[0];
                let tip = body.world_point(wheelbase, 0.0);
                let from = Pose {
                    x: tip.0,
                    y: tip.1,
                    heading: body.heading + f.steer,
                };
                let psi = frame.forward(from, frame.total(f.steer), end);
                vec![frame.body(end, psi)]
            })
            .collect();
    }
    at.iter()
        .zip(ends)
        .map(|(&s, end)| {
            if s <= 0.0 {
                return frames[0].units.clone();
            }
            // Como en `sample`: los primeros `s` metros pasan por las
            // posturas de recorrido menor que `s` y terminan en `s`; se sigue
            // desde la última de ellas.
            let before = frames.partition_point(|f| f.s < s - 1e-9);
            let k = before.saturating_sub(1).min(frames.len() - 1);
            let mut units = frames[k].units.clone();
            if rear_only {
                on_path(&mut units[0], end, wheelbase);
                return units;
            }
            let (sin, cos) = units[0].heading.sin_cos();
            let from = (
                units[0].axle.0 + wheelbase * cos,
                units[0].axle.1 + wheelbase * sin,
            );
            drag(&mut units, &links, from, (end.x, end.y), UNTOWED);
            units
        })
        .collect()
}

/// El paso de `simulate` con el paso pedido `step`.
fn step_size(wheelbase: f64, step: f64) -> f64 {
    let mut h = MAX_STEP.min(wheelbase / 100.0);
    if step.is_finite() && step > 0.0 {
        h = h.min(step);
    }
    h.max(MIN_STEP)
}

/// El rumbo de la unidad que tira de la primera del vehículo, que no tiene.
const UNTOWED: (f64, f64) = (0.0, 0.0);

/// Lleva la cadena `units` tras su punto guía, que avanza en recta de `from` a
/// `to`: el centro del eje delantero o, en marcha atrás, el enganche de la
/// primera unidad, que empuja a las demás. `lead` es el rumbo de la unidad que
/// tira de la primera de la cadena, antes y después del paso (`UNTOWED` si es
/// la primera del vehículo). Devuelve la dirección de la primera de la cadena
/// en el paso (`None` si no se movió).
fn drag(
    units: &mut [UnitPose],
    links: &[Link],
    from: (f64, f64),
    to: (f64, f64),
    lead: (f64, f64),
) -> Option<f64> {
    let (mut from, mut to, mut lead) = (from, to, lead);
    let mut steer = None;
    let mut i = 0;
    while let Some((unit, rest)) = units.get_mut(i..).and_then(<[UnitPose]>::split_first_mut) {
        let link = &links[i];
        let length = link.guide_to_axle;
        // La última de las unidades que mueve este paso: la que tira de la que
        // sigue.
        let mut pulls = i;
        let before = match (&link.rolling, rest.first_mut()) {
            (Rolling::OnReach(reach), Some(trailer)) => {
                pulls = i + 1;
                let before = *trailer;
                reach.follow((unit, trailer), (from, to), length, lead);
                before
            }
            (rolling, _) => {
                let before = *unit;
                let unit_steer = match *rolling {
                    Rolling::Held(angle) => steered_trailer::follow(unit, from, to, length, angle),
                    Rolling::ByArticulation(ratio) => {
                        steered_trailer::follow_by(unit, (from, to), length, lead, |bend| {
                            articulation_steer(ratio, bend)
                        })
                    }
                    Rolling::Straight | Rolling::OnReach(_) => {
                        follow_axle(unit, from, to, link.effective_length, length)
                    }
                };
                if i == 0 {
                    steer = unit_steer;
                }
                before
            }
        };
        let (after, behind) = (units[pulls], links[pulls].hitch_behind);
        lead = (before.heading, after.heading);
        from = hitch(&before, behind);
        to = hitch(&after, behind);
        i = pulls + 1;
    }
    steer
}

/// El ángulo, respecto de su unidad, de unos ejes dirigidos por la articulación
/// (`RearSteering::ByArticulation`): `ratio` veces la articulación `bend`, el
/// rumbo de la unidad que tira respecto del de esta, y al revés que ella.
pub(crate) fn articulation_steer(ratio: f64, bend: f64) -> f64 {
    (-ratio * wrap(bend)).clamp(-MAX_ARTICULATION_STEER, MAX_ARTICULATION_STEER)
}

/// El ángulo de los ejes traseros de la unidad `index` respecto de su
/// carrocería, con las unidades en las posturas `units`: el de mando manual o
/// el que da la articulación; 0 en unos ejes fijos.
pub(crate) fn rear_axle_steer(vehicle: &Vehicle, index: usize, units: &[UnitPose]) -> f64 {
    match (vehicle.units[index].rear_steering, index.checked_sub(1)) {
        (Some(RearSteering::ByArticulation { ratio }), Some(lead)) => {
            articulation_steer(ratio, units[lead].heading - units[index].heading)
        }
        _ => vehicle.units[index].manual_rear_steer(),
    }
}

/// Hacia adelante, con dirección exclusivamente trasera (un vehículo de una
/// sola unidad): la carrocería en la postura `front` del centro del eje
/// delantero, con su rumbo, que es el de la carrocería porque las ruedas
/// delanteras van fijas, y el eje trasero a `wheelbase` detrás, como en la
/// marcha atrás (`back_up`). No se arrastra como una tractriz: la suya
/// mediría 0, y su paso exacto (`follow_axle`) reflejaría la carrocería sobre
/// cada cuerda, así que el error de una cuerda que cruza un cambio de
/// curvatura cambiaría de signo en cada paso sin apagarse.
fn on_path(lead: &mut UnitPose, front: Pose, wheelbase: f64) {
    // El mismo rumbo, sin reducir a ±π, que la carrocería ya tenía.
    let heading = lead.heading + wrap(front.heading - lead.heading);
    let (s, c) = heading.sin_cos();
    *lead = UnitPose {
        axle: (front.x - wheelbase * c, front.y - wheelbase * s),
        heading,
    };
}

/// Marcha atrás hasta la postura `front` del centro del eje delantero (rumbo
/// de avance de sus ruedas, carrocería + `delta`): la primera unidad va
/// rígida, con su eje trasero a `wheelbase` detrás de `front`, y su enganche
/// empuja a las arrastradas con la misma tractriz que hacia adelante.
fn back_up(
    units: &mut [UnitPose],
    links: &[Link],
    front: Pose,
    delta: f64,
    wheelbase: f64,
    rear_only: bool,
) {
    let lead = &mut units[0];
    // El mismo rumbo, sin reducir a ±π, que la carrocería ya tenía. Con
    // dirección exclusivamente trasera, `front.heading` ya es el de la carrocería.
    let front_offset = if rear_only { 0.0 } else { delta };
    let body = lead.heading + wrap(front.heading - front_offset - lead.heading);
    let headings = (lead.heading, body);
    let hitch_before = hitch(lead, links[0].hitch_behind);
    let (s, c) = body.sin_cos();
    *lead = UnitPose {
        axle: (front.x - wheelbase * c, front.y - wheelbase * s),
        heading: body,
    };
    let hitch_after = hitch(lead, links[0].hitch_behind);
    let (towed, links) = (&mut units[1..], &links[1..]);
    drag(towed, links, hitch_before, hitch_after, headings);
}

/// La dirección δ con que parte el clic siguiente, tras `segments`, los de un
/// clic resuelto desde `at` con δ = `steer`, sea cual sea su modo: la que deja
/// el arrastre (`lead_steer_after`), sin pasar del tope del volante de
/// `vehicle` (la rueda no gira más que su tope).
pub fn steer_after(vehicle: &Vehicle, at: Pose, steer: f64, segments: &[Segment]) -> f64 {
    let limit = vehicle.front_steer_limit();
    if let Some(frame) = vehicle.frame_steer() {
        return frame_steer_after(frame, at, steer, segments).clamp(-limit, limit);
    }
    if vehicle.is_rear_only() {
        let raw = match segments.last() {
            None => steer,
            Some(Segment::Straight { .. }) => 0.0,
            Some(Segment::Arc { radius, sweep }) => {
                if *radius > 0.0 && *sweep != 0.0 {
                    (sweep.signum() * vehicle.wheelbase() / radius).atan()
                } else {
                    0.0
                }
            }
            Some(Segment::Transition { to_steer, .. } | Segment::Pivot { to_steer, .. }) => {
                *to_steer
            }
            Some(seg @ Segment::Reverse { .. }) => crate::path::reverse_steer(seg).unwrap_or(0.0),
        };
        return raw.clamp(-limit, limit);
    }
    lead_steer_after(vehicle.steering_wheelbase(), at, steer, segments).clamp(-limit, limit)
}

/// `steer_after` de una máquina de dirección delantera con articulación: el
/// ángulo equivalente del giro total con que termina `segments`, recorridos
/// desde `start` con el ángulo equivalente `steer`, con las mismas posturas que
/// `simulate`.
fn frame_steer_after(frame: FrameSteer, start: Pose, steer: f64, segments: &[Segment]) -> f64 {
    let h = MAX_STEP.min(frame.wheelbase() / 100.0).max(MIN_STEP);
    let path = Path {
        start,
        segments: segments.to_vec(),
    };
    let psi = frame.total(steer);
    let frames = closer(|also| {
        let guides = sample_runs_turning(&path, h, Some(also), |_| None);
        run_frame_steer(frame, start, &guides, psi)
    });
    frames.last().map_or(steer, |f| f.steer)
}

/// Ángulo de dirección δ de la primera unidad al final de `segments`, partiendo
/// en `start` con la carrocería en rumbo `start.heading − start_steer`.
///
/// Es `wrap(rumbo final del centro del eje delantero − rumbo final de la
/// carrocería)`; la carrocería se lleva con el mismo `follow` y el mismo paso
/// que `simulate`.
pub fn lead_steer_after(
    wheelbase: f64,
    start: Pose,
    start_steer: f64,
    segments: &[Segment],
) -> f64 {
    let h = MAX_STEP.min(wheelbase / 100.0).max(MIN_STEP);
    let path = Path {
        start,
        segments: segments.to_vec(),
    };
    let body = start.heading - start_steer;
    let (s, c) = body.sin_cos();
    let mut unit = UnitPose {
        axle: (start.x - wheelbase * c, start.y - wheelbase * s),
        heading: body,
    };
    let guides = sample_runs(&path, h);
    for w in guides.windows(2) {
        let (from, to) = (w[0].pose, w[1].pose);
        match w[1].reverse {
            Some(delta) => back_up(
                std::slice::from_mut(&mut unit),
                &LEAD,
                to,
                delta,
                wheelbase,
                false,
            ),
            None => {
                follow(&mut unit, (from.x, from.y), (to.x, to.y), wheelbase);
            }
        }
    }
    wrap(end_pose(start, segments).heading - unit.heading)
}

/// Ángulo de dirección δ de la primera unidad en cada postura de `guides`
/// (centro del eje delantero, rumbo de avance): la carrocería parte alineada
/// con la primera (δ = 0 ahí) y el centro del eje delantero la arrastra en
/// recta de una postura a la siguiente, con el mismo `follow` que `simulate`.
pub(crate) fn lead_steers(wheelbase: f64, guides: &[Pose]) -> Vec<f64> {
    let Some(first) = guides.first() else {
        return Vec::new();
    };
    let (s, c) = first.heading.sin_cos();
    let mut unit = UnitPose {
        axle: (first.x - wheelbase * c, first.y - wheelbase * s),
        heading: first.heading,
    };
    let mut out = Vec::with_capacity(guides.len());
    out.push(0.0);
    for w in guides.windows(2) {
        follow(&mut unit, (w[0].x, w[0].y), (w[1].x, w[1].y), wheelbase);
        out.push(wrap(w[1].heading - unit.heading));
    }
    out
}

/// Consigna de giro equivalente (> 0 a la izquierda) en cada postura de
/// `guides` para un vehículo de dirección exclusivamente trasera.
pub(crate) fn rear_only_steers(wheelbase: f64, guides: &[Pose]) -> Vec<f64> {
    if guides.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(guides.len());
    out.push(0.0);
    for w in guides.windows(2) {
        let chord = (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
        let turned = wrap(w[1].heading - w[0].heading);
        let steer = if chord > 0.0 {
            (2.0 * wheelbase * (turned * 0.5).sin()).atan2(chord)
        } else {
            0.0
        };
        out.push(steer);
    }
    out
}

/// Recorrido (m) bajo el cual un paso es demasiado corto para medir cuánto
/// gira (`rear_only_steer`). El último paso de un tramo puede medir apenas
/// nanómetros, y su giro, la diferencia de dos rumbos, queda entonces en el
/// redondeo.
const MIN_TURN_TRAVEL: f64 = 1e-6;

/// Consigna de giro equivalente (> 0 a la izquierda) de un vehículo de
/// dirección exclusivamente trasera, de batalla `wheelbase`, en un paso en que
/// el centro de su eje delantero recorre `travel` metros del recorrido y gira
/// `turned`: la del arco de curvatura constante que gira lo mismo en el mismo
/// largo, tan δ = L · giro / largo. En un arco es exacta, y en un paso que
/// cruza un cambio de curvatura es la de la curvatura media del paso, que
/// nunca pasa de la del arco más cerrado. Solo resta recorridos y rumbos, no
/// coordenadas, así que es igual de exacta lejos del origen, donde una
/// coordenada vale apenas al nanómetro. `None` en un paso de menos de
/// `MIN_TURN_TRAVEL`: sigue la consigna del paso anterior.
fn rear_only_steer(wheelbase: f64, travel: f64, turned: f64) -> Option<f64> {
    (travel >= MIN_TURN_TRAVEL).then(|| (wheelbase * turned / travel).atan())
}

/// La unión de una primera unidad sola (`lead_steer_after`): su enganche no cuenta.
const LEAD: [Link; 1] = [Link {
    guide_to_axle: 0.0,
    effective_length: 0.0,
    rolling: Rolling::Straight,
    hitch_behind: 0.0,
}];

/// Una unión por unidad, de adelante hacia atrás. `validate` ya exige el
/// enganche de toda unidad que arrastra y la distancia de toda unidad arrastrada.
fn chain(vehicle: &Vehicle, wheelbase: f64) -> Vec<Link> {
    let last = vehicle.units.len() - 1;
    vehicle
        .units
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let guide_to_axle = if i == 0 {
                wheelbase
            } else {
                u.towed_from_hitch.expect("validated: towed_from_hitch")
            };
            Link {
                guide_to_axle,
                effective_length: if i == 0 {
                    vehicle.steering_wheelbase()
                } else {
                    guide_to_axle
                },
                rolling: match u.rear_steering {
                    Some(RearSteering::Manual { angle, .. }) if angle != 0.0 => {
                        Rolling::Held(angle)
                    }
                    Some(RearSteering::ByArticulation { ratio }) => Rolling::ByArticulation(ratio),
                    Some(RearSteering::Reach { hitch }) => {
                        Rolling::OnReach(Reach::new(hitch, &vehicle.units[i + 1]))
                    }
                    _ => Rolling::Straight,
                },
                hitch_behind: if i < last {
                    u.hitch_from_rear_axle
                        .expect("validated: hitch_from_rear_axle")
                } else {
                    0.0
                },
            }
        })
        .collect()
}

/// Vehículo recto detrás del punto guía (x, y), todo con el rumbo `heading`.
fn initial_pose(links: &[Link], x: f64, y: f64, heading: f64) -> Vec<UnitPose> {
    let (s, c) = heading.sin_cos();
    let mut guide = (x, y);
    links
        .iter()
        .map(|link| {
            let unit = UnitPose {
                axle: (
                    guide.0 - link.guide_to_axle * c,
                    guide.1 - link.guide_to_axle * s,
                ),
                heading,
            };
            guide = hitch(&unit, link.hitch_behind);
            unit
        })
        .collect()
}

/// Enganche a `behind` metros detrás del eje trasero, sobre el rumbo de la unidad.
fn hitch(unit: &UnitPose, behind: f64) -> (f64, f64) {
    let (s, c) = unit.heading.sin_cos();
    (unit.axle.0 - behind * c, unit.axle.1 - behind * s)
}

/// Lleva la unidad tras su punto guía, que avanza en recta de `from` a `to`.
///
/// Solución exacta de un paso con dirección constante: el eje trasero recorre
/// un arco tangente a la carrocería y termina a `l` del punto guía. El ángulo
/// girado es `2·atan(sen α / (2L/S − cos α))`, con `S` la cuerda y `α` el ángulo
/// entre la cuerda y la línea guía→eje. Aquí se usa `ψ = π − α`, el ángulo de
/// la cuerda respecto del rumbo (eje→guía), con signo: sen α = sen ψ y
/// cos α = −cos ψ. Devuelve la dirección de la bicicleta en el paso, `ψ − giro/2`
/// (la cuerda del punto guía va a medio giro), o `None` si el guía no se movió.
pub(crate) fn follow(unit: &mut UnitPose, from: (f64, f64), to: (f64, f64), l: f64) -> Option<f64> {
    follow_axle(unit, from, to, l, l)
}

/// Con tan(δ trasera) = −k tan(δ delantera), el punto a L/(1+k) detrás
/// del eje delantero avanza según el rumbo de la carrocería. Se integra su
/// tractriz y se coloca el eje físico a la batalla declarada. La tractriz
/// mide más de 0: con 0 (dirección exclusivamente trasera) el paso giraría
/// la carrocería 2ψ, reflejándola sobre la cuerda, y un error no se apagaría
/// nunca; esa carrocería va sobre el recorrido (`on_path`).
fn follow_axle(
    unit: &mut UnitPose,
    from: (f64, f64),
    to: (f64, f64),
    effective: f64,
    physical: f64,
) -> Option<f64> {
    debug_assert!(
        effective > 0.0,
        "follow_axle: tractriz de largo {effective}"
    );
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let chord = dx.hypot(dy);
    let steer = if chord > 0.0 {
        let (s, c) = unit.heading.sin_cos();
        let psi = (c * dy - s * dx).atan2(c * dx + s * dy);
        let turned = 2.0 * (chord * psi.sin()).atan2(2.0 * effective + chord * psi.cos());
        unit.heading += turned;
        Some(psi - turned / 2.0)
    } else {
        None
    };
    let (s, c) = unit.heading.sin_cos();
    unit.axle = (to.0 - physical * c, to.1 - physical * s);
    steer
}

/// Ángulo reducido a (−π, π].
pub(crate) fn wrap(a: f64) -> f64 {
    if a > -PI && a <= PI {
        a
    } else {
        PI - (PI - a).rem_euclid(2.0 * PI)
    }
}
