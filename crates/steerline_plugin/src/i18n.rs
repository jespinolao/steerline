//! El idioma de Steerline: el que muestra Open CAD Studio (OCS), con
//! catálogos Fluent como los de OCS, uno por idioma
//! (`locales/<idioma>/steerline.ftl`), incluidos en el binario.
//!
//! El castellano (`es-ES`) es el texto original; el inglés (`en-US`), el
//! francés (`fr-FR`), el alemán (`de-DE`), el italiano (`it-IT`), el chino
//! simplificado (`zh-CN`), el japonés (`ja-JP`), el coreano (`ko-KR`), el
//! portugués de Brasil (`pt-BR`), el polaco (`pl-PL`) y el finlandés
//! (`fi-FI`) son sus traducciones. El inglés es además el respaldo, como en
//! OCS: cualquier otro idioma muestra inglés. El idioma se decide una vez, al
//! iniciarse el complemento, y todo lo que Steerline muestra se arma en él,
//! salvo lo que se dibuja en un idioma que no se escribe con letras latinas:
//! eso va en inglés (`drawing`). Al cambiar de idioma, OCS inicia de nuevo sus
//! complementos con el idioma nuevo (OCS #3852, desde la 2026.49).

use std::cell::Cell;
use std::sync::OnceLock;

use i18n_embed::fluent::{fluent_language_loader, FluentLanguageLoader};
use i18n_embed::{DesktopLanguageRequester, LanguageLoader};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "locales/"]
struct Localizations;

/// Los idiomas de Steerline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
    French,
    German,
    Italian,
    Chinese,
    Japanese,
    Korean,
    Portuguese,
    Polish,
    Finnish,
}

impl Language {
    /// Todos, en el orden de su declaración: el de sus catálogos.
    pub const ALL: [Language; 11] = [
        Language::Spanish,
        Language::English,
        Language::French,
        Language::German,
        Language::Italian,
        Language::Chinese,
        Language::Japanese,
        Language::Korean,
        Language::Portuguese,
        Language::Polish,
        Language::Finnish,
    ];

    /// La etiqueta de su catálogo. El chino es el simplificado, y el
    /// portugués, el de Brasil.
    pub fn tag(self) -> &'static str {
        match self {
            Language::Spanish => "es-ES",
            Language::English => "en-US",
            Language::French => "fr-FR",
            Language::German => "de-DE",
            Language::Italian => "it-IT",
            Language::Chinese => "zh-CN",
            Language::Japanese => "ja-JP",
            Language::Korean => "ko-KR",
            Language::Portuguese => "pt-BR",
            Language::Polish => "pl-PL",
            Language::Finnish => "fi-FI",
        }
    }

    /// El idioma de una etiqueta BCP 47 por su subetiqueta principal, en
    /// cualquier región: castellano para `es` (`es-ES`, `es-CL`, `es-419`),
    /// francés para `fr` (`fr-FR`, `fr-CA`), alemán para `de` (`de-DE`,
    /// `de-AT`, `de-CH`), italiano para `it` (`it-IT`, `it-CH`), japonés para
    /// `ja`, coreano para `ko`, polaco para `pl`, finlandés para `fi` y el
    /// portugués de Brasil para `pt` (`pt-BR`, `pt-PT`, `pt-AO`), el único
    /// portugués de Steerline y de OCS; el chino, según su escritura
    /// (`chinese`). Inglés para las demás, también para una que solo empieza
    /// igual (`frr`, el frisón septentrional).
    pub fn of_tag(tag: &str) -> Language {
        let mut subtags = tag.trim().split(['-', '_']);
        let primary = subtags.next().unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "es" => Language::Spanish,
            "fr" => Language::French,
            "de" => Language::German,
            "it" => Language::Italian,
            "zh" => chinese(subtags),
            "ja" => Language::Japanese,
            "ko" => Language::Korean,
            "pt" => Language::Portuguese,
            "pl" => Language::Polish,
            "fi" => Language::Finnish,
            _ => Language::English,
        }
    }

    /// El idioma de OCS: el de `host`, la etiqueta que da OCS, o, si OCS no
    /// la da (vacía cuenta como no dada, como en `host_language()`), el
    /// primero de los del sistema, `system`, los que OCS lee para su idioma
    /// «Sistema». Sin ninguno, el inglés de respaldo.
    pub fn choose(host: Option<&str>, system: &[String]) -> Language {
        match host.map(str::trim).filter(|tag| !tag.is_empty()) {
            Some(tag) => Language::of_tag(tag),
            None => system
                .first()
                .map_or(Language::English, |tag| Language::of_tag(tag)),
        }
    }

    /// El separador decimal de sus números: la coma en castellano, francés,
    /// alemán, italiano, portugués, polaco y finlandés; el punto en inglés,
    /// chino, japonés y coreano.
    pub fn decimal_separator(self) -> char {
        match self {
            Language::Spanish
            | Language::French
            | Language::German
            | Language::Italian
            | Language::Portuguese
            | Language::Polish
            | Language::Finnish => ',',
            Language::English | Language::Chinese | Language::Japanese | Language::Korean => '.',
        }
    }

    /// El idioma de lo que se dibuja: el mismo, si se escribe con letras
    /// latinas; el inglés de respaldo, si no (el chino, el japonés y el
    /// coreano). Las fuentes de dibujo pueden no tener sus glifos, que se
    /// verían como cuadros.
    pub fn drawing(self) -> Language {
        match self {
            Language::Chinese | Language::Japanese | Language::Korean => Language::English,
            Language::Spanish
            | Language::English
            | Language::French
            | Language::German
            | Language::Italian
            | Language::Portuguese
            | Language::Polish
            | Language::Finnish => self,
        }
    }
}

/// El idioma de una etiqueta `zh`, por lo que sigue a su subetiqueta
/// principal (`subtags`): la escritura, si la da, o si no la región. El
/// chino simplificado (`Hans`) es el de China continental (`CN`) y Singapur
/// (`SG`). El tradicional (`Hant`), el de Taiwán (`TW`), Hong Kong (`HK`) y
/// Macao (`MO`), muestra inglés mientras Steerline no tenga su catálogo. `zh`
/// a secas es el simplificado, como en OCS, que le da su catálogo `zh-CN`.
fn chinese<'a>(subtags: impl Iterator<Item = &'a str>) -> Language {
    for subtag in subtags {
        match subtag.to_ascii_lowercase().as_str() {
            "hans" | "cn" | "sg" => return Language::Chinese,
            "hant" | "tw" | "hk" | "mo" => return Language::English,
            _ => {}
        }
    }
    Language::Chinese
}

/// Los idiomas de la interfaz del sistema, en su orden de preferencia, como
/// los lee OCS para su idioma «Sistema».
fn system_languages() -> Vec<String> {
    DesktopLanguageRequester::requested_languages()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// El idioma de la interfaz que OCS da al iniciar el proceso del complemento
/// (`ocs_plugin_api::host_language()`). En las pruebas lo dan solo los
/// procesos que inicia `started_by_ocs`: una `OCS_LANGUAGE` que quede en el
/// entorno de quien las corre no cambia sus textos.
fn given_language() -> Option<String> {
    // En las pruebas, solo un proceso de `started_by_ocs` sigue adelante.
    #[cfg(test)]
    expected_language()?;
    ocs_plugin_api::host_language()
}

/// El idioma de OCS: el que da al iniciar el complemento o, si no lo da, el
/// que decide `fallback`.
fn ocs_language(fallback: &[String]) -> Language {
    Language::choose(given_language().as_deref(), fallback)
}

/// El idioma en que se decide hablar al iniciarse el complemento: el de OCS
/// o, si no lo da, el del sistema. Las pruebas comparan los textos
/// originales, así que en lugar del idioma de la máquina hablan castellano,
/// salvo dentro de `speaking`.
fn detect() -> Language {
    if cfg!(test) {
        ocs_language(&[Language::Spanish.tag().to_string()])
    } else {
        ocs_language(&system_languages())
    }
}

/// El idioma de Steerline, decidido la primera vez que se pide; mientras se
/// arma un dibujo (`drawing`), el de lo que se dibuja.
pub fn language() -> Language {
    if let Some(language) = SPEAKING.with(Cell::get) {
        return language;
    }
    static CHOSEN: OnceLock<Language> = OnceLock::new();
    *CHOSEN.get_or_init(detect)
}

thread_local! {
    /// El idioma que habla este hilo por un rato: el de lo que se dibuja,
    /// dentro de `drawing`, y en las pruebas el que fija `speaking`.
    static SPEAKING: Cell<Option<Language>> = const { Cell::new(None) };
}

/// Lo que da `f` con Steerline hablando `language`, solo en este hilo.
fn speaking_in<T>(language: Language, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<Language>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SPEAKING.with(|speaking| speaking.set(self.0));
        }
    }
    let _restore = Restore(SPEAKING.with(|speaking| speaking.replace(Some(language))));
    f()
}

/// Lo que da `f` en cada idioma de Steerline, en el orden de `Language::ALL`:
/// para reconocer un texto guardado en cualquiera de ellos.
pub fn in_every_language<T>(f: impl Fn() -> T) -> Vec<T> {
    Language::ALL
        .into_iter()
        .map(|language| speaking_in(language, &f))
        .collect()
}

/// Lo que da `f` en el idioma de lo que se dibuja (`Language::drawing`): en
/// el de Steerline o, si no se escribe con letras latinas, en inglés. Cada
/// texto que va al dibujo se arma aquí: la ficha, el perfil de velocidad, los
/// rótulos de las plantillas y la distancia menor de los choques, con el nombre
/// del vehículo y sus números.
pub fn drawing<T>(f: impl FnOnce() -> T) -> T {
    speaking_in(language().drawing(), f)
}

/// El catálogo de `language`, con el inglés de respaldo para un mensaje que
/// le falte.
fn catalog(language: Language) -> &'static FluentLanguageLoader {
    static CATALOGS: [OnceLock<FluentLanguageLoader>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    CATALOGS[language as usize].get_or_init(|| {
        let loader: FluentLanguageLoader = fluent_language_loader!();
        let id = language.tag().parse().expect("etiqueta de idioma válida");
        loader
            .load_languages(&Localizations, &[id])
            .expect("los catálogos van incluidos en el binario");
        // Sin las marcas Unicode de aislamiento alrededor de cada valor: un
        // texto del dibujo o un nombre lleva solo lo que se ve.
        loader.set_use_isolating(false);
        loader
    })
}

/// El catálogo del idioma de Steerline, el que usa `tr!`.
pub fn loader() -> &'static FluentLanguageLoader {
    catalog(language())
}

/// Un texto del catálogo en el idioma de Steerline: `tr!("mensaje")`,
/// `tr!("mensaje", "atributo")`, y con valores
/// `tr!("mensaje", "atributo", nombre = valor)`. `fl!` comprueba al compilar
/// que el mensaje, el atributo y los valores están en el catálogo de respaldo.
macro_rules! tr {
    ($($args:tt)+) => {
        i18n_embed_fl::fl!($crate::i18n::loader(), $($args)+)
    };
}

/// `text`, un número escrito por Rust (con punto decimal), con el separador
/// decimal del idioma: coma en castellano, francés, alemán, italiano,
/// portugués, polaco y finlandés, punto en inglés, chino, japonés y coreano.
/// Todos los números que se muestran pasan por aquí.
fn localized(text: String) -> String {
    match language().decimal_separator() {
        '.' => text,
        separator => text.replace('.', &separator.to_string()),
    }
}

/// `x` con `decimals` decimales, en el idioma de Steerline.
pub fn fixed(x: f64, decimals: usize) -> String {
    localized(format!("{x:.decimals$}"))
}

/// `x` en su forma más corta que se lee igual (la de `{}`), en el idioma de
/// Steerline.
pub fn shortest(x: f64) -> String {
    localized(x.to_string())
}

/// Un número como se escribe en un cuadro, con el separador decimal del
/// idioma: en castellano, francés, alemán, italiano, portugués, polaco y
/// finlandés, la coma o también el punto, por costumbre del CAD; en inglés,
/// chino, japonés y coreano, solo el punto, porque allí la coma separa los
/// miles. Con más de un separador no es un número: un separador de miles no se
/// toma nunca por el decimal. Las cifras y los signos que escribe un IME
/// chino, japonés o coreano, y el signo menos de un texto impreso, valen como
/// los ASCII (`ascii_form`).
pub fn parse_number(text: &str) -> Option<f64> {
    let text: String = text.trim().chars().map(ascii_form).collect();
    if text.chars().filter(|c| matches!(c, ',' | '.')).count() > 1 {
        return None;
    }
    if language().decimal_separator() == '.' && text.contains(',') {
        return None;
    }
    text.replace(',', ".").parse().ok()
}

/// `c` en ASCII si es una cifra, un separador o un signo escrito de otro
/// modo; si no, `c`. Son las cifras, el punto, la coma y los signos en ancho
/// completo (U+FF10 a U+FF19, U+FF0B a U+FF0E) de un IME chino, japonés o
/// coreano; el punto «。» (U+3002) que uno japonés o chino escribe con la
/// tecla del punto; la marca «ー» (U+30FC) que uno japonés escribe con la del
/// menos, y el signo menos «−» (U+2212) de los textos impresos.
fn ascii_form(c: char) -> char {
    match c {
        '\u{FF10}'..='\u{FF19}' | '\u{FF0B}'..='\u{FF0E}' => {
            char::from_u32(u32::from(c) - 0xFEE0).unwrap_or(c)
        }
        '\u{3002}' => '.',
        '\u{30FC}' | '\u{2212}' => '-',
        _ => c,
    }
}

/// Lo que da `f` con Steerline hablando `language`, solo en este hilo: las
/// pruebas corren en paralelo.
#[cfg(test)]
pub fn speaking<T>(language: Language, f: impl FnOnce() -> T) -> T {
    speaking_in(language, f)
}

/// Si `c` es de la escritura del chino, el japonés o el coreano: un
/// ideograma, un kana, un hangul o un signo de ancho completo. En pantalla
/// ocupa el ancho de dos letras latinas.
#[cfg(test)]
pub fn is_cjk(c: char) -> bool {
    matches!(
        c,
        '\u{1100}'..='\u{11ff}'
            | '\u{2e80}'..='\u{2fdf}'
            | '\u{3000}'..='\u{303f}'
            | '\u{3040}'..='\u{30ff}'
            | '\u{3130}'..='\u{318f}'
            | '\u{31f0}'..='\u{31ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{ac00}'..='\u{d7af}'
            | '\u{f900}'..='\u{faff}'
            | '\u{fe30}'..='\u{fe4f}'
            | '\u{ff00}'..='\u{ff60}'
            | '\u{ffe0}'..='\u{ffe6}'
    )
}

/// En un proceso que inició `started_by_ocs`, la etiqueta del idioma que
/// debe hablar.
#[cfg(test)]
const EXPECTED_ENV: &str = "STEERLINE_TEST_EXPECTED_LANGUAGE";

/// OCS da su idioma en el entorno del proceso del complemento, y las pruebas
/// corren en hilos de un mismo proceso. Así que la prueba `test` (su ruta,
/// `módulo::prueba`) corre en un proceso nuevo de las pruebas, iniciado como
/// OCS inicia el complemento: con `OCS_LANGUAGE` como la da `given` (o sin
/// ella), sin tocar el entorno de las demás. Allí `expected_language` da
/// `expected`, el idioma que la prueba comprueba. Falla si la prueba no pasa
/// en ese proceso.
#[cfg(test)]
pub fn started_by_ocs(test: &str, given: Option<&str>, expected: Language) {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", test])
        .env(EXPECTED_ENV, expected.tag());
    match given {
        Some(tag) => child.env(ocs_plugin_api::HOST_LANGUAGE_ENV, tag),
        None => child.env_remove(ocs_plugin_api::HOST_LANGUAGE_ENV),
    };
    let output = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{given:?}: {stdout}"
    );
}

/// En un proceso que inició `started_by_ocs`, el idioma que debe hablar: el
/// de la etiqueta exacta de su catálogo, sin pasar por `Language::of_tag`,
/// que es lo que se prueba.
#[cfg(test)]
pub fn expected_language() -> Option<Language> {
    let tag = std::env::var(EXPECTED_ENV).ok()?;
    let language = Language::ALL.into_iter().find(|l| l.tag() == tag);
    Some(language.unwrap_or_else(|| panic!("idioma esperado desconocido: {tag}")))
}

#[cfg(test)]
mod stray;

/// Los atributos del mensaje `message` en el catálogo de `language` mismo,
/// sin el respaldo.
#[cfg(test)]
pub fn catalog_attributes(language: Language, message: &str) -> Vec<String> {
    let id = language.tag().parse().expect("etiqueta de idioma válida");
    catalog(language).with_message_iter(&id, |messages| {
        messages
            .filter(|m| m.id.name == message)
            .flat_map(|m| m.attributes.iter().map(|a| a.id.name.to_string()))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_syntax::ast;
    use std::collections::{BTreeMap, BTreeSet};

    fn system(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn ocs_language_in_spanish_gives_spanish() {
        for tag in ["es-ES", "es-CL", "es-419", "es", "ES-mx", " es-AR "] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Spanish,
                "{tag}"
            );
        }
    }

    #[test]
    fn ocs_language_in_french_gives_french() {
        for tag in [
            "fr-FR", "fr-CA", "fr-BE", "fr-CH", "fr", "FR-be", " fr-LU ", "fr_FR",
        ] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::French,
                "{tag}"
            );
        }
    }

    #[test]
    fn ocs_language_in_german_gives_german() {
        for tag in [
            "de-DE", "de-AT", "de-CH", "de-LI", "de", "DE-at", " de-LU ", "de_DE",
        ] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::German,
                "{tag}"
            );
        }
    }

    #[test]
    fn ocs_language_in_italian_gives_italian() {
        for tag in ["it-IT", "it-CH", "it-SM", "it", "IT-ch", " it-VA ", "it_IT"] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Italian,
                "{tag}"
            );
        }
    }

    #[test]
    fn ocs_language_in_japanese_or_korean_gives_it() {
        for tag in ["ja-JP", "ja", "JA-jp", " ja_JP "] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Japanese,
                "{tag}"
            );
        }
        for tag in ["ko-KR", "ko-KP", "ko", "KO-kr", " ko_KR "] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Korean,
                "{tag}"
            );
        }
    }

    /// Cualquier portugués da el de Brasil, el único catálogo portugués de
    /// Steerline y de OCS: el de Portugal, el de Angola y `pt` a secas.
    #[test]
    fn ocs_language_in_portuguese_gives_brazilian_portuguese() {
        for tag in [
            "pt-BR", "pt-PT", "pt-AO", "pt-MZ", "pt", "PT-br", " pt_BR ", "pt_PT",
        ] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Portuguese,
                "{tag}"
            );
        }
        assert_eq!(Language::Portuguese.tag(), "pt-BR");
    }

    #[test]
    fn ocs_language_in_polish_or_finnish_gives_it() {
        for tag in ["pl-PL", "pl", "PL-pl", " pl_PL "] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Polish,
                "{tag}"
            );
        }
        for tag in ["fi-FI", "fi", "FI-fi", " fi_FI "] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Finnish,
                "{tag}"
            );
        }
    }

    /// El chino simplificado, por su escritura (`Hans`) o, sin ella, por su
    /// región: China continental y Singapur. `zh` a secas también, como lo
    /// resuelve OCS.
    #[test]
    fn ocs_language_in_simplified_chinese_gives_chinese() {
        for tag in [
            "zh-CN",
            "zh-SG",
            "zh-Hans",
            "zh-Hans-CN",
            "zh-Hans-HK",
            "zh",
            "ZH-cn",
            " zh_CN ",
        ] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["en-US"])),
                Language::Chinese,
                "{tag}"
            );
        }
    }

    /// Solo la subetiqueta principal decide: `frr` (frisón septentrional) no
    /// es francés, ni `del` (delaware) alemán, ni `itl` (itelmeno) italiano,
    /// ni `jam` (criollo jamaiquino) japonés, ni `kok` (konkani) coreano, ni
    /// `pto` (zo'é) portugués, ni `plt` (malgache de la meseta) polaco, ni
    /// `fil` (filipino) finlandés, ni `zha` (chuang) chino. El neerlandés, que
    /// OCS tiene y Steerline no, y el sueco, que no tiene ninguno de los dos,
    /// muestran inglés, como el chino tradicional, por su escritura (`Hant`) o
    /// por su región (Taiwán, Hong Kong y Macao), mientras Steerline no tenga
    /// su catálogo.
    #[test]
    fn any_other_ocs_language_gives_english() {
        for tag in [
            "en-US",
            "en-GB",
            "nl-NL",
            "sv-SE",
            "et-EE",
            "frr-DE",
            "del",
            "itl",
            "jam",
            "kok-IN",
            "pto",
            "plt",
            "fil-PH",
            "zha",
            "zh-TW",
            "zh-HK",
            "zh-MO",
            "zh-Hant",
            "zh-Hant-TW",
            "zh-Hant-CN",
            "ZH-tw",
            "zh_HK",
        ] {
            assert_eq!(
                Language::choose(Some(tag), &system(&["es-ES"])),
                Language::English,
                "{tag}"
            );
        }
    }

    #[test]
    fn without_ocs_language_the_system_language_decides() {
        assert_eq!(
            Language::choose(None, &system(&["es-CL", "en-US"])),
            Language::Spanish
        );
        assert_eq!(
            Language::choose(None, &system(&["fr-CA", "es-ES"])),
            Language::French
        );
        assert_eq!(
            Language::choose(None, &system(&["de-DE", "es-ES"])),
            Language::German
        );
        assert_eq!(
            Language::choose(None, &system(&["it-IT", "de-DE"])),
            Language::Italian
        );
        assert_eq!(
            Language::choose(None, &system(&["zh-Hans-CN", "en-US"])),
            Language::Chinese
        );
        assert_eq!(
            Language::choose(None, &system(&["zh-Hant-TW", "zh-Hans-CN"])),
            Language::English
        );
        assert_eq!(
            Language::choose(None, &system(&["ja-JP", "en-US"])),
            Language::Japanese
        );
        assert_eq!(
            Language::choose(None, &system(&["ko-KR", "en-US"])),
            Language::Korean
        );
        assert_eq!(
            Language::choose(None, &system(&["pt-PT", "en-US"])),
            Language::Portuguese
        );
        assert_eq!(
            Language::choose(None, &system(&["pl-PL", "en-US"])),
            Language::Polish
        );
        assert_eq!(
            Language::choose(None, &system(&["fi-FI", "sv-FI"])),
            Language::Finnish
        );
        assert_eq!(
            Language::choose(None, &system(&["nl-NL", "it-IT"])),
            Language::English
        );
        // Vacío, como lo trata `host_language()`, es no darlo.
        assert_eq!(
            Language::choose(Some(""), &system(&["es-ES"])),
            Language::Spanish
        );
        assert_eq!(Language::choose(None, &[]), Language::English);
    }

    /// Cada caso corre la prueba `name` de este módulo en un proceso iniciado
    /// como lo inicia OCS (`started_by_ocs`), con `OCS_LANGUAGE` como la da el
    /// caso (o sin ella). Allí se comprueba que `ocs_language` da el idioma
    /// del caso.
    fn each_in_its_own_process(name: &str, cases: &[(Option<&str>, Language)]) {
        if let Some(expected) = expected_language() {
            assert_eq!(ocs_language(&system_languages()), expected);
            return;
        }
        for (given, expected) in cases {
            started_by_ocs(&format!("i18n::tests::{name}"), *given, *expected);
        }
    }

    /// El idioma del sistema, el que queda cuando OCS no da el suyo.
    fn system_language() -> Language {
        Language::choose(None, &system_languages())
    }

    /// El idioma es el que OCS da al iniciar el complemento; vacío o sin
    /// darlo, el del sistema.
    #[test]
    fn the_language_is_the_one_ocs_starts_the_plugin_with() {
        each_in_its_own_process(
            "the_language_is_the_one_ocs_starts_the_plugin_with",
            &[
                (Some("de-DE"), Language::German),
                (Some(""), system_language()),
                (None, system_language()),
            ],
        );
    }

    /// `OCS_LANGUAGE` del proceso, como la deja OCS al iniciar el complemento.
    /// En las pruebas solo la dan los procesos que inicia `started_by_ocs`.
    #[test]
    fn the_environment_variable_of_ocs_decides_and_unset_falls_back_to_the_system() {
        each_in_its_own_process(
            "the_environment_variable_of_ocs_decides_and_unset_falls_back_to_the_system",
            &[
                (Some("es-ES"), Language::Spanish),
                (Some("es-CL"), Language::Spanish),
                (Some("en-US"), Language::English),
                (Some("fr-FR"), Language::French),
                (Some("de-AT"), Language::German),
                (Some("it-IT"), Language::Italian),
                (Some("zh-CN"), Language::Chinese),
                (Some("zh-TW"), Language::English),
                (Some("ja-JP"), Language::Japanese),
                (Some("ko-KR"), Language::Korean),
                (Some("pt-BR"), Language::Portuguese),
                (Some("pl-PL"), Language::Polish),
                (Some("fi-FI"), Language::Finnish),
                (None, system_language()),
            ],
        );
    }

    /// Una `OCS_LANGUAGE` en el entorno de quien corre las pruebas no cambia
    /// sus textos: solo la leen los procesos que inicia `started_by_ocs`. La
    /// prueba se corre a sí misma en un proceso con `OCS_LANGUAGE=en-US`, que
    /// sigue hablando castellano.
    #[test]
    fn an_ocs_language_left_in_the_environment_does_not_change_the_tests() {
        const NAME: &str =
            "i18n::tests::an_ocs_language_left_in_the_environment_does_not_change_the_tests";
        if std::env::var_os(ocs_plugin_api::HOST_LANGUAGE_ENV).is_some() {
            assert_eq!(language(), Language::Spanish);
            return;
        }
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", NAME])
            .env(ocs_plugin_api::HOST_LANGUAGE_ENV, "en-US")
            .env_remove(EXPECTED_ENV)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}"
        );
    }

    #[test]
    fn tests_speak_spanish_unless_asked_and_only_on_their_thread() {
        assert_eq!(language(), Language::Spanish);
        speaking(Language::English, || {
            assert_eq!(language(), Language::English);
            let other = std::thread::spawn(language).join().unwrap();
            assert_eq!(other, Language::Spanish);
        });
        assert_eq!(language(), Language::Spanish);
    }

    /// Lo que se dibuja va en el idioma de Steerline si se escribe con letras
    /// latinas, y si no en inglés, con sus textos y sus números. Al salir de
    /// `drawing`, Steerline vuelve a hablar el idioma de antes.
    #[test]
    fn the_drawing_is_in_the_language_or_in_english_if_it_is_not_in_latin_script() {
        let not_latin = [Language::Chinese, Language::Japanese, Language::Korean];
        for spoken in Language::ALL {
            let drawn = if not_latin.contains(&spoken) {
                Language::English
            } else {
                spoken
            };
            assert_eq!(spoken.drawing(), drawn, "{spoken:?}");
            let texts = || (tr!("profile", "axis-speed"), fixed(2.5, 1));
            speaking(spoken, || {
                let (inside, drawn_texts) = drawing(|| (language(), texts()));
                assert_eq!(inside, drawn, "{spoken:?}");
                assert_eq!(drawn_texts, speaking(drawn, texts), "{spoken:?}");
                assert_eq!(language(), spoken, "{spoken:?}");
            });
        }
        assert_eq!(language(), Language::Spanish);
    }

    #[test]
    fn numbers_use_the_decimal_separator_of_each_language() {
        assert_eq!(fixed(1.5, 2), "1,50");
        assert_eq!(fixed(-0.25, 1), "-0,2");
        assert_eq!(fixed(12.0, 0), "12");
        assert_eq!(shortest(2.5), "2,5");
        assert_eq!(shortest(3.0), "3");
        speaking(Language::English, || {
            assert_eq!(fixed(1.5, 2), "1.50");
            assert_eq!(fixed(-0.25, 1), "-0.2");
            assert_eq!(fixed(12.0, 0), "12");
            assert_eq!(shortest(2.5), "2.5");
            assert_eq!(shortest(3.0), "3");
        });
        // El francés, el alemán, el italiano, el portugués, el polaco y el
        // finlandés escriben la coma decimal, como el castellano.
        for language in [
            Language::French,
            Language::German,
            Language::Italian,
            Language::Portuguese,
            Language::Polish,
            Language::Finnish,
        ] {
            speaking(language, || {
                assert_eq!(fixed(1.5, 2), "1,50", "{language:?}");
                assert_eq!(fixed(-0.25, 1), "-0,2", "{language:?}");
                assert_eq!(fixed(12.0, 0), "12", "{language:?}");
                assert_eq!(shortest(2.5), "2,5", "{language:?}");
                assert_eq!(shortest(3.0), "3", "{language:?}");
            });
        }
        // El chino, el japonés y el coreano, el punto, como el inglés.
        for language in [Language::Chinese, Language::Japanese, Language::Korean] {
            speaking(language, || {
                assert_eq!(fixed(1.5, 2), "1.50", "{language:?}");
                assert_eq!(fixed(-0.25, 1), "-0.2", "{language:?}");
                assert_eq!(fixed(12.0, 0), "12", "{language:?}");
                assert_eq!(shortest(2.5), "2.5", "{language:?}");
                assert_eq!(shortest(3.0), "3", "{language:?}");
            });
        }
    }

    /// Un IME chino, japonés o coreano puede escribir las cifras, el punto, la
    /// coma y los signos en ancho completo; uno japonés o chino escribe «。»
    /// con la tecla del punto, y uno japonés, «ー» con la del menos; un texto
    /// impreso trae el signo menos «−». Se leen como los ASCII, con las mismas
    /// reglas del separador.
    #[test]
    fn digits_and_signs_typed_with_an_ime_are_read_as_numbers() {
        speaking(Language::Japanese, || {
            assert_eq!(parse_number("１２．５"), Some(12.5));
            assert_eq!(parse_number("－３"), Some(-3.0));
            assert_eq!(parse_number("\u{3000}２．５\u{3000}"), Some(2.5));
            assert_eq!(parse_number("１２。５"), Some(12.5));
            assert_eq!(parse_number("ー３"), Some(-3.0));
            assert_eq!(parse_number("−3"), Some(-3.0));
            for text in ["１，５", "１．５００．０００", "１２　ｍ"] {
                assert_eq!(parse_number(text), None, "{text}");
            }
            assert_eq!(parse_number("１２。５。０"), None);
        });
        speaking(Language::Chinese, || {
            assert_eq!(parse_number("１２。５"), Some(12.5));
        });
        assert_eq!(parse_number("１２，５"), Some(12.5));
        assert_eq!(parse_number("−2,5"), Some(-2.5));
    }

    /// En castellano, francés, alemán, italiano, portugués, polaco y finlandés
    /// se lee la coma decimal y también el punto, por costumbre del CAD; en
    /// inglés, chino, japonés y coreano, solo el punto: allí la coma es la de
    /// los miles («10,430» en una ficha japonesa). Con más de un separador no
    /// es un número: nunca se lee uno mil veces más chico.
    #[test]
    fn typed_numbers_read_the_decimal_separator_of_each_language() {
        assert_eq!(parse_number("2,5"), Some(2.5));
        assert_eq!(parse_number(" 2.5 "), Some(2.5));
        assert_eq!(parse_number("-12"), Some(-12.0));
        assert_eq!(parse_number("1,500"), Some(1.5));
        for text in ["1.500,5", "1,500.5", "1.500.000", "1,2,3", "12 m", ""] {
            assert_eq!(parse_number(text), None, "{text}");
        }
        for language in [
            Language::English,
            Language::Chinese,
            Language::Japanese,
            Language::Korean,
        ] {
            speaking(language, || {
                assert_eq!(parse_number(" 2.5 "), Some(2.5), "{language:?}");
                assert_eq!(parse_number("-12"), Some(-12.0), "{language:?}");
                for text in [
                    "2,5",
                    "1,5",
                    "1,500",
                    "10,430",
                    "1,500.5",
                    "1.500.000",
                    "12 m",
                    "",
                ] {
                    assert_eq!(parse_number(text), None, "{language:?} {text}");
                }
            });
        }
        // En francés, en alemán, en italiano, en portugués, en polaco y en
        // finlandés, como en castellano: la coma o el punto.
        for language in [
            Language::French,
            Language::German,
            Language::Italian,
            Language::Portuguese,
            Language::Polish,
            Language::Finnish,
        ] {
            speaking(language, || {
                assert_eq!(parse_number("2,5"), Some(2.5), "{language:?}");
                assert_eq!(parse_number(" 2.5 "), Some(2.5), "{language:?}");
                assert_eq!(parse_number("1,500"), Some(1.5), "{language:?}");
                for text in ["1.500,5", "1,500.5", "1.500.000", "12 m", ""] {
                    assert_eq!(parse_number(text), None, "{language:?} {text}");
                }
            });
        }
    }

    /// Las claves (mensaje y atributo; `""` es el valor del mensaje) de un
    /// catálogo, cada una con los valores (`$nombre`) que usa.
    type Keys = BTreeMap<(String, String), BTreeSet<String>>;

    fn source(language: Language) -> String {
        let file = Localizations::get(&format!("{}/steerline.ftl", language.tag()))
            .unwrap_or_else(|| panic!("falta el catálogo {}", language.tag()));
        // Como lo lee `load_languages`: un clon de Windows puede traer CRLF.
        String::from_utf8(file.data.to_vec())
            .expect("el catálogo es UTF-8")
            .replace("\r\n", "\n")
    }

    fn variables(pattern: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
        for element in &pattern.elements {
            if let ast::PatternElement::Placeable { expression } = element {
                expression_variables(expression, out);
            }
        }
    }

    fn expression_variables(expression: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
        match expression {
            ast::Expression::Select { selector, variants } => {
                inline_variables(selector, out);
                for variant in variants {
                    variables(&variant.value, out);
                }
            }
            ast::Expression::Inline(inline) => inline_variables(inline, out),
        }
    }

    fn inline_variables(inline: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
        match inline {
            ast::InlineExpression::VariableReference { id } => {
                out.insert(id.name.to_string());
            }
            ast::InlineExpression::FunctionReference { arguments, .. } => {
                for argument in &arguments.positional {
                    inline_variables(argument, out);
                }
                for argument in &arguments.named {
                    inline_variables(&argument.value, out);
                }
            }
            ast::InlineExpression::Placeable { expression } => {
                expression_variables(expression, out)
            }
            _ => {}
        }
    }

    fn keys(language: Language) -> Keys {
        let text = source(language);
        let resource = match fluent_syntax::parser::parse(text.as_str()) {
            Ok(resource) => resource,
            Err((_, errors)) => panic!("{}: Fluent no válido: {errors:?}", language.tag()),
        };
        let mut keys = Keys::new();
        let mut add = |message: &str, attribute: &str, pattern: &ast::Pattern<&str>| {
            let mut used = BTreeSet::new();
            variables(pattern, &mut used);
            let key = (message.to_string(), attribute.to_string());
            assert!(
                keys.insert(key.clone(), used).is_none(),
                "{}: {key:?} repetido",
                language.tag()
            );
        };
        for entry in &resource.body {
            match entry {
                ast::Entry::Message(message) => {
                    if let Some(value) = &message.value {
                        add(message.id.name, "", value);
                    }
                    for attribute in &message.attributes {
                        add(message.id.name, attribute.id.name, &attribute.value);
                    }
                }
                ast::Entry::Junk { content } => {
                    panic!("{}: texto que no es Fluent: {content}", language.tag())
                }
                _ => {}
            }
        }
        keys
    }

    /// Los nombres de los vehículos incluidos y de sus mercados
    /// (`names::TRANSLATED_DATA`) no están en castellano, que los lee de las
    /// fichas; cada uno de los otros catálogos los tiene todos, con las mismas
    /// claves. Todo lo demás está en todos los catálogos, con los mismos
    /// valores.
    #[test]
    fn the_catalogs_have_the_same_messages_with_the_same_values() {
        let data = |key: &(String, String)| crate::names::TRANSLATED_DATA.contains(&key.0.as_str());
        let spanish = keys(Language::Spanish);
        assert!(!spanish.is_empty());
        assert!(!spanish.keys().any(data), "datos traducidos en es-ES");
        let english_data: Vec<_> = keys(Language::English)
            .into_keys()
            .filter(|k| data(k))
            .collect();
        assert!(english_data.len() > 70, "{}", english_data.len());
        for language in Language::ALL {
            if language == Language::Spanish {
                continue;
            }
            let tag = language.tag();
            let mut translated = keys(language);
            let translated_data: Vec<_> = translated.keys().filter(|k| data(k)).cloned().collect();
            assert_eq!(translated_data, english_data, "{tag}: vehículos y mercados");
            translated.retain(|key, _| !data(key));
            let only_spanish: Vec<_> = spanish
                .keys()
                .filter(|k| !translated.contains_key(*k))
                .collect();
            let only_translated: Vec<_> = translated
                .keys()
                .filter(|k| !spanish.contains_key(*k))
                .collect();
            assert!(only_spanish.is_empty(), "falta en {tag}: {only_spanish:?}");
            assert!(
                only_translated.is_empty(),
                "solo en {tag}: {only_translated:?}"
            );
            for (key, used) in &spanish {
                assert_eq!(
                    used, &translated[key],
                    "{tag}: valores distintos en {key:?}"
                );
            }
        }
    }

    /// Cada texto se forma sin errores en todos los idiomas, sin marcas de
    /// aislamiento y sin quedar vacío, y nunca cae al respaldo inglés. Ninguna
    /// línea suya empieza con `#`: un comentario sangrado dentro de un mensaje
    /// sería, para Fluent, texto del atributo de arriba y se vería en OCS.
    #[test]
    fn every_message_renders_in_every_language() {
        for language in Language::ALL {
            let loader = catalog(language);
            let keys = keys(language);
            for ((message, attribute), used) in &keys {
                let text = loader
                    .with_fluent_message_and_bundle(message, |found, bundle| {
                        assert_eq!(
                            bundle.locales.first().map(ToString::to_string).as_deref(),
                            Some(language.tag()),
                            "{message}.{attribute} cae a otro idioma"
                        );
                        let pattern = if attribute.is_empty() {
                            found.value()
                        } else {
                            found.get_attribute(attribute).map(|a| a.value())
                        }
                        .expect("la clave existe");
                        let args = used.iter().map(|name| (name.as_str(), 2)).collect();
                        let mut errors = Vec::new();
                        let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
                        assert!(errors.is_empty(), "{message}.{attribute}: {errors:?}");
                        text.into_owned()
                    })
                    .expect("el mensaje existe");
                assert!(!text.trim().is_empty(), "{message}.{attribute} vacío");
                assert!(
                    !text.contains(['\u{2068}', '\u{2069}']),
                    "{message}.{attribute}: {text:?}"
                );
                assert!(
                    !text.lines().any(|line| line.trim_start().starts_with('#')),
                    "{}: {message}.{attribute}: {text:?}",
                    language.tag()
                );
            }
        }
    }

    /// Un texto con cantidad concuerda con cualquier número: en los idiomas con
    /// singular y plural, solo 1 va en singular; en los demás, la frase sirve igual
    /// para todos.
    #[test]
    fn a_count_agrees_with_its_number_in_every_language() {
        for language in Language::ALL {
            let said = |count: usize| {
                let text = speaking(language, || tr!("clearance", "unread", count = count));
                assert_eq!(
                    text.matches(char::is_numeric).count(),
                    count.to_string().len()
                );
                text.replace(&count.to_string(), "#")
            };
            let many = said(2);
            for count in [3, 5, 11, 21, 22, 101] {
                assert_eq!(said(count), many, "{language:?}: {count}");
            }
            let one_form = matches!(
                language,
                Language::Chinese
                    | Language::Japanese
                    | Language::Korean
                    | Language::Polish
                    | Language::Finnish
            );
            assert_eq!(said(1) == many, one_form, "{language:?}");
        }
    }

    #[test]
    fn tr_reads_the_catalog_of_the_language_spoken() {
        let spanish = tr!("plugin", "description");
        let english = speaking(Language::English, || tr!("plugin", "description"));
        let french = speaking(Language::French, || tr!("plugin", "description"));
        let german = speaking(Language::German, || tr!("plugin", "description"));
        let italian = speaking(Language::Italian, || tr!("plugin", "description"));
        let chinese = speaking(Language::Chinese, || tr!("plugin", "description"));
        let japanese = speaking(Language::Japanese, || tr!("plugin", "description"));
        let korean = speaking(Language::Korean, || tr!("plugin", "description"));
        let portuguese = speaking(Language::Portuguese, || tr!("plugin", "description"));
        let polish = speaking(Language::Polish, || tr!("plugin", "description"));
        let finnish = speaking(Language::Finnish, || tr!("plugin", "description"));
        assert!(spanish.starts_with("Trayectorias de giro"), "{spanish}");
        assert!(english.starts_with("Vehicle"), "{english}");
        assert!(french.starts_with("Épures de giration"), "{french}");
        assert!(german.starts_with("Schleppkurven"), "{german}");
        assert!(italian.starts_with("Traiettorie di svolta"), "{italian}");
        assert!(chinese.starts_with("车辆转向行驶轨迹"), "{chinese}");
        assert!(japanese.starts_with("車両の旋回軌跡"), "{japanese}");
        assert!(korean.starts_with("차량 회전궤적"), "{korean}");
        assert!(
            portuguese.starts_with("Trajetórias de giro"),
            "{portuguese}"
        );
        assert!(polish.starts_with("Korytarze ruchu pojazdów"), "{polish}");
        assert!(finnish.starts_with("Ajoneuvojen ajourat"), "{finnish}");
    }
}
