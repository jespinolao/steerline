//! Los nombres de los vehículos incluidos y de sus mercados, en el idioma de
//! Steerline.
//!
//! El castellano es el `name` de cada ficha, y el mercado, el de su fuente:
//! no se repiten en el catálogo. Los demás idiomas los traducen por id, con
//! un atributo de `vehicle` por vehículo y uno de `market` por mercado. Un
//! vehículo del usuario conserva el nombre que le dio.

use steerline_engine::vehicle::{UNCOUPLED_ID_SUFFIX, UNCOUPLED_NAME_SUFFIX};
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

/// El nombre de `vehicle` en el idioma de Steerline. El de un vehículo sin
/// remolques (`Vehicle::without_trailers`) es el del completo con su marca.
pub fn localized(vehicle: &Vehicle) -> String {
    if let (Some(id), Some(name)) = (
        vehicle.id.strip_suffix(UNCOUPLED_ID_SUFFIX),
        vehicle.name.strip_suffix(UNCOUPLED_NAME_SUFFIX),
    ) {
        let full = translated("vehicle", id).unwrap_or_else(|| name.to_string());
        return tr!("names", "uncoupled", name = full);
    }
    translated("vehicle", &vehicle.id).unwrap_or_else(|| vehicle.name.clone())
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
    /// la española, «3.1-IC», lleva un punto que no es decimal.
    const STANDARDS: [&str; 4] = ["(AASHTO)", "(REDEVU)", "(DG-2018)", "(3.1-IC)"];

    /// Cada vehículo incluido tiene su nombre en inglés, con el mismo
    /// esqueleto que en castellano: la norma o el mercado entre paréntesis al
    /// final (el mercado, traducido como en la ficha de la biblioteca) y las
    /// mismas cifras con punto decimal, fuera del nombre de la norma.
    #[test]
    fn every_included_vehicle_has_its_english_name() {
        let vehicles = builtin();
        let bare = |name: &str| {
            STANDARDS.iter().fold(name.to_string(), |name, standard| {
                name.replace(standard, "")
            })
        };
        speaking(Language::English, || {
            for v in &vehicles {
                let english = localized(v);
                assert!(
                    translated("vehicle", &v.id).is_some(),
                    "{}: falta su nombre en inglés",
                    v.id
                );
                assert!(!english.trim().is_empty(), "{}", v.id);
                assert_eq!(
                    decimals(&bare(&v.name), ','),
                    decimals(&bare(&english), '.'),
                    "{}",
                    v.id
                );
                for standard in STANDARDS {
                    assert_eq!(
                        v.name.ends_with(standard),
                        english.ends_with(standard),
                        "{}: {english}",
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
                        let english_tail = format!(" ({})", market(&spanish_market));
                        assert!(english.ends_with(&english_tail), "{}: {english}", v.id);
                        assert!(
                            translated("market", &key(&spanish_market)).is_some(),
                            "{spanish_market}: falta en inglés"
                        );
                    }
                }
                if let Some(alone) = v.without_trailers() {
                    assert_eq!(localized(&alone), format!("{english} (no trailer)"));
                }
            }
        });
    }

    /// Cada nombre inglés es de un vehículo incluido: ninguno queda de uno
    /// que ya no está.
    #[test]
    fn every_english_name_belongs_to_an_included_vehicle() {
        let ids: Vec<String> = builtin().into_iter().map(|v| v.id).collect();
        let english = crate::i18n::catalog_attributes(Language::English, "vehicle");
        assert!(!english.is_empty());
        for id in english {
            assert!(ids.contains(&id), "{id} no es un vehículo incluido");
        }
    }

    #[test]
    fn a_user_vehicle_keeps_its_name_in_english() {
        let mut mine = builtin().remove(0);
        mine.id = "propio-mi-bus".into();
        mine.name = "Mi bus".into();
        speaking(Language::English, || {
            assert_eq!(localized(&mine), "Mi bus");
            assert_eq!(localize(vec![mine.clone()])[0].name, "Mi bus");
        });
    }
}
