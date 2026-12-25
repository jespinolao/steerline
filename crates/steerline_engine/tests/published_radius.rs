//! Every built-in vehicle, turning at full lock, against the turning radius
//! its sheet publishes (spec §7, ruling 34).
//!
//! The model may turn wider than the sheet, never tighter. A sheet that
//! measures its radius at the centre of the outer front tyre's contact, or
//! does not say where on the tyre it measures it (`AT_TYRE_CENTRE`), puts
//! that centre on it: the outer edge passes half a tyre wider. This is where
//! ISO 7457, SAE J695 and the Japanese type test measure, and the reading
//! that turns widest. Two standards' design vehicles are read there too:
//! Japan's, where the 保安基準, art. 6, measures every vehicle's turning
//! radius (the 道路構造令 does not say where it measures), and Korea's,
//! where the 해설 of its rule says it measures. A document that measures its
//! radius at the centre of the steering axle (`AT_STEER_AXLE_CENTRE`) puts
//! that centre on it. The others put the outer edge of the outer front tyre
//! on the published radius: the sheets that say so and the design vehicles
//! of the standards that measure there. A diameter is checked at half of
//! it. A sheet that also gives a wall-to-wall diameter, or a radius of the
//! outer front corner, that governs (`WALL`) is checked at the outermost
//! front point instead, and its wheel only for not turning tighter. A sheet
//! that also gives a clearance diameter (`CLEARANCE`) has the outermost
//! front point on or outside it. A sheet whose only figure is traced by the
//! body, as a wall-to-wall diameter, or a figure read there by the
//! maintainer's decision, as Alexander Dennis's turning radius or TfL's
//! turning circle of two London buses (`BODY_ONLY`), has the outermost front
//! point on it, and its wheel is not checked against it. A bus homologated
//! in the EU, or type-approved in Great Britain, Korea or China, whose widest
//! reading of an ambiguous diameter would put its outermost front point
//! beyond the legal ring (`RING_CAP`) has that point on R = 12,50 m, and the
//! diameter is read at the body. One whose rounded front keeps that point
//! inside the ring, where the plan's square corner would leave it
//! (`RING_INSIDE`), is not capped: its diameter is read at the tyre, and
//! that point passes on or inside 12,50 m. Every bus whose own sheet names the
//! ZF RL 82 EC front axle never turns beyond the equivalent angle of the
//! stop Daimler publishes for that axle (`AXLE_STOP`); where that cap
//! governs, it passes its published figures on or outside them. The
//! outermost front point is the plan's square corner or, where the maker's
//! own figures or plan drawing give the radius of the front corners
//! (`FRONT_CORNERS`, AGENTS.md «Rounded fronts»), the arc of those corners;
//! the swept outline keeps its square corners. A design vehicle whose
//! standard gives the angle its turns are computed with never turns beyond
//! it (`DESIGN_ANGLE`); where that angle governs one read at the body, it
//! passes its printed radius on or outside it. The design vehicles whose
//! printed radius is not that of any of these points at full lock have a
//! test of their own (`OWN_TEST`). Those whose standard prints no radius
//! (`NO_RADIUS`) turn at its angle.

mod common;

use std::f64::consts::PI;

use common::front_corners::{farthest, front_corner, FRONT_CORNERS};
use steerline_engine::kinematics::{simulate, UnitPose};
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::{preview, sweep, unit_outline};
use steerline_engine::Vehicle;

/// Slack, in metres, on the safe side only: how far outside the published
/// radius the outer front wheel may pass (the model turning wider).
const TOLERANCE: f64 = 0.001;

/// (vehicle id, published radius in metres, how a source locator quotes it).
static PUBLISHED: [(&str, f64, &str); 417] = [
    // The sheet's radii to the outside and to the inside of the tyres differ
    // by 2,745 m, less than its loaded width over them, 2,790 m. The axles
    // turn midway between the two radii, so each tyre passes 0,0225 m beyond
    // its radius: 6,164 + 0,0225.
    (
        "ficha-cargador-cat-950gc",
        6.1865,
        "radio de giro al exterior de los neumáticos 6,164 m",
    ),
    // The SAE radius is read at the centre of the outer front tyre. That axle
    // turns whole with its frame, so its flank passes half a tyre (0,813 m)
    // wider: 8,625 + 0,4065.
    (
        "ficha-dumper-cat-745",
        9.0315,
        "radio de giro SAE de 8,625 m",
    ),
    // The sheet does not say where on the outer front tyre its 7,5 m falls:
    // read at the centre, the wider turn (`cat_140_puts_the_centre_of_its_outer_front_tyre_on_7_5_m`).
    // Its front wheels steer 40,8724° in their own frame, bent 20°: the tyre's
    // flank, on that frame's axle line, then passes at 7,6822 m.
    (
        "ficha-motoniveladora-cat-140",
        7.6821,
        "radio de giro sobre los neumáticos delanteros exteriores 7,5 m",
    ),
    // Not printed on the sheet: the outer front tyre at the published 44°
    // articulation, (1.835 cos 44° + 2.020) / sin 44° + 1.320 m.
    (
        "ficha-minero-epiroc-st14",
        6.128,
        "articulación de 44° a ambos lados",
    ),
    // Not printed on the sheet: a pivot turn on the stopped inner track, its
    // centreline 1.190 m from the axis at mid-rollers, puts the outer track's
    // edge at the front idler on hypot(3.650 / 2, 2.380 + 0.300) m.
    (
        "ficha-excavadora-cat-320",
        3.2423,
        "8 Length to Center of Rollers 3650 mm y 9 Track Gauge 2380 mm",
    ),
    ("aashto-wb-20d", 13.67, "radio mínimo de diseño 13,67 m"),
    (
        "ficha-bus-marcopolo-paradiso-1800dd",
        12.725,
        "ángulo máximo de giro 52°",
    ),
    // Not printed on the sheet: the outer front tyre when the outer front
    // corner of the 40' container, 4,019 m ahead of the fixed drive axle and
    // 6,096 m out, passes on R3 = 9,4 m: sqrt(9.4² − 4.019²) − 6.096 + 2.075.
    (
        "ficha-portuario-kalmar-drg450",
        4.4765,
        "R1 - R3 = 8250 - 9400 mm",
    ),
    // Kenworth's body builder manual: the row of the next wheelbase up.
    (
        "ficha-camabaja-tracto-fontaine-55t",
        29.7 * 0.3048,
        "Turning Radius (ft) 29.7",
    ),
    // Spurkreis of the rear-wheel-drive van, read at the centre of the outer
    // front tyre: the contact point of the German definition, and the wider
    // reading.
    ("ficha-ambulancia-sprinter-419", 7.2, "Spurkreis 14,4 m"),
    // Ø 14,8–19,1 m para batallas de 3,45 a 4,8 m, leído al centro del
    // neumático: la dirección de la de 3,45 m, la menor, en la de 3,9 m.
    ("ficha-bomberos-rosenbauer-l32a-xs", 8.2446, "Ø 14,8–19,1 m"),
    // Ø 14,8–19,1 m para batallas de 3,45 a 4,8 m, leído al centro del
    // neumático: la dirección de la de 3,45 m, la menor, en la de 3,9 m.
    (
        "ficha-camion-recolector-econic-faun",
        8.2471,
        "Ø 14,8–19,1 m",
    ),
    (
        "ficha-camion-mixer-arocs-3236",
        11.4,
        "diámetro de giro 22,80 m",
    ),
    // LTN 1/20, Table 5-1: minimum turning circle of a solo upright cycle,
    // outer radius 1.65 m, read at the centre of the front tyre.
    ("ficha-bicicleta", 1.65, "radio exterior 1,65 m"),
    // Two-wheel steer. The sheet does not say where on the tyre its
    // kerb-to-kerb circle falls: read at the centre of the outer front tyre,
    // the wider turn. The four-wheel steer is checked in rear_steering.rs.
    (
        "ficha-barredora-schmidt-swingo-200",
        3.175,
        "diámetro entre soleras 6,350 m",
    ),
    (
        "ficha-bomberos-unimog-u5023-varus",
        8.2,
        "diámetro de giro 16,4 m",
    ),
    (
        "ficha-grua-tadano-gr-500exl",
        10.3,
        "radio de 10,3 m en modo de dos ruedas",
    ),
    (
        "ficha-horquilla-linde-h25d",
        1.249,
        "distancia mínima al centro de giro b13 = 0,659 m",
    ),
    (
        "ficha-minicargador-bobcat-s650",
        1.211,
        "radio con cucharón estándar 2,106 m",
    ),
    // R1 is the outer edge of the real 1,380 m drum. Each drawn drum is
    // 0,050 m wider a side, to cover the 50 mm offset between the frames,
    // so its outer edge passes at 4,370 + 0,050 m.
    (
        "ficha-rodillo-dynapac-cc1400-vi",
        4.42,
        "radio de giro exterior R1 = 4,370 m",
    ),
    (
        "ficha-manipulador-manitou-mt-625-h",
        3.3105,
        "radio exterior sobre neumáticos 3,3105 m",
    ),
    (
        "ficha-minero-cat-777-05",
        12.65,
        "diámetro delantero 25,3 m",
    ),
    ("ficha-minero-cat-798-ac", 16.2, "diámetro delantero 32,4 m"),
    (
        "ficha-moto-honda-crf250l",
        2.3,
        "radio mínimo de giro 2,3 m",
    ),
    ("ficha-moto-honda-pcx160", 1.9, "radio mínimo de giro 1,9 m"),
    ("ficha-moto-yamaha-mt03", 2.9, "radio de giro mínimo 2,9 m"),
    (
        "ficha-triciclo-honda-gyro-canopy",
        2.0,
        "radio mínimo de giro 2,0 m",
    ),
    // 4×4 without brake: 4,250 m with the optional standard front axle the
    // profile is drawn with, 4,500 m with the HD axle CASE fits as standard.
    // The wider one, read at the tyre centre (the sheet does not say where).
    (
        "ficha-retroexcavadora-case-580n-s2",
        4.5,
        "freno no aplicado 4.250 / 4.500 mm",
    ),
    // MFWD axle without brake. The sheet does not say where on the tyre its
    // kerb radius falls: read at the tyre centre, the wider turn.
    (
        "ficha-retroexcavadora-deere-310sl",
        4.02,
        "Curb-Turning Radius, With Brakes 3.52 m / 3.56 m, Without Brakes 4.02 m",
    ),
    ("yutong-e12", 10.0, "Diámetro de giro Min (m) 20"),
    // The E9's sheet does not publish its front track. Its angle is taken
    // from the published radius at the centre of the outer front tyre with
    // the narrowest plausible track, the E12's distance from the body side
    // (2,023 m), while the file keeps the widest one, flush with the side,
    // for the wheel traces: the outer edge then passes at
    // hypot(sqrt(R² − L²) − narrow/2 + track/2 + w/2, L), about 4 cm wider.
    ("yutong-e9", 8.1587, "radio < 8 m"),
    ("mercedes-benz-o500u", 10.5, "«Ø 21,0 m»"),
    // Irizar publishes a single turning diameter without saying what it
    // traces: read at the body, its corner turns capped by the EU ring
    // (`RING_CAP`).
    (
        "ficha-bus-irizar-ie-bus-12",
        10.687,
        "«Diámetro de giro» 21.374 mm",
    ),
    (
        "ficha-bus-irizar-ie-tram-18",
        11.89,
        "«Diámetro de giro» 23.780 mm",
    ),
    // The same diameter of the ie tram 12 m, read at the centre of the outer
    // front tyre (`AT_TYRE_CENTRE`): its rounded front keeps it inside the
    // legal ring (`RING_INSIDE`). With the narrowest plausible track for the
    // angle, the O 500 U's distance from the side (2,129 m), and the file's,
    // flush with the side (2,25 m), its tyre centre passes 5,0 cm wider than
    // R = 10,687 m.
    (
        "ficha-bus-irizar-ie-tram-12",
        10.7372,
        "«Diámetro de giro» 21.374 mm",
    ),
    // The eCitaro's sheet does not publish its front track. Its angle is
    // taken from the track circle at the centre of the outer front tyre with
    // the narrowest plausible track, the O 500 U's distance from the side
    // (2,129 m), while the file keeps the widest one, flush with the side
    // (2,23 m), for the wheel traces: the tyre centre then passes at
    // hypot(sqrt(R² − L²) − narrow / 2 + track / 2, L), 3,7 cm wider than
    // R = 8,529 m.
    (
        "ficha-bus-mercedes-benz-ecitaro",
        8.5655,
        "«Track circle minimal [mm]» 17.058",
    ),
    // The eCitaro G's rounded front (`FRONT_CORNERS`) puts its body circle
    // in command (`WALL`): its track circle, read at the centre of the outer
    // front tyre, only bounds its wheel.
    (
        "ficha-bus-mercedes-benz-ecitaro-g",
        9.58,
        "«Track circle minimal [mm]» 19.160",
    ),
    // IVECO France's sheets give the radii «entre trottoirs» (kerb to kerb)
    // and «entre murs» (wall to wall): the kerb radius, read at the centre
    // of the outer front tyre, governs.
    (
        "ficha-bus-iveco-urbanway-12-gnc",
        8.982,
        "«Rayon de braquage entre trottoirs» 8 982 mm",
    ),
    (
        "ficha-bus-iveco-urbanway-18-gnc",
        9.891,
        "«Rayon de braquage entre trottoirs» 9 891 mm",
    ),
    // The GX sheets give the front track as 2 090 mm in the table and as
    // «2087» under the front view: the angle is taken with the narrower (the
    // smaller angle) and the files keep the wider for the wheel traces, so
    // the tyre centre passes at hypot(sqrt(R² − L²) − 2,087 / 2 + 2,090 / 2,
    // L), 1,1 and 1,3 mm wider than R = 8,982 and 9,891 m.
    (
        "ficha-bus-heuliez-gx-337-elec",
        8.983,
        "«Rayon de braquage entre trottoirs» 8 982 mm",
    ),
    (
        "ficha-bus-heuliez-gx-437-elec",
        9.8922,
        "«Rayon de braquage entre trottoirs» 9 891 mm",
    ),
    // Bluebus publishes no track: its wall-to-wall radius governs (`WALL`).
    (
        "ficha-bus-bluebus-12",
        8.813,
        "«Rayon de braquage entre trottoirs» 8 813 mm",
    ),
    // Volvo's wheel radius, read at the centre of the outer front tyre with
    // the track of its RFS-L axle, and its corner radius put its rounded
    // front at ρ = 0,38 m (`FRONT_CORNERS`): the corner radius governs
    // (`WALL`), and the wheel passes outside its own radius.
    (
        "ficha-bus-volvo-7900-electric-articulated-18",
        10.725,
        "«Turning radius (outer front wheel) (mm)» 10725",
    ),
    // The Citaro K's track circle, read as the eCitaros': with the narrowest
    // plausible track (2,129 m) for the angle and the file's, flush with the
    // side (2,275 m), its tyre centre passes 5,4 cm wider than R = 6,569 m.
    (
        "ficha-bus-mercedes-benz-citaro-k",
        6.6234,
        "«Track circle minimal [mm]» 13,138",
    ),
    // Alexander Dennis's «Turning radius» does not say where it is measured.
    // The maintainer reads it at the body, for the diesel and the electric
    // buses alike (`BODY_ONLY`): read so, at their rounded fronts and with
    // the narrowest plausible track, the inner front wheel stays 0,1–3,1°
    // below ADL's published axle stops (55° and 53°), and ADL calls its
    // Enviro500's circle a «swept turning circle».
    (
        "ficha-bus-alexander-dennis-enviro400ev-londres",
        10.1,
        "«Turning radius» 10.1m",
    ),
    (
        "ficha-bus-alexander-dennis-enviro400ev",
        10.8,
        "«Turning radius» 10.8m",
    ),
    (
        "ficha-bus-alexander-dennis-enviro400-115",
        11.4,
        "11.4m (11.5m)",
    ),
    (
        "ficha-bus-alexander-dennis-enviro200-108",
        10.8,
        "10.8m (10.8m)",
    ),
    (
        "ficha-bus-alexander-dennis-enviro200-89",
        8.1,
        "8.1m (8.9m)",
    ),
    // Menarini publishes only the wall-to-wall diameter, traced by the body
    // (`BODY_ONLY`); the ZF RL 82 EC stop caps the Citymood 10's turn
    // (`AXLE_STOP`). Karsan, which built the Citymood 12, also gives its
    // kerb-to-kerb radius, read as the Citaro K's track circle: with the
    // narrowest plausible track (2,129 m) for the angle and the file's, flush
    // with the side (2,275 m), its tyre centre passes 5,3 cm wider than
    // R = 8,594 m; Menarini's diameter is its clearance.
    (
        "ficha-bus-menarini-citymood-10",
        8.578,
        "«Diametro minimo di volta tra muri (mm)» 17.156",
    ),
    (
        "ficha-bus-menarini-citymood-12",
        8.6472,
        "«Turning Radius (Kerb to kerb) (mm)» 8.594",
    ),
    (
        "ficha-bus-menarini-citymood-12e",
        10.754,
        "«Diametro minimo di volta tra muri (mm)» 21.508",
    ),
    // Karsan's radius of the Citymood 18 does not say where it is measured:
    // read at the centre of the tyre, the corner would leave the legal ring
    // (`RING_CAP`).
    (
        "ficha-bus-menarini-citymood-18",
        11.493,
        "«Turning Radius (mm)» 11.493",
    ),
    // Wrightbus publishes no turning figure for these two London buses: by a
    // declared exception, their turning circle comes from TfL's table of
    // London buses, read at the body (`BODY_ONLY`): read at the tyre, the New
    // Routemaster would leave the legal ring. TfL gives the StreetDeck one
    // circle for its short front (2,532 m) and its Stealth front (2,607 m, the
    // maker's sheet): its angle is taken with the short front, the smaller
    // one, so the model's longer front passes its outer front corner at
    // hypot(L + 2,607, sqrt(R² − (L + 2,532)²)), 5,9 cm outside R = 10,147 m.
    (
        "ficha-bus-wrightbus-streetdeck-106",
        10.2057,
        "«Turning circle» 20,294",
    ),
    (
        "ficha-bus-wrightbus-new-routemaster",
        10.9,
        "«Turning circle» 21,800",
    ),
    // The minimum turning radius of the Japanese type approval, which the
    // makers' sheets declare: measured at the centre of the outer front
    // tyre's contact and rounded up to the tenth (`AT_TYRE_CENTRE`). None of
    // them publishes a body radius.
    (
        "ficha-bus-isuzu-erga-lv290n5",
        8.3,
        "«最小回転半径（ｍ）» 8.3",
    ),
    (
        "ficha-bus-isuzu-erga-lv290q5",
        9.3,
        "«最小回転半径（ｍ）» 9.3",
    ),
    (
        "ficha-bus-isuzu-erga-mio-lr290j6",
        7.6,
        "«最小回転半径（ｍ）» 7.6",
    ),
    // Toyota's SORA sheet and Isuzu's drawing sheet of the Erga EV (主要図面,
    // box «アプローチ/デパーチャアングル＆タイヤ切角») also give the wheels'
    // lock, 53° inside and 39° outside: with the angle from 7,9 m the outer
    // wheel turns 39,17°.
    (
        "ficha-bus-isuzu-erga-ev-lv828l1",
        7.9,
        "«最小回転半径（ｍ）» 7.9",
    ),
    (
        "ficha-bus-toyota-sora-yv828la",
        7.9,
        "«最小回転半径（ｍ）» 7.9",
    ),
    (
        "ficha-bus-fuso-aero-star-mp38fkfw",
        8.3,
        "«最小回転半径» 8.3 m",
    ),
    (
        "ficha-bus-fuso-aero-star-mp38fmfw",
        9.2,
        "«最小回転半径» 9.2 m",
    ),
    // Volvo Buses México's radius of the outer front tyre does not say where
    // on the tyre (`AT_TYRE_CENTRE`); its bumper radius is a clearance
    // (`CLEARANCE`). With the narrowest plausible track for the angle, the
    // O 500 U's distance from the side (2,079 m on these 2,50 m buses), and
    // the file's, flush with the side (2,205 m), the tyre centre passes 4,7
    // and 4,8 cm wider than R = 9,0 and 8,0 m.
    (
        "ficha-bus-volvo-access-euro-6",
        9.0466,
        "«Radio de giro (exterior, llanta delantera) (mm)» 9,000",
    ),
    (
        "ficha-bus-volvo-procity-euro-6",
        8.0479,
        "«Radio de giro (exterior, llanta delantera) (mm)» 8,000",
    ),
    // Eletra publishes no turning figure: its buses take the «Entre guias»
    // (kerb-to-kerb) circle of the Mercedes-Benz do Brasil chassis they are
    // built on, which does not say where on the tyre (`AT_TYRE_CENTRE`); the
    // chassis's «Entre paredes» circle is a clearance (`CLEARANCE`). With the
    // narrowest plausible track for the angle (2,094 m, the narrower that
    // Mercedes-Benz publishes for the O 500 U's front axle; on the others,
    // 0,421 m inside the chassis's rear-view width, the larger of the O 500
    // U's two gaps between its width and its front track, 0,421 m in front
    // view and 0,370 m in rear view, for the narrower track) and the
    // file's (2,101 m, the wider; flush with the side), the tyre centre passes
    // 2,9 mm, 7,9 cm and 7,7 cm wider than R = 10,5, 10,5 and 9,8 m.
    (
        "ficha-bus-eletra-basico-piso-baixo",
        10.5028,
        "«Entre guias Ø 21,0 m»",
    ),
    (
        "ficha-bus-eletra-basico-piso-alto",
        10.5792,
        "«Entre guias Ø 21,0 m»",
    ),
    ("ficha-bus-eletra-escolar", 9.8768, "«Entre guias Ø 19,6 m»"),
    ("redevu-auto-468", 7.55, "rueda delantera exterior 7,55 m"),
    ("redevu-auto-579", 7.31, "rueda delantera exterior 7,31 m"),
    (
        "redevu-bus-interurbano",
        13.48,
        "rueda delantera exterior 13,48 m",
    ),
    (
        "redevu-camion-2-ejes",
        12.62,
        "rueda delantera exterior 12,62 m",
    ),
    (
        "redevu-bus-clase-a",
        11.64,
        "rueda delantera exterior 11,64 m",
    ),
    (
        "redevu-bus-clase-b",
        13.42,
        "rueda delantera exterior 13,42 m",
    ),
    (
        "redevu-bus-articulado-clase-c",
        11.88,
        "rueda delantera exterior 11,88 m",
    ),
    ("aashto-wb-12", 12.16, "radio mínimo de diseño 12,16 m"),
    ("aashto-wb-19", 13.66, "radio mínimo de diseño 13,66 m"),
    ("aashto-wb-20", 13.66, "radio mínimo de diseño 13,66 m"),
    (
        "redevu-tracto-semirremolque",
        13.62,
        "rueda delantera exterior 13,62 m",
    ),
    ("aashto-bus-12", 12.70, "radio mínimo de diseño 12,70 m"),
    ("aashto-su-12", 15.60, "radio mínimo de diseño 15,60 m"),
    ("aashto-mh", 12.11, "radio mínimo de diseño 12,11 m"),
    ("aashto-p-t", 10.03, "radio mínimo de diseño 10,03 m"),
    ("aashto-p-b", 7.26, "radio mínimo de diseño 7,26 m"),
    ("aashto-mh-b", 15.19, "radio mínimo de diseño 15,19 m"),
    (
        "dg2018-b2",
        12.80,
        "radio mínimo de la rueda exterior 12,80 m",
    ),
    (
        "dg2018-b3-1",
        13.70,
        "radio mínimo de la rueda exterior 13,70 m",
    ),
    (
        "dg2018-b4-1",
        13.70,
        "radio mínimo de la rueda exterior 13,70 m",
    ),
    (
        "dg2018-ba-1",
        12.80,
        "radio mínimo de la rueda exterior 12,80 m",
    ),
    (
        "dg2018-t2s1",
        13.70,
        "radio mínimo de la rueda exterior 13,70 m",
    ),
    (
        "dg2018-c2r1",
        12.80,
        "radio mínimo de la rueda exterior 12,80 m",
    ),
    (
        "dg2018-t3s2s2",
        13.70,
        "radio mínimo de la rueda exterior 13,70 m",
    ),
    (
        "dg2018-t3s2s1s2",
        13.70,
        "radio mínimo de la rueda exterior 13,70 m",
    ),
    ("dg2018-t3s3", 13.70, "radio mínimo de giro 13,70 m"),
    // Guía de nudos viarios, Tabla 2.3-D: at the centre of the steering
    // axle (`AT_STEER_AXLE_CENTRE`).
    ("es31ic-turismo", 6.80, "radio mínimo 6,80 m"),
    ("es31ic-furgon", 7.50, "radio mínimo 7,50 m"),
    ("es31ic-autobus-rigido", 10.50, "radio mínimo 10,50 m"),
    ("es31ic-autobus-articulado", 11.35, "radio mínimo 11,35 m"),
    ("es31ic-camion-ligero", 9.10, "radio mínimo 9,10 m"),
    ("es31ic-vehiculo-articulado", 10.30, "radio mínimo 10,30 m"),
    ("es31ic-tren-de-carretera", 10.35, "radio mínimo 10,35 m"),
    // 道路構造令, art. 4, which does not say where it measures: at the centre
    // of the outer front tyre, where the 保安基準, art. 6, measures the 12 m
    // limit of every vehicle (`AT_TYRE_CENTRE`).
    ("jp-kozorei-turismo", 6.0, "«最小回転半径» 6"),
    ("jp-kozorei-vehiculo-pequeno", 7.0, "«最小回転半径» 7"),
    ("jp-kozorei-camion", 12.0, "«最小回転半径» 12"),
    ("jp-kozorei-semirremolque", 12.0, "«最小回転半径» 12"),
    // 도로구조규칙, art. 5: at the centre line of the outer front wheel, as
    // its commentary (해설, p. 51) says (`AT_TYRE_CENTRE`).
    ("kr-gujo-turismo", 6.0, "«최소회전 반지름» 6,0"),
    ("kr-gujo-vehiculo-pequeno", 7.0, "«최소회전 반지름» 7,0"),
    ("kr-gujo-camion", 12.0, "«최소회전 반지름» 12,0"),
    ("kr-gujo-semirremolque", 12.0, "«최소회전 반지름» 12,0"),
    // 公路路线设计规范 (JTG D20-2017), figures 10-5, 10-6 and 10-8: Rc, the
    // radius of the centre of the axle, drawn to the steering axle
    // (`AT_STEER_AXLE_CENTRE`).
    ("cn-jtg-d20-turismo", 7.29, "«Rc» 7,29 m"),
    ("cn-jtg-d20-camion", 12.40, "«Rc» 12,40 m"),
    ("cn-jtg-d20-bus-articulado", 9.36, "«Rc» 9,36 m"),
    // SCT manual (2018), Figures III.9 and III.11 to III.14: the radius of the
    // outer front wheel's path. Each figure also prints its CTR, the radius
    // of the centre of the front axle, as AASHTO's Table 2-5b does: read as
    // AASHTO's, at the outer edge, with the angle from the CTR (tests/sct.rs).
    ("mx-sct-c", 15.72, "«Radio de giro mínimo = 15.72 m»"),
    ("mx-sct-de-1890", 13.72, "«Radio de giro mínimo = 13.72 m»"),
    ("mx-sct-de-1980", 13.72, "«Radio de giro mínimo = 13.72 m»"),
    ("mx-sct-de-2545", 13.72, "«Radio de giro mínimo = 13.72 m»"),
    ("mx-sct-de-2970", 15.72, "«Radio de giro mínimo = 15.72 m»"),
    // DNIT's IPR 740 (2010), Tabela 25 and Figuras 46 to 60: the radius of the
    // outer front wheel («Raio mín. da roda externa dianteira»), whose path
    // its templates draw at the outer face of the outer front tyre (p. 180),
    // to two decimals in the figures. Each vehicle also has its RED, the
    // radius of the centre of the front axle, which gives a larger angle: the
    // wheel's radius governs, and tests/dnit.rs checks that the centre of the
    // front axle does not turn inside the RED.
    ("br-dnit-vp", 7.30, "«7,30m»"),
    ("br-dnit-co", 12.80, "«12,80m»"),
    ("br-dnit-o", 12.80, "«12,80m»"),
    ("br-dnit-or", 13.80, "«Raio mín. externo = 13,80 m»"),
    ("br-dnit-ca", 13.74, "«Raio mín. externo = 13,74 m»"),
    ("br-dnit-bt7", 13.74, "«Raio mín. ext = 13,74 m»"),
    ("br-dnit-cg", 13.74, "«Raio mín. externo = 13,74 m»"),
    ("br-dnit-bt9", 14.81, "«Raio mín. externo = 14,81 m»"),
    ("br-dnit-btl", 16.61, "«Raio mín. externo = 16,61 m»"),
    // Austroads' AP-G34-23 (2023), Appendix A: the smallest radius of each
    // vehicle's own templates, measured to the outside front steer wheel (§1
    // and §4) without saying where on the tyre. By the maintainer's decision
    // (2026-12-21) it is read at the outer edge of the tyre, as ADR 43/04
    // measures its turning circle, and it is not full lock (§3.1). The car
    // towing a trailer turns with its 12.5 m template, not with the car's
    // 6.3 m; the A-double and the B-triple, with their 15 m templates, the
    // only ones they have under 20 m.
    ("au-austroads-automovil", 6.3, "«6.3 m radius»"),
    (
        "au-austroads-automovil-remolque",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    (
        "au-austroads-vehiculo-servicio",
        9.0,
        "«9 m radius, 5 km/h»",
    ),
    (
        "au-austroads-camion-bus-rigido",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    (
        "au-austroads-bus-rigido-largo",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    (
        "au-austroads-bus-articulado",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    (
        "au-austroads-semirremolque",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    (
        "au-austroads-semirremolque-largo",
        12.5,
        "«12.5 m radius, 5 km/h»",
    ),
    ("au-austroads-bitren-25", 12.5, "«12.5 m radius, 5 km/h»"),
    ("au-austroads-bitren-26", 12.5, "«12.5 m radius, 5 km/h»"),
    (
        "au-austroads-tren-tipo-1",
        15.0,
        "«15 m radius, 5 to 15 km/h»",
    ),
    ("au-austroads-tritren", 15.0, "«15 m radius, 5 to 15 km/h»"),
    // New Zealand's RTS 18 (2007), sheets 1, 6, 10 and 14 of its tracking
    // curves: the smallest radius of each vehicle's sheets, traced by the
    // outer front corner of its body (`BODY_ONLY`).
    ("nz-rts18-camion-mediano", 10.0, "«10m radius»"),
    ("nz-rts18-camion-grande", 12.5, "«12.5m radius»"),
    ("nz-rts18-semirremolque", 12.5, "«12.5m radius»"),
    ("nz-rts18-bus-turismo", 12.5, "«12.5m radius»"),
    // Sweden's VGU (Trafikverket, 2024:148), Figures 3.6 to 3.23: the
    // «Vändradie» each one prints. On a rigid vehicle and on the articulated
    // bus, the front corner of the body traces it (`BODY_ONLY`): only there
    // do the figures' own dimensions give the swept width («körvidd»)
    // printed beside it. The others' is another turn's (`OWN_TEST`).
    ("se-vgu-automovil", 5.6, "«Vändradie 5,6 m med körvidd"),
    (
        "se-vgu-automovil-casa-rodante",
        13.5,
        "«Vändradie 13,5 m med körvidd",
    ),
    ("se-vgu-minibus", 7.5, "«Vändradie 7,5 m med körvidd"),
    (
        "se-vgu-camion-cisterna",
        10.0,
        "«Vändradie 10,0 m med körvidd",
    ),
    (
        "se-vgu-camion-pesado",
        12.0,
        "«Vändradie 12,0 m med körvidd",
    ),
    ("se-vgu-bus-urbano", 12.0, "«Vändradie 12,0 m med körvidd"),
    ("se-vgu-bus-largo", 12.5, "«Vändradie 12,5 m med körvidd"),
    ("se-vgu-bus-3-ejes", 14.0, "«Vändradie 14,0 m med körvidd"),
    (
        "se-vgu-bus-3-ejes-direccional",
        13.0,
        "«Vändradie 13,0 m med körvidd",
    ),
    (
        "se-vgu-bus-articulado",
        12.0,
        "«Vändradie 12,0 m med körvidd",
    ),
    (
        "se-vgu-semirremolque",
        17.0,
        "«Vändradie 17,0 m med körvidd",
    ),
    (
        "se-vgu-camion-forestal",
        17.0,
        "«Vändradie 17,0 m med körvidd",
    ),
    (
        "se-vgu-tractor-agricola",
        15.0,
        "«Vändradie 15,0 m med körvidd",
    ),
    (
        "se-vgu-tren-modular-25",
        17.0,
        "«Vändradie 17,0 m med körvidd",
    ),
    (
        "se-vgu-tren-modular-34",
        18.5,
        "«Vändradie 18,5 m med körvidd",
    ),
    ("se-vgu-cama-baja", 18.5, "«Vändradie 18,5 m med körvidd"),
    (
        "se-vgu-bomberos-escala",
        13.0,
        "«Vändradie 13,0 m med körvidd",
    ),
    ("se-vgu-quitanieves", 12.0, "«Vändradie 12,0 m med körvidd"),
    // Finland's guide of intersections (Väylävirasto, VO 6/2026), Table 2:
    // the radius of the centre of the front axle in the driving modes B to D,
    // close to the tightest with which the vehicle turns without stopping.
    (
        "fi-vayla-automovil",
        6.0,
        "fila «Ha»: 8 m con el modo de conducción A y 6 m con los modos B a D",
    ),
    (
        "fi-vayla-camion",
        8.0,
        "fila «Ka»: 10 m con el modo de conducción A y 8 m con los modos B a D",
    ),
    (
        "fi-vayla-bus",
        10.0,
        "fila «La»: 12 m con el modo de conducción A y 10 m con los modos B a D",
    ),
    (
        "fi-vayla-tren-modular",
        10.0,
        "fila «Kam»: 12 m con el modo de conducción A y 10 m con los modos B a D",
    ),
    (
        "fi-vayla-camion-remolque",
        11.0,
        "fila «Kap/Kapp+p»: 13 m con el modo de conducción A y 11 m con los modos B a D",
    ),
    (
        "fi-vayla-semirremolque-remolque",
        11.0,
        "fila «Kap/Kapp+p»: 13 m con el modo de conducción A y 11 m con los modos B a D",
    ),
    // Poland's WR-D-31-1 (2022), Table 5.4.1: the smallest outer turning
    // radius, traced by the wheels («śladu kół»). It does not say where on
    // the tyre, and it is read at its outer edge, which the plates draw at
    // the side of the body.
    (
        "pl-wrd31-automovil",
        7.35,
        "«Minimalny zewnętrzny promień skrętu» 7,35 m",
    ),
    (
        "pl-wrd31-camion-municipal",
        9.15,
        "«Minimalny zewnętrzny promień skrętu» 9,15 m",
    ),
    (
        "pl-wrd31-semirremolque",
        12.0,
        "«Minimalny zewnętrzny promień skrętu» 12,00 m",
    ),
    (
        "pl-wrd31-camion",
        11.0,
        "«Minimalny zewnętrzny promień skrętu» 11,00 m",
    ),
    (
        "pl-wrd31-camion-remolque",
        12.25,
        "«Minimalny zewnętrzny promień skrętu» 12,25 m",
    ),
    (
        "pl-wrd31-tractor-agricola",
        7.25,
        "«Minimalny zewnętrzny promień skrętu» 7,25 m",
    ),
    (
        "pl-wrd31-bus-2-ejes",
        10.5,
        "«Minimalny zewnętrzny promień skrętu» 10,50 m",
    ),
    (
        "pl-wrd31-bus-3-ejes",
        10.5,
        "«Minimalny zewnętrzny promień skrętu» 10,50 m",
    ),
    (
        "pl-wrd31-bus-articulado",
        12.0,
        "«Minimalny zewnętrzny promień skrętu» 12,00 m",
    ),
    // Norway's N100 (2026), Tabell 5.1.2—1: the turning radius of each design
    // vehicle, which the standard says the outer front corner of its body
    // traces (`BODY_ONLY`).
    ("no-n100-automovil", 6.0, "«Svingradius» 6,00 m"),
    ("no-n100-camion-pequeno", 10.0, "«Svingradius» 10,00 m"),
    ("no-n100-camion", 12.0, "«Svingradius» 12,00 m"),
    ("no-n100-bus-3-ejes", 12.5, "«Svingradius» 12,50 m"),
    ("no-n100-camion-remolque", 12.5, "«Svingradius» 12,50 m"),
    ("no-n100-tren-modular", 13.5, "«Svingradius» 13,5 m"),
    // Taiwan's 公路路線設計規範 (2026), Figures 1.5.1 to 1.5.6: the smallest
    // radius of the outer front wheel, read at its outer face. Only there do
    // the figures' other two radii, of the front corner and of the inner rear
    // wheel, come out too (tests/motc.rs).
    ("tw-motc-automovil", 7.5, "«左前輪最小轉向半徑», R = 7,50 m"),
    ("tw-motc-camion", 13.0, "«左前輪最小轉向半徑», R = 13,00 m"),
    ("tw-motc-bus", 13.0, "«左前輪最小轉向半徑», R = 13,00 m"),
    (
        "tw-motc-semirremolque-wb12",
        13.0,
        "«左前輪最小轉向半徑», R = 13,00 m",
    ),
    (
        "tw-motc-semirremolque-wb15",
        14.0,
        "«左前輪最小轉向半徑», R = 14,00 m",
    ),
    (
        "tw-motc-doble-semirremolque-wb18",
        14.0,
        "«左前輪最小轉向半徑», R = 14,00 m",
    ),
    // AASHTO's design vehicles that Paraguay's Manual de Carreteras (2019)
    // reproduces from the edition of 2011, Figuras 3.1_111 to 3.1_127: the
    // radius of the outer front wheel. The CITY-BUS's figure prints 12,80 m
    // and 41.6 ft, 12,68 m, the one its centreline radius asks for.
    ("aashto-p", 7.26, "radio mínimo de giro 7,26 m"),
    ("aashto-su-9", 12.73, "radio mínimo de giro 12,73 m"),
    ("aashto-bus-14", 13.40, "radio mínimo de giro 13,40 m"),
    ("aashto-city-bus", 12.68, "y en pies 41,6 (12,68 m)"),
    ("aashto-s-bus-11", 11.75, "radio mínimo de giro 11,75 m"),
    ("aashto-s-bus-12", 11.92, "radio mínimo de giro 11,92 m"),
    ("aashto-a-bus", 12.0, "radio mínimo de giro 12,00 m"),
    ("aashto-wb-28d", 24.98, "radio mínimo de giro 24,98 m"),
    ("aashto-wb-33d", 18.25, "radio mínimo de giro 18,25 m"),
    // British Columbia's supplement to the TAC guide (2019), Tables 720.A and
    // 720.C: «minimum radius of outside front wheel». For the over-length
    // ones, the radius at the centre of the front axle, of which they have two,
    // for a 90° and for a 180° turn: the smaller is the stop of their wheels.
    (
        "ca-bc-camion-maderero",
        13.6,
        "13,6 m, «minimum radius of outside front wheel»",
    ),
    (
        "ca-bc-tracto-maderero",
        13.6,
        "13,6 m, «minimum radius of outside front wheel»",
    ),
    (
        "ca-bc-semirremolque-wb15",
        13.7,
        "13,7 m, «minimum radius of outside front wheel»",
    ),
    (
        "ca-bc-semirremolque-wb24",
        13.0,
        "13,0 m en el centro del eje",
    ),
    ("ca-bc-doble-rmd31", 11.9, "11,9 m en el centro del eje"),
    ("ca-bc-doble-rmd32", 11.9, "11,9 m en el centro del eje"),
    ("ca-bc-doble-tpd41", 13.4, "13,4 m en el centro del eje"),
    // Hong Kong's Transport Planning and Design Manual (2026), Diagrams
    // 2.2.3.1 to 2.2.3.11: the middle circle, «kerb to kerb», that of the
    // outer front wheel.
    ("hk-tpdm-automovil", 6.4, "«DIA. 12800»"),
    ("hk-tpdm-automovil-grande", 6.86, "«R 6860»"),
    ("hk-tpdm-bus-ligero", 7.3, "«R 7300»"),
    ("hk-tpdm-bus-turismo-bedford", 10.0, "«10000»"),
    ("hk-tpdm-bus-turismo-austin", 10.06, "«10060»"),
    ("hk-tpdm-bus-fleetline", 9.45, "«9450»"),
    ("hk-tpdm-bus-metro", 10.86, "«10860»"),
    ("hk-tpdm-bus-12", 11.8, "«11800»"),
    ("hk-tpdm-camion-reparto", 9.15, "«DIA. 18300»"),
    ("hk-tpdm-bomberos", 11.0, "«DIA. 22000»"),
    ("hk-tpdm-contenedor", 11.65, "«R 11650»"),
    // Kenya's RDM 1.3 (2025), Table 3.3: the minimum turning radius, which
    // its Figures 3.5 to 3.7 draw as the path of the outer front wheel.
    (
        "ke-rdm-utilitario",
        7.3,
        "«Minimum turning radius (m)», 7,3",
    ),
    ("ke-rdm-bus", 12.8, "«Minimum turning radius (m)», 12,8"),
    (
        "ke-rdm-bus-articulado",
        12.1,
        "«Minimum turning radius (m)», 12,1",
    ),
    ("ke-rdm-camion", 12.8, "«Minimum turning radius (m)», 12,8"),
    (
        "ke-rdm-semirremolque-15",
        13.7,
        "«Minimum turning radius (m)», 13,7",
    ),
    (
        "ke-rdm-semirremolque-18",
        13.7,
        "«Minimum turning radius (m)», 13,7",
    ),
    (
        "ke-rdm-camion-remolque",
        12.0,
        "«Minimum turning radius (m)», 12,0",
    ),
    (
        "ke-rdm-interlink",
        12.0,
        "«Minimum turning radius (m)», 12,0",
    ),
    (
        "ke-rdm-semirremolque-22",
        13.7,
        "«Minimum turning radius (m)», 13,7",
    ),
    // The Dutch scooter: half of the larger of the turning circles CROW prints
    // for it, a diameter. The other vehicles of the Netherlands turn at the
    // angle of the request (`NO_RADIUS`).
    (
        "nl-crow-scooter-movilidad",
        1.5,
        "«draaicirkel» de 2,60 a 3,00 m",
    ),
    // Indonesia's PDGJ (2021), Tabel 5-9: the RPK, the radius of the centre
    // of the front axle.
    ("id-pdgj-automovil", 4.72, "«RPK» 4,72"),
    ("id-pdgj-minibus-5", 5.61, "«RPK» 5,61"),
    ("id-pdgj-minibus-6", 6.72, "«RPK» 6,72"),
    ("id-pdgj-bomberos-2-ejes", 6.66, "«RPK» 6,66"),
    ("id-pdgj-bus-urbano-7", 5.81, "«RPK» 5,81"),
    ("id-pdgj-bus-7", 5.88, "«RPK» 5,88"),
    ("id-pdgj-bus-8", 5.99, "«RPK» 5,99"),
    ("id-pdgj-camion-9", 7.9, "«RPK» 7,90"),
    ("id-pdgj-camion-8", 6.69, "«RPK» 6,69"),
    ("id-pdgj-bomberos-3-ejes", 8.17, "«RPK» 8,17"),
    ("id-pdgj-bus-urbano-12", 9.33, "«RPK» 9,33"),
    ("id-pdgj-camion-3-ejes", 10.06, "«RPK» 10,06"),
    ("id-pdgj-camion-12", 10.27, "«RPK» 10,27"),
    ("id-pdgj-bus-12", 9.03, "«RPK» 9,03"),
    ("id-pdgj-semirremolque-4-ejes", 9.81, "«RPK» 9,81"),
    ("id-pdgj-semirremolque-6-ejes", 10.24, "«RPK» 10,24"),
    // Ireland's DN-GEO-03060 (2023), Appendix A: the kerb-to-kerb radius, at
    // the outer edge of the outer front tyre, or, on the bus and the truck, the
    // wall-to-wall one, at the outer front corner of the body.
    (
        "ie-dngeo-automovil",
        5.78,
        "«Curb to Curb Turning Radius», 5,780 m",
    ),
    (
        "ie-dngeo-bus",
        10.771,
        "«Wall to Wall Turning Radius», 10,771 m",
    ),
    (
        "ie-dngeo-bus-articulado",
        11.5,
        "«Curb to Curb Turning Radius», 11,500 m",
    ),
    (
        "ie-dngeo-camion",
        12.5,
        "«Wall to Wall Turning Radius», 12,500 m",
    ),
    (
        "ie-dngeo-semirremolque",
        6.55,
        "«Curb to Curb Turning Radius», 6,550 m",
    ),
    (
        "ie-dngeo-camion-remolque",
        10.0,
        "«Curb to Curb Turning Radius», 10,000 m",
    ),
    // Latvia's guide (LVC, 2025), B.1. tabula: the outer turning radius,
    // traced by the outer front corner of the body.
    (
        "lv-lvc-automovil",
        5.85,
        "«Pagrieziena ārējais rādiuss» 5,85",
    ),
    ("lv-lvc-furgon", 7.65, "«Pagrieziena ārējais rādiuss» 7,65"),
    (
        "lv-lvc-camion-2-ejes",
        9.46,
        "«Pagrieziena ārējais rādiuss» 9,46",
    ),
    (
        "lv-lvc-camion-3-ejes",
        10.3,
        "«Pagrieziena ārējais rādiuss» 10,30",
    ),
    (
        "lv-lvc-camion-recolector",
        10.25,
        "«Pagrieziena ārējais rādiuss» 10,25",
    ),
    ("lv-lvc-bus-12", 10.5, "«Pagrieziena ārējais rādiuss» 10,50"),
    (
        "lv-lvc-bus-13",
        11.25,
        "«Pagrieziena ārējais rādiuss» 11,25",
    ),
    (
        "lv-lvc-bus-15",
        11.95,
        "«Pagrieziena ārējais rādiuss» 11,95",
    ),
    (
        "lv-lvc-bus-articulado",
        11.4,
        "«Pagrieziena ārējais rādiuss» 11,40",
    ),
    (
        "lv-lvc-semirremolque",
        7.9,
        "«Pagrieziena ārējais rādiuss» 7,90",
    ),
    (
        "lv-lvc-camion-remolque",
        10.3,
        "«Pagrieziena ārējais rādiuss» 10,30",
    ),
    // Israel's guidelines for urban streets (Hanchayot, 2020), Table 2.1: the
    // largest outer turning radius, which Figures 2.2 to 2.10 draw to the outer
    // path of the body.
    (
        "il-hanchayot-automovil",
        6.85,
        "«רדיוס סיבוב חיצוני מרבי», 6,85",
    ),
    (
        "il-hanchayot-vehiculo-servicio",
        9.5,
        "«רדיוס סיבוב חיצוני מרבי», 9,50",
    ),
    (
        "il-hanchayot-camion",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    ("il-hanchayot-bus", 12.5, "«רדיוס סיבוב חיצוני מרבי», 12,50"),
    (
        "il-hanchayot-bus-articulado",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    (
        "il-hanchayot-bus-articulado-largo",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    (
        "il-hanchayot-semirremolque-wb12",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    (
        "il-hanchayot-semirremolque-wb15",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    (
        "il-hanchayot-camion-remolque",
        12.5,
        "«רדיוס סיבוב חיצוני מרבי», 12,50",
    ),
    // South Africa's Red Book (2000), Table 7.3: the minimum turning radius,
    // read at the outer edge of the outer front wheel (tests/red_book.rs). A
    // drawing of the Johannesburg Roads Agency puts the car's 6,2 m at the front
    // bumper (CLEARANCE).
    ("za-redbook-automovil", 6.2, "«Min radius (m)», 6,2"),
    ("za-redbook-camion", 12.8, "«Min radius (m)», 12,8"),
    ("za-redbook-bus", 13.1, "«Min radius (m)», 13,1"),
    ("za-redbook-camion-remolque", 14.0, "«Min radius (m)», 14,0"),
    ("za-redbook-semirremolque", 13.7, "«Min radius (m)», 13,7"),
    // Czechia's Metodika (Brno, 2015), Tabulka 1, p. 7: the outer turning
    // radius of the vehicle's outline.
    (
        "cz-metodika-automovil",
        5.85,
        "«Obrysový poloměr zatáčení vnější (m)», 5,85",
    ),
    (
        "cz-metodika-camion",
        10.05,
        "«Obrysový poloměr zatáčení vnější (m)», 10,05",
    ),
    (
        "cz-metodika-semirremolque",
        7.9,
        "«Obrysový poloměr zatáčení vnější (m)», 7,90",
    ),
    (
        "cz-metodika-bus-3-ejes",
        11.95,
        "«Obrysový poloměr zatáčení vnější (m)», 11,95",
    ),
    // Slovakia's design vehicles: the radius that the templates of the study
    // RÚ 3/2012 of the Slovenská správa ciest draw to the outer front corner of
    // the body, printed or, on the three-axle truck and the truck with trailer,
    // read to scale; and, on the tractor-semitrailer of the TP 73 6102, that of
    // the centre of the front axle, read on its Obrázok 48 a).
    ("sk-ssc-automovil", 5.0, "«R5»"),
    ("sk-ssc-furgon", 6.23, "«R6,23»"),
    ("sk-ssc-camion-2-ejes", 8.15, "«R8,15»"),
    (
        "sk-ssc-camion-3-ejes",
        9.2,
        "9,2 m de radio, leídos a escala",
    ),
    ("sk-ssc-bus", 11.1, "«R11,1»"),
    ("sk-ssc-bus-articulado", 11.25, "«R11,25»"),
    (
        "sk-ssc-camion-remolque",
        10.3,
        "10,3 m de radio, leídos a escala",
    ),
    (
        "sk-ssc-semirremolque",
        8.3,
        "8,3 m de radio, leídos a escala",
    ),
    // Iceland's Veghönnunarreglur, part 01 (2010), the turning plates of pp. 1-9
    // to 1-17: the arrow of the outer radius ends on the path of the outer front
    // wheel's outer face or, on the car's plate, on that of its front corner.
    ("is-vhr-automovil", 5.97, "«5.97 m»"),
    ("is-vhr-camion-pequeno", 9.98, "«9.98 m»"),
    ("is-vhr-camion", 12.48, "«12.48 m»"),
    ("is-vhr-bus-3-ejes", 12.5, "«12.50 m»"),
    ("is-vhr-bus-articulado", 12.5, "«12.50 m»"),
    ("is-vhr-semirremolque-16", 12.45, "«12.45 m»"),
    ("is-vhr-semirremolque-18", 12.48, "«12.48 m»"),
    ("is-vhr-camion-remolque-22", 12.5, "«12.50 m»"),
    ("is-vhr-camion-remolque-25", 12.49, "«12.49 m»"),
    // Ghana's Road Design Guide 2023, Figures 5.42 to 5.48: the CTR, the
    // «Centreline turning radius at front axle».
    ("gh-rdg-automovil", 5.8, "«CTR = 5.8m»"),
    ("gh-rdg-furgon", 6.4, "«CTR = 6.4m»"),
    ("gh-rdg-camion-9", 11.6, "«CTR = 11.6m»"),
    ("gh-rdg-camion-12", 14.5, "«CTR = 14.5m»"),
    ("gh-rdg-bus-12", 11.5, "«CTR = 11.5m»"),
    ("gh-rdg-semirremolque-17", 12.5, "«CTR = 12.50m»"),
    ("gh-rdg-semirremolque-21", 12.5, "«CTR = 12.50m»"),
    // Honduras's manual (SOPTRAVI, 1996), Gráficos 3-I-13 to 3-I-16: the
    // «Radio de giro», read at the outer face of the outer front wheel, which the
    // plates draw at the side of the body.
    ("hn-soptravi-automovil", 7.3, "«7.3 m» «Radio de giro»"),
    ("hn-soptravi-bus", 12.8, "«12.8 m Radio de giro»"),
    (
        "hn-soptravi-semirremolque-t2-s2",
        12.2,
        "«12.2 m Radio de giro»",
    ),
    (
        "hn-soptravi-semirremolque-t3-s2",
        13.7,
        "«13.7 Radio de giro»",
    ),
    // Croatia's guide on roundabouts (Hrvatske ceste, 2014), Dodatak D, p. 1:
    // the outer radius of the full circle that its vehicles run, measured at
    // their front bumper.
    ("hr-hc-semirremolque", 12.5, "«vanjskog polumjera 12.50 m»"),
    (
        "hr-hc-camion-remolque-ejes-centrales",
        12.5,
        "«vanjskog polumjera 12.50 m»",
    ),
    (
        "hr-hc-camion-remolque",
        12.5,
        "«vanjskog polumjera 12.50 m»",
    ),
    // Armenia's HHShN 32-01 (2022), Table 68: the minimum turning radius, which
    // its note 6 gives to the path of the front wheel.
    (
        "am-hhshn-automovil",
        6.55,
        "«Շրջադարձի նվազագույն շառավիղը, մ», 6,55",
    ),
    (
        "am-hhshn-bus",
        10.32,
        "«Շրջադարձի նվազագույն շառավիղը, մ», 10,32",
    ),
    (
        "am-hhshn-camion",
        11.07,
        "«Շրջադարձի նվազագույն շառավիղը, մ», 11,07",
    ),
    (
        "am-hhshn-semirremolque",
        9.69,
        "«Շրջադարձի նվազագույն շառավիղը, մ», 9,69",
    ),
    (
        "am-hhshn-camion-remolque",
        12.06,
        "«Շրջադարձի նվազագույն շառավիղը, մ», 12,06",
    ),
    // Mozambique's manual (ANE, 2019), Tabela 4-1: the minimum turning radius,
    // which its Figuras 4-1 and 4-3 draw as the path of the outer front wheel.
    ("mz-ane-utilitario", 7.3, "«Raio de giro mínimo (m)», 7,3"),
    ("mz-ane-camion", 12.8, "«Raio de giro mínimo (m)», 12,8"),
    ("mz-ane-bus", 12.8, "«Raio de giro mínimo (m)», 12,8"),
    (
        "mz-ane-semirremolque",
        13.7,
        "«Raio de giro mínimo (m)», 13,7",
    ),
    // Ukraine's HBN V.2.3-37641918-555:2016, Table 4.2 (p. 10): the smaller of
    // the two radii of each vehicle (Rп). The standard defines it at the inner
    // side of the swept path, where the car and the truck are read
    // (`OWN_TEST`); the widths it prints for the other four put it at the
    // centre of the front axle (`AT_STEER_AXLE_CENTRE`).
    ("ua-hbn-automovil", 6.0, "«Радіус повороту (Rп)» 6,0"),
    ("ua-hbn-camion", 8.0, "«Радіус повороту (Rп)» 8,0"),
    ("ua-hbn-bus-2-ejes", 10.0, "«Радіус повороту (Rп)» 10,0"),
    ("ua-hbn-bus-3-ejes", 11.0, "«Радіус повороту (Rп)» 11,0"),
    (
        "ua-hbn-camion-remolque-22",
        10.0,
        "«Радіус повороту (Rп)» 10,0",
    ),
    (
        "ua-hbn-camion-remolque-25",
        10.0,
        "«Радіус повороту (Rп)» 10,0",
    ),
    // California's HDM (2023), Figures 404.5A, C and E to G: the printed radius, in
    // feet, is that of the outer front wheel where the curve begins.
    ("us-ca-hdm-semirremolque-staa", 17.117568, "56.16 ft"),
    ("us-ca-hdm-semirremolque-legal", 15.05712, "49.4 ft"),
    ("us-ca-hdm-bus-12", 12.92352, "42.4 ft"),
    ("us-ca-hdm-bus-14", 13.74648, "45.1 ft"),
    ("us-ca-hdm-bus-articulado", 12.13104, "39.8 ft"),
    // Alberta's Highway Geometric Design Guide (chapter D, August 1999), Table
    // D.5: the smallest turning radius, at the outer edge of the outer front
    // tyre, where its text and its templates put it.
    ("ca-ab-hgdg-automovil", 7.3, "«Minimum», 7,3 m"),
    ("ca-ab-hgdg-automovil-casa-rodante", 7.3, "«Minimum», 7,3 m"),
    ("ca-ab-hgdg-camion", 12.8, "«Minimum», 12,8 m"),
    ("ca-ab-hgdg-bus-urbano", 12.2, "«Minimum», 12,2 m"),
    ("ca-ab-hgdg-bus-articulado", 12.2, "«Minimum», 12,2 m"),
    ("ca-ab-hgdg-bus-interurbano", 15.2, "«Minimum», 15,2 m"),
    ("ca-ab-hgdg-semirremolque-wb12", 12.2, "«Minimum», 12,2 m"),
    ("ca-ab-hgdg-semirremolque-wb15", 13.7, "«Minimum», 13,7 m"),
    ("ca-ab-hgdg-semirremolque-wb17", 14.6, "«Minimum», 14,6 m"),
    ("ca-ab-hgdg-semirremolque-wb21", 15.0, "«Minimum», 15,0 m"),
    ("ca-ab-hgdg-bitren-wb23", 12.2, "«Minimum», 12,2 m"),
    ("ca-ab-hgdg-doble-wb28", 16.0, "«Minimum», 16,0 m"),
    ("ca-ab-hgdg-triple-wb33", 15.5, "«Minimum», 15,5 m"),
    ("ca-ab-hgdg-doble-wb36", 18.5, "«Minimum», 18,5 m"),
    ("ca-ab-hgdg-tracto-maderero", 15.0, "«Minimum», 15,0 m"),
    // Ontario's: the radius of the retired manual of 1994, Table E5-2, at the
    // outer face of the outer front wheel, where the supplement in force
    // defines it too; and the centreline radii of the guide of 2021 on long
    // combination vehicles, at the centre of the front axle.
    ("ca-on-mto-bus", 15.0, "columna «B-12»: 15 m"),
    (
        "ca-on-mto-semirremolque-wb15",
        14.0,
        "columna «WB-15»: 14 m",
    ),
    (
        "ca-on-mto-semirremolque-wb175",
        14.0,
        "columna «WB-17.5»: 14 m",
    ),
    (
        "ca-on-mto-semirremolque-wb205",
        12.7,
        "«12.7 m centreline radius»",
    ),
    ("ca-on-mto-doble-lcv", 9.65, "«Turning Radius: 9.65m»"),
    // Tanzania's RGDM (2011), Table 4-2: the minimum turning radius «for the
    // outer side of the vehicle», read at the outer edge of the outer front wheel,
    // where Figures 4-1 and 4-2 measure that of their templates. The truck with
    // trailer takes that of the articulated vehicles.
    ("tz-rgdm-automovil", 6.8, "«Radius», 6,8"),
    ("tz-rgdm-camion", 10.0, "«Radius», 10,0"),
    ("tz-rgdm-bus", 11.5, "«Radius», 11,5"),
    ("tz-rgdm-camion-remolque", 11.0, "«Radius», 11,0"),
    ("tz-rgdm-semirremolque", 11.0, "«Radius», 11,0"),
    // Zambia's Low Volume Roads Manual (RDA, 2019): the minimum turning radius of
    // its Table 3-1 (p. A 3-3), or, on the bus, that of its Table 3-2 (p. B 3-6),
    // which its glossary measures at the outside of the outer front tyre; and, on
    // the SU truck, the radius of the centre of its front axle, which its turning
    // template prints (Figure 3-4, p. B 3-7).
    ("zm-rda-automovil", 6.8, "«Minimum turning radius (m)», 6,8"),
    (
        "zm-rda-utilitario",
        7.3,
        "«Minimum turning radius (m)», 7,3",
    ),
    (
        "zm-rda-camion-11",
        12.8,
        "«Minimum turning radius (m)», 12,8",
    ),
    ("zm-rda-camion-9", 11.58, "«CTR = 11.58 m»"),
    (
        "zm-rda-bus",
        13.1,
        "«Minimum Turning Radius Outer Wheel Path», 13,1 m",
    ),
    // Nigeria's Highway Manual (2013), Table 4: the minimum turning radius, whose
    // arc «the outer front wheel follows» (p. 2-12), at its outer edge.
    (
        "ng-fmw-automovil",
        6.8,
        "«Passenger car (P)»: «Radius (m)», 6,8",
    ),
    (
        "ng-fmw-camion",
        10.0,
        "«Single Unit (SU)»: «Radius (m)», 10,0",
    ),
    ("ng-fmw-bus", 11.5, "«Bus (B)»: «Radius (m)», 11,5"),
    (
        "ng-fmw-semirremolque",
        11.0,
        "«Semi-Trailer (WB – 15)»: «Radius (m)», 11,0",
    ),
    // Malawi's Low Volume Roads Manual (volume 2, 2020), Tables 3-1 and 3-2: the
    // minimum turning radius, at the outside of the outer front tyre, as its
    // glossary defines it. Where the two tables differ, the larger one.
    (
        "mw-lvrm-automovil",
        6.8,
        "«Minimum turning radius (m)», 6,8",
    ),
    ("mw-lvrm-camion", 12.8, "«Minimum turning radius (m)», 12,8"),
    (
        "mw-lvrm-bus",
        13.1,
        "«Minimum Turning Radius Outer Wheel Path», 13,1 m",
    ),
    // Laos's Road Design Manual (2018), Table 3.2.3: the smallest turning
    // radius, which its turning plates draw to the path of the left front wheel,
    // at the outer edge of its tyre.
    ("la-rdm-camion", 12.8, "«Min. Turning Radius», 12,8 m"),
    ("la-rdm-bus-3-ejes", 12.0, "«Min. Turning Radius», 12,0 m"),
    (
        "la-rdm-semirremolque-wb12",
        12.2,
        "«Min. Turning Radius», 12,2 m",
    ),
    (
        "la-rdm-semirremolque-wb15",
        13.7,
        "«Min. Turning Radius», 13,7 m",
    ),
    // Lithuania's R 36-01 (2001), Tables F.1 and E.1: the outer turning
    // radius, traced by the outer front corner of the body.
    (
        "lt-r3601-automovil",
        5.8,
        "«Išorinis posūkio spindulys» 5,80",
    ),
    ("lt-r3601-furgon", 6.1, "«Išorinis posūkio spindulys» 6,10"),
    (
        "lt-r3601-camion-3-ejes",
        9.6,
        "«Išorinis posūkio spindulys» 9,60",
    ),
    (
        "lt-r3601-recolector-2-ejes",
        7.8,
        "«Išorinis posūkio spindulys» 7,80",
    ),
    (
        "lt-r3601-recolector-3-ejes",
        9.8,
        "«Išorinis posūkio spindulys» 9,80",
    ),
    (
        "lt-r3601-camion-remolque",
        12.5,
        "«Išorinis posūkio min. R = 12,50 m»",
    ),
    (
        "lt-r3601-semirremolque",
        6.65,
        "«Išorinis posūkio spindulys» 6,65",
    ),
    (
        "lt-r3601-bus-turismo",
        11.5,
        "«Išorinis posūkio spindulys» 11,50",
    ),
    (
        "lt-r3601-bus-2-pisos",
        10.2,
        "«Išorinis posūkio spindulys» 10,20",
    ),
    (
        "lt-r3601-bus-urbano",
        11.2,
        "«Išorinis posūkio min. R = 11,20 m»",
    ),
    (
        "lt-r3601-bus-articulado",
        12.0,
        "«Išorinis posūkio spindulys» < 12,00",
    ),
    // Ethiopia's manual (ERA, 2013), Table 5-2: the minimum turning radius, which
    // its Figure 5-3 draws as the path of the outer front wheel.
    (
        "et-era-utilitario",
        7.3,
        "«Minimum turning radius (m)», 7,3",
    ),
    ("et-era-camion", 12.8, "«Minimum turning radius (m)», 12,8"),
    ("et-era-bus", 12.8, "«Minimum turning radius (m)», 12,8"),
    (
        "et-era-semirremolque",
        13.7,
        "«Minimum turning radius (m)», 13,7",
    ),
    // Uganda's URDM (2023), Table 2.25: the minimum design turning radius, read
    // at the outer edge of the outer front wheel (tests/urdm.rs says why); on the
    // car of its parking drawing PA-05, that of the «OUTSIDE FRONT WHEEL».
    (
        "ug-urdm-utilitario",
        7.3,
        "«Minimum design turning radius (m)», 7,3",
    ),
    (
        "ug-urdm-camion",
        12.8,
        "«Minimum design turning radius (m)», 12,8",
    ),
    (
        "ug-urdm-bus",
        12.8,
        "«Minimum design turning radius (m)», 12,8",
    ),
    (
        "ug-urdm-semirremolque-17",
        13.7,
        "«Minimum design turning radius (m)», 13,7",
    ),
    (
        "ug-urdm-semirremolque-21",
        13.7,
        "«Minimum design turning radius (m)», 13,7",
    ),
    ("ug-urdm-automovil", 5.85, "«OUTSIDE FRONT WHEEL», 5,85 m"),
    // Sierra Leone's Manual for Low Volume Roads (SLRA, 2019), Table A.5.2: the
    // minimum design turning radius, read at the outer edge of the outer front
    // wheel, where the Ethiopian manuals that the table comes from draw it.
    (
        "sl-slra-bus",
        12.8,
        "«Minimum design turning radius (m)», 12,8",
    ),
    (
        "sl-slra-camion",
        12.8,
        "«Minimum design turning radius (m)», 12,8",
    ),
    (
        "sl-slra-semirremolque",
        13.7,
        "«Minimum design turning radius (m)», 13,7",
    ),
    // Liberia's Manual for Low Volume Roads (part A, 2019), Table A.5.2: the
    // minimum design turning radius, read at the outer edge of the outer front
    // wheel (tests/mpw.rs says why).
    (
        "lr-mpw-bus",
        11.9,
        "«Minimum design turning radius (m)», 11,9",
    ),
    (
        "lr-mpw-camion",
        12.8,
        "«Minimum design turning radius (m)», 12,8",
    ),
    // South Sudan's Low Volume Roads Design Manual (MRB, 2013), Table 6.2: the
    // minimum turning radius, read at the outer front wheel, where the manual of
    // Ethiopia that its table comes from draws it (Figure 5-3).
    (
        "ss-mrb-utilitario",
        7.3,
        "«Minimum Turning Radius (m)», 7,3",
    ),
    ("ss-mrb-camion", 12.8, "«Minimum Turning Radius (m)», 12,8"),
    ("ss-mrb-bus", 12.8, "«Minimum Turning Radius (m)», 12,8"),
    (
        "ss-mrb-semirremolque",
        13.7,
        "«Minimum Turning Radius (m)», 13,7",
    ),
    ("ficha-automovil-toyota-auris", 5.2, "radio de rueda 5,2 m"),
    ("ficha-automovil-toyota-aygo-x", 4.7, "radio de rueda 4,7 m"),
    (
        "ficha-automovil-toyota-corolla-hatch-2023",
        5.2,
        "radio de rueda 5,2 m",
    ),
    (
        "ficha-automovil-toyota-corolla-touring-2023",
        5.2,
        "radio de rueda 5,2 m",
    ),
    (
        "ficha-automovil-toyota-gt86-2017",
        5.4,
        "radio de rueda 5,4 m",
    ),
    (
        "ficha-automovil-toyota-prius-2021",
        5.1,
        "radio de rueda 5,1 m",
    ),
    (
        "ficha-automovil-toyota-yaris-2022",
        5.2,
        "radio de rueda 5,2 m",
    ),
    (
        "ficha-bus-fuso-rosa-lwb-standard",
        7.1,
        "diámetro entre bordillos 14,2 m",
    ),
    (
        "ficha-bus-fuso-rosa-swb-22",
        6.3,
        "diámetro entre bordillos 12,6 m",
    ),
    (
        "ficha-camion-hino-300-616-tolva-2525",
        4.8,
        "diámetro entre bordillos 9,6 m",
    ),
    (
        "ficha-camion-hino-300-717-tolva",
        5.7,
        "diámetro entre bordillos 11,4 m",
    ),
    (
        "ficha-furgon-iveco-daily-42s-3520-2026",
        6.397,
        "diámetro entre bordillos 12,794 m",
    ),
    (
        "ficha-furgon-iveco-daily-42s-4100-2026",
        7.308,
        "diámetro entre bordillos 14,616 m",
    ),
    (
        "ficha-pickup-ford-f150-xl-2024",
        41.2 * 0.3048 / 2.0,
        "diámetro entre bordillos 12,55776 m",
    ),
    ("ficha-pickup-toyota-hilux-hl3", 6.2, "radio de rueda 6,2 m"),
    ("ficha-sedan-toyota-camry-2002", 5.6, "radio de rueda 5,6 m"),
    ("ficha-suv-toyota-chr-2024", 5.5, "radio de rueda 5,5 m"),
    (
        "ficha-suv-toyota-highlander-2021",
        5.7,
        "radio de rueda 5,7 m",
    ),
    (
        "ficha-suv-toyota-land-cruiser-48v-2026",
        6.0,
        "radio de rueda 6 m",
    ),
    ("ficha-suv-toyota-rav4-hybrid", 5.5, "radio de rueda 5,5 m"),
    (
        "ficha-tracto-hino-ss-2848",
        7.5,
        "diámetro entre bordillos 15,0 m",
    ),
];

/// Sheets whose wall-to-wall diameter, or radius of the outer front corner,
/// governs: (vehicle id, half of it, how a source locator quotes it). The
/// outermost front point passes on it: the arc of the front corners of a
/// vehicle in `FRONT_CORNERS`, else the plan's square corner. The wheel
/// passes on or outside its kerb radius.
const WALL: [(&str, f64, &str); 10] = [
    // The largest radius of two of Honduras's plates («Máx.»), read at the
    // outer front corner: its angle is 0,23° smaller than that of the wheel on
    // the car, and 0,03° on the T3-S2. Their wheels pass at 7,342 and 13,715 m.
    ("hn-soptravi-automovil", 7.8, "«7.8 m Max.»"),
    ("hn-soptravi-semirremolque-t3-s2", 14.1, "«14.1 m Máx.»"),
    // The outer circle of Hong Kong's Austin bus, read at the front corner:
    // with the wheel on the middle circle, that corner would pass 1 mm inside
    // it. And that of its container vehicle, 12,80 m, less the 600 mm that its
    // diagram letters from it to the corner.
    ("hk-tpdm-bus-turismo-austin", 10.82, "«10820»"),
    (
        "hk-tpdm-contenedor",
        12.20,
        "«DIA. 25600», con 600 mm de holgura",
    ),
    // Taiwan's figure prints the radius of the outer front corner to the
    // centimetre: 13,41 m gives an angle 0,0018° smaller than the 13,00 m of
    // the wheel, whose outer face passes at 13,001 m.
    (
        "tw-motc-semirremolque-wb12",
        13.41,
        "«前懸轉向軌跡», 13,41 MAX.",
    ),
    // Round steer, both axles alike: with the tyres on V2 the front corner
    // would pass at 4,554 m, so the fork radius V governs and the tyres pass
    // wider, at 3,509 m.
    (
        "ficha-manipulador-manitou-mt-625-h",
        4.700,
        "radio exterior a horquilla 4,700 m",
    ),
    // With the centre of its tyre on the tyre circle (Ø 21,0 m) the front
    // corner would pass at 12,236 m, inside the corner's Ø 24,8 m: the corner
    // circle governs, and the tyre's centre passes wider, at 10,686 m. Its
    // own figures put that circle on or outside the square corner, so its
    // front is not rounded (ρ = 0).
    ("mercedes-benz-o500u", 12.4, "«Ø 24,8 m»"),
    // The kerb radius, read at the centre of the outer front tyre, would
    // turn tighter than the wall radius with any track over 1,30 m: the wall
    // radius governs, and the tyre's centre passes at 9,186 m. The square
    // corner stays (ρ = 0) until Bluebus says whether its wall radius
    // includes the mirrors.
    (
        "ficha-bus-bluebus-12",
        11.218,
        "«Rayon de braquage entre murs» 11 218 mm",
    ),
    // Its BOKraft ring width puts its rounded front at ρ = 0,44 m: on the
    // body circle, that front gives a smaller angle than the track circle,
    // and its tyre's centre passes outside the track circle, at 9,587 m with
    // the narrowest plausible track.
    (
        "ficha-bus-mercedes-benz-ecitaro-g",
        11.485,
        "«Turning circle [mm]» 22.970",
    ),
    // Its corner radius, traced by its rounded front (ρ = 0,38 m), gives a
    // smaller angle than its wheel radius read at the centre of the tyre with
    // the track of its RFS-L axle (37,057°). It is also the outer radius of
    // the EU legal ring.
    (
        "ficha-bus-volvo-7900-electric-articulated-18",
        12.5,
        "«Turning radius (outer front corner) (mm)» 12500",
    ),
];

/// Sheets that also publish a clearance diameter: (vehicle id, half of it,
/// how a source locator quotes it). The outermost front point (as in
/// `WALL`) passes on or outside it.
const CLEARANCE: [(&str, f64, &str); 57] = [
    // The same radius on Honduras's bus and T2-S2, where the wheel governs: the
    // square corner passes 1 cm outside it, and 12 cm on the T2-S2, whose plate
    // draws a shorter tractor than it labels (tests/soptravi.rs).
    ("hn-soptravi-bus", 13.4, "«13.4 m Max.»"),
    ("hn-soptravi-semirremolque-t2-s2", 12.6, "«12.6 m Máx.»"),
    // Their kerb-to-kerb circles, read at the tyre's centre, govern: the
    // corner passes outside the wall-to-wall ones.
    (
        "ficha-tracto-hino-ss-2848",
        8.4,
        "diámetro entre paredes 16,8 m",
    ),
    (
        "ficha-camion-hino-300-616-tolva-2525",
        5.4,
        "diámetro entre paredes 10,8 m",
    ),
    (
        "ficha-camion-hino-300-717-tolva",
        6.4,
        "diámetro entre paredes 12,8 m",
    ),
    // Toyota's body radius, a wall-to-wall figure.
    (
        "ficha-suv-toyota-land-cruiser-48v-2026",
        6.4,
        "«Turning radius – body (m)» 6.4",
    ),
    (
        "ficha-cargador-cat-950gc",
        13.819 / 2.0,
        "círculo libre con el cucharón en acarreo 13,819 m",
    ),
    (
        "ficha-minero-epiroc-st14",
        7.106,
        "radio exterior de giro 7,106 m",
    ),
    (
        "ficha-dumper-cat-745",
        9.082,
        "radio libre exterior 9,082 m",
    ),
    // R3, the outer turning radius with a 40' container.
    (
        "ficha-portuario-kalmar-drg450",
        9.4,
        "R1 - R3 = 8250 - 9400 mm",
    ),
    ("ficha-ambulancia-sprinter-419", 7.65, "Wendekreis 15,3 m"),
    ("ficha-minero-cat-777-05", 14.2, "diámetro libre 28,4 m"),
    (
        "ficha-retroexcavadora-deere-310sl",
        10.81 / 2.0,
        "Bucket-Clearance Circle, With Brakes 10.05 m / 10.22 m, Without Brakes 10.81 m",
    ),
    (
        "ficha-barredora-schmidt-swingo-200",
        4.200,
        "diámetro entre muros 8,400 m",
    ),
    (
        "ficha-horquilla-linde-h25d",
        2.415,
        "radio de giro Wa = 2,415 m",
    ),
    // The skid-steer turns about a point beside the machine centre: the
    // bucket corner clears the radius O of a turn about the centre itself.
    (
        "ficha-minicargador-bobcat-s650",
        2.106,
        "radio con cucharón estándar 2,106 m",
    ),
    // The eCitaro's turning circle (Wendekreis), traced by its rounded front
    // (`FRONT_CORNERS`): its track circle governs, and that front passes
    // 2,1 cm outside the turning circle.
    (
        "ficha-bus-mercedes-benz-ecitaro",
        10.607,
        "«Turning circle [mm]» 21.214",
    ),
    // IVECO France's wall-to-wall radii: the kerb radius governs, and their
    // rounded fronts (`FRONT_CORNERS`) pass 7,5 to 13,6 cm outside them.
    (
        "ficha-bus-iveco-urbanway-12-gnc",
        10.785,
        "«Rayon de braquage entre murs» 10 785 mm",
    ),
    (
        "ficha-bus-iveco-urbanway-18-gnc",
        11.405,
        "«Rayon de braquage entre murs» 11 405 mm",
    ),
    (
        "ficha-bus-heuliez-gx-337-elec",
        10.785,
        "«Rayon de braquage entre murs» 10 785 mm",
    ),
    (
        "ficha-bus-heuliez-gx-437-elec",
        11.405,
        "«Rayon de braquage entre murs» 11 405 mm",
    ),
    (
        "ficha-bus-mercedes-benz-citaro-k",
        8.642,
        "«Turning circle [mm]» 17,284",
    ),
    // Menarini's wall-to-wall diameter of the Citymood 12, whose kerb-to-kerb
    // radius comes from Karsan's sheet.
    (
        "ficha-bus-menarini-citymood-12",
        10.488,
        "«Diametro minimo di volta tra muri (mm)» 20.976",
    ),
    // The JTG D20's Rmax, the radius of the outermost side of the body
    // (车身最外侧转弯半径): the square corner passes outside it.
    ("cn-jtg-d20-turismo", 8.44, "«Rmax» 8,44 m"),
    ("cn-jtg-d20-camion", 14.18, "«Rmax» 14,18 m"),
    ("cn-jtg-d20-bus-articulado", 11.27, "«Rmax» 11,27 m"),
    // Volvo Buses México's bumper radii: the tyre radius governs, and the
    // square corner passes 32,7 and 9,0 cm outside them.
    (
        "ficha-bus-volvo-access-euro-6",
        11.0,
        "«Radio de giro (exterior, defensa) (mm)» 11,000",
    ),
    (
        "ficha-bus-volvo-procity-euro-6",
        10.0,
        "«Radio de giro (exterior, defensa) (mm)» 10,000",
    ),
    // The «Entre paredes» circles of the Mercedes-Benz do Brasil chassis
    // under Eletra's buses: the «Entre guias» circle governs, and the square
    // corner of their longer bodies passes 43,4, 43,2 and 32,9 cm outside.
    (
        "ficha-bus-eletra-basico-piso-baixo",
        12.0,
        "«Entre paredes Ø 24,0 m»",
    ),
    (
        "ficha-bus-eletra-basico-piso-alto",
        12.0,
        "«Entre paredes Ø 24,0 m»",
    ),
    ("ficha-bus-eletra-escolar", 11.4, "«Entre paredes Ø 22,8 m»"),
    // The outer radius of the corridor of Poland's design vehicles, traced by
    // the body («obrys pojazdu»): the radius of the wheels governs, and the
    // square corner passes 1 to 58 cm outside it.
    (
        "pl-wrd31-automovil",
        7.75,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 7,75 m",
    ),
    (
        "pl-wrd31-camion-municipal",
        10.0,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 10,00 m",
    ),
    (
        "pl-wrd31-semirremolque",
        12.5,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 12,50 m",
    ),
    (
        "pl-wrd31-camion",
        11.8,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 11,80 m",
    ),
    (
        "pl-wrd31-camion-remolque",
        12.75,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 12,75 m",
    ),
    (
        "pl-wrd31-tractor-agricola",
        7.5,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 7,50 m",
    ),
    (
        "pl-wrd31-bus-2-ejes",
        12.0,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 12,00 m",
    ),
    (
        "pl-wrd31-bus-3-ejes",
        12.0,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 12,00 m",
    ),
    (
        "pl-wrd31-bus-articulado",
        13.35,
        "«Zewnętrzny promień korytarza wyjściowego ruchu» 13,35 m",
    ),
    // The radius of the outer front corner in Taiwan's figures: the radius of
    // the wheel governs, and the square corner passes 1 to 15 mm outside it.
    ("tw-motc-automovil", 8.05, "«前懸轉向軌跡», 8,05 MAX."),
    ("tw-motc-camion", 13.59, "«前懸轉向軌跡», 13,59 MAX."),
    ("tw-motc-bus", 14.32, "«前懸轉向軌跡», 14,32 MAX."),
    (
        "tw-motc-semirremolque-wb15",
        14.37,
        "«前懸轉向軌跡», 14,37 MAX.",
    ),
    (
        "tw-motc-doble-semirremolque-wb18",
        14.14,
        "«前懸轉向軌跡», 14,14 MAX.",
    ),
    // The front corner in the turning template of Zambia's SU truck: the radius of
    // the centre of its front axle governs, and the square corner passes 20 mm
    // outside it.
    ("zm-rda-camion-9", 13.26, "«13.26 m max.»"),
    // The outer circle of the body in Hong Kong's diagrams, where it is not a
    // clearance (tests/tpdm.rs), and in the figure of Kenya's bus: the radius
    // of the wheel governs, and the square corner passes 1 to 79 mm outside
    // it, and 0,17 m outside the Metro bus's, on which its diagram draws it.
    ("hk-tpdm-automovil-grande", 7.35, "«R 7350»"),
    ("hk-tpdm-bus-ligero", 7.9, "«R 7900»"),
    ("hk-tpdm-bus-turismo-bedford", 10.67, "«10670»"),
    ("hk-tpdm-bus-fleetline", 10.78, "«10780»"),
    ("hk-tpdm-bus-metro", 12.34, "«12340»"),
    ("ke-rdm-bus", 14.1, "«14.1 m Maximum»"),
    // And that of the bumper of Uganda's car, on its parking drawing: the
    // radius of the wheel governs, and the square corner passes 50 mm outside.
    (
        "ug-urdm-automovil",
        6.2,
        "«OUTSIDE POINT, FRONT BUMPER», 6,20 m",
    ),
    // And in that of Ethiopia's bus, which prints the same radii: its square
    // corner passes 48 mm outside.
    ("et-era-bus", 14.1, "«14.1m MAX.»"),
    // And in that of Mozambique's bus, which prints the same radii: its square
    // corner passes 48 mm outside.
    ("mz-ane-bus", 14.1, "«14,1m MAX»"),
    // The front bumper of South Africa's car, on a drawing that puts there the
    // 6,2 m of its standard: read at the wheel, they govern, and the square
    // corner passes 0,38 m outside the bumper's.
    (
        "za-redbook-automovil",
        6.2,
        "«Outside point, front bumper», 6,20 m",
    ),
    // On the turning template of Malawi's truck, that of a narrower one, the
    // front corner of the body: the model's passes 0,15 m outside.
    ("mw-lvrm-camion", 13.26, "«13.26 m max.»"),
];

/// Sheets whose only turning figure is traced by the body, as a
/// wall-to-wall diameter, or read there by the maintainer's decision: the
/// outermost front point (as in `WALL`) passes on the `PUBLISHED` radius,
/// half of the diameter, or at most `TOLERANCE` outside it; capped by an
/// axle stop (`AXLE_STOP`), on it or outside it. The angle is
/// atan(L / (√((R − ρ)² − (L + a − ρ)²) − w / 2 + ρ)), with a the front
/// overhang, w the width and ρ the radius of the front corners; with ρ = 0,
/// the plan's square corner passes outside the real bus's rounded front, so
/// this reading turns a little tighter than the bus, as each file's
/// `derived` says. The wheel passes inside the body and is not checked
/// against it.
const BODY_ONLY: [&str; 77] = [
    "ficha-bus-menarini-citymood-10",
    "ficha-bus-menarini-citymood-12e",
    // Alexander Dennis's turning radius, read at the body for the diesel
    // and the electric buses alike.
    "ficha-bus-alexander-dennis-enviro400ev-londres",
    "ficha-bus-alexander-dennis-enviro400ev",
    "ficha-bus-alexander-dennis-enviro400-115",
    "ficha-bus-alexander-dennis-enviro200-108",
    "ficha-bus-alexander-dennis-enviro200-89",
    // TfL's turning circle, which does not say what it traces, read at the
    // body by a declared exception for the two Wrightbus buses.
    "ficha-bus-wrightbus-streetdeck-106",
    "ficha-bus-wrightbus-new-routemaster",
    // The design vehicles of New Zealand's RTS 18 (2007): each sheet says its
    // envelope is the extremity of the body, not the path of any wheel, and
    // its outer arc is drawn by the outer front corner of a plan with square
    // corners, the design vehicle's own (ρ = 0, no rounded front to allow
    // for).
    "nz-rts18-camion-mediano",
    "nz-rts18-camion-grande",
    "nz-rts18-semirremolque",
    "nz-rts18-bus-turismo",
    // Sweden's rigid design vehicles and its articulated bus: with the front
    // corner of the body, or of the plough's folded blade, on the printed
    // radius, or outside it at the standard's angle (`DESIGN_ANGLE`), the
    // figures' dimensions give the printed swept width (tests/vgu.rs); with
    // the wheel on it, one 0,75 to 2,80 m narrower.
    "se-vgu-automovil",
    "se-vgu-minibus",
    "se-vgu-camion-cisterna",
    "se-vgu-camion-pesado",
    "se-vgu-bus-urbano",
    "se-vgu-bus-largo",
    "se-vgu-bus-3-ejes",
    "se-vgu-bus-3-ejes-direccional",
    "se-vgu-quitanieves",
    "se-vgu-bus-articulado",
    // Norway's design vehicles: the N100 says its turning radius is that of
    // the outer front corner of the body, which its tracking curves draw
    // square.
    "no-n100-automovil",
    "no-n100-camion-pequeno",
    "no-n100-camion",
    "no-n100-bus-3-ejes",
    "no-n100-camion-remolque",
    "no-n100-tren-modular",
    // Ireland's rigid bus and truck: the DN-GEO-03060 prints for them only
    // the «Wall to Wall Turning Radius», which the body traces.
    "ie-dngeo-bus",
    "ie-dngeo-camion",
    // Latvia's design vehicles: the plates of its guide draw the radius of the
    // table to the path of the body («Virsbūves pārkares trajektorija»), traced
    // by the outer front corner of a plan with square corners, and a shorter
    // one to the path of the wheels (tests/lvc.rs).
    "lv-lvc-automovil",
    "lv-lvc-furgon",
    "lv-lvc-camion-2-ejes",
    "lv-lvc-camion-3-ejes",
    "lv-lvc-camion-recolector",
    "lv-lvc-bus-12",
    "lv-lvc-bus-13",
    "lv-lvc-bus-15",
    "lv-lvc-bus-articulado",
    "lv-lvc-semirremolque",
    "lv-lvc-camion-remolque",
    // Israel's design vehicles: in the nine figures of its guidelines the arrow
    // of the radius ends on the outer path of the body, traced by the front
    // corners of plans with square corners, outside the trace of the wheel.
    "il-hanchayot-automovil",
    "il-hanchayot-vehiculo-servicio",
    "il-hanchayot-camion",
    "il-hanchayot-bus",
    "il-hanchayot-bus-articulado",
    "il-hanchayot-bus-articulado-largo",
    "il-hanchayot-semirremolque-wb12",
    "il-hanchayot-semirremolque-wb15",
    "il-hanchayot-camion-remolque",
    // Czechia's design vehicles: the radius of the Metodika is that of the
    // outline («obrysový»). With the front corner on it, the centre of the
    // front axle turns on the smallest radius of its tables of swept widths
    // (tests/metodika.rs).
    "cz-metodika-automovil",
    "cz-metodika-camion",
    "cz-metodika-semirremolque",
    "cz-metodika-bus-3-ejes",
    // Slovakia's design vehicles: the templates of the study RÚ 3/2012 draw a
    // circle with the printed radius, and the outer front corner of the body,
    // a square one, runs on it; the catalogue of the bus's maker gives the same
    // radius as that of the body («obrysový»). Those of the three-axle truck
    // and of the truck with trailer have no circle: the arc of the same corner
    // is read to scale.
    "sk-ssc-automovil",
    "sk-ssc-furgon",
    "sk-ssc-camion-2-ejes",
    "sk-ssc-camion-3-ejes",
    "sk-ssc-bus",
    "sk-ssc-bus-articulado",
    "sk-ssc-camion-remolque",
    // Iceland's car: its plate draws one outer curve, that of the body, and
    // the arrow of the radius ends on it.
    "is-vhr-automovil",
    // Croatia's design vehicles: the guide measures the radius at the front
    // bumper («R1 - polumjer opisan prednjim branikom vozila»), and its figures
    // draw the outer front corner of a square plan on it. So read, the
    // semi-trailer sweeps the widths of its table (tests/hrvatske_ceste.rs).
    "hr-hc-semirremolque",
    "hr-hc-camion-remolque-ejes-centrales",
    "hr-hc-camion-remolque",
    // Lithuania's design vehicles: the templates of annex D of the R 36-01 draw
    // the corridor of the body, from its square front corner, with the swing of
    // the tail, and its arc is that of the printed radius: with the wheel on
    // that radius it would be 5 to 13 % larger (tests/r3601.rs). The three-axle
    // truck, the tractor-semitrailer, the coach and the double-decker, which
    // have no template, are read in the same way.
    "lt-r3601-automovil",
    "lt-r3601-furgon",
    "lt-r3601-camion-3-ejes",
    "lt-r3601-recolector-2-ejes",
    "lt-r3601-recolector-3-ejes",
    "lt-r3601-camion-remolque",
    "lt-r3601-semirremolque",
    "lt-r3601-bus-turismo",
    "lt-r3601-bus-2-pisos",
    "lt-r3601-bus-urbano",
    "lt-r3601-bus-articulado",
];

/// How a source locator quotes the angle of the front wheels with which
/// Sweden's VGU (2024:148, PDF p. 16) computes the turns of its rigid design
/// vehicles, and that of its articulated ones in normal driving.
const RIGID_ANGLE: &str = "«Styrlinje, teoretiskt hjulutslag för stela fordon»: 42,5˚";
const ARTICULATED_ANGLE: &str = "framhjul/styrhjul har dimensionerande hjulutslag 33°";

/// Design vehicles whose standard gives the angle of the front wheels its
/// turns are computed with (vehicle id, that angle in degrees, how a source
/// locator quotes it, whether it governs). A rigid one takes the smaller of
/// that angle and the one its printed radius asks for; an articulated one,
/// the standard's angle, but for Iceland's, Ontario's and California's, which
/// take the smaller too. Where it governs, `max_steer` is that angle rounded
/// down, and a vehicle read at the body (`BODY_ONLY`) passes its printed
/// radius on or outside it, never inside; the printed radius of the others is
/// that of another turn, or, on Ontario's WB-20.5, that of the angle, rounded
/// (`OWN_TEST`), or they have none (`NO_RADIUS`).
const DESIGN_ANGLE: [(&str, f64, &str, bool); 63] = [
    ("se-vgu-automovil", 42.5, RIGID_ANGLE, false),
    ("se-vgu-minibus", 42.5, RIGID_ANGLE, false),
    ("se-vgu-camion-cisterna", 42.5, RIGID_ANGLE, false),
    ("se-vgu-camion-pesado", 42.5, RIGID_ANGLE, false),
    ("se-vgu-bus-urbano", 42.5, RIGID_ANGLE, false),
    ("se-vgu-bus-largo", 42.5, RIGID_ANGLE, true),
    ("se-vgu-bus-3-ejes", 42.5, RIGID_ANGLE, false),
    ("se-vgu-bus-3-ejes-direccional", 42.5, RIGID_ANGLE, false),
    ("se-vgu-bomberos-escala", 42.5, RIGID_ANGLE, false),
    ("se-vgu-quitanieves", 42.5, RIGID_ANGLE, true),
    (
        "se-vgu-automovil-casa-rodante",
        33.0,
        ARTICULATED_ANGLE,
        true,
    ),
    ("se-vgu-bus-articulado", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-semirremolque", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-camion-forestal", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-tractor-agricola", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-tren-modular-25", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-tren-modular-34", 33.0, ARTICULATED_ANGLE, true),
    ("se-vgu-cama-baja", 33.0, ARTICULATED_ANGLE, true),
    // California's HDM (2023), Figures 404.5A, C and E to G, «Steering Lock
    // Angle», with one decimal: that of the printed radius, or up to 0,07°
    // more. The smaller governs, on the articulated ones too.
    (
        "us-ca-hdm-semirremolque-staa",
        26.3,
        "«Steering Lock Angle», 26.3 degrees",
        false,
    ),
    (
        "us-ca-hdm-semirremolque-legal",
        26.3,
        "«Steering Lock Angle», 26.3 degrees",
        false,
    ),
    (
        "us-ca-hdm-bus-12",
        41.0,
        "«Steering Lock Angle», 41.0 degrees",
        false,
    ),
    (
        "us-ca-hdm-bus-14",
        44.3,
        "«Steering Lock Angle», 44.3 degrees",
        false,
    ),
    (
        "us-ca-hdm-bus-articulado",
        38.3,
        "«Steering Lock Angle», 38.3 degrees",
        false,
    ),
    // Denmark's Vejregler (2023), Figur 6.7 «Max. hjuldrejning, køremåde B»,
    // in gon and in whole degrees, the smaller. The motor home has none of its
    // own and takes the smallest of the table; the 25 m bus has its own on the
    // plate of its curves, which prints 42 gon, 37,8°, and draws the circle of
    // 42° (`OUTSIDE_WITH_THE_PRINTED_GON`, in tests/vejregler.rs); and the
    // special transport, in the table's note.
    ("dk-vr-tractor-barredor", 48.0, "53,5 gon, 48 grados", true),
    ("dk-vr-automovil", 36.0, "40 gon, 36 grados", true),
    ("dk-vr-bus-12", 45.0, "50 gon, 45 grados", true),
    ("dk-vr-bus-13", 41.0, "46 gon, 41 grados", true),
    ("dk-vr-bus-15", 53.0, "59 gon, 53 grados", true),
    (
        "dk-vr-bus-biarticulado",
        42.0,
        "max hjuldrejning 42 gon",
        true,
    ),
    ("dk-vr-casa-rodante", 35.0, "39 gon, 35 grados", true),
    ("dk-vr-camion-recolector", 35.0, "39 gon, 35 grados", true),
    ("dk-vr-camion", 39.0, "44 gon, 39 grados", true),
    ("dk-vr-camion-remolque", 38.0, "43 gon, 38 grados", true),
    ("dk-vr-semirremolque", 38.0, "43 gon, 38 grados", true),
    ("dk-vr-tren-modular", 38.0, "43 gon, 38 grados", true),
    (
        "dk-vr-transporte-especial",
        45.0,
        "hjuldrejning 11,1/16,7 og 50 gon",
        true,
    ),
    // The Netherlands' vehicles, with the angle request no. 28 gives them:
    // CROW prints none (tests/crow.rs). The two-axle bus takes that of the
    // articulated one, which has its front overhang and its wheelbase.
    ("nl-crow-automovil", 33.3, "«Steering lock (°)» 33,3", true),
    ("nl-crow-ambulancia", 42.9, "«Steering lock (°)» 42,9", true),
    (
        "nl-crow-casa-rodante",
        37.8,
        "«Steering lock (°)» 37,8",
        true,
    ),
    ("nl-crow-camion", 34.8, "«Steering lock (°)» 34,8", true),
    (
        "nl-crow-cosechadora",
        31.3,
        "«Steering lock (°)» 31,3",
        true,
    ),
    (
        "nl-crow-camion-rescate",
        34.7,
        "«Steering lock (°)» 34,7",
        true,
    ),
    ("nl-crow-bomberos", 36.2, "«Steering lock (°)» 36,2", true),
    ("nl-crow-bus-2-ejes", 35.3, "«Steering lock (°)» 35,3", true),
    ("nl-crow-bus-3-ejes", 47.5, "«Steering lock (°)» 47,5", true),
    (
        "nl-crow-automovil-caballos",
        22.4,
        "«Steering lock (°)» 22,4",
        true,
    ),
    (
        "nl-crow-automovil-remolque",
        19.9,
        "«Steering lock (°)» 19,9",
        true,
    ),
    (
        "nl-crow-automovil-bote",
        17.6,
        "«Steering lock (°)» 17,6",
        true,
    ),
    (
        "nl-crow-semirremolque",
        22.6,
        "«Steering lock (°)» 22,6",
        true,
    ),
    (
        "nl-crow-tractor-agricola",
        19.1,
        "«Steering lock (°)» 19,1",
        true,
    ),
    (
        "nl-crow-bus-articulado",
        35.3,
        "«Steering lock (°)» 35,3",
        true,
    ),
    (
        "nl-crow-camion-remolque",
        29.4,
        "«Steering lock (°)» 29,4",
        true,
    ),
    // Iceland's, with the «Steering Lock Angle» of their setup guide (2009).
    // It is always larger than the angle of the printed radius, and the
    // smaller of the two governs, on the articulated ones too.
    ("is-vhr-automovil", 38.0, "«38.0 deg.»", false),
    ("is-vhr-camion-pequeno", 31.0, "«31.0 deg.»", false),
    ("is-vhr-camion", 35.8, "«35.8 deg.»", false),
    ("is-vhr-bus-3-ejes", 42.8, "«42.8 deg.»", false),
    ("is-vhr-bus-articulado", 26.9, "«26.9 deg.»", false),
    ("is-vhr-semirremolque-16", 18.7, "«18.7 deg.»", false),
    ("is-vhr-semirremolque-18", 40.0, "«40.0 deg.»", false),
    ("is-vhr-camion-remolque-22", 33.3, "«33.3 deg.»", false),
    ("is-vhr-camion-remolque-25", 33.9, "«33.9 deg.»", false),
    // Ontario's guide on long combination vehicles (2021, 3.2.5 and Figure A-1)
    // gives the steering lock of two. On the WB-20.5 it governs; the 9,65 m of
    // the long combination ask for a slightly smaller angle.
    (
        "ca-on-mto-semirremolque-wb205",
        29.2,
        "«steering lock angle of 29.2 degrees»",
        true,
    ),
    (
        "ca-on-mto-doble-lcv",
        40.0,
        "«Steering lock angle: 40.0 deg.»",
        false,
    ),
];

/// Design vehicles whose standard prints no radius, only the angle of their
/// front wheels, which governs them (`DESIGN_ANGLE`): they are in no list of
/// radii. The circles of Denmark's, read on the plates of their tracking
/// curves, are in tests/vejregler.rs. The Netherlands' take the angle of
/// request no. 28, which gives no radius: `CIRCLES`, in tests/crow.rs, checks
/// that it puts them on the turning circles CROW prints, the car's outer front
/// wheel on 11,58 m across and the trucks' outer front corner on 13,30 m of
/// radius. The scooter, whose angle comes from CROW's circle, is in `PUBLISHED`.
const NO_RADIUS: [&str; 29] = [
    "dk-vr-tractor-barredor",
    "dk-vr-automovil",
    "dk-vr-bus-12",
    "dk-vr-bus-13",
    "dk-vr-bus-15",
    "dk-vr-bus-biarticulado",
    "dk-vr-casa-rodante",
    "dk-vr-camion-recolector",
    "dk-vr-camion",
    "dk-vr-camion-remolque",
    "dk-vr-semirremolque",
    "dk-vr-tren-modular",
    "dk-vr-transporte-especial",
    "nl-crow-automovil",
    "nl-crow-ambulancia",
    "nl-crow-casa-rodante",
    "nl-crow-camion",
    "nl-crow-cosechadora",
    "nl-crow-camion-rescate",
    "nl-crow-bomberos",
    "nl-crow-bus-2-ejes",
    "nl-crow-bus-3-ejes",
    "nl-crow-automovil-caballos",
    "nl-crow-automovil-remolque",
    "nl-crow-automovil-bote",
    "nl-crow-semirremolque",
    "nl-crow-tractor-agricola",
    "nl-crow-bus-articulado",
    "nl-crow-camion-remolque",
];

/// Design vehicles whose printed radius is not that of their outermost front
/// point, nor of a wheel, at full lock: a test of its own checks each.
const OWN_TEST: [&str; 16] = [
    // The VGU prints the radius of a turn with the inner side of the whole
    // combination on 10,0 m, which its 33° leave room for: tests/vgu.rs
    // drives that turn.
    "se-vgu-automovil-casa-rodante",
    "se-vgu-semirremolque",
    "se-vgu-camion-forestal",
    "se-vgu-tractor-agricola",
    "se-vgu-tren-modular-25",
    "se-vgu-tren-modular-34",
    "se-vgu-cama-baja",
    // The corner of the truck's body traces it, behind the ladder, whose tip
    // is the front of the plan:
    // `the_ladder_truck_puts_its_body_on_the_radius_and_its_ladder_outside`.
    "se-vgu-bomberos-escala",
    // Ukraine's car and truck: their radius is that of the inner side of the
    // swept path, as the standard defines it. tests/hbn555.rs puts that side
    // on it.
    "ua-hbn-automovil",
    "ua-hbn-camion",
    // California's: the HDM measures the radius «to the outside front wheel
    // path at the beginning of the curve», with the vehicle still straight; in
    // the curve the wheel closes in. tests/hdm.rs drives that turn.
    "us-ca-hdm-semirremolque-staa",
    "us-ca-hdm-semirremolque-legal",
    "us-ca-hdm-bus-12",
    "us-ca-hdm-bus-14",
    "us-ca-hdm-bus-articulado",
    // Ontario's WB-20.5: the guide on long combination vehicles prints the angle
    // of its wheels, which governs, and the radius of the centre of its front
    // axle at that angle, rounded: tests/mto.rs.
    "ca-on-mto-semirremolque-wb205",
];

/// Every bus whose own sheet names the ZF RL 82 EC front axle (vehicle id,
/// how a source of its front axle quotes that sheet naming the axle, whether
/// the stop governs). Daimler publishes the stop of that axle on its Citaro
/// sheet, 53° at the inner wheel and 46° at the outer one
/// (`ZF_RL_82_EC_STOP`). By the maintainer's decision of 2026-12-02, their
/// turn never goes beyond that stop, taken as the equivalent angle of its two
/// wheels, cot δ = (cot δo + cot δi) / 2, as the library converts a published
/// pair of wheel angles: `max_steer` is the smaller of its reading and that
/// cap. Where the cap governs, `max_steer` is the cap rounded down to six
/// decimals, and the published figures are passed on or outside, never
/// inside; elsewhere a published figure gives a smaller angle.
const AXLE_STOP: [(&str, &str, bool); 9] = [
    (
        "ficha-bus-menarini-citymood-10",
        "«Assale Anteriore» «Avantreno a ruote indipendenti ZF RL 82 EC»",
        true,
    ),
    (
        "ficha-bus-menarini-citymood-12",
        "«Assale Anteriore» «Avantreno a ruote indipendenti ZF RL 82 EC»",
        false,
    ),
    (
        "ficha-bus-menarini-citymood-12e",
        "«Assale Anteriore» «Avantreno a ruote indipendenti ZF RL 82 EC»",
        false,
    ),
    (
        "ficha-bus-menarini-citymood-18",
        "«Front Axle» «ZF RL 82 EC Independent»",
        false,
    ),
    (
        "ficha-bus-wrightbus-streetdeck-106",
        "«Front axle ZF RL 82 EC (4 Cylinder)»",
        false,
    ),
    // Daimler's own buses: the Citaro sheet gives the Citaro K's stop at both
    // wheels, and the eCitaro sheet gives 53° only.
    (
        "ficha-bus-mercedes-benz-citaro-k",
        "«Front axle, type» «ZF RL 82 EC»",
        false,
    ),
    (
        "ficha-bus-mercedes-benz-ecitaro",
        "eje delantero «ZF RL 82 EC»",
        false,
    ),
    (
        "ficha-bus-mercedes-benz-ecitaro-g",
        "eje delantero «ZF RL 82 EC»",
        false,
    ),
    (
        "ficha-bus-bluebus-12",
        "«Type d’essieu» AV : ZF RL82EC",
        false,
    ),
];

/// The stop of the ZF RL 82 EC on Daimler's Citaro sheet, in degrees: the
/// inner front wheel and the outer one.
const ZF_RL_82_EC_STOP: (f64, f64) = (53.0, 46.0);

/// Daimler's Citaro sheet, which publishes that stop.
const CITARO_SHEET: &str =
    "Daimler Buses · «THE CITARO. Technical data and equipment at a glance.»";

/// How a source locator quotes that stop from the Citaro sheet.
const ZF_RL_82_EC_STOP_QUOTE: &str = "«Wheel impact front axle max. [°]» 53°/46°";

/// Radius (m) of the outer circle of the legal ring of the EU, Great Britain,
/// Korea and China (`eu_ring.rs`).
const EU_RING: f64 = 12.50;

/// Buses homologated in the EU, or type-approved in Great Britain, Korea or
/// China, whose safe-side reading of an ambiguous published diameter, at the
/// centre of the outer front tyre, would put the outermost front point (as
/// in `WALL`) beyond the legal ring: their turn is capped so that point
/// passes on R = 12,50 m (vehicle id, how a source locator quotes the ring).
/// That point passes on 12,50 m, or at most `TOLERANCE` outside it, and on
/// or outside the published radius, then read at the body; the wheel is not
/// checked against it.
const RING_CAP: [(&str, &str); 3] = [
    // Read at the centre of the tyre, Irizar's single diameter would put
    // the square corner at 12,577 and 13,634 m. The ie tram 18's rounded
    // front, measured on the seat plan of its sheet (`FRONT_CORNERS`),
    // passes on 12,50 m; the ie bus's seat plans are not to scale, so its
    // corner stays square (ρ = 0): with 0,185 m or more, it would need no
    // cap.
    ("ficha-bus-irizar-ie-bus-12", "radio exterior de 12,50 m"),
    ("ficha-bus-irizar-ie-tram-18", "radio exterior de 12,50 m"),
    // Read there, Karsan's radius would put the Citymood 18's square corner
    // at 13,31 m.
    (
        "ficha-bus-menarini-citymood-18",
        "radio exterior de 12,50 m",
    ),
];

/// Buses homologated in the EU, or type-approved in Great Britain, Korea or
/// China, whose safe-side reading of an ambiguous published diameter would
/// put the plan's square corner beyond the legal ring, but not the arc of
/// their rounded front corners (`FRONT_CORNERS`): their turn is not capped,
/// that arc passes on or inside R = 12,50 m, at most `TOLERANCE` outside
/// it, and the square corner beyond it (vehicle id, how a source locator
/// quotes the ring). Their published radius is checked at the wheel, as
/// their reading says.
const RING_INSIDE: [(&str, &str); 1] = [
    // Read at the centre of the tyre with the narrowest plausible track,
    // Irizar's diameter puts the square corner at 12,620 m, and the arc of
    // the ie tram's front corners, measured on the seat plans of its sheet,
    // at 12,293 m.
    ("ficha-bus-irizar-ie-tram-12", "radio exterior de 12,50 m"),
];

/// Sheets that only publish their turning radii in coordinated 4-wheel
/// counter-phase steering mode.
const COUNTERPHASE_ONLY: [&str; 1] = ["ficha-manipulador-manitou-mt-625-h"];

/// Sheets whose radius is measured at the centre of the outer front tyre's
/// contact, not at its outer edge: the ISO 7457:1997 turning diameter (the
/// Cat 798 AC sheet quotes it), the Japanese type test, and every turning
/// circle that does not say where on the tyre it is measured, read where it
/// turns widest. Of the standards' design vehicles, only Japan's and
/// Korea's are read there, for the reasons their comments below give. With
/// a published radius R, a wheelbase L and a tyre width w the outer edge
/// passes at hypot(sqrt(R² − L²) + w/2, L).
const AT_TYRE_CENTRE: [&str; 71] = [
    "ficha-ambulancia-sprinter-419",
    // The sweeper's kerb-to-kerb circles do not say where on the tyre either.
    "ficha-barredora-schmidt-swingo-200",
    "ficha-bomberos-rosenbauer-l32a-xs",
    "ficha-camion-mixer-arocs-3236",
    "ficha-camion-recolector-econic-faun",
    // Tadano's catalogue: «at center of extreme outer tire».
    "ficha-grua-tadano-gr-500exl",
    "ficha-minero-cat-777-05",
    "ficha-minero-cat-798-ac",
    "ficha-moto-honda-crf250l",
    "ficha-moto-honda-pcx160",
    "ficha-moto-yamaha-mt03",
    // The backhoe sheets do not say where their radius falls either.
    "ficha-retroexcavadora-case-580n-s2",
    "ficha-retroexcavadora-deere-310sl",
    // Japanese type test (TRIAS 06-001-01, 3.1): the contact centre of the
    // outermost tyre, here the single front tyre.
    "ficha-triciclo-honda-gyro-canopy",
    // LTN 1/20 does not say where its turning circle is measured.
    "ficha-bicicleta",
    // Toyota's European «turning radius (tyre)» does not say where on the
    // tyre; it repeats the Japanese catalogue's minimum turning radius, measured
    // at the contact centre, where they could be compared (GT86 5,4 m, Land
    // Cruiser 250 6,0 m, Prius 5,1 m).
    "ficha-automovil-toyota-auris",
    "ficha-automovil-toyota-aygo-x",
    "ficha-automovil-toyota-corolla-hatch-2023",
    "ficha-automovil-toyota-corolla-touring-2023",
    "ficha-automovil-toyota-gt86-2017",
    "ficha-automovil-toyota-prius-2021",
    "ficha-automovil-toyota-yaris-2022",
    "ficha-pickup-toyota-hilux-hl3",
    "ficha-sedan-toyota-camry-2002",
    "ficha-suv-toyota-chr-2024",
    "ficha-suv-toyota-highlander-2021",
    "ficha-suv-toyota-land-cruiser-48v-2026",
    "ficha-suv-toyota-rav4-hybrid",
    // The Australian «kerb to kerb» circles do not say where on the tyre; the
    // Hino 300 wide cab's 11,4 m is twice its Japanese 5,7 m.
    "ficha-bus-fuso-rosa-lwb-standard",
    "ficha-bus-fuso-rosa-swb-22",
    "ficha-camion-hino-300-616-tolva-2525",
    "ficha-camion-hino-300-717-tolva",
    "ficha-furgon-iveco-daily-42s-3520-2026",
    "ficha-furgon-iveco-daily-42s-4100-2026",
    "ficha-tracto-hino-ss-2848",
    // A US curb-to-curb circle whose sheet does not say where on the tyre.
    "ficha-pickup-ford-f150-xl-2024",
    // Kenworth's turning-radius table does not say where on the tyre either.
    "ficha-camabaja-tracto-fontaine-55t",
    // A fire-truck diameter with no point of measure.
    "ficha-bomberos-unimog-u5023-varus",
    // A bus sheet that does not say what its turning diameter is.
    "yutong-e12",
    // Nor where on the tyre its tyre circle falls.
    "mercedes-benz-o500u",
    // The track circle (Spurkreis) of the eCitaros and the Citaro K: the
    // German definition puts it at the contact centre of the outer front
    // tyre.
    "ficha-bus-mercedes-benz-ecitaro",
    "ficha-bus-mercedes-benz-ecitaro-g",
    "ficha-bus-mercedes-benz-citaro-k",
    // The French «entre trottoirs» radii do not say where on the tyre.
    "ficha-bus-iveco-urbanway-12-gnc",
    "ficha-bus-iveco-urbanway-18-gnc",
    "ficha-bus-heuliez-gx-337-elec",
    "ficha-bus-heuliez-gx-437-elec",
    "ficha-bus-bluebus-12",
    // Nor Volvo's radius of the outer front wheel.
    "ficha-bus-volvo-7900-electric-articulated-18",
    // Nor Volvo Buses México's radius «exterior, llanta delantera».
    "ficha-bus-volvo-access-euro-6",
    "ficha-bus-volvo-procity-euro-6",
    // Nor Mercedes-Benz do Brasil's «Entre guias» circles, applied to the
    // Eletra buses built on its chassis.
    "ficha-bus-eletra-basico-piso-baixo",
    "ficha-bus-eletra-basico-piso-alto",
    "ficha-bus-eletra-escolar",
    // Nor Karsan's kerb-to-kerb radius of the Citymood 12.
    "ficha-bus-menarini-citymood-12",
    // Nor Irizar's single diameter of the ie tram 12 m: read there, its
    // rounded front stays inside the legal ring (`RING_INSIDE`).
    "ficha-bus-irizar-ie-tram-12",
    // Japan's design vehicles (道路構造令, art. 4): their radius does not say
    // where on the tyre, and Japan's law measures the 12 m limit of every
    // vehicle at the contact centre of the outer tyre (保安基準, art. 6;
    // NALTEC's inspection rule, 7-7-1 (3) ①).
    "jp-kozorei-turismo",
    "jp-kozorei-vehiculo-pequeno",
    "jp-kozorei-camion",
    "jp-kozorei-semirremolque",
    // Korea's design vehicles (도로구조규칙, art. 5): their commentary (해설,
    // p. 51) measures the radius at the centre line of the outer front wheel.
    "kr-gujo-turismo",
    "kr-gujo-vehiculo-pequeno",
    "kr-gujo-camion",
    "kr-gujo-semirremolque",
    // Japanese type test (TRIAS 06-001-01, 3.1): the contact centre of the
    // outermost tyre, here the outer front tyre, whose radius the sheets
    // declare.
    "ficha-bus-isuzu-erga-lv290n5",
    "ficha-bus-isuzu-erga-lv290q5",
    "ficha-bus-isuzu-erga-mio-lr290j6",
    "ficha-bus-isuzu-erga-ev-lv828l1",
    "ficha-bus-toyota-sora-yv828la",
    "ficha-bus-fuso-aero-star-mp38fkfw",
    "ficha-bus-fuso-aero-star-mp38fmfw",
];

/// The fourth reading: a radius measured at the centre of the steering
/// axle, as a standard that gives the minimum radius of the path «referred
/// to the centre of the steering axle» measures it. The angle is
/// asin(L / R), with L the wheelbase to the rear axle (the centre of a rear
/// group), and the outer edge of the outer front tyre passes at
/// hypot(sqrt(R² − L²) + (t + w) / 2, L), with t the front track and w the
/// tyre width. Its own test puts the centre of the steering axle on R
/// (`the_centre_of_the_steering_axle_turns_on_the_published_radius`).
const AT_STEER_AXLE_CENTRE: [&str; 50] = [
    // Spain's design vehicles: Table 2.3-D of the Guía de nudos viarios gives
    // the minimum radius of the path «referida al centro del eje director».
    "es31ic-turismo",
    "es31ic-furgon",
    "es31ic-autobus-rigido",
    "es31ic-autobus-articulado",
    "es31ic-camion-ligero",
    "es31ic-vehiculo-articulado",
    "es31ic-tren-de-carretera",
    // China's design vehicles: the figures of the JTG D20 give Rc, the
    // radius of the centre of the axle (车轴中心转弯半径), drawn to the
    // steering axle; their «车最大转向角» is asin(L / Rc), rounded.
    "cn-jtg-d20-turismo",
    "cn-jtg-d20-camion",
    "cn-jtg-d20-bus-articulado",
    // Finland's design vehicles: Table 2 of the VO 6/2026 gives the turning
    // radii «etuakselin keskelle», to the centre of the front axle.
    "fi-vayla-automovil",
    "fi-vayla-camion",
    "fi-vayla-bus",
    "fi-vayla-tren-modular",
    "fi-vayla-camion-remolque",
    "fi-vayla-semirremolque-remolque",
    // British Columbia's over-length vehicles: Table 720.C gives their minimum
    // radii at the centre of the front axle.
    "ca-bc-semirremolque-wb24",
    "ca-bc-doble-rmd31",
    "ca-bc-doble-rmd32",
    "ca-bc-doble-tpd41",
    // Indonesia's design vehicles: the RPK of the PDGJ's Tabel 5-9 is that
    // «senter as depan kendaraan», of the centre of the front axle.
    "id-pdgj-automovil",
    "id-pdgj-minibus-5",
    "id-pdgj-minibus-6",
    "id-pdgj-bomberos-2-ejes",
    "id-pdgj-bus-urbano-7",
    "id-pdgj-bus-7",
    "id-pdgj-bus-8",
    "id-pdgj-camion-9",
    "id-pdgj-camion-8",
    "id-pdgj-bomberos-3-ejes",
    "id-pdgj-bus-urbano-12",
    "id-pdgj-camion-3-ejes",
    "id-pdgj-camion-12",
    "id-pdgj-bus-12",
    "id-pdgj-semirremolque-4-ejes",
    "id-pdgj-semirremolque-6-ejes",
    // Slovakia's tractor-semitrailer: the TP 73 6102 prints no radius, and its
    // Obrázok 48 a) draws the path of the centre of the front axle.
    "sk-ssc-semirremolque",
    // Ghana's design vehicles: the CTR of the figures of its Road Design Guide
    // 2023 is the «Centreline turning radius at front axle».
    "gh-rdg-automovil",
    "gh-rdg-furgon",
    "gh-rdg-camion-9",
    "gh-rdg-camion-12",
    "gh-rdg-bus-12",
    "gh-rdg-semirremolque-17",
    "gh-rdg-semirremolque-21",
    // Ukraine's two buses and two trucks with trailer: the standard defines
    // the radius at the inner side of the swept path, but with it they would
    // sweep 1,0 to 2,5 m less than its own Table 4.2 prints in the largest
    // turn. With the radius at the centre of the front axle they sweep its
    // widths, to 0,38 m (tests/hbn555.rs).
    "ua-hbn-bus-2-ejes",
    "ua-hbn-bus-3-ejes",
    "ua-hbn-camion-remolque-22",
    "ua-hbn-camion-remolque-25",
    // Ontario's long combination: its guide calls the 9,65 m «centreline
    // turning radius», and its template draws them to the centre of the axle.
    "ca-on-mto-doble-lcv",
    // Zambia's SU truck: the turning template of its manual (Figure 3-4) traces
    // the CTR from the centre of the front axle, and it is the radius that
    // reproduces the other three of the same turn (tests/rda.rs).
    "zm-rda-camion-9",
];

/// A figure traced by the body alone, or checked in a test of its own, is
/// read only there: its vehicle is in no other list of readings.
#[test]
fn a_body_only_figure_has_no_other_reading() {
    for id in OWN_TEST {
        assert!(!BODY_ONLY.contains(&id), "{id}: read in its own test alone");
    }
    for id in BODY_ONLY.into_iter().chain(OWN_TEST) {
        assert!(
            PUBLISHED.iter().any(|p| p.0 == id),
            "{id}: not in PUBLISHED"
        );
        assert!(
            !AT_TYRE_CENTRE.contains(&id)
                && !AT_STEER_AXLE_CENTRE.contains(&id)
                && !WALL.iter().any(|w| w.0 == id)
                && !CLEARANCE.iter().any(|c| c.0 == id)
                && !RING_CAP.iter().any(|r| r.0 == id)
                && !RING_INSIDE.iter().any(|r| r.0 == id),
            "{id}: read at the body, or in its own test, alone"
        );
    }
}

/// The angle a standard computes its design vehicles' turns with caps them:
/// a source of their steering quotes it, and `max_steer` is that angle,
/// rounded down, where it governs, and smaller elsewhere.
#[test]
fn the_design_angle_of_a_standard_caps_its_vehicles() {
    let library = builtin();
    for (id, degrees, quoted, governs) in DESIGN_ANGLE {
        let v = library
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the library"));
        assert!(
            v.sources
                .iter()
                .any(|s| s.fields.iter().any(|f| f == "max_steer") && s.locator.contains(quoted)),
            "{id}: no source of max_steer quotes «{quoted}»"
        );
        let room = degrees.to_radians() - v.max_steer;
        assert!(
            room >= 0.0 && (room < 1e-11) == governs,
            "{id}: max_steer {}° against the standard's {degrees}°",
            v.max_steer.to_degrees()
        );
    }
}

/// The ZF RL 82 EC stop caps every bus whose own sheet names that axle: a
/// source of its front axle, from the sheet of its first source, quotes the
/// axle; a source of its steering cites the stop from Daimler's Citaro sheet
/// and gives its equivalent angle, cot δ = (cot δo + cot δi) / 2; and its
/// angle is that cap, rounded down to six decimals, where the cap governs,
/// and smaller elsewhere.
#[test]
fn the_zf_rl_82_ec_stop_caps_its_buses() {
    let library = builtin();
    let (inner, outer) = ZF_RL_82_EC_STOP;
    let cot = |degrees: f64| 1.0 / degrees.to_radians().tan();
    let cap = ((cot(outer) + cot(inner)) / 2.0).recip().atan();
    assert!(
        (cap.to_degrees() - 49.317).abs() < 0.001,
        "{}",
        cap.to_degrees()
    );
    let cap = (cap * 1e6).floor() / 1e6;
    for (id, axle, governs) in AXLE_STOP {
        let v = library
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the library"));
        assert!(
            axle.replace(' ', "").contains("ZFRL82EC"),
            "{id}: «{axle}» does not name the ZF RL 82 EC"
        );
        let own_sheet = v.sources[0].document.as_str();
        assert!(
            v.sources.iter().any(|s| s.document.starts_with(own_sheet)
                && s.fields.iter().any(|f| f.starts_with("steer_axle."))
                && s.locator.contains(axle)),
            "{id}: no source of its front axle quotes its own sheet naming the axle, «{axle}»"
        );
        assert!(
            v.sources.iter().any(|s| s.fields.iter().any(|f| f == "max_steer")
                && s.document.contains(CITARO_SHEET)
                && s.locator.contains(ZF_RL_82_EC_STOP_QUOTE)
                && s.derived.as_deref().is_some_and(|d| {
                    d.contains("(cot 46° + cot 53°) / 2") && d.contains("49,317°")
                })),
            "{id}: no source of max_steer cites the stop from the Citaro sheet with its equivalent angle"
        );
        if governs {
            assert!(
                (v.max_steer - cap).abs() < 1e-12,
                "{id}: max_steer {} is not the stop's equivalent angle {cap}",
                v.max_steer
            );
        } else {
            assert!(
                v.max_steer < cap,
                "{id}: max_steer {} reaches the stop's equivalent angle {cap}",
                v.max_steer
            );
        }
    }
}

#[test]
fn every_builtin_has_its_published_radius_checked() {
    let mut ids: Vec<String> = builtin().into_iter().map(|v| v.id).collect();
    ids.sort();
    let mut checked: Vec<String> = PUBLISHED
        .iter()
        .map(|p| p.0)
        .chain(NO_RADIUS)
        .map(str::to_string)
        .collect();
    checked.sort();
    assert_eq!(ids, checked);
}

/// A vehicle whose standard prints no radius turns at the angle it gives.
#[test]
fn a_vehicle_without_a_published_radius_turns_at_its_standards_angle() {
    for id in NO_RADIUS {
        assert!(
            DESIGN_ANGLE.iter().any(|d| d.0 == id && d.3),
            "{id}: its standard's angle must govern"
        );
    }
}

#[test]
fn at_full_lock_the_outer_front_wheel_is_not_inside_the_published_radius() {
    let mut failures = Vec::new();
    for (id, published, quoted) in PUBLISHED {
        let mut v = builtin().into_iter().find(|v| v.id == id).unwrap();
        if COUNTERPHASE_ONLY.contains(&id) {
            v.units[0].set_counterphase(true).unwrap();
        }
        assert!(
            v.sources.iter().any(|s| s.locator.contains(quoted)),
            "{id}: no source quotes «{quoted}»"
        );
        if OWN_TEST.contains(&id) {
            continue;
        }
        let published = if AT_TYRE_CENTRE.contains(&id) {
            let unit = &v.units[0];
            let steer = unit.steer_axle.as_ref().unwrap();
            let wheelbase = unit.rear_axle.position - steer.position;
            ((published * published - wheelbase * wheelbase).sqrt() + steer.tyre_width / 2.0)
                .hypot(wheelbase)
        } else if AT_STEER_AXLE_CENTRE.contains(&id) {
            let unit = &v.units[0];
            let steer = unit.steer_axle.as_ref().unwrap();
            let wheelbase = unit.rear_axle.position - steer.position;
            ((published * published - wheelbase * wheelbase).sqrt()
                + (steer.track + steer.tyre_width) / 2.0)
                .hypot(wheelbase)
        } else {
            published
        };
        let radius = v.min_front_axle_radius();
        // Settle turns to the left at full lock; centre (0, radius). Ultra-tight
        // industrial turns (radius < 1 m, δ > 70°) need four turns (4 · 2π cot δ > 6)
        // for the tractrix transient to settle within 0,1 mm of its steady circle.
        // So do those that turn more than 60°: after two turns, the corner of Czechia's
        // bus, at 62,2° the steepest of the design vehicles, still passes 0,005 mm
        // inside its radius, and its angle, rounded down, puts it 0,001 mm outside.
        let settle_turns = if radius < 1.0 || v.max_steer > 60f64.to_radians() {
            4.0
        } else {
            2.0
        };
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: (settle_turns + 1.0) * 2.0 * PI,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        // Only the trace of a wheel is read: `preview` gives it as `sweep` does,
        // without the outline of the whole swept path, which is what takes time.
        let sw = preview(&v, &frames, 5.0);
        let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
        let from = frames
            .iter()
            .position(|f| f.s > settle_turns * 2.0 * PI * radius)
            .expect("path long enough");
        // Trace 1: outer edge of the front right tyre, the outer one turning left.
        let kerb = sw.wheels[1][from..]
            .iter()
            .map(from_centre)
            .fold(0.0, f64::max);
        // The outermost front point: the arc of a rounded front
        // (`FRONT_CORNERS`), else the square corner of the plan.
        let rho = front_corner(id);
        let wall = frames[from..]
            .iter()
            .map(|f| farthest(&v.units[0], &f.units[0], rho, (0.0, radius)))
            .fold(0.0, f64::max);
        println!(
            "{id}: outer front wheel {kerb:.4} m, outermost front point {wall:.3} m, published {published:.3} m"
        );
        if let Some(&(_, clearance, quoted)) = CLEARANCE.iter().find(|c| c.0 == id) {
            assert!(
                v.sources.iter().any(|s| s.locator.contains(quoted)),
                "{id}: no source quotes «{quoted}»"
            );
            if wall < clearance {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m, inside the published clearance radius {clearance:.3} m"
                ));
            }
        }
        // A turn capped at an axle stop, or at a standard's own angle, passes
        // its figures on or outside them.
        let capped = AXLE_STOP.iter().any(|s| s.0 == id && s.2)
            || DESIGN_ANGLE.iter().any(|d| d.0 == id && d.3);
        if BODY_ONLY.contains(&id) {
            if wall < published || (!capped && wall > published + TOLERANCE) {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m; the published radius traced by the body is {published:.3} m"
                ));
            }
            continue;
        }
        if let Some(&(_, quoted)) = RING_CAP.iter().find(|r| r.0 == id) {
            assert!(
                v.sources.iter().any(|s| s.locator.contains(quoted)),
                "{id}: no source quotes «{quoted}»"
            );
            if !(EU_RING..=EU_RING + TOLERANCE).contains(&wall) {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m; capped by the ring, it passes on {EU_RING:.2} m"
                ));
            }
            if wall < published {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m, inside the published {published:.3} m read at the body"
                ));
            }
            continue;
        }
        if let Some(&(_, quoted)) = RING_INSIDE.iter().find(|r| r.0 == id) {
            assert!(
                v.sources.iter().any(|s| s.locator.contains(quoted)),
                "{id}: no source quotes «{quoted}»"
            );
            let square = frames[from..]
                .iter()
                .map(|f| farthest(&v.units[0], &f.units[0], 0.0, (0.0, radius)))
                .fold(0.0, f64::max);
            if wall > EU_RING + TOLERANCE || square <= EU_RING {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m and the square corner at {square:.4} m; its rounded front keeps it within {EU_RING:.2} m, where the square corner would not be"
                ));
            }
        }
        if let Some(&(_, between_walls, quoted)) = WALL.iter().find(|w| w.0 == id) {
            assert!(
                v.sources.iter().any(|s| s.locator.contains(quoted)),
                "{id}: no source quotes «{quoted}»"
            );
            if kerb < published {
                failures.push(format!(
                    "{id}: the outer front wheel passes at {kerb:.4} m, inside the published {published:.3} m"
                ));
            }
            if wall < between_walls || wall > between_walls + TOLERANCE {
                failures.push(format!(
                    "{id}: the outermost front point passes at {wall:.4} m; the published wall-to-wall radius is {between_walls:.3} m"
                ));
            }
            continue;
        }
        if kerb < published {
            failures.push(format!(
                "{id}: the outer front wheel passes at {kerb:.4} m, inside the published {published:.3} m: the model turns tighter than the sheet"
            ));
        } else if !capped && kerb > published + TOLERANCE {
            failures.push(format!(
                "{id}: the outer front wheel passes at {kerb:.4} m, more than {TOLERANCE} m outside the published {published:.3} m"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{}",
        failures.join(
            "
"
        )
    );
}

/// Every rounded front comes from figures a source of its vehicle quotes,
/// and only places the outermost front point of a figure read at the body:
/// its vehicle is in `WALL`, `RING_CAP`, `RING_INSIDE`, `CLEARANCE` or
/// `BODY_ONLY`, and its plan is a rectangle with square corners, wider than
/// its two arcs.
#[test]
fn every_rounded_front_quotes_its_figure_and_places_a_body_figure() {
    let library = builtin();
    for (id, rho, quoted) in FRONT_CORNERS {
        let v = library
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the library"));
        assert!(
            v.sources.iter().any(|s| s.locator.contains(quoted)),
            "{id}: no source quotes «{quoted}»"
        );
        let unit = &v.units[0];
        assert!(
            rho > 0.0
                && 2.0 * rho < unit.width
                && unit.body.is_empty()
                && unit.corner_chamfer == 0.0,
            "{id}: a rounded front of {rho} m needs a rectangular plan wider than its two arcs"
        );
        assert!(
            WALL.iter().any(|w| w.0 == id)
                || RING_CAP.iter().any(|r| r.0 == id)
                || RING_INSIDE.iter().any(|r| r.0 == id)
                || CLEARANCE.iter().any(|c| c.0 == id)
                || BODY_ONLY.contains(&id),
            "{id}: its rounded front places no figure read at the body"
        );
    }
}

/// A bus that its rounded front keeps inside the legal ring has that front
/// measured (`FRONT_CORNERS`), is read at the tyre (`AT_TYRE_CENTRE`) and is
/// not capped by the ring (`RING_CAP`).
#[test]
fn a_rounded_front_inside_the_ring_is_measured_and_read_at_the_tyre() {
    for (id, _) in RING_INSIDE {
        assert!(front_corner(id) > 0.0, "{id}: not in FRONT_CORNERS");
        assert!(AT_TYRE_CENTRE.contains(&id), "{id}: not in AT_TYRE_CENTRE");
        assert!(
            !RING_CAP.iter().any(|r| r.0 == id),
            "{id}: also capped by the ring"
        );
    }
}

/// The wall-to-wall formula with a rounded front (AGENTS.md, «Rounded
/// fronts»), δ = atan(L / (√((R − ρ)² − (L + a − ρ)²) − w / 2 + ρ)), puts the
/// arc of the outer front corner on R; with ρ = 0 it is the square corner's,
/// δ = atan(L / (√(R² − (L + a)²) − w / 2)).
#[test]
fn the_wall_formula_puts_the_arc_of_a_rounded_front_on_the_radius() {
    let v = builtin()
        .into_iter()
        .find(|v| v.id == "ficha-bus-bluebus-12")
        .unwrap();
    let unit = &v.units[0];
    let (l, a, w, radius) = (v.wheelbase(), unit.front_overhang, unit.width, 11.218);
    let steer = |rho: f64| {
        (l / (((radius - rho).powi(2) - (l + a - rho).powi(2)).sqrt() - w / 2.0 + rho)).atan()
    };
    let square = (l / ((radius * radius - (l + a).powi(2)).sqrt() - w / 2.0)).atan();
    assert!((steer(0.0) - square).abs() < 1e-12);
    let pose = UnitPose {
        axle: (0.0, 0.0),
        heading: 0.0,
    };
    for rho in [0.0, 0.2, 0.4, 0.6] {
        // A steady left turn, its centre on the line of the rear axle.
        let centre = (0.0, l / steer(rho).tan());
        let front = farthest(unit, &pose, rho, centre);
        assert!(
            (front - radius).abs() < 1e-9,
            "ρ = {rho} m: the outermost front point passes at {front} m"
        );
    }
}

/// On the same figure read at the body, a rounded front turns wider than
/// the square corner: a smaller angle, with the outer front wheel and the
/// inner side of the first unit farther from the centre, while the swept
/// outline, which keeps its square corners, passes outside the figure (the
/// safe side).
#[test]
fn a_rounded_front_on_the_same_figure_turns_wider_than_a_square_corner() {
    let v = builtin()
        .into_iter()
        .find(|v| v.id == "ficha-bus-volvo-7900-electric-articulated-18")
        .unwrap();
    let unit = &v.units[0];
    let axle = unit.steer_axle.as_ref().unwrap();
    let (l, a, w, radius) = (v.wheelbase(), unit.front_overhang, unit.width, 12.5);
    let pose = UnitPose {
        axle: (0.0, 0.0),
        heading: 0.0,
    };
    // Angle, outer front wheel, inner side and square corner of the steady
    // turn whose outermost front point passes on the figure.
    let turn = |rho: f64| {
        let steer =
            (l / (((radius - rho).powi(2) - (l + a - rho).powi(2)).sqrt() - w / 2.0 + rho)).atan();
        let rear = l / steer.tan();
        (
            steer,
            l.hypot(rear + (axle.track + axle.tyre_width) / 2.0),
            rear - w / 2.0,
            farthest(unit, &pose, 0.0, (0.0, rear)),
        )
    };
    let rho = front_corner(&v.id);
    assert!(rho > 0.0, "{}: no rounded front", v.id);
    let (square_steer, square_wheel, square_inside, square_corner) = turn(0.0);
    let (round_steer, round_wheel, round_inside, round_corner) = turn(rho);
    assert!(round_steer < square_steer);
    assert!(round_wheel > square_wheel && round_inside > square_inside);
    assert!((square_corner - radius).abs() < 1e-9 && round_corner > radius);
}

/// The radius at which the centre of the steering axle of `v` passes, at
/// full lock and settled, measured from the centre of the turn: the point
/// `L` ahead of the rear axle of the first unit, on its axis.
fn steering_axle_centre_radius(v: &Vehicle) -> f64 {
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 3.0 * 2.0 * PI,
        }],
    };
    let frames = simulate(v, &path, 0.01);
    let unit = &v.units[0];
    let wheelbase = unit.rear_axle.position - unit.steer_axle.as_ref().unwrap().position;
    let from = frames
        .iter()
        .position(|f| f.s > 2.0 * 2.0 * PI * radius)
        .expect("path long enough");
    frames[from..]
        .iter()
        .map(|f| {
            let (x, y) = f.units[0].world_point(wheelbase, 0.0);
            x.hypot(y - radius)
        })
        .fold(0.0, f64::max)
}

/// The fourth reading: the centre of the steering axle passes on the
/// published radius, or at most `TOLERANCE` outside it.
fn check_steering_axle_centre(v: &Vehicle, published: f64) -> Result<(), String> {
    let centre = steering_axle_centre_radius(v);
    if centre < published {
        Err(format!(
            "{}: the centre of the steering axle passes at {centre:.4} m, inside the published {published:.3} m: the model turns tighter than the document",
            v.id
        ))
    } else if centre > published + TOLERANCE {
        Err(format!(
            "{}: the centre of the steering axle passes at {centre:.4} m, more than {TOLERANCE} m outside the published {published:.3} m",
            v.id
        ))
    } else {
        Ok(())
    }
}

/// Every vehicle whose document measures its radius at the centre of the
/// steering axle puts that centre on it at full lock.
#[test]
fn the_centre_of_the_steering_axle_turns_on_the_published_radius() {
    let library = builtin();
    let mut failures = Vec::new();
    for id in AT_STEER_AXLE_CENTRE {
        let &(_, published, quoted) = PUBLISHED.iter().find(|p| p.0 == id).unwrap();
        let v = library.iter().find(|v| v.id == id).unwrap();
        assert!(
            v.sources.iter().any(|s| s.locator.contains(quoted)),
            "{id}: no source quotes «{quoted}»"
        );
        if let Err(failure) = check_steering_axle_centre(v, published) {
            failures.push(failure);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The check of the fourth reading follows the steering axle: a truck whose
/// angle is asin(L / R) puts the centre of its steering axle on R, and one
/// steered 0,01 rad more or less turns it inside R or more than the
/// tolerance outside it.
#[test]
fn the_steering_axle_check_flags_a_turn_tighter_or_wider_than_the_radius() {
    let mut v = builtin()
        .into_iter()
        .find(|v| v.id == "redevu-camion-2-ejes")
        .unwrap();
    let published = 12.0;
    let exact = (v.wheelbase() / published).asin();
    v.max_steer = (exact * 1e12).floor() / 1e12;
    assert_eq!(check_steering_axle_centre(&v, published), Ok(()));
    for offset in [0.01, -0.01] {
        v.max_steer = exact + offset;
        assert!(
            check_steering_axle_centre(&v, published).is_err(),
            "{offset}"
        );
    }
}

/// The Caterpillar 140 at full lock, wheels and frame on their stops: the
/// centre of its outer front tyre passes on the sheet's 7,5 m, read at the
/// centre (the wider turn), and never inside it.
#[test]
fn cat_140_puts_the_centre_of_its_outer_front_tyre_on_7_5_m() {
    let v = builtin()
        .into_iter()
        .find(|v| v.id == "ficha-motoniveladora-cat-140")
        .unwrap();
    assert!(v.sources.iter().any(|s| s
        .locator
        .contains("radio de giro sobre los neumáticos delanteros exteriores 7,5 m")));
    let track = v.units[0].steer_axle.as_ref().unwrap().track;
    for sign in [-1.0, 1.0] {
        let radius = v.min_front_axle_radius();
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: sign * 3.0 * 2.0 * PI,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        let front = frames.last().unwrap().halves[0];
        let (x, y) = front.world_point(0.0, -sign * track / 2.0);
        let centre = x.hypot(y - sign * radius);
        assert!(
            (7.5..7.5 + TOLERANCE).contains(&centre),
            "the outer front tyre centre passes at {centre:.5} m"
        );
    }
}

/// Sweden's ladder truck: the VGU's radius, 13,0 m, is traced by the front
/// corner of the truck's body, 1,80 m behind the tip of the ladder, which is
/// the front of the plan. At full lock that corner passes on it, and the
/// ladder's, 0,925 m from the axis, 1,03 m outside: within the 1,1 m the
/// standard keeps clear there for tall equipment («hinderfri bredd om 1,1 m
/// för hög vägutrustning»).
#[test]
fn the_ladder_truck_puts_its_body_on_the_radius_and_its_ladder_outside() {
    let id = "se-vgu-bomberos-escala";
    let v = builtin().into_iter().find(|v| v.id == id).unwrap();
    let &(_, published, _) = PUBLISHED.iter().find(|p| p.0 == id).unwrap();
    let unit = &v.units[0];
    let [ladder, body] = unit.body[..] else {
        panic!("{id}: its plan is the ladder and the body")
    };
    assert_eq!((ladder.from, ladder.to, body.from), (0.0, 1.8, 1.8));
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 3.0 * 2.0 * PI,
        }],
    };
    let pose = simulate(&v, &path, 0.01).last().unwrap().units[0];
    let corner = |from: f64, width: f64| {
        let (x, y) = pose.world_point(unit.rear_axle.position - from, -width / 2.0);
        x.hypot(y - radius)
    };
    let traced = corner(body.from, body.width);
    assert!(
        (published..=published + TOLERANCE).contains(&traced),
        "{id}: the corner of the body passes at {traced:.4} m; the printed radius is {published} m"
    );
    let outside = corner(ladder.from, ladder.width) - published;
    assert!(
        (outside - 1.03).abs() < 0.005 && outside < 1.1,
        "{id}: the ladder passes {outside:.4} m outside the printed radius"
    );
}

/// The Kalmar DRG450 carries its 40' container crosswise ahead of the
/// machine, so its body plan is a T (`Unit::body`): the container, 12,192 m
/// wide, and behind it the machine, B = 4,15 m wide over the drive axle. At
/// full lock, turning about a centre on the line of the fixed drive axle,
/// the outer front corner of the container passes on R3 = 9,4 m and nothing
/// sweeps farther. The tail of the counterweight, L3 + 1,281 = 7,281 m
/// behind the drive axle and B / 2 out, passes at hypot(7,281, d + 2,075),
/// on or outside R1 = 8,25 m, the radius the sheet gives for the
/// counterweight: a rectangle of the container's width would sweep it at
/// 11,19 m.
#[test]
fn the_reach_stacker_sweeps_r3_with_its_container_and_r1_with_its_counterweight() {
    let id = "ficha-portuario-kalmar-drg450";
    let v = builtin().into_iter().find(|v| v.id == id).unwrap();
    for quoted in ["R1 - R3 = 8250 - 9400 mm", "B = 4150 mm"] {
        assert!(
            v.sources.iter().any(|s| s.locator.contains(quoted)),
            "{id}: no source quotes «{quoted}»"
        );
    }
    let (r1, r3) = (8.25, 9.4);
    let d = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius: d,
            sweep: 3.0 * 2.0 * PI,
        }],
    };
    let frames = simulate(&v, &path, 0.01);
    let sw = sweep(&v, &frames, 5.0);
    let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - d);
    let farthest = sw
        .body
        .iter()
        .flatten()
        .map(from_centre)
        .fold(0.0, f64::max);
    assert!(
        (r3..=r3 + TOLERANCE).contains(&farthest),
        "{id}: the swept path reaches {farthest:.4} m from the centre; R3 is {r3} m"
    );
    let unit = &v.units[0];
    let from = frames
        .iter()
        .position(|f| f.s > 2.0 * PI * d)
        .expect("path long enough");
    // The tail: the outline behind the rear axle.
    let tail = frames[from..]
        .iter()
        .flat_map(|f| {
            let pose = f.units[0];
            let (s, c) = pose.heading.sin_cos();
            unit_outline(unit, &pose)
                .into_iter()
                .filter(move |p| (p.0 - pose.axle.0) * c + (p.1 - pose.axle.1) * s < -1.0)
        })
        .map(|p| from_centre(&p))
        .fold(0.0, f64::max);
    let counterweight = 7.281_f64.hypot(d + 2.075);
    assert!(
        (tail - counterweight).abs() < TOLERANCE && tail >= r1,
        "{id}: the tail passes at {tail:.4} m; the counterweight at {counterweight:.4} m, R1 at {r1} m"
    );
}
