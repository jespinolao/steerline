//! Tiempo de tope a tope del volante: lo que tarda el conductor en llevar la
//! dirección de un tope al otro, con su fuente.
//!
//! La norma va primero. Austroads AP-G34-23 (2023), §3.5, fija un mismo
//! tiempo para todos los vehículos: 6 s, con los giros trazados a 5 km/h
//! (§3.1). Es `STANDARD`, la opción por defecto de «Simular». La guía danesa
//! de las curvas de giro (Vejregler, 2020) recomienda el mismo.
//!
//! El tiempo de cada vehículo (`for_vehicle`) es la segunda opción, y solo
//! existe con fuente:
//! - el que publica su fabricante;
//! - en un camión o un bus de diseño de la VGU sueca (2024:148), el que da
//!   ella para su clase: 7 s en los articulados y 7,4 s en los rígidos,
//!   también en el camión de un articulado sin sus remolques; en uno de
//!   las Vejregler danesas, los 6 s que recomienda su guía;
//! - en un vehículo de diseño de la DN-GEO-03060 irlandesa, el que imprime su
//!   lámina: 3 s los dos conjuntos, 4 s el automóvil y el bus, y 6 s el camión y
//!   el bus articulado;
//! - en uno de las reglas islandesas (Veghönnunarreglur), los 6 s de su guía de
//!   configuración;
//! - en un vehículo de diseño del HDM de California, los 6 s que imprime su
//!   lámina;
//! - en el doble de Ontario, los 6 s de la guía de las combinaciones largas de
//!   su ministerio;
//! - si no hay ninguno de esos, el de su clase en las láminas de Auckland Transport
//!   (2024), solo si el vehículo cabe en esa clase como la definen las
//!   láminas, por su tipo y por su largo: 4 s en autos y furgones y 6 s en
//!   camiones, dobles semirremolques, buses y carros de bomberos. Los
//!   demás vehículos de diseño de las normas toman los 6 s de Austroads: las
//!   otras no dan un tiempo para ellos.
//!
//! Los demás no tienen un tiempo publicado, y no se les supone ninguno. Una
//! copia de un vehículo de la biblioteca, aunque sea copia de otra copia,
//! hereda el valor del fabricante, el de la DN-GEO-03060,
//! el de la VGU, el de las Vejregler, el de
//! la guía islandesa, el
//! del HDM, el de
//! la guía de Ontario o el de
//! la norma; el de una clase de las láminas se juzga por el tipo y el largo
//! de la copia. Los valores van en estas tablas, por id y por clase, y no en
//! los archivos de los vehículos, así que el formato de los vehículos y de las
//! trayectorias no cambia.

use crate::library;
use crate::side_view::straight_length;
use crate::vehicle::Vehicle;

/// Qué respalda un tiempo de tope a tope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// La norma: el mismo tiempo para todos los vehículos.
    Standard,
    /// El fabricante, para ese vehículo.
    Maker,
    /// Una guía oficial, para la clase del vehículo.
    Class,
}

/// Un tiempo de tope a tope del volante y su fuente.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LockToLock {
    /// Segundos para llevar el volante de un tope al otro.
    pub seconds: f64,
    pub basis: Basis,
    /// El documento y dónde da el valor.
    pub document: &'static str,
    pub locator: &'static str,
}

/// La norma: 6 s para todos los vehículos.
pub const STANDARD: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Standard,
    document: "Austroads · Design Vehicles and Turning Path Templates Guide (AP-G34-23, Ed. 4.0, mayo de 2023)",
    locator: "§3.5 Software Parameters, p. 14: el tiempo de tope a tope, lo que tarda el conductor en llevar la dirección de un tope al otro en un solo movimiento continuo, se fija en 6 s para todos los vehículos; §3.1: giros trazados a 5 km/h",
};

const AUCKLAND: &str = "Auckland Transport · Transport Design Manual, Vehicle Tracking Envelopes, versión 2 (láminas VT0100 a VT1414, aprobadas el 14-08-2024)";

/// Autos, sedanes, SUV y pickups solos, hasta el auto del percentil 95.
const CAR: LockToLock = LockToLock {
    seconds: 4.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 4,00 s en los autos de los percentiles 50, 85 y 95, también con remolque, con bote o con casa rodante. Largos de las láminas: 4,580, 4,888 y 5,060 m (VT0200, VT0100 y VT0201, pp. 9, 2 y 10 del PDF)",
};

/// Furgones solos, hasta el furgón de reparto.
const VAN: LockToLock = LockToLock {
    seconds: 4.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 4,00 s en el furgón de reparto. Largo de su lámina: 6,363 m (VT0101, p. 3 del PDF)",
};

/// Camiones rígidos, de 8,3 a 12,6 m.
const TRUCK: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en los camiones rígidos. Largos de las láminas: de 8,300 m (VT0102, p. 4 del PDF) a 12,600 m (VT0104, p. 6 del PDF)",
};

/// Camiones rígidos con remolque, de 22,236 a 23,15 m.
const TRUCK_AND_TRAILER: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en los camiones con remolque. Largos de las láminas: de 22,236 m (VT0412, p. 37 del PDF) a 23,150 m (VT0411, portaautos, p. 36 del PDF), con VT0205 (23,046 m, p. 14 del PDF) entre ellas",
};

/// Tractos con semirremolque, de 17,9 a 19,38 m.
const SEMI_TRAILER: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en los camiones con semirremolque. Largos de las láminas: de 17,900 m (VT0204, p. 13 del PDF) a 19,380 m (VT0105, p. 7 del PDF), con VT0413 (17,930 m, p. 38 del PDF) entre ellas",
};

/// Dobles semirremolques, hasta 22,35 m.
const DOUBLE_SEMI_TRAILER: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de su lámina: 6,00 s en el doble semirremolque, un tracto con un semirremolque, un antetren y un segundo semirremolque. Largo de su lámina: 22,350 m (VT0414, p. 39 del PDF), la única lámina de un doble semirremolque",
};

/// Buses rígidos, de 11,3 a 14,5 m.
const BUS: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en los buses rígidos (también eléctricos, de dos pisos y con eje trasero direccional). Largos de las láminas: de 11,300 m (VT0306, p. 21 del PDF) a 14,500 m (VT0303, p. 18 del PDF)",
};

/// Buses articulados, hasta 19 m.
const ARTICULATED_BUS: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en el bus articulado. Largo de su lámina: 19,000 m (VT0302, p. 17 del PDF), la única lámina de un bus articulado",
};

/// Carros de bomberos de 9,05 a 10,7 m.
const FIRE: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: AUCKLAND,
    locator: "tiempo de tope a tope de cada lámina: 6,00 s en los carros de bomberos. Largos de las láminas: de 9,050 m (VT0407, p. 32 del PDF) a 10,700 m (VT0409, p. 34 del PDF)",
};

/// El camión articulado Caterpillar 745, de su ficha.
const CAT_745: LockToLock = LockToLock {
    seconds: 4.8,
    basis: Basis::Maker,
    document: "Caterpillar · 745 Articulated Truck Technical Specifications (AEXQ3096-03, 06-2025)",
    locator: "p. 5, Steering: Lock to Lock 4.8 seconds @ 60 rpm (del volante), de 45° de articulación a un lado a 45° al otro",
};

const VGU: &str = "Trafikverket (Suecia) · VGU, Vägars och gators utformning: Krav, Grundvärden (publicación 2024:148, revisada el 16-12-2026)";

/// Los camiones y buses rígidos de la VGU.
const VGU_RIGID: LockToLock = LockToLock {
    seconds: 7.4,
    basis: Basis::Class,
    document: VGU,
    locator: "p. 16 del PDF, Tabell 3.4, valores generales de los camiones y buses para los programas de trayectorias: «Max ”Lock-to-lock time”», columna del giro teórico de los vehículos rígidos («stela fordon»), 7,4 s: 42,5° a cada lado, a 11,5° por segundo",
};

/// Los camiones y buses articulados de la VGU.
const VGU_ARTICULATED: LockToLock = LockToLock {
    seconds: 7.0,
    basis: Basis::Class,
    document: VGU,
    locator: "p. 16 del PDF, Tabell 3.4, valores generales de los camiones y buses para los programas de trayectorias: «Max ”Lock-to-lock time”», columna del giro teórico de los vehículos articulados («ledade fordon»), 7 s: 40° a cada lado, a 11,5° por segundo",
};

/// Los vehículos tipo de las Vejregler danesas.
const VEJREGLER: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: "Vejdirektoratet (Dinamarca) · Vejregler: Anvendelse af arealbehovskurver for typekøretøjer (guía de proyecto, diciembre de 2020)",
    locator: "apartado 6.1, p. 15: recomienda poner en 6,0 s el tiempo de tope a tope («lock to lock time») de las curvas de giro, el que tarda un conductor medio, en condiciones normales, en llevar el volante de un tope al otro; lo considera de validez general, según estudios canadienses",
};

const DN_GEO: &str = "Transport Infrastructure Ireland (Irlanda) · Geometric Design of Junctions (DN-GEO-03060, mayo de 2023)";

/// El tracto con semirremolque y el camión con remolque de la norma irlandesa.
const DN_GEO_COMBINATIONS: LockToLock = LockToLock {
    seconds: 3.0,
    basis: Basis::Class,
    document: DN_GEO,
    locator: "Appendix A «Design Vehicles», p. 170, láminas «FTA Design Articulated Vehicle (1998)» y «FTA Design Drawbar Vehicle (1998)»: «Lock to Lock Time», 3,00 s",
};

/// El automóvil y el bus de 12 m de la norma irlandesa.
const DN_GEO_CAR_AND_BUS: LockToLock = LockToLock {
    seconds: 4.0,
    basis: Basis::Class,
    document: DN_GEO,
    locator: "Appendix A «Design Vehicles», láminas «DB32 Private Car», p. 170, y «'Standard' Rigid Bus», p. 171: «Lock to Lock Time», 4,00 s",
};

/// El camión y el bus articulado de la norma irlandesa.
const DN_GEO_TRUCK_AND_ARTICULATED_BUS: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: DN_GEO,
    locator: "Appendix A «Design Vehicles», láminas «11m (Large) Rigid Truck (12.5m min. radius)», p. 170, y «Bendi-Bus», p. 171: «Lock to Lock Time», 6,00 s",
};

/// Los vehículos de diseño de las reglas islandesas (Veghönnunarreglur).
const VEGAGERDIN: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: "Vegagerdin (Islandia) · Guía de configuración de los vehículos de diseño (archivo de mayo de 2009)",
    locator: "«Leiðbeiningar við uppsetningu á hönnunarökutækjum…», pp. 1 a 9, una por vehículo: «Lock to Lock Time», «6 sec.», en los nueve",
};

/// Los vehículos de diseño del HDM de California.
const CALTRANS: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: "California Department of Transportation (Caltrans) · Highway Design Manual, 7.ª edición, capítulo 400: Intersections at Grade (septiembre de 2023)",
    locator: "Figures 404.5A a 404.5G, pp. 400-19 a 400-25: «Lock to Lock Time», 6 seconds, en las siete; Index 404.5(5), p. 400-26",
};

/// El doble de Ontario.
const MTO_LCV: LockToLock = LockToLock {
    seconds: 6.0,
    basis: Basis::Class,
    document: "Ministry of Transportation, Ontario (Canadá) · Long Combination Vehicles, Best Practices for Design (septiembre de 2021)",
    locator: "Figure A-1 «LCV Design Vehicle Input Parameters», p. A-1: «Lock to lock time», «6.00 sec.»; la Figure A-2, en la misma página, y el Appendix E, Figure 1, p. 2, dan lo mismo",
};

/// Los vehículos de la biblioteca cuyo tiempo no es el de su clase en las
/// láminas, por id: la Cat 745, con el de su fabricante; los de diseño cuya
/// norma lo da, con el de ella; y los demás de diseño, con los 6 s de
/// Austroads (su clase, como «automóvil» o «semirremolque», podría darles el
/// de Auckland Transport).
static BY_ID: [(&str, LockToLock); 360] = [
    ("ficha-dumper-cat-745", CAT_745),
    ("aashto-p", STANDARD),
    ("aashto-su-9", STANDARD),
    ("aashto-wb-28d", STANDARD),
    ("aashto-wb-33d", STANDARD),
    ("aashto-bus-12", STANDARD),
    ("aashto-bus-14", STANDARD),
    ("aashto-city-bus", STANDARD),
    ("aashto-s-bus-11", STANDARD),
    ("aashto-s-bus-12", STANDARD),
    ("aashto-a-bus", STANDARD),
    ("aashto-mh", STANDARD),
    ("aashto-mh-b", STANDARD),
    ("aashto-p-b", STANDARD),
    ("aashto-p-t", STANDARD),
    ("aashto-su-12", STANDARD),
    ("aashto-wb-12", STANDARD),
    ("aashto-wb-19", STANDARD),
    ("aashto-wb-20", STANDARD),
    ("aashto-wb-20d", STANDARD),
    ("dg2018-b2", STANDARD),
    ("dg2018-b3-1", STANDARD),
    ("dg2018-b4-1", STANDARD),
    ("dg2018-ba-1", STANDARD),
    ("dg2018-c2r1", STANDARD),
    ("dg2018-t2s1", STANDARD),
    ("dg2018-t3s2s1s2", STANDARD),
    ("dg2018-t3s2s2", STANDARD),
    ("dg2018-t3s3", STANDARD),
    ("redevu-auto-468", STANDARD),
    ("redevu-auto-579", STANDARD),
    ("redevu-bus-articulado-clase-c", STANDARD),
    ("redevu-bus-clase-a", STANDARD),
    ("redevu-bus-clase-b", STANDARD),
    ("redevu-bus-interurbano", STANDARD),
    ("redevu-camion-2-ejes", STANDARD),
    ("redevu-tracto-semirremolque", STANDARD),
    ("es31ic-turismo", STANDARD),
    ("es31ic-furgon", STANDARD),
    ("es31ic-autobus-rigido", STANDARD),
    ("es31ic-autobus-articulado", STANDARD),
    ("es31ic-camion-ligero", STANDARD),
    ("es31ic-vehiculo-articulado", STANDARD),
    ("es31ic-tren-de-carretera", STANDARD),
    ("jp-kozorei-turismo", STANDARD),
    ("jp-kozorei-vehiculo-pequeno", STANDARD),
    ("jp-kozorei-camion", STANDARD),
    ("jp-kozorei-semirremolque", STANDARD),
    ("kr-gujo-turismo", STANDARD),
    ("kr-gujo-vehiculo-pequeno", STANDARD),
    ("kr-gujo-camion", STANDARD),
    ("kr-gujo-semirremolque", STANDARD),
    ("cn-jtg-d20-turismo", STANDARD),
    ("cn-jtg-d20-camion", STANDARD),
    ("cn-jtg-d20-bus-articulado", STANDARD),
    ("mx-sct-c", STANDARD),
    ("mx-sct-de-1890", STANDARD),
    ("mx-sct-de-1980", STANDARD),
    ("mx-sct-de-2545", STANDARD),
    ("mx-sct-de-2970", STANDARD),
    ("br-dnit-vp", STANDARD),
    ("br-dnit-co", STANDARD),
    ("br-dnit-o", STANDARD),
    ("br-dnit-or", STANDARD),
    ("br-dnit-ca", STANDARD),
    ("br-dnit-bt7", STANDARD),
    ("br-dnit-cg", STANDARD),
    ("br-dnit-bt9", STANDARD),
    ("br-dnit-btl", STANDARD),
    ("au-austroads-automovil", STANDARD),
    ("au-austroads-automovil-remolque", STANDARD),
    ("au-austroads-vehiculo-servicio", STANDARD),
    ("au-austroads-camion-bus-rigido", STANDARD),
    ("au-austroads-bus-rigido-largo", STANDARD),
    ("au-austroads-bus-articulado", STANDARD),
    ("au-austroads-semirremolque", STANDARD),
    ("au-austroads-semirremolque-largo", STANDARD),
    ("au-austroads-bitren-25", STANDARD),
    ("au-austroads-bitren-26", STANDARD),
    ("au-austroads-tren-tipo-1", STANDARD),
    ("au-austroads-tritren", STANDARD),
    ("nz-rts18-camion-mediano", STANDARD),
    ("nz-rts18-camion-grande", STANDARD),
    ("nz-rts18-semirremolque", STANDARD),
    ("nz-rts18-bus-turismo", STANDARD),
    ("se-vgu-automovil", STANDARD),
    ("se-vgu-automovil-casa-rodante", STANDARD),
    ("se-vgu-minibus", VGU_RIGID),
    ("se-vgu-camion-cisterna", VGU_RIGID),
    ("se-vgu-camion-pesado", VGU_RIGID),
    ("se-vgu-bus-urbano", VGU_RIGID),
    ("se-vgu-bus-largo", VGU_RIGID),
    ("se-vgu-bus-3-ejes", VGU_RIGID),
    ("se-vgu-bus-3-ejes-direccional", VGU_RIGID),
    ("se-vgu-bus-articulado", VGU_ARTICULATED),
    ("se-vgu-semirremolque", VGU_ARTICULATED),
    ("se-vgu-camion-forestal", VGU_ARTICULATED),
    ("se-vgu-tractor-agricola", STANDARD),
    ("se-vgu-tren-modular-25", VGU_ARTICULATED),
    ("se-vgu-tren-modular-34", VGU_ARTICULATED),
    ("se-vgu-cama-baja", VGU_ARTICULATED),
    ("se-vgu-bomberos-escala", VGU_RIGID),
    ("se-vgu-quitanieves", VGU_RIGID),
    ("fi-vayla-automovil", STANDARD),
    ("fi-vayla-camion", STANDARD),
    ("fi-vayla-bus", STANDARD),
    ("fi-vayla-tren-modular", STANDARD),
    ("fi-vayla-camion-remolque", STANDARD),
    ("fi-vayla-semirremolque-remolque", STANDARD),
    ("pl-wrd31-automovil", STANDARD),
    ("pl-wrd31-camion-municipal", STANDARD),
    ("pl-wrd31-semirremolque", STANDARD),
    ("pl-wrd31-camion", STANDARD),
    ("pl-wrd31-camion-remolque", STANDARD),
    ("pl-wrd31-tractor-agricola", STANDARD),
    ("pl-wrd31-bus-2-ejes", STANDARD),
    ("pl-wrd31-bus-3-ejes", STANDARD),
    ("pl-wrd31-bus-articulado", STANDARD),
    ("no-n100-automovil", STANDARD),
    ("no-n100-camion-pequeno", STANDARD),
    ("no-n100-camion", STANDARD),
    ("no-n100-bus-3-ejes", STANDARD),
    ("no-n100-camion-remolque", STANDARD),
    ("no-n100-tren-modular", STANDARD),
    ("tw-motc-automovil", STANDARD),
    ("tw-motc-camion", STANDARD),
    ("tw-motc-bus", STANDARD),
    ("tw-motc-semirremolque-wb12", STANDARD),
    ("tw-motc-semirremolque-wb15", STANDARD),
    ("tw-motc-doble-semirremolque-wb18", STANDARD),
    ("dk-vr-tractor-barredor", VEJREGLER),
    ("dk-vr-automovil", VEJREGLER),
    ("dk-vr-bus-12", VEJREGLER),
    ("dk-vr-bus-13", VEJREGLER),
    ("dk-vr-bus-15", VEJREGLER),
    ("dk-vr-bus-biarticulado", VEJREGLER),
    ("dk-vr-casa-rodante", VEJREGLER),
    ("dk-vr-camion-recolector", VEJREGLER),
    ("dk-vr-camion", VEJREGLER),
    ("dk-vr-camion-remolque", VEJREGLER),
    ("dk-vr-semirremolque", VEJREGLER),
    ("dk-vr-tren-modular", VEJREGLER),
    ("dk-vr-transporte-especial", VEJREGLER),
    ("ca-bc-semirremolque-wb15", STANDARD),
    ("ca-bc-semirremolque-wb24", STANDARD),
    ("ca-bc-doble-rmd31", STANDARD),
    ("ca-bc-doble-rmd32", STANDARD),
    ("ca-bc-doble-tpd41", STANDARD),
    ("ca-bc-camion-maderero", STANDARD),
    ("ca-bc-tracto-maderero", STANDARD),
    ("hk-tpdm-automovil", STANDARD),
    ("hk-tpdm-automovil-grande", STANDARD),
    ("hk-tpdm-bus-ligero", STANDARD),
    ("hk-tpdm-bus-turismo-bedford", STANDARD),
    ("hk-tpdm-bus-turismo-austin", STANDARD),
    ("hk-tpdm-bus-fleetline", STANDARD),
    ("hk-tpdm-bus-metro", STANDARD),
    ("hk-tpdm-bus-12", STANDARD),
    ("hk-tpdm-camion-reparto", STANDARD),
    ("hk-tpdm-bomberos", STANDARD),
    ("hk-tpdm-contenedor", STANDARD),
    ("ke-rdm-utilitario", STANDARD),
    ("ke-rdm-bus", STANDARD),
    ("ke-rdm-bus-articulado", STANDARD),
    ("ke-rdm-camion", STANDARD),
    ("ke-rdm-semirremolque-15", STANDARD),
    ("ke-rdm-semirremolque-18", STANDARD),
    ("ke-rdm-camion-remolque", STANDARD),
    ("ke-rdm-interlink", STANDARD),
    ("ke-rdm-semirremolque-22", STANDARD),
    ("nl-crow-scooter-movilidad", STANDARD),
    ("nl-crow-automovil", STANDARD),
    ("nl-crow-ambulancia", STANDARD),
    ("nl-crow-casa-rodante", STANDARD),
    ("nl-crow-camion", STANDARD),
    ("nl-crow-cosechadora", STANDARD),
    ("nl-crow-camion-rescate", STANDARD),
    ("nl-crow-bomberos", STANDARD),
    ("nl-crow-bus-2-ejes", STANDARD),
    ("nl-crow-bus-3-ejes", STANDARD),
    ("nl-crow-automovil-caballos", STANDARD),
    ("nl-crow-automovil-remolque", STANDARD),
    ("nl-crow-automovil-bote", STANDARD),
    ("nl-crow-semirremolque", STANDARD),
    ("nl-crow-tractor-agricola", STANDARD),
    ("nl-crow-bus-articulado", STANDARD),
    ("nl-crow-camion-remolque", STANDARD),
    ("id-pdgj-automovil", STANDARD),
    ("id-pdgj-minibus-5", STANDARD),
    ("id-pdgj-minibus-6", STANDARD),
    ("id-pdgj-bomberos-2-ejes", STANDARD),
    ("id-pdgj-bus-urbano-7", STANDARD),
    ("id-pdgj-bus-7", STANDARD),
    ("id-pdgj-bus-8", STANDARD),
    ("id-pdgj-camion-9", STANDARD),
    ("id-pdgj-camion-8", STANDARD),
    ("id-pdgj-bomberos-3-ejes", STANDARD),
    ("id-pdgj-bus-urbano-12", STANDARD),
    ("id-pdgj-camion-3-ejes", STANDARD),
    ("id-pdgj-camion-12", STANDARD),
    ("id-pdgj-bus-12", STANDARD),
    ("id-pdgj-semirremolque-4-ejes", STANDARD),
    ("id-pdgj-semirremolque-6-ejes", STANDARD),
    ("ie-dngeo-automovil", DN_GEO_CAR_AND_BUS),
    ("ie-dngeo-bus", DN_GEO_CAR_AND_BUS),
    ("ie-dngeo-bus-articulado", DN_GEO_TRUCK_AND_ARTICULATED_BUS),
    ("ie-dngeo-camion", DN_GEO_TRUCK_AND_ARTICULATED_BUS),
    ("ie-dngeo-semirremolque", DN_GEO_COMBINATIONS),
    ("ie-dngeo-camion-remolque", DN_GEO_COMBINATIONS),
    ("lv-lvc-automovil", STANDARD),
    ("lv-lvc-furgon", STANDARD),
    ("lv-lvc-camion-2-ejes", STANDARD),
    ("lv-lvc-camion-3-ejes", STANDARD),
    ("lv-lvc-camion-recolector", STANDARD),
    ("lv-lvc-bus-12", STANDARD),
    ("lv-lvc-bus-13", STANDARD),
    ("lv-lvc-bus-15", STANDARD),
    ("lv-lvc-bus-articulado", STANDARD),
    ("lv-lvc-semirremolque", STANDARD),
    ("lv-lvc-camion-remolque", STANDARD),
    ("il-hanchayot-automovil", STANDARD),
    ("il-hanchayot-vehiculo-servicio", STANDARD),
    ("il-hanchayot-camion", STANDARD),
    ("il-hanchayot-bus", STANDARD),
    ("il-hanchayot-bus-articulado", STANDARD),
    ("il-hanchayot-bus-articulado-largo", STANDARD),
    ("il-hanchayot-semirremolque-wb12", STANDARD),
    ("il-hanchayot-semirremolque-wb15", STANDARD),
    ("il-hanchayot-camion-remolque", STANDARD),
    ("za-redbook-automovil", STANDARD),
    ("za-redbook-camion", STANDARD),
    ("za-redbook-bus", STANDARD),
    ("za-redbook-camion-remolque", STANDARD),
    ("za-redbook-semirremolque", STANDARD),
    ("cz-metodika-automovil", STANDARD),
    ("cz-metodika-camion", STANDARD),
    ("cz-metodika-semirremolque", STANDARD),
    ("cz-metodika-bus-3-ejes", STANDARD),
    ("sk-ssc-automovil", STANDARD),
    ("sk-ssc-furgon", STANDARD),
    ("sk-ssc-camion-2-ejes", STANDARD),
    ("sk-ssc-camion-3-ejes", STANDARD),
    ("sk-ssc-bus", STANDARD),
    ("sk-ssc-bus-articulado", STANDARD),
    ("sk-ssc-camion-remolque", STANDARD),
    ("sk-ssc-semirremolque", STANDARD),
    ("is-vhr-automovil", VEGAGERDIN),
    ("is-vhr-camion-pequeno", VEGAGERDIN),
    ("is-vhr-camion", VEGAGERDIN),
    ("is-vhr-bus-3-ejes", VEGAGERDIN),
    ("is-vhr-bus-articulado", VEGAGERDIN),
    ("is-vhr-semirremolque-16", VEGAGERDIN),
    ("is-vhr-semirremolque-18", VEGAGERDIN),
    ("is-vhr-camion-remolque-22", VEGAGERDIN),
    ("is-vhr-camion-remolque-25", VEGAGERDIN),
    ("gh-rdg-automovil", STANDARD),
    ("gh-rdg-furgon", STANDARD),
    ("gh-rdg-camion-9", STANDARD),
    ("gh-rdg-camion-12", STANDARD),
    ("gh-rdg-bus-12", STANDARD),
    ("gh-rdg-semirremolque-17", STANDARD),
    ("gh-rdg-semirremolque-21", STANDARD),
    ("hn-soptravi-automovil", STANDARD),
    ("hn-soptravi-bus", STANDARD),
    ("hn-soptravi-semirremolque-t2-s2", STANDARD),
    ("hn-soptravi-semirremolque-t3-s2", STANDARD),
    ("hr-hc-semirremolque", STANDARD),
    ("hr-hc-camion-remolque-ejes-centrales", STANDARD),
    ("hr-hc-camion-remolque", STANDARD),
    ("am-hhshn-automovil", STANDARD),
    ("am-hhshn-bus", STANDARD),
    ("am-hhshn-camion", STANDARD),
    ("am-hhshn-semirremolque", STANDARD),
    ("am-hhshn-camion-remolque", STANDARD),
    ("mz-ane-utilitario", STANDARD),
    ("mz-ane-camion", STANDARD),
    ("mz-ane-bus", STANDARD),
    ("mz-ane-semirremolque", STANDARD),
    ("ua-hbn-automovil", STANDARD),
    ("ua-hbn-camion", STANDARD),
    ("ua-hbn-bus-2-ejes", STANDARD),
    ("ua-hbn-bus-3-ejes", STANDARD),
    ("ua-hbn-camion-remolque-22", STANDARD),
    ("ua-hbn-camion-remolque-25", STANDARD),
    ("us-ca-hdm-semirremolque-staa", CALTRANS),
    ("us-ca-hdm-semirremolque-legal", CALTRANS),
    ("us-ca-hdm-bus-12", CALTRANS),
    ("us-ca-hdm-bus-14", CALTRANS),
    ("us-ca-hdm-bus-articulado", CALTRANS),
    ("ca-ab-hgdg-automovil", STANDARD),
    ("ca-ab-hgdg-automovil-casa-rodante", STANDARD),
    ("ca-ab-hgdg-camion", STANDARD),
    ("ca-ab-hgdg-bus-urbano", STANDARD),
    ("ca-ab-hgdg-bus-articulado", STANDARD),
    ("ca-ab-hgdg-bus-interurbano", STANDARD),
    ("ca-ab-hgdg-semirremolque-wb12", STANDARD),
    ("ca-ab-hgdg-semirremolque-wb15", STANDARD),
    ("ca-ab-hgdg-semirremolque-wb17", STANDARD),
    ("ca-ab-hgdg-semirremolque-wb21", STANDARD),
    ("ca-ab-hgdg-bitren-wb23", STANDARD),
    ("ca-ab-hgdg-doble-wb28", STANDARD),
    ("ca-ab-hgdg-triple-wb33", STANDARD),
    ("ca-ab-hgdg-doble-wb36", STANDARD),
    ("ca-ab-hgdg-tracto-maderero", STANDARD),
    ("ca-on-mto-bus", STANDARD),
    ("ca-on-mto-semirremolque-wb15", STANDARD),
    ("ca-on-mto-semirremolque-wb175", STANDARD),
    ("ca-on-mto-semirremolque-wb205", STANDARD),
    ("ca-on-mto-doble-lcv", MTO_LCV),
    ("tz-rgdm-automovil", STANDARD),
    ("tz-rgdm-camion", STANDARD),
    ("tz-rgdm-bus", STANDARD),
    ("tz-rgdm-camion-remolque", STANDARD),
    ("tz-rgdm-semirremolque", STANDARD),
    ("zm-rda-automovil", STANDARD),
    ("zm-rda-utilitario", STANDARD),
    ("zm-rda-camion-11", STANDARD),
    ("zm-rda-camion-9", STANDARD),
    ("zm-rda-bus", STANDARD),
    ("ng-fmw-automovil", STANDARD),
    ("ng-fmw-camion", STANDARD),
    ("ng-fmw-bus", STANDARD),
    ("ng-fmw-semirremolque", STANDARD),
    ("mw-lvrm-automovil", STANDARD),
    ("mw-lvrm-camion", STANDARD),
    ("mw-lvrm-bus", STANDARD),
    ("la-rdm-camion", STANDARD),
    ("la-rdm-bus-3-ejes", STANDARD),
    ("la-rdm-semirremolque-wb12", STANDARD),
    ("la-rdm-semirremolque-wb15", STANDARD),
    ("lt-r3601-automovil", STANDARD),
    ("lt-r3601-furgon", STANDARD),
    ("lt-r3601-camion-3-ejes", STANDARD),
    ("lt-r3601-recolector-2-ejes", STANDARD),
    ("lt-r3601-recolector-3-ejes", STANDARD),
    ("lt-r3601-camion-remolque", STANDARD),
    ("lt-r3601-semirremolque", STANDARD),
    ("lt-r3601-bus-turismo", STANDARD),
    ("lt-r3601-bus-2-pisos", STANDARD),
    ("lt-r3601-bus-urbano", STANDARD),
    ("lt-r3601-bus-articulado", STANDARD),
    ("et-era-utilitario", STANDARD),
    ("et-era-camion", STANDARD),
    ("et-era-bus", STANDARD),
    ("et-era-semirremolque", STANDARD),
    ("ug-urdm-utilitario", STANDARD),
    ("ug-urdm-camion", STANDARD),
    ("ug-urdm-bus", STANDARD),
    ("ug-urdm-semirremolque-17", STANDARD),
    ("ug-urdm-semirremolque-21", STANDARD),
    ("ug-urdm-automovil", STANDARD),
    ("sl-slra-bus", STANDARD),
    ("sl-slra-camion", STANDARD),
    ("sl-slra-semirremolque", STANDARD),
    ("lr-mpw-bus", STANDARD),
    ("lr-mpw-camion", STANDARD),
    ("ss-mrb-utilitario", STANDARD),
    ("ss-mrb-camion", STANDARD),
    ("ss-mrb-bus", STANDARD),
    ("ss-mrb-semirremolque", STANDARD),
];

/// Un tipo de vehículo de las láminas de Auckland Transport: las clases de
/// los archivos de la biblioteca que son de ese tipo (sin distinguir
/// mayúsculas), si va con remolques y el largo total que cubren sus propias
/// láminas, en metros.
struct Sheets {
    classes: &'static [&'static str],
    towing: bool,
    shortest: f64,
    longest: f64,
    time: LockToLock,
}

const CARS: &[&str] = &["Automóvil", "Sedán", "SUV", "Pickup"];
const VANS: &[&str] = &["Furgón", "Ambulancia"];
const TRUCKS: &[&str] = &["Camión", "camión de 2 ejes", "camión de 3 ejes"];
/// Tractos con un semirremolque: el doble semirremolque es otro tipo.
const TRACTORS: &[&str] = &[
    "Tractocamión",
    "Tracto con cama baja",
    "semirremolque",
    "T2S1",
    "T3S3",
];
/// El doble semirremolque, la clase del WB-20D de AASHTO: un tracto con un
/// semirremolque, un antetren y un segundo semirremolque, como su lámina.
const DOUBLES: &[&str] = &["doble semirremolque"];
const BUSES: &[&str] = &[
    "Bus",
    "Bus articulado",
    "bus interurbano",
    "A",
    "A1",
    "B",
    "B1",
    "B2",
    "B3-1",
    "C",
];
const FIRE_TRUCKS: &[&str] = &["Carro escala telescópica", "Carro bomba forestal"];

/// Los tipos con un valor publicado, solos o con remolques como sus
/// láminas, cada uno con los largos de sus propias láminas: ninguno toma los
/// de otro. Un auto, hasta el del percentil 95 (las láminas son los
/// percentiles 50, 85 y 95 de los autos). Un tipo de una sola lámina, el
/// furgón de reparto, el doble semirremolque o el bus articulado, hasta el
/// largo de esa lámina. Los demás, de su lámina más corta a la más larga.
/// Las láminas no traen un tracto solo.
const TYPES: [Sheets; 9] = [
    Sheets {
        classes: CARS,
        towing: false,
        shortest: 0.0,
        longest: 5.060,
        time: CAR,
    },
    Sheets {
        classes: VANS,
        towing: false,
        shortest: 0.0,
        longest: 6.363,
        time: VAN,
    },
    Sheets {
        classes: TRUCKS,
        towing: false,
        shortest: 8.300,
        longest: 12.600,
        time: TRUCK,
    },
    Sheets {
        classes: TRUCKS,
        towing: true,
        shortest: 22.236,
        longest: 23.150,
        time: TRUCK_AND_TRAILER,
    },
    Sheets {
        classes: TRACTORS,
        towing: true,
        shortest: 17.900,
        longest: 19.380,
        time: SEMI_TRAILER,
    },
    Sheets {
        classes: DOUBLES,
        towing: true,
        shortest: 0.0,
        longest: 22.350,
        time: DOUBLE_SEMI_TRAILER,
    },
    Sheets {
        classes: BUSES,
        towing: false,
        shortest: 11.300,
        longest: 14.500,
        time: BUS,
    },
    Sheets {
        classes: BUSES,
        towing: true,
        shortest: 0.0,
        longest: 19.000,
        time: ARTICULATED_BUS,
    },
    Sheets {
        classes: FIRE_TRUCKS,
        towing: false,
        shortest: 9.050,
        longest: 10.700,
        time: FIRE,
    },
];

/// Medio milímetro: las láminas dan los largos al milímetro.
const HALF_A_MILLIMETRE: f64 = 0.0005;

/// El tiempo de tope a tope de `vehicle` y su fuente: el del vehículo de la
/// biblioteca del que sale (el del fabricante o, en uno de diseño, el de su
/// norma si lo da y si no el de la norma), aunque sea copia de una copia, o
/// el de su clase si cabe en ella por su propio tipo y largo. `None` si no
/// tiene un valor publicado.
pub fn for_vehicle(vehicle: &Vehicle) -> Option<LockToLock> {
    library::origin(vehicle)
        .and_then(by_id)
        .map(|time| {
            // Sin sus remolques, un articulado de la VGU es un camión rígido.
            if time == VGU_ARTICULATED && vehicle.units.len() == 1 {
                VGU_RIGID
            } else {
                time
            }
        })
        .or_else(|| by_class(vehicle))
}

fn by_id(id: &str) -> Option<LockToLock> {
    BY_ID.iter().find(|(key, _)| *key == id).map(|&(_, t)| t)
}

/// El valor de la clase de `vehicle`, si cabe en el tipo de sus láminas:
/// el de su clase, solo o con remolques como él, y con su largo total entre
/// la más corta y la más larga de ese tipo.
fn by_class(vehicle: &Vehicle) -> Option<LockToLock> {
    let class = vehicle.class.trim().to_lowercase();
    let towing = vehicle.units.len() > 1;
    let sheets = TYPES
        .iter()
        .find(|t| t.towing == towing && t.classes.iter().any(|c| c.to_lowercase() == class))?;
    let length = straight_length(vehicle);
    let fits = sheets.shortest - HALF_A_MILLIMETRE <= length
        && length <= sheets.longest + HALF_A_MILLIMETRE;
    fits.then_some(sheets.time)
}
