//! La trayectoria dentro del dibujo: un XRECORD por trayectoria con el JSON de
//! sus datos, troceado en entradas de texto.
use crate::draw::XDATA_APP;
use crate::profile::Profile;
use crate::template::Template;
use codec::objects::{XRecordEntry, XRecordValue};
use codec::xdata::XDataValue;
use codec::EntityType;
use ocs_plugin_api::host::HostApi;
use serde::{Deserialize, Serialize};
use steerline_engine::free::{FreeSteer, Reverse, Steering};
use steerline_engine::kinematics::UnitPose;
use steerline_engine::path::{Click, Pose};
use steerline_engine::simulation::{SimulationOptions, MISS_TOLERANCE_RANGE};
use steerline_engine::Vehicle;

/// Formato de las trayectorias guardadas. El 10 agrega los modelos 3D y la
/// altura de cada unidad; el 11, la dirección trasera de cada unidad
/// (`Unit::rear_steering`), con su modo o su ángulo; el 12, los modos de
/// dirección de la maquinaria (solo trasera, por deslizamiento y articulación
/// central, con la posición de su unión) y los ejes de una rueda central (vía
/// 0); el 13, los clics Libre que llegan en S hacia el clic siguiente
/// (`Steering::Waypoint`) y los arrastres que siguen al cursor
/// (`Steering::Track`); el 14, la dirección delantera con articulación del
/// bastidor (`RearSteering::ArticulatedFrontSteer`, la motoniveladora), con
/// su unión y el tope de su articulación; el 15, la planta de rectángulos de
/// cada unidad (`Unit::body`), con que el vehículo guardado barre su forma y
/// no el rectángulo de su largo por su ancho; el 16, la norma de la fricción
/// lateral de la simulación y del perfil (`Standard`), con cuya tabla se
/// calculan (sin ella, la del MOP); el 17, la tabla derivada del Sétra 2006
/// (`Standard::FrSetra2006`), que el formato 16 no conoce; el 18, las tablas
/// de Italia, de Japón y de Corea (`Standard::ItExtraurban`,
/// `Standard::ItUrban`, `Standard::JpKozorei` y `Standard::KrGujo`), que el
/// formato 17 no conoce; el 19, las tablas de China y de México
/// (`Standard::CnCjj37`, `Standard::MxNom004` y `Standard::MxSct2018`), que
/// el formato 18 no conoce; el 20, el punto donde se desengancha el remolque
/// (`Trajectory::uncoupled_at`), que el formato 19 dejaría caer: dibujaría
/// enganchada una trayectoria desenganchada; el 21, las tablas del Perú y de
/// Brasil (`Standard::PeDg2018` y `Standard::BrDner1999`), que el formato 20
/// no conoce; el 22, las dos tablas de Australia, la de Australia Occidental
/// y la de Austroads (`Standard::AuMrwa2026` y `Standard::AuAustroads2026`),
/// las de Suecia, Finlandia y Polonia (`Standard::SeVgu2024`,
/// `Standard::FiLo30` y `Standard::PlWrd24`), las de Noruega y Taiwán
/// (`Standard::NoV120` y `Standard::TwMotc2026`) y las de Dinamarca, Columbia
/// Británica, Kenia y el Paraguay (`Standard::DkVejregler2023`,
/// `Standard::CaBcMoti2019`, `Standard::KeRdm2025` y `Standard::PyMopc2019`),
/// la lanza telescópica de los remolques madereros (`RearSteering::Reach`) y los
/// ejes que giran con la articulación (`RearSteering::ByArticulation`), que el
/// formato 21 no conoce; el 23, los clics que siguen una línea del dibujo
/// (`Steering::Line`) y las tablas de fricción que siguen a la del Paraguay en
/// `Standard::ALL`, que el formato 22 no conoce. Un Steerline anterior rechaza
/// un formato más nuevo en vez de dejar caer esos campos o de tomar el registro
/// por dañado.
pub const FORMAT_VERSION: u32 = 23;

/// Las posturas `[x, y, rumbo]` de `units` como las simula el motor, o `None`
/// si no hay una por unidad de `vehicle` o alguna no es un número.
pub fn unit_poses(vehicle: &Vehicle, units: &[[f64; 3]]) -> Option<Vec<UnitPose>> {
    let ok = units.len() == vehicle.units.len() && units.iter().flatten().all(|v| v.is_finite());
    ok.then(|| {
        units
            .iter()
            .map(|&[x, y, heading]| UnitPose {
                axle: (x, y),
                heading,
            })
            .collect()
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trajectory {
    pub id: String,
    pub version: u32,
    pub vehicle: Vehicle,
    pub meters_per_unit: f64,
    pub start: Pose,
    pub clicks: Vec<Click>,
    /// Cómo se condujo cada clic; vacío (formato 1) es todo en arco.
    #[serde(default)]
    pub steering: Vec<Steering>,
    /// Qué pasos cierran un clic del usuario: los demás son puntos del rastro
    /// de un arrastre guardado arco por arco (`Steering::Follow`, de versiones
    /// anteriores; un clic arrastrado ahora es un solo paso
    /// `Steering::Pursuit` con su rastro en `trails`). Vacío (formatos 1 a 7, y
    /// las trayectorias sin esos pasos) es que todos lo cierran; si no, tiene
    /// un valor por clic.
    #[serde(default)]
    pub nodes: Vec<bool>,
    /// El rastro del cursor de cada clic arrastrado (`Steering::Pursuit`): los
    /// puntos por los que pasó el cursor antes del clic, en metros, a no menos
    /// del paso del rastro uno del otro y con no más de 2 km de largo, sin el
    /// punto de partida. Al resolver el paso, la persecución se rehace desde
    /// donde parte el vehículo (`pursuit::solve_planned`). Vacío (los formatos
    /// 1 a 8, y los registros sin clics arrastrados) es sin rastros; si no,
    /// tiene uno por clic, vacío en los pasos que no son `Pursuit`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trails: Vec<Vec<Click>>,
    /// Separación de los cuadros del vehículo que guardaban los dibujos
    /// antiguos. Ya no se usa (hay una silueta por clic): se lee sin
    /// comprobarla, para que esos dibujos sigan abriéndose, y no cambia nada.
    #[serde(default = "default_frame_every")]
    pub frame_every: f64,
    pub entities: Vec<u64>,
    /// Esquina inferior izquierda de la ficha del vehículo, en metros; los
    /// formatos 1 a 3 no la tienen.
    #[serde(default)]
    pub stamp: Option<Click>,
    /// La marca de una plantilla de giro: con ella, los clics son los de la
    /// plantilla y se dibujan sus rótulos. Los formatos 1 a 4 no la tienen.
    #[serde(default)]
    pub template: Option<Template>,
    /// Los ajustes con que se simuló la trayectoria (`STLN
    /// SIMULATE`): con ellos, se dibuja también su simulación. Su radio no
    /// cuenta. Los registros sin el campo (formatos 1 a 6, o sin simular)
    /// no tienen simulación.
    #[serde(default)]
    pub simulation: Option<FreeSteer>,
    /// Las opciones con que se simuló (el margen de alcance). Los registros
    /// sin el campo usan las de siempre. El margen se valida siempre, haya o no
    /// simulación.
    #[serde(default)]
    pub simulation_options: SimulationOptions,
    /// El perfil de velocidad de la trayectoria (`STLN PROFILE`): sus
    /// ajustes, la separación de sus marcas y el origen de su gráfico. Con
    /// él, se dibuja también el perfil. Los registros sin el campo no tienen
    /// perfil.
    #[serde(default)]
    pub profile: Option<Profile>,
    /// Cómo parte el vehículo, si no es alineado: una postura por unidad, de
    /// adelante hacia atrás, `[x, y, rumbo]` con el centro del eje trasero
    /// (m) y el rumbo de la carrocería (rad). Lo escribe «Continuar como
    /// nueva» para seguir donde otra trayectoria dejó al vehículo, con sus
    /// unidades giradas. Vacío (los formatos 1 a 8, y toda trayectoria que
    /// parte alineada) es alineado.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub initial_units: Vec<[f64; 3]>,
    /// Si la trayectoria lleva los modelos 3D del vehículo (`STLN 3D`),
    /// en las mismas posturas que las plantas. Los formatos 1 a 9 no los
    /// llevan. Desde el formato 10, que también guarda la altura de cada
    /// unidad (`Unit::height`): un Steerline de formato 9 dejaría caer los
    /// dos campos sin avisar, y así rechaza el registro por ser más nuevo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub model_3d: bool,
    /// El punto donde se desengancha el remolque (`STLN UNCOUPLE`): un índice
    /// de nodo, donde 0 es el comienzo de la trayectoria y k el final del
    /// clic k del usuario. Hasta ahí el vehículo va completo; desde ahí, solo
    /// el tractor sigue, y las unidades sueltas quedan estacionadas. Vacío es
    /// enganchado hasta el final. Existe desde el formato 20: un Steerline del
    /// formato 19 lo dejaría caer y dibujaría enganchada la trayectoria.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncoupled_at: Option<usize>,
}

/// La dirección δ con que parte un vehículo `vehicle` que está en `start`
/// (el rumbo es el del eje delantero) con las unidades `units`
/// (`Trajectory::initial_units`): el ángulo entre ese rumbo y la carrocería de
/// la primera unidad, sin pasar del tope delantero del modo de dirección
/// elegido (`Vehicle::front_steer_limit`). Sin posturas válidas
/// parte alineado: 0. Así el eje trasero queda donde dicen las posturas, y la
/// marcha atrás parte de él sin saltar.
pub fn start_steer(vehicle: &Vehicle, start: Pose, units: &[[f64; 3]]) -> f64 {
    let Some(poses) = unit_poses(vehicle, units) else {
        return 0.0;
    };
    let turn = std::f64::consts::TAU;
    let delta = (start.heading - poses[0].heading + turn / 2.0).rem_euclid(turn) - turn / 2.0;
    let lock = vehicle.front_steer_limit();
    delta.clamp(-lock, lock)
}

impl Trajectory {
    /// La dirección con que parte el vehículo (ver `start_steer`).
    pub fn start_steer(&self) -> f64 {
        start_steer(&self.vehicle, self.start, &self.initial_units)
    }

    /// Las posturas con que parte el vehículo (`initial_units`), o `None` si
    /// parte alineado: sin ellas, o si no son una por unidad del vehículo
    /// (por ejemplo, tras cambiar de vehículo) o no son números.
    pub fn initial_poses(&self) -> Option<Vec<UnitPose>> {
        unit_poses(&self.vehicle, &self.initial_units)
    }

    /// Cada clic con su modo de conducción (`Arc` si no hay lista).
    pub fn steps(&self) -> Vec<(Click, Steering)> {
        self.clicks
            .iter()
            .enumerate()
            .map(|(i, c)| (*c, self.steering.get(i).copied().unwrap_or_default()))
            .collect()
    }

    /// Reemplaza los clics y su modo de conducción. Con otros pasos, los nodos
    /// y los rastros ya no valen: todos los pasos pasan a ser clics del
    /// usuario, sin rastro. Para quitar pasos conservando los nodos y los
    /// rastros, `set_steps_dropping`. El punto de desenganche se queda si sigue
    /// habiendo ese clic: todos los pasos nuevos son clics del usuario.
    pub fn set_steps(&mut self, steps: Vec<(Click, Steering)>) {
        self.nodes.clear();
        self.trails.clear();
        (self.clicks, self.steering) = steps.into_iter().unzip();
        self.uncoupled_at = self.uncoupled_at.filter(|&k| k <= self.clicks.len());
    }

    /// El rastro del paso `i` (`trails`): vacío si no tiene.
    #[cfg(test)]
    pub fn trail(&self, i: usize) -> &[Click] {
        crate::geometry::trail_of(&self.trails, i)
    }

    /// Reemplaza los pasos por `steps`, que son los de la trayectoria menos los
    /// de índice `dropped` (los que ya no se alcanzan), y rehace los nodos: si
    /// el paso que cerraba un clic del usuario se quitó, el último paso de ese
    /// clic que queda lo cierra (el clic se acorta); si no queda ninguno, el
    /// clic desaparece. El último paso siempre es un nodo. Los pasos que quedan
    /// conservan su rastro. El punto de desenganche sigue en su clic: si ese
    /// clic desaparece, se pierde, y si desaparecen clics antes, retrocede.
    pub fn set_steps_dropping(&mut self, steps: Vec<(Click, Steering)>, dropped: &[usize]) {
        let kept = |i: &usize| !dropped.contains(i);
        // Qué clics del usuario desaparecen: todos sus pasos están en `dropped`.
        let mut gone = Vec::new();
        let mut first = 0;
        for end in self.node_ends() {
            gone.push((first..=end).all(|i| dropped.contains(&i)));
            first = end + 1;
        }
        let uncoupled_at = self.uncoupled_at.and_then(|k| {
            if k == 0 {
                Some(0)
            } else if k > gone.len() || gone[k - 1] {
                None
            } else {
                Some(k - gone[..k - 1].iter().filter(|&&g| g).count())
            }
        });
        let trails: Vec<Vec<Click>> = std::mem::take(&mut self.trails)
            .into_iter()
            .enumerate()
            .filter(|(i, _)| kept(i))
            .map(|(_, trail)| trail)
            .collect();
        let nodes = if self.nodes.is_empty() {
            Vec::new()
        } else {
            let mut nodes = Vec::new();
            let mut from = 0;
            for end in self.node_ends() {
                let survivors = (from..=end).filter(kept).count();
                nodes.extend((0..survivors).map(|j| j + 1 == survivors));
                from = end + 1;
            }
            nodes.extend((from..self.clicks.len()).filter(kept).map(|_| false));
            nodes
        };
        self.set_steps(steps);
        self.nodes = nodes;
        self.trails = trails;
        self.uncoupled_at = uncoupled_at;
    }

    /// El número (desde 1) del clic del usuario al que pertenece el paso `step`.
    pub fn click_number(&self, step: usize) -> usize {
        self.node_ends().partition_point(|&end| end < step) + 1
    }

    /// Índices de los pasos que cierran un clic del usuario, en su orden; todos
    /// si `nodes` está vacío.
    pub fn node_ends(&self) -> Vec<usize> {
        if self.nodes.is_empty() {
            (0..self.clicks.len()).collect()
        } else {
            (0..self.clicks.len())
                .filter(|&i| self.nodes.get(i).copied().unwrap_or(true))
                .collect()
        }
    }

    /// Los pasos que cierran un clic del usuario.
    #[cfg(test)]
    pub fn node_steps(&self) -> Vec<(Click, Steering)> {
        let steps = self.steps();
        self.node_ends().into_iter().map(|i| steps[i]).collect()
    }

    /// Si algún paso se conduce en marcha atrás.
    pub fn has_reverse(&self) -> bool {
        self.steering.iter().any(Steering::is_reverse)
    }

    /// Quita los pasos desde el índice `len` (y sus nodos).
    pub fn truncate_steps(&mut self, len: usize) {
        self.clicks.truncate(len);
        self.steering.truncate(len);
        self.nodes.truncate(len);
        self.trails.truncate(len);
        let clicks = self.node_ends().len();
        self.uncoupled_at = self.uncoupled_at.filter(|&k| k <= clicks);
    }
}

/// Lo que `save`, `load` y `new_id` usan del anfitrión.
pub trait XRecordStore {
    fn create(
        &mut self,
        path: &[&str],
        name: &str,
        entries: Vec<XRecordEntry>,
    ) -> Result<(), String>;
    fn read(&self, path: &[&str], name: &str) -> Result<Vec<XRecordEntry>, String>;
    fn update(
        &mut self,
        path: &[&str],
        name: &str,
        entries: Vec<XRecordEntry>,
    ) -> Result<(), String>;
    /// Nombres de los registros del diccionario `path`.
    fn list(&self, path: &[&str]) -> Result<Vec<String>, String>;
    fn delete(&mut self, path: &[&str], name: &str) -> Result<(), String>;
}

/// Diccionario del dibujo donde viven las trayectorias.
const DICTIONARY: [&str; 2] = ["STEERLINE", "TRAJECTORIES"];
/// Código de grupo del texto de cada entrada.
const TEXT_CODE: i32 = 1;
/// Bytes de JSON por entrada.
const CHUNK_BYTES: usize = 250;

impl XRecordStore for dyn HostApi + '_ {
    fn create(
        &mut self,
        path: &[&str],
        name: &str,
        entries: Vec<XRecordEntry>,
    ) -> Result<(), String> {
        self.create_xrecord(path, name, entries).map(|_| ())
    }
    fn read(&self, path: &[&str], name: &str) -> Result<Vec<XRecordEntry>, String> {
        self.read_xrecord(path, name)
    }
    fn update(
        &mut self,
        path: &[&str],
        name: &str,
        entries: Vec<XRecordEntry>,
    ) -> Result<(), String> {
        self.update_xrecord(path, name, entries).map(|_| ())
    }
    fn list(&self, path: &[&str]) -> Result<Vec<String>, String> {
        self.list_xrecords(path)
    }
    fn delete(&mut self, path: &[&str], name: &str) -> Result<(), String> {
        self.delete_xrecord(path, name).map(|_| ())
    }
}

/// El JSON de `t` en entradas de texto de a lo más 250 bytes, cortadas
/// siempre en el límite de un carácter.
pub fn encode(t: &Trajectory) -> Vec<XRecordEntry> {
    // Estructuras de datos propias, sin claves no textuales ni NaN: no falla.
    let json = serde_json::to_string(t).expect("la trayectoria siempre se serializa");
    let mut entries = Vec::new();
    let mut rest = json.as_str();
    while !rest.is_empty() {
        let mut end = CHUNK_BYTES.min(rest.len());
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (chunk, tail) = rest.split_at(end);
        entries.push(XRecordEntry::string(TEXT_CODE, chunk));
        rest = tail;
    }
    entries
}

/// Inversa de `encode`. Una versión posterior a la que conoce este Steerline
/// se rechaza antes de interpretar el resto de los datos.
pub fn decode(entries: &[XRecordEntry]) -> Result<Trajectory, String> {
    let mut json = String::new();
    for entry in entries {
        match &entry.value {
            XRecordValue::String(text) if entry.code == TEXT_CODE => json.push_str(text),
            _ => return Err(tr!("store", "unknown-format")),
        }
    }
    let value: serde_json::Value = serde_json::from_str(&json).map_err(|e| damaged(&e))?;
    let version = value.get("version").and_then(serde_json::Value::as_u64);
    match version {
        Some(v) if v > u64::from(FORMAT_VERSION) => Err(tr!(
            "store",
            "newer",
            version = v.to_string(),
            known = FORMAT_VERSION.to_string()
        )),
        Some(_) => serde_json::from_value(value)
            .map_err(|e| damaged(&e))
            .and_then(checked),
        None => Err(tr!("store", "no-version")),
    }
}

/// Por qué no se pudo leer el texto guardado, para el usuario (no el error
/// del lector de JSON).
fn damaged(e: &serde_json::Error) -> String {
    let why = match e.classify() {
        serde_json::error::Category::Data => tr!("record", "missing-data"),
        _ => tr!("record", "cut-or-invalid"),
    };
    tr!("store", "damaged", why = why)
}

fn default_frame_every() -> f64 {
    crate::drive::DEFAULT_FRAME_EVERY
}

/// `t` si sus números sirven para calcularla: escala y separación de los
/// cuadros positivas y finitas, y punto inicial y clics finitos.
fn checked(t: Trajectory) -> Result<Trajectory, String> {
    let problem = if !(t.meters_per_unit.is_finite() && t.meters_per_unit > 0.0) {
        Some(tr!("store", "bad-scale"))
    } else if !(t.start.x.is_finite() && t.start.y.is_finite() && t.start.heading.is_finite()) {
        Some(tr!("store", "bad-start"))
    } else if !t.steering.is_empty() && t.steering.len() != t.clicks.len() {
        Some(tr!(
            "store",
            "steering-count",
            modes = t.steering.len(),
            points = t.clicks.len()
        ))
    } else if !t.nodes.is_empty() && t.nodes.len() != t.clicks.len() {
        Some(tr!(
            "store",
            "node-count",
            marks = t.nodes.len(),
            points = t.clicks.len()
        ))
    } else if !t.initial_units.is_empty() && unit_poses(&t.vehicle, &t.initial_units).is_none() {
        Some(tr!(
            "store",
            "initial-units",
            poses = t.initial_units.len(),
            units = t.vehicle.units.len()
        ))
    } else if !t.trails.is_empty() && t.trails.len() != t.clicks.len() {
        Some(tr!(
            "store",
            "trail-count",
            trails = t.trails.len(),
            points = t.clicks.len()
        ))
    } else if let Some(i) = t
        .trails
        .iter()
        .zip(t.steps())
        .position(|(trail, (_, s))| !trail.is_empty() && !is_pursuit(&s))
    {
        Some(tr!("store", "trail-not-dragged", point = (i + 1)))
    } else if let Some(i) = t
        .trails
        .iter()
        .zip(&t.steering)
        .position(|(trail, steering)| {
            let finite = trail.iter().all(|c| c.x.is_finite() && c.y.is_finite());
            let long: f64 = trail
                .windows(2)
                .map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y))
                .sum();
            let most = match steering {
                Steering::Line => 1000.0 * crate::follow::MAX_KM + 100.0,
                _ => crate::geometry::MAX_CLICK_TRAVEL,
            };
            !(finite && long <= most)
        })
    {
        Some(tr!("store", "bad-trail", point = (i + 1)))
    } else if t.nodes.last() == Some(&false) {
        Some(tr!("store", "open-last-click"))
    } else if let Some(i) = t
        .clicks
        .iter()
        .position(|c| !(c.x.is_finite() && c.y.is_finite()))
    {
        Some(tr!("store", "bad-point", point = (i + 1)))
    } else {
        t.steering.iter().enumerate().find_map(|(i, s)| match s {
            Steering::Free(f) if !free_is_valid(f) => {
                Some(tr!("store", "bad-free-steering", point = (i + 1)))
            }
            Steering::FixedArc { radius: Some(r) }
            | Steering::Geometric { radius: Some(r) }
            | Steering::Follow { radius: Some(r) }
            | Steering::Pursuit { radius: Some(r) }
            | Steering::Waypoint { radius: Some(r) }
            | Steering::Track { radius: Some(r) }
            | Steering::Reverse(Reverse::FixedArc { radius: Some(r) })
            | Steering::Reverse(Reverse::Follow { radius: Some(r) })
            | Steering::Reverse(Reverse::Pursuit { radius: Some(r) })
                if !(r.is_finite() && *r > 0.0) =>
            {
                Some(tr!("store", "bad-arc-radius", point = (i + 1)))
            }
            _ => None,
        })
    };
    let problem = problem.or_else(|| {
        t.simulation
            .filter(|s| !simulation_is_valid(s))
            .map(|_| tr!("store", "bad-simulation"))
    });
    let problem = problem.or_else(|| {
        let (low, high) = MISS_TOLERANCE_RANGE;
        let m = t.simulation_options.miss_tolerance;
        // Holgura de redondeo en los bordes del rango del cuadro.
        (!(m.is_finite() && m >= low - 1e-9 && m <= high + 1e-9)).then(|| {
            tr!(
                "store",
                "bad-miss-tolerance",
                low = crate::i18n::shortest(low),
                high = crate::i18n::shortest(high)
            )
        })
    });
    // La copia del vehículo guardada en el dibujo se valida de nuevo al abrirla.
    let problem = problem.or_else(|| {
        (t.version < 11
            && t.vehicle
                .units
                .iter()
                .any(|unit| unit.rear_steering.is_some()))
        .then(|| tr!("store", "rear-steering-format"))
    });
    let problem = problem.or_else(|| {
        (t.version < 12 && needs_format_12(&t.vehicle)).then(|| tr!("store", "format-12"))
    });
    let problem = problem.or_else(|| {
        (t.version < 13 && t.steering.iter().any(needs_format_13))
            .then(|| tr!("store", "format-13"))
    });
    let problem = problem.or_else(|| {
        (t.version < 14 && needs_format_14(&t.vehicle)).then(|| tr!("store", "format-14"))
    });
    let problem = problem.or_else(|| {
        (t.version < 15 && needs_format_15(&t.vehicle)).then(|| tr!("store", "format-15"))
    });
    let problem = problem.or_else(|| {
        (t.version < 22 && needs_format_22(&t.vehicle)).then(|| tr!("store", "format-22"))
    });
    let problem = problem.or_else(|| {
        (t.version < 23 && t.steering.contains(&Steering::Line)).then(|| tr!("store", "format-23"))
    });
    let problem = problem.or_else(|| {
        let k = t.uncoupled_at?;
        if t.version < 20 {
            Some(tr!("store", "format-20"))
        } else if t.vehicle.units.len() < 2 {
            Some(tr!("store", "uncoupled-rigid"))
        } else {
            let last = t.node_ends().len();
            (k > last).then(|| tr!("store", "bad-uncoupling", point = k, last = last))
        }
    });
    let problem = problem.or_else(|| {
        t.vehicle
            .validate()
            .err()
            .map(|e| crate::engine_text::vehicle_error(&e))
    });
    let problem = problem.or_else(|| t.template.as_ref().and_then(Template::problem));
    let problem = problem.or_else(|| {
        t.profile
            .as_ref()
            .and_then(crate::profile::problem)
            .map(|why| tr!("store", "bad-profile", why = why))
    });
    match problem {
        Some(problem) => Err(tr!(
            "store",
            "path-damaged",
            path = t.id.as_str(),
            problem = problem
        )),
        None => Ok(t),
    }
}

/// Si `vehicle` usa lo que trajo el formato 12: la dirección solo trasera,
/// por deslizamiento o de articulación central, o un eje de vía 0 (una rueda
/// central). Un Steerline de formato 11 no sabe leerlo.
fn needs_format_12(vehicle: &Vehicle) -> bool {
    use steerline_engine::RearSteering;
    vehicle.units.iter().any(|unit| {
        let machinery = matches!(
            unit.rear_steering,
            Some(
                RearSteering::RearOnly
                    | RearSteering::SkidSteer
                    | RearSteering::ArticulatedSymmetric { .. }
            )
        );
        let centre_wheel = unit
            .steer_axle
            .iter()
            .chain(std::iter::once(&unit.rear_axle))
            .any(|axle| axle.track == 0.0);
        machinery || centre_wheel
    })
}

/// Si el paso `s` es de lo que trajo el formato 13: un clic Libre sin
/// arrastre (entonces llegaba en S hacia el siguiente; ahora gira detenido),
/// o un arrastre que sigue al cursor. Un Steerline de formato 12 no sabe
/// leerlo.
fn needs_format_13(s: &Steering) -> bool {
    matches!(s, Steering::Waypoint { .. } | Steering::Track { .. })
}

/// Si `vehicle` usa lo que trajo el formato 14: la dirección delantera con
/// articulación del bastidor. Un Steerline de formato 13 no sabe leerla.
fn needs_format_14(vehicle: &Vehicle) -> bool {
    use steerline_engine::RearSteering;
    vehicle.units.iter().any(|unit| {
        matches!(
            unit.rear_steering,
            Some(RearSteering::ArticulatedFrontSteer { .. })
        )
    })
}

/// Si `vehicle` usa lo que trajo el formato 15: una unidad con planta de
/// rectángulos (`Unit::body`). Un Steerline de formato 14 la dejaría caer y
/// barrería el rectángulo entero.
fn needs_format_15(vehicle: &Vehicle) -> bool {
    vehicle.units.iter().any(|unit| !unit.body.is_empty())
}

/// Si `vehicle` usa lo que trajo el formato 22: la carga de una lanza
/// telescópica o los ejes que giran con la articulación. Un Steerline de
/// formato 21 no sabe leerlos.
fn needs_format_22(vehicle: &Vehicle) -> bool {
    use steerline_engine::RearSteering;
    vehicle.units.iter().any(|unit| {
        matches!(
            unit.rear_steering,
            Some(RearSteering::ByArticulation { .. } | RearSteering::Reach { .. })
        )
    })
}

/// Si `s` es un clic arrastrado, que se resuelve con su rastro.
fn is_pursuit(s: &Steering) -> bool {
    matches!(
        s,
        Steering::Pursuit { .. }
            | Steering::Track { .. }
            | Steering::Line
            | Steering::Reverse(Reverse::Pursuit { .. })
    )
}

/// Radio (si lo hay), velocidad y tiempo de tope a tope finitos y positivos,
/// fricción fijada (si la hay) y peralte dentro de los rangos del cuadro Volante.
fn free_is_valid(f: &FreeSteer) -> bool {
    use crate::steering::{FRICTION_RANGE, SUPERELEVATION_RANGE};
    let positive = |x: f64| x.is_finite() && x > 0.0;
    // Holgura de redondeo: el cuadro guarda el peralte en % entre 100.
    let within = |x: f64, (low, high): (f64, f64), scale: f64| {
        x.is_finite() && x >= low / scale - 1e-9 && x <= high / scale + 1e-9
    };
    f.radius.is_none_or(positive)
        && f.friction.is_none_or(|x| within(x, FRICTION_RANGE, 1.0))
        && within(f.superelevation, SUPERELEVATION_RANGE, 100.0)
        && positive(f.speed_kmh)
        && positive(f.lock_to_lock_s)
}

/// Los ajustes de una simulación como los acepta el cuadro «Simular»:
/// como `free_is_valid` y, además, peralte más fricción (la fijada o la de
/// la tabla) mayor que cero.
fn simulation_is_valid(f: &FreeSteer) -> bool {
    let friction = f.friction.unwrap_or_else(|| {
        steerline_engine::side_friction::table_friction(f.standard, f.speed_kmh).0
    });
    free_is_valid(f) && f.superelevation + friction > 0.0
}

/// Guarda `t` en el dibujo (crea el diccionario si falta): crea su registro,
/// o reemplaza el que ya tiene ese id.
pub fn save<S: XRecordStore + ?Sized>(store: &mut S, t: &Trajectory) -> Result<(), String> {
    let entries = encode(t);
    if store.read(&DICTIONARY, &t.id).is_ok() {
        store.update(&DICTIONARY, &t.id, entries)
    } else {
        store.create(&DICTIONARY, &t.id, entries)
    }
}

/// La trayectoria guardada como `id`. Un registro cuyo contenido dice ser
/// otra trayectoria se rechaza.
pub fn load<S: XRecordStore + ?Sized>(store: &S, id: &str) -> Result<Trajectory, String> {
    let t = decode(&store.read(&DICTIONARY, id)?)?;
    if t.id != id {
        return Err(tr!(
            "store",
            "other-path",
            record = id,
            path = t.id.as_str()
        ));
    }
    Ok(t)
}

/// Los ids de las trayectorias guardadas en el dibujo (ninguno si no tiene
/// el diccionario).
pub fn ids<S: XRecordStore + ?Sized>(store: &S) -> Vec<String> {
    store.list(&DICTIONARY).unwrap_or_default()
}

/// Quita del dibujo el registro de la trayectoria `id`.
pub fn remove<S: XRecordStore + ?Sized>(store: &mut S, id: &str) -> Result<(), String> {
    store.delete(&DICTIONARY, id)
}

/// Letras del id después de la «T».
const ID_LETTERS: usize = 8;

/// Un id de trayectoria nuevo que el dibujo no usa: «T» y 8 letras
/// mayúsculas o dígitos al azar (36⁸ ≈ 2,8 · 10¹² posibles). Al azar y no
/// «T1», «T2»…, para que una entidad pegada desde otro dibujo no lleve el id
/// de una trayectoria distinta de este.
pub fn new_id<S: XRecordStore + ?Sized>(store: &S) -> String {
    new_id_from(store, random_id)
}

/// «T» y `ID_LETTERS` letras o dígitos a partir de un número al azar: la
/// semilla al azar de `RandomState`, la hora, el proceso y un contador.
fn random_id() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    hasher.write_u128(now);
    hasher.write_u32(std::process::id());
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    let mut n = hasher.finish();
    let digits = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut id = String::from("T");
    for _ in 0..ID_LETTERS {
        id.push(char::from(digits[(n % 36) as usize]));
        n /= 36;
    }
    id
}

/// El primer id de `candidates` que el dibujo no usa (los nombres de
/// registro no distinguen mayúsculas).
fn new_id_from<S: XRecordStore + ?Sized>(
    store: &S,
    mut candidates: impl FnMut() -> String,
) -> String {
    let used: Vec<String> = store
        .list(&DICTIONARY)
        .unwrap_or_default()
        .iter()
        .map(|name| name.to_uppercase())
        .collect();
    loop {
        let id = candidates();
        if !used.contains(&id.to_uppercase()) {
            return id;
        }
    }
}

/// Id de la trayectoria a la que pertenece `entity`, según su XDATA
/// `STEERLINE`.
pub fn id_of(entity: &EntityType) -> Option<String> {
    let record = entity.common().extended_data.get_record(XDATA_APP)?;
    record.values.iter().find_map(|v| match v {
        XDataValue::String(id) => Some(id.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;
    use crate::template::Side;
    use codec::entities::{LwPolyline, LwVertex};
    use codec::tables::AppId;
    use codec::types::Vector2;
    use codec::xdata::{ExtendedDataRecord, XDataValue};
    use codec::Document;
    use std::collections::HashMap;
    use steerline_engine::free::FreeSteer;

    /// Almacén en memoria.
    #[derive(Default)]
    struct Memory {
        records: HashMap<String, Vec<XRecordEntry>>,
        creates: usize,
        updates: usize,
    }

    impl XRecordStore for Memory {
        fn create(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<XRecordEntry>,
        ) -> Result<(), String> {
            assert_eq!(path, ["STEERLINE", "TRAJECTORIES"]);
            if self.records.contains_key(name) {
                return Err("ya existe".into());
            }
            self.creates += 1;
            self.records.insert(name.into(), entries);
            Ok(())
        }
        fn read(&self, path: &[&str], name: &str) -> Result<Vec<XRecordEntry>, String> {
            assert_eq!(path, ["STEERLINE", "TRAJECTORIES"]);
            self.records
                .get(name)
                .cloned()
                .ok_or_else(|| "no existe".into())
        }
        fn update(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<XRecordEntry>,
        ) -> Result<(), String> {
            assert_eq!(path, ["STEERLINE", "TRAJECTORIES"]);
            self.updates += 1;
            self.records.insert(name.into(), entries);
            Ok(())
        }
        fn list(&self, path: &[&str]) -> Result<Vec<String>, String> {
            assert_eq!(path, ["STEERLINE", "TRAJECTORIES"]);
            Ok(self.records.keys().cloned().collect())
        }
        fn delete(&mut self, path: &[&str], name: &str) -> Result<(), String> {
            assert_eq!(path, ["STEERLINE", "TRAJECTORIES"]);
            self.records
                .remove(name)
                .map(|_| ())
                .ok_or_else(|| "no existe".into())
        }
    }

    fn trajectory(id: &str, clicks: usize) -> Trajectory {
        let vehicle = steerline_engine::library::builtin().remove(0);
        Trajectory {
            id: id.into(),
            version: FORMAT_VERSION,
            vehicle,
            meters_per_unit: 0.001,
            start: Pose {
                x: 1.5,
                y: -2.25,
                heading: 0.1 + 0.2,
            },
            clicks: (0..clicks)
                .map(|i| Click {
                    x: i as f64 * 1.1 / 3.0,
                    y: (i as f64).sin() * 7.0,
                })
                .collect(),
            frame_every: 2.0,
            steering: Vec::new(),
            nodes: Vec::new(),
            entities: (0..clicks as u64).map(|i| 0x1000 + i).collect(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
        }
    }

    /// What d7b2020's `store::encode` writes (format 1: no `steering`), for a
    /// 3-click trajectory of the library vehicle `redevu-auto-468`.
    const FORMAT_1_JSON: &str = r##"{"id":"T1","version":1,"vehicle":{"id":"redevu-auto-468","name":"Automóvil 4,68 m (REDEVU)","class":"automóvil","units":[{"length":4.68,"width":1.75,"front_overhang":1.0,"rear_overhang":1.07,"corner_chamfer":0.0,"steer_axle":{"position":1.0,"track":1.45,"tyre_width":0.3},"rear_axle":{"position":3.61,"track":1.45,"tyre_width":0.3},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.39790206455826327,"max_articulation":null,"sources":[{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m, largo 4,68 m, voladizo delantero 1,00 m, entre ejes 2,61 m; vehículo de diseño de automóvil de Nueva Zelanda (90-CAR)","variant":"Standard","fields":["length","width","front_overhang","wheelbase"],"derived":null},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29","variant":"Standard","fields":["rear_overhang"],"derived":"Largo − voladizo delantero − entre ejes = 4,68 − 1,00 − 2,61 = 1,070 m"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m; la lámina no da vías ni neumáticos","variant":"Standard","fields":["track","tyre_width"],"derived":"Supuesto del complemento, del lado seguro: la lámina no da vías ni neumáticos, así que el borde exterior de cada rueda se pone en el costado de la carrocería (vía + ancho de neumático = ancho), con un neumático de 0,30 m: vía = 1,75 − 0,30 = 1,450 m. Así las trazas de las ruedas quedan iguales o por fuera de las reales"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29; radio mínimo de la rueda delantera exterior 7,55 m (rótulo «7,55 min» sobre la trayectoria de las ruedas delanteras)","variant":"Standard","fields":["max_steer"],"derived":"La lámina no da el ángulo de dirección. Se deriva de su radio mínimo de la rueda delantera exterior R, para que a giro máximo el borde exterior de esa rueda pase justo por él: el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 7,55 m, L = 2,61 m (entre ejes) y d = 0,875 m (del centro del eje al borde exterior del neumático, en el costado de la carrocería), que da 22,798°"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: la lámina dibuja la carrocería en planta como un rectángulo","variant":"Standard","fields":["corner_chamfer"],"derived":"Supuesto del complemento: esquinas vivas (chaflán 0), como las dibuja la lámina; es la forma más ancha de la carrocería"}]},"meters_per_unit":1.0,"start":{"x":0.0,"y":0.0,"heading":0.0},"clicks":[{"x":10.0,"y":0.0},{"x":20.0,"y":5.0},{"x":25.0,"y":15.0}],"frame_every":2.0,"entities":[4096,4097]}"##;

    #[test]
    fn the_start_steer_stops_at_the_front_lock_of_the_active_mode() {
        use steerline_engine::RearSteering;
        let mut crane = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-grua-tadano-gr-500exl")
            .unwrap();
        crane.units[0].rear_steering = Some(RearSteering::CounterPhase {
            front_lock: 0.35,
            rear_lock: 0.3,
            enabled: true,
        });
        assert!(crane.max_steer > 0.35);
        // The body turned 0,5 rad to the right of the front axle's heading.
        let start = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        let units = [[-crane.wheelbase(), 0.0, -0.5]];
        assert_eq!(
            start_steer(&crane, start, &units),
            crane.front_steer_limit()
        );
    }

    #[test]
    fn rear_steering_round_trips_with_the_vehicle_and_rejects_an_invalid_bogie() {
        use steerline_engine::RearSteering;
        let mut t = trajectory("T-4WS", 1);
        t.vehicle = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        t.vehicle.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.5,
            angle: -0.25,
        });
        let opened = decode(&encode(&t)).unwrap();
        assert_eq!(opened.vehicle.units[1].manual_rear_steer(), -0.25);
        t.vehicle.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.5,
            angle: 0.75,
        });
        assert!(decode(&encode(&t)).is_err());
        // Written by a format-10 build, which has no rear steering, the same
        // record would be damaged: a format-10 build refuses format 11.
        t.vehicle.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.5,
            angle: 0.25,
        });
        t.version = 10;
        let refused = decode(&encode(&t)).unwrap_err();
        assert!(refused.contains("formato 11"), "{refused}");
        t.vehicle.units[1].rear_steering = None;
        t.version = 9;
        let old = decode(&encode(&t)).unwrap();
        assert!(old
            .vehicle
            .units
            .iter()
            .all(|unit| unit.rear_steering.is_none()));
    }

    #[test]
    fn a_format_1_record_opens_with_every_click_as_arc() {
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_1_JSON)]).unwrap();
        assert_eq!(t.version, 1);
        assert_eq!(t.clicks.len(), 3);
        assert!(t.steering.is_empty());
        let steps = t.steps();
        assert_eq!(steps.len(), 3);
        assert!(steps.iter().all(|(_, s)| *s == Steering::Arc));
        assert_eq!(steps[1].0, Click { x: 20.0, y: 5.0 });
    }

    #[test]
    fn format_3_round_trips_superelevation_and_friction() {
        let mut t = trajectory("T-14", 0);
        let free = Steering::Free(FreeSteer {
            radius: Some(15.0),
            speed_kmh: 10.0,
            lock_to_lock_s: 4.0,
            superelevation: 0.06,
            friction: Some(0.15),
            standard: steerline_engine::side_friction::Standard::Mop,
        });
        let table = Steering::Free(FreeSteer {
            superelevation: -0.02,
            ..FreeSteer::default()
        });
        t.set_steps(vec![
            (Click { x: 1.0, y: 2.0 }, Steering::Arc),
            (Click { x: 5.0, y: 3.0 }, free),
            (Click { x: 9.0, y: 3.0 }, table),
        ]);
        assert_eq!(FORMAT_VERSION, 23);
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.steering, vec![Steering::Arc, free, table]);
        assert_eq!(back.steps()[1], (Click { x: 5.0, y: 3.0 }, free));
    }

    /// What 93223f0's `store::encode` writes (format 2: free clicks without
    /// `superelevation` or `friction`), for a 3-click trajectory of the library
    /// vehicle `redevu-auto-468` with clicks Arc, Free, Free. Produced by
    /// running that commit once and printing `serde_json::to_string`.
    const FORMAT_2_JSON: &str = r##"{"id":"T2","version":2,"vehicle":{"id":"redevu-auto-468","name":"Automóvil 4,68 m (REDEVU)","class":"automóvil","units":[{"length":4.68,"width":1.75,"front_overhang":1.0,"rear_overhang":1.07,"corner_chamfer":0.0,"steer_axle":{"position":1.0,"track":1.45,"tyre_width":0.3},"rear_axle":{"position":3.61,"track":1.45,"tyre_width":0.3},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.39790206455826327,"max_articulation":null,"sources":[{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m, largo 4,68 m, voladizo delantero 1,00 m, entre ejes 2,61 m; vehículo de diseño de automóvil de Nueva Zelanda (90-CAR)","variant":"Standard","fields":["length","width","front_overhang","wheelbase"],"derived":null},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29","variant":"Standard","fields":["rear_overhang"],"derived":"Largo − voladizo delantero − entre ejes = 4,68 − 1,00 − 2,61 = 1,070 m"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m; la lámina no da vías ni neumáticos","variant":"Standard","fields":["track","tyre_width"],"derived":"Supuesto del complemento, del lado seguro: la lámina no da vías ni neumáticos, así que el borde exterior de cada rueda se pone en el costado de la carrocería (vía + ancho de neumático = ancho), con un neumático de 0,30 m: vía = 1,75 − 0,30 = 1,450 m. Así las trazas de las ruedas quedan iguales o por fuera de las reales"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29; radio mínimo de la rueda delantera exterior 7,55 m (rótulo «7,55 min» sobre la trayectoria de las ruedas delanteras)","variant":"Standard","fields":["max_steer"],"derived":"La lámina no da el ángulo de dirección. Se deriva de su radio mínimo de la rueda delantera exterior R, para que a giro máximo el borde exterior de esa rueda pase justo por él: el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 7,55 m, L = 2,61 m (entre ejes) y d = 0,875 m (del centro del eje al borde exterior del neumático, en el costado de la carrocería), que da 22,798°"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: la lámina dibuja la carrocería en planta como un rectángulo","variant":"Standard","fields":["corner_chamfer"],"derived":"Supuesto del complemento: esquinas vivas (chaflán 0), como las dibuja la lámina; es la forma más ancha de la carrocería"}]},"meters_per_unit":1.0,"start":{"x":0.0,"y":0.0,"heading":0.0},"clicks":[{"x":10.0,"y":0.0},{"x":20.0,"y":5.0},{"x":25.0,"y":15.0}],"steering":["Arc",{"Free":{"radius":null,"speed_kmh":5.0,"lock_to_lock_s":6.0}},{"Free":{"radius":null,"speed_kmh":5.0,"lock_to_lock_s":6.0}}],"frame_every":2.0,"entities":[4096,4097]}"##;

    /// What b0009c8's `store::encode` writes (format 3: no `stamp`), for a
    /// 3-click trajectory of the library vehicle `redevu-auto-468` with clicks
    /// Arc, Free (radius 15, 10 km/h, 4 s, 6 % superelevation, friction 0,15),
    /// Free (defaults). Produced by running that commit once and printing
    /// `serde_json::to_string`.
    const FORMAT_3_JSON: &str = r##"{"id":"T3","version":3,"vehicle":{"id":"redevu-auto-468","name":"Automóvil 4,68 m (REDEVU)","class":"automóvil","units":[{"length":4.68,"width":1.75,"front_overhang":1.0,"rear_overhang":1.07,"corner_chamfer":0.0,"steer_axle":{"position":1.0,"track":1.45,"tyre_width":0.3},"rear_axle":{"position":3.61,"track":1.45,"tyre_width":0.3},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.39790206455826327,"max_articulation":null,"sources":[{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m, largo 4,68 m, voladizo delantero 1,00 m, entre ejes 2,61 m; vehículo de diseño de automóvil de Nueva Zelanda (90-CAR)","variant":"Standard","fields":["length","width","front_overhang","wheelbase"],"derived":null},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29","variant":"Standard","fields":["rear_overhang"],"derived":"Largo − voladizo delantero − entre ejes = 4,68 − 1,00 − 2,61 = 1,070 m"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: ancho 1,75 m; la lámina no da vías ni neumáticos","variant":"Standard","fields":["track","tyre_width"],"derived":"Supuesto del complemento, del lado seguro: la lámina no da vías ni neumáticos, así que el borde exterior de cada rueda se pone en el costado de la carrocería (vía + ancho de neumático = ancho), con un neumático de 0,30 m: vía = 1,75 − 0,30 = 1,450 m. Así las trazas de las ruedas quedan iguales o por fuera de las reales"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29; radio mínimo de la rueda delantera exterior 7,55 m (rótulo «7,55 min» sobre la trayectoria de las ruedas delanteras)","variant":"Standard","fields":["max_steer"],"derived":"La lámina no da el ángulo de dirección. Se deriva de su radio mínimo de la rueda delantera exterior R, para que a giro máximo el borde exterior de esa rueda pase justo por él: el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 7,55 m, L = 2,61 m (entre ejes) y d = 0,875 m (del centro del eje al borde exterior del neumático, en el costado de la carrocería), que da 22,798°"},{"document":"MINVU, Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana (REDEVU), edición 2009 (D.S. N°827 de 2008, V. y U.)","locator":"lámina 2.02.402A, p. 29: la lámina dibuja la carrocería en planta como un rectángulo","variant":"Standard","fields":["corner_chamfer"],"derived":"Supuesto del complemento: esquinas vivas (chaflán 0), como las dibuja la lámina; es la forma más ancha de la carrocería"}]},"meters_per_unit":1.0,"start":{"x":0.0,"y":0.0,"heading":0.0},"clicks":[{"x":10.0,"y":0.0},{"x":20.0,"y":5.0},{"x":25.0,"y":15.0}],"steering":["Arc",{"Free":{"radius":15.0,"speed_kmh":10.0,"lock_to_lock_s":4.0,"superelevation":0.06,"friction":0.15}},{"Free":{"radius":null,"speed_kmh":5.0,"lock_to_lock_s":6.0,"superelevation":0.0,"friction":null}}],"frame_every":2.0,"entities":[4096,4097]}"##;

    /// What 3b1a00d's `store::encode` writes (format 4: a stamp, no `template`),
    /// for a 3-click trajectory with the stamp at (3,25; -8,5). Produced by
    /// running that commit once and printing `serde_json::to_string`.
    const FORMAT_4_JSON: &str = r##"{"id":"T4","version":4,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":1.0,"start":{"x":0.0,"y":0.0,"heading":0.0},"clicks":[{"x":10.0,"y":0.0},{"x":20.0,"y":5.0},{"x":25.0,"y":15.0}],"steering":[],"frame_every":2.0,"entities":[4096,4097],"stamp":{"x":3.25,"y":-8.5}}"##;

    /// What 9068937's `store::encode` writes (format 5): a 3-click trajectory
    /// of the first library vehicle with clicks Arc, Arc, Free, a stamp and a
    /// 90° template mark. Produced by running that commit once and printing
    /// `serde_json::to_string`.
    const FORMAT_5_JSON: &str = r##"{"id":"T5","version":5,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":12.0,"y":0.0},{"x":20.0,"y":9.0},{"x":30.0,"y":9.0}],"steering":["Arc","Arc",{"Free":{"radius":null,"speed_kmh":5.0,"lock_to_lock_s":6.0,"superelevation":0.0,"friction":null}}],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":{"angle_deg":90,"side":"Left","radius":null}}"##;

    /// A format 7 record as the version before `nodes` wrote it (frozen): a
    /// 3-click trajectory with an arc click and two geometric clicks.
    const FORMAT_7_JSON: &str = r##"{"id":"T7","version":7,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":12.0,"y":0.0},{"x":20.0,"y":9.0},{"x":30.0,"y":9.0}],"steering":["Arc",{"Geometric":{"radius":null}},{"Geometric":{"radius":8.0}}],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":null,"simulation":null}"##;

    #[test]
    fn format_6_round_trips_a_fixed_arc_and_format_5_opens_unchanged() {
        assert_eq!(FORMAT_VERSION, 23);
        let old = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_5_JSON)]).unwrap();
        assert_eq!(old.version, 5);
        assert_eq!(old.clicks.len(), 3);
        assert_eq!(
            old.steering[..2],
            [Steering::Arc, Steering::Arc],
            "a format-5 Arc click stays the tangent arc"
        );
        assert!(matches!(old.steering[2], Steering::Free(_)));
        assert_eq!(old.stamp, Some(Click { x: 3.25, y: -8.5 }));
        assert!(old.template.is_some());

        let mut t = trajectory("T-17", 0);
        let fixed = Steering::FixedArc { radius: Some(9.5) };
        let minimum = Steering::FixedArc { radius: None };
        t.set_steps(vec![
            (Click { x: 1.0, y: 2.0 }, Steering::Arc),
            (Click { x: 5.0, y: 3.0 }, fixed),
            (Click { x: 9.0, y: 3.0 }, minimum),
        ]);
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.steering, vec![Steering::Arc, fixed, minimum]);
        assert_eq!(back.version, FORMAT_VERSION);
    }

    #[test]
    fn the_simulation_settings_round_trip_and_a_record_without_them_has_none() {
        let mut t = trajectory("T-20", 2);
        let settings = FreeSteer {
            radius: None,
            speed_kmh: 30.0,
            lock_to_lock_s: 4.5,
            superelevation: 0.04,
            friction: Some(0.2),
            standard: steerline_engine::side_friction::Standard::Aashto,
        };
        t.simulation = Some(settings);
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.simulation, Some(settings));
        // Un registro guardado antes (sin el campo) abre sin simulación.
        for old in [FORMAT_1_JSON, FORMAT_5_JSON] {
            let old = decode(&[XRecordEntry::string(TEXT_CODE, old)]).unwrap();
            assert_eq!(old.simulation, None);
        }
        let mut json: serde_json::Value = serde_json::to_value(&t).unwrap();
        json.as_object_mut().unwrap().remove("simulation");
        let without = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(without.simulation, None);
    }

    /// El formato 16 guarda la norma de la fricción de la simulación y del
    /// perfil; un registro anterior, sin ella, usa la tabla del MOP, la única
    /// que había, así que se rehace igual que antes.
    #[test]
    fn format_16_keeps_the_standard_and_older_records_use_mop() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 16);
        let mut t = trajectory("T-30", 2);
        t.simulation = Some(FreeSteer {
            speed_kmh: 30.0,
            standard: Standard::Es31Ic,
            ..FreeSteer::default()
        });
        t.profile = Some(Profile {
            settings: steerline_engine::speed::SpeedSettings {
                standard: Standard::Aashto,
                ..steerline_engine::speed::SpeedSettings::default()
            },
            marks_every: 10.0,
            at: Click { x: 0.0, y: 0.0 },
        });
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.simulation.unwrap().standard, Standard::Es31Ic);
        assert_eq!(back.profile.unwrap().settings.standard, Standard::Aashto);
        // Como lo guardaba el formato 15: sin la norma.
        let mut json: serde_json::Value = serde_json::to_value(&t).unwrap();
        json["version"] = 15.into();
        json["simulation"]
            .as_object_mut()
            .unwrap()
            .remove("standard");
        json["profile"]["settings"]
            .as_object_mut()
            .unwrap()
            .remove("standard");
        let old = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(old.version, 15);
        assert_eq!(old.simulation.unwrap().standard, Standard::Mop);
        assert_eq!(old.profile.unwrap().settings.standard, Standard::Mop);
    }

    /// La tabla del Sétra 2006 llegó con el formato 17: un registro escrito
    /// desde entonces dice 17 o más, que un Steerline del formato 16 (la
    /// versión 1.0.0) rechaza como más nuevo, en vez de tomar por dañada la
    /// norma que no conoce.
    #[test]
    fn the_setra_table_is_written_as_format_17() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 17);
        let mut t = trajectory("T-31", 2);
        t.simulation = Some(FreeSteer {
            speed_kmh: 30.0,
            standard: Standard::FrSetra2006,
            ..FreeSteer::default()
        });
        let entries = encode(&t);
        let json: String = entries
            .iter()
            .map(|e| match &e.value {
                XRecordValue::String(s) => s.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["version"], u64::from(FORMAT_VERSION));
        assert_eq!(value["simulation"]["standard"], "setra-2006");
        let back = decode(&entries).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.simulation.unwrap().standard, Standard::FrSetra2006);
    }

    /// Las tablas de Italia, de Japón y de Corea llegaron con el formato 18:
    /// un registro que guarda una, en la simulación o en el perfil, dice 18 o
    /// más, que un Steerline del formato 17 (la versión 1.0.1) rechaza como
    /// más nuevo, en vez de tomar por dañada la norma que no conoce.
    #[test]
    fn the_tables_of_italy_japan_and_korea_are_written_as_format_18() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 18);
        for (standard, id) in [
            (Standard::ItExtraurban, "dm-2001-extraurbane"),
            (Standard::ItUrban, "dm-2001-urbane"),
            (Standard::JpKozorei, "kozorei-2021"),
            (Standard::KrGujo, "gujo-2021"),
        ] {
            let mut t = trajectory("T-32", 2);
            t.simulation = Some(FreeSteer {
                speed_kmh: 30.0,
                standard,
                ..FreeSteer::default()
            });
            t.profile = Some(Profile {
                settings: steerline_engine::speed::SpeedSettings {
                    standard,
                    ..steerline_engine::speed::SpeedSettings::default()
                },
                marks_every: 10.0,
                at: Click { x: 0.0, y: 0.0 },
            });
            let entries = encode(&t);
            let json: String = entries
                .iter()
                .map(|e| match &e.value {
                    XRecordValue::String(s) => s.as_str(),
                    other => panic!("{other:?}"),
                })
                .collect();
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(value["simulation"]["standard"], id);
            assert_eq!(value["profile"]["settings"]["standard"], id);
            let back = decode(&entries).unwrap();
            assert_eq!(back, t);
            assert_eq!(back.simulation.unwrap().standard, standard);
            assert_eq!(back.profile.unwrap().settings.standard, standard);
        }
    }

    /// Las tablas de China y de México llegaron con el formato 19: un registro
    /// que guarda una, en la simulación o en el perfil, dice 19 o más, que un
    /// Steerline del formato 18 (la versión 1.0.2) rechaza como más nuevo, en
    /// vez de tomar por dañada la norma que no conoce.
    #[test]
    fn the_tables_of_china_and_mexico_are_written_as_format_19() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 19);
        for (standard, id) in [
            (Standard::CnCjj37, "cjj-37-2012"),
            (Standard::MxNom004, "nom-004-sedatu-2023"),
            (Standard::MxSct2018, "sct-2018"),
        ] {
            let mut t = trajectory("T-33", 2);
            t.simulation = Some(FreeSteer {
                speed_kmh: 30.0,
                standard,
                ..FreeSteer::default()
            });
            t.profile = Some(Profile {
                settings: steerline_engine::speed::SpeedSettings {
                    standard,
                    ..steerline_engine::speed::SpeedSettings::default()
                },
                marks_every: 10.0,
                at: Click { x: 0.0, y: 0.0 },
            });
            let entries = encode(&t);
            let json: String = entries
                .iter()
                .map(|e| match &e.value {
                    XRecordValue::String(s) => s.as_str(),
                    other => panic!("{other:?}"),
                })
                .collect();
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(value["simulation"]["standard"], id);
            assert_eq!(value["profile"]["settings"]["standard"], id);
            let back = decode(&entries).unwrap();
            assert_eq!(back, t);
            assert_eq!(back.simulation.unwrap().standard, standard);
            assert_eq!(back.profile.unwrap().settings.standard, standard);
        }
    }

    /// `trajectory` con el semirremolque `aashto-wb-19`: un vehículo con remolque.
    fn with_trailer(clicks: usize) -> Trajectory {
        let mut t = trajectory("T1", clicks);
        t.vehicle = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        t
    }

    /// El JSON que `encode` escribe para `t`.
    fn record_json(t: &Trajectory) -> serde_json::Value {
        let json: String = encode(t)
            .iter()
            .map(|e| match &e.value {
                XRecordValue::String(s) => s.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn the_uncoupling_point_is_written_as_format_20() {
        const _: () = assert!(FORMAT_VERSION >= 20);
        let mut t = with_trailer(3);
        t.uncoupled_at = Some(1);
        let value = record_json(&t);
        assert_eq!(value["uncoupled_at"], 1);
        assert_eq!(value["version"], u64::from(FORMAT_VERSION));
        assert_eq!(decode(&encode(&t)).unwrap(), t);
        t.uncoupled_at = None;
        assert!(record_json(&t).get("uncoupled_at").is_none());
    }

    #[test]
    fn an_uncoupling_point_is_refused_before_format_20_on_a_rigid_vehicle_or_past_the_last_click() {
        let mut t = with_trailer(3);
        for k in [0, 3] {
            t.uncoupled_at = Some(k);
            assert!(decode(&encode(&t)).is_ok(), "{k}");
        }
        t.version = 19;
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("dañada") && err.contains("formato 20"),
            "{err}"
        );
        t.uncoupled_at = None;
        assert!(
            decode(&encode(&t)).is_ok(),
            "sin punto, el formato 19 se lee"
        );
        t.version = FORMAT_VERSION;
        t.uncoupled_at = Some(4);
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("punto 4") && err.contains("último clic es el 3"),
            "{err}"
        );
        let mut rigid = trajectory("T2", 3);
        rigid.uncoupled_at = Some(1);
        let err = decode(&encode(&rigid)).unwrap_err();
        assert!(
            err.contains("dañada") && err.contains("sin remolque"),
            "{err}"
        );
    }

    #[test]
    fn changing_the_steps_keeps_the_uncoupling_point_on_its_click() {
        let without = |t: &Trajectory, gone: &[usize]| -> Vec<(Click, Steering)> {
            t.steps()
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !gone.contains(i))
                .map(|(_, s)| s)
                .collect()
        };
        let mut t = trajectory("T-cut", 4);
        t.uncoupled_at = Some(3);
        for (gone, want) in [(1, Some(2)), (2, None), (3, Some(3))] {
            let mut u = t.clone();
            u.set_steps_dropping(without(&t, &[gone]), &[gone]);
            assert_eq!(u.uncoupled_at, want, "{gone}");
        }
        let mut start = Trajectory {
            uncoupled_at: Some(0),
            ..t.clone()
        };
        start.set_steps_dropping(without(&t, &[0]), &[0]);
        assert_eq!(start.uncoupled_at, Some(0));
        let mut u = t.clone();
        u.truncate_steps(3);
        assert_eq!(u.uncoupled_at, Some(3));
        u.truncate_steps(2);
        assert_eq!(u.uncoupled_at, None);
        let mut u = t.clone();
        u.set_steps(t.steps());
        assert_eq!(u.uncoupled_at, Some(3));
        u.set_steps(t.steps()[..2].to_vec());
        assert_eq!(u.uncoupled_at, None);
        // Con nodos: el clic 1 son los pasos 0 y 1; el clic 2, los pasos 2 y 3.
        let mut n = trajectory("T-cut-nodes", 4);
        n.nodes = vec![false, true, false, true];
        n.uncoupled_at = Some(2);
        for (gone, want) in [
            (vec![2], Some(2)),
            (vec![2, 3], None),
            (vec![0, 1], Some(1)),
        ] {
            let mut u = n.clone();
            u.set_steps_dropping(without(&n, &gone), &gone);
            assert_eq!(u.uncoupled_at, want, "{gone:?}");
        }
    }

    /// Las tablas del Perú y de Brasil llegaron con el formato 21: un registro
    /// que guarda una, en la simulación o en el perfil, dice 21 o más, que un
    /// Steerline del formato 20 rechaza como más nuevo, en vez de tomar por
    /// dañada la norma que no conoce.
    #[test]
    fn the_tables_of_peru_and_brazil_are_written_as_format_21() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 21);
        for (standard, id) in [
            (Standard::PeDg2018, "dg-2018"),
            (Standard::BrDner1999, "dner-1999"),
        ] {
            let mut t = trajectory("T-34", 2);
            t.simulation = Some(FreeSteer {
                speed_kmh: 30.0,
                standard,
                ..FreeSteer::default()
            });
            t.profile = Some(Profile {
                settings: steerline_engine::speed::SpeedSettings {
                    standard,
                    ..steerline_engine::speed::SpeedSettings::default()
                },
                marks_every: 10.0,
                at: Click { x: 0.0, y: 0.0 },
            });
            let value = record_json(&t);
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(value["simulation"]["standard"], id);
            assert_eq!(value["profile"]["settings"]["standard"], id);
            let back = decode(&encode(&t)).unwrap();
            assert_eq!(back, t);
            assert_eq!(back.simulation.unwrap().standard, standard);
            assert_eq!(back.profile.unwrap().settings.standard, standard);
        }
    }

    /// Las dos tablas de Australia, la de Australia Occidental y la de
    /// Austroads, las de Suecia, Finlandia y Polonia, las de Noruega y Taiwán,
    /// y las de Dinamarca, Columbia Británica, Kenia y el Paraguay llegaron con
    /// el formato 22: un registro que guarda una, en la simulación o en el perfil, dice
    /// 22 o más, que un Steerline del formato 21 rechaza como más nuevo, en
    /// vez de tomar por dañada la norma que no conoce.
    #[test]
    fn the_tables_from_australia_to_paraguay_are_written_as_format_22() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 22);
        for (standard, id) in [
            (Standard::AuMrwa2026, "mrwa-2026"),
            (Standard::AuAustroads2026, "austroads-2026"),
            (Standard::SeVgu2024, "vgu-2024"),
            (Standard::FiLo30, "lo-30-2013"),
            (Standard::PlWrd24, "wr-d-24-2"),
            (Standard::NoV120, "v120-2022"),
            (Standard::TwMotc2026, "motc-2026"),
            (Standard::DkVejregler2023, "vejregler-2023"),
            (Standard::CaBcMoti2019, "bc-moti-2019"),
            (Standard::KeRdm2025, "rdm-1.3-2025"),
            (Standard::PyMopc2019, "mopc-2019"),
        ] {
            let mut t = trajectory("T-35", 2);
            t.simulation = Some(FreeSteer {
                speed_kmh: 30.0,
                standard,
                ..FreeSteer::default()
            });
            t.profile = Some(Profile {
                settings: steerline_engine::speed::SpeedSettings {
                    standard,
                    ..steerline_engine::speed::SpeedSettings::default()
                },
                marks_every: 10.0,
                at: Click { x: 0.0, y: 0.0 },
            });
            let value = record_json(&t);
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(value["simulation"]["standard"], id);
            assert_eq!(value["profile"]["settings"]["standard"], id);
            let back = decode(&encode(&t)).unwrap();
            assert_eq!(back, t);
            assert_eq!(back.simulation.unwrap().standard, standard);
            assert_eq!(back.profile.unwrap().settings.standard, standard);
        }
    }

    /// Las tablas que siguen a la del Paraguay llegaron con el formato 23.
    #[test]
    fn the_tables_after_paraguay_are_written_as_format_23() {
        use steerline_engine::side_friction::Standard;
        const _: () = assert!(FORMAT_VERSION >= 23);
        let last = Standard::ALL
            .iter()
            .position(|&s| s == Standard::PyMopc2019);
        for &standard in &Standard::ALL[last.unwrap() + 1..] {
            let mut t = trajectory("T-36", 2);
            t.simulation = Some(FreeSteer {
                speed_kmh: 30.0,
                standard,
                ..FreeSteer::default()
            });
            let value = record_json(&t);
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(value["simulation"]["standard"], standard.id());
            assert_eq!(decode(&encode(&t)).unwrap(), t);
        }
    }

    #[test]
    fn the_simulation_options_round_trip_and_old_records_open_with_the_defaults() {
        let mut t = trajectory("T-23", 2);
        assert_eq!(t.simulation_options, SimulationOptions::default());
        t.simulation = Some(FreeSteer::default());
        t.simulation_options = SimulationOptions {
            miss_tolerance: 0.2,
        };
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.simulation_options, t.simulation_options);
        // Los registros guardados antes (sin el campo) y uno con el campo
        // vacío usan las opciones de siempre.
        for old in [FORMAT_1_JSON, FORMAT_5_JSON] {
            let old = decode(&[XRecordEntry::string(TEXT_CODE, old)]).unwrap();
            assert_eq!(old.simulation_options, SimulationOptions::default());
            assert_eq!(old.simulation_options.miss_tolerance, 0.05);
        }
        let mut json: serde_json::Value = serde_json::to_value(&t).unwrap();
        json.as_object_mut().unwrap().remove("simulation_options");
        let without = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(without.simulation_options, SimulationOptions::default());
        json["simulation_options"] = serde_json::json!({});
        let partial = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(
            partial.simulation_options,
            SimulationOptions {
                miss_tolerance: 0.05,
            }
        );
        // Un registro de esta rama con la casilla ya quitada: se ignora y el
        // margen se conserva.
        json["simulation_options"] =
            serde_json::json!({"stop_and_steer": true, "miss_tolerance": 0.2});
        let legacy = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(legacy.simulation_options.miss_tolerance, 0.2);
    }

    #[test]
    fn a_miss_tolerance_out_of_range_is_damaged() {
        for bad in [0.0, 0.009, 1.5, -0.05] {
            let mut t = trajectory("T-24", 1);
            t.simulation = Some(FreeSteer::default());
            t.simulation_options.miss_tolerance = bad;
            let error = decode(&encode(&t)).unwrap_err();
            assert!(error.contains("margen de alcance"), "{bad}: {error}");
        }
        // Un NaN no se puede escribir en JSON: el registro no se abre.
        let mut t = trajectory("T-26", 1);
        t.simulation_options.miss_tolerance = f64::NAN;
        assert!(decode(&encode(&t)).is_err());
        // Los bordes del rango valen.
        for ok in [0.01, 1.0] {
            let mut t = trajectory("T-25", 1);
            t.simulation_options.miss_tolerance = ok;
            assert_eq!(decode(&encode(&t)).unwrap(), t);
        }
    }

    #[test]
    fn simulation_settings_out_of_range_are_damaged() {
        for bad in [
            FreeSteer {
                speed_kmh: 0.0,
                ..FreeSteer::default()
            },
            FreeSteer {
                lock_to_lock_s: -1.0,
                ..FreeSteer::default()
            },
            FreeSteer {
                superelevation: 0.2,
                ..FreeSteer::default()
            },
            FreeSteer {
                friction: Some(0.9),
                ..FreeSteer::default()
            },
            // Cada uno en su rango, pero suman cero o menos.
            FreeSteer {
                superelevation: -0.1,
                friction: Some(0.05),
                ..FreeSteer::default()
            },
            FreeSteer {
                speed_kmh: 100.0,
                superelevation: -0.1,
                friction: Some(0.1),
                ..FreeSteer::default()
            },
        ] {
            let mut t = trajectory("T-21", 1);
            t.simulation = Some(bad);
            let error = decode(&encode(&t)).unwrap_err();
            assert!(error.contains("simulación"), "{error}");
            assert!(!error.contains("  "), "{error:?}");
        }
        // Contraperalte máximo con la fricción de la tabla a 100 km/h
        // (0,105): suman más que cero, como acepta el cuadro.
        let mut t = trajectory("T-22", 1);
        t.simulation = Some(FreeSteer {
            speed_kmh: 100.0,
            superelevation: -0.1,
            ..FreeSteer::default()
        });
        assert_eq!(decode(&encode(&t)).unwrap(), t);
    }

    /// Un clic que sigue una línea del dibujo se guarda, con la línea como su
    /// rastro, desde el formato 23.
    #[test]
    fn format_23_round_trips_a_followed_line() {
        const _: () = assert!(FORMAT_VERSION >= 23);
        let mut t = trajectory("T-23", 2);
        t.set_steps(vec![(Click { x: 40.0, y: 0.0 }, Steering::Line)]);
        t.trails = vec![vec![Click { x: 20.0, y: 0.0 }]];
        assert_eq!(decode(&encode(&t)).unwrap(), t);
        t.version = 22;
        let error = decode(&encode(&t)).unwrap_err();
        assert!(error.contains("formato 23"), "{error}");
    }

    #[test]
    fn format_7_round_trips_a_geometric_click_and_old_free_clicks_solve_as_before() {
        assert_eq!(FORMAT_VERSION, 23);
        let mut t = trajectory("T-19", 0);
        let geo = Steering::Geometric { radius: None };
        let fixed = Steering::Geometric { radius: Some(8.0) };
        t.set_steps(vec![
            (Click { x: 5.0, y: -2.5 }, geo),
            (Click { x: 9.0, y: 3.0 }, fixed),
        ]);
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.steering, vec![geo, fixed]);
        assert_eq!(back.version, FORMAT_VERSION);

        // An older record's Free click is solved by `solve_curve`, as before.
        let old = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_5_JSON)]).unwrap();
        let (c, steering) = old.steps()[2];
        let Steering::Free(free) = steering else {
            panic!("{steering:?}")
        };
        let at = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        let v = &old.vehicle;
        let direct =
            steerline_engine::free::solve_curve(at, 0.0, c, v.wheelbase(), v.max_steer, &free);
        assert_eq!(
            crate::geometry::solve_step(v, at, 0.0, (c, steering)),
            direct
        );
    }

    #[test]
    fn a_fixed_arc_with_a_non_positive_radius_is_damaged() {
        for radius in [0.0, -3.0] {
            let mut t = trajectory("T-18", 0);
            t.set_steps(vec![(
                Click { x: 1.0, y: 2.0 },
                Steering::FixedArc {
                    radius: Some(radius),
                },
            )]);
            let err = decode(&encode(&t)).unwrap_err();
            assert!(err.contains("dañada"), "{err}");
            assert!(err.contains("punto 1"), "{err}");
        }
    }

    #[test]
    fn format_5_round_trips_and_format_4_opens_without_template() {
        let old = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_4_JSON)]).unwrap();
        assert_eq!(old.version, 4);
        assert_eq!(old.template, None);
        assert_eq!(old.stamp, Some(Click { x: 3.25, y: -8.5 }));
        assert_eq!(old.clicks.len(), 3);
        let older = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_3_JSON)]).unwrap();
        assert_eq!(
            (older.version, older.stamp, older.template),
            (3, None, None)
        );
        assert!(matches!(older.steering[1], Steering::Free(f) if f.friction == Some(0.15)));

        assert_eq!(FORMAT_VERSION, 23);
        let mut t = trajectory("T-15", 2);
        t.stamp = Some(Click { x: 3.25, y: -8.5 });
        t.template = Some(Template {
            angle_deg: 120,
            side: Side::Left,
            radius: Some(12.5),
            ..Template::default()
        });
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        let none = decode(&encode(&trajectory("T-16", 2))).unwrap();
        assert_eq!(none.template, None);
        // A corner keeps its lengths, its labels flag and its mark.
        let mut corner = trajectory("T-17", 2);
        corner.template = Some(Template {
            angle_deg: 37,
            side: Side::Right,
            radius: Some(14.0),
            entry: Some(8.5),
            exit: Some(4.25),
            labels: false,
            corner: true,
        });
        assert_eq!(decode(&encode(&corner)).unwrap(), corner);
    }

    #[test]
    fn a_template_with_a_bad_angle_radius_or_length_is_damaged() {
        let corner = Template {
            angle_deg: 37,
            side: Side::Right,
            radius: Some(14.0),
            entry: Some(8.5),
            exit: Some(0.0),
            labels: true,
            corner: true,
        };
        let bad = [
            Template {
                angle_deg: 2,
                ..corner
            },
            Template {
                angle_deg: 181,
                ..corner
            },
            Template {
                angle_deg: 0,
                corner: false,
                ..corner
            },
            Template {
                radius: Some(0.0),
                ..corner
            },
            Template {
                radius: Some(-3.0),
                ..corner
            },
            Template {
                entry: Some(-1.0),
                ..corner
            },
            Template {
                exit: Some(-0.5),
                ..corner
            },
        ];
        for template in bad {
            let mut t = trajectory("T-bad-template", 2);
            t.template = Some(template);
            let err = decode(&encode(&t)).unwrap_err();
            assert!(
                err.contains("dañada") && err.contains("plantilla"),
                "{template:?}: {err}"
            );
        }
        // The edges are fine: 3° for a corner, 1° otherwise, a zero length.
        for good in [
            Template {
                angle_deg: 3,
                ..corner
            },
            Template {
                angle_deg: 1,
                corner: false,
                ..corner
            },
            corner,
        ] {
            let mut t = trajectory("T-good-template", 2);
            t.template = Some(good);
            assert_eq!(decode(&encode(&t)).unwrap(), t);
        }
    }

    #[test]
    fn a_format_2_free_click_opens_with_the_defaults() {
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_2_JSON)]).unwrap();
        assert_eq!(t.version, 2);
        let defaults = Steering::Free(FreeSteer::default());
        assert_eq!(t.steering, vec![Steering::Arc, defaults, defaults]);
        let Steering::Free(f) = t.steering[1] else {
            panic!("{:?}", t.steering)
        };
        assert_eq!((f.superelevation, f.friction), (0.0, None));
        // A 5 km/h con f = 0,31 (la de la tabla), R_v = 0,64 m: manda el mínimo
        // del vehículo, como antes de la fricción.
        let min = t.vehicle.min_front_axle_radius();
        assert_eq!(f.radius_for(min), min);
        let settled = crate::geometry::settle(&t.vehicle, t.start, &t.steps());
        assert!(settled.dropped.is_empty(), "{:?}", settled.dropped);
        let path = crate::geometry::solve_path(&t.vehicle, t.start, &t.steps());
        // Antes de la fricción el radio era el mínimo del vehículo: lo mismo que
        // da una fricción tan alta que R_v queda muy bajo el mínimo.
        let before = FreeSteer {
            friction: Some(0.5),
            ..FreeSteer::default()
        };
        assert!(before.speed_radius() < min);
        let old_steps: Vec<_> = t
            .clicks
            .iter()
            .zip(&t.steering)
            .map(|(c, s)| match s {
                Steering::Free(_) => (*c, Steering::Free(before)),
                other => (*c, *other),
            })
            .collect();
        let old = crate::geometry::solve_path(&t.vehicle, t.start, &old_steps);
        assert_eq!(path.segments, old.segments);
        // Lo que da la curva suave: un recto, una transición con su arco y otra
        // transición con su arco; ningún arco más cerrado que el mínimo.
        use steerline_engine::path::Segment;
        let kinds: Vec<&str> = path
            .segments
            .iter()
            .map(|s| match s {
                Segment::Straight { .. } => "straight",
                Segment::Arc { .. } => "arc",
                Segment::Transition { .. } => "transition",
                Segment::Reverse { .. } => "reverse",
                Segment::Pivot { .. } => "pivot",
            })
            .collect();
        assert_eq!(
            kinds,
            ["straight", "transition", "arc", "transition", "arc"]
        );
        for s in &path.segments {
            if let Segment::Arc { radius, .. } = s {
                assert!(*radius >= min - 1e-9, "{radius} / {min}");
            }
        }
    }

    #[test]
    fn a_steering_list_of_another_length_is_damaged() {
        let mut t = trajectory("T-15", 2);
        t.steering = vec![Steering::Arc];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("dañada"), "{err}");
    }

    #[test]
    fn initial_units_of_another_count_or_not_finite_are_damaged() {
        let mut t = trajectory("T-16", 2);
        let units = t.vehicle.units.len();
        // Las posturas de un vehículo de otro tamaño.
        t.initial_units = vec![[0.0, 0.0, 0.0]; units + 1];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("dañada"), "{err}");
        assert!(err.contains("posturas iniciales"), "{err}");
        t.initial_units = vec![[0.0, 0.0, 0.0]; units];
        t.initial_units[0][1] = f64::INFINITY;
        // serde_json escribe un número no finito como null: no se lee.
        assert!(decode(&encode(&t)).is_err());
        t.initial_units = vec![[1.5, -2.0, 0.25]; units];
        assert_eq!(decode(&encode(&t)).unwrap().initial_units, t.initial_units);
    }

    #[test]
    fn a_non_positive_speed_is_damaged() {
        let free = |radius, speed_kmh, lock_to_lock_s| {
            Steering::Free(FreeSteer {
                radius,
                speed_kmh,
                lock_to_lock_s,
                ..FreeSteer::default()
            })
        };
        for bad in [
            free(None, 0.0, 6.0),
            free(None, -5.0, 6.0),
            free(None, f64::NAN, 6.0),
            free(None, 5.0, 0.0),
            free(None, 5.0, f64::INFINITY),
            free(Some(0.0), 5.0, 6.0),
            free(Some(-3.0), 5.0, 6.0),
        ]
        .into_iter()
        .chain([
            Steering::Free(FreeSteer {
                friction: Some(0.0),
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                friction: Some(-0.1),
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                superelevation: f64::NAN,
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                superelevation: 0.11,
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                superelevation: -0.11,
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                friction: Some(0.04),
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                friction: Some(0.6),
                ..FreeSteer::default()
            }),
        ]) {
            let mut t = trajectory("T-16", 2);
            t.steering = vec![Steering::Arc, bad];
            let err = decode(&encode(&t));
            // NaN e infinito se escriben como null en JSON: también se rechazan.
            assert!(err.is_err(), "{bad:?}");
            assert!(err.unwrap_err().contains("dañada"), "{bad:?}");
        }
        // Los bordes de los rangos del cuadro se abren.
        let mut edge = trajectory("T-17b", 2);
        edge.steering = vec![
            Steering::Free(FreeSteer {
                superelevation: 0.1,
                friction: Some(0.05),
                ..FreeSteer::default()
            }),
            Steering::Free(FreeSteer {
                superelevation: -0.1,
                friction: Some(0.5),
                ..FreeSteer::default()
            }),
        ];
        assert_eq!(decode(&encode(&edge)).unwrap(), edge);
        let mut ok = trajectory("T-17", 2);
        ok.steering = vec![Steering::Arc, free(Some(12.0), 5.0, 6.0)];
        assert_eq!(decode(&encode(&ok)).unwrap(), ok);
    }

    fn json_len(t: &Trajectory) -> usize {
        serde_json::to_string(t).unwrap().len()
    }

    fn texts(entries: &[XRecordEntry]) -> Vec<&str> {
        entries
            .iter()
            .map(|e| match &e.value {
                XRecordValue::String(s) => s.as_str(),
                other => panic!("entrada que no es texto: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn trajectory_round_trips() {
        let t = trajectory("T-1", 5);
        assert_eq!(decode(&encode(&t)).unwrap(), t);

        let big = trajectory("T-2", 400);
        assert!(json_len(&big) > 10_000, "la prueba debe superar 10 kB");
        let entries = encode(&big);
        assert!(entries.len() > 40);
        assert_eq!(decode(&entries).unwrap(), big);
    }

    #[test]
    fn entries_are_text_of_at_most_250_bytes() {
        let entries = encode(&trajectory("T-3", 200));
        assert!(entries.iter().all(|e| e.code == 1));
        assert!(texts(&entries).iter().all(|s| s.len() <= 250));
    }

    #[test]
    fn chunking_never_splits_a_multibyte_character() {
        // Con 1 a 3 bytes de relleno, una «ñ» (2 bytes) o una «€» (3 bytes)
        // queda cruzando algún múltiplo de 250 en alguno de los casos.
        let mut straddled = false;
        for pad in 0..4 {
            let mut t = trajectory("T-4", 3);
            t.vehicle.name = format!("{}{}", "a".repeat(pad), "ñ€".repeat(300));
            let entries = encode(&t);
            let pieces = texts(&entries);
            assert!(pieces.iter().all(|s| s.len() <= 250));
            // Una entrada que termina antes del tope por no partir un carácter.
            straddled |= pieces[..pieces.len() - 1].iter().any(|s| s.len() < 250);
            assert_eq!(decode(&entries).unwrap(), t);
        }
        assert!(straddled, "ningún caso dejó un carácter cruzando el límite");
    }

    #[test]
    fn a_newer_version_is_refused_with_a_message() {
        let mut t = trajectory("T-5", 2);
        t.version = FORMAT_VERSION + 1;
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("versión más nueva de Steerline"), "{err}");
        assert!(err.contains(&format!("hasta el {FORMAT_VERSION}")), "{err}");
        assert!(!err.contains("Actualice"), "{err}");
    }

    #[test]
    fn a_newer_version_with_unknown_fields_is_still_refused_by_version() {
        let json = format!(
            r#"{{"id":"X","version":{},"formato_nuevo":[1,2,3]}}"#,
            FORMAT_VERSION + 1
        );
        let err = decode(&[XRecordEntry::string(1, &json)]).unwrap_err();
        assert!(err.contains("versión más nueva de Steerline"), "{err}");
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        assert!(decode(&[]).is_err());
        assert!(decode(&[XRecordEntry::string(1, "no es json")]).is_err());
        assert!(decode(&[XRecordEntry::int16(70, 3)]).is_err());
    }

    /// Un registro dañado se explica en castellano, sin el texto en inglés
    /// del lector de JSON.
    #[test]
    fn a_damaged_record_is_explained_without_parser_text() {
        let mut value = serde_json::to_value(trajectory("T-9", 2)).unwrap();
        value.as_object_mut().unwrap().remove("clicks");
        let missing = [XRecordEntry::string(TEXT_CODE, value.to_string())];
        value
            .as_object_mut()
            .unwrap()
            .insert("clicks".into(), "muchos".into());
        let wrong = [XRecordEntry::string(TEXT_CODE, value.to_string())];
        let cut = [XRecordEntry::string(TEXT_CODE, "{\"version\": 1, \"id\"")];
        for entries in [&missing[..], &wrong[..], &cut[..]] {
            let error = decode(entries).unwrap_err();
            assert!(error.contains("dañada"), "{error}");
            for english in ["missing", "field", "expected", "line", "column", "EOF"] {
                assert!(!error.contains(english), "{english}: {error}");
            }
        }
    }

    #[test]
    fn save_creates_then_updates_and_load_reads_back() {
        let mut store = Memory::default();
        let mut t = trajectory("T-6", 4);
        save(&mut store, &t).unwrap();
        assert_eq!((store.creates, store.updates), (1, 0));
        t.clicks.pop();
        save(&mut store, &t).unwrap();
        assert_eq!((store.creates, store.updates), (1, 1));
        assert_eq!(load(&store, "T-6").unwrap(), t);
        assert!(load(&store, "otra").is_err());
    }

    #[test]
    fn remove_deletes_only_that_record() {
        let mut store = Memory::default();
        save(&mut store, &trajectory("T1", 1)).unwrap();
        save(&mut store, &trajectory("T2", 1)).unwrap();
        remove(&mut store, "T1").unwrap();
        assert!(load(&store, "T1").is_err());
        assert!(load(&store, "T2").is_ok());
        assert!(remove(&mut store, "T1").is_err(), "ya no existe");
    }

    #[test]
    fn a_record_holding_another_trajectory_is_refused() {
        let mut store = Memory::default();
        let t = trajectory("T-1", 2);
        store.records.insert("T-2".into(), encode(&t));
        let err = load(&store, "T-2").unwrap_err();
        assert!(err.contains("T-1") && err.contains("T-2"), "{err}");
    }

    #[test]
    fn the_version_message_reads_as_one_sentence() {
        let mut t = trajectory("T-5", 1);
        t.version = FORMAT_VERSION + 1;
        let err = decode(&encode(&t)).unwrap_err();
        assert!(!err.contains("  "), "{err:?}");
    }

    /// Un id nuevo es corto y sirve de nombre de registro: «T» y letras
    /// mayúsculas o dígitos.
    fn well_formed(id: &str) {
        assert!(id.starts_with('T') && id.len() <= 10, "{id}");
        assert!(
            id.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()),
            "{id}"
        );
    }

    #[test]
    fn two_new_drawings_never_hand_out_the_same_id() {
        // Antes, cada dibujo empezaba en T1: una entidad pegada de otro dibujo
        // llevaba el id de una trayectoria distinta de este.
        let ids: Vec<String> = (0..200).map(|_| new_id(&Memory::default())).collect();
        for id in &ids {
            well_formed(id);
        }
        let mut unique = ids.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{ids:?}");
    }

    #[test]
    fn new_ids_skip_the_ones_in_use() {
        let mut store = Memory::default();
        save(&mut store, &trajectory("TAAAA", 1)).unwrap();
        // Los nombres de registro no distinguen mayúsculas.
        save(&mut store, &trajectory("tbbbb", 1)).unwrap();
        let mut candidates = ["TAAAA", "TBBBB", "TCCCC"].into_iter().map(String::from);
        assert_eq!(new_id_from(&store, || candidates.next().unwrap()), "TCCCC");
    }

    fn tagged_polyline(app: &str, id: &str) -> EntityType {
        let mut p = LwPolyline::new();
        p.vertices = vec![
            LwVertex::new(Vector2::new(0.0, 0.0)),
            LwVertex::new(Vector2::new(5.0, 1.0)),
        ];
        let mut r = ExtendedDataRecord::new(app);
        r.add_value(XDataValue::String(id.into()));
        p.common.extended_data.add_record(r);
        EntityType::LwPolyline(p)
    }

    #[test]
    fn id_of_reads_the_steerline_tag_only() {
        assert_eq!(
            id_of(&tagged_polyline("STEERLINE", "T-7")),
            Some("T-7".into())
        );
        assert_eq!(id_of(&tagged_polyline("OTRA", "T-7")), None);
        assert_eq!(id_of(&EntityType::LwPolyline(LwPolyline::new())), None);
    }

    /// `doc` tal como queda al guardarlo en DWG y volver a abrirlo.
    fn round_trip_dwg(doc: Document) -> Document {
        FakeDoc {
            doc,
            ..FakeDoc::default()
        }
        .saved()
    }

    #[test]
    fn a_dwg_round_trip_keeps_the_trajectory() {
        let mut store = FakeDoc::default();
        let t = trajectory("T-8", 400);
        assert!(json_len(&t) > 10_000);
        save(&mut store, &t).unwrap();
        // Una segunda grabación del mismo id reemplaza, no duplica.
        let mut t = t;
        t.clicks.truncate(300);
        save(&mut store, &t).unwrap();

        let reread = FakeDoc {
            doc: store.saved(),
            ..FakeDoc::default()
        };
        assert_eq!(load(&reread, "T-8").unwrap(), t);
    }

    #[test]
    fn a_dwg_round_trip_keeps_the_xdata_tag() {
        let mut doc = Document::new();
        // Como `ensure_app_id` del anfitrión: nombre registrado con su handle.
        let mut app = AppId::new("STEERLINE");
        app.handle = doc.allocate_handle();
        doc.app_ids.add(app).unwrap();
        doc.add_entity(tagged_polyline("STEERLINE", "T-9")).unwrap();

        let reread = round_trip_dwg(doc);
        let ids: Vec<_> = reread.entities().filter_map(id_of).collect();
        assert_eq!(ids, vec!["T-9".to_string()]);
    }

    #[test]
    fn a_dxf_round_trip_keeps_the_trajectory_and_the_xdata_tag() {
        let mut store = FakeDoc::default();
        let t = trajectory("T-11", 400);
        assert!(json_len(&t) > 10_000);
        save(&mut store, &t).unwrap();
        // Como `ensure_app_id` del anfitrión: nombre registrado con su handle.
        let mut app = AppId::new("STEERLINE");
        app.handle = store.doc.allocate_handle();
        store.doc.app_ids.add(app).unwrap();
        store
            .doc
            .add_entity(tagged_polyline("STEERLINE", "T-11"))
            .unwrap();

        let reread = FakeDoc {
            doc: store.saved_dxf(),
            ..FakeDoc::default()
        };
        assert_eq!(load(&reread, "T-11").unwrap(), t);
        let ids: Vec<_> = reread.doc.entities().filter_map(id_of).collect();
        assert_eq!(ids, vec!["T-11".to_string()]);
    }

    #[test]
    fn a_damaged_record_is_refused_in_spanish() {
        type Edit = fn(&mut Trajectory);
        let cases: [(Edit, &str); 4] = [
            (|t| t.meters_per_unit = 0.0, "escala"),
            (|t| t.meters_per_unit = -0.001, "escala"),
            (|t| t.meters_per_unit = f64::NAN, "dañada"),
            (|t| t.start.heading = f64::INFINITY, "dañada"),
        ];
        for (edit, expected) in cases {
            let mut store = Memory::default();
            let mut t = trajectory("T-12", 3);
            edit(&mut t);
            store.records.insert("T-12".into(), encode(&t));
            let err = load(&store, "T-12").unwrap_err();
            assert!(err.contains(expected), "{err}");
            assert!(err.contains("dañada"), "{err}");
        }
        // Lo que se puede guardar se puede volver a abrir.
        let mut store = Memory::default();
        let t = trajectory("T-13", 3);
        save(&mut store, &t).unwrap();
        assert_eq!(load(&store, "T-13").unwrap(), t);
    }

    /// El antiguo `STEERLINE CUADROS` ya no existe, pero los dibujos de
    /// entonces guardan su separación: se abren con cualquier valor, o sin
    /// él, y se ignora.
    #[test]
    fn an_old_record_opens_whatever_its_frame_spacing() {
        let open = |json: &str| decode(&[XRecordEntry::string(TEXT_CODE, json)]);
        for spacing in ["0.0", "0.01", "-5.0", "2.0", "100.0"] {
            let json =
                FORMAT_5_JSON.replace("\"frame_every\":2.0", &format!("\"frame_every\":{spacing}"));
            assert!(json.contains(&format!("\"frame_every\":{spacing}")));
            let t = open(&json).unwrap_or_else(|e| panic!("{spacing}: {e}"));
            assert_eq!(t.clicks.len(), 3, "{spacing}");
        }
        let without = FORMAT_5_JSON.replace("\"frame_every\":2.0,", "");
        assert!(!without.contains("frame_every"));
        let t = open(&without).unwrap();
        assert_eq!(t.frame_every, crate::drive::DEFAULT_FRAME_EVERY);
    }

    /// Hallazgo: desde OCS 2026.52, el escritor de DWG registra en la tabla
    /// APPID la aplicación que falta y conserva su XDATA; antes la descartaba.
    /// `HostApi::add_entity` sigue sin registrarla y `HostApi::write_record` sí,
    /// así que Steerline registra `STEERLINE` al dibujar (T10) y no depende de
    /// lo que haga el escritor.
    #[test]
    fn a_dwg_round_trip_registers_a_missing_application_and_keeps_its_xdata() {
        let mut doc = Document::new();
        doc.add_entity(tagged_polyline("STEERLINE", "T-10"))
            .unwrap();
        assert!(!doc.app_ids.contains("STEERLINE"));

        let reread = round_trip_dwg(doc);
        let ids: Vec<_> = reread.entities().filter_map(id_of).collect();
        assert_eq!(ids, vec!["T-10".to_string()]);
        assert!(reread.app_ids.contains("STEERLINE"));
    }

    #[test]
    fn a_record_before_format_8_has_no_nodes_and_every_step_is_one() {
        for old in [FORMAT_1_JSON, FORMAT_5_JSON] {
            let t = decode(&[XRecordEntry::string(TEXT_CODE, old)]).unwrap();
            assert!(t.nodes.is_empty());
            assert_eq!(t.node_ends(), vec![0, 1, 2]);
            assert_eq!(t.node_steps(), t.steps());
        }
    }

    #[test]
    fn the_speed_profile_round_trips_and_a_record_without_it_has_none() {
        let mut t = trajectory("T-profile", 2);
        let profile = Profile {
            settings: steerline_engine::speed::SpeedSettings {
                max_kmh: 60.0,
                start_kmh: 0.0,
                accel_ms2: 0.5,
                decel_ms2: 1.2,
                superelevation: 0.04,
                friction: Some(0.16),
                standard: steerline_engine::side_friction::Standard::Es31Ic,
            },
            marks_every: 20.0,
            at: Click { x: 12.5, y: -40.0 },
        };
        t.profile = Some(profile);
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.profile, Some(profile));
        // Los registros anteriores (sin el campo) abren sin perfil.
        for old in [FORMAT_1_JSON, FORMAT_5_JSON] {
            let old = decode(&[XRecordEntry::string(TEXT_CODE, old)]).unwrap();
            assert_eq!(old.profile, None);
        }
        let mut json: serde_json::Value = serde_json::to_value(&t).unwrap();
        json.as_object_mut().unwrap().remove("profile");
        let without = decode(&[XRecordEntry::string(TEXT_CODE, json.to_string())]).unwrap();
        assert_eq!(without.profile, None);
        assert_eq!(without, Trajectory { profile: None, ..t });
    }

    #[test]
    fn a_stored_speed_profile_out_of_range_is_damaged() {
        let mut t = trajectory("T-bad-profile", 1);
        t.profile = Some(Profile {
            settings: steerline_engine::speed::SpeedSettings {
                decel_ms2: -1.0,
                ..Default::default()
            },
            marks_every: 10.0,
            at: Click { x: 0.0, y: 0.0 },
        });
        let error = decode(&encode(&t)).unwrap_err();
        assert!(error.contains("perfil de velocidad"), "{error}");
        assert!(error.contains("T-bad-profile"), "{error}");
        assert!(!error.contains("  "), "{error:?}");
    }

    #[test]
    fn follow_steps_and_their_nodes_survive_a_round_trip() {
        let follow = Steering::Follow { radius: None };
        let wide = Steering::Follow { radius: Some(14.0) };
        let mut t = trajectory("T-follow", 5);
        t.steering = vec![follow, follow, wide, wide, follow];
        t.nodes = vec![false, true, false, false, true];
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.node_ends(), vec![1, 4]);
        assert_eq!(back.node_steps(), vec![t.steps()[1], t.steps()[4]]);
        assert_eq!(back.version, FORMAT_VERSION);
    }

    #[test]
    fn pursuit_steps_and_their_trails_survive_a_round_trip() {
        let mut t = trajectory("T-pursuit", 3);
        t.steering = vec![
            Steering::Follow { radius: None },
            Steering::Pursuit { radius: None },
            Steering::Reverse(Reverse::Pursuit { radius: Some(15.0) }),
        ];
        let trail = |n: usize| -> Vec<Click> {
            (1..=n)
                .map(|k| Click {
                    x: 0.3 * k as f64,
                    y: 0.01 * k as f64,
                })
                .collect()
        };
        t.trails = vec![Vec::new(), trail(40), trail(7)];
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.trail(1), &trail(40)[..]);
        assert!(back.trail(0).is_empty() && back.trail(9).is_empty());
        // Sin rastros, el campo no se escribe, y un registro sin él no tiene.
        t.trails.clear();
        let json = serde_json::to_string(&t).unwrap();
        assert!(!json.contains("trails"), "{json}");
        assert!(decode(&encode(&t)).unwrap().trails.is_empty());
    }

    #[test]
    fn trails_that_do_not_match_the_steps_or_are_not_numbers_are_damaged() {
        let mut t = trajectory("T-bad-trails", 3);
        t.steering = vec![Steering::Pursuit { radius: None }; 3];
        t.trails = vec![Vec::new(); 2];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("rastros de arrastre") && err.contains("T-bad-trails"),
            "{err}"
        );
        t.trails = vec![
            Vec::new(),
            vec![Click {
                x: f64::NAN,
                y: 0.0,
            }],
            Vec::new(),
        ];
        // El JSON no lleva NaN: se escribe como null, que no es un número.
        assert!(decode(&encode(&t)).is_err());
        t.trails[1] = vec![Click { x: 0.0, y: 0.0 }, Click { x: 2500.0, y: 0.0 }];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("punto 2") && err.contains("2 km"), "{err}");
        // Un rastro en un paso que no es un clic arrastrado.
        t.trails[1] = vec![Click { x: 1.0, y: 0.0 }];
        t.steering[1] = Steering::Follow { radius: None };
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("punto 2") && err.contains("no es un clic arrastrado"),
            "{err}"
        );
        t.steering[1] = Steering::Reverse(Reverse::Pursuit { radius: None });
        assert!(decode(&encode(&t)).is_ok());
    }

    #[test]
    fn dropping_or_removing_steps_keeps_the_trails_of_the_others() {
        let mut t = trajectory("T-drop-trails", 3);
        t.steering = vec![Steering::Pursuit { radius: None }; 3];
        let point = |x: f64| vec![Click { x, y: 0.0 }];
        t.trails = vec![point(1.0), point(2.0), point(3.0)];
        let mut dropped = t.clone();
        let kept = vec![dropped.steps()[0], dropped.steps()[2]];
        dropped.set_steps_dropping(kept, &[1]);
        assert_eq!(dropped.trails, vec![point(1.0), point(3.0)]);
        let mut shorter = t.clone();
        shorter.truncate_steps(2);
        assert_eq!(shorter.trails, vec![point(1.0), point(2.0)]);
        let mut replaced = t.clone();
        replaced.set_steps(vec![(Click { x: 5.0, y: 0.0 }, Steering::Arc)]);
        assert!(replaced.trails.is_empty());
    }

    #[test]
    fn nodes_that_do_not_match_the_steps_or_a_bad_follow_radius_are_refused() {
        let mut t = trajectory("T-bad-nodes", 3);
        t.steering = vec![Steering::Follow { radius: None }; 3];
        t.nodes = vec![false, true];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("marcas de clic") && err.contains("T-bad-nodes"),
            "{err}"
        );
        t.nodes = Vec::new();
        t.steering[1] = Steering::Follow { radius: Some(-3.0) };
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("el arco del punto 2"), "{err}");
    }

    #[test]
    fn set_steps_clears_the_nodes_and_dropping_keeps_them() {
        let mut t = trajectory("T-nodes", 4);
        t.nodes = vec![false, true, false, true];
        let steps = t.steps();
        t.set_steps_dropping(steps[..3].to_vec(), &[2]);
        assert_eq!(t.nodes, vec![false, true, true]);
        t.truncate_steps(2);
        assert_eq!((t.clicks.len(), t.nodes.clone()), (2, vec![false, true]));
        t.set_steps(steps);
        assert!(t.nodes.is_empty(), "otros pasos: todos son nodos");
    }

    /// What c07559f's `store::encode` writes (format 8, before the simulation
    /// margin, the speed profile, the start poses and the corner fields): the
    /// Yutong E12 of `FORMAT_7_JSON` dragged along two trail points, a Follow
    /// step with its radius and an Arc click, with the nodes that mark the two
    /// user clicks and a stamp. Produced by that commit's `encode`.
    const FORMAT_8_JSON: &str = r##"{"id":"T8","version":8,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":4.0,"y":0.0},{"x":8.0,"y":0.5},{"x":12.0,"y":1.5},{"x":20.0,"y":9.0}],"steering":[{"Follow":{"radius":null}},{"Follow":{"radius":null}},{"Follow":{"radius":14.0}},"Arc"],"nodes":[false,true,false,true],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":null,"simulation":null}"##;

    /// What a573808's `store::encode` writes (format 9, before the 3D models
    /// and the unit heights): the Yutong E12 of `FORMAT_8_JSON` dragged to a
    /// click along a two-point trail (`Pursuit`), a geometric click and a
    /// reverse straight back, starting with its unit turned as another
    /// trajectory left it, with a miss margin of 25 cm and a stamp. Produced
    /// by that commit's `encode`, in a throwaway worktree.
    const FORMAT_9_JSON: &str = r##"{"id":"T9","version":9,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":30.0,"y":6.0},{"x":45.0,"y":6.0},{"x":35.0,"y":6.0}],"steering":[{"Pursuit":{"radius":null}},{"Geometric":{"radius":null}},{"Reverse":"Straight"}],"nodes":[],"trails":[[{"x":12.0,"y":0.5},{"x":22.0,"y":3.0}],[],[]],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":null,"simulation":null,"simulation_options":{"miss_tolerance":0.25},"profile":null,"initial_units":[[-4.5,-2.0,0.1]]}"##;

    /// What 4ccfb7f's `store::encode` writes (format 10, before rear
    /// steering): the record of `FORMAT_9_JSON` saved again with the 3D
    /// models and the library Yutong E12 with its heights. Produced by that
    /// commit's `encode`, in a throwaway worktree.
    const FORMAT_10_JSON: &str = r##"{"id":"T10","version":10,"vehicle":{"id":"yutong-e12","name":"Yutong E12 (ZK6128BEVG)","class":"B2","units":[{"length":12.17,"width":2.55,"height":{"metres":3.3,"basis":"published","document":"Yutong, ficha técnica","locator":"Dimensiones y datos técnicos E12, 12170 × 2550 × 3300 mm"},"front_overhang":2.74,"rear_overhang":3.43,"corner_chamfer":0.0,"steer_axle":{"position":2.74,"track":2.153,"tyre_width":0.3},"rear_axle":{"position":8.74,"track":1.874,"tyre_width":0.676},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.7739512303282955,"max_articulation":null,"silueta":"bus","sources":[{"document":"Yutong, ficha del modelo E12 y EPD S-P-11376","locator":"ficha del modelo, sin número de página; EPD S-P-11376 (2023), p. 4","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["length","width","front_overhang","rear_overhang","wheelbase"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; la ficha rotula «Wheel base 2153/1874», que son las vías delantera y trasera (la ficha las rotula mal)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["track"],"derived":null},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ángulo de ruedas 53° / 43°; diámetro de giro 19 m (la ficha no indica a qué se refiere)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["max_steer"],"derived":"El eje delantero se dirige por su centro. Los ángulos de rueda de la ficha, 53° (interior) y 43° (exterior), dan el ángulo equivalente de Ackermann cot δ = (cot δo + cot δi) / 2, que es 47,605°; con él, a giro máximo, el borde exterior de la rueda delantera exterior del modelo pasaría a 9,00 m del centro, 0,50 m por dentro del radio de 9,5 m que da el diámetro de giro publicado (19 m). Por eso el ángulo se deriva del radio publicado R, para que esa rueda pase justo por él: a giro máximo el eje trasero gira con radio √(R² − L²) − d y δ = atan(L / (√(R² − L²) − d)), con R = 9,5 m, L = 6,0 m (entre ejes) y d = 2,153 / 2 + 0,30 / 2 = 1,2265 m (del centro del eje al borde exterior del neumático delantero), que da 44,344°. Así el modelo queda del lado seguro con cualquiera de las dos lecturas de la ficha, que no dice a qué se refiere su radio: si es entre bordillos (rueda delantera exterior), el modelo lo reproduce; si es entre muros (esquina exterior de la carrocería), el bus real gira más cerrado que el modelo. El modelo nunca gira más cerrado que lo publicado"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo (la ficha no indica ancho de neumático ni medida de neumático)","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["steer_axle.tyre_width"],"derived":"Supuesto del complemento: la ficha de este modelo no indica neumático; 0,30 m redondea hacia arriba el ancho nominal de sección de 295 mm que lleva la designación 295/80R22.5, la medida de neumático de bus urbano que nombra la hoja del Volvo B8RLE (docs/fuentes-buses-red.md); un neumático más ancho solo ensancha la huella de las ruedas"},{"document":"Yutong, ficha del modelo E12","locator":"ficha del modelo, sin número de página; ancho 2550 mm y vía trasera 1874 mm (rotulada «Wheel base 2153/1874»); la ficha no indica neumático","variant":{"OtherMarket":"ficha del fabricante; batería distinta a la chilena"},"fields":["rear_axle.tyre_width"],"derived":"Supuesto del complemento: el eje trasero lleva ruedas dobles, y con la vía trasera de la ficha (1,874 m) un solo neumático de 0,30 m dejaría el borde exterior de la rueda a 0,19 m por dentro del costado del bus (ancho 2,550 m). Para quedar del lado seguro, el par de ruedas se toma de ancho igual al ancho menos la vía trasera: 2,550 − 1,874 = 0,676 m, que pone el borde exterior de la traza en el costado de la carrocería; la traza real queda igual o por dentro de esa"},{"document":"docs/fuentes-buses-red.md","locator":"las fichas no publican esquinas biseladas","variant":"Standard","fields":["corner_chamfer"],"derived":"0,0: la carrocería se modela como rectángulo, el contorno nunca queda más angosto que la unidad real"}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":30.0,"y":6.0},{"x":45.0,"y":6.0},{"x":35.0,"y":6.0}],"steering":[{"Pursuit":{"radius":null}},{"Geometric":{"radius":null}},{"Reverse":"Straight"}],"nodes":[],"trails":[[{"x":12.0,"y":0.5},{"x":22.0,"y":3.0}],[],[]],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":null,"simulation":null,"simulation_options":{"miss_tolerance":0.25},"profile":null,"initial_units":[[-4.5,-2.0,0.1]],"model_3d":true}"##;

    #[test]
    fn a_format_10_record_opens_unchanged_without_rear_steering() {
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_10_JSON)]).unwrap();
        assert_eq!(t.version, 10);
        assert!(t.model_3d);
        assert!(t
            .vehicle
            .units
            .iter()
            .all(|u| u.height.is_some() && u.rear_steering.is_none()));
        // Its geometry is the format-10 one: only the front axle steers.
        assert_eq!(t.vehicle.rear_steer_ratio(), 0.0);
        // Saved again it is the current format, and it reads back the same.
        let again = Trajectory {
            version: FORMAT_VERSION,
            ..t.clone()
        };
        assert_eq!(decode(&encode(&again)).unwrap(), again);
    }

    /// What 4f610ff's `store::encode` writes (format 11, before the machinery
    /// steering modes and the centre wheels): the record of `FORMAT_10_JSON`
    /// saved again with the library Tadano GR-500EXL crane steering in
    /// counter-phase. Produced by that commit's `encode`, in a throwaway
    /// worktree.
    const FORMAT_11_JSON: &str = r##"{"id":"T11","version":11,"vehicle":{"id":"ficha-grua-tadano-gr-500exl","name":"Tadano GR-500EXL · pluma recogida (Internacional)","class":"Grúa móvil","units":[{"length":13.39,"width":2.96,"height":{"metres":3.865,"basis":"published","document":"Tadano · GR-500EXL-3, GR-500E-3-00502 EX-01","locator":"lámina Dimensions, pluma recogida a −1°"},"front_overhang":7.02,"rear_overhang":2.57,"corner_chamfer":0.0,"steer_axle":{"position":7.02,"track":2.4,"tyre_width":0.505},"rear_axle":{"position":10.82,"track":2.4,"tyre_width":0.505},"rear_steering":{"kind":"counter-phase","front_lock":0.42602444385966,"rear_lock":0.3806157314461126,"enabled":true},"hitch_from_rear_axle":null,"towed_from_hitch":null}],"max_steer":0.42602444385966,"max_articulation":null,"silueta":"camion","sources":[{"document":"Tadano · GR-500EXL-3, GR-500E-3-00502 EX-01","locator":"lámina Dimensions, con pluma recogida","variant":{"OtherMarket":"Internacional"},"fields":["length","width","wheelbase","front_overhang","rear_overhang","steer_axle.track","corner_chamfer"],"derived":"Largo en transporte de 13,390 m, ancho de 2,960 m y batalla de 3,800 m. El voladizo delantero de 7,020 m incluye los 5,000 m que sobresale la pluma telescópica por delante del carretón (voladizo del chasis de 2,020 m). El voladizo trasero es de 2,570 m. Para el cálculo del barrido se aplica el contorno rectangular exterior de transporte de la grúa con estabilizadores retraídos."},{"document":"Tadano · GR-500EXL-3","locator":"lámina Dimensions, vistas de extremo, y Carrier Specifications / Tires, 505/95R25 en ambos ejes","variant":{"OtherMarket":"Internacional"},"fields":["rear_axle.track","steer_axle.tyre_width","rear_axle.tyre_width"],"derived":"Neumáticos 505/95R25 con ancho nominal de sección de 0,505 m y diámetro de 1,595 m en ambos ejes. Se adopta una vía trasera de 2,400 m igual a la delantera por la alineación de las ruedas observada en las vistas frontal y posterior acotadas en la lámina de dimensiones."},{"document":"Tadano · GR-500EXL-3","locator":"lámina Dimensions, General Dimensions: radio de 10,3 m en modo de dos ruedas; criterio de medición de la familia GR-500EXL/EXS: ficha Tadano GR-500EXL / GR-500EXS de enero de 2016","variant":{"OtherMarket":"Internacional"},"fields":["max_steer"],"derived":"Dato de ficha técnica: radio de 10,3 m en modo de dos ruedas directrices, con neumáticos 505/95R25. La lámina no dice dónde se mide; las fichas Tadano de la familia GR-500EX lo miden al centro del neumático exterior, y se toma así porque es la lectura que da el giro más abierto. Radio del centro del eje trasero: sqrt(10,3² − 3,8²) − 2,400 / 2 = 8,3734006 m. Dirección equivalente a baja velocidad: δ = atan(3,8 / 8,3734006) = 0,42602444 rad (24,4094 grados). El borde exterior de ese neumático pasa a 10,5351 m del centro de giro."},{"document":"Tadano · GR-500EXL-3, GR-500E-3-00502 EX-01","locator":"Dimensions, p. 1, giro en cuatro ruedas 6,0 m. Carrier Specifications / Steering, p. 3: modo coordinado. Criterio de rueda exterior: ficha Tadano GR-500EXL / GR-500EXS de enero de 2016","variant":{"OtherMarket":"Internacional"},"fields":["rear_steering.front_lock","rear_steering.rear_lock"],"derived":"El fabricante publica el radio de 6,0 m del modo coordinado de cuatro ruedas, medido al centro del neumático exterior como en el modo delantero, pero no el ángulo de cada eje. Se toma la lectura que da la huella más ancha: las ruedas delanteras conservan su tope del modo delantero, 0,42602444 rad (24,4094 grados), y el tope trasero se deriva para que el centro de la rueda delantera exterior pase a 6,0 m. Con la batalla de 3,80 m y la vía de 2,40 m, el centro de giro queda a 4,4499 m del eje longitudinal y a 2,0195 m detrás del eje delantero: tope trasero atan(1,7805 / 4,4499) = 0,38061573 rad (21,8077 grados). Con topes iguales en ambos ejes (22,93 grados) la carrocería barrería una huella más angosta."}]},"meters_per_unit":0.001,"start":{"x":1.5,"y":-2.25,"heading":0.0},"clicks":[{"x":30.0,"y":6.0},{"x":45.0,"y":6.0},{"x":35.0,"y":6.0}],"steering":[{"Pursuit":{"radius":null}},{"Geometric":{"radius":null}},{"Reverse":"Straight"}],"nodes":[],"trails":[[{"x":12.0,"y":0.5},{"x":22.0,"y":3.0}],[],[]],"frame_every":2.0,"entities":[4096,4097,4098],"stamp":{"x":3.25,"y":-8.5},"template":null,"simulation":null,"simulation_options":{"miss_tolerance":0.25},"profile":null,"initial_units":[[-4.5,-2.0,0.1]],"model_3d":true}"##;

    #[test]
    fn a_format_11_record_opens_unchanged_with_its_rear_steering() {
        use steerline_engine::free::Reverse;
        use steerline_engine::RearSteering;
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_11_JSON)]).unwrap();
        assert_eq!(t.version, 11);
        assert_eq!(t.vehicle.id, "ficha-grua-tadano-gr-500exl");
        assert!(matches!(
            t.vehicle.units[0].rear_steering,
            Some(RearSteering::CounterPhase { enabled: true, .. })
        ));
        // Its geometry is the format-11 one: both axles steer in counter-phase.
        let rear_lock = 0.3806157314461126_f64;
        let ratio = rear_lock.tan() / 0.42602444385966_f64.tan();
        assert_eq!(t.vehicle.rear_steer_ratio(), ratio);
        assert_eq!(
            t.steering,
            vec![
                Steering::Pursuit { radius: None },
                Steering::Geometric { radius: None },
                Steering::Reverse(Reverse::Straight),
            ]
        );
        assert_eq!(t.trail(0).len(), 2);
        assert_eq!(t.initial_units, vec![[-4.5, -2.0, 0.1]]);
        assert!(t.model_3d);
        // Saved again it is the current format, and it reads back the same.
        let again = Trajectory {
            version: FORMAT_VERSION,
            ..t.clone()
        };
        assert_eq!(decode(&encode(&again)).unwrap(), again);
    }

    /// The machinery steering modes and the centre wheels came with format 12:
    /// a record that says an older format and uses them is damaged, and one
    /// written now says format 12, which a format-11 build (4f610ff's `decode`
    /// refuses any version over 11) reports as newer instead of reading the
    /// unknown mode or the zero track as damage.
    #[test]
    fn the_machinery_modes_and_a_centre_wheel_need_format_12() {
        use steerline_engine::RearSteering;
        const _: () = assert!(FORMAT_VERSION >= 12);
        let base = trajectory("T-12", 2);
        let wheelbase = base.vehicle.wheelbase();
        let mut cases: Vec<Vehicle> = [
            RearSteering::RearOnly,
            RearSteering::SkidSteer,
            RearSteering::ArticulatedSymmetric { joint: None },
            RearSteering::ArticulatedSymmetric {
                joint: Some(0.3 * wheelbase),
            },
        ]
        .into_iter()
        .map(|mode| {
            let mut v = base.vehicle.clone();
            v.units[0].rear_steering = Some(mode);
            v
        })
        .collect();
        let mut centre = base.vehicle.clone();
        centre.units[0].steer_axle.as_mut().unwrap().track = 0.0;
        cases.push(centre);
        for vehicle in cases {
            assert_eq!(vehicle.validate(), Ok(()), "{vehicle:?}");
            let mut t = Trajectory {
                vehicle,
                ..base.clone()
            };
            let entries = encode(&t);
            let json: String = entries
                .iter()
                .map(|e| match &e.value {
                    XRecordValue::String(s) => s.as_str(),
                    other => panic!("{other:?}"),
                })
                .collect();
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(value["version"], u64::from(FORMAT_VERSION));
            assert_eq!(decode(&entries).unwrap(), t);
            for old in [10, 11] {
                t.version = old;
                let err = decode(&encode(&t)).unwrap_err();
                assert!(
                    err.contains("dañada") && err.contains("formato 1"),
                    "{old}: {err}"
                );
            }
            t.version = 11;
            let err = decode(&encode(&t)).unwrap_err();
            assert!(err.contains("formato 12"), "{err}");
        }
        // The format-11 modes still open in a format-11 record.
        let old = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_11_JSON)]).unwrap();
        assert!(!needs_format_12(&old.vehicle));
    }

    #[test]
    fn a_format_9_record_opens_unchanged_without_3d_models_or_heights() {
        use steerline_engine::free::Reverse;
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_9_JSON)]).unwrap();
        assert_eq!(t.version, 9);
        assert_eq!(
            t.steering,
            vec![
                Steering::Pursuit { radius: None },
                Steering::Geometric { radius: None },
                Steering::Reverse(Reverse::Straight),
            ]
        );
        assert_eq!(t.trail(0).len(), 2);
        assert!(t.trail(1).is_empty() && t.trail(2).is_empty());
        assert_eq!(t.initial_units, vec![[-4.5, -2.0, 0.1]]);
        assert_eq!(t.simulation_options.miss_tolerance, 0.25);
        assert_eq!(t.stamp, Some(Click { x: 3.25, y: -8.5 }));
        // The new fields, at their defaults.
        assert!(!t.model_3d);
        assert!(t.vehicle.units.iter().all(|u| u.height.is_none()));
        // Saved again it is the current format, and it reads back the same.
        let again = Trajectory {
            version: FORMAT_VERSION,
            ..t.clone()
        };
        assert_eq!(again.version, FORMAT_VERSION);
        assert_eq!(decode(&encode(&again)).unwrap(), again);
        // A record with the 3D models and heights says format 10 or later: a format-9
        // build refuses it as newer instead of dropping them.
        let mut with = again;
        with.model_3d = true;
        with.vehicle = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "yutong-e12")
            .unwrap();
        assert!(with.vehicle.units[0].height.is_some());
        let json = serde_json::to_string(&with).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["version"], u64::from(FORMAT_VERSION));
        const _: () = assert!(FORMAT_VERSION >= 10);
        assert_eq!(value["model_3d"], true);
        assert!(value["vehicle"]["units"][0]["height"]["metres"].is_number());
        assert_eq!(decode(&encode(&with)).unwrap(), with);
    }

    #[test]
    fn a_format_8_record_opens_unchanged_with_the_new_fields_at_their_defaults() {
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_8_JSON)]).unwrap();
        assert_eq!(t.version, 8);
        let follow = Steering::Follow { radius: None };
        assert_eq!(
            t.steering,
            vec![
                follow,
                follow,
                Steering::Follow { radius: Some(14.0) },
                Steering::Arc
            ]
        );
        assert_eq!(t.nodes, vec![false, true, false, true]);
        assert_eq!(t.node_ends(), vec![1, 3]);
        assert_eq!(t.stamp, Some(Click { x: 3.25, y: -8.5 }));
        assert_eq!(t.template, None);
        assert_eq!(t.simulation, None);
        assert_eq!(t.simulation_options, SimulationOptions::default());
        assert_eq!(t.profile, None);
        assert!(t.initial_units.is_empty());
        // Saved again it uses the current format, and it reads back the same.
        let again = Trajectory {
            version: FORMAT_VERSION,
            ..t.clone()
        };
        assert_eq!(again.version, FORMAT_VERSION);
        assert_eq!(decode(&encode(&again)).unwrap(), again);
    }

    #[test]
    fn a_format_7_record_opens_with_no_nodes_and_every_step_is_one() {
        let t = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_7_JSON)]).unwrap();
        assert_eq!(t.version, 7);
        assert!(t.nodes.is_empty());
        assert_eq!(t.node_ends(), vec![0, 1, 2]);
        assert_eq!(
            t.steering,
            vec![
                Steering::Arc,
                Steering::Geometric { radius: None },
                Steering::Geometric { radius: Some(8.0) }
            ]
        );
        assert_eq!(t.node_steps(), t.steps());
        assert_eq!(t.click_number(2), 3);
    }

    /// Los registros anteriores a la marcha atrás no la tienen: todos sus
    /// pasos van hacia adelante. Uno con pasos en marcha atrás se guarda y se
    /// lee igual.
    #[test]
    fn old_records_open_as_forward_and_reverse_steps_round_trip() {
        use steerline_engine::free::Reverse;
        let old = decode(&[XRecordEntry::string(TEXT_CODE, FORMAT_7_JSON)]).unwrap();
        assert!(!old.has_reverse());
        assert!(old.steering.iter().all(|s| !s.is_reverse()));
        let mut t = trajectory("T-back", 4);
        t.steering = vec![
            Steering::Follow { radius: None },
            Steering::Reverse(Reverse::Follow { radius: Some(15.0) }),
            Steering::Reverse(Reverse::FixedArc { radius: None }),
            Steering::Reverse(Reverse::Straight),
        ];
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert!(back.has_reverse());
        // Written now, a record with reverse steps uses the current format: a format-8
        // build (c07559f's `decode` refuses any version over 8) reports it as
        // newer instead of reading `Reverse` as damage.
        let entries = encode(&t);
        let json: String = entries
            .iter()
            .map(|e| match &e.value {
                XRecordValue::String(s) => s.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["version"], u64::from(FORMAT_VERSION));
        const _: () = assert!(FORMAT_VERSION >= 9);
        assert!(json.contains("\"Reverse\""), "{json}");
        // Un radio de marcha atrás que no es un número positivo daña el registro.
        t.steering[1] = Steering::Reverse(Reverse::Follow { radius: Some(-1.0) });
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("dañada") && err.contains("punto 2"), "{err}");
    }

    #[test]
    fn nodes_whose_last_entry_is_not_a_click_are_damaged() {
        let mut t = trajectory("T-last", 3);
        t.steering = vec![Steering::Follow { radius: None }; 3];
        t.nodes = vec![false, true, false];
        let err = decode(&encode(&t)).unwrap_err();
        assert!(
            err.contains("dañada") && err.contains("no cierra un clic"),
            "{err}"
        );
        t.nodes = vec![false, false, true];
        assert!(decode(&encode(&t)).is_ok());
    }

    #[test]
    fn a_dropped_step_shortens_its_click_or_removes_it_and_the_last_step_stays_a_node() {
        let steps = |t: &Trajectory| t.steps();
        // Clics (rastro; nodo): [0 1 2*] [3 4*] [5 6 7*]
        let base = || {
            let mut t = trajectory("T-drop", 8);
            t.steering = vec![Steering::Follow { radius: None }; 8];
            t.nodes = vec![false, false, true, false, true, false, false, true];
            t
        };
        let drop = |dropped: &[usize]| {
            let mut t = base();
            let kept: Vec<_> = steps(&t)
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !dropped.contains(i))
                .map(|(_, s)| s)
                .collect();
            t.set_steps_dropping(kept, dropped);
            assert_eq!(t.nodes.len(), t.clicks.len());
            assert_eq!(t.nodes.last(), Some(&true));
            t
        };
        // Un nodo en el medio: el último paso que queda de su clic lo cierra.
        assert_eq!(
            drop(&[2]).nodes,
            vec![false, true, false, true, false, false, true]
        );
        assert_eq!(drop(&[2]).node_ends().len(), 3);
        // El último nodo.
        assert_eq!(
            drop(&[7]).nodes,
            vec![false, false, true, false, true, false, true]
        );
        // Todos los pasos de un clic (el 3 y el 4): el clic desaparece.
        let gone = drop(&[3, 4]);
        assert_eq!(gone.nodes, vec![false, false, true, false, false, true]);
        assert_eq!(gone.node_ends().len(), 2);
        // Un paso del rastro que no es nodo no mueve el nodo.
        assert_eq!(
            drop(&[0]).nodes,
            vec![false, true, false, true, false, false, true]
        );
        // Todos los pasos del último clic: desaparece.
        assert_eq!(
            drop(&[5, 6, 7]).nodes,
            vec![false, false, true, false, true]
        );
    }

    /// Trayectorias de formato 12 tal como las escribió `main` (833a4ae) al
    /// conducirlas: un bus por el lado de un cono con clics Libre sin rastro,
    /// una S arrastrada, un Arco, un Recto y otro clic Libre; y un Yutong E12
    /// que retrocede con un clic y un arrastre. Con los recorridos que dio
    /// `main` al resolverlas de nuevo.
    const FORMAT_12_FORWARD: &str = include_str!("../tests/fixtures/format-12-forward.json");
    const FORMAT_12_FORWARD_PATH: &str =
        include_str!("../tests/fixtures/format-12-forward-path.json");
    const FORMAT_12_FORWARD_EDITED_PATH: &str =
        include_str!("../tests/fixtures/format-12-forward-edited-path.json");
    const FORMAT_12_REVERSE: &str = include_str!("../tests/fixtures/format-12-reverse.json");
    const FORMAT_12_REVERSE_PATH: &str =
        include_str!("../tests/fixtures/format-12-reverse-path.json");

    fn opened(json: &str) -> Trajectory {
        decode(&[XRecordEntry::string(TEXT_CODE, json.trim())]).unwrap()
    }

    fn frozen(json: &str) -> Vec<steerline_engine::path::Segment> {
        serde_json::from_str(json.trim()).unwrap()
    }

    /// Los mismos tramos, número por número, a menos de 1e-9 (relativo).
    fn assert_same_segments(
        got: &[steerline_engine::path::Segment],
        want: &[steerline_engine::path::Segment],
    ) {
        use steerline_engine::path::Segment;
        assert_eq!(got.len(), want.len(), "{got:?}");
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        for (k, (g, w)) in got.iter().zip(want).enumerate() {
            let same = match (*g, *w) {
                (Segment::Straight { length: a }, Segment::Straight { length: b }) => close(a, b),
                (
                    Segment::Arc {
                        radius: a,
                        sweep: b,
                    },
                    Segment::Arc {
                        radius: c,
                        sweep: d,
                    },
                ) => close(a, c) && close(b, d),
                (
                    Segment::Reverse {
                        length: a,
                        curvature: b,
                        wheelbase: c,
                        from_steer: d,
                        rear_ratio: e,
                        frame: x,
                    },
                    Segment::Reverse {
                        length: f,
                        curvature: g,
                        wheelbase: h,
                        from_steer: i,
                        rear_ratio: j,
                        frame: y,
                    },
                ) => {
                    close(a, f)
                        && close(b, g)
                        && close(c, h)
                        && close(d, i)
                        && close(e, j)
                        && x == y
                }
                (
                    Segment::Pivot {
                        from_steer: a,
                        to_steer: b,
                        turn: c,
                    },
                    Segment::Pivot {
                        from_steer: d,
                        to_steer: e,
                        turn: f,
                    },
                ) => close(a, d) && close(b, e) && close(c, f),
                _ => false,
            };
            assert!(same, "tramo {k}: {g:?} / {w:?}");
        }
    }

    #[test]
    fn format_12_trajectories_recompute_as_they_were_drawn() {
        for (json, path) in [
            (FORMAT_12_FORWARD, FORMAT_12_FORWARD_PATH),
            (FORMAT_12_REVERSE, FORMAT_12_REVERSE_PATH),
        ] {
            let t = opened(json);
            assert_eq!(t.version, 12);
            assert_same_segments(
                &crate::geometry::trajectory_path(&t).segments,
                &frozen(path),
            );
        }
        let t = opened(FORMAT_12_FORWARD);
        assert_eq!(
            t.steering,
            vec![
                Steering::Follow { radius: None },
                Steering::Follow { radius: None },
                Steering::Pursuit { radius: None },
                Steering::FixedArc { radius: None },
                Steering::Arc,
                Steering::Follow { radius: None },
            ]
        );
    }

    /// `EDIT` del clic 2 de la trayectoria de formato 12, 0,5 m a la
    /// izquierda: los clics se resuelven de nuevo como en `main`.
    #[test]
    fn editing_a_format_12_trajectory_recomputes_as_before() {
        let mut t = opened(FORMAT_12_FORWARD);
        t.clicks[1].y += 0.5;
        let settled = crate::geometry::settle_from(
            &t.vehicle,
            t.start,
            t.start_steer(),
            &t.steps(),
            &t.trails,
        );
        assert!(settled.dropped.is_empty(), "{:?}", settled.dropped);
        assert!(settled.shortened.is_empty(), "{:?}", settled.shortened);
        assert_eq!(settled.steps, t.steps());
        let path = crate::geometry::solve_path_from(
            &t.vehicle,
            t.start,
            t.start_steer(),
            &settled.steps,
            &settled.trails,
        );
        assert_same_segments(&path.segments, &frozen(FORMAT_12_FORWARD_EDITED_PATH));
    }

    /// `SIMULATE` de la trayectoria de formato 12 a 10 km/h con 6 s de tope a
    /// tope: la misma simulación que en `main`.
    #[test]
    fn simulating_a_format_12_trajectory_gives_the_same_simulation() {
        let t = opened(FORMAT_12_FORWARD);
        let settings = FreeSteer {
            speed_kmh: 10.0,
            ..FreeSteer::default()
        };
        let simulated = crate::geometry::Simulation::of(&t, &settings)
            .unwrap()
            .simulated;
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(1.0);
        assert_eq!(simulated.stretches.len(), 1);
        assert!(simulated.missed.is_empty(), "{:?}", simulated.missed);
        assert_eq!(simulated.limited.len(), 1, "{:?}", simulated.limited);
        let (k, from, to) = simulated.limited[0];
        assert_eq!(k, 0);
        assert!(close(from, 40.30067635806681), "{from}");
        assert!(close(to, 41.2501260700384), "{to}");
        assert!(
            close(simulated.deviation, 0.01895337925431828),
            "{}",
            simulated.deviation
        );
        let stretch = &simulated.stretches[0];
        assert_eq!(stretch.segments.len(), 2999);
        let end = steerline_engine::path::end_pose(stretch.start, &stretch.segments);
        assert!(close(end.x, 119.87053991769137), "{end:?}");
        assert!(close(end.y, -48.461022945389985), "{end:?}");
        assert!(close(end.heading, -0.955616650230954), "{end:?}");
    }

    /// Los clics Libre nuevos (con su S hacia el clic siguiente, o el rastro
    /// seguido) se guardan desde el formato 13 y se leen igual.
    #[test]
    fn format_13_round_trips_the_new_libre_clicks() {
        assert_eq!(FORMAT_VERSION, 23);
        let mut t = trajectory("T-27", 0);
        t.set_steps(vec![
            (
                Click { x: 12.0, y: -1.5 },
                Steering::Waypoint { radius: None },
            ),
            (
                Click { x: 20.0, y: 0.0 },
                Steering::Waypoint { radius: Some(15.0) },
            ),
            (Click { x: 40.0, y: 0.0 }, Steering::Track { radius: None }),
        ]);
        t.trails = vec![
            Vec::new(),
            Vec::new(),
            vec![Click { x: 25.0, y: -0.5 }, Click { x: 30.0, y: -1.0 }],
        ];
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.version, FORMAT_VERSION);
        // Un rumbo fijado no válido.
        t.steering[1] = Steering::Waypoint { radius: Some(0.0) };
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("punto 2"), "{err}");
    }

    /// Un registro de formato 12 o anterior no puede tenerlos: un Steerline de
    /// formato 12 los tomaría por dañados, así que el 13 los rechaza.
    #[test]
    fn the_new_libre_clicks_need_format_13() {
        for steering in [
            Steering::Waypoint { radius: None },
            Steering::Track { radius: None },
        ] {
            let mut t = trajectory("T-28", 0);
            t.set_steps(vec![(Click { x: 12.0, y: -1.5 }, steering)]);
            t.version = 12;
            let err = decode(&encode(&t)).unwrap_err();
            assert!(err.contains("formato 13"), "{err}");
        }
        // Lo de siempre, en formato 12, se sigue leyendo.
        let mut t = trajectory("T-29", 0);
        t.set_steps(vec![(
            Click { x: 12.0, y: -1.5 },
            Steering::Follow { radius: None },
        )]);
        t.version = 12;
        assert_eq!(decode(&encode(&t)).unwrap().version, 12);
    }

    /// Trayectorias de formato 13 de la Caterpillar 140 con la dirección en
    /// contrafase que tenía antes del formato 14, tal como las escribió
    /// `main` (94e7bd6) al conducirlas en contrafase: clics Libre, una
    /// S arrastrada, un Arco, un Recto y otro clic Libre; y otra que retrocede
    /// con un clic y un arrastre. Con los recorridos que dan al resolverlas de
    /// nuevo, congelados otra vez desde que los clics Libre giran el volante
    /// detenido (también los de los dibujos anteriores): la contrafase gira
    /// en su lugar. Cada registro lleva su vehículo: se rehace con su
    /// contrafase, aunque la ficha de la biblioteca ya no la tenga.
    const FORMAT_13_GRADER_FORWARD: &str =
        include_str!("../tests/fixtures/format-13-grader-forward.json");
    const FORMAT_13_GRADER_FORWARD_PATH: &str =
        include_str!("../tests/fixtures/format-13-grader-forward-path.json");
    const FORMAT_13_GRADER_FORWARD_EDITED_PATH: &str =
        include_str!("../tests/fixtures/format-13-grader-forward-edited-path.json");
    const FORMAT_13_GRADER_REVERSE: &str =
        include_str!("../tests/fixtures/format-13-grader-reverse.json");
    const FORMAT_13_GRADER_REVERSE_PATH: &str =
        include_str!("../tests/fixtures/format-13-grader-reverse-path.json");

    /// Área (m²) de una huella: los exteriores, antihorarios, suman; los
    /// huecos, horarios, restan.
    fn swept_area(body: &[Vec<(f64, f64)>]) -> f64 {
        body.iter()
            .map(|ring| {
                (0..ring.len())
                    .map(|i| {
                        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                        a.0 * b.1 - b.0 * a.1
                    })
                    .sum::<f64>()
                    / 2.0
            })
            .sum()
    }

    #[test]
    fn old_cat_140_trajectories_recompute_with_their_counter_phase() {
        use steerline_engine::RearSteering;
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        for (json, path, frames, last, steer, area, plans) in [
            (
                // Con los clics Libre de antes, en S: 2 857 posturas, la
                // última en (92,862; −40,891; −1,2419), δ 0,1619, 624,844 m².
                FORMAT_13_GRADER_FORWARD,
                FORMAT_13_GRADER_FORWARD_PATH,
                2852,
                [93.37283799905008, -40.74086379430898, -1.328798977473796],
                0.1040089389081454,
                622.0085526325161,
                7,
            ),
            (
                // Antes: 867 posturas, la última en (1; 2,1; −0,0568),
                // δ 0,0204, 161,908 m².
                FORMAT_13_GRADER_REVERSE,
                FORMAT_13_GRADER_REVERSE_PATH,
                866,
                [0.9999999999999991, 2.099999999999998, -0.0777811851187608],
                0.03918293932872278,
                157.55912805391824,
                4,
            ),
        ] {
            let t = opened(json);
            assert_eq!(t.version, 13);
            assert_eq!(t.vehicle.id, "ficha-motoniveladora-cat-140");
            assert_eq!(
                t.vehicle.units[0].rear_steering,
                Some(RearSteering::CounterPhase {
                    front_lock: 0.858964,
                    rear_lock: 0.226892,
                    enabled: true,
                })
            );
            assert_same_segments(
                &crate::geometry::trajectory_path(&t).segments,
                &frozen(path),
            );
            // Lo que se dibuja: el cuerpo rígido de siempre, sin bastidores.
            let g = crate::geometry::Geometry::of(&t);
            assert_eq!(g.frames.len(), frames);
            assert!(g.frames.iter().all(|f| f.halves.is_empty()));
            let end = g.frames.last().unwrap();
            let pose = end.units[0];
            for (got, want) in [pose.axle.0, pose.axle.1, pose.heading]
                .into_iter()
                .zip(last)
            {
                assert!(close(got, want), "{got} / {want}");
            }
            assert!(close(end.steer, steer), "{}", end.steer);
            assert_eq!(g.sweep.body.len(), 1);
            let swept = swept_area(&g.sweep.body);
            assert!((swept - area).abs() < 1e-6, "{swept} / {area}");
            assert_eq!(g.plans.len(), plans);
        }
        let t = opened(FORMAT_13_GRADER_FORWARD);
        assert_eq!(
            t.steering,
            vec![
                Steering::Waypoint { radius: None },
                Steering::Waypoint { radius: None },
                Steering::Track { radius: None },
                Steering::FixedArc { radius: None },
                Steering::Arc,
                Steering::Waypoint { radius: None },
            ]
        );
        let t = opened(FORMAT_13_GRADER_REVERSE);
        assert_eq!(
            t.steering,
            vec![
                Steering::Waypoint { radius: None },
                Steering::Reverse(Reverse::Follow { radius: None }),
                Steering::Reverse(Reverse::Pursuit { radius: None }),
            ]
        );
    }

    /// `EDIT` del clic 2 de la Caterpillar 140 de formato 13, 0,5 m a la
    /// izquierda: los clics se resuelven de nuevo con su contrafase, girando
    /// detenidos en los clics Libre, y ninguno se pierde.
    #[test]
    fn editing_an_old_cat_140_trajectory_recomputes_with_its_counter_phase() {
        let mut t = opened(FORMAT_13_GRADER_FORWARD);
        t.clicks[1].y += 0.5;
        let settled = crate::geometry::settle_from(
            &t.vehicle,
            t.start,
            t.start_steer(),
            &t.steps(),
            &t.trails,
        );
        assert!(settled.dropped.is_empty(), "{:?}", settled.dropped);
        assert!(settled.shortened.is_empty(), "{:?}", settled.shortened);
        assert_eq!(settled.steps, t.steps());
        let path = crate::geometry::solve_path_from(
            &t.vehicle,
            t.start,
            t.start_steer(),
            &settled.steps,
            &settled.trails,
        );
        assert_same_segments(
            &path.segments,
            &frozen(FORMAT_13_GRADER_FORWARD_EDITED_PATH),
        );
    }

    /// `SIMULATE` de la Caterpillar 140 de formato 13 a 10 km/h con 6 s de
    /// tope a tope. Congelada otra vez desde que los clics Libre giran el
    /// volante detenido: Simular no se detiene, así que ahora tampoco alcanza
    /// el segundo clic Libre, donde el dibujo gira detenido (antes no
    /// alcanzaba los clics 3 a 5, con 8 tramos limitados, un apartamiento de
    /// 0,790 m y 4 tramos simulados).
    #[test]
    fn simulating_an_old_cat_140_trajectory_misses_where_it_steers_stopped() {
        let t = opened(FORMAT_13_GRADER_FORWARD);
        let settings = FreeSteer {
            speed_kmh: 10.0,
            ..FreeSteer::default()
        };
        let simulated = crate::geometry::Simulation::of(&t, &settings)
            .unwrap()
            .simulated;
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(1.0);
        assert_eq!(simulated.missed, vec![1, 2, 3, 4]);
        let limited = [
            (0, 0.0, 0.1996456521197691),
            (0, 20.064388038036792, 20.862429241107417),
            (1, 0.0, 1.449153467161885),
            (1, 9.84424941485831, 10.044132651708225),
            (1, 10.094103460920707, 11.34337369123267),
            (1, 13.192293632094383, 18.58914102704209),
            (1, 18.68908264546704, 24.085930040414752),
            (1, 24.13590084962722, 28.88312772481271),
            (1, 28.933098534025177, 31.88137627756143),
            (2, 0.0, 4.23511802973259),
            (3, 0.0, 3.049983502146503),
            (3, 14.949919133472235, 14.999918863015623),
        ];
        assert_eq!(
            simulated.limited.len(),
            limited.len(),
            "{:?}",
            simulated.limited
        );
        for (&(k, from, to), &(want_k, want_from, want_to)) in
            simulated.limited.iter().zip(&limited)
        {
            assert_eq!(k, want_k);
            assert!(close(from, want_from), "{from} / {want_from}");
            assert!(close(to, want_to), "{to} / {want_to}");
        }
        assert!(
            close(simulated.deviation, 0.6483983402814099),
            "{}",
            simulated.deviation
        );
        let ends = [
            (
                805,
                [40.00746434437132, -0.138850316259073, 0.1840556625168235],
            ),
            (
                1012,
                [90.12868848337023, -0.6466314988146019, 0.007748011718668468],
            ),
            (
                255,
                [96.87029834907052, -8.428784256735081, -1.8328501458735407],
            ),
            (
                300,
                [92.28506486168033, -23.01474706597086, -1.8586833493102306],
            ),
            (
                481,
                [94.84328285877022, -46.698068500756946, -1.2247900385658443],
            ),
        ];
        assert_eq!(simulated.stretches.len(), ends.len());
        for (stretch, (segments, end)) in simulated.stretches.iter().zip(ends) {
            assert_eq!(stretch.segments.len(), segments);
            let at = steerline_engine::path::end_pose(stretch.start, &stretch.segments);
            for (got, want) in [at.x, at.y, at.heading].into_iter().zip(end) {
                assert!(close(got, want), "{at:?} / {end:?}");
            }
        }
    }

    fn grader() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap()
    }

    /// La dirección delantera con articulación del bastidor (la
    /// motoniveladora, con su unión y el tope de su articulación) se guarda
    /// desde el formato 14 y se lee igual.
    #[test]
    fn format_14_round_trips_the_grader_with_its_frame_articulation() {
        use steerline_engine::RearSteering;
        assert_eq!(FORMAT_VERSION, 23);
        let mut t = trajectory("T-30", 2);
        t.vehicle = grader();
        assert!(matches!(
            t.vehicle.units[0].rear_steering,
            Some(RearSteering::ArticulatedFrontSteer { .. })
        ));
        let back = decode(&encode(&t)).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.version, FORMAT_VERSION);
        assert_eq!(back.vehicle.frame_steer(), t.vehicle.frame_steer());
    }

    /// Un registro de formato 13 o anterior no puede traerla: un Steerline de
    /// formato 13 no sabe leerla, así que el 14 lo rechaza. La contrafase que
    /// la Caterpillar 140 tenía antes se sigue leyendo en formato 13
    /// (`old_cat_140_trajectories_recompute_with_their_counter_phase`).
    #[test]
    fn the_frame_articulation_needs_format_14() {
        use crate::i18n::{speaking, Language};
        let mut t = trajectory("T-31", 1);
        t.vehicle = grader();
        t.version = 13;
        let err = decode(&encode(&t)).unwrap_err();
        assert!(err.contains("formato 14"), "{err}");
        let err = speaking(Language::English, || decode(&encode(&t)).unwrap_err());
        assert!(err.contains("format 14"), "{err}");
        t.version = 14;
        assert_eq!(decode(&encode(&t)).unwrap().version, 14);
    }

    /// La carga de una lanza telescópica y los ejes que giran con la
    /// articulación llegaron con el formato 22: un registro que trae una se
    /// guarda y se lee igual, y uno que dice un formato anterior se rechaza.
    #[test]
    fn a_telescoping_reach_and_an_articulation_steer_need_format_22() {
        use crate::i18n::{speaking, Language};
        for id in ["ca-bc-camion-maderero", "dk-vr-bus-biarticulado"] {
            let mut t = trajectory("T-36", 2);
            t.vehicle = steerline_engine::library::builtin()
                .into_iter()
                .find(|v| v.id == id)
                .unwrap();
            assert_eq!(decode(&encode(&t)).unwrap(), t, "{id}");
            t.version = 21;
            let err = decode(&encode(&t)).unwrap_err();
            assert!(err.contains("formato 22"), "{id}: {err}");
            let err = speaking(Language::English, || decode(&encode(&t)).unwrap_err());
            assert!(err.contains("format 22"), "{id}: {err}");
        }
    }

    fn kalmar() -> Vehicle {
        steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap()
    }

    /// La planta de rectángulos de una unidad (`Unit::body`) llegó con el
    /// formato 15: un registro que la trae y dice un formato anterior está
    /// dañado, y uno escrito ahora dice el 15 o posterior, que un Steerline
    /// de formato 13 rechaza por más nuevo en vez de dejarla caer y barrer
    /// el rectángulo entero.
    #[test]
    fn a_body_plan_needs_format_15() {
        const _: () = assert!(FORMAT_VERSION >= 15);
        let mut t = trajectory("T-15", 2);
        t.vehicle = kalmar();
        assert!(!t.vehicle.units[0].body.is_empty());
        let entries = encode(&t);
        let json: String = entries
            .iter()
            .map(|e| match &e.value {
                XRecordValue::String(s) => s.as_str(),
                other => panic!("{other:?}"),
            })
            .collect();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["version"], u64::from(FORMAT_VERSION));
        assert_eq!(value["vehicle"]["units"][0]["body"][1]["width"], 4.15);
        assert_eq!(decode(&entries).unwrap(), t);
        for old in [13, 14] {
            t.version = old;
            let err = decode(&encode(&t)).unwrap_err();
            assert!(
                err.contains("dañada") && err.contains("formato 15"),
                "{old}: {err}"
            );
        }
        // Sin planta de rectángulos, un registro anterior se sigue leyendo.
        t.vehicle.units[0].body.clear();
        t.version = 13;
        assert_eq!(decode(&encode(&t)).unwrap().version, 13);
    }

    /// Una trayectoria del Kalmar DRG450 de formato 13, tal como la escribió
    /// `main` (94e7bd6) con el Kalmar de entonces, sin planta en T: dos clics
    /// Libre en S, un arrastre que sigue al cursor, un Arco y una marcha
    /// atrás. Con el recorrido que da al resolverla, congelado otra vez desde
    /// que los clics Libre giran el volante detenido: los suyos son el arco
    /// tangente, sin S, con las ruedas traseras girando en su lugar.
    const FORMAT_13_KALMAR: &str = include_str!("../tests/fixtures/format-13-kalmar.json");
    const FORMAT_13_KALMAR_PATH: &str =
        include_str!("../tests/fixtures/format-13-kalmar-path.json");

    /// Anillos, vértices, área y perímetro del contorno exacto de una huella.
    fn outline_measures(rings: &[Vec<(f64, f64)>]) -> (usize, usize, f64, f64) {
        let mut area = 0.0;
        let mut perimeter = 0.0;
        for ring in rings {
            for (i, a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                area += (a.0 * b.1 - b.0 * a.1) / 2.0;
                perimeter += (b.0 - a.0).hypot(b.1 - a.1);
            }
        }
        (
            rings.len(),
            rings.iter().map(Vec::len).sum(),
            area,
            perimeter,
        )
    }

    /// Una trayectoria del Kalmar de antes de la planta en T conserva su
    /// vehículo, el rectángulo de 12,192 m, y se sigue leyendo y calculando:
    /// el recorrido congelado, y la huella (los anillos y vértices de su
    /// contorno exacto, y su área y su perímetro a 1e-9) que da la
    /// cinemática corregida de la dirección solo trasera. El Kalmar de ahora,
    /// en T, barre menos en esa misma trayectoria.
    #[test]
    fn an_old_kalmar_trajectory_still_opens_and_recomputes() {
        let t = opened(FORMAT_13_KALMAR);
        assert_eq!(t.version, 13);
        assert_eq!(t.vehicle.id, "ficha-portuario-kalmar-drg450");
        assert!(t.vehicle.units.iter().all(|u| u.body.is_empty()));
        assert_eq!(t.vehicle.units[0].width, 12.192);
        assert_same_segments(
            &crate::geometry::trajectory_path(&t).segments,
            &frozen(FORMAT_13_KALMAR_PATH),
        );
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs();
        let (rings, vertices, area, perimeter) =
            outline_measures(&crate::geometry::Geometry::of(&t).sweep.body);
        // Congelada de nuevo con la cinemática corregida de la dirección solo
        // trasera («Rear-only steering keeps the body on the path, without
        // ringing»): la carrocería va sobre el recorrido en cada postura. La
        // de la base oscilaba: su dirección llegaba a 76,12°, pasado el tope
        // de 68,19°, y cambiaba de sentido 3 047 veces (7 ahora), y la huella
        // tenía 5 865 vértices, 818,68416 m² y 152,66022 m de perímetro. Y de
        // nuevo con los clics Libre que giran detenidos; con los de la S,
        // 6 112 vértices, 818,55538 m² y 152,59086 m. Y otra vez cuando
        // contaron los neumáticos traseros que giran en su lugar donde la
        // curvatura cambia: antes, 6 101 vértices, 818,55935 m² y 152,59033 m.
        assert_eq!((rings, vertices), (1, 6110));
        assert!(close(area, 818.5644944171469), "{area}");
        assert!(close(perimeter, 152.59184782156115), "{perimeter}");
        // Guardada otra vez, es del formato de ahora y sigue sin planta en T.
        let again = Trajectory {
            version: FORMAT_VERSION,
            ..t.clone()
        };
        assert_eq!(decode(&encode(&again)).unwrap(), again);
        let now = Trajectory {
            vehicle: kalmar(),
            ..t
        };
        let (_, _, area_now, _) = outline_measures(&crate::geometry::Geometry::of(&now).sweep.body);
        assert!(area_now < area, "{area_now} vs {area}");
    }
}
