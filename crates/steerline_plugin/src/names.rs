//! Los nombres de los vehículos incluidos y de sus mercados, en el idioma de
//! Steerline.
//!
//! El castellano es el `name` de cada ficha, y el mercado, el de su fuente:
//! no se repiten en el catálogo. Los demás idiomas los traducen por id, con
//! un atributo de `vehicle` por vehículo y uno de `market` por mercado. Un
//! vehículo del usuario conserva el nombre que le dio.

use std::sync::OnceLock;

use steerline_engine::library;
use steerline_engine::vehicle::UNCOUPLED_ID_SUFFIX;
use steerline_engine::Vehicle;

use crate::i18n::{language, loader, Language};

/// Los mensajes que solo tiene el inglés (y cualquier otro idioma que no sea
/// el castellano): el castellano los lee de las fichas.
#[cfg(test)]
pub const TRANSLATED_DATA: [&str; 2] = ["vehicle", "market"];

/// La traducción del dato `key` en el mensaje `message` (uno de
/// `TRANSLATED_DATA`), si el idioma de Steerline no es el castellano y la
/// tiene.
fn translated(message: &str, key: &str) -> Option<String> {
    if language() == Language::Spanish {
        return None;
    }
    let loader = loader();
    loader
        .has_attr(message, key)
        .then(|| loader.get_attr(message, key))
}

/// El nombre de `vehicle` en el idioma de Steerline. El de un vehículo
/// incluido sale de su id, no del nombre que trae: una trayectoria guarda el
/// del idioma en que se eligió. El de un vehículo sin remolques
/// (`Vehicle::without_trailers`) es el del completo con su marca
/// (`names.uncoupled`), en el idioma de Steerline aunque se haya guardado
/// con la de otro. El de uno guardado con otros largos que los de su ficha de
/// hoy, que una versión posterior corrigió, es el que trae: los nombres de
/// los vehículos de norma dicen su largo.
pub fn localized(vehicle: &Vehicle) -> String {
    let included = |id: &str| {
        let same = library::has_builtin_lengths(vehicle, id);
        same.then(|| included(id)).flatten()
    };
    let Some(id) = vehicle.id.strip_suffix(UNCOUPLED_ID_SUFFIX) else {
        return included(&vehicle.id).unwrap_or_else(|| vehicle.name.clone());
    };
    // Sin la marca en el nombre, es un archivo del usuario con ese id.
    let Some(full) = without_mark(&vehicle.name) else {
        return vehicle.name.clone();
    };
    let full = included(id).unwrap_or_else(|| full.to_string());
    tr!("names", "uncoupled", name = full)
}

/// El nombre del vehículo incluido `id` en el idioma de Steerline: en
/// castellano, el `name` de su ficha. `None` si no es de la biblioteca.
fn included(id: &str) -> Option<String> {
    let name = library::builtin_name(id)?;
    Some(translated("vehicle", id).unwrap_or_else(|| name.to_string()))
}

/// `name` sin la marca de un vehículo sin remolques, en el idioma que la
/// traiga, o `None` si no la trae.
fn without_mark(name: &str) -> Option<&str> {
    static MARKS: OnceLock<Vec<String>> = OnceLock::new();
    MARKS
        .get_or_init(|| crate::i18n::in_every_language(|| tr!("names", "uncoupled", name = "")))
        .iter()
        .find_map(|mark| name.strip_suffix(mark.as_str()))
}

/// Si `v` es un vehículo sin remolques (`Vehicle::without_trailers`): su id
/// termina en `-sin-remolque` y su nombre, en la marca (`names.uncoupled`) de
/// algún idioma. Un vehículo propio hecho desde uno así lleva ese id, pero su
/// nombre no termina en la marca: no lo es, como en `localized`.
pub(crate) fn is_uncoupled(v: &Vehicle) -> bool {
    v.id.ends_with(UNCOUPLED_ID_SUFFIX) && without_mark(&v.name).is_some()
}

/// `vehicles` con su nombre en el idioma de Steerline.
pub fn localize(mut vehicles: Vec<Vehicle>) -> Vec<Vehicle> {
    for vehicle in &mut vehicles {
        vehicle.name = localized(vehicle);
    }
    vehicles
}

/// La clave de un mercado de las fichas: en minúsculas, sin tildes y con
/// guiones («Reino Unido» es `reino-unido`).
fn key(market: &str) -> String {
    let mut key = String::new();
    for c in market.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if c != '-' || !(key.is_empty() || key.ends_with('-')) {
            key.push(c);
        }
    }
    key.trim_end_matches('-').to_string()
}

/// El mercado `market` de una ficha (el de `Variant::OtherMarket`, o
/// «Chile») en el idioma de Steerline.
pub fn market(market: &str) -> String {
    translated("market", &key(market)).unwrap_or_else(|| market.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::speaking;
    use steerline_engine::library::builtin;

    #[test]
    fn markets_have_plain_keys() {
        assert_eq!(key("Reino Unido"), "reino-unido");
        assert_eq!(key("EE. UU."), "ee-uu");
        assert_eq!(key("Japón"), "japon");
        assert_eq!(
            key("Internacional (catálogo en español)"),
            "internacional-catalogo-en-espanol"
        );
    }

    /// El bus de dos ejes neerlandés medía 13,50 m en la 1.0.6: el de una
    /// trayectoria de entonces conserva su nombre, y no toma el de la ficha
    /// corregida, que dice 12,02 m.
    #[test]
    fn a_vehicle_saved_with_other_lengths_keeps_its_name() {
        let library = builtin();
        let find = |id: &str| library.iter().find(|v| v.id == id).unwrap().clone();
        let mut bus = find("nl-crow-bus-2-ejes");
        speaking(Language::English, || {
            assert_eq!(localized(&bus), "2-axle bus 12.02 m (CROW)");
            bus.units[0].length = 13.50;
            bus.name = "Bus de dos ejes 13,50 m (CROW)".into();
            assert_eq!(localized(&bus), "Bus de dos ejes 13,50 m (CROW)");
            // Sin su semirremolque, el tracto mide lo que en su ficha.
            let mut tractor = find("nl-crow-semirremolque").without_trailers().unwrap();
            let name = "Tractor-semitrailer 16.50 m (CROW)";
            assert!(localized(&tractor).starts_with(name));
            tractor.units[0].length += 0.10;
            assert!(!localized(&tractor).starts_with(name));
        });
    }

    #[test]
    fn in_spanish_the_names_are_the_ones_of_the_vehicle_files() {
        for v in builtin() {
            assert_eq!(localized(&v), v.name, "{}", v.id);
            if let Some(alone) = v.without_trailers() {
                assert_eq!(localized(&alone), alone.name, "{}", alone.id);
            }
        }
        assert_eq!(market("Reino Unido"), "Reino Unido");
    }

    /// Las cifras de un nombre con su separador decimal: «12,36» en castellano
    /// es «12.36» en inglés.
    fn decimals(name: &str, separator: char) -> Vec<String> {
        let chars: Vec<char> = name.chars().collect();
        (1..chars.len().saturating_sub(1))
            .filter(|&i| {
                chars[i] == separator
                    && chars[i - 1].is_ascii_digit()
                    && chars[i + 1].is_ascii_digit()
            })
            .map(|i| {
                let start = (0..i)
                    .rev()
                    .take_while(|&j| chars[j].is_ascii_digit())
                    .last();
                let end = (i + 1..chars.len())
                    .take_while(|&j| chars[j].is_ascii_digit())
                    .last();
                let (start, end) = (start.unwrap(), end.unwrap());
                chars[start..=end]
                    .iter()
                    .map(|&c| if c == separator { '.' } else { c })
                    .collect()
            })
            .collect()
    }

    /// Las normas de los vehículos de diseño, como cierran su nombre. El de
    /// la española, «3.1-IC», el de la keniana, «RDM 1.3», y el de la
    /// ucraniana, «HBN V.2.3-555», llevan puntos que no son decimales.
    const STANDARDS: [&str; 49] = [
        "(AASHTO)",
        "(REDEVU)",
        "(DG-2018)",
        "(3.1-IC)",
        "(Kozorei)",
        "(Gujo Gyuchik)",
        "(JTG D20)",
        "(SCT)",
        "(DNIT)",
        "(Austroads)",
        "(RTS 18)",
        "(VGU)",
        "(Väylävirasto)",
        "(WR-D-31-1)",
        "(N100)",
        "(MOTC)",
        "(Vejregler)",
        "(BC MoTI)",
        "(TPDM)",
        "(RDM 1.3)",
        "(PDGJ)",
        "(DN-GEO-03060)",
        "(LVC)",
        "(Hanchayot)",
        "(Red Book 2000)",
        "(Metodika 2015)",
        "(SSC)",
        "(Veghönnunarreglur)",
        "(RDG)",
        "(SOPTRAVI)",
        "(HC)",
        "(HHShN 32-01)",
        "(ANE)",
        "(HBN V.2.3-555)",
        "(HDM)",
        "(HGDG)",
        "(MTO)",
        "(RGDM)",
        "(RDA)",
        "(FMW)",
        "(LVRM)",
        "(RDM Laos)",
        "(R 36-01)",
        "(ERA)",
        "(URDM)",
        "(SLRA)",
        "(MPW)",
        "(MRB)",
        "(CROW)",
    ];

    /// Los idiomas que traducen los nombres: todos menos el castellano.
    fn translating() -> impl Iterator<Item = Language> {
        Language::ALL
            .into_iter()
            .filter(|&language| language != Language::Spanish)
    }

    /// Cada vehículo incluido tiene su nombre en cada idioma que traduce, en
    /// el catálogo de ese idioma mismo (sin el respaldo inglés), con el mismo
    /// esqueleto que en castellano: el modelo y su detalle separados por « · »,
    /// la norma o el mercado entre paréntesis al final (el mercado, traducido
    /// como en la ficha de la biblioteca) y las mismas cifras, fuera del
    /// nombre de la norma, con el separador decimal del idioma: punto en
    /// inglés, chino, japonés y coreano, y coma en los demás.
    #[test]
    fn every_included_vehicle_has_its_name_in_every_language() {
        let vehicles = builtin();
        let bare = |name: &str| {
            STANDARDS.iter().fold(name.to_string(), |name, standard| {
                name.replace(standard, "")
            })
        };
        for language in translating() {
            let tag = language.tag();
            let separator = language.decimal_separator();
            let names = crate::i18n::catalog_attributes(language, "vehicle");
            let markets = crate::i18n::catalog_attributes(language, "market");
            speaking(language, || {
                for v in &vehicles {
                    let name = localized(v);
                    assert!(names.contains(&v.id), "{}: falta su nombre en {tag}", v.id);
                    assert!(!name.trim().is_empty(), "{tag} {}", v.id);
                    assert_eq!(
                        decimals(&bare(&v.name), ','),
                        decimals(&bare(&name), separator),
                        "{tag} {}",
                        v.id
                    );
                    assert_eq!(
                        v.name.contains(" · "),
                        name.contains(" · "),
                        "{tag} {}: {name}",
                        v.id
                    );
                    for standard in STANDARDS {
                        assert_eq!(
                            v.name.ends_with(standard),
                            name.ends_with(standard),
                            "{tag} {}: {name}",
                            v.id
                        );
                    }
                    let spanish_market = v.sources.iter().find_map(|s| match &s.variant {
                        steerline_engine::Variant::Chile => Some("Chile".to_string()),
                        steerline_engine::Variant::OtherMarket(name) => Some(name.clone()),
                        steerline_engine::Variant::Standard => None,
                    });
                    if let Some(spanish_market) = spanish_market {
                        let tail = format!(" ({spanish_market})");
                        if v.id.starts_with("ficha-") && v.name.ends_with(&tail) {
                            let translated_tail = format!(" ({})", market(&spanish_market));
                            assert!(name.ends_with(&translated_tail), "{tag} {}: {name}", v.id);
                            assert!(
                                markets.contains(&key(&spanish_market)),
                                "{spanish_market}: falta en {tag}"
                            );
                        }
                    }
                    if let Some(alone) = v.without_trailers() {
                        let uncoupled = localized(&alone);
                        assert!(
                            uncoupled.starts_with(&format!("{name} (")) && uncoupled.ends_with(')'),
                            "{tag} {}: {uncoupled}",
                            v.id
                        );
                    }
                }
            });
        }
        speaking(Language::English, || {
            let wb19 = vehicles.iter().find(|v| v.id == "aashto-wb-19").unwrap();
            let alone = wb19.without_trailers().unwrap();
            assert_eq!(
                localized(&alone),
                "Tractor-semitrailer WB-19 21.03 m (AASHTO) (no trailer)"
            );
        });
    }

    /// Cada nombre traducido es de un vehículo incluido: ninguno queda de uno
    /// que ya no está.
    #[test]
    fn every_translated_name_belongs_to_an_included_vehicle() {
        let ids: Vec<String> = builtin().into_iter().map(|v| v.id).collect();
        for language in translating() {
            let names = crate::i18n::catalog_attributes(language, "vehicle");
            assert!(!names.is_empty(), "{}", language.tag());
            for id in names {
                assert!(
                    ids.contains(&id),
                    "{}: {id} no es un vehículo incluido",
                    language.tag()
                );
            }
        }
    }

    #[test]
    fn a_user_vehicle_keeps_its_name_in_every_language() {
        let mut mine = builtin().remove(0);
        mine.id = "propio-mi-bus".into();
        mine.name = "Mi bus".into();
        for language in Language::ALL {
            speaking(language, || {
                assert_eq!(localized(&mine), "Mi bus");
                assert_eq!(localize(vec![mine.clone()])[0].name, "Mi bus");
            });
        }
    }

    /// Una trayectoria guarda el vehículo con el nombre del idioma en que se
    /// eligió. Dibujada de nuevo en otro idioma, un vehículo incluido lleva el
    /// nombre de ese otro idioma, también sin remolques: elegido así, o sin
    /// remolques después (`STLN BRANCH` desde una trayectoria desenganchada, o
    /// un desenganche de antes del formato 20).
    #[test]
    fn a_saved_vehicle_is_named_in_the_language_it_is_drawn_in() {
        let full = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        let alone = full.without_trailers().unwrap();
        for saved in Language::ALL {
            let stored = speaking(saved, || localize(vec![full.clone(), alone.clone()]));
            let uncoupled_later = stored[0].without_trailers().unwrap();
            for now in Language::ALL {
                let tags = format!("{} → {}", saved.tag(), now.tag());
                speaking(now, || {
                    assert_eq!(localized(&stored[0]), localized(&full), "{tags}");
                    assert_eq!(localized(&stored[1]), localized(&alone), "{tags}");
                    assert_eq!(localized(&uncoupled_later), localized(&alone), "{tags}");
                });
            }
        }
    }

    /// Un articulado del usuario sin remolques lleva su nombre con la marca
    /// del idioma en que se dibuja, aunque se haya guardado en otro. Un
    /// archivo del usuario con el id de un vehículo sin remolques, pero sin
    /// la marca en el nombre, conserva el suyo.
    #[test]
    fn a_user_vehicle_without_trailers_is_marked_in_the_language_it_is_drawn_in() {
        let mut mine = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-19")
            .unwrap();
        mine.id = "propio-mi-tren".into();
        mine.name = "Mi tren".into();
        let alone = mine.without_trailers().unwrap();
        for saved in Language::ALL {
            let stored = speaking(saved, || localize(vec![alone.clone()])).remove(0);
            for now in Language::ALL {
                speaking(now, || {
                    let marked = tr!("names", "uncoupled", name = "Mi tren");
                    assert_eq!(
                        localized(&stored),
                        marked,
                        "{} → {}",
                        saved.tag(),
                        now.tag()
                    );
                });
            }
        }
        for id in ["propio-mi-tracto-sin-remolque", "aashto-wb-19-sin-remolque"] {
            let mut own = alone.clone();
            own.id = id.into();
            own.name = "Mi tracto".into();
            for language in Language::ALL {
                speaking(language, || {
                    assert_eq!(localized(&own), "Mi tracto", "{id}")
                });
            }
        }
    }
}
