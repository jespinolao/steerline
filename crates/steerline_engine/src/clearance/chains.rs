//! Las líneas dentro de lo que barre el vehículo, de donde entran a donde salen.
//!
//! Una línea que entra y sale por un mismo costado se mete hasta ese costado,
//! aunque el otro le quede más cerca: es lo que hay que correrla para que el
//! vehículo pase. La que queda entera adentro, o cruza de lado a lado, no dice por
//! dónde: se corre hacia donde menos haga falta.
//!
//! Un neumático pisa una solera solo donde la cruza. De un cruce al siguiente va
//! por el otro lado, y la solera le queda al vehículo entre sus ruedas, sin que
//! ninguna la toque: esa parte también cuenta.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};

use super::convex::{along, to_side};
use super::tree::{Marks, Search};
use super::{
    apart, boxed, is_finite, is_long, radius, sides, Obstacle, Point, Side, PORTION, TOUCH,
};

/// A cuánto (m) pueden quedar las puntas de dos líneas para que una siga en la
/// otra: una solera suele venir en trozos, y no siempre bien cerrados.
const JOINED: f64 = 0.05;

/// Un tramo de un lado de una línea.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stretch {
    /// La línea, su lado, y de qué parte a qué parte de él, de 0 a 1.
    pub line: usize,
    pub side: usize,
    pub span: (f64, f64),
}

/// Tramos que siguen uno en el otro.
#[derive(Debug, Default)]
pub(super) struct Chain {
    pub stretches: Vec<Stretch>,
    /// Lo mismo, como líneas.
    pub sides: Vec<Side>,
    /// Por dónde sale. Por delante o por detrás del vehículo, donde el recorrido parte o
    /// termina, no cuenta: va en `ends`, hacia dónde.
    exits: Vec<Exit>,
    pub ends: Vec<Point>,
    /// Si la pisa una rueda.
    stepped: bool,
    /// Si tiene ahí dentro una punta suelta, vuelve sobre sí misma o sale por alguna parte.
    open: bool,
}

/// Una salida por un costado del vehículo: de cuál de los tramos, dónde, y hacia dónde
/// queda ahí ese costado.
type Exit = (usize, Point, Point);

/// Las partes de una línea, y hacia dónde le queda a cada una un costado del vehículo.
type Followed = Vec<(Side, Point)>;

impl Chain {
    /// Sus partes, cada una con hacia dónde le queda el costado por donde sale. `None` si no
    /// sale por ninguno, o si sale por los dos: también si por el camino se pierde cuál era,
    /// como en la nariz de un vehículo que cambia de sentido al dar la vuelta.
    pub(super) fn aimed(&self, region: &mut Search) -> Option<Followed> {
        let mut one = None;
        // Desde la última salida y desde la primera: que no dependa de hacia dónde va dibujada.
        let every = self.exits.len().max(2) - 1;
        for &(_, at, way) in self.exits.iter().rev().step_by(every) {
            let (parts, ways, kept) = self.followed(region, (at, way));
            let same = |&(k, at, out): &Exit| {
                let (p, q) = self.sides[k].line;
                let way = ways[k][usize::from(off(q, at) < off(p, at))];
                goes_on(way, out)
            };
            if !kept || !self.exits.iter().all(same) {
                return None;
            }
            one = Some(parts);
        }
        one
    }

    /// Sus partes, de no más de `PORTION` m, cada una con hacia dónde le queda el costado del
    /// vehículo que en `start` queda hacia `way`: se sigue por la línea desde ahí. También,
    /// hacia dónde queda en las dos puntas de cada tramo, y si no se perdió por el camino.
    ///
    /// No basta con decir si es el izquierdo o el derecho: en una calle de ida y vuelta, el
    /// izquierdo de una pasada es el derecho de la otra.
    pub(super) fn followed(
        &self,
        region: &mut Search,
        (start, way): (Point, Point),
    ) -> (Followed, Vec<[Point; 2]>, bool) {
        let mut ends: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, side) in self.sides.iter().enumerate() {
            for end in [side.line.0, side.line.1] {
                ends.entry(cell(end)).or_default().push(k);
            }
        }
        let (mut parts, mut ways) = (Vec::new(), vec![None; self.sides.len()]);
        let (mut known, mut kept) = (vec![(start, way)], true);
        for next in 0..=self.sides.len() {
            while let Some((at, way)) = known.pop() {
                for cell in around(at) {
                    let Some(here) = ends.get_mut(&cell) else {
                        continue;
                    };
                    here.retain(|&k| {
                        if ways[k].is_some() {
                            return false;
                        }
                        let Side { line, radius } = self.sides[k];
                        // De un lado más corto que `JOINED` llegan las dos puntas: la otra es
                        // la que sigue.
                        let backward = off(line.1, at) < off(line.0, at);
                        let (p, q) = if backward { (line.1, line.0) } else { line };
                        if off(p, at) > JOINED {
                            return true;
                        }
                        let n = (off(p, q) / PORTION).ceil().max(1.0);
                        let (mut way, first) = (way, parts.len());
                        for j in 0..n as usize {
                            let line = (along(p, q, j as f64 / n), along(p, q, (j + 1) as f64 / n));
                            let before = parts.len();
                            follow(region, (Side { line, radius }, way), &mut parts);
                            for &(_, next) in &parts[before..] {
                                kept &= goes_on(way, next);
                                way = next;
                            }
                        }
                        let first = parts[first].1;
                        ways[k] = Some(if backward { [way, first] } else { [first, way] });
                        known.push((q, way));
                        false
                    });
                }
            }
            // Lo que no se alcanzó desde ahí, por el redondeo de `JOINED`.
            let left = self.sides.get(next).filter(|_| ways[next].is_none());
            known.extend(left.map(|side| (side.line.0, way)));
        }
        let ways = ways.into_iter().map(|ways| ways.unwrap_or([way; 2]));
        (parts, ways.collect(), kept)
    }

    /// Si la pisa una rueda.
    pub(super) fn is_stepped(&self) -> bool {
        self.stepped
    }

    /// Si sale por los dos costados.
    pub(super) fn goes_through(&self, region: &mut Search) -> bool {
        !self.is_inside() && self.aimed(region).is_none()
    }

    /// Si no sale por ningún costado: queda entera entre los dos.
    pub(super) fn is_inside(&self) -> bool {
        self.exits.is_empty()
    }

    /// Si da la vuelta entera ahí dentro, como el borde de una isla: una línea cerrada, o
    /// varias que siguen una en la otra. No la da una línea abierta dibujada dos veces, una
    /// encima de la otra (`leaves`).
    pub(super) fn is_closed(&self) -> bool {
        self.is_inside() && !self.open
    }

    /// Si es un poste.
    pub(super) fn is_post(&self) -> bool {
        self.sides.iter().all(|side| side.line.0 == side.line.1)
    }
}

/// Las partes de `lines`, cada una con su lugar entre todas, a no más de `TOUCH` m de
/// las piezas de `region`, su radio aparte. Con `tyres`, mira cuáles pisa alguno.
pub(super) fn chains<'a>(
    region: &mut Search,
    mut tyres: Option<&mut Search>,
    lines: impl Iterator<Item = (usize, &'a Obstacle)> + Clone,
    rest: &mut dyn FnMut(),
) -> Vec<Chain> {
    let mut found: Vec<Chain> = Vec::new();
    let mut joints = Joints::default();
    let (mut inside, mut stepped) = (Marks::default(), Marks::default());
    let area = region.area();
    for (line, obstacle) in lines.clone() {
        if apart(area, boxed(&obstacle.points)) > radius(obstacle) + TOUCH {
            continue;
        }
        let its = sides(obstacle);
        let returns = OnceCell::new();
        for (k, side) in its.iter().enumerate() {
            rest();
            let ((p, q), touch) = (side.line, side.radius + TOUCH);
            region.marks(inside.of((p, q), touch, 0.0));
            if inside.touched.is_empty() {
                continue;
            }
            if let Some(tyres) = tyres.as_deref_mut() {
                tyres.marks(stepped.of((p, q), touch, 0.0));
            }
            let goes_back = *returns.get_or_init(|| goes_back(&its));
            for (from, to) in inside.touched.iter() {
                let n = found.len();
                joints.parent.push(n);
                let (mut exits, mut ends) = (Vec::new(), Vec::new());
                for (t, vertex) in [(from, 0.0), (to, 1.0)] {
                    if t == vertex {
                        // A una línea no la sigue un poste que tenga en su punta.
                        if p != q {
                            joints.join((n, line, obstacle), along(p, q, vertex));
                        }
                        continue;
                    }
                    let at = along(p, q, t);
                    let sides = region.sides(at, touch);
                    if sides.is_empty() {
                        ends.extend(region.end(at, touch));
                    }
                    exits.extend(sides.into_iter().map(|way| (0, at, way)));
                }
                found.push(Chain {
                    stretches: vec![Stretch {
                        line,
                        side: k,
                        span: (from, to),
                    }],
                    sides: vec![Side {
                        line: (along(p, q, from), along(p, q, to)),
                        radius: side.radius,
                    }],
                    exits,
                    ends,
                    stepped: stepped.touched.iter().any(|(a, b)| a <= to && b >= from),
                    open: goes_back || (from, to) != (0.0, 1.0),
                });
            }
        }
    }
    for (line, obstacle) in lines {
        let touch = radius(obstacle) + TOUCH;
        if apart(area, boxed(&obstacle.points)) > touch + JOINED {
            continue;
        }
        rest();
        for (end, other, returns) in ends(obstacle) {
            let near: Vec<usize> = joints.near(end).map(|end| end.part).collect();
            if near.is_empty() {
                continue;
            }
            let (mut out, mut past, mut open) = (Vec::new(), None, false);
            if region.touches(end, end, touch) {
                // Suelta, si no sale de ahí otra línea que vaya a otra parte, ni vuelve ella a su
                // comienzo. De un trocito también queda cerca la que le sigue a la otra punta.
                let follows = |x: &End| {
                    let mut others = x.lines.iter().filter(|(other, _)| *other != line);
                    off(x.at, end) <= off(x.at, other)
                        && others.any(|(_, other)| leaves(other, obstacle))
                };
                open = !returns && !joints.near(end).any(follows);
            } else {
                // Una línea en trozos puede salir justo por el hueco entre dos de ellos: este
                // empieza afuera.
                out = region.sides(end, JOINED);
                if out.is_empty() {
                    past = region.end(end, JOINED);
                }
            }
            for n in near {
                found[n].exits.extend(out.iter().map(|&way| (0, end, way)));
                found[n].ends.extend(past);
                found[n].open |= open;
            }
        }
    }
    let mut place: HashMap<usize, usize> = HashMap::new();
    let mut chains: Vec<Chain> = Vec::new();
    for (n, mut part) in found.into_iter().enumerate() {
        let root = joints.root(n);
        let at = *place.entry(root).or_insert_with(|| {
            chains.push(Chain::default());
            chains.len() - 1
        });
        let chain = &mut chains[at];
        let exits = part.exits.iter();
        let exits = exits.map(|&(_, at, way)| (chain.sides.len(), at, way));
        chain.exits.extend(exits);
        for end in part.ends {
            // Los del mismo frente, una vez.
            let same = |other: &Point| off(*other, end) < 0.1;
            if !chain.ends.iter().any(same) {
                chain.ends.push(end);
            }
        }
        chain.stretches.append(&mut part.stretches);
        chain.sides.append(&mut part.sides);
        chain.stepped |= part.stepped;
        chain.open |= part.open;
    }
    chains
}

/// Si `one` va a alguna parte por donde no pasa `other`, más lejos de ella que `JOINED` o, si
/// mide menos que eso, que la mitad de su largo. No va la misma línea dibujada otra vez, ni un
/// trozo de ella, ni la barra de al lado en una rejilla: tienen la punta en el mismo lugar,
/// pero no le siguen.
fn leaves(one: &Obstacle, other: &Obstacle) -> bool {
    /// Cuántos de sus lados se miran a lo más.
    const MOST: usize = 32;
    let is_side = |side: &(Point, Point)| is_finite(&side.0) && is_finite(&side.1);
    let sides = |of: &'_ Obstacle, k: usize| (of.points[k], of.points[k + 1]);
    let count = |of: &Obstacle| of.points.len().saturating_sub(1);
    let mut long = 0.0;
    for (p, q) in (0..count(one)).map(|k| sides(one, k)).filter(is_side) {
        long += off(p, q);
        if long >= 2.0 * JOINED {
            break;
        }
    }
    let far = JOINED.min(long / 2.0);
    let is_away = |x: Point| {
        let mut others = (0..count(other)).map(|k| sides(other, k)).filter(is_side);
        others.all(|(a, b)| to_side(x, a, (b.0 - a.0, b.1 - a.1)).0 > far)
    };
    let every = count(one).div_ceil(MOST).max(1);
    let some = (0..count(one))
        .step_by(every)
        .chain(count(one).checked_sub(1));
    let mut some = some.map(|k| sides(one, k)).filter(is_side);
    some.any(|(p, q)| (0..=4).any(|k| is_away(along(p, q, 0.25 * f64::from(k)))))
}

/// Si una línea vuelve por donde fue, y no alrededor de algo: en más de la mitad de su largo
/// tiene otro de sus lados a no más de `JOINED` m a través de cada uno o, si es muy chica, a
/// un octavo de lo que mide. En la punta aguda de una isla también lo tiene.
fn goes_back(sides: &[Side]) -> bool {
    /// Cuántos se miran a lo más.
    const MOST: usize = 64;
    let long = |side: &Side| off(side.line.0, side.line.1);
    let near = JOINED.min(sides.iter().map(long).sum::<f64>() / 8.0);
    let is_double = |&Side { line: (p, q), .. }: &Side| {
        let long = off(p, q);
        let way = ((q.0 - p.0) / long, (q.1 - p.1) / long);
        // No por el medio, donde otro puede tener un vértice.
        let at = along(p, q, 0.382);
        let ahead = |x: Point| (x.0 - at.0) * way.0 + (x.1 - at.1) * way.1;
        let aside = |x: Point| (x.1 - at.1) * way.0 - (x.0 - at.0) * way.1;
        let crosses = |&&Side { line: (a, b), .. }: &&Side| {
            let (from, to) = (ahead(a), ahead(b));
            (from > 0.0) != (to > 0.0) && aside(along(a, b, from / (from - to))).abs() <= near
        };
        // Él mismo es uno.
        long > 0.0 && sides.iter().filter(crosses).nth(1).is_some()
    };
    let (mut all, mut double) = (0.0, 0.0);
    for side in sides.iter().step_by(sides.len().div_ceil(MOST).max(1)) {
        all += long(side);
        if is_double(side) {
            double += long(side);
        }
    }
    double > all / 2.0
}

/// Las líneas de un dibujo. Las que siguen una en la otra son una sola que vino en trozos.
pub(super) struct Drawing<'a> {
    pub lines: &'a [Obstacle],
    /// Las que tienen una punta en cada casilla de `JOINED`. Se arma si hace falta.
    ends: OnceCell<HashMap<(i64, i64), Vec<usize>>>,
    /// Las que ya se vio que son largas con las que les siguen (`joined`).
    long: RefCell<HashSet<usize>>,
}

impl<'a> Drawing<'a> {
    pub(super) fn new(lines: &'a [Obstacle]) -> Self {
        Drawing {
            lines,
            ends: OnceCell::new(),
            long: RefCell::default(),
        }
    }

    fn ends(&self) -> &HashMap<(i64, i64), Vec<usize>> {
        self.ends.get_or_init(|| {
            let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
            for (line, obstacle) in self.lines.iter().enumerate() {
                for (end, ..) in ends(obstacle) {
                    cells.entry(cell(end)).or_default().push(line);
                }
            }
            cells
        })
    }

    /// Las de `some` y las que les siguen, de una en otra. `None` si alguna es larga, o lo
    /// son entre todas (`is_long`).
    pub(super) fn joined(&self, some: impl Iterator<Item = usize>) -> Option<Vec<usize>> {
        let mut seen: HashSet<usize> = HashSet::new();
        let mut found: Vec<usize> = some.filter(|&line| seen.insert(line)).collect();
        let points = |found: &[usize]| {
            let lines = found.iter().map(|&line| &self.lines[line].points);
            lines.flatten().copied().collect::<Vec<Point>>()
        };
        // Con miles de líneas que se tocan, como las de un pavimento, seguirlas otra vez desde
        // cada una tarda mucho.
        let mut long = self.long.borrow_mut();
        let is_known = found.iter().any(|line| long.contains(line));
        if is_known || is_long(points(&found).into_iter()) {
            return None;
        }
        // Las que faltan de cada casilla: un dibujo a otra escala puede traer miles en una.
        let mut left: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        let (mut next, mut looked) = (0, found.len());
        while let Some(&line) = found.get(next) {
            next += 1;
            let its = &self.lines[line];
            for (end, ..) in ends(its) {
                for cell in around(end) {
                    let Some(all) = self.ends().get(&cell) else {
                        continue;
                    };
                    let here = left.entry(cell).or_insert_with(|| all.clone());
                    here.retain(|&other| {
                        if seen.contains(&other) {
                            return false;
                        }
                        let one = &self.lines[other];
                        let is_near = ends(one).any(|(x, ..)| off(x, end) <= JOINED);
                        let follows = is_near && leaves(one, its);
                        if follows {
                            seen.insert(other);
                            found.push(other);
                        }
                        !follows
                    });
                }
            }
            // Se mira cada vez que son el doble: pueden ser miles de trocitos.
            if found.len() >= 2 * looked || next == found.len() {
                looked = found.len();
                if is_long(points(&found).into_iter()) {
                    long.extend(found);
                    return None;
                }
            }
        }
        Some(found)
    }
}

/// Las puntas de una línea, cada una con la otra, y si la línea vuelve de una a la otra, a no
/// más de `JOINED`: ninguna si está cerrada o es un poste, y también las de cada trozo, si un
/// punto sin coordenadas finitas la corta.
fn ends(obstacle: &Obstacle) -> impl Iterator<Item = (Point, Point, bool)> + '_ {
    let runs = obstacle.points.split(|p| !is_finite(p));
    let ends = runs.filter_map(|run| {
        let (first, last) = (*run.first()?, *run.last()?);
        let away = |p: &Point| off(*p, first) > JOINED;
        Some((first, last, !away(&last) && run.iter().any(away)))
    });
    let open = ends.filter(|(first, last, _)| first != last);
    open.flat_map(|(first, last, returns)| [(first, last, returns), (last, first, returns)])
}

/// Qué tramos siguen uno en el otro: los que tienen una punta en el mismo lugar.
#[derive(Default)]
struct Joints<'a> {
    /// De cada tramo, otro del mismo grupo, o él mismo.
    parent: Vec<usize>,
    /// Las puntas ya vistas, por casillas de `JOINED`.
    cells: HashMap<(i64, i64), Vec<End<'a>>>,
}

/// Una punta de un tramo, o varias en el mismo lugar.
struct End<'a> {
    at: Point,
    /// El tramo de la primera.
    part: usize,
    /// Las líneas que pasan por ahí. Puede haber miles: con unas pocas basta.
    lines: Vec<(usize, &'a Obstacle)>,
}

impl<'a> Joints<'a> {
    fn root(&mut self, mut n: usize) -> usize {
        while self.parent[n] != n {
            self.parent[n] = self.parent[self.parent[n]];
            n = self.parent[n];
        }
        n
    }

    /// Suma la punta `x` del tramo `n`, de la línea `line`.
    fn join(&mut self, (n, line, obstacle): (usize, usize, &'a Obstacle), x: Point) {
        const ENOUGH: usize = 64;
        let near: Vec<usize> = self.near(x).map(|end| end.part).collect();
        for m in near {
            let (a, b) = (self.root(n), self.root(m));
            self.parent[a] = b;
        }
        let here = self.cells.entry(cell(x)).or_default();
        // Las que quedan a un décimo de eso, que ya siguen una en otra, van juntas: un
        // dibujo a otra escala puede traer miles en una casilla.
        let mut again = here.iter_mut();
        match again.find(|end| off(end.at, x) <= JOINED / 10.0) {
            Some(End { lines, .. }) => {
                if lines.len() < ENOUGH && lines.iter().all(|&(other, _)| other != line) {
                    lines.push((line, obstacle));
                }
            }
            None => here.push(End {
                at: x,
                part: n,
                lines: vec![(line, obstacle)],
            }),
        }
    }

    /// Las puntas a no más de `JOINED` m de `x`.
    fn near(&self, x: Point) -> impl Iterator<Item = &End<'a>> {
        let ends = around(x).filter_map(|cell| self.cells.get(&cell)).flatten();
        ends.filter(move |end| off(end.at, x) <= JOINED)
    }
}

/// Si un costado que queda hacia `a` es el mismo que, un poco más allá, queda hacia `b`: a
/// no más de 60° uno del otro. Donde un vehículo cambia de sentido, el izquierdo de la ida y
/// el derecho de la vuelta pueden mirar a unos 90°; y donde dos pasadas se cruzan de través,
/// el de una no sigue en ninguno de los de la otra.
fn goes_on(a: Point, b: Point) -> bool {
    a.0 * b.0 + a.1 * b.1 >= 0.5
}

/// La casilla de `JOINED` m en que cae `x`.
fn cell(x: Point) -> (i64, i64) {
    ((x.0 / JOINED).floor() as i64, (x.1 / JOINED).floor() as i64)
}

/// La casilla de `x` y las ocho de alrededor.
fn around(x: Point) -> impl Iterator<Item = (i64, i64)> {
    let (i, j) = cell(x);
    (-1..=1).flat_map(move |a| (-1..=1).map(move |b| (i + a, j + b)))
}

/// Suma a `parts` las de `side`, donde el costado que se sigue queda al llegar hacia `way`:
/// una sola o, si dobla más de 15°, las de sus mitades, hasta 10 cm. Donde una pasada se
/// junta con otra, un tramo empieza bajo la primera y termina bajo la segunda.
fn follow(region: &mut Search, (side, way): (Side, Point), parts: &mut Followed) {
    const SHORT: f64 = 0.1;
    let Side {
        line: (p, q),
        radius,
    } = side;
    let middle = along(p, q, 0.5);
    let next = region.follow(middle, way);
    let turns = |a: Point, b: Point| a.0 * b.0 + a.1 * b.1 < 0.966;
    if off(p, q) <= SHORT || !turns(way, next) && !turns(next, region.follow(q, next)) {
        return parts.push((side, next));
    }
    let mut way = way;
    for line in [(p, middle), (middle, q)] {
        follow(region, (Side { line, radius }, way), parts);
        way = parts.last().map_or(way, |&(_, way)| way);
    }
}

/// A cuánto queda un punto de otro.
fn off(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
