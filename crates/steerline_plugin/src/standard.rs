//! La norma de la fricción lateral del dibujo: la tabla de la que «Simular»
//! y «Perfil» toman la fricción cuando su casilla queda vacía.
//!
//! Lo elegido en Configuración (`STLN SETTINGS`) se guarda en el
//! dibujo, en el registro `STANDARD` del diccionario `STEERLINE/SETTINGS`,
//! junto al de las unidades, y como predeterminado del usuario en `FILE`,
//! junto al archivo del vehículo actual. Un dibujo sin norma guardada, o con
//! un registro dañado, toma el predeterminado; sin predeterminado, MOP, la
//! tabla que había antes de las normas. Una tabla que esta versión no conoce,
//! guardada por una más nueva, no se cambia en silencio por otra: Simular y
//! Perfil no empiezan y dan un error. Cada simulación y cada perfil guardan
//! su norma: cambiar la del dibujo no cambia lo ya dibujado.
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

/// Por qué no se puede leer la norma guardada en el dibujo.
#[derive(Debug, PartialEq)]
pub enum Unreadable {
    /// La guardó una versión más nueva de Steerline: un formato posterior, o
    /// una tabla que esta versión no conoce.
    Newer,
    /// El registro está dañado.
    Damaged,
}

/// La norma guardada en el dibujo: `None` si no hay ninguna, o por qué no
/// se puede leer.
pub fn load<S: XRecordStore + ?Sized>(store: &S) -> Result<Option<Standard>, Unreadable> {
    let Ok(entries) = store.read(&DICTIONARY, RECORD) else {
        return Ok(None);
    };
    let mut json = String::new();
    for entry in &entries {
        match &entry.value {
            XRecordValue::String(text) if entry.code == TEXT_CODE => json.push_str(text),
            _ => return Err(Unreadable::Damaged),
        }
    }
    let value: serde_json::Value = serde_json::from_str(&json).map_err(|_| Unreadable::Damaged)?;
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(v) if v > u64::from(VERSION) => Err(Unreadable::Newer),
        // Las tablas nuevas se agregan sin cambiar el formato: un nombre que
        // esta versión no conoce lo guardó una más nueva.
        Some(_) => match value.get("standard").and_then(serde_json::Value::as_str) {
            Some(id) => Standard::from_id(id).map(Some).ok_or(Unreadable::Newer),
            None => Err(Unreadable::Damaged),
        },
        None => Err(Unreadable::Damaged),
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

/// Deja `text` tal cual como el registro de la norma del dibujo, como lo
/// dejaría otra versión de Steerline o un registro dañado.
#[cfg(test)]
pub(crate) fn save_text<S: XRecordStore + ?Sized>(store: &mut S, text: &str) {
    store
        .create(
            &DICTIONARY,
            RECORD,
            vec![XRecordEntry::string(TEXT_CODE, text)],
        )
        .unwrap();
}

/// La norma del dibujo `store`: la guardada o, si no hay ninguna o su
/// registro está dañado, `default`. Una tabla que guardó una versión más
/// nueva es un error: con `default`, se simularía sin aviso con otra
/// fricción.
pub fn of_drawing<S: XRecordStore + ?Sized>(
    store: &S,
    default: Standard,
) -> Result<Standard, String> {
    match load(store) {
        Ok(saved) => Ok(saved.unwrap_or(default)),
        Err(Unreadable::Damaged) => Ok(default),
        Err(Unreadable::Newer) => Err(tr!("standard", "newer")),
    }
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

/// Cómo se nombra en la lista de Configuración: la norma y, entre paréntesis,
/// su país, como «MOP (Chile)», «AASHTO (EE. UU.)» o «RDM 1.3 (Kenia)».
pub fn option_name(standard: Standard) -> String {
    match standard {
        Standard::Mop => tr!("standard", "mop"),
        Standard::Aashto => tr!("standard", "aashto"),
        Standard::Es31Ic => tr!("standard", "es-3-1-ic"),
        Standard::FrSetra2006 => tr!("standard", "fr-setra-2006"),
        Standard::ItExtraurban => tr!("standard", "it-dm-2001-extraurbane"),
        Standard::ItUrban => tr!("standard", "it-dm-2001-urbane"),
        Standard::JpKozorei => tr!("standard", "jp-kozorei"),
        Standard::KrGujo => tr!("standard", "kr-gujo"),
        Standard::CnCjj37 => tr!("standard", "cn-cjj-37"),
        Standard::MxNom004 => tr!("standard", "mx-nom-004"),
        Standard::MxSct2018 => tr!("standard", "mx-sct-2018"),
        Standard::PeDg2018 => tr!("standard", "pe-dg-2018"),
        Standard::BrDner1999 => tr!("standard", "br-dner-1999"),
        Standard::AuMrwa2026 => tr!("standard", "au-mrwa-2026"),
        Standard::AuAustroads2026 => tr!("standard", "au-austroads-2026"),
        Standard::SeVgu2024 => tr!("standard", "se-vgu-2024"),
        Standard::FiLo30 => tr!("standard", "fi-lo-30"),
        Standard::PlWrd24 => tr!("standard", "pl-wr-d-24"),
        Standard::NoV120 => tr!("standard", "no-v120"),
        Standard::TwMotc2026 => tr!("standard", "tw-motc-2026"),
        Standard::DkVejregler2023 => tr!("standard", "dk-vejregler-2023"),
        Standard::CaBcMoti2019 => tr!("standard", "ca-bc-moti-2019"),
        Standard::KeRdm2025 => tr!("standard", "ke-rdm-2025"),
        Standard::PyMopc2019 => tr!("standard", "py-mopc-2019"),
        Standard::IdPdgj2021 => tr!("standard", "id-pdgj-2021"),
        Standard::IlHanchayot2020 => tr!("standard", "il-hanchayot-2020"),
        Standard::ZaRedBook2000 => tr!("standard", "za-red-book-2000"),
        Standard::GhRdg2023 => tr!("standard", "gh-rdg-2023"),
        Standard::HnSoptravi1996 => tr!("standard", "hn-soptravi-1996"),
        Standard::AmHhshn2022 => tr!("standard", "am-hhshn-2022"),
        Standard::MzAne2019 => tr!("standard", "mz-ane-2019"),
        Standard::UsCaHdm2023 => tr!("standard", "us-ca-hdm-2023"),
        Standard::TzRgdm2011 => tr!("standard", "tz-rgdm-2011"),
        Standard::ZmRda2019 => tr!("standard", "zm-rda-2019"),
        Standard::MwLvrm2020 => tr!("standard", "mw-lvrm-2020"),
        Standard::EtEra2013 => tr!("standard", "et-era-2013"),
        Standard::SsMrb2013 => tr!("standard", "ss-mrb-2013"),
    }
}

/// Cómo se nombra en la nota del cuadro, en la ficha y en el perfil: sin el
/// país, como «MOP», «AASHTO», «3.1-IC» o «RDM 1.3».
pub fn short_name(standard: Standard) -> String {
    match standard {
        Standard::Mop => tr!("standard", "mop-short"),
        Standard::Aashto => tr!("standard", "aashto-short"),
        Standard::Es31Ic => tr!("standard", "es-3-1-ic-short"),
        Standard::FrSetra2006 => tr!("standard", "fr-setra-2006-short"),
        Standard::ItExtraurban => tr!("standard", "it-dm-2001-extraurbane-short"),
        Standard::ItUrban => tr!("standard", "it-dm-2001-urbane-short"),
        Standard::JpKozorei => tr!("standard", "jp-kozorei-short"),
        Standard::KrGujo => tr!("standard", "kr-gujo-short"),
        Standard::CnCjj37 => tr!("standard", "cn-cjj-37-short"),
        Standard::MxNom004 => tr!("standard", "mx-nom-004-short"),
        Standard::MxSct2018 => tr!("standard", "mx-sct-2018-short"),
        Standard::PeDg2018 => tr!("standard", "pe-dg-2018-short"),
        Standard::BrDner1999 => tr!("standard", "br-dner-1999-short"),
        Standard::AuMrwa2026 => tr!("standard", "au-mrwa-2026-short"),
        Standard::AuAustroads2026 => tr!("standard", "au-austroads-2026-short"),
        Standard::SeVgu2024 => tr!("standard", "se-vgu-2024-short"),
        Standard::FiLo30 => tr!("standard", "fi-lo-30-short"),
        Standard::PlWrd24 => tr!("standard", "pl-wr-d-24-short"),
        Standard::NoV120 => tr!("standard", "no-v120-short"),
        Standard::TwMotc2026 => tr!("standard", "tw-motc-2026-short"),
        Standard::DkVejregler2023 => tr!("standard", "dk-vejregler-2023-short"),
        Standard::CaBcMoti2019 => tr!("standard", "ca-bc-moti-2019-short"),
        Standard::KeRdm2025 => tr!("standard", "ke-rdm-2025-short"),
        Standard::PyMopc2019 => tr!("standard", "py-mopc-2019-short"),
        Standard::IdPdgj2021 => tr!("standard", "id-pdgj-2021-short"),
        Standard::IlHanchayot2020 => tr!("standard", "il-hanchayot-2020-short"),
        Standard::ZaRedBook2000 => tr!("standard", "za-red-book-2000-short"),
        Standard::GhRdg2023 => tr!("standard", "gh-rdg-2023-short"),
        Standard::HnSoptravi1996 => tr!("standard", "hn-soptravi-1996-short"),
        Standard::AmHhshn2022 => tr!("standard", "am-hhshn-2022-short"),
        Standard::MzAne2019 => tr!("standard", "mz-ane-2019-short"),
        Standard::UsCaHdm2023 => tr!("standard", "us-ca-hdm-2023-short"),
        Standard::TzRgdm2011 => tr!("standard", "tz-rgdm-2011-short"),
        Standard::ZmRda2019 => tr!("standard", "zm-rda-2019-short"),
        Standard::MwLvrm2020 => tr!("standard", "mw-lvrm-2020-short"),
        Standard::EtEra2013 => tr!("standard", "et-era-2013-short"),
        Standard::SsMrb2013 => tr!("standard", "ss-mrb-2013-short"),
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
        assert_eq!(of_drawing(&doc, Standard::Aashto), Ok(Standard::Aashto));
        assert_eq!(of_drawing(&doc, Standard::Mop), Ok(Standard::Mop));
    }

    #[test]
    fn a_saved_standard_reads_back_and_replaces_the_one_before() {
        let mut doc = FakeDoc::with_insunits(6);
        save(&mut doc, Standard::Aashto).unwrap();
        assert_eq!(load(&doc), Ok(Some(Standard::Aashto)));
        save(&mut doc, Standard::Es31Ic).unwrap();
        assert_eq!(load(&doc), Ok(Some(Standard::Es31Ic)));
        // Lo guardado manda sobre el predeterminado.
        assert_eq!(of_drawing(&doc, Standard::Mop), Ok(Standard::Es31Ic));
        // Junto a las unidades, sin tocarlas.
        assert_eq!(crate::units::load(&doc), Ok(crate::units::Choice::Drawing));
    }

    /// Un registro dañado no impide simular: rige el predeterminado, como con
    /// unas unidades que no se pueden leer.
    #[test]
    fn a_damaged_standard_falls_back_to_the_default() {
        for text in [
            "{",
            r#"{"standard":"aashto"}"#,
            r#"{"version":1}"#,
            r#"{"version":1,"standard":5}"#,
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            save_text(&mut doc, text);
            assert_eq!(load(&doc), Err(Unreadable::Damaged), "{text}");
            assert_eq!(
                of_drawing(&doc, Standard::Aashto),
                Ok(Standard::Aashto),
                "{text}"
            );
        }
        // Una entrada con otro código que el del texto.
        let mut doc = FakeDoc::with_insunits(6);
        doc.create(
            &DICTIONARY,
            RECORD,
            vec![XRecordEntry::string(
                TEXT_CODE + 1,
                r#"{"version":1,"standard":"aashto"}"#,
            )],
        )
        .unwrap();
        assert_eq!(load(&doc), Err(Unreadable::Damaged));
        assert_eq!(of_drawing(&doc, Standard::Mop), Ok(Standard::Mop));
    }

    /// Una tabla que esta versión no conoce la guardó una más nueva: un
    /// nombre que no está en `Standard::ALL`, como las tablas que agrega una
    /// versión sin cambiar el formato, o un formato posterior. No se cambia
    /// en silencio por el predeterminado: es un error.
    #[test]
    fn a_table_saved_by_a_newer_steerline_is_an_error() {
        let newer =
            "La tabla de fricción lateral del dibujo se guardó con una versión más nueva de Steerline.";
        for text in [
            r#"{"version":1,"standard":"otra"}"#,
            r#"{"version":2}"#,
            r#"{"version":9,"standard":"aashto"}"#,
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            save_text(&mut doc, text);
            assert_eq!(load(&doc), Err(Unreadable::Newer), "{text}");
            assert_eq!(
                of_drawing(&doc, Standard::Aashto),
                Err(newer.to_string()),
                "{text}"
            );
        }
    }

    /// Cada norma, las de Italia incluidas, se guarda en el dibujo y como
    /// predeterminada, y se lee igual.
    #[test]
    fn every_standard_is_saved_and_read_back() {
        let dir = scratch("todas");
        let file = dir.join(FILE);
        for standard in Standard::ALL {
            let mut doc = FakeDoc::with_insunits(6);
            save(&mut doc, standard).unwrap();
            assert_eq!(load(&doc), Ok(Some(standard)));
            write_default(&file, standard).unwrap();
            assert_eq!(read_default(&file), Some(standard));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    /// Lo guardado antes de las normas de Italia se lee como antes.
    #[test]
    fn a_standard_saved_before_italy_reads_as_before() {
        for (text, standard) in [
            (r#"{"version":1,"standard":"mop"}"#, Standard::Mop),
            (r#"{"version":1,"standard":"aashto"}"#, Standard::Aashto),
            (r#"{"version":1,"standard":"3.1-ic"}"#, Standard::Es31Ic),
            (
                r#"{"version":1,"standard":"setra-2006"}"#,
                Standard::FrSetra2006,
            ),
        ] {
            let mut doc = FakeDoc::with_insunits(6);
            save_text(&mut doc, text);
            assert_eq!(load(&doc), Ok(Some(standard)), "{text}");
        }
        for (line, standard) in [
            ("mop", Standard::Mop),
            ("aashto", Standard::Aashto),
            ("3.1-ic", Standard::Es31Ic),
            ("setra-2006", Standard::FrSetra2006),
        ] {
            let dir = scratch(line);
            let file = dir.join(FILE);
            fs::create_dir_all(&dir).unwrap();
            fs::write(&file, format!("{line}\n")).unwrap();
            assert_eq!(read_default(&file), Some(standard), "{line}");
            let _ = fs::remove_dir_all(&dir);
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

    /// Los nombres de las normas no se traducen; el país, sí, y para qué caminos es
    /// la tabla de Sudán del Sur, la única que es solo de los caminos sin pavimentar.
    #[test]
    fn each_standard_is_named_in_every_language() {
        use crate::i18n::Language;
        let names = |language| {
            crate::i18n::speaking(language, || {
                Standard::ALL.map(|s| (option_name(s), short_name(s)))
            })
        };
        let named = |options: [&str; 37]| {
            let short = [
                "MOP",
                "AASHTO",
                "3.1-IC",
                "Sétra 2006",
                "DM 2001 extraurbane",
                "DM 2001 urbane",
                "Kozorei",
                "Gujo Gyuchik",
                "CJJ 37-2012",
                "NOM-004-SEDATU-2023",
                "SCT 2018",
                "DG-2018",
                "DNER 1999",
                "MRWA 2026",
                "Austroads 2026",
                "VGU 2024",
                "LO 30/2013",
                "WR-D-24-2",
                "N-V120",
                "MOTC 2026",
                "Vejregler 2023",
                "BC MoTI 2019",
                "RDM 1.3",
                "MOPC 2019",
                "PDGJ 2021",
                "Hanchayot 2020",
                "Red Book 2000",
                "RDG 2023",
                "SOPTRAVI 1996",
                "HHShN 32-01",
                "ANE 2019",
                "HDM 2023",
                "RGDM 2011",
                "RDA 2019",
                "LVRM 2020",
                "ERA 2013",
                "MRB 2013 sin pavimentar",
            ];
            std::array::from_fn::<_, 37, _>(|i| {
                // El nombre corto de la de Sudán del Sur es el largo sin el país.
                let short = if short[i].starts_with("MRB 2013") {
                    options[i].split(" (").next().unwrap()
                } else {
                    short[i]
                };
                (options[i].to_string(), short.to_string())
            })
        };
        assert_eq!(
            names(Language::Spanish),
            named([
                "MOP (Chile)",
                "AASHTO (EE. UU.)",
                "Norma 3.1-IC (España)",
                "Sétra 2006, confort (Francia)",
                "DM 2001 extraurbane (Italia)",
                "DM 2001 urbane (Italia)",
                "Kozorei (Japón)",
                "Gujo Gyuchik (Corea)",
                "CJJ 37-2012 (China)",
                "NOM-004-SEDATU-2023 (México)",
                "SCT 2018, intersecciones (México)",
                "DG-2018 (Perú)",
                "DNER 1999 (Brasil)",
                "MRWA 2026 (Australia Occidental)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Suecia)",
                "LO 30/2013 (Finlandia)",
                "WR-D-24-2 (Polonia)",
                "N-V120 (Noruega)",
                "MOTC 2026 (Taiwán)",
                "Vejregler 2023 (Dinamarca)",
                "BC MoTI 2019 (Canadá)",
                "RDM 1.3 (Kenia)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesia)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (Sudáfrica)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mozambique)",
                "HDM 2023 (California)",
                "RGDM 2011 (Tanzania)",
                "RDA 2019 (Zambia)",
                "LVRM 2020 (Malaui)",
                "ERA 2013 (Etiopía)",
                "MRB 2013 sin pavimentar (Sudán del Sur)",
            ])
        );
        assert_eq!(
            names(Language::English),
            named([
                "MOP (Chile)",
                "AASHTO (USA)",
                "Norma 3.1-IC (Spain)",
                "Sétra 2006, confort (France)",
                "DM 2001 extraurbane (Italy)",
                "DM 2001 urbane (Italy)",
                "Kozorei (Japan)",
                "Gujo Gyuchik (Korea)",
                "CJJ 37-2012 (China)",
                "NOM-004-SEDATU-2023 (Mexico)",
                "SCT 2018, intersecciones (Mexico)",
                "DG-2018 (Peru)",
                "DNER 1999 (Brazil)",
                "MRWA 2026 (Western Australia)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Sweden)",
                "LO 30/2013 (Finland)",
                "WR-D-24-2 (Poland)",
                "N-V120 (Norway)",
                "MOTC 2026 (Taiwan)",
                "Vejregler 2023 (Denmark)",
                "BC MoTI 2019 (Canada)",
                "RDM 1.3 (Kenya)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesia)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (South Africa)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mozambique)",
                "HDM 2023 (California)",
                "RGDM 2011 (Tanzania)",
                "RDA 2019 (Zambia)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Ethiopia)",
                "MRB 2013 unpaved (South Sudan)",
            ])
        );
        assert_eq!(
            names(Language::French),
            named([
                "MOP (Chili)",
                "AASHTO (États-Unis)",
                "Norma 3.1-IC (Espagne)",
                "Sétra 2006, confort (France)",
                "DM 2001 extraurbane (Italie)",
                "DM 2001 urbane (Italie)",
                "Kozorei (Japon)",
                "Gujo Gyuchik (Corée)",
                "CJJ 37-2012 (Chine)",
                "NOM-004-SEDATU-2023 (Mexique)",
                "SCT 2018, intersecciones (Mexique)",
                "DG-2018 (Pérou)",
                "DNER 1999 (Brésil)",
                "MRWA 2026 (Australie-Occidentale)",
                "Austroads 2026 (Australie)",
                "VGU 2024 (Suède)",
                "LO 30/2013 (Finlande)",
                "WR-D-24-2 (Pologne)",
                "N-V120 (Norvège)",
                "MOTC 2026 (Taïwan)",
                "Vejregler 2023 (Danemark)",
                "BC MoTI 2019 (Canada)",
                "RDM 1.3 (Kenya)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonésie)",
                "Hanchayot 2020 (Israël)",
                "Red Book 2000 (Afrique du Sud)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Arménie)",
                "ANE 2019 (Mozambique)",
                "HDM 2023 (Californie)",
                "RGDM 2011 (Tanzanie)",
                "RDA 2019 (Zambie)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Éthiopie)",
                "MRB 2013 routes non revêtues (Soudan du Sud)",
            ])
        );
        assert_eq!(
            names(Language::German),
            named([
                "MOP (Chile)",
                "AASHTO (USA)",
                "Norma 3.1-IC (Spanien)",
                "Sétra 2006, confort (Frankreich)",
                "DM 2001 extraurbane (Italien)",
                "DM 2001 urbane (Italien)",
                "Kozorei (Japan)",
                "Gujo Gyuchik (Korea)",
                "CJJ 37-2012 (China)",
                "NOM-004-SEDATU-2023 (Mexiko)",
                "SCT 2018, intersecciones (Mexiko)",
                "DG-2018 (Peru)",
                "DNER 1999 (Brasilien)",
                "MRWA 2026 (Westaustralien)",
                "Austroads 2026 (Australien)",
                "VGU 2024 (Schweden)",
                "LO 30/2013 (Finnland)",
                "WR-D-24-2 (Polen)",
                "N-V120 (Norwegen)",
                "MOTC 2026 (Taiwan)",
                "Vejregler 2023 (Dänemark)",
                "BC MoTI 2019 (Kanada)",
                "RDM 1.3 (Kenia)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesien)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (Südafrika)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenien)",
                "ANE 2019 (Mosambik)",
                "HDM 2023 (Kalifornien)",
                "RGDM 2011 (Tansania)",
                "RDA 2019 (Sambia)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Äthiopien)",
                "MRB 2013 unbefestigt (Südsudan)",
            ])
        );
        assert_eq!(
            names(Language::Italian),
            named([
                "MOP (Cile)",
                "AASHTO (USA)",
                "Norma 3.1-IC (Spagna)",
                "Sétra 2006, confort (Francia)",
                "DM 2001 extraurbane (Italia)",
                "DM 2001 urbane (Italia)",
                "Kozorei (Giappone)",
                "Gujo Gyuchik (Corea)",
                "CJJ 37-2012 (Cina)",
                "NOM-004-SEDATU-2023 (Messico)",
                "SCT 2018, intersecciones (Messico)",
                "DG-2018 (Perù)",
                "DNER 1999 (Brasile)",
                "MRWA 2026 (Australia Occidentale)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Svezia)",
                "LO 30/2013 (Finlandia)",
                "WR-D-24-2 (Polonia)",
                "N-V120 (Norvegia)",
                "MOTC 2026 (Taiwan)",
                "Vejregler 2023 (Danimarca)",
                "BC MoTI 2019 (Canada)",
                "RDM 1.3 (Kenya)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesia)",
                "Hanchayot 2020 (Israele)",
                "Red Book 2000 (Sudafrica)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mozambico)",
                "HDM 2023 (California)",
                "RGDM 2011 (Tanzania)",
                "RDA 2019 (Zambia)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Etiopia)",
                "MRB 2013 strade non pavimentate (Sud Sudan)",
            ])
        );
        assert_eq!(
            names(Language::Chinese),
            named([
                "MOP (智利)",
                "AASHTO (美国)",
                "Norma 3.1-IC (西班牙)",
                "Sétra 2006, confort (法国)",
                "DM 2001 extraurbane (意大利)",
                "DM 2001 urbane (意大利)",
                "Kozorei (日本)",
                "Gujo Gyuchik (韩国)",
                "CJJ 37-2012 (中国)",
                "NOM-004-SEDATU-2023 (墨西哥)",
                "SCT 2018, intersecciones (墨西哥)",
                "DG-2018 (秘鲁)",
                "DNER 1999 (巴西)",
                "MRWA 2026 (西澳大利亚州)",
                "Austroads 2026 (澳大利亚)",
                "VGU 2024 (瑞典)",
                "LO 30/2013 (芬兰)",
                "WR-D-24-2 (波兰)",
                "N-V120 (挪威)",
                "MOTC 2026 (台湾)",
                "Vejregler 2023 (丹麦)",
                "BC MoTI 2019 (加拿大)",
                "RDM 1.3 (肯尼亚)",
                "MOPC 2019 (巴拉圭)",
                "PDGJ 2021 (印度尼西亚)",
                "Hanchayot 2020 (以色列)",
                "Red Book 2000 (南非)",
                "RDG 2023 (加纳)",
                "SOPTRAVI 1996 (洪都拉斯)",
                "HHShN 32-01 (亚美尼亚)",
                "ANE 2019 (莫桑比克)",
                "HDM 2023 (加利福尼亚州)",
                "RGDM 2011 (坦桑尼亚)",
                "RDA 2019 (赞比亚)",
                "LVRM 2020 (马拉维)",
                "ERA 2013 (埃塞俄比亚)",
                "MRB 2013 未铺装 (南苏丹)",
            ])
        );
        assert_eq!(
            names(Language::Japanese),
            named([
                "MOP (チリ)",
                "AASHTO (米国)",
                "Norma 3.1-IC (スペイン)",
                "Sétra 2006, confort (フランス)",
                "DM 2001 extraurbane (イタリア)",
                "DM 2001 urbane (イタリア)",
                "Kozorei (日本)",
                "Gujo Gyuchik (韓国)",
                "CJJ 37-2012 (中国)",
                "NOM-004-SEDATU-2023 (メキシコ)",
                "SCT 2018, intersecciones (メキシコ)",
                "DG-2018 (ペルー)",
                "DNER 1999 (ブラジル)",
                "MRWA 2026 (西オーストラリア州)",
                "Austroads 2026 (オーストラリア)",
                "VGU 2024 (スウェーデン)",
                "LO 30/2013 (フィンランド)",
                "WR-D-24-2 (ポーランド)",
                "N-V120 (ノルウェー)",
                "MOTC 2026 (台湾)",
                "Vejregler 2023 (デンマーク)",
                "BC MoTI 2019 (カナダ)",
                "RDM 1.3 (ケニア)",
                "MOPC 2019 (パラグアイ)",
                "PDGJ 2021 (インドネシア)",
                "Hanchayot 2020 (イスラエル)",
                "Red Book 2000 (南アフリカ)",
                "RDG 2023 (ガーナ)",
                "SOPTRAVI 1996 (ホンジュラス)",
                "HHShN 32-01 (アルメニア)",
                "ANE 2019 (モザンビーク)",
                "HDM 2023 (カリフォルニア州)",
                "RGDM 2011 (タンザニア)",
                "RDA 2019 (ザンビア)",
                "LVRM 2020 (マラウイ)",
                "ERA 2013 (エチオピア)",
                "MRB 2013 未舗装 (南スーダン)",
            ])
        );
        assert_eq!(
            names(Language::Korean),
            named([
                "MOP (칠레)",
                "AASHTO (미국)",
                "Norma 3.1-IC (스페인)",
                "Sétra 2006, confort (프랑스)",
                "DM 2001 extraurbane (이탈리아)",
                "DM 2001 urbane (이탈리아)",
                "Kozorei (일본)",
                "Gujo Gyuchik (한국)",
                "CJJ 37-2012 (중국)",
                "NOM-004-SEDATU-2023 (멕시코)",
                "SCT 2018, intersecciones (멕시코)",
                "DG-2018 (페루)",
                "DNER 1999 (브라질)",
                "MRWA 2026 (서오스트레일리아주)",
                "Austroads 2026 (오스트레일리아)",
                "VGU 2024 (스웨덴)",
                "LO 30/2013 (핀란드)",
                "WR-D-24-2 (폴란드)",
                "N-V120 (노르웨이)",
                "MOTC 2026 (대만)",
                "Vejregler 2023 (덴마크)",
                "BC MoTI 2019 (캐나다)",
                "RDM 1.3 (케냐)",
                "MOPC 2019 (파라과이)",
                "PDGJ 2021 (인도네시아)",
                "Hanchayot 2020 (이스라엘)",
                "Red Book 2000 (남아프리카공화국)",
                "RDG 2023 (가나)",
                "SOPTRAVI 1996 (온두라스)",
                "HHShN 32-01 (아르메니아)",
                "ANE 2019 (모잠비크)",
                "HDM 2023 (캘리포니아주)",
                "RGDM 2011 (탄자니아)",
                "RDA 2019 (잠비아)",
                "LVRM 2020 (말라위)",
                "ERA 2013 (에티오피아)",
                "MRB 2013 비포장 (남수단)",
            ])
        );
        assert_eq!(
            names(Language::Portuguese),
            named([
                "MOP (Chile)",
                "AASHTO (EUA)",
                "Norma 3.1-IC (Espanha)",
                "Sétra 2006, confort (França)",
                "DM 2001 extraurbane (Itália)",
                "DM 2001 urbane (Itália)",
                "Kozorei (Japão)",
                "Gujo Gyuchik (Coreia)",
                "CJJ 37-2012 (China)",
                "NOM-004-SEDATU-2023 (México)",
                "SCT 2018, intersecciones (México)",
                "DG-2018 (Peru)",
                "DNER 1999 (Brasil)",
                "MRWA 2026 (Austrália Ocidental)",
                "Austroads 2026 (Austrália)",
                "VGU 2024 (Suécia)",
                "LO 30/2013 (Finlândia)",
                "WR-D-24-2 (Polônia)",
                "N-V120 (Noruega)",
                "MOTC 2026 (Taiwan)",
                "Vejregler 2023 (Dinamarca)",
                "BC MoTI 2019 (Canadá)",
                "RDM 1.3 (Quênia)",
                "MOPC 2019 (Paraguai)",
                "PDGJ 2021 (Indonésia)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (África do Sul)",
                "RDG 2023 (Gana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armênia)",
                "ANE 2019 (Moçambique)",
                "HDM 2023 (Califórnia)",
                "RGDM 2011 (Tanzânia)",
                "RDA 2019 (Zâmbia)",
                "LVRM 2020 (Malaui)",
                "ERA 2013 (Etiópia)",
                "MRB 2013 estradas não pavimentadas (Sudão do Sul)",
            ])
        );
        assert_eq!(
            names(Language::Polish),
            named([
                "MOP (Chile)",
                "AASHTO (USA)",
                "Norma 3.1-IC (Hiszpania)",
                "Sétra 2006, confort (Francja)",
                "DM 2001 extraurbane (Włochy)",
                "DM 2001 urbane (Włochy)",
                "Kozorei (Japonia)",
                "Gujo Gyuchik (Korea)",
                "CJJ 37-2012 (Chiny)",
                "NOM-004-SEDATU-2023 (Meksyk)",
                "SCT 2018, intersecciones (Meksyk)",
                "DG-2018 (Peru)",
                "DNER 1999 (Brazylia)",
                "MRWA 2026 (Australia Zachodnia)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Szwecja)",
                "LO 30/2013 (Finlandia)",
                "WR-D-24-2 (Polska)",
                "N-V120 (Norwegia)",
                "MOTC 2026 (Tajwan)",
                "Vejregler 2023 (Dania)",
                "BC MoTI 2019 (Kanada)",
                "RDM 1.3 (Kenia)",
                "MOPC 2019 (Paragwaj)",
                "PDGJ 2021 (Indonezja)",
                "Hanchayot 2020 (Izrael)",
                "Red Book 2000 (Republika Południowej Afryki)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mozambik)",
                "HDM 2023 (Kalifornia)",
                "RGDM 2011 (Tanzania)",
                "RDA 2019 (Zambia)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Etiopia)",
                "MRB 2013 drogi gruntowe (Sudan Południowy)",
            ])
        );
        assert_eq!(
            names(Language::Finnish),
            named([
                "MOP (Chile)",
                "AASHTO (USA)",
                "Norma 3.1-IC (Espanja)",
                "Sétra 2006, confort (Ranska)",
                "DM 2001 extraurbane (Italia)",
                "DM 2001 urbane (Italia)",
                "Kozorei (Japani)",
                "Gujo Gyuchik (Korea)",
                "CJJ 37-2012 (Kiina)",
                "NOM-004-SEDATU-2023 (Meksiko)",
                "SCT 2018, intersecciones (Meksiko)",
                "DG-2018 (Peru)",
                "DNER 1999 (Brasilia)",
                "MRWA 2026 (Länsi-Australia)",
                "Austroads 2026 (Australia)",
                "VGU 2024 (Ruotsi)",
                "LO 30/2013 (Suomi)",
                "WR-D-24-2 (Puola)",
                "N-V120 (Norja)",
                "MOTC 2026 (Taiwan)",
                "Vejregler 2023 (Tanska)",
                "BC MoTI 2019 (Kanada)",
                "RDM 1.3 (Kenia)",
                "MOPC 2019 (Paraguay)",
                "PDGJ 2021 (Indonesia)",
                "Hanchayot 2020 (Israel)",
                "Red Book 2000 (Etelä-Afrikka)",
                "RDG 2023 (Ghana)",
                "SOPTRAVI 1996 (Honduras)",
                "HHShN 32-01 (Armenia)",
                "ANE 2019 (Mosambik)",
                "HDM 2023 (Kalifornia)",
                "RGDM 2011 (Tansania)",
                "RDA 2019 (Sambia)",
                "LVRM 2020 (Malawi)",
                "ERA 2013 (Etiopia)",
                "MRB 2013 päällystämättömät tiet (Etelä-Sudan)",
            ])
        );
    }
}
