//! Cómo se conduce cada clic (`Steering`) y los ajustes del volante
//! (`FreeSteer`): el radio de los clics, y la velocidad, el tiempo de tope a
//! tope, el peralte y la fricción lateral con que Simular recorre la
//! trayectoria.
//!
//! También resuelve el clic Libre de los dibujos de antes (`Steering::Free`),
//! que la conducción ya no crea: `solve_curve` llega al punto con una curva
//! suave y, si no puede, `solve_free` gira y luego sigue en recto. En los
//! dos, el volante no gira más rápido que `FreeSteer::rate`.

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use crate::path::{
    end_pose, sample, solve_click, transition_length, Click, Path, Pose, Segment, Solved,
};
use crate::side_friction::{table_friction, Standard};

/// Paso (rad) de la búsqueda de cambios de signo en el parámetro u.
const SEARCH_STEP: f64 = PI / 180.0;
/// Desvío lateral (m) bajo el cual una raíz se da por resuelta.
const ROOT_TOLERANCE: f64 = 1e-7;
/// Tope de bisecciones por raíz; con 1° de intervalo, 60 ya agotan un f64.
const MAX_BISECTIONS: usize = 100;
/// Largo (m) bajo el cual el recto final no se emite; también la holgura con
/// que un recto apenas negativo se acepta.
const MIN_STRAIGHT: f64 = 1e-9;
/// Motivo con que se rechaza un punto que no se alcanza girando y luego en recto.
pub const NOT_REACHABLE: &str = "not reachable turning then straight";

/// Ajustes del volante en modo libre.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FreeSteer {
    /// Radio (m) del centro del eje delantero en el arco; `None` es el mínimo del vehículo.
    pub radius: Option<f64>,
    /// Velocidad de avance, en km/h.
    pub speed_kmh: f64,
    /// Tiempo (s) para girar el volante de tope a tope.
    pub lock_to_lock_s: f64,
    /// Peralte e como fracción (0,06 es 6 %); negativo es contraperalte.
    #[serde(default)]
    pub superelevation: f64,
    /// Fricción transversal f fijada; `None` es la de la tabla de `standard`.
    #[serde(default)]
    pub friction: Option<f64>,
    /// La norma de la tabla de fricción; lo guardado antes de que hubiera
    /// normas es `Standard::Mop`.
    #[serde(default)]
    pub standard: Standard,
}

impl Default for FreeSteer {
    fn default() -> Self {
        FreeSteer {
            radius: None,
            speed_kmh: 5.0,
            lock_to_lock_s: 6.0,
            superelevation: 0.0,
            friction: None,
            standard: Standard::Mop,
        }
    }
}

impl FreeSteer {
    /// Tasa dδ/ds en rad por metro: de −`max_steer` a +`max_steer` en
    /// `lock_to_lock_s` segundos a `speed_kmh`.
    pub fn rate(&self, max_steer: f64) -> f64 {
        2.0 * max_steer / (self.speed_kmh / 3.6 * self.lock_to_lock_s)
    }

    /// La media armónica (m) de los radios de dos arcos que se siguen en S
    /// para que, donde la curvatura cambia de lado, las ruedas no giren más
    /// rápido por metro que `rate`: allí la dirección cambia a lo más en la
    /// suma de las dos curvaturas, 2 / media armónica, por metro. Es 2 / `rate`.
    pub fn reversal_radius(&self, max_steer: f64) -> f64 {
        2.0 / self.rate(max_steer)
    }

    /// Radio mínimo (m) por velocidad, R_v = v² / (127·(e + f)) con v en km/h.
    /// Da infinito si e + f ≤ 0, que no se puede recorrer a esa velocidad.
    pub fn speed_radius(&self) -> f64 {
        let f = self
            .friction
            .unwrap_or_else(|| table_friction(self.standard, self.speed_kmh).0);
        let sum = self.superelevation + f;
        if sum > 0.0 {
            self.speed_kmh * self.speed_kmh / (127.0 * sum)
        } else {
            f64::INFINITY
        }
    }

    /// Radio del arco: el mayor entre `min_radius`, el fijado y el de la
    /// velocidad (`speed_radius`).
    pub fn radius_for(&self, min_radius: f64) -> f64 {
        let fixed = self.radius.map_or(min_radius, |r| r.max(min_radius));
        fixed.max(self.speed_radius())
    }
}

/// Cómo se conduce un clic.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Steering {
    /// Recto o arco tangente que pasa por el clic, como en la Etapa 1.
    #[default]
    Arc,
    /// Arco de radio fijo: el clic fija el ángulo, no el radio. `None` es el
    /// radio mínimo del vehículo; nunca baja de él.
    FixedArc {
        radius: Option<f64>,
    },
    Free(FreeSteer),
    /// Libre geométrico: arco tangente que pasa por el clic; un clic dentro del
    /// círculo de giro mínimo se rechaza. `None` es el radio mínimo del
    /// vehículo; nunca baja de él.
    Geometric {
        radius: Option<f64>,
    },
    /// Un punto del rastro del arrastre: se resuelve como `Geometric`, el arco
    /// tangente que termina en el punto (un recto a menos de 1 mm de la línea
    /// del rumbo), de radio no menor que el límite (`None` es el mínimo del
    /// vehículo; nunca baja de él). Un punto dentro del círculo de ese radio se
    /// rechaza: nunca hay un arco limitado que pase de largo. Solo algunos pasos
    /// `Follow` cierran un clic del usuario (`Trajectory::nodes`). Es también el
    /// clic Libre sin arrastre; un clic arrastrado se guarda como `Pursuit`.
    Follow {
        radius: Option<f64>,
    },
    /// Un clic del Libre por arrastre: el punto guía persigue el rastro del
    /// cursor que llevó a él (`Trajectory::trails` del complemento) y termina
    /// en el clic con el arco tangente (ver `pursuit::solve_planned`), sin
    /// girar más cerrado que el límite (`None` es el radio mínimo del
    /// vehículo; nunca baja de él). Como la persecución se rehace desde donde
    /// parte el vehículo, un cambio antes del clic no se propaga. Sin rastro,
    /// como `Follow`.
    Pursuit {
        radius: Option<f64>,
    },
    /// Marcha atrás: el punto guía es el centro del eje trasero de la primera
    /// unidad, que va al clic como dice `Reverse` (ver `reverse::solve`).
    Reverse(Reverse),
    /// Un clic Libre sin arrastre (desde el formato 13): en el punto de
    /// partida el vehículo puede detenerse y girar el volante, hasta el tope o
    /// el ángulo del radio dado, y desde ahí va con el volante fijo hasta el
    /// punto (`path::stop_and_steer`). Con articulación del bastidor, que no
    /// gira detenida, mientras es el último, o si el clic siguiente no es
    /// otro `Waypoint`, es el arco tangente hasta el punto, como `Follow`; si
    /// el siguiente es otro `Waypoint`, el tramo se resuelve de nuevo para
    /// llegar al punto con la tangente del punto, de donde parte hacia el
    /// siguiente, o con el rumbo más cercano a ella desde el que el siguiente
    /// se alcanza: una S si hace falta, sin girar más cerrado que el límite
    /// (`path::solve_waypoint`). `None` es el radio mínimo del vehículo; nunca
    /// baja de él.
    Waypoint {
        radius: Option<f64>,
    },
    /// Un clic del Libre por arrastre (desde el formato 13): el punto guía
    /// sigue el rastro del cursor (`pursuit::Law::Track`), sin cortar sus
    /// curvas ni oscilar, y termina en el clic. Sin rastro, como `Follow`.
    /// `None` es el radio mínimo del vehículo; nunca baja de él.
    Track {
        radius: Option<f64>,
    },
    /// Una línea del dibujo que el vehículo recorre de punta a punta (desde el
    /// formato 23): el rastro del clic y el clic, su final. El centro del eje
    /// delantero va sobre ella y toma con su radio mínimo los giros más
    /// cerrados que él (`line::solve`).
    Line,
}

impl Steering {
    /// Si el clic se conduce en marcha atrás.
    pub fn is_reverse(&self) -> bool {
        matches!(self, Steering::Reverse(_))
    }

    /// Si es del Libre por arrastre, en cualquier sentido: un punto del rastro
    /// (`Follow`) o un clic con su rastro (`Pursuit`). También una línea del
    /// dibujo (`Line`).
    pub fn is_follow(&self) -> bool {
        matches!(
            self,
            Steering::Follow { .. }
                | Steering::Pursuit { .. }
                | Steering::Waypoint { .. }
                | Steering::Track { .. }
                | Steering::Line
                | Steering::Reverse(Reverse::Follow { .. } | Reverse::Pursuit { .. })
        )
    }
}

/// Cómo va al clic, en marcha atrás, el centro del eje trasero de la primera
/// unidad. Los radios son, como en marcha adelante, los del centro del eje
/// delantero (`None` es el mínimo del vehículo, y nunca bajan de él); el eje
/// trasero gira con el radio que les corresponde, √(R² − L²), con L la
/// distancia entre ejes, y nunca más cerrado que L / tan δ_máx.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Reverse {
    /// Como `Steering::Arc`: un recto hasta el clic, que el modo Recto
    /// proyecta sobre el rumbo; un clic fuera de esa línea da el arco
    /// tangente, limitado al radio mínimo.
    Straight,
    /// Como `Steering::FixedArc`: arco de radio fijo cuyo ángulo fija el clic.
    FixedArc { radius: Option<f64> },
    /// Como `Steering::Follow`: arco tangente que termina en el punto; un
    /// punto dentro del círculo de giro se rechaza.
    Follow { radius: Option<f64> },
    /// Como `Steering::Pursuit`: el eje trasero persigue el rastro del cursor.
    Pursuit { radius: Option<f64> },
}

/// Resuelve un clic libre desde `at` (centro del eje delantero, rumbo de
/// avance) llegando con dirección `steer`.
///
/// Devuelve transición, arco, transición y recto, sin los tramos de largo 0;
/// la última transición termina en δ = 0. El giro va siempre hacia el lado del
/// punto respecto del rumbo y cambia el rumbo en menos de media vuelta. Nunca
/// devuelve `Clamped`: si el punto no se alcanza girando y luego en recto, se
/// rechaza.
pub fn solve_free(
    at: Pose,
    steer: f64,
    click: Click,
    wheelbase: f64,
    max_steer: f64,
    free: &FreeSteer,
) -> Solved {
    let rate = free.rate(max_steer);
    let radius = free.radius_for(wheelbase / max_steer.sin());
    let peak = (wheelbase / radius).asin();
    let usable = |v: f64| v.is_finite() && v > 0.0;
    if !(steer.is_finite()
        && steer.abs() <= max_steer
        && usable(wheelbase)
        && usable(rate)
        && usable(radius)
        && usable(peak))
    {
        return Solved::Rejected("non-finite input");
    }
    // Desvío lateral del punto respecto del rumbo (> 0 a la izquierda).
    let (sin_h, cos_h) = at.heading.sin_cos();
    let left = -(click.x - at.x) * sin_h + (click.y - at.y) * cos_h;
    // Recto puro solo con el volante derecho y el punto sobre el rumbo; un punto
    // a menos de 1° pero fuera del rumbo se busca con transiciones suaves, para
    // terminar en él.
    match solve_click(at, click, radius) {
        Solved::Rejected(why) => return Solved::Rejected(why),
        Solved::Segments(s)
            if steer == 0.0
                && left.abs() < ROOT_TOLERANCE
                && matches!(s[..], [Segment::Straight { .. }]) =>
        {
            return Solved::Segments(s);
        }
        _ => {}
    }
    // Lado del giro: el del punto respecto del rumbo. Sobre el rumbo mismo (solo
    // si δ0 ≠ 0), el contrario a δ0, para enderezar.
    let side = if left != 0.0 {
        left.signum()
    } else {
        -steer.signum()
    };
    let search = Search::new(at, steer, click, wheelbase, rate, radius, peak * side);
    match search.best_root() {
        Some((u, straight)) => {
            let mut segments = search.segments(u);
            if straight > MIN_STRAIGHT {
                segments.push(Segment::Straight { length: straight });
            }
            Solved::Segments(segments)
        }
        None => Solved::Rejected(NOT_REACHABLE),
    }
}

/// Muestras de δa en la búsqueda de `solve_curve`, de `CURVE_MIN_FRACTION`·δm a δm.
const CURVE_SAMPLES: usize = 150;
/// Menor δa buscado, como fracción de δm: un arco unas 1e5 veces más abierto que el mínimo.
const CURVE_MIN_FRACTION: f64 = 1e-5;
/// Residuo radial (m) bajo el cual la raíz de δa se da por resuelta.
const CURVE_TOLERANCE: f64 = 1e-10;
/// Mayor diferencia (rad) entre el rumbo de llegada y el rumbo al punto.
const MAX_ARRIVAL_OFFSET: f64 = PI / 3.0;
/// Desvío lateral (m) fuera de la banda entre salida y punto que siempre se admite.
const EXCURSION_FLOOR: f64 = 0.5;
/// Desvío lateral admitido, como fracción de la distancia al punto.
const EXCURSION_FRACTION: f64 = 0.05;
/// Paso (m) del muestreo del desvío lateral.
const EXCURSION_STEP: f64 = 0.25;
/// Distancia (m) del recto al punto bajo la cual el recto llega a él.
const STRAIGHT_MISS: f64 = 1e-3;
/// Largos del recto antes de la curva, como fracción del avance hasta el
/// punto, que se prueban con el volante girado.
const STRAIGHT_FIRST: [f64; 3] = [0.25, 0.5, 0.75];

/// Dirección δ al terminar un recto de `length` m que empieza con δ = `steer`:
/// con el eje delantero en recto, el volante vuelve solo (dδ/ds = −sen δ / L).
fn steer_after_straight(steer: f64, length: f64, wheelbase: f64) -> f64 {
    2.0 * ((steer / 2.0).tan() * (-length / wheelbase).exp()).atan()
}

/// Transición del volante de δ = `from` a δ = `to` a `rate` rad por metro,
/// con la distancia entre ejes `wheelbase`. La usan las dos búsquedas.
fn transition(from: f64, to: f64, rate: f64, wheelbase: f64) -> Segment {
    Segment::Transition {
        length: transition_length(from, to, rate),
        from_steer: from,
        to_steer: to,
        wheelbase,
    }
}

/// Curva suave hasta el punto: una transición del volante de `steer` a δa y un
/// arco de radio L / sen|δa| que termina exactamente en el clic.
///
/// El volante llega en δa, sin enderezarse: el clic siguiente parte de ahí. Un
/// punto sobre el rumbo (a menos de 1 mm) con el volante derecho da un recto.
///
/// Con el volante girado (tras un giro) se prueba además enderezar primero:
/// el eje delantero sigue en recto mientras el volante vuelve solo, que es lo
/// más cerca del rumbo que se puede salir, y luego curva hasta el punto (o
/// llega en recto, si el punto está sobre el rumbo). Si el volante está tan
/// girado que volver solo pasa del ritmo de giro (sen|δ| / L mayor que el
/// ritmo), antes vuelve al ritmo hasta donde ya no lo pasa.
///
/// Una curva solo se acepta si llega mirando a menos de 60° del rumbo al punto
/// y no se sale más de 0,5 m o el 5 % de la distancia de la banda entre la
/// salida y el punto; de las aceptadas gana la de menor diferencia de rumbo
/// más desvío. Si la curva pide un radio menor que el de `radius_for` (|δa|
/// mayor que asin(L / radio)), o ninguna cumple, recurre a `solve_free` y
/// devuelve su resultado, rechazo incluido.
pub fn solve_curve(
    at: Pose,
    steer: f64,
    click: Click,
    wheelbase: f64,
    max_steer: f64,
    free: &FreeSteer,
) -> Solved {
    let rate = free.rate(max_steer);
    let radius = free.radius_for(wheelbase / max_steer.sin());
    let peak = (wheelbase / radius).asin();
    let usable = |v: f64| v.is_finite() && v > 0.0;
    if !(steer.is_finite()
        && steer.abs() <= max_steer
        && usable(wheelbase)
        && usable(rate)
        && usable(radius)
        && usable(peak))
    {
        return Solved::Rejected("non-finite input");
    }
    let (sin_h, cos_h) = at.heading.sin_cos();
    let left = -(click.x - at.x) * sin_h + (click.y - at.y) * cos_h;
    match solve_click(at, click, radius) {
        Solved::Rejected(why) => return Solved::Rejected(why),
        Solved::Segments(s)
            if steer.abs() < MIN_STRAIGHT
                && left.abs() < STRAIGHT_MISS
                && matches!(s[..], [Segment::Straight { .. }]) =>
        {
            return Solved::Segments(s);
        }
        _ => {}
    }
    let curve = CurveSearch {
        at,
        click,
        wheelbase,
        rate,
        peak,
    };
    match curve.solve(steer) {
        Some(segments) => Solved::Segments(segments),
        None => solve_free(at, steer, click, wheelbase, max_steer, free),
    }
}

/// Búsqueda de `solve_curve`: curvas desde `at` hasta `click`, con o sin
/// tramos previos que enderezan el volante.
struct CurveSearch {
    at: Pose,
    click: Click,
    wheelbase: f64,
    rate: f64,
    /// Mayor |δa| del arco.
    peak: f64,
}

impl CurveSearch {
    /// Tramos de la curva desde `from` con δ = `steer`, con arco a |δa| =
    /// `steady` hacia el lado `side` (±1), el barrido α del arco hasta el
    /// punto (0 a 2π) y el residuo radial del punto respecto del círculo del
    /// arco (< 0 si queda dentro).
    fn shape(
        &self,
        from: Pose,
        steer: f64,
        steady: f64,
        side: f64,
    ) -> Option<(Vec<Segment>, f64, f64)> {
        let delta = steady * side;
        let mut segments = Vec::with_capacity(2);
        if delta != steer {
            segments.push(transition(steer, delta, self.rate, self.wheelbase));
        }
        let q = end_pose(from, &segments);
        let radius = self.wheelbase / steady.sin();
        let (sin_h, cos_h) = q.heading.sin_cos();
        let (cx, cy) = (q.x - side * radius * sin_h, q.y + side * radius * cos_h);
        let start = (q.y - cy).atan2(q.x - cx);
        let to = (self.click.y - cy).atan2(self.click.x - cx);
        let sweep = (side * (to - start)).rem_euclid(2.0 * PI);
        let residual = (self.click.x - cx).hypot(self.click.y - cy) - radius;
        if !(sweep.is_finite() && residual.is_finite()) {
            return None;
        }
        segments.push(Segment::Arc {
            radius,
            sweep: sweep * side,
        });
        Some((segments, sweep, residual))
    }

    /// Puntaje de una curva desde `at` (menor es mejor) o `None` si no se
    /// acepta: la diferencia (rad) entre el rumbo de llegada y el rumbo al
    /// punto, que no pasa de 60°, más el desvío lateral fuera de la banda
    /// entre la salida y el punto (en el sistema del rumbo inicial) sobre la
    /// distancia al punto. El desvío no pasa de 0,5 m ni del 5 % de la distancia.
    fn score(&self, segments: &[Segment]) -> Option<f64> {
        let (dx, dy) = (self.click.x - self.at.x, self.click.y - self.at.y);
        let distance = dx.hypot(dy);
        let end = end_pose(self.at, segments);
        let offset = (end.heading - dy.atan2(dx))
            .sin()
            .atan2((end.heading - dy.atan2(dx)).cos());
        if offset.abs() > MAX_ARRIVAL_OFFSET {
            return None;
        }
        let (sin_h, cos_h) = self.at.heading.sin_cos();
        let lateral = |x: f64, y: f64| -(x - self.at.x) * sin_h + (y - self.at.y) * cos_h;
        let target = lateral(self.click.x, self.click.y);
        let (low, high) = (target.min(0.0), target.max(0.0));
        let path = Path {
            start: self.at,
            segments: segments.to_vec(),
        };
        let excursion = sample(&path, EXCURSION_STEP)
            .iter()
            .map(|p| {
                let y = lateral(p.x, p.y);
                (low - y).max(y - high).max(0.0)
            })
            .fold(0.0, f64::max);
        if !excursion.is_finite() || excursion > EXCURSION_FLOOR.max(EXCURSION_FRACTION * distance)
        {
            return None;
        }
        Some(offset.abs() + excursion / distance)
    }

    /// La curva de menor puntaje (`score`) desde `at` con δ = `steer`: las de
    /// un arco de menos de media vuelta, de los dos lados del volante, y con
    /// el volante girado también las que enderezan primero
    /// (`straighten_first`). El giro total es de menos de media vuelta.
    fn solve(&self, steer: f64) -> Option<Vec<Segment>> {
        let mut candidates = self.curves(&[], self.at, steer);
        if steer.abs() >= MIN_STRAIGHT {
            candidates.extend(self.straighten_first(steer));
        }
        let mut best: Option<(f64, Vec<Segment>)> = None;
        for segments in candidates {
            let turned = end_pose(self.at, &segments).heading - self.at.heading;
            if turned.abs() >= PI {
                continue;
            }
            if let Some(score) = self.score(&segments) {
                if best.as_ref().is_none_or(|(b, _)| score < *b) {
                    best = Some((score, segments));
                }
            }
        }
        best.map(|(_, segments)| segments)
    }

    /// Las curvas que siguen a los tramos `before`, que terminan en `from` con
    /// δ = `steer`, de los dos lados del volante; cada una con `before` delante.
    fn curves(&self, before: &[Segment], from: Pose, steer: f64) -> Vec<Vec<Segment>> {
        let mut out = Vec::new();
        for side in [1.0, -1.0] {
            for segments in self.solve_side(from, steer, side) {
                let mut all = before.to_vec();
                all.extend(segments);
                out.push(all);
            }
        }
        out
    }

    /// Enderezar primero, desde `at` con δ = `steer`: si sen|δ| / L pasa del
    /// ritmo, una transición al ritmo hasta el δ con que ya no lo pasa; luego
    /// un recto, en que el volante vuelve solo, hasta el punto si queda sobre
    /// el rumbo (a menos de 1 mm), o de una fracción `STRAIGHT_FIRST` del
    /// avance (o ninguno, tras la transición) seguido de la curva hasta el punto.
    fn straighten_first(&self, steer: f64) -> Vec<Vec<Segment>> {
        let free_return = (self.rate * self.wheelbase).min(1.0).asin();
        let mut before = Vec::with_capacity(2);
        let mut steer = steer;
        if steer.abs() > free_return {
            let to = free_return.copysign(steer);
            before.push(transition(steer, to, self.rate, self.wheelbase));
            steer = to;
        }
        let from = end_pose(self.at, &before);
        let (sin_h, cos_h) = from.heading.sin_cos();
        let (dx, dy) = (self.click.x - from.x, self.click.y - from.y);
        let ahead = dx * cos_h + dy * sin_h;
        if ahead.is_nan() || ahead <= STRAIGHT_MISS {
            return Vec::new();
        }
        let mut out = Vec::new();
        if (dy * cos_h - dx * sin_h).abs() < STRAIGHT_MISS {
            let mut all = before.clone();
            all.push(Segment::Straight { length: ahead });
            out.push(all);
        }
        if !before.is_empty() {
            out.extend(self.curves(&before, from, steer));
        }
        for fraction in STRAIGHT_FIRST {
            let length = ahead * fraction;
            let straight = Segment::Straight { length };
            let q = end_pose(from, &[straight]);
            let mut lead = before.clone();
            lead.push(straight);
            let d = steer_after_straight(steer, length, self.wheelbase);
            out.extend(self.curves(&lead, q, d));
        }
        out
    }

    /// Las curvas desde `from` con δ = `steer` hacia el lado `side` que llegan
    /// al punto con un arco de menos de media vuelta.
    fn solve_side(&self, from: Pose, steer: f64, side: f64) -> Vec<Vec<Segment>> {
        let mut found = Vec::new();
        let residual = |d: f64| self.shape(from, steer, d, side).map(|(_, _, r)| r);
        let ratio = CURVE_MIN_FRACTION.powf(1.0 / CURVE_SAMPLES as f64);
        let mut upper = self.peak * CURVE_MIN_FRACTION;
        let mut f_upper = residual(upper);
        for k in 1..=CURVE_SAMPLES {
            let (lower, f_lower) = (upper, f_upper);
            upper = if k == CURVE_SAMPLES {
                self.peak
            } else {
                lower / ratio
            };
            f_upper = residual(upper);
            let (Some(fl), Some(fu)) = (f_lower, f_upper) else {
                continue;
            };
            let root = if fl == 0.0 {
                Some(lower)
            } else if fu == 0.0 {
                Some(upper)
            } else if (fl > 0.0) != (fu > 0.0) {
                self.bisect(from, steer, (lower, fl), upper, side)
            } else {
                None
            };
            if let Some((segments, sweep, _)) = root.and_then(|d| self.shape(from, steer, d, side))
            {
                if sweep > 0.0 && sweep < PI {
                    found.push(segments);
                }
            }
        }
        found
    }

    /// Refina la raíz del residuo entre `low` (con su residuo) y `b`.
    fn bisect(
        &self,
        from: Pose,
        steer: f64,
        low: (f64, f64),
        mut b: f64,
        side: f64,
    ) -> Option<f64> {
        let (mut a, mut fa) = low;
        for _ in 0..MAX_BISECTIONS {
            let m = 0.5 * (a + b);
            let (_, _, fm) = self.shape(from, steer, m, side)?;
            if fm.abs() < CURVE_TOLERANCE || m == a || m == b {
                return Some(m);
            }
            if (fm > 0.0) == (fa > 0.0) {
                (a, fa) = (m, fm);
            } else {
                b = m;
            }
        }
        None
    }
}

/// Búsqueda en el parámetro u de la forma del giro, con u del signo del lado:
/// - |u| ≤ δm: el pico es δp = u y no hay arco;
/// - |u| > δm: el pico es ±δm y el arco barre α = |u| − δm (rad del eje delantero).
///
/// Las transiciones con pico ±δm no dependen de α: se integran una vez.
struct Search {
    at: Pose,
    steer: f64,
    click: Click,
    wheelbase: f64,
    rate: f64,
    radius: f64,
    /// δm, con el signo del lado del giro.
    peak: f64,
    /// Con el pico `peak`: final de la transición de entrada y, en forma
    /// canónica (desde el origen con rumbo 0), final de la de salida.
    full_lock: (Pose, Pose),
}

impl Search {
    fn new(
        at: Pose,
        steer: f64,
        click: Click,
        wheelbase: f64,
        rate: f64,
        radius: f64,
        peak: f64,
    ) -> Self {
        let mut s = Search {
            at,
            steer,
            click,
            wheelbase,
            rate,
            radius,
            peak,
            full_lock: (at, at),
        };
        s.full_lock = (s.entry_end(peak), s.exit_canonical(peak));
        s
    }

    /// Pico δp y barrido de arco α (≥ 0) para u.
    fn shape(&self, u: f64) -> (f64, f64) {
        if u.abs() <= self.peak.abs() {
            (u, 0.0)
        } else {
            (self.peak, (u.abs() - self.peak.abs()).min(PI))
        }
    }

    fn entry_end(&self, peak: f64) -> Pose {
        end_pose(
            self.at,
            &[transition(self.steer, peak, self.rate, self.wheelbase)],
        )
    }

    fn exit_canonical(&self, peak: f64) -> Pose {
        let origin = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        end_pose(origin, &[transition(peak, 0.0, self.rate, self.wheelbase)])
    }

    /// Pose al final de la transición de salida (antes del recto) para u.
    fn turn_end(&self, u: f64) -> Pose {
        let (peak, arc) = self.shape(u);
        let (entry, exit) = if arc > 0.0 {
            self.full_lock
        } else {
            (self.entry_end(peak), self.exit_canonical(peak))
        };
        let base = if arc > 0.0 {
            end_pose(
                entry,
                &[Segment::Arc {
                    radius: self.radius,
                    sweep: arc.copysign(peak),
                }],
            )
        } else {
            entry
        };
        let (s, c) = base.heading.sin_cos();
        Pose {
            x: base.x + c * exit.x - s * exit.y,
            y: base.y + s * exit.x + c * exit.y,
            heading: base.heading + exit.heading,
        }
    }

    /// Desvío lateral f del punto respecto del rayo final (> 0 a la izquierda)
    /// y largo g del recto, con el final del giro.
    fn offsets(&self, u: f64) -> (f64, f64, Pose) {
        let e = self.turn_end(u);
        let (dx, dy) = (self.click.x - e.x, self.click.y - e.y);
        let (s, c) = e.heading.sin_cos();
        (c * dy - s * dx, c * dx + s * dy, e)
    }

    fn lateral(&self, u: f64) -> f64 {
        self.offsets(u).0
    }

    /// Refina por bisección un cambio de signo de f entre `a` y `b`, hasta
    /// |f| < 1e-7 m. Con un recto de menos de 1 m sigue hasta |f| < 1e-7·g,
    /// para que el rumbo final apunte al punto, o hasta agotar el intervalo.
    fn bisect(&self, mut a: f64, mut fa: f64, mut b: f64) -> Option<f64> {
        for _ in 0..MAX_BISECTIONS {
            let m = 0.5 * (a + b);
            let (fm, gm, _) = self.offsets(m);
            if !fm.is_finite() {
                return None;
            }
            if fm.abs() < ROOT_TOLERANCE * gm.abs().min(1.0) || m == a || m == b {
                return (fm.abs() < ROOT_TOLERANCE).then_some(m);
            }
            if (fm > 0.0) == (fa > 0.0) {
                (a, fa) = (m, fm);
            } else {
                b = m;
            }
        }
        None
    }

    /// La raíz de f con recto ≥ 0 y el menor giro de rumbo, que tiene que ser
    /// de menos de media vuelta, con el largo del recto. u recorre de 0 a
    /// δm + π hacia el lado del giro.
    fn best_root(&self) -> Option<(f64, f64)> {
        let span = self.peak + PI.copysign(self.peak);
        let n = (span.abs() / SEARCH_STEP).ceil() as usize;
        let h = span / n as f64;
        let mut best: Option<(f64, f64, f64)> = None; // (giro, u, recto)
        let mut consider = |u: f64| {
            let (f, g, e) = self.offsets(u);
            let turn = (e.heading - self.at.heading).abs();
            if f.abs() < ROOT_TOLERANCE
                && g >= -MIN_STRAIGHT
                && turn < PI
                && best.is_none_or(|(t, _, _)| turn < t)
            {
                best = Some((turn, u, g));
            }
        };
        let mut prev: Option<(f64, f64)> = None;
        for k in 0..=n {
            let u = k as f64 * h;
            let f = self.lateral(u);
            if !f.is_finite() {
                prev = None;
                continue;
            }
            if f == 0.0 {
                consider(u);
            } else if let Some((a, fa)) = prev.filter(|&(_, fa)| fa != 0.0) {
                if (fa > 0.0) != (f > 0.0) {
                    if let Some(root) = self.bisect(a, fa, u) {
                        consider(root);
                    }
                }
            }
            prev = Some((u, f));
        }
        best.map(|(_, u, g)| (u, g.max(0.0)))
    }

    /// Transición de entrada, arco y transición de salida para u, sin los de largo 0.
    fn segments(&self, u: f64) -> Vec<Segment> {
        let (peak, arc) = self.shape(u);
        let mut out = Vec::with_capacity(4);
        if peak != self.steer {
            out.push(transition(self.steer, peak, self.rate, self.wheelbase));
        }
        if arc > 0.0 {
            out.push(Segment::Arc {
                radius: self.radius,
                sweep: arc.copysign(peak),
            });
        }
        if peak != 0.0 {
            out.push(transition(peak, 0.0, self.rate, self.wheelbase));
        }
        out
    }
}
