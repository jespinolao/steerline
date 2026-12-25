//! Ficha del vehículo: vistas lateral y en planta a su largo real, sus
//! cotas de largo y una tabla de datos. Todo en metros; el dibujo, × `scale`.
use crate::draw::{tag, LAYER_STAMP};
use crate::drive::speed_text;
use crate::store::Trajectory;
use crate::template::{written, Rect};
use crate::units::decimal;
use codec::entities::{Circle, LwPolyline, LwVertex, Text, TextHorizontalAlignment};
use codec::types::{Color, Vector2, Vector3};
use codec::EntityType;
use steerline_engine::free::{FreeSteer, Steering};
use steerline_engine::plan_view::PlanView;
use steerline_engine::Vehicle;

/// Alto del texto, en metros.
const TEXT_HEIGHT: f64 = 0.5;
/// Largo de cada marca de una cota, a cada lado de la línea, en metros.
const TICK: f64 = 0.15;
/// Separación vertical entre filas de cotas, en metros.
const ROW_PITCH: f64 = 1.0;
/// Distancia del texto de una cota sobre su línea, en metros.
const DIM_TEXT_LIFT: f64 = 0.2;
/// Distancia de la última cota a la primera línea de la tabla, en metros.
const TABLE_GAP: f64 = 1.5;
/// Distancia entre líneas de la tabla, en metros.
const TABLE_PITCH: f64 = 0.8;
/// Lo que baja una letra con descendente bajo su línea base, en metros.
const DESCENT: f64 = 0.25 * TEXT_HEIGHT;
/// Ancho aproximado de un carácter, en veces el alto del texto.
const CHAR_WIDTH: f64 = 0.6;
/// Caracteres que una línea de la tabla puede tener aunque la silueta sea
/// más corta.
const MIN_LINE_CHARS: usize = 40;

pub(crate) use steerline_engine::side_view::straight_length;
use steerline_engine::side_view::{layout, side_view, Placed, Stroke};

/// Dibujante de la ficha: pasa metros relativos a `at` a coordenadas del
/// dibujo y etiqueta cada entidad.
struct Pen<'a> {
    at: (f64, f64),
    id: &'a str,
    scale: f64,
    out: Vec<EntityType>,
}

impl Pen<'_> {
    fn point(&self, x: f64, y: f64) -> Vector3 {
        Vector3::new(
            (self.at.0 + x) * self.scale,
            (self.at.1 + y) * self.scale,
            0.0,
        )
    }

    /// Polilínea por los vértices `(x, y, bulge)`.
    fn path(&mut self, vertices: &[(f64, f64, f64)], closed: bool) {
        let mut polyline = LwPolyline::new();
        tag(&mut polyline.common, LAYER_STAMP, Color::ByLayer, self.id);
        polyline.vertices = vertices
            .iter()
            .map(|&(x, y, bulge)| {
                let p = self.point(x, y);
                LwVertex::with_bulge(Vector2::new(p.x, p.y), bulge)
            })
            .collect();
        polyline.is_closed = closed;
        self.out.push(EntityType::LwPolyline(polyline));
    }

    fn poly(&mut self, points: &[(f64, f64)], closed: bool) {
        let vertices: Vec<_> = points.iter().map(|&(x, y)| (x, y, 0.0)).collect();
        self.path(&vertices, closed);
    }

    fn circle(&mut self, x: f64, y: f64, radius: f64) {
        let mut circle = Circle::from_center_radius(self.point(x, y), radius * self.scale);
        tag(&mut circle.common, LAYER_STAMP, Color::ByLayer, self.id);
        self.out.push(EntityType::Circle(circle));
    }

    /// Texto de `TEXT_HEIGHT` a la izquierda de `(x, y)`, o centrado en `x`.
    fn text(&mut self, value: String, x: f64, y: f64, centred: bool) {
        let at = self.point(x, y);
        let mut text = Text::with_value(value, at).with_height(TEXT_HEIGHT * self.scale);
        if centred {
            text.horizontal_alignment = TextHorizontalAlignment::Center;
            text.alignment_point = Some(at);
        }
        tag(&mut text.common, LAYER_STAMP, Color::ByLayer, self.id);
        self.out.push(EntityType::Text(text));
    }

    /// Cota de `x0` a `x1` a la altura `y`: línea, dos marcas y el largo.
    fn dimension(&mut self, x0: f64, x1: f64, y: f64) {
        self.poly(&[(x0, y), (x1, y)], false);
        for x in [x0, x1] {
            self.poly(&[(x, y - TICK), (x, y + TICK)], false);
        }
        self.text(
            decimal((x1 - x0).abs()),
            (x0 + x1) / 2.0,
            y + DIM_TEXT_LIFT,
            true,
        );
    }
}

/// Entidades de la ficha de `vehicle` con la esquina inferior izquierda de
/// toda la ficha en `at` (metros): la tabla abajo, las cotas sobre ella y la
/// silueta encima. Cada una lleva la XDATA de `trajectory_id`.
///
/// - Silueta: la vista lateral del modelo 3D del vehículo (`side_view`), cada
///   unidad a su largo real, a su alto y con los ejes donde están; sin
///   modelo, la dibujada según el tipo (`Vehicle::silhouette_kind`). Bajo
///   cada eje, una rueda: neumático, llanta y, salvo en un automóvil, cubo
///   (círculos concéntricos).
/// - Planta sobre el perfil lateral, a la misma escala y con el frente alineado.
/// - Cotas bajo la silueta: de la primera unidad (voladizo delantero, entre
///   ejes y voladizo trasero), del enganche al eje de cada unidad arrastrada
///   (`towed_dimensions`) y el largo total.
/// - Tabla: una línea de texto «Rótulo: valor» por dato; con `free`, también
///   la velocidad, el tiempo de tope a tope y, si no son los de siempre, el
///   peralte y la fricción. Un valor largo sigue en las líneas de abajo,
///   alineado tras el rótulo.
///
/// Con `scale` unidades del dibujo por metro. Sus textos, en el idioma de lo
/// que se dibuja (`i18n::drawing`).
pub fn stamp_entities(
    vehicle: &Vehicle,
    free: Option<&FreeSteer>,
    at: (f64, f64),
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    crate::i18n::drawing(|| drawn(vehicle, free, at, trajectory_id, scale))
}

/// Lo que ocupa la ficha `entities` (de `stamp_entities`, con `scale` unidades del
/// dibujo por metro), en metros. `None` sin ficha.
pub(crate) fn area(entities: &[EntityType], scale: f64) -> Option<Rect> {
    let mut points: Vec<(f64, f64)> = written(entities, scale).into_iter().flatten().collect();
    for entity in entities {
        match entity {
            EntityType::LwPolyline(line) => {
                let all = line.vertices.iter().map(|v| v.location);
                points.extend(all.map(|p| (p.x / scale, p.y / scale)));
            }
            EntityType::Circle(circle) => {
                let (x, y) = (circle.center.x / scale, circle.center.y / scale);
                let radius = circle.radius / scale;
                points.extend([(x - radius, y - radius), (x + radius, y + radius)]);
            }
            _ => {}
        }
    }
    let &(x, y) = points.first()?;
    let [x0, y0, x1, y1] = points.iter().fold([x, y, x, y], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    });
    Some([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// Las cotas del enganche al eje de cada unidad arrastrada, `[desde, hasta]` en
/// metros desde el frente, por filas. La que empieza antes de que termine la
/// anterior va en otra (los troncos de un maderero, cuyo soporte va delante de
/// los ejes del jeep), y una nula (un remolque con sus ejes bajo el soporte)
/// no se dibuja.
fn towed_dimensions(placed: &[Placed]) -> Vec<Vec<(f64, f64)>> {
    let mut rows: Vec<Vec<(f64, f64)>> = Vec::new();
    for pair in placed.windows(2) {
        let axle = pair[1].front + pair[1].unit.rear_axle.position;
        let Some(hitch) = pair[0].hitch.filter(|hitch| axle - hitch > 0.005) else {
            continue;
        };
        let free = |row: &&mut Vec<(f64, f64)>| row.iter().all(|span| span.1 <= hitch + 1e-9);
        match rows.iter_mut().find(free) {
            Some(row) => row.push((hitch, axle)),
            None => rows.push(vec![(hitch, axle)]),
        }
    }
    rows
}

/// `stamp_entities` en el idioma de Steerline.
fn drawn(
    vehicle: &Vehicle,
    free: Option<&FreeSteer>,
    at: (f64, f64),
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    let view = side_view(vehicle);
    let placed = layout(vehicle);
    let total = view.length;
    let limit = ((total / (CHAR_WIDTH * TEXT_HEIGHT)).floor() as usize).max(MIN_LINE_CHARS);
    let lines: Vec<(String, usize)> = table(vehicle, free)
        .into_iter()
        .flat_map(|line| wrap(line, limit))
        .collect();

    // Bajo el suelo de la silueta: las filas de cotas (las de los enganches
    // solo en los articulados), el espacio hasta la tabla y sus líneas. El
    // suelo se sube eso, para que la última línea quede sobre `at`.
    let towed = towed_dimensions(&placed);
    let rows = 2.0 + towed.len() as f64;
    let below = rows * ROW_PITCH + TABLE_GAP + (lines.len() as f64 - 1.0) * TABLE_PITCH;
    let mut pen = Pen {
        at: (at.0, at.1 + below + DESCENT),
        id: trajectory_id,
        scale,
        out: Vec::new(),
    };

    for stroke in view.strokes {
        match stroke {
            Stroke::Path { vertices, closed } => pen.path(&vertices, closed),
            Stroke::Circle {
                center: (x, y),
                radius,
            } => pen.circle(x, y, radius),
        }
    }

    // Cotas: la primera unidad, los enganches y, al final, el largo total.
    let first = &placed[0];
    let mut row = -ROW_PITCH;
    let steer = first.unit.steer_axle.as_ref().map_or(0.0, |a| a.position);
    let rear = first.unit.rear_axle.position;
    pen.dimension(0.0, steer, row);
    pen.dimension(steer, rear, row);
    pen.dimension(rear, first.unit.length, row);
    for spans in towed {
        row -= ROW_PITCH;
        for (hitch, axle) in spans {
            pen.dimension(hitch, axle, row);
        }
    }
    row -= ROW_PITCH;
    pen.dimension(0.0, total, row);

    for (k, (line, indent)) in lines.into_iter().enumerate() {
        let x = indent as f64 * CHAR_WIDTH * TEXT_HEIGHT;
        pen.text(line, x, row - TABLE_GAP - k as f64 * TABLE_PITCH, false);
    }
    let plan = PlanView::aligned(vehicle);
    let half_span = plan
        .iter()
        .flat_map(|path| &path.points)
        .map(|&(_, y)| y.abs())
        .fold(0.0_f64, f64::max);
    let centre = view.height + ROW_PITCH + half_span;
    for path in plan {
        let points: Vec<_> = path
            .points
            .into_iter()
            .map(|(x, y)| (-x, centre - y))
            .collect();
        pen.poly(&points, path.closed);
    }
    pen.out
}

/// `line` («Rótulo: valor») partida entre palabras en líneas de a lo más
/// `limit` caracteres, cada una con su sangría en caracteres: las que siguen
/// a la primera van alineadas tras «Rótulo: ». Una palabra más larga que eso
/// va sola en su línea.
fn wrap(line: String, limit: usize) -> Vec<(String, usize)> {
    let value = match line.find(": ") {
        Some(colon) if line.chars().count() > limit => colon + 2,
        _ => return vec![(line, 0)],
    };
    let indent = line[..value].chars().count();
    let mut out = Vec::new();
    // La línea en curso, su sangría y si ya lleva alguna palabra del valor.
    let mut current = line[..value - 1].to_string();
    let mut lead = 0;
    let mut has_word = false;
    for word in line[value..].split_whitespace() {
        let width = lead + current.chars().count() + 1 + word.chars().count();
        if has_word && width > limit {
            out.push((std::mem::take(&mut current), lead));
            lead = indent;
            current.push_str(word);
        } else {
            current.push(' ');
            current.push_str(word);
        }
        has_word = true;
    }
    out.push((current, lead));
    out
}

/// Un ángulo en radianes, en grados con un decimal.
fn angle(radians: f64) -> String {
    crate::i18n::fixed(radians.to_degrees(), 1)
}

/// Los ajustes de velocidad que muestra la tabla de la ficha de `t`: los de
/// su simulación, si la tiene; si no, los del último clic libre guardado con
/// velocidad (los dibujos antiguos no cambian). Sin ninguno de los dos (una
/// trayectoria geométrica sin simular), ninguno.
pub fn stamp_settings(t: &Trajectory) -> Option<FreeSteer> {
    t.simulation.or_else(|| {
        t.steps().into_iter().rev().find_map(|(_, s)| match s {
            Steering::Free(f) => Some(f),
            Steering::Arc
            | Steering::FixedArc { .. }
            | Steering::Geometric { .. }
            | Steering::Follow { .. }
            | Steering::Pursuit { .. }
            | Steering::Waypoint { .. }
            | Steering::Track { .. }
            | Steering::Line
            | Steering::Reverse(_) => None,
        })
    })
}

/// Las líneas de la tabla, «Rótulo: valor», en el idioma de Steerline.
fn table(vehicle: &Vehicle, free: Option<&FreeSteer>) -> Vec<String> {
    // El nombre en el idioma de Steerline, también el de una trayectoria
    // dibujada en otro idioma.
    let mut lines = vec![tr!(
        "stamp",
        "name",
        value = crate::names::localized(vehicle)
    )];
    if let Some(source) = vehicle.sources.first() {
        lines.push(tr!("stamp", "source", value = source.document.as_str()));
    }
    let width = vehicle.units.iter().map(|u| u.width).fold(0.0, f64::max);
    lines.push(tr!("stamp", "width", value = decimal(width)));
    for (index, unit) in vehicle.units.iter().enumerate() {
        if let Some(height) = &unit.height {
            let value = crate::units::height_text(height);
            if vehicle.units.len() == 1 {
                lines.push(tr!("stamp", "height", value = value));
            } else {
                lines.push(tr!(
                    "stamp",
                    "height-of-unit",
                    unit = (index + 1),
                    value = value
                ));
            }
        }
    }
    lines.push(tr!(
        "stamp",
        "track",
        value = decimal(vehicle.units[0].rear_axle.track)
    ));
    lines.push(tr!(
        "stamp",
        "steering-angle",
        value = angle(vehicle.wheel_steer_limit())
    ));
    for (i, unit) in vehicle.units.iter().enumerate() {
        use steerline_engine::RearSteering;
        match unit.rear_steering {
            Some(RearSteering::RearOnly) => lines.push(tr!("stamp", "rear-only")),
            Some(RearSteering::SkidSteer) => lines.push(tr!("stamp", "skid-steer")),
            Some(RearSteering::ArticulatedSymmetric { .. }) => {
                lines.push(tr!("stamp", "articulated"))
            }
            Some(RearSteering::ArticulatedFrontSteer {
                max_articulation, ..
            }) => {
                lines.push(tr!("stamp", "front-steer-articulated"));
                lines.push(tr!(
                    "stamp",
                    "articulation",
                    value = angle(max_articulation)
                ));
            }
            Some(RearSteering::CounterPhase { enabled, .. }) => lines.push(if enabled {
                tr!("stamp", "counter-phase")
            } else {
                tr!("stamp", "front-only")
            }),
            Some(RearSteering::Manual { angle: steer, .. }) => {
                lines.push(tr!("stamp", "bogie", unit = (i + 1), value = angle(steer)))
            }
            Some(RearSteering::ByArticulation { .. } | RearSteering::Reach { .. }) | None => {}
        }
    }
    lines.push(tr!(
        "stamp",
        "min-radius",
        value = decimal(vehicle.min_front_axle_radius())
    ));
    if let Some(free) = free {
        lines.push(tr!("stamp", "speed", value = speed_text(free.speed_kmh)));
        lines.push(tr!(
            "stamp",
            "lock-to-lock",
            value = decimal(free.lock_to_lock_s)
        ));
        if free.superelevation != FreeSteer::default().superelevation {
            let percent = crate::i18n::fixed(free.superelevation * 100.0, 1);
            lines.push(tr!("stamp", "superelevation", value = percent));
        }
        match free.friction {
            Some(friction) => lines.push(tr!("stamp", "friction", value = decimal(friction))),
            // La tabla del MOP, la de siempre, no se rotula, como el peralte 0 %.
            None if free.standard != FreeSteer::default().standard => lines.push(tr!(
                "stamp",
                "friction-table",
                standard = crate::standard::short_name(free.standard)
            )),
            None => {}
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{LAYER_STAMP, XDATA_APP};
    use steerline_engine::{library, Silhouette};

    const ID: &str = "t1";
    const AT: (f64, f64) = (100.0, 50.0);

    fn texts(all: &[EntityType]) -> Vec<&codec::entities::Text> {
        all.iter()
            .filter_map(|e| match e {
                EntityType::Text(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    fn circles(all: &[EntityType]) -> Vec<&codec::entities::Circle> {
        all.iter()
            .filter_map(|e| match e {
                EntityType::Circle(c) => Some(c),
                _ => None,
            })
            .collect()
    }

    fn lines(all: &[EntityType]) -> Vec<&codec::entities::LwPolyline> {
        all.iter()
            .filter_map(|e| match e {
                EntityType::LwPolyline(p) => Some(p),
                _ => None,
            })
            .collect()
    }

    fn number(text: &str) -> Option<f64> {
        text.replace(',', ".").parse().ok()
    }

    /// Los textos que son solo un número (las cotas): (y, x, valor), de
    /// arriba abajo y de izquierda a derecha.
    fn dimensions(all: &[EntityType]) -> Vec<(f64, f64, f64)> {
        let mut found: Vec<(f64, f64, f64)> = texts(all)
            .iter()
            .filter_map(|t| number(&t.value).map(|v| (t.insertion_point.y, t.insertion_point.x, v)))
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
        found
    }

    fn e12() -> Vehicle {
        library::builtin()
            .into_iter()
            .find(|v| v.name.contains("E12"))
            .expect("E12")
    }

    fn values(all: &[EntityType]) -> Vec<String> {
        texts(all).iter().map(|t| t.value.clone()).collect()
    }

    #[test]
    fn the_stamp_dimensions_add_up_to_the_length() {
        for v in library::builtin() {
            let all = stamp_entities(&v, None, AT, ID, 1.0);
            let dims = dimensions(&all);
            // Cotas de la primera unidad: la fila más alta, tres textos.
            let top = dims[0].0;
            let first: Vec<f64> = dims
                .iter()
                .filter(|d| (d.0 - top).abs() < 1e-9)
                .map(|d| d.2)
                .collect();
            assert_eq!(first.len(), 3, "{}", v.id);
            let u = &v.units[0];
            assert!(
                (first.iter().sum::<f64>() - u.length).abs() < 0.01,
                "{}: {first:?} vs {}",
                v.id,
                u.length
            );
            // La cota total es la última fila, un solo texto.
            let bottom = dims.last().unwrap().0;
            let total: Vec<f64> = dims
                .iter()
                .filter(|d| (d.0 - bottom).abs() < 1e-9)
                .map(|d| d.2)
                .collect();
            assert_eq!(total.len(), 1, "{}", v.id);
            if v.units.len() == 1 {
                assert!((total[0] - u.length).abs() < 0.01, "{}", v.id);
            } else {
                assert!(total[0] >= u.length - 0.01, "{}", v.id);
            }
        }
    }

    #[test]
    fn articulated_vehicles_dimension_the_hitch_to_each_towed_axle() {
        let v = library::builtin()
            .into_iter()
            .find(|v| v.units.len() > 1)
            .expect("an articulated builtin");
        let all = stamp_entities(&v, None, AT, ID, 1.0);
        let dims = dimensions(&all);
        let towed = v.units[1].towed_from_hitch.unwrap();
        assert!(dims.iter().any(|d| (d.2 - towed).abs() < 0.01), "{dims:?}");
    }

    /// In a row of dimensions none starts before another ends, and none is
    /// zero: the logs of the LG5 start ahead of the jeep's axles, and its
    /// pole trailer has its own under its bunk.
    #[test]
    fn the_dimensions_of_a_row_do_not_overlap() {
        for v in library::builtin() {
            let rows = towed_dimensions(&layout(&v));
            for row in &rows {
                assert!(row.iter().all(|s| s.1 - s.0 > 0.005), "{}: {row:?}", v.id);
                let apart = row.windows(2).all(|w| w[0].1 <= w[1].0 + 1e-9);
                assert!(apart, "{}: {row:?}", v.id);
            }
            if v.id == "ca-bc-tracto-maderero" {
                let rounded: Vec<Vec<(f64, f64)>> = rows
                    .iter()
                    .map(|row| {
                        let cm = |x: f64| (x * 100.0).round() / 100.0;
                        row.iter().map(|s| (cm(s.0), cm(s.1))).collect()
                    })
                    .collect();
                assert_eq!(rounded, [vec![(6.68, 13.27)], vec![(10.02, 20.82)]]);
            }
        }
    }

    /// The tyres: the circles with no larger circle around the same centre.
    fn tyres(all: &[EntityType]) -> Vec<&codec::entities::Circle> {
        let all = circles(all);
        all.iter()
            .copied()
            .filter(|c| {
                !all.iter().any(|o| {
                    o.radius > c.radius
                        && (o.center.x - c.center.x).abs() < 1e-9
                        && (o.center.y - c.center.y).abs() < 1e-9
                })
            })
            .collect()
    }

    #[test]
    fn the_wheels_sit_under_the_axles() {
        for v in library::builtin() {
            let all = stamp_entities(&v, None, AT, ID, 1.0);
            let mut want: Vec<_> = layout(&v)
                .iter()
                .flat_map(|p| p.drawing_axles())
                .map(|x| AT.0 + x)
                .collect();
            let tyres = tyres(&all);
            let mut got: Vec<f64> = tyres.iter().map(|c| c.center.x).collect();
            got.sort_by(f64::total_cmp);
            want.sort_by(f64::total_cmp);
            assert_eq!(got.len(), want.len(), "{}", v.id);
            for (g, w) in got.iter().zip(&want) {
                assert!((g - w).abs() < 1e-9, "{}: {g} vs {w}", v.id);
            }
            // Every other circle (rim, hub) sits inside a tyre.
            for c in circles(&all) {
                assert!(
                    tyres.iter().any(|t| (t.center.x - c.center.x).abs() < 1e-9
                        && (t.center.y - c.center.y).abs() < 1e-9
                        && c.radius <= t.radius),
                    "{}: a circle off the wheels",
                    v.id
                );
            }
            let kind = v.silhouette_kind();
            let per_wheel = if kind == Silhouette::Auto { 2 } else { 3 };
            for t in &tyres {
                let on_it = circles(&all)
                    .iter()
                    .filter(|c| {
                        (c.center.x - t.center.x).abs() < 1e-9
                            && (c.center.y - t.center.y).abs() < 1e-9
                    })
                    .count();
                assert_eq!(on_it, per_wheel, "{} ({kind:?})", v.id);
                assert!(t.radius > 0.0, "{}: {}", v.id, t.radius);
            }
            // All tyres on one ground line, above the dimensions and the table.
            let ground = tyres[0].center.y - tyres[0].radius;
            for c in &tyres {
                assert!((c.center.y - c.radius - ground).abs() < 1e-9, "{}", v.id);
            }
            for t in texts(&all) {
                assert!(t.insertion_point.y < ground, "{}: {:?}", v.id, t.value);
            }
        }
    }

    /// Lowest y reached by `e` (a wheel's bottom, a text's insertion point),
    /// and its smallest x.
    fn low_corner(e: &EntityType) -> (f64, f64) {
        match e {
            EntityType::LwPolyline(p) => p.vertices.iter().fold((f64::MAX, f64::MAX), |c, v| {
                (c.0.min(v.location.x), c.1.min(v.location.y))
            }),
            EntityType::Circle(c) => (c.center.x - c.radius, c.center.y - c.radius),
            EntityType::Text(t) => {
                let at = t.alignment_point.unwrap_or(t.insertion_point);
                (t.insertion_point.x.min(at.x), t.insertion_point.y.min(at.y))
            }
            other => panic!("unexpected entity {other:?}"),
        }
    }

    #[test]
    fn the_picked_point_is_the_lower_left_corner_of_the_whole_stamp() {
        for scale in [1.0, 1000.0] {
            let at = (AT.0 * scale, AT.1 * scale);
            for v in library::builtin() {
                let all = stamp_entities(&v, Some(&FreeSteer::default()), AT, ID, scale);
                let (x, y) = all
                    .iter()
                    .map(low_corner)
                    .fold((f64::MAX, f64::MAX), |c, p| (c.0.min(p.0), c.1.min(p.1)));
                assert!(y >= at.1 - 1e-9, "{} at {scale}: {y} < {}", v.id, at.1);
                assert!(
                    y <= at.1 + TEXT_HEIGHT * scale,
                    "{} at {scale}: {y} hangs above {}",
                    v.id,
                    at.1
                );
                assert!((x - at.0).abs() < 1e-9, "{} at {scale}: {x}", v.id);
            }
        }
    }

    /// The table as written: each «Rótulo: valor» with its continuation
    /// lines (those indented right of the left edge of the stamp) joined back.
    fn table_lines(all: &[EntityType]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in texts(all) {
            if number(&t.value).is_some() {
                continue;
            }
            if t.insertion_point.x > AT.0 + 1e-9 {
                let last = out.last_mut().expect("a continuation follows a line");
                last.push(' ');
                last.push_str(&t.value);
            } else {
                out.push(t.value.clone());
            }
        }
        out
    }

    /// Characters a table line may take: 40, or what fits in the length of
    /// the silhouette at 0,6 × the text height each.
    fn line_limit(v: &Vehicle) -> usize {
        let mut front = 0.0;
        let mut overall: f64 = 0.0;
        for (i, u) in v.units.iter().enumerate() {
            if i > 0 {
                let prev = &v.units[i - 1];
                let hitch = front + prev.rear_axle.position + prev.hitch_from_rear_axle.unwrap();
                front = hitch - u.front_overhang;
            }
            overall = overall.max(front + u.length);
        }
        ((overall / (0.6 * TEXT_HEIGHT)).floor() as usize).max(40)
    }

    #[test]
    fn long_table_lines_wrap_within_the_stamp() {
        let char_width = 0.6 * TEXT_HEIGHT;
        for v in library::builtin() {
            let all = stamp_entities(&v, Some(&FreeSteer::default()), AT, ID, 1.0);
            let limit = line_limit(&v);
            for t in texts(&all) {
                if number(&t.value).is_some() {
                    continue;
                }
                let indent = ((t.insertion_point.x - AT.0) / char_width).round() as usize;
                let used = indent + t.value.chars().count();
                assert!(used <= limit, "{}: {used} > {limit}: {:?}", v.id, t.value);
            }
            let lines = table_lines(&all);
            let source = format!("Fuente: {}", v.sources[0].document);
            assert!(lines.contains(&source), "{}: {lines:?}", v.id);
            assert!(lines.contains(&format!("Nombre: {}", v.name)), "{lines:?}");
        }
    }

    #[test]
    fn continuation_lines_align_after_the_label() {
        let v = library::builtin()
            .into_iter()
            .find(|v| v.sources[0].document.len() > 100)
            .expect("a long source");
        let all = stamp_entities(&v, None, AT, ID, 1.0);
        let source: Vec<_> = texts(&all)
            .into_iter()
            .skip_while(|t| !t.value.starts_with("Fuente: "))
            .take_while(|t| t.value.starts_with("Fuente: ") || t.insertion_point.x > AT.0)
            .collect();
        assert!(source.len() > 1, "{:?}", values(&all));
        let indent = "Fuente: ".chars().count() as f64 * 0.6 * TEXT_HEIGHT;
        for pair in source.windows(2) {
            assert!(
                (pair[1].insertion_point.x - AT.0 - indent).abs() < 1e-9,
                "{:?}",
                pair[1].value
            );
            let pitch = pair[0].insertion_point.y - pair[1].insertion_point.y;
            assert!((pitch - TABLE_PITCH).abs() < 1e-9, "{pitch}");
        }
    }

    /// Whether the segment `a`–`b` passes through the open interior of the
    /// rectangle `(x0, y0, x1, y1)`, more than half a centimetre in: the mouth of
    /// the fifth wheel stands 3 mm over its plate, inside the floor of the box.
    fn crosses(a: (f64, f64), b: (f64, f64), r: (f64, f64, f64, f64)) -> bool {
        const E: f64 = 5e-3;
        let (x0, y0, x1, y1) = (r.0 + E, r.1 + E, r.2 - E, r.3 - E);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for (p, q) in [
            (-dx, a.0 - x0),
            (dx, x1 - a.0),
            (-dy, a.1 - y0),
            (dy, y1 - a.1),
        ] {
            if p == 0.0 {
                if q <= 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    lo = lo.max(t);
                } else {
                    hi = hi.min(t);
                }
            }
        }
        hi - lo > 1e-12
    }

    #[test]
    fn the_crosses_check_tells_inside_from_touching() {
        let r = (0.0, 0.0, 2.0, 1.0);
        assert!(crosses((-1.0, 0.5), (3.0, 0.5), r));
        assert!(crosses((1.0, -1.0), (1.0, 0.5), r));
        assert!(!crosses((-1.0, 0.0), (3.0, 0.0), r), "along an edge");
        assert!(!crosses((2.0, -1.0), (2.0, 2.0), r), "along an edge");
        assert!(!crosses((3.0, -1.0), (3.0, 2.0), r), "outside");
    }

    /// Los tramos (rectos, de vértice a vértice) de las polilíneas de la
    /// silueta de una ficha de `v`: sin las de la planta, que van al final.
    fn side_edges(all: &[EntityType], v: &Vehicle) -> Vec<((f64, f64), (f64, f64))> {
        let mut side = lines(all);
        side.truncate(side.len() - PlanView::aligned(v).len());
        let mut edges = Vec::new();
        for p in side {
            let pts: Vec<(f64, f64)> = p
                .vertices
                .iter()
                .map(|v| (v.location.x, v.location.y))
                .collect();
            edges.extend(pts.windows(2).map(|w| (w[0], w[1])));
            if p.is_closed {
                edges.push((*pts.last().unwrap(), pts[0]));
            }
        }
        edges
    }

    fn distance_to(p: (f64, f64), (a, b): ((f64, f64), (f64, f64))) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let d2 = (dx * dx + dy * dy).max(1e-18);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / d2).clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    /// Nada del tracto entra en la caja del semirremolque, en la ficha del
    /// conjunto: ninguna línea del tracto la cruza y ninguna rueda sube
    /// dentro de ella. La caja va del frente del semirremolque a su cola y, de
    /// alto, lo que mide su cara delantera (la línea vertical más larga de la
    /// ficha sobre ese frente). Las líneas del tracto son las de la ficha del
    /// tracto solo, puesta sobre el mismo suelo; dentro de la caja quedan las
    /// del semirremolque (sus marcos y costuras).
    #[test]
    fn no_tractor_line_crosses_the_semitrailer_box() {
        for id in ["aashto-wb-19", "dg2018-t2s1"] {
            let v = library::builtin()
                .into_iter()
                .find(|v| v.id == id)
                .expect(id);
            assert_eq!(v.silhouette_kind(), Silhouette::Semirremolque, "{id}");
            let alone = v.without_trailers().unwrap();
            let all = stamp_entities(&v, None, AT, ID, 1.0);
            let only = stamp_entities(&alone, None, AT, ID, 1.0);
            let ground = |all: &[EntityType]| {
                tyres(all)
                    .iter()
                    .map(|c| c.center.y - c.radius)
                    .fold(f64::MAX, f64::min)
            };
            let lift = ground(&all) - ground(&only);
            let edges = side_edges(&all, &v);
            let tractor: Vec<_> = side_edges(&only, &alone)
                .into_iter()
                .map(|(a, b)| ((a.0, a.1 + lift), (b.0, b.1 + lift)))
                .collect();
            let (t, s) = (&v.units[0], &v.units[1]);
            let front =
                AT.0 + t.rear_axle.position + t.hitch_from_rear_axle.unwrap() - s.front_overhang;
            let (bottom, top) = edges
                .iter()
                .filter(|(a, b)| (a.0 - front).abs() < 1e-6 && (b.0 - front).abs() < 1e-6)
                .map(|(a, b)| (a.1.min(b.1), a.1.max(b.1)))
                .max_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))
                .expect("la cara delantera de la caja");
            assert!(top - bottom > 2.0, "{id}: {bottom}..{top}");
            let r = (front, bottom, front + s.length, top);
            // Las líneas del tracto en la ficha del conjunto: las que caen
            // sobre una de la ficha del tracto solo.
            let mut from_tractor = 0;
            for &(a, b) in &edges {
                let on = tractor
                    .iter()
                    .any(|&e| distance_to(a, e) < 1e-3 && distance_to(b, e) < 1e-3);
                if on {
                    from_tractor += 1;
                    assert!(!crosses(a, b, r), "{id}: {a:?}-{b:?} crosses {r:?}");
                }
            }
            assert!(from_tractor > 50, "{id}: {from_tractor}");
            // Y el tracto solo, con todo lo que dibuja, queda fuera de ella.
            for &(a, b) in &tractor {
                assert!(!crosses(a, b, r), "{id}: {a:?}-{b:?} crosses {r:?}");
            }
            for c in circles(&all) {
                let (x, y) = (c.center.x, c.center.y);
                let inside = x > r.0 && x < r.2 && y + c.radius > r.1 + 1e-9;
                assert!(!inside, "{id}: wheel at {x} reaches into the trailer");
            }
        }
    }

    /// La ficha de cada vehículo lleva a lo más unos cientos de entidades: las
    /// más cargadas, la del tren modular de 34,50 m de la VGU, de cuatro
    /// unidades, y la del triple de Alberta, de seis, unas 500; la del carro de
    /// bomberos con escala, unas 390.
    #[test]
    fn every_stamp_stays_light() {
        let mut most = (0, String::new());
        for v in library::builtin() {
            let count = stamp_entities(&v, None, AT, ID, 1.0).len();
            if count > most.0 {
                most = (count, v.id.clone());
            }
        }
        eprintln!("la ficha con más entidades: {} ({})", most.0, most.1);
        assert!(most.0 <= 520, "{most:?}");
    }

    #[test]
    fn the_table_carries_the_vehicle_values() {
        let v = e12();
        let text = table_lines(&stamp_entities(&v, None, AT, ID, 1.0));
        assert!(text.contains(&format!("Nombre: {}", v.name)), "{text:?}");
        assert!(text.contains(&format!("Fuente: {}", v.sources[0].document)));
        assert!(text.contains(&"Ancho: 2,55 m".to_string()), "{text:?}");
        let angle =
            format!("Ángulo de dirección: {:.1}°", v.max_steer.to_degrees()).replace('.', ",");
        assert!(text.contains(&angle), "{text:?} want {angle}");
        let radius = format!("Radio mínimo: {:.2} m", v.min_front_axle_radius()).replace('.', ",");
        assert!(text.contains(&radius), "{text:?} want {radius}");
        let track = format!("Trocha: {:.2} m", v.units[0].rear_axle.track).replace('.', ",");
        assert!(text.contains(&track), "{text:?} want {track}");
        // Sin conducción libre no hay datos de velocidad.
        assert!(text.iter().all(|t| !t.starts_with("Velocidad")));
    }

    /// En inglés, la ficha que se dibuja lleva rótulos ingleses y punto
    /// decimal; la fuente es la de los datos, sin traducir.
    #[test]
    fn in_english_the_table_has_english_labels_and_decimal_points() {
        use crate::i18n::{speaking, Language};
        let v = e12();
        let set = FreeSteer {
            speed_kmh: 32.5,
            superelevation: 0.04,
            friction: Some(0.15),
            ..FreeSteer::default()
        };
        let text = speaking(Language::English, || {
            table_lines(&stamp_entities(&v, Some(&set), AT, ID, 1.0))
        });
        for line in [
            "Width: 2.55 m".to_string(),
            "Speed: 32.5 km/h".to_string(),
            "Lock-to-lock time: 6.00 s".to_string(),
            "Superelevation: 4.0 %".to_string(),
            "Friction: 0.15".to_string(),
            format!("Source: {}", v.sources[0].document),
        ] {
            assert!(text.contains(&line), "{line}: {text:?}");
        }
        assert!(text.iter().any(|t| t.starts_with("Name: ")), "{text:?}");
        assert!(text.iter().all(|t| !t.starts_with("Ancho")), "{text:?}");
    }

    /// Con la fricción de la tabla, la ficha nombra una norma que no sea la
    /// del MOP, la de siempre, que no se rotula (como un peralte de 0 %).
    #[test]
    fn the_sheet_names_a_friction_table_other_than_mop() {
        use crate::i18n::{speaking, Language};
        use steerline_engine::side_friction::Standard;
        let v = e12();
        let lines = |set: &FreeSteer| values(&stamp_entities(&v, Some(set), AT, ID, 1.0));
        let aashto = FreeSteer {
            standard: Standard::Aashto,
            ..FreeSteer::default()
        };
        assert!(lines(&aashto).contains(&"Fricción: según la tabla AASHTO".to_string()));
        let english = speaking(Language::English, || {
            table_lines(&stamp_entities(&v, Some(&aashto), AT, ID, 1.0))
        });
        assert!(
            english.contains(&"Friction: from the AASHTO table".to_string()),
            "{english:?}"
        );
        let spain = FreeSteer {
            standard: Standard::Es31Ic,
            ..FreeSteer::default()
        };
        assert!(lines(&spain).contains(&"Fricción: según la tabla 3.1-IC".to_string()));
        // Una fricción fijada no mira la tabla: se rotula su valor.
        let fixed = FreeSteer {
            friction: Some(0.15),
            ..aashto
        };
        let text = lines(&fixed);
        assert!(text.contains(&"Fricción: 0,15".to_string()), "{text:?}");
        assert!(
            !text.iter().any(|t| t.contains("según la tabla")),
            "{text:?}"
        );
        // El MOP no se rotula.
        let text = lines(&FreeSteer::default());
        assert!(text.iter().all(|t| !t.starts_with("Fricción")), "{text:?}");
    }

    #[test]
    fn free_settings_appear_when_driven_free() {
        let v = e12();
        let plain = FreeSteer::default();
        let text = values(&stamp_entities(&v, Some(&plain), AT, ID, 1.0));
        assert!(text.contains(&"Velocidad: 5 km/h".to_string()), "{text:?}");
        assert!(text.contains(&"Tiempo de tope a tope: 6,00 s".to_string()));
        assert!(text.iter().all(|t| !t.starts_with("Peralte")));
        assert!(text.iter().all(|t| !t.starts_with("Fricción")));
        let set = FreeSteer {
            speed_kmh: 32.5,
            superelevation: 0.04,
            friction: Some(0.15),
            ..FreeSteer::default()
        };
        let text = values(&stamp_entities(&v, Some(&set), AT, ID, 1.0));
        assert!(
            text.contains(&"Velocidad: 32,5 km/h".to_string()),
            "{text:?}"
        );
        assert!(text.contains(&"Peralte: 4,0 %".to_string()), "{text:?}");
        assert!(text.contains(&"Fricción: 0,15".to_string()), "{text:?}");
    }

    #[test]
    fn the_table_shows_the_simulation_settings_or_else_the_last_old_free_click() {
        use steerline_engine::path::{Click, Pose};
        let old = FreeSteer {
            speed_kmh: 12.0,
            ..FreeSteer::default()
        };
        let mut t = Trajectory {
            id: ID.into(),
            version: crate::store::FORMAT_VERSION,
            vehicle: e12(),
            meters_per_unit: 1.0,
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            clicks: vec![Click { x: 20.0, y: 0.0 }, Click { x: 40.0, y: 5.0 }],
            steering: vec![Steering::Free(old), Steering::Geometric { radius: None }],
            nodes: Vec::new(),
            frame_every: 5.0,
            entities: Vec::new(),
            stamp: None,
            template: None,
            simulation: None,
            simulation_options: steerline_engine::simulation::SimulationOptions::default(),
            profile: None,
            initial_units: Vec::new(),
            trails: Vec::new(),
            model_3d: false,
            uncoupled_at: None,
            clearance: None,
        };
        let lines = |t: &Trajectory| {
            values(&stamp_entities(
                &t.vehicle,
                stamp_settings(t).as_ref(),
                AT,
                ID,
                1.0,
            ))
        };
        // Un dibujo antiguo: la velocidad de su último clic libre, como antes.
        assert_eq!(stamp_settings(&t), Some(old));
        assert!(lines(&t).contains(&"Velocidad: 12 km/h".to_string()));
        // Con simulación: sus ajustes.
        let simulated = FreeSteer {
            speed_kmh: 30.0,
            lock_to_lock_s: 4.5,
            superelevation: 0.02,
            ..FreeSteer::default()
        };
        t.simulation = Some(simulated);
        let text = lines(&t);
        assert!(text.contains(&"Velocidad: 30 km/h".to_string()), "{text:?}");
        assert!(text.contains(&"Tiempo de tope a tope: 4,50 s".to_string()));
        assert!(text.contains(&"Peralte: 2,0 %".to_string()), "{text:?}");
        // Solo clics geométricos y sin simulación: sin datos de velocidad.
        t.simulation = None;
        t.steering = vec![Steering::Geometric { radius: None }; 2];
        assert_eq!(stamp_settings(&t), None);
        assert!(lines(&t).iter().all(|l| !l.starts_with("Velocidad")));
    }

    #[test]
    fn every_kind_draws() {
        let mut vehicles = library::builtin();
        // Un vehículo sin campo de silueta, para la que se deduce.
        let mut deduced = e12();
        deduced.silhouette = None;
        vehicles.push(deduced);
        for kind in [
            Silhouette::Auto,
            Silhouette::Bus,
            Silhouette::Camion,
            Silhouette::Semirremolque,
            Silhouette::BusArticulado,
        ] {
            for source in [e12(), articulated()] {
                let mut v = source;
                v.silhouette = Some(kind);
                vehicles.push(v);
            }
        }
        for v in &vehicles {
            let all = stamp_entities(v, Some(&FreeSteer::default()), AT, ID, 1.0);
            assert!(!all.is_empty(), "{}", v.id);
            for e in &all {
                let common = match e {
                    EntityType::LwPolyline(p) => &p.common,
                    EntityType::Text(t) => &t.common,
                    EntityType::Circle(c) => &c.common,
                    other => panic!("unexpected entity {other:?}"),
                };
                assert_eq!(common.layer, LAYER_STAMP, "{}", v.id);
                assert!(common.extended_data.get_record(XDATA_APP).is_some());
            }
        }
    }

    #[test]
    fn a_very_short_towed_unit_draws_without_panicking() {
        let mut v = articulated();
        let u = &mut v.units[1];
        u.length = 0.8;
        u.front_overhang = 0.2;
        u.rear_overhang = 0.4;
        u.rear_axle.position = 0.4;
        u.towed_from_hitch = Some(0.6);
        for kind in [
            Silhouette::Semirremolque,
            Silhouette::Auto,
            Silhouette::Bus,
            Silhouette::Camion,
            Silhouette::BusArticulado,
        ] {
            v.silhouette = Some(kind);
            let all = stamp_entities(&v, Some(&FreeSteer::default()), AT, ID, 1.0);
            assert!(!all.is_empty(), "{kind:?}");
        }
    }

    fn articulated() -> Vehicle {
        library::builtin()
            .into_iter()
            .find(|v| v.units.len() > 1)
            .expect("an articulated builtin")
    }

    #[test]
    fn millimetre_drawings_scale_the_stamp() {
        let v = e12();
        let all = stamp_entities(&v, None, AT, ID, 1000.0);
        // La silueta: los primeros trazos, uno por trazo de la vista lateral,
        // que va del frente a la cola del bus.
        let view = side_view(&v);
        let side = &all[..view.strokes.len()];
        let xs: Vec<f64> = side
            .iter()
            .flat_map(|e| match e {
                EntityType::LwPolyline(p) => p.vertices.iter().map(|v| v.location.x).collect(),
                EntityType::Circle(c) => vec![c.center.x - c.radius, c.center.x + c.radius],
                other => panic!("unexpected entity {other:?}"),
            })
            .collect();
        let (left, right) = (
            xs.iter().cloned().fold(f64::MAX, f64::min),
            xs.iter().cloned().fold(f64::MIN, f64::max),
        );
        assert!((left - AT.0 * 1000.0).abs() < 1.0, "{left}");
        assert!(
            (right - left - v.units[0].length * 1000.0).abs() < 1.0,
            "{}",
            right - left
        );
        let top = side
            .iter()
            .flat_map(|e| match e {
                EntityType::LwPolyline(p) => p.vertices.iter().map(|v| v.location.y).collect(),
                EntityType::Circle(c) => vec![c.center.y + c.radius],
                _ => Vec::new(),
            })
            .fold(f64::MIN, f64::max);

        let polylines = lines(&all);
        let plan_outline = polylines[polylines.len() - PlanView::aligned(&v).len()];
        let mut min = (f64::INFINITY, f64::INFINITY);
        let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &plan_outline.vertices {
            min = (min.0.min(p.location.x), min.1.min(p.location.y));
            max = (max.0.max(p.location.x), max.1.max(p.location.y));
        }
        assert!((min.0 - AT.0 * 1000.0).abs() < 1e-6);
        assert!((max.0 - min.0 - v.units[0].length * 1000.0).abs() < 1e-6);
        assert!((max.1 - min.1 - v.units[0].width * 1000.0).abs() < 1e-6);
        assert!(min.1 > top);
        for t in texts(&all) {
            assert!((t.height - 0.5 * 1000.0).abs() < 1e-9);
        }
    }

    /// La ficha del tracto solo lleva su nombre derivado y la planta de su
    /// unidad delantera, la del vehículo de la biblioteca.
    #[test]
    fn the_stamp_of_an_uncoupled_vehicle_names_it_and_draws_its_lead_unit() {
        let full = library::builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-12")
            .unwrap();
        let alone = full.without_trailers().unwrap();
        let all = stamp_entities(&alone, None, AT, ID, 1.0);
        let name = format!("Nombre: {}", alone.name);
        assert!(name.ends_with(" (sin remolque)"), "{name}");
        let text = table_lines(&all);
        assert!(text.contains(&name), "{text:?}");
        // One height, the tractor's, as for a rigid vehicle.
        let height = format!(
            "Altura: {}",
            crate::units::height_text(full.units[0].height.as_ref().unwrap())
        );
        assert!(text.contains(&height), "{text:?}");
        assert!(
            !text.iter().any(|l| l.starts_with("Altura unidad")),
            "{text:?}"
        );
        let plan = PlanView::aligned(&alone);
        let polylines = lines(&all);
        let drawn = &polylines[polylines.len() - plan.len()..];
        let span = |xs: &mut dyn Iterator<Item = f64>| {
            let (lo, hi) = xs.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            });
            hi - lo
        };
        let length = span(
            &mut drawn
                .iter()
                .flat_map(|p| p.vertices.iter().map(|v| v.location.x)),
        );
        assert!((length - alone.units[0].length).abs() < 1e-6, "{length}");
    }

    #[test]
    fn texts_use_decimal_commas_and_single_spaces() {
        for v in library::builtin() {
            let all = stamp_entities(&v, Some(&FreeSteer::default()), AT, ID, 1.0);
            for t in texts(&all) {
                assert!(!t.value.contains("  "), "{:?}", t.value);
                // «3.1-IC», la norma española que cierra el nombre de sus
                // vehículos, «RDM 1.3», la keniana, que puede quedar partida
                // entre dos líneas, y «LINER 2.0», la versión en el título de
                // las fichas de Wrightbus («ULTROLINER 2.0», «ELECTROLINER
                // 2.0»), llevan un punto que no es decimal. También la clave de la
                // norma ucraniana, «V.2.3-555».
                let decimal_point = t
                    .value
                    .replace("3.1-IC", "")
                    .replace("V.2.3-", "")
                    .replace("1.3)", "")
                    .replace("1.3, 2025)", "")
                    .replace("LINER 2.0", "")
                    .as_bytes()
                    .windows(3)
                    .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit());
                assert!(!decimal_point, "{:?}", t.value);
            }
        }
    }

    /// Las letras con diacríticos de los alfabetos de los idiomas de la
    /// interfaz, en minúscula: castellano, francés, alemán, italiano,
    /// portugués, polaco y finlandés (el inglés no tiene; el finlandés, sin la
    /// «š» ni la «ž», que solo trae en préstamos). Es una lista fija, no las
    /// letras que traigan los catálogos: así un nombre traducido con una letra
    /// ajena, como la «ō» de una transcripción con macrones, no se permite a
    /// sí mismo. Un idioma nuevo suma su alfabeto.
    const INTERFACE_ALPHABETS: [&str; 7] = [
        "áéíñóúü",          // castellano
        "àâæçèéêëîïôœùûüÿ", // francés
        "äöüß",             // alemán
        "àèéìíîòóùú",       // italiano
        "àáâãçéêíóôõú",     // portugués
        "ąćęłńóśźż",        // polaco
        "äåö",              // finlandés
    ];

    fn interface_letters() -> std::collections::BTreeSet<char> {
        INTERFACE_ALPHABETS.iter().flat_map(|a| a.chars()).collect()
    }

    /// Si un carácter se dibuja con las fuentes de dibujo: el latín básico,
    /// las letras con diacríticos de los alfabetos de la interfaz (`letters`),
    /// los ordinales «ª» y «º» y la puntuación común. Esas fuentes pueden no
    /// tener los glifos CJK, que se verían como cuadros, ni letras ajenas a
    /// esos alfabetos, como la «ō» de una transcripción con macrones
    /// (AGENTS.md, «Vehicle data», «Sources»).
    fn latin(c: char, letters: &std::collections::BTreeSet<char>) -> bool {
        if c.is_alphabetic() && !c.is_ascii() && !matches!(c, 'ª' | 'º') {
            return c.to_lowercase().all(|l| letters.contains(&l));
        }
        matches!(
            c,
            ' '..='~'
                | '\u{a0}'..='\u{24f}'
                | '\u{1e00}'..='\u{1eff}'
                | '\u{2000}'..='\u{200a}'
                | '\u{2010}'..='\u{2027}'
                | '\u{202f}'
                | '\u{2030}'..='\u{203a}'
        )
    }

    /// La lista es fija: deja pasar las letras de los alfabetos de la
    /// interfaz que ningún catálogo usa todavía, como la «ë» de «Citroën», y
    /// rechaza las demás, aunque un catálogo las escriba. Una mayúscula pasa
    /// por su minúscula, como la «Ã» y la «Õ» del portugués, la «Ł» del polaco
    /// y la «Å» del finlandés.
    #[test]
    fn drawn_letters_are_those_of_the_interface_alphabets() {
        let letters = interface_letters();
        for c in [
            'ë', 'Œ', 'ß', 'Ñ', 'ì', 'ã', 'Ã', 'õ', 'Õ', 'ą', 'ć', 'ę', 'ł', 'Ł', 'ń', 'ś', 'ź',
            'ż', 'Ż', 'å', 'Å',
        ] {
            assert!(latin(c, &letters), "{c}");
        }
        for c in ['ō', 'š', 'α', 'あ', '가'] {
            assert!(!latin(c, &letters), "{c}");
        }
    }

    /// Ningún texto que se dibuja de un vehículo de la biblioteca lleva letras
    /// fuera de la escritura latina, ni letras con diacríticos ajenas a los
    /// alfabetos de la interfaz, en ningún idioma: los textos de la ficha (su
    /// nombre, su primera fuente, la tabla de fricción de cada norma y las
    /// cotas), los nombres cortos de las normas, la línea de fricción del
    /// perfil y la distancia menor de los choques, que con lo que se mete lleva un
    /// signo menos. Un idioma que no se escribe con letras latinas dibuja en
    /// inglés (`i18n::drawing`). En los que sí, la interfaz tampoco las lleva
    /// en la categoría de cada vehículo ni en el nombre de cada norma.
    #[test]
    fn drawn_texts_use_latin_script() {
        use crate::i18n::{drawing, speaking, Language};
        use steerline_engine::side_friction::Standard;
        let vehicles = library::builtin();
        let letters = interface_letters();
        for language in Language::ALL {
            let tag = language.tag();
            let latin_interface = language.drawing() == language;
            let failures: Vec<String> = speaking(language, || {
                let mut drawn = Vec::new();
                for (k, v) in vehicles.iter().enumerate() {
                    let free = FreeSteer {
                        standard: Standard::ALL[k % Standard::ALL.len()],
                        ..FreeSteer::default()
                    };
                    for text in values(&stamp_entities(v, Some(&free), AT, ID, 1.0)) {
                        drawn.push((v.id.clone(), text));
                    }
                    if latin_interface {
                        let category = crate::select_dialog::vehicle_category(v).label();
                        drawn.push((v.id.clone(), category));
                    }
                }
                for standard in Standard::ALL {
                    let id = standard.id().to_string();
                    if latin_interface {
                        drawn.push((id.clone(), crate::standard::option_name(standard)));
                    }
                    let short = drawing(|| crate::standard::short_name(standard));
                    drawn.push((
                        id.clone(),
                        drawing(|| {
                            tr!(
                                "profile",
                                "table-friction-from-table",
                                standard = short.as_str()
                            )
                        }),
                    ));
                    drawn.push((id, short));
                }
                for metres in [0.334, -0.078] {
                    let text = crate::clearance::distance_text(metres);
                    drawn.push((metres.to_string(), text));
                }
                drawn
                    .into_iter()
                    .filter(|(_, text)| !text.chars().all(|c| latin(c, &letters)))
                    .map(|(id, text)| format!("{tag} {id}: «{text}»"))
                    .collect()
            });
            assert!(failures.is_empty(), "{}", failures.join("\n"));
        }
    }

    /// En chino, japonés y coreano, la ficha se dibuja como en inglés: sus
    /// textos y sus números, el nombre del vehículo y la fricción incluidos.
    /// El portugués, el polaco y el finlandés, que se escriben con letras
    /// latinas, la dibujan en su idioma.
    #[test]
    fn a_language_not_written_in_latin_script_draws_the_stamp_in_english() {
        use crate::i18n::{speaking, Language};
        use steerline_engine::side_friction::Standard;
        let free = FreeSteer {
            standard: Standard::ALL[Standard::ALL.len() - 1],
            superelevation: 0.04,
            ..FreeSteer::default()
        };
        let vehicles: Vec<Vehicle> = library::builtin()
            .into_iter()
            .filter(|v| {
                ["yutong-e12", "aashto-wb-19", "ficha-motoniveladora-cat-140"]
                    .contains(&v.id.as_str())
                    || v.id.starts_with("jp-kozorei-")
                    || v.id.starts_with("kr-gujo-")
            })
            .collect();
        assert!(vehicles.len() > 3);
        let drawn = |language| {
            speaking(language, || {
                vehicles
                    .iter()
                    .map(|v| values(&stamp_entities(v, Some(&free), AT, ID, 1.0)))
                    .collect::<Vec<_>>()
            })
        };
        let english = drawn(Language::English);
        assert!(
            english[0].iter().any(|t| t.starts_with("Name: ")),
            "{:?}",
            english[0]
        );
        for language in [Language::Chinese, Language::Japanese, Language::Korean] {
            assert_eq!(drawn(language), english, "{language:?}");
        }
        for (language, name) in [
            (Language::Portuguese, "Nome: "),
            (Language::Polish, "Nazwa: "),
            (Language::Finnish, "Nimi: "),
        ] {
            let own = drawn(language);
            assert!(
                own[0].iter().any(|t| t.starts_with(name)),
                "{language:?}: {:?}",
                own[0]
            );
        }
    }

    /// La ficha que se dibuja de la motoniveladora lleva el tope de sus
    /// ruedas, cómo gira y el tope de su articulación, en los dos idiomas.
    #[test]
    fn the_grader_table_lists_its_wheel_steer_and_its_articulation() {
        use crate::i18n::{speaking, Language};
        let grader = steerline_engine::library::builtin()
            .into_iter()
            .find(|v| v.id == "ficha-motoniveladora-cat-140")
            .unwrap();
        let text = table_lines(&stamp_entities(&grader, None, AT, ID, 1.0));
        for line in [
            "Ángulo de dirección: 40,9°",
            "Dirección: delantera y articulación",
            "Articulación máxima: 20,0°",
            "Radio mínimo: 6,66 m",
        ] {
            assert!(text.iter().any(|t| t == line), "{line}: {text:?}");
        }
        let text = speaking(Language::English, || {
            table_lines(&stamp_entities(&grader, None, AT, ID, 1.0))
        });
        for line in [
            "Steering angle: 40.9°",
            "Steering: front and articulation",
            "Maximum articulation: 20.0°",
        ] {
            assert!(text.iter().any(|t| t == line), "{line}: {text:?}");
        }
    }
}
