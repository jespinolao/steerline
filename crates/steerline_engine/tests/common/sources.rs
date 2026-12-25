//! The checks every vehicle file is held to, built-in or contributed: some
//! source backs each required field, no source carries a link, and the
//! Spanish texts that explain a derived value write decimals with a comma.
//! Shared by library.rs and contributing.rs.

use steerline_engine::vehicle::{HeightBasis, Silhouette};
use steerline_engine::Vehicle;

/// Campos que toda fuente debe cubrir entre todas las del vehículo.
pub const REQUIRED_FIELDS: [&str; 9] = [
    "corner_chamfer",
    "length",
    "width",
    "front_overhang",
    "rear_overhang",
    "wheelbase",
    "track",
    "tyre_width",
    "max_steer",
];

/// Some source backs each of `REQUIRED_FIELDS`, and every source names its
/// document and where in it the value is.
pub fn assert_every_value_has_a_source(v: &Vehicle) {
    assert!(!v.sources.is_empty(), "{} sin fuentes", v.id);
    let claimed = |name: &str| v.sources.iter().any(|s| s.fields.iter().any(|f| f == name));
    for field in REQUIRED_FIELDS {
        // An axle field may be backed per axle (`steer_axle.tyre_width`
        // and `rear_axle.tyre_width`) instead of by its plain name.
        let per_axle = ["steer_axle", "rear_axle"]
            .iter()
            .all(|axle| claimed(&format!("{axle}.{field}")));
        assert!(
            claimed(field) || per_axle,
            "{}: ninguna fuente respalda {field}",
            v.id
        );
    }
    for s in &v.sources {
        assert!(!s.locator.is_empty() && !s.document.is_empty(), "{}", v.id);
    }
}

/// Las marcas de un enlace, en minúsculas: se buscan sin distinguir
/// mayúsculas (`link_marks_in`). Van partidas para que la guardia del
/// repositorio (`tests/repository_links.rs`) no las cuente como enlaces de
/// este archivo.
pub const LINK_MARKS: [&str; 3] = [
    concat!("http", "://"),
    concat!("https", "://"),
    concat!("www", "."),
];

/// Dónde empieza cada marca de `LINK_MARKS` en `text`, sin distinguir
/// mayúsculas, y cuál es. El prefijo «www» de un enlace con esquema cuenta
/// con el esquema.
pub fn link_marks_in(text: &str) -> Vec<(usize, &'static str)> {
    // En ASCII, las minúsculas ocupan los mismos bytes.
    let lower = text.to_ascii_lowercase();
    let mut found: Vec<(usize, &'static str)> = LINK_MARKS
        .iter()
        .flat_map(|mark| lower.match_indices(mark).map(|(i, _)| (i, *mark)))
        .filter(|&(i, _)| !lower[..i].ends_with("//"))
        .collect();
    found.sort_unstable();
    found
}

/// Finales de un nombre de host: los dominios genéricos y los de los países
/// de las fuentes. Faltan `md`, `rs`, `sh` y `py`, que son también
/// extensiones de archivo (`README.md`, `lock_to_lock.rs`, `instalar.sh`,
/// `avisos_terceros.py`).
const HOST_ENDINGS: [&str; 65] = [
    "com", "org", "net", "edu", "gov", "info", "io", "co", "biz", "eu", "cl", "ar", "pe", "mx",
    "br", "es", "de", "uk", "au", "nz", "jp", "cn", "fr", "it", "us", "ca", "nl", "be", "ch", "at",
    "se", "no", "dk", "fi", "pt", "ie", "za", "kr", "ru", "pl", "cz", "tw", "hk", "ke", "lv", "il",
    "mw", "sk", "is", "gh", "hn", "hr", "am", "mz", "ua", "tz", "zm", "ng", "la", "lt", "et", "ug",
    "sl", "lr", "ss",
];

/// Sitios que alojan copias de documentos: una fuente no los nombra, tampoco
/// sin su dominio («copia en Scribd»).
const HOSTING_SITES: [&str; 13] = [
    "scribd",
    "slideshare",
    "issuu",
    "yumpu",
    "manualslib",
    "studylib",
    "docplayer",
    "pdfcoffee",
    "calameo",
    "fliphtml5",
    "archive.org",
    "wayback",
    "cedengineering",
];

/// `token` empieza con un nombre de host: lo que va antes de su primera
/// barra, sin usuario ni puerto, tiene dos partes o más, de letras, cifras o
/// guiones, y la última es de `HOST_ENDINGS`.
fn names_a_host(token: &str) -> bool {
    let authority = token.split('/').next().unwrap_or_default();
    authority.split(['@', ':']).any(|piece| {
        let labels: Vec<&str> = piece.trim_matches('.').split('.').collect();
        labels.len() >= 2
            && labels.iter().all(|label| {
                !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
            && HOST_ENDINGS.contains(&labels[labels.len() - 1].to_ascii_lowercase().as_str())
    })
}

/// Los nombres de host de `text`, sin esquema, con dónde empieza cada uno:
/// una palabra cuyo comienzo, hasta la primera barra, es un nombre de host
/// (`scribd.com/document/123`, `web.archive.org`), y cada sitio de
/// `HOSTING_SITES` nombrado como palabra, salvo dentro de un host ya hallado.
pub fn hosts_in(text: &str) -> Vec<(usize, &str)> {
    let in_token = |c: char| c.is_ascii_alphanumeric() || "._%~+/:@-".contains(c);
    let mut found: Vec<(usize, &str)> = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (start, in_token(c)) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                let token = text[s..i].trim_end_matches(['.', ':']);
                if names_a_host(token) {
                    found.push((s, token));
                }
                start = None;
            }
            _ => {}
        }
    }
    let lower = text.to_ascii_lowercase();
    let spans: Vec<(usize, usize)> = found.iter().map(|&(s, t)| (s, s + t.len())).collect();
    for site in HOSTING_SITES {
        for (i, _) in lower.match_indices(site) {
            let end = i + site.len();
            let before = lower[..i].chars().next_back();
            let after = lower[end..].chars().next();
            let word = !before.is_some_and(|c| c.is_ascii_alphanumeric())
                && !after.is_some_and(|c| c.is_ascii_alphanumeric());
            if word && !spans.iter().any(|&(s, e)| i >= s && i < e) {
                found.push((i, &text[i..end]));
            }
        }
    }
    found.sort_unstable();
    found
}

/// No source carries a link or names a site, in any case: the document, the
/// locator and the derived text of every source and of every unit's height
/// name the document and where in it the value is (table, page, figure or
/// row), never where a copy is.
pub fn assert_sources_have_no_links(v: &Vehicle) {
    let mut texts: Vec<(String, &str)> = Vec::new();
    for (k, s) in v.sources.iter().enumerate() {
        let place = format!("fuente {} ({})", k + 1, s.fields.join(", "));
        texts.push((format!("{place}, document"), &s.document));
        texts.push((format!("{place}, locator"), &s.locator));
        if let Some(derived) = &s.derived {
            texts.push((format!("{place}, derived"), derived));
        }
    }
    for (k, unit) in v.units.iter().enumerate() {
        let Some(height) = &unit.height else {
            continue;
        };
        for (field, text) in [
            ("document", &height.document),
            ("locator", &height.locator),
            ("derived", &height.derived),
        ] {
            if let Some(text) = text {
                texts.push((format!("altura de la unidad {}, {field}", k + 1), text));
            }
        }
    }
    for (place, text) in texts {
        if let Some((_, mark)) = link_marks_in(text).first() {
            panic!("{}: {place} trae un enlace («{mark}»): {text}", v.id);
        }
        if let Some((_, host)) = hosts_in(text).first() {
            panic!("{}: {place} nombra un sitio («{host}»): {text}", v.id);
        }
    }
}

/// The texts that explain a derived value or a height (`derived`) are in
/// Spanish and write decimals with a comma. A number with two points or
/// more is the number of a section, as AASHTO's 2.8.1, not a decimal.
pub fn assert_derived_decimals_use_a_comma(v: &Vehicle) {
    let heights = v
        .units
        .iter()
        .filter_map(|u| u.height.as_ref()?.derived.as_ref());
    for text in v
        .sources
        .iter()
        .filter_map(|s| s.derived.as_ref())
        .chain(heights)
    {
        let text = text.replace("295/80R22.5", "");
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if !chars[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            // Each run of digits and points, without the point that ends a
            // sentence after it.
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let run: String = chars[start..i].iter().collect();
            let run = run.trim_end_matches('.');
            assert!(
                run.matches('.').count() != 1,
                "{}: «{run}» en «{text}»",
                v.id
            );
        }
    }
}

/// Each unit's height says where it comes from, as the library requires
/// (`catalogue_has_3d_geometry_at_every_documented_height`, in
/// `src/model_3d.rs`): never declared; its document and where in it; the
/// rule of a height taken from elsewhere; and, on a manufacturer's vehicle,
/// always its own sheet.
pub fn assert_heights_are_published(v: &Vehicle) {
    let given = |s: &Option<String>| s.as_deref().is_some_and(|s| !s.trim().is_empty());
    for (k, unit) in v.units.iter().enumerate() {
        let n = k + 1;
        let height = unit
            .height
            .as_ref()
            .unwrap_or_else(|| panic!("{}: unidad {n} sin altura", v.id));
        let basis = height
            .basis
            .unwrap_or_else(|| panic!("{}: unidad {n}: la altura no dice de dónde sale", v.id));
        assert_ne!(
            basis,
            HeightBasis::Declared,
            "{}: unidad {n}: una altura declarada no tiene fuente",
            v.id
        );
        assert!(
            given(&height.document) && given(&height.locator),
            "{}: unidad {n}: la altura no dice su documento ni dónde está",
            v.id
        );
        if basis == HeightBasis::Reference {
            assert!(
                given(&height.derived),
                "{}: unidad {n}: la altura de referencia no dice su regla",
                v.id
            );
        }
        if v.id.starts_with("ficha-") || v.id.starts_with("yutong-") {
            assert_eq!(
                basis,
                HeightBasis::Published,
                "{}: unidad {n}: la altura de un vehículo de fabricante debe ser publicada",
                v.id
            );
        }
    }
}

/// The silhouette a manufacturer's vehicle (`ficha-*`) of `class` is drawn
/// with, or `None` for a class the library does not have.
pub fn silhouette_of_class(class: &str) -> Option<Silhouette> {
    use Silhouette::*;
    Some(match class {
        "Automóvil" | "Sedán" | "SUV" | "Pickup" | "Motocicleta" | "Triciclo de reparto" => Auto,
        "Bus" => Bus,
        "Bus articulado" => BusArticulado,
        "Camión"
        | "Furgón"
        | "Ambulancia"
        | "Carro escala telescópica"
        | "Camión minero"
        | "Camión articulado"
        | "Cargador frontal"
        | "Cargador subterráneo LHD"
        | "Motoniveladora"
        | "Excavadora sobre orugas"
        | "Portacontenedores reach stacker"
        | "Grúa móvil"
        | "Grúa horquilla"
        | "Minicargador"
        | "Rodillo compactador"
        | "Carro bomba forestal"
        | "Retroexcavadora"
        | "Manipulador telescópico"
        | "Barredora compacta" => Camion,
        "Tractocamión" | "Tracto con cama baja" => Semirremolque,
        _ => return None,
    })
}

/// A manufacturer's vehicle (`ficha-*`) has a class of the library and is
/// drawn with that class's silhouette.
pub fn assert_silhouette_matches_class(v: &Vehicle) {
    if !v.id.starts_with("ficha-") {
        return;
    }
    let want = silhouette_of_class(&v.class)
        .unwrap_or_else(|| panic!("{}: la clase {} no está en la biblioteca", v.id, v.class));
    let name = match want {
        Silhouette::Auto => "auto",
        Silhouette::Bus => "bus",
        Silhouette::Camion => "camion",
        Silhouette::Semirremolque => "semirremolque",
        Silhouette::BusArticulado => "bus-articulado",
    };
    assert_eq!(
        v.silhouette,
        Some(want),
        "{}: la clase {} se dibuja con la silueta {name}",
        v.id,
        v.class
    );
}
