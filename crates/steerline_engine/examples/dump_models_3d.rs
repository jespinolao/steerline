//! Herramienta de desarrollo (no va en el complemento): escribe en JSON los
//! modelos 3D de la biblioteca, alineados, para revisarlos con un visor
//! externo (`tools/render_modelos_3d.py`), y revisa cada uno como las
//! pruebas.
//!
//! ```text
//! dump_models_3d [--specs CARPETA] [--bend GRADOS] SALIDA.json [ID ...]
//! ```
//!
//! - `SALIDA.json`: por vehículo, sus mallas con los vértices (`v`), los
//!   triángulos (`t`), las caras (`f`) y las aristas visibles de cada cara
//!   (`e`, un bit por arista).
//! - `ID ...`: solo esos vehículos (todos si no se da ninguno).
//! - `--specs CARPETA`: lee al ejecutar todas las fichas de forma `*.toml` de
//!   la carpeta y las usa en lugar de las incluidas con el mismo nombre (o
//!   además de ellas, si son nuevas). Se leen igual que las de
//!   `models3d/` (herencia con `base` incluida); un error nombra el archivo
//!   y el campo, y la herramienta termina con código 1.
//! - `--bend GRADOS`: las mallas en una postura doblada en vez de alineadas
//!   (`bent_frame`), vistas desde el cuerpo de la primera unidad, con la
//!   nariz en el origen como las alineadas.
//!
//! Por cada modelo escribe en stderr una línea de revisión: id, vértices,
//! caras, aristas visibles, mallas por postura, si queda dentro de la
//! envolvente, si llega a su largo, ancho y alto (con la tolerancia de las
//! pruebas, 1e-8 m), los puntos de la planta que le faltan y los avisos (más
//! de 8 000 vértices o 9 000 aristas visibles por unidad, 12 000 vértices en
//! una unidad de un bus, o 16 000 y 18 000 en una unidad de un vehículo
//! pesado con ficha; mallas sin aristas
//! visibles, caras con un vértice repetido...). Termina con código 2 si
//! algún modelo tiene avisos.
//!
//! Para iterar una ficha sin recompilar: compile una vez y ejecute el
//! binario con su ficha en una carpeta propia (no en `models3d/`: un cambio
//! ahí vuelve a compilar el motor). Al terminar, copie la ficha a
//! `models3d/`.
//!
//! ```text
//! cargo build -p steerline_engine --example dump_models_3d
//! target/debug/examples/dump_models_3d --specs mis-fichas modelo.json ficha-automovil-toyota-corolla-hatch-2023
//! python tools/render_modelos_3d.py modelo.json modelo.png --id ficha-automovil-toyota-corolla-hatch-2023
//! ```

use std::{f64::consts::PI, fmt::Write as _, fs, path::PathBuf, process::ExitCode};

use steerline_engine::{
    kinematics::{simulate, Frame},
    library::builtin,
    model_3d::{report, spec, Mesh, VehicleModel},
    path::{Path, Pose, Segment},
    BodyHeight, HeightBasis, Silhouette, Vehicle,
};

/// La postura de `v` con la articulación más cercana a `degrees`, a lo
/// largo de media vuelta a la izquierda en su radio mínimo: la de sus dos
/// bastidores (`Frame::halves`) o, sin ellos, la de sus dos primeras
/// unidades. Un vehículo rígido queda en la postura de partida, alineado.
fn bent_frame(v: &Vehicle, degrees: f64) -> Frame {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius: v.min_front_axle_radius(),
            sweep: PI,
        }],
    };
    let off = |f: &Frame| {
        let bend = match f.halves[..] {
            [front, rear] => Some(front.heading - rear.heading),
            _ => f.articulation.first().copied(),
        };
        bend.map_or(0.0, |b| (b - degrees.to_radians()).abs())
    };
    simulate(v, &path, 0.02)
        .into_iter()
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .expect("una postura")
}

/// Las mallas de `model` en `frame`, con sus bastidores como en OCS
/// (`VehicleModel::at_halves`), vistas desde el cuerpo de la primera unidad
/// de `v`: su rumbo en +x y su nariz en el origen.
fn bent_meshes(v: &Vehicle, model: &VehicleModel, frame: &Frame) -> Vec<Mesh> {
    let body = frame.units[0];
    let (s, c) = body.heading.sin_cos();
    let nose = v.units[0].rear_axle.position;
    model
        .at_halves(&frame.units, &frame.halves)
        .map(|mut mesh| {
            for p in &mut mesh.vertices {
                let (dx, dy) = (p[0] - body.axle.0, p[1] - body.axle.1);
                *p = [dx * c + dy * s - nose, dy * c - dx * s, p[2]];
            }
            mesh
        })
        .collect()
}

/// Vehículos propios de ejemplo: las carrocerías genéricas que toma un
/// vehículo fuera del catálogo.
fn custom(vehicles: &[Vehicle]) -> Vec<Vehicle> {
    let pick = |id: &str| vehicles.iter().find(|v| v.id == id).unwrap().clone();
    let mut out = Vec::new();
    for (base, name, chamfer) in [
        ("redevu-auto-468", "Propio: automóvil", 0.0),
        ("mercedes-benz-o500u", "Propio: bus", 0.0),
        ("redevu-camion-2-ejes", "Propio: camión", 0.0),
        ("aashto-wb-12", "Propio: tracto con semirremolque", 0.0),
        (
            "redevu-bus-articulado-clase-c",
            "Propio: bus articulado",
            0.0,
        ),
        ("redevu-bus-clase-a", "Propio: bus con chaflán", 0.4),
    ] {
        let mut v = pick(base);
        v.id = format!("propio-{}", out.len());
        v.name = name.into();
        for u in &mut v.units {
            u.corner_chamfer = chamfer;
            let metres = u.height.as_ref().unwrap().metres;
            u.height = Some(BodyHeight::declared(metres));
        }
        out.push(v);
    }
    out
}

fn basis(height: &BodyHeight) -> &'static str {
    match height.basis {
        Some(HeightBasis::Published) => "fabricante",
        Some(HeightBasis::Design) => "norma",
        Some(HeightBasis::Reference) => "referencia",
        Some(HeightBasis::Declared) | None => "declarada",
    }
}

/// Las fichas `*.toml` de `dir`: (nombre sin `.toml`, texto).
fn read_specs(dir: &str) -> Result<Vec<(String, String)>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("--specs {dir}: {e}"))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|p| {
            let name = p.file_stem().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok((name, text))
        })
        .collect()
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut specs = None;
    let mut bend = None;
    let mut positional = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--specs" {
            specs = Some(args.next().expect("--specs necesita una carpeta"));
        } else if arg == "--bend" {
            let degrees = args
                .next()
                .and_then(|d| d.replace(',', ".").parse::<f64>().ok());
            bend = Some(degrees.expect("--bend necesita los grados"));
        } else {
            positional.push(arg);
        }
    }
    let Some(out) = positional.first().cloned() else {
        eprintln!("uso: dump_models_3d [--specs CARPETA] [--bend GRADOS] SALIDA.json [ID ...]");
        return ExitCode::from(1);
    };
    let only: Vec<String> = positional[1..].to_vec();
    let library = builtin();
    if let Some(dir) = specs {
        let files = match read_specs(&dir) {
            Ok(files) => files,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(1);
            }
        };
        let names: Vec<String> = files.iter().map(|(n, _)| format!("{n}.toml")).collect();
        if let Err(errors) = spec::use_runtime_files(files) {
            for e in errors {
                eprintln!("error: {e}");
            }
            return ExitCode::from(1);
        }
        eprintln!("fichas de {dir}: {}", names.join(", "));
        for s in spec::all().iter().filter(|s| s.runtime) {
            for id in &s.vehicles {
                if !library.iter().any(|v| &v.id == id) {
                    eprintln!("aviso: {}.toml: «{id}» no está en la biblioteca", s.name);
                }
            }
        }
    }
    let mut all = library.clone();
    all.extend(custom(&library));
    for id in &only {
        if !all.iter().any(|v| &v.id == id) {
            eprintln!("aviso: «{id}» no está en la biblioteca");
        }
    }
    if !only.is_empty() {
        all.retain(|v| only.contains(&v.id));
    }
    let mut warned = false;
    let mut json = String::from("[");
    for (n, v) in all.iter().enumerate() {
        let model = VehicleModel::new(v).expect("alturas");
        let meshes = match bend {
            Some(degrees) => bent_meshes(v, &model, &bent_frame(v, degrees)),
            None => VehicleModel::aligned(v).unwrap(),
        };
        let heights: Vec<String> = v
            .units
            .iter()
            .map(|u| {
                let h = u.height.as_ref().unwrap();
                format!(r#"{{"metres":{},"basis":"{}"}}"#, h.metres, basis(h))
            })
            .collect();
        let vertices: usize = meshes.iter().map(|m| m.vertices.len()).sum();
        if n > 0 {
            json.push(',');
        }
        write!(
            json,
            r#"{{"id":"{}","name":"{}","articulated":{},"heights":[{}],"meshes_per_pose":{},"vertices":{},"meshes":["#,
            v.id,
            v.name.replace('"', "'"),
            v.silhouette_kind() == Silhouette::BusArticulado,
            heights.join(","),
            model.meshes_per_pose(),
            vertices,
        )
        .unwrap();
        for (k, mesh) in meshes.iter().enumerate() {
            if k > 0 {
                json.push(',');
            }
            let [r, g, b] = mesh.rgb;
            write!(json, r#"{{"rgb":[{r},{g},{b}],"v":["#).unwrap();
            for (i, p) in mesh.vertices.iter().enumerate() {
                if i > 0 {
                    json.push(',');
                }
                write!(json, "[{:.4},{:.4},{:.4}]", p[0], p[1], p[2]).unwrap();
            }
            json.push_str(r#"],"t":["#);
            let mut first = true;
            for face in &mesh.faces {
                let ids = face.indices();
                for pair in ids[1..].windows(2) {
                    if !first {
                        json.push(',');
                    }
                    first = false;
                    write!(json, "[{},{},{}]", ids[0], pair[0], pair[1]).unwrap();
                }
            }
            json.push_str(r#"],"f":["#);
            for (k, face) in mesh.faces.iter().enumerate() {
                if k > 0 {
                    json.push(',');
                }
                let ids: Vec<String> = face.indices().iter().map(|i| i.to_string()).collect();
                write!(json, "[{}]", ids.join(",")).unwrap();
            }
            json.push_str(r#"],"e":["#);
            for (k, face) in mesh.faces.iter().enumerate() {
                if k > 0 {
                    json.push(',');
                }
                let bits: u32 = (0..face.indices().len())
                    .filter(|&e| face.edge_visible(e))
                    .map(|e| 1 << e)
                    .sum();
                write!(json, "{bits}").unwrap();
            }
            json.push_str("]}");
        }
        json.push_str("]}");
        let r = report(v).expect("alturas");
        let yes = |b: bool| if b { "sí" } else { "no" };
        let own = spec::for_vehicle(v.catalogue_id()).map_or(String::new(), |s| {
            format!(
                " [ficha {}{}]",
                s.name,
                if s.runtime { ", de --specs" } else { "" }
            )
        });
        eprintln!(
            "{}{own}: {} vértices, {} caras, {} aristas visibles, {} mallas por postura; envolvente: {}; llega al largo {}, al ancho {}, al alto {}; planta: {}; avisos: {}",
            v.id,
            r.vertices,
            r.faces,
            r.visible_edges,
            r.meshes_per_pose,
            if r.outside == 0 {
                "dentro".to_string()
            } else {
                format!("{} vértices fuera", r.outside)
            },
            yes(r.touches_length),
            yes(r.touches_width),
            yes(r.touches_height),
            if r.missing_plan_points == 0 {
                "completa".to_string()
            } else {
                format!("faltan {} puntos", r.missing_plan_points)
            },
            if r.warnings.is_empty() {
                "ninguno".to_string()
            } else {
                r.warnings.join("; ")
            },
        );
        warned |= !r.warnings.is_empty();
    }
    json.push(']');
    fs::write(&out, json).unwrap();
    eprintln!("{} vehículos en {out}", all.len());
    if warned {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}
