//! Fricción lateral máxima por velocidad, según la norma de diseño.
//!
//! La fricción lateral (transversal) f fija, con el peralte e, el radio mínimo
//! por velocidad, R = v² / (127 · (e + f)) con v en km/h. Cada norma la da en
//! una tabla por velocidad o, la sueca y la polaca, con una fórmula; aquí,
//! pares (km/h, f) con f como fracción. Entre dos filas se interpola en
//! línea recta; bajo la primera fila rige la primera y sobre la última, la
//! última. En ninguna tabla f sube con la velocidad: baja o, en algunos tramos,
//! se mantiene.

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
    /// Basada en la CJJ 37-2012 (China), de las vías urbanas: el valor límite
    /// de su radio mínimo con peralte.
    #[serde(rename = "cjj-37-2012")]
    CnCjj37,
    /// Basada en la NOM-004-SEDATU-2023 (México), de las vías urbanas.
    #[serde(rename = "nom-004-sedatu-2023")]
    MxNom004,
    /// Basada en el Manual de Proyecto Geométrico de Carreteras de la SCT
    /// (México, 2018): su tabla de las curvas en intersecciones.
    #[serde(rename = "sct-2018")]
    MxSct2018,
    /// Basada en el Manual de Carreteras: Diseño Geométrico DG-2018 del MTC
    /// (Perú): la fricción de su tabla de radios mínimos.
    #[serde(rename = "dg-2018")]
    PeDg2018,
    /// Basada en el Manual de projeto geométrico de rodovias rurais del DNER
    /// (Brasil, 1999): su cuadro de la fricción transversal máxima admisible.
    #[serde(rename = "dner-1999")]
    BrDner1999,
    /// Basada en el suplemento de Main Roads Western Australia a la Part 3 de
    /// la Guide to Road Design de Austroads (Australia Occidental, 2026): su
    /// tabla de fricción lateral para coches y camiones.
    #[serde(rename = "mrwa-2026")]
    AuMrwa2026,
    /// Basada en la Part 3 de la Guide to Road Design de Austroads (Australia,
    /// 2026): su tabla de fricción lateral, columna deseable de los coches.
    #[serde(rename = "austroads-2026")]
    AuAustroads2026,
    /// La fórmula de la fricción lateral de la VGU de Trafikverket (Suecia,
    /// 2024:148), por velocidad.
    #[serde(rename = "vgu-2024")]
    SeVgu2024,
    /// Basada en la guía 30/2013 del Liikennevirasto (Finlandia): su tabla de
    /// fricción lateral, columna de nivel bueno y satisfactorio.
    #[serde(rename = "lo-30-2013")]
    FiLo30,
    /// La fórmula de los radios de las calles de la WR-D-24-2 (Polonia,
    /// 2026), por velocidad.
    #[serde(rename = "wr-d-24-2")]
    PlWrd24,
    /// Basada en la guía N-V120 de Statens vegvesen (Noruega, 2022): su tabla
    /// de fricción lateral, fila del factor de seguridad 1,10.
    #[serde(rename = "v120-2022")]
    NoV120,
    /// Basada en la norma de diseño geométrico de carreteras del MOTC (Taiwán,
    /// 2026): su tabla de fricción lateral, columna de la vía principal.
    #[serde(rename = "motc-2026")]
    TwMotc2026,
    /// Basada en las Vejregler de Vejdirektoratet (Dinamarca, 2023): la tabla
    /// de fricción del manual de bases de diseño de las áreas de tráfico.
    #[serde(rename = "vejregler-2023")]
    DkVejregler2023,
    /// Basada en el suplemento de Columbia Británica a la guía de la TAC
    /// (Canadá, 2019): la fricción con que calcula sus peraltes.
    #[serde(rename = "bc-moti-2019")]
    CaBcMoti2019,
    /// Basada en el Road Design Manual de Kenia (RDM 1.3, 2025): su tabla de
    /// fricción, fila de las carreteras pavimentadas.
    #[serde(rename = "rdm-1.3-2025")]
    KeRdm2025,
    /// Basada en el Manual de Carreteras del Paraguay (MOPC, revisión 2019): su
    /// tabla de los radios mínimos de las carreteras.
    #[serde(rename = "mopc-2019")]
    PyMopc2019,
    /// Basada en la Pedoman Desain Geometrik Jalan de Bina Marga (Indonesia,
    /// 2021): su tabla de los radios mínimos.
    #[serde(rename = "pdgj-2021")]
    IdPdgj2021,
    /// Basada en las directrices de calles urbanas (2020) y, desde 60 km/h, en
    /// las de carreteras interurbanas (2018) de Israel.
    #[serde(rename = "hanchayot-2020")]
    IlHanchayot2020,
    /// Basada en el «Red Book» de Sudáfrica (2000): su tabla de los radios
    /// mínimos de las vías urbanas.
    #[serde(rename = "red-book-2000")]
    ZaRedBook2000,
    /// Basada en la *Ghana Road Design Guide 2023* (Ghana), su tabla de la
    /// fricción de diseño.
    #[serde(rename = "rdg-2023")]
    GhRdg2023,
    /// Basada en el Manual de Carreteras de la SOPTRAVI (Honduras, 1996): su
    /// tabla de los radios mínimos absolutos.
    #[serde(rename = "soptravi-1996")]
    HnSoptravi1996,
    /// Basada en las normas de construcción de carreteras de Armenia (HHShN
    /// 32-01-2022): su tabla del coeficiente de fuerza transversal.
    #[serde(rename = "hhshn-32-01-2022")]
    AmHhshn2022,
    /// Basada en el manual de trazado de la administración de carreteras de
    /// Mozambique (ANE, 2019): la menor de sus dos tablas de las carreteras
    /// pavimentadas.
    #[serde(rename = "ane-2019")]
    MzAne2019,
    /// Basada en la Figure 202.2 del *Highway Design Manual* de Caltrans
    /// (California, capítulo 200, septiembre de 2023).
    #[serde(rename = "hdm-2023")]
    UsCaHdm2023,
    /// Basada en el Road Geometric Design Manual de Tanzania (RGDM, 2011): su
    /// tabla de fricción lateral.
    #[serde(rename = "rgdm-2011")]
    TzRgdm2011,
    /// Basada en el manual de caminos de poco tránsito de Zambia (RDA, 2019): su
    /// tabla general, la de los caminos rurales pavimentados.
    #[serde(rename = "rda-2019")]
    ZmRda2019,
    /// Basada en el Low Volume Roads Manual de Malaui (LVRM, 2020): su tabla
    /// general de fricción, fila de los caminos pavimentados.
    #[serde(rename = "lvrm-2020")]
    MwLvrm2020,
    /// Basada en el manual de diseño geométrico de la administración de carreteras
    /// de Etiopía (ERA, 2013): la menor de sus dos tablas de las carreteras
    /// pavimentadas.
    #[serde(rename = "era-2013")]
    EtEra2013,
    /// Basada en el manual de los caminos de poco tránsito de Sudán del Sur (MRB,
    /// 2013): la fila de los caminos sin pavimentar.
    #[serde(rename = "mrb-2013")]
    SsMrb2013,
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
/// de Steerline, con los de Ghana, que los repite, y los de Corea y de China.
/// No cubre sobre 120 km/h ni bajo 20 km/h.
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
/// bajo 50 km/h: a velocidad de maniobra, los más bajos de Steerline, con los
/// de Japón, de Ghana y de China. No cubre sobre 120 km/h ni bajo 20 km/h.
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

/// La de la CJJ 37-2012, «城市道路工程设计规范» (China), norma de diseño de
/// las vías urbanas del Ministerio de Vivienda y Desarrollo Urbano-Rural: en
/// la explicación de la cláusula 6.2.2 (条文说明), p. 70, la tabla 9
/// «圆曲线半径计算表», «横向力系数μ» del valor límite del radio mínimo con
/// peralte (设超高最小半径极限值), por velocidad de proyecto. Llana bajo 50 km/h
/// y sobre 80 km/h: a velocidad de maniobra, igual a la de Corea. No cubre
/// sobre 100 km/h ni bajo 20 km/h.
const CN_CJJ37: &[(f64, f64)] = &[
    (20.0, 0.16),
    (30.0, 0.16),
    (40.0, 0.16),
    (50.0, 0.16),
    (60.0, 0.15),
    (80.0, 0.14),
    (100.0, 0.14),
];

/// La de la NOM-004-SEDATU-2023, «Estructura y diseño para vías urbanas.
/// Especificaciones y aplicación» (México; DOF del 12-04-2024), apartado
/// 7.5.2: tabla 29 «Velocidad de proyecto y coeficiente de fricción lateral».
/// No cubre sobre 80 km/h ni bajo 30 km/h.
const MX_NOM004: &[(f64, f64)] = &[
    (30.0, 0.280),
    (40.0, 0.230),
    (50.0, 0.190),
    (60.0, 0.165),
    (70.0, 0.150),
    (80.0, 0.140),
];

/// La del Manual de Proyecto Geométrico de Carreteras de la SCT (México),
/// edición 2018: Tabla VII.11 «Radios mínimos para curvas en
/// intersecciones», p. 299, fila «Coeficiente de fricción lateral (µ)» por
/// velocidad de proyecto en el ramal o rampa; la repiten la Tabla VII.32
/// (p. 345) y la Tabla IX.21 (p. 524). Su nota manda las velocidades de
/// 70 km/h o más a los valores de camino abierto, los de su Tabla III.3
/// (p. 107), que son los de AASHTO. No cubre sobre 70 km/h ni bajo 25 km/h.
const MX_SCT2018: &[(f64, f64)] = &[
    (25.0, 0.32),
    (30.0, 0.27),
    (40.0, 0.23),
    (50.0, 0.20),
    (60.0, 0.17),
    (70.0, 0.15),
];

/// La del *Manual de Carreteras: Diseño Geométrico* DG-2018 del MTC (Perú),
/// aprobado por la R.D. N° 03-2018-MTC/14 («Revisada y Corregida a Enero de
/// 2018»): Tabla 302.02 «Radios mínimos y peraltes máximos para diseño de
/// carreteras», p. 129, columna «ƒ máx.» por velocidad de diseño, la misma
/// con cada peralte máximo (4, 6, 8 y 12 %). La calcula con la fórmula de
/// Steerline (apartado 302.04.02, p. 128). Llana de 30 a 40 km/h y de 70 a
/// 80 km/h; desde 80 km/h, igual a la de AASHTO. No cubre sobre 130 km/h ni
/// bajo 30 km/h; bajo 30 km/h, el manual también da 0,17: la Tabla 302.03
/// (p. 132), la de las carreteras de tercera clase, rotula esa fila «30 (ó
/// menos)».
const PE_DG2018: &[(f64, f64)] = &[
    (30.0, 0.17),
    (40.0, 0.17),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.14),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.11),
    (120.0, 0.09),
    (130.0, 0.08),
];

/// La del *Manual de projeto geométrico de rodovias rurais* del DNER (Brasil),
/// IPR 706, 1999, aprobado por la Resolución nº 15/99 de su Conselho
/// Administrativo: Quadro 5.4.3.1 «Valores máximos admissíveis de
/// coeficientes de atrito transversal», p. 71, fila «Coeficiente de atrito
/// transversal fmax» por velocidad directriz, una sola f con cualquier peralte
/// máximo (de 4 a 12 %, p. 98). La calcula con la fórmula de Steerline (la
/// misma página). Llana de 60 a 70 km/h y de 80 a 90 km/h; más baja que la de
/// AASHTO hasta 60 km/h y más alta desde 90 km/h. No cubre sobre 120 km/h ni
/// bajo 30 km/h, y bajo 30 km/h el manual no da fila ni regla: rige la
/// primera, como en todas las tablas. El DNIT la repite hasta 110 km/h en el
/// IPR 740 (2010), Tabela 44, p. 237.
const BR_DNER1999: &[(f64, f64)] = &[
    (30.0, 0.20),
    (40.0, 0.18),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.14),
    (100.0, 0.13),
    (110.0, 0.12),
    (120.0, 0.11),
];

/// La de Main Roads Western Australia (Australia Occidental), *Main Roads
/// Supplement to the Austroads Guide to Road Design – Part 3: Geometric
/// Design*, D24#960516, junio de 2026 (revisión 4E, del 4-06-2026): apartado
/// 7.6, Table 7.5 «Recommended Side Friction Factors for Cars and Trucks»,
/// p. 30, columna «Des max» por velocidad de proyecto. Una sola tabla para
/// coches y camiones: Main Roads diseña toda vía para camiones y toma la f de
/// los coches salvo donde manda el umbral de vuelco estático de los camiones
/// (la misma página), y su nota 1 (p. 31) no pide una velocidad de proyecto
/// aparte para los camiones. Sus *Horizontal Curve Tables* (versión 5,
/// D24#871795, junio de 2024) calculan con esta columna y con la fórmula de
/// Steerline (§3.4, p. 5). Llana de 30 a 60 km/h y de 100 a 110 km/h. No
/// cubre sobre 110 km/h ni bajo 30 km/h, y bajo 30 km/h el suplemento no da
/// fila ni regla: rige la primera, como en todas las tablas, el mismo 0,24
/// que la tabla da hasta 60 km/h.
const AU_MRWA2026: &[(f64, f64)] = &[
    (30.0, 0.24),
    (40.0, 0.24),
    (50.0, 0.24),
    (60.0, 0.24),
    (70.0, 0.19),
    (80.0, 0.16),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.12),
];

/// La de Austroads (Australia), *Guide to Road Design Part 3: Geometric
/// Design*, edición 4.0, AGRD03-26, publicada en junio de 2026: apartado 7.6,
/// Table 7.5 «Recommended side friction factors for cars and trucks», p. 199,
/// columna «Des max» de los coches por velocidad de proyecto. La guía usa la
/// fórmula de Steerline (ecuación 5, apartado 7.4.1, p. 189), y los radios
/// mínimos «Des min» de su Table 7.6 (p. 200) salen de esta columna. Vale
/// solo en pavimento sellado (Commentary 16, p. 378). Llana de 40 a 50 km/h,
/// de 100 a 110 km/h y de 120 a 130 km/h. No cubre sobre 130 km/h ni bajo
/// 40 km/h, y bajo 40 km/h la guía no da fila ni regla: rige la primera, como
/// en todas las tablas. La Part 3 manda a los proyectistas de Nueva Zelanda
/// al manual de su NZ Transport Agency (apartado 7.7.2, p. 204).
const AU_AUSTROADS2026: &[(f64, f64)] = &[
    (40.0, 0.30),
    (50.0, 0.30),
    (60.0, 0.24),
    (70.0, 0.19),
    (80.0, 0.16),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.12),
    (120.0, 0.11),
    (130.0, 0.11),
];

/// La de Trafikverket (Suecia), *Vägars och gators utformning (VGU): Krav,
/// Grundvärden*, publicación 2024:148, versión 2.0, de 16-12-2026: la
/// «dimensionerande sidofriktion» de sus apartados 3.1.3 (p. 8 del PDF) y
/// 3.3.1 (p. 38), fs = 0,28 · e^(−0,0096 · V), con V en km/h, que su Figur 3.1
/// (p. 7) dibuja de 10 a 130 km/h. No es una tabla: cada fila es la fórmula,
/// redondeada hacia abajo a la milésima, del lado seguro. Es la de la
/// conducción suave; la dura usa un 50 % más (p. 42). No cubre sobre 130 km/h
/// ni bajo 10 km/h.
const SE_VGU2024: &[(f64, f64)] = &[
    (10.0, 0.254),
    (20.0, 0.231),
    (30.0, 0.209),
    (40.0, 0.190),
    (50.0, 0.173),
    (60.0, 0.157),
    (70.0, 0.142),
    (80.0, 0.129),
    (90.0, 0.118),
    (100.0, 0.107),
    (110.0, 0.097),
    (120.0, 0.088),
    (130.0, 0.080),
];

/// La del Liikennevirasto (Finlandia; hoy, Väylävirasto), *Tien suuntauksen
/// suunnittelu*, Liikenneviraston ohjeita 30/2013, en la lista de guías
/// vigentes del 1-09-2026: Taulukko 2.5 «Mitoittavat sivukitkakertoimet»,
/// p. 12, columna «Hyvä/tyydyttävä» por velocidad de cálculo
/// («mitoitusnopeus»). La otra columna, «Välttävä», da más fricción, de 0,22
/// a 30 km/h a 0,08 a 120 km/h, y la guía la usa solo en zonas urbanas
/// («taajama»): se toma la menor, del lado seguro. La guía usa la fórmula de
/// Steerline (apartado 5.2.2, p. 33), y de esta columna salen los radios
/// mínimos, «Vähimmäisarvo», de su Taulukko 5.1 (p. 34). No cubre sobre
/// 120 km/h ni bajo 30 km/h.
const FI_LO30: &[(f64, f64)] = &[
    (30.0, 0.17),
    (40.0, 0.15),
    (50.0, 0.13),
    (60.0, 0.11),
    (70.0, 0.10),
    (80.0, 0.09),
    (100.0, 0.07),
    (120.0, 0.06),
];

/// La de las calles de Polonia: Ministerstwo Infrastruktury, WR-D-24-2,
/// *Wytyczne projektowania ulic. Część 2: Kształtowanie geometryczne i
/// wyposażenie techniczne* (versión 01, de 27-07-2026), fórmula (6.2.1),
/// p. 21, la de Steerline con una fricción lateral de 0,925 · n · f. La f es
/// la de la WR-D-22-2 (versión 01, de 23-01-2023), fórmula (7.1.3), p. 40:
/// f = −0,124 · ln V + 0,8912, con V en km/h; y la parte n que se usa de
/// lado, 0,40 a 30 y 40 km/h, 0,35 a 50 km/h y 0,25, la de la clase GP, de 60
/// a 80 km/h. No es una tabla: cada fila es la fórmula, redondeada hacia
/// abajo a la milésima. En la clase G, a 60 y 70 km/h, n es 0,30, con más
/// fricción (0,106 y 0,101): se toma la menor, del lado seguro. Con más de un
/// 5 % de peralte a 80 km/h, el texto baja n a 0,20, pero los radios de su
/// Tab. 6.2.2 salen con 0,25 también al 6 %: se sigue la tabla. En las
/// carreteras fuera de las ciudades, la WR-D-22-2 hace depender n del
/// peralte, y esa fricción no cabe en una tabla por velocidad. No cubre sobre
/// 80 km/h ni bajo 30 km/h.
const PL_WRD24: &[(f64, f64)] = &[
    (30.0, 0.173),
    (40.0, 0.160),
    (50.0, 0.131),
    (60.0, 0.088),
    (70.0, 0.084),
    (80.0, 0.080),
];

/// La de Statens vegvesen (Noruega), *Premisser for geometrisk utforming av
/// veger*, guía N-V120:2022: Tabell 2.16.2—1 «Sidefriksjon for ulike
/// fartsgrenser og sikkerhetsfaktorer», fila del factor de seguridad 1,10, por
/// velocidad límite («fartsgrense»). La otra fila, la del factor 1,00, da más
/// fricción, de 0,249 a 40 km/h a 0,079 a 110 km/h. La guía usa el factor 1,0
/// en las carreteras de 60 y 80 km/h, y el 1,1 en las de 90 y 110 km/h
/// (Tabell 6.1.2—1): se toma la menor en todas las velocidades, del lado
/// seguro. La guía usa la fórmula de Steerline (3.1.2—1), y de esta fila salen
/// los radios mínimos de las carreteras de 90 a 110 km/h de la norma
/// N100:2026. No cubre sobre 110 km/h ni bajo 40 km/h.
const NO_V120: &[(f64, f64)] = &[
    (40.0, 0.226),
    (50.0, 0.204),
    (60.0, 0.178),
    (70.0, 0.165),
    (80.0, 0.143),
    (90.0, 0.119),
    (100.0, 0.098),
    (110.0, 0.072),
];

/// La del Ministerio de Transportes y Comunicaciones de Taiwán (交通部,
/// MOTC), 公路路線設計規範, orden 交綜（一）字第11586004125號, vigente desde el
/// 28-07-2026: tabla 3.2 «橫向摩擦係數», p. 3-2, columna de la vía principal
/// (主線), la misma de las rampas (匝環道). La otra columna, la de los carriles
/// de giro separados de los cruces canalizados (轉向彎道), da más fricción, de
/// 0,350 a 20 km/h a 0,173 a 60 km/h: se toma la menor, del lado seguro. La
/// norma usa la fórmula de Steerline (apartado 3.5.3, p. 3-7), y de esta
/// columna salen los radios mínimos de su tabla 3.4 (p. 3-5). No cubre sobre
/// 120 km/h ni bajo 20 km/h.
const TW_MOTC2026: &[(f64, f64)] = &[
    (20.0, 0.180),
    (25.0, 0.173),
    (30.0, 0.170),
    (40.0, 0.164),
    (50.0, 0.158),
    (60.0, 0.152),
    (70.0, 0.146),
    (80.0, 0.140),
    (90.0, 0.130),
    (100.0, 0.120),
    (110.0, 0.110),
    (120.0, 0.100),
];

/// La de Vejdirektoratet (Dinamarca), Vejregler, *Grundlag for udformning af
/// trafikarealer* (septiembre de 2023, corregido en diciembre de 2025): Figur
/// 7.1 «Friktionskoefficienter afhængigt af hastigheden», p. 83, columna
/// «Sidefriktionskoefficient µr», por velocidad de proyecto. Son los valores,
/// a la milésima, de la fórmula 7.2 (p. 82), µr = 0,28 · e^(−0,0096 · Vd). No
/// cubre sobre 130 km/h ni bajo 30 km/h.
const DK_VEJREGLER2023: &[(f64, f64)] = &[
    (30.0, 0.210),
    (40.0, 0.191),
    (50.0, 0.173),
    (55.0, 0.165),
    (60.0, 0.157),
    (70.0, 0.143),
    (80.0, 0.130),
    (90.0, 0.118),
    (95.0, 0.112),
    (100.0, 0.107),
    (110.0, 0.097),
    (120.0, 0.088),
    (130.0, 0.080),
];

/// La del Ministerio de Transportes e Infraestructura de Columbia Británica
/// (Canadá), *BC Supplement to TAC Geometric Design Guide* (abril de 2019),
/// apartado 330.01, p. 330-2. El suplemento no imprime f, que toma de la guía
/// nacional: imprime, por velocidad y peralte máximo, el factor
/// z = 1 / emáx − 1 / (e + f)máx (Table 330.B «Superelevation Calculation
/// Factors»), y de él sale f, a la centésima, la misma con el 6 y con el 8 %.
/// El suplemento usa la fórmula de Steerline, y de esta f salen los radios
/// mínimos de su Table 330.A (p. 330-1). No cubre sobre 130 km/h ni bajo
/// 40 km/h.
const CA_BC_MOTI2019: &[(f64, f64)] = &[
    (40.0, 0.17),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.10),
    (120.0, 0.09),
    (130.0, 0.08),
];

/// La del Ministerio de Carreteras y Transporte de Kenia, *Road Design
/// Manual*, volumen 1, parte 3 (RDM 1.3, 2025): Table 3.14 «Friction Factors»,
/// p. 44, fila «Side friction factors, Paved», por velocidad de proyecto. Es la
/// tabla a la que remite la fórmula del manual (Equation 5.1, p. 91), que es la
/// de Steerline. La Table 5.1 (p. 93), la de los radios mínimos, lleva 0,01 más
/// a 70 y a 100 km/h, y a 30 km/h el 0,21 que la otra da a 25: se toma la menor
/// (lado seguro). En las carreteras sin pavimentar, la Table 3.14 da menos, de
/// 0,16 a 25 km/h a 0,09 a 100 km/h. No cubre sobre 120 km/h ni bajo 25 km/h.
const KE_RDM2025: &[(f64, f64)] = &[
    (25.0, 0.21),
    (40.0, 0.19),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.14),
    (80.0, 0.13),
    (90.0, 0.12),
    (100.0, 0.10),
    (110.0, 0.10),
    (120.0, 0.09),
];

/// La del Ministerio de Obras Públicas y Comunicaciones del Paraguay, *Manual de
/// Carreteras del Paraguay*, revisión 2019, unidad 3, volumen 3.1: Tabla 3.1_18
/// «Radios mínimos absolutos en curvas horizontales», p. 89, columna f, por
/// velocidad de proyecto, que sale de las dos fórmulas de su Tabla 3.1_17. Hasta
/// 80 km/h es la de los caminos secundarios y terciarios, y desde ahí, la de las
/// carreteras primarias: a 80 km/h se toma la menor de las dos, 0,122 y no 0,132
/// (lado seguro). En las intersecciones canalizadas, la Tabla 3.1_51 (p. 191)
/// admite más, de 0,31 a 25 km/h a 0,16 a 65 km/h, solo en casos extremos. No
/// cubre sobre 120 km/h ni bajo 30 km/h.
const PY_MOPC2019: &[(f64, f64)] = &[
    (30.0, 0.215),
    (40.0, 0.198),
    (50.0, 0.182),
    (60.0, 0.165),
    (70.0, 0.149),
    (80.0, 0.122),
    (90.0, 0.114),
    (100.0, 0.105),
    (110.0, 0.096),
    (120.0, 0.087),
];

/// La de Bina Marga, la dirección de carreteras de Indonesia, *Pedoman Desain
/// Geometrik Jalan* (PDGJ), Pedoman No. 13/P/BM/2021: Tabel 5-18, p. 96, columna
/// «Kekesatan samping (f)», por velocidad de proyecto, la f con que calcula sus
/// radios mínimos. Bajo 80 km/h es la menor de las que da la guía: la curva de su
/// Gambar 5-17 va más arriba, y su texto dice 0,15 a 70 km/h. Entre 90 y 110 km/h
/// la curva pasa algo por debajo, con unos 0,115 a 100 km/h y 0,10 a 110, y rige la
/// tabla. No cubre sobre 120 km/h ni bajo 20 km/h.
const ID_PDGJ2021: &[(f64, f64)] = &[
    (20.0, 0.18),
    (30.0, 0.17),
    (40.0, 0.17),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.14),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.11),
    (120.0, 0.09),
];

/// La de las directrices («Hanchayot») de Israel, en una sola tabla. Hasta
/// 50 km/h, la de las calles urbanas, de los Ministerios de Construcción y
/// Vivienda y de Transporte (*Hanchayot le-tichnun rechovot be-arim: tnuat rechev
/// menoi*, 2.ª edición, octubre de 2020): tabla 4.4, p. 102, fila del factor de
/// fricción lateral. Desde 60 km/h, la de las carreteras interurbanas, de Netivei
/// Israel (*Hanchayot le-techen geometri shel drachim bein-ironiyot*, tomo 1,
/// capítulo 5, abril de 2018): tabla 5.1, p. 5-3, la misma fila. La urbana da
/// además 0,13 en la columna de 70 km/h, el de la interurbana. El tomo 3 de las
/// interurbanas, el de los enlaces (octubre de 2018), da estos mismos valores en
/// una sola fila, para los ramales, de 30 a 100 km/h: tabla 5.5, p. 5-15. No cubre
/// bajo 30 km/h ni sobre 120 km/h.
const IL_HANCHAYOT2020: &[(f64, f64)] = &[
    (30.0, 0.195),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.13),
    (80.0, 0.13),
    (90.0, 0.11),
    (100.0, 0.1),
    (110.0, 0.09),
    (120.0, 0.09),
];

/// La del «Red Book» de Sudáfrica, *Guidelines for Human Settlement Planning and
/// Design*, volumen 2, capítulo 7, del Department of Housing y el CSIR (2000,
/// reimpresión de 2005): Table 7.12 «Minimum radii for horizontal curves (m)»,
/// p. 14, columna «Side friction factor (f)», por velocidad de proyecto, para vías
/// urbanas. La guía usa la fórmula de Steerline, y de esta f salen los radios de la
/// misma tabla. La guía de 2019 que reemplazó esa edición no trae fricción lateral.
/// No da filas a 90 ni a 110 km/h, y no cubre sobre 120 km/h ni bajo 30 km/h.
const ZA_RED_BOOK2000: &[(f64, f64)] = &[
    (30.0, 0.19),
    (40.0, 0.18),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.15),
    (80.0, 0.14),
    (100.0, 0.13),
    (120.0, 0.11),
];

/// La de la *Ghana Road Design Guide 2023* (RDG 2023), del Ministry of Roads and
/// Highways: Table 7.2 «Side friction factor used for design», p. 7-17, por
/// velocidad de proyecto. Para menos de 40 km/h da un solo valor, 0,15, el que
/// la curva «Ghana» de su Figure 7.12 y su Table 7.1 (p. 7-16) ponen de 20 a
/// 40 km/h. Es la misma que la japonesa, valor por valor. La Table 7.1 calcula
/// sus radios mínimos absolutos con 0,13, 0,12 y 0,12 a 80, 100 y 120 km/h, más
/// que ella: rige la que la guía recomienda para el diseño, la menor de las dos.
/// No cubre sobre 120 km/h ni bajo 20 km/h.
const GH_RDG2023: &[(f64, f64)] = &[
    (20.0, 0.15),
    (30.0, 0.15),
    (40.0, 0.15),
    (50.0, 0.14),
    (60.0, 0.13),
    (80.0, 0.12),
    (100.0, 0.11),
    (120.0, 0.1),
];

/// La de la Secretaría de Obras Públicas, Transporte y Vivienda de Honduras
/// (SOPTRAVI), *Manual de Carreteras*, tomo 3, *Instrucciones de Diseño*
/// (diciembre de 1996): Tabla 3-I-6, capítulo I, p. 11, fila «Fricción Lateral»,
/// por velocidad directriz, la f con que calcula sus radios mínimos absolutos, la
/// misma con cualquier peralte. A 90 km/h imprime «13», por 0,13: es el valor con
/// que salen los radios de esa columna. No cubre bajo 30 km/h ni sobre 100 km/h.
const HN_SOPTRAVI1996: &[(f64, f64)] = &[
    (30.0, 0.18),
    (40.0, 0.17),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.13),
];

/// La del Comité de Desarrollo Urbano de Armenia, ՀՀՇՆ 32-01-2022 «Ավտոմոբիլային
/// ճանապարհներ», normas de construcción de carreteras, texto consolidado vigente
/// desde el 20-02-2025: punto 31, tabla 7, fila «Լայնական ուժի գործակից», por
/// velocidad de proyecto. Es la f de su fórmula (1), la de Steerline. Rige fuera de
/// los poblados: en las calles, las reglas ՀՀԿՆ 30-101-2025 (punto 65, tabla 9) dan
/// 0,01 menos de 40 a 60 km/h. No cubre sobre 150 km/h ni bajo 40 km/h.
const AM_HHSHN2022: &[(f64, f64)] = &[
    (40.0, 0.18),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.15),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (120.0, 0.09),
    (150.0, 0.08),
];

/// La de la Administração Nacional de Estradas (ANE) de Mozambique, *Manual de
/// Dimensionamento Geométrico* (2019): Tabela 4-3 «Factores de fricção», p. 45,
/// fila «Factores de atrito lateral», «Revestida», por velocidad. La fórmula de
/// los radios mínimos del manual (Equação 5.1, p. 52) remite a la sección de esa
/// tabla, pero la Tabela 5-1 (p. 53), la de esos radios, lleva su propia fila de
/// f: difieren a 70, 100 y 120 km/h, y se toma la menor (lado seguro). No cubre
/// bajo 30 km/h ni sobre 120 km/h.
const MZ_ANE2019: &[(f64, f64)] = &[
    (30.0, 0.21),
    (40.0, 0.19),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.14),
    (80.0, 0.13),
    (90.0, 0.12),
    (100.0, 0.1),
    (110.0, 0.1),
    (120.0, 0.09),
];

/// La de Caltrans, el departamento de transporte de California, *Highway Design
/// Manual* (HDM), 7.ª edición, capítulo 200 (septiembre de 2023): la tabla de la
/// Figure 202.2 «Maximum Comfortable Speed on Horizontal Curves», p. 200-18, «Side
/// Friction Factor “f”» por velocidad, de 20 a 80 millas por hora, que aquí van en
/// km/h, a la décima. Es la de AASHTO en millas por hora: desde 32 km/h, la
/// métrica (`AASHTO`) no se aparta de ella más de 0,007. No cubre bajo 32,2 km/h ni
/// sobre 128,7 km/h.
const US_CA_HDM2023: &[(f64, f64)] = &[
    (32.2, 0.27),
    (48.3, 0.2),
    (64.4, 0.16),
    (80.5, 0.14),
    (88.5, 0.13),
    (96.6, 0.12),
    (104.6, 0.11),
    (112.7, 0.1),
    (120.7, 0.09),
    (128.7, 0.08),
];

/// La del *Road Geometric Design Manual* (RGDM) del Ministry of Works de
/// Tanzania, edición de 2011: Table 6-4 «Side friction factors for different
/// design speeds», p. 6.9, columna «Limiting value of f», por velocidad de
/// proyecto. El manual la toma del de Uganda y calcula con la fórmula de
/// Steerline sus radios mínimos (Table 6-5, p. 6.10); los de los ramales de los
/// enlaces salen también de ella (p. 8.24). Llana de 30 a 40 km/h y de 70 a
/// 80 km/h. De 30 a 120 km/h es igual, valor por valor, a la de la PDGJ
/// indonesia y a la del DG-2018 peruano. No cubre bajo 30 km/h ni sobre
/// 120 km/h.
const TZ_RGDM2011: &[(f64, f64)] = &[
    (30.0, 0.17),
    (40.0, 0.17),
    (50.0, 0.16),
    (60.0, 0.15),
    (70.0, 0.14),
    (80.0, 0.14),
    (90.0, 0.13),
    (100.0, 0.12),
    (110.0, 0.11),
    (120.0, 0.09),
];

/// La de la Road Development Agency (RDA) de Zambia, *Low Volume Roads Manual*,
/// volumen 2, *Geometric Design and Road Safety* (noviembre de 2019): Table A1-2
/// «Friction factors», p. A 6-18, fila «Side friction», «Paved», por velocidad
/// de proyecto. Es la tabla general del manual, la de los caminos rurales
/// pavimentados, entera. La de los radios mínimos rurales (Table A2-1, p. A 6-23)
/// da 0,01 más a 70 y a 100 km/h, y la de las calles (Table 7-9, p. B 7-9), de 30
/// a 80 km/h, 0,02 menos a 30 km/h, 0,01 menos a 40 y 0,01 más a 70 y a 80. No
/// cubre bajo 30 km/h ni sobre 120 km/h.
const ZM_RDA2019: &[(f64, f64)] = &[
    (30.0, 0.21),
    (40.0, 0.19),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.14),
    (80.0, 0.13),
    (90.0, 0.12),
    (100.0, 0.1),
    (110.0, 0.1),
    (120.0, 0.095),
];

/// La del *Low Volume Roads Manual* de Malaui, volumen 2 (Ministry of Transport
/// and Public Works y Roads Authority, julio de 2020): Table A1-2 «Friction
/// factors», p. A 6-17, fila «Side friction», «Paved», por velocidad de proyecto.
/// Las dos tablas de radios mínimos del manual llevan su propia f, que no se
/// mezcla con esta: la de las calles urbanas (Table 7-9, p. B 7-9), 0,19 y 0,18 a
/// 30 y 40 km/h y 0,15 y 0,14 a 70 y 80; la de los caminos rurales (Table A2-1,
/// p. A 6-22), 0,15 a 70 km/h y 0,11 a 100. No cubre bajo 30 km/h ni sobre
/// 120 km/h.
const MW_LVRM2020: &[(f64, f64)] = &[
    (30.0, 0.21),
    (40.0, 0.19),
    (50.0, 0.17),
    (60.0, 0.16),
    (70.0, 0.14),
    (80.0, 0.13),
    (90.0, 0.12),
    (100.0, 0.1),
    (110.0, 0.1),
    (120.0, 0.095),
];

/// La de la Ethiopian Roads Authority (ERA), *Geometric Design Manual – 2013*:
/// Table 8-1 «Minimum Radii for Horizontal Curves for Paved Roads», p. 8-11, fila
/// «Side Friction Factor (f)», por velocidad de proyecto; es la misma con los
/// cuatro peraltes de la tabla. El apéndice B lleva otra, la Table B-1 (p. B-2), y
/// dice que sus valores son los que usa el manual: da 0,005 menos a 25, 30, 40 y
/// 60 km/h, y de 0,005 a 0,015 más a 70, 85, 100 y 120. Se toma la menor de las
/// dos (lado seguro). No cubre bajo 20 km/h ni sobre 120 km/h.
const ET_ERA2013: &[(f64, f64)] = &[
    (20.0, 0.23),
    (25.0, 0.215),
    (30.0, 0.205),
    (40.0, 0.185),
    (50.0, 0.17),
    (60.0, 0.155),
    (70.0, 0.14),
    (80.0, 0.13),
    (85.0, 0.12),
    (100.0, 0.11),
    (120.0, 0.1),
];

/// La del Ministry of Roads and Bridges (MRB) de Sudán del Sur, *South Sudan Low
/// Volume Roads Design Manual*, volumen 1 (junio de 2013): Table 6.13 «Recommended
/// minimum horizontal radii of curvature: unpaved roads (m)», p. 73, fila «Side
/// Friction Factor», por velocidad de proyecto. Es la de los caminos sin
/// pavimentar, la única que el manual da por velocidad: en los pavimentados da solo
/// un intervalo en cada extremo, de 0,18 a 0,30 a 20 km/h y de 0,14 a 0,18 a 80
/// km/h (p. 72). No cubre bajo 20 km/h ni sobre 80 km/h.
const SS_MRB2013: &[(f64, f64)] = &[
    (20.0, 0.19),
    (25.0, 0.17),
    (30.0, 0.165),
    (40.0, 0.15),
    (50.0, 0.14),
    (60.0, 0.12),
    (70.0, 0.11),
    (80.0, 0.1),
];

impl Standard {
    /// Las normas, en el orden en que se ofrecen.
    pub const ALL: [Standard; 37] = [
        Standard::Mop,
        Standard::Aashto,
        Standard::Es31Ic,
        Standard::FrSetra2006,
        Standard::ItExtraurban,
        Standard::ItUrban,
        Standard::JpKozorei,
        Standard::KrGujo,
        Standard::CnCjj37,
        Standard::MxNom004,
        Standard::MxSct2018,
        Standard::PeDg2018,
        Standard::BrDner1999,
        Standard::AuMrwa2026,
        Standard::AuAustroads2026,
        Standard::SeVgu2024,
        Standard::FiLo30,
        Standard::PlWrd24,
        Standard::NoV120,
        Standard::TwMotc2026,
        Standard::DkVejregler2023,
        Standard::CaBcMoti2019,
        Standard::KeRdm2025,
        Standard::PyMopc2019,
        Standard::IdPdgj2021,
        Standard::IlHanchayot2020,
        Standard::ZaRedBook2000,
        Standard::GhRdg2023,
        Standard::HnSoptravi1996,
        Standard::AmHhshn2022,
        Standard::MzAne2019,
        Standard::UsCaHdm2023,
        Standard::TzRgdm2011,
        Standard::ZmRda2019,
        Standard::MwLvrm2020,
        Standard::EtEra2013,
        Standard::SsMrb2013,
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
            Standard::CnCjj37 => CN_CJJ37,
            Standard::MxNom004 => MX_NOM004,
            Standard::MxSct2018 => MX_SCT2018,
            Standard::PeDg2018 => PE_DG2018,
            Standard::BrDner1999 => BR_DNER1999,
            Standard::AuMrwa2026 => AU_MRWA2026,
            Standard::AuAustroads2026 => AU_AUSTROADS2026,
            Standard::SeVgu2024 => SE_VGU2024,
            Standard::FiLo30 => FI_LO30,
            Standard::PlWrd24 => PL_WRD24,
            Standard::NoV120 => NO_V120,
            Standard::TwMotc2026 => TW_MOTC2026,
            Standard::DkVejregler2023 => DK_VEJREGLER2023,
            Standard::CaBcMoti2019 => CA_BC_MOTI2019,
            Standard::KeRdm2025 => KE_RDM2025,
            Standard::PyMopc2019 => PY_MOPC2019,
            Standard::IdPdgj2021 => ID_PDGJ2021,
            Standard::IlHanchayot2020 => IL_HANCHAYOT2020,
            Standard::ZaRedBook2000 => ZA_RED_BOOK2000,
            Standard::GhRdg2023 => GH_RDG2023,
            Standard::HnSoptravi1996 => HN_SOPTRAVI1996,
            Standard::AmHhshn2022 => AM_HHSHN2022,
            Standard::MzAne2019 => MZ_ANE2019,
            Standard::UsCaHdm2023 => US_CA_HDM2023,
            Standard::TzRgdm2011 => TZ_RGDM2011,
            Standard::ZmRda2019 => ZM_RDA2019,
            Standard::MwLvrm2020 => MW_LVRM2020,
            Standard::EtEra2013 => ET_ERA2013,
            Standard::SsMrb2013 => SS_MRB2013,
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
            Standard::CnCjj37 => "cjj-37-2012",
            Standard::MxNom004 => "nom-004-sedatu-2023",
            Standard::MxSct2018 => "sct-2018",
            Standard::PeDg2018 => "dg-2018",
            Standard::BrDner1999 => "dner-1999",
            Standard::AuMrwa2026 => "mrwa-2026",
            Standard::AuAustroads2026 => "austroads-2026",
            Standard::SeVgu2024 => "vgu-2024",
            Standard::FiLo30 => "lo-30-2013",
            Standard::PlWrd24 => "wr-d-24-2",
            Standard::NoV120 => "v120-2022",
            Standard::TwMotc2026 => "motc-2026",
            Standard::DkVejregler2023 => "vejregler-2023",
            Standard::CaBcMoti2019 => "bc-moti-2019",
            Standard::KeRdm2025 => "rdm-1.3-2025",
            Standard::PyMopc2019 => "mopc-2019",
            Standard::IdPdgj2021 => "pdgj-2021",
            Standard::IlHanchayot2020 => "hanchayot-2020",
            Standard::ZaRedBook2000 => "red-book-2000",
            Standard::GhRdg2023 => "rdg-2023",
            Standard::HnSoptravi1996 => "soptravi-1996",
            Standard::AmHhshn2022 => "hhshn-32-01-2022",
            Standard::MzAne2019 => "ane-2019",
            Standard::UsCaHdm2023 => "hdm-2023",
            Standard::TzRgdm2011 => "rgdm-2011",
            Standard::ZmRda2019 => "rda-2019",
            Standard::MwLvrm2020 => "lvrm-2020",
            Standard::EtEra2013 => "era-2013",
            Standard::SsMrb2013 => "mrb-2013",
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
