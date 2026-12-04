//! El estilo con que se dibujan las trayectorias de un dibujo: color, tipo de
//! línea y grosor de cada componente (recorrido, carrocería, ruedas
//! delanteras y traseras, siluetas y simulación), el relleno de la huella y
//! cada cuántos metros se agrega una silueta.
//!
//! Se guarda en el dibujo, en el registro `ESTILO` del diccionario
//! `STEERLINE`, y se lee cada vez que se dibuja una trayectoria. Un dibujo
//! sin ese registro se dibuja con el estilo por defecto, que es todo por capa:
//! exactamente como antes de que hubiera estilos. También se puede guardar
//! como predeterminado en un archivo JSON de la carpeta de Steerline del
//! usuario y cargarlo en otro dibujo.

use std::path::{Path, PathBuf};

use codec::entities::EntityCommon;
use codec::objects::{XRecordEntry, XRecordValue};
use codec::types::{Color, LineWeight};
use serde::{Deserialize, Serialize};

use crate::store::XRecordStore;

/// Versión del formato del estilo guardado.
pub const STYLE_VERSION: u32 = 1;
/// Diccionario del dibujo donde vive el estilo.
const DICTIONARY: [&str; 1] = ["STEERLINE"];
/// Nombre del registro del estilo en `DICTIONARY`.
pub const RECORD: &str = "ESTILO";
/// Código de grupo del texto de cada entrada.
const TEXT_CODE: i32 = 1;
/// Bytes de JSON por entrada.
const CHUNK_BYTES: usize = 250;
/// Nombre del archivo del estilo predeterminado.
const DEFAULT_FILE: &str = "estilo-predeterminado.json";

/// Tipo de línea continua, como lo nombra la tabla de tipos de línea.
pub const CONTINUOUS: &str = "Continuous";
/// Grosores de línea que se pueden elegir, en centésimas de milímetro: los que
/// guarda un DWG (cualquier otro valor se lee como «por defecto»).
pub const WEIGHTS: [i16; 24] = [
    0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200,
    211,
];
/// Achurados que se pueden elegir (además del relleno sólido).
pub const PATTERNS: [&str; 2] = ["ANSI31", "ANSI37"];
/// Transparencia máxima del relleno, en %.
pub const MAX_TRANSPARENCY: u8 = 90;
/// Rango de la separación de las líneas del achurado, en metros.
pub const SPACING_RANGE: (f64, f64) = (0.01, 100.0);
/// Rango de la separación de las siluetas por distancia, en metros (0 las
/// quita: una silueta por clic, como siempre).
pub const EVERY_RANGE: (f64, f64) = (1.0, 1000.0);
/// Separación por defecto de las líneas del achurado, en metros.
const DEFAULT_SPACING: f64 = 0.25;

/// Cómo se dibuja un componente. `None` en un campo es «por capa».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pen {
    /// Color ACI (1 a 255).
    #[serde(default)]
    pub color: Option<u8>,
    /// Nombre del tipo de línea (`Continuous` o uno de la tabla del dibujo).
    #[serde(default)]
    pub linetype: Option<String>,
    /// Grosor de línea en centésimas de milímetro (uno de `WEIGHTS`).
    #[serde(default)]
    pub weight: Option<i16>,
}

impl Pen {
    /// Pone el color, el tipo de línea y el grosor de este componente en
    /// `common`; lo que es por capa no se toca.
    pub fn apply(&self, common: &mut EntityCommon) {
        if let Some(color) = self.color {
            common.color = Color::Index(color);
        }
        if let Some(linetype) = &self.linetype {
            common.linetype = linetype.clone();
        }
        if let Some(weight) = self.weight {
            common.line_weight = LineWeight::Value(weight);
        }
    }
}

/// El relleno de la huella de la carrocería.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fill {
    /// Sin relleno, como siempre.
    #[default]
    None,
    /// Relleno sólido.
    Solid,
    /// Achurado con el patrón `pattern` (uno de `PATTERNS`).
    Hatch { pattern: String },
}

/// Los componentes que tienen estilo propio, en el orden del cuadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    /// El recorrido del centro del eje delantero y sus flechas.
    Path,
    /// La huella de la carrocería.
    Body,
    /// Las trazas de las ruedas de los ejes direccionales.
    FrontWheels,
    /// Las trazas de las ruedas de los demás ejes.
    RearWheels,
    /// Las siluetas del vehículo.
    Silhouettes,
    /// Lo que dibuja `STLN SIMULATE`.
    Simulation,
}

/// Cada componente con su clave (para el cuadro).
pub const COMPONENTS: [(Component, &str); 6] = [
    (Component::Path, "path"),
    (Component::Body, "body"),
    (Component::FrontWheels, "front"),
    (Component::RearWheels, "rear"),
    (Component::Silhouettes, "silhouettes"),
    (Component::Simulation, "simulation"),
];

impl Component {
    /// Su nombre en el cuadro, en el idioma de Steerline.
    pub fn name(self) -> String {
        match self {
            Component::Path => tr!("style", "path"),
            Component::Body => tr!("style", "body"),
            Component::FrontWheels => tr!("style", "front-wheels"),
            Component::RearWheels => tr!("style", "rear-wheels"),
            Component::Silhouettes => tr!("style", "silhouettes"),
            Component::Simulation => tr!("style", "simulation"),
        }
    }
}

/// El estilo de las trayectorias de un dibujo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub version: u32,
    #[serde(default)]
    pub path: Pen,
    #[serde(default)]
    pub body: Pen,
    #[serde(default)]
    pub front_wheels: Pen,
    #[serde(default)]
    pub rear_wheels: Pen,
    #[serde(default)]
    pub silhouettes: Pen,
    #[serde(default)]
    pub simulation: Pen,
    #[serde(default)]
    pub fill: Fill,
    /// Transparencia del relleno, en % (0 a `MAX_TRANSPARENCY`).
    #[serde(default)]
    pub fill_transparency: u8,
    /// Separación de las líneas del achurado, en metros.
    #[serde(default = "default_spacing")]
    pub hatch_spacing: f64,
    /// Una silueta cada tantos metros de recorrido, además de las de cada
    /// clic y las de los avisos; 0 no agrega ninguna.
    #[serde(default)]
    pub silhouettes_every: f64,
}

fn default_spacing() -> f64 {
    DEFAULT_SPACING
}

impl Default for Style {
    /// Todo por capa, sin relleno y una silueta por clic: como se dibujaba
    /// antes de que hubiera estilos.
    fn default() -> Self {
        Style {
            version: STYLE_VERSION,
            path: Pen::default(),
            body: Pen::default(),
            front_wheels: Pen::default(),
            rear_wheels: Pen::default(),
            silhouettes: Pen::default(),
            simulation: Pen::default(),
            fill: Fill::None,
            fill_transparency: 0,
            hatch_spacing: DEFAULT_SPACING,
            silhouettes_every: 0.0,
        }
    }
}

impl Style {
    pub fn pen(&self, component: Component) -> &Pen {
        match component {
            Component::Path => &self.path,
            Component::Body => &self.body,
            Component::FrontWheels => &self.front_wheels,
            Component::RearWheels => &self.rear_wheels,
            Component::Silhouettes => &self.silhouettes,
            Component::Simulation => &self.simulation,
        }
    }

    pub fn pen_mut(&mut self, component: Component) -> &mut Pen {
        match component {
            Component::Path => &mut self.path,
            Component::Body => &mut self.body,
            Component::FrontWheels => &mut self.front_wheels,
            Component::RearWheels => &mut self.rear_wheels,
            Component::Silhouettes => &mut self.silhouettes,
            Component::Simulation => &mut self.simulation,
        }
    }

    /// Por qué el estilo no sirve, o `None`.
    pub fn problem(&self) -> Option<String> {
        for (component, _) in COMPONENTS {
            let pen = self.pen(component);
            let name = component.name();
            if pen.color == Some(0) {
                return Some(tr!("style", "bad-color", name = name));
            }
            if pen.weight.is_some_and(|w| !WEIGHTS.contains(&w)) {
                return Some(tr!("style", "bad-weight", name = name));
            }
            if pen.linetype.as_deref().is_some_and(|l| l.trim().is_empty()) {
                return Some(tr!("style", "unnamed-linetype", name = name));
            }
        }
        if let Fill::Hatch { pattern } = &self.fill {
            if !PATTERNS.contains(&pattern.as_str()) {
                return Some(tr!(
                    "style",
                    "unknown-hatch",
                    pattern = pattern.as_str(),
                    known = PATTERNS.join(", ")
                ));
            }
        }
        if self.fill_transparency > MAX_TRANSPARENCY {
            return Some(tr!("style", "transparency-range", max = MAX_TRANSPARENCY));
        }
        let (low, high) = SPACING_RANGE;
        if !(self.hatch_spacing.is_finite()
            && self.hatch_spacing >= low
            && self.hatch_spacing <= high)
        {
            return Some(tr!(
                "style",
                "spacing-range",
                low = readable(low),
                high = readable(high)
            ));
        }
        let (low, high) = EVERY_RANGE;
        let every = self.silhouettes_every;
        if !(every == 0.0 || (every.is_finite() && every >= low && every <= high)) {
            return Some(tr!(
                "style",
                "every-range",
                low = readable(low),
                high = readable(high)
            ));
        }
        None
    }

    /// El estilo con cada tipo de línea escrito como lo escribe la tabla del
    /// dibujo `doc` (se buscan sin distinguir mayúsculas, `Continuous`
    /// incluido); los que la tabla no tiene pasan a por capa.
    pub fn resolved(mut self, doc: &codec::Document) -> Style {
        for (component, _) in COMPONENTS {
            let pen = self.pen_mut(component);
            if let Some(linetype) = pen.linetype.take() {
                pen.linetype = table_linetype(doc, &linetype);
            }
        }
        self
    }
}

/// El nombre del tipo de línea `name` como lo escribe la tabla de `doc`, si
/// la tabla lo tiene (sin distinguir mayúsculas).
pub fn table_linetype(doc: &codec::Document, name: &str) -> Option<String> {
    doc.line_types
        .names()
        .find(|n| n.eq_ignore_ascii_case(name))
        .map(str::to_string)
}

/// `x` sin ceros de más y con el separador decimal del idioma.
fn readable(x: f64) -> String {
    crate::i18n::shortest(x)
}

/// Los tipos de línea de `doc` que se pueden elegir además de por capa y
/// continua, en el orden de la tabla.
pub fn drawing_linetypes(doc: &codec::Document) -> Vec<String> {
    doc.line_types
        .names()
        .filter(|n| {
            !["ByLayer", "ByBlock", CONTINUOUS]
                .iter()
                .any(|k| k.eq_ignore_ascii_case(n))
        })
        .map(str::to_string)
        .collect()
}

/// El JSON de `style`.
pub fn to_json(style: &Style) -> String {
    // Datos propios sin claves no textuales; los números se comprueban antes.
    serde_json::to_string(style).expect("el estilo siempre se serializa")
}

/// El estilo de `json`, o por qué no se puede leer. Una versión posterior a
/// la que conoce este Steerline se rechaza antes de leer el resto.
pub fn from_json(json: &str) -> Result<Style, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|_| tr!("record", "cut-or-invalid"))?;
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(v) if v > u64::from(STYLE_VERSION) => Err(tr!(
            "record",
            "newer",
            version = v.to_string(),
            known = STYLE_VERSION.to_string()
        )),
        Some(_) => {
            let style: Style =
                serde_json::from_value(value).map_err(|_| tr!("record", "missing-data"))?;
            match style.problem() {
                Some(problem) => Err(problem),
                None => Ok(style),
            }
        }
        None => Err(tr!("record", "no-version")),
    }
}

/// El JSON de `style` en entradas de texto de a lo más 250 bytes, cortadas
/// siempre en el límite de un carácter.
pub fn encode(style: &Style) -> Vec<XRecordEntry> {
    let json = to_json(style);
    let mut entries = Vec::new();
    let mut rest = json.as_str();
    while !rest.is_empty() {
        let mut end = CHUNK_BYTES.min(rest.len());
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (chunk, tail) = rest.split_at(end);
        entries.push(XRecordEntry::string(TEXT_CODE, chunk));
        rest = tail;
    }
    entries
}

/// Inversa de `encode`.
pub fn decode(entries: &[XRecordEntry]) -> Result<Style, String> {
    let mut json = String::new();
    for entry in entries {
        match &entry.value {
            XRecordValue::String(text) if entry.code == TEXT_CODE => json.push_str(text),
            _ => return Err(tr!("record", "unknown-format")),
        }
    }
    from_json(&json)
}

/// El estilo guardado en el dibujo: `Ok(None)` si no tiene uno.
pub fn load<S: XRecordStore + ?Sized>(store: &S) -> Result<Option<Style>, String> {
    match store.read(&DICTIONARY, RECORD) {
        Ok(entries) => decode(&entries).map(Some),
        Err(_) => Ok(None),
    }
}

/// Guarda `style` en el dibujo: crea su registro o reemplaza el que hay.
pub fn save<S: XRecordStore + ?Sized>(store: &mut S, style: &Style) -> Result<(), String> {
    let entries = encode(style);
    if store.read(&DICTIONARY, RECORD).is_ok() {
        store.update(&DICTIONARY, RECORD, entries)
    } else {
        store.create(&DICTIONARY, RECORD, entries)
    }
}

/// El estilo con que se dibuja en `doc`: el guardado, con sus tipos de línea
/// que el dibujo no tiene pasados a por capa, o el por defecto. Devuelve
/// también los avisos (un estilo dañado o un tipo de línea que falta).
pub fn for_drawing<D: crate::doc::Doc + ?Sized>(doc: &D) -> Style {
    match load(doc) {
        Ok(Some(style)) => style.resolved(doc.document()),
        // Sin estilo, o si no se puede leer, todo va por capa.
        Ok(None) | Err(_) => Style::default(),
    }
}

/// Si `style` es el estilo que ya tiene el dibujo: el guardado o, sin uno,
/// el por defecto. Con un registro que no se puede leer, no lo es.
pub fn is_current<S: XRecordStore + ?Sized>(store: &S, style: &Style) -> bool {
    match load(store) {
        Ok(Some(saved)) => saved == *style,
        Ok(None) => *style == Style::default(),
        Err(_) => false,
    }
}

/// `%LOCALAPPDATA%\steerline-ocs\estilo-predeterminado.json` o
/// `~/.local/share/steerline-ocs/estilo-predeterminado.json`: junto a la
/// carpeta de vehículos del usuario.
pub fn default_path() -> Option<PathBuf> {
    let vehicles = steerline_engine::library::user_dir()?;
    Some(vehicles.parent()?.join(DEFAULT_FILE))
}

/// Guarda `style` como predeterminado en `path`; crea la carpeta si falta.
pub fn write_default(path: &Path, style: &Style) -> Result<(), String> {
    let temp = path.with_extension("json.tmp");
    let saved = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&temp, to_json(style)))
        .and_then(|()| std::fs::rename(&temp, path));
    saved.map_err(|_| {
        let _ = std::fs::remove_file(&temp);
        tr!(
            "style",
            "default-not-saved",
            path = path.display().to_string()
        )
    })
}

/// El estilo predeterminado guardado en `path`.
pub fn read_default(path: &Path) -> Result<Style, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|_| tr!("style", "no-default", path = path.display().to_string()))?;
    from_json(&text).map_err(|why| {
        tr!(
            "style",
            "default-unreadable",
            path = path.display().to_string(),
            why = why
        )
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;

    /// Un estilo con algo distinto en cada campo.
    pub(crate) fn sample() -> Style {
        Style {
            path: Pen {
                color: Some(5),
                linetype: Some(CONTINUOUS.into()),
                weight: Some(35),
            },
            body: Pen {
                color: Some(1),
                linetype: None,
                weight: Some(50),
            },
            front_wheels: Pen {
                color: Some(3),
                linetype: None,
                weight: None,
            },
            rear_wheels: Pen {
                color: Some(4),
                linetype: None,
                weight: Some(18),
            },
            silhouettes: Pen {
                color: Some(250),
                linetype: None,
                weight: None,
            },
            simulation: Pen {
                color: Some(6),
                linetype: None,
                weight: Some(25),
            },
            fill: Fill::Hatch {
                pattern: "ANSI31".into(),
            },
            fill_transparency: 60,
            hatch_spacing: 0.5,
            silhouettes_every: 10.0,
            ..Style::default()
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("steerline-style-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_style_round_trips_through_the_drawing() {
        let mut doc = FakeDoc::default();
        assert_eq!(load(&doc), Ok(None), "un dibujo nuevo no tiene estilo");
        save(&mut doc, &sample()).unwrap();
        assert_eq!(load(&doc), Ok(Some(sample())));
        let mut other = sample();
        other.fill = Fill::Solid;
        save(&mut doc, &other).unwrap();
        assert_eq!(load(&doc), Ok(Some(other.clone())), "se reemplaza");
        // Sobrevive a guardar y reabrir el dibujo, en DWG y en DXF.
        for saved in [doc.saved(), doc.saved_dxf()] {
            let reopened = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            assert_eq!(load(&reopened), Ok(Some(other.clone())));
        }
        // No se mezcla con las trayectorias.
        assert_eq!(doc.record_count(), 0);
    }

    #[test]
    fn a_long_style_is_cut_in_entries_of_at_most_250_bytes() {
        let mut style = sample();
        style.path.linetype = Some("ÑANDÚ".repeat(60));
        let entries = encode(&style);
        assert!(entries.len() > 1);
        for e in &entries {
            let XRecordValue::String(text) = &e.value else {
                panic!("{e:?}")
            };
            assert!(text.len() <= CHUNK_BYTES);
        }
        assert_eq!(decode(&entries), Ok(style));
    }

    #[test]
    fn a_style_without_new_fields_opens_with_their_defaults() {
        let style = from_json(r#"{"version":1}"#).unwrap();
        assert_eq!(style, Style::default());
    }

    #[test]
    fn a_newer_or_damaged_style_is_refused() {
        let newer = from_json(r#"{"version":2}"#).unwrap_err();
        assert!(newer.contains("más nueva"), "{newer}");
        assert!(from_json("{").is_err());
        assert!(from_json(r#"{"path":{}}"#).is_err());
        assert!(from_json(r#"{"version":1,"fill_transparency":95}"#).is_err());
        let mut doc = FakeDoc::default();
        doc.create(
            &DICTIONARY,
            RECORD,
            vec![XRecordEntry::string(TEXT_CODE, "{")],
        )
        .unwrap();
        assert_eq!(
            for_drawing(&doc),
            Style::default(),
            "un estilo dañado se dibuja por capa"
        );
    }

    #[test]
    fn out_of_range_values_are_problems() {
        type Change = Box<dyn Fn(&mut Style)>;
        let bad: Vec<Change> = vec![
            Box::new(|s| s.body.color = Some(0)),
            Box::new(|s| s.path.weight = Some(33)),
            Box::new(|s| s.rear_wheels.linetype = Some(" ".into())),
            Box::new(|s| {
                s.fill = Fill::Hatch {
                    pattern: "NADA".into(),
                }
            }),
            Box::new(|s| s.fill_transparency = 91),
            Box::new(|s| s.hatch_spacing = 0.0),
            Box::new(|s| s.hatch_spacing = f64::NAN),
            Box::new(|s| s.silhouettes_every = 0.5),
            Box::new(|s| s.silhouettes_every = -1.0),
            Box::new(|s| s.silhouettes_every = f64::INFINITY),
        ];
        for change in bad {
            let mut style = sample();
            change(&mut style);
            assert!(style.problem().is_some(), "{style:?}");
        }
        assert_eq!(sample().problem(), None);
        assert_eq!(Style::default().problem(), None);
    }

    #[test]
    fn a_linetype_is_written_with_the_table_spelling() {
        let mut doc = codec::Document::new();
        let mut dashed = codec::tables::LineType::new("Trazos_Largos");
        dashed.handle = doc.allocate_handle();
        doc.line_types.add(dashed).unwrap();
        let mut style = Style::default();
        style.body.linetype = Some("TRAZOS_LARGOS".into());
        style.path.linetype = Some("CONTINUOUS".into());
        let resolved = style.resolved(&doc);
        assert_eq!(resolved.body.linetype.as_deref(), Some("Trazos_Largos"));
        let table_continuous = table_linetype(&doc, CONTINUOUS).unwrap();
        assert_eq!(resolved.path.linetype, Some(table_continuous.clone()));
        // Y así llega a la entidad.
        let mut common = EntityCommon::new();
        resolved.body.apply(&mut common);
        assert_eq!(common.linetype, "Trazos_Largos");
        resolved.path.apply(&mut common);
        assert_eq!(common.linetype, table_continuous);
    }

    #[test]
    fn continuous_is_checked_against_the_table_too() {
        let mut doc = codec::Document::new();
        assert!(doc.line_types.remove(CONTINUOUS).is_some());
        assert_eq!(table_linetype(&doc, CONTINUOUS), None);
        let mut style = Style::default();
        style.rear_wheels.linetype = Some(CONTINUOUS.into());
        let resolved = style.resolved(&doc);
        assert_eq!(resolved.rear_wheels.linetype, None, "va por capa");
    }

    #[test]
    fn a_linetype_the_drawing_lacks_is_drawn_by_layer() {
        let doc = codec::Document::new();
        let mut style = sample();
        style.body.linetype = Some("TRAZOS".into());
        style.front_wheels.linetype = Some("continuous".into());
        let resolved = style.clone().resolved(&doc);
        assert_eq!(resolved.body.linetype, None);
        // Se escribe como lo escribe la tabla del dibujo.
        assert_eq!(resolved.front_wheels.linetype.as_deref(), Some(CONTINUOUS));
        assert_eq!(resolved.path.linetype.as_deref(), Some(CONTINUOUS));
        assert!(
            drawing_linetypes(&doc).is_empty(),
            "{:?}",
            drawing_linetypes(&doc)
        );
        let mut doc = codec::Document::new();
        let mut dashed = codec::tables::LineType::new("TRAZOS");
        dashed.handle = doc.allocate_handle();
        doc.line_types.add(dashed).unwrap();
        assert_eq!(drawing_linetypes(&doc), vec!["TRAZOS".to_string()]);
        assert_eq!(
            style.resolved(&doc).body.linetype.as_deref(),
            Some("TRAZOS")
        );
    }

    #[test]
    fn a_pen_sets_only_what_is_not_by_layer() {
        let mut common = EntityCommon::new();
        Pen::default().apply(&mut common);
        assert_eq!(common.color, Color::ByLayer);
        assert_eq!(common.linetype, "");
        assert_eq!(common.line_weight, LineWeight::ByLayer);
        sample().path.apply(&mut common);
        assert_eq!(common.color, Color::Index(5));
        assert_eq!(common.linetype, CONTINUOUS);
        assert_eq!(common.line_weight, LineWeight::Value(35));
    }

    #[test]
    fn the_default_file_is_saved_and_loaded() {
        let dir = scratch("default");
        let file = dir.join("sub").join(DEFAULT_FILE);
        let missing = read_default(&file).unwrap_err();
        assert!(
            missing.starts_with("No hay un estilo predeterminado"),
            "{missing}"
        );
        write_default(&file, &sample()).unwrap();
        assert_eq!(read_default(&file), Ok(sample()));
        let mut other = sample();
        other.silhouettes_every = 0.0;
        write_default(&file, &other).unwrap();
        assert_eq!(read_default(&file), Ok(other));
        std::fs::write(&file, "no es JSON").unwrap();
        let damaged = read_default(&file).unwrap_err();
        assert!(damaged.contains("no se puede leer"), "{damaged}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_default_file_lives_next_to_the_vehicles_folder() {
        if let (Some(file), Some(vehicles)) =
            (default_path(), steerline_engine::library::user_dir())
        {
            assert_eq!(file.parent(), vehicles.parent());
            assert_eq!(file.file_name().unwrap(), DEFAULT_FILE);
        }
    }
}
