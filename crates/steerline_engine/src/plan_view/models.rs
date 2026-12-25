//! Selección del trazado en planta por carrocería y modelo.

use super::{Role, Sketch};
use crate::{Silhouette, Vehicle};

mod commercial;
mod diseno;
mod passenger;

pub(crate) use commercial::{
    boat_windshield, pickup_cabin, reach_stacker_container, reach_stacker_flank, van_cab,
};
pub(crate) use passenger::car_cabin;

/// Si el dibujo propio de la unidad `index` sigue su planta de rectángulos
/// (`Unit::body`): el reach stacker dibuja su contenedor y su máquina en
/// los rectángulos de ella; el carro con escala de la VGU, su escala y su
/// carrocería, y el de Hong Kong, su brazo, su carrocería y su cesta; el
/// primer semirremolque del WB18 de Taiwán, su caja y la barra de su enganche;
/// el remolque del tractor barredor danés, su lanza y su caja, y los de los
/// automóviles de los Países Bajos, su caja o su bote y sus ruedas.
pub(super) fn follows_body_plan(vehicle: &Vehicle, index: usize) -> bool {
    matches!(
        (vehicle.catalogue_id(), index),
        (
            "ficha-portuario-kalmar-drg450" | "se-vgu-bomberos-escala" | "hk-tpdm-bomberos",
            0
        ) | (
            "tw-motc-doble-semirremolque-wb18"
                | "dk-vr-tractor-barredor"
                | "nl-crow-automovil-caballos"
                | "nl-crow-automovil-remolque"
                | "nl-crow-automovil-bote",
            1
        )
    )
}

pub(super) fn body(sketch: &mut Sketch<'_>, vehicle: &Vehicle, index: usize) {
    // El tracto solo (`Vehicle::without_trailers`) se dibuja con el modelo
    // del completo.
    let id = vehicle.catalogue_id();
    let kind = vehicle.silhouette_kind();
    match (id, index) {
        ("aashto-wb-20d", 0) => return commercial::cabover_tractor(sketch, 1.98),
        ("aashto-wb-20d", 2) => return commercial::converter_dolly(sketch),
        // El primer semirremolque del T3S2S2 del DG-2018, un tren doble B:
        // su caja llega a 8,00 m del frente, 0,82 m antes del frente del
        // segundo, y detrás va el bastidor con su quinta rueda.
        ("dg2018-t3s2s2", 1) => return commercial::lead_semitrailer(sketch, 8.0),
        // El «link» del tren modular de 34,50 m de la VGU: su caja, de 7,8 m,
        // y detrás el bastidor con la quinta rueda del último semirremolque.
        ("se-vgu-tren-modular-34", 2) => return commercial::lead_semitrailer(sketch, 7.8),
        // El primer semirremolque del tren modular de la N100 noruega: su
        // caja, de 7,82 m en el DWG de su curva, y detrás el bastidor con la
        // quinta rueda del segundo.
        ("no-n100-tren-modular", 1) => return commercial::lead_semitrailer(sketch, 7.82),
        // El del tren modular danés, con su caja hasta 10,85 m del frente del
        // conjunto, y el del interlink de Kenia, que lleva la quinta rueda del
        // segundo sobre sus ejes.
        ("dk-vr-tren-modular", 1) => return commercial::lead_semitrailer(sketch, 7.81),
        ("ke-rdm-interlink", 1) => return commercial::lead_semitrailer(sketch, 6.20),
        // El automóvil del P/T y del P/B de AASHTO arrastra su remolque: se
        // dibuja como la F-150 de cabina simple, a sus medidas.
        ("aashto-p-t" | "aashto-p-b", 0) => return commercial::pickup(sketch, false),
        ("aashto-p-b" | "aashto-mh-b", 1) => return commercial::boat_trailer(sketch, 1.0),
        // El de los Países Bajos lleva su bote, de 2,40 m de manga, entre los
        // 2,55 m de la trocha exterior de sus ruedas.
        ("nl-crow-automovil-bote", 1) => {
            commercial::boat_trailer(sketch, 2.40 / 2.55);
            return diseno::wheel_guards(sketch);
        }
        ("nl-crow-automovil-caballos", 1) => return diseno::car_trailer(sketch, true),
        ("nl-crow-automovil-remolque", 1) => return diseno::car_trailer(sketch, false),
        // El remolque del automóvil con remolque de Austroads es una casa
        // rodante con su lanza, dentro de la planta de cálculo de la guía.
        ("au-austroads-automovil-remolque", 1) => return commercial::caravan(sketch),
        // La casa rodante de la VGU empieza en el frente de su caja, 1,10 m
        // detrás del enganche: su lanza la dibuja `PlanView::at`.
        ("se-vgu-automovil-casa-rodante", 1) => return commercial::caravan_box(sketch, 0.0),
        // La casa rodante de AASHTO, sola o con su remolque de bote, tiene
        // frente de furgón, como en su modelo 3D.
        ("aashto-mh" | "aashto-mh-b" | "dk-vr-casa-rodante", 0) => {
            return commercial::motor_home(sketch)
        }
        // La de los Países Bajos, de 10 m, es integral, como las europeas de
        // su largo: de frente plano y sin trompa.
        ("nl-crow-casa-rodante", 0) => return commercial::integral_motor_home(sketch),
        ("id-pdgj-bomberos-2-ejes", 0) => return diseno::pumper(sketch),
        ("id-pdgj-bomberos-3-ejes", 0) => return diseno::pumper(sketch),
        ("ie-dngeo-camion", 0) => return commercial::truck_with_cab(sketch, 2.07),
        ("ie-dngeo-camion-remolque", 0) => return commercial::truck_with_cab(sketch, 2.185),
        ("lv-lvc-furgon", 0) => return commercial::van(sketch),
        ("lv-lvc-camion-recolector", 0) => return diseno::refuse_collector(sketch),
        ("il-hanchayot-vehiculo-servicio", 0) => return diseno::refuse_collector(sketch),
        ("il-hanchayot-camion", 0) => return commercial::truck_with_cab(sketch, 2.02),
        ("il-hanchayot-camion-remolque", 0) => return commercial::truck_with_cab(sketch, 2.12),
        ("za-redbook-camion", 0) => return commercial::truck_with_cab(sketch, 2.02),
        ("za-redbook-camion-remolque", 0) => return commercial::truck_with_cab(sketch, 2.02),
        ("cz-metodika-camion", 0) => return commercial::truck_with_cab(sketch, 2.30),
        ("sk-ssc-furgon", 0) => return commercial::van(sketch),
        ("sk-ssc-camion-2-ejes", 0) => return commercial::truck_with_cab(sketch, 2.18),
        ("sk-ssc-camion-3-ejes", 0) => return commercial::truck_with_cab(sketch, 2.12),
        ("sk-ssc-camion-remolque", 0) => return commercial::truck_with_cab(sketch, 2.12),
        ("is-vhr-camion-pequeno", 0) => return commercial::truck_with_cab(sketch, 2.22),
        ("is-vhr-camion", 0) => return commercial::truck_with_cab(sketch, 2.32),
        ("is-vhr-camion-remolque-22", 0) => return commercial::truck_with_cab(sketch, 2.42),
        ("is-vhr-camion-remolque-25", 0) => return commercial::truck_with_cab(sketch, 2.42),
        ("gh-rdg-furgon", 0) => return commercial::van(sketch),
        ("hr-hc-camion-remolque-ejes-centrales", 0) => {
            return commercial::truck_with_cab(sketch, 2.23)
        }
        ("hr-hc-camion-remolque", 0) => return commercial::truck_with_cab(sketch, 2.23),
        ("us-ca-hdm-semirremolque-staa", 0) => return commercial::sleeper_tractor(sketch, 5.791),
        ("us-ca-hdm-semirremolque-legal", 0) => return commercial::sleeper_tractor(sketch, 4.572),
        ("ca-ab-hgdg-camion", 0) => return commercial::truck_with_cab(sketch, 3.25),
        ("ca-ab-hgdg-semirremolque-wb21", 0) => {
            return commercial::tractor_with_covered_tanks(sketch, 5.51)
        }
        ("ca-ab-hgdg-triple-wb33", 0) => {
            return commercial::tractor_with_covered_tanks(sketch, 4.31)
        }
        // Alberta: el automóvil, una camioneta de doble cabina; el primer
        // semirremolque del WB-23, un tren doble B, con su caja hasta 9,40 m del
        // frente y, detrás, la quinta rueda del segundo sobre su último eje; y los
        // troncos del maderero, ocho de lado a lado entre sus estacas.
        ("ca-ab-hgdg-automovil" | "ca-ab-hgdg-automovil-casa-rodante", 0) => {
            return commercial::pickup(sketch, true)
        }
        ("ca-ab-hgdg-bitren-wb23", 1) => return commercial::lead_semitrailer(sketch, 9.40),
        ("ca-ab-hgdg-tracto-maderero", 2) => return diseno::log_load(sketch, 1.50, 8),
        // Los de Ontario, con la cabina hasta donde termina la litera de su
        // modelo 3D.
        ("ca-on-mto-semirremolque-wb15", 0) => {
            return commercial::tractor_with_covered_tanks(sketch, 4.16)
        }
        ("ca-on-mto-semirremolque-wb175", 0) => {
            return commercial::tractor_with_covered_tanks(sketch, 4.61)
        }
        ("ca-on-mto-semirremolque-wb205", 0) => {
            return commercial::tractor_with_covered_tanks(sketch, 4.81)
        }
        ("ca-on-mto-doble-lcv", 0) => return commercial::tractor_with_covered_tanks(sketch, 4.52),
        ("lt-r3601-furgon", 0) => return commercial::van(sketch),
        ("lt-r3601-recolector-2-ejes", 0) => return diseno::refuse_collector(sketch),
        ("lt-r3601-recolector-3-ejes", 0) => return diseno::refuse_collector(sketch),
        // Los antetrenes de la SCT, de dos ejes, los del DG-2018, de uno
        // (el del T3S2S1S2 y el del remolque del C2R1), el dolly de dos
        // ejes del tren de carretera tipo I de Austroads, cuya cola pasa más
        // atrás del eje que la del WB-20D, los de los trenes de la VGU, de
        // Väylävirasto, de las WR-D, de la N100, de las Vejregler, de Kenia, de
        // los Países Bajos y de los países agregados desde el 24 de diciembre de
        // 2026, el del WB18 de Taiwán, de un eje, y los de los otros dobles de
        // AASHTO y de los de Columbia Británica.
        _ if id != "aashto-wb-20d" && crate::side_view::is_converter_dolly(id, index) => {
            let group = crate::side_view::rear_group(id, index);
            return commercial::tandem_converter_dolly(sketch, group);
        }
        ("ficha-camabaja-tracto-fontaine-55t", 0) => return commercial::heavy_tractor(sketch),
        ("ficha-camabaja-tracto-fontaine-55t", 1) => return commercial::lowboy_trailer(sketch),
        ("ficha-portuario-kalmar-drg450", 0) => return commercial::reach_stacker(sketch),
        // Vehículos de diseño con dibujo propio (`diseno`).
        ("se-vgu-camion-forestal", 0) => return diseno::timber_truck(sketch),
        ("se-vgu-camion-forestal", 2) => return diseno::timber_trailer(sketch),
        (
            "se-vgu-tractor-agricola" | "pl-wrd31-tractor-agricola" | "nl-crow-tractor-agricola",
            0,
        ) => return diseno::farm_tractor(sketch),
        ("se-vgu-tractor-agricola", 1) => return diseno::farm_tipper(sketch),
        ("pl-wrd31-tractor-agricola", 2 | 4) => return diseno::bale_trailer(sketch, 3),
        ("nl-crow-tractor-agricola", 1) => return diseno::bale_trailer(sketch, 4),
        ("se-vgu-cama-baja", 0)
        | ("se-vgu-semirremolque", 0)
        | ("fi-vayla-semirremolque-remolque", 0)
        | ("pl-wrd31-semirremolque", 0)
        | ("no-n100-tren-modular", 0)
        | ("dk-vr-semirremolque" | "dk-vr-tren-modular" | "dk-vr-transporte-especial", 0)
        | ("hk-tpdm-contenedor", 0)
        | (
            "ke-rdm-semirremolque-15"
            | "ke-rdm-semirremolque-18"
            | "ke-rdm-semirremolque-22"
            | "ke-rdm-interlink",
            0,
        ) => return commercial::cabover_tractor(sketch, 2.35),
        ("id-pdgj-semirremolque-4-ejes", 0) => return commercial::cabover_tractor(sketch, 2.7),
        ("id-pdgj-semirremolque-6-ejes", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("ie-dngeo-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("lv-lvc-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("il-hanchayot-semirremolque-wb12", 0) => return commercial::cabover_tractor(sketch, 2.6),
        ("il-hanchayot-semirremolque-wb15", 0) => return commercial::cabover_tractor(sketch, 2.9),
        ("za-redbook-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("cz-metodika-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.39),
        ("sk-ssc-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.4),
        ("is-vhr-semirremolque-16", 0) => return commercial::cabover_tractor(sketch, 2.27),
        ("is-vhr-semirremolque-18", 0) => return commercial::cabover_tractor(sketch, 2.8),
        ("gh-rdg-semirremolque-17", 0) => return commercial::cabover_tractor(sketch, 3.0),
        ("gh-rdg-semirremolque-21", 0) => return commercial::cabover_tractor(sketch, 3.04),
        ("hn-soptravi-semirremolque-t2-s2", 0) => return commercial::cabover_tractor(sketch, 3.25),
        ("hn-soptravi-semirremolque-t3-s2", 0) => return commercial::cabover_tractor(sketch, 3.9),
        ("hr-hc-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.26),
        ("am-hhshn-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.4),
        ("mz-ane-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.6),
        ("ca-ab-hgdg-semirremolque-wb12", 0) => return commercial::cabover_tractor(sketch, 3.25),
        ("ca-ab-hgdg-semirremolque-wb15", 0) => return commercial::cabover_tractor(sketch, 2.95),
        ("ca-ab-hgdg-semirremolque-wb17" | "ca-ab-hgdg-tracto-maderero", 0) => {
            return commercial::cabover_tractor(sketch, 3.05)
        }
        ("ca-ab-hgdg-bitren-wb23" | "ca-ab-hgdg-doble-wb28" | "ca-ab-hgdg-doble-wb36", 0) => {
            return commercial::cabover_tractor(sketch, 2.75)
        }
        ("tz-rgdm-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("ng-fmw-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("la-rdm-semirremolque-wb12" | "la-rdm-semirremolque-wb15", 0) => {
            return commercial::cabover_tractor(sketch, 2.6)
        }
        ("lt-r3601-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.35),
        ("et-era-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.6),
        ("ug-urdm-semirremolque-17" | "ug-urdm-semirremolque-21", 0) => {
            return commercial::cabover_tractor(sketch, 2.35)
        }
        ("sl-slra-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.6),
        ("ss-mrb-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.6),
        // El de los Países Bajos, con los 2,30 m de cabina del pedido.
        ("nl-crow-semirremolque", 0) => return commercial::cabover_tractor(sketch, 2.30),
        // El del WB-33D de AASHTO, de cabina avanzada y corta (1,98 m), como
        // el del WB-20D.
        ("aashto-wb-33d", 0) => return commercial::cabover_tractor(sketch, 1.98),
        // Vehículos con dibujo propio de Dinamarca y los madereros de Columbia
        // Británica y de Alberta.
        ("dk-vr-tractor-barredor", 0) => return diseno::path_tractor(sketch),
        ("dk-vr-tractor-barredor", 1) => return diseno::path_trailer(sketch),
        ("dk-vr-transporte-especial", 1) => return diseno::flatbed(sketch),
        // El soporte del jeep va en el enganche de los troncos, y el de cada
        // remolque, en el suyo: a su voladizo delantero del frente.
        ("ca-bc-tracto-maderero" | "ca-ab-hgdg-tracto-maderero", 1) => {
            let unit = sketch.unit;
            let bunk = unit.rear_axle.position + unit.hitch_from_rear_axle.unwrap_or(0.0);
            return diseno::bunk_frame(sketch, bunk);
        }
        ("ca-bc-camion-maderero", 2)
        | ("ca-bc-tracto-maderero" | "ca-ab-hgdg-tracto-maderero", 3) => {
            return diseno::bunk_frame(sketch, sketch.unit.front_overhang);
        }
        ("ca-bc-camion-maderero", 1) | ("ca-bc-tracto-maderero", 2) => {
            return diseno::log_load(sketch, 1.20, 6)
        }
        // El tracto del WB18 de Taiwán, de 4,52 m, con el pivote a 3,30 m del
        // frente y su semirremolque desde los 2,48 m: cabina frontal corta.
        ("tw-motc-doble-semirremolque-wb18", 0) => {
            return commercial::cabover_tractor(sketch, 1.90)
        }
        ("tw-motc-doble-semirremolque-wb18", 1) => {
            return commercial::box_trailer_with_drawbar(sketch)
        }
        // Los del WB12 y del WB15 de Taiwán, los del WB-15, de los dobles Rocky
        // Mountain y de los madereros de Columbia Británica y el del WB-28D de
        // AASHTO son de capó y cabina corta: la del WB-12 de AASHTO, que
        // termina 2,05 m detrás del eje delantero.
        (
            "tw-motc-semirremolque-wb12"
            | "tw-motc-semirremolque-wb15"
            | "ca-bc-semirremolque-wb15"
            | "ca-bc-doble-rmd31"
            | "ca-bc-doble-rmd32"
            | "ca-bc-camion-maderero"
            | "ca-bc-tracto-maderero"
            | "aashto-wb-28d",
            0,
        ) => {
            let axle = sketch.unit.steer_axle.as_ref().map_or(0.92, |a| a.position);
            return commercial::cabover_tractor(sketch, axle + 2.05);
        }
        ("se-vgu-cama-baja", 1) => return diseno::low_loader(sketch),
        // Los camiones de diseño de cabina avanzada, solos o con su remolque:
        // la cabina llega 0,82 m detrás del eje delantero, como la del camión
        // de 2 ejes de REDEVU.
        (
            "se-vgu-camion-pesado"
            | "se-vgu-tren-modular-25"
            | "se-vgu-tren-modular-34"
            | "fi-vayla-camion"
            | "fi-vayla-tren-modular"
            | "fi-vayla-camion-remolque"
            | "pl-wrd31-camion"
            | "pl-wrd31-camion-remolque"
            | "no-n100-camion-pequeno"
            | "no-n100-camion"
            | "no-n100-camion-remolque"
            | "dk-vr-camion"
            | "dk-vr-camion-remolque"
            | "hk-tpdm-camion-reparto"
            | "ke-rdm-camion"
            | "ke-rdm-camion-remolque"
            | "nl-crow-camion"
            | "nl-crow-camion-remolque"
            | "ss-mrb-camion"
            | "lr-mpw-camion"
            | "sl-slra-camion"
            | "et-era-camion"
            | "lt-r3601-camion-3-ejes"
            | "lt-r3601-camion-remolque"
            | "mw-lvrm-camion"
            | "ng-fmw-camion"
            | "zm-rda-camion-11"
            | "zm-rda-camion-9"
            | "tz-rgdm-camion"
            | "tz-rgdm-camion-remolque"
            | "ua-hbn-camion"
            | "ua-hbn-camion-remolque-22"
            | "ua-hbn-camion-remolque-25"
            | "mz-ane-camion"
            | "am-hhshn-camion"
            | "am-hhshn-camion-remolque"
            | "gh-rdg-camion-9"
            | "gh-rdg-camion-12"
            | "lv-lvc-camion-2-ejes"
            | "lv-lvc-camion-3-ejes"
            | "lv-lvc-camion-remolque"
            | "id-pdgj-camion-9"
            | "id-pdgj-camion-8"
            | "id-pdgj-camion-3-ejes"
            | "id-pdgj-camion-12",
            0,
        ) => {
            let axle = sketch.unit.steer_axle.as_ref().map_or(1.22, |a| a.position);
            return commercial::truck_with_cab(sketch, axle + 0.82);
        }
        _ => {}
    }
    if vehicle.units.len() == 1 {
        match id {
            "ficha-pickup-ford-f150-xl-2024" => return commercial::pickup(sketch, false),
            "ficha-pickup-toyota-hilux-hl3" => return commercial::pickup(sketch, true),
            "ficha-furgon-iveco-daily-42s-3520-2026"
            | "ficha-furgon-iveco-daily-42s-4100-2026"
            | "es31ic-furgon"
            | "jp-kozorei-vehiculo-pequeno"
            | "kr-gujo-vehiculo-pequeno" => return commercial::van(sketch),
            // Su eje delantero va a 2,5 m del frente: la cabina llega 0,82 m
            // detrás de él, como la del camión de 2 ejes de REDEVU (2,04 m
            // de cabina y 1,22 m de voladizo), y no se queda delante del eje.
            "kr-gujo-camion" => return commercial::truck_with_cab(sketch, 3.32),
            // El del vehículo de servicio de Austroads va a 1,50 m y el de su
            // camión o bus rígido, a 2,20 m: su cabina llega también 0,82 m
            // detrás de él.
            "au-austroads-vehiculo-servicio" => return commercial::truck_with_cab(sketch, 2.32),
            "au-austroads-camion-bus-rigido" => return commercial::truck_with_cab(sketch, 3.02),
            "se-vgu-camion-cisterna" => return diseno::tank_truck(sketch),
            "se-vgu-bomberos-escala" => return diseno::ladder_truck(sketch),
            "se-vgu-quitanieves" => return diseno::snow_plough(sketch),
            "pl-wrd31-camion-municipal" | "dk-vr-camion-recolector" => {
                return diseno::refuse_collector(sketch)
            }
            "hk-tpdm-bomberos" => return diseno::platform_fire_truck(sketch),
            "nl-crow-scooter-movilidad" => return diseno::mobility_scooter(sketch),
            "nl-crow-ambulancia" => return commercial::ambulance_sprinter(sketch),
            "nl-crow-cosechadora" => return diseno::combine_harvester(sketch),
            "nl-crow-camion-rescate" => return diseno::recovery_truck(sketch),
            "nl-crow-bomberos" => return diseno::turntable_ladder(sketch),
            "aashto-s-bus-11" => return diseno::school_bus(sketch),
            "ficha-camion-hino-300-616-tolva-2525" => return commercial::tipper(sketch, false),
            "ficha-camion-hino-300-717-tolva" => return commercial::tipper(sketch, true),
            // Cabina hasta FOH + WB − CA = 1,400 + 3,988 − 3,315 m (ficha
            // HS700SS2848-0526).
            "ficha-tracto-hino-ss-2848" => return commercial::cabover_tractor(sketch, 2.073),
            "ficha-minero-cat-777-05" | "ficha-minero-cat-798-ac" => {
                return commercial::mining(sketch, id == "ficha-minero-cat-798-ac")
            }
            "ficha-grua-tadano-gr-500exl" => return commercial::mobile_crane(sketch),
            "ficha-retroexcavadora-case-580n-s2" | "ficha-retroexcavadora-deere-310sl" => {
                return commercial::backhoe(sketch)
            }
            "ficha-manipulador-manitou-mt-625-h" => return commercial::telehandler(sketch),
            "ficha-horquilla-linde-h25d" => return commercial::forklift(sketch),
            "ficha-minicargador-bobcat-s650" => return commercial::skid_steer(sketch),
            "ficha-rodillo-dynapac-cc1400-vi" => return commercial::tandem_roller(sketch),
            "ficha-barredora-schmidt-swingo-200" => return commercial::sweeper(sketch),
            "ficha-moto-honda-crf250l" => return commercial::enduro_motorcycle(sketch),
            "ficha-moto-honda-pcx160" => return commercial::scooter(sketch),
            "ficha-moto-yamaha-mt03" => return commercial::motorcycle(sketch),
            "ficha-triciclo-honda-gyro-canopy" => return commercial::tricycle(sketch),
            "ficha-bicicleta" => return commercial::bicycle(sketch),
            "ficha-ambulancia-sprinter-419" => return commercial::ambulance_sprinter(sketch),
            "ficha-bomberos-rosenbauer-l32a-xs" => return commercial::aerial_ladder(sketch),
            "ficha-camion-recolector-econic-faun" => return commercial::refuse_truck(sketch),
            "ficha-camion-mixer-arocs-3236" => return commercial::concrete_mixer(sketch),
            "ficha-cargador-cat-950gc" => return commercial::wheel_loader(sketch),
            "ficha-dumper-cat-745" => return commercial::articulated_hauler(sketch),
            "ficha-motoniveladora-cat-140" => return commercial::motor_grader(sketch),
            "ficha-minero-epiroc-st14" => return commercial::underground_lhd(sketch),
            "ficha-excavadora-cat-320" => return commercial::tracked_excavator(sketch),
            _ if kind == Silhouette::Auto
                && vehicle.units[0]
                    .steer_axle
                    .as_ref()
                    .is_some_and(|a| a.track == 0.0) =>
            {
                if vehicle.units[0].rear_axle.track == 0.0 {
                    return commercial::motorcycle(sketch);
                }
                return commercial::tricycle(sketch);
            }
            _ => {}
        }
    }
    match (kind, index) {
        (Silhouette::Auto, 0) => passenger::draw(sketch, id),
        (Silhouette::Bus, 0) => commercial::bus(sketch, id, true, true),
        (Silhouette::BusArticulado, _) => {
            commercial::bus(sketch, id, index == 0, index + 1 == vehicle.units.len())
        }
        (Silhouette::Camion, 0) => commercial::truck(sketch),
        (Silhouette::Semirremolque, 0) => commercial::tractor(sketch),
        _ => commercial::box_trailer(sketch),
    }
}

/// Los diámetros (m) de los neumáticos delanteros y traseros de la unidad
/// `index` de `vehicle`, en planta su largo: el de su ficha, o el de su clase
/// en los vehículos de diseño, salvo el automóvil del P/T y del P/B de
/// AASHTO, que lleva los de la Ford F-150 con que se dibuja. Sin el tope
/// gráfico de `Sketch::tyres`. Con ellos la huella cuenta el neumático que
/// gira en su lugar (`sweep`): la de ese automóvil sale algo más ancha que
/// la del vehículo P solo, del lado seguro.
pub(crate) fn tyre_diameters(vehicle: &Vehicle, index: usize) -> (f64, f64) {
    let id = vehicle.catalogue_id();
    if id == "ficha-camabaja-tracto-fontaine-55t" && index > 0 {
        return (0.96, 0.96);
    }
    // Los remolques de los vehículos recreativos de AASHTO (la casa rodante
    // del P/T y el bote del P/B y del MH/B), las casas rodantes de Austroads
    // y de la VGU y los remolques de automóvil de los Países Bajos llevan
    // neumáticos de automóvil: el largo gráfico de su clase.
    if index > 0
        && matches!(
            id,
            "aashto-p-t"
                | "aashto-p-b"
                | "aashto-mh-b"
                | "ca-ab-hgdg-automovil-casa-rodante"
                | "au-austroads-automovil-remolque"
                | "se-vgu-automovil-casa-rodante"
                | "nl-crow-automovil-caballos"
                | "nl-crow-automovil-remolque"
                | "nl-crow-automovil-bote"
        )
    {
        return (0.66, 0.66);
    }
    // El remolque del tractor agrícola de la VGU, a la escala vertical de su
    // figura (1,15 m).
    if (id, index) == ("se-vgu-tractor-agricola", 1) {
        return (1.15, 1.15);
    }
    // El del tractor barredor danés, a la escala de su lámina.
    if (id, index) == ("dk-vr-tractor-barredor", 1) {
        return (0.69, 0.69);
    }
    if index > 0 {
        return (0.98, 0.98);
    }
    match id {
        // Los tractores agrícolas: el de la VGU, a la escala vertical de su
        // figura (1,55 y 1,84 m); el de las WR-D, más chico, con los que
        // caben entre sus ejes, a 2,48 m.
        "se-vgu-tractor-agricola" => return (1.55, 1.85),
        "pl-wrd31-tractor-agricola" => return (1.25, 1.70),
        // El tractor barredor danés, a la escala de su lámina (0,69 y 1,05 m).
        "dk-vr-tractor-barredor" => return (0.69, 1.05),
        // Los de los Países Bajos (pedido n.º 28), que no los da: tamaños
        // corrientes en un tractor de 3,00 m de ancho, en una cosechadora y
        // en un scooter de movilidad.
        "nl-crow-tractor-agricola" => return (1.55, 2.00),
        "nl-crow-cosechadora" => return (1.85, 1.40),
        "nl-crow-scooter-movilidad" => return (0.28, 0.28),
        // 18.00-25 de puerto: 1,666 a 1,675 m (BKT, Titan); X = 0,835 m.
        "ficha-portuario-kalmar-drg450" => return (1.670, 1.670),
        "ficha-cargador-cat-950gc" => return (1.615, 1.615),
        "ficha-dumper-cat-745" => return (1.875, 1.875),
        "ficha-motoniveladora-cat-140" => return (1.350, 1.350),
        "ficha-minero-epiroc-st14" => return (1.798, 1.798),
        "ficha-excavadora-cat-320" => return (0.800, 0.800),
        "ficha-retroexcavadora-case-580n-s2" => return (0.831, 1.314),
        "ficha-retroexcavadora-deere-310sl" => return (0.966, 1.314),
        "ficha-manipulador-manitou-mt-625-h" => return (0.831, 0.831),
        "ficha-horquilla-linde-h25d" => return (0.584, 0.580),
        "ficha-minicargador-bobcat-s650" => return (0.828, 0.828),
        "ficha-rodillo-dynapac-cc1400-vi" => return (0.882, 0.882),
        "ficha-barredora-schmidt-swingo-200" => return (0.696, 0.696),
        "ficha-moto-yamaha-mt03" => return (0.586, 0.628),
        "ficha-moto-honda-pcx160" => return (0.510, 0.512),
        "ficha-moto-honda-crf250l" => return (0.678, 0.650),
        "ficha-triciclo-honda-gyro-canopy" => return (0.506, 0.386),
        "ficha-bicicleta" => return (0.700, 0.700),
        // 315/60R22.5 delante y 275/70R22.5 detrás (especificación de
        // construcción de TfL, apartado 2.1).
        "ficha-bus-wrightbus-new-routemaster" => return (0.9495, 0.9565),
        _ => {}
    }
    let d = tyre_diameter(vehicle, index);
    (d, d)
}

/// Si el vehículo va sobre orugas: cada una se calcula como una rueda en la rueda
/// guía y otra en la motriz, pero apoya entera, de una a la otra.
pub(crate) fn on_tracks(vehicle: &Vehicle) -> bool {
    vehicle.catalogue_id() == "ficha-excavadora-cat-320"
}

/// Los tractores de la VGU, de las WR-D, de las Vejregler y de los Países
/// Bajos: sus ruedas, más grandes que el tope gráfico de `Sketch::tyres` para
/// su largo, van en su tamaño real.
pub(super) fn is_farm_tractor(vehicle: &Vehicle, index: usize) -> bool {
    index == 0
        && matches!(
            vehicle.catalogue_id(),
            "se-vgu-tractor-agricola"
                | "pl-wrd31-tractor-agricola"
                | "dk-vr-tractor-barredor"
                | "nl-crow-tractor-agricola"
        )
}

/// Las motocicletas y el triciclo de las fichas dibujan sus neumáticos en su
/// tamaño real: de largo, el diámetro de `tyre_diameters`, el mismo de su
/// vista lateral y de su modelo 3D, sin el tope gráfico de `Sketch::tyres`.
pub(super) fn true_size_tyres(vehicle: &Vehicle) -> bool {
    matches!(
        vehicle.catalogue_id(),
        "ficha-moto-yamaha-mt03"
            | "ficha-moto-honda-pcx160"
            | "ficha-moto-honda-crf250l"
            | "ficha-triciclo-honda-gyro-canopy"
    )
}

fn tyre_diameter(vehicle: &Vehicle, index: usize) -> f64 {
    if index > 0 {
        return 0.98;
    }
    // Sección nominal de las fichas de fabricante. En los vehículos de
    // diseño, este largo gráfico del neumático se toma por clase, salvo en
    // los que abajo llevan un tamaño.
    let tyre = |section: f64, aspect: f64, rim: f64| rim * 0.0254 + section * aspect * 0.00002;
    match vehicle.catalogue_id() {
        "ficha-automovil-toyota-auris" | "ficha-automovil-toyota-prius-2021" => {
            tyre(195., 65., 15.)
        }
        "ficha-automovil-toyota-aygo-x" => tyre(175., 65., 17.),
        "ficha-automovil-toyota-corolla-hatch-2023"
        | "ficha-automovil-toyota-corolla-touring-2023" => tyre(205., 55., 16.),
        "ficha-automovil-toyota-gt86-2017" => tyre(215., 45., 17.),
        "ficha-automovil-toyota-yaris-2022" => tyre(195., 55., 16.),
        "ficha-sedan-toyota-camry-2002" => tyre(215., 60., 16.),
        "ficha-suv-toyota-chr-2024" => tyre(215., 60., 17.),
        "ficha-suv-toyota-highlander-2021" => tyre(235., 55., 20.),
        "ficha-suv-toyota-land-cruiser-48v-2026" => tyre(265., 60., 20.),
        "ficha-suv-toyota-rav4-hybrid" => tyre(225., 65., 17.),
        // El automóvil del P/T y del P/B de AASHTO se dibuja como la F-150,
        // con sus neumáticos y no con el largo de su clase: su huella al
        // girar en su lugar sale algo más ancha que la del vehículo P solo
        // (lado seguro).
        "ficha-pickup-ford-f150-xl-2024" | "aashto-p-t" | "aashto-p-b" => tyre(245., 70., 17.),
        "ficha-pickup-toyota-hilux-hl3" => tyre(255., 70., 15.),
        "ficha-furgon-iveco-daily-42s-3520-2026"
        | "ficha-furgon-iveco-daily-42s-4100-2026"
        | "ficha-ambulancia-sprinter-419"
        | "nl-crow-ambulancia"
        // Los furgones de diseño, cuyas normas no dan el neumático.
        | "es31ic-furgon"
        | "jp-kozorei-vehiculo-pequeno"
        | "kr-gujo-vehiculo-pequeno" => tyre(235., 65., 16.),
        "ficha-bomberos-rosenbauer-l32a-xs"
        | "ficha-camion-recolector-econic-faun"
        | "ficha-camion-mixer-arocs-3236"
        | "ficha-camabaja-tracto-fontaine-55t" => tyre(315., 80., 22.5),
        "ficha-camion-hino-300-616-tolva-2525" => tyre(185., 85., 16.),
        "ficha-camion-hino-300-717-tolva" => tyre(215., 85., 16.),
        "ficha-tracto-hino-ss-2848"
        | "ficha-bus-marcopolo-paradiso-1800dd"
        | "ficha-bus-volvo-access-euro-6"
        | "ficha-bus-volvo-procity-euro-6"
        | "ficha-bus-eletra-basico-piso-baixo"
        | "ficha-bus-eletra-basico-piso-alto" => tyre(295., 80., 22.5),
        "ficha-bus-eletra-escolar" => tyre(275., 80., 22.5),
        "ficha-bus-mercedes-benz-ecitaro"
        | "ficha-bus-mercedes-benz-ecitaro-g"
        | "ficha-bus-iveco-urbanway-12-gnc"
        | "ficha-bus-iveco-urbanway-18-gnc"
        | "ficha-bus-heuliez-gx-337-elec"
        | "ficha-bus-heuliez-gx-437-elec"
        | "ficha-bus-bluebus-12"
        | "ficha-bus-volvo-7900-electric-articulated-18"
        | "ficha-bus-mercedes-benz-citaro-k"
        | "ficha-bus-alexander-dennis-enviro400ev-londres"
        | "ficha-bus-alexander-dennis-enviro400-115"
        | "ficha-bus-menarini-citymood-10"
        | "ficha-bus-menarini-citymood-12"
        | "ficha-bus-menarini-citymood-12e"
        | "ficha-bus-menarini-citymood-18"
        | "ficha-bus-wrightbus-streetdeck-106"
        | "ficha-bus-isuzu-erga-lv290n5"
        | "ficha-bus-isuzu-erga-lv290q5"
        | "ficha-bus-isuzu-erga-ev-lv828l1"
        | "ficha-bus-toyota-sora-yv828la"
        | "ficha-bus-fuso-aero-star-mp38fkfw"
        | "ficha-bus-fuso-aero-star-mp38fmfw" => tyre(275., 70., 22.5),
        "ficha-bus-alexander-dennis-enviro400ev" => tyre(305., 70., 22.5),
        "ficha-bus-alexander-dennis-enviro200-108" | "ficha-bus-alexander-dennis-enviro200-89" => {
            tyre(265., 70., 19.5)
        }
        "ficha-bus-isuzu-erga-mio-lr290j6" => tyre(245., 70., 19.5),
        "ficha-bus-fuso-rosa-swb-22"
        | "ficha-bus-fuso-rosa-lwb-standard"
        // El minibús de Suecia y el bus ligero de Hong Kong, cuyas normas no
        // dan el neumático, llevan la forma del Rosa. El segundo toma un
        // tamaño próximo, porque con el del Rosa el paso de la rueda trasera
        // quiebra una ventana.
        | "se-vgu-minibus" => tyre(205., 85., 16.),
        "hk-tpdm-bus-ligero" => tyre(225., 75., 16.),
        // Los minibuses y los buses chicos de Indonesia, cuya norma no da el
        // neumático: tamaños corrientes en vehículos de su porte, y en los dos
        // minibuses, uno con el que el paso de rueda no quiebra las ventanas.
        "id-pdgj-minibus-5" => tyre(215., 70., 15.),
        "id-pdgj-minibus-6" => tyre(215., 75., 17.5),
        "id-pdgj-bus-7" | "id-pdgj-bus-8" => 0.81,
        "id-pdgj-bus-urbano-7" => tyre(245., 70., 19.5),
        // El furgón de Letonia, cuya guía no da el neumático: el de los demás
        // furgones de diseño.
        "lv-lvc-furgon" => tyre(235., 65., 16.),
        // El furgón y el camión de dos ejes de Eslovaquia, cuyo estudio no da el
        // neumático: el de los demás furgones de diseño y uno corriente en los
        // camiones de 12 t.
        "sk-ssc-furgon" => tyre(235., 65., 16.),
        "sk-ssc-camion-2-ejes" => tyre(265., 70., 19.5),
        // Y sus buses: los que da el catálogo de su fabricante, en el articulado
        // el de los ejes traseros.
        "sk-ssc-bus" => tyre(285., 70., 19.5),
        "sk-ssc-bus-articulado" => tyre(275., 70., 22.5),
        // Los de Islandia, del diámetro que da su guía de configuración
        // («Tire Size»).
        "is-vhr-automovil" => 0.686,
        "is-vhr-camion-pequeno" => 0.660,
        "is-vhr-camion" | "is-vhr-bus-3-ejes" | "is-vhr-bus-articulado" | "is-vhr-semirremolque-16" => 1.016,
        "is-vhr-semirremolque-18" => 1.118,
        "is-vhr-camion-remolque-22" | "is-vhr-camion-remolque-25" => 1.076,
        // El furgón de Ghana, cuya guía no da el neumático: el de los demás
        // furgones de diseño.
        "gh-rdg-furgon" => tyre(235., 65., 16.),
        // El automóvil de Honduras, cuyo manual no da el neumático: el del Toyota
        // Prado de la serie 250 que se vende allá, del que toma el alto.
        "hn-soptravi-automovil" => tyre(265., 65., 18.),
        // Los 4×4 de Mozambique y de Kenia, cuyos manuales no dan el neumático: el
        // del Toyota Land Cruiser 78, cuyo alto toman.
        "mz-ane-utilitario" | "ke-rdm-utilitario" => tyre(225., 95., 16.),
        // El automóvil de Alberta se dibuja como la camioneta de la que toma
        // el alto, la Toyota Tundra, con sus neumáticos 265/70R18.
        "ca-ab-hgdg-automovil" | "ca-ab-hgdg-automovil-casa-rodante" => tyre(265., 70., 18.),
        // El automóvil de Tanzania, cuyo manual no da el neumático: el que la hoja
        // de Toyota que cita el 4×4 de Kenia da al Land Cruiser 78.
        "tz-rgdm-automovil" => tyre(225., 95., 16.),
        // Los dos vehículos livianos de Zambia, cuyo manual no da el neumático: los
        // de las hojas de los Toyota cuyo alto toman, el Land Cruiser 300 y el 78.
        "zm-rda-automovil" => tyre(265., 65., 18.),
        "zm-rda-utilitario" => tyre(225., 95., 16.),
        // El automóvil de Malaui, cuyo manual no da el neumático: el del Toyota Land
        // Cruiser 78, cuyo alto toma.
        "mw-lvrm-automovil" => tyre(225., 95., 16.),
        // El furgón de Lituania, cuya norma no da el neumático: el de los demás
        // furgones de diseño.
        "lt-r3601-furgon" => tyre(235., 65., 16.),
        // El 4×4 de Etiopía, cuyo manual no da el neumático: el del Toyota Land
        // Cruiser 78, cuyo alto toma.
        "et-era-utilitario" => tyre(225., 95., 16.),
        // El 4×4 de Uganda, cuyo manual no da el neumático: el del Toyota Land
        // Cruiser 78, cuyo alto toma.
        "ug-urdm-utilitario" => tyre(225., 95., 16.),
        // El 4×4 de Sudán del Sur, cuyo manual no da el neumático: el del Toyota Land
        // Cruiser 78, cuyo alto toma.
        "ss-mrb-utilitario" => tyre(225., 95., 16.),
        "ficha-minero-cat-777-05" => 2.730,
        "ficha-minero-cat-798-ac" => 4.029,
        "ficha-grua-tadano-gr-500exl" => tyre(505., 95., 25.),
        "ficha-bomberos-unimog-u5023-varus" => 1.189,
        _ if vehicle.silhouette_kind() == Silhouette::Auto => 0.66,
        _ => 1.0,
    }
}
