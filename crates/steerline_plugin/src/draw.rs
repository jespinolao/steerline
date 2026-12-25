//! Dibujo de una trayectoria: la huella barrida como entidades de OCS en las
//! capas de Steerline, cada una con la XDATA que dice a qué trayectoria
//! pertenece.
use std::collections::HashMap;

use crate::arrows::chevron;
use crate::doc::Doc;
use crate::geometry::{Miss, PositionedPlan, Simulation};
use crate::style::{Fill, Pen, Style};
use codec::entities::{
    BoundaryEdge, BoundaryPath, BoundaryPathFlags, EntityCommon, Hatch, HatchPattern,
    HatchPatternLine, HatchPatternType, HatchStyleType, Line, LwPolyline, LwVertex, PolyfaceFace,
    PolyfaceMesh, PolyfaceVertex, PolylineEdge,
};
use codec::types::{Color, Transparency, Vector2, Vector3};
use codec::xdata::{ExtendedDataRecord, XDataValue};
use codec::EntityType;
use ocs_plugin_api::host::LayerConfig;
use steerline_engine::model_3d::{Face, Mesh, VehicleModel};
use steerline_engine::path::Pose;
use steerline_engine::sweep::Sweep;
use steerline_engine::Vehicle;

pub const LAYER_PATH: &str = "STEERLINE-RECORRIDO";
pub const LAYER_BODY: &str = "STEERLINE-CARROCERIA";
pub const LAYER_WHEELS: &str = "STEERLINE-RUEDAS";
pub const LAYER_VEHICLE: &str = "STEERLINE-VEHICULO";
pub const LAYER_STAMP: &str = "STEERLINE-FICHA";
pub const LAYER_TEMPLATE: &str = "STEERLINE-PLANTILLA";
/// La simulación de una trayectoria (`STLN SIMULATE`).
pub const LAYER_SIMULATION: &str = "STEERLINE-SIMULACION";
/// El perfil de velocidad de una trayectoria (`STLN PROFILE`).
pub const LAYER_SPEED: &str = "STEERLINE-VELOCIDAD";
/// Las mallas 3D del vehículo (`STLN 3D`).
pub const LAYER_MODEL: &str = "STEERLINE-VEHICULO-3D";
/// Lo que toca una trayectoria, donde pasa cerca y su distancia menor (`STLN
/// CLEARANCE`).
pub const LAYER_CLASH: &str = "STEERLINE-CHOQUES";
/// El contorno de su huella a la separación que se pide a los obstáculos.
pub const LAYER_CLEARANCE: &str = "STEERLINE-HOLGURA";
/// Aplicación de la XDATA de todas las entidades de Steerline.
pub const XDATA_APP: &str = "STEERLINE";

/// Las capas de Steerline que lleva cualquier trayectoria y su color ACI. Las
/// demás se crean solo cuando hacen falta (`ensure_layer`).
const LAYERS: [(&str, i16); 8] = [
    (LAYER_PATH, 7),
    (LAYER_BODY, 1),
    (LAYER_WHEELS, 3),
    (LAYER_VEHICLE, 8),
    (LAYER_STAMP, 7),
    (LAYER_TEMPLATE, 7),
    (LAYER_SIMULATION, 4),
    (LAYER_SPEED, 2),
];
/// Color ACI de los contornos del vehículo que pasan un límite, y de lo que
/// el vehículo o su simulación no alcanzan.
const WARNING_COLOR: u8 = 1;
/// Desvío máximo, en metros, con que se descarta un vértice casi alineado.
const SIMPLIFY_TOLERANCE: f64 = 0.001;
/// Vértices que se saltan como máximo de una vez al simplificar.
const SIMPLIFY_WINDOW: usize = 1000;
/// Holgura de `s` al ubicar un contorno en un tramo, en metros.
const S_EPS: f64 = 1e-6;
/// El tipo de línea de la capa de la holgura. Si el dibujo no lo tiene, OCS lo
/// toma de su catálogo.
const DASHED: &str = "DASHED";
/// El largo de sus trazos, en metros.
const DASH: f64 = 1.0;

/// Entidades de la huella de `sweep` y del recorrido `path_polylines` (una
/// polilínea `x`, `y`, `bulge` por tramo en un mismo sentido de marcha), con coordenadas multiplicadas por `scale` (unidades
/// del dibujo por metro), todo por capa: `styled_entities` con el estilo por
/// defecto, como se dibujaba antes de que hubiera estilos.
#[cfg(test)]
pub fn entities(
    sweep: &Sweep,
    plans: &[PositionedPlan],
    path_polylines: &[Vec<(f64, f64, f64)>],
    arrows: &[Pose],
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    let style = Style::default();
    let look = Look {
        style: &style,
        front_wheels: &[],
    };
    styled_entities(
        sweep,
        plans,
        path_polylines,
        arrows,
        trajectory_id,
        scale,
        &look,
    )
}

/// Con qué estilo se dibuja una trayectoria.
pub struct Look<'a> {
    pub style: &'a Style,
    /// Por cada traza de `Sweep::wheels`, si es de una rueda delantera
    /// (`front_wheel_traces`); las que faltan son traseras.
    pub front_wheels: &'a [bool],
}

/// Por cada traza de `Sweep::wheels` del vehículo, en su orden, si es de una
/// de las «ruedas delanteras», las del eje direccional de la primera unidad:
/// las del eje delantero de un remolque van con las demás de los remolques.
/// Una carga sobre soportes no lleva ruedas.
pub fn front_wheel_traces(vehicle: &Vehicle) -> Vec<bool> {
    vehicle
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| !unit.is_load())
        .flat_map(|(i, unit)| {
            let steer = unit.steer_axle.iter().flat_map(move |_| [i == 0; 2]);
            steer.chain([false, false])
        })
        .collect()
}

/// Entidades de la huella de `sweep` y del recorrido `path_polylines` (una
/// polilínea `x`, `y`, `bulge` por tramo en un mismo sentido de marcha), con coordenadas multiplicadas por `scale` (unidades
/// del dibujo por metro), con el color, el tipo de línea y el grosor que
/// `look` da a cada componente (por capa lo que el estilo deja por capa).
/// Cada una lleva la XDATA `STEERLINE` con `trajectory_id`.
///
/// - `STEERLINE-RECORRIDO`: el recorrido, abierto, con sus arcos como bulge,
///   y un chevron cerrado por cada pose de `arrows` (la de su punta).
/// - `STEERLINE-CARROCERIA`: el relleno de la huella, si el estilo lo pide
///   (un sombreado por anillo exterior, con sus huecos), y los anillos de
///   `sweep.body`, cerrados.
/// - `STEERLINE-RUEDAS`: una polilínea abierta por traza de rueda, con el
///   estilo de las ruedas delanteras o traseras.
/// - `STEERLINE-VEHICULO`: todas las líneas de las plantas de `plans`, con el
///   estilo de las siluetas; en color 1 las de posturas dentro de
///   `over_articulation` o `folded`.
///
/// En anillos y trazas se descartan los vértices que quedan a menos de 1 mm
/// de la cuerda que los une; de los anillos, solo los que quedan del lado de
/// la huella (descartarlos la ensancha, nunca la angosta).
pub fn styled_entities(
    sweep: &Sweep,
    plans: &[PositionedPlan],
    path_polylines: &[Vec<(f64, f64, f64)>],
    arrows: &[Pose],
    trajectory_id: &str,
    scale: f64,
    look: &Look,
) -> Vec<EntityType> {
    let style = look.style;
    let build = |layer: &str, pen: &Pen, red: bool, closed: bool, vertices: Vec<LwVertex>| {
        let mut polyline = LwPolyline::new();
        tag(&mut polyline.common, layer, Color::ByLayer, trajectory_id);
        pen.apply(&mut polyline.common);
        if red {
            polyline.common.color = Color::Index(WARNING_COLOR);
        }
        polyline.vertices = vertices;
        polyline.is_closed = closed;
        EntityType::LwPolyline(polyline)
    };
    let vertex = |x: f64, y: f64, bulge: f64| {
        LwVertex::with_bulge(Vector2::new(x * scale, y * scale), bulge)
    };
    let plain = |points: &[(f64, f64)]| -> Vec<LwVertex> {
        points.iter().map(|&(x, y)| vertex(x, y, 0.0)).collect()
    };

    let mut out = Vec::new();
    for path_polyline in path_polylines.iter().filter(|p| p.len() >= 2) {
        let vertices = path_polyline
            .iter()
            .map(|&(x, y, b)| vertex(x, y, b))
            .collect();
        out.push(build(LAYER_PATH, &style.path, false, false, vertices));
    }
    for &pose in arrows {
        out.push(build(
            LAYER_PATH,
            &style.path,
            false,
            true,
            plain(&chevron(pose)),
        ));
    }
    let rings: Vec<Vec<(f64, f64)>> = sweep
        .body
        .iter()
        .map(|ring| simplify(ring, true))
        .filter(|ring| ring.len() >= 3)
        .collect();
    out.extend(fill_entities(&rings, style, trajectory_id, scale));
    for ring in &rings {
        out.push(build(LAYER_BODY, &style.body, false, true, plain(ring)));
    }
    for (i, trace) in sweep.wheels.iter().enumerate() {
        let trace = simplify(trace, false);
        let pen = if look.front_wheels.get(i).copied().unwrap_or(false) {
            &style.front_wheels
        } else {
            &style.rear_wheels
        };
        if trace.len() >= 2 {
            out.push(build(LAYER_WHEELS, pen, false, false, plain(&trace)));
        }
    }
    for plan in plans {
        let flagged = [&sweep.over_articulation, &sweep.folded]
            .iter()
            .any(|ranges| {
                ranges
                    .iter()
                    .any(|&(a, b)| plan.s >= a - S_EPS && plan.s <= b + S_EPS)
            });
        for path in &plan.paths {
            out.push(build(
                LAYER_VEHICLE,
                &style.silhouettes,
                flagged,
                path.closed,
                plain(&path.points),
            ));
        }
    }
    out
}

/// Separación de las líneas del achurado ANSI31 en su definición, en
/// unidades del patrón.
const ANSI31_SPACING: f64 = 3.175;

/// El relleno de la huella que pide `style`, sobre los anillos `rings` (ya
/// simplificados, en metros, cada exterior antihorario seguido de sus huecos
/// horarios): un sombreado por anillo exterior, con sus huecos como islas, en
/// `STEERLINE-CARROCERIA`, del color de la carrocería y con la transparencia
/// del relleno. Las líneas del achurado van ya en unidades del dibujo, a la
/// separación del estilo.
fn fill_entities(
    rings: &[Vec<(f64, f64)>],
    style: &Style,
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    let pattern = match &style.fill {
        Fill::None => return Vec::new(),
        Fill::Solid => None,
        Fill::Hatch { pattern } => Some(pattern.as_str()),
    };
    let mut groups: Vec<Vec<&Vec<(f64, f64)>>> = Vec::new();
    for ring in rings {
        if signed_area(ring) >= 0.0 {
            groups.push(vec![ring]);
        } else if let Some(group) = groups.last_mut() {
            group.push(ring);
        }
        // Un hueco sin un exterior antes no es hueco de nada: no se rellena
        // (su contorno se dibuja igual).
    }
    groups
        .into_iter()
        .map(|group| {
            let mut hatch = match pattern {
                None => Hatch::solid(),
                Some(name) => {
                    let spacing = style.hatch_spacing * scale;
                    let mut hatch = Hatch::with_pattern(hatch_pattern(name, spacing));
                    hatch.pattern_scale = spacing / ANSI31_SPACING;
                    hatch
                }
            };
            hatch.pattern_type = HatchPatternType::Predefined;
            hatch.style = HatchStyleType::Normal;
            for (k, ring) in group.into_iter().enumerate() {
                let mut flags = BoundaryPathFlags::new();
                flags.set_external(k == 0);
                let mut path = BoundaryPath::with_flags(flags);
                path.add_edge(BoundaryEdge::Polyline(PolylineEdge::new(
                    ring.iter()
                        .map(|&(x, y)| Vector2::new(x * scale, y * scale))
                        .collect(),
                    true,
                )));
                hatch.add_path(path);
            }
            tag(&mut hatch.common, LAYER_BODY, Color::ByLayer, trajectory_id);
            if let Some(color) = style.body.color {
                hatch.common.color = Color::Index(color);
            }
            hatch.common.transparency =
                Transparency::from_percent(f64::from(style.fill_transparency) / 100.0);
            EntityType::Hatch(Box::new(hatch))
        })
        .collect()
}

/// Las líneas del achurado `name` con separación `spacing` (unidades del
/// dibujo), con su desplazamiento entre líneas en coordenadas del dibujo,
/// como las guarda un DWG: ANSI31, líneas a 45°; ANSI37, a 45° y a 135°.
fn hatch_pattern(name: &str, spacing: f64) -> HatchPattern {
    let angles: &[f64] = match name {
        "ANSI37" => &[45.0, 135.0],
        _ => &[45.0],
    };
    let mut pattern = HatchPattern::new(name);
    for &deg in angles {
        let (sin, cos) = f64::to_radians(deg).sin_cos();
        pattern.add_line(HatchPatternLine {
            angle: deg.to_radians(),
            base_point: Vector2::new(0.0, 0.0),
            offset: Vector2::new(-spacing * sin, spacing * cos),
            dash_lengths: Vec::new(),
        });
    }
    pattern
}

/// Área con signo de `ring`: positiva si es antihorario.
fn signed_area(ring: &[(f64, f64)]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}

/// Entidades de la simulación `simulation`, todas en `STEERLINE-SIMULACION`
/// y con la XDATA `STEERLINE` de `trajectory_id`, con coordenadas por `scale`
/// (unidades del dibujo por metro) y el color, tipo de línea y grosor de
/// `pen`. Por cada tramo simulado, como `entities`: el recorrido del centro
/// del eje delantero, los anillos de la huella, las trazas de las ruedas y
/// una silueta por clic, en rojo (color 1) las posturas que pasan la
/// articulación máxima o se pliegan. Además, en rojo: el recorrido donde el
/// volante no alcanza a girar lo que pide el dibujo, y una línea desde donde
/// llega el vehículo hasta cada clic que no alcanza.
pub fn simulation_entities(
    simulation: &Simulation,
    trajectory_id: &str,
    scale: f64,
    pen: &Pen,
) -> Vec<EntityType> {
    let line = |points: &[(f64, f64)]| {
        let mut polyline = LwPolyline::new();
        tag(
            &mut polyline.common,
            LAYER_SIMULATION,
            Color::ByLayer,
            trajectory_id,
        );
        pen.apply(&mut polyline.common);
        polyline.common.color = Color::Index(WARNING_COLOR);
        polyline.vertices = points
            .iter()
            .map(|&(x, y)| LwVertex::with_bulge(Vector2::new(x * scale, y * scale), 0.0))
            .collect();
        EntityType::LwPolyline(polyline)
    };
    let style = Style {
        path: pen.clone(),
        body: pen.clone(),
        front_wheels: pen.clone(),
        rear_wheels: pen.clone(),
        silhouettes: pen.clone(),
        ..Style::default()
    };
    let look = Look {
        style: &style,
        front_wheels: &[],
    };
    let mut out = Vec::new();
    for stretch in &simulation.stretches {
        let axle: Vec<(f64, f64, f64)> = simplify(&stretch.axle, false)
            .into_iter()
            .map(|(x, y)| (x, y, 0.0))
            .collect();
        let drawn = styled_entities(
            &stretch.sweep,
            &stretch.plans,
            &[axle],
            &[],
            trajectory_id,
            scale,
            &look,
        );
        out.extend(drawn.into_iter().map(|mut e| {
            e.common_mut().layer = LAYER_SIMULATION.to_string();
            e
        }));
        for part in &stretch.limited {
            out.push(line(&simplify(part, false)));
        }
    }
    for (at, click) in &simulation.simulated.miss_lines {
        out.push(line(&[(at.x, at.y), (click.x, click.y)]));
    }
    out
}

/// Por cada clic que el vehículo no alcanza (`Geometry::misses`), una recta en rojo
/// (color 1) desde donde sigue de largo hasta él, como en la simulación, en
/// `STEERLINE-RECORRIDO` y con el tipo de línea y el grosor del recorrido, `pen`.
/// Es una LINE y no una polilínea porque no es parte del recorrido, que se puede
/// seguir (`STLN FOLLOW`).
pub fn miss_entities(
    misses: &[Miss],
    trajectory_id: &str,
    scale: f64,
    pen: &Pen,
) -> Vec<EntityType> {
    let point = |x: f64, y: f64| Vector3::new(x * scale, y * scale, 0.0);
    misses
        .iter()
        .map(|miss| {
            let (from, to) = (miss.from, miss.click);
            let mut line = Line::from_points(point(from.0, from.1), point(to.x, to.y));
            tag(&mut line.common, LAYER_PATH, Color::ByLayer, trajectory_id);
            pen.apply(&mut line.common);
            line.common.color = Color::Index(WARNING_COLOR);
            EntityType::Line(line)
        })
        .collect()
}

/// Pone `common` en `layer` y `color`, con la XDATA `STEERLINE` de la
/// trayectoria `trajectory_id`.
pub(crate) fn tag(common: &mut EntityCommon, layer: &str, color: Color, trajectory_id: &str) {
    common.layer = layer.to_string();
    common.color = color;
    let mut record = ExtendedDataRecord::new(XDATA_APP);
    record.add_value(XDataValue::String(trajectory_id.to_string()));
    common.extended_data.add_record(record);
}

/// `points` sin los vértices que se pueden saltar. Un anillo (`closed`) va
/// con la huella a su izquierda (exterior antihorario, hueco horario) y solo
/// pierde vértices que quedan a la izquierda de la cuerda, donde el borde
/// nuevo ensancha la huella; una traza abierta, hasta 1 mm a cada lado. Nunca
/// pierde el primer vértice. Cada vértice saltado queda a menos de 1 mm de la
/// cuerda de su tramo, medido contra la cuerda y no contra el vértice previo,
/// así que el error no se acumula.
pub(crate) fn simplify(points: &[(f64, f64)], closed: bool) -> Vec<(f64, f64)> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut run: Vec<(f64, f64)> = points.to_vec();
    if closed {
        run.push(points[0]);
    }
    let last = run.len() - 1;
    let skippable = |a: (f64, f64), c: (f64, f64), p: (f64, f64)| {
        let (dx, dy) = (c.0 - a.0, c.1 - a.1);
        let len2 = dx * dx + dy * dy;
        if len2 < 1e-18 {
            return false;
        }
        let len = len2.sqrt();
        let left = (dx * (p.1 - a.1) - dy * (p.0 - a.0)) / len;
        let along = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2;
        let side = if closed {
            (-1e-12..=SIMPLIFY_TOLERANCE).contains(&left)
        } else {
            left.abs() <= SIMPLIFY_TOLERANCE
        };
        side && (0.0..=1.0).contains(&along)
    };
    let mut kept = vec![run[0]];
    let mut i = 0;
    while i < last {
        // Salta de `i` hasta el `j` más lejano cuyos vértices intermedios
        // se pueden descartar contra la cuerda `i`–`j`.
        let mut j = i + 1;
        while j < last
            && j - i < SIMPLIFY_WINDOW
            && (i + 1..=j).all(|k| skippable(run[i], run[j + 1], run[k]))
        {
            j += 1;
        }
        kept.push(run[j]);
        i = j;
    }
    if closed {
        kept.pop();
    }
    if kept.len() < if closed { 3 } else { 2 } {
        return points.to_vec();
    }
    kept
}

/// Capas de Steerline que `doc` no tiene.
fn layers_to_create(doc: &codec::Document) -> Vec<LayerConfig> {
    LAYERS
        .iter()
        .filter(|(name, _)| !doc.layers.contains(name))
        .map(|&(name, aci)| LayerConfig {
            name: name.to_string(),
            color: Some(Color::from_index(aci)),
            ..LayerConfig::default()
        })
        .collect()
}

/// Crea las capas de Steerline que el dibujo no tiene.
pub fn ensure_layers<D: Doc + ?Sized>(doc: &mut D) {
    for config in layers_to_create(doc.document()) {
        doc.add_layer(config);
    }
}

/// Crea la capa `config` si el dibujo no la tiene.
fn ensure_layer<D: Doc + ?Sized>(doc: &mut D, config: LayerConfig) {
    if !doc.document().layers.contains(&config.name) {
        doc.add_layer(config);
    }
}

pub fn ensure_model_layer<D: Doc + ?Sized>(doc: &mut D) {
    let config = LayerConfig {
        name: LAYER_MODEL.into(),
        ..LayerConfig::default()
    };
    ensure_layer(doc, config);
}

pub fn ensure_clash_layer<D: Doc + ?Sized>(doc: &mut D) {
    let config = LayerConfig {
        name: LAYER_CLASH.into(),
        color: Some(Color::Index(1)),
        ..LayerConfig::default()
    };
    ensure_layer(doc, config);
}

/// La de la holgura, de trazos. OCS no crea una capa con un tipo de línea que no
/// encuentra: entonces va continua.
pub fn ensure_clearance_layer<D: Doc + ?Sized>(doc: &mut D) {
    for linetype in [Some(DASHED.to_string()), None] {
        let config = LayerConfig {
            name: LAYER_CLEARANCE.into(),
            color: Some(Color::Index(112)),
            linetype,
            ..LayerConfig::default()
        };
        ensure_layer(doc, config);
    }
}

/// La escala con que los trazos del tipo de línea `name` miden `DASH` en el espacio
/// modelo de `doc`, a `scale` unidades por metro; 1 si es continuo. Sin ella, los de
/// `DASHED` medirían 12,7 unidades, que en un plano en metros es más que un camión.
/// Descuenta lo que OCS les aplica al mostrarlos: LTSCALE y, si MSLTSCALE no es 0,
/// la escala de anotación.
fn dash_scale(doc: &codec::Document, name: &str, scale: f64) -> f64 {
    let header = &doc.header;
    let follows = doc
        .drawing_variable("MSLTSCALE")
        .is_none_or(|value| value.trim() != "0");
    let annotation = match header.annotation_scale_value {
        value if follows && value > 0.0 => value,
        _ => 1.0,
    };
    let linetype = doc.line_types.get(name);
    let dashes = linetype.iter().flat_map(|linetype| &linetype.elements);
    let longest = dashes.map(|dash| dash.length).fold(0.0, f64::max);
    let shown = longest * header.linetype_scale / annotation;
    if shown > 0.0 && shown.is_finite() {
        DASH * scale / shown
    } else {
        1.0
    }
}

/// El contorno `rings` de la holgura de una trayectoria (`clearance::Review`), en
/// `STEERLINE-HOLGURA` y con la pluma `pen`: sus anillos, cerrados, sin los vértices
/// que se pueden saltar (`simplify`).
pub fn clearance_entities(
    doc: &codec::Document,
    rings: &[Vec<(f64, f64)>],
    pen: &Pen,
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    let layer = doc.layers.get(LAYER_CLEARANCE);
    let layer = layer.map(|layer| layer.line_type.as_str());
    let linetype = pen.linetype.as_deref().or(layer);
    let dashes = dash_scale(doc, linetype.unwrap_or_default(), scale);
    rings
        .iter()
        .map(|ring| {
            let mut line = LwPolyline::new();
            tag(
                &mut line.common,
                LAYER_CLEARANCE,
                Color::ByLayer,
                trajectory_id,
            );
            pen.apply(&mut line.common);
            line.common.linetype_scale = dashes;
            let points = simplify(ring, true).into_iter();
            line.vertices = points
                .map(|(x, y)| LwVertex::new(Vector2::new(x * scale, y * scale)))
                .collect();
            line.is_closed = true;
            // Los trazos siguen de un lado al otro: si empezaran en cada vértice, en una
            // curva, donde los lados son más cortos que ellos, no se verían.
            line.plinegen = true;
            EntityType::LwPolyline(line)
        })
        .collect()
}

/// Cuántas mallas 3D lleva como máximo una trayectoria: con 6 a 34 mallas
/// por postura en la biblioteca, de 5 a 33 posturas.
pub const MAX_MODEL_MESHES: usize = 200;

/// Las plantas de `plans` que llevan modelo 3D, y cuántas podrían llevarlo:
/// las que no son solo de «Siluetas cada X m» o de Choques
/// (`PositionedPlan::interval`). Si con `per_pose` mallas cada una pasan de
/// `MAX_MODEL_MESHES`, se toman las que caben (al menos la primera, la
/// estacionada en el punto de desenganche, `PositionedPlan::parked`, y la
/// última) repartidas por igual a lo largo de la lista, en su orden.
pub fn model_poses<'a>(
    plans: impl IntoIterator<Item = &'a PositionedPlan>,
    per_pose: usize,
) -> (Vec<&'a PositionedPlan>, usize) {
    let all: Vec<&PositionedPlan> = plans.into_iter().filter(|p| !p.interval).collect();
    let n = all.len();
    let fit = (MAX_MODEL_MESHES / per_pose.max(1)).max(2);
    if n <= fit {
        return (all, n);
    }
    let mut picked: Vec<usize> = (0..fit)
        .map(|i| (i * (n - 1) + (fit - 1) / 2) / (fit - 1))
        .collect();
    // La estacionada siempre lleva su modelo: si no quedó, entre la primera y
    // la última o en lugar de la elegida interior más cercana (la primera, en
    // un empate).
    if let Some(parked) = all
        .iter()
        .position(|p| p.parked)
        .filter(|k| !picked.contains(k))
    {
        if fit == 2 {
            picked.insert(1, parked);
        } else if let Some(j) = (1..fit - 1).min_by_key(|&j| picked[j].abs_diff(parked)) {
            picked[j] = parked;
            picked.sort_unstable();
        }
    }
    (picked.into_iter().map(|k| all[k]).collect(), n)
}

/// Mallas reales de OCS en las posturas que generaron las plantas: las
/// mismas unidades de cada `PositionedPlan` dado y, en una máquina de
/// articulación central, sus mismos bastidores, doblados en la unión.
pub fn model_entities(
    model: &VehicleModel,
    plans: &[&PositionedPlan],
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    plans
        .iter()
        .flat_map(|p| model.at_halves(&p.units, &p.halves))
        .flat_map(|m| model_entity(m, trajectory_id, scale))
        .collect()
}

/// Cuántos vértices caben en una POLYFACE: sus caras los nombran con un
/// índice `i16` que empieza en 1.
const POLYFACE_VERTICES: usize = i16::MAX as usize;

/// `mesh` partida en mallas de no más de `limit` vértices, con todas sus
/// caras: cada parte lleva los vértices de sus caras. Una cara que nombra un
/// vértice que no existe se deja fuera.
fn split_mesh(mesh: Mesh, limit: usize) -> Vec<Mesh> {
    if mesh.vertices.len() <= limit {
        return vec![mesh];
    }
    let part = || Mesh {
        rgb: mesh.rgb,
        vertices: Vec::new(),
        faces: Vec::new(),
    };
    let mut parts = Vec::new();
    let mut current = part();
    let mut renumbered: HashMap<usize, usize> = HashMap::new();
    for face in &mesh.faces {
        let indices = face.indices();
        if indices.iter().any(|&i| i >= mesh.vertices.len()) {
            continue;
        }
        let new = indices
            .iter()
            .filter(|i| !renumbered.contains_key(i))
            .count();
        if current.vertices.len() + new > limit {
            parts.push(std::mem::replace(&mut current, part()));
            renumbered.clear();
        }
        let vertices = &mut current.vertices;
        let face = face.remap(|i| {
            *renumbered.entry(i).or_insert_with(|| {
                vertices.push(mesh.vertices[i]);
                vertices.len() - 1
            })
        });
        current.faces.push(face);
    }
    if !current.faces.is_empty() {
        parts.push(current);
    }
    parts
}

/// Las POLYFACE de `mesh`: una, o varias si tiene más vértices de los que
/// caben en una (`split_mesh`).
fn model_entity(mesh: Mesh, trajectory_id: &str, scale: f64) -> Vec<EntityType> {
    split_mesh(mesh, POLYFACE_VERTICES)
        .into_iter()
        .map(|mesh| polyface(mesh, trajectory_id, scale))
        .collect()
}

fn polyface(mesh: Mesh, trajectory_id: &str, scale: f64) -> EntityType {
    let mut entity = PolyfaceMesh::new();
    let [r, g, b] = mesh.rgb;
    tag(
        &mut entity.common,
        LAYER_MODEL,
        Color::from_rgb(r, g, b),
        trajectory_id,
    );
    for [x, y, z] in mesh.vertices {
        entity.add_vertex(PolyfaceVertex::new(Vector3::new(
            x * scale,
            y * scale,
            z * scale,
        )));
    }
    // El índice de POLYFACE empieza en 1; negativo, oculta la arista que
    // sale de ese vértice. Así la vista alámbrica muestra solo contornos,
    // pliegues y bordes de color. `split_mesh` deja todos los índices dentro
    // de `i16`.
    for face in mesh.faces {
        entity.add_face(polyface_face(&face));
    }
    EntityType::PolyfaceMesh(entity)
}

/// La cara de POLYFACE de `face`, con sus aristas ocultas en negativo.
fn polyface_face(face: &Face) -> PolyfaceFace {
    let index = |k: usize| {
        let i = i16::try_from(face.indices()[k] + 1).unwrap_or(i16::MAX);
        if face.edge_visible(k) {
            i
        } else {
            -i
        }
    };
    match face.indices().len() {
        3 => PolyfaceFace::triangle(index(0), index(1), index(2)),
        _ => PolyfaceFace::quad(index(0), index(1), index(2), index(3)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codec::types::Color;
    use codec::Document;

    const ID: &str = "tray-1";

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64, ccw: bool) -> Vec<(f64, f64)> {
        let mut ring = vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        if !ccw {
            ring.reverse();
        }
        ring
    }

    /// Huella sintética: un anillo exterior con vértices de más en un lado,
    /// un hueco y una traza de rueda recta.
    fn sweep() -> Sweep {
        let mut outer = Vec::new();
        for i in 0..=10 {
            outer.push((f64::from(i), 0.0));
        }
        outer.extend([(10.0, 5.0), (0.0, 5.0)]);
        Sweep {
            body: vec![outer, rect(3.0, 1.0, 6.0, 4.0, false)],
            wheels: vec![(0..=20).map(|i| (f64::from(i) * 0.5, 0.25)).collect()],
            ..Sweep::default()
        }
    }

    fn plan(s: f64, offsets: &[f64]) -> PositionedPlan {
        use steerline_engine::plan_view::{PlanPath, Role};
        PositionedPlan {
            s,
            units: Vec::new(),
            halves: Vec::new(),
            interval: false,
            parked: false,
            paths: offsets
                .iter()
                .map(|&x| PlanPath {
                    points: rect(x, 0.0, x + 2.0, 1.0, true),
                    closed: true,
                    role: Role::Body,
                })
                .collect(),
        }
    }

    fn plans() -> [PositionedPlan; 3] {
        [plan(0.0, &[0.0]), plan(5.0, &[5.0]), plan(10.0, &[10.0])]
    }
    const PATH: [(f64, f64, f64); 3] = [(0.0, 0.0, 0.0), (10.0, 0.0, 0.5), (10.0, 10.0, 0.0)];

    fn lw(e: &EntityType) -> &codec::entities::LwPolyline {
        match e {
            EntityType::LwPolyline(p) => p,
            other => panic!("not an LWPOLYLINE: {other:?}"),
        }
    }

    fn on_layer<'a>(all: &'a [EntityType], layer: &str) -> Vec<&'a codec::entities::LwPolyline> {
        all.iter()
            .map(lw)
            .filter(|p| p.common.layer == layer)
            .collect()
    }

    #[test]
    fn every_entity_is_tagged_and_layered() {
        let all = entities(&sweep(), &plans(), &[PATH.to_vec()], &[], ID, 1.0);
        assert!(!all.is_empty());
        let layers = [LAYER_PATH, LAYER_BODY, LAYER_WHEELS, LAYER_VEHICLE];
        for e in &all {
            let p = lw(e);
            assert!(
                layers.contains(&p.common.layer.as_str()),
                "{}",
                p.common.layer
            );
            let rec = p.common.extended_data.get_record(XDATA_APP).expect("XDATA");
            assert_eq!(
                rec.values,
                vec![codec::xdata::XDataValue::String(ID.to_string())]
            );
        }
        for layer in layers {
            assert!(!on_layer(&all, layer).is_empty(), "nothing on {layer}");
        }
    }

    #[test]
    fn scale_applies_to_coordinates() {
        let all = entities(&sweep(), &plans(), &[PATH.to_vec()], &[], ID, 1000.0);
        let body = on_layer(&all, LAYER_BODY);
        let first = body[0].vertices[0].location;
        assert_eq!((first.x, first.y), (0.0, 0.0));
        let last = body[0].vertices.last().unwrap().location;
        assert_eq!((last.x, last.y), (0.0, 5000.0));
        let path = on_layer(&all, LAYER_PATH);
        assert_eq!(path[0].vertices[1].location.x, 10_000.0);
        assert_eq!(path[0].vertices[1].bulge, 0.5);
    }

    #[test]
    fn body_rings_are_closed_and_lose_only_redundant_vertices() {
        let all = entities(&sweep(), &plans(), &[PATH.to_vec()], &[], ID, 1.0);
        let body = on_layer(&all, LAYER_BODY);
        assert_eq!(body.len(), 2, "outer ring and hole");
        assert!(body.iter().all(|p| p.is_closed));
        // The outer ring's 11 collinear points on y = 0 collapse to the 2 ends.
        assert_eq!(body[0].vertices.len(), 4);
        assert_eq!(body[1].vertices.len(), 4);
    }

    #[test]
    fn wheel_traces_are_open_and_straight_runs_collapse() {
        let all = entities(&sweep(), &plans(), &[PATH.to_vec()], &[], ID, 1.0);
        let wheels = on_layer(&all, LAYER_WHEELS);
        assert_eq!(wheels.len(), 1);
        assert!(!wheels[0].is_closed);
        assert_eq!(wheels[0].vertices.len(), 2);
        assert_eq!(wheels[0].vertices[1].location.x, 10.0);
    }

    #[test]
    fn a_bump_on_the_footprint_edge_is_never_cut_but_a_dent_may_be_filled() {
        // CCW ring: a 0.5 mm bump outward on the bottom side (dropping it
        // would narrow the footprint) and a 0.5 mm dent inward on the right
        // side (dropping it widens the footprint).
        let ring = vec![
            (0.0, 0.0),
            (5.0, -0.0005),
            (10.0, 0.0),
            (10.0, 2.5),
            (9.9995, 2.5),
            (10.0, 5.0),
            (0.0, 5.0),
        ];
        let sweep = Sweep {
            body: vec![ring],
            ..Sweep::default()
        };
        let all = entities(&sweep, &[], &[], &[], ID, 1.0);
        let body = on_layer(&all, LAYER_BODY);
        let xy: Vec<(f64, f64)> = body[0]
            .vertices
            .iter()
            .map(|v| (v.location.x, v.location.y))
            .collect();
        assert!(xy.contains(&(5.0, -0.0005)), "convex bump kept: {xy:?}");
        assert!(!xy.contains(&(9.9995, 2.5)), "reflex dent dropped: {xy:?}");
    }

    #[test]
    fn a_curved_outer_edge_keeps_every_vertex_and_a_curved_trace_thins_out() {
        let arc = |r: f64, n: usize| -> Vec<(f64, f64)> {
            (0..n)
                .map(|i| {
                    let a = std::f64::consts::TAU * i as f64 / n as f64;
                    (r * a.cos(), r * a.sin())
                })
                .collect()
        };
        let ring = arc(7.0, 880); // 5 cm chords, counter-clockwise
        let trace: Vec<(f64, f64)> = arc(7.0, 880)[..220].to_vec();
        let sweep = Sweep {
            body: vec![ring],
            wheels: vec![trace],
            ..Sweep::default()
        };
        let all = entities(&sweep, &[], &[], &[], ID, 1.0);
        // Every vertex of a convex outer edge sticks out of the chord that
        // would replace it: dropping any would narrow the footprint.
        assert_eq!(on_layer(&all, LAYER_BODY)[0].vertices.len(), 880);
        let wheel = on_layer(&all, LAYER_WHEELS)[0];
        assert!(wheel.vertices.len() < 220 / 2, "{}", wheel.vertices.len());
        assert!(wheel.vertices.len() >= 2);
    }

    #[test]
    fn outlines_over_limit_ranges_are_red() {
        let mut s = sweep();
        s.over_articulation = vec![(4.0, 6.0)];
        s.folded = vec![(10.0, 10.0)];
        let all = entities(&s, &plans(), &[PATH.to_vec()], &[], ID, 1.0);
        let frames = on_layer(&all, LAYER_VEHICLE);
        assert_eq!(frames.len(), 3);
        assert_eq!(frames[0].common.color, Color::ByLayer);
        assert_eq!(frames[1].common.color, Color::Index(1));
        assert_eq!(frames[2].common.color, Color::Index(1));
        assert!(frames.iter().all(|p| p.is_closed));
    }

    #[test]
    fn two_units_per_position_share_the_position_s() {
        let mut s = sweep();
        s.over_articulation = vec![(5.0, 5.0)];
        let plans = [plan(0.0, &[0.0, -3.0]), plan(5.0, &[5.0, 2.0])];
        let all = entities(&s, &plans, &[PATH.to_vec()], &[], ID, 1.0);
        let colours: Vec<Color> = on_layer(&all, LAYER_VEHICLE)
            .iter()
            .map(|p| p.common.color)
            .collect();
        assert_eq!(
            colours,
            vec![
                Color::ByLayer,
                Color::ByLayer,
                Color::Index(1),
                Color::Index(1)
            ]
        );
    }

    #[test]
    fn missing_layers_are_the_only_ones_created() {
        let doc = Document::new();
        let all = layers_to_create(&doc);
        let named: Vec<(&str, Color)> = all
            .iter()
            .map(|c| (c.name.as_str(), c.color.unwrap()))
            .collect();
        assert_eq!(
            named,
            vec![
                (LAYER_PATH, Color::Index(7)),
                (LAYER_BODY, Color::Index(1)),
                (LAYER_WHEELS, Color::Index(3)),
                (LAYER_VEHICLE, Color::Index(8)),
                (LAYER_STAMP, Color::Index(7)),
                (LAYER_TEMPLATE, Color::Index(7)),
                (LAYER_SIMULATION, Color::Index(4)),
                (LAYER_SPEED, Color::Index(2)),
            ]
        );
        let mut doc = Document::new();
        doc.layers
            .add(codec::tables::Layer::new(LAYER_BODY))
            .unwrap();
        let rest = layers_to_create(&doc);
        assert_eq!(rest.len(), 7);
        assert!(rest.iter().all(|c| c.name != LAYER_BODY));
    }

    fn arrow_pose(x: f64) -> Pose {
        Pose {
            x,
            y: 0.0,
            heading: 0.0,
        }
    }

    #[test]
    fn draw_entities_include_the_arrows_on_the_path_layer() {
        let without = entities(&sweep(), &plans(), &[PATH.to_vec()], &[], ID, 1.0);
        let poses = [arrow_pose(10.0), arrow_pose(20.0)];
        let with = entities(&sweep(), &plans(), &[PATH.to_vec()], &poses, ID, 1.0);
        let before = on_layer(&without, LAYER_PATH).len();
        let on_path = on_layer(&with, LAYER_PATH);
        assert_eq!(on_path.len(), before + 2);
        for arrow in &on_path[before..] {
            assert!(arrow.is_closed);
            assert!(arrow.common.extended_data.get_record(XDATA_APP).is_some());
        }
    }

    #[test]
    fn millimetre_drawings_scale_the_arrows() {
        let all = entities(&Sweep::default(), &[], &[], &[arrow_pose(10.0)], ID, 1000.0);
        let arrow = on_layer(&all, LAYER_PATH)[0];
        let xs: Vec<f64> = arrow.vertices.iter().map(|v| v.location.x).collect();
        let length = xs.iter().cloned().fold(f64::MIN, f64::max)
            - xs.iter().cloned().fold(f64::MAX, f64::min);
        assert!((length - 1200.0).abs() < 1e-6, "{length}");
    }

    use crate::style::{Fill, Pen, Style, CONTINUOUS};
    use codec::types::{LineWeight, Transparency};

    /// `sweep()` con una segunda traza de rueda y su postura del medio sobre
    /// la articulación máxima.
    fn styled_sweep() -> Sweep {
        let mut s = sweep();
        s.wheels
            .push((0..=20).map(|i| (f64::from(i) * 0.5, 4.75)).collect());
        s.over_articulation = vec![(4.0, 6.0)];
        s
    }

    fn styled(sweep: &Sweep, style: &Style, front: &[bool], scale: f64) -> Vec<EntityType> {
        let look = Look {
            style,
            front_wheels: front,
        };
        let arrows = [arrow_pose(10.0)];
        styled_entities(sweep, &plans(), &[PATH.to_vec()], &arrows, ID, scale, &look)
    }

    fn polylines<'a>(all: &'a [EntityType], layer: &str) -> Vec<&'a LwPolyline> {
        all.iter()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p) if p.common.layer == layer => Some(p),
                _ => None,
            })
            .collect()
    }

    fn hatches(all: &[EntityType]) -> Vec<&Hatch> {
        all.iter()
            .filter_map(|e| match e {
                EntityType::Hatch(h) => Some(&**h),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_default_style_draws_as_before() {
        let s = styled_sweep();
        let before = entities(&s, &plans(), &[PATH.to_vec()], &[arrow_pose(10.0)], ID, 1.0);
        let now = styled(&s, &Style::default(), &[true, false], 1.0);
        assert_eq!(now, before);
        for e in &now {
            let p = lw(e);
            assert!(p.common.color == Color::ByLayer || p.common.color == Color::Index(1));
            assert_eq!(p.common.linetype, "");
            assert_eq!(p.common.line_weight, LineWeight::ByLayer);
            assert_eq!(p.common.transparency, Transparency::ByLayer);
        }
    }

    #[test]
    fn each_component_gets_its_colour_linetype_and_weight() {
        let pen = |color: u8, linetype: Option<&str>, weight: Option<i16>| Pen {
            color: Some(color),
            linetype: linetype.map(str::to_string),
            weight,
        };
        let style = Style {
            path: pen(5, Some(CONTINUOUS), Some(35)),
            body: pen(2, Some("TRAZOS"), Some(50)),
            front_wheels: pen(3, None, None),
            rear_wheels: pen(4, None, Some(18)),
            silhouettes: pen(250, None, Some(30)),
            ..Style::default()
        };
        let all = styled(&styled_sweep(), &style, &[true, false], 1.0);
        let path = polylines(&all, LAYER_PATH);
        assert_eq!(path.len(), 2, "el recorrido y su flecha");
        for p in &path {
            assert_eq!(p.common.color, Color::Index(5));
            assert_eq!(p.common.linetype, CONTINUOUS);
            assert_eq!(p.common.line_weight, LineWeight::Value(35));
        }
        for p in polylines(&all, LAYER_BODY) {
            assert_eq!(p.common.color, Color::Index(2));
            assert_eq!(p.common.linetype, "TRAZOS");
            assert_eq!(p.common.line_weight, LineWeight::Value(50));
        }
        let wheels = polylines(&all, LAYER_WHEELS);
        assert_eq!(wheels.len(), 2);
        assert_eq!(wheels[0].common.color, Color::Index(3));
        assert_eq!(wheels[0].common.line_weight, LineWeight::ByLayer);
        assert_eq!(wheels[1].common.color, Color::Index(4));
        assert_eq!(wheels[1].common.line_weight, LineWeight::Value(18));
        let frames = polylines(&all, LAYER_VEHICLE);
        let colours: Vec<Color> = frames.iter().map(|p| p.common.color).collect();
        assert_eq!(
            colours,
            vec![Color::Index(250), Color::Index(1), Color::Index(250)],
            "la postura con aviso sigue en rojo"
        );
        assert!(frames
            .iter()
            .all(|p| p.common.line_weight == LineWeight::Value(30)));
        assert!(hatches(&all).is_empty(), "sin relleno");
        for e in &all {
            assert!(e.common().extended_data.get_record(XDATA_APP).is_some());
        }
    }

    /// Cada línea de la planta (carrocería, detalles abiertos y ruedas) lleva
    /// el estilo de las siluetas, y las de una postura con aviso, el rojo.
    #[test]
    fn every_plan_line_gets_the_silhouette_pen_and_warnings_stay_red() {
        use steerline_engine::plan_view::{PlanPath, Role};
        let line = |closed: bool, role: Role| PlanPath {
            points: vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            closed,
            role,
        };
        let full = |s: f64| PositionedPlan {
            s,
            units: Vec::new(),
            halves: Vec::new(),
            interval: false,
            parked: false,
            paths: vec![
                line(true, Role::Body),
                line(false, Role::Detail),
                line(true, Role::Tyre),
            ],
        };
        let style = Style {
            silhouettes: Pen {
                color: Some(250),
                linetype: Some(CONTINUOUS.to_string()),
                weight: Some(30),
            },
            ..Style::default()
        };
        let look = Look {
            style: &style,
            front_wheels: &[],
        };
        let all = styled_entities(
            &styled_sweep(),
            &[full(0.0), full(5.0)],
            &[],
            &[],
            ID,
            1.0,
            &look,
        );
        let drawn = polylines(&all, LAYER_VEHICLE);
        assert_eq!(drawn.len(), 6);
        assert_eq!(
            drawn.iter().map(|p| p.is_closed).collect::<Vec<_>>(),
            [true, false, true, true, false, true]
        );
        for (k, p) in drawn.iter().enumerate() {
            let want = if k < 3 { 250 } else { 1 };
            assert_eq!(p.common.color, Color::Index(want), "{k}");
            assert_eq!(p.common.linetype, CONTINUOUS);
            assert_eq!(p.common.line_weight, LineWeight::Value(30));
        }
    }

    #[test]
    fn the_fill_is_one_hatch_per_outer_ring_with_its_holes() {
        let mut style = Style {
            fill: Fill::Solid,
            fill_transparency: 60,
            body: Pen {
                color: Some(2),
                ..Pen::default()
            },
            ..Style::default()
        };
        let mut s = styled_sweep();
        let all = styled(&s, &style, &[], 1.0);
        let fills = hatches(&all);
        assert_eq!(fills.len(), 1);
        let h = fills[0];
        assert!(h.is_solid);
        assert_eq!(h.common.layer, LAYER_BODY);
        assert_eq!(h.common.color, Color::Index(2));
        assert_eq!(h.common.transparency, Transparency::from_percent(0.6));
        assert_eq!(h.paths.len(), 2, "el exterior y su hueco");
        assert!(h.paths[0].flags.is_external());
        assert!(!h.paths[1].flags.is_external());
        assert!(h.common.extended_data.get_record(XDATA_APP).is_some());
        // Va antes que los contornos, que quedan encima.
        let first_ring = all
            .iter()
            .position(|e| matches!(e, EntityType::LwPolyline(p) if p.common.layer == LAYER_BODY))
            .unwrap();
        let fill = all
            .iter()
            .position(|e| matches!(e, EntityType::Hatch(_)))
            .unwrap();
        assert!(fill < first_ring);
        // Un segundo anillo exterior lleva su propio relleno.
        s.body.push(rect(20.0, 0.0, 25.0, 5.0, true));
        assert_eq!(hatches(&styled(&s, &style, &[], 1.0)).len(), 2);
        // Achurado en un dibujo en milímetros: líneas a 45° cada 0,5 m.
        style.fill = Fill::Hatch {
            pattern: "ANSI31".into(),
        };
        style.hatch_spacing = 0.5;
        let all = styled(&styled_sweep(), &style, &[], 1000.0);
        let h = hatches(&all)[0];
        assert!(!h.is_solid);
        assert_eq!(h.pattern.name, "ANSI31");
        assert_eq!(h.pattern.lines.len(), 1);
        let line = &h.pattern.lines[0];
        assert!((line.angle - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        let spacing = (line.offset.x.powi(2) + line.offset.y.powi(2)).sqrt();
        assert!((spacing - 500.0).abs() < 1e-9, "{spacing}");
        // El desplazamiento es perpendicular a las líneas.
        let along = line.offset.x * line.angle.cos() + line.offset.y * line.angle.sin();
        assert!(along.abs() < 1e-9);
        let PolylineEdge { vertices, .. } = match &h.paths[0].edges[0] {
            BoundaryEdge::Polyline(p) => p,
            other => panic!("{other:?}"),
        };
        assert_eq!((vertices[1].x, vertices[1].y), (10_000.0, 0.0));
        style.fill = Fill::Hatch {
            pattern: "ANSI37".into(),
        };
        let crossed = styled(&styled_sweep(), &style, &[], 1.0);
        assert_eq!(hatches(&crossed)[0].pattern.lines.len(), 2);
    }

    #[test]
    fn a_hole_without_an_outer_ring_before_it_is_not_filled() {
        let style = Style {
            fill: Fill::Solid,
            ..Style::default()
        };
        let s = Sweep {
            body: vec![
                rect(-10.0, 0.0, -5.0, 5.0, false),
                rect(0.0, 0.0, 10.0, 5.0, true),
                rect(3.0, 1.0, 6.0, 4.0, false),
            ],
            ..Sweep::default()
        };
        let all = styled_entities(
            &s,
            &[],
            &[],
            &[],
            ID,
            1.0,
            &Look {
                style: &style,
                front_wheels: &[],
            },
        );
        let fills = hatches(&all);
        assert_eq!(fills.len(), 1, "solo el exterior y su hueco");
        let h = fills[0];
        assert_eq!(h.paths.len(), 2);
        assert!(h.paths[0].flags.is_external());
        let xs: Vec<f64> = h
            .paths
            .iter()
            .flat_map(|p| match &p.edges[0] {
                BoundaryEdge::Polyline(e) => e.vertices.iter().map(|v| v.x).collect::<Vec<_>>(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(
            xs.iter().all(|&x| x >= 0.0),
            "el hueco suelto no entra: {xs:?}"
        );
        // Los tres contornos se dibujan igual.
        assert_eq!(polylines(&all, LAYER_BODY).len(), 3);
    }

    #[test]
    fn front_wheels_are_the_steer_axle_traces() {
        let vehicles = steerline_engine::library::builtin();
        let rigid = &vehicles[0];
        assert_eq!(rigid.units.len(), 1);
        assert_eq!(front_wheel_traces(rigid), vec![true, true, false, false]);
        let articulated = vehicles
            .iter()
            .find(|v| v.units.len() == 2)
            .expect("un vehículo de dos unidades");
        let flags = front_wheel_traces(articulated);
        assert_eq!(flags.len(), 6);
        assert_eq!(flags, vec![true, true, false, false, false, false]);
        // Tantas como trazas da la huella.
        let frames = steerline_engine::kinematics::simulate(
            articulated,
            &steerline_engine::path::Path {
                start: arrow_pose(0.0),
                segments: vec![steerline_engine::path::Segment::Straight { length: 5.0 }],
            },
            0.05,
        );
        let s = steerline_engine::sweep::sweep(articulated, &frames, 5.0);
        assert_eq!(s.wheels.len(), flags.len());
    }

    /// Los troncos de un maderero no llevan ruedas, y el eje delantero de su
    /// remolque no es de las ruedas delanteras: tantas marcas como trazas.
    #[test]
    fn the_logs_have_no_wheel_traces_and_their_trailer_no_front_ones() {
        for v in steerline_engine::library::builtin() {
            let frames = steerline_engine::kinematics::simulate(
                &v,
                &steerline_engine::path::Path {
                    start: arrow_pose(0.0),
                    segments: vec![steerline_engine::path::Segment::Straight { length: 1.0 }],
                },
                0.05,
            );
            let traces = steerline_engine::sweep::preview(&v, &frames, 5.0).wheels;
            let flags = front_wheel_traces(&v);
            assert_eq!(flags.len(), traces.len(), "{}", v.id);
            let front = flags.iter().filter(|&&f| f).count();
            assert!(flags[..front].iter().all(|&f| f), "{}: {flags:?}", v.id);
            assert_eq!(front, 2, "{}", v.id);
        }
    }

    #[test]
    fn a_mesh_too_big_for_one_polyface_is_split_with_every_face() {
        // A strip of 20 000 quads: 40 002 vertices, more than a POLYFACE takes.
        let n = 20_000;
        let mesh = Mesh {
            rgb: [1, 2, 3],
            vertices: (0..=n)
                .flat_map(|i| [[i as f64, 0.0, 0.0], [i as f64, 1.0, 0.0]])
                .collect(),
            faces: (0..n)
                .map(|i| Face::quad([2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1]))
                .chain(std::iter::once(Face::triangle([0, 1, 99_999])))
                .collect(),
        };
        let quads: Vec<[[f64; 3]; 4]> = mesh
            .faces
            .iter()
            .filter(|f| f.indices().len() == 4)
            .map(|f| std::array::from_fn(|k| mesh.vertices[f.indices()[k]]))
            .collect();
        let parts = split_mesh(mesh, POLYFACE_VERTICES);
        assert!(parts.len() >= 2);
        let mut found = Vec::new();
        for part in &parts {
            assert!(part.vertices.len() <= POLYFACE_VERTICES);
            assert_eq!(part.rgb, [1, 2, 3]);
            for face in &part.faces {
                assert_eq!(
                    face.indices().len(),
                    4,
                    "the face with a missing vertex is left out"
                );
                found.push(std::array::from_fn(|k| part.vertices[face.indices()[k]]));
            }
        }
        assert_eq!(found, quads);
        // Each part is a POLYFACE whose indices fit.
        let entities: Vec<EntityType> = parts.into_iter().map(|p| polyface(p, "T1", 1.0)).collect();
        assert!(entities.len() >= 2);
    }

    #[test]
    fn model_poses_skip_interval_silhouettes_and_spread_the_ones_that_fit() {
        let at = |s: f64, interval: bool| PositionedPlan {
            s,
            paths: Vec::new(),
            units: Vec::new(),
            halves: Vec::new(),
            interval,
            parked: false,
        };
        let plans: Vec<PositionedPlan> = (0..50).map(|k| at(f64::from(k), k % 2 == 1)).collect();
        // 25 poses that are not interval ones; 10 meshes each: 20 fit.
        let (poses, all) = model_poses(&plans, 10);
        assert_eq!(all, 25);
        assert_eq!(poses.len(), 20);
        assert!(poses.iter().all(|p| !p.interval));
        assert_eq!(poses[0].s, 0.0);
        assert_eq!(poses[19].s, 48.0);
        assert!(poses.windows(2).all(|w| w[0].s < w[1].s));
        // All of them, when they fit.
        let (poses, all) = model_poses(&plans, 8);
        assert_eq!((poses.len(), all), (25, 25));
        // Never fewer than the first and the last.
        let (poses, _) = model_poses(&plans, 1000);
        assert_eq!(poses.iter().map(|p| p.s).collect::<Vec<_>>(), [0.0, 48.0]);
    }

    #[test]
    fn model_poses_always_keep_the_parked_plan() {
        let plans: Vec<PositionedPlan> = (0..50)
            .map(|k| PositionedPlan {
                s: f64::from(k),
                paths: Vec::new(),
                units: Vec::new(),
                halves: Vec::new(),
                interval: k % 2 == 1,
                parked: k == 14,
            })
            .collect();
        let (poses, all) = model_poses(&plans, 10);
        let s: Vec<f64> = poses.iter().map(|p| p.s).collect();
        assert_eq!((s.len(), all), (20, 25));
        assert!(s.contains(&14.0) && s.windows(2).all(|w| w[0] < w[1]));
        assert_eq!((s[0], s[19]), (0.0, 48.0));
        let (poses, _) = model_poses(&plans, 1000);
        assert_eq!(
            poses.iter().map(|p| p.s).collect::<Vec<_>>(),
            [0.0, 14.0, 48.0]
        );
    }
}
