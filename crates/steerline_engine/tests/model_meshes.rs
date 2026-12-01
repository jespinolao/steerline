//! Huellas de las mallas 3D de la biblioteca, como las escribe
//! `dump_models_3d` (alineadas, con los vehículos propios de ejemplo de esa
//! herramienta):
//!
//! - `MAIN`: los vehículos sin cascos de regiones (todos menos los 16 de
//!   ficha pesada) salen idénticos, al paso `STEP` de la huella, a los de
//!   main antes del corte exacto de las regiones (`casco::clip`). Tomadas bit
//!   a bit, en release, en main 4279b5a y de nuevo en main fbf99c8: iguales.
//!   Tomadas al paso en main c8cc4fb, de las mismas mallas.
//! - `HULLS`: los 16 con cascos de regiones guardan sus líneas dibujadas y el
//!   área de cada color. Otra triangulación pasa; una línea o un color que
//!   cambia, no.
//!
//! Las dos listas se tomaron en Windows x86_64 y solo allí se comprueban. En
//! Linux y macOS, la biblioteca de C redondea de otro modo el último bit de
//! funciones como `sin`, `cos`, `powf` o `hypot`: con las mismas medidas,
//! unas mallas dan sus vértices y sus caras en otro orden, o parten una vez
//! más una curva, y su huella exacta no coincide aunque la forma sea la misma.
//!
//! Cuando un modelo cambia a propósito, regenere las listas en Windows x86_64
//! con
//!
//! ```text
//! cargo test -p steerline_engine --test model_meshes -- --ignored --nocapture
//! ```
//!
//! y reemplace en `MAIN` o en `HULLS` las líneas de ese vehículo por las que
//! se imprimen.

use std::collections::{BTreeMap, BTreeSet};

use steerline_engine::{
    library::builtin,
    model_3d::{Mesh, VehicleModel},
    BodyHeight, Vehicle,
};

/// Paso (m) al que la huella redondea cada coordenada: 2⁻²⁰ m, 0,95 µm, muy
/// por debajo del milímetro de las fichas. Un cambio de un paso o más en una
/// coordenada siempre cambia la huella.
///
/// La huella no toma los bits de las coordenadas porque el último bit puede
/// cambiar con el perfil de compilación. `f64::powi` no fija su redondeo: en
/// Windows (MSVC), en debug no se inlinea, recibe el exponente como argumento
/// y llama al `pow` del runtime de C; en release se inlinea y el exponente
/// constante se expande en productos (`x * x`, `(x * x) * (x * x)`). Así, en
/// main c8cc4fb, `shoulder` y `arch` de `model_3d/horquilla.rs` dejaban 28
/// coordenadas z de la horquilla Linde a 1 o 2 ulp de las de release, como
/// mucho 2,2e-16 m. Ahora multiplican y los dos perfiles coinciden; el paso
/// queda de resguardo.
///
/// El paso es binario porque con uno decimal, de 1e-9 m, una medida en
/// milímetros por una fracción binaria, como -9,9316953125 m, cae a menos de
/// un ulp del borde entre dos pasos, y un ulp la pasa al vecino.
const STEP: f64 = 1.0 / (1u32 << 20) as f64;

/// Huella FNV-1a de 64 bits de las mallas del vehículo `id`: el color, cada
/// coordenada de cada vértice redondeada a `STEP`, las caras y sus aristas
/// visibles.
fn digest(id: &str, meshes: &[Mesh]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |word: u64| {
        for byte in word.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (m, mesh) in meshes.iter().enumerate() {
        let [r, g, b] = mesh.rgb;
        eat(u64::from_le_bytes([r, g, b, 0, 0, 0, 0, 0]));
        eat(mesh.vertices.len() as u64);
        for (i, p) in mesh.vertices.iter().enumerate() {
            for &c in p {
                assert!(c.is_finite(), "{id}: malla {m}, vértice {i}: {c}");
                eat((c / STEP).round() as i64 as u64);
            }
        }
        eat(mesh.faces.len() as u64);
        for face in &mesh.faces {
            let ids = face.indices();
            eat(ids.len() as u64);
            for (k, &i) in ids.iter().enumerate() {
                eat(i as u64);
                eat(u64::from(face.edge_visible(k)));
            }
        }
    }
    hash
}

/// Los vehículos propios de ejemplo de `dump_models_3d`: las carrocerías
/// genéricas que toma un vehículo fuera del catálogo.
fn custom(vehicles: &[Vehicle]) -> Vec<Vehicle> {
    let pick = |id: &str| vehicles.iter().find(|v| v.id == id).unwrap().clone();
    let mut out = Vec::new();
    for (base, name, chamfer) in [
        ("redevu-auto-468", "Propio: automóvil", 0.0),
        ("mercedes-benz-o500u", "Propio: bus", 0.0),
        ("redevu-camion-2-ejes", "Propio: camión", 0.0),
        ("aashto-wb-12", "Propio: tracto con semirremolque", 0.0),
        (
            "redevu-bus-articulado-clase-c",
            "Propio: bus articulado",
            0.0,
        ),
        ("redevu-bus-clase-a", "Propio: bus con chaflán", 0.4),
    ] {
        let mut v = pick(base);
        v.id = format!("propio-{}", out.len());
        v.name = name.into();
        for u in &mut v.units {
            u.corner_chamfer = chamfer;
            let metres = u.height.as_ref().unwrap().metres;
            u.height = Some(BodyHeight::declared(metres));
        }
        out.push(v);
    }
    out
}

fn vehicles() -> Vec<Vehicle> {
    let mut all = builtin();
    let extra = custom(&all);
    all.extend(extra);
    all
}

/// Las huellas de main de los 60 vehículos sin cascos de regiones.
const MAIN: &[(&str, u64)] = &[
    ("yutong-e12", 0xcf38615091f95052),
    ("yutong-e9", 0xd3fad1259389741e),
    ("mercedes-benz-o500u", 0xf5f0b7582be00f89),
    ("redevu-auto-468", 0x13016c8e1b295451),
    ("redevu-auto-579", 0xfe1c744ac0d92032),
    ("redevu-bus-interurbano", 0x38bb89b6d10cc0b4),
    ("redevu-bus-clase-a", 0x7ca4af21a2d17200),
    ("redevu-bus-clase-b", 0x0351d8a6946ec1f1),
    ("redevu-bus-articulado-clase-c", 0xee2079e118b74323),
    ("aashto-bus-12", 0x7bb60aac745ff9c9),
    ("dg2018-b2", 0xfac05f78cca51201),
    ("dg2018-b3-1", 0x6881c804a8f247cf),
    ("ficha-automovil-toyota-auris", 0xb65979dd25ef4909),
    ("ficha-automovil-toyota-aygo-x", 0x2d119708d082eb79),
    (
        "ficha-automovil-toyota-corolla-hatch-2023",
        0xe9afec8d9beb5af4,
    ),
    (
        "ficha-automovil-toyota-corolla-touring-2023",
        0xfa35345c72f8f995,
    ),
    ("ficha-automovil-toyota-gt86-2017", 0x2e1c42750f738364),
    ("ficha-automovil-toyota-prius-2021", 0x0bce7a3b26f6462c),
    ("ficha-automovil-toyota-yaris-2022", 0x6a57a81507f78c1e),
    ("ficha-bicicleta", 0x05db435147542103),
    ("ficha-bus-fuso-rosa-lwb-standard", 0xaed09d40a14ee255),
    ("ficha-bus-fuso-rosa-swb-22", 0xf76b428f4e71ce90),
    ("ficha-bus-marcopolo-paradiso-1800dd", 0x9b850782ffa63530),
    ("ficha-furgon-iveco-daily-42s-3520-2026", 0x3141ab51e6d3963c),
    ("ficha-furgon-iveco-daily-42s-4100-2026", 0x366add5a9639214d),
    ("ficha-moto-honda-crf250l", 0xc21a7abf501af36f),
    ("ficha-moto-honda-pcx160", 0xbe3802743ea8a1c8),
    ("ficha-moto-yamaha-mt03", 0xf1ae4bad8b99dc72),
    ("ficha-pickup-ford-f150-xl-2024", 0x677d85fc4c58bed6),
    ("ficha-pickup-toyota-hilux-hl3", 0x4f1a25013c2d9663),
    ("ficha-sedan-toyota-camry-2002", 0x676fd19ca9b3ced0),
    ("ficha-suv-toyota-chr-2024", 0x2672e85e1c387364),
    ("ficha-suv-toyota-highlander-2021", 0x57a8027c183336ad),
    ("ficha-suv-toyota-land-cruiser-48v-2026", 0x9c5f0415ec2710e9),
    ("ficha-suv-toyota-rav4-hybrid", 0x067687e88377e49e),
    ("ficha-triciclo-honda-gyro-canopy", 0x255cabc60fbf8061),
    ("ficha-ambulancia-sprinter-419", 0x6dc73805f0c37140),
    ("ficha-barredora-schmidt-swingo-200", 0x8cb1be9d06a5a9e5),
    ("ficha-bomberos-unimog-u5023-varus", 0x5971b5cd357c0096),
    ("ficha-cargador-cat-950gc", 0x44690f4af649005a),
    ("ficha-dumper-cat-745", 0xdb8aac939fd9ef3b),
    ("ficha-excavadora-cat-320", 0xcaaf07503a13031a),
    ("ficha-grua-tadano-gr-500exl", 0xc85f1e898063ad89),
    ("ficha-horquilla-linde-h25d", 0xd44c7b9da76c1a10),
    ("ficha-manipulador-manitou-mt-625-h", 0x5204c552313a8591),
    ("ficha-minero-cat-777-05", 0x14418c3b145b2859),
    ("ficha-minero-cat-798-ac", 0x2cae32f42ca072f7),
    ("ficha-minero-epiroc-st14", 0xf3e5347247f9e488),
    ("ficha-minicargador-bobcat-s650", 0xc2ebb3a07a3f807e),
    ("ficha-motoniveladora-cat-140", 0x6bb3d1e2d8e55a84),
    ("ficha-portuario-kalmar-drg450", 0xb053d5278d7f676d),
    ("ficha-retroexcavadora-case-580n-s2", 0x87a8dfd0a2c27985),
    ("ficha-retroexcavadora-deere-310sl", 0x1ac70a4eef42cd59),
    ("ficha-rodillo-dynapac-cc1400-vi", 0x83e2e9b301cd4c30),
    ("propio-0", 0xfeac5473c3926267),
    ("propio-1", 0x97ec8b5bef098642),
    ("propio-2", 0x0d009e4af7b9b475),
    ("propio-3", 0x6079384f90d61a31),
    ("propio-4", 0x521f8ff776ecb242),
    ("propio-5", 0xae70669ac766b678),
];

#[test]
#[cfg_attr(
    not(all(windows, target_arch = "x86_64")),
    ignore = "MAIN se tomó en Windows x86_64"
)]
fn models_without_hull_regions_match_main_to_the_step() {
    let all = vehicles();
    assert_eq!(MAIN.len(), 60);
    let changed: Vec<&str> = MAIN
        .iter()
        .filter(|&&(id, hash)| {
            let v = all
                .iter()
                .find(|v| v.id == id)
                .unwrap_or_else(|| panic!("{id}"));
            digest(id, &VehicleModel::aligned(v).unwrap()) != hash
        })
        .map(|&(id, _)| id)
        .collect();
    assert!(changed.is_empty(), "{changed:?}");
}

/// La huella redondea cada coordenada al paso más cercano: un ulp no la
/// cambia, ni en una medida exacta ni en una calculada, y una micra sí.
#[test]
fn one_ulp_keeps_the_digest_and_a_micron_changes_it() {
    let at = |c: f64| {
        digest(
            "prueba",
            &[Mesh {
                rgb: [0, 0, 0],
                vertices: vec![[0.0, 0.0, c]],
                faces: Vec::new(),
            }],
        )
    };
    // Medidas exactas (0 y ±0,5 m), la z de la horquilla Linde en x = 2,76 m,
    // que en debug quedaba a un ulp de la de release, y una medida en
    // milímetros por una fracción binaria, que con un paso decimal cae en un
    // borde.
    let z: f64 = 1.031_949_218_75;
    for c in [0.0, -0.5, 0.5, z, -9.931_695_312_5] {
        assert_eq!(at(c.next_down()), at(c), "{c}");
        assert_eq!(at(c.next_up()), at(c), "{c}");
    }
    assert_ne!(at(z + 1e-6), at(z));
}

#[test]
#[ignore = "imprime las huellas de todos los vehículos para regenerar MAIN"]
fn print_digests() {
    for v in vehicles() {
        let meshes = VehicleModel::aligned(&v).unwrap();
        println!("    (\"{}\", {:#018x}),", v.id, digest(&v.id, &meshes));
    }
}

/// Un punto de la malla en décimas de micra.
type Spot = [i64; 3];

fn spot(p: [f64; 3]) -> Spot {
    p.map(|c| (c * 1e7).round() as i64)
}

/// Las líneas que dibujan las mallas: las aristas visibles de sus caras, una
/// vez cada una, y unidas en una sola las que siguen en línea recta por un
/// punto donde solo se tocan ellas dos (un vértice nuevo sobre una línea no
/// la cambia).
fn drawn_lines(meshes: &[Mesh]) -> Vec<(Spot, Spot)> {
    let mut segments: BTreeSet<(Spot, Spot)> = BTreeSet::new();
    for mesh in meshes {
        for face in &mesh.faces {
            let ids = face.indices();
            for (k, &i) in ids.iter().enumerate() {
                let a = spot(mesh.vertices[i]);
                let b = spot(mesh.vertices[ids[(k + 1) % ids.len()]]);
                if face.edge_visible(k) && a != b {
                    segments.insert((a.min(b), a.max(b)));
                }
            }
        }
    }
    let mut ends: BTreeMap<Spot, Vec<Spot>> = BTreeMap::new();
    for &(a, b) in &segments {
        ends.entry(a).or_default().push(b);
        ends.entry(b).or_default().push(a);
    }
    // Los dos vecinos de un punto por el que la línea sigue recta: entre
    // ellos y a menos de una micra de la recta que los une.
    let straight = |p: Spot| -> Option<(Spot, Spot)> {
        let [a, b] = ends[&p][..] else {
            return None;
        };
        let d = |u: Spot, v: Spot| [0, 1, 2].map(|i| (v[i] - u[i]) as f64);
        let (ab, ap) = (d(a, b), d(a, p));
        let dot = ab[0] * ap[0] + ab[1] * ap[1] + ab[2] * ap[2];
        let len2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
        let cross = [
            ab[1] * ap[2] - ab[2] * ap[1],
            ab[2] * ap[0] - ab[0] * ap[2],
            ab[0] * ap[1] - ab[1] * ap[0],
        ];
        let off2 = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]) / len2;
        (off2 <= 100.0 && dot > 0.0 && dot < len2).then_some((a, b))
    };
    let mut lines: BTreeSet<(Spot, Spot)> = BTreeSet::new();
    for (&p, next) in &ends {
        if straight(p).is_some() {
            continue;
        }
        for &first in next {
            let (mut prev, mut cur) = (p, first);
            while let Some((a, b)) = straight(cur) {
                (prev, cur) = (cur, if a == prev { b } else { a });
            }
            lines.insert((p.min(cur), p.max(cur)));
        }
    }
    lines.into_iter().collect()
}

/// Huella FNV-1a de 64 bits de las líneas.
fn lines_digest(lines: &[(Spot, Spot)]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &(a, b) in lines {
        for c in a.into_iter().chain(b) {
            for byte in c.to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    hash
}

/// El área (m²) de cada color de las mallas.
fn colour_areas(meshes: &[Mesh]) -> Vec<([u8; 3], f64)> {
    let mut out: BTreeMap<[u8; 3], f64> = BTreeMap::new();
    for mesh in meshes {
        let area: f64 = mesh
            .faces
            .iter()
            .map(|face| {
                let ids = face.indices();
                let mut n = [0.0; 3];
                for (k, &i) in ids.iter().enumerate() {
                    let (a, b) = (mesh.vertices[i], mesh.vertices[ids[(k + 1) % ids.len()]]);
                    n[0] += (a[1] - b[1]) * (a[2] + b[2]);
                    n[1] += (a[2] - b[2]) * (a[0] + b[0]);
                    n[2] += (a[0] - b[0]) * (a[1] + b[1]);
                }
                0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
            })
            .sum();
        *out.entry(mesh.rgb).or_default() += area;
    }
    out.into_iter().collect()
}

/// Los 16 con cascos de regiones: cuántas líneas dibujan, su huella y el
/// área (m²) de cada color.
#[allow(clippy::type_complexity)]
const HULLS: &[(&str, usize, u64, &[([u8; 3], f64)])] = &[
    (
        "redevu-camion-2-ejes",
        3243,
        0x2bef26be213d2857,
        &[
            ([84, 88, 94], 30.678129658),
            ([94, 98, 104], 36.007164505),
            ([172, 190, 204], 2.318148804),
            ([200, 204, 208], 5.238551188),
            ([206, 108, 108], 0.047566005),
            ([214, 217, 221], 1.034773545),
            ([218, 221, 224], 78.587936022),
            ([232, 238, 242], 0.279291021),
            ([236, 166, 114], 14.308363746),
        ],
    ),
    (
        "aashto-wb-12",
        5371,
        0x37194c4d8434bbc1,
        &[
            ([84, 88, 94], 52.120325500),
            ([94, 98, 104], 66.875258055),
            ([132, 190, 171], 36.286231954),
            ([172, 190, 204], 2.994512948),
            ([200, 204, 208], 10.555107101),
            ([206, 108, 108], 0.105848359),
            ([214, 217, 220], 103.020548527),
            ([214, 217, 221], 4.293690600),
            ([232, 238, 242], 0.234302526),
        ],
    ),
    (
        "aashto-wb-19",
        5656,
        0x3002da27140943e1,
        &[
            ([84, 88, 94], 64.256342884),
            ([94, 98, 104], 67.962333471),
            ([146, 166, 186], 55.431269524),
            ([178, 196, 210], 2.334063687),
            ([200, 204, 208], 15.177237837),
            ([206, 108, 108], 0.098940088),
            ([214, 217, 221], 0.557946620),
            ([216, 219, 222], 173.421847177),
            ([232, 238, 242], 0.426161714),
        ],
    ),
    (
        "aashto-wb-20",
        5819,
        0xc5136fe7c6e54102,
        &[
            ([84, 88, 94], 66.319737925),
            ([94, 98, 104], 47.920318576),
            ([172, 190, 204], 3.364874050),
            ([194, 114, 122], 70.612620807),
            ([200, 204, 208], 3.947928105),
            ([206, 108, 108], 0.076079942),
            ([214, 217, 220], 191.720731626),
            ([214, 217, 221], 0.913097391),
            ([232, 238, 242], 0.140433787),
        ],
    ),
    (
        "aashto-wb-20d",
        7621,
        0x25292da6c9dc50bd,
        &[
            ([84, 88, 94], 63.707807647),
            ([94, 98, 104], 64.358590270),
            ([150, 184, 152], 26.138934070),
            ([172, 190, 204], 2.758601238),
            ([200, 204, 208], 26.572782715),
            ([206, 108, 108], 0.334877076),
            ([214, 217, 221], 4.535762707),
            ([216, 219, 222], 181.360845860),
            ([232, 238, 242], 0.250174625),
        ],
    ),
    (
        "redevu-tracto-semirremolque",
        6812,
        0xf5e2832c2160c946,
        &[
            ([84, 88, 94], 64.421528497),
            ([94, 98, 104], 69.371574613),
            ([172, 190, 204], 2.619620837),
            ([200, 204, 208], 15.516716962),
            ([204, 122, 118], 37.212848030),
            ([206, 108, 108], 0.118081100),
            ([214, 217, 220], 120.311762030),
            ([214, 217, 221], 4.045826402),
            ([232, 238, 242], 0.139439302),
        ],
    ),
    (
        "aashto-su-12",
        4271,
        0x1af30061fbc5d472,
        &[
            ([84, 88, 94], 46.259269678),
            ([94, 98, 104], 61.430314578),
            ([172, 190, 204], 2.627870712),
            ([186, 198, 208], 0.308583140),
            ([204, 208, 212], 7.225864754),
            ([206, 108, 108], 0.067566646),
            ([216, 219, 222], 102.597157091),
            ([232, 238, 242], 0.175906041),
            ([236, 238, 240], 16.357032052),
        ],
    ),
    (
        "dg2018-t2s1",
        5209,
        0xaaaf52c8b9a342c1,
        &[
            ([84, 88, 94], 38.475426904),
            ([94, 98, 104], 69.331011289),
            ([172, 190, 204], 3.606324410),
            ([204, 208, 212], 2.374903313),
            ([206, 112, 110], 0.971382006),
            ([214, 217, 220], 147.922545955),
            ([214, 217, 221], 1.346361036),
            ([232, 238, 242], 0.187263171),
            ([237, 238, 235], 81.342417941),
        ],
    ),
    (
        "dg2018-t3s3",
        6367,
        0x832e8971152f38dd,
        &[
            ([84, 88, 94], 45.929304015),
            ([94, 98, 104], 59.774612470),
            ([172, 190, 204], 2.568807548),
            ([204, 208, 212], 10.596789446),
            ([206, 108, 108], 0.096491268),
            ([214, 217, 221], 7.059275480),
            ([216, 219, 222], 179.003225505),
            ([228, 211, 166], 40.961688367),
            ([232, 238, 242], 0.550159932),
        ],
    ),
    (
        "ficha-camion-hino-300-616-tolva-2525",
        3240,
        0xf7cdaaafc450980d,
        &[
            ([84, 88, 94], 12.640065504),
            ([98, 102, 108], 5.368453143),
            ([172, 190, 204], 2.203717816),
            ([198, 202, 206], 1.901568406),
            ([206, 108, 108], 0.147174720),
            ([214, 217, 221], 0.025151194),
            ([222, 225, 227], 21.946533532),
            ([232, 238, 242], 0.220607174),
            ([236, 238, 239], 7.700845865),
        ],
    ),
    (
        "ficha-camion-hino-300-717-tolva",
        3565,
        0x71d260dfadfbd970,
        &[
            ([84, 88, 94], 17.443577013),
            ([98, 102, 108], 8.225910832),
            ([160, 176, 190], 2.552542694),
            ([170, 194, 220], 8.751112642),
            ([198, 202, 206], 3.183190344),
            ([206, 108, 108], 0.133182032),
            ([214, 217, 221], 0.060675058),
            ([222, 225, 227], 31.147107345),
            ([232, 238, 242], 0.244688631),
        ],
    ),
    (
        "ficha-camion-mixer-arocs-3236",
        5406,
        0x88ad2b0e6e609799,
        &[
            ([84, 88, 94], 56.940265850),
            ([94, 98, 104], 32.676824698),
            ([168, 192, 214], 14.866989902),
            ([172, 190, 204], 3.417018495),
            ([204, 208, 212], 16.930954953),
            ([206, 108, 108], 0.266194895),
            ([214, 217, 221], 0.106947962),
            ([232, 234, 236], 54.419208804),
            ([232, 238, 242], 0.146270655),
        ],
    ),
    (
        "ficha-camion-recolector-econic-faun",
        4570,
        0x9b92b81ecd704aaf,
        &[
            ([84, 88, 94], 45.187277016),
            ([94, 98, 104], 15.412781841),
            ([172, 190, 204], 5.661159357),
            ([204, 208, 212], 46.145690400),
            ([206, 108, 108], 1.220433211),
            ([214, 217, 221], 0.208563531),
            ([232, 238, 242], 0.160948946),
            ([236, 190, 112], 1.867343823),
            ([246, 184, 126], 98.123639513),
        ],
    ),
    (
        "ficha-tracto-hino-ss-2848",
        3790,
        0x96e20c50803ad535,
        &[
            ([84, 88, 94], 40.863460229),
            ([94, 98, 104], 20.131058025),
            ([172, 190, 204], 3.828394854),
            ([204, 208, 212], 11.424910860),
            ([206, 108, 108], 0.068962426),
            ([214, 217, 221], 0.659687373),
            ([232, 238, 242], 0.259107214),
            ([236, 238, 239], 16.265444319),
        ],
    ),
    (
        "ficha-bomberos-rosenbauer-l32a-xs",
        5768,
        0xa7b707ab632beb89,
        &[
            ([84, 88, 94], 74.625331370),
            ([94, 98, 104], 5.814076991),
            ([112, 150, 210], 1.387200000),
            ([172, 190, 204], 5.678538043),
            ([204, 208, 212], 54.007598068),
            ([206, 108, 102], 70.178831798),
            ([206, 108, 108], 0.115050000),
            ([214, 217, 221], 3.252239901),
            ([232, 238, 242], 0.230269452),
            ([236, 238, 238], 7.378640000),
        ],
    ),
    (
        "ficha-camabaja-tracto-fontaine-55t",
        7457,
        0x6ad0db4f3dba8245,
        &[
            ([84, 88, 94], 64.283336802),
            ([112, 116, 122], 106.227478214),
            ([128, 158, 200], 22.441070406),
            ([178, 196, 210], 2.569449266),
            ([198, 176, 142], 33.245601052),
            ([200, 204, 208], 31.758508208),
            ([206, 108, 108], 0.631375670),
            ([214, 217, 221], 7.987544526),
            ([232, 238, 242], 0.709079788),
        ],
    ),
];

#[test]
#[cfg_attr(
    not(all(windows, target_arch = "x86_64")),
    ignore = "HULLS se tomó en Windows x86_64"
)]
fn models_with_hull_regions_keep_their_lines_and_colours() {
    let all = vehicles();
    assert_eq!(HULLS.len(), 16);
    let mut changed = Vec::new();
    for &(id, count, hash, areas) in HULLS {
        let v = all
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        let meshes = VehicleModel::aligned(v).unwrap();
        let lines = drawn_lines(&meshes);
        if lines.len() != count || lines_digest(&lines) != hash {
            changed.push(format!("{id}: {} líneas, antes {count}", lines.len()));
        }
        let now = colour_areas(&meshes);
        for &(rgb, before) in areas {
            let area = now.iter().find(|c| c.0 == rgb).map_or(0.0, |c| c.1);
            if (area - before).abs() > 2e-9 {
                changed.push(format!("{id}: {rgb:?} {area:.9} m², antes {before:.9}"));
            }
        }
        for &(rgb, area) in now.iter().filter(|c| !areas.iter().any(|b| b.0 == c.0)) {
            changed.push(format!("{id}: {rgb:?} {area:.9} m², antes nada"));
        }
    }
    assert!(
        changed.is_empty(),
        "
{}",
        changed.join(
            "
"
        )
    );
}

#[test]
#[ignore = "imprime las líneas y los colores de los 16 con cascos de regiones para regenerar HULLS"]
fn print_hulls() {
    for v in vehicles()
        .iter()
        .filter(|v| !MAIN.iter().any(|m| m.0 == v.id))
    {
        let meshes = VehicleModel::aligned(v).unwrap();
        let lines = drawn_lines(&meshes);
        let areas: Vec<String> = colour_areas(&meshes)
            .iter()
            .map(|(rgb, area)| format!("({rgb:?}, {area:.9})"))
            .collect();
        println!(
            "    (\"{}\", {}, {:#018x}, &[{}]),",
            v.id,
            lines.len(),
            lines_digest(&lines),
            areas.join(", ")
        );
    }
}
