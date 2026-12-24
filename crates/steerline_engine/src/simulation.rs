//! Simular: la trayectoria dibujada, recorrida de nuevo con el volante
//! que ella pide, limitado por la velocidad y el ritmo de giro.
//!
//! El recorrido dibujado del centro del eje delantero fija, en cada punto, el
//! ángulo de dirección δ que lo sigue (el que da el arrastre de la
//! carrocería, como en `kinematics::simulate`). Simular aplica ese δ con
//! dos límites: no pasa del ángulo que da el radio mínimo por velocidad
//! (`FreeSteer::speed_radius`) ni del tope del volante, y no cambia más
//! rápido que `FreeSteer::rate`. Sin límites que actúen, lo simulado es lo
//! dibujado. No hay un conductor que corrija: tras un límite el vehículo
//! sigue con el δ dibujado y se aparta. Un clic cuyo final simulado queda a
//! más de `MISS_TOLERANCE` del dibujado no se alcanza: el tramo simulado se
//! corta y el siguiente parte de la pose dibujada en ese clic, con el δ
//! dibujado ahí (sin pasar del límite por velocidad). El final dibujado de un
//! clic es el clic salvo en un arco de radio fijo o limitado al mínimo, que
//! terminan fuera de él: se compara con el final dibujado, no con el clic.
//!
//! `SimulationOptions::miss_tolerance` es el margen de alcance de arriba.
//!
//! Las posturas de cada unidad a lo largo de un tramo son las de
//! `kinematics::simulate` sobre él en el primer tramo, que parte alineado
//! (δ = 0). Un tramo que parte tras un clic no alcanzado empieza con el
//! vehículo como lo deja la trayectoria dibujada en ese punto: se simula con
//! `kinematics::simulate_from` desde esas posturas, que da
//! `kinematics::units_at_from` sobre la trayectoria dibujada.

use serde::{Deserialize, Serialize};

use crate::free::FreeSteer;
use crate::kinematics::{lead_steers, rear_only_steers};
use crate::path::{end_pose, is_reverse, length, poses_at, sample, Click, Path, Pose, Segment};
use crate::vehicle::Vehicle;

/// Paso máximo (m) de la simulación; también el del arrastre con que se
/// calcula el δ dibujado (nunca más que la distancia entre ejes / 100, como
/// en `kinematics::simulate`).
const STEP: f64 = 0.05;
/// Distancia (m) entre el final simulado de un clic y el dibujado sobre la
/// cual el clic no se alcanza.
pub const MISS_TOLERANCE: f64 = 0.05;
/// Menor y mayor margen de alcance (m) que acepta el cuadro «Simular».
pub const MISS_TOLERANCE_RANGE: (f64, f64) = (0.01, 1.0);
/// Diferencia (rad) entre el δ simulado y el dibujado sobre la cual el
/// volante va limitado.
const LIMIT_TOLERANCE: f64 = 1e-6;
/// Paso (m) con que se mide el apartamiento entre lo simulado y lo dibujado.
const DEVIATION_STEP: f64 = 0.05;
/// Lados de la polilínea dibujada por grupo, para descartar grupos lejanos.
const CHUNK: usize = 32;
/// Grupos por zona, para descartar también de una vez las zonas lejanas: en un
/// recorrido de kilómetros, casi todas.
const ZONE: usize = 64;

/// Motivo con que se rechaza una velocidad a la que no se puede girar.
pub const NO_CURVE: &str = "no curve can be driven at this speed (e + f <= 0)";
/// Motivo con que se rechazan una velocidad o un tiempo de tope a tope no válidos.
pub const INVALID_SETTINGS: &str = "invalid speed or lock-to-lock time";
/// Motivo con que se rechazan finales de clic (`DrawnStep::s_end`) no válidos.
pub const INVALID_STEPS: &str = "invalid click ends";
/// Motivo con que se rechaza una trayectoria con marcha atrás, que la
/// simulación todavía no recorre.
pub const REVERSE: &str = "reverse driving is not simulated";

/// Opciones de la simulación que no son del volante ni de la velocidad.
/// El valor por defecto da el mismo resultado que sin ellas.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SimulationOptions {
    /// Margen de alcance (m): distancia entre el final simulado de un clic y
    /// el dibujado sobre la cual el clic no se alcanza.
    pub miss_tolerance: f64,
}

impl Default for SimulationOptions {
    fn default() -> Self {
        SimulationOptions {
            miss_tolerance: MISS_TOLERANCE,
        }
    }
}

/// Un punto (x, y) en metros.
type Point = (f64, f64);
/// Un lado de la polilínea dibujada, de un punto al siguiente.
type Side = (Point, Point);

/// Un clic de la trayectoria dibujada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrawnStep {
    pub click: Click,
    /// Recorrido (m) del centro del eje delantero, desde el inicio de la
    /// trayectoria dibujada, hasta el final de ese clic; `None` si el clic no
    /// se dibujó.
    pub s_end: Option<f64>,
}

/// El resultado de simular una trayectoria.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulated {
    /// Recorridos simulados del centro del eje delantero, cada uno hasta un
    /// clic no alcanzado o hasta el final; solo transiciones. Ninguno está vacío.
    pub stretches: Vec<Path>,
    /// Índices (desde 0, en los clics dados) de los clics no alcanzados.
    pub missed: Vec<usize>,
    /// Por cada clic no alcanzado, la pose simulada al final de ese clic y el clic.
    pub miss_lines: Vec<(Pose, Click)>,
    /// Tramos con el volante limitado: (índice del tramo simulado, desde,
    /// hasta), en m de recorrido desde el inicio de ese tramo.
    pub limited: Vec<(usize, f64, f64)>,
    /// Distancia máxima (m) del eje delantero simulado a la polilínea
    /// dibujada, muestreada cada 0,05 m (a lo más cercano de toda ella: en una
    /// maniobra que vuelve sobre sí misma puede quedar corta).
    pub deviation: f64,
}

/// Simula la trayectoria dibujada `drawn`, cuyos clics son `steps`, con
/// la velocidad, el tiempo de tope a tope, el peralte y la fricción de
/// `settings` (su radio no cuenta: el radio ya está en lo dibujado) y el
/// margen de alcance de `options`.
///
/// Cada clic dibujado se recorre en pasos iguales de a lo más 0,05 m que
/// terminan justo en su final; un clic que no se dibujó se salta. Se
/// rechaza una velocidad, un tiempo de tope a tope o un margen de alcance que
/// no sean finitos y mayores que 0 (`INVALID_SETTINGS`), una velocidad a la
/// que e + f ≤ 0 no deja girar (`NO_CURVE`) y un final de clic no finito,
/// negativo, menor que el anterior o más allá del largo dibujado
/// (`INVALID_STEPS`), y una trayectoria con marcha atrás (`REVERSE`).
pub fn simulate_with(
    vehicle: &Vehicle,
    drawn: &Path,
    steps: &[DrawnStep],
    settings: &FreeSteer,
    options: &SimulationOptions,
) -> Result<Simulated, &'static str> {
    if drawn.segments.iter().any(is_reverse) {
        return Err(REVERSE);
    }
    let wheel = Wheel::new(vehicle, settings, options)?;
    let Grid {
        grid,
        ends,
        poses,
        wanted,
    } = Grid::new(drawn, steps, &wheel)?;

    let mut out = Simulated {
        stretches: Vec::new(),
        missed: Vec::new(),
        miss_lines: Vec::new(),
        limited: Vec::new(),
        deviation: 0.0,
    };
    let mut stretch = Path {
        start: drawn.start,
        segments: Vec::new(),
    };
    let (mut at, mut steer, mut s_local) = (drawn.start, wanted[0], 0.0);
    let mut k = 0;
    for &(i, last) in &ends {
        while k < last {
            let h = grid[k + 1] - grid[k];
            let (seg, next) = wheel.step(steer, wanted[k + 1], h);
            at = end_pose(at, &[seg]);
            stretch.segments.push(seg);
            if (next - wanted[k + 1]).abs() > LIMIT_TOLERANCE {
                let index = out.stretches.len();
                match out.limited.last_mut() {
                    Some((j, _, to)) if *j == index && *to == s_local => *to = s_local + h,
                    _ => out.limited.push((index, s_local, s_local + h)),
                }
            }
            (steer, s_local, k) = (next, s_local + h, k + 1);
        }
        let end = poses[last];
        if (at.x - end.x).hypot(at.y - end.y) > options.miss_tolerance {
            out.missed.push(i);
            out.miss_lines.push((at, steps[i].click));
            let restart = Path {
                start: end,
                segments: Vec::new(),
            };
            let done = std::mem::replace(&mut stretch, restart);
            if !done.segments.is_empty() {
                out.stretches.push(done);
            }
            (at, steer, s_local) = (end, wheel.held(wanted[last]), 0.0);
        }
    }
    if !stretch.segments.is_empty() {
        out.stretches.push(stretch);
    }
    out.deviation = deviation(drawn, &out.stretches);
    Ok(out)
}

/// Bisecciones de la velocidad en `stopped_turn_speeds`.
const SPEED_BISECTIONS: usize = 60;

/// Por cada clic dibujado de `steps` que parte girando el volante en su
/// lugar (un `Segment::Pivot` que cambia la dirección, en su inicio), la
/// mayor velocidad (km/h) a la que Simular lo alcanza: partiendo de la pose
/// dibujada en su inicio, con el δ dibujado ahí, como vuelve a partir tras un
/// clic no alcanzado, el final simulado del clic queda a no más del margen de
/// `options` del dibujado. Con los ajustes de `settings` salvo la velocidad,
/// que se busca por bisección hasta `settings.speed_kmh`: el clic que Simular
/// alcanza a esa velocidad no da nada. Así el perfil de velocidad pasa por un
/// giro detenido a la velocidad a la que el volante alcanza a girar
/// (`speed::speed_profile_capped`). Da (recorrido del giro, km/h), y los
/// rechazos de `simulate_with`.
pub fn stopped_turn_speeds(
    vehicle: &Vehicle,
    drawn: &Path,
    steps: &[DrawnStep],
    settings: &FreeSteer,
    options: &SimulationOptions,
) -> Result<Vec<(f64, f64)>, &'static str> {
    if drawn.segments.iter().any(is_reverse) {
        return Err(REVERSE);
    }
    let top = Wheel::new(vehicle, settings, options)?;
    let Grid {
        grid,
        ends,
        poses,
        wanted,
    } = Grid::new(drawn, steps, &top)?;
    let mut turns = Vec::new();
    let mut travel = 0.0;
    for seg in &drawn.segments {
        if let Segment::Pivot {
            from_steer,
            to_steer,
            ..
        } = *seg
        {
            if to_steer != from_steer {
                turns.push(travel);
            }
        }
        travel += length(seg);
    }
    // Si Simular alcanza a `kmh` el clic de la malla de `first` a `last`.
    let reaches = |first: usize, last: usize, kmh: f64| {
        let at_speed = FreeSteer {
            speed_kmh: kmh,
            ..*settings
        };
        let Ok(wheel) = Wheel::new(vehicle, &at_speed, options) else {
            return false;
        };
        let (mut at, mut steer) = (poses[first], wheel.held(wanted[first]));
        for k in first..last {
            let (seg, next) = wheel.step(steer, wanted[k + 1], grid[k + 1] - grid[k]);
            at = end_pose(at, &[seg]);
            steer = next;
        }
        (at.x - poses[last].x).hypot(at.y - poses[last].y) <= options.miss_tolerance
    };
    let mut out = Vec::new();
    let mut first = 0;
    for &(_, last) in &ends {
        let start = grid[first];
        let turned = turns.iter().any(|&t| (t - start).abs() <= 1e-6);
        if turned && !reaches(first, last, settings.speed_kmh) {
            let (mut low, mut high) = (0.0, settings.speed_kmh);
            for _ in 0..SPEED_BISECTIONS {
                let mid = 0.5 * (low + high);
                if reaches(first, last, mid) {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            out.push((start, low));
        }
        first = last;
    }
    Ok(out)
}

/// El volante de Simular a una velocidad: con qué distancia entre ejes sigue
/// lo dibujado, si gira solo atrás, cuánto gira por metro y su tope.
#[derive(Debug, Clone, Copy)]
struct Wheel {
    rear_only: bool,
    wheelbase: f64,
    /// Lo que gira, en rad por metro (`FreeSteer::rate`).
    rate: f64,
    /// El tope, en rad: el del radio mínimo por velocidad o el del vehículo.
    limit: f64,
}

impl Wheel {
    /// El volante de `vehicle` con `settings`; rechaza una velocidad, un
    /// tiempo de tope a tope o un margen de `options` que no sean finitos y
    /// mayores que 0 (`INVALID_SETTINGS`) y una velocidad a la que e + f ≤ 0
    /// no deja girar (`NO_CURVE`).
    fn new(
        vehicle: &Vehicle,
        settings: &FreeSteer,
        options: &SimulationOptions,
    ) -> Result<Wheel, &'static str> {
        let rear_only = vehicle.is_rear_only();
        let wheelbase = if rear_only {
            vehicle.wheelbase()
        } else {
            vehicle.steering_wheelbase()
        };
        let max_steer = vehicle.front_steer_limit();
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !(positive(settings.speed_kmh)
            && positive(settings.lock_to_lock_s)
            && positive(options.miss_tolerance))
        {
            return Err(INVALID_SETTINGS);
        }
        let rate = settings.rate(max_steer);
        if !positive(rate) {
            return Err(INVALID_SETTINGS);
        }
        let speed_radius = settings.speed_radius();
        if !speed_radius.is_finite() {
            return Err(NO_CURVE);
        }
        let limit = if rear_only {
            if speed_radius > 0.0 {
                (wheelbase / speed_radius).atan().min(max_steer)
            } else {
                max_steer
            }
        } else if speed_radius > wheelbase {
            (wheelbase / speed_radius).asin().min(max_steer)
        } else {
            max_steer
        };
        Ok(Wheel {
            rear_only,
            wheelbase,
            rate,
            limit,
        })
    }

    /// El δ `wanted`, sin pasar del tope.
    fn held(&self, wanted: f64) -> f64 {
        wanted.clamp(-self.limit, self.limit)
    }

    /// Un paso de `h` m con el volante en `steer` hacia el δ `wanted`: el
    /// tramo simulado y el volante al final, que no pasa del tope ni gira más
    /// que `rate` por metro.
    fn step(&self, steer: f64, wanted: f64, h: f64) -> (Segment, f64) {
        let target = self.held(wanted);
        let next = steer + (target - steer).clamp(-self.rate * h, self.rate * h);
        let seg = if self.rear_only {
            let curvature = next.tan() / self.wheelbase;
            if curvature.abs() <= 1e-12 {
                Segment::Straight { length: h }
            } else {
                Segment::Arc {
                    radius: 1.0 / curvature.abs(),
                    sweep: curvature * h,
                }
            }
        } else {
            Segment::Transition {
                length: h,
                from_steer: steer,
                to_steer: next,
                wheelbase: self.wheelbase,
            }
        };
        (seg, next)
    }
}

/// Lo dibujado como lo recorre Simular: la malla de recorrido (cada clic
/// dibujado en pasos iguales hasta su final), el índice en ella del final
/// de cada clic, las posturas dibujadas en ella y el δ que piden.
struct Grid {
    grid: Vec<f64>,
    /// (clic, índice en la malla de su final).
    ends: Vec<(usize, usize)>,
    poses: Vec<Pose>,
    wanted: Vec<f64>,
}

impl Grid {
    /// Rechaza un final de clic no finito, negativo, menor que el anterior o
    /// más allá del largo dibujado (`INVALID_STEPS`), con holgura de redondeo: en
    /// una línea de kilómetros, sumar los largos clic por clic y tramo por tramo
    /// difiere en nanómetros.
    fn new(drawn: &Path, steps: &[DrawnStep], wheel: &Wheel) -> Result<Grid, &'static str> {
        let step = STEP.min(wheel.wheelbase / 100.0).max(1e-3);
        let total: f64 = drawn.segments.iter().map(length).sum();
        let mut previous = 0.0;
        for s_end in steps.iter().filter_map(|s| s.s_end) {
            if !(s_end.is_finite() && s_end >= previous && s_end <= total + 1e-6) {
                return Err(INVALID_STEPS);
            }
            previous = s_end;
        }
        let mut grid = vec![0.0];
        let mut ends = Vec::new();
        for (i, s) in steps.iter().enumerate() {
            let Some(s_end) = s.s_end else {
                continue;
            };
            let from = *grid.last().expect("grid starts with 0");
            let span = s_end - from;
            if span <= 0.0 {
                continue;
            }
            let n = (span / step - 1e-9).ceil().max(1.0) as usize;
            grid.extend((1..n).map(|k| from + span * k as f64 / n as f64));
            grid.push(s_end);
            ends.push((i, grid.len() - 1));
        }
        let poses = poses_at(drawn, &grid);
        let wanted = if wheel.rear_only {
            rear_only_steers(wheel.wheelbase, &poses)
        } else {
            lead_steers(wheel.wheelbase, &poses)
        };
        Ok(Grid {
            grid,
            ends,
            poses,
            wanted,
        })
    }
}

/// Distancia máxima de los puntos de `stretches`, cada `DEVIATION_STEP`, a la
/// polilínea de `drawn` con el mismo paso; 0 sin tramos. Cada punto se mide
/// al lado más cercano de toda la polilínea, no al punto dibujado que le
/// corresponde: en una maniobra que vuelve sobre sí misma puede quedar corta.
fn deviation(drawn: &Path, stretches: &[Path]) -> f64 {
    let line: Vec<Point> = sample(drawn, DEVIATION_STEP)
        .iter()
        .map(|p| (p.x, p.y))
        .collect();
    let sides: Vec<_> = if line.len() > 1 {
        line.windows(2).map(|w| (w[0], w[1])).collect()
    } else {
        vec![(line[0], line[0])]
    };
    let chunks: Vec<(Bounds, &[Side])> = sides.chunks(CHUNK).map(|c| (Bounds::of(c), c)).collect();
    let zones: Vec<Bounds> = sides.chunks(CHUNK * ZONE).map(Bounds::of).collect();
    let mut worst: f64 = 0.0;
    let mut hint = 0; // grupo más cercano al punto anterior
    for p in stretches.iter().flat_map(|s| sample(s, DEVIATION_STEP)) {
        let p = (p.x, p.y);
        let nearest = |c: &[Side]| {
            c.iter()
                .map(|&(a, b)| to_side(p, a, b))
                .fold(f64::INFINITY, f64::min)
        };
        let mut best = nearest(chunks[hint].1);
        for (z, zone) in zones.iter().enumerate() {
            if zone.distance(p) >= best {
                continue;
            }
            for (k, (bounds, c)) in chunks.iter().enumerate().skip(z * ZONE).take(ZONE) {
                if k != hint && bounds.distance(p) < best {
                    let d = nearest(c);
                    if d < best {
                        (best, hint) = (d, k);
                    }
                }
            }
        }
        worst = worst.max(best);
    }
    worst
}

/// Rectángulo que contiene un grupo de lados.
struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    fn of(sides: &[Side]) -> Self {
        let mut b = Bounds {
            min: (f64::INFINITY, f64::INFINITY),
            max: (f64::NEG_INFINITY, f64::NEG_INFINITY),
        };
        for &(p, q) in sides {
            for (x, y) in [p, q] {
                b.min = (b.min.0.min(x), b.min.1.min(y));
                b.max = (b.max.0.max(x), b.max.1.max(y));
            }
        }
        b
    }

    /// Distancia de `p` al rectángulo (0 dentro).
    fn distance(&self, p: Point) -> f64 {
        let dx = (self.min.0 - p.0).max(p.0 - self.max.0).max(0.0);
        let dy = (self.min.1 - p.1).max(p.1 - self.max.1).max(0.0);
        dx.hypot(dy)
    }
}

/// Distancia de `p` al lado de `a` a `b`.
fn to_side(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}
