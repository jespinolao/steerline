//! La biblioteca de una versión publicada carga como la carga OCS: su
//! ejecutor la abre, lee `ocs_plugin_api_version` antes que nada y luego toma
//! `ocs_plugin_run`.
//!
//! Corre en `release.yml`, en el sistema y la arquitectura de cada
//! biblioteca, con `STEERLINE_LIBRARY` en la biblioteca ya nombrada:
//!
//! ```text
//! STEERLINE_LIBRARY=dist/<biblioteca> cargo test --test release_library -- --ignored
//! ```

use std::ffi::c_char;
use std::path::{Path, PathBuf};

/// La biblioteca de `STEERLINE_LIBRARY`: la ruta tal cual si es absoluta, o
/// desde la raíz del repositorio, donde corre `release.yml`. La prueba corre
/// en la carpeta del paquete.
fn library_path() -> PathBuf {
    let given = std::env::var_os("STEERLINE_LIBRARY").expect("STEERLINE_LIBRARY");
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(given)
}

/// El nombre que busca el administrador de complementos de OCS en el sistema
/// y la arquitectura de esta prueba (`platform_suffix` y `external_lib_ext`).
fn release_name() -> String {
    use std::env::consts::{ARCH, DLL_EXTENSION, OS};
    format!("cl.steerline-{OS}-{ARCH}.{DLL_EXTENSION}")
}

/// La versión de la API que declara `plugin.toml`, la que compara OCS.
fn declared_api_version() -> u32 {
    include_str!("../../../plugin.toml")
        .lines()
        .find_map(|line| line.strip_prefix("api_version = "))
        .and_then(|version| version.trim().parse().ok())
        .expect("plugin.toml: api_version")
}

#[test]
#[ignore = "necesita STEERLINE_LIBRARY: corre en release.yml"]
fn the_release_library_loads_as_ocs_loads_it() {
    let path = library_path();
    // Una biblioteca de otra arquitectura que la de su nombre no cargaría
    // aquí.
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some(release_name().as_str()),
        "{}",
        path.display()
    );
    // SAFETY: es la biblioteca de Steerline, que OCS carga igual; cargarla
    // solo corre los inicializadores de Rust.
    let library = unsafe { libloading::Library::new(&path) }
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    // SAFETY: las firmas de los símbolos de `ocs_plugin_api::export_plugin!`.
    let version = unsafe { library.get::<extern "C" fn() -> u32>(b"ocs_plugin_api_version") }
        .expect("ocs_plugin_api_version");
    assert_eq!(version(), declared_api_version());
    unsafe { library.get::<extern "C" fn(*const c_char) -> i32>(b"ocs_plugin_run") }
        .expect("ocs_plugin_run");
}
