//! The examples in the contributor prompts (`docs/contributing/`) load with
//! the engine's own readers and pass the library's checks, so the prompts
//! cannot drift from the formats. An ignored test runs the same checks on
//! any vehicle file a contributor names:
//!
//! ```text
//! STEERLINE_VEHICLE_FILE=mi-vehiculo.toml cargo test -p steerline_engine --test contributing -- --ignored
//! ```

use std::fs;
use std::path::{Path, PathBuf};

use steerline_engine::library::{is_valid_id, load_dir_named};
use steerline_engine::model_3d::spec::use_runtime_files;

mod common;

use common::sources::{
    assert_derived_decimals_use_a_comma, assert_every_value_has_a_source,
    assert_heights_are_published, assert_silhouette_matches_class, assert_sources_have_no_links,
};

const VEHICLE_PROMPT: &str = "docs/contributing/vehicle-prompt.md";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `raw` as given, if absolute; otherwise a path from the repository root,
/// where the contributor runs `cargo test`.
fn from_repo_root(raw: &str) -> PathBuf {
    let path = Path::new(raw);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        repo_root().join(path)
    }
}

/// The bodies of the fenced `toml` blocks of a Markdown `text`, also those
/// indented inside a list item.
fn toml_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<Vec<&str>> = None;
    for line in text.lines() {
        match current.as_mut() {
            None if line.trim() == "```toml" => current = Some(Vec::new()),
            Some(body) if line.trim() == "```" => {
                blocks.push(body.join("\n") + "\n");
                current = None;
            }
            Some(body) => body.push(line),
            None => {}
        }
    }
    assert!(current.is_none(), "a ```toml block is not closed");
    blocks
}

/// The body of the only fenced `toml` block in the file at
/// `path_from_repo_root`.
fn fenced_toml(path_from_repo_root: &str) -> String {
    let path = repo_root().join(path_from_repo_root);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut blocks = toml_blocks(&text);
    assert_eq!(
        blocks.len(),
        1,
        "{}: there must be exactly one ```toml block",
        path.display()
    );
    blocks.remove(0)
}

/// The vehicle prompt's example with `from`, which it holds once, replaced
/// by `to`.
fn example_with(from: &str, to: &str) -> String {
    let example = fenced_toml(VEHICLE_PROMPT);
    assert_eq!(example.matches(from).count(), 1, "{from}");
    example.replace(from, to)
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "steerline-contributing-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The vehicle in `text`, a whole `.toml` file named `name`, loaded like a
/// file in the user's vehicles folder and held to the library's rules: an id
/// that is a file name, valid measures, a source for every value and no link
/// in any, decimals with a comma in its `derived` texts, a published height
/// on every unit, and the silhouette of its class.
fn check_vehicle_file(name: &str, text: &str) {
    let dir = scratch_dir(name);
    fs::write(dir.join(format!("{name}.toml")), text).unwrap();
    let (vehicles, errors) = load_dir_named(&dir);
    let _ = fs::remove_dir_all(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert_eq!(vehicles.len(), 1);
    let (_, v) = &vehicles[0];
    assert!(
        is_valid_id(&v.id),
        "{}: el id solo puede tener letras ASCII, dígitos, - y _",
        v.id
    );
    assert_eq!(v.validate(), Ok(()), "{}", v.id);
    assert_every_value_has_a_source(v);
    assert_sources_have_no_links(v);
    assert_derived_decimals_use_a_comma(v);
    assert_heights_are_published(v);
    assert_silhouette_matches_class(v);
}

#[test]
fn the_vehicle_prompt_example_loads_with_a_source_for_every_value() {
    check_vehicle_file("ejemplo", &fenced_toml(VEHICLE_PROMPT));
}

/// The example is the library file its first line names, so a correction of
/// that vehicle reaches the prompt too.
#[test]
fn the_vehicle_prompt_example_is_the_library_file_it_names() {
    let example = fenced_toml(VEHICLE_PROMPT);
    let (header, body) = example.split_once('\n').unwrap();
    let named = header
        .strip_prefix("# Example from Steerline's library: ")
        .unwrap_or_else(|| panic!("first line: {header}"));
    let library = fs::read_to_string(repo_root().join(named)).unwrap();
    assert_eq!(body, library.replace("\r\n", "\n"));
}

/// The names the prompt shows for its example, in English, French, German,
/// Italian, simplified Chinese, Japanese, Korean, Brazilian Portuguese, Polish
/// and Finnish and in that order, are the ones their catalogues have.
#[test]
fn the_vehicle_prompt_names_are_the_catalogues() {
    let prompt = fs::read_to_string(repo_root().join(VEHICLE_PROMPT)).unwrap();
    let mut lines = prompt.lines();
    let mut shown = Vec::new();
    while lines.any(|l| l.trim_end() == "```text") {
        shown.push(lines.next().unwrap());
    }
    let tags = [
        "en-US", "fr-FR", "de-DE", "it-IT", "zh-CN", "ja-JP", "ko-KR", "pt-BR", "pl-PL", "fi-FI",
    ];
    assert_eq!(shown.len(), tags.len(), "{shown:?}");
    let key = shown[0].split(" = ").next().unwrap();
    assert!(key.starts_with("    .ficha-"), "{key}");
    for (line, tag) in shown.iter().zip(tags) {
        let catalogue = fs::read_to_string(repo_root().join(format!(
            "crates/steerline_plugin/locales/{tag}/steerline.ftl"
        )))
        .unwrap();
        assert!(line.starts_with(&format!("{key} = ")), "{tag}: {line}");
        assert!(catalogue.lines().any(|l| l == *line), "{tag}: {line}");
    }
}

#[test]
fn a_toml_block_inside_a_list_item_counts() {
    let text = "1. Step:\n\n   ```toml\n   id = \"x\"\n   ```\n";
    assert_eq!(toml_blocks(text), vec!["   id = \"x\"\n".to_string()]);
}

#[test]
fn a_relative_vehicle_file_is_read_from_the_repository_root() {
    let raw = "crates/steerline_engine/vehicles/ficha-camion-hino-300-616-tolva-2525.toml";
    assert!(from_repo_root(raw).is_file());
    let absolute = repo_root().join(raw);
    assert_eq!(from_repo_root(absolute.to_str().unwrap()), absolute);
}

/// A height typed in «Create vehicle» is declared: it has no source.
#[test]
#[should_panic(expected = "altura declarada")]
fn a_declared_height_fails_the_check() {
    check_vehicle_file(
        "declarada",
        &example_with(r#"basis = "published""#, r#"basis = "declared""#),
    );
}

/// A manufacturer's vehicle takes its height from its own sheet.
#[test]
#[should_panic(expected = "debe ser publicada")]
fn a_manufacturer_vehicle_with_a_borrowed_height_fails_the_check() {
    check_vehicle_file(
        "referencia",
        &example_with(
            r#"basis = "published""#,
            r#"basis = "reference", derived = "Tomada de un vehículo parecido.""#,
        ),
    );
}

/// A link to a sheet, in two pieces so that the repository guard
/// (`tests/repository_links.rs`) does not count it as a link of this file.
const SHEET_LINK: &str = concat!("https", "://ejemplo.org/ficha.pdf");

/// A source names its document and where in it the value is, never a link.
#[test]
#[should_panic(expected = "trae un enlace")]
fn a_source_with_a_link_fails_the_check() {
    check_vehicle_file(
        "enlace-fuente",
        &example_with(
            "«Wheels & Tyres» 185/85R16\"",
            &format!("«Wheels & Tyres» 185/85R16 · {SHEET_LINK}\""),
        ),
    );
}

/// Nor does a height's source.
#[test]
#[should_panic(expected = "trae un enlace")]
fn a_height_with_a_link_fails_the_check() {
    check_vehicle_file(
        "enlace-altura",
        &example_with(
            "«Overall height (OH)» 2,100\"",
            &format!("«Overall height (OH)» 2,100; {SHEET_LINK}\""),
        ),
    );
}

/// A link in capitals is still a link.
#[test]
#[should_panic(expected = "trae un enlace")]
fn a_link_in_capitals_fails_the_check() {
    check_vehicle_file(
        "enlace-mayusculas",
        &example_with(
            "(diámetro entre paredes 10,8 m)\"",
            concat!(
                "(diámetro entre paredes 10,8 m) · HTTPS",
                "://EJEMPLO.ORG/FICHA.PDF\""
            ),
        ),
    );
}

/// Nor does a source name the site that hosts a copy, even without its
/// scheme.
#[test]
#[should_panic(expected = "nombra un sitio")]
fn a_source_naming_a_hosting_site_fails_the_check() {
    check_vehicle_file(
        "sitio",
        &example_with(
            "«Wheels & Tyres» 185/85R16\"",
            "«Wheels & Tyres» 185/85R16 · scribd.com/document/123/ficha.pdf\"",
        ),
    );
}

/// Nor a web archive, in a height's source.
#[test]
#[should_panic(expected = "nombra un sitio")]
fn a_height_naming_a_web_archive_fails_the_check() {
    check_vehicle_file(
        "archivo",
        &example_with(
            "«Overall height (OH)» 2,100\"",
            "«Overall height (OH)» 2,100; web.archive.org/web/2020/ficha.pdf\"",
        ),
    );
}

/// A source may name a file of the repository, such as `README.md` or
/// `lock_to_lock.rs`, whose extensions are also country domains.
#[test]
fn a_source_naming_a_repository_file_passes_the_check() {
    check_vehicle_file(
        "archivo-del-repositorio",
        &example_with(
            "(diámetro entre paredes 10,8 m)\"",
            "(diámetro entre paredes 10,8 m; README.md, lock_to_lock.rs, instalar.sh, plugin.toml, avisos_terceros.py)\"",
        ),
    );
}

#[test]
#[should_panic(expected = "se dibuja con la silueta")]
fn a_class_drawn_with_another_silhouette_fails_the_check() {
    check_vehicle_file(
        "silueta",
        &example_with(r#"class = "Camión""#, r#"class = "Automóvil""#),
    );
}

#[test]
#[should_panic(expected = "el id solo puede")]
fn an_id_that_is_not_a_file_name_fails_the_check() {
    check_vehicle_file(
        "id",
        &example_with(
            r#"id = "ficha-camion-hino-300-616-tolva-2525""#,
            r#"id = "ficha camión hino""#,
        ),
    );
}

/// A file Steerline cannot read is reported as the library reports it: the
/// file, then what is wrong.
#[test]
#[should_panic(expected = "mi-camion.toml: ")]
fn an_unreadable_file_names_itself_and_its_problem() {
    check_vehicle_file("mi-camion", "esto no es un vehículo");
}

#[test]
fn the_3d_prompt_example_is_a_valid_shape_sheet() {
    // No other test in this binary builds a 3D model, so the sheets have not
    // been read yet and the runtime ones can still be set.
    let r = use_runtime_files(vec![(
        "ejemplo-guia".to_string(),
        fenced_toml("docs/contributing/3d-shape-prompt.md"),
    )]);
    assert!(r.is_ok(), "{r:?}");
}

#[test]
#[ignore = "set STEERLINE_VEHICLE_FILE to a vehicle .toml"]
fn a_vehicle_file_passes_the_library_checks() {
    let raw = std::env::var("STEERLINE_VEHICLE_FILE")
        .expect("STEERLINE_VEHICLE_FILE: the vehicle .toml to check");
    let path = from_repo_root(&raw);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    check_vehicle_file(&name, &text);
}
