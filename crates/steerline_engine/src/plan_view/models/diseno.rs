//! Trazado en planta de los vehículos de diseño que no se parecen a ningún
//! modelo de ficha: de la VGU sueca, el camión cisterna, el forestal con su
//! remolque, el remolque de la cama baja, el carro con escala y el
//! quitanieves; de las WR-D polacas, el recolector, y de las dos, el tractor
//! agrícola y sus remolques; de las Vejregler danesas, el tractor barredor con
//! su remolque y la plataforma del transporte especial; de los madereros de
//! Canadá, los troncos y el «jeep»; de Hong Kong, el carro de
//! bomberos con plataforma; de AASHTO, el bus escolar con capó, y de los
//! Países Bajos, el scooter de movilidad, la cosechadora, el camión de rescate,
//! el carro con escala y los remolques de los automóviles, y la autobomba, desde
//! la de Indonesia. Sus medidas
//! van en metros desde el frente de la unidad, y cada contorno (`Role::Body`)
//! lo sigue un casco o una pieza de su ficha 3D.

use super::super::{Point, Role, Sketch};
use super::commercial::{cab_from, manhole};

/// Semianchos (fracción del de la unidad) de la escala del carro con escala
/// de la VGU, de 1,85 m sobre 2,55 m, y del camión y del soporte de la hoja
/// de su quitanieves sobre los 3,70 m de la hoja plegada, que el cálculo
/// cuenta en todo el largo: 2,60 m el camión, y 1,10 m el soporte, que la
/// VGU no acota (1,08 m en la planta de su Figur 3.23, con los 2,6 m del
/// camión como escala).
const LADDER: f64 = 1.85 / 2.55;
const PLOUGH_TRUCK: f64 = 2.60 / 3.70;
const PLOUGH_MOUNT: f64 = 1.10 / 3.70;

/// Camión cisterna: la cabina, hasta 0,82 m detrás del eje delantero, y el
/// estanque de fondos abombados hasta la cola, con la pasarela de su lomo y
/// sus tapas.
pub(super) fn tank_truck(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    cab_from(sketch, 0.0, x(2.22), 0.96, false);
    let from = 2.42;
    sketch.shell(
        &[
            (x(from), 0.66),
            (x(from + 0.30), 1.0),
            (x(l - 0.30), 1.0),
            (1.0, 0.66),
        ],
        Role::Body,
    );
    sketch.rect(x(from + 0.55), x(l - 0.55), -0.27, 0.27);
    for k in 0..4 {
        let centre = from + 1.25 + f64::from(k) * (l - from - 2.5) / 3.0;
        manhole(sketch, (centre, 0.0), 0.24);
    }
}

/// Recolector de basura: la cabina, hasta 0,82 m detrás del eje delantero, la
/// caja compactadora hasta 1,40 m de la cola y el portón con su tolva, algo
/// más angosto, hasta ella.
pub(super) fn refuse_collector(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    cab_from(sketch, 0.0, x(2.34), 0.96, false);
    let gate = l - 1.40;
    sketch.shell(&[(x(2.52), 1.0), (x(gate), 1.0)], Role::Body);
    sketch.shell(&[(x(gate), 0.94), (1.0, 0.94)], Role::Body);
    sketch.rect(x(2.67), x(gate - 0.15), -0.86, 0.86);
    sketch.rect(x(gate + 0.55), x(l - 0.12), -0.80, 0.80);
}

/// Las trozas de una pila de madera, de `x[0]` a `x[1]` metros del frente:
/// su contorno, los cantos de las trozas de arriba y los dos pares de
/// estacas, a 0,80 m de cada testa.
fn log_pile(sketch: &mut Sketch<'_>, x: [f64; 2]) {
    let l = sketch.unit.length;
    let (a, b) = (x[0] / l, x[1] / l);
    sketch.rect(a, b, -0.90, 0.90);
    for k in 1..6 {
        let y = -0.90 + f64::from(k) * 0.30;
        sketch.line(&[(a, y), (b, y)]);
    }
    for stake in [x[0] + 0.80, x[1] - 0.80] {
        sketch.rect((stake - 0.05) / l, (stake + 0.05) / l, -1.0, 1.0);
    }
}

/// Camión forestal: cabina con litera de 2,30 m, la reja que la protege y la
/// plataforma de las pilas, con una de 5,86 m hasta 0,10 m de la cola.
pub(super) fn timber_truck(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    cab_from(sketch, 0.0, 2.30 / l, 0.96, true);
    sketch.shell(&[(2.45 / l, 1.0), (1.0, 1.0)], Role::Body);
    sketch.rect(3.38 / l, 3.46 / l, -0.96, 0.96);
    log_pile(sketch, [3.64, l - 0.10]);
}

/// Remolque forestal: su plataforma con dos pilas de madera, de 5,90 y
/// 5,75 m, separadas 0,75 m.
pub(super) fn timber_trailer(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
    log_pile(sketch, [0.73, 6.63]);
    log_pile(sketch, [7.38, l - 0.10]);
}

/// Tractor agrícola, a las medidas de su unidad: de adelante hacia atrás, el
/// elevador o los contrapesos del frente, el capó, desde 0,67 m delante del
/// eje delantero, la cabina, desde 1,50 m delante del trasero, los
/// guardabarros planos sobre las ruedas traseras, a todo el ancho, y el
/// enganche de la cola. Cada uno es un contorno.
pub(super) fn farm_tractor(sketch: &mut Sketch<'_>) {
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width * 0.5);
    let front = unit.steer_axle.as_ref().map_or(0.0, |a| a.position);
    let rear = unit.rear_axle.position;
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    let nose = front - 0.67;
    let cab = [rear - 1.50, rear + 0.15];
    sketch.shape(
        [
            (0.0, y(-0.42)),
            (x(nose), y(-0.30)),
            (x(nose), y(0.30)),
            (0.0, y(0.42)),
        ],
        true,
        Role::Body,
    );
    sketch.shell(
        &[
            (x(nose), y(0.28)),
            (x(nose + 0.12), y(0.38)),
            (x(cab[0]), y(0.44)),
        ],
        Role::Body,
    );
    sketch.shell(
        &[
            (x(cab[0]), y(0.58)),
            (x(cab[0] + 0.25), y(0.78)),
            (x(cab[1] - 0.20), y(0.78)),
            (x(cab[1]), y(0.70)),
        ],
        Role::Body,
    );
    sketch.shape(
        [
            (x(rear - 0.62), -1.0),
            (x(rear + 0.62), -1.0),
            (x(rear + 0.62), 1.0),
            (x(rear - 0.62), 1.0),
        ],
        true,
        Role::Body,
    );
    sketch.shape(
        [
            (x(rear + 0.62), y(-0.40)),
            (1.0, y(-0.30)),
            (1.0, y(0.30)),
            (x(rear + 0.62), y(0.40)),
        ],
        true,
        Role::Body,
    );
    // Techo de la cabina, escape y el lomo del capó.
    sketch.rect(x(cab[0] + 0.20), x(cab[1] - 0.05), y(-0.62), y(0.62));
    manhole(sketch, (cab[0] - 0.28, -0.36), 0.06);
    sketch.pair(&[(x(nose + 0.15), y(0.20)), (x(cab[0] - 0.05), y(0.24))]);
}

/// Remolque de volteo del tractor de la VGU: su caja abierta, con el borde y
/// las costillas de sus barandas.
pub(super) fn farm_tipper(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
    sketch.rect(x(0.06), x(l - 0.06), -0.94, 0.94);
    for k in 1..6 {
        let rib = x(f64::from(k) * l / 6.0);
        sketch.pair(&[(rib, 0.94), (rib, 1.0)]);
    }
}

/// Remolque de plataforma de un tractor agrícola, cargado: las rejas de los
/// extremos y dos hileras de `row` pacas de 2,33 × 1,20 m, con sus hilos.
pub(super) fn bale_trailer(sketch: &mut Sketch<'_>, row: u32) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    let bales: Vec<[f64; 2]> = (0..row)
        .map(|k| x(0.12 + f64::from(k) * (l - 0.24) / f64::from(row)))
        .map(|a| [a, a + x(BALE[0])])
        .collect();
    let (inner, outer) = (y(0.01), y(0.01 + BALE[1]));
    let strings = [0.30, 0.90].map(|v| y(0.01 + v));
    let rack = y(1.22);
    sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
    for at in [0.0, l - 0.06] {
        sketch.rect(x(at), x(at + 0.06), -rack, rack);
    }
    for [a, b] in bales {
        for side in [-1.0, 1.0] {
            sketch.rect(a, b, side * inner, side * outer);
            for string in strings {
                sketch.line(&[(a, side * string), (b, side * string)]);
            }
        }
    }
}

/// Largo y ancho (m) de las pacas de `bale_trailer`.
const BALE: [f64; 2] = [2.33, 1.20];

/// Remolque de cama baja de cuatro ejes: el cuello de cisne, de 4,15 m, la
/// cama a todo el ancho y la plataforma alta sobre las ruedas, desde
/// 10,13 m, como los dibuja la figura de la VGU.
pub(super) fn low_loader(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    sketch.shell(&[(0.0, 0.52), (x(4.15), 0.52)], Role::Body);
    sketch.shell(&[(x(4.15), 1.0), (1.0, 1.0)], Role::Body);
    sketch.line(&[(x(3.35), -0.52), (x(3.35), 0.52)]);
    sketch.rect(x(4.40), x(10.00), -0.86, 0.86);
    sketch.line(&[(x(10.13), -1.0), (x(10.13), 1.0)]);
    for side in [-1.0, 1.0] {
        sketch.rect(x(10.30), x(l - 0.25), side * 0.42, side * 0.94);
    }
}

/// Carro con escala, en los dos rectángulos de su planta de cálculo: la
/// cabina, desde 1,80 m del frente, donde termina la escala que sale delante
/// de ella, la caja hasta la cola y la escala, de 1,85 m de ancho, plegada
/// encima hasta 12,86 m del frente: la canastilla de su punta, los tramos con
/// sus peldaños y la plataforma de su torreón.
pub(super) fn ladder_truck(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    cab_from(sketch, x(1.80), x(5.35), 1.0, false);
    sketch.shell(&[(x(5.42), 1.0), (1.0, 1.0)], Role::Body);
    sketch.shape(
        [
            (0.0, -LADDER),
            (x(12.86), -LADDER),
            (x(12.86), LADDER),
            (0.0, LADDER),
        ],
        true,
        Role::Body,
    );
    for at in [1.35, 10.90] {
        sketch.line(&[(x(at), -LADDER), (x(at), LADDER)]);
    }
    for k in 0..17 {
        let rung = x(1.75 + f64::from(k) * 0.55);
        sketch.line(&[(rung, -0.36), (rung, 0.36)]);
    }
    sketch.pair(&[(x(1.35), 0.36), (x(12.30), 0.36)]);
    sketch.pair(&[(x(2.20), 0.50), (x(12.30), 0.50)]);
}

/// Camión quitanieves: la hoja plegada, oblicua dentro de su metro de fondo,
/// con el canto izquierdo delante, el que echa la nieve a la derecha; el
/// soporte, y el camión, más angosto que la hoja, con su cabina hasta 0,82 m
/// detrás del eje delantero y su plataforma con barandas.
pub(super) fn snow_plough(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    // La hoja: un canto llega al frente y el otro, al fondo de su rectángulo.
    let blade: [Point; 4] = [(0.62, -1.0), (1.0, -1.0), (0.38, 1.0), (0.0, 1.0)];
    sketch.shape(blade.map(|(a, b)| (x(a), b)), true, Role::Body);
    sketch.shape(
        [
            (x(0.82), -PLOUGH_MOUNT),
            (x(1.45), -PLOUGH_MOUNT),
            (x(1.45), PLOUGH_MOUNT),
            (x(0.82), PLOUGH_MOUNT),
        ],
        true,
        Role::Body,
    );
    cab_from(sketch, x(1.45), x(3.67), PLOUGH_TRUCK * 0.96, false);
    sketch.shell(&[(x(3.80), PLOUGH_TRUCK), (1.0, PLOUGH_TRUCK)], Role::Body);
    sketch.rect(
        x(3.88),
        x(l - 0.08),
        -PLOUGH_TRUCK * 0.94,
        PLOUGH_TRUCK * 0.94,
    );
}

/// Tractor barredor de las Vejregler: la pala oblicua, con el canto izquierdo
/// delante, su brazo, el capó angosto desde 0,49 m delante del eje delantero,
/// y la cabina con los guardabarros, a todo el ancho, desde 0,91 m delante
/// del trasero hasta la cola.
pub(super) fn path_tractor(sketch: &mut Sketch<'_>) {
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width * 0.5);
    let front = unit.steer_axle.as_ref().map_or(0.0, |a| a.position);
    let rear = unit.rear_axle.position;
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    let (nose, cab) = (front - 0.49, rear - 0.91);
    let blade: [Point; 4] = [(0.0, 1.0), (0.24, 1.0), (0.62, -1.0), (0.38, -1.0)];
    sketch.shape(blade.map(|(a, b)| (x(a), b)), true, Role::Body);
    sketch.shape(
        [
            (x(0.40), y(-0.12)),
            (x(nose), y(-0.12)),
            (x(nose), y(0.12)),
            (x(0.40), y(0.12)),
        ],
        true,
        Role::Body,
    );
    sketch.shell(
        &[
            (x(nose), y(0.19)),
            (x(nose + 0.08), y(0.24)),
            (x(cab), y(0.28)),
        ],
        Role::Body,
    );
    sketch.shell(&[(x(cab), 1.0), (1.0, 1.0)], Role::Body);
    // Techo de la cabina, escape y el lomo del capó.
    sketch.rect(x(cab + 0.12), x(rear + 0.30), y(-0.46), y(0.46));
    manhole(sketch, (cab - 0.20, -0.18), 0.04);
    sketch.pair(&[(x(nose + 0.10), y(0.12)), (x(cab - 0.05), y(0.15))]);
}

/// Remolque del tractor barredor: la lanza y la caja abierta, en los dos
/// rectángulos de su planta de cálculo (`Unit::body`).
pub(super) fn path_trailer(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let [bar, tray] = sketch.unit.body.as_slice() else {
        sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
        return;
    };
    let (from, half) = (tray.from / l, bar.width / sketch.unit.width);
    sketch.shape(
        [(0.0, -half), (from, -half), (from, half), (0.0, half)],
        true,
        Role::Body,
    );
    sketch.shell(&[(from, 1.0), (1.0, 1.0)], Role::Body);
    sketch.rect(from + 0.05 / l, 1.0 - 0.05 / l, -0.92, 0.92);
}

/// Semirremolque de plataforma, con la baranda de su frente, las tablas del
/// piso a lo ancho y su carga, dos vigas de hormigón a lo largo.
pub(super) fn flatbed(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
    sketch.line(&[(0.14 / l, -1.0), (0.14 / l, 1.0)]);
    let planks = 14;
    for k in 1..planks {
        let at = (0.14 + f64::from(k) * (l - 0.14) / f64::from(planks)) / l;
        sketch.line(&[(at, -0.94), (at, 0.94)]);
    }
    sketch.pair(&[(0.14 / l, 0.94), (1.0, 0.94)]);
    let half = sketch.unit.width * 0.5;
    for side in [-1.0, 1.0] {
        sketch.rect(
            0.70 / l,
            1.0 - 0.35 / l,
            side * 0.08 / half,
            side * 0.96 / half,
        );
    }
}

/// Los troncos de un maderero, a todo el largo de su unidad y `across` metros
/// a cada lado del eje, con los bordes de los `logs` de arriba, y los dos
/// soportes en que se apoyan, a todo el ancho con sus estacas: el de la unidad
/// que tira, en el enganche, y el del remolque. En los de Columbia Británica,
/// seis en 2,40 m; en el de Alberta, ocho en 3,00 m.
pub(super) fn log_load(sketch: &mut Sketch<'_>, across: f64, logs: u32) {
    let unit = sketch.unit;
    let (l, half) = (unit.length, unit.width * 0.5);
    let side = across / half;
    let mut body = |from: f64, to: f64, side: f64| {
        sketch.shape(
            [(from, -side), (to, -side), (to, side), (from, side)],
            true,
            Role::Body,
        );
    };
    body(0.0, 1.0, side);
    for bunk in [unit.front_overhang, unit.rear_axle.position] {
        body((bunk - 0.09) / l, (bunk + 0.09) / l, 1.0);
    }
    let log = 2.0 * across / f64::from(logs);
    for k in 1..logs {
        let y = (-across + f64::from(k) * log) / half;
        sketch.line(&[(0.0, y), (1.0, y)]);
    }
}

/// El jeep y los remolques de los madereros de Canadá: su bastidor,
/// con los travesaños, y la viga que lleva el soporte giratorio de los
/// troncos, a `bunk` metros del frente.
pub(super) fn bunk_frame(sketch: &mut Sketch<'_>, bunk: f64) {
    let l = sketch.unit.length;
    sketch.shape(
        [(0.0, -0.36), (1.0, -0.36), (1.0, 0.36), (0.0, 0.36)],
        true,
        Role::Body,
    );
    for k in 1..7 {
        let at = f64::from(k) / 7.0;
        sketch.line(&[(at, -0.36), (at, 0.36)]);
    }
    let (from, to) = ((bunk - 0.09) / l, (bunk + 0.09) / l);
    sketch.shape(
        [(from, -1.0), (to, -1.0), (to, 1.0), (from, 1.0)],
        true,
        Role::Body,
    );
}

/// Carro de bomberos con plataforma de Hong Kong, en los rectángulos de su
/// planta de cálculo: el brazo, que asoma delante de la cabina y detrás de la
/// carrocería, y la cesta, en la cola.
pub(super) fn platform_fire_truck(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    let (boom, cage) = (0.83 / 2.44, 1.90 / 2.44);
    cab_from(sketch, x(1.62), x(4.10), 1.0, false);
    sketch.shell(&[(x(4.16), 1.0), (x(10.84), 1.0)], Role::Body);
    sketch.shape(
        [
            (0.0, -boom),
            (x(11.07), -boom),
            (x(11.07), boom),
            (0.0, boom),
        ],
        true,
        Role::Body,
    );
    sketch.shell(&[(x(11.07), cage), (1.0, cage)], Role::Body);
    sketch.rect(x(11.15), x(l - 0.08), -cage + 0.07, cage - 0.07);
    sketch.pair(&[(x(0.10), boom * 0.62), (x(10.95), boom * 0.62)]);
    for at in [1.10, 9.60] {
        sketch.line(&[(x(at), -boom), (x(at), boom)]);
    }
    manhole(sketch, (8.80, 0.0), 0.62);
}

/// Bus escolar con capó (el S-BUS-11 de AASHTO): el capó, más angosto, hasta
/// 1,95 m del frente, y la carrocería, a todo el ancho, con el parabrisas y
/// las escotillas de su techo.
pub(super) fn school_bus(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let x = |metres: f64| metres / l;
    sketch.shell(&[(0.0, 0.62), (x(0.14), 0.80), (x(1.95), 0.86)], Role::Body);
    sketch.shell(
        &[
            (x(1.95), 0.92),
            (x(2.15), 1.0),
            (x(l - 0.12), 1.0),
            (1.0, 0.94),
        ],
        Role::Body,
    );
    sketch.pair(&[(x(0.25), 0.40), (x(1.85), 0.46)]);
    sketch.line(&[(x(2.02), -0.84), (x(1.97), 0.0), (x(2.02), 0.84)]);
    sketch.line(&[(x(2.42), -0.90), (x(2.34), 0.0), (x(2.42), 0.90)]);
    for at in [4.60, 8.40] {
        sketch.rect(x(at), x(at + 0.60), -0.26, 0.26);
    }
    sketch.pair(&[(x(2.60), 0.88), (x(l - 0.25), 0.88)]);
}

/// Remolque de un automóvil de los Países Bajos, en los tres rectángulos de su
/// planta de cálculo: la caja, con el borde de su techo, y los guardabarros de
/// sus ruedas, que van por fuera de ella. El de caballos (`horses`) tiene el
/// frente redondeado, su rampa trasera de una pieza y el mamparo del frente; el
/// de caja, las costillas de su techo y sus dos puertas traseras.
pub(super) fn car_trailer(sketch: &mut Sketch<'_>, horses: bool) {
    let l = sketch.unit.length;
    let [ahead, _, _] = sketch.unit.body.as_slice() else {
        sketch.shell(&[(0.0, 1.0), (1.0, 1.0)], Role::Body);
        return;
    };
    let half = ahead.width / sketch.unit.width;
    let x = |metres: f64| metres / l;
    if horses {
        sketch.shell(
            &[(0.0, half * 0.60), (x(0.42), half), (1.0, half)],
            Role::Body,
        );
        sketch.shell(
            &[
                (x(0.09), half * 0.54),
                (x(0.48), half * 0.92),
                (x(l - 0.07), half * 0.92),
            ],
            Role::Detail,
        );
        sketch.line(&[(x(0.75), -half), (x(0.75), half)]);
    } else {
        sketch.shell(&[(0.0, half), (1.0, half)], Role::Body);
        sketch.rect(x(0.06), x(l - 0.06), -half * 0.94, half * 0.94);
        for k in 1..6 {
            let rib = x(f64::from(k) * l / 6.0);
            sketch.line(&[(rib, -half * 0.94), (rib, half * 0.94)]);
        }
        sketch.line(&[(x(l - 0.06), 0.0), (1.0, 0.0)]);
    }
    wheel_guards(sketch);
}

/// Los guardabarros de las ruedas de un remolque que asoman de su carrocería:
/// entre ella y el costado de la unidad, en el rectángulo del medio de su
/// planta de cálculo.
pub(super) fn wheel_guards(sketch: &mut Sketch<'_>) {
    let l = sketch.unit.length;
    let [ahead, wheels, _] = sketch.unit.body.as_slice() else {
        return;
    };
    let half = ahead.width / sketch.unit.width;
    let (from, to) = (wheels.from / l, wheels.to / l);
    for side in [-1.0, 1.0] {
        sketch.shape(
            [
                (from, side * half),
                (from, side),
                (to, side),
                (to, side * half),
            ],
            true,
            Role::Body,
        );
    }
}

/// Scooter de movilidad de cuatro ruedas, a las medidas de su unidad: la nariz
/// con su canasto, el piso, la carrocería del motor bajo el asiento, que cubre
/// las ruedas traseras hasta el costado, el asiento con su respaldo y sus
/// apoyabrazos, y el manubrio.
pub(super) fn mobility_scooter(sketch: &mut Sketch<'_>) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    sketch.shell(
        &[
            (0.0, y(0.20)),
            (x(0.10), y(0.31)),
            (x(0.34), y(0.31)),
            (x(0.44), y(0.23)),
            (x(0.70), y(0.23)),
            (x(0.84), y(0.36)),
            (x(l - 0.08), y(0.36)),
            (1.0, y(0.28)),
        ],
        Role::Body,
    );
    // El canasto, el manubrio, el asiento, su respaldo y los apoyabrazos.
    sketch.rect(x(0.03), x(0.27), y(-0.17), y(0.17));
    sketch.rect(x(0.45), x(0.49), y(-0.29), y(0.29));
    sketch.rect(x(0.655), x(1.12), y(-0.25), y(0.25));
    sketch.rect(x(1.045), x(1.235), y(-0.235), y(0.235));
    for side in [-1.0, 1.0] {
        sketch.rect(x(0.785), x(1.095), side * y(0.25), side * y(0.295));
    }
}

/// Cosechadora de los Países Bajos, en orden de viaje: el cabezal plegado del
/// frente, su embocador, la cabina, la tolva de grano con su tapa, el motor y
/// el picador de la cola, y el tubo de descarga plegado a la izquierda.
pub(super) fn combine_harvester(sketch: &mut Sketch<'_>) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    sketch.shape(
        [(0.0, -1.0), (x(1.90), -1.0), (x(1.90), 1.0), (0.0, 1.0)],
        true,
        Role::Body,
    );
    for divider in [0.0, 0.5, 1.0] {
        sketch.pair(&[(0.0, y(divider)), (x(1.35), y(divider))]);
    }
    sketch.line(&[(x(1.35), -1.0), (x(1.35), 1.0)]);
    sketch.shape(
        [
            (x(1.90), y(-0.72)),
            (x(2.75), y(-0.62)),
            (x(2.75), y(0.62)),
            (x(1.90), y(0.72)),
        ],
        true,
        Role::Body,
    );
    sketch.shell(
        &[
            (x(2.55), y(0.80)),
            (x(2.75), y(0.93)),
            (x(4.20), y(0.95)),
            (x(4.30), y(0.95)),
        ],
        Role::Body,
    );
    sketch.shell(
        &[
            (x(4.30), y(1.42)),
            (x(9.60), y(1.42)),
            (x(10.40), y(1.20)),
            (x(11.60), y(1.10)),
            (1.0, y(1.00)),
        ],
        Role::Body,
    );
    // Techo de la cabina, tapa de la tolva, rejilla del motor y picador.
    sketch.rect(x(2.80), x(4.15), y(-0.80), y(0.80));
    sketch.rect(x(4.55), x(7.05), y(-1.18), y(1.18));
    sketch.line(&[(x(4.55), 0.0), (x(7.05), 0.0)]);
    sketch.rect(x(7.35), x(9.35), y(-0.95), y(0.95));
    sketch.line(&[(x(10.60), y(-1.12)), (x(10.60), y(1.12))]);
    // El tubo de descarga, plegado sobre el costado izquierdo.
    sketch.rect(x(4.70), x(11.20), y(1.20), y(1.48));
}

/// Camión de rescate: la cabina, la grúa plegada detrás de ella, la
/// plataforma con sus barandas y su cabrestante, y el elevador de ruedas de la
/// cola.
pub(super) fn recovery_truck(sketch: &mut Sketch<'_>) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let axle = sketch.unit.steer_axle.as_ref().map_or(1.60, |a| a.position);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    cab_from(sketch, 0.0, x(axle + 0.82), 0.98, false);
    // El bastidor, bajo la grúa, de la cabina a la plataforma.
    sketch.shape(
        [
            (x(axle + 0.82), y(-0.42)),
            (x(3.45), y(-0.42)),
            (x(3.45), y(0.42)),
            (x(axle + 0.82), y(0.42)),
        ],
        true,
        Role::Body,
    );
    // La grúa: su columna y sus brazos, plegados a lo ancho.
    sketch.rect(x(2.60), x(3.30), y(-1.20), y(1.20));
    sketch.rect(x(2.75), x(3.15), y(-1.12), y(0.90));
    manhole(sketch, (2.95, 0.0), 0.24);
    // La plataforma, sus barandas y su cabrestante.
    sketch.shell(&[(x(3.45), 1.0), (x(11.10), 1.0)], Role::Body);
    sketch.rect(x(3.45), x(3.95), y(-0.45), y(0.45));
    sketch.pair(&[(x(3.45), y(1.17)), (x(11.10), y(1.17))]);
    for k in 1..7 {
        let at = x(3.95 + f64::from(k) * 1.02);
        sketch.line(&[(at, y(-1.17)), (at, y(1.17))]);
    }
    // El elevador de ruedas: su brazo y su travesaño.
    sketch.shape(
        [
            (x(11.10), y(-0.20)),
            (x(11.70), y(-0.20)),
            (x(11.70), y(-0.95)),
            (1.0, y(-0.95)),
            (1.0, y(0.95)),
            (x(11.70), y(0.95)),
            (x(11.70), y(0.20)),
            (x(11.10), y(0.20)),
        ],
        true,
        Role::Body,
    );
}

/// Carro de bomberos con escala giratoria de los Países Bajos: la cesta, que
/// asoma delante de la cabina, la cabina doble, la caja de equipos hasta la
/// cola y, encima, la escala plegada sobre su torreta trasera.
pub(super) fn turntable_ladder(sketch: &mut Sketch<'_>) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    sketch.shape(
        [
            (0.0, y(-0.95)),
            (x(0.72), y(-0.95)),
            (x(0.72), y(0.95)),
            (0.0, y(0.95)),
        ],
        true,
        Role::Body,
    );
    cab_from(sketch, x(0.72), x(3.25), 0.98, false);
    sketch.shell(
        &[(x(3.32), 1.0), (x(l - 0.20), 1.0), (1.0, 0.94)],
        Role::Body,
    );
    // La cesta, la escala con sus peldaños y la torreta.
    sketch.rect(x(0.06), x(1.10), y(-0.88), y(0.88));
    sketch.rect(x(1.10), x(11.55), y(-0.45), y(0.45));
    for k in 0..12 {
        let rung = x(1.65 + f64::from(k) * 0.68);
        sketch.line(&[(rung, y(-0.40)), (rung, y(0.40))]);
    }
    sketch.rect(x(9.20), x(11.00), y(-0.90), y(0.90));
}

/// Autobomba: la cabina doble de la tripulación, hasta 1,75 m detrás del eje
/// delantero, la caja de equipos, la baranda del techo, la escala de mano en su
/// soporte y el monitor de agua.
pub(super) fn pumper(sketch: &mut Sketch<'_>) {
    let (l, half) = (sketch.unit.length, sketch.unit.width * 0.5);
    let (x, y) = (|metres: f64| metres / l, |metres: f64| metres / half);
    let axle = sketch.unit.steer_axle.as_ref().map_or(1.25, |a| a.position);
    let (back, body) = (axle + 1.75, axle + 1.82);
    cab_from(sketch, 0.0, x(back), 1.0, false);
    sketch.shell(
        &[(x(body), 1.0), (x(l - 0.10), 1.0), (1.0, 0.96)],
        Role::Body,
    );
    sketch.rect(x(body + 0.10), x(l - 0.10), -0.90, 0.90);
    // La escala, con sus peldaños.
    let (from, to) = (body + 0.45, l - 0.25);
    sketch.rect(x(from), x(to), 0.34, 0.74 + y(0.05));
    let rungs = ((to - from - 0.2) / 0.64) as u32;
    for k in 0..=rungs {
        let rung = x(from + 0.12 + f64::from(k) * 0.64);
        sketch.line(&[(rung, 0.34), (rung, 0.74 + y(0.05))]);
    }
    // El monitor, con su base.
    manhole(sketch, (body + 0.95, -0.30 * half), 0.16);
    let barrel = [-0.30 - y(0.08), -0.30 + y(0.08)];
    sketch.rect(x(body + 0.33), x(body + 1.15), barrel[0], barrel[1]);
}
