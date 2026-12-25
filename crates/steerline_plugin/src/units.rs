//! Unidades del dibujo: metros por unidad según `INSUNITS` o según lo que se
//! eligió en Configuración (`STLN SETTINGS`).
//!
//! Lo elegido se guarda en el dibujo, en el registro `UNITS` del diccionario
//! `STEERLINE/SETTINGS`, fuera del de las trayectorias. Un dibujo sin ese
//! registro usa `INSUNITS`, exactamente como antes de que hubiera
//! Configuración. `INSUNITS` nunca se toca.
use codec::objects::{XRecordEntry, XRecordValue};
use serde::Serialize;
use steerline_engine::path::Click;

use crate::doc::Doc;
use crate::store::XRecordStore;

/// Las unidades que ofrece OCS como unidad del dibujo, en su orden, por su
/// código de `INSUNITS`. «Sin unidades» (0) no está: no mide nada y daría
/// metros, igual que «Metros».
pub const OFFERED: [i16; 8] = [4, 5, 6, 7, 1, 2, 3, 10];

/// El nombre con que OCS ofrece la unidad `code` (una de `OFFERED`), en el
/// idioma de Steerline: el de los catálogos de OCS.
fn unit_name(code: i16) -> String {
    match code {
        4 => tr!("units", "millimeters"),
        5 => tr!("units", "centimeters"),
        6 => tr!("units", "meters"),
        7 => tr!("units", "kilometers"),
        1 => tr!("units", "inches"),
        2 => tr!("units", "feet"),
        3 => tr!("units", "miles"),
        10 => tr!("units", "yards"),
        _ => String::new(),
    }
}

/// Cómo lee Steerline las unidades del dibujo para una trayectoria nueva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Choice {
    /// La unidad que declara `INSUNITS` (metros si no declara ninguna).
    #[default]
    Drawing,
    /// Una unidad fija, por su código de `INSUNITS` (uno de `OFFERED`).
    Fixed(i16),
}

impl Choice {
    /// Las opciones, en el orden del cuadro: «Según el dibujo» y las de
    /// `OFFERED`.
    pub fn all() -> Vec<Choice> {
        std::iter::once(Choice::Drawing)
            .chain(OFFERED.iter().map(|&code| Choice::Fixed(code)))
            .collect()
    }

    /// Cómo se rotula en el cuadro.
    pub fn label(self) -> String {
        match self {
            Choice::Drawing => tr!("units", "from-drawing"),
            Choice::Fixed(code) => unit_name(code),
        }
    }

    /// El valor de `INSUNITS` que equivale a una unidad fija; `None` es
    /// «según el dibujo».
    fn insunits(self) -> Option<i16> {
        match self {
            Choice::Drawing => None,
            Choice::Fixed(code) => Some(code),
        }
    }
}

/// La escala con que se dibuja una trayectoria nueva.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub meters_per_unit: f64,
}

/// La escala de una trayectoria nueva con `choice` en un dibujo cuyo
/// `INSUNITS` es `insunits`.
pub fn resolve(choice: Choice, insunits: i16) -> Resolved {
    // Sin elección, como antes de que hubiera Configuración.
    let (meters_per_unit, _) = meters_per_unit(choice.insunits().unwrap_or(insunits));
    Resolved { meters_per_unit }
}

/// Diccionario del dibujo donde vive la configuración de Steerline.
const DICTIONARY: [&str; 2] = ["STEERLINE", "SETTINGS"];
/// Nombre del registro de las unidades en `DICTIONARY`.
const RECORD: &str = "UNITS";
/// Versión del formato del registro. La 1 guardaba la unidad como texto
/// («drawing», «metres», «centimetres», «millimetres»); la 2, como su código de
/// `INSUNITS` (`null` es «según el dibujo»).
const VERSION: u32 = 2;
/// Código de grupo del texto de cada entrada.
const TEXT_CODE: i32 = 1;

/// Lo que guarda el registro.
#[derive(Serialize)]
struct Stored {
    version: u32,
    units: Option<i16>,
}

/// La unidad que dice el texto de un registro de la versión 1.
fn legacy(text: &str) -> Option<Choice> {
    Some(match text {
        "drawing" => Choice::Drawing,
        "metres" => Choice::Fixed(6),
        "centimetres" => Choice::Fixed(5),
        "millimetres" => Choice::Fixed(4),
        _ => return None,
    })
}

/// La unidad que dice el código de un registro de la versión 2.
fn coded(units: &serde_json::Value) -> Option<Choice> {
    if units.is_null() {
        return Some(Choice::Drawing);
    }
    let code = i16::try_from(units.as_i64()?).ok()?;
    OFFERED.contains(&code).then_some(Choice::Fixed(code))
}

/// Lo que está guardado en el dibujo: `Choice::Drawing` si no hay nada, o
/// por qué no se puede leer.
pub fn load<S: XRecordStore + ?Sized>(store: &S) -> Result<Choice, String> {
    let Ok(entries) = store.read(&DICTIONARY, RECORD) else {
        return Ok(Choice::Drawing);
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
        Some(version) => {
            let units = value.get("units");
            let read = match version {
                1 => units.and_then(serde_json::Value::as_str).and_then(legacy),
                _ => units.and_then(coded),
            };
            read.ok_or_else(|| tr!("record", "missing-data"))
        }
        None => Err(tr!("record", "no-version")),
    }
}

/// Guarda `choice` en el dibujo: crea su registro o reemplaza el que hay.
pub fn save<S: XRecordStore + ?Sized>(store: &mut S, choice: Choice) -> Result<(), String> {
    let stored = Stored {
        version: VERSION,
        units: choice.insunits(),
    };
    // Datos propios, sin claves no textuales ni números: no falla.
    let json = serde_json::to_string(&stored).expect("la configuración siempre se serializa");
    let entries = vec![XRecordEntry::string(TEXT_CODE, &json)];
    if store.read(&DICTIONARY, RECORD).is_ok() {
        store.update(&DICTIONARY, RECORD, entries)
    } else {
        store.create(&DICTIONARY, RECORD, entries)
    }
}

/// La escala de una trayectoria nueva en `doc`: la elegida en Configuración
/// o la de `INSUNITS`.
pub fn for_new_trajectory<D: Doc + ?Sized>(doc: &D) -> f64 {
    // Sin lo elegido o si no se puede leer, las unidades del dibujo.
    let choice = load(doc).unwrap_or_default();
    resolve(choice, doc.insunits()).meters_per_unit
}

/// `pt`, un punto en unidades del dibujo, en metros, con `meters_per_unit`
/// metros por unidad; `None` si no da un punto finito.
pub fn in_metres(pt: [f64; 3], meters_per_unit: f64) -> Option<Click> {
    let c = Click {
        x: pt[0] * meters_per_unit,
        y: pt[1] * meters_per_unit,
    };
    (c.x.is_finite() && c.y.is_finite()).then_some(c)
}

/// Metros que mide una unidad del dibujo según `INSUNITS`, y si se asumió el
/// metro porque el dibujo no declara unidad (0) o declara una que no se conoce.
/// Privada: la escala de una trayectoria nueva sale siempre de `resolve`.
fn meters_per_unit(insunits: i16) -> (f64, bool) {
    let metres = match insunits {
        1 => 0.0254,
        2 => 0.3048,
        3 => 1609.344,
        4 => 0.001,
        5 => 0.01,
        6 => 1.0,
        7 => 1000.0,
        8 => 2.54e-8,
        9 => 2.54e-5,
        10 => 0.9144,
        11 => 1e-10,
        12 => 1e-9,
        13 => 1e-6,
        14 => 0.1,
        15 => 10.0,
        16 => 100.0,
        17 => 1e9,
        18 => 1.495_978_707e11,
        19 => 9.460_730_472_580_8e15,
        20 => 3.085_677_581_491_4e16,
        // Pie, pulgada, yarda y milla de agrimensor de EE. UU.: 1 m = 39,37 in.
        21 => 1200.0 / 3937.0,
        22 => 100.0 / 3937.0,
        23 => 3600.0 / 3937.0,
        24 => 6_336_000.0 / 3937.0,
        // 0 es «sin unidad»; lo demás no es un valor de INSUNITS.
        _ => return (1.0, true),
    };
    (metres, false)
}

/// `x` con dos decimales y el separador decimal del idioma.
pub fn decimal(x: f64) -> String {
    crate::i18n::fixed(x, 2)
}

/// En la ficha se conserva el milímetro publicado y se muestra su procedencia;
/// una altura sin ella (un vehículo propio escrito a mano) dice «sin fuente».
pub(crate) fn height_text(height: &steerline_engine::BodyHeight) -> String {
    use steerline_engine::HeightBasis;

    let basis = match height.basis {
        Some(HeightBasis::Published) => tr!("height", "published"),
        Some(HeightBasis::Design) => tr!("height", "design"),
        Some(HeightBasis::Reference) => tr!("height", "reference"),
        Some(HeightBasis::Declared) => tr!("height", "declared"),
        None => tr!("height", "no-source"),
    };
    format!("{} m · {basis}", crate::i18n::fixed(height.metres, 3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;

    #[test]
    fn the_resolver_uses_the_drawing_unit_or_the_chosen_one() {
        let cases = [
            (Choice::Drawing, 4, 0.001),
            (Choice::Drawing, 5, 0.01),
            (Choice::Drawing, 6, 1.0),
            (Choice::Drawing, 0, 1.0),
            (Choice::Fixed(6), 4, 1.0),
            (Choice::Fixed(6), 5, 1.0),
            (Choice::Fixed(6), 6, 1.0),
            (Choice::Fixed(6), 0, 1.0),
            (Choice::Fixed(5), 4, 0.01),
            (Choice::Fixed(5), 5, 0.01),
            (Choice::Fixed(5), 6, 0.01),
            (Choice::Fixed(5), 0, 0.01),
            (Choice::Fixed(4), 4, 0.001),
            (Choice::Fixed(4), 5, 0.001),
            (Choice::Fixed(4), 6, 0.001),
            (Choice::Fixed(4), 0, 0.001),
        ];
        for (choice, insunits, metres) in cases {
            assert_eq!(
                resolve(choice, insunits).meters_per_unit,
                metres,
                "{choice:?} con INSUNITS {insunits}"
            );
        }
    }

    #[test]
    fn a_drawing_without_the_setting_follows_insunits() {
        let doc = FakeDoc::with_insunits(4);
        assert_eq!(load(&doc), Ok(Choice::Drawing));
    }

    #[test]
    fn the_choice_round_trips_through_the_drawing_and_insunits_is_untouched() {
        let mut doc = FakeDoc::with_insunits(4);
        save(&mut doc, Choice::Fixed(6)).unwrap();
        assert_eq!(load(&doc), Ok(Choice::Fixed(6)));
        save(&mut doc, Choice::Fixed(4)).unwrap();
        assert_eq!(load(&doc), Ok(Choice::Fixed(4)), "se reemplaza");
        assert_eq!(
            doc.list(&["STEERLINE", "SETTINGS"]),
            Ok(vec!["UNITS".to_string()]),
            "un solo registro, en el diccionario de la configuración"
        );
        assert_eq!(doc.insunits(), 4);
        for saved in [doc.saved(), doc.saved_dxf()] {
            let reopened = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            assert_eq!(load(&reopened), Ok(Choice::Fixed(4)));
            assert_eq!(reopened.doc.header.insertion_units, 4);
        }
    }

    #[test]
    fn the_choices_are_the_ones_ocs_offers_in_its_order() {
        let labels: Vec<String> = Choice::all().into_iter().map(Choice::label).collect();
        assert_eq!(
            labels,
            [
                "Según el dibujo",
                "Milímetros",
                "Centímetros",
                "Metros",
                "Kilómetros",
                "Pulgadas",
                "Pies",
                "Millas",
                "Yardas",
            ]
        );
        assert_eq!(Choice::all()[0], Choice::Drawing);
    }

    /// En inglés, las unidades se llaman como en el catálogo `en-US` de OCS.
    #[test]
    fn in_english_the_units_have_the_names_of_ocs_in_english() {
        use crate::i18n::{speaking, Language};
        let labels: Vec<String> = speaking(Language::English, || {
            Choice::all().into_iter().map(Choice::label).collect()
        });
        assert_eq!(
            labels,
            [
                "From the drawing",
                "Millimeters",
                "Centimeters",
                "Meters",
                "Kilometers",
                "Inches",
                "Feet",
                "Miles",
                "Yards",
            ]
        );
    }

    #[test]
    fn every_choice_gives_its_metres_per_unit_whatever_the_drawing_declares() {
        for (label, metres) in [
            ("Milímetros", 0.001),
            ("Centímetros", 0.01),
            ("Metros", 1.0),
            ("Kilómetros", 1000.0),
            ("Pulgadas", 0.0254),
            ("Pies", 0.3048),
            ("Millas", 1609.344),
            ("Yardas", 0.9144),
        ] {
            let choice = Choice::all()
                .into_iter()
                .find(|c| c.label() == label)
                .unwrap();
            for insunits in [0, 4, 6, 2] {
                assert_eq!(
                    resolve(choice, insunits).meters_per_unit,
                    metres,
                    "{label} con INSUNITS {insunits}"
                );
            }
        }
        assert_eq!(resolve(Choice::Drawing, 2).meters_per_unit, 0.3048);
    }

    #[test]
    fn every_offered_choice_round_trips_as_its_insunits_code() {
        for choice in Choice::all() {
            let mut doc = FakeDoc::with_insunits(6);
            save(&mut doc, choice).unwrap();
            assert_eq!(load(&doc), Ok(choice), "{choice:?}");
            let json = match doc.read(&DICTIONARY, RECORD).unwrap()[0].value.clone() {
                XRecordValue::String(text) => text,
                other => panic!("{other:?}"),
            };
            let want = match choice {
                Choice::Drawing => r#"{"version":2,"units":null}"#.to_string(),
                Choice::Fixed(code) => format!(r#"{{"version":2,"units":{code}}}"#),
            };
            assert_eq!(json, want);
        }
    }

    #[test]
    fn a_setting_saved_with_the_first_format_reads_back_as_the_same_unit() {
        for (text, want) in [
            ("drawing", Choice::Drawing),
            ("metres", Choice::Fixed(6)),
            ("centimetres", Choice::Fixed(5)),
            ("millimetres", Choice::Fixed(4)),
        ] {
            let mut doc = FakeDoc::default();
            doc.create(
                &["STEERLINE", "SETTINGS"],
                "UNITS",
                vec![XRecordEntry::string(
                    1,
                    format!(r#"{{"version":1,"units":"{text}"}}"#),
                )],
            )
            .unwrap();
            assert_eq!(load(&doc), Ok(want), "{text}");
            assert_eq!(
                resolve(load(&doc).unwrap(), 0).meters_per_unit,
                match want {
                    Choice::Drawing => 1.0,
                    Choice::Fixed(code) => meters_per_unit(code).0,
                }
            );
        }
    }

    #[test]
    fn a_code_that_is_not_offered_is_refused() {
        for json in [
            r#"{"version":2,"units":0}"#,
            r#"{"version":2,"units":99}"#,
            r#"{"version":2,"units":"metres"}"#,
            r#"{"version":2}"#,
        ] {
            let mut doc = FakeDoc::default();
            doc.create(
                &["STEERLINE", "SETTINGS"],
                "UNITS",
                vec![XRecordEntry::string(1, json)],
            )
            .unwrap();
            let error = load(&doc).unwrap_err();
            assert!(error.contains("formato esperado"), "{json}: {error}");
        }
    }

    fn trajectory() -> crate::store::Trajectory {
        use steerline_engine::free::Steering;
        use steerline_engine::path::{Click, Pose};
        crate::store::Trajectory {
            id: String::new(),
            version: crate::store::FORMAT_VERSION,
            vehicle: steerline_engine::library::builtin().remove(0),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: vec![Click { x: 30.0, y: 0.0 }],
            steering: vec![Steering::Geometric { radius: None }],
            nodes: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    #[test]
    fn the_trajectory_list_ignores_the_setting() {
        use crate::edit::{apply, Change};
        let mut doc = FakeDoc::with_insunits(6);
        save(&mut doc, Choice::Fixed(5)).unwrap();
        assert!(crate::store::ids(&doc).is_empty());
        let t = apply(&mut doc, Change::New(trajectory())).unwrap().unwrap();
        save(&mut doc, Choice::Fixed(6)).unwrap();
        assert_eq!(crate::store::ids(&doc), vec![t.id.clone()]);
        assert_eq!(doc.record_count(), 1);
        assert_eq!(
            crate::store::load(&doc, &t.id).map(|l| l.meters_per_unit),
            Ok(1.0)
        );
    }

    #[test]
    fn a_damaged_or_newer_setting_is_refused_with_the_reason() {
        for (json, why) in [
            ("{", "cortado"),
            (r#"{"version":3,"units":"metres"}"#, "más nueva"),
            (r#"{"version":1,"units":"pies"}"#, "formato esperado"),
            (r#"{"units":"metres"}"#, "no indica su versión"),
        ] {
            let mut doc = FakeDoc::default();
            doc.create(
                &["STEERLINE", "SETTINGS"],
                "UNITS",
                vec![XRecordEntry::string(1, json)],
            )
            .unwrap();
            let error = load(&doc).unwrap_err();
            assert!(error.contains(why), "{json}: {error}");
        }
    }

    /// Un dibujo con una calle de `width` unidades de largo.
    fn street(insunits: i16, width: f64) -> FakeDoc {
        use codec::types::Vector3;
        let mut doc = FakeDoc::with_insunits(insunits);
        let line = codec::entities::Line::from_points(
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(width, 0.0, 0.0),
        );
        doc.doc.add_entity(codec::EntityType::Line(line)).unwrap();
        doc
    }

    #[test]
    fn a_new_trajectory_follows_insunits_and_says_nothing() {
        let doc = street(4, 800.0);
        assert_eq!(for_new_trajectory(&doc), 0.001);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn with_a_chosen_unit_a_new_trajectory_uses_it() {
        let mut doc = street(4, 800.0);
        save(&mut doc, Choice::Fixed(6)).unwrap();
        assert_eq!(for_new_trajectory(&doc), 1.0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        assert_eq!(doc.insunits(), 4, "INSUNITS no se toca");
    }

    #[test]
    fn a_setting_that_cannot_be_read_falls_back_to_insunits() {
        let mut doc = street(6, 300.0);
        doc.create(
            &["STEERLINE", "SETTINGS"],
            "UNITS",
            vec![XRecordEntry::string(1, "{")],
        )
        .unwrap();
        assert_eq!(for_new_trajectory(&doc), 1.0);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    }

    #[test]
    fn a_height_without_a_basis_says_it_has_no_source() {
        let mut height = steerline_engine::BodyHeight::declared(3.5);
        height.basis = None;
        assert_eq!(height_text(&height), "3,500 m · sin fuente");
    }

    #[test]
    fn millimetre_drawings_scale_by_a_thousand() {
        assert_eq!(meters_per_unit(4), (0.001, false));
        assert_eq!(meters_per_unit(0), (1.0, true));
    }

    #[test]
    fn common_units_are_known_and_unknown_ones_assume_metres() {
        assert_eq!(meters_per_unit(6), (1.0, false));
        assert_eq!(meters_per_unit(5), (0.01, false));
        assert_eq!(meters_per_unit(14), (0.1, false));
        assert_eq!(meters_per_unit(7), (1000.0, false));
        assert_eq!(meters_per_unit(1), (0.0254, false));
        assert_eq!(meters_per_unit(2), (0.3048, false));
        assert_eq!(meters_per_unit(21), (1200.0 / 3937.0, false));
        assert_eq!(meters_per_unit(99), (1.0, true));
        assert_eq!(meters_per_unit(-1), (1.0, true));
    }
}
