//! Frentes redondeados (AGENTS.md, «Rounded fronts»). Una cifra que traza la
//! carrocería (un diámetro entre paredes, el radio de la esquina delantera
//! exterior, los 12,50 m del anillo legal) la traza el punto más exterior del
//! frente del bus, que un frente redondeado pone por dentro de la esquina viva
//! de la planta. Donde las cifras o el plano del propio fabricante dan el
//! radio ρ de las dos esquinas delanteras, ese punto está en sus arcos. ρ solo
//! ubica ese punto en las lecturas de carrocería y en sus pruebas
//! (`published_radius.rs`, `eu_ring.rs`): la huella sigue siendo el
//! rectángulo de esquinas vivas, que nunca queda más angosto que el bus.

use steerline_engine::kinematics::UnitPose;
use steerline_engine::sweep::unit_outline;
use steerline_engine::Unit;

/// (vehículo, ρ en metros, cómo cita la cifra o el plano de los que sale el
/// `locator` de una de sus fuentes). El `derived` de `max_steer` despeja o
/// mide cada ρ y lo redondea hacia arriba al centímetro, el lado que da el
/// ángulo menor.
pub const FRONT_CORNERS: [(&str, f64, &str); 19] = [
    // Su ancho de corona BOKraft, con el frente guiado sobre 12,50 m:
    // 0,3985 m.
    (
        "ficha-bus-mercedes-benz-ecitaro",
        0.40,
        "«Ring width BOKraft [mm]» 5.851",
    ),
    // Ídem, con la articulación del archivo: 0,4321 m.
    (
        "ficha-bus-mercedes-benz-ecitaro-g",
        0.44,
        "«Ring width BOKraft [mm]» 6.791",
    ),
    // Su radio interior, con el frente guiado sobre su radio entre paredes:
    // 0,5402, 0,5837, 0,6228 y 0,5946 m.
    (
        "ficha-bus-iveco-urbanway-12-gnc",
        0.55,
        "«Rayon de braquage intérieur» 4 046 mm",
    ),
    (
        "ficha-bus-heuliez-gx-337-elec",
        0.59,
        "«Rayon de braquage intérieur» 4 046 mm",
    ),
    (
        "ficha-bus-iveco-urbanway-18-gnc",
        0.63,
        "«Rayon de braquage intérieur» 4 420 mm",
    ),
    (
        "ficha-bus-heuliez-gx-437-elec",
        0.60,
        "«Rayon de braquage intérieur» 4 420 mm",
    ),
    // Su radio de la rueda, leído en el centro de la huella con la vía de su
    // eje RFS-L, y el de su esquina: 0,3757 m.
    (
        "ficha-bus-volvo-7900-electric-articulated-18",
        0.38,
        "vía de 2 107 mm",
    ),
    // Medido en el plano de butacas vectorial y a escala de su ficha, por la
    // diagonal a 45° de la esquina: 0,4034 m.
    (
        "ficha-bus-irizar-ie-tram-18",
        0.41,
        "contorno vectorial del bus y sus esquinas delanteras",
    ),
    // Medido en los dos planos de butacas vectoriales de su ficha, a escala
    // dentro del 1,9 %, por la diagonal a 45° de la esquina: de 0,724 a
    // 0,784 m. Basta con 0,2902 m para que su diámetro, leído en el centro de
    // la huella, quepa en el anillo legal.
    (
        "ficha-bus-irizar-ie-tram-12",
        0.79,
        "contorno vectorial del bus y sus esquinas delanteras",
    ),
    // Su ancho de corona BOKraft, con el frente guiado sobre 12,50 m:
    // 0,3820 m.
    (
        "ficha-bus-mercedes-benz-citaro-k",
        0.39,
        "«Ring width BOKraft [mm]» 4,652",
    ),
    // Medidos en la planta de asientos vectorial de la p. 3 de sus fichas
    // británicas, por la diagonal a 45° de la esquina, con el ancho como
    // escala: 0,575 m en los Enviro400EV, de 0,507 a 0,514 m en el Enviro400
    // y 0,379 m en los Enviro200.
    (
        "ficha-bus-alexander-dennis-enviro400ev-londres",
        0.58,
        "«Sample seating layout»",
    ),
    (
        "ficha-bus-alexander-dennis-enviro400ev",
        0.58,
        "«Sample seating layout»",
    ),
    (
        "ficha-bus-alexander-dennis-enviro400-115",
        0.52,
        "«Sample seating layout»",
    ),
    (
        "ficha-bus-alexander-dennis-enviro200-108",
        0.38,
        "«Sample seating layout»",
    ),
    (
        "ficha-bus-alexander-dennis-enviro200-89",
        0.38,
        "«Sample seating layout»",
    ),
    // Medidos en las plantas de asientos de sus fichas, por la diagonal a 45°
    // de la esquina: la imagen de la del Citymood 10, de 0,465 a 0,485 m, y
    // el dibujo vectorial del Citymood 12 en el folleto de Karsan, 0,451 m.
    // El 12e y el 18 tienen el frente del 12 y toman su ρ, mayor que el que
    // dan las imágenes de sus fichas (de 0,430 a 0,439 m y 0,427 m).
    (
        "ficha-bus-menarini-citymood-10",
        0.49,
        "«DIESEL: 23 POSTI A SEDERE - 2 PORTE»",
    ),
    (
        "ficha-bus-menarini-citymood-12",
        0.46,
        "«Diesel: 21 Fixed + 2 Foldable Seats»",
    ),
    (
        "ficha-bus-menarini-citymood-12e",
        0.46,
        "«Diesel: 21 Fixed + 2 Foldable Seats»",
    ),
    (
        "ficha-bus-menarini-citymood-18",
        0.46,
        "«Diesel: 21 Fixed + 2 Foldable Seats»",
    ),
];

/// ρ del vehículo `id`, o 0 (la esquina viva) si no está en `FRONT_CORNERS`.
pub fn front_corner(id: &str) -> f64 {
    FRONT_CORNERS
        .iter()
        .find(|corner| corner.0 == id)
        .map_or(0.0, |corner| corner.1)
}

/// Distancia a `centre` del punto de `unit`, en `pose`, más lejano de él, con
/// sus dos esquinas delanteras redondeadas en arcos de radio `rho`; con
/// `rho` = 0, la de su contorno de cálculo (`unit_outline`). Es exacta: el
/// punto de un arco más lejano de `centre` está en la recta que va de
/// `centre` al centro del arco, si esa recta sale por el arco, y si no es uno
/// de sus dos extremos.
pub fn farthest(unit: &Unit, pose: &UnitPose, rho: f64, centre: (f64, f64)) -> f64 {
    let from = |p: (f64, f64)| (p.0 - centre.0).hypot(p.1 - centre.1);
    if rho == 0.0 {
        return unit_outline(unit, pose)
            .into_iter()
            .map(from)
            .fold(0.0, f64::max);
    }
    let half = unit.width / 2.0;
    assert!(
        unit.body.is_empty() && unit.corner_chamfer == 0.0 && rho > 0.0 && rho < half,
        "un frente redondeado va en una planta rectangular de esquinas vivas, con 0 < ρ < {half} m"
    );
    let front = unit.rear_axle.position;
    let rear = front - unit.length;
    let (sin, cos) = pose.heading.sin_cos();
    let mut out = from(pose.world_point(rear, half)).max(from(pose.world_point(rear, -half)));
    for side in [1.0, -1.0] {
        // El centro del arco y las direcciones de sus dos extremos: hacia el
        // frente y hacia el costado.
        let arc = pose.world_point(front - rho, side * (half - rho));
        let ahead = (cos, sin);
        let out_side = (-sin * side, cos * side);
        let (dx, dy) = (arc.0 - centre.0, arc.1 - centre.1);
        let along = |d: (f64, f64)| dx * d.0 + dy * d.1;
        out = out.max(if along(ahead) >= 0.0 && along(out_side) >= 0.0 {
            dx.hypot(dy) + rho
        } else {
            from((arc.0 + rho * ahead.0, arc.1 + rho * ahead.1))
                .max(from((arc.0 + rho * out_side.0, arc.1 + rho * out_side.1)))
        });
    }
    out
}
