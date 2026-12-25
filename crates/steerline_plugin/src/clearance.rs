//! Los choques y la holgura de una trayectoria (`STLN CLEARANCE`): qué capas del
//! dibujo se comparan con lo que barre el vehículo y a qué separación
//! (`Clearance`), y lo que se dibuja de ello (`Review`).
//!
//! Una solera no la pueden pisar las ruedas; un obstáculo no lo puede tocar la
//! carrocería. Con la trayectoria se guarda solo qué se compara: los choques se
//! buscan de nuevo cada vez que se dibuja, con lo que haya entonces en el dibujo.
//!
//! El peor error es dar por bueno un paso que no lo está. Lo que no se pudo
//! comparar se dice, y mientras falte algo no se dibuja una distancia que
//! cumpliría; una que no cumple, sí.

use std::borrow::Cow;
use std::path::Path;

use codec::entities::{LwPolyline, LwVertex, Text, TextHorizontalAlignment, TextVerticalAlignment};
use codec::types::{Color, Vector2, Vector3};
use codec::EntityType;
use serde::{Deserialize, Serialize};
use steerline_engine::clearance::{
    comes_back, outline, parked, Against, Check, Footprint, Nearest, Obstacle, Point,
};
use steerline_engine::kinematics::Frame;
use steerline_engine::sweep::{self, Sweep};
use steerline_engine::Vehicle;

use crate::doc::Doc;
use crate::draw::{simplify, tag, LAYER_CLASH};
use crate::geometry::{uncoupled, Geometry, PositionedPlan, Simulation, STEP};
use crate::obstacles;
use crate::store::{entries_text, text_entries, Trajectory, XRecordStore};
use crate::template::{rects_overlap, text_rect, text_touches, Rect, CHAR_WIDTH};

/// La mayor separación (m) que se puede pedir.
pub const MOST_GAP: f64 = 10.0;

/// La separación (m) que se pide a las soleras y a los obstáculos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gaps {
    pub curbs: f64,
    pub obstacles: f64,
}

impl Default for Gaps {
    /// Que las ruedas no pisen la solera, y 0,30 m a los obstáculos.
    fn default() -> Self {
        Gaps {
            curbs: 0.0,
            obstacles: 0.3,
        }
    }
}

impl Gaps {
    pub fn are_valid(&self) -> bool {
        let valid = |gap: f64| (0.0..=MOST_GAP).contains(&gap);
        valid(self.curbs) && valid(self.obstacles)
    }
}

/// Qué se compara con una trayectoria, como se guarda con ella.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Clearance {
    /// Las capas cuyas líneas no pueden pisar las ruedas.
    pub curbs: Vec<String>,
    /// Las capas cuyas líneas no puede tocar la carrocería.
    pub obstacles: Vec<String>,
    pub gaps: Gaps,
    /// Si se dibuja el contorno de la huella a la separación de los obstáculos.
    #[serde(default)]
    pub outline: bool,
}

impl Clearance {
    /// Si no compara nada.
    pub fn is_empty(&self) -> bool {
        self.curbs.is_empty() && self.obstacles.is_empty()
    }

    /// Si las dos listas comparten alguna capa.
    fn shares(&self) -> bool {
        self.curbs
            .iter()
            .any(|layer| self.obstacles.contains(layer))
    }

    /// Si sirve tal como está guardada.
    pub fn is_valid(&self) -> bool {
        !self.is_empty() && self.gaps.are_valid()
    }
}

// --- Lo último elegido ---

/// Diccionario del dibujo donde vive la configuración de Steerline.
const DICTIONARY: [&str; 2] = ["STEERLINE", "SETTINGS"];
/// Nombre del registro de lo último elegido en `DICTIONARY`.
const RECORD: &str = "CLEARANCE";
/// Versión del formato del registro y del archivo del usuario.
const VERSION: u32 = 1;
/// El archivo del usuario con sus separaciones, junto al del vehículo actual.
pub const FILE: &str = "separaciones.json";

/// Lo que guardan el registro (una `Clearance`) y el archivo (unos `Gaps`).
#[derive(Serialize, Deserialize)]
struct Stored<T> {
    version: u32,
    #[serde(flatten)]
    chosen: T,
}

fn to_json<T: Serialize>(chosen: T) -> String {
    let stored = Stored {
        version: VERSION,
        chosen,
    };
    // Datos propios, sin claves no textuales ni NaN: no falla.
    serde_json::to_string(&stored).expect("las capas y las separaciones siempre se serializan")
}

/// Inversa de `to_json`; `None` si no se puede leer o es de una versión más nueva.
fn from_json<T: serde::de::DeserializeOwned>(json: &str) -> Option<T> {
    let stored: Stored<T> = serde_json::from_str(json).ok()?;
    (stored.version <= VERSION).then_some(stored.chosen)
}

/// Lo último que se eligió en el dibujo, con que se abre el cuadro la próxima vez:
/// `None` si no hay nada o no se puede leer.
pub fn load<S: XRecordStore + ?Sized>(store: &S) -> Option<Clearance> {
    let entries = store.read(&DICTIONARY, RECORD).ok()?;
    from_json(&entries_text(&entries)?).filter(Clearance::is_valid)
}

/// Guarda `clearance` como lo último elegido en el dibujo.
pub fn save<S: XRecordStore + ?Sized>(store: &mut S, clearance: &Clearance) -> Result<(), String> {
    let entries = text_entries(&to_json(clearance));
    if store.read(&DICTIONARY, RECORD).is_ok() {
        store.update(&DICTIONARY, RECORD, entries)
    } else {
        store.create(&DICTIONARY, RECORD, entries)
    }
}

/// Las separaciones que dejó el usuario en `path`, si sirven.
pub fn read_default(path: &Path) -> Option<Gaps> {
    from_json(&std::fs::read_to_string(path).ok()?).filter(Gaps::are_valid)
}

/// Guarda `gaps` como las del usuario en `path`; crea la carpeta si falta.
pub fn write_default(path: &Path, gaps: Gaps) -> std::io::Result<()> {
    // Se escribe a un temporal que luego reemplaza al archivo, para que otro
    // OCS que lo lea al mismo tiempo nunca lo encuentre a medias.
    let temp = path.with_extension("json.tmp");
    let saved = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&temp, to_json(gaps)))
        .and_then(|()| std::fs::rename(&temp, path));
    if saved.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    saved
}

// --- Qué se compara ---

/// Lo que barre una trayectoria: lo dibujado y, si se simuló, también lo simulado.
struct Swept<'a> {
    footprint: Footprint,
    /// De dónde son sus posturas, en orden.
    stretches: Vec<Stretch<'a>>,
}

/// Las posturas seguidas de un mismo vehículo.
struct Stretch<'a> {
    /// El tramo de la simulación (`Simulation::stretches`) de que son; ninguno, si
    /// son de lo dibujado.
    simulated: Option<usize>,
    vehicle: Cow<'a, Vehicle>,
    frames: &'a [Frame],
    /// El lugar de la primera entre todas las de la huella.
    first: usize,
    /// Si es el tractor después de desengancharse y vuelve hacia lo que dejó.
    back: Option<Back>,
}

/// La vuelta de un tractor hacia las unidades que dejó estacionadas, que desde que
/// se separó de ellas son un obstáculo.
struct Back {
    left: Vec<Obstacle>,
    /// La primera postura de la vuelta entre las de su `Stretch`.
    from: usize,
    footprint: Footprint,
}

impl<'a> Swept<'a> {
    /// Lo que barre `t`. OCS cierra un complemento que pasa 30 s sin hablarle:
    /// `rest`, entre un cálculo y otro, le habla.
    fn of(
        t: &'a Trajectory,
        geometry: &'a Geometry,
        simulation: Option<&'a Simulation>,
        rest: &dyn Fn(),
    ) -> Self {
        let drawn = std::iter::once((None, geometry.frames.as_slice()));
        let simulated = simulation.into_iter().flat_map(|s| &s.stretches);
        let simulated = simulated.enumerate();
        let simulated = simulated.map(|(k, stretch)| (Some(k), stretch.frames.as_slice()));
        let (mut stretches, mut footprints) = (Vec::new(), Vec::new());
        let mut first = 0;
        let mut add = |stretch: Stretch<'a>| {
            footprints.push(Footprint::new(&stretch.vehicle, stretch.frames));
            let next = first + stretch.frames.len();
            stretches.push(Stretch { first, ..stretch });
            first = next;
            rest();
        };
        // Lo que el tractor dejó: en lo simulado, puede ser en un tramo anterior.
        let mut left = Vec::new();
        for (simulated, frames) in drawn.chain(simulated) {
            let (whole, alone) = uncoupled(&t.vehicle, frames);
            if let Some(last) = whole.last() {
                left = parked(&t.vehicle, last);
                add(Stretch {
                    simulated,
                    vehicle: Cow::Borrowed(&t.vehicle),
                    frames: whole,
                    first: 0,
                    back: None,
                });
            }
            let tractor = t.vehicle.without_trailers();
            let Some(tractor) = tractor.filter(|_| !alone.is_empty()) else {
                continue;
            };
            let back = comes_back(&tractor, alone, &left).map(|from| Back {
                left: left.clone(),
                from,
                footprint: Footprint::new(&tractor, &alone[from..]),
            });
            add(Stretch {
                simulated,
                vehicle: Cow::Owned(tractor),
                frames: alone,
                first: 0,
                back,
            });
        }
        Swept {
            footprint: Footprint::joined(footprints),
            stretches,
        }
    }

    /// De qué tramo es la postura `frame` de la huella, y cuál es de las suyas.
    fn stretch(&self, frame: usize) -> (&Stretch<'a>, usize) {
        let k = self.stretches.partition_point(|s| s.first <= frame);
        let stretch = &self.stretches[k.saturating_sub(1)];
        let last = stretch.frames.len() - 1;
        (stretch, (frame - stretch.first).min(last))
    }
}

/// Un trozo marcado de una línea, o un poste, que es un punto con su radio.
#[derive(Debug, Clone, PartialEq)]
struct Piece {
    points: Vec<Point>,
    radius: f64,
    /// La caja de sus puntos.
    bounds: [f64; 4],
}

impl Piece {
    fn new(points: Vec<Point>, radius: f64) -> Piece {
        Piece {
            bounds: boxed(&points),
            points,
            radius,
        }
    }

    /// Lo que mide de lado a lado, sin su radio.
    fn across(&self) -> f64 {
        let [x0, y0, x1, y1] = self.bounds;
        (x1 - x0).hypot(y1 - y0)
    }

    /// El radio del círculo que la marca (`Pen::ring`), con un trazo de `width` m.
    fn ring(&self, width: f64) -> f64 {
        self.across() / 2.0 + self.radius + width
    }

    /// Si una banda de `width` m se marca con ese círculo: es más chica que ella.
    fn is_small(&self, width: f64) -> bool {
        self.points.len() < 2 || self.across() < width
    }

    /// Lo que ocupa su marca de `width` m, por partes.
    fn marked(&self, width: f64) -> Vec<Rect> {
        if !self.is_small(width) {
            let sides = self.points.windows(2);
            return sides.map(|w| [w[0], w[1], w[1], w[0]]).collect();
        }
        let ([x0, y0, x1, y1], r) = (self.bounds, self.ring(width) + width / 2.0);
        let (x, y) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        vec![[
            (x - r, y - r),
            (x + r, y - r),
            (x + r, y + r),
            (x - r, y + r),
        ]]
    }

    /// Si por su caja no pueden compartir nada.
    fn apart(&self, other: &Piece) -> bool {
        let ([x0, y0, x1, y1], [u0, v0, u1, v1]) = (self.bounds, other.bounds);
        u0 > x1 + ON || x0 > u1 + ON || v0 > y1 + ON || y0 > v1 + ON
    }

    /// Si `marks` ya marca todo lo suyo: cada vértice, y cada lado en unos puntos.
    fn is_under(&self, marks: &[&Piece]) -> bool {
        let sides = self.points.windows(2).flat_map(|w| {
            let at = |t: f64| {
                (
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                )
            };
            [0.31, 0.5, 0.83].map(at)
        });
        let on = |p: Point| {
            let mut marks = marks.iter().filter(|mark| !mark.apart(self));
            marks.any(|mark| mark.points.contains(&p) || closest(&mark.points, p) <= ON)
        };
        self.points.iter().copied().chain(sides).all(on)
    }
}

/// Lo que dio comparar las líneas de unas capas con la huella.
#[derive(Default)]
struct Found {
    /// Dónde se leyó ([x mínimo, y mínimo, x máximo, y máximo], en metros).
    zone: [f64; 4],
    /// Si había alguna línea que comparar.
    any: bool,
    /// Lo que no se pudo comparar (`obstacles::Read`).
    unread: usize,
    missing: Vec<String>,
    unloaded: Vec<String>,
    touched: Vec<Piece>,
    near: Vec<Piece>,
    /// Lo más cerca que se pasa.
    nearest: Option<Nearest>,
}

impl Found {
    /// Suma lo que dio comparar con `lines` las posturas que siguen a `from`.
    fn add(&mut self, from: usize, check: Check, lines: &[Obstacle]) {
        let piece = |points: Vec<Point>| {
            // `Check` no dice el radio de un poste.
            let radius = match points.as_slice() {
                [_] => lines
                    .iter()
                    .filter(|line| line.points == points)
                    .fold(0.0, |most, post| post.radius.max(most)),
                _ => 0.0,
            };
            Piece::new(points, radius)
        };
        self.touched.extend(check.touched.into_iter().map(piece));
        self.near.extend(check.near.into_iter().map(piece));
        if let Some(mut nearest) = check.nearest {
            nearest.frame += from;
            if self
                .nearest
                .is_none_or(|old| nearest.distance < old.distance)
            {
                self.nearest = Some(nearest);
            }
        }
    }

    fn verdict(&self) -> Verdict {
        match (self.touched.is_empty(), self.near.is_empty()) {
            (false, _) => Verdict::Touches,
            (true, false) => Verdict::TooClose,
            (true, true) => Verdict::Clears,
        }
    }

    /// La distancia menor, si se puede dibujar: una que cumple, solo si no faltó nada
    /// por comparar.
    fn shown(&self) -> Option<Nearest> {
        let whole = self.unread == 0 && self.missing.is_empty() && self.unloaded.is_empty();
        let fails = self.verdict() != Verdict::Clears;
        self.nearest.filter(|_| self.any && (whole || fails))
    }
}

/// Cómo se pasa junto a unas líneas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Touches,
    /// A menos de la separación.
    TooClose,
    Clears,
}

impl Verdict {
    /// Su color (ACI): rojo, naranja o verde.
    fn color(self) -> Color {
        Color::Index(match self {
            Verdict::Touches => 1,
            Verdict::TooClose => 30,
            Verdict::Clears => 112,
        })
    }
}

/// A cuánto (m) de una marca ya queda marcado un punto.
const ON: f64 = 0.01;

/// A cuánto (m) pasa de `p` la línea `points`.
fn closest(points: &[Point], p: Point) -> f64 {
    let sides = points.windows(2).map(|w| {
        let (x, y) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        let long = (x * x + y * y).max(f64::MIN_POSITIVE);
        let part = ((p.0 - w[0].0) * x + (p.1 - w[0].1) * y) / long;
        let part = part.clamp(0.0, 1.0);
        (w[0].0 + x * part - p.0).hypot(w[0].1 + y * part - p.1)
    });
    sides.fold(f64::INFINITY, f64::min)
}

/// La caja de unos puntos: [x mínimo, y mínimo, x máximo, y máximo].
fn boxed(points: &[Point]) -> [f64; 4] {
    let (low, high) = (f64::INFINITY, f64::NEG_INFINITY);
    points.iter().fold([low, low, high, high], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    })
}

/// Compara las líneas de `layers` con lo que barren las ruedas o la carrocería
/// (`against`), a la separación `gap`. `None` sin capas.
///
/// Se leen las que quedan a no más de `MOST_GAP` de lo barrido. Si ahí no está la más
/// cercana, se lee más lejos hasta dar con ella: la distancia menor se dibuja siempre.
fn compare<D: Doc + ?Sized>(
    doc: &D,
    layers: &[String],
    meters_per_unit: f64,
    swept: &Swept,
    (against, gap): (Against, f64),
    rest: &dyn Fn(),
) -> Option<Found> {
    if layers.is_empty() {
        return None;
    }
    let [x0, y0, x1, y1] = swept.footprint.bounds();
    let mut reach = MOST_GAP;
    loop {
        let zone = [x0 - reach, y0 - reach, x1 + reach, y1 + reach];
        let read = obstacles::read(doc.document(), layers, meters_per_unit, zone);
        rest();
        let mut found = Found {
            zone,
            any: !read.lines.is_empty(),
            unread: read.unread,
            missing: read.missing,
            unloaded: read.unloaded,
            ..Found::default()
        };
        let check = |footprint: &Footprint, lines: &[Obstacle]| {
            let check = footprint.check_resting(against, lines, gap, rest);
            rest();
            check
        };
        found.add(0, check(&swept.footprint, &read.lines), &read.lines);
        let parked = found.any && against == Against::Body;
        for stretch in swept.stretches.iter().filter(|_| parked) {
            if let Some(back) = &stretch.back {
                let from = stretch.first + back.from;
                found.add(from, check(&back.footprint, &back.left), &back.left);
            }
        }
        let least = found.nearest.map_or(f64::INFINITY, |n| n.distance);
        if least <= reach || reach.is_infinite() {
            return Some(found);
        }
        reach = if least.is_finite() {
            // Otra más cercana que esa queda a menos de `least`.
            least + 1.0
        } else if reach < 1000.0 {
            1000.0
        } else {
            f64::INFINITY
        };
    }
}

// --- Lo que se dibuja ---

/// Lo que se dibuja de la revisión de una trayectoria.
#[derive(Default)]
pub struct Review {
    /// Lo que se halló en las soleras y en los obstáculos.
    found: Vec<Found>,
    /// Si las dos listas comparten alguna capa.
    shared: bool,
    labels: Vec<Label>,
    /// El contorno de la huella a la separación de los obstáculos, en metros.
    pub outline: Vec<Vec<Point>>,
    /// Las siluetas del vehículo donde pasa más cerca, cada una con el tramo de la
    /// simulación de que es, si no es de lo dibujado.
    pub silhouettes: Vec<(Option<usize>, PositionedPlan)>,
    /// Lo que no se pudo comparar, para la línea de comandos.
    pub errors: Vec<String>,
}

/// Compara `t` con lo que dice `clearance`, con lo que hay ahora en `doc`. `geometry`
/// y `simulation` son lo que se va a dibujar de ella, y `taken`, lo que ocupa lo que
/// va a llevar escrito, en metros.
pub fn review<D: Doc + ?Sized>(
    doc: &D,
    t: &Trajectory,
    clearance: &Clearance,
    geometry: &Geometry,
    simulation: Option<&Simulation>,
    taken: &[Rect],
) -> Review {
    let rest = || {
        let _ = doc.insunits();
    };
    let swept = Swept::of(t, geometry, simulation, &rest);
    let gaps = clearance.gaps;
    let kinds = [
        (&clearance.curbs, (Against::Wheels, gaps.curbs)),
        (&clearance.obstacles, (Against::Body, gaps.obstacles)),
    ];
    let found: Vec<Found> = kinds
        .into_iter()
        .filter_map(|(layers, how)| compare(doc, layers, t.meters_per_unit, &swept, how, &rest))
        .collect();
    let unread = unread(doc, clearance, t.meters_per_unit, &found);
    let errors = errors(&found, unread);
    if !found.iter().any(|found| found.any) {
        return Review {
            errors,
            ..Review::default()
        };
    }

    let simulated = simulation.iter().flat_map(|s| &s.stretches);
    let sweeps = simulated.map(|stretch| &stretch.sweep);
    let sweeps: Vec<&Sweep> = std::iter::once(&geometry.sweep).chain(sweeps).collect();
    let bodies: Vec<&[Vec<Point>]> = sweeps.iter().map(|sweep| sweep.body.as_slice()).collect();
    let mut silhouettes: Vec<(Option<usize>, PositionedPlan)> = Vec::new();
    let mut labels: Vec<Label> = Vec::new();
    let mut taken = taken.to_vec();
    let touched = found.iter().flat_map(|f| &f.touched).map(|p| (p, TOUCHED));
    let near = found.iter().flat_map(|f| &f.near).map(|p| (p, NEAR));
    let marked: Vec<(&Piece, f64)> = touched.chain(near).collect();
    for found in &found {
        let Some(nearest) = found.shown() else {
            continue;
        };
        let (stretch, frame) = swept.stretch(nearest.frame);
        let frame = &stretch.frames[frame];
        let taken_by = (&taken[..], &labels[..], &marked[..]);
        let label = Label::new(&nearest, found.verdict(), frame, taken_by, &bodies);
        taken.push(label.rect);
        labels.push(label);
        rest();
        let drawn = match stretch.simulated {
            None => &geometry.plans,
            Some(k) => &simulation.expect("un tramo simulado").stretches[k].plans,
        };
        let added = silhouettes
            .iter()
            .filter(|(of, _)| *of == stretch.simulated);
        let mut near = drawn.iter().chain(added.map(|(_, plan)| plan));
        if near.all(|plan| (plan.s - frame.s).abs() > STEP) {
            let plan = PositionedPlan::aside(&stretch.vehicle, frame);
            silhouettes.push((stretch.simulated, plan));
        }
    }

    let mut outlined = Vec::new();
    if clearance.outline && gaps.obstacles > 0.0 {
        let body = |rings: &[Vec<Point>]| Sweep {
            body: rings.to_vec(),
            ..Sweep::default()
        };
        // Y las ruedas que asoman, que se comparan con los obstáculos.
        let tyres = swept.footprint.tyres_outside(&rest);
        let others = bodies[1..].iter().copied().chain([tyres.as_slice()]);
        let both = others.fold(body(bodies[0]), |all, rings| {
            let both = sweep::joined(&all, &body(rings));
            rest();
            both
        });
        outlined = outline(&both.body, gaps.obstacles);
        rest();
    }
    Review {
        found,
        shared: clearance.shares(),
        labels,
        outline: outlined,
        silhouettes,
        errors,
    }
}

/// Cuántos objetos de las capas de `clearance` no se pudieron comparar. Si las dos
/// listas comparten alguna, se leen juntas para no contar dos veces lo que hay en
/// ella.
fn unread<D: Doc + ?Sized>(
    doc: &D,
    clearance: &Clearance,
    meters_per_unit: f64,
    found: &[Found],
) -> usize {
    let (curbs, obstacles) = (&clearance.curbs, &clearance.obstacles);
    if !clearance.shares() || found.iter().any(|found| found.unread == 0) {
        return found.iter().map(|found| found.unread).sum();
    }
    let corners = found.iter().flat_map(|found| {
        let [x0, y0, x1, y1] = found.zone;
        [(x0, y0), (x1, y1)]
    });
    let zone = boxed(&corners.collect::<Vec<_>>());
    let all = [&curbs[..], obstacles].concat();
    obstacles::read(doc.document(), &all, meters_per_unit, zone).unread
}

/// Lo que no se pudo comparar: las referencias sin cargar, las capas sin líneas y
/// cuántos objetos (`unread`). Lo que faltó en las dos listas se dice una vez.
fn errors(found: &[Found], unread: usize) -> Vec<String> {
    let mut errors: Vec<String> = Vec::new();
    for found in found {
        let unloaded = found.unloaded.iter();
        let unloaded = unloaded.map(|n| tr!("clearance", "xref-not-loaded", name = n.as_str()));
        let missing = found.missing.iter();
        let missing = missing.map(|l| tr!("clearance", "layer-missing", layer = l.as_str()));
        for error in unloaded.chain(missing) {
            if !errors.contains(&error) {
                errors.push(error);
            }
        }
    }
    if unread > 0 {
        errors.push(tr!("clearance", "unread", count = unread));
    }
    if !found.iter().any(|found| found.any) {
        errors.push(tr!("clearance", "no-lines"));
    }
    errors
}

/// Ancho (m) de la banda sobre lo que se toca, sobre lo que queda a menos de la
/// separación y del trazo de la distancia menor.
const TOUCHED: f64 = 0.15;
const NEAR: f64 = 0.08;
const STROKE: f64 = 0.04;
/// Alto del texto, en metros.
const TEXT_HEIGHT: f64 = 0.5;
/// Del trazo a su texto, en metros.
const LEADER: f64 = 1.0;
/// Cuánto se alarga cada vez, si el texto caería sobre la huella o sobre otro.
const NUDGE: f64 = 0.25;

/// La distancia `metres` como se escribe: al centímetro, hacia el lado seguro. Una
/// que pasa se queda corta, y una que se mete, larga. Antes se redondea al
/// milímetro, para que un muro dibujado a 0,30 m no quede a 0,29 por el cálculo.
fn safe(metres: f64) -> f64 {
    let millimetres = (metres * 1000.0).round();
    // El cero que se suma quita el signo de un «−0».
    (millimetres / 10.0).floor() / 100.0 + 0.0
}

/// Lo que se escribe de la distancia `metres`, en el idioma de lo que se dibuja: «0,33
/// m» o, si se mete, «-0,08 m». El signo es el guion, que tienen las fuentes de dibujo
/// de OCS; el menos tipográfico, no.
pub(crate) fn distance_text(metres: f64) -> String {
    crate::i18n::drawing(|| format!("{} m", crate::i18n::fixed(safe(metres), 2)))
}

/// La distancia menor, como se dibuja: un trazo entre los dos puntos y, hacia afuera
/// del vehículo, su texto.
#[derive(Debug, Clone, PartialEq)]
struct Label {
    color: Color,
    /// Los dos puntos: el del vehículo y el de la línea.
    ends: [Point; 2],
    /// Del trazo al texto.
    leader: [Point; 2],
    text: String,
    align: (TextHorizontalAlignment, TextVerticalAlignment),
    /// Lo que ocupa el texto.
    rect: Rect,
}

impl Label {
    /// El de `nearest`, en la postura `frame`, con el texto fuera de lo que barre la
    /// carrocería (`bodies`, los anillos de cada huella), sin encimarse con lo que
    /// ocupan los demás (`taken`) ni tacharse con los números ya puestos (`placed`). Tampoco
    /// va encima de una marca (`marked`, cada pieza con el ancho de la suya), si hay otro
    /// lugar.
    fn new(
        nearest: &Nearest,
        verdict: Verdict,
        frame: &Frame,
        (taken, placed, marked): (&[Rect], &[Label], &[(&Piece, f64)]),
        bodies: &[&[Vec<Point>]],
    ) -> Label {
        use TextHorizontalAlignment as H;
        use TextVerticalAlignment as V;
        let [near, far] = if nearest.distance > 0.0 {
            [nearest.on_vehicle, nearest.on_obstacle]
        } else {
            // Lo que se mete sale por el borde de la huella.
            [nearest.on_obstacle, nearest.on_vehicle]
        };
        // Hacia afuera; si los dos puntos son uno, desde la unidad más cercana.
        let away = |from: Point| {
            let (x, y) = (far.0 - from.0, far.1 - from.1);
            let long = x.hypot(y);
            (long > 1e-3).then(|| (x / long, y / long))
        };
        let gap = |p: Point| (far.0 - p.0).hypot(far.1 - p.1);
        let units = frame.units.iter().map(|unit| unit.axle);
        let unit = units.min_by(|a, b| gap(*a).total_cmp(&gap(*b)));
        let (x, y) = away(near).or_else(|| away(unit?)).unwrap_or((0.0, 1.0));
        let text = distance_text(nearest.distance);
        let width = CHAR_WIDTH * TEXT_HEIGHT * text.chars().count() as f64;
        // Una guía de `long` metros desde `from`, hacia (`x`, `y`).
        let place = |(from, (x, y)): (Point, (f64, f64)), long: f64| {
            let at = (from.0 + x * long, from.1 + y * long);
            let align = if x.abs() >= 0.5 {
                (if x > 0.0 { H::Left } else { H::Right }, V::Middle)
            } else {
                (H::Center, if y > 0.0 { V::Bottom } else { V::Top })
            };
            Label {
                color: verdict.color(),
                ends: [nearest.on_vehicle, nearest.on_obstacle],
                leader: [from, at],
                text: text.clone(),
                align,
                rect: text_rect(at, (0.0, align.0, align.1), TEXT_HEIGHT, width),
            }
        };
        let free = |label: &Label| {
            let (at, how) = (label.leader[1], (0.0, label.align.0, label.align.1));
            let apart = |other: &Rect| !rects_overlap(&label.rect, other);
            let outside = |rings: &&[Vec<Point>]| !text_touches(rings, at, how, TEXT_HEIGHT, width);
            taken.iter().all(apart) && bodies.iter().all(outside)
        };
        // Las marcas hasta donde llega el texto.
        let reach = LEADER + 64.0 * NUDGE + width + gap(near);
        let close = marked.iter().filter(|(piece, _)| {
            let [x0, y0, x1, y1] = piece.bounds;
            (x0 - far.0).max(far.0 - x1).max(y0 - far.1).max(far.1 - y1) < reach
        });
        let marks: Vec<Rect> = close.flat_map(|(piece, w)| piece.marked(*w)).collect();
        // Un trazo o una guía, como una caja sin ancho.
        let thin = |[a, b]: [Point; 2]| [a, b, b, a];
        let clean = |label: &Label| {
            let off = |mark: &Rect| !rects_overlap(&label.rect, mark);
            marks.iter().all(off)
                && placed.iter().all(|other| {
                    !rects_overlap(&other.rect, &thin(label.leader))
                        && !rects_overlap(&label.rect, &thin(other.leader))
                        && !rects_overlap(&label.rect, &thin(other.ends))
                })
        };
        let spots = |ways: &[(Point, (f64, f64))]| -> Vec<Label> {
            let longs = (0..64).map(|k| LEADER + NUDGE * f64::from(k));
            let all = longs.flat_map(|long| ways.iter().map(move |&way| (way, long)));
            all.map(|(way, long)| place(way, long)).collect()
        };
        // Lo que se pisa muy adentro puede quedar más cerca del otro costado.
        let sides = [(far, (x, y)), (near, (-x, -y))];
        let mut ways = sides.to_vec();
        if !placed.is_empty() {
            // Junto a otro número, también en diagonal.
            let (s, c) = 40f64.to_radians().sin_cos();
            let (left, right) = (
                (x * c - y * s, y * c + x * s),
                (x * c + y * s, y * c - x * s),
            );
            ways.extend([(far, left), (far, right)]);
        }
        let mut best = spots(&ways).into_iter();
        let best = best.find(|label| free(label) && clean(label));
        let spot = best.or_else(|| spots(&sides).into_iter().find(free));
        spot.unwrap_or_else(|| place(sides[0], LEADER))
    }
}

/// Dibujante de las marcas: pasa metros a coordenadas del dibujo y pone cada una en
/// `STEERLINE-CHOQUES`, con el id de su trayectoria.
struct Pen<'a> {
    id: &'a str,
    scale: f64,
    out: Vec<EntityType>,
}

impl Pen<'_> {
    /// Una polilínea por `vertices` (x, y y arco hasta el siguiente), de `width` m.
    fn band(&mut self, vertices: &[(f64, f64, f64)], closed: bool, width: f64, color: Color) {
        let mut line = LwPolyline::new();
        tag(&mut line.common, LAYER_CLASH, color, self.id);
        let at = |x: f64, y: f64| Vector2::new(x * self.scale, y * self.scale);
        line.vertices = vertices
            .iter()
            .map(|&(x, y, bulge)| LwVertex::with_bulge(at(x, y), bulge))
            .collect();
        line.is_closed = closed;
        line.constant_width = width * self.scale;
        self.out.push(EntityType::LwPolyline(line));
    }

    fn line(&mut self, points: &[Point], width: f64, color: Color) {
        let vertices: Vec<_> = points.iter().map(|&(x, y)| (x, y, 0.0)).collect();
        self.band(&vertices, false, width, color);
    }

    /// Un círculo alrededor del trozo `piece`.
    fn ring(&mut self, piece: &Piece, width: f64, color: Color) {
        let [x0, y0, x1, y1] = piece.bounds;
        let (x, y) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let radius = piece.ring(width);
        let circle = [(x - radius, y, 1.0), (x + radius, y, 1.0)];
        self.band(&circle, true, width, color);
    }

    /// El trozo `piece`, con una banda encima o, si es más chico que ella, un círculo
    /// alrededor.
    fn piece(&mut self, piece: &Piece, width: f64, color: Color) {
        if piece.is_small(width) {
            self.ring(piece, width, color);
        } else {
            self.line(&simplify(&piece.points, false), width, color);
        }
    }

    fn text(&mut self, label: &Label) {
        let [_, (x, y)] = label.leader;
        let anchor = Vector3::new(x * self.scale, y * self.scale, 0.0);
        let mut text = Text::with_value(label.text.clone(), anchor);
        text.height = TEXT_HEIGHT * self.scale;
        (text.horizontal_alignment, text.vertical_alignment) = label.align;
        text.alignment_point = Some(anchor);
        tag(&mut text.common, LAYER_CLASH, label.color, self.id);
        self.out.push(EntityType::Text(text));
    }
}

impl Review {
    /// Si se comparó algo: si no, no hay nada que dibujar.
    pub fn compared(&self) -> bool {
        self.found.iter().any(|found| found.any)
    }

    /// Las marcas de la trayectoria `id`, a `scale` unidades del dibujo por metro:
    /// lo que queda a menos de la separación, lo que se toca y las distancias menores.
    pub fn marks(&self, id: &str, scale: f64) -> Vec<EntityType> {
        let mut pen = Pen {
            id,
            scale,
            out: Vec::new(),
        };
        // Lo de una capa que está en las dos listas se marca una vez: donde queda bajo las
        // ruedas, casi siempre queda también bajo la carrocería. Donde ella solo le pasa
        // cerca, sigue rojo.
        let walls = self.found.iter().skip(1).filter(|_| self.shared);
        let red: Vec<&Piece> = walls.clone().flat_map(|f| &f.touched).collect();
        let orange = walls.flat_map(|f| &f.near);
        let both: Vec<&Piece> = red.iter().copied().chain(orange).collect();
        let (mut near, mut touched): (Vec<&Piece>, Vec<&Piece>) = (Vec::new(), Vec::new());
        for (k, found) in self.found.iter().enumerate() {
            let alone = |piece: &Piece, marks: &[&Piece]| k > 0 || !piece.is_under(marks);
            near.extend(found.near.iter().filter(|piece| alone(piece, &both)));
            touched.extend(found.touched.iter().filter(|piece| alone(piece, &red)));
        }
        for piece in near {
            // A los lados de lo que se toca suele quedar un poco que solo está cerca: no
            // lleva un círculo.
            let beside = |p: &Point| touched.iter().any(|hit| closest(&hit.points, *p) < TOUCHED);
            let small = piece.points.len() > 1 && piece.across() < NEAR;
            if small && piece.points.iter().any(beside) {
                pen.line(&piece.points, NEAR, Verdict::TooClose.color());
            } else {
                pen.piece(piece, NEAR, Verdict::TooClose.color());
            }
        }
        for piece in touched {
            pen.piece(piece, TOUCHED, Verdict::Touches.color());
        }
        for label in &self.labels {
            let [a, b] = label.ends;
            if (b.0 - a.0).hypot(b.1 - a.1) > 1e-3 {
                pen.line(&label.ends, STROKE, label.color);
            }
            pen.line(&label.leader, 0.0, label.color);
            pen.text(label);
        }
        pen.out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::doc::fake::FakeDoc;
    use crate::draw::{
        ensure_clearance_layer, LAYER_CLEARANCE, LAYER_MODEL, LAYER_SIMULATION, LAYER_VEHICLE,
    };
    use crate::edit::{apply, redraw, Change};
    use crate::store::{self, id_of};
    use codec::entities::{Circle, Insert, Line, UnknownEntity};
    use codec::tables::BlockRecord;
    use codec::types::LineWeight;
    use codec::{Document, Handle};
    use steerline_engine::free::{FreeSteer, Steering};
    use steerline_engine::path::{Click, Pose};
    use steerline_engine::simulation::SimulationOptions;

    // ---- Lo que hay en el dibujo ----

    pub(crate) fn put(doc: &mut FakeDoc, mut entity: EntityType, layer: &str) -> Handle {
        entity.common_mut().layer = layer.into();
        if !doc.doc.layers.contains(layer) {
            let mut new = codec::tables::Layer::new(layer);
            new.handle = doc.doc.allocate_handle();
            doc.doc.layers.add(new).unwrap();
        }
        doc.doc.add_entity(entity).unwrap()
    }

    pub(crate) fn wall(doc: &mut FakeDoc, layer: &str, a: Point, b: Point) -> Handle {
        let at = |p: Point| Vector3::new(p.0, p.1, 0.0);
        put(
            doc,
            EntityType::Line(Line::from_points(at(a), at(b))),
            layer,
        )
    }

    pub(crate) fn post(doc: &mut FakeDoc, layer: &str, (x, y): Point, radius: f64) -> Handle {
        let mut circle = Circle::new();
        circle.center = Vector3::new(x, y, 0.0);
        circle.radius = radius;
        put(doc, EntityType::Circle(circle), layer)
    }

    pub(crate) fn vehicle(id: &str) -> Vehicle {
        let mut all = steerline_engine::library::builtin().into_iter();
        all.find(|v| v.id == id).unwrap()
    }

    /// La trayectoria del vehículo `id`, en metros, que parte del origen hacia +X.
    pub(crate) fn path(id: &str, clicks: &[Point]) -> Trajectory {
        Trajectory {
            id: String::new(),
            version: store::FORMAT_VERSION,
            vehicle: vehicle(id),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: clicks.iter().map(|&(x, y)| Click { x, y }).collect(),
            steering: vec![Steering::Arc; clicks.len()],
            nodes: Vec::new(),
            trails: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        }
    }

    pub(crate) const BUS: &str = "yutong-e12";
    pub(crate) const TRUCK: &str = "aashto-wb-19";

    /// Medio ancho de la carrocería de `BUS`.
    pub(crate) fn side() -> f64 {
        vehicle(BUS).units[0].width / 2.0
    }

    /// Comparar con el muro, a 0,30 m, y nada más.
    pub(crate) fn walls() -> Clearance {
        Clearance {
            obstacles: vec!["MURO".into()],
            ..Clearance::default()
        }
    }

    fn drawn(doc: &mut FakeDoc, t: Trajectory, clearance: Clearance) -> Trajectory {
        let clearance = Some(clearance);
        let t = Trajectory { clearance, ..t };
        apply(doc, Change::New(t)).unwrap().unwrap()
    }

    // ---- Lo que se dibujó ----

    /// Las marcas de una trayectoria, en unidades del dibujo.
    #[derive(Debug, Default, PartialEq)]
    pub(crate) struct Marks {
        /// Las bandas: color, ancho y puntos.
        pub bands: Vec<(u8, f64, Vec<Point>)>,
        /// Los círculos: color, ancho, centro y radio.
        pub rings: Vec<(u8, f64, Point, f64)>,
        /// Las distancias: color, texto y los dos puntos.
        pub labels: Vec<(u8, String, Vec<Point>)>,
    }

    impl Marks {
        /// Lo que miden las bandas de color `color`, en total.
        pub fn long(&self, color: u8) -> f64 {
            let of = self.bands.iter().filter(|b| b.0 == color);
            of.flat_map(|b| b.2.windows(2))
                .map(|w| dist(w[0], w[1]))
                .sum()
        }

        pub fn texts(&self) -> Vec<(u8, &str)> {
            self.labels.iter().map(|l| (l.0, l.1.as_str())).collect()
        }
    }

    fn dist(a: Point, b: Point) -> f64 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    pub(crate) fn marks(doc: &Document, t: &Trajectory) -> Marks {
        let scale = 1.0 / t.meters_per_unit;
        let mut out = Marks::default();
        let mut strokes = Vec::new();
        for entity in t
            .entities
            .iter()
            .filter_map(|&h| doc.get_entity(Handle::new(h)))
        {
            let common = entity.common();
            if common.layer != LAYER_CLASH {
                continue;
            }
            assert_eq!(id_of(entity).as_deref(), Some(t.id.as_str()));
            let Color::Index(color) = common.color else {
                panic!("el color de una marca no depende de su capa: {common:?}");
            };
            match entity {
                EntityType::LwPolyline(p) => {
                    let points: Vec<Point> = p
                        .vertices
                        .iter()
                        .map(|v| (v.location.x, v.location.y))
                        .collect();
                    let width = p.constant_width;
                    if p.is_closed {
                        assert!(p.vertices.len() == 2 && p.vertices.iter().all(|v| v.bulge == 1.0));
                        let (a, b) = (points[0], points[1]);
                        let centre = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                        out.rings.push((color, width, centre, dist(a, b) / 2.0));
                    } else if (width - STROKE * scale).abs() < 1e-9 {
                        strokes.push(points);
                    } else if width > 0.0 {
                        out.bands.push((color, width, points));
                    }
                }
                EntityType::Text(text) => {
                    assert!((text.height - TEXT_HEIGHT * scale).abs() < 1e-9);
                    out.labels.push((color, text.value.clone(), Vec::new()));
                }
                other => panic!("{other:?}"),
            }
        }
        for (label, stroke) in out.labels.iter_mut().zip(strokes) {
            label.2 = stroke;
        }
        out
    }

    /// Cuántas siluetas lleva `t` en `layer`.
    fn silhouettes(doc: &Document, t: &Trajectory, layer: &str) -> usize {
        let of = t
            .entities
            .iter()
            .filter_map(|&h| doc.get_entity(Handle::new(h)));
        of.filter(|e| e.common().layer == layer).count()
    }

    fn close(a: f64, b: f64, by: f64) {
        assert!((a - b).abs() <= by, "{a} y no {b}");
    }

    // ---- Medir y marcar ----

    /// Un muro al costado de un recto, a tres distancias: pasa, pasa a menos de la
    /// separación y toca. La distancia sale siempre, con su color y al centímetro,
    /// hacia el lado seguro.
    #[test]
    fn a_wall_beside_the_path_is_measured_and_marked_in_its_color() {
        let run = |off: f64| {
            let mut doc = FakeDoc::with_insunits(6);
            let y = -side() - off;
            wall(&mut doc, "MURO", (10.0, y), (30.0, y));
            let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
            assert!(doc.errors.is_empty(), "{:?}", doc.errors);
            let marks = marks(&doc.doc, &t);
            assert!(marks.rings.is_empty(), "{marks:?}");
            assert_eq!(marks.labels.len(), 1);
            (marks, y)
        };
        let (passes, y) = run(0.509);
        assert_eq!(passes.texts(), [(112, "0,50 m")]);
        assert!(passes.bands.is_empty());
        let ends = &passes.labels[0].2;
        close(ends[0].1, -side(), 1e-3);
        close(ends[1].1, y, 1e-3);
        close(ends[0].0, ends[1].0, 1e-3);

        let (near, y) = run(0.257);
        assert_eq!(near.texts(), [(30, "0,25 m")]);
        assert_eq!(near.bands.len(), 1, "{near:?}");
        assert_eq!((near.bands[0].0, near.bands[0].1), (30, 0.08));
        close(near.long(30), 20.0, 0.05);
        assert!(near.bands[0].2.iter().all(|p| (p.1 - y).abs() < 1e-6));

        let (hit, y) = run(-0.113);
        assert_eq!(hit.texts(), [(1, "-0,12 m")]);
        assert_eq!((hit.bands[0].0, hit.bands[0].1), (1, 0.15));
        close(hit.long(1), 20.0, 0.05);
        assert_eq!(hit.long(30), 0.0);
        let ends = &hit.labels[0].2;
        close(ends[0].1, -side(), 1e-3);
        close(ends[1].1, y, 1e-3);
    }

    /// Una distancia se escribe al centímetro, y nunca mejor de lo que es: una que
    /// pasa se queda corta y una que se mete, larga. Lo que se aparta del centímetro
    /// menos de medio milímetro es del cálculo.
    #[test]
    fn a_distance_is_written_on_the_safe_side() {
        for (metres, want) in [
            (0.339, 0.33),
            (0.33, 0.33),
            (0.3, 0.3),
            (0.299_999_9, 0.3),
            (0.2996, 0.3),
            (0.2994, 0.29),
            (0.0094, 0.0),
            (-0.08, -0.08),
            (-0.0804, -0.08),
            (-0.081, -0.09),
            (-0.001, -0.01),
            (12.0, 12.0),
        ] {
            assert_eq!(safe(metres), want, "{metres}");
        }
        for zero in [0.0, -0.0, 0.0003, -0.0003] {
            assert_eq!(crate::i18n::fixed(safe(zero), 2), "0,00", "{zero}");
        }
    }

    /// Una solera se mide desde las ruedas y un muro desde la carrocería: la misma
    /// línea, en las dos listas, da dos distancias, y sus textos no se enciman.
    #[test]
    fn a_curb_is_measured_from_the_wheels_and_a_wall_from_the_body() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = path(BUS, &[(40.0, 0.0)]);
        // Las ruedas, 0,20 m por dentro del costado.
        let tyre = side() - 0.2;
        let unit = &mut t.vehicle.units[0];
        for axle in unit.steer_axle.iter_mut().chain([&mut unit.rear_axle]) {
            axle.tyre_width = 0.3;
            axle.track = 2.0 * tyre - 0.3;
        }
        let y = -side() + 0.1;
        wall(&mut doc, "SOLERA", (10.0, y), (30.0, y));
        let both = Clearance {
            curbs: vec!["SOLERA".into()],
            obstacles: vec!["SOLERA".into()],
            ..Clearance::default()
        };
        let t = drawn(&mut doc, t, both);
        let marks = marks(&doc.doc, &t);
        assert_eq!(marks.texts(), [(112, "0,10 m"), (1, "-0,10 m")]);
        close(marks.labels[0].2[0].1, -tyre, 1e-3);
        close(marks.labels[1].2[0].1, -side(), 1e-3);
        close(marks.long(1), 20.0, 0.05);
        let texts = texts(&doc.doc, &t);
        assert!(!rects_overlap(&texts[0], &texts[1]), "{texts:?}");
        // Con una separación a la solera, también se marca donde queda cerca.
        let gaps = Gaps {
            curbs: 0.15,
            ..Gaps::default()
        };
        let clearance = Clearance {
            curbs: vec!["SOLERA".into()],
            gaps,
            ..Clearance::default()
        };
        let t = drawn(&mut doc, path_like(&t), clearance);
        let marks = super::tests::marks(&doc.doc, &t);
        assert_eq!(marks.texts(), [(30, "0,10 m")]);
        close(marks.long(30), 20.0, 0.05);
    }

    /// El texto va fuera de lo que barre la carrocería, dibujada o simulada, donde lo
    /// taparían las siluetas: la guía se alarga lo que haga falta, y sale por el lado
    /// del trazo que la deje más corta. Un tracto que dobla a la derecha pisa la solera
    /// con las ruedas del semirremolque, muy adentro de su huella.
    #[test]
    fn the_text_goes_outside_the_swept_path() {
        let mut t = path(TRUCK, &[(18.0, 0.0), (32.0, -14.0), (32.0, -36.0)]);
        t.steering = vec![Steering::Geometric { radius: None }; 3];
        let corner = [(-15.0, -2.2), (22.0, -2.2), (28.0, -8.2), (28.0, -45.0)];
        for speed in [None, Some(15.0)] {
            t.simulation = speed.map(|speed_kmh| FreeSteer {
                speed_kmh,
                ..FreeSteer::default()
            });
            let geometry = Geometry::of(&t);
            let simulation = t.simulation.map(|s| Simulation::of(&t, &s).unwrap());
            let stretches = simulation.iter().flat_map(|s| &s.stretches);
            let sweeps: Vec<&Sweep> = stretches
                .map(|s| &s.sweep)
                .chain([&geometry.sweep])
                .collect();
            for sides in [&corner[..], &corner[..2], &corner[1..3], &corner[2..]] {
                let mut doc = FakeDoc::with_insunits(6);
                for side in sides.windows(2) {
                    wall(&mut doc, "SOLERA", side[0], side[1]);
                }
                let clearance = Clearance {
                    curbs: vec!["SOLERA".into()],
                    ..Clearance::default()
                };
                let t = drawn(&mut doc, t.clone(), clearance);
                let found = marks(&doc.doc, &t);
                assert_eq!(found.labels[0].0, 1, "{sides:?}: {found:?}");
                let [rect] = texts(&doc.doc, &t)[..] else {
                    panic!("{sides:?}: un texto");
                };
                for sweep in &sweeps {
                    for corner in rect {
                        assert!(!inside(&sweep.body, corner), "{sides:?}: {rect:?}");
                    }
                }
                let end = found.labels[0].2[0];
                let away = rect.iter().map(|&p| dist(p, end)).fold(f64::MAX, f64::min);
                assert!(away < 6.0, "{sides:?}: a {away} m");
            }
        }
    }

    /// Donde la solera y los bolardos que tiene detrás salen peor en el mismo lugar, como en
    /// una esquina, los dos números van uno junto al otro, y la guía de uno no tacha el otro.
    #[test]
    fn no_leader_goes_over_the_other_distance() {
        let round = |r: f64, k: u32| {
            let (s, c) = (f64::from(k) * std::f64::consts::PI / 20.0).sin_cos();
            (4.0 + r * c, -6.0 + r * s)
        };
        for back in [0.3, 0.55, 0.9, 1.4] {
            let mut doc = FakeDoc::with_insunits(6);
            let mut curb = vec![(-35.0, 0.0)];
            curb.extend((0..=10).rev().map(|k| round(6.0, k)));
            curb.push((10.0, -36.0));
            for side in curb.windows(2) {
                wall(&mut doc, "SOLERA", side[0], side[1]);
            }
            for k in 1..10 {
                post(&mut doc, "BOLARDOS", round(6.0 - back, k), 0.1);
            }
            let clicks = [(3.0, 2.6), (12.2, -8.0), (12.0, -28.0)];
            let mut t = path("redevu-camion-2-ejes", &clicks);
            (t.start.x, t.start.y) = (-28.0, 1.9);
            t.steering = vec![Steering::Waypoint { radius: None }; 3];
            let clearance = Clearance {
                curbs: vec!["SOLERA".into()],
                obstacles: vec!["BOLARDOS".into()],
                ..Clearance::default()
            };
            let t = drawn(&mut doc, t, clearance);
            let found = texts(&doc.doc, &t);
            assert_eq!(found.len(), 2, "{back}");
            let of = t.entities.iter();
            let lines = of.filter_map(|&h| match doc.doc.get_entity(Handle::new(h))? {
                EntityType::LwPolyline(line)
                    if line.common.layer == LAYER_CLASH && line.constant_width < STROKE + 1e-9 =>
                {
                    let ends: Vec<Point> = line
                        .vertices
                        .iter()
                        .map(|v| (v.location.x, v.location.y))
                        .collect();
                    Some([ends[0], ends[1]])
                }
                _ => None,
            });
            let lines: Vec<[Point; 2]> = lines.collect();
            assert_eq!(lines.len(), 4, "{back}: dos trazos y dos guías");
            for rect in &found {
                for [a, b] in &lines {
                    // Su propia guía llega hasta él.
                    let own = near(&[rect.to_vec()], *b, 1e-6);
                    let over = (0..=40).any(|k| {
                        let t = f64::from(k) / 40.0;
                        let p = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                        inside(&[rect.to_vec()], p)
                    });
                    assert!(own || !over, "{back}: {rect:?} y {a:?} {b:?}");
                }
            }
        }
    }

    /// Ni se escribe un número encima de una marca, que es de su mismo color: el de la
    /// solera de una esquina no va sobre los bolardos que tiene detrás, ni el de un poste
    /// sobre la reja que también quedó cerca.
    #[test]
    fn no_distance_goes_over_a_mark() {
        let clean = |doc: &Document, t: &Trajectory, what: &str| {
            let found = marks(doc, t);
            for rect in texts(doc, t) {
                for (_, width, (x, y), radius) in &found.rings {
                    let r = radius + width / 2.0;
                    let ring = [
                        (x - r, y - r),
                        (x + r, y - r),
                        (x + r, y + r),
                        (x - r, y + r),
                    ];
                    assert!(!rects_overlap(&rect, &ring), "{what}: {rect:?}, un círculo");
                }
                for (_, _, points) in &found.bands {
                    for side in points.windows(2) {
                        let side = [side[0], side[1], side[1], side[0]];
                        assert!(!rects_overlap(&rect, &side), "{what}: {rect:?}, una banda");
                    }
                }
            }
        };
        let round = |r: f64, degrees: f64| {
            let (s, c) = degrees.to_radians().sin_cos();
            (4.0 + r * c, -6.0 + r * s)
        };
        for back in [0.6, 0.8] {
            for (from, every) in [(0.0, 9.0), (5.0, 13.0), (0.0, 15.0), (4.0, 17.0)] {
                let mut doc = FakeDoc::with_insunits(6);
                let mut curb = vec![(-35.0, 0.0)];
                curb.extend((0..=10).rev().map(|k| round(6.0, 9.0 * f64::from(k))));
                curb.push((10.0, -36.0));
                for side in curb.windows(2) {
                    wall(&mut doc, "SOLERA", side[0], side[1]);
                }
                for k in 0..=((90.0 - from) / every) as u32 {
                    let at = round(6.0 - back, from + every * f64::from(k));
                    post(&mut doc, "BOLARDOS", at, 0.1);
                }
                let clicks = [(4.0, 3.2), (13.4, -7.0), (13.2, -28.0)];
                let mut t = path("redevu-camion-2-ejes", &clicks);
                (t.start.x, t.start.y) = (-28.0, 2.0);
                t.steering = vec![Steering::Waypoint { radius: None }; 3];
                let clearance = Clearance {
                    curbs: vec!["SOLERA".into()],
                    obstacles: vec!["BOLARDOS".into()],
                    ..Clearance::default()
                };
                let t = drawn(&mut doc, t, clearance);
                clean(&doc.doc, &t, &format!("bolardos a {back} m, cada {every}°"));
            }
        }
        // Un poste a 0,20 m y, detrás, una reja a distintas distancias.
        for k in 0..12 {
            let mut doc = FakeDoc::with_insunits(6);
            post(&mut doc, "MURO", (20.0, side() + 0.3), 0.1);
            let y = side() + 0.8 + 0.1 * f64::from(k);
            wall(&mut doc, "MURO", (10.0, y), (30.0, y));
            let mut clearance = walls();
            clearance.gaps.obstacles = 2.0;
            let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
            clean(&doc.doc, &t, &format!("una reja en {y}"));
        }
    }

    /// El texto de la distancia tampoco tapa la ficha del vehículo, ni los rótulos de una
    /// esquina ni las velocidades del perfil, que ya estaban ahí: se corre como si fueran
    /// la huella.
    #[test]
    fn the_text_does_not_cover_what_the_path_already_has_written() {
        use crate::template::{template_clicks, written, Template};
        let own = |doc: &Document, t: &Trajectory| -> Vec<EntityType> {
            let of = t.entities.iter();
            of.filter_map(|&h| doc.get_entity(Handle::new(h)).cloned())
                .collect()
        };
        let clear = |doc: &Document, t: &Trajectory, what: &str| {
            let [distance] = texts(doc, t)[..] else {
                panic!("{what}: un texto");
            };
            let (sheet, others): (Vec<_>, Vec<_>) = own(doc, t)
                .into_iter()
                .filter(|e| e.common().layer != LAYER_CLASH)
                .partition(|e| e.common().layer == crate::draw::LAYER_STAMP);
            let sheet = crate::stamp::area(&sheet, 1.0);
            let others = written(&others, 1.0);
            assert!(
                sheet.is_some() || others.len() > 3,
                "{what}: nada que tapar"
            );
            for rect in others.iter().chain(&sheet) {
                assert!(!rects_overlap(&distance, rect), "{what}: {distance:?}");
            }
        };
        // La ficha, donde iría el texto.
        let y = side() + 0.5;
        for at in [(9.0, y + 1.0), (5.0, y + 0.2), (-3.0, y - 2.0)] {
            let mut doc = FakeDoc::with_insunits(6);
            wall(&mut doc, "MURO", (10.0, y), (30.0, y));
            let mut t = path(BUS, &[(40.0, 0.0)]);
            t.stamp = Some(Click { x: at.0, y: at.1 });
            let t = drawn(&mut doc, t, walls());
            clear(&doc.doc, &t, &format!("la ficha en {at:?}"));
        }
        // Un poste por fuera del giro, a la vuelta de todos sus rótulos.
        let corner = Template {
            corner: true,
            entry: Some(9.0),
            exit: Some(4.5),
            ..Template::default()
        };
        let mut t = path(BUS, &[]);
        let clicks = template_clicks(&t.vehicle, t.start, &corner);
        t.set_steps(clicks.into_iter().map(|c| (c, Steering::Arc)).collect());
        t.template = Some(corner);
        let body = Geometry::of(&t).sweep.body;
        let turn = body[0].iter().step_by(body[0].len() / 90);
        for &(x, y) in turn {
            let mut doc = FakeDoc::with_insunits(6);
            post(&mut doc, "MURO", (x, y), 0.05);
            let t = drawn(&mut doc, t.clone(), walls());
            clear(&doc.doc, &t, &format!("un poste en ({x}, {y})"));
        }
        // Y las velocidades, al costado del recorrido.
        for x in 0..12 {
            let x = 15.0 + 0.5 * f64::from(x);
            let mut doc = FakeDoc::with_insunits(6);
            wall(&mut doc, "MURO", (x, y), (x + 0.1, y));
            let mut t = path(BUS, &[(40.0, 0.0)]);
            t.profile = Some(crate::profile::Profile {
                settings: steerline_engine::speed::SpeedSettings::default(),
                marks_every: 10.0,
                at: Click { x: 0.0, y: -40.0 },
            });
            let t = drawn(&mut doc, t, walls());
            clear(&doc.doc, &t, &format!("un muro en {x}"));
        }
    }

    /// `t`, para dibujarla otra vez.
    fn path_like(t: &Trajectory) -> Trajectory {
        Trajectory {
            entities: Vec::new(),
            ..t.clone()
        }
    }

    /// Lo que ocupan los textos de las distancias de `t`.
    fn texts(doc: &Document, t: &Trajectory) -> Vec<Rect> {
        let of = t
            .entities
            .iter()
            .filter_map(|&h| doc.get_entity(Handle::new(h)));
        of.filter_map(|e| match e {
            EntityType::Text(x) if x.common.layer == LAYER_CLASH => {
                let at = x.alignment_point.unwrap();
                let align = (x.rotation, x.horizontal_alignment, x.vertical_alignment);
                let width = CHAR_WIDTH * x.height * x.value.chars().count() as f64;
                Some(text_rect((at.x, at.y), align, x.height, width))
            }
            _ => None,
        })
        .collect()
    }

    /// Un poste es más chico que la banda: lleva un círculo alrededor, rojo si se toca
    /// y naranja si queda cerca. Se mide desde su borde.
    #[test]
    fn a_post_gets_a_ring_around_it() {
        for (off, color, width, text) in [(-0.5, 1, 0.15, "-0,60 m"), (0.25, 30, 0.08, "0,15 m")] {
            let mut doc = FakeDoc::with_insunits(6);
            let at = (20.0, side() + off);
            post(&mut doc, "MURO", at, 0.1);
            let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
            let marks = marks(&doc.doc, &t);
            assert_eq!(marks.texts(), [(color, text)]);
            assert!(marks.bands.is_empty(), "{marks:?}");
            let [(c, w, centre, radius)] = marks.rings[..] else {
                panic!("{marks:?}");
            };
            assert_eq!((c, w), (color, width));
            assert!(dist(centre, at) < 1e-6, "{centre:?}");
            close(radius, 0.1 + width, 1e-9);
        }
    }

    /// Una línea que apenas se toca también lleva un círculo, porque su banda no se
    /// vería; lo que queda cerca a los lados de lo que se toca, no.
    #[test]
    fn a_short_touch_gets_a_ring_and_its_sides_do_not() {
        let mut doc = FakeDoc::with_insunits(6);
        // De través, entra 5 cm por el costado.
        wall(&mut doc, "MURO", (20.0, side() - 0.05), (20.0, 5.0));
        let gaps = Gaps {
            obstacles: 0.05,
            ..Gaps::default()
        };
        let clearance = Clearance { gaps, ..walls() };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
        let marks = marks(&doc.doc, &t);
        assert_eq!(marks.texts(), [(1, "-0,05 m")]);
        assert_eq!(marks.rings.len(), 1, "{marks:?}");
        assert_eq!(marks.rings[0].0, 1);
        close(marks.long(30), 0.05, 0.04);
    }

    /// La distancia menor sale siempre, también si lo más cercano queda lejos: hay que
    /// buscarlo más allá de donde se lee primero, y dar el que de verdad es.
    #[test]
    fn the_smallest_distance_is_given_however_far_it_is() {
        let mut doc = FakeDoc::with_insunits(6);
        wall(
            &mut doc,
            "MURO",
            (0.0, 80.0 + side()),
            (40.0, 80.0 + side()),
        );
        wall(
            &mut doc,
            "MURO",
            (0.0, -60.5 - side()),
            (40.0, -60.5 - side()),
        );
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
        assert_eq!(marks(&doc.doc, &t).texts(), [(112, "60,50 m")]);

        // Un poste en la esquina de lo que se lee primero, a 12,7 m, no esconde un muro
        // más cercano que quedó fuera.
        let mut doc = FakeDoc::with_insunits(6);
        let front = vehicle(BUS).units[0].front_overhang;
        post(&mut doc, "MURO", (40.0 + front + 9.0, side() + 9.0), 0.05);
        let y = side() + 11.0;
        wall(&mut doc, "MURO", (0.0, y), (40.0, y));
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
        assert_eq!(marks(&doc.doc, &t).texts(), [(112, "11,00 m")]);
    }

    /// Las marcas de un dibujo en milímetros, y las de uno en coordenadas de
    /// topografía, son las mismas.
    #[test]
    fn the_marks_follow_the_units_and_the_place_of_the_drawing() {
        let marked = |k: f64, (x, y): Point| {
            let mut doc = FakeDoc::with_insunits(if k == 1.0 { 6 } else { 4 });
            let at = |p: Point| ((p.0 + x) * k, (p.1 + y) * k);
            let y0 = side() - 0.113;
            wall(&mut doc, "MURO", at((10.0, y0)), at((30.0, y0)));
            post(&mut doc, "MURO", at((20.0, -side())), 0.1 * k);
            let mut t = path(BUS, &[(40.0 + x, y)]);
            (t.start.x, t.start.y) = (x, y);
            t.meters_per_unit = 1.0 / k;
            let t = drawn(&mut doc, t, walls());
            let back = |p: &Point| (p.0 / k - x, p.1 / k - y);
            let mut marks = marks(&doc.doc, &t);
            for band in &mut marks.bands {
                band.1 /= k;
                band.2 = band.2.iter().map(back).collect();
            }
            for ring in &mut marks.rings {
                *ring = (ring.0, ring.1 / k, back(&ring.2), ring.3 / k);
            }
            marks
        };
        let here = marked(1.0, (0.0, 0.0));
        assert_eq!(here.texts(), [(1, "-0,12 m")]);
        assert_eq!((here.bands.len(), here.rings.len()), (1, 1));
        for there in [
            marked(1000.0, (0.0, 0.0)),
            marked(1.0, (345_678.0, 6_298_765.0)),
        ] {
            assert_eq!(there.texts(), here.texts());
            close(there.long(1), here.long(1), 0.05);
            close(there.bands[0].1, here.bands[0].1, 1e-9);
            let (a, b) = (&there.rings[0], &here.rings[0]);
            assert!(dist(a.2, b.2) < 1e-6, "{a:?} {b:?}");
            close(a.3, b.3, 1e-6);
        }
    }

    // ---- La silueta, la holgura y las capas ----

    /// Donde pasa más cerca se dibuja la silueta del vehículo, con las de los clics;
    /// si ya hay una ahí, no se repite. No lleva modelo 3D.
    #[test]
    fn the_vehicle_is_drawn_where_it_passes_closest() {
        let shapes = |at: f64| {
            let mut doc = FakeDoc::with_insunits(6);
            let y = side() + 0.4;
            wall(&mut doc, "MURO", (at, y), (at + 0.3, y));
            let mut t = path(BUS, &[(40.0, 0.0)]);
            t.model_3d = true;
            let plain = apply(&mut doc, Change::New(t)).unwrap().unwrap();
            let models = silhouettes(&doc.doc, &plain, LAYER_MODEL);
            assert!(models > 0);
            let clearance = Some(walls());
            let t = redraw(&mut doc, &Trajectory { clearance, ..plain }).unwrap();
            assert_eq!(marks(&doc.doc, &t).texts(), [(112, "0,40 m")]);
            assert_eq!(silhouettes(&doc.doc, &t, LAYER_MODEL), models);
            let lines = Geometry::of(&t).plans[0].paths.len();
            silhouettes(&doc.doc, &t, LAYER_VEHICLE) / lines
        };
        assert_eq!(shapes(20.0), 3, "al partir, al llegar y ahí");
        // Un muro al que el frente llega recién al detenerse.
        let front = vehicle(BUS).units[0].front_overhang;
        assert_eq!(shapes(40.0 + front - 0.02), 2);
    }

    /// La holgura es el contorno de la huella a la separación de los obstáculos, sin
    /// quedar nunca más cerca, de trazos y en su propia capa.
    #[test]
    fn the_outline_goes_at_the_clearance_on_its_own_layer() {
        let gaps = Gaps {
            obstacles: 0.5,
            ..Gaps::default()
        };
        let clearance = Clearance {
            outline: true,
            gaps,
            ..walls()
        };
        for (k, insunits) in [(1.0, 6), (1000.0, 4)] {
            let mut doc = FakeDoc::with_insunits(insunits);
            wall(&mut doc, "MURO", (0.0, 9.0 * k), (40.0 * k, 9.0 * k));
            let mut t = path(BUS, &[(40.0, 0.0)]);
            t.meters_per_unit = 1.0 / k;
            let t = drawn(&mut doc, t, clearance.clone());
            let of = t
                .entities
                .iter()
                .filter_map(|&h| doc.doc.get_entity(Handle::new(h)));
            let rings: Vec<&LwPolyline> = of
                .filter_map(|e| match e {
                    EntityType::LwPolyline(p) if p.common.layer == LAYER_CLEARANCE => Some(p),
                    _ => None,
                })
                .collect();
            let [ring] = rings[..] else {
                panic!("un anillo: {}", rings.len());
            };
            assert!(ring.is_closed && ring.vertices.len() > 8);
            assert_eq!(ring.common.color, Color::ByLayer);
            assert_eq!(ring.common.line_weight, LineWeight::ByLayer);
            let points: Vec<Point> = ring
                .vertices
                .iter()
                .map(|v| (v.location.x / k, v.location.y / k))
                .collect();
            let [x0, y0, x1, y1] = boxed(&points);
            let unit = &t.vehicle.units[0];
            close(y1, side() + 0.5, 0.005);
            close(y0, -side() - 0.5, 0.005);
            close(x1, 40.0 + unit.front_overhang + 0.5, 0.005);
            assert!(y1 >= side() + 0.5 && y0 <= -side() - 0.5, "{y0} {y1}");
            let back = unit.front_overhang - unit.length;
            close(x0, back - 0.5, 0.005);
            // Trazos de 1 m, con la capa en el tipo de línea de trazos de OCS.
            let layer = doc.doc.layers.get(LAYER_CLEARANCE).unwrap();
            assert_eq!(
                (layer.color, layer.line_type.as_str()),
                (Color::Index(112), "DASHED")
            );
            assert_eq!(ring.common.linetype, LwPolyline::new().common.linetype);
            close(ring.common.linetype_scale * 12.7, k, 1e-9);
            // Y seguidos de un vértice al otro: en una curva los lados son más cortos que
            // un trazo, y empezando en cada uno se vería continua.
            assert!(ring.plinegen);
        }
        // Con separación 0 sería el de la huella: no se dibuja, ni su capa.
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (0.0, 9.0), (40.0, 9.0));
        let gaps = Gaps {
            obstacles: 0.0,
            ..Gaps::default()
        };
        let none = Clearance { gaps, ..clearance };
        drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), none);
        assert!(!doc.doc.layers.contains(LAYER_CLEARANCE));
    }

    /// La holgura de una trayectoria simulada rodea sus dos huellas.
    #[test]
    fn the_outline_goes_around_both_footprints_of_a_simulated_path() {
        let mut t = path(BUS, &[(20.0, 0.0), (45.0, 25.0)]);
        t.steering = vec![Steering::Geometric { radius: None }; 2];
        t.simulation = Some(FreeSteer {
            speed_kmh: 40.0,
            ..FreeSteer::default()
        });
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (0.0, -9.0), (40.0, -9.0));
        let clearance = Clearance {
            outline: true,
            gaps: Gaps {
                obstacles: 0.5,
                ..Gaps::default()
            },
            ..walls()
        };
        let t = drawn(&mut doc, t, clearance);
        let of = t
            .entities
            .iter()
            .filter_map(|&h| doc.doc.get_entity(Handle::new(h)));
        let rings = of.filter_map(|e| match e {
            EntityType::LwPolyline(p) if p.common.layer == LAYER_CLEARANCE => {
                let points = p.vertices.iter().map(|v| (v.location.x, v.location.y));
                Some(points.collect())
            }
            _ => None,
        });
        let rings: Vec<Vec<Point>> = rings.collect();
        let simulation = Simulation::of(&t, &t.simulation.unwrap()).unwrap();
        let drawn = Geometry::of(&t).sweep;
        let simulated = simulation.stretches.iter().map(|s| &s.sweep);
        for sweep in simulated.chain([&drawn]) {
            for p in sweep.body.iter().flatten().step_by(5) {
                assert!(inside(&rings, *p) && !near(&rings, *p, 0.49), "{p:?}");
            }
        }
    }

    /// La holgura rodea también las ruedas que asoman de la carrocería, que se comparan
    /// con los obstáculos como ella: un muro justo afuera de la línea cumple.
    #[test]
    fn the_outline_goes_around_the_wheels_that_stick_out() {
        let bus = "aashto-bus-14";
        let unit = vehicle(bus).units[0].clone();
        let axle = unit.steer_axle.unwrap();
        let wheel = (axle.track + axle.tyre_width) / 2.0;
        assert!(wheel > unit.width / 2.0 + 0.2);
        let clearance = Clearance {
            outline: true,
            ..walls()
        };
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (0.0, wheel + 0.32), (40.0, wheel + 0.32));
        let t = drawn(&mut doc, path(bus, &[(40.0, 0.0)]), clearance);
        assert_eq!(marks(&doc.doc, &t).texts(), [(112, "0,32 m")]);
        let of = t
            .entities
            .iter()
            .filter_map(|&h| doc.doc.get_entity(Handle::new(h)));
        let rings = of.filter_map(|e| match e {
            EntityType::LwPolyline(p) if p.common.layer == LAYER_CLEARANCE => Some(p),
            _ => None,
        });
        let points = rings.flat_map(|p| p.vertices.iter());
        let points: Vec<Point> = points.map(|v| (v.location.x, v.location.y)).collect();
        let [_, y0, _, y1] = boxed(&points);
        close(y0, -wheel - 0.3, 0.005);
        close(y1, wheel + 0.3, 0.005);
    }

    /// Los trazos miden 1 m como los muestra OCS: con la escala de tipos de línea del
    /// dibujo y, si MSLTSCALE no es 0, con su escala de anotación. Sin un tipo de línea
    /// de trazos en la capa, nada que escalar.
    #[test]
    fn the_dashes_of_the_outline_measure_a_metre_as_shown() {
        let ring = vec![vec![(0.0, 0.0), (9.0, 0.0), (9.0, 9.0)]];
        let scale = |doc: &FakeDoc| {
            let pen = crate::style::Pen::default();
            let made = crate::draw::clearance_entities(&doc.doc, &ring, &pen, "T1", 1.0);
            made[0].common().linetype_scale
        };
        let mut doc = FakeDoc::with_insunits(6);
        ensure_clearance_layer(&mut doc);
        close(scale(&doc), 1.0 / 12.7, 1e-12);
        doc.doc.header.linetype_scale = 0.05;
        close(scale(&doc), 1.0 / 12.7 / 0.05, 1e-9);
        doc.doc.header.annotation_scale_value = 0.005;
        close(scale(&doc), 0.005 / 12.7 / 0.05, 1e-9);
        assert!(doc.doc.set_drawing_variable("MSLTSCALE", "0"));
        close(scale(&doc), 1.0 / 12.7 / 0.05, 1e-9);
        doc.doc.layers.get_mut(LAYER_CLEARANCE).unwrap().line_type = "Continuous".into();
        assert_eq!(scale(&doc), 1.0);
    }

    /// Las dos capas nuevas se crean solo cuando hay algo que poner en ellas.
    #[test]
    fn the_layers_are_created_only_when_needed() {
        let has =
            |doc: &FakeDoc| [LAYER_CLASH, LAYER_CLEARANCE].map(|l| doc.doc.layers.contains(l));
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (0.0, 9.0), (40.0, 9.0));
        let t = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])))
            .unwrap()
            .unwrap();
        assert_eq!(
            (has(&doc), marks(&doc.doc, &t)),
            ([false; 2], Marks::default())
        );
        drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
        assert_eq!(has(&doc), [true, false]);
        assert_eq!(
            doc.doc.layers.get(LAYER_CLASH).unwrap().color,
            Color::Index(1)
        );
    }

    /// Un número al azar de 0 a 1, siempre los mismos.
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as f64 / f64::from(1_u32 << 31)
        }

        fn below(&mut self, n: usize) -> usize {
            (self.roll() * n as f64) as usize
        }
    }

    /// Un punto cada 5 cm de `line`, y sus vértices.
    fn walked(line: &[Point]) -> Vec<Point> {
        let mut out = line.to_vec();
        for side in line.windows(2) {
            let n = (dist(side[0], side[1]) / 0.05).ceil();
            let at = |k: f64| {
                let t = k / n;
                (
                    side[0].0 + (side[1].0 - side[0].0) * t,
                    side[0].1 + (side[1].1 - side[0].1) * t,
                )
            };
            out.extend((1..n as i32).map(|k| at(f64::from(k))));
        }
        out
    }

    /// La distancia que se escribe nunca es mejor que la que hay hasta la huella dibujada, y
    /// su color no dice menos: contra una cuenta directa, con muros y trayectorias al azar,
    /// en unidades distintas, lejos del origen, simuladas, desenganchadas y de atrás.
    #[test]
    fn no_distance_is_written_better_than_it_is() {
        use steerline_engine::free::Reverse;
        let mut dice = Dice(46);
        let from = |dice: &mut Dice, low: f64, high: f64| low + (high - low) * dice.roll();
        let units = [
            (6, 1.0),
            (4, 0.001),
            (5, 0.01),
            (1, 0.0254),
            (2, 0.3048),
            (0, 1.0),
        ];
        // Cuántas veces salió cada color, y en cuántas manda lo simulado, sigue solo el
        // tractor o se va de atrás.
        let (mut colors, mut kinds) = ([0; 3], [0; 3]);
        for case in 0..20 {
            let (insunits, unit) = units[case % units.len()];
            let at = [(0.0, 0.0), (345_678.0, 6_298_765.0)][case / units.len() % 2];
            let id = [BUS, TRUCK, "nl-crow-automovil", "aashto-p-t"][dice.below(4)];
            let mut t = path(id, &[]);
            t.meters_per_unit = unit;
            let mut heading = from(&mut dice, -3.0, 3.0);
            (t.start.x, t.start.y, t.start.heading) = (at.0, at.1, heading);
            let (radius, mut p) = (None, at);
            for _ in 0..1 + dice.below(3) {
                let (turn, far) = (from(&mut dice, -0.7, 0.7), from(&mut dice, 6.0, 18.0));
                let back = dice.below(5) == 0;
                let toward = heading + turn + if back { 3.0 } else { 0.0 };
                p = (p.0 + far * toward.cos(), p.1 + far * toward.sin());
                t.clicks.push(Click { x: p.0, y: p.1 });
                t.steering.push(match dice.below(3) {
                    _ if back => Steering::Reverse(Reverse::Follow { radius }),
                    0 => Steering::Arc,
                    1 => Steering::FixedArc { radius },
                    _ => Steering::Waypoint { radius },
                });
                heading += 2.0 * turn;
            }
            t.uncoupled_at = (dice.below(3) == 0).then(|| dice.below(t.clicks.len()));
            let speed_kmh = from(&mut dice, 15.0, 40.0);
            t.simulation = (dice.below(2) == 0 && !t.has_reverse()).then(|| FreeSteer {
                speed_kmh,
                ..FreeSteer::default()
            });
            // Unos muros cerca del recorrido o, si se desengancha, del tractor solo.
            let geometry = Geometry::of(&t);
            let along = match uncoupled(&t.vehicle, &geometry.frames) {
                (whole, []) => whole,
                (_, alone) => {
                    kinds[1] += 1;
                    alone
                }
            };
            kinds[2] += usize::from(t.has_reverse());
            let mut doc = FakeDoc::with_insunits(insunits);
            let mut built = Vec::new();
            for _ in 0..1 + dice.below(3) {
                let near = &along[dice.below(along.len())];
                let near = near.units[near.units.len() - 1].axle;
                let (off, a) = (from(&mut dice, 2.0, 12.0), from(&mut dice, 0.0, 6.3));
                let (long, b) = (from(&mut dice, 0.3, 4.0), from(&mut dice, 0.0, 6.3));
                let one = (near.0 + off * a.cos(), near.1 + off * a.sin());
                let two = (one.0 + long * b.cos(), one.1 + long * b.sin());
                let [one_drawn, two_drawn] = [one, two].map(|p| (p.0 / unit, p.1 / unit));
                wall(&mut doc, "MURO", one_drawn, two_drawn);
                built.push([one, two]);
            }
            let gap = [0.0, 0.3, 3.0][dice.below(3)];
            let gaps = Gaps {
                obstacles: gap,
                ..Gaps::default()
            };
            let t = drawn(&mut doc, t, Clearance { gaps, ..walls() });
            assert!(doc.errors.is_empty(), "{case}: {:?}", doc.errors);
            let marks = marks(&doc.doc, &t);
            let [(color, text)] = marks.texts()[..] else {
                panic!("{case}: {marks:?}");
            };
            let written: f64 = text
                .replace(',', ".")
                .trim_end_matches(" m")
                .parse()
                .unwrap();

            let simulation = t.simulation.map(|s| Simulation::of(&t, &s).unwrap());
            let to = |sweep: &Sweep| {
                let off = |p: Point| {
                    let edge = |ring: &Vec<Point>| {
                        let closed = [&ring[..], &ring[..1]].concat();
                        closest(&closed, p)
                    };
                    let off = sweep.body.iter().map(edge).fold(f64::INFINITY, f64::min);
                    if inside(&sweep.body, p) {
                        -off
                    } else {
                        off
                    }
                };
                let points = built.iter().flat_map(|wall| walked(wall));
                points.map(off).fold(f64::INFINITY, f64::min)
            };
            let drawn = to(&geometry.sweep);
            let simulated = simulation.iter().flat_map(|s| &s.stretches);
            let there = simulated.map(|s| to(&s.sweep)).fold(drawn, f64::min);
            kinds[0] += usize::from(there < drawn - 0.01);
            let what = format!("{case}, {id}: dice {text} ({color}) y hay {there}");
            let worst = |color: u8| [112, 30, 1].iter().position(|c| *c == color).unwrap();
            colors[worst(color)] += 1;
            if there < 0.0 {
                assert!(written <= 0.0 && color == 1, "{what}");
            } else {
                assert!(written <= there + 0.001, "{what}");
                assert!(there >= gap - 0.001 || worst(color) > 0, "{what}");
            }
        }
        let all = colors.iter().chain(&kinds);
        assert!(all.min() > Some(&1), "{colors:?} {kinds:?}");
    }

    // ---- Lo que no se puede comparar ----

    /// Lo que no se puede leer se dice, con su cantidad, y mientras haya algo así una
    /// distancia que cumple no se dibuja: no se da por bueno el paso. Una que no cumple
    /// sí, porque lo que falte no la mejora.
    #[test]
    fn what_cannot_be_compared_is_said_and_never_passes() {
        let unknown = |doc: &mut FakeDoc, layer: &str| {
            let unknown = UnknownEntity::new("OBJETO_AJENO");
            put(doc, EntityType::Unknown(unknown), layer);
        };
        let run = |off: f64, count: usize| {
            let mut doc = FakeDoc::with_insunits(6);
            wall(&mut doc, "MURO", (10.0, side() + off), (30.0, side() + off));
            for _ in 0..count {
                unknown(&mut doc, "MURO");
            }
            unknown(&mut doc, "OTRA");
            let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
            let marks = marks(&doc.doc, &t);
            let texts: Vec<String> = marks.texts().iter().map(|t| t.1.to_string()).collect();
            let shapes = silhouettes(&doc.doc, &t, LAYER_VEHICLE);
            (texts, marks.long(1), doc.errors, shapes)
        };
        let (texts, _, errors, whole) = run(0.5, 0);
        assert_eq!((texts, errors), (vec!["0,50 m".to_string()], vec![]));
        let (texts, _, errors, shapes) = run(0.5, 1);
        assert!(texts.is_empty(), "{texts:?}");
        assert_eq!(
            errors,
            ["1 objeto de las capas elegidas no se puede comparar."]
        );
        assert!(shapes < whole, "sin la distancia, tampoco su silueta");
        let (texts, hit, errors, _) = run(-0.1, 3);
        assert_eq!(texts, ["-0,10 m"]);
        close(hit, 20.0, 0.05);
        assert_eq!(
            errors,
            ["3 objetos de las capas elegidas no se pueden comparar."]
        );
    }

    /// Una capa que ya no está, y una referencia externa sin cargar, se nombran. De lo
    /// demás se marca lo que se encuentra, y si no queda nada que comparar, se dibuja la
    /// trayectoria sin marcas.
    #[test]
    fn a_missing_layer_or_reference_is_named() {
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (10.0, side() - 0.1), (30.0, side() - 0.1));
        let mut reference = BlockRecord::new("calle");
        reference.handle = doc.doc.allocate_handle();
        reference.flags.is_xref = true;
        reference.xref_path = "calle.dwg".into();
        doc.doc.block_records.add(reference).unwrap();
        let clearance = Clearance {
            curbs: vec!["SOLERA".into()],
            obstacles: vec!["MURO".into(), "SOLERA".into(), "CIERRO".into()],
            outline: true,
            ..Clearance::default()
        };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance.clone());
        assert_eq!(marks(&doc.doc, &t).texts(), [(1, "-0,10 m")]);
        assert_eq!(
            doc.errors,
            [
                "La capa SOLERA no tiene líneas a la vista.",
                "La capa CIERRO no tiene líneas a la vista."
            ]
        );

        doc.errors.clear();
        let insert = Insert::new("calle", Vector3::new(0.0, 0.0, 0.0));
        put(&mut doc, EntityType::Insert(insert), "0");
        let clearance = Clearance {
            obstacles: vec!["calle|MURO".into()],
            outline: true,
            ..Clearance::default()
        };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
        assert_eq!(marks(&doc.doc, &t), Marks::default());
        assert!(
            silhouettes(&doc.doc, &t, LAYER_CLEARANCE) == 0,
            "tampoco la holgura"
        );
        assert!(
            silhouettes(&doc.doc, &t, LAYER_VEHICLE) > 0,
            "la trayectoria sí"
        );
        assert_eq!(
            doc.errors,
            [
                "Referencia externa sin cargar: calle.",
                "No hay líneas en las capas elegidas."
            ]
        );
    }

    /// Una referencia sin cargar que no puede traer nada de las capas elegidas no se dice,
    /// ni impide dibujar una distancia que cumple. Una que sí, aunque se llame como la capa
    /// en que está, se nombra además de la capa.
    #[test]
    fn a_reference_that_brings_nothing_to_compare_withholds_nothing() {
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (10.0, side() + 0.5), (30.0, side() + 0.5));
        let mut reference = BlockRecord::new("calle");
        reference.handle = doc.doc.allocate_handle();
        reference.flags.is_xref = true;
        reference.xref_path = "calle.dwg".into();
        doc.doc.block_records.add(reference).unwrap();
        let insert = Insert::new("calle", Vector3::new(0.0, 0.0, 0.0));
        put(&mut doc, EntityType::Insert(insert), "calle");
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
        assert_eq!(marks(&doc.doc, &t).texts(), [(112, "0,50 m")]);
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);

        let clearance = Clearance {
            obstacles: vec!["MURO".into(), "calle".into()],
            ..walls()
        };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
        assert!(marks(&doc.doc, &t).texts().is_empty());
        assert_eq!(
            doc.errors,
            [
                "Referencia externa sin cargar: calle.",
                "La capa calle no tiene líneas a la vista."
            ]
        );
    }

    /// Un objeto de una capa que está en las dos listas se cuenta una vez, y los de las
    /// demás capas, también: uno de cada una de tres son tres.
    #[test]
    fn an_object_in_both_lists_is_counted_once() {
        let mut doc = FakeDoc::with_insunits(6);
        for layer in ["SOLERA", "MURO", "CIERRO"] {
            wall(&mut doc, layer, (10.0, 5.0), (30.0, 5.0));
            let unknown = UnknownEntity::new("OBJETO_AJENO");
            put(&mut doc, EntityType::Unknown(unknown), layer);
        }
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
        for (curbs, obstacles, want) in [
            (
                &["SOLERA"][..],
                &["SOLERA"][..],
                "1 objeto de las capas elegidas no se puede comparar.",
            ),
            (
                &["SOLERA", "MURO"],
                &["MURO", "CIERRO"],
                "3 objetos de las capas elegidas no se pueden comparar.",
            ),
        ] {
            doc.errors.clear();
            let clearance = Clearance {
                curbs: names(curbs),
                obstacles: names(obstacles),
                ..Clearance::default()
            };
            drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
            assert_eq!(doc.errors, [want]);
        }
    }

    /// La distancia se escribe con el separador del idioma; en uno que no se escribe con
    /// letras latinas, como en inglés, igual que lo demás que se dibuja.
    #[test]
    fn the_distance_is_written_in_the_language_of_the_drawing() {
        use crate::i18n::{speaking, Language};
        for language in Language::ALL {
            let point = language.drawing().decimal_separator();
            let want = [format!("0{point}33 m"), format!("-0{point}08 m")];
            let texts = speaking(language, || [distance_text(0.334), distance_text(-0.078)]);
            assert_eq!(texts, want, "{language:?}");
        }
    }

    /// Un estilo nuevo redibuja todas las trayectorias, con sus marcas. Lo que falta para
    /// compararlas se dice una vez, aunque falte en varias.
    #[test]
    fn a_new_style_redraws_the_marks_and_says_once_what_is_missing() {
        let mut doc = FakeDoc::with_insunits(6);
        let muro = wall(&mut doc, "MURO", (10.0, 1.4), (30.0, 1.4));
        let clearance = Clearance {
            curbs: vec!["SOLERA".into()],
            ..walls()
        };
        let all: Vec<Trajectory> = (0..3)
            .map(|_| drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance.clone()))
            .collect();
        doc.errors.clear();
        doc.doc.remove_entity(muro);
        wall(&mut doc, "MURO", (10.0, 1.4), (20.0, 1.4));
        let style = crate::style::Style {
            silhouettes_every: 7.0,
            ..crate::style::Style::default()
        };
        let change = Change::Settings {
            units: None,
            standard: None,
            style: Some(style),
        };
        apply(&mut doc, change).unwrap();
        assert_eq!(doc.errors, ["La capa SOLERA no tiene líneas a la vista."]);
        for t in all {
            let t = store::load(&doc, &t.id).unwrap();
            close(marks(&doc.doc, &t).long(30), 10.0, 0.05);
        }
    }

    // ---- Simulada, desenganchada ----

    /// Si está simulada, se comparan las dos huellas y manda la peor: se marca lo que
    /// toca cualquiera de las dos, una vez, y la distancia es la menor. La silueta va
    /// con las de la huella que manda.
    #[test]
    fn a_simulated_path_is_compared_with_both_of_its_footprints() {
        let mut doc = FakeDoc::with_insunits(6);
        let mut t = path(BUS, &[(20.0, 0.0), (45.0, 25.0)]);
        t.steering = vec![Steering::Geometric { radius: None }; 2];
        t.simulation = Some(FreeSteer {
            speed_kmh: 40.0,
            ..FreeSteer::default()
        });
        let geometry = Geometry::of(&t);
        let simulation = Simulation::of(&t, &t.simulation.unwrap()).unwrap();
        // Un punto que barre solo la simulada, y otro que barre solo la dibujada.
        let bodies = |sweeps: &[&Sweep]| -> Vec<Vec<Point>> {
            sweeps.iter().flat_map(|s| s.body.clone()).collect()
        };
        let drawn_body = bodies(&[&geometry.sweep]);
        let stretches: Vec<&Sweep> = simulation.stretches.iter().map(|s| &s.sweep).collect();
        let simulated_body = bodies(&stretches);
        let only = |a: &[Vec<Point>], b: &[Vec<Point>]| {
            let grid = (0..200).flat_map(|i| (0..200).map(move |j| (i, j)));
            let mut points = grid.map(|(i, j)| (i as f64 * 0.35 - 10.0, j as f64 * 0.35 - 10.0));
            let deep = |p: Point| inside(a, p) && !near(b, p, 0.4) && near(a, p, 0.4);
            points.find(|&p| deep(p) && !inside(b, p)).unwrap()
        };
        let (of_simulated, of_drawn) = (
            only(&simulated_body, &drawn_body),
            only(&drawn_body, &simulated_body),
        );
        for (at, layer) in [(of_simulated, LAYER_SIMULATION), (of_drawn, LAYER_VEHICLE)] {
            let mut doc = FakeDoc::with_insunits(6);
            post(&mut doc, "MURO", at, 0.05);
            let plain = apply(&mut doc, Change::New(t.clone())).unwrap().unwrap();
            let before = silhouettes(&doc.doc, &plain, layer);
            let clearance = Some(walls());
            let t = redraw(&mut doc, &Trajectory { clearance, ..plain }).unwrap();
            let marks = marks(&doc.doc, &t);
            assert_eq!(marks.rings.len(), 1, "{layer}: {marks:?}");
            assert_eq!(marks.labels[0].0, 1, "{layer}: {marks:?}");
            assert!(silhouettes(&doc.doc, &t, layer) > before, "{layer}");
        }
        // Lo que tocan las dos se marca una vez.
        wall(&mut doc, "MURO", (5.0, side() - 0.1), (15.0, side() - 0.1));
        let t = drawn(&mut doc, t, walls());
        let marks = marks(&doc.doc, &t);
        assert_eq!(marks.bands.len(), 1, "{marks:?}");
        close(marks.long(1), 10.0, 0.05);
        assert_eq!(marks.labels.len(), 1);
    }

    fn inside(rings: &[Vec<Point>], p: Point) -> bool {
        let mut inside = false;
        for ring in rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0
                {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Si `p` está a menos de `by` m del borde de `rings`.
    fn near(rings: &[Vec<Point>], p: Point, by: f64) -> bool {
        rings.iter().any(|ring| {
            let mut closed = ring.clone();
            closed.push(ring[0]);
            closest(&closed, p) < by
        })
    }

    /// Donde una huella toca y la otra solo pasa cerca, manda la peor: el naranja no
    /// pasa por encima del rojo, ni en una línea ni alrededor de un poste. Tampoco si
    /// la línea está en las dos listas.
    #[test]
    fn what_is_touched_is_not_also_marked_as_close() {
        let curb = [(-15.0, -2.2), (22.0, -2.2), (28.0, -8.2), (28.0, -45.0)];
        let mut t = path(TRUCK, &[(18.0, 0.0), (32.0, -14.0), (32.0, -36.0)]);
        t.steering = vec![Steering::Geometric { radius: None }; 3];
        t.simulation = Some(FreeSteer {
            speed_kmh: 15.0,
            ..FreeSteer::default()
        });
        let mut doc = FakeDoc::with_insunits(6);
        for side in curb.windows(2) {
            wall(&mut doc, "SOLERA", side[0], side[1]);
        }
        for k in 0..12 {
            let at = (31.0 - 0.35 * f64::from(k), -20.0 - f64::from(k));
            post(&mut doc, "SOLERA", at, 0.05);
        }
        let clearance = Clearance {
            curbs: vec!["SOLERA".into()],
            obstacles: vec!["SOLERA".into()],
            gaps: Gaps {
                curbs: 0.8,
                obstacles: 0.8,
            },
            ..Clearance::default()
        };
        let t = drawn(&mut doc, t, clearance);
        let found = marks(&doc.doc, &t);
        let red: Vec<&Vec<Point>> = found
            .bands
            .iter()
            .filter(|b| b.0 == 1)
            .map(|b| &b.2)
            .collect();
        let mut orange = 0;
        for band in found.bands.iter().filter(|b| b.0 == 30) {
            orange += 1;
            for side in band.2.windows(2) {
                let mid = ((side[0].0 + side[1].0) / 2.0, (side[0].1 + side[1].1) / 2.0);
                let off = red.iter().map(|r| closest(r, mid)).fold(f64::MAX, f64::min);
                assert!(off > 1e-3, "naranja sobre rojo en {mid:?}");
            }
        }
        assert!(!red.is_empty() && orange > 1, "{} y {orange}", red.len());
        let near: Vec<Point> = found
            .rings
            .iter()
            .filter(|r| r.0 == 30)
            .map(|r| r.2)
            .collect();
        let hit: Vec<Point> = found
            .rings
            .iter()
            .filter(|r| r.0 == 1)
            .map(|r| r.2)
            .collect();
        assert!(!near.is_empty() && !hit.is_empty(), "{:?}", found.rings);
        for at in &near {
            assert!(
                hit.iter().all(|h| dist(*h, *at) > 0.01),
                "dos círculos en {at:?}"
            );
        }
    }

    /// En un giro cerrado, lo que pasa entre las ruedas de un remolque y las de quien lo
    /// lleva puede quedar fuera de la carrocería, que solo le pasa cerca. En una capa de
    /// las dos listas, esa marca naranja no reemplaza a la roja de las ruedas.
    #[test]
    fn an_orange_mark_does_not_replace_a_red_one() {
        let colors = |[curb, wall]: [Verdict; 2]| -> Vec<Color> {
            let found = [curb, wall].map(|verdict| {
                let mark = vec![Piece::new(vec![(0.0, 0.0), (4.0, 0.0)], 0.0)];
                let (touched, near) = match verdict {
                    Verdict::Touches => (mark, Vec::new()),
                    Verdict::TooClose => (Vec::new(), mark),
                    Verdict::Clears => (Vec::new(), Vec::new()),
                };
                Found {
                    touched,
                    near,
                    ..Found::default()
                }
            });
            let review = Review {
                found: found.into(),
                shared: true,
                ..Review::default()
            };
            let marks = review.marks("T1", 1.0);
            marks.iter().map(|mark| mark.common().color).collect()
        };
        use Verdict::{Clears, TooClose, Touches};
        let (red, orange) = (Touches.color(), TooClose.color());
        assert_eq!(colors([Touches, TooClose]), [orange, red]);
        for same in [[Touches, Touches], [TooClose, Touches], [Clears, Touches]] {
            assert_eq!(colors(same), [red], "{same:?}");
        }
        assert_eq!(colors([TooClose, TooClose]), [orange]);
    }

    /// Desenganchada, se comparan las dos partes, y lo que dejó el tractor es un
    /// obstáculo si vuelve hacia él. Al separarse no choca con ello.
    #[test]
    fn the_trailer_left_behind_is_an_obstacle_for_the_tractor() {
        let mut doc = FakeDoc::with_insunits(6);
        // Los postes, a cada lado de la recta: uno junto al conjunto y otro que solo
        // alcanza el tractor.
        let half = vehicle(TRUCK).units[1].width / 2.0;
        post(&mut doc, "MURO", (5.0, half + 0.15), 0.05);
        post(&mut doc, "MURO", (55.0, half + 0.15), 0.05);
        let mut t = path(TRUCK, &[(30.0, 0.0), (60.0, 0.0)]);
        t.uncoupled_at = Some(1);
        let away = drawn(&mut doc, t.clone(), walls());
        let marked = marks(&doc.doc, &away);
        assert_eq!(marked.rings.len(), 2, "los dos postes: {marked:?}");
        assert!(marked.bands.is_empty(), "al irse no choca: {marked:?}");
        let geometry = Geometry::of(&away);
        let (whole, alone) = uncoupled(&away.vehicle, &geometry.frames);
        assert!(whole.iter().all(|f| f.units.len() == 2));
        assert!(alone.iter().all(|f| f.units.len() == 1) && alone.len() > 100);

        // Vuelve marcha atrás hasta donde está el semirremolque.
        use steerline_engine::free::Reverse;
        t.clicks.push(Click { x: 20.0, y: 0.0 });
        t.steering.push(Steering::Reverse(Reverse::Straight));
        let back = drawn(&mut doc, t, walls());
        let marks = marks(&doc.doc, &back);
        assert_eq!(marks.labels[0].0, 1, "{marks:?}");
        assert!(marks.long(1) > 2.0, "el semirremolque que pisa: {marks:?}");
        let front = marks
            .bands
            .iter()
            .flat_map(|b| &b.2)
            .map(|p| p.0)
            .fold(f64::MIN, f64::max);
        let trailer = parked(&back.vehicle, whole.last().unwrap());
        let [_, _, end, _] = boxed(&trailer[0].points);
        close(front, end, 0.05);
    }

    /// Desenganchada donde parte, el conjunto tiene una sola postura, y también se
    /// compara: lo que está parado ahí ocupa su lugar.
    #[test]
    fn a_trailer_left_at_the_start_is_compared_too() {
        let mut doc = FakeDoc::with_insunits(6);
        let trailer = &vehicle(TRUCK).units[1];
        let at = (-8.0, trailer.width / 2.0 - 0.2);
        post(&mut doc, "MURO", at, 0.05);
        let mut t = path(TRUCK, &[(40.0, 0.0)]);
        t.uncoupled_at = Some(0);
        let t = drawn(&mut doc, t, walls());
        let marks = marks(&doc.doc, &t);
        assert_eq!(marks.texts(), [(1, "-0,25 m")]);
        assert_eq!(marks.rings.len(), 1);
    }

    /// Lo que el tractor dejó sigue ahí después de un clic que Simular no alcanza, donde
    /// vuelve a partir: en ese tramo, el tractor va solo desde el comienzo.
    #[test]
    fn what_was_left_behind_is_still_there_after_a_click_that_is_not_reached() {
        // Deja el semirremolque a los 30 m, da la vuelta a la manzana y llega por detrás.
        let block = [
            (30.0, 0.0),
            (60.0, 0.0),
            (75.0, 15.0),
            (60.0, 30.0),
            (0.0, 30.0),
            (-15.0, 15.0),
            (0.0, 0.0),
            (15.0, 0.0),
        ];
        let mut t = path(TRUCK, &block);
        t.steering = vec![Steering::Geometric { radius: None }; block.len()];
        t.uncoupled_at = Some(1);
        let settings = FreeSteer {
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let simulation = Simulation::of(&t, &settings).unwrap();
        let geometry = Geometry::of(&t);
        let all = Swept::of(&t, &geometry, Some(&simulation), &|| {}).stretches;
        let last = all.last().unwrap();
        assert!(last.simulated > Some(0), "no vuelve a partir");
        assert!(last.frames.iter().all(|frame| frame.units.len() == 1));
        let back = last.back.as_ref().expect("vuelve hacia lo que dejó");
        let hit = back.footprint.check(Against::Body, &back.left, 0.0);
        assert!(!hit.touched.is_empty());
    }

    /// La postura más cercana de una vuelta se cuenta entre las de toda la huella, y de
    /// ahí se vuelve a su tramo y a la suya.
    #[test]
    fn the_closest_pose_is_found_again_in_its_stretch() {
        let check = |distance: f64, frame: usize| Check {
            nearest: Some(Nearest {
                distance,
                on_vehicle: (0.0, 0.0),
                on_obstacle: (distance, 0.0),
                frame,
            }),
            ..Check::default()
        };
        let mut found = Found::default();
        found.add(0, check(0.8, 30), &[]);
        found.add(100, check(0.2, 7), &[]);
        found.add(0, check(0.5, 3), &[]);
        let nearest = found.nearest.unwrap();
        assert_eq!((nearest.frame, nearest.distance), (107, 0.2));

        let mut t = path(TRUCK, &[(30.0, 0.0), (60.0, 0.0)]);
        t.uncoupled_at = Some(1);
        let settings = FreeSteer {
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let simulation = Simulation::of(&t, &settings).unwrap();
        let geometry = Geometry::of(&t);
        let swept = Swept::of(&t, &geometry, Some(&simulation), &|| {});
        let mut first = 0;
        for (k, stretch) in swept.stretches.iter().enumerate() {
            for frame in [0, stretch.frames.len() - 1] {
                let (found, its) = swept.stretch(first + frame);
                assert!(std::ptr::eq(found, stretch), "{k}");
                assert_eq!(its, frame, "{k}");
            }
            first += stretch.frames.len();
        }
        // Lo dibujado y lo simulado, cada uno con el conjunto y el tractor solo.
        assert_eq!(swept.stretches.len(), 4);
    }

    /// Lo que toca se marca entero, aunque se compare dos veces: una isla hecha con su
    /// mitad y su reflejo, en las dos listas y con la trayectoria simulada. Las mitades
    /// comparten las puntas y miden lo mismo.
    #[test]
    fn both_halves_of_an_island_are_marked() {
        let mut doc = FakeDoc::with_insunits(6);
        for side in [1.0, -1.0] {
            let half = [(20.0, 0.0), (21.0, 0.9), (26.0, 0.9), (28.0, 0.0)];
            for w in half.windows(2) {
                let at = |p: Point| (p.0, side * p.1);
                wall(&mut doc, "ISLA", at(w[0]), at(w[1]));
            }
        }
        let mut t = path(BUS, &[(40.0, 0.0)]);
        t.simulation = Some(FreeSteer::default());
        let clearance = Clearance {
            curbs: vec!["ISLA".into()],
            obstacles: vec!["ISLA".into()],
            ..Clearance::default()
        };
        let t = drawn(&mut doc, t, clearance);
        let marks = marks(&doc.doc, &t);
        let red: Vec<&Vec<Point>> = marks.bands.iter().map(|band| &band.2).collect();
        for side in [1.0, -1.0] {
            for at in [(20.5, 0.45), (23.0, 0.9), (27.0, 0.45)] {
                let at = (at.0, side * at.1);
                assert!(red.iter().any(|line| closest(line, at) < 1e-6), "{at:?}");
            }
        }
        // Una vez cada lado.
        assert_eq!(red.len(), 6, "{marks:?}");
    }

    // ---- La vida de las marcas ----

    /// Las marcas se deshacen y se rehacen con la trayectoria, y un redibujo las busca de
    /// nuevo con lo que haya entonces: lo que se mueve sin redibujar no las cambia.
    #[test]
    fn the_marks_go_with_the_path_and_are_found_again_on_every_redraw() {
        let mut doc = FakeDoc::with_insunits(6);
        doc.undoable = true;
        let muro = wall(&mut doc, "MURO", (10.0, 1.2), (30.0, 1.2));
        let plain = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])))
            .unwrap()
            .unwrap();
        let after = Trajectory {
            clearance: Some(walls()),
            ..plain.clone()
        };
        let before = plain.clone();
        let t = apply(&mut doc, Change::Redo { before, after })
            .unwrap()
            .unwrap();
        let marked = marks(&doc.doc, &t);
        close(marked.long(1), 20.0, 0.05);
        doc.undo();
        assert_eq!(store::load(&doc, &t.id).unwrap(), plain);
        assert!(!doc.doc.entities().any(|e| e.common().layer == LAYER_CLASH));
        doc.redo();
        assert_eq!(store::load(&doc, &t.id).unwrap(), t);
        assert_eq!(marks(&doc.doc, &t), marked);

        // El muro se corre: las marcas quedan donde estaban hasta el redibujo.
        let Some(EntityType::Line(line)) = doc.doc.get_entity_mut(muro) else {
            panic!("el muro");
        };
        (line.start.y, line.end.y, line.end.x) = (1.4, 1.4, 25.0);
        assert_eq!(marks(&doc.doc, &t), marked);
        let t = redraw(&mut doc, &t).unwrap();
        let moved = marks(&doc.doc, &t);
        assert_eq!(moved.texts(), [(30, "0,12 m")]);
        close(moved.long(30), 15.0, 0.05);
        assert_eq!(moved.long(1), 0.0);
        // Borrar la trayectoria se las lleva.
        apply(&mut doc, Change::Delete(t)).unwrap();
        assert_eq!(doc.doc.entities().count(), 1, "el muro");
    }

    /// Una capa que desaparece deja a la trayectoria sin marcas, y se dice; la revisión
    /// sigue guardada y, si la capa vuelve, el próximo redibujo las repone.
    #[test]
    fn a_layer_that_goes_and_comes_back_is_compared_again() {
        let mut doc = FakeDoc::with_insunits(6);
        let muro = wall(&mut doc, "MURO", (10.0, 1.2), (30.0, 1.2));
        let clearance = Clearance {
            outline: true,
            ..walls()
        };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance.clone());
        let marked = marks(&doc.doc, &t);
        close(marked.long(1), 20.0, 0.05);

        doc.doc.remove_entity(muro);
        doc.doc.layers.remove("MURO");
        let t = redraw(&mut doc, &t).unwrap();
        assert_eq!(
            doc.errors,
            [
                "La capa MURO no tiene líneas a la vista.",
                "No hay líneas en las capas elegidas."
            ]
        );
        assert_eq!(marks(&doc.doc, &t), Marks::default());
        let ours = doc.doc.entities().filter(|e| id_of(e).is_some());
        assert_eq!(ours.count(), t.entities.len(), "no queda ninguna de antes");
        assert_eq!(store::load(&doc, &t.id).unwrap().clearance, Some(clearance));

        doc.errors.clear();
        wall(&mut doc, "MURO", (10.0, 1.2), (30.0, 1.2));
        let t = redraw(&mut doc, &t).unwrap();
        assert!(doc.errors.is_empty(), "{:?}", doc.errors);
        assert_eq!(marks(&doc.doc, &t), marked);
    }

    /// Una capa apagada o congelada no se compara, y el aviso no dice que falta: sigue
    /// en el dibujo, sin nada a la vista.
    #[test]
    fn a_layer_that_is_off_or_frozen_is_not_said_to_be_missing() {
        for (off, frozen) in [(true, false), (false, true)] {
            let mut doc = FakeDoc::with_insunits(6);
            wall(&mut doc, "MURO", (10.0, 1.2), (30.0, 1.2));
            let layer = doc.doc.layers.get_mut("MURO").unwrap();
            (layer.flags.off, layer.flags.frozen) = (off, frozen);
            let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), walls());
            assert_eq!(marks(&doc.doc, &t), Marks::default());
            assert_eq!(doc.errors[0], "La capa MURO no tiene líneas a la vista.");
        }
    }

    /// Las marcas sobreviven a guardar y reabrir, en DWG y en DXF, con sus anchos, sus
    /// colores y sus textos, y se rehacen desde lo guardado.
    #[test]
    fn the_marks_survive_saving_and_reopening() {
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (10.0, 1.2), (30.0, 1.2));
        post(&mut doc, "MURO", (20.0, -1.45), 0.05);
        let clearance = Clearance {
            outline: true,
            ..walls()
        };
        let t = drawn(&mut doc, path(BUS, &[(40.0, 0.0)]), clearance);
        let made = marks(&doc.doc, &t);
        assert_eq!(
            (made.bands.len(), made.rings.len(), made.labels.len()),
            (1, 1, 1)
        );
        for saved in [doc.saved(), doc.saved_dxf()] {
            let mut again = FakeDoc {
                doc: saved,
                ..FakeDoc::default()
            };
            let loaded = store::load(&again, &t.id).unwrap();
            assert_eq!(loaded, t);
            let same = |found: Marks| {
                assert_eq!(found.texts(), made.texts());
                assert_eq!((found.bands[0].0, found.bands[0].1), (1, 0.15));
                close(found.long(1), made.long(1), 1e-6);
                close(found.rings[0].3, made.rings[0].3, 1e-6);
            };
            same(marks(&again.doc, &loaded));
            let outline = |doc: &FakeDoc, t: &Trajectory| silhouettes(&doc.doc, t, LAYER_CLEARANCE);
            assert_eq!(outline(&again, &loaded), 1);
            let layer = again.doc.layers.get(LAYER_CLEARANCE).unwrap();
            assert!(again.doc.line_types.contains(&layer.line_type), "{layer:?}");
            let redrawn = redraw(&mut again, &loaded).unwrap();
            same(marks(&again.doc, &redrawn));
            assert_eq!(outline(&again, &redrawn), 1);
        }
    }

    // ---- El registro ----

    /// Lo último que se eligió en el dibujo, y las separaciones del usuario, no cuentan si
    /// están dañados o son de una versión más nueva: el cuadro abre como la primera vez, y
    /// la próxima revisión los repone.
    #[test]
    fn what_was_remembered_and_cannot_be_read_does_not_count() {
        let folder = std::env::temp_dir().join(format!(
            "steerline-recuerda-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(FILE);
        let mut doc = FakeDoc::with_insunits(6);
        save(&mut doc, &walls()).unwrap();
        let read = |doc: &mut FakeDoc, json: &str| {
            doc.update(&DICTIONARY, RECORD, text_entries(json)).unwrap();
            std::fs::write(&file, json).unwrap();
            (load(doc), read_default(&file))
        };
        let (last, gaps) = (to_json(walls()), to_json(Gaps::default()));
        assert_eq!(read(&mut doc, &last), (Some(walls()), None));
        assert_eq!(read(&mut doc, &gaps), (None, Some(Gaps::default())));
        for (what, with) in [
            ("\"version\":1", "\"version\":2"),
            ("\"version\":1", "\"version\":\"1\""),
            ("\"version\":1,", ""),
            ("0.3", "99.0"),
            ("0.3", "null"),
            ("}", ""),
        ] {
            for json in [&last, &gaps] {
                let bad = json.replace(what, with);
                assert_ne!(&bad, json, "{what}");
                assert_eq!(read(&mut doc, &bad), (None, None), "{bad}");
            }
        }
        assert_eq!(read(&mut doc, ""), (None, None));
        let number = codec::objects::XRecordEntry {
            code: 70,
            value: codec::objects::XRecordValue::Int16(1),
        };
        doc.update(&DICTIONARY, RECORD, vec![number]).unwrap();
        assert_eq!(load(&doc), None);
        save(&mut doc, &walls()).unwrap();
        write_default(&file, Gaps::default()).unwrap();
        assert_eq!(load(&doc), Some(walls()));
        assert_eq!(read_default(&file), Some(Gaps::default()));
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// La revisión viaja en el registro solo si la hay, con el formato 23, y una que no
    /// sirve no se lee callada.
    #[test]
    fn the_check_is_stored_with_the_path_only_if_there_is_one() {
        let mut t = path(BUS, &[(40.0, 0.0)]);
        t.id = "T1".into();
        let json = |t: &Trajectory| store::entries_text(&store::encode(t)).unwrap();
        assert!(!json(&t).contains("clearance"));
        let clearance = Clearance {
            curbs: vec!["SOLERA".into(), "calle|ÑANDÚ".into()],
            outline: true,
            ..walls()
        };
        t.clearance = Some(clearance);
        let stored = json(&t);
        assert!(stored.contains(r#""clearance":{"curbs":["SOLERA","calle|ÑANDÚ"],"obstacles":["MURO"],"gaps":{"curbs":0.0,"obstacles":0.3},"outline":true}"#), "{stored}");
        assert!(stored.contains(r#""version":23"#));
        assert_eq!(store::decode(&store::encode(&t)).unwrap(), t);
        let refused = |clearance: Clearance| {
            let clearance = Some(clearance);
            let t = Trajectory {
                clearance,
                ..t.clone()
            };
            store::decode(&store::encode(&t)).unwrap_err()
        };
        let gaps = |curbs: f64, obstacles: f64| Clearance {
            gaps: Gaps { curbs, obstacles },
            ..walls()
        };
        for bad in [Clearance::default(), gaps(-0.1, 0.3), gaps(0.0, 10.1)] {
            let error = refused(bad);
            assert!(error.contains("T1") && error.contains("dañada"), "{error}");
        }
    }

    /// En una revisión larga, el complemento le habla a OCS entre un cálculo y otro:
    /// OCS cierra el que pasa 30 s callado.
    #[test]
    fn a_check_speaks_to_ocs_between_its_steps() {
        let mut doc = FakeDoc::with_insunits(6);
        wall(&mut doc, "MURO", (10.0, 3.0), (30.0, 3.0));
        wall(&mut doc, "SOLERA", (10.0, 4.0), (30.0, 4.0));
        let t = apply(&mut doc, Change::New(path(BUS, &[(40.0, 0.0)])))
            .unwrap()
            .unwrap();
        doc.asked.set(0);
        let t = redraw(&mut doc, &t).unwrap();
        let before = doc.asked.replace(0);
        let clearance = Some(Clearance {
            curbs: vec!["SOLERA".into()],
            outline: true,
            ..walls()
        });
        redraw(&mut doc, &Trajectory { clearance, ..t }).unwrap();
        // La huella, leer y comparar cada una de las dos listas, y la holgura.
        assert!(
            doc.asked.get() >= before + 6,
            "{} y {before}",
            doc.asked.get()
        );
    }
}
