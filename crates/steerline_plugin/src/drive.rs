//! Conducir: el vehículo avanza por el plano con clics, con vista previa, y
//! al terminar la trayectoria queda dibujada y guardada en el dibujo.
//!
//! Un comando interactivo de OCS no recibe el dibujo en sus pasos (a esta
//! versión de la API, durante un paso el anfitrión no atiende escrituras).
//! Por eso Enter deja la trayectoria terminada como un `edit::Change` en el
//! buzón (`mailbox`) y devuelve la línea `STLN FINISH <n>`, que OCS
//! ejecuta al cerrar el comando: el complemento la recibe con el dibujo a
//! mano y llama a `edit::apply`. Un clic que no se puede conducir deja su
//! error delante de la siguiente solicitud.
use std::sync::{Arc, Mutex, MutexGuard};

use codec::Handle;
use ocs_plugin_api::host::{CommandStep, InteractiveCommand, ObjectPickRef, PreviewWire};
use steerline_engine::free::{FreeSteer, Reverse, Steering};
use steerline_engine::kinematics::UnitPose;
use steerline_engine::path::{end_pose, length, Click, Path, Pose, Segment, Solved};
use steerline_engine::pursuit::{Planned, Pursuit, Settings};
use steerline_engine::Vehicle;

use crate::doc::{Doc, DrawingId};
use crate::edit::{Catalog, Change};
use crate::geometry::{self, solve_step, steer_after, Step, PREVIEW_REACH};
use crate::mailbox::Ticket;
use crate::store::{self, Trajectory};
use crate::units::{self, decimal};

/// Separación por defecto entre los cuadros del vehículo, en metros.
pub const DEFAULT_FRAME_EVERY: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    /// Continuar: elegir la trayectoria.
    Pick,
    Start,
    Direction,
    Next,
}

/// Cómo se resuelve el siguiente punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Libre: un clic sin arrastre, o con el cursor llevado en recto hasta él
    /// (`Steering::Waypoint`), es el giro del volante con el vehículo
    /// detenido en el último clic, hasta el tope, y el arco con el volante
    /// fijo hasta el punto (`path::stop_and_steer`); con articulación del
    /// bastidor, que no gira detenida, el arco tangente, y cuando llega el
    /// clic siguiente así, el tramo se resuelve de nuevo para llegar al punto
    /// con la tangente del punto, en S si hace falta. Con un arrastre,
    /// el vehículo sigue el rastro del cursor con arcos cortos de radio no
    /// menor que el límite (el mínimo o el del Volante) y termina en el clic
    /// (`Steering::Track`, con su rastro en `Trajectory::trails`; ver
    /// `steerline_engine::pursuit::Law::Track`), así que al resolverlo de nuevo
    /// el seguimiento se rehace desde donde parte el vehículo. Un clic que no
    /// se alcanza de ningún modo (dentro del círculo de giro, detrás) se
    /// rechaza.
    #[default]
    Free,
    /// Un arco de radio fijo (el del Volante o el mínimo) cuyo ángulo fija el
    /// clic; a menos de 1° de la dirección actual, un recto.
    Arc,
    /// El punto se proyecta sobre la dirección actual: siempre un recto.
    Straight,
}

/// Cómo se sigue una trayectoria elegida (Continuar y sus variantes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Resume {
    /// Continuar: se agrega a la misma trayectoria.
    #[default]
    Extend,
    /// Continuar como nueva: una trayectoria nueva que parte donde terminó la
    /// elegida, con sus unidades como las dejó, y la original no cambia.
    Branch,
    /// Copiar y continuar: una trayectoria nueva con los mismos pasos que la
    /// elegida, a la que se agregan los clics nuevos; la original no cambia.
    Copy,
}

/// La conducción en curso, guardada después de cada paso para que
/// `STLN FREE`, `STRAIGHT`, `ARC` y el cuadro `STEERING` la retomen (ver `Drive::switched`).
pub type Live = Arc<Mutex<Option<Drive>>>;

fn lock(live: &Live) -> MutexGuard<'_, Option<Drive>> {
    live.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone)]
pub struct Drive {
    vehicle: Vehicle,
    /// Unidades del dibujo por metro.
    scale: f64,
    meters_per_unit: f64,
    frame_every: f64,
    start: Option<Pose>,
    /// Clics aceptados, en metros.
    clicks: Vec<Click>,
    /// Cómo se condujo cada clic de `clicks`.
    steering: Vec<Steering>,
    /// Qué pasos de `clicks` cierran un clic del usuario, como
    /// `Trajectory::nodes`: vacío es que todos.
    nodes: Vec<bool>,
    /// Ajustes del volante de los clics libres que siguen.
    free: FreeSteer,
    /// La dirección δ de la primera unidad al final de lo conducido.
    steer: f64,
    /// Tramos resueltos de `clicks`.
    segments: Vec<Segment>,
    /// Recorrido (m) hasta el final de cada clic del usuario de `clicks`: donde
    /// van sus siluetas en la vista previa.
    click_ends: Vec<f64>,
    /// Continuar y Copiar una trayectoria desenganchada: su punto
    /// (`Trajectory::uncoupled_at`), contado en clics que se condujeron: 0 es
    /// el comienzo y j, el final del j-ésimo de `click_ends`. Desde ahí la
    /// vista previa lleva el tractor solo (`cut`). `None` si va enganchada.
    cut_click: Option<usize>,
    /// Recorrido (m) de `segments`, sumado paso por paso como en
    /// `geometry::solve_path_clicks`.
    travel: f64,
    /// Los rastros de `clicks`, como `Trajectory::trails`: vacío es sin rastros.
    trails: Vec<Vec<Click>>,
    /// Libre por arrastre: el rastro del cursor desde el último clic, en
    /// metros, y la persecución que va dando (ver `record_trail`); `None`
    /// mientras no hay rastro.
    pursuit: Option<Pursuit>,
    /// El punto del clic de dirección, hasta el primer movimiento del cursor
    /// tras él (ver `record_trail`).
    direction_point: Option<Click>,
    stage: Stage,
    /// Continuar: la trayectoria que se sigue, tal como está guardada.
    base: Option<Trajectory>,
    /// Continuar: cómo se sigue la que se elija.
    how: Resume,
    /// Cómo parte el vehículo, como `Trajectory::initial_units`: vacío es
    /// alineado.
    initial: Vec<[f64; 3]>,
    /// Continuar: las trayectorias que se pueden elegir. Se conservan tras
    /// elegir una: Ctrl+Z puede volver a pedirla.
    catalog: Arc<Catalog>,
    /// Por qué no se condujo el último clic, delante de la siguiente solicitud.
    note: Option<String>,
    ticket: Ticket<Change>,
    pub mode: Mode,
    /// Marcha atrás (botón Atrás): los clics siguientes los alcanza el centro
    /// del eje trasero, retrocediendo, en el mismo modo (`Steering::Reverse`).
    pub reverse: bool,
    /// El punto donde está el cursor, para el ángulo de la solicitud en modo arco.
    aim: Option<Click>,
    live: Live,
    /// El dibujo en que empezó: solo en él se retoma.
    drawing: DrawingId,
    /// El último clic que se alcanzó, si es un clic Libre sin arrastre
    /// (`Steering::Waypoint`): con articulación del bastidor, el clic Libre
    /// siguiente sin arrastre lo resuelve de nuevo hacia él
    /// (`geometry::toward`), como `geometry::walk`.
    last_waypoint: Option<Pending>,
    /// Cómo estaba la conducción antes de cada clic del usuario de esta
    /// conducción, del primero al último: Ctrl+Z la deja como antes del
    /// último (`Drive::step_back`).
    undo: Vec<Checkpoint>,
}

/// Lo que un clic del usuario cambia en la conducción, como estaba antes
/// de él.
#[derive(Debug, Clone)]
struct Checkpoint {
    /// Cuántos pasos había en `clicks` (y en `steering`), marcas en `nodes`
    /// y rastros en `trails`.
    steps: usize,
    nodes: usize,
    trails: usize,
    /// Desde qué tramo de `segments` va `tail`, los tramos que había desde
    /// ahí: un clic Libre por clics puede resolver de nuevo el clic anterior,
    /// cuyos tramos empiezan ahí.
    tail_from: usize,
    tail: Vec<Segment>,
    steer: f64,
    travel: f64,
    /// Cuántos finales de clic había en `click_ends`, y el último.
    click_ends: usize,
    last_end: Option<f64>,
    last_waypoint: Option<Pending>,
}

/// Cómo partió un clic Libre sin arrastre que se puede resolver de nuevo.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pending {
    step: Step,
    at: Pose,
    steer: f64,
    /// Desde qué tramo de `Drive::segments` van los suyos.
    segments: usize,
    /// El recorrido (m) antes de él.
    travel: f64,
}

/// Cómo se conduce un clic Libre hacia adelante (ver `Drive::libre`).
enum Libre {
    /// Un clic sin arrastre, o con el cursor llevado en recto hasta él.
    Point(PointPlan),
    /// Un clic sin arrastre que no se alcanza, y por qué.
    Refused(&'static str),
    /// Un arrastre: el punto guía sigue el rastro (`Steering::Track`).
    Drag(Planned),
}

/// Lo que da un clic Libre sin arrastre: el tramo del clic anterior resuelto
/// de nuevo hacia él, si cambia, y su propio tramo, desde `from` con `steer`.
struct PointPlan {
    previous: Option<Vec<Segment>>,
    from: Pose,
    steer: f64,
    segments: Vec<Segment>,
}

/// Un rastro que no se aparta de la recta hasta el clic más que esta
/// fracción de su largo (o un paso del rastro) va en recto.
const STRAIGHT_TRAIL: f64 = 0.02;

/// Distancia mínima del punto de dirección al inicial, en metros.
pub(crate) const MIN_DIRECTION: f64 = 0.01;

impl Drive {
    /// Conducción nueva de `vehicle` en el dibujo `doc`, en las unidades
    /// elegidas en Configuración o, si no, en las de `INSUNITS` (en metros si
    /// el dibujo no declara una unidad conocida; `units::for_new_trajectory`).
    pub fn start<D: Doc + ?Sized>(
        doc: &mut D,
        vehicle: Vehicle,
        frame_every: f64,
        free: FreeSteer,
        ticket: Ticket<Change>,
    ) -> Drive {
        let drawing = DrawingId::of(doc);
        let meters_per_unit = units::for_new_trajectory(doc);
        Drive {
            vehicle,
            scale: 1.0 / meters_per_unit,
            meters_per_unit,
            frame_every,
            start: None,
            clicks: Vec::new(),
            steering: Vec::new(),
            nodes: Vec::new(),
            free,
            steer: 0.0,
            segments: Vec::new(),
            click_ends: Vec::new(),
            cut_click: None,
            travel: 0.0,
            trails: Vec::new(),
            pursuit: None,
            direction_point: None,
            stage: Stage::Start,
            base: None,
            how: Resume::Extend,
            initial: Vec::new(),
            catalog: Arc::default(),
            note: None,
            ticket,
            mode: Mode::Free,
            reverse: false,
            aim: None,
            live: Live::default(),
            drawing,
            last_waypoint: None,
            undo: Vec::new(),
        }
    }

    /// Continuar: la trayectoria se elige con un clic en cualquiera de sus
    /// entidades. Las trayectorias del dibujo se leen ahora, porque al elegir
    /// el comando no tiene el dibujo a mano.
    #[cfg(test)]
    pub fn resume<D: Doc + ?Sized>(
        doc: &mut D,
        free: FreeSteer,
        ticket: Ticket<Change>,
    ) -> Result<Drive, String> {
        Drive::resume_as(doc, Resume::Extend, free, ticket)
    }

    /// `resume`, siguiendo la trayectoria elegida como dice `how`.
    pub fn resume_as<D: Doc + ?Sized>(
        doc: &mut D,
        how: Resume,
        free: FreeSteer,
        ticket: Ticket<Change>,
    ) -> Result<Drive, String> {
        let drawing = DrawingId::of(doc);
        let catalog = Catalog::load_some(doc)?;
        // Hasta elegir, cualquiera: en esa etapa no hay vista previa.
        let any = catalog
            .any()
            .cloned()
            .ok_or_else(|| tr!("drive", "no-paths"))?;
        Ok(Drive {
            vehicle: any.vehicle,
            scale: 1.0 / any.meters_per_unit,
            meters_per_unit: any.meters_per_unit,
            frame_every: any.frame_every,
            start: None,
            clicks: Vec::new(),
            steering: Vec::new(),
            nodes: Vec::new(),
            free,
            steer: 0.0,
            segments: Vec::new(),
            click_ends: Vec::new(),
            cut_click: None,
            travel: 0.0,
            trails: Vec::new(),
            pursuit: None,
            direction_point: None,
            stage: Stage::Pick,
            base: None,
            how,
            initial: Vec::new(),
            catalog: Arc::new(catalog),
            note: None,
            ticket,
            mode: Mode::Free,
            reverse: false,
            aim: None,
            live: Live::default(),
            drawing,
            last_waypoint: None,
            undo: Vec::new(),
        })
    }

    /// La conducción se guarda en `live` ahora y después de cada paso.
    ///
    /// Un comando interactivo de Steerline pide puntos (su `input_kind` queda
    /// en `Point`) y no recibe texto ni opciones: lo escrito mientras pide un
    /// punto se rechaza como punto no válido. Lo
    /// único que llega al complemento es un comando (un botón de la cinta),
    /// y OCS suelta la conducción antes de pasárselo. Por eso la conducción
    /// queda guardada aquí y `STLN FREE`, `STRAIGHT`, `ARC` o `RESUME` (el
    /// cuadro `STEERING`) la retoman.
    pub fn parked_in(self, live: Live) -> Drive {
        let drive = Drive { live, ..self };
        drive.park();
        drive
    }

    fn park(&self) {
        *lock(&self.live) = Some(self.clone());
    }

    /// Esta conducción, retomada en el modo `mode` (`None` conserva el que
    /// tenía), con los ajustes `free` y el boleto `ticket`.
    pub fn switched(self, mode: Option<Mode>, free: FreeSteer, ticket: Ticket<Change>) -> Drive {
        let mode = mode.unwrap_or(self.mode);
        let mut drive = Drive {
            ticket,
            mode,
            free,
            note: None,
            ..self
        };
        // El rastro se rehace desde el último clic, con los ajustes nuevos.
        drive.clear_trail();
        drive.park();
        drive
    }

    /// Si `STLN FREE`, `STRAIGHT`, `ARC` o `RESUME` pueden retomarla en la pestaña
    /// `tab`: ningún otro comando de Steerline empezó después de ella. Que la
    /// pestaña tenga aún el mismo dibujo lo dice `belongs_to`.
    pub fn resumable_in(&self, tab: u64) -> bool {
        self.is_current() && self.ticket.tab() == tab
    }

    /// Las posturas con que parte el vehículo, si no es alineado.
    fn initial_poses(&self) -> Option<Vec<UnitPose>> {
        store::unit_poses(&self.vehicle, &self.initial)
    }

    /// Dónde se desengancha, en m de recorrido, con `click_ends` el recorrido
    /// hasta el final de cada clic que se condujo: el comienzo, o el final del
    /// clic del punto (`cut_click`). `None` si va enganchada.
    fn cut(&self, click_ends: &[f64]) -> Option<f64> {
        match self.cut_click? {
            0 => Some(0.0),
            j => click_ends.get(j - 1).copied(),
        }
    }

    /// Radio mínimo (m) del centro del eje delantero de su vehículo.
    pub fn min_radius(&self) -> f64 {
        self.vehicle.min_front_axle_radius()
    }

    /// Si ningún otro comando de Steerline empezó después de ella.
    pub fn is_current(&self) -> bool {
        self.ticket.is_current()
    }

    /// Si empezó en el dibujo `here`.
    pub fn belongs_to(&self, here: &DrawingId) -> bool {
        self.drawing == *here
    }

    /// Cuántos clics del usuario hay en `clicks` (como `Trajectory::node_ends`).
    #[cfg(test)]
    fn user_clicks(&self) -> usize {
        if self.nodes.is_empty() {
            self.clicks.len()
        } else {
            self.nodes.iter().filter(|&&node| node).count()
        }
    }

    /// Los ajustes con que el punto guía sigue el rastro, con el vehículo, el
    /// radio del Volante y el sentido de marcha actuales: hacia adelante, el
    /// seguimiento del rastro (`Law::Track`); en marcha atrás, la persecución.
    fn settings(&self) -> Settings {
        if self.reverse {
            Settings::new(&self.vehicle, self.free.radius, true)
        } else {
            Settings::track(&self.vehicle, self.free.radius)
        }
    }

    /// El paso mínimo del rastro del cursor: max(0,25 m; L/20), con L la
    /// distancia entre ejes.
    fn trail_step(&self) -> f64 {
        self.settings().step
    }

    /// El rastro del cursor desde el último clic (sin el punto de partida).
    fn trail(&self) -> &[Click] {
        self.pursuit.as_ref().map_or(&[], Pursuit::trail)
    }

    /// Cómo se conduce un clic Libre con su rastro, en el sentido actual.
    fn pursuit_steering(&self) -> Steering {
        let radius = self.free.radius;
        if self.reverse {
            Steering::Reverse(Reverse::Pursuit { radius })
        } else {
            Steering::Track { radius }
        }
    }

    /// Cómo se conduce un clic en el modo actual, en el sentido actual (en el
    /// Libre, un clic sin rastro).
    fn steering_now(&self) -> Steering {
        let radius = self.free.radius;
        match (self.mode, self.reverse) {
            (Mode::Free, false) => Steering::Waypoint { radius },
            (Mode::Arc, false) => Steering::FixedArc { radius },
            (Mode::Straight, false) => Steering::Arc,
            (Mode::Free, true) => Steering::Reverse(Reverse::Follow { radius }),
            (Mode::Arc, true) => Steering::Reverse(Reverse::FixedArc { radius }),
            (Mode::Straight, true) => Steering::Reverse(Reverse::Straight),
        }
    }

    /// El punto guía con el eje delantero en `at` y la dirección `steer`: ese
    /// mismo eje hacia adelante; en marcha atrás, el centro del eje trasero,
    /// con el rumbo de su marcha.
    fn guide(&self, at: Pose, steer: f64) -> Pose {
        if self.reverse {
            self.vehicle.reverse_guide(at, steer)
        } else {
            at
        }
    }

    /// El punto al que se conduce desde `at` (con la dirección `steer`) al
    /// dar `click`: en modo recto, su proyección sobre la dirección de marcha
    /// del punto guía.
    fn aimed(&self, at: Pose, steer: f64, click: Click) -> Click {
        match self.mode {
            Mode::Free | Mode::Arc => click,
            Mode::Straight => {
                let at = self.guide(at, steer);
                let (sin, cos) = at.heading.sin_cos();
                let ahead = (click.x - at.x) * cos + (click.y - at.y) * sin;
                Click {
                    x: at.x + ahead * cos,
                    y: at.y + ahead * sin,
                }
            }
        }
    }

    /// Lo que hay que escribir al terminar: la trayectoria nueva, o la que se
    /// continúa con sus clics nuevos. Nada si no hay un tramo nuevo.
    fn change(&self) -> Option<Change> {
        let start = self.start?;
        let kept = self.base.as_ref().map_or(0, |b| b.clicks.len());
        // Una copia sin clics nuevos se escribe igual: es la copia pedida.
        if self.clicks.len() <= kept && self.how != Resume::Copy {
            return None;
        }
        let copy = self.how == Resume::Copy;
        let after = Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: self.vehicle.clone(),
            meters_per_unit: self.meters_per_unit,
            start,
            clicks: self.clicks.clone(),
            steering: self.steering.clone(),
            nodes: self.nodes.clone(),
            trails: self.trails.clone(),
            frame_every: self.frame_every,
            entities: Vec::new(),
            // Seguir una trayectoria conserva su ficha; si era una plantilla,
            // seguirla la vuelve una trayectoria común.
            // Una copia es otra trayectoria: su ficha, si no, quedaría encima
            // de la del original.
            stamp: self.base.as_ref().filter(|_| !copy).and_then(|b| b.stamp),
            // Una copia a la que no se agregó nada sigue siendo la plantilla.
            template: self
                .base
                .as_ref()
                .filter(|b| copy && self.clicks.len() == b.clicks.len())
                .and_then(|b| b.template),
            // Seguirla cambia la trayectoria: `edit::apply` avisa que se
            // borró su simulación, si tenía.
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            // El perfil de velocidad se rehace con el recorrido nuevo. Una
            // copia es otra trayectoria: su gráfico quedaría encima del de la
            // original, como la ficha.
            profile: self.base.as_ref().filter(|_| !copy).and_then(|b| b.profile),
            initial_units: self.initial.clone(),
            model_3d: self.base.as_ref().is_some_and(|t| t.model_3d),
            // Continuar y Copiar conservan el punto de desenganche, con el
            // vehículo completo; Continuar como nueva no tiene `base`: parte
            // con el tractor solo (`branch_from`).
            uncoupled_at: self.base.as_ref().and_then(|b| b.uncoupled_at),
            // Los choques se buscan de nuevo con el recorrido nuevo. Una copia es otra
            // trayectoria: sus marcas quedarían encima de las de la original, como el
            // perfil.
            clearance: self
                .base
                .as_ref()
                .filter(|_| !copy)
                .and_then(|b| b.clearance.clone()),
        };
        Some(match &self.base {
            Some(before) if !copy => Change::Redo {
                before: before.clone(),
                after,
            },
            _ => Change::New(after),
        })
    }

    /// Donde está el centro del eje delantero tras los tramos aceptados.
    fn at(&self) -> Option<Pose> {
        self.start.map(|s| end_pose(s, &self.segments))
    }

    /// Agrega el tramo hasta `click`, o deja el error de por qué no. En el modo
    /// libre, el tramo es el rastro seguido más el clic. Un clic aceptado
    /// guarda cómo estaba la conducción antes de él, para Ctrl+Z.
    fn add(&mut self, click: Click) {
        let before = self.checkpoint();
        self.drive_to(click);
        if self.clicks.len() > before.steps {
            self.undo.push(before);
        }
    }

    fn drive_to(&mut self, click: Click) {
        if self.mode == Mode::Free {
            self.aim = None;
            match self.libre(click) {
                Some(Libre::Point(plan)) => self.add_point(plan, click),
                Some(Libre::Refused(reason)) => self.note = Some(self.refusal(reason)),
                Some(Libre::Drag(planned)) => self.add_planned(planned, click),
                None => {}
            }
        } else if let Some(at) = self.at() {
            self.add_as(at, click, self.steering_now());
        }
    }

    /// Cómo se conduce un clic Libre en `click`. Hacia adelante, sin arrastre
    /// o con el cursor llevado en recto hasta él (`straight`), es un clic
    /// `Steering::Waypoint` (`point`); si así no se alcanza y hubo rastro, el
    /// arrastre. Con un rastro que no va en recto, y en marcha atrás, el
    /// arrastre (`plan`). Es lo mismo en la vista previa y en el clic.
    fn libre(&self, click: Click) -> Option<Libre> {
        let planned = self.plan(click)?;
        if !self.reverse && (planned.kept == 0 || self.straight(planned.kept, click)) {
            match self.point(click) {
                Ok(plan) => return Some(Libre::Point(plan)),
                Err(reason) if planned.kept == 0 => return Some(Libre::Refused(reason)),
                Err(_) => {}
            }
        }
        Some(Libre::Drag(planned))
    }

    /// Si los primeros `kept` puntos del rastro van en recto hasta `click`:
    /// ninguno se aparta de la recta desde el primero de ellos hasta el clic
    /// más que un paso del rastro o el 2 % de su largo. Así llega el cursor
    /// de un clic al siguiente; el salto del vehículo al punto de dirección,
    /// antes del primer punto del rastro, no cuenta.
    fn straight(&self, kept: usize, click: Click) -> bool {
        let trail = &self.trail()[..kept.min(self.trail().len())];
        let Some(&first) = trail.first() else {
            return true;
        };
        let (dx, dy) = (click.x - first.x, click.y - first.y);
        let chord = dx.hypot(dy);
        let tolerance = self.trail_step().max(STRAIGHT_TRAIL * chord);
        trail.iter().all(|p| {
            let t = if chord > 0.0 {
                (((p.x - first.x) * dx + (p.y - first.y) * dy) / (chord * chord)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let on = Click {
                x: first.x + t * dx,
                y: first.y + t * dy,
            };
            distance(*p, on) <= tolerance
        })
    }

    /// Un clic Libre sin arrastre en `click` (`Steering::Waypoint`): el giro
    /// detenido y el arco con el volante fijo desde donde quedó el vehículo
    /// (`geometry::solve_step`). Con articulación del bastidor, si el último
    /// clic también lo fue, antes se resuelve de nuevo hacia este
    /// (`geometry::toward`), si así este se alcanza; si no, queda como estaba.
    /// El motivo, si no se alcanza.
    fn point(&self, click: Click) -> Result<PointPlan, &'static str> {
        let step = (click, self.steering_now());
        if let Some(p) = self.last_waypoint {
            let solved = &self.segments[p.segments..];
            if let Some((previous, from, steer)) =
                geometry::toward(&self.vehicle, p.at, p.steer, p.step, step, solved)
            {
                if let Solved::Segments(segments) = solve_step(&self.vehicle, from, steer, step) {
                    return Ok(PointPlan {
                        previous: Some(previous),
                        from,
                        steer,
                        segments,
                    });
                }
            }
        }
        let from = self.at().ok_or(steerline_engine::path::TOO_CLOSE)?;
        match solve_step(&self.vehicle, from, self.steer, step) {
            Solved::Segments(segments) | Solved::Clamped { segments, .. } => Ok(PointPlan {
                previous: None,
                from,
                steer: self.steer,
                segments,
            }),
            Solved::Rejected(reason) => Err(reason),
        }
    }

    /// Agrega el clic Libre sin arrastre `click` como lo da `plan`: primero
    /// el tramo del clic anterior resuelto de nuevo, si cambió.
    fn add_point(&mut self, plan: PointPlan, click: Click) {
        let Some(segments) = self.admitted(Solved::Segments(plan.segments)) else {
            return;
        };
        if let (Some(previous), Some(p)) = (plan.previous, self.last_waypoint) {
            self.segments.truncate(p.segments);
            self.travel = p.travel + previous.iter().map(length).sum::<f64>();
            self.segments.extend(previous);
            if let Some(end) = self.click_ends.last_mut() {
                *end = self.travel;
            }
            self.steer = plan.steer;
        }
        self.accept(
            plan.from,
            (click, self.steering_now()),
            segments,
            Vec::new(),
        );
    }

    /// Agrega el tramo de un clic `click` desde `at` conducido con `steering`,
    /// sin rastro.
    fn add_as(&mut self, at: Pose, click: Click, steering: Steering) {
        self.aim = None;
        let click = self.aimed(at, self.steer, click);
        let step = (click, steering);
        let solved = solve_step(&self.vehicle, at, self.steer, step);
        let Some(segments) = self.admitted(solved) else {
            return;
        };
        self.accept(at, step, segments, Vec::new());
    }

    /// Agrega el clic Libre arrastrado `click` como lo conduce `planned`: un
    /// paso `Steering::Track` (en marcha atrás, `Reverse::Pursuit`) con lo que
    /// va del rastro antes del clic, o, sin rastro en marcha atrás, un paso
    /// `Reverse::Follow`; o deja el error de por qué no, y entonces el rastro
    /// se conserva.
    fn add_planned(&mut self, planned: Planned, click: Click) {
        let Some(at) = self.at() else {
            return;
        };
        let solved = match &self.pursuit {
            Some(pursuit) => planned.solved(pursuit),
            None => planned.last.clone(),
        };
        let Some(segments) = self.admitted(solved) else {
            return;
        };
        let (step, trail) = if planned.kept == 0 {
            ((click, self.steering_now()), Vec::new())
        } else {
            let trail = self.trail()[..planned.kept].to_vec();
            ((click, self.pursuit_steering()), trail)
        };
        self.accept(at, step, segments, trail);
    }

    /// Los tramos de un clic resuelto como `solved`; `None`, con el error, si
    /// no se conduce.
    fn admitted(&mut self, solved: Solved) -> Option<Vec<Segment>> {
        let segments = match solved {
            Solved::Segments(segments) | Solved::Clamped { segments, .. } => segments,
            Solved::Rejected(reason) => {
                self.note = Some(self.refusal(reason));
                return None;
            }
        };
        // El tope de un clic vale para todo su tramo: el rastro y el clic.
        if let Some(travel) = geometry::too_long(&segments) {
            self.note = Some(geometry::too_long_note(travel));
            return None;
        }
        Some(segments)
    }

    /// Por qué no se conduce un clic que `solve_step` rechazó por `reason`.
    fn refusal(&self, reason: &str) -> String {
        if self.reverse {
            return Self::reverse_refusal(reason);
        }
        match reason {
            steerline_engine::path::BEHIND => tr!("drive", "point-behind"),
            steerline_engine::path::TOO_CLOSE => tr!("drive", "point-too-close"),
            steerline_engine::path::INSIDE_CIRCLE => tr!("drive", "point-inside-circle"),
            _ => tr!("drive", "cannot-drive-there"),
        }
    }

    /// `refusal` en marcha atrás: lo que cuenta es el eje trasero.
    fn reverse_refusal(reason: &str) -> String {
        match reason {
            steerline_engine::reverse::AHEAD => tr!("drive", "point-ahead-of-rear-axle"),
            steerline_engine::path::TOO_CLOSE => tr!("drive", "point-too-close-to-rear-axle"),
            steerline_engine::reverse::INSIDE => tr!("drive", "point-inside-rear-circle"),
            _ => tr!("drive", "cannot-reverse-there"),
        }
    }

    /// Da por conducido el clic del usuario `step` resuelto desde `at` como
    /// `segments`, con su rastro `trail` (vacío si no es `Pursuit`), y vacía
    /// el rastro.
    fn accept(&mut self, at: Pose, step: Step, segments: Vec<Segment>, trail: Vec<Click>) {
        if !(trail.is_empty() && self.trails.is_empty()) {
            self.trails.resize(self.clicks.len(), Vec::new());
            self.trails.push(trail);
        }
        let start = Pending {
            step,
            at,
            steer: self.steer,
            segments: self.segments.len(),
            travel: self.travel,
        };
        self.last_waypoint = matches!(step.1, Steering::Waypoint { .. }).then_some(start);
        self.steer = steer_after(&self.vehicle, at, self.steer, &segments);
        self.clicks.push(step.0);
        self.steering.push(step.1);
        if !self.nodes.is_empty() {
            self.nodes.push(true);
        }
        self.travel += segments.iter().map(length).sum::<f64>();
        self.click_ends.push(self.travel);
        self.segments.extend(segments);
        self.clear_trail();
    }

    fn clear_trail(&mut self) {
        self.pursuit = None;
    }

    /// Cómo se conduce un clic Libre en `click` tras el arrastre (ver
    /// `Pursuit::plan`): el seguimiento del rastro (en marcha atrás, la
    /// persecución) y el arco tangente hasta el clic. Es lo mismo en la vista
    /// previa y en el clic, y lo mismo que da resolver de nuevo el paso
    /// guardado (`pursuit::solve_planned`).
    fn plan(&self, click: Click) -> Option<Planned> {
        Some(match &self.pursuit {
            Some(pursuit) => pursuit.plan(&self.vehicle, click),
            None => {
                let at = self.at()?;
                Pursuit::new(&self.vehicle, at, self.steer, self.settings())
                    .plan(&self.vehicle, click)
            }
        })
    }

    /// Libre por arrastre: agrega `cursor` al rastro y el seguimiento avanza
    /// por él (ver `Pursuit::record`): entra si se aleja al menos `trail_step`
    /// del último punto y queda adelante; si queda detrás de la dirección con
    /// que llega el rastro, el rastro vuelve hasta el último punto desde el que
    /// queda adelante. Detrás del vehículo, no entra. El rastro no pasa de
    /// `MAX_CLICK_TRAVEL` de largo, el tope de un clic.
    fn record_trail(&mut self, cursor: Click) {
        if self.mode != Mode::Free || self.stage != Stage::Next {
            return;
        }
        // El primer movimiento tras el clic de dirección suele caer en ese
        // mismo punto, justo adelante: no es parte del arrastre.
        if let Some(direction) = self.direction_point.take() {
            if distance(cursor, direction) < self.trail_step() {
                return;
            }
        }
        if self.pursuit.is_none() {
            let Some(at) = self.at() else {
                return;
            };
            self.pursuit = Some(Pursuit::new(&self.vehicle, at, self.steer, self.settings()));
        }
        if let Some(pursuit) = self.pursuit.as_mut() {
            pursuit.record(&self.vehicle, cursor);
        }
    }

    /// Toma la trayectoria `t` para seguirla desde donde terminó.
    fn take_up(&mut self, t: Trajectory) {
        let steps = t.steps();
        // Los tramos y la dirección final, como al conducir: cada clic desde
        // donde quedó el vehículo y con la dirección que dejó el anterior.
        // La de partida: 0, o la que dejó la trayectoria a la que sigue.
        let mut steer = t.start_steer();
        let mut segments = Vec::new();
        let mut travel = 0.0;
        let mut last_waypoint = None;
        let walked = geometry::walk(&t.vehicle, t.start, steer, &steps, &t.trails);
        // Los clics que se alcanzan: los demás se saltan, como al dibujarla.
        let ends = geometry::walked_ends(&walked, &t.node_ends());
        let click_ends = ends.iter().copied().flatten().collect();
        // El punto de desenganche (`Trajectory::uncoupled_at`), que Continuar
        // y Copiar conservan: el comienzo, o el final de su clic si se
        // alcanza. Continuar como nueva parte con el tractor solo, sin punto
        // (`branch_from`).
        let cut_click = t
            .uncoupled_at
            .filter(|_| self.how != Resume::Branch && t.vehicle.units.len() >= 2)
            .filter(|&k| geometry::cut_from(&ends, k).is_some())
            .map(|k| ends[..k].iter().flatten().count());
        for (w, &step) in walked.into_iter().zip(&steps) {
            if let Solved::Segments(more) | Solved::Clamped { segments: more, .. } = w.solved {
                let start = Pending {
                    step,
                    at: w.at,
                    steer: w.steer,
                    segments: segments.len(),
                    travel,
                };
                last_waypoint = matches!(step.1, Steering::Waypoint { .. }).then_some(start);
                steer = steer_after(&t.vehicle, w.at, w.steer, &more);
                travel += more.iter().map(length).sum::<f64>();
                segments.extend(more);
            }
        }
        self.vehicle = t.vehicle.clone();
        self.meters_per_unit = t.meters_per_unit;
        self.scale = 1.0 / t.meters_per_unit;
        self.start = Some(t.start);
        self.clicks = t.clicks.clone();
        self.steering = steps.iter().map(|&(_, s)| s).collect();
        self.nodes = t.nodes.clone();
        self.trails = t.trails.clone();
        self.steer = steer;
        self.segments = segments;
        self.click_ends = click_ends;
        self.cut_click = cut_click;
        self.travel = travel;
        self.last_waypoint = last_waypoint;
        self.clear_trail();
        self.initial = t.initial_units.clone();
        self.stage = Stage::Next;
        match self.how {
            Resume::Extend | Resume::Copy => self.base = Some(t),
            Resume::Branch => self.branch_from(&t),
        }
    }

    /// Continuar como nueva: parte donde terminó `t`, en su postura final y con
    /// las unidades del vehículo como las deja (no alineadas), sin ningún clic
    /// todavía. Es una trayectoria nueva: no hay `base` que reescribir. De una
    /// trayectoria desenganchada parte el tractor solo, que es el que termina
    /// su recorrido.
    fn branch_from(&mut self, t: &Trajectory) {
        let end = self.at().unwrap_or(t.start);
        self.start = Some(end);
        if let Some(tractor) = geometry::cut_at(t).and_then(|_| t.vehicle.without_trailers()) {
            self.vehicle = tractor;
        }
        self.initial = geometry::end_units(t);
        self.clicks.clear();
        self.steering.clear();
        self.nodes.clear();
        self.trails.clear();
        self.segments.clear();
        self.click_ends.clear();
        self.travel = 0.0;
        self.last_waypoint = None;
        // Las ruedas siguen como las dejó: la dirección que dan el rumbo final
        // y la carrocería, como la calcula `Trajectory::start_steer` al
        // redibujarla.
        self.steer = store::start_steer(&self.vehicle, end, &self.initial);
        self.base = None;
    }

    fn preview(&self, cursor: Click) -> Vec<PreviewWire> {
        self.preview_as(cursor, self.steering_now())
    }

    /// `preview`, con `steering` en lugar de la forma de conducir del modo.
    fn preview_as(&self, cursor: Click, steering: Steering) -> Vec<PreviewWire> {
        let Some(start) = self.start else {
            return Vec::new();
        };
        match self.stage {
            Stage::Pick | Stage::Start => Vec::new(),
            Stage::Direction => {
                let (dx, dy) = (cursor.x - start.x, cursor.y - start.y);
                if dx.hypot(dy) < MIN_DIRECTION {
                    return Vec::new();
                }
                let pose = Pose {
                    heading: dy.atan2(dx),
                    ..start
                };
                geometry::path_wires(
                    &self.vehicle,
                    self.frame_every,
                    self.scale,
                    &Path {
                        start: pose,
                        segments: Vec::new(),
                    },
                )
            }
            Stage::Next => {
                // Lo mismo que daría un clic en el cursor (`add`): en el modo
                // libre, el clic sin arrastre (con el anterior resuelto de
                // nuevo) o el rastro seguido y el paso hasta el cursor.
                let libre = if self.mode == Mode::Free && steering.is_follow() {
                    self.libre(cursor)
                } else {
                    None
                };
                let (plan, point) = match libre {
                    Some(Libre::Drag(planned)) => (Some(planned), None),
                    Some(Libre::Point(point)) => (None, Some(Ok(point))),
                    Some(Libre::Refused(reason)) => (None, Some(Err(reason))),
                    None => (None, None),
                };
                if let Some(point) = point {
                    return self.point_wires(start, cursor, point);
                }
                let (from, steer, solved) = match &plan {
                    Some(plan) => (plan.from, plan.steer, plan.last.clone()),
                    None => {
                        let Some(at) = self.at() else {
                            return Vec::new();
                        };
                        let cursor = self.aimed(at, self.steer, cursor);
                        let solved = solve_step(&self.vehicle, at, self.steer, (cursor, steering));
                        (at, self.steer, solved)
                    }
                };
                let cursor = self.aimed(from, steer, cursor);
                // La línea roja hacia un punto que no se alcanza sale del punto guía.
                let mark_from = match solved {
                    Solved::Rejected(_) => self.guide(from, steer),
                    _ => from,
                };
                let extra = geometry::click_wires(mark_from, cursor, &solved, self.scale);
                let tentative = match solved {
                    Solved::Segments(s) | Solved::Clamped { segments: s, .. } => s,
                    Solved::Rejected(_) => Vec::new(),
                };
                // Con el cursor lejos, se simulan solo los primeros
                // `PREVIEW_REACH` metros del tramo hacia él; el resto del
                // recorrido se ve como eje.
                let committed = self.travel;
                let mut segments = self.segments.clone();
                if let Some(plan) = &plan {
                    if let Some(pursuit) = &self.pursuit {
                        segments.extend_from_slice(&pursuit.segments()[..plan.stable]);
                    }
                    segments.extend_from_slice(&plan.extra);
                }
                segments.extend(tentative);
                // Una silueta por clic del usuario, no por punto del rastro.
                // Desenganchada, el tractor solo después del punto.
                let mut wires = geometry::bounded_wires_from(
                    &self.vehicle,
                    self.frame_every,
                    self.scale,
                    &Path { start, segments },
                    committed + PREVIEW_REACH,
                    &self.click_ends,
                    self.initial_poses().as_deref(),
                    self.cut(&self.click_ends),
                );
                wires.extend(extra);
                wires
            }
        }
    }
}

impl Drive {
    /// La vista previa de un clic Libre sin arrastre en `cursor`, como lo da
    /// `point` (o su rechazo): el clic anterior resuelto de nuevo, si cambia,
    /// y el arco hasta el cursor, o la línea roja hasta él.
    fn point_wires(
        &self,
        start: Pose,
        cursor: Click,
        point: Result<PointPlan, &'static str>,
    ) -> Vec<PreviewWire> {
        let Some(at) = self.at() else {
            return Vec::new();
        };
        let (mut segments, mut click_ends, mut committed) =
            (self.segments.clone(), self.click_ends.clone(), self.travel);
        let (from, solved) = match point {
            Ok(plan) => {
                if let (Some(previous), Some(p)) = (plan.previous, self.last_waypoint) {
                    segments.truncate(p.segments);
                    committed = p.travel + previous.iter().map(length).sum::<f64>();
                    segments.extend(previous);
                    if let Some(end) = click_ends.last_mut() {
                        *end = committed;
                    }
                }
                (plan.from, Solved::Segments(plan.segments))
            }
            Err(reason) => (at, Solved::Rejected(reason)),
        };
        let extra = geometry::click_wires(from, cursor, &solved, self.scale);
        if let Solved::Segments(s) = solved {
            segments.extend(s);
        }
        // El punto va al final de su clic tal como queda con este, si se
        // resolvió de nuevo.
        let mut wires = geometry::bounded_wires_from(
            &self.vehicle,
            self.frame_every,
            self.scale,
            &Path { start, segments },
            committed + PREVIEW_REACH,
            &click_ends,
            self.initial_poses().as_deref(),
            self.cut(&click_ends),
        );
        wires.extend(extra);
        wires
    }
}

fn distance(a: Click, b: Click) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Una velocidad en km/h para un texto: sin decimales si es entera.
pub(crate) fn speed_text(kmh: f64) -> String {
    if kmh.fract() == 0.0 {
        format!("{kmh:.0}")
    } else {
        crate::i18n::shortest(kmh)
    }
}

impl Drive {
    /// El radio del modo libre para la solicitud, con su rótulo: «radio
    /// mínimo» si es el del vehículo, «radio» si lo sube el valor fijado.
    fn free_radius_text(&self) -> String {
        let (min, used) = if self.reverse {
            (
                self.vehicle.min_rear_axle_radius(),
                steerline_engine::reverse::rear_radius(&self.vehicle, self.free.radius),
            )
        } else {
            (
                self.vehicle.min_front_axle_radius(),
                geometry::fixed_arc_radius(&self.vehicle, self.free.radius),
            )
        };
        let text = decimal(used);
        match (self.reverse, used > min + 1e-9) {
            (false, true) => tr!("drive", "radius", value = text),
            (false, false) => tr!("drive", "min-radius", value = text),
            (true, true) => tr!("drive", "rear-radius", value = text),
            (true, false) => tr!("drive", "min-rear-radius", value = text),
        }
    }

    /// El radio (m) del arco del modo arco: el del eje delantero hacia
    /// adelante y el del eje trasero en marcha atrás.
    fn arc_radius(&self) -> f64 {
        if self.reverse {
            steerline_engine::reverse::rear_radius(&self.vehicle, self.free.radius)
        } else {
            geometry::fixed_arc_radius(&self.vehicle, self.free.radius)
        }
    }

    /// El ángulo y el radio del modo arco, para la solicitud. Con el cursor,
    /// el ángulo en grados enteros del arco que daría un clic ahí: 0 a menos
    /// de 1° del rumbo (que da un recto), y sin pasar de 359°, el mayor arco
    /// que se dibuja. OCS vuelve a pedir la solicitud de un complemento solo
    /// tras un clic, así que sin cursor se dicen el radio y el ángulo del
    /// último arco dibujado, nunca un 0° inventado.
    fn arc_text(&self) -> String {
        let radius = self.arc_radius();
        if let (Some(at), Some(aim)) = (self.at(), self.aim) {
            let aim = self.aimed(at, self.steer, aim);
            let guide = self.guide(at, self.steer);
            let degrees = steerline_engine::path::arc_degrees(guide, aim, radius).round();
            let (degrees, value) = (degrees.min(359.0).to_string(), decimal(radius));
            return if self.reverse {
                tr!("drive", "rear-arc-of", degrees = degrees, value = value)
            } else {
                tr!("drive", "arc-of", degrees = degrees, value = value)
            };
        }
        let last = match (self.steering.last(), self.segments.last()) {
            (Some(Steering::FixedArc { .. }), Some(Segment::Arc { sweep, .. })) => {
                Some(sweep.abs().to_degrees().round().min(359.0))
            }
            (
                Some(Steering::Reverse(Reverse::FixedArc { .. })),
                Some(Segment::Reverse {
                    length, curvature, ..
                }),
            ) => Some((length * curvature).abs().to_degrees().round().min(359.0)),
            _ => None,
        };
        let value = decimal(radius);
        match (last, self.reverse) {
            (Some(degrees), false) => tr!(
                "drive",
                "radius-last-arc",
                value = value,
                degrees = degrees.to_string()
            ),
            (Some(degrees), true) => tr!(
                "drive",
                "rear-radius-last-arc",
                value = value,
                degrees = degrees.to_string()
            ),
            (None, false) => tr!("drive", "radius", value = value),
            (None, true) => tr!("drive", "rear-radius", value = value),
        }
    }
}

impl Drive {
    /// Cómo está la conducción ahora, antes de un clic del usuario.
    fn checkpoint(&self) -> Checkpoint {
        let tail_from = self
            .last_waypoint
            .map_or(self.segments.len(), |p| p.segments);
        Checkpoint {
            steps: self.clicks.len(),
            nodes: self.nodes.len(),
            trails: self.trails.len(),
            tail_from,
            tail: self.segments[tail_from..].to_vec(),
            steer: self.steer,
            travel: self.travel,
            click_ends: self.click_ends.len(),
            last_end: self.click_ends.last().copied(),
            last_waypoint: self.last_waypoint,
        }
    }

    /// Deja la conducción como estaba en `c`, antes de un clic.
    fn restore(&mut self, c: Checkpoint) {
        self.clicks.truncate(c.steps);
        self.steering.truncate(c.steps);
        self.nodes.truncate(c.nodes);
        self.trails.truncate(c.trails);
        self.segments.truncate(c.tail_from);
        self.segments.extend(c.tail);
        self.steer = c.steer;
        self.travel = c.travel;
        self.click_ends.truncate(c.click_ends);
        if let (Some(end), Some(last)) = (c.last_end, self.click_ends.last_mut()) {
            *last = end;
        }
        self.last_waypoint = c.last_waypoint;
    }

    /// Si sigue una trayectoria elegida (Continuar y sus variantes).
    fn continues(&self) -> bool {
        self.base.is_some() || self.how != Resume::Extend
    }

    /// Vuelve a pedir la trayectoria que se sigue, como al empezar.
    fn back_to_pick(&mut self) {
        self.stage = Stage::Pick;
        self.start = None;
        self.base = None;
        self.initial.clear();
        self.clicks.clear();
        self.steering.clear();
        self.nodes.clear();
        self.trails.clear();
        self.segments.clear();
        self.click_ends.clear();
        self.cut_click = None;
        self.travel = 0.0;
        self.steer = 0.0;
        self.last_waypoint = None;
    }

    /// Ctrl+Z: deshace el último paso de esta conducción. El último clic;
    /// sin clics nuevos, al seguir una trayectoria, la trayectoria elegida
    /// y, en una conducción nueva, el clic de dirección y después el punto
    /// inicial. `false` si no queda ninguno.
    fn step_back(&mut self) -> bool {
        match self.stage {
            Stage::Next => match self.undo.pop() {
                Some(checkpoint) => self.restore(checkpoint),
                None if self.continues() => self.back_to_pick(),
                None => self.stage = Stage::Direction,
            },
            Stage::Direction => {
                self.start = None;
                self.stage = Stage::Start;
            }
            Stage::Start | Stage::Pick => return false,
        }
        self.note = None;
        self.aim = None;
        self.direction_point = None;
        self.clear_trail();
        true
    }

    /// Esta conducción con el sentido de marcha cambiado (botón Atrás); el
    /// rastro del Libre se descarta.
    pub fn toggled_reverse(self) -> Drive {
        let mut drive = Drive {
            reverse: !self.reverse,
            note: None,
            ..self
        };
        drive.clear_trail();
        drive.park();
        drive
    }

    /// La solicitud del siguiente punto en marcha atrás.
    fn reverse_prompt(&self) -> String {
        match self.mode {
            Mode::Free => tr!(
                "drive",
                "next-reverse-free",
                radius = self.free_radius_text()
            ),
            Mode::Arc => tr!("drive", "next-reverse-arc", arc = self.arc_text()),
            Mode::Straight => tr!("drive", "next-reverse-straight"),
        }
    }
}

impl InteractiveCommand for Drive {
    fn prompt(&self) -> String {
        let ask = match self.stage {
            Stage::Pick => match self.how {
                Resume::Extend => tr!("drive", "pick-path-to-continue"),
                Resume::Branch => tr!("drive", "pick-path-to-branch"),
                Resume::Copy => tr!("drive", "pick-path-to-copy"),
            },
            Stage::Start => tr!("drive", "start-point"),
            Stage::Direction => tr!("drive", "start-direction"),
            Stage::Next if self.reverse => self.reverse_prompt(),
            Stage::Next => match self.mode {
                Mode::Free => tr!("drive", "next-free", radius = self.free_radius_text()),
                Mode::Arc => tr!("drive", "next-arc", arc = self.arc_text()),
                Mode::Straight => tr!("drive", "next-straight"),
            },
        };
        match &self.note {
            Some(note) => format!("{note} {ask}"),
            None => ask,
        }
    }

    fn on_point(&mut self, pt: [f64; 3]) -> CommandStep {
        self.note = None;
        self.aim = None;
        let Some(click) = units::in_metres(pt, self.meters_per_unit) else {
            self.note = Some(tr!("common", "point-not-valid"));
            return CommandStep::NeedPoint;
        };
        match self.stage {
            Stage::Pick => {
                self.note = Some(tr!("common", "pick-an-entity"));
            }
            Stage::Start => {
                self.start = Some(Pose {
                    x: click.x,
                    y: click.y,
                    heading: 0.0,
                });
                self.stage = Stage::Direction;
            }
            Stage::Direction => {
                if let Some(start) = self.start.as_mut() {
                    let (dx, dy) = (click.x - start.x, click.y - start.y);
                    if dx.hypot(dy) < MIN_DIRECTION {
                        self.note = Some(tr!("drive", "too-close-to-start"));
                    } else {
                        start.heading = dy.atan2(dx);
                        self.stage = Stage::Next;
                        self.direction_point = Some(click);
                    }
                }
            }
            Stage::Next => self.add(click),
        }
        self.park();
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        self.note = None;
        // Termina: ya no hay conducción que retomar.
        *lock(&self.live) = None;
        match self.change() {
            Some(change) => self.ticket.post(change),
            // Ningún tramo nuevo: no hay nada que dibujar.
            None => CommandStep::Cancel,
        }
    }

    /// Ctrl+Z deshace el último paso de la conducción (`step_back`); sin
    /// ninguno, el deshacer de OCS.
    fn on_undo_step(&mut self) -> Option<CommandStep> {
        if !self.step_back() {
            return None;
        }
        self.park();
        Some(CommandStep::NeedPoint)
    }

    fn needs_object_pick(&self) -> bool {
        self.stage == Stage::Pick
    }

    fn on_object_pick(&mut self, handle: Handle, _pt: [f64; 3]) -> CommandStep {
        self.note = None;
        if self.stage == Stage::Pick {
            match self.catalog.picked(handle).cloned() {
                Ok(t) => self.take_up(t),
                Err(why) => self.note = Some(why),
            }
        }
        self.park();
        CommandStep::NeedPoint
    }

    /// El clic sobre un objeto civil (un eje, un perfil, una superficie) llega
    /// por aquí, y de fábrica cancela el comando: se responde como a cualquier
    /// otro objeto. Igual en cada comando que pide una trayectoria.
    fn on_object_pick_ref(&mut self, pick: ObjectPickRef) -> CommandStep {
        self.on_object_pick(pick.handle, pick.pt)
    }

    fn on_cursor_move(&mut self, pt: [f64; 3]) -> Vec<PreviewWire> {
        let cursor = units::in_metres(pt, self.meters_per_unit);
        self.aim = cursor;
        match cursor {
            Some(cursor) => {
                self.record_trail(cursor);
                self.preview(cursor)
            }
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;
    use crate::draw::{LAYER_BODY, LAYER_PATH, LAYER_VEHICLE, LAYER_WHEELS};
    use crate::geometry::{solve_path, STEP};
    use crate::mailbox::Mailbox;
    use crate::{commands, edit};
    use codec::EntityType;
    use std::f64::consts::FRAC_PI_2;

    fn bus() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.class == "B2")
            .unwrap()
    }

    type Outbox = Mailbox<Change>;

    fn outbox() -> Outbox {
        Mailbox::default()
    }

    fn pt(x: f64, y: f64) -> [f64; 3] {
        [x, y, 0.0]
    }

    /// Conducción en `doc` con inicio en el origen hacia +X.
    fn driving(doc: &mut FakeDoc, out: &Outbox) -> Drive {
        let mut d = Drive::start(
            doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        let unit = 1.0 / d.scale;
        assert!(matches!(d.on_point(pt(0.0, 0.0)), CommandStep::NeedPoint));
        assert!(matches!(
            d.on_point(pt(10.0 / unit, 0.0)),
            CommandStep::NeedPoint
        ));
        d
    }

    /// Lo que Enter dejó en el buzón, retirado como lo hace el complemento
    /// al recibir `STLN FINISH <n>`.
    fn entered(d: &mut Drive, out: &Outbox) -> Change {
        match d.on_enter() {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(commands::Command::Finish(generation))) => out
                    .claim(generation, 0)
                    .expect("la conducción quedó en el buzón"),
                other => panic!("«{line}» no es FINISH: {other:?}"),
            },
            other => panic!("Enter debía pedir terminar: {other:?}"),
        }
    }

    /// Enter y lo que hace el complemento al recibir `STLN FINISH <n>`.
    fn enter_and_finish(d: &mut Drive, doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let change = entered(d, out);
        edit::apply(doc, change)
            .unwrap()
            .expect("se dibujó la trayectoria")
    }

    fn polylines(doc: &codec::Document) -> Vec<&codec::entities::LwPolyline> {
        doc.entities()
            .map(|e| match e {
                EntityType::LwPolyline(p) => p,
                other => panic!("no es LWPOLYLINE: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn two_clicks_and_enter_draw_one_trajectory() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        assert!(matches!(d.on_point(pt(30.0, 6.0)), CommandStep::NeedPoint));
        let t = enter_and_finish(&mut d, &mut doc, &out);

        let all = polylines(&doc.doc);
        for layer in [LAYER_PATH, LAYER_BODY, LAYER_WHEELS, LAYER_VEHICLE] {
            assert!(
                all.iter().any(|p| p.common.layer == layer),
                "nada en {layer}"
            );
            assert!(doc.doc.layers.contains(layer), "falta la capa {layer}");
        }
        assert_eq!(doc.record_count(), 1);
        let stored = store::load(&doc, &t.id).unwrap();
        assert_eq!(stored.clicks.len(), 1);
        assert_eq!(stored.entities.len(), all.len());
        assert_eq!(stored.frame_every, DEFAULT_FRAME_EVERY);
        assert_eq!(doc.undo_groups, vec![edit::UNDO_LABEL.to_string()]);
        assert_eq!(doc.open_groups, 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn the_trajectory_tag_survives_saving_the_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(25.0, -5.0));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        let saved = doc.saved();
        let count = saved.entities().count();
        assert_eq!(count, t.entities.len());
        let tagged = saved
            .entities()
            .filter_map(store::id_of)
            .filter(|id| *id == t.id)
            .count();
        assert_eq!(tagged, count, "la XDATA STEERLINE se perdió al guardar");
    }

    #[test]
    fn escape_leaves_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(30.0, 0.0));
        // Escape: el anfitrión suelta el comando sin llamar a nada más.
        drop(d);
        assert!(out.is_empty());
        assert_eq!(doc.doc.entities().count(), 0);
        assert_eq!(doc.record_count(), 0);
        assert!(doc.undo_groups.is_empty());
    }

    #[test]
    fn enter_without_a_segment_ends_without_drawing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        assert!(matches!(d.on_enter(), CommandStep::Cancel));
        assert!(out.is_empty());
    }

    #[test]
    fn a_rejected_click_keeps_driving() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        assert!(matches!(d.on_point(pt(-10.0, 1.0)), CommandStep::NeedPoint));
        assert!(d.clicks.is_empty() && d.segments.is_empty());
        assert_eq!(d.stage, Stage::Next);
        assert!(d.prompt().contains("detrás"), "{}", d.prompt());
        // El aviso es de un solo paso; el siguiente clic se acepta.
        assert!(matches!(d.on_point(pt(20.0, 0.0)), CommandStep::NeedPoint));
        assert_eq!(d.clicks.len(), 1);
        assert!(!d.prompt().contains("detrás"));
    }

    #[test]
    fn prompts_ask_start_direction_then_next_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut d = Drive::start(
            &mut doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            outbox().open(0),
        );
        assert!(d.prompt().contains("inicial"), "{}", d.prompt());
        d.on_point(pt(0.0, 0.0));
        assert!(d.prompt().contains("Dirección"), "{}", d.prompt());
        d.on_point(pt(0.0, 5.0));
        assert!(d.prompt().contains("Siguiente punto"), "{}", d.prompt());
        assert!(d.prompt().contains("Enter termina"), "{}", d.prompt());
        assert!((d.start.unwrap().heading - FRAC_PI_2).abs() < 1e-12);
        assert!(!d.needs_object_pick());
    }

    #[test]
    fn after_a_clamped_click_the_next_starts_where_the_vehicle_got() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        let r = d.vehicle.min_front_axle_radius();
        // Un arco tangente de 3 m de radio y 90°: más cerrado que el mínimo.
        let start = d.at().unwrap();
        d.add_as(start, Click { x: 3.0, y: 3.0 }, Steering::Arc);
        assert!(d.prompt().contains("radio mínimo"), "{}", d.prompt());
        let at = end_pose(d.start.unwrap(), &d.segments);
        assert!((at.x - r).abs() < 1e-9 && (at.y - r).abs() < 1e-9, "{at:?}");
        assert!((at.heading - FRAC_PI_2).abs() < 1e-9);
        // Recto hacia adelante desde donde quedó, no desde el clic.
        let at = d.at().unwrap();
        d.add_as(at, Click { x: r, y: r + 10.0 }, Steering::Arc);
        let end = end_pose(d.start.unwrap(), &d.segments);
        assert!(
            (end.x - r).abs() < 1e-9 && (end.y - (r + 10.0)).abs() < 1e-9,
            "{end:?}"
        );
        assert_eq!(d.segments.len(), 2);
        assert!(matches!(d.segments[1], Segment::Straight { .. }));
        // El recorrido guardado se resuelve igual.
        assert_eq!(
            solve_path(
                &d.vehicle,
                d.start.unwrap(),
                &geometry::arc_steps(&d.clicks)
            )
            .segments,
            d.segments
        );
    }

    #[test]
    fn preview_follows_the_cursor() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        let front = d.vehicle.units[0].front_overhang;
        let half = d.vehicle.units[0].width / 2.0;
        let wires = d.on_cursor_move(pt(30.0, 0.0));
        let vehicle_at_cursor = wires.iter().any(|w| match w {
            PreviewWire::Polyline { points, .. } => {
                let max_x = points.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
                let max_y = points.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
                (max_x - (30.0 + front)).abs() < 1e-6 && (max_y - half).abs() < 1e-6
            }
            _ => false,
        });
        assert!(
            vehicle_at_cursor,
            "ningún contorno con el frente en el cursor"
        );
        // Nada se escribió.
        assert_eq!(doc.doc.entities().count(), 0);
    }

    #[test]
    fn a_failed_finish_leaves_no_orphans_and_closes_the_undo_group() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(30.0, 0.0));
        let change = entered(&mut d, &out);
        doc.refuse_records = true;
        assert!(edit::apply(&mut doc, change).is_err());
        assert_eq!(doc.doc.entities().count(), 0);
        assert_eq!(doc.record_count(), 0);
        assert_eq!(doc.open_groups, 0);
    }

    #[test]
    fn a_far_cursor_previews_a_bounded_stretch_towards_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        let longest = |wires: &[PreviewWire]| {
            wires
                .iter()
                .map(|w| match w {
                    PreviewWire::Polyline { points, .. } => points.len(),
                    _ => 0,
                })
                .max()
                .unwrap_or(0)
        };
        // 5 km recto: sin tope, la traza tendría 100 000 puntos.
        let wires = d.on_cursor_move(pt(5_000.0, 0.0));
        let bound = (2.0 * PREVIEW_REACH / STEP) as usize;
        assert!(longest(&wires) < bound, "{} puntos", longest(&wires));

        let cursor = pt(1.0e6, 1.0e6);
        let started = std::time::Instant::now();
        let wires = d.on_cursor_move(cursor);
        assert!(
            started.elapsed().as_secs_f64() < 20.0,
            "{:?}",
            started.elapsed()
        );
        assert!(longest(&wires) < bound, "{} puntos", longest(&wires));
        // El tramo hacia el cursor se ve entero, aunque no se simule.
        let reaches_cursor = wires.iter().any(|w| match w {
            PreviewWire::Polyline { points, .. } => points
                .last()
                .is_some_and(|p| (p[0] - cursor[0]).abs() < 1.0 && (p[1] - cursor[1]).abs() < 1.0),
            _ => false,
        });
        assert!(reaches_cursor, "ninguna línea llega al cursor");
        // Un clic allá es un tramo de más de 2 km: se rechaza.
        d.on_point(cursor);
        assert!(d.clicks.is_empty());
    }

    #[test]
    fn preview_marks_a_clamped_arc_in_colour_1() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let d = driving(&mut doc, &out);
        let red = |w: &PreviewWire| w.color() == Some([1.0, 0.0, 0.0, 1.0]);
        let tangent = |x, y| d.preview_as(Click { x, y }, Steering::Arc);
        assert!(!tangent(30.0, 5.0).iter().any(red));
        assert!(tangent(3.0, 3.0).iter().any(red));
    }

    #[test]
    fn millimetre_drawings_are_drawn_a_thousand_times_larger() {
        let mut doc = FakeDoc::with_insunits(4);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        assert_eq!(d.scale, 1000.0);
        d.on_point(pt(30_000.0, 0.0));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.meters_per_unit, 0.001);
        assert!(
            (t.clicks[0].x - 30.0).abs() < 1e-9,
            "clics en metros: {:?}",
            t.clicks
        );
        let path = polylines(&doc.doc)
            .into_iter()
            .find(|p| p.common.layer == LAYER_PATH)
            .unwrap();
        let last = path.vertices.last().unwrap().location;
        assert!((last.x - 30_000.0).abs() < 1e-6, "{last:?}");
    }

    #[test]
    fn a_drawing_without_units_is_taken_in_metres() {
        let mut doc = FakeDoc::with_insunits(0);
        let d = Drive::start(
            &mut doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            outbox().open(0),
        );
        assert_eq!(d.scale, 1.0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn the_drawing_unit_sets_the_scale() {
        for (insunits, per_unit) in [(6, 1.0), (4, 0.001), (2, 0.3048)] {
            let mut doc = FakeDoc::with_insunits(insunits);
            let d = Drive::start(
                &mut doc,
                bus(),
                DEFAULT_FRAME_EVERY,
                FreeSteer::default(),
                outbox().open(0),
            );
            assert_eq!(d.meters_per_unit, per_unit, "{insunits}");
            assert!(doc.errors.is_empty(), "{insunits}: {:?}", doc.errors);
        }
    }

    /// Con «Metros» elegido en Configuración, un dibujo que declara
    /// milímetros se conduce en metros.
    #[test]
    fn a_unit_chosen_in_the_settings_overrides_insunits_for_a_new_drive() {
        let mut doc = FakeDoc::with_insunits(4);
        units::save(&mut doc, units::Choice::Fixed(6)).unwrap();
        let out = outbox();
        let d = Drive::start(
            &mut doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        assert_eq!(d.meters_per_unit, 1.0);
        assert_eq!(d.scale, 1.0);
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(30.0, 0.0));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.meters_per_unit, 1.0);
        assert!((t.clicks[0].x - 30.0).abs() < 1e-9, "{:?}", t.clicks);
        assert_eq!(doc.insunits(), 4, "INSUNITS no se toca");
    }

    /// Un dibujo que no parece de su unidad no dice nada y no impide conducir.
    #[test]
    fn a_new_drive_in_a_drawing_too_small_for_its_unit_says_nothing_and_goes_on() {
        let mut doc = FakeDoc::with_insunits(4);
        let street = codec::entities::Line::from_points(
            codec::types::Vector3::new(0.0, 0.0, 0.0),
            codec::types::Vector3::new(800.0, 0.0, 0.0),
        );
        doc.doc.add_entity(EntityType::Line(street)).unwrap();
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        d.on_point(pt(30_000.0, 0.0));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.meters_per_unit, 0.001);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// Seguir una trayectoria conserva la escala con que se dibujó, aunque
    /// después se elija otra unidad en Configuración.
    #[test]
    fn a_continued_trajectory_keeps_its_scale_after_another_unit_is_chosen() {
        let mut doc = FakeDoc::with_insunits(4);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(30_000.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        units::save(&mut doc, units::Choice::Fixed(6)).unwrap();
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.meters_per_unit, 0.001);
        c.on_point(pt(45_000.0, 0.0));
        let second = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(second.id, first.id);
        assert_eq!(second.meters_per_unit, 0.001);
        assert!(
            (second.clicks[1].x - 45.0).abs() < 1e-9,
            "{:?}",
            second.clicks
        );
    }

    #[test]
    fn a_click_too_far_away_is_refused_and_driving_goes_on() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        // 5 km recto adelante: un clic perdido, no un tramo de verdad.
        assert!(matches!(
            d.on_point(pt(5_000.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert!(d.clicks.is_empty() && d.segments.is_empty());
        assert!(d.prompt().contains("2 km"), "{}", d.prompt());
        // Justo bajo el tope se acepta.
        d.on_point(pt(1_990.0, 0.0));
        assert_eq!(d.clicks.len(), 1);
        assert!(!d.prompt().contains("2 km"), "{}", d.prompt());
    }

    /// `d` retomada en `mode`, como al pulsar Recto o Arco en la cinta: OCS
    /// suelta la conducción y el complemento la retoma de `live`.
    fn switch(d: Drive, live: &Live, out: &Outbox, mode: Mode) -> Drive {
        drop(d);
        let parked = lock(live).take().expect("la conducción quedó guardada");
        assert!(parked.resumable_in(0));
        parked.switched(Some(mode), FreeSteer::default(), out.open(0))
    }

    /// `driving`, guardando la conducción en `live` después de cada paso.
    fn driving_parked(doc: &mut FakeDoc, out: &Outbox, live: &Live) -> Drive {
        let mut d = Drive::start(
            doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        )
        .parked_in(live.clone());
        d.mode = Mode::Arc;
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        d
    }

    #[test]
    fn straight_mode_projects_the_click_on_the_heading() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        let mut d = switch(d, &live, &out, Mode::Straight);
        // 6 m a la izquierda: en modo arco sería un arco; en recto, un recto
        // de 30 m hasta la proyección del punto.
        d.on_point(pt(30.0, 6.0));
        assert_eq!(d.clicks, vec![Click { x: 30.0, y: 0.0 }]);
        assert_eq!(d.segments, vec![Segment::Straight { length: 30.0 }]);
        // El clic guardado vuelve a dar el mismo recto al resolverlo de nuevo.
        assert_eq!(
            solve_path(
                &d.vehicle,
                d.start.unwrap(),
                &geometry::arc_steps(&d.clicks)
            )
            .segments,
            d.segments
        );
        // De vuelta en modo arco, el mismo gesto da un arco.
        let mut d = switch(d, &live, &out, Mode::Arc);
        d.on_point(pt(50.0, 6.0));
        assert!(
            matches!(d.segments[1], Segment::Arc { .. }),
            "{:?}",
            d.segments
        );
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.clicks.len(), 2);
    }

    #[test]
    fn straight_mode_refuses_a_point_behind_the_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        let mut d = switch(d, &live, &out, Mode::Straight);
        assert!(matches!(d.on_point(pt(-5.0, 20.0)), CommandStep::NeedPoint));
        assert!(d.clicks.is_empty());
        assert!(d.prompt().contains("detrás"), "{}", d.prompt());
    }

    #[test]
    fn the_straight_preview_follows_the_projected_cursor() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        let mut d = switch(d, &live, &out, Mode::Straight);
        let front = d.vehicle.units[0].front_overhang;
        let half = d.vehicle.units[0].width / 2.0;
        let wires = d.on_cursor_move(pt(30.0, 6.0));
        let on_the_axis = wires.iter().any(|w| match w {
            PreviewWire::Polyline { points, .. } => {
                let max_x = points.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
                let max_y = points.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
                (max_x - (30.0 + front)).abs() < 1e-6 && (max_y - half).abs() < 1e-6
            }
            _ => false,
        });
        assert!(
            on_the_axis,
            "ningún contorno recto con el frente en la proyección"
        );
        // Detrás del vehículo: la línea roja de siempre.
        let red = d.on_cursor_move(pt(-5.0, 20.0));
        assert!(red
            .iter()
            .any(|w| w.color() == Some(geometry::WARNING_COLOR)));
    }

    #[test]
    fn the_prompt_shows_the_mode() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        assert!(d.prompt().contains("[modo arco,"), "{}", d.prompt());
        assert!(!d.prompt().contains("  "), "{:?}", d.prompt());
        let d = switch(d, &live, &out, Mode::Straight);
        assert!(d.prompt().contains("[modo recto]"), "{}", d.prompt());
        assert!(d.prompt().contains("Siguiente punto"), "{}", d.prompt());
        assert!(!d.prompt().contains("  "), "{:?}", d.prompt());
        let d = switch(d, &live, &out, Mode::Arc);
        assert!(d.prompt().contains("[modo arco,"), "{}", d.prompt());
        assert!(!d.prompt().contains("  "), "{:?}", d.prompt());
    }

    #[test]
    fn the_mode_does_not_carry_into_the_next_drive() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        let mut d = switch(d, &live, &out, Mode::Straight);
        d.on_point(pt(30.0, 6.0));
        enter_and_finish(&mut d, &mut doc, &out);
        // Enter terminó la conducción: no queda nada que retomar.
        assert!(lock(&live).is_none());
        // Cada conducción nueva, y cada CONTINUE, empieza en modo libre.
        let fresh = Drive::start(
            &mut doc,
            bus(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        assert_eq!(fresh.mode, Mode::Free);
        let resumed = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        assert_eq!(resumed.mode, Mode::Free);
    }

    #[test]
    fn a_drive_superseded_by_another_command_is_not_resumed() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_parked(&mut doc, &out, &live);
        drop(d);
        // Otro comando de Steerline empezó entretanto (abrió el buzón).
        let _other = out.open(0);
        assert!(!lock(&live).as_ref().unwrap().resumable_in(0));
        // En otra pestaña tampoco.
        let d = driving_parked(&mut doc, &out, &live);
        drop(d);
        assert!(!lock(&live).as_ref().unwrap().resumable_in(7));
        assert!(lock(&live).as_ref().unwrap().resumable_in(0));
    }

    #[test]
    fn each_trajectory_gets_a_new_id() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 3.0));
        let second = enter_and_finish(&mut d, &mut doc, &out);
        assert_ne!(first.id, second.id);
        for id in [&first.id, &second.id] {
            assert!(id.starts_with('T') && id.len() == 9, "{id}");
        }
        assert_eq!(doc.record_count(), 2);
    }

    #[test]
    fn continue_extends_the_picked_trajectory_and_replaces_its_entities() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        assert!(c.needs_object_pick());
        assert!(c.prompt().contains("trayectoria"), "{}", c.prompt());
        let picked = Handle::new(first.entities[2]);
        assert!(matches!(
            c.on_object_pick(picked, pt(0.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert!(!c.needs_object_pick());
        assert_eq!(c.stage, Stage::Next);
        // Sigue desde el final: (20, 0) hacia +X.
        assert!(matches!(c.on_point(pt(35.0, 0.0)), CommandStep::NeedPoint));
        assert_eq!(c.clicks.len(), 2);
        let second = enter_and_finish(&mut c, &mut doc, &out);

        assert_eq!(second.id, first.id);
        assert_eq!(doc.record_count(), 1);
        for h in &first.entities {
            assert!(
                doc.doc.get_entity(Handle::new(*h)).is_none(),
                "quedó la entidad {h:x}"
            );
        }
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored.clicks.len(), 2);
        assert_eq!(stored.entities.len(), doc.doc.entities().count());
        assert_eq!(doc.undo_groups.len(), 2);
    }

    #[test]
    fn continuing_keeps_the_stamp() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let at = Click { x: 10.0, y: -20.0 };
        let stamped = edit::apply(
            &mut doc,
            Change::Stamp {
                before: first.clone(),
                at,
            },
        )
        .unwrap()
        .unwrap();
        // One stamp: one name line on the stamp layer.
        let names = |doc: &FakeDoc| {
            doc.doc
                .entities()
                .filter(|e| match e {
                    EntityType::Text(t) => {
                        t.common.layer == crate::draw::LAYER_STAMP
                            && t.value.starts_with("Nombre: ")
                    }
                    _ => false,
                })
                .count()
        };
        assert_eq!(names(&doc), 1);

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(stamped.entities[0]), pt(0.0, 0.0));
        assert!(matches!(c.on_point(pt(35.0, 0.0)), CommandStep::NeedPoint));
        let second = enter_and_finish(&mut c, &mut doc, &out);

        assert_eq!(second.clicks.len(), 2);
        assert_eq!(second.stamp, Some(at));
        assert_eq!(store::load(&doc, &first.id).unwrap().stamp, Some(at));
        assert_eq!(names(&doc), 1);
    }

    #[test]
    fn continuing_keeps_the_speed_profile() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let profile = crate::profile::Profile {
            settings: steerline_engine::speed::SpeedSettings::default(),
            marks_every: 10.0,
            at: Click { x: 0.0, y: -30.0 },
        };
        let profiled = edit::apply(
            &mut doc,
            Change::Profile {
                before: first.clone(),
                profile,
            },
        )
        .unwrap()
        .unwrap();
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(profiled.entities[0]), pt(0.0, 0.0));
        assert!(matches!(c.on_point(pt(35.0, 0.0)), CommandStep::NeedPoint));
        let second = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(second.profile, Some(profile));
        assert_eq!(store::load(&doc, &first.id).unwrap().profile, Some(profile));
        let titles = doc
            .doc
            .entities()
            .filter(|e| match e {
                EntityType::Text(t) => {
                    t.common.layer == crate::draw::LAYER_SPEED
                        && t.value.starts_with("Perfil de velocidad – ")
                }
                _ => false,
            })
            .count();
        assert_eq!(titles, 1);
    }

    #[test]
    fn continuing_a_template_makes_it_a_common_trajectory() {
        use crate::template::{template_clicks, Side, Template};
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let template = Template {
            angle_deg: 90,
            side: Side::Right,
            radius: None,
            ..Template::default()
        };
        let mut t = first.clone();
        t.set_steps(
            template_clicks(&t.vehicle, t.start, &template)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        t.template = Some(template);
        let t = edit::redraw(&mut doc, &t).unwrap();
        let labels = |doc: &FakeDoc| {
            doc.doc
                .entities()
                .filter(|e| e.common().layer == crate::draw::LAYER_TEMPLATE)
                .count()
        };
        assert!(labels(&doc) > 0);

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        let end = t.clicks.last().unwrap();
        assert!(matches!(
            c.on_point(pt(end.x + 20.0, end.y)),
            CommandStep::NeedPoint
        ));
        let second = enter_and_finish(&mut c, &mut doc, &out);

        assert_eq!(second.template, None);
        assert_eq!(store::load(&doc, &first.id).unwrap().template, None);
        assert_eq!(labels(&doc), 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// A copy of a template stays a template while nothing is added; one that
    /// gets new clicks becomes a plain trajectory, as Continuar does.
    #[test]
    fn a_copy_of_a_template_with_new_clicks_is_no_longer_one() {
        use crate::template::{template_clicks, Side, Template};
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let template = Template {
            angle_deg: 90,
            side: Side::Right,
            radius: None,
            ..Template::default()
        };
        let mut t = first.clone();
        t.set_steps(
            template_clicks(&t.vehicle, t.start, &template)
                .into_iter()
                .map(|c| (c, Steering::Arc))
                .collect(),
        );
        t.template = Some(template);
        let t = edit::redraw(&mut doc, &t).unwrap();
        let copying = |doc: &mut FakeDoc| {
            let mut c =
                Drive::resume_as(doc, Resume::Copy, FreeSteer::default(), out.open(0)).unwrap();
            c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            c
        };

        let mut c = copying(&mut doc);
        let plain_copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(plain_copy.template, Some(template));

        let mut c = copying(&mut doc);
        let end = t.clicks.last().unwrap();
        assert!(matches!(
            c.on_point(pt(end.x + 20.0, end.y)),
            CommandStep::NeedPoint
        ));
        let longer = enter_and_finish(&mut c, &mut doc, &out);
        assert_ne!(longer.id, t.id);
        assert_eq!(longer.template, None);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        assert_eq!(store::load(&doc, &t.id).unwrap().template, Some(template));
    }

    #[test]
    fn continue_without_trajectories_is_an_error() {
        let mut doc = FakeDoc::with_insunits(6);
        assert!(Drive::resume(&mut doc, FreeSteer::default(), outbox().open(0)).is_err());
    }

    #[test]
    fn continuing_from_a_pasted_copy_is_refused() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let copy = doc.paste(first.entities[0]);
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(copy, pt(0.0, 0.0));
        assert_eq!(c.stage, Stage::Pick);
        assert!(c.needs_object_pick());
        assert!(c.prompt().contains("copia"), "{}", c.prompt());
        // La entidad original sí sirve.
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.stage, Stage::Next);
    }

    #[test]
    fn picking_something_else_keeps_asking() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(20.0, 0.0));
        enter_and_finish(&mut d, &mut doc, &out);
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(0xFFFF_FFFF), pt(0.0, 0.0));
        assert_eq!(c.stage, Stage::Pick);
        assert!(c.needs_object_pick());
    }

    /// Conducción en `doc` en el modo `mode`, con inicio en el origen hacia +X.
    fn driving_in(doc: &mut FakeDoc, out: &Outbox, live: &Live, mode: Mode) -> Drive {
        let d = Drive::start(
            doc,
            e12(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        )
        .parked_in(live.clone());
        let mut d = switch_to(d, live, out, Some(mode));
        let unit = 1.0 / d.scale;
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0 / unit, 0.0));
        d
    }

    fn e12() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap()
    }

    fn switch_to(d: Drive, live: &Live, out: &Outbox, mode: Option<Mode>) -> Drive {
        switch_with(d, live, out, mode, FreeSteer::default())
    }

    fn switch_with(
        d: Drive,
        live: &Live,
        out: &Outbox,
        mode: Option<Mode>,
        free: FreeSteer,
    ) -> Drive {
        drop(d);
        let parked = lock(live).take().expect("la conducción quedó guardada");
        parked.switched(mode, free, out.open(0))
    }

    #[test]
    fn a_drive_starts_in_free_mode() {
        let mut doc = FakeDoc::with_insunits(6);
        let d = Drive::start(
            &mut doc,
            e12(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            outbox().open(0),
        );
        assert_eq!(d.mode, Mode::Free);
        assert_eq!(Mode::default(), Mode::Free);
    }

    #[test]
    fn free_clicks_are_recorded_with_their_steering() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 6.0));
        d.on_point(pt(60.0, 6.0));
        let free = Steering::Waypoint { radius: None };
        assert_eq!(d.steering, vec![free, free]);
        assert_eq!(d.clicks.len(), 2);
        match entered(&mut d, &out) {
            Change::New(t) => {
                assert_eq!(t.steering, vec![free, free]);
                assert_eq!(t.clicks.len(), 2);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn free_arc_and_straight_alternate() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 8.0));
        let mut d = switch_to(d, &live, &out, Some(Mode::Arc));
        d.on_point(pt(50.0, 8.0));
        let mut d = switch_to(d, &live, &out, Some(Mode::Free));
        d.on_point(pt(80.0, 14.0));
        let free = Steering::Waypoint { radius: None };
        assert_eq!(
            d.steering,
            vec![free, Steering::FixedArc { radius: None }, free],
            "{:?}",
            d.clicks
        );
        let last = *d.clicks.last().unwrap();
        let end = end_pose(d.start.unwrap(), &d.segments);
        assert!((end.x - last.x).hypot(end.y - last.y) < 1e-3, "{end:?}");
    }

    #[test]
    fn the_free_prompt_shows_the_minimum_radius() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_in(&mut doc, &out, &live, Mode::Free);
        let r = e12().min_front_axle_radius();
        let want = format!("[modo libre, radio mínimo {} m]", decimal(r));
        assert!(d.prompt().contains(&want), "{} / {want}", d.prompt());
        let d = switch_to(d, &live, &out, Some(Mode::Arc));
        assert!(d.prompt().contains("[modo arco,"), "{}", d.prompt());
        let d = switch_to(d, &live, &out, Some(Mode::Straight));
        assert!(d.prompt().contains("[modo recto]"), "{}", d.prompt());
        // `None` conserva el modo.
        let d = switch_to(d, &live, &out, None);
        assert_eq!(d.mode, Mode::Straight);
    }

    /// En inglés, la solicitud dice el modo y el radio en inglés, con punto
    /// decimal.
    #[test]
    fn in_english_the_free_prompt_shows_the_minimum_radius() {
        use crate::i18n::{speaking, Language};
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let d = driving_in(&mut doc, &out, &live, Mode::Free);
        let r = e12().min_front_axle_radius();
        let prompt = speaking(Language::English, || d.prompt());
        let want = format!(
            "Next point [free mode, minimum radius {:.2} m] (Enter ends):",
            r
        );
        assert_eq!(prompt, want);
    }

    /// Conducción en el modo libre con los ajustes `free`, con inicio en el
    /// origen hacia +X y un clic a 10 m.
    fn driving_free(doc: &mut FakeDoc, out: &Outbox, live: &Live, free: FreeSteer) -> Drive {
        let d = Drive::start(doc, e12(), DEFAULT_FRAME_EVERY, free, out.open(0))
            .parked_in(live.clone());
        let mut d = switch_with(d, live, out, Some(Mode::Free), free);
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0 * d.scale, 0.0));
        d
    }

    #[test]
    fn the_libre_prompt_ignores_the_speed() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let min = e12().min_front_axle_radius();
        let fast = FreeSteer {
            speed_kmh: 30.0,
            ..FreeSteer::default()
        };
        assert!(fast.speed_radius() > min + 1.0);
        let mut d = driving_free(&mut doc, &out, &live, fast);
        let want = format!("[modo libre, radio mínimo {} m]", decimal(min));
        assert!(d.prompt().contains(&want), "{} / {want}", d.prompt());
        assert!(!d.prompt().contains("velocidad"), "{}", d.prompt());
        // Con velocidad y todo, el clic es el del radio mínimo.
        d.on_point(pt(30.0, 6.0));
        assert_eq!(d.steering, vec![Steering::Waypoint { radius: None }]);
    }

    #[test]
    fn the_libre_radius_is_shown_in_metres_in_a_millimetre_drawing() {
        let mut doc = FakeDoc::with_insunits(4);
        let (out, live) = (outbox(), Live::default());
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let d = driving_free(&mut doc, &out, &live, set);
        assert_eq!(d.scale, 1000.0);
        assert!(
            d.prompt().contains("[modo libre, radio 20,00 m]"),
            "{}",
            d.prompt()
        );
    }

    #[test]
    fn libre_gives_no_friction_table_notice_nor_speed_in_its_notes() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let fast = FreeSteer {
            speed_kmh: 150.0,
            ..FreeSteer::default()
        };
        let d = driving_free(&mut doc, &out, &live, fast);
        let mut d = switch_with(d, &live, &out, None, fast);
        assert!(!d.prompt().contains("tabla de fricción"), "{}", d.prompt());
        assert!(!d.prompt().contains("velocidad"), "{}", d.prompt());
        d.on_point(pt(1500.0, 200.0));
        assert!(!d.prompt().contains("tabla de fricción"), "{}", d.prompt());
        assert!(!d.prompt().contains("velocidad"), "{}", d.prompt());
    }

    /// Un clic Libre dentro del círculo de giro no se alcanza avanzando sin dar
    /// una vuelta: se rechaza con la razón, como en el Libre geométrico, y la
    /// conducción sigue. Nunca hay un arco limitado que pase de largo.
    #[test]
    fn an_unreachable_free_click_is_refused_and_driving_goes_on() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        // Casi al costado, dentro del círculo de giro.
        assert!(matches!(d.on_point(pt(2.0, 6.0)), CommandStep::NeedPoint));
        assert!(d.clicks.is_empty() && d.steering.is_empty());
        let prompt = d.prompt();
        assert!(
            prompt.contains("Punto dentro del círculo de giro."),
            "{prompt}"
        );
        d.on_point(pt(40.0, 0.0));
        assert_eq!(d.clicks.len(), 1);
        assert!(!d.prompt().contains("círculo de giro"));
    }

    #[test]
    fn the_refusal_uses_the_radius_that_is_set() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let mut d = driving_free(&mut doc, &out, &live, set);
        // Un clic que pide girar detenido a 25°: cabe en el tope del vehículo,
        // pero no en el ángulo de los 20 m fijados, asen(L / 20).
        let l = d.vehicle.steering_wheelbase();
        let delta = 25f64.to_radians();
        assert!(delta < d.vehicle.front_steer_limit() && delta > (l / 20.0).asin());
        let turned = Pose {
            heading: delta,
            ..d.start.unwrap()
        };
        let c = end_pose(
            turned,
            &[Segment::Arc {
                radius: l / delta.sin(),
                sweep: 0.5,
            }],
        );
        d.on_point(pt(c.x, c.y));
        assert!(d.clicks.is_empty(), "{}", d.prompt());
        assert!(
            d.prompt().contains("Punto dentro del círculo de giro."),
            "{}",
            d.prompt()
        );
    }

    #[test]
    fn free_clicks_work_in_a_millimetre_drawing() {
        let mut doc = FakeDoc::with_insunits(4);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30_000.0, 0.0));
        assert_eq!(d.clicks.len(), 1, "{}", d.prompt());
        assert!((d.clicks[0].x - 30.0).abs() < 1e-9);
        let r = d.vehicle.min_front_axle_radius();
        assert!(r < 100.0);
        assert!(
            d.prompt()
                .contains(&format!("radio mínimo {} m]", decimal(r))),
            "{}",
            d.prompt()
        );
    }

    #[test]
    fn the_free_preview_marks_a_tight_or_unreachable_point_in_colour_1() {
        let red = |w: &PreviewWire| w.color() == Some([1.0, 0.0, 0.0, 1.0]);
        // Cada cursor en una conducción nueva, sin rastro.
        for (cursor, marked) in [
            ((40.0, 0.0), false),
            ((2.0, 6.0), true),
            ((-5.0, 1.0), true),
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (outbox(), Live::default());
            let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
            let wires = d.on_cursor_move(pt(cursor.0, cursor.1));
            assert_eq!(wires.iter().any(red), marked, "{cursor:?}");
        }
    }

    #[test]
    fn continuing_keeps_the_steering_and_the_wheel_angle() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 8.0));
        let mut d = switch_to(d, &live, &out, Some(Mode::Arc));
        d.on_point(pt(50.0, 8.0));
        let steer = d.steer;
        let first = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(first.steering.len(), 2);
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.steering, first.steering);
        assert!((c.steer - steer).abs() < 1e-9, "{} / {steer}", c.steer);
        assert_eq!(c.segments, d.segments);
    }

    #[test]
    fn continuing_a_free_trajectory_goes_on_in_free_mode_from_wheel_straight() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let live = Live::default();
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 8.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(first.steering, vec![Steering::Waypoint { radius: None }]);

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        // Un clic libre deja el volante como llegó: el δ de llegada.
        assert!(c.steer.abs() > 1e-3, "{}", c.steer);
        assert!(
            (c.steer - d.steer).abs() < 1e-9,
            "{} / {}",
            c.steer,
            d.steer
        );
        assert_eq!(c.mode, Mode::Free);
        assert!(matches!(c.on_point(pt(60.0, 8.0)), CommandStep::NeedPoint));
        assert_eq!(c.clicks.len(), 2, "{}", c.prompt());
        let second = enter_and_finish(&mut c, &mut doc, &out);

        assert_eq!(second.id, first.id);
        assert_eq!(second.steering.len(), 2);
        assert_eq!(
            second.steering,
            vec![Steering::Waypoint { radius: None }; 2]
        );
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, second);
        let path = solve_path(&stored.vehicle, stored.start, &stored.steps());
        let end = steerline_engine::path::end_pose(path.start, &path.segments);
        assert!((end.x - 60.0).hypot(end.y - 8.0) < 1e-3, "{end:?}");
    }

    #[test]
    fn continuing_a_drawing_with_old_free_clicks_keeps_them_and_adds_a_new_libre_one() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let slow = FreeSteer {
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let old = Steering::Free(slow);
        // Un dibujo guardado antes: dos clics Libre de la curva suave.
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        for click in [Click { x: 30.0, y: 8.0 }, Click { x: 60.0, y: 8.0 }] {
            let at = d.at().unwrap();
            d.add_as(at, click, old);
        }
        assert_eq!(d.steering, vec![old, old], "{}", d.prompt());
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let old_segments = d.segments.clone();

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        // Los clics antiguos siguen siendo `Free` y se resuelven igual.
        assert_eq!(c.steering, vec![old, old]);
        assert_eq!(c.segments, old_segments);
        c.on_point(pt(90.0, 14.0));
        assert_eq!(c.clicks.len(), 3, "{}", c.prompt());
        assert_eq!(
            c.steering,
            vec![old, old, Steering::Waypoint { radius: None }]
        );
        assert_eq!(c.segments[..old_segments.len()], old_segments[..]);
        let second = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(second.steering, c.steering);
        let again = solve_path(&second.vehicle, second.start, &second.steps());
        assert_eq!(again.segments, c.segments);
    }

    #[test]
    fn continuing_a_simulated_trajectory_clears_its_simulation() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(40.0, 6.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let before = crate::store::load(&doc, &first.id).unwrap();
        let simulated = edit::apply(
            &mut doc,
            Change::Simulate {
                before,
                settings: FreeSteer::default(),
                options: Default::default(),
            },
        )
        .unwrap()
        .unwrap();
        let on_simulation = |doc: &FakeDoc| {
            doc.doc
                .entities()
                .filter(|e| e.common().layer == crate::draw::LAYER_SIMULATION)
                .count()
        };
        assert!(on_simulation(&doc) > 0);

        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(simulated.entities[0]), pt(0.0, 0.0));
        c.on_point(pt(70.0, 6.0));
        let longer = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(longer.clicks.len(), simulated.clicks.len() + 1);
        assert_eq!(longer.simulation, None);
        assert_eq!(crate::store::load(&doc, &first.id).unwrap(), longer);
        assert_eq!(on_simulation(&doc), 0, "entidades huérfanas");
        assert_eq!(doc.doc.entities().count(), longer.entities.len());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// La solicitud de `d` tras mover el cursor a `cursor`.
    fn prompt_after_move(d: &mut Drive, cursor: [f64; 3]) -> String {
        d.on_cursor_move(cursor);
        d.prompt()
    }

    fn fixed_radius_of(d: &Drive) -> f64 {
        geometry::fixed_arc_radius(&d.vehicle, d.free.radius)
    }

    /// Los clics de `d` con su forma de conducirlos.
    fn steps_of(d: &Drive) -> Vec<Step> {
        d.clicks
            .iter()
            .copied()
            .zip(d.steering.iter().copied())
            .collect()
    }

    /// Los tramos de la persecución que lleva el rastro de `d`.
    fn pursuit_segments(d: &Drive) -> &[Segment] {
        d.pursuit.as_ref().map_or(&[], Pursuit::segments)
    }

    /// Los pasos de `t` resueltos de nuevo como al redibujarla, con sus rastros.
    fn resettled(t: &Trajectory) -> geometry::Settled {
        geometry::settle_from(&t.vehicle, t.start, t.start_steer(), &t.steps(), &t.trails)
    }

    /// El recorrido de los clics de `d` resuelto de nuevo, con sus rastros.
    fn path_of(d: &Drive) -> Path {
        geometry::solve_path_from(&d.vehicle, d.start.unwrap(), 0.0, &steps_of(d), &d.trails)
    }

    #[test]
    fn the_libre_prompt_says_radio_when_a_larger_radius_is_set() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let d = driving_free(&mut doc, &out, &live, set);
        let prompt = d.prompt();
        assert!(prompt.contains("[modo libre, radio 20,00 m]"), "{prompt}");
        assert!(!prompt.contains("radio mínimo"), "{prompt}");
    }

    #[test]
    fn a_libre_drive_of_two_gentle_clicks_has_no_full_lock_circle() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(20.0, 1.75));
        d.on_point(pt(40.0, 3.5));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        let min = d.vehicle.min_front_axle_radius();
        for segment in &d.segments {
            if let Segment::Arc { radius, .. } = segment {
                assert!(*radius > 2.0 * min, "{radius} / {min}");
            }
        }
        let (path, ends) = geometry::solve_path_clicks(&d.vehicle, d.start.unwrap(), &steps_of(&d));
        assert_eq!(path.segments, d.segments);
        assert_eq!(ends.len(), 2);
        let end = end_pose(path.start, &path.segments);
        assert!((end.x - 40.0).hypot(end.y - 3.5) < 1e-3, "{end:?}");
        let first = solve_path(&d.vehicle, d.start.unwrap(), &steps_of(&d)[..1]);
        let mid = end_pose(first.start, &first.segments);
        assert!((mid.x - 20.0).hypot(mid.y - 1.75) < 1e-3, "{mid:?}");
    }

    #[test]
    fn a_libre_click_leaves_the_arrival_steer_for_the_next_one() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 8.0));
        let want = steerline_engine::kinematics::lead_steer_after(
            d.vehicle.wheelbase(),
            d.start.unwrap(),
            0.0,
            &d.segments,
        );
        assert!(d.steer.abs() > 1e-3, "{}", d.steer);
        assert!((d.steer - want).abs() < 1e-9, "{} / {want}", d.steer);
        d.on_point(pt(60.0, 8.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        // Lo conducido coincide con lo que da resolver los clics guardados.
        let path = solve_path(&d.vehicle, d.start.unwrap(), &steps_of(&d));
        assert_eq!(path.segments, d.segments);
    }

    #[test]
    fn libre_uses_the_stopped_solver() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        let at = d.at().unwrap();
        let want = steerline_engine::path::stop_and_steer(
            &d.vehicle,
            at,
            d.steer,
            Click { x: 30.0, y: 8.0 },
            None,
        );
        let Solved::Segments(want) = want else {
            panic!("{want:?}")
        };
        d.on_point(pt(30.0, 8.0));
        assert_eq!(d.segments, want);
        assert!(matches!(
            d.segments[..],
            [Segment::Pivot { .. }, Segment::Arc { .. }]
        ));
    }

    #[test]
    fn a_libre_click_records_the_radius_that_volante_set() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let mut d = driving_free(&mut doc, &out, &live, set);
        d.on_point(pt(40.0, 12.0));
        assert_eq!(d.steering, vec![Steering::Waypoint { radius: Some(20.0) }]);
        assert!(
            matches!(
                d.segments[..],
                [Segment::Pivot { .. }, Segment::Arc { radius, .. }] if radius >= 20.0 - 1e-9
            ),
            "{:?}",
            d.segments
        );
    }

    /// El caso del estacionamiento: tras el clic (5; −2,5) del Corolla, cada
    /// una de 16 correcciones desde esa llegada. Todas se aceptan y terminan en
    /// el clic. (20°, 2 m) y (20°, 3 m) quedan dentro del círculo de giro
    /// mínimo desde la llegada del arco tangente, así que antes de la S se
    /// rechazaban: ahora el Corolla gira el volante detenido en el primer clic
    /// y las alcanza, sin cambiar el primer tramo.
    #[test]
    fn a_parking_click_sequence_is_driven_even_inside_the_turning_circle_of_the_arc() {
        let corolla = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-automovil-toyota-corolla-hatch-2023")
            .unwrap();
        let r = corolla.min_front_axle_radius();
        let red = |w: &PreviewWire| w.color() == Some([1.0, 0.0, 0.0, 1.0]);
        let mut rescued = Vec::new();
        for deg in [2.0_f64, 5.0, 10.0, 20.0] {
            for dist in [2.0, 3.0, 5.0, 8.0] {
                let mut doc = FakeDoc::with_insunits(6);
                let (out, live) = (outbox(), Live::default());
                let d = Drive::start(
                    &mut doc,
                    corolla.clone(),
                    DEFAULT_FRAME_EVERY,
                    FreeSteer::default(),
                    out.open(0),
                )
                .parked_in(live.clone());
                let mut d = switch_to(d, &live, &out, Some(Mode::Free));
                d.on_point(pt(0.0, 0.0));
                d.on_point(pt(10.0, 0.0));
                d.on_point(pt(5.0, -2.5));
                assert_eq!(d.clicks.len(), 1, "{}", d.prompt());
                let arrival = d.at().unwrap();
                let a = arrival.heading + deg.to_radians();
                let c = pt(arrival.x + dist * a.cos(), arrival.y + dist * a.sin());
                let first = d.segments.clone();
                let preview = d.on_cursor_move(c);
                d.on_point(c);
                let ctx = format!("{deg}° {dist} m");
                assert_eq!(d.clicks.len(), 2, "{ctx}: {}", d.prompt());
                let end = d.at().unwrap();
                assert!((end.x - c[0]).hypot(end.y - c[1]) < 1e-9, "{ctx}: {end:?}");
                assert_eq!(d.steering, vec![Steering::Waypoint { radius: None }; 2]);
                assert!(d.nodes.is_empty(), "{ctx}");
                assert!(!preview.iter().any(red), "{ctx}");
                assert_no_arc_tighter(&d.segments, r);
                // Cada clic sale de donde quedó el vehículo: el primero no cambia.
                assert_eq!(d.segments[..first.len()], first[..], "{ctx}");
                if dist / (2.0 * deg.to_radians().sin()) < r {
                    // Dentro del círculo desde la llegada del arco tangente.
                    rescued.push((deg, dist));
                }
            }
        }
        assert_eq!(rescued, [(20.0, 2.0), (20.0, 3.0)]);
    }

    #[test]
    fn the_libre_preview_equals_the_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        let cursor = pt(30.0, 8.0);
        let preview = d.on_cursor_move(cursor);
        let at = d.at().unwrap();
        let solved = solve_step(
            &d.vehicle,
            at,
            d.steer,
            (
                Click { x: 30.0, y: 8.0 },
                Steering::Waypoint { radius: None },
            ),
        );
        let Solved::Segments(arc) = solved else {
            panic!("{solved:?}")
        };
        let before = d.clone();
        d.on_point(cursor);
        assert_eq!(d.segments, arc);
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
        // El eje de la vista previa termina en el punto.
        let end = end_pose(d.start.unwrap(), &d.segments);
        assert!((end.x - 30.0).hypot(end.y - 8.0) < 1e-6);
        assert!(!preview.is_empty());
    }

    #[test]
    fn an_arco_click_stores_a_fixed_arc_with_the_session_radius() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let mut d = switch_with(d, &live, &out, Some(Mode::Arc), set);
        d.on_point(pt(20.0, 20.0));
        assert_eq!(d.steering, vec![Steering::FixedArc { radius: Some(20.0) }]);
        assert!(
            matches!(d.segments[..], [Segment::Arc { radius, .. }] if radius == 20.0),
            "{:?}",
            d.segments
        );
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        d.on_point(pt(30.0, 8.0));
        assert_eq!(d.steering, vec![Steering::FixedArc { radius: None }]);
    }

    #[test]
    fn the_arco_prompt_shows_the_live_angle_and_radius() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let r = fixed_radius_of(&d);
        let prompt = prompt_after_move(&mut d, pt(r, r));
        let want = format!("[modo arco, arco de 90°, radio {} m]", decimal(r));
        assert!(prompt.contains(&want), "{prompt} / {want}");
        d.on_point(pt(r, r));
        assert_eq!(d.steering, vec![Steering::FixedArc { radius: None }]);
        // Con el cursor casi sobre el rumbo, 0°: sin saltos entre 0° y 359°.
        let at = d.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        for side in [0.1, -0.1, 0.0] {
            let x = at.x + 30.0 * cos - side * sin;
            let y = at.y + 30.0 * sin + side * cos;
            let prompt = prompt_after_move(&mut d, pt(x, y));
            assert!(prompt.contains("arco de 0°"), "{prompt}");
        }
    }

    /// OCS vuelve a pedir la solicitud de un complemento solo tras un clic,
    /// no al mover el cursor: sin cursor, la solicitud no muestra un ángulo
    /// inventado (0°), sino el del último arco que se dibujó.
    #[test]
    fn the_arco_prompt_after_a_click_shows_the_last_arc_not_zero() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let r = fixed_radius_of(&d);
        let before = d.prompt();
        assert!(!before.contains("°"), "{before}");
        assert!(
            before.contains(&format!("[modo arco, radio {} m]", decimal(r))),
            "{before}"
        );
        d.on_cursor_move(pt(r, r));
        d.on_point(pt(r, r));
        let after = d.prompt();
        assert!(!after.contains("arco de 0°"), "{after}");
        assert!(after.contains("último arco: 90°"), "{after}");
    }

    #[test]
    fn the_arco_prompt_near_a_full_turn_shows_359() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let at = d.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        // A 3 m a la izquierda y apenas 5 cm detrás del vehículo: el arco
        // dibujado da casi la vuelta completa (359,5°).
        let (back, left) = (-0.05, 3.0);
        let x = at.x + back * cos - left * sin;
        let y = at.y + back * sin + left * cos;
        let radius = geometry::fixed_arc_radius(&d.vehicle, d.free.radius);
        let degrees = steerline_engine::path::arc_degrees(at, Click { x, y }, radius);
        assert!(degrees > 358.5, "{degrees}");
        let prompt = prompt_after_move(&mut d, pt(x, y));
        assert!(prompt.contains("arco de 359°"), "{prompt}");
    }

    #[test]
    fn the_arco_prompt_with_a_set_radius_shows_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let set = FreeSteer {
            radius: Some(20.0),
            ..FreeSteer::default()
        };
        let mut d = switch_with(d, &live, &out, Some(Mode::Arc), set);
        let prompt = prompt_after_move(&mut d, pt(20.0, 20.0));
        assert!(
            prompt.contains("[modo arco, arco de 90°, radio 20,00 m]"),
            "{prompt}"
        );
    }

    #[test]
    fn a_180_degree_fixed_arc_is_driven_on_either_side() {
        for side in [1.0, -1.0] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (outbox(), Live::default());
            let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
            let r = fixed_radius_of(&d);
            // En la vertical del arranque, al otro lado del centro: media vuelta.
            let click = pt(1e-3, side * 2.0 * r);
            let prompt = prompt_after_move(&mut d, click);
            assert!(prompt.contains("arco de 180°"), "{prompt}");
            d.on_point(click);
            assert_eq!(d.clicks.len(), 1, "{}", d.prompt());
            match d.segments[..] {
                [Segment::Arc { radius, sweep }] => {
                    assert_eq!(radius, r);
                    assert_eq!(sweep.signum(), side, "{sweep}");
                    assert!(
                        (sweep.abs().to_degrees() - 180.0).abs() < 0.1,
                        "{}",
                        sweep.to_degrees()
                    );
                }
                ref other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn the_preview_equals_the_committed_click_in_every_mode() {
        for mode in [Mode::Free, Mode::Arc, Mode::Straight] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (outbox(), Live::default());
            let mut d = driving_in(&mut doc, &out, &live, mode);
            d.on_point(pt(20.0, 2.0));
            let before = d.clone();
            let cursor = pt(30.0, 8.0);
            let preview = d.on_cursor_move(cursor);
            d.on_point(cursor);
            assert_eq!(d.clicks.len(), 2, "{mode:?}: {}", d.prompt());
            assert_eq!(before.clicks.len(), 1);
            let start = d.start.unwrap();
            // La silueta del primer clic va donde lo deja el segundo: en Libre,
            // el primer tramo se resuelve de nuevo hacia el segundo clic.
            let (_, ends) = geometry::solve_path_clicks(&d.vehicle, start, &steps_of(&d));
            let ends = ends[..1].to_vec();
            let committed = ends[0];
            let expected = geometry::bounded_wires_with_clicks(
                &d.vehicle,
                d.frame_every,
                d.scale,
                &Path {
                    start,
                    segments: d.segments.clone(),
                },
                committed + PREVIEW_REACH,
                &ends,
            );
            assert_eq!(format!("{preview:?}"), format!("{expected:?}"), "{mode:?}");
        }
    }

    #[test]
    fn continuing_keeps_the_session_settings_and_mode() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
        d.on_point(pt(30.0, 8.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let session = FreeSteer {
            radius: Some(25.0),
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let mut c = Drive::resume(&mut doc, session, out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.free, session);
        assert_eq!(c.mode, Mode::Free);
        // El radio sigue valiendo para el clic Libre que se da al continuar.
        c.on_point(pt(60.0, 8.0));
        assert_eq!(
            c.steering.last(),
            Some(&Steering::Waypoint { radius: Some(25.0) })
        );
        // También tras seguir una trayectoria de arcos fijos.
        let mut a = driving_in(&mut doc, &out, &live, Mode::Arc);
        a.on_point(pt(30.0, 8.0));
        let fixed = enter_and_finish(&mut a, &mut doc, &out);
        let mut c = Drive::resume(&mut doc, session, out.open(0)).unwrap();
        c.on_object_pick(Handle::new(fixed.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.free, session);
        assert_eq!(c.mode, Mode::Free);
        assert_eq!(c.steering, fixed.steering);
    }

    #[test]
    fn the_wheel_never_passes_its_lock_after_a_fixed_arc() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let lock = d.vehicle.max_steer;
        let r = fixed_radius_of(&d);
        // Casi vuelta y media a radio mínimo: el volante llega al tope.
        for _ in 0..3 {
            let at = d.at().unwrap();
            let (sin, cos) = at.heading.sin_cos();
            let click = Click {
                x: at.x - sin * r * 2.0 + cos * 1e-3,
                y: at.y + cos * r * 2.0 + sin * 1e-3,
            };
            d.add_as(at, click, Steering::FixedArc { radius: None });
            assert!(d.steer.abs() <= lock, "{} / {lock}", d.steer);
        }
        d.mode = Mode::Free;
        let at = d.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        d.on_point(pt(at.x + 40.0 * cos, at.y + 40.0 * sin));
        assert_eq!(d.clicks.len(), 4, "{}", d.prompt());
        assert!(d.steer.abs() <= lock, "{} / {lock}", d.steer);
    }

    /// Cuántas veces cambia de signo la curvatura del eje delantero a lo largo
    /// de `path` (las curvaturas casi nulas, de un recto, no cuentan). El
    /// quiebre de un giro detenido (`Segment::Pivot`) no es una curvatura: se
    /// muestrea cada trecho entre ellos, desde su postura.
    fn curvature_sign_changes(path: &Path) -> usize {
        let mut runs = vec![Path {
            start: path.start,
            segments: Vec::new(),
        }];
        let mut at = path.start;
        for seg in &path.segments {
            at = end_pose(at, std::slice::from_ref(seg));
            if matches!(seg, Segment::Pivot { .. }) {
                runs.push(Path {
                    start: at,
                    segments: Vec::new(),
                });
            } else if let Some(run) = runs.last_mut() {
                run.segments.push(*seg);
            }
        }
        let mut last = 0.0f64;
        let mut changes = 0;
        for run in runs.iter().filter(|r| !r.segments.is_empty()) {
            let poses = steerline_engine::path::sample(run, 0.05);
            for w in poses.windows(2) {
                let turned = (w[1].heading - w[0].heading).sin();
                let step = (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
                if step <= 0.0 {
                    continue;
                }
                let k = turned / step;
                if k.abs() < 1e-4 {
                    continue;
                }
                if last != 0.0 && k.signum() != last {
                    changes += 1;
                }
                last = k.signum();
            }
        }
        changes
    }

    /// El punto `ahead` m adelante de donde quedó `d`, sobre su rumbo.
    fn ahead_of(d: &Drive, ahead: f64) -> [f64; 3] {
        let at = d.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        pt(at.x + ahead * cos, at.y + ahead * sin)
    }

    /// Tras un giro a la derecha en `mode` (Libre al punto 3 m más allá del
    /// cuarto de círculo de radio mínimo, o Arco de 90° a radio mínimo), un
    /// clic Libre `ahead` m adelante sobre el rumbo nuevo: se acepta, termina en
    /// él, la curvatura cambia de signo a lo más una vez, la vista previa es el
    /// clic y recalcular la trayectoria guardada da los mismos tramos.
    fn turn_then_ahead(mode: Mode, ahead: f64) -> Drive {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let d = driving_in(&mut doc, &out, &live, mode);
        let r = d.vehicle.min_front_axle_radius();
        let mut d = d;
        let turn = if mode == Mode::Free {
            pt(r + 3.0, -r - 3.0)
        } else {
            pt(r, -r)
        };
        d.on_point(turn);
        assert_eq!(d.clicks.len(), 1, "{mode:?}: {}", d.prompt());
        // El volante sigue como lo dejó el giro, también tras un Arco.
        let lead = steerline_engine::kinematics::lead_steer_after(
            d.vehicle.wheelbase(),
            d.start.unwrap(),
            0.0,
            &d.segments,
        );
        assert!(d.steer < -0.3, "{mode:?}: {}", d.steer);
        assert_eq!(
            d.steer,
            lead.clamp(-d.vehicle.max_steer, d.vehicle.max_steer)
        );
        let mut d = switch_to(d, &live, &out, Some(Mode::Free));
        let before = d.clone();
        let cursor = ahead_of(&d, ahead);
        let preview = d.on_cursor_move(cursor);
        d.on_point(cursor);
        let ctx = format!("{mode:?} {ahead} m");
        assert_eq!(d.clicks.len(), 2, "{ctx}: {}", d.prompt());
        let start = d.start.unwrap();
        let end = end_pose(start, &d.segments);
        assert!(
            (end.x - cursor[0]).hypot(end.y - cursor[1]) < 1e-3,
            "{ctx}: {end:?}"
        );
        let path = Path {
            start,
            segments: d.segments.clone(),
        };
        assert!(
            curvature_sign_changes(&path) <= 1,
            "{ctx}: {:?}",
            d.segments
        );
        let committed: f64 = before.segments.iter().map(length).sum();
        let (_, ends) = geometry::solve_path_clicks(&before.vehicle, start, &steps_of(&before));
        let expected = geometry::bounded_wires_with_clicks(
            &d.vehicle,
            d.frame_every,
            d.scale,
            &path,
            committed + PREVIEW_REACH,
            &ends,
        );
        assert_eq!(format!("{preview:?}"), format!("{expected:?}"), "{ctx}");
        match entered(&mut d, &out) {
            Change::New(t) => {
                let again = solve_path(&t.vehicle, t.start, &t.steps());
                assert_eq!(again.segments, d.segments, "{ctx}");
                let settled = geometry::settle(&t.vehicle, t.start, &t.steps());
                assert!(settled.dropped.is_empty(), "{ctx}: {settled:?}");
            }
            other => panic!("{other:?}"),
        }
        d
    }

    #[test]
    fn after_a_libre_turn_a_click_ahead_goes_on_without_an_s() {
        for ahead in [15.0, 25.0, 40.0] {
            turn_then_ahead(Mode::Free, ahead);
        }
    }

    /// Tras un Arco a la derecha a radio mínimo las ruedas quedan al tope. Un
    /// clic Libre adelante, sobre el rumbo de las ruedas: el vehículo se
    /// detiene, endereza el volante en parte y llega en un arco del mismo
    /// lado, sin una S.
    #[test]
    fn after_an_arco_turn_a_libre_click_ahead_steers_back_stopped() {
        for ahead in [15.0, 25.0, 40.0] {
            let d = turn_then_ahead(Mode::Arc, ahead);
            match d.segments[1..] {
                [Segment::Pivot {
                    from_steer,
                    to_steer,
                    ..
                }, Segment::Arc { sweep, .. }] => {
                    assert!(
                        from_steer < to_steer && to_steer < 0.0 && sweep < 0.0,
                        "{ahead} m: {:?}",
                        d.segments
                    );
                }
                ref other => panic!("{ahead} m: {other:?}"),
            }
        }
    }

    /// Tras el mismo Arco, un clic Libre adelante de la carrocería, sobre su
    /// rumbo: el vehículo endereza el volante detenido y sigue en recto.
    #[test]
    fn after_an_arco_turn_a_libre_click_ahead_of_the_body_sets_the_wheels_straight() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
        let r = d.vehicle.min_front_axle_radius();
        d.on_point(pt(r, -r));
        let mut d = switch_to(d, &live, &out, Some(Mode::Free));
        let at = d.at().unwrap();
        assert!(d.steer < -0.3, "{}", d.steer);
        let body = at.heading - d.steer;
        let c = pt(at.x + 20.0 * body.cos(), at.y + 20.0 * body.sin());
        let done = d.segments.len();
        d.on_point(c);
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        let Segment::Pivot { to_steer, .. } = d.segments[done] else {
            panic!("{:?}", d.segments)
        };
        assert!(to_steer.abs() < 1e-9, "{to_steer}");
        for seg in &d.segments[done + 1..] {
            let straight = match *seg {
                Segment::Straight { .. } => true,
                Segment::Arc { radius, .. } => radius >= 1e5 - 1e-6,
                _ => false,
            };
            assert!(straight, "{:?}", d.segments);
        }
        let end = d.at().unwrap();
        assert!((end.x - c[0]).hypot(end.y - c[1]) < 1e-9, "{end:?}");
    }

    #[test]
    fn the_wheel_angle_carries_over_after_an_arco_or_recto_click() {
        for mode in [Mode::Arc, Mode::Straight] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (outbox(), Live::default());
            let mut d = driving_in(&mut doc, &out, &live, Mode::Free);
            d.on_point(pt(30.0, 8.0));
            let before = d.steer;
            assert!(before.abs() > 1e-3, "{before}");
            let mut d = switch_to(d, &live, &out, Some(mode));
            let at = d.at().unwrap();
            let done = d.segments.len();
            let (sin, cos) = at.heading.sin_cos();
            d.on_point(pt(
                at.x + 20.0 * cos - 6.0 * sin,
                at.y + 20.0 * sin + 6.0 * cos,
            ));
            assert_eq!(d.clicks.len(), 2, "{mode:?}: {}", d.prompt());
            let want = steerline_engine::kinematics::lead_steer_after(
                d.vehicle.wheelbase(),
                at,
                before,
                &d.segments[done..],
            )
            .clamp(-d.vehicle.max_steer, d.vehicle.max_steer);
            assert_eq!(d.steer, want, "{mode:?}");
        }
    }

    #[test]
    fn after_an_arco_turn_a_libre_click_turning_on_never_needs_more_than_the_lock() {
        for (ahead, right) in [(1.0, 1.0), (1.5, 0.6), (2.0, 0.4)] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (outbox(), Live::default());
            let mut d = driving_in(&mut doc, &out, &live, Mode::Arc);
            let lock = d.vehicle.max_steer;
            let r = d.vehicle.min_front_axle_radius();
            d.on_point(pt(r, -r));
            let mut d = switch_to(d, &live, &out, Some(Mode::Free));
            let at = d.at().unwrap();
            let (sin, cos) = at.heading.sin_cos();
            let (a, b) = (ahead * r, -right * r);
            let click = pt(at.x + a * cos - b * sin, at.y + a * sin + b * cos);
            d.on_point(click);
            let ctx = format!("({ahead}; -{right}) r");
            assert_eq!(d.clicks.len(), 2, "{ctx}: {}", d.prompt());
            let start = d.start.unwrap();
            let end = end_pose(start, &d.segments);
            assert!(
                (end.x - click[0]).hypot(end.y - click[1]) < 1e-3,
                "{ctx}: {end:?}"
            );
            for seg in &d.segments {
                if let Segment::Transition {
                    from_steer,
                    to_steer,
                    ..
                } = *seg
                {
                    assert!(from_steer.abs() <= lock + 1e-9, "{ctx}: {seg:?}");
                    assert!(to_steer.abs() <= lock + 1e-9, "{ctx}: {seg:?}");
                }
            }
            // El ángulo real de la rueda, el del arrastre, tampoco pasa del tope.
            let path = Path {
                start,
                segments: d.segments.clone(),
            };
            let frames = steerline_engine::kinematics::simulate(&d.vehicle, &path, STEP);
            let worst = frames.iter().map(|f| f.steer.abs()).fold(0.0, f64::max);
            assert!(worst <= lock + 1e-3, "{ctx}: δ real {worst} / tope {lock}");
        }
    }

    fn o500u() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "mercedes-benz-o500u")
            .unwrap()
    }

    /// Conducción Libre de `vehicle` en `doc` (en metros), con inicio en el
    /// origen hacia +X.
    fn dragging(doc: &mut FakeDoc, out: &Outbox, vehicle: Vehicle) -> Drive {
        let mut d = Drive::start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        assert_eq!(d.scale, 1.0);
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        assert_eq!((d.mode, d.stage), (Mode::Free, Stage::Next));
        // Como en OCS: el primer movimiento del cursor cae en el punto de dirección.
        d.on_cursor_move(pt(10.0, 0.0));
        assert!(d.trail().is_empty());
        d
    }

    /// El cursor va en línea recta de `from` a `to`, en pasos de 5 cm.
    fn drag(d: &mut Drive, from: (f64, f64), to: (f64, f64)) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let n = (dx.hypot(dy) / 0.05).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f64 / n as f64;
            d.on_cursor_move(pt(from.0 + dx * t, from.1 + dy * t));
        }
    }

    /// Ningún arco de `segments` gira más cerrado que `radius`.
    fn assert_no_arc_tighter(segments: &[Segment], radius: f64) {
        for segment in segments {
            if let Segment::Arc { radius: r, .. } = *segment {
                assert!(r >= radius - 1e-9, "{r} < {radius}");
            }
        }
    }

    /// La vista previa que debía dar el cursor justo antes del clic que dejó a
    /// `after` desde `before`: la que dibuja ese clic, con una silueta en cada
    /// clic del usuario ya dado y las marcas rojas de su último paso, si las
    /// hay.
    fn preview_of_the_click(before: &Drive, after: &Drive) -> Vec<PreviewWire> {
        let start = after.start.unwrap();
        let after_steps = steps_of(after);
        let (&last, earlier) = after_steps.split_last().unwrap();
        let n = earlier.len();
        // El último clic parte de donde lo deja el anterior, resuelto como al
        // dibujarlos (ver `geometry::walk`).
        let walked = geometry::walk(&after.vehicle, start, 0.0, &after_steps, &after.trails);
        let (from, solved) = (walked[n].at, walked[n].solved.clone());
        let trail = geometry::trail_of(&after.trails, n);
        let extra = match solved {
            // Las marcas del paso final: el arco tangente desde el final de la
            // persecución.
            Solved::Segments(ref all) if !trail.is_empty() => {
                let last_arc = Solved::Segments(all[all.len() - 1..].to_vec());
                let tail: Vec<Segment> = all[..all.len() - 1].to_vec();
                let from = end_pose(from, &tail);
                geometry::click_wires(from, last.0, &last_arc, after.scale)
            }
            _ => geometry::click_wires(from, last.0, &solved, after.scale),
        };
        // Las siluetas van al final de cada clic ya dado tal como lo dibuja el
        // clic: el anterior puede haberse resuelto de nuevo hacia este.
        let nodes: Vec<usize> = if after.nodes.is_empty() {
            (0..after_steps.len()).collect()
        } else {
            (0..after_steps.len()).filter(|&i| after.nodes[i]).collect()
        };
        let (_, ends) = geometry::solve_path_nodes(
            &after.vehicle,
            start,
            0.0,
            &after_steps,
            &after.trails,
            &nodes,
        );
        let ends: Vec<f64> = ends.into_iter().flatten().collect();
        assert_eq!(ends, after.click_ends);
        let ends = &ends[..ends.len() - 1];
        assert_eq!(ends.len(), before.click_ends.len());
        let committed = ends.last().copied().unwrap_or(0.0);
        let mut wires = geometry::bounded_wires_with_clicks(
            &after.vehicle,
            after.frame_every,
            after.scale,
            &Path {
                start,
                segments: after.segments.clone(),
            },
            committed + PREVIEW_REACH,
            ends,
        );
        wires.extend(extra);
        wires
    }

    /// El caso de la bahía con el O 500 U, que el Libre geométrico no lograba:
    /// el cursor entra a la bahía (8; −2,5) y vuelve a salir hacia (16; −2,5),
    /// y el clic allá fija el tramo. Se acepta, nunca gira más cerrado que el
    /// mínimo, termina en el clic y es un solo clic del usuario.
    #[test]
    fn a_dragged_bay_is_driven_without_turning_tighter_than_the_minimum() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, o500u());
        let min = d.min_radius();
        assert_eq!(decimal(min), "9,83");
        drag(&mut d, (0.0, 0.0), (8.0, -2.5));
        drag(&mut d, (8.0, -2.5), (16.0, -2.5));
        assert!(!d.trail().is_empty());
        assert!(d.clicks.is_empty(), "el rastro no se fija sin clic");
        let preview = d.on_cursor_move(pt(16.0, -2.5));
        let before = d.clone();
        assert!(matches!(d.on_point(pt(16.0, -2.5)), CommandStep::NeedPoint));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert!(d.trail().is_empty());
        assert_eq!(d.user_clicks(), 1);
        // Un solo paso, el clic, con su rastro.
        assert_eq!(d.clicks, vec![Click { x: 16.0, y: -2.5 }]);
        assert_eq!(d.steering, vec![Steering::Track { radius: None }]);
        assert!(d.nodes.is_empty());
        assert_eq!(d.trails.len(), 1);
        assert_eq!(d.trails[0], before.trail()[..d.trails[0].len()]);
        assert!(d.trails[0].len() + 1 >= before.trail().len());
        assert_no_arc_tighter(&d.segments, min);
        let end = d.at().unwrap();
        assert!((end.x - 16.0).hypot(end.y + 2.5) < 1e-9, "{end:?}");
        // El vehículo entra a la bahía: su eje delantero pasa por y ≤ −2,5.
        let deepest = steerline_engine::path::sample(
            &Path {
                start: d.start.unwrap(),
                segments: d.segments.clone(),
            },
            0.05,
        )
        .iter()
        .map(|p| p.y)
        .fold(f64::MAX, f64::min);
        assert!(deepest <= -2.5 + 1e-9, "{deepest}");
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );

        // Rehacer el dibujo guardado da los mismos tramos, sin pasos quitados.
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.trails, d.trails);
        assert_eq!(t.node_ends(), vec![0]);
        let again = geometry::trajectory_path(&t);
        assert_eq!(again.segments, d.segments);
        assert!(resettled(&t).dropped.is_empty());
        // Una silueta en el inicio y otra en el clic, no una por punto del rastro.
        assert_eq!(geometry::Geometry::of(&t).frame_s().len(), 2);
    }

    /// Un rastro en zigzag cerrado (pasos de 0,3 m alternando ±60°) nunca da
    /// un radio menor que el mínimo y el clic al final nunca se rechaza.
    #[test]
    fn a_tight_zigzag_trail_never_turns_tighter_than_the_minimum() {
        for vehicle in [o500u(), e12(), bus()] {
            for count in [40, 41, 200, 201] {
                let mut doc = FakeDoc::with_insunits(6);
                let out = outbox();
                let mut d = dragging(&mut doc, &out, vehicle.clone());
                let min = d.min_radius();
                let lock = d.vehicle.max_steer;
                let mut at = (0.0, 0.0);
                let ctx = format!("{} {count}", vehicle.id);
                for k in 0..count {
                    let a = if k % 2 == 0 { 60.0f64 } else { -60.0 }.to_radians();
                    at = (at.0 + 0.3 * a.cos(), at.1 + 0.3 * a.sin());
                    d.on_cursor_move(pt(at.0, at.1));
                    // Pasada la partida, la vista previa nunca rechaza el cursor.
                    if at.0 > 2.0 * d.settings().lookahead {
                        let plan = d.plan(Click { x: at.0, y: at.1 }).unwrap();
                        assert!(
                            matches!(plan.last, Solved::Segments(_)),
                            "{ctx}: {k} {:?}",
                            plan.last
                        );
                    }
                }
                assert_no_arc_tighter(pursuit_segments(&d), min);
                d.on_point(pt(at.0, at.1));
                assert_eq!(d.user_clicks(), 1, "{ctx}: {}", d.prompt());
                assert!(!d.prompt().contains("Elija"), "{ctx}: {}", d.prompt());
                assert_no_arc_tighter(&d.segments, min);
                let path = Path {
                    start: d.start.unwrap(),
                    segments: d.segments.clone(),
                };
                let frames = steerline_engine::kinematics::simulate(&d.vehicle, &path, STEP);
                let worst = frames.iter().map(|f| f.steer.abs()).fold(0.0, f64::max);
                assert!(worst <= lock + 1e-3, "{ctx}: δ {worst} / tope {lock}");
                let t = match entered(&mut d, &out) {
                    Change::New(t) => t,
                    other => panic!("{other:?}"),
                };
                assert_eq!(geometry::trajectory_path(&t).segments, d.segments, "{ctx}");
            }
        }
    }

    /// El ruido del mouse no agrega pasos: el cursor quieto, temblando a menos
    /// de un paso del rastro o detrás del vehículo.
    #[test]
    fn mouse_noise_adds_no_trail_points() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        let step = d.trail_step();
        assert_eq!(step, (d.vehicle.wheelbase() / 20.0).max(0.25));
        // Temblando alrededor del vehículo.
        for k in 0..100 {
            let a = k as f64;
            d.on_cursor_move(pt(0.9 * step * a.cos(), 0.9 * step * a.sin()));
        }
        // Quieto en el mismo punto.
        for _ in 0..20 {
            d.on_cursor_move(pt(0.5 * step, 0.0));
        }
        assert!(d.trail().is_empty(), "{:?}", d.trail());
        // Detrás del vehículo, o a más de 90° de su rumbo.
        for k in 0..40 {
            d.on_cursor_move(pt(-1.0 - 0.5 * k as f64, 0.5));
            d.on_cursor_move(pt(-0.01, 3.0 + 0.5 * k as f64));
        }
        assert!(d.trail().is_empty(), "{:?}", d.trail());
        // Un paso adelante sí entra, una vez.
        d.on_cursor_move(pt(2.0 * step, 0.0));
        assert_eq!(
            d.trail(),
            vec![Click {
                x: 2.0 * step,
                y: 0.0
            }]
        );
        for k in 0..50 {
            let a = k as f64;
            d.on_cursor_move(pt(2.0 * step + 0.9 * step * a.cos(), 0.9 * step * a.sin()));
            d.on_cursor_move(pt(2.0 * step, 0.0));
        }
        assert_eq!(d.trail().len(), 1, "{:?}", d.trail());
        // Ningún tramo de largo 0, ni hacia un punto a más de 90° del rumbo
        // (que daría un arco de más de media vuelta). El clic termina en su
        // punto.
        drag(&mut d, (2.0 * step, 0.0), (20.0, 3.0));
        d.on_point(pt(20.0, 3.0));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert_eq!(d.clicks, vec![Click { x: 20.0, y: 3.0 }]);
        for segment in &d.segments {
            // El giro detenido del clic no tiene largo: no avanza.
            if matches!(segment, Segment::Pivot { .. }) {
                continue;
            }
            assert!(length(segment) > 1e-3, "{segment:?}");
            if let Segment::Arc { sweep, .. } = *segment {
                assert!(sweep.abs() <= std::f64::consts::PI, "{sweep}");
            }
        }
        let at = d.at().unwrap();
        assert!((at.x - 20.0).hypot(at.y - 3.0) < 1e-9, "{at:?}");
        assert_eq!(path_of(&d).segments, d.segments);
    }

    #[test]
    fn a_free_click_without_a_trail_is_one_waypoint_step() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        let before = d.clone();
        let preview = d.on_cursor_move(pt(30.0, 6.0));
        d.on_point(pt(30.0, 6.0));
        assert_eq!(d.clicks, vec![Click { x: 30.0, y: 6.0 }]);
        assert_eq!(d.steering, vec![Steering::Waypoint { radius: None }]);
        assert!(d.nodes.is_empty());
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
        let end = d.at().unwrap();
        assert!((end.x - 30.0).hypot(end.y - 6.0) < 1e-6, "{end:?}");
    }

    /// Dos clics, cada uno tras un arrastre: dos clics del usuario, una silueta
    /// por cada uno (en la vista previa y en el dibujo) y la vista previa igual
    /// al clic.
    #[test]
    fn each_user_click_gets_one_silhouette_and_the_preview_equals_the_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (10.0, 0.0));
        drag(&mut d, (10.0, 0.0), (20.0, 2.0));
        d.on_point(pt(20.0, 2.0));
        assert_eq!(d.clicks.len(), 1);
        assert_eq!(d.steering, vec![Steering::Track { radius: None }]);
        assert_eq!(d.click_ends.len(), 1);
        drag(&mut d, (20.0, 2.0), (35.0, 8.0));
        drag(&mut d, (35.0, 8.0), (45.0, 8.0));
        let before = d.clone();
        let preview = d.on_cursor_move(pt(45.0, 8.0));
        d.on_point(pt(45.0, 8.0));
        assert_eq!(d.user_clicks(), 2, "{}", d.prompt());
        assert_eq!(d.click_ends.len(), 2);
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.node_ends(), vec![0, 1]);
        assert_eq!(geometry::Geometry::of(&t).frame_s().len(), 3);
        assert_eq!(geometry::trajectory_path(&t).segments, d.segments);
    }

    #[test]
    fn a_refused_free_click_keeps_the_trail() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (6.0, 0.0));
        drag(&mut d, (6.0, 0.0), (12.0, 1.5));
        let trail = d.trail().to_vec();
        assert!(!trail.is_empty());
        d.on_point(pt(-5.0, 0.0));
        assert!(d.prompt().contains("detrás"), "{}", d.prompt());
        assert!(d.clicks.is_empty());
        assert_eq!(d.trail(), trail);
        d.on_point(pt(12.0, 1.5));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert_eq!(d.steering, vec![Steering::Track { radius: None }]);
        assert_eq!(d.trails[0], trail[..d.trails[0].len()]);
        let end = d.at().unwrap();
        assert!((end.x - 12.0).hypot(end.y - 1.5) < 1e-9, "{end:?}");
        assert!(d.trail().is_empty());
    }

    #[test]
    fn switching_mode_or_settings_drops_the_trail() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (outbox(), Live::default());
        let d = Drive::start(
            &mut doc,
            e12(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        )
        .parked_in(live.clone());
        let mut d = switch_to(d, &live, &out, None);
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        drag(&mut d, (0.0, 0.0), (12.0, 0.0));
        // Un clic rechazado guarda la conducción con su rastro.
        d.on_point(pt(-5.0, 0.0));
        assert!(!d.trail().is_empty());
        let d = switch_to(d, &live, &out, None);
        assert!(d.pursuit.is_none());
        let mut d = switch_to(d, &live, &out, Some(Mode::Straight));
        // En recto el cursor no deja rastro.
        drag(&mut d, (0.0, 0.0), (12.0, 0.0));
        assert!(d.trail().is_empty());
        d.on_point(pt(12.0, 0.0));
        assert_eq!(d.steering, vec![Steering::Arc]);
    }

    #[test]
    fn continuing_a_dragged_trajectory_keeps_its_user_clicks() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (20.0, 2.0));
        d.on_point(pt(20.0, 2.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.click_ends, d.click_ends);
        assert_eq!(c.travel, d.travel);
        let at = c.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        let ahead = (at.x + 15.0 * cos, at.y + 15.0 * sin);
        drag(&mut c, (at.x, at.y), ahead);
        c.on_point(pt(ahead.0, ahead.1));
        assert_eq!(c.user_clicks(), 2, "{}", c.prompt());
        let second = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(second.id, first.id);
        assert_eq!(second.node_ends().len(), 2);
        assert_eq!(second.trails[..first.trails.len()], first.trails[..]);
        assert_eq!(geometry::trajectory_path(&second).segments, c.segments);
    }

    #[test]
    fn the_libre_prompt_shows_the_mode_and_radius() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let d = dragging(&mut doc, &out, o500u());
        assert_eq!(
            d.prompt(),
            "Siguiente punto [modo libre, radio mínimo 9,83 m] (Enter termina):"
        );
    }

    /// Un rastro largo (unos 200 m, cientos de puntos) sigue dando una vista
    /// previa rápida: cada movimiento del cursor solo agrega los pasos de
    /// persecución nuevos y rehace los de los últimos metros, que dependen de
    /// dónde está el cursor, y simula lo recorrido como siempre.
    #[test]
    #[ignore = "tiempo: correr en release con --ignored"]
    fn a_long_trail_previews_fast() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        // Un arco suave de 60 m de radio, hacia la izquierda: unos 200 m.
        let radius = 60.0;
        let n = 4000;
        let mut slowest = std::time::Duration::ZERO;
        for k in 1..=n {
            let a = (200.0 / radius) * k as f64 / n as f64;
            let cursor = pt(radius * a.sin(), radius * (1.0 - a.cos()));
            let t = std::time::Instant::now();
            let wires = d.on_cursor_move(cursor);
            if k > n - 20 {
                slowest = slowest.max(t.elapsed());
            }
            assert!(!wires.is_empty());
        }
        eprintln!(
            "rastro de {} puntos: la vista previa más lenta de las últimas 20 tardó {slowest:?}",
            d.trail().len()
        );
        assert!(d.trail().len() > 300, "{}", d.trail().len());
        assert!(
            slowest < std::time::Duration::from_millis(50),
            "{slowest:?}"
        );
    }

    /// Tras arrastrar en recto, un clic a un lado del final, sin llevar el
    /// cursor hasta él, queda dentro del círculo de giro desde el final de la
    /// persecución: el clic deja fuera los últimos pasos de ella, hasta uno
    /// desde el que lo alcanza, lo avisa y termina exactamente en él. La vista
    /// previa es igual al clic. Un clic donde ya está el cursor, no avisa.
    #[test]
    fn a_click_inside_the_circle_from_the_pursuit_end_backs_off_without_a_message() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (20.0, 0.0));
        let click = Click { x: 20.0, y: 4.0 };
        let plan = d.plan(click).unwrap();
        assert!(
            plan.dropped >= 1.0,
            "el caso que se prueba: {}",
            plan.dropped
        );
        let before = d.clone();
        let preview = d.preview(click);
        d.on_point(pt(click.x, click.y));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert!(d.note.is_none(), "{}", d.prompt());
        let end = d.at().unwrap();
        assert!((end.x - click.x).hypot(end.y - click.y) < 1e-9, "{end:?}");
        assert_no_arc_tighter(&d.segments, d.min_radius());
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
        // El clic donde ya está el cursor tampoco dice nada.
        let at = d.at().unwrap();
        let (sin, cos) = at.heading.sin_cos();
        let ahead = (at.x + 12.0 * cos, at.y + 12.0 * sin);
        drag(&mut d, (at.x, at.y), ahead);
        d.on_point(pt(ahead.0, ahead.1));
        assert_eq!(d.user_clicks(), 2, "{}", d.prompt());
        assert!(d.note.is_none(), "{}", d.prompt());
    }

    /// Un clic que no se alcanza desde ningún punto del rastro (aquí, detrás
    /// del punto de partida) se rechaza y el rastro se conserva entero.
    #[test]
    fn a_click_unreachable_from_the_whole_trail_is_refused() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (15.0, 1.0));
        let trail = d.trail().to_vec();
        d.on_point(pt(1.0, 8.0));
        assert!(d.clicks.is_empty());
        assert!(d.prompt().contains("Punto detrás"), "{}", d.prompt());
        assert_eq!(d.trail(), trail);
    }

    /// La bahía del O 500 U con lo que OCS manda de verdad: el primer
    /// movimiento del cursor tras el clic de dirección cae en ese punto, justo
    /// adelante, y a veces el cursor sale disparado hacia adelante antes de
    /// arrastrar. El rastro sigue el recorrido más reciente del cursor: el bus
    /// entra a la bahía igual y termina en el clic.
    #[test]
    fn a_bay_drag_after_a_cursor_move_ahead_still_enters_the_bay() {
        // La bahía sin esos movimientos, con el arrastre seguido de verdad.
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut plain = dragging(&mut doc, &out, o500u());
        drag(&mut plain, (0.0, 0.0), (8.0, -2.5));
        drag(&mut plain, (8.0, -2.5), (16.0, -2.5));
        plain.on_point(pt(16.0, -2.5));
        assert_eq!(plain.steering, vec![Steering::Track { radius: None }]);
        for (direction, flick) in [(10.0, None), (20.0, None), (10.0, Some(30.0))] {
            let ctx = format!("{direction} m {flick:?}");
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let mut d = Drive::start(
                &mut doc,
                o500u(),
                DEFAULT_FRAME_EVERY,
                FreeSteer::default(),
                out.open(0),
            );
            d.on_point(pt(0.0, 0.0));
            d.on_point(pt(direction, 0.0));
            d.on_cursor_move(pt(direction, 0.0));
            if let Some(ahead) = flick {
                d.on_cursor_move(pt(ahead, 0.0));
                assert_eq!(d.trail().len(), 1, "{ctx}: el movimiento rápido entra");
            } else {
                assert!(d.trail().is_empty(), "{ctx}: {:?}", d.trail());
            }
            drag(&mut d, (0.0, 0.0), (8.0, -2.5));
            drag(&mut d, (8.0, -2.5), (16.0, -2.5));
            assert!(
                d.trail().iter().all(|c| c.x <= 16.0 + 1e-9),
                "{ctx}: {:?}",
                d.trail()
            );
            let before = d.clone();
            let preview = d.on_cursor_move(pt(16.0, -2.5));
            d.on_point(pt(16.0, -2.5));
            assert!(d.note.is_none(), "{ctx}: {}", d.prompt());
            assert_eq!(d.user_clicks(), 1, "{ctx}");
            let end = d.at().unwrap();
            assert!((end.x - 16.0).hypot(end.y + 2.5) < 1e-9, "{ctx}: {end:?}");
            assert_no_arc_tighter(&d.segments, d.min_radius());
            let deepest = steerline_engine::path::sample(
                &Path {
                    start: d.start.unwrap(),
                    segments: d.segments.clone(),
                },
                0.05,
            )
            .iter()
            .map(|p| p.y)
            .fold(f64::MAX, f64::min);
            assert!(deepest <= -2.4, "{ctx}: {deepest}");
            // No un solo arco geométrico hasta el clic: el mismo arrastre.
            assert_eq!(d.clicks, plain.clicks, "{ctx}");
            assert_eq!(d.trails, plain.trails, "{ctx}");
            assert_eq!(d.segments, plain.segments, "{ctx}");
            assert_eq!(
                format!("{preview:?}"),
                format!("{:?}", preview_of_the_click(&before, &d)),
                "{ctx}"
            );
        }
    }

    /// Un cursor que vuelve sobre lo arrastrado rehace el rastro desde ahí.
    #[test]
    fn a_cursor_going_back_over_the_trail_rewinds_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (20.0, 0.0));
        let long = d.trail().len();
        drag(&mut d, (20.0, 0.0), (10.0, 0.0));
        assert!(d.trail().len() < long, "{} / {long}", d.trail().len());
        let step = d.trail_step();
        assert!(
            d.trail().iter().all(|c| c.x <= 10.0 + step),
            "{:?}",
            d.trail()
        );
        d.on_point(pt(10.0, 0.0));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        let end = d.at().unwrap();
        assert!((end.x - 10.0).hypot(end.y) < 1e-9, "{end:?}");
    }

    /// El tope de 2 km de un clic vale para todo su tramo, rastro incluido: el
    /// rastro no pasa de él y un clic que lo pasaría se rechaza con el aviso de
    /// siempre, y el rastro se conserva.
    #[test]
    fn a_click_with_its_trail_is_capped_at_two_kilometres() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        for k in 1..=199 {
            d.record_trail(Click {
                x: 10.0 * k as f64,
                y: 0.0,
            });
        }
        assert_eq!(d.trail().len(), 199);
        // Un punto más allá de 2 km de rastro no entra.
        d.record_trail(Click { x: 2010.0, y: 0.0 });
        assert_eq!(d.trail().len(), 199);
        let trail = d.trail().to_vec();
        d.on_point(pt(2050.0, 0.0));
        assert!(d.clicks.is_empty());
        assert!(d.prompt().contains("2050 m"), "{}", d.prompt());
        assert!(d.prompt().contains("2 km"), "{}", d.prompt());
        assert_eq!(d.trail(), trail);
        // Justo bajo el tope se acepta.
        d.on_point(pt(1995.0, 0.0));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert!(!d.prompt().contains("2 km"), "{}", d.prompt());
    }

    /// La y del cambio de carril del ensayo en vivo: de y = −1,75 a y = −5
    /// entre x = −46 y x = −34, una S suave, y después recto.
    fn lane_y(x: f64) -> f64 {
        let t = ((x + 46.0) / 12.0).clamp(0.0, 1.0);
        -1.75 - 3.25 * (3.0 * t * t - 2.0 * t * t * t)
    }

    /// El O 500 U desde (−58; −1,75) hacia +X; el cursor sigue el cambio de
    /// carril con un movimiento cada `spacing` m, de x = −52 a x = `to`.
    fn lane_shift(doc: &mut FakeDoc, out: &Outbox, spacing: f64, to: f64) -> Drive {
        let mut d = Drive::start(
            doc,
            o500u(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        d.on_point(pt(-58.0, -1.75));
        d.on_point(pt(-52.0, -1.75));
        let n = ((to + 52.0) / spacing).round() as usize;
        for k in 0..=n {
            let x = -52.0 + spacing * k as f64;
            d.on_cursor_move(pt(x, lane_y(x)));
        }
        d
    }

    /// Cómo queda el eje delantero al final de cada tramo de `segments` desde
    /// `start`: tras cada arco de la persecución y el arco final.
    fn segment_ends(start: Pose, segments: &[Segment]) -> Vec<Pose> {
        let mut at = start;
        segments
            .iter()
            .map(|segment| {
                at = end_pose(at, std::slice::from_ref(segment));
                at
            })
            .collect()
    }

    /// El ensayo en vivo: arrastrar un cambio de carril con el O 500 U. El
    /// vehículo persigue el camino del cursor: tras la S su rumbo se asienta en
    /// el del carril nuevo (a menos de 1° desde 3 L después de la S), sin el
    /// zigzag de ±10° de pasar por cada punto del rastro, y el clic al final
    /// llega exacto, con el rumbo del carril a menos de 1°. Con el clic a solo
    /// 2 L de la S (x = −22, el ensayo tal cual), el vehículo aún no se asentó:
    /// la S pide un radio de 7,4 m, menor que el mínimo del bus, que se pasa
    /// del carril, y el arco final a 1 Ld del clic llega con menos de 3° (el
    /// límite de la prueba; antes, 10°).
    #[test]
    fn a_dragged_lane_shift_settles_on_the_new_lane_without_zigzag() {
        for spacing in [0.05, 0.1, 0.25, 0.3] {
            for to in [-22.0, 0.0] {
                let ctx = format!("cada {spacing} m hasta x = {to}");
                let mut doc = FakeDoc::with_insunits(6);
                let out = outbox();
                let mut d = lane_shift(&mut doc, &out, spacing, to);
                let before = d.clone();
                let preview = d.on_cursor_move(pt(to, -5.0));
                d.on_point(pt(to, -5.0));
                assert!(d.note.is_none(), "{ctx}: {}", d.prompt());
                assert_eq!(
                    format!("{preview:?}"),
                    format!("{:?}", preview_of_the_click(&before, &d)),
                    "{ctx}"
                );
                assert_eq!(d.user_clicks(), 1, "{ctx}");
                assert_no_arc_tighter(&d.segments, d.min_radius());
                let end = d.at().unwrap();
                assert!((end.x - to).hypot(end.y + 5.0) < 1e-9, "{ctx}: {end:?}");
                let last = end.heading.to_degrees();
                let bound = if to < -20.0 { 3.0 } else { 1.0 };
                assert!(last.abs() < bound, "{ctx}: rumbo final {last}°");
                let poses = segment_ends(d.start.unwrap(), &d.segments);
                let (_, chased) = poses.split_last().unwrap();
                let settled = -34.0 + 3.0 * d.vehicle.wheelbase();
                for p in chased.iter().filter(|p| p.x >= settled) {
                    let h = p.heading.to_degrees();
                    assert!(h.abs() < 1.0, "{ctx}: rumbo {h}° en x = {}", p.x);
                }
                // Tras la S, el rumbo no cambia de signo paso a paso.
                let after: Vec<f64> = chased
                    .iter()
                    .filter(|p| p.x >= -34.0)
                    .map(|p| p.heading.to_degrees())
                    .filter(|h| h.abs() > 0.1)
                    .collect();
                let flips = after.windows(2).filter(|w| w[0] * w[1] < 0.0).count();
                assert!(flips <= 2, "{ctx}: {flips} cambios de signo: {after:?}");
                // Rehacer el dibujo guardado da los mismos tramos, sin pasos quitados.
                let t = enter_and_finish(&mut d, &mut doc, &out);
                assert_eq!(geometry::trajectory_path(&t).segments, d.segments, "{ctx}");
                assert!(resettled(&t).dropped.is_empty(), "{ctx}");
            }
        }
    }

    /// Con un radio de giro fijado en el Volante, mayor que el mínimo, la
    /// persecución nunca gira más cerrado que él, y el clic llega exacto.
    #[test]
    fn a_drag_never_turns_tighter_than_the_radius_that_is_set() {
        for radius in [12.0, 20.0] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let free = FreeSteer {
                radius: Some(radius),
                ..FreeSteer::default()
            };
            let mut d = Drive::start(&mut doc, o500u(), DEFAULT_FRAME_EVERY, free, out.open(0));
            d.on_point(pt(-58.0, -1.75));
            d.on_point(pt(-52.0, -1.75));
            for k in 0..=1040 {
                let x = -52.0 + 0.05 * k as f64;
                d.on_cursor_move(pt(x, lane_y(x)));
            }
            assert_no_arc_tighter(pursuit_segments(&d), radius);
            d.on_point(pt(0.0, -5.0));
            assert!(d.note.is_none(), "{radius}: {}", d.prompt());
            assert_no_arc_tighter(&d.segments, radius);
            let end = d.at().unwrap();
            assert!((end.x).hypot(end.y + 5.0) < 1e-9, "{radius}: {end:?}");
            assert!(end.heading.to_degrees().abs() < 1.0, "{radius}: {end:?}");
        }
    }

    /// Lo que hace el complemento con el paso `step` de un comando que deja un
    /// cambio en el buzón: el cambio, aplicado al dibujo.
    fn applied(step: CommandStep, out: &Outbox, doc: &mut FakeDoc) -> Trajectory {
        let CommandStep::Dispatch(line) = step else {
            panic!("se esperaba FINISH: {step:?}");
        };
        let Some(Ok(commands::Command::Finish(generation))) = commands::parse(&line) else {
            panic!("«{line}» no es FINISH");
        };
        let change = out
            .claim(generation, 0)
            .expect("el cambio quedó en el buzón");
        edit::apply(doc, change)
            .unwrap()
            .expect("se dibujó la trayectoria")
    }

    /// El O 500 U desde (−70; −1,75) hacia +X: un clic sin arrastre en
    /// (−52; −1,75) y después el cambio de carril arrastrado hasta (0; −5), con
    /// un movimiento del cursor cada 5 cm. Dibujada.
    fn clicked_then_dragged(doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let mut d = Drive::start(
            doc,
            o500u(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        d.on_point(pt(-70.0, -1.75));
        d.on_point(pt(-64.0, -1.75));
        d.on_point(pt(-52.0, -1.75));
        for k in 0..=1040 {
            let x = -52.0 + 0.05 * k as f64;
            d.on_cursor_move(pt(x, lane_y(x)));
        }
        d.on_cursor_move(pt(0.0, -5.0));
        d.on_point(pt(0.0, -5.0));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(
            d.steering,
            [
                Steering::Waypoint { radius: None },
                Steering::Track { radius: None }
            ]
        );
        enter_and_finish(&mut d, doc, out)
    }

    /// El rumbo (°) del eje delantero de `path` al final de cada tramo que
    /// termina en x ≥ `from`, salvo el último, y el rumbo final.
    fn headings_from(path: &Path, from: f64) -> (Vec<(f64, f64)>, f64) {
        let ends = segment_ends(path.start, &path.segments);
        let (last, chased) = ends.split_last().unwrap();
        let after = chased
            .iter()
            .filter(|p| p.x >= from)
            .map(|p| (p.x, p.heading.to_degrees()))
            .collect();
        (after, last.heading.to_degrees())
    }

    /// Cuántas veces cambia de signo el rumbo en `headings` (sin contar los de
    /// menos de 0,1°): el zigzag.
    fn sign_flips(headings: &[(f64, f64)]) -> usize {
        let signed: Vec<f64> = headings
            .iter()
            .map(|&(_, h)| h)
            .filter(|h| h.abs() > 0.1)
            .collect();
        signed.windows(2).filter(|w| w[0] * w[1] < 0.0).count()
    }

    /// `EDIT` del clic anterior a un cambio de carril arrastrado: la
    /// persecución se rehace desde donde parte ahora el vehículo, así que el
    /// arrastre sigue suave (sin zigzag, a menos de 1° del carril desde 3 L
    /// después de la S), termina en el clic con el rumbo a menos de 1° del de
    /// la trayectoria sin editar y no se quita nada. Antes (un paso `Follow` por
    /// arco), mover ese punto 0,5 m quitaba 63 de los 71 pasos y el clic
    /// llegaba girado 23°.
    #[test]
    fn editing_the_click_before_a_dragged_lane_shift_re_pursues_it_smoothly() {
        for dy in [0.5, 1.0, -0.5, -1.0] {
            let ctx = format!("{dy} m");
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let first = clicked_then_dragged(&mut doc, &out);
            assert_eq!(first.trails.len(), 2);
            assert!(first.trails[0].is_empty() && first.trails[1].len() > 100);
            let (_, unedited) = headings_from(&geometry::trajectory_path(&first), -34.0);
            let mut e = edit::EditNodes::start(&mut doc, out.open(0)).unwrap();
            e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
            e.on_point(pt(-52.0, -1.75));
            let to = pt(-52.0, -1.75 + dy);
            assert!(!e.on_cursor_move(to).is_empty(), "{ctx}: vista previa");
            let moved = applied(e.on_point(to), &out, &mut doc);
            assert_eq!(
                moved.clicks[0],
                Click {
                    x: -52.0,
                    y: -1.75 + dy
                },
                "{ctx}"
            );
            assert_eq!(moved.clicks[1], first.clicks[1], "{ctx}");
            assert_eq!(moved.steering, first.steering, "{ctx}");
            assert_eq!(moved.trails, first.trails, "{ctx}");
            assert!(resettled(&moved).dropped.is_empty(), "{ctx}");
            assert!(
                doc.errors.iter().all(|e| !e.contains("Atención")),
                "{ctx}: {:?}",
                doc.errors
            );
            let path = geometry::trajectory_path(&moved);
            assert_no_arc_tighter(&path.segments, moved.vehicle.min_front_axle_radius());
            let end = end_pose(path.start, &path.segments);
            // A menos de 1 mm: el paso final puede ser el recto de un punto a
            // menos de 1 mm de la línea del rumbo.
            assert!(end.x.hypot(end.y + 5.0) <= 1e-3, "{ctx}: {end:?}");
            let (after, last) = headings_from(&path, -34.0);
            assert!(
                (last - unedited).abs() < 1.0,
                "{ctx}: rumbo final {last}° / sin editar {unedited}°"
            );
            let settled = -34.0 + 3.0 * moved.vehicle.wheelbase();
            for &(x, h) in after.iter().filter(|(x, _)| *x >= settled) {
                assert!(h.abs() < 1.0, "{ctx}: rumbo {h}° en x = {x}");
            }
            let flips = sign_flips(&after);
            assert!(flips <= 2, "{ctx}: {flips} cambios de signo: {after:?}");
        }
    }

    /// El Yutong E12 arrastrado por una vuelta en U del cursor de 9,25 m de
    /// radio (más que su radio mínimo, 9,16 m), con el clic 3,5 m después:
    /// el clic llega sin dejar nada fuera. Dibujada.
    fn u_turn(doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let r = 9.25;
        let mut d = dragging(doc, out, e12());
        drag(&mut d, (10.0, 0.0), (20.0, 0.0));
        let n = 400;
        for k in 1..=n {
            let a = -FRAC_PI_2 + std::f64::consts::PI * k as f64 / n as f64;
            d.on_cursor_move(pt(20.0 + r * a.cos(), r + r * a.sin()));
        }
        drag(&mut d, (20.0, 2.0 * r), (16.5, 2.0 * r));
        let plan = d
            .plan(Click {
                x: 16.5,
                y: 2.0 * r,
            })
            .unwrap();
        assert_eq!(plan.dropped, 0.0);
        d.on_point(pt(16.5, 2.0 * r));
        assert!(d.note.is_none(), "{}", d.prompt());
        enter_and_finish(&mut d, doc, out)
    }

    /// `VEHICLE` de la vuelta en U del E12 al O 500 U (radio mínimo 9,83 m,
    /// más que la vuelta): la persecución rehecha no alcanza el clic desde su
    /// final y sale de un paso anterior, unos 40 m antes. El clic se conserva y
    /// termina en su punto, sin mensajes.
    #[test]
    fn a_bigger_vehicle_leaves_out_part_of_a_drag_without_a_message() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = u_turn(&mut doc, &out);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let mut c = edit::ChangeVehicle::start(&mut doc, o500u(), out.open(0)).unwrap();
        let changed = applied(
            c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0)),
            &out,
            &mut doc,
        );
        assert_eq!(changed.clicks, first.clicks);
        assert_eq!(changed.trails, first.trails);
        let settled = resettled(&changed);
        assert!(settled.dropped.is_empty());
        let [(0, metres)] = settled.shortened[..] else {
            panic!("{:?}", settled.shortened)
        };
        assert!((30.0..50.0).contains(&metres), "{metres}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let path = geometry::trajectory_path(&changed);
        assert_no_arc_tighter(&path.segments, changed.vehicle.min_front_axle_radius());
        let end = end_pose(path.start, &path.segments);
        assert!((end.x - 16.5).hypot(end.y - 18.5) <= 1e-3, "{end:?}");
    }

    /// `EDIT` del clic de la vuelta en U a (17,5; 17,5), dentro de la vuelta:
    /// el E12 ya no lo alcanza desde el final de la persecución y el clic sale
    /// de un paso anterior, sin mensajes.
    #[test]
    fn editing_a_dragged_click_leaves_out_part_of_its_drag_without_a_message() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = u_turn(&mut doc, &out);
        let mut e = edit::EditNodes::start(&mut doc, out.open(0)).unwrap();
        e.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        e.on_point(pt(16.5, 18.5));
        let moved = applied(e.on_point(pt(17.5, 17.5)), &out, &mut doc);
        assert_eq!(moved.clicks, vec![Click { x: 17.5, y: 17.5 }]);
        let settled = resettled(&moved);
        let [(0, metres)] = settled.shortened[..] else {
            panic!("{:?}", settled.shortened)
        };
        assert!(metres >= 1.0, "{metres}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let path = geometry::trajectory_path(&moved);
        let end = end_pose(path.start, &path.segments);
        assert!((end.x - 17.5).hypot(end.y - 17.5) <= 1e-3, "{end:?}");
    }

    /// `VEHICLE` de una bahía arrastrada con el Yutong E12 (radio mínimo
    /// 9,16 m) al O 500 U (9,83 m): el clic conserva su rastro y la persecución
    /// se rehace con el vehículo nuevo, sin girar más cerrado que su radio
    /// mínimo, y termina en el clic: un solo paso, nada que quitar en cadena.
    #[test]
    fn a_bigger_vehicle_re_pursues_a_dragged_bay() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (0.0, 0.0), (8.0, -2.5));
        drag(&mut d, (8.0, -2.5), (16.0, -2.5));
        d.on_cursor_move(pt(16.0, -2.5));
        d.on_point(pt(16.0, -2.5));
        assert!(d.note.is_none(), "{}", d.prompt());
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let bus = o500u();
        let min = bus.min_front_axle_radius();
        assert!(min > first.vehicle.min_front_axle_radius() + 0.6);
        let mut c = edit::ChangeVehicle::start(&mut doc, bus.clone(), out.open(0)).unwrap();
        let changed = applied(
            c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0)),
            &out,
            &mut doc,
        );
        assert_eq!(changed.vehicle, bus);
        assert_eq!(changed.clicks, first.clicks);
        assert_eq!(changed.steering, first.steering);
        assert_eq!(changed.trails, first.trails);
        assert!(resettled(&changed).dropped.is_empty());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let path = geometry::trajectory_path(&changed);
        assert_no_arc_tighter(&path.segments, min);
        let end = end_pose(path.start, &path.segments);
        assert!((end.x - 16.0).hypot(end.y + 2.5) < 1e-9, "{end:?}");
        // El bus nuevo también entra a la bahía.
        let deepest = steerline_engine::path::sample(&path, 0.05)
            .iter()
            .map(|p| p.y)
            .fold(f64::MAX, f64::min);
        assert!(deepest <= -2.4, "{deepest}");
        // El registro guardado da lo mismo.
        let stored = store::load(&doc, &first.id).unwrap();
        assert_eq!(stored, changed);
        assert_eq!(geometry::trajectory_path(&stored).segments, path.segments);
    }

    /// Un clic a un lado y detrás del final del arrastre no descarta el
    /// arrastre sin decirlo: el vehículo persigue el rastro y el clic sale del
    /// último paso desde el que se alcanza; la vista previa es igual al clic y
    /// el registro se resuelve igual.
    #[test]
    fn a_click_beside_and_behind_the_drag_keeps_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        drag(&mut d, (10.0, 0.0), (30.0, 0.0));
        let trail = d.trail().to_vec();
        let click = Click { x: 15.0, y: 30.0 };
        // Ni el último punto del rastro ni ninguno anterior lo tienen adelante.
        let pursuit = d.pursuit.as_ref().unwrap();
        assert_eq!(pursuit.rewound(click), None);
        let plan = d.plan(click).unwrap();
        assert_eq!(plan.kept, trail.len());
        assert!(plan.dropped >= 1.0, "{}", plan.dropped);
        let before = d.clone();
        let preview = d.preview(click);
        d.on_point(pt(click.x, click.y));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert_eq!(d.steering, [Steering::Track { radius: None }]);
        assert_eq!(d.trails, [trail]);
        assert!(d.note.is_none(), "{}", d.prompt());
        // El vehículo recorrió parte del arrastre antes de ir al clic.
        let along = segment_ends(d.start.unwrap(), &d.segments);
        assert!(
            along.iter().any(|p| p.x > 10.0 && p.y.abs() < 0.1),
            "{along:?}"
        );
        let end = d.at().unwrap();
        assert!((end.x - click.x).hypot(end.y - click.y) < 1e-9, "{end:?}");
        assert_no_arc_tighter(&d.segments, d.min_radius());
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(geometry::trajectory_path(&t).segments, d.segments);
    }

    /// Un clic que vuelve sobre el arrastre lo acorta como el cursor.
    #[test]
    fn a_click_back_over_the_drag_shortens_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = dragging(&mut doc, &out, e12());
        // Recto y después a la izquierda: un arrastre, no un clic en recto.
        drag(&mut d, (0.0, 0.0), (12.0, 0.0));
        drag(&mut d, (12.0, 0.0), (30.0, 3.0));
        d.on_point(pt(18.0, 1.0));
        assert_eq!(d.user_clicks(), 1, "{}", d.prompt());
        assert_eq!(d.steering, vec![Steering::Track { radius: None }]);
        assert!(d.trails[0].iter().all(|c| c.x < 18.0), "{:?}", d.trails[0]);
        assert!(d.note.is_none(), "{}", d.prompt());
        let end = d.at().unwrap();
        assert!((end.x - 18.0).hypot(end.y - 1.0) < 1e-9, "{end:?}");
    }

    /// El registro de un clic arrastrado guarda su rastro y se lee igual.
    #[test]
    fn a_dragged_click_round_trips_through_the_record_with_its_trail() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let t = clicked_then_dragged(&mut doc, &out);
        let stored = store::load(&doc, &t.id).unwrap();
        assert_eq!(stored, t);
        assert_eq!(stored.trails[1], t.trails[1]);
        let back = store::decode(&store::encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(
            geometry::trajectory_path(&back).segments,
            geometry::trajectory_path(&t).segments
        );
    }

    /// Un vehículo articulado, para que las unidades queden giradas.
    fn articulated() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.units.len() > 1)
            .expect("un articulado de la biblioteca")
    }

    /// Una trayectoria dibujada del articulado, que termina en una curva: sus
    /// unidades quedan giradas.
    fn drawn_turning(doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let mut d = Drive::start(
            doc,
            articulated(),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        for p in [pt(0.0, 0.0), pt(10.0, 0.0), pt(40.0, 25.0)] {
            assert!(matches!(d.on_point(p), CommandStep::NeedPoint));
        }
        enter_and_finish(&mut d, doc, out)
    }

    fn picking(doc: &mut FakeDoc, out: &Outbox, how: Resume, t: &Trajectory) -> Drive {
        let mut c = Drive::resume_as(doc, how, FreeSteer::default(), out.open(0)).unwrap();
        assert!(c.needs_object_pick());
        assert!(matches!(
            c.on_object_pick(Handle::new(t.entities[1]), pt(0.0, 0.0)),
            CommandStep::NeedPoint
        ));
        assert_eq!(c.stage, Stage::Next);
        c
    }

    #[test]
    fn continue_as_new_starts_at_the_end_pose_with_the_units_as_left() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let geometry = geometry::Geometry::of(&first);
        let last = geometry.frames.last().unwrap().clone();
        let end = end_pose(
            first.start,
            &geometry::solve_path(&first.vehicle, first.start, &first.steps()).segments,
        );

        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        assert!(c.note.is_none(), "{}", c.prompt());
        c.on_point(pt(70.0, 40.0));
        let new = enter_and_finish(&mut c, &mut doc, &out);

        assert_ne!(new.id, first.id);
        assert_eq!(new.vehicle, first.vehicle);
        assert_eq!(new.clicks.len(), 1);
        assert!((new.start.x - end.x).hypot(new.start.y - end.y) < 1e-9);
        assert!((new.start.heading - end.heading).abs() < 1e-9);
        // Las unidades parten como las dejó la original, no alineadas.
        assert_eq!(new.initial_units.len(), first.vehicle.units.len());
        let turned = last.articulation.iter().any(|a| a.abs() > 1e-3);
        assert!(turned, "la original debía terminar con articulación");
        let again = geometry::Geometry::of(&new);
        for (p, q) in last.units.iter().zip(&again.frames[0].units) {
            assert!((p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-9);
            assert!((p.heading - q.heading).abs() < 1e-9);
        }
        assert_eq!(
            again.frames[0].articulation, last.articulation,
            "la articulación es continua"
        );
        // Se guardó con las posturas y se vuelve a leer igual.
        assert_eq!(store::load(&doc, &new.id).unwrap(), new);
    }

    #[test]
    fn continue_as_new_leaves_the_original_untouched_and_is_one_undo_group() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let before = store::load(&doc, &first.id).unwrap();
        let entities_before = doc.doc.entities().count();
        let groups_before = doc.undo_groups.len();

        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        c.on_point(pt(70.0, 40.0));
        let new = enter_and_finish(&mut c, &mut doc, &out);

        assert_eq!(store::load(&doc, &first.id).unwrap(), before);
        for h in &first.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_some(), "{h:x}");
        }
        assert_eq!(doc.record_count(), 2);
        // Un solo grupo de deshacer, que solo escribe la trayectoria nueva.
        assert_eq!(doc.undo_groups.len(), groups_before + 1);
        assert_eq!(doc.open_groups, 0);
        assert_eq!(
            doc.doc.entities().count(),
            entities_before + new.entities.len()
        );
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn continue_as_new_without_points_draws_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        assert_eq!(doc.record_count(), 1);
    }

    #[test]
    fn the_new_trajectory_continues_with_its_own_units() {
        // Continuar la nueva la sigue (y conserva su postura inicial); y
        // continuarla como nueva parte de su final, no de la original.
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        c.on_point(pt(70.0, 40.0));
        let second = enter_and_finish(&mut c, &mut doc, &out);

        let mut more = picking(&mut doc, &out, Resume::Extend, &second);
        more.on_point(pt(100.0, 40.0));
        let longer = enter_and_finish(&mut more, &mut doc, &out);
        assert_eq!(longer.id, second.id);
        assert_eq!(longer.initial_units, second.initial_units);

        let mut third = picking(&mut doc, &out, Resume::Branch, &longer);
        third.on_point(pt(130.0, 40.0));
        let tail = enter_and_finish(&mut third, &mut doc, &out);
        let frames = geometry::Geometry::of(&longer).frames;
        let last = frames.last().unwrap();
        for (p, q) in last
            .units
            .iter()
            .zip(&geometry::Geometry::of(&tail).frames[0].units)
        {
            assert!((p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-9);
            assert!((p.heading - q.heading).abs() < 1e-9);
        }
    }

    #[test]
    fn a_rigid_vehicle_continued_as_new_starts_aligned_at_the_end() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = driving(&mut doc, &out);
        d.on_point(pt(30.0, 10.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        c.on_point(pt(60.0, 20.0));
        let new = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(new.initial_units.len(), 1);
        assert!(geometry::Geometry::of(&new).frames[0]
            .articulation
            .is_empty());
    }

    /// «Continuar como nueva» con la grúa horquilla, de dirección solo
    /// trasera: la original termina con las ruedas a tope a la derecha, y la
    /// nueva, que no sabe con qué ángulo parten, gira a tope a la izquierda
    /// en su primer clic. Su primer giro en el lugar barre, del lado seguro,
    /// todo el recorrido del volante, de tope a tope.
    #[test]
    fn a_rear_only_machine_continued_as_new_turns_in_place_from_lock_to_lock() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let fork = library("ficha-horquilla-linde-h25d");
        let (r, lock) = (fork.min_front_axle_radius(), fork.front_steer_limit());
        let turn = |at: Pose, sweep: f64| end_pose(at, &[Segment::Arc { radius: r, sweep }]);
        let right = turn(
            Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            -1.0,
        );
        let mut d = libre(&mut doc, &out, fork);
        clicked(&mut d, &[(right.x, right.y)], false);
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let last = geometry::Geometry::of(&first).frames.last().unwrap().steer;
        assert!((last.abs() - lock).abs() < 1e-6, "{last} / {lock}");
        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        let left = turn(right, 1.0);
        c.on_cursor_move(pt(left.x, left.y));
        c.on_point(pt(left.x, left.y));
        let new = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(new.initial_units.len(), 1);
        let (from, to) = geometry::Geometry::of(&new).frames[0]
            .pivot
            .expect("gira al partir");
        assert!(
            from.min(to) <= -lock + 1e-9 && from.max(to) >= lock - 1e-9,
            "{from} → {to}"
        );
    }

    #[test]
    fn copy_duplicates_the_trajectory_with_a_new_id_and_the_same_geometry() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let before = store::load(&doc, &first.id).unwrap();
        let groups_before = doc.undo_groups.len();

        let mut c = picking(&mut doc, &out, Resume::Copy, &first);
        assert!(c.note.is_none(), "{}", c.prompt());
        // Sin puntos nuevos, Enter dibuja la copia.
        let copy = enter_and_finish(&mut c, &mut doc, &out);

        assert_ne!(copy.id, first.id);
        assert_eq!(copy.start, first.start);
        assert_eq!(copy.clicks, first.clicks);
        assert_eq!(copy.steering, first.steering);
        assert_eq!(copy.nodes, first.nodes);
        assert_eq!(copy.vehicle, first.vehicle);
        assert_eq!(copy.initial_units, first.initial_units);
        assert_ne!(copy.entities, first.entities);
        let (g, h) = (
            geometry::Geometry::of(&first),
            geometry::Geometry::of(&copy),
        );
        assert_eq!(g.polylines, h.polylines);
        assert_eq!(g.frames, h.frames);
        // La original no cambia; un grupo de deshacer.
        assert_eq!(store::load(&doc, &first.id).unwrap(), before);
        assert_eq!(doc.record_count(), 2);
        assert_eq!(doc.undo_groups.len(), groups_before + 1);
        assert_eq!(doc.open_groups, 0);
    }

    #[test]
    fn copy_and_continue_adds_the_new_points_to_the_copy_only() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let groups_before = doc.undo_groups.len();

        let mut c = picking(&mut doc, &out, Resume::Copy, &first);
        c.on_point(pt(70.0, 40.0));
        let copy = enter_and_finish(&mut c, &mut doc, &out);

        assert_ne!(copy.id, first.id);
        assert_eq!(copy.clicks.len(), first.clicks.len() + 1);
        assert_eq!(copy.clicks[..first.clicks.len()], first.clicks[..]);
        assert_eq!(store::load(&doc, &first.id).unwrap().clicks, first.clicks);
        for h in &first.entities {
            assert!(doc.doc.get_entity(Handle::new(*h)).is_some(), "{h:x}");
        }
        assert_eq!(doc.undo_groups.len(), groups_before + 1);
        assert_eq!(doc.open_groups, 0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    /// Continuar lleva la revisión de choques, que se rehace con el recorrido nuevo;
    /// Copiar y Continuar como nueva no: las marcas de una copia quedarían encima de las
    /// de la original.
    #[test]
    fn continuing_keeps_the_clearance_check_and_a_new_path_does_not_take_it() {
        use crate::clearance::tests::{marks, side, wall, walls};
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        wall(&mut doc, "MURO", (0.0, side() + 0.1), (90.0, side() + 0.1));
        let mut d = driving(&mut doc, &out);
        assert_eq!(d.vehicle.id, crate::clearance::tests::BUS);
        d.on_point(pt(20.0, 0.0));
        let first = enter_and_finish(&mut d, &mut doc, &out);
        let clearance = Some(walls());
        let checked = edit::redraw(&mut doc, &Trajectory { clearance, ..first }).unwrap();
        let near = |doc: &FakeDoc, t: &Trajectory| marks(&doc.doc, t).long(30);
        let before = near(&doc, &checked);
        assert!(before > 20.0, "{before}");
        let mut c = picking(&mut doc, &out, Resume::Extend, &checked);
        c.on_point(pt(35.0, 0.0));
        let longer = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(longer.clearance, Some(walls()));
        let after = near(&doc, &longer);
        assert!((after - before - 15.0).abs() < 0.05, "{before} y {after}");
        for how in [Resume::Copy, Resume::Branch] {
            let mut c = picking(&mut doc, &out, how, &longer);
            c.on_point(pt(60.0, 0.0));
            let new = enter_and_finish(&mut c, &mut doc, &out);
            assert_eq!((new.clearance.is_none(), near(&doc, &new)), (true, 0.0));
        }
        let kept = store::load(&doc, &longer.id).unwrap();
        assert!((near(&doc, &kept) - after).abs() < 1e-9);
    }

    #[test]
    fn copy_does_not_copy_the_stamp_or_the_simulation() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let stamped = edit::apply(
            &mut doc,
            Change::Stamp {
                before: first,
                at: Click { x: 10.0, y: -20.0 },
            },
        )
        .unwrap()
        .unwrap();
        assert!(stamped.stamp.is_some());
        let mut c = picking(&mut doc, &out, Resume::Copy, &stamped);
        let copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(copy.stamp, None);
        assert_eq!(copy.simulation, None);
    }

    #[test]
    fn copy_and_continue_as_new_do_not_take_the_speed_profile() {
        // The new trajectory's graph would sit on top of the original's, as
        // the stamp would; plain Continuar keeps it (see above).
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let profile = crate::profile::Profile {
            settings: steerline_engine::speed::SpeedSettings::default(),
            marks_every: 10.0,
            at: Click { x: 0.0, y: -30.0 },
        };
        let profiled = edit::apply(
            &mut doc,
            Change::Profile {
                before: first,
                profile,
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(profiled.profile, Some(profile));
        let speed_titles = |doc: &FakeDoc| {
            doc.doc
                .entities()
                .filter(|e| match e {
                    EntityType::Text(t) => {
                        t.common.layer == crate::draw::LAYER_SPEED
                            && t.value.starts_with("Perfil de velocidad – ")
                    }
                    _ => false,
                })
                .count()
        };
        for how in [Resume::Copy, Resume::Branch] {
            let mut c = picking(&mut doc, &out, how, &profiled);
            c.on_point(pt(70.0, 40.0));
            let new = enter_and_finish(&mut c, &mut doc, &out);
            assert_ne!(new.id, profiled.id, "{how:?}");
            assert_eq!(new.profile, None, "{how:?}");
            assert_eq!(store::load(&doc, &new.id).unwrap().profile, None);
            assert_eq!(
                store::load(&doc, &profiled.id).unwrap().profile,
                Some(profile)
            );
            assert_eq!(speed_titles(&doc), 1, "{how:?}");
        }
    }

    #[test]
    fn escape_while_copying_leaves_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let groups = doc.undo_groups.len();
        let c = picking(&mut doc, &out, Resume::Copy, &first);
        drop(c);
        assert!(out.is_empty());
        assert_eq!(doc.record_count(), 1);
        assert_eq!(doc.undo_groups.len(), groups);
    }

    #[test]
    fn changing_the_vehicle_drops_the_initial_units() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let first = drawn_turning(&mut doc, &out);
        let mut c = picking(&mut doc, &out, Resume::Branch, &first);
        c.on_point(pt(70.0, 40.0));
        let new = enter_and_finish(&mut c, &mut doc, &out);
        assert!(!new.initial_units.is_empty());

        let mut change = edit::ChangeVehicle::start(&mut doc, bus(), out.open(0)).unwrap();
        let step = change.on_object_pick(Handle::new(new.entities[1]), pt(0.0, 0.0));
        let CommandStep::Dispatch(line) = step else {
            panic!("debía dejar el cambio en el buzón: {step:?}");
        };
        let Some(Ok(commands::Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let change = out.claim(generation, 0).unwrap();
        let redone = edit::apply(&mut doc, change).unwrap().unwrap();
        assert!(redone.initial_units.is_empty());
        assert_eq!(redone.vehicle, bus());
    }

    /// La trayectoria del articulado de `drawn_turning` con dos clics en arco,
    /// a (30; 0) y a (55; 20), desde alineado, desenganchada en el nodo `k` y
    /// dibujada de nuevo.
    fn uncoupled_two_clicks(doc: &mut FakeDoc, out: &Outbox, k: usize) -> Trajectory {
        let mut t = drawn_turning(doc, out);
        t.set_steps(vec![
            (Click { x: 30.0, y: 0.0 }, Steering::Arc),
            (Click { x: 55.0, y: 20.0 }, Steering::Arc),
        ]);
        t.initial_units.clear();
        t.uncoupled_at = Some(k);
        crate::edit::redraw(doc, &t).unwrap()
    }

    /// Continuar una trayectoria desenganchada: la vista previa lleva el
    /// tractor solo después del punto, como lo dibujará el clic. Con el punto
    /// en el primer clic y en el último.
    #[test]
    fn the_preview_after_the_uncoupling_point_draws_the_tractor_alone() {
        for k in [1, 2] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let t = uncoupled_two_clicks(&mut doc, &out, k);
            let mut d = picking(&mut doc, &out, Resume::Extend, &t);
            let before = d.clone();
            let cursor = pt(62.0, 50.0);
            let preview = d.on_cursor_move(cursor);
            d.on_point(cursor);
            assert_eq!(d.clicks.len(), 3, "{k}: {}", d.prompt());
            let ends = before.click_ends.clone();
            let cut = before.cut(&ends);
            assert_eq!(cut, Some(ends[k - 1]), "{k}");
            let wires = |cut| {
                geometry::bounded_wires_from(
                    &d.vehicle,
                    d.frame_every,
                    d.scale,
                    &Path {
                        start: d.start.unwrap(),
                        segments: d.segments.clone(),
                    },
                    before.travel + PREVIEW_REACH,
                    &ends,
                    before.initial_poses().as_deref(),
                    cut,
                )
            };
            assert_eq!(format!("{preview:?}"), format!("{:?}", wires(cut)), "{k}");
            assert_ne!(format!("{preview:?}"), format!("{:?}", wires(None)), "{k}");
        }
    }

    /// Desenganchada en su comienzo (el nodo 0), Continuar lleva en la vista
    /// previa el tractor solo desde el comienzo y conserva el punto, y Copiar
    /// también lo conserva.
    #[test]
    fn continuing_and_copying_a_path_uncoupled_at_its_start_keep_the_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let t = uncoupled_two_clicks(&mut doc, &out, 0);
        let mut d = picking(&mut doc, &out, Resume::Extend, &t);
        assert_eq!(d.cut_click, Some(0));
        assert_eq!(d.cut(&d.click_ends), Some(0.0));
        let before = d.clone();
        let cursor = pt(62.0, 50.0);
        let preview = d.on_cursor_move(cursor);
        d.on_point(cursor);
        assert_eq!(d.clicks.len(), 3, "{}", d.prompt());
        let wires = |cut| {
            geometry::bounded_wires_from(
                &d.vehicle,
                d.frame_every,
                d.scale,
                &Path {
                    start: d.start.unwrap(),
                    segments: d.segments.clone(),
                },
                before.travel + PREVIEW_REACH,
                &before.click_ends,
                before.initial_poses().as_deref(),
                cut,
            )
        };
        assert_eq!(format!("{preview:?}"), format!("{:?}", wires(Some(0.0))));
        assert_ne!(format!("{preview:?}"), format!("{:?}", wires(None)));
        let longer = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(
            (&longer.id, longer.uncoupled_at, &longer.vehicle),
            (&t.id, Some(0), &t.vehicle)
        );
        let mut c = picking(&mut doc, &out, Resume::Copy, &longer);
        assert_eq!(c.cut_click, Some(0));
        let copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_ne!(copy.id, longer.id);
        assert_eq!(copy.uncoupled_at, Some(0));
    }

    /// Continuar como nueva desde una trayectoria cuyo clic del punto no se
    /// conduce (aquí, detrás del vehículo): no hay corte, así que parte con el
    /// vehículo entero, como lo deja el final.
    #[test]
    fn branching_from_a_path_whose_point_is_not_driven_keeps_the_whole_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut t = drawn_turning(&mut doc, &out);
        t.set_steps(vec![
            (Click { x: 30.0, y: 0.0 }, Steering::Arc),
            (Click { x: 10.0, y: 0.0 }, Steering::Arc),
            (Click { x: 55.0, y: 20.0 }, Steering::Arc),
        ]);
        t.initial_units.clear();
        t.uncoupled_at = Some(2);
        let t = crate::edit::redraw(&mut doc, &t).unwrap();
        assert_eq!(t.uncoupled_at, Some(2));
        assert!(t.vehicle.units.len() >= 2);
        assert_eq!(geometry::cut_at(&t), None);
        let mut b = picking(&mut doc, &out, Resume::Branch, &t);
        assert_eq!(b.vehicle, t.vehicle);
        b.on_point(pt(62.0, 50.0));
        let new = enter_and_finish(&mut b, &mut doc, &out);
        assert_eq!(new.vehicle, t.vehicle);
        assert_eq!(new.uncoupled_at, None);
        assert_eq!(new.initial_units, geometry::end_units(&t));
        assert_eq!(new.initial_units.len(), t.vehicle.units.len());
    }

    /// Una trayectoria con un clic que ya no se alcanza se continúa desde donde
    /// termina, y ese clic sigue en su lugar, marcado: no se pierde al continuarla
    /// ni al copiarla.
    #[test]
    fn continuing_or_copying_a_path_keeps_the_click_it_misses() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut t = drawn_turning(&mut doc, &out);
        t.set_steps(vec![
            (Click { x: 30.0, y: 0.0 }, Steering::Arc),
            (Click { x: 10.0, y: 0.0 }, Steering::Arc),
            (Click { x: 55.0, y: 20.0 }, Steering::Arc),
        ]);
        t.initial_units.clear();
        t.uncoupled_at = Some(3);
        let t = crate::edit::redraw(&mut doc, &t).unwrap();
        let mut d = picking(&mut doc, &out, Resume::Extend, &t);
        let end = d.at().unwrap();
        assert!((end.x - 55.0).hypot(end.y - 20.0) < 1e-6, "{end:?}");
        assert_eq!(
            d.click_ends.len(),
            2,
            "el que no se alcanza no lleva silueta"
        );
        assert_eq!(d.cut(&d.click_ends), d.click_ends.last().copied());
        d.on_point(pt(62.0, 50.0));
        let longer = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(longer.clicks[..3], t.clicks);
        assert_eq!((longer.clicks.len(), longer.uncoupled_at), (4, Some(3)));
        let missed = |t: &Trajectory| {
            let geometry = crate::geometry::Geometry::of(t);
            geometry.misses.iter().map(|m| m.click).collect::<Vec<_>>()
        };
        assert_eq!(missed(&longer), [Click { x: 10.0, y: 0.0 }]);
        let mut c = picking(&mut doc, &out, Resume::Copy, &longer);
        let copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!((&copy.clicks, missed(&copy).len()), (&longer.clicks, 1));
    }

    /// Continuar conserva el punto y el vehículo completo; Copiar conserva el
    /// punto; Continuar como nueva parte con el tractor solo, sin punto.
    #[test]
    fn continuing_an_uncoupled_path_keeps_its_point_and_the_full_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let t = uncoupled_two_clicks(&mut doc, &out, 1);
        let mut d = picking(&mut doc, &out, Resume::Extend, &t);
        d.on_point(pt(62.0, 50.0));
        let longer = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(
            (&longer.id, longer.uncoupled_at, &longer.vehicle),
            (&t.id, Some(1), &t.vehicle)
        );
        let mut c = picking(&mut doc, &out, Resume::Copy, &longer);
        let copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_ne!(copy.id, longer.id);
        assert_eq!(copy.uncoupled_at, Some(1));
        let mut b = picking(&mut doc, &out, Resume::Branch, &longer);
        b.on_point(pt(66.0, 70.0));
        let new = enter_and_finish(&mut b, &mut doc, &out);
        assert!(
            new.vehicle.id.ends_with("-sin-remolque"),
            "{}",
            new.vehicle.id
        );
        assert_eq!(new.uncoupled_at, None);
        assert_eq!(new.initial_units, geometry::end_units(&longer));
        assert_eq!(new.initial_units.len(), 1);
    }

    /// Desenganchada en su último clic, lo que se agrega al continuarla lo
    /// conduce el tractor solo, y el remolque queda estacionado una vez.
    #[test]
    fn continuing_a_path_uncoupled_at_its_last_click_drives_the_tractor_alone() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let t = uncoupled_two_clicks(&mut doc, &out, 2);
        let mut d = picking(&mut doc, &out, Resume::Extend, &t);
        d.on_point(pt(62.0, 50.0));
        let longer = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(longer.uncoupled_at, Some(2));
        let cut = geometry::cut_at(&longer).unwrap();
        let g = geometry::Geometry::of(&longer);
        let parked: Vec<_> = g.plans.iter().filter(|p| p.parked).collect();
        assert_eq!(parked.len(), 1);
        assert!(
            (parked[0].s - cut).abs() < 1e-6 && parked[0].units.len() == longer.vehicle.units.len()
        );
        assert_eq!(g.plans.last().unwrap().units.len(), 1);
        assert_eq!(geometry::end_units(&longer).len(), 1);
        assert!(g.frames.last().unwrap().s > cut + 1.0);
    }

    // El desvío de un cono en Libre: por clics y por arrastre.

    fn library(id: &str) -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == id)
            .unwrap()
    }

    /// Conducción Libre de `vehicle` en metros desde el origen hacia +X, con
    /// el clic de dirección en (10; 0) y el primer movimiento del cursor ahí,
    /// como en OCS.
    fn libre(doc: &mut FakeDoc, out: &Outbox, vehicle: Vehicle) -> Drive {
        let mut d = Drive::start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        d.on_cursor_move(pt(10.0, 0.0));
        d
    }

    /// Un clic en cada punto de `points`, con el cursor que va en recto
    /// desde donde estaba, de a 5 cm, si `hand`; si no, salta al punto.
    fn clicked(d: &mut Drive, points: &[(f64, f64)], hand: bool) {
        let mut from = (10.0, 0.0);
        for &to in points {
            if hand {
                drag(d, from, to);
            } else {
                d.on_cursor_move(pt(to.0, to.1));
            }
            d.on_point(pt(to.0, to.1));
            from = to;
        }
    }

    /// Las posturas del eje delantero de `d` cada 5 cm.
    fn axle(d: &Drive) -> Vec<Pose> {
        steerline_engine::path::sample(
            &Path {
                start: d.start.unwrap(),
                segments: d.segments.clone(),
            },
            0.05,
        )
    }

    /// Dónde termina, desde el inicio de `d`, cada uno de sus clics.
    fn click_poses(d: &Drive) -> Vec<Pose> {
        let path = path_of(d);
        let mut out = Vec::new();
        let (mut s, mut k) = (0.0, 0);
        let mut at = path.start;
        for seg in &path.segments {
            at = end_pose(at, std::slice::from_ref(seg));
            s += length(seg);
            if k < d.click_ends.len() && (s - d.click_ends[k]).abs() < 1e-6 {
                out.push(at);
                k += 1;
            }
        }
        out
    }

    /// El bus de 12 m a la derecha de un cono, 12 m adelante y 1,5 m a la
    /// derecha, y de vuelta en la pista 8 m más allá: con el arco tangente, el
    /// clic de vuelta quedaba dentro del círculo de giro (el arco hasta el cono
    /// dejaba el bus girado −14,3°). Ahora el bus gira el volante detenido en
    /// cada clic y alcanza los dos. Igual con el cursor llevado en recto de un
    /// punto al otro.
    #[test]
    fn libre_clicks_pass_a_cone_and_come_back_to_the_lane() {
        for hand in [false, true] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let bus = library("aashto-bus-12");
            let min = bus.min_front_axle_radius();
            let mut d = libre(&mut doc, &out, bus);
            clicked(&mut d, &[(12.0, -1.5), (20.0, 0.0)], hand);
            let ctx = format!("cursor {}", if hand { "llevado" } else { "saltando" });
            assert!(d.note.is_none(), "{ctx}: {}", d.prompt());
            assert_eq!(
                d.steering,
                vec![Steering::Waypoint { radius: None }; 2],
                "{ctx}"
            );
            assert!(d.trails.iter().all(Vec::is_empty), "{ctx}");
            let at = click_poses(&d);
            assert_eq!(at.len(), 2, "{ctx}");
            assert!(
                (at[0].x - 12.0).hypot(at[0].y + 1.5) < 1e-9,
                "{ctx}: {at:?}"
            );
            assert!((at[1].x - 20.0).hypot(at[1].y) < 1e-9, "{ctx}: {at:?}");
            let pivots = d
                .segments
                .iter()
                .filter(|s| matches!(s, Segment::Pivot { .. }))
                .count();
            assert_eq!(pivots, 2, "{ctx}: {:?}", d.segments);
            assert_no_arc_tighter(&d.segments, min);
            // Lo guardado se resuelve igual.
            let t = enter_and_finish(&mut d, &mut doc, &out);
            assert_eq!(geometry::trajectory_path(&t).segments, d.segments, "{ctx}");
            assert!(resettled(&t).dropped.is_empty(), "{ctx}");
        }
    }

    /// El cono a 20 m, de vuelta en la pista a 40 m y lejos a 100 m: en cada
    /// clic el vehículo puede detenerse y girar el volante, y desde ahí va con
    /// el volante fijo hasta el clic siguiente. Pasa por cada punto, gira el
    /// volante detenido en cada clic (un giro por clic) y entre dos clics el
    /// volante no se mueve.
    #[test]
    fn libre_clicks_steer_stopped_and_pass_through_each_point() {
        let points = [(20.0, -1.5), (40.0, 0.0), (100.0, 0.0)];
        for id in ["aashto-bus-12", "redevu-auto-579"] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let mut d = libre(&mut doc, &out, library(id));
            clicked(&mut d, &points, true);
            assert!(d.note.is_none(), "{id}: {}", d.prompt());
            let at = click_poses(&d);
            assert_eq!(at.len(), 3, "{id}");
            for (p, c) in at.iter().zip(points) {
                assert!((p.x - c.0).hypot(p.y - c.1) < 1e-9, "{id}: {p:?} / {c:?}");
            }
            let pivots = d
                .segments
                .iter()
                .filter(|s| matches!(s, Segment::Pivot { .. }))
                .count();
            assert_eq!(pivots, 3, "{id}: {:?}", d.segments);
            let frames = steerline_engine::kinematics::simulate(&d.vehicle, &path_of(&d), STEP);
            let mut from = 0.0;
            for &to in &d.click_ends {
                let held: Vec<f64> = frames
                    .iter()
                    .filter(|f| f.s > from + 1e-6 && f.s < to - 1e-6)
                    .map(|f| f.steer)
                    .collect();
                assert!(
                    held.iter().all(|s| (s - held[0]).abs() < 1e-6),
                    "{id} de {from} a {to}: {held:?}"
                );
                from = to;
            }
            let t = enter_and_finish(&mut d, &mut doc, &out);
            assert_eq!(geometry::trajectory_path(&t).segments, d.segments, "{id}");
        }
    }

    /// Las cifras del ejemplo del cono en la guía (`docs/guia.md`), con el
    /// bus de 12 m: con el cono 12 m adelante y 1,5 m a la derecha, y de
    /// vuelta en la pista 8 m más allá, gira las ruedas a −4,0° al partir y a
    /// +11,1° en el cono; con el cono a 8 m, a −7,0° y a +11,8°. Con el cono a
    /// 20 m, de vuelta en la pista a 40 m y un clic lejos a 100 m, se aparta
    /// hasta 1,14 m a la izquierda de la pista antes de llegar a los 100 m.
    #[test]
    fn libre_clicks_around_a_cone_give_the_guide_figures() {
        let driven = |points: &[(f64, f64)]| {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let mut d = libre(&mut doc, &out, library("aashto-bus-12"));
            clicked(&mut d, points, true);
            assert!(d.note.is_none(), "{points:?}: {}", d.prompt());
            d
        };
        let turns = |d: &Drive| -> Vec<String> {
            d.segments
                .iter()
                .filter_map(|s| match s {
                    Segment::Pivot { to_steer, .. } => {
                        Some(format!("{:+.1}", to_steer.to_degrees()))
                    }
                    _ => None,
                })
                .collect()
        };
        let cone_at_12 = driven(&[(12.0, -1.5), (20.0, 0.0)]);
        assert_eq!(turns(&cone_at_12), ["-4.0", "+11.1"]);
        let cone_at_8 = driven(&[(8.0, -1.5), (16.0, 0.0)]);
        assert_eq!(turns(&cone_at_8), ["-7.0", "+11.8"]);
        let far = driven(&[(20.0, -1.5), (40.0, 0.0), (100.0, 0.0)]);
        let left = axle(&far)
            .into_iter()
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        assert_eq!(format!("{:.2}", left.y), "1.14", "{left:?}");
        assert!(left.x < 100.0, "{left:?}");
    }

    /// El volante del recorrido dibujado salta solo en los clics Libre, donde
    /// el vehículo gira detenido: la postura del clic llega con el volante de
    /// antes, la siguiente sigue con el de después, y el giro queda en la
    /// postura del clic (`Frame::pivot`).
    #[test]
    fn the_drawn_steer_jumps_only_at_libre_clicks() {
        let bus = library("aashto-bus-12");
        for points in [
            vec![(12.0, -1.5), (20.0, 0.0)],
            vec![(20.0, -1.5), (40.0, 0.0), (100.0, 0.0)],
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let mut d = libre(&mut doc, &out, bus.clone());
            clicked(&mut d, &points, true);
            let t = enter_and_finish(&mut d, &mut doc, &out);
            let path = geometry::trajectory_path(&t);
            let frames = steerline_engine::kinematics::simulate(&t.vehicle, &path, STEP);
            let stations: Vec<f64> = std::iter::once(0.0)
                .chain(d.click_ends[..d.click_ends.len() - 1].iter().copied())
                .collect();
            for (k, w) in frames.windows(2).enumerate() {
                let at_click = stations.iter().any(|&s| (w[0].s - s).abs() < 1e-9);
                if at_click {
                    let (from, to) = w[0].pivot.expect("giro detenido en el clic");
                    if k > 0 {
                        assert!((w[0].steer - from).abs() < 1e-6, "{points:?} {k}");
                    }
                    assert!((w[1].steer - to).abs() < 1e-6, "{points:?} {k}");
                } else {
                    assert!(w[0].pivot.is_none(), "{points:?} {k}");
                    let turned = (w[1].steer - w[0].steer).abs();
                    assert!(turned < 1e-6, "{points:?} {}: {turned}", w[0].s);
                }
            }
        }
    }

    /// Un solo clic Libre y Enter: el giro detenido y el arco de volante fijo
    /// hasta el punto, y lo guardado se resuelve igual.
    #[test]
    fn one_libre_click_and_enter_is_the_stopped_steer() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = libre(&mut doc, &out, library("aashto-bus-12"));
        clicked(&mut d, &[(20.0, -1.5)], true);
        let want = steerline_engine::path::stop_and_steer(
            &d.vehicle,
            d.start.unwrap(),
            0.0,
            Click { x: 20.0, y: -1.5 },
            None,
        );
        assert!(matches!(d.segments[0], Segment::Pivot { .. }));
        assert_eq!(Solved::Segments(d.segments.clone()), want);
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(geometry::trajectory_path(&t).segments, d.segments);
    }

    /// Un clic 8 m adelante y 6 m a la izquierda queda dentro del círculo de
    /// giro del arco tangente del bus de 12 m (pide 8,33 m de radio, menos
    /// que 11,53 m), pero detenido el bus gira las ruedas a 22,4° y llega:
    /// se acepta, y la vista previa no lo marca en rojo.
    #[test]
    fn a_click_the_tangent_arc_refused_is_now_accepted() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = libre(&mut doc, &out, library("aashto-bus-12"));
        let tangent = steerline_engine::path::solve_tangent(
            d.start.unwrap(),
            Click { x: 8.0, y: 6.0 },
            d.min_radius(),
        );
        assert!(matches!(tangent, Solved::Rejected(_)), "{tangent:?}");
        let preview = d.on_cursor_move(pt(8.0, 6.0));
        assert!(!preview
            .iter()
            .any(|w| w.color() == Some(geometry::WARNING_COLOR)));
        d.on_point(pt(8.0, 6.0));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(d.clicks.len(), 1);
        let at = click_poses(&d);
        assert!((at[0].x - 8.0).hypot(at[0].y - 6.0) < 1e-9, "{at:?}");
    }

    /// La vista previa del segundo clic es lo que dibuja el clic.
    #[test]
    fn the_libre_preview_shows_the_previous_segment_re_solved() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = outbox();
        let mut d = libre(&mut doc, &out, library("aashto-bus-12"));
        clicked(&mut d, &[(12.0, -1.5)], true);
        drag(&mut d, (12.0, -1.5), (20.0, 0.0));
        let before = d.clone();
        let preview = d.on_cursor_move(pt(20.0, 0.0));
        d.on_point(pt(20.0, 0.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        assert_eq!(
            format!("{preview:?}"),
            format!("{:?}", preview_of_the_click(&before, &d))
        );
    }

    /// Un arrastre en S de ±1,5 m en 20 m: el vehículo sigue al cursor y pasa
    /// a no menos de 1,45 m (antes, con la persecución, el bus pasaba a 1,05 m
    /// y el auto a 1,44 m), curvando a la derecha, a la izquierda y a la
    /// derecha, y nada más.
    #[test]
    fn a_dragged_s_around_a_cone_keeps_its_offset_in_libre() {
        let s = |x: f64| {
            let t = ((x - 10.0) / 20.0).clamp(0.0, 1.0);
            -1.5 * (std::f64::consts::PI * t).sin().powi(2)
        };
        for id in ["redevu-auto-579", "aashto-bus-12"] {
            let mut doc = FakeDoc::with_insunits(6);
            let out = outbox();
            let mut d = libre(&mut doc, &out, library(id));
            let mut x = 10.0;
            while x < 50.0 - 1e-9 {
                x += 0.05;
                d.on_cursor_move(pt(x, s(x)));
            }
            d.on_point(pt(50.0, 0.0));
            assert!(d.note.is_none(), "{id}: {}", d.prompt());
            assert_eq!(d.steering, vec![Steering::Track { radius: None }], "{id}");
            let right = axle(&d).iter().map(|p| p.y).fold(f64::MAX, f64::min);
            assert!(right <= -1.45, "{id}: {right:.3}");
            let path = Path {
                start: d.start.unwrap(),
                segments: d.segments.clone(),
            };
            assert!(curvature_sign_changes(&path) <= 2, "{id}");
            assert_no_arc_tighter(&d.segments, d.min_radius());
            let t = enter_and_finish(&mut d, &mut doc, &out);
            assert_eq!(geometry::trajectory_path(&t).segments, d.segments, "{id}");
        }
    }

    /// Ningún clic que el arco tangente alcanza desde donde quedó el vehículo
    /// se rechaza: tras un clic a un lado, otro en cualquier punto de una
    /// grilla adelante.
    #[test]
    fn libre_never_refuses_a_click_the_tangent_arc_accepts() {
        let bus = library("aashto-bus-12");
        let min = bus.min_front_axle_radius();
        let mut checked = 0;
        for first in [(12.0, -1.5), (8.0, 2.0), (20.0, -4.0)] {
            for ahead in [3.0, 6.0, 9.0, 14.0, 25.0] {
                for side in [-5.0, -2.0, -0.5, 0.0, 1.0, 3.0, 6.0] {
                    let mut doc = FakeDoc::with_insunits(6);
                    let out = outbox();
                    let mut d = libre(&mut doc, &out, bus.clone());
                    clicked(&mut d, &[first], false);
                    let at = d.at().unwrap();
                    let next = Click {
                        x: first.0 + ahead,
                        y: first.1 + side,
                    };
                    let today = steerline_engine::path::solve_tangent(at, next, min);
                    d.on_cursor_move(pt(next.x, next.y));
                    d.on_point(pt(next.x, next.y));
                    if matches!(today, Solved::Segments(_)) {
                        checked += 1;
                        assert_eq!(d.clicks.len(), 2, "{first:?} → {next:?}: {}", d.prompt());
                    }
                }
            }
        }
        assert!(checked > 30, "{checked}");
    }
}

/// Marcha atrás (botón Atrás): pruebas aparte de las de marcha adelante.
#[cfg(test)]
mod reverse_tests {
    use super::*;
    use crate::doc::fake::FakeDoc;
    use crate::draw::LAYER_VEHICLE;
    use crate::geometry::{solve_path_clicks, Geometry};
    use crate::mailbox::Mailbox;
    use crate::{commands, edit};
    use codec::EntityType;
    use steerline_engine::path::cusps;
    use steerline_engine::path::rear_guide_with_ratio;
    use steerline_engine::path::reverse_steer;

    type Outbox = Mailbox<Change>;

    fn pt(x: f64, y: f64) -> [f64; 3] {
        [x, y, 0.0]
    }

    fn vehicle(id: &str) -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == id)
            .unwrap()
    }

    /// Conducción de `vehicle` en metros, guardada en `live`, en el modo
    /// `mode`, con inicio en el origen hacia +X.
    fn driving(
        doc: &mut FakeDoc,
        out: &Outbox,
        live: &Live,
        vehicle: Vehicle,
        mode: Mode,
    ) -> Drive {
        let d = Drive::start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        )
        .parked_in(live.clone());
        let mut d = resumed(d, live, out, Some(mode));
        assert_eq!(d.scale, 1.0);
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        d
    }

    /// `d` retomada como al pulsar un botón de modo (`Some`) o el cuadro Volante.
    fn resumed(d: Drive, live: &Live, out: &Outbox, mode: Option<Mode>) -> Drive {
        drop(d);
        let parked = lock(live).take().expect("la conducción quedó guardada");
        assert!(parked.resumable_in(0));
        parked.switched(mode, FreeSteer::default(), out.open(0))
    }

    /// `d` retomada como al pulsar Atrás (`Steerline::toggle_reverse`).
    fn atras(d: Drive, live: &Live, out: &Outbox) -> Drive {
        resumed(d, live, out, None).toggled_reverse()
    }

    fn enter_and_finish(d: &mut Drive, doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let change = match d.on_enter() {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(commands::Command::Finish(generation))) => {
                    out.claim(generation, 0).expect("quedó en el buzón")
                }
                other => panic!("«{line}»: {other:?}"),
            },
            other => panic!("{other:?}"),
        };
        edit::apply(doc, change).unwrap().expect("se dibujó")
    }

    /// El centro del eje trasero de la primera unidad al final de lo conducido.
    fn rear(d: &Drive) -> Pose {
        rear_guide_with_ratio(d.at().unwrap(), d.steer, d.vehicle.wheelbase(), 0.0)
    }

    fn steps(d: &Drive) -> Vec<Step> {
        d.clicks
            .iter()
            .copied()
            .zip(d.steering.iter().copied())
            .collect()
    }

    /// Las polilíneas del dibujo, comparables sin sus identificadores.
    fn drawing(doc: &FakeDoc) -> Vec<String> {
        let mut out: Vec<String> = doc
            .doc
            .entities()
            .map(|e| match e {
                EntityType::LwPolyline(p) => format!(
                    "{} {:?} {} {:?}",
                    p.common.layer, p.common.color, p.is_closed, p.vertices
                ),
                other => format!("{other:?}"),
            })
            .collect();
        out.sort();
        out
    }

    #[test]
    fn atras_toggles_reverse_and_the_prompt_says_marcha_atras() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(20.0, 0.0));
        assert!(!d.reverse && !d.prompt().contains("marcha atrás"));
        let d = atras(d, &live, &out);
        assert!(d.reverse);
        assert!(d.prompt().contains("en marcha atrás"), "{}", d.prompt());
        let r = d.vehicle.min_rear_axle_radius();
        let want = format!(
            "Siguiente punto del eje trasero, en marcha atrás [modo libre, radio mínimo del eje trasero {} m]",
            decimal(r)
        );
        assert!(d.prompt().contains(&want), "{} / {want}", d.prompt());
        assert!(!d.prompt().contains("  "), "{:?}", d.prompt());
        // Los botones de modo conservan el sentido.
        for mode in [Mode::Arc, Mode::Straight, Mode::Free] {
            let d = resumed(d.clone(), &live, &out, Some(mode));
            assert!(d.reverse, "{mode:?}");
            assert!(
                d.prompt().contains("en marcha atrás [modo"),
                "{}",
                d.prompt()
            );
            assert!(!d.prompt().contains("  "), "{:?}", d.prompt());
            d.park();
        }
        let arc = resumed(d, &live, &out, Some(Mode::Arc));
        let want = format!("radio del eje trasero {} m]", decimal(r));
        assert!(arc.prompt().contains(&want), "{} / {want}", arc.prompt());
        let d = resumed(arc, &live, &out, Some(Mode::Free));
        let d = atras(d, &live, &out);
        assert!(!d.reverse);
        assert!(!d.prompt().contains("marcha atrás"), "{}", d.prompt());
        // Una conducción nueva empieza hacia adelante.
        let fresh = Drive::start(
            &mut doc,
            vehicle("yutong-e12"),
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        );
        assert!(!fresh.reverse);
    }

    /// Un clic en marcha atrás lleva el centro del eje trasero al punto, sin
    /// girar más cerrado que su radio mínimo, y la marcha adelante sigue
    /// desde donde quedó el eje delantero.
    #[test]
    fn a_reverse_click_takes_the_rear_axle_to_the_point() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(20.0, 0.0));
        let mut d = atras(d, &live, &out);
        let before = rear(&d);
        assert!((before.x - (20.0 - d.vehicle.wheelbase())).abs() < 1e-6);
        // La vista previa traza el eje trasero hasta el cursor.
        let wires = d.on_cursor_move(pt(5.0, -4.0));
        let to_cursor = wires.iter().any(|w| match w {
            PreviewWire::Polyline {
                points,
                color: None,
            } => points
                .last()
                .is_some_and(|p| (p[0] - 5.0).hypot(p[1] + 4.0) < 1e-9),
            _ => false,
        });
        assert!(to_cursor, "ningún trazo llega al cursor");
        d.on_point(pt(5.0, -4.0));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(
            d.steering.last(),
            Some(&Steering::Reverse(Reverse::Follow { radius: None }))
        );
        let end = rear(&d);
        assert!((end.x - 5.0).hypot(end.y + 4.0) < 1e-9, "{end:?}");
        let r = d.vehicle.min_rear_axle_radius();
        for seg in &d.segments {
            if let Segment::Reverse { curvature, .. } = *seg {
                assert!(curvature.abs() <= 1.0 / r + 1e-12);
            }
        }
        // Un punto delante del eje trasero no se alcanza retrocediendo.
        let refused = d.clone();
        let mut refused = refused;
        refused.on_point(pt(30.0, 0.0));
        assert_eq!(refused.clicks.len(), d.clicks.len());
        assert!(
            refused.prompt().contains("Punto delante del eje trasero."),
            "{}",
            refused.prompt()
        );
        // De vuelta hacia adelante, el eje delantero sigue desde donde quedó.
        let mut d = atras(d, &live, &out);
        let at = d.at().unwrap();
        let (s, c) = at.heading.sin_cos();
        d.on_point(pt(at.x + 15.0 * c, at.y + 15.0 * s));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(
            d.steering.last(),
            Some(&Steering::Waypoint { radius: None })
        );
        let end = d.at().unwrap();
        assert!((end.x - (at.x + 15.0 * c)).hypot(end.y - (at.y + 15.0 * s)) < 1e-9);
    }

    /// Adelante, atrás a una bahía y adelante otra vez: se guarda, se vuelve a
    /// leer igual y se redibuja idéntica, con una silueta en cada cúspide.
    #[test]
    fn a_forward_reverse_forward_manoeuvre_round_trips_and_redraws_identically() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, &out);
        d.on_point(pt(4.0, -5.0));
        let mut d = atras(d, &live, &out);
        let at = d.at().unwrap();
        let (s, c) = at.heading.sin_cos();
        d.on_point(pt(at.x + 20.0 * c, at.y + 20.0 * s));
        assert_eq!(d.clicks.len(), 3, "{}", d.prompt());
        let start = d.start.unwrap();
        let (path, _) = solve_path_clicks(&d.vehicle, start, &steps(&d));
        assert_eq!(path.segments, d.segments, "lo guardado se resuelve igual");
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert!(t.has_reverse());
        assert_eq!(
            t.steering
                .iter()
                .map(Steering::is_reverse)
                .collect::<Vec<_>>(),
            [false, true, false]
        );
        let loaded = store::load(&doc, &t.id).unwrap();
        assert_eq!(loaded, t);
        // Una silueta en cada cúspide (aquí, cada una es un clic).
        let g = Geometry::of(&loaded);
        let stations = cusps(&path);
        assert_eq!(stations.len(), 2);
        for s in &stations {
            assert!(
                g.frame_s().iter().any(|f| (f - s).abs() < 1e-9),
                "{s} / {:?}",
                g.frame_s()
            );
        }
        // El recorrido dibujado: una polilínea por sentido, cada una por su
        // punto guía; el clic de marcha atrás es un vértice de la suya.
        let open: Vec<Vec<(f64, f64)>> = doc
            .doc
            .entities()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p)
                    if p.common.layer == crate::draw::LAYER_PATH && !p.is_closed =>
                {
                    Some(
                        p.vertices
                            .iter()
                            .map(|v| (v.location.x, v.location.y))
                            .collect(),
                    )
                }
                _ => None,
            })
            .collect();
        assert_eq!(open.len(), 3, "{open:?}");
        let ends_at = |line: &Vec<(f64, f64)>, x: f64, y: f64| {
            line.last().is_some_and(|p| (p.0 - x).hypot(p.1 - y) < 1e-9)
        };
        assert!(open.iter().any(|l| ends_at(l, 25.0, 0.0)), "{open:?}");
        assert!(open.iter().any(|l| ends_at(l, 4.0, -5.0)), "{open:?}");
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let first = drawing(&doc);
        let redrawn = edit::redraw(&mut doc, &loaded).unwrap();
        assert_eq!(redrawn.clicks, t.clicks);
        assert_eq!(drawing(&doc), first);
    }

    /// El Libre por arrastre también va hacia atrás: el eje trasero sigue el
    /// rastro del cursor y el clic lo fija, como un solo clic del usuario.
    #[test]
    fn a_reverse_drag_is_followed_by_the_rear_axle() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, &out);
        let from = rear(&d);
        let to = (from.x - 15.0, from.y - 3.0);
        let n = 300;
        for k in 1..=n {
            let t = f64::from(k) / f64::from(n);
            d.on_cursor_move(pt(
                from.x + (to.0 - from.x) * t,
                from.y + (to.1 - from.y) * t,
            ));
        }
        assert!(d.trail().len() > 5, "{}", d.trail().len());
        d.on_point(pt(to.0, to.1));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(d.user_clicks(), 2);
        assert_eq!(
            d.steering[1..],
            [Steering::Reverse(Reverse::Pursuit { radius: None })]
        );
        assert!(!d.trails[1].is_empty());
        let end = rear(&d);
        assert!((end.x - to.0).hypot(end.y - to.1) < 1e-9, "{end:?}");
    }

    /// Marcha atrás, el eje trasero persigue un cambio de carril arrastrado
    /// como el eje delantero hacia adelante: su rumbo se asienta en el del
    /// carril nuevo sin zigzag, nunca gira más cerrado que su límite, el clic
    /// llega exacto y la vista previa es lo que da el clic.
    #[test]
    fn a_reverse_drag_of_a_lane_shift_settles_without_zigzag() {
        let wheelbase = vehicle("yutong-e12").wheelbase();
        let length = 18.0 + 3.0 * wheelbase + 2.0 * wheelbase.max(1.0) + 2.0;
        for spacing in [0.05, 0.3] {
            let ctx = format!("cada {spacing} m");
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (Mailbox::default(), Live::default());
            let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
            d.on_point(pt(25.0, 0.0));
            let mut d = atras(d, &live, &out);
            let from = rear(&d);
            // De y a y − 3,25 entre 6 y 18 m de retroceso, una S suave.
            let lane = |u: f64| {
                let t = ((u - 6.0) / 12.0).clamp(0.0, 1.0);
                from.y - 3.25 * (3.0 * t * t - 2.0 * t * t * t)
            };
            let n = (length / spacing).round() as usize;
            for k in 1..=n {
                let u = spacing * k as f64;
                d.on_cursor_move(pt(from.x - u, lane(u)));
            }
            let click = Click {
                x: from.x - length,
                y: lane(length),
            };
            let before = d.clone();
            let plan = before.plan(click).unwrap();
            d.on_point(pt(click.x, click.y));
            assert!(d.note.is_none(), "{ctx}: {}", d.prompt());
            assert_eq!(d.user_clicks(), 2, "{ctx}");
            assert_eq!(
                d.steering[1..],
                [Steering::Reverse(Reverse::Pursuit { radius: None })]
            );
            let end = rear(&d);
            assert!(
                (end.x - click.x).hypot(end.y - click.y) < 1e-9,
                "{ctx}: {end:?}"
            );
            // Lo que muestra la vista previa (`plan`) es lo que da el clic.
            let Solved::Segments(last) = plan.last.clone() else {
                panic!("{ctx}: {:?}", plan.last)
            };
            let mut previewed = before.segments.clone();
            let chased = before.pursuit.as_ref().unwrap().segments();
            previewed.extend_from_slice(&chased[..plan.stable]);
            previewed.extend_from_slice(&plan.extra);
            previewed.extend(last);
            assert_eq!(previewed, d.segments, "{ctx}");
            // Nunca más cerrado que el radio mínimo del eje trasero.
            let limit = d.vehicle.min_rear_axle_radius();
            for segment in &d.segments {
                if let Segment::Reverse { curvature, .. } = *segment {
                    assert!(
                        curvature.abs() <= 1.0 / (limit - 1e-9),
                        "{ctx}: radio {}",
                        1.0 / curvature.abs()
                    );
                }
            }
            // El rumbo de marcha del eje trasero tras cada tramo de la
            // persecución, respecto de −X.
            let mut at = d.start.unwrap();
            let mut errors = Vec::new();
            for segment in &d.segments {
                at = end_pose(at, std::slice::from_ref(segment));
                if let Some(steer) = reverse_steer(segment) {
                    let guide = rear_guide_with_ratio(at, steer, wheelbase, 0.0);
                    let error =
                        (guide.heading - std::f64::consts::PI).rem_euclid(std::f64::consts::TAU);
                    let error = if error > std::f64::consts::PI {
                        error - std::f64::consts::TAU
                    } else {
                        error
                    };
                    errors.push((from.x - guide.x, error.to_degrees()));
                }
            }
            let (&(_, last), chased) = errors.split_last().unwrap();
            assert!(last.abs() < 1.0, "{ctx}: rumbo final {last}°");
            for &(u, error) in chased.iter().filter(|(u, _)| *u >= 18.0 + 3.0 * wheelbase) {
                assert!(error.abs() < 1.0, "{ctx}: {error}° a {u} m");
            }
            let after: Vec<f64> = chased
                .iter()
                .filter(|(u, e)| *u >= 18.0 && e.abs() > 0.1)
                .map(|&(_, e)| e)
                .collect();
            let flips = after.windows(2).filter(|w| w[0] * w[1] < 0.0).count();
            assert!(flips <= 2, "{ctx}: {flips} cambios de signo: {after:?}");
            let t = enter_and_finish(&mut d, &mut doc, &out);
            assert_eq!(
                crate::geometry::trajectory_path(&t).segments,
                d.segments,
                "{ctx}"
            );
        }
    }

    /// A cursor going back over a reverse trail (towards the front of the
    /// vehicle) rewinds it, as it does driving forward.
    #[test]
    fn a_cursor_going_back_over_a_reverse_trail_rewinds_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, &out);
        let from = rear(&d);
        let n = 200;
        let along = |d: &mut Drive, a: f64, b: f64| {
            for k in 1..=n {
                let x = a + (b - a) * f64::from(k) / f64::from(n);
                d.on_cursor_move(pt(from.x - x, from.y));
            }
        };
        along(&mut d, 0.0, 20.0);
        let long = d.trail().len();
        assert!(long > 5, "{long}");
        along(&mut d, 20.0, 10.0);
        assert!(d.trail().len() < long, "{} / {long}", d.trail().len());
        let step = d.trail_step();
        assert!(
            d.trail().iter().all(|c| c.x >= from.x - 10.0 - step),
            "{:?}",
            d.trail()
        );
        d.on_point(pt(from.x - 10.0, from.y));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert_eq!(d.user_clicks(), 2);
        let end = rear(&d);
        assert!(
            (end.x - (from.x - 10.0)).hypot(end.y - from.y) < 1e-9,
            "{end:?}"
        );
    }

    /// Marcha atrás arrastrada y después `VEHICLE`: el clic conserva su rastro
    /// y la persecución del eje trasero se rehace con el vehículo nuevo, sin
    /// girar más cerrado que su radio mínimo del eje trasero, y el eje trasero
    /// termina en el clic, sin quitar nada.
    #[test]
    fn a_reverse_drag_is_re_pursued_after_changing_the_vehicle() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, &out);
        let from = rear(&d);
        let lane = |u: f64| {
            let t = ((u - 6.0) / 12.0).clamp(0.0, 1.0);
            from.y - 3.25 * (3.0 * t * t - 2.0 * t * t * t)
        };
        for k in 1..=800 {
            let u = 0.05 * f64::from(k);
            d.on_cursor_move(pt(from.x - u, lane(u)));
        }
        let click = Click {
            x: from.x - 40.0,
            y: lane(40.0),
        };
        d.on_point(pt(click.x, click.y));
        assert!(d.note.is_none(), "{}", d.prompt());
        let first = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(
            first.steering[1],
            Steering::Reverse(Reverse::Pursuit { radius: None })
        );
        let other = vehicle("mercedes-benz-o500u");
        let mut c = edit::ChangeVehicle::start(&mut doc, other.clone(), out.open(0)).unwrap();
        let changed = posted(
            c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0)),
            &out,
            &mut doc,
        );
        assert_eq!(changed.vehicle, other);
        assert_eq!(changed.steering, first.steering);
        assert_eq!(changed.trails, first.trails);
        let settled = crate::geometry::settle_from(
            &changed.vehicle,
            changed.start,
            changed.start_steer(),
            &changed.steps(),
            &changed.trails,
        );
        assert!(settled.dropped.is_empty(), "{:?}", settled.dropped);
        let path = crate::geometry::trajectory_path(&changed);
        let limit = other.min_rear_axle_radius();
        for segment in &path.segments {
            if let Segment::Reverse { curvature, .. } = *segment {
                assert!(
                    curvature.abs() <= 1.0 / (limit - 1e-9),
                    "radio {}",
                    1.0 / curvature.abs()
                );
            }
        }
        let last = path.segments.last().unwrap();
        let end = rear_guide_with_ratio(
            end_pose(path.start, &path.segments),
            reverse_steer(last).unwrap(),
            other.wheelbase(),
            0.0,
        );
        assert!((end.x - click.x).hypot(end.y - click.y) < 1e-9, "{end:?}");
    }

    /// Adelante a (25; 0) y atrás a (4; −5), dibujada.
    fn backed_into_a_bay(doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let live = Live::default();
        let mut d = driving(doc, out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, out);
        d.on_point(pt(4.0, -5.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        enter_and_finish(&mut d, doc, out)
    }

    /// Lo que un comando dejó en el buzón con `step`, escrito.
    fn posted(step: CommandStep, out: &Outbox, doc: &mut FakeDoc) -> Trajectory {
        let change = match step {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(commands::Command::Finish(generation))) => {
                    out.claim(generation, 0).expect("quedó en el buzón")
                }
                other => panic!("«{line}»: {other:?}"),
            },
            other => panic!("{other:?}"),
        };
        edit::apply(doc, change).unwrap().expect("se dibujó")
    }

    /// CONTINUE una trayectoria que terminó en marcha atrás sigue hacia
    /// adelante, desde donde quedó el eje delantero y con las ruedas como
    /// quedaron.
    #[test]
    fn continuing_a_trajectory_that_ends_in_reverse_goes_on_forward() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let t = backed_into_a_bay(&mut doc, &out);
        let mut c = Drive::resume(&mut doc, FreeSteer::default(), out.open(0)).unwrap();
        c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.stage, Stage::Next);
        assert!(!c.reverse);
        assert!(!c.prompt().contains("marcha atrás"), "{}", c.prompt());
        let at = c.at().unwrap();
        let g = Geometry::of(&t);
        let last = g.frames.last().unwrap();
        let body = last.units[0].heading;
        assert!(
            (at.heading - c.steer - body).abs() < 1e-6,
            "la carrocería sigue igual"
        );
        let (s, k) = at.heading.sin_cos();
        let goal = (at.x + 20.0 * k, at.y + 20.0 * s);
        c.on_point(pt(goal.0, goal.1));
        assert!(c.note.is_none(), "{}", c.prompt());
        assert_eq!(c.clicks.len(), 3);
        assert_eq!(c.steering[2], Steering::Waypoint { radius: None });
        let end = c.at().unwrap();
        assert!((end.x - goal.0).hypot(end.y - goal.1) < 1e-9);
        let after = enter_and_finish(&mut c, &mut doc, &out);
        assert_eq!(after.id, t.id);
        assert_eq!(after.steering[..2], t.steering[..]);
    }

    /// A trajectory branched from one that ends in a curve starts with the
    /// wheels as they were (not straight): backing up from there, the rear
    /// axle starts where the original left it and moves continuously, while
    /// driving and once drawn.
    #[test]
    fn backing_up_from_a_branch_that_starts_in_a_curve_does_not_jump() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        d.on_point(pt(40.0, 12.0));
        assert!(d.steer.abs() > 0.1, "it ends turning: {}", d.steer);
        let first = enter_and_finish(&mut d, &mut doc, &out);

        let mut c = Drive::resume_as(&mut doc, Resume::Branch, FreeSteer::default(), out.open(0))
            .unwrap()
            .parked_in(live.clone());
        c.on_object_pick(Handle::new(first.entities[0]), pt(0.0, 0.0));
        assert_eq!(c.stage, Stage::Next);
        let units = c.initial.clone();
        assert_eq!(units.len(), 1);
        let mut c = atras(c, &live, &out);
        let r = rear(&c);
        assert!(
            (r.x - units[0][0]).hypot(r.y - units[0][1]) < 1e-6,
            "the rear axle is where the original left it: {r:?} / {units:?}"
        );
        let body = units[0][2];
        let target = (r.x - 15.0 * body.cos(), r.y - 15.0 * body.sin());
        c.on_point(pt(target.0, target.1));
        assert!(c.note.is_none(), "{}", c.prompt());
        let end = rear(&c);
        assert!((end.x - target.0).hypot(end.y - target.1) < 1e-9, "{end:?}");
        let new = enter_and_finish(&mut c, &mut doc, &out);
        assert!(new.has_reverse());
        assert_eq!(store::load(&doc, &new.id).unwrap(), new);

        let frames = Geometry::of(&new).frames;
        let lead = |k: usize| frames[k].units[0].axle;
        assert!((lead(0).0 - units[0][0]).hypot(lead(0).1 - units[0][1]) < 1e-9);
        for k in 0..frames.len() - 1 {
            let (a, b) = (lead(k), lead(k + 1));
            assert!(
                (a.0 - b.0).hypot(a.1 - b.1) <= crate::geometry::STEP + 1e-6,
                "frame {k}: {a:?} -> {b:?}"
            );
        }
    }

    /// «Continuar como nueva» from a trajectory that ends in reverse starts
    /// forward at its end, with the units as the reverse run left them; a copy
    /// keeps the reverse steps and draws the same lines.
    #[test]
    fn continue_as_new_and_copy_of_a_trajectory_that_ends_in_reverse() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let t = backed_into_a_bay(&mut doc, &out);
        assert!(t.has_reverse());
        let pick = |doc: &mut FakeDoc, how: Resume| {
            let mut c = Drive::resume_as(doc, how, FreeSteer::default(), out.open(0)).unwrap();
            c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            assert_eq!(c.stage, Stage::Next);
            assert!(!c.reverse, "{how:?} starts forward");
            c
        };

        let mut c = pick(&mut doc, Resume::Branch);
        let at = c.at().unwrap();
        let (s, k) = at.heading.sin_cos();
        c.on_point(pt(at.x + 20.0 * k, at.y + 20.0 * s));
        assert!(c.note.is_none(), "{}", c.prompt());
        let new = enter_and_finish(&mut c, &mut doc, &out);
        assert_ne!(new.id, t.id);
        assert!(!new.has_reverse());
        assert_eq!(new.initial_units.len(), t.vehicle.units.len());
        let last = Geometry::of(&t).frames.last().unwrap().clone();
        let first = Geometry::of(&new).frames[0].clone();
        for (p, q) in last.units.iter().zip(&first.units) {
            assert!((p.axle.0 - q.axle.0).hypot(p.axle.1 - q.axle.1) < 1e-9);
            assert!((p.heading - q.heading).abs() < 1e-9);
        }
        assert_eq!(store::load(&doc, &new.id).unwrap(), new);

        let mut c = pick(&mut doc, Resume::Copy);
        let copy = enter_and_finish(&mut c, &mut doc, &out);
        assert_ne!(copy.id, t.id);
        assert_eq!(copy.steering, t.steering);
        assert!(copy.has_reverse());
        let (g, h) = (Geometry::of(&t), Geometry::of(&copy));
        assert_eq!(g.polylines, h.polylines);
        assert_eq!(g.frames, h.frames);
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
    }

    /// VEHICLE rehace los pasos de marcha atrás con el vehículo nuevo: su
    /// eje trasero llega al mismo clic.
    #[test]
    fn changing_the_vehicle_resettles_the_reverse_steps() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let t = backed_into_a_bay(&mut doc, &out);
        let other = vehicle("mercedes-benz-o500u");
        assert_ne!(other.wheelbase(), t.vehicle.wheelbase());
        let mut c = edit::ChangeVehicle::start(&mut doc, other.clone(), out.open(0)).unwrap();
        let step = c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        let changed = posted(step, &out, &mut doc);
        assert_eq!(changed.vehicle, other);
        assert_eq!(changed.steering, t.steering);
        assert_eq!(changed.clicks, t.clicks);
        let g = Geometry::of(&changed);
        let rear = g.frames.last().unwrap().units[0].axle;
        assert!((rear.0 - 4.0).hypot(rear.1 + 5.0) < 1e-9, "{rear:?}");
        assert!(g.frames.last().unwrap().reverse);
    }

    /// REMOVE un paso de marcha atrás deja la trayectoria hacia adelante.
    #[test]
    fn removing_a_reverse_step_leaves_the_forward_part() {
        let mut doc = FakeDoc::with_insunits(6);
        let out = Mailbox::default();
        let t = backed_into_a_bay(&mut doc, &out);
        let mut r = edit::RemoveLast::start(&mut doc, out.open(0)).unwrap();
        let step = r.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
        let shorter = posted(step, &out, &mut doc);
        assert_eq!(shorter.clicks, t.clicks[..1].to_vec());
        assert!(!shorter.has_reverse());
        assert!(Geometry::of(&shorter).frames.iter().all(|f| !f.reverse));
    }

    /// En marcha atrás, el cursor quieto o temblando justo detrás del eje
    /// trasero no agrega tramos: el paso mínimo del rastro se mide desde el
    /// eje trasero, no desde el delantero.
    #[test]
    fn jitter_behind_the_rear_axle_adds_no_step() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), Mode::Free);
        d.on_point(pt(25.0, 0.0));
        let mut d = atras(d, &live, &out);
        let back = rear(&d);
        let (s, c) = back.heading.sin_cos();
        // A 5 cm detrás del eje trasero (en su marcha), con 3 cm de temblor.
        for k in 0..200 {
            let wobble = 0.03 * (f64::from(k) * 0.7).sin();
            let ahead = 0.05 + wobble;
            d.on_cursor_move(pt(
                back.x + ahead * c - wobble * s,
                back.y + ahead * s + wobble * c,
            ));
        }
        assert!(d.trail().is_empty(), "{:?}", d.trail());
    }

    /// La vista previa es lo que dibuja el clic, en cada modo, en marcha atrás.
    #[test]
    fn the_reverse_preview_equals_the_click_in_every_mode() {
        for mode in [Mode::Free, Mode::Arc, Mode::Straight] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (Mailbox::default(), Live::default());
            let mut d = driving(&mut doc, &out, &live, vehicle("yutong-e12"), mode);
            d.on_point(pt(30.0, 0.0));
            let mut d = atras(d, &live, &out);
            let l = d.vehicle.wheelbase();
            let before = d.clone();
            let cursor = pt(30.0 - l - 12.0, -4.0);
            let preview = d.on_cursor_move(cursor);
            d.on_point(cursor);
            assert_eq!(d.clicks.len(), 2, "{mode:?}: {}", d.prompt());
            assert!(d.steering[1].is_reverse(), "{mode:?}");
            let start = d.start.unwrap();
            let committed: f64 = before.segments.iter().map(length).sum();
            let (_, ends) = solve_path_clicks(&before.vehicle, start, &steps(&before));
            let expected = geometry::bounded_wires_with_clicks(
                &d.vehicle,
                d.frame_every,
                d.scale,
                &Path {
                    start,
                    segments: d.segments.clone(),
                },
                committed + PREVIEW_REACH,
                &ends,
            );
            assert_eq!(format!("{preview:?}"), format!("{expected:?}"), "{mode:?}");
        }
    }

    /// Un tracto con semirremolque que retrocede en recto: el semirremolque
    /// empujado se cruza cada vez más, y los avisos de siempre lo dicen, con
    /// las siluetas en rojo.
    #[test]
    fn an_articulated_vehicle_in_reverse_jackknifes_with_red_silhouettes() {
        let mut truck = vehicle("aashto-wb-12");
        truck.max_articulation = Some(60f64.to_radians());
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driving(&mut doc, &out, &live, truck, Mode::Free);
        d.on_point(pt(30.0, 0.0));
        d.on_point(pt(45.0, 1.5));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        let d = atras(d, &live, &out);
        let mut d = resumed(d, &live, &out, Some(Mode::Straight));
        let back = rear(&d);
        let (s, c) = back.heading.sin_cos();
        d.on_point(pt(back.x + 60.0 * c, back.y + 60.0 * s));
        assert_eq!(d.clicks.len(), 3, "{}", d.prompt());
        assert_eq!(d.steering[2], Steering::Reverse(Reverse::Straight));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        let g = Geometry::of(&t);
        let backing: Vec<f64> = g
            .frames
            .iter()
            .filter(|f| f.reverse)
            .map(|f| f.articulation[0].abs())
            .collect();
        let half = backing
            .iter()
            .position(|&a| a > std::f64::consts::FRAC_PI_2)
            .expect("el semirremolque se cruza");
        assert!(backing[..half].windows(2).all(|w| w[1] >= w[0] - 1e-9));
        assert!(
            backing[half] > 10.0 * backing[0],
            "{} / {}",
            backing[half],
            backing[0]
        );
        assert!(!g.sweep.over_articulation.is_empty());
        assert!(!g.sweep.folded.is_empty());
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        let red = doc
            .doc
            .entities()
            .filter(|e| {
                e.common().layer == LAYER_VEHICLE
                    && e.common().color == codec::types::Color::Index(1)
            })
            .count();
        assert!(red > 0, "ninguna silueta en rojo");
    }

    /// La motoniveladora gira a tope hacia adelante y luego retrocede en arco
    /// hacia el otro lado: el tándem parte de donde quedó, los dos bastidores
    /// se dibujan en cada postura y en cada planta, sin saltos en la cúspide,
    /// y el registro, de formato 14, se lee igual.
    #[test]
    fn the_grader_bends_its_frame_ahead_and_back_without_jumping() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let grader = vehicle("ficha-motoniveladora-cat-140");
        let mut d = driving(&mut doc, &out, &live, grader, Mode::Arc);
        d.on_point(pt(14.0, 10.0));
        assert!(d.note.is_none(), "{}", d.prompt());
        let tandem = d.vehicle.reverse_guide(d.at().unwrap(), d.steer);
        let mut d = atras(d, &live, &out);
        let (s, c) = tandem.heading.sin_cos();
        d.on_point(pt(
            tandem.x + 8.0 * c + 3.0 * s,
            tandem.y + 8.0 * s - 3.0 * c,
        ));
        assert!(d.note.is_none(), "{}", d.prompt());
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!(t.version, store::FORMAT_VERSION);
        assert!(t.has_reverse());
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
        let g = Geometry::of(&t);
        assert!(g.frames.iter().all(|f| f.halves.len() == 2));
        assert!(g.plans.iter().all(|p| p.halves.len() == 2));
        assert!(!g.sweep.body.is_empty());
        let cusp = g.frames.iter().position(|f| f.reverse).unwrap();
        // El tándem retrocede desde donde quedó.
        let at_cusp = g.frames[cusp - 1].halves[1].axle;
        assert!((at_cusp.0 - tandem.x).hypot(at_cusp.1 - tandem.y) < 1e-3);
        // Cada paso de 5 cm mueve los bastidores a lo más 7 cm (el eje
        // delantero, más lejos del centro de giro que el tándem).
        for (k, w) in g.frames.windows(2).enumerate() {
            for (a, b) in w[0].halves.iter().zip(&w[1].halves) {
                let moved = (a.axle.0 - b.axle.0).hypot(a.axle.1 - b.axle.1);
                assert!(moved < 0.07, "postura {k}: {a:?} → {b:?}");
                assert!((a.heading - b.heading).abs() < 0.03, "postura {k}");
            }
        }
    }

    /// La grúa horquilla Linde H25D, que dirige solo su eje trasero, tras
    /// girar en modo arco hasta (13, 3), con sus ruedas giradas, en marcha
    /// atrás en el modo `mode`; y su eje trasero real al final, el de la
    /// simulación, con el rumbo de su marcha atrás (el de sus ruedas).
    fn forklift_backing_with_its_wheels_turned(
        doc: &mut FakeDoc,
        out: &Outbox,
        live: &Live,
        mode: Mode,
    ) -> (Drive, Pose) {
        let forklift = vehicle("ficha-horquilla-linde-h25d");
        assert!(forklift.is_rear_only());
        let mut d = driving(doc, out, live, forklift, Mode::Arc);
        d.on_point(pt(13.0, 3.0));
        assert!(d.note.is_none(), "{}", d.prompt());
        let path = Path {
            start: d.start.unwrap(),
            segments: d.segments.clone(),
        };
        let frames = steerline_engine::kinematics::simulate(&d.vehicle, &path, 0.01);
        let last = frames.last().unwrap();
        assert!(last.steer.abs() > 0.5, "{}", last.steer);
        let rear = last.units[0];
        let axle = Pose {
            x: rear.axle.0,
            y: rear.axle.1,
            heading: rear.heading - last.steer + std::f64::consts::PI,
        };
        let d = atras(d, live, out);
        let d = resumed(d, live, out, Some(mode));
        assert!(d.reverse);
        (d, axle)
    }

    /// Si `p` está, en planta, a menos de un micrómetro de `q`.
    fn near(p: [f64; 3], q: Pose) -> bool {
        (p[0] - q.x).hypot(p[1] - q.y) < 1e-6
    }

    /// Con las ruedas traseras giradas, el punto guía de la marcha atrás de
    /// una grúa horquilla es su eje trasero real: de él sale la línea roja
    /// hacia un punto que no se alcanza.
    #[test]
    fn a_rear_steered_forklift_marks_a_point_ahead_from_its_real_rear_axle() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let (mut d, axle) =
            forklift_backing_with_its_wheels_turned(&mut doc, &out, &live, Mode::Free);
        let (s, c) = axle.heading.sin_cos();
        let ahead = pt(axle.x - 4.0 * c, axle.y - 4.0 * s);
        let red: Vec<Vec<[f64; 3]>> = d
            .on_cursor_move(ahead)
            .into_iter()
            .filter_map(|w| match w {
                PreviewWire::Polyline { points, color }
                    if color == Some(geometry::WARNING_COLOR) =>
                {
                    Some(points)
                }
                _ => None,
            })
            .collect();
        assert_eq!(red.len(), 1, "{red:?}");
        assert!(near(red[0][0], axle), "{:?} / {axle:?}", red[0][0]);
        d.on_point(ahead);
        assert!(
            d.prompt().contains("Punto delante del eje trasero."),
            "{}",
            d.prompt()
        );
    }

    /// En el modo recto, con las ruedas traseras giradas, un punto a un lado
    /// se proyecta sobre la marcha del eje trasero real de la grúa horquilla,
    /// y el clic da un recto hasta la proyección.
    #[test]
    fn a_rear_steered_forklift_backs_up_straight_along_its_real_rear_wheels() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let (mut d, axle) =
            forklift_backing_with_its_wheels_turned(&mut doc, &out, &live, Mode::Straight);
        let (s, c) = axle.heading.sin_cos();
        let before = d.segments.len();
        d.on_point(pt(axle.x + 6.0 * c - 2.0 * s, axle.y + 6.0 * s + 2.0 * c));
        assert!(d.note.is_none(), "{}", d.prompt());
        assert!(d.segments.len() > before);
        for seg in &d.segments[before..] {
            match *seg {
                Segment::Reverse { curvature, .. } => assert_eq!(curvature, 0.0, "{seg:?}"),
                _ => panic!("{seg:?}"),
            }
        }
        let end = d.vehicle.reverse_guide(d.at().unwrap(), d.steer);
        let projected = pt(axle.x + 6.0 * c, axle.y + 6.0 * s);
        assert!(near(projected, end), "{end:?}");
    }

    /// En el modo arco, con las ruedas traseras giradas, el ángulo que dice
    /// la solicitud con el cursor es el del arco que deja el clic ahí: el del
    /// eje trasero real de la grúa horquilla.
    #[test]
    fn a_rear_steered_forklift_asks_for_the_reverse_arc_it_draws() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let (mut d, axle) =
            forklift_backing_with_its_wheels_turned(&mut doc, &out, &live, Mode::Arc);
        let (s, c) = axle.heading.sin_cos();
        let aim = pt(axle.x + 3.0 * c - 4.0 * s, axle.y + 3.0 * s + 4.0 * c);
        d.on_cursor_move(aim);
        let asked = d.prompt();
        d.on_point(aim);
        assert!(d.note.is_none(), "{}", d.prompt());
        let Some(&Segment::Reverse {
            length, curvature, ..
        }) = d.segments.last()
        else {
            panic!("{:?}", d.segments.last());
        };
        let degrees = (length * curvature).abs().to_degrees().round();
        assert!(degrees > 20.0, "{degrees}°");
        assert!(
            asked.contains(&format!("arco de {degrees}°")),
            "{asked} / {degrees}°"
        );
    }
}

/// Ctrl+Z mientras se conduce (`InteractiveCommand::on_undo_step`).
#[cfg(test)]
mod undo_tests {
    use super::*;
    use crate::doc::fake::FakeDoc;
    use crate::mailbox::Mailbox;
    use crate::{commands, edit};
    use codec::EntityType;

    type Outbox = Mailbox<Change>;

    fn pt(x: f64, y: f64) -> [f64; 3] {
        [x, y, 0.0]
    }

    fn bus() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.class == "B2")
            .unwrap()
    }

    /// Una conducción nueva del bus, en metros, guardada en `live`.
    fn started(doc: &mut FakeDoc, out: &Outbox, live: &Live) -> Drive {
        started_with(doc, out, live, bus())
    }

    /// `started` con el vehículo `vehicle`.
    fn started_with(doc: &mut FakeDoc, out: &Outbox, live: &Live, vehicle: Vehicle) -> Drive {
        Drive::start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            FreeSteer::default(),
            out.open(0),
        )
        .parked_in(live.clone())
    }

    /// `started` con inicio en el origen hacia +X y un clic en cada punto de
    /// `clicks`.
    fn driven(doc: &mut FakeDoc, out: &Outbox, live: &Live, clicks: &[[f64; 3]]) -> Drive {
        driven_with(doc, out, live, bus(), clicks)
    }

    /// `driven` con el vehículo `vehicle`.
    fn driven_with(
        doc: &mut FakeDoc,
        out: &Outbox,
        live: &Live,
        vehicle: Vehicle,
        clicks: &[[f64; 3]],
    ) -> Drive {
        let mut d = started_with(doc, out, live, vehicle);
        for p in [pt(0.0, 0.0), pt(10.0, 0.0)].iter().chain(clicks) {
            d.on_point(*p);
        }
        d
    }

    /// Todo lo que un paso de la conducción puede cambiar.
    fn state(d: &Drive) -> String {
        format!(
            "{:?}",
            (
                (&d.start, &d.clicks, &d.steering, &d.nodes, &d.trails),
                (d.steer, &d.segments, &d.click_ends, d.travel),
                (d.stage, &d.last_waypoint, d.reverse, d.mode, &d.base),
            )
        )
    }

    fn enter_and_finish(d: &mut Drive, doc: &mut FakeDoc, out: &Outbox) -> Trajectory {
        let change = match d.on_enter() {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(commands::Command::Finish(generation))) => {
                    out.claim(generation, 0).expect("quedó en el buzón")
                }
                other => panic!("«{line}»: {other:?}"),
            },
            other => panic!("{other:?}"),
        };
        edit::apply(doc, change).unwrap().expect("se dibujó")
    }

    /// Las polilíneas del dibujo, comparables sin sus identificadores.
    fn drawing(doc: &FakeDoc) -> Vec<String> {
        let mut out: Vec<String> = doc
            .doc
            .entities()
            .map(|e| match e {
                EntityType::LwPolyline(p) => format!(
                    "{} {:?} {} {:?}",
                    p.common.layer, p.common.color, p.is_closed, p.vertices
                ),
                other => format!("{other:?}"),
            })
            .collect();
        out.sort();
        out
    }

    /// Ctrl+Z deja la conducción como estaba antes del último clic, también
    /// el clic anterior, que el último había resuelto de nuevo hacia él (con
    /// articulación del bastidor, que no gira detenida); la conducción
    /// guardada lo sigue, y Enter dibuja lo mismo que sin ese clic.
    #[test]
    fn ctrl_z_takes_back_the_last_click_as_it_was_before_it() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        // El cono de la guía con el cargador articulado: 12 m adelante y 1,5 m
        // a la derecha, y de vuelta en la pista 8 m más allá; el segundo clic
        // rehace el primero en S.
        let loader = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-cargador-cat-950gc")
            .unwrap();
        let mut d = driven_with(&mut doc, &out, &live, loader.clone(), &[pt(12.0, -1.5)]);
        let (before, prompt, first) = (state(&d), d.prompt(), d.segments.clone());
        d.on_point(pt(20.0, 0.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        assert_ne!(d.segments[..first.len()], first[..], "el primero se rehízo");
        assert!(matches!(d.on_undo_step(), Some(CommandStep::NeedPoint)));
        assert_eq!(state(&d), before);
        assert_eq!(d.prompt(), prompt);
        assert_eq!(state(lock(&live).as_ref().unwrap()), before, "la guardada");
        let t = enter_and_finish(&mut d, &mut doc, &out);
        let mut other = FakeDoc::with_insunits(6);
        let (out2, live2) = (Mailbox::default(), Live::default());
        let mut e = driven_with(&mut other, &out2, &live2, loader, &[pt(12.0, -1.5)]);
        let u = enter_and_finish(&mut e, &mut other, &out2);
        assert_eq!((&t.clicks, &t.steering), (&u.clicks, &u.steering));
        assert_eq!(drawing(&doc), drawing(&other));
    }

    /// Un clic arrastrado se deshace con su rastro, y el rastro siguiente
    /// empieza desde el clic anterior.
    #[test]
    fn ctrl_z_takes_back_a_dragged_click_with_its_trail() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = driven(&mut doc, &out, &live, &[pt(25.0, 0.0)]);
        let before = state(&d);
        for (x, y) in [(28.0, 0.3), (31.0, 1.0), (34.0, 2.0), (37.0, 3.3)] {
            d.on_cursor_move(pt(x, y));
        }
        d.on_point(pt(40.0, 5.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        assert!(
            matches!(d.steering[1], Steering::Track { .. }),
            "{:?}",
            d.steering
        );
        assert!(d.on_undo_step().is_some());
        assert_eq!(state(&d), before);
        assert!(d.pursuit.is_none());
    }

    /// Un clic en marcha atrás también: el sentido de marcha no cambia.
    #[test]
    fn ctrl_z_takes_back_a_reverse_click() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let d = driven(&mut doc, &out, &live, &[pt(30.0, 0.0)]);
        let mut d = d.toggled_reverse();
        let before = state(&d);
        d.on_point(pt(18.0, 1.0));
        assert_eq!(d.clicks.len(), 2, "{}", d.prompt());
        assert!(d.on_undo_step().is_some());
        assert_eq!(state(&d), before);
        assert!(d.reverse);
    }

    /// Sin clics que deshacer, Ctrl+Z deshace el clic de dirección y después
    /// el punto inicial; sin nada, lo deja a OCS.
    #[test]
    fn ctrl_z_steps_back_through_the_direction_and_the_start_then_leaves_it_to_ocs() {
        let mut doc = FakeDoc::with_insunits(6);
        let (out, live) = (Mailbox::default(), Live::default());
        let mut d = started(&mut doc, &out, &live);
        assert!(d.on_undo_step().is_none(), "nada que deshacer: el de OCS");
        d.on_point(pt(0.0, 0.0));
        d.on_point(pt(10.0, 0.0));
        d.on_point(pt(30.0, 0.0));
        assert!(matches!(d.on_undo_step(), Some(CommandStep::NeedPoint)));
        assert_eq!((d.stage, d.clicks.len()), (Stage::Next, 0));
        assert!(matches!(d.on_undo_step(), Some(CommandStep::NeedPoint)));
        assert_eq!(d.stage, Stage::Direction);
        assert_eq!(d.prompt(), "Dirección inicial (Enter termina):");
        assert!(matches!(d.on_undo_step(), Some(CommandStep::NeedPoint)));
        assert_eq!(d.stage, Stage::Start);
        assert_eq!(d.prompt(), "Punto inicial (Enter termina):");
        assert!(d.on_undo_step().is_none());
        // Se conduce de nuevo desde otro punto inicial.
        d.on_point(pt(5.0, 5.0));
        d.on_point(pt(5.0, 15.0));
        d.on_point(pt(5.0, 40.0));
        let t = enter_and_finish(&mut d, &mut doc, &out);
        assert_eq!((t.start.x, t.start.y), (5.0, 5.0));
        assert_eq!(t.clicks.len(), 1);
    }

    /// Al seguir una trayectoria, Ctrl+Z deshace solo los clics nuevos,
    /// después la trayectoria elegida, y sin nada lo deja a OCS.
    #[test]
    fn ctrl_z_while_continuing_takes_back_the_new_clicks_then_the_pick() {
        for how in [Resume::Extend, Resume::Branch, Resume::Copy] {
            let mut doc = FakeDoc::with_insunits(6);
            let (out, live) = (Mailbox::default(), Live::default());
            let mut d = driven(&mut doc, &out, &live, &[pt(30.0, 0.0), pt(50.0, 4.0)]);
            let t = enter_and_finish(&mut d, &mut doc, &out);
            let mut c = Drive::resume_as(&mut doc, how, FreeSteer::default(), out.open(0))
                .unwrap()
                .parked_in(live.clone());
            assert!(c.on_undo_step().is_none(), "{how:?}: sin elegir, el de OCS");
            c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            let (picked, kept) = (state(&c), c.clicks.len());
            c.on_point(pt(80.0, 6.0));
            assert_eq!(c.clicks.len(), kept + 1, "{how:?}: {}", c.prompt());
            assert!(c.on_undo_step().is_some(), "{how:?}");
            assert_eq!(state(&c), picked, "{how:?}");
            assert!(c.on_undo_step().is_some(), "{how:?}");
            assert_eq!(c.stage, Stage::Pick, "{how:?}");
            assert!(c.needs_object_pick());
            assert!(c.on_undo_step().is_none(), "{how:?}");
            // Se elige de nuevo como al empezar.
            c.on_object_pick(Handle::new(t.entities[0]), pt(0.0, 0.0));
            assert_eq!(state(&c), picked, "{how:?}");
        }
    }
}
