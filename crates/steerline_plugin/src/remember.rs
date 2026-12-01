//! El vehículo actual se recuerda entre sesiones de OCS en un archivo de
//! texto con su id, junto a la carpeta de vehículos del usuario.

use std::fs;
use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%\steerline-ocs\vehiculo-actual.txt` o
/// `~/.local/share/steerline-ocs/vehiculo-actual.txt`.
pub fn path() -> Option<PathBuf> {
    let vehicles = steerline_engine::library::user_dir()?;
    Some(vehicles.parent()?.join("vehiculo-actual.txt"))
}

/// El id guardado en `path`, si hay uno que sirva de id.
pub fn read(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let id = text.trim();
    crate::rear_steering::valid_selection(id).then(|| id.to_string())
}

/// Guarda `id` en `path`; crea la carpeta si falta.
pub fn write(path: &Path, id: &str) -> Result<(), String> {
    // Se escribe a un temporal que luego reemplaza al archivo, para que otro
    // OCS que lo lea al mismo tiempo nunca lo encuentre a medias.
    let temp = path.with_extension("txt.tmp");
    let saved = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&temp, format!("{id}\n")))
        .and_then(|()| fs::rename(&temp, path));
    saved.map_err(|_| {
        let _ = fs::remove_file(&temp);
        tr!("remember", "not-saved", path = path.display().to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("steerline-remember-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn an_id_is_written_and_read_back() {
        let dir = scratch("round-trip");
        let file = dir.join("sub").join("vehiculo-actual.txt");
        write(&file, "yutong-e9").unwrap();
        assert_eq!(read(&file).as_deref(), Some("yutong-e9"));
        write(&file, "mercedes-benz-o500u").unwrap();
        assert_eq!(read(&file).as_deref(), Some("mercedes-benz-o500u"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_or_unusable_file_remembers_nothing() {
        let dir = scratch("unusable");
        let file = dir.join("vehiculo-actual.txt");
        assert_eq!(read(&file), None);
        fs::create_dir_all(&dir).unwrap();
        for text in ["", "   \n", "../fuera", "con espacio", "nul"] {
            fs::write(&file, text).unwrap();
            assert_eq!(read(&file), None, "{text:?}");
        }
        fs::write(&file, "  yutong-e12\r\n").unwrap();
        assert_eq!(read(&file).as_deref(), Some("yutong-e12"));
        let _ = fs::remove_dir_all(&dir);
    }
}
