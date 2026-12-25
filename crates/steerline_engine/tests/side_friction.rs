//! Las tablas de fricción lateral de cada norma, y que los ajustes de una
//! simulación y de un perfil usen la de su norma.

use serde::{Deserialize, Serialize};
use steerline_engine::free::FreeSteer;
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::speed::{curve_speed, SpeedSettings, NO_CURVE};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

/// El radio mínimo de la velocidad `v`, en km/h, con el peralte `e` y la
/// fricción `f`: R = v² / (127 · (e + f)), en m.
fn min_radius(v: f64, e: f64, f: f64) -> f64 {
    v * v / (127.0 * (e + f))
}

/// `rounded`, en m, es un múltiplo de 5 m y uno de los dos entre los que cae
/// `r`. Así redondean sus radios mínimos el DG-2018 y el DNER, que no dicen
/// su regla: unas veces al múltiplo más cercano y otras al otro.
fn rounded_to_5_m(r: f64, rounded: u32) -> bool {
    rounded.is_multiple_of(5) && (f64::from(rounded) - r).abs() < 5.0
}

#[test]
fn mop_keeps_its_table() {
    let rows = [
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
    assert_eq!(Standard::Mop.table(), &rows);
    // Entre dos filas, en línea recta, como antes de que hubiera normas.
    let (f, over) = table_friction(Standard::Mop, 75.0);
    assert!(close(f, (0.149 + 0.122) / 2.0) && !over, "{f}");
}

/// AASHTO 2018, Tabla 3-7, columna métrica «Maximum f».
#[test]
fn aashto_is_its_2018_table_3_7() {
    let rows = [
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
    assert_eq!(Standard::Aashto.table(), &rows);
    assert!(close(table_friction(Standard::Aashto, 65.0).0, 0.16));
}

/// Norma 3.1-IC (BOE 4-3-2016), Tabla 4.3.
#[test]
fn norma_3_1_ic_is_its_table_4_3() {
    let rows = [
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
    assert_eq!(Standard::Es31Ic.table(), &rows);
    assert!(close(table_friction(Standard::Es31Ic, 45.0).0, 0.173));
}

/// Francia no publica una tabla de fricción lateral: la de Steerline sale de
/// los radios mínimos del umbral *confort* del Sétra 2006 (p. 16), por
/// velocidad y peralte, con f = v² / (127 · R) − e. Por velocidad, la menor f
/// de las cinco filas de peralte, redondeada hacia abajo a la milésima.
#[test]
fn setra_2006_is_derived_from_its_comfort_radii() {
    let speeds = [50.0, 70.0, 90.0, 110.0, 130.0];
    let radii: [(f64, [f64; 5]); 5] = [
        (-0.025, [112.0, 286.0, 580.0, 1024.0, 1662.0]),
        (0.0, [98.0, 242.0, 473.0, 808.0, 1267.0]),
        (0.025, [87.0, 209.0, 399.0, 666.0, 1023.0]),
        (0.05, [78.0, 184.0, 345.0, 567.0, 858.0]),
        (0.07, [73.0, 168.0, 311.0, 507.0, 760.0]),
    ];
    let table = Standard::FrSetra2006.table();
    assert_eq!(table.len(), speeds.len());
    for (i, &v) in speeds.iter().enumerate() {
        let least = radii
            .iter()
            .map(|(e, r)| v * v / (127.0 * r[i]) - e)
            .fold(f64::INFINITY, f64::min);
        assert_eq!(table[i], (v, (least * 1000.0).floor() / 1000.0), "{v} km/h");
    }
    assert_eq!(
        table,
        &[
            (50.0, 0.199),
            (70.0, 0.159),
            (90.0, 0.134),
            (110.0, 0.117),
            (130.0, 0.105)
        ]
    );
}

/// DM 5 novembre 2001 (Italia; GU n. 3 del 4-1-2002, s. o. n. 5, pág. 72),
/// apartado 5.2.4: las dos filas de ft max, cada una su norma.
#[test]
fn dm_2001_is_its_two_rows_of_ft_max() {
    let extraurban = [
        (40.0, 0.21),
        (60.0, 0.17),
        (80.0, 0.13),
        (100.0, 0.11),
        (120.0, 0.10),
        (140.0, 0.09),
    ];
    let urban = [(25.0, 0.22), (40.0, 0.21), (60.0, 0.20), (80.0, 0.16)];
    assert_eq!(Standard::ItExtraurban.table(), &extraurban);
    assert_eq!(Standard::ItUrban.table(), &urban);
    // Entre dos velocidades, en línea recta, como pide el decreto: a
    // 50 km/h, la urbana da el 0,205 de la vía D de su tabla de radios.
    assert!(close(table_friction(Standard::ItExtraurban, 50.0).0, 0.19));
    assert!(close(table_friction(Standard::ItUrban, 50.0).0, 0.205));
}

/// Japón: la tabla del MLIT, «道路構造令について（３）～道路構造の各規定～»,
/// sección «４ 線形», «４－１－１ 曲線半径», p. 77, «表 最小曲線半径の算定値»,
/// columna «設計上の横すべり摩擦係数 f», que reproduce la del comentario de
/// la Japan Road Association (marzo de 2021). Llana de 20 a 40 km/h.
#[test]
fn kozorei_is_the_mlit_table() {
    let rows = [
        (20.0, 0.15),
        (30.0, 0.15),
        (40.0, 0.15),
        (50.0, 0.14),
        (60.0, 0.13),
        (80.0, 0.12),
        (100.0, 0.11),
        (120.0, 0.10),
    ];
    assert_eq!(Standard::JpKozorei.table(), &rows);
    assert!(close(table_friction(Standard::JpKozorei, 35.0).0, 0.15));
    assert!(close(table_friction(Standard::JpKozorei, 70.0).0, 0.125));
}

/// Corea: el 해설 de MOLIT (diciembre de 2021), tabla 5-1, p. 225. Llana de
/// 20 a 50 km/h, de 90 a 100 km/h y de 110 a 120 km/h.
#[test]
fn gujo_is_its_commentary_table_5_1() {
    let rows = [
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
    assert_eq!(Standard::KrGujo.table(), &rows);
    assert!(close(table_friction(Standard::KrGujo, 55.0).0, 0.15));
    assert!(close(table_friction(Standard::KrGujo, 95.0).0, 0.11));
    // Hasta su última fila, la tabla cubre la velocidad.
    assert_eq!(table_friction(Standard::KrGujo, 115.0), (0.10, false));
}

/// China: la CJJ 37-2012, explicación de la cláusula 6.2.2, tabla 9, p. 70,
/// el valor límite del radio mínimo con peralte. Llana de 20 a 50 km/h y de
/// 80 a 100 km/h.
#[test]
fn cjj_37_is_the_limit_row_of_its_table_9() {
    let rows = [
        (20.0, 0.16),
        (30.0, 0.16),
        (40.0, 0.16),
        (50.0, 0.16),
        (60.0, 0.15),
        (80.0, 0.14),
        (100.0, 0.14),
    ];
    assert_eq!(Standard::CnCjj37.table(), &rows);
    assert!(close(table_friction(Standard::CnCjj37, 55.0).0, 0.155));
    assert!(close(table_friction(Standard::CnCjj37, 70.0).0, 0.145));
    assert!(close(table_friction(Standard::CnCjj37, 90.0).0, 0.14));
}

/// México: la NOM-004-SEDATU-2023, apartado 7.5.2, tabla 29.
#[test]
fn nom_004_is_its_table_29() {
    let rows = [
        (30.0, 0.280),
        (40.0, 0.230),
        (50.0, 0.190),
        (60.0, 0.165),
        (70.0, 0.150),
        (80.0, 0.140),
    ];
    assert_eq!(Standard::MxNom004.table(), &rows);
    assert!(close(table_friction(Standard::MxNom004, 35.0).0, 0.255));
    assert!(close(table_friction(Standard::MxNom004, 65.0).0, 0.1575));
}

/// México: el Manual de Proyecto Geométrico de Carreteras de la SCT (2018),
/// Tabla VII.11, p. 299, la de las curvas en intersecciones. Sus valores no
/// son los de AASHTO, que su Tabla III.3 de camino abierto repite.
#[test]
fn sct_2018_is_its_table_vii_11() {
    let rows = [
        (25.0, 0.32),
        (30.0, 0.27),
        (40.0, 0.23),
        (50.0, 0.20),
        (60.0, 0.17),
        (70.0, 0.15),
    ];
    assert_eq!(Standard::MxSct2018.table(), &rows);
    assert!(close(table_friction(Standard::MxSct2018, 45.0).0, 0.215));
    assert!(close(table_friction(Standard::MxSct2018, 27.5).0, 0.295));
    assert!(table_friction(Standard::MxSct2018, 30.0).0 < table_friction(Standard::Aashto, 30.0).0);
    assert!(table_friction(Standard::MxSct2018, 50.0).0 > table_friction(Standard::Aashto, 50.0).0);
}

/// Perú: el DG-2018, Tabla 302.02, p. 129, columna «ƒ máx.», la misma con
/// cada peralte máximo. Llana de 30 a 40 km/h y de 70 a 80 km/h. De 30 a
/// 70 km/h es más baja que la de AASHTO; desde 80 km/h, igual.
#[test]
fn dg_2018_is_its_table_302_02() {
    let rows = [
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
    assert_eq!(Standard::PeDg2018.table(), &rows);
    assert!(close(table_friction(Standard::PeDg2018, 35.0).0, 0.17));
    assert!(close(table_friction(Standard::PeDg2018, 55.0).0, 0.155));
    assert!(close(table_friction(Standard::PeDg2018, 75.0).0, 0.14));
    assert!(close(table_friction(Standard::PeDg2018, 115.0).0, 0.10));
    for v in [30.0, 40.0, 50.0, 60.0, 70.0] {
        let (peru, aashto) = (
            table_friction(Standard::PeDg2018, v).0,
            table_friction(Standard::Aashto, v).0,
        );
        assert!(peru < aashto, "{v} km/h: {peru} / {aashto}");
    }
    for v in [80.0, 90.0, 100.0, 110.0, 120.0, 130.0] {
        let (peru, aashto) = (
            table_friction(Standard::PeDg2018, v).0,
            table_friction(Standard::Aashto, v).0,
        );
        assert!(close(peru, aashto), "{v} km/h: {peru} / {aashto}");
    }
}

/// Perú: la Tabla 302.02 del DG-2018 (p. 129) imprime también, por velocidad
/// y peralte máximo, el radio calculado con R = V² / (127 · (e + f)), con un
/// decimal, y el redondeado, en múltiplos de 5 m. Con la f de Steerline, R da
/// al decimal cada radio calculado menos dos, que no salen con la f de su
/// fila, aunque las otras tres filas de su velocidad sí: a 80 km/h con 6 %,
/// 252,9 por 251,97, y a 90 km/h con 6 %, 335,9 por 335,68. El manual no dice
/// cómo redondea, ni va siempre al múltiplo más cercano (82,0 da 85): cada
/// radio redondeado es uno de los dos múltiplos de 5 m entre los que cae R.
#[test]
fn dg_2018_friction_gives_the_radii_of_its_table_302_02() {
    let speeds = [
        30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0,
    ];
    // Por peralte máximo, el radio calculado y el redondeado de cada
    // velocidad, en m. A 100 km/h con 4 %, la tabla imprime «492.10», con un
    // segundo decimal que R no da (492,13): va al decimal de su columna.
    let radii = [
        (
            0.04,
            [
                (33.7, 35),
                (60.0, 60),
                (98.4, 100),
                (149.2, 150),
                (214.3, 215),
                (280.0, 280),
                (375.2, 375),
                (492.1, 495),
                (635.2, 635),
                (872.2, 875),
                (1108.9, 1110),
            ],
        ),
        (
            0.06,
            [
                (30.8, 30),
                (54.8, 55),
                (89.5, 90),
                (135.0, 135),
                (192.9, 195),
                (252.9, 255),
                (335.9, 335),
                (437.4, 440),
                (560.4, 560),
                (755.9, 755),
                (950.5, 950),
            ],
        ),
        (
            0.08,
            [
                (28.3, 30),
                (50.4, 50),
                (82.0, 85),
                (123.2, 125),
                (175.4, 175),
                (229.1, 230),
                (303.7, 305),
                (393.7, 395),
                (501.5, 500),
                (667.0, 670),
                (831.7, 835),
            ],
        ),
        (
            0.12,
            [
                (24.4, 25),
                (43.4, 45),
                (70.3, 70),
                (105.0, 105),
                (148.4, 150),
                (193.8, 195),
                (255.1, 255),
                (328.1, 330),
                (414.2, 415),
                (539.9, 540),
                (665.4, 665),
            ],
        ),
    ];
    // Los dos radios calculados que R no da: (peralte, km/h).
    let misprinted = [(0.06, 80.0), (0.06, 90.0)];
    for (e, row) in radii {
        for (&v, &(calculated, rounded)) in speeds.iter().zip(row.iter()) {
            let r = min_radius(v, e, table_friction(Standard::PeDg2018, v).0);
            let named = misprinted.iter().any(|&(p, s)| close(p, e) && close(s, v));
            assert_eq!(
                close((r * 10.0).round() / 10.0, calculated),
                !named,
                "{v} km/h, e {e}: {r} / {calculated}"
            );
            assert!(
                rounded_to_5_m(r, rounded),
                "{v} km/h, e {e}: {r} / {rounded}"
            );
        }
    }
}

/// Brasil: el DNER 1999, Quadro 5.4.3.1, p. 71. Llana de 60 a 70 km/h y de
/// 80 a 90 km/h. Frente a la de AASHTO, más baja de 30 a 60 km/h, igual a 70
/// y 80 km/h y más alta de 90 a 120 km/h.
#[test]
fn dner_1999_is_its_quadro_5_4_3_1() {
    let rows = [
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
    assert_eq!(Standard::BrDner1999.table(), &rows);
    assert!(close(table_friction(Standard::BrDner1999, 35.0).0, 0.19));
    assert!(close(table_friction(Standard::BrDner1999, 65.0).0, 0.15));
    assert!(close(table_friction(Standard::BrDner1999, 85.0).0, 0.14));
    assert!(close(table_friction(Standard::BrDner1999, 115.0).0, 0.115));
    let both = |v| {
        (
            table_friction(Standard::BrDner1999, v).0,
            table_friction(Standard::Aashto, v).0,
        )
    };
    for v in [30.0, 40.0, 50.0, 60.0] {
        let (brazil, aashto) = both(v);
        assert!(brazil < aashto, "{v} km/h: {brazil} / {aashto}");
    }
    for v in [70.0, 80.0] {
        let (brazil, aashto) = both(v);
        assert!(close(brazil, aashto), "{v} km/h: {brazil} / {aashto}");
    }
    for v in [90.0, 100.0, 110.0, 120.0] {
        let (brazil, aashto) = both(v);
        assert!(brazil > aashto, "{v} km/h: {brazil} / {aashto}");
    }
}

/// Brasil: el Quadro 5.4.3.2 del DNER 1999 (p. 71) imprime, por velocidad y
/// peralte máximo, el radio mínimo de R = V² / (127 · (e + f)), solo
/// redondeado, en múltiplos de 5 m. El manual no dice cómo redondea, ni va
/// siempre al múltiplo más cercano (41,99 m da 45 y 492,98 m da 490): con la
/// f de Steerline, cada radio impreso es uno de los dos múltiplos de 5 m entre
/// los que cae R. Desde 50 km/h, eso fija la f a la centésima; a 30 y
/// 40 km/h, con radios de 20 a 60 m, no.
#[test]
fn dner_1999_friction_gives_the_radii_of_its_quadro_5_4_3_2() {
    let speeds = [
        30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0,
    ];
    // Por peralte máximo, el radio redondeado de cada velocidad, en m.
    let radii = [
        (0.04, [30, 60, 100, 150, 205, 280, 355, 465, 595, 755]),
        (0.06, [25, 55, 90, 135, 185, 250, 320, 415, 530, 665]),
        (0.08, [25, 50, 80, 125, 170, 230, 290, 375, 475, 595]),
        (0.10, [25, 45, 75, 115, 155, 210, 265, 345, 435, 540]),
        (0.12, [20, 45, 70, 105, 145, 195, 245, 315, 400, 490]),
    ];
    let fits = |v: f64, f: f64, i: usize| {
        radii
            .iter()
            .all(|&(e, row)| rounded_to_5_m(min_radius(v, e, f), row[i]))
    };
    for (i, &v) in speeds.iter().enumerate() {
        let f = table_friction(Standard::BrDner1999, v).0;
        assert!(fits(v, f, i), "{v} km/h, f {f}");
        // Desde 50 km/h, una centésima más o menos ya no cabe.
        if v >= 50.0 {
            for other in [f - 0.01, f + 0.01] {
                assert!(!fits(v, other, i), "{v} km/h, f {other}");
            }
        }
    }
}

/// Australia Occidental: el suplemento de Main Roads Western Australia a la
/// Part 3 de la Guide to Road Design de Austroads (junio de 2026), Table 7.5,
/// p. 30, columna «Des max», una sola para coches y camiones. Llana de 30 a
/// 60 km/h y de 100 a 110 km/h. No coincide con ninguna de las otras tablas:
/// cada una da otra f en alguna de sus velocidades.
#[test]
fn mrwa_2026_is_its_table_7_5() {
    let rows = [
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
    assert_eq!(Standard::AuMrwa2026.table(), &rows);
    assert!(close(table_friction(Standard::AuMrwa2026, 45.0).0, 0.24));
    assert!(close(table_friction(Standard::AuMrwa2026, 65.0).0, 0.215));
    assert!(close(table_friction(Standard::AuMrwa2026, 85.0).0, 0.145));
    assert!(close(table_friction(Standard::AuMrwa2026, 105.0).0, 0.12));
    for other in Standard::ALL {
        if other != Standard::AuMrwa2026 {
            assert!(
                rows.iter()
                    .any(|&(v, f)| !close(table_friction(other, v).0, f)),
                "{other:?}"
            );
        }
    }
}

/// Australia Occidental: las *Horizontal Curve Tables for General Road
/// Design* de Main Roads (versión 5, D24#871795, junio de 2024) calculan con
/// la columna deseable de la Table 7.5 (§3.4, p. 5) e imprimen, por radio y
/// velocidad de proyecto, el peralte: hasta 6 %, e = V² · 0,06 / (127 · R ·
/// (0,06 + f)); sobre 6 %, e = V² / (127 · R) − f. No dicen cómo lo
/// redondean; sus filas lo suben al 0,5 % siguiente. Donde el peralte no pasa
/// del bombeo de 3 %, imprimen el bombeo, o −3 % si admiten el peralte
/// adverso: aquí van solo peraltes impresos sobre el bombeo. De 30 a
/// 110 km/h cabe cada uno con la f de Steerline. Sobre la tabla, a 120 y
/// 130 km/h, las tablas de curvas siguen con 0,11, que la Table 7.5 no trae:
/// ahí cabe cada uno con 0,11, y no con la última fila, el 0,12 que Steerline
/// aplica sobre 110 km/h. Desde 40 km/h, una centésima más o menos ya no cabe
/// en alguno.
#[test]
fn mrwa_2026_friction_gives_the_superelevations_of_its_curve_tables() {
    // (radio en m, velocidad en km/h, peralte impreso en %).
    let printed = [
        (45.0, 30.0, 3.5),
        (45.0, 40.0, 6.0),
        (65.0, 40.0, 4.0),
        (65.0, 50.0, 6.5),
        (70.0, 40.0, 4.0),
        (70.0, 50.0, 6.0),
        (100.0, 50.0, 4.0),
        (100.0, 60.0, 6.0),
        (130.0, 50.0, 3.5),
        (130.0, 60.0, 4.5),
        (260.0, 70.0, 4.0),
        (260.0, 80.0, 5.5),
        (270.0, 70.0, 3.5),
        (270.0, 80.0, 5.5),
        (350.0, 80.0, 4.0),
        (350.0, 90.0, 6.0),
        (460.0, 90.0, 4.5),
        (460.0, 100.0, 6.0),
        (560.0, 90.0, 4.0),
        (560.0, 100.0, 5.0),
        (560.0, 110.0, 6.0),
        (700.0, 100.0, 4.0),
        (700.0, 110.0, 5.0),
        (700.0, 120.0, 6.0),
        (820.0, 100.0, 3.5),
        (820.0, 110.0, 4.0),
        (820.0, 120.0, 5.0),
        (820.0, 130.0, 6.0),
    ];
    // El peralte de las tablas, en %, con su máximo general de 6 %.
    let superelevation = |r: f64, v: f64, f: f64| {
        let spread = v * v * 0.06 / (127.0 * r * (0.06 + f));
        let e = if spread <= 0.06 {
            spread
        } else {
            v * v / (127.0 * r) - f
        };
        100.0 * e
    };
    // Cada peralte impreso a `v` es el 0,5 % siguiente al que da `f`.
    let fits = |v: f64, f: f64| {
        printed
            .iter()
            .filter(|cell| close(cell.1, v))
            .all(|&(r, _, e)| {
                let calculated = superelevation(r, v, f);
                e - 0.5 < calculated && calculated <= e + 1e-9
            })
    };
    for v in [
        30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0,
    ] {
        let (row, over) = table_friction(Standard::AuMrwa2026, v);
        let f = if over { 0.11 } else { row };
        assert!(fits(v, f), "{v} km/h, f {f}");
        if v >= 40.0 {
            for other in [f - 0.01, f + 0.01] {
                assert!(!fits(v, other), "{v} km/h, f {other}");
            }
        }
        if over {
            assert!(!fits(v, row), "{v} km/h, f {row}");
        }
    }
}

/// Australia: la Part 3 de la Guide to Road Design de Austroads (edición 4.0,
/// junio de 2026), Table 7.5, p. 199, columna «Des max» de los coches. Llana
/// de 40 a 50 km/h, de 100 a 110 km/h y de 120 a 130 km/h. La columna
/// deseable de Main Roads Western Australia es la misma de 60 a 110 km/h, y a
/// 40 y 50 km/h da 0,24 donde esta da 0,30. No coincide con ninguna de las
/// otras tablas: a 40 km/h, su 0,30 es la f más alta de todas.
#[test]
fn austroads_2026_is_its_table_7_5() {
    let rows = [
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
    assert_eq!(Standard::AuAustroads2026.table(), &rows);
    // Entre dos filas, la recta que las une.
    for (v, f) in [
        (45.0, 0.30),
        (55.0, 0.27),
        (85.0, 0.145),
        (105.0, 0.12),
        (115.0, 0.115),
        (125.0, 0.11),
    ] {
        let at = table_friction(Standard::AuAustroads2026, v).0;
        assert!(close(at, f), "{v} km/h: {at}");
    }
    let both = |v| {
        (
            table_friction(Standard::AuAustroads2026, v).0,
            table_friction(Standard::AuMrwa2026, v).0,
        )
    };
    for v in [40.0, 50.0] {
        let (austroads, mrwa) = both(v);
        assert!(close(austroads, 0.30) && close(mrwa, 0.24), "{v} km/h");
    }
    for v in [60.0, 70.0, 80.0, 90.0, 100.0, 110.0] {
        let (austroads, mrwa) = both(v);
        assert!(close(austroads, mrwa), "{v} km/h: {austroads} / {mrwa}");
    }
    for other in Standard::ALL {
        if other != Standard::AuAustroads2026 {
            assert!(table_friction(other, 40.0).0 < 0.30, "{other:?}");
        }
    }
}

/// Australia: la Table 7.6 de la Part 3 de Austroads (p. 200) da, por
/// velocidad de proyecto y peralte máximo, el radio mínimo de su ecuación 5
/// (apartado 7.4.1, p. 189), R = V² / (127 · (e + f)), redondeado al metro:
/// con la f deseable de los coches, los «Des min», y con la absoluta, los
/// «Abs min». Con la f de Steerline salen sus 28 «Des min», con un peralte
/// máximo de 5 % en las vías urbanas y de 6, 7 y 10 % en las rurales. Esos
/// radios fijan cada f a la centésima: con una centésima más o menos, alguno
/// de su velocidad ya no sale.
#[test]
fn austroads_2026_friction_gives_the_des_min_radii_of_its_table_7_6() {
    // (velocidad de proyecto en km/h, peralte máximo, «Des min» en m).
    let printed = [
        (40.0, 0.05, 36.0),
        (40.0, 0.06, 35.0),
        (40.0, 0.07, 34.0),
        (40.0, 0.10, 31.0),
        (50.0, 0.05, 56.0),
        (50.0, 0.06, 55.0),
        (50.0, 0.07, 53.0),
        (50.0, 0.10, 49.0),
        (60.0, 0.05, 98.0),
        (60.0, 0.06, 94.0),
        (60.0, 0.07, 91.0),
        (60.0, 0.10, 83.0),
        (70.0, 0.05, 161.0),
        (70.0, 0.06, 154.0),
        (70.0, 0.07, 148.0),
        (70.0, 0.10, 133.0),
        (80.0, 0.05, 240.0),
        (80.0, 0.06, 229.0),
        (80.0, 0.07, 219.0),
        (80.0, 0.10, 194.0),
        (90.0, 0.05, 354.0),
        (90.0, 0.06, 336.0),
        (90.0, 0.07, 319.0),
        (100.0, 0.06, 437.0),
        (100.0, 0.07, 414.0),
        (110.0, 0.06, 529.0),
        (120.0, 0.06, 667.0),
        (130.0, 0.06, 783.0),
    ];
    // Los «Des min» de la velocidad `v` salen con `f`, redondeados al metro.
    let fits = |v: f64, f: f64| {
        printed
            .iter()
            .filter(|cell| close(cell.0, v))
            .all(|&(_, e, r)| close(min_radius(v, e, f).round(), r))
    };
    for v in [
        40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0, 120.0, 130.0,
    ] {
        let f = table_friction(Standard::AuAustroads2026, v).0;
        assert!(fits(v, f), "{v} km/h, f {f}");
        for other in [f - 0.01, f + 0.01] {
            assert!(!fits(v, other), "{v} km/h, f {other}");
        }
    }
}

/// Suecia: la VGU de Trafikverket (publicación 2024:148, versión 2.0),
/// apartados 3.1.3 y 3.3.1, da la fricción lateral con una fórmula, fs = 0,28 ·
/// e^(−0,0096 · V), que su Figur 3.1 dibuja de 10 a 130 km/h. Cada fila es la
/// fórmula redondeada hacia abajo a la milésima, y la recta entre dos filas
/// no la pasa en más de una diezmilésima.
#[test]
fn vgu_2024_is_its_formula_rounded_down() {
    let formula = |v: f64| 0.28 * (-0.0096 * v).exp();
    let table = Standard::SeVgu2024.table();
    let speeds: Vec<f64> = table.iter().map(|row| row.0).collect();
    let tens: Vec<f64> = (1..=13).map(|k| f64::from(k) * 10.0).collect();
    assert_eq!(speeds, tens);
    for &(v, f) in table {
        let down = (formula(v) * 1000.0).floor() / 1000.0;
        assert!(close(f, down), "{v} km/h: {f} / {down}");
    }
    for v in 10..=130 {
        let v = f64::from(v);
        let over = table_friction(Standard::SeVgu2024, v).0 - formula(v);
        assert!((-0.001..=0.0001).contains(&over), "{v} km/h: {over}");
    }
}

/// Suecia: el ejemplo de la VGU, p. 42 del PDF: en una curva de 50 m de radio
/// con un 5,5 % de peralte, algo más de 39 km/h («drygt 39») con la
/// conducción suave, la de la fricción de diseño, y algo más de 45 km/h con
/// la dura, que usa un 50 % más de fricción.
#[test]
fn vgu_2024_friction_gives_the_speeds_of_its_example() {
    let soft = curve_speed(50.0, 0.055, None, Standard::SeVgu2024);
    assert!((39.0..40.0).contains(&soft), "{soft}");
    let mut hard = soft;
    for _ in 0..50 {
        let f = 1.5 * table_friction(Standard::SeVgu2024, hard).0;
        hard = (127.0 * 50.0 * (0.055 + f)).sqrt();
    }
    assert!((45.0..46.0).contains(&hard), "{hard}");
}

/// Finlandia: la guía 30/2013 del Liikennevirasto, Taulukko 2.5, p. 12,
/// columna «Hyvä/tyydyttävä». La otra, «Välttävä», da más fricción en todas
/// sus velocidades.
#[test]
fn lo_30_2013_is_its_table_2_5() {
    let rows = [
        (30.0, 0.17, 0.22),
        (40.0, 0.15, 0.20),
        (50.0, 0.13, 0.18),
        (60.0, 0.11, 0.16),
        (70.0, 0.10, 0.145),
        (80.0, 0.09, 0.13),
        (100.0, 0.07, 0.10),
        (120.0, 0.06, 0.08),
    ];
    let table = Standard::FiLo30.table();
    assert_eq!(table.len(), rows.len());
    for (&(v, f), (speed, good, passable)) in table.iter().zip(rows) {
        assert!(close(v, speed) && close(f, good), "{v} km/h: {f}");
        assert!(f < passable, "{v} km/h");
    }
}

/// Finlandia: la Taulukko 5.1 de la misma guía (p. 34) da, por velocidad y
/// peralte, el radio mínimo («Vähimmäisarvo») de su fórmula, R = V² / (127 ·
/// (q + fs)), redondeado a los 5, 10, 50 o 100 m. De 40 a 120 km/h, la f de
/// Steerline es la que mejor los da: con una centésima más o menos se alejan
/// más. A 30 km/h, donde el redondeo pesa más, cada uno queda a 3,1 m o
/// menos.
#[test]
fn lo_30_2013_friction_gives_the_minimum_radii_of_its_table_5_1() {
    // (velocidad en km/h, radios en m con 2, 3, 4, 5 y 6 % de peralte).
    let printed: [(f64, &[f64]); 8] = [
        (30.0, &[40.0, 35.0, 35.0, 35.0]),
        (40.0, &[75.0, 70.0, 65.0, 65.0]),
        (50.0, &[135.0, 125.0, 115.0, 110.0]),
        (60.0, &[220.0, 200.0, 190.0, 180.0, 170.0]),
        (70.0, &[330.0, 300.0, 280.0, 260.0, 240.0]),
        (80.0, &[460.0, 420.0, 390.0, 360.0, 340.0]),
        (100.0, &[900.0, 800.0, 720.0, 650.0, 600.0]),
        (120.0, &[1500.0, 1300.0, 1100.0, 1000.0]),
    ];
    for (v, radii) in printed {
        let f = table_friction(Standard::FiLo30, v).0;
        let model = |k: usize, f: f64| min_radius(v, 0.02 + 0.01 * k as f64, f);
        let error = |f: f64| -> f64 {
            let gaps = radii.iter().enumerate();
            gaps.map(|(k, r)| (r / model(k, f) - 1.0).powi(2)).sum()
        };
        if v > 30.0 {
            for other in [f - 0.01, f + 0.01] {
                assert!(error(f) < error(other), "{v} km/h, f {other}");
            }
        } else {
            for (k, r) in radii.iter().enumerate() {
                assert!((r - model(k, f)).abs() < 3.1, "{v} km/h, {r} m");
            }
        }
    }
}

/// Polonia: la fricción lateral de las calles, 0,925 · n · f, de la fórmula
/// (6.2.1) de la WR-D-24-2 (2026), con la f de la fórmula (7.1.3) de la
/// WR-D-22-2 (2023) y la n de cada velocidad: la de la clase GP de 60 a
/// 80 km/h, menor que la de la clase G. Cada fila va redondeada hacia abajo a
/// la milésima.
#[test]
fn wr_d_24_2_is_its_formula_rounded_down() {
    let lateral = |v: f64, n: f64| 0.925 * n * (0.8912 - 0.124 * v.ln());
    let rows = [
        (30.0, 0.40),
        (40.0, 0.40),
        (50.0, 0.35),
        (60.0, 0.25),
        (70.0, 0.25),
        (80.0, 0.25),
    ];
    let table = Standard::PlWrd24.table();
    assert_eq!(table.len(), rows.len());
    for (&(v, f), (speed, n)) in table.iter().zip(rows) {
        let down = (lateral(v, n) * 1000.0).floor() / 1000.0;
        assert!(close(v, speed) && close(f, down), "{v} km/h: {f} / {down}");
    }
    for v in [60.0, 70.0] {
        assert!(table_friction(Standard::PlWrd24, v).0 < lateral(v, 0.30));
    }
}

/// Polonia: la Tab. 6.2.2 de la WR-D-24-2 (p. 21) da el radio de cada
/// peralte, de −2,5 a 6 %, y admite redondearlo hasta un 5 %. Con la f de
/// Steerline salen los de la clase GP a 60, 70 y 80 km/h, el del 6 % de
/// peralte incluido, y los de 50 km/h, a menos de un 2 %; y los de 40 y
/// 30 km/h, redondeados a los 5 m, a menos de 3,4 m.
#[test]
fn wr_d_24_2_friction_gives_the_radii_of_its_table_6_2_2() {
    let slopes = [-0.025, -0.02, 0.02, 0.025, 0.03, 0.04, 0.05, 0.06];
    let printed: [(f64, &[f64]); 6] = [
        (
            80.0,
            &[910.0, 830.0, 500.0, 475.0, 450.0, 420.0, 385.0, 360.0],
        ),
        (70.0, &[650.0, 600.0, 370.0, 350.0, 340.0, 310.0, 285.0]),
        (60.0, &[450.0, 410.0, 260.0, 250.0, 240.0, 220.0, 205.0]),
        (50.0, &[185.0, 175.0, 130.0, 125.0, 120.0, 115.0, 110.0]),
        (40.0, &[90.0, 90.0, 70.0, 65.0, 65.0, 60.0, 60.0]),
        (30.0, &[45.0, 45.0, 35.0, 35.0, 35.0, 35.0, 30.0]),
    ];
    for (v, radii) in printed {
        let f = table_friction(Standard::PlWrd24, v).0;
        for (&r, q) in radii.iter().zip(slopes) {
            let model = min_radius(v, q, f);
            let gap = (r - model).abs();
            assert!(
                if v >= 50.0 { gap < 0.02 * r } else { gap < 3.4 },
                "{v} km/h, {q}: {r} / {model}"
            );
        }
    }
}

/// Noruega: la guía N-V120:2022, Tabell 2.16.2—1, fila del factor de
/// seguridad 1,10: la del factor 1,00 dividida por 1,1, a menos de una
/// milésima por el redondeo.
#[test]
fn v120_2022_is_its_table_2_16_2_1() {
    // (velocidad límite en km/h, f con el factor 1,10, f con el 1,00).
    let rows = [
        (40.0, 0.226, 0.249),
        (50.0, 0.204, 0.224),
        (60.0, 0.178, 0.195),
        (70.0, 0.165, 0.182),
        (80.0, 0.143, 0.157),
        (90.0, 0.119, 0.131),
        (100.0, 0.098, 0.108),
        (110.0, 0.072, 0.079),
    ];
    let table = Standard::NoV120.table();
    assert_eq!(table.len(), rows.len());
    for (&(v, f), (speed, lower, higher)) in table.iter().zip(rows) {
        assert!(close(v, speed) && close(f, lower), "{v} km/h: {f}");
        assert!((f - higher / 1.1).abs() < 0.001, "{v} km/h: {f}");
    }
}

/// Noruega: el radio mínimo de cada carretera nueva de la norma N100:2026 es el
/// de la fórmula de la guía con un 8 % de peralte, a la velocidad límite más la
/// añadida de su clase, redondeado hacia arriba a la serie de la guía
/// (apartado 6.1.4). Con la f de Steerline salen los de 90, 100 y 110 km/h y
/// el de 60 km/h. A 80 km/h la norma usa el factor de seguridad 1,0: con la f
/// de Steerline, menor, el radio sale 5,1 m y 1,0 m mayor que el impreso.
#[test]
fn v120_2022_friction_gives_the_minimum_radii_of_n100() {
    let series = [
        55.0, 75.0, 100.0, 125.0, 150.0, 175.0, 200.0, 225.0, 250.0, 300.0, 350.0, 400.0, 450.0,
        500.0, 550.0, 600.0, 700.0, 800.0, 900.0, 1000.0,
    ];
    let radius = |v: f64, added: f64| {
        let f = table_friction(Standard::NoV120, v).0;
        min_radius(v + added, 0.08, f)
    };
    // (velocidad límite y añadida en km/h, radio en m): las clases Hø2, H2 y
    // H3, tablas 3.3.5—1, 3.3.2—1, 3.3.3—7 y 3.3.3—6.
    for (v, added, printed) in [
        (60.0, 0.0, 125.0),
        (90.0, 5.0, 400.0),
        (100.0, 10.0, 550.0),
        (110.0, 10.0, 800.0),
    ] {
        let r = radius(v, added);
        let up = series.into_iter().find(|s| *s >= r);
        assert_eq!(up, Some(printed), "{v} km/h: {r}");
    }
    // Las clases H1 y Hø1, tablas 3.3.1—1 y 3.3.4—1.
    for (added, printed) in [(5.0, 250.0), (0.0, 225.0)] {
        let over = radius(80.0, added) - printed;
        assert!((0.0..5.2).contains(&over), "80 km/h: {over}");
    }
}

/// Taiwán: la norma del MOTC de 2026, tabla 3.2, p. 3-2, columna de la vía
/// principal (主線). La de los carriles de giro de los cruces canalizados
/// (轉向彎道) da más fricción en todas sus velocidades.
#[test]
fn motc_2026_is_its_table_3_2() {
    let rows = [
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
    assert_eq!(Standard::TwMotc2026.table(), &rows);
    for (v, turning) in [
        (20.0, 0.350),
        (25.0, 0.307),
        (30.0, 0.276),
        (40.0, 0.230),
        (50.0, 0.197),
        (60.0, 0.173),
    ] {
        assert!(table_friction(Standard::TwMotc2026, v).0 < turning, "{v}");
    }
}

/// Taiwán: la tabla 3.4 de la misma norma (p. 3-5) da, por velocidad y
/// peralte máximo, el radio mínimo de su fórmula, R = V² / (127 · (e + fs)),
/// redondeado a los 10 m, o a los 5 m bajo los 100 m. Con la f de Steerline
/// sale cada uno a menos de ese redondeo.
#[test]
fn motc_2026_friction_gives_the_minimum_radii_of_its_table_3_4() {
    // (velocidad en km/h, radios en m con un 4, 6, 8 y 10 % de peralte): a 100
    // km/h y más, la tabla no admite el 4 %.
    let printed: [(f64, &[f64]); 12] = [
        (120.0, &[700.0, 620.0, 560.0]),
        (110.0, &[560.0, 500.0, 450.0]),
        (100.0, &[440.0, 390.0, 360.0]),
        (90.0, &[380.0, 340.0, 300.0, 280.0]),
        (80.0, &[280.0, 250.0, 230.0, 210.0]),
        (70.0, &[210.0, 190.0, 170.0, 160.0]),
        (60.0, &[150.0, 140.0, 120.0, 110.0]),
        (50.0, &[100.0, 90.0, 80.0, 75.0]),
        (40.0, &[60.0, 55.0, 50.0, 45.0]),
        (30.0, &[35.0, 30.0, 30.0, 25.0]),
        (25.0, &[25.0, 20.0, 20.0, 20.0]),
        (20.0, &[15.0, 15.0, 10.0, 10.0]),
    ];
    for (v, radii) in printed {
        let f = table_friction(Standard::TwMotc2026, v).0;
        let slopes = [0.04, 0.06, 0.08, 0.10];
        for (&r, e) in radii.iter().zip(&slopes[4 - radii.len()..]) {
            let model = min_radius(v, *e, f);
            let step = if r < 100.0 { 5.0 } else { 10.0 };
            assert!((r - model).abs() < step, "{v} km/h, {e}: {r} / {model}");
        }
    }
}

/// Dinamarca: las Vejregler de 2023, Figur 7.1, p. 83, columna de la fricción
/// lateral: la fórmula 7.2 (p. 82), µr = 0,28 · e^(−0,0096 · Vd), a la
/// milésima.
#[test]
fn vejregler_2023_is_its_table_7_1_and_its_formula() {
    let rows = [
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
    assert_eq!(Standard::DkVejregler2023.table(), &rows);
    for (v, f) in rows {
        let formula = 0.28 * (-0.0096 * v).exp();
        assert!(close((formula * 1000.0).round() / 1000.0, f), "{v} km/h");
    }
}

/// Columbia Británica: el suplemento a la guía de la TAC, Table 330.B, p.
/// 330-2: el factor z = 1 / emáx − 1 / (e + f)máx de cada velocidad, con el 6
/// y con el 8 % de peralte máximo, es el de la f de Steerline, a la milésima.
#[test]
fn bc_moti_2019_is_its_table_330_b() {
    // (velocidad en km/h, f, z con el 6 % y z con el 8 %).
    let rows = [
        (40.0, 0.17, 12.319, 8.500),
        (50.0, 0.16, 12.121, 8.333),
        (60.0, 0.15, 11.905, 8.152),
        (70.0, 0.15, 11.905, 8.152),
        (80.0, 0.14, 11.667, 7.955),
        (90.0, 0.13, 11.404, 7.738),
        (100.0, 0.12, 11.111, 7.500),
        (110.0, 0.10, 10.417, 6.944),
        (120.0, 0.09, 10.000, 6.618),
        (130.0, 0.08, 9.524, 6.250),
    ];
    let table = Standard::CaBcMoti2019.table();
    assert_eq!(table.len(), rows.len());
    for (&(v, f), (speed, printed, z6, z8)) in table.iter().zip(rows) {
        assert!(close(v, speed) && close(f, printed), "{v} km/h: {f}");
        for (e, z) in [(0.06, z6), (0.08, z8)] {
            let factor = 1.0 / e - 1.0 / (e + f);
            assert!((factor - z).abs() < 0.000_51, "{v} km/h, {e}: {factor}");
        }
    }
}

/// Columbia Británica: la Table 330.A (p. 330-1) da el radio mínimo por
/// velocidad con el 6 y con el 8 % de peralte. Con la f de Steerline sale cada
/// uno a menos de 10 m, el redondeo de la tabla.
#[test]
fn bc_moti_2019_friction_gives_the_minimum_radii_of_its_table_330_a() {
    for (v, r6, r8) in [
        (40.0, 55.0, 50.0),
        (50.0, 90.0, 80.0),
        (60.0, 130.0, 120.0),
        (70.0, 190.0, 170.0),
        (80.0, 250.0, 230.0),
        (90.0, 340.0, 300.0),
        (100.0, 440.0, 390.0),
        (110.0, 600.0, 530.0),
        (120.0, 750.0, 670.0),
    ] {
        let f = table_friction(Standard::CaBcMoti2019, v).0;
        for (e, printed) in [(0.06, r6), (0.08, r8)] {
            let r: f64 = min_radius(v, e, f);
            assert!((r - printed).abs() < 10.0, "{v} km/h, {e}: {r}");
        }
    }
}

/// Kenia: el RDM 1.3 de 2025, Table 3.14, p. 44. En las carreteras sin
/// pavimentar, la misma tabla da menos hasta 110 km/h.
#[test]
fn rdm_1_3_is_its_table_3_14() {
    let rows = [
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
    assert_eq!(Standard::KeRdm2025.table(), &rows);
    let unpaved = [0.16, 0.15, 0.13, 0.12, 0.12, 0.11, 0.10, 0.09, 0.09];
    for ((v, paved), unpaved) in rows.into_iter().zip(unpaved) {
        assert!(paved > unpaved, "{v}");
    }
}

/// Kenia: la Table 5.1 (p. 93) da, por velocidad y peralte, el radio mínimo, y
/// lleva su propia fila de f, algo mayor a 65, 70, 85 y 100 km/h. Con la f de
/// Steerline, los radios de esas velocidades salen mayores (lado seguro), y los
/// demás, a menos de 5 m, el redondeo de la tabla.
#[test]
fn rdm_1_3_friction_never_gives_a_smaller_radius_than_its_table_5_1() {
    // (velocidad en km/h, radios en m con un 4, 6 y 8 % de peralte): a 110
    // km/h y más, la tabla no admite el 4 %.
    let printed: [(f64, &[f64]); 12] = [
        (120.0, &[755.0, 665.0]),
        (110.0, &[595.0, 530.0]),
        (100.0, &[525.0, 465.0, 415.0]),
        (90.0, &[400.0, 355.0, 320.0]),
        (85.0, &[335.0, 300.0, 270.0]),
        (80.0, &[300.0, 265.0, 240.0]),
        (70.0, &[205.0, 185.0, 170.0]),
        (65.0, &[170.0, 155.0, 140.0]),
        (60.0, &[140.0, 130.0, 120.0]),
        (50.0, &[95.0, 85.0, 80.0]),
        (40.0, &[55.0, 50.0, 45.0]),
        (30.0, &[30.0, 26.0, 24.0]),
    ];
    for (v, radii) in printed {
        let f = table_friction(Standard::KeRdm2025, v).0;
        let slopes = [0.04, 0.06, 0.08];
        for (&r, e) in radii.iter().zip(&slopes[3 - radii.len()..]) {
            let model = min_radius(v, *e, f);
            let kept = if [65.0, 70.0, 85.0, 100.0].contains(&v) {
                model > r
            } else {
                (r - model).abs() < 5.0
            };
            assert!(kept, "{v} km/h, {e}: {r} / {model}");
        }
    }
}

/// Paraguay: el Manual de Carreteras de 2019, Tabla 3.1_18, p. 89. Da a cada
/// velocidad el radio mínimo con su peralte máximo, un 7 % en los caminos
/// secundarios y terciarios y un 8 % en las carreteras primarias.
#[test]
fn mopc_2019_is_its_table_3_1_18() {
    // (km/h, f, peralte, radio impreso en m)
    let rows = [
        (30.0, 0.215, 0.07, 25.0),
        (40.0, 0.198, 0.07, 50.0),
        (50.0, 0.182, 0.07, 80.0),
        (60.0, 0.165, 0.07, 120.0),
        (70.0, 0.149, 0.07, 180.0),
        (80.0, 0.122, 0.08, 250.0),
        (90.0, 0.114, 0.08, 330.0),
        (100.0, 0.105, 0.08, 425.0),
        (110.0, 0.096, 0.08, 540.0),
        (120.0, 0.087, 0.08, 700.0),
    ];
    assert_eq!(
        Standard::PyMopc2019.table(),
        &rows.map(|(v, f, _, _)| (v, f))
    );
    for (v, f, e, printed) in rows {
        // Las fórmulas de la Tabla 3.1_17, de las que sale la columna f.
        let formula = if v < 80.0 {
            0.265 - v / 602.4
        } else {
            0.193 - v / 1134.0
        };
        assert!((f - formula).abs() < 0.001, "{v} km/h: {f} / {formula}");
        // El radio impreso es el de la fórmula, redondeado: a 120 km/h, hacia
        // arriba, de 679 a 700 m.
        let r: f64 = min_radius(v, e, f);
        assert!((-5.0..22.0).contains(&(printed - r)), "{v} km/h: {r}");
    }
}

/// Paraguay: cada velocidad da menos fricción que la de las intersecciones
/// canalizadas de su mismo manual (Tabla 3.1_51, p. 191), que es para casos
/// extremos.
#[test]
fn mopc_2019_keeps_below_its_intersections() {
    for (v, extreme) in [
        (25.0, 0.31),
        (30.0, 0.28),
        (35.0, 0.25),
        (40.0, 0.23),
        (45.0, 0.21),
        (50.0, 0.19),
        (55.0, 0.18),
        (60.0, 0.17),
        (65.0, 0.16),
    ] {
        let f = table_friction(Standard::PyMopc2019, v).0;
        assert!(f < extreme, "{v} km/h: {f}");
    }
}

/// Sudán del Sur: el manual del MRB de 2013, fila de f de la Table 6.13, p. 73, la
/// de los radios mínimos de los caminos sin pavimentar. En los pavimentados el
/// manual da solo un intervalo a 20 y a 80 km/h (p. 72): los 0,19 de la tabla
/// quedan a 0,01 del menor valor del primero, y los 0,10, bajo el segundo.
#[test]
fn mrb_2013_is_the_row_of_the_unpaved_roads() {
    let rows = [
        (20.0, 0.19),
        (25.0, 0.17),
        (30.0, 0.165),
        (40.0, 0.15),
        (50.0, 0.14),
        (60.0, 0.12),
        (70.0, 0.11),
        (80.0, 0.10),
    ];
    assert_eq!(Standard::SsMrb2013.table(), &rows);
    // (km/h, los dos extremos del intervalo de los caminos pavimentados, cuánto
    // queda la tabla sobre el menor).
    for (v, low, high, over) in [(20.0, 0.18, 0.30, 0.01), (80.0, 0.14, 0.18, -0.04)] {
        let f = table_friction(Standard::SsMrb2013, v).0;
        assert!((f - low - over).abs() < 1e-9 && f < high, "{v}: {f}");
    }
}

/// Sudán del Sur: la Table 6.13 da el radio mínimo de cada velocidad con un 4 % de
/// peralte. Con la fórmula y la f de Steerline salen de 5,6 m menores, a 50 km/h, a
/// 5,0 m mayores, a 80.
#[test]
fn mrb_2013_against_the_radii_of_its_table_6_13() {
    let printed = [
        (20.0, 15.0),
        (25.0, 25.0),
        (30.0, 35.0),
        (40.0, 65.0),
        (50.0, 115.0),
        (60.0, 175.0),
        (70.0, 255.0),
        (80.0, 355.0),
    ];
    let gaps = printed.map(|(v, r)| {
        let f = table_friction(Standard::SsMrb2013, v).0;
        min_radius(v, 0.04, f) - r
    });
    let shorter = gaps.into_iter().fold(0.0, f64::min);
    let longer = gaps.into_iter().fold(0.0, f64::max);
    assert!((shorter + 5.6).abs() < 0.05, "{shorter}");
    assert!((longer - 5.0).abs() < 0.05, "{longer}");
}

/// Sudán del Sur: los radios mínimos de los caminos pavimentados (Table 6.12,
/// p. 72) son los de la Table 8-1 del manual de Etiopía. Desde 25 km/h salen de la
/// tabla de ese país, la que conviene en ellos, de 4,8 m menores a 1,4 m mayores.
/// Con la de los caminos sin pavimentar saldrían todos mayores, hasta 60 m.
#[test]
fn the_paved_roads_of_south_sudan_take_era_2013() {
    // (km/h, radios impresos en m con un 4, 6, 8 y 10 % de peralte).
    let printed = [
        (25.0, [19.0, 18.0, 17.0, 16.0]),
        (30.0, [30.0, 27.0, 25.0, 25.0]),
        (40.0, [55.0, 50.0, 50.0, 45.0]),
        (50.0, [95.0, 85.0, 80.0, 75.0]),
        (60.0, [145.0, 135.0, 120.0, 110.0]),
        (70.0, [215.0, 195.0, 175.0, 160.0]),
        (80.0, [300.0, 270.0, 240.0, 220.0]),
    ];
    let slopes = [0.04, 0.06, 0.08, 0.10];
    // Cuánto se apartan los radios de `standard` de los impresos: la mayor
    // diferencia hacia abajo y hacia arriba.
    let apart = |standard: Standard| {
        let mut gaps = Vec::new();
        for (v, radii) in printed {
            let f = table_friction(standard, v).0;
            gaps.extend(
                radii
                    .into_iter()
                    .zip(slopes)
                    .map(|(r, e)| min_radius(v, e, f) - r),
            );
        }
        let shorter = gaps.iter().copied().fold(f64::INFINITY, f64::min);
        (
            shorter,
            gaps.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let (shorter, longer) = apart(Standard::EtEra2013);
    assert!((shorter + 4.8).abs() < 0.05, "{shorter}");
    assert!((longer - 1.4).abs() < 0.05, "{longer}");
    let (shorter, longer) = apart(Standard::SsMrb2013);
    assert!(shorter > 0.0, "{shorter}");
    assert!((longer - 60.0).abs() < 0.05, "{longer}");
}

/// Etiopía: el manual de la ERA de 2013, fila de f de la Table 8-1, p. 8-11, la de
/// los radios mínimos, y la de la Table B-1 de su apéndice B, p. B-2, las dos de
/// las carreteras pavimentadas. A 25, 30, 40 y 60 km/h la del apéndice da 0,005
/// menos, y a 70, 85, 100 y 120, de 0,005 a 0,015 más: Steerline toma la menor.
#[test]
fn era_2013_is_the_smaller_of_its_two_tables() {
    // (km/h, f de la Table 8-1, f de la Table B-1, que no tiene columna de 80).
    let rows: [(f64, f64, Option<f64>); 11] = [
        (20.0, 0.23, Some(0.23)),
        (25.0, 0.22, Some(0.215)),
        (30.0, 0.21, Some(0.205)),
        (40.0, 0.19, Some(0.185)),
        (50.0, 0.17, Some(0.17)),
        (60.0, 0.16, Some(0.155)),
        (70.0, 0.14, Some(0.145)),
        (80.0, 0.13, None),
        (85.0, 0.12, Some(0.13)),
        (100.0, 0.11, Some(0.125)),
        (120.0, 0.10, Some(0.105)),
    ];
    let smaller = rows.map(|(v, a, b)| (v, b.map_or(a, |b| a.min(b))));
    assert_eq!(Standard::EtEra2013.table(), &smaller);
}

/// Etiopía: la Table 8-1 da el radio mínimo por velocidad y peralte, con la fórmula
/// de Steerline (p. 8-10). Desde 25 km/h, con la f de Steerline sale a lo más 4,8 m
/// menor, a 80 km/h y con un 6 % de peralte, y hasta 29,9 m mayor, a 120 km/h y con
/// un 4 %. A 25, 30, 60, 70, 85 y 100 km/h los impresos se acercan más a los de la
/// menor de las dos f; a 40, casi lo mismo a los de las dos, y a 120, a los de la
/// mayor. Con la Table B-1 sola, los de 100 km/h saldrían de 25 a 38 m menores. A
/// 20 km/h, la tabla pone los 15 m que el manual pide como mínimo a todos los
/// caminos (apartado 8.4, p. 8-14), y la fórmula da menos de 12.
#[test]
fn era_2013_against_the_radii_of_its_table_8_1() {
    // (km/h, radios impresos en m con un 4, 6, 8 y 10 % de peralte).
    let printed = [
        (25.0, [19.0, 18.0, 17.0, 16.0]),
        (30.0, [30.0, 27.0, 25.0, 25.0]),
        (40.0, [55.0, 50.0, 50.0, 45.0]),
        (50.0, [95.0, 85.0, 80.0, 75.0]),
        (60.0, [145.0, 135.0, 120.0, 110.0]),
        (70.0, [215.0, 195.0, 175.0, 160.0]),
        (80.0, [300.0, 270.0, 240.0, 220.0]),
        (85.0, [350.0, 310.0, 280.0, 255.0]),
        (100.0, [515.0, 455.0, 410.0, 375.0]),
        (120.0, [780.0, 685.0, 610.0, 555.0]),
    ];
    let slopes = [0.04, 0.06, 0.08, 0.10];
    let (mut shorter, mut longer) = (0.0_f64, 0.0_f64);
    for (v, radii) in printed {
        let f = table_friction(Standard::EtEra2013, v).0;
        for (r, e) in radii.into_iter().zip(slopes) {
            let gap = min_radius(v, e, f) - r;
            shorter = shorter.max(-gap);
            longer = longer.max(gap);
            if v == 100.0 {
                let other = r - min_radius(v, e, 0.125);
                assert!((25.0..38.0).contains(&other), "{e}: {other}");
            }
        }
    }
    assert!((shorter - 4.8).abs() < 0.05, "{shorter}");
    assert!((longer - 29.9).abs() < 0.05, "{longer}");
    // Cuánto se apartan los radios de una f de los impresos a `v`, sumados.
    let apart = |v: f64, f: f64| -> f64 {
        let radii = printed.iter().find(|row| row.0 == v).unwrap().1;
        let gaps = radii.into_iter().zip(slopes);
        gaps.map(|(r, e)| (min_radius(v, e, f) - r).abs()).sum()
    };
    // (km/h, la mayor de las dos f, si la menor da los radios más cercanos).
    for (v, larger, to_the_smaller) in [
        (25.0, 0.22, true),
        (30.0, 0.21, true),
        (60.0, 0.16, true),
        (70.0, 0.145, true),
        (85.0, 0.13, true),
        (100.0, 0.125, true),
        (120.0, 0.105, false),
    ] {
        let f = table_friction(Standard::EtEra2013, v).0;
        assert_eq!(apart(v, f) < apart(v, larger), to_the_smaller, "{v} km/h");
    }
    let gap = apart(40.0, 0.185) - apart(40.0, 0.19);
    assert!(gap.abs() < 0.2, "{gap}");
    let f = table_friction(Standard::EtEra2013, 20.0).0;
    assert!(slopes.into_iter().all(|e| min_radius(20.0, e, f) < 12.0));
}

/// Malaui: el Low Volume Roads Manual de 2020, volumen 2, Table A1-2, p. A 6-17,
/// fila de los caminos pavimentados. Las dos tablas de radios mínimos del manual,
/// la de las calles urbanas (Table 7-9, p. B 7-9) y la de los caminos rurales
/// (Table A2-1, p. A 6-22), llevan su propia f. Steerline no las mezcla: aquí
/// quedan a la vista las velocidades en que difieren. En los caminos sin
/// pavimentar, la misma Table A1-2 da menos.
#[test]
fn lvrm_2020_is_its_table_a1_2() {
    let rows = [
        (30.0, 0.21),
        (40.0, 0.19),
        (50.0, 0.17),
        (60.0, 0.16),
        (70.0, 0.14),
        (80.0, 0.13),
        (90.0, 0.12),
        (100.0, 0.10),
        (110.0, 0.10),
        (120.0, 0.095),
    ];
    assert_eq!(Standard::MwLvrm2020.table(), &rows);
    let unpaved = [
        0.165, 0.15, 0.135, 0.125, 0.12, 0.11, 0.10, 0.095, 0.09, 0.09,
    ];
    for ((v, paved), unpaved) in rows.into_iter().zip(unpaved) {
        assert!(paved > unpaved, "{v}");
    }
    let differ = |own: &[(f64, f64)]| -> Vec<(f64, f64)> {
        let general = |v| table_friction(Standard::MwLvrm2020, v).0;
        let differs = |&(v, f): &(f64, f64)| !close(general(v), f);
        own.iter().copied().filter(differs).collect()
    };
    let urban = [
        (30.0, 0.19),
        (40.0, 0.18),
        (50.0, 0.17),
        (60.0, 0.16),
        (70.0, 0.15),
        (80.0, 0.14),
    ];
    assert_eq!(
        differ(&urban),
        [(30.0, 0.19), (40.0, 0.18), (70.0, 0.15), (80.0, 0.14)]
    );
    // A 85 km/h, que la Table A1-2 no trae, la interpolación da 0,125.
    let rural = [
        (30.0, 0.21),
        (40.0, 0.19),
        (50.0, 0.17),
        (60.0, 0.16),
        (70.0, 0.15),
        (80.0, 0.13),
        (85.0, 0.13),
        (90.0, 0.12),
        (100.0, 0.11),
    ];
    assert_eq!(differ(&rural), [(70.0, 0.15), (85.0, 0.13), (100.0, 0.11)]);
    // Bajo la tabla rige su primera fila, y sobre ella, la última. En una curva
    // de 15 m sin peralte da 20,0 km/h, la velocidad que da el RDM 1.3.
    assert_eq!(table_friction(Standard::MwLvrm2020, 20.0), (0.21, false));
    assert_eq!(table_friction(Standard::MwLvrm2020, 130.0), (0.095, true));
    let slow = |standard| curve_speed(15.0, 0.0, None, standard);
    assert!((19.95..20.05).contains(&slow(Standard::MwLvrm2020)));
    assert!((slow(Standard::MwLvrm2020) - slow(Standard::KeRdm2025)).abs() < 1e-6);
}

/// Malaui: los radios mínimos que imprimen esas dos tablas, con la f de la
/// general. Los rurales salen hasta 8,3 m menores, a 60 km/h y con un 4 % de
/// peralte: los 150 m impresos corresponden a una f de 0,15, y las tres tablas
/// dan 0,16. Los urbanos, hasta 7,7 m menores, a 30 km/h y con un −2 %, donde la
/// tabla urbana da menos f. Los que más crecen son de velocidades en que esas
/// tablas dan más f: hasta 42,4 m a 100 km/h en la rural y 38,1 m a 80 en la
/// urbana. Pero cinco de esos veinte radios salen también menores, hasta 5,7 m, a
/// 70 km/h y con un 4 %, donde las dos imprimen 220 m.
#[test]
fn lvrm_2020_against_the_radii_of_its_two_tables() {
    // (km/h, radios impresos en m con cada peralte).
    let rural: [(f64, [f64; 4]); 9] = [
        (30.0, [30.0, 27.0, 25.0, 25.0]),
        (40.0, [55.0, 53.0, 50.0, 50.0]),
        (50.0, [95.0, 85.0, 80.0, 75.0]),
        (60.0, [150.0, 135.0, 120.0, 110.0]),
        (70.0, [220.0, 190.0, 175.0, 155.0]),
        (80.0, [300.0, 265.0, 240.0, 210.0]),
        (85.0, [350.0, 305.0, 280.0, 245.0]),
        (90.0, [400.0, 350.0, 320.0, 285.0]),
        (100.0, [520.0, 455.0, 415.0, 370.0]),
    ];
    let urban: [(f64, [f64; 4]); 6] = [
        (30.0, [45.0, 35.0, 30.0, 30.0]),
        (40.0, [80.0, 65.0, 60.0, 55.0]),
        (50.0, [135.0, 105.0, 95.0, 85.0]),
        (60.0, [205.0, 160.0, 145.0, 130.0]),
        (70.0, [300.0, 230.0, 220.0, 185.0]),
        (80.0, [420.0, 315.0, 300.0, 265.0]),
    ];
    // Cuánto sale cada radio mayor que el impreso, con su velocidad.
    let gaps = |printed: &[(f64, [f64; 4])], slopes: [f64; 4]| -> Vec<(f64, f64)> {
        let mut all = Vec::new();
        for (v, radii) in printed {
            let f = table_friction(Standard::MwLvrm2020, *v).0;
            for (r, e) in radii.iter().zip(slopes) {
                all.push((*v, min_radius(*v, e, f) - r));
            }
        }
        all
    };
    let rural = gaps(&rural, [0.04, 0.06, 0.08, 0.10]);
    let urban = gaps(&urban, [-0.02, 0.02, 0.04, 0.06]);
    for (gaps, shortest, longest) in [(&rural, -8.3, 42.4), (&urban, -7.7, 38.1)] {
        let least = gaps.iter().map(|g| g.1).fold(0.0, f64::min);
        let most = gaps.iter().map(|g| g.1).fold(0.0, f64::max);
        assert!((least - shortest).abs() < 0.05, "{least}");
        assert!((most - longest).abs() < 0.05, "{most}");
    }
    // Donde esas tablas dan más f que la general: a 70, 85 y 100 km/h la rural, y a
    // 70 y 80 la urbana.
    let more: Vec<f64> = rural
        .iter()
        .filter(|(v, _)| [70.0, 85.0, 100.0].contains(v))
        .chain(urban.iter().filter(|(v, _)| [70.0, 80.0].contains(v)))
        .map(|g| g.1)
        .collect();
    let shorter = more.iter().filter(|g| **g < 0.0).count();
    assert_eq!((more.len(), shorter), (20, 5));
    let least = more.iter().copied().fold(0.0, f64::min);
    assert!((least + 5.7).abs() < 0.05, "{least}");
}

/// Zambia: el manual de caminos de poco tránsito de la RDA (2019), Table A1-2,
/// p. A 6-18, la de los caminos pavimentados. En los no pavimentados, la misma
/// tabla da menos. La fila de los radios mínimos rurales (Table A2-1, p. A 6-23)
/// da 0,01 más a 70 y a 100 km/h, y la de las calles (Table 7-9, p. B 7-9), menos
/// a 30 y a 40 km/h y más a 70 y a 80.
#[test]
fn rda_2019_is_its_table_a1_2() {
    // (km/h, f de los caminos pavimentados, f de los no pavimentados).
    let rows = [
        (30.0, 0.21, 0.165),
        (40.0, 0.19, 0.15),
        (50.0, 0.17, 0.135),
        (60.0, 0.16, 0.125),
        (70.0, 0.14, 0.12),
        (80.0, 0.13, 0.11),
        (90.0, 0.12, 0.10),
        (100.0, 0.10, 0.095),
        (110.0, 0.10, 0.09),
        (120.0, 0.095, 0.09),
    ];
    assert_eq!(Standard::ZmRda2019.table(), &rows.map(|(v, f, _)| (v, f)));
    assert!(rows.iter().all(|&(_, paved, unpaved)| unpaved < paved));
    // Las otras dos filas, enteras, y cuánto más da cada una que la general: (km/h, f
    // impresa, diferencia). A 85 km/h, la general se interpola.
    let a2_1 = [
        (30.0, 0.21, 0.0),
        (40.0, 0.19, 0.0),
        (50.0, 0.17, 0.0),
        (60.0, 0.16, 0.0),
        (70.0, 0.15, 0.01),
        (80.0, 0.13, 0.0),
        (85.0, 0.13, 0.005),
        (90.0, 0.12, 0.0),
        (100.0, 0.11, 0.01),
    ];
    let t7_9 = [
        (30.0, 0.19, -0.02),
        (40.0, 0.18, -0.01),
        (50.0, 0.17, 0.0),
        (60.0, 0.16, 0.0),
        (70.0, 0.15, 0.01),
        (80.0, 0.14, 0.01),
    ];
    for &(v, printed, more) in a2_1.iter().chain(&t7_9) {
        let (f, over) = table_friction(Standard::ZmRda2019, v);
        assert!(close(printed - f, more) && !over, "{v} km/h: {f}");
    }
}

/// Zambia: los 60 radios mínimos que imprimen la Table A2-1 (p. A 6-23) y la
/// Table 7-9 (p. B 7-9), por velocidad y peralte. Con la f de Steerline salen a lo
/// más 8,3 m menores, a 60 km/h y con un 4 % de peralte: los 150 m impresos
/// corresponden a una f de 0,15, y las tres filas del manual dan 0,16. También
/// salen mayores, hasta 42 m: a 100 km/h, donde la Table A2-1 lleva una f mayor.
#[test]
fn rda_2019_against_the_radii_of_its_tables() {
    let rural_slopes = [0.04, 0.06, 0.08, 0.10];
    let rural = [
        (30.0, [30.0, 27.0, 25.0, 25.0]),
        (40.0, [55.0, 53.0, 50.0, 50.0]),
        (50.0, [95.0, 85.0, 80.0, 75.0]),
        (60.0, [150.0, 135.0, 120.0, 110.0]),
        (70.0, [220.0, 190.0, 175.0, 155.0]),
        (80.0, [300.0, 265.0, 240.0, 210.0]),
        (85.0, [350.0, 305.0, 280.0, 245.0]),
        (90.0, [400.0, 350.0, 320.0, 285.0]),
        (100.0, [520.0, 455.0, 415.0, 370.0]),
    ];
    let street_slopes = [-0.02, 0.02, 0.04, 0.06];
    let streets = [
        (30.0, [45.0, 35.0, 30.0, 30.0]),
        (40.0, [80.0, 65.0, 60.0, 55.0]),
        (50.0, [135.0, 105.0, 95.0, 85.0]),
        (60.0, [205.0, 160.0, 145.0, 130.0]),
        (70.0, [300.0, 230.0, 220.0, 185.0]),
        (80.0, [420.0, 315.0, 300.0, 265.0]),
    ];
    // Lo más que sale menor y mayor en cada una, en m.
    for (radii, slopes, shorter, longer) in [
        (&rural[..], rural_slopes, 8.3, 42.4),
        (&streets[..], street_slopes, 7.7, 38.1),
    ] {
        let (mut below, mut above) = (0.0_f64, 0.0_f64);
        for &(v, printed) in radii {
            let f = table_friction(Standard::ZmRda2019, v).0;
            for (r, e) in printed.into_iter().zip(slopes) {
                let gap = min_radius(v, e, f) - r;
                if v == 100.0 {
                    assert!((22.0..43.0).contains(&gap), "{e}: {gap}");
                }
                below = below.max(-gap);
                above = above.max(gap);
            }
        }
        assert!((below - shorter).abs() < 0.05, "{below}");
        assert!((above - longer).abs() < 0.05, "{above}");
    }
}

/// Tanzania: el RGDM de 2011, Table 6-4, p. 6.9. Con esa f, los radios mínimos
/// absolutos de su Table 6-5, p. 6.10, salen a 0,6 m o menos, su redondeo al
/// metro; con un 6 % de peralte, a 100 y a 120 km/h, la tabla los sube a la
/// decena. De 30 a 120 km/h es, valor por valor, la de Indonesia y la del Perú.
#[test]
fn rgdm_2011_is_its_table_6_4() {
    // (km/h, f, radios impresos en m con un 8 y un 6 % de peralte).
    let rows = [
        (30.0, 0.17, [28.0, 31.0]),
        (40.0, 0.17, [50.0, 55.0]),
        (50.0, 0.16, [82.0, 90.0]),
        (60.0, 0.15, [123.0, 135.0]),
        (70.0, 0.14, [175.0, 193.0]),
        (80.0, 0.14, [229.0, 252.0]),
        (90.0, 0.13, [304.0, 336.0]),
        (100.0, 0.12, [394.0, 440.0]),
        (110.0, 0.11, [501.0, 560.0]),
        (120.0, 0.09, [667.0, 760.0]),
    ];
    let table = Standard::TzRgdm2011.table();
    assert_eq!(table, &rows.map(|(v, f, _)| (v, f)));
    let mut raised = Vec::new();
    for (v, f, radii) in rows {
        for (e, printed) in [0.08, 0.06].into_iter().zip(radii) {
            let model = min_radius(v, e, f);
            if (printed - model).abs() <= 0.6 {
                continue;
            }
            assert_eq!(
                printed,
                (model / 10.0).ceil() * 10.0,
                "{v} km/h, {e}: {model}"
            );
            raised.push((v, e));
        }
    }
    assert_eq!(raised, [(100.0, 0.06), (120.0, 0.06)]);
    for (same, from) in [(Standard::IdPdgj2021, 1), (Standard::PeDg2018, 0)] {
        assert_eq!(&same.table()[from..from + table.len()], table, "{same:?}");
    }
}

/// California: el *Highway Design Manual* de Caltrans (capítulo 200, septiembre
/// de 2023), Figure 202.2, p. 200-18, en millas por hora, que Steerline pasa a
/// km/h, a la décima. Con ella salen los radios mínimos impresos en las Tables
/// 202.2A a 202.2E (pp. 200-13 a 200-17), de un 0,1 a un 0,8 % por encima, también
/// los de 35 y 45 millas por hora, donde la tabla se interpola. A 25, el manual
/// usa 0,23 y la interpolación da 0,235: esos radios salen hasta un 1,6 % por
/// debajo.
#[test]
fn hdm_2023_is_its_figure_202_2() {
    const MPH: f64 = 1.609344;
    let figure = [
        (20.0, 0.27),
        (30.0, 0.20),
        (40.0, 0.16),
        (50.0, 0.14),
        (55.0, 0.13),
        (60.0, 0.12),
        (65.0, 0.11),
        (70.0, 0.10),
        (75.0, 0.09),
        (80.0, 0.08),
    ];
    let rows = figure.map(|(mph, f)| ((mph * MPH * 10.0_f64).round() / 10.0, f));
    assert_eq!(Standard::UsCaHdm2023.table(), &rows);
    // Por peralte, el radio mínimo impreso, en pies, de cada velocidad.
    let radii: [(f64, &[(f64, f64)]); 5] = [
        (
            0.04,
            &[
                (20.0, 86.0),
                (25.0, 154.0),
                (30.0, 250.0),
                (35.0, 371.0),
                (40.0, 533.0),
                (45.0, 711.0),
                (50.0, 926.0),
            ],
        ),
        (
            0.06,
            &[
                (20.0, 81.0),
                (25.0, 144.0),
                (30.0, 231.0),
                (35.0, 340.0),
                (40.0, 485.0),
                (45.0, 643.0),
                (50.0, 833.0),
                (55.0, 1060.0),
                (60.0, 1330.0),
            ],
        ),
        (
            0.08,
            &[
                (20.0, 76.0),
                (25.0, 134.0),
                (30.0, 214.0),
                (35.0, 314.0),
                (40.0, 444.0),
                (45.0, 587.0),
                (50.0, 758.0),
                (55.0, 960.0),
                (60.0, 1200.0),
                (65.0, 1480.0),
                (70.0, 1810.0),
                (75.0, 2210.0),
                (80.0, 2670.0),
            ],
        ),
        (
            0.10,
            &[
                (30.0, 200.0),
                (35.0, 292.0),
                (40.0, 410.0),
                (45.0, 540.0),
                (50.0, 694.0),
                (55.0, 877.0),
                (60.0, 1090.0),
                (65.0, 1340.0),
                (70.0, 1630.0),
                (75.0, 1970.0),
                (80.0, 2370.0),
            ],
        ),
        (
            0.12,
            &[
                (25.0, 119.0),
                (30.0, 188.0),
                (35.0, 272.0),
                (40.0, 381.0),
                (45.0, 500.0),
                (50.0, 641.0),
                (55.0, 807.0),
                (60.0, 1000.0),
                (65.0, 1220.0),
                (70.0, 1480.0),
                (75.0, 1790.0),
                (80.0, 2130.0),
            ],
        ),
    ];
    for (e, row) in radii {
        for &(mph, feet) in row {
            let v = mph * MPH;
            let (f, _) = table_friction(Standard::UsCaHdm2023, v);
            let ratio = min_radius(v, e, f) / (feet * 0.3048);
            let expected = if mph == 25.0 { 0.984..1.0 } else { 1.0..1.008 };
            assert!(expected.contains(&ratio), "{mph} mph, {e}: {ratio}");
        }
    }
}

/// La tabla de California es la de AASHTO en millas por hora: desde 32,2 km/h, la
/// métrica no se aparta de ella más de 0,007. Por debajo sí: California se queda
/// en la f de su primera fila, 0,27, y la de AASHTO sube a 0,40.
#[test]
fn hdm_2023_is_aashto_in_miles_per_hour() {
    let apart = |v: f64| {
        let [california, aashto] =
            [Standard::UsCaHdm2023, Standard::Aashto].map(|s| table_friction(s, v).0);
        california - aashto
    };
    for tenths in 322..=1300 {
        let v = f64::from(tenths) / 10.0;
        assert!(apart(v).abs() < 0.007, "{v} km/h: {}", apart(v));
    }
    assert!((apart(40.0) - 0.0061).abs() < 1e-4, "{}", apart(40.0));
    assert!((apart(110.0) + 0.0067).abs() < 1e-4, "{}", apart(110.0));
    assert!(close(apart(15.0), -0.13));
}

/// Mozambique: el manual de la ANE de 2019, Tabela 4-3, p. 45, y la fila de f de
/// su Tabela 5-1, p. 53, la de los radios mínimos, las dos de las carreteras
/// pavimentadas. Difieren a 70, 100 y 120 km/h, y Steerline toma la menor.
#[test]
fn ane_2019_is_the_smaller_of_its_two_tables() {
    // (km/h, f de la Tabela 4-3, f de la Tabela 5-1).
    let rows: [(f64, f64, f64); 10] = [
        (30.0, 0.21, 0.21),
        (40.0, 0.19, 0.19),
        (50.0, 0.17, 0.17),
        (60.0, 0.16, 0.16),
        (70.0, 0.14, 0.15),
        (80.0, 0.13, 0.13),
        (90.0, 0.12, 0.12),
        (100.0, 0.10, 0.11),
        (110.0, 0.10, 0.10),
        (120.0, 0.095, 0.09),
    ];
    let smaller = rows.map(|(v, a, b)| (v, a.min(b)));
    assert_eq!(Standard::MzAne2019.table(), &smaller);
    // La Tabela 5-1 lleva además una columna de 85 km/h, con 0,13: la
    // interpolación da algo menos.
    let f = table_friction(Standard::MzAne2019, 85.0).0;
    assert!((f - 0.125).abs() < 1e-9, "{f}");
}

/// Mozambique: la Tabela 5-1 da el radio mínimo por velocidad y peralte. Con la f
/// de Steerline sale a lo más 8,3 m menor, a 60 km/h y con un 4 % de peralte: los
/// 150 m impresos corresponden a una f de 0,15, y las dos tablas dan 0,16. A
/// 100 km/h, donde la Tabela 5-1 lleva una f mayor, sale de 22 a 42 m mayor, y a
/// 120 km/h, hasta 62 m.
#[test]
fn ane_2019_against_the_radii_of_its_table_5_1() {
    // (km/h, radios impresos en m con un 4, 6, 8 y 10 % de peralte).
    let printed = [
        (30.0, [30.0, 27.0, 25.0, 25.0]),
        (40.0, [55.0, 53.0, 50.0, 50.0]),
        (50.0, [95.0, 85.0, 80.0, 75.0]),
        (60.0, [150.0, 135.0, 120.0, 110.0]),
        (70.0, [220.0, 190.0, 175.0, 155.0]),
        (80.0, [300.0, 265.0, 240.0, 210.0]),
        (85.0, [350.0, 305.0, 280.0, 245.0]),
        (90.0, [400.0, 350.0, 320.0, 285.0]),
        (100.0, [520.0, 455.0, 415.0, 370.0]),
        (110.0, [660.0, 580.0, 530.0, 475.0]),
        (120.0, [810.0, 720.0, 660.0, 605.0]),
    ];
    let (mut shorter, mut longer) = (0.0_f64, 0.0_f64);
    for (v, radii) in printed {
        let f = table_friction(Standard::MzAne2019, v).0;
        for (r, e) in radii.into_iter().zip([0.04, 0.06, 0.08, 0.10]) {
            let gap = min_radius(v, e, f) - r;
            if v == 100.0 {
                assert!((22.0..43.0).contains(&gap), "{e}: {gap}");
            }
            shorter = shorter.max(-gap);
            longer = longer.max(gap);
        }
    }
    assert!((shorter - 8.3).abs() < 0.05, "{shorter}");
    assert!((longer - 62.2).abs() < 0.05, "{longer}");
}

/// Armenia: la tabla 7 de la HHShN 32-01-2022 (punto 31). Con un 6 % de peralte,
/// el mayor de su tabla 17, su fórmula (1), la de Steerline, da a menos de un 10 %
/// los radios mínimos que imprime su tabla 6 para los tramos accidentados y de
/// montaña, de 40 a 100 km/h. A 120 y 150 km/h la tabla 6 los imprime más cortos:
/// 600 y 1000 m, y no 756 y 1265. En las calles, la tabla 9 de las reglas ՀՀԿՆ
/// 30-101-2025 da 0,01 menos de 40 a 60 km/h, y desde 70 km/h, lo mismo.
#[test]
fn hhshn_32_01_is_its_table_7() {
    let table = Standard::AmHhshn2022.table();
    let rows = [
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
    assert_eq!(table, &rows);
    // El radio de la tabla 6 a cada velocidad de la tabla 7, en metros.
    let printed = [50.0, 90.0, 125.0, 175.0, 250.0, 325.0, 400.0, 600.0, 1000.0];
    for ((v, f), printed) in rows.into_iter().zip(printed) {
        let model = min_radius(v, 0.06, f);
        if v <= 100.0 {
            assert!((model / printed - 1.0).abs() < 0.10, "{v} km/h: {model}");
        } else {
            let computed = if v == 120.0 { 756.0 } else { 1265.0 };
            assert!((model - computed).abs() < 0.5, "{v} km/h: {model}");
            assert!(model > 1.2 * printed, "{v} km/h: {model}");
        }
    }
    // La tabla 9 de las reglas de las calles, a las mismas velocidades hasta 120 km/h.
    let streets = [0.17, 0.16, 0.15, 0.15, 0.14, 0.13, 0.12, 0.09];
    for ((v, f), street) in rows.into_iter().zip(streets) {
        let less = if v <= 60.0 { 0.01 } else { 0.0 };
        assert!((f - street - less).abs() < 1e-9, "{v} km/h");
    }
}

/// Honduras: la Tabla 3-I-6 del Manual de Carreteras de la SOPTRAVI (1996,
/// capítulo I, p. 11). Los 72 radios mínimos de la misma tabla, con peraltes de 2
/// a 10 %, salen con esa f, a 0,5 m o menos. A 90 km/h la tabla imprime «13», por
/// 0,13: con 0,12 o con 0,14, los radios de esa columna saldrían a más de 11 m.
#[test]
fn soptravi_1996_is_its_table_3_i_6() {
    // (km/h, f, radios impresos en m con un 2, 3, … y 10 % de peralte).
    let rows: [(f64, f64, [f64; 9]); 8] = [
        (
            30.0,
            0.18,
            [35.0, 34.0, 32.0, 31.0, 30.0, 28.0, 27.0, 26.0, 25.0],
        ),
        (
            40.0,
            0.17,
            [66.0, 63.0, 60.0, 57.0, 55.0, 52.0, 50.0, 48.0, 47.0],
        ),
        (
            50.0,
            0.16,
            [109.0, 104.0, 98.0, 94.0, 89.0, 86.0, 82.0, 79.0, 76.0],
        ),
        (
            60.0,
            0.15,
            [
                166.66, 157.4, 149.12, 141.66, 134.91, 128.78, 123.18, 118.05, 113.33,
            ],
        ),
        (
            70.0,
            0.15,
            [
                226.84, 214.24, 202.96, 192.82, 183.63, 175.29, 167.67, 160.68, 154.25,
            ],
        ),
        (
            80.0,
            0.14,
            [
                314.8, 296.28, 279.82, 265.09, 251.84, 239.85, 228.95, 218.99, 209.87,
            ],
        ),
        (
            90.0,
            0.13,
            [
                425.0, 398.4, 375.0, 354.2, 335.5, 318.7, 303.6, 289.8, 277.2,
            ],
        ),
        (
            100.0,
            0.13,
            [
                524.67, 491.88, 462.94, 437.22, 414.21, 393.5, 374.76, 357.73, 342.17,
            ],
        ),
    ];
    assert_eq!(
        Standard::HnSoptravi1996.table(),
        &rows.map(|(v, f, _)| (v, f))
    );
    for (v, f, radii) in rows {
        for (r, percent) in radii.into_iter().zip(2..) {
            let e = f64::from(percent) / 100.0;
            let model = min_radius(v, e, f);
            assert!(
                (model - r).abs() <= 0.5,
                "{v} km/h, {percent} %: {model} / {r}"
            );
            if v == 90.0 {
                for other in [0.12, 0.14] {
                    assert!(
                        (min_radius(v, e, other) - r).abs() > 11.0,
                        "{other}, {percent} %"
                    );
                }
            }
        }
    }
}

/// Ghana: la Road Design Guide de 2023, Table 7.2, p. 7-17. Es la misma tabla
/// que la japonesa. Los radios mínimos absolutos de su Table 7.1 (p. 7-16),
/// con un 9 % de peralte, salen a menos de 5 m con la f que ella les da: hasta
/// 60 km/h, la misma, y a 80, 100 y 120 km/h, de 0,01 a 0,02 más.
#[test]
fn rdg_2023_is_its_table_7_2() {
    let rows = [
        (20.0, 0.15),
        (30.0, 0.15),
        (40.0, 0.15),
        (50.0, 0.14),
        (60.0, 0.13),
        (80.0, 0.12),
        (100.0, 0.11),
        (120.0, 0.10),
    ];
    assert_eq!(Standard::GhRdg2023.table(), &rows);
    assert_eq!(Standard::GhRdg2023.table(), Standard::JpKozorei.table());
    // (km/h, f de la Table 7.1, radio mínimo absoluto impreso, en m).
    let radii = [
        (20.0, 0.15, 15.0),
        (30.0, 0.15, 30.0),
        (40.0, 0.15, 50.0),
        (50.0, 0.14, 85.0),
        (60.0, 0.13, 130.0),
        (80.0, 0.13, 230.0),
        (100.0, 0.12, 370.0),
        (120.0, 0.12, 540.0),
    ];
    for ((v, design), (speed, f, printed)) in rows.into_iter().zip(radii) {
        assert_eq!(v, speed);
        let model = min_radius(v, 0.09, f);
        assert!((model - printed).abs() < 5.0, "{v} km/h: {model}");
        assert_eq!(f > design, v > 60.0, "{v} km/h: {f}");
        assert!((0.0..0.021).contains(&(f - design)), "{v} km/h: {f}");
    }
}

/// Sudáfrica: el «Red Book» de 2000, Table 7.12, p. 14. Los radios de la misma
/// tabla salen con esa f, redondeados a los 5 m de arriba, como dice la página.
/// Tres van al múltiplo más cercano, hasta 0,8 m por debajo.
#[test]
fn red_book_2000_is_its_table_7_12() {
    // (km/h, f, radios impresos en m, del menor al mayor peralte): a 100 y
    // 120 km/h, la tabla no da los del −2 ni los del 0 %.
    let rows: [(f64, f64, &[f64]); 8] = [
        (30.0, 0.19, &[45.0, 40.0, 35.0, 30.0, 30.0, 30.0]),
        (40.0, 0.18, &[80.0, 70.0, 65.0, 60.0, 55.0, 50.0]),
        (50.0, 0.17, &[135.0, 115.0, 105.0, 95.0, 85.0, 80.0]),
        (60.0, 0.16, &[205.0, 180.0, 160.0, 145.0, 130.0, 120.0]),
        (70.0, 0.15, &[300.0, 260.0, 230.0, 205.0, 185.0, 170.0]),
        (80.0, 0.14, &[420.0, 360.0, 315.0, 280.0, 255.0, 230.0]),
        (100.0, 0.13, &[525.0, 465.0, 415.0, 375.0]),
        (120.0, 0.11, &[875.0, 760.0, 670.0, 600.0]),
    ];
    assert_eq!(
        Standard::ZaRedBook2000.table(),
        &rows.map(|(v, f, _)| (v, f))
    );
    // No imprime 90 ni 110 km/h: ahí va el punto medio de las dos filas vecinas.
    for (v, f) in [(90.0, 0.135), (110.0, 0.12)] {
        let (between, beyond) = table_friction(Standard::ZaRedBook2000, v);
        assert!(
            (between - f).abs() < 1e-12 && !beyond,
            "{v} km/h: {between}"
        );
    }
    let slopes = [-0.02, 0.0, 0.02, 0.04, 0.06, 0.08];
    let mut below = Vec::new();
    for (v, f, radii) in rows {
        for (&r, &e) in radii.iter().zip(&slopes[slopes.len() - radii.len()..]) {
            let model = min_radius(v, e, f);
            if r == (model / 5.0).ceil() * 5.0 {
                continue;
            }
            assert!((0.0..0.85).contains(&(model - r)), "{v} km/h, {e}: {model}");
            below.push((v, e));
        }
    }
    assert_eq!(below, [(30.0, 0.04), (50.0, 0.0), (50.0, 0.06)]);
}

/// Israel: hasta 50 km/h, la tabla 4.4 de las directrices de calles urbanas de
/// 2020, p. 102, y desde 60 km/h, la tabla 5.1 de las de carreteras interurbanas
/// de 2018, p. 5-3. Los radios mínimos que imprimen las dos salen con esa f, a
/// menos de 5 m. La urbana calcula a 80 km/h los de su columna de 70 km/h (p.
/// 101), con 0,13, la f que la interurbana da a las dos velocidades. El tomo de
/// los enlaces de las interurbanas (octubre de 2018, tabla 5.5, p. 5-15) da para
/// los ramales una sola fila, de 30 a 100 km/h: los mismos valores y, a 40 km/h,
/// el que sale al interpolar.
#[test]
fn hanchayot_2020_is_its_two_tables() {
    let table = Standard::IlHanchayot2020.table();
    let rows = [
        (30.0, 0.195),
        (50.0, 0.17),
        (60.0, 0.16),
        (70.0, 0.13),
        (80.0, 0.13),
        (90.0, 0.11),
        (100.0, 0.10),
        (110.0, 0.09),
        (120.0, 0.09),
    ];
    assert_eq!(table, &rows);
    // (km/h de cálculo, peralte, radio impreso en m).
    let radii = [
        // Tabla 4.4, con un 5 y un 12 %.
        (30.0, 0.05, 30.0),
        (50.0, 0.05, 90.0),
        (80.0, 0.05, 280.0),
        (80.0, 0.12, 200.0),
        // Tabla 5.1, con el peralte máximo de cada velocidad.
        (60.0, 0.10, 110.0),
        (70.0, 0.10, 170.0),
        (80.0, 0.10, 220.0),
        (90.0, 0.08, 340.0),
        (100.0, 0.08, 440.0),
        (110.0, 0.08, 565.0),
        (120.0, 0.08, 670.0),
    ];
    for (v, e, printed) in radii {
        let f = rows.iter().find(|row| row.0 == v).unwrap().1;
        let model = min_radius(v, e, f);
        assert!((model - printed).abs() < 5.0, "{v} km/h, {e}: {model}");
    }
    // (km/h, f, peralte, radio impreso en m) de los ramales.
    let ramps = [
        (30.0, 0.195, 0.10, 25.0),
        (40.0, 0.1825, 0.10, 45.0),
        (50.0, 0.17, 0.10, 75.0),
        (60.0, 0.16, 0.10, 110.0),
        (70.0, 0.13, 0.10, 170.0),
        (80.0, 0.13, 0.10, 220.0),
        (90.0, 0.11, 0.08, 340.0),
        (100.0, 0.10, 0.08, 440.0),
    ];
    for (v, f, e, printed) in ramps {
        let (model, over) = table_friction(Standard::IlHanchayot2020, v);
        assert!(close(model, f) && !over, "{v} km/h: {model}");
        assert!((min_radius(v, e, f) - printed).abs() < 5.0, "{v} km/h");
    }
}

/// Indonesia: la PDGJ de 2021, Tabel 5-18, p. 96. Los radios mínimos de la misma
/// tabla, con el 4, el 6 y el 8 % de peralte, salen con esa f a 2,5 m o menos.
#[test]
fn pdgj_2021_is_its_table_5_18() {
    // (km/h, f, radios impresos en m con un 4, 6 y 8 % de peralte): a 110 km/h y
    // más, la tabla no admite el 4 %.
    let rows: [(f64, f64, &[f64]); 11] = [
        (20.0, 0.18, &[15.0, 15.0, 10.0]),
        (30.0, 0.17, &[35.0, 30.0, 30.0]),
        (40.0, 0.17, &[60.0, 55.0, 50.0]),
        (50.0, 0.16, &[100.0, 90.0, 80.0]),
        (60.0, 0.15, &[150.0, 135.0, 125.0]),
        (70.0, 0.14, &[215.0, 195.0, 175.0]),
        (80.0, 0.14, &[280.0, 250.0, 230.0]),
        (90.0, 0.13, &[375.0, 335.0, 305.0]),
        (100.0, 0.12, &[490.0, 435.0, 395.0]),
        (110.0, 0.11, &[560.0, 500.0]),
        (120.0, 0.09, &[755.0, 665.0]),
    ];
    assert_eq!(Standard::IdPdgj2021.table(), &rows.map(|(v, f, _)| (v, f)));
    for (v, f, radii) in rows {
        let slopes = [0.04, 0.06, 0.08];
        for (&r, e) in radii.iter().zip(&slopes[3 - radii.len()..]) {
            let model = min_radius(v, *e, f);
            assert!((model - r).abs() <= 2.5, "{v} km/h, {e}: {model} / {r}");
        }
    }
}

/// Las tablas de Japón y de Corea son de comodidad, la de Ghana repite la
/// japonesa y la de China da a velocidad de maniobra la misma f que la de
/// Corea: dan la menor velocidad de todas. En una curva de 15 m sin peralte,
/// 16,9 km/h con la japonesa y la de Ghana, y 17,5 km/h con la coreana y
/// la china; las demás van de 18,0 km/h con la
/// DG-2018, la LO 30/2013, la BC MoTI 2019 y la RGDM 2011 a 24,7 km/h con la
/// SCT.
#[test]
fn japan_ghana_korea_and_china_give_the_lowest_speed_at_manoeuvring_radii() {
    let at = |standard| curve_speed(15.0, 0.0, None, standard);
    assert!((at(Standard::JpKozorei) - (127.0 * 15.0 * 0.15_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::KrGujo) - (127.0 * 15.0 * 0.16_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::PeDg2018) - (127.0 * 15.0 * 0.17_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::Es31Ic) - (127.0 * 15.0 * 0.180_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::BrDner1999) - (127.0 * 15.0 * 0.20_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::AuMrwa2026) - (127.0 * 15.0 * 0.24_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::AuAustroads2026) - (127.0 * 15.0 * 0.30_f64).sqrt()).abs() < 1e-6);
    assert!((16.85..16.95).contains(&at(Standard::JpKozorei)));
    assert!((at(Standard::GhRdg2023) - at(Standard::JpKozorei)).abs() < 1e-6);
    assert!((17.4..17.5).contains(&at(Standard::KrGujo)));
    assert!((at(Standard::CnCjj37) - at(Standard::KrGujo)).abs() < 1e-6);
    assert!((17.95..18.05).contains(&at(Standard::PeDg2018)));
    assert!((at(Standard::FiLo30) - at(Standard::PeDg2018)).abs() < 1e-6);
    assert!((at(Standard::CaBcMoti2019) - at(Standard::PeDg2018)).abs() < 1e-6);
    assert!((at(Standard::TzRgdm2011) - at(Standard::PeDg2018)).abs() < 1e-6);
    assert!((18.1..18.2).contains(&at(Standard::PlWrd24)));
    assert!((18.45..18.55).contains(&at(Standard::Es31Ic)));
    assert!((at(Standard::TwMotc2026) - at(Standard::Es31Ic)).abs() < 1e-6);
    assert!((19.45..19.55).contains(&at(Standard::BrDner1999)));
    assert!((19.95..20.05).contains(&at(Standard::DkVejregler2023)));
    assert!((at(Standard::KeRdm2025) - at(Standard::DkVejregler2023)).abs() < 1e-6);
    assert!((20.2..20.3).contains(&at(Standard::PyMopc2019)));
    assert!((20.7..20.8).contains(&at(Standard::NoV120)));
    assert!((20.85..20.95).contains(&at(Standard::SeVgu2024)));
    assert!((21.35..21.45).contains(&at(Standard::AuMrwa2026)));
    assert!((23.0..23.2).contains(&at(Standard::MxNom004)));
    assert!((23.85..23.95).contains(&at(Standard::AuAustroads2026)));
    assert!((24.6..24.8).contains(&at(Standard::MxSct2018)));
    for standard in Standard::ALL {
        if !matches!(
            standard,
            Standard::JpKozorei | Standard::GhRdg2023 | Standard::KrGujo | Standard::CnCjj37
        ) {
            assert!((17.95..24.8).contains(&at(standard)), "{standard:?}");
        }
    }
    assert!(at(Standard::JpKozorei) < at(Standard::KrGujo));
}

#[test]
fn below_its_table_the_first_row_rules() {
    assert_eq!(table_friction(Standard::FrSetra2006, 30.0), (0.199, false));
    assert_eq!(table_friction(Standard::JpKozorei, 10.0), (0.15, false));
    assert_eq!(table_friction(Standard::KrGujo, 5.0), (0.16, false));
    assert_eq!(table_friction(Standard::Es31Ic, 5.0), (0.180, false));
    assert_eq!(table_friction(Standard::Aashto, 10.0), (0.40, false));
    assert_eq!(table_friction(Standard::Mop, 5.0), (0.310, false));
    assert_eq!(table_friction(Standard::ItExtraurban, 25.0), (0.21, false));
    assert_eq!(table_friction(Standard::ItUrban, 10.0), (0.22, false));
    assert_eq!(table_friction(Standard::CnCjj37, 10.0), (0.16, false));
    assert_eq!(table_friction(Standard::MxNom004, 15.0), (0.280, false));
    assert_eq!(table_friction(Standard::MxSct2018, 10.0), (0.32, false));
    assert_eq!(table_friction(Standard::PeDg2018, 20.0), (0.17, false));
    assert_eq!(table_friction(Standard::BrDner1999, 20.0), (0.20, false));
    assert_eq!(table_friction(Standard::AuMrwa2026, 20.0), (0.24, false));
    assert_eq!(
        table_friction(Standard::AuAustroads2026, 30.0),
        (0.30, false)
    );
    assert_eq!(table_friction(Standard::SeVgu2024, 5.0), (0.254, false));
    assert_eq!(table_friction(Standard::FiLo30, 20.0), (0.17, false));
    assert_eq!(table_friction(Standard::PlWrd24, 20.0), (0.173, false));
    assert_eq!(table_friction(Standard::NoV120, 30.0), (0.226, false));
    assert_eq!(table_friction(Standard::TwMotc2026, 10.0), (0.180, false));
    assert_eq!(
        table_friction(Standard::DkVejregler2023, 20.0),
        (0.210, false)
    );
    assert_eq!(table_friction(Standard::CaBcMoti2019, 30.0), (0.17, false));
    assert_eq!(table_friction(Standard::KeRdm2025, 20.0), (0.21, false));
    assert_eq!(table_friction(Standard::PyMopc2019, 20.0), (0.215, false));
}

#[test]
fn above_its_table_the_last_row_rules_and_says_so() {
    assert_eq!(table_friction(Standard::Aashto, 150.0), (0.08, true));
    assert_eq!(table_friction(Standard::Es31Ic, 141.0), (0.069, true));
    assert_eq!(table_friction(Standard::FrSetra2006, 140.0), (0.105, true));
    assert_eq!(table_friction(Standard::JpKozorei, 130.0), (0.10, true));
    assert_eq!(table_friction(Standard::KrGujo, 121.0), (0.10, true));
    assert_eq!(table_friction(Standard::Mop, 120.0), (0.105, true));
    assert_eq!(table_friction(Standard::ItExtraurban, 150.0), (0.09, true));
    assert_eq!(table_friction(Standard::ItUrban, 100.0), (0.16, true));
    assert_eq!(table_friction(Standard::CnCjj37, 120.0), (0.14, true));
    assert_eq!(table_friction(Standard::MxNom004, 90.0), (0.140, true));
    assert_eq!(table_friction(Standard::MxSct2018, 80.0), (0.15, true));
    assert_eq!(table_friction(Standard::PeDg2018, 140.0), (0.08, true));
    assert_eq!(table_friction(Standard::BrDner1999, 130.0), (0.11, true));
    assert_eq!(table_friction(Standard::AuMrwa2026, 120.0), (0.12, true));
    assert_eq!(
        table_friction(Standard::AuAustroads2026, 140.0),
        (0.11, true)
    );
    assert_eq!(table_friction(Standard::SeVgu2024, 140.0), (0.080, true));
    assert_eq!(table_friction(Standard::FiLo30, 130.0), (0.06, true));
    assert_eq!(table_friction(Standard::PlWrd24, 90.0), (0.080, true));
    assert_eq!(table_friction(Standard::NoV120, 120.0), (0.072, true));
    assert_eq!(table_friction(Standard::TwMotc2026, 130.0), (0.100, true));
    assert_eq!(
        table_friction(Standard::DkVejregler2023, 140.0),
        (0.080, true)
    );
    assert_eq!(table_friction(Standard::CaBcMoti2019, 140.0), (0.08, true));
    assert_eq!(table_friction(Standard::KeRdm2025, 130.0), (0.09, true));
    assert_eq!(table_friction(Standard::PyMopc2019, 130.0), (0.087, true));
}

/// La velocidad en una curva con la fricción de la tabla se busca por
/// bisección: hace falta que f no suba con la velocidad. Baja, salvo en los
/// tramos llanos de las que la publican igual en varias velocidades; ninguna
/// sube, y cada una baja en total.
#[test]
fn every_table_rises_in_speed_and_never_rises_in_friction() {
    for standard in Standard::ALL {
        let table = standard.table();
        assert!(table.len() >= 2, "{standard:?}");
        for pair in table.windows(2) {
            assert!(
                pair[0].0 < pair[1].0 && pair[0].1 >= pair[1].1,
                "{standard:?}: {pair:?}"
            );
        }
        assert!(table[0].1 > table[table.len() - 1].1, "{standard:?}");
        assert_eq!(standard.highest(), table[0].1);
    }
}

/// En cada fila, su f; entre dos filas, la recta que las une.
#[test]
fn every_table_reads_its_rows_and_the_line_between_them() {
    for standard in Standard::ALL {
        let table = standard.table();
        for &(v, f) in table {
            let (at, over) = table_friction(standard, v);
            assert!(close(at, f) && !over, "{standard:?}, {v} km/h: {at}");
        }
        for pair in table.windows(2) {
            let ((v0, f0), (v1, f1)) = (pair[0], pair[1]);
            let (mid, over) = table_friction(standard, (v0 + v1) / 2.0);
            assert!(
                close(mid, (f0 + f1) / 2.0) && !over,
                "{standard:?}: {pair:?}"
            );
        }
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Saved {
    standard: Standard,
}

#[test]
fn each_standard_is_saved_by_its_id() {
    for standard in Standard::ALL {
        assert_eq!(Standard::from_id(standard.id()), Some(standard));
        let text = toml::to_string(&Saved { standard }).unwrap();
        assert_eq!(text.trim(), format!("standard = \"{}\"", standard.id()));
        assert_eq!(toml::from_str::<Saved>(&text).unwrap(), Saved { standard });
    }
    assert_eq!(Standard::from_id("otra"), None);
    assert_eq!(Standard::default(), Standard::Mop);
}

/// Las normas de antes de Italia, Japón y Corea se guardan y se leen como
/// antes: el mismo id, el mismo lugar en la lista y la misma de por defecto.
/// Las nuevas van al final: primero las de Italia, luego las de Japón y de
/// Corea, luego las de China y de México, luego la del Perú y la de Brasil,
/// luego las dos de Australia, la de Australia Occidental y la de Austroads,
/// luego las de Suecia, Finlandia y Polonia, luego las de Noruega y Taiwán,
/// luego las de Dinamarca, Columbia Británica, Kenia y el Paraguay, y luego las
/// de los demás países, en el orden en que llegaron.
#[test]
fn the_standards_saved_before_italy_japan_and_korea_read_as_they_did() {
    for (id, standard) in [
        ("mop", Standard::Mop),
        ("aashto", Standard::Aashto),
        ("3.1-ic", Standard::Es31Ic),
        ("setra-2006", Standard::FrSetra2006),
    ] {
        assert_eq!(Standard::from_id(id), Some(standard));
        let saved: Saved = toml::from_str(&format!("standard = \"{id}\"")).unwrap();
        assert_eq!(saved, Saved { standard });
    }
    assert_eq!(
        Standard::ALL[..4],
        [
            Standard::Mop,
            Standard::Aashto,
            Standard::Es31Ic,
            Standard::FrSetra2006
        ]
    );
    assert_eq!(
        Standard::ALL[4..8],
        [
            Standard::ItExtraurban,
            Standard::ItUrban,
            Standard::JpKozorei,
            Standard::KrGujo
        ]
    );
    assert_eq!(
        Standard::ALL[8..11],
        [Standard::CnCjj37, Standard::MxNom004, Standard::MxSct2018]
    );
    assert_eq!(
        Standard::ALL[11..13],
        [Standard::PeDg2018, Standard::BrDner1999]
    );
    assert_eq!(
        Standard::ALL[13..15],
        [Standard::AuMrwa2026, Standard::AuAustroads2026]
    );
    assert_eq!(
        Standard::ALL[15..18],
        [Standard::SeVgu2024, Standard::FiLo30, Standard::PlWrd24]
    );
    assert_eq!(
        Standard::ALL[18..20],
        [Standard::NoV120, Standard::TwMotc2026]
    );
    assert_eq!(
        Standard::ALL[20..],
        [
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
            Standard::SsMrb2013
        ]
    );
    assert_eq!(Standard::ItExtraurban.id(), "dm-2001-extraurbane");
    assert_eq!(Standard::ItUrban.id(), "dm-2001-urbane");
    assert_eq!(Standard::JpKozorei.id(), "kozorei-2021");
    assert_eq!(Standard::KrGujo.id(), "gujo-2021");
    assert_eq!(Standard::CnCjj37.id(), "cjj-37-2012");
    assert_eq!(Standard::MxNom004.id(), "nom-004-sedatu-2023");
    assert_eq!(Standard::MxSct2018.id(), "sct-2018");
    assert_eq!(Standard::PeDg2018.id(), "dg-2018");
    assert_eq!(Standard::BrDner1999.id(), "dner-1999");
    assert_eq!(Standard::AuMrwa2026.id(), "mrwa-2026");
    assert_eq!(Standard::AuAustroads2026.id(), "austroads-2026");
    assert_eq!(Standard::SeVgu2024.id(), "vgu-2024");
    assert_eq!(Standard::FiLo30.id(), "lo-30-2013");
    assert_eq!(Standard::PlWrd24.id(), "wr-d-24-2");
    assert_eq!(Standard::NoV120.id(), "v120-2022");
    assert_eq!(Standard::TwMotc2026.id(), "motc-2026");
    assert_eq!(Standard::DkVejregler2023.id(), "vejregler-2023");
    assert_eq!(Standard::CaBcMoti2019.id(), "bc-moti-2019");
    assert_eq!(Standard::KeRdm2025.id(), "rdm-1.3-2025");
    assert_eq!(Standard::PyMopc2019.id(), "mopc-2019");
    assert_eq!(Standard::IdPdgj2021.id(), "pdgj-2021");
    assert_eq!(Standard::IlHanchayot2020.id(), "hanchayot-2020");
    assert_eq!(Standard::ZaRedBook2000.id(), "red-book-2000");
    assert_eq!(Standard::GhRdg2023.id(), "rdg-2023");
    assert_eq!(Standard::HnSoptravi1996.id(), "soptravi-1996");
    assert_eq!(Standard::AmHhshn2022.id(), "hhshn-32-01-2022");
    assert_eq!(Standard::MzAne2019.id(), "ane-2019");
    assert_eq!(Standard::UsCaHdm2023.id(), "hdm-2023");
    assert_eq!(Standard::TzRgdm2011.id(), "rgdm-2011");
    assert_eq!(Standard::ZmRda2019.id(), "rda-2019");
    assert_eq!(Standard::MwLvrm2020.id(), "lvrm-2020");
    assert_eq!(Standard::EtEra2013.id(), "era-2013");
    assert_eq!(Standard::SsMrb2013.id(), "mrb-2013");
}

/// Lo guardado antes de que hubiera normas no dice ninguna: es MOP.
#[test]
fn settings_saved_before_the_standards_read_as_mop() {
    let free: FreeSteer = toml::from_str("speed_kmh = 30.0\nlock_to_lock_s = 6.0").unwrap();
    assert_eq!(free.standard, Standard::Mop);
    assert_eq!(FreeSteer::default().standard, Standard::Mop);
    let speed: SpeedSettings = toml::from_str(
        "max_kmh = 50.0\nstart_kmh = 50.0\naccel_ms2 = 0.47\ndecel_ms2 = 1.4\nsuperelevation = 0.0",
    )
    .unwrap();
    assert_eq!(speed.standard, Standard::Mop);
    assert_eq!(SpeedSettings::default().standard, Standard::Mop);
}

#[test]
fn the_speed_radius_takes_the_friction_of_its_standard() {
    let radius = |standard| {
        FreeSteer {
            speed_kmh: 60.0,
            standard,
            ..FreeSteer::default()
        }
        .speed_radius()
    };
    assert!(close(radius(Standard::Mop), 3600.0 / (127.0 * 0.170)));
    assert!(close(radius(Standard::Aashto), 3600.0 / (127.0 * 0.17)));
    assert!(close(radius(Standard::Es31Ic), 3600.0 / (127.0 * 0.151)));
    // Una fricción fijada no mira la tabla.
    let fixed = FreeSteer {
        speed_kmh: 60.0,
        friction: Some(0.2),
        standard: Standard::Es31Ic,
        ..FreeSteer::default()
    };
    assert!(close(fixed.speed_radius(), 3600.0 / (127.0 * 0.2)));
}

#[test]
fn the_curve_speed_is_the_fixed_point_of_its_standard() {
    for standard in Standard::ALL {
        for r in [10.0, 40.0, 120.0, 400.0, 2000.0] {
            let v = curve_speed(r, 0.02, None, standard);
            let back = (127.0 * r * (0.02 + table_friction(standard, v).0)).sqrt();
            assert!(
                (v - back).abs() < 1e-6,
                "{standard:?}, R {r}: {v} vs {back}"
            );
            assert!(v <= back, "{standard:?}, R {r}: {v} > {back}");
        }
    }
    // Un mismo radio da otra velocidad con otra tabla: a R = 120 m, la
    // 3.1-IC, de menos fricción, da menos velocidad que el MOP.
    let at = |standard| curve_speed(120.0, 0.0, None, standard);
    assert!(at(Standard::Es31Ic) < at(Standard::Mop));
}

/// Con la fricción de la tabla, que no baja al bajar la velocidad, un perfil
/// no recorre ninguna curva solo si el peralte y la mayor fricción de la
/// tabla, la de su primera fila, no suman más que cero: un contraperalte
/// que la menor fricción no compensa solo baja la velocidad en las curvas.
#[test]
fn a_profile_checks_the_highest_friction_of_its_standard() {
    let problem = |superelevation, standard| {
        SpeedSettings {
            superelevation,
            standard,
            ..SpeedSettings::default()
        }
        .problem()
    };
    for standard in Standard::ALL {
        assert_eq!(problem(-0.07, standard), None, "{standard:?}");
        assert_eq!(problem(-0.10, standard), None, "{standard:?}");
    }
    assert_eq!(problem(-0.18, Standard::Es31Ic), Some(NO_CURVE));
    assert_eq!(problem(-0.31, Standard::Mop), Some(NO_CURVE));
    assert_eq!(problem(-0.31, Standard::Aashto), None);
}
