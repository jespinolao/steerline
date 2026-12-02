//! La norma de la fricción lateral del dibujo: la tabla de la que «Simular»
//! y «Perfil» toman la fricción cuando su casilla queda vacía.
//!
//! Lo elegido en Configuración (`STLN CONFIGURACION`) se guarda en el
//! dibujo, en el registro `STANDARD` del diccionario `STEERLINE/SETTINGS`,
//! junto al de las unidades, y como predeterminado del usuario en `FILE`,
//! junto al archivo del vehículo actual. Un dibujo sin norma guardada, o con
//! una que no se puede leer, toma el predeterminado; sin predeterminado, MOP,
//! la tabla que había antes de las normas. Cada simulación y cada perfil
//! guardan su norma: cambiar la del dibujo no cambia lo ya dibujado.
use std::fs;
use std::path::Path;

use codec::objects::{XRecordEntry, XRecordValue};
use serde::Serialize;
use steerline_engine::side_friction::Standard;

use crate::store::XRecordStore;

/// El archivo del predeterminado del usuario, junto al del vehículo actual.
pub const FILE: &str = "norma.txt";

/// Diccionario del dibujo donde vive la configuración de Steerline.
const DICTIONARY: [&str; 2] = ["STEERLINE", "SETTINGS"];
/// Nombre del registro de la norma en `DICTIONARY`.
const RECORD: &str = "STANDARD";
/// Versión del formato del registro.
const VERSION: u32 = 1;
/// Código de grupo del texto de cada entrada.
const TEXT_CODE: i32 = 1;

/// Lo que guarda el registro.
#[derive(Serialize)]
struct Stored {
    version: u32,
    standard: Standard,
}

/// La norma guardada en el dibujo: `None` si no hay ninguna, o por qué no
/// se puede leer.
pub fn load<S: XRecordStore + ?Sized>(store: &S) -> Result<Option<Standard>, String> {
    let Ok(entries) = store.read(&DICTIONARY, RECORD) else {
        return Ok(None);
    };
    let mut json = String::new();
    for entry in &entries {
        match &entry.value {
            XRecordValue::String(text) if entry.code == TEXT_CODE => json.push_str(text),
            _ => return Err(tr!("record", "unknown-format")),
        }
    }
    let value: serde_json::Value =
        serde_json::from_str(&json).map_err(|_| tr!("record", "cut-or-invalid"))?;
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(v) if v > u64::from(VERSION) => Err(tr!(
            "record",
            "newer",
            version = v.to_string(),
            known = VERSION.to_string()
        )),
        Some(_) => value
            .get("standard")
            .and_then(serde_json::Value::as_str)
            .and_then(Standard::from_id)
            .map(Some)
            .ok_or_else(|| tr!("record", "missing-data")),
        None => Err(tr!("record", "no-version")),
    }
}

/// Guarda `standard` en el dibujo: crea su registro o reemplaza el que hay.
pub fn save<S: XRecordStore + ?Sized>(store: &mut S, standard: Standard) -> Result<(), String> {
    let stored = Stored {
        version: VERSION,
        standard,
    };
    // Datos propios, sin claves no textuales ni números: no falla.
    let json = serde_json::to_string(&stored).expect("la norma siempre se serializa");
    let entries = vec![XRecordEntry::string(TEXT_CODE, &json)];
    if store.read(&DICTIONARY, RECORD).is_ok() {
        store.update(&DICTIONARY, RECORD, entries)
    } else {
        store.create(&DICTIONARY, RECORD, entries)
    }
}

/// La norma del dibujo `store`: la guardada o, si no hay una que se pueda
/// leer, `default`.
pub fn of_drawing<S: XRecordStore + ?Sized>(store: &S, default: Standard) -> Standard {
    load(store).ok().flatten().unwrap_or(default)
}

/// El predeterminado guardado en `path`, si dice una norma.
pub fn read_default(path: &Path) -> Option<Standard> {
    Standard::from_id(fs::read_to_string(path).ok()?.trim())
}

/// Guarda `standard` como predeterminado en `path`; crea la carpeta si falta.
pub fn write_default(path: &Path, standard: Standard) -> std::io::Result<()> {
    // Se escribe a un temporal que luego reemplaza al archivo, para que otro
    // OCS que lo lea al mismo tiempo nunca lo encuentre a medias.
    let temp = path.with_extension("txt.tmp");
    let saved = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&temp, format!("{}\n", standard.id())))
        .and_then(|()| fs::rename(&temp, path));
    if saved.is_err() {
        let _ = fs::remove_file(&temp);
    }
    saved
}

/// Cómo se nombra en la lista de Configuración: «MOP (Chile)», «AASHTO
/// (EE. UU.)», «Norma 3.1-IC (España)», «Sétra 2006, confort (Francia)»,
/// «道路構造令の解説 (Japón)» o «도로구조규칙 해설 (Corea)».
pub fn option_name(standard: Standard) -> String {
    match standard {
        Standard::Mop => tr!("standard", "mop"),
        Standard::Aashto => tr!("standard", "aashto"),
        Standard::Es31Ic => tr!("standard", "es-3-1-ic"),
        Standard::FrSetra2006 => tr!("standard", "fr-setra-2006"),
        Standard::JpKozorei => tr!("standard", "jp-kozorei"),
        Standard::KrGujo => tr!("standard", "kr-gujo"),
    }
}

/// Cómo se nombra en la nota del cuadro, en la ficha y en el perfil:
/// «MOP», «AASHTO», «3.1-IC», «Sétra 2006», «道路構造令の解説» o
/// «도로구조규칙 해설».
pub fn short_name(standard: Standard) -> String {
    match standard {
        Standard::Mop => tr!("standard", "mop-short"),
        Standard::Aashto => tr!("standard", "aashto-short"),
        Standard::Es31Ic => tr!("standard", "es-3-1-ic-short"),
        Standard::FrSetra2006 => tr!("standard", "fr-setra-2006-short"),
        Standard::JpKozorei => tr!("standard", "jp-kozorei-short"),
        Standard::KrGujo => tr!("standard", "kr-gujo-short"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("steerline-standard-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_drawing_without_a_standard_takes_the_default() {
        let doc = FakeDoc::with_insunits(6);
        assert_eq!(load(&doc), Ok(None));
        assert_eq!(of_drawing(&doc, Standard::Aashto), Standard::Aashto);
        assert_eq!(of_drawing(&doc, Standard::Mop), Standard::Mop);
    }

    #[test]
    fn a_saved_standard_reads_back_and_replaces_the_one_before() {
        let mut doc = FakeDoc::with_insunits(6);
        save(&mut doc, Standard::Aashto).unwrap();
        assert_eq!(load(&doc), Ok(Some(Standard::Aashto)));
        save(&mut doc, Standard::Es31Ic).unwrap();
        assert_eq!(load(&doc), Ok(Some(Standard::Es31Ic)));
        // Lo guardado manda sobre el predeterminado.
        assert_eq!(of_drawing(&doc, Standard::Mop), Standard::Es31Ic);
        // Junto a las unidades, sin tocarlas.
        assert_eq!(crate::units::load(&doc), Ok(crate::units::Choice::Drawing));
    }

    /// Un registro que no se puede leer no impide simular: rige el
    /// predeterminado, como con unas unidades que no se pueden leer.
    #[test]
    fn an_unreadable_standard_falls_back_to_the_default() {
        for text in [
            "{",
            r#"{"standard":"aashto"}"#,
            r#"{"version":1,"standard":"otra"}"#,
            r#"{"version":9,"standard":"aashto"}"#,
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            doc.create(
                &DICTIONARY,
                RECORD,
                vec![XRecordEntry::string(TEXT_CODE, text)],
            )
            .unwrap();
            assert!(load(&doc).is_err(), "{text}");
            assert_eq!(
                of_drawing(&doc, Standard::Aashto),
                Standard::Aashto,
                "{text}"
            );
        }
    }

    #[test]
    fn the_default_is_written_and_read_back() {
        let dir = scratch("default");
        let file = dir.join("sub").join(FILE);
        assert_eq!(read_default(&file), None);
        write_default(&file, Standard::Es31Ic).unwrap();
        assert_eq!(read_default(&file), Some(Standard::Es31Ic));
        write_default(&file, Standard::Aashto).unwrap();
        assert_eq!(read_default(&file), Some(Standard::Aashto));
        fs::write(&file, "otra\n").unwrap();
        assert_eq!(read_default(&file), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn each_standard_is_named_in_both_languages() {
        let names = |language| {
            crate::i18n::speaking(language, || {
                Standard::ALL.map(|s| (option_name(s), short_name(s)))
            })
        };
        assert_eq!(
            names(crate::i18n::Language::Spanish),
            [
                ("MOP (Chile)".to_string(), "MOP".to_string()),
                ("AASHTO (EE. UU.)".to_string(), "AASHTO".to_string()),
                ("Norma 3.1-IC (España)".to_string(), "3.1-IC".to_string()),
                (
                    "Sétra 2006, confort (Francia)".to_string(),
                    "Sétra 2006".to_string()
                ),
                (
                    "道路構造令の解説 (Japón)".to_string(),
                    "道路構造令の解説".to_string()
                ),
                (
                    "도로구조규칙 해설 (Corea)".to_string(),
                    "도로구조규칙 해설".to_string()
                ),
            ]
        );
        assert_eq!(
            names(crate::i18n::Language::English),
            [
                ("MOP (Chile)".to_string(), "MOP".to_string()),
                ("AASHTO (USA)".to_string(), "AASHTO".to_string()),
                ("Norma 3.1-IC (Spain)".to_string(), "3.1-IC".to_string()),
                (
                    "Sétra 2006, confort (France)".to_string(),
                    "Sétra 2006".to_string()
                ),
                (
                    "道路構造令の解説 (Japan)".to_string(),
                    "道路構造令の解説".to_string()
                ),
                (
                    "도로구조규칙 해설 (Korea)".to_string(),
                    "도로구조규칙 해설".to_string()
                ),
            ]
        );
    }
}
