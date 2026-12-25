//! Tiempo de tope a tope del volante de cada vehículo, con su fuente: el
//! del fabricante, el de su clase en una guía oficial o, en los vehículos de
//! diseño de las normas, la norma (Austroads AP-G34-23, §3.5), salvo los
//! camiones y buses de la VGU sueca y los vehículos tipo daneses, cuyas
//! normas dan el suyo. Los demás no tienen un tiempo publicado.
//! También lo da la guía del doble de Ontario.
//! También lo da la guía de los de Islandia.
//! También dan el de cada uno las láminas de la norma irlandesa.
//! Las del HDM de California dan 6 s a los cinco suyos.

use steerline_engine::library::{builtin, origin};
use steerline_engine::lock_to_lock::{for_vehicle, Basis, STANDARD};
use steerline_engine::side_view::straight_length;
use steerline_engine::{Source, Variant, Vehicle};

fn vehicle(id: &str) -> Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id} no está en la biblioteca"))
}

/// Los vehículos de diseño de las normas de la biblioteca.
fn is_design(v: &Vehicle) -> bool {
    [
        "(AASHTO)",
        "(REDEVU)",
        "(DG-2018)",
        "(3.1-IC)",
        "(Kozorei)",
        "(Gujo Gyuchik)",
        "(JTG D20)",
        "(SCT)",
        "(DNIT)",
        "(Austroads)",
        "(RTS 18)",
        "(VGU)",
        "(Väylävirasto)",
        "(WR-D-31-1)",
        "(N100)",
        "(MOTC)",
        "(Vejregler)",
        "(BC MoTI)",
        "(TPDM)",
        "(RDM 1.3)",
        "(PDGJ)",
        "(DN-GEO-03060)",
        "(LVC)",
        "(Hanchayot)",
        "(Red Book 2000)",
        "(Metodika 2015)",
        "(SSC)",
        "(Veghönnunarreglur)",
        "(RDG)",
        "(SOPTRAVI)",
        "(HC)",
        "(HHShN 32-01)",
        "(ANE)",
        "(HBN V.2.3-555)",
        "(HDM)",
        "(HGDG)",
        "(MTO)",
        "(RGDM)",
        "(RDA)",
        "(FMW)",
        "(LVRM)",
        "(RDM Laos)",
        "(R 36-01)",
        "(ERA)",
        "(URDM)",
        "(SLRA)",
        "(MPW)",
        "(MRB)",
        "(CROW)",
    ]
    .iter()
    .any(|norm| v.name.ends_with(norm))
}

/// Los camiones y buses de la VGU sueca, a los que ella da su tiempo: 7,4 s a
/// los rígidos y 7 s a los articulados.
const VGU: [(&str, f64); 15] = [
    ("se-vgu-minibus", 7.4),
    ("se-vgu-camion-cisterna", 7.4),
    ("se-vgu-camion-pesado", 7.4),
    ("se-vgu-bus-urbano", 7.4),
    ("se-vgu-bus-largo", 7.4),
    ("se-vgu-bus-3-ejes", 7.4),
    ("se-vgu-bus-3-ejes-direccional", 7.4),
    ("se-vgu-bomberos-escala", 7.4),
    ("se-vgu-quitanieves", 7.4),
    ("se-vgu-bus-articulado", 7.0),
    ("se-vgu-semirremolque", 7.0),
    ("se-vgu-camion-forestal", 7.0),
    ("se-vgu-tren-modular-25", 7.0),
    ("se-vgu-tren-modular-34", 7.0),
    ("se-vgu-cama-baja", 7.0),
];

/// Los vehículos de la biblioteca sin un tiempo publicado: los camiones
/// mineros, las máquinas sin dato del fabricante, las motos, la bicicleta y
/// el triciclo, y los que no caben, por su tipo o por su largo, en las
/// clases de las láminas de Auckland Transport.
const WITHOUT_A_TIME: [&str; 48] = [
    "ficha-camion-hino-300-616-tolva-2525",
    "ficha-camion-hino-300-717-tolva",
    "ficha-tracto-hino-ss-2848",
    "ficha-camabaja-tracto-fontaine-55t",
    "ficha-bus-fuso-rosa-swb-22",
    "ficha-bus-fuso-rosa-lwb-standard",
    "ficha-bus-marcopolo-paradiso-1800dd",
    "yutong-e9",
    // Buses más cortos que el bus rígido más corto de las láminas (11,3 m).
    "ficha-bus-alexander-dennis-enviro400ev-londres",
    "ficha-bus-alexander-dennis-enviro400ev",
    "ficha-bus-alexander-dennis-enviro200-108",
    "ficha-bus-alexander-dennis-enviro200-89",
    "ficha-bus-menarini-citymood-10",
    "ficha-bus-mercedes-benz-citaro-k",
    "ficha-bus-wrightbus-streetdeck-106",
    "ficha-bus-wrightbus-new-routemaster",
    // Los buses japoneses: todos más cortos que el bus más corto de las
    // láminas (11,3 m).
    "ficha-bus-isuzu-erga-lv290n5",
    "ficha-bus-isuzu-erga-lv290q5",
    "ficha-bus-isuzu-erga-mio-lr290j6",
    "ficha-bus-isuzu-erga-ev-lv828l1",
    "ficha-bus-toyota-sora-yv828la",
    "ficha-bus-fuso-aero-star-mp38fkfw",
    "ficha-bus-fuso-aero-star-mp38fmfw",
    "ficha-bomberos-unimog-u5023-varus",
    "ficha-pickup-ford-f150-xl-2024",
    "ficha-pickup-toyota-hilux-hl3",
    "ficha-furgon-iveco-daily-42s-4100-2026",
    "ficha-ambulancia-sprinter-419",
    "ficha-minero-cat-777-05",
    "ficha-minero-cat-798-ac",
    "ficha-cargador-cat-950gc",
    "ficha-minero-epiroc-st14",
    "ficha-motoniveladora-cat-140",
    "ficha-grua-tadano-gr-500exl",
    "ficha-portuario-kalmar-drg450",
    "ficha-retroexcavadora-case-580n-s2",
    "ficha-retroexcavadora-deere-310sl",
    "ficha-manipulador-manitou-mt-625-h",
    "ficha-horquilla-linde-h25d",
    "ficha-barredora-schmidt-swingo-200",
    "ficha-rodillo-dynapac-cc1400-vi",
    "ficha-minicargador-bobcat-s650",
    "ficha-excavadora-cat-320",
    "ficha-moto-honda-crf250l",
    "ficha-moto-honda-pcx160",
    "ficha-moto-yamaha-mt03",
    "ficha-bicicleta",
    "ficha-triciclo-honda-gyro-canopy",
];

/// Cada tiempo de un vehículo de la biblioteca tiene su fuente, y solo los
/// de diseño de las normas toman la norma. Sin tiempo quedan solo los
/// vehículos sin un valor publicado. Sin remolques, uno de diseño sigue en
/// la norma; los camiones articulados de la VGU pasan al tiempo de los
/// rígidos (`a_truck_of_the_vgu_alone_takes_the_time_of_the_rigid_ones`).
#[test]
fn every_library_time_has_a_source_and_only_unpublished_vehicles_have_none() {
    let mut without = Vec::new();
    for v in builtin() {
        let time = for_vehicle(&v);
        if let (Some(alone), true) = (v.without_trailers(), is_design(&v)) {
            if VGU.iter().all(|&(id, _)| id != v.id) {
                assert_eq!(for_vehicle(&alone), time, "{}", alone.id);
            }
        }
        let Some(t) = time else {
            without.push(v.id.clone());
            continue;
        };
        assert!(t.seconds.is_finite() && t.seconds > 0.0, "{}", v.id);
        assert!(!t.document.trim().is_empty(), "{}", v.id);
        assert!(!t.locator.trim().is_empty(), "{}", v.id);
        if t.basis == Basis::Standard {
            assert!(is_design(&v), "{} toma la norma sin ser de diseño", v.id);
        }
    }
    let mut expected = WITHOUT_A_TIME.map(String::from).to_vec();
    without.sort();
    expected.sort();
    assert_eq!(without, expected);
}

/// Los vehículos de diseño de Austroads, y los de las normas que no dan un tiempo
/// para los suyos, toman la norma: los 6 s de la AP-G34-23, §3.5. De la VGU, solo los
/// autos y el tractor agrícola: sus camiones y buses, el de ella, y los vehículos tipo
/// daneses, el de la guía de los suyos.
/// El doble de Ontario, el de la suya.
/// Los de Islandia, el de la suya.
/// Los de Irlanda, el de su lámina.
/// Los de California, también.
#[test]
fn design_vehicles_take_the_standard() {
    let design: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(is_design)
        .filter(|v| {
            VGU.iter().all(|&(id, _)| id != v.id)
                && !v.id.starts_with("dk-vr-")
                && v.id != "ca-on-mto-doble-lcv"
                && !v.id.starts_with("us-ca-hdm-")
                && !v.id.starts_with("is-vhr-")
                && !v.id.starts_with("ie-dngeo-")
        })
        .collect();
    assert!(!design.is_empty());
    for v in &design {
        let t = for_vehicle(v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
        assert_eq!((t.seconds, t.basis), (6.0, Basis::Standard), "{}", v.id);
        assert!(t.document.starts_with("Austroads"), "{}", t.document);
        assert!(t.document.contains("AP-G34-23"), "{}", t.document);
        assert!(t.locator.contains("§3.5"), "{}", t.locator);
        assert_eq!(t, STANDARD, "{}", v.id);
    }
}

/// La guía danesa de las curvas de giro (Vejregler, diciembre de 2020, p. 15)
/// recomienda 6,0 s de tope a tope para sus vehículos tipo: los toman los 13,
/// también sin sus remolques.
#[test]
fn the_danish_vehicles_take_the_time_of_their_guide() {
    let danish: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(|v| v.id.starts_with("dk-vr-"))
        .collect();
    assert_eq!(danish.len(), 13);
    for v in danish {
        let t = for_vehicle(&v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
        assert_eq!((t.seconds, t.basis), (6.0, Basis::Class), "{}", v.id);
        assert!(t.document.contains("arealbehovskurver"), "{}", t.document);
        assert!(t.locator.contains("p. 15"), "{}", t.locator);
        if let Some(alone) = v.without_trailers() {
            assert_eq!(for_vehicle(&alone), Some(t), "{}", alone.id);
        }
    }
}

/// Las láminas de la norma irlandesa (DN-GEO-03060, Appendix A, pp. 170 y 171)
/// dan el tiempo de tope a tope de cada vehículo («Lock to Lock Time»): 3 s los
/// dos conjuntos, 4 s el automóvil y el bus, y 6 s el camión y el bus articulado.
/// El tracto y el camión de los conjuntos, sin su remolque, conservan el suyo.
#[test]
fn the_irish_vehicles_take_the_times_of_their_sheets() {
    let times = [
        ("ie-dngeo-automovil", 4.0),
        ("ie-dngeo-bus", 4.0),
        ("ie-dngeo-bus-articulado", 6.0),
        ("ie-dngeo-camion", 6.0),
        ("ie-dngeo-semirremolque", 3.0),
        ("ie-dngeo-camion-remolque", 3.0),
    ];
    for (id, seconds) in times {
        let v = vehicle(id);
        let t = for_vehicle(&v).unwrap_or_else(|| panic!("{id} sin tiempo"));
        assert_eq!((t.seconds, t.basis), (seconds, Basis::Class), "{id}");
        assert!(t.document.contains("DN-GEO-03060"), "{id}: {}", t.document);
        let sheet = format!("«{}»", v.class);
        assert!(t.locator.contains(&sheet), "{id}: {}", t.locator);
        if let Some(alone) = v.without_trailers() {
            assert_eq!(for_vehicle(&alone), Some(t), "{}", alone.id);
        }
    }
    let irish = builtin()
        .into_iter()
        .filter(|v| v.id.starts_with("ie-dngeo-"));
    assert_eq!(irish.count(), times.len());
}

/// La guía de configuración de los vehículos de diseño de Islandia (Vegagerðin,
/// archivo de mayo de 2009, pp. 1 a 9) da 6 s de tope a tope a los nueve: los
/// toman, también sin sus remolques.
#[test]
fn the_icelandic_vehicles_take_the_time_of_their_guide() {
    let icelandic: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(|v| v.id.starts_with("is-vhr-"))
        .collect();
    assert_eq!(icelandic.len(), 9);
    for v in icelandic {
        let t = for_vehicle(&v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
        assert_eq!((t.seconds, t.basis), (6.0, Basis::Class), "{}", v.id);
        assert!(t.document.starts_with("Vegagerdin"), "{}", t.document);
        assert!(t.locator.contains("«6 sec.»"), "{}", t.locator);
        if let Some(alone) = v.without_trailers() {
            assert_eq!(for_vehicle(&alone), Some(t), "{}", alone.id);
        }
    }
}

/// Las láminas del HDM de California (Caltrans, capítulo 400, Figures 404.5A a
/// 404.5G, pp. 400-19 a 400-25) dan 6 s de tope a tope: los toman los cinco
/// vehículos, también los dos tractos sin su semirremolque.
#[test]
fn the_californian_vehicles_take_the_time_of_their_sheets() {
    let californian: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(|v| v.id.starts_with("us-ca-hdm-"))
        .collect();
    assert_eq!(californian.len(), 5);
    for v in californian {
        let t = for_vehicle(&v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
        assert_eq!((t.seconds, t.basis), (6.0, Basis::Class), "{}", v.id);
        assert_eq!(t.document, v.sources[0].document, "{}", v.id);
        assert!(t.locator.contains("«Lock to Lock Time»"), "{}", t.locator);
        if let Some(alone) = v.without_trailers() {
            assert_eq!(for_vehicle(&alone), Some(t), "{}", alone.id);
        }
    }
}

/// La guía de las combinaciones largas de Ontario (MTO, septiembre de 2021, Figure
/// A-1, p. A-1) da 6 s de tope a tope a su doble: los toma, también sin sus
/// remolques. Los demás vehículos de Ontario toman la norma.
#[test]
fn the_ontario_double_takes_the_time_of_its_guide() {
    let v = vehicle("ca-on-mto-doble-lcv");
    let t = for_vehicle(&v).expect("el tiempo de su guía");
    assert_eq!((t.seconds, t.basis), (6.0, Basis::Class));
    assert!(
        t.document.contains("Long Combination Vehicles"),
        "{}",
        t.document
    );
    assert!(t.locator.contains("«6.00 sec.»"), "{}", t.locator);
    assert_eq!(for_vehicle(&v.without_trailers().unwrap()), Some(t));
    let others: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(|o| o.id.starts_with("ca-on-mto-") && o.id != v.id)
        .collect();
    assert_eq!(others.len(), 4);
    for o in others {
        assert_eq!(for_vehicle(&o), Some(STANDARD), "{}", o.id);
    }
}

/// La Tabell 3.4 de la VGU sueca (p. 16 del PDF) da, para los programas de
/// trayectorias, el tiempo de tope a tope de los camiones y buses: 7,4 s en
/// los rígidos y 7 s en los articulados. Son los de recorrer dos veces su
/// giro teórico, 42,5° y 40°, a 11,5° por segundo, redondeados a la décima.
/// Una copia los hereda, como los del fabricante.
#[test]
fn the_trucks_and_buses_of_the_vgu_take_its_times() {
    for (id, seconds) in VGU {
        let v = vehicle(id);
        let t = for_vehicle(&v).unwrap_or_else(|| panic!("{id} sin tiempo"));
        assert_eq!((t.seconds, t.basis), (seconds, Basis::Class), "{id}");
        assert!(t.document.contains("2024:148"), "{id}: {}", t.document);
        assert!(t.locator.contains("Tabell 3.4"), "{id}: {}", t.locator);
        let lock: f64 = if v.units.len() > 1 { 40.0 } else { 42.5 };
        let swept = (2.0 * lock / 11.5 * 10.0).round() / 10.0;
        assert!((swept - seconds).abs() < 1e-9, "{id}: {swept}");
    }
    let swedish: Vec<Vehicle> = builtin()
        .into_iter()
        .filter(|v| v.id.starts_with("se-vgu-"))
        .collect();
    assert_eq!(swedish.len(), VGU.len() + 3);
}

/// Sin sus remolques, un articulado de la VGU es un camión rígido y toma los
/// 7,4 s de los rígidos, el tiempo más largo de los dos; también su copia.
#[test]
fn a_truck_of_the_vgu_alone_takes_the_time_of_the_rigid_ones() {
    let rigid = for_vehicle(&vehicle("se-vgu-camion-pesado"));
    assert_eq!(rigid.map(|t| t.seconds), Some(7.4));
    let mut articulated = 0;
    for (id, seconds) in VGU {
        let Some(alone) = vehicle(id).without_trailers() else {
            continue;
        };
        articulated += 1;
        assert_eq!(seconds, 7.0, "{id}");
        assert_eq!(for_vehicle(&alone), rigid, "{id}");
        let locator = format!("copia de «{}» sin cambios de medidas", alone.id);
        let own = copy(alone, "propio-camion", &locator);
        assert_eq!(for_vehicle(&own), rigid, "copia de {id}");
    }
    assert_eq!(articulated, 6);
}

/// El valor de cada clase de Auckland Transport, para los vehículos que
/// caben en ella por su tipo y su largo: 4 s en autos hasta el del percentil
/// 95 (5,060 m) y en furgones hasta el de reparto (6,363 m); 6 s en camiones
/// rígidos de 8,3 a 12,6 m, buses rígidos de 11,3 a 14,5 m y carros de
/// bomberos de 9,05 a 10,7 m.
#[test]
fn the_class_values_of_auckland_transport() {
    for (id, seconds) in [
        ("ficha-automovil-toyota-aygo-x", 4.0),
        ("ficha-automovil-toyota-corolla-hatch-2023", 4.0),
        ("ficha-automovil-toyota-gt86-2017", 4.0),
        ("ficha-sedan-toyota-camry-2002", 4.0),
        ("ficha-suv-toyota-land-cruiser-48v-2026", 4.0),
        ("ficha-suv-toyota-highlander-2021", 4.0),
        ("ficha-furgon-iveco-daily-42s-3520-2026", 4.0),
        ("ficha-camion-mixer-arocs-3236", 6.0),
        ("ficha-camion-recolector-econic-faun", 6.0),
        ("ficha-bomberos-rosenbauer-l32a-xs", 6.0),
        ("yutong-e12", 6.0),
        ("mercedes-benz-o500u", 6.0),
        ("ficha-bus-mercedes-benz-ecitaro", 6.0),
        ("ficha-bus-irizar-ie-bus-12", 6.0),
        ("ficha-bus-iveco-urbanway-12-gnc", 6.0),
        ("ficha-bus-heuliez-gx-337-elec", 6.0),
        ("ficha-bus-bluebus-12", 6.0),
        ("ficha-bus-alexander-dennis-enviro400-115", 6.0),
        ("ficha-bus-menarini-citymood-12", 6.0),
        ("ficha-bus-menarini-citymood-12e", 6.0),
        ("ficha-bus-irizar-ie-tram-12", 6.0),
        ("ficha-bus-volvo-access-euro-6", 6.0),
        ("ficha-bus-volvo-procity-euro-6", 6.0),
        ("ficha-bus-eletra-basico-piso-baixo", 6.0),
        ("ficha-bus-eletra-basico-piso-alto", 6.0),
        ("ficha-bus-eletra-escolar", 6.0),
        // Buses articulados de la clase «Bus articulado», hasta 19 m.
        ("ficha-bus-mercedes-benz-ecitaro-g", 6.0),
        ("ficha-bus-irizar-ie-tram-18", 6.0),
        ("ficha-bus-iveco-urbanway-18-gnc", 6.0),
        ("ficha-bus-heuliez-gx-437-elec", 6.0),
        ("ficha-bus-volvo-7900-electric-articulated-18", 6.0),
        ("ficha-bus-menarini-citymood-18", 6.0),
    ] {
        let t = for_vehicle(&vehicle(id)).unwrap_or_else(|| panic!("{id} sin tiempo"));
        assert_eq!((t.seconds, t.basis), (seconds, Basis::Class), "{id}");
        assert!(
            t.document.starts_with("Auckland Transport"),
            "{id}: {}",
            t.document
        );
    }
}

/// Sin un valor publicado (ni del fabricante ni de su clase), un vehículo
/// no tiene tiempo: no se supone ninguno.
#[test]
fn vehicles_without_a_published_value_have_no_time() {
    for id in WITHOUT_A_TIME {
        assert_eq!(for_vehicle(&vehicle(id)), None, "{id}");
    }
}

/// `base`, rígido, como un vehículo del usuario de `length` m.
fn of_length(base: &str, length: f64) -> Vehicle {
    let mut v = vehicle(base);
    v.id = "mio".into();
    v.units[0].length = length;
    v
}

/// El valor de una clase rige solo dentro de los largos de sus propias
/// láminas: hasta el auto del percentil 95 y el furgón de reparto, y entre
/// la primera y la última lámina de los camiones rígidos (VT0102 a VT0104),
/// de los buses rígidos (VT0306 a VT0303) y de los carros de bomberos, sin
/// los largos de los conjuntos ni del bus articulado.
#[test]
fn a_class_value_needs_the_length_of_its_sheets() {
    for (base, length, seconds) in [
        ("ficha-automovil-toyota-yaris-2022", 5.060, Some(4.0)),
        ("ficha-automovil-toyota-yaris-2022", 5.070, None),
        ("ficha-furgon-iveco-daily-42s-3520-2026", 6.363, Some(4.0)),
        ("ficha-furgon-iveco-daily-42s-3520-2026", 6.370, None),
        ("ficha-camion-mixer-arocs-3236", 8.290, None),
        ("ficha-camion-mixer-arocs-3236", 8.300, Some(6.0)),
        ("ficha-camion-mixer-arocs-3236", 12.600, Some(6.0)),
        ("ficha-camion-mixer-arocs-3236", 12.610, None),
        ("yutong-e12", 11.290, None),
        ("yutong-e12", 11.300, Some(6.0)),
        ("yutong-e12", 14.500, Some(6.0)),
        ("yutong-e12", 14.510, None),
        ("ficha-bomberos-rosenbauer-l32a-xs", 9.040, None),
        ("ficha-bomberos-rosenbauer-l32a-xs", 9.050, Some(6.0)),
        ("ficha-bomberos-rosenbauer-l32a-xs", 10.700, Some(6.0)),
        ("ficha-bomberos-rosenbauer-l32a-xs", 10.710, None),
    ] {
        let found = for_vehicle(&of_length(base, length)).map(|t| t.seconds);
        assert_eq!(found, seconds, "{base} de {length} m");
    }
}

/// `base`, con remolques, como un vehículo del usuario de clase `class` (o
/// la suya): su última unidad acortada o alargada para que mida `length` m.
fn towing_of_length(base: &str, class: Option<&str>, length: f64) -> Vehicle {
    let full = vehicle(base);
    let mut v = full.clone();
    v.id = "mio".into();
    if let Some(class) = class {
        v.class = class.into();
    }
    let last = v.units.len() - 1;
    v.units[last].length += length - straight_length(&full);
    assert!(
        (straight_length(&v) - length).abs() < 1e-9,
        "{base} de {length} m"
    );
    v
}

/// Un conjunto se juzga con los largos de las láminas de su propio tipo, no
/// con los de otro: un tracto con semirremolque, de 17,9 m (VT0204) a
/// 19,38 m (VT0105); un camión rígido con remolque, de 22,236 m (VT0412) a
/// 23,15 m (VT0411); un bus articulado, el de una sola lámina, hasta 19 m
/// (VT0302). Acortados o alargados a mano.
#[test]
fn a_combination_needs_the_length_of_its_own_sheets() {
    let lowboy = "ficha-camabaja-tracto-fontaine-55t";
    let articulated = "redevu-bus-articulado-clase-c";
    for (base, class, length, seconds) in [
        (lowboy, None, 17.890, None),
        (lowboy, None, 17.900, Some(6.0)),
        (lowboy, None, 19.380, Some(6.0)),
        (lowboy, None, 19.390, None),
        (lowboy, Some("Camión"), 22.230, None),
        (lowboy, Some("Camión"), 22.236, Some(6.0)),
        (lowboy, Some("Camión"), 23.150, Some(6.0)),
        (lowboy, Some("Camión"), 23.160, None),
        (articulated, None, 18.290, Some(6.0)),
        (articulated, None, 19.000, Some(6.0)),
        (articulated, None, 19.010, None),
    ] {
        let v = towing_of_length(base, class, length);
        let found = for_vehicle(&v).map(|t| t.seconds);
        assert_eq!(found, seconds, "{base} ({}) de {length} m", v.class);
    }
}

/// El doble semirremolque tiene una sola lámina, VT0414, de 22,35 m: como el
/// furgón de reparto y el bus articulado, su valor rige hasta el largo de
/// ella, y no el de otro tipo. El WB-20D de AASHTO, de esa clase, sigue en la
/// norma; uno del usuario de esa clase, de hasta 22,35 m, toma los 6 s.
#[test]
fn a_double_semi_trailer_takes_its_sheet_up_to_its_length() {
    let wb20d = vehicle("aashto-wb-20d");
    assert_eq!(wb20d.class, "doble semirremolque");
    assert_eq!(for_vehicle(&wb20d), Some(STANDARD));
    for (length, seconds) in [(22.04, Some(6.0)), (22.350, Some(6.0)), (22.360, None)] {
        let v = towing_of_length("aashto-wb-20d", None, length);
        let found = for_vehicle(&v);
        assert_eq!(found.map(|t| t.seconds), seconds, "{length} m");
        if let Some(t) = found {
            assert_eq!(t.basis, Basis::Class);
            assert!(t.locator.contains("VT0414"), "{}", t.locator);
        }
    }
    let alone = towing_of_length("aashto-wb-20d", None, 22.04)
        .without_trailers()
        .unwrap();
    assert_eq!(for_vehicle(&alone), None);
}

/// Un tracto solo no es un conjunto con semirremolque: sin remolques, la
/// cama baja no tiene tiempo publicado, tampoco con el largo de un camión.
#[test]
fn a_tractor_alone_is_not_a_semi_trailer() {
    let full = towing_of_length("ficha-camabaja-tracto-fontaine-55t", None, 19.0);
    assert!(for_vehicle(&full).is_some());
    let mut alone = full.without_trailers().unwrap();
    assert_eq!(for_vehicle(&alone), None);
    alone.units[0].length = 9.0;
    assert_eq!(for_vehicle(&alone), None);
}

/// Cada tipo va solo o con remolques, como sus láminas. Con remolques y
/// 22,5 m, solo un camión con remolque tiene el valor de su clase: las
/// láminas no traen autos, furgones ni carros de bomberos con remolques, y
/// un tracto con semirremolque, un doble semirremolque o un bus articulado
/// no llegan a ese largo.
#[test]
fn a_class_value_needs_the_units_of_its_sheets() {
    for (class, seconds) in [
        ("Automóvil", None),
        ("Furgón", None),
        ("Carro escala telescópica", None),
        ("Camión", Some(6.0)),
        ("Tractocamión", None),
        ("doble semirremolque", None),
        ("Bus", None),
    ] {
        let v = towing_of_length("ficha-camabaja-tracto-fontaine-55t", Some(class), 22.5);
        assert_eq!(for_vehicle(&v).map(|t| t.seconds), seconds, "{class}");
    }
}

/// La Cat 745 toma el valor de su fabricante: 4,8 s de tope a tope con el
/// volante a 60 rpm, en la página 5 de la misma ficha de sus medidas.
#[test]
fn the_cat_745_takes_its_makers_value() {
    let v = vehicle("ficha-dumper-cat-745");
    let t = for_vehicle(&v).expect("el tiempo de su ficha");
    assert_eq!((t.seconds, t.basis), (4.8, Basis::Maker));
    assert!(
        v.sources.iter().any(|s| s.document == t.document),
        "{}",
        t.document
    );
    assert!(t.locator.contains("p. 5"), "{}", t.locator);
    assert!(t.locator.contains("4.8 seconds @ 60 rpm"), "{}", t.locator);
}

/// `base` copiado con el id `id`, con la fuente que agrega la copia.
fn copy(base: Vehicle, id: &str, locator: &str) -> Vehicle {
    let mut v = base;
    v.id = id.into();
    v.sources.push(Source {
        document: format!("Vehículo propio de {}", v.name),
        locator: locator.into(),
        variant: Variant::Standard,
        fields: vec!["length".into()],
        derived: None,
    });
    v
}

/// Un vehículo propio toma el tiempo del vehículo de la biblioteca del que
/// es copia, el que nombra la fuente de la copia (en castellano o en
/// inglés), aunque su clase diga otra cosa; también la copia de una copia.
#[test]
fn a_copy_takes_the_time_of_its_base() {
    let cat = || vehicle("ficha-dumper-cat-745");
    let spanish = copy(
        cat(),
        "propio-volquete",
        "copia de «ficha-dumper-cat-745» con medidas cambiadas por el usuario",
    );
    let english = copy(
        cat(),
        "dumper",
        "copy of \"ficha-dumper-cat-745\" with dimensions changed by the user",
    );
    let twice = copy(
        spanish.clone(),
        "propio-volquete-2",
        "copia de «propio-volquete» sin cambios de medidas",
    );
    for v in [&spanish, &english, &twice] {
        let t = for_vehicle(v).unwrap_or_else(|| panic!("{} sin tiempo", v.id));
        assert_eq!((t.seconds, t.basis), (4.8, Basis::Maker), "{}", v.id);
    }
    // Un auto de diseño sigue en la norma, no en la clase de los autos.
    let car = copy(
        vehicle("redevu-auto-468"),
        "propio-auto",
        "copia de «redevu-auto-468» sin cambios de medidas",
    );
    assert_eq!(for_vehicle(&car), Some(STANDARD));
    // La copia del tracto solo de un vehículo de diseño.
    let tractor = copy(
        vehicle("aashto-wb-19").without_trailers().unwrap(),
        "propio-tracto",
        "copia de «aashto-wb-19-sin-remolque» con medidas cambiadas por el usuario",
    );
    assert_eq!(for_vehicle(&tractor), Some(STANDARD));
    // La de un auto de la biblioteca, el de su clase; la de una máquina sin
    // tiempo, ninguno.
    let yaris = copy(
        vehicle("ficha-automovil-toyota-yaris-2022"),
        "propio-yaris",
        "copia de «ficha-automovil-toyota-yaris-2022» sin cambios de medidas",
    );
    let t = for_vehicle(&yaris).expect("el de su clase");
    assert_eq!((t.seconds, t.basis), (4.0, Basis::Class));
    let loader = copy(
        vehicle("ficha-cargador-cat-950gc"),
        "propio-cargador",
        "copia de «ficha-cargador-cat-950gc» sin cambios de medidas",
    );
    assert_eq!(for_vehicle(&loader), None);
}

/// La copia de una copia nombra también el vehículo de la biblioteca del
/// que sale, en castellano o en inglés, y lo hereda aunque ya no tenga la
/// fuente de la copia anterior (la quita una copia que cambia las mismas
/// medidas).
#[test]
fn a_copy_of_a_copy_names_its_origin() {
    let mut first = copy(
        vehicle("ficha-dumper-cat-745"),
        "volquete",
        "copia de «ficha-dumper-cat-745» con medidas cambiadas por el usuario",
    );
    first.sources.pop();
    for locator in [
        "copia de «volquete» (de «ficha-dumper-cat-745») con medidas cambiadas por el usuario",
        "copy of \"volquete\" (from \"ficha-dumper-cat-745\") with dimensions changed by the user",
    ] {
        let second = copy(first.clone(), "volquete-2", locator);
        assert_eq!(origin(&second), Some("ficha-dumper-cat-745"), "{locator}");
        let t = for_vehicle(&second).expect("el del fabricante");
        assert_eq!((t.seconds, t.basis), (4.8, Basis::Maker), "{locator}");
    }
}

/// Una copia toma el valor de una clase por su propio largo, no por el del
/// vehículo del que sale: un Yaris alargado a 5,2 m deja de caber en los
/// autos, y un camión corto alargado a 9 m entra en los camiones.
#[test]
fn a_copy_is_judged_by_its_own_length() {
    let mut yaris = copy(
        vehicle("ficha-automovil-toyota-yaris-2022"),
        "yaris-largo",
        "copia de «ficha-automovil-toyota-yaris-2022» con medidas cambiadas por el usuario",
    );
    assert!(for_vehicle(&yaris).is_some());
    yaris.units[0].length = 5.2;
    assert_eq!(for_vehicle(&yaris), None);
    let mut hino = copy(
        vehicle("ficha-camion-hino-300-717-tolva"),
        "hino-largo",
        "copia de «ficha-camion-hino-300-717-tolva» con medidas cambiadas por el usuario",
    );
    assert_eq!(for_vehicle(&hino), None);
    hino.units[0].length = 9.0;
    let t = for_vehicle(&hino).expect("el de los camiones");
    assert_eq!((t.seconds, t.basis), (6.0, Basis::Class));
}

/// Cada vehículo de la biblioteca sale de sí mismo, también sin remolques, y
/// sus fuentes no nombran entre comillas a otro: una copia no puede tomar un
/// origen equivocado de ellas.
#[test]
fn library_vehicles_are_their_own_origin() {
    for v in builtin() {
        assert_eq!(origin(&v), Some(v.id.as_str()));
        if let Some(alone) = v.without_trailers() {
            assert_eq!(origin(&alone), Some(v.id.as_str()), "{}", alone.id);
        }
        let mut renamed = v.clone();
        renamed.id = "mio".into();
        assert_eq!(origin(&renamed), None, "{}", v.id);
    }
}

/// Un vehículo del usuario que no es copia toma el valor de su clase, si es
/// una de las que tienen valor (sin distinguir mayúsculas); si no, ninguno.
#[test]
fn a_user_vehicle_takes_the_value_of_its_class_or_none() {
    let mut v = vehicle("ficha-suv-toyota-rav4-hybrid");
    v.id = "mi-suv".into();
    let t = for_vehicle(&v).expect("el de su clase");
    assert_eq!((t.seconds, t.basis), (4.0, Basis::Class));
    v.class = "suv".into();
    assert_eq!(for_vehicle(&v), Some(t));
    v.class = "Camión articulado".into();
    assert_eq!(for_vehicle(&v), None);
    v.class = "Tractor agrícola".into();
    assert_eq!(for_vehicle(&v), None);
}
