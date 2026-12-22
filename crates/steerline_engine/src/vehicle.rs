//! Modelo de vehículo: unidades, ejes y fuentes de las medidas.

use serde::{Deserialize, Serialize};

pub use crate::frame_steer::FrameSteer;

/// Tolerancia de las sumas de largos, en metros (5 mm).
const SUM_TOLERANCE: f64 = 0.005;
/// Holgura de redondeo al comparar los anchos de una planta de rectángulos
/// con el de la unidad y el de sus ruedas, en metros.
const WIDTH_TOLERANCE: f64 = 1e-9;

/// Sufijo del id del vehículo sin remolques (`Vehicle::without_trailers`).
pub const UNCOUPLED_ID_SUFFIX: &str = "-sin-remolque";
/// Sufijo del nombre del vehículo sin remolques.
pub const UNCOUPLED_NAME_SUFFIX: &str = " (sin remolque)";

/// Origen de una medida: documento, ubicación dentro de él y variante.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub document: String,
    pub locator: String,
    pub variant: Variant,
    /// Campos del vehículo que respalda esta fuente (`length`, `track`, ...).
    #[serde(default)]
    pub fields: Vec<String>,
    /// Regla o fórmula cuando el valor se derivó en vez de leerse.
    #[serde(default)]
    pub derived: Option<String>,
}

/// Variante de la que proviene la medida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Variant {
    Chile,
    OtherMarket(String),
    Standard,
}

/// Eje; `position` en metros detrás del frente de su unidad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Axle {
    pub position: f64,
    pub track: f64,
    pub tyre_width: f64,
}

impl Axle {
    /// Distancia del eje longitudinal al borde exterior de la huella de rueda.
    pub(crate) fn outer_edge(&self) -> f64 {
        self.track / 2.0 + self.tyre_width / 2.0
    }
}

/// Equipamiento y consigna en el centro del eje trasero, en radianes.
/// La contrafase coordina ambos ejes de un rígido. El mando manual de un
/// remolque es independiente del giro del tractor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RearSteering {
    /// Dirección exclusivamente trasera (grúa horquilla contrapesada): el eje
    /// delantero es motriz fijo (δ delantera = 0) y `Vehicle::max_steer` es el
    /// tope físico de giro de las ruedas traseras.
    RearOnly,
    /// Dirección por deslizamiento diferencial («skid-steer»): las cuatro ruedas
    /// permanecen fijas paralelas al chasis y el centro instantáneo de giro se
    /// sitúa sobre la mediatriz entre ambos ejes.
    SkidSteer,
    /// Articulación central permanente (rodillo tándem, cargador, camión
    /// articulado): cada bastidor lleva su eje, sin dirección propia, y gira
    /// con él alrededor de la unión. Se calcula como un cuerpo con ambos ejes
    /// en contrafase, el delantero a δ y el trasero a atan((a / b)·tan δ),
    /// con `a` y `b` las distancias de la unión a los ejes delantero y
    /// trasero: así, en giro estable, el centro de cada eje recorre el mismo
    /// radio que en la máquina real, y cada eje gira entero, con sus ruedas,
    /// alrededor de su centro. `Vehicle::max_steer` es el tope de δ.
    ArticulatedSymmetric {
        /// Metros del eje delantero a la unión, entre ambos ejes; sin
        /// valor, a media batalla (articulación simétrica).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        joint: Option<f64>,
    },
    /// Dirección delantera con articulación del bastidor (motoniveladora):
    /// el bastidor trasero lleva el eje trasero (el centro del tándem), sin
    /// dirección; el delantero gira en la unión hasta `max_articulation`, y
    /// sus ruedas giran respecto de él hasta `Vehicle::max_steer`. Primero
    /// giran las ruedas y, con ellas a tope, se dobla el bastidor
    /// (`frame_steer`). Se dibuja con sus dos bastidores (`Frame::halves`).
    ArticulatedFrontSteer {
        /// Metros del eje delantero a la unión, entre ambos ejes.
        joint: f64,
        /// Tope de la articulación, en radianes.
        max_articulation: f64,
    },
    CounterPhase {
        front_lock: f64,
        rear_lock: f64,
        #[serde(default)]
        enabled: bool,
    },
    Manual {
        max_angle: f64,
        /// Positivo a la izquierda respecto del rumbo de la unidad arrastrada.
        #[serde(default)]
        angle: f64,
    },
    /// Ejes de una unidad arrastrada que giran con la articulación (el último
    /// de un bus biarticulado): al revés que ella, `ratio` veces el ángulo
    /// que forma con la unidad que la arrastra, sin pasar de
    /// `MAX_ARTICULATION_STEER`.
    ByArticulation { ratio: f64 },
    /// Carga apoyada en dos soportes giratorios (los troncos de un camión
    /// maderero): el de la unidad que tira, que es su enganche, y el del
    /// remolque que la sigue, a `Unit::towed_from_hitch` de aquel, donde la
    /// carga tiene su «eje trasero». La carga no lleva ruedas: las lleva el
    /// remolque, la unidad siguiente. Una lanza telescópica lo une a la unidad
    /// que tira, `hitch` metros detrás del soporte de esta, y se alarga y se
    /// acorta para que la distancia entre los soportes no cambie. Guía el eje
    /// delantero del remolque o, si este solo lleva los ejes que van bajo su
    /// soporte, esos ejes: apuntan siempre a su enganche (`kinematics::reach`).
    Reach { hitch: f64 },
}

/// Lo más que giran los ejes dirigidos por la articulación
/// (`RearSteering::ByArticulation`), en radianes: 60°.
pub(crate) const MAX_ARTICULATION_STEER: f64 = std::f64::consts::FRAC_PI_3;

/// Lo menos que mide una lanza telescópica con el vehículo recto, de su
/// enganche al eje que guía, y lo menos que va ese eje por delante del trasero
/// de su remolque, en metros: más cerca, apuntarían a cualquier lado.
pub const MIN_REACH: f64 = 0.5;
/// Holgura (m) de los topes de `MIN_REACH`: el redondeo de una suma.
const REACH_ROUNDING: f64 = 1e-9;

impl RearSteering {
    fn validate(self, index: usize, unit_count: usize) -> Result<(), RearSteeringError> {
        use RearSteeringError as E;
        let valid_rear_lock = |value: f64| value > 0.0 && value < std::f64::consts::FRAC_PI_2;
        match self {
            Self::RearOnly if index != 0 || unit_count != 1 => Err(E::RearOnlyNeedsRigid),
            Self::RearOnly => Ok(()),
            Self::SkidSteer if index != 0 || unit_count != 1 => Err(E::SkidSteerNeedsRigid),
            Self::SkidSteer => Ok(()),
            Self::ArticulatedSymmetric { .. } if index != 0 || unit_count != 1 => {
                Err(E::ArticulationNeedsOneBody)
            }
            // La posición de la unión se valida con la batalla (`Vehicle::validate`).
            Self::ArticulatedSymmetric { .. } => Ok(()),
            Self::ArticulatedFrontSteer { .. } if index != 0 || unit_count != 1 => {
                Err(E::ArticulationNeedsOneBody)
            }
            // La unión y el tope, con la batalla y las ruedas (`Vehicle::validate`).
            Self::ArticulatedFrontSteer { .. } => Ok(()),
            Self::CounterPhase { .. } if index != 0 || unit_count != 1 => {
                Err(E::CounterPhaseNeedsRigid)
            }
            Self::CounterPhase {
                front_lock,
                rear_lock,
                ..
            } => {
                if !(front_lock > 0.0 && front_lock < 80_f64.to_radians()) {
                    return Err(E::FrontLockRange);
                }
                if !valid_rear_lock(rear_lock) {
                    return Err(E::RearLockRange);
                }
                let ratio = rear_lock.tan() / front_lock.tan();
                if !ratio.is_finite() || ratio == 0.0 {
                    return Err(E::LockRatio);
                }
                Ok(())
            }
            Self::Manual { .. } if index == 0 => Err(E::ManualNeedsTowedUnit),
            Self::Manual { max_angle, angle } => {
                if !valid_rear_lock(max_angle) {
                    return Err(E::MaxAngleRange);
                }
                validate_manual_angle(angle, max_angle)
            }
            Self::ByArticulation { .. } if index == 0 => Err(E::ArticulationSteerNeedsTowedUnit),
            Self::ByArticulation { ratio } if ratio > 0.0 && ratio <= 2.0 => Ok(()),
            Self::ByArticulation { .. } => Err(E::ArticulationSteerRange),
            // La carga va entre la unidad que tira y el remolque que la lleva.
            Self::Reach { .. } if index == 0 || index + 1 == unit_count => {
                Err(E::ReachNeedsTrailer)
            }
            // Lo que mide la lanza, con las medidas de la carga y del remolque
            // (`Vehicle::validate`).
            Self::Reach { hitch } if hitch.is_finite() && hitch > 0.0 => Ok(()),
            Self::Reach { .. } => Err(E::ReachRange),
        }
    }
}

fn validate_manual_angle(angle: f64, max_angle: f64) -> Result<(), RearSteeringError> {
    if angle.is_finite() && angle.abs() <= max_angle {
        Ok(())
    } else {
        Err(RearSteeringError::AngleOverLimit {
            angle,
            limit: max_angle,
        })
    }
}

/// Por qué no sirve la dirección trasera de una unidad, o un cambio en ella.
/// Los ángulos van en radianes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RearSteeringError {
    RearOnlyNeedsRigid,
    SkidSteerNeedsRigid,
    ArticulationNeedsOneBody,
    CounterPhaseNeedsRigid,
    /// `front_lock` fuera de (0°, 80°).
    FrontLockRange,
    /// `rear_lock` fuera de (0°, 90°).
    RearLockRange,
    /// La relación entre los dos topes no es un número útil.
    LockRatio,
    /// `max_articulation` de una dirección delantera con articulación fuera
    /// de (0, `limit`): con ella a tope y las ruedas a tope, la marcha del eje
    /// delantero queda a 90° del bastidor trasero o más, o su ángulo
    /// equivalente pasa de 80°.
    ArticulationRange {
        limit: f64,
    },
    ManualNeedsTowedUnit,
    /// `max_angle` fuera de (0°, 90°).
    MaxAngleRange,
    /// La consigna del bogie pasa de su tope.
    AngleOverLimit {
        angle: f64,
        limit: f64,
    },
    ArticulationSteerNeedsTowedUnit,
    /// `ratio` fuera de (0, 2].
    ArticulationSteerRange,
    /// La carga de una lanza telescópica no va entre la unidad que tira y el
    /// remolque que la lleva.
    ReachNeedsTrailer,
    /// La lanza, con el vehículo recto, mide menos de `MIN_REACH`, de su
    /// enganche al eje que guía.
    ReachRange,
    /// El remolque de la carga no gira sobre el soporte de esta: ella no lo
    /// lleva en su «eje trasero» (`hitch_from_rear_axle` distinto de 0) o,
    /// sin eje delantero, sus ejes no van bajo el soporte (`towed_from_hitch`
    /// distinto de 0).
    ReachBunk,
    /// El remolque de una carga con dirección trasera propia: sus ejes ruedan
    /// adonde los lleva la lanza.
    ReachTrailerSteering,
    /// La unidad no tiene contrafase que activar.
    NoCounterPhase,
    /// La unidad no tiene mando manual del eje trasero.
    NoManual,
}

/// El texto del motor, con los nombres de campo de los archivos: el que leen
/// sus pruebas y sus herramientas. El complemento dice cada caso en el idioma
/// del usuario.
impl std::fmt::Display for RearSteeringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use RearSteeringError as E;
        match self {
            E::RearOnlyNeedsRigid => f.write_str(
                "la dirección exclusivamente trasera requiere un vehículo rígido con un solo cuerpo",
            ),
            E::SkidSteerNeedsRigid => f.write_str(
                "la dirección por deslizamiento requiere un vehículo rígido con un solo cuerpo",
            ),
            E::ArticulationNeedsOneBody => {
                f.write_str("la articulación central requiere un vehículo representado en un cuerpo")
            }
            E::CounterPhaseNeedsRigid => {
                f.write_str("la contrafase requiere un vehículo rígido con un solo cuerpo")
            }
            E::FrontLockRange => f.write_str("front_lock debe estar entre 0° y 80° excluidos"),
            E::RearLockRange => f.write_str("rear_lock debe estar entre 0° y 90° excluidos"),
            E::LockRatio => f.write_str("relación entre los topes de dirección fuera de rango"),
            E::ArticulationRange { limit } => write!(
                f,
                "max_articulation debe estar entre 0° y {} excluidos",
                degrees(*limit)
            ),
            E::ManualNeedsTowedUnit => {
                f.write_str("el mando manual del bogie requiere una unidad remolcada")
            }
            E::MaxAngleRange => f.write_str("max_angle debe estar entre 0° y 90° excluidos"),
            E::AngleOverLimit { angle, limit } => write!(
                f,
                "el ángulo {} supera el límite de ±{}",
                degrees(*angle),
                degrees(*limit)
            ),
            E::ArticulationSteerNeedsTowedUnit => {
                f.write_str("el giro de los ejes por la articulación requiere una unidad remolcada")
            }
            E::ArticulationSteerRange => {
                f.write_str("ratio debe ser mayor que 0 y no pasar de 2")
            }
            E::ReachNeedsTrailer => f.write_str(
                "la carga de una lanza telescópica va entre la unidad que tira y el remolque que la lleva",
            ),
            E::ReachRange => write!(
                f,
                "hitch debe ser mayor que 0 y dejar al menos {} m de lanza hasta el eje guiado",
                num(MIN_REACH)
            ),
            E::ReachBunk => f.write_str(
                "hitch_from_rear_axle de la carga debe ser 0 y, si su remolque no lleva steer_axle, también towed_from_hitch del remolque",
            ),
            E::ReachTrailerSteering => f.write_str("no se admite en el remolque de una carga"),
            E::NoCounterPhase => {
                f.write_str("Esta unidad carece de dirección trasera en contrafase.")
            }
            E::NoManual => f.write_str("Esta unidad carece de mando manual del eje trasero."),
        }
    }
}

/// Por qué un vehículo no sirve, lo que comprueba `Vehicle::validate`. Las
/// unidades se cuentan desde 1 y `field` es el nombre del campo en los
/// archivos (`rear_overhang`, `steer_axle.track`).
#[derive(Debug, Clone, PartialEq)]
pub enum VehicleError {
    NoUnits,
    /// `max_steer` fuera de (0°, 80°), en radianes.
    MaxSteer {
        value: f64,
    },
    /// `max_articulation` no es finito o es negativo.
    MaxArticulation {
        value: f64,
    },
    RearSteering {
        unit: usize,
        error: RearSteeringError,
    },
    /// Un campo que debe ser finito (el voladizo de una unidad arrastrada).
    NotFinite {
        unit: usize,
        field: &'static str,
        value: f64,
    },
    /// Un campo que debe ser positivo.
    NotPositive {
        unit: usize,
        field: &'static str,
        value: f64,
    },
    /// Un campo que debe ser finito y no negativo.
    Negative {
        unit: usize,
        field: &'static str,
        value: f64,
    },
    /// `height.metres` no es un número positivo.
    Height {
        unit: usize,
        value: f64,
    },
    /// Una altura con procedencia sin documento o sin ubicación.
    HeightSource {
        unit: usize,
    },
    /// Una altura de referencia sin su regla.
    HeightRule {
        unit: usize,
    },
    /// La primera unidad no tiene eje delantero.
    MissingSteerAxle,
    /// El eje delantero no está a `front_overhang` del frente.
    SteerAxleAtFront {
        position: f64,
        front_overhang: f64,
    },
    /// La distancia entre ejes de la primera unidad no es positiva.
    Wheelbase {
        value: f64,
    },
    /// La unión de la articulación central queda fuera de los ejes.
    Joint {
        wheelbase: f64,
        joint: f64,
    },
    /// Una unidad arrastrada con eje delantero, sin ser el remolque de una
    /// carga (`RearSteering::Reach`).
    SteerAxleOnTowed {
        unit: usize,
    },
    /// El eje delantero del remolque de una carga, el que guía la lanza, va
    /// detrás del soporte de ella o a menos de `MIN_REACH` del eje trasero.
    GuidedAxle {
        unit: usize,
    },
    /// El voladizo delantero de una unidad arrastrada no sale del enganche.
    TowedFront {
        unit: usize,
        front_overhang: f64,
        from_hitch: f64,
    },
    /// Una unidad arrastrada sin `towed_from_hitch` positivo (en el remolque
    /// de una carga puede ser 0).
    TowedFromHitch {
        unit: usize,
        value: Option<f64>,
    },
    /// Una unidad que arrastra otra sin `hitch_from_rear_axle` finito.
    Hitch {
        unit: usize,
        value: Option<f64>,
    },
    /// Los voladizos y la distancia entre ejes no suman el largo.
    Length {
        unit: usize,
        total: f64,
        length: f64,
    },
    /// La planta de rectángulos de la unidad (`body`) no sirve.
    Body {
        unit: usize,
        error: BodyError,
    },
}

/// Por qué no sirve la planta de rectángulos de una unidad (`Unit::body`).
/// Las medidas van en metros.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BodyError {
    /// El rectángulo `part` (desde 1) no va de `from` a `to` con
    /// 0 ≤ from < to ≤ length, o su ancho no es positivo y finito.
    Part {
        part: usize,
        from: f64,
        to: f64,
        width: f64,
    },
    /// Ningún rectángulo cubre la unidad a `at` metros de su frente.
    Gap { at: f64 },
    /// El rectángulo más ancho no mide `width`, el ancho de la unidad.
    Width { widest: f64, width: f64 },
    /// Una planta de rectángulos con chaflán: sus esquinas son vivas.
    Chamfer,
    /// A la altura del eje `axle` (`steer_axle` o `rear_axle`) la planta
    /// mide `width`, menos que sus ruedas de borde a borde (`wheels`).
    Wheels {
        axle: &'static str,
        width: f64,
        wheels: f64,
    },
}

/// El texto del motor, con los nombres de campo de los archivos.
impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BodyError::Part {
                part,
                from,
                to,
                width,
            } => write!(
                f,
                "el rectángulo {part} debe ir de from a to dentro del largo, con from menor que to, y tener un width positivo (va de {} a {} y mide {})",
                num(*from),
                num(*to),
                num(*width)
            ),
            BodyError::Gap { at } => write!(
                f,
                "ningún rectángulo cubre la unidad a {} m de su frente",
                num(micrometres(*at))
            ),
            BodyError::Width { widest, width } => write!(
                f,
                "el rectángulo más ancho mide {}, no el width de la unidad ({})",
                num(*widest),
                num(*width)
            ),
            BodyError::Chamfer => {
                f.write_str("una planta de rectángulos lleva esquinas vivas: corner_chamfer debe ser 0")
            }
            BodyError::Wheels {
                axle,
                width,
                wheels,
            } => write!(
                f,
                "a la altura de {axle} mide {}, menos que sus ruedas ({})",
                num(micrometres(*width)),
                num(micrometres(*wheels))
            ),
        }
    }
}

/// `x` metros sin los restos de redondeo de una suma: al micrómetro.
fn micrometres(x: f64) -> f64 {
    if x.is_finite() {
        (x * 1e6).round() / 1e6
    } else {
        x
    }
}

/// El texto del motor, con los nombres de campo de los archivos: el que leen
/// sus pruebas y sus herramientas. El complemento dice cada caso en el idioma
/// del usuario.
impl std::fmt::Display for VehicleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use VehicleError as E;
        match self {
            E::NoUnits => f.write_str("units: el vehículo no tiene unidades"),
            E::MaxSteer { value } => {
                write!(f, "max_steer: {} fuera del rango (0°, 80°)", degrees(*value))
            }
            E::MaxArticulation { value } => write!(
                f,
                "max_articulation: debe ser finito y no negativo (vale {})",
                num(*value)
            ),
            E::RearSteering { unit, error } => write!(f, "unit {unit}: rear_steering: {error}"),
            E::NotFinite { unit, field, value } => {
                write!(f, "unit {unit}: {field} debe ser finito (vale {})", num(*value))
            }
            E::NotPositive { unit, field, value } => {
                write!(f, "unit {unit}: {field} debe ser positivo (vale {})", num(*value))
            }
            E::Negative { unit, field, value } => write!(
                f,
                "unit {unit}: {field} debe ser finito y no negativo (vale {})",
                num(*value)
            ),
            E::Height { unit, value } => write!(
                f,
                "unit {unit}: height.metres debe ser un número positivo (vale {})",
                num(*value)
            ),
            E::HeightSource { unit } => write!(
                f,
                "unit {unit}: la altura requiere fuente y ubicación (height.document y height.locator)"
            ),
            E::HeightRule { unit } => write!(
                f,
                "unit {unit}: una altura de referencia requiere su regla (height.derived)"
            ),
            E::MissingSteerAxle => f.write_str("unit 1: steer_axle es obligatorio"),
            E::SteerAxleAtFront {
                position,
                front_overhang,
            } => write!(
                f,
                "unit 1: steer_axle.position ({}) debe igualar front_overhang ({})",
                num(*position),
                num(*front_overhang)
            ),
            E::Wheelbase { value } => write!(
                f,
                "unit 1: wheelbase (rear_axle.position − steer_axle.position) debe ser positivo (vale {})",
                num(*value)
            ),
            E::Joint { wheelbase, joint } => write!(
                f,
                "unit 1: rear_steering: la unión de la articulación (joint) debe quedar entre los dos ejes, a más de 0 m y a menos de {} m del eje delantero (vale {})",
                num(*wheelbase),
                num(*joint)
            ),
            E::SteerAxleOnTowed { unit } => write!(
                f,
                "unit {unit}: steer_axle solo se admite en la unidad 1 o en el remolque de una carga"
            ),
            E::GuidedAxle { unit } => write!(
                f,
                "unit {unit}: steer_axle debe ir en el soporte de la carga o delante de él, y al menos {} m delante del eje trasero",
                num(MIN_REACH)
            ),
            E::TowedFront {
                unit,
                front_overhang,
                from_hitch,
            } => write!(
                f,
                "unit {unit}: front_overhang ({}) debe ser rear_axle.position − towed_from_hitch ({}): en una unidad arrastrada se mide desde el enganche",
                num(*front_overhang),
                num(*from_hitch)
            ),
            E::TowedFromHitch { unit, value } => write!(
                f,
                "unit {unit}: towed_from_hitch es obligatorio y positivo en una unidad arrastrada ({})",
                given(*value)
            ),
            E::Hitch { unit, value } => write!(
                f,
                "unit {unit}: hitch_from_rear_axle es obligatorio y finito si arrastra la unidad {} ({})",
                unit + 1,
                given(*value)
            ),
            E::Length {
                unit,
                total,
                length,
            } => write!(
                f,
                "unit {unit}: front_overhang + distancia entre ejes + rear_overhang = {} no coincide con length = {} (revisar rear_overhang)",
                format!("{total:.3}").replace('.', ","),
                format!("{length:.3}").replace('.', ",")
            ),
            E::Body { unit, error } => write!(f, "unit {unit}: body: {error}"),
        }
    }
}

/// Procedencia de la altura de una unidad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeightBasis {
    /// La ficha del fabricante para la variante.
    Published,
    /// La altura de un vehículo de diseño de una norma.
    Design,
    /// Tomada de otro vehículo o de otra edición: lleva su regla (`derived`).
    Reference,
    /// Declarada por el usuario (vehículo propio).
    Declared,
}

/// La altura total de una unidad, del suelo al punto más alto, y de dónde
/// sale, con las mismas reglas que las demás medidas (`Source`): el
/// documento, dónde dice el valor y, si se deriva o se supone, la regla. Una
/// altura nunca es menor que la real: entre dos valores posibles, se toma el
/// mayor. En un vehículo propio basta `metres`; sin `basis`, la ficha dice
/// «sin fuente».
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BodyHeight {
    pub metres: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<HeightBasis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derived: Option<String>,
}

impl BodyHeight {
    /// Una altura sin fuente: la que se escribe a mano en un vehículo propio.
    pub fn declared(metres: f64) -> Self {
        BodyHeight {
            metres,
            basis: Some(HeightBasis::Declared),
            document: None,
            locator: None,
            derived: None,
        }
    }
}

/// Un rectángulo de la planta de cálculo de una unidad (`Unit::body`),
/// centrado en su eje: de `from` a `to` metros detrás de su frente y de
/// `width` metros de ancho.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BodyPart {
    pub from: f64,
    pub to: f64,
    pub width: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub length: f64,
    pub width: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<BodyHeight>,
    pub front_overhang: f64,
    pub rear_overhang: f64,
    pub corner_chamfer: f64,
    /// La planta de cálculo cuando no es un rectángulo: rectángulos
    /// (`BodyPart`), en cualquier orden y quizá traslapados, que cubren el
    /// largo sin huecos; el más ancho mide `width` y, a la altura de cada
    /// eje, la planta no es más angosta que sus ruedas. Sus esquinas son
    /// vivas (`corner_chamfer` = 0). Vacía, la planta es el rectángulo de
    /// `length` por `width`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub body: Vec<BodyPart>,
    /// La primera unidad y, si lo lleva, el remolque de una lanza telescópica
    /// (`RearSteering::Reach`), que guía ese eje.
    pub steer_axle: Option<Axle>,
    /// Eje equivalente (centro del tándem).
    pub rear_axle: Axle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rear_steering: Option<RearSteering>,
    /// Metros hacia atrás (+) del eje trasero, si arrastra otra unidad.
    pub hitch_from_rear_axle: Option<f64>,
    /// Metros del enganche anterior a este eje trasero (unidades arrastradas).
    pub towed_from_hitch: Option<f64>,
}

/// Silueta lateral genérica con que se dibuja el vehículo. Es una elección de
/// dibujo, no una medida: no lleva fuente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Silhouette {
    Auto,
    Bus,
    Camion,
    Semirremolque,
    BusArticulado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: String,
    pub name: String,
    /// Clase DTPM o de norma.
    pub class: String,
    pub units: Vec<Unit>,
    /// Ángulo máximo de dirección, en radianes.
    pub max_steer: f64,
    pub max_articulation: Option<f64>,
    /// Silueta del dibujo; si falta, se deduce (ver `silhouette_kind`).
    #[serde(default, rename = "silueta", skip_serializing_if = "Option::is_none")]
    pub silhouette: Option<Silhouette>,
    pub sources: Vec<Source>,
}

/// Lo que trae una medida opcional, para un mensaje: «falta» o «vale x».
fn given(value: Option<f64>) -> String {
    match value {
        None => "falta".into(),
        Some(x) => format!("vale {}", num(x)),
    }
}

/// `x` para un mensaje, con coma decimal: «-1,5». Un valor que no es finito
/// se dice con palabras.
fn num(x: f64) -> String {
    if x.is_nan() {
        "no es un número".into()
    } else if x.is_infinite() {
        if x > 0.0 {
            "infinito"
        } else {
            "menos infinito"
        }
        .into()
    } else if x == 0.0 {
        "0".into()
    } else {
        x.to_string().replace('.', ",")
    }
}

/// Un ángulo en radianes para un mensaje, en grados con dos decimales.
fn degrees(x: f64) -> String {
    if x.is_finite() {
        format!("{:.2}°", x.to_degrees()).replace('.', ",")
    } else {
        num(x)
    }
}

impl Unit {
    /// Fija el modo de un rígido que tiene dirección coordinada en ambos ejes.
    pub fn set_counterphase(&mut self, active: bool) -> Result<(), RearSteeringError> {
        let Some(RearSteering::CounterPhase { enabled, .. }) = &mut self.rear_steering else {
            return Err(RearSteeringError::NoCounterPhase);
        };
        *enabled = active;
        Ok(())
    }

    /// Consigna manual del bogie respecto de su propio cuerpo. Un eje fijo lleva cero.
    pub fn manual_rear_steer(&self) -> f64 {
        match self.rear_steering {
            Some(RearSteering::Manual { angle, .. }) => angle,
            _ => 0.0,
        }
    }

    /// Si la unidad es la carga de una lanza telescópica
    /// (`RearSteering::Reach`): no lleva ruedas, van en el remolque que la
    /// sigue.
    pub fn is_load(&self) -> bool {
        matches!(self.rear_steering, Some(RearSteering::Reach { .. }))
    }

    pub fn set_manual_rear_steer(&mut self, requested: f64) -> Result<(), RearSteeringError> {
        let Some(RearSteering::Manual { max_angle, angle }) = &mut self.rear_steering else {
            return Err(RearSteeringError::NoManual);
        };
        validate_manual_angle(requested, *max_angle)?;
        *angle = requested;
        Ok(())
    }

    /// El ancho de la planta de cálculo a `x` metros detrás del frente: el
    /// del rectángulo más ancho de `body` que pasa por ahí o, sin ellos,
    /// `width` (sin contar el chaflán). Fuera de la unidad, 0.
    pub fn width_at(&self, x: f64) -> f64 {
        if self.body.is_empty() {
            return if (0.0..=self.length).contains(&x) {
                self.width
            } else {
                0.0
            };
        }
        self.body
            .iter()
            .filter(|part| (part.from..=part.to).contains(&x))
            .map(|part| part.width)
            .fold(0.0, f64::max)
    }

    /// Los tramos de la planta de rectángulos (`body`), de adelante hacia
    /// atrás: desde y hasta dónde (metros detrás del frente) y su ancho, el
    /// del rectángulo más ancho que los cubre. Dos tramos seguidos del mismo
    /// ancho son uno. Sin planta de rectángulos, ninguno.
    pub(crate) fn body_steps(&self) -> Vec<(f64, f64, f64)> {
        let mut stations: Vec<f64> = self.body.iter().flat_map(|p| [p.from, p.to]).collect();
        stations.sort_by(f64::total_cmp);
        stations.dedup();
        let mut steps: Vec<(f64, f64, f64)> = Vec::new();
        for pair in stations.windows(2) {
            let width = self.width_at((pair[0] + pair[1]) / 2.0);
            match steps.last_mut() {
                Some(last) if last.2 == width => last.1 = pair[1],
                _ => steps.push((pair[0], pair[1], width)),
            }
        }
        steps
    }

    /// Por qué no sirve `body` en esta unidad, si no sirve. Sin rectángulos,
    /// la planta es la de siempre.
    fn body_error(&self) -> Option<BodyError> {
        if self.body.is_empty() {
            return None;
        }
        for (i, part) in self.body.iter().enumerate() {
            let along = part.from.is_finite()
                && part.to.is_finite()
                && 0.0 <= part.from
                && part.from < part.to
                && part.to <= self.length;
            if !(along && part.width.is_finite() && part.width > 0.0) {
                return Some(BodyError::Part {
                    part: i + 1,
                    from: part.from,
                    to: part.to,
                    width: part.width,
                });
            }
        }
        let mut spans: Vec<(f64, f64)> = self.body.iter().map(|p| (p.from, p.to)).collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut reach = 0.0;
        for (from, to) in spans {
            if from > reach {
                return Some(BodyError::Gap { at: reach });
            }
            reach = f64::max(reach, to);
        }
        if reach < self.length {
            return Some(BodyError::Gap { at: reach });
        }
        let widest = self.body.iter().map(|p| p.width).fold(0.0, f64::max);
        if (widest - self.width).abs() > WIDTH_TOLERANCE {
            return Some(BodyError::Width {
                widest,
                width: self.width,
            });
        }
        if self.corner_chamfer != 0.0 {
            return Some(BodyError::Chamfer);
        }
        let axles = self
            .steer_axle
            .iter()
            .map(|a| ("steer_axle", a))
            .chain(std::iter::once(("rear_axle", &self.rear_axle)));
        for (axle, a) in axles {
            let width = self.width_at(a.position);
            let wheels = a.track + a.tyre_width;
            if width + WIDTH_TOLERANCE < wheels {
                return Some(BodyError::Wheels {
                    axle,
                    width,
                    wheels,
                });
            }
        }
        None
    }

    /// Referencia delantera para medir la distancia entre ejes: el eje
    /// direccional si existe, o el frente efectivo (voladizo delantero).
    fn front_reference(&self) -> f64 {
        self.steer_axle
            .as_ref()
            .map_or(self.front_overhang, |a| a.position)
    }
}

impl Vehicle {
    /// La silueta que se dibuja: la del campo, o una deducida de las unidades.
    /// Una unidad es un auto si mide 6 m o menos, si no un bus; con dos o más,
    /// un semirremolque si el enganche de la primera no queda detrás de su eje
    /// trasero, si no un bus articulado.
    pub fn silhouette_kind(&self) -> Silhouette {
        if let Some(kind) = self.silhouette {
            return kind;
        }
        match self.units.as_slice() {
            [] => Silhouette::Bus,
            [one] if one.length <= 6.0 => Silhouette::Auto,
            [_] => Silhouette::Bus,
            [first, ..] if first.hitch_from_rear_axle.unwrap_or(0.0) <= 0.0 => {
                Silhouette::Semirremolque
            }
            _ => Silhouette::BusArticulado,
        }
    }

    /// El id del vehículo de la biblioteca del que sale este: el de un
    /// vehículo sin remolques (`without_trailers`, `{id}-sin-remolque`) es el
    /// del completo, y los demás, el suyo. Las vistas y los modelos 3D lo
    /// usan para dibujar la unidad delantera como la del completo.
    pub fn catalogue_id(&self) -> &str {
        self.id
            .strip_suffix(UNCOUPLED_ID_SUFFIX)
            .unwrap_or(&self.id)
    }

    /// El mismo vehículo sin remolques: solo la unidad delantera (el tractor),
    /// con sus medidas y fuentes. `None` si es rígido (una sola unidad). Su id
    /// es `{id}-sin-remolque` y su nombre `{nombre} (sin remolque)`. Sin
    /// articulación que limitar, `max_articulation` queda vacío; un tracto sigue
    /// dibujándose como tracto y los demás toman la silueta de la unidad sola.
    pub fn without_trailers(&self) -> Option<Vehicle> {
        if self.units.len() < 2 {
            return None;
        }
        // Un tracto sigue dibujándose como tracto (con su quinta rueda). En lo
        // demás se conserva la silueta nombrada y, si no hay, se deduce de la
        // unidad sola (`silhouette_kind`); la de bus articulado no sirve a una.
        let silhouette = match (self.silhouette, self.silhouette_kind()) {
            (_, Silhouette::Semirremolque) => Some(Silhouette::Semirremolque),
            (Some(Silhouette::BusArticulado), _) => None,
            (named, _) => named,
        };
        Some(Vehicle {
            id: format!("{}{UNCOUPLED_ID_SUFFIX}", self.id),
            name: format!("{}{UNCOUPLED_NAME_SUFFIX}", self.name),
            class: self.class.clone(),
            units: vec![self.units[0].clone()],
            max_steer: self.max_steer,
            max_articulation: None,
            silhouette,
            sources: self.sources.clone(),
        })
    }

    pub fn validate(&self) -> Result<(), VehicleError> {
        use VehicleError as E;
        if self.units.is_empty() {
            return Err(E::NoUnits);
        }
        if !(self.max_steer > 0.0 && self.max_steer < 80f64.to_radians()) {
            return Err(E::MaxSteer {
                value: self.max_steer,
            });
        }
        if let Some(a) = self.max_articulation {
            if !(a.is_finite() && a >= 0.0) {
                return Err(E::MaxArticulation { value: a });
            }
        }
        for (i, u) in self.units.iter().enumerate() {
            let n = i + 1;
            if let Some(steering) = u.rear_steering {
                steering
                    .validate(i, self.units.len())
                    .map_err(|error| E::RearSteering { unit: n, error })?;
            }
            // En una unidad arrastrada, el voladizo delantero se mide desde el
            // enganche y puede ser negativo: su frente queda detrás de él.
            let towed = i > 0;
            for (name, v) in [
                ("length", u.length),
                ("width", u.width),
                ("front_overhang", u.front_overhang),
                ("rear_overhang", u.rear_overhang),
            ] {
                if towed && name == "front_overhang" {
                    if !v.is_finite() {
                        return Err(E::NotFinite {
                            unit: n,
                            field: name,
                            value: v,
                        });
                    }
                    continue;
                }
                if !(v.is_finite() && v > 0.0) {
                    return Err(E::NotPositive {
                        unit: n,
                        field: name,
                        value: v,
                    });
                }
            }
            if !(u.corner_chamfer.is_finite() && u.corner_chamfer >= 0.0) {
                return Err(E::Negative {
                    unit: n,
                    field: "corner_chamfer",
                    value: u.corner_chamfer,
                });
            }
            if let Some(height) = &u.height {
                if !(height.metres.is_finite() && height.metres > 0.0) {
                    return Err(E::Height {
                        unit: n,
                        value: height.metres,
                    });
                }
                let given = |s: &Option<String>| s.as_deref().is_some_and(|s| !s.trim().is_empty());
                let sourced = matches!(
                    height.basis,
                    Some(HeightBasis::Published | HeightBasis::Design | HeightBasis::Reference)
                );
                if sourced && !(given(&height.document) && given(&height.locator)) {
                    return Err(E::HeightSource { unit: n });
                }
                if height.basis == Some(HeightBasis::Reference) && !given(&height.derived) {
                    return Err(E::HeightRule { unit: n });
                }
            }
            let axles = u
                .steer_axle
                .iter()
                .map(|a| {
                    (
                        a,
                        [
                            "steer_axle.position",
                            "steer_axle.track",
                            "steer_axle.tyre_width",
                        ],
                    )
                })
                .chain(std::iter::once((
                    &u.rear_axle,
                    [
                        "rear_axle.position",
                        "rear_axle.track",
                        "rear_axle.tyre_width",
                    ],
                )));
            for (a, [position, track, tyre_width]) in axles {
                if !(a.position.is_finite() && a.position >= 0.0) {
                    return Err(E::Negative {
                        unit: n,
                        field: position,
                        value: a.position,
                    });
                }
                if !(a.track.is_finite() && a.track >= 0.0) {
                    return Err(E::Negative {
                        unit: n,
                        field: track,
                        value: a.track,
                    });
                }
                let tyre = a.tyre_width;
                if u.is_load() {
                    // Sobre soportes, sin neumáticos: valen 0.
                    if !(tyre.is_finite() && tyre >= 0.0) {
                        return Err(E::Negative {
                            unit: n,
                            field: tyre_width,
                            value: tyre,
                        });
                    }
                } else if !(tyre.is_finite() && tyre > 0.0) {
                    return Err(E::NotPositive {
                        unit: n,
                        field: tyre_width,
                        value: tyre,
                    });
                }
            }
            if i == 0 {
                match &u.steer_axle {
                    None => return Err(E::MissingSteerAxle),
                    Some(a) if (a.position - u.front_overhang).abs() > SUM_TOLERANCE => {
                        return Err(E::SteerAxleAtFront {
                            position: a.position,
                            front_overhang: u.front_overhang,
                        });
                    }
                    _ => {}
                }
                let wheelbase = u.rear_axle.position - u.front_reference();
                if !(wheelbase.is_finite() && wheelbase > 0.0) {
                    return Err(E::Wheelbase { value: wheelbase });
                }
                if let Some(
                    RearSteering::ArticulatedSymmetric { joint: Some(joint) }
                    | RearSteering::ArticulatedFrontSteer { joint, .. },
                ) = u.rear_steering
                {
                    if !(joint.is_finite() && joint > 0.0 && joint < wheelbase) {
                        return Err(E::Joint { wheelbase, joint });
                    }
                }
                if let Some(RearSteering::ArticulatedFrontSteer {
                    joint,
                    max_articulation,
                }) = u.rear_steering
                {
                    let limit =
                        FrameSteer::articulation_limit(joint, wheelbase - joint, self.max_steer);
                    if !(max_articulation > 0.0 && max_articulation < limit) {
                        return Err(E::RearSteering {
                            unit: 1,
                            error: RearSteeringError::ArticulationRange { limit },
                        });
                    }
                }
            } else {
                let carrier = self.units[i - 1].is_load();
                if u.steer_axle.is_some() && !carrier {
                    return Err(E::SteerAxleOnTowed { unit: n });
                }
                match u.towed_from_hitch {
                    // Los ejes de un remolque de poste van bajo su soporte.
                    Some(t) if t.is_finite() && (t > 0.0 || carrier && t == 0.0) => {
                        let from_hitch = u.rear_axle.position - t;
                        if (u.front_overhang - from_hitch).abs() > SUM_TOLERANCE {
                            return Err(E::TowedFront {
                                unit: n,
                                front_overhang: u.front_overhang,
                                from_hitch,
                            });
                        }
                    }
                    other => {
                        return Err(E::TowedFromHitch {
                            unit: n,
                            value: other,
                        })
                    }
                }
                self.validate_load(i - 1)?;
            }
            if n < self.units.len() {
                match u.hitch_from_rear_axle {
                    Some(h) if h.is_finite() => {}
                    other => {
                        return Err(E::Hitch {
                            unit: n,
                            value: other,
                        })
                    }
                }
            }
            // En una unidad arrastrada, `front_overhang` llega hasta el enganche
            // aunque lleve eje delantero.
            let reference = if i == 0 {
                u.front_reference()
            } else {
                u.front_overhang
            };
            let total = u.front_overhang + (u.rear_axle.position - reference) + u.rear_overhang;
            if (total - u.length).abs() > SUM_TOLERANCE {
                return Err(E::Length {
                    unit: n,
                    total,
                    length: u.length,
                });
            }
            if let Some(error) = u.body_error() {
                return Err(E::Body { unit: n, error });
            }
        }
        Ok(())
    }

    /// Si la unidad `index` es una carga con lanza telescópica, lo que ella, la
    /// lanza y el remolque que la sigue miden juntos; en otra, nada. Las medidas
    /// de cada una por separado ya son válidas.
    fn validate_load(&self, index: usize) -> Result<(), VehicleError> {
        use VehicleError as E;
        let (load, trailer) = (&self.units[index], &self.units[index + 1]);
        let Some(RearSteering::Reach { hitch }) = load.rear_steering else {
            return Ok(());
        };
        let (load_number, trailer_number) = (index + 1, index + 2);
        let refused = |unit, error| Err(E::RearSteering { unit, error });
        if trailer.is_load() {
            return refused(load_number, RearSteeringError::ReachNeedsTrailer);
        }
        if trailer.rear_steering.is_some() {
            return refused(trailer_number, RearSteeringError::ReachTrailerSteering);
        }
        // Del soporte trasero de la carga al eje trasero del remolque, detrás,
        // y a su eje delantero, delante.
        let behind = trailer.towed_from_hitch.unwrap_or(0.0);
        let lead = trailer
            .steer_axle
            .as_ref()
            .map(|a| trailer.rear_axle.position - behind - a.position);
        if load.hitch_from_rear_axle != Some(0.0) || (lead.is_none() && behind != 0.0) {
            return refused(load_number, RearSteeringError::ReachBunk);
        }
        if lead.is_some_and(|lead| {
            lead < -REACH_ROUNDING || lead + behind < MIN_REACH - REACH_ROUNDING
        }) {
            return Err(E::GuidedAxle {
                unit: trailer_number,
            });
        }
        let straight = load.towed_from_hitch.unwrap_or(0.0) - hitch - lead.unwrap_or(0.0);
        if straight < MIN_REACH - REACH_ROUNDING {
            return refused(load_number, RearSteeringError::ReachRange);
        }
        Ok(())
    }

    /// Distancia del eje delantero al eje trasero de la unidad 1.
    pub fn wheelbase(&self) -> f64 {
        let u = &self.units[0];
        u.rear_axle.position - u.front_reference()
    }

    /// Si la primera unidad gira únicamente con su eje trasero (ruedas delanteras fijas).
    pub fn is_rear_only(&self) -> bool {
        matches!(
            self.units.first().and_then(|u| u.rear_steering),
            Some(RearSteering::RearOnly)
        )
    }

    /// Si el vehículo dirige por deslizamiento diferencial con ruedas no orientables.
    pub fn is_skid_steer(&self) -> bool {
        matches!(
            self.units.first().and_then(|u| u.rear_steering),
            Some(RearSteering::SkidSteer)
        )
    }

    /// Si el vehículo puede girar el volante detenido sin mover la carrocería
    /// (el clic Libre, `path::stop_and_steer`): todos salvo los de
    /// articulación del bastidor, central (`ArticulatedSymmetric`, con la
    /// unión declarada o no) o con dirección delantera
    /// (`ArticulatedFrontSteer`), cuyo bastidor se dobla al girar en el lugar y
    /// mueve la carrocería, lo que el motor no modela.
    pub fn steers_in_place(&self) -> bool {
        !(self.is_articulated_symmetric() || self.frame_steer().is_some())
    }

    /// Si el vehículo gira por articulación central (`RearSteering::ArticulatedSymmetric`),
    /// con la unión a media batalla o donde la declare.
    pub fn is_articulated_symmetric(&self) -> bool {
        self.articulation_arms().is_some()
    }

    /// Las distancias (m) de la unión a los ejes delantero y trasero de una
    /// máquina con la unión declarada (`joint`), que se dibuja con sus dos
    /// bastidores reales (`Frame::halves`): la de articulación central
    /// (`articulation_arms`) o la de dirección delantera con articulación
    /// (`frame_steer`). Sin ella, una articulación central conserva el cuerpo
    /// rígido con que se dibujaba antes.
    pub fn declared_joint(&self) -> Option<(f64, f64)> {
        if let Some(frame) = self.frame_steer() {
            return Some((frame.front_arm, frame.rear_arm));
        }
        match self.units.first()?.rear_steering {
            Some(RearSteering::ArticulatedSymmetric { joint: Some(_) }) => self.articulation_arms(),
            _ => None,
        }
    }

    /// Las medidas de una dirección delantera con articulación del bastidor
    /// (`RearSteering::ArticulatedFrontSteer`), en un vehículo de un cuerpo;
    /// `None` en los demás.
    pub fn frame_steer(&self) -> Option<FrameSteer> {
        let [unit] = self.units.as_slice() else {
            return None;
        };
        match unit.rear_steering {
            Some(RearSteering::ArticulatedFrontSteer {
                joint,
                max_articulation,
            }) => Some(FrameSteer {
                front_arm: joint,
                rear_arm: self.wheelbase() - joint,
                max_steer: self.max_steer,
                max_articulation,
            }),
            _ => None,
        }
    }

    /// Distancias (m) de la unión de una articulación central a los ejes
    /// delantero y trasero; `None` si el vehículo no articula.
    pub fn articulation_arms(&self) -> Option<(f64, f64)> {
        match self.units.first()?.rear_steering {
            Some(RearSteering::ArticulatedSymmetric { joint }) => {
                let wheelbase = self.wheelbase();
                let front = joint.unwrap_or(wheelbase / 2.0);
                Some((front, wheelbase - front))
            }
            _ => None,
        }
    }

    /// El punto guía de la marcha atrás con el centro del eje delantero en
    /// `at` y la dirección `steer`: el centro del eje trasero de la primera
    /// unidad (con dirección delantera y articulación, el del tándem), con el
    /// rumbo de su marcha.
    pub fn reverse_guide(&self, at: crate::path::Pose, steer: f64) -> crate::path::Pose {
        crate::path::reverse_guide(
            at,
            steer,
            self.wheelbase(),
            self.reverse_rear_ratio(),
            self.frame_steer(),
        )
    }

    /// Clave del modo trasero para los tramos en marcha atrás (`Segment::Reverse`).
    pub(crate) fn reverse_rear_ratio(&self) -> f64 {
        if self.is_rear_only() {
            crate::path::REAR_ONLY_RATIO
        } else {
            self.rear_steer_ratio()
        }
    }

    fn active_counterphase(&self) -> Option<(f64, f64)> {
        match self.units.first()?.rear_steering {
            Some(RearSteering::CounterPhase {
                front_lock,
                rear_lock,
                enabled: true,
            }) => Some((front_lock, rear_lock)),
            _ => None,
        }
    }

    /// Tope físico activo: el delantero (en modo convencional o contrafase) o
    /// el trasero si el vehículo solo gira con su eje posterior. Con dirección
    /// delantera y articulación, el ángulo equivalente del giro mínimo
    /// (`FrameSteer::equivalent`): sus ruedas paran antes, en `max_steer`.
    pub fn front_steer_limit(&self) -> f64 {
        if let Some(frame) = self.frame_steer() {
            return frame.equivalent_limit();
        }
        self.active_counterphase()
            .map_or(self.max_steer, |(front, _)| front)
    }

    /// El tope de las ruedas delanteras en el modo activo: `front_steer_limit`,
    /// salvo con dirección delantera y articulación, cuyo ángulo equivalente
    /// suma la articulación: ahí, `max_steer`.
    pub fn wheel_steer_limit(&self) -> f64 {
        if self.frame_steer().is_some() {
            self.max_steer
        } else {
            self.front_steer_limit()
        }
    }

    /// Magnitud de tan(δ trasera) / tan(δ delantera) para la dirección coordinada.
    /// Por deslizamiento vale 1; en articulación central, a / b (1 con la
    /// unión a media batalla), con `a` y `b` las distancias de la unión a los
    /// ejes delantero y trasero.
    pub fn rear_steer_ratio(&self) -> f64 {
        if self.is_skid_steer() {
            return 1.0;
        }
        if let Some((front, rear)) = self.articulation_arms() {
            return front / rear;
        }
        self.active_counterphase()
            .map_or(0.0, |(front, rear)| rear.tan() / front.tan())
    }

    /// Distancia del eje delantero al eje virtual sin deriva. En un rígido
    /// convencional coincide con la batalla física; en contrafase queda entre
    /// ambos ejes; con dirección solo trasera es 0 (el eje delantero va fijo).
    pub fn steering_wheelbase(&self) -> f64 {
        if self.is_rear_only() {
            0.0
        } else {
            self.wheelbase() / (1.0 + self.rear_steer_ratio())
        }
    }

    /// Ángulo equivalente del eje trasero del rígido a una consigna de giro dada.
    pub fn rear_steer_angle(&self, front_angle: f64) -> f64 {
        if self.is_skid_steer() {
            0.0
        } else if self.is_rear_only() {
            -front_angle
        } else {
            -(self.rear_steer_ratio() * front_angle.tan()).atan()
        }
    }

    /// Radio mínimo del centro del eje delantero en el modo activo.
    pub fn min_front_axle_radius(&self) -> f64 {
        if self.is_rear_only() {
            return self.wheelbase() / self.max_steer.tan();
        }
        if let Some(frame) = self.frame_steer() {
            return frame.front_radius(frame.full_lock());
        }
        self.steering_wheelbase() / self.front_steer_limit().sin()
    }

    /// Radio mínimo del centro del eje trasero físico de la unidad 1.
    pub fn min_rear_axle_radius(&self) -> f64 {
        if self.is_rear_only() {
            return self.wheelbase() / self.max_steer.sin();
        }
        if let Some(frame) = self.frame_steer() {
            return frame.rear_radius(frame.full_lock());
        }
        if self.is_skid_steer() {
            return self.min_front_axle_radius();
        }
        if self.is_articulated_symmetric() {
            let ratio = self.rear_steer_ratio();
            if ratio == 1.0 {
                // Unión a media batalla: ambos ejes recorren el mismo radio.
                return self.min_front_axle_radius();
            }
            // Contrafase con tan(δ trasera) = (a / b)·tan(δ delantera).
            let front = self.max_steer;
            let rear = (ratio * front.tan()).atan();
            return self.steering_wheelbase() / (front.tan() * rear.cos());
        }
        let Some((front, rear)) = self.active_counterphase() else {
            return self.wheelbase() / self.max_steer.tan();
        };
        self.steering_wheelbase() / (front.tan() * rear.cos())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Yutong E12 (medidas de `docs/fuentes-buses-red.md`). El ancho de
    /// neumático no está en la ficha; es un valor de prueba.
    fn test_bus_12() -> Vehicle {
        Vehicle {
            id: "test-bus-12".into(),
            name: "Yutong E12 (prueba)".into(),
            class: "B2".into(),
            units: vec![Unit {
                length: 12.170,
                width: 2.550,
                front_overhang: 2.740,
                rear_overhang: 3.430,
                height: None,
                corner_chamfer: 0.0,
                body: Vec::new(),
                steer_axle: Some(Axle {
                    position: 2.740,
                    track: 2.153,
                    tyre_width: 0.295,
                }),
                rear_axle: Axle {
                    position: 8.740,
                    track: 1.874,
                    tyre_width: 0.295,
                },
                hitch_from_rear_axle: None,
                towed_from_hitch: None,
                rear_steering: None,
            }],
            max_steer: 53f64.to_radians(),
            max_articulation: None,
            silhouette: None,
            sources: vec![Source {
                document: "Yutong, ficha del modelo E12".into(),
                locator: "ficha del fabricante".into(),
                variant: Variant::OtherMarket("China".into()),
                fields: vec!["length".into()],
                derived: None,
            }],
        }
    }

    #[test]
    fn test_bus_is_valid() {
        assert_eq!(test_bus_12().validate(), Ok(()));
    }

    #[test]
    fn an_articulation_joint_sets_the_axle_ratio_and_must_lie_between_the_axles() {
        use RearSteering::ArticulatedSymmetric;
        let mut v = test_bus_12();
        let wheelbase = v.wheelbase();
        // Sin unión declarada: a media batalla, el cuerpo rígido de antes.
        v.units[0].rear_steering = Some(ArticulatedSymmetric { joint: None });
        assert_eq!(v.validate(), Ok(()));
        assert_eq!(v.rear_steer_ratio(), 1.0);
        assert_eq!(v.min_rear_axle_radius(), v.min_front_axle_radius());
        assert!(v.declared_joint().is_none() && v.is_articulated_symmetric());
        v.units[0].rear_steering = Some(ArticulatedSymmetric { joint: Some(2.0) });
        assert_eq!(v.validate(), Ok(()));
        assert_eq!(v.declared_joint(), Some((2.0, wheelbase - 2.0)));
        assert!((v.rear_steer_ratio() - 2.0 / (wheelbase - 2.0)).abs() < 1e-12);
        assert!((v.steering_wheelbase() - (wheelbase - 2.0)).abs() < 1e-9);
        // Ejes de la máquina real con articulación γ: R² delantero − R² trasero = b² − a².
        let (front, rear) = (v.min_front_axle_radius(), v.min_rear_axle_radius());
        let (a, b) = (2.0, wheelbase - 2.0);
        assert!((front * front - rear * rear - (b * b - a * a)).abs() < 1e-9);
        for joint in [
            0.0,
            -1.0,
            wheelbase,
            wheelbase + 1.0,
            f64::NAN,
            f64::INFINITY,
        ] {
            v.units[0].rear_steering = Some(ArticulatedSymmetric { joint: Some(joint) });
            let err = v.validate().unwrap_err().to_string();
            assert!(
                err.starts_with("unit 1: rear_steering: la unión de la articulación (joint)"),
                "{err}"
            );
        }
        let saved = toml::from_str::<RearSteering>("kind = 'articulated-symmetric'\njoint = 1.45");
        assert_eq!(saved.unwrap(), ArticulatedSymmetric { joint: Some(1.45) });
    }

    /// Motoniveladora sintética: el bus de prueba con la unión a 5 m del eje
    /// delantero (1 m del trasero), ruedas a 40° y bastidor a 20°.
    fn test_grader() -> Vehicle {
        let mut v = test_bus_12();
        v.max_steer = 40f64.to_radians();
        v.units[0].rear_steering = Some(RearSteering::ArticulatedFrontSteer {
            joint: 5.0,
            max_articulation: 20f64.to_radians(),
        });
        v
    }

    #[test]
    fn front_steer_and_articulation_turn_both_frames_about_the_tandem_line() {
        let v = test_grader();
        assert_eq!(v.validate(), Ok(()));
        let saved = toml::from_str::<RearSteering>(
            "kind = 'articulated-front-steer'\njoint = 5.292\nmax_articulation = 0.349065",
        );
        assert_eq!(
            saved.unwrap(),
            RearSteering::ArticulatedFrontSteer {
                joint: 5.292,
                max_articulation: 0.349065
            }
        );
        let text = toml::to_string(&v).unwrap();
        assert_eq!(v, toml::from_str(&text).unwrap());
        // Los dos bastidores se dibujan doblados en la unión.
        assert_eq!(v.declared_joint(), Some((5.0, 1.0)));
        assert!(!v.is_articulated_symmetric());
        assert_eq!(v.rear_steer_ratio(), 0.0);
        assert_eq!(v.steering_wheelbase(), v.wheelbase());
        let frame = v.frame_steer().unwrap();
        assert_eq!(frame.front_arm, 5.0);
        assert!((frame.rear_arm - 1.0).abs() < 1e-12);
        assert_eq!(frame.max_steer, v.max_steer);
        // A tope, el centro de giro cae sobre la línea del tándem: el eje
        // delantero gira en (a cos α + c) / sen(α + δ) y el tándem en
        // (a cos δ + c cos(α + δ)) / sen(α + δ).
        let (alpha, delta) = (20f64.to_radians(), 40f64.to_radians());
        let front = (5.0 * alpha.cos() + 1.0) / (alpha + delta).sin();
        let rear = (5.0 * delta.cos() + (alpha + delta).cos()) / (alpha + delta).sin();
        assert!((v.min_front_axle_radius() - front).abs() < 1e-12);
        assert!((v.min_rear_axle_radius() - rear).abs() < 1e-12);
        // El cuerpo rígido con que se resuelven los recorridos lleva el eje
        // delantero por ese radio con la batalla entera.
        assert!((v.front_steer_limit() - (6.0 / front).asin()).abs() < 1e-12);
        // Con el bastidor recto, las ruedas a tope dan L / sen δ, más abierto.
        assert!(6.0 / delta.sin() > front);
        let mut rig = test_articulated();
        rig.units[0].rear_steering = v.units[0].rear_steering;
        let err = rig.validate().unwrap_err().to_string();
        assert!(err.starts_with("unit 1: rear_steering:"), "{err}");
        assert!(rig.frame_steer().is_none());
    }

    #[test]
    fn the_frame_articulation_and_its_joint_stay_in_range() {
        let set = |joint: f64, max_articulation: f64| {
            let mut v = test_grader();
            v.units[0].rear_steering = Some(RearSteering::ArticulatedFrontSteer {
                joint,
                max_articulation,
            });
            v.validate()
        };
        assert_eq!(set(5.0, 25f64.to_radians()), Ok(()));
        for joint in [0.0, -1.0, 6.0, 7.0, f64::NAN] {
            let err = set(joint, 0.3).unwrap_err().to_string();
            assert!(
                err.starts_with("unit 1: rear_steering: la unión de la articulación (joint)"),
                "{err}"
            );
        }
        // La articulación no llega a juntar las ruedas y el bastidor en 90°,
        // ni a llevar el eje delantero por un radio de menos de L / sen 80°:
        // con este bastidor, hasta 25,1°.
        for max_articulation in [0.0, -0.1, 26f64.to_radians(), 1.0, f64::NAN] {
            let err = set(5.0, max_articulation).unwrap_err();
            let VehicleError::RearSteering {
                unit: 1,
                error: RearSteeringError::ArticulationRange { limit },
            } = err
            else {
                panic!("{max_articulation}: {err}");
            };
            assert!(
                (limit.to_degrees() - 25.1).abs() < 0.05,
                "{}",
                limit.to_degrees()
            );
            let text = err.to_string();
            assert!(
                text.contains("max_articulation debe estar entre 0° y 25,1"),
                "{text}"
            );
        }
    }

    #[test]
    fn older_profiles_remain_front_only_and_reject_rear_commands() {
        let saved = toml::to_string(&test_bus_12()).unwrap();
        assert!(!saved.contains("rear_steering"));
        let mut bus: Vehicle = toml::from_str(&saved).unwrap();
        assert_eq!(bus, test_bus_12());
        let unit = &mut bus.units[0];
        assert!(unit.set_counterphase(true).is_err());
        assert!(unit.set_manual_rear_steer(0.1).is_err());
        assert_eq!(bus.rear_steer_ratio(), 0.0);
    }

    #[test]
    fn counterphase_uses_both_axle_limits_and_remembers_the_mode() {
        // Una ficha puede omitir el estado de uso de la dirección.
        let steering =
            toml::from_str("kind = 'counter-phase'\nfront_lock = 0.5\nrear_lock = 0.3").unwrap();
        let mut bus = test_bus_12();
        bus.units[0].rear_steering = Some(steering);
        let front_only = bus.min_front_axle_radius();
        assert_eq!(bus.front_steer_limit(), bus.max_steer);
        bus.units[0].set_counterphase(true).unwrap();
        assert_eq!(bus.validate(), Ok(()));
        assert_eq!(bus.front_steer_limit(), 0.5);
        assert!((bus.rear_steer_angle(0.5) + 0.3).abs() < 1e-12);
        assert!((bus.rear_steer_angle(-0.5) - 0.3).abs() < 1e-12);
        // Distancia perpendicular del centro instantáneo al plano longitudinal.
        let lateral = bus.wheelbase() / (0.5_f64.tan() + 0.3_f64.tan());
        assert!((bus.min_front_axle_radius() - lateral / 0.5_f64.cos()).abs() < 1e-12);
        assert!((bus.min_rear_axle_radius() - lateral / 0.3_f64.cos()).abs() < 1e-12);
        let saved = toml::to_string(&bus).unwrap();
        assert_eq!(bus, toml::from_str(&saved).unwrap());
        bus.units[0].set_counterphase(false).unwrap();
        assert_eq!(bus.min_front_axle_radius(), front_only);
    }

    #[test]
    fn manual_bogie_rejects_invalid_commands_and_detaches_with_its_trailer() {
        let mut rig = test_articulated();
        rig.units[1].rear_steering =
            Some(toml::from_str("kind = 'manual'\nmax_angle = 0.4").unwrap());
        let bogie = &mut rig.units[1];
        assert_eq!(bogie.manual_rear_steer(), 0.0);
        assert!(bogie.set_counterphase(true).is_err());
        for value in [-0.4, 0.4, -0.2] {
            bogie.set_manual_rear_steer(value).unwrap();
            assert_eq!(bogie.manual_rear_steer(), value);
        }
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.41, 0.41] {
            assert!(bogie.set_manual_rear_steer(value).is_err());
            assert_eq!(bogie.manual_rear_steer(), -0.2);
        }
        assert_eq!(rig.validate(), Ok(()));
        assert_eq!(rig.without_trailers().unwrap().units[0].rear_steering, None);
        let saved = toml::to_string(&rig).unwrap();
        assert_eq!(rig, toml::from_str(&saved).unwrap());
    }

    #[test]
    fn steering_entries_validate_the_unit_and_physical_limits_even_when_inactive() {
        use RearSteering::{CounterPhase, Manual, RearOnly};
        let counter = |front_lock, rear_lock| CounterPhase {
            front_lock,
            rear_lock,
            enabled: false,
        };
        let manual = |max_angle, angle| Manual { max_angle, angle };
        let mut bus = test_bus_12();
        bus.units[0].rear_steering = Some(RearOnly);
        assert_eq!(bus.validate(), Ok(()));
        for config in [
            manual(0.4, 0.0),
            counter(0.5, 0.0),
            counter(f64::NAN, 0.3),
            counter(0.5, std::f64::consts::FRAC_PI_2),
        ] {
            bus.units[0].rear_steering = Some(config);
            assert!(bus
                .validate()
                .unwrap_err()
                .to_string()
                .contains("unit 1: rear_steering"));
        }
        let mut rig = test_articulated();
        for config in [counter(0.4, 0.3), RearOnly] {
            rig.units[0].rear_steering = Some(config);
            assert!(rig
                .validate()
                .unwrap_err()
                .to_string()
                .contains("unit 1: rear_steering"));
        }
        rig.units[0].rear_steering = None;
        for config in [
            counter(0.4, 0.3),
            RearOnly,
            manual(0.3, f64::NAN),
            manual(0.3, -0.4),
            manual(f64::INFINITY, 0.0),
        ] {
            rig.units[1].rear_steering = Some(config);
            assert!(rig
                .validate()
                .unwrap_err()
                .to_string()
                .contains("unit 2: rear_steering"));
        }
    }

    #[test]
    fn min_radius_follows_wheelbase_and_steer() {
        let v = test_bus_12();
        assert!((v.wheelbase() - 6.0).abs() < 1e-9);
        let expected = 6.0 / 53f64.to_radians().sin();
        assert!((v.min_front_axle_radius() - expected).abs() < 1e-4);
        assert!((v.min_front_axle_radius() - 7.5128).abs() < 1e-4);
    }

    #[test]
    fn overhangs_must_add_up() {
        let mut v = test_bus_12();
        v.units[0].rear_overhang += 0.010;
        let err = v.validate().unwrap_err().to_string();
        assert!(err.contains("rear_overhang"), "{err}");
        let mut ok = test_bus_12();
        ok.units[0].rear_overhang += 0.004;
        assert_eq!(ok.validate(), Ok(()));
    }

    #[test]
    fn non_finite_or_negative_dimensions_are_rejected() {
        type Edit = fn(&mut Vehicle);
        let cases: [(&str, Edit); 7] = [
            ("rear_axle.position", |v| {
                v.units[0].rear_axle.position = f64::NAN
            }),
            ("steer_axle.position", |v| {
                v.units[0].steer_axle.as_mut().unwrap().position = -1.0
            }),
            ("rear_axle.track", |v| {
                v.units[0].rear_axle.track = f64::INFINITY
            }),
            ("steer_axle.track", |v| {
                v.units[0].steer_axle.as_mut().unwrap().track = -2.0
            }),
            ("rear_axle.tyre_width", |v| {
                v.units[0].rear_axle.tyre_width = 0.0
            }),
            ("corner_chamfer", |v| v.units[0].corner_chamfer = -0.1),
            ("max_articulation", |v| v.max_articulation = Some(f64::NAN)),
        ];
        for (field, edit) in cases {
            let mut v = test_bus_12();
            edit(&mut v);
            let err = v.validate().unwrap_err().to_string();
            assert!(err.contains(field), "{field}: {err}");
        }
    }

    /// Articulado sintético: el bus de prueba tira de una unidad de 12 m con
    /// su eje a 10 m del enganche.
    fn test_articulated() -> Vehicle {
        let mut v = test_bus_12();
        v.units[0].hitch_from_rear_axle = Some(0.5);
        v.units.push(Unit {
            length: 12.0,
            width: 2.550,
            front_overhang: 1.0,
            rear_overhang: 1.0,
            height: None,
            corner_chamfer: 0.0,
            body: Vec::new(),
            steer_axle: None,
            rear_axle: Axle {
                position: 11.0,
                track: 1.874,
                tyre_width: 0.295,
            },
            hitch_from_rear_axle: None,
            towed_from_hitch: Some(10.0),
            rear_steering: None,
        });
        v.max_articulation = Some(70f64.to_radians());
        v
    }

    #[test]
    fn the_silhouette_is_inferred_when_missing() {
        // A 4.5 m car, a 12 m rigid, a semitrailer (pivot on the axle) and an
        // articulated bus (pivot behind it), none naming a silhouette.
        let mut car = test_bus_12();
        car.units[0].length = 4.5;
        assert_eq!(car.silhouette, None);
        assert_eq!(car.silhouette_kind(), Silhouette::Auto);
        assert_eq!(test_bus_12().silhouette_kind(), Silhouette::Bus);
        let mut semi = test_articulated();
        semi.units[0].hitch_from_rear_axle = Some(0.0);
        assert_eq!(semi.silhouette_kind(), Silhouette::Semirremolque);
        semi.units[0].hitch_from_rear_axle = Some(-0.069);
        assert_eq!(semi.silhouette_kind(), Silhouette::Semirremolque);
        assert_eq!(
            test_articulated().silhouette_kind(),
            Silhouette::BusArticulado
        );
    }

    #[test]
    fn a_named_silhouette_wins_over_the_inference() {
        let mut v = test_bus_12();
        v.silhouette = Some(Silhouette::Camion);
        assert_eq!(v.silhouette_kind(), Silhouette::Camion);
    }

    #[test]
    fn without_trailers_keeps_only_the_lead_unit() {
        let full = test_articulated();
        let alone = full.without_trailers().expect("es articulado");
        assert_eq!(alone.id, "test-bus-12-sin-remolque");
        assert_eq!(alone.name, "Yutong E12 (prueba) (sin remolque)");
        assert_eq!(alone.units.len(), 1);
        assert_eq!(alone.units[0], full.units[0]);
        assert_eq!(alone.max_steer, full.max_steer);
        assert_eq!(alone.max_articulation, None);
        assert_eq!(alone.sources, full.sources);
        assert_eq!(alone.validate(), Ok(()));
        assert_eq!(alone.min_front_axle_radius(), full.min_front_axle_radius());
        assert_eq!(alone.silhouette_kind(), Silhouette::Bus);
        // Un semirremolque queda como el tracto solo, con silueta de tracto.
        let mut semi = test_articulated();
        semi.units[0].hitch_from_rear_axle = Some(0.0);
        let tractor = semi.without_trailers().unwrap();
        assert_eq!(tractor.silhouette_kind(), Silhouette::Semirremolque);
        assert_eq!(tractor.validate(), Ok(()));
    }

    /// Sin silueta nombrada, la del vehículo sin remolques sale de su unidad
    /// delantera sola: un auto con remolque queda como auto.
    #[test]
    fn the_uncoupled_silhouette_is_inferred_from_the_lead_unit_alone() {
        let mut car = test_articulated();
        {
            let u = &mut car.units[0];
            u.length = 5.5;
            u.front_overhang = 1.0;
            u.steer_axle.as_mut().unwrap().position = 1.0;
            u.rear_axle.position = 4.0;
            u.rear_overhang = 1.5;
        }
        assert_eq!(car.validate(), Ok(()));
        assert_eq!(car.silhouette_kind(), Silhouette::BusArticulado);
        let alone = car.without_trailers().unwrap();
        assert_eq!(alone.silhouette, None);
        assert_eq!(alone.silhouette_kind(), Silhouette::Auto);
        // La silueta de bus articulado nombrada tampoco pasa a una unidad.
        car.silhouette = Some(Silhouette::BusArticulado);
        assert_eq!(car.without_trailers().unwrap().silhouette, None);
        // Una silueta nombrada que sirve a una unidad se conserva.
        car.silhouette = Some(Silhouette::Camion);
        assert_eq!(
            car.without_trailers().unwrap().silhouette,
            Some(Silhouette::Camion)
        );
    }

    #[test]
    fn a_rigid_vehicle_has_no_trailers_to_remove() {
        assert_eq!(test_bus_12().without_trailers(), None);
    }

    #[test]
    fn articulated_test_vehicle_is_valid() {
        assert_eq!(test_articulated().validate(), Ok(()));
    }

    /// En una unidad arrastrada, el voladizo delantero es cuánto sobresale su
    /// frente por delante del enganche; negativo si empieza detrás de él (la
    /// unidad trasera de un bus articulado, detrás del fuelle).
    #[test]
    fn a_towed_unit_may_start_behind_its_hitch() {
        let mut v = test_articulated();
        v.units[1].front_overhang = -0.61;
        v.units[1].rear_axle.position = -0.61 + 10.0;
        v.units[1].rear_overhang = 12.0 - 9.39;
        assert_eq!(v.validate(), Ok(()));
        v.units[1].front_overhang = f64::NAN;
        assert!(v.validate().is_err());
        // Medido desde el enganche: frente − enganche = posición del eje − distancia al eje.
        let mut v = test_articulated();
        v.units[1].front_overhang = 0.5;
        let err = v.validate().unwrap_err().to_string();
        assert!(err.contains("towed_from_hitch"), "{err}");
        let mut v = test_articulated();
        v.units[0].front_overhang = -0.61;
        v.units[0].steer_axle.as_mut().unwrap().position = -0.61;
        assert!(
            v.validate().is_err(),
            "la primera unidad no empieza detrás de nada"
        );
    }

    #[test]
    fn articulation_measures_are_required() {
        type Edit = fn(&mut Vehicle);
        let cases: [(&str, Edit); 6] = [
            ("unit 1: hitch_from_rear_axle", |v| {
                v.units[0].hitch_from_rear_axle = None
            }),
            ("unit 1: hitch_from_rear_axle", |v| {
                v.units[0].hitch_from_rear_axle = Some(f64::NAN)
            }),
            ("unit 2: towed_from_hitch", |v| {
                v.units[1].towed_from_hitch = None
            }),
            ("unit 2: towed_from_hitch", |v| {
                v.units[1].towed_from_hitch = Some(0.0)
            }),
            ("unit 2: towed_from_hitch", |v| {
                v.units[1].towed_from_hitch = Some(f64::INFINITY)
            }),
            ("unit 2: steer_axle", |v| {
                v.units[1].steer_axle = v.units[0].steer_axle.clone()
            }),
        ];
        for (field, edit) in cases {
            let mut v = test_articulated();
            edit(&mut v);
            let err = v.validate().unwrap_err().to_string();
            assert!(err.contains(field), "{field}: {err}");
        }
    }

    #[test]
    fn a_missing_or_bad_articulation_measure_is_reported_in_spanish() {
        type Edit = fn(&mut Vehicle);
        let cases: [(Edit, &str); 3] = [
            (|v| v.units[0].hitch_from_rear_axle = None, "falta"),
            (|v| v.units[1].towed_from_hitch = None, "falta"),
            (|v| v.units[1].towed_from_hitch = Some(0.0), "vale 0"),
        ];
        for (edit, expected) in cases {
            let mut v = test_articulated();
            edit(&mut v);
            let err = v.validate().unwrap_err().to_string();
            assert!(!err.contains("None") && !err.contains("Some"), "{err}");
            assert!(err.contains(expected), "{err}");
        }
    }

    /// Los números de un rechazo se leen en castellano: «-1,5», no «-1.5».
    #[test]
    fn refusal_numbers_use_a_decimal_comma() {
        type Edit = fn(&mut Vehicle);
        let rigid: [Edit; 4] = [
            |v| v.units[0].rear_overhang = -1.5,
            |v| v.max_steer = 85.25f64.to_radians(),
            |v| v.units[0].length += 0.5,
            |v| v.units[0].steer_axle.as_mut().unwrap().position += 0.25,
        ];
        let articulated: [Edit; 2] = [
            |v| v.units[1].towed_from_hitch = Some(-0.5),
            |v| v.max_articulation = Some(-0.5),
        ];
        let errors = rigid
            .iter()
            .map(|edit| {
                let mut v = test_bus_12();
                edit(&mut v);
                v.validate().unwrap_err().to_string()
            })
            .chain(articulated.iter().map(|edit| {
                let mut v = test_articulated();
                edit(&mut v);
                v.validate().unwrap_err().to_string()
            }));
        for err in errors {
            let bytes = err.as_bytes();
            let point = (1..bytes.len().saturating_sub(1)).any(|i| {
                bytes[i] == b'.' && bytes[i - 1].is_ascii_digit() && bytes[i + 1].is_ascii_digit()
            });
            assert!(!point, "{err}");
        }
        let mut v = test_bus_12();
        v.max_steer = 85.25f64.to_radians();
        let err = v.validate().unwrap_err().to_string();
        assert!(err.contains("85,25°"), "{err}");
        let mut v = test_bus_12();
        v.units[0].rear_overhang = -1.5;
        let err = v.validate().unwrap_err().to_string();
        assert!(err.contains("vale -1,5"), "{err}");
    }

    /// Un número que no es finito (posible en un archivo TOML: `nan`, `inf`)
    /// se dice en castellano.
    #[test]
    fn a_non_finite_value_is_said_in_spanish() {
        type Edit = fn(&mut Vehicle);
        let cases: [(Edit, &str); 3] = [
            (|v| v.units[0].rear_overhang = f64::NAN, "no es un número"),
            (|v| v.units[0].width = f64::NEG_INFINITY, "menos infinito"),
            (|v| v.max_steer = f64::NAN, "no es un número"),
        ];
        for (edit, expected) in cases {
            let mut v = test_bus_12();
            edit(&mut v);
            let err = v.validate().unwrap_err().to_string();
            assert!(err.contains(expected), "{err}");
            assert!(
                !err.contains("NaN") && !err.contains("-inf") && !err.contains("vale inf"),
                "{err}"
            );
        }
    }

    #[test]
    fn wheelbase_must_be_positive() {
        let mut v = test_bus_12();
        // Eje trasero sobre el delantero; la suma de largos sigue cuadrando.
        v.units[0].rear_axle.position = 2.740;
        v.units[0].rear_overhang = 9.430;
        let err = v.validate().unwrap_err().to_string();
        assert!(err.contains("wheelbase"), "{err}");
    }

    #[test]
    fn steer_angle_must_be_in_range() {
        for deg in [0.0, 80.0, 90.0] {
            let mut v = test_bus_12();
            v.max_steer = f64::to_radians(deg);
            let err = v.validate().unwrap_err().to_string();
            assert!(err.contains("max_steer"), "{err}");
        }
    }

    /// El bus de prueba con una planta en T: un frente de 4 m de ancho y
    /// 2 m de fondo y, detrás, la carrocería de 2,55 m hasta la cola.
    fn test_t() -> Vehicle {
        let mut v = test_bus_12();
        let u = &mut v.units[0];
        u.width = 4.0;
        u.body = vec![
            BodyPart {
                from: 0.0,
                to: 2.0,
                width: 4.0,
            },
            BodyPart {
                from: 2.0,
                to: 12.17,
                width: 2.55,
            },
        ];
        v
    }

    #[test]
    fn a_body_plan_is_saved_only_when_there_is_one() {
        let plain = toml::to_string(&test_bus_12()).unwrap();
        assert!(!plain.contains("body"), "{plain}");
        let t = test_t();
        assert_eq!(t.validate(), Ok(()));
        let saved = toml::to_string(&t).unwrap();
        assert!(saved.contains("[[units.body]]"), "{saved}");
        assert_eq!(toml::from_str::<Vehicle>(&saved).unwrap(), t);
    }

    #[test]
    fn the_width_of_a_body_plan_is_that_of_its_widest_rectangle_there() {
        let t = test_t();
        let u = &t.units[0];
        assert_eq!(u.width_at(0.0), 4.0);
        assert_eq!(u.width_at(1.0), 4.0);
        // Donde dos rectángulos se tocan, el más ancho.
        assert_eq!(u.width_at(2.0), 4.0);
        assert_eq!(u.width_at(2.001), 2.55);
        assert_eq!(u.width_at(12.17), 2.55);
        // Fuera de la unidad no hay planta.
        assert_eq!(u.width_at(-0.001), 0.0);
        assert_eq!(u.width_at(12.171), 0.0);
        // Sin planta de rectángulos, el ancho de la unidad en todo su largo.
        let bus = test_bus_12();
        assert_eq!(bus.units[0].width_at(0.0), 2.55);
        assert_eq!(bus.units[0].width_at(12.17), 2.55);
        assert_eq!(bus.units[0].width_at(12.2), 0.0);
    }

    /// Los rectángulos pueden traslaparse y venir en cualquier orden.
    #[test]
    fn a_body_plan_may_overlap_and_come_in_any_order() {
        let mut t = test_t();
        t.units[0].body.reverse();
        assert_eq!(t.validate(), Ok(()));
        // El frente de 4 m llega ahora al eje delantero, sobre la carrocería.
        t.units[0].body[1].to = 3.0;
        assert_eq!(t.validate(), Ok(()));
        assert_eq!(t.units[0].width_at(2.5), 4.0);
        assert_eq!(t.units[0].width_at(3.001), 2.55);
    }

    #[test]
    fn a_body_plan_that_does_not_fit_its_unit_is_refused() {
        type Edit = fn(&mut Unit);
        let cases: [(Edit, BodyError); 12] = [
            (
                |u| u.body[0].from = -0.5,
                BodyError::Part {
                    part: 1,
                    from: -0.5,
                    to: 2.0,
                    width: 4.0,
                },
            ),
            (
                |u| u.body[1].to = 12.5,
                BodyError::Part {
                    part: 2,
                    from: 2.0,
                    to: 12.5,
                    width: 2.55,
                },
            ),
            (
                |u| u.body[1].from = 12.17,
                BodyError::Part {
                    part: 2,
                    from: 12.17,
                    to: 12.17,
                    width: 2.55,
                },
            ),
            (
                |u| u.body[0].width = 0.0,
                BodyError::Part {
                    part: 1,
                    from: 0.0,
                    to: 2.0,
                    width: 0.0,
                },
            ),
            (
                |u| u.body[0].width = f64::INFINITY,
                BodyError::Part {
                    part: 1,
                    from: 0.0,
                    to: 2.0,
                    width: f64::INFINITY,
                },
            ),
            // Un hueco entre los dos, uno que no llega a la cola y otro que
            // no parte en el frente.
            (|u| u.body[1].from = 2.5, BodyError::Gap { at: 2.0 }),
            (|u| u.body[1].to = 12.0, BodyError::Gap { at: 12.0 }),
            (|u| u.body[0].from = 0.25, BodyError::Gap { at: 0.0 }),
            (
                |u| u.width = 4.5,
                BodyError::Width {
                    widest: 4.0,
                    width: 4.5,
                },
            ),
            (|u| u.corner_chamfer = 0.2, BodyError::Chamfer),
            // Más angosta que las ruedas delanteras (2,153 + 0,295 m)...
            (
                |u| u.body[1].width = 2.4,
                BodyError::Wheels {
                    axle: "steer_axle",
                    width: 2.4,
                    wheels: 2.153 + 0.295,
                },
            ),
            // ... o que las traseras (1,874 + 0,295 m).
            (
                |u| {
                    u.body[1].to = 6.0;
                    u.body.push(BodyPart {
                        from: 6.0,
                        to: 12.17,
                        width: 2.1,
                    });
                },
                BodyError::Wheels {
                    axle: "rear_axle",
                    width: 2.1,
                    wheels: 1.874 + 0.295,
                },
            ),
        ];
        for (edit, expected) in cases {
            let mut t = test_t();
            edit(&mut t.units[0]);
            let err = t.validate().unwrap_err();
            assert_eq!(
                err,
                VehicleError::Body {
                    unit: 1,
                    error: expected
                }
            );
            assert!(err.to_string().starts_with("unit 1: body: "), "{err}");
        }
        // Un número que no es un número tampoco sirve.
        let mut t = test_t();
        t.units[0].body[1].to = f64::NAN;
        assert!(matches!(
            t.validate(),
            Err(VehicleError::Body {
                unit: 1,
                error: BodyError::Part { part: 2, .. }
            })
        ));
    }

    /// Los avisos de una planta que no sirve se leen en castellano, con coma
    /// decimal.
    #[test]
    fn a_body_plan_refusal_reads_in_spanish() {
        let mut t = test_t();
        t.units[0].body[1].from = 2.5;
        assert_eq!(
            t.validate().unwrap_err().to_string(),
            "unit 1: body: ningún rectángulo cubre la unidad a 2 m de su frente"
        );
        t.units[0].body[1].from = 2.0;
        t.units[0].width = 4.5;
        assert_eq!(
            t.validate().unwrap_err().to_string(),
            "unit 1: body: el rectángulo más ancho mide 4, no el width de la unidad (4,5)"
        );
    }
}
