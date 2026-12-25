//! Camiones mineros rígidos (Caterpillar 777, Caterpillar 798 AC).
//!
//! Genera la geometría 3D completa de la máquina: chasis pesado, parachoques
//! con defensas y faros, parrilla del radiador, escalera diagonal de acceso y
//! pasarela con barandas perimetrales, cabina ROPS/FOPS a un costado con
//! vidrios y sellos, visera protectora (canopy) sobre la cabina que alcanza la
//! altura máxima y el frente del vehículo, tolva con piso en V (Dual Slope),
//! costillas externas de refuerzo, cilindros hidráulicos de levante telescópicos,
//! estanques de combustible e hidráulico, y ruedas mineras de gran diámetro.

use super::{geom::bind_plan_at, spec::Spec, Builder, Ctx, Hub, Point3, WheelPaints};

#[derive(Clone, Copy)]
struct MineroColors {
    paint: [u8; 3],
    trim: [u8; 3],
    glass: [u8; 3],
    chrome: [u8; 3],
    headlamp: [u8; 3],
    taillamp: [u8; 3],
}

/// Construye el modelo 3D de un camión minero.
pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = if let Some(s) = spec {
        MineroColors {
            paint: s.colors.paint,
            trim: s.colors.trim,
            glass: s.colors.glass,
            chrome: s.colors.chrome,
            headlamp: s.colors.headlamp,
            taillamp: s.colors.taillamp,
        }
    } else {
        MineroColors {
            paint: [234, 185, 70],     // Amarillo Caterpillar suavizado
            trim: [62, 65, 70],        // Gris carbón oscuro
            glass: [172, 194, 210],    // Vidrio azulado claro
            chrome: [218, 222, 226],   // Cromo / plata
            headlamp: [240, 244, 248], // Focos delanteros
            taillamp: [204, 60, 60],   // Focos traseros
        }
    };

    let paints = WheelPaints {
        tyre: colors.trim,
        rim: colors.paint,
    };

    // Vinculación exacta con los contornos cerrados de la planta (Role::Body).
    // Esto asegura que cada punto (x, y) de la planta tenga un vértice en la malla 3D,
    // satisfaciendo la prueba de completitud geométrica de la planta.
    bind_plan_at(b, c, colors.paint, 2.05);

    // Selección del modelo según el vehículo
    if c.id == "ficha-minero-cat-798-ac" {
        build_cat_798_ac(b, c, colors);
    } else {
        // Por omisión o Cat 777 (05)
        build_cat_777_05(b, c, colors);
    }

    (Hub::Steel, paints)
}

/// Altura del fondo exterior de la tolva en función de x (perfil longitudinal).
/// Tiene una pendiente descendente hacia adelante de 10° desde el cabecero (x = 2.85 m)
/// hasta el vientre sobre el bastidor (x = 6.60 m), y una cola de pato (ducktail)
/// ascendente de 18° hacia el labio de vertido trasero (x = 10.004 m).
fn body_z_bot(x: f64) -> f64 {
    if x <= 2.85 {
        2.75
    } else if x <= 6.60 {
        let t = (x - 2.85) / (6.60 - 2.85);
        2.75 - t * (2.75 - 2.05)
    } else {
        let t = (x - 6.60) / (10.004 - 6.60);
        2.05 + t * (3.15 - 2.05)
    }
}

/// Altura del riel superior de los costados de la tolva.
/// Desciende suavemente desde x = 2.85 m (4.75 m) hacia el extremo trasero (4.38 m, altura de carga).
fn body_z_top(x: f64) -> f64 {
    if x <= 2.85 {
        4.75
    } else {
        let t = (x - 2.85) / (10.004 - 2.85);
        4.75 - t * (4.75 - 4.38)
    }
}

/// Modelo 3D detallado del Caterpillar 777 (05) con tolva Dual Slope.
fn build_cat_777_05(b: &mut Builder, c: &Ctx, colors: MineroColors) {
    let MineroColors {
        paint,
        trim,
        glass,
        chrome,
        headlamp,
        taillamp,
    } = colors;
    let l = c.l; // 10.004 m
    let h = c.h; // 5.177 m
    let half = c.half(); // 3.2725 m

    // =========================================================================
    // 1. CHASIS Y VIGAS LONGITUDINALES
    // =========================================================================
    // Largueros del bastidor principal en sección cajón
    b.cuboid(trim, [0.55, 8.40], [0.55, 0.78], [0.75, 1.65]);
    b.cuboid(trim, [0.55, 8.40], [-0.78, -0.55], [0.75, 1.65]);

    // Travesaños del chasis
    b.cuboid(trim, [0.75, 1.05], [-0.55, 0.55], [0.80, 1.24]); // Delantero
    b.cuboid(trim, [2.25, 2.50], [-0.55, 0.55], [0.90, 1.45]); // Eje delantero
    b.cuboid(trim, [4.15, 4.45], [-0.55, 0.55], [0.85, 1.55]); // Soporte cilindros
    b.cuboid(trim, [6.80, 7.15], [-0.55, 0.55], [0.95, 1.55]); // Eje trasero
    b.cuboid(trim, [7.75, 8.05], [-0.55, 0.55], [1.10, 1.65]); // Pivote tolva

    // Eje delantero y puntales de suspensión oleoneumática
    b.cylinder_z(chrome, (2.389, 1.60), [0.70, 1.25], 0.14, 12);
    b.cylinder_z(paint, (2.389, 1.60), [1.25, 1.85], 0.18, 12);
    b.cylinder_z(chrome, (2.389, -1.60), [0.70, 1.25], 0.14, 12);
    b.cylinder_z(paint, (2.389, -1.60), [1.25, 1.85], 0.18, 12);

    // Barra estabilizadora y de dirección delantera
    b.cuboid(trim, [2.30, 2.45], [-1.60, 1.60], [0.68, 0.78]);

    // Tubo del eje trasero y diferencial central
    b.cuboid(trim, [6.75, 7.15], [-1.45, 1.45], [1.15, 1.55]);
    b.cuboid(trim, [6.60, 7.30], [-0.45, 0.45], [0.95, 1.65]);

    // Expulsores de rocas entre los neumáticos gemelos traseros
    b.cuboid(trim, [6.95, 8.45], [2.12, 2.24], [1.30, 1.42]);
    b.cuboid(trim, [6.95, 8.45], [-2.24, -2.12], [1.30, 1.42]);

    // =========================================================================
    // 2. PARACHOQUES DELANTERO, DEFENSAS Y PARRILLA DEL RADIADOR
    // =========================================================================
    // Parachoques pesado central
    b.cuboid(paint, [0.45, 0.85], [-1.85, 1.85], [0.45, 1.25]);
    // Plancha de protección inferior en cuña
    b.cuboid(trim, [0.45, 0.85], [-1.65, 1.65], [0.38, 0.45]);

    // Alas exteriores del parachoques con chaflán hacia atrás
    b.cuboid(paint, [0.55, 0.95], [1.85, 2.45], [0.52, 1.25]);
    b.cuboid(paint, [0.55, 0.95], [-2.45, -1.85], [0.52, 1.25]);

    // Ojales de remolque en el frente del parachoques
    b.cuboid(trim, [0.35, 0.45], [0.75, 0.85], [0.65, 0.95]);
    b.cuboid(trim, [0.35, 0.45], [-0.85, -0.75], [0.65, 0.95]);

    // Ópticas delanteras dobles y señalizadores
    b.cuboid(headlamp, [0.44, 0.46], [1.95, 2.35], [0.75, 0.98]);
    b.cuboid(headlamp, [0.44, 0.46], [-2.35, -1.95], [0.75, 0.98]);
    b.cuboid([224, 130, 36], [0.44, 0.46], [2.37, 2.43], [0.75, 0.98]);
    b.cuboid([224, 130, 36], [0.44, 0.46], [-2.43, -2.37], [0.75, 0.98]);

    // Marco del radiador frontal
    b.cuboid(paint, [0.85, 1.35], [-1.45, 1.45], [1.25, 2.48]);
    // Parrilla empotrada oscura
    b.cuboid(trim, [0.83, 0.86], [-1.20, 1.20], [1.35, 2.45]);
    // Aletas horizontales de la parrilla
    for k in 1..=4 {
        let z_slot = 1.35 + 0.22 * k as f64;
        b.cuboid(
            chrome,
            [0.81, 0.84],
            [-1.15, 1.15],
            [z_slot - 0.02, z_slot + 0.02],
        );
    }

    // =========================================================================
    // 3. ESCALERA DIAGONAL DE ACCESO Y PLATAFORMA (CATWALK)
    // =========================================================================
    // Plataforma superior (catwalk) a z = 2.55 m
    // Costado derecho y frente de la cabina
    b.cuboid(trim, [0.85, 2.80], [-2.50, 0.55], [2.48, 2.55]);
    b.cuboid(trim, [0.85, 1.35], [0.55, 2.55], [2.48, 2.55]);

    // Peldaños de la escalera diagonal frontal derecha
    let steps = 5;
    for i in 0..steps {
        let t = i as f64 / (steps - 1) as f64;
        let x_st = 0.65 + t * (1.15 - 0.65);
        let y_st = -2.15 + t * (-0.75 - -2.15);
        let z_st = 0.85 + t * (2.40 - 0.85);
        // Huella del peldaño
        b.cuboid(
            trim,
            [x_st - 0.09, x_st + 0.12],
            [y_st - 0.26, y_st + 0.26],
            [z_st - 0.03, z_st],
        );
        b.cuboid(
            chrome,
            [x_st - 0.12, x_st - 0.09],
            [y_st - 0.26, y_st + 0.26],
            [z_st - 0.03, z_st],
        );
    }
    // Zancas laterales de la escalera
    b.cuboid(trim, [0.54, 1.25], [-2.46, -2.35], [0.85, 2.48]);
    b.cuboid(trim, [0.54, 1.25], [-0.60, -0.50], [0.85, 2.48]);

    // Pasamanos de la escalera diagonal
    build_stair_rail(b, [0.65, -2.40, 1.85], [1.20, -0.75, 3.55], trim);

    // Barandas de seguridad perimetrales de la plataforma superior (z = 2.55 a 3.65 m)
    // Lado derecho longitudinal
    build_railing_segment(b, [0.85, -2.50], [2.80, -2.50], 2.55, 3.65, trim, 3);
    // Frente derecho transversal
    build_railing_segment(b, [0.85, -2.50], [0.85, -0.65], 2.55, 3.65, trim, 2);
    // Frente izquierdo transversal
    build_railing_segment(b, [0.85, 0.55], [0.85, 2.55], 2.55, 3.65, trim, 2);
    // Lado izquierdo delantero
    build_railing_segment(b, [0.85, 2.55], [1.35, 2.55], 2.55, 3.65, trim, 1);

    // =========================================================================
    // 4. CABINA ROPS/FOPS DEL OPERADOR (COSTADO IZQUIERDO)
    // =========================================================================
    let cab_x0 = 1.35;
    let cab_x1 = 2.65; // Deja espacio de separación con la tolva
    let cab_y0 = 0.55;
    let cab_y1 = 2.55;
    let cab_z0 = 2.55;
    let cab_z1 = 4.73; // Altura ROPS de catálogo (4.730 m)

    // Base de la cabina y estructura ROPS
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z0, cab_z0 + 0.65],
    );
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z1 - 0.18, cab_z1],
    );

    // Pilares de la cabina
    b.cuboid(
        paint,
        [cab_x0, cab_x0 + 0.16],
        [cab_y0, cab_y0 + 0.14],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );
    b.cuboid(
        paint,
        [cab_x0, cab_x0 + 0.16],
        [cab_y1 - 0.14, cab_y1],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );
    b.cuboid(
        paint,
        [cab_x1 - 0.16, cab_x1],
        [cab_y0, cab_y0 + 0.14],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );
    b.cuboid(
        paint,
        [cab_x1 - 0.16, cab_x1],
        [cab_y1 - 0.14, cab_y1],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );

    // Pared trasera sólida de la cabina
    b.cuboid(
        paint,
        [cab_x1 - 0.08, cab_x1],
        [cab_y0 + 0.10, cab_y1 - 0.10],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );
    // Marco y vidrio trasero de la cabina
    b.cuboid(
        trim,
        [cab_x1 - 0.09, cab_x1 + 0.01],
        [cab_y0 + 0.35, cab_y1 - 0.35],
        [cab_z0 + 0.85, cab_z1 - 0.35],
    );
    b.cuboid(
        glass,
        [cab_x1 - 0.10, cab_x1 + 0.02],
        [cab_y0 + 0.40, cab_y1 - 0.40],
        [cab_z0 + 0.90, cab_z1 - 0.40],
    );

    // Pared lateral derecha de la cabina (hacia la pasarela)
    b.cuboid(
        paint,
        [cab_x0 + 0.14, cab_x1 - 0.14],
        [cab_y0, cab_y0 + 0.08],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );

    // Pared lateral izquierda de la cabina
    b.cuboid(
        paint,
        [cab_x0 + 0.14, cab_x1 - 0.14],
        [cab_y1 - 0.08, cab_y1],
        [cab_z0 + 0.65, cab_z1 - 0.18],
    );

    // Parabrisas delantero inclinado
    let ws_x0 = cab_x0 + 0.12;
    let ws_x1 = cab_x0 + 0.32;
    let ws_z0 = cab_z0 + 0.70;
    let ws_z1 = cab_z1 - 0.20;
    // Borde / burlete del parabrisas
    b.cuboid(
        trim,
        [ws_x0 - 0.03, ws_x1 + 0.03],
        [cab_y0 + 0.10, cab_y1 - 0.10],
        [ws_z0 - 0.03, ws_z1 + 0.03],
    );
    // Vidrio del parabrisas
    b.cuboid(
        glass,
        [ws_x0, ws_x1],
        [cab_y0 + 0.14, cab_y1 - 0.14],
        [ws_z0, ws_z1],
    );

    // Puerta y ventana lateral izquierda
    b.cuboid(
        trim,
        [cab_x0 + 0.35, cab_x1 - 0.40],
        [cab_y1 - 0.09, cab_y1 + 0.01],
        [cab_z0 + 0.72, cab_z1 - 0.22],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.40, cab_x1 - 0.45],
        [cab_y1 - 0.08, cab_y1 + 0.02],
        [cab_z0 + 0.76, cab_z1 - 0.26],
    );
    // Manilla de puerta
    b.cuboid(
        trim,
        [cab_x1 - 0.32, cab_x1 - 0.24],
        [cab_y1, cab_y1 + 0.04],
        [cab_z0 + 0.85, cab_z0 + 0.92],
    );

    // Ventana lateral trasera izquierda (custodia)
    b.cuboid(
        glass,
        [cab_x1 - 0.38, cab_x1 - 0.18],
        [cab_y1 - 0.08, cab_y1 + 0.02],
        [cab_z0 + 0.85, cab_z1 - 0.26],
    );

    // Ventana lateral derecha (hacia la pasarela)
    b.cuboid(
        trim,
        [cab_x0 + 0.32, cab_x1 - 0.22],
        [cab_y0 - 0.02, cab_y0 + 0.09],
        [cab_z0 + 0.73, cab_z1 - 0.23],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.35, cab_x1 - 0.25],
        [cab_y0 - 0.03, cab_y0 + 0.08],
        [cab_z0 + 0.76, cab_z1 - 0.26],
    );

    // Climatizador sobre el techo de la cabina
    b.cuboid(
        trim,
        [cab_x0 + 0.50, cab_x1 - 0.25],
        [cab_y0 + 0.30, cab_y1 - 0.30],
        [cab_z1, cab_z1 + 0.18],
    );

    // Espejos retrovisores
    // Espejo izquierdo en soporte hacia afuera
    b.cuboid(
        trim,
        [cab_x0 + 0.05, cab_x0 + 0.25],
        [cab_y1 + 0.15, cab_y1 + 0.28],
        [3.60, 4.25],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.24, cab_x0 + 0.26],
        [cab_y1 + 0.17, cab_y1 + 0.26],
        [3.65, 4.20],
    );
    b.cuboid(
        trim,
        [cab_x0 + 0.10, cab_x0 + 0.16],
        [cab_y1, cab_y1 + 0.15],
        [3.70, 3.75],
    );
    b.cuboid(
        trim,
        [cab_x0 + 0.10, cab_x0 + 0.16],
        [cab_y1, cab_y1 + 0.15],
        [4.15, 4.20],
    );

    // Espejo derecho sobre poste delantero
    b.cuboid(trim, [0.80, 0.95], [-2.60, -2.48], [3.35, 3.85]);
    b.cuboid(glass, [0.94, 0.96], [-2.58, -2.50], [3.40, 3.80]);

    // =========================================================================
    // 5. VISERA PROTECTORA (CANOPY) - TOCA EL FRENTE (x=0) Y LA ALTURA (z=h)
    // =========================================================================
    // La visera forma una sola pieza estructural con la tolva.
    // Avanza desde la pared frontal de la tolva (x = 2.85) hasta el frente del camión (x = 0.0).
    // Su punto superior toca exactamente z = h = 5.177 m.
    let can_top = h;
    let can_shelf = h - 0.22;

    // Placa superior del canopy que llega hasta x = 0.0 y a los costados y = +-half
    b.cuboid(
        paint,
        [0.0, 0.45],
        [-half * 0.88, half * 0.88],
        [can_shelf, can_top],
    );
    b.cuboid(paint, [0.45, 2.85], [-half, half], [can_shelf, can_top]);

    // Deflectores laterales inclinados del canopy para desviar piedras
    b.cuboid(
        paint,
        [0.35, 2.85],
        [half - 0.20, half],
        [can_shelf - 0.40, can_shelf],
    );
    b.cuboid(
        paint,
        [0.35, 2.85],
        [-half, -half + 0.20],
        [can_shelf - 0.40, can_shelf],
    );

    // Costillas longitudinales de soporte debajo de la visera
    b.cuboid(
        paint,
        [0.20, 2.85],
        [1.50, 1.65],
        [can_shelf - 0.25, can_shelf],
    );
    b.cuboid(
        paint,
        [0.20, 2.85],
        [-0.08, 0.08],
        [can_shelf - 0.25, can_shelf],
    );
    b.cuboid(
        paint,
        [0.20, 2.85],
        [-1.65, -1.50],
        [can_shelf - 0.25, can_shelf],
    );

    // =========================================================================
    // 6. TOLVA MINERA DUAL SLOPE CON PENDIENTE LONGITUDINAL REAL (10° / 18°)
    // =========================================================================
    let body_x0 = 2.85;
    let body_x1 = l; // 10.004 m
    let body_half = 2.762; // Ancho exterior 5.524 m

    // Cabecero / mamparo frontal de la tolva (caja estructural sólida de doble cara)
    let zb_front = body_z_bot(body_x0);
    b.cuboid(
        paint,
        [body_x0 - 0.12, body_x0],
        [-body_half, body_half],
        [zb_front, can_top],
    );
    // Costillas verticales de refuerzo en la cara frontal del cabecero
    b.cuboid(
        paint,
        [body_x0 - 0.24, body_x0 - 0.12],
        [-1.65, -1.45],
        [zb_front + 0.15, can_shelf],
    );
    b.cuboid(
        paint,
        [body_x0 - 0.24, body_x0 - 0.12],
        [-0.10, 0.10],
        [zb_front + 0.15, can_shelf],
    );
    b.cuboid(
        paint,
        [body_x0 - 0.24, body_x0 - 0.12],
        [1.45, 1.65],
        [zb_front + 0.15, can_shelf],
    );

    // Estaciones a lo largo de la tolva que siguen la pendiente
    let xs = [2.85, 3.45, 4.35, 5.30, 6.25, 7.20, 8.25, 9.30, 10.004];

    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (zb0, zb1) = (body_z_bot(x0), body_z_bot(x1));
        let (zt0, zt1) = (body_z_top(x0), body_z_top(x1));

        // 1. Paredes exteriores de los costados (normales hacia fuera, +y en izq, -y en der)
        // Costado izquierdo (+y)
        b.face(
            paint,
            [
                [x0, body_half, zt0],
                [x1, body_half, zt1],
                [x1, body_half, zb1],
                [x0, body_half, zb0],
            ],
        );
        // Costado derecho (-y)
        b.face(
            paint,
            [
                [x0, -body_half, zb0],
                [x1, -body_half, zb1],
                [x1, -body_half, zt1],
                [x0, -body_half, zt0],
            ],
        );

        // 2. Rieles superiores reforzados (cajón superior de protección)
        let rail_w = 0.28;
        // Riel izquierdo
        b.face(
            paint,
            [
                [x0, body_half - rail_w, zt0],
                [x1, body_half - rail_w, zt1],
                [x1, body_half, zt1],
                [x0, body_half, zt0],
            ],
        );
        b.face(
            paint,
            [
                [x0, body_half - rail_w, zt0 - 0.15],
                [x1, body_half - rail_w, zt1 - 0.15],
                [x1, body_half - rail_w, zt1],
                [x0, body_half - rail_w, zt0],
            ],
        );
        // Riel derecho
        b.face(
            paint,
            [
                [x0, -body_half, zt0],
                [x1, -body_half, zt1],
                [x1, -body_half + rail_w, zt1],
                [x0, -body_half + rail_w, zt0],
            ],
        );
        b.face(
            paint,
            [
                [x0, -body_half + rail_w, zt0],
                [x1, -body_half + rail_w, zt1],
                [x1, -body_half + rail_w, zt1 - 0.15],
                [x0, -body_half + rail_w, zt0 - 0.15],
            ],
        );

        // 3. Larguero inferior de apoyo (bolster) que recorre la pendiente inferior
        let bol_w = 0.32;
        b.face(
            paint,
            [
                [x0, body_half, zb0],
                [x1, body_half, zb1],
                [x1, body_half - bol_w, zb1],
                [x0, body_half - bol_w, zb0],
            ],
        );
        b.face(
            paint,
            [
                [x0, -body_half + bol_w, zb0],
                [x1, -body_half + bol_w, zb1],
                [x1, -body_half, zb1],
                [x0, -body_half, zb0],
            ],
        );

        // 4. Plancha inferior del fondo de la tolva (vientre y cola de pato)
        b.face(
            paint,
            [
                [x0, body_half - bol_w, zb0],
                [x1, body_half - bol_w, zb1],
                [x1, -body_half + bol_w, zb1],
                [x0, -body_half + bol_w, zb0],
            ],
        );

        // 5. Piso interior de carga en V (Dual Slope):
        // En el eje (y=0) es más bajo, subiendo hacia los costados en V de 8°
        let (zc0, zc1) = (zb0 + 0.18, zb1 + 0.18);
        let (zs0, zs1) = (zc0 + 0.22, zc1 + 0.22);
        let floor_w = 2.45;

        // Panel izquierdo en V del piso
        b.face(
            paint,
            [
                [x0, 0.0, zc0],
                [x1, 0.0, zc1],
                [x1, floor_w, zs1],
                [x0, floor_w, zs0],
            ],
        );
        // Panel derecho en V del piso
        b.face(
            paint,
            [
                [x0, -floor_w, zs0],
                [x1, -floor_w, zs1],
                [x1, 0.0, zc1],
                [x0, 0.0, zc0],
            ],
        );

        // Paredes interiores abocinadas hacia los rieles superiores
        b.face(
            paint,
            [
                [x0, floor_w, zs0],
                [x1, floor_w, zs1],
                [x1, body_half - rail_w, zt1 - 0.15],
                [x0, body_half - rail_w, zt0 - 0.15],
            ],
        );
        b.face(
            paint,
            [
                [x0, -(body_half - rail_w), zt0 - 0.15],
                [x1, -(body_half - rail_w), zt1 - 0.15],
                [x1, -floor_w, zs1],
                [x0, -floor_w, zs0],
            ],
        );
    }

    // Cierre posterior del vertedero / cola de pato en x = body_x1
    let zb_tail = body_z_bot(body_x1);
    let zc_tail = zb_tail + 0.18;
    let zs_tail = zc_tail + 0.22;
    b.face(
        paint,
        [
            [body_x1, -body_half, zb_tail],
            [body_x1, body_half, zb_tail],
            [body_x1, 2.45, zs_tail],
            [body_x1, -2.45, zs_tail],
        ],
    );

    // Costillas verticales de refuerzo exterior (cada una empieza en la pendiente zb(rx) y termina en zt(rx))
    let ribs = [3.45, 4.35, 5.30, 6.25, 7.20, 8.25, 9.30];
    for &rx in &ribs {
        let z_bot = body_z_bot(rx);
        let z_top = body_z_top(rx);
        // Costilla lado izquierdo (+y)
        b.cuboid(
            paint,
            [rx - 0.11, rx + 0.11],
            [body_half, body_half + 0.15],
            [z_bot, z_top - 0.05],
        );
        // Costilla lado derecho (-y)
        b.cuboid(
            paint,
            [rx - 0.11, rx + 0.11],
            [-body_half - 0.15, -body_half],
            [z_bot, z_top - 0.05],
        );
    }

    // Guardabarros y faldones traseros bajo la tolva inclinada
    let flap_x = 8.35;
    let flap_z = body_z_bot(flap_x);
    b.cuboid(
        trim,
        [flap_x - 0.05, flap_x + 0.05],
        [1.60, 2.65],
        [0.65, flap_z],
    );
    b.cuboid(
        trim,
        [flap_x - 0.05, flap_x + 0.05],
        [-2.65, -1.60],
        [0.65, flap_z],
    );

    // Ópticas traseras en el travesaño del bastidor
    b.cuboid(taillamp, [8.38, 8.42], [0.95, 1.25], [1.15, 1.35]);
    b.cuboid(taillamp, [8.38, 8.42], [-1.25, -0.95], [1.15, 1.35]);
    b.cuboid([240, 244, 248], [8.38, 8.42], [1.30, 1.45], [1.15, 1.35]); // Focos de retroceso
    b.cuboid([240, 244, 248], [8.38, 8.42], [-1.45, -1.30], [1.15, 1.35]);

    // =========================================================================
    // 7. CILINDROS HIDRÁULICOS DE LEVANTE (DOBLE EFECTO TELESCÓPICO)
    // =========================================================================
    let cyl_x = 4.25;
    let cyl_z_body = body_z_bot(cyl_x);
    // Cilindro izquierdo
    b.cylinder_z(trim, (cyl_x, 1.15), [1.20, 1.85], 0.17, 14);
    b.cylinder_z(chrome, (cyl_x, 1.15), [1.85, cyl_z_body + 0.02], 0.12, 14);
    b.cuboid(
        paint,
        [cyl_x - 0.15, cyl_x + 0.15],
        [1.02, 1.28],
        [cyl_z_body - 0.04, cyl_z_body + 0.10],
    ); // Horquilla superior

    // Cilindro derecho
    b.cylinder_z(trim, (cyl_x, -1.15), [1.20, 1.85], 0.17, 14);
    b.cylinder_z(chrome, (cyl_x, -1.15), [1.85, cyl_z_body + 0.02], 0.12, 14);
    b.cuboid(
        paint,
        [cyl_x - 0.15, cyl_x + 0.15],
        [-1.28, -1.02],
        [cyl_z_body - 0.04, cyl_z_body + 0.10],
    );

    // =========================================================================
    // 8. ESTANQUES Y EQUIPOS AUXILIARES
    // =========================================================================
    // Estanque cilíndrico de combustible (costado derecho, entre ruedas)
    b.cylinder_x(paint, [3.30, 5.20], (-1.85, 1.45), (0.48, 0.48), 16);
    // Abrazaderas del estanque
    b.cuboid(trim, [3.60, 3.72], [-2.35, -1.35], [0.92, 1.98]);
    b.cuboid(trim, [4.80, 4.92], [-2.35, -1.35], [0.92, 1.98]);
    // Tapa de llenado
    b.cylinder_z(chrome, (3.50, -1.85), [1.93, 2.05], 0.08, 10);

    // Estanque hidráulico y acumuladores (costado izquierdo, entre ruedas)
    b.cuboid(paint, [3.30, 4.65], [1.45, 2.35], [0.95, 1.95]);
    b.cuboid(trim, [3.45, 4.50], [1.43, 1.46], [1.10, 1.80]); // Mirilla e indicador de nivel
    b.cylinder_z(trim, (4.90, 1.85), [1.05, 1.85], 0.14, 12); // Botellón de freno

    // Silenciador de escape vertical detrás de la cabina
    b.cylinder_z(chrome, (2.68, 0.35), [2.55, 4.25], 0.14, 14);
    b.cylinder_z(trim, (2.68, 0.35), [4.25, 4.55], 0.11, 12); // Cola de escape
}

/// Construye baranda de protección con postes intermedios y pasamanos horizontal
fn build_railing_segment(
    b: &mut Builder,
    from: [f64; 2],
    to: [f64; 2],
    z_floor: f64,
    z_top: f64,
    color: [u8; 3],
    posts: usize,
) {
    let r_tube = 0.025;
    // Postes verticales
    for i in 0..=posts {
        let t = i as f64 / posts as f64;
        let x = from[0] + t * (to[0] - from[0]);
        let y = from[1] + t * (to[1] - from[1]);
        b.cuboid(
            color,
            [x - r_tube, x + r_tube],
            [y - r_tube, y + r_tube],
            [z_floor, z_top],
        );
    }
    // Pasamanos superior
    let z_mid = z_floor + (z_top - z_floor) * 0.52;
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let len = (dx * dx + dy * dy).sqrt();
    if len > 0.01 {
        let (x0, x1) = (from[0].min(to[0]) - r_tube, from[0].max(to[0]) + r_tube);
        let (y0, y1) = (from[1].min(to[1]) - r_tube, from[1].max(to[1]) + r_tube);
        b.cuboid(color, [x0, x1], [y0, y1], [z_top - 0.04, z_top]);
        b.cuboid(color, [x0, x1], [y0, y1], [z_mid - 0.03, z_mid + 0.01]);
    }
}

/// Construye pasamanos inclinado de la escalera
fn build_stair_rail(b: &mut Builder, from: Point3, to: Point3, color: [u8; 3]) {
    let r = 0.025;
    let posts = 3;
    for i in 0..=posts {
        let t = i as f64 / posts as f64;
        let p = [
            from[0] + t * (to[0] - from[0]),
            from[1] + t * (to[1] - from[1]),
            from[2] + t * (to[2] - from[2]),
        ];
        b.cuboid(
            color,
            [p[0] - r, p[0] + r],
            [p[1] - r, p[1] + r],
            [p[2] - 0.65, p[2]],
        );
    }
    let (x0, x1) = (from[0].min(to[0]) - r, from[0].max(to[0]) + r);
    let (y0, y1) = (from[1].min(to[1]) - r, from[1].max(to[1]) + r);
    b.cuboid(
        color,
        [x0, x1],
        [y0, y1],
        [from[2].min(to[2]), from[2].max(to[2])],
    );
}

// =============================================================================
// CATERPILLAR 798 AC (ULTRA-CLASS ELECTRIC DRIVE MINING TRUCK)
// =============================================================================

fn cat_798_body_z_bot(x: f64) -> f64 {
    if x <= 8.50 {
        let t = (x - 4.80) / (8.50 - 4.80);
        4.10 - t * 0.90 // 4.10 m desciende a 3.20 m (vientre sobre chasis)
    } else {
        let t = (x - 8.50) / (15.679 - 8.50);
        3.20 + t * 1.50 // 3.20 m asciende a 4.70 m en el labio de descarga
    }
}

fn cat_798_body_z_top(x: f64) -> f64 {
    let t = (x - 4.80) / (15.679 - 4.80);
    7.35 - t * 0.65 // 7.35 m desciende suavemente a 6.70 m en la popa
}

/// Modelo 3D detallado del Caterpillar 798 AC (camión minero de accionamiento eléctrico de 410 t).
fn build_cat_798_ac(b: &mut Builder, c: &Ctx, colors: MineroColors) {
    let MineroColors {
        paint,
        trim,
        glass,
        chrome,
        headlamp,
        taillamp,
    } = colors;
    let l = c.l; // 15.679 m
    let h = c.h; // 7.928 m
    let half = c.half(); // 5.0515 m (semiancho con deflectores de roca)

    // =========================================================================
    // 1. CHASIS Y BASTIDOR PRINCIPAL (ESTRUCTURA CAJÓN ULTRA-CLASS)
    // =========================================================================
    // Largueros principales del bastidor
    b.cuboid(trim, [1.10, 13.80], [0.85, 1.25], [1.15, 2.65]);
    b.cuboid(trim, [1.10, 13.80], [-1.25, -0.85], [1.15, 2.65]);
    // Travesaños tubulares y cajones de refuerzo
    b.cuboid(trim, [1.20, 1.65], [-1.25, 1.25], [1.25, 2.50]); // Frontal
    b.cuboid(trim, [6.80, 7.50], [-1.25, 1.25], [1.50, 2.45]); // Central / soporte levante
    b.cuboid(trim, [10.40, 11.20], [-1.25, 1.25], [1.60, 2.60]); // Sobre eje trasero
    b.cuboid(trim, [13.20, 13.80], [-1.25, 1.25], [2.40, 3.40]); // Soporte pivotes tolva

    // Eje delantero (x = 4.107 m)
    let x_front = 4.107;
    b.cuboid(
        trim,
        [x_front - 0.40, x_front + 0.40],
        [-3.10, 3.10],
        [1.60, 2.35],
    );
    // Puntales de suspensión delantera hidroneumática
    b.cylinder_z(chrome, (x_front, 2.45), [1.70, 3.20], 0.28, 14);
    b.cylinder_z(chrome, (x_front, -2.45), [1.70, 3.20], 0.28, 14);

    // Eje trasero y puente motriz eléctrico AC (x = 10.781 m)
    let x_rear = 10.781;
    // Carcasa central de motores de tracción eléctrica y diferencial
    b.cuboid(
        trim,
        [x_rear - 0.90, x_rear + 0.90],
        [-1.90, 1.90],
        [1.30, 2.80],
    );
    b.cylinder_x(
        trim,
        [x_rear - 0.80, x_rear + 0.80],
        (0.0, 2.01),
        (0.75, 0.75),
        14,
    );
    // Mangones del eje trasero hacia las ruedas dobles
    b.cuboid(
        trim,
        [x_rear - 0.50, x_rear + 0.50],
        [-4.20, 4.20],
        [1.65, 2.40],
    );

    // =========================================================================
    // 2. PARACHOQUES DELANTERO, FOCOS Y ESCALERA VERTICAL
    // =========================================================================
    // Parachoques pesado frontal en acero
    b.cuboid(paint, [1.05, 1.65], [-4.55, 4.55], [1.10, 1.95]);
    // Faldón inferior de protección contra piedras
    b.cuboid(trim, [1.15, 1.55], [-4.20, 4.20], [0.75, 1.10]);

    // Ojales de remolque pesados en el parachoques
    b.cuboid(trim, [0.85, 1.05], [0.20, 0.45], [1.25, 1.80]);
    b.cuboid(trim, [0.85, 1.05], [-0.45, -0.20], [1.25, 1.80]);

    // Cajas de focos frontales en las alas del parachoques
    // Focos izquierdos
    b.cuboid(paint, [1.00, 1.55], [3.40, 4.45], [1.95, 2.55]);
    b.cuboid(headlamp, [0.98, 1.02], [3.55, 3.85], [2.10, 2.40]);
    b.cuboid(headlamp, [0.98, 1.02], [4.00, 4.30], [2.10, 2.40]);
    b.cuboid([224, 130, 36], [0.98, 1.02], [3.55, 4.30], [2.00, 2.08]); // Señalizador ámbar
                                                                        // Focos derechos
    b.cuboid(paint, [1.00, 1.55], [-4.45, -3.40], [1.95, 2.55]);
    b.cuboid(headlamp, [0.98, 1.02], [-3.85, -3.55], [2.10, 2.40]);
    b.cuboid(headlamp, [0.98, 1.02], [-4.30, -4.00], [2.10, 2.40]);
    b.cuboid([224, 130, 36], [0.98, 1.02], [-4.30, -3.55], [2.00, 2.08]);

    // Escalera vertical de abordaje al frente (lado derecho)
    let esc_x = 1.02;
    let esc_y = -1.25;
    b.cuboid(
        trim,
        [esc_x - 0.03, esc_x + 0.03],
        [esc_y - 0.22, esc_y - 0.18],
        [0.45, 1.95],
    );
    b.cuboid(
        trim,
        [esc_x - 0.03, esc_x + 0.03],
        [esc_y + 0.18, esc_y + 0.22],
        [0.45, 1.95],
    );
    for k in 0..5 {
        let zk = 0.55 + k as f64 * 0.28;
        b.cuboid(
            chrome,
            [esc_x - 0.04, esc_x + 0.04],
            [esc_y - 0.20, esc_y + 0.20],
            [zk, zk + 0.04],
        );
    }

    // =========================================================================
    // 3. MÓDULO DELANTERO: RADIADOR Y ESCALERA DIAGONAL TRANSVERSAL
    // =========================================================================
    // Carrocería frontal del radiador y vano motor
    b.cuboid(paint, [1.65, 3.80], [-2.35, 1.85], [1.95, 3.98]);
    // Parrilla delantera en malla oscura
    b.cuboid(trim, [1.60, 1.66], [-2.10, 1.60], [2.15, 3.95]);
    // Insignia Caterpillar / relieve central
    b.cuboid(chrome, [1.58, 1.63], [-0.55, 0.55], [3.00, 3.20]);

    // Escalera diagonal transversal cruzando el frente del radiador
    // Sube desde el parachoques derecho (y = -3.20, z = 1.95), con su primer
    // peldaño sobre él, hacia la pasarela (y = -1.00, z = 4.10)
    let steps_diag = 7;
    for i in 0..steps_diag {
        let t = i as f64 / (steps_diag - 1) as f64;
        let x_s = 1.35 + t * (2.10 - 1.35);
        let y_s = -3.20 + t * (-1.00 - -3.20);
        let z_s = 1.99 + t * (3.95 - 1.99);
        b.cuboid(
            trim,
            [x_s - 0.11, x_s + 0.16],
            [y_s - 0.30, y_s + 0.30],
            [z_s - 0.04, z_s],
        );
        b.cuboid(
            chrome,
            [x_s - 0.16, x_s - 0.11],
            [y_s - 0.30, y_s + 0.30],
            [z_s - 0.04, z_s],
        );
    }
    // Zancas y pasamanos de la escalera diagonal
    build_stair_rail(b, [1.35, -3.45, 2.75], [2.10, -1.00, 4.90], trim);

    // =========================================================================
    // 4. PLATAFORMA SUPERIOR (MAIN DECK) Y GABINETE DE INVERSOR AC
    // =========================================================================
    // Piso de la plataforma a z = 4.10 m
    b.cuboid(trim, [1.60, 4.75], [-4.20, 3.75], [3.98, 4.10]);

    // Gabinete del inversor AC y sopladores de frenado dinámico (costado derecho del deck)
    // En los camiones mineros eléctricos AC, este gran gabinete contiene los convertidores de potencia
    b.cuboid(paint, [2.10, 4.60], [-3.90, 0.55], [4.10, 5.85]);
    // Rejillas de ventilación y persianas del inversor
    b.cuboid(trim, [2.06, 2.11], [-3.70, 0.35], [4.40, 5.65]);
    // Compuertas de servicio con manillas
    b.cuboid(paint, [2.08, 2.13], [-1.80, -1.70], [4.30, 5.75]);
    // Soplador de parrillas de retardo en la parte superior del gabinete
    b.cuboid(trim, [2.50, 4.20], [-3.70, 0.35], [5.85, 6.35]);

    // Barandas perimetrales de seguridad en la plataforma superior
    build_railing_segment(b, [1.60, -4.20], [4.70, -4.20], 4.10, 5.25, trim, 4);
    build_railing_segment(b, [1.60, -4.20], [1.60, -1.20], 4.10, 5.25, trim, 3);
    build_railing_segment(b, [1.60, 0.85], [1.60, 3.75], 4.10, 5.25, trim, 3);
    build_railing_segment(b, [1.60, 3.75], [2.25, 3.75], 4.10, 5.25, trim, 1);

    // =========================================================================
    // 5. CABINA ROPS/FOPS DEL OPERADOR (COSTADO IZQUIERDO DEL DECK)
    // =========================================================================
    let cab_x0 = 2.25;
    let cab_x1 = 4.45;
    let cab_y0 = 0.85;
    let cab_y1 = 3.65;
    let cab_z0 = 4.10;
    let cab_z1 = 6.95; // Techo ROPS

    // Base inferior de la cabina
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z0, cab_z0 + 0.70],
    );
    // Techo ROPS
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z1 - 0.22, cab_z1],
    );

    // 4 Pilares estructurales ROPS en esquinas
    b.cuboid(
        paint,
        [cab_x0, cab_x0 + 0.18],
        [cab_y0, cab_y0 + 0.16],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        paint,
        [cab_x0, cab_x0 + 0.18],
        [cab_y1 - 0.16, cab_y1],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        paint,
        [cab_x1 - 0.18, cab_x1],
        [cab_y0, cab_y0 + 0.16],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        paint,
        [cab_x1 - 0.18, cab_x1],
        [cab_y1 - 0.16, cab_y1],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );

    // Pared trasera sólida de la cabina
    b.cuboid(
        paint,
        [cab_x1 - 0.10, cab_x1],
        [cab_y0 + 0.12, cab_y1 - 0.12],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        trim,
        [cab_x1 - 0.12, cab_x1 + 0.01],
        [cab_y0 + 0.40, cab_y1 - 0.40],
        [cab_z0 + 0.95, cab_z1 - 0.40],
    );
    b.cuboid(
        glass,
        [cab_x1 - 0.13, cab_x1 + 0.02],
        [cab_y0 + 0.45, cab_y1 - 0.45],
        [cab_z0 + 1.00, cab_z1 - 0.45],
    );

    // Pared lateral derecha de la cabina
    b.cuboid(
        paint,
        [cab_x0 + 0.16, cab_x1 - 0.16],
        [cab_y0, cab_y0 + 0.10],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        trim,
        [cab_x0 + 0.40, cab_x1 - 0.30],
        [cab_y0 - 0.02, cab_y0 + 0.11],
        [cab_z0 + 0.85, cab_z1 - 0.35],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.45, cab_x1 - 0.35],
        [cab_y0 - 0.03, cab_y0 + 0.10],
        [cab_z0 + 0.90, cab_z1 - 0.40],
    );

    // Pared lateral izquierda de la cabina (puerta de acceso y vidrios)
    b.cuboid(
        paint,
        [cab_x0 + 0.16, cab_x1 - 0.16],
        [cab_y1 - 0.10, cab_y1],
        [cab_z0 + 0.70, cab_z1 - 0.22],
    );
    b.cuboid(
        trim,
        [cab_x0 + 0.40, cab_x1 - 0.50],
        [cab_y1 - 0.11, cab_y1 + 0.02],
        [cab_z0 + 0.85, cab_z1 - 0.30],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.45, cab_x1 - 0.55],
        [cab_y1 - 0.10, cab_y1 + 0.03],
        [cab_z0 + 0.90, cab_z1 - 0.35],
    );
    b.cuboid(
        trim,
        [cab_x1 - 0.42, cab_x1 - 0.32],
        [cab_y1, cab_y1 + 0.05],
        [cab_z0 + 1.00, cab_z0 + 1.10],
    ); // Manilla
       // Ventana de custodia trasera izquierda
    b.cuboid(
        glass,
        [cab_x1 - 0.45, cab_x1 - 0.20],
        [cab_y1 - 0.10, cab_y1 + 0.02],
        [cab_z0 + 1.00, cab_z1 - 0.35],
    );

    // Parabrisas panorámico delantero raked (inclinado)
    let ws_x0 = cab_x0 + 0.15;
    let ws_x1 = cab_x0 + 0.45;
    b.cuboid(
        trim,
        [ws_x0 - 0.04, ws_x1 + 0.04],
        [cab_y0 + 0.12, cab_y1 - 0.12],
        [cab_z0 + 0.80, cab_z1 - 0.25],
    );
    b.cuboid(
        glass,
        [ws_x0, ws_x1],
        [cab_y0 + 0.18, cab_y1 - 0.18],
        [cab_z0 + 0.86, cab_z1 - 0.30],
    );

    // Unidad de climatización sobre techo de cabina
    b.cuboid(
        trim,
        [cab_x0 + 0.60, cab_x1 - 0.30],
        [cab_y0 + 0.40, cab_y1 - 0.40],
        [cab_z1, cab_z1 + 0.26],
    );

    // Espejos retrovisores de doble campo
    b.cuboid(
        trim,
        [cab_x0 + 0.08, cab_x0 + 0.35],
        [cab_y1 + 0.20, cab_y1 + 0.35],
        [5.20, 6.20],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.32, cab_x0 + 0.36],
        [cab_y1 + 0.22, cab_y1 + 0.33],
        [5.25, 6.15],
    );
    b.cuboid(
        trim,
        [cab_x0 + 0.15, cab_x0 + 0.22],
        [cab_y1, cab_y1 + 0.20],
        [5.35, 5.42],
    );
    // Espejo derecho en baranda del deck
    b.cuboid(trim, [1.70, 1.95], [-4.40, -4.25], [5.20, 6.20]);
    b.cuboid(glass, [1.92, 1.96], [-4.38, -4.27], [5.25, 6.15]);

    // =========================================================================
    // 6. VISERA PROTECTORA DE ROCA (CANOPY FACETADO ULTRA-CLASS)
    // =========================================================================
    // La visera alcanza el extremo frontal exacto (x = 0.0 m), la altura de catálogo (z = 7.928 m)
    // y el ancho total oficial con deflectores (y = +- 5.0515 m)
    let can_top = h; // 7.928 m
    let can_shelf = can_top - 0.30;
    let can_w = 4.35; // Ancho central del canopy

    // Plancha superior horizontal del canopy (x = 1.60 a 4.80 m)
    b.cuboid(paint, [1.60, 4.80], [-can_w, can_w], [can_shelf, can_top]);

    // Chaflán agresivo frontal facetado (nariz angular del canopy del 798 AC de x = 0.0 a 1.60 m)
    // Cara superior inclinada hacia el frente (normal hacia arriba y adelante)
    let nose_z = 7.20;
    b.face(
        paint,
        [
            [0.0, -can_w, nose_z],
            [1.60, -can_w, can_top],
            [1.60, can_w, can_top],
            [0.0, can_w, nose_z],
        ],
    );
    // Cara inferior del chaflán frontal
    b.face(
        paint,
        [
            [0.0, can_w, nose_z - 0.28],
            [1.60, can_w, can_shelf],
            [1.60, -can_w, can_shelf],
            [0.0, -can_w, nose_z - 0.28],
        ],
    );
    // Borde vertical de remate en la punta delantera (x = 0.0 m)
    b.face(
        paint,
        [
            [0.0, -can_w, nose_z - 0.28],
            [0.0, can_w, nose_z - 0.28],
            [0.0, can_w, nose_z],
            [0.0, -can_w, nose_z],
        ],
    );

    // Deflectores de roca laterales (alcanzan exactamente +- half = +- 5.0515 m)
    // Deflector izquierdo (+y)
    b.cuboid(
        paint,
        [0.80, 4.80],
        [can_w, half],
        [can_shelf - 0.35, can_top - 0.05],
    );
    b.cuboid(
        paint,
        [0.0, 0.80],
        [can_w, can_w + 0.40],
        [nose_z - 0.25, nose_z],
    );
    // Deflector derecho (-y)
    b.cuboid(
        paint,
        [0.80, 4.80],
        [-half, -can_w],
        [can_shelf - 0.35, can_top - 0.05],
    );
    b.cuboid(
        paint,
        [0.0, 0.80],
        [-can_w - 0.40, -can_w],
        [nose_z - 0.25, nose_z],
    );

    // Vigas estructurales pesadas bajo la visera
    let beams_y = [-3.10, -1.55, 0.0, 1.55, 3.10];
    for &by in &beams_y {
        b.cuboid(
            paint,
            [0.40, 4.80],
            [by - 0.12, by + 0.12],
            [can_shelf - 0.35, can_shelf],
        );
    }

    // =========================================================================
    // 7. TOLVA DE ALTA EFICIENCIA (CAT HIGH EFFICIENCY - HE BODY)
    // =========================================================================
    let body_x0 = 4.80;
    let body_x1 = l; // 15.679 m
    let body_half = 4.35; // Semiancho exterior de tolva (8.70 m total)

    // Cabecero / mamparo frontal estructural sólido (doble cara, cierra tolva e impide transparencia)
    let zb_front = cat_798_body_z_bot(body_x0);
    b.cuboid(
        paint,
        [body_x0 - 0.18, body_x0],
        [-body_half, body_half],
        [zb_front, can_top],
    );
    // Costillas verticales de refuerzo en la cara exterior del cabecero
    let front_ribs_y = [-2.80, -1.40, 0.0, 1.40, 2.80];
    for &fry in &front_ribs_y {
        b.cuboid(
            paint,
            [body_x0 - 0.34, body_x0 - 0.18],
            [fry - 0.14, fry + 0.14],
            [zb_front + 0.25, can_shelf],
        );
    }

    // Estaciones longitudinales de la tolva
    let xs = [4.80, 5.80, 7.20, 8.80, 10.60, 12.60, 14.40, 15.679];

    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (zb0, zb1) = (cat_798_body_z_bot(x0), cat_798_body_z_bot(x1));
        let (zt0, zt1) = (cat_798_body_z_top(x0), cat_798_body_z_top(x1));

        // 1. Paredes exteriores de la tolva (normales hacia fuera)
        // Costado izquierdo (+y)
        b.face(
            paint,
            [
                [x0, body_half, zt0],
                [x1, body_half, zt1],
                [x1, body_half, zb1],
                [x0, body_half, zb0],
            ],
        );
        // Costado derecho (-y)
        b.face(
            paint,
            [
                [x0, -body_half, zb0],
                [x1, -body_half, zb1],
                [x1, -body_half, zt1],
                [x0, -body_half, zt0],
            ],
        );

        // 2. Rieles superiores reforzados (cajón superior de protección)
        let rail_w = 0.36;
        // Riel izquierdo
        b.face(
            paint,
            [
                [x0, body_half - rail_w, zt0],
                [x1, body_half - rail_w, zt1],
                [x1, body_half, zt1],
                [x0, body_half, zt0],
            ],
        );
        b.face(
            paint,
            [
                [x0, body_half - rail_w, zt0 - 0.20],
                [x1, body_half - rail_w, zt1 - 0.20],
                [x1, body_half - rail_w, zt1],
                [x0, body_half - rail_w, zt0],
            ],
        );
        // Riel derecho
        b.face(
            paint,
            [
                [x0, -body_half, zt0],
                [x1, -body_half, zt1],
                [x1, -body_half + rail_w, zt1],
                [x0, -body_half + rail_w, zt0],
            ],
        );
        b.face(
            paint,
            [
                [x0, -body_half + rail_w, zt0],
                [x1, -body_half + rail_w, zt1],
                [x1, -body_half + rail_w, zt1 - 0.20],
                [x0, -body_half + rail_w, zt0 - 0.20],
            ],
        );

        // 3. Largueros inferiores de soporte (bolsters)
        let bol_w = 0.42;
        b.face(
            paint,
            [
                [x0, body_half, zb0],
                [x1, body_half, zb1],
                [x1, body_half - bol_w, zb1],
                [x0, body_half - bol_w, zb0],
            ],
        );
        b.face(
            paint,
            [
                [x0, -body_half + bol_w, zb0],
                [x1, -body_half + bol_w, zb1],
                [x1, -body_half, zb1],
                [x0, -body_half, zb0],
            ],
        );

        // 4. Plancha inferior del fondo de la tolva (vientre y rampa)
        b.face(
            paint,
            [
                [x0, body_half - bol_w, zb0],
                [x1, body_half - bol_w, zb1],
                [x1, -body_half + bol_w, zb1],
                [x0, -body_half + bol_w, zb0],
            ],
        );

        // 5. Piso interior de carga
        let (zc0, zc1) = (zb0 + 0.25, zb1 + 0.25);
        let (zs0, zs1) = (zc0 + 0.28, zc1 + 0.28);
        let floor_w = 3.80;

        // Vertiente izquierda del piso
        b.face(
            paint,
            [
                [x0, 0.0, zc0],
                [x1, 0.0, zc1],
                [x1, floor_w, zs1],
                [x0, floor_w, zs0],
            ],
        );
        // Vertiente derecha del piso
        b.face(
            paint,
            [
                [x0, -floor_w, zs0],
                [x1, -floor_w, zs1],
                [x1, 0.0, zc1],
                [x0, 0.0, zc0],
            ],
        );

        // Paredes interiores hacia los rieles superiores
        b.face(
            paint,
            [
                [x0, floor_w, zs0],
                [x1, floor_w, zs1],
                [x1, body_half - rail_w, zt1 - 0.20],
                [x0, body_half - rail_w, zt0 - 0.20],
            ],
        );
        b.face(
            paint,
            [
                [x0, -(body_half - rail_w), zt0 - 0.20],
                [x1, -(body_half - rail_w), zt1 - 0.20],
                [x1, -floor_w, zs1],
                [x0, -floor_w, zs0],
            ],
        );
    }

    // Remate y cierre del labio posterior de vertido (ducktail en x = body_x1)
    let zb_tail = cat_798_body_z_bot(body_x1);
    let zc_tail = zb_tail + 0.25;
    let zs_tail = zc_tail + 0.28;
    b.face(
        paint,
        [
            [body_x1, -body_half, zb_tail],
            [body_x1, body_half, zb_tail],
            [body_x1, 3.80, zs_tail],
            [body_x1, -3.80, zs_tail],
        ],
    );

    // Costillas verticales exteriores (bolsters de soporte) adaptadas a la tolva HE Body
    let ribs = [5.80, 7.20, 8.80, 10.60, 12.60, 14.40];
    for &rx in &ribs {
        let z_b = cat_798_body_z_bot(rx);
        let z_t = cat_798_body_z_top(rx);
        // Costilla izquierda (+y)
        b.cuboid(
            paint,
            [rx - 0.16, rx + 0.16],
            [body_half, body_half + 0.22],
            [z_b, z_t - 0.08],
        );
        // Costilla derecha (-y)
        b.cuboid(
            paint,
            [rx - 0.16, rx + 0.16],
            [-body_half - 0.22, -body_half],
            [z_b, z_t - 0.08],
        );
    }

    // Guardabarros traseros pesados
    let flap_x = 12.80;
    let flap_z = cat_798_body_z_bot(flap_x);
    b.cuboid(
        trim,
        [flap_x - 0.08, flap_x + 0.08],
        [2.10, 4.25],
        [1.10, flap_z],
    );
    b.cuboid(
        trim,
        [flap_x - 0.08, flap_x + 0.08],
        [-4.25, -2.10],
        [1.10, flap_z],
    );

    // Ópticas traseras en el travesaño del bastidor
    let lamp_x = 13.80;
    b.cuboid(
        taillamp,
        [lamp_x, lamp_x + 0.06],
        [1.35, 1.80],
        [1.85, 2.10],
    );
    b.cuboid(
        taillamp,
        [lamp_x, lamp_x + 0.06],
        [-1.80, -1.35],
        [1.85, 2.10],
    );
    b.cuboid(
        [240, 244, 248],
        [lamp_x, lamp_x + 0.06],
        [1.90, 2.15],
        [1.85, 2.10],
    ); // Reversa
    b.cuboid(
        [240, 244, 248],
        [lamp_x, lamp_x + 0.06],
        [-2.15, -1.90],
        [1.85, 2.10],
    );

    // =========================================================================
    // 8. CILINDROS DE LEVANTE Y ESTANQUES DE SERVICIO
    // =========================================================================
    // Cilindros telescópicos invertidos de levante
    let cyl_x = 6.95;
    let cyl_z_body = cat_798_body_z_bot(cyl_x);
    // Cilindro izquierdo
    b.cylinder_z(trim, (cyl_x, 1.65), [1.80, 2.90], 0.26, 14);
    b.cylinder_z(chrome, (cyl_x, 1.65), [2.90, cyl_z_body + 0.05], 0.19, 14);
    b.cuboid(
        paint,
        [cyl_x - 0.22, cyl_x + 0.22],
        [1.45, 1.85],
        [cyl_z_body - 0.06, cyl_z_body + 0.14],
    );
    // Cilindro derecho
    b.cylinder_z(trim, (cyl_x, -1.65), [1.80, 2.90], 0.26, 14);
    b.cylinder_z(chrome, (cyl_x, -1.65), [2.90, cyl_z_body + 0.05], 0.19, 14);
    b.cuboid(
        paint,
        [cyl_x - 0.22, cyl_x + 0.22],
        [-1.85, -1.45],
        [cyl_z_body - 0.06, cyl_z_body + 0.14],
    );

    // Gran estanque de combustible (costado derecho, entre ejes)
    b.cuboid(paint, [5.60, 8.80], [-3.75, -2.15], [1.45, 2.95]);
    b.cuboid(trim, [5.90, 6.08], [-3.78, -2.12], [1.40, 3.00]); // Abrazadera 1
    b.cuboid(trim, [8.30, 8.48], [-3.78, -2.12], [1.40, 3.00]); // Abrazadera 2
    b.cylinder_z(chrome, (5.80, -2.95), [2.95, 3.15], 0.12, 10); // Boca de carga

    // Estanque hidráulico y botellones acumuladores (costado izquierdo, entre ejes)
    b.cuboid(paint, [5.60, 8.40], [2.15, 3.65], [1.45, 2.95]);
    b.cuboid(trim, [5.80, 8.20], [2.12, 2.16], [1.65, 2.75]); // Mirillas de nivel
    b.cylinder_z(trim, (8.70, 2.75), [1.50, 2.80], 0.22, 12); // Acumulador principal
}
