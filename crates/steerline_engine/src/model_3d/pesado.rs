//! Fichas de forma de camiones, tractos y semirremolques: la tabla `[heavy]`
//! de una ficha de `models3d/` (`spec::Spec::heavy`).
//!
//! Una ficha de vehículo pesado no da el perfil, la planta ni la sección de
//! un automóvil: describe cada unidad con cascos de chapa (`shells`: cabina,
//! capó, litera, parachoques, caja, tolva) y piezas (`parts`: bastidor,
//! estanques, filtros, escapes, espejos, peldaños, guardabarros, faldones,
//! quinta rueda, patas de apoyo, defensas). Cada casco o pieza nombra su
//! unidad (`unit`, 0 la delantera).
//!
//! Las medidas van como en las demás fichas: `x` en fracciones del largo de
//! la unidad desde su frente, `z` en fracciones de su altura y `u` en
//! fracciones de su semiancho (la vista frontal y la trasera usan |y|: una
//! pieza a un lado se repite al otro). Los radios, espesores y retiros van en
//! metros. Todo queda dentro de la envolvente de cálculo de la unidad.

use serde::Deserialize;

use super::spec::{Curve, RimStyle};

/// Ficha de un vehículo pesado.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heavy {
    #[serde(default)]
    pub wheels: Wheels,
    pub colors: Colors,
    #[serde(default)]
    pub shells: Vec<Shell>,
    #[serde(default)]
    pub parts: Vec<Part>,
}

/// Llantas y neumáticos (los neumáticos toman el color `trim`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wheels {
    /// `acero` (disco con perforaciones), `rayos` o `tractor` (honda, bajo un
    /// solo neumático ancho).
    #[serde(default = "steel")]
    pub rim: RimStyle,
    /// Rayos de una llanta `rayos`.
    #[serde(default = "ten")]
    pub spokes: u32,
    /// Color de la llanta.
    #[serde(default = "metal")]
    pub color: Paint,
    /// Un segundo neumático por dentro de cada rueda trasera cuya huella en
    /// planta es una sola (los vehículos de diseño): las ruedas gemelas. Queda
    /// dentro del ancho de la unidad.
    #[serde(default)]
    pub inner_duals: bool,
}

impl Default for Wheels {
    fn default() -> Self {
        Self {
            rim: steel(),
            spokes: ten(),
            color: metal(),
            inner_duals: false,
        }
    }
}

fn steel() -> RimStyle {
    RimStyle::Acero
}

fn ten() -> u32 {
    10
}

fn metal() -> Paint {
    Paint::Metal
}

fn chassis() -> Paint {
    Paint::Chassis
}

fn trim() -> Paint {
    Paint::Trim
}

fn yes() -> bool {
    true
}

/// Colores propios de un vehículo pesado (los demás, en `[colors]`: `paint`
/// es la cabina).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    /// Carrocería de carga: caja, tolva o semirremolque.
    pub cargo: [u8; 3],
    /// De dónde sale el color de la carga («color de catálogo: …»).
    pub cargo_note: String,
    /// Bastidor, soportes y bajos.
    pub chassis: [u8; 3],
    /// Aluminio o acero claro: estanques, llantas, escapes.
    pub metal: [u8; 3],
}

/// Color de un casco, una pieza o una región.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Paint {
    /// La pintura de la cabina (`colors.paint`).
    #[default]
    Paint,
    Cargo,
    Trim,
    Chassis,
    Metal,
    Chrome,
    Glass,
    Headlamp,
    Taillamp,
}

/// Vista en que se dibuja una región de un casco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// `[u, z]`, con u = |y| / semiancho: la cara delantera y sus esquinas.
    Front,
    /// `[x, z]`: los costados y las esquinas (ambos lados iguales).
    Side,
    /// `[u, z]`: la cara trasera y sus esquinas.
    Rear,
    /// `[x, u]`: el techo.
    Top,
}

/// Casco de chapa: una superficie barrida en altura cuya planta, en cada
/// altura, es un contorno de esquinas redondeadas. En el hombro (`shoulder`)
/// su planta es exactamente un contorno de la planta del vehículo
/// (`outline`) o un rectángulo propio (`half` y `corners`); arriba y abajo,
/// los perfiles retiran el frente y la cola y angostan el ancho.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    /// Unidad del vehículo (0, la delantera).
    #[serde(default)]
    pub unit: usize,
    pub name: String,
    #[serde(default)]
    pub color: Paint,
    /// Contorno de la carrocería en la planta de la unidad que sigue en el
    /// hombro (0, el primero: la cabina de un camión o tracto).
    #[serde(default)]
    pub outline: Option<usize>,
    /// Tramo `[desde, hasta]` en x: con `outline`, la parte de ese contorno;
    /// sin él, el largo del casco.
    #[serde(default)]
    pub x: Option<[f64; 2]>,
    /// Sin `outline`: semiancho (fracción del de la unidad).
    #[serde(default)]
    pub half: Option<f64>,
    /// Radios (m) de las esquinas en planta, delante y detrás: las del
    /// rectángulo propio o, con `outline`, las de un extremo recortado en el
    /// costado recto.
    #[serde(default)]
    pub corners: [f64; 2],
    /// Base y cumbre (la cumbre incluye el bombeo del techo).
    pub z: [f64; 2],
    /// Altura del hombro: allí la planta es la del contorno, sin retiros
    /// (por omisión, la base).
    #[serde(default)]
    pub shoulder: Option<f64>,
    /// Retiro (m) de la cara delantera según la altura: `[z, metros]`
    /// (inclinación del parabrisas, nariz redondeada).
    #[serde(default)]
    pub front: Curve,
    /// Retiro (m) de la cara trasera según la altura.
    #[serde(default)]
    pub rear: Curve,
    /// Semiancho según la altura: `[z, fracción]` (el costado que se recoge
    /// hacia el techo).
    #[serde(default)]
    pub width: Curve,
    /// Radios (m) del borde del techo: delante, costados y detrás.
    #[serde(default)]
    pub round: [f64; 3],
    /// Bombeo (m) del techo hacia el centro.
    #[serde(default)]
    pub crown: f64,
    /// Sin techo (una tolva o una baranda): su borde superior queda abierto.
    #[serde(default)]
    pub open: bool,
    /// Con tapa inferior.
    #[serde(default)]
    pub floor: bool,
    /// Líneas en el medio de las esquinas en planta y en el borde del techo.
    #[serde(default = "yes")]
    pub edges: bool,
    /// Líneas horizontales alrededor del casco, a estas alturas (`z`).
    #[serde(default)]
    pub lines: Vec<f64>,
    /// Costuras verticales en los costados, en estas `x` (los paneles de una
    /// caja).
    #[serde(default)]
    pub seams: Vec<f64>,
    /// Pasos de rueda recortados sobre las ruedas que caen bajo el casco: su
    /// radio respecto del radio del neumático (sin valor, no se recortan).
    #[serde(default)]
    pub arch: Option<f64>,
    /// Ancho (m) de la moldura oscura alrededor de cada paso de rueda.
    #[serde(default)]
    pub flare: f64,
    /// Piezas sobre la superficie, en orden (una posterior pinta sobre las
    /// anteriores).
    #[serde(default)]
    pub regions: Vec<Region>,
}

/// Región de un casco: lo que queda dentro de su contorno. Con color, lo
/// pinta; sin color es una costura (solo su línea); con `hole`, un hueco.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub name: String,
    #[serde(default)]
    pub color: Option<Paint>,
    pub view: View,
    /// Rectángulo `[a0, a1, b0, b1]` en las coordenadas de la vista (con
    /// `round`, de esquinas redondeadas). En la vista frontal o trasera, un
    /// rectángulo que cruza el centro empieza en u negativo.
    #[serde(default)]
    pub rect: Option<[f64; 4]>,
    /// Contorno por puntos `[a, b]` (curva cerrada suave, o polígono con
    /// `sharp`).
    #[serde(default)]
    pub outline: Option<Curve>,
    #[serde(default)]
    pub sharp: bool,
    /// Radio (m) de las esquinas de un rectángulo.
    #[serde(default)]
    pub round: f64,
    /// Ancho (m) de un burlete oscuro alrededor (el de un vidrio).
    #[serde(default)]
    pub frame: f64,
    /// Hundimiento (m) de la región bajo la superficie (negativo: sobresale).
    /// Los vidrios se hunden 14 mm si no se da.
    #[serde(default)]
    pub inset: Option<f64>,
    /// Un hueco: la superficie se recorta.
    #[serde(default)]
    pub hole: bool,
    /// Barras horizontales: costuras que parten la región en tantas franjas.
    #[serde(default)]
    pub bars: usize,
    /// Lado en que va (`ambos`, `izquierda` o `derecha`): la puerta de una
    /// casa rodante, a un solo lado.
    #[serde(default)]
    pub side: Side,
}

/// Lado de una pieza que no va en ambos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    #[default]
    Ambos,
    Izquierda,
    Derecha,
}

/// Ejes sobre los que va una pieza de las ruedas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axles {
    #[default]
    Traseros,
    Delanteros,
    Todos,
}

/// Pieza de una unidad, por su clase (`kind`).
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Part {
    /// Caja de aristas redondeadas (`round`, m) en `x`, `u` y `z`. Con
    /// `pair`, `u` es |y| y va a ambos lados.
    Caja {
        #[serde(default)]
        unit: usize,
        name: String,
        #[serde(default = "chassis")]
        color: Paint,
        x: [f64; 2],
        u: [f64; 2],
        z: [f64; 2],
        #[serde(default)]
        round: f64,
        #[serde(default)]
        pair: bool,
    },
    /// Cilindro de eje `axis` (`x`, `y` o `z`): `center` son las otras dos
    /// coordenadas (en su orden x, u, z) y `span` el tramo sobre el eje
    /// (en y, como u). Con `domed`, sus extremos son casquetes.
    Cilindro {
        #[serde(default)]
        unit: usize,
        name: String,
        #[serde(default = "metal")]
        color: Paint,
        axis: Axis,
        center: [f64; 2],
        span: [f64; 2],
        radius: f64,
        #[serde(default)]
        pair: bool,
        #[serde(default)]
        domed: bool,
    },
    /// Largueros del bastidor: dos perfiles de `web` (m) de ancho cuya cara
    /// exterior queda a `half` (m) del eje, de `z[0]` a `z[1]`, con
    /// travesaños a la vista entre ellos.
    Bastidor {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        x: [f64; 2],
        z: [f64; 2],
        half: f64,
        #[serde(default = "web")]
        web: f64,
    },
    /// Estanque de combustible: cilindro (`redondo`) o de sección
    /// rectangular redondeada, en `x`, con su centro en `u` y `z` y radio (o
    /// medio alto) `radius` (m), sujeto con zunchos.
    Estanque {
        #[serde(default)]
        unit: usize,
        #[serde(default = "metal")]
        color: Paint,
        x: [f64; 2],
        u: f64,
        z: f64,
        radius: f64,
        #[serde(default)]
        side: Side,
        #[serde(default)]
        rectangular: bool,
    },
    /// Filtro de aire vertical con tapa redondeada y su toma.
    Filtro {
        #[serde(default)]
        unit: usize,
        #[serde(default = "metal")]
        color: Paint,
        x: f64,
        u: f64,
        z: [f64; 2],
        radius: f64,
        #[serde(default)]
        side: Side,
    },
    /// Escape vertical con su protector térmico.
    Escape {
        #[serde(default)]
        unit: usize,
        #[serde(default = "metal")]
        color: Paint,
        x: f64,
        u: f64,
        z: [f64; 2],
        radius: f64,
        #[serde(default)]
        side: Side,
    },
    /// Espejo exterior: carcasa de `size` (m: largo en x, ancho en y y alto)
    /// cuyo borde exterior queda en `u`, a la altura `z` (su pie), con un
    /// brazo hasta la cabina en `arm` (u del arranque).
    Espejo {
        #[serde(default)]
        unit: usize,
        #[serde(default = "trim")]
        color: Paint,
        x: f64,
        z: f64,
        u: f64,
        size: [f64; 3],
        arm: f64,
    },
    /// Peldaños: placas de `depth` (m) de fondo con su cara exterior en `u`,
    /// en `x` (o tras la rueda que alcancen), a las alturas `z`, entre dos
    /// costados y una placa de fondo que suben hasta `top` (z, donde se sujetan
    /// a la cabina o al bastidor; por omisión, sobre el peldaño más alto).
    Peldanos {
        #[serde(default)]
        unit: usize,
        #[serde(default = "trim")]
        color: Paint,
        x: [f64; 2],
        z: Vec<f64>,
        u: f64,
        depth: f64,
        #[serde(default)]
        top: Option<f64>,
    },
    /// Guardabarros sobre las ruedas de `axles`: un arco de chapa (`arc`) o
    /// una placa plana sobre el grupo (con `flat`), de `width` (m) hacia
    /// dentro desde el borde exterior de la rueda.
    Guardabarros {
        #[serde(default)]
        unit: usize,
        #[serde(default = "trim")]
        color: Paint,
        #[serde(default)]
        axles: Axles,
        #[serde(default)]
        flat: bool,
        #[serde(default)]
        width: Option<f64>,
        /// Holgura (m) sobre el neumático.
        #[serde(default = "clearance")]
        clear: f64,
        /// Ángulo (grados) que cubre el arco, centrado arriba.
        #[serde(default = "sweep")]
        sweep: f64,
    },
    /// Faldones tras el último eje de cada grupo trasero.
    Faldones {
        #[serde(default)]
        unit: usize,
        #[serde(default = "trim")]
        color: Paint,
        #[serde(default)]
        axles: Axles,
        /// Altura (z) del borde inferior.
        #[serde(default = "flap_bottom")]
        bottom: f64,
    },
    /// Quinta rueda: placa redonda con su ranura y su base, sobre el
    /// enganche de la unidad (o en `x`), con su cara superior en `z`.
    QuintaRueda {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        #[serde(default)]
        x: Option<f64>,
        z: f64,
        radius: f64,
    },
    /// Patas de apoyo de un semirremolque: dos patas en `x` con su pie, a
    /// `u` del eje, de `z[0]` (suelo, con el pie) a `z[1]` (el piso).
    Patas {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        x: f64,
        u: f64,
        z: [f64; 2],
    },
    /// Lanza en A de un remolque cuyo enganche queda delante de su frente
    /// (voladizo delantero negativo): el acoplador sobre la bola del
    /// enganche, con su cara delantera en él; dos perfiles de `web` (m) de
    /// ancho con el canto exterior sobre la V de la planta
    /// (`plan_view::DRAWBAR_SPREAD`), que siguen bajo la unidad hasta `x`,
    /// donde un travesaño los une sobre el bastidor; de `z[0]` a `z[1]`, y
    /// el gato de apoyo recogido sobre ellos si cabe delante del frente (en
    /// una lanza de 0,30 m o más); con `jack = false`, sin gato. Con
    /// `rise`, la lanza va acodada: recta hasta `knee` (m detrás del
    /// enganche) y, desde ahí, subiendo `rise` (fracción de la altura) hasta
    /// `x`, donde su travesaño queda más alto. Un `knee` en `x` o detrás de
    /// él la deja recta, y sin `rise` no se admite. Con `body`, el frente
    /// (x) de la caja de un remolque cuyo enganche queda en su frente
    /// (voladizo delantero 0: la planta de cálculo empieza en el enganche):
    /// la lanza va dentro de la unidad, del enganche a ese frente, donde la
    /// V llega a su semiancho, y su gato, si cabe delante de él.
    Lanza {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        x: f64,
        z: [f64; 2],
        #[serde(default = "web")]
        web: f64,
        #[serde(default)]
        knee: f64,
        #[serde(default)]
        rise: f64,
        #[serde(default = "yes")]
        jack: bool,
        #[serde(default)]
        body: Option<f64>,
    },
    /// Parabrisas envolvente de un bote: un vidrio curvo en planta, del
    /// centro, en `x[0]`, a sus extremos, en `x[1]` y a ±`u`, adonde llega de
    /// lado (`plan_view::boat_windshield`), que sube de la cubierta, en
    /// `z[0]`, a su borde, en `z[1]`, inclinado hacia dentro: el borde queda
    /// retirado `rake[0]` (m) en el centro y `rake[1]` en los extremos. Su
    /// marco, de `frame`, lleva un perfil al pie, otro en el borde y cinco
    /// parantes. Uno de menos de 0,08 m de alto, lo que miden sus dos
    /// perfiles, no se dibuja.
    Parabrisas {
        #[serde(default)]
        unit: usize,
        #[serde(default = "glass")]
        color: Paint,
        #[serde(default = "metal")]
        frame: Paint,
        x: [f64; 2],
        u: f64,
        z: [f64; 2],
        rake: [f64; 2],
    },
    /// Defensa trasera contra el empotramiento: una barra en `x` (su cara
    /// trasera en x[1]), de `u` de semiancho, entre `z[0]` y `z[1]`, con sus
    /// soportes hasta `top`.
    Defensa {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        x: [f64; 2],
        u: f64,
        z: [f64; 2],
        top: f64,
    },
    /// Defensa lateral: barras horizontales en `x`, a las alturas `z`, con su
    /// cara exterior en `u` y sus soportes. Si `x` alcanza una rueda, va en el
    /// tramo más largo entre ellas.
    Baranda {
        #[serde(default)]
        unit: usize,
        #[serde(default = "chassis")]
        color: Paint,
        x: [f64; 2],
        z: Vec<f64>,
        u: f64,
        top: f64,
    },
    /// Tolva de paneles sobre su piso: frontal (más alto con `guard`, el
    /// protector de la cabina), barandas laterales con postes y largueros, y
    /// portalón colgado de arriba, en `x`, del piso `z[0]` al borde `z[1]`,
    /// con la cara exterior de las barandas en `u`.
    Tolva {
        #[serde(default)]
        unit: usize,
        #[serde(default = "cargo")]
        color: Paint,
        x: [f64; 2],
        z: [f64; 2],
        u: f64,
        /// Borde superior (z) del frontal; sin valor, el de las barandas.
        #[serde(default)]
        guard: Option<f64>,
        /// Postes por baranda.
        #[serde(default = "four")]
        posts: usize,
    },
    /// Cilindro de volteo de una tolva: telescópico, entre el bastidor en
    /// (x[0], z[0]) y la tolva en (x[1], z[1]).
    Volteo {
        #[serde(default)]
        unit: usize,
        #[serde(default = "metal")]
        color: Paint,
        x: [f64; 2],
        z: [f64; 2],
        radius: f64,
    },
    /// Hoja quitanieves: una plancha cóncava hacia delante sobre el contorno
    /// `outline` de la planta, un cuadrilátero que puede ir oblicuo, entre
    /// `z[0]`, con su cuchilla, y `z[1]`.
    Hoja {
        #[serde(default)]
        unit: usize,
        #[serde(default)]
        color: Paint,
        outline: usize,
        z: [f64; 2],
    },
}

/// Eje de un cilindro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
    Z,
}

fn web() -> f64 {
    0.08
}

fn glass() -> Paint {
    Paint::Glass
}

fn cargo() -> Paint {
    Paint::Cargo
}

fn four() -> usize {
    4
}

fn clearance() -> f64 {
    0.06
}

fn sweep() -> f64 {
    150.0
}

fn flap_bottom() -> f64 {
    0.07
}

impl Part {
    /// Unidad en que va la pieza.
    pub fn unit(&self) -> usize {
        match self {
            Part::Caja { unit, .. }
            | Part::Cilindro { unit, .. }
            | Part::Bastidor { unit, .. }
            | Part::Estanque { unit, .. }
            | Part::Filtro { unit, .. }
            | Part::Escape { unit, .. }
            | Part::Espejo { unit, .. }
            | Part::Peldanos { unit, .. }
            | Part::Guardabarros { unit, .. }
            | Part::Faldones { unit, .. }
            | Part::QuintaRueda { unit, .. }
            | Part::Patas { unit, .. }
            | Part::Lanza { unit, .. }
            | Part::Parabrisas { unit, .. }
            | Part::Defensa { unit, .. }
            | Part::Baranda { unit, .. }
            | Part::Tolva { unit, .. }
            | Part::Volteo { unit, .. }
            | Part::Hoja { unit, .. } => *unit,
        }
    }
}

fn in_range(field: &str, values: &[f64], low: f64, high: f64) -> Result<(), String> {
    if values
        .iter()
        .any(|v| !v.is_finite() || *v < low - 1e-9 || *v > high + 1e-9)
    {
        return Err(format!("{field}: un valor queda fuera de [{low}, {high}]"));
    }
    Ok(())
}

fn ordered(field: &str, pair: [f64; 2]) -> Result<(), String> {
    if pair[1] <= pair[0] {
        return Err(format!("{field}: el segundo valor debe ser mayor"));
    }
    Ok(())
}

fn curve(field: &str, points: &Curve) -> Result<(), String> {
    if points.windows(2).any(|w| w[1][0] <= w[0][0]) {
        return Err(format!("{field}: las alturas deben crecer"));
    }
    if points.iter().flatten().any(|v| !v.is_finite()) {
        return Err(format!("{field}: un valor no es un número"));
    }
    Ok(())
}

impl Heavy {
    /// Revisa la ficha: rangos, contornos y cascos.
    pub(super) fn check(&self) -> Result<(), String> {
        if self.colors.cargo_note.trim().is_empty() {
            return Err("heavy.colors.cargo_note: falta de dónde sale el color".into());
        }
        if self.shells.is_empty() {
            return Err("heavy.shells: hace falta al menos un casco".into());
        }
        for s in &self.shells {
            let at = |field: &str| format!("heavy.shells «{}».{field}", s.name);
            in_range(&at("z"), &s.z, 0.0, 1.0)?;
            ordered(&at("z"), s.z)?;
            if let Some(x) = s.x {
                in_range(&at("x"), &x, 0.0, 1.0)?;
                ordered(&at("x"), x)?;
            }
            if s.outline.is_none() && (s.x.is_none() || s.half.is_none()) {
                return Err(format!(
                    "{}: sin `outline`, el casco necesita `x` y `half`",
                    at("outline")
                ));
            }
            if let Some(half) = s.half {
                in_range(&at("half"), &[half], 0.0, 1.0)?;
            }
            if let Some(shoulder) = s.shoulder {
                in_range(&at("shoulder"), &[shoulder], s.z[0], s.z[1])?;
            }
            curve(&at("front"), &s.front)?;
            curve(&at("rear"), &s.rear)?;
            curve(&at("width"), &s.width)?;
            in_range(&at("lines"), &s.lines, s.z[0], s.z[1])?;
            in_range(&at("seams"), &s.seams, 0.0, 1.0)?;
            if s.width.iter().any(|q| q[1] <= 0.0 || q[1] > 1.0 + 1e-9) {
                return Err(format!("{}: el semiancho va de 0 a 1", at("width")));
            }
            if s.front.iter().chain(&s.rear).any(|q| q[1] < -1e-9) {
                return Err(format!("{}: un retiro no puede ser negativo", at("front")));
            }
            if s.round.iter().chain([&s.crown]).any(|r| *r < 0.0) {
                return Err(format!("{}: los radios no son negativos", at("round")));
            }
            for r in &s.regions {
                let at =
                    |field: &str| format!("heavy.shells «{}».regions «{}».{field}", s.name, r.name);
                match (&r.rect, &r.outline) {
                    (Some(rect), None) => {
                        ordered(&at("rect"), [rect[0], rect[1]])?;
                        ordered(&at("rect"), [rect[2], rect[3]])?;
                    }
                    (None, Some(points)) if points.len() >= 3 => {}
                    (None, Some(_)) => {
                        return Err(format!("{}: hacen falta tres puntos", at("outline")))
                    }
                    _ => {
                        return Err(format!(
                            "{}: la región necesita `rect` o `outline` (uno de ellos)",
                            at("rect")
                        ))
                    }
                }
                if r.hole && r.color.is_some() {
                    return Err(format!("{}: un hueco no lleva color", at("hole")));
                }
                if r.round < 0.0 || r.frame < 0.0 {
                    return Err(format!("{}: no puede ser negativo", at("round")));
                }
            }
        }
        for p in &self.parts {
            let unit = p.unit();
            if unit > 8 {
                return Err(format!("heavy.parts: unidad {unit} fuera de rango"));
            }
            if let Part::Lanza {
                x,
                z,
                web,
                knee,
                rise,
                body,
                ..
            } = p
            {
                if let Some(front) = body {
                    in_range("heavy.parts lanza.body", &[*front], 0.0, 1.0)?;
                }
                in_range("heavy.parts lanza.x", &[*x], 0.0, 1.0)?;
                in_range("heavy.parts lanza.z", z, 0.0, 1.0)?;
                ordered("heavy.parts lanza.z", *z)?;
                if !web.is_finite() || *web <= 0.0 {
                    return Err("heavy.parts lanza.web: debe ser positivo".into());
                }
                if !knee.is_finite() || *knee < 0.0 {
                    return Err("heavy.parts lanza.knee: no puede ser negativo".into());
                }
                // Su travesaño, subido, no pasa del alto de la unidad.
                in_range("heavy.parts lanza.rise", &[*rise], 0.0, 1.0 - z[1])?;
                if *knee > 0.0 && *rise == 0.0 {
                    return Err("heavy.parts lanza.knee: sin rise, la lanza no tiene codo".into());
                }
            }
            if let Part::Parabrisas { x, u, z, rake, .. } = p {
                in_range("heavy.parts parabrisas.x", x, 0.0, 1.0)?;
                ordered("heavy.parts parabrisas.x", *x)?;
                in_range("heavy.parts parabrisas.u", &[*u], 0.0, 1.0)?;
                if *u <= 0.0 {
                    return Err("heavy.parts parabrisas.u: debe ser positivo".into());
                }
                in_range("heavy.parts parabrisas.z", z, 0.0, 1.0)?;
                ordered("heavy.parts parabrisas.z", *z)?;
                if rake.iter().any(|r| !r.is_finite() || *r < 0.0) {
                    return Err("heavy.parts parabrisas.rake: no puede ser negativo".into());
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_read_by_kind_and_reject_unknown_fields() {
        let text = r#"
            [colors]
            cargo = [1, 2, 3]
            cargo_note = "gris"
            chassis = [4, 5, 6]
            metal = [7, 8, 9]
            [[shells]]
            name = "cabina"
            outline = 0
            z = [0.2, 1.0]
            [[parts]]
            kind = "estanque"
            x = [0.3, 0.45]
            u = 0.6
            z = 0.2
            radius = 0.3
            side = "izquierda"
            [[parts]]
            kind = "quinta_rueda"
            z = 0.33
            radius = 0.45
        "#;
        let heavy: Heavy = toml::from_str(text).unwrap();
        assert_eq!(heavy.parts.len(), 2);
        assert!(matches!(
            heavy.parts[0],
            Part::Estanque {
                side: Side::Izquierda,
                ..
            }
        ));
        assert!(heavy.check().is_ok());
        let typo = text.replace("radius = 0.45", "radius = 0.45\nradio = 1");
        assert!(toml::from_str::<Heavy>(&typo).is_err());
        let unknown = text.replace("quinta_rueda", "sexta_rueda");
        assert!(toml::from_str::<Heavy>(&unknown).is_err());
    }

    /// Una lanza admite perfiles de ancho positivo (ni cero ni negativo, ni
    /// infinito ni `nan`, que TOML admite), un codo (`knee`) que no sea
    /// negativo y solo con su subida (`rise`), y una subida que lleve su
    /// travesaño hasta el alto de la unidad, no más.
    #[test]
    fn a_drawbar_checks_its_web_knee_and_rise() {
        let check = |fields: &str| {
            let text = format!(
                r#"
                [colors]
                cargo = [1, 2, 3]
                cargo_note = "gris"
                chassis = [4, 5, 6]
                metal = [7, 8, 9]
                [[shells]]
                name = "casco"
                outline = 0
                z = [0.25, 0.75]
                [[parts]]
                unit = 1
                kind = "lanza"
                x = 0.03
                z = [0.19, 0.25]
                {fields}
                "#
            );
            toml::from_str::<Heavy>(&text).unwrap().check()
        };
        for fields in [
            "",
            "web = 0.08",
            "knee = 1.15\nrise = 0.09",
            "rise = 0.75",
            "jack = false",
            "body = 0.03",
        ] {
            assert!(check(fields).is_ok(), "{fields}");
        }
        for fields in [
            "web = 0.0",
            "web = -0.08",
            "web = inf",
            "web = nan",
            "knee = -0.1\nrise = 0.09",
            "knee = inf\nrise = 0.09",
            "knee = nan\nrise = 0.09",
            "knee = 1.15",
            "rise = -0.01",
            "rise = nan",
            "rise = 0.76",
            "body = 1.5",
            "body = -0.1",
            "body = nan",
        ] {
            assert!(check(fields).is_err(), "{fields}");
        }
    }

    /// Una región va a los dos lados del casco, o a uno solo con `side` (la
    /// puerta de una casa rodante); otro lado no se admite.
    #[test]
    fn a_region_goes_to_both_sides_or_to_one() {
        let text = r#"
            [colors]
            cargo = [1, 2, 3]
            cargo_note = "gris"
            chassis = [4, 5, 6]
            metal = [7, 8, 9]
            [[shells]]
            name = "casa rodante"
            outline = 0
            z = [0.24, 1.0]
            [[shells.regions]]
            name = "ventana"
            color = "glass"
            view = "side"
            rect = [0.4, 0.5, 0.5, 0.7]
            [[shells.regions]]
            name = "puerta"
            view = "side"
            side = "izquierda"
            rect = [0.3, 0.35, 0.26, 0.82]
        "#;
        let heavy: Heavy = toml::from_str(text).unwrap();
        assert!(heavy.check().is_ok());
        let sides: Vec<Side> = heavy.shells[0].regions.iter().map(|r| r.side).collect();
        assert_eq!(sides, [Side::Ambos, Side::Izquierda]);
        let wrong = text.replace("\"izquierda\"", "\"arriba\"");
        assert!(toml::from_str::<Heavy>(&wrong).is_err());
    }
}
