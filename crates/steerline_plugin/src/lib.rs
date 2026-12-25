//! Steerline: trayectorias de giro de vehículos dentro de Open CAD Studio.
// Primero: `tr!` sirve a todos los módulos que siguen.
#[macro_use]
mod i18n;
mod action_prompt;
mod arrows;
mod clearance;
mod clearance_command;
mod commands;
mod commands_dialog;
mod curves;
mod custom;
mod doc;
mod draw;
mod drive;
mod edit;
mod engine_text;
mod follow;
mod geometry;
mod library_views;
mod lock_to_lock_choice;
mod mailbox;
mod names;
mod obstacles;
mod preview_3d;
mod profile;
mod rear_steering;
mod remember;
mod ribbon;
mod select_dialog;
mod settings_command;
mod simulate_command;
mod stamp;
mod standard;
mod steering;
mod store;
mod style;
mod style_command;
mod template;
mod template_command;
mod units;
mod vehicle_preview;

use commands::Command;
use doc::{Doc, DrawingId};
use drive::{Drive, Live, Mode, Resume, DEFAULT_FRAME_EVERY};
use edit::{
    Change, ChangeVehicle, Couple, Delete, EditNodes, PlaceStamp, RemoveLast, ToggleModel, Uncouple,
};
use library_views::LibraryViews;
use mailbox::Mailbox;
use ocs_plugin_api::host::{BuiltinPlugin, HostApi, InteractiveCommand};
use ocs_plugin_api::manifest::{ApiVersion, PluginManifest};
use ocs_plugin_api::ribbon::CadModule;
use select_dialog::SelectVehicleDialog;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use steerline_engine::free::FreeSteer;
use steerline_engine::side_friction::Standard;
use steerline_engine::{library, side_view, Vehicle};

/// El manifiesto, con la descripción en el idioma de Steerline.
fn manifest() -> &'static PluginManifest {
    static MANIFEST: OnceLock<PluginManifest> = OnceLock::new();
    MANIFEST.get_or_init(|| PluginManifest {
        id: "cl.steerline",
        name: "Steerline",
        version: env!("CARGO_PKG_VERSION"),
        // Se arma una sola vez y dura lo que el complemento.
        description: Box::leak(tr!("plugin", "description").into_boxed_str()),
        api_version: ApiVersion::CURRENT,
        ribbon_order: 27,
        xdata_apps: &["STEERLINE"],
        command_prefixes: commands::PREFIXES,
    })
}

/// Respuesta a `STLN FREE`, `STRAIGHT`, `ARC`, `REVERSE` o `RESUME` sin una
/// conducción que retomar.
fn no_drive() -> String {
    tr!("steerline", "no-drive")
}

/// Respuesta a `STLN FREE`, `STRAIGHT`, `ARC` o `RESUME` cuando la conducción
/// guardada empezó en otro dibujo que ya no está en la pestaña.
fn other_drawing() -> String {
    tr!("steerline", "other-drawing")
}

/// Lo que `STLN FREE`, `STRAIGHT`, `ARC` o `RESUME` encuentran guardado.
enum Parked {
    /// Una conducción que se puede retomar aquí.
    Here(Box<Drive>),
    /// Una conducción de otro dibujo, ya descartada.
    OtherDrawing,
    /// Nada que retomar en esta pestaña.
    Nothing,
}

/// Clase del vehículo con que se conduce mientras no se elija otro.
const DEFAULT_CLASS: &str = "B2";

/// Lo que sale de pedir un comando que necesita el vehículo actual.
enum Begin<C> {
    /// El comando listo para empezar.
    Ready(C),
    /// El vehículo actual ya no está: antes se elige uno.
    Choose(Box<SelectVehicleDialog>),
}

#[cfg(test)]
impl<C> Begin<C> {
    fn ready(self) -> C {
        match self {
            Begin::Ready(command) => command,
            Begin::Choose(_) => panic!("the selector opened"),
        }
    }

    fn chooser(self) -> Box<SelectVehicleDialog> {
        match self {
            Begin::Choose(dialog) => dialog,
            Begin::Ready(_) => panic!("the command started"),
        }
    }
}

pub struct Steerline {
    /// Id del vehículo actual, el que conduce `STLN DRIVE`.
    vehicle: Mutex<String>,
    /// Ajustes del volante de los clics en modo libre.
    free: Arc<Mutex<FreeSteer>>,
    /// Lo que dejó el último comando interactivo y espera `STLN FINISH <n>`.
    pending: Mailbox<Change>,
    /// La selección de cuando se escribió `STLN`, para la línea que envía
    /// la pregunta «Acción».
    carry: action_prompt::Carry,
    /// La conducción en curso, para que `STLN FREE`, `STRAIGHT`, `ARC` y
    /// el cuadro `STEERING` la retomen.
    live: Live,
    /// Los últimos ajustes aceptados en el cuadro «Simular», con que se
    /// abre el siguiente.
    simulation_settings: simulate_command::LastSettings,
    /// Los últimos ajustes aceptados en el cuadro «Perfil de velocidad».
    profile_settings: profile::LastSettings,
    /// Lo que se tocó en el dibujo para una lista del cuadro «Choques y holgura»,
    /// que espera a la línea que lo vuelve a abrir.
    clicked: clearance_command::Clicked,
    /// Archivo donde se recuerda el vehículo actual entre sesiones.
    memory: Option<PathBuf>,
    /// Las vistas laterales de la biblioteca, que se preparan al abrirla.
    views: LibraryViews,
}

impl Default for Steerline {
    /// Sin memoria en el disco: lo usan las pruebas. El que carga OCS se
    /// crea con `Steerline::remembering(remember::path())`.
    fn default() -> Self {
        Steerline::remembering(None)
    }
}

/// Id del vehículo con que se conduce mientras no se elija otro.
fn default_vehicle_id() -> String {
    library::builtin()
        .into_iter()
        .find(|v| v.class == DEFAULT_CLASS)
        .map(|v| v.id)
        .unwrap_or_default()
}

/// Los vehículos incluidos más los `user` (archivo y vehículo) de la carpeta
/// del usuario y los errores de `rejected`. Un archivo del usuario cuyo id ya
/// usa uno incluido no se agrega, porque el incluido siempre gana al buscar
/// por id.
fn merge_user(
    mut vehicles: Vec<Vehicle>,
    user: Vec<(String, Vehicle)>,
    rejected: Vec<String>,
) -> (Vec<Vehicle>, Vec<String>) {
    let included = vehicles.len();
    for (_, v) in user {
        if !vehicles[..included]
            .iter()
            .any(|b| b.id.eq_ignore_ascii_case(&v.id))
        {
            vehicles.push(v);
        }
    }
    (vehicles, rejected)
}

/// A cada vehículo articulado de `vehicles` le agrega su versión sin
/// remolques (`Vehicle::without_trailers`), al final de la lista, para
/// elegirla en la biblioteca y conducir solo con el tractor. Si su id ya
/// existe (un archivo del usuario con ese id), no se agrega.
fn with_uncoupled(mut vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
    let alone: Vec<Vehicle> = vehicles
        .iter()
        .filter_map(Vehicle::without_trailers)
        .collect();
    for v in alone {
        if !vehicles.iter().any(|o| o.id.eq_ignore_ascii_case(&v.id)) {
            vehicles.push(v);
        }
    }
    vehicles
}

/// Vehículos incluidos y los de la carpeta del usuario, y un error por archivo
/// rechazado. Cada articulado trae también su versión sin remolques.
fn all_vehicles() -> (Vec<Vehicle>, Vec<String>) {
    let (vehicles, rejected) = library_vehicles();
    let rejected = rejected.iter().map(engine_text::file_error).collect();
    // Los nombres, en el idioma de Steerline: en la biblioteca, en las
    // solicitudes y en lo que se dibuja con ellos.
    (names::localize(vehicles), rejected)
}

/// Como `all_vehicles`, con los nombres y los errores sin redactar en un
/// idioma.
fn library_vehicles() -> (Vec<Vehicle>, Vec<library::FileError>) {
    let included = library::builtin();
    let (vehicles, rejected) = match library::user_dir() {
        Some(dir) => {
            let (user, rejected) = library::load_dir_named(&dir);
            (merge_user(included, user, Vec::new()).0, rejected)
        }
        None => (included, Vec::new()),
    };
    (with_uncoupled(vehicles), rejected)
}

/// El mensaje de un id sin vehículo: el error y, si hay archivos de la carpeta
/// del usuario que se rechazaron, por qué (el vehículo buscado puede ser uno
/// de ellos). `rejected` son esos porqués, ya redactados (`engine_text`).
pub(crate) fn not_found(error: String, rejected: &[String]) -> String {
    if rejected.is_empty() {
        return error;
    }
    tr!(
        "steerline",
        "not-found-with-rejected",
        error = error,
        reasons = rejected.join("; ")
    )
}

/// El vehículo `id` de `vehicles` (sin distinguir mayúsculas si no hay uno exacto).
pub(crate) fn find<'a>(vehicles: &'a [Vehicle], id: &str) -> Result<&'a Vehicle, String> {
    vehicles
        .iter()
        .find(|v| v.id == id)
        .or_else(|| vehicles.iter().find(|v| v.id.eq_ignore_ascii_case(id)))
        .ok_or_else(|| tr!("steerline", "no-such-vehicle", id = id))
}

/// El error de un archivo de la carpeta del usuario que se rechazó, ya
/// redactado (`engine_text::file_error`).
fn rejected(error: &str) -> String {
    tr!("steerline", "rejected", reason = error)
}

impl Steerline {
    /// El complemento que carga OCS: decide su idioma, el de OCS, y recuerda
    /// el vehículo actual entre sesiones.
    fn loaded() -> Steerline {
        i18n::language();
        Steerline {
            views: LibraryViews::waiting(),
            ..Steerline::remembering(remember::path())
        }
    }

    /// El cuadro de la biblioteca, con el vehículo `current` elegido. La
    /// primera vez empieza a preparar las vistas laterales de los demás en
    /// segundo plano, para mostrarlas al elegir cada uno sin esperar.
    fn library_dialog(&self, vehicles: Vec<Vehicle>, current: String) -> SelectVehicleDialog {
        self.views
            .start(|stop| side_view::prepare_side_views(&library_vehicles().0, stop));
        SelectVehicleDialog::new(vehicles, current)
    }

    /// El complemento con el vehículo actual recordado en `memory` (el
    /// predeterminado si no hay uno).
    fn remembering(memory: Option<PathBuf>) -> Steerline {
        let remembered = memory.as_deref().and_then(remember::read);
        Steerline {
            vehicle: Mutex::new(remembered.unwrap_or_else(default_vehicle_id)),
            free: Arc::new(Mutex::new(FreeSteer::default())),
            pending: Mailbox::default(),
            carry: action_prompt::Carry::default(),
            live: Live::default(),
            simulation_settings: simulate_command::LastSettings::default(),
            profile_settings: profile::LastSettings::default(),
            clicked: clearance_command::Clicked::default(),
            memory,
            views: LibraryViews::on_demand(),
        }
    }

    /// El archivo de la norma predeterminada, junto al del vehículo actual.
    fn standard_file(&self) -> Option<PathBuf> {
        self.memory
            .as_deref()
            .map(|m| m.with_file_name(standard::FILE))
    }

    /// El archivo de las separaciones que pide el usuario, junto al del vehículo
    /// actual.
    fn gaps_file(&self) -> Option<PathBuf> {
        self.memory
            .as_deref()
            .map(|m| m.with_file_name(clearance::FILE))
    }

    /// La norma de un dibujo que no tiene una: la última que se eligió en
    /// Configuración o, si no hay, MOP.
    fn default_standard(&self) -> Standard {
        self.standard_file()
            .as_deref()
            .and_then(standard::read_default)
            .unwrap_or_default()
    }

    /// Fija `id` como vehículo actual y lo recuerda para la próxima sesión.
    fn set_current(&self, id: &str) {
        *self.vehicle.lock().unwrap_or_else(|e| e.into_inner()) = id.to_string();
        if let Some(memory) = self.memory.as_deref() {
            // Si no se puede recordar, se usa solo en esta sesión.
            let _ = remember::write(memory, id);
        }
    }

    /// El id del vehículo actual. Si ya no está entre los vehículos (por
    /// ejemplo, el recordado de otra sesión se borró o su archivo se
    /// rechaza), no se cambia a otro en silencio: los comandos que empiezan
    /// geometría nueva abren antes el selector (`choose_first`). El archivo
    /// recordado tampoco cambia: si el vehículo vuelve, la próxima sesión lo
    /// toma de nuevo.
    fn current_id(&self) -> String {
        rear_steering::id(&self.current()).to_owned()
    }

    /// El selector de la biblioteca, si el vehículo actual ya no está entre
    /// `vehicles`; al elegir uno se fija como actual y sigue el comando `then`.
    fn choose_first(
        &self,
        vehicles: &[Vehicle],
        then: &'static str,
    ) -> Option<SelectVehicleDialog> {
        let id = self.current_id();
        let gone = !vehicles.is_empty() && !vehicles.iter().any(|v| v.id == id);
        gone.then(|| self.library_dialog(vehicles.to_vec(), id).then(then))
    }

    /// Pone en `vehicles` el vehículo actual como se eligió (con su dirección
    /// trasera), para que la biblioteca lo muestre así, y da su id; `Err` si
    /// ya no está.
    fn configure_current(
        &self,
        vehicles: &mut [Vehicle],
        rejected: &[String],
    ) -> Result<String, String> {
        let active = self.current_vehicle(vehicles, rejected)?;
        let id = active.id.clone();
        if let Some(slot) = vehicles.iter_mut().find(|v| v.id == id) {
            *slot = active;
        }
        Ok(id)
    }

    /// El vehículo actual entre `vehicles` (ver `current_id`).
    fn current_vehicle(
        &self,
        vehicles: &[Vehicle],
        rejected: &[String],
    ) -> Result<Vehicle, String> {
        let id = self.current_id();
        let selection = self.current();
        match rear_steering::configured(vehicles, &selection) {
            Ok(v) => Ok(v),
            Err(_) if selection.contains('@') && rear_steering::id(&selection) == id => {
                // La ficha del usuario pudo cambiar entre sesiones.
                let v = rear_steering::configured(vehicles, &id)?;
                self.set_current(&id);
                Ok(v)
            }
            Err(_) => Err(not_found(
                tr!("steerline", "current-vehicle-missing", id = id),
                rejected,
            )),
        }
    }

    fn current(&self) -> String {
        self.vehicle
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Los ajustes del volante vigentes.
    fn free(&self) -> FreeSteer {
        *self.free.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `STLN DRIVE`: la conducción con el vehículo actual fijado. Con `start`
    /// (`STLN DRIVE x,y,z`, la línea de un clic en la pregunta «Acción»),
    /// ese punto es el inicial y la conducción pide ya la dirección. Si el
    /// vehículo actual ya no está, se abre el selector y el punto se
    /// descarta.
    fn drive(&self, host: &mut dyn HostApi, start: Option<[f64; 3]>) {
        let (vehicles, errors) = all_vehicles();
        for error in &errors {
            host.push_error(&rejected(error));
        }
        let tab = host.tab_id();
        match self.drive_command(host, tab, &vehicles, &errors) {
            Ok(Begin::Ready(mut drive)) => {
                if let Some(start) = start {
                    // Pide la dirección, como tras el clic del punto inicial.
                    let _ = drive.on_point(start);
                }
                host.start_interactive(Box::new(drive))
            }
            Ok(Begin::Choose(dialog)) => host.start_interactive(dialog),
            Err(error) => host.push_error(&error),
        }
    }

    /// La conducción con el vehículo actual en `doc` (pestaña `tab`), o el
    /// selector si ya no está.
    fn drive_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        vehicles: &[Vehicle],
        errors: &[String],
    ) -> Result<Begin<Drive>, String> {
        if let Some(dialog) = self.choose_first(vehicles, "DRIVE") {
            return Ok(Begin::Choose(Box::new(dialog)));
        }
        let ticket = self.pending.open(tab);
        let vehicle = self.current_vehicle(vehicles, errors)?;
        let drive = Drive::start(doc, vehicle, DEFAULT_FRAME_EVERY, self.free(), ticket)
            .parked_in(self.live.clone());
        Ok(Begin::Ready(drive))
    }

    /// `STLN FOLLOW`: el vehículo actual recorre la línea que se elija. Si ya no
    /// está, se abre antes el selector.
    fn follow(&self, host: &mut dyn HostApi) {
        let (vehicles, errors) = all_vehicles();
        for error in &errors {
            host.push_error(&rejected(error));
        }
        let tab = host.tab_id();
        match self.follow_command(host, tab, &vehicles, &errors) {
            Ok(Begin::Ready(command)) => host.start_interactive(Box::new(command)),
            Ok(Begin::Choose(dialog)) => host.start_interactive(dialog),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN FOLLOW` en `doc` (pestaña `tab`), o el selector si
    /// el vehículo actual ya no está.
    fn follow_command<D: Doc + ?Sized>(
        &self,
        doc: &D,
        tab: u64,
        vehicles: &[Vehicle],
        errors: &[String],
    ) -> Result<Begin<follow::Follow>, String> {
        if let Some(dialog) = self.choose_first(vehicles, "FOLLOW") {
            return Ok(Begin::Choose(Box::new(dialog)));
        }
        let vehicle = self.current_vehicle(vehicles, errors)?;
        let ticket = self.pending.open(tab);
        Ok(Begin::Ready(follow::Follow::start(doc, vehicle, ticket)))
    }

    /// `STLN CONTINUE`: sigue una trayectoria dibujada.
    fn resume(&self, host: &mut dyn HostApi, how: Resume) {
        let ticket = self.pending.open(host.tab_id());
        match Drive::resume_as(host, how, self.free(), ticket) {
            Ok(drive) => host.start_interactive(Box::new(drive.parked_in(self.live.clone()))),
            Err(error) => host.push_error(&error),
        }
    }

    /// La conducción guardada, si `STLN FREE`, `STRAIGHT`, `ARC` o
    /// `RESUME` pueden retomarla en el dibujo `here` de la pestaña `tab`. La
    /// de otra pestaña queda guardada.
    fn take_parked(&self, tab: u64, here: &DrawingId) -> Parked {
        let mut slot = self.live.lock().unwrap_or_else(|e| e.into_inner());
        match slot.take() {
            Some(drive) if drive.resumable_in(tab) && drive.belongs_to(here) => {
                Parked::Here(Box::new(drive))
            }
            // La pestaña es la misma pero el dibujo no: OCS abre un archivo
            // en la pestaña vacía que esté activa, con el mismo id.
            Some(drive) if drive.resumable_in(tab) => Parked::OtherDrawing,
            Some(drive) if drive.is_current() => {
                *slot = Some(drive);
                Parked::Nothing
            }
            _ => Parked::Nothing,
        }
    }

    /// La conducción guardada, retomada en el dibujo `doc` (pestaña `tab`) en
    /// el modo `mode` (`None` conserva el suyo) y con los ajustes del volante
    /// vigentes; si no hay una que retomar, `doc` recibe el porqué.
    fn resume_parked<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        mode: Option<Mode>,
    ) -> Option<Drive> {
        match self.take_parked(tab, &DrawingId::of(doc)) {
            Parked::Here(drive) => {
                let ticket = self.pending.open(tab);
                Some((*drive).switched(mode, self.free(), ticket))
            }
            Parked::OtherDrawing => {
                doc.push_error(&other_drawing());
                None
            }
            Parked::Nothing => {
                doc.push_error(&no_drive());
                None
            }
        }
    }

    /// `STLN FREE` / `STRAIGHT` / `ARC` (con `Some(modo)`) y `RESUME`
    /// (con `None`, el modo que tenía): OCS ya soltó la conducción para pasar
    /// el comando; se retoma donde iba.
    fn switch_mode(&self, host: &mut dyn HostApi, mode: Option<Mode>) {
        let tab = host.tab_id();
        if let Some(drive) = self.resume_parked(host, tab, mode) {
            host.start_interactive(Box::new(drive));
        }
    }

    /// `STLN REVERSE`: como los botones de modo, retoma la conducción
    /// guardada, con el sentido de marcha cambiado y el mismo modo.
    fn toggle_reverse(&self, host: &mut dyn HostApi) {
        let tab = host.tab_id();
        if let Some(drive) = self.resume_parked(host, tab, None) {
            host.start_interactive(Box::new(drive.toggled_reverse()));
        }
    }

    /// El radio mínimo (m) de la conducción guardada que `RESUME` podría
    /// retomar en el dibujo `here` de la pestaña `tab`, sin sacarla.
    fn parked_min_radius(&self, tab: u64, here: &DrawingId) -> Option<f64> {
        let slot = self.live.lock().unwrap_or_else(|e| e.into_inner());
        let drive = slot.as_ref()?;
        (drive.resumable_in(tab) && drive.belongs_to(here)).then(|| drive.min_radius())
    }

    /// `STLN STEERING`: el cuadro con los ajustes vigentes. Con una
    /// conducción guardada que retomar, su mínimo es el del vehículo de ella
    /// y al cerrarse la retoma; si no, el del vehículo actual.
    fn steering_command<D: Doc + ?Sized>(
        &self,
        doc: &D,
        tab: u64,
    ) -> Result<steering::SteeringDialog, String> {
        let parked = self.parked_min_radius(tab, &DrawingId::of(doc));
        let min_radius = match parked {
            Some(min_radius) => min_radius,
            None => {
                let (vehicles, rejected) = all_vehicles();
                let vehicle = self.current_vehicle(&vehicles, &rejected)?;
                vehicle.min_front_axle_radius()
            }
        };
        Ok(steering::SteeringDialog::new(
            min_radius,
            self.free(),
            self.free.clone(),
            parked.is_some(),
        ))
    }

    fn steering(&self, host: &mut dyn HostApi) {
        let tab = host.tab_id();
        if self.parked_min_radius(tab, &DrawingId::of(host)).is_none() {
            if let Some(dialog) = self.choose_first(&all_vehicles().0, "STEERING") {
                return host.start_interactive(Box::new(dialog));
            }
        }
        match self.steering_command(host, tab) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// Descarta la conducción guardada: la que se retome después de elegir
    /// vehículo no sería la que se pidió.
    fn forget_drive(&self) {
        *self.live.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// `STLN EDIT`: mueve un punto de una trayectoria dibujada.
    fn edit(&self, host: &mut dyn HostApi) {
        let ticket = self.pending.open(host.tab_id());
        match EditNodes::start(host, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN VEHICLE [id]`: rehace una trayectoria con el vehículo `id`
    /// o, sin él (el botón «Cambiar vehículo»), con el que se elija en la
    /// biblioteca. El vehículo actual no cambia.
    fn change_vehicle(&self, host: &mut dyn HostApi, id: Option<&str>) {
        let tab = host.tab_id();
        match self.change_vehicle_command(host, tab, id) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN VEHICLE [id]` en `doc` (pestaña `tab`). Sin
    /// `id`, la biblioteca se abre como la de `STLN LIBRARY`, aunque
    /// el vehículo actual ya no esté: no hace falta para cambiar el de una
    /// trayectoria.
    fn change_vehicle_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        id: Option<&str>,
    ) -> Result<ChangeVehicle, String> {
        let (mut vehicles, rejected) = all_vehicles();
        let ticket = self.pending.open(tab);
        match id {
            Some(selection) => {
                let vehicle = rear_steering::configured(&vehicles, selection)
                    .map_err(|error| not_found(error, &rejected))?;
                ChangeVehicle::start(doc, vehicle, ticket)
            }
            None => {
                let current = self
                    .configure_current(&mut vehicles, &rejected)
                    .unwrap_or_else(|_| self.current_id());
                let library = self.library_dialog(vehicles, current).changing();
                ChangeVehicle::choosing(doc, library, ticket)
            }
        }
    }

    /// `STLN UNCOUPLE`: desengancha una trayectoria articulada en un punto
    /// elegido: el conjunto llega hasta él y desde ahí sigue solo el tractor.
    fn uncouple(&self, host: &mut dyn HostApi) {
        let ticket = self.pending.open(host.tab_id());
        match Uncouple::start(host, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN COUPLE`: vuelve a enganchar el remolque de una trayectoria
    /// desenganchada: la rehace con el conjunto entero.
    fn couple(&self, host: &mut dyn HostApi) {
        let (vehicles, rejected) = all_vehicles();
        let ticket = self.pending.open(host.tab_id());
        match Couple::start(host, vehicles, rejected, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN CUSTOM [id]`: abre el cuadro de un vehículo propio a partir
    /// del vehículo `id` o, sin él, del actual.
    fn custom_vehicle(&self, host: &mut dyn HostApi, id: Option<&str>) {
        if id.is_none() {
            if let Some(dialog) = self.choose_first(&all_vehicles().0, "CUSTOM") {
                return host.start_interactive(Box::new(dialog));
            }
        }
        match self.custom_command(id) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El cuadro de `STLN CUSTOM [id]`.
    fn custom_command(&self, id: Option<&str>) -> Result<custom::CustomVehicle, String> {
        self.forget_drive();
        let (vehicles, rejected) = all_vehicles();
        let id = id.map_or_else(|| self.current_id(), str::to_string);
        let base = find(&vehicles, &id)
            .map_err(|error| not_found(error, &rejected))?
            .clone();
        let taken = custom::taken_ids(&vehicles);
        Ok(custom::CustomVehicle::new(base, taken, library::user_dir()))
    }

    /// `STLN DELETE`: quita una trayectoria dibujada.
    fn delete(&self, host: &mut dyn HostApi) {
        let ticket = self.pending.open(host.tab_id());
        match Delete::start(host, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN REMOVE`: quita el último tramo de una trayectoria dibujada.
    fn remove_last(&self, host: &mut dyn HostApi) {
        let ticket = self.pending.open(host.tab_id());
        match RemoveLast::start(host, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN SHEET`: pone la ficha del vehículo junto a una trayectoria.
    fn stamp(&self, host: &mut dyn HostApi) {
        let ticket = self.pending.open(host.tab_id());
        match PlaceStamp::start(host, ticket) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN 3D` en `doc` (pestaña `tab`). Abre un
    /// boleto del buzón, así que descarta la conducción guardada, como los
    /// demás comandos que escriben en el dibujo.
    fn model_command<D: Doc + ?Sized>(&self, doc: &mut D, tab: u64) -> Result<ToggleModel, String> {
        let ticket = self.pending.open(tab);
        ToggleModel::start(doc, ticket)
    }

    /// `STLN 3D`: elige una trayectoria y dibuja o retira sus modelos 3D.
    fn toggle_model(&self, host: &mut dyn HostApi) {
        let tab = host.tab_id();
        match self.model_command(host, tab) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN SIMULATE [id]`: la trayectoria que se simula (la
    /// seleccionada o la que se elija) y su cuadro «Simular»; con `id`, el
    /// cuadro de esa trayectoria.
    fn simulate(&self, host: &mut dyn HostApi, id: Option<&str>) {
        let tab = host.tab_id();
        match self.simulate_command(host, tab, id) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN SIMULATE [id]` en `doc` (pestaña `tab`).
    /// Abre el buzón al empezar, como `EDIT` o `REMOVE`.
    fn simulate_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        id: Option<&str>,
    ) -> Result<simulate_command::SimulateCommand, String> {
        let ticket = self.pending.open(tab);
        let last = self.simulation_settings.clone();
        let standard = standard::of_drawing(doc, self.default_standard())?;
        match id {
            None => simulate_command::SimulateCommand::start(doc, last, ticket, standard),
            Some(id) => {
                simulate_command::SimulateCommand::for_path(doc, id, last, ticket, standard)
            }
        }
    }

    /// `STLN PROFILE`: el cuadro «Perfil de velocidad», la trayectoria y
    /// el punto del gráfico.
    fn profile(&self, host: &mut dyn HostApi) {
        let tab = host.tab_id();
        match self.profile_command(host, tab) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN PROFILE` en `doc` (pestaña `tab`). Abre el
    /// buzón al empezar, como `SIMULATE`.
    fn profile_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
    ) -> Result<profile::ProfileCommand, String> {
        let ticket = self.pending.open(tab);
        let standard = standard::of_drawing(doc, self.default_standard())?;
        profile::ProfileCommand::start(doc, self.profile_settings.clone(), ticket, standard)
    }

    /// `STLN CLEARANCE [id]`: la trayectoria que se compara con las soleras y los
    /// obstáculos (la seleccionada o la que se elija) y su cuadro «Choques y
    /// holgura»; con `id`, el cuadro de esa trayectoria.
    fn clearance(&self, host: &mut dyn HostApi, id: Option<&str>) {
        let tab = host.tab_id();
        match self.clearance_command(host, tab, id) {
            Ok(command) => host.start_interactive(Box::new(command)),
            Err(error) => host.push_error(&error),
        }
    }

    /// El comando de `STLN CLEARANCE [id]` en `doc` (pestaña `tab`). El clic que
    /// quedó guardado se toma antes de abrir el buzón, que da por viejo a su
    /// comando; el de otra línea se descarta.
    fn clearance_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        id: Option<&str>,
    ) -> Result<clearance_command::ClearanceCommand, String> {
        let click = self
            .clicked
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        let click = click.filter(|click| id.is_some_and(|id| click.is_for(tab, id)));
        let (clicked, ticket) = (self.clicked.clone(), self.pending.open(tab));
        let gaps = self
            .gaps_file()
            .as_deref()
            .and_then(clearance::read_default);
        let gaps = gaps.unwrap_or_default();
        match id {
            None => clearance_command::ClearanceCommand::start(doc, gaps, clicked, ticket),
            Some(id) => {
                clearance_command::ClearanceCommand::for_path(doc, id, gaps, click, clicked, ticket)
            }
        }
    }

    /// `STLN TEMPLATE` o `STLN CORNER` (`corner`): el cuadro y, con el
    /// vehículo actual, un giro estándar o en esquina.
    fn template_command<D: Doc + ?Sized>(
        &self,
        doc: &mut D,
        tab: u64,
        corner: bool,
    ) -> Result<Begin<template_command::TemplateCommand>, String> {
        let (vehicles, rejected) = all_vehicles();
        let then = if corner { "CORNER" } else { "TEMPLATE" };
        if let Some(dialog) = self.choose_first(&vehicles, then) {
            return Ok(Begin::Choose(Box::new(dialog)));
        }
        let vehicle = self.current_vehicle(&vehicles, &rejected)?;
        let ticket = self.pending.open(tab);
        let start = if corner {
            template_command::TemplateCommand::start_corner
        } else {
            template_command::TemplateCommand::start
        };
        Ok(Begin::Ready(start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            ticket,
        )))
    }

    fn template(&self, host: &mut dyn HostApi, corner: bool) {
        let tab = host.tab_id();
        match self.template_command(host, tab, corner) {
            Ok(Begin::Ready(command)) => host.start_interactive(Box::new(command)),
            Ok(Begin::Choose(dialog)) => host.start_interactive(dialog),
            Err(error) => host.push_error(&error),
        }
    }

    /// `STLN SETTINGS` y `STLN STYLE`: el cuadro
    /// «Configuración de Steerline», con las unidades, la norma y el estilo.
    fn settings(&self, host: &mut dyn HostApi) {
        let command = self.settings_command(host, host.tab_id());
        host.start_interactive(Box::new(command));
    }

    /// El cuadro de `STLN SETTINGS` en `doc` (pestaña `tab`). Abre
    /// el buzón solo si se acepta con algún cambio, y solo entonces descarta
    /// la conducción guardada: cancelado o aceptado sin cambios, sigue.
    fn settings_command<D: Doc + ?Sized>(
        &self,
        doc: &D,
        tab: u64,
    ) -> settings_command::SettingsCommand {
        settings_command::SettingsCommand::start(
            doc,
            self.pending.later(tab),
            style::default_path(),
            self.default_standard(),
        )
    }

    /// `STLN COMMANDS`: la lista de los comandos, solo para leer. No abre el
    /// buzón, así que la conducción guardada sigue; si hay una que retomar
    /// aquí, el cuadro la retoma al cerrarse, como Volante.
    fn commands(&self, host: &mut dyn HostApi) {
        let resume = self
            .parked_min_radius(host.tab_id(), &DrawingId::of(host))
            .is_some();
        host.start_interactive(Box::new(commands_dialog::CommandsDialog::new(resume)));
    }

    /// `STLN FINISH <n>`: escribe lo que dejó en el buzón el comando
    /// de la generación `n`, si es el vigente y empezó en este dibujo.
    fn finish(&self, host: &mut dyn HostApi, generation: Option<u64>) {
        match self.pending.claim(generation, host.tab_id()) {
            Ok(change) => {
                // La norma elegida en Configuración queda como la
                // predeterminada solo si se guardó en el dibujo, y las
                // separaciones de Choques, solo si la revisión se hizo.
                let chosen = match &change {
                    Change::Settings {
                        standard: Some(chosen),
                        ..
                    } => Some(*chosen),
                    _ => None,
                };
                let gaps = match &change {
                    Change::Clearance { clearance, .. } => clearance.as_ref().map(|c| c.gaps),
                    _ => None,
                };
                match edit::apply(host, change) {
                    Ok(_) => {
                        // Lo que no se pueda recordar rige solo en este dibujo.
                        if let (Some(chosen), Some(file)) = (chosen, self.standard_file()) {
                            let _ = standard::write_default(&file, chosen);
                        }
                        if let (Some(gaps), Some(file)) = (gaps, self.gaps_file()) {
                            let _ = clearance::write_default(&file, gaps);
                        }
                    }
                    Err(error) => host.push_error(&error),
                }
            }
            Err(refusal) => host.push_error(&refusal.message()),
        }
    }

    /// `STLN PICK <comando>:<vehículo>`: lo envía el selector que se
    /// abrió porque el vehículo actual ya no está. Fija el elegido y sigue
    /// con el comando que lo necesitaba.
    fn pick(&self, host: &mut dyn HostApi, argument: Option<&str>) {
        let Some((then, selection)) = argument.and_then(|a| a.split_once(':')) else {
            return;
        };
        let (vehicles, _) = all_vehicles();
        if let Err(error) = self.select(&vehicles, selection) {
            return host.push_error(&error);
        }
        match commands::listed_action(then) {
            Some("DRIVE") => self.drive(host, None),
            Some("FOLLOW") => self.follow(host),
            Some("TEMPLATE") => self.template(host, false),
            Some("CORNER") => self.template(host, true),
            Some("CUSTOM") => self.custom_vehicle(host, None),
            Some("STEERING") => self.steering(host),
            _ => {}
        }
    }

    /// Fija el vehículo actual entre los de `vehicles`.
    fn select(&self, vehicles: &[Vehicle], id: &str) -> Result<(), String> {
        let vehicle = rear_steering::configured(vehicles, id)?;
        self.forget_drive();
        self.set_current(&rear_steering::selection(&vehicle));
        Ok(())
    }

    fn library(&self, host: &mut dyn HostApi, id: Option<&str>) {
        let (mut vehicles, errors) = all_vehicles();
        for error in &errors {
            host.push_error(&rejected(error));
        }
        match id {
            None => {
                let current = match self.configure_current(&mut vehicles, &errors) {
                    Ok(id) => id,
                    Err(error) => match self.choose_first(&vehicles, "") {
                        Some(dialog) => return host.start_interactive(Box::new(dialog)),
                        None => return host.push_error(&error),
                    },
                };
                let dialog = self.library_dialog(vehicles, current);
                host.start_interactive(Box::new(dialog));
            }
            Some(id) => {
                if let Err(error) = self.select(&vehicles, id) {
                    host.push_error(&error);
                }
            }
        }
    }
}

impl BuiltinPlugin for Steerline {
    fn manifest(&self) -> &'static PluginManifest {
        manifest()
    }
    fn ribbon(&self) -> Box<dyn CadModule> {
        Box::new(ribbon::SteerlineRibbon)
    }
    fn dispatch(&self, host: &mut dyn HostApi, input: &str) -> bool {
        let command = commands::parse(input);
        if command.is_some() {
            self.carry.restore(host, input);
        }
        match command {
            None => return false,
            Some(Err(error)) => host.push_error(&error),
            Some(Ok(Command::Library)) => self.library(host, commands::argument(input)),
            Some(Ok(Command::Ask)) => {
                let prompt = action_prompt::ActionPrompt::keeping(host, &self.carry);
                host.start_interactive(Box::new(prompt))
            }
            Some(Ok(Command::Drive)) => self.drive(
                host,
                commands::argument(input).and_then(commands::start_point),
            ),
            Some(Ok(Command::Pick)) => self.pick(host, commands::argument(input)),
            Some(Ok(Command::Follow)) => self.follow(host),
            Some(Ok(Command::Continue)) => self.resume(host, Resume::Extend),
            Some(Ok(Command::ContinueNew)) => self.resume(host, Resume::Branch),
            Some(Ok(Command::Copy)) => self.resume(host, Resume::Copy),
            Some(Ok(Command::Finish(generation))) => self.finish(host, generation),
            Some(Ok(Command::Edit)) => self.edit(host),
            Some(Ok(Command::ChangeVehicle)) => {
                self.change_vehicle(host, commands::argument(input))
            }
            Some(Ok(Command::Uncouple)) => self.uncouple(host),
            Some(Ok(Command::Couple)) => self.couple(host),
            Some(Ok(Command::Delete)) => self.delete(host),
            Some(Ok(Command::RemoveLast)) => self.remove_last(host),
            Some(Ok(Command::Stamp)) => self.stamp(host),
            Some(Ok(Command::Simulate)) => self.simulate(host, commands::argument(input)),
            Some(Ok(Command::Profile)) => self.profile(host),
            Some(Ok(Command::Clearance)) => self.clearance(host, commands::argument(input)),
            Some(Ok(Command::Template)) => self.template(host, false),
            Some(Ok(Command::Corner)) => self.template(host, true),
            Some(Ok(Command::Style | Command::Settings)) => self.settings(host),
            Some(Ok(Command::Commands)) => self.commands(host),
            Some(Ok(Command::Model3d)) => self.toggle_model(host),
            Some(Ok(Command::Mode(mode))) => self.switch_mode(host, Some(mode)),
            Some(Ok(Command::Resume)) => self.switch_mode(host, None),
            Some(Ok(Command::Reverse)) => self.toggle_reverse(host),
            Some(Ok(Command::Steering)) => self.steering(host),
            Some(Ok(Command::CustomVehicle)) => {
                self.custom_vehicle(host, commands::argument(input))
            }
        }
        true
    }
}

// La macro genera funciones `extern "C"` públicas que reciben punteros crudos y no las
// marca `unsafe`; es código de `ocs_plugin_api` que no podemos cambiar desde aquí, así que
// se silencia solo este lint y solo dentro de este módulo, que no tiene más código.
// (Un `allow` sobre la invocación de la macro no surte efecto.)
#[allow(clippy::not_unsafe_ptr_arg_deref)]
mod export {
    use super::Steerline;
    ocs_plugin_api::export_plugin!(Steerline::loaded());
}

#[cfg(test)]
mod tests {
    use super::*;
    use ocs_plugin_api::host::CommandStep;

    #[test]
    fn manifest_matches_plugin_toml() {
        let toml = include_str!("../../../plugin.toml");
        let manifest = manifest();
        assert!(toml.contains(&format!("id = \"{}\"", manifest.id)));
        assert!(toml.contains(&format!("version = \"{}\"", manifest.version)));
        assert!(toml.contains(&format!("api_version = {}", ApiVersion::CURRENT.major)));
        // Con él, un OCS de otro esquema muestra Steerline como incompatible y
        // no lo ofrece, en vez de instalarlo y que falle al reiniciar.
        assert!(toml.contains(&format!(
            "wire_schema = \"{}\"",
            ocs_plugin_api::version_info::wire_schema()
        )));
        assert!(toml.contains(&format!("ribbon_order = {}", manifest.ribbon_order)));
        for prefix in manifest.command_prefixes {
            assert!(toml.contains(&format!("\"{prefix}\"")), "{prefix}");
        }
        for app in manifest.xdata_apps {
            assert!(toml.contains(&format!("\"{app}\"")), "{app}");
        }
    }

    /// Steerline declara el prefijo `STLN`: OCS anuncia como de un
    /// complemento toda palabra que empieza por uno de sus prefijos
    /// (`advertises_command` en `process/manager.rs` de la API), lo muestra
    /// en «Commands:» de su administrador de complementos y busca por él.
    /// Ningún comando, alias ni nombre traducido de OCS empieza por STLN.
    /// Declara además los tres comandos sin botón, para que OCS los sugiera
    /// al escribir. La cinta corre el comando completo: el botón Conducir
    /// corre `STLN DRIVE`.
    #[test]
    fn the_manifest_declares_the_stln_prefix_and_the_ribbon_runs_it() {
        assert_eq!(
            manifest().command_prefixes,
            ["STLN", "STLN STEERING", "STLN TEMPLATE", "STLN STYLE"]
        );
        let toml = include_str!("../../../plugin.toml");
        assert!(
            toml.lines().any(|line| line.trim()
                == r#"command_prefixes = ["STLN", "STLN STEERING", "STLN TEMPLATE", "STLN STYLE"]"#),
            "{toml}"
        );
        assert!(ribbon::command_ids().contains(&"STLN DRIVE"));
    }

    /// Cada comando de la lista está en las sugerencias de OCS: es un id de
    /// la cinta o está en `command_prefixes` (`command_names` en
    /// `process/manager.rs` de la API).
    #[test]
    fn every_listed_command_is_in_ocs_suggestions() {
        let ids = ribbon::command_ids();
        for (command, _) in commands::help() {
            let command = command.trim_end_matches(" [id]");
            assert!(
                ids.contains(&command) || commands::PREFIXES.contains(&command),
                "{command}"
            );
        }
    }

    /// Y al revés: el comando de cada botón está en la lista de comandos.
    #[test]
    fn every_button_runs_a_listed_command() {
        let help = commands::help();
        let listed: Vec<&str> = help
            .iter()
            .map(|(command, _)| command.trim_end_matches(" [id]"))
            .collect();
        for id in ribbon::command_ids() {
            assert!(listed.contains(&id), "{id}");
        }
    }

    /// OCS ofrece cada línea a cada complemento antes que a sus comandos
    /// propios: lo que no es la palabra `STLN` (STLOUT, `STL …`, las líneas
    /// `STEERLINE …`, `STLNX`) no es de Steerline, que lo deja pasar sin error
    /// ni cuadro.
    #[test]
    fn lines_that_are_not_stln_pass_to_ocs() {
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        for line in [
            "STLOUT",
            "stlout C:/pieza.stl",
            "STL",
            "STL REVERSE",
            "STLNX",
            "STEERLINE",
            "STEERLINE REVERSE",
        ] {
            assert!(!plugin.dispatch(&mut host, line), "{line}");
        }
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
        assert!(host.started.is_empty());
        assert!(host.output.is_empty());
    }

    /// Las líneas que Steerline envía a OCS (terminar, retomar, elegir un
    /// vehículo, abrir el cuadro de una simulación) son comandos `STLN` que
    /// Steerline reconoce, en inglés como los demás.
    #[test]
    fn the_lines_steerline_sends_itself_are_stln_commands() {
        for line in [
            commands::finish_line(3),
            steering::RESUME.to_string(),
            simulate_command::simulate_line("T1"),
            clearance_command::clearance_line("T1"),
        ] {
            assert!(line.starts_with("STLN "), "{line}");
            assert!(matches!(commands::parse(&line), Some(Ok(_))), "{line}");
        }
        assert_eq!(commands::finish_line(3), "STLN FINISH 3");
        assert_eq!(steering::RESUME, "STLN RESUME");
        assert_eq!(simulate_command::simulate_line("T1"), "STLN SIMULATE T1");
        assert_eq!(clearance_command::clearance_line("T1"), "STLN CLEARANCE T1");
    }

    /// Los instaladores reconocen una instalación anterior solo por
    /// `command_prefixes = ["STEERLINE"]`, el de las primeras versiones, y
    /// nunca por un prefijo que empiece por STL, que podría declarar un
    /// complemento de archivos STL. El `plugin.toml` de hoy declara `STLN` y
    /// los tres comandos sin botón.
    #[test]
    fn the_installers_recognise_an_older_install_only_by_the_steerline_prefix() {
        let windows = String::from_utf8_lossy(include_bytes!("../../../tools/instalar.ps1"));
        let (_, ps1) = only_line(
            "instalar.ps1",
            &windows,
            r"-Pattern '^\s*command_prefixes\s*=",
        );
        assert!(ps1.contains(r#"-Pattern '^\s*command_prefixes\s*=\s*\[\s*"STEERLINE"\s*\]'"#));
        let unix = include_str!("../../../tools/instalar.sh");
        let (_, sh) = only_line("instalar.sh", unix, "command_prefixes[[:space:]]*=");
        assert!(sh.contains(
            r#"'^[[:space:]]*command_prefixes[[:space:]]*=[[:space:]]*\[[[:space:]]*"STEERLINE"[[:space:]]*\]'"#
        ));
        for detection in [ps1, sh] {
            assert!(!detection.contains("\"STL"), "{detection}");
        }
        let toml = include_str!("../../../plugin.toml");
        let declared = toml
            .lines()
            .find(|line| line.trim_start().starts_with("command_prefixes"))
            .expect("command_prefixes");
        assert_eq!(
            declared.trim(),
            r#"command_prefixes = ["STLN", "STLN STEERING", "STLN TEMPLATE", "STLN STYLE"]"#
        );
    }

    /// Windows PowerShell 5.1 lee como ANSI un script UTF-8 sin BOM y
    /// muestra las tildes rotas; con BOM las lee bien.
    #[test]
    fn the_windows_installer_is_utf8_with_bom() {
        let script = include_bytes!("../../../tools/instalar.ps1");
        assert!(script.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert!(std::str::from_utf8(&script[3..]).is_ok());
    }

    /// Sin Rust, los instaladores lo dicen en castellano antes de compilar.
    #[test]
    fn the_installers_ask_for_rust_when_cargo_is_missing() {
        let windows = String::from_utf8_lossy(include_bytes!("../../../tools/instalar.ps1"));
        let unix = include_str!("../../../tools/instalar.sh");
        for (name, script, check) in [
            ("instalar.ps1", windows.as_ref(), "Get-Command cargo"),
            ("instalar.sh", unix, "command -v cargo"),
        ] {
            let checked = script
                .find(check)
                .unwrap_or_else(|| panic!("{name}: {check}"));
            let built = script.find("cargo build").unwrap();
            assert!(checked < built, "{name}");
            assert!(script.contains("https://rustup.rs"), "{name}");
        }
    }

    /// La única línea de `script` que contiene `needle`, y su posición.
    fn only_line<'a>(name: &str, script: &'a str, needle: &str) -> (usize, &'a str) {
        let mut found = script
            .lines()
            .enumerate()
            .filter(|(_, line)| line.contains(needle));
        let first = found
            .next()
            .unwrap_or_else(|| panic!("{name}: falta «{needle}»"));
        assert!(found.next().is_none(), "{name}: «{needle}» más de una vez");
        first
    }

    /// OCS carga la primera biblioteca que encuentra en la carpeta del
    /// complemento. Los instaladores dejan la suya con el nombre de la
    /// versión publicada y antes quitan las demás de esa carpeta, solo de
    /// ella: así una compilación propia reemplaza una versión instalada desde
    /// el administrador de complementos, y al revés.
    #[test]
    fn the_installers_use_the_release_library_name_and_clear_only_their_folder() {
        let windows = String::from_utf8_lossy(include_bytes!("../../../tools/instalar.ps1"));
        let ps1 = "instalar.ps1";
        // Los nombres de `platform_suffix` y `external_lib_ext` de OCS, con la
        // arquitectura del compilador que hizo la biblioteca.
        for piece in [
            "$nombre = \"cl.steerline-windows-$arquitectura.dll\"",
            "$anfitrion -like 'host: aarch64-*'",
            "{ 'aarch64' } else { 'x86_64' }",
        ] {
            only_line(ps1, &windows, piece);
        }
        let (listed, listing) = only_line(
            ps1,
            &windows,
            "(Get-ChildItem -LiteralPath $destino -File) | Where-Object { $_.Extension -eq '.dll' }",
        );
        assert!(!listing.contains("-Recurse"), "{listing}");
        // La que OCS tiene abierta pasa al primer <nombre>.<n>.old libre, y
        // antes se borran las .old que ya nadie tiene abiertas.
        let (stale, _) = only_line(
            ps1,
            &windows,
            "(Get-ChildItem -LiteralPath $destino -File) | Where-Object { $_.Name -like '*.old' }",
        );
        only_line(ps1, &windows, "-NewName \"$($otra.Name).$n.old\"");
        assert!(stale < listed, "{ps1}: borra las .old antes");
        let (copied, copy) = only_line(ps1, &windows, "Copy-Item -LiteralPath $biblioteca");
        assert!(copy.contains("(Join-Path $destino $nombre)"), "{copy}");
        assert!(listed < copied, "{ps1}: quita las otras antes de copiar");

        let unix = include_str!("../../../tools/instalar.sh");
        let sh = "instalar.sh";
        // Los nombres de `platform_suffix` y `external_lib_ext` de OCS.
        for piece in [
            "nombre=\"cl.steerline-$sistema-$arquitectura.$extension\"",
            "sistema=linux",
            "sistema=macos",
            "extension=so",
            "extension=dylib",
            "arquitectura=aarch64",
            "arquitectura=x86_64",
        ] {
            only_line(sh, unix, piece);
        }
        let (listed, listing) = only_line(sh, unix, "for otra in");
        assert!(
            listing.contains("\"$destino\"/*.\"$extension\""),
            "{listing}"
        );
        only_line(sh, unix, "rm -f \"$otra\"");
        let (copied, copy) = only_line(sh, unix, "cp -f \"$raiz/target/release/$biblioteca\"");
        assert!(copy.contains("\"$destino/$nombre\""), "{copy}");
        assert!(listed < copied, "{sh}: quita las otras antes de copiar");
    }

    /// Una versión publicada trae una biblioteca para cada plataforma que
    /// conoce el administrador de complementos de OCS (`platform_suffix` y
    /// `external_lib_ext`): Windows, Linux y macOS, en x86_64 y en aarch64.
    /// Sin la de su plataforma, OCS tomaría cualquiera con la extensión de su
    /// sistema, la de otra arquitectura. Cada entrada de la matriz de
    /// `release.yml` compila un objetivo y da a su biblioteca el nombre del
    /// sistema y la arquitectura de ese objetivo, y la carga con ese nombre
    /// (`tests/release_library.rs`). La publicación sube cada biblioteca por
    /// su ruta, en la carpeta de su artefacto, y los avisos de terceros
    /// comprueban los crates que enlaza cada objetivo.
    #[test]
    fn the_release_has_a_library_for_every_platform_of_ocs() {
        let release = include_str!("../../../.github/workflows/release.yml");
        let entries: Vec<(&str, &str, &str)> = release
            .split("- runner: ")
            .skip(1)
            .map(|entry| {
                let value = |key: &str| {
                    entry
                        .lines()
                        .find_map(|line| line.trim().strip_prefix(key))
                        .unwrap_or_else(|| panic!("release.yml: falta «{key}» en {entry}"))
                };
                (value("target: "), value("library: "), value("asset: "))
            })
            .collect();
        assert_eq!(entries.len(), 6, "{entries:?}");
        let notices = include_str!("../../../tools/avisos_terceros.py");
        let mut assets = Vec::new();
        for (target, library, asset) in entries {
            let arch = target.split('-').next().unwrap();
            let (os, extension, built) = if target.ends_with("-windows-msvc") {
                ("windows", "dll", "steerline_plugin.dll")
            } else if target.ends_with("-linux-gnu") {
                ("linux", "so", "libsteerline_plugin.so")
            } else if target.ends_with("-apple-darwin") {
                ("macos", "dylib", "libsteerline_plugin.dylib")
            } else {
                panic!("release.yml: {target}")
            };
            assert_eq!(
                asset,
                format!("cl.steerline-{os}-{arch}.{extension}"),
                "{target}"
            );
            assert_eq!(library, built, "{target}");
            assert!(notices.contains(&format!("\"{target}\",")), "{target}");
            only_line("release.yml", release, &format!("dist/{asset}/{asset}"));
            assets.push(asset);
        }
        for (os, extension) in [("windows", "dll"), ("linux", "so"), ("macos", "dylib")] {
            for arch in ["x86_64", "aarch64"] {
                let name = format!("cl.steerline-{os}-{arch}.{extension}");
                assert!(assets.contains(&name.as_str()), "release.yml: falta {name}");
            }
        }
        // Cada artefacto queda en su carpeta: uno con otro nombre no puede
        // reemplazar una biblioteca.
        only_line("release.yml", release, "merge-multiple: false");
        only_line(
            "release.yml",
            release,
            "--test release_library -- --ignored",
        );
    }

    /// Si el instalador de Windows no puede quitar una instalación anterior,
    /// el aviso nombra su carpeta. Dentro de `catch`, `$_` es el error y no la
    /// carpeta: la ruta se guarda antes en `$carpeta`.
    #[test]
    fn the_windows_installer_warns_with_the_folder_it_cannot_remove() {
        let windows = String::from_utf8_lossy(include_bytes!("../../../tools/instalar.ps1"));
        let ps1 = "instalar.ps1";
        let (kept, _) = only_line(ps1, &windows, "$carpeta = $_.FullName");
        let (removed, _) = only_line(ps1, &windows, "Remove-Item -LiteralPath $carpeta -Recurse");
        let (warned, warning) = only_line(ps1, &windows, "Write-Warning");
        assert!(warning.contains("($carpeta)"), "{warning}");
        assert!(kept < removed && removed < warned, "{ps1}");
    }

    /// Una instalación anterior se quita solo si su carpeta tiene su
    /// biblioteca y no es código fuente (sin `Cargo.toml` ni `.git`): un clon
    /// junto a los complementos nunca se borra. La carpeta propia se salta
    /// por su nombre, y en Windows la ruta de los complementos se vuelve
    /// absoluta antes de usarla, así que una ruta relativa no hace que el
    /// instalador borre lo que acaba de instalar.
    #[test]
    fn the_installers_never_remove_a_source_folder_or_their_own() {
        let windows = String::from_utf8_lossy(include_bytes!("../../../tools/instalar.ps1"));
        let ps1 = "instalar.ps1";
        let (absolute, _) = only_line(
            ps1,
            &windows,
            "$complementos = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($complementos)",
        );
        let (named, _) = only_line(
            ps1,
            &windows,
            "$destino = Join-Path $complementos 'cl.steerline'",
        );
        assert!(
            absolute < named,
            "{ps1}: la ruta es absoluta antes de usarla"
        );
        let (listed, listing) = only_line(
            ps1,
            &windows,
            "Get-ChildItem -LiteralPath $complementos -Directory",
        );
        assert!(listing.contains("$_.Name -ne 'cl.steerline'"), "{listing}");
        let (source, check) = only_line(ps1, &windows, "(Join-Path $carpeta 'Cargo.toml')");
        assert!(
            check.contains("(Join-Path $carpeta '.git')") && check.contains("{ return }"),
            "{check}"
        );
        let (library, check) =
            only_line(ps1, &windows, "(Get-ChildItem -LiteralPath $carpeta -File)");
        assert!(
            check.contains("$_.Extension -eq '.dll'") && check.contains("{ return }"),
            "{check}"
        );
        let (removed, _) = only_line(ps1, &windows, "Remove-Item -LiteralPath $carpeta -Recurse");
        assert!(
            listed < source && source < removed && library < removed,
            "{ps1}"
        );

        let unix = include_str!("../../../tools/instalar.sh");
        let sh = "instalar.sh";
        let (own, _) = only_line(
            sh,
            unix,
            "[ \"${carpeta##*/}\" = cl.steerline ] && continue",
        );
        let (source, _) = only_line(
            sh,
            unix,
            "{ [ -e \"$carpeta/Cargo.toml\" ] || [ -e \"$carpeta/.git\" ]; } && continue",
        );
        let (library, _) = only_line(sh, unix, "$con_biblioteca || continue");
        let (removed, _) = only_line(sh, unix, "rm -rf \"$carpeta\"");
        assert!(
            own < removed && source < removed && library < removed,
            "{sh}"
        );
    }

    #[test]
    fn wire_schema_matches_the_supported_host() {
        // OCS 2026.52 escribe este esquema de transporte y rechaza el
        // complemento si no coincide. Cambia junto con los pines de
        // ocs_plugin_api y opencaddocument en Cargo.toml, con la revisión
        // de la biblioteca de dibujo que fija opencaddocument y anota
        // Cargo.lock, y con wire_schema en plugin.toml.
        assert_eq!(
            ocs_plugin_api::version_info::wire_schema(),
            "5a27ddbe4ef52f3a"
        );
    }

    fn scratch_memory(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("steerline-lib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("vehiculo-actual.txt")
    }

    #[test]
    fn the_chosen_vehicle_is_remembered_across_sessions() {
        let memory = scratch_memory("remembered");
        let vehicles = library::builtin();
        let first = Steerline::remembering(Some(memory.clone()));
        first.select(&vehicles, "yutong-e9").unwrap();
        let next = Steerline::remembering(Some(memory.clone()));
        assert_eq!(next.current(), "yutong-e9");
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn library_reopens_in_the_chosen_mode_and_recovers_if_the_equipment_changes() {
        let memory = scratch_memory("remembered-rear-steer");
        let mut vehicles = library::builtin();
        let crane = "ficha-grua-tadano-gr-500exl";
        let selection = format!("{crane}@CONTRAFASE");
        let first = Steerline::remembering(Some(memory.clone()));
        first.select(&vehicles, &selection).unwrap();
        for invalid in [
            "yutong-e9@CONTRAFASE",
            "aashto-wb-19@BOGIE2=-12",
            "aashto-wb-19@BOGIE1=1",
            "aashto-wb-19@BOGIE2=NaN",
        ] {
            assert!(first.select(&vehicles, invalid).is_err());
            assert_eq!(first.current(), selection);
        }
        let next = Steerline::remembering(Some(memory.clone()));
        let active = next.current_vehicle(&vehicles, &[]).unwrap();
        assert_eq!(rear_steering::selection(&active), selection);
        vehicles.iter_mut().find(|v| v.id == crane).unwrap().units[0].rear_steering = None;
        let fixed = next.current_vehicle(&vehicles, &[]).unwrap();
        assert_eq!(rear_steering::selection(&fixed), crane);
        assert_eq!(remember::read(&memory).as_deref(), Some(crane));
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    fn gone_plugin(name: &str) -> (Steerline, std::path::PathBuf) {
        let memory = scratch_memory(name);
        remember::write(&memory, "ya-no-esta").unwrap();
        (Steerline::remembering(Some(memory.clone())), memory)
    }

    #[test]
    fn a_remembered_vehicle_that_is_gone_opens_the_selector_and_never_switches() {
        let (plugin, memory) = gone_plugin("gone");
        let vehicles = library::builtin();
        assert!(plugin.current_vehicle(&vehicles, &[]).is_err());
        assert_eq!(plugin.current(), "ya-no-esta");
        let mut doc = doc::fake::FakeDoc::default();
        let begin = plugin.drive_command(&mut doc, 0, &vehicles, &[]).unwrap();
        assert!(matches!(begin, Begin::Choose(_)));
        assert!(doc.errors.is_empty());
        // El archivo no cambia mientras no se elija otro vehículo.
        assert_eq!(remember::read(&memory).as_deref(), Some("ya-no-esta"));
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn picking_a_vehicle_in_that_selector_starts_the_drive_with_it() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
        let (plugin, memory) = gone_plugin("gone-pick");
        let vehicles = library::builtin();
        let mut doc = doc::fake::FakeDoc::default();
        let mut dialog = plugin
            .drive_command(&mut doc, 0, &vehicles, &[])
            .unwrap()
            .chooser();
        let CommandStep::Dispatch(line) =
            dialog.on_dialog_response(DialogResponse::Submitted(Default::default()))
        else {
            panic!("the selector did not dispatch");
        };
        let id = line.strip_prefix("STLN PICK DRIVE:").unwrap();
        assert!(matches!(commands::parse(&line), Some(Ok(Command::Pick))));
        plugin.select(&vehicles, id).unwrap();
        assert_eq!(plugin.current(), id);
        assert_eq!(remember::read(&memory).as_deref(), Some(id));
        let begin = plugin.drive_command(&mut doc, 0, &vehicles, &[]).unwrap();
        assert!(matches!(begin, Begin::Ready(_)));
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    /// `STLN PICK` sigue con el comando escrito en inglés o en español, sin
    /// distinguir mayúsculas, como las demás líneas de Steerline.
    #[test]
    fn pick_goes_on_with_the_command_in_either_language() {
        let (plugin, memory) = gone_plugin("gone-pick-es");
        let mut host = empty_host();
        let id = library::builtin().remove(0).id;
        assert!(plugin.dispatch(&mut host, &format!("STLN PICK conducir:{id}")));
        assert_eq!(plugin.current(), id);
        let drive = host.started.pop().expect("la conducción");
        assert!(
            drive.prompt().contains("Punto inicial"),
            "{}",
            drive.prompt()
        );
        assert!(plugin.dispatch(&mut host, &format!("STLN PICK seguir:{id}")));
        let follow = host.started.pop().expect("seguir línea");
        assert_eq!(follow.prompt(), "Elija la línea que seguirá el vehículo:");
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn cancelling_that_selector_draws_nothing_and_prints_nothing() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
        let (plugin, memory) = gone_plugin("gone-cancel");
        let vehicles = library::builtin();
        let mut doc = doc::fake::FakeDoc::default();
        let before = doc.doc.entities().count();
        let mut dialog = plugin
            .drive_command(&mut doc, 0, &vehicles, &[])
            .unwrap()
            .chooser();
        let step = dialog.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(step, CommandStep::Cancel));
        assert!(doc.errors.is_empty());
        assert_eq!(doc.doc.entities().count(), before);
        assert_eq!(plugin.current(), "ya-no-esta");
        assert_eq!(remember::read(&memory).as_deref(), Some("ya-no-esta"));
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn first_use_still_drives_with_the_default() {
        let plugin = Steerline::remembering(Some(scratch_memory("first-use")));
        let vehicles = library::builtin();
        let mut doc = doc::fake::FakeDoc::default();
        let begin = plugin.drive_command(&mut doc, 0, &vehicles, &[]).unwrap();
        assert!(matches!(begin, Begin::Ready(_)));
        assert_eq!(plugin.current(), default_vehicle_id());
    }

    #[test]
    fn every_command_that_starts_geometry_opens_the_selector_for_a_gone_vehicle() {
        let (plugin, memory) = gone_plugin("gone-everywhere");
        let vehicles = library::builtin();
        // VEHICLE no: abre su biblioteca de todos modos (ver
        // `a_gone_current_vehicle_opens_the_same_library_once`).
        for then in ["DRIVE", "FOLLOW", "TEMPLATE", "CORNER"] {
            assert!(plugin.choose_first(&vehicles, then).is_some(), "{then}");
        }
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        let begin = plugin.follow_command(&doc, 0, &vehicles, &[]).unwrap();
        assert!(matches!(begin, Begin::Choose(_)));
        for corner in [false, true] {
            let begin = plugin.template_command(&mut doc, 0, corner).unwrap();
            assert!(matches!(begin, Begin::Choose(_)));
        }
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn plantilla_uses_the_current_vehicle() {
        use ocs_plugin_api::dialog::{DialogResponse, DialogValue};
        use ocs_plugin_api::host::InteractiveCommand;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        let mut command = plugin.template_command(&mut doc, 0, false).unwrap().ready();
        let min = library::builtin()
            .into_iter()
            .find(|v| v.id == plugin.current())
            .unwrap()
            .min_front_axle_radius();
        let choice = |index| DialogValue::Choice {
            index,
            text: String::new(),
        };
        command.on_dialog_response(DialogResponse::Submitted(
            [
                ("angle".to_string(), choice(0)),
                ("side".to_string(), choice(0)),
                ("radius".to_string(), DialogValue::Number(min)),
            ]
            .into(),
        ));
        command.on_point([0.0, 0.0, 0.0]);
        let CommandStep::Dispatch(line) = command.on_point([10.0, 0.0, 0.0]) else {
            panic!("debía pedir terminar");
        };
        let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
            panic!("{line}");
        };
        let Change::New(t) = plugin.pending.claim(generation, 0).unwrap() else {
            panic!("nueva");
        };
        assert_eq!(t.vehicle.id, plugin.current());
        assert!(t.template.is_some());
    }

    #[test]
    fn the_plugin_built_by_default_remembers_nothing_on_disk() {
        assert!(Steerline::default().memory.is_none());
    }

    #[test]
    fn library_id_selects_the_current_vehicle() {
        let plugin = Steerline::default();
        let vehicles = library::builtin();
        let default = vehicles.iter().find(|v| v.class == "B2").unwrap();
        assert_eq!(plugin.current(), default.id);
        let other = vehicles.iter().find(|v| v.id != default.id).unwrap();
        plugin.select(&vehicles, &other.id).unwrap();
        assert_eq!(plugin.current(), other.id);
        let error = plugin.select(&vehicles, "no-existe").unwrap_err();
        assert!(error.contains("no-existe"));
        assert_eq!(
            plugin.current(),
            other.id,
            "un id desconocido no cambia el vehículo"
        );
    }

    /// Lo que el motor dice de un archivo rechazado de la carpeta del usuario.
    fn file_error(file: &str, problem: library::FileProblem) -> library::FileError {
        library::FileError {
            file: file.into(),
            problem,
        }
    }

    #[test]
    fn an_unknown_id_message_carries_the_rejected_user_files() {
        use library::{FileProblem, IoProblem, TomlProblem};
        let plain = not_found("No hay un vehículo con id «x».".into(), &[]);
        assert_eq!(plain, "No hay un vehículo con id «x».");
        let rejected: Vec<String> = [
            file_error(
                "a.toml",
                FileProblem::Toml {
                    line: None,
                    what: TomlProblem::MissingField("length".into()),
                },
            ),
            file_error("b.toml", FileProblem::Read(IoProblem::NotUtf8)),
        ]
        .iter()
        .map(engine_text::file_error)
        .collect();
        let message = not_found("No hay un vehículo con id «x».".into(), &rejected);
        assert!(
            message.starts_with("No hay un vehículo con id «x»."),
            "{message}"
        );
        assert!(
            message.contains(
                "a.toml: falta el campo «largo total (length)»; \
                 b.toml: no se pudo leer el archivo (no es texto UTF-8)"
            ),
            "{message}"
        );
    }

    #[test]
    fn a_rejected_user_file_is_reported_in_spanish() {
        use library::{FileProblem, TomlProblem};
        use steerline_engine::VehicleError;
        for (error, plain) in [
            (
                file_error(
                    "propio.toml",
                    FileProblem::Invalid(VehicleError::NotPositive {
                        unit: 1,
                        field: "rear_overhang",
                        value: -1.0,
                    }),
                ),
                "voladizo trasero",
            ),
            (
                file_error(
                    "propio.toml",
                    FileProblem::Toml {
                        line: Some(7),
                        what: TomlProblem::MissingField("rear_overhang".into()),
                    },
                ),
                "«voladizo trasero (rear_overhang)»",
            ),
            (
                file_error(
                    "art.toml",
                    FileProblem::Invalid(VehicleError::TowedFromHitch {
                        unit: 2,
                        value: None,
                    }),
                ),
                "unidad 2",
            ),
        ] {
            let line = rejected(&engine_text::file_error(&error));
            assert!(line.starts_with("Vehículo propio rechazado: "), "{line}");
            assert!(line.contains(plain), "{line}");
            for english in ["unit ", "None", "Some", "missing", "invalid"] {
                assert!(!line.contains(english), "«{english}» en: {line}");
            }
        }
    }

    /// Una conducción de `plugin` en `doc` (pestaña 0), con el inicio en el
    /// origen hacia +X y los puntos `next`, guardada como la deja OCS al
    /// soltarla (Escape o un botón de la cinta).
    fn kept_drive(plugin: &Steerline, doc: &mut doc::fake::FakeDoc, next: &[[f64; 3]]) {
        use ocs_plugin_api::host::InteractiveCommand;
        let vehicle = library::builtin().remove(0);
        let drive = Drive::start(
            doc,
            vehicle,
            DEFAULT_FRAME_EVERY,
            plugin.free(),
            plugin.pending.open(0),
        );
        let mut drive = drive.parked_in(plugin.live.clone());
        for point in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]].iter().chain(next) {
            drive.on_point(*point);
        }
        drop(drive);
    }

    fn here(doc: &doc::fake::FakeDoc) -> DrawingId {
        DrawingId::of(doc)
    }

    #[test]
    fn straight_or_arc_resume_only_the_drive_in_course() {
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        assert!(
            matches!(plugin.take_parked(0, &here(&doc)), Parked::Nothing),
            "sin conducción"
        );
        kept_drive(&plugin, &mut doc, &[]);
        assert!(
            matches!(plugin.take_parked(3, &here(&doc)), Parked::Nothing),
            "en otra pestaña no"
        );
        assert!(matches!(
            plugin.take_parked(0, &here(&doc)),
            Parked::Here(_)
        ));
        assert!(
            matches!(plugin.take_parked(0, &here(&doc)), Parked::Nothing),
            "se retoma una sola vez"
        );
        // Otro comando de Steerline empezó entretanto: ya no se retoma.
        kept_drive(&plugin, &mut doc, &[]);
        let _edit = plugin.pending.open(0);
        assert!(matches!(
            plugin.take_parked(0, &here(&doc)),
            Parked::Nothing
        ));
    }

    /// `STLN FOLLOW` dibuja otra trayectoria: una conducción cancelada ya no se
    /// retoma después.
    #[test]
    fn following_a_line_discards_the_kept_drive() {
        use ocs_plugin_api::host::InteractiveCommand;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        kept_drive(&plugin, &mut doc, &[]);
        let begun = plugin.follow_command(&doc, 0, &library::builtin(), &[]);
        let Ok(Begin::Ready(command)) = begun else {
            panic!("no pide la línea");
        };
        assert_eq!(command.prompt(), "Elija la línea que seguirá el vehículo:");
        assert!(matches!(
            plugin.take_parked(0, &here(&doc)),
            Parked::Nothing
        ));
    }

    #[test]
    fn perfil_discards_the_kept_drive_and_needs_a_trajectory() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        let error = plugin.profile_command(&mut doc, 0).err().unwrap();
        assert_eq!(error, "El dibujo no tiene trayectorias de Steerline.");
        drawn_trajectory(&mut doc);
        kept_drive(&plugin, &mut doc, &[]);
        let mut c = plugin.profile_command(&mut doc, 0).unwrap();
        assert!(c.modal_dialog().is_some());
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        drop(c);
        refused(
            &plugin,
            &mut doc,
            &no_drive(),
            "Escape en el cuadro Perfil de velocidad",
        );
    }

    #[test]
    fn simular_discards_the_kept_drive_whether_escaped_in_the_dialog_or_the_pick() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        let t = drawn_trajectory(&mut doc);
        kept_drive(&plugin, &mut doc, &[]);
        // Escape al elegir la trayectoria.
        let mut c = plugin.simulate_command(&mut doc, 0, None).unwrap();
        assert!(c.modal_dialog().is_none());
        assert!(c.needs_object_pick());
        assert!(matches!(c.on_enter(), CommandStep::Cancel));
        drop(c);
        refused(
            &plugin,
            &mut doc,
            &no_drive(),
            "Escape al elegir qué simular",
        );
        // Escape en el cuadro de la trayectoria elegida.
        kept_drive(&plugin, &mut doc, &[]);
        let mut c = plugin.simulate_command(&mut doc, 0, Some(&t.id)).unwrap();
        assert!(c.modal_dialog().is_some());
        assert!(matches!(
            c.on_dialog_response(DialogResponse::Cancelled),
            CommandStep::Cancel
        ));
        drop(c);
        refused(
            &plugin,
            &mut doc,
            &no_drive(),
            "Escape en el cuadro Simular",
        );
    }

    /// Un anfitrión de prueba: el dibujo en memoria detrás de `HostApi`, con
    /// los comandos interactivos que se empiezan y lo que se escribe en la
    /// línea de comandos, para pasar por `dispatch` como OCS.
    struct FakeHost {
        fake: doc::fake::FakeDoc,
        started: Vec<Box<dyn ocs_plugin_api::host::InteractiveCommand>>,
        output: Vec<String>,
    }

    impl HostApi for FakeHost {
        fn tab_index(&self) -> usize {
            0
        }
        fn document(&self) -> &codec::Document {
            &self.fake.doc
        }
        fn document_mut(&mut self) -> &mut codec::Document {
            &mut self.fake.doc
        }
        fn add_entity(&mut self, entity: codec::EntityType) -> codec::Handle {
            Doc::add_entities(&mut self.fake, vec![entity])[0]
        }
        fn bump_geometry(&mut self) {}
        fn read_record(
            &self,
            _handle: codec::Handle,
            _app_name: &str,
        ) -> Option<&codec::xdata::ExtendedDataRecord> {
            unreachable!("Steerline lee la XDATA de la entidad")
        }
        fn write_record(
            &mut self,
            handle: codec::Handle,
            record: codec::xdata::ExtendedDataRecord,
        ) -> bool {
            Doc::write_record(&mut self.fake, handle, record)
        }
        fn remove_record(&mut self, _handle: codec::Handle, _app_name: &str) -> bool {
            unreachable!("Steerline no quita XDATA")
        }
        fn push_undo(&mut self, _label: &str) {
            unreachable!("Steerline agrupa sus cambios")
        }
        fn begin_undo_group(&mut self, label: &str) {
            Doc::begin_undo_group(&mut self.fake, label);
        }
        fn end_undo_group(&mut self) {
            Doc::end_undo_group(&mut self.fake);
        }
        fn set_dirty(&mut self) {
            Doc::mark_modified(&mut self.fake);
        }
        fn push_info(&mut self, _msg: &str) {}
        fn push_output(&mut self, msg: &str) {
            self.output.push(msg.to_string());
        }
        fn push_error(&mut self, msg: &str) {
            Doc::push_error(&mut self.fake, msg);
        }
        fn start_interactive(
            &mut self,
            command: Box<dyn ocs_plugin_api::host::InteractiveCommand>,
        ) {
            self.started.push(command);
        }
        fn plugin_state_any(&self, _plugin_id: &str) -> Option<&(dyn std::any::Any + Send + Sync)> {
            None
        }
        fn plugin_state_any_mut(
            &mut self,
            _plugin_id: &str,
        ) -> Option<&mut (dyn std::any::Any + Send + Sync)> {
            None
        }
        fn ensure_plugin_state_any(
            &mut self,
            _plugin_id: &'static str,
            _init: &mut dyn FnMut() -> Box<dyn std::any::Any + Send + Sync>,
        ) -> Option<&mut (dyn std::any::Any + Send + Sync)> {
            None
        }
        fn document_reader(&self) -> Box<dyn ocs_plugin_api::host::DocumentReader + '_> {
            Box::new(ocs_plugin_api::host::CadDocumentReader(&self.fake.doc))
        }
        fn add_layer(
            &mut self,
            config: ocs_plugin_api::host::LayerConfig,
        ) -> Option<codec::Handle> {
            Doc::add_layer(&mut self.fake, config);
            None
        }
        fn selection(&self) -> Vec<codec::Handle> {
            Doc::selection(&self.fake)
        }
        fn set_selection(&mut self, handles: &[codec::Handle]) -> Result<(), String> {
            self.fake.selected = handles.to_vec();
            Ok(())
        }
        fn create_xrecord(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<codec::objects::XRecordEntry>,
        ) -> Result<codec::Handle, String> {
            store::XRecordStore::create(&mut self.fake, path, name, entries)
                .map(|()| codec::Handle::NULL)
        }
        fn read_xrecord(
            &self,
            path: &[&str],
            name: &str,
        ) -> Result<Vec<codec::objects::XRecordEntry>, String> {
            store::XRecordStore::read(&self.fake, path, name)
        }
        fn update_xrecord(
            &mut self,
            path: &[&str],
            name: &str,
            entries: Vec<codec::objects::XRecordEntry>,
        ) -> Result<codec::Handle, String> {
            store::XRecordStore::update(&mut self.fake, path, name, entries)
                .map(|()| codec::Handle::NULL)
        }
        fn list_xrecords(&self, path: &[&str]) -> Result<Vec<String>, String> {
            store::XRecordStore::list(&self.fake, path)
        }
    }

    /// Lo que envía OCS al aceptar `def` sin tocar nada.
    pub(crate) fn as_shown(
        def: &ocs_plugin_api::dialog::DialogDef,
    ) -> std::collections::HashMap<String, ocs_plugin_api::dialog::DialogValue> {
        use ocs_plugin_api::dialog::{DialogControl, DialogValue};
        let mut out = std::collections::HashMap::new();
        for c in def.rows.iter().flat_map(|r| &r.controls) {
            let (id, value) = match c {
                DialogControl::Number { id, default, .. } => (id, DialogValue::Number(*default)),
                DialogControl::Text { id, default, .. } => (id, DialogValue::Text(default.clone())),
                DialogControl::Checkbox { id, default, .. } => (id, DialogValue::Bool(*default)),
                DialogControl::Choice {
                    id,
                    options,
                    default_index,
                    ..
                } => (
                    id,
                    DialogValue::Choice {
                        index: *default_index,
                        text: options[*default_index].clone(),
                    },
                ),
                DialogControl::ListBox {
                    id,
                    options,
                    default_selected,
                    multi_select: true,
                    ..
                } => (
                    id,
                    DialogValue::MultiChoice {
                        indices: default_selected.clone(),
                        texts: default_selected
                            .iter()
                            .map(|&k| options[k].clone())
                            .collect(),
                    },
                ),
                _ => continue,
            };
            out.insert(id.clone(), value);
        }
        out
    }

    /// «Simular» de punta a punta por `dispatch`, como lo corre OCS: la
    /// trayectoria elegida termina el comando con `STLN SIMULATE <id>`;
    /// esa línea abre el cuadro de esa trayectoria, con el tiempo de tope a
    /// tope de su vehículo en la lista, y al aceptarlo `STLN FINISH
    /// <n>` la simula.
    #[test]
    fn simular_goes_through_dispatch_from_the_pick_to_the_simulation() {
        use ocs_plugin_api::dialog::{DialogControl, DialogResponse};
        use ocs_plugin_api::host::CommandStep;
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        // La norma del dibujo es la de la simulación.
        standard::save(&mut host.fake, Standard::Aashto).unwrap();
        let mut t = store::Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: library::builtin()
                .into_iter()
                .find(|v| v.id == "ficha-dumper-cat-745")
                .unwrap(),
            meters_per_unit: 1.0,
            start: steerline_engine::path::Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: Vec::new(),
            steering: Vec::new(),
            nodes: Vec::new(),
            frame_every: DEFAULT_FRAME_EVERY,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        };
        t.set_steps(vec![(
            steerline_engine::path::Click { x: 40.0, y: 0.0 },
            steerline_engine::free::Steering::Geometric { radius: None },
        )]);
        let t = edit::apply(&mut host.fake, Change::New(t))
            .unwrap()
            .unwrap();

        assert!(plugin.dispatch(&mut host, "STLN SIMULATE"));
        let mut asking = host.started.pop().expect("pide la trayectoria");
        assert!(asking.needs_object_pick() && asking.modal_dialog().is_none());
        let step = asking.on_object_pick(codec::Handle::new(t.entities[0]), [0.0; 3]);
        let CommandStep::Dispatch(line) = step else {
            panic!("se esperaba SIMULATE <id>: {step:?}");
        };

        assert!(plugin.dispatch(&mut host, &line), "{line}");
        let mut dialog = host.started.pop().expect("abre el cuadro");
        let def = dialog.modal_dialog().expect("el cuadro de la trayectoria");
        let listed = def
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Choice { id, options, .. } if id == lock_to_lock_choice::BASIS => {
                    Some(options.clone())
                }
                _ => None,
            })
            .expect("la lista de la fuente");
        assert_eq!(listed, ["Norma: 6 s", "Vehículo: 4,8 s", "Otro"]);
        let step = dialog.on_dialog_response(DialogResponse::Submitted(as_shown(&def)));
        let CommandStep::Dispatch(finish) = step else {
            panic!("se esperaba FINISH: {step:?}");
        };

        assert!(plugin.dispatch(&mut host, &finish), "{finish}");
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
        assert!(host.started.is_empty());
        let simulated = store::load(&host.fake, &t.id).unwrap();
        assert_eq!(
            simulated.simulation,
            Some(FreeSteer {
                standard: Standard::Aashto,
                ..FreeSteer::default()
            })
        );
    }

    /// Una trayectoria de un tramo recto, dibujada en `doc`.
    fn drawn_trajectory(doc: &mut doc::fake::FakeDoc) -> store::Trajectory {
        let mut t = store::Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: steerline_engine::path::Pose {
                x: 0.0,
                y: 50.0,
                heading: 0.0,
            },
            clicks: Vec::new(),
            steering: Vec::new(),
            nodes: Vec::new(),
            frame_every: DEFAULT_FRAME_EVERY,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        };
        t.set_steps(vec![(
            steerline_engine::path::Click { x: 30.0, y: 50.0 },
            steerline_engine::free::Steering::Geometric { radius: None },
        )]);
        edit::apply(doc, Change::New(t)).unwrap().unwrap()
    }

    /// Un anfitrión de prueba con el dibujo vacío.
    fn empty_host() -> FakeHost {
        FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        }
    }

    /// La línea que envía la pregunta «Acción» de `STLN` al responder
    /// `word`.
    fn answered(plugin: &Steerline, host: &mut FakeHost, word: &str) -> String {
        assert!(plugin.dispatch(host, "STLN"));
        let mut prompt = host.started.pop().expect("la pregunta «Acción»");
        match prompt.on_text_input(word) {
            CommandStep::Dispatch(line) => line,
            step => panic!("«{word}» no envió una línea: {step:?}"),
        }
    }

    /// Con una trayectoria seleccionada, la acción que se responde en
    /// «Acción» la usa, como `>STLN SIMULATE` escrito en una línea: OCS
    /// vacía la selección antes de correr la línea que envía un comando de
    /// complemento (`handle_script`), y Steerline la vuelve a poner.
    #[test]
    fn the_action_prompt_keeps_the_selection_for_its_command() {
        let plugin = Steerline::default();
        let mut host = empty_host();
        let t = drawn_trajectory(&mut host.fake);
        let selected = vec![codec::Handle::new(t.entities[0])];
        host.fake.selected = selected.clone();

        let line = answered(&plugin, &mut host, "SIMULATE");
        // Lo que hace OCS antes de correr la línea.
        host.fake.selected.clear();
        assert!(plugin.dispatch(&mut host, &line), "{line}");
        let simulate = host.started.pop().expect("Simular");
        assert!(simulate.modal_dialog().is_some(), "el cuadro de la elegida");
        assert!(!simulate.needs_object_pick());
        assert_eq!(host.fake.selected, selected);
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
    }

    /// Las vistas laterales de la biblioteca no se preparan al cargarse el
    /// complemento ni con los demás comandos, sino al abrir su cuadro.
    #[test]
    fn the_side_views_wait_for_the_library_to_open() {
        let plugin = Steerline {
            views: LibraryViews::waiting(),
            ..Steerline::default()
        };
        let mut host = empty_host();
        for line in ["STLN COMMANDS", "STLN LIBRARY aashto-p"] {
            assert!(plugin.dispatch(&mut host, line), "{line}");
            assert!(!plugin.views.started(), "{line}");
        }
        host.started.clear();
        assert!(plugin.dispatch(&mut host, "STLN LIBRARY"));
        assert!(host.started.pop().is_some(), "el cuadro de la biblioteca");
        assert!(plugin.views.started());
    }

    /// La selección guardada al escribir `STLN` es solo para la línea que
    /// envía la pregunta, y una vez: Escape en la pregunta no la deja
    /// guardada, otra línea de Steerline la descarta y una selección que ya
    /// está no se cambia.
    #[test]
    fn the_kept_selection_is_only_for_the_line_the_prompt_sends() {
        let plugin = Steerline::default();
        let mut host = empty_host();
        let t = drawn_trajectory(&mut host.fake);
        let other = drawn_trajectory(&mut host.fake);
        let selected = vec![codec::Handle::new(t.entities[0])];

        host.fake.selected = selected.clone();
        assert!(plugin.dispatch(&mut host, "STLN"));
        drop(host.started.pop().expect("la pregunta «Acción»"));
        host.fake.selected.clear();
        assert!(plugin.dispatch(&mut host, "STLN SIMULATE"));
        assert!(host.started.pop().expect("Simular").needs_object_pick());
        assert!(host.fake.selected.is_empty(), "Escape no guarda nada");

        host.fake.selected = selected.clone();
        let line = answered(&plugin, &mut host, "SIMULATE");
        host.fake.selected.clear();
        assert!(plugin.dispatch(&mut host, "STLN COMMANDS"));
        host.started.clear();
        assert!(plugin.dispatch(&mut host, &line), "{line}");
        assert!(host.started.pop().expect("Simular").needs_object_pick());
        assert!(host.fake.selected.is_empty(), "otra línea la descarta");

        host.fake.selected = selected.clone();
        let line = answered(&plugin, &mut host, "SIMULATE");
        let now = vec![codec::Handle::new(other.entities[0])];
        host.fake.selected = now.clone();
        assert!(plugin.dispatch(&mut host, &line), "{line}");
        assert_eq!(host.fake.selected, now);
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
    }

    /// Una tabla de fricción lateral que esta versión no conoce, guardada en
    /// el dibujo por una más nueva, no se cambia en silencio por la
    /// predeterminada: «Simular», sin id o con el de una trayectoria, y
    /// «Perfil» dan el error, no empiezan y no tocan el dibujo.
    #[test]
    fn simular_and_perfil_refuse_a_table_saved_by_a_newer_steerline() {
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        let t = drawn_trajectory(&mut host.fake);
        standard::save_text(&mut host.fake, r#"{"version":1,"standard":"otra"}"#);
        host.fake.modified = false;
        let newer =
            "La tabla de fricción lateral del dibujo se guardó con una versión más nueva de Steerline.";
        for line in [
            "STLN SIMULATE".to_string(),
            format!("STLN SIMULATE {}", t.id),
            "STLN PROFILE".to_string(),
        ] {
            assert!(plugin.dispatch(&mut host, &line), "{line}");
            assert_eq!(host.fake.errors, [newer], "{line}");
            assert!(host.started.is_empty(), "{line}");
            host.fake.errors.clear();
        }
        assert!(!host.fake.modified);
        assert_eq!(standard::load(&host.fake), Err(standard::Unreadable::Newer));
    }

    /// La antigua ayuda (`STEERLINE AYUDA`) no tiene comando: `STLN AYUDA` da
    /// el error de un comando desconocido; no lista nada, no abre nada ni
    /// escribe en el dibujo.
    #[test]
    fn ayuda_is_an_unknown_command_through_dispatch() {
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        assert!(plugin.dispatch(&mut host, "STLN AYUDA"));
        assert_eq!(host.fake.errors, ["Comando desconocido: STLN AYUDA."]);
        assert!(host.output.is_empty(), "{:?}", host.output);
        assert!(host.started.is_empty());
        assert!(!host.fake.modified);
    }

    /// La norma elegida en Configuración queda como predeterminada cuando
    /// `STLN FINISH` la guarda en el dibujo, no antes; otro dibujo sin
    /// norma abre Configuración con ella.
    #[test]
    fn a_standard_chosen_in_configuracion_becomes_the_default_once_saved() {
        use ocs_plugin_api::dialog::{DialogControl, DialogResponse, DialogValue};
        use ocs_plugin_api::host::{CommandStep, InteractiveCommand};
        let memory = scratch_memory("chosen-standard");
        let plugin = Steerline::remembering(Some(memory.clone()));
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        assert!(plugin.dispatch(&mut host, "STLN SETTINGS"));
        let mut dialog = host.started.pop().expect("abre el cuadro");
        let mut values = as_shown(&dialog.modal_dialog().unwrap());
        values.insert(
            settings_command::STANDARD.to_string(),
            DialogValue::Choice {
                index: 2,
                text: String::new(),
            },
        );
        let step = dialog.on_dialog_response(DialogResponse::Submitted(values));
        let CommandStep::Dispatch(finish) = step else {
            panic!("se esperaba FINISH: {step:?}");
        };
        assert_eq!(
            plugin.default_standard(),
            Standard::Mop,
            "todavía no se guardó"
        );
        assert!(plugin.dispatch(&mut host, &finish), "{finish}");
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
        assert_eq!(standard::load(&host.fake), Ok(Some(Standard::Es31Ic)));
        assert_eq!(plugin.default_standard(), Standard::Es31Ic);
        let other = doc::fake::FakeDoc::with_insunits(6);
        let def = plugin.settings_command(&other, 0).modal_dialog().unwrap();
        let shown = def
            .rows
            .iter()
            .flat_map(|r| &r.controls)
            .find_map(|c| match c {
                DialogControl::Choice {
                    id, default_index, ..
                } if id == settings_command::STANDARD => Some(default_index.to_owned()),
                _ => None,
            });
        assert_eq!(shown, Some(2));
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    /// La norma predeterminada se recuerda junto al vehículo actual; sin
    /// archivo, es MOP.
    #[test]
    fn the_default_standard_is_remembered_next_to_the_vehicle() {
        assert_eq!(Steerline::default().standard_file(), None);
        assert_eq!(Steerline::default().default_standard(), Standard::Mop);
        let memory = scratch_memory("standard");
        let plugin = Steerline::remembering(Some(memory.clone()));
        let file = plugin.standard_file().unwrap();
        assert_eq!(file, memory.with_file_name("norma.txt"));
        assert_eq!(plugin.default_standard(), Standard::Mop);
        standard::write_default(&file, Standard::Es31Ic).unwrap();
        assert_eq!(plugin.default_standard(), Standard::Es31Ic);
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    /// TEMPLATE and CORNER open the mailbox, so they discard a kept drive
    /// (as the user guide lists); STEERING does not.
    #[test]
    fn template_and_corner_discard_the_kept_drive_and_steering_does_not() {
        for corner in [false, true] {
            let plugin = Steerline::default();
            let mut doc = doc::fake::FakeDoc::with_insunits(6);
            kept_drive(&plugin, &mut doc, &[]);
            let volante = plugin.steering_command(&doc, 0).unwrap();
            drop(volante);
            assert!(
                plugin.parked_min_radius(0, &here(&doc)).is_some(),
                "STEERING keeps it"
            );
            let template = plugin
                .template_command(&mut doc, 0, corner)
                .unwrap()
                .ready();
            drop(template);
            refused(&plugin, &mut doc, &no_drive(), &format!("corner {corner}"));
        }
    }

    /// El botón «Comandos» (`STLN COMMANDS`) abre el cuadro con la lista de
    /// los comandos, solo texto. Pulsado en medio de una conducción (que OCS
    /// deja guardada para atender el botón), cerrarlo, con su botón o con
    /// Escape, la retoma como el cuadro Volante: con `STLN RESUME`, sin abrir
    /// antes el buzón ni escribir nada.
    #[test]
    fn comandos_shows_the_list_and_resumes_the_drive_on_close() {
        use ocs_plugin_api::dialog::DialogResponse;
        for close in [
            DialogResponse::Submitted(Default::default()),
            DialogResponse::Cancelled,
        ] {
            let plugin = Steerline::default();
            let mut host = FakeHost {
                fake: doc::fake::FakeDoc::with_insunits(6),
                started: Vec::new(),
                output: Vec::new(),
            };
            kept_drive(&plugin, &mut host.fake, &[]);
            assert!(plugin.dispatch(&mut host, "STLN COMMANDS"));
            assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
            let mut dialog = host.started.pop().expect("abre el cuadro");
            let def = dialog.modal_dialog().expect("el cuadro");
            assert_eq!(def.title, "Comandos de Steerline");
            assert!(
                def.rows
                    .iter()
                    .flat_map(|row| &row.controls)
                    .all(|control| control.id().is_none()),
                "solo texto"
            );
            let step = dialog.on_dialog_response(close);
            let CommandStep::Dispatch(line) = step else {
                panic!("se esperaba retomar: {step:?}");
            };
            assert_eq!(line, steering::RESUME);
            assert!(dialog.modal_dialog().is_none(), "se cierra");
            drop(dialog);
            assert!(plugin.pending.is_empty(), "no abrió el buzón");
            assert!(plugin.dispatch(&mut host, &line), "{line}");
            assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
            assert!(host.started.pop().is_some(), "la conducción sigue");
            assert!(!host.fake.modified);
        }
    }

    /// Sin una conducción que retomar, la lista se cierra sin más.
    #[test]
    fn comandos_without_a_drive_just_closes() {
        use ocs_plugin_api::dialog::DialogResponse;
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        assert!(plugin.dispatch(&mut host, "STLN COMMANDS"));
        let mut dialog = host.started.pop().expect("abre el cuadro");
        let step = dialog.on_dialog_response(DialogResponse::Submitted(Default::default()));
        assert!(matches!(step, CommandStep::Done), "{step:?}");
        assert!(plugin.dispatch(&mut host, "STLN COMMANDS"));
        let mut dialog = host.started.pop().expect("abre el cuadro");
        let step = dialog.on_dialog_response(DialogResponse::Cancelled);
        assert!(matches!(step, CommandStep::Cancel), "{step:?}");
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
        assert!(!host.fake.modified);
    }

    /// SETTINGS (y STYLE) cancelado, o aceptado como se abrió, no abre
    /// el buzón: la conducción guardada sigue como estaba y Recto la retoma.
    #[test]
    fn configuracion_cancelled_or_accepted_unchanged_keeps_the_kept_drive() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::InteractiveCommand;
        for accepted in [false, true] {
            let plugin = Steerline::default();
            let mut doc = doc::fake::FakeDoc::with_insunits(6);
            kept_drive(&plugin, &mut doc, &[]);
            let mut command = plugin.settings_command(&doc, 0);
            let def = command.modal_dialog().expect("el cuadro");
            let step = if accepted {
                command.on_dialog_response(DialogResponse::Submitted(as_shown(&def)))
            } else {
                command.on_dialog_response(DialogResponse::Cancelled)
            };
            match (accepted, &step) {
                (true, CommandStep::Done) | (false, CommandStep::Cancel) => {}
                _ => panic!("aceptado {accepted}: {step:?}"),
            }
            drop(command);
            assert!(plugin.pending.is_empty(), "aceptado {accepted}");
            let resumed = plugin.resume_parked(&mut doc, 0, Some(Mode::Straight));
            assert!(resumed.is_some(), "aceptado {accepted}: {:?}", doc.errors);
            assert!(!doc.modified, "aceptado {accepted}");
        }
    }

    /// Aceptado con algún cambio (aquí, las unidades), SETTINGS abre el
    /// buzón para guardarlo y descarta la conducción guardada, como los demás
    /// comandos que escriben en el dibujo: la siguiente empieza con la unidad
    /// nueva.
    #[test]
    fn configuracion_accepted_with_a_change_discards_the_kept_drive() {
        use ocs_plugin_api::dialog::{DialogResponse, DialogValue};
        use ocs_plugin_api::host::InteractiveCommand;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        kept_drive(&plugin, &mut doc, &[]);
        let mut command = plugin.settings_command(&doc, 0);
        let mut values = as_shown(&command.modal_dialog().unwrap());
        values.insert(
            settings_command::UNITS.to_string(),
            DialogValue::Choice {
                index: 1,
                text: String::new(),
            },
        );
        let step = command.on_dialog_response(DialogResponse::Submitted(values));
        assert!(matches!(step, CommandStep::Dispatch(_)), "{step:?}");
        drop(command);
        refused(&plugin, &mut doc, &no_drive(), "SETTINGS con un cambio");
    }

    #[test]
    fn modelos_3d_discards_the_kept_drive() {
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        // A drawn trajectory to pick, then a kept drive.
        let mut t = store::Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: steerline_engine::path::Pose {
                x: 0.0,
                y: 50.0,
                heading: 0.0,
            },
            clicks: Vec::new(),
            steering: Vec::new(),
            nodes: Vec::new(),
            frame_every: DEFAULT_FRAME_EVERY,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        };
        t.set_steps(vec![(
            steerline_engine::path::Click { x: 30.0, y: 50.0 },
            steerline_engine::free::Steering::Geometric { radius: None },
        )]);
        edit::apply(&mut doc, Change::New(t)).unwrap();
        kept_drive(&plugin, &mut doc, &[]);
        let command = plugin.model_command(&mut doc, 0).unwrap();
        drop(command);
        refused(&plugin, &mut doc, &no_drive(), "STLN 3D");
    }

    /// Lo que ve el usuario al pulsar Recto en `doc` (pestaña 0) sin otra
    /// conducción que retomar: nada se retoma, se le dice por qué y no queda
    /// nada guardado.
    fn refused(plugin: &Steerline, doc: &mut doc::fake::FakeDoc, why: &str, case: &str) {
        assert!(
            plugin.resume_parked(doc, 0, Some(Mode::Straight)).is_none(),
            "{case}: se retomó"
        );
        assert_eq!(doc.errors.last().map(String::as_str), Some(why), "{case}");
        assert!(
            plugin.live.lock().unwrap().is_none(),
            "{case}: la conducción quedó guardada"
        );
    }

    #[test]
    fn a_kept_drive_is_not_resumed_into_another_drawing_opened_in_the_same_tab() {
        // STLN DRIVE, puntos, Escape; OPEN de otro dibujo en la misma pestaña
        // (vacía y sin guardar, así que OCS la reusa con el mismo id); Recto.
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        kept_drive(&plugin, &mut doc, &[[30.0, 6.0, 0.0]]);
        doc.open_in_this_tab("C:/planos/otro.dwg", 6);
        refused(&plugin, &mut doc, &other_drawing(), "otro archivo");
        assert!(
            other_drawing().contains("otro dibujo"),
            "{}",
            other_drawing()
        );
        // Ya no queda nada: Recto otra vez da el error de siempre.
        refused(&plugin, &mut doc, &no_drive(), "después de descartarla");
        assert!(plugin.pending.is_empty(), "nada que escribir");
        assert_eq!(doc.doc.entities().count(), 0);
    }

    #[test]
    fn a_kept_drive_is_not_resumed_when_the_drawing_changed_file_units_or_header() {
        type Change = fn(&mut doc::fake::FakeDoc);
        let changes: [(&str, Change); 4] = [
            ("archivo", |d| d.path = Some("C:/planos/b.dwg".into())),
            ("INSUNITS", |d| d.doc.header.insertion_units = 4),
            ("huella", |d| d.doc.header.fingerprint_guid = "{B}".into()),
            ("creación", |d| {
                d.doc.header.create_date_julian = 2_460_001.0
            }),
        ];
        for (case, change) in changes {
            let plugin = Steerline::default();
            let mut doc = doc::fake::FakeDoc::with_insunits(6);
            doc.path = Some("C:/planos/a.dwg".into());
            kept_drive(&plugin, &mut doc, &[[30.0, 6.0, 0.0]]);
            change(&mut doc);
            refused(&plugin, &mut doc, &other_drawing(), case);
        }
    }

    #[test]
    fn choosing_a_vehicle_frames_or_a_custom_vehicle_discards_the_kept_drive() {
        let other = library::builtin().remove(1).id;
        type Action = Box<dyn Fn(&Steerline)>;
        let actions: [(&str, Action); 2] = [
            (
                "LIBRARY <id>",
                Box::new(move |p| {
                    p.select(&library::builtin(), &other).unwrap();
                }),
            ),
            (
                "CUSTOM",
                Box::new(|p| {
                    p.custom_command(None).unwrap();
                }),
            ),
        ];
        for (case, action) in actions {
            let plugin = Steerline::default();
            let mut doc = doc::fake::FakeDoc::with_insunits(6);
            kept_drive(&plugin, &mut doc, &[[30.0, 6.0, 0.0]]);
            action(&plugin);
            refused(&plugin, &mut doc, &no_drive(), case);
        }
    }

    /// `STLN` solo empieza la pregunta «Acción», sin errores.
    #[test]
    fn stln_alone_starts_the_action_prompt() {
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        assert!(plugin.dispatch(&mut host, "STLN"));
        let prompt = host.started.pop().expect("la pregunta");
        assert_eq!(prompt.prompt(), "Acción <DRIVE>:");
        assert!(host.started.is_empty());
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
    }

    /// `STLN DRIVE x,y,z`, la línea de un clic en «Acción», empieza la
    /// conducción con ese punto como inicial: ya pregunta la dirección, y la
    /// trayectoria parte de él.
    #[test]
    fn stln_drive_with_a_point_starts_driving_from_it() {
        let plugin = Steerline::default();
        let mut host = empty_host();
        assert!(plugin.dispatch(&mut host, "STLN DRIVE 10,20,0"));
        let mut drive = host.started.pop().expect("la conducción");
        assert!(drive.modal_dialog().is_none());
        assert!(drive.prompt().contains("Dirección"), "{}", drive.prompt());
        assert!(host.started.is_empty());
        drive.on_point([20.0, 20.0, 0.0]);
        drive.on_point([40.0, 20.0, 0.0]);
        let CommandStep::Dispatch(finish) = drive.on_enter() else {
            panic!("se esperaba FINISH");
        };
        assert!(plugin.dispatch(&mut host, &finish), "{finish}");
        let ids = store::ids(&host.fake);
        let [id] = ids.as_slice() else {
            panic!("una trayectoria: {ids:?}");
        };
        let start = store::load(&host.fake, id).unwrap().start;
        assert_eq!((start.x, start.y, start.heading), (10.0, 20.0, 0.0));
        assert!(host.fake.errors.is_empty(), "{:?}", host.fake.errors);
    }

    /// Un punto que no se lee es un error, y no empieza nada.
    #[test]
    fn stln_drive_with_a_bad_point_is_an_error() {
        let plugin = Steerline::default();
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        assert!(plugin.dispatch(&mut host, "STLN DRIVE abc"));
        assert!(host.started.is_empty());
        assert_eq!(host.fake.errors, ["Sobra «abc»."]);
    }

    /// Con el vehículo actual fuera de la biblioteca, el punto se descarta:
    /// se abre el selector, como con `STLN DRIVE`, y el vehículo no cambia.
    #[test]
    fn stln_drive_with_a_point_and_a_missing_vehicle_opens_the_selector() {
        let (plugin, memory) = gone_plugin("gone-point");
        for line in ["STLN DRIVE 10,20,0", "STLN DRIVE"] {
            let mut host = FakeHost {
                fake: doc::fake::FakeDoc::with_insunits(6),
                started: Vec::new(),
                output: Vec::new(),
            };
            assert!(plugin.dispatch(&mut host, line), "{line}");
            let selector = host.started.pop().unwrap_or_else(|| panic!("{line}"));
            assert!(selector.modal_dialog().is_some(), "{line}");
            assert!(host.started.is_empty(), "{line}");
        }
        assert_eq!(plugin.current(), "ya-no-esta");
        let _ = std::fs::remove_dir_all(memory.parent().unwrap());
    }

    #[test]
    fn the_guide_names_the_internal_commands() {
        let guide = include_str!("../../../docs/guia.md");
        for internal in [commands::FINISH, steering::RESUME] {
            assert!(
                guide.contains(&format!("comando interno, `{internal}")),
                "{internal}"
            );
        }
    }

    /// El cuadro Volante de `plugin` en `doc` (pestaña 0), aceptado con el
    /// radio `radius`; devuelve la línea que despacha.
    fn accept_steering(
        plugin: &Steerline,
        doc: &mut doc::fake::FakeDoc,
        radius: f64,
    ) -> CommandStep {
        use ocs_plugin_api::dialog::{DialogResponse, DialogValue};
        use ocs_plugin_api::host::InteractiveCommand;
        let mut dialog = plugin.steering_command(doc, 0).unwrap();
        assert!(dialog.modal_dialog().is_some());
        dialog.on_dialog_response(DialogResponse::Submitted(
            [("radius".to_string(), DialogValue::Number(radius))]
                .into_iter()
                .collect(),
        ))
    }

    /// Lo que queda al terminar `drive` con Enter: la trayectoria.
    fn finished(plugin: &Steerline, drive: &mut Drive) -> store::Trajectory {
        use ocs_plugin_api::host::InteractiveCommand;
        match drive.on_enter() {
            CommandStep::Dispatch(line) => match commands::parse(&line) {
                Some(Ok(Command::Finish(generation))) => {
                    match plugin.pending.claim(generation, 0).unwrap() {
                        Change::New(t) => t,
                        other => panic!("{other:?}"),
                    }
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn volante_resumes_the_parked_drive_with_the_new_settings() {
        use ocs_plugin_api::host::InteractiveCommand;
        use steerline_engine::free::Steering;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        kept_drive(&plugin, &mut doc, &[[30.0, 6.0, 0.0]]);
        let step = accept_steering(&plugin, &mut doc, 20.0);
        assert!(
            matches!(&step, CommandStep::Dispatch(line) if line == "STLN RESUME"),
            "{step:?}"
        );
        assert_eq!(plugin.free().radius, Some(20.0));
        let mut drive = plugin
            .resume_parked(&mut doc, 0, None)
            .expect("se retoma la conducción");
        drive.on_point([60.0, 6.0, 0.0]);
        let t = finished(&plugin, &mut drive);
        assert_eq!(t.clicks.len(), 2, "el mismo clic y el nuevo");
        assert_eq!(t.steering[0], Steering::Waypoint { radius: None });
        assert_eq!(t.steering[1], Steering::Waypoint { radius: Some(20.0) });
    }

    #[test]
    fn volante_resumes_in_the_mode_the_drive_had() {
        use ocs_plugin_api::host::InteractiveCommand;
        use steerline_engine::free::Steering;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        kept_drive(&plugin, &mut doc, &[]);
        // Arco, y después Volante: sigue en arco.
        let arc = plugin.resume_parked(&mut doc, 0, Some(Mode::Arc)).unwrap();
        drop(arc);
        accept_steering(&plugin, &mut doc, 20.0);
        let mut drive = plugin.resume_parked(&mut doc, 0, None).unwrap();
        drive.on_point([30.0, 6.0, 0.0]);
        let t = finished(&plugin, &mut drive);
        assert_eq!(t.steering, [Steering::FixedArc { radius: Some(20.0) }]);
    }

    #[test]
    fn volante_without_a_drive_sets_the_next_one() {
        use ocs_plugin_api::host::InteractiveCommand;
        use steerline_engine::free::Steering;
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        let step = accept_steering(&plugin, &mut doc, 20.0);
        assert!(matches!(step, CommandStep::Done), "{step:?}");
        // Solo el radio: lo demás de los ajustes sigue como estaba.
        assert_eq!(plugin.free().radius, Some(20.0));
        assert_eq!(plugin.free().speed_kmh, FreeSteer::default().speed_kmh);
        let mut drive = Drive::start(
            &mut doc,
            library::builtin().remove(0),
            DEFAULT_FRAME_EVERY,
            plugin.free(),
            plugin.pending.open(0),
        );
        for point in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [30.0, 6.0, 0.0]] {
            drive.on_point(point);
        }
        let t = finished(&plugin, &mut drive);
        assert_eq!(t.steering, [Steering::Waypoint { radius: Some(20.0) }]);
    }

    /// La casilla del radio del cuadro trae el radio mínimo `min` (en metros).
    fn assert_min_shown(dialog: &steering::SteeringDialog, min: f64) {
        use ocs_plugin_api::dialog::DialogControl;
        use ocs_plugin_api::host::InteractiveCommand;
        let def = dialog.modal_dialog().unwrap();
        let shown = def
            .rows
            .iter()
            .flat_map(|r| r.controls.iter())
            .find_map(|c| match c {
                DialogControl::Text { id, default, .. } if id == steering::RADIUS => {
                    crate::i18n::parse_number(default)
                }
                _ => None,
            })
            .expect("la casilla del radio");
        assert_eq!(shown, (min * 1e4).round() / 1e4);
    }

    #[test]
    fn the_dialog_minimum_comes_from_the_parked_drive_without_taking_it() {
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(4);
        kept_drive(&plugin, &mut doc, &[]);
        let expected = library::builtin().remove(0).min_front_axle_radius();
        let dialog = plugin.steering_command(&doc, 0).unwrap();
        assert_min_shown(&dialog, expected);
        assert!(plugin.live.lock().unwrap().is_some(), "sigue guardada");
        // Sin conducción, el mínimo es el del vehículo actual.
        let plugin = Steerline::default();
        let current = library::builtin()
            .into_iter()
            .find(|v| v.id == plugin.current())
            .unwrap();
        let dialog = plugin.steering_command(&doc, 0).unwrap();
        assert_min_shown(&dialog, current.min_front_axle_radius());
    }

    #[test]
    fn retomar_without_a_drive_says_so() {
        let plugin = Steerline::default();
        let mut doc = doc::fake::FakeDoc::with_insunits(6);
        assert!(plugin.resume_parked(&mut doc, 0, None).is_none());
        assert_eq!(
            doc.errors.last().map(String::as_str),
            Some(no_drive().as_str())
        );
    }

    #[test]
    fn a_user_copy_of_an_included_vehicle_is_ignored() {
        let included = library::builtin();
        let mut clash = included[0].clone();
        clash.name = "Otro".into();
        let mut upper = included[1].clone();
        upper.id = upper.id.to_uppercase();
        upper.name = "Mayúsculas".into();
        let mut fresh = included[2].clone();
        fresh.id = "mio".into();
        let same_copy = included[3].clone();
        let (vehicles, rejected) = merge_user(
            included.clone(),
            vec![
                ("viejo.toml".into(), clash),
                ("mayusculas.toml".into(), upper),
                ("mio.toml".into(), fresh),
                ("igual.toml".into(), same_copy),
            ],
            vec!["roto.toml: no se pudo leer el archivo".into()],
        );
        // El incluido se usa; la copia del usuario no entra.
        assert_eq!(vehicles.len(), included.len() + 1);
        assert!(vehicles.iter().any(|v| v.id == "mio"));
        assert_eq!(vehicles[0], included[0]);
        assert_eq!(rejected, vec!["roto.toml: no se pudo leer el archivo"]);
    }

    #[test]
    fn an_articulated_vehicle_comes_with_its_uncoupled_version_in_the_library() {
        let (vehicles, _) = all_vehicles();
        let full = find(&vehicles, "redevu-bus-articulado-clase-c").unwrap();
        let alone = find(&vehicles, "redevu-bus-articulado-clase-c-sin-remolque").unwrap();
        assert_eq!(Some(alone), full.without_trailers().as_ref());
        assert_eq!(alone.validate(), Ok(()));
        // Un rígido no tiene versión sin remolque.
        assert!(find(&vehicles, "yutong-e12-sin-remolque").is_err());
        // Se elige como cualquier otro vehículo.
        let plugin = Steerline::default();
        plugin
            .select(&vehicles, "redevu-bus-articulado-clase-c-sin-remolque")
            .unwrap();
        assert_eq!(
            plugin.current(),
            "redevu-bus-articulado-clase-c-sin-remolque"
        );
    }

    /// OCS entrega el clic sobre un objeto civil (un eje, un perfil, una
    /// superficie, un punto COGO) por `on_object_pick_ref`, que de fábrica
    /// cancela el comando. Una trayectoria suele ir sobre un eje, así que es
    /// fácil hacer ese clic: cada comando que pide una trayectoria dice que
    /// eso no lo es y la vuelve a pedir, como con cualquier otro objeto. «Seguir
    /// línea», que sí acepta un eje, hace lo mismo con uno que no puede leer.
    #[test]
    fn a_click_on_a_civil_object_keeps_every_command_asking_for_a_path() {
        use ocs_plugin_api::dialog::DialogResponse;
        use ocs_plugin_api::host::{CommandStep, ObjectPickRef};
        let mut host = empty_host();
        cambiar_vehiculo::drawn(&mut host.fake, "yutong-e12", cambiar_vehiculo::bend());
        let mut asked = Vec::new();
        for (command, _) in commands::help() {
            let line = match command {
                "STLN VEHICLE [id]" => "STLN VEHICLE yutong-e9",
                _ => command.trim_end_matches(" [id]"),
            };
            host.started.clear();
            assert!(Steerline::default().dispatch(&mut host, line), "{line}");
            let Some(mut started) = host.started.pop() else {
                continue;
            };
            // «Perfil» pide la trayectoria después de su cuadro.
            if line == "STLN PROFILE" {
                let def = started.modal_dialog().expect("el cuadro del perfil");
                started.on_dialog_response(DialogResponse::Submitted(as_shown(&def)));
            }
            if !started.needs_object_pick() {
                continue;
            }
            let step = started.on_object_pick_ref(ObjectPickRef {
                handle: codec::Handle::new(0xFFFF_FFFF),
                pt: [1.0, 5.0, 0.0],
                kind: "alignment".into(),
                element: Some(0),
            });
            assert!(matches!(step, CommandStep::NeedPoint), "{line}: {step:?}");
            assert!(started.needs_object_pick(), "{line}");
            let note = match line {
                "STLN FOLLOW" => "Elija una línea, un arco,",
                _ => "No es una trayectoria de Steerline.",
            };
            assert!(
                started.prompt().starts_with(note),
                "{line}: {}",
                started.prompt()
            );
            asked.push(line);
        }
        assert_eq!(
            asked,
            [
                "STLN FOLLOW",
                "STLN CONTINUE",
                "STLN BRANCH",
                "STLN COPY",
                "STLN EDIT",
                "STLN REMOVE",
                "STLN VEHICLE yutong-e9",
                "STLN UNCOUPLE",
                "STLN COUPLE",
                "STLN SHEET",
                "STLN SIMULATE",
                "STLN PROFILE",
                "STLN CLEARANCE",
                "STLN 3D",
                "STLN DELETE",
            ]
        );
    }

    /// «Choques» (`STLN CLEARANCE`) por `dispatch`, como lo corre OCS, y la vida de
    /// sus marcas con los demás comandos.
    mod choques {
        use super::*;
        use crate::clearance::tests::{marks, wall, Marks};
        use crate::clearance::{Clearance, Gaps};
        use crate::draw::LAYER_CLASH;
        use codec::Handle;
        use doc::fake::FakeDoc;
        use ocs_plugin_api::dialog::{DialogResponse, DialogValue};
        use steerline_engine::free::Steering;
        use steerline_engine::path::Click;

        /// Lo que el usuario le hace a un comando.
        enum Do {
            /// Tocar una entidad de la trayectoria.
            Pick,
            At(f64, f64),
            Enter,
            /// Aceptar el cuadro como se ve.
            Accept,
            /// Aceptar el de «Choques y holgura» con esa capa de obstáculos, a esa
            /// separación.
            Check(&'static str, &'static str),
        }

        /// Un plano con un muro largo a 1,20 m del eje X, que cualquier camión pisa, y
        /// una trayectoria sobre el eje.
        struct Plan {
            plugin: Steerline,
            host: FakeHost,
            /// El id de la trayectoria.
            id: String,
        }

        impl Plan {
            /// El de `vehicle`, que hace clic a los 30 y a los 60 m.
            fn new(plugin: Steerline, vehicle: &str) -> Plan {
                let mut host = empty_host();
                wall(&mut host.fake, "MURO", (5.0, 1.2), (100.0, 1.2));
                let steps = [30.0, 60.0].map(|x| {
                    let click = Click { x, y: 0.0 };
                    (click, Steering::Geometric { radius: None })
                });
                let id = cambiar_vehiculo::drawn(&mut host.fake, vehicle, steps.to_vec()).id;
                host.fake.undoable = true;
                Plan { plugin, host, id }
            }

            fn path(&self) -> store::Trajectory {
                store::load(&self.host.fake, &self.id).unwrap()
            }

            /// Escribe `line`, con el id de la trayectoria en vez de `T1`, y le hace
            /// `steps`. Las líneas que envía un comando corren enseguida, como en OCS.
            fn run(&mut self, line: &str, steps: &[Do]) {
                let line = line.replace("T1", &self.id);
                let host = &mut self.host;
                assert!(self.plugin.dispatch(host, &line), "{line}");
                for step in steps {
                    let mut command = host.started.pop().unwrap_or_else(|| panic!("{line}"));
                    let next = match step {
                        Do::Pick => {
                            let t = store::load(&host.fake, &self.id).unwrap();
                            command.on_object_pick(Handle::new(t.entities[0]), [0.0; 3])
                        }
                        Do::At(x, y) => command.on_point([*x, *y, 0.0]),
                        Do::Enter => command.on_enter(),
                        Do::Accept | Do::Check(..) => {
                            let mut values = as_shown(&command.modal_dialog().expect(&line));
                            if let Do::Check(layer, gap) = step {
                                let texts = vec![layer.to_string()];
                                let indices = vec![0];
                                let layers = DialogValue::MultiChoice { indices, texts };
                                assert!(values.insert("obstacles".into(), layers).is_some());
                                let gap = DialogValue::Text(gap.to_string());
                                assert!(values.insert("obstacle-gap".into(), gap).is_some());
                            }
                            command.on_dialog_response(DialogResponse::Submitted(values))
                        }
                    };
                    match next {
                        CommandStep::Dispatch(lines) => {
                            for line in lines.lines() {
                                self.plugin.dispatch(host, line);
                            }
                        }
                        _ => host.started.push(command),
                    }
                }
                assert!(host.started.is_empty(), "{line} no terminó");
            }

            /// Cuántas entidades hay en `STEERLINE-CHOQUES`.
            fn clashes(&self) -> usize {
                let all = self.host.fake.doc.entities();
                all.filter(|e| e.common().layer == LAYER_CLASH).count()
            }

            /// Las marcas de la trayectoria, tras `line`. Son las que daría dibujarla de
            /// nuevo, y no queda en el dibujo ninguna de antes.
            fn marks(&self, line: &str) -> Marks {
                let doc = &self.host.fake;
                assert!(doc.errors.is_empty(), "{line}: {:?}", doc.errors);
                let t = self.path();
                let found = marks(&doc.doc, &t);
                let own = t.entities.iter();
                let own = own.filter_map(|&h| doc.doc.get_entity(Handle::new(h)));
                let own = own.filter(|e| e.common().layer == LAYER_CLASH).count();
                assert_eq!(self.clashes(), own, "{line}");
                let mut again = FakeDoc {
                    doc: doc.doc.clone(),
                    ..FakeDoc::default()
                };
                let redrawn = edit::redraw(&mut again, &t).unwrap();
                assert_eq!(found, marks(&again.doc, &redrawn), "{line}");
                found
            }

            /// Comprueba que la trayectoria pisa el muro desde los 5 m hasta donde llega
            /// su frente, que recorrió `x` m, y que conserva la revisión.
            fn hits_the_wall_until(&self, line: &str, x: f64) {
                let red = self.marks(line).long(1);
                let t = self.path();
                let want = x + t.vehicle.units[0].front_overhang - 5.0;
                assert!((red - want).abs() < 0.1, "{line}: {red} m, y no {want}");
                assert_eq!(t.clearance, Some(muro(0.45)), "{line}");
            }
        }

        fn muro(gap: f64) -> Clearance {
            Clearance {
                obstacles: vec!["MURO".into()],
                gaps: Gaps {
                    obstacles: gap,
                    ..Gaps::default()
                },
                ..Clearance::default()
            }
        }

        /// Las marcas acompañan a la trayectoria: cada comando que la redibuja las busca
        /// de nuevo, con el recorrido y el vehículo que quedan.
        #[test]
        fn the_marks_follow_the_path_through_every_command() {
            let mut plan = Plan::new(Steerline::default(), "aashto-wb-19");
            plan.run("STLN CLEARANCE", &[Do::Pick, Do::Check("MURO", "0,45")]);
            plan.hits_the_wall_until("CLEARANCE", 60.0);
            plan.host.fake.undo();
            assert_eq!((plan.clashes(), plan.path().clearance), (0, None));
            plan.host.fake.redo();
            plan.hits_the_wall_until("REDO", 60.0);

            let commands: [(&str, &[Do], f64); 12] = [
                ("STLN UNCOUPLE", &[Do::Pick, Do::At(30.0, 0.0)], 60.0),
                ("STLN COUPLE", &[Do::Pick], 60.0),
                (
                    "STLN EDIT",
                    &[Do::Pick, Do::At(60.0, 0.0), Do::At(50.0, 0.0)],
                    50.0,
                ),
                (
                    "STLN CONTINUE",
                    &[Do::Pick, Do::At(70.0, 0.0), Do::Enter],
                    70.0,
                ),
                ("STLN VEHICLE yutong-e12", &[Do::Pick], 70.0),
                ("STLN SIMULATE", &[Do::Pick, Do::Accept], 70.0),
                (
                    "STLN PROFILE",
                    &[Do::Accept, Do::Pick, Do::At(0.0, -40.0)],
                    70.0,
                ),
                ("STLN SHEET", &[Do::Pick, Do::At(0.0, -20.0)], 70.0),
                ("STLN 3D", &[Do::Pick], 70.0),
                ("STLN 3D", &[Do::Pick], 70.0),
                ("STLN CLEARANCE T1", &[Do::Accept], 70.0),
                ("STLN REMOVE", &[Do::Pick], 50.0),
            ];
            for (line, steps, x) in commands {
                let before = plan.path();
                plan.run(line, steps);
                let after = plan.path();
                assert_ne!(after.entities, before.entities, "{line} la redibuja");
                plan.hits_the_wall_until(line, x);
            }
            plan.run("STLN DELETE", &[Do::Pick]);
            let left = plan.host.fake.doc.entities();
            assert_eq!(left.count(), 1, "el muro");
        }

        /// Un clic perdido, al comienzo, en medio, al final o dos seguidos, sigue en su
        /// lugar con cada comando: el recorrido lo salta y termina en el último que alcanza,
        /// de donde sigue Continuar. EDIT lo cuenta entre los demás y lo puede reponer, y
        /// REMOVE quita el último, alcanzado o no.
        #[test]
        fn a_missed_click_stays_in_its_place_through_every_command() {
            let there = |k: usize| (12.0 * (k + 1) as f64, 0.0);
            // Detrás del vehículo, a donde no se llega avanzando.
            let behind = |k: usize| (-30.0 - k as f64, 6.0);
            for lost in [&[0][..], &[1], &[3], &[1, 2]] {
                let mut plan = Plan::new(Steerline::default(), "aashto-wb-19");
                let given: Vec<Click> = (0..4)
                    .map(|k| {
                        if lost.contains(&k) {
                            behind(k)
                        } else {
                            there(k)
                        }
                    })
                    .map(|(x, y)| Click { x, y })
                    .collect();
                let steps = given
                    .iter()
                    .map(|&c| (c, Steering::Waypoint { radius: None }));
                plan.id =
                    cambiar_vehiculo::drawn(&mut plan.host.fake, "aashto-wb-19", steps.collect())
                        .id;
                let reached = |k: &usize| !lost.contains(k);
                let first = there((0..4).find(reached).unwrap()).0;
                let last = there((0..4).rfind(reached).unwrap()).0;
                // Los clics perdidos y dónde termina el recorrido.
                let seen = |plan: &Plan| {
                    let geometry = geometry::Geometry::of(&plan.path());
                    let missed: Vec<Click> = geometry.misses.iter().map(|m| m.click).collect();
                    (missed, geometry.frames.last().unwrap().s.round())
                };
                let missed: Vec<Click> = lost.iter().map(|&k| given[k]).collect();
                assert_eq!(seen(&plan), (missed.clone(), last));
                let commands: [(&str, &[Do], f64); 9] = [
                    ("STLN UNCOUPLE", &[Do::Pick, Do::At(first, 0.0)], last),
                    ("STLN COUPLE", &[Do::Pick], last),
                    ("STLN VEHICLE yutong-e12", &[Do::Pick], last),
                    ("STLN SIMULATE", &[Do::Pick, Do::Accept], last),
                    (
                        "STLN PROFILE",
                        &[Do::Accept, Do::Pick, Do::At(0.0, -40.0)],
                        last,
                    ),
                    ("STLN SHEET", &[Do::Pick, Do::At(0.0, -20.0)], last),
                    ("STLN 3D", &[Do::Pick], last),
                    ("STLN CLEARANCE T1", &[Do::Check("MURO", "0,3")], last),
                    (
                        "STLN CONTINUE",
                        &[Do::Pick, Do::At(last + 15.0, 0.0), Do::Enter],
                        last + 15.0,
                    ),
                ];
                for (line, steps, end) in commands {
                    plan.run(line, steps);
                    let errors = &plan.host.fake.errors;
                    assert!(errors.is_empty(), "{lost:?}, {line}: {errors:?}");
                    assert_eq!(plan.path().clicks[..4], given, "{lost:?}, {line}");
                    assert_eq!(seen(&plan), (missed.clone(), end), "{lost:?}, {line}");
                    // La ficha y los modelos 3D no se quedan: con ellos, cada redibujo que
                    // sigue tarda varias veces más.
                    if ["STLN SHEET", "STLN 3D"].contains(&line) {
                        plan.host.fake.undo();
                    }
                }
                plan.run("STLN REMOVE", &[Do::Pick]);
                assert_eq!(plan.path().clicks, given);
                plan.run("STLN REMOVE", &[Do::Pick]);
                assert_eq!(plan.path().clicks, given[..3]);
                plan.host.fake.undo();
                for (k, &back) in lost.iter().enumerate() {
                    let (from, to) = (behind(back), there(back));
                    let steps = [Do::Pick, Do::At(from.0, from.1), Do::At(to.0, to.1)];
                    plan.run("STLN EDIT", &steps);
                    assert_eq!(seen(&plan).0, missed[k + 1..], "{lost:?}");
                }
                let whole: Vec<Click> = (0..4).map(there).map(|(x, y)| Click { x, y }).collect();
                assert_eq!(plan.path().clicks, whole);
                assert_eq!(seen(&plan).1, 48.0);
            }
        }

        /// Las separaciones aceptadas quedan para el próximo dibujo del usuario, pero no
        /// las de una revisión que no se pudo hacer.
        #[test]
        fn the_clearances_are_remembered_for_the_next_drawing() {
            let folder = std::env::temp_dir().join(format!(
                "steerline-separaciones-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let memory = folder.join("vehiculo.txt");
            let file = memory.with_file_name("separaciones.json");
            let read = || clearance::read_default(&file).map(|gaps| gaps.obstacles);
            let mut plan = Plan::new(Steerline::remembering(Some(memory)), "yutong-e12");
            assert_eq!(read(), None);
            plan.run("STLN CLEARANCE", &[Do::Pick, Do::Check("MURO", "0,45")]);
            assert_eq!(read(), Some(0.45));
            plan.run("STLN CLEARANCE T1", &[Do::Check("CIERRO", "0,9")]);
            assert_eq!(
                plan.host.fake.errors,
                ["La capa CIERRO no tiene líneas a la vista. No hay líneas en las capas elegidas."]
            );
            assert_eq!(read(), Some(0.45));
            assert_eq!(plan.path().clearance, Some(muro(0.45)));
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    /// «Cambiar vehículo» (`STLN VEHICLE`, sin id): la biblioteca, y la
    /// trayectoria seleccionada antes del comando, o la que se elija después,
    /// rehecha con el vehículo elegido por los mismos clics.
    mod cambiar_vehiculo {
        use super::*;
        use codec::Handle;
        use doc::fake::FakeDoc;
        use ocs_plugin_api::dialog::{DialogEvent, DialogResponse, DialogValue};
        use ocs_plugin_api::host::InteractiveCommand;
        use steerline_engine::free::{Reverse, Steering};
        use steerline_engine::path::{Click, Pose};

        /// El vehículo `id` como lo da la biblioteca.
        fn library_vehicle(id: &str) -> Vehicle {
            rear_steering::configured(&all_vehicles().0, id).unwrap()
        }

        /// Una trayectoria de `vehicle` que parte del origen hacia +X por
        /// `steps`, dibujada en `doc`.
        pub(super) fn drawn(
            doc: &mut FakeDoc,
            vehicle: &str,
            steps: Vec<(Click, Steering)>,
        ) -> store::Trajectory {
            let mut t = store::Trajectory {
                id: String::new(),
                version: store::FORMAT_VERSION,
                vehicle: library_vehicle(vehicle),
                meters_per_unit: 1.0,
                start: Pose {
                    x: 0.0,
                    y: 0.0,
                    heading: 0.0,
                },
                clicks: Vec::new(),
                steering: Vec::new(),
                nodes: Vec::new(),
                frame_every: DEFAULT_FRAME_EVERY,
                entities: Vec::new(),
                stamp: None,
                template: None,
                simulation: None,
                simulation_options: steerline_engine::simulation::SimulationOptions::default(),
                profile: None,
                initial_units: Vec::new(),
                trails: Vec::new(),
                model_3d: false,
                uncoupled_at: None,
                clearance: None,
            };
            t.set_steps(steps);
            edit::apply(doc, Change::New(t)).unwrap().unwrap()
        }

        /// Un recto y una curva suave, que cualquier bus o camión sigue.
        pub(super) fn bend() -> Vec<(Click, Steering)> {
            [(40.0, 0.0), (80.0, 12.0)]
                .into_iter()
                .map(|(x, y)| (Click { x, y }, Steering::Geometric { radius: None }))
                .collect()
        }

        /// El comando de `STLN VEHICLE [id]` de `plugin` en `doc`.
        fn vehiculo(
            plugin: &Steerline,
            doc: &mut FakeDoc,
            id: Option<&str>,
        ) -> Box<dyn InteractiveCommand> {
            Box::new(plugin.change_vehicle_command(doc, 0, id).unwrap())
        }

        /// Elige `id` en la biblioteca que muestra `command` (en «Todas las
        /// categorías») y acepta el cuadro.
        fn choose(command: &mut dyn InteractiveCommand, id: &str) -> CommandStep {
            let index = all_vehicles().0.iter().position(|v| v.id == id).unwrap();
            let pick = |index| DialogValue::Choice {
                index,
                text: String::new(),
            };
            let _ = command.on_dialog_action(DialogEvent {
                control_id: "category".into(),
                action: "change".into(),
                value: Some(pick(0)),
                current_values: Default::default(),
            });
            command.on_dialog_response(DialogResponse::Submitted(
                [("vehicle".to_string(), pick(index))].into(),
            ))
        }

        /// Lo que escribe `STLN FINISH` tras `step`: la trayectoria
        /// dibujada.
        fn written(plugin: &Steerline, doc: &mut FakeDoc, step: CommandStep) -> store::Trajectory {
            let CommandStep::Dispatch(line) = step else {
                panic!("no pidió escribir: {step:?}");
            };
            let Some(Ok(Command::Finish(generation))) = commands::parse(&line) else {
                panic!("«{line}» no es FINISH");
            };
            let change = plugin.pending.claim(generation, 0).unwrap();
            edit::apply(doc, change).unwrap().expect("se dibujó")
        }

        /// `after` es `before` rehecha con `vehicle`: la misma trayectoria, con
        /// el mismo inicio, los mismos clics y sus modos, guardada y sin nada
        /// de la anterior en el dibujo.
        fn same_path_with(
            doc: &FakeDoc,
            before: &store::Trajectory,
            after: &store::Trajectory,
            vehicle: &Vehicle,
        ) {
            assert_eq!(&after.vehicle, vehicle);
            assert_eq!(after.id, before.id);
            assert_eq!(after.start, before.start);
            assert_eq!(after.clicks, before.clicks);
            assert_eq!(after.steering, before.steering);
            assert_eq!(&store::load(doc, &before.id).unwrap(), after);
            assert_eq!(doc.record_count(), 1);
            assert_eq!(doc.doc.entities().count(), after.entities.len());
            for h in &before.entities {
                assert!(doc.doc.get_entity(Handle::new(*h)).is_none(), "quedó {h:x}");
            }
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        }

        #[test]
        fn it_opens_the_library_first() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            drawn(&mut doc, "yutong-e12", bend());
            let command = vehiculo(&plugin, &mut doc, None);
            let library = command.modal_dialog().expect("la biblioteca");
            assert_eq!(library.title, "Biblioteca de vehículos — Cambiar vehículo");
            assert!(!command.needs_object_pick());
            // Con el id escrito, el vehículo ya está elegido: pide la trayectoria.
            let typed = vehiculo(&plugin, &mut doc, Some("yutong-e9"));
            assert!(typed.modal_dialog().is_none());
            assert!(typed.needs_object_pick());
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        }

        #[test]
        fn the_selected_trajectory_is_redone_with_the_vehicle_chosen() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(&mut doc, "yutong-e12", bend());
            doc.selected = vec![Handle::new(before.entities[1])];
            let groups = doc.undo_groups.len();
            let mut command = vehiculo(&plugin, &mut doc, None);
            let step = choose(command.as_mut(), "yutong-e9");
            let after = written(&plugin, &mut doc, step);
            same_path_with(&doc, &before, &after, &library_vehicle("yutong-e9"));
            assert_eq!(doc.undo_groups.len(), groups + 1, "un solo UNDO");
            assert_eq!(doc.open_groups, 0);
            // El vehículo actual, con que se conduce, no cambia.
            assert_eq!(plugin.current(), default_vehicle_id());
        }

        #[test]
        fn without_a_selected_trajectory_it_asks_for_one_after_the_library() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(&mut doc, "yutong-e12", bend());
            let other = drawn(
                &mut doc,
                "yutong-e12",
                vec![(
                    Click { x: 30.0, y: 20.0 },
                    Steering::Geometric { radius: None },
                )],
            );
            let pasted = doc.paste(before.entities[0]);
            let e9 = library_vehicle("yutong-e9");
            // Nada, una copia pegada o dos trayectorias: no hay una sola.
            for selected in [
                vec![],
                vec![pasted],
                vec![
                    Handle::new(before.entities[0]),
                    Handle::new(other.entities[0]),
                ],
            ] {
                doc.selected = selected;
                let mut command = vehiculo(&plugin, &mut doc, None);
                let step = choose(command.as_mut(), "yutong-e9");
                assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
                assert!(command.modal_dialog().is_none());
                assert!(command.needs_object_pick());
                assert_eq!(
                    command.prompt(),
                    format!(
                        "Elija la trayectoria a rehacer con {} ({}):",
                        e9.name, e9.id
                    )
                );
            }
            doc.selected.clear();
            let mut command = vehiculo(&plugin, &mut doc, None);
            choose(command.as_mut(), "yutong-e9");
            let step = command.on_object_pick(Handle::new(before.entities[0]), [0.0; 3]);
            let after = written(&plugin, &mut doc, step);
            assert_eq!(after.vehicle, e9);
            assert_eq!(after.clicks, before.clicks);
            assert_eq!(after.steering, before.steering);
            assert_eq!(
                store::load(&doc, &other.id).unwrap(),
                other,
                "la otra no cambia"
            );
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        }

        #[test]
        fn cancelling_the_library_changes_nothing() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(&mut doc, "yutong-e12", bend());
            doc.selected = vec![Handle::new(before.entities[0])];
            let drawing = doc.doc.clone();
            let groups = doc.undo_groups.len();
            let mut command = vehiculo(&plugin, &mut doc, None);
            assert!(command.modal_dialog().is_some());
            let step = command.on_dialog_response(DialogResponse::Cancelled);
            assert!(matches!(step, CommandStep::Cancel), "{step:?}");
            let mut command = vehiculo(&plugin, &mut doc, None);
            assert!(matches!(command.on_enter(), CommandStep::Cancel));
            drop(command);
            assert!(plugin.pending.is_empty());
            assert_eq!(doc.doc, drawing);
            assert_eq!(doc.undo_groups.len(), groups);
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
            assert_eq!(plugin.current(), default_vehicle_id());
        }

        /// Un tracto con semirremolque por un bus rígido y al revés: la
        /// huella pasa a tener las unidades del vehículo nuevo.
        #[test]
        fn a_vehicle_with_a_trailer_and_one_without_swap_both_ways() {
            for (from, to) in [
                ("aashto-wb-19", "yutong-e12"),
                ("yutong-e12", "aashto-wb-19"),
            ] {
                let plugin = Steerline::default();
                let mut doc = FakeDoc::with_insunits(6);
                let before = drawn(&mut doc, from, bend());
                doc.selected = vec![Handle::new(before.entities[0])];
                let mut command = vehiculo(&plugin, &mut doc, None);
                let step = choose(command.as_mut(), to);
                let after = written(&plugin, &mut doc, step);
                let vehicle = library_vehicle(to);
                assert_ne!(before.vehicle.units.len(), vehicle.units.len(), "{from}");
                same_path_with(&doc, &before, &after, &vehicle);
                let frames = geometry::Geometry::of(&after).frames;
                assert!(
                    frames.iter().all(|f| f.units.len() == vehicle.units.len()),
                    "{from} → {to}"
                );
            }
        }

        /// Los pasos de marcha atrás se rehacen con el vehículo nuevo: su eje
        /// trasero llega al mismo clic.
        #[test]
        fn the_reverse_steps_are_redone_with_the_new_vehicle() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(
                &mut doc,
                "yutong-e12",
                vec![
                    (
                        Click { x: 25.0, y: 0.0 },
                        Steering::Waypoint { radius: None },
                    ),
                    (
                        Click { x: 4.0, y: -5.0 },
                        Steering::Reverse(Reverse::Follow { radius: None }),
                    ),
                ],
            );
            assert!(before.has_reverse());
            doc.selected = vec![Handle::new(before.entities[0])];
            let mut command = vehiculo(&plugin, &mut doc, None);
            let step = choose(command.as_mut(), "mercedes-benz-o500u");
            let after = written(&plugin, &mut doc, step);
            let vehicle = library_vehicle("mercedes-benz-o500u");
            assert_ne!(vehicle.wheelbase(), before.vehicle.wheelbase());
            same_path_with(&doc, &before, &after, &vehicle);
            let last = geometry::Geometry::of(&after).frames.pop().unwrap();
            assert!(last.reverse);
            let rear = last.units[0].axle;
            assert!((rear.0 - 4.0).hypot(rear.1 + 5.0) < 1e-9, "{rear:?}");
        }

        /// Un vehículo que no puede con ningún tramo de la trayectoria
        /// seleccionada: el error de siempre delante de la solicitud de otra
        /// trayectoria, y el dibujo como estaba.
        #[test]
        fn a_vehicle_that_cannot_drive_the_selected_trajectory_says_so() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            // Una vuelta de 9,3 m de radio: el E12 la da; el O 500 U, no.
            let turn = vec![(
                Click { x: 9.3, y: 9.3 },
                Steering::Geometric { radius: None },
            )];
            let before = drawn(&mut doc, "yutong-e12", turn);
            let bus = library_vehicle("mercedes-benz-o500u");
            assert!(before.vehicle.min_front_axle_radius() < 9.3);
            assert!(bus.min_front_axle_radius() > 9.3);
            doc.selected = vec![Handle::new(before.entities[0])];
            let drawing = doc.doc.clone();
            let mut command = vehiculo(&plugin, &mut doc, None);
            let step = choose(command.as_mut(), &bus.id);
            assert!(matches!(step, CommandStep::NeedPoint), "{step:?}");
            assert!(command.needs_object_pick());
            assert_eq!(
                command.prompt(),
                format!(
                    "Con {} la trayectoria {} no tiene ningún tramo. \
                     Elija la trayectoria a rehacer con {} ({}):",
                    bus.name, before.id, bus.name, bus.id
                )
            );
            assert!(plugin.pending.is_empty());
            assert_eq!(doc.doc, drawing);
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        }

        /// Un solo `UNDO` deja el dibujo como estaba: la trayectoria vuelve
        /// con su vehículo anterior.
        #[test]
        fn one_undo_brings_back_the_old_vehicle() {
            let plugin = Steerline::default();
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(&mut doc, "yutong-e12", bend());
            let drawing = doc.doc.clone();
            doc.undoable = true;
            doc.selected = vec![Handle::new(before.entities[0])];
            let mut command = vehiculo(&plugin, &mut doc, None);
            let step = choose(command.as_mut(), "yutong-e9");
            let after = written(&plugin, &mut doc, step);
            assert_eq!(after.vehicle.id, "yutong-e9");
            doc.undo();
            assert_eq!(doc.doc, drawing);
            assert_eq!(store::load(&doc, &before.id).unwrap(), before);
        }

        /// Sin el vehículo recordado, «Cambiar vehículo» abre de una vez su
        /// biblioteca, y lo elegido allí no pasa a ser el vehículo actual.
        #[test]
        fn a_gone_current_vehicle_opens_the_same_library_once() {
            let (plugin, memory) = gone_plugin("gone-vehiculo");
            let mut doc = FakeDoc::with_insunits(6);
            let before = drawn(&mut doc, "yutong-e12", bend());
            doc.selected = vec![Handle::new(before.entities[0])];
            let mut command = vehiculo(&plugin, &mut doc, None);
            let library = command.modal_dialog().unwrap();
            assert_eq!(library.title, "Biblioteca de vehículos — Cambiar vehículo");
            let step = choose(command.as_mut(), "yutong-e9");
            let after = written(&plugin, &mut doc, step);
            same_path_with(&doc, &before, &after, &library_vehicle("yutong-e9"));
            assert_eq!(plugin.current(), "ya-no-esta");
            assert_eq!(remember::read(&memory).as_deref(), Some("ya-no-esta"));
            let _ = std::fs::remove_dir_all(memory.parent().unwrap());
        }
    }

    /// Cada cuadro escribe sus decimales con el separador del idioma: coma
    /// en castellano, francés, alemán e italiano, y punto en inglés. La
    /// casilla numérica de OCS los escribe siempre con punto (y lee solo el
    /// punto), así que ninguna casilla numérica trae un decimal: los números
    /// van en casillas de texto que Steerline escribe y lee.
    #[test]
    fn every_dialog_prefills_its_decimals_with_the_separator_of_the_language() {
        use crate::i18n::{speaking, Language};
        use ocs_plugin_api::dialog::{DialogControl, DialogDef};
        use ocs_plugin_api::host::InteractiveCommand;
        use steerline_engine::free::FreeSteer;

        /// Lo que trae escrito cada casilla del cuadro al abrirse: su id, el
        /// texto y si es la casilla numérica de OCS (que escribe su número
        /// como lo escribe Rust).
        fn prefills(def: &DialogDef) -> Vec<(String, String, bool)> {
            fn walk(c: &DialogControl, out: &mut Vec<(String, String, bool)>) {
                match c {
                    DialogControl::Text { id, default, .. } => {
                        out.push((id.clone(), default.clone(), false))
                    }
                    DialogControl::Number { id, default, .. } => {
                        out.push((id.clone(), default.to_string(), true))
                    }
                    DialogControl::Row { controls, .. }
                    | DialogControl::Column { controls, .. }
                    | DialogControl::Fields { controls, .. } => {
                        controls.iter().for_each(|c| walk(c, out))
                    }
                    _ => {}
                }
            }
            let mut out = Vec::new();
            for row in &def.rows {
                row.controls.iter().for_each(|c| walk(c, &mut out));
            }
            out
        }

        /// Cada cuadro que pide números, abierto con valores con decimales.
        fn dialogs() -> Vec<(&'static str, DialogDef)> {
            let plugin = Steerline::default();
            let mut doc = doc::fake::FakeDoc::with_insunits(6);
            let vehicle = library::builtin().remove(0);
            let mut t = store::Trajectory {
                id: String::new(),
                version: store::FORMAT_VERSION,
                vehicle: vehicle.clone(),
                meters_per_unit: 1.0,
                start: steerline_engine::path::Pose {
                    x: 0.0,
                    y: 50.0,
                    heading: 0.0,
                },
                clicks: Vec::new(),
                steering: Vec::new(),
                nodes: Vec::new(),
                frame_every: DEFAULT_FRAME_EVERY,
                entities: Vec::new(),
                stamp: None,
                template: None,
                simulation: None,
                simulation_options: steerline_engine::simulation::SimulationOptions::default(),
                profile: None,
                initial_units: Vec::new(),
                trails: Vec::new(),
                model_3d: false,
                uncoupled_at: None,
                clearance: None,
            };
            t.set_steps(vec![(
                steerline_engine::path::Click { x: 30.0, y: 50.0 },
                steerline_engine::free::Steering::Geometric { radius: None },
            )]);
            let path = edit::apply(&mut doc, Change::New(t)).unwrap().unwrap();
            style::save(
                &mut doc,
                &style::Style {
                    hatch_spacing: 0.35,
                    silhouettes_every: 12.5,
                    ..style::tests::sample()
                },
            )
            .unwrap();
            *plugin.simulation_settings.lock().unwrap() = Some((
                FreeSteer {
                    radius: None,
                    speed_kmh: 7.5,
                    lock_to_lock_s: 4.5,
                    superelevation: 0.025,
                    friction: Some(0.15),
                    standard: steerline_engine::side_friction::Standard::Mop,
                },
                steerline_engine::simulation::SimulationOptions {
                    miss_tolerance: 0.05,
                },
                // «Otro»: el cuadro abre con los 4,5 s recordados.
                crate::lock_to_lock_choice::LockToLockSource::Other,
            ));
            *plugin.profile_settings.lock().unwrap() = Some((
                steerline_engine::speed::SpeedSettings {
                    max_kmh: 52.5,
                    start_kmh: 12.5,
                    ..Default::default()
                },
                7.5,
            ));
            let volante = steering::SteeringDialog::new(
                7.5128,
                FreeSteer {
                    radius: Some(12.25),
                    ..FreeSteer::default()
                },
                plugin.free.clone(),
                false,
            );
            vec![
                (
                    "Simular",
                    plugin
                        .simulate_command(&mut doc, 0, Some(&path.id))
                        .unwrap()
                        .modal_dialog(),
                ),
                ("Volante", volante.modal_dialog()),
                (
                    "Perfil",
                    plugin.profile_command(&mut doc, 0).unwrap().modal_dialog(),
                ),
                (
                    "Choques",
                    plugin
                        .clearance_command(&mut doc, 0, Some(&path.id))
                        .unwrap()
                        .modal_dialog(),
                ),
                (
                    "Plantilla",
                    template_command::TemplateCommand::start(
                        &mut doc,
                        vehicle.clone(),
                        DEFAULT_FRAME_EVERY,
                        plugin.pending.open(0),
                    )
                    .modal_dialog(),
                ),
                (
                    "Esquina",
                    template_command::TemplateCommand::start_corner(
                        &mut doc,
                        vehicle.clone(),
                        DEFAULT_FRAME_EVERY,
                        plugin.pending.open(0),
                    )
                    .modal_dialog(),
                ),
                (
                    "Crear vehículo",
                    custom::CustomVehicle::new(vehicle, Vec::new(), None).modal_dialog(),
                ),
                (
                    "Configuración",
                    plugin.settings_command(&doc, 0).modal_dialog(),
                ),
            ]
            .into_iter()
            .map(|(name, def)| (name, def.expect("el cuadro se abre")))
            .collect()
        }

        for language in Language::ALL {
            let separator = language.decimal_separator();
            let other = if separator == ',' { '.' } else { ',' };
            for (name, def) in speaking(language, dialogs) {
                let mut decimals = 0;
                for (id, text, ocs_number) in prefills(&def) {
                    // Con cualquiera de los dos separadores, para ver también
                    // el que no es del idioma.
                    let Some(x) = text.trim().replace(',', ".").parse::<f64>().ok() else {
                        continue;
                    };
                    if x.fract() == 0.0 {
                        continue;
                    }
                    assert!(
                        !ocs_number,
                        "{name}, {id}: la casilla numérica de OCS escribe {text} con punto"
                    );
                    assert!(
                        text.contains(separator) && !text.contains(other),
                        "{name}, {id} en {language:?}: {text}"
                    );
                    decimals += 1;
                }
                assert!(decimals > 0, "{name}: sin decimales que mirar");
            }
        }
    }

    /// Lo que Steerline muestra en OCS, de cada parte: la descripción del
    /// manifiesto, los rótulos de la cinta, errores de la línea de comandos,
    /// las solicitudes de cuatro cuadros, de la pregunta «Acción» y de una
    /// conducción, y los cuadros mismos (el último, la lista de los
    /// comandos).
    struct Shown {
        manifest: String,
        ribbon: Vec<&'static str>,
        errors: Vec<String>,
        prompts: Vec<String>,
        dialogs: Vec<ocs_plugin_api::dialog::DialogDef>,
    }

    /// Lo que muestra `plugin`: la descripción `manifest` y la cinta `ribbon`
    /// que dio a OCS, y lo que muestran sus comandos pasados por `dispatch`.
    /// En la línea de comandos, solo errores: ninguno escribe otro texto.
    fn shown(
        plugin: &Steerline,
        manifest: &str,
        ribbon: &[ocs_plugin_api::ribbon::RibbonGroup],
    ) -> Shown {
        use ocs_plugin_api::ribbon::RibbonItem;
        let mut labels = Vec::new();
        for group in ribbon {
            labels.push(group.title);
            for item in &group.tools {
                match item {
                    RibbonItem::LargeTool(t) | RibbonItem::LabeledTool(t) => labels.push(t.label),
                    RibbonItem::LargeDropdown { label, items, .. } => {
                        labels.push(*label);
                        labels.extend(items.iter().map(|(_, label, _)| *label));
                    }
                    // El corte de columna de los botones de modo no tiene rótulo.
                    RibbonItem::ToolGrid { columns } if columns.is_empty() => {}
                    _ => panic!("Ítem inesperado en la cinta"),
                }
            }
        }
        let mut host = FakeHost {
            fake: doc::fake::FakeDoc::with_insunits(6),
            started: Vec::new(),
            output: Vec::new(),
        };
        let mut prompts = Vec::new();
        let mut dialogs = Vec::new();
        for line in [
            "STLN SETTINGS",
            "STLN STEERING",
            "STLN LIBRARY",
            "STLN COMMANDS",
        ] {
            assert!(plugin.dispatch(&mut host, line), "{line}");
            let command = host.started.pop().unwrap_or_else(|| panic!("{line}"));
            prompts.push(command.prompt());
            dialogs.push(command.modal_dialog().unwrap_or_else(|| panic!("{line}")));
        }
        // Antes de conducir: después, RESUME retomaría la conducción.
        for line in ["STLN RESUME", "STLN NADA", "STLN LIBRARY ya-no-esta"] {
            assert!(plugin.dispatch(&mut host, line), "{line}");
        }
        assert!(plugin.dispatch(&mut host, "STLN"));
        let ask = host.started.pop().expect("la pregunta «Acción»");
        prompts.push(ask.prompt());
        assert!(plugin.dispatch(&mut host, "STLN DRIVE"));
        let mut drive = host.started.pop().expect("la conducción");
        prompts.push(drive.prompt());
        for point in [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]] {
            drive.on_point(point);
            prompts.push(drive.prompt());
        }
        assert!(host.output.is_empty(), "{:?}", host.output);
        Shown {
            manifest: manifest.to_string(),
            ribbon: labels,
            errors: host.fake.errors,
            prompts,
            dialogs,
        }
    }

    /// La ruta de `a_language_change_in_ocs_shows_everything_in_the_new_language`.
    const LANGUAGE_CHANGE: &str =
        "tests::a_language_change_in_ocs_shows_everything_in_the_new_language";

    /// Al cambiar el idioma, OCS inicia de nuevo el complemento con el idioma
    /// nuevo en `OCS_LANGUAGE`, como al abrirse (OCS #3852, desde la 2026.49).
    /// Aquí OCS empieza en castellano, se cambia a inglés, luego a francés, a
    /// alemán, a italiano, a chino, a japonés, a coreano, a portugués, a polaco
    /// y a finlandés, y se vuelve al castellano: cada vez, Steerline muestra
    /// todo en el idioma nuevo, como en su catálogo, la cinta y los cuadros
    /// incluidos.
    #[test]
    fn a_language_change_in_ocs_shows_everything_in_the_new_language() {
        use crate::i18n::{speaking, Language};
        let Some(language) = i18n::expected_language() else {
            for (tag, language) in [
                ("es-ES", Language::Spanish),
                ("en-US", Language::English),
                ("fr-FR", Language::French),
                ("de-DE", Language::German),
                ("it-IT", Language::Italian),
                ("zh-CN", Language::Chinese),
                ("ja-JP", Language::Japanese),
                ("ko-KR", Language::Korean),
                ("pt-BR", Language::Portuguese),
                ("pl-PL", Language::Polish),
                ("fi-FI", Language::Finnish),
                ("es-ES", Language::Spanish),
            ] {
                i18n::started_by_ocs(LANGUAGE_CHANGE, Some(tag), language);
            }
            return;
        };
        // Como lo inicia OCS: primero el manifiesto y la cinta, que OCS
        // guarda, y después los comandos.
        let plugin = Steerline::default();
        let module = plugin.ribbon();
        let started = shown(
            &plugin,
            plugin.manifest().description,
            module.ribbon_groups(),
        );
        // Cada catálogo, armado de nuevo, sin lo que guardó el complemento.
        let catalog = |language| {
            speaking(language, || {
                shown(
                    &Steerline::default(),
                    &tr!("plugin", "description"),
                    &ribbon::groups(),
                )
            })
        };
        let expected = catalog(language);
        let tag = language.tag();
        assert_eq!(started.manifest, expected.manifest, "{tag}: el manifiesto");
        assert_eq!(started.ribbon, expected.ribbon, "{tag}: la cinta");
        assert_eq!(started.errors, expected.errors, "{tag}: los errores");
        assert_eq!(started.prompts, expected.prompts, "{tag}: las solicitudes");
        assert_eq!(started.dialogs.len(), expected.dialogs.len());
        for (dialog, expected) in started.dialogs.iter().zip(&expected.dialogs) {
            assert_eq!(dialog.title, expected.title, "{tag}: un cuadro");
            assert!(dialog == expected, "{tag}: el cuadro {}", dialog.title);
        }
        // Cada catálogo difiere de los otros en cada parte: nada queda en
        // otro idioma.
        for other in Language::ALL {
            if other == language {
                continue;
            }
            let pair = format!("{tag} / {}", other.tag());
            let other = catalog(other);
            assert_ne!(started.manifest, other.manifest, "{pair}");
            assert_ne!(started.ribbon, other.ribbon, "{pair}");
            assert_ne!(started.errors, other.errors, "{pair}");
            assert_ne!(started.prompts, other.prompts, "{pair}");
            for (dialog, other) in started.dialogs.iter().zip(&other.dialogs) {
                assert_ne!(dialog.title, other.title, "{pair}");
            }
        }
        let groups: Vec<_> = module.ribbon_groups().iter().map(|g| g.title).collect();
        let (want, settings) = match language {
            Language::Spanish => (
                ["Vehículo", "Trayectoria", "Configuración"],
                "Configuración de Steerline",
            ),
            Language::English => (["Vehicle", "Path", "Settings"], "Steerline settings"),
            Language::French => (
                ["Véhicule", "Trajectoire", "Paramètres"],
                "Paramètres de Steerline",
            ),
            Language::German => (
                ["Fahrzeug", "Schleppkurve", "Einstellungen"],
                "Steerline-Einstellungen",
            ),
            Language::Italian => (
                ["Veicolo", "Traiettoria", "Impostazioni"],
                "Impostazioni di Steerline",
            ),
            Language::Chinese => (["车辆", "轨迹", "设置"], "Steerline 设置"),
            Language::Japanese => (["車両", "軌跡", "設定"], "Steerline 設定"),
            Language::Korean => (["차량", "궤적", "설정"], "Steerline 설정"),
            Language::Portuguese => (
                ["Veículo", "Trajetória", "Configurações"],
                "Configurações do Steerline",
            ),
            Language::Polish => (
                ["Pojazd", "Trajektoria", "Ustawienia"],
                "Ustawienia Steerline",
            ),
            Language::Finnish => (["Ajoneuvo", "Ajoura", "Asetukset"], "Steerlinen asetukset"),
        };
        assert_eq!(groups, want);
        assert_eq!(started.dialogs[0].title, settings);
    }
}
