//! Recorrido del centro del eje delantero a partir de clics: rectos y arcos tangentes.
//! Rumbo en radianes, contrario a las agujas del reloj desde +X.
//!
//! En marcha atrás (`Segment::Reverse`) el punto guía es el centro del eje
//! trasero de la primera unidad: el vehículo que retrocede es estable si se
//! lo conduce por su eje trasero. El eje delantero va rígido delante de él.

use serde::{Deserialize, Serialize};

use crate::frame_steer::FrameSteer;
use crate::vehicle::Vehicle;

/// Clics a menos de esta distancia (m) del punto actual no se pueden conducir.
const MIN_CLICK_DISTANCE: f64 = 0.01;
/// Bajo esta diferencia (rad) entre la dirección con que llega el vehículo y
/// la del clic siguiente no hay giro detenido (`Segment::Pivot`), y el tramo
/// es el arco exacto hasta el clic desde la postura de llegada. Es mucho más
/// que el redondeo de la dirección que deja el arrastre
/// (`kinematics::steer_after`) lejos del origen, en las coordenadas de un
/// plano (5e-12 rad en un arco a 35 km y 6 400 km del origen): un clic sobre
/// la prolongación del mismo arco no gira detenido. Un giro menor mueve un
/// punto a 1 m de su centro menos de una milésima de milímetro.
const STEER_EPS: f64 = 1e-6;
/// Un clic a esta distancia (m) de la línea del rumbo, o menos, da un recto en `solve_tangent`.
const STRAIGHT_TOLERANCE: f64 = 0.001;
/// Bajo este ángulo (rad) respecto del rumbo, el clic da un recto.
const STRAIGHT_ANGLE: f64 = std::f64::consts::PI / 180.0;

/// Motivo con que se rechaza un clic repetido o a menos de 1 cm.
pub const TOO_CLOSE: &str = "click too close";
/// Motivo con que se rechaza un clic detrás del vehículo o a más de 90° de su rumbo.
pub const BEHIND: &str = "click behind the vehicle";
/// Motivo con que `solve_tangent` rechaza un clic dentro del círculo de giro.
pub const INSIDE_CIRCLE: &str = "inside the minimum turning circle";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Segment {
    Straight {
        length: f64,
    },
    /// `radius` > 0; `sweep` con signo, > 0 gira a la izquierda.
    Arc {
        radius: f64,
        sweep: f64,
    },
    /// Tramo en que el ángulo de dirección δ va lineal de `from_steer` a
    /// `to_steer` a lo largo de `length` metros de recorrido del centro del eje
    /// delantero. El rumbo de `Pose` es el de avance de ese eje; la carrocería
    /// tiene rumbo `heading − from_steer` al empezar.
    Transition {
        length: f64,
        from_steer: f64,
        to_steer: f64,
        wheelbase: f64,
    },
    /// En retroceso, la longitud y la curvatura corresponden a la trayectoria
    /// del eje trasero físico, y la batalla une los dos ejes físicos.
    /// Al partir, el rumbo de la carrocería es el de la guía delantera menos from_steer.
    Reverse {
        length: f64,
        curvature: f64,
        wheelbase: f64,
        from_steer: f64,
        /// Cociente positivo entre tangentes de los ángulos en contrafase, o cero en dirección delantera.
        #[serde(default, skip_serializing_if = "is_zero")]
        rear_ratio: f64,
        /// Con dirección delantera y articulación del bastidor, sus medidas:
        /// la curvatura es la del centro del tándem, `from_steer` es el ángulo
        /// equivalente (`FrameSteer::equivalent`) y el bastidor se dobla como
        /// dice `FrameSteer::reverse`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frame: Option<FrameSteer>,
    },
    /// El vehículo detenido gira el volante en su lugar (el clic Libre,
    /// `stop_and_steer`): la dirección de la bicicleta pasa de `from_steer` a
    /// `to_steer` sin avanzar. No tiene largo y la carrocería no se mueve. El
    /// rumbo de avance del centro del eje delantero cambia en `turn`: en
    /// `to_steer − from_steer` cuando giran las ruedas delanteras, y en nada
    /// con dirección solo trasera, cuyas ruedas delanteras van fijas.
    Pivot {
        from_steer: f64,
        to_steer: f64,
        turn: f64,
    },
}

/// Marca en `Segment::Reverse::rear_ratio` que el vehículo gira solo con su eje trasero.
pub(crate) const REAR_ONLY_RATIO: f64 = -1.0;

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Click {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Path {
    pub start: Pose,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Solved {
    /// Tramos que llegan exactamente al clic.
    Segments(Vec<Segment>),
    /// El arco pedido era más cerrado que el mínimo: un solo arco de radio mínimo,
    /// con el mismo barrido; `miss` es la distancia del final real al clic.
    Clamped {
        segments: Vec<Segment>,
        miss: f64,
    },
    Rejected(&'static str),
}

pub fn solve_click(at: Pose, click: Click, min_radius: f64) -> Solved {
    if !(min_radius.is_finite() && min_radius > 0.0) {
        return Solved::Rejected("invalid minimum radius");
    }
    let dx = click.x - at.x;
    let dy = click.y - at.y;
    let d = dx.hypot(dy);
    if !(d.is_finite() && at.heading.is_finite()) {
        return Solved::Rejected("non-finite input");
    }
    if d < MIN_CLICK_DISTANCE {
        return Solved::Rejected(TOO_CLOSE);
    }
    let (sin_h, cos_h) = at.heading.sin_cos();
    let ahead = dx * cos_h + dy * sin_h;
    let left = -dx * sin_h + dy * cos_h;
    let theta = left.atan2(ahead);
    if theta.abs() < STRAIGHT_ANGLE {
        if ahead <= MIN_CLICK_DISTANCE {
            return Solved::Rejected(TOO_CLOSE);
        }
        return Solved::Segments(vec![Segment::Straight { length: ahead }]);
    }
    if theta.abs() > std::f64::consts::FRAC_PI_2 {
        return Solved::Rejected(BEHIND);
    }
    // 1 grado <= |theta| <= 90 grados, así que sen(|theta|) > 0.
    let radius = d / (2.0 * theta.abs().sin());
    let sweep = 2.0 * theta;
    if !(radius.is_finite() && sweep.is_finite()) {
        return Solved::Rejected("non-finite arc");
    }
    if radius >= min_radius {
        return Solved::Segments(vec![Segment::Arc { radius, sweep }]);
    }
    let segments = vec![Segment::Arc {
        radius: min_radius,
        sweep,
    }];
    let end = end_pose(at, &segments);
    let miss = (end.x - click.x).hypot(end.y - click.y);
    if !miss.is_finite() {
        return Solved::Rejected("non-finite arc");
    }
    Solved::Clamped { segments, miss }
}

/// Arco tangente que pasa por el clic, o un recto si el clic está a menos de
/// 1 mm de la línea del rumbo: todo clic aceptado termina en el punto. Un
/// clic que pide un radio menor que `min_radius` queda dentro del círculo de
/// giro mínimo de su lado y no se alcanza avanzando sin dar una vuelta: se
/// rechaza. Los demás rechazos son los de `solve_click`. Nunca da `Clamped`.
pub fn solve_tangent(at: Pose, click: Click, min_radius: f64) -> Solved {
    // Rechazos de `solve_click` (radio no válido, detrás, demasiado cerca).
    if let Solved::Rejected(why) = solve_click(at, click, min_radius) {
        return Solved::Rejected(why);
    }
    let (sin_h, cos_h) = at.heading.sin_cos();
    let (dx, dy) = (click.x - at.x, click.y - at.y);
    let ahead = dx * cos_h + dy * sin_h;
    let left = -dx * sin_h + dy * cos_h;
    if left.abs() <= STRAIGHT_TOLERANCE {
        return Solved::Segments(vec![Segment::Straight { length: ahead }]);
    }
    let theta = left.atan2(ahead);
    let radius = dx.hypot(dy) / (2.0 * theta.abs().sin());
    // 1e-9 m de holgura: un radio igual al mínimo salvo por redondeo (por
    // ejemplo un giro de 90° exacto) es el arco de radio mínimo, no un rechazo.
    if !(radius.is_finite() && radius >= min_radius - 1e-9) {
        return Solved::Rejected(INSIDE_CIRCLE);
    }
    Solved::Segments(vec![Segment::Arc {
        radius,
        sweep: 2.0 * theta,
    }])
}

/// Muestras del punto de encuentro de los dos arcos en `solve_arrival`.
const ARRIVAL_SAMPLES: usize = 64;
/// Pasos de sección áurea con que se afina ese punto.
const ARRIVAL_REFINES: usize = 48;
/// Bisecciones del rumbo de llegada en `solve_waypoint`.
const HEADING_BISECTIONS: usize = 52;

/// Ángulo reducido a (−π, π].
fn wrap_angle(a: f64) -> f64 {
    let turn = std::f64::consts::TAU;
    let r = a.rem_euclid(turn);
    if r > std::f64::consts::PI {
        r - turn
    } else {
        r
    }
}

/// Radio (m) sobre el cual un arco casi recto se escribe como un recto (y,
/// si hace falta, un arco de este radio; ver `exact_arc`): con un radio
/// mayor, `end_pose` no ubicaría su final con precisión, porque resta senos
/// casi iguales y multiplica la diferencia por el radio.
pub(crate) const EXACT_RADIUS: f64 = 1e5;

/// El arco tangente desde `at`, con su rumbo, que termina exactamente en
/// `click` aunque sea casi recto: un solo arco si su radio no pasa de
/// `EXACT_RADIUS`; si pasa, un recto y después el arco tangente de ese radio,
/// que termina en el punto con la precisión de un arco de 100 km; un recto si
/// el punto está en la línea del rumbo. `None` si el punto no queda adelante.
pub(crate) fn exact_arc(at: Pose, click: Click) -> Option<Vec<Segment>> {
    let (sin_h, cos_h) = at.heading.sin_cos();
    let (dx, dy) = (click.x - at.x, click.y - at.y);
    let ahead = dx * cos_h + dy * sin_h;
    let left = -dx * sin_h + dy * cos_h;
    if !(ahead > 0.0 && left.is_finite()) {
        return None;
    }
    if left == 0.0 {
        return Some(vec![Segment::Straight { length: ahead }]);
    }
    let arc = |forward: f64| Segment::Arc {
        radius: (forward * forward + left * left) / (2.0 * left.abs()),
        sweep: 2.0 * left.atan2(forward),
    };
    let full = (ahead * ahead + left * left) / (2.0 * left.abs());
    let split = (2.0 * left.abs() * EXACT_RADIUS - left * left).sqrt();
    if full <= EXACT_RADIUS || split.is_nan() || split >= ahead {
        return Some(vec![arc(ahead)]);
    }
    Some(vec![
        Segment::Straight {
            length: ahead - split,
        },
        arc(split),
    ])
}

/// Uno o dos arcos tangentes entre sí (cada uno, o un recto) que van de
/// `at` a `click` y llegan con el rumbo `heading`: una S si la llegada pide
/// cambiar de lado. Ninguno tiene radio menor que `min_radius`, y en una S
/// la media armónica de los dos radios no es menor que `reversal`: allí la
/// curvatura salta de un lado al otro en la suma de las dos, y con ella las
/// ruedas no giran más rápido por metro que 2 / `reversal` (ver
/// `FreeSteer::reversal_radius`; 0 no pone ese límite). De todos los que lo
/// cumplen, el que más holgura deja. Si ninguno, se rechaza
/// (`INSIDE_CIRCLE`); los demás rechazos son los de `solve_click`. Nunca da
/// `Clamped`.
pub fn solve_arrival(
    at: Pose,
    click: Click,
    heading: f64,
    min_radius: f64,
    reversal: f64,
) -> Solved {
    if let Solved::Rejected(why) = solve_click(at, click, min_radius) {
        return Solved::Rejected(why);
    }
    match biarc(at, click, heading, min_radius, reversal) {
        Some((segments, radius)) if radius >= min_radius - 1e-9 => Solved::Segments(segments),
        _ => Solved::Rejected(INSIDE_CIRCLE),
    }
}

/// Los dos arcos de `solve_arrival` y su holgura: su menor radio (infinito
/// si son rectos) y, en una S, su media armónica llevada a la escala de
/// `min_radius` (multiplicada por `min_radius` / `reversal`), así que la
/// holgura no es menor que `min_radius` si y solo si cumplen los dos límites;
/// `None` si no hay. Las tangentes de partida y de llegada y la del encuentro
/// forman dos triángulos isósceles de lados d1 y d2 (el arco tangente a dos
/// rectas a igual distancia de su cruce): por cada d1 hay un d2, y d1 se
/// elige por la mayor holgura.
fn biarc(
    at: Pose,
    click: Click,
    heading: f64,
    min_radius: f64,
    reversal: f64,
) -> Option<(Vec<Segment>, f64)> {
    let chord = (click.x - at.x).hypot(click.y - at.y);
    if !(chord.is_finite() && chord >= MIN_CLICK_DISTANCE && heading.is_finite()) {
        return None;
    }
    let from = (at.heading.cos(), at.heading.sin());
    let to = (heading.cos(), heading.sin());
    // Un límite de la S no más estricto que el del radio no cuenta.
    let scale = if reversal > min_radius {
        min_radius / reversal
    } else {
        f64::INFINITY
    };
    // d1 = chord · u / (1 − u), con u en (0, 1).
    let shape = |u: f64| biarc_shape(at, click, from, to, chord * u / (1.0 - u), scale);
    let score = |u: f64| shape(u).map_or(f64::NEG_INFINITY, |(_, r)| r);
    let width = 1.0 / ARRIVAL_SAMPLES as f64;
    let (mut best, mut best_score) = (f64::NAN, f64::NEG_INFINITY);
    for k in 0..ARRIVAL_SAMPLES {
        let u = (k as f64 + 0.5) * width;
        let s = score(u);
        if s > best_score {
            (best, best_score) = (u, s);
        }
    }
    if best_score == f64::NEG_INFINITY {
        return None;
    }
    // Sección áurea alrededor de la mejor muestra.
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = ((best - width).max(1e-12), (best + width).min(1.0 - 1e-12));
    let (mut c, mut d) = (b - ratio * (b - a), a + ratio * (b - a));
    let (mut sc, mut sd) = (score(c), score(d));
    for _ in 0..ARRIVAL_REFINES {
        if sc >= sd {
            (b, d, sd) = (d, c, sc);
            c = b - ratio * (b - a);
            sc = score(c);
        } else {
            (a, c, sc) = (c, d, sd);
            d = a + ratio * (b - a);
            sd = score(d);
        }
    }
    let refined = if sc >= sd { c } else { d };
    let u = if score(refined) >= best_score {
        refined
    } else {
        best
    };
    shape(u)
}

/// Los arcos de `biarc` con la tangente de partida `from`, la de llegada
/// `to` y el primer lado d1, y su holgura, con la media armónica de una S
/// multiplicada por `scale`; `None` si no forman dos arcos hacia adelante.
fn biarc_shape(
    at: Pose,
    click: Click,
    from: (f64, f64),
    to: (f64, f64),
    d1: f64,
    scale: f64,
) -> Option<(Vec<Segment>, f64)> {
    let (vx, vy) = (click.x - at.x, click.y - at.y);
    let along_from = vx * from.0 + vy * from.1;
    let along_to = vx * to.0 + vy * to.1;
    let cos = from.0 * to.0 + from.1 * to.1;
    // |v − d1·from − d2·to| = d1 + d2, despejado d2.
    let d2 =
        (vx * vx + vy * vy - 2.0 * d1 * along_from) / (2.0 * along_to + 2.0 * d1 * (1.0 - cos));
    if !(d1 > 0.0 && d2 > 0.0 && d1.is_finite() && d2.is_finite()) {
        return None;
    }
    let q1 = (at.x + d1 * from.0, at.y + d1 * from.1);
    let q2 = (click.x - d2 * to.0, click.y - d2 * to.1);
    let (wx, wy) = (q2.0 - q1.0, q2.1 - q1.1);
    let w = wx.hypot(wy);
    if !(w > 0.0 && w.is_finite()) {
        return None;
    }
    let joint_dir = (wx / w, wy / w);
    let joint = (q1.0 + d1 * joint_dir.0, q1.1 + d1 * joint_dir.1);
    let (first, r1) = arc_between((at.x, at.y), from, joint, joint_dir)?;
    let (second, r2) = arc_between(joint, joint_dir, (click.x, click.y), to)?;
    // Un tramo casi recto (de radio sobre `NEARLY_STRAIGHT`, típico cuando la
    // mejor S es un recto y un arco) es el par exacto de un recto y un arco
    // entre las dos tangentes, que llega al clic y con su rumbo.
    let segments: Vec<Segment> = if first.is_some() && r1 > NEARLY_STRAIGHT {
        straight_and_arc(at, click, from, to, true)?
    } else if second.is_some() && r2 > NEARLY_STRAIGHT {
        straight_and_arc(at, click, from, to, false)?
    } else {
        first.into_iter().chain(second).collect()
    };
    let room = room_of(&segments, scale);
    Some((segments, room))
}

/// Radio (m) sobre el cual un tramo de `biarc` es casi recto y se escribe
/// con `straight_and_arc`: hasta él, `end_pose` ubica el final de un arco a
/// unos 4e-8 m (resta senos casi iguales y multiplica la diferencia por el
/// radio); más allá, no.
const NEARLY_STRAIGHT: f64 = 1e8;

/// Los dos tramos de `biarc` cuando uno es recto: con `straight_first`, un
/// recto desde `at` por la tangente `from` y un arco que llega a `click` con
/// la tangente `to`; si no, un arco desde `at` que deja la tangente `to` y un
/// recto hasta `click`. Las rectas de las dos tangentes se cruzan en Q y el
/// arco es tangente a las dos a igual distancia de Q, así que llega exacto al
/// clic y con el rumbo de `to`. `None` si no hay tal par: tangentes
/// paralelas, Q detrás de un punto, sin largo para el recto o un arco casi
/// recto.
fn straight_and_arc(
    at: Pose,
    click: Click,
    from: (f64, f64),
    to: (f64, f64),
    straight_first: bool,
) -> Option<Vec<Segment>> {
    let (vx, vy) = (click.x - at.x, click.y - at.y);
    // at + a·from = click − b·to, es decir a·from + b·to = v.
    let cross = from.0 * to.1 - from.1 * to.0;
    if cross.abs() < 1e-12 {
        return None;
    }
    let a = (vx * to.1 - vy * to.0) / cross;
    let b = (from.0 * vy - from.1 * vx) / cross;
    let turn = cross.atan2(from.0 * to.0 + from.1 * to.1);
    let (tangent, straight) = if straight_first {
        (b, a - b)
    } else {
        (a, b - a)
    };
    if !(a > 0.0 && b > 0.0 && straight >= 0.0 && turn.abs() < std::f64::consts::PI - 1e-9) {
        return None;
    }
    let radius = tangent / (turn / 2.0).tan().abs();
    if !(radius.is_finite() && radius <= NEARLY_STRAIGHT) {
        return None;
    }
    let arc = Segment::Arc {
        radius,
        sweep: turn,
    };
    let line = (straight > 0.0).then_some(Segment::Straight { length: straight });
    Some(if straight_first {
        line.into_iter().chain([arc]).collect()
    } else {
        std::iter::once(arc).chain(line).collect()
    })
}

/// La holgura de `segments` (ver `biarc`): su menor radio de arco y, donde
/// dos arcos seguidos giran a lados contrarios, su media armónica
/// multiplicada por `scale`.
fn room_of(segments: &[Segment], scale: f64) -> f64 {
    let arc = |s: &Segment| match *s {
        Segment::Arc { radius, sweep } => Some((radius, sweep)),
        _ => None,
    };
    let mut room = segments
        .iter()
        .filter_map(arc)
        .map(|(r, _)| r)
        .fold(f64::INFINITY, f64::min);
    if scale.is_finite() {
        for pair in segments.windows(2) {
            if let (Some((a, sa)), Some((b, sb))) = (arc(&pair[0]), arc(&pair[1])) {
                if sa * sb < 0.0 {
                    room = room.min(scale * 2.0 / (1.0 / a + 1.0 / b));
                }
            }
        }
    }
    room
}

/// El arco (o recto) que sale de `start` con la tangente `from` y llega a
/// `end` con la tangente `to`, que las dos rectas tangentes hacen isósceles,
/// y su radio; ninguno, si no tiene largo. `None` si da media vuelta o más.
fn arc_between(
    start: (f64, f64),
    from: (f64, f64),
    end: (f64, f64),
    to: (f64, f64),
) -> Option<(Option<Segment>, f64)> {
    let chord = (end.0 - start.0).hypot(end.1 - start.1);
    let turn = (from.0 * to.1 - from.1 * to.0).atan2(from.0 * to.0 + from.1 * to.1);
    if !(chord.is_finite() && turn.is_finite()) || turn.abs() >= std::f64::consts::PI - 1e-9 {
        return None;
    }
    if chord <= 1e-12 {
        return (turn.abs() <= 1e-12).then_some((None, f64::INFINITY));
    }
    if turn.abs() <= 1e-12 {
        return Some((Some(Segment::Straight { length: chord }), f64::INFINITY));
    }
    let radius = chord / (2.0 * (turn / 2.0).sin().abs());
    Some((
        Some(Segment::Arc {
            radius,
            sweep: turn,
        }),
        radius,
    ))
}

/// Un clic Libre resuelto cuando ya se conoce el clic siguiente, `next`:
/// llega a `click` con el rumbo más cercano a la tangente del punto (la
/// dirección de `at` a `next`, como en una curva de Catmull-Rom) entre los
/// que cumplen dos cosas: uno o dos arcos de radio no menor que
/// `min_radius` lo dan (`solve_arrival`), y desde ahí el arco tangente de
/// radio no menor que `next_radius` llega a `next` (`solve_tangent`); en una
/// S, con la media armónica de sus radios no menor que `reversal` (ver
/// `solve_arrival`). Solo
/// se toma si desde él el arco hacia `next` gira menos que desde la llegada
/// del arco tangente (o si desde esa llegada no se alcanza): tras una curva,
/// un clic justo adelante sigue en recto, sin una S. Si no, el arco tangente
/// hasta `click` (`solve_tangent`). Pasa siempre por `click`. Nunca da
/// `Clamped`.
pub fn solve_waypoint(
    at: Pose,
    click: Click,
    next: Click,
    min_radius: f64,
    next_radius: f64,
    reversal: f64,
) -> Solved {
    let plain = solve_tangent(at, click, min_radius);
    let Solved::Segments(tangent) = &plain else {
        return plain;
    };
    let arrival = end_pose(at, tangent);
    // Los rumbos en el clic desde los que el arco tangente llega a `next`:
    // a no más de asen(d / 2R) (ni de 90°) del rumbo hacia él. Todos los
    // rumbos se miden cerca de ese, el centro de los que lo alcanzan: así el
    // pedido y la llegada caen en la misma vuelta que ellos.
    let (dx, dy) = (next.x - click.x, next.y - click.y);
    let d = dx.hypot(dy);
    let bearing = dy.atan2(dx);
    let near = |angle: f64| bearing + wrap_angle(angle - bearing);
    let want = near((next.y - at.y).atan2(next.x - at.x));
    let arrived = near(arrival.heading);
    if !(d.is_finite() && d >= MIN_CLICK_DISTANCE && want.is_finite() && arrived.is_finite()) {
        return plain;
    }
    let half = (d / (2.0 * next_radius))
        .min(1.0)
        .asin()
        .min(std::f64::consts::FRAC_PI_2);
    let target = want.clamp(bearing - half, bearing + half);
    let goes_on = |end: Pose| matches!(solve_tangent(end, next, next_radius), Solved::Segments(_));
    let reach = |heading: f64| match solve_arrival(at, click, heading, min_radius, reversal) {
        Solved::Segments(s) if goes_on(end_pose(at, &s)) => Some(s),
        _ => None,
    };
    // Cuánto gira el arco hacia `next` desde `end`, si lo alcanza.
    let turn = |end: Pose| match solve_tangent(end, next, next_radius) {
        Solved::Segments(s) => Some(s.iter().map(turned).sum::<f64>()),
        _ => None,
    };
    let today = turn(arrival);
    let chosen = |s: Vec<Segment>| match (turn(end_pose(at, &s)), today) {
        (Some(new), Some(old)) if new >= old => plain.clone(),
        _ => Solved::Segments(s),
    };
    if (target - arrived).abs() <= 1e-12 {
        return plain;
    }
    if let Some(s) = reach(target) {
        return chosen(s);
    }
    // Desde un rumbo que sí llega (el del arco tangente, o el borde más
    // cercano a él de los que siguen a `next`) hacia el pedido.
    let anchor = arrived.clamp(bearing - half, bearing + half);
    let from_tangent = (anchor - arrived).abs() <= 1e-12;
    let anchored = if from_tangent {
        goes_on(arrival)
    } else {
        reach(anchor).is_some()
    };
    if !anchored {
        return plain;
    }
    let (mut good, mut bad) = (anchor, target);
    for _ in 0..HEADING_BISECTIONS {
        let mid = 0.5 * (good + bad);
        if reach(mid).is_some() {
            good = mid;
        } else {
            bad = mid;
        }
    }
    if from_tangent && (good - arrived).abs() <= 1e-12 {
        return plain;
    }
    match reach(good) {
        Some(s) => chosen(s),
        None => plain,
    }
}

/// Un clic Libre con el vehículo detenido en `at` (centro del eje delantero,
/// rumbo de avance; la carrocería mira a `at.heading − steer`): el volante
/// gira en su lugar de `steer` al único δ con que el eje delantero pasa por
/// `click` con el volante fijo, y el vehículo avanza con él. Con el volante
/// fijo la carrocería gira rígida alrededor de un centro sobre la línea del
/// eje trasero (el virtual, a `wheelbase` del delantero), y el eje delantero
/// recorre el arco de radio `wheelbase` / sen|δ| tangente a la carrocería
/// girada en δ. Con el clic a `d` del eje delantero y a `α` del rumbo de la
/// carrocería, la cuerda mira a la mitad del giro desde las ruedas
/// (α − δ), así que d·sen δ = 2L·sen(α − δ), es decir,
/// tan δ = 2L·sen α / (d + 2L·cos α).
///
/// Da el giro detenido (`Segment::Pivot`, solo si δ cambia) y el arco, o un
/// recto, que termina exactamente en el clic. Se rechaza un clic a menos de
/// 1 cm (`TOO_CLOSE`); uno que pide girar 90° o más, o al que el arco llega
/// tras media vuelta o más, visto desde las ruedas giradas (`BEHIND`, el
/// límite de un arco de siempre); y uno que pide más que `limit`
/// (`INSIDE_CIRCLE`). Nunca da `Clamped`.
pub fn solve_stopped(at: Pose, steer: f64, click: Click, wheelbase: f64, limit: f64) -> Solved {
    if !(wheelbase.is_finite() && wheelbase > 0.0 && limit.is_finite() && limit > 0.0) {
        return Solved::Rejected("invalid steering");
    }
    let (dx, dy) = (click.x - at.x, click.y - at.y);
    let d = dx.hypot(dy);
    if !(d.is_finite() && at.heading.is_finite() && steer.is_finite()) {
        return Solved::Rejected("non-finite input");
    }
    if d < MIN_CLICK_DISTANCE {
        return Solved::Rejected(TOO_CLOSE);
    }
    let body = at.heading - steer;
    let alpha = wrap_angle(dy.atan2(dx) - body);
    let across = d + 2.0 * wheelbase * alpha.cos();
    if across <= 0.0 {
        return Solved::Rejected(BEHIND);
    }
    let delta = (2.0 * wheelbase * alpha.sin()).atan2(across);
    if (alpha - delta).abs() >= std::f64::consts::FRAC_PI_2 {
        return Solved::Rejected(BEHIND);
    }
    // 1e-12 rad de holgura: un clic dado justo al tope, salvo por redondeo.
    if delta.abs() > limit + 1e-12 {
        return Solved::Rejected(INSIDE_CIRCLE);
    }
    let mut out = Vec::with_capacity(3);
    let from = if (delta - steer).abs() > STEER_EPS {
        out.push(Segment::Pivot {
            from_steer: steer,
            to_steer: delta,
            turn: delta - steer,
        });
        Pose {
            heading: body + delta,
            ..at
        }
    } else {
        at
    };
    match exact_arc(from, click) {
        Some(arc) => out.extend(arc),
        None => return Solved::Rejected(BEHIND),
    }
    Solved::Segments(out)
}

/// Un clic Libre sin arrastre (`Steering::Waypoint`) desde `at` con la
/// dirección `steer`, según cómo gira `vehicle`:
/// - con dirección delantera, también en contrafase y por deslizamiento, el
///   giro detenido de `solve_stopped`, sin pasar del ángulo del radio del
///   Volante (`radius`; `None` es el tope);
/// - con dirección solo trasera, el arco tangente: con el volante trasero
///   fijo, el eje delantero, de ruedas fijas, va tangente a la carrocería. Las
///   ruedas traseras giran detenidas en el clic, sin quebrar el recorrido;
/// - con articulación del bastidor (`Vehicle::steers_in_place`), cuyo
///   bastidor se dobla al girar en el lugar y mueve la carrocería, lo que el
///   motor no modela, el arco tangente de siempre, sin girar detenido.
///
/// Un clic que pide un radio menor que el del Volante o el mínimo, o un
/// ángulo mayor, se rechaza (`INSIDE_CIRCLE`).
pub fn stop_and_steer(
    vehicle: &Vehicle,
    at: Pose,
    steer: f64,
    click: Click,
    radius: Option<f64>,
) -> Solved {
    let tightest = fixed_arc_radius(vehicle, radius);
    if !vehicle.steers_in_place() {
        return solve_tangent(at, click, tightest);
    }
    if vehicle.is_rear_only() {
        let solved = solve_tangent(at, click, tightest);
        let Solved::Segments(arc) = solved else {
            return solved;
        };
        // La consigna de un arco con las ruedas delanteras fijas (como
        // `kinematics::steer_after`), que no pasa del tope.
        let lock = vehicle.front_steer_limit();
        let to = match arc.last() {
            Some(&Segment::Arc { radius, sweep }) if radius > 0.0 && sweep != 0.0 => {
                (vehicle.wheelbase() / radius).atan().copysign(sweep)
            }
            _ => 0.0,
        }
        .clamp(-lock, lock);
        if (to - steer).abs() <= STEER_EPS {
            return Solved::Segments(arc);
        }
        let pivot = Segment::Pivot {
            from_steer: steer,
            to_steer: to,
            turn: 0.0,
        };
        return Solved::Segments(std::iter::once(pivot).chain(arc).collect());
    }
    let wheelbase = vehicle.steering_wheelbase();
    let lock = vehicle.front_steer_limit();
    // El radio del Volante, en el eje delantero: R = L / sen δ.
    let limit = match radius {
        None => lock,
        Some(_) => (wheelbase / tightest).min(1.0).asin().min(lock),
    };
    solve_stopped(at, steer, click, wheelbase, limit)
}

/// Cuánto gira (rad, en valor absoluto) el rumbo a lo largo de un recto o un
/// arco.
fn turned(seg: &Segment) -> f64 {
    match *seg {
        Segment::Arc { sweep, .. } => sweep.abs(),
        _ => 0.0,
    }
}

/// El radio (m) con que se conduce un arco de radio fijo: el pedido, o el
/// mínimo del eje delantero de `vehicle` si no hay, y nunca menos que ese mínimo.
pub fn fixed_arc_radius(vehicle: &Vehicle, radius: Option<f64>) -> f64 {
    let min = vehicle.min_front_axle_radius();
    radius.unwrap_or(min).max(min)
}

/// El barrido con signo de `solve_fixed_arc` (> 0 a la izquierda, en (0, 2π)),
/// `None` si el clic da un recto.
fn fixed_arc_sweep(at: Pose, click: Click, radius: f64) -> Result<Option<f64>, &'static str> {
    if !(radius.is_finite() && radius > 0.0) {
        return Err("invalid radius");
    }
    let dx = click.x - at.x;
    let dy = click.y - at.y;
    let d = dx.hypot(dy);
    if !(d.is_finite() && at.heading.is_finite()) {
        return Err("non-finite input");
    }
    if d < MIN_CLICK_DISTANCE {
        return Err(TOO_CLOSE);
    }
    let (sin_h, cos_h) = at.heading.sin_cos();
    let ahead = dx * cos_h + dy * sin_h;
    let left = -dx * sin_h + dy * cos_h;
    if left.atan2(ahead).abs() < STRAIGHT_ANGLE {
        return if ahead <= MIN_CLICK_DISTANCE {
            Err(TOO_CLOSE)
        } else {
            Ok(None)
        };
    }
    let side = if left > 0.0 { 1.0 } else { -1.0 };
    // Centro Ω y los vectores Ω→`at` y Ω→clic.
    let cx = at.x - side * radius * sin_h;
    let cy = at.y + side * radius * cos_h;
    let from = (at.y - cy).atan2(at.x - cx);
    if (click.x - cx).hypot(click.y - cy) < MIN_CLICK_DISTANCE {
        return Err("click at the centre of the arc");
    }
    let to = (click.y - cy).atan2(click.x - cx);
    let full = std::f64::consts::TAU;
    let sweep = (side * (to - from)).rem_euclid(full);
    if !(sweep.is_finite() && sweep > 1e-9 && sweep < full - 1e-9) {
        return Err("click on the start of the arc");
    }
    Ok(Some(side * sweep))
}

/// Arco de radio fijo `radius` hacia el lado del clic: el clic no fija el
/// radio sino el ángulo. El centro Ω queda a `radius` de `at`, a ese lado; el
/// barrido va desde (`at` − Ω) hasta (clic − Ω), en el sentido de avance, y
/// termina sobre el círculo, en el rumbo del clic desde Ω (no en el clic).
/// Un clic a menos de 1° del rumbo da un recto. Nunca da `Clamped`.
pub fn solve_fixed_arc(at: Pose, click: Click, radius: f64) -> Solved {
    match fixed_arc_sweep(at, click, radius) {
        Err(why) => Solved::Rejected(why),
        Ok(None) => {
            let (sin_h, cos_h) = at.heading.sin_cos();
            let ahead = (click.x - at.x) * cos_h + (click.y - at.y) * sin_h;
            Solved::Segments(vec![Segment::Straight { length: ahead }])
        }
        Ok(Some(sweep)) => Solved::Segments(vec![Segment::Arc { radius, sweep }]),
    }
}

/// El barrido, en grados (0 a 360), de `solve_fixed_arc`: 0 si es un recto o
/// no se puede resolver.
pub fn arc_degrees(at: Pose, click: Click, radius: f64) -> f64 {
    match fixed_arc_sweep(at, click, radius) {
        Ok(Some(sweep)) => sweep.abs().to_degrees(),
        _ => 0.0,
    }
}

/// Final de un arco; `signed_radius` > 0 a la izquierda, `turned` con el mismo signo.
fn arc_end(p: Pose, signed_radius: f64, turned: f64) -> Pose {
    let h2 = p.heading + turned;
    Pose {
        x: p.x + signed_radius * (h2.sin() - p.heading.sin()),
        y: p.y + signed_radius * (p.heading.cos() - h2.cos()),
        heading: h2,
    }
}

/// Paso máximo (m) de la integración de una transición.
const TRANSITION_STEP: f64 = 0.05;

/// Largo (m) de una transición de `from_steer` a `to_steer` (rad) con una tasa
/// de `rate` rad por metro recorrido.
pub fn transition_length(from_steer: f64, to_steer: f64, rate: f64) -> f64 {
    (to_steer - from_steer).abs() / rate
}

/// Pose tras recorrer `distance` metros de una transición, por RK4 a paso fijo.
fn transition_advance(
    p: Pose,
    length: f64,
    from: f64,
    to: f64,
    wheelbase: f64,
    distance: f64,
) -> Pose {
    if !(length > 0.0 && distance > 0.0) {
        return p;
    }
    let delta = |s: f64| from + (to - from) * s / length;
    // Derivadas (x, y, θ) en `s` con la carrocería en rumbo `theta`.
    let rates = |s: f64, theta: f64| {
        let d = delta(s);
        ((theta + d).cos(), (theta + d).sin(), d.sin() / wheelbase)
    };
    let n = (distance / TRANSITION_STEP).ceil().max(1.0) as usize;
    let h = distance / n as f64;
    let (mut x, mut y, mut theta) = (p.x, p.y, p.heading - from);
    for i in 0..n {
        let s = i as f64 * h;
        let k1 = rates(s, theta);
        let k2 = rates(s + h / 2.0, theta + h / 2.0 * k1.2);
        let k3 = rates(s + h / 2.0, theta + h / 2.0 * k2.2);
        let k4 = rates(s + h, theta + h * k3.2);
        x += h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        y += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        theta += h / 6.0 * (k1.2 + 2.0 * k2.2 + 2.0 * k3.2 + k4.2);
    }
    Pose {
        x,
        y,
        heading: theta + delta(distance),
    }
}

/// Pose tras recorrer `distance` (m, desde el inicio del tramo) sobre un tramo.
fn advance(p: Pose, seg: &Segment, distance: f64) -> Pose {
    match *seg {
        Segment::Straight { .. } => {
            let (s, c) = p.heading.sin_cos();
            Pose {
                x: p.x + distance * c,
                y: p.y + distance * s,
                heading: p.heading,
            }
        }
        Segment::Arc { radius, sweep } => {
            if radius > 0.0 && sweep != 0.0 {
                let sign = sweep.signum();
                arc_end(p, radius * sign, distance / radius * sign)
            } else {
                p
            }
        }
        Segment::Transition {
            length,
            from_steer,
            to_steer,
            wheelbase,
        } => transition_advance(p, length, from_steer, to_steer, wheelbase, distance),
        Segment::Reverse {
            curvature,
            from_steer,
            frame: Some(frame),
            ..
        } => frame.reverse(p, from_steer, curvature, distance).0,
        Segment::Reverse {
            curvature,
            wheelbase,
            from_steer,
            rear_ratio,
            ..
        } => reverse_advance(p, curvature, wheelbase, from_steer, rear_ratio, distance),
        // En el giro detenido el vehículo está quieto, con las ruedas como
        // llegó: el giro termina al pasarlo (`finish`).
        Segment::Pivot { .. } => p,
    }
}

/// Pose al terminar el tramo entero: la de `advance` en su largo y, tras un
/// giro detenido, ya girada. Una distancia que cae en un giro detenido da la
/// postura de llegada, antes de girar (`advance`).
fn finish(p: Pose, seg: &Segment) -> Pose {
    match *seg {
        Segment::Pivot { turn, .. } => Pose {
            heading: p.heading + turn,
            ..p
        },
        _ => advance(p, seg, length(seg)),
    }
}

/// Pose del centro del eje delantero tras retroceder `distance` metros (del
/// eje trasero) por un tramo `Segment::Reverse`.
fn reverse_advance(
    p: Pose,
    curvature: f64,
    wheelbase: f64,
    from_steer: f64,
    rear_ratio: f64,
    distance: f64,
) -> Pose {
    let rear = rear_guide_with_ratio(p, from_steer, wheelbase, rear_ratio);
    let turned = curvature * distance;
    let moved = if curvature == 0.0 {
        let (s, c) = rear.heading.sin_cos();
        Pose {
            x: rear.x + distance * c,
            y: rear.y + distance * s,
            heading: rear.heading,
        }
    } else {
        arc_end(rear, 1.0 / curvature, turned)
    };
    let (body, front_steer) = if rear_ratio == 0.0 {
        (
            p.heading - from_steer + turned,
            reverse_steer_of(curvature, wheelbase),
        )
    } else if rear_ratio < 0.0 {
        let rear_steer = rear_angle_after(curvature, wheelbase, rear_ratio, from_steer, distance);
        (moved.heading - std::f64::consts::PI - rear_steer, 0.0)
    } else {
        let rear_steer = rear_angle_after(curvature, wheelbase, rear_ratio, from_steer, distance);
        (
            moved.heading - std::f64::consts::PI - rear_steer,
            (-rear_steer.tan() / rear_ratio).atan(),
        )
    };
    let (s, c) = body.sin_cos();
    Pose {
        x: moved.x + wheelbase * c,
        y: moved.y + wheelbase * s,
        heading: body + front_steer,
    }
}

/// δ de la marcha atrás con el eje trasero en curvatura `curvature` (en su
/// sentido de marcha): hacia adelante la carrocería gira dθ/ds = tan δ / L,
/// así que, retrocediendo, la curvatura es −tan δ / L.
fn reverse_steer_of(curvature: f64, wheelbase: f64) -> f64 {
    -(wheelbase * curvature).atan()
}

/// En contrafase, el eje virtual se ubica a una distancia a delante del trasero.
/// En retroceso sobre un arco de curvatura constante, el ángulo β de la rueda
/// trasera cumple dβ/ds = curvatura − sen(β)/a. La sustitución q = tan(β/2)
/// da una ecuación de Riccati con coeficientes constantes.
fn rear_angle_after(curvature: f64, wheelbase: f64, ratio: f64, front: f64, distance: f64) -> f64 {
    let (offset, initial) = if ratio < 0.0 {
        (wheelbase, -front)
    } else {
        (
            wheelbase * (ratio / (1.0 + ratio)),
            (-ratio * front.tan()).atan(),
        )
    };
    if distance == 0.0 {
        return initial;
    }
    let q = (initial * 0.5).tan();
    let turn = curvature * offset;
    let h = 0.5 * distance / offset;
    let discriminant = (1.0 - turn.abs()) * (1.0 + turn.abs());
    // En el rango de operación |turn| < 1. La tangente hiperbólica permite
    // evaluar también rectas largas sin desbordar la exponencial.
    let (c, s) = if discriminant > 0.0 {
        let root = discriminant.sqrt();
        (1.0, (root * h).tanh() / root)
    } else if discriminant == 0.0 {
        (1.0, h)
    } else {
        let root = (-discriminant).sqrt();
        let (sin, cos) = (root * h).sin_cos();
        (cos, sin / root)
    };
    2.0 * (((c - s) * q + s * turn) / (c + s - s * turn * q)).atan()
}

/// El punto guía de la marcha atrás de un tramo `Segment::Reverse` con sus
/// `wheelbase`, `rear_ratio` y `frame` (o de un vehículo con esos modos;
/// ver `Vehicle::reverse_guide`): con dirección delantera y articulación, el
/// centro del tándem (`FrameSteer::rear_guide`); si no, `rear_guide_with_ratio`.
pub fn reverse_guide(
    at: Pose,
    steer: f64,
    wheelbase: f64,
    rear_ratio: f64,
    frame: Option<FrameSteer>,
) -> Pose {
    match frame {
        Some(frame) => frame.rear_guide(at, steer),
        None => rear_guide_with_ratio(at, steer, wheelbase, rear_ratio),
    }
}

/// El punto guía de la marcha atrás: el centro físico del eje trasero de la
/// primera unidad, con la tangente de sus ruedas en retroceso, cuando el
/// centro del eje delantero está en `at` con la dirección `steer` y
/// `rear_ratio` es la clave del modo trasero (`Vehicle::reverse_rear_ratio`).
/// Sin dirección trasera (`rear_ratio` 0), la carrocería tiene rumbo
/// `at.heading − steer` y el punto guía, el de la carrocería + π.
pub fn rear_guide_with_ratio(at: Pose, steer: f64, wheelbase: f64, rear_ratio: f64) -> Pose {
    if rear_ratio < 0.0 {
        let (s, c) = at.heading.sin_cos();
        return Pose {
            x: at.x - wheelbase * c,
            y: at.y - wheelbase * s,
            heading: at.heading + std::f64::consts::PI - steer,
        };
    }
    let body = at.heading - steer;
    let (s, c) = body.sin_cos();
    Pose {
        x: at.x - wheelbase * c,
        y: at.y - wheelbase * s,
        heading: body + std::f64::consts::PI - (rear_ratio * steer.tan()).atan(),
    }
}

/// Dirección delantera al terminar un tramo en retroceso.
pub fn reverse_steer(seg: &Segment) -> Option<f64> {
    reverse_steer_at(seg, length(seg))
}

fn reverse_steer_at(seg: &Segment, distance: f64) -> Option<f64> {
    match *seg {
        Segment::Reverse {
            curvature,
            from_steer,
            frame: Some(frame),
            ..
        } => {
            // La postura del eje delantero no importa: solo el ángulo.
            let at = Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            };
            Some(frame.reverse(at, from_steer, curvature, distance).1)
        }
        Segment::Reverse {
            curvature,
            wheelbase,
            from_steer,
            rear_ratio,
            ..
        } => {
            if rear_ratio == 0.0 {
                Some(reverse_steer_of(curvature, wheelbase))
            } else if rear_ratio < 0.0 {
                let angle =
                    rear_angle_after(curvature, wheelbase, rear_ratio, from_steer, distance);
                Some(-angle)
            } else {
                let angle =
                    rear_angle_after(curvature, wheelbase, rear_ratio, from_steer, distance);
                Some((-angle.tan() / rear_ratio).atan())
            }
        }
        _ => None,
    }
}

/// Si el tramo es de marcha atrás.
pub fn is_reverse(seg: &Segment) -> bool {
    matches!(seg, Segment::Reverse { .. })
}

/// Los tramos de `solved`, del eje trasero (rectos y arcos desde
/// `reverse_guide`), como tramos `Segment::Reverse`: el primero parte con la
/// dirección `from_steer` (la del vehículo al empezar) y cada uno de los
/// siguientes, con la del anterior.
pub(crate) fn reversed_with_ratio(
    solved: Solved,
    wheelbase: f64,
    from_steer: f64,
    rear_ratio: f64,
    frame: Option<FrameSteer>,
) -> Solved {
    let wrap = |segments: Vec<Segment>| -> Vec<Segment> {
        let mut steer = from_steer;
        segments
            .into_iter()
            .map(|seg| {
                let (length, curvature) = match seg {
                    Segment::Arc { radius, sweep } => {
                        (radius * sweep.abs(), sweep.signum() / radius)
                    }
                    Segment::Straight { length } => (length, 0.0),
                    // Los solucionadores del eje trasero solo dan rectos y arcos.
                    other => unreachable!("tramo de marcha atrás no válido: {other:?}"),
                };
                let out = Segment::Reverse {
                    length,
                    curvature,
                    wheelbase,
                    from_steer: steer,
                    rear_ratio,
                    frame,
                };
                steer = reverse_steer(&out).expect("reverse segment");
                out
            })
            .collect()
    };
    match solved {
        Solved::Segments(s) => Solved::Segments(wrap(s)),
        Solved::Clamped { segments, miss } => Solved::Clamped {
            segments: wrap(segments),
            miss,
        },
        Solved::Rejected(why) => Solved::Rejected(why),
    }
}

/// Recorrido (m desde el inicio) en cada cúspide de `path`: donde el tramo
/// que sigue va en el otro sentido de marcha.
pub fn cusps(path: &Path) -> Vec<f64> {
    let mut out = Vec::new();
    let mut travel = 0.0;
    for pair in path.segments.windows(2) {
        travel += length(&pair[0]);
        if is_reverse(&pair[0]) != is_reverse(&pair[1]) {
            out.push(travel);
        }
    }
    out
}

/// Largo de un tramo, en metros.
pub fn length(seg: &Segment) -> f64 {
    match *seg {
        Segment::Straight { length } => length,
        Segment::Arc { radius, sweep } => radius * sweep.abs(),
        Segment::Transition { length, .. } => length,
        Segment::Reverse { length, .. } => length,
        Segment::Pivot { .. } => 0.0,
    }
}

pub fn end_pose(start: Pose, segments: &[Segment]) -> Pose {
    segments.iter().fold(start, finish)
}

/// Posturas del centro del eje delantero a las distancias `distances` (m desde
/// el inicio, en orden creciente); más allá del final, el final.
pub(crate) fn poses_at(path: &Path, distances: &[f64]) -> Vec<Pose> {
    let mut out = Vec::with_capacity(distances.len());
    let mut seg_start = path.start;
    let mut seg_from = 0.0; // distancia acumulada al inicio del tramo actual
    let mut idx = 0;
    for &dist in distances {
        while idx < path.segments.len() && dist > seg_from + length(&path.segments[idx]) {
            seg_start = finish(seg_start, &path.segments[idx]);
            seg_from += length(&path.segments[idx]);
            idx += 1;
        }
        out.push(match path.segments.get(idx) {
            Some(seg) => advance(seg_start, seg, (dist - seg_from).max(0.0)),
            None => seg_start,
        });
    }
    out
}

/// Posturas del centro del eje delantero cada `step` metros; la última cae siempre
/// en el final exacto. Con un paso no válido o un recorrido vacío devuelve inicio y final.
pub fn sample(path: &Path, step: f64) -> Vec<Pose> {
    let total: f64 = path.segments.iter().map(length).sum();
    let end = end_pose(path.start, &path.segments);
    if !(step.is_finite() && step > 0.0 && total.is_finite() && total > 0.0) {
        return vec![path.start, end];
    }
    let n = (total / step - 1e-9).ceil().max(1.0) as usize;
    let mut out = Vec::with_capacity(n + 1);
    let mut seg_start = path.start;
    let mut seg_from = 0.0; // distancia acumulada al inicio del tramo actual
    let mut idx = 0;
    for i in 0..n {
        let dist = i as f64 * step;
        while idx < path.segments.len() && dist > seg_from + length(&path.segments[idx]) {
            seg_start = finish(seg_start, &path.segments[idx]);
            seg_from += length(&path.segments[idx]);
            idx += 1;
        }
        match path.segments.get(idx) {
            Some(seg) => out.push(advance(seg_start, seg, (dist - seg_from).max(0.0))),
            None => out.push(end),
        }
    }
    out.push(end);
    out
}

/// Una postura muestreada por `sample_runs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sampled {
    /// Recorrido (m) desde el inicio.
    pub s: f64,
    pub pose: Pose,
    /// δ del tramo de marcha atrás por el que se llega a la postura; `None`
    /// si se llega avanzando.
    pub reverse: Option<f64>,
    /// En esta postura el vehículo detenido gira el volante de `.0` a `.1`
    /// (`Segment::Pivot`) antes de seguir; `None` si no.
    pub pivot: Option<(f64, f64)>,
}

/// Como `sample`, pero cada tramo seguido en un mismo sentido de marcha se
/// muestrea aparte, de modo que cada cúspide cae en una postura; cada
/// postura dice cómo se llega a ella. Sin marcha atrás da las mismas
/// posturas que `sample`. También se corta en cada giro detenido, que cae
/// en una postura, la de llegada, y queda en ella (`Sampled::pivot`); dos
/// giros seguidos son uno.
pub(crate) fn sample_runs(path: &Path, step: f64) -> Vec<Sampled> {
    sample_runs_turning(path, step, None, |_| None)
}

/// `sample_runs`, que se corta además antes de cada tramo `i` para el que
/// `turn(i)` da un giro de las ruedas en el lugar, (de, a): queda en la
/// postura del corte, como el de un `Segment::Pivot`, y se junta con el que
/// ya hubiera ahí. Con `also`, para una máquina que se dibuja con sus dos
/// bastidores, hay además una postura en cada quiebre (`kinks_of`) y a cada una
/// de esas distancias (m desde el inicio, en orden creciente).
pub(crate) fn sample_runs_turning(
    path: &Path,
    step: f64,
    also: Option<&[f64]>,
    turn: impl Fn(usize) -> Option<(f64, f64)>,
) -> Vec<Sampled> {
    let segments = &path.segments;
    let mut out: Vec<Sampled> = Vec::new();
    let mut at = path.start;
    let mut from = 0.0;
    // El primer tramo que falta.
    let mut i = 0;
    // El giro en el lugar al partir, que espera la primera postura.
    let mut starting: Option<(f64, f64)> = None;
    let mark = |out: &mut Vec<Sampled>, starting: &mut Option<(f64, f64)>, (a, b): (f64, f64)| {
        let held = match out.last_mut() {
            Some(last) => &mut last.pivot,
            None => starting,
        };
        *held = Some((held.map_or(a, |(first, _)| first), b));
    };
    loop {
        while let Some(&Segment::Pivot {
            from_steer,
            to_steer,
            ..
        }) = segments.get(i)
        {
            mark(&mut out, &mut starting, (from_steer, to_steer));
            at = finish(at, &segments[i]);
            i += 1;
        }
        if let Some(turned) = segments.get(i).and_then(|_| turn(i)) {
            mark(&mut out, &mut starting, turned);
        }
        if i >= segments.len() && !out.is_empty() {
            break;
        }
        let reverse = segments.get(i).is_some_and(is_reverse);
        let end = (i + 1..segments.len())
            .find(|&j| {
                is_reverse(&segments[j]) != reverse
                    || matches!(segments[j], Segment::Pivot { .. })
                    || turn(j).is_some()
            })
            .unwrap_or(segments.len())
            .max(i);
        let run = &segments[i.min(segments.len())..end];
        let part = Path {
            start: at,
            segments: run.to_vec(),
        };
        let skip = usize::from(!out.is_empty());
        let extra = also.map_or_else(Vec::new, |at| {
            let to = from + run.iter().map(length).sum::<f64>();
            let mut extra = kinks_of(run);
            let here = at[at.partition_point(|&s| s <= from)..].iter();
            extra.extend(here.take_while(|&&s| s < to).map(|s| s - from));
            extra
        });
        for (s, pose, steer) in sample_indexed(&part, step, extra).into_iter().skip(skip) {
            out.push(Sampled {
                s: from + s,
                pose,
                reverse: steer,
                pivot: None,
            });
        }
        if let (Some(pivot), Some(first)) = (starting.take(), out.first_mut()) {
            // En la postura de partida, antes de girar.
            first.pivot = Some(pivot);
            first.pose = path.start;
        }
        at = end_pose(at, run);
        from += run.iter().map(length).sum::<f64>();
        i = end;
        if i >= segments.len() {
            break;
        }
    }
    out
}

/// Dos posturas a menos de esto (m) una de otra son la misma.
pub(crate) const SAME_PLACE: f64 = 1e-6;

/// Las distancias (m desde el comienzo de `segments`, crecientes) donde cambia
/// de golpe cuánto gira un bastidor que va tangente al recorrido, y sus
/// esquinas doblan en un punto: el comienzo de cada tramo y, dentro de uno de
/// marcha atrás con articulación del bastidor, donde este queda recto
/// (`FrameSteer::straightens`). Entre dos posturas, la huella cortaría esos
/// puntos. Una carrocería que se arrastra no los tiene: gira según la
/// dirección, que es continua.
fn kinks_of(segments: &[Segment]) -> Vec<f64> {
    let mut out = Vec::new();
    let mut from = 0.0;
    for seg in segments {
        out.push(from);
        if let Segment::Reverse {
            length,
            curvature,
            from_steer,
            frame: Some(frame),
            ..
        } = *seg
        {
            let at = frame.straightens(from_steer, curvature, length);
            out.extend(at.map(|at| from + at));
        }
        from += length(seg);
    }
    out
}

/// Muestrea el recorrido, las posturas y la dirección delantera en retroceso:
/// cada `step` metros y, además, a las distancias `extra`.
fn sample_indexed(path: &Path, step: f64, extra: Vec<f64>) -> Vec<(f64, Pose, Option<f64>)> {
    let total: f64 = path.segments.iter().map(length).sum();
    let end = end_pose(path.start, &path.segments);
    let last = path.segments.last().and_then(reverse_steer);
    if !(step.is_finite() && step > 0.0 && total.is_finite() && total > 0.0) {
        return vec![
            (
                0.0,
                path.start,
                path.segments.first().and_then(|s| reverse_steer_at(s, 0.0)),
            ),
            (total.max(0.0), end, last),
        ];
    }
    let n = (total / step - 1e-9).ceil().max(1.0) as usize;
    let mut stations: Vec<f64> = (0..n).map(|i| i as f64 * step).collect();
    if !extra.is_empty() {
        // Las que no caen en una de las de cada paso, ni en el final.
        let apart = |s: f64| (s / step - (s / step).round()).abs() * step > SAME_PLACE;
        let more = extra.into_iter();
        stations.extend(more.filter(|&s| apart(s) && s > 0.0 && total - s > SAME_PLACE));
        stations.sort_by(f64::total_cmp);
        stations.dedup_by(|b, a| *b - *a < SAME_PLACE);
    }
    let mut out = Vec::with_capacity(stations.len() + 1);
    let mut seg_start = path.start;
    let mut seg_from = 0.0;
    let mut idx = 0;
    for dist in stations {
        while idx < path.segments.len() && dist > seg_from + length(&path.segments[idx]) {
            seg_start = finish(seg_start, &path.segments[idx]);
            seg_from += length(&path.segments[idx]);
            idx += 1;
        }
        match path.segments.get(idx) {
            Some(seg) => out.push((
                dist,
                advance(seg_start, seg, (dist - seg_from).max(0.0)),
                reverse_steer_at(seg, (dist - seg_from).max(0.0)),
            )),
            None => out.push((dist, end, last)),
        }
    }
    out.push((total, end, last));
    out
}
