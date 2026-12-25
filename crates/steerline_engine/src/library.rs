//! Biblioteca de vehículos: los incluidos en el motor y los de la carpeta
//! del usuario.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::vehicle::{Vehicle, VehicleError, UNCOUPLED_ID_SUFFIX};

/// Por qué no se leyó un archivo de vehículo (o la carpeta).
#[derive(Debug, Clone, PartialEq)]
pub struct FileError {
    /// El archivo o la carpeta.
    pub file: String,
    pub problem: FileProblem,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FileProblem {
    /// El TOML no se lee; `line`, si el lector la da.
    Toml {
        line: Option<usize>,
        what: TomlProblem,
    },
    /// Se lee, pero el vehículo no sirve.
    Invalid(VehicleError),
    /// La carpeta no se pudo leer.
    ReadDir(IoProblem),
    /// El archivo no se pudo leer.
    Read(IoProblem),
}

/// Qué tiene un TOML que no se lee, con el nombre del campo si lo da.
#[derive(Debug, Clone, PartialEq)]
pub enum TomlProblem {
    MissingField(String),
    DuplicateKey(String),
    /// Un valor no es del tipo esperado: debía ser un número.
    NotANumber,
    /// Un valor no es del tipo esperado.
    WrongType,
    UnknownValue(String),
    /// No tiene la forma de un TOML.
    Malformed,
}

/// Por qué falló una operación del sistema de archivos, sin el texto del
/// sistema operativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoProblem {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    NotADirectory,
    IsADirectory,
    StorageFull,
    ReadOnly,
    NotUtf8,
    /// Otro error, con su código del sistema si lo da.
    Other(Option<i32>),
}

/// Por qué no se guardó un vehículo del usuario (`save_user`).
#[derive(Debug, Clone, PartialEq)]
pub enum SaveError {
    /// Windows reserva el id para un dispositivo.
    ReservedId(String),
    /// El id tiene algo más que letras ASCII, dígitos, `-` o `_`.
    InvalidId(String),
    Invalid {
        id: String,
        error: VehicleError,
    },
    /// El vehículo no se pudo escribir como TOML.
    Serialize {
        id: String,
        message: String,
    },
    /// Ya hay un archivo con ese nombre.
    Exists(PathBuf),
    CreateDir {
        dir: PathBuf,
        why: IoProblem,
    },
    Write {
        path: PathBuf,
        why: IoProblem,
    },
}

/// Los textos del motor, en castellano y con los nombres de campo de los
/// archivos: los que leen sus pruebas y sus herramientas. El complemento dice
/// cada caso en el idioma del usuario.
impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.file, self.problem)
    }
}

impl std::fmt::Display for FileProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileProblem::Toml {
                line: Some(line),
                what,
            } => write!(f, "línea {line}: {what}"),
            FileProblem::Toml { line: None, what } => write!(f, "{what}"),
            FileProblem::Invalid(error) => write!(f, "{error}"),
            FileProblem::ReadDir(why) => write!(f, "no se pudo leer la carpeta ({why})"),
            FileProblem::Read(why) => write!(f, "no se pudo leer el archivo ({why})"),
        }
    }
}

impl std::fmt::Display for TomlProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TomlProblem::MissingField(field) => write!(f, "falta el campo «{field}»"),
            TomlProblem::DuplicateKey(field) => write!(f, "el campo «{field}» está repetido"),
            TomlProblem::NotANumber => {
                f.write_str("un valor no es del tipo esperado: debe ser un número")
            }
            TomlProblem::WrongType => f.write_str("un valor no es del tipo esperado"),
            TomlProblem::UnknownValue(value) => write!(f, "el valor «{value}» no se reconoce"),
            TomlProblem::Malformed => f.write_str("el archivo no tiene la forma de un TOML válido"),
        }
    }
}

impl std::fmt::Display for IoProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IoProblem::NotFound => f.write_str("no existe"),
            IoProblem::PermissionDenied => f.write_str("no hay permiso"),
            IoProblem::AlreadyExists => f.write_str("ya existe un archivo con ese nombre"),
            IoProblem::NotADirectory => {
                f.write_str("una parte de la ruta es un archivo, no una carpeta")
            }
            IoProblem::IsADirectory => f.write_str("es una carpeta, no un archivo"),
            IoProblem::StorageFull => f.write_str("el disco está lleno"),
            IoProblem::ReadOnly => f.write_str("el disco es de solo lectura"),
            IoProblem::NotUtf8 => f.write_str("no es texto UTF-8"),
            IoProblem::Other(Some(code)) => write!(f, "error {code} del sistema"),
            IoProblem::Other(None) => f.write_str("error del sistema"),
        }
    }
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::ReservedId(id) => {
                write!(
                    f,
                    "id «{id}»: Windows reserva ese nombre para un dispositivo"
                )
            }
            SaveError::InvalidId(id) => {
                write!(
                    f,
                    "id «{id}»: use solo letras sin tilde, dígitos, «-» o «_»"
                )
            }
            SaveError::Invalid { id, error } => write!(f, "{id}: {error}"),
            SaveError::Serialize { id, message } => write!(f, "{id}: {message}"),
            SaveError::Exists(path) => write!(f, "ya existe el archivo {}", path.display()),
            SaveError::CreateDir { dir, why } => {
                write!(f, "no se pudo crear la carpeta {}: {why}", dir.display())
            }
            SaveError::Write { path, why } => {
                write!(f, "no se pudo escribir {}: {why}", path.display())
            }
        }
    }
}

/// Archivos incluidos en el binario: (nombre, contenido).
const BUILTIN_FILES: [(&str, &str); 362] = [
    (
        "yutong-e12.toml",
        include_str!("../vehicles/yutong-e12.toml"),
    ),
    ("yutong-e9.toml", include_str!("../vehicles/yutong-e9.toml")),
    (
        "mercedes-benz-o500u.toml",
        include_str!("../vehicles/mercedes-benz-o500u.toml"),
    ),
    (
        "redevu-auto-468.toml",
        include_str!("../vehicles/redevu-auto-468.toml"),
    ),
    (
        "redevu-auto-579.toml",
        include_str!("../vehicles/redevu-auto-579.toml"),
    ),
    (
        "redevu-bus-interurbano.toml",
        include_str!("../vehicles/redevu-bus-interurbano.toml"),
    ),
    (
        "redevu-camion-2-ejes.toml",
        include_str!("../vehicles/redevu-camion-2-ejes.toml"),
    ),
    (
        "redevu-bus-clase-a.toml",
        include_str!("../vehicles/redevu-bus-clase-a.toml"),
    ),
    (
        "redevu-bus-clase-b.toml",
        include_str!("../vehicles/redevu-bus-clase-b.toml"),
    ),
    (
        "redevu-bus-articulado-clase-c.toml",
        include_str!("../vehicles/redevu-bus-articulado-clase-c.toml"),
    ),
    (
        "aashto-wb-12.toml",
        include_str!("../vehicles/aashto-wb-12.toml"),
    ),
    (
        "aashto-wb-19.toml",
        include_str!("../vehicles/aashto-wb-19.toml"),
    ),
    (
        "aashto-wb-20.toml",
        include_str!("../vehicles/aashto-wb-20.toml"),
    ),
    (
        "aashto-wb-20d.toml",
        include_str!("../vehicles/aashto-wb-20d.toml"),
    ),
    (
        "aashto-wb-28d.toml",
        include_str!("../vehicles/aashto-wb-28d.toml"),
    ),
    (
        "aashto-wb-33d.toml",
        include_str!("../vehicles/aashto-wb-33d.toml"),
    ),
    (
        "redevu-tracto-semirremolque.toml",
        include_str!("../vehicles/redevu-tracto-semirremolque.toml"),
    ),
    ("aashto-p.toml", include_str!("../vehicles/aashto-p.toml")),
    (
        "aashto-su-9.toml",
        include_str!("../vehicles/aashto-su-9.toml"),
    ),
    (
        "aashto-bus-12.toml",
        include_str!("../vehicles/aashto-bus-12.toml"),
    ),
    (
        "aashto-bus-14.toml",
        include_str!("../vehicles/aashto-bus-14.toml"),
    ),
    (
        "aashto-city-bus.toml",
        include_str!("../vehicles/aashto-city-bus.toml"),
    ),
    (
        "aashto-s-bus-11.toml",
        include_str!("../vehicles/aashto-s-bus-11.toml"),
    ),
    (
        "aashto-s-bus-12.toml",
        include_str!("../vehicles/aashto-s-bus-12.toml"),
    ),
    (
        "aashto-a-bus.toml",
        include_str!("../vehicles/aashto-a-bus.toml"),
    ),
    (
        "aashto-su-12.toml",
        include_str!("../vehicles/aashto-su-12.toml"),
    ),
    ("aashto-mh.toml", include_str!("../vehicles/aashto-mh.toml")),
    (
        "aashto-p-t.toml",
        include_str!("../vehicles/aashto-p-t.toml"),
    ),
    (
        "aashto-p-b.toml",
        include_str!("../vehicles/aashto-p-b.toml"),
    ),
    (
        "aashto-mh-b.toml",
        include_str!("../vehicles/aashto-mh-b.toml"),
    ),
    ("dg2018-b2.toml", include_str!("../vehicles/dg2018-b2.toml")),
    (
        "dg2018-b3-1.toml",
        include_str!("../vehicles/dg2018-b3-1.toml"),
    ),
    (
        "dg2018-b4-1.toml",
        include_str!("../vehicles/dg2018-b4-1.toml"),
    ),
    (
        "dg2018-ba-1.toml",
        include_str!("../vehicles/dg2018-ba-1.toml"),
    ),
    (
        "dg2018-t2s1.toml",
        include_str!("../vehicles/dg2018-t2s1.toml"),
    ),
    (
        "dg2018-c2r1.toml",
        include_str!("../vehicles/dg2018-c2r1.toml"),
    ),
    (
        "dg2018-t3s2s2.toml",
        include_str!("../vehicles/dg2018-t3s2s2.toml"),
    ),
    (
        "dg2018-t3s2s1s2.toml",
        include_str!("../vehicles/dg2018-t3s2s1s2.toml"),
    ),
    (
        "dg2018-t3s3.toml",
        include_str!("../vehicles/dg2018-t3s3.toml"),
    ),
    (
        "es31ic-turismo.toml",
        include_str!("../vehicles/es31ic-turismo.toml"),
    ),
    (
        "es31ic-furgon.toml",
        include_str!("../vehicles/es31ic-furgon.toml"),
    ),
    (
        "es31ic-autobus-rigido.toml",
        include_str!("../vehicles/es31ic-autobus-rigido.toml"),
    ),
    (
        "es31ic-autobus-articulado.toml",
        include_str!("../vehicles/es31ic-autobus-articulado.toml"),
    ),
    (
        "es31ic-camion-ligero.toml",
        include_str!("../vehicles/es31ic-camion-ligero.toml"),
    ),
    (
        "es31ic-vehiculo-articulado.toml",
        include_str!("../vehicles/es31ic-vehiculo-articulado.toml"),
    ),
    (
        "es31ic-tren-de-carretera.toml",
        include_str!("../vehicles/es31ic-tren-de-carretera.toml"),
    ),
    (
        "jp-kozorei-turismo.toml",
        include_str!("../vehicles/jp-kozorei-turismo.toml"),
    ),
    (
        "jp-kozorei-vehiculo-pequeno.toml",
        include_str!("../vehicles/jp-kozorei-vehiculo-pequeno.toml"),
    ),
    (
        "jp-kozorei-camion.toml",
        include_str!("../vehicles/jp-kozorei-camion.toml"),
    ),
    (
        "jp-kozorei-semirremolque.toml",
        include_str!("../vehicles/jp-kozorei-semirremolque.toml"),
    ),
    (
        "kr-gujo-turismo.toml",
        include_str!("../vehicles/kr-gujo-turismo.toml"),
    ),
    (
        "kr-gujo-vehiculo-pequeno.toml",
        include_str!("../vehicles/kr-gujo-vehiculo-pequeno.toml"),
    ),
    (
        "kr-gujo-camion.toml",
        include_str!("../vehicles/kr-gujo-camion.toml"),
    ),
    (
        "kr-gujo-semirremolque.toml",
        include_str!("../vehicles/kr-gujo-semirremolque.toml"),
    ),
    (
        "cn-jtg-d20-turismo.toml",
        include_str!("../vehicles/cn-jtg-d20-turismo.toml"),
    ),
    (
        "cn-jtg-d20-camion.toml",
        include_str!("../vehicles/cn-jtg-d20-camion.toml"),
    ),
    (
        "cn-jtg-d20-bus-articulado.toml",
        include_str!("../vehicles/cn-jtg-d20-bus-articulado.toml"),
    ),
    ("mx-sct-c.toml", include_str!("../vehicles/mx-sct-c.toml")),
    (
        "mx-sct-de-1890.toml",
        include_str!("../vehicles/mx-sct-de-1890.toml"),
    ),
    (
        "mx-sct-de-1980.toml",
        include_str!("../vehicles/mx-sct-de-1980.toml"),
    ),
    (
        "mx-sct-de-2545.toml",
        include_str!("../vehicles/mx-sct-de-2545.toml"),
    ),
    (
        "mx-sct-de-2970.toml",
        include_str!("../vehicles/mx-sct-de-2970.toml"),
    ),
    (
        "br-dnit-vp.toml",
        include_str!("../vehicles/br-dnit-vp.toml"),
    ),
    (
        "br-dnit-co.toml",
        include_str!("../vehicles/br-dnit-co.toml"),
    ),
    ("br-dnit-o.toml", include_str!("../vehicles/br-dnit-o.toml")),
    (
        "br-dnit-or.toml",
        include_str!("../vehicles/br-dnit-or.toml"),
    ),
    (
        "br-dnit-ca.toml",
        include_str!("../vehicles/br-dnit-ca.toml"),
    ),
    (
        "br-dnit-bt7.toml",
        include_str!("../vehicles/br-dnit-bt7.toml"),
    ),
    (
        "br-dnit-cg.toml",
        include_str!("../vehicles/br-dnit-cg.toml"),
    ),
    (
        "br-dnit-bt9.toml",
        include_str!("../vehicles/br-dnit-bt9.toml"),
    ),
    (
        "br-dnit-btl.toml",
        include_str!("../vehicles/br-dnit-btl.toml"),
    ),
    (
        "au-austroads-automovil.toml",
        include_str!("../vehicles/au-austroads-automovil.toml"),
    ),
    (
        "au-austroads-automovil-remolque.toml",
        include_str!("../vehicles/au-austroads-automovil-remolque.toml"),
    ),
    (
        "au-austroads-vehiculo-servicio.toml",
        include_str!("../vehicles/au-austroads-vehiculo-servicio.toml"),
    ),
    (
        "au-austroads-camion-bus-rigido.toml",
        include_str!("../vehicles/au-austroads-camion-bus-rigido.toml"),
    ),
    (
        "au-austroads-bus-rigido-largo.toml",
        include_str!("../vehicles/au-austroads-bus-rigido-largo.toml"),
    ),
    (
        "au-austroads-bus-articulado.toml",
        include_str!("../vehicles/au-austroads-bus-articulado.toml"),
    ),
    (
        "au-austroads-semirremolque.toml",
        include_str!("../vehicles/au-austroads-semirremolque.toml"),
    ),
    (
        "au-austroads-semirremolque-largo.toml",
        include_str!("../vehicles/au-austroads-semirremolque-largo.toml"),
    ),
    (
        "au-austroads-bitren-25.toml",
        include_str!("../vehicles/au-austroads-bitren-25.toml"),
    ),
    (
        "au-austroads-bitren-26.toml",
        include_str!("../vehicles/au-austroads-bitren-26.toml"),
    ),
    (
        "au-austroads-tren-tipo-1.toml",
        include_str!("../vehicles/au-austroads-tren-tipo-1.toml"),
    ),
    (
        "au-austroads-tritren.toml",
        include_str!("../vehicles/au-austroads-tritren.toml"),
    ),
    (
        "nz-rts18-camion-mediano.toml",
        include_str!("../vehicles/nz-rts18-camion-mediano.toml"),
    ),
    (
        "nz-rts18-camion-grande.toml",
        include_str!("../vehicles/nz-rts18-camion-grande.toml"),
    ),
    (
        "nz-rts18-semirremolque.toml",
        include_str!("../vehicles/nz-rts18-semirremolque.toml"),
    ),
    (
        "nz-rts18-bus-turismo.toml",
        include_str!("../vehicles/nz-rts18-bus-turismo.toml"),
    ),
    (
        "se-vgu-automovil.toml",
        include_str!("../vehicles/se-vgu-automovil.toml"),
    ),
    (
        "se-vgu-automovil-casa-rodante.toml",
        include_str!("../vehicles/se-vgu-automovil-casa-rodante.toml"),
    ),
    (
        "se-vgu-minibus.toml",
        include_str!("../vehicles/se-vgu-minibus.toml"),
    ),
    (
        "se-vgu-camion-cisterna.toml",
        include_str!("../vehicles/se-vgu-camion-cisterna.toml"),
    ),
    (
        "se-vgu-camion-pesado.toml",
        include_str!("../vehicles/se-vgu-camion-pesado.toml"),
    ),
    (
        "se-vgu-bus-urbano.toml",
        include_str!("../vehicles/se-vgu-bus-urbano.toml"),
    ),
    (
        "se-vgu-bus-largo.toml",
        include_str!("../vehicles/se-vgu-bus-largo.toml"),
    ),
    (
        "se-vgu-bus-3-ejes.toml",
        include_str!("../vehicles/se-vgu-bus-3-ejes.toml"),
    ),
    (
        "se-vgu-bus-3-ejes-direccional.toml",
        include_str!("../vehicles/se-vgu-bus-3-ejes-direccional.toml"),
    ),
    (
        "se-vgu-bus-articulado.toml",
        include_str!("../vehicles/se-vgu-bus-articulado.toml"),
    ),
    (
        "se-vgu-semirremolque.toml",
        include_str!("../vehicles/se-vgu-semirremolque.toml"),
    ),
    (
        "se-vgu-camion-forestal.toml",
        include_str!("../vehicles/se-vgu-camion-forestal.toml"),
    ),
    (
        "se-vgu-tractor-agricola.toml",
        include_str!("../vehicles/se-vgu-tractor-agricola.toml"),
    ),
    (
        "se-vgu-tren-modular-25.toml",
        include_str!("../vehicles/se-vgu-tren-modular-25.toml"),
    ),
    (
        "se-vgu-tren-modular-34.toml",
        include_str!("../vehicles/se-vgu-tren-modular-34.toml"),
    ),
    (
        "se-vgu-cama-baja.toml",
        include_str!("../vehicles/se-vgu-cama-baja.toml"),
    ),
    (
        "se-vgu-bomberos-escala.toml",
        include_str!("../vehicles/se-vgu-bomberos-escala.toml"),
    ),
    (
        "se-vgu-quitanieves.toml",
        include_str!("../vehicles/se-vgu-quitanieves.toml"),
    ),
    (
        "fi-vayla-automovil.toml",
        include_str!("../vehicles/fi-vayla-automovil.toml"),
    ),
    (
        "fi-vayla-camion.toml",
        include_str!("../vehicles/fi-vayla-camion.toml"),
    ),
    (
        "fi-vayla-bus.toml",
        include_str!("../vehicles/fi-vayla-bus.toml"),
    ),
    (
        "fi-vayla-tren-modular.toml",
        include_str!("../vehicles/fi-vayla-tren-modular.toml"),
    ),
    (
        "fi-vayla-camion-remolque.toml",
        include_str!("../vehicles/fi-vayla-camion-remolque.toml"),
    ),
    (
        "fi-vayla-semirremolque-remolque.toml",
        include_str!("../vehicles/fi-vayla-semirremolque-remolque.toml"),
    ),
    (
        "pl-wrd31-automovil.toml",
        include_str!("../vehicles/pl-wrd31-automovil.toml"),
    ),
    (
        "pl-wrd31-camion-municipal.toml",
        include_str!("../vehicles/pl-wrd31-camion-municipal.toml"),
    ),
    (
        "pl-wrd31-semirremolque.toml",
        include_str!("../vehicles/pl-wrd31-semirremolque.toml"),
    ),
    (
        "pl-wrd31-camion.toml",
        include_str!("../vehicles/pl-wrd31-camion.toml"),
    ),
    (
        "pl-wrd31-camion-remolque.toml",
        include_str!("../vehicles/pl-wrd31-camion-remolque.toml"),
    ),
    (
        "pl-wrd31-tractor-agricola.toml",
        include_str!("../vehicles/pl-wrd31-tractor-agricola.toml"),
    ),
    (
        "pl-wrd31-bus-2-ejes.toml",
        include_str!("../vehicles/pl-wrd31-bus-2-ejes.toml"),
    ),
    (
        "pl-wrd31-bus-3-ejes.toml",
        include_str!("../vehicles/pl-wrd31-bus-3-ejes.toml"),
    ),
    (
        "pl-wrd31-bus-articulado.toml",
        include_str!("../vehicles/pl-wrd31-bus-articulado.toml"),
    ),
    (
        "no-n100-automovil.toml",
        include_str!("../vehicles/no-n100-automovil.toml"),
    ),
    (
        "no-n100-camion-pequeno.toml",
        include_str!("../vehicles/no-n100-camion-pequeno.toml"),
    ),
    (
        "no-n100-camion.toml",
        include_str!("../vehicles/no-n100-camion.toml"),
    ),
    (
        "no-n100-bus-3-ejes.toml",
        include_str!("../vehicles/no-n100-bus-3-ejes.toml"),
    ),
    (
        "no-n100-camion-remolque.toml",
        include_str!("../vehicles/no-n100-camion-remolque.toml"),
    ),
    (
        "no-n100-tren-modular.toml",
        include_str!("../vehicles/no-n100-tren-modular.toml"),
    ),
    (
        "tw-motc-automovil.toml",
        include_str!("../vehicles/tw-motc-automovil.toml"),
    ),
    (
        "tw-motc-camion.toml",
        include_str!("../vehicles/tw-motc-camion.toml"),
    ),
    (
        "tw-motc-bus.toml",
        include_str!("../vehicles/tw-motc-bus.toml"),
    ),
    (
        "tw-motc-semirremolque-wb12.toml",
        include_str!("../vehicles/tw-motc-semirremolque-wb12.toml"),
    ),
    (
        "tw-motc-semirremolque-wb15.toml",
        include_str!("../vehicles/tw-motc-semirremolque-wb15.toml"),
    ),
    (
        "tw-motc-doble-semirremolque-wb18.toml",
        include_str!("../vehicles/tw-motc-doble-semirremolque-wb18.toml"),
    ),
    (
        "dk-vr-tractor-barredor.toml",
        include_str!("../vehicles/dk-vr-tractor-barredor.toml"),
    ),
    (
        "dk-vr-automovil.toml",
        include_str!("../vehicles/dk-vr-automovil.toml"),
    ),
    (
        "dk-vr-bus-12.toml",
        include_str!("../vehicles/dk-vr-bus-12.toml"),
    ),
    (
        "dk-vr-bus-13.toml",
        include_str!("../vehicles/dk-vr-bus-13.toml"),
    ),
    (
        "dk-vr-bus-15.toml",
        include_str!("../vehicles/dk-vr-bus-15.toml"),
    ),
    (
        "dk-vr-bus-biarticulado.toml",
        include_str!("../vehicles/dk-vr-bus-biarticulado.toml"),
    ),
    (
        "dk-vr-casa-rodante.toml",
        include_str!("../vehicles/dk-vr-casa-rodante.toml"),
    ),
    (
        "dk-vr-camion-recolector.toml",
        include_str!("../vehicles/dk-vr-camion-recolector.toml"),
    ),
    (
        "dk-vr-camion.toml",
        include_str!("../vehicles/dk-vr-camion.toml"),
    ),
    (
        "dk-vr-camion-remolque.toml",
        include_str!("../vehicles/dk-vr-camion-remolque.toml"),
    ),
    (
        "dk-vr-semirremolque.toml",
        include_str!("../vehicles/dk-vr-semirremolque.toml"),
    ),
    (
        "dk-vr-tren-modular.toml",
        include_str!("../vehicles/dk-vr-tren-modular.toml"),
    ),
    (
        "dk-vr-transporte-especial.toml",
        include_str!("../vehicles/dk-vr-transporte-especial.toml"),
    ),
    (
        "ca-bc-semirremolque-wb15.toml",
        include_str!("../vehicles/ca-bc-semirremolque-wb15.toml"),
    ),
    (
        "ca-bc-semirremolque-wb24.toml",
        include_str!("../vehicles/ca-bc-semirremolque-wb24.toml"),
    ),
    (
        "ca-bc-doble-rmd31.toml",
        include_str!("../vehicles/ca-bc-doble-rmd31.toml"),
    ),
    (
        "ca-bc-doble-rmd32.toml",
        include_str!("../vehicles/ca-bc-doble-rmd32.toml"),
    ),
    (
        "ca-bc-doble-tpd41.toml",
        include_str!("../vehicles/ca-bc-doble-tpd41.toml"),
    ),
    (
        "ca-bc-camion-maderero.toml",
        include_str!("../vehicles/ca-bc-camion-maderero.toml"),
    ),
    (
        "ca-bc-tracto-maderero.toml",
        include_str!("../vehicles/ca-bc-tracto-maderero.toml"),
    ),
    (
        "hk-tpdm-automovil.toml",
        include_str!("../vehicles/hk-tpdm-automovil.toml"),
    ),
    (
        "hk-tpdm-automovil-grande.toml",
        include_str!("../vehicles/hk-tpdm-automovil-grande.toml"),
    ),
    (
        "hk-tpdm-bus-ligero.toml",
        include_str!("../vehicles/hk-tpdm-bus-ligero.toml"),
    ),
    (
        "hk-tpdm-bus-turismo-bedford.toml",
        include_str!("../vehicles/hk-tpdm-bus-turismo-bedford.toml"),
    ),
    (
        "hk-tpdm-bus-turismo-austin.toml",
        include_str!("../vehicles/hk-tpdm-bus-turismo-austin.toml"),
    ),
    (
        "hk-tpdm-bus-fleetline.toml",
        include_str!("../vehicles/hk-tpdm-bus-fleetline.toml"),
    ),
    (
        "hk-tpdm-bus-metro.toml",
        include_str!("../vehicles/hk-tpdm-bus-metro.toml"),
    ),
    (
        "hk-tpdm-bus-12.toml",
        include_str!("../vehicles/hk-tpdm-bus-12.toml"),
    ),
    (
        "hk-tpdm-camion-reparto.toml",
        include_str!("../vehicles/hk-tpdm-camion-reparto.toml"),
    ),
    (
        "hk-tpdm-bomberos.toml",
        include_str!("../vehicles/hk-tpdm-bomberos.toml"),
    ),
    (
        "hk-tpdm-contenedor.toml",
        include_str!("../vehicles/hk-tpdm-contenedor.toml"),
    ),
    (
        "ke-rdm-utilitario.toml",
        include_str!("../vehicles/ke-rdm-utilitario.toml"),
    ),
    (
        "ke-rdm-bus.toml",
        include_str!("../vehicles/ke-rdm-bus.toml"),
    ),
    (
        "ke-rdm-bus-articulado.toml",
        include_str!("../vehicles/ke-rdm-bus-articulado.toml"),
    ),
    (
        "ke-rdm-camion.toml",
        include_str!("../vehicles/ke-rdm-camion.toml"),
    ),
    (
        "ke-rdm-semirremolque-15.toml",
        include_str!("../vehicles/ke-rdm-semirremolque-15.toml"),
    ),
    (
        "ke-rdm-semirremolque-18.toml",
        include_str!("../vehicles/ke-rdm-semirremolque-18.toml"),
    ),
    (
        "ke-rdm-camion-remolque.toml",
        include_str!("../vehicles/ke-rdm-camion-remolque.toml"),
    ),
    (
        "ke-rdm-interlink.toml",
        include_str!("../vehicles/ke-rdm-interlink.toml"),
    ),
    (
        "ke-rdm-semirremolque-22.toml",
        include_str!("../vehicles/ke-rdm-semirremolque-22.toml"),
    ),
    (
        "nl-crow-scooter-movilidad.toml",
        include_str!("../vehicles/nl-crow-scooter-movilidad.toml"),
    ),
    (
        "nl-crow-automovil.toml",
        include_str!("../vehicles/nl-crow-automovil.toml"),
    ),
    (
        "nl-crow-ambulancia.toml",
        include_str!("../vehicles/nl-crow-ambulancia.toml"),
    ),
    (
        "nl-crow-casa-rodante.toml",
        include_str!("../vehicles/nl-crow-casa-rodante.toml"),
    ),
    (
        "nl-crow-camion.toml",
        include_str!("../vehicles/nl-crow-camion.toml"),
    ),
    (
        "nl-crow-cosechadora.toml",
        include_str!("../vehicles/nl-crow-cosechadora.toml"),
    ),
    (
        "nl-crow-camion-rescate.toml",
        include_str!("../vehicles/nl-crow-camion-rescate.toml"),
    ),
    (
        "nl-crow-bomberos.toml",
        include_str!("../vehicles/nl-crow-bomberos.toml"),
    ),
    (
        "nl-crow-bus-2-ejes.toml",
        include_str!("../vehicles/nl-crow-bus-2-ejes.toml"),
    ),
    (
        "nl-crow-bus-3-ejes.toml",
        include_str!("../vehicles/nl-crow-bus-3-ejes.toml"),
    ),
    (
        "nl-crow-automovil-caballos.toml",
        include_str!("../vehicles/nl-crow-automovil-caballos.toml"),
    ),
    (
        "nl-crow-automovil-remolque.toml",
        include_str!("../vehicles/nl-crow-automovil-remolque.toml"),
    ),
    (
        "nl-crow-automovil-bote.toml",
        include_str!("../vehicles/nl-crow-automovil-bote.toml"),
    ),
    (
        "nl-crow-semirremolque.toml",
        include_str!("../vehicles/nl-crow-semirremolque.toml"),
    ),
    (
        "nl-crow-tractor-agricola.toml",
        include_str!("../vehicles/nl-crow-tractor-agricola.toml"),
    ),
    (
        "nl-crow-bus-articulado.toml",
        include_str!("../vehicles/nl-crow-bus-articulado.toml"),
    ),
    (
        "nl-crow-camion-remolque.toml",
        include_str!("../vehicles/nl-crow-camion-remolque.toml"),
    ),
    (
        "id-pdgj-automovil.toml",
        include_str!("../vehicles/id-pdgj-automovil.toml"),
    ),
    (
        "id-pdgj-minibus-5.toml",
        include_str!("../vehicles/id-pdgj-minibus-5.toml"),
    ),
    (
        "id-pdgj-minibus-6.toml",
        include_str!("../vehicles/id-pdgj-minibus-6.toml"),
    ),
    (
        "id-pdgj-bomberos-2-ejes.toml",
        include_str!("../vehicles/id-pdgj-bomberos-2-ejes.toml"),
    ),
    (
        "id-pdgj-bus-urbano-7.toml",
        include_str!("../vehicles/id-pdgj-bus-urbano-7.toml"),
    ),
    (
        "id-pdgj-bus-7.toml",
        include_str!("../vehicles/id-pdgj-bus-7.toml"),
    ),
    (
        "id-pdgj-bus-8.toml",
        include_str!("../vehicles/id-pdgj-bus-8.toml"),
    ),
    (
        "id-pdgj-camion-9.toml",
        include_str!("../vehicles/id-pdgj-camion-9.toml"),
    ),
    (
        "id-pdgj-camion-8.toml",
        include_str!("../vehicles/id-pdgj-camion-8.toml"),
    ),
    (
        "id-pdgj-bomberos-3-ejes.toml",
        include_str!("../vehicles/id-pdgj-bomberos-3-ejes.toml"),
    ),
    (
        "id-pdgj-bus-urbano-12.toml",
        include_str!("../vehicles/id-pdgj-bus-urbano-12.toml"),
    ),
    (
        "id-pdgj-camion-3-ejes.toml",
        include_str!("../vehicles/id-pdgj-camion-3-ejes.toml"),
    ),
    (
        "id-pdgj-camion-12.toml",
        include_str!("../vehicles/id-pdgj-camion-12.toml"),
    ),
    (
        "id-pdgj-bus-12.toml",
        include_str!("../vehicles/id-pdgj-bus-12.toml"),
    ),
    (
        "id-pdgj-semirremolque-4-ejes.toml",
        include_str!("../vehicles/id-pdgj-semirremolque-4-ejes.toml"),
    ),
    (
        "id-pdgj-semirremolque-6-ejes.toml",
        include_str!("../vehicles/id-pdgj-semirremolque-6-ejes.toml"),
    ),
    (
        "ie-dngeo-automovil.toml",
        include_str!("../vehicles/ie-dngeo-automovil.toml"),
    ),
    (
        "ie-dngeo-bus.toml",
        include_str!("../vehicles/ie-dngeo-bus.toml"),
    ),
    (
        "ie-dngeo-bus-articulado.toml",
        include_str!("../vehicles/ie-dngeo-bus-articulado.toml"),
    ),
    (
        "ie-dngeo-camion.toml",
        include_str!("../vehicles/ie-dngeo-camion.toml"),
    ),
    (
        "ie-dngeo-semirremolque.toml",
        include_str!("../vehicles/ie-dngeo-semirremolque.toml"),
    ),
    (
        "ie-dngeo-camion-remolque.toml",
        include_str!("../vehicles/ie-dngeo-camion-remolque.toml"),
    ),
    (
        "lv-lvc-automovil.toml",
        include_str!("../vehicles/lv-lvc-automovil.toml"),
    ),
    (
        "lv-lvc-furgon.toml",
        include_str!("../vehicles/lv-lvc-furgon.toml"),
    ),
    (
        "lv-lvc-camion-2-ejes.toml",
        include_str!("../vehicles/lv-lvc-camion-2-ejes.toml"),
    ),
    (
        "lv-lvc-camion-3-ejes.toml",
        include_str!("../vehicles/lv-lvc-camion-3-ejes.toml"),
    ),
    (
        "lv-lvc-camion-recolector.toml",
        include_str!("../vehicles/lv-lvc-camion-recolector.toml"),
    ),
    (
        "lv-lvc-bus-12.toml",
        include_str!("../vehicles/lv-lvc-bus-12.toml"),
    ),
    (
        "lv-lvc-bus-13.toml",
        include_str!("../vehicles/lv-lvc-bus-13.toml"),
    ),
    (
        "lv-lvc-bus-15.toml",
        include_str!("../vehicles/lv-lvc-bus-15.toml"),
    ),
    (
        "lv-lvc-bus-articulado.toml",
        include_str!("../vehicles/lv-lvc-bus-articulado.toml"),
    ),
    (
        "lv-lvc-semirremolque.toml",
        include_str!("../vehicles/lv-lvc-semirremolque.toml"),
    ),
    (
        "lv-lvc-camion-remolque.toml",
        include_str!("../vehicles/lv-lvc-camion-remolque.toml"),
    ),
    (
        "il-hanchayot-automovil.toml",
        include_str!("../vehicles/il-hanchayot-automovil.toml"),
    ),
    (
        "il-hanchayot-vehiculo-servicio.toml",
        include_str!("../vehicles/il-hanchayot-vehiculo-servicio.toml"),
    ),
    (
        "il-hanchayot-camion.toml",
        include_str!("../vehicles/il-hanchayot-camion.toml"),
    ),
    (
        "il-hanchayot-bus.toml",
        include_str!("../vehicles/il-hanchayot-bus.toml"),
    ),
    (
        "il-hanchayot-bus-articulado.toml",
        include_str!("../vehicles/il-hanchayot-bus-articulado.toml"),
    ),
    (
        "il-hanchayot-bus-articulado-largo.toml",
        include_str!("../vehicles/il-hanchayot-bus-articulado-largo.toml"),
    ),
    (
        "il-hanchayot-semirremolque-wb12.toml",
        include_str!("../vehicles/il-hanchayot-semirremolque-wb12.toml"),
    ),
    (
        "il-hanchayot-semirremolque-wb15.toml",
        include_str!("../vehicles/il-hanchayot-semirremolque-wb15.toml"),
    ),
    (
        "il-hanchayot-camion-remolque.toml",
        include_str!("../vehicles/il-hanchayot-camion-remolque.toml"),
    ),
    (
        "za-redbook-automovil.toml",
        include_str!("../vehicles/za-redbook-automovil.toml"),
    ),
    (
        "za-redbook-camion.toml",
        include_str!("../vehicles/za-redbook-camion.toml"),
    ),
    (
        "za-redbook-bus.toml",
        include_str!("../vehicles/za-redbook-bus.toml"),
    ),
    (
        "za-redbook-camion-remolque.toml",
        include_str!("../vehicles/za-redbook-camion-remolque.toml"),
    ),
    (
        "za-redbook-semirremolque.toml",
        include_str!("../vehicles/za-redbook-semirremolque.toml"),
    ),
    (
        "cz-metodika-automovil.toml",
        include_str!("../vehicles/cz-metodika-automovil.toml"),
    ),
    (
        "cz-metodika-camion.toml",
        include_str!("../vehicles/cz-metodika-camion.toml"),
    ),
    (
        "cz-metodika-semirremolque.toml",
        include_str!("../vehicles/cz-metodika-semirremolque.toml"),
    ),
    (
        "cz-metodika-bus-3-ejes.toml",
        include_str!("../vehicles/cz-metodika-bus-3-ejes.toml"),
    ),
    (
        "sk-ssc-automovil.toml",
        include_str!("../vehicles/sk-ssc-automovil.toml"),
    ),
    (
        "sk-ssc-furgon.toml",
        include_str!("../vehicles/sk-ssc-furgon.toml"),
    ),
    (
        "sk-ssc-camion-2-ejes.toml",
        include_str!("../vehicles/sk-ssc-camion-2-ejes.toml"),
    ),
    (
        "sk-ssc-camion-3-ejes.toml",
        include_str!("../vehicles/sk-ssc-camion-3-ejes.toml"),
    ),
    (
        "sk-ssc-bus.toml",
        include_str!("../vehicles/sk-ssc-bus.toml"),
    ),
    (
        "sk-ssc-bus-articulado.toml",
        include_str!("../vehicles/sk-ssc-bus-articulado.toml"),
    ),
    (
        "sk-ssc-camion-remolque.toml",
        include_str!("../vehicles/sk-ssc-camion-remolque.toml"),
    ),
    (
        "sk-ssc-semirremolque.toml",
        include_str!("../vehicles/sk-ssc-semirremolque.toml"),
    ),
    (
        "is-vhr-automovil.toml",
        include_str!("../vehicles/is-vhr-automovil.toml"),
    ),
    (
        "is-vhr-camion-pequeno.toml",
        include_str!("../vehicles/is-vhr-camion-pequeno.toml"),
    ),
    (
        "is-vhr-camion.toml",
        include_str!("../vehicles/is-vhr-camion.toml"),
    ),
    (
        "is-vhr-bus-3-ejes.toml",
        include_str!("../vehicles/is-vhr-bus-3-ejes.toml"),
    ),
    (
        "is-vhr-bus-articulado.toml",
        include_str!("../vehicles/is-vhr-bus-articulado.toml"),
    ),
    (
        "is-vhr-semirremolque-16.toml",
        include_str!("../vehicles/is-vhr-semirremolque-16.toml"),
    ),
    (
        "is-vhr-semirremolque-18.toml",
        include_str!("../vehicles/is-vhr-semirremolque-18.toml"),
    ),
    (
        "is-vhr-camion-remolque-22.toml",
        include_str!("../vehicles/is-vhr-camion-remolque-22.toml"),
    ),
    (
        "is-vhr-camion-remolque-25.toml",
        include_str!("../vehicles/is-vhr-camion-remolque-25.toml"),
    ),
    (
        "gh-rdg-automovil.toml",
        include_str!("../vehicles/gh-rdg-automovil.toml"),
    ),
    (
        "gh-rdg-furgon.toml",
        include_str!("../vehicles/gh-rdg-furgon.toml"),
    ),
    (
        "gh-rdg-camion-9.toml",
        include_str!("../vehicles/gh-rdg-camion-9.toml"),
    ),
    (
        "gh-rdg-camion-12.toml",
        include_str!("../vehicles/gh-rdg-camion-12.toml"),
    ),
    (
        "gh-rdg-bus-12.toml",
        include_str!("../vehicles/gh-rdg-bus-12.toml"),
    ),
    (
        "gh-rdg-semirremolque-17.toml",
        include_str!("../vehicles/gh-rdg-semirremolque-17.toml"),
    ),
    (
        "gh-rdg-semirremolque-21.toml",
        include_str!("../vehicles/gh-rdg-semirremolque-21.toml"),
    ),
    (
        "hn-soptravi-automovil.toml",
        include_str!("../vehicles/hn-soptravi-automovil.toml"),
    ),
    (
        "hn-soptravi-bus.toml",
        include_str!("../vehicles/hn-soptravi-bus.toml"),
    ),
    (
        "hn-soptravi-semirremolque-t2-s2.toml",
        include_str!("../vehicles/hn-soptravi-semirremolque-t2-s2.toml"),
    ),
    (
        "hn-soptravi-semirremolque-t3-s2.toml",
        include_str!("../vehicles/hn-soptravi-semirremolque-t3-s2.toml"),
    ),
    (
        "hr-hc-semirremolque.toml",
        include_str!("../vehicles/hr-hc-semirremolque.toml"),
    ),
    (
        "hr-hc-camion-remolque-ejes-centrales.toml",
        include_str!("../vehicles/hr-hc-camion-remolque-ejes-centrales.toml"),
    ),
    (
        "hr-hc-camion-remolque.toml",
        include_str!("../vehicles/hr-hc-camion-remolque.toml"),
    ),
    (
        "am-hhshn-automovil.toml",
        include_str!("../vehicles/am-hhshn-automovil.toml"),
    ),
    (
        "am-hhshn-bus.toml",
        include_str!("../vehicles/am-hhshn-bus.toml"),
    ),
    (
        "am-hhshn-camion.toml",
        include_str!("../vehicles/am-hhshn-camion.toml"),
    ),
    (
        "am-hhshn-semirremolque.toml",
        include_str!("../vehicles/am-hhshn-semirremolque.toml"),
    ),
    (
        "am-hhshn-camion-remolque.toml",
        include_str!("../vehicles/am-hhshn-camion-remolque.toml"),
    ),
    (
        "mz-ane-utilitario.toml",
        include_str!("../vehicles/mz-ane-utilitario.toml"),
    ),
    (
        "mz-ane-camion.toml",
        include_str!("../vehicles/mz-ane-camion.toml"),
    ),
    (
        "mz-ane-bus.toml",
        include_str!("../vehicles/mz-ane-bus.toml"),
    ),
    (
        "mz-ane-semirremolque.toml",
        include_str!("../vehicles/mz-ane-semirremolque.toml"),
    ),
    (
        "ua-hbn-automovil.toml",
        include_str!("../vehicles/ua-hbn-automovil.toml"),
    ),
    (
        "ua-hbn-camion.toml",
        include_str!("../vehicles/ua-hbn-camion.toml"),
    ),
    (
        "ua-hbn-bus-2-ejes.toml",
        include_str!("../vehicles/ua-hbn-bus-2-ejes.toml"),
    ),
    (
        "ua-hbn-bus-3-ejes.toml",
        include_str!("../vehicles/ua-hbn-bus-3-ejes.toml"),
    ),
    (
        "ua-hbn-camion-remolque-22.toml",
        include_str!("../vehicles/ua-hbn-camion-remolque-22.toml"),
    ),
    (
        "ua-hbn-camion-remolque-25.toml",
        include_str!("../vehicles/ua-hbn-camion-remolque-25.toml"),
    ),
    (
        "us-ca-hdm-semirremolque-staa.toml",
        include_str!("../vehicles/us-ca-hdm-semirremolque-staa.toml"),
    ),
    (
        "us-ca-hdm-semirremolque-legal.toml",
        include_str!("../vehicles/us-ca-hdm-semirremolque-legal.toml"),
    ),
    (
        "us-ca-hdm-bus-12.toml",
        include_str!("../vehicles/us-ca-hdm-bus-12.toml"),
    ),
    (
        "us-ca-hdm-bus-14.toml",
        include_str!("../vehicles/us-ca-hdm-bus-14.toml"),
    ),
    (
        "us-ca-hdm-bus-articulado.toml",
        include_str!("../vehicles/us-ca-hdm-bus-articulado.toml"),
    ),
    (
        "ca-ab-hgdg-automovil.toml",
        include_str!("../vehicles/ca-ab-hgdg-automovil.toml"),
    ),
    (
        "ca-ab-hgdg-automovil-casa-rodante.toml",
        include_str!("../vehicles/ca-ab-hgdg-automovil-casa-rodante.toml"),
    ),
    (
        "ca-ab-hgdg-camion.toml",
        include_str!("../vehicles/ca-ab-hgdg-camion.toml"),
    ),
    (
        "ca-ab-hgdg-bus-urbano.toml",
        include_str!("../vehicles/ca-ab-hgdg-bus-urbano.toml"),
    ),
    (
        "ca-ab-hgdg-bus-articulado.toml",
        include_str!("../vehicles/ca-ab-hgdg-bus-articulado.toml"),
    ),
    (
        "ca-ab-hgdg-bus-interurbano.toml",
        include_str!("../vehicles/ca-ab-hgdg-bus-interurbano.toml"),
    ),
    (
        "ca-ab-hgdg-semirremolque-wb12.toml",
        include_str!("../vehicles/ca-ab-hgdg-semirremolque-wb12.toml"),
    ),
    (
        "ca-ab-hgdg-semirremolque-wb15.toml",
        include_str!("../vehicles/ca-ab-hgdg-semirremolque-wb15.toml"),
    ),
    (
        "ca-ab-hgdg-semirremolque-wb17.toml",
        include_str!("../vehicles/ca-ab-hgdg-semirremolque-wb17.toml"),
    ),
    (
        "ca-ab-hgdg-semirremolque-wb21.toml",
        include_str!("../vehicles/ca-ab-hgdg-semirremolque-wb21.toml"),
    ),
    (
        "ca-ab-hgdg-bitren-wb23.toml",
        include_str!("../vehicles/ca-ab-hgdg-bitren-wb23.toml"),
    ),
    (
        "ca-ab-hgdg-doble-wb28.toml",
        include_str!("../vehicles/ca-ab-hgdg-doble-wb28.toml"),
    ),
    (
        "ca-ab-hgdg-triple-wb33.toml",
        include_str!("../vehicles/ca-ab-hgdg-triple-wb33.toml"),
    ),
    (
        "ca-ab-hgdg-doble-wb36.toml",
        include_str!("../vehicles/ca-ab-hgdg-doble-wb36.toml"),
    ),
    (
        "ca-ab-hgdg-tracto-maderero.toml",
        include_str!("../vehicles/ca-ab-hgdg-tracto-maderero.toml"),
    ),
    (
        "ca-on-mto-bus.toml",
        include_str!("../vehicles/ca-on-mto-bus.toml"),
    ),
    (
        "ca-on-mto-semirremolque-wb15.toml",
        include_str!("../vehicles/ca-on-mto-semirremolque-wb15.toml"),
    ),
    (
        "ca-on-mto-semirremolque-wb175.toml",
        include_str!("../vehicles/ca-on-mto-semirremolque-wb175.toml"),
    ),
    (
        "ca-on-mto-semirremolque-wb205.toml",
        include_str!("../vehicles/ca-on-mto-semirremolque-wb205.toml"),
    ),
    (
        "ca-on-mto-doble-lcv.toml",
        include_str!("../vehicles/ca-on-mto-doble-lcv.toml"),
    ),
    (
        "tz-rgdm-automovil.toml",
        include_str!("../vehicles/tz-rgdm-automovil.toml"),
    ),
    (
        "tz-rgdm-camion.toml",
        include_str!("../vehicles/tz-rgdm-camion.toml"),
    ),
    (
        "tz-rgdm-bus.toml",
        include_str!("../vehicles/tz-rgdm-bus.toml"),
    ),
    (
        "tz-rgdm-camion-remolque.toml",
        include_str!("../vehicles/tz-rgdm-camion-remolque.toml"),
    ),
    (
        "tz-rgdm-semirremolque.toml",
        include_str!("../vehicles/tz-rgdm-semirremolque.toml"),
    ),
    (
        "zm-rda-automovil.toml",
        include_str!("../vehicles/zm-rda-automovil.toml"),
    ),
    (
        "zm-rda-utilitario.toml",
        include_str!("../vehicles/zm-rda-utilitario.toml"),
    ),
    (
        "zm-rda-camion-11.toml",
        include_str!("../vehicles/zm-rda-camion-11.toml"),
    ),
    (
        "zm-rda-camion-9.toml",
        include_str!("../vehicles/zm-rda-camion-9.toml"),
    ),
    (
        "zm-rda-bus.toml",
        include_str!("../vehicles/zm-rda-bus.toml"),
    ),
    (
        "ng-fmw-automovil.toml",
        include_str!("../vehicles/ng-fmw-automovil.toml"),
    ),
    (
        "ng-fmw-camion.toml",
        include_str!("../vehicles/ng-fmw-camion.toml"),
    ),
    (
        "ng-fmw-bus.toml",
        include_str!("../vehicles/ng-fmw-bus.toml"),
    ),
    (
        "ng-fmw-semirremolque.toml",
        include_str!("../vehicles/ng-fmw-semirremolque.toml"),
    ),
    (
        "mw-lvrm-automovil.toml",
        include_str!("../vehicles/mw-lvrm-automovil.toml"),
    ),
    (
        "mw-lvrm-camion.toml",
        include_str!("../vehicles/mw-lvrm-camion.toml"),
    ),
    (
        "mw-lvrm-bus.toml",
        include_str!("../vehicles/mw-lvrm-bus.toml"),
    ),
    (
        "la-rdm-camion.toml",
        include_str!("../vehicles/la-rdm-camion.toml"),
    ),
    (
        "la-rdm-bus-3-ejes.toml",
        include_str!("../vehicles/la-rdm-bus-3-ejes.toml"),
    ),
    (
        "la-rdm-semirremolque-wb12.toml",
        include_str!("../vehicles/la-rdm-semirremolque-wb12.toml"),
    ),
    (
        "la-rdm-semirremolque-wb15.toml",
        include_str!("../vehicles/la-rdm-semirremolque-wb15.toml"),
    ),
    (
        "lt-r3601-automovil.toml",
        include_str!("../vehicles/lt-r3601-automovil.toml"),
    ),
    (
        "lt-r3601-furgon.toml",
        include_str!("../vehicles/lt-r3601-furgon.toml"),
    ),
    (
        "lt-r3601-camion-3-ejes.toml",
        include_str!("../vehicles/lt-r3601-camion-3-ejes.toml"),
    ),
    (
        "lt-r3601-recolector-2-ejes.toml",
        include_str!("../vehicles/lt-r3601-recolector-2-ejes.toml"),
    ),
    (
        "lt-r3601-recolector-3-ejes.toml",
        include_str!("../vehicles/lt-r3601-recolector-3-ejes.toml"),
    ),
    (
        "lt-r3601-camion-remolque.toml",
        include_str!("../vehicles/lt-r3601-camion-remolque.toml"),
    ),
    (
        "lt-r3601-semirremolque.toml",
        include_str!("../vehicles/lt-r3601-semirremolque.toml"),
    ),
    (
        "lt-r3601-bus-turismo.toml",
        include_str!("../vehicles/lt-r3601-bus-turismo.toml"),
    ),
    (
        "lt-r3601-bus-2-pisos.toml",
        include_str!("../vehicles/lt-r3601-bus-2-pisos.toml"),
    ),
    (
        "lt-r3601-bus-urbano.toml",
        include_str!("../vehicles/lt-r3601-bus-urbano.toml"),
    ),
    (
        "lt-r3601-bus-articulado.toml",
        include_str!("../vehicles/lt-r3601-bus-articulado.toml"),
    ),
    (
        "et-era-utilitario.toml",
        include_str!("../vehicles/et-era-utilitario.toml"),
    ),
    (
        "et-era-camion.toml",
        include_str!("../vehicles/et-era-camion.toml"),
    ),
    (
        "et-era-bus.toml",
        include_str!("../vehicles/et-era-bus.toml"),
    ),
    (
        "et-era-semirremolque.toml",
        include_str!("../vehicles/et-era-semirremolque.toml"),
    ),
    (
        "ug-urdm-utilitario.toml",
        include_str!("../vehicles/ug-urdm-utilitario.toml"),
    ),
    (
        "ug-urdm-camion.toml",
        include_str!("../vehicles/ug-urdm-camion.toml"),
    ),
    (
        "ug-urdm-bus.toml",
        include_str!("../vehicles/ug-urdm-bus.toml"),
    ),
    (
        "ug-urdm-semirremolque-17.toml",
        include_str!("../vehicles/ug-urdm-semirremolque-17.toml"),
    ),
    (
        "ug-urdm-semirremolque-21.toml",
        include_str!("../vehicles/ug-urdm-semirremolque-21.toml"),
    ),
    (
        "ug-urdm-automovil.toml",
        include_str!("../vehicles/ug-urdm-automovil.toml"),
    ),
    (
        "sl-slra-bus.toml",
        include_str!("../vehicles/sl-slra-bus.toml"),
    ),
    (
        "sl-slra-camion.toml",
        include_str!("../vehicles/sl-slra-camion.toml"),
    ),
    (
        "sl-slra-semirremolque.toml",
        include_str!("../vehicles/sl-slra-semirremolque.toml"),
    ),
    (
        "lr-mpw-bus.toml",
        include_str!("../vehicles/lr-mpw-bus.toml"),
    ),
    (
        "lr-mpw-camion.toml",
        include_str!("../vehicles/lr-mpw-camion.toml"),
    ),
    (
        "ss-mrb-utilitario.toml",
        include_str!("../vehicles/ss-mrb-utilitario.toml"),
    ),
    (
        "ss-mrb-camion.toml",
        include_str!("../vehicles/ss-mrb-camion.toml"),
    ),
    (
        "ss-mrb-bus.toml",
        include_str!("../vehicles/ss-mrb-bus.toml"),
    ),
    (
        "ss-mrb-semirremolque.toml",
        include_str!("../vehicles/ss-mrb-semirremolque.toml"),
    ),
];

macro_rules! vehicle_files {
    ($($name:literal),+ $(,)?) => {
        [$(($name, include_str!(concat!("../vehicles/", $name)))),+]
    };
}

/// Fichas comerciales agrupadas por tipo de vehículo.
const COMMERCIAL_FILES: [(&str, &str); 64] = vehicle_files![
    "ficha-automovil-toyota-auris.toml",
    "ficha-automovil-toyota-aygo-x.toml",
    "ficha-automovil-toyota-corolla-hatch-2023.toml",
    "ficha-automovil-toyota-corolla-touring-2023.toml",
    "ficha-automovil-toyota-gt86-2017.toml",
    "ficha-automovil-toyota-prius-2021.toml",
    "ficha-automovil-toyota-yaris-2022.toml",
    "ficha-bicicleta.toml",
    "ficha-bus-alexander-dennis-enviro200-108.toml",
    "ficha-bus-alexander-dennis-enviro200-89.toml",
    "ficha-bus-alexander-dennis-enviro400-115.toml",
    "ficha-bus-alexander-dennis-enviro400ev.toml",
    "ficha-bus-alexander-dennis-enviro400ev-londres.toml",
    "ficha-bus-bluebus-12.toml",
    "ficha-bus-eletra-basico-piso-alto.toml",
    "ficha-bus-eletra-basico-piso-baixo.toml",
    "ficha-bus-eletra-escolar.toml",
    "ficha-bus-fuso-aero-star-mp38fkfw.toml",
    "ficha-bus-fuso-aero-star-mp38fmfw.toml",
    "ficha-bus-fuso-rosa-lwb-standard.toml",
    "ficha-bus-fuso-rosa-swb-22.toml",
    "ficha-bus-heuliez-gx-337-elec.toml",
    "ficha-bus-heuliez-gx-437-elec.toml",
    "ficha-bus-irizar-ie-bus-12.toml",
    "ficha-bus-irizar-ie-tram-12.toml",
    "ficha-bus-irizar-ie-tram-18.toml",
    "ficha-bus-isuzu-erga-ev-lv828l1.toml",
    "ficha-bus-isuzu-erga-lv290n5.toml",
    "ficha-bus-isuzu-erga-lv290q5.toml",
    "ficha-bus-isuzu-erga-mio-lr290j6.toml",
    "ficha-bus-iveco-urbanway-12-gnc.toml",
    "ficha-bus-iveco-urbanway-18-gnc.toml",
    "ficha-bus-marcopolo-paradiso-1800dd.toml",
    "ficha-bus-menarini-citymood-10.toml",
    "ficha-bus-menarini-citymood-12.toml",
    "ficha-bus-menarini-citymood-12e.toml",
    "ficha-bus-menarini-citymood-18.toml",
    "ficha-bus-mercedes-benz-citaro-k.toml",
    "ficha-bus-mercedes-benz-ecitaro.toml",
    "ficha-bus-mercedes-benz-ecitaro-g.toml",
    "ficha-bus-toyota-sora-yv828la.toml",
    "ficha-bus-volvo-7900-electric-articulated-18.toml",
    "ficha-bus-volvo-access-euro-6.toml",
    "ficha-bus-volvo-procity-euro-6.toml",
    "ficha-bus-wrightbus-new-routemaster.toml",
    "ficha-bus-wrightbus-streetdeck-106.toml",
    "ficha-camion-hino-300-616-tolva-2525.toml",
    "ficha-camion-hino-300-717-tolva.toml",
    "ficha-camion-mixer-arocs-3236.toml",
    "ficha-camion-recolector-econic-faun.toml",
    "ficha-furgon-iveco-daily-42s-3520-2026.toml",
    "ficha-furgon-iveco-daily-42s-4100-2026.toml",
    "ficha-moto-honda-crf250l.toml",
    "ficha-moto-honda-pcx160.toml",
    "ficha-moto-yamaha-mt03.toml",
    "ficha-pickup-ford-f150-xl-2024.toml",
    "ficha-pickup-toyota-hilux-hl3.toml",
    "ficha-sedan-toyota-camry-2002.toml",
    "ficha-suv-toyota-chr-2024.toml",
    "ficha-suv-toyota-highlander-2021.toml",
    "ficha-suv-toyota-land-cruiser-48v-2026.toml",
    "ficha-suv-toyota-rav4-hybrid.toml",
    "ficha-tracto-hino-ss-2848.toml",
    "ficha-triciclo-honda-gyro-canopy.toml",
];

/// Fichas de vehículos especiales: minería, grúa, bomberos, maquinaria de obra y municipal.
const SPECIAL_FILES: [(&str, &str); 20] = vehicle_files![
    "ficha-ambulancia-sprinter-419.toml",
    "ficha-barredora-schmidt-swingo-200.toml",
    "ficha-bomberos-rosenbauer-l32a-xs.toml",
    "ficha-bomberos-unimog-u5023-varus.toml",
    "ficha-camabaja-tracto-fontaine-55t.toml",
    "ficha-cargador-cat-950gc.toml",
    "ficha-dumper-cat-745.toml",
    "ficha-excavadora-cat-320.toml",
    "ficha-grua-tadano-gr-500exl.toml",
    "ficha-horquilla-linde-h25d.toml",
    "ficha-manipulador-manitou-mt-625-h.toml",
    "ficha-minero-cat-777-05.toml",
    "ficha-minero-cat-798-ac.toml",
    "ficha-minero-epiroc-st14.toml",
    "ficha-minicargador-bobcat-s650.toml",
    "ficha-motoniveladora-cat-140.toml",
    "ficha-portuario-kalmar-drg450.toml",
    "ficha-retroexcavadora-case-580n-s2.toml",
    "ficha-retroexcavadora-deere-310sl.toml",
    "ficha-rodillo-dynapac-cc1400-vi.toml",
];

/// Lee y valida un vehículo; el error nombra el archivo y el campo.
fn parse(file_name: &str, text: &str) -> Result<Vehicle, FileError> {
    let error = |problem| FileError {
        file: file_name.to_string(),
        problem,
    };
    let vehicle: Vehicle = toml::from_str(text).map_err(|e| error(toml_error(text, &e)))?;
    vehicle
        .validate()
        .map_err(|e| error(FileProblem::Invalid(e)))?;
    Ok(vehicle)
}

/// El texto entre `open` y el siguiente `close` de `text`, si empieza por `open`.
fn quoted<'a>(text: &'a str, open: &str, close: char) -> Option<&'a str> {
    let rest = text.strip_prefix(open)?;
    rest.split(close).next()
}

/// Un error de lectura del TOML de `text`: la línea y qué pasa, con el
/// nombre del campo cuando el error lo da (el texto del lector no llega al
/// usuario).
fn toml_error(text: &str, error: &toml::de::Error) -> FileProblem {
    let message = error.message();
    let what = if let Some(field) = quoted(message, "missing field `", '`') {
        TomlProblem::MissingField(field.to_string())
    } else if let Some(field) = quoted(message, "duplicate key `", '`') {
        TomlProblem::DuplicateKey(field.to_string())
    } else if message.starts_with("invalid type") {
        if message.contains("expected f64") || message.contains("expected a number") {
            TomlProblem::NotANumber
        } else {
            TomlProblem::WrongType
        }
    } else if let Some(value) = quoted(message, "unknown variant `", '`') {
        TomlProblem::UnknownValue(value.to_string())
    } else {
        TomlProblem::Malformed
    };
    let line = error
        .span()
        .map(|span| text.get(..span.start).unwrap_or(text).matches('\n').count() + 1);
    FileProblem::Toml { line, what }
}

/// Vehículos incluidos, leídos y validados una sola vez: son cientos de
/// archivos. Uno inválido se omite en vez de abortar; una prueba comprueba que
/// todos son válidos.
pub fn builtin() -> Vec<Vehicle> {
    static VEHICLES: OnceLock<Vec<Vehicle>> = OnceLock::new();
    let read = || {
        BUILTIN_FILES
            .iter()
            .chain(&COMMERCIAL_FILES)
            .chain(&SPECIAL_FILES)
            .filter_map(|(name, text)| parse(name, text).ok())
            .collect()
    };
    VEHICLES.get_or_init(read).clone()
}

/// Un vehículo incluido: su id, su nombre y el largo de cada unidad (m).
type Named = (String, String, Vec<f64>);

/// Los ids, los nombres y los largos de los vehículos incluidos, leídos una
/// sola vez.
fn builtin_names() -> &'static [Named] {
    static NAMES: OnceLock<Vec<Named>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let lengths = |v: &Vehicle| v.units.iter().map(|u| u.length).collect();
        builtin()
            .into_iter()
            .map(|v| (v.id.clone(), v.name.clone(), lengths(&v)))
            .collect()
    })
}

/// El nombre del vehículo incluido `id`, el `name` de su ficha, o `None` si
/// `id` no es de la biblioteca.
pub fn builtin_name(id: &str) -> Option<&'static str> {
    builtin_names()
        .iter()
        .find(|(included, ..)| included == id)
        .map(|(_, name, _)| name.as_str())
}

/// Si las unidades de `vehicle` miden lo que las del vehículo incluido `id`;
/// uno sin remolques trae solo las primeras. No es así en uno que guardó una
/// versión anterior y cuya ficha se corrigió después.
pub fn has_builtin_lengths(vehicle: &Vehicle, id: &str) -> bool {
    builtin_names()
        .iter()
        .find(|(included, ..)| included == id)
        .is_some_and(|(_, _, lengths)| {
            let mut pairs = vehicle.units.iter().zip(lengths);
            pairs.all(|(unit, length)| (unit.length - length).abs() < 0.0005)
        })
}

/// El id del vehículo incluido del que sale `vehicle`: el suyo si es de la
/// biblioteca (sin remolques, el del completo) y, en una copia, el que
/// nombra entre comillas la fuente que agrega cada copia, «copia de «id» …»
/// o `copy of "id" …`, desde la copia más reciente. La copia de una copia
/// nombra también el incluido, así que la cadena no se corta aunque una copia
/// posterior quite la fuente de una anterior. `None` si no sale de ninguno.
pub fn origin(vehicle: &Vehicle) -> Option<&'static str> {
    let included = |name: &str| {
        let name = name.strip_suffix(UNCOUPLED_ID_SUFFIX).unwrap_or(name);
        builtin_names()
            .iter()
            .find(|(id, ..)| id == name)
            .map(|(id, ..)| id.as_str())
    };
    included(&vehicle.id).or_else(|| {
        vehicle
            .sources
            .iter()
            .rev()
            .flat_map(|source| quoted_names(&source.locator))
            .find_map(included)
    })
}

/// Los textos entre comillas de `text`, angulares o rectas.
fn quoted_names(text: &str) -> impl Iterator<Item = &str> {
    let angled = text
        .split('«')
        .skip(1)
        .filter_map(|rest| rest.split_once('»').map(|(inside, _)| inside));
    let straight = text.split('"').skip(1).step_by(2);
    angled.chain(straight)
}

/// Vehículos válidos de `dir` (archivos `.toml`, en orden alfabético), cada
/// uno con el nombre de su archivo, y un error por cada archivo rechazado.
/// Una carpeta inexistente es una biblioteca vacía.
pub fn load_dir_named(dir: &Path) -> (Vec<(String, Vehicle)>, Vec<FileError>) {
    let mut vehicles = Vec::new();
    let mut errors = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (vehicles, errors),
        Err(e) => {
            errors.push(FileError {
                file: dir.display().to_string(),
                problem: FileProblem::ReadDir(io_why(&e)),
            });
            return (vehicles, errors);
        }
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("toml"))
        })
        .collect();
    files.sort();
    for path in files {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        match fs::read_to_string(&path) {
            Ok(text) => match parse(&name, &text) {
                Ok(v) => vehicles.push((name.clone(), v)),
                Err(e) => errors.push(e),
            },
            Err(e) => errors.push(FileError {
                file: name,
                problem: FileProblem::Read(io_why(&e)),
            }),
        }
    }
    (vehicles, errors)
}

/// Carpeta de vehículos del usuario: `%LOCALAPPDATA%\steerline-ocs\vehicles`
/// o `~/.local/share/steerline-ocs/vehicles`.
pub fn user_dir() -> Option<PathBuf> {
    let base = match std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        Some(local) => PathBuf::from(local),
        None => PathBuf::from(std::env::var_os("HOME").filter(|v| !v.is_empty())?)
            .join(".local")
            .join("share"),
    };
    Some(base.join("steerline-ocs").join("vehicles"))
}

/// Un id sirve de nombre de archivo si tiene letras ASCII, dígitos, `-` o `_`
/// y no es un nombre que Windows reserva para un dispositivo (`con`, `nul`,
/// `com1`…), con el que no se puede crear un archivo.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !is_reserved_on_windows(id)
}

/// Si Windows reserva `id` para un dispositivo (`con`, `prn`, `aux`, `nul`,
/// `com0`…`com9`, `lpt0`…`lpt9`), sin importar mayúsculas.
pub fn is_reserved_on_windows(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    match id.as_str() {
        "con" | "prn" | "aux" | "nul" => true,
        _ => {
            (id.starts_with("com") || id.starts_with("lpt"))
                && id.len() == 4
                && id.as_bytes()[3].is_ascii_digit()
        }
    }
}

/// Por qué falló una operación del sistema de archivos (el texto del
/// sistema operativo, con su «(os error N)», no llega al usuario).
fn io_why(e: &io::Error) -> IoProblem {
    match e.kind() {
        io::ErrorKind::NotFound => IoProblem::NotFound,
        io::ErrorKind::PermissionDenied => IoProblem::PermissionDenied,
        io::ErrorKind::AlreadyExists => IoProblem::AlreadyExists,
        io::ErrorKind::NotADirectory => IoProblem::NotADirectory,
        io::ErrorKind::IsADirectory => IoProblem::IsADirectory,
        io::ErrorKind::StorageFull => IoProblem::StorageFull,
        io::ErrorKind::ReadOnlyFilesystem => IoProblem::ReadOnly,
        io::ErrorKind::InvalidData => IoProblem::NotUtf8,
        _ => IoProblem::Other(e.raw_os_error()),
    }
}

/// Deja `temp` también como `path` sin reemplazar nunca un archivo que ya
/// exista, aunque haya aparecido después de comprobarlo: un enlace nuevo
/// falla con `AlreadyExists`. Donde el disco no admite enlaces se renombra,
/// sin esa garantía. Quitar `temp` queda a quien llama.
fn place(temp: &Path, path: &Path) -> io::Result<()> {
    match fs::hard_link(temp, path) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => fs::rename(temp, path),
        linked => linked,
    }
}

/// Guarda `v` en `dir` como `<id>.toml` y devuelve la ruta. Valida antes de
/// escribir, crea la carpeta si falta y no reemplaza un archivo existente. Se
/// escribe a un archivo temporal que se renombra al final, así que un corte
/// nunca deja un archivo a medias entre los vehículos.
pub fn save_user(dir: &Path, v: &Vehicle) -> Result<PathBuf, SaveError> {
    if is_reserved_on_windows(&v.id) {
        return Err(SaveError::ReservedId(v.id.clone()));
    }
    if !is_valid_id(&v.id) {
        return Err(SaveError::InvalidId(v.id.clone()));
    }
    v.validate().map_err(|error| SaveError::Invalid {
        id: v.id.clone(),
        error,
    })?;
    let text = toml::to_string_pretty(v).map_err(|e| SaveError::Serialize {
        id: v.id.clone(),
        message: e.to_string(),
    })?;
    let path = dir.join(format!("{}.toml", v.id));
    if path.exists() {
        return Err(SaveError::Exists(path));
    }
    fs::create_dir_all(dir).map_err(|e| SaveError::CreateDir {
        dir: dir.to_path_buf(),
        why: io_why(&e),
    })?;
    // Sin extensión `.toml`: `load_dir_named` no lo toma por un vehículo.
    let temp = dir.join(format!(".{}.tmp", v.id));
    if let Err(e) = fs::write(&temp, text) {
        let _ = fs::remove_file(&temp);
        return Err(SaveError::Write {
            path: temp,
            why: io_why(&e),
        });
    }
    let placed = place(&temp, &path);
    let _ = fs::remove_file(&temp);
    placed.map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => SaveError::Exists(path.clone()),
        _ => SaveError::Write {
            path: path.clone(),
            why: io_why(&e),
        },
    })?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `place` nunca reemplaza un archivo que ya existe, aunque haya
    /// aparecido después de comprobarlo, y deja el temporal a quien llama.
    #[test]
    fn placing_never_replaces_an_existing_file() {
        let dir = std::env::temp_dir().join(format!("steerline-place-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (temp, path) = (dir.join(".v.tmp"), dir.join("v.toml"));
        fs::write(&temp, "nuevo").unwrap();
        fs::write(&path, "de otro").unwrap();
        let error = place(&temp, &path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(&path).unwrap(), "de otro");
        fs::remove_file(&path).unwrap();
        place(&temp, &path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "nuevo");
        let _ = fs::remove_dir_all(&dir);
    }

    /// El nombre de un vehículo incluido, por su id, es el de su ficha; un id
    /// que no es de la biblioteca (uno del usuario, o el de un vehículo sin
    /// remolques) no tiene.
    #[test]
    fn an_included_vehicle_is_named_by_its_id() {
        for v in builtin() {
            assert_eq!(builtin_name(&v.id), Some(v.name.as_str()), "{}", v.id);
        }
        assert_eq!(builtin_name("propio-mi-bus"), None);
        assert_eq!(builtin_name("aashto-wb-19-sin-remolque"), None);
    }

    #[test]
    fn no_builtin_file_is_dropped() {
        for (name, text) in BUILTIN_FILES
            .iter()
            .chain(&COMMERCIAL_FILES)
            .chain(&SPECIAL_FILES)
        {
            if let Err(e) = parse(name, text) {
                panic!("{e}");
            }
        }
        assert_eq!(
            builtin().len(),
            BUILTIN_FILES.len() + COMMERCIAL_FILES.len() + SPECIAL_FILES.len()
        );
    }
}
