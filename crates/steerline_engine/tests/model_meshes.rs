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
    ("yutong-e12", 0x6a2a914bcd00398c),
    ("yutong-e9", 0x1b576d91edef1127),
    ("mercedes-benz-o500u", 0x23d2f1093d44476d),
    ("redevu-auto-468", 0x1b48f030a30b9151),
    ("redevu-auto-579", 0xb3e5b610cfc7ad34),
    ("redevu-bus-interurbano", 0xc979a538ab9526c9),
    ("redevu-bus-clase-a", 0xeabe53965be7fa51),
    ("redevu-bus-clase-b", 0xc3e6a042db3fae37),
    ("redevu-bus-articulado-clase-c", 0xa1a593a3ee044272),
    ("aashto-bus-12", 0x9d81f5e85330bbbb),
    ("dg2018-b2", 0x1bf873188b17c3ed),
    ("dg2018-b3-1", 0xb9fc49889757bcf1),
    ("ficha-automovil-toyota-auris", 0x1274a34275078824),
    ("ficha-automovil-toyota-aygo-x", 0xf7042968e0027aa9),
    (
        "ficha-automovil-toyota-corolla-hatch-2023",
        0x0cf5c2d49abb6627,
    ),
    (
        "ficha-automovil-toyota-corolla-touring-2023",
        0x056f742b14b44f2b,
    ),
    ("ficha-automovil-toyota-gt86-2017", 0xbcf905f1dd0b5054),
    ("ficha-automovil-toyota-prius-2021", 0x845fbd3a3705b1c7),
    ("ficha-automovil-toyota-yaris-2022", 0x309120592a96a295),
    ("ficha-bicicleta", 0x05db435147542103),
    ("ficha-bus-fuso-rosa-lwb-standard", 0xf13d43a1fab2cddb),
    ("ficha-bus-fuso-rosa-swb-22", 0x46acf153e04b7eff),
    ("ficha-bus-marcopolo-paradiso-1800dd", 0xbda9aed452e4274f),
    ("ficha-furgon-iveco-daily-42s-3520-2026", 0x499ec965645bb54f),
    ("ficha-furgon-iveco-daily-42s-4100-2026", 0x3b22e2c0c3f2c098),
    ("ficha-moto-honda-crf250l", 0xc21a7abf501af36f),
    ("ficha-moto-honda-pcx160", 0xbe3802743ea8a1c8),
    ("ficha-moto-yamaha-mt03", 0x3824f436c0919ff4),
    ("ficha-pickup-ford-f150-xl-2024", 0x5f755cfb8c0954b6),
    ("ficha-pickup-toyota-hilux-hl3", 0x209d571ca7d697ec),
    ("ficha-sedan-toyota-camry-2002", 0x965a2ef71e7fc934),
    ("ficha-suv-toyota-chr-2024", 0x8684d5f07e784689),
    ("ficha-suv-toyota-highlander-2021", 0xa0f72908d34ed36c),
    ("ficha-suv-toyota-land-cruiser-48v-2026", 0xdea77063b78ff524),
    ("ficha-suv-toyota-rav4-hybrid", 0x12f116d75d1798d2),
    ("ficha-triciclo-honda-gyro-canopy", 0x949fded345123e92),
    ("ficha-ambulancia-sprinter-419", 0xb8e733375492f760),
    ("ficha-barredora-schmidt-swingo-200", 0x8cb1be9d06a5a9e5),
    ("ficha-bomberos-unimog-u5023-varus", 0x9ffaeec8ace3f999),
    ("ficha-cargador-cat-950gc", 0xa1ed4966167f1b52),
    ("ficha-dumper-cat-745", 0xbc621f587ed3e647),
    ("ficha-excavadora-cat-320", 0x3758174c035517a6),
    ("ficha-grua-tadano-gr-500exl", 0x83888b124655dd81),
    ("ficha-horquilla-linde-h25d", 0xd44c7b9da76c1a10),
    ("ficha-manipulador-manitou-mt-625-h", 0x5204c552313a8591),
    ("ficha-minero-cat-777-05", 0xcd292237c383e735),
    ("ficha-minero-cat-798-ac", 0x2f931940c6f42ae2),
    ("ficha-minero-epiroc-st14", 0xd066b1e37ab40648),
    ("ficha-minicargador-bobcat-s650", 0xc2ebb3a07a3f807e),
    ("ficha-motoniveladora-cat-140", 0x89066db5ff0aa0d8),
    ("ficha-portuario-kalmar-drg450", 0xb053d5278d7f676d),
    ("ficha-retroexcavadora-case-580n-s2", 0x7fac10c6035e776d),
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
        3158,
        0xfdc9178f1bec3e03,
        &[
            ([84, 88, 94], 29.236380979),
            ([94, 98, 104], 36.008087814),
            ([172, 190, 204], 2.319433046),
            ([200, 204, 208], 5.238485919),
            ([206, 108, 108], 0.047566005),
            ([214, 217, 221], 1.034776222),
            ([218, 221, 224], 78.587936022),
            ([232, 238, 242], 0.279324325),
            ([236, 166, 114], 14.308378723),
        ],
    ),
    (
        "aashto-wb-12",
        5172,
        0x7e63f51c0196b0d7,
        &[
            ([84, 88, 94], 52.088208576),
            ([94, 98, 104], 66.876481035),
            ([132, 190, 171], 36.215960775),
            ([172, 190, 204], 2.994496935),
            ([200, 204, 208], 10.555030461),
            ([206, 108, 108], 0.105847833),
            ([214, 217, 220], 103.020406546),
            ([214, 217, 221], 4.282446598),
            ([232, 238, 242], 0.234317443),
        ],
    ),
    (
        "aashto-wb-19",
        5404,
        0xfafcd8656dce1237,
        &[
            ([84, 88, 94], 64.153821934),
            ([94, 98, 104], 67.962333471),
            ([146, 166, 186], 53.761492206),
            ([178, 196, 210], 2.334057034),
            ([200, 204, 208], 15.177237837),
            ([206, 108, 108], 0.098940088),
            ([214, 217, 221], 0.557946620),
            ([216, 219, 222], 173.421510011),
            ([232, 238, 242], 0.426158326),
        ],
    ),
    (
        "aashto-wb-20",
        5648,
        0x7f77e255ad6e1138,
        &[
            ([84, 88, 94], 66.283342473),
            ([94, 98, 104], 47.922442566),
            ([172, 190, 204], 3.365925567),
            ([194, 114, 122], 70.611033340),
            ([200, 204, 208], 3.947928105),
            ([206, 108, 108], 0.076079942),
            ([214, 217, 220], 191.718127037),
            ([214, 217, 221], 0.913097391),
            ([232, 238, 242], 0.140433678),
        ],
    ),
    (
        "aashto-wb-20d",
        7318,
        0x66d1391d8da86a75,
        &[
            ([84, 88, 94], 63.330397185),
            ([94, 98, 104], 64.360108438),
            ([150, 184, 152], 25.839456414),
            ([172, 190, 204], 2.758718105),
            ([200, 204, 208], 26.572413072),
            ([206, 108, 108], 0.334875911),
            ([214, 217, 221], 4.460759800),
            ([216, 219, 222], 181.360845860),
            ([232, 238, 242], 0.250174625),
        ],
    ),
    (
        "redevu-tracto-semirremolque",
        6515,
        0xcec63120c2b6a912,
        &[
            ([84, 88, 94], 64.393478806),
            ([94, 98, 104], 69.106851282),
            ([172, 190, 204], 2.619710698),
            ([200, 204, 208], 15.516716962),
            ([204, 122, 118], 36.886528489),
            ([206, 108, 108], 0.118081100),
            ([214, 217, 220], 120.311628760),
            ([214, 217, 221], 3.961245905),
            ([232, 238, 242], 0.139439302),
        ],
    ),
    (
        "aashto-su-12",
        4061,
        0x884cd2e3fa14d247,
        &[
            ([84, 88, 94], 45.309666452),
            ([94, 98, 104], 61.442302913),
            ([172, 190, 204], 2.631329403),
            ([186, 198, 208], 0.308580344),
            ([204, 208, 212], 7.225791234),
            ([206, 108, 108], 0.067566646),
            ([216, 219, 222], 102.597153864),
            ([232, 238, 242], 0.176279352),
            ([236, 238, 240], 16.287221319),
        ],
    ),
    (
        "dg2018-t2s1",
        4862,
        0x69cd9e5d9959fddd,
        &[
            ([84, 88, 94], 38.443484241),
            ([94, 98, 104], 69.332762187),
            ([172, 190, 204], 3.606298332),
            ([204, 208, 212], 2.374903313),
            ([206, 112, 110], 0.971382006),
            ([214, 217, 220], 147.919860043),
            ([214, 217, 221], 1.345881850),
            ([232, 238, 242], 0.187256660),
            ([237, 238, 235], 79.320747859),
        ],
    ),
    (
        "dg2018-t3s3",
        6098,
        0x6d0b61c6ac5e3f5d,
        &[
            ([84, 88, 94], 45.873943123),
            ([94, 98, 104], 59.774612470),
            ([172, 190, 204], 2.570677751),
            ([204, 208, 212], 10.596789446),
            ([206, 108, 108], 0.096491268),
            ([214, 217, 221], 6.941254433),
            ([216, 219, 222], 178.971150300),
            ([228, 211, 166], 40.016364716),
            ([232, 238, 242], 0.516665422),
        ],
    ),
    (
        "ficha-camion-hino-300-616-tolva-2525",
        3120,
        0x5ddc6dab4497cff8,
        &[
            ([84, 88, 94], 12.025161760),
            ([98, 102, 108], 5.368453143),
            ([172, 190, 204], 2.204955789),
            ([198, 202, 206], 1.901477291),
            ([206, 108, 108], 0.147174720),
            ([214, 217, 221], 0.025337571),
            ([222, 225, 227], 21.946533532),
            ([232, 238, 242], 0.220276267),
            ([236, 238, 239], 7.701266495),
        ],
    ),
    (
        "ficha-camion-hino-300-717-tolva",
        3426,
        0x28e07d26b14f8d1d,
        &[
            ([84, 88, 94], 17.416601932),
            ([98, 102, 108], 8.225910832),
            ([160, 176, 190], 2.552520332),
            ([170, 194, 220], 8.749579115),
            ([198, 202, 206], 3.183068918),
            ([206, 108, 108], 0.133182032),
            ([214, 217, 221], 0.060838410),
            ([222, 225, 227], 31.147107345),
            ([232, 238, 242], 0.244457727),
        ],
    ),
    (
        "ficha-camion-mixer-arocs-3236",
        5116,
        0x0ed30c0e8afd2ce1,
        &[
            ([84, 88, 94], 56.446118926),
            ([94, 98, 104], 32.676331310),
            ([168, 192, 214], 14.866893390),
            ([172, 190, 204], 3.417047426),
            ([204, 208, 212], 16.930887113),
            ([206, 108, 108], 0.266194895),
            ([214, 217, 221], 0.106945616),
            ([232, 234, 236], 54.416470533),
            ([232, 238, 242], 0.146270655),
        ],
    ),
    (
        "ficha-camion-recolector-econic-faun",
        4437,
        0xde223db96ef7b187,
        &[
            ([84, 88, 94], 44.783397181),
            ([94, 98, 104], 15.412781841),
            ([172, 190, 204], 5.663489543),
            ([204, 208, 212], 46.144386068),
            ([206, 108, 108], 1.220431621),
            ([214, 217, 221], 0.208563024),
            ([232, 238, 242], 0.160948423),
            ([236, 190, 112], 1.867343823),
            ([246, 184, 126], 98.123614688),
        ],
    ),
    (
        "ficha-tracto-hino-ss-2848",
        3673,
        0x95898510b33a3324,
        &[
            ([84, 88, 94], 38.331465811),
            ([94, 98, 104], 20.131058025),
            ([172, 190, 204], 3.825566984),
            ([204, 208, 212], 11.424754727),
            ([206, 108, 108], 0.068962426),
            ([214, 217, 221], 0.659687373),
            ([232, 238, 242], 0.259107214),
            ([236, 238, 239], 16.250996172),
        ],
    ),
    (
        "ficha-bomberos-rosenbauer-l32a-xs",
        5546,
        0x4ca7e9159627d116,
        &[
            ([84, 88, 94], 74.383701989),
            ([94, 98, 104], 5.814076991),
            ([112, 150, 210], 1.387200000),
            ([172, 190, 204], 5.679022311),
            ([204, 208, 212], 54.007598068),
            ([206, 108, 102], 70.153060173),
            ([206, 108, 108], 0.115050000),
            ([214, 217, 221], 3.252239901),
            ([232, 238, 242], 0.230252682),
            ([236, 238, 238], 7.378640000),
        ],
    ),
    (
        "ficha-camabaja-tracto-fontaine-55t",
        7262,
        0xa5d72687628d6880,
        &[
            ([84, 88, 94], 64.285729270),
            ([112, 116, 122], 106.213984844),
            ([128, 158, 200], 21.129712701),
            ([178, 196, 210], 2.569450143),
            ([198, 176, 142], 33.245601052),
            ([200, 204, 208], 31.754027939),
            ([206, 108, 108], 0.631072281),
            ([214, 217, 221], 7.987553802),
            ([232, 238, 242], 0.708863627),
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
