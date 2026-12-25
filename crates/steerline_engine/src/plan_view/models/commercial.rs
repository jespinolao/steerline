//! Plantas de pickups, furgones, tolvas, buses y conjuntos de carga.

use super::{passenger, Role, Sketch};
use crate::plan_view::{drawbar_coupler, DRAWBAR_COUPLER, DRAWBAR_SPREAD};
use crate::Unit;

type Point = (f64, f64);

/// Comienzo de la caja, bordes de la cabina y semianchos del vidrio de una
/// pickup, en fracciones del largo y del semiancho (planta y modelo 3D).
pub(crate) fn pickup_cabin(double_cab: bool) -> (f64, [f64; 4], [f64; 3]) {
    // La cabina simple es la de la F-150: su ficha 3D cierra la cabina en
    // 0,5745 del largo y abre la caja en 0,5785 (`[pickup] gap`), donde caen
    // la cintura de la planta (`bed - 0.012`) y la línea de la caja
    // (`bed - 0.008`). Si cambia ese `gap`, cambia este valor.
    let bed = if double_cab { 0.692 } else { 0.5865 };
    (
        bed,
        [0.293, 0.414, bed - 0.071, bed - 0.023],
        [0.86, 0.75, 0.79],
    )
}

/// Fin del capó y de la cabina de un furgón de `length` metros, en
/// fracciones del largo (planta y modelo 3D).
pub(crate) fn van_cab(length: f64) -> (f64, f64) {
    ((1.0 / length), (2.55 / length).clamp(0.28, 0.52))
}

pub(super) fn pickup(sketch: &mut Sketch<'_>, double_cab: bool) {
    let (bed, cabin, glass) = pickup_cabin(double_cab);
    let (nose, shoulder) = if double_cab {
        (0.76, 0.92)
    } else {
        (0.85, 0.98)
    };
    sketch.shell(
        &[
            (0.0, nose),
            (0.04, shoulder),
            (0.18, 1.0),
            (0.35, 0.96),
            (bed - 0.045, 0.95),
            (bed - 0.012, 0.89),
            (bed + 0.016, 0.96),
            (0.81, 1.0),
            (0.98, 0.985),
            (1.0, 0.89),
        ],
        Role::Body,
    );
    passenger::cabin(sketch, cabin, glass);
    sketch.pair(&[(0.05, 0.51), (0.16, 0.61), (0.269, 0.68)]);
    sketch.line(&[(bed - 0.008, -0.88), (bed - 0.008, 0.88)]);
    sketch.rect(bed + 0.012, 0.964, -0.875, 0.875);
    // Piso de la caja con los dos pasos de rueda.
    let axle = sketch.unit.rear_axle.position / sketch.unit.length;
    let start = (axle - 0.038).clamp(bed + 0.035, 0.89);
    let end = (axle + 0.04).clamp(start + 0.013, 0.92);
    sketch.pair(&[
        (bed + 0.024, 0.755),
        (start - 0.014, 0.755),
        (start, 0.61),
        (end, 0.61),
        (end + 0.012, 0.755),
        (0.945, 0.755),
    ]);
    sketch.line(&[(0.945, -0.755), (0.945, 0.755)]);
    for y in [-0.42, 0.0, 0.42] {
        sketch.line(&[(bed + 0.037, y), (0.926, y)]);
    }
    passenger::lamps(sketch, nose, 0.87);
}

pub(super) fn van(sketch: &mut Sketch<'_>) {
    // La 42S comparte cabina en las dos batallas.
    let (nose, cab) = van_cab(sketch.unit.length);
    sketch.shell(
        &[
            (0.0, 0.71),
            (0.04, 0.91),
            (nose, 0.98),
            (cab, 1.0),
            (0.965, 1.0),
            (1.0, 0.84),
        ],
        Role::Body,
    );
    passenger::windscreen(sketch, nose + 0.015, 0.84, cab - 0.059, 0.77);
    sketch.line(&[(cab, -0.94), (cab - 0.02, 0.0), (cab, 0.94)]);
    sketch.shell(
        &[
            (cab + 0.007, 0.65),
            (cab + 0.045, 0.88),
            (0.947, 0.88),
            (0.978, 0.77),
        ],
        Role::Detail,
    );
    for y in [0.24, 0.46, 0.67] {
        sketch.pair(&[(cab + 0.052, y), (0.939, y)]);
    }
    sketch.line(&[(0.979, -0.80), (0.979, 0.80)]);
    sketch.line(&[(0.979, 0.0), (1.0, 0.0)]);
    sketch.pair(&[(cab + 0.04, 0.97), (cab + 0.20, 0.97), (cab + 0.22, 0.92)]);
    passenger::lamps(sketch, 0.71, 0.84);
}

pub(super) fn tipper(sketch: &mut Sketch<'_>, wide_cab: bool) {
    let l = sketch.unit.length;
    let width = sketch.unit.width;
    // Medidas de cabina y caja de la ficha Built to Go. Las piezas se
    // ubican dentro del largo y ancho total de cada variante.
    let (cab_width, tray_length, tray_width) = if wide_cab {
        (1.995, 3.60, 2.00)
    } else {
        (1.695, 3.00, 1.75)
    };
    let tray = (1.0 - (tray_length + 0.14) / l).clamp(0.32, 0.58);
    truck_cab(sketch, tray - 0.027, (cab_width / width).min(1.0), false);
    sketch.pair(&[(tray - 0.032, 0.37), (tray + 0.035, 0.37)]);
    sketch.shell(
        &[(tray, 0.92), (tray + 0.018, 1.0), (0.981, 1.0), (1.0, 0.97)],
        Role::Body,
    );
    let rim = (tray_width / width).min(0.95);
    sketch.rect(tray + 0.022, 0.979, -rim, rim);
    sketch.rect(tray + 0.062, 0.941, -rim * 0.82, rim * 0.82);
    sketch.line(&[(0.961, -rim), (0.961, rim)]);
    for n in [0.21, 0.42, 0.63, 0.84] {
        let x = tray + (1.0 - tray) * n;
        sketch.pair(&[(x, 0.987), (x, rim * 0.82)]);
    }
}

pub(super) fn mining(sketch: &mut Sketch<'_>, electric: bool) {
    // Caja y canopy, cotas de las láminas Dimensions de los modelos 798 AC y 777 (05).
    let (outer, inner, canopy, nose) = if electric {
        (9.639, 8.973, 10.103, 0.055)
    } else {
        (5.524, 5.197, 6.200, 0.045)
    };
    let rim = outer / sketch.unit.width;
    let inside = inner / sketch.unit.width;
    let canopy = canopy / sketch.unit.width;
    let bulkhead = if electric { 0.355 } else { 0.312 };

    // Plataforma del operador y escalera por delante del radiador.
    sketch.shape(
        [
            (0.0, 0.70),
            (0.0, 0.23),
            (0.045, 0.23),
            (0.045, -0.78),
            (0.115, -0.96),
            (0.22, -1.0),
            (0.365, -0.94),
            (0.39, -0.80),
            (0.39, 0.90),
            (0.337, 1.0),
            (0.087, 1.0),
            (0.045, 0.70),
        ],
        true,
        Role::Body,
    );
    // Bordes rectos de chapa, entrada más estrecha y labio de descarga abierto.
    sketch.shape(
        [
            (bulkhead, -0.89 * rim),
            (bulkhead + 0.045, -rim),
            (0.974, -rim),
            (1.0, -0.93 * rim),
            (1.0, 0.93 * rim),
            (0.974, rim),
            (bulkhead + 0.045, rim),
            (bulkhead, 0.89 * rim),
        ],
        true,
        Role::Body,
    );
    sketch.shape(
        [
            (nose, -0.91 * canopy),
            (nose + 0.025, -canopy),
            (bulkhead + 0.033, -0.97 * rim),
            (bulkhead + 0.042, -0.90 * rim),
            (bulkhead + 0.042, 0.90 * rim),
            (bulkhead + 0.033, 0.97 * rim),
            (nose + 0.025, canopy),
            (nose, 0.91 * canopy),
        ],
        true,
        Role::Detail,
    );
    sketch.line(&[
        (nose + 0.035, -canopy * 0.95),
        (nose + 0.035, canopy * 0.95),
    ]);
    sketch.pair(&[
        (bulkhead + 0.040, inside * 0.94),
        (bulkhead + 0.075, inside),
        (0.967, inside),
        (0.993, inside * 0.94),
    ]);
    sketch.pair(&[
        (bulkhead + 0.050, inside * 0.92),
        (bulkhead + 0.149, inside * 0.72),
        (0.843, inside * 0.72),
        (0.996, inside * 0.93),
    ]);
    sketch.line(&[
        (bulkhead + 0.149, -inside * 0.72),
        (bulkhead + 0.149, inside * 0.72),
    ]);
    sketch.line(&[(0.843, -inside * 0.72), (0.843, inside * 0.72)]);
    if !electric {
        // Pliegue longitudinal del piso Dual Slope.
        sketch.line(&[(bulkhead + 0.12, 0.0), (0.84, 0.0), (0.985, 0.0)]);
    }
    // Peldaños y baranda delantera, vistos por delante de la visera.
    for x in [0.010, 0.023, 0.036] {
        sketch.line(&[(x, 0.26), (x, 0.67)]);
    }
}

pub(super) fn mobile_crane(sketch: &mut Sketch<'_>) {
    let nose = 5.0 / sketch.unit.length;
    sketch.shape(
        [
            (nose, -0.84),
            (nose + 0.018, -1.0),
            (0.960, -1.0),
            (1.0, -0.88),
            (1.0, 0.88),
            (0.960, 1.0),
            (nose + 0.018, 1.0),
            (nose, 0.84),
        ],
        true,
        Role::Body,
    );
    sketch.shape(
        [
            (0.0, -0.16),
            (0.040, -0.16),
            (0.052, -0.21),
            (0.26, -0.235),
            (0.53, -0.26),
            (0.77, -0.31),
            (0.89, -0.36),
            (0.92, -0.30),
            (0.92, 0.30),
            (0.89, 0.36),
            (0.77, 0.31),
            (0.53, 0.26),
            (0.26, 0.235),
            (0.052, 0.21),
            (0.040, 0.16),
            (0.0, 0.16),
        ],
        true,
        Role::Body,
    );
    // Culata, contrapeso y techo de la cabina a la izquierda de la pluma.
    sketch.shape(
        [
            (0.843, -0.84),
            (0.947, -0.84),
            (0.974, -0.69),
            (0.974, 0.69),
            (0.947, 0.84),
            (0.843, 0.84),
        ],
        true,
        Role::Detail,
    );
    sketch.shape(
        [
            (0.498, 0.34),
            (0.52, 0.27),
            (0.652, 0.27),
            (0.674, 0.41),
            (0.674, 0.88),
            (0.655, 0.925),
            (0.498, 0.925),
        ],
        true,
        Role::Detail,
    );
    sketch.line(&[(0.521, 0.32), (0.516, 0.46), (0.516, 0.88)]);
    sketch.rect(0.645, 0.821, -0.85, -0.39);
    for x in [0.68, 0.71, 0.74, 0.77, 0.80] {
        sketch.line(&[(x, -0.79), (x, -0.46)]);
    }
    for (x, half) in [(0.046, 0.17), (0.071, 0.21), (0.098, 0.21), (0.128, 0.213)] {
        sketch.line(&[(x, -half), (x, half)]);
    }
    // Estabilizadores recogidos en el ancho de transporte.
    for x in [nose + 0.022, 0.946] {
        sketch.rect(x, x + 0.022, -0.98, -0.82);
        sketch.rect(x, x + 0.022, 0.82, 0.98);
    }
}

pub(super) fn backhoe(sketch: &mut Sketch<'_>) {
    // 1. Balde cargador frontal (define el frente x=0 y el ancho total ±1).
    sketch.shape(
        [(0.0, -1.0), (0.132, -1.0), (0.132, 1.0), (0.0, 1.0)],
        true,
        Role::Body,
    );
    // 2. Cuerpo del tractor: contrapeso, capó motor, cabina y guardabarros traseros.
    sketch.shape(
        [
            (0.215, -0.34),
            (0.245, -0.40),
            (0.380, -0.44),
            (0.415, -0.76),
            (0.680, -0.76),
            (0.735, -0.44),
            (0.735, 0.44),
            (0.680, 0.76),
            (0.415, 0.76),
            (0.380, 0.44),
            (0.245, 0.40),
            (0.215, 0.34),
        ],
        true,
        Role::Body,
    );
    // 3. Pluma retroexcavadora plegada y cuchara trasera hasta la cola x=1.
    sketch.shape(
        [
            (0.735, -0.22),
            (0.895, -0.22),
            (0.915, -0.27),
            (1.0, -0.27),
            (1.0, 0.27),
            (0.915, 0.27),
            (0.895, 0.22),
            (0.735, 0.22),
        ],
        true,
        Role::Body,
    );
    // Brazos cargadores y barra transversal.
    for side in [-1.0, 1.0] {
        sketch.rect(0.118, 0.420, side * 0.48 - 0.055, side * 0.48 + 0.055);
    }
    sketch.line(&[(0.200, -0.48), (0.200, 0.48)]);
    // Techo de cabina y parabrisas.
    sketch.rect(0.430, 0.655, -0.58, 0.58);
    sketch.line(&[(0.455, -0.52), (0.455, 0.52)]);
    sketch.line(&[(0.630, -0.52), (0.630, 0.52)]);
    // Estabilizadores traseros plegados.
    for side in [-1.0, 1.0] {
        sketch.rect(0.665, 0.728, side * 0.72 - 0.09, side * 0.72 + 0.09);
    }
    // Línea central de la pluma trasera y dientes del balde.
    sketch.line(&[(0.735, 0.0), (0.915, 0.0)]);
    sketch.line(&[(0.025, -0.96), (0.025, 0.96)]);
}

/// Puntos de una circunferencia de centro `c` y radio `r` en `n` lados.
fn ring(c: Point, r: f64, n: u32) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * f64::from(i) / f64::from(n);
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

/// Manitou MT 625 H con la pluma retraída, en metros y con las cotas de su
/// modelo 3D (`model_3d/manipulador.rs`), de adelante hacia atrás: las
/// horquillas de 1,200 × 0,125 m con su talón, el portahorquillas de 1,08 m
/// y el enganche rápido; el bastidor delantero entre las ruedas, que van a
/// todo el ancho bajo sus guardabarros; la cabina a la izquierda, con el
/// parabrisas, el vidrio trasero y la baliza; la pluma de dos tramos al
/// medio, del collar de la boca a la torre trasera; el capó a la derecha,
/// con su lomo, el prefiltro, los faros y el espejo; y la torre con los
/// pilotos en sus brazos.
pub(super) fn telehandler(sketch: &mut Sketch<'_>) {
    /// Radio de los neumáticos 12-16.5 (`tyre_diameters`).
    const TYRE: f64 = 0.4155;
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width / 2.0);
    let front = unit.steer_axle.as_ref().map_or(2.191, |a| a.position);
    let rear = unit.rear_axle.position;
    let m = |points: &[Point]| -> Vec<Point> {
        points.iter().map(|&(x, y)| (x / l, y / half)).collect()
    };
    // Los guardabarros, apenas mayores que las ruedas, se dibujan con ellas:
    // la carrocería las rodea por su cara interior.
    let (ff, fb) = (front - TYRE, front + TYRE);
    let (rf, rb) = (rear - TYRE, rear + TYRE);
    let fender = unit.rear_axle.track / 2.0 - unit.rear_axle.tyre_width / 2.0;

    // Horquillas, portahorquillas y la máquina con el enganche rápido.
    for side in [-1.0, 1.0] {
        let (a, b) = (side * 0.3825, side * 0.5075);
        sketch.shape(
            m(&[(0.0, a), (1.245, a), (1.245, b), (0.0, b)]),
            true,
            Role::Body,
        );
        sketch.shape(m(&[(1.2, a), (1.2, b)]), false, Role::Detail);
    }
    sketch.shape(
        m(&[(1.245, -0.54), (1.315, -0.54), (1.315, 0.54), (1.245, 0.54)]),
        true,
        Role::Body,
    );
    sketch.shape(
        m(&[
            (1.315, 0.040),
            (1.62, 0.040),
            (1.62, 0.004),
            (1.96, 0.004),
            (1.96, fender),
            (ff, fender),
            (ff, half),
            (fb, half),
            (fb, 0.870),
            (3.00, 0.870),
            (3.00, 0.90),
            (3.45, 0.90),
            (3.45, 0.870),
            (rf, 0.870),
            (rf, half),
            (rb, half),
            (rb, 0.68),
            (5.07, 0.68),
            (5.07, 0.35),
            (l, 0.35),
            (l, -0.35),
            (5.07, -0.35),
            (5.07, -0.68),
            (rb, -0.68),
            (rb, -half),
            (rf, -half),
            (rf, -0.88),
            (fb, -0.88),
            (fb, -half),
            (ff, -half),
            (ff, -fender),
            (1.96, -fender),
            (1.96, -0.216),
            (1.62, -0.216),
            (1.62, -0.252),
            (1.315, -0.252),
        ]),
        true,
        Role::Body,
    );
    let mut line = |points: &[Point]| sketch.shape(m(points), false, Role::Detail);
    // Placas del enganche rápido y bastidor delantero a los lados de la
    // pluma.
    line(&[(1.315, 0.008), (1.62, 0.008)]);
    line(&[(1.315, -0.220), (1.62, -0.220)]);
    line(&[(1.96, 0.42), (2.40, 0.42), (2.40, 0.039)]);
    line(&[(1.96, -0.42), (2.28, -0.42)]);
    // Tramo interior de la pluma, collar de la boca y tramo exterior hasta
    // la torre.
    line(&[(1.96, 0.004), (2.08, 0.004)]);
    line(&[(1.96, -0.216), (2.08, -0.216)]);
    line(&[(2.17, 0.039), (4.22, 0.039), (4.22, -0.251), (2.17, -0.251)]);
    sketch.shape(
        m(&[(2.08, -0.261), (2.17, -0.261), (2.17, 0.049), (2.08, 0.049)]),
        true,
        Role::Detail,
    );
    // Cabina: su costado, el parabrisas, el vidrio trasero y la baliza.
    let mut line = |points: &[Point]| sketch.shape(m(points), false, Role::Detail);
    line(&[
        (fb, 0.870),
        (2.555, 0.870),
        (2.555, 0.075),
        (4.20, 0.075),
        (4.20, 0.870),
        (rf, 0.870),
    ]);
    line(&[(3.00, 0.870), (3.45, 0.870)]);
    line(&[(4.20, 0.12), (4.14, 0.12), (4.14, 0.825), (4.20, 0.825)]);
    sketch.shape(
        m(&[(2.60, 0.12), (2.97, 0.12), (2.97, 0.825), (2.60, 0.825)]),
        true,
        Role::Detail,
    );
    for r in [0.065, 0.055] {
        sketch.shape(m(&ring((3.605, 0.72), r, 24)), true, Role::Detail);
    }
    // Capó con su lomo, el prefiltro, los faros y el espejo en su brazo. Su
    // costado interior corre 1,9 cm junto a la pluma: lo dibuja la pluma.
    let mut line = |points: &[Point]| sketch.shape(m(points), false, Role::Detail);
    line(&[
        (fb, -0.88),
        (2.60, -0.88),
        (2.40, -0.86),
        (2.28, -0.80),
        (2.28, -0.251),
    ]);
    line(&[(rf, -0.88), (4.15, -0.88), (4.30, -0.86), (4.30, -0.35)]);
    line(&[
        (2.28, -0.73),
        (2.40, -0.79),
        (2.60, -0.81),
        (4.15, -0.81),
        (4.30, -0.79),
    ]);
    line(&[(2.28, -0.80), (2.24, -0.80), (2.24, -0.57), (2.28, -0.57)]);
    line(&[(2.19, -0.837), (2.28, -0.811)]);
    sketch.shape(m(&ring((4.10, -0.62), 0.085, 20)), true, Role::Detail);
    sketch.shape(
        m(&[(2.13, -0.905), (2.19, -0.905), (2.19, -0.79), (2.13, -0.79)]),
        true,
        Role::Detail,
    );
    // Torre trasera: su frente a los lados de la pluma, el bisel de su
    // techo y los pilotos en sus brazos.
    let mut line = |points: &[Point]| sketch.shape(m(points), false, Role::Detail);
    line(&[(5.07, 0.35), (4.22, 0.35), (4.22, 0.039)]);
    line(&[(4.22, -0.251), (4.22, -0.35), (5.07, -0.35)]);
    line(&[(l - 0.144, -0.35), (l - 0.144, 0.35)]);
    for side in [-1.0, 1.0] {
        line(&[
            (4.98, side * 0.68),
            (4.98, side * 0.47),
            (5.07, side * 0.47),
        ]);
        line(&[(5.04, side * 0.47), (5.04, side * 0.68)]);
    }
}

/// El arco de la circunferencia de centro `c` y radio `r` que queda delante
/// de `x` (por el frente), en `n` tramos; vacío si no asoma.
fn arc_ahead(c: Point, r: f64, x: f64, n: u32) -> Vec<Point> {
    let k = (x - c.0) / r;
    if k <= -1.0 {
        return Vec::new();
    }
    let from = k.min(1.0).acos();
    let sweep = std::f64::consts::TAU - 2.0 * from;
    (0..=n)
        .map(|i| {
            let a = from + sweep * f64::from(i) / f64::from(n);
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

/// Schmidt Swingo 200+ de 2 cepillos, en metros y con las cotas de su
/// modelo 3D (`model_3d/barredora.rs`): los dos cepillos de 0,850 m, el
/// derecho adelante y el izquierdo 0,30 m más atrás, cada uno 0,225 m fuera
/// del eje, con su plato y su motor donde asoman ante el techo; la cabina,
/// con el techo por delante y las esquinas delanteras achaflanadas, y los
/// espejos; la tapa de la tolva, que se afina hacia su punta en la cola; y la
/// franja a todo el ancho bajo la tolva, con las esquinas traseras
/// achaflanadas.
pub(super) fn sweeper(sketch: &mut Sketch<'_>) {
    /// Radio de las puntas de las cerdas y del plato de cada cepillo.
    const TIP: f64 = 0.425;
    const PLATE: f64 = 0.265;
    /// Frente del techo, por delante de la cabina.
    const ROOF: f64 = 0.49;
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width / 2.0);
    let m = |points: &[Point]| -> Vec<Point> {
        points.iter().map(|&(x, y)| (x / l, y / half)).collect()
    };
    // Cepillos: las puntas de las cerdas enteras, como las ruedas; el plato
    // y el motor, donde asoman ante el techo.
    for (xc, yc) in [(0.425, -0.225), (0.725, 0.225)] {
        sketch.shape(m(&ring((xc, yc), TIP, 48)), true, Role::Body);
        for (c, r) in [((xc, yc), PLATE), ((xc + 0.03, yc), 0.075)] {
            let arc = arc_ahead(c, r, ROOF, 24);
            if arc.len() > 1 {
                sketch.shape(m(&arc), false, Role::Detail);
            }
        }
    }
    let lid = |x: f64| 0.585 + (x - 4.36) * (0.550 - 0.585) / (l - 4.36);
    let left = [
        (ROOF, 0.60),
        (0.56, 0.60),
        (0.58, 0.62),
        (1.885, 0.62),
        (1.885, half),
        (4.31, half),
        (4.37, half - 0.06),
        (l, lid(l)),
    ];
    sketch.shape(
        m(&left
            .iter()
            .copied()
            .chain(left.iter().rev().map(|&(x, y)| (x, -y)))
            .collect::<Vec<_>>()),
        true,
        Role::Body,
    );
    for side in [-1.0, 1.0] {
        // Costado de la tapa de la tolva (el del techo va 2 cm dentro del de
        // la cabina: lo dibuja la cabina), y espejo en su brazo.
        sketch.shape(
            m(&[
                (1.885, side * 0.60),
                (4.05, side * 0.60),
                (4.37, side * (half - 0.06)),
            ]),
            false,
            Role::Detail,
        );
        sketch.shape(
            m(&[
                (0.40, side * 0.555),
                (0.45, side * 0.555),
                (0.45, side * 0.645),
                (0.40, side * 0.645),
            ]),
            true,
            Role::Detail,
        );
        sketch.shape(
            m(&[(0.45, side * 0.6127), (ROOF, side * 0.6081)]),
            false,
            Role::Detail,
        );
    }
    // Fondo del techo, sobre el frente de la tolva.
    sketch.shape(m(&[(1.885, -0.62), (1.885, 0.62)]), false, Role::Detail);
}

pub(super) fn motorcycle(sketch: &mut Sketch<'_>) {
    // Silueta en planta de motocicleta: frente de neumático/tapabarros (x=0),
    // manubrio completo (±1.0), estanque esculpido, cintura estrecha y colín/portapatente (x=1).
    sketch.shape(
        [
            (0.0, -0.15),
            (0.16, -0.22),
            (0.245, -1.0),
            (0.295, -1.0),
            (0.285, -0.34),
            (0.38, -0.62),
            (0.50, -0.44),
            (0.68, -0.36),
            (0.86, -0.28),
            (1.0, -0.14),
            (1.0, 0.14),
            (0.86, 0.28),
            (0.68, 0.36),
            (0.50, 0.44),
            (0.38, 0.62),
            (0.285, 0.34),
            (0.295, 1.0),
            (0.245, 1.0),
            (0.16, 0.22),
            (0.0, 0.15),
        ],
        true,
        Role::Body,
    );
    // Manubrio transversal, lomo del estanque y asiento biplaza.
    sketch.line(&[(0.270, -0.96), (0.270, 0.96)]);
    sketch.rect(0.29, 0.51, -0.30, 0.30);
    sketch.rect(0.51, 0.85, -0.24, 0.24);
}

pub(super) fn scooter(sketch: &mut Sketch<'_>) {
    // Silueta en planta de maxi-scooter (Honda PCX160): guardabarros delantero (x=0),
    // escudo envolvente, manubrio completo (±1.0), reposapiés anchos y carrocería trasera (x=1).
    sketch.shape(
        [
            (0.0, -0.16),
            (0.11, -0.24),
            (0.19, -0.68),
            (0.265, -1.0),
            (0.310, -1.0),
            (0.305, -0.66),
            (0.58, -0.64),
            (0.84, -0.52),
            (0.94, -0.32),
            (1.0, -0.22),
            (1.0, 0.22),
            (0.94, 0.32),
            (0.84, 0.52),
            (0.58, 0.64),
            (0.305, 0.66),
            (0.310, 1.0),
            (0.265, 1.0),
            (0.19, 0.68),
            (0.11, 0.24),
            (0.0, 0.16),
        ],
        true,
        Role::Body,
    );
    // Parabrisas curvo, manubrio carenado, túnel central y asiento biplaza largo.
    sketch.rect(0.15, 0.27, -0.48, 0.48);
    sketch.line(&[(0.285, -0.96), (0.285, 0.96)]);
    sketch.rect(0.34, 0.52, -0.28, 0.28);
    sketch.rect(0.47, 0.90, -0.46, 0.46);
}

pub(super) fn forklift(sketch: &mut Sketch<'_>) {
    // Silueta en planta de grúa horquilla contrapesada Linde H25 D (Serie 1202):
    // dos horquillas de 1,000 m (x = 0..0.270), carro portahorquillas y mástil
    // dúplex, guardabarros delanteros ensanchados (±1.0 = b1), flancos rectos de
    // chasis y contrapeso trasero redondeado hasta x = 1.0.
    sketch.shape(
        [
            (0.0, -0.56),
            (0.0, -0.39),
            (0.270, -0.39),
            (0.270, 0.39),
            (0.0, 0.39),
            (0.0, 0.56),
            (0.270, 0.56),
            (0.275, 0.88),
            (0.305, 0.88),
            (0.320, 1.0),
            (0.465, 1.0),
            (0.480, 0.996),
            (0.865, 0.996),
            (0.935, 0.88),
            (0.982, 0.62),
            (1.0, 0.24),
            (1.0, -0.24),
            (0.982, -0.62),
            (0.935, -0.88),
            (0.865, -0.996),
            (0.480, -0.996),
            (0.465, -1.0),
            (0.320, -1.0),
            (0.305, -0.88),
            (0.275, -0.88),
            (0.270, -0.56),
        ],
        true,
        Role::Body,
    );
    // Carro portahorquillas, vigas del mástil de vista libre, techo protector FOPS con barras
    // longitudinales y capó motor con asiento desplazado.
    sketch.rect(0.275, 0.302, -0.88, 0.88);
    sketch.rect(0.310, 0.352, -0.58, -0.34);
    sketch.rect(0.310, 0.352, 0.34, 0.58);
    sketch.rect(0.440, 0.805, -0.89, 0.89);
    for y in [-0.62, -0.31, 0.0, 0.31, 0.62] {
        sketch.line(&[(0.455, y), (0.785, y)]);
    }
    sketch.rect(0.575, 0.745, -0.44, 0.44);
}

pub(super) fn skid_steer(sketch: &mut Sketch<'_>) {
    // Silueta en planta del minicargador Bobcat S650: cucharón delantero de ancho
    // total N = 1,880 m (±1.0 en x = 0..0.215), estrechamiento hacia el bastidor
    // entre neumáticos Q = 1,832 m, brazos laterales de elevación vertical, cabina
    // central ROPS/FOPS y portalón trasero redondeado hasta x = 1.0.
    sketch.shape(
        [
            (0.0, -1.0),
            (0.210, -1.0),
            (0.225, -0.78),
            (0.265, -0.62),
            (0.845, -0.62),
            (0.865, -0.88),
            (0.955, -0.88),
            (0.988, -0.74),
            (1.0, -0.42),
            (1.0, 0.42),
            (0.988, 0.74),
            (0.955, 0.88),
            (0.865, 0.88),
            (0.845, 0.62),
            (0.265, 0.62),
            (0.225, 0.78),
            (0.210, 1.0),
            (0.0, 1.0),
        ],
        true,
        Role::Body,
    );
    // Cucharón estándar con filo biselado, brazos laterales de carga, cabina con
    // lucarna FOPS y rejilla superior trasera del motor Kubota.
    sketch.rect(0.025, 0.205, -0.96, 0.96);
    sketch.rect(0.235, 0.885, -0.58, -0.44);
    sketch.rect(0.235, 0.885, 0.44, 0.58);
    sketch.rect(0.320, 0.725, -0.42, 0.42);
    sketch.rect(0.415, 0.605, -0.28, 0.28);
    sketch.rect(0.765, 0.945, -0.46, 0.46);
}

pub(super) fn tandem_roller(sketch: &mut Sketch<'_>) {
    // Silueta en planta del rodillo tándem articulado Dynapac CC1400 VI (manual
    // 4812164501, pp. 17 y 19), en el ancho de cálculo (el de la máquina más el
    // off-set a cada lado): los dos tambores y sus bastidores (±0.917), las
    // horquillas rojas, algo adelantadas respecto de cada eje (±1.0), y la
    // hendidura de la unión de dirección, entre el capó (x = 1,390 m) y la
    // plataforma (x = 1,530 m).
    sketch.shape(
        [
            (0.0, -0.917),
            (0.052, -0.917),
            (0.058, -1.0),
            (0.237, -1.0),
            (0.243, -0.917),
            (0.487, -0.917),
            (0.493, -0.42),
            (0.530, -0.42),
            (0.536, -0.917),
            (0.743, -0.917),
            (0.749, -1.0),
            (0.928, -1.0),
            (0.934, -0.917),
            (1.0, -0.917),
            (1.0, 0.917),
            (0.934, 0.917),
            (0.928, 1.0),
            (0.749, 1.0),
            (0.743, 0.917),
            (0.536, 0.917),
            (0.530, 0.42),
            (0.493, 0.42),
            (0.487, 0.917),
            (0.243, 0.917),
            (0.237, 1.0),
            (0.058, 1.0),
            (0.052, 0.917),
            (0.0, 0.917),
        ],
        true,
        Role::Body,
    );
    // Capó, consola con el volante, cuerpo bajo el asiento, asiento y ROPS.
    sketch.rect(0.012, 0.487, -0.826, 0.826);
    sketch.rect(0.545, 0.684, -0.22, 0.22);
    sketch.rect(0.696, 0.919, -0.795, 0.795);
    sketch.rect(0.712, 0.892, -0.385, 0.385);
    sketch.rect(0.803, 0.952, -0.736, 0.736);
}

pub(super) fn enduro_motorcycle(sketch: &mut Sketch<'_>) {
    // Silueta en planta de motocicleta doble propósito (Honda CRF250L): neumático delantero 21" (x=0),
    // guardabarros alto MX, manubrio ancho con travesaño (±1.0), aletas de radiador, asiento largo
    // estrecho, portanúmeros traseros (con abultamiento derecho para el escape alto) y cola (x=1).
    sketch.shape(
        [
            (0.0, -0.10),
            (0.15, -0.18),
            (0.255, -1.0),
            (0.295, -1.0),
            (0.288, -0.30),
            (0.35, -0.52),
            (0.48, -0.34),
            (0.66, -0.32),
            (0.78, -0.46),
            (0.90, -0.26),
            (1.0, -0.14),
            (1.0, 0.14),
            (0.90, 0.24),
            (0.78, 0.36),
            (0.66, 0.32),
            (0.48, 0.34),
            (0.35, 0.52),
            (0.288, 0.30),
            (0.295, 1.0),
            (0.255, 1.0),
            (0.15, 0.18),
            (0.0, 0.10),
        ],
        true,
        Role::Body,
    );
    // Manubrio con travesaño central, guardabarros MX, estanque estrecho y asiento enduro corrido.
    sketch.line(&[(0.275, -0.96), (0.275, 0.96)]);
    sketch.rect(0.06, 0.24, -0.16, 0.16);
    sketch.rect(0.31, 0.46, -0.24, 0.24);
    sketch.rect(0.44, 0.84, -0.20, 0.20);
}

pub(super) fn tricycle(sketch: &mut Sketch<'_>) {
    // Silueta en planta del triciclo techado Honda Gyro Canopy (2BH-TA03): rueda delantera 12" (x=0),
    // carenado frontal y espejos (±1.0), techo rígido panorámico, cintura de piso plano y plataforma
    // trasera de reparto sobre dos ruedas de 8" con guardabarros (±1.0) hasta x=1.
    sketch.shape(
        [
            (0.0, -0.18),
            (0.08, -0.58),
            (0.22, -0.86),
            (0.27, -1.0),
            (0.32, -1.0),
            (0.33, -0.84),
            (0.68, -0.80),
            (0.73, -0.98),
            (0.97, -0.98),
            (1.0, -0.90),
            (1.0, 0.90),
            (0.97, 0.98),
            (0.73, 0.98),
            (0.68, 0.80),
            (0.33, 0.84),
            (0.32, 1.0),
            (0.27, 1.0),
            (0.22, 0.86),
            (0.08, 0.58),
            (0.0, 0.18),
        ],
        true,
        Role::Body,
    );
    // Parabrisas delantero curvo, contorno del techo rígido y plataforma plana trasera con nervaduras.
    sketch.rect(0.11, 0.32, -0.76, 0.76);
    sketch.rect(0.32, 0.74, -0.78, 0.78);
    sketch.rect(0.75, 0.97, -0.88, 0.88);
    for y in [-0.45, 0.0, 0.45] {
        sketch.line(&[(0.77, y), (0.95, y)]);
    }
}

pub(super) fn bicycle(sketch: &mut Sketch<'_>) {
    // Silueta en planta de la bicicleta estándar (1,80 × 0,75 m): neumático 700C delantero (x=0),
    // ancho del ciclista a la altura del manubrio (±1.0), cuadro delgado con pedales/sillín y
    // guardabarros/portabultos trasero (x=1).
    sketch.shape(
        [
            (0.0, -0.07),
            (0.24, -0.10),
            (0.285, -1.0),
            (0.315, -1.0),
            (0.310, -0.12),
            (0.50, -0.46),
            (0.56, -0.46),
            (0.58, -0.26),
            (0.70, -0.28),
            (0.76, -0.24),
            (1.0, -0.12),
            (1.0, 0.12),
            (0.76, 0.24),
            (0.70, 0.28),
            (0.58, 0.26),
            (0.56, 0.46),
            (0.50, 0.46),
            (0.310, 0.12),
            (0.315, 1.0),
            (0.285, 1.0),
            (0.24, 0.10),
            (0.0, 0.07),
        ],
        true,
        Role::Body,
    );
    sketch.line(&[(0.298, -0.96), (0.298, 0.96)]);
    sketch.line(&[(0.26, 0.0), (0.62, 0.0)]);
    sketch.rect(0.55, 0.69, -0.26, 0.26);
    sketch.rect(0.69, 0.98, -0.22, 0.22);
}

pub(super) fn ambulance_sprinter(sketch: &mut Sketch<'_>) {
    // Ambulancia Mercedes-Benz Sprinter 419 CDI L3H2: morro redondeado, módulo sanitario,
    // barra de balizas azules delantera, domo de ventilación y doble puerta trasera.
    sketch.shell(
        &[
            (0.0, 0.84),
            (0.045, 0.94),
            (0.125, 1.0),
            (0.985, 1.0),
            (1.0, 0.94),
        ],
        Role::Body,
    );
    passenger::windscreen(sketch, 0.130, 0.82, 0.228, 0.78);
    sketch.rect(0.300, 0.342, -0.76, 0.76);
    sketch.rect(0.510, 0.665, -0.46, 0.46);
    sketch.rect(0.930, 0.985, -0.80, 0.80);
    sketch.line(&[(0.985, 0.0), (1.0, 0.0)]);
}

pub(super) fn aerial_ladder(sketch: &mut Sketch<'_>) {
    // Rosenbauer L32A-XS sobre MB Econic 2635 6×2/4 (10,35 m), en metros desde el frente,
    // como su modelo 3D: la cesta HR-MF 500 sobresale 1,20 m del frente de la cabina baja,
    // que mide 2,28 m; carrocería con persianas hasta la cola.
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    sketch.shape(
        [
            (0.0, -0.72),
            (x(1.19), -0.72),
            (x(1.20), -0.90),
            (x(1.30), -0.98),
            (x(3.48), -0.98),
            (x(3.53), -1.0),
            (0.985, -1.0),
            (1.0, -0.92),
            (1.0, 0.92),
            (0.985, 1.0),
            (x(3.53), 1.0),
            (x(3.48), 0.98),
            (x(1.30), 0.98),
            (x(1.20), 0.90),
            (x(1.19), 0.72),
            (0.0, 0.72),
        ],
        true,
        Role::Body,
    );
    // Piso de la cesta, escala de cinco tramos y corona de la torreta sobre el eje de
    // arrastre.
    sketch.rect(0.006, x(1.27), -0.66, 0.66);
    sketch.rect(x(1.333), x(10.15), -0.42, 0.42);
    for k in 0..9 {
        let rung = x(1.745) + f64::from(k) * 0.0875;
        sketch.line(&[(rung, -0.38), (rung, 0.38)]);
    }
    sketch.rect(x(7.719), x(9.264), -0.60, 0.60);
}

pub(super) fn refuse_truck(sketch: &mut Sketch<'_>) {
    // Recolector FAUN VARIOPRESS 22 m³ sobre MB Econic 2630 L 6×2/4 ENA
    // (10,68 m), en metros desde el frente: cabina alta de 2,065 m, caja
    // desde 2,49 m con la arista del portón arriba en 6,65 m, portón hasta
    // 9,555 m, alzacontenedores hasta 10,10 m y sus dos topes de goma hasta
    // la cola.
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    truck_cab(sketch, x(2.065), 0.957, false);
    sketch.shape(
        [
            (x(2.49), -0.96),
            (x(2.51), -1.0),
            (x(9.535), -1.0),
            (x(9.555), -0.96),
            (x(9.555), -0.70),
            (x(10.10), -0.70),
            (x(10.10), -0.65),
            (1.0, -0.65),
            (1.0, -0.45),
            (x(10.10), -0.45),
            (x(10.10), 0.45),
            (1.0, 0.45),
            (1.0, 0.65),
            (x(10.10), 0.65),
            (x(10.10), 0.70),
            (x(9.555), 0.70),
            (x(9.555), 0.96),
            (x(9.535), 1.0),
            (x(2.51), 1.0),
            (x(2.49), 0.96),
        ],
        true,
        Role::Body,
    );
    // Techo de la caja y arista del portón.
    sketch.rect(x(2.60), x(6.55), -0.88, 0.88);
    sketch.line(&[(x(6.65), -0.96), (x(6.65), 0.96)]);
}

pub(super) fn concrete_mixer(sketch: &mut Sketch<'_>) {
    // Hormigonera Liebherr HTM 905 sobre MB Arocs 3236 B 8×4/4 (9,80 m), en metros desde el
    // frente, como su modelo 3D: cabina corta de 1,62 m y 2,30 m de ancho, estanque de agua
    // transversal desde 2,06 m, guardabarros del segundo eje y del tándem al ancho del
    // vehículo, tambor de 2,32 m de diámetro desde 2,80 m, tolva, defensa trasera, escalera
    // con su plataforma a la izquierda y canaleta plegada hasta la cola.
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    truck_cab(sketch, x(1.62), 0.92, false);
    sketch.shape(
        [
            (x(2.06), -0.80),
            (x(2.60), -0.80),
            (x(2.60), -1.0),
            (x(3.90), -1.0),
            (x(3.90), -0.93),
            (x(4.80), -0.93),
            (x(6.00), -0.79),
            (x(6.00), -1.0),
            (x(8.66), -1.0),
            (x(8.66), -0.86),
            (x(9.20), -0.86),
            (x(9.20), -0.18),
            (1.0, -0.18),
            (1.0, 0.18),
            (x(9.52), 0.18),
            (x(9.52), 0.86),
            (x(8.66), 0.86),
            (x(8.66), 1.0),
            (x(6.00), 1.0),
            (x(6.00), 0.79),
            (x(4.80), 0.93),
            (x(3.90), 0.93),
            (x(3.90), 1.0),
            (x(2.60), 1.0),
            (x(2.60), 0.80),
            (x(2.06), 0.80),
        ],
        true,
        Role::Body,
    );
    // Silueta del tambor, su anillo de rodadura y la tolva.
    sketch.shell(
        &[
            (x(2.80), 0.50),
            (x(3.40), 0.84),
            (x(3.79), 0.93),
            (x(4.78), 0.93),
            (x(7.60), 0.59),
            (x(8.40), 0.40),
        ],
        Role::Detail,
    );
    sketch.line(&[(x(7.72), -0.63), (x(7.72), 0.63)]);
    sketch.rect(x(8.075), x(8.975), -0.464, 0.464);
}

pub(super) fn converter_dolly(sketch: &mut Sketch<'_>) {
    // Antetren convertidor («converter dolly») de un eje para el WB-20D: argolla delantera en x=0,
    // lanza triangular en A, guardabarros laterales (±1.0) sobre el eje y plato de quinta rueda.
    sketch.shape(
        [
            (0.0, -0.08),
            (0.55, -0.38),
            (0.58, -1.0),
            (0.98, -1.0),
            (1.0, -0.44),
            (1.0, 0.44),
            (0.98, 1.0),
            (0.58, 1.0),
            (0.55, 0.38),
            (0.0, 0.08),
        ],
        true,
        Role::Body,
    );
    sketch.rect(0.64, 0.93, -0.44, 0.44);
}

/// Antetren convertidor de dos ejes de los tractos con semirremolque y
/// remolque de la SCT, y de un eje de los del DG-2018: el del WB-20D
/// (`converter_dolly`) con los ejes de su grupo (`group`, desde el eje
/// equivalente). Sus cotas, en metros, son las de aquel desde su eje (2,13 m
/// de 2,68): el fin de la lanza 0,656 m y el frente de los guardabarros
/// 0,5756 m delante del primer eje, la cola de los guardabarros 0,4964 m
/// detrás del último y la quinta rueda de 0,4148 m delante a 0,3624 m detrás
/// del eje equivalente, el centro del tándem; la barra trasera, en la cola.
pub(super) fn tandem_converter_dolly(sketch: &mut Sketch<'_>, group: &[f64]) {
    let length = sketch.unit.length;
    let axle = sketch.unit.rear_axle.position;
    let first = axle + group.first().copied().unwrap_or(0.0);
    let last = axle + group.last().copied().unwrap_or(0.0);
    let at = |x: f64| x / length;
    let (bar, fender_front, fender_rear) =
        (at(first - 0.656), at(first - 0.5756), at(last + 0.4964));
    sketch.shape(
        [
            (0.0, -0.08),
            (bar, -0.38),
            (fender_front, -1.0),
            (fender_rear, -1.0),
            (1.0, -0.44),
            (1.0, 0.44),
            (fender_rear, 1.0),
            (fender_front, 1.0),
            (bar, 0.38),
            (0.0, 0.08),
        ],
        true,
        Role::Body,
    );
    sketch.rect(at(axle - 0.4148), at(axle + 0.3624), -0.44, 0.44);
}

pub(super) fn heavy_tractor(sketch: &mut Sketch<'_>) {
    // Tractocamión pesado Kenworth T880 6×4 Day Cab con capó largo, torre protectora y tándem trasero.
    sketch.shape(
        [
            (0.0, -0.84),
            (0.11, -1.0),
            (0.24, -1.0),
            (0.26, -0.90),
            (0.41, -0.90),
            (0.42, -0.82),
            (0.66, -0.82),
            (0.68, -1.0),
            (0.98, -1.0),
            (1.0, -0.48),
            (1.0, 0.48),
            (0.98, 1.0),
            (0.68, 1.0),
            (0.66, 0.82),
            (0.42, 0.82),
            (0.41, 0.90),
            (0.26, 0.90),
            (0.24, 1.0),
            (0.11, 1.0),
            (0.0, 0.84),
        ],
        true,
        Role::Body,
    );
    sketch.rect(0.02, 0.22, -0.58, 0.58);
    sketch.rect(0.22, 0.41, -0.86, 0.86);
    sketch.rect(0.428, 0.452, -0.82, 0.82); // Headache rack
    sketch.rect(0.76, 0.88, -0.45, 0.45); // Quinta rueda
}

/// Cama baja Fontaine Magnitude 55H de 3 ejes (53 pies). Su contorno, del
/// cuello de cisne a la cama a todo el ancho, es el que siguen los cascos de
/// la cama y del travesaño trasero de su modelo 3D: no cambia. Dentro, con
/// las cotas de ese modelo (`models3d/ficha-camabaja-tracto-fontaine-55t.toml`,
/// en fracciones del largo y del semiancho, como esta planta): la placa del
/// frente, las orejas de izaje y la caja hidráulica sobre el cuello; el
/// frente de la cama y su piso de madera; la rampa que sube al puente
/// trasero, con su cima, y el puente, angosto entre las ruedas, con sus dos
/// travesaños portantes y el travesaño trasero a todo el ancho. Sin rampas
/// sobre la cola: el modelo no las tiene.
pub(super) fn lowboy_trailer(sketch: &mut Sketch<'_>) {
    /// Semiancho del puente trasero.
    const BRIDGE: f64 = 0.46314;
    /// Comienzo de la cama y de la rampa, travesaños portantes y travesaño
    /// trasero, en fracciones del largo.
    const DECK: f64 = 0.229;
    const RAMP: f64 = 0.729;
    const BEAMS: [(f64, f64); 2] = [(0.813, 0.82877), (0.90032, 0.91609)];
    const TAIL: f64 = 0.98549;
    sketch.shape(
        [
            (0.0, -0.46),
            (0.20, -0.62),
            (0.24, -1.0),
            (0.99, -1.0),
            (1.0, -0.92),
            (1.0, 0.92),
            (0.99, 1.0),
            (0.24, 1.0),
            (0.20, 0.62),
            (0.0, 0.46),
        ],
        true,
        Role::Body,
    );
    // Placa del frente, orejas de izaje y caja hidráulica sobre el cuello.
    sketch.line(&[(0.00315, -0.46), (0.00315, 0.46)]);
    for side in [-1.0, 1.0] {
        sketch.rect(0.00379, 0.01893, side * 0.21613, side * 0.27788);
    }
    sketch.rect(0.07823, 0.11987, -0.26245, 0.26245);
    // Frente de la cama, hasta el contorno, y su piso de madera.
    let front = 0.62 + (DECK - 0.20) * (1.0 - 0.62) / (0.24 - 0.20);
    sketch.line(&[(DECK, -front), (DECK, front)]);
    sketch.rect(0.24793, 0.72269, -0.84909, 0.84909);
    // Fin de la cama y pie de la rampa; cima de la rampa, 0,34 m tras su
    // pie; costados del puente entre los travesaños, a todo el ancho, y
    // frente del travesaño trasero.
    let crest = RAMP + 0.34 / sketch.unit.length;
    sketch.line(&[(RAMP, -1.0), (RAMP, 1.0)]);
    sketch.line(&[(crest, -BRIDGE), (crest, BRIDGE)]);
    let mut from = RAMP;
    for (a, b) in BEAMS {
        for side in [-1.0, 1.0] {
            sketch.line(&[(from, side * BRIDGE), (a, side * BRIDGE)]);
        }
        sketch.rect(a, b, -1.0, 1.0);
        from = b;
    }
    for side in [-1.0, 1.0] {
        sketch.line(&[(from, side * BRIDGE), (TAIL, side * BRIDGE)]);
    }
    sketch.line(&[(TAIL, -1.0), (TAIL, 1.0)]);
}

/// Flanco izquierdo de la máquina del reach stacker Kalmar DRG450-60S5 en
/// planta, en metros desde el frente de la unidad (la cara delantera del
/// contenedor) y a la izquierda del eje, de adelante hacia atrás: frente y
/// cola de los guardabarros delanteros, frente y cola del chasis entre los
/// ejes, frente del contrapeso, comienzo del chaflán de su cola y la cola.
/// Las cotas salen de los ejes de la unidad: los guardabarros cubren las
/// ruedas gemelas (0,90 m a cada lado del eje motriz y 0,025 m por fuera de
/// su flanco) y el contrapeso, las traseras (0,016 m por fuera), desde
/// 1,25 m delante del eje trasero, sin salir de la planta de cálculo: con la
/// planta en T, los guardabarros llegan al ancho B de la máquina, el de las
/// ruedas. La planta y el modelo 3D pasan por estos mismos puntos.
pub(crate) fn reach_stacker_flank(unit: &Unit) -> [Point; 7] {
    let front = unit
        .steer_axle
        .as_ref()
        .map_or(unit.front_overhang, |a| a.position);
    let fender = unit
        .steer_axle
        .as_ref()
        .map_or(2.10, |a| a.outer_edge() + 0.025)
        .min(unit.width_at(front) / 2.0);
    let rear = unit.rear_axle.position;
    let counterweight = (unit.rear_axle.outer_edge() + 0.016).min(unit.width_at(rear) / 2.0);
    let l = unit.length;
    [
        (front - 0.90, fender),
        (front + 0.90, fender),
        (front + 0.90, 1.40),
        (rear - 1.25, 1.40),
        (rear - 1.25, counterweight),
        (l - 0.10, counterweight),
        (l, counterweight - 0.10),
    ]
}

/// El contenedor del reach stacker en planta: su fondo, desde el frente de
/// la unidad, y su ancho, en metros. Es el rectángulo más ancho de los que
/// parten en el frente de la planta (`Unit::body`), en cualquier orden que
/// vengan; sin ella (una trayectoria de antes de las plantas en T), el
/// contenedor ISO 1AA atravesado a todo el ancho.
pub(crate) fn reach_stacker_container(unit: &Unit) -> (f64, f64) {
    unit.body
        .iter()
        .filter(|part| part.from <= 0.0)
        .max_by(|a, b| a.width.total_cmp(&b.width))
        .map_or((CONTAINER_DEPTH, unit.width), |part| (part.to, part.width))
}

/// El ancho de un contenedor ISO 1AA, su fondo atravesado en la planta.
const CONTAINER_DEPTH: f64 = 2.438;

pub(super) fn reach_stacker(sketch: &mut Sketch<'_>) {
    // Reach stacker Kalmar DRG450-60S5 con el contenedor ISO de 40 pies
    // atravesado adelante: el contenedor (12,192 × 2,438 m, el primer
    // rectángulo de su planta) y, detrás, la máquina
    // (`reach_stacker_flank`), unidos por la pluma; encima, el spreader, la
    // pluma y la cabina, con las cotas del modelo 3D.
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width / 2.0);
    let front = unit
        .steer_axle
        .as_ref()
        .map_or(unit.front_overhang, |a| a.position);
    let rear = unit.rear_axle.position;
    let (depth, width) = reach_stacker_container(unit);
    let (container, side) = (depth / l, width / 2.0 / half);
    sketch.shape(
        [
            (0.0, -side),
            (container, -side),
            (container, side),
            (0.0, side),
        ],
        true,
        Role::Body,
    );
    let left: Vec<Point> = reach_stacker_flank(unit)
        .iter()
        .map(|&(x, y)| (x / l, y / half))
        .collect();
    sketch.shape(
        left.iter()
            .copied()
            .chain(left.iter().rev().map(|&(x, y)| (x, -y)))
            .collect::<Vec<_>>(),
        true,
        Role::Body,
    );
    // Spreader entre sus vigas de los extremos, pluma (del cabezal a su
    // cola, tras el pivote) y cabina.
    sketch.rect(0.80 / l, 1.64 / l, -5.92 / half, 5.92 / half);
    sketch.rect(0.72 / l, (rear + 0.05) / l, -0.50 / half, 0.50 / half);
    sketch.rect(
        (front + 1.50) / l,
        (front + 3.25) / l,
        -0.78 / half,
        0.78 / half,
    );
}

pub(super) fn wheel_loader(sketch: &mut Sketch<'_>) {
    // Cargador frontal articulado CAT 950 GC: cucharón ancho adelante (±1.0 en x=0..0.15),
    // brazos de levante, cintura articulada y capó trasero con contrapeso.
    sketch.shell(
        &[
            (0.0, 1.0),
            (0.15, 1.0),
            (0.17, 0.56),
            (0.44, 0.62),
            (0.64, 0.64),
            (0.94, 0.78),
            (1.0, 0.71),
        ],
        Role::Body,
    );
    sketch.rect(0.15, 0.41, -0.44, -0.32);
    sketch.rect(0.15, 0.41, 0.32, 0.44);
    sketch.rect(0.44, 0.64, -0.58, 0.58);
    sketch.rect(0.66, 0.96, -0.54, 0.54);
}

pub(super) fn articulated_hauler(sketch: &mut Sketch<'_>) {
    // Camión articulado 6×6 CAT 745 (ficha AEXQ3096-03): parachoques, guardabarros
    // delanteros (3,370 m), espejos (3,801 m = ±1.0), módulo de enfriamiento y
    // unión tras la cabina, y tolva de 3,422 m con su borde hasta x=1.0.
    sketch.shell(
        &[
            (0.0, 0.80),
            (0.03, 0.84),
            (0.04, 0.887),
            (0.145, 0.887),
            (0.15, 1.0),
            (0.165, 1.0),
            (0.17, 0.887),
            (0.39, 0.887),
            (0.41, 0.52),
            (0.42, 0.30),
            (0.435, 0.30),
            (0.44, 0.92),
            (1.0, 0.92),
        ],
        Role::Body,
    );
    sketch.rect(0.177, 0.334, -0.50, 0.50);
    sketch.rect(0.47, 0.98, -0.86, 0.86);
    sketch.line(&[(0.47, 0.0), (0.98, 0.0)]);
}

pub(super) fn motor_grader(sketch: &mut Sketch<'_>) {
    // Motoniveladora Caterpillar 140 (10,297 m; ficha AEXQ4601-00), en metros
    // desde el frente: placa empujadora de 1,00 m de ancho hasta 0,16 m, morro
    // de 1,04 m hasta 1,70 m, viga de 0,50 m, hoja de 3,658 m a escuadra con
    // el filo en 3,464 m, techo de la cabina de 1,84 m de 4,44 a 6,62 m, capó
    // de 1,44 m hasta 8,93 m, parrilla, brazos y viga del escarificador de
    // 2,14 m hasta las uñas.
    sketch.shell(
        &[
            (0.0, 0.273),
            (0.0155, 0.273),
            (0.0156, 0.284),
            (0.120, 0.284),
            (0.165, 0.186),
            (0.170, 0.137),
            (0.335, 0.137),
            (0.336, 1.0),
            (0.350, 1.0),
            (0.351, 0.137),
            (0.430, 0.137),
            (0.431, 0.503),
            (0.643, 0.503),
            (0.644, 0.394),
            (0.867, 0.394),
            (0.868, 0.361),
            (0.893, 0.361),
            (0.894, 0.306),
            (0.953, 0.306),
            (0.954, 0.585),
            (1.0, 0.585),
        ],
        Role::Body,
    );
    // Cabina y techo plano del capó.
    sketch.rect(0.441, 0.615, -0.47, 0.47);
    sketch.rect(0.644, 0.867, -0.33, 0.33);
    // La cabina y su techo pasan 0,43 m detrás de la unión (6,192 m) y van
    // enteros con el bastidor delantero, como en el modelo 3D; desde el capó,
    // el trasero.
    sketch.front_frame_to(0.6431);
}

pub(super) fn underground_lhd(sketch: &mut Sketch<'_>) {
    // Cargador subterráneo LHD Epiroc Scooptram ST14 («Top view» de la ficha
    // 9851 2350 01): balde de 2,800 m hasta 2,30 m, bastidor delantero de
    // ±0,57 m, cintura en la articulación (5,42 m) con un vértice a cada lado
    // para que cada bastidor lleve su parte, bastidor trasero de 2,640 m con
    // la cola achaflanada y el enganche, la cabina a la izquierda (+Y) y el
    // estanque a la derecha, sobre el bastidor trasero, y el capó del motor.
    sketch.shape(
        [
            (0.0, -0.9286),
            (0.0185, -1.0),
            (0.2125, -1.0),
            (0.2125, -0.4071),
            (0.4896, -0.4071),
            (0.4896, -0.3214),
            (0.5118, -0.3214),
            (0.5118, -0.9429),
            (0.9256, -0.9429),
            (0.9764, -0.7286),
            (0.9764, -0.25),
            (1.0, -0.25),
            (1.0, 0.25),
            (0.9764, 0.25),
            (0.9764, 0.7286),
            (0.9256, 0.9429),
            (0.5118, 0.9429),
            (0.5118, 0.3214),
            (0.4896, 0.3214),
            (0.4896, 0.4071),
            (0.2125, 0.4071),
            (0.2125, 1.0),
            (0.0185, 1.0),
            (0.0, 0.9286),
        ],
        true,
        Role::Body,
    );
    sketch.rect(0.5118, 0.6577, 0.25, 0.9429);
    sketch.rect(0.5118, 0.6540, -0.9429, -0.3214);
    sketch.rect(0.7021, 0.9238, -0.7143, 0.7143);
}

pub(super) fn tracked_excavator(sketch: &mut Sketch<'_>) {
    // Caterpillar 320 en la postura de transporte de la ficha AEXQ3755-01: pie
    // del brazo al frente (x = 0), pluma de 0,48 m, balde de 1,200 m recogido
    // delante del carro, orugas de 2,980 m de 4,475 a 8,925 m y contrapeso con
    // la cola en arco de 2,830 m en torno al eje de giro, a 6,700 m.
    sketch.shape(
        [
            (0.0, -0.1275),
            (0.0756, -0.1275),
            (0.0756, -0.1611),
            (0.4271, -0.1611),
            (0.4271, -0.4027),
            (0.4696, -0.4027),
            (0.4696, -1.0),
            (0.9365, -1.0),
            (0.9365, -0.926),
            (0.9502, -0.8973),
            (0.9623, -0.8477),
            (0.9722, -0.7805),
            (0.9791, -0.6998),
            (0.984, -0.6157),
            (0.9882, -0.5303),
            (0.9918, -0.4438),
            (0.9947, -0.3562),
            (0.997, -0.2678),
            (0.9987, -0.1789),
            (0.9997, -0.0895),
            (1.0, 0.0),
            (0.9997, 0.0895),
            (0.9987, 0.1789),
            (0.997, 0.2678),
            (0.9947, 0.3562),
            (0.9918, 0.4438),
            (0.9882, 0.5303),
            (0.984, 0.6157),
            (0.9791, 0.6998),
            (0.9722, 0.7805),
            (0.9623, 0.8477),
            (0.9502, 0.8973),
            (0.9365, 0.926),
            (0.9365, 1.0),
            (0.4696, 1.0),
            (0.4696, 0.4027),
            (0.4271, 0.4027),
            (0.4271, 0.1611),
            (0.0756, 0.1611),
            (0.0756, 0.1275),
            (0.0, 0.1275),
        ],
        true,
        Role::Body,
    );
    // Superestructura de 2,780 m con las esquinas del contrapeso redondeadas.
    sketch.shape(
        [
            (0.5666, -0.9329),
            (0.9255, -0.9329),
            (0.9424, -0.9166),
            (0.9579, -0.8691),
            (0.9705, -0.7946),
            (0.9791, -0.6998),
            (0.9854, -0.5874),
            (0.9907, -0.4727),
            (0.9947, -0.3562),
            (0.9977, -0.2382),
            (0.9994, -0.1194),
            (1.0, 0.0),
            (0.9994, 0.1194),
            (0.9977, 0.2382),
            (0.9947, 0.3562),
            (0.9907, 0.4727),
            (0.9854, 0.5874),
            (0.9791, 0.6998),
            (0.9705, 0.7946),
            (0.9579, 0.8691),
            (0.9424, 0.9166),
            (0.9255, 0.9329),
            (0.5666, 0.9329),
        ],
        true,
        Role::Detail,
    );
    // Cabina a la izquierda, pluma, balde y borde interior de las orugas.
    sketch.rect(0.5687, 0.7534, 0.2886, 0.9329);
    sketch.rect(0.0756, 0.6768, -0.1611, 0.1611);
    sketch.rect(0.4271, 0.532, -0.4027, 0.4027);
    sketch.pair(&[(0.4696, 0.5973), (0.9365, 0.5973)]);
}

/// Lo que llevan sobre el techo los buses japoneses, los de México y los de
/// Brasil: tramos desde y hasta, en metros desde el frente, su semiancho, en
/// fracciones del semiancho de la unidad, y si lleva rejillas. Como lo
/// dibujan los planos de sus fabricantes: en los japoneses, el climatizador
/// de los diésel (con la escotilla delantera de los Isuzu) y, en los
/// eléctricos, la cubierta delantera del techo y sus dos equipos de atrás; en
/// el Volvo Access, sus tres salidas de emergencia y sus tres domos. En el
/// Eletra Escolar, como lo muestran las imágenes de Eletra: la caja con
/// rejillas de adelante, la cubierta del techo y el climatizador de atrás. El
/// bus o casa rodante de California lleva los tres equipos de aire
/// acondicionado de una casa rodante. El
/// Volvo Procity y el ie tram 12 m, de techo liso, y los Eletra Básico, cuyo
/// carenado cubre el techo, no llevan nada a la vista. Los urbanos de Alberta,
/// con la forma del Xcelsior de gas natural de New Flyer, las tapas de sus
/// tanques, en cada unidad del articulado.
/// El bus de Liberia, sus dos escotillas.
fn roof_layout(id: &str) -> Option<&'static [(f64, f64, f64, bool)]> {
    Some(match id {
        "ficha-bus-isuzu-erga-lv290n5" | "ficha-bus-isuzu-erga-lv290q5" => {
            &[(0.75, 1.42, 0.34, false), (1.95, 4.98, 0.80, true)]
        }
        "ficha-bus-isuzu-erga-mio-lr290j6" => {
            &[(0.65, 1.25, 0.32, false), (1.42, 4.46, 0.80, true)]
        }
        "ficha-bus-fuso-aero-star-mp38fkfw" | "ficha-bus-fuso-aero-star-mp38fmfw" => {
            &[(1.80, 2.86, 0.78, true)]
        }
        "ficha-bus-isuzu-erga-ev-lv828l1" => &[
            (0.25, 5.45, 0.92, false),
            (5.64, 7.58, 0.80, false),
            (8.82, 10.22, 0.80, false),
        ],
        "ficha-bus-toyota-sora-yv828la" => &[
            (0.25, 5.35, 0.92, false),
            (5.40, 7.60, 0.80, false),
            (8.60, 10.25, 0.80, false),
        ],
        "ficha-bus-volvo-access-euro-6" => &[
            (2.54, 3.23, 0.32, false),
            (3.64, 4.20, 0.26, false),
            (5.34, 6.05, 0.32, false),
            (6.45, 7.01, 0.26, false),
            (8.16, 8.87, 0.32, false),
            (9.26, 9.83, 0.26, false),
        ],
        "ficha-bus-eletra-escolar" => &[
            (3.41, 4.04, 0.55, true),
            (4.12, 7.77, 0.70, false),
            (7.85, 10.75, 0.80, true),
        ],
        "lr-mpw-bus" => &[(3.55, 4.25, 0.34, false), (7.55, 8.25, 0.34, false)],
        "us-ca-hdm-bus-14" => &[
            (2.75, 3.75, 0.36, false),
            (6.35, 7.35, 0.36, false),
            (10.10, 11.10, 0.36, false),
        ],
        "ca-ab-hgdg-bus-urbano" => &[(3.00, 10.90, 0.46, false)],
        "ca-ab-hgdg-bus-articulado" => &[(2.85, 7.20, 0.46, false)],
        "ficha-bus-volvo-procity-euro-6"
        | "ficha-bus-irizar-ie-tram-12"
        | "ficha-bus-eletra-basico-piso-baixo"
        | "ficha-bus-eletra-basico-piso-alto" => &[],
        _ => return None,
    })
}

pub(super) fn bus(sketch: &mut Sketch<'_>, id: &str, front: bool, tail: bool) {
    // El Rosa, y los minibuses de diseño, que toman su forma.
    let is_rosa = matches!(
        id,
        "ficha-bus-fuso-rosa-swb-22"
            | "ficha-bus-fuso-rosa-lwb-standard"
            | "se-vgu-minibus"
            | "id-pdgj-minibus-5"
            | "id-pdgj-minibus-6"
            | "hk-tpdm-bus-ligero"
    );
    let interurban = matches!(
        id,
        "redevu-bus-interurbano"
            | "aashto-bus-12"
            | "dg2018-b2"
            | "dg2018-b3-1"
            | "dg2018-b4-1"
            | "br-dnit-o"
            | "br-dnit-or"
            | "nz-rts18-bus-turismo"
            | "se-vgu-bus-3-ejes"
            | "se-vgu-bus-3-ejes-direccional"
            | "fi-vayla-bus"
            | "pl-wrd31-bus-2-ejes"
            | "pl-wrd31-bus-3-ejes"
            | "no-n100-bus-3-ejes"
            | "tw-motc-bus"
            | "aashto-bus-14"
            | "dk-vr-bus-12"
            | "dk-vr-bus-13"
            | "dk-vr-bus-15"
            | "hk-tpdm-bus-turismo-austin"
            | "hk-tpdm-bus-turismo-bedford"
            | "id-pdgj-bus-7"
            | "id-pdgj-bus-8"
            | "id-pdgj-bus-12"
            | "za-redbook-bus"
            | "cz-metodika-bus-3-ejes"
            | "is-vhr-bus-3-ejes"
            | "gh-rdg-bus-12"
            | "hn-soptravi-bus"
            | "am-hhshn-bus"
            | "ua-hbn-bus-2-ejes"
            | "ua-hbn-bus-3-ejes"
            | "us-ca-hdm-bus-12"
            | "us-ca-hdm-bus-14"
            | "ca-ab-hgdg-bus-interurbano"
            | "ca-on-mto-bus"
            | "tz-rgdm-bus"
            | "zm-rda-bus"
            | "ng-fmw-bus"
            | "mw-lvrm-bus"
            | "la-rdm-bus-3-ejes"
            | "lt-r3601-bus-turismo"
            | "ss-mrb-bus"
            | "ke-rdm-bus"
    );
    let nose = if is_rosa {
        0.74
    } else if interurban {
        0.83
    } else {
        0.88
    };
    let shoulder = if front {
        (0.60 / sketch.unit.length).clamp(0.027, 0.10)
    } else {
        0.025
    };
    sketch.shell(
        &[
            (0.0, if front { nose } else { 0.97 }),
            (shoulder, 1.0),
            (0.965, 1.0),
            (1.0, if tail { 0.85 } else { 0.97 }),
        ],
        Role::Body,
    );
    let windshield = if is_rosa { 0.12 } else { 0.075 };
    let from = if front {
        passenger::windscreen(sketch, 0.025, nose * 0.93, windshield, 0.85);
        sketch.pair(&[(0.012, nose * 0.66), (0.027, nose * 0.99), (0.045, 0.93)]);
        windshield
    } else {
        0.048
    };
    sketch.shell(
        &[
            (from + 0.015, 0.70),
            (from + 0.055, 0.86),
            (0.876, 0.86),
            (0.950, 0.73),
        ],
        Role::Detail,
    );
    if tail {
        sketch.line(&[
            (0.979, -0.78),
            (0.963, -0.58),
            (0.96, 0.0),
            (0.963, 0.58),
            (0.979, 0.78),
        ]);
    }
    if let Some(roof) = roof_layout(id) {
        let length = sketch.unit.length;
        for &(from, to, half, vents) in roof {
            let (a, b) = (from / length, to / length);
            sketch.rect(a, b, -half, half);
            if vents {
                for x in [0.0, 0.21, 0.42, 0.63, 0.84] {
                    let x = a + (b - a) * (0.1 + x * 0.88);
                    sketch.line(&[(x, 0.1 - half), (x, half - 0.1)]);
                }
            }
        }
        return;
    }
    // Los equipos del techo, donde los pone el modelo 3D de cada bus con
    // ficha de forma: los de Alexander Dennis, de dos pisos o de un piso, y
    // el StreetDeck no llevan ninguno, la tapa de las baterías del Citymood
    // 12e cubre casi todo el techo y sus escotillas, y la cúpula del New
    // Routemaster cubre sus evaporadores y su escotilla, en el medio.
    let equipment = match id {
        "yutong-e12" => Some((0.45, 0.84)),
        "yutong-e9" => Some((0.39, 0.74)),
        "ficha-bus-menarini-citymood-10" => Some((0.226, 0.461)),
        "ficha-bus-menarini-citymood-12" => Some((0.215, 0.446)),
        "ficha-bus-menarini-citymood-12e" => Some((0.157, 0.901)),
        "ficha-bus-mercedes-benz-citaro-k" => Some((0.282, 0.527)),
        "ficha-bus-wrightbus-new-routemaster" => Some((0.392, 0.513)),
        "ficha-bus-wrightbus-streetdeck-106" => None,
        _ if id.starts_with("ficha-bus-alexander-dennis-") => None,
        // El de Irlanda, con la forma del Enviro200EV, de techo corrido.
        "ie-dngeo-bus" => None,
        // El de Ontario, un autocar norteamericano: el climatizador va abajo.
        "ca-on-mto-bus" => None,
        // Los de dos pisos de Hong Kong, con la forma del Enviro400.
        "hk-tpdm-bus-fleetline" | "hk-tpdm-bus-metro" | "hk-tpdm-bus-12" => None,
        // Los de Israel, con la forma de los de línea de los Países Bajos.
        "il-hanchayot-bus"
        | "il-hanchayot-bus-articulado"
        | "il-hanchayot-bus-articulado-largo" => Some((0.30, 0.66)),
        // El de Mozambique, con el carenado de sus cilindros de gas.
        "mz-ane-bus" => Some((0.25, 0.78)),
        // Los de California: el de 40 pies, solo con sus dos escotillas, y el
        // articulado, con la forma de los de línea de los Países Bajos.
        "us-ca-hdm-bus-12" => None,
        "us-ca-hdm-bus-articulado" => Some((0.30, 0.66)),
        // El de Etiopía, con el carenado de sus baterías.
        "et-era-bus" => Some((0.25, 0.78)),
        // El de Uganda, con el climatizador sobre el techo.
        "ug-urdm-bus" => Some((0.30, 0.60)),
        // El de Sierra Leona, con el climatizador sobre el techo.
        "sl-slra-bus" => Some((0.30, 0.60)),
        // Los de línea de los Países Bajos, en cada unidad del articulado.
        "nl-crow-bus-2-ejes" | "nl-crow-bus-3-ejes" | "nl-crow-bus-articulado" => {
            Some((0.30, 0.66))
        }
        // Los de Letonia, con los mismos equipos, sobre un techo a 3,40 m.
        _ if id.starts_with("lv-lvc-bus-") => Some((0.30, 0.66)),
        // Los de Eslovaquia, con los mismos equipos, sobre un techo a 2,95 m,
        // o a 2,90 m en el articulado.
        "sk-ssc-bus" | "sk-ssc-bus-articulado" => Some((0.30, 0.66)),
        // Los de línea de Lituania, sobre un techo a 3,00 m; el de dos pisos, de
        // techo corrido, no lleva equipos a la vista.
        "lt-r3601-bus-urbano" | "lt-r3601-bus-articulado" => Some((0.30, 0.66)),
        "lt-r3601-bus-2-pisos" => None,
        _ if interurban => Some((0.38, 0.62)),
        _ => Some((0.35, 0.57)),
    };
    if let Some((equipment_from, equipment_to)) = equipment {
        sketch.rect(equipment_from, equipment_to, -0.58, 0.58);
        for x in [0.0, 0.21, 0.42, 0.63, 0.84] {
            let x = equipment_from + (equipment_to - equipment_from) * (0.1 + x * 0.88);
            sketch.line(&[(x, -0.48), (x, 0.48)]);
        }
    }
    if is_rosa {
        sketch.rect(0.67, 0.77, -0.32, 0.32);
    } else if !matches!(
        id,
        "ficha-bus-menarini-citymood-12e" | "ficha-bus-wrightbus-new-routemaster"
    ) {
        sketch.rect(0.18, 0.22, -0.34, 0.34);
        sketch.rect(0.82, 0.85, -0.34, 0.34);
    }
}

fn truck_cab(sketch: &mut Sketch<'_>, back: f64, half: f64, sleeper: bool) {
    cab_from(sketch, 0.0, back, half, sleeper);
}

/// Cabina avanzada de `front` a `back` (fracciones del largo): desde el
/// frente de la unidad, o detrás de lo que lleve delante.
pub(super) fn cab_from(sketch: &mut Sketch<'_>, front: f64, back: f64, half: f64, sleeper: bool) {
    let depth = back - front;
    let at = |t: f64| front + depth * t;
    sketch.shell(
        &[
            (front, half * 0.78),
            (at(0.19), half),
            (at(0.86), half),
            (back, half * 0.90),
        ],
        Role::Body,
    );
    passenger::windscreen(sketch, at(0.25), half * 0.84, at(0.44), half * 0.79);
    sketch.shell(
        &[
            (at(0.44), half * 0.67),
            (at(0.54), half * 0.80),
            (at(0.86), half * 0.80),
            (at(0.939), half * 0.66),
        ],
        Role::Detail,
    );
    if sleeper {
        sketch.line(&[(at(0.72), -half * 0.76), (at(0.72), half * 0.76)]);
    }
    sketch.pair(&[
        (at(0.035), half * 0.60),
        (at(0.087), half * 0.81),
        (at(0.16), half * 0.89),
    ]);
}

/// Tapa redonda de radio `r` metros con su centro en `c`, en metros desde el
/// frente y el eje de la unidad.
pub(super) fn manhole(sketch: &mut Sketch<'_>, c: Point, r: f64) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    sketch.shape(
        ring(c, r, 16).into_iter().map(|(x, y)| (x / l, y / half)),
        true,
        Role::Detail,
    );
}

pub(super) fn truck(sketch: &mut Sketch<'_>) {
    truck_with_cab(sketch, 2.04);
}

/// Camión de cabina avanzada cuya cabina llega hasta `back` metros del
/// frente, con su caja detrás: la de siempre, de 2,04 m, o una más larga
/// que cubra un eje delantero más atrasado.
pub(super) fn truck_with_cab(sketch: &mut Sketch<'_>, back: f64) {
    let cab = (back / sketch.unit.length).clamp(0.16, 0.46);
    truck_cab(sketch, cab, 0.96, false);
    roof_box(sketch, cab + 0.018, 1.0);
}

pub(super) fn tractor(sketch: &mut Sketch<'_>) {
    let hitch = sketch.unit.rear_axle.position + sketch.unit.hitch_from_rear_axle.unwrap_or(0.0);
    let cab = ((hitch - 1.35) / sketch.unit.length).clamp(0.25, 0.42);
    tractor_with_cab(sketch, cab, sketch.unit.length > 7.0);
}

/// Tracto de cabina frontal de una ficha, o de capó y cabina corta: su
/// cabina llega hasta `back` metros del frente (la cota de la ficha, del
/// frente a la cara trasera de la cabina), sin litera.
pub(super) fn cabover_tractor(sketch: &mut Sketch<'_>, back: f64) {
    let cab = (back / sketch.unit.length).clamp(0.1, 0.6);
    tractor_with_cab(sketch, cab, false);
}

/// Tracto de capó con litera: su cabina llega hasta `back` metros del frente,
/// donde la lámina de su norma acota el fin de la litera.
pub(super) fn sleeper_tractor(sketch: &mut Sketch<'_>, back: f64) {
    tractor_with_cab(sketch, back / sketch.unit.length, true);
}

/// Tracto de capó con litera, como los de Ontario y los del WB-21 y del WB-33 de
/// Alberta:
/// la cabina llega hasta `back` metros del frente, donde termina la litera de
/// su modelo 3D, con la línea que la separa. Los estanques van bajo ella y no
/// se ven desde arriba.
pub(super) fn tractor_with_covered_tanks(sketch: &mut Sketch<'_>, back: f64) {
    let cab = back / sketch.unit.length;
    truck_cab(sketch, cab, 1.0, true);
    sketch.shell(
        &[(cab, 0.43), (cab + 0.045, 0.54), (0.96, 0.54), (1.0, 0.46)],
        Role::Body,
    );
    sketch.pair(&[(cab + 0.02, 0.35), (0.962, 0.35)]);
}

/// Cabina hasta `cab` (fracción del largo), con litera si `sleeper`, y el
/// chasis con sus estanques detrás.
fn tractor_with_cab(sketch: &mut Sketch<'_>, cab: f64, sleeper: bool) {
    truck_cab(sketch, cab, 1.0, sleeper);
    sketch.shell(
        &[(cab, 0.43), (cab + 0.045, 0.54), (0.96, 0.54), (1.0, 0.46)],
        Role::Body,
    );
    sketch.pair(&[(cab + 0.02, 0.35), (0.962, 0.35)]);
    sketch.rect(cab + 0.06, (cab + 0.18).min(0.63), 0.60, 0.88);
    sketch.rect(cab + 0.06, (cab + 0.18).min(0.63), -0.60, -0.88);
}

/// Casa rodante de frente de furgón (el MH y el MH/B de AASHTO), como en su
/// modelo 3D: la nariz llega al 98 % del ancho a 1,08 m del frente y a todo
/// el ancho a 2,75 m, el parabrisas va de 1,00 m a 1,685 m y, sobre él, el
/// techo sube hasta la caja, plano desde unos 3,9 m hasta la cola.
pub(super) fn motor_home(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    sketch.shell(
        &[
            (0.0, 0.71),
            (0.26 / l, 0.91),
            (1.08 / l, 0.98),
            (2.75 / l, 1.0),
            (0.965, 1.0),
            (1.0, 0.85),
        ],
        Role::Body,
    );
    // Faros en las esquinas de la nariz.
    sketch.pair(&[
        (0.026, 0.55),
        (0.061, 0.73),
        (0.096, 0.76),
        (0.064, 0.60),
        (0.026, 0.55),
    ]);
    // El pie y el borde del parabrisas, apenas curvos.
    for (x, half) in [(1.00, 0.85), (1.685, 0.79)] {
        let x = x / l;
        sketch.line(&[
            (x + 0.006, -half),
            (x + 0.002, -half * 0.55),
            (x, 0.0),
            (x + 0.002, half * 0.55),
            (x + 0.006, half),
        ]);
    }
    // El techo, dentro de sus bordes redondeados: sube desde el parabrisas
    // y se abre hasta la caja.
    sketch.shell(
        &[
            (1.72 / l, 0.70),
            (3.2 / l, 0.86),
            (0.955, 0.86),
            (0.985, 0.74),
        ],
        Role::Detail,
    );
}

/// Casa rodante integral de los Países Bajos: frente plano, como el de un bus,
/// con las esquinas redondeadas hasta 0,55 m; el parabrisas panorámico, el
/// borde del techo y, sobre él, dos claraboyas y el climatizador, donde los
/// pone su modelo 3D.
pub(super) fn integral_motor_home(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    sketch.shell(
        &[(0.0, 0.82), (0.55 / l, 1.0), (0.965, 1.0), (1.0, 0.88)],
        Role::Body,
    );
    passenger::windscreen(sketch, 0.022, 0.78, 0.058, 0.80);
    sketch.shell(
        &[(0.10, 0.76), (0.14, 0.90), (0.955, 0.90), (0.985, 0.78)],
        Role::Detail,
    );
    for (from, to, half) in [(3.30, 4.00, 0.30), (5.30, 6.30, 0.34), (8.00, 8.70, 0.30)] {
        sketch.rect(from / l, to / l, -half, half);
    }
}

pub(super) fn box_trailer(sketch: &mut Sketch<'_>) {
    roof_box(sketch, 0.0, 1.0);
}

/// Frente de la caja de la casa rodante del automóvil con remolque de
/// Austroads, en fracciones del largo del remolque desde su frente, que es
/// su enganche: donde llega la lanza de su ficha 3D
/// (`models3d/au-austroads-automovil-remolque.toml`, la pieza `lanza`, con
/// su `x` y su `body`). Si cambia allí, cambia aquí (una prueba las
/// compara).
const CARAVAN_BODY: f64 = 0.10;

/// Ancho (m) de los perfiles de la lanza de la casa rodante: el de la pieza
/// `lanza` de su ficha 3D, que no lo da (`pesado::Part::Lanza`).
const CARAVAN_DRAWBAR_WEB: f64 = 0.08;

/// Casa rodante del automóvil con remolque de Austroads, como en su modelo
/// 3D: la caja, de esquinas delanteras redondeadas, desde `CARAVAN_BODY`
/// hasta la cola, con el borde de su techo; y la lanza en A, con su
/// enganche en el frente del remolque: el contorno va del frente del
/// acoplador al arranque de sus perfiles, en la mitad de él, y por sus
/// cantos exteriores hasta el frente de la caja, donde la V llega a su
/// semiancho (`DRAWBAR_SPREAD`); cada punto de ese contorno es un vértice
/// del modelo. Dentro, el acoplador y el canto interior de los perfiles. La
/// planta de cálculo sigue siendo el rectángulo de la guía, del enganche a
/// la cola.
pub(super) fn caravan(sketch: &mut Sketch<'_>) {
    let from = CARAVAN_BODY;
    caravan_box(sketch, from);
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let reach = from * l;
    let spread = DRAWBAR_SPREAD * sketch.unit.width;
    let coupler = drawbar_coupler(reach);
    let start = coupler * 0.5;
    let outer = |x: f64| spread * x / reach;
    let flank = [
        (0.0, DRAWBAR_COUPLER),
        (start, outer(start)),
        (reach, outer(reach)),
    ];
    sketch.shape(
        flank
            .iter()
            .copied()
            .chain(flank.iter().rev().map(|&(x, y)| (x, -y)))
            .map(|(x, y)| (x / l, y / half)),
        true,
        Role::Body,
    );
    sketch.rect(
        0.0,
        coupler / l,
        -DRAWBAR_COUPLER / half,
        DRAWBAR_COUPLER / half,
    );
    let inner = |x: f64| (outer(x) - CARAVAN_DRAWBAR_WEB) / half;
    sketch.pair(&[(coupler / l, inner(coupler)), (from, inner(reach))]);
}

/// Caja de una casa rodante desde `from` (fracción del largo) hasta la cola,
/// de esquinas delanteras redondeadas, con el borde de su techo.
pub(super) fn caravan_box(sketch: &mut Sketch<'_>, from: f64) {
    sketch.shell(
        &[(from, 0.86), (from + 0.03, 1.0), (0.985, 1.0), (1.0, 0.96)],
        Role::Body,
    );
    sketch.rect(from + 0.026, 0.976, -0.87, 0.87);
}

/// Primer semirremolque de un tren doble B: la caja hasta `to` metros del
/// frente (`cargo_box`), y detrás el bastidor que lleva la quinta rueda del
/// segundo, como el de un tracto (`tractor_with_cab`).
pub(super) fn lead_semitrailer(sketch: &mut Sketch<'_>, to: f64) {
    let to = to / sketch.unit.length;
    cargo_box(sketch, 0.0, to);
    sketch.shell(
        &[(to, 0.43), (to + 0.045, 0.54), (0.96, 0.54), (1.0, 0.46)],
        Role::Body,
    );
    sketch.pair(&[(to + 0.02, 0.35), (0.962, 0.35)]);
}

/// Semirremolque que lleva el enganche de un antetren en una barra detrás de
/// su caja, como el primero del WB18 de Taiwán: la caja y, en su eje, la
/// barra hasta la cola, en los dos rectángulos de su planta de cálculo
/// (`Unit::body`).
pub(super) fn box_trailer_with_drawbar(sketch: &mut Sketch<'_>) {
    let [cargo, bar] = sketch.unit.body.as_slice() else {
        return roof_box(sketch, 0.0, 1.0);
    };
    let l = sketch.unit.length;
    let (to, half, start) = (cargo.to / l, bar.width / sketch.unit.width, bar.from / l);
    roof_box(sketch, 0.0, to);
    sketch.shape(
        [(start, -half), (1.0, -half), (1.0, half), (start, half)],
        true,
        Role::Body,
    );
}

/// Parabrisas envolvente de un bote, en metros desde el frente y el eje: su
/// pie es media elipse, del centro, en `x[0]`, a los extremos, en `x[1]` y
/// ±`y`, adonde llega de lado; su borde superior queda hacia dentro,
/// retirado `rake[0]` en el centro y `rake[1]` en los extremos, sin pasar
/// del radio de la curva. Da los pares (pie, borde) de `count` tramos, de un
/// extremo al otro, para la planta (`boat_trailer`) y el modelo 3D
/// (`pesado::Part::Parabrisas`).
pub(crate) fn boat_windshield(
    x: [f64; 2],
    y: f64,
    rake: [f64; 2],
    count: usize,
) -> Vec<(Point, Point)> {
    let depth = x[1] - x[0];
    let rake = [
        rake[0].min(0.8 * y * y / depth),
        rake[1].min(0.8 * depth * depth / y),
    ];
    (0..=count)
        .map(|k| {
            let a = std::f64::consts::PI * (k as f64 / count as f64 - 0.5);
            let (s, c) = a.sin_cos();
            let base = (x[1] - depth * c, y * s);
            let (nx, ny) = (y * c, -depth * s);
            let r = (rake[0] * c * c + rake[1] * s * s) / nx.hypot(ny);
            (base, (base.0 + r * nx, base.1 + r * ny))
        })
        .collect()
}

// Medidas del bote que la planta copia de sus fichas 3D, las del P/B y del
// MH/B (`models3d/aashto-p-b.toml` y `aashto-mh-b.toml`): x en fracciones
// del largo del remolque y u de su semiancho. Si cambian allí, cambian aquí
// (una prueba las compara).

/// El parabrisas, la pieza `parabrisas` de la ficha: su `x`, su `u` y su
/// `rake` (m).
const BOAT_WINDSHIELD_X: [f64; 2] = [0.385, 0.47];
const BOAT_WINDSHIELD_U: f64 = 0.84;
const BOAT_WINDSHIELD_RAKE: [f64; 2] = [0.30, 0.12];
/// La bañera, la región `bañera` del casco en la vista de arriba (`rect`:
/// x0, x1, u0, u1).
const BOAT_COCKPIT: [f64; 4] = [0.43, 0.93, -0.80, 0.80];
/// El motor fuera de borda, la caja `capota del motor` (x0, x1, u0, u1).
const BOAT_MOTOR: [f64; 4] = [0.935, 0.995, -0.13, 0.13];

/// Bote sobre su remolque (el P/B y el MH/B de AASHTO): el casco, de proa
/// aguzada y espejo de popa recto, con su bañera, el parabrisas y el motor
/// fuera de borda sobre el espejo, como en su modelo 3D. La manga es `beam`,
/// una fracción del ancho de la unidad: todo él, o menos si sus ruedas
/// asoman del casco.
pub(super) fn boat_trailer(sketch: &mut Sketch<'_>, beam: f64) {
    // Proa: y = 0,06 + 0,94 (1 − (1 − x / 0,40)²) hasta la manga, en
    // x = 0,40.
    let flank: Vec<Point> = (0..=10)
        .map(|k| {
            let x = 0.40 * f64::from(k) / 10.0;
            let s = 1.0 - x / 0.40;
            (x, 0.06 + 0.94 * (1.0 - s * s))
        })
        .chain([(0.975, 1.0), (1.0, 0.94)])
        .map(|(x, y)| (x, y * beam))
        .collect();
    sketch.shape(
        flank
            .iter()
            .copied()
            .chain(flank.iter().rev().map(|&(x, y)| (x, -y))),
        true,
        Role::Body,
    );
    // El parabrisas, de su pie a su borde superior, como en la ficha 3D.
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5 * beam);
    let [x0, x1] = BOAT_WINDSHIELD_X;
    let glass = boat_windshield(
        [x0 * l, x1 * l],
        BOAT_WINDSHIELD_U * half,
        BOAT_WINDSHIELD_RAKE,
        24,
    );
    sketch.shape(
        glass
            .iter()
            .map(|&(base, _)| base)
            .chain(glass.iter().rev().map(|&(_, top)| top))
            .map(|(x, y)| (x / l, y / half * beam)),
        true,
        Role::Detail,
    );
    for [x0, x1, u0, u1] in [BOAT_COCKPIT, BOAT_MOTOR] {
        sketch.rect(x0, x1, u0 * beam, u1 * beam);
    }
}

/// Caja de un furgón de `from` a `to`, en fracciones del largo de su unidad,
/// con el borde de su techo.
fn cargo_box(sketch: &mut Sketch<'_>, from: f64, to: f64) {
    sketch.shell(
        &[
            (from, 0.93),
            (from + 0.016, 1.0),
            (to - 0.015, 1.0),
            (to, 0.96),
        ],
        Role::Body,
    );
    sketch.rect(from + 0.026, to - 0.024, -0.87, 0.87);
}

/// La de `cargo_box`, con las puertas de su cola.
fn roof_box(sketch: &mut Sketch<'_>, from: f64, to: f64) {
    cargo_box(sketch, from, to);
    sketch.line(&[(to - 0.013, -0.94), (to - 0.013, 0.94)]);
    sketch.line(&[(to - 0.013, 0.0), (to, 0.0)]);
}

#[cfg(test)]
mod tests {
    use super::{
        BOAT_COCKPIT, BOAT_MOTOR, BOAT_WINDSHIELD_RAKE, BOAT_WINDSHIELD_U, BOAT_WINDSHIELD_X,
        CARAVAN_BODY,
    };
    use crate::{
        library::builtin,
        model_3d::{
            pesado::{Part, View},
            spec,
        },
        plan_view::{PlanPath, PlanView, Role},
    };

    /// Trazos de la unidad `index` de `id`, en metros desde su frente.
    fn unit_paths(id: &str, index: usize) -> Vec<PlanPath> {
        let v = builtin().into_iter().find(|v| v.id == id).unwrap();
        PlanView::new(&v).unit_paths(index).to_vec()
    }

    /// x mínima y máxima e y mínima y máxima del trazo.
    fn bounds(p: &PlanPath) -> [f64; 4] {
        p.points.iter().fold(
            [
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, &(x, y)| [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)],
        )
    }

    fn near(a: [f64; 4], b: [f64; 4], tolerance: f64) -> bool {
        a.iter().zip(b).all(|(p, q)| (p - q).abs() <= tolerance)
    }

    /// La planta del Manitou MT 625 H sigue a su modelo 3D: dos horquillas
    /// de 0,125 m de ancho y 1,015 m por fuera, de la punta al talón
    /// (1,245 m); la cabina a la izquierda, de 2,555 a 4,200 m y de 0,075 a
    /// 0,870 m del eje, con la baliza en su techo; y la pluma de 0,29 m,
    /// entre la cabina y el capó, hasta la torre trasera.
    #[test]
    fn the_telehandler_plan_follows_its_3d_model() {
        let paths = unit_paths("ficha-manipulador-manitou-mt-625-h", 0);
        for side in [-1.0_f64, 1.0] {
            let (a, b) = (side * 0.3825, side * 0.5075);
            let fork = [0.0, 1.245, a.min(b), a.max(b)];
            let forks = paths
                .iter()
                .filter(|p| p.role == Role::Body && p.closed && near(bounds(p), fork, 1e-9))
                .count();
            assert_eq!(forks, 1, "horquilla {side}");
        }
        let detail = |b: [f64; 4], tolerance: f64| {
            paths
                .iter()
                .any(|p| p.role == Role::Detail && near(bounds(p), b, tolerance))
        };
        assert!(detail([2.555, 4.200, 0.075, 0.870], 1e-9), "cabina");
        assert!(detail([3.540, 3.670, 0.655, 0.785], 1e-3), "baliza");
        assert!(detail([2.170, 4.220, -0.251, 0.039], 1e-9), "pluma");
    }

    /// La planta de la cama baja muestra la cola de su modelo 3D: tras la
    /// cama, el puente de ±0,600 m entre las ruedas, con sus dos travesaños
    /// portantes a todo el ancho, y nada detrás del travesaño trasero (las
    /// rampas abatibles que dibujaba sobre la cola no existen en el modelo).
    #[test]
    fn the_lowboy_plan_follows_its_3d_model() {
        let paths = unit_paths("ficha-camabaja-tracto-fontaine-55t", 1);
        let details: Vec<_> = paths.iter().filter(|p| p.role == Role::Detail).collect();
        for side in [-1.0, 1.0] {
            let bridge = [11.555, 12.886, side * 0.600, side * 0.600];
            assert!(
                details.iter().any(|p| near(bounds(p), bridge, 1e-3)),
                "puente {side}"
            );
        }
        for beam in [
            [12.886, 13.136, -1.2955, 1.2955],
            [14.270, 14.520, -1.2955, 1.2955],
        ] {
            assert!(
                details
                    .iter()
                    .any(|p| p.closed && near(bounds(p), beam, 1e-3)),
                "travesaño {beam:?}"
            );
        }
        for p in &details {
            assert!(p.points.iter().all(|q| q.0 <= 15.62 + 1e-3), "{p:?}");
        }
    }

    /// La planta del reach stacker sigue su planta en T (`Unit::body`): el
    /// contenedor es el rectángulo más ancho del frente, en cualquier orden
    /// que vengan, y los guardabarros delanteros no pasan del ancho B =
    /// 4,150 m de la máquina. Con otro fondo de contenedor, la planta lo
    /// sigue; sin planta en T (una trayectoria de antes), el dibujo de
    /// siempre: el contenedor ISO de 2,438 m a todo el ancho y los
    /// guardabarros 0,025 m por fuera de las ruedas.
    #[test]
    fn the_reach_stacker_plan_follows_its_body_plan() {
        let kalmar = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        let mut deeper = kalmar.clone();
        deeper.units[0].body[0].to = 2.6;
        deeper.units[0].body[1].from = 2.6;
        assert_eq!(deeper.validate(), Ok(()));
        let mut shuffled = kalmar.clone();
        shuffled.units[0].body.reverse();
        let mut before = kalmar.clone();
        before.units[0].body.clear();
        for (v, depth, fender) in [
            (&kalmar, 2.438, 2.075),
            (&deeper, 2.6, 2.075),
            (&shuffled, 2.438, 2.075),
            (&before, 2.438, 2.100),
        ] {
            let plan = PlanView::new(v);
            let paths = plan.unit_paths(0);
            let body: Vec<_> = paths.iter().filter(|p| p.role == Role::Body).collect();
            assert_eq!(body.len(), 2);
            assert!(
                near(bounds(body[0]), [0.0, depth, -6.096, 6.096], 1e-9),
                "{depth}: {:?}",
                bounds(body[0])
            );
            let [_, _, low, high] = bounds(body[1]);
            assert!(
                (high - fender).abs() < 1e-9 && (low + fender).abs() < 1e-9,
                "{fender}: {low} {high}"
            );
        }
    }

    /// La planta de la Swingo 200+ dibuja sus dos cepillos de 0,850 m como
    /// en su modelo 3D: el derecho adelante, tocando el frente (x = 0), y el
    /// izquierdo 0,30 m más atrás, cada uno 0,225 m fuera del eje.
    #[test]
    fn the_sweeper_plan_draws_its_two_brushes() {
        let paths = unit_paths("ficha-barredora-schmidt-swingo-200", 0);
        for brush in [[0.0, 0.85, -0.65, 0.20], [0.30, 1.15, -0.20, 0.65]] {
            let found = paths
                .iter()
                .filter(|p| p.role == Role::Body && p.closed && near(bounds(p), brush, 1e-9))
                .count();
            assert_eq!(found, 1, "cepillo {brush:?}");
        }
    }

    /// El bote de la planta (`boat_trailer`) copia las medidas de las dos
    /// fichas 3D que lo dibujan, la del P/B y la del MH/B, leídas como las
    /// lee el modelo (las incluidas al compilar, por `spec::for_vehicle`):
    /// en su remolque, el parabrisas es la pieza `parabrisas`, la bañera la
    /// región `bañera` del casco en la vista de arriba y el motor la caja
    /// `capota del motor`. Un cambio en una ficha o en la planta falla aquí
    /// hasta que el otro lado lo siga.
    #[test]
    fn the_boat_plan_copies_both_3d_sheets() {
        for id in ["aashto-p-b", "aashto-mh-b"] {
            let heavy = spec::for_vehicle(id)
                .and_then(|s| s.heavy.as_ref())
                .unwrap_or_else(|| panic!("{id}: sin ficha de forma pesada"));
            let parts = || heavy.parts.iter().filter(|p| p.unit() == 1);
            let windshields: Vec<_> = parts()
                .filter_map(|p| match p {
                    Part::Parabrisas { x, u, rake, .. } => Some((*x, *u, *rake)),
                    _ => None,
                })
                .collect();
            assert_eq!(
                windshields,
                [(BOAT_WINDSHIELD_X, BOAT_WINDSHIELD_U, BOAT_WINDSHIELD_RAKE)],
                "{id}: parabrisas"
            );
            let cockpits: Vec<_> = heavy
                .shells
                .iter()
                .filter(|s| s.unit == 1)
                .flat_map(|s| &s.regions)
                .filter(|r| r.name == "bañera")
                .map(|r| (r.view, r.rect))
                .collect();
            assert_eq!(cockpits, [(View::Top, Some(BOAT_COCKPIT))], "{id}: bañera");
            let motors: Vec<_> = parts()
                .filter_map(|p| match p {
                    Part::Caja { name, x, u, .. } if name == "capota del motor" => {
                        Some([x[0], x[1], u[0], u[1]])
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(motors, [BOAT_MOTOR], "{id}: motor");
        }
    }

    /// La casa rodante de la planta (`caravan`) copia su ficha 3D, leída
    /// como la lee el modelo: la lanza de su remolque llega al frente de la
    /// caja, donde empieza la caja de la planta (`CARAVAN_BODY`), y su
    /// casco sigue esa caja (el primer contorno). La planta empieza en el
    /// enganche, con el acoplador.
    #[test]
    fn the_caravan_plan_copies_its_3d_sheet() {
        let id = "au-austroads-automovil-remolque";
        let heavy = spec::for_vehicle(id)
            .and_then(|s| s.heavy.as_ref())
            .unwrap_or_else(|| panic!("{id}: sin ficha de forma pesada"));
        let drawbars: Vec<_> = heavy
            .parts
            .iter()
            .filter(|p| p.unit() == 1)
            .filter_map(|p| match p {
                Part::Lanza { x, body, .. } => Some((*x, *body)),
                _ => None,
            })
            .collect();
        assert_eq!(drawbars, [(CARAVAN_BODY, Some(CARAVAN_BODY))]);
        assert!(heavy
            .shells
            .iter()
            .filter(|s| s.unit == 1)
            .any(|s| s.outline == Some(0)));
        let paths = unit_paths(id, 1);
        let body: Vec<_> = paths
            .iter()
            .filter(|p| p.role == Role::Body)
            .map(bounds)
            .collect();
        assert_eq!(body.len(), 2);
        let length = 12.2;
        assert!(
            (body[0][0] - CARAVAN_BODY * length).abs() < 1e-9,
            "{body:?}"
        );
        assert!((body[0][1] - length).abs() < 1e-9, "{body:?}");
        assert!(body[1][0].abs() < 1e-9, "{body:?}");
        assert!(
            (body[1][1] - CARAVAN_BODY * length).abs() < 1e-9,
            "{body:?}"
        );
    }
}
