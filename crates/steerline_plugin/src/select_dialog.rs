//! Biblioteca de vehículos: selección, vistas y ficha de consulta.

use ocs_plugin_api::dialog::{
    DialogActionResponse, DialogControl, DialogDef, DialogEvent, DialogResponse, DialogRow,
    DialogValue, HorizontalAlign, TextStyle, VerticalAlign,
};
use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
use steerline_engine::{side_view::straight_length, Variant, Vehicle};

use std::path::PathBuf;

use crate::columns::{self, Column};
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

const CATEGORIES: [Category; 28] = [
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

const COLUMNS_BUTTON: &str = "columns";

fn column_checkbox_id(column: Column) -> String {
    format!("col.{}", column.key())
}

fn column_position_id(column: Column) -> String {
    format!("pos.{}", column.key())
}

/// El cuadro «Columnas»: una casilla por columna y la posición (1, 2, …) que
/// ocupa en la lista. Las elegidas parten en su orden actual.
fn columns_dialog(current: &[Column]) -> DialogDef {
    let mut def = DialogDef::new(tr!("library", "columns-title"))
        .submit_label(tr!("common", "apply"))
        .cancel_label(tr!("library", "back"))
        .width(520.0);
    let mut order: Vec<Column> = current.to_vec();
    order.extend(columns::ALL.into_iter().filter(|c| !current.contains(c)));
    for column in columns::ALL {
        let position = order.iter().position(|c| *c == column).unwrap_or(0) + 1;
        def = def.with_row(DialogRow::new(vec![
            DialogControl::Checkbox {
                id: column_checkbox_id(column),
                label: column.label(),
                default: current.contains(&column),
            },
            DialogControl::Number {
                id: column_position_id(column),
                label: tr!("library", "position"),
                default: position as f64,
                min: Some(1.0),
                max: Some(columns::ALL.len() as f64),
                step: Some(1.0),
            },
        ]));
    }
    def
}

/// Las columnas que el cuadro «Columnas» envió, por posición. Sin ninguna
/// marcada, las de fábrica.
fn read_columns(values: &std::collections::HashMap<String, DialogValue>) -> Vec<Column> {
    let mut chosen: Vec<(f64, usize, Column)> = columns::ALL
        .into_iter()
        .enumerate()
        .filter(|(_, c)| {
            matches!(
                values.get(&column_checkbox_id(*c)),
                Some(DialogValue::Bool(true))
            )
        })
        .map(|(i, c)| {
            let position = match values.get(&column_position_id(c)) {
                Some(DialogValue::Number(x)) if x.is_finite() => *x,
                _ => f64::MAX,
            };
            (position, i, c)
        })
        .collect();
    chosen.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    if chosen.is_empty() {
        return columns::defaults();
    }
    chosen.into_iter().map(|(_, _, c)| c).collect()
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
    /// Columnas de la lista de vehículos, en orden.
    columns: Vec<Column>,
    /// Archivo donde se recuerdan las columnas; `None` si el sistema no lo define.
    columns_file: Option<PathBuf>,
    /// Se está mostrando el cuadro «Columnas» en vez de la biblioteca.
    editing_columns: bool,
    /// Aviso por no poder guardar las columnas, para el cuadro siguiente.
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
    /// El cuadro sigue abierto: se volvió del cuadro «Columnas» o un ajuste
    /// de la dirección trasera no sirve.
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
            columns: columns::defaults(),
            columns_file: None,
            editing_columns: false,
            notice: None,
            then: "",
            changing: false,
        };
        dialog.sync_selected_index(&current_id);
        dialog
    }

    /// Tras elegir, sigue el comando `then` (`STLN ELEGIR`).
    pub fn then(mut self, then: &'static str) -> Self {
        self.then = then;
        self
    }

    /// El cuadro de «Cambiar vehículo» (`STLN VEHICULO`), con su propio
    /// título: lo elegido es el vehículo nuevo de una trayectoria, no el
    /// actual.
    pub fn changing(mut self) -> Self {
        self.changing = true;
        self
    }

    /// Las columnas de la lista y el archivo donde se recuerda su elección.
    pub fn with_columns(mut self, columns: Vec<Column>, file: PathBuf) -> Self {
        self.columns = columns;
        self.columns_file = Some(file);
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
        if self.editing_columns {
            return columns_dialog(&self.columns);
        }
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
            .map(|v| {
                let name = vehicle_option_label(v, &self.vehicles);
                columns::row_text(&self.columns, v, &name)
            })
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
                DialogControl::Button {
                    id: COLUMNS_BUTTON.into(),
                    label: tr!("library", "columns"),
                    action: None,
                    align_h: None,
                    width: None,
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
        if self.editing_columns {
            return DialogActionResponse::None;
        }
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
        if event.control_id == COLUMNS_BUTTON {
            self.editing_columns = true;
            return DialogActionResponse::ReplaceDialog(Box::new(self.build_dialog()));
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
                    CommandStep::Dispatch(format!("STLN BIBLIOTECA {selection}"))
                } else {
                    CommandStep::Dispatch(format!("STLN ELEGIR {}:{selection}", self.then))
                }
            }
        }
    }
}

impl SelectVehicleDialog {
    /// Lo que deja `response`, la respuesta al cuadro: elegido el vehículo,
    /// el cuadro se cierra.
    pub fn answer(&mut self, response: DialogResponse) -> Answer {
        if self.editing_columns {
            // «Aplicar» guarda la elección y «Volver» la descarta; en ambos casos
            // se vuelve a la biblioteca con el mismo vehículo seleccionado.
            self.editing_columns = false;
            self.notice = None;
            if let DialogResponse::Submitted(values) = response {
                self.columns = read_columns(&values);
                if let Some(file) = &self.columns_file {
                    self.notice = columns::write(file, &self.columns).err();
                }
            }
            return Answer::Open;
        }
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
        assert_eq!(line, format!("STLN BIBLIOTECA {id}@CONTRAFASE"));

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
        assert_eq!(line, format!("STLN BIBLIOTECA {AURIS}"));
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
        assert!(dialog.notice.is_some());
        let CommandStep::Dispatch(line) = dialog.on_dialog_response(submit("-12,5")) else {
            panic!("debe aplicar un ángulo permitido");
        };
        assert_eq!(line, format!("STLN BIBLIOTECA {id}@BOGIE2=-12,5"));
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
        assert!(matches!(res, CommandStep::Dispatch(cmd) if cmd == "STLN BIBLIOTECA aashto-wb-12"));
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

    fn click(id: &str) -> DialogEvent {
        DialogEvent {
            control_id: id.into(),
            action: "click".into(),
            value: None,
            current_values: Default::default(),
        }
    }

    fn columns_submission(picks: &[(Column, f64)]) -> DialogResponse {
        let mut values = std::collections::HashMap::new();
        for (column, position) in picks {
            values.insert(column_checkbox_id(*column), DialogValue::Bool(true));
            values.insert(column_position_id(*column), DialogValue::Number(*position));
        }
        DialogResponse::Submitted(values)
    }

    #[test]
    fn the_default_list_is_the_one_without_columns() {
        let dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let (names, index) = choice(&dialog.build_dialog(), "vehicle");
        assert_eq!(names[index], "Toyota Auris T2");
    }

    #[test]
    fn the_columns_dialog_applies_the_chosen_columns_and_order_and_remembers_them() {
        let file = std::env::temp_dir()
            .join(format!("steerline-sel-columns-{}", std::process::id()))
            .join("columnas-biblioteca.txt");
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into())
            .with_columns(columns::defaults(), file.clone());
        let DialogActionResponse::ReplaceDialog(shown) = dialog.on_dialog_action(click("columns"))
        else {
            panic!("no abrió el cuadro de columnas")
        };
        assert!(shown.title.contains("Columnas"));
        // Cerrar con «Volver» no cambia nada y reabre la biblioteca.
        assert!(matches!(
            dialog.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::NeedPoint
        ));
        assert_eq!(dialog.columns, columns::defaults());
        let _ = dialog.on_dialog_action(click("columns"));
        let step = dialog.on_dialog_response(columns_submission(&[
            (Column::Length, 2.0),
            (Column::Name, 1.0),
        ]));
        assert!(matches!(step, CommandStep::NeedPoint));
        assert_eq!(dialog.columns, [Column::Name, Column::Length]);
        let (names, index) = choice(&dialog.modal_dialog().unwrap(), "vehicle");
        assert_eq!(names[index], "Toyota Auris T2 · 4,22 m");
        assert_eq!(columns::read(&file), [Column::Name, Column::Length]);
        // La selección y el cierre normal siguen funcionando.
        let res = dialog.on_dialog_response(DialogResponse::Submitted(
            [("vehicle".into(), choose(index))].into_iter().collect(),
        ));
        assert!(matches!(res, CommandStep::Dispatch(cmd) if cmd.ends_with(AURIS)));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn a_failed_save_keeps_the_choice_and_shows_a_notice() {
        let dir = std::env::temp_dir().join(format!("steerline-sel-notice-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("archivo");
        std::fs::write(&blocker, "x").unwrap();
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into())
            .with_columns(columns::defaults(), blocker.join("columnas.txt"));
        let _ = dialog.on_dialog_action(click("columns"));
        let _ = dialog.on_dialog_response(columns_submission(&[(Column::Width, 1.0)]));
        assert_eq!(dialog.columns, [Column::Width]);
        let def = dialog.modal_dialog().unwrap();
        let shown = def.rows.iter().flat_map(|r| &r.controls).any(|c| {
            matches!(c, DialogControl::InfoText { text, .. }
                if text.starts_with("No se pudieron recordar las columnas"))
        });
        assert!(shown);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_plan_view_stays_after_the_columns_dialog() {
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let _ = dialog.on_dialog_action(event("preview_view", 1));
        let _ = dialog.on_dialog_action(click("columns"));
        let _ = dialog.on_dialog_response(columns_submission(&[
            (Column::Name, 1.0),
            (Column::Width, 2.0),
        ]));
        let def = dialog.modal_dialog().unwrap();
        assert_eq!(choice(&def, "preview_view").1, 1);
        assert!(image(&def).contains(r#"id="planta""#));
        let (names, index) = choice(&def, "vehicle");
        assert_eq!(names[index], "Toyota Auris T2 · 1,76 m");
    }

    #[test]
    fn the_3d_view_stays_after_the_columns_dialog_and_shows_an_uncoupled_vehicle() {
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let _ = dialog.on_dialog_action(event("preview_view", 2));
        let _ = dialog.on_dialog_action(click("columns"));
        let _ = dialog.on_dialog_response(columns_submission(&[(Column::Name, 1.0)]));
        let def = dialog.modal_dialog().unwrap();
        assert_eq!(choice(&def, "preview_view").1, 2);
        assert!(image(&def).contains(r#"id="modelo-3d""#));
        // A vehicle «(sin remolque)» keeps its lead unit's height: its model
        // is drawn, not an empty view.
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
    fn an_empty_choice_falls_back_to_the_defaults() {
        let mut dialog = SelectVehicleDialog::new(builtin(), AURIS.into());
        let _ = dialog.on_dialog_action(click("columns"));
        let _ = dialog.on_dialog_response(columns_submission(&[]));
        assert_eq!(dialog.columns, columns::defaults());
    }

    #[test]
    fn the_columns_dialog_starts_from_the_current_choice() {
        let def = columns_dialog(&[Column::Length, Column::Name]);
        let find = |id: &str| {
            def.rows
                .iter()
                .flat_map(|r| &r.controls)
                .find_map(|c| match c {
                    DialogControl::Checkbox { id: i, default, .. } if i == id => {
                        Some((*default, 0.0))
                    }
                    DialogControl::Number { id: i, default, .. } if i == id => {
                        Some((false, *default))
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert!(find("col.largo").0 && find("col.nombre").0 && !find("col.ancho").0);
        assert_eq!(find("pos.largo").1, 1.0);
        assert_eq!(find("pos.nombre").1, 2.0);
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
}
