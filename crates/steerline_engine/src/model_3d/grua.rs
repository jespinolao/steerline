//! Generador del modelo 3D detallado de la grúa todo terreno Tadano GR-500EXL
//! para Steerline en Open CAD Studio.
//!
//! Representa la grúa en posición de transporte (pluma recogida a −1°),
//! con estilo de ilustración técnica: sombreado Gouraud sobre colores suaves
//! y aristas negras nítidas.

use super::{geom::bind_plan_at, spec::Spec, Builder, Ctx, Hub, Point3, WheelPaints};

#[derive(Clone, Copy)]
pub struct GruaColors {
    pub paint: [u8; 3],    // Azul Tadano suave
    pub white: [u8; 3],    // Blanco Tadano para pluma y techo de cabina
    pub trim: [u8; 3],     // Gris carbón oscuro para chasis, neumáticos, estabilizadores
    pub glass: [u8; 3],    // Vidrio azulado claro
    pub chrome: [u8; 3],   // Cromo / plata para vástagos, cables y peldaños
    pub headlamp: [u8; 3], // Focos delanteros
    pub taillamp: [u8; 3], // Pilotos traseros
}

impl Default for GruaColors {
    fn default() -> Self {
        Self {
            paint: [35, 110, 175],
            white: [240, 242, 245],
            trim: [55, 58, 64],
            glass: [172, 194, 210],
            chrome: [218, 222, 226],
            headlamp: [240, 244, 248],
            taillamp: [204, 60, 60],
        }
    }
}

/// Construye el modelo 3D de la grúa Tadano GR-500EXL.
pub(super) fn build(b: &mut Builder, c: &Ctx, spec: Option<&Spec>) -> (Hub, WheelPaints) {
    let colors = spec.map_or_else(GruaColors::default, |s| GruaColors {
        paint: s.colors.paint,
        white: [240, 242, 245],
        trim: s.colors.trim,
        glass: s.colors.glass,
        chrome: s.colors.chrome,
        headlamp: s.colors.headlamp,
        taillamp: s.colors.taillamp,
    });

    bind_plan_at(b, c, colors.paint, 1.55);
    build_tadano_gr_500exl(b, c, colors);

    (
        Hub::Steel,
        WheelPaints {
            tyre: colors.trim,
            rim: colors.trim,
        },
    )
}

/// Modelo detallado de la grúa todo terreno Tadano GR-500EXL en posición de transporte.
fn build_tadano_gr_500exl(b: &mut Builder, c: &Ctx, colors: GruaColors) {
    let GruaColors {
        paint,
        white,
        trim,
        glass,
        chrome,
        headlamp,
        taillamp,
    } = colors;

    let l = c.l; // 13.390 m (extremo cabezal de pluma x=0 a contrapeso/talón x=13.39)
    let h = c.h; // 3.865 m (altura en transporte a la polea de pluma)
    let half = c.half(); // 1.480 m (ancho total 2.960 m)

    // =========================================================================
    // 1. CHASIS PORTADOR (CARRIER CHASSIS) Y GUARDABARROS
    // =========================================================================
    // El carretón portador se extiende desde x = 5.000 m (parachoques frontal)
    // hasta x = 12.800 m (parachoques trasero). La pluma sobresale 5.000 m al frente.
    let car_x0 = 5.000;
    let car_x1 = 12.800;
    let deck_z = 1.55;

    // Vigas principales del bastidor portador
    b.cuboid(
        trim,
        [car_x0 + 0.20, car_x1 - 0.20],
        [-0.55, 0.55],
        [0.65, deck_z],
    );
    // Plataforma superior del carretón (chapa lagrimada antideslizante)
    b.cuboid(
        trim,
        [car_x0 + 0.35, car_x1 - 0.35],
        [-half, half],
        [deck_z - 0.08, deck_z],
    );

    // Faldones y pasos de rueda perfilados
    // Paso de rueda delantero (eje en x = 7.020 m)
    let xf = 7.020;
    b.cuboid(
        trim,
        [xf - 1.15, xf + 1.15],
        [half - 0.15, half],
        [deck_z - 0.35, deck_z],
    );
    b.cuboid(
        trim,
        [xf - 1.15, xf + 1.15],
        [-half, -half + 0.15],
        [deck_z - 0.35, deck_z],
    );
    // Paso de rueda trasero (eje en x = 10.820 m)
    let xr = 10.820;
    b.cuboid(
        trim,
        [xr - 1.15, xr + 1.15],
        [half - 0.15, half],
        [deck_z - 0.35, deck_z],
    );
    b.cuboid(
        trim,
        [xr - 1.15, xr + 1.15],
        [-half, -half + 0.15],
        [deck_z - 0.35, deck_z],
    );

    // =========================================================================
    // 2. PARACHOQUES, ESTABILIZADORES (OUTRIGGERS) Y CAJAS LATERALES
    // =========================================================================
    // Parachoques delantero
    b.cuboid(trim, [car_x0, car_x0 + 0.35], [-half, half], [0.65, 1.40]);
    // Ópticas delanteras en parachoques
    b.cuboid(
        headlamp,
        [car_x0 - 0.02, car_x0 + 0.02],
        [0.90, 1.25],
        [0.85, 1.10],
    );
    b.cuboid(
        headlamp,
        [car_x0 - 0.02, car_x0 + 0.02],
        [-1.25, -0.90],
        [0.85, 1.10],
    );
    b.cuboid(
        [224, 130, 36],
        [car_x0 - 0.02, car_x0 + 0.02],
        [1.27, 1.40],
        [0.85, 1.10],
    );
    b.cuboid(
        [224, 130, 36],
        [car_x0 - 0.02, car_x0 + 0.02],
        [-1.40, -1.27],
        [0.85, 1.10],
    );
    // Cáncamo central y punto de anclaje para gancho de transporte
    b.cuboid(chrome, [car_x0 - 0.12, car_x0], [-0.15, 0.15], [0.80, 1.15]);

    // Parachoques trasero
    b.cuboid(trim, [car_x1 - 0.35, car_x1], [-half, half], [0.65, 1.35]);
    // Pilotos traseros en parachoques
    b.cuboid(
        taillamp,
        [car_x1, car_x1 + 0.03],
        [0.95, 1.35],
        [0.85, 1.05],
    );
    b.cuboid(
        taillamp,
        [car_x1, car_x1 + 0.03],
        [-1.35, -0.95],
        [0.85, 1.05],
    );
    b.cuboid(
        [240, 244, 248],
        [car_x1, car_x1 + 0.03],
        [0.75, 0.92],
        [0.85, 1.05],
    );
    b.cuboid(
        [240, 244, 248],
        [car_x1, car_x1 + 0.03],
        [-0.92, -0.75],
        [0.85, 1.05],
    );
    // Escalera trasera de acceso al carretón
    b.cuboid(chrome, [car_x1, car_x1 + 0.08], [-0.30, 0.30], [0.45, 1.25]);

    // 4 Cajas de estabilizadores hidráulicos (outrigger boxes):
    // Delanteros (entre parachoques y eje delantero)
    let out_front_x = car_x0 + 0.40;
    b.cuboid(
        trim,
        [out_front_x, out_front_x + 0.75],
        [-half, half],
        [0.68, 1.45],
    );
    // Platos de apoyo de estabilizadores delanteros en posición de transporte
    b.cuboid(
        trim,
        [out_front_x + 0.10, out_front_x + 0.65],
        [half - 0.08, half],
        [0.48, 0.68],
    );
    b.cuboid(
        trim,
        [out_front_x + 0.10, out_front_x + 0.65],
        [-half, -half + 0.08],
        [0.48, 0.68],
    );

    // Traseros (detrás del eje trasero)
    let out_rear_x = car_x1 - 1.15;
    b.cuboid(
        trim,
        [out_rear_x, out_rear_x + 0.75],
        [-half, half],
        [0.68, 1.45],
    );
    b.cuboid(
        trim,
        [out_rear_x + 0.10, out_rear_x + 0.65],
        [half - 0.08, half],
        [0.48, 0.68],
    );
    b.cuboid(
        trim,
        [out_rear_x + 0.10, out_rear_x + 0.65],
        [-half, -half + 0.08],
        [0.48, 0.68],
    );

    // Cajas de herramientas y compartimientos laterales entre ejes (x = 8.10 a 9.75 m)
    // Costado izquierdo (caja con nervaduras en X características)
    b.cuboid(trim, [8.10, 9.75], [0.70, half - 0.05], [0.65, 1.45]);
    b.cuboid(
        paint,
        [8.15, 9.70],
        [half - 0.06, half - 0.04],
        [0.70, 1.40],
    );
    // Costado derecho (estanque de combustible y aceite hidráulico)
    b.cuboid(trim, [8.10, 9.75], [-half + 0.05, -0.70], [0.65, 1.45]);
    b.cuboid(
        paint,
        [8.15, 9.70],
        [-half + 0.04, -half + 0.06],
        [0.70, 1.40],
    );
    b.cylinder_z(chrome, (8.35, -half + 0.25), [1.45, 1.58], 0.06, 10); // Tapa llenado

    // Peldaños de acceso entre ruedas en ambos costados
    b.cuboid(chrome, [7.85, 8.05], [half - 0.25, half], [0.55, 0.60]);
    b.cuboid(chrome, [9.80, 10.00], [half - 0.25, half], [0.55, 0.60]);
    b.cuboid(chrome, [7.85, 8.05], [-half, -half + 0.25], [0.55, 0.60]);
    b.cuboid(chrome, [9.80, 10.00], [-half, -half + 0.25], [0.55, 0.60]);

    // =========================================================================
    // 3. CORONA DE GIRO Y SUPERESTRUCTURA GIRATORIA
    // =========================================================================
    // Corona de orientación (slewing ring) en el centro del carretón
    let slew_x = 8.90;
    b.cylinder_z(trim, (slew_x, 0.0), [deck_z, deck_z + 0.16], 0.95, 16);

    // Bastidor de la torreta giratoria
    let super_z = deck_z + 0.16;
    b.cuboid(
        trim,
        [6.70, 12.80],
        [-1.35, 1.35],
        [super_z, super_z + 0.35],
    );

    // =========================================================================
    // 4. CONTRAPESO Y COMPARTIMIENTO MOTOR/CABRESTANTE TRASERO
    // =========================================================================
    // Cola de la superestructura y contrapeso pesado (x = 10.50 m hasta el extremo trasero l = 13.390 m)
    let tail_x0 = 10.50;
    let tail_x1 = l;
    // Bloque de contrapeso en Tadano Blue
    b.cuboid(
        paint,
        [tail_x0, tail_x1],
        [-1.35, 1.35],
        [super_z + 0.35, 2.95],
    );
    // Bloques inferiores de lastre en gris fundición
    b.cuboid(
        trim,
        [tail_x0 + 0.30, tail_x1],
        [-1.32, 1.32],
        [super_z + 0.05, super_z + 0.35],
    );

    // Carcasa de motor / generador auxiliar sobre el contrapeso derecho (blanco con persianas)
    b.cuboid(white, [11.30, tail_x1 - 0.10], [-1.35, -0.65], [2.95, 3.45]);
    b.cuboid(trim, [11.45, tail_x1 - 0.25], [-1.36, -0.64], [3.05, 3.35]); // Persianas

    // Tambores de cabrestante principal y auxiliar (winches con cable de acero)
    let winch_x = 10.80;
    b.cylinder_z(trim, (winch_x, -0.15), [2.40, 2.85], 0.32, 12);
    b.cylinder_z(chrome, (winch_x, -0.15), [2.45, 2.80], 0.29, 12); // Cable arrollado

    // =========================================================================
    // 5. CABINA DEL OPERADOR TADANO (COSTADO IZQUIERDO DE LA PLUMA)
    // =========================================================================
    // Cabina ergonómica de grúa: parte inferior en Azul Tadano, parte superior
    // y techo en Blanco Tadano, con luna frontal panorámica hacia el techo.
    let cab_x0 = 6.65;
    let cab_x1 = 9.25;
    let cab_y0 = 0.32;
    let cab_y1 = 1.42;
    let cab_z0 = super_z + 0.20;
    let cab_z1 = 3.35;
    let cab_mid_z = cab_z0 + 0.55;

    // Parte inferior de la cabina (Azul Tadano)
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z0, cab_mid_z],
    );
    // Parte superior de la cabina (Blanco Tadano)
    b.cuboid(
        white,
        [cab_x0, cab_x1],
        [cab_y0, cab_y1],
        [cab_z1 - 0.15, cab_z1],
    );

    // Pared trasera sólida de la cabina
    b.cuboid(
        paint,
        [cab_x1 - 0.12, cab_x1],
        [cab_y0, cab_y1],
        [cab_z0, cab_mid_z],
    );
    b.cuboid(
        white,
        [cab_x1 - 0.12, cab_x1],
        [cab_y0, cab_y1],
        [cab_mid_z, cab_z1],
    );
    b.cuboid(
        trim,
        [cab_x1 - 0.14, cab_x1 + 0.01],
        [cab_y0 + 0.20, cab_y1 - 0.20],
        [cab_mid_z + 0.20, cab_z1 - 0.20],
    );
    b.cuboid(
        glass,
        [cab_x1 - 0.15, cab_x1 + 0.02],
        [cab_y0 + 0.24, cab_y1 - 0.24],
        [cab_mid_z + 0.24, cab_z1 - 0.24],
    );

    // Pared derecha de la cabina (hacia la pluma)
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y0, cab_y0 + 0.08],
        [cab_z0, cab_mid_z],
    );
    b.cuboid(
        white,
        [cab_x0, cab_x1],
        [cab_y0, cab_y0 + 0.08],
        [cab_mid_z, cab_z1],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.50, cab_x1 - 0.40],
        [cab_y0 - 0.02, cab_y0 + 0.09],
        [cab_mid_z + 0.15, cab_z1 - 0.20],
    );

    // Pared izquierda de la cabina (puerta corrediza con manilla y vidrios)
    b.cuboid(
        paint,
        [cab_x0, cab_x1],
        [cab_y1 - 0.08, cab_y1],
        [cab_z0, cab_mid_z],
    );
    b.cuboid(
        white,
        [cab_x0, cab_x1],
        [cab_y1 - 0.08, cab_y1],
        [cab_mid_z, cab_z1],
    );
    // Ventana de puerta
    b.cuboid(
        trim,
        [cab_x0 + 0.45, cab_x1 - 0.35],
        [cab_y1 - 0.09, cab_y1 + 0.01],
        [cab_mid_z + 0.10, cab_z1 - 0.18],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.50, cab_x1 - 0.40],
        [cab_y1 - 0.08, cab_y1 + 0.02],
        [cab_mid_z + 0.14, cab_z1 - 0.22],
    );
    b.cuboid(
        chrome,
        [cab_x1 - 0.28, cab_x1 - 0.20],
        [cab_y1, cab_y1 + 0.04],
        [cab_mid_z + 0.05, cab_mid_z + 0.12],
    ); // Manilla
       // Ventana de custodia delantera izquierda
    b.cuboid(
        glass,
        [cab_x0 + 0.12, cab_x0 + 0.40],
        [cab_y1 - 0.08, cab_y1 + 0.02],
        [cab_mid_z + 0.14, cab_z1 - 0.22],
    );

    // Luna panorámica delantera inclinada (unida a la visera cenital de techo)
    let ws_x0 = cab_x0 + 0.10;
    let ws_x1 = cab_x0 + 0.45;
    b.cuboid(
        trim,
        [ws_x0 - 0.04, ws_x1 + 0.04],
        [cab_y0 + 0.10, cab_y1 - 0.10],
        [cab_mid_z - 0.05, cab_z1 - 0.10],
    );
    b.cuboid(
        glass,
        [ws_x0, ws_x1],
        [cab_y0 + 0.14, cab_y1 - 0.14],
        [cab_mid_z, cab_z1 - 0.14],
    );
    // Ventana cenital de techo (skylight para observar la carga en altura)
    b.cuboid(
        trim,
        [cab_x0 + 0.35, cab_x0 + 1.25],
        [cab_y0 + 0.14, cab_y1 - 0.14],
        [cab_z1 - 0.06, cab_z1 + 0.02],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.40, cab_x0 + 1.20],
        [cab_y0 + 0.18, cab_y1 - 0.18],
        [cab_z1 - 0.04, cab_z1 + 0.03],
    );

    // Espejos retrovisores de cabina (dentro del ancho reglamentario)
    b.cuboid(
        trim,
        [cab_x0 - 0.15, cab_x0 + 0.05],
        [half - 0.12, half],
        [2.65, 3.15],
    );
    b.cuboid(
        glass,
        [cab_x0 + 0.03, cab_x0 + 0.06],
        [half - 0.10, half - 0.02],
        [2.70, 3.10],
    );

    // =========================================================================
    // 6. CILINDRO DE ELEVACIÓN Y APOYO DE PLUMA
    // =========================================================================
    // Cilindro hidráulico de basculamiento de pluma (derrick cylinder)
    let cyl_boom_x = 9.30;
    let cyl_boom_y = -0.30;
    // Camisa del cilindro en Azul Tadano
    b.cylinder_z(paint, (cyl_boom_x, cyl_boom_y), [1.85, 2.70], 0.22, 14);
    // Vástago cromado pulido
    b.cylinder_z(chrome, (cyl_boom_x, cyl_boom_y), [2.70, 3.25], 0.16, 14);

    // Cuna / apoyo delantero de la pluma para transporte (boom rest) sobre el frontal del chasis
    let rest_x = 5.60;
    b.cuboid(
        trim,
        [rest_x - 0.15, rest_x + 0.15],
        [-0.75, 0.15],
        [deck_z, 2.30],
    );
    b.cuboid(
        paint,
        [rest_x - 0.18, rest_x + 0.18],
        [-0.78, 0.18],
        [2.25, 2.40],
    );

    // =========================================================================
    // 7. PLUMA TELESCÓPICA DE 5 SECCIONES (TADANO ROUND BOOM)
    // =========================================================================
    // La pluma se encuentra recogida en posición de marcha con declive de -1°.
    // Centro lateral de la pluma: y = -0.30 m.
    // Longitud total: desde el talón/pivote en x = 12.20 m hasta el cabezal en x = 0.0 m.
    let boom_cy = -0.30;
    let boom_base_w = 0.44; // Semiancho sección base
    let boom_base_h = 0.40; // Semialto sección base

    // Pendiente suave de -1 grado: z_center(x) = 3.25 m en x = 0 a 3.45 m en x = 12.20 m
    let boom_zc = |x: f64| 3.25 + (x / 12.20) * 0.20;

    // Sección 1 (Base section, exterior, x = 4.20 a 12.20 m): Blanco Tadano
    let (zc_b0, zc_b1) = (boom_zc(4.20), boom_zc(12.20));
    b.cuboid(
        white,
        [4.20, 12.20],
        [boom_cy - boom_base_w, boom_cy + boom_base_w],
        [zc_b0 - boom_base_h, zc_b1 + boom_base_h],
    );
    // Logotipo Tadano en ambos costados de la sección base
    b.cuboid(
        paint,
        [6.50, 8.20],
        [boom_cy + boom_base_w, boom_cy + boom_base_w + 0.02],
        [zc_b0 - 0.10, zc_b0 + 0.10],
    );
    b.cuboid(
        paint,
        [6.50, 8.20],
        [boom_cy - boom_base_w - 0.02, boom_cy - boom_base_w],
        [zc_b0 - 0.10, zc_b0 + 0.10],
    );

    // Sección 2 (x = 3.10 a 4.20 m)
    let w2 = boom_base_w - 0.035;
    let h2 = boom_base_h - 0.035;
    b.cuboid(
        white,
        [3.10, 4.20],
        [boom_cy - w2, boom_cy + w2],
        [boom_zc(3.10) - h2, boom_zc(4.20) + h2],
    );
    // Collarín guía
    b.cuboid(
        trim,
        [4.12, 4.22],
        [boom_cy - boom_base_w - 0.02, boom_cy + boom_base_w + 0.02],
        [zc_b0 - boom_base_h - 0.02, zc_b0 + boom_base_h + 0.02],
    );

    // Sección 3 (x = 2.05 a 3.10 m)
    let w3 = w2 - 0.035;
    let h3 = h2 - 0.035;
    b.cuboid(
        white,
        [2.05, 3.10],
        [boom_cy - w3, boom_cy + w3],
        [boom_zc(2.05) - h3, boom_zc(3.10) + h3],
    );
    b.cuboid(
        trim,
        [3.04, 3.15],
        [boom_cy - w2 - 0.02, boom_cy + w2 + 0.02],
        [boom_zc(3.10) - h2 - 0.02, boom_zc(3.10) + h2 + 0.02],
    );

    // Sección 4 (x = 1.05 a 2.05 m)
    let w4 = w3 - 0.035;
    let h4 = h3 - 0.035;
    b.cuboid(
        white,
        [1.05, 2.05],
        [boom_cy - w4, boom_cy + w4],
        [boom_zc(1.05) - h4, boom_zc(2.05) + h4],
    );
    b.cuboid(
        trim,
        [2.00, 2.08],
        [boom_cy - w3 - 0.02, boom_cy + w3 + 0.02],
        [boom_zc(2.05) - h3 - 0.02, boom_zc(2.05) + h3 + 0.02],
    );

    // Sección 5 (Punta telescópica, x = 0.35 a 1.05 m)
    let w5 = w4 - 0.035;
    let h5 = h4 - 0.035;
    b.cuboid(
        white,
        [0.35, 1.05],
        [boom_cy - w5, boom_cy + w5],
        [boom_zc(0.35) - h5, boom_zc(1.05) + h5],
    );
    b.cuboid(
        trim,
        [1.00, 1.07],
        [boom_cy - w4 - 0.02, boom_cy + w4 + 0.02],
        [boom_zc(1.05) - h4 - 0.02, boom_zc(1.05) + h4 + 0.02],
    );

    // =========================================================================
    // 8. CABEZAL DE PLUMA (BOOM HEAD) Y POLEAS (SHEAVES)
    // =========================================================================
    // El cabezal de pluma toca exactamente x = 0.0 m y la altura máxima h = 3.865 m
    let head_x0 = 0.00;
    let head_x1 = 0.42;
    let head_zc = boom_zc(0.20);
    // Estructura del cabezal de pluma en Blanco Tadano
    b.cuboid(
        white,
        [head_x0, head_x1],
        [boom_cy - w5 - 0.04, boom_cy + w5 + 0.04],
        [head_zc - 0.45, h],
    );
    // Poleas de punta de pluma (sheaves) en cromo / carbón
    b.cylinder_z(
        chrome,
        (0.26, boom_cy),
        [head_zc - 0.30, h - 0.04],
        0.24,
        14,
    );
    // Pasadores de retención y guía de cable
    b.cuboid(
        trim,
        [head_x0 + 0.02, head_x1 - 0.02],
        [boom_cy - w5 - 0.06, boom_cy + w5 + 0.06],
        [h - 0.09, h - 0.01],
    );

    // =========================================================================
    // 9. PASTECA, GANCHO DE CARGA Y CABLE DE AMARRE DE TRANSPORTE
    // =========================================================================
    // En posición de transporte por carretera según catálogo Tadano, la pasteca
    // de 50 t está amarrada mediante cable al ojal de tiro del parachoques frontal.
    let hook_x0 = 2.45;
    let hook_x1 = 3.25;
    let hook_y = -0.30;
    let hook_z0 = 1.35;
    let hook_z1 = 2.05;

    // Cuerpo de la pasteca (bloque de poleas en Azul Tadano)
    b.cuboid(
        paint,
        [hook_x0, hook_x1],
        [hook_y - 0.22, hook_y + 0.22],
        [hook_z0, hook_z1],
    );
    // Poleas internas de la pasteca
    b.cylinder_z(
        chrome,
        ((hook_x0 + hook_x1) * 0.5, hook_y),
        [hook_z0 + 0.10, hook_z1 - 0.10],
        0.20,
        12,
    );
    // Gancho de forja de acero en carbón oscuro
    let g_x = (hook_x0 + hook_x1) * 0.5;
    b.cuboid(
        trim,
        [g_x - 0.08, g_x + 0.08],
        [hook_y - 0.12, hook_y + 0.12],
        [hook_z0 - 0.30, hook_z0],
    );
    b.cuboid(
        trim,
        [g_x - 0.14, g_x + 0.14],
        [hook_y - 0.18, hook_y - 0.04],
        [hook_z0 - 0.45, hook_z0 - 0.25],
    ); // Cuerno del gancho

    // Cable de acero tensado desde el cabezal de pluma hacia la pasteca y parachoques
    build_cable(
        b,
        [0.26, boom_cy, head_zc - 0.25],
        [hook_x0, hook_y, hook_z1],
        chrome,
    );
    build_cable(
        b,
        [hook_x1, hook_y, hook_z0 - 0.20],
        [car_x0, 0.0, 0.95],
        chrome,
    );

    // =========================================================================
    // 10. PLUMÍN AUXILIAR PLEGADO (FOLDING FLY JIB)
    // =========================================================================
    // Plumín biarticulado montado plegado en el costado derecho de la pluma
    let jib_y = boom_cy - boom_base_w - 0.14;
    b.cuboid(
        white,
        [4.80, 11.20],
        [jib_y - 0.08, jib_y + 0.08],
        [zc_b0 - 0.25, zc_b0 + 0.25],
    );
    // Soportes y pasadores de articulación del plumín
    b.cuboid(
        paint,
        [4.60, 4.85],
        [jib_y - 0.12, boom_cy - boom_base_w],
        [zc_b0 - 0.15, zc_b0 + 0.15],
    );
    b.cuboid(
        paint,
        [11.00, 11.35],
        [jib_y - 0.12, boom_cy - boom_base_w],
        [zc_b1 - 0.15, zc_b1 + 0.15],
    );
}

/// Traza un cable recto de acero entre dos puntos 3D.
fn build_cable(b: &mut Builder, from: Point3, to: Point3, color: [u8; 3]) {
    let r = 0.015;
    let n = 6;
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dz = to[2] - from[2];
    let len = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-6);

    let (nx, ny, nz) = (dx / len, dy / len, dz / len);
    let (mut ux, mut uy, mut uz) = if nx.abs() < 0.9 {
        (1.0, 0.0, 0.0)
    } else {
        (0.0, 1.0, 0.0)
    };
    let dot = ux * nx + uy * ny + uz * nz;
    ux -= dot * nx;
    uy -= dot * ny;
    uz -= dot * nz;
    let u_len = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-6);
    ux /= u_len;
    uy /= u_len;
    uz /= u_len;

    let (vx, vy, vz) = (ny * uz - nz * uy, nz * ux - nx * uz, nx * uy - ny * ux);

    let mut ring_from = Vec::with_capacity(n);
    let mut ring_to = Vec::with_capacity(n);

    for k in 0..n {
        let theta = k as f64 * std::f64::consts::TAU / n as f64;
        let c = theta.cos() * r;
        let s = theta.sin() * r;
        let ox = c * ux + s * vx;
        let oy = c * uy + s * vy;
        let oz = c * uz + s * vz;
        ring_from.push([from[0] + ox, from[1] + oy, from[2] + oz]);
        ring_to.push([to[0] + ox, to[1] + oy, to[2] + oz]);
    }

    b.band(color, &ring_from, &ring_to);
}
