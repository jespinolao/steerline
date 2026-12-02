//! Perfil de velocidad: la velocidad de operación a lo largo del recorrido
//! del centro del eje delantero.
//!
//! Cada 0,5 m del recorrido, la velocidad no pasa de tres límites:
//!
//! 1. la velocidad máxima fijada;
//! 2. la de la curva: v ≤ √(127 · R · (e + f)) km/h, con R el radio del
//!    recorrido del centro del eje delantero en metros, e el peralte y f la
//!    fricción lateral, ambos como fracción (es el radio mínimo por velocidad,
//!    R = v² / (127 · (e + f)), despejado). Un recto no limita. Con la fricción
//!    de la tabla (`side_friction::table_friction`), f depende de v: la velocidad es el
//!    punto fijo v = √(127 · R · (e + f(v))), que se busca por bisección;
//! 3. la aceleración y la desaceleración: v² cambia a lo más 2 · a · Δs entre
//!    dos muestras (v en m/s; se calcula en km/h, con el factor 3,6²). Una pasada hacia adelante, desde la velocidad
//!    inicial, aplica la aceleración; una hacia atrás, la desaceleración, para
//!    llegar a cada curva ya frenado.
//!
//! El radio de cada muestra es el menor del recorrido entre la muestra
//! anterior y la siguiente, así que la línea quebrada de las muestras nunca
//! pasa del límite de la curva en ningún punto entre ellas. En una
//! transición (el volante girando), la curvatura es la del giro de la
//! carrocería, |sen δ| / L: la fricción lateral equilibra la aceleración
//! centrípeta de la masa, que gira con la carrocería. En un arco estable es
//! 1 / R del centro del eje delantero, así que el arco y su transición se
//! juntan sin salto; el giro del volante (dδ/ds) no carga la masa. Donde el
//! clic Libre gira el volante en su lugar (`Segment::Pivot`), la velocidad no
//! pasa de la mayor a la que Simular alcanza ese clic
//! (`simulation::stopped_turn_speeds`, que da `speed_profile_capped`): un
//! giro pequeño se hace andando, uno grande, casi detenido.
//!
//! Un recorrido con marcha atrás se rechaza (`REVERSE`): el perfil es la
//! velocidad de operación hacia adelante, y una maniobra en marcha atrás
//! se hace a paso de hombre, detenida en cada cúspide.

use serde::{Deserialize, Serialize};

use crate::path::{is_reverse, length, Path, Segment};
use crate::side_friction::{table_friction, Standard};

/// Separación (m) de las muestras del perfil.
pub const STEP: f64 = 0.5;
/// Bisecciones del punto fijo de la velocidad en curva: de sobra para un f64.
const BISECTIONS: usize = 200;
/// Holgura (km/h) con que una velocidad igual al límite de la curva lo toca.
const AT_LIMIT: f64 = 1e-6;

/// Motivo con que se rechazan ajustes no válidos.
pub const INVALID_SETTINGS: &str = "invalid speed profile settings";
/// Motivo con que se rechaza un peralte y una fricción que no dejan girar.
pub const NO_CURVE: &str = "no curve can be driven (e + f <= 0)";
/// Motivo con que se rechaza un recorrido sin largo.
pub const EMPTY_PATH: &str = "the path has no length";
/// Motivo con que se rechaza un recorrido con tramos en marcha atrás.
pub const REVERSE: &str = "the path has reverse segments";

/// Los ajustes del perfil de velocidad.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpeedSettings {
    /// Velocidad máxima, en km/h.
    pub max_kmh: f64,
    /// Velocidad al empezar el recorrido, en km/h (de 0 a la máxima).
    pub start_kmh: f64,
    /// Aceleración, en m/s².
    pub accel_ms2: f64,
    /// Desaceleración, en m/s², como magnitud positiva.
    pub decel_ms2: f64,
    /// Peralte e como fracción (0,06 es 6 %); negativo es contraperalte.
    pub superelevation: f64,
    /// Fricción lateral f fijada; `None` es la de la tabla de `standard` a la
    /// velocidad de cada punto.
    pub friction: Option<f64>,
    /// La norma de la tabla de fricción; lo guardado antes de que hubiera
    /// normas es `Standard::Mop`.
    #[serde(default)]
    pub standard: Standard,
}

impl Default for SpeedSettings {
    /// 50 km/h de máxima e inicial, 0,47 m/s² de aceleración, 1,40 m/s² de
    /// desaceleración, sin peralte y la fricción de la tabla.
    fn default() -> Self {
        SpeedSettings {
            max_kmh: 50.0,
            start_kmh: 50.0,
            accel_ms2: 0.47,
            decel_ms2: 1.40,
            superelevation: 0.0,
            friction: None,
            standard: Standard::Mop,
        }
    }
}

impl SpeedSettings {
    /// Por qué no sirven estos ajustes, o `None`.
    pub fn problem(&self) -> Option<&'static str> {
        let positive = |x: f64| x.is_finite() && x > 0.0;
        if !(positive(self.max_kmh)
            && self.start_kmh.is_finite()
            && (0.0..=self.max_kmh).contains(&self.start_kmh)
            && positive(self.accel_ms2)
            && positive(self.decel_ms2)
            && self.superelevation.is_finite()
            && self.friction.is_none_or(positive))
        {
            return Some(INVALID_SETTINGS);
        }
        // La fricción más alta que puede tocar: la fijada o la primera de la
        // tabla, que no baja al bajar la velocidad. Si con ella e + f > 0, toda
        // curva se recorre, a la velocidad en que la tabla da f > −e
        // (`curve_speed`).
        let highest = self.friction.unwrap_or(self.standard.highest());
        if self.superelevation + highest <= 0.0 {
            return Some(NO_CURVE);
        }
        None
    }
}

/// El perfil de velocidad de un recorrido.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedProfile {
    /// (s, v): recorrido en m desde el inicio y velocidad en km/h, cada
    /// `STEP` m; la última muestra cae en el final exacto.
    pub samples: Vec<(f64, f64)>,
    /// Velocidad mínima y máxima del perfil, en km/h.
    pub min_kmh: f64,
    pub max_kmh: f64,
    /// Tramos (desde, hasta), en m de recorrido, en que la curva fija la
    /// velocidad: las muestras seguidas que van en el límite de la curva,
    /// por debajo de la máxima.
    pub curve_limited: Vec<(f64, f64)>,
}

impl SpeedProfile {
    /// La velocidad (km/h) a `s` m del inicio, interpolada en línea recta
    /// entre las muestras; fuera del recorrido, la de su extremo.
    pub fn speed_at(&self, s: f64) -> f64 {
        let i = self.samples.partition_point(|&(si, _)| si < s);
        match (
            i.checked_sub(1).map(|k| self.samples[k]),
            self.samples.get(i),
        ) {
            (Some((s0, v0)), Some(&(s1, v1))) if s1 > s0 => v0 + (v1 - v0) * (s - s0) / (s1 - s0),
            (_, Some(&(_, v))) | (Some((_, v)), None) => v,
            (None, None) => 0.0,
        }
    }
}

/// La velocidad máxima (km/h) en una curva de radio `radius` (m) con peralte
/// `superelevation` y fricción `friction` (`None`: la de la tabla de
/// `standard`, a esa misma velocidad): √(127 · R · (e + f)). Infinita en un recto (radio
/// infinito) y 0 si e + f ≤ 0.
pub fn curve_speed(
    radius: f64,
    superelevation: f64,
    friction: Option<f64>,
    standard: Standard,
) -> f64 {
    if radius.is_infinite() {
        return f64::INFINITY;
    }
    let at = |f: f64| (127.0 * radius * (superelevation + f)).max(0.0).sqrt();
    match friction {
        Some(f) => at(f),
        None => {
            // v − √(127 · R · (e + f(v))) crece con v (f no sube con v): una
            // sola raíz entre 0 y la velocidad con la mayor f de la tabla.
            let (mut low, mut high) = (0.0, at(standard.highest()));
            for _ in 0..BISECTIONS {
                let mid = 0.5 * (low + high);
                if mid < at(table_friction(standard, mid).0) {
                    low = mid;
                } else {
                    high = mid;
                }
                if high - low <= 1e-12 * high.max(1.0) {
                    break;
                }
            }
            // `low` queda siempre bajo la raíz: nunca pasa del límite.
            low
        }
    }
}

/// Curvatura (1/m, sin signo) de `seg` a `u` m de su inicio.
fn curvature(seg: &Segment, u: f64) -> f64 {
    match *seg {
        Segment::Straight { .. } => 0.0,
        Segment::Arc { radius, .. } => {
            if radius > 0.0 {
                1.0 / radius
            } else {
                f64::INFINITY
            }
        }
        Segment::Transition {
            length,
            from_steer,
            to_steer,
            wheelbase,
        } => {
            if length.is_nan() || length <= 0.0 {
                return 0.0;
            }
            let delta = from_steer + (to_steer - from_steer) * u.clamp(0.0, length) / length;
            (delta.sin() / wheelbase).abs()
        }
        // `speed_profile` rechaza la marcha atrás antes de llegar aquí; la
        // del eje trasero es la cota que queda a mano.
        Segment::Reverse { curvature, .. } => curvature.abs(),
        // El giro en el lugar no tiene curvatura: su tope es otro
        // (`speed_profile_capped`).
        Segment::Pivot { .. } => 0.0,
    }
}

/// La mayor curvatura del recorrido entre `a` y `b` (m), con `starts` el
/// recorrido al inicio de cada tramo. En un tramo, la curvatura es
/// constante o, en una transición, |sen δ| / L con δ lineal y |δ| < 90°,
/// que tiene su mayor valor en un extremo: basta mirar los extremos de lo que
/// cae en [a, b].
fn sharpest(path: &Path, starts: &[f64], a: f64, b: f64) -> f64 {
    let mut first = starts.partition_point(|&s| s <= a).saturating_sub(1);
    // Un tramo sin largo (un giro detenido) empieza donde el que le sigue: también cuenta.
    while first > 0 && starts[first - 1] == starts[first] {
        first -= 1;
    }
    let mut worst: f64 = 0.0;
    for (k, seg) in path.segments.iter().enumerate().skip(first) {
        let from = starts[k];
        let len = length(seg);
        if from > b {
            break;
        }
        if from + len < a {
            continue;
        }
        let (u0, u1) = ((a - from).max(0.0), (b - from).min(len));
        worst = worst.max(curvature(seg, u0)).max(curvature(seg, u1));
    }
    worst
}

/// El perfil de velocidad de `path` con `settings` (ver el módulo). Rechaza
/// ajustes no válidos (`INVALID_SETTINGS`), un peralte y una fricción que
/// suman cero o menos (`NO_CURVE`) y un recorrido sin largo (`EMPTY_PATH`).
/// Sin topes en sus giros en el lugar: `speed_profile_capped`.
pub fn speed_profile(path: &Path, settings: &SpeedSettings) -> Result<SpeedProfile, &'static str> {
    speed_profile_capped(path, settings, &[])
}

/// `speed_profile`, que además no pasa en cada punto de `caps` (recorrido
/// en m, km/h) de su velocidad: donde un clic Libre gira el volante en su
/// lugar, la mayor a la que Simular lo alcanza
/// (`simulation::stopped_turn_speeds`). Como el radio, el tope de un punto
/// vale en las muestras de antes y de después, así que la velocidad no lo
/// pasa entre ellas.
pub fn speed_profile_capped(
    path: &Path,
    settings: &SpeedSettings,
    caps: &[(f64, f64)],
) -> Result<SpeedProfile, &'static str> {
    if let Some(problem) = settings.problem() {
        return Err(problem);
    }
    if path.segments.iter().any(is_reverse) {
        return Err(REVERSE);
    }
    let mut starts = Vec::with_capacity(path.segments.len());
    let mut total = 0.0;
    for seg in &path.segments {
        starts.push(total);
        total += length(seg);
    }
    if !(total.is_finite() && total > 0.0) {
        return Err(EMPTY_PATH);
    }
    let n = (total / STEP - 1e-9).ceil().max(1.0) as usize;
    let s: Vec<f64> = (0..n)
        .map(|i| i as f64 * STEP)
        .chain(std::iter::once(total))
        .collect();
    let last = s.len() - 1;

    // El límite de cada muestra: la máxima o el de la curva más cerrada entre
    // la muestra anterior y la siguiente.
    let caps: Vec<f64> = (0..=last)
        .map(|i| {
            let (a, b) = (s[i.saturating_sub(1)], s[(i + 1).min(last)]);
            let k = sharpest(path, &starts, a, b);
            let curve = if k > 0.0 {
                curve_speed(
                    1.0 / k,
                    settings.superelevation,
                    settings.friction,
                    settings.standard,
                )
            } else {
                f64::INFINITY
            };
            let capped = caps
                .iter()
                .filter(|&&(at, _)| at >= a - 1e-9 && at <= b + 1e-9)
                .fold(f64::INFINITY, |low, &(_, kmh)| low.min(kmh));
            curve.min(capped).min(settings.max_kmh)
        })
        .collect();

    // Las dos pasadas, en km/h: v² (km/h)² = 3,6² · v² (m/s)². Así una
    // velocidad que fija un límite queda igual al límite, sin redondeo.
    const KMH2: f64 = 3.6 * 3.6;
    let mut kmh = caps.clone();
    kmh[0] = kmh[0].min(settings.start_kmh);
    for i in 1..=last {
        let gain = 2.0 * settings.accel_ms2 * (s[i] - s[i - 1]) * KMH2;
        kmh[i] = kmh[i].min((kmh[i - 1] * kmh[i - 1] + gain).sqrt());
    }
    for i in (0..last).rev() {
        let gain = 2.0 * settings.decel_ms2 * (s[i + 1] - s[i]) * KMH2;
        kmh[i] = kmh[i].min((kmh[i + 1] * kmh[i + 1] + gain).sqrt());
    }

    let mut curve_limited: Vec<(f64, f64)> = Vec::new();
    let mut open = false;
    for i in 0..=last {
        let governs = caps[i] < settings.max_kmh && kmh[i] >= caps[i] - AT_LIMIT;
        match (governs, open) {
            (true, true) => {
                if let Some(range) = curve_limited.last_mut() {
                    range.1 = s[i];
                }
            }
            (true, false) => curve_limited.push((s[i], s[i])),
            _ => {}
        }
        open = governs;
    }
    let min_kmh = kmh.iter().copied().fold(f64::INFINITY, f64::min);
    let max_kmh = kmh.iter().copied().fold(0.0, f64::max);
    Ok(SpeedProfile {
        samples: s.into_iter().zip(kmh).collect(),
        min_kmh,
        max_kmh,
        curve_limited,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::Pose;
    use std::f64::consts::PI;

    const ORIGIN: Pose = Pose {
        x: 0.0,
        y: 0.0,
        heading: 0.0,
    };

    fn path(segments: Vec<Segment>) -> Path {
        Path {
            start: ORIGIN,
            segments,
        }
    }

    #[test]
    fn a_path_with_reverse_segments_is_refused() {
        let back = Segment::Reverse {
            rear_ratio: 0.0,
            length: 10.0,
            curvature: 0.0,
            wheelbase: 6.0,
            from_steer: 0.0,
            frame: None,
        };
        let forward = Segment::Straight { length: 20.0 };
        let settings = SpeedSettings::default();
        assert_eq!(
            speed_profile(&path(vec![forward, back]), &settings).unwrap_err(),
            REVERSE
        );
        // Forward only, it is computed as always.
        assert!(speed_profile(&path(vec![forward]), &settings).is_ok());
    }

    fn fixed(e: f64, f: f64) -> SpeedSettings {
        SpeedSettings {
            superelevation: e,
            friction: Some(f),
            ..SpeedSettings::default()
        }
    }

    #[test]
    fn a_long_straight_reaches_the_maximum_from_a_stop() {
        let settings = SpeedSettings {
            start_kmh: 0.0,
            ..SpeedSettings::default()
        };
        let p =
            speed_profile(&path(vec![Segment::Straight { length: 1000.0 }]), &settings).unwrap();
        assert_eq!(p.samples.first(), Some(&(0.0, 0.0)));
        assert_eq!(p.samples.last().unwrap().0, 1000.0);
        assert!((p.max_kmh - 50.0).abs() < 1e-9, "{}", p.max_kmh);
        assert_eq!(p.min_kmh, 0.0);
        assert!(p.curve_limited.is_empty(), "un recto no limita");
        // Llega a 50 km/h a v² / (2a) del inicio y la mantiene hasta el final.
        let reach = (50.0f64 / 3.6).powi(2) / (2.0 * 0.47);
        assert!(p.speed_at(reach - 1.0) < 50.0);
        assert!((p.speed_at(reach + 1.0) - 50.0).abs() < 1e-9);
        assert!((p.speed_at(1000.0) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn the_samples_are_every_half_metre_and_end_at_the_end() {
        let p = speed_profile(
            &path(vec![Segment::Straight { length: 10.2 }]),
            &SpeedSettings::default(),
        )
        .unwrap();
        let s: Vec<f64> = p.samples.iter().map(|x| x.0).collect();
        assert_eq!(s.len(), 22);
        assert_eq!(s[1], 0.5);
        assert_eq!(s[20], 10.0);
        assert_eq!(s[21], 10.2);
    }

    /// Recto, arco de radio `r` de media vuelta y recto.
    fn curve(r: f64) -> Path {
        path(vec![
            Segment::Straight { length: 300.0 },
            Segment::Arc {
                radius: r,
                sweep: PI,
            },
            Segment::Straight { length: 300.0 },
        ])
    }

    #[test]
    fn a_curve_of_radius_r_gives_the_root_of_127_r_e_plus_f() {
        let (r, e, f) = (40.0, 0.04, 0.15);
        let p = speed_profile(&curve(r), &fixed(e, f)).unwrap();
        let expected = (127.0 * r * (e + f)).sqrt();
        assert!(expected < 50.0);
        let middle = 300.0 + r * PI / 2.0;
        assert!((p.speed_at(middle) - expected).abs() < 1e-9);
        assert!((p.min_kmh - expected).abs() < 1e-9, "{}", p.min_kmh);
        assert_eq!(p.curve_limited.len(), 1, "{:?}", p.curve_limited);
        let (from, to) = p.curve_limited[0];
        // La curva manda en todo el arco y a lo más una muestra fuera de él.
        assert!((300.0 - STEP..=300.0).contains(&from), "{from}");
        assert!(
            (300.0 + r * PI..=300.0 + r * PI + STEP).contains(&to),
            "{to}"
        );
    }

    #[test]
    fn the_curve_limit_with_the_table_is_its_fixed_point() {
        for r in [10.0, 40.0, 120.0, 400.0, 2000.0] {
            for e in [-0.05, 0.0, 0.06] {
                let v = curve_speed(r, e, None, Standard::Mop);
                let f = table_friction(Standard::Mop, v).0;
                let back = (127.0 * r * (e + f)).sqrt();
                assert!((v - back).abs() < 1e-6, "R {r}, e {e}: {v} vs {back}");
            }
        }
        // Bajo 25 km/h la tabla da 0,31: coincide con la fricción fijada.
        let low = curve_speed(10.0, 0.0, None, Standard::Mop);
        assert!(
            (low - (127.0f64 * 10.0 * 0.31).sqrt()).abs() < 1e-6,
            "{low}"
        );
        let p = speed_profile(
            &curve(60.0),
            &SpeedSettings {
                max_kmh: 80.0,
                start_kmh: 80.0,
                ..SpeedSettings::default()
            },
        )
        .unwrap();
        let v = curve_speed(60.0, 0.0, None, Standard::Mop);
        assert!((p.speed_at(300.0 + 30.0 * PI) - v).abs() < 1e-9);
    }

    #[test]
    fn the_ramps_respect_the_acceleration_and_deceleration() {
        let settings = SpeedSettings {
            max_kmh: 70.0,
            start_kmh: 20.0,
            accel_ms2: 0.8,
            decel_ms2: 1.6,
            ..SpeedSettings::default()
        };
        let p = speed_profile(&curve(30.0), &settings).unwrap();
        assert_eq!(p.samples[0].1, 20.0);
        for w in p.samples.windows(2) {
            let ((s0, v0), (s1, v1)) = (w[0], w[1]);
            let (v0, v1) = (v0 / 3.6, v1 / 3.6);
            let a = (v1 * v1 - v0 * v0) / (2.0 * (s1 - s0));
            assert!(a <= 0.8 + 1e-9, "acelera {a} m/s² en {s0}");
            assert!(a >= -1.6 - 1e-9, "frena {a} m/s² en {s0}");
        }
        // Frena antes de la curva y la recorre a su límite.
        let limit = curve_speed(30.0, 0.0, None, Standard::Mop);
        assert!(p.speed_at(299.0) < 70.0);
        assert!((p.speed_at(300.0 + 15.0 * PI) - limit).abs() < 1e-9);
        assert!((p.max_kmh - 70.0).abs() < 1e-9);
    }

    #[test]
    fn the_speed_never_passes_the_limit_of_the_curve_between_samples() {
        // Un arco más corto que una muestra, entre dos rectos.
        let p = speed_profile(
            &path(vec![
                Segment::Straight { length: 100.25 },
                Segment::Arc {
                    radius: 20.0,
                    sweep: 0.01,
                },
                Segment::Straight { length: 100.0 },
            ]),
            &fixed(0.0, 0.2),
        )
        .unwrap();
        let limit = (127.0f64 * 20.0 * 0.2).sqrt();
        for s in [100.25, 100.3, 100.45] {
            assert!(p.speed_at(s) <= limit + 1e-9, "{s}: {}", p.speed_at(s));
        }
    }

    #[test]
    fn a_transition_takes_the_curvature_of_the_body() {
        let (wheelbase, length, to) = (6.0, 10.0, 0.5);
        let p = speed_profile(
            &path(vec![Segment::Transition {
                length,
                from_steer: 0.0,
                to_steer: to,
                wheelbase,
            }]),
            &fixed(0.0, 0.2),
        )
        .unwrap();
        let k = to.sin() / wheelbase;
        let limit = (127.0 / k * 0.2).sqrt();
        assert!((p.min_kmh - limit).abs() < 1e-9, "{} vs {limit}", p.min_kmh);
    }

    #[test]
    fn a_legacy_free_click_is_no_slower_than_its_arc() {
        // Un clic Libre con velocidad de los dibujos anteriores: recto,
        // transición que gira el volante hasta el del arco, arco, transición
        // de vuelta y recto. δ del arco: sen δ = L / R del eje delantero.
        let (wheelbase, r): (f64, f64) = (6.0, 25.0);
        let delta = (wheelbase / r).asin();
        let turn = |from_steer, to_steer| Segment::Transition {
            length: 4.0,
            from_steer,
            to_steer,
            wheelbase,
        };
        let legacy = path(vec![
            Segment::Straight { length: 200.0 },
            turn(0.0, delta),
            Segment::Arc {
                radius: r,
                sweep: 1.2,
            },
            turn(delta, 0.0),
            Segment::Straight { length: 200.0 },
        ]);
        for settings in [fixed(0.0, 0.2), SpeedSettings::default()] {
            let p = speed_profile(&legacy, &settings).unwrap();
            let arc = curve_speed(
                r,
                settings.superelevation,
                settings.friction,
                settings.standard,
            );
            assert!(arc < settings.max_kmh);
            assert!(
                (p.min_kmh - arc).abs() < 0.1,
                "{} vs {arc} ({settings:?})",
                p.min_kmh
            );
        }
    }

    /// Un contraperalte que la menor fricción de la 3.1-IC (0,069) no
    /// compensa deja recorrer la curva más despacio: allí la tabla da más
    /// fricción.
    #[test]
    fn a_counter_superelevation_with_the_table_slows_the_curve() {
        let settings = SpeedSettings {
            superelevation: -0.07,
            standard: Standard::Es31Ic,
            ..SpeedSettings::default()
        };
        let p = speed_profile(&curve(60.0), &settings).unwrap();
        let arc = curve_speed(60.0, -0.07, None, Standard::Es31Ic);
        assert!(arc > 0.0, "{arc}");
        assert!((p.min_kmh - arc).abs() < 1e-6, "{} vs {arc}", p.min_kmh);
        assert!(-0.07 + table_friction(Standard::Es31Ic, arc).0 > 0.0);
    }

    #[test]
    fn the_table_curve_speed_never_passes_its_limit() {
        for r in [8.0, 33.3, 150.0, 900.0] {
            let v = curve_speed(r, 0.02, None, Standard::Mop);
            let limit = (127.0 * r * (0.02 + table_friction(Standard::Mop, v).0)).sqrt();
            assert!(v <= limit, "R {r}: {v} > {limit}");
        }
    }

    #[test]
    fn a_start_over_a_curve_limit_starts_at_the_limit() {
        let p = speed_profile(
            &path(vec![Segment::Arc {
                radius: 15.0,
                sweep: 1.0,
            }]),
            &fixed(0.0, 0.2),
        )
        .unwrap();
        let limit = (127.0f64 * 15.0 * 0.2).sqrt();
        assert!((p.samples[0].1 - limit).abs() < 1e-9);
        assert!((p.max_kmh - limit).abs() < 1e-9);
        assert_eq!(p.curve_limited, vec![(0.0, 15.0)]);
    }

    #[test]
    fn invalid_settings_are_errors_not_panics() {
        let straight = path(vec![Segment::Straight { length: 50.0 }]);
        let base = SpeedSettings::default();
        for bad in [
            SpeedSettings {
                max_kmh: 0.0,
                ..base
            },
            SpeedSettings {
                max_kmh: f64::NAN,
                ..base
            },
            SpeedSettings {
                start_kmh: -1.0,
                ..base
            },
            SpeedSettings {
                start_kmh: 60.0,
                ..base
            },
            SpeedSettings {
                accel_ms2: 0.0,
                ..base
            },
            SpeedSettings {
                decel_ms2: -1.4,
                ..base
            },
            SpeedSettings {
                decel_ms2: f64::INFINITY,
                ..base
            },
            SpeedSettings {
                superelevation: f64::NAN,
                ..base
            },
            SpeedSettings {
                friction: Some(0.0),
                ..base
            },
        ] {
            assert_eq!(
                speed_profile(&straight, &bad),
                Err(INVALID_SETTINGS),
                "{bad:?}"
            );
        }
        assert_eq!(speed_profile(&straight, &fixed(-0.1, 0.05)), Err(NO_CURVE));
        assert_eq!(speed_profile(&path(Vec::new()), &base), Err(EMPTY_PATH));
        assert_eq!(
            speed_profile(
                &path(vec![Segment::Straight {
                    length: f64::INFINITY
                }]),
                &base
            ),
            Err(EMPTY_PATH)
        );
    }
}
