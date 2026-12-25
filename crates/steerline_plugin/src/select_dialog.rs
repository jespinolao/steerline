//! Biblioteca de vehículos: selección, vistas y ficha de consulta.

use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogRow,
    DialogValue, HorizontalAlign, TextStyle, VerticalAlign,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::{side_view::straight_length, Variant, Vehicle};

use crate::{units::decimal, vehicle_preview};

/// Las categorías de la lista de la biblioteca, en su orden; `All` muestra
/// todos los vehículos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    All,
    Redevu,
    RedUrban,
    Aashto,
    Dg2018,
    Es31ic,
    JpKozorei,
    KrGujo,
    CnJtgD20,
    MxSct,
    BrDnit,
    AuAustroads,
    NzRts18,
    SeVgu,
    FiVayla,
    PlWrd31,
    NoN100,
    TwMotc,
    DkVejregler,
    CaBcMoti,
    HkTpdm,
    KeRdm,
    NlCrow,
    Indonesia,
    Ireland,
    Latvia,
    Israel,
    SouthAfrica,
    Czechia,
    Slovakia,
    Iceland,
    Ghana,
    Honduras,
    Croatia,
    Armenia,
    Mozambique,
    Ukraine,
    California,
    CaAbHgdg,
    Ontario,
    Tanzania,
    Zambia,
    Nigeria,
    Malawi,
    Laos,
    Lithuania,
    Ethiopia,
    Uganda,
    SierraLeone,
    Liberia,
    SouthSudan,
    Car,
    Suv,
    Pickup,
    Van,
    Truck,
    Tractor,
    Bus,
    Motorcycle,
    Cycles,
    Commercial,
    Emergency,
    Fire,
    Port,
    HeavyHaulage,
    Mining,
    MobileCrane,
    Construction,
    Custom,
}

const CATEGORIES: [Category; 69] = [
    Category::All,
    Category::Redevu,
    Category::RedUrban,
    Category::Aashto,
    Category::Dg2018,
    Category::Es31ic,
    Category::JpKozorei,
    Category::KrGujo,
    Category::CnJtgD20,
    Category::MxSct,
    Category::BrDnit,
    Category::AuAustroads,
    Category::NzRts18,
    Category::SeVgu,
    Category::FiVayla,
    Category::PlWrd31,
    Category::NoN100,
    Category::TwMotc,
    Category::DkVejregler,
    Category::CaBcMoti,
    Category::HkTpdm,
    Category::KeRdm,
    Category::NlCrow,
    Category::Indonesia,
    Category::Ireland,
    Category::Latvia,
    Category::Israel,
    Category::SouthAfrica,
    Category::Czechia,
    Category::Slovakia,
    Category::Iceland,
    Category::Ghana,
    Category::Honduras,
    Category::Croatia,
    Category::Armenia,
    Category::Mozambique,
    Category::Ukraine,
    Category::California,
    Category::CaAbHgdg,
    Category::Ontario,
    Category::Tanzania,
    Category::Zambia,
    Category::Nigeria,
    Category::Malawi,
    Category::Laos,
    Category::Lithuania,
    Category::Ethiopia,
    Category::Uganda,
    Category::SierraLeone,
    Category::Liberia,
    Category::SouthSudan,
    Category::Car,
    Category::Suv,
    Category::Pickup,
    Category::Van,
    Category::Truck,
    Category::Tractor,
    Category::Bus,
    Category::Motorcycle,
    Category::Cycles,
    Category::Commercial,
    Category::Emergency,
    Category::Fire,
    Category::Port,
    Category::HeavyHaulage,
    Category::Mining,
    Category::MobileCrane,
    Category::Construction,
    Category::Custom,
];

impl Category {
    /// Cómo se rotula en la lista, en el idioma de Steerline.
    pub fn label(self) -> String {
        match self {
            Category::All => tr!("category", "all"),
            Category::Redevu => tr!("category", "redevu"),
            Category::RedUrban => tr!("category", "red-urban"),
            Category::Aashto => tr!("category", "aashto"),
            Category::Dg2018 => tr!("category", "dg2018"),
            Category::Es31ic => tr!("category", "es-3-1-ic"),
            Category::JpKozorei => tr!("category", "jp-kozorei"),
            Category::KrGujo => tr!("category", "kr-gujo"),
            Category::CnJtgD20 => tr!("category", "cn-jtg-d20"),
            Category::MxSct => tr!("category", "mx-sct"),
            Category::BrDnit => tr!("category", "br-dnit"),
            Category::AuAustroads => tr!("category", "au-austroads"),
            Category::NzRts18 => tr!("category", "nz-rts18"),
            Category::SeVgu => tr!("category", "se-vgu"),
            Category::FiVayla => tr!("category", "fi-vayla"),
            Category::PlWrd31 => tr!("category", "pl-wrd31"),
            Category::NoN100 => tr!("category", "no-n100"),
            Category::TwMotc => tr!("category", "tw-motc"),
            Category::DkVejregler => tr!("category", "dk-vejregler"),
            Category::CaBcMoti => tr!("category", "ca-bc-moti"),
            Category::HkTpdm => tr!("category", "hk-tpdm"),
            Category::KeRdm => tr!("category", "ke-rdm"),
            Category::NlCrow => tr!("category", "nl-crow"),
            Category::Indonesia => tr!("category", "id-pdgj"),
            Category::Ireland => tr!("category", "ie-dngeo"),
            Category::Latvia => tr!("category", "lv-lvc"),
            Category::Israel => tr!("category", "il-hanchayot"),
            Category::SouthAfrica => tr!("category", "za-redbook"),
            Category::Czechia => tr!("category", "cz-metodika"),
            Category::Slovakia => tr!("category", "sk-ssc"),
            Category::Iceland => tr!("category", "is-vhr"),
            Category::Ghana => tr!("category", "gh-rdg"),
            Category::Honduras => tr!("category", "hn-soptravi"),
            Category::Croatia => tr!("category", "hr-hc"),
            Category::Armenia => tr!("category", "am-hhshn"),
            Category::Mozambique => tr!("category", "mz-ane"),
            Category::Ukraine => tr!("category", "ua-hbn"),
            Category::California => tr!("category", "us-ca-hdm"),
            Category::CaAbHgdg => tr!("category", "ca-ab-hgdg"),
            Category::Ontario => tr!("category", "ca-on-mto"),
            Category::Tanzania => tr!("category", "tz-rgdm"),
            Category::Zambia => tr!("category", "zm-rda"),
            Category::Nigeria => tr!("category", "ng-fmw"),
            Category::Malawi => tr!("category", "mw-lvrm"),
            Category::Laos => tr!("category", "la-rdm"),
            Category::Lithuania => tr!("category", "lt-r3601"),
            Category::Ethiopia => tr!("category", "et-era"),
            Category::Uganda => tr!("category", "ug-urdm"),
            Category::SierraLeone => tr!("category", "sl-slra"),
            Category::Liberia => tr!("category", "lr-mpw"),
            Category::SouthSudan => tr!("category", "ss-mrb"),
            Category::Car => tr!("category", "car"),
            Category::Suv => tr!("category", "suv"),
            Category::Pickup => tr!("category", "pickup"),
            Category::Van => tr!("category", "van"),
            Category::Truck => tr!("category", "truck"),
            Category::Tractor => tr!("category", "tractor"),
            Category::Bus => tr!("category", "bus"),
            Category::Motorcycle => tr!("category", "motorcycle"),
            Category::Cycles => tr!("category", "cycles"),
            Category::Commercial => tr!("category", "commercial"),
            Category::Emergency => tr!("category", "emergency"),
            Category::Fire => tr!("category", "fire"),
            Category::Port => tr!("category", "port"),
            Category::HeavyHaulage => tr!("category", "heavy-haulage"),
            Category::Mining => tr!("category", "mining"),
            Category::MobileCrane => tr!("category", "mobile-crane"),
            Category::Construction => tr!("category", "construction"),
            Category::Custom => tr!("category", "custom"),
        }
    }
}

/// Si `id` es el de un vehículo incluido en el complemento.
fn is_included(id: &str) -> bool {
    static IDS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        steerline_engine::library::builtin()
            .into_iter()
            .map(|v| v.id.to_lowercase())
            .collect()
    })
    .contains(&id.to_lowercase())
}

/// Categoría a la que pertenece un vehículo según su id o prefijo. Solo los
/// vehículos incluidos van bajo una norma o una marca: uno del usuario va
/// siempre en `Custom`, aunque su id empiece como el de una norma.
pub fn vehicle_category(v: &Vehicle) -> Category {
    if !is_included(&v.id) {
        Category::Custom
    } else if v.id.starts_with("redevu-") {
        Category::Redevu
    } else if v.id.starts_with("yutong-") || v.id.starts_with("mercedes-") {
        Category::RedUrban
    } else if v.id.starts_with("aashto-") {
        Category::Aashto
    } else if v.id.starts_with("dg2018-") {
        Category::Dg2018
    } else if v.id.starts_with("es31ic-") {
        Category::Es31ic
    } else if v.id.starts_with("jp-kozorei-") {
        Category::JpKozorei
    } else if v.id.starts_with("kr-gujo-") {
        Category::KrGujo
    } else if v.id.starts_with("cn-jtg-d20-") {
        Category::CnJtgD20
    } else if v.id.starts_with("mx-sct-") {
        Category::MxSct
    } else if v.id.starts_with("br-dnit-") {
        Category::BrDnit
    } else if v.id.starts_with("au-austroads-") {
        Category::AuAustroads
    } else if v.id.starts_with("nz-rts18-") {
        Category::NzRts18
    } else if v.id.starts_with("se-vgu-") {
        Category::SeVgu
    } else if v.id.starts_with("fi-vayla-") {
        Category::FiVayla
    } else if v.id.starts_with("pl-wrd31-") {
        Category::PlWrd31
    } else if v.id.starts_with("no-n100-") {
        Category::NoN100
    } else if v.id.starts_with("tw-motc-") {
        Category::TwMotc
    } else if v.id.starts_with("dk-vr-") {
        Category::DkVejregler
    } else if v.id.starts_with("ca-bc-") {
        Category::CaBcMoti
    } else if v.id.starts_with("hk-tpdm-") {
        Category::HkTpdm
    } else if v.id.starts_with("ke-rdm-") {
        Category::KeRdm
    } else if v.id.starts_with("nl-crow-") {
        Category::NlCrow
    } else if v.id.starts_with("ficha-automovil") || v.id.starts_with("ficha-sedan") {
        Category::Car
    } else if v.id.starts_with("ficha-suv") {
        Category::Suv
    } else if v.id.starts_with("ficha-pickup") {
        Category::Pickup
    } else if v.id.starts_with("ficha-furgon") {
        Category::Van
    } else if v.id.starts_with("ficha-camion") {
        Category::Truck
    } else if v.id.starts_with("ficha-tracto") {
        Category::Tractor
    } else if v.id.starts_with("ficha-bus") {
        Category::Bus
    } else if v.id.starts_with("ficha-moto-") || v.id.starts_with("ficha-triciclo-") {
        Category::Motorcycle
    } else if v.id.starts_with("ficha-bicicleta") {
        Category::Cycles
    } else if v.id.starts_with("ficha-ambulancia-") {
        Category::Emergency
    } else if v.id.starts_with("ficha-portuario-") {
        Category::Port
    } else if v.id.starts_with("ficha-camabaja-") {
        Category::HeavyHaulage
    } else if v.id.starts_with("ficha-minero-") {
        Category::Mining
    } else if v.id.starts_with("ficha-grua-") {
        Category::MobileCrane
    } else if v.id.starts_with("ficha-bomberos-") {
        Category::Fire
    } else if v.id.starts_with("ficha-retroexcavadora-")
        || v.id.starts_with("ficha-manipulador-")
        || v.id.starts_with("ficha-barredora-")
        || v.id.starts_with("ficha-horquilla-")
        || v.id.starts_with("ficha-minicargador-")
        || v.id.starts_with("ficha-rodillo-")
        || v.id.starts_with("ficha-cargador-")
        || v.id.starts_with("ficha-dumper-")
        || v.id.starts_with("ficha-motoniveladora-")
        || v.id.starts_with("ficha-excavadora-")
    {
        Category::Construction
    } else if v.id.starts_with("ficha-") {
        Category::Commercial
    } else if v.id.starts_with("id-pdgj-") {
        Category::Indonesia
    } else if v.id.starts_with("ie-dngeo-") {
        Category::Ireland
    } else if v.id.starts_with("lv-lvc-") {
        Category::Latvia
    } else if v.id.starts_with("il-hanchayot-") {
        Category::Israel
    } else if v.id.starts_with("za-redbook-") {
        Category::SouthAfrica
    } else if v.id.starts_with("cz-metodika-") {
        Category::Czechia
    } else if v.id.starts_with("sk-ssc-") {
        Category::Slovakia
    } else if v.id.starts_with("is-vhr-") {
        Category::Iceland
    } else if v.id.starts_with("gh-rdg-") {
        Category::Ghana
    } else if v.id.starts_with("hn-soptravi-") {
        Category::Honduras
    } else if v.id.starts_with("hr-hc-") {
        Category::Croatia
    } else if v.id.starts_with("am-hhshn-") {
        Category::Armenia
    } else if v.id.starts_with("mz-ane-") {
        Category::Mozambique
    } else if v.id.starts_with("ua-hbn-") {
        Category::Ukraine
    } else if v.id.starts_with("us-ca-hdm-") {
        Category::California
    } else if v.id.starts_with("ca-ab-hgdg-") {
        Category::CaAbHgdg
    } else if v.id.starts_with("ca-on-mto-") {
        Category::Ontario
    } else if v.id.starts_with("tz-rgdm-") {
        Category::Tanzania
    } else if v.id.starts_with("zm-rda-") {
        Category::Zambia
    } else if v.id.starts_with("ng-fmw-") {
        Category::Nigeria
    } else if v.id.starts_with("mw-lvrm-") {
        Category::Malawi
    } else if v.id.starts_with("la-rdm-") {
        Category::Laos
    } else if v.id.starts_with("lt-r3601-") {
        Category::Lithuania
    } else if v.id.starts_with("et-era-") {
        Category::Ethiopia
    } else if v.id.starts_with("ug-urdm-") {
        Category::Uganda
    } else if v.id.starts_with("sl-slra-") {
        Category::SierraLeone
    } else if v.id.starts_with("lr-mpw-") {
        Category::Liberia
    } else if v.id.starts_with("ss-mrb-") {
        Category::SouthSudan
    } else {
        Category::Custom
    }
}

/// El mercado de una ficha de la biblioteca, en el idioma de Steerline.
fn commercial_market(vehicle: &Vehicle) -> Option<String> {
    if !vehicle.id.starts_with("ficha-") {
        return None;
    }
    vehicle
        .sources
        .iter()
        .find_map(|source| match &source.variant {
            Variant::Chile => Some(crate::names::market("Chile")),
            Variant::OtherMarket(name) => Some(crate::names::market(name)),
            Variant::Standard => None,
        })
}

/// Nombre y detalle de las fichas de la biblioteca (el nombre ya en el idioma
/// de Steerline, con el mercado al final). Los nombres que escribe el usuario
/// se conservan tal cual.
fn commercial_name(vehicle: &Vehicle) -> (&str, Option<&str>) {
    let original = vehicle.name.as_str();
    if !vehicle.id.starts_with("ficha-") {
        return (original, None);
    }
    let name = commercial_market(vehicle)
        .and_then(|country| {
            original
                .strip_suffix(')')?
                .strip_suffix(country.as_str())?
                .strip_suffix(" (")
        })
        .unwrap_or(original);
    match name.split_once(" · ") {
        Some((model, detail)) => (model, Some(detail)),
        None => (name, None),
    }
}

fn base_name(vehicle: &Vehicle) -> &str {
    let (name, _) = commercial_name(vehicle);
    let suffix = match vehicle_category(vehicle) {
        Category::Redevu => " (REDEVU)",
        Category::Aashto => " (AASHTO)",
        Category::Dg2018 => " (DG-2018)",
        Category::Es31ic => " (3.1-IC)",
        Category::JpKozorei => " (Kozorei)",
        Category::KrGujo => " (Gujo Gyuchik)",
        Category::CnJtgD20 => " (JTG D20)",
        Category::MxSct => " (SCT)",
        Category::BrDnit => " (DNIT)",
        Category::AuAustroads => " (Austroads)",
        Category::NzRts18 => " (RTS 18)",
        Category::SeVgu => " (VGU)",
        Category::FiVayla => " (Väylävirasto)",
        Category::PlWrd31 => " (WR-D-31-1)",
        Category::NoN100 => " (N100)",
        Category::TwMotc => " (MOTC)",
        Category::DkVejregler => " (Vejregler)",
        Category::CaBcMoti => " (BC MoTI)",
        Category::HkTpdm => " (TPDM)",
        Category::KeRdm => " (RDM 1.3)",
        Category::NlCrow => " (CROW)",
        Category::Indonesia => " (PDGJ)",
        Category::Ireland => " (DN-GEO-03060)",
        Category::Latvia => " (LVC)",
        Category::Israel => " (Hanchayot)",
        Category::SouthAfrica => " (Red Book 2000)",
        Category::Czechia => " (Metodika 2015)",
        Category::Slovakia => " (SSC)",
        Category::Iceland => " (Veghönnunarreglur)",
        Category::Ghana => " (RDG)",
        Category::Honduras => " (SOPTRAVI)",
        Category::Croatia => " (HC)",
        Category::Armenia => " (HHShN 32-01)",
        Category::Mozambique => " (ANE)",
        Category::Ukraine => " (HBN V.2.3-555)",
        Category::California => " (HDM)",
        Category::CaAbHgdg => " (HGDG)",
        Category::Ontario => " (MTO)",
        Category::Tanzania => " (RGDM)",
        Category::Zambia => " (RDA)",
        Category::Nigeria => " (FMW)",
        Category::Malawi => " (LVRM)",
        Category::Laos => " (RDM Laos)",
        Category::Lithuania => " (R 36-01)",
        Category::Ethiopia => " (ERA)",
        Category::Uganda => " (URDM)",
        Category::SierraLeone => " (SLRA)",
        Category::Liberia => " (MPW)",
        Category::SouthSudan => " (MRB)",
        _ => return name,
    };
    name.strip_suffix(suffix).unwrap_or(name)
}

fn vehicle_option_label(vehicle: &Vehicle, vehicles: &[Vehicle]) -> String {
    let name = base_name(vehicle);
    let same_model = |v: &Vehicle| !v.id.eq_ignore_ascii_case(&vehicle.id) && base_name(v) == name;
    if !vehicles.iter().any(same_model) {
        return name.into();
    }
    if let (_, Some(detail)) = commercial_name(vehicle) {
        if !vehicles
            .iter()
            .any(|v| same_model(v) && commercial_name(v).1 == Some(detail))
        {
            return format!("{name} · {detail}");
        }
    }
    // Dos vehículos de diseño del mismo nombre en normas distintas, como los
    // turismos de Japón y de Corea: los distingue su norma, al final de su
    // nombre entero.
    if name != commercial_name(vehicle).0
        && !vehicles
            .iter()
            .any(|v| same_model(v) && v.name == vehicle.name)
    {
        return vehicle.name.clone();
    }
    format!("{name} ({})", vehicle.id)
}

fn styled(text: impl Into<String>, style: TextStyle, align_h: HorizontalAlign) -> DialogControl {
    DialogControl::StyledText {
        text: text.into(),
        style,
        align_h: Some(align_h),
    }
}

fn metric(label: &str, value: String) -> DialogControl {
    DialogControl::row(vec![
        styled(label, TextStyle::Muted, HorizontalAlign::Left),
        styled(value, TextStyle::Strong, HorizontalAlign::Right),
    ])
}

fn card(id: &str, title: &str, controls: Vec<DialogControl>) -> DialogControl {
    DialogControl::Fields {
        id: id.into(),
        title: Some(title.into()),
        controls,
        collapsed: false,
    }
}

fn metres(value: f64) -> String {
    format!("{} m", decimal(value))
}

fn degrees(value: f64) -> String {
    format!("{}°", crate::i18n::fixed(value.to_degrees(), 1))
}

/// Radio al borde del neumático delantero exterior en el modo seleccionado.
/// El centro instantáneo cae sobre la perpendicular al eje virtual sin deriva.
fn outer_tyre_radius(vehicle: &Vehicle) -> f64 {
    let u = &vehicle.units[0];
    let front = u.steer_axle.as_ref().unwrap_or(&u.rear_axle);
    // Con dirección delantera y articulación, el flanco sobre la recta del eje
    // del bastidor delantero, a tope las ruedas y la articulación.
    if let Some(frame) = vehicle.frame_steer() {
        return frame.full_lock_radius(0.0, -(front.track + front.tyre_width) / 2.0);
    }
    // Sin dirección delantera (solo trasera) o con el eje delantero fijo en su
    // bastidor (articulación central con la unión declarada), la recta del
    // eje pasa por el centro de giro.
    if vehicle.is_rear_only() || vehicle.declared_joint().is_some() {
        return vehicle.min_front_axle_radius() + (front.track + front.tyre_width) / 2.0;
    }
    let wheelbase = vehicle.steering_wheelbase();
    let lock = vehicle.front_steer_limit();
    let rear_radius = wheelbase / lock.tan();
    if vehicle.rear_steer_ratio() == 0.0 || vehicle.is_skid_steer() {
        return (rear_radius + (front.track + front.tyre_width) / 2.0).hypot(wheelbase);
    }
    // En contrafase la traza desplaza el flanco en la normal de la rueda girada.
    let (sin, cos) = lock.sin_cos();
    let half_tyre = front.tyre_width / 2.0;
    (rear_radius + front.track / 2.0 + half_tyre * cos).hypot(wheelbase + half_tyre * sin)
}

fn specification_cards(vehicle: &Vehicle) -> DialogRow {
    let first = &vehicle.units[0];
    let is_combination = vehicle.units.len() > 1;
    let width = vehicle.units.iter().map(|u| u.width).fold(0.0, f64::max);
    let (width_label, axles, front, rear) = if is_combination {
        (
            tr!("library", "max-width"),
            tr!("library", "wheelbase-unit-1"),
            tr!("library", "front-overhang-unit-1"),
            tr!("library", "rear-overhang-unit-1"),
        )
    } else {
        (
            tr!("library", "width"),
            tr!("library", "wheelbase"),
            tr!("library", "front-overhang"),
            tr!("library", "rear-overhang"),
        )
    };

    let mut dimensions = vec![
        metric(
            &tr!("library", "overall-length"),
            metres(straight_length(vehicle)),
        ),
        metric(&width_label, metres(width)),
        metric(&axles, metres(vehicle.wheelbase())),
        metric(&front, metres(first.front_overhang)),
        metric(&rear, metres(first.rear_overhang)),
    ];
    for (index, unit) in vehicle.units.iter().enumerate() {
        let label = if is_combination {
            tr!("library", "height-of-unit", unit = (index + 1))
        } else {
            tr!("library", "overall-height")
        };
        let value = unit
            .height
            .as_ref()
            .map_or_else(|| tr!("library", "no-data"), crate::units::height_text);
        dimensions.push(metric(&label, value));
    }

    let mut configuration = vec![
        metric(
            &tr!("library", "min-front-axle-radius"),
            metres(vehicle.min_front_axle_radius()),
        ),
        metric(
            &tr!("library", "outer-tyre-radius"),
            metres(outer_tyre_radius(vehicle)),
        ),
        metric(
            &tr!("library", "max-steer"),
            degrees(vehicle.wheel_steer_limit()),
        ),
    ];
    let steering = match first.rear_steering {
        Some(steerline_engine::RearSteering::RearOnly) => Some(tr!("library", "rear-only")),
        Some(steerline_engine::RearSteering::SkidSteer) => Some(tr!("library", "skid-steer")),
        Some(steerline_engine::RearSteering::ArticulatedSymmetric { .. }) => {
            Some(tr!("library", "articulated"))
        }
        Some(steerline_engine::RearSteering::ArticulatedFrontSteer { .. }) => {
            Some(tr!("library", "front-steer-articulated"))
        }
        _ => None,
    };
    if let Some(steering) = steering {
        configuration.push(metric(&tr!("library", "steering"), steering));
    }
    if let (Some(steerline_engine::RearSteering::CounterPhase { .. }), Some(axle)) =
        (first.rear_steering, &first.steer_axle)
    {
        let wheelbase = vehicle.steering_wheelbase();
        let lock = vehicle.front_steer_limit();
        let radius = wheelbase.hypot(wheelbase / lock.tan() + axle.track / 2.0);
        configuration.push(metric(
            &tr!("library", "outer-front-wheel-radius"),
            metres(radius),
        ));
        configuration.push(metric(
            &tr!("library", "rear-lock"),
            degrees(vehicle.rear_steer_angle(lock).abs()),
        ));
    }
    let articulation = vehicle
        .frame_steer()
        .map(|frame| frame.max_articulation)
        .or(vehicle.max_articulation);
    if let Some(angle) = articulation {
        configuration.push(metric(&tr!("library", "max-articulation"), degrees(angle)));
    }
    if let Some(detail) = commercial_name(vehicle).1 {
        configuration.push(metric(&tr!("library", "variant"), detail.into()));
    }
    if let Some(country) = commercial_market(vehicle) {
        configuration.push(metric(&tr!("library", "market"), country));
    }

    DialogRow::new(vec![
        card("dimensions", &tr!("library", "dimensions"), dimensions),
        card(
            "configuration",
            &tr!("library", "turning-and-configuration"),
            configuration,
        ),
    ])
    .with_align_v(VerticalAlign::Top)
}

pub struct SelectVehicleDialog {
    vehicles: Vec<Vehicle>,
    categories: Vec<Category>,
    category_index: usize,
    selected_in_category: usize,
    preview_view: usize,
    closed: bool,
    /// El error de un ajuste de la dirección trasera, para el cuadro
    /// siguiente.
    notice: Option<String>,
    /// El comando que sigue al elegir (el selector se abrió porque el
    /// vehículo actual ya no está); vacío si no hay.
    then: &'static str,
    /// Se elige el vehículo nuevo de una trayectoria («Cambiar vehículo»),
    /// no el actual.
    changing: bool,
}

/// Lo que deja una respuesta al cuadro de la biblioteca.
pub enum Answer {
    /// El cuadro sigue abierto: un ajuste de la dirección trasera no sirve.
    Open,
    /// Se canceló, o la respuesta no elige un vehículo de la lista.
    Cancelled,
    /// El vehículo elegido, con su dirección trasera.
    Chosen(Vehicle),
}

impl SelectVehicleDialog {
    pub fn new(vehicles: Vec<Vehicle>, current_id: String) -> Self {
        let categories: Vec<_> = CATEGORIES
            .iter()
            .copied()
            .filter(|&category| {
                category == Category::All
                    || vehicles.iter().any(|v| vehicle_category(v) == category)
            })
            .collect();
        let category_index = vehicles
            .iter()
            .find(|v| v.id.eq_ignore_ascii_case(&current_id))
            .and_then(|v| categories.iter().position(|&c| c == vehicle_category(v)))
            .unwrap_or(0);
        let mut dialog = Self {
            vehicles,
            categories,
            category_index,
            selected_in_category: 0,
            preview_view: 0,
            closed: false,
            notice: None,
            then: "",
            changing: false,
        };
        dialog.sync_selected_index(&current_id);
        dialog
    }

    /// Tras elegir, sigue el comando `then` (`STLN PICK`).
    pub fn then(mut self, then: &'static str) -> Self {
        self.then = then;
        self
    }

    /// El cuadro de «Cambiar vehículo» (`STLN VEHICLE`), con su propio
    /// título: lo elegido es el vehículo nuevo de una trayectoria, no el
    /// actual.
    pub fn changing(mut self) -> Self {
        self.changing = true;
        self
    }

    fn filtered_vehicles(&self) -> impl Iterator<Item = &Vehicle> {
        self.vehicles.iter().filter(|v| {
            self.category_index == 0 || vehicle_category(v) == self.categories[self.category_index]
        })
    }

    fn sync_selected_index(&mut self, current_id: &str) {
        let index = self
            .filtered_vehicles()
            .position(|v| v.id.eq_ignore_ascii_case(current_id))
            .unwrap_or(0);
        self.selected_in_category = index;
    }

    fn selected_vehicle(&self) -> Option<&Vehicle> {
        self.filtered_vehicles().nth(self.selected_in_category)
    }

    fn selected_vehicle_mut(&mut self) -> Option<&mut Vehicle> {
        let category = self.categories[self.category_index];
        self.vehicles
            .iter_mut()
            .filter(|v| self.category_index == 0 || vehicle_category(v) == category)
            .nth(self.selected_in_category)
    }

    fn build_dialog(&self) -> DialogDef {
        let title = if self.changing {
            tr!("library", "change-title")
        } else {
            tr!("library", "title")
        };
        let mut def = DialogDef::new(title)
            .submit_label(tr!("library", "select"))
            .cancel_label(tr!("common", "cancel"))
            .width(660.0);
        if let Some(notice) = &self.notice {
            def = def.with_control(DialogControl::InfoText {
                text: notice.clone(),
                align_h: None,
            });
        }

        let Some(selected) = self.selected_vehicle() else {
            return def.with_control(DialogControl::InfoText {
                text: tr!("library", "no-vehicles"),
                align_h: None,
            });
        };
        let options = self
            .filtered_vehicles()
            .map(|v| vehicle_option_label(v, &self.vehicles))
            .collect();
        def = def
            .with_row(DialogRow::new(vec![
                DialogControl::Choice {
                    id: "category".into(),
                    label: tr!("library", "category"),
                    options: self.categories.iter().map(|c| c.label()).collect(),
                    default_index: self.category_index,
                },
                DialogControl::Choice {
                    id: "vehicle".into(),
                    label: tr!("library", "vehicle"),
                    options,
                    default_index: self.selected_in_category,
                },
            ]))
            .with_row(DialogRow::new(vec![
                styled(
                    vehicle_option_label(selected, &self.vehicles),
                    TextStyle::Heading,
                    HorizontalAlign::Left,
                ),
                DialogControl::Choice {
                    id: "preview_view".into(),
                    label: tr!("library", "view"),
                    options: vec![
                        tr!("library", "view-side"),
                        tr!("library", "view-plan"),
                        tr!("library", "view-3d"),
                    ],
                    default_index: self.preview_view,
                },
            ]))
            .with_control(DialogControl::Svg {
                id: "silhouette".into(),
                svg: match self.preview_view {
                    1 => vehicle_preview::render_plan(selected),
                    2 => vehicle_preview::render_3d(selected),
                    _ => vehicle_preview::render(selected),
                },
                height: Some(220.0),
            });
        for row in crate::rear_steering::controls(selected) {
            def = def.with_row(row);
        }
        def.with_row(specification_cards(selected))
    }
}

impl InteractiveCommand for SelectVehicleDialog {
    fn prompt(&self) -> String {
        tr!("library", "prompt")
    }

    fn on_point(&mut self, _pt: [f64; 3]) -> CommandStep {
        CommandStep::NeedPoint
    }

    fn on_enter(&mut self) -> CommandStep {
        CommandStep::Cancel
    }

    fn modal_dialog(&self) -> Option<DialogDef> {
        (!self.closed).then(|| self.build_dialog())
    }

    fn on_dialog_action(&mut self, event: DialogEvent) -> DialogActionResponse {
        if let Some(selected) = self.selected_vehicle_mut() {
            let mut values = event.current_values;
            if let Some(value) = &event.value {
                values.insert(event.control_id.clone(), value.clone());
            }
            if let Err(error) = crate::rear_steering::update(selected, &values) {
                self.notice = Some(error);
                return DialogActionResponse::ReplaceDialog(Box::new(self.build_dialog()));
            }
            self.notice = None;
            if event.control_id == "counterphase" {
                return DialogActionResponse::ReplaceDialog(Box::new(self.build_dialog()));
            }
        }
        let Some(DialogValue::Choice { index, .. }) = event.value else {
            return DialogActionResponse::None;
        };
        match event.control_id.as_str() {
            "category" if index < self.categories.len() => {
                let previous = self
                    .selected_vehicle()
                    .map(|v| v.id.clone())
                    .unwrap_or_default();
                self.category_index = index;
                self.sync_selected_index(&previous);
            }
            "vehicle" if self.filtered_vehicles().nth(index).is_some() => {
                self.selected_in_category = index;
            }
            "preview_view" if index <= 2 => self.preview_view = index,
            _ => return DialogActionResponse::None,
        }
        DialogActionResponse::ReplaceDialog(Box::new(self.build_dialog()))
    }

    fn on_dialog_response(&mut self, response: DialogResponse) -> CommandStep {
        match self.answer(response) {
            Answer::Open => CommandStep::NeedPoint,
            Answer::Cancelled => CommandStep::Cancel,
            Answer::Chosen(vehicle) => {
                let selection = crate::rear_steering::selection(&vehicle);
                if self.then.is_empty() {
                    CommandStep::Dispatch(format!("STLN LIBRARY {selection}"))
                } else {
                    CommandStep::Dispatch(format!("STLN PICK {}:{selection}", self.then))
                }
            }
        }
    }
}

impl SelectVehicleDialog {
    /// Lo que deja `response`, la respuesta al cuadro: elegido el vehículo,
    /// el cuadro se cierra.
    pub fn answer(&mut self, response: DialogResponse) -> Answer {
        let DialogResponse::Submitted(values) = response else {
            self.closed = true;
            return Answer::Cancelled;
        };
        let index = match values.get("vehicle") {
            Some(DialogValue::Choice { index, .. }) => *index,
            None => self.selected_in_category,
            _ => return Answer::Cancelled,
        };
        let same_vehicle = index == self.selected_in_category;
        self.selected_in_category = index;
        let Some(vehicle) = self.selected_vehicle_mut() else {
            self.closed = true;
            return Answer::Cancelled;
        };
        if same_vehicle {
            if let Err(error) = crate::rear_steering::update(vehicle, &values) {
                self.notice = Some(error);
                return Answer::Open;
            }
        }
        let vehicle = vehicle.clone();
        self.closed = true;
        Answer::Chosen(vehicle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use steerline_engine::library::builtin;

    const AURIS: &str = "ficha-automovil-toyota-auris";

    fn choice(def: &DialogDef, id: &str) -> (Vec<String>, usize) {
        def.rows
            .iter()
            .flat_map(|row| &row.controls)
            .find_map(|c| match c {
                DialogControl::Choice {
                    id: cid,
                    options,
                    default_index,
                    ..
                } if cid == id => Some((options.clone(), *default_index)),
                _ => None,
            })
            .unwrap()
    }

    fn image(def: &DialogDef) -> &str {
        def.rows
            .iter()
            .flat_map(|row| &row.controls)
            .find_map(|c| match c {
                DialogControl::Svg { svg, .. } => Some(svg.as_str()),
                _ => None,
            })
            .unwrap()
    }

    fn card_rows<'a>(def: &'a DialogDef, id: &str) -> Vec<(&'a str, &'a str)> {
        let controls = def
            .rows
            .iter()
            .flat_map(|row| &row.controls)
            .find_map(|c| match c {
                DialogControl::Fields {
                    id: cid, controls, ..
                } if cid == id => Some(controls),
                _ => None,
            })
            .unwrap();
        controls.iter().map(|c| {
            let DialogControl::Row { controls, .. } = c else { panic!("falta fila para un dato") };
            match controls.as_slice() {
                [DialogControl::StyledText { text: label, .. }, DialogControl::StyledText { text: value, .. }] =>
                    (label.as_str(), value.as_str()),
                _ => panic!("se esperaban rótulo y valor"),
            }
        }).collect()
    }

    fn choose(index: usize) -> DialogValue {
        DialogValue::Choice {
            index,
            text: "texto no usado".into(),
        }
    }

    fn event(id: &str, index: usize) -> DialogEvent {
        DialogEvent {
            control_id: id.into(),
            action: "change".into(),
            value: Some(choose(index)),
            current_values: Default::default(),
        }
    }

    #[test]
    fn library_dialog_only_offers_counterphase_on_an_equipped_vehicle() {
        let id = "ficha-grua-tadano-gr-500exl";
        let mut dialog = SelectVehicleDialog::new(builtin(), id.into());
        let initial = dialog.build_dialog();
        assert_eq!(choice(&initial, "counterphase").1, 0);
        let wheel_radius = "Radio al centro de la rueda delantera exterior";
        assert!(
            card_rows(&initial, "configuration").contains(&(wheel_radius, metres(10.3).as_str()))
        );
        let DialogActionResponse::ReplaceDialog(active) =
            dialog.on_dialog_action(event("counterphase", 1))
        else {
            panic!("el cambio debe refrescar el modo y la ficha");
        };
        assert_eq!(choice(&active, "counterphase").1, 1);
        let rows = card_rows(&active, "configuration");
        assert!(rows.contains(&(wheel_radius, metres(6.0).as_str())));
        assert!(rows.contains(&("Giro trasero a tope", "21,8°")));
        let CommandStep::Dispatch(line) =
            dialog.on_dialog_response(DialogResponse::Submitted(Default::default()))
        else {
            panic!("debe aplicar la selección");
        };
        assert_eq!(line, format!("STLN LIBRARY {id}@CONTRAFASE"));

        let mut fixed = SelectVehicleDialog::new(builtin(), AURIS.into());
        assert!(!fixed
            .build_dialog()
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .any(|c| matches!(c, DialogControl::Choice { id, .. } if id == "counterphase")));
        let CommandStep::Dispatch(line) = fixed.on_dialog_response(DialogResponse::Submitted(
            [("counterphase".into(), choose(1))].into(),
        )) else {
            panic!("debe conservar la dirección convencional")
        };
        assert_eq!(line, format!("STLN LIBRARY {AURIS}"));
    }

    #[test]
    fn selected_bogie_lock_survives_round_trip_through_degrees() {
        let mut rig = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        let max_angle = 0.4_f64;
        for angle in [-max_angle, max_angle] {
            rig.units[1].rear_steering =
                Some(steerline_engine::RearSteering::Manual { max_angle, angle });
            let token = crate::rear_steering::selection(&rig);
            let restored =
                crate::rear_steering::configured(std::slice::from_ref(&rig), &token).unwrap();
            assert_eq!(restored.units[1].manual_rear_steer(), angle);
        }
    }

    #[test]
    fn library_dialog_enforces_the_bogie_limit_before_dispatch() {
        let mut rig = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        rig.units[1].rear_steering = Some(steerline_engine::RearSteering::Manual {
            max_angle: 30_f64.to_radians(),
            angle: 0.0,
        });
        let id = rig.id.clone();
        let mut dialog = SelectVehicleDialog::new(vec![rig], id.clone());
        let def = dialog.build_dialog();
        // Una casilla de texto con el ángulo; el límite lo pone el vehículo al
        // leerla.
        assert!(def.rows.iter().flat_map(|r| &r.controls).any(
            |c| matches!(c, DialogControl::Text { id, default, .. } if id == "bogie_2" && default == "0")
        ));
        let submit = |degrees: &str| {
            DialogResponse::Submitted(
                [("bogie_2".into(), DialogValue::Text(degrees.into()))].into(),
            )
        };
        assert!(matches!(
            dialog.on_dialog_response(submit("31")),
            CommandStep::NeedPoint
        ));
        // El cuadro sigue abierto y muestra el error.
        let notice = dialog.notice.clone().expect("falta el error del ángulo");
        let shown = dialog
            .modal_dialog()
            .expect("el cuadro debe seguir abierto");
        assert!(shown
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .any(|c| matches!(c, DialogControl::InfoText { text, .. } if *text == notice)));
        let CommandStep::Dispatch(line) = dialog.on_dialog_response(submit("-12,5")) else {
            panic!("debe aplicar un ángulo permitido");
        };
        assert_eq!(line, format!("STLN LIBRARY {id}@BOGIE2=-12,5"));
    }

    #[test]
    fn preview_shows_3d_and_height_source_for_the_selected_variant() {
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let DialogActionResponse::ReplaceDialog(def) =
            dialog.on_dialog_action(event("preview_view", 2))
        else {
            panic!("el selector debe ofrecer la vista 3D");
        };
        assert_eq!(choice(&def, "preview_view").1, 2);
        assert!(image(&def).contains("id=\"modelo-3d\""));
        assert!(card_rows(&def, "dimensions").contains(&("Altura total", "1,515 m · fabricante")));
    }

    #[test]
    fn plant_is_available_and_stays_selected_when_changing_vehicle() {
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let initial = dialog.build_dialog();
        let (views, selected) = choice(&initial, "preview_view");
        assert_eq!(views, ["Lateral", "Planta", "3D"]);
        assert_eq!(selected, 0);
        let DialogActionResponse::ReplaceDialog(plan) =
            dialog.on_dialog_action(event("preview_view", 1))
        else {
            panic!("no se abrió la planta")
        };
        assert!(image(&plan).contains("Ancho 1,76 m"));
        assert!(image(&plan).contains("Largo total 4,22 m"));
        let (categories, _) = choice(&plan, "category");
        let aashto = categories.iter().position(|s| s == "AASHTO").unwrap();
        let DialogActionResponse::ReplaceDialog(changed) =
            dialog.on_dialog_action(event("category", aashto))
        else {
            panic!("no se actualizó la planta")
        };
        assert_eq!(choice(&changed, "preview_view").1, 1);
        assert!(image(&changed).contains(r#"id="planta""#));
        assert_ne!(image(&plan), image(&changed));
    }

    #[test]
    fn options_show_the_model_and_only_necessary_qualifiers() {
        let vehicles = builtin();
        let label = |id: &str| {
            let v = vehicles.iter().find(|v| v.id == id).unwrap();
            vehicle_option_label(v, &vehicles)
        };
        assert_eq!(label(AURIS), "Toyota Auris T2");
        assert_eq!(
            label("aashto-wb-12"),
            "Tracto con semirremolque WB-12 13,87 m"
        );
        assert!(label("ficha-furgon-iveco-daily-42s-3520-2026").ends_with(" · batalla 3,52 m"));
        assert!(label("ficha-furgon-iveco-daily-42s-4100-2026").ends_with(" · batalla 4,10 m"));
        // Dos vehículos de diseño del mismo nombre: los distingue su norma.
        assert_eq!(label("jp-kozorei-turismo"), "Turismo 4,70 m (Kozorei)");
        assert_eq!(label("kr-gujo-turismo"), "Turismo 4,70 m (Gujo Gyuchik)");
        assert_eq!(label("jp-kozorei-camion"), "Camión 12,00 m (Kozorei)");
        assert_eq!(label("cn-jtg-d20-camion"), "Camión 12,00 m (JTG D20)");
        assert_eq!(label("cn-jtg-d20-turismo"), "Turismo 6,00 m");
        assert_eq!(
            label("se-vgu-tren-modular-25"),
            "Camión modular con remolque 25,25 m (VGU)"
        );
        assert_eq!(
            label("fi-vayla-tren-modular"),
            "Camión modular con remolque 25,25 m (Väylävirasto)"
        );
        assert_eq!(
            label("pl-wrd31-bus-3-ejes"),
            "Bus de tres ejes 15,00 m (WR-D-31-1)"
        );
        assert_eq!(
            label("no-n100-bus-3-ejes"),
            "Bus de tres ejes 15,00 m (N100)"
        );
        assert_eq!(
            label("no-n100-tren-modular"),
            "Tren modular B doble 25,25 m"
        );
        assert_eq!(label("tw-motc-bus"), "Bus 12,20 m (MOTC)");
        assert_eq!(label("lr-mpw-bus"), "Bus 12,20 m (MPW)");
        assert_eq!(
            label("dk-vr-bus-13"),
            "Bus de tres ejes 13,70 m (Vejregler)"
        );
        assert_eq!(label("dk-vr-camion"), "Camión 12,00 m (Vejregler)");
        assert_eq!(
            label("ca-bc-semirremolque-wb15"),
            "Tracto con semirremolque WB-15 19,55 m"
        );
        assert_eq!(
            label("hk-tpdm-contenedor"),
            "Tracto con semirremolque portacontenedor 16,00 m"
        );
        assert_eq!(
            label("ke-rdm-utilitario"),
            "Utilitario 4×4 DV1 5,80 m (RDM 1.3)"
        );
        assert_eq!(
            label("et-era-utilitario"),
            "Utilitario 4×4 DV1 5,80 m (ERA)"
        );
        assert_eq!(
            label("mz-ane-utilitario"),
            "Utilitario 4×4 DV1 5,80 m (ANE)"
        );
        assert_eq!(label("nl-crow-automovil"), "Automóvil 4,88 m (CROW)");
        assert_eq!(label("nl-crow-camion"), "Camión 12,00 m (CROW)");
        assert_eq!(
            label("se-vgu-bomberos-escala"),
            "Bomberos con escala 14,30 m"
        );
    }

    /// En inglés, la biblioteca muestra las categorías, el nombre, la variante
    /// y el mercado en inglés, con los vehículos con su nombre traducido como
    /// los carga el complemento.
    #[test]
    fn in_english_the_library_names_categories_variant_and_market() {
        use crate::i18n::{speaking, Language};
        speaking(Language::English, || {
            let vehicles = crate::names::localize(builtin());
            let dialog = SelectVehicleDialog::new(vehicles.clone(), AURIS.into());
            let def = dialog.build_dialog();
            assert_eq!(def.title, "Vehicle library — Select the current vehicle");
            let (categories, category) = choice(&def, "category");
            assert_eq!(categories[0], "All categories");
            assert_eq!(categories[category], "Commercial — Car / Sedan");
            assert!(categories.contains(&"Chile — REDEVU".to_string()));
            assert!(categories.contains(&"AASHTO".to_string()));
            assert!(categories.contains(&"Spain — 3.1-IC".to_string()));
            assert!(categories.contains(&"Japan — Kozorei".to_string()));
            assert!(categories.contains(&"Korea — Gujo Gyuchik".to_string()));
            assert!(categories.contains(&"China — JTG D20".to_string()));
            assert!(categories.contains(&"Brazil — DNIT".to_string()));
            assert!(categories.contains(&"Australia — Austroads".to_string()));
            assert!(categories.contains(&"New Zealand — RTS 18".to_string()));
            assert!(categories.contains(&"Sweden — VGU".to_string()));
            assert!(categories.contains(&"Finland — Väylävirasto".to_string()));
            assert!(categories.contains(&"Poland — WR-D-31-1".to_string()));
            assert!(categories.contains(&"Norway — N100".to_string()));
            assert!(categories.contains(&"Taiwan — MOTC".to_string()));
            assert!(categories.contains(&"Denmark — Vejregler".to_string()));
            assert!(categories.contains(&"Canada (British Columbia) — BC MoTI".to_string()));
            assert!(categories.contains(&"Hong Kong — TPDM".to_string()));
            assert!(categories.contains(&"Kenya — RDM 1.3".to_string()));
            assert!(categories.contains(&"Netherlands — CROW".to_string()));
            let (names, index) = choice(&def, "vehicle");
            assert_eq!(names[index], "Toyota Auris T2");
            assert!(card_rows(&def, "dimensions").contains(&("Overall length", "4.22 m")));
            let configuration = card_rows(&def, "configuration");
            assert!(configuration.contains(&("Variant", "15-inch wheels")));
            assert!(configuration.contains(&("Market", "United Kingdom")));
            let label = |id: &str| {
                let v = vehicles.iter().find(|v| v.id == id).unwrap();
                vehicle_option_label(v, &vehicles)
            };
            assert_eq!(label("aashto-wb-12"), "Tractor-semitrailer WB-12 13.87 m");
            assert_eq!(label("br-dnit-ca"), "Tractor-semitrailer CA 18.60 m");
            assert_eq!(
                label("au-austroads-semirremolque"),
                "Prime mover and semi-trailer 19.00 m"
            );
            assert_eq!(label("nz-rts18-bus-turismo"), "Tour coach 12.60 m");
            assert_eq!(label("se-vgu-quitanieves"), "Snowplow truck 10.95 m");
            assert_eq!(
                label("pl-wrd31-tractor-agricola"),
                "Farm tractor with two trailers 22.00 m"
            );
            assert_eq!(label("no-n100-camion-pequeno"), "Small truck 8.00 m (N100)");
            assert_eq!(
                label("tw-motc-doble-semirremolque-wb18"),
                "Double semitrailer WB18 20.00 m"
            );
            assert_eq!(label("hk-tpdm-bus-fleetline"), "Double-decker bus 10.01 m");
            assert_eq!(label("ca-bc-doble-tpd41"), "Turnpike double TPD41 40.97 m");
            assert!(
                label("ficha-furgon-iveco-daily-42s-3520-2026").ends_with(" · wheelbase 3.52 m")
            );
        });
    }

    #[test]
    fn restores_the_current_selection_and_keeps_market_and_trim_in_the_cards() {
        let dialog = SelectVehicleDialog::new(builtin(), AURIS.to_uppercase());
        let def = dialog.build_dialog();
        let (categories, category) = choice(&def, "category");
        assert_eq!(categories[category], "Comercial — Automóvil / Sedán");
        let (names, index) = choice(&def, "vehicle");
        assert_eq!(names[index], "Toyota Auris T2");
        assert!(card_rows(&def, "dimensions").contains(&("Largo total", "4,22 m")));
        let configuration = card_rows(&def, "configuration");
        assert!(configuration.contains(&("Variante", "aro 15")));
        assert!(configuration.contains(&("Mercado", "Reino Unido")));
    }

    #[test]
    fn category_and_vehicle_changes_replace_the_preview_and_cards_together() {
        let mut vehicles = builtin();
        vehicles
            .iter_mut()
            .find(|v| v.id == "aashto-wb-12")
            .unwrap()
            .max_articulation = Some(45f64.to_radians());
        let mut dialog = SelectVehicleDialog::new(vehicles, AURIS.into());
        let first = dialog.build_dialog();
        let (categories, _) = choice(&first, "category");
        let aashto = categories.iter().position(|c| c == "AASHTO").unwrap();
        let DialogActionResponse::ReplaceDialog(filtered) =
            dialog.on_dialog_action(event("category", aashto))
        else {
            panic!("no se actualizó el diálogo")
        };
        let (names, _) = choice(&filtered, "vehicle");
        let index = names.iter().position(|n| n.contains("WB-12")).unwrap();
        let DialogActionResponse::ReplaceDialog(selected) =
            dialog.on_dialog_action(event("vehicle", index))
        else {
            panic!("no se actualizó el perfil")
        };
        assert_ne!(image(&first), image(&selected));
        assert!(card_rows(&selected, "dimensions").contains(&("Largo total", "13,87 m")));
        assert!(card_rows(&selected, "dimensions").contains(&("Entre ejes · unidad 1", "3,81 m")));
        assert!(card_rows(&selected, "configuration").contains(&("Articulación máxima", "45,0°")));

        let res = dialog.on_dialog_response(DialogResponse::Submitted(
            [("vehicle".into(), choose(index))].into_iter().collect(),
        ));
        assert!(matches!(res, CommandStep::Dispatch(cmd) if cmd == "STLN LIBRARY aashto-wb-12"));
        assert!(dialog.modal_dialog().is_none());
    }

    /// «Cambiar vehículo» abre la misma biblioteca con su propio título, en
    /// los dos idiomas, y deja el vehículo elegido con su dirección trasera.
    #[test]
    fn the_change_vehicle_library_has_its_own_title_and_answers_the_vehicle() {
        use crate::i18n::{speaking, Language};
        let crane = "ficha-grua-tadano-gr-500exl";
        let library = SelectVehicleDialog::new(builtin(), crane.into());
        let mut changing = SelectVehicleDialog::new(builtin(), crane.into()).changing();
        let (plain, change) = (library.build_dialog(), changing.build_dialog());
        assert_eq!(
            plain.title,
            "Biblioteca de vehículos — Seleccionar vehículo actual"
        );
        assert_eq!(change.title, "Biblioteca de vehículos — Cambiar vehículo");
        assert_eq!(change.rows, plain.rows);
        let english = speaking(Language::English, || changing.build_dialog().title);
        assert_eq!(english, "Vehicle library — Change vehicle");
        let _ = changing.on_dialog_action(event("counterphase", 1));
        let Answer::Chosen(vehicle) =
            changing.answer(DialogResponse::Submitted(Default::default()))
        else {
            panic!("debe elegir el vehículo");
        };
        assert_eq!(
            crate::rear_steering::selection(&vehicle),
            format!("{crane}@CONTRAFASE")
        );
        assert!(changing.modal_dialog().is_none());
        let mut cancelled = SelectVehicleDialog::new(builtin(), crane.into()).changing();
        assert!(matches!(
            cancelled.answer(DialogResponse::Cancelled),
            Answer::Cancelled
        ));
    }

    #[test]
    fn cancelling_dispatches_nothing() {
        let mut cancel = SelectVehicleDialog::new(builtin(), AURIS.into());
        assert!(matches!(
            cancel.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
    }

    #[test]
    fn absent_categories_and_invalid_indices_do_not_select_another_vehicle() {
        let mut dialog = SelectVehicleDialog::new(
            builtin().into_iter().filter(|v| v.id == AURIS).collect(),
            AURIS.into(),
        );
        let (categories, _) = choice(&dialog.build_dialog(), "category");
        assert_eq!(
            categories,
            ["Todas las categorías", "Comercial — Automóvil / Sedán"]
        );
        assert!(matches!(
            dialog.on_dialog_action(event("category", 20)),
            DialogActionResponse::None
        ));
        assert_eq!(dialog.selected_vehicle().unwrap().id, AURIS);
        assert!(matches!(
            dialog.on_dialog_response(DialogResponse::Submitted(
                [("vehicle".into(), choose(20))].into_iter().collect(),
            )),
            CommandStep::Cancel
        ));
    }

    #[test]
    fn the_vehicle_list_shows_only_the_names() {
        let dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let (names, index) = choice(&dialog.build_dialog(), "vehicle");
        assert_eq!(names[index], "Toyota Auris T2");
    }

    /// La biblioteca no tiene el botón «Columnas…» (ni otro): sus datos van
    /// en las fichas. La grúa trae además los controles de su dirección
    /// trasera.
    #[test]
    fn the_library_has_no_columns_button() {
        fn buttons(controls: &[DialogControl], found: &mut Vec<String>) {
            for control in controls {
                match control {
                    DialogControl::Button { label, .. } => found.push(label.clone()),
                    DialogControl::Row { controls, .. }
                    | DialogControl::Column { controls, .. }
                    | DialogControl::Fields { controls, .. } => buttons(controls, found),
                    _ => {}
                }
            }
        }
        for id in [AURIS, "ficha-grua-tadano-gr-500exl"] {
            let def = SelectVehicleDialog::new(builtin(), id.into()).build_dialog();
            let mut found = Vec::new();
            for row in &def.rows {
                buttons(&row.controls, &mut found);
            }
            assert!(found.is_empty(), "{id}: {found:?}");
        }
    }

    /// Un vehículo «(sin remolque)» conserva la altura de su unidad tractora:
    /// su modelo 3D se dibuja, no una vista vacía.
    #[test]
    fn an_uncoupled_vehicle_has_its_3d_model() {
        let alone = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .and_then(|v| v.without_trailers())
            .unwrap();
        let svg = vehicle_preview::render_3d(&alone);
        assert!(svg.contains(r#"id="modelo-3d""#), "{svg}");
        assert!(!svg.contains("<text"), "{svg}");
    }

    #[test]
    fn a_user_vehicle_is_never_listed_under_a_norm() {
        let mut mine = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-12")
            .unwrap();
        for id in [
            "redevu-mio",
            "aashto-mio",
            "dg2018-mio",
            "es31ic-mio",
            "jp-kozorei-mio",
            "kr-gujo-mio",
            "cn-jtg-d20-mio",
            "mx-sct-mio",
            "br-dnit-mio",
            "au-austroads-mio",
            "nz-rts18-mio",
            "se-vgu-mio",
            "fi-vayla-mio",
            "pl-wrd31-mio",
            "no-n100-mio",
            "tw-motc-mio",
            "dk-vr-mio",
            "ca-bc-mio",
            "hk-tpdm-mio",
            "ke-rdm-mio",
            "id-pdgj-mio",
            "ie-dngeo-mio",
            "lv-lvc-mio",
            "il-hanchayot-mio",
            "za-redbook-mio",
            "cz-metodika-mio",
            "sk-ssc-mio",
            "is-vhr-mio",
            "gh-rdg-mio",
            "hn-soptravi-mio",
            "hr-hc-mio",
            "am-hhshn-mio",
            "mz-ane-mio",
            "ua-hbn-mio",
            "us-ca-hdm-mio",
            "ca-ab-hgdg-mio",
            "ca-on-mto-mio",
            "tz-rgdm-mio",
            "zm-rda-mio",
            "ng-fmw-mio",
            "mw-lvrm-mio",
            "la-rdm-mio",
            "lt-r3601-mio",
            "et-era-mio",
            "ug-urdm-mio",
            "sl-slra-mio",
            "lr-mpw-mio",
            "ss-mrb-mio",
            "nl-crow-mio",
            "ficha-suv-mio",
            "yutong-mio",
        ] {
            mine.id = id.into();
            assert_eq!(vehicle_category(&mine).label(), "Personalizados", "{id}");
        }
        for v in builtin() {
            assert_ne!(vehicle_category(&v).label(), "Personalizados", "{}", v.id);
        }
    }

    /// La ficha de la motoniveladora dice cómo gira: el tope de sus ruedas en
    /// su bastidor, el de la articulación y su radio mínimo.
    #[test]
    fn the_grader_card_shows_its_wheel_steer_and_its_articulation() {
        const GRADER: &str = "ficha-motoniveladora-cat-140";
        let def = SelectVehicleDialog::new(builtin(), GRADER.into()).build_dialog();
        let rows = card_rows(&def, "configuration");
        for row in [
            ("Radio mín. al eje delantero", "6,66 m"),
            ("Radio al borde del neumático delantero exterior", "7,68 m"),
            ("Dirección máxima", "40,9°"),
            ("Dirección", "Ruedas delanteras y articulación"),
            ("Articulación máxima", "20,0°"),
        ] {
            assert!(rows.contains(&row), "{row:?}: {rows:?}");
        }
        crate::i18n::speaking(crate::i18n::Language::English, || {
            let vehicles = crate::names::localize(builtin());
            let def = SelectVehicleDialog::new(vehicles, GRADER.into()).build_dialog();
            let rows = card_rows(&def, "configuration");
            for row in [
                ("Maximum steering", "40.9°"),
                ("Steering", "Front wheels and articulation"),
                ("Maximum articulation", "20.0°"),
            ] {
                assert!(rows.contains(&row), "{row:?}: {rows:?}");
            }
        });
    }

    /// «Giro y configuración» da el radio al borde del neumático delantero
    /// exterior justo después del radio al eje delantero, en los dos idiomas.
    #[test]
    fn the_turning_card_shows_the_radius_to_the_outer_front_tyre_edge() {
        const E12: &str = "yutong-e12";
        let def = SelectVehicleDialog::new(builtin(), E12.into()).build_dialog();
        let rows = card_rows(&def, "configuration");
        let axle = rows
            .iter()
            .position(|(label, _)| *label == "Radio mín. al eje delantero")
            .unwrap();
        assert_eq!(
            rows.get(axle + 1),
            Some(&("Radio al borde del neumático delantero exterior", "10,12 m")),
            "{rows:?}"
        );
        crate::i18n::speaking(crate::i18n::Language::English, || {
            let vehicles = crate::names::localize(builtin());
            let def = SelectVehicleDialog::new(vehicles, E12.into()).build_dialog();
            let rows = card_rows(&def, "configuration");
            assert!(
                rows.contains(&("Radius to the outer front tire edge", "10.12 m")),
                "{rows:?}"
            );
        });
    }

    /// Ese radio sigue el modo de dirección elegido en el cuadro: la
    /// contrafase de la grúa lo cambia.
    #[test]
    fn the_tyre_edge_radius_follows_the_steering_mode() {
        const LABEL: &str = "Radio al borde del neumático delantero exterior";
        let mut dialog = SelectVehicleDialog::new(builtin(), "ficha-grua-tadano-gr-500exl".into());
        let radius = |def: &DialogDef| {
            card_rows(def, "configuration")
                .into_iter()
                .find(|(label, _)| *label == LABEL)
                .map(|(_, value)| value.to_owned())
        };
        let before = radius(&dialog.build_dialog()).expect("falta el radio sin contrafase");
        let DialogActionResponse::ReplaceDialog(after) =
            dialog.on_dialog_action(event("counterphase", 1))
        else {
            panic!("la contrafase no rehízo el cuadro");
        };
        let after = radius(&after).expect("falta el radio con contrafase");
        assert_ne!(before, after);
    }

    #[test]
    fn the_tyre_edge_radius_is_finite_and_beyond_the_front_axle_radius() {
        // En los dos modos de los vehículos con contrafase.
        let mut with_counterphase = Vec::new();
        for mut v in builtin() {
            let modes: &[bool] = if v.units[0].set_counterphase(false).is_ok() {
                with_counterphase.push(v.id.clone());
                &[false, true]
            } else {
                &[false]
            };
            for &enabled in modes {
                if enabled {
                    v.units[0].set_counterphase(true).unwrap();
                }
                let radius = outer_tyre_radius(&v);
                assert!(
                    radius.is_finite() && radius > v.min_front_axle_radius() - 1e-9,
                    "{} (contrafase {enabled}): {radius}",
                    v.id
                );
            }
        }
        assert!(
            with_counterphase
                .iter()
                .any(|id| id == "ficha-grua-tadano-gr-500exl"),
            "{with_counterphase:?}"
        );
    }

    #[test]
    fn the_tyre_edge_radius_matches_the_drawn_outer_tyre_in_each_crane_mode() {
        use steerline_engine::kinematics::{Frame, UnitPose};

        let mut v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-grua-tadano-gr-500exl")
            .unwrap();
        for enabled in [false, true] {
            v.units[0].set_counterphase(enabled).unwrap();
            for sign in [-1.0, 1.0] {
                let steer = sign * v.front_steer_limit();
                let frame = Frame {
                    s: 0.0,
                    units: vec![UnitPose {
                        axle: (0.0, 0.0),
                        heading: 0.0,
                    }],
                    steer,
                    arrives: steer,
                    articulation: vec![],
                    reverse: false,
                    halves: Vec::new(),
                    pivot: None,
                };
                let icr = (
                    v.wheelbase() - v.steering_wheelbase(),
                    v.steering_wheelbase() / steer.tan(),
                );
                let traces = steerline_engine::sweep::preview(&v, &[frame], 5.0).wheels;
                let (x, y) = traces[usize::from(sign > 0.0)][0];
                assert!((outer_tyre_radius(&v) - (x - icr.0).hypot(y - icr.1)).abs() < 1e-9);
            }
        }
    }

    /// Las dos fichas dan un radio sin decir en qué punto del neumático: la
    /// biblioteca lo lee en el centro de la huella del neumático delantero
    /// exterior, así que el radio al borde exterior, el de «Giro y
    /// configuración», pasa medio neumático más afuera:
    /// hypot(√(R² − L²) + w/2, L).
    #[test]
    fn the_tyre_edge_radius_puts_the_published_one_at_the_tyre_centre() {
        for (id, published) in [
            ("ficha-automovil-toyota-corolla-hatch-2023", 5.20),
            ("yutong-e12", 10.00),
        ] {
            let v = builtin().into_iter().find(|v| v.id == id).unwrap();
            let unit = &v.units[0];
            let tyre = unit.steer_axle.as_ref().unwrap().tyre_width;
            let l = v.wheelbase();
            let edge = ((published * published - l * l).sqrt() + tyre / 2.0).hypot(l);
            assert!(
                (outer_tyre_radius(&v) - edge).abs() < 1e-3,
                "{id}: {} en vez de {edge}",
                outer_tyre_radius(&v)
            );
        }
    }

    /// El radio de la motoniveladora en la ficha es el del flanco que dibuja
    /// su traza de la rueda delantera exterior a tope (7,682 m).
    #[test]
    fn the_grader_tyre_edge_radius_is_its_drawn_outer_front_tyre() {
        use steerline_engine::kinematics::simulate;
        use steerline_engine::path::{Path, Pose, Segment};
        let v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap();
        let radius = v.min_front_axle_radius();
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: 3.0 * std::f64::consts::TAU,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        let last = frames.last().unwrap();
        let traces = steerline_engine::sweep::preview(&v, std::slice::from_ref(last), 5.0).wheels;
        let (x, y) = traces[1][0];
        let drawn = x.hypot(y - radius);
        assert!((outer_tyre_radius(&v) - drawn).abs() < 1e-6, "{drawn}");
        assert!((outer_tyre_radius(&v) - 7.6822).abs() < 1e-4);
    }
}
