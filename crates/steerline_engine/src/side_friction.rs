//! Fricción lateral máxima por velocidad, según la norma de diseño.
//!
//! La fricción lateral (transversal) f fija, con el peralte e, el radio mínimo
//! por velocidad, R = v² / (127 · (e + f)) con v en km/h. Cada norma la da en
//! una tabla por velocidad; aquí, pares (km/h, f) con f como fracción. Entre
//! dos filas se interpola en línea recta; bajo la primera fila rige la
//! primera y sobre la última, la última. En ninguna tabla f sube con la
//! velocidad: baja o, en los tramos llanos de las de Japón y de Corea, se
//! mantiene.

use serde::{Deserialize, Serialize};

/// La norma de la tabla de fricción lateral.
///
/// Se guarda con los ajustes de cada simulación y de cada perfil de
/// velocidad. Los que se guardaron antes de que hubiera normas se leen como
/// `Mop`, la única tabla que había.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Standard {
    /// Basada en el Manual de Carreteras, Vol. 3, del MOP (Chile).
    #[default]
    #[serde(rename = "mop")]
    Mop,
    /// Basada en AASHTO, *A Policy on Geometric Design of Highways and
    /// Streets*, 7.ª ed. (2018).
    #[serde(rename = "aashto")]
    Aashto,
    /// Basada en la Norma 3.1-IC Trazado (Orden FOM/273/2016, España).
    #[serde(rename = "3.1-ic")]
    Es31Ic,
    /// Derivada del Sétra, *Comprendre les principaux paramètres de
    /// conception géométrique des routes* (2006, Francia), umbral *confort*.
    #[serde(rename = "setra-2006")]
    FrSetra2006,
    /// Basada en el DM 5 novembre 2001 (Italia), fila de las vías
    /// extraurbanas.
    #[serde(rename = "dm-2001-extraurbane")]
    ItExtraurban,
    /// Basada en el DM 5 novembre 2001 (Italia), fila de las vías urbanas.
    #[serde(rename = "dm-2001-urbane")]
    ItUrban,
    /// «Kozorei»: la del comentario del 道路構造令 (Japón) que reproduce el
    /// MLIT.
    #[serde(rename = "kozorei-2021")]
    JpKozorei,
    /// «Gujo Gyuchik»: la del comentario de MOLIT (el 해설 de 2021) al
    /// 도로의 구조·시설 기준에 관한 규칙 (Corea).
    #[serde(rename = "gujo-2021")]
    KrGujo,
}

/// Basada en el Manual de Carreteras, Vol. 3, ed. 2020, del MOP (Chile):
/// Tabla 3.504.203(3).A, fila «tmax». Sus valores de 25 a 65 km/h coinciden
/// con la Tabla 3.404.304.A y los de 70 a 100 km/h vienen de la Tabla
/// 3.203.302.B; la fila de la 3.504.203(3).A reproduce ambas. Las tablas se
/// dan en %; aquí, como fracción. No cubre sobre 100 km/h ni bajo 25 km/h.
const MOP: &[(f64, f64)] = &[
    (25.0, 0.310),
    (30.0, 0.280),
    (35.0, 0.250),
    (40.0, 0.230),
    (45.0, 0.210),
    (50.0, 0.190),
    (55.0, 0.180),
    (60.0, 0.170),
    (65.0, 0.160),
    (70.0, 0.149),
    (80.0, 0.122),
    (90.0, 0.114),
    (100.0, 0.105),
];

/// Basada en AASHTO, *A Policy on Geometric Design of Highways and Streets*,
/// 7.ª ed. (2018): Tabla 3-7 «Minimum Radius Using Limiting Values of e and f»,
/// pp. 3-34 y 3-35, columna métrica «Maximum f» por velocidad de diseño. La
/// tabla da la misma f con cada peralte máximo (4, 6, 8, 10 y 12 %). No cubre
/// sobre 130 km/h ni bajo 15 km/h.
const AASHTO: &[(f64, f64)] = &[
    (15.0, 0.40),
    (20.0, 0.35),
    (30.0, 0.28),
    (40.0, 0.23),
    (50.0, 0.19),
    (60.0, 0.17),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.11),
    (120.0, 0.09),
    (130.0, 0.08),
];

/// Basada en la Norma 3.1-IC Trazado, de la Instrucción de Carreteras (Orden
/// FOM/273/2016), BOE núm. 55, de 4 de marzo de 2016, pág. 17693: Tabla 4.3
/// «Coeficiente de rozamiento transversal máximo movilizado» (ft máx) por
/// velocidad específica. No cubre sobre 140 km/h ni bajo 40 km/h.
const ES_3_1_IC: &[(f64, f64)] = &[
    (40.0, 0.180),
    (50.0, 0.166),
    (60.0, 0.151),
    (70.0, 0.137),
    (80.0, 0.122),
    (90.0, 0.113),
    (100.0, 0.104),
    (110.0, 0.096),
    (120.0, 0.087),
    (130.0, 0.078),
    (140.0, 0.069),
];

/// Derivada del Sétra, *Comprendre les principaux paramètres de conception
/// géométrique des routes*, colección «Les rapports», enero de 2006, p. 16:
/// la tabla de radios mínimos por velocidad y peralte, umbral *confort*.
/// Francia no publica una tabla de fricción lateral (ni la ARP 2022 ni la
/// ICTAAL la traen). De cada radio R, con su peralte e, sale
/// f = v² / (127 · R) − e; por velocidad se toma la menor f de las cinco filas
/// de peralte (−2,5; 0; 2,5; 5 y 7 %), redondeada hacia abajo a la milésima:
/// una f menor da una velocidad menor en curva, del lado seguro. No cubre
/// sobre 130 km/h ni bajo 50 km/h.
const FR_SETRA_2006: &[(f64, f64)] = &[
    (50.0, 0.199),
    (70.0, 0.159),
    (90.0, 0.134),
    (110.0, 0.117),
    (130.0, 0.105),
];

/// Basada en el DM 5 novembre 2001, n. 6792, «Norme funzionali e geometriche
/// per la costruzione delle strade» (Italia), Gazzetta Ufficiale n. 3 del
/// 4-1-2002, suplemento ordinario n. 5, pág. 72, apartado 5.2.4: tabla de la
/// «quota limite del coefficiente di aderenza impegnabile trasversalmente»
/// (ft max) por velocidad, fila de las «strade tipo A, B, C, F extra urbane,
/// e relative strade di servizio». No cubre sobre 140 km/h ni bajo 40 km/h.
const IT_EXTRAURBAN: &[(f64, f64)] = &[
    (40.0, 0.21),
    (60.0, 0.17),
    (80.0, 0.13),
    (100.0, 0.11),
    (120.0, 0.10),
    (140.0, 0.09),
];

/// La misma tabla del DM 5 novembre 2001 (pág. 72), fila de las «strade tipo
/// D, E, F urbane, e relative strade di servizio». No cubre sobre 80 km/h ni
/// bajo 25 km/h.
const IT_URBAN: &[(f64, f64)] = &[(25.0, 0.22), (40.0, 0.21), (60.0, 0.20), (80.0, 0.16)];

/// La del 道路構造令 (Japón), «Kozorei» en Steerline. Del MLIT,
/// «道路構造令について（３）～道路構造の各規定～», sección «４ 線形»,
/// «４－１－１ 曲線半径», p. 77: el «表 最小曲線半径の算定値», columna
/// «設計上の横すべり摩擦係数 f», por velocidad de proyecto; la lámina la toma
/// del comentario de pago de la Japan Road Association,
/// «道路構造令の解説と運用» (marzo de 2021). Son valores de comodidad, no de
/// adherencia, y llanos bajo 40 km/h: a velocidad de maniobra, los más bajos
/// de Steerline con los de Corea. No cubre sobre 120 km/h ni bajo 20 km/h.
const JP_KOZOREI: &[(f64, f64)] = &[
    (20.0, 0.15),
    (30.0, 0.15),
    (40.0, 0.15),
    (50.0, 0.14),
    (60.0, 0.13),
    (80.0, 0.12),
    (100.0, 0.11),
    (120.0, 0.10),
];

/// La de MOLIT (Corea), «Gujo Gyuchik» en Steerline:
/// «도로의 구조·시설 기준에 관한 규칙 해설» (diciembre de 2021), p. 225,
/// tabla 5-1 «설계속도에 따른 횡방향미끄럼마찰계수», por velocidad de
/// proyecto. Es del comentario, no del reglamento, que solo da los radios que
/// salen de ella (art. 19). Son valores de comodidad (pp. 224–225), llanos
/// bajo 50 km/h: a velocidad de maniobra, los más bajos de Steerline con los
/// de Japón. No cubre sobre 120 km/h ni bajo 20 km/h.
const KR_GUJO: &[(f64, f64)] = &[
    (20.0, 0.16),
    (30.0, 0.16),
    (40.0, 0.16),
    (50.0, 0.16),
    (60.0, 0.14),
    (70.0, 0.13),
    (80.0, 0.12),
    (90.0, 0.11),
    (100.0, 0.11),
    (110.0, 0.10),
    (120.0, 0.10),
];

impl Standard {
    /// Las normas, en el orden en que se ofrecen.
    pub const ALL: [Standard; 8] = [
        Standard::Mop,
        Standard::Aashto,
        Standard::Es31Ic,
        Standard::FrSetra2006,
        Standard::ItExtraurban,
        Standard::ItUrban,
        Standard::JpKozorei,
        Standard::KrGujo,
    ];

    /// Su tabla: pares (km/h, f), de menor a mayor velocidad.
    pub fn table(self) -> &'static [(f64, f64)] {
        match self {
            Standard::Mop => MOP,
            Standard::Aashto => AASHTO,
            Standard::Es31Ic => ES_3_1_IC,
            Standard::FrSetra2006 => FR_SETRA_2006,
            Standard::ItExtraurban => IT_EXTRAURBAN,
            Standard::ItUrban => IT_URBAN,
            Standard::JpKozorei => JP_KOZOREI,
            Standard::KrGujo => KR_GUJO,
        }
    }

    /// El texto con que se guarda: el mismo que en los ajustes guardados.
    pub fn id(self) -> &'static str {
        match self {
            Standard::Mop => "mop",
            Standard::Aashto => "aashto",
            Standard::Es31Ic => "3.1-ic",
            Standard::FrSetra2006 => "setra-2006",
            Standard::ItExtraurban => "dm-2001-extraurbane",
            Standard::ItUrban => "dm-2001-urbane",
            Standard::JpKozorei => "kozorei-2021",
            Standard::KrGujo => "gujo-2021",
        }
    }

    /// La norma guardada como `id`, si es una.
    pub fn from_id(id: &str) -> Option<Standard> {
        Standard::ALL.into_iter().find(|s| s.id() == id)
    }

    /// La mayor f de la tabla, la de su primera fila.
    pub fn highest(self) -> f64 {
        self.table()[0].1
    }
}

/// Fricción lateral de la tabla de `standard` a `speed_kmh`, interpolada en
/// línea recta.
///
/// Bajo la menor velocidad de la tabla da la f de la menor; sobre la mayor da
/// la f de la mayor y `true`, para avisar que la velocidad pasa la tabla.
pub fn table_friction(standard: Standard, speed_kmh: f64) -> (f64, bool) {
    let table = standard.table();
    let (first, last) = (table[0], table[table.len() - 1]);
    if speed_kmh <= first.0 {
        return (first.1, false);
    }
    if speed_kmh > last.0 {
        return (last.1, true);
    }
    for pair in table.windows(2) {
        let ((v0, f0), (v1, f1)) = (pair[0], pair[1]);
        if speed_kmh <= v1 {
            return (f0 + (f1 - f0) * (speed_kmh - v0) / (v1 - v0), false);
        }
    }
    (last.1, false)
}
