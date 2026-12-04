//! Herramienta de desarrollo (no va en el complemento): conduce un vehículo
//! de la biblioteca con clics, como `STLN DRIVE`, y escribe en JSON lo que
//! calcula el motor a lo largo del recorrido, para las animaciones de
//! demostración (`tools/render_barrido_2d.py` y `tools/render_barrido_3d.py`).
//!
//! ```text
//! demo_barrido [--cada METROS] [--3d] SALIDA.json ID INICIO DIRECCION PUNTO ...
//! ```
//!
//! - `ID`: un vehículo de la biblioteca incluida.
//! - `INICIO` y `DIRECCION`: como en `STLN DRIVE`, el punto inicial del centro
//!   del eje delantero y un punto en la dirección inicial, `x,y` en metros.
//! - Cada `PUNTO` es un clic, en el modo que dice su prefijo, y se resuelve
//!   como al conducir: desde donde quedó el vehículo, con la dirección que
//!   dejó el clic anterior.
//!   - `x,y`: Libre, como en el complemento. Sin rastro, el vehículo gira el
//!     volante detenido y va con el volante fijo hasta el clic
//!     (`path::stop_and_steer`; con articulación del bastidor, el arco
//!     tangente, sin la S con que el complemento rehace el clic anterior);
//!     tras puntos `~x,y`, el seguimiento de ese rastro hasta el clic.
//!   - `~x,y`: el cursor pasa por ese punto sin hacer clic: un punto del
//!     rastro del Libre por arrastre, que se agrega como al mover el cursor.
//!   - `arco:x,y`: Arco, con el radio mínimo del vehículo.
//!   - `recto:x,y`: Recto.
//! - `--cada METROS`: separación de los cuadros de la animación a lo largo
//!   del recorrido (1 m si no se da). El último cuadro es el final.
//! - `--3d`: agrega las mallas 3D del vehículo en cada cuadro.
//!
//! Un clic que no se puede conducir termina la herramienta con código 1 y la
//! razón del motor.
//!
//! El JSON lleva, en metros, lo que dibuja el complemento al terminar: el
//! recorrido del centro del eje delantero (`path`, con el recorrido `s` de
//! cada punto), la huella exacta (`body`, anillos cerrados), las trazas de
//! las ruedas (`wheels`, un punto por postura de la simulación) y la planta
//! del vehículo al inicio, en cada clic y en los tramos con aviso
//! (`silhouettes`). Y por cada cuadro de la animación (`frames`): su
//! recorrido `s`, el índice `k` de su postura en la simulación (las trazas
//! de las ruedas hasta él son sus primeros `k + 1` puntos), las posturas de
//! las unidades, la planta del vehículo y la huella de lo recorrido hasta
//! ahí, calculada por el motor como la de un recorrido que termina en ese
//! punto. Con `--3d`, `model` trae las mallas (color, triángulos `t`, caras
//! `f` y aristas visibles `e` de cada cara, un bit por arista, como en
//! `dump_models_3d`) y cada cuadro, sus vértices en esa postura (`mesh_v`).
//!
//! ```text
//! cargo run --release -p steerline_engine --example demo_barrido -- demo.json yutong-e12 0,0 10,0 ~20,0 ~30,2 40,8
//! ```

use std::{fmt::Write as _, fs, process::ExitCode};

use steerline_engine::{
    kinematics::{simulate, steer_after, Frame},
    library::builtin,
    model_3d::{Mesh, VehicleModel},
    path::{
        end_pose, fixed_arc_radius, length, sample, solve_click, solve_fixed_arc, stop_and_steer,
        Click, Path, Pose, Segment, Solved,
    },
    plan_view::{PlanPath, PlanView},
    pursuit::{Pursuit, Settings},
    sweep::sweep,
    Vehicle,
};

/// Paso de la simulación (m), el del complemento.
const STEP: f64 = 0.05;
/// Separación (m) de los contornos de `Sweep::frames`, la del complemento.
const FRAME_EVERY: f64 = 5.0;
/// Separación (m) de los puntos del recorrido que se escriben.
const PATH_STEP: f64 = 0.25;

/// Un clic de la línea de comandos.
#[derive(Debug, Clone, Copy)]
enum Input {
    /// El cursor pasa por el punto (Libre por arrastre).
    Cursor(Click),
    Free(Click),
    Arc(Click),
    Straight(Click),
}

fn point(text: &str) -> Result<Click, String> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| format!("«{text}» no es un punto x,y"))?;
    let number = |v: &str| {
        v.trim()
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .ok_or_else(|| format!("«{text}» no es un punto x,y"))
    };
    Ok(Click {
        x: number(x)?,
        y: number(y)?,
    })
}

fn input(text: &str) -> Result<Input, String> {
    if let Some(rest) = text.strip_prefix('~') {
        Ok(Input::Cursor(point(rest)?))
    } else if let Some(rest) = text.strip_prefix("arco:") {
        Ok(Input::Arc(point(rest)?))
    } else if let Some(rest) = text.strip_prefix("recto:") {
        Ok(Input::Straight(point(rest)?))
    } else {
        Ok(Input::Free(point(text)?))
    }
}

/// La conducción en curso, como la del complemento: los tramos aceptados,
/// dónde quedó el vehículo y el rastro del cursor desde el último clic.
struct Drive<'a> {
    vehicle: &'a Vehicle,
    start: Pose,
    at: Pose,
    steer: f64,
    segments: Vec<Segment>,
    click_ends: Vec<f64>,
    clicks: Vec<Click>,
    travel: f64,
    pursuit: Option<Pursuit>,
}

impl<'a> Drive<'a> {
    fn new(vehicle: &'a Vehicle, start: Click, direction: Click) -> Result<Self, String> {
        let (dx, dy) = (direction.x - start.x, direction.y - start.y);
        if dx.hypot(dy) < 1e-6 {
            return Err("la dirección inicial coincide con el punto inicial".into());
        }
        let start = Pose {
            x: start.x,
            y: start.y,
            heading: dy.atan2(dx),
        };
        Ok(Self {
            vehicle,
            start,
            at: start,
            steer: 0.0,
            segments: Vec::new(),
            click_ends: Vec::new(),
            clicks: Vec::new(),
            travel: 0.0,
            pursuit: None,
        })
    }

    /// El seguimiento del rastro hacia adelante, el del complemento.
    fn settings(&self) -> Settings {
        Settings::track(self.vehicle, None)
    }

    /// Libre por arrastre: el cursor pasa por `cursor` (`Pursuit::record`).
    fn cursor(&mut self, cursor: Click) {
        let (vehicle, at, steer, settings) = (self.vehicle, self.at, self.steer, self.settings());
        self.pursuit
            .get_or_insert_with(|| Pursuit::new(vehicle, at, steer, settings))
            .record(vehicle, cursor);
    }

    fn click(&mut self, input: Input) -> Result<(), String> {
        let (solved, click) = match input {
            Input::Cursor(cursor) => {
                self.cursor(cursor);
                return Ok(());
            }
            Input::Free(click) => {
                // El rastro hasta el clic; sin rastro, o si no queda nada de
                // él, el clic Libre sin arrastre: el giro detenido y el arco
                // con el volante fijo.
                let dragged = self.pursuit.take().and_then(|pursuit| {
                    let planned = pursuit.plan(self.vehicle, click);
                    (planned.kept > 0).then(|| planned.solved(&pursuit))
                });
                let solved = dragged.unwrap_or_else(|| {
                    stop_and_steer(self.vehicle, self.at, self.steer, click, None)
                });
                (solved, click)
            }
            Input::Arc(click) => {
                self.pursuit = None;
                let radius = fixed_arc_radius(self.vehicle, None);
                (solve_fixed_arc(self.at, click, radius), click)
            }
            Input::Straight(click) => {
                self.pursuit = None;
                // El punto proyectado sobre la dirección de marcha.
                let (sin, cos) = self.at.heading.sin_cos();
                let ahead = (click.x - self.at.x) * cos + (click.y - self.at.y) * sin;
                let aimed = Click {
                    x: self.at.x + ahead * cos,
                    y: self.at.y + ahead * sin,
                };
                let radius = self.vehicle.min_front_axle_radius();
                (solve_click(self.at, aimed, radius), aimed)
            }
        };
        let segments = match solved {
            Solved::Segments(segments) | Solved::Clamped { segments, .. } => segments,
            Solved::Rejected(why) => {
                return Err(format!(
                    "el clic {} ({}, {}) no se puede conducir: {why}",
                    self.clicks.len() + 1,
                    click.x,
                    click.y
                ))
            }
        };
        self.steer = steer_after(self.vehicle, self.at, self.steer, &segments);
        self.at = end_pose(self.at, &segments);
        self.travel += segments.iter().map(length).sum::<f64>();
        self.click_ends.push(self.travel);
        self.clicks.push(click);
        self.segments.extend(segments);
        Ok(())
    }
}

/// El índice del `Frame` de `frames` cuya `s` está más cerca de `s`.
fn nearest(frames: &[Frame], s: f64) -> usize {
    frames
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (a.s - s).abs().total_cmp(&(b.s - s).abs()))
        .map_or(0, |(i, _)| i)
}

fn xy(json: &mut String, points: &[(f64, f64)]) {
    json.push('[');
    for (i, (x, y)) in points.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        write!(json, "[{x:.3},{y:.3}]").unwrap();
    }
    json.push(']');
}

fn rings(json: &mut String, rings: &[Vec<(f64, f64)>]) {
    json.push('[');
    for (i, ring) in rings.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        xy(json, ring);
    }
    json.push(']');
}

fn plan(json: &mut String, paths: &[PlanPath]) {
    json.push('[');
    for (i, p) in paths.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        write!(
            json,
            r#"{{"role":"{:?}","closed":{},"points":"#,
            p.role, p.closed
        )
        .unwrap();
        xy(json, &p.points);
        json.push('}');
    }
    json.push(']');
}

fn units(json: &mut String, frame: &Frame) {
    json.push('[');
    for (i, u) in frame.units.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        write!(json, "[{:.4},{:.4},{:.6}]", u.axle.0, u.axle.1, u.heading).unwrap();
    }
    json.push(']');
}

/// Color, triángulos, caras y aristas visibles de cada malla, sin vértices.
fn topology(json: &mut String, meshes: &[Mesh]) {
    json.push('[');
    for (k, mesh) in meshes.iter().enumerate() {
        if k > 0 {
            json.push(',');
        }
        let [r, g, b] = mesh.rgb;
        write!(json, r#"{{"rgb":[{r},{g},{b}],"t":["#).unwrap();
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
        for (i, face) in mesh.faces.iter().enumerate() {
            if i > 0 {
                json.push(',');
            }
            let ids: Vec<String> = face.indices().iter().map(|i| i.to_string()).collect();
            write!(json, "[{}]", ids.join(",")).unwrap();
        }
        json.push_str(r#"],"e":["#);
        for (i, face) in mesh.faces.iter().enumerate() {
            if i > 0 {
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
    json.push(']');
}

fn vertices(json: &mut String, meshes: &[Mesh]) {
    json.push('[');
    for (k, mesh) in meshes.iter().enumerate() {
        if k > 0 {
            json.push(',');
        }
        json.push('[');
        for (i, p) in mesh.vertices.iter().enumerate() {
            if i > 0 {
                json.push(',');
            }
            write!(json, "[{:.3},{:.3},{:.3}]", p[0], p[1], p[2]).unwrap();
        }
        json.push(']');
    }
    json.push(']');
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut every = 1.0;
    let mut with_3d = false;
    let mut positional = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--cada" => {
                every = args
                    .next()
                    .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
                    .filter(|v| v.is_finite() && *v > 0.0)
                    .ok_or("--cada necesita los metros, más de 0")?;
            }
            "--3d" => with_3d = true,
            _ => positional.push(arg),
        }
    }
    let [out, id, start, direction, clicks @ ..] = positional.as_slice() else {
        return Err(
            "uso: demo_barrido [--cada METROS] [--3d] SALIDA.json ID INICIO DIRECCION PUNTO ..."
                .into(),
        );
    };
    let vehicle = builtin()
        .into_iter()
        .find(|v| &v.id == id)
        .ok_or_else(|| format!("«{id}» no está en la biblioteca"))?;
    let mut drive = Drive::new(&vehicle, point(start)?, point(direction)?)?;
    for text in clicks {
        drive.click(input(text)?)?;
    }
    if drive.segments.is_empty() {
        return Err("no hay ningún clic: el recorrido está vacío".into());
    }
    let path = Path {
        start: drive.start,
        segments: drive.segments.clone(),
    };
    let frames = simulate(&vehicle, &path, STEP);
    if frames.is_empty() {
        return Err("el motor no simuló el recorrido".into());
    }
    let full = sweep(&vehicle, &frames, FRAME_EVERY);
    let view = PlanView::new(&vehicle);
    let model = if with_3d {
        Some(VehicleModel::new(&vehicle).ok_or("el vehículo no tiene alturas para el modelo 3D")?)
    } else {
        None
    };

    let mut json = String::new();
    write!(
        json,
        r#"{{"vehicle":{{"id":"{}","name":"{}","units":{}}},"step":{STEP},"travel":{:.4},"#,
        vehicle.id,
        vehicle.name.replace('"', "'"),
        vehicle.units.len(),
        drive.travel,
    )
    .unwrap();
    json.push_str(r#""clicks":"#);
    let start = (drive.start.x, drive.start.y);
    let clicked: Vec<(f64, f64)> = drive.clicks.iter().map(|c| (c.x, c.y)).collect();
    xy(&mut json, &[vec![start], clicked].concat());
    write!(json, r#","click_s":{:?}"#, drive.click_ends).unwrap();
    // El recorrido del centro del eje delantero, con su `s`.
    json.push_str(r#","path":["#);
    let total = drive.travel;
    let poses = sample(&path, PATH_STEP);
    for (i, p) in poses.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let s = (i as f64 * PATH_STEP).min(total);
        write!(json, "[{:.3},{:.3},{s:.3}]", p.x, p.y).unwrap();
    }
    json.push(']');
    json.push_str(r#","body":"#);
    rings(&mut json, &full.body);
    json.push_str(r#","wheels":"#);
    rings(&mut json, &full.wheels);
    json.push_str(r#","over_articulation":"#);
    xy(&mut json, &full.over_articulation);
    json.push_str(r#","folded":"#);
    xy(&mut json, &full.folded);
    // Las siluetas que deja el complemento: al inicio, en cada clic y en los
    // extremos de los tramos con aviso.
    let mut stations: Vec<usize> = std::iter::once(0.0)
        .chain(drive.click_ends.iter().copied())
        .chain(
            full.over_articulation
                .iter()
                .chain(&full.folded)
                .flat_map(|&(a, b)| [a, b]),
        )
        .map(|s| nearest(&frames, s))
        .collect();
    stations.sort_unstable();
    stations.dedup();
    json.push_str(r#","silhouettes":["#);
    for (i, &k) in stations.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        write!(json, r#"{{"s":{:.4},"plan":"#, frames[k].s).unwrap();
        plan(&mut json, &view.at_frame(&frames[k]));
        json.push('}');
    }
    json.push(']');
    if let Some(model) = &model {
        let meshes: Vec<Mesh> = model
            .at_halves(&frames[0].units, &frames[0].halves)
            .collect();
        json.push_str(r#","model":"#);
        topology(&mut json, &meshes);
    }
    // Los cuadros de la animación.
    let count = (total / every - 1e-9).ceil().max(1.0) as usize;
    let mut picked: Vec<usize> = (0..=count)
        .map(|i| nearest(&frames, (i as f64 * every).min(total)))
        .collect();
    picked.dedup();
    json.push_str(r#","frames":["#);
    for (i, &k) in picked.iter().enumerate() {
        let frame = &frames[k];
        if i > 0 {
            json.push(',');
        }
        write!(json, r#"{{"s":{:.4},"k":{k},"units":"#, frame.s).unwrap();
        units(&mut json, frame);
        json.push_str(r#","plan":"#);
        plan(&mut json, &view.at_frame(frame));
        json.push_str(r#","body":"#);
        rings(&mut json, &sweep(&vehicle, &frames[..=k], FRAME_EVERY).body);
        if let Some(model) = &model {
            let meshes: Vec<Mesh> = model.at_halves(&frame.units, &frame.halves).collect();
            json.push_str(r#","mesh_v":"#);
            vertices(&mut json, &meshes);
        }
        json.push('}');
    }
    json.push_str("]}");
    fs::write(out, json).map_err(|e| format!("{out}: {e}"))?;
    eprintln!(
        "{}: {} clics, {:.2} m de recorrido, {} posturas, {} cuadros{}; {} anillos de huella{} en {out}",
        vehicle.id,
        drive.clicks.len(),
        total,
        frames.len(),
        picked.len(),
        if with_3d { " con mallas 3D" } else { "" },
        full.body.len(),
        if full.over_articulation.is_empty() && full.folded.is_empty() {
            ""
        } else {
            " (con avisos)"
        },
    );
    Ok(())
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
