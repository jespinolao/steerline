//! Herramienta de desarrollo (no va en el complemento): escribe en JSON las
//! vistas 2D de la biblioteca, la planta alineada y la vista lateral, para
//! revisarlas con un visor externo (`tools/render_vistas_2d.py`).
//!
//! ```text
//! dump_views_2d SALIDA.json [ID ...]
//! ```
//!
//! - `SALIDA.json`: por vehículo, la planta alineada (`PlanView::aligned`:
//!   frente en x = 0, cola en x negativo e y a la izquierda) con el papel de
//!   cada trazo (`body`, `detail` o `tyre`) y el contorno de cálculo de cada
//!   unidad; y la vista lateral (`side_view`: metros desde el frente y desde
//!   el suelo), con sus polilíneas (vértices x, y y el bulge hacia el
//!   siguiente), sus círculos, cuántos de los primeros trazos son el
//!   contorno, su alto, los ejes dibujados y el alto publicado de cada
//!   unidad.
//! - `ID ...`: solo esos vehículos (todos si no se da ninguno).
//!
//! Por cada vehículo escribe en stderr una línea de revisión: los trazos de
//! la planta por papel, los puntos que quedan fuera del contorno de cálculo,
//! los trazos de la vista lateral, su alto y el alto publicado. Termina con
//! código 2 si algún punto de la planta sale del contorno.
//!
//! ```text
//! cargo build -p steerline_engine --example dump_views_2d
//! target/debug/examples/dump_views_2d vistas.json ficha-barredora-schmidt-swingo-200
//! python tools/render_vistas_2d.py vistas.json planta.png --id ficha-barredora-schmidt-swingo-200 --view planta
//! ```

use std::{fmt::Write as _, fs, process::ExitCode};

use steerline_engine::{
    kinematics::UnitPose,
    library::builtin,
    plan_view::{PlanView, Role},
    side_view::{layout, side_view, Placed, Stroke},
    sweep::unit_outline,
    Vehicle,
};

/// Tolerancia de la revisión del contorno, en metros.
const TOLERANCE: f64 = 1e-6;

/// La postura de la unidad `p` en la planta alineada: su frente en x = −p.front.
fn aligned(p: &Placed<'_>) -> UnitPose {
    UnitPose {
        axle: (-(p.front + p.unit.rear_axle.position), 0.0),
        heading: 0.0,
    }
}

/// Contorno de cálculo de cada unidad en la planta alineada (`unit_outline`):
/// el rectángulo de su largo y su ancho, con el chaflán declarado de sus
/// esquinas, o el contorno escalonado de su planta de rectángulos.
fn footprints(v: &Vehicle) -> Vec<Vec<(f64, f64)>> {
    layout(v)
        .iter()
        .map(|p| unit_outline(p.unit, &aligned(p)))
        .collect()
}

/// Las piezas convexas de esos contornos, para revisar la planta: el
/// contorno de cada unidad o, con una planta de rectángulos, cada rectángulo.
fn pieces(v: &Vehicle) -> Vec<Vec<(f64, f64)>> {
    layout(v)
        .iter()
        .flat_map(|p| {
            if p.unit.body.is_empty() {
                return vec![unit_outline(p.unit, &aligned(p))];
            }
            p.unit
                .body
                .iter()
                .map(|part| {
                    let (front, back) = (-(p.front + part.from), -(p.front + part.to));
                    let half = part.width / 2.0;
                    vec![(front, -half), (front, half), (back, half), (back, -half)]
                })
                .collect()
        })
        .collect()
}

/// Si `p` cae en el polígono convexo `poly` (antihorario), con tolerancia.
fn inside(poly: &[(f64, f64)], p: (f64, f64)) -> bool {
    (0..poly.len()).all(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let len = (b.0 - a.0).hypot(b.1 - a.1).max(1e-12);
        cross / len >= -TOLERANCE
    })
}

fn role(r: Role) -> &'static str {
    match r {
        Role::Body => "body",
        Role::Detail => "detail",
        Role::Tyre => "tyre",
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first().cloned() else {
        eprintln!("uso: dump_views_2d SALIDA.json [ID ...]");
        return ExitCode::from(1);
    };
    let only = &args[1..];
    let mut all = builtin();
    for id in only {
        if !all.iter().any(|v| &v.id == id) {
            eprintln!("aviso: «{id}» no está en la biblioteca");
        }
    }
    if !only.is_empty() {
        all.retain(|v| only.contains(&v.id));
    }
    let mut outside_any = false;
    let mut json = String::from("[");
    for (n, v) in all.iter().enumerate() {
        if n > 0 {
            json.push(',');
        }
        let plan = PlanView::aligned(v);
        let feet = footprints(v);
        let convex = pieces(v);
        let outside = plan
            .iter()
            .flat_map(|p| &p.points)
            .filter(|&&q| !convex.iter().any(|f| inside(f, q)))
            .count();
        outside_any |= outside > 0;
        let view = side_view(v);
        let heights: Vec<String> = v
            .units
            .iter()
            .map(|u| {
                u.height
                    .as_ref()
                    .map_or("null".into(), |h| h.metres.to_string())
            })
            .collect();
        write!(
            json,
            r#"{{"id":"{}","name":"{}","heights":[{}],"plan":{{"paths":["#,
            v.id,
            v.name.replace('"', "'"),
            heights.join(","),
        )
        .unwrap();
        for (k, p) in plan.iter().enumerate() {
            if k > 0 {
                json.push(',');
            }
            let points: Vec<String> = p
                .points
                .iter()
                .map(|(x, y)| format!("[{x:.5},{y:.5}]"))
                .collect();
            write!(
                json,
                r#"{{"role":"{}","closed":{},"points":[{}]}}"#,
                role(p.role),
                p.closed,
                points.join(",")
            )
            .unwrap();
        }
        json.push_str(r#"],"footprints":["#);
        for (k, f) in feet.iter().enumerate() {
            if k > 0 {
                json.push(',');
            }
            let points: Vec<String> = f.iter().map(|(x, y)| format!("[{x:.5},{y:.5}]")).collect();
            write!(json, "[{}]", points.join(",")).unwrap();
        }
        let axles: Vec<String> = layout(v)
            .iter()
            .flat_map(|p| p.drawing_axles())
            .map(|x| format!("{x:.5}"))
            .collect();
        write!(
            json,
            r#"]}},"side":{{"length":{},"height":{},"model_specific":{},"axles":[{}],"strokes":["#,
            view.length,
            view.height,
            view.model_specific,
            axles.join(","),
        )
        .unwrap();
        strokes_json(&mut json, &view.strokes);
        json.push_str(r#"],"outline":["#);
        strokes_json(&mut json, &view.outline);
        json.push_str("]}}");
        let count = |r: Role| plan.iter().filter(|p| p.role == r).count();
        eprintln!(
            "{}: planta {} carrocería, {} detalles, {} ruedas; {} fuera del contorno; perfil {} trazos, alto {:.3} m (publicado {})",
            v.id,
            count(Role::Body),
            count(Role::Detail),
            count(Role::Tyre),
            if outside == 0 {
                "ningún punto".to_string()
            } else {
                format!("{outside} puntos")
            },
            view.strokes.len(),
            view.height,
            heights.join(" + "),
        );
    }
    json.push(']');
    fs::write(&out, json).unwrap();
    eprintln!("{} vehículos en {out}", all.len());
    if outside_any {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

/// Los trazos de una vista, como lista JSON (sin los corchetes).
fn strokes_json(json: &mut String, strokes: &[Stroke]) {
    for (k, stroke) in strokes.iter().enumerate() {
        if k > 0 {
            json.push(',');
        }
        match stroke {
            Stroke::Path { vertices, closed } => {
                let vertices: Vec<String> = vertices
                    .iter()
                    .map(|(x, y, b)| format!("[{x:.5},{y:.5},{b:.6}]"))
                    .collect();
                write!(
                    json,
                    r#"{{"kind":"path","closed":{closed},"vertices":[{}]}}"#,
                    vertices.join(",")
                )
                .unwrap();
            }
            Stroke::Circle {
                center: (x, y),
                radius,
            } => {
                write!(
                    json,
                    r#"{{"kind":"circle","center":[{x:.5},{y:.5}],"radius":{radius:.5}}}"#
                )
                .unwrap();
            }
        }
    }
}
