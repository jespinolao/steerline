//! Lo que comparten las carrocerías con ficha de forma que se barren
//! estación por estación: la de los automóviles (`car`, con las pickups) y la
//! de los furgones y buses (`shell`). Sus vértices y sus trozos con la clase
//! de cada arista, la línea del borde del techo, el efecto de las piezas de
//! la ficha, el máximo suave que las redondea y la distancia a una elipse, el
//! hundimiento de costuras y vidrios, y las curvas de la ficha en metros con
//! los pasos de rueda.

use std::collections::{HashMap, HashSet};

use super::{
    curves::monotone,
    geom::{dot, key, lerp, sub},
    spec::{Curve, Role, Spec},
    Edge, Point3, Wheel,
};

/// Vértice de la superficie: posición y lugar en la sección (índice
/// fraccionario de sus puntos).
#[derive(Clone, Copy, Debug)]
pub(super) struct V {
    pub p: Point3,
    pub s: f64,
}

/// El vértice a la fracción `t` de `a` a `b`.
pub(super) fn lerp_v(a: &V, b: &V, t: f64) -> V {
    V {
        p: std::array::from_fn(|i| lerp(a.p[i], b.p[i], t)),
        s: lerp(a.s, b.s, t),
    }
}

/// Orden fijo de dos vértices, para que el corte de una arista dé el mismo
/// punto desde las dos caras que la comparten.
pub(super) fn before(a: &V, b: &V) -> bool {
    for i in 0..3 {
        match a.p[i].total_cmp(&b.p[i]) {
            std::cmp::Ordering::Less => return true,
            std::cmp::Ordering::Greater => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    a.s <= b.s
}

/// Dentro de una pieza: el campo hasta una décima de micra (un punto sobre
/// su borde, como un vértice de una estación en el lado recto de un
/// contorno, cuenta siempre como dentro).
pub(super) fn inside(f: f64) -> bool {
    f <= 1e-7
}

/// Fracción de la arista bajo la que un cruce cae en su punta: se toma la
/// punta (un vértice a una décima de milímetro de otro dejaría una astilla).
const SNAP: f64 = 2e-3;

/// Punto donde el campo cruza cero en la arista `a`–`b` (bisección sobre el
/// campo mismo, siempre en el mismo sentido de la arista). Un cruce junto a
/// una punta es esa punta.
fn crossing(a: &V, fa: f64, b: &V, fb: f64, field: &dyn Fn(&V) -> f64) -> V {
    let (a, fa, b) = if before(a, b) { (a, fa, b) } else { (b, fb, a) };
    let inside_a = inside(fa);
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..22 {
        let mid = (lo + hi) * 0.5;
        if inside(field(&lerp_v(a, b, mid))) == inside_a {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t = (lo + hi) * 0.5;
    if t < SNAP {
        *a
    } else if t > 1.0 - SNAP {
        *b
    } else {
        lerp_v(a, b, t)
    }
}

/// Arista común de un trozo.
pub(super) const PLAIN: u8 = 0;
/// Línea visible sobre una superficie suave (cintura, borde del techo).
pub(super) const LINE: u8 = 1;
/// Costura: línea visible con un surco de unos milímetros.
pub(super) const GROOVE: u8 = 2;
/// Barra de una parrilla: un surco más hondo, que se lee como barra.
pub(super) const BAR: u8 = 3;

/// Polígono convexo con la clase de cada arista (de un vértice al
/// siguiente).
#[derive(Clone, Debug)]
pub(super) struct Poly {
    pub v: Vec<V>,
    pub e: Vec<u8>,
}

/// Trozo de superficie de un color, ya recortado.
pub(super) struct Piece {
    pub poly: Poly,
    pub role: Role,
    pub group: u32,
}

impl Piece {
    /// La clase de cada arista del trozo en la malla.
    pub fn edges(&self) -> Vec<Edge> {
        let edge = |&class: &u8| match class {
            PLAIN => Edge::Plain,
            GROOVE | BAR => Edge::Seam,
            _ => Edge::Line,
        };
        self.poly.e.iter().map(edge).collect()
    }
}

/// Área (m²) de un trozo.
fn area(poly: &Poly) -> f64 {
    let mut n = [0.0; 3];
    let k = poly.v.len();
    for i in 0..k {
        let (a, b) = (poly.v[i].p, poly.v[(i + 1) % k].p);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() * 0.5
}

/// Parte el polígono en lo de dentro (campo ≤ 0) y lo de fuera. El corte queda
/// como arista `chord` en ambos donde sus dos puntas cumplen `keep` (una barra
/// o un montante solo dejan su línea, no la del borde de su pieza), y donde no,
/// como arista común o la que ya había ahí.
///
/// Una pieza angosta y sesgada, como un pilar inclinado, puede cruzar el
/// polígono de esquina a esquina: lo que deja a sus lados son dos trozos, y no
/// uno que la tape. Un trozo sin superficie (el corte justo en una esquina,
/// como el pie de un vidrio en la cintura) no queda.
pub(super) fn clip(
    poly: &Poly,
    f: &[f64],
    field: &dyn Fn(&V) -> f64,
    chord: u8,
    keep: &dyn Fn(&V) -> bool,
) -> [Vec<Poly>; 2] {
    // La clase del corte mientras se arman los trozos.
    const CUT: u8 = u8::MAX;
    let n = poly.v.len();
    let empty = Poly {
        v: Vec::with_capacity(n + 2),
        e: Vec::with_capacity(n + 2),
    };
    let mut sides = [empty.clone(), empty];
    // Dónde empieza cada tramo seguido del borde a cada lado.
    let mut starts = [Vec::new(), Vec::new()];
    for i in 0..n {
        let j = (i + 1) % n;
        let [here, there] = [f[i], f[j]].map(|f| usize::from(!inside(f)));
        sides[here].v.push(poly.v[i]);
        sides[here].e.push(poly.e[i]);
        if here != there {
            // El lado que sale recorre el corte; el que entra sigue por el
            // borde del polígono.
            let c = crossing(&poly.v[i], f[i], &poly.v[j], f[j], field);
            starts[there].push(sides[there].v.len());
            sides[here].v.push(c);
            sides[here].e.push(CUT);
            sides[there].v.push(c);
            sides[there].e.push(poly.e[i]);
        }
    }
    let mut out = if starts[0].len() < 2 {
        sides.map(|p| vec![p])
    } else {
        // El lado que pasa por el centro es uno solo.
        let k = n as f64;
        let centre = V {
            p: std::array::from_fn(|c| poly.v.iter().map(|v| v.p[c]).sum::<f64>() / k),
            s: poly.v.iter().map(|v| v.s).sum::<f64>() / k,
        };
        let whole = usize::from(!inside(field(&centre)));
        let mut out = [0, 1].map(|side| runs(&sides[side], &starts[side]));
        out[whole] = vec![sides[whole].clone()];
        out
    };
    for side in &mut out {
        for p in side.iter_mut() {
            let m = p.v.len();
            for k in 0..m {
                if p.e[k] == CUT {
                    let (a, b) = (p.v[k], p.v[(k + 1) % m]);
                    let line = chord != PLAIN && keep(&a) && keep(&b);
                    p.e[k] = if line { chord } else { class_of(poly, &a, &b) };
                }
            }
        }
        side.retain(|p| p.v.len() >= 3 && area(p) > 1e-9);
    }
    out
}

/// La clase de la arista `a`–`b` de `poly` (común si no es una de las suyas).
fn class_of(poly: &Poly, a: &V, b: &V) -> u8 {
    let n = poly.v.len();
    let is = |v: &V, w: &V| key(v.p) == key(w.p);
    (0..n)
        .find(|&k| is(&poly.v[k], a) && is(&poly.v[(k + 1) % n], b))
        .map_or(PLAIN, |k| poly.e[k])
}

/// Los tramos de `poly` que empiezan en `starts`, cada uno cerrado por su
/// corte.
fn runs(poly: &Poly, starts: &[usize]) -> Vec<Poly> {
    let n = poly.v.len();
    (0..starts.len())
        .map(|k| {
            let (from, to) = (starts[k], starts[(k + 1) % starts.len()]);
            let at = (from..from + (to + n - from) % n).map(|i| i % n);
            Poly {
                v: at.clone().map(|i| poly.v[i]).collect(),
                e: at.map(|i| poly.e[i]).collect(),
            }
        })
        .collect()
}

/// Línea del borde del techo del lado izquierdo, muestreada en x: los
/// pilares y el marco sobre los vidrios laterales se miden desde ella.
pub(super) struct RailLine {
    pub points: Vec<Point3>,
    pub x0: f64,
    pub dx: f64,
}

impl RailLine {
    /// Distancia de `p` (con su |y|) a la línea.
    pub fn distance(&self, p: Point3) -> f64 {
        let n = self.points.len();
        if n < 2 {
            return f64::INFINITY;
        }
        let q = [p[0], p[1].abs(), p[2]];
        // Solo los tramos cercanos en x (la línea avanza en x).
        let reach = 0.25;
        let first = (((q[0] - reach - self.x0) / self.dx).floor().max(0.0) as usize).min(n - 2);
        let last = (((q[0] + reach - self.x0) / self.dx).ceil().max(0.0) as usize).min(n - 2);
        let mut best = f64::INFINITY;
        for k in first..=last {
            let (a, b) = (self.points[k], self.points[k + 1]);
            let e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let w = [q[0] - a[0], q[1] - a[1], q[2] - a[2]];
            let len2 = e[0] * e[0] + e[1] * e[1] + e[2] * e[2];
            let t = if len2 > 0.0 {
                ((w[0] * e[0] + w[1] * e[1] + w[2] * e[2]) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = [w[0] - e[0] * t, w[1] - e[1] * t, w[2] - e[2] * t];
            best = best.min(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
        }
        best.sqrt()
    }
}

/// Máximo suave: redondea con radio `r` la esquina donde dos límites se
/// cruzan (con `r` = 0 es el máximo).
pub(super) fn smooth_max(a: f64, b: f64, r: f64) -> f64 {
    if r <= 0.0 || !a.is_finite() || !b.is_finite() {
        return a.max(b);
    }
    (a + b + ((a - b) * (a - b) + r * r).sqrt()) * 0.5 - r * 0.5
}

/// Distancia aproximada (m) a la elipse de centro `c` y semiejes `axes` en
/// la vista lateral: negativa dentro.
pub(super) fn ellipse_distance(c: [f64; 2], axes: [f64; 2], x: f64, z: f64) -> f64 {
    let (u, v) = ((x - c[0]) / axes[0], (z - c[1]) / axes[1]);
    (u.hypot(v) - 1.0) * axes[0].min(axes[1])
}

/// Lo que hace una pieza dentro de su contorno: pintar un color o separar
/// la superficie (una costura: solo se ve su línea).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Paint(Role),
    Seam,
}

/// Normales (sin normalizar) de la superficie en los vértices de los trozos
/// que cumplen `pick`, por posición.
fn normals_at(pieces: &[Piece], pick: impl Fn(&Piece) -> bool) -> HashMap<[u64; 3], Point3> {
    let mut normals = HashMap::new();
    for piece in pieces.iter().filter(|p| pick(p)) {
        let pts: Vec<Point3> = piece.poly.v.iter().map(|v| v.p).collect();
        let mut n = [0.0; 3];
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        for &p in &pts {
            let e: &mut Point3 = normals.entry(key(p)).or_insert([0.0; 3]);
            for c in 0..3 {
                e[c] += n[c];
            }
        }
    }
    normals
}

/// Mueve los vértices en `normals` hacia dentro `depth` metros a lo largo de
/// su normal, en todos los trozos que los comparten, salvo en los de los
/// colores `still`.
fn sink(pieces: &mut [Piece], normals: &HashMap<[u64; 3], Point3>, depth: f64, still: &[Role]) {
    for piece in pieces.iter_mut().filter(|p| !still.contains(&p.role)) {
        for v in &mut piece.poly.v {
            if let Some(n) = normals.get(&key(v.p)) {
                let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if length > 1e-14 {
                    v.p = std::array::from_fn(|c| v.p[c] - n[c] / length * depth);
                }
            }
        }
    }
}

/// Hondura del surco de una costura: la línea queda en un pliegue de más de
/// un grado (OCS no dibuja una arista más plana entre dos caras), salvo entre
/// caras anchas, donde `finish` separa sus dos lados.
const GROOVE_DEPTH: f64 = 0.003;

/// Hondura del surco de una barra de parrilla: la luz cambia a cada lado y
/// la barra se ve también en la vista sombreada lejana.
const BAR_DEPTH: f64 = 0.008;

/// Hunde las costuras: los vértices de sus líneas bajan `GROOVE_DEPTH` (las
/// barras de parrilla, `BAR_DEPTH`) a lo largo de la normal de la superficie.
/// Una barra solo se hunde donde la superficie mira al frente o atrás: en
/// la esquina del frente, vista de lado, mellaría el contorno.
///
/// El único vértice sobre un punto del contorno en planta (`plan`) no se
/// hunde: el modelo llega a cada uno de ellos.
fn groove_seams(pieces: &mut [Piece], plan: &[(f64, f64)]) {
    for (class, depth) in [(GROOVE, GROOVE_DEPTH), (BAR, BAR_DEPTH)] {
        let mut on_seam = HashSet::new();
        for piece in pieces.iter() {
            let n = piece.poly.v.len();
            for k in 0..n {
                if piece.poly.e[k] == class {
                    on_seam.insert(key(piece.poly.v[k].p));
                    on_seam.insert(key(piece.poly.v[(k + 1) % n].p));
                }
            }
        }
        let mut normals = normals_at(pieces, |p| p.role != Role::Glass);
        normals.retain(|k, n| {
            let facing = class != BAR
                || n[0].abs() >= 0.7 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            on_seam.contains(k) && facing
        });
        for &(x, y) in plan {
            let over = |p: &Point3| (p[0] - x).abs() < 1e-9 && (p[1] - y).abs() < 1e-9;
            let points = pieces.iter().flat_map(|q| &q.poly.v).map(|v| v.p);
            let over: HashSet<_> = points.filter(over).map(key).collect();
            if over.iter().all(|k| normals.contains_key(k)) {
                normals.retain(|k, _| !over.contains(k));
            }
        }
        sink(pieces, &normals, depth, &[]);
    }
}

/// Hundimiento de los vidrios bajo la superficie: el borde interior de su
/// marco baja con ellos y queda como una cara de retorno inclinada.
pub(super) const GLASS_INSET: f64 = 0.014;

/// Hunde los vértices de los vidrios (y los de las piezas vecinas que los
/// comparten, el borde interior del marco) a lo largo de la normal del
/// vidrio: el borde se lee como un escalón y no como un cambio de color. Los
/// trozos de los colores `still` se quedan en su lugar.
fn inset_glass(pieces: &mut [Piece], still: &[Role]) {
    let normals = normals_at(pieces, |p| p.role == Role::Glass);
    sink(pieces, &normals, GLASS_INSET, still);
}

/// Da relieve a los trozos: hunde los vidrios y las costuras sin que se
/// separen de lo que los rodea. Quedaría una rendija por la que se ve el fondo
/// junto a los colores `still`, que no bajan con el vidrio, y donde el vértice
/// de una pieza cae dentro de una arista de su vecina, que no lo tiene: el
/// vidrio toma ese vértice, y lo demás lo cierra una cara.
///
/// Los puntos del contorno en planta, `plan`, conservan un vértice encima.
pub(super) fn relief(pieces: &mut Vec<Piece>, plan: &[(f64, f64)], still: &[Role]) {
    // Una celda sin alto no pone caras, y sus aristas pasarían por vecinas.
    pieces.retain(|p| area(&p.poly) > 1e-12);
    // Los vértices que caen dentro de una arista de un vidrio.
    let mut taken: Vec<(usize, usize, Vec<V>)> = Vec::new();
    for border in borders(pieces) {
        let Piece { poly, role, .. } = &pieces[border.piece];
        if *role == Role::Glass {
            let k = border.edge;
            let ends = [poly.v[k].p, poly.v[(k + 1) % poly.v.len()].p];
            let inner = |v: &V| ends.iter().all(|&e| off_line(v.p, e, e) > ON_LINE);
            let beyond = border.beyond.iter().map(|&(i, k)| pieces[i].poly.v[k]);
            taken.push((border.piece, k, beyond.filter(inner).collect()));
        }
    }
    for (i, k, between) in taken.into_iter().rev() {
        let poly = &mut pieces[i].poly;
        let class = poly.e[k];
        poly.e.splice(k..k, between.iter().map(|_| class));
        poly.v.splice(k + 1..k + 1, between);
    }
    // Con ellos, el vidrio nunca pasa de su vecina: es ella la que cierra.
    let mut borders = borders(pieces);
    borders.retain(|b| pieces[b.piece].role != Role::Glass);
    inset_glass(pieces, still);
    groove_seams(pieces, plan);
    for border in borders {
        let Piece { poly, role, group } = &pieces[border.piece];
        let mut chain = vec![poly.v[border.edge]];
        chain.extend(border.beyond.iter().map(|&(i, k)| pieces[i].poly.v[k]));
        chain.push(poly.v[(border.edge + 1) % poly.v.len()]);
        chain.dedup_by_key(|v| key(v.p));
        let (role, group) = (*role, *group);
        // Donde no hay vidrio, solo lo que se hundió con él.
        let glazed = border
            .beyond
            .iter()
            .any(|&(i, _)| pieces[i].role == Role::Glass);
        let slit = if glazed { SLIT } else { SLIT + BAR_DEPTH };
        let faces = close(&chain, slit).into_iter();
        pieces.extend(faces.map(|poly| Piece { poly, role, group }));
    }
}

/// Una arista de un trozo y lo que hay al otro lado.
struct Border {
    piece: usize,
    edge: usize,
    /// Los vértices de los vecinos (trozo y lugar en él) que caen sobre ella, en
    /// su orden.
    beyond: Vec<(usize, usize)>,
}

/// Las aristas con un vecino al otro lado. La que comparten dos trozos va una
/// vez, por uno de ellos; la que recorren varios, por el más largo.
fn borders(pieces: &[Piece]) -> Vec<Border> {
    let next = |i: usize, k: usize| (k + 1) % pieces[i].poly.v.len();
    let at = |i: usize, k: usize| pieces[i].poly.v[k].p;
    let mut uses: HashMap<_, Vec<(usize, usize)>> = HashMap::new();
    for (i, piece) in pieces.iter().enumerate() {
        for k in 0..piece.poly.v.len() {
            let (a, b) = (key(at(i, k)), key(at(i, next(i, k))));
            uses.entry((a.min(b), a.max(b))).or_default().push((i, k));
        }
    }
    let mut out = Vec::new();
    let mut alone = Vec::new();
    for users in uses.into_values() {
        match users[..] {
            [edge] => alone.push(edge),
            [p, q] => {
                // Su color, para la cara que la cierre: antes el de la
                // carrocería y nunca el del vidrio.
                let rank = |p: (usize, usize)| match pieces[p.0].role {
                    Role::Paint | Role::Livery => 0,
                    Role::Glass => 2,
                    _ => 1,
                };
                let ((piece, edge), (i, k)) = if rank(q) < rank(p) { (q, p) } else { (p, q) };
                let beyond = vec![(i, next(i, k)), (i, k)];
                out.push(Border {
                    piece,
                    edge,
                    beyond,
                });
            }
            _ => {}
        }
    }
    // Las de un solo trozo, por x: sobre cada una, los vértices de las que la
    // recorren al revés, enteras o en parte.
    let from = |&(i, k): &(usize, usize)| at(i, k)[0].min(at(i, next(i, k))[0]);
    alone.sort_by(|p, q| from(p).total_cmp(&from(q)).then(p.cmp(q)));
    let longest = alone
        .iter()
        .map(|&(i, k)| (at(i, k)[0] - at(i, next(i, k))[0]).abs())
        .fold(0.0, f64::max);
    for &(piece, edge) in &alone {
        let (a, b) = (at(piece, edge), at(piece, next(piece, edge)));
        let length = off_line(b, a, a);
        if length < 2.0 * ON_LINE {
            continue;
        }
        let spare = ON_LINE / length;
        let (x0, x1) = (a[0].min(b[0]) - ON_LINE, a[0].max(b[0]) + ON_LINE);
        let start = alone.partition_point(|e| from(e) < x0 - longest);
        let mut ends: Vec<(f64, (usize, usize))> = Vec::new();
        for &(i, k) in alone[start..].iter().take_while(|e| from(e) <= x1) {
            let (p, q) = (at(i, next(i, k)), at(i, k));
            let (s, t) = (along(p, a, b), along(q, a, b));
            let beside = off_line(p, a, b) < ON_LINE && off_line(q, a, b) < ON_LINE;
            if i != piece && beside && s < t && s < 1.0 - spare && t > spare {
                let there = [(s, (i, next(i, k))), (t, (i, k))];
                let within = |e: &(f64, _)| (-spare..=1.0 + spare).contains(&e.0);
                ends.extend(there.into_iter().filter(within));
            }
        }
        ends.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut beyond: Vec<(usize, usize)> = ends.into_iter().map(|(_, e)| e).collect();
        beyond.dedup_by_key(|&mut (i, k)| key(at(i, k)));
        if !beyond.is_empty() {
            out.push(Border {
                piece,
                edge,
                beyond,
            });
        }
    }
    out.sort_by_key(|b| (b.piece, b.edge));
    out
}

/// Un vértice está sobre una recta hasta esta distancia (m).
const ON_LINE: f64 = 3e-4;

/// Rendija más angosta que se cierra (m): la que deja el surco de una costura
/// no se ve.
const SLIT: f64 = 0.005;

/// Fracción de la recta `a`–`b` a la que queda `p`.
fn along(p: Point3, a: Point3, b: Point3) -> f64 {
    let (d, w) = (sub(b, a), sub(p, a));
    dot(w, d) / dot(d, d).max(1e-18)
}

/// Distancia (m) de `p` a la recta `a`–`b`.
fn off_line(p: Point3, a: Point3, b: Point3) -> f64 {
    let t = along(p, a, b);
    let w: Point3 = std::array::from_fn(|c| p[c] - lerp(a[c], b[c], t));
    dot(w, w).sqrt()
}

/// Las caras que cierran lo que el hundimiento separó de la arista recta entre
/// los extremos de `chain`: una por cada tramo que se aparta de ella más de
/// `slit`, sin los puntos que quedan en línea.
fn close(chain: &[V], slit: f64) -> Vec<Poly> {
    let last = chain.len() - 1;
    let (a, b) = (chain[0].p, chain[last].p);
    let off: Vec<f64> = chain.iter().map(|q| off_line(q.p, a, b)).collect();
    let mut out = Vec::new();
    let mut from = 0;
    for to in 1..=last {
        if to < last && off[to] > 0.001 {
            continue;
        }
        if off[from..to].iter().any(|&d| d > slit) {
            let mut v = vec![chain[to], chain[from]];
            for k in from + 1..to {
                if off_line(chain[k].p, v[v.len() - 1].p, chain[k + 1].p) > ON_LINE {
                    v.push(chain[k]);
                }
            }
            let e = vec![PLAIN; v.len()];
            out.push(Poly { v, e });
        }
        from = to;
    }
    out
}

/// Las curvas de la ficha en metros de una carrocería con ficha (el `Shape`
/// de `car` y el de `shell`): una curva en `x` y los pasos de rueda en la
/// vista lateral.
pub(super) trait ShapeCurves {
    /// La ficha de la carrocería.
    fn spec(&self) -> &Spec;
    /// El largo y la altura de la unidad (m).
    fn size(&self) -> (f64, f64);
    /// Las ruedas de la unidad.
    fn wheels(&self) -> &[Wheel];

    /// La curva `points` de la ficha en `x` (m desde el frente).
    fn curve(&self, points: &Curve, x: f64) -> f64 {
        monotone(points, x / self.size().0)
    }

    /// Paso de rueda de `w` en la vista lateral: media elipse que nace del
    /// zócalo y pasa a la altura del eje tan ancha como el arco del radio de
    /// la ficha (semieje horizontal, altura de la cima, altura de la base).
    fn arch_shape(&self, w: &Wheel) -> (f64, f64, f64) {
        let (spec, h) = (self.spec(), self.size().1);
        let r = w.radius * spec.section.arch;
        let top = w.radius + r;
        let base = (h * self.curve(&spec.profile.lower, w.x)).min(w.radius * 0.9);
        let k = ((w.radius - base) / (top - base)).clamp(0.0, 0.95);
        (r / (1.0 - k * k).sqrt(), top, base)
    }

    /// Altura del paso de rueda en `x` (o 0 fuera de las ruedas).
    fn arch(&self, x: f64) -> f64 {
        self.wheels()
            .iter()
            .filter_map(|w| {
                let (a, top, base) = self.arch_shape(w);
                let u = (x - w.x) / a;
                (u.abs() < 1.0).then(|| base + (top - base) * (1.0 - u * u).sqrt())
            })
            .fold(0.0, f64::max)
    }

    /// Cuánto queda recto el costado sobre un paso de rueda en `x`: 1 sobre
    /// la rueda y su labio, 0 lejos de ella, con una transición suave a lo
    /// largo.
    fn arch_blend(&self, x: f64) -> f64 {
        // Recto en todo el paso y su labio (sin el redondeo del zócalo, que
        // ahí se vería como una mancha oscura junto al borde); la transición
        // va en los 25 cm siguientes.
        let lip = self.spec().section.arch_lip;
        self.wheels()
            .iter()
            .map(|w| {
                let (a, _, _) = self.arch_shape(w);
                let reach = a + lip + 0.02;
                let t = ((reach + 0.25 - (x - w.x).abs()) / 0.25).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            })
            .fold(0.0, f64::max)
    }

    /// Labios de los pasos de rueda: (centro, semiejes) de cada eje.
    fn lips(&self) -> Vec<([f64; 2], [f64; 2])> {
        let lip = self.spec().section.arch_lip;
        let mut out: Vec<([f64; 2], [f64; 2])> = Vec::new();
        for w in self.wheels() {
            if out.iter().all(|(c, _)| (c[0] - w.x).abs() > 1e-6) {
                let (a, top, base) = self.arch_shape(w);
                out.push(([w.x, base], [a + lip, top - base + lip]));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un trozo en el plano `y` = 0, de esquinas `[x, z]`.
    fn piece(role: Role, corners: &[[f64; 2]]) -> Piece {
        let v = corners.iter().map(|&[x, z]| V {
            p: [x, 0.0, z],
            s: 0.0,
        });
        Piece {
            poly: Poly {
                v: v.collect(),
                e: vec![PLAIN; corners.len()],
            },
            role,
            group: 0,
        }
    }

    /// Una franja sesgada que cruza una celda de esquina a esquina deja dos
    /// trozos a sus lados, y entre los tres la cubren justa.
    #[test]
    fn a_slanted_part_leaves_a_piece_at_each_side() {
        let cell = piece(
            Role::Paint,
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        );
        let field = |v: &V| (v.p[0] - v.p[2]).abs() - 0.2;
        let f: Vec<f64> = cell.poly.v.iter().map(field).collect();
        let [within, without] = clip(&cell.poly, &f, &field, LINE, &|_| true);
        assert_eq!((within.len(), without.len()), (1, 2));
        assert_eq!(within[0].v.len(), 6);
        let lines = |p: &Poly| p.e.iter().filter(|&&e| e == LINE).count();
        assert_eq!(lines(&within[0]), 2);
        for corner in &without {
            assert_eq!((corner.v.len(), lines(corner)), (3, 1));
        }
        let whole: f64 = within.iter().chain(&without).map(area).sum();
        assert!((whole - 1.0).abs() < 1e-6, "{whole}");
    }

    /// El vidrio hundido no se separa de lo que lo rodea: toma el vértice que
    /// dos piezas de abajo ponen en medio de su borde, y donde es más angosto
    /// que la pieza de arriba, una cara cierra el escalón.
    #[test]
    fn sunk_glass_stays_joined_to_its_neighbours() {
        let mut pieces = vec![
            piece(
                Role::Paint,
                &[[0.0, 0.0], [0.4, 0.0], [0.4, 1.0], [0.0, 1.0]],
            ),
            piece(
                Role::Paint,
                &[[0.4, 0.0], [1.0, 0.0], [1.0, 1.0], [0.4, 1.0]],
            ),
            piece(
                Role::Glass,
                &[[0.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]],
            ),
            piece(
                Role::Paint,
                &[[-0.1, 2.0], [1.1, 2.0], [1.1, 3.0], [-0.1, 3.0]],
            ),
        ];
        relief(&mut pieces, &[], &[]);
        let sunk = |v: &V| (v.p[1].abs() - GLASS_INSET).abs() < 1e-12;
        assert_eq!(pieces[2].poly.v.len(), 5);
        assert!(pieces[2].poly.v.iter().all(sunk));
        let foot = |p: &Piece| p.poly.v.iter().any(|v| v.p[0] == 0.4 && sunk(v));
        assert!(pieces[..3].iter().all(foot));
        // Arriba, el escalón: los dos extremos de la chapa y las dos esquinas
        // hundidas del vidrio.
        assert_eq!(pieces.len(), 5);
        let step = &pieces[4].poly.v;
        assert_eq!(step.len(), 4);
        assert_eq!(step.iter().filter(|v| sunk(v)).count(), 2);
        assert!(step.iter().all(|v| v.p[2] == 2.0));
    }
}
