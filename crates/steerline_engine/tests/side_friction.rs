//! Las tablas de fricción lateral de cada norma, y que los ajustes de una
//! simulación y de un perfil usen la de su norma.

use serde::{Deserialize, Serialize};
use steerline_engine::free::FreeSteer;
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::speed::{curve_speed, SpeedSettings, NO_CURVE};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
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

/// Las tablas de Japón y de Corea son de comodidad: a velocidad de
/// maniobra dan la menor velocidad de todas. En una curva de 15 m sin
/// peralte, 16,9 km/h con la japonesa y 17,5 km/h con la coreana, frente a
/// 18,5 km/h con la 3.1-IC y unos 24 km/h con AASHTO y el MOP.
#[test]
fn japan_and_korea_give_the_lowest_speed_at_manoeuvring_radii() {
    let at = |standard| curve_speed(15.0, 0.0, None, standard);
    assert!((at(Standard::JpKozorei) - (127.0 * 15.0 * 0.15_f64).sqrt()).abs() < 1e-6);
    assert!((at(Standard::KrGujo) - (127.0 * 15.0 * 0.16_f64).sqrt()).abs() < 1e-6);
    assert!((16.85..16.95).contains(&at(Standard::JpKozorei)));
    assert!((17.4..17.5).contains(&at(Standard::KrGujo)));
    for standard in Standard::ALL {
        if !matches!(standard, Standard::JpKozorei | Standard::KrGujo) {
            assert!(at(standard) > at(Standard::KrGujo), "{standard:?}");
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
}

/// La velocidad en una curva con la fricción de la tabla se busca por
/// bisección: hace falta que f no suba con la velocidad. Baja, salvo en los
/// tramos llanos de las tablas de Japón y de Corea, que la publican igual en
/// varias velocidades; ninguna sube, y cada una baja en total.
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
/// Las nuevas van al final: primero las de Italia y luego las de Japón y de
/// Corea.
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
        Standard::ALL[4..],
        [
            Standard::ItExtraurban,
            Standard::ItUrban,
            Standard::JpKozorei,
            Standard::KrGujo
        ]
    );
    assert_eq!(Standard::ItExtraurban.id(), "dm-2001-extraurbane");
    assert_eq!(Standard::ItUrban.id(), "dm-2001-urbane");
    assert_eq!(Standard::JpKozorei.id(), "kozorei-2021");
    assert_eq!(Standard::KrGujo.id(), "gujo-2021");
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
