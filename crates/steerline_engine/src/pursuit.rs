//! Libre por arrastre: el vehículo persigue el rastro del cursor.
//!
//! El rastro es la polilínea de los puntos por los que pasó el cursor desde el
//! último clic, a no menos de `Settings::step` uno del otro, que parte del
//! punto guía (el centro del eje delantero; en marcha atrás, el del eje
//! trasero). El punto guía lo sigue por persecución pura: en cada paso apunta
//! al punto del rastro a la distancia de anticipación Ld delante del punto
//! del rastro más cercano a él y avanza un arco corto de curvatura
//! κ = 2 sen α / d, sin girar más cerrado que el radio límite. El clic termina
//! con el arco tangente desde el final de la persecución (ver
//! `Pursuit::finish`).
//!
//! Es una función pura y determinista del punto de partida, la dirección, el
//! rastro, el clic y los ajustes: el registro guarda el rastro de cada clic
//! arrastrado (`Steering::Pursuit`) y, al resolverlo de nuevo (otro vehículo,
//! un punto anterior movido, continuar, simular), la persecución se rehace
//! desde donde de verdad parte el vehículo, así que un cambio antes del clic
//! se absorbe en la persecución y no se propaga.
//!
//! Los pasos de la persecución dependen solo del rastro hasta un horizonte
//! (`Chase::reach`): al arrastrar, `Pursuit::record` los va dando con el
//! rastro que hay y la vista previa y el clic rehacen solo los últimos metros;
//! resolver el rastro entero de una vez (`solve_planned`) da los mismos
//! tramos.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use crate::free::Reverse;
use crate::kinematics::steer_after;
use crate::path::{
    end_pose, exact_arc, fixed_arc_radius, length, solve_tangent, Click, Pose, Segment, Solved,
    EXACT_RADIUS,
};
use crate::reverse;
use crate::vehicle::Vehicle;

/// Recorrido máximo (m) del tramo de un clic, y largo máximo de su rastro.
pub const MAX_TRAVEL: f64 = 2000.0;
/// Paso mínimo del rastro y de la persecución, en metros.
pub const MIN_STEP: f64 = 0.25;
/// El desvío lateral (m) con que un paso de persecución deja de ser un recto:
/// el doble de la tolerancia de 1 mm con que `solve_tangent` toma por recto un
/// punto casi en la línea del rumbo.
const MIN_OFFSET: f64 = 0.002;

/// Cómo sigue el punto guía el rastro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Law {
    /// Persecución pura: apunta al punto del rastro a Ld delante del más
    /// cercano (`Steering::Pursuit`, los arrastres guardados antes). Corta por
    /// dentro las curvas: una S corta queda más chica que la del cursor.
    Pursuit,
    /// Seguimiento del rastro (`Steering::Track`): el punto guía toma la
    /// dirección del rastro un poco más adelante del punto más cercano y
    /// corrige su distancia a él sin pasarse ni oscilar. Así recorre el
    /// camino del cursor mismo donde no gira más cerrado que el límite. Solo
    /// hacia adelante.
    Track,
}

/// Los ajustes de la persecución: salen del vehículo y de cómo se conduce el
/// clic (`Settings::new`), así que el registro no los guarda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// La distancia de anticipación Ld (m): la distancia entre ejes, y no
    /// menos de 1 m.
    pub lookahead: f64,
    /// El paso (m) del rastro y de la persecución: max(0,25 m; L/20).
    pub step: f64,
    /// El radio fijado del eje delantero, como en `Steering::Follow` (`None`
    /// es el mínimo del vehículo; nunca baja de él).
    pub radius: Option<f64>,
    /// En marcha atrás: el punto guía es el centro del eje trasero.
    pub reverse: bool,
    /// Cómo sigue el rastro.
    pub law: Law,
}

impl Settings {
    /// La persecución pura (`Law::Pursuit`).
    pub fn new(vehicle: &Vehicle, radius: Option<f64>, reverse: bool) -> Settings {
        let wheelbase = vehicle.wheelbase();
        Settings {
            lookahead: wheelbase.max(1.0),
            step: (wheelbase / 20.0).max(MIN_STEP),
            radius,
            reverse,
            law: Law::Pursuit,
        }
    }

    /// El seguimiento del rastro hacia adelante (`Law::Track`).
    pub fn track(vehicle: &Vehicle, radius: Option<f64>) -> Settings {
        Settings {
            law: Law::Track,
            ..Settings::new(vehicle, radius, false)
        }
    }

    /// El largo ℓ (m) con que el seguimiento corrige el rumbo: Ld / 8, y no
    /// menos de 1 m. Mira la dirección del rastro ℓ más adelante, corrige la
    /// distancia a él en 8 ℓ (el doble del amortiguamiento crítico) y deja el
    /// último ℓ del rastro al arco del clic.
    fn track_length(&self) -> f64 {
        (self.lookahead / 8.0).max(1.0)
    }

    /// El radio (m) con que gira a lo más el punto guía: el fijado o el
    /// mínimo; en marcha atrás, el del eje trasero (`reverse::rear_radius`).
    pub fn limit(&self, vehicle: &Vehicle) -> f64 {
        if self.reverse {
            reverse::rear_radius(vehicle, self.radius)
        } else {
            fixed_arc_radius(vehicle, self.radius)
        }
    }

    /// El punto guía con el eje delantero en `at` y la dirección `steer`.
    fn guide(&self, vehicle: &Vehicle, at: Pose, steer: f64) -> Pose {
        if self.reverse {
            vehicle.reverse_guide(at, steer)
        } else {
            at
        }
    }

    /// El paso con que termina un clic tras su rastro, desde el eje delantero
    /// en `at` con la dirección `steer`: con `Law::Pursuit`, el de `follow`;
    /// con `Law::Track`, el mismo arco tangente pero exacto también a menos de
    /// 1 mm de la línea del rumbo (`exact_tangent`), porque el seguimiento llega
    /// a esa distancia del rastro y un recto no terminaría en el clic.
    fn close(&self, vehicle: &Vehicle, at: Pose, steer: f64, click: Click) -> Solved {
        match self.law {
            Law::Pursuit => self.follow(vehicle, at, steer, click),
            Law::Track => exact_tangent(at, click, self.limit(vehicle)),
        }
    }

    /// El arco tangente (o recto) del punto guía hasta `click`, desde el eje
    /// delantero en `at` con la dirección `steer`: el paso `Follow` (o
    /// `Reverse::Follow`), que nunca queda limitado.
    pub fn follow(&self, vehicle: &Vehicle, at: Pose, steer: f64, click: Click) -> Solved {
        if self.reverse {
            let how = Reverse::Follow {
                radius: self.radius,
            };
            reverse::solve(vehicle, at, steer, click, how)
        } else {
            solve_tangent(at, click, fixed_arc_radius(vehicle, self.radius))
        }
    }
}

/// Resuelve un clic del Libre por arrastre: desde el eje delantero en `at`
/// con la dirección `steer`, el punto guía persigue `trail` (los puntos del
/// rastro antes del clic, en metros, sin el punto de partida) y termina en
/// `click` (ver `Pursuit::finish`). Sin rastro, el arco tangente hasta el clic
/// (`Settings::follow`). Del rastro cuenta solo lo que está dentro de
/// `MAX_TRAVEL` de largo. Da también el recorrido (m) de la persecución que
/// el clic deja fuera porque desde su final no se llegaba a él
/// (`Planned::dropped`): 0 si no deja nada.
pub fn solve_planned(
    vehicle: &Vehicle,
    at: Pose,
    steer: f64,
    trail: &[Click],
    click: Click,
    settings: Settings,
) -> (Solved, f64) {
    let mut pursuit = Pursuit::new(vehicle, at, steer, settings);
    for &point in trail {
        let along = pursuit.length() + distance(point, pursuit.last_point());
        if along.is_nan() || along > MAX_TRAVEL {
            break;
        }
        pursuit.points.push(point);
        pursuit.along.push(along);
    }
    let kept = pursuit.trail().len();
    let planned = pursuit.finish(vehicle, kept, click);
    (planned.solved(&pursuit), planned.dropped)
}

/// Un paso de la persecución y cómo queda el vehículo tras él.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Chase {
    /// Cuántos tramos de su lista llegan hasta el final del paso.
    segments: usize,
    pose: Pose,
    /// La dirección δ de la primera unidad.
    steer: f64,
    /// El recorrido (m) desde el último clic hasta el final del paso.
    travel: f64,
    /// El punto del rastro más cercano al punto guía al empezar el paso, en m
    /// a lo largo del rastro.
    near: f64,
    /// Hasta dónde del rastro (m a lo largo de él) miró el paso: solo de eso
    /// depende.
    reach: f64,
    /// Cuántos pasos seguidos, este incluido, el vehículo quedó a más de la
    /// distancia de anticipación del rastro o con su punto detrás.
    lagging: usize,
}

/// El rastro de un clic que se arrastra y la persecución que va dando.
#[derive(Debug, Clone, PartialEq)]
pub struct Pursuit {
    settings: Settings,
    /// Cómo queda el vehículo en el último clic.
    start: Chase,
    /// El punto guía en el último clic.
    origin: Pose,
    /// El rastro como polilínea: el punto guía del último clic y los puntos
    /// del rastro.
    points: Vec<Click>,
    /// El largo (m) del rastro hasta cada punto de `points`.
    along: Vec<f64>,
    /// Los pasos de la persecución que no dependen de dónde termine el
    /// rastro: solo de lo que hay hasta su `Chase::reach`.
    chases: Vec<Chase>,
    /// Los tramos de `chases`.
    segments: Vec<Segment>,
}

/// Cómo se conduce un clic tras su rastro (ver `Pursuit::finish`).
#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    /// Cuántos puntos del rastro van antes del clic: es el rastro que se guarda
    /// con él. 0 es un solo arco tangente desde el último clic.
    pub kept: usize,
    /// Cuántos tramos de `Pursuit::segments` van antes del clic.
    pub stable: usize,
    /// Los tramos de la persecución que siguen a esos, hasta `from`.
    pub extra: Vec<Segment>,
    /// Desde dónde se resuelve el paso final, hasta el clic: el eje delantero,
    /// con la dirección `steer`.
    pub from: Pose,
    pub steer: f64,
    /// El recorrido (m) desde el último clic hasta `from`.
    pub travel: f64,
    /// El paso final, desde `from`.
    pub last: Solved,
    /// El recorrido (m) de la persecución que el clic dejó fuera porque desde
    /// su final no se llegaba a él.
    pub dropped: f64,
}

impl Planned {
    /// Todos los tramos del clic (la persecución y el paso final) o el rechazo
    /// del paso final.
    pub fn solved(&self, pursuit: &Pursuit) -> Solved {
        let all = |last: &[Segment]| {
            let mut all = pursuit.segments[..self.stable].to_vec();
            all.extend_from_slice(&self.extra);
            all.extend_from_slice(last);
            all
        };
        match &self.last {
            Solved::Segments(last) => Solved::Segments(all(last)),
            Solved::Clamped { segments, miss } => Solved::Clamped {
                segments: all(segments),
                miss: *miss,
            },
            Solved::Rejected(why) => Solved::Rejected(why),
        }
    }
}

impl Pursuit {
    /// Sin rastro todavía, con el eje delantero en `at` y la dirección `steer`
    /// al último clic.
    pub fn new(vehicle: &Vehicle, at: Pose, steer: f64, settings: Settings) -> Pursuit {
        let origin = settings.guide(vehicle, at, steer);
        Pursuit {
            settings,
            start: Chase {
                segments: 0,
                pose: at,
                steer,
                travel: 0.0,
                near: 0.0,
                reach: 0.0,
                lagging: 0,
            },
            origin,
            points: vec![Click {
                x: origin.x,
                y: origin.y,
            }],
            along: vec![0.0],
            chases: Vec::new(),
            segments: Vec::new(),
        }
    }

    /// Los puntos del rastro, sin el de partida.
    pub fn trail(&self) -> &[Click] {
        &self.points[1..]
    }

    /// Los tramos de la persecución dada hasta ahora.
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// El largo (m) del rastro.
    pub fn length(&self) -> f64 {
        self.along[self.along.len() - 1]
    }

    /// El último punto del rastro, o el de partida.
    fn last_point(&self) -> Click {
        self.points[self.points.len() - 1]
    }

    /// Agrega `cursor` al rastro si se aleja al menos `Settings::step` del
    /// último punto y queda adelante (ver `rewound`); si queda detrás de la
    /// dirección con que llega el rastro, el rastro vuelve hasta el último
    /// punto desde el que queda adelante y sigue desde ahí. Detrás del
    /// vehículo, o si el rastro pasaría de `MAX_TRAVEL`, no entra. Después, la
    /// persecución avanza por el rastro nuevo desde el último de sus pasos que
    /// no cambia. Dice si entró.
    pub fn record(&mut self, vehicle: &Vehicle, cursor: Click) -> bool {
        if distance(cursor, self.last_point()) < self.settings.step {
            return false;
        }
        let Some(kept) = self.rewound(cursor) else {
            return false;
        };
        let until = self.along[kept];
        let along = until + distance(cursor, self.points[kept]);
        if along > MAX_TRAVEL {
            return false;
        }
        self.points.truncate(kept + 1);
        self.along.truncate(kept + 1);
        self.points.push(cursor);
        self.along.push(along);
        // Los pasos que miraron más allá de lo que queda del rastro se rehacen.
        let valid = self.valid(until);
        self.chases.truncate(valid);
        self.segments.truncate(self.chased(valid));
        let from = self.chases.last().copied().unwrap_or(self.start);
        let line = Line::new(&self.points, &self.along);
        let (more, segments) = self.pursue(vehicle, from, line, false);
        let offset = self.segments.len();
        self.segments.extend(segments);
        self.chases.extend(more.into_iter().map(|c| Chase {
            segments: c.segments + offset,
            ..c
        }));
        true
    }

    /// Cuántos puntos del rastro quedan antes de `point` si entra en él: todos,
    /// si queda a no menos de `Settings::step` del último y a no más de 90° de
    /// la dirección con que llega el rastro. Si no, el rastro vuelve: los
    /// puntos hasta el último desde el que `point` queda a no menos de ese paso
    /// y a no más de 45° de la dirección con que el rastro llega a ese punto
    /// (a más, el rastro daría un salto de costado). `None` si no queda así de
    /// ninguno: detrás del vehículo, o muy cerca.
    ///
    /// La dirección con que el rastro llega a un punto es la de su último tramo
    /// de Ld m (la cuerda hasta el punto), no la de su último paso: así una
    /// vuelta en U del cursor más cerrada que unos Ld/3 de radio cuenta como
    /// volver atrás aunque se muestree en pasos chicos, y el temblor del cursor
    /// no cuenta. Sin rastro antes del punto, es el rumbo del punto guía del
    /// último clic.
    pub fn rewound(&self, point: Click) -> Option<usize> {
        let last = self.points.len() - 1;
        (0..=last).rev().find(|&k| {
            let cone = if k == last { 0.0 } else { FRAC_1_SQRT_2 };
            self.leaves_ahead(k, point, cone)
        })
    }

    /// Si `point` queda a no menos de `Settings::step` del punto `k` de
    /// `points` y adelante de la dirección con que el rastro llega a él, a no
    /// más del ángulo de coseno `cone`.
    fn leaves_ahead(&self, k: usize, point: Click, cone: f64) -> bool {
        let at = self.points[k];
        let (ux, uy) = if k == 0 {
            (self.origin.heading.cos(), self.origin.heading.sin())
        } else {
            let line = Line::new(&self.points[..=k], &self.along[..=k]);
            let from = point_along(line, (self.along[k] - self.settings.lookahead).max(0.0));
            let chord = (at.x - from.x, at.y - from.y);
            if chord.0.hypot(chord.1) >= self.settings.step {
                chord
            } else {
                (at.x - self.points[k - 1].x, at.y - self.points[k - 1].y)
            }
        };
        let (dx, dy) = (point.x - at.x, point.y - at.y);
        let d = dx.hypot(dy);
        d >= self.settings.step && dx * ux + dy * uy >= cone * d * ux.hypot(uy)
    }

    /// Cuántos pasos de `chases` no dependen del rastro más allá de `until` m.
    fn valid(&self, until: f64) -> usize {
        self.chases.iter().take_while(|c| c.reach <= until).count()
    }

    /// Cuántos tramos de `segments` dan los primeros `count` pasos de `chases`.
    fn chased(&self, count: usize) -> usize {
        count.checked_sub(1).map_or(0, |i| self.chases[i].segments)
    }

    /// Cómo se conduce un clic en `click`: tras lo del rastro que va antes de
    /// él (`rewound`; si no queda adelante de ningún punto, todo el rastro:
    /// nunca se descarta el arrastre sin decirlo), como dice `finish`.
    pub fn plan(&self, vehicle: &Vehicle, click: Click) -> Planned {
        let kept = self.rewound(click).unwrap_or(self.trail().len());
        self.finish(vehicle, kept, click)
    }

    /// Cómo se conduce un clic en `click` tras los primeros `kept` puntos del
    /// rastro: la persecución de esos puntos (y del clic, si queda adelante del
    /// último, ver `rewound`) y el arco tangente hasta el clic desde el final
    /// de la persecución. Si desde ahí no se llega (el clic queda dentro del
    /// círculo de giro, típico tras una esquina más cerrada que el vehículo),
    /// la persecución sigue por la prolongación del rastro más allá de su
    /// final, en su última dirección, hasta un paso desde el que sí se llega
    /// mientras el clic quede adelante. Si tampoco, desde el último paso
    /// anterior de la persecución desde el que se llega (`Planned::dropped`
    /// dice cuánto quedó fuera); si desde ninguno, el rechazo desde el final.
    /// Sin rastro, un solo arco tangente desde el último clic.
    pub fn finish(&self, vehicle: &Vehicle, kept: usize, click: Click) -> Planned {
        let committed = self.start;
        let kept = kept.min(self.trail().len());
        if kept == 0 {
            return Planned {
                kept,
                stable: 0,
                extra: Vec::new(),
                from: committed.pose,
                steer: committed.steer,
                travel: 0.0,
                last: self
                    .settings
                    .follow(vehicle, committed.pose, committed.steer, click),
                dropped: 0.0,
            };
        }
        let until = self.along[kept];
        let valid = self.valid(until);
        let start = valid.checked_sub(1).map_or(committed, |i| self.chases[i]);
        let head = Line::new(&self.points[..=kept], &self.along[..=kept]);
        let line = if self.leaves_ahead(kept, click, 0.0) {
            head.with(click)
        } else {
            head
        };
        let (mut extra, mut extra_segments) = self.pursue(vehicle, start, line, true);
        let reach = |c: &Chase| match self.settings.close(vehicle, c.pose, c.steer, click) {
            solved @ (Solved::Segments(_) | Solved::Clamped { .. }) => Ok(solved),
            rejected => Err(rejected),
        };
        let stop = extra.last().copied().unwrap_or(start);
        let mut found = None;
        let refusal = match reach(&stop) {
            Ok(solved) => {
                found = Some((valid + extra.len(), solved));
                None
            }
            Err(rejected) => Some(rejected),
        };
        // Más allá del final, por la prolongación del rastro.
        if found.is_none() {
            let on = extended(line, self.settings.lookahead);
            let (more, more_segments) = self.pursue(vehicle, stop, on, true);
            let (kept_chases, kept_segments) = (extra.len(), extra_segments.len());
            let mut from = 0;
            for chase in more {
                let guide = self.settings.guide(vehicle, chase.pose, chase.steer);
                let (sin, cos) = guide.heading.sin_cos();
                if (click.x - guide.x) * cos + (click.y - guide.y) * sin <= 0.0 {
                    break;
                }
                extra_segments.extend_from_slice(&more_segments[from..chase.segments]);
                from = chase.segments;
                extra.push(Chase {
                    segments: extra_segments.len(),
                    ..chase
                });
                if let Ok(solved) = reach(&chase) {
                    found = Some((valid + extra.len(), solved));
                    break;
                }
            }
            if found.is_none() {
                extra.truncate(kept_chases);
                extra_segments.truncate(kept_segments);
            }
        }
        let all = valid + extra.len();
        let state = |u: usize| match u {
            0 => committed,
            u if u <= valid => self.chases[u - 1],
            u => extra[u - valid - 1],
        };
        // Si no, desde un paso anterior.
        if found.is_none() {
            found = (0..all)
                .rev()
                .find_map(|u| reach(&state(u)).ok().map(|solved| (u, solved)));
        }
        // Sin paso desde el que se llegue, el rechazo desde el final: la vista
        // previa muestra lo perseguido que no depende del clic.
        let (used, last, dropped) = match (found, refusal) {
            (Some((u, solved)), _) => (u, solved, (stop.travel - state(u).travel).max(0.0)),
            (None, refusal) => (
                valid,
                refusal.unwrap_or(Solved::Rejected(crate::path::BEHIND)),
                0.0,
            ),
        };
        let from = state(used);
        extra.truncate(used.saturating_sub(valid));
        extra_segments.truncate(extra.last().map_or(0, |c| c.segments));
        Planned {
            kept,
            stable: self.chased(used.min(valid)),
            extra: extra_segments,
            from: from.pose,
            steer: from.steer,
            travel: from.travel,
            last,
            dropped,
        }
    }

    /// Persecución pura del rastro `line` desde `from`. En cada paso, el punto
    /// guía busca el punto del rastro más cercano a él (sin volver atrás de lo
    /// ya perseguido) y apunta al punto del rastro a la distancia de
    /// anticipación Ld delante de ese (el primero en que el rastro sale del
    /// círculo de radio Ld), o, si quedó a más de Ld del rastro, al punto más
    /// cercano; y avanza un arco de curvatura κ = 2 sen α / d (α, el ángulo de
    /// su rumbo a ese punto, a d m), sin girar más cerrado que
    /// `Settings::limit`. Así el vehículo sigue el camino del cursor sin
    /// zigzaguear entre sus puntos, y se queda atrás donde el cursor gira más
    /// cerrado que él.
    ///
    /// Cada paso mira el rastro solo hasta un horizonte más allá de lo ya
    /// perseguido (su `Chase::reach`), así que alargar el rastro no cambia los
    /// pasos ya dados. Con `closing` (el rastro termina en el clic), termina
    /// cuando todo lo que queda está a menos de Ld (desde ahí va el paso del
    /// clic); sin él, en cuanto un paso miraría más allá del final del rastro.
    /// También termina al tope de recorrido de un clic, o tras media vuelta
    /// sin acercarse al rastro.
    ///
    /// Los pasos miden `Settings::step`, salvo los casi rectos, que se alargan
    /// hasta desviarse `MIN_OFFSET` (y hasta Ld/2; más allá son rectos): si no,
    /// todo arco de menos de 1 mm de desvío sería un recto y la persecución no
    /// corregiría un rumbo apenas torcido.
    fn pursue(
        &self,
        vehicle: &Vehicle,
        from: Chase,
        line: Line,
        closing: bool,
    ) -> (Vec<Chase>, Vec<Segment>) {
        let mut chases = Vec::new();
        let mut segments = Vec::new();
        let settings = self.settings;
        let lookahead = settings.lookahead;
        let (window, horizon) = (2.0 * lookahead, 3.0 * lookahead);
        let step = settings.step;
        let longest = (lookahead / 2.0).max(step);
        let radius = settings.limit(vehicle);
        // Un pelo menos que el límite: el arco que lo reproduce no queda bajo
        // él por redondeo.
        let sharpest = (1.0 - 1e-12) / radius;
        let give_up = (PI * radius / step).ceil() as usize;
        let end = line.end();
        let mut at = from;
        loop {
            let reach = at.near + horizon;
            let clipped = reach >= end;
            if clipped && !closing {
                break;
            }
            let limit = reach.min(end);
            let guide = settings.guide(vehicle, at.pose, at.steer);
            let here = Click {
                x: guide.x,
                y: guide.y,
            };
            let near = closest_along(line, here, at.near, (at.near + window).min(limit));
            let aim = match settings.law {
                Law::Pursuit => aim_pursuit(line, guide, near, limit, clipped, lookahead, sharpest),
                Law::Track => aim_track(line, guide, near, clipped, settings, sharpest),
            };
            let (curvature, lost) = match aim {
                Aim::Steer { curvature, lost } => (curvature, lost),
                Aim::Stop => break,
                Aim::Skip(to) => {
                    at.near = to;
                    continue;
                }
            };
            let lagging = if lost { at.lagging + 1 } else { 0 };
            // Media vuelta sin acercarse al rastro: no lo sigue más.
            if lagging > give_up {
                break;
            }
            let more = match settings.law {
                Law::Pursuit => {
                    let (run, curvature) = chase_step(curvature, step, longest);
                    let click = arc_end(guide, curvature, run);
                    let Solved::Segments(more) = settings.follow(vehicle, at.pose, at.steer, click)
                    else {
                        break;
                    };
                    more
                }
                // El paso es el arco mismo, de un paso de largo: el rastro se
                // persigue de nuevo al resolver el clic, así que no tiene que
                // ser el arco tangente a un punto. Una corrección de pocos
                // milímetros no se vuelve un recto, y el rumbo se asienta.
                // Sobre `EXACT_RADIUS`, un recto: un arco de radio enorme no
                // avanzaría en `end_pose` (el rumbo más el giro redondea al
                // rumbo) y el paso se repetiría hasta el tope de un clic.
                Law::Track => vec![
                    if curvature == 0.0 || 1.0 / curvature.abs() > EXACT_RADIUS {
                        Segment::Straight { length: step }
                    } else {
                        Segment::Arc {
                            radius: 1.0 / curvature.abs(),
                            sweep: curvature * step,
                        }
                    },
                ],
            };
            let travel = at.travel + more.iter().map(length).sum::<f64>();
            if travel > MAX_TRAVEL {
                break;
            }
            let steer = steer_after(vehicle, at.pose, at.steer, &more);
            let pose = end_pose(at.pose, &more);
            segments.extend(more);
            at = Chase {
                segments: segments.len(),
                pose,
                steer,
                travel,
                near,
                reach,
                lagging,
            };
            chases.push(at);
        }
        (chases, segments)
    }
}

/// Hacia dónde gira un paso de la persecución.
enum Aim {
    /// Un arco de curvatura `curvature`; `lost` si el punto guía quedó lejos
    /// del rastro o con él detrás.
    Steer { curvature: f64, lost: bool },
    /// Lo que queda del rastro va al arco del clic.
    Stop,
    /// Un rizo del cursor que no se puede seguir: el punto más cercano pasa a
    /// `Skip`, m a lo largo del rastro.
    Skip(f64),
}

/// `Law::Pursuit`: apunta al punto del rastro a la distancia de anticipación
/// Ld delante de `near` (el primero en que el rastro sale del círculo de
/// radio Ld), o, si el punto guía quedó a más de Ld del rastro, a `near`; y
/// gira con la curvatura κ = 2 sen α / d hacia él.
fn aim_pursuit(
    line: Line,
    guide: Pose,
    near: f64,
    limit: f64,
    clipped: bool,
    lookahead: f64,
    sharpest: f64,
) -> Aim {
    let here = Click {
        x: guide.x,
        y: guide.y,
    };
    let nearest = point_along(line, near);
    let (target, off) = if distance(nearest, here) > lookahead {
        (nearest, true)
    } else {
        match exit_along(line, here, lookahead, near, limit) {
            Some(s) => (point_along(line, s), false),
            // Todo lo que queda, a menos de Ld: desde aquí, el clic.
            None if clipped => return Aim::Stop,
            // Un rizo del cursor dentro del círculo, que el vehículo no
            // puede seguir: se salta.
            None => return Aim::Skip(limit),
        }
    };
    let (dx, dy) = (target.x - here.x, target.y - here.y);
    let d = dx.hypot(dy);
    if d.is_nan() || d <= 1e-9 {
        return Aim::Stop;
    }
    let (sin_h, cos_h) = guide.heading.sin_cos();
    let ahead = dx * cos_h + dy * sin_h;
    let left = -dx * sin_h + dy * cos_h;
    let alpha = left.atan2(ahead);
    let lost = off || alpha.abs() >= FRAC_PI_2;
    let curvature = if alpha.abs() >= FRAC_PI_2 {
        sharpest.copysign(alpha)
    } else {
        (2.0 * alpha.sin() / d).clamp(-sharpest, sharpest)
    };
    Aim::Steer { curvature, lost }
}

/// `Law::Track`: con ψ la dirección del rastro ℓ más adelante del punto más
/// cercano `near` y e la distancia con signo del punto guía al rastro (> 0
/// a su izquierda), el rumbo pedido es ψ − atan(e / 8ℓ) y la curvatura, la
/// diferencia con el rumbo actual sobre ℓ, sin pasar del límite. Mirar ℓ más
/// adelante anula el retraso en una curva de curvatura constante, y con 8ℓ
/// (el amortiguamiento crítico es 4ℓ) la distancia al rastro se corrige sin
/// pasarse ni oscilar. La dirección del rastro se mide con la cuerda de
/// ±max(paso, ℓ) m alrededor del punto, que suaviza el temblor del cursor.
/// Cuando lo que queda del rastro está a menos de ℓ, desde aquí va el arco
/// del clic.
fn aim_track(
    line: Line,
    guide: Pose,
    near: f64,
    clipped: bool,
    settings: Settings,
    sharpest: f64,
) -> Aim {
    let ell = settings.track_length();
    let end = line.end();
    if clipped && end - near <= ell {
        return Aim::Stop;
    }
    let half = ell.max(settings.step);
    let direction = |s: f64| {
        let a = point_along(line, (s - half).max(0.0));
        let b = point_along(line, (s + half).min(end));
        (b.y - a.y).atan2(b.x - a.x)
    };
    let here = point_along(line, near);
    let psi = direction(near);
    let (sin_p, cos_p) = psi.sin_cos();
    let off = -(guide.x - here.x) * sin_p + (guide.y - here.y) * cos_p;
    let wanted = direction((near + ell).min(end)) - (off / (8.0 * ell)).atan();
    let error = wrap(wanted - guide.heading);
    let lost = off.abs() > settings.lookahead || error.abs() >= FRAC_PI_2;
    let curvature = if error.abs() >= FRAC_PI_2 {
        sharpest.copysign(error)
    } else {
        (error / ell).clamp(-sharpest, sharpest)
    };
    Aim::Steer { curvature, lost }
}

/// `solve_tangent`, con los mismos rechazos, pero que termina en `click`
/// también cuando queda a menos de 1 mm de la línea del rumbo (ahí
/// `solve_tangent` da un recto que pasa a su lado): el arco tangente exacto
/// por el clic (`path::exact_arc`).
pub(crate) fn exact_tangent(at: Pose, click: Click, min_radius: f64) -> Solved {
    let solved = solve_tangent(at, click, min_radius);
    if !matches!(solved, Solved::Segments(ref s) if matches!(s[..], [Segment::Straight { .. }])) {
        return solved;
    }
    exact_arc(at, click).map_or(solved, Solved::Segments)
}

/// Ángulo reducido a (−π, π].
pub(crate) fn wrap(a: f64) -> f64 {
    let r = a.rem_euclid(2.0 * PI);
    if r > PI {
        r - 2.0 * PI
    } else {
        r
    }
}

/// Una polilínea, sin copiarla: los puntos `head` (con su largo acumulado
/// `head_s`) y hasta dos puntos más al final (el clic y la prolongación).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Line<'a> {
    head: &'a [Click],
    head_s: &'a [f64],
    tail: [(Click, f64); 2],
    tails: usize,
}

impl<'a> Line<'a> {
    pub(crate) fn new(head: &'a [Click], head_s: &'a [f64]) -> Line<'a> {
        Line {
            head,
            head_s,
            tail: [(head[0], 0.0); 2],
            tails: 0,
        }
    }

    /// La polilínea con `point` al final.
    fn with(self, point: Click) -> Line<'a> {
        let last = self.last();
        let s = self.end() + (point.x - last.x).hypot(point.y - last.y);
        self.with_at(point, s)
    }

    /// La polilínea con `point` al final, a `s` m a lo largo de ella.
    fn with_at(mut self, point: Click, s: f64) -> Line<'a> {
        self.tail[self.tails] = (point, s);
        self.tails += 1;
        self
    }

    fn len(&self) -> usize {
        self.head.len() + self.tails
    }

    fn point(&self, k: usize) -> Click {
        match k.checked_sub(self.head.len()) {
            None => self.head[k],
            Some(j) => self.tail[j].0,
        }
    }

    /// El largo (m) hasta el punto `k`.
    fn s(&self, k: usize) -> f64 {
        match k.checked_sub(self.head.len()) {
            None => self.head_s[k],
            Some(j) => self.tail[j].1,
        }
    }

    fn last(&self) -> Click {
        self.point(self.len() - 1)
    }

    pub(crate) fn end(&self) -> f64 {
        self.s(self.len() - 1)
    }

    /// El tramo en que cae `s`.
    pub(crate) fn piece_of(&self, s: f64) -> usize {
        let mut n = self.head_s.partition_point(|&a| a <= s);
        if n == self.head.len() {
            n += self.tail[..self.tails]
                .iter()
                .take_while(|&&(_, a)| a <= s)
                .count();
        }
        n.saturating_sub(1).min(self.len().saturating_sub(2))
    }
}

pub(crate) fn distance(a: Click, b: Click) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// El punto de la polilínea `line` a `s` m a lo largo de ella.
pub(crate) fn point_along(line: Line, s: f64) -> Click {
    if line.len() < 2 {
        return line.point(0);
    }
    let k = line.piece_of(s);
    let (a, b) = (line.point(k), line.point(k + 1));
    let piece = line.s(k + 1) - line.s(k);
    let t = if piece > 0.0 {
        ((s - line.s(k)) / piece).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Click {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
    }
}

/// La polilínea `line` prolongada `by` m más allá de su final, en la dirección
/// de su último tramo de `by` / 2 m (la cuerda desde ese punto hasta el final).
fn extended(line: Line, by: f64) -> Line {
    let end = line.end();
    let last = line.last();
    let back = point_along(line, (end - by / 2.0).max(0.0));
    let (dx, dy) = (last.x - back.x, last.y - back.y);
    let chord = dx.hypot(dy);
    if chord > 1e-9 {
        let point = Click {
            x: last.x + by * dx / chord,
            y: last.y + by * dy / chord,
        };
        line.with_at(point, end + by)
    } else {
        line
    }
}

/// El `s` entre `from` y `to` del punto de la polilínea `line` más cercano a
/// `center`; el primero, si hay varios.
pub(crate) fn closest_along(line: Line, center: Click, from: f64, to: f64) -> f64 {
    if line.len() < 2 || to <= from {
        return from;
    }
    let mut best = (distance(point_along(line, from), center), from);
    for k in line.piece_of(from)..line.len() - 1 {
        if line.s(k) > to {
            break;
        }
        let (a, b) = (line.point(k), line.point(k + 1));
        let piece = line.s(k + 1) - line.s(k);
        if piece.is_nan() || piece <= 0.0 {
            continue;
        }
        let (ux, uy) = (b.x - a.x, b.y - a.y);
        let t = ((center.x - a.x) * ux + (center.y - a.y) * uy) / (piece * piece);
        let s = (line.s(k) + t * piece).clamp(from.max(line.s(k)), to.min(line.s(k + 1)));
        let d = distance(point_along(line, s), center);
        if d < best.0 {
            best = (d, s);
        }
    }
    best.1
}

/// El primer `s` entre `from` y `to` en que la polilínea `line`, que en `from`
/// está a no más de `radius` de `center`, sale del círculo de ese radio;
/// `None` si no sale antes de `to`.
fn exit_along(line: Line, center: Click, radius: f64, from: f64, to: f64) -> Option<f64> {
    if line.len() < 2 {
        return None;
    }
    for k in line.piece_of(from)..line.len() - 1 {
        if line.s(k) > to {
            break;
        }
        let (a, b) = (line.point(k), line.point(k + 1));
        let piece = line.s(k + 1) - line.s(k);
        if piece.is_nan() || piece <= 0.0 {
            continue;
        }
        let start = if from > line.s(k) {
            (from - line.s(k)) / piece
        } else {
            0.0
        };
        // |a + t (b − a) − center|² = radius²: la raíz mayor es la salida.
        let (ux, uy) = (b.x - a.x, b.y - a.y);
        let (wx, wy) = (a.x - center.x, a.y - center.y);
        let qa = ux * ux + uy * uy;
        let qb = 2.0 * (ux * wx + uy * wy);
        let qc = wx * wx + wy * wy - radius * radius;
        let disc = qb * qb - 4.0 * qa * qc;
        if disc < 0.0 {
            continue;
        }
        let out = (-qb + disc.sqrt()) / (2.0 * qa);
        if out >= start && out <= 1.0 {
            let s = line.s(k) + out * piece;
            return (s <= to).then_some(s);
        }
    }
    None
}

/// El largo y la curvatura de un paso de persecución de curvatura `curvature`:
/// `step`, o más si el arco se desvía menos que `MIN_OFFSET` (hasta desviarse
/// eso, sin pasar de `longest`; si ni así, un recto de `longest`).
fn chase_step(curvature: f64, step: f64, longest: f64) -> (f64, f64) {
    let offset = |run: f64| (1.0 - (curvature * run).cos()) / curvature.abs();
    if curvature == 0.0 {
        return (longest, 0.0);
    }
    if offset(step) >= MIN_OFFSET {
        return (step, curvature);
    }
    // 1 − cos x ≥ x²/2 − x⁴/24: con un 1 % más, el desvío pasa de MIN_OFFSET.
    let run = 1.01 * (2.0 * MIN_OFFSET / curvature.abs()).sqrt();
    if run <= longest && offset(run) >= MIN_OFFSET {
        (run, curvature)
    } else {
        (longest, 0.0)
    }
}

/// Donde termina el arco de curvatura `curvature` (> 0 a la izquierda) y largo
/// `run` que parte de `at` con su rumbo.
fn arc_end(at: Pose, curvature: f64, run: f64) -> Click {
    let half = curvature * run / 2.0;
    let chord = if curvature == 0.0 {
        run
    } else {
        2.0 * half.sin() / curvature
    };
    let heading = at.heading + half;
    Click {
        x: at.x + chord * heading.cos(),
        y: at.y + chord * heading.sin(),
    }
}
