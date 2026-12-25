//! Vista lateral de los vehículos, independiente del dibujo CAD.
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Mutex, OnceLock,
};

use crate::{RearSteering, Silhouette, Unit, Vehicle};

mod projected;
mod unimog;

// Las alturas de la silueta son proporciones de dibujo, no medidas: no se
// acotan. Todas en metros sobre el suelo.

/// Alto de la carrocería de un bus.
const BUS_HEIGHT: f64 = 3.1;
/// Bajo de la carrocería de un bus.
const BUS_SILL: f64 = 0.32;
/// Alto de un auto.
const AUTO_HEIGHT: f64 = 1.45;
/// Bajo de la carrocería de un auto.
const AUTO_SILL: f64 = 0.3;
/// Alto de la cabina de un camión o tracto.
const CAB_HEIGHT: f64 = 3.0;
/// Alto de la caja de un camión o de su remolque.
const BOX_HEIGHT: f64 = 3.5;
/// Piso de la carga: el de la caja de un camión o de su remolque y el del
/// semirremolque, que apoya en la quinta rueda del tracto.
const CARGO_FLOOR: f64 = 1.35;
/// Bajo de los largueros del chasis bajo el piso de la carga.
const RAIL_BOTTOM: f64 = CARGO_FLOOR - 0.25;
/// Alto del semirremolque.
const TRAILER_HEIGHT: f64 = 4.0;
/// Los soportes de una carga (`Unit::is_load`), donde ella empieza.
const LOAD_FLOOR: f64 = 1.85;
/// Radio de las ruedas de un vehículo pesado.
const HEAVY_WHEEL_RADIUS: f64 = 0.5;
/// Radio de las ruedas de un auto.
const AUTO_WHEEL_RADIUS: f64 = 0.33;
/// Holgura entre una rueda y el arco de la carrocería sobre ella.
const ARCH_GAP: f64 = 0.08;
/// Ancho de una puerta de bus, de dos hojas.
const BUS_DOOR: f64 = 1.2;
/// Largo máximo de la cabina de un camión o tracto, en metros.
const CAB_LENGTH: f64 = 2.2;

/// Radio de las ruedas de una silueta.
fn wheel_radius(kind: Silhouette) -> f64 {
    if kind == Silhouette::Auto {
        AUTO_WHEEL_RADIUS
    } else {
        HEAVY_WHEEL_RADIUS
    }
}

/// Radio de una rueda de `radius` con su eje en `x` que no pasa de los
/// extremos `(x0, x1)` de su unidad: el mismo o el que llega justo a uno.
fn fitted(radius: f64, x: f64, (x0, x1): (f64, f64)) -> f64 {
    radius.min(x - x0).min(x1 - x)
}

/// Una esquina de un contorno: dónde está, el radio con que se redondea y el
/// bulge del tramo que sale de ella (el de un arco de rueda; 0 si es recto).
#[derive(Clone, Copy)]
struct Corner {
    x: f64,
    y: f64,
    r: f64,
    bulge: f64,
}

/// Esquina en `(x, y)` redondeada con radio `r` (0: viva).
fn k(x: f64, y: f64, r: f64) -> Corner {
    Corner {
        x,
        y,
        r,
        bulge: 0.0,
    }
}

/// Vértices `(x, y, bulge)` de un contorno con sus esquinas redondeadas: cada
/// esquina con radio se cambia por un arco tangente a sus dos lados, que
/// deben ser rectos. El arco se achica si el lado no da para el radio.
fn fillet(corners: &[Corner], closed: bool) -> Vec<(f64, f64, f64)> {
    let n = corners.len();
    let mut out = Vec::with_capacity(2 * n);
    for (i, c) in corners.iter().enumerate() {
        let inner = closed || (i > 0 && i + 1 < n);
        if c.r <= 0.0 || !inner || n < 3 {
            out.push((c.x, c.y, c.bulge));
            continue;
        }
        let p = corners[(i + n - 1) % n];
        let q = corners[(i + 1) % n];
        let (ix, iy) = (c.x - p.x, c.y - p.y);
        let (ox, oy) = (q.x - c.x, q.y - c.y);
        let (li, lo) = (ix.hypot(iy), ox.hypot(oy));
        // Ángulo que gira el contorno en la esquina, + a la izquierda.
        let turn = (ix * oy - iy * ox).atan2(ix * ox + iy * oy);
        if li < 1e-9 || lo < 1e-9 || turn.abs() < 1e-6 || turn.abs() > 3.0 {
            out.push((c.x, c.y, c.bulge));
            continue;
        }
        let t = (c.r * (turn.abs() / 2.0).tan()).min(0.5 * li).min(0.5 * lo);
        out.push((c.x - ix / li * t, c.y - iy / li * t, (turn / 4.0).tan()));
        out.push((c.x + ox / lo * t, c.y + oy / lo * t, 0.0));
    }
    out
}

/// Agrega a `out` el bajo de una carrocería a la altura `sill`, recorrido de
/// adelante (`from`) hacia atrás (`to`), con un arco sobre cada rueda de
/// `axles` (x crecientes, ruedas de radio `radius`) que cabe entero en él.
fn sill_with_arches(
    out: &mut Vec<Corner>,
    (from, to): (f64, f64),
    sill: f64,
    axles: &[f64],
    radius: f64,
) {
    let dy = sill - radius;
    if dy.abs() >= radius + ARCH_GAP {
        return;
    }
    let half = arch_half(sill, radius);
    // El arco pasa por encima de la rueda, en sentido horario.
    let sweep = std::f64::consts::PI - 2.0 * dy.atan2(half);
    let mut last = from;
    for &x in axles {
        if x - half < last + 0.05 || x + half > to - 0.05 {
            continue;
        }
        out.push(Corner {
            x: x - half,
            y: sill,
            r: 0.0,
            bulge: -(sweep / 4.0).tan(),
        });
        out.push(k(x + half, sill, 0.0));
        last = x + half;
    }
}

/// Mitad del ancho del arco de una rueda de `radius` cortado a la altura
/// `sill`.
fn arch_half(sill: f64, radius: f64) -> f64 {
    let arch = radius + ARCH_GAP;
    (arch * arch - (sill - radius).powi(2)).max(0.0).sqrt()
}

/// Dónde cae cada unidad a lo largo del vehículo recto: `front` es la
/// distancia de su frente al frente de la primera unidad y `hitch`, la del
/// enganche con la unidad que sigue.
pub struct Placed<'a> {
    pub unit: &'a Unit,
    pub front: f64,
    pub hitch: Option<f64>,
    front_group: &'static [f64],
    rear_group: &'static [f64],
}

/// Posiciones de las unidades en el conjunto recto, medidas desde el frente.
pub fn layout(vehicle: &Vehicle) -> Vec<Placed<'_>> {
    let mut placed: Vec<Placed> = Vec::new();
    for (index, unit) in vehicle.units.iter().enumerate() {
        let front = match placed.last() {
            // El voladizo delantero de una unidad arrastrada se mide desde
            // el enganche: su frente queda esa distancia delante de él.
            Some(prev) => prev.hitch.unwrap_or(prev.front + prev.unit.length) - unit.front_overhang,
            None => 0.0,
        };
        let hitch = unit
            .hitch_from_rear_axle
            .map(|behind| front + unit.rear_axle.position + behind);
        placed.push(Placed {
            unit,
            front,
            hitch,
            front_group: front_group(&vehicle.id, index),
            rear_group: rear_group(&vehicle.id, index),
        });
    }
    placed
}

/// Desplazamientos gráficos desde el eje direccional equivalente (doble eje delantero 8×4 u 8×2).
pub(crate) fn front_group(id: &str, index: usize) -> &'static [f64] {
    let id = id
        .strip_suffix(crate::vehicle::UNCOUPLED_ID_SUFFIX)
        .unwrap_or(id);
    match (id, index) {
        // El eje direccional del perfil es el primero de los dos (el que
        // traza la rueda más abierta); el segundo va 1,75 m detrás.
        ("ficha-camion-mixer-arocs-3236", 0) => &[0.0, 1.750],
        // El eje direccional del bus es el primero de los dos (ver su ficha).
        ("ficha-bus-marcopolo-paradiso-1800dd", 0) => &[0.0, 1.400],
        // El eje direccional equivalente del B4-1 del DG-2018 va al centro
        // de sus dos ejes delanteros, a 1,70 m, medidos a escala en la
        // Figura 202.19 (p. 50).
        ("dg2018-b4-1", 0) => &[-0.85, 0.85],
        _ => &[0.0],
    }
}

/// Desplazamientos gráficos desde el eje cinemático equivalente.
pub(crate) fn rear_group(id: &str, index: usize) -> &'static [f64] {
    // El tracto solo (`Vehicle::without_trailers`) lleva los ejes del completo.
    let id = id
        .strip_suffix(crate::vehicle::UNCOUPLED_ID_SUFFIX)
        .unwrap_or(id);
    const TANDEM: &[f64] = &[-0.61, 0.61];
    // Los grupos de los vehículos de diseño de Austroads de ejes a 1,30 m.
    const AU_TANDEM: &[f64] = &[-0.65, 0.65];
    const AU_TRIDEM: &[f64] = &[-1.30, 0.0, 1.30];
    match (id, index) {
        ("dg2018-t3s3", 1) => &[-1.22, 0.0, 1.22],
        (
            "dg2018-t3s3" | "redevu-bus-clase-b" | "dg2018-b3-1" | "aashto-su-12" | "aashto-bus-14",
            0,
        ) => TANDEM,
        // DG-2018: los dos ejes traseros del B4-1, a 1,66 m (Figura 202.19,
        // p. 50), y los tándem del T3S2S2, a 1,50 m (Figura 202.43, p. 78),
        // medidos a escala; el T3S2S1S2, que el manual no dibuja, lleva los
        // del T3S2S2.
        ("dg2018-b4-1", 0) => &[-0.83, 0.83],
        ("dg2018-t3s2s2", 0..=2) | ("dg2018-t3s2s1s2", 0 | 1 | 3) => &[-0.75, 0.75],
        ("redevu-tracto-semirremolque" | "aashto-wb-19" | "aashto-wb-20", 0 | 1) => TANDEM,
        ("aashto-wb-12", 1) => TANDEM,
        // Los dobles de AASHTO, del Manual de Carreteras del Paraguay
        // (Figuras 3.1_126 y 3.1_127): el tándem de sus tractos, a 1,28 m; el
        // del primer semirremolque del WB-28D, que la figura dibuja sin acotar,
        // a 1,40 m, y los de los semirremolques y del antetren del WB-33D, a
        // 1,22 m.
        ("aashto-wb-28d" | "aashto-wb-33d", 0) => &[-0.64, 0.64],
        ("aashto-wb-28d", 1) => &[-0.70, 0.70],
        ("aashto-wb-33d", 1..=3) => TANDEM,
        // El tándem del remolque casa rodante del P/T de AASHTO: sus ejes a
        // 0,76 m, medidos a escala en la Figura 2-30 (p. 2-83).
        ("aashto-p-t", 1) => &[-0.38, 0.38],
        // Vehículos patrón de la Norma 3.1-IC (Tabla A3.1): los ejes del
        // tándem a 1,40 m y los del remolque y del trídem a 1,30 m.
        ("es31ic-autobus-rigido" | "es31ic-tren-de-carretera", 0) => &[-0.70, 0.70],
        ("es31ic-tren-de-carretera", 1) => &[-0.65, 0.65],
        ("es31ic-vehiculo-articulado", 1) => &[-1.30, 0.0, 1.30],
        // Vehículos de diseño de Corea (도로구조규칙): los ejes del tándem a
        // 1,05 m, medidos a escala en la figura 1-3 de su 해설 (p. 48).
        ("kr-gujo-camion", 0) | ("kr-gujo-semirremolque", 1) => &[-0.525, 0.525],
        // Vehículos de proyecto de la SCT (Manual de Proyecto Geométrico de
        // Carreteras, 2018, figuras III.9 y III.11 a III.14): los ejes del
        // tándem del tracto a 1,28 m; los del camión C, de los semirremolques,
        // del antetren y del remolque, a 1,22 m, que las figuras acotan en los
        // semirremolques del DE-1890 y del DE-1980 y en la caja del remolque,
        // y que se suponen en los demás.
        ("mx-sct-de-1890" | "mx-sct-de-1980" | "mx-sct-de-2545" | "mx-sct-de-2970", 0) => {
            &[-0.64, 0.64]
        }
        ("mx-sct-c", 0)
        | ("mx-sct-de-1890" | "mx-sct-de-1980", 1)
        | ("mx-sct-de-2545" | "mx-sct-de-2970", 1..=3) => TANDEM,
        // Vehículos de proyecto del DNIT (IPR 740, Figuras 49 a 60). Las
        // figuras acotan los ejes del tándem del OR a 1,22 m y los del
        // semirremolque del CG a 1,25 m. El segundo enganche del BT7, 0,625 m
        // detrás del centro del tándem de su primer semirremolque, va sobre
        // su último eje (ejes a 1,25 m), y el del BT9 y del BTL, 1,24 m detrás
        // del centro del eje triple, también (ejes a 1,24 m). Los demás grupos
        // se suponen iguales: los tándem de los tractos y del segundo
        // semirremolque del BT7, a 1,25 m, y los ejes triples del CA y de los
        // segundos semirremolques del BT9 y del BTL, a 1,24 m.
        ("br-dnit-or", 0) => TANDEM,
        ("br-dnit-bt7", 0..=2) | ("br-dnit-bt9" | "br-dnit-btl", 0) | ("br-dnit-cg", 1) => {
            &[-0.625, 0.625]
        }
        ("br-dnit-ca", 1) | ("br-dnit-bt9" | "br-dnit-btl", 1 | 2) => &[-1.24, 0.0, 1.24],
        // Vehículos de diseño de Austroads (AP-G34-23, Figures 2.2 a 2.12),
        // con los ejes a las distancias que acotan sus figuras: el tándem del
        // remolque del automóvil, a 1,00 m; el del bus articulado y el del
        // tracto del tritrén, a 1,40 m; los demás tándems, el del dolly
        // incluido, y los ejes triples, a 1,30 m, salvo los del tritrén, a
        // 1,25 m.
        ("au-austroads-automovil-remolque", 1) => &[-0.50, 0.50],
        ("au-austroads-bus-articulado" | "au-austroads-tritren", 0) => &[-0.70, 0.70],
        ("au-austroads-camion-bus-rigido" | "au-austroads-bus-rigido-largo", 0) => AU_TANDEM,
        ("au-austroads-semirremolque" | "au-austroads-semirremolque-largo", 0) => AU_TANDEM,
        ("au-austroads-bitren-25" | "au-austroads-bitren-26", 0) => AU_TANDEM,
        ("au-austroads-tren-tipo-1", 0 | 2) => AU_TANDEM,
        ("au-austroads-semirremolque" | "au-austroads-semirremolque-largo", 1) => AU_TRIDEM,
        ("au-austroads-bitren-25" | "au-austroads-bitren-26", 1 | 2) => AU_TRIDEM,
        ("au-austroads-tren-tipo-1", 1 | 3) => AU_TRIDEM,
        ("au-austroads-tritren", 1..=3) => &[-1.25, 0.0, 1.25],
        // Vehículos de diseño de la RTS 18 neozelandesa (2007, figuras de
        // las pp. 7, 8 y 10): los tándems del camión rígido grande y del
        // tracto, a 1,40 m, alrededor de su centro; los cuatro ejes del
        // semirremolque, a 1,30 m, alrededor de su eje equivalente, 9,4 m
        // detrás del pivote y 1,55 m detrás del primero; el motriz y el de
        // arrastre del bus de turismo, a 1,35 m, 0,95 m delante y 0,40 m
        // detrás de su eje equivalente, a 7,2 m del delantero.
        ("nz-rts18-camion-grande" | "nz-rts18-semirremolque", 0) => &[-0.70, 0.70],
        ("nz-rts18-semirremolque", 1) => &[-1.55, -0.25, 1.05, 2.35],
        ("nz-rts18-bus-turismo", 0) => &[-0.95, 0.40],
        // Vehículos tipo de la VGU sueca (Figur 3.7 a 3.23), con los ejes
        // donde los acotan sus figuras. La norma pone el eje equivalente de
        // cada tándem motriz en su punto de apoyo teórico, y no en el medio:
        // a un tercio de la distancia entre sus ejes en el bus Bb. El último
        // eje del Bbsa es direccional: el equivalente va sobre el motriz. Los
        // bogies que las figuras no acotan van a 1,30 m, y los cuatro ejes de
        // la cama baja, centrados en su equivalente, 2,00 m detrás del
        // primero. El tercer eje del «link» del tren modular de 34,50 m,
        // direccional, va 1,78 m detrás del segundo, leído a escala, y se
        // dibuja 4 cm antes, donde su rueda no pasa de la cola del bastidor;
        // el equivalente va en el centro de los tres, a 7,37 m del pivote.
        ("se-vgu-automovil-casa-rodante", 1) => &[-0.35, 0.35],
        ("se-vgu-camion-cisterna" | "se-vgu-bus-3-ejes" | "se-vgu-camion-forestal", 0) => {
            &[-0.40, 0.90]
        }
        ("se-vgu-bus-3-ejes-direccional", 0) => &[0.0, 1.30],
        ("se-vgu-semirremolque" | "se-vgu-cama-baja", 0) => &[-0.60, 0.70],
        ("se-vgu-tren-modular-25", 0) => &[-0.45, 0.85],
        ("se-vgu-tren-modular-34", 0) => &[-0.50, 0.90],
        ("se-vgu-semirremolque", 1)
        | ("se-vgu-camion-forestal" | "se-vgu-tren-modular-25", 1 | 2)
        | ("se-vgu-tren-modular-34", 1) => &[-0.65, 0.65],
        ("se-vgu-tren-modular-34", 2) => &[-1.47, -0.17, 1.57],
        ("se-vgu-tren-modular-34", 3) => &[-1.30, 0.0, 1.30],
        ("se-vgu-tractor-agricola", 1) => &[-0.75, 0.75],
        ("se-vgu-cama-baja", 1) => &[-2.0, -2.0 / 3.0, 2.0 / 3.0, 2.0],
        ("se-vgu-quitanieves", 0) => &[-0.70, 0.70],
        // Vehículos de diseño de Väylävirasto (Finlandia, VO 6/2026, Kuva 2):
        // los ejes a 1,37 m, leídos a escala en la figura del Kam, la única a
        // una sola escala; los del Kapp+p, alrededor del punto medio de los
        // dos primeros de cada grupo, donde lo acota la figura, y el último de
        // su semirremolque, 1,76 m detrás del tercero.
        ("fi-vayla-tren-modular", 0 | 1)
        | ("fi-vayla-camion-remolque", 0 | 1)
        | ("fi-vayla-semirremolque-remolque", 0 | 2) => &[-0.685, 0.685],
        ("fi-vayla-tren-modular", 2) => &[-0.90, 0.90],
        ("fi-vayla-camion-remolque", 2) => &[-1.37, 0.0, 1.37],
        ("fi-vayla-semirremolque-remolque", 1) => &[-0.685, 0.685, 2.055, 3.815],
        ("fi-vayla-semirremolque-remolque", 3) => &[-0.685, 0.685, 2.055],
        // Vehículos de diseño de las WR-D-31-1 polacas (láminas Z.2 a Z.8),
        // con los ejes donde los dibujan sus plantas: los tándems, a 1,26 m,
        // salvo el del bus, a 1,30 m, y el eje triple, a 1,27 m.
        ("pl-wrd31-camion-municipal" | "pl-wrd31-camion" | "pl-wrd31-camion-remolque", 0) => {
            &[-0.63, 0.63]
        }
        ("pl-wrd31-semirremolque", 1) => &[-1.27, 0.0, 1.27],
        ("pl-wrd31-bus-3-ejes", 0) => &[-0.65, 0.65],
        // Vehículos de diseño de la N100 noruega (Figur 5.1.2—3 a —6), con
        // los ejes donde los dibujan los DWG de sus curvas: los bogies, a
        // 1,27 m, y los grupos del tren modular, a 1,25 m. El bus gira sobre
        // el primero de sus dos ejes traseros, como en su curva.
        ("no-n100-camion", 0) | ("no-n100-camion-remolque", 0..=2) => &[-0.635, 0.635],
        ("no-n100-bus-3-ejes", 0) => &[0.0, 1.27],
        ("no-n100-tren-modular", 0) => &[-0.625, 0.625],
        ("no-n100-tren-modular", 1 | 2) => &[-1.25, 0.0, 1.25],
        // Vehículos de diseño de Taiwán (公路路線設計規範, 2026, figuras 1.5.4 y
        // 1.5.5): el segundo eje de cada tándem va 0,6 m detrás de su centro,
        // la cota Ly de sus láminas.
        ("tw-motc-semirremolque-wb12", 1) | ("tw-motc-semirremolque-wb15", 0 | 1) => &[-0.60, 0.60],
        // Vehículos tipo daneses (Vejregler, 2023, pp. 38 a 44), con los ejes
        // donde los acotan o los dibujan sus láminas. Los buses de 13,7 y 15 m
        // giran sobre el motriz, y el tercero, autodireccional, va detrás; los
        // del «link» del tren modular van a 1,82 m, y los del trío de su
        // segundo semirremolque, a 1,31 m.
        ("dk-vr-bus-13", 0) => &[0.0, 1.49],
        ("dk-vr-bus-15", 0) => &[0.0, 1.60],
        ("dk-vr-camion-recolector", 0) => &[-0.675, 0.675],
        ("dk-vr-camion" | "dk-vr-transporte-especial", 0) => &[-0.615, 0.615],
        ("dk-vr-camion-remolque", 0) => &[-0.63, 0.63],
        ("dk-vr-semirremolque", 1) => &[-1.07, 0.0, 1.07],
        ("dk-vr-tren-modular", 0) => &[-0.69, 0.69],
        ("dk-vr-tren-modular", 1) => &[-0.91, 0.91],
        ("dk-vr-tren-modular", 2) => &[-1.31, 0.0, 1.31],
        ("dk-vr-transporte-especial", 1) => &[-1.20, 0.0, 1.20],
        // Vehículos de diseño de Columbia Británica (2019, Figures 720.A a
        // 720.G): el suplemento da un eje por grupo, en su centro, y el del
        // semirremolque del WB-24, a 0,7 m del último (p. 720-3). Los demás
        // tándems se suponen a 1,22 m.
        ("ca-bc-semirremolque-wb24", 1) => &[-0.70, 0.70],
        ("ca-bc-semirremolque-wb15", 0 | 1)
        | ("ca-bc-semirremolque-wb24", 0)
        | ("ca-bc-doble-rmd31" | "ca-bc-doble-rmd32", 0 | 1)
        | ("ca-bc-doble-tpd41", 0..=3)
        | ("ca-bc-camion-maderero", 0 | 2)
        | ("ca-bc-tracto-maderero", 0 | 1 | 3) => TANDEM,
        // Vehículos de Hong Kong (TPDM, vol. 2, 2026): los ejes traseros del
        // carro de bomberos, a 1,355 m (Diagram 2.2.3.4), y los dos del
        // semirremolque, que dibuja el Diagram 2.2.3.6, supuestos a 1,22 m.
        ("hk-tpdm-bomberos", 0) => &[-0.678, 0.677],
        ("hk-tpdm-contenedor", 1) => TANDEM,
        // Vehículos de diseño de Kenia (RDM 1.3, 2025): los del semirremolque
        // DV5, a 1,2 m (Figure 3.7); los demás, que el manual no dibuja,
        // supuestos a 1,22 m.
        ("ke-rdm-semirremolque-15", 1) => &[-0.60, 0.60],
        ("ke-rdm-semirremolque-18" | "ke-rdm-semirremolque-22", 0 | 1)
        | ("ke-rdm-camion-remolque" | "ke-rdm-interlink", 0..=2) => TANDEM,
        // Vehículos de los Países Bajos (pedido n.º 28): el pedido no da la
        // distancia entre los ejes de un grupo. Los del camión van a 1,20 m,
        // la que sale del voladizo trasero que da CROW, desde el último eje
        // (SWOV, informe R-2014-38), y también los del camión de rescate, de
        // su mismo largo y su misma batalla. En los demás se suponen: a
        // 1,30 m los tándems, a 1,31 m los del semirremolque, a 1,50 m los
        // del remolque agrícola y a 0,72 m los de los remolques de automóvil.
        ("nl-crow-camion" | "nl-crow-camion-rescate", 0) => &[-0.60, 0.60],
        ("nl-crow-bus-3-ejes" | "nl-crow-semirremolque" | "nl-crow-camion-remolque", 0) => {
            &[-0.65, 0.65]
        }
        ("nl-crow-semirremolque", 1) => &[-1.31, 0.0, 1.31],
        ("nl-crow-tractor-agricola", 1) => &[-1.50, 0.0, 1.50],
        ("nl-crow-automovil-caballos" | "nl-crow-automovil-remolque", 1) => &[-0.36, 0.36],
        // Vehículos de Indonesia (PDGJ, 2021, Tabel 5-9): los del carro de
        // bomberos, a los 1,45 m que le faltan a su fila para su largo, y los
        // demás, a la separación que imprime la tabla.
        ("id-pdgj-bomberos-3-ejes", 0) => &[-0.725, 0.725],
        ("id-pdgj-camion-3-ejes", 0) => &[-0.675, 0.675],
        ("id-pdgj-semirremolque-4-ejes", 1) => &[-0.65, 0.65],
        ("id-pdgj-semirremolque-6-ejes", 0) => &[-0.6, 0.6],
        ("id-pdgj-semirremolque-6-ejes", 1) => &[-1.3, 0.0, 1.3],
        // Vehículos de Irlanda (DN-GEO-03060, 2023, Appendix A), a las cotas de
        // su lámina: los dos ejes traseros del camión, a 1,4 m; los tres del
        // semirremolque, a 1,33 m; y en el camión con remolque, los del camión, a
        // 1,376 m, y los de su remolque de ejes centrales, a 1,5 m.
        ("ie-dngeo-camion", 0) => &[-0.7, 0.7],
        ("ie-dngeo-semirremolque", 1) => &[-1.33, 0.0, 1.33],
        ("ie-dngeo-camion-remolque", 0) => &[-0.688, 0.688],
        ("ie-dngeo-camion-remolque", 1) => &[-0.75, 0.75],
        // Vehículos de Letonia (LVC, 2025, B.4. a B.11. attēls), con los ejes
        // donde los acotan sus láminas. Los buses de tres ejes giran sobre el
        // motriz, el primero de los dos traseros.
        ("lv-lvc-camion-3-ejes", 0) => &[-0.6, 0.6],
        ("lv-lvc-camion-recolector", 0) | ("lv-lvc-camion-remolque", 0) => &[-0.7, 0.7],
        ("lv-lvc-bus-13", 0) | ("lv-lvc-bus-15", 0) => &[0.0, 1.4],
        ("lv-lvc-semirremolque", 1) => &[-1.4, 0.0, 1.4],
        // Vehículos de Israel (Hanchayot, 2020, gráficos 2.9 y 2.10): la norma
        // no acota los ejes de cada par, que se leen a escala en sus plantas.
        ("il-hanchayot-semirremolque-wb15", 0) | ("il-hanchayot-semirremolque-wb15", 1) => {
            &[-0.635, 0.635]
        }
        ("il-hanchayot-camion-remolque", 0) => &[-0.64, 0.64],
        // Vehículos de Chequia (Metodika de 2015): los dos ejes traseros del bus,
        // a 1,35 m, con su centro donde lo pide su tabla de anchos barridos; los del
        // camión, a los mismos, supuestos, y los tres del semirremolque, a los 1,27 m
        // que dibuja la Obr. 9.
        ("cz-metodika-camion", 0) | ("cz-metodika-bus-3-ejes", 0) => &[-0.675, 0.675],
        ("cz-metodika-semirremolque", 1) => &[-1.27, 0.0, 1.27],
        // Vehículos de Eslovaquia (SSC): los dos ejes traseros del camión de tres,
        // a los 1,40 m que imprime el estudio RÚ 3/2012, y los tres del
        // semirremolque, a los 1,33 m del dibujo del TP 73 6102 (2024).
        ("sk-ssc-camion-3-ejes", 0) | ("sk-ssc-camion-remolque", 0) => &[-0.7, 0.7],
        ("sk-ssc-semirremolque", 1) => &[-1.33, 0.0, 1.33],
        // Vehículos de Islandia (Veghönnunarreglur 01, 2010, pp. 1-11 a 1-17): los
        // de cada grupo, a los 1,35 m que la norma imprime como mínimo y que da su
        // guía de configuración.
        ("is-vhr-camion", 0)
        | ("is-vhr-bus-3-ejes", 0)
        | ("is-vhr-semirremolque-16", 0)
        | ("is-vhr-semirremolque-16", 1)
        | ("is-vhr-semirremolque-18", 0)
        | ("is-vhr-camion-remolque-22", 0)
        | ("is-vhr-camion-remolque-22", 2)
        | ("is-vhr-camion-remolque-25", 0)
        | ("is-vhr-camion-remolque-25", 2) => &[-0.675, 0.675],
        ("is-vhr-semirremolque-18", 1) => &[-1.35, 0.0, 1.35],
        // Vehículos de Ghana (RDG 2023, Figures 5.45, 5.47 y 5.48): la guía no
        // acota los ejes de cada par, que se leen a escala en sus plantas.
        ("gh-rdg-camion-12", 0) => &[-0.565, 0.565],
        ("gh-rdg-semirremolque-17", 1) => &[-0.65, 0.65],
        ("gh-rdg-semirremolque-21", 0) | ("gh-rdg-semirremolque-21", 1) => &[-0.66, 0.66],
        // Los conjuntos de Honduras (SOPTRAVI, 1996, gráficos 3-I-15 y 3-I-16): los
        // dos ejes de cada par, a los 1,2 m que acotan sus plantas.
        ("hn-soptravi-semirremolque-t2-s2", 1)
        | ("hn-soptravi-semirremolque-t3-s2", 0)
        | ("hn-soptravi-semirremolque-t3-s2", 1) => &[-0.6, 0.6],
        // Vehículos de Croacia (Hrvatske ceste, 2014, Slike D.2 y D.3): los dos
        // ejes traseros de los camiones y del tracto, a los 1,37 m que acota la
        // guía, y los del remolque de ejes centrales, a sus 1,80 m. Los tres del
        // semirremolque, a 1,31 m, leídos en su alzado: gira sobre el último, el
        // que da los anchos de la tabla de la guía.
        ("hr-hc-semirremolque", 0)
        | ("hr-hc-camion-remolque-ejes-centrales", 0)
        | ("hr-hc-camion-remolque", 0) => &[-0.685, 0.685],
        ("hr-hc-semirremolque", 1) => &[-2.62, -1.31, 0.0],
        ("hr-hc-camion-remolque-ejes-centrales", 1) => &[-0.9, 0.9],
        // Vehículos de Armenia (HHShN 32-01, 2022, tablas 65 y 66), con los ejes
        // donde los acota la norma. El bus gira sobre el segundo de los tres, porque
        // su figura dibuja el último dirigido.
        ("am-hhshn-bus", 0) => &[0.0, 1.3],
        ("am-hhshn-camion", 0) | ("am-hhshn-camion-remolque", 0) => &[-0.7, 0.7],
        ("am-hhshn-semirremolque", 1) => &[-1.33, 0.0, 1.33],
        // El semirremolque de Mozambique (ANE, 2019), con los 1,2 m entre sus dos
        // ejes que acota la Figura 4-3.
        ("mz-ane-semirremolque", 1) => &[-0.6, 0.6],
        // Vehículos de Ucrania (HBN V.2.3-37641918-555:2016, figura A.1): los dos
        // ejes traseros del bus, a los 1,30 m que acota; los de los dos camiones
        // con remolque, leídos en ella, porque solo acota el centro de cada par.
        ("ua-hbn-bus-3-ejes", 0) => &[-0.65, 0.65],
        ("ua-hbn-camion-remolque-22", 0) => &[-0.75, 0.75],
        ("ua-hbn-camion-remolque-22", 1) => &[-0.68, 0.68],
        ("ua-hbn-camion-remolque-22", 2) => &[-0.64, 0.64],
        ("ua-hbn-camion-remolque-25", 0) => &[-0.8, 0.8],
        ("ua-hbn-camion-remolque-25", 1) => &[-0.67, 0.67],
        ("ua-hbn-camion-remolque-25", 2) => &[-0.71, 0.71],
        // Vehículos de California (HDM, 2023, Figures 404.5A a 404.5F): los de los
        // tractos y los buses, que no acota, leídos a escala en sus plantas, 4,2
        // pies; los de los semirremolques, a 4 pies.
        ("us-ca-hdm-semirremolque-staa", 0)
        | ("us-ca-hdm-semirremolque-legal", 0)
        | ("us-ca-hdm-bus-12", 0)
        | ("us-ca-hdm-bus-14", 0) => &[-0.64, 0.64],
        ("us-ca-hdm-semirremolque-staa", 1) | ("us-ca-hdm-semirremolque-legal", 1) => {
            &[-0.61, 0.61]
        }
        // Vehículos de Alberta (HGDG, 1999, Figures D-5a a D-5l): los pares, a
        // los 1,2 m que acotan las plantas del WB-12, del WB-15 y del WB-17,
        // también los que las demás dibujan sin acotar, de 1,2 a 1,4 m. Los
        // tres ejes del semirremolque del WB-21 y del primero del WB-23, los de
        // la casa rodante y los del tracto y el jeep del maderero, leídos en
        // sus plantas; los del remolque de poste, a las cotas de su vista
        // lateral.
        ("ca-ab-hgdg-automovil-casa-rodante", 1) => &[-0.35, 0.35],
        ("ca-ab-hgdg-bus-interurbano", 0)
        | ("ca-ab-hgdg-semirremolque-wb12", 1)
        | ("ca-ab-hgdg-semirremolque-wb15", 0)
        | ("ca-ab-hgdg-semirremolque-wb15", 1)
        | ("ca-ab-hgdg-semirremolque-wb17", 0)
        | ("ca-ab-hgdg-semirremolque-wb17", 1)
        | ("ca-ab-hgdg-semirremolque-wb21", 0)
        | ("ca-ab-hgdg-bitren-wb23", 0)
        | ("ca-ab-hgdg-bitren-wb23", 2)
        | ("ca-ab-hgdg-doble-wb28", 0)
        | ("ca-ab-hgdg-doble-wb28", 1)
        | ("ca-ab-hgdg-doble-wb28", 3)
        | ("ca-ab-hgdg-triple-wb33", 0)
        | ("ca-ab-hgdg-triple-wb33", 1)
        | ("ca-ab-hgdg-triple-wb33", 3)
        | ("ca-ab-hgdg-triple-wb33", 5)
        | ("ca-ab-hgdg-doble-wb36", 0)
        | ("ca-ab-hgdg-doble-wb36", 1)
        | ("ca-ab-hgdg-doble-wb36", 3) => &[-0.6, 0.6],
        ("ca-ab-hgdg-semirremolque-wb21", 1) => &[-1.25, 0.0, 1.25],
        ("ca-ab-hgdg-bitren-wb23", 1) => &[-1.26, 0.0, 1.5],
        ("ca-ab-hgdg-tracto-maderero", 0) | ("ca-ab-hgdg-tracto-maderero", 1) => &[-0.62, 0.62],
        ("ca-ab-hgdg-tracto-maderero", 3) => &[-0.7, 0.7],
        // Vehículos de Ontario (MTO, 2026, Exhibits 2A a 2C, y guía de las
        // combinaciones largas, 2021, Appendix E), con el último eje donde lo pone
        // la batalla total que da la norma. El par del WB-17,5 va a 1,20 m, como el
        // del WB-15, 0,10 m más atrás; los del bus, a los 1,60 m que dibuja la planta
        // del manual de 1994, a la escala de su largo.
        ("ca-on-mto-bus", 0) => &[-0.8, 0.8],
        ("ca-on-mto-semirremolque-wb15", 0)
        | ("ca-on-mto-semirremolque-wb15", 1)
        | ("ca-on-mto-semirremolque-wb175", 0)
        | ("ca-on-mto-semirremolque-wb175", 1)
        | ("ca-on-mto-semirremolque-wb205", 0) => &[-0.6, 0.6],
        ("ca-on-mto-semirremolque-wb205", 1) => &[-1.8, 0.0, 1.8],
        ("ca-on-mto-doble-lcv", 0) => &[-0.6565, 0.6565],
        ("ca-on-mto-doble-lcv", 1) | ("ca-on-mto-doble-lcv", 3) => &[-1.365, 0.0, 1.365],
        ("ca-on-mto-doble-lcv", 2) => &[-0.6825, 0.6825],
        // Vehículos de Laos (RDM, 2018, Table 3.2.3 y planta de la p. 3-8): los
        // dos traseros del bus, a 1,1 m, como da la tabla, y los demás pares, a
        // los 1,2 m que acota su planta.
        ("la-rdm-bus-3-ejes", 0) => &[-0.55, 0.55],
        ("la-rdm-semirremolque-wb12", 1)
        | ("la-rdm-semirremolque-wb15", 0)
        | ("la-rdm-semirremolque-wb15", 1) => &[-0.6, 0.6],
        // Vehículos de Lituania (R 36-01, 2001): los dos ejes traseros de los
        // camiones, a 1,33 m, leídos en la lámina del recolector de tres ejes
        // (p. 71), y los tres del semirremolque, a 1,31 m, supuestos.
        ("lt-r3601-camion-3-ejes", 0)
        | ("lt-r3601-recolector-3-ejes", 0)
        | ("lt-r3601-camion-remolque", 0) => &[-0.665, 0.665],
        ("lt-r3601-semirremolque", 1) => &[-1.31, 0.0, 1.31],
        // El semirremolque de Etiopía (ERA, 2013), con los 1,2 m entre sus dos ejes
        // que acota la Figure 5-3.
        ("et-era-semirremolque", 1) => &[-0.6, 0.6],
        // El semirremolque de Sierra Leona (SLRA, 2019), con los 1,2 m entre sus dos
        // ejes que acotan los manuales etíopes de los que viene su tabla.
        ("sl-slra-semirremolque", 1) => &[-0.6, 0.6],
        // El semirremolque de Sudán del Sur (MRB, 2013), con los 1,2 m entre sus dos
        // ejes que acota el manual de Etiopía, de donde viene su tabla.
        ("ss-mrb-semirremolque", 1) => &[-0.6, 0.6],
        // Ejes traseros a 1,324 m (ficha HS700SS2848-0526: el largo menos la
        // batalla y la cota ROH desde el último eje).
        ("ficha-tracto-hino-ss-2848", 0) => &[-0.662, 0.662],
        // El eje de arrastre direccional (ENA) no achica el giro: el centro
        // de giro queda sobre el motriz, el eje cinemático, y el de arrastre
        // va 1,35 m detrás (fichas Econic 2630 y 2635 6×2/4 ENA).
        ("ficha-bomberos-rosenbauer-l32a-xs" | "ficha-camion-recolector-econic-faun", 0) => {
            &[0.0, 1.35]
        }
        ("ficha-camion-mixer-arocs-3236", 0) => &[-0.675, 0.675],
        ("ficha-bus-marcopolo-paradiso-1800dd", 0) => &[-0.650, 0.650],
        // Tándem AG460 a 54" y trídem Fontaine a 54,5" entre ejes.
        ("ficha-camabaja-tracto-fontaine-55t", 0) => &[-0.686, 0.686],
        ("ficha-camabaja-tracto-fontaine-55t", 1) => &[-1.384, 0.0, 1.384],
        // Eje medio a eje trasero 1,966 m (ficha AEXQ3096-03).
        ("ficha-dumper-cat-745", 0) => &[-0.983, 0.983],
        // Ejes del tándem a 1,498 m (ficha AEXQ4601-00, cota 3).
        ("ficha-motoniveladora-cat-140", 0) => &[-0.749, 0.749],
        _ => &[0.0],
    }
}

/// Si la unidad `index` del vehículo de la biblioteca `id` es un antetren
/// convertidor («converter dolly»): la unidad 2 del doble semirremolque
/// WB-20D de AASHTO, de un eje, y la de los tractos con semirremolque y
/// remolque DE-2545 y DE-2970 de la SCT, de dos; del DG-2018, la unidad 2
/// del T3S2S1S2 y el antetren del remolque del C2R1, su unidad 1, de un eje;
/// de Austroads, el dolly de dos ejes del tren de carretera tipo I, su
/// unidad 2; de la VGU sueca, los dollies de los trenes modulares y el bogie
/// delantero del remolque forestal, y de Väylävirasto, los de sus tres
/// remolques, todos de dos ejes; de la HBN ucraniana, los bogies delanteros,
/// con su lanza, de los remolques de sus dos camiones, también de dos; de las
/// WR-D polacas, los ejes delanteros
/// direccionales, con su lanza, del remolque del camión y de los dos del
/// tractor agrícola; de la N100 noruega, el bogie delantero, con su lanza, del
/// remolque del camión, de dos ejes; de las reglas islandesas, el eje
/// delantero, con su lanza, de los remolques de sus dos camiones; del doble
/// semirremolque WB18 de Taiwán,
/// el suyo, de uno; el del doble de Ontario, de dos;
/// los de los dos dobles largos y del triple de Alberta,
/// también de uno; los de los otros dobles de AASHTO y de los tres de
/// Columbia Británica, y los ejes delanteros direccionales del remolque del
/// camión de las Vejregler danesas, del de Kenia, de los de los países
/// agregados desde el 24 de diciembre de 2026 y del de los Países Bajos.
pub(crate) fn is_converter_dolly(id: &str, index: usize) -> bool {
    matches!(
        (id, index),
        (
            "aashto-wb-20d"
                | "mx-sct-de-2545"
                | "mx-sct-de-2970"
                | "dg2018-t3s2s1s2"
                | "tw-motc-doble-semirremolque-wb18"
                | "aashto-wb-28d"
                | "aashto-wb-33d"
                | "ca-bc-doble-rmd31"
                | "ca-bc-doble-rmd32"
                | "ca-bc-doble-tpd41",
            2
        ) | ("au-austroads-tren-tipo-1", 2)
            | ("dg2018-c2r1", 1)
            | (
                "se-vgu-camion-forestal" | "se-vgu-tren-modular-25" | "se-vgu-tren-modular-34",
                1
            )
            | ("fi-vayla-tren-modular" | "fi-vayla-camion-remolque", 1)
            | ("fi-vayla-semirremolque-remolque", 2)
            | ("pl-wrd31-camion-remolque", 1)
            | ("pl-wrd31-tractor-agricola", 1 | 3)
            | ("lv-lvc-camion-remolque", 1)
            | ("il-hanchayot-camion-remolque", 1)
            | ("za-redbook-camion-remolque", 1)
            | ("sk-ssc-camion-remolque", 1)
            | ("is-vhr-camion-remolque-22", 1)
            | ("is-vhr-camion-remolque-25", 1)
            | ("hr-hc-camion-remolque", 1)
            | ("am-hhshn-camion-remolque", 1)
            | ("ua-hbn-camion-remolque-22", 1)
            | ("ua-hbn-camion-remolque-25", 1)
            | ("ca-ab-hgdg-doble-wb28", 2)
            | ("ca-ab-hgdg-triple-wb33", 2 | 4)
            | ("ca-ab-hgdg-doble-wb36", 2)
            | ("ca-on-mto-doble-lcv", 2)
            | ("tz-rgdm-camion-remolque", 1)
            | ("lt-r3601-camion-remolque", 1)
            | ("no-n100-camion-remolque", 1)
            | (
                "dk-vr-camion-remolque" | "ke-rdm-camion-remolque" | "nl-crow-camion-remolque",
                1
            )
    )
}

/// Largo de `vehicle` recto, de punta a punta: del frente de la primera
/// unidad al punto más atrasado de `layout`. Es la cota total de la ficha.
pub fn straight_length(vehicle: &Vehicle) -> f64 {
    total_length(&layout(vehicle))
}

fn total_length(placed: &[Placed]) -> f64 {
    placed
        .iter()
        .map(|p| p.front + p.unit.length)
        .fold(0.0, f64::max)
}

/// Geometría en metros desde el frente del vehículo y su línea de suelo.
/// En una polilínea, el tercer valor de cada vértice es el bulge CAD hacia el siguiente.
#[derive(Clone, Debug, PartialEq)]
pub enum Stroke {
    Path {
        vertices: Vec<(f64, f64, f64)>,
        closed: bool,
    },
    Circle {
        center: (f64, f64),
        radius: f64,
    },
}

/// Vista lateral para la ficha CAD, la previsualización y la exportación vectorial.
#[derive(Clone, Debug, PartialEq)]
pub struct SideView {
    pub strokes: Vec<Stroke>,
    /// El contorno del vehículo, que la previsualización repasa más grueso
    /// sobre los trazos: repite tramos de ellos, y la ficha no lo dibuja.
    pub outline: Vec<Stroke>,
    pub length: f64,
    pub height: f64,
    /// Indica si se usó un dibujo asignado a este perfil de la biblioteca: su
    /// modelo 3D con ficha de forma o un dibujo propio.
    pub model_specific: bool,
}

/// Vistas ya generadas desde el modelo 3D, con el vehículo de cada una (sus
/// medidas pueden cambiar con el mismo id; ver `view_key`).
type KeptViews = Mutex<Vec<(Vehicle, Option<SideView>)>>;

/// Las vistas que entregan `side_view` y `prepare_side_views`. Armar el
/// modelo cuesta hasta unas décimas de segundo, y la biblioteca muestra la
/// vista al elegir el vehículo.
static PROJECTED: KeptViews = Mutex::new(Vec::new());
/// Vistas generadas que se guardan: caben las de todos los vehículos de la
/// biblioteca y las de los que se ofrecen también sin remolque. Al pasar de
/// este número se olvida la más antigua.
const KEPT_VIEWS: usize = 640;

/// Genera una vista lateral de frente a cola con las cotas longitudinales del
/// vehículo: la de su modelo 3D (la misma malla que se ve en 3D; una copia
/// sin alturas de la biblioteca toma las de su vehículo) o, sin modelo o en
/// el Unimog, que conserva su dibujo, la dibujada.
pub fn side_view(vehicle: &Vehicle) -> SideView {
    side_view_from(&PROJECTED, vehicle)
}

/// `side_view` con las vistas guardadas en `kept`.
fn side_view_from(kept: &KeptViews, vehicle: &Vehicle) -> SideView {
    if !unimog::keeps_drawing(vehicle) {
        if let Some(view) = projected_view(kept, vehicle) {
            return view;
        }
    }
    drawn_view(vehicle)
}

/// Genera y guarda las vistas de `vehicles`, repartidas entre hasta cuatro
/// núcleos, para que después se entreguen al instante: el complemento lo hace
/// en segundo plano al abrirse la biblioteca, y su cuadro no espera. Con
/// `stop` en `true` deja las que falten: se generarán al pedirlas.
pub fn prepare_side_views(vehicles: &[Vehicle], stop: &AtomicBool) {
    prepare_into(&PROJECTED, vehicles, stop);
}

/// `prepare_side_views` en `kept`.
fn prepare_into(kept: &KeptViews, vehicles: &[Vehicle], stop: &AtomicBool) {
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 4));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(vehicle) = vehicles.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if !unimog::keeps_drawing(vehicle) {
                        projected_view(kept, vehicle);
                    }
                }
            });
        }
    });
}

/// El vehículo del que depende su vista: sin lo que no la cambia (su nombre,
/// sus fuentes, sus ángulos límite y cómo va puesta su dirección trasera),
/// para que la misma vista sirva al de la biblioteca, al de la lista
/// traducida y al elegido con su dirección trasera.
fn view_key(vehicle: &Vehicle) -> Vehicle {
    let mut key = vehicle.clone();
    key.name.clear();
    key.sources.clear();
    key.max_steer = 0.0;
    key.max_articulation = None;
    for unit in &mut key.units {
        match &mut unit.rear_steering {
            Some(RearSteering::CounterPhase { enabled, .. }) => *enabled = false,
            Some(RearSteering::Manual { angle, .. }) => *angle = 0.0,
            _ => {}
        }
    }
    key
}

/// La vista de `vehicle` desde su modelo 3D, generada una vez por vehículo
/// y guardada en `kept`; `None` sin modelo: con alguna unidad sin altura,
/// salvo la copia de un vehículo de la biblioteca, que toma prestadas sus
/// alturas (`borrowed_heights`).
fn projected_view(kept: &KeptViews, vehicle: &Vehicle) -> Option<SideView> {
    let key = view_key(vehicle);
    if let Ok(views) = kept.lock() {
        if let Some((_, view)) = views.iter().find(|(v, _)| *v == key) {
            return view.clone();
        }
    }
    let view = match borrowed_heights(vehicle) {
        Some(borrowed) => projected_view(kept, &borrowed),
        None => {
            let placed = layout(vehicle);
            projected::draw(vehicle, &placed).map(|drawing| SideView {
                strokes: drawing.strokes,
                outline: drawing.outline,
                length: total_length(&placed),
                height: drawing.height,
                model_specific: crate::model_3d::spec::for_vehicle(vehicle.catalogue_id())
                    .is_some(),
            })
        }
    };
    if let Ok(mut views) = kept.lock() {
        // La preparación en segundo plano pudo guardarla mientras tanto.
        if !views.iter().any(|(v, _)| *v == key) {
            if views.len() >= KEPT_VIEWS {
                views.remove(0);
            }
            views.push((key, view.clone()));
        }
    }
    view
}

/// La copia sin alturas de un vehículo de la biblioteca, como la guarda una
/// trayectoria de los formatos 1 a 9, con las alturas que le faltan tomadas
/// de ese vehículo, solo para su vista: si tiene sus mismas unidades y su
/// modelo 3D, con las medidas de la copia, queda en su largo, su ancho y su
/// alto. `None` con todas sus alturas, si no es de la biblioteca o si su
/// modelo no cabe.
fn borrowed_heights(vehicle: &Vehicle) -> Option<Vehicle> {
    if vehicle.units.iter().all(|u| u.height.is_some()) {
        return None;
    }
    let library = library_vehicle(vehicle)?;
    if library.units.len() != vehicle.units.len() {
        return None;
    }
    let mut borrowed = vehicle.clone();
    for (unit, from) in borrowed.units.iter_mut().zip(&library.units) {
        if unit.height.is_none() {
            unit.height.clone_from(&from.height);
        }
    }
    if borrowed.units.iter().any(|u| u.height.is_none()) {
        return None;
    }
    // Con las medidas del de la biblioteca, el modelo es el suyo, que ya
    // queda en ellas (`every_vertex_stays_in_its_unit_envelope`).
    let fits = view_key(&borrowed) == view_key(&library)
        || crate::model_3d::report(&borrowed).is_some_and(|r| r.outside == 0);
    fits.then_some(borrowed)
}

/// El vehículo de la biblioteca del que `vehicle` es copia, por su id: el
/// mismo o, si es uno sin sus remolques, el de la biblioteca sin ellos.
fn library_vehicle(vehicle: &Vehicle) -> Option<Vehicle> {
    static LIBRARY: OnceLock<Vec<Vehicle>> = OnceLock::new();
    let full = LIBRARY
        .get_or_init(crate::library::builtin)
        .iter()
        .find(|v| v.id == vehicle.catalogue_id())?;
    if full.id == vehicle.id {
        Some(full.clone())
    } else {
        full.without_trailers()
    }
}

/// La vista dibujada: la del Unimog, que conserva su dibujo, o la de su tipo.
fn drawn_view(vehicle: &Vehicle) -> SideView {
    let placed = layout(vehicle);
    let kind = vehicle.silhouette_kind();
    let mut pen = Pen::default();
    let model_specific = unimog::keeps_drawing(vehicle);
    if model_specific {
        unimog::draw(&mut pen, &placed[0]);
    } else {
        let base_id = vehicle.catalogue_id();
        for (i, p) in placed.iter().enumerate() {
            draw_unit(&mut pen, base_id, kind, &placed, i);
            if i > 0 && placed[i - 1].unit.is_load() {
                reach(&mut pen, &placed[i - 2], &placed[i - 1], p);
            } else if i > 0 && !p.unit.is_load() && !is_converter_dolly(base_id, i) {
                draw_coupling(&mut pen, kind, &placed[i - 1], p);
            }
            for x in p.drawing_axles() {
                let radius = fitted(wheel_radius(kind), x, p.ends());
                pen.wheel(x, radius, kind != Silhouette::Auto);
            }
        }
    }
    // El contorno: la carrocería de la primera unidad.
    let outline = pen.strokes.iter().take(1).cloned().collect();
    SideView {
        strokes: pen.strokes,
        outline,
        length: total_length(&placed),
        height: pen.height,
        model_specific,
    }
}

#[derive(Default)]
struct Pen {
    height: f64,
    strokes: Vec<Stroke>,
}

impl Pen {
    fn path(&mut self, vertices: &[(f64, f64, f64)], closed: bool) {
        for &(_, y, _) in vertices {
            self.height = self.height.max(y);
        }
        self.strokes.push(Stroke::Path {
            vertices: vertices.to_vec(),
            closed,
        });
    }

    fn circle(&mut self, x: f64, y: f64, radius: f64) {
        self.height = self.height.max(y + radius);
        self.strokes.push(Stroke::Circle {
            center: (x, y),
            radius,
        });
    }

    fn poly(&mut self, points: &[(f64, f64)], closed: bool) {
        let vertices: Vec<_> = points.iter().map(|&(x, y)| (x, y, 0.0)).collect();
        self.path(&vertices, closed);
    }

    fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.poly(&[(x0, y0), (x1, y1)], false);
    }

    /// Contorno por `corners`, con sus esquinas redondeadas.
    fn shape(&mut self, corners: &[Corner], closed: bool) {
        self.path(&fillet(corners, closed), closed);
    }

    /// Rectángulo de esquinas redondeadas con radio `r`; nada si es más
    /// angosto o más bajo que lo que se ve impreso.
    fn rounded_rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) {
        if x1 - x0 < 0.05 || y1 - y0 < 0.05 {
            return;
        }
        self.shape(
            &[k(x0, y0, r), k(x1, y0, r), k(x1, y1, r), k(x0, y1, r)],
            true,
        );
    }

    /// Rueda de `radius` bajo el eje en `x`, apoyada en el suelo: el
    /// neumático, la llanta y, en un vehículo pesado, el cubo.
    fn wheel(&mut self, x: f64, radius: f64, heavy: bool) {
        self.circle(x, radius, radius);
        self.circle(x, radius, 0.62 * radius);
        if heavy {
            self.circle(x, radius, 0.22 * radius);
        }
    }

    /// Guardabarros: medio arco sobre la rueda pesada en `x`, 7 cm por fuera
    /// de su neumático y sin pasar de los extremos `ends` de su unidad; nada
    /// si ahí no queda lugar por fuera del neumático.
    fn fender(&mut self, x: f64, ends: (f64, f64)) {
        let tyre = fitted(HEAVY_WHEEL_RADIUS, x, ends);
        let r = fitted(tyre + 0.07, x, ends);
        if r > tyre {
            self.path(&[(x - r, tyre, -1.0), (x + r, tyre, 0.0)], false);
        }
    }
}

impl Placed<'_> {
    /// Los extremos de la unidad, desde el frente del vehículo.
    fn ends(&self) -> (f64, f64) {
        (self.front, self.front + self.unit.length)
    }

    /// Centros de rueda dibujados. Los grupos se abren alrededor de su eje
    /// equivalente sin cambiar el largo del vehículo ni su simulación. Una
    /// carga sobre soportes no lleva ruedas.
    pub fn drawing_axles(&self) -> Vec<f64> {
        if self.unit.is_load() {
            return Vec::new();
        }
        // Cada rueda del grupo, a 0,5 m o más de los extremos de la unidad,
        // con 1 nm de holgura: el último eje del primer semirremolque del BTL
        // del DNIT queda justo a 0,5 m de su cola, y la suma lo pasaría.
        let inside = |x: f64| (0.5 - 1e-9..=self.unit.length - 0.5 + 1e-9).contains(&x);
        let rear = self.unit.rear_axle.position;
        let group = if self.rear_group.iter().all(|d| inside(rear + d)) {
            self.rear_group
        } else {
            &[0.0]
        };
        let f_group = if let Some(a) = &self.unit.steer_axle {
            if self.front_group.iter().all(|d| inside(a.position + d)) {
                self.front_group
            } else {
                &[0.0]
            }
        } else {
            &[0.0]
        };
        let mut xs: Vec<_> = self
            .unit
            .steer_axle
            .iter()
            .flat_map(|a| f_group.iter().map(move |d| self.front + a.position + d))
            .chain(group.iter().map(|d| self.front + rear + d))
            .collect();
        xs.sort_by(f64::total_cmp);
        xs
    }
}

/// Contorno y rasgos de la unidad `index` de `placed`, según el tipo.
fn draw_unit(pen: &mut Pen, id: &str, kind: Silhouette, placed: &[Placed], index: usize) {
    let p = &placed[index];
    let last = index + 1 == placed.len();
    if is_converter_dolly(id, index) {
        return converter_dolly(pen, p, &placed[index - 1]);
    }
    // Una carga sobre dos soportes, y el bastidor del remolque que la lleva,
    // con el suyo.
    let (x0, x1) = p.ends();
    if p.unit.is_load() {
        return pen.rounded_rect(x0, LOAD_FLOOR, x1, TRAILER_HEIGHT, 0.06);
    }
    if index > 0 && placed[index - 1].unit.is_load() {
        let (rail, bunk) = (CARGO_FLOOR - 0.1, x0 + p.unit.front_overhang);
        pen.rounded_rect(x0, 1.0, x1, rail, 0.0);
        return pen.rounded_rect(bunk - 0.1, rail, bunk + 0.1, LOAD_FLOOR, 0.0);
    }
    match kind {
        Silhouette::Auto if index == 0 => auto(pen, p),
        Silhouette::Auto => small_trailer(pen, p),
        Silhouette::Bus | Silhouette::BusArticulado => bus(pen, p, index == 0, last),
        Silhouette::Camion if index == 0 => truck(pen, p),
        Silhouette::Camion => full_trailer(pen, p),
        Silhouette::Semirremolque if index == 0 => tractor(pen, p, placed.get(1)),
        Silhouette::Semirremolque => semitrailer(pen, p, &placed[index - 1]),
    }
}

/// x de la recta que pasa por `a` y `b` a la altura `y`.
fn x_at(a: (f64, f64), b: (f64, f64), y: f64) -> f64 {
    a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1)
}

/// Auto: sedán con capó, parabrisas inclinado, techo, luneta y maleta; dos
/// ventanas con el pilar entre ellas, las juntas de las puertas, manillas,
/// espejo, focos, parachoques y la línea del zócalo.
fn auto(pen: &mut Pen, p: &Placed) {
    let (x0, len) = (p.front, p.unit.length);
    let x1 = x0 + len;
    let at = |u: f64| x0 + u * len;
    let (h, sill, radius) = (AUTO_HEIGHT, AUTO_SILL, AUTO_WHEEL_RADIUS);
    let wheels = p.drawing_axles();
    let half = arch_half(sill, radius);
    // Parabrisas, de la base del capó al techo; luneta, del techo a la maleta.
    let cowl = (at(0.33), 0.97);
    let brow = (at(0.48), h);
    let crown = (at(0.71), h - 0.03);
    let deck = (at(0.86), 0.99);
    let mut c = vec![k(x0, 0.7, 0.1), k(x0, 0.4, 0.1), k(x0 + 0.12, sill, 0.08)];
    sill_with_arches(&mut c, (x0 + 0.12, x1 - 0.1), sill, &wheels, radius);
    c.extend([
        k(x1 - 0.1, sill, 0.08),
        k(x1, 0.42, 0.08),
        k(x1, 0.84, 0.08),
        k(x1 - 0.06, 0.95, 0.08),
        k(deck.0, deck.1, 0.2),
        k(crown.0, crown.1, 0.5),
        k(brow.0, brow.1, 0.5),
        k(cowl.0, cowl.1, 0.15),
        k(at(0.035), 0.83, 0.3),
    ]);
    pen.shape(&c, true);

    // Focos y parachoques.
    pen.shape(
        &[
            k(x0 + 0.04, 0.63, 0.02),
            k(x0 + 0.4, 0.68, 0.02),
            k(x0 + 0.38, 0.76, 0.02),
            k(x0 + 0.12, 0.75, 0.03),
        ],
        true,
    );
    pen.rounded_rect(x1 - 0.25, 0.72, x1 - 0.03, 0.85, 0.03);
    if let (Some(&first), Some(&last)) = (wheels.first(), wheels.last()) {
        if first - half - 0.04 > x0 + 0.2 {
            pen.line(x0, 0.52, first - half - 0.04, 0.52);
        }
        if x1 - (last + half + 0.04) > 0.2 {
            pen.line(last + half + 0.04, 0.54, x1, 0.54);
        }
        if last - first - 2.0 * half > 0.6 {
            pen.line(
                first + half + 0.06,
                sill + 0.08,
                last - half - 0.06,
                sill + 0.08,
            );
        }
    }

    // Los vidrios: de la cintura a cerca del techo, con sus bordes paralelos
    // al parabrisas (`front`) y a la luneta (`back`).
    let (low, top) = (1.02, h - 0.1);
    let front = |y: f64| x_at(cowl, brow, y) + 0.1;
    let back = |y: f64| x_at(deck, crown, y) - 0.1;

    // Espejo, en la puerta, al pie del parabrisas.
    let m = front(low) - 0.16;
    pen.shape(
        &[
            k(m, low - 0.02, 0.02),
            k(m + 0.2, low - 0.02, 0.02),
            k(m + 0.17, low + 0.12, 0.03),
            k(m + 0.03, low + 0.1, 0.03),
        ],
        true,
    );

    // Puertas: la delantera tras el parabrisas; la trasera baja por delante
    // del arco de atrás y sube en diagonal hasta la cintura. Detrás de ella,
    // el vidrio de cuarto bajo la luneta.
    let (door, belt) = (sill + 0.08, low - 0.04);
    let a = front(low) - 0.08;
    let rear_arch = match wheels.as_slice() {
        [_, .., last] => last - half,
        _ => at(0.7),
    };
    let c_edge = (rear_arch - 0.08).min(back(low) - 0.6);
    let c_top = (c_edge + 0.25).min(back(low) - 0.35);
    let pillar = a + 0.52 * (c_top - a);
    // Vidrio entre `fl` (abajo) y `fh` (arriba) adelante y `bl` y `bh` atrás,
    // de la cintura a `high`.
    let mut glass = |fl: f64, fh: f64, bl: f64, bh: f64, high: f64| {
        pen.shape(
            &[
                k(fl, low, 0.04),
                k(bl, low, 0.04),
                k(bh, high, 0.1),
                k(fh, high, 0.1),
            ],
            true,
        );
    };
    if pillar - front(top) < 0.3 || c_top - pillar < 0.4 {
        // Sin lugar para dos puertas: un solo vidrio.
        glass(front(low), front(top), back(low), back(top), top);
        return;
    }
    glass(front(low), front(top), pillar - 0.05, pillar - 0.05, top);
    glass(
        pillar + 0.05,
        pillar + 0.05,
        c_top - 0.04,
        c_top - 0.04,
        top,
    );
    let quarter = c_top + 0.08;
    if back(low) - quarter > 0.3 {
        // Hasta donde la luneta deja 6 cm de vidrio arriba.
        let high =
            (deck.1 + (quarter + 0.16 - deck.0) * (crown.1 - deck.1) / (crown.0 - deck.0)).min(top);
        glass(quarter, quarter, back(low), back(high), high);
    }
    pen.line(a, door, a, belt);
    pen.line(pillar, door, pillar, belt);
    pen.shape(
        &[
            k(c_edge, door, 0.0),
            k(c_edge, 0.72, 0.15),
            k(c_top, belt, 0.0),
        ],
        false,
    );
    // Manillas.
    pen.line(pillar - 0.32, belt - 0.1, pillar - 0.12, belt - 0.1);
    pen.line(c_edge - 0.3, belt - 0.1, c_edge - 0.1, belt - 0.1);
}

/// Remolque de un auto: una caja baja con sus arcos.
fn small_trailer(pen: &mut Pen, p: &Placed) {
    let (x0, x1) = (p.front, p.front + p.unit.length);
    let sill = 0.45;
    let mut c = vec![k(x0, sill, 0.06)];
    sill_with_arches(
        &mut c,
        (x0, x1),
        sill,
        &p.drawing_axles(),
        AUTO_WHEEL_RADIUS,
    );
    c.extend([k(x1, sill, 0.06), k(x1, 1.2, 0.08), k(x0, 1.2, 0.08)]);
    pen.shape(&c, true);
}

/// Bus urbano de piso bajo: carrocería con un arco sobre cada rueda, banda de
/// ventanas con sus pilares y puertas de dos hojas. La primera unidad lleva
/// el frente, con el parabrisas inclinado, el espejo, el foco, el parachoques
/// y el equipo del techo; la última, la cola, con su foco, su parachoques y
/// la tapa del motor. Donde se unen dos unidades, los extremos son rectos.
fn bus(pen: &mut Pen, p: &Placed, nose: bool, tail: bool) {
    /// Lo que se inclina el parabrisas hacia atrás y la altura de su base.
    const RAKE: f64 = 0.16;
    const SCREEN: f64 = 1.15;
    let (x0, len) = (p.front, p.unit.length);
    let x1 = x0 + len;
    let (h, sill, radius) = (BUS_HEIGHT, BUS_SILL, HEAVY_WHEEL_RADIUS);
    let wheels = p.drawing_axles();
    let half = arch_half(sill, radius);
    let end = |is: bool| if is { 0.15 } else { 0.05 };
    // El primer vértice, en el frente: así la polilínea parte en él.
    let mut c = vec![k(x0, 0.9, 0.0), k(x0, sill, end(nose))];
    sill_with_arches(&mut c, (x0, x1), sill, &wheels, radius);
    c.push(k(x1, sill, end(tail)));
    c.push(k(x1, h, 2.0 * end(tail)));
    if nose {
        c.push(k(x0 + RAKE, h, 0.4));
        c.push(k(x0, SCREEN, 0.3));
    } else {
        c.push(k(x0, h, 0.05));
    }
    pen.shape(&c, true);

    let doors = bus_doors((x0, x1), &wheels, half, nose);
    for &(a, b) in &doors {
        bus_door(pen, a, b, sill, h);
    }

    // Banda de ventanas, cortada por las puertas.
    let (low, top) = (1.2, h - 0.35);
    let start = x0 + if nose { 0.55 } else { 0.3 };
    let stop = x1 - if tail { 0.45 } else { 0.3 };
    let mut from = start;
    for &(a, b) in &doors {
        window_band(pen, from, a - 0.15, low, top);
        from = from.max(b + 0.15);
    }
    window_band(pen, from, stop, low, top);

    if nose {
        // Vidrio del frente, paralelo al parabrisas, y espejo.
        let screen = |y: f64| x0 + RAKE * (y - SCREEN) / (h - SCREEN) + 0.06;
        let glass = start - 0.12;
        pen.shape(
            &[
                k(screen(low), low, 0.05),
                k(glass, low, 0.05),
                k(glass, top + 0.1, 0.06),
                k(screen(top + 0.1), top + 0.1, 0.1),
            ],
            true,
        );
        pen.rounded_rect(x0 + 0.04, h - 1.1, x0 + 0.15, h - 0.6, 0.03);
        pen.line(x0 + 0.1, h - 0.6, x0 + 0.2, h - 0.2);
        // Foco y parachoques de la esquina.
        pen.rounded_rect(x0 + 0.03, 0.6, x0 + 0.3, 0.74, 0.03);
        corner_bumper(pen, x0, 0.4, sill);
        // Equipo del techo.
        let (a, b) = (x0 + 0.3 * len, x0 + 0.6 * len);
        pen.shape(
            &[
                k(a, h, 0.0),
                k(a + 0.2, h + 0.2, 0.1),
                k(b - 0.2, h + 0.2, 0.1),
                k(b, h, 0.0),
            ],
            false,
        );
    }
    if tail {
        pen.rounded_rect(x1 - 0.12, 0.6, x1 - 0.03, 1.05, 0.03);
        corner_bumper(pen, x1, -0.4, sill);
        // Tapa del motor, con su rejilla, tras el último eje.
        let behind = wheels.last().map_or(x0, |w| w + half + 0.25);
        let (a, b) = (behind.max(x1 - 2.4), x1 - 0.55);
        if b - a > 0.8 {
            pen.rounded_rect(a, 0.5, b, 1.05, 0.05);
            for y in [0.68, 0.78, 0.88] {
                pen.line(b - 0.75, y, b - 0.15, y);
            }
        }
    }
}

/// Parachoques de la esquina de un bus: del extremo en `x`, a lo largo de
/// `depth` (+ hacia atrás, − hacia adelante), y abajo hasta el bajo `sill`.
fn corner_bumper(pen: &mut Pen, x: f64, depth: f64, sill: f64) {
    pen.shape(
        &[
            k(x, 0.52, 0.0),
            k(x + depth, 0.52, 0.05),
            k(x + depth, sill, 0.0),
        ],
        false,
    );
}

/// Puertas de una carrocería de bus que va de `x0` a `x1`, (desde, hasta):
/// con frente, la delantera en el voladizo, si cabe antes del primer arco; y
/// una al medio del tramo más largo entre dos arcos (en una unidad de un solo
/// eje, el que hay delante de él), si cabe.
fn bus_doors((x0, x1): (f64, f64), wheels: &[f64], half: f64, nose: bool) -> Vec<(f64, f64)> {
    let mut free = Vec::new();
    let mut from = x0 + if nose { 0.5 } else { 0.4 };
    for &w in wheels {
        free.push((from, w - half - 0.1));
        from = w + half + 0.1;
    }
    free.push((from, x1 - 0.6));
    let mut doors = Vec::new();
    if nose && free[0].1 - free[0].0 >= BUS_DOOR {
        doors.push((free[0].0, free[0].0 + BUS_DOOR));
    }
    let between = if free.len() > 2 {
        &free[1..free.len() - 1]
    } else if nose {
        &free[..0]
    } else {
        &free[..1]
    };
    let widest = between
        .iter()
        .copied()
        .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)));
    if let Some((a, b)) = widest {
        if b - a >= BUS_DOOR + 0.4 {
            let mid = (a + b) / 2.0;
            doors.push((mid - BUS_DOOR / 2.0, mid + BUS_DOOR / 2.0));
        }
    }
    doors
}

/// Puerta de bus de dos hojas, de `a` a `b`: el marco, abierto abajo en el
/// bajo de la carrocería, la junta entre las hojas y el vidrio de cada una.
fn bus_door(pen: &mut Pen, a: f64, b: f64, sill: f64, height: f64) {
    let top = height - 0.4;
    pen.shape(
        &[
            k(a, sill, 0.0),
            k(a, top, 0.06),
            k(b, top, 0.06),
            k(b, sill, 0.0),
        ],
        false,
    );
    let mid = (a + b) / 2.0;
    pen.line(mid, sill, mid, top);
    for (l, r) in [(a, mid), (mid, b)] {
        pen.rounded_rect(l + 0.1, 0.85, r - 0.1, top - 0.15, 0.06);
    }
}

/// Banda de ventanas de `a` a `b`, entre `low` y `top`: paños de cerca de
/// 1,5 m con un pilar entre ellos.
fn window_band(pen: &mut Pen, a: f64, b: f64, low: f64, top: f64) {
    const PANE: f64 = 1.5;
    const PILLAR: f64 = 0.12;
    if b - a < 0.4 {
        return;
    }
    let n = ((b - a + PILLAR) / (PANE + PILLAR)).round().max(1.0);
    let width = (b - a - (n - 1.0) * PILLAR) / n;
    for i in 0..n as usize {
        let x = a + i as f64 * (width + PILLAR);
        pen.rounded_rect(x, low, x + width, top, 0.1);
    }
}

/// Cabina de camión o tracto de `day` de largo, más una litera de `sleeper`
/// detrás: parabrisas inclinado, puerta con su ventana y manilla, parrilla,
/// foco, parachoques y espejo. Devuelve la x de su espalda.
fn draw_cab(pen: &mut Pen, x0: f64, day: f64, sleeper: f64, wheels: &[f64]) -> f64 {
    /// Lo que se inclina el parabrisas hacia atrás y la altura de su base.
    const RAKE: f64 = 0.25;
    const SCREEN: f64 = 1.75;
    const SILL: f64 = 0.45;
    let h = CAB_HEIGHT;
    let radius = HEAVY_WHEEL_RADIUS;
    let x1 = x0 + day + sleeper;
    let mut c = vec![k(x0, 1.0, 0.0), k(x0, SILL, 0.06)];
    sill_with_arches(&mut c, (x0, x1), SILL, wheels, radius);
    c.extend([
        k(x1, SILL, 0.04),
        k(x1, h, 0.15),
        k(x0 + RAKE, h, 0.3),
        k(x0, SCREEN, 0.2),
    ]);
    pen.shape(&c, true);
    if day < 1.2 {
        return x1;
    }
    let screen = |y: f64| x0 + RAKE * (y - SCREEN) / (h - SCREEN);

    // Puerta sobre el arco, con la ventana arriba, y su manilla.
    let low = 2.0 * radius + ARCH_GAP + 0.06;
    let back = x0 + 0.72 * day;
    pen.shape(
        &[
            k(x0 + 0.1, low, 0.05),
            k(back, low, 0.05),
            k(back, h - 0.12, 0.08),
            k(screen(h - 0.12) + 0.1, h - 0.12, 0.1),
            k(x0 + 0.1, SCREEN, 0.1),
        ],
        true,
    );
    pen.shape(
        &[
            k(screen(1.9) + 0.17, 1.9, 0.04),
            k(back - 0.1, 1.9, 0.04),
            k(back - 0.1, h - 0.22, 0.06),
            k(screen(h - 0.22) + 0.17, h - 0.22, 0.08),
        ],
        true,
    );
    pen.line(back - 0.32, 1.7, back - 0.12, 1.7);
    if sleeper > 0.6 {
        pen.line(x0 + day, low, x0 + day, h - 0.12);
        pen.rounded_rect(x0 + day + 0.2, 2.15, x1 - 0.2, 2.45, 0.05);
    }

    // Parrilla, foco, parachoques y espejo.
    for y in [1.1, 1.25, 1.4] {
        pen.line(x0 + 0.02, y, x0 + 0.09, y);
    }
    pen.rounded_rect(x0 + 0.03, 0.78, x0 + 0.3, 0.93, 0.03);
    let bumper = wheels
        .first()
        .map_or(x1, |w| w - arch_half(SILL, radius) - 0.04);
    if bumper - x0 > 0.2 {
        pen.line(x0, 0.72, bumper.min(x1), 0.72);
    }
    pen.rounded_rect(x0 + 0.03, 1.8, x0 + 0.13, 2.3, 0.03);
    pen.line(x0 + 0.08, 2.3, x0 + 0.22, 2.45);
    x1
}

/// Caja de carga de `a` a `b`: el contorno, los marcos de adelante y de
/// atrás y los largueros de arriba y de abajo.
fn cargo_box(pen: &mut Pen, a: f64, b: f64) {
    let (floor, top) = (CARGO_FLOOR, BOX_HEIGHT);
    pen.rounded_rect(a, floor, b, top, 0.06);
    if b - a < 1.0 {
        return;
    }
    for x in [a + 0.12, b - 0.12] {
        pen.line(x, floor, x, top);
    }
    pen.line(a + 0.12, floor + 0.25, b - 0.12, floor + 0.25);
    pen.line(a + 0.12, top - 0.2, b - 0.12, top - 0.2);
}

/// Chasis bajo una caja, de `a` a la cola de la unidad `p`, con su
/// guardabarros sobre cada rueda de `wheels`; y, si la cola sobra más de un
/// metro tras la última rueda, la barra antiempotramiento. Con los focos de
/// la cola.
fn chassis(pen: &mut Pen, p: &Placed, a: f64, wheels: &[f64]) {
    let b = p.ends().1;
    pen.rounded_rect(a, RAIL_BOTTOM, b, CARGO_FLOOR, 0.0);
    for &w in wheels {
        pen.fender(w, p.ends());
    }
    if wheels.last().is_some_and(|&w| b - w > 1.0) {
        underride(pen, b, RAIL_BOTTOM);
    }
    pen.rounded_rect(
        b - 0.25,
        CARGO_FLOOR + 0.05,
        b - 0.03,
        CARGO_FLOOR + 0.17,
        0.02,
    );
}

/// Barra antiempotramiento bajo la cola en `x1`: la barra, vista de punta,
/// justo bajo la cara de atrás, colgada del fin del chasis (en `from`) por
/// una ménsula y una diagonal.
fn underride(pen: &mut Pen, x1: f64, from: f64) {
    let (bottom, top) = (0.45, 0.65);
    pen.rounded_rect(x1 - 0.14, bottom, x1 - 0.02, top, 0.02);
    pen.line(x1 - 0.08, from, x1 - 0.08, top);
    pen.line(x1 - 0.45, from, x1 - 0.14, top - 0.05);
}

/// Estanque de combustible de 1,1 m tras `from`, de `height` de alto y
/// colgado 0,1 m bajo el chasis (en `hang`) por dos zunchos que lo rodean;
/// nada si no queda a 0,75 m de la rueda que sigue (en `before`).
fn fuel_tank(pen: &mut Pen, from: f64, hang: f64, height: f64, before: Option<f64>) {
    let (a, b) = (from + 0.15, from + 1.25);
    if !before.is_some_and(|w| b < w - 0.75) {
        return;
    }
    let top = hang - 0.1;
    pen.rounded_rect(a, top - height, b, top, 0.1);
    for x in [a + 0.25, b - 0.25] {
        pen.line(x, hang, x, top - height);
    }
}

/// Camión: cabina sobre el eje delantero y, tras un espacio, la caja de
/// carga sobre el chasis, con el estanque de combustible entre los ejes.
fn truck(pen: &mut Pen, p: &Placed) {
    let (x0, len) = (p.front, p.unit.length);
    let x1 = x0 + len;
    let wheels = p.drawing_axles();
    let cab = draw_cab(pen, x0, CAB_LENGTH.min(0.4 * len), 0.0, &wheels);
    let rear: Vec<f64> = wheels.iter().copied().filter(|&w| w > cab).collect();
    if x1 - cab > 1.0 {
        cargo_box(pen, cab + 0.2, x1);
        chassis(pen, p, cab, &rear);
    }
    fuel_tank(pen, cab, RAIL_BOTTOM, 0.5, rear.first().copied());
}

/// Remolque de un camión: la caja sobre su chasis.
fn full_trailer(pen: &mut Pen, p: &Placed) {
    let (x0, x1) = (p.front, p.front + p.unit.length);
    cargo_box(pen, x0, x1);
    chassis(pen, p, x0 + 0.3, &p.drawing_axles());
}

/// Tracto: cabina, con litera si cabe antes del semirremolque; chasis bajo
/// cortado por los guardabarros de las ruedas motrices, estanque y la quinta
/// rueda en el enganche. Nada entra en la caja del semirremolque.
fn tractor(pen: &mut Pen, p: &Placed, next: Option<&Placed>) {
    let (x0, len) = (p.front, p.unit.length);
    let x1 = x0 + len;
    let wheels = p.drawing_axles();
    let room = next.map_or(len, |n| n.front - x0 - 0.3).min(len);
    let day = CAB_LENGTH.min(p.unit.front_overhang + 1.0).min(room);
    let sleeper = if room - day >= 1.6 { 0.9 } else { 0.0 };
    let cab = if day > 0.3 {
        draw_cab(pen, x0, day, sleeper, &wheels)
    } else {
        x0
    };
    // Deflector del techo, que sube hacia el frente del semirremolque.
    if next.is_some() && cab - x0 > 1.5 {
        let (h, high) = (CAB_HEIGHT, TRAILER_HEIGHT - 0.35);
        pen.shape(
            &[
                k(x0 + 0.5, h, 0.0),
                k(x0 + 0.5 + 0.6 * (cab - x0 - 0.5), high, 1.0),
                k(cab, high, 0.05),
                k(cab, h, 0.0),
            ],
            false,
        );
    }

    // Chasis, de la cabina a la cola, cortado por cada guardabarros. El
    // tramo tras la última rueda llega a la cola, aunque sea corto.
    let (low, high) = (0.72, 0.98);
    let drive: Vec<f64> = wheels.iter().copied().filter(|&w| w > cab + 0.3).collect();
    let mut from = cab;
    for &w in &drive {
        pen.fender(w, p.ends());
        pen.rounded_rect(from, low, w - 0.62, high, 0.0);
        from = from.max(w + 0.62);
    }
    if from >= x1 {
        // El guardabarros de la última rueda llega a la cola o a pocos
        // centímetros de ella, que los cierra una placa.
        from = drive.last().map_or(from, |w| w + HEAVY_WHEEL_RADIUS + 0.07);
    }
    if from < x1 {
        pen.poly(&[(from, low), (x1, low), (x1, high), (from, high)], true);
    }
    fuel_tank(pen, cab, low, 0.36, drive.first().copied());

    // Quinta rueda: una placa bajo el piso del semirremolque, sobre el chasis.
    if let Some(hitch) = p.hitch {
        let x = hitch.min(x1 - 0.5);
        if x - 0.5 > cab + 0.2 {
            let (bottom, top) = (1.1, CARGO_FLOOR - 0.1);
            pen.poly(
                &[
                    (x - 0.35, bottom),
                    (x + 0.35, bottom),
                    (x + 0.5, top),
                    (x - 0.5, top),
                ],
                true,
            );
            for dx in [-0.25, 0.25] {
                pen.line(x + dx, high, x + dx, bottom);
            }
        }
    }
}

/// Semirremolque de caja cerrada sobre su piso, sin líneas dentro de ella; y
/// bajo el piso la placa del enganche, que pasa a chasis tras el tracto, las
/// patas de apoyo, el marco de la cola con sus focos, el guardabarros de cada
/// rueda y la barra antiempotramiento.
fn semitrailer(pen: &mut Pen, p: &Placed, tractor: &Placed) {
    let (x0, x1) = (p.front, p.front + p.unit.length);
    let wheels = p.drawing_axles();
    let (floor, top) = (CARGO_FLOOR, TRAILER_HEIGHT);
    pen.shape(
        &[
            k(x0, floor, 0.04),
            k(x1, floor, 0.04),
            k(x1, top, 0.06),
            k(x0, top, 0.2),
        ],
        true,
    );

    // Patas de apoyo, tras la cola del tracto, si caben antes de las ruedas.
    let tail = tractor.front + tractor.unit.length;
    let hitch = tractor.hitch.unwrap_or(x0);
    let leg = (hitch + 1.8).max(tail + 0.5);
    let first = wheels.first().copied().unwrap_or(x1);
    let legs = leg > x0 + 0.6 && leg < first - 1.5;
    // Donde el chasis baja de la placa del enganche a su alto: tras las patas
    // o, sin ellas, tras la cola del tracto; siempre dentro del semirremolque,
    // aunque este sea muy corto.
    let deep = if legs {
        leg - 0.3
    } else {
        (tail + 0.3).min(x1 - 0.5).max(x0 + 0.5).min(x1)
    };
    let rail = RAIL_BOTTOM;
    pen.poly(
        &[
            (x0, floor),
            (x0, floor - 0.1),
            ((deep - 0.3).max(x0), floor - 0.1),
            (deep, rail),
            (x1, rail),
            (x1, floor),
        ],
        false,
    );
    if legs {
        pen.rounded_rect(leg - 0.07, 0.55, leg + 0.07, rail, 0.0);
        pen.rounded_rect(leg - 0.045, 0.24, leg + 0.045, 0.55, 0.0);
        pen.rounded_rect(leg - 0.16, 0.16, leg + 0.16, 0.24, 0.02);
        pen.line(leg + 0.07, 0.8, leg + 0.5, rail);
        pen.line(leg - 0.07, 0.9, leg - 0.2, 0.9);
    }

    // Marco de la cola, con sus focos; guardabarros y barra.
    pen.line(x1 - 0.14, rail, x1 - 0.14, floor);
    pen.rounded_rect(x1 - 0.32, rail + 0.05, x1 - 0.18, floor - 0.05, 0.02);
    for &w in &wheels {
        pen.fender(w, p.ends());
    }
    if wheels.last().is_some_and(|&w| x1 - w > 1.2) {
        underride(pen, x1, rail);
    }
}

/// Antetren («converter dolly») de uno o dos ejes con lanza articulada y
/// quinta rueda superior: la lanza llega al primer eje, cada rueda lleva su
/// guardabarros y la quinta rueda va sobre el eje equivalente (el centro del
/// tándem).
fn converter_dolly(pen: &mut Pen, p: &Placed, prev: &Placed) {
    let (x0, x1) = (p.front, p.front + p.unit.length);
    let hitch = prev.hitch.unwrap_or(x0);
    let wheels = p.drawing_axles();
    let first = wheels.first().copied().unwrap_or((x0 + x1) * 0.5);
    let centre = p.front + p.unit.rear_axle.position;
    pen.rounded_rect(hitch - 0.08, 0.68, hitch + 0.08, 0.82, 0.02);
    pen.poly(
        &[
            (hitch, 0.72),
            (first - 0.55, 0.78),
            (x1, 0.78),
            (x1, 0.96),
            (first - 0.50, 0.96),
            (hitch, 0.78),
        ],
        true,
    );
    for &w in &wheels {
        pen.fender(w, p.ends());
    }
    pen.poly(
        &[
            (centre - 0.34, 0.96),
            (centre + 0.34, 0.96),
            (centre + 0.46, CARGO_FLOOR - 0.10),
            (centre - 0.46, CARGO_FLOOR - 0.10),
        ],
        true,
    );
}

/// La lanza telescópica bajo una carga, de su enganche, detrás de la unidad
/// `towing`, al eje que guía en el remolque `trailer`.
fn reach(pen: &mut Pen, towing: &Placed, load: &Placed, trailer: &Placed) {
    let Some(RearSteering::Reach { hitch }) = load.unit.rear_steering else {
        return;
    };
    let axle = trailer.unit.steer_axle.as_ref();
    let guided = axle.unwrap_or(&trailer.unit.rear_axle).position;
    let from = towing.hitch.unwrap_or(load.front) + hitch;
    pen.rounded_rect(from, 0.90, trailer.front + guided, 1.0, 0.0);
}

/// Lo que une una unidad con la anterior: el fuelle de un bus, nada en un
/// semirremolque (la quinta rueda va con el tracto) o una lanza en los demás.
fn draw_coupling(pen: &mut Pen, kind: Silhouette, prev: &Placed, next: &Placed) {
    let hitch = prev.hitch.unwrap_or(next.front);
    match kind {
        Silhouette::Bus | Silhouette::BusArticulado => {
            bellows(pen, prev.front + prev.unit.length, next.front, hitch);
        }
        Silhouette::Semirremolque => {}
        Silhouette::Auto | Silhouette::Camion => {
            let y = if kind == Silhouette::Auto { 0.5 } else { 0.75 };
            if next.front - hitch > 0.1 {
                pen.rounded_rect(hitch, y - 0.04, next.front, y + 0.04, 0.0);
            }
            pen.rounded_rect(hitch - 0.1, y - 0.08, hitch + 0.1, y + 0.08, 0.02);
        }
    }
}

/// Fuelle de un bus articulado entre el fin de una carrocería (`a`) y el
/// frente de la que sigue (`c`): plegado arriba y abajo, con una costilla en
/// cada pliegue, y la tornamesa bajo él. Si no hay espacio, una línea en el
/// enganche.
fn bellows(pen: &mut Pen, a: f64, c: f64, hitch: f64) {
    const PITCH: f64 = 0.2;
    const DEPTH: f64 = 0.07;
    let (lo, hi) = (a.min(c), a.max(c));
    let (bottom, top) = (BUS_SILL + 0.18, BUS_HEIGHT - 0.08);
    if hi - lo <= 0.05 {
        pen.line(hitch, BUS_SILL, hitch, BUS_HEIGHT);
        return;
    }
    let folds = ((hi - lo) / PITCH).round().max(2.0) as usize;
    let fold = |i: usize| {
        let x = lo + (hi - lo) * i as f64 / folds as f64;
        (x, if i % 2 == 1 { DEPTH } else { 0.0 })
    };
    let mut outline: Vec<(f64, f64)> = (0..=folds)
        .map(fold)
        .map(|(x, d)| (x, bottom + d))
        .collect();
    outline.extend((0..=folds).rev().map(fold).map(|(x, d)| (x, top - d)));
    pen.poly(&outline, true);
    for i in 1..folds {
        let (x, d) = fold(i);
        pen.line(x, bottom + d, x, top - d);
    }
    pen.rounded_rect(lo, BUS_SILL, hi, bottom, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::builtin;

    /// Un tracto desenganchado sigue siendo un tracto: el modelo 3D de su
    /// unidad (la ficha de forma del completo), sin el semirremolque detrás de
    /// su cola, y con los mismos ejes que el completo.
    #[test]
    fn an_uncoupled_semitrailer_tractor_draws_a_tractor() {
        for id in ["aashto-wb-19", "redevu-tracto-semirremolque"] {
            let full = builtin().into_iter().find(|v| v.id == id).unwrap();
            let alone = full.without_trailers().unwrap();
            assert_eq!(alone.silhouette_kind(), Silhouette::Semirremolque, "{id}");
            let view = side_view(&alone);
            assert!(view.model_specific, "{id}");
            assert_eq!(view.length, full.units[0].length, "{id}");
            // Sin semirremolque: nada pasa de la cola del tracto, que es más
            // corto que el completo.
            assert!(side_view(&full).length > view.length + 5.0, "{id}");
            for stroke in &view.strokes {
                if let Stroke::Path { vertices, .. } = stroke {
                    assert!(
                        vertices.iter().all(|v| v.0 <= view.length + 1e-9),
                        "{id}: {vertices:?}"
                    );
                }
            }
            // Llega al alto publicado del tracto.
            let published = full.units[0].height.as_ref().unwrap().metres;
            assert!((view.height - published).abs() < 1e-6, "{id}");
            // Mismas ruedas del tracto que en el vehículo completo, y en ellas
            // los neumáticos.
            let wheels = |v: &Vehicle| layout(v)[0].drawing_axles();
            assert_eq!(wheels(&alone), wheels(&full), "{id}");
            assert_eq!(tyres(&view), wheels(&alone), "{id}");
        }
    }

    /// Un vehículo propio hecho de un camión maderero, con sus alturas o sin
    /// ellas: los troncos van sobre sus soportes, sin patas ni chasis debajo.
    #[test]
    fn a_custom_logging_truck_carries_its_load_on_the_bunks() {
        for id in [
            "ca-bc-camion-maderero",
            "ca-bc-tracto-maderero",
            "ca-ab-hgdg-tracto-maderero",
        ] {
            let base = builtin().into_iter().find(|v| v.id == id).unwrap();
            for with_heights in [true, false] {
                let mut own = base.clone();
                own.id = format!("propio-{id}");
                if !with_heights {
                    for unit in &mut own.units {
                        unit.height = None;
                    }
                }
                let placed = layout(&own);
                let load = placed.iter().position(|p| p.unit.is_load()).unwrap();
                let rear = placed[load].front + placed[load].unit.length;
                // Entre la cola de la unidad que tira y el remolque, bajo los
                // troncos, solo la lanza: nada baja de su altura.
                let tail = placed[load - 1].front + placed[load - 1].unit.length;
                let gap = (tail + 0.05, placed[load + 1].front - 0.05);
                assert!(gap.1 > gap.0 + 1.0, "{id}: {gap:?}");
                let view = side_view(&own);
                let mut top = 0.0_f64;
                for stroke in &view.strokes {
                    let Stroke::Path { vertices, .. } = stroke else {
                        continue;
                    };
                    for v in vertices.iter().filter(|v| v.0 > gap.0 && v.0 < gap.1) {
                        assert!(v.1 > 0.5, "{id} ({with_heights}): {v:?}");
                    }
                    let near = vertices.iter().filter(|v| (v.0 - rear).abs() < 0.05);
                    top = near.map(|v| v.1).fold(top, f64::max);
                }
                assert!(top > 3.8, "{id} ({with_heights}): {top}");
            }
        }
    }

    /// Los centros de los neumáticos de `view`: los círculos apoyados en el
    /// suelo, de adelante hacia atrás.
    fn tyres(view: &SideView) -> Vec<f64> {
        let mut out: Vec<f64> = view
            .strokes
            .iter()
            .filter_map(|stroke| match *stroke {
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } if (y - radius).abs() < 1e-9 => Some(x),
                _ => None,
            })
            .collect();
        out.sort_by(f64::total_cmp);
        out
    }

    #[test]
    fn every_library_vehicle_has_drawable_geometry_in_metres() {
        let vehicles = builtin();
        assert_eq!(vehicles.len(), 446);
        for vehicle in vehicles {
            let view = side_view(&vehicle);
            let id = &vehicle.id;
            assert!(view.strokes.len() > 5 && view.height > 1.0, "{id}");
            assert_eq!(view.length, straight_length(&vehicle));
            for stroke in view.strokes {
                match stroke {
                    Stroke::Path { vertices, closed } => {
                        assert!(vertices.len() >= if closed { 3 } else { 2 }, "{id}");
                        assert!(
                            vertices.iter().all(|&(x, y, b)| {
                                (-1e-9..=view.length + 1e-9).contains(&x)
                                    && (0.0..=view.height).contains(&y)
                                    && b.is_finite()
                            }),
                            "{id}: {vertices:?}"
                        );
                    }
                    Stroke::Circle {
                        center: (x, y),
                        radius,
                    } => {
                        assert!(
                            x.is_finite() && y.is_finite() && radius > 0.0 && radius <= y,
                            "{id}"
                        );
                    }
                }
            }
        }
    }

    /// Cada modelo de fabricante tiene una vista propia: la de su modelo 3D
    /// con ficha de forma o, el Unimog, su dibujo. Una copia con otro id no
    /// la tiene.
    #[test]
    fn the_manufacturer_models_have_their_own_side_view() {
        let vehicles = builtin();
        let models: Vec<_> = vehicles
            .iter()
            .filter(|v| {
                v.id.starts_with("ficha-")
                    || v.id.starts_with("yutong-")
                    || v.id == "mercedes-benz-o500u"
            })
            .collect();
        assert_eq!(models.len(), 87);
        for vehicle in models {
            assert!(side_view(vehicle).model_specific, "{}", vehicle.id);
        }
        let mut custom = vehicles
            .iter()
            .find(|v| v.id == "ficha-suv-toyota-rav4-hybrid")
            .unwrap()
            .clone();
        custom.id = "vehiculo-propio".into();
        let fallback = side_view(&custom);
        assert!(!fallback.model_specific);
        assert!(!fallback.strokes.is_empty());
    }

    /// La vista propia de cada modelo de fabricante de una unidad (la de su
    /// modelo 3D o, el Unimog, su dibujo) conserva su largo, sus ruedas bajo
    /// sus ejes y el detalle de sus trazos.
    #[test]
    fn the_single_unit_manufacturer_views_preserve_dimensions_axles_and_vector_detail() {
        let vehicles: Vec<_> = builtin()
            .into_iter()
            .filter(|v| v.id.starts_with("ficha-") && v.class != "Bus" && v.units.len() == 1)
            .collect();
        assert_eq!(vehicles.len(), 45);
        for vehicle in vehicles {
            let view = side_view(&vehicle);
            let id = &vehicle.id;
            assert!(view.model_specific, "{id}");
            assert_eq!(view.length, vehicle.units[0].length, "{id}");
            let mut axles_on_ground: Vec<_> = view
                .strokes
                .iter()
                .filter_map(|stroke| match *stroke {
                    Stroke::Circle {
                        center: (x, y),
                        radius,
                    } if (y - radius).abs() < 1e-9 => Some(x),
                    _ => None,
                })
                .collect();
            axles_on_ground.sort_by(f64::total_cmp);
            let axles = layout(&vehicle)[0].drawing_axles();
            assert_eq!(axles_on_ground.len(), axles.len(), "{id}");
            for (drawn, expected) in axles_on_ground.iter().zip(axles) {
                assert!((drawn - expected).abs() < 1e-9, "{id}");
            }
            let detailed_paths = view
                .strokes
                .iter()
                .filter(|stroke| {
                    matches!(
                        stroke, Stroke::Path { vertices, .. } if vertices.len() > 5
                    )
                })
                .count();
            let min_details = if vehicle.id == "ficha-portuario-kalmar-drg450" {
                2
            } else {
                10
            };
            assert!(
                detailed_paths >= min_details,
                "{id}: {detailed_paths} vectores detallados"
            );
        }
    }

    /// El reach stacker, cada uno con el fondo de su contenedor: con la
    /// planta en T de la biblioteca (2,438 m), con el contenedor más hondo y
    /// más corto, con sus rectángulos en su orden y al revés, y sin planta en
    /// T (una trayectoria de antes), con el contenedor ISO atravesado.
    fn reach_stackers() -> Vec<(Vehicle, f64)> {
        let kalmar = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-portuario-kalmar-drg450")
            .unwrap();
        assert!((kalmar.units[0].body[0].to - 2.438).abs() < 1e-12);
        let mut out = vec![(kalmar.clone(), 2.438)];
        for depth in [2.6, 2.2] {
            let mut v = kalmar.clone();
            v.units[0].body[0].to = depth;
            v.units[0].body[1].from = depth;
            assert_eq!(v.validate(), Ok(()), "{depth}");
            let mut reversed = v.clone();
            reversed.units[0].body.reverse();
            out.push((v, depth));
            out.push((reversed, depth));
        }
        let mut before = kalmar;
        before.units[0].body.clear();
        out.push((before, 2.438));
        out
    }

    /// La vista lateral del reach stacker, la de su modelo 3D, lleva su
    /// contenedor hasta el fondo del rectángulo más ancho del frente de su
    /// planta en T (`Unit::body`), en cualquier orden que vengan: su cara
    /// trasera es una vertical de su piso a su techo. Con otro fondo, más
    /// hondo o más corto, la vista lo sigue y nada de esa cara queda en los
    /// 2,438 m de la biblioteca; sin planta en T, el contenedor ISO
    /// atravesado, de 2,438 m.
    #[test]
    fn the_reach_stacker_side_view_draws_its_container_to_its_body_plan() {
        // El contenedor de 2,591 m de alto, 0,65 m sobre el suelo.
        let (floor, lid) = (0.65, 0.65 + 2.591);
        // Qué parte de la altura del contenedor cubren las rectas verticales
        // de `view` en `x`.
        let wall = |view: &SideView, x: f64| -> f64 {
            let mut spans: Vec<(f64, f64)> = Vec::new();
            for stroke in &view.strokes {
                let Stroke::Path { vertices, closed } = stroke else {
                    continue;
                };
                let n = vertices.len();
                for i in 0..if *closed { n } else { n - 1 } {
                    let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                    if a.2 == 0.0 && (a.0 - x).abs() < 1e-4 && (b.0 - x).abs() < 1e-4 {
                        spans.push((a.1.min(b.1).max(floor), a.1.max(b.1).min(lid)));
                    }
                }
            }
            spans.sort_by(|p, q| p.0.total_cmp(&q.0));
            let (mut covered, mut reach) = (0.0, floor);
            for (low, high) in spans {
                let low = low.max(reach);
                if high > low {
                    covered += high - low;
                    reach = high;
                }
            }
            covered / (lid - floor)
        };
        for (v, depth) in reach_stackers() {
            assert!(!unimog::keeps_drawing(&v));
            let view = side_view(&v);
            let covered = wall(&view, depth);
            assert!(covered > 0.95, "{depth}: {covered}");
            if (depth - 2.438).abs() > 0.1 {
                let left = wall(&view, 2.438);
                assert!(left < 0.05, "{depth}: {left}");
            }
        }
    }

    #[test]
    fn the_graphic_tridem_stays_centered_on_the_equivalent_axle() {
        let truck = builtin()
            .into_iter()
            .find(|v| v.id == "dg2018-t3s3")
            .unwrap();
        let units = layout(&truck);
        assert_eq!(units[0].drawing_axles().len(), 3);
        let trailer = &units[1];
        let tyres = trailer.drawing_axles();
        assert_eq!(tyres.len(), 3);
        let rear = trailer.front + trailer.unit.rear_axle.position;
        assert!((tyres[1] - rear).abs() < 1e-9);
        assert!((tyres[0] + tyres[2] - 2.0 * rear).abs() < 1e-9);
    }

    /// Todos los vehículos de la biblioteca salen de su modelo 3D, salvo el
    /// que conserva su dibujo (su modelo 3D aún es la carrocería genérica de
    /// su tipo, sin ficha de forma).
    #[test]
    fn the_library_side_views_come_from_their_3d_models() {
        let vehicles = builtin();
        let drawn: Vec<&str> = vehicles
            .iter()
            .filter(|v| unimog::keeps_drawing(v))
            .map(|v| v.id.as_str())
            .collect();
        assert_eq!(drawn, ["ficha-bomberos-unimog-u5023-varus"]);
        for vehicle in &vehicles {
            let view = side_view(vehicle);
            let id = &vehicle.id;
            assert!(view.model_specific, "{id}");
            if unimog::keeps_drawing(vehicle) {
                assert_eq!(view.outline, view.strokes[..1], "{id}");
                continue;
            }
            // Contorno, rasgos y ruedas: decenas o cientos de trazos, nunca
            // la nube de aristas del modelo.
            let paths = view
                .strokes
                .iter()
                .filter(|s| matches!(s, Stroke::Path { .. }))
                .count();
            assert!((40..=900).contains(&paths), "{id}: {paths} trazos");
            // El contorno repasa parte de los trazos, no todos.
            let length = |strokes: &[Stroke]| -> f64 {
                strokes
                    .iter()
                    .map(|s| match s {
                        Stroke::Path { vertices, closed } => path_length(vertices, *closed),
                        Stroke::Circle { .. } => 0.0,
                    })
                    .sum()
            };
            let (outline, all) = (length(&view.outline), length(&view.strokes));
            assert!(outline > 1.0 && outline < all, "{id}: {outline} de {all} m");
        }
    }

    /// Los vehículos de la biblioteca y cada uno sin sus remolques.
    fn library_and_uncoupled() -> Vec<Vehicle> {
        builtin()
            .into_iter()
            .flat_map(|v| {
                let alone = v.without_trailers();
                std::iter::once(v).chain(alone)
            })
            .collect()
    }

    /// `vehicle` sin sus alturas, como lo guarda una trayectoria de los
    /// formatos 1 a 9.
    fn without_heights(vehicle: &Vehicle) -> Vehicle {
        let mut copy = vehicle.clone();
        for unit in &mut copy.units {
            unit.height = None;
        }
        copy
    }

    /// La copia sin alturas de un vehículo de la biblioteca, como la guarda
    /// una trayectoria de los formatos 1 a 9, no tiene modelo 3D propio, pero
    /// su vista toma prestadas las alturas de ese vehículo: es la del vehículo
    /// de la biblioteca. Así también la del vehículo sin sus remolques, y el
    /// Unimog conserva su dibujo. Su planta, con su ancho, es la del vehículo.
    #[test]
    fn a_heightless_library_copy_has_the_view_of_its_library_vehicle() {
        let vehicles = library_and_uncoupled();
        for id in ["ficha-bicicleta", "ficha-excavadora-cat-320", "yutong-e12"] {
            assert!(vehicles.iter().any(|v| v.id == id), "{id}");
        }
        for vehicle in &vehicles {
            let copy = without_heights(vehicle);
            let id = &vehicle.id;
            assert!(crate::model_3d::VehicleModel::new(&copy).is_none(), "{id}");
            assert_eq!(side_view(&copy), side_view(vehicle), "{id}");
            assert_eq!(
                crate::plan_view::PlanView::aligned(&copy),
                crate::plan_view::PlanView::aligned(vehicle),
                "{id}"
            );
        }
    }

    /// Un vehículo sin alturas que no es de la biblioteca no toma alturas
    /// prestadas: su vista es la dibujada según su tipo. Tampoco la copia de
    /// un vehículo de la biblioteca con otras unidades.
    #[test]
    fn a_heightless_vehicle_not_from_the_library_is_drawn_by_its_type() {
        for vehicle in library_and_uncoupled() {
            let mut other = without_heights(&vehicle);
            other.id = format!("copia-de-{}", vehicle.id);
            let view = side_view(&other);
            assert!(!view.model_specific, "{}", other.id);
            assert_eq!(view, drawn_view(&other), "{}", other.id);
        }
        let full = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        let mut tractor = without_heights(&full);
        tractor.units.truncate(1);
        assert_eq!(side_view(&tractor), drawn_view(&tractor));
    }

    /// Una copia sin alturas con otras medidas que las de su vehículo de la
    /// biblioteca toma las alturas de este si su modelo 3D, con las medidas
    /// de la copia, queda en su largo, su ancho y su alto: su vista es la de
    /// ese modelo, como con 0,5 m más de distancia entre ejes. Si no queda,
    /// como en la bicicleta sin voladizo delantero, con su rueda por delante,
    /// o en la excavadora más angosta, su vista es la dibujada según su tipo.
    #[test]
    fn a_heightless_library_copy_borrows_heights_only_if_its_model_fits() {
        let find = |id: &str| builtin().into_iter().find(|v| v.id == id).unwrap();
        for id in ["ficha-bicicleta", "ficha-excavadora-cat-320", "yutong-e12"] {
            let vehicle = find(id);
            let mut longer = vehicle.clone();
            longer.units[0].rear_axle.position += 0.5;
            longer.units[0].length += 0.5;
            assert_eq!(longer.validate(), Ok(()), "{id}");
            let view = side_view(&without_heights(&longer));
            assert!(view.model_specific, "{id}");
            assert_eq!(view, side_view(&longer), "{id}");
            assert_ne!(view, side_view(&vehicle), "{id}");
        }
        let mut bicycle = find("ficha-bicicleta");
        let unit = &mut bicycle.units[0];
        let cut = unit.front_overhang - 0.05;
        unit.front_overhang -= cut;
        unit.steer_axle.as_mut().unwrap().position -= cut;
        unit.rear_axle.position -= cut;
        unit.length -= cut;
        let mut excavator = find("ficha-excavadora-cat-320");
        excavator.units[0].width *= 0.8;
        for vehicle in [bicycle, excavator] {
            assert_eq!(vehicle.validate(), Ok(()), "{}", vehicle.id);
            let copy = without_heights(&vehicle);
            assert_eq!(side_view(&copy), drawn_view(&copy), "{}", vehicle.id);
        }
    }

    /// Lo más adelante y lo más atrás que alcanza `view`: sus vértices y lo
    /// que salen sus arcos y sus círculos.
    fn horizontal_extent(view: &SideView) -> (f64, f64) {
        let (mut front, mut tail) = (f64::INFINITY, f64::NEG_INFINITY);
        for stroke in &view.strokes {
            match stroke {
                Stroke::Circle {
                    center: (x, _),
                    radius,
                } => {
                    front = front.min(x - radius);
                    tail = tail.max(x + radius);
                }
                Stroke::Path { vertices, closed } => {
                    let n = vertices.len();
                    for &(x, _, _) in vertices {
                        front = front.min(x);
                        tail = tail.max(x);
                    }
                    for i in 0..if *closed { n } else { n - 1 } {
                        let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                        if a.2 == 0.0 {
                            continue;
                        }
                        let (c, r, start, sweep) = arc((a.0, a.1), (b.0, b.1), a.2);
                        if sweeps_over(start, sweep, 0.0) {
                            tail = tail.max(c.0 + r);
                        }
                        if sweeps_over(start, sweep, std::f64::consts::PI) {
                            front = front.min(c.0 - r);
                        }
                    }
                }
            }
        }
        (front, tail)
    }

    /// La vista dibujada según el tipo va de frente a cola del vehículo, sin
    /// pasarse de ninguno de los dos, con los círculos de las ruedas y lo que
    /// salen los arcos, y nada baja del suelo. Sus ruedas, bajo los ejes
    /// dibujados, son las de su tipo o, donde no caben en su unidad, más
    /// chicas. Con cada vehículo de la biblioteca y cada uno sin sus
    /// remolques, con su id (sus grupos de ejes) y con otro.
    #[test]
    fn every_drawing_by_type_runs_from_the_front_to_the_tail() {
        for vehicle in library_and_uncoupled() {
            let mut other = vehicle.clone();
            other.id = format!("copia-de-{}", vehicle.id);
            for v in [vehicle, other] {
                if unimog::keeps_drawing(&v) {
                    continue;
                }
                let view = drawn_view(&v);
                let id = &v.id;
                let (front, tail) = horizontal_extent(&view);
                assert!(
                    front.abs() < 1e-9 && (tail - view.length).abs() < 1e-9,
                    "{id}: de {front} a {tail} m, largo {} m",
                    view.length
                );
                let (bottom, _) = vertical_extent(&view);
                assert!(bottom >= -1e-9, "{id}: baja a {bottom} m");
                let mut axles: Vec<f64> =
                    layout(&v).iter().flat_map(|p| p.drawing_axles()).collect();
                axles.sort_by(f64::total_cmp);
                assert_eq!(tyres(&view), axles, "{id}");
                let radius = wheel_radius(v.silhouette_kind());
                for stroke in &view.strokes {
                    if let Stroke::Circle {
                        center: (_, y),
                        radius: r,
                    } = *stroke
                    {
                        // Un neumático, apoyado en el suelo.
                        if (y - r).abs() < 1e-9 {
                            assert!(r > 0.0 && r <= radius, "{id}: rueda de {r} m");
                        }
                    }
                }
            }
        }
    }

    /// La vista de cada vehículo con modelo 3D llega a su alto publicado (el
    /// de su unidad más alta), como su modelo, y sus neumáticos se apoyan en
    /// el suelo bajo sus ejes dibujados, con dos círculos por rueda en un
    /// automóvil y tres en los demás.
    #[test]
    fn every_projected_view_reaches_its_height_and_keeps_its_wheels_on_its_axles() {
        for vehicle in builtin() {
            if unimog::keeps_drawing(&vehicle) {
                continue;
            }
            let view = side_view(&vehicle);
            let id = &vehicle.id;
            let published = vehicle
                .units
                .iter()
                .filter_map(|u| u.height.as_ref())
                .map(|h| h.metres)
                .fold(0.0, f64::max);
            assert!(
                (view.height - published).abs() < 1e-6,
                "{id}: {} m, publicado {published} m",
                view.height
            );
            // Lo que de verdad alcanza el dibujo, con lo que suben y bajan sus
            // arcos y sus círculos: el alto publicado, y nada bajo el suelo.
            let (bottom, top) = vertical_extent(&view);
            assert!(
                (top - published).abs() < 1e-6,
                "{id}: el dibujo sube a {top} m, publicado {published} m"
            );
            assert!(bottom >= -1e-9, "{id}: el dibujo baja a {bottom} m");
            let mut axles: Vec<f64> = layout(&vehicle)
                .iter()
                .flat_map(|p| p.drawing_axles())
                .collect();
            axles.sort_by(f64::total_cmp);
            assert_eq!(tyres(&view), axles, "{id}");
            let per_wheel = if vehicle.silhouette_kind() == Silhouette::Auto {
                2
            } else {
                3
            };
            let circles: Vec<((f64, f64), f64)> = view
                .strokes
                .iter()
                .filter_map(|s| match *s {
                    Stroke::Circle { center, radius } => Some((center, radius)),
                    Stroke::Path { .. } => None,
                })
                .collect();
            assert_eq!(circles.len(), per_wheel * axles.len(), "{id}");
            for x in axles {
                let wheel: Vec<_> = circles.iter().filter(|c| c.0 .0 == x).collect();
                let tyre = wheel.iter().map(|c| c.1).fold(0.0, f64::max);
                assert_eq!(wheel.len(), per_wheel, "{id}");
                assert!(
                    wheel
                        .iter()
                        .all(|c| c.0 .1 == tyre && c.1 > 0.0 && c.1 <= tyre),
                    "{id}: {wheel:?}"
                );
            }
        }
    }

    /// Ninguna vista generada repite un trazo (una recta que corre sobre
    /// otra, a menos de un grado y de un cuarto de milímetro de ella; dos arcos
    /// o dos círculos iguales) ni tiene tramos de largo nulo.
    #[test]
    fn projected_views_have_no_degenerate_or_duplicate_segments() {
        type Point = (f64, f64);
        for vehicle in builtin() {
            if unimog::keeps_drawing(&vehicle) {
                continue;
            }
            let view = side_view(&vehicle);
            let id = &vehicle.id;
            let mut lines: Vec<(Point, Point)> = Vec::new();
            let mut arcs: Vec<[i64; 5]> = Vec::new();
            let mut circles: Vec<[i64; 3]> = Vec::new();
            let key = |x: f64| (x * 1e6).round() as i64;
            for stroke in &view.strokes {
                match stroke {
                    Stroke::Path { vertices, closed } => {
                        let n = vertices.len();
                        assert!(n >= if *closed { 3 } else { 2 }, "{id}: {vertices:?}");
                        for i in 0..if *closed { n } else { n - 1 } {
                            let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                            let length = (b.0 - a.0).hypot(b.1 - a.1);
                            assert!(length >= 1e-4, "{id}: un tramo de {length} m");
                            assert!(a.2.is_finite() && a.2.abs() <= 1.0, "{id}: {a:?}");
                            if a.2 == 0.0 {
                                lines.push(((a.0, a.1), (b.0, b.1)));
                                continue;
                            }
                            // El mismo arco, recorrido en uno u otro sentido.
                            let (p, q, bulge) = if (a.0, a.1) <= (b.0, b.1) {
                                (a, b, a.2)
                            } else {
                                (b, a, -a.2)
                            };
                            arcs.push([key(p.0), key(p.1), key(q.0), key(q.1), key(bulge)]);
                        }
                    }
                    Stroke::Circle { center, radius } => {
                        circles.push([key(center.0), key(center.1), key(*radius)]);
                    }
                }
            }
            let before = arcs.len();
            arcs.sort_unstable();
            arcs.dedup();
            assert_eq!(arcs.len(), before, "{id}: arcos repetidos");
            let before = circles.len();
            circles.sort_unstable();
            circles.dedup();
            assert_eq!(circles.len(), before, "{id}: círculos repetidos");
            // Cada recta contra las de su zona: lo que corre sobre la más
            // larga, a menos de 0,25 mm y casi paralelo, en su sistema.
            let length = |l: &(Point, Point)| (l.1 .0 - l.0 .0).hypot(l.1 .1 - l.0 .1);
            lines.sort_by(|a, b| length(b).total_cmp(&length(a)));
            let cell = 0.25;
            let mut zones: std::collections::HashMap<(i64, i64), Vec<usize>> =
                std::collections::HashMap::new();
            for (k, l) in lines.iter().enumerate() {
                let x = ((l.0 .0.min(l.1 .0) / cell).floor() as i64)
                    ..=((l.0 .0.max(l.1 .0) / cell).floor() as i64);
                for i in x {
                    let y = ((l.0 .1.min(l.1 .1) / cell).floor() as i64)
                        ..=((l.0 .1.max(l.1 .1) / cell).floor() as i64);
                    for j in y {
                        zones.entry((i, j)).or_default().push(k);
                    }
                }
            }
            for list in zones.values() {
                for (n, &i) in list.iter().enumerate() {
                    let (p, q) = lines[i];
                    let reach = length(&lines[i]);
                    let along = ((q.0 - p.0) / reach, (q.1 - p.1) / reach);
                    for &j in &list[n + 1..] {
                        let (a, b) = lines[j];
                        let own = length(&lines[j]);
                        let dir = ((b.0 - a.0) / own, (b.1 - a.1) / own);
                        // Dos rectas que se cruzan en un ángulo de más de un
                        // grado no son la misma.
                        if (dir.0 * along.1 - dir.1 * along.0).abs() > 0.0175 {
                            continue;
                        }
                        let side = |x: Point| along.0 * (x.1 - p.1) - along.1 * (x.0 - p.0);
                        let ahead = |x: Point| along.0 * (x.0 - p.0) + along.1 * (x.1 - p.1);
                        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
                        for (f0, f1, min, max) in [
                            (side(a), side(b), -2.5e-4, 2.5e-4),
                            (ahead(a), ahead(b), 0.0, reach),
                        ] {
                            if (f1 - f0).abs() < 1e-15 {
                                if f0 < min || f0 > max {
                                    t1 = -1.0;
                                }
                                continue;
                            }
                            let (u0, u1) = ((min - f0) / (f1 - f0), (max - f0) / (f1 - f0));
                            t0 = t0.max(u0.min(u1));
                            t1 = t1.min(u0.max(u1));
                        }
                        assert!(
                            (t1 - t0) * own < 1e-4,
                            "{id}: una recta sobre otra, {:?} y {:?}",
                            lines[i],
                            lines[j]
                        );
                    }
                }
            }
        }
    }

    /// Centro, radio, ángulo inicial y barrido (antihorario +) del arco de
    /// `a` a `b` con `bulge`.
    fn arc((ax, ay): (f64, f64), (bx, by): (f64, f64), bulge: f64) -> ((f64, f64), f64, f64, f64) {
        let sweep = 4.0 * bulge.atan();
        let chord = (bx - ax).hypot(by - ay);
        let radius = chord / (2.0 * (sweep / 2.0).sin().abs());
        // El centro, a la izquierda de la cuerda en un arco antihorario.
        let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
        let (nx, ny) = (-(by - ay) / chord, (bx - ax) / chord);
        let off = (radius * radius - chord * chord / 4.0).max(0.0).sqrt();
        let side = if sweep.abs() > std::f64::consts::PI {
            -1.0
        } else {
            1.0
        } * sweep.signum();
        let centre = (mx + nx * off * side, my + ny * off * side);
        let start = (ay - centre.1).atan2(ax - centre.0);
        (centre, radius, start, sweep)
    }

    /// Si el arco que parte en el ángulo `start` y barre `sweep` pasa por el
    /// ángulo `angle`.
    fn sweeps_over(start: f64, sweep: f64, angle: f64) -> bool {
        let tau = std::f64::consts::TAU;
        let (lo, hi) = if sweep >= 0.0 {
            (start, start + sweep)
        } else {
            (start + sweep, start)
        };
        let k = ((lo - angle) / tau).ceil();
        angle + k * tau <= hi
    }

    /// Lo más bajo y lo más alto que alcanza `view`: sus vértices y lo que
    /// suben o bajan sus arcos y sus círculos.
    fn vertical_extent(view: &SideView) -> (f64, f64) {
        let half = std::f64::consts::FRAC_PI_2;
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for stroke in &view.strokes {
            match stroke {
                Stroke::Circle {
                    center: (_, y),
                    radius,
                } => {
                    low = low.min(y - radius);
                    high = high.max(y + radius);
                }
                Stroke::Path { vertices, closed } => {
                    let n = vertices.len();
                    for &(_, y, _) in vertices {
                        low = low.min(y);
                        high = high.max(y);
                    }
                    for i in 0..if *closed { n } else { n - 1 } {
                        let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                        if a.2 == 0.0 {
                            continue;
                        }
                        let (c, r, start, sweep) = arc((a.0, a.1), (b.0, b.1), a.2);
                        if sweeps_over(start, sweep, half) {
                            high = high.max(c.1 + r);
                        }
                        if sweeps_over(start, sweep, -half) {
                            low = low.min(c.1 - r);
                        }
                    }
                }
            }
        }
        (low, high)
    }

    /// El largo de una polilínea de `vertices`, con sus arcos.
    fn path_length(vertices: &[(f64, f64, f64)], closed: bool) -> f64 {
        let n = vertices.len();
        (0..if closed { n } else { n - 1 })
            .map(|i| {
                let (a, b) = (vertices[i], vertices[(i + 1) % n]);
                let chord = (b.0 - a.0).hypot(b.1 - a.1);
                if a.2 == 0.0 {
                    chord
                } else {
                    let sweep = 4.0 * a.2.atan();
                    chord / (2.0 * (sweep / 2.0).sin()).abs() * sweep.abs()
                }
            })
            .sum()
    }

    /// Cada vista de un modelo 3D es liviana: a lo más 450 trazos (el tren
    /// modular de 34,50 m de la VGU, de cuatro unidades, lleva unos 410, y el
    /// carro de bomberos con escala, unos 340), y ninguna polilínea de menos
    /// de un centímetro.
    #[test]
    fn projected_views_stay_light() {
        let mut most = (0, String::new());
        for vehicle in builtin() {
            if unimog::keeps_drawing(&vehicle) {
                continue;
            }
            let view = side_view(&vehicle);
            let id = &vehicle.id;
            if view.strokes.len() > most.0 {
                most = (view.strokes.len(), id.clone());
            }
            for stroke in &view.strokes {
                if let Stroke::Path { vertices, closed } = stroke {
                    let length = path_length(vertices, *closed);
                    assert!(length >= 0.01, "{id}: una polilínea de {length} m");
                }
            }
        }
        eprintln!("la vista con más trazos: {} ({})", most.0, most.1);
        assert!(most.0 <= 450, "{most:?}");
    }

    /// Lo que `mark_kept_views` suma al largo de cada vista guardada.
    const MARK: f64 = 1000.0;

    /// Marca cada vista que guarda `kept`: su largo, `MARK` metros más. Una
    /// vista generada de nuevo no lleva la marca, aunque la memoria ya guarde
    /// la de su vehículo (`projected_view` no la reemplaza).
    fn mark_kept_views(kept: &KeptViews) {
        let mut views = kept.lock().unwrap();
        for view in views.iter_mut().filter_map(|(_, view)| view.as_mut()) {
            view.length += MARK;
        }
    }

    /// El vehículo `id` de la biblioteca con el eje trasero de su segunda
    /// unidad en mando manual y la consigna puesta: ninguno de la biblioteca
    /// lo trae.
    fn with_manual_bogie(id: &str) -> Vehicle {
        use crate::RearSteering;
        let mut vehicle = builtin().into_iter().find(|v| v.id == id).unwrap();
        vehicle.name.push_str(", bogie manual");
        vehicle.units[1].rear_steering = Some(RearSteering::Manual {
            max_angle: 0.5,
            angle: 0.1,
        });
        assert_eq!(vehicle.validate(), Ok(()), "{id}");
        vehicle
    }

    /// Las vistas preparadas se entregan desde la memoria, sin generarlas de
    /// nuevo, también para el mismo vehículo con otro nombre, sin fuentes o
    /// con su dirección trasera puesta de otra forma (la contrafase activada
    /// o la consigna de un bogie manual): nada de eso cambia su vista. La
    /// memoria es propia de la prueba, que las demás pruebas, en paralelo, no
    /// tocan, y cada vista guardada lleva la marca de `mark_kept_views`.
    #[test]
    fn prepared_side_views_are_served_at_once() {
        use crate::RearSteering;
        let kept = KeptViews::default();
        let mut vehicles = builtin();
        let coupled = vehicles.iter().filter(|v| v.units.len() > 1).count();
        vehicles.push(with_manual_bogie("aashto-wb-19"));
        prepare_into(&kept, &vehicles, &AtomicBool::new(true));
        assert!(
            kept.lock().unwrap().is_empty(),
            "cortada, no prepara ninguna"
        );
        prepare_into(&kept, &vehicles, &AtomicBool::new(false));
        let prepared = kept.lock().unwrap().len();
        // Con lugar para todas, y para las de los que se ofrecen también sin
        // remolque: ninguna se olvida.
        assert!(
            prepared > 0 && prepared + coupled < KEPT_VIEWS,
            "{prepared} + {coupled}"
        );
        mark_kept_views(&kept);
        for vehicle in &vehicles {
            let mut other = vehicle.clone();
            other.name.push_str(" (otro nombre)");
            other.sources.clear();
            for unit in &mut other.units {
                match &mut unit.rear_steering {
                    Some(RearSteering::CounterPhase { enabled, .. }) => *enabled = !*enabled,
                    Some(RearSteering::Manual { angle, .. }) => *angle += 0.05,
                    _ => {}
                }
            }
            let view = side_view_from(&kept, &other);
            assert!(
                unimog::keeps_drawing(vehicle) || view.length > MARK,
                "{} ({}): no salió de la memoria",
                vehicle.id,
                vehicle.name
            );
            assert_eq!(view, side_view_from(&kept, vehicle), "{}", vehicle.id);
        }
    }

    /// Una vista generada se guarda por vehículo: la segunda vez se entrega
    /// desde la memoria, sin generarla de nuevo; otro vehículo con el mismo id
    /// y otras medidas tiene la suya. En una memoria propia, marcada como en
    /// la prueba anterior.
    #[test]
    fn a_projected_view_is_generated_once_per_vehicle() {
        let kept = KeptViews::default();
        let vehicle = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-automovil-toyota-yaris-2022")
            .unwrap();
        let first = side_view_from(&kept, &vehicle);
        mark_kept_views(&kept);
        let again = side_view_from(&kept, &vehicle);
        assert!(
            again.length > MARK,
            "{}: no salió de la memoria",
            vehicle.id
        );
        assert_eq!(
            (&again.strokes, &again.outline, again.height, again.length),
            (
                &first.strokes,
                &first.outline,
                first.height,
                first.length + MARK
            )
        );
        let mut taller = vehicle.clone();
        let height = taller.units[0].height.as_mut().unwrap();
        height.metres += 0.2;
        let raised = height.metres;
        let view = side_view_from(&kept, &taller);
        assert!((view.height - raised).abs() < 1e-6, "{}", view.height);
        assert!(view.length < MARK, "la más alta no tiene vista propia");
        assert_eq!(side_view_from(&kept, &vehicle), again);
    }

    /// `prepare_side_views` guarda las vistas en la memoria de `side_view`, y
    /// `side_view` las entrega desde ella. Con un vehículo que ninguna otra
    /// prueba pide, porque su vista queda marcada en la memoria compartida.
    #[test]
    fn side_view_serves_what_prepare_side_views_kept() {
        let mut vehicle = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-automovil-toyota-yaris-2022")
            .unwrap();
        vehicle.units[0].length += 0.1;
        vehicle.units[0].rear_overhang += 0.1;
        assert_eq!(vehicle.validate(), Ok(()));
        prepare_side_views(std::slice::from_ref(&vehicle), &AtomicBool::new(false));
        let key = view_key(&vehicle);
        // Enseguida: para que se olvide antes, las pruebas en paralelo tendrían
        // que guardar entre medio otras `KEPT_VIEWS` vistas.
        {
            let mut views = PROJECTED.lock().unwrap();
            let view = views
                .iter_mut()
                .find(|(v, _)| *v == key)
                .and_then(|(_, view)| view.as_mut())
                .expect("prepare_side_views no la guardó en la memoria de side_view");
            view.length += MARK;
        }
        assert!(
            side_view(&vehicle).length > MARK,
            "side_view no la sacó de la memoria"
        );
    }

    /// Armar el modelo 3D de un vehículo toma lo que toma; proyectarlo, quitar
    /// las líneas ocultas y unir los trazos, menos de 80 ms, y la vista entera
    /// (con el modelo), menos de medio segundo. La biblioteca la genera una
    /// vez por vehículo (`a_projected_view_is_generated_once_per_vehicle`).
    #[test]
    #[ignore = "tiempo: correr en release con --ignored"]
    fn projected_views_are_fast() {
        use std::time::{Duration, Instant};
        // Todas juntas, como las prepara el complemento al cargarse.
        let t = Instant::now();
        prepare_side_views(&builtin(), &AtomicBool::new(false));
        let prepared = t.elapsed();
        let mut slowest = (Duration::ZERO, String::new());
        let mut slowest_projection = (Duration::ZERO, String::new());
        let mut total = Duration::ZERO;
        for vehicle in builtin() {
            let placed = layout(&vehicle);
            // La mejor de tres veces, que no cuente otro trabajo del equipo.
            let mut built = Duration::MAX;
            let mut projection = Duration::MAX;
            for _ in 0..3 {
                let t = Instant::now();
                let model = crate::model_3d::VehicleModel::new(&vehicle).unwrap();
                built = built.min(t.elapsed());
                let t = Instant::now();
                let drawing = projected::project(&vehicle, &placed, &model);
                projection = projection.min(t.elapsed());
                assert!(!drawing.strokes.is_empty());
            }
            total += built + projection;
            if built + projection > slowest.0 {
                slowest = (built + projection, vehicle.id.clone());
            }
            if projection > slowest_projection.0 {
                slowest_projection = (projection, vehicle.id.clone());
            }
        }
        eprintln!(
            "vistas laterales: preparadas en {prepared:?}; una tras otra {total:?}; la más lenta {:?} ({}); proyección más lenta {:?} ({})",
            slowest.0, slowest.1, slowest_projection.0, slowest_projection.1
        );
        assert!(
            slowest_projection.0 < Duration::from_millis(80),
            "{slowest_projection:?}"
        );
        assert!(slowest.0 < Duration::from_millis(500), "{slowest:?}");
    }
}
