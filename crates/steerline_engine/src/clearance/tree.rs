//! Las piezas de un recorrido en árboles, para buscar junto a una línea sin
//! mirarlas todas: una rejilla no sirve, porque cientos de pasos se montan en el
//! mismo lugar.

use std::sync::Arc;

use super::convex::{along, beside, depth, distance, inward, within, Spans};
use super::tyres::Tyre;
use super::{both, boxed, faces, Point, Side, NOWHERE, TOUCH};
use crate::sweep::{convex_hull_into, Piece, Poses, Steps};

/// Cuántos pasos seguidos lleva cada hoja de un árbol.
const LEAF: usize = 8;

/// Una caja orientada según la marcha: sus extremos a lo largo de una dirección
/// y a su izquierda.
#[derive(Debug, Clone, Copy)]
struct Bounds {
    cos: f64,
    sin: f64,
    lo: Point,
    hi: Point,
}

impl Bounds {
    fn around(points: &[Point], (cos, sin): (f64, f64)) -> Self {
        let mut bounds = Bounds {
            cos,
            sin,
            lo: (f64::INFINITY, f64::INFINITY),
            hi: (f64::NEG_INFINITY, f64::NEG_INFINITY),
        };
        for &p in points {
            let (u, v) = bounds.local(p);
            bounds.lo = (bounds.lo.0.min(u), bounds.lo.1.min(v));
            bounds.hi = (bounds.hi.0.max(u), bounds.hi.1.max(v));
        }
        bounds
    }

    /// La de dos cajas, en la dirección media de las dos.
    fn of_both(a: &Bounds, b: &Bounds) -> Self {
        let (x, y) = (a.cos + b.cos, a.sin + b.sin);
        let size = x.hypot(y);
        let toward = if size > 1e-6 {
            (x / size, y / size)
        } else {
            (a.cos, a.sin)
        };
        Bounds::around(&[a.corners(), b.corners()].concat(), toward)
    }

    fn local(&self, p: Point) -> Point {
        (
            p.0 * self.cos + p.1 * self.sin,
            -p.0 * self.sin + p.1 * self.cos,
        )
    }

    fn corners(&self) -> [Point; 4] {
        let at = |u: f64, v: f64| (u * self.cos - v * self.sin, u * self.sin + v * self.cos);
        [
            at(self.lo.0, self.lo.1),
            at(self.hi.0, self.lo.1),
            at(self.hi.0, self.hi.1),
            at(self.lo.0, self.hi.1),
        ]
    }

    /// Lo menos que la separa de `p`–`q`: nunca más que la distancia real.
    fn gap(&self, p: Point, q: Point) -> f64 {
        let (a, b) = (self.local(p), self.local(q));
        let along = (self.lo.0 - a.0.max(b.0)).max(a.0.min(b.0) - self.hi.0);
        let aside = (self.lo.1 - a.1.max(b.1)).max(a.1.min(b.1) - self.hi.1);
        let apart = along.max(0.0).hypot(aside.max(0.0));
        // Y lo que la separa de la recta de los dos.
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy);
        if length == 0.0 {
            return apart;
        }
        let normal = (-dy / length, dx / length);
        let middle = (
            (self.lo.0 + self.hi.0) / 2.0 - a.0,
            (self.lo.1 + self.hi.1) / 2.0 - a.1,
        );
        let half = normal.0.abs() * (self.hi.0 - self.lo.0) / 2.0
            + normal.1.abs() * (self.hi.1 - self.lo.1) / 2.0;
        apart.max((normal.0 * middle.0 + normal.1 * middle.1).abs() - half)
    }

    /// La parte de `p`–`q`, de 0 a 1, dentro de ella agrandada en `reach` m por
    /// lado: fuera de esa parte, nada de lo que lleva queda tan cerca.
    fn part(&self, p: Point, q: Point, reach: f64) -> Option<(f64, f64)> {
        let (a, b) = (self.local(p), self.local(q));
        let (mut from, mut to) = (0.0f64, 1.0f64);
        for (at, slope, lo, hi) in [
            (a.0, b.0 - a.0, self.lo.0 - reach, self.hi.0 + reach),
            (a.1, b.1 - a.1, self.lo.1 - reach, self.hi.1 + reach),
        ] {
            if slope == 0.0 {
                if at < lo || at > hi {
                    return None;
                }
                continue;
            }
            let (x, y) = ((lo - at) / slope, (hi - at) / slope);
            from = from.max(x.min(y));
            to = to.min(x.max(y));
        }
        (from <= to).then_some((from, to))
    }

    /// Lo más que puede entrar `x` en algo que quepa en ella; negativo afuera.
    fn inner(&self, x: Point) -> f64 {
        let (u, v) = self.local(x);
        let along = (u - self.lo.0).min(self.hi.0 - u);
        along.min((v - self.lo.1).min(self.hi.1 - v))
    }
}

/// Lo que barre el vehículo y se mueve con él.
pub(super) enum Part {
    /// Una pieza de la huella que se dibuja, o los neumáticos que giran con el
    /// vehículo detenido.
    Piece(Piece),
    /// Un neumático en marcha, con sus pasos.
    Tyre(Arc<Tyre>, Steps),
    /// Los de un eje, o de dos, con lo que queda entre ellos.
    Axle(Vec<Arc<Tyre>>, Steps),
    /// Lo que queda entre las ruedas de dos ejes seguidos, sin ellas.
    Bridge(Vec<Arc<Tyre>>, Steps),
}

impl Part {
    pub(super) fn steps(&self) -> &Steps {
        match self {
            Part::Piece(piece) => &piece.steps,
            Part::Tyre(_, steps) | Part::Axle(_, steps) | Part::Bridge(_, steps) => steps,
        }
    }

    /// Deja en `out` los vértices de sus dos posturas en el paso `step`.
    pub(super) fn points(&self, poses: &Poses, step: usize, out: &mut Vec<Point>) {
        match self {
            Part::Piece(piece) => piece.points(poses, step, out),
            Part::Tyre(tyre, steps) => {
                out.clear();
                tyre.points(poses, steps[step], out);
            }
            Part::Axle(tyres, steps) => {
                out.clear();
                let (from, to) = steps[step];
                for tyre in tyres {
                    // Donde parte, también como sale: puede girar detenido.
                    if from == to {
                        tyre.at(poses, from as usize, out);
                    } else {
                        tyre.points(poses, (from, to), out);
                    }
                }
            }
            Part::Bridge(tyres, steps) => {
                out.clear();
                let (from, to) = steps[step];
                for k in [from, to] {
                    out.extend(tyres.iter().map(|tyre| tyre.inside(poses, k as usize)));
                }
            }
        }
    }

    /// Suma a `out` sus vértices en el `Frame` `k` del paso `step`.
    pub(super) fn at(&self, poses: &Poses, step: usize, k: usize, out: &mut Vec<Point>) {
        match self {
            Part::Piece(piece) => piece.at(poses, step, k, out),
            Part::Tyre(tyre, _) => tyre.at(poses, k, out),
            Part::Axle(tyres, _) => tyres.iter().for_each(|tyre| tyre.at(poses, k, out)),
            Part::Bridge(tyres, _) => out.extend(tyres.iter().map(|tyre| tyre.inside(poses, k))),
        }
    }

    /// Si se mueve con el vehículo; no, lo que barre un neumático detenido.
    fn rolls(&self) -> bool {
        match self {
            Part::Piece(piece) => piece.rolls(),
            Part::Tyre(..) | Part::Axle(..) | Part::Bridge(..) => true,
        }
    }

    /// La unidad que la lleva.
    fn unit(&self) -> usize {
        match self {
            Part::Piece(piece) => piece.unit(),
            Part::Tyre(tyre, _) => tyre.unit,
            // La del eje de atrás.
            Part::Axle(tyres, _) | Part::Bridge(tyres, _) => {
                tyres.last().map_or(0, |tyre| tyre.unit)
            }
        }
    }
}

/// Algo que barre el vehículo, con sus pasos en un árbol por orden de recorrido.
pub(super) struct Track {
    pub part: Part,
    /// Las posturas de su recorrido, y el lugar de la primera entre las de todos
    /// (`Footprint::joined`).
    pub poses: Arc<Poses>,
    pub first: usize,
    /// Si cuenta para una solera, y para un obstáculo; o, si es lo que queda entre las
    /// ruedas de un eje, si alguna de ellas cuenta.
    pub wheels: bool,
    pub body: bool,
    /// Las cajas de cada nivel, de las hojas a la raíz: cada una lleva las dos
    /// que le tocan en el nivel anterior.
    levels: Vec<Vec<Bounds>>,
    /// La caja de todo lo que barre, en los ejes del dibujo.
    pub area: [f64; 4],
}

impl Track {
    pub(super) fn new(
        part: Part,
        (wheels, body): (bool, bool),
        (poses, first): (&Arc<Poses>, usize),
    ) -> Self {
        let steps = part.steps();
        let (mut points, mut all) = (Vec::new(), Vec::new());
        let mut area = NOWHERE;
        let leaves: Vec<Bounds> = (0..steps.len())
            .step_by(LEAF)
            .map(|first| {
                let last = (first + LEAF).min(steps.len());
                all.clear();
                for step in first..last {
                    part.points(poses, step, &mut points);
                    all.extend_from_slice(&points);
                }
                area = both(area, boxed(&all));
                let middle = steps[(first + last) / 2].0;
                let [_, _, sin, cos] = poses.of(middle as usize, part.unit());
                Bounds::around(&all, (cos, sin))
            })
            .collect();
        let mut levels = vec![leaves];
        while let Some(below) = levels.last().filter(|below| below.len() > 1) {
            let above = below.chunks(2).map(|pair| match pair {
                [a, b] => Bounds::of_both(a, b),
                _ => pair[0],
            });
            levels.push(above.collect());
        }
        Track {
            part,
            poses: poses.clone(),
            first,
            wheels,
            body,
            levels,
            area,
        }
    }

    /// La caja de la raíz del árbol; `None` si no barre nada.
    fn root(&self) -> Option<&Bounds> {
        self.levels.last()?.first()
    }
}

/// Un paso de una pieza: su lugar entre las de la búsqueda, y cuál de los suyos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct At {
    track: usize,
    step: usize,
}

/// Lo que se busca en los árboles.
trait Visitor {
    /// Si interesa lo que hay en esa caja, a cuánto está a lo menos.
    fn enter(&mut self, bounds: &Bounds) -> Option<f64>;

    /// Si aún interesa, cuando le toca, una caja que entró a `gap` m.
    fn still(&mut self, gap: f64, bounds: &Bounds) -> bool;

    /// Si interesan los pasos de una hoja, que empiezan en `at`, uno por uno.
    fn leaf(&mut self, _at: At) -> bool {
        true
    }

    /// Un paso, con la envolvente de lo que barre.
    fn step(&mut self, hull: &[[f64; 2]], at: At);

    /// Si ya no hace falta seguir.
    fn done(&self) -> bool {
        false
    }
}

/// Una búsqueda entre las piezas que cuentan para una clase de línea.
pub(super) struct Search<'a> {
    tracks: Vec<&'a Track>,
    // Memoria de trabajo.
    points: Vec<Point>,
    hull: Vec<[f64; 2]>,
    stack: Vec<(f64, usize, usize)>,
}

impl<'a> Search<'a> {
    pub(super) fn new(tracks: Vec<&'a Track>) -> Self {
        Search {
            tracks,
            points: Vec::new(),
            hull: Vec::new(),
            stack: Vec::new(),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// Cuántos pasos tienen sus piezas entre todas.
    pub(super) fn steps(&self) -> usize {
        let steps = self.tracks.iter().map(|track| track.part.steps().len());
        steps.sum()
    }

    /// La caja de todo lo que barren sus piezas, en los ejes del dibujo.
    pub(super) fn area(&self) -> [f64; 4] {
        let areas = self.tracks.iter().map(|track| track.area);
        areas.fold(NOWHERE, both)
    }

    /// Muestra a `visitor` los pasos de las cajas que le interesan, primero los
    /// de las más cercanas.
    fn visit(&mut self, visitor: &mut impl Visitor) {
        for (index, track) in self.tracks.iter().enumerate() {
            let top = track.levels.len() - 1;
            self.stack.clear();
            let root = track.root().and_then(|root| visitor.enter(root));
            self.stack.extend(root.map(|gap| (gap, top, 0)));
            while let Some((gap, level, i)) = self.stack.pop() {
                if visitor.done() {
                    return;
                }
                if !visitor.still(gap, &track.levels[level][i]) {
                    continue;
                }
                if level > 0 {
                    let below = &track.levels[level - 1];
                    let mut child = |j: usize| {
                        let gap = visitor.enter(below.get(j)?)?;
                        Some((gap, level - 1, j))
                    };
                    let (a, b) = (child(2 * i), child(2 * i + 1));
                    // El más cercano, encima.
                    let ahead = matches!((a, b), (Some(a), Some(b)) if a.0 <= b.0);
                    let (first, second) = if ahead { (b, a) } else { (a, b) };
                    self.stack.extend(first.into_iter().chain(second));
                    continue;
                }
                let steps = track.part.steps().len();
                let first = At {
                    track: index,
                    step: i * LEAF,
                };
                if !visitor.leaf(first) {
                    continue;
                }
                for step in i * LEAF..((i + 1) * LEAF).min(steps) {
                    track.part.points(&track.poses, step, &mut self.points);
                    convex_hull_into(&mut self.points, &mut self.hull);
                    visitor.step(&self.hull, At { track: index, step });
                }
            }
        }
    }

    /// Las partes de `p`–`q` a no más de `touch` m de las piezas, y a no más de
    /// `near` m (ninguna si no es mayor que `touch`).
    pub(super) fn marks(&mut self, marks: &mut Marks) {
        self.visit(marks);
    }

    /// Alguna pieza que pase a no más de `reach` m de `p`–`q`.
    pub(super) fn touching(&mut self, p: Point, q: Point, reach: f64) -> Option<At> {
        let mut touches = Touches {
            line: (p, q),
            reach,
            found: None,
        };
        self.visit(&mut touches);
        touches.found
    }

    /// Si alguna pieza pasa a no más de `reach` m de `p`–`q`.
    pub(super) fn touches(&mut self, p: Point, q: Point, reach: f64) -> bool {
        self.touching(p, q, reach).is_some()
    }

    /// Suma a `held` lo que estorba a la línea `line`, la número `index`, si se la corre
    /// hacia `way`.
    pub(super) fn hold(
        &mut self,
        held: &mut Held,
        index: usize,
        line: ((Point, Point), f64),
        way: Point,
    ) {
        let end = (held.most * way.0, held.most * way.1);
        let mut holding = Holding {
            held,
            index,
            line,
            end,
            wide: Vec::new(),
            hull: Vec::new(),
        };
        self.visit(&mut holding);
    }

    /// El punto de la pieza del paso `at` más cercano a `p`–`q`.
    pub(super) fn closest(&mut self, at: At, p: Point, q: Point) -> Point {
        let Track { part, poses, .. } = self.tracks[at.track];
        part.points(poses, at.step, &mut self.points);
        convex_hull_into(&mut self.points, &mut self.hull);
        distance(&self.hull, p, q).2
    }

    /// Los dos costados de la marcha, en `x`, de una pieza que lo cubre. También en
    /// una curva el borde queda hacia ahí, porque todo lo que la barre gira
    /// alrededor del mismo centro. `None` si no lo cubre nada que avance.
    pub(super) fn across(&mut self, x: Point) -> Option<[Point; 2]> {
        let at = self.touching(x, x, 0.0)?;
        let (u, v) = self.ahead(at, x)?;
        Some([(-v, u), (v, -u)])
    }

    /// Hacia dónde queda en `x`, que alguna pieza cubre, el costado del vehículo que en un
    /// punto de al lado queda hacia `way`: de los dos de la marcha, el que menos se aparta.
    pub(super) fn follow(&mut self, x: Point, way: Point) -> Point {
        let along = |a: &Point| a.0 * way.0 + a.1 * way.1;
        // Casi siempre basta con una pieza. Si se aparta más de 15°, porque ahí se cruzan dos
        // pasadas, o el remolque va en ángulo con el tractor, se miran todas.
        let sides = self.across(x).into_iter().flatten();
        if let Some(side) = sides.into_iter().find(|side| along(side) > 0.966) {
            return side;
        }
        let mut covers = Covers {
            x,
            found: Vec::new(),
        };
        self.visit(&mut covers);
        let ahead = covers.found.iter().filter_map(|&at| self.ahead(at, x));
        let sides = ahead.flat_map(|(u, v)| [(-v, u), (v, -u)]);
        sides
            .max_by(|a, b| along(a).total_cmp(&along(b)))
            .unwrap_or(way)
    }

    /// Hacia dónde dejan `x`, por un costado del vehículo, las piezas que le quedan a no más
    /// de `reach` m. Ninguno, si solo le quedan por delante o por detrás.
    ///
    /// Se miran todas las que lo tienen frente a un lado, y no la que más se le acerca: al
    /// borde de una curva asoma por delante de cada paso un pelo que el siguiente no
    /// cubre. De un vértice no se sabe a qué lado da: solo cuenta si no hay más que él.
    pub(super) fn sides(&mut self, x: Point, reach: f64) -> Vec<Point> {
        self.sides_like(x, reach, |_| true)
    }

    /// Lo mismo, con solo los costados que cumplen `is_like`.
    fn sides_like(&mut self, x: Point, reach: f64, is_like: impl Fn(Point) -> bool) -> Vec<Point> {
        // De los que dan al mismo lado, con uno basta.
        let mut sides: Vec<Point> = Vec::new();
        let beside = self.beside(x, reach).into_iter();
        for (off, way, at) in beside.filter(|side| is_like(side.1)) {
            let on = (x.0 - off * way.0, x.1 - off * way.1);
            if !sides.iter().any(|&side| faces(side, way)) && self.is_side(at, on, way) {
                sides.push(way);
            }
        }
        sides
    }

    /// Hacia dónde dejan `x` las piezas que no lo hacen por ningún costado (`sides`): hacia
    /// delante o hacia atrás del vehículo, donde el recorrido parte o termina.
    pub(super) fn end(&mut self, x: Point, reach: f64) -> Option<Point> {
        let beside = self.beside(x, reach).into_iter();
        let (_, way, at) = beside.min_by(|a, b| a.0.total_cmp(&b.0))?;
        let (u, v) = self.heading(at);
        Some(if faces((u, v), way) { (u, v) } else { (-u, -v) })
    }

    /// Las piezas que quedan a no más de `reach` m de `x`, y un pelo más: de cada una, a
    /// cuánto y hacia dónde le queda, y cuál es.
    fn beside(&mut self, x: Point, reach: f64) -> Vec<(f64, Point, At)> {
        /// Lo que puede asomar (m) una pieza de la que le sigue.
        const UNEVEN: f64 = 0.005;
        let mut beside = Beside {
            x,
            reach: 1.001 * reach + UNEVEN,
            facing: Vec::new(),
            corner: None,
        };
        self.visit(&mut beside);
        if beside.facing.is_empty() {
            beside.facing.extend(beside.corner);
        }
        beside.facing
    }

    /// Si la pieza del paso `at` da a un costado del vehículo en el punto `on` de su borde,
    /// donde mira hacia `way`, y no es su frente ni su cola.
    fn is_side(&self, at: At, on: Point, way: Point) -> bool {
        /// El seno y el coseno de 14°: a menos de eso de la marcha, un borde es su huella;
        /// de través a ella, es lo que va adelante o atrás. Entre medio es un lado de la
        /// pieza en una de sus dos posturas, y lo dice el rumbo de su unidad.
        const ALONG: f64 = 0.97;
        const ACROSS: f64 = 0.24;
        let aside = |ahead: Point| (way.1 * ahead.0 - way.0 * ahead.1).abs();
        // El rumbo solo no basta: una rueda a tope, y la cola de una grúa horquilla, avanzan
        // casi de costado.
        let moving = self.ahead(at, on).map(aside);
        let moving = moving.filter(|x| !(ACROSS..ALONG).contains(x));
        moving.unwrap_or_else(|| aside(self.heading(at))) >= 0.5
    }

    /// Lo mismo, donde está el lado del borde de la huella que sale de `a`, avanza `d` y la
    /// deja a su izquierda. Lo dicen las piezas, y no el lado, que se mira 1 mm afuera: la
    /// unión deja, por el redondeo, lados y rendijas mucho menores que dan a cualquier parte.
    /// Pero solo las que dan a donde él: junto a la esquina en que se cruzan dos pasadas
    /// están también las de la otra.
    pub(super) fn sides_at(&mut self, (a, d): (Point, Point)) -> Vec<Point> {
        const OUTSIDE: f64 = 0.001;
        let length = d.0.hypot(d.1);
        let out = (d.1 / length, -d.0 / length);
        let x = a.0 + d.0 / 2.0 + OUTSIDE * out.0;
        let y = a.1 + d.1 / 2.0 + OUTSIDE * out.1;
        let is_like = |way: Point| way.0 * out.0 + way.1 * out.1 > 0.99;
        self.sides_like((x, y), OUTSIDE, is_like)
    }

    /// Hacia dónde avanza, en el paso `at`, lo que su unidad lleva en `x`, a un metro; si
    /// retrocede, de dónde viene. `None` si no se mueve.
    fn ahead(&self, at: At, x: Point) -> Option<Point> {
        let Track { part, poses, .. } = self.tracks[at.track];
        let (from, to) = part.steps()[at.step];
        let [x0, y0, sin, cos] = poses.of(from as usize, part.unit());
        let (dx, dy) = (x.0 - x0, x.1 - y0);
        let local = (dx * cos + dy * sin, dy * cos - dx * sin);
        let moved = poses.place(to as usize, part.unit(), local);
        let (dx, dy) = (moved.0 - x.0, moved.1 - x.1);
        let length = dx.hypot(dy);
        let [x1, y1, ..] = poses.of(to as usize, part.unit());
        let backs_up = (x1 - x0) * cos + (y1 - y0) * sin < 0.0;
        let length = if backs_up { -length } else { length };
        (length.abs() > 1e-6).then(|| (dx / length, dy / length))
    }

    /// El rumbo de la unidad que lleva la pieza del paso `at`, a un metro.
    fn heading(&self, at: At) -> Point {
        let Track { part, poses, .. } = self.tracks[at.track];
        let [_, _, sin, cos] = poses.of(part.steps()[at.step].0 as usize, part.unit());
        (cos, sin)
    }

    /// Lo más cerca que pasan las piezas de `line`, si es menos que lo de
    /// `best`, que reemplaza. `radius` se descuenta de la distancia.
    pub(super) fn nearest(&mut self, line: (Point, Point), radius: f64, best: &mut Closest) {
        let mut nearest = Nearing { line, radius, best };
        self.visit(&mut nearest);
    }

    /// La pieza en que más entra `x`, si entra más de `least` m, y cuánto.
    pub(super) fn deepest_piece(&mut self, x: Point, least: f64) -> Option<(f64, At)> {
        let mut deepest = Covering {
            x,
            depth: least,
            at: None,
        };
        self.visit(&mut deepest);
        deepest.at.map(|at| (deepest.depth, at))
    }

    /// Las envolventes de los pasos que llegan a no más de `reach` m de `x`.
    pub(super) fn around(&mut self, x: Point, reach: f64) -> Vec<Vec<[f64; 2]>> {
        let mut around = Around {
            x,
            reach,
            hulls: Vec::new(),
        };
        self.visit(&mut around);
        around.hulls
    }

    /// Hacia adentro de la pieza del paso `at`, desde `x`, que está en su borde.
    pub(super) fn inward(&mut self, at: At, x: Point) -> Point {
        let Track { part, poses, .. } = self.tracks[at.track];
        part.points(poses, at.step, &mut self.points);
        convex_hull_into(&mut self.points, &mut self.hull);
        inward(&self.hull, x)
    }

    /// El `Frame` del paso `at` en que su pieza más se acerca a `x`, o más lo
    /// cubre; el primero, si son varios.
    pub(super) fn frame(&mut self, at: At, x: Point) -> usize {
        let Track { part, poses, .. } = self.tracks[at.track];
        let (from, to) = part.steps()[at.step];
        let mut off = |k: usize| {
            self.points.clear();
            part.at(poses, at.step, k, &mut self.points);
            convex_hull_into(&mut self.points, &mut self.hull);
            let near = distance(&self.hull, x, x).0;
            if near > 0.0 {
                near
            } else {
                -depth(&self.hull, x)
            }
        };
        // En un paso de varios `Frame` la pieza avanza en recta, y lo que la
        // separa de un punto baja y después sube.
        let (mut from, mut to) = (from as usize, to as usize);
        while from < to {
            let middle = (from + to) / 2;
            if off(middle) <= off(middle + 1) {
                to = middle;
            } else {
                from = middle + 1;
            }
        }
        self.tracks[at.track].first + from
    }

    /// Lo que separa de `sides` a las piezas que ruedan, en el `Frame` `k`.
    pub(super) fn off(&mut self, k: usize, sides: &[Side]) -> f64 {
        let mut off = f64::INFINITY;
        for track in &self.tracks {
            self.points.clear();
            if !track.part.rolls() {
                continue;
            }
            track.part.at(&track.poses, 0, k, &mut self.points);
            convex_hull_into(&mut self.points, &mut self.hull);
            for Side { line, radius } in sides {
                off = off.min(distance(&self.hull, line.0, line.1).0 - radius);
            }
        }
        off
    }
}

/// Las partes de una línea cerca de las piezas (`Search::marks`).
#[derive(Debug, Default)]
pub(super) struct Marks {
    pub line: (Point, Point),
    pub touch: f64,
    pub near: f64,
    /// A no más de `touch` m, y a no más de `near`.
    pub touched: Spans,
    pub close: Spans,
}

impl Marks {
    /// Empieza de nuevo, con otra línea.
    pub(super) fn of(&mut self, line: (Point, Point), touch: f64, near: f64) -> &mut Self {
        (self.line, self.touch, self.near) = (line, touch, near);
        self.touched.clear();
        self.close.clear();
        self
    }
}

impl Visitor for Marks {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let gap = bounds.gap(self.line.0, self.line.1);
        (gap <= self.near.max(self.touch)).then_some(gap)
    }

    // Una caja que solo marcaría lo ya marcado no hace falta abrirla.
    fn still(&mut self, gap: f64, bounds: &Bounds) -> bool {
        let part = |reach| bounds.part(self.line.0, self.line.1, reach);
        let new = |reach, marked: &Spans| part(reach).is_some_and(|part| !marked.covers(part));
        (gap <= self.touch && new(self.touch, &self.touched))
            || (self.near > self.touch && new(self.near, &self.close))
    }

    fn step(&mut self, hull: &[[f64; 2]], _: At) {
        let (p, q) = self.line;
        if let Some(span) = within(hull, p, q, self.touch) {
            self.touched.add(span);
        }
        if self.near > self.touch {
            if let Some(span) = within(hull, p, q, self.near) {
                self.close.add(span);
            }
        }
    }
}

/// Lo que estorba a unas líneas que se corren todas lo mismo (`Search::hold`).
pub(super) struct Held {
    /// Hasta dónde se corren (m).
    most: f64,
    /// En qué partes de eso, de 0 a 1, una pieza toca a alguna, y en cuáles le queda a no
    /// más de `TOUCH`.
    touched: Spans,
    close: Spans,
    /// Dónde termina cada una de esas partes, con qué línea y con qué pieza.
    ends: Vec<(f64, usize, At)>,
}

impl Held {
    pub(super) fn new(most: f64) -> Self {
        Held {
            most,
            touched: Spans::default(),
            close: Spans::default(),
            ends: Vec::new(),
        }
    }

    /// Cuánto hay que correrlas (m) para que nada las toque ahí ni a `play` m más allá.
    /// `None` si no alcanza con `most`.
    pub(super) fn gap(&self, play: f64) -> Option<f64> {
        let play = play / self.most;
        let mut by = self.touched.end(0.0).unwrap_or(0.0);
        while let Some(end) = self.close.end(by + play) {
            by = self.touched.end(end).unwrap_or(end);
        }
        (by + play < 1.0).then_some(by * self.most)
    }

    /// La línea y la pieza que terminan de estorbarse a `by` m. `None` si a ninguna le
    /// estorba nada.
    pub(super) fn last(&self, by: f64) -> Option<(usize, At)> {
        let off = |end: &(f64, usize, At)| (end.0 * self.most - by).abs();
        let last = self.ends.iter().min_by(|a, b| off(a).total_cmp(&off(b)));
        last.map(|&(_, index, at)| (index, at))
    }
}

struct Holding<'a> {
    held: &'a mut Held,
    index: usize,
    /// La línea, con su radio, y cuánto se corre a lo más.
    line: ((Point, Point), f64),
    end: Point,
    // Memoria de trabajo.
    wide: Vec<Point>,
    hull: Vec<[f64; 2]>,
}

impl Holding<'_> {
    /// La parte del camino en que la línea puede estar junto a lo que lleva una caja.
    fn part(&self, bounds: &Bounds) -> Option<(f64, f64)> {
        let ((p, q), radius) = self.line;
        let middle = along(p, q, 0.5);
        let end = (middle.0 + self.end.0, middle.1 + self.end.1);
        let half = (q.0 - p.0).hypot(q.1 - p.1) / 2.0;
        bounds.part(middle, end, half + radius + TOUCH)
    }
}

impl Visitor for Holding<'_> {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        self.part(bounds).map(|part| part.0)
    }

    // Una caja que solo estorbaría donde ya estorba otra no hace falta abrirla.
    fn still(&mut self, _: f64, bounds: &Bounds) -> bool {
        let part = self.part(bounds);
        part.is_some_and(|part| !self.held.touched.covers(part) || !self.held.close.covers(part))
    }

    fn step(&mut self, hull: &[[f64; 2]], at: At) {
        // Correr un segmento junto a una convexa es correr un punto junto a ella
        // agrandada con él.
        let ((p, q), radius) = self.line;
        self.wide.clear();
        let corners = hull.iter();
        self.wide
            .extend(corners.flat_map(|v| [p, q].map(|x| (v[0] - x.0, v[1] - x.1))));
        convex_hull_into(&mut self.wide, &mut self.hull);
        let Held {
            touched,
            close,
            ends,
            ..
        } = &mut *self.held;
        for (spans, reach) in [(touched, radius), (close, radius + TOUCH)] {
            let span = within(&self.hull, (0.0, 0.0), self.end, reach);
            if let Some(span) = span.filter(|&span| !spans.covers(span)) {
                spans.add(span);
                ends.push((span.1, self.index, at));
            }
        }
    }
}

/// Las piezas que quedan junto a un punto, a no más de `reach` m, sin cubrirlo: de cada
/// una, a cuánto y hacia dónde le queda (`beside`), y cuál es.
struct Beside {
    x: Point,
    reach: f64,
    /// Las que lo tienen frente a un lado.
    facing: Vec<(f64, Point, At)>,
    /// La más cercana de las que lo tienen frente a un vértice.
    corner: Option<(f64, Point, At)>,
}

impl Visitor for Beside {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let gap = bounds.gap(self.x, self.x);
        (gap <= self.reach).then_some(gap)
    }

    fn still(&mut self, _: f64, _: &Bounds) -> bool {
        true
    }

    fn step(&mut self, hull: &[[f64; 2]], at: At) {
        let beside = beside(hull, self.x).filter(|(off, ..)| *off <= self.reach);
        let Some((off, way, facing)) = beside else {
            return;
        };
        if facing {
            self.facing.push((off, way, at));
        } else if self.corner.is_none_or(|(least, ..)| off < least) {
            self.corner = Some((off, way, at));
        }
    }
}

struct Touches {
    line: (Point, Point),
    reach: f64,
    found: Option<At>,
}

impl Visitor for Touches {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let gap = bounds.gap(self.line.0, self.line.1);
        (gap <= self.reach).then_some(gap)
    }

    fn still(&mut self, _: f64, _: &Bounds) -> bool {
        true
    }

    fn step(&mut self, hull: &[[f64; 2]], at: At) {
        if within(hull, self.line.0, self.line.1, self.reach).is_some() {
            self.found = Some(at);
        }
    }

    fn done(&self) -> bool {
        self.found.is_some()
    }
}

/// Lo más cerca que pasó una pieza de una línea.
#[derive(Debug, Clone, Copy)]
pub(super) struct Closest {
    /// La distancia, menos el radio de la línea.
    pub off: f64,
    /// El punto de la línea, y el de la pieza.
    pub x: Point,
    pub on: Point,
    pub at: Option<At>,
    pub radius: f64,
}

impl Closest {
    pub(super) const NONE: Closest = Closest {
        off: f64::INFINITY,
        x: (0.0, 0.0),
        on: (0.0, 0.0),
        at: None,
        radius: 0.0,
    };
}

struct Nearing<'a> {
    line: (Point, Point),
    radius: f64,
    best: &'a mut Closest,
}

impl Visitor for Nearing<'_> {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let gap = bounds.gap(self.line.0, self.line.1);
        (gap - self.radius < self.best.off).then_some(gap)
    }

    fn still(&mut self, gap: f64, _: &Bounds) -> bool {
        gap - self.radius < self.best.off
    }

    fn step(&mut self, hull: &[[f64; 2]], at: At) {
        let (p, q) = self.line;
        let (gap, t, on) = distance(hull, p, q);
        if gap - self.radius < self.best.off {
            *self.best = Closest {
                off: gap - self.radius,
                x: along(p, q, t),
                on,
                at: Some(at),
                radius: self.radius,
            };
        }
    }
}

struct Covering {
    x: Point,
    depth: f64,
    at: Option<At>,
}

impl Visitor for Covering {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let inner = bounds.inner(self.x);
        // Las que más lo pueden cubrir, primero.
        (inner > self.depth).then_some(-inner)
    }

    fn still(&mut self, gap: f64, _: &Bounds) -> bool {
        -gap > self.depth
    }

    fn step(&mut self, hull: &[[f64; 2]], at: At) {
        let depth = depth(hull, self.x);
        if depth > self.depth {
            (self.depth, self.at) = (depth, Some(at));
        }
    }
}

/// Las piezas que cubren un punto, con un paso de cada hoja: seguidos, avanzan casi igual.
struct Covers {
    x: Point,
    found: Vec<At>,
}

impl Visitor for Covers {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        (bounds.inner(self.x) >= 0.0).then_some(0.0)
    }

    fn still(&mut self, _: f64, _: &Bounds) -> bool {
        true
    }

    fn leaf(&mut self, at: At) -> bool {
        self.found.push(at);
        false
    }

    fn step(&mut self, _: &[[f64; 2]], _: At) {}
}

struct Around {
    x: Point,
    reach: f64,
    hulls: Vec<Vec<[f64; 2]>>,
}

impl Visitor for Around {
    fn enter(&mut self, bounds: &Bounds) -> Option<f64> {
        let gap = bounds.gap(self.x, self.x);
        (gap <= self.reach).then_some(gap)
    }

    fn still(&mut self, _: f64, _: &Bounds) -> bool {
        true
    }

    fn step(&mut self, hull: &[[f64; 2]], _: At) {
        if distance(hull, self.x, self.x).0 <= self.reach {
            self.hulls.push(hull.to_vec());
        }
    }
}
