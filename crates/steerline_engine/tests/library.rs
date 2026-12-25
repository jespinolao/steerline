use std::fs;
use std::path::{Path, PathBuf};

use steerline_engine::library::{builtin, load_dir_named, save_user, FileError};
use steerline_engine::vehicle::Silhouette;
use steerline_engine::Vehicle;

mod common;

use common::sources::{
    assert_derived_decimals_use_a_comma, assert_every_value_has_a_source,
    assert_heights_are_published, assert_sources_have_no_links, silhouette_of_class,
};

fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("steerline-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The valid vehicles of `dir` and an error for each file rejected, as
/// `load_dir_named` gives them, without the file names.
fn load_dir(dir: &Path) -> (Vec<Vehicle>, Vec<FileError>) {
    let (named, errors) = load_dir_named(dir);
    (named.into_iter().map(|(_, v)| v).collect(), errors)
}

const GOOD: &str = r#"
id = "good"
name = "Good"
class = "B1"
max_steer = 0.8

[[units]]
length = 10.0
width = 2.5
front_overhang = 2.0
rear_overhang = 3.0
corner_chamfer = 0.0
[units.steer_axle]
position = 2.0
track = 2.1
tyre_width = 0.3
[units.rear_axle]
position = 7.0
track = 1.9
tyre_width = 0.3

[[sources]]
document = "test"
locator = "test"
variant = "Standard"
fields = ["length"]
"#;

#[test]
fn every_builtin_vehicle_is_valid() {
    let all = builtin();
    assert!(!all.is_empty());
    for v in &all {
        assert_eq!(v.validate(), Ok(()), "{}", v.id);
    }
}

#[test]
fn every_value_has_a_source() {
    for v in builtin() {
        assert_every_value_has_a_source(&v);
    }
}

/// A source names its document, its table and its page, never a link: the
/// heights' sources too.
#[test]
fn no_source_has_a_link() {
    for v in builtin() {
        assert_sources_have_no_links(&v);
    }
}

/// A body plan (`Unit::body`) is a measure like any other: some source
/// backs it, by its plain name or by its unit's (`unit2.body`).
#[test]
fn every_body_plan_has_a_source() {
    for v in builtin() {
        for (i, unit) in v.units.iter().enumerate() {
            if unit.body.is_empty() {
                continue;
            }
            let qualified = format!("unit{}.body", i + 1);
            let backed = v.sources.iter().any(|s| {
                s.fields
                    .iter()
                    .any(|f| f == "body" || (i > 0 && *f == qualified))
            });
            assert!(
                backed,
                "{}: ninguna fuente respalda la planta de la unidad {}",
                v.id,
                i + 1
            );
        }
    }
}

/// A copy made in «Crear vehículo» drops the body plan and the sources that
/// back it, so no other source may lean on it: a derived text that names the
/// body plan (`body`) is in a source that backs it.
#[test]
fn only_the_sources_of_a_body_plan_name_it() {
    for v in builtin() {
        for s in &v.sources {
            let backs = s.fields.iter().any(|f| f == "body" || f.ends_with(".body"));
            let names = s.derived.as_deref().unwrap_or_default().contains("body");
            assert!(
                backs || !names,
                "{}: la fuente de {:?} nombra la planta de rectángulos sin respaldarla",
                v.id,
                s.fields
            );
        }
    }
}

/// Factory profiles with documented wheel envelopes use the published dimensions.
/// Legacy profiles and commercial dual-tyre profiles reach the body side, unless
/// their sheet gives the width over the rear wheels: the O 500 U's rear view gives
/// 2 464 mm over them, narrower than the 2 515 mm of its front view; Sweden's VGU
/// prints the 2,6 m of the plough truck, narrower than its 3,7 m blade;
/// Ireland's DN-GEO-03060 prints the track of each vehicle, up to 0,10 m inside
/// each side of its body;
/// Iceland's guide gives the track of its vehicles, 2,5 cm inside each side;
/// Taiwan's MOTC draws the car's wheels 0,15 m inside each side of its body; and
/// request no. 28 gives the outer width of the wheels of the Netherlands'
/// vehicles.
#[test]
fn rear_wheel_traces_match_the_documented_width() {
    const WIDTH_OVER_THE_REAR_WHEELS: [&str; 3] = [
        "mercedes-benz-o500u",
        "se-vgu-quitanieves",
        "tw-motc-automovil",
    ];
    use steerline_engine::kinematics::simulate;
    use steerline_engine::path::{Path, Pose, Segment};
    use steerline_engine::sweep::sweep;
    for v in builtin() {
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Straight { length: 20.0 }],
        };
        let frames = simulate(&v, &path, 0.05);
        let sw = sweep(&v, &frames, 5.0);
        let unit = &v.units[0];
        // Traces 0 and 1 are the steer axle's; 2 and 3, the rear axle's.
        assert!(unit.steer_axle.is_some(), "{}", v.id);
        let has_documented_wheel_envelope = (v.id.starts_with("ficha-")
            && !matches!(v.class.as_str(), "Bus" | "Camión"))
            || unit.rear_axle.track == 0.0
            || v.id.starts_with("nl-crow-")
            || v.id.starts_with("is-vhr-")
            || v.id.starts_with("ie-dngeo-")
            || WIDTH_OVER_THE_REAR_WHEELS.contains(&v.id.as_str());
        let half = if has_documented_wheel_envelope {
            (unit.rear_axle.track + unit.rear_axle.tyre_width) / 2.0
        } else {
            unit.width / 2.0
        };
        for (trace, side) in [(2, "izquierda"), (3, "derecha")] {
            let edge = sw.wheels[trace]
                .iter()
                .map(|p| p.1.abs())
                .fold(f64::MAX, f64::min);
            assert!(
                edge >= half - 0.001 && (!has_documented_wheel_envelope || edge <= half + 0.001),
                "{}: traza trasera {side} a {edge:.4} m del eje; esperado {half:.4} m",
                v.id
            );
        }
    }
}

/// The `derived` texts are Spanish and shown to users: decimals take a comma
/// («0,30»). A tyre size designation is quoted as marked on the tyre.
#[test]
fn a_user_vehicle_with_only_a_height_in_metres_loads() {
    let dir = scratch_dir("height-only");
    let only = GOOD.replace(
        "width = 2.5",
        "width = 2.5
height = { metres = 3.5 }",
    );
    fs::write(dir.join("good.toml"), &only).unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let height = vehicles[0].units[0].height.as_ref().unwrap();
    assert_eq!(height.metres, 3.5);
    assert_eq!(height.basis, None);
    assert!(height.document.is_none() && height.locator.is_none());
    // A height that says it comes from a standard has to say where.
    let claimed = GOOD.replace(
        "width = 2.5",
        "width = 2.5
height = { metres = 3.5, basis = \"design\" }",
    );
    fs::write(dir.join("good.toml"), &claimed).unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(vehicles.is_empty());
    assert!(
        errors[0].contains("altura requiere fuente y ubicación"),
        "{errors:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn derived_texts_write_decimals_with_a_comma() {
    for v in builtin() {
        assert_derived_decimals_use_a_comma(&v);
    }
}

/// The height rule a contributed file is held to (tests/contributing.rs) is
/// the one the library's own vehicles meet.
#[test]
fn every_builtin_height_passes_the_contributor_check() {
    for v in builtin() {
        assert_heights_are_published(&v);
    }
}

#[test]
fn builtin_ids_are_unique_and_none_is_dropped() {
    let mut ids: Vec<String> = builtin().into_iter().map(|v| v.id).collect();
    assert_eq!(ids.len(), 446);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 446);
}

#[test]
fn a_bad_file_is_reported_and_skipped() {
    let dir = scratch_dir("bad-file");
    fs::write(dir.join("good.toml"), GOOD).unwrap();
    fs::write(
        dir.join("bad.toml"),
        GOOD.replace("rear_overhang = 3.0\n", ""),
    )
    .unwrap();
    fs::write(dir.join("notes.txt"), "ignored").unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(vehicles.len(), 1);
    assert_eq!(vehicles[0].id, "good");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("bad.toml"), "{}", errors[0]);
    assert!(errors[0].contains("rear_overhang"), "{}", errors[0]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_does_not_read_as_a_vehicle_is_reported_in_spanish() {
    let dir = scratch_dir("spanish");
    fs::write(
        dir.join("falta.toml"),
        GOOD.replace("rear_overhang = 3.0\n", ""),
    )
    .unwrap();
    fs::write(
        dir.join("tipo.toml"),
        GOOD.replace("width = 2.5", "width = \"ancho\""),
    )
    .unwrap();
    fs::write(dir.join("roto.toml"), "id = \n[[units]").unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(vehicles.is_empty());
    assert_eq!(errors.len(), 3, "{errors:?}");
    for error in &errors {
        for english in [
            "missing",
            "invalid",
            "expected",
            "TOML parse error",
            "line ",
        ] {
            assert!(!error.contains(english), "«{english}» en: {error}");
        }
        assert!(error.contains("línea"), "{error}");
    }
    let missing = errors.iter().find(|e| e.starts_with("falta.toml")).unwrap();
    assert!(
        missing.contains("falta el campo «rear_overhang»"),
        "{missing}"
    );
    let kind = errors.iter().find(|e| e.starts_with("tipo.toml")).unwrap();
    assert!(kind.contains("«width»") || kind.contains("tipo"), "{kind}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_invalid_vehicle_is_reported_with_file_and_field() {
    let dir = scratch_dir("invalid");
    fs::write(
        dir.join("short.toml"),
        GOOD.replace("length = 10.0", "length = 12.0"),
    )
    .unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(vehicles.is_empty());
    assert!(
        errors[0].contains("short.toml") && errors[0].contains("rear_overhang"),
        "{errors:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_dir_is_an_empty_library() {
    let dir = std::env::temp_dir().join("steerline-does-not-exist-xyz");
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(vehicles.is_empty() && errors.is_empty());
}

fn e12() -> steerline_engine::Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == "yutong-e12")
        .unwrap()
}

#[test]
fn a_custom_vehicle_is_saved_and_listed() {
    let dir = scratch_dir("save");
    let mut v = e12();
    v.id = "e12-largo".into();
    v.name = "E12 con 0,5 m más de voladizo".into();
    v.units[0].rear_overhang += 0.5;
    v.units[0].length += 0.5;
    let path = save_user(&dir, &v).unwrap();
    assert_eq!(path, dir.join("e12-largo.toml"));
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(vehicles, vec![v]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn every_builtin_names_its_silhouette() {
    use Silhouette::*;
    for v in builtin() {
        let want = match v.id.as_str() {
            "redevu-auto-468"
            | "redevu-auto-579"
            | "ficha-bicicleta"
            | "es31ic-turismo"
            | "jp-kozorei-turismo"
            | "kr-gujo-turismo"
            | "cn-jtg-d20-turismo"
            | "aashto-p-t"
            | "aashto-p-b"
            | "br-dnit-vp"
            | "au-austroads-automovil"
            | "au-austroads-automovil-remolque"
            | "se-vgu-automovil"
            | "se-vgu-automovil-casa-rodante"
            | "fi-vayla-automovil"
            | "pl-wrd31-automovil"
            | "no-n100-automovil"
            | "tw-motc-automovil"
            | "dk-vr-automovil"
            | "hk-tpdm-automovil"
            | "hk-tpdm-automovil-grande"
            | "ke-rdm-utilitario"
            | "nl-crow-scooter-movilidad"
            | "nl-crow-automovil"
            | "nl-crow-automovil-caballos"
            | "nl-crow-automovil-remolque"
            | "nl-crow-automovil-bote"
            | "id-pdgj-automovil"
            | "ie-dngeo-automovil"
            | "lv-lvc-automovil"
            | "il-hanchayot-automovil"
            | "za-redbook-automovil"
            | "cz-metodika-automovil"
            | "sk-ssc-automovil"
            | "is-vhr-automovil"
            | "gh-rdg-automovil"
            | "hn-soptravi-automovil"
            | "am-hhshn-automovil"
            | "mz-ane-utilitario"
            | "ua-hbn-automovil"
            | "ca-ab-hgdg-automovil"
            | "ca-ab-hgdg-automovil-casa-rodante"
            | "tz-rgdm-automovil"
            | "zm-rda-automovil"
            | "zm-rda-utilitario"
            | "ng-fmw-automovil"
            | "mw-lvrm-automovil"
            | "lt-r3601-automovil"
            | "et-era-utilitario"
            | "ug-urdm-utilitario"
            | "ug-urdm-automovil"
            | "ss-mrb-utilitario"
            | "aashto-p" => Auto,
            "yutong-e9"
            | "yutong-e12"
            | "mercedes-benz-o500u"
            | "redevu-bus-clase-a"
            | "redevu-bus-clase-b"
            | "redevu-bus-interurbano"
            | "aashto-bus-12"
            | "aashto-mh"
            | "aashto-mh-b"
            | "dg2018-b2"
            | "dg2018-b3-1"
            | "dg2018-b4-1"
            | "es31ic-autobus-rigido"
            | "br-dnit-o"
            | "br-dnit-or"
            | "au-austroads-bus-rigido-largo"
            | "nz-rts18-bus-turismo"
            | "se-vgu-minibus"
            | "se-vgu-bus-urbano"
            | "se-vgu-bus-largo"
            | "se-vgu-bus-3-ejes"
            | "se-vgu-bus-3-ejes-direccional"
            | "fi-vayla-bus"
            | "pl-wrd31-bus-2-ejes"
            | "pl-wrd31-bus-3-ejes"
            | "no-n100-bus-3-ejes"
            | "tw-motc-bus"
            | "dk-vr-bus-12"
            | "dk-vr-bus-13"
            | "dk-vr-bus-15"
            | "dk-vr-casa-rodante"
            | "hk-tpdm-bus-ligero"
            | "hk-tpdm-bus-turismo-bedford"
            | "hk-tpdm-bus-turismo-austin"
            | "hk-tpdm-bus-fleetline"
            | "hk-tpdm-bus-metro"
            | "hk-tpdm-bus-12"
            | "ke-rdm-bus"
            | "nl-crow-casa-rodante"
            | "nl-crow-bus-2-ejes"
            | "nl-crow-bus-3-ejes"
            | "aashto-bus-14"
            | "aashto-city-bus"
            | "id-pdgj-minibus-5"
            | "id-pdgj-minibus-6"
            | "id-pdgj-bus-urbano-7"
            | "id-pdgj-bus-7"
            | "id-pdgj-bus-8"
            | "id-pdgj-bus-urbano-12"
            | "id-pdgj-bus-12"
            | "ie-dngeo-bus"
            | "lv-lvc-bus-12"
            | "lv-lvc-bus-13"
            | "lv-lvc-bus-15"
            | "il-hanchayot-bus"
            | "za-redbook-bus"
            | "cz-metodika-bus-3-ejes"
            | "sk-ssc-bus"
            | "is-vhr-bus-3-ejes"
            | "gh-rdg-bus-12"
            | "hn-soptravi-bus"
            | "am-hhshn-bus"
            | "mz-ane-bus"
            | "ua-hbn-bus-2-ejes"
            | "ua-hbn-bus-3-ejes"
            | "us-ca-hdm-bus-12"
            | "us-ca-hdm-bus-14"
            | "ca-ab-hgdg-bus-urbano"
            | "ca-ab-hgdg-bus-interurbano"
            | "ca-on-mto-bus"
            | "tz-rgdm-bus"
            | "zm-rda-bus"
            | "ng-fmw-bus"
            | "mw-lvrm-bus"
            | "la-rdm-bus-3-ejes"
            | "lt-r3601-bus-turismo"
            | "lt-r3601-bus-2-pisos"
            | "lt-r3601-bus-urbano"
            | "et-era-bus"
            | "ug-urdm-bus"
            | "sl-slra-bus"
            | "lr-mpw-bus"
            | "ss-mrb-bus"
            | "aashto-s-bus-12" => Bus,
            "redevu-camion-2-ejes"
            | "aashto-su-12"
            | "es31ic-furgon"
            | "es31ic-camion-ligero"
            | "es31ic-tren-de-carretera"
            | "jp-kozorei-vehiculo-pequeno"
            | "jp-kozorei-camion"
            | "kr-gujo-vehiculo-pequeno"
            | "kr-gujo-camion"
            | "cn-jtg-d20-camion"
            | "dg2018-c2r1"
            | "mx-sct-c"
            | "br-dnit-co"
            | "au-austroads-vehiculo-servicio"
            | "au-austroads-camion-bus-rigido"
            | "nz-rts18-camion-mediano"
            | "nz-rts18-camion-grande"
            | "se-vgu-camion-cisterna"
            | "se-vgu-camion-pesado"
            | "se-vgu-camion-forestal"
            | "se-vgu-tractor-agricola"
            | "se-vgu-tren-modular-25"
            | "se-vgu-tren-modular-34"
            | "se-vgu-bomberos-escala"
            | "se-vgu-quitanieves"
            | "fi-vayla-camion"
            | "fi-vayla-tren-modular"
            | "fi-vayla-camion-remolque"
            | "pl-wrd31-camion-municipal"
            | "pl-wrd31-camion"
            | "pl-wrd31-camion-remolque"
            | "pl-wrd31-tractor-agricola"
            | "no-n100-camion-pequeno"
            | "no-n100-camion"
            | "no-n100-camion-remolque"
            | "tw-motc-camion"
            | "dk-vr-tractor-barredor"
            | "dk-vr-camion-recolector"
            | "dk-vr-camion"
            | "dk-vr-camion-remolque"
            | "ca-bc-camion-maderero"
            | "hk-tpdm-camion-reparto"
            | "hk-tpdm-bomberos"
            | "ke-rdm-camion"
            | "ke-rdm-camion-remolque"
            | "nl-crow-ambulancia"
            | "nl-crow-camion"
            | "nl-crow-cosechadora"
            | "nl-crow-camion-rescate"
            | "nl-crow-bomberos"
            | "nl-crow-tractor-agricola"
            | "nl-crow-camion-remolque"
            | "aashto-su-9"
            | "id-pdgj-bomberos-2-ejes"
            | "id-pdgj-camion-9"
            | "id-pdgj-camion-8"
            | "id-pdgj-bomberos-3-ejes"
            | "id-pdgj-camion-3-ejes"
            | "id-pdgj-camion-12"
            | "ie-dngeo-camion"
            | "ie-dngeo-camion-remolque"
            | "lv-lvc-furgon"
            | "lv-lvc-camion-2-ejes"
            | "lv-lvc-camion-3-ejes"
            | "lv-lvc-camion-recolector"
            | "lv-lvc-camion-remolque"
            | "il-hanchayot-vehiculo-servicio"
            | "il-hanchayot-camion"
            | "il-hanchayot-camion-remolque"
            | "za-redbook-camion"
            | "za-redbook-camion-remolque"
            | "cz-metodika-camion"
            | "sk-ssc-furgon"
            | "sk-ssc-camion-2-ejes"
            | "sk-ssc-camion-3-ejes"
            | "sk-ssc-camion-remolque"
            | "is-vhr-camion-pequeno"
            | "is-vhr-camion"
            | "is-vhr-camion-remolque-22"
            | "is-vhr-camion-remolque-25"
            | "gh-rdg-furgon"
            | "gh-rdg-camion-9"
            | "gh-rdg-camion-12"
            | "hr-hc-camion-remolque-ejes-centrales"
            | "hr-hc-camion-remolque"
            | "am-hhshn-camion"
            | "am-hhshn-camion-remolque"
            | "mz-ane-camion"
            | "ua-hbn-camion"
            | "ua-hbn-camion-remolque-22"
            | "ua-hbn-camion-remolque-25"
            | "ca-ab-hgdg-camion"
            | "tz-rgdm-camion"
            | "tz-rgdm-camion-remolque"
            | "zm-rda-camion-11"
            | "zm-rda-camion-9"
            | "ng-fmw-camion"
            | "mw-lvrm-camion"
            | "la-rdm-camion"
            | "lt-r3601-furgon"
            | "lt-r3601-camion-3-ejes"
            | "lt-r3601-recolector-2-ejes"
            | "lt-r3601-recolector-3-ejes"
            | "lt-r3601-camion-remolque"
            | "et-era-camion"
            | "ug-urdm-camion"
            | "sl-slra-camion"
            | "lr-mpw-camion"
            | "ss-mrb-camion"
            | "aashto-s-bus-11" => Camion,
            "aashto-wb-12"
            | "aashto-wb-19"
            | "aashto-wb-20"
            | "aashto-wb-20d"
            | "dg2018-t2s1"
            | "dg2018-t3s2s2"
            | "dg2018-t3s2s1s2"
            | "dg2018-t3s3"
            | "redevu-tracto-semirremolque"
            | "es31ic-vehiculo-articulado"
            | "jp-kozorei-semirremolque"
            | "kr-gujo-semirremolque"
            | "mx-sct-de-1890"
            | "mx-sct-de-1980"
            | "mx-sct-de-2545"
            | "mx-sct-de-2970"
            | "br-dnit-ca"
            | "br-dnit-bt7"
            | "br-dnit-cg"
            | "br-dnit-bt9"
            | "br-dnit-btl"
            | "au-austroads-semirremolque"
            | "au-austroads-semirremolque-largo"
            | "au-austroads-bitren-25"
            | "au-austroads-bitren-26"
            | "au-austroads-tren-tipo-1"
            | "au-austroads-tritren"
            | "nz-rts18-semirremolque"
            | "se-vgu-semirremolque"
            | "se-vgu-cama-baja"
            | "fi-vayla-semirremolque-remolque"
            | "pl-wrd31-semirremolque"
            | "no-n100-tren-modular"
            | "tw-motc-semirremolque-wb12"
            | "tw-motc-semirremolque-wb15"
            | "tw-motc-doble-semirremolque-wb18"
            | "dk-vr-semirremolque"
            | "dk-vr-tren-modular"
            | "dk-vr-transporte-especial"
            | "ca-bc-tracto-maderero"
            | "ca-bc-semirremolque-wb15"
            | "ca-bc-semirremolque-wb24"
            | "ca-bc-doble-rmd31"
            | "ca-bc-doble-rmd32"
            | "ca-bc-doble-tpd41"
            | "hk-tpdm-contenedor"
            | "ke-rdm-semirremolque-15"
            | "ke-rdm-semirremolque-18"
            | "ke-rdm-semirremolque-22"
            | "ke-rdm-interlink"
            | "nl-crow-semirremolque"
            | "aashto-wb-28d"
            | "id-pdgj-semirremolque-4-ejes"
            | "id-pdgj-semirremolque-6-ejes"
            | "ie-dngeo-semirremolque"
            | "lv-lvc-semirremolque"
            | "il-hanchayot-semirremolque-wb12"
            | "il-hanchayot-semirremolque-wb15"
            | "za-redbook-semirremolque"
            | "cz-metodika-semirremolque"
            | "sk-ssc-semirremolque"
            | "is-vhr-semirremolque-16"
            | "is-vhr-semirremolque-18"
            | "gh-rdg-semirremolque-17"
            | "gh-rdg-semirremolque-21"
            | "hn-soptravi-semirremolque-t2-s2"
            | "hn-soptravi-semirremolque-t3-s2"
            | "hr-hc-semirremolque"
            | "am-hhshn-semirremolque"
            | "mz-ane-semirremolque"
            | "us-ca-hdm-semirremolque-staa"
            | "us-ca-hdm-semirremolque-legal"
            | "ca-ab-hgdg-semirremolque-wb12"
            | "ca-ab-hgdg-semirremolque-wb15"
            | "ca-ab-hgdg-semirremolque-wb17"
            | "ca-ab-hgdg-semirremolque-wb21"
            | "ca-ab-hgdg-bitren-wb23"
            | "ca-ab-hgdg-doble-wb28"
            | "ca-ab-hgdg-triple-wb33"
            | "ca-ab-hgdg-doble-wb36"
            | "ca-ab-hgdg-tracto-maderero"
            | "ca-on-mto-semirremolque-wb15"
            | "ca-on-mto-semirremolque-wb175"
            | "ca-on-mto-semirremolque-wb205"
            | "ca-on-mto-doble-lcv"
            | "tz-rgdm-semirremolque"
            | "ng-fmw-semirremolque"
            | "la-rdm-semirremolque-wb12"
            | "la-rdm-semirremolque-wb15"
            | "lt-r3601-semirremolque"
            | "et-era-semirremolque"
            | "ug-urdm-semirremolque-17"
            | "ug-urdm-semirremolque-21"
            | "sl-slra-semirremolque"
            | "ss-mrb-semirremolque"
            | "aashto-wb-33d" => Semirremolque,
            "redevu-bus-articulado-clase-c"
            | "dg2018-ba-1"
            | "es31ic-autobus-articulado"
            | "cn-jtg-d20-bus-articulado"
            | "au-austroads-bus-articulado"
            | "se-vgu-bus-articulado"
            | "pl-wrd31-bus-articulado"
            | "dk-vr-bus-biarticulado"
            | "ke-rdm-bus-articulado"
            | "nl-crow-bus-articulado"
            | "ie-dngeo-bus-articulado"
            | "lv-lvc-bus-articulado"
            | "il-hanchayot-bus-articulado"
            | "il-hanchayot-bus-articulado-largo"
            | "sk-ssc-bus-articulado"
            | "is-vhr-bus-articulado"
            | "us-ca-hdm-bus-articulado"
            | "ca-ab-hgdg-bus-articulado"
            | "lt-r3601-bus-articulado"
            | "aashto-a-bus" => BusArticulado,
            id if id.starts_with("ficha-") => silhouette_of_class(&v.class)
                .unwrap_or_else(|| panic!("{id}: clase inesperada {}", v.class)),
            other => panic!("{other}: sin silueta esperada en la prueba"),
        };
        assert_eq!(v.silhouette, Some(want), "{}", v.id);
    }
}

#[test]
fn a_file_without_silhouette_loads_and_a_saved_one_writes_it_back() {
    let dir = scratch_dir("silhouette");
    fs::write(dir.join("good.toml"), GOOD).unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(vehicles[0].silhouette, None);
    let mut v = e12();
    v.id = "e12-camion".into();
    v.silhouette = Some(Silhouette::Camion);
    let path = save_user(&dir, &v).unwrap();
    assert!(fs::read_to_string(path)
        .unwrap()
        .contains("silueta = \"camion\""));
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let back = vehicles.iter().find(|x| x.id == "e12-camion").unwrap();
    assert_eq!(back.silhouette, Some(Silhouette::Camion));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn every_builtin_survives_a_save_and_load() {
    let dir = scratch_dir("roundtrip");
    for mut v in builtin() {
        v.id = format!("copia-{}", v.id);
        save_user(&dir, &v).unwrap();
    }
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(vehicles.len(), builtin().len());
    for v in vehicles {
        let base = builtin()
            .into_iter()
            .find(|b| format!("copia-{}", b.id) == v.id)
            .unwrap();
        assert_eq!(
            v,
            steerline_engine::Vehicle {
                id: v.id.clone(),
                ..base
            }
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_invalid_custom_vehicle_is_not_saved() {
    let dir = scratch_dir("invalid-save");
    let mut v = e12();
    v.id = "e12-roto".into();
    v.units[0].rear_overhang += 0.5; // el largo no se ajustó
    let error = save_user(&dir, &v).unwrap_err().to_string();
    assert!(error.contains("rear_overhang"), "{error}");
    assert_eq!(
        fs::read_dir(&dir).unwrap().count(),
        0,
        "no debe quedar ningún archivo"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_id_that_is_not_a_file_name_is_refused() {
    let dir = scratch_dir("bad-id");
    for id in ["", "../fuera", "a/b", "con espacio", "a.b", "COM1:"] {
        let mut v = e12();
        v.id = id.into();
        assert!(save_user(&dir, &v).is_err(), "{id:?}");
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
    let _ = fs::remove_dir_all(&dir);
}

/// Windows no deja crear archivos con estos nombres, con o sin extensión.
#[test]
fn a_reserved_windows_name_is_not_an_id() {
    use steerline_engine::library::is_valid_id;
    for id in [
        "con", "PRN", "Aux", "nul", "com0", "com1", "COM9", "LPT0", "lpt1", "Lpt9",
    ] {
        assert!(!is_valid_id(id), "{id}");
    }
    for id in ["consola", "com10", "lpt", "nulo", "auxiliar"] {
        assert!(is_valid_id(id), "{id}");
    }
}

/// Un error del sistema de archivos se explica en castellano, sin el texto
/// del sistema operativo ni su «(os error N)».
#[test]
fn a_save_error_is_explained_in_spanish() {
    let dir = scratch_dir("dir-is-a-file");
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("ocupado");
    fs::write(&file, "no es una carpeta").unwrap();
    let mut v = e12();
    v.id = "propio".into();
    let error = save_user(&file, &v).unwrap_err().to_string();
    assert!(!error.contains("os error"), "{error}");
    assert!(error.contains("no se pudo crear la carpeta"), "{error}");
    let _ = fs::remove_dir_all(&dir);
}

/// Un archivo que no se puede leer se informa en castellano, sin el texto
/// del sistema operativo.
#[test]
fn an_unreadable_file_is_reported_in_spanish() {
    let dir = scratch_dir("unreadable");
    fs::create_dir_all(dir.join("carpeta.toml")).unwrap();
    let (vehicles, errors) = load_dir(&dir);
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(vehicles.is_empty());
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("carpeta.toml"), "{errors:?}");
    assert!(!errors[0].contains("os error"), "{errors:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn saving_never_replaces_an_existing_file_and_leaves_no_temp_file() {
    let dir = scratch_dir("no-overwrite");
    let mut v = e12();
    v.id = "propio".into();
    save_user(&dir, &v).unwrap();
    let before = fs::read_to_string(dir.join("propio.toml")).unwrap();
    v.name = "Otro".into();
    let error = save_user(&dir, &v).unwrap_err().to_string();
    assert!(error.contains("propio"), "{error}");
    assert_eq!(fs::read_to_string(dir.join("propio.toml")).unwrap(), before);
    let names: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn saving_creates_a_missing_folder() {
    let dir = scratch_dir("mkdir").join("a").join("b");
    let mut v = e12();
    v.id = "propio".into();
    save_user(&dir, &v).unwrap();
    assert!(dir.join("propio.toml").is_file());
    let _ = fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
}

#[test]
fn iveco_daily_keeps_the_printed_rear_overhang_and_the_wider_length() {
    for (id, rear_overhang, wheelbase) in [
        ("ficha-furgon-iveco-daily-42s-3520-2026", 1.541, 3.52),
        ("ficha-furgon-iveco-daily-42s-4100-2026", 2.126, 4.1),
    ] {
        let vehicle = builtin().into_iter().find(|v| v.id == id).unwrap();
        let unit = &vehicle.units[0];
        assert!((unit.rear_overhang - rear_overhang).abs() < 1e-9, "{id}");
        assert!(
            (unit.length - (unit.front_overhang + wheelbase + rear_overhang)).abs() < 1e-9,
            "{id}: el largo es la suma de sus partes"
        );
    }
}
