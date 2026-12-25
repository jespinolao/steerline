//! Choques y holgura: qué partes de unas líneas del dibujo toca un vehículo en su
//! recorrido, cuáles quedan a menos de la separación pedida y cuánto mide la
//! distancia menor.
//!
//! Se mide contra las piezas convexas con que se dibuja la huella
//! (`sweep::Pieces`), sin unirlas: lo que se mide es lo que se ve. A una solera
//! (`Against::Wheels`) no la pueden pisar los neumáticos (`tyres`), cada uno en
//! su eje real y girado como va. A un obstáculo (`Against::Body`) no lo puede
//! tocar la carrocería, ni un neumático que asome de ella, al girar o porque su
//! vía pasa del costado. Una postura con aviso, con la articulación pasada,
//! cuenta como las demás.
//!
//! Lo que se calcula se aparta de lo que barre el vehículo, medido contra pasos
//! de 1 mm en toda la biblioteca:
//!
//! - Se queda corto a lo más 0,3 mm, porque una esquina va de una postura a otra
//!   por un arco, y su pieza por la cuerda. `TOUCH` lo cubre. No cubre un volante
//!   que va de tope a tope en 2 m o menos, como al simular a 1 km/h: hasta 1 mm.
//!   Ni un remolque que retrocede: cada paso agranda lo que se apartó el anterior,
//!   y es la simulación la que cambia con el paso. Sin pasar de 45° de
//!   articulación, hasta 2 mm tras 15 m; cruzado, más de un centímetro.
//! - Exagera del lado de adentro de las curvas, donde la envolvente de dos posturas
//!   giradas rellena una cuña: a giro máximo, 8 mm el vehículo mediano (hasta 23), y
//!   2 mm junto a las ruedas. En marcha atrás el paso se cuenta en el eje trasero,
//!   que va más cerrado: 11 mm (hasta 38), y 6 mm. En recta, nada. Dos neumáticos
//!   gemelos cuentan como uno, con los 3 cm que los separan.
//!
//! Las distancias se buscan en árboles (`tree`), porque un plano trae decenas de
//! miles de segmentos, y un recorrido de kilómetros, cientos de miles de pasos.

mod chains;
mod convex;
mod tree;
mod tyres;

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};

use self::chains::{chains, Chain, Drawing};
use self::convex::{along, to_side, Spans};
use self::tree::{Closest, Held, Marks, Part, Search, Track};
use self::tyres::{together, Tyre};
use crate::kinematics::{Frame, Pole};
use crate::plan_view::{drawbar, POLE_HALF};
use crate::sweep::{convex_hull, halves, union_of, unit_outline, Pieces, Poses, Steps};
use crate::vehicle::Vehicle;

/// Un punto del dibujo, en metros.
pub type Point = (f64, f64);

/// Lo que la huella calculada puede faltar (m) para llegar a la del vehículo, con
/// holgura. Una línea a no más de esto se da por tocada, y una a la separación
/// pedida menos esto, por libre: un muro dibujado justo a la separación no sale
/// marcado por el redondeo.
pub const TOUCH: f64 = 0.0005;

/// Qué parte del vehículo no puede tocar una línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Against {
    /// Una solera: los neumáticos.
    Wheels,
    /// Un muro, un poste, un cono: la carrocería, y un neumático que asome.
    Body,
}

/// Una línea del dibujo, en metros. Un poste es un solo punto con su radio;
/// `radius` es también la flecha con que se partió una curva, o medio ancho.
/// Una línea cerrada repite su primer punto al final, y cuenta como línea: lo que
/// encierra no es un obstáculo. Un punto sin coordenadas finitas la corta ahí.
#[derive(Debug, Clone, PartialEq)]
pub struct Obstacle {
    pub points: Vec<Point>,
    pub radius: f64,
}

/// La distancia menor de un recorrido a unas líneas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nearest {
    /// Metros entre el vehículo y la línea; negativo, cuánto se mete: de su punto
    /// más hondo al borde de la huella, por el costado por donde la línea sale de
    /// ella; de una solera que cruza una rueda, al costado de afuera de esa rueda. Si
    /// también pasa el frente o la cola, donde el recorrido parte o termina, lo que queda
    /// pasada, si es menos. Si no sale por uno solo, lo menos que hay que correrla para que
    /// el vehículo no la toque: entera, o lo que tiene adentro si es larga (`way_out`).
    pub distance: f64,
    /// El punto del vehículo o, si se mete, el del borde de su huella.
    pub on_vehicle: Point,
    pub on_obstacle: Point,
    /// El índice de la postura (`frames`) en que pasa más cerca. Si se mete, en la
    /// que más lo cubre o, si se midió hacia un costado, en la que ese costado llega
    /// a `on_vehicle`.
    pub frame: usize,
}

/// Lo que resulta de comparar un recorrido con unas líneas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Check {
    /// Los tramos de las líneas que se tocan, y los que quedan a menos de la
    /// separación. Un poste, o un tramo sin largo, es un solo punto. De una solera
    /// que cruza una rueda se toca todo lo que queda entre un cruce y el siguiente,
    /// también lo que pasa entre las ruedas; de una isla, el contorno entero.
    pub touched: Vec<Vec<Point>>,
    pub near: Vec<Vec<Point>>,
    /// `None` si no hubo con qué comparar: ninguna línea, o ninguna postura.
    pub nearest: Option<Nearest>,
}

/// Lo que barre un vehículo en un recorrido, listo para medir contra él.
#[derive(Default)]
pub struct Footprint {
    tracks: Vec<Track>,
    /// Los ejes, por recorrido si son varios.
    axles: Vec<Axles>,
    /// Lo que barre el vehículo entre sus ruedas (`strips`): se arma si alguna pisa una
    /// solera o, si alguna asoma de la carrocería, cuando se toca un obstáculo.
    between: OnceCell<Vec<Track>>,
    /// Cuántas posturas lleva.
    frames: usize,
}

/// Los ejes de un vehículo en un recorrido.
struct Axles {
    /// De adelante atrás.
    all: Vec<Axle>,
    /// Las posturas en que parten, terminan o cambian de sentido.
    ends: Steps,
    /// Como en `Track`.
    poses: Arc<Poses>,
    first: usize,
}

struct Axle {
    /// Sus neumáticos, con sus pasos, y si alguno puede asomar de la carrocería.
    tyres: Vec<(Arc<Tyre>, Steps)>,
    sticks_out: bool,
}

impl Footprint {
    /// La de `vehicle` por las posturas `frames` (de `simulate`). Vacía si
    /// `sweep` tampoco daría una: un vehículo no válido, o un `Frame` al que le
    /// falta una unidad.
    pub fn new(vehicle: &Vehicle, frames: &[Frame]) -> Self {
        let valid = vehicle.validate();
        debug_assert!(valid.is_ok(), "clearance: vehículo no válido: {valid:?}");
        let complete = frames.iter().all(|f| f.units.len() == vehicle.units.len());
        debug_assert!(complete, "clearance: un Frame no trae todas las unidades");
        if valid.is_err() || !complete || frames.is_empty() {
            return Footprint {
                frames: frames.len(),
                ..Footprint::default()
            };
        }
        let halves = halves(vehicle, frames);
        let moved = halves
            .as_ref()
            .map_or((vehicle, frames), |(vehicle, frames)| (vehicle, frames));
        let pieces = Pieces::of(moved.0, moved.1);
        let (tyres, turned) = tyres::of(vehicle, frames, &pieces, moved);
        let Pieces { poses, all, .. } = pieces;
        let poses = Arc::new(poses);
        let bodies = all
            .into_iter()
            .map(|piece| (Part::Piece(piece), (false, true)));
        let (mut rolling, mut axles) = (Vec::new(), Vec::new());
        for axle in tyres {
            let mut own = Axle {
                tyres: Vec::new(),
                sticks_out: false,
            };
            for (tyre, steps, sticks_out) in axle {
                let tyre = Arc::new(tyre);
                own.tyres.push((tyre.clone(), steps.clone()));
                own.sticks_out |= sticks_out;
                rolling.push((Part::Tyre(tyre, steps), (true, sticks_out)));
            }
            axles.push(own);
        }
        axles.sort_by(|a, b| {
            let (a, b) = (&a.tyres[0].0, &b.tyres[0].0);
            a.unit.cmp(&b.unit).then(b.ahead().total_cmp(&a.ahead()))
        });
        let turned = turned.map(|piece| (Part::Piece(piece), (true, true)));
        let turns = (1..frames.len()).filter(|&k| frames[k - 1].reverse != frames[k].reverse);
        let mut ends: Vec<usize> = turns.flat_map(|k| [k - 1, k]).collect();
        ends.extend([0, frames.len() - 1]);
        ends.sort_unstable();
        ends.dedup();
        let tracks = bodies
            .chain(rolling)
            .chain(turned)
            .map(|(part, counts)| Track::new(part, counts, (&poses, 0)))
            .collect();
        Footprint {
            tracks,
            axles: vec![Axles {
                all: axles,
                ends: ends.into_iter().map(|k| (k as u32, k as u32)).collect(),
                poses,
                first: 0,
            }],
            between: OnceCell::new(),
            frames: frames.len(),
        }
    }

    /// La de varios recorridos: lo que barren entre todos, como el de un tractor que
    /// suelta sus remolques y sigue, o el dibujado y el simulado. Sus posturas van
    /// seguidas: la primera de uno, después de la última del anterior.
    pub fn joined(parts: impl IntoIterator<Item = Footprint>) -> Self {
        let mut all = Footprint::default();
        for mut part in parts {
            part.tracks.iter_mut().for_each(|x| x.first += all.frames);
            part.axles.iter_mut().for_each(|x| x.first += all.frames);
            all.tracks.append(&mut part.tracks);
            all.axles.append(&mut part.axles);
            all.frames += part.frames;
        }
        all
    }

    /// Lo que barre el vehículo entre sus ruedas: cada eje, de una rueda a la otra, y
    /// lo que hay entre cada dos ejes seguidos, también entre el último de una unidad
    /// y el primero de la que arrastra. Sin eso último queda un hueco en una esquina
    /// en que el eje entero de un remolque va por la vereda. No llega al costado de
    /// las ruedas, porque el borde lo ponen los ejes: solo donde parten y donde terminan,
    /// que ahí uno queda antes que el de al lado.
    fn between(&self) -> Search<'_> {
        Search::new(self.strips().iter().collect())
    }

    /// Lo que barre la carrocería, y lo que queda entre ella y las ruedas que asoman.
    fn filled(&self) -> Search<'_> {
        let mut tracks: Vec<&Track> = self.tracks.iter().filter(|x| x.body).collect();
        let sticks_out = |axles: &Axles| axles.all.iter().any(|axle| axle.sticks_out);
        if self.axles.iter().any(sticks_out) {
            tracks.extend(self.strips().iter().filter(|x| x.body));
        }
        Search::new(tracks)
    }

    /// Las franjas de `between`. Las de un eje cuentan para un obstáculo si alguna de sus
    /// ruedas asoma de la carrocería.
    fn strips(&self) -> &[Track] {
        let of = |axles: &[Axle]| {
            let tyres = axles.iter().flat_map(|axle| &axle.tyres);
            let (tyres, steps): (_, Vec<_>) = tyres.cloned().unzip();
            (tyres, together(&steps))
        };
        let strips = |axles: &Axles| -> Vec<Track> {
            let own = axles.all.chunks(1).map(|axle| {
                let (tyres, steps) = of(axle);
                (Part::Axle(tyres, steps), (false, axle[0].sticks_out))
            });
            let bridges = axles.all.windows(2).map(|two| {
                let (tyres, steps) = of(two);
                (Part::Bridge(tyres, steps), (false, false))
            });
            let ends = axles.all.windows(2).map(|two| {
                let (tyres, _) = of(two);
                (Part::Axle(tyres, axles.ends.clone()), (false, false))
            });
            let from = (&axles.poses, axles.first);
            let parts = own.chain(bridges).chain(ends);
            parts
                .map(|(part, counts)| Track::new(part, counts, from))
                .collect()
        };
        self.between
            .get_or_init(|| self.axles.iter().flat_map(strips).collect())
    }

    /// Lo que barre cada eje, de una rueda a la otra, en cada pasada (`tyres::passes`).
    fn axle_passes(&self) -> Vec<Track> {
        let of = |axles: &Axles| -> Vec<Track> {
            let Axles {
                all, poses, first, ..
            } = axles;
            let parts = all.iter().flat_map(|axle| {
                let (tyres, steps): (Vec<_>, Vec<_>) = axle.tyres.iter().cloned().unzip();
                let passes = tyres::passes(&together(&steps), poses, tyres[0].unit);
                let parts = passes.into_iter().map(move |steps| (tyres.clone(), steps));
                parts.map(|(tyres, steps)| Part::Axle(tyres, steps))
            });
            let tracks = parts.map(|part| Track::new(part, (false, false), (poses, *first)));
            tracks.collect()
        };
        self.axles.iter().flat_map(of).collect()
    }

    /// El contorno de lo que barren los neumáticos que pueden asomar de la carrocería, como
    /// `Sweep::body`, que no los trae: un obstáculo tampoco los puede tocar. Nunca queda
    /// corto, y se pasa a lo más unos milímetros. Llama a `rest` cada segundo, más o menos.
    pub fn tyres_outside(&self, rest: &dyn Fn()) -> Vec<Vec<Point>> {
        /// Los pasos seguidos que giran a lo más esto (rad) van en una sola envolvente, de
        /// hasta tantos metros: unirlos uno por uno tarda minutos en 10 km.
        const TURN: f64 = 0.01;
        const LONG: f64 = 2.0;
        // Hacia dónde rueda un neumático, por los dos vértices de su costado izquierdo.
        let way = |p: &[Point]| (p[0].0 - p[3].0, p[0].1 - p[3].1);
        let (mut hulls, mut points) = (Vec::new(), Vec::new());
        for track in self.tracks.iter().filter(|track| track.body) {
            let Part::Tyre(..) = track.part else {
                continue;
            };
            let mut run: Vec<Point> = Vec::new();
            for step in 0..track.part.steps().len() {
                track.part.points(&track.poses, step, &mut points);
                if !run.is_empty() {
                    let (a, b) = (way(&run), way(&points));
                    let turned = (a.0 * b.1 - a.1 * b.0).abs() / (a.0 * a.0 + a.1 * a.1);
                    let long = (points[0].0 - run[0].0).hypot(points[0].1 - run[0].1);
                    if turned > TURN || long > LONG {
                        hulls.push(coarse(&mut run));
                        run.clear();
                    }
                }
                run.append(&mut points);
            }
            hulls.push(coarse(&mut run));
        }
        union_of(&hulls, &mut every_second(rest))
    }

    /// La caja de todo lo que barre: [x mínimo, y mínimo, x máximo, y máximo].
    /// Sin nada que barra, al revés: del infinito al menos infinito.
    pub fn bounds(&self) -> [f64; 4] {
        let areas = self.tracks.iter().map(|track| track.area);
        areas.fold(NOWHERE, both)
    }

    /// Compara las líneas `obstacles` con lo que les toca (`against`), a la
    /// separación `gap` (m).
    pub fn check(&self, against: Against, obstacles: &[Obstacle], gap: f64) -> Check {
        self.check_resting(against, obstacles, gap, &|| {})
    }

    /// Lo mismo que `check`. Llama a `rest` cada segundo, más o menos: con miles de
    /// líneas metidas en kilómetros de recorrido tarda, y quien la usa puede tener
    /// que dar señales de vida.
    pub fn check_resting(
        &self,
        against: Against,
        obstacles: &[Obstacle],
        gap: f64,
        rest: &dyn Fn(),
    ) -> Check {
        let counts = |track: &&Track| match against {
            Against::Wheels => track.wheels,
            Against::Body => track.body,
        };
        let mut search = Search::new(self.tracks.iter().filter(counts).collect());
        if search.is_empty() {
            return Check::default();
        }
        let mut rest = every_second(rest);
        let gap = if gap > 0.0 { gap } else { 0.0 };
        let (reach, mut marks) = (self.bounds(), Marks::default());
        let mut lines: Vec<Line> = Vec::new();
        for (index, obstacle) in obstacles.iter().enumerate() {
            rest();
            if apart(reach, boxed(&obstacle.points)) <= radius(obstacle) + gap + TOUCH {
                let (its, none) = ((index, obstacle), HashMap::new());
                let marks = (&mut marks, gap);
                lines.push(Line::of(its, &mut search, marks, &none, &mut rest));
            }
        }
        if lines.iter().all(|line| line.hit.is_empty()) {
            let close = lines.iter().flat_map(|line| &line.close);
            let mut sides: Vec<Side> = close.copied().collect();
            if sides.is_empty() {
                sides = obstacles.iter().flat_map(self::sides).collect();
            }
            let closest = nearest(&mut search, &sides);
            return Check {
                nearest: closest.map(|closest| closest.measured(&mut search)),
                ..marked(lines)
            };
        }
        let all = obstacles.iter().enumerate();
        let nearest = match against {
            Against::Body => {
                let mut region = self.filled();
                let inside = chains(&mut region, None, all, &mut rest);
                let inside = (&inside[..], &Drawing::new(obstacles));
                deepest_of(inside, (&mut search, &mut region), &mut rest)
            }
            Against::Wheels => {
                let mut between = self.between();
                let mut stepped = chains(&mut between, Some(&mut search), all.clone(), &mut rest);
                stepped.retain(Chain::is_stepped);
                // Una isla que queda entera ahí dentro se marca entera si una rueda le pasa
                // por encima, de un lado a otro; si solo la roza, donde la toca.
                let islands = stepped.iter().filter(|chain| chain.is_closed());
                let islands = islands.flat_map(|chain| &chain.stretches);
                let islands: HashSet<usize> = islands.map(|part| part.line).collect();
                let islands = all.clone().filter(|(line, _)| islands.contains(line));
                let mut run_over = HashSet::new();
                for chain in chains(&mut search, None, islands, &mut rest) {
                    if chain.goes_through(&mut search) {
                        run_over.extend(chain.stretches.iter().map(|x| (x.line, x.side)));
                    }
                }
                let mut over = Over::new();
                for chain in &stepped {
                    let mut parts = chain.stretches.iter();
                    let mut is_over = || parts.any(|x| run_over.contains(&(x.line, x.side)));
                    if !chain.is_inside() || chain.is_closed() && is_over() {
                        cross(&mut over, chain);
                    }
                }
                // Una línea suelta que queda entera ahí dentro la puede cruzar un solo eje: lo
                // que le queda entre las ruedas a ese también cuenta.
                let loose = |chain: &&Chain| chain.is_inside() && !chain.is_closed();
                let loose = stepped
                    .iter()
                    .filter(loose)
                    .filter(|chain| !chain.is_post());
                let loose = loose.flat_map(|chain| &chain.stretches);
                let loose: HashSet<usize> = loose.map(|part| part.line).collect();
                let axles = if loose.is_empty() {
                    Vec::new()
                } else {
                    self.axle_passes()
                };
                for axle in &axles {
                    let loose = all.clone().filter(|(line, _)| loose.contains(line));
                    let under = chains(&mut Search::new(vec![axle]), None, loose, &mut rest);
                    let crossed = under.iter().filter(|chain| !chain.is_inside());
                    crossed.for_each(|chain| cross(&mut over, chain));
                }
                for line in &mut lines {
                    if let Some(over) = over.get(&line.index) {
                        let its = (line.index, &obstacles[line.index]);
                        let marks = (&mut marks, gap);
                        *line = Line::of(its, &mut search, marks, over, &mut rest);
                    }
                }
                let stepped = (&stepped[..], &Drawing::new(obstacles));
                let found = deepest_of(stepped, (&mut search, &mut between), &mut rest);
                // Lo que solo toca una rueda que gira en su lugar: las franjas no la llevan.
                let hit = lines.iter().flat_map(|line| &line.hit);
                let hit: Vec<Aimed> = hit.map(|&side| (side, None)).collect();
                let least = found.map(|found| -found.distance);
                deepest(&mut search, &hit, least, &mut rest).or(found)
            }
        };
        Check {
            nearest,
            ..marked(lines)
        }
    }
}

/// Lo que se marca de cruce a cruce: de cada línea, por lado de ella.
type Over = HashMap<usize, HashMap<usize, Spans>>;

/// Suma a `over` una línea que cruza una rueda.
fn cross(over: &mut Over, chain: &Chain) {
    for part in &chain.stretches {
        let sides = over.entry(part.line).or_default();
        sides.entry(part.side).or_default().add(part.span);
    }
}

/// Una parte de una línea que se toca, y hacia dónde le queda el costado del vehículo hasta
/// el que se mide lo que se mete; `None`, hasta el borde que quede más cerca.
type Aimed = (Side, Option<Point>);

/// Si dos rumbos dan al mismo lado.
fn faces(a: Point, b: Point) -> bool {
    a.0 * b.0 + a.1 * b.1 > 0.0
}

/// Lo que más se mete alguna de `chains`, tramos de `drawing` dentro de `region`: la que
/// sale por un solo costado, hasta él; un poste, hasta el borde más cercano de lo que barren
/// las piezas de `touching`; las demás, lo menos que hay que correrlas (`way_out`). La que
/// sale por un costado y por el frente o la cola, lo que sea menos: hasta el costado, o lo que
/// queda pasado de ella, como con un andén casi de través.
fn deepest_of<'a>(
    (chains, drawing): (&[Chain], &Drawing),
    (touching, region): (&mut Search<'a>, &mut Search<'a>),
    rest: &mut dyn FnMut(),
) -> Option<Nearest> {
    /// Cuántas veces se corre, a lo más, una misma línea.
    const ENOUGH: usize = 8;
    let (mut one, mut posts, mut others) = (Vec::new(), Vec::new(), Vec::new());
    let mut either = Vec::new();
    for chain in chains {
        rest();
        if let Some(parts) = chain.aimed(region) {
            let parts = parts.into_iter().map(|(side, way)| (side, Some(way)));
            if chain.ends.is_empty() {
                one.extend(parts);
            } else {
                either.push((chain, parts.collect::<Vec<Aimed>>()));
            }
        } else if chain.is_post() {
            posts.extend(chain.sides.iter().map(|&side| (side, None)));
        } else {
            others.push(chain);
        }
    }
    let whole = |chain: &Chain| drawing.joined(chain.stretches.iter().map(|part| part.line));
    let least = |found: Option<Nearest>| found.map(|found| -found.distance);
    let mut best = deepest(region, &one, None, rest);
    best = deepest(touching, &posts, least(best), rest).or(best);
    for (chain, parts) in either {
        rest();
        let Some(mut found) = deepest(region, &parts, least(best), rest) else {
            continue;
        };
        let (_, parts) = movable((chain, drawing), whole(chain), region, rest);
        for &end in &chain.ends {
            let moving: Vec<_> = parts.iter().map(|&part| (part, end)).collect();
            found = clear(region, &moving, -found.distance, rest).unwrap_or(found);
        }
        if least(best).is_none_or(|least| -found.distance > least) {
            best = Some(found);
        }
    }
    // Una línea que va y viene la cruza muchas veces, y se corre entera: desde cualquier cruce
    // da lo mismo. Basta con unos pocos, que con miles tardaría minutos. Una isla, que puede
    // quedar entre las ruedas, se mira siempre.
    let mut moved: HashMap<usize, usize> = HashMap::new();
    for i in spread(others.len()) {
        rest();
        let chain = others[i];
        let is_open = !chain.is_closed();
        let times = |part: &chains::Stretch| moved.get(&part.line).copied();
        let times = chain.stretches.first().and_then(times);
        if is_open && times.is_some_and(|times| times >= ENOUGH) {
            continue;
        }
        let whole = whole(chain);
        for &line in whole.iter().flatten().filter(|_| is_open) {
            *moved.entry(line).or_default() += 1;
        }
        let other = (chain, drawing);
        best = way_out(other, whole, (touching, region), least(best), rest).or(best);
    }
    best
}

/// Los números hasta `n`, primero uno de cada tantos: con lo que dan esos, casi todos
/// los demás se descartan pronto.
fn spread(n: usize) -> impl Iterator<Item = usize> + Clone {
    let step = n.div_ceil(FIRST).max(1);
    let others = (0..n).filter(move |i| i % step != 0);
    (0..n).step_by(step).chain(others)
}

/// Lo que tiene adentro `chain`, unos tramos de `drawing` dentro de `region`, y lo que se
/// corre de ella: de una línea larga, como un muro, solo lo que tiene adentro; las demás,
/// enteras (`whole`, de `Drawing::joined`): la que viene en trozos es una sola.
fn movable(
    (chain, drawing): (&Chain, &Drawing),
    whole: Option<Vec<usize>>,
    region: &mut Search,
    rest: &mut dyn FnMut(),
) -> (Vec<Portion>, Vec<Portion>) {
    let sides_of = |&side: &Side| portions(region, &[(side, None)], rest);
    let inside: Vec<Portion> = chain.sides.iter().flat_map(sides_of).collect();
    let parts = whole.map(|whole| {
        let sides = whole
            .into_iter()
            .flat_map(|line| sides(&drawing.lines[line]));
        sides.map(Portion::of).collect()
    });
    let parts = parts.unwrap_or_else(|| inside.clone());
    (inside, parts)
}

/// Lo menos que hay que correr `chain`, unos tramos de `drawing` dentro de `region`, para
/// dejarla afuera. Una isla puede quedar entre las ruedas: basta con que no la toque
/// ninguna pieza de `touching`. `None` si no es más que `least`.
///
/// No basta con lo que le falta a cada punto suyo hasta el borde más cercano: de un
/// automóvil estacionado en medio de la huella, los de un lado saldrían por un costado y
/// los del otro por el otro, y corrido eso seguiría adentro. Se corre entero, también lo
/// que le asome, en 72 direcciones desde la de los costados: entre dos pasadas que se cruzan
/// se sale en diagonal, y con 24 el número decía hasta un 15 % de más. De una línea larga,
/// como un muro, se corre lo que tiene adentro, y si eso también es largo, en 24 direcciones
/// y además cada tramo hacia donde le queda el costado: la que sigue al vehículo por una
/// curva cede así, y no entera.
fn way_out<'a>(
    (chain, drawing): (&Chain, &Drawing),
    whole: Option<Vec<usize>>,
    (touching, region): (&mut Search<'a>, &mut Search<'a>),
    least: Option<f64>,
    rest: &mut dyn FnMut(),
) -> Option<Nearest> {
    /// Hasta dónde (m) se corre.
    const FAR: f64 = 50.0;
    let (inside, parts) = movable((chain, drawing), whole, region, rest);
    let centre = centre(&inside);
    let left = region.across(centre).map_or((0.0, 1.0), |[left, _]| left);
    // Cada tramo hacia su costado, y después todos hacia el mismo lado: primero los
    // cuartos de vuelta, que hacia un costado suele hacer falta menos.
    let mut apart: Vec<Vec<(Portion, Point)>> = Vec::new();
    if is_long(inside.iter().flat_map(|part| [part.line.0, part.line.1])) {
        let mut from = |at: Point| {
            let start = (at, region.follow(at, left));
            chain.followed(region, start).0
        };
        let last = chain.sides[chain.sides.len() - 1];
        let (aside, back) = (from(chain.sides[0].line.0), from(last.line.1));
        // Casi siempre da lo mismo desde las dos puntas, o el costado contrario. Donde se
        // cruzan varias pasadas se puede perder al seguirlo desde una de ellas.
        let along = |(a, b): (&(Side, Point), &(Side, Point))| a.1 .0 * b.1 .0 + a.1 .1 * b.1 .1;
        let mut both = aside.iter().zip(back.iter().rev()).map(along);
        let by = both.next().map_or(1.0, f64::signum);
        let same = both.all(|x| by * x > 0.99);
        let back = (!same).then_some(back);
        for aside in [Some(aside), back].iter().flatten() {
            apart.extend([1.0, -1.0].map(|by| {
                let aside = aside.iter();
                let aside = aside.map(|&(side, way)| (Portion::of(side), (by * way.0, by * way.1)));
                aside.collect()
            }));
        }
    }
    let quarter: u32 = if apart.is_empty() { 18 } else { 6 };
    let turns = (0..4 * quarter).filter(move |k| k % quarter != 0);
    let turns = (0..4).map(move |k| k * quarter).chain(turns);
    let together = turns.filter(|_| !inside.is_empty()).map(move |k| {
        let turn = std::f64::consts::FRAC_PI_2 * f64::from(k) / f64::from(quarter);
        let (s, c) = turn.sin_cos();
        (left.0 * c - left.1 * s, left.0 * s + left.1 * c)
    });
    let ways = || {
        let together = together.clone();
        let together = together.map(|way| parts.iter().map(|&part| (part, way)).collect());
        apart.iter().cloned().chain(together)
    };
    // Del borde de una rotonda, el centro queda afuera: no es una isla bajo el vehículo.
    let free = if chain.is_closed() && region.touches(centre, centre, 0.0) {
        touching
    } else {
        region
    };
    // Con otra que se mete bastante, casi todas quedan libres corridas eso.
    let is_less = |least: f64| {
        let mut ways = ways();
        ways.any(|moving: Vec<_>| moving.iter().all(|&part| is_free(free, part, least)))
    };
    if least.is_some_and(is_less) {
        return None;
    }
    let mut best: Option<Nearest> = None;
    for moving in ways() {
        rest();
        let most = best.map_or(FAR, |best| -best.distance);
        best = clear(free, &moving, most, rest).or(best);
    }
    let sides = chain.sides.iter().map(|&side| (side, None));
    let best = best.or_else(|| deepest(free, &sides.collect::<Vec<_>>(), least, rest));
    best.filter(|found| least.is_none_or(|least| -found.distance > least))
}

/// Un hueco en que una línea cabe justo, entre lo que barren dos ruedas, no sirve: el juego
/// (m) que tiene que quedarle.
const PLAY: f64 = 0.01;

/// Si `part`, corrido `by` m hacia `way`, queda libre, y también `PLAY` más allá.
fn is_free(search: &mut Search, (part, way): (Portion, Point), by: f64) -> bool {
    let mut touches = |by: f64, reach: f64| {
        let (p, q) = part.moved(way, by);
        search.touches(p, q, part.radius + reach)
    };
    !touches(by + HAIR, 0.0) && !touches(by + PLAY, TOUCH)
}

/// Cuánto hay que correr `parts`, todos lo mismo y cada uno hacia su lado, para que no los
/// toque ninguna pieza, con el juego `PLAY`. `None` si son `most` m o más, o si no los toca
/// ninguna.
fn clear(
    search: &mut Search,
    parts: &[(Portion, Point)],
    most: f64,
    rest: &mut dyn FnMut(),
) -> Option<Nearest> {
    let mut held = Held::new(most + 2.0 * PLAY);
    let (mut by, mut free, mut seen) = (0.0, 0, vec![false; parts.len()]);
    // De lo que estorba a unos pocos sale casi siempre la respuesta, y los demás solo hay
    // que comprobarlos en ella.
    let mut order = spread(parts.len()).cycle();
    while free < parts.len() {
        rest();
        let i = order.next()?;
        if seen[i] || free > 0 && is_free(search, parts[i], by) {
            free += 1;
            continue;
        }
        (seen[i], free) = (true, 1);
        let (Portion { line, radius, .. }, way) = parts[i];
        search.hold(&mut held, i, (line, radius), way);
        by = held.gap(PLAY).filter(|&by| by < most)?;
    }
    let (i, piece) = held.last(by)?;
    let (part, way) = parts[i];
    let (p, q) = part.moved(way, by);
    let on = search.closest(piece, p, q);
    Some(Nearest {
        distance: -by,
        on_vehicle: on,
        on_obstacle: (on.0 - by * way.0, on.1 - by * way.1),
        frame: search.frame(piece, on),
    })
}

/// Si algo que pasa por `points` es largo, como un muro o una solera, y no algo que se
/// corre entero, como un automóvil o una isla: si mide más de 8 m de punta a punta, hacia
/// donde sea que vaya en el plano.
fn is_long(points: impl Iterator<Item = Point> + Clone) -> bool {
    let farthest = |from: Point| {
        let off = |p: &Point| (p.0 - from.0).hypot(p.1 - from.1);
        let all = points.clone().filter(is_finite);
        all.map(|p| (off(&p), p)).max_by(|a, b| a.0.total_cmp(&b.0))
    };
    // De un punto al más lejano, y de ese al suyo: nunca es más que lo que mide.
    let first = points.clone().find(is_finite);
    let end = first.and_then(farthest).and_then(|(_, end)| farthest(end));
    end.is_some_and(|(long, _)| long > 8.0)
}

/// El centro de `parts`, por su largo: no depende de en cuántos lados vengan partidos.
fn centre(parts: &[Portion]) -> Point {
    let long: f64 = parts.iter().map(Portion::length).sum();
    let add = |c: Point, part: &Portion| {
        let ((x, y), part) = (part.middle(), part.length() / long);
        (c.0 + part * x, c.1 + part * y)
    };
    parts.iter().fold((0.0, 0.0), add)
}

/// Lo que se marca de una línea.
struct Line {
    /// Su lugar entre todas.
    index: usize,
    touched: Vec<Vec<Point>>,
    near: Vec<Vec<Point>>,
    /// Los lados que se tocan, y los que solo quedan cerca.
    hit: Vec<Side>,
    close: Vec<Side>,
}

impl Line {
    /// Lo que se marca de `obstacle`, que se toca además en `over`: de cada lado, lo
    /// que ya se midió de cruce a cruce, y no hace falta medir otra vez.
    fn of(
        (index, obstacle): (usize, &Obstacle),
        search: &mut Search,
        (marks, gap): (&mut Marks, f64),
        over: &HashMap<usize, Spans>,
        rest: &mut dyn FnMut(),
    ) -> Self {
        let (mut hits, mut nears) = (Runs::default(), Runs::default());
        let (mut hit, mut close) = (Vec::new(), Vec::new());
        for (k, side) in sides(obstacle).into_iter().enumerate() {
            rest();
            let (touch, near) = (side.radius + TOUCH, side.radius + gap - TOUCH);
            search.marks(marks.of(side.line, touch, near));
            if let Some(over) = over.get(&k) {
                if !marks.touched.without(over).is_empty() {
                    hit.push(side);
                }
                over.iter().for_each(|span| marks.touched.add(span));
            } else if !marks.touched.is_empty() {
                hit.push(side);
            } else if !marks.close.is_empty() {
                close.push(side);
            }
            hits.add(side.line, &marks.touched);
            nears.add(side.line, &marks.close.without(&marks.touched));
        }
        Line {
            index,
            touched: hits.finish(obstacle),
            near: nears.finish(obstacle),
            hit,
            close,
        }
    }
}

/// Las marcas de todas, sin la distancia menor.
fn marked(lines: Vec<Line>) -> Check {
    let mut out = Check::default();
    for line in lines {
        out.touched.extend(line.touched);
        out.near.extend(line.near);
    }
    out
}

/// `rest`, si ya pasó un segundo desde la última vez.
fn every_second(rest: &dyn Fn()) -> impl FnMut() + '_ {
    let mut last = Instant::now();
    move || {
        if last.elapsed() >= Duration::from_secs(1) {
            rest();
            last = Instant::now();
        }
    }
}

/// Las unidades remolcadas de `vehicle` donde quedan estacionadas, en la postura
/// `frame`, un obstáculo para el tractor que sigue solo: el contorno de cada una,
/// los neumáticos que asomen de él y su lanza.
pub fn parked(vehicle: &Vehicle, frame: &Frame) -> Vec<Obstacle> {
    let line = |points: Vec<Point>| Obstacle {
        points,
        radius: 0.0,
    };
    let ring = |mut points: Vec<Point>| {
        points.extend(points.first().copied());
        line(points)
    };
    let mut out = Vec::new();
    let pairs = vehicle.units.windows(2).zip(frame.units.windows(2));
    for (units, poses) in pairs {
        let ([lead, unit], [tow, pose]) = (units, poses) else {
            continue;
        };
        out.push(ring(unit_outline(unit, pose)));
        let hitch = lead.hitch_from_rear_axle.unwrap_or(0.0);
        let pivot = tow.world_point(-hitch, 0.0);
        let arms = drawbar(pivot, *pose, unit.rear_axle.position, unit.width);
        out.extend(arms.map(|arms| line(arms.to_vec())));
    }
    if out.is_empty() {
        return out;
    }
    let poles = Pole::all(vehicle).into_iter();
    let poles = poles.filter_map(|pole| pole.ends(&frame.units));
    out.extend(poles.map(|ends| ring(Pole::bar(ends, POLE_HALF, [0.0, 1.0]).to_vec())));
    let still = Footprint::new(vehicle, std::slice::from_ref(frame));
    let tyres = still.tracks.iter().filter(|track| track.body);
    out.extend(tyres.filter_map(|track| match &track.part {
        Part::Tyre(tyre, _) if tyre.unit > 0 => {
            let mut corners = Vec::new();
            tyre.at(&track.poses, 0, &mut corners);
            Some(ring(corners))
        }
        _ => None,
    }));
    out
}

/// Desde qué postura de `frames` (su índice) el tractor `vehicle` puede volver a
/// tocar las unidades `parked` que dejó: la que más se separa de ellas antes de
/// acercarse de nuevo. Al partir va encima de ellas y al alejarse les pasa cerca,
/// y nada de eso es un choque. `None` si no llega a separarse o si solo se aleja.
pub fn comes_back(vehicle: &Vehicle, frames: &[Frame], parked: &[Obstacle]) -> Option<usize> {
    /// A cuánto (m) ya se separó, y cuánto se tiene que acercar para que cuente.
    const APART: f64 = 0.05;
    const NEARER: f64 = 0.005;
    let footprint = Footprint::new(vehicle, frames);
    let tracks = footprint.tracks.iter().filter(|track| track.body).collect();
    let mut search = Search::new(tracks);
    let sides: Vec<Side> = parked.iter().flat_map(sides).collect();
    let mut farthest: Option<(f64, usize)> = None;
    for k in 0..frames.len() {
        let off = search.off(k, &sides);
        match farthest {
            None if off <= APART => {}
            Some((far, _)) if off <= far => {
                if far - off > NEARER {
                    return farthest.map(|(_, k)| k);
                }
            }
            _ => farthest = Some((off, k)),
        }
    }
    None
}

/// Un lado de una línea, con el radio de ella.
#[derive(Debug, Clone, Copy)]
struct Side {
    line: (Point, Point),
    radius: f64,
}

/// El radio de una línea; ninguno, si no es positivo.
fn radius(obstacle: &Obstacle) -> f64 {
    obstacle.radius.max(0.0)
}

fn is_finite(p: &Point) -> bool {
    p.0.is_finite() && p.1.is_finite()
}

/// Los lados con largo de una línea; de un poste, o de un punto que quedó suelto, el
/// que va de él a él mismo.
fn sides(obstacle: &Obstacle) -> Vec<Side> {
    let radius = radius(obstacle);
    let mut out = Vec::new();
    for points in obstacle.points.split(|p| !is_finite(p)) {
        let before = out.len();
        let pairs = points.windows(2).map(|w| (w[0], w[1]));
        let long = pairs.filter(|(p, q)| p != q);
        out.extend(long.map(|line| Side { line, radius }));
        if let (true, Some(&p)) = (out.len() == before, points.first()) {
            let line = (p, p);
            out.push(Side { line, radius });
        }
    }
    out
}

/// Una caja sin nada: [x mínimo, y mínimo, x máximo, y máximo].
const NOWHERE: [f64; 4] = [
    f64::INFINITY,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NEG_INFINITY,
];

/// La caja de dos cajas.
fn both(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// La caja de unos puntos.
fn boxed(points: &[Point]) -> [f64; 4] {
    let boxes = points.iter().map(|&(x, y)| [x, y, x, y]);
    boxes.fold(NOWHERE, both)
}

/// Lo que separa dos cajas.
fn apart(a: [f64; 4], b: [f64; 4]) -> f64 {
    let along = (b[0] - a[2]).max(a[0] - b[2]).max(0.0);
    along.hypot((b[1] - a[3]).max(a[1] - b[3]).max(0.0))
}

/// Los tramos marcados de una línea, armados lado por lado: los que siguen de un
/// lado al otro son uno.
#[derive(Default)]
struct Runs {
    done: Vec<Vec<Point>>,
    /// El que llegó al final del último lado.
    open: Option<Vec<Point>>,
}

impl Runs {
    fn add(&mut self, (p, q): (Point, Point), spans: &Spans) {
        let mut open = self.open.take();
        for (from, to) in spans.iter() {
            let mut run = match open.take() {
                Some(run) if from <= 0.0 && run.last() == Some(&p) => run,
                before => {
                    self.done.extend(before);
                    vec![along(p, q, from)]
                }
            };
            let end = along(p, q, to);
            if run[run.len() - 1] != end {
                run.push(end);
            }
            if to >= 1.0 {
                self.open = Some(run);
            } else {
                self.done.push(run);
            }
        }
        self.done.extend(open);
    }

    /// Todos. En una línea cerrada, el último sigue en el primero si pasa por
    /// donde se cierra.
    fn finish(mut self, obstacle: &Obstacle) -> Vec<Vec<Point>> {
        self.done.extend(self.open.take());
        let (first, last) = (obstacle.points.first(), obstacle.points.last());
        let closes = obstacle.points.len() > 2 && first == last;
        if closes && self.done.len() > 1 {
            let seam = first.copied();
            let starts = self.done[0].first().copied() == seam;
            let ends = self.done.last().and_then(|run| run.last()).copied() == seam;
            if starts && ends {
                let first = self.done.remove(0);
                let last = self.done.len() - 1;
                self.done[last].extend_from_slice(&first[1..]);
            }
        }
        self.done
    }
}

/// De muchas líneas se mira primero una de cada tantas, repartidas por todas.
const FIRST: usize = 64;

/// Lo más cerca que pasan las piezas de alguno de `sides`.
fn nearest(search: &mut Search, sides: &[Side]) -> Option<Closest> {
    let mut best = Closest::NONE;
    // Con una buena distancia, los demás casi no abren cajas.
    for step in [FIRST, 1] {
        for side in sides.iter().step_by(step) {
            search.nearest(side.line, side.radius, &mut best);
        }
    }
    best.at.map(|_| best)
}

impl Closest {
    fn measured(self, search: &mut Search) -> Nearest {
        let (x, on) = (self.x, self.on);
        let apart = (on.0 - x.0).hypot(on.1 - x.1);
        // El borde de un poste, hacia el vehículo; si su centro está justo en él,
        // hacia adentro.
        let toward = match self.at {
            _ if apart > HAIR => ((on.0 - x.0) / apart, (on.1 - x.1) / apart),
            Some(at) if self.radius > 0.0 => search.inward(at, x),
            _ => (0.0, 0.0),
        };
        Nearest {
            distance: self.off,
            on_vehicle: on,
            on_obstacle: (x.0 + self.radius * toward.0, x.1 + self.radius * toward.1),
            frame: self.at.map_or(0, |at| search.frame(at, x)),
        }
    }
}

/// Con cuánta precisión (m) se busca el punto más hondo, en un tramo y entre todos.
const FINE: f64 = 1e-4;
/// Un pelo (m) con que se agrandan las piezas al buscar su borde: dos que se
/// tocan en un lado quedan, por el redondeo, con una rendija que no existe.
const HAIR: f64 = 1e-7;
/// Los largos (m) en que se parte lo que se mete una línea: para medirlo, y lo
/// menos con que se descarta sin medir.
const PORTION: f64 = 1.0;
const SHORT: f64 = 0.004;

/// Un tramo de una línea que se mete en la huella.
#[derive(Clone, Copy)]
struct Portion {
    line: (Point, Point),
    radius: f64,
    /// Hacia dónde le queda el costado hasta el que se mide lo que se mete, si es uno solo.
    toward: Option<Point>,
}

impl Portion {
    fn of(side: Side) -> Self {
        Portion {
            line: side.line,
            radius: side.radius,
            toward: None,
        }
    }

    fn length(&self) -> f64 {
        let (p, q) = self.line;
        (q.0 - p.0).hypot(q.1 - p.1)
    }

    fn middle(&self) -> Point {
        along(self.line.0, self.line.1, 0.5)
    }

    /// Sus puntas, corrido `by` m hacia `way`.
    fn moved(&self, way: Point, by: f64) -> (Point, Point) {
        let at = |p: Point| (p.0 + by * way.0, p.1 + by * way.1);
        (at(self.line.0), at(self.line.1))
    }

    /// Hacia dónde puede quedar más cerca el borde de la huella: a los costados de
    /// la marcha de lo que la cubre (`Search::across`) y a los de ella, o a todos
    /// lados si es un punto. Si se mide hacia un solo costado, hacia él.
    fn ways(&self, search: &mut Search) -> Vec<Point> {
        if let Some(way) = self.toward {
            return fan(way).to_vec();
        }
        let ((p, q), length) = (self.line, self.length());
        let across = search.across(self.middle());
        let mut ways: Vec<Point> = across.into_iter().flatten().collect();
        if length > 0.0 {
            let (x, y) = ((p.1 - q.1) / length, (q.0 - p.0) / length);
            ways.extend([(x, y), (-x, -y)]);
        } else {
            ways.extend(DIRECTIONS);
        }
        ways
    }
}

/// El punto más hondo de una línea.
#[derive(Clone, Copy)]
struct Deep {
    /// Lo que se mete, radio incluido.
    depth: f64,
    x: Point,
    /// El punto del borde de la huella más cercano a él.
    border: Point,
    radius: f64,
}

/// Lo que más se mete alguno de `sides`, que se tocan: de su punto más hondo al
/// borde de la huella. Otro punto puede meterse `FINE` más, no más que eso.
/// `None` si no hay ninguno, o si ninguno se mete más que `least`.
///
/// Cuánto se mete un punto solo lo dice el borde de la unión de las piezas, y
/// unirlas es lo caro: se une nada más lo que rodea a un tramo (`Borders`), y solo
/// si puede ser más hondo que lo ya medido (`shallow`).
fn deepest(
    search: &mut Search,
    sides: &[Aimed],
    least: Option<f64>,
    rest: &mut dyn FnMut(),
) -> Option<Nearest> {
    let lines: Vec<Side> = sides.iter().map(|&(side, _)| side).collect();
    let outside = nearest(search, &lines)?;
    let portions = portions(search, sides, rest);
    // Unos pocos primero, del que a ojo se mete más al que menos: con uno bien hondo,
    // casi todos los demás se descartan.
    let some = (0..portions.len()).step_by(portions.len().div_ceil(FIRST).max(1));
    let mut some: Vec<(f64, usize)> = some.map(|i| (guess(search, &portions[i]), i)).collect();
    some.sort_by(|a, b| b.0.total_cmp(&a.0));
    let order = some.into_iter().map(|(_, i)| i).chain(0..portions.len());
    let mut borders = Borders {
        cells: HashMap::new(),
        joined: 0,
        rest,
    };
    let mut best: Option<(Deep, Option<Point>)> = None;
    for i in order {
        (borders.rest)();
        let most = best.as_ref().map(|(deep, _)| deep.depth).or(least);
        if most.is_none_or(|most| !shallow(search, &portions[i], most + FINE)) {
            let found = measure(search, &mut borders, &portions[i]);
            if most.is_none_or(|most| found.depth > most) {
                best = Some((found, portions[i].toward));
            }
        }
    }
    // Una línea con ancho, o un poste, se mete por su borde aunque su eje no entre.
    let rim = -outside.off;
    let Some((best, toward)) = best.filter(|(deep, _)| deep.depth >= rim) else {
        let deeper = least.is_none_or(|least| rim > least);
        return deeper.then(|| outside.measured(search));
    };
    let Deep { x, border, .. } = best;
    let apart = (x.0 - border.0).hypot(x.1 - border.1);
    // El borde de un poste, hacia adentro del vehículo.
    let part = if apart > 0.0 {
        best.radius / apart
    } else {
        0.0
    };
    let (at, near) = match toward {
        Some(_) => (search.touching(border, border, 2.0 * HAIR), border),
        None => (search.deepest_piece(x, -HAIR).map(|(_, at)| at), x),
    };
    Some(Nearest {
        distance: -best.depth,
        on_vehicle: border,
        on_obstacle: (x.0 + part * (x.0 - border.0), x.1 + part * (x.1 - border.1)),
        frame: at.or(outside.at).map_or(0, |at| search.frame(at, near)),
    })
}

/// Lo que se mete en la huella de cada uno de `sides`, en tramos de no más de
/// `PORTION`.
fn portions(search: &mut Search, sides: &[Aimed], rest: &mut dyn FnMut()) -> Vec<Portion> {
    let mut portions = Vec::new();
    let mut marks = Marks::default();
    for &(side, toward) in sides {
        rest();
        search.marks(marks.of(side.line, 0.0, 0.0));
        let (p, q) = side.line;
        for (from, to) in marks.touched.iter() {
            let (a, b) = (along(p, q, from), along(p, q, to));
            let n = ((b.0 - a.0).hypot(b.1 - a.1) / PORTION).ceil().max(1.0);
            portions.extend((0..n as usize).map(|k| Portion {
                line: (along(a, b, k as f64 / n), along(a, b, (k + 1) as f64 / n)),
                radius: side.radius,
                toward,
            }));
        }
    }
    portions
}

/// Lo que `portion` se mete a ojo, radio incluido: lo que le falta a su mitad para
/// salir por donde se mide. El borde nunca queda más lejos.
fn guess(search: &mut Search, portion: &Portion) -> f64 {
    /// Más que esto (m) no hace falta saberlo.
    const MOST: f64 = 10.0;
    let ways = portion.ways(search).into_iter();
    let off = ways.fold(MOST, |off, way| {
        exit(search, portion.middle(), way, off).unwrap_or(off)
    });
    off + portion.radius
}

/// Si ningún punto de `portion` se mete más de `depth` m, radio incluido: si,
/// corrido eso o menos hacia un lado, queda entero fuera de la huella, o si pasa
/// con cada una de sus mitades. Si se mide hacia un costado, tiene que salir por él.
fn shallow(search: &mut Search, portion: &Portion, depth: f64) -> bool {
    let ((p, q), middle) = (portion.line, portion.middle());
    let (most, half) = ((depth - portion.radius).max(0.0), portion.length() / 2.0);
    let ways = portion.ways(search);
    let leaves = |search: &mut Search, way: Point, by: f64| {
        let (x, y) = (by * way.0, by * way.1);
        let free = !search.touches((p.0 + x, p.1 + y), (q.0 + x, q.1 + y), HAIR);
        // Junto a la última postura, su medio puede salir por el costado y una punta, por
        // el frente.
        let mut ends = [middle, p, q].into_iter();
        free && (portion.toward.is_none() || ends.all(|x| exits(search, portion, x, (way, by))))
    };
    // Los demás puntos quedan a no más de la mitad de su largo del medio, si por donde sale
    // él también les queda hacia ese costado.
    let near = (most - half).max(0.0);
    let clears = |search: &mut Search, way: Point| {
        let by = exit(search, middle, way, near);
        let by = by.filter(|&by| leaves_by(search, portion, middle, (way, by)));
        by.is_some_and(|by| {
            let on = (middle.0 + by * way.0, middle.1 + by * way.1);
            [p, q].iter().all(|&x| is_toward(x, on, portion.toward))
        })
    };
    if portion.toward.is_some() && ways.iter().any(|&way| clears(search, way))
        || ways.iter().any(|&way| leaves(search, way, most))
    {
        return true;
    }
    // A esa distancia puede barrer otra rueda, y quedar libre lo de en medio.
    let before = ways.iter().any(|&way| {
        let by = exit(search, middle, way, most).map(|by| by + half + 2.0 * HAIR);
        by.is_some_and(|by| by < most && leaves(search, way, by))
    });
    before
        || 2.0 * half > SHORT
            && [(p, middle), (middle, q)]
                .into_iter()
                .all(|line| shallow(search, &Portion { line, ..*portion }, depth))
}

/// Si `x` sale de la huella a no más de `most` m hacia `way`, y por el costado hacia el
/// que se mide `portion`.
fn exits(search: &mut Search, portion: &Portion, x: Point, (way, most): (Point, f64)) -> bool {
    let by = exit(search, x, way, most);
    by.is_some_and(|by| leaves_by(search, portion, x, (way, by)))
}

/// Si `x`, que sale de la huella a `by` m hacia `way`, sale por el costado hacia el que
/// se mide `portion`.
fn leaves_by(search: &mut Search, portion: &Portion, x: Point, (way, by): (Point, f64)) -> bool {
    let by = by + TOUCH;
    let out = (x.0 + by * way.0, x.1 + by * way.1);
    let mut sides = search.sides(out, 2.0 * TOUCH).into_iter();
    portion
        .toward
        .is_some_and(|way| sides.any(|side| faces(side, way)))
}

/// Ocho direcciones, cada 45°.
const DIRECTIONS: [Point; 8] = {
    const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
    [
        (1.0, 0.0),
        (D, D),
        (0.0, 1.0),
        (-D, D),
        (-1.0, 0.0),
        (-D, -D),
        (0.0, -1.0),
        (D, -D),
    ]
};

/// `way` y cuatro direcciones a sus lados, cada 30°.
fn fan(way: Point) -> [Point; 5] {
    const H: f64 = 0.866_025_403_784_438_6;
    [(1.0, 0.0), (H, 0.5), (H, -0.5), (0.5, H), (0.5, -H)]
        .map(|(c, s)| (way.0 * c - way.1 * s, way.0 * s + way.1 * c))
}

/// A cuántos metros de `x` se sale de la huella yendo hacia `way`: el borde nunca
/// queda más lejos. `None` si a `most` metros aún no se sale.
fn exit(search: &mut Search, x: Point, way: Point, most: f64) -> Option<f64> {
    let end = (x.0 + most * way.0, x.1 + most * way.1);
    let mut marks = Marks::default();
    search.marks(marks.of((x, end), HAIR, 0.0));
    let covered = marks.touched.iter().next();
    let covered = covered.filter(|span| span.0 <= 0.0);
    let out = covered.map_or(0.0, |span| span.1);
    (out < 1.0).then_some(out * most)
}

/// Un lado del borde de la huella: de dónde sale y cuánto avanza.
type Edge = (Point, Point);

/// Hasta qué distancia (m) se busca el borde de un costado: si no está ahí, vale el
/// más cercano de cualquiera.
const FAR: f64 = 50.0;

/// El borde de la huella por casillas: unir las piezas es lo caro, y muchos tramos
/// caen en la misma.
struct Borders<'a> {
    cells: HashMap<(i64, i64), Cell>,
    /// Cuántas piezas se han unido, contando cada una cada vez.
    joined: usize,
    rest: &'a mut dyn FnMut(),
}

/// El borde de la huella alrededor del centro de una casilla.
#[derive(Default)]
struct Cell {
    /// Hasta qué distancia (m) del centro se conoce.
    known: f64,
    /// Sus lados, y hacia dónde queda en cada uno el costado del vehículo (`Search::sides`),
    /// si ya se miró.
    edges: Vec<(Edge, Option<Vec<Point>>)>,
}

impl Borders<'_> {
    /// Los lados del borde entre los que está el más cercano a cualquier punto de `p`–`q`;
    /// con `toward`, el más cercano del costado que queda hacia ahí. `None` si no hay
    /// ninguno a menos de `FAR`. Se busca primero a no más de `reach` m de su medio.
    fn near(
        &mut self,
        search: &mut Search,
        (p, q): (Point, Point),
        toward: Option<Point>,
        mut reach: f64,
    ) -> Option<Vec<Edge>> {
        let (x, around) = (along(p, q, 0.5), (q.0 - p.0).hypot(q.1 - p.1) / 2.0);
        loop {
            let edges = self.around(search, x, reach);
            let off = |edge: &Edge| to_side(x, edge.0, edge.1).0;
            let mut close: Vec<(f64, usize)> = edges
                .iter()
                .enumerate()
                .map(|(i, (edge, _))| (off(edge), i))
                .filter(|&(off, _)| off <= reach)
                .collect();
            close.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            // Hasta dónde hace falta mirar: lo dice el más cercano a `x` por donde se sale
            // de la huella desde todo el tramo.
            let (mut most, mut out) = (f64::INFINITY, Vec::new());
            for (off, i) in close {
                if off > most {
                    break;
                }
                let (edge, sides) = &mut edges[i];
                let mut faces_it = |way: Point| {
                    let sides = sides.get_or_insert_with(|| search.sides_at(*edge));
                    sides.iter().any(|&side| faces(side, way))
                };
                if toward.is_none_or(&mut faces_it) {
                    if [p, q].iter().all(|&x| !to_border(x, edge, toward).0) {
                        most = most.min(off + 2.0 * around);
                    }
                    out.push(*edge);
                }
            }
            if most <= reach {
                return Some(out);
            }
            if most == f64::INFINITY && reach > FAR {
                return None;
            }
            reach = (most + HAIR).min(2.0 * reach);
        }
    }

    /// Los lados del borde en la casilla de `x`: todos los que le quedan a no más de
    /// `reach` m, y algunos más.
    fn around(
        &mut self,
        search: &mut Search,
        x: Point,
        reach: f64,
    ) -> &mut [(Edge, Option<Vec<Point>>)] {
        /// El lado de una casilla (m).
        const CELL: f64 = 1.0;
        /// Hasta cuántas piezas se unen todas de una vez: es cosa de segundos.
        const MOST: usize = 200_000;
        /// La casilla de cuando se unen todas.
        const WHOLE: (i64, i64) = (i64::MAX, i64::MAX);
        let (i, j) = ((x.0 / CELL).floor(), (x.1 / CELL).floor());
        let centre = ((i + 0.5) * CELL, (j + 0.5) * CELL);
        let far = (x.0 - centre.0).hypot(x.1 - centre.1) + reach;
        // Un vehículo que maniobra en un patio pasa muchas veces por cada parte, y cada
        // casilla une casi todas sus piezas: si ya se unieron más de las que hay, sale a
        // cuenta unirlas todas.
        let steps = search.steps();
        let whole = self.joined > steps && steps <= MOST;
        let its = if whole { WHOLE } else { (i as i64, j as i64) };
        let cell = self.cells.entry(its).or_default();
        if cell.known < far {
            let known = if whole {
                f64::INFINITY
            } else {
                far + CELL / 2.0
            };
            // Dentro de ese círculo, la unión de las piezas que llegan a él es la
            // de todas.
            let hulls = search.around(centre, known);
            self.joined += hulls.len();
            let hulls: Vec<_> = hulls.iter().map(|hull| grown(hull, HAIR)).collect();
            let rings = union_of(&hulls, self.rest);
            let edges = rings.iter().flat_map(|ring| edges_of(ring));
            let inside = edges.filter(|&(a, edge)| to_side(centre, a, edge).0 <= known);
            *cell = Cell {
                known,
                edges: inside.map(|edge| (edge, None)).collect(),
            };
        }
        &mut cell.edges
    }
}

/// Los lados de un anillo, los largos en trozos: uno puede seguir más allá de donde se
/// juntan dos pasadas, y no ser del mismo costado en todo su largo.
fn edges_of(ring: &[Point]) -> impl Iterator<Item = Edge> + '_ {
    let next = ring.iter().cycle().skip(1);
    let sides = ring.iter().zip(next);
    sides.flat_map(|(a, b)| {
        let edge = (b.0 - a.0, b.1 - a.1);
        let n = (edge.0.hypot(edge.1) / PORTION).ceil();
        let part = (edge.0 / n, edge.1 / n);
        (0..n as usize).map(move |k| {
            let from = (a.0 + k as f64 * part.0, a.1 + k as f64 * part.1);
            (from, part)
        })
    })
}

/// A cuánto de `x`, que está dentro de la huella, pasa el lado `(a, edge)` de su borde, y
/// en qué punto; primero, si no es por ahí por donde se sale de ella. No lo es si a ese
/// punto se llega desde afuera: queda detrás de un hueco de la huella, y es el de otra
/// pasada, o el de adentro de una rueda separada de la carrocería. Ni lo es, si se mide
/// hacia un costado (`toward`), si no queda hacia él, a más de 60°: es el de una esquina del
/// otro, donde se cruza otra pasada.
fn to_border(x: Point, &(a, edge): &Edge, toward: Option<Point>) -> (bool, f64, Point) {
    let (off, on) = to_side(x, a, edge);
    let (u, v) = (on.0 - x.0, on.1 - x.1);
    // La huella le queda al lado a la izquierda.
    let is_behind = u * edge.1 - v * edge.0 < -HAIR * edge.0.hypot(edge.1);
    (is_behind || !is_toward(x, on, toward), off, on)
}

/// Si `on` queda desde `x` hacia el costado que se mide, a no más de 60°.
fn is_toward(x: Point, on: Point, toward: Option<Point>) -> bool {
    let (u, v) = (on.0 - x.0, on.1 - x.1);
    toward.is_none_or(|way| u * way.0 + v * way.1 >= 0.5 * u.hypot(v) - HAIR)
}

/// El punto más hondo de `portion`.
fn measure(search: &mut Search, borders: &mut Borders, portion: &Portion) -> Deep {
    let (p, q) = portion.line;
    let length = portion.length();
    let middle = portion.middle();
    let mut off: Option<f64> = None;
    if portion.toward.is_some() {
        for way in portion.ways(search) {
            let out = exit(search, middle, way, off.unwrap_or(FAR));
            off = out
                .filter(|&by| leaves_by(search, portion, middle, (way, by)))
                .or(off);
        }
    }
    let mut far = 8.0;
    while off.is_none() {
        for way in DIRECTIONS {
            off = exit(search, middle, way, off.unwrap_or(far)).or(off);
        }
        far *= 2.0;
    }
    let reach = off.unwrap_or(far) + length + 2.0 * HAIR;
    let edges = borders.near(search, portion.line, portion.toward, reach);
    let toward = portion.toward.filter(|_| edges.is_some());
    let edges = edges
        .or_else(|| borders.near(search, portion.line, None, reach))
        .unwrap_or_default();
    let at = |t: f64| {
        let x = along(p, q, t);
        let found = edges.iter().map(|edge| to_border(x, edge, toward));
        let (_, depth, on) = found
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .unwrap_or((false, HAIR, x));
        (depth - HAIR, x, on)
    };
    let mut best = (at(0.0), 0.0);
    let mut near = 0.5;
    if length > 0.0 {
        let end = at(1.0);
        if end.0 > best.0 .0 {
            best = (end, 1.0);
        }
        // La distancia al borde cambia a lo más un metro por metro.
        let mut left = vec![(0.0, 1.0)];
        while let Some((from, to)) = left.pop() {
            let middle = (from + to) / 2.0;
            let found = at(middle);
            if found.0 > best.0 .0 {
                (best, near) = ((found, middle), (to - from) / 2.0);
            }
            if found.0 + (to - from) * length / 2.0 > best.0 .0 + FINE {
                left.extend([(from, middle), (middle, to)]);
            }
        }
        // Y se afina alrededor del mejor.
        let (mut from, mut to) = ((best.1 - near).max(0.0), (best.1 + near).min(1.0));
        while (to - from) * length > 1e-9 {
            let third = (to - from) / 3.0;
            let (a, b) = (at(from + third), at(to - third));
            for found in [(a, from + third), (b, to - third)] {
                if found.0 .0 > best.0 .0 {
                    best = found;
                }
            }
            if a.0 < b.0 {
                from += third;
            } else {
                to -= third;
            }
        }
    }
    let ((depth, x, border), _) = best;
    Deep {
        depth: depth + portion.radius,
        x,
        border,
        radius: portion.radius,
    }
}

/// La envolvente convexa de `points` con pocos vértices: sin los que asoman a lo más 1 mm
/// de su lado (`simplified`), y agrandada eso.
fn coarse(points: &mut [Point]) -> Vec<[f64; 2]> {
    const OFF: f64 = 0.001;
    // Recorrida al revés, los que asoman quedan del lado de adentro de la cuerda.
    let ring: Vec<Point> = convex_hull(points)
        .iter()
        .rev()
        .map(|p| (p[0], p[1]))
        .collect();
    let ring: Vec<[f64; 2]> = simplified(&ring).iter().rev().map(|p| [p.0, p.1]).collect();
    grown(&ring, OFF)
}

/// La convexa `hull` agrandada `by` m por lado.
fn grown(hull: &[[f64; 2]], by: f64) -> Vec<[f64; 2]> {
    let n = hull.len();
    let outward = |i: usize| {
        let (a, b) = (hull[i], hull[(i + 1) % n]);
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let length = x.hypot(y);
        (y / length, -x / length)
    };
    (0..n)
        .map(|i| {
            let (a, b) = (outward((i + n - 1) % n), outward(i));
            // El vértice va por la bisectriz de sus dos lados.
            let part = by / (1.0 + a.0 * b.0 + a.1 * b.1).max(0.1);
            [
                hull[i][0] + part * (a.0 + b.0),
                hull[i][1] + part * (a.1 + b.1),
            ]
        })
        .collect()
}

/// El contorno de la huella `body` (`Sweep::body`) a `gap` metros, con las
/// esquinas redondas: anillos cerrados, los exteriores antihorarios y los huecos
/// horarios. Nunca va por dentro de esa distancia; por fuera, a lo más 2,5 mm con
/// una separación de hasta 10 m. Con una que no es positiva, o si algo no es
/// finito, la huella misma.
pub fn outline(body: &[Vec<Point>], gap: f64) -> Vec<Vec<Point>> {
    let finite = gap.is_finite() && body.iter().flatten().all(is_finite);
    if !finite || gap <= 0.0 {
        return body.to_vec();
    }
    /// Lo más que se aparta (m) de un arco su cuerda, y los ángulos (rad) entre
    /// los que la biblioteca acepta partirlo.
    const SAGITTA: f64 = 0.0005;
    const STEPS: (f64, f64) = (std::f64::consts::PI / 100.0, 0.1);
    let step = (2.0 * (gap / (gap + SAGITTA)).acos()).clamp(STEPS.0, STEPS.1);
    let rings: Vec<Vec<[f64; 2]>> = body
        .iter()
        .map(|ring| simplified(ring).iter().map(|&(x, y)| [x, y]).collect())
        .collect();
    // Los arcos van por cuerdas: corridos un poco más, ninguna queda a menos de
    // `gap`. Con los enteros de 32 bits con que la biblioteca calcula si no se le
    // pide otra cosa, en un recorrido de kilómetros salen tramos que tocan la
    // huella.
    let style = OutlineStyle::new(gap / (step / 2.0).cos()).line_join(LineJoin::Round(step));
    rings
        .outline_as::<i64>(&style)
        .into_iter()
        .flatten()
        .map(|ring| ring.into_iter().map(|[x, y]| (x, y)).collect())
        .collect()
}

/// El anillo sin los vértices que sobran: los que una cuerda deja del lado de
/// adentro, a no más de 1 mm de ella. Solo se agranda. Los del costado interior
/// de una curva, uno cada 5 cm, hacían que una separación mayor que su radio
/// tardara más de un minuto: ahí todos los lados corridos se cruzan entre ellos.
fn simplified(ring: &[Point]) -> Vec<Point> {
    const OFF: f64 = 0.001;
    /// Cuántos vértices se saltan a lo más de una vez.
    const WINDOW: usize = 500;
    let n = ring.len();
    let skipped = |a: Point, b: Point, x: Point| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy);
        let (u, v) = (x.0 - a.0, x.1 - a.1);
        let (ahead, left) = ((u * dx + v * dy) / length, (dx * v - dy * u) / length);
        (0.0..=OFF).contains(&left) && (0.0..=length).contains(&ahead)
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        out.push(ring[i]);
        let mut j = i + 1;
        while j < n
            && j - i < WINDOW
            && (i + 1..=j).all(|k| skipped(ring[i], ring[(j + 1) % n], ring[k]))
        {
            j += 1;
        }
        i = j;
    }
    if out.len() < 3 {
        return ring.to_vec();
    }
    out
}

#[cfg(test)]
mod tests;
