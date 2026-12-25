//! Trazados en planta de los automóviles y SUV del catálogo.

use super::super::{Point, Role, Sketch};

struct Profile {
    flank: &'static [Point],
    // Borde del parabrisas, comienzo y fin del techo, y final de la luneta.
    cabin: [f64; 4],
    // Semianchos en el parabrisas, el techo y la luneta.
    glass: [f64; 3],
    roof: Roof,
}

#[derive(Clone, Copy)]
enum Roof {
    Plain,
    Hatch,
    SplitGlass,
    Rails,
}

impl Profile {
    const fn new(flank: &'static [Point], cabin: [f64; 4], glass: [f64; 3], roof: Roof) -> Self {
        Self {
            flank,
            cabin,
            glass,
            roof,
        }
    }
}

// Los extremos de largo están en las caras de los parachoques; el ancho
// nominal se alcanza en el punto más ancho de los hombros o tapabarros.
const AURIS: Profile = Profile::new(
    &[
        (0.0, 0.62),
        (0.048, 0.87),
        (0.19, 0.98),
        (0.37, 1.0),
        (0.59, 0.98),
        (0.78, 0.99),
        (0.94, 0.93),
        (1.0, 0.68),
    ],
    [0.257, 0.426, 0.780, 0.925],
    [0.86, 0.68, 0.71],
    Roof::Hatch,
);
const AYGO: Profile = Profile::new(
    &[
        (0.0, 0.62),
        (0.047, 0.83),
        (0.19, 0.96),
        (0.33, 0.94),
        (0.60, 0.93),
        (0.80, 1.0),
        (0.95, 0.87),
        (1.0, 0.61),
    ],
    [0.277, 0.416, 0.736, 0.892],
    [0.78, 0.61, 0.61],
    Roof::Hatch,
);
const COROLLA_HATCH: Profile = Profile::new(
    &[
        (0.0, 0.62),
        (0.046, 0.85),
        (0.17, 0.965),
        (0.32, 0.97),
        (0.56, 0.93),
        (0.76, 1.0),
        (0.94, 0.93),
        (1.0, 0.69),
    ],
    [0.273, 0.435, 0.739, 0.901],
    [0.81, 0.65, 0.65],
    Roof::Hatch,
);
const COROLLA_TOURING: Profile = Profile::new(
    &[
        (0.0, 0.62),
        (0.045, 0.86),
        (0.17, 0.96),
        (0.33, 0.975),
        (0.61, 0.97),
        (0.81, 1.0),
        (0.965, 0.94),
        (1.0, 0.71),
    ],
    [0.251, 0.401, 0.829, 0.952],
    [0.83, 0.70, 0.70],
    Roof::Rails,
);
const GT86: Profile = Profile::new(
    &[
        (0.0, 0.69),
        (0.036, 0.87),
        (0.19, 0.99),
        (0.34, 0.92),
        (0.55, 0.87),
        (0.75, 1.0),
        (0.93, 0.94),
        (1.0, 0.75),
    ],
    [0.341, 0.474, 0.673, 0.850],
    [0.79, 0.59, 0.58],
    Roof::Plain,
);
const PRIUS: Profile = Profile::new(
    &[
        (0.0, 0.58),
        (0.040, 0.79),
        (0.18, 0.92),
        (0.36, 0.985),
        (0.59, 1.0),
        (0.78, 0.97),
        (0.94, 0.87),
        (1.0, 0.67),
    ],
    [0.223, 0.428, 0.699, 0.933],
    [0.82, 0.63, 0.68],
    Roof::SplitGlass,
);
const YARIS: Profile = Profile::new(
    &[
        (0.0, 0.61),
        (0.050, 0.825),
        (0.21, 0.985),
        (0.42, 0.92),
        (0.61, 0.94),
        (0.79, 1.0),
        (0.956, 0.87),
        (1.0, 0.65),
    ],
    [0.262, 0.418, 0.734, 0.901],
    [0.80, 0.62, 0.60],
    Roof::Hatch,
);
const CAMRY: Profile = Profile::new(
    &[
        (0.0, 0.73),
        (0.054, 0.94),
        (0.19, 0.99),
        (0.33, 1.0),
        (0.74, 0.97),
        (0.936, 0.94),
        (1.0, 0.78),
    ],
    [0.284, 0.427, 0.655, 0.816],
    [0.84, 0.67, 0.68],
    Roof::Plain,
);
const CHR: Profile = Profile::new(
    &[
        (0.0, 0.59),
        (0.045, 0.82),
        (0.19, 0.98),
        (0.33, 0.94),
        (0.60, 0.91),
        (0.77, 1.0),
        (0.942, 0.87),
        (1.0, 0.59),
    ],
    [0.269, 0.425, 0.732, 0.900],
    [0.78, 0.60, 0.55],
    Roof::SplitGlass,
);
const HIGHLANDER: Profile = Profile::new(
    &[
        (0.0, 0.72),
        (0.041, 0.91),
        (0.19, 1.0),
        (0.36, 0.95),
        (0.50, 0.94),
        (0.78, 0.98),
        (0.97, 0.91),
        (1.0, 0.75),
    ],
    [0.282, 0.413, 0.822, 0.948],
    [0.83, 0.70, 0.71],
    Roof::Rails,
);
const LAND_CRUISER: Profile = Profile::new(
    &[
        (0.0, 0.89),
        (0.026, 0.958),
        (0.15, 1.0),
        (0.35, 0.958),
        (0.62, 0.958),
        (0.79, 1.0),
        (0.976, 0.97),
        (1.0, 0.88),
    ],
    [0.294, 0.360, 0.874, 0.969],
    [0.86, 0.78, 0.82],
    Roof::Rails,
);
const RAV4: Profile = Profile::new(
    &[
        (0.0, 0.75),
        (0.035, 0.91),
        (0.19, 1.0),
        (0.35, 0.93),
        (0.60, 0.94),
        (0.78, 0.995),
        (0.958, 0.94),
        (1.0, 0.75),
    ],
    [0.294, 0.420, 0.795, 0.946],
    [0.82, 0.70, 0.69],
    Roof::Rails,
);
const DESIGN_CAR: Profile = Profile::new(
    &[
        (0.0, 0.71),
        (0.045, 0.90),
        (0.21, 1.0),
        (0.73, 1.0),
        (0.954, 0.93),
        (1.0, 0.76),
    ],
    [0.285, 0.432, 0.640, 0.795],
    [0.83, 0.70, 0.72],
    Roof::Plain,
);
const DESIGN_LARGE: Profile = Profile::new(
    &[
        (0.0, 0.76),
        (0.049, 0.985),
        (0.22, 1.0),
        (0.74, 1.0),
        (0.970, 0.98),
        (1.0, 0.82),
    ],
    [0.283, 0.391, 0.633, 0.795],
    [0.85, 0.725, 0.78],
    Roof::Plain,
);

/// Cabina del automóvil para el modelo 3D: los mismos bordes (parabrisas,
/// techo y luneta, en fracciones del largo) y semianchos del vidrio (en
/// fracciones del semiancho) que la planta.
pub(crate) fn car_cabin(id: &str) -> ([f64; 4], [f64; 3]) {
    let p = profile(id);
    (p.cabin, p.glass)
}

fn profile(id: &str) -> &'static Profile {
    match id {
        "ficha-automovil-toyota-auris" => &AURIS,
        "ficha-automovil-toyota-aygo-x" => &AYGO,
        "ficha-automovil-toyota-corolla-hatch-2023" => &COROLLA_HATCH,
        "ficha-automovil-toyota-corolla-touring-2023" => &COROLLA_TOURING,
        "ficha-automovil-toyota-gt86-2017" => &GT86,
        "ficha-automovil-toyota-prius-2021" => &PRIUS,
        "ficha-automovil-toyota-yaris-2022" => &YARIS,
        "ficha-sedan-toyota-camry-2002" => &CAMRY,
        "ficha-suv-toyota-chr-2024" => &CHR,
        // El automóvil de la VGU, de 4,90 × 1,90 × 1,70 m, casi las medidas
        // del Highlander, toma su forma, solo o con la casa rodante, y el de
        // los Países Bajos, de 4,88 × 1,83 × 1,73 m, solo o con su remolque.
        "ficha-suv-toyota-highlander-2021"
        | "se-vgu-automovil"
        | "se-vgu-automovil-casa-rodante"
        | "nl-crow-automovil"
        | "nl-crow-automovil-caballos"
        | "nl-crow-automovil-remolque"
        // El de Chequia, de 4,74 × 1,76 × 1,66 m, también.
        | "cz-metodika-automovil"
        | "nl-crow-automovil-bote" => &HIGHLANDER,
        // Los turismos de diseño de Japón, de Corea y de China, de 2,0 m de
        // alto, y los de las WR-D polacas, de la N100 noruega y de las
        // Vejregler danesas y de Islandia, de más de 1,80 m, se modelan con la forma del
        // Land Cruiser (sus fichas de forma), y también el de la HBN
        // ucraniana.
        "ficha-suv-toyota-land-cruiser-48v-2026"
        | "pl-wrd31-automovil"
        // El de Irlanda, con el alto de ese SUV.
        | "ie-dngeo-automovil"
        | "no-n100-automovil"
        | "dk-vr-automovil"
        | "is-vhr-automovil"
        | "jp-kozorei-turismo"
        | "kr-gujo-turismo"
        | "lv-lvc-automovil"
        | "il-hanchayot-automovil"
        | "za-redbook-automovil"
        | "sk-ssc-automovil"
        | "gh-rdg-automovil"
        | "am-hhshn-automovil"
        // Los 4×4 de Mozambique y de Kenia, con la forma de la serie 70.
        | "mz-ane-utilitario"
        | "ke-rdm-utilitario"
        | "ua-hbn-automovil"
        | "tz-rgdm-automovil"
        // Los dos de Zambia, con la forma de ese SUV y la de la serie 70.
        | "zm-rda-automovil"
        | "zm-rda-utilitario"
        | "ng-fmw-automovil"
        // El de Malaui, con la forma de la serie 70.
        | "mw-lvrm-automovil"
        | "lt-r3601-automovil"
        // El 4×4 de Etiopía, con la forma de la serie 70.
        | "et-era-utilitario"
        // Los dos de Uganda, con la forma de ese SUV y la de la serie 70.
        | "ug-urdm-automovil"
        | "ug-urdm-utilitario"
        // El 4×4 de Sudán del Sur, con la forma de la serie 70.
        | "ss-mrb-utilitario"
        | "cn-jtg-d20-turismo" => &LAND_CRUISER,
        "ficha-suv-toyota-rav4-hybrid" => &RAV4,
        "redevu-auto-579"
        | "br-dnit-vp"
        | "au-austroads-automovil"
        | "au-austroads-automovil-remolque"
        | "tw-motc-automovil"
        | "hn-soptravi-automovil"
        | "aashto-p" => &DESIGN_LARGE,
        _ => &DESIGN_CAR,
    }
}

pub(super) fn draw(sketch: &mut Sketch<'_>, id: &str) {
    let p = profile(id);
    sketch.shell(p.flank, Role::Body);
    cabin(sketch, p.cabin, p.glass);
    let [front, roof_front, roof_back, back] = p.cabin;
    let tail = p.flank.last().unwrap().1;
    lamps(sketch, p.flank[0].1, tail);
    sketch.pair(&[
        (0.083, p.flank[0].1 * 0.76),
        (front - 0.045, p.glass[0] * 0.60),
    ]);
    sketch.pair(&[
        (front + 0.04, 0.91),
        (roof_front + 0.035, 0.885),
        (back - 0.016, 0.845),
    ]);
    match p.roof {
        Roof::Plain => sketch.line(&[
            (back + 0.025, -tail * 0.78),
            (back + 0.041, 0.0),
            (back + 0.025, tail * 0.78),
        ]),
        Roof::Hatch => sketch.line(&[(0.963, -tail * 0.63), (0.976, 0.0), (0.963, tail * 0.63)]),
        Roof::SplitGlass => sketch.line(&[
            (back - 0.059, -p.glass[2]),
            (back - 0.048, 0.0),
            (back - 0.059, p.glass[2]),
        ]),
        Roof::Rails => {
            let y = p.glass[1] * 0.82;
            sketch.pair(&[
                (roof_front + 0.022, y - 0.037),
                (roof_front + 0.042, y),
                (roof_back - 0.01, y),
                (roof_back + 0.01, y - 0.037),
            ]);
            sketch.rect(
                roof_front + 0.055,
                (roof_front + roof_back) * 0.51,
                y * 0.71,
                -y * 0.71,
            );
        }
    }
}

pub(super) fn cabin(sketch: &mut Sketch<'_>, ends: [f64; 4], width: [f64; 3]) {
    let [front, roof_front, roof_back, back] = ends;
    let [wind, roof, rear] = width;
    sketch.shell(
        &[
            (front, wind * 0.78),
            (front + 0.032, wind),
            (roof_front, roof),
            (roof_back, roof * 0.97),
            (back - 0.022, rear),
            (back, rear * 0.82),
        ],
        Role::Detail,
    );
    windscreen(sketch, front + 0.022, wind * 0.91, roof_front, roof);
    sketch.line(&[
        (roof_back, -roof * 0.97),
        (roof_back - 0.018, -roof * 0.60),
        (roof_back - 0.024, 0.0),
        (roof_back - 0.018, roof * 0.60),
        (roof_back, roof * 0.97),
    ]);
    let pillar = (roof_front + roof_back) * 0.5;
    sketch.pair(&[
        (roof_front, roof),
        (pillar, roof * 0.915),
        (roof_back + 0.022, roof * 0.94),
    ]);
    sketch.pair(&[(pillar, roof * 0.915), (pillar - 0.005, roof * 1.10)]);
}

pub(super) fn windscreen(
    sketch: &mut Sketch<'_>,
    front: f64,
    wind: f64,
    roof_front: f64,
    roof: f64,
) {
    sketch.line(&[
        (roof_front, -roof),
        (roof_front - 0.021, -roof * 0.57),
        (roof_front - 0.028, 0.0),
        (roof_front - 0.021, roof * 0.57),
        (roof_front, roof),
    ]);
    sketch.line(&[
        (front, -wind),
        (front - 0.014, -wind * 0.52),
        (front - 0.020, 0.0),
        (front - 0.014, wind * 0.52),
        (front, wind),
    ]);
}

pub(super) fn lamps(sketch: &mut Sketch<'_>, front: f64, rear: f64) {
    sketch.pair(&[
        (0.026, front * 0.78),
        (0.061, front * 1.03),
        (0.096, front * 1.07),
        (0.064, front * 0.84),
        (0.026, front * 0.78),
    ]);
    sketch.pair(&[
        (0.963, rear * 0.79),
        (0.924, rear * 1.06),
        (0.907, rear * 1.03),
        (0.948, rear * 0.80),
        (0.963, rear * 0.79),
    ]);
}
