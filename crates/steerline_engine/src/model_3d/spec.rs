//! Fichas de forma de los modelos 3D: una por modelo en `models3d/*.toml`,
//! incluidas en el binario al compilar (`build.rs` toma todas las de la
//! carpeta). Una ficha nombra los vehículos que la usan y puede heredar de
//! otra (`base`) los campos que no da.
//!
//! Para iterar una ficha sin recompilar, una herramienta puede leer fichas
//! en tiempo de ejecución (`use_runtime_files`): reemplazan a las incluidas
//! con el mismo nombre y se leen igual que ellas.
//!
//! Las formas van normalizadas: `x` en fracciones del largo desde el frente,
//! `z` en fracciones de la altura total, `t` en fracciones del semiancho del
//! contorno en planta en esa estación y `u` en fracciones del semiancho de la
//! unidad. Son ilustrativas y siempre quedan dentro de la envolvente de
//! cálculo del vehículo (largo, ancho y altura).
//!
//! Los furgones y los buses usan las mismas fichas con campos propios:
//! `shell` (su sección de caja), `pods` (equipos del techo), `steps`
//! (pisaderas), `bellows` (el fuelle de un articulado) y `units` (las
//! unidades siguientes de un articulado), y en sus piezas `sides`, `cap`,
//! `mullions` y `splits`. De esos campos, un automóvil solo lee `pods`: sus
//! parrillas de techo.

use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;

/// Puntos `[a, b]` de una curva o de un contorno.
pub type Curve = Vec<[f64; 2]>;

/// Archivos de `models3d/`: (nombre sin `.toml`, contenido).
const FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/models3d.rs"));

/// Campos que no se heredan de la ficha base: cada ficha nombra lo suyo.
const OWN_FIELDS: [&str; 2] = ["vehicles", "base"];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Nombre de la ficha: su archivo sin `.toml`.
    #[serde(skip)]
    pub name: String,
    /// Leída en tiempo de ejecución (`use_runtime_files`), no incluida.
    #[serde(skip)]
    pub runtime: bool,
    /// Ids de la biblioteca que toman esta ficha.
    #[serde(default)]
    pub vehicles: Vec<String>,
    /// Ficha de la que hereda lo que no da (por su nombre).
    #[serde(default)]
    pub base: Option<String>,
    /// Forma de la carrocería (para las pruebas y la documentación):
    /// `sedan`, `hatchback`, `liftback`, `crossover`, `coupe`, `familiar`,
    /// `suv`, `pickup`.
    #[serde(default)]
    pub style: String,
    /// Puertas laterales, contando ambos lados.
    #[serde(default)]
    pub doors: usize,
    pub colors: Colors,
    /// Perfil, planta, sección y llantas de un automóvil (una ficha de
    /// vehículo pesado o de máquina especial no los da).
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub plan: Plan,
    #[serde(default)]
    pub section: Section,
    #[serde(default)]
    pub wheels: Wheels,
    /// Piezas pintadas sobre la carrocería, en orden (una posterior pinta
    /// sobre las anteriores): vidrios, pilares, faros, parrillas, molduras.
    #[serde(default)]
    pub regions: Vec<Region>,
    #[serde(default)]
    pub mirror: Option<Mirror>,
    #[serde(default)]
    pub spoiler: Option<Spoiler>,
    /// Camión, tracto o semirremolque (`pesado::Heavy`): sus cascos y
    /// piezas en vez del perfil de un automóvil.
    #[serde(default)]
    pub heavy: Option<super::pesado::Heavy>,
    /// Pickup: caja abierta, parachoques con peldaño y bajos
    /// (`model_3d/pickup.rs`); la cabina sale del resto de la ficha.
    #[serde(default)]
    pub(crate) pickup: Option<super::car::pickup::Pickup>,
    /// Camión minero (`model_3d/minero.rs`): su forma sale del generador de
    /// la máquina, no del perfil de un automóvil.
    #[serde(default)]
    pub minero: Option<MineroSpec>,
    /// Grúa móvil (`model_3d/grua.rs`): igual que un camión minero.
    #[serde(default)]
    pub grua: Option<GruaSpec>,
    /// Retroexcavadora (`model_3d/retroexcavadora.rs`): generador paramétrico propio.
    #[serde(default)]
    pub retroexcavadora: Option<RetroexcavadoraSpec>,
    /// Manipulador telescópico (`model_3d/manipulador.rs`): generador paramétrico propio.
    #[serde(default)]
    pub manipulador: Option<ManipuladorSpec>,
    /// Barredora vial compacta (`model_3d/barredora.rs`): generador paramétrico propio.
    #[serde(default)]
    pub barredora: Option<BarredoraSpec>,
    /// Grúa horquilla contrapesada (`model_3d/horquilla.rs`): generador paramétrico propio.
    #[serde(default)]
    pub horquilla: Option<HorquillaSpec>,
    /// Minicargador compacto (`model_3d/minicargador.rs`): generador paramétrico propio.
    #[serde(default)]
    pub minicargador: Option<MinicargadorSpec>,
    /// Rodillo compactador tándem (`model_3d/rodillo.rs`): generador paramétrico propio.
    #[serde(default)]
    pub rodillo: Option<RodilloSpec>,
    /// Motocicleta de dos ruedas (`model_3d/motocicleta.rs`): generador paramétrico propio.
    #[serde(default)]
    pub motocicleta: Option<MotocicletaSpec>,
    /// Familia de generador 3D dedicado (`emergencia`, `urbano-pesado`, `ciclos`,
    /// `logistica-especial`, `tierra-mineria`).
    #[serde(default)]
    pub generador: Option<GeneradorSpec>,
    /// Carrocería de caja (furgones y buses): opciones de su sección. Solo
    /// la leen los furgones y los buses (`shell`).
    #[serde(default)]
    pub shell: Option<Shell>,
    /// Equipos sobre el techo (climatizador, baterías) de un bus; en un
    /// automóvil, sus parrillas de techo (`x`, `width`, `top` y `color`).
    #[serde(default)]
    pub pods: Vec<Pod>,
    /// Pisaderas y peldaños (bajo la puerta corrediza de un furgón, en el
    /// parachoques trasero).
    #[serde(default)]
    pub steps: Vec<Step>,
    /// Fuelle y articulación entre las unidades de un bus articulado.
    #[serde(default)]
    pub bellows: Option<Bellows>,
    /// Unidades siguientes de un vehículo articulado, en orden (la segunda
    /// unidad, luego la tercera): cada tabla se une campo a campo sobre esta
    /// ficha, que describe la primera unidad. Hereda la forma (colores,
    /// perfil, planta, sección, ruedas); sus piezas (`regions`, `pods`,
    /// `steps`, `mirror`) son solo las que da. Sus x van en fracciones del
    /// largo de esa unidad.
    #[serde(default)]
    pub units: Vec<toml::Table>,
    /// Las fichas de esas unidades, ya unidas y revisadas.
    #[serde(skip)]
    pub unit_specs: Vec<Spec>,
}

/// Opciones de la sección de un furgón o de un bus: el costado sube recto
/// hasta el borde del techo (`profile.rail`), que se redondea con un radio
/// fijo hasta un techo casi plano.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    /// Radio (m) del borde redondeado del techo; en el capó y el parabrisas,
    /// el de sus bordes.
    #[serde(default = "Shell::default_roof_radius")]
    pub roof_radius: f64,
    /// La cintura es una línea visible.
    #[serde(default = "yes")]
    pub belt_line: bool,
    /// El borde del techo (donde empieza a redondearse) es una línea visible.
    #[serde(default = "yes")]
    pub rail_line: bool,
    /// Donde el borde redondeado se vuelve techo hay una línea visible (el
    /// contorno del techo visto de arriba).
    #[serde(default = "yes")]
    pub roof_line: bool,
}

impl Shell {
    fn default_roof_radius() -> f64 {
        0.12
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self {
            roof_radius: Self::default_roof_radius(),
            belt_line: true,
            rail_line: true,
            roof_line: true,
        }
    }
}

fn yes() -> bool {
    true
}

/// Lados del vehículo en que va una pieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sides {
    /// Los dos (por omisión).
    #[default]
    Both,
    /// Solo el izquierdo (y positivo de la planta).
    Left,
    /// Solo el derecho (el de las puertas de un bus en Chile).
    Right,
}

/// Equipo sobre el techo: una caja de bordes redondeados apoyada en él.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pod {
    pub name: String,
    /// Tramo `[desde, hasta]` en x.
    pub x: [f64; 2],
    /// Semiancho (fracción del semiancho de la unidad).
    pub width: f64,
    /// Altura de su cara superior (fracción de la altura; 1 es la total).
    pub top: f64,
    /// Radio (m) de sus esquinas vistas en planta.
    #[serde(default = "Pod::default_round")]
    pub round: f64,
    /// Radio (m) de sus bordes superiores.
    #[serde(default = "Pod::default_edge")]
    pub edge: f64,
    /// Color (por omisión, la pintura; en una parrilla de techo, `trim`).
    #[serde(default)]
    pub color: Option<Role>,
    /// x (fracciones del largo) de juntas que lo cruzan (líneas).
    #[serde(default)]
    pub seams: Vec<f64>,
    /// Rejillas oscuras en la cara superior: tramos `[desde, hasta]` en x.
    #[serde(default)]
    pub vents: Vec<[f64; 2]>,
}

impl Pod {
    fn default_round() -> f64 {
        0.15
    }
    fn default_edge() -> f64 {
        0.08
    }
}

/// Pisadera o peldaño: una caja de aristas vivas.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub name: String,
    /// Tramos `[desde, hasta]`: x en fracciones del largo, u en fracciones del
    /// semiancho (positivo a la izquierda) y z en fracciones de la altura.
    pub x: [f64; 2],
    pub u: [f64; 2],
    pub z: [f64; 2],
    /// `both` repite la pieza al otro lado (con u reflejado); `left` la deja
    /// como se da y `right` solo reflejada. Una pieza que cruza el eje (u de
    /// negativo a positivo) va con `left`.
    #[serde(default)]
    pub sides: Sides,
    /// Color (por omisión, `trim`).
    #[serde(default)]
    pub color: Option<Role>,
}

/// Fuelle entre dos unidades de un bus articulado: pliegues de sección
/// rectangular de esquinas superiores redondeadas, del ancho del fuelle de la
/// planta, y bajo ellos la articulación.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bellows {
    /// Alturas de su borde inferior y de su techo (fracciones de la altura
    /// de la unidad más baja).
    pub bottom: f64,
    pub top: f64,
    /// Pliegues (cada uno, un lomo y un valle).
    pub folds: usize,
    /// Hondura (m) de los valles.
    #[serde(default = "Bellows::default_depth")]
    pub depth: f64,
    /// Radio (m) de sus esquinas superiores.
    #[serde(default = "Bellows::default_round")]
    pub round: f64,
    /// Color (por omisión, `trim`).
    #[serde(default)]
    pub color: Option<Role>,
    /// Plato de la articulación bajo el fuelle, con sus brazos a cada unidad.
    #[serde(default)]
    pub joint: bool,
}

impl Bellows {
    fn default_depth() -> f64 {
        0.05
    }
    fn default_round() -> f64 {
        0.25
    }
}

/// Parámetros específicos opcionales de un camión minero.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MineroSpec {
    pub body_style: Option<String>,
}

/// Parámetros específicos opcionales de una grúa móvil.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GruaSpec {
    pub boom_sections: Option<usize>,
}

/// Parámetros específicos opcionales de una retroexcavadora.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RetroexcavadoraSpec {
    pub brand: Option<String>,
}

/// Parámetros específicos opcionales de un manipulador telescópico.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ManipuladorSpec {
    pub boom_stages: Option<usize>,
}

/// Parámetros específicos opcionales de una barredora vial compacta.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BarredoraSpec {
    pub brushes: Option<usize>,
}

/// Parámetros específicos opcionales de una grúa horquilla contrapesada.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HorquillaSpec {
    pub fork_length: Option<f64>,
}

/// Parámetros específicos opcionales de un minicargador sobre neumáticos.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MinicargadorSpec {
    pub lift_path: Option<String>,
}

/// Parámetros específicos opcionales de un rodillo compactador tándem.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RodilloSpec {
    pub drums: Option<String>,
}

/// Parámetros específicos opcionales de una motocicleta.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MotocicletaSpec {
    pub kind: Option<String>,
}

/// Familia de generador 3D dedicado para vehículos especiales, ciclos y maquinaria.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GeneradorSpec {
    pub familia: Option<String>,
}

/// Colores RGB de la ficha.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    pub paint: [u8; 3],
    /// De dónde sale el color de la pintura («color de catálogo del
    /// modelo: …»).
    pub paint_note: String,
    /// Plástico negro: bajos, parachoques, marcos y neumáticos.
    pub trim: [u8; 3],
    pub glass: [u8; 3],
    /// Cromo o plata: molduras y llantas.
    pub chrome: [u8; 3],
    pub headlamp: [u8; 3],
    pub taillamp: [u8; 3],
    /// Segundo color de la pintura (las franjas de una librea, como el
    /// blanco de los buses de la Red); por omisión, la pintura.
    #[serde(default)]
    pub livery: Option<[u8; 3]>,
}

/// Perfil lateral: curvas `[x, z]` interpoladas con una cúbica monótona
/// (suave y sin pasar de sus puntos).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Línea superior en el eje: parachoques, capó, parabrisas, techo,
    /// luneta, portalón o maletero y cola. Su máximo es 1 (la altura total).
    pub upper: Curve,
    /// Línea inferior: bajo del parachoques delantero, zócalo y bajo del
    /// trasero.
    pub lower: Curve,
    /// Hombro: la altura del ancho máximo del costado.
    pub shoulder: Curve,
    /// Cintura: pie de los vidrios laterales y, fuera de ellos, el borde del
    /// capó y de la tapa trasera.
    pub belt: Curve,
    /// Borde del techo: donde el costado del invernadero se une al techo
    /// (sube por el pilar A y baja por el pilar C o D). Fuera de sus puntos
    /// coincide con la cintura.
    pub rail: Curve,
}

/// Planta: semianchos `[x, t]` de la cintura y del borde del techo, en
/// fracciones del contorno en planta (la caída del invernadero).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub belt: Curve,
    pub rail: Curve,
}

/// Sección transversal.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// Semiancho del borde del zócalo bajo el auto (t).
    pub rocker: f64,
    /// Alto del redondeo bajo del costado (fracción de la altura).
    pub tuck: f64,
    /// Cuánto entra el costado bajo respecto del hombro (fracción del
    /// semiancho).
    pub lower_inset: f64,
    /// El hombro es una arista viva (separa el sombreado arriba y abajo).
    pub shoulder_crease: bool,
    /// Redondez del techo, el capó y los vidrios superiores: 2 es una
    /// elipse; más, un techo más plano con bordes más vivos.
    pub crown: f64,
    /// Radio del paso de rueda respecto del radio del neumático.
    pub arch: f64,
    /// Ancho (m) del labio alrededor del paso de rueda (una línea paralela
    /// al borde); 0 sin labio.
    #[serde(default)]
    pub arch_lip: f64,
    /// Furgones y buses: largo (m) del arco del paso de rueda entre dos
    /// estaciones; 0, el de siempre (8 cm). Un bus largo de cuatro ejes lo
    /// alarga para quedar en su presupuesto de vértices.
    #[serde(default)]
    pub arch_step: f64,
}

/// Llantas y neumáticos.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wheels {
    /// `rayos` (aleación) o `acero` (disco).
    pub rim: RimStyle,
    /// Rayos de una llanta de aleación.
    pub spokes: u32,
    /// Tapa lisa sobre la llanta (buses): un disco con su tapa central. Solo
    /// la leen los furgones y los buses.
    #[serde(default)]
    pub cover: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RimStyle {
    #[default]
    Rayos,
    Acero,
    /// Honda y chica, bajo un solo neumático ancho: la de un tractor agrícola
    /// y su remolque.
    Tractor,
}

/// Color de una pieza: uno de los de la ficha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Paint,
    Trim,
    Glass,
    Chrome,
    Headlamp,
    Taillamp,
    /// El segundo color de la pintura (`colors.livery`).
    Livery,
}

impl Colors {
    pub fn of(&self, role: Role) -> [u8; 3] {
        match role {
            Role::Paint => self.paint,
            Role::Trim => self.trim,
            Role::Glass => self.glass,
            Role::Chrome => self.chrome,
            Role::Headlamp => self.headlamp,
            Role::Taillamp => self.taillamp,
            Role::Livery => self.livery.unwrap_or(self.paint),
        }
    }
}

/// Parte de la sección donde se pinta una pieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Band {
    /// Toda la sección.
    #[default]
    Any,
    /// Del zócalo a la cintura.
    Lower,
    /// La franja del zócalo, bajo las puertas.
    Rocker,
    /// Del zócalo a la cintura, sobre su franja: el alto de las puertas.
    Doors,
    /// De la cintura al borde del techo (vidrios laterales y pilares).
    Side,
    /// Del borde del techo al eje (techo, capó, parabrisas, luneta).
    Top,
}

/// Una pieza sobre la superficie: lo que queda dentro de todos sus
/// contornos. Con color, la pinta; sin color es una costura: solo se ve su
/// línea (cierres de puertas, capó, parachoques, manillas). Los contornos son
/// curvas cerradas suaves por sus puntos (o polígonos con `sharp`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub name: String,
    #[serde(default)]
    pub color: Option<Role>,
    #[serde(default)]
    pub band: Band,
    /// Tramo `[desde, hasta]` en x.
    #[serde(default)]
    pub x: Option<[f64; 2]>,
    /// Contorno en la vista frontal `[u, z]` (vale para la mitad delantera;
    /// es simétrico).
    #[serde(default)]
    pub front: Option<Curve>,
    /// Contorno en la vista trasera `[u, z]` (mitad trasera).
    #[serde(default)]
    pub rear: Option<Curve>,
    /// Contorno en la vista lateral `[x, z]`.
    #[serde(default)]
    pub side: Option<Curve>,
    /// Contornos de lados rectos en vez de curvas.
    #[serde(default)]
    pub sharp: bool,
    /// Distancia mínima (m) a la línea del borde del techo: deja a cada lado
    /// de ella una banda de ancho constante (pilares A, C y D, y el marco
    /// sobre los vidrios laterales).
    #[serde(default)]
    pub rail_clear: Option<f64>,
    /// Radio (m) con que se redondean las esquinas donde se cruzan los
    /// límites de la pieza.
    #[serde(default)]
    pub round: f64,
    /// Ancho (m) de un marco negro alrededor de la pieza (el burlete de un
    /// vidrio).
    #[serde(default)]
    pub frame: f64,
    /// Barras horizontales (líneas) que parten la pieza en tantas franjas
    /// iguales (una parrilla).
    #[serde(default)]
    pub stripes: usize,
    /// La pieza no entra en los labios de los pasos de rueda (su borde
    /// sigue el labio).
    #[serde(default)]
    pub arch_clear: bool,
    /// Lados en que va (`both`, `left` o `right`): las puertas de un bus o
    /// la puerta corrediza de un furgón van a un solo lado. Solo lo leen los
    /// furgones y los buses.
    #[serde(default)]
    pub sides: Sides,
    /// Solo en la tapa del frente (con `front`) o de la cola (con `rear`),
    /// sin pasar a los costados: el parabrisas plano de un bus, sus faros,
    /// las puertas traseras de un furgón. Solo lo leen los furgones y los
    /// buses.
    #[serde(default)]
    pub cap: bool,
    /// Montantes: x (fracciones del largo) de barras verticales que parten
    /// la pieza (los pilares entre los vidrios de un bus, el cierre entre las
    /// hojas de una puerta). Solo lo leen los furgones y los buses.
    #[serde(default)]
    pub mullions: Vec<f64>,
    /// Cortes en la vista frontal o trasera: u (fracciones del semiancho,
    /// positivo a la izquierda) de líneas verticales que parten la pieza (el
    /// cierre entre las dos puertas traseras de un furgón). Solo lo leen los
    /// furgones y los buses.
    #[serde(default)]
    pub splits: Vec<f64>,
    /// Ancho (m) de cada montante y de cada corte: 0 deja solo su línea; más,
    /// una barra del color `trim`.
    #[serde(default)]
    pub mullion: f64,
    /// Las x de `side` y de `mullions` van en fracciones del tramo libre
    /// entre el paso de la primera rueda y el de la siguiente, y no del largo:
    /// las bodegas de un autocar caben así entre las ruedas de cada ficha que
    /// las hereda. Solo lo leen los furgones y los buses.
    #[serde(default)]
    pub between_axles: bool,
}

/// Espejo exterior, dentro del ancho de la unidad.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mirror {
    /// Frente de la carcasa (x) y su pie (z).
    pub x: f64,
    pub z: f64,
    /// Largo (fracción del largo) y alto (fracción de la altura).
    pub length: f64,
    pub height: f64,
    pub color: Role,
    /// Furgones y buses: brazo del espejo, puntos `[x, u, z]` (fracciones del
    /// largo, del semiancho y de la altura) desde la carrocería hasta la
    /// carcasa. Sin brazo, la carcasa va sobre un pie corto.
    #[serde(default)]
    pub arm: Vec<[f64; 3]>,
    /// Furgones y buses: grosor (m) de la carcasa, desde el ancho de la
    /// unidad hacia dentro.
    #[serde(default)]
    pub width: Option<f64>,
}

/// Alerón sobre la luneta: prolonga el techo desde `from` hasta `to` (x),
/// con el ancho del borde del techo. Su cara inferior sigue al techo hasta
/// `lift` (x, donde empieza la luneta) y de ahí sube en línea recta hasta la
/// punta; en la punta, su cara superior queda en `top` y la inferior en
/// `bottom` (z).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spoiler {
    pub from: f64,
    pub to: f64,
    pub lift: f64,
    pub top: f64,
    pub bottom: f64,
    pub color: Role,
}

/// Une `over` sobre `base`: las tablas campo a campo; lo demás reemplaza.
fn merge(base: &mut toml::Table, over: toml::Table) {
    for (key, value) in over {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

/// Refleja una ficha: lo que va solo a la izquierda pasa a la derecha, y al
/// revés (`Sides`), y los cortes de la vista frontal o trasera (`splits`), que
/// llevan signo, pasan al otro lado del eje.
fn flip(value: &mut toml::Value) {
    match value {
        toml::Value::Table(table) => {
            for (key, value) in table.iter_mut() {
                match (key.as_str(), value) {
                    ("sides", toml::Value::String(side)) => match side.as_str() {
                        "left" => *side = "right".into(),
                        "right" => *side = "left".into(),
                        _ => {}
                    },
                    ("splits", toml::Value::Array(splits)) => {
                        for u in splits {
                            match u {
                                toml::Value::Float(u) => *u = 0.0 - *u,
                                toml::Value::Integer(u) => *u = -*u,
                                _ => {}
                            }
                        }
                    }
                    (_, value) => flip(value),
                }
            }
        }
        toml::Value::Array(values) => values.iter_mut().for_each(flip),
        _ => {}
    }
}

/// La ficha `name` con lo que hereda de sus bases. `stack` corta un ciclo. Con
/// `flipped = true` va reflejada, ella y lo que hereda: así un bus de un país
/// que circula por la izquierda lleva la puerta de ese lado con la forma de uno
/// que la lleva a la derecha.
fn resolve(
    name: &str,
    raw: &BTreeMap<String, toml::Table>,
    stack: &mut Vec<String>,
) -> Result<toml::Table, String> {
    if stack.iter().any(|s| s == name) {
        return Err(format!("{name}: la herencia de fichas forma un ciclo"));
    }
    let own = raw
        .get(name)
        .ok_or_else(|| format!("no existe la ficha «{name}»"))?;
    let mut table = match own.get("base").and_then(|b| b.as_str()) {
        None => own.clone(),
        Some(base) => {
            stack.push(name.to_string());
            let mut table = resolve(base, raw, stack)?;
            stack.pop();
            for key in OWN_FIELDS {
                table.remove(key);
            }
            merge(&mut table, own.clone());
            table
        }
    };
    match table.remove("flipped") {
        None | Some(toml::Value::Boolean(false)) => {}
        Some(toml::Value::Boolean(true)) => {
            for (_, value) in table.iter_mut() {
                flip(value);
            }
        }
        Some(_) => return Err(format!("{name}.toml: flipped: debe ser true o false")),
    }
    Ok(table)
}

/// Línea y columna (desde 1) del byte `at` de `text`.
fn line_column(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, column)
}

/// Ruta del campo de la ficha (ya unida con su base) que el lector no
/// acepta, como `section.rocker` o `regions[3] «faros».side`, con el mensaje
/// del lector. La ficha unida se vuelve a escribir en TOML para leerla con
/// la posición de cada valor.
fn field_error(table: &toml::Table) -> Option<String> {
    let text = toml::to_string(table).ok()?;
    let err = toml::from_str::<Spec>(&text).err()?;
    let at = err.span().map_or(0, |s| s.start);
    let (mut path, mut key, mut label) = (String::new(), None, None);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut offset = 0;
    for line in text.split('\n') {
        if offset > at {
            break;
        }
        let end = offset + line.len();
        let trimmed = line.trim();
        if let Some(name) = trimmed
            .strip_prefix("[[")
            .and_then(|t| t.strip_suffix("]]"))
        {
            let n = counts.entry(name.to_string()).or_insert(0);
            path = format!("{name}[{n}]");
            *n += 1;
            (key, label) = (None, None);
        } else if let Some(name) = trimmed.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            path = name.to_string();
            (key, label) = (None, None);
        } else if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == "name" {
                label = Some(v.trim().trim_matches('"').to_string());
            }
            if (offset..=end).contains(&at) {
                key = Some(k.trim().to_string());
            }
        }
        offset = end + 1;
    }
    if let Some(label) = label {
        path = format!("{path} «{label}»");
    }
    let field = match (path.is_empty(), key) {
        (true, Some(key)) => key,
        (false, Some(key)) => format!("{path}.{key}"),
        (true, None) => "(ficha)".to_string(),
        (false, None) => path,
    };
    Some(format!("{field}: {}", err.message()))
}

/// Lee todas las fichas de `files`; cada una válida o su error, que nombra
/// el archivo y el campo (o la línea, si el TOML no se puede leer).
pub(crate) fn parse_all(files: &[(&str, &str)]) -> Vec<Result<Spec, String>> {
    let mut raw = BTreeMap::new();
    let mut out = Vec::new();
    for &(name, text) in files {
        match text.parse::<toml::Table>() {
            Ok(table) => {
                raw.insert(name.to_string(), table);
            }
            Err(e) => {
                let (line, column) = line_column(text, e.span().map_or(0, |s| s.start));
                out.push(Err(format!(
                    "{name}.toml, línea {line}, columna {column}: {}",
                    e.message()
                )));
            }
        }
    }
    for name in raw.keys() {
        let spec = resolve(name, &raw, &mut Vec::new())
            .map_err(|e| format!("{name}.toml: {e}"))
            .and_then(|table| {
                let mut spec: Spec = toml::Value::Table(table.clone()).try_into().map_err(
                    |e: toml::de::Error| {
                        let detail = field_error(&table).unwrap_or_else(|| e.message().to_string());
                        format!("{name}.toml: {detail}")
                    },
                )?;
                spec.name = name.clone();
                spec.check().map_err(|e| format!("{name}.toml: {e}"))?;
                spec.unit_specs = unit_specs(name, &table)?;
                Ok(spec)
            });
        out.push(spec);
    }
    out
}

/// Las fichas de las unidades siguientes de la ficha `table` (sus `units`):
/// cada tabla unida sobre la ficha, sin sus campos propios.
fn unit_specs(name: &str, table: &toml::Table) -> Result<Vec<Spec>, String> {
    let Some(units) = table.get("units").and_then(toml::Value::as_array) else {
        return Ok(Vec::new());
    };
    // Una unidad hereda la forma de la ficha (colores, perfil, planta,
    // sección, ruedas); sus piezas (regiones, equipos, pisaderas, espejo,
    // alerón y fuelle) son solo suyas.
    let mut root = table.clone();
    for key in [
        "units", "vehicles", "base", "regions", "pods", "steps", "mirror", "spoiler", "bellows",
    ] {
        root.remove(key);
    }
    let mut out = Vec::new();
    for (k, unit) in units.iter().enumerate() {
        let at = |e: String| format!("{name}.toml: units[{k}]: {e}");
        let unit = unit
            .as_table()
            .ok_or_else(|| at("debe ser una tabla".into()))?;
        if unit.contains_key("units") {
            return Err(at("una unidad no lleva otras unidades".into()));
        }
        let mut merged = root.clone();
        merge(&mut merged, unit.clone());
        let mut spec: Spec =
            toml::Value::Table(merged.clone())
                .try_into()
                .map_err(|e: toml::de::Error| {
                    at(field_error(&merged).unwrap_or_else(|| e.message().to_string()))
                })?;
        spec.name = format!("{name}, unidad {}", k + 2);
        spec.check().map_err(at)?;
        out.push(spec);
    }
    Ok(out)
}

/// Fichas leídas en tiempo de ejecución: (nombre sin `.toml`, texto).
static RUNTIME: OnceLock<Vec<(String, String)>> = OnceLock::new();

/// Las fichas incluidas, con las de `runtime` en lugar de las del mismo
/// nombre (y las nuevas al final).
fn combined(runtime: &[(String, String)]) -> Vec<(&str, &str)> {
    let mut out: Vec<(&str, &str)> = FILES
        .iter()
        .filter(|(name, _)| runtime.iter().all(|(r, _)| r != name))
        .copied()
        .collect();
    out.extend(runtime.iter().map(|(n, t)| (n.as_str(), t.as_str())));
    out
}

/// Usa las fichas `runtime` (nombre sin `.toml`, texto) en vez de las
/// incluidas con el mismo nombre, y suma las nuevas; una de ellas gana sobre
/// una incluida que nombre el mismo vehículo. Para herramientas: va antes de
/// construir el primer modelo. Devuelve los errores de esas fichas (cada uno
/// con su archivo y su campo); con errores no se usa ninguna.
pub fn use_runtime_files(runtime: Vec<(String, String)>) -> Result<(), Vec<String>> {
    let names: Vec<String> = runtime.iter().map(|(n, _)| format!("{n}.toml")).collect();
    let errors: Vec<String> = parse_all(&combined(&runtime))
        .into_iter()
        .filter_map(Result::err)
        .filter(|e| names.iter().any(|n| e.starts_with(n.as_str())))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    if SPECS.get().is_some() {
        return Err(vec![
            "las fichas ya se leyeron: fije las de tiempo de ejecución antes del primer modelo"
                .to_string(),
        ]);
    }
    RUNTIME
        .set(runtime)
        .map_err(|_| vec!["las fichas de tiempo de ejecución ya están fijadas".to_string()])
}

impl Spec {
    /// Revisa que las curvas tengan puntos en orden y dentro de rango.
    fn check(&self) -> Result<(), String> {
        if let Some(heavy) = &self.heavy {
            return self.check_heavy(heavy);
        }
        if self.minero.is_some()
            || self.grua.is_some()
            || self.retroexcavadora.is_some()
            || self.manipulador.is_some()
            || self.barredora.is_some()
            || self.horquilla.is_some()
            || self.minicargador.is_some()
            || self.rodillo.is_some()
            || self.motocicleta.is_some()
            || self.generador.is_some()
        {
            return self.check_paint_note();
        }
        let p = &self.profile;
        for (field, curve) in [
            ("profile.upper", &p.upper),
            ("profile.lower", &p.lower),
            ("profile.shoulder", &p.shoulder),
            ("profile.belt", &p.belt),
            ("profile.rail", &p.rail),
            ("plan.belt", &self.plan.belt),
            ("plan.rail", &self.plan.rail),
        ] {
            if curve.len() < 2 {
                return Err(format!("{field}: hacen falta al menos dos puntos"));
            }
            if curve.windows(2).any(|w| w[1][0] <= w[0][0]) {
                return Err(format!("{field}: las x deben crecer"));
            }
            if curve
                .iter()
                .any(|q| !(-1e-9..=1.0 + 1e-9).contains(&q[0]) || !q[1].is_finite())
            {
                return Err(format!("{field}: un punto queda fuera del largo"));
            }
        }
        for (field, curve) in [("profile.upper", &p.upper), ("profile.lower", &p.lower)] {
            if curve.first().map(|q| q[0]) != Some(0.0) || curve.last().map(|q| q[0]) != Some(1.0) {
                return Err(format!("{field}: debe ir de x = 0 a x = 1"));
            }
        }
        let top = p.upper.iter().map(|q| q[1]).fold(f64::MIN, f64::max);
        // Un bus puede llegar a su altura con un equipo del techo, y un
        // automóvil, con su parrilla.
        let pods = self.pods.iter().map(|q| q.top).fold(f64::MIN, f64::max);
        if top > 1.0 + 1e-12 || ((top - 1.0).abs() > 1e-12 && (pods - 1.0).abs() > 1e-12) {
            return Err(if self.pods.is_empty() {
                "profile.upper: su punto más alto debe ser 1".into()
            } else {
                "profile.upper: su punto más alto (o el de un equipo del techo) debe ser 1".into()
            });
        }
        self.check_box_body()?;
        self.check_paint_note()?;
        if let Some(p) = &self.pickup {
            p.check()?;
        }
        for region in &self.regions {
            let outlines = [&region.front, &region.rear, &region.side];
            if outlines.iter().all(|o| o.is_none()) && region.x.is_none() {
                return Err(format!(
                    "regions «{}»: falta un contorno o un tramo",
                    region.name
                ));
            }
            if outlines.iter().flat_map(|o| o.iter()).any(|o| o.len() < 3) {
                return Err(format!(
                    "regions «{}»: un contorno necesita tres puntos",
                    region.name
                ));
            }
        }
        Ok(())
    }

    /// Una ficha de vehículo pesado: su color y su `[heavy]`.
    fn check_heavy(&self, heavy: &super::pesado::Heavy) -> Result<(), String> {
        self.check_paint_note()?;
        heavy.check()
    }

    /// De dónde sale el color, que da toda ficha. A una de máquina especial
    /// (`[minero]`, `[grua]`) solo se le revisa esto: su forma sale del
    /// generador de la máquina.
    fn check_paint_note(&self) -> Result<(), String> {
        if self.colors.paint_note.trim().is_empty() {
            return Err("colors.paint_note: falta de dónde sale el color".into());
        }
        Ok(())
    }

    /// Revisa los campos de los furgones y los buses: tramos en orden y
    /// dentro de la unidad.
    fn check_box_body(&self) -> Result<(), String> {
        let unit = |v: f64| (-1e-9..=1.0 + 1e-9).contains(&v);
        let span = |a: [f64; 2], lo: f64| a[0] < a[1] && a[0] >= lo - 1e-9 && a[1] <= 1.0 + 1e-9;
        for r in &self.regions {
            let at = |e: &str| format!("regions «{}»: {e}", r.name);
            if r.cap && r.front.is_none() && r.rear.is_none() {
                return Err(at("cap necesita un contorno front o rear"));
            }
            if !r.mullions.iter().all(|&m| unit(m)) {
                return Err(at("un montante queda fuera del largo"));
            }
            if !r.splits.iter().all(|&s| (-1.0..=1.0).contains(&s)) {
                return Err(at("un corte queda fuera del ancho"));
            }
            if !(r.mullion >= 0.0 && r.mullion.is_finite()) {
                return Err(at("mullion debe ser un ancho de 0 o más"));
            }
            if r.between_axles && r.side.is_none() {
                return Err(at("between_axles necesita un contorno side"));
            }
        }
        for p in &self.pods {
            let at = |e: &str| format!("pods «{}»: {e}", p.name);
            if !span(p.x, 0.0) {
                return Err(at("x debe ir en orden dentro del largo"));
            }
            if !(p.width > 0.0 && p.width <= 1.0) || !(p.top > 0.0 && p.top <= 1.0) {
                return Err(at("width y top van de 0 a 1"));
            }
            if !(p.round >= 0.0 && p.edge >= 0.0) {
                return Err(at("round y edge no pueden ser negativos"));
            }
            let inside = |x: f64| x > p.x[0] && x < p.x[1];
            if !p.seams.iter().all(|&s| inside(s))
                || !p
                    .vents
                    .iter()
                    .all(|&v| v[0] < v[1] && inside(v[0]) && inside(v[1]))
            {
                return Err(at("sus juntas y rejillas van dentro de su tramo"));
            }
        }
        for s in &self.steps {
            let at = |e: &str| format!("steps «{}»: {e}", s.name);
            if !span(s.x, 0.0) || !span(s.u, -1.0) || !span(s.z, 0.0) {
                return Err(at("x, u y z deben ir en orden dentro de la unidad"));
            }
        }
        if let Some(b) = &self.bellows {
            if !(b.bottom >= 0.0 && b.bottom < b.top && b.top <= 1.0) || b.folds == 0 {
                return Err(
                    "bellows: bottom y top van en orden de 0 a 1, con un pliegue o más".into(),
                );
            }
        }
        if let Some(m) = &self.mirror {
            if !m
                .arm
                .iter()
                .all(|q| unit(q[0]) && (-1.0..=1.0).contains(&q[1]) && unit(q[2]))
            {
                return Err("mirror.arm: un punto queda fuera de la unidad".into());
            }
        }
        Ok(())
    }
}

static SPECS: OnceLock<Vec<Spec>> = OnceLock::new();

/// Todas las fichas válidas (una inválida se omite; una prueba comprueba
/// que todas las incluidas lo son).
pub fn all() -> &'static [Spec] {
    SPECS.get_or_init(|| {
        let runtime = RUNTIME.get().map_or(&[][..], Vec::as_slice);
        parse_all(&combined(runtime))
            .into_iter()
            .filter_map(Result::ok)
            .map(|mut spec| {
                spec.runtime = runtime.iter().any(|(n, _)| *n == spec.name);
                spec
            })
            .collect()
    })
}

/// La ficha propia del vehículo `id` (de la biblioteca): la de tiempo de
/// ejecución si la hay.
pub fn for_vehicle(id: &str) -> Option<&'static Spec> {
    let claims = |s: &&Spec| s.vehicles.iter().any(|v| v == id);
    all()
        .iter()
        .filter(claims)
        .find(|s| s.runtime)
        .or_else(|| all().iter().find(claims))
}

/// Si el modelo 3D del vehículo `id` lleva ruedas gemelas que su planta dibuja
/// como una sola (`pesado::Wheels::inner_duals`). Lee nada más su ficha, que lleva
/// su nombre, y las que le sirven de base: leerlas todas, como `for_vehicle`,
/// cuesta un cuarto de segundo.
pub(crate) fn inner_duals(id: &str) -> bool {
    let mut name = id.to_string();
    for _ in FILES {
        let file = FILES.iter().find(|(file, _)| *file == name);
        let Some(Ok(sheet)) = file.map(|(_, text)| text.parse::<toml::Table>()) else {
            return false;
        };
        let wheels = sheet.get("heavy").and_then(|heavy| heavy.get("wheels"));
        let duals = wheels.and_then(|wheels| wheels.get("inner_duals"));
        if let Some(duals) = duals.and_then(toml::Value::as_bool) {
            return duals;
        }
        match sheet.get("base").and_then(toml::Value::as_str) {
            Some(base) => name = base.to_string(),
            None => return false,
        }
    }
    false
}

/// La ficha de la unidad `index` del vehículo `id`: la suya para la primera
/// y, para las siguientes de un articulado, la de su tabla `units`.
pub fn for_unit(id: &str, index: usize) -> Option<&'static Spec> {
    let spec = for_vehicle(id)?;
    match index {
        0 => Some(spec),
        k => spec.unit_specs.get(k - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::builtin;

    /// Leer solo la ficha del vehículo y sus bases dice lo mismo que leerlas
    /// todas.
    #[test]
    fn the_dual_tyres_are_read_from_the_sheet_alone() {
        let mut with = 0;
        for v in builtin() {
            let heavy = for_vehicle(&v.id).and_then(|spec| spec.heavy.as_ref());
            let duals = heavy.is_some_and(|heavy| heavy.wheels.inner_duals);
            assert_eq!(inner_duals(&v.id), duals, "{}", v.id);
            with += usize::from(duals);
        }
        assert!(with > 100, "{with}");
        assert!(!inner_duals("un-vehiculo-propio"));
    }

    #[test]
    fn every_spec_file_is_valid_and_names_known_vehicles_once() {
        let parsed = parse_all(FILES);
        assert_eq!(parsed.len(), FILES.len());
        for spec in &parsed {
            assert!(spec.is_ok(), "{spec:?}");
        }
        let ids: Vec<String> = builtin().into_iter().map(|v| v.id).collect();
        let mut claimed: Vec<&str> = Vec::new();
        for spec in all() {
            for id in &spec.vehicles {
                assert!(
                    ids.contains(id),
                    "{}: «{id}» no está en la biblioteca",
                    spec.name
                );
                assert!(!claimed.contains(&id.as_str()), "«{id}» tiene dos fichas");
                claimed.push(id);
            }
        }
    }

    /// Una ficha reflejada lleva a la izquierda lo que su base lleva a la derecha,
    /// y al revés, también en las unidades siguientes; la que hereda de ella, igual.
    /// Los cortes (`splits`) cambian de lado con las piezas: sin eso, los que caen
    /// fuera de un vidrio de la cola, al otro lado del eje, lo partirían.
    #[test]
    fn a_flipped_spec_swaps_its_sides() {
        let base = r#"
            style = "bus"
            [[regions]]
            name = "puerta"
            sides = "right"
            [[regions]]
            name = "ventana del conductor"
            sides = "left"
            [[regions]]
            name = "vidrios"
            splits = [0.7, -0.7, 0, 0.0]
            [[units]]
            [[units.regions]]
            name = "vidrio de la puerta de atrás"
            sides = "right"
            splits = [0.0222, 0.5849]
        "#;
        let raw: BTreeMap<String, toml::Table> = [
            ("base", base),
            ("child", "base = \"base\"\nflipped = true"),
            ("grandchild", "base = \"child\""),
            ("back", "base = \"child\"\nflipped = true"),
            ("wrong", "base = \"base\"\nflipped = \"sí\""),
        ]
        .into_iter()
        .map(|(name, text)| (name.to_string(), text.parse().unwrap()))
        .collect();
        let sides = |name: &str| -> Vec<String> {
            let table = resolve(name, &raw, &mut Vec::new()).unwrap();
            assert!(!table.contains_key("flipped"));
            let of = |list: &toml::Value| -> Vec<String> {
                let side = |r: &toml::Value| match r.get("sides") {
                    Some(side) => side.as_str().unwrap().to_string(),
                    None => "both".to_string(),
                };
                let list = list.as_array().unwrap();
                list.iter().map(side).collect()
            };
            let units = table["units"].as_array().unwrap();
            [of(&table["regions"]), of(&units[0]["regions"])].concat()
        };
        assert_eq!(sides("base"), ["right", "left", "both", "right"]);
        assert_eq!(sides("child"), ["left", "right", "both", "left"]);
        assert_eq!(sides("grandchild"), sides("child"));
        assert_eq!(sides("back"), sides("base"));
        // Los cortes de los vidrios y los del vidrio de la segunda unidad.
        let splits = |name: &str| -> [Vec<f64>; 2] {
            let table = resolve(name, &raw, &mut Vec::new()).unwrap();
            let of =
                |region: &toml::Value| -> Vec<f64> { region["splits"].clone().try_into().unwrap() };
            let units = table["units"].as_array().unwrap();
            [of(&table["regions"][2]), of(&units[0]["regions"][0])]
        };
        let base = [vec![0.7, -0.7, 0.0, 0.0], vec![0.0222, 0.5849]];
        assert_eq!(splits("base"), base);
        let flipped = [vec![-0.7, 0.7, 0.0, 0.0], vec![-0.0222, -0.5849]];
        assert_eq!(splits("child"), flipped);
        assert_eq!(splits("grandchild"), flipped);
        assert_eq!(splits("back"), base);
        let e = resolve("wrong", &raw, &mut Vec::new()).unwrap_err();
        assert!(e.starts_with("wrong.toml: flipped:"), "{e}");
    }

    /// Los países donde se circula por la izquierda, por su código ISO, el que
    /// abre el id de sus vehículos de diseño.
    const DRIVE_ON_THE_LEFT: &str = "ag au bb bd bn bs bt bw cy dm fj gb gd gy hk id ie in jm jp \
        ke ki kn lc lk ls mo mt mu mv mw my mz na np nr nz pg pk sb sc sg sr sz th tl to tt tv tz \
        ug vc ws za zm zw";

    /// Los mercados de las fichas de fabricante que están en uno de ellos.
    const LEFT_MARKETS: [&str; 3] = ["Australia", "Japón", "Reino Unido"];

    /// Las puertas de pasajeros de cada bus van del lado de la acera: a la
    /// izquierda donde se circula por la izquierda, y a la derecha en los demás
    /// países. No cuentan la del conductor, la de emergencia ni las de un andén
    /// central, que van al otro lado, ni una pieza que va a los dos, como la
    /// puerta del motor.
    #[test]
    fn the_passenger_doors_are_on_the_side_of_the_kerb() {
        use crate::vehicle::Variant;
        let mut buses = 0;
        for v in builtin() {
            let Some(spec) = for_vehicle(&v.id) else {
                continue;
            };
            if !["bus", "minibús"].iter().any(|s| spec.style.starts_with(s)) {
                continue;
            }
            let country = v.id.split('-').next().unwrap();
            let left = DRIVE_ON_THE_LEFT.split_whitespace().any(|c| c == country)
                || v.sources.iter().any(|s| match &s.variant {
                    Variant::OtherMarket(market) => LEFT_MARKETS.contains(&market.as_str()),
                    _ => false,
                });
            let kerb = if left { Sides::Left } else { Sides::Right };
            let mut doors = 0;
            for unit in std::iter::once(spec).chain(&spec.unit_specs) {
                for r in &unit.regions {
                    let door = ["puerta", "hoja"].iter().any(|n| r.name.starts_with(n));
                    let other = ["conductor", "emergencia", "izquierda"];
                    let other = r.sides == Sides::Both || other.iter().any(|n| r.name.contains(n));
                    if door && !other {
                        assert_eq!(r.sides, kerb, "{}: «{}»", v.id, r.name);
                        doors += 1;
                    }
                }
            }
            assert!(doors > 0, "{}: su ficha no nombra sus puertas", v.id);
            buses += 1;
        }
        assert!(buses >= 85, "{buses} buses");
    }

    /// Los minibuses toman la forma del Rosa a sus propias medidas. El borde de
    /// una ventana que cae a menos de 12 mm de una estación del paso de rueda se
    /// queda sin la suya y sale torcido, y qué borde cae ahí depende del tamaño
    /// del neumático (`tyre_diameter`, en `plan_view/models.rs`). Con el de cada
    /// uno, los bordes de sus ventanas y de los vidrios de sus puertas se apartan
    /// de la vertical 35 mm como mucho.
    #[test]
    fn the_windows_of_the_minibuses_stay_upright() {
        use crate::model_3d::VehicleModel;
        let mut minibuses = 0;
        for v in builtin() {
            if for_vehicle(&v.id).is_none_or(|spec| spec.style != "minibús") {
                continue;
            }
            minibuses += 1;
            let unit = &v.units[0];
            let height = unit.height.as_ref().unwrap().metres;
            // La franja de las ventanas detrás del vidrio delantero, que es
            // inclinado: en fracciones del largo, desde el frente, y del alto.
            let in_band = |[x, y, z]: [f64; 3]| {
                (0.19..0.965).contains(&(-x / unit.length))
                    && (0.37..0.88).contains(&(z / height))
                    && y.abs() > 0.35 * unit.width
            };
            for mesh in VehicleModel::aligned(&v).unwrap() {
                for face in &mesh.faces {
                    let ids = face.indices();
                    for (k, &i) in ids.iter().enumerate() {
                        let a = mesh.vertices[i];
                        let b = mesh.vertices[ids[(k + 1) % ids.len()]];
                        let middle = [0, 1, 2].map(|n| (a[n] + b[n]) * 0.5);
                        let tall = (a[2] - b[2]).abs() > 0.05;
                        if face.edge_visible(k) && tall && in_band(middle) {
                            let lean = (a[0] - b[0]).abs();
                            assert!(lean <= 0.035, "{}: {lean:.3} m, {a:?}, {b:?}", v.id);
                        }
                    }
                }
            }
        }
        assert!(minibuses >= 4, "{minibuses} minibuses");
    }

    #[test]
    fn a_spec_inherits_from_its_base_but_not_its_own_fields() {
        let base = r#"
            style = "sedan"
            doors = 4
            vehicles = ["dos"]
            [colors]
            paint = [1, 2, 3]
            paint_note = "base"
            trim = [0, 0, 0]
            glass = [0, 0, 1]
            chrome = [9, 9, 9]
            headlamp = [8, 8, 8]
            taillamp = [7, 0, 0]
            [profile]
            upper = [[0.0, 0.5], [0.5, 1.0], [1.0, 0.5]]
            lower = [[0.0, 0.2], [1.0, 0.2]]
            shoulder = [[0.0, 0.4], [1.0, 0.4]]
            belt = [[0.0, 0.5], [1.0, 0.5]]
            rail = [[0.3, 0.5], [0.7, 0.5]]
            [plan]
            belt = [[0.0, 0.9], [1.0, 0.9]]
            rail = [[0.0, 0.7], [1.0, 0.7]]
            [section]
            rocker = 0.88
            tuck = 0.05
            lower_inset = 0.03
            shoulder_crease = false
            crown = 2.5
            arch = 1.12
            [wheels]
            rim = "rayos"
            spokes = 5
        "#;
        let child = r#"
            base = "base"
            vehicles = ["uno"]
            style = "hatchback"
            [colors]
            paint = [200, 0, 0]
            paint_note = "rojo"
        "#;
        let parsed = parse_all(&[
            ("base", base),
            ("child", child),
            ("bare", "base = \"base\""),
        ]);
        let specs: Vec<Spec> = parsed.into_iter().map(Result::unwrap).collect();
        let child = specs.iter().find(|s| s.name == "child").unwrap();
        assert_eq!(child.vehicles, ["uno"]);
        assert_eq!(child.style, "hatchback");
        assert_eq!(child.colors.paint, [200, 0, 0]);
        assert_eq!(child.colors.chrome, [9, 9, 9]);
        assert_eq!(child.doors, 4);
        // Sin `vehicles`, una ficha no toma los de su base.
        let bare = specs.iter().find(|s| s.name == "bare").unwrap();
        assert!(bare.vehicles.is_empty());
        // Un campo desconocido es un error con el nombre del archivo.
        let typo = "base = \"base\"\nvehicles = []\nstlye = \"x\"";
        let parsed = parse_all(&[("base", base), ("typo", typo)]);
        assert!(parsed.iter().any(|r| r
            .as_ref()
            .is_err_and(|e| e.starts_with("typo.toml: stlye:"))));
        // Un valor del tipo equivocado nombra su campo, también en una pieza.
        let head = "base = \"base\"\nvehicles = []\n";
        let error = |name: &str, text: &str| -> String {
            parse_all(&[("base", base), (name, text)])
                .into_iter()
                .find_map(Result::err)
                .unwrap()
        };
        let wrong = format!("{head}[section]\nrocker = \"ancho\"");
        let e = error("wrong", &wrong);
        assert!(e.starts_with("wrong.toml: section.rocker:"), "{e}");
        let region = format!("{head}[[regions]]\nname = \"faros\"\nside = 3");
        let e = error("region", &region);
        assert!(
            e.starts_with("region.toml: regions[0] «faros».side:"),
            "{e}"
        );
        // Un TOML que no se puede leer da su línea.
        let e = error("roto", "style = \"a\"\ndoors = = 4");
        assert!(e.starts_with("roto.toml, línea 2"), "{e}");
    }

    /// Una ficha no lleva `[reference]`: una que aún la lleva se rechaza
    /// como cualquier campo desconocido, y el error lo nombra.
    #[test]
    fn a_reference_block_is_rejected_as_an_unknown_field() {
        let spec = r#"
            vehicles = []
            style = "ciclos"
            [colors]
            paint = [186, 122, 128]
            paint_note = "color de catálogo del modelo: rojo vino, en un tono suave"
            trim = [70, 74, 80]
            glass = [132, 138, 146]
            chrome = [208, 212, 218]
            headlamp = [236, 238, 240]
            taillamp = [204, 98, 98]
            [generador]
            familia = "ciclos"
        "#;
        let first = |name: &str, text: &str| parse_all(&[(name, text)]).into_iter().next().unwrap();
        let old = format!("{spec}[reference]\nurl = \"una página\"\nnote = \"cómo se hizo\"\n");
        let e = first("vieja", &old).unwrap_err();
        assert!(
            e.starts_with("vieja.toml: reference: unknown field `reference`"),
            "{e}"
        );
        assert!(first("nueva", spec).is_ok());
    }

    /// Un bus articulado: la ficha describe la primera unidad y cada tabla
    /// de `units` se une sobre ella para las siguientes (lo que no da, lo
    /// hereda). Un bus llega a su altura con un equipo del techo; los campos
    /// de los furgones y los buses se revisan y un error nombra su unidad.
    #[test]
    fn units_of_an_articulated_bus_merge_over_the_spec() {
        let bus = r#"
            vehicles = []
            style = "bus articulado"
            doors = 4
            [colors]
            paint = [200, 60, 60]
            paint_note = "rojo"
            livery = [240, 240, 240]
            trim = [80, 80, 80]
            glass = [60, 60, 60]
            chrome = [200, 200, 200]
            headlamp = [230, 230, 230]
            taillamp = [200, 100, 100]
            [profile]
            upper = [[0.0, 0.9], [1.0, 0.9]]
            lower = [[0.0, 0.1], [1.0, 0.1]]
            shoulder = [[0.0, 0.3], [1.0, 0.3]]
            belt = [[0.0, 0.4], [1.0, 0.4]]
            rail = [[0.0, 0.85], [1.0, 0.85]]
            [plan]
            belt = [[0.0, 1.0], [1.0, 1.0]]
            rail = [[0.0, 0.98], [1.0, 0.98]]
            [section]
            rocker = 0.97
            tuck = 0.02
            lower_inset = 0.0
            shoulder_crease = false
            crown = 2.0
            arch = 1.15
            [wheels]
            rim = "acero"
            spokes = 6
            cover = true
            [shell]
            roof_radius = 0.15
            [[pods]]
            name = "climatizador"
            x = [0.2, 0.4]
            width = 0.8
            top = 1.0
            [[regions]]
            name = "puertas"
            color = "glass"
            sides = "right"
            mullions = [0.15]
            side = [[0.1, 0.1], [0.2, 0.1], [0.2, 0.7], [0.1, 0.7]]
            [[units]]
            pods = [{ name = "baterías", x = [0.5, 0.8], width = 0.7, top = 1.0 }]
            [units.profile]
            upper = [[0.0, 0.9], [0.95, 0.9], [1.0, 0.85]]
            [[units.regions]]
            name = "luneta"
            color = "glass"
            cap = true
            rear = [[0.0, 0.5], [0.8, 0.5], [0.8, 0.8], [0.0, 0.8]]
        "#;
        let first = |name: &str, text: &str| parse_all(&[(name, text)]).into_iter().next().unwrap();
        let spec = first("bus", bus).unwrap();
        assert_eq!(spec.colors.of(Role::Livery), [240, 240, 240]);
        assert!(spec.wheels.cover);
        assert_eq!(spec.regions[0].sides, Sides::Right);
        assert_eq!(spec.unit_specs.len(), 1);
        let rear = &spec.unit_specs[0];
        assert_eq!(rear.pods[0].name, "baterías");
        assert_eq!(rear.profile.upper.len(), 3);
        assert_eq!(rear.profile.belt, spec.profile.belt);
        assert_eq!(rear.regions.len(), 1);
        assert!(rear.regions[0].cap);
        assert_eq!(rear.colors.paint, [200, 60, 60]);
        // Sin el equipo a la altura total, el perfil no llega a ella.
        let low = bus.replacen("top = 1.0\n", "top = 0.95\n", 1);
        let e = first("bajo", &low).unwrap_err();
        assert!(e.contains("profile.upper"), "{e}");
        // Un error en una unidad la nombra.
        let bad = bus.replace("cap = true", "cap = true\nsides = \"arriba\"");
        let e = first("malo", &bad).unwrap_err();
        assert!(
            e.starts_with("malo.toml: units[0]: regions[0] «luneta».sides"),
            "{e}"
        );
        // Un tramo al revés en un campo de caja.
        let bad = bus.replace("x = [0.2, 0.4]", "x = [0.4, 0.2]");
        let e = first("malo", &bad).unwrap_err();
        assert!(e.contains("pods «climatizador»"), "{e}");
    }
}
