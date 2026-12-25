//! Plantilla de giro estándar: un recto de entrada de un largo del vehículo,
//! un giro en arco del ángulo, el lado y el radio elegidos, y un recto de
//! salida de dos largos. Aquí solo están sus clics, todos en modo Arco.

use crate::draw::{tag, LAYER_TEMPLATE};
use crate::units::decimal;
use codec::entities::{LwPolyline, LwVertex, Text, TextHorizontalAlignment, TextVerticalAlignment};
use codec::types::{Color, Vector2, Vector3};
use codec::EntityType;
use serde::{Deserialize, Serialize};
use steerline_engine::kinematics::Frame;
use steerline_engine::path::{Click, Pose};
use steerline_engine::sweep::{unit_outline, Sweep};
use steerline_engine::Vehicle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// +1 a la izquierda, −1 a la derecha.
    fn sign(self) -> f64 {
        match self {
            Side::Left => 1.0,
            Side::Right => -1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub angle_deg: u16,
    pub side: Side,
    /// Radio del centro del eje delantero; si falta, el mínimo del vehículo.
    pub radius: Option<f64>,
    /// Largo del recto de entrada (m); si falta, un largo del vehículo.
    #[serde(default)]
    pub entry: Option<f64>,
    /// Largo del recto de salida (m); si falta, dos largos del vehículo.
    #[serde(default)]
    pub exit: Option<f64>,
    /// Si se dibujan los rótulos. Los registros anteriores siempre los llevan.
    #[serde(default = "labelled")]
    pub labels: bool,
    /// Giro en esquina (`STLN CORNER`): además de los radios, rotula el
    /// ángulo, el radio del eje delantero, la rueda trasera interior y los
    /// largos de entrada y de salida.
    #[serde(default)]
    pub corner: bool,
}

fn labelled() -> bool {
    true
}

impl Template {
    /// Por qué una plantilla guardada no se puede usar, si no se puede: un
    /// ángulo fuera de 1 a 180° (de 3 a 180° en una esquina), un radio que no
    /// es un número positivo o un largo de entrada o de salida que no es un
    /// número mayor o igual que 0.
    pub fn problem(&self) -> Option<String> {
        let low = if self.corner {
            crate::template_command::MIN_CORNER_ANGLE
        } else {
            1.0
        };
        let length_ok = |l: Option<f64>| l.is_none_or(|l| l.is_finite() && l >= 0.0);
        if !(low..=180.0).contains(&f64::from(self.angle_deg)) {
            Some(tr!(
                "template",
                "bad-angle",
                angle = self.angle_deg,
                low = crate::i18n::shortest(low)
            ))
        } else if self.radius.is_some_and(|r| !(r.is_finite() && r > 0.0)) {
            Some(tr!("template", "bad-radius"))
        } else if !(length_ok(self.entry) && length_ok(self.exit)) {
            Some(tr!("template", "bad-length"))
        } else {
            None
        }
    }
}

impl Default for Template {
    /// Una plantilla estándar: 90° a la derecha, radio mínimo, sin rótulos
    /// de esquina.
    fn default() -> Template {
        Template {
            angle_deg: 90,
            side: Side::Right,
            radius: None,
            entry: None,
            exit: None,
            labels: true,
            corner: false,
        }
    }
}

/// Holgura de `s` al elegir los `Frame` de un tramo, en metros.
const S_EPS: f64 = 1e-6;

/// Un clic de arco no puede estar a 90° o más del rumbo: un giro de más de
/// 90° se parte en dos arcos iguales.
const MAX_ARC_CLICK_DEG: u16 = 90;

/// Largo del vehículo de punta a punta, con sus unidades alineadas como se
/// dibujan en la ficha (la misma cota total).
pub fn vehicle_length(vehicle: &Vehicle) -> f64 {
    crate::stamp::straight_length(vehicle)
}

/// Radio del giro: el pedido, nunca menor que el mínimo del vehículo.
fn radius_of(vehicle: &Vehicle, t: &Template) -> f64 {
    let min = vehicle.min_front_axle_radius();
    t.radius.map_or(min, |r| r.max(min))
}

/// Largo del recto de entrada: el pedido o un largo del vehículo.
pub fn entry_length(vehicle: &Vehicle, t: &Template) -> f64 {
    t.entry.unwrap_or_else(|| vehicle_length(vehicle))
}

/// Largo del recto de salida: el pedido o dos largos del vehículo.
pub fn exit_length(vehicle: &Vehicle, t: &Template) -> f64 {
    t.exit.unwrap_or_else(|| 2.0 * vehicle_length(vehicle))
}

/// Centro del giro del eje delantero: a un radio, hacia el lado del giro, del
/// fin del recto de entrada.
pub fn template_center(vehicle: &Vehicle, start: Pose, t: &Template) -> (f64, f64) {
    let l = entry_length(vehicle, t);
    let r = radius_of(vehicle, t);
    let (sin, cos) = start.heading.sin_cos();
    let s = t.side.sign();
    (
        start.x + l * cos - s * r * sin,
        start.y + l * sin + s * r * cos,
    )
}

/// Los clics de la plantilla desde `start` (centro del eje delantero, con el
/// rumbo de entrada): fin del recto de entrada, uno o dos fines de arco y fin
/// del recto de salida.
pub fn template_clicks(vehicle: &Vehicle, start: Pose, t: &Template) -> Vec<Click> {
    let l = entry_length(vehicle, t);
    let out = exit_length(vehicle, t);
    let r = radius_of(vehicle, t);
    let s = t.side.sign();
    let (sin, cos) = start.heading.sin_cos();
    let (cx, cy) = template_center(vehicle, start, t);

    let pieces: u16 = if t.angle_deg > MAX_ARC_CLICK_DEG {
        2
    } else {
        1
    };
    let total = f64::from(t.angle_deg).to_radians();
    let mut clicks = vec![Click {
        x: start.x + l * cos,
        y: start.y + l * sin,
    }];
    for k in 1..=pieces {
        let heading = start.heading + s * total * f64::from(k) / f64::from(pieces);
        clicks.push(Click {
            x: cx + s * r * heading.sin(),
            y: cy - s * r * heading.cos(),
        });
    }
    let heading = start.heading + s * total;
    let last = clicks[clicks.len() - 1];
    clicks.push(Click {
        x: last.x + out * heading.cos(),
        y: last.y + out * heading.sin(),
    });
    clicks
}

/// Alto del texto de los rótulos, en metros.
const TEXT_HEIGHT: f64 = 0.5;
/// Medio brazo de la cruz del centro, en metros.
const CROSS_ARM: f64 = 0.5;
/// Del borde exterior de la huella al comienzo de un rótulo exterior, en
/// metros.
const OUTER_GAP: f64 = 0.3;
/// Del fin del rótulo interior a su punto, hacia el centro, en metros.
const INNER_GAP: f64 = 0.2;

/// Distancia al centro del cruce más lejano de la semirrecta que va del
/// centro por `toward` con los anillos de la huella; 0 si no cruza ninguno.
fn farthest_edge(rings: &[Vec<(f64, f64)>], centre: (f64, f64), toward: (f64, f64)) -> f64 {
    let (dx, dy) = (toward.0 - centre.0, toward.1 - centre.1);
    let length = dx.hypot(dy);
    if length == 0.0 {
        return 0.0;
    }
    let (ux, uy) = (dx / length, dy / length);
    let mut far: f64 = 0.0;
    for ring in rings {
        for (k, &a) in ring.iter().enumerate() {
            let b = ring[(k + 1) % ring.len()];
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let det = ex * uy - ey * ux;
            if det.abs() < 1e-12 {
                continue;
            }
            let (ax, ay) = (a.0 - centre.0, a.1 - centre.1);
            // centre + t·u = a + w·e
            let t = (ex * ay - ey * ax) / det;
            let w = (ux * ay - uy * ax) / det;
            if t > 0.0 && (0.0..=1.0).contains(&w) {
                far = far.max(t);
            }
        }
    }
    far
}

/// Un radio medido: su valor y el punto de la huella que lo alcanza.
#[derive(Clone, Copy)]
struct Reach {
    radius: f64,
    point: (f64, f64),
}

/// Guarda en `best` el punto si queda más lejos (`larger`) o más cerca del
/// centro que el que había.
fn keep(best: &mut Option<Reach>, point: (f64, f64), centre: (f64, f64), larger: bool) {
    let radius = (point.0 - centre.0).hypot(point.1 - centre.1);
    let better = best.is_none_or(|b| {
        if larger {
            radius > b.radius
        } else {
            radius < b.radius
        }
    });
    if better {
        *best = Some(Reach { radius, point });
    }
}

/// El punto del contorno `outline` (un polígono cerrado) más cercano a
/// `centre`, que casi nunca es un vértice; `centre` mismo si queda dentro.
fn closest(outline: &[(f64, f64)], centre: (f64, f64)) -> (f64, f64) {
    let mut inside = false;
    let mut best = (f64::INFINITY, centre);
    for (k, &a) in outline.iter().enumerate() {
        let b = outline[(k + 1) % outline.len()];
        if (a.1 > centre.1) != (b.1 > centre.1)
            && centre.0 < a.0 + (centre.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
        {
            inside = !inside;
        }
        let (ex, ey) = (b.0 - a.0, b.1 - a.1);
        let along = ((centre.0 - a.0) * ex + (centre.1 - a.1) * ey) / (ex * ex + ey * ey);
        let along = along.clamp(0.0, 1.0);
        let p = (a.0 + along * ex, a.1 + along * ey);
        let distance = (p.0 - centre.0).hypot(p.1 - centre.1);
        if distance < best.0 {
            best = (distance, p);
        }
    }
    if inside {
        centre
    } else {
        best.1
    }
}

/// Cruz de ±0,5 m en el centro del giro y tres rótulos, cada uno con una línea
/// desde el centro hasta el punto de la huella que mide, en la capa
/// `STEERLINE-PLANTILLA` con la XDATA de `trajectory_id`. `frames` son los de
/// la simulación de `sweep` (una traza de rueda por cada uno). Los radios se
/// miden desde el fin del recto de entrada, no antes:
///
/// - rueda exterior: el borde exterior de la rueda delantera del lado de
///   afuera, en lo más cerrado del arco (su radio de giro);
/// - carrocería exterior: el contorno de la primera unidad, en el arco y
///   pasado el inicio del giro (el recto de entrada y la cola que aún no ha
///   entrado quedan más lejos del centro que el giro mismo);
/// - interior: contornos de todas las unidades y trazas de todas las ruedas,
///   hasta el final de la salida, donde un semirremolque se cierra más. Si una
///   unidad pasa sobre el centro, la huella lo cubre y no hay tal radio.
///
/// Todo en metros; el dibujo, × `scale`. Sin huella, no devuelve nada. Sus
/// textos, en el idioma de lo que se dibuja (`i18n::drawing`).
pub fn template_labels(
    vehicle: &Vehicle,
    t: &Template,
    centre: (f64, f64),
    sweep: &Sweep,
    frames: &[Frame],
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    crate::i18n::drawing(|| labels(vehicle, t, centre, sweep, frames, trajectory_id, scale))
}

/// `template_labels` en el idioma de Steerline.
fn labels(
    vehicle: &Vehicle,
    t: &Template,
    centre: (f64, f64),
    sweep: &Sweep,
    frames: &[Frame],
    trajectory_id: &str,
    scale: f64,
) -> Vec<EntityType> {
    if !t.labels {
        return Vec::new();
    }
    let entry_end = entry_length(vehicle, t);
    let arc_end = entry_end + radius_of(vehicle, t) * f64::from(t.angle_deg).to_radians();
    // Un poco de holgura: el muestreo no cae justo en los extremos.
    let (from_s, arc_end) = (entry_end - S_EPS, arc_end + S_EPS);

    // Radio de entrada y sentido del giro: dicen si un punto ya pasó el
    // inicio del giro.
    let Some(first) = frames.iter().find(|f| f.s >= from_s) else {
        return Vec::new();
    };
    let side = t.side.sign();
    let (sin, cos) = first.units[0].heading.sin_cos();
    let entry = (side * sin, -side * cos);
    let in_turn = |p: (f64, f64)| {
        let v = (p.0 - centre.0, p.1 - centre.1);
        let angle = (side * (entry.0 * v.1 - entry.1 * v.0)).atan2(entry.0 * v.0 + entry.1 * v.1);
        (0.0..std::f64::consts::PI).contains(&angle)
    };

    // Las dos primeras trazas son las ruedas delanteras, izquierda y
    // derecha: la exterior es la izquierda en un giro a la derecha.
    let outer_wheel = match t.side {
        Side::Right => 0,
        Side::Left => 1,
    };
    // Las dos últimas trazas son las del último eje: la rueda trasera
    // interior es la del lado del centro.
    let from_end = match t.side {
        Side::Left => 2,
        Side::Right => 1,
    };
    let (mut wheel, mut body, mut inner, mut rear) = (None, None, None, None);
    for (i, f) in frames.iter().enumerate() {
        if f.s < from_s {
            continue;
        }
        // El último eje es el de las trazas que llegan a este cuadro: después
        // del punto de desenganche, las de los remolques ya terminaron y es
        // el del tractor solo.
        let rear_inner = sweep
            .wheels
            .iter()
            .take_while(|w| w.len() > i)
            .count()
            .saturating_sub(from_end);
        let in_arc = f.s <= arc_end;
        for (k, (unit, pose)) in vehicle.units.iter().zip(&f.units).enumerate() {
            let outline = unit_outline(unit, pose);
            keep(&mut inner, closest(&outline, centre), centre, false);
            for p in outline {
                if in_arc && k == 0 && in_turn(p) {
                    keep(&mut body, p, centre, true);
                }
            }
        }
        for (k, trace) in sweep.wheels.iter().enumerate() {
            let Some(&p) = trace.get(i) else { continue };
            keep(&mut inner, p, centre, false);
            if k == rear_inner {
                keep(&mut rear, p, centre, false);
            }
            // El radio de giro de la rueda exterior: su traza en lo más
            // cerrado del arco, no donde entra con la carrocería aún recta.
            if in_arc && k == outer_wheel {
                keep(&mut wheel, p, centre, false);
            }
        }
    }
    let (Some(wheel), Some(body), Some(inner), Some(rear)) = (wheel, body, inner, rear) else {
        return Vec::new();
    };

    let at = |x: f64, y: f64| Vector2::new(x * scale, y * scale);
    let mut out = Vec::new();
    let mut stroke = |a: (f64, f64), b: (f64, f64)| {
        let mut line = LwPolyline::new();
        tag(
            &mut line.common,
            LAYER_TEMPLATE,
            Color::ByLayer,
            trajectory_id,
        );
        line.vertices = vec![LwVertex::new(at(a.0, a.1)), LwVertex::new(at(b.0, b.1))];
        out.push(EntityType::LwPolyline(line));
    };
    let (cx, cy) = centre;
    stroke((cx - CROSS_ARM, cy), (cx + CROSS_ARM, cy));
    stroke((cx, cy - CROSS_ARM), (cx, cy + CROSS_ARM));
    let mut labels = vec![
        (tr!("template", "outer-wheel"), wheel),
        (tr!("template", "outer-body"), body),
    ];
    if inner.radius > 0.0 {
        labels.push((tr!("template", "inner"), inner));
    }
    for (_, reach) in &labels {
        stroke(centre, reach.point);
    }
    let edge = |reach: &Reach| farthest_edge(&sweep.body, centre, reach.point).max(reach.radius);
    // Los exteriores arrancan pasado el borde de la huella y siguen hacia
    // afuera, cada uno del lado de su línea que no da al otro (pueden caer
    // casi sobre la misma); el interior termina antes de su punto, del lado
    // del centro, sobre su línea.
    let placed = [
        (edge(&wheel) + OUTER_GAP, Some((body.point, false))),
        (edge(&body) + OUTER_GAP, Some((wheel.point, true))),
        (inner.radius - INNER_GAP, None),
    ];
    let mut radii_rects: Vec<Rect> = Vec::with_capacity(labels.len());
    for ((name, reach), (distance, outer)) in labels.iter().zip(placed) {
        // A lo largo de su línea, al derecho: si se leyera de cabeza, gira
        // media vuelta y se lee hacia el centro.
        let (dx, dy) = (reach.point.0 - cx, reach.point.1 - cy);
        let direction = dy.atan2(dx);
        let reads_out = direction.cos() >= 0.0;
        let rotation = if reads_out {
            direction
        } else {
            direction + std::f64::consts::PI
        };
        let (sin, cos) = direction.sin_cos();
        let value = tr!(
            "template",
            "radius-label",
            name = name.as_str(),
            value = decimal(reach.radius)
        );
        let horizontal = if outer.is_some() == reads_out {
            TextHorizontalAlignment::Left
        } else {
            TextHorizontalAlignment::Right
        };
        let vertical = match outer {
            Some((other, ties_below)) => {
                // Arriba del texto, ¿queda la otra línea?
                let (up_x, up_y) = (-rotation.sin(), rotation.cos());
                let above = up_x * (other.0 - cx) + up_y * (other.1 - cy);
                if above > 0.0 || (above == 0.0 && ties_below) {
                    TextVerticalAlignment::Top
                } else {
                    TextVerticalAlignment::Bottom
                }
            }
            None => TextVerticalAlignment::Bottom,
        };
        let mut height = TEXT_HEIGHT;
        let mut width = CHAR_WIDTH * height * value.chars().count() as f64;
        // Si dos radios exteriores salen casi colineales (p. ej. motocicletas
        // de voladizo corto), el segundo avanza sobre su propia semirrecta
        // hasta dejar `CLEARANCE` respecto al primero. En una esquina, el
        // rótulo interior se acerca al centro (y se achica hasta `MIN_SHRINK`
        // si el hueco interior es estrecho, o sale por la espalda de la
        // semirrecta) hasta no tocar la huella ni otro rótulo.
        let mut distance = distance;
        if outer.is_some() {
            for _ in 0..64 {
                let anchor_m = (cx + distance * cos, cy + distance * sin);
                let rect = text_rect(anchor_m, (rotation, horizontal, vertical), height, width);
                if !radii_rects.iter().any(|prev| rects_overlap(&rect, prev)) {
                    break;
                }
                distance += NUDGE;
            }
        } else if t.corner {
            let start_dist = distance;
            let fits = |d: f64, h: f64, w: f64| {
                let anchor_m = (cx + d * cos, cy + d * sin);
                let rect = text_rect(anchor_m, (rotation, horizontal, vertical), h, w);
                !text_touches(
                    &sweep.body,
                    anchor_m,
                    (rotation, horizontal, vertical),
                    h,
                    w,
                ) && !radii_rects.iter().any(|prev| rects_overlap(&rect, prev))
            };
            let mut placed_inner = None;
            'shrink: for factor in [1.0, 0.85, 0.7, 0.55, MIN_SHRINK] {
                let h = TEXT_HEIGHT * factor;
                let w = CHAR_WIDTH * h * value.chars().count() as f64;
                let mut d = start_dist;
                while d > -start_dist.max(0.0) {
                    if fits(d, h, w) {
                        placed_inner = Some((d, h, w));
                        break 'shrink;
                    }
                    d -= NUDGE;
                }
            }
            if let Some((d, h, w)) = placed_inner {
                distance = d;
                height = h;
                width = w;
            } else {
                let mut d = -start_dist.max(0.0) - NUDGE;
                for _ in 0..160 {
                    if fits(d, TEXT_HEIGHT, width) {
                        distance = d;
                        break;
                    }
                    d -= NUDGE;
                }
            }
        }
        radii_rects.push(text_rect(
            (cx + distance * cos, cy + distance * sin),
            (rotation, horizontal, vertical),
            height,
            width,
        ));
        let anchor = Vector3::new(
            (cx + distance * cos) * scale,
            (cy + distance * sin) * scale,
            0.0,
        );
        let mut text = Text::with_value(value, anchor).with_height(height * scale);
        text.rotation = rotation;
        text.alignment_point = Some(anchor);
        text.horizontal_alignment = horizontal;
        text.vertical_alignment = vertical;
        tag(
            &mut text.common,
            LAYER_TEMPLATE,
            Color::ByLayer,
            trajectory_id,
        );
        out.push(EntityType::Text(text));
    }
    if t.corner {
        let ctx = CornerLabels {
            // Lo que ya está escrito, para no pisarlo.
            taken: written(&out, scale),
            vehicle,
            t,
            centre,
            rings: &sweep.body,
            entry_heading: first.units[0].heading,
            inner: inner.radius,
            rear: rear.radius,
            id: trajectory_id,
            scale,
        };
        out.extend(corner_labels(&ctx));
    }
    out
}

/// La caja de un texto: sus cuatro esquinas.
pub(crate) type Rect = [(f64, f64); 4];

/// Las cajas, en metros, de los textos de `entities`, que se dibujan con `scale`
/// unidades del dibujo por metro.
pub(crate) fn written(entities: &[EntityType], scale: f64) -> Vec<Rect> {
    let texts = entities.iter().filter_map(|entity| match entity {
        EntityType::Text(text) => Some(text),
        _ => None,
    });
    texts
        .map(|x| {
            let at = x.alignment_point.unwrap_or(x.insertion_point);
            let height = x.height / scale;
            text_rect(
                (at.x / scale, at.y / scale),
                (x.rotation, x.horizontal_alignment, x.vertical_alignment),
                height,
                CHAR_WIDTH * height * x.value.chars().count() as f64,
            )
        })
        .collect()
}

/// La caja de un texto de `width` metros de largo y `height` de alto, anclado
/// en `anchor` con la alineación y el giro dados.
pub(crate) fn text_rect(
    anchor: (f64, f64),
    (rotation, horizontal, vertical): (f64, TextHorizontalAlignment, TextVerticalAlignment),
    height: f64,
    width: f64,
) -> Rect {
    let (from, to) = match horizontal {
        TextHorizontalAlignment::Left => (0.0, width),
        TextHorizontalAlignment::Right => (-width, 0.0),
        _ => (-width / 2.0, width / 2.0),
    };
    let (low, high) = match vertical {
        TextVerticalAlignment::Top => (-height, 0.0),
        TextVerticalAlignment::Middle => (-height / 2.0, height / 2.0),
        _ => (0.0, height),
    };
    let (sin, cos) = rotation.sin_cos();
    let at = |along: f64, up: f64| {
        (
            anchor.0 + along * cos - up * sin,
            anchor.1 + along * sin + up * cos,
        )
    };
    [at(from, low), at(to, low), at(to, high), at(from, high)]
}

/// ¿Se montan dos cajas (o quedan a menos de `CLEARANCE`)? Eje separador.
pub(crate) fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    for r in [a, b] {
        for k in 0..2 {
            let (ex, ey) = (r[k + 1].0 - r[k].0, r[k + 1].1 - r[k].1);
            let length = ex.hypot(ey);
            if length == 0.0 {
                continue;
            }
            let axis = (-ey / length, ex / length);
            let range = |q: &Rect| {
                q.iter()
                    .map(|p| p.0 * axis.0 + p.1 * axis.1)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                        (lo.min(v), hi.max(v))
                    })
            };
            let ((alo, ahi), (blo, bhi)) = (range(a), range(b));
            if ahi + CLEARANCE < blo || bhi + CLEARANCE < alo {
                return false;
            }
        }
    }
    true
}

/// Lo menos que se achica el bloque del ángulo y los radios (fracción de la
/// altura normal): más chico no se lee y el bloque pasa afuera de la huella.
const MIN_SHRINK: f64 = 0.4;

/// Cuánto se acerca al centro un rótulo que toca la huella, en metros.
const NUDGE: f64 = 0.25;
/// Holgura mínima entre un rótulo y la huella, en metros.
const CLEARANCE: f64 = 0.1;

/// ¿Está `p` dentro de la huella (anillos pares-impares) o a menos de
/// `margin` de uno de sus bordes?
fn near_footprint(rings: &[Vec<(f64, f64)>], p: (f64, f64), margin: f64) -> bool {
    let mut inside = false;
    for ring in rings {
        for (k, &a) in ring.iter().enumerate() {
            let b = ring[(k + 1) % ring.len()];
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let along =
                (((p.0 - a.0) * ex + (p.1 - a.1) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
            if (a.0 + along * ex - p.0).hypot(a.1 + along * ey - p.1) < margin {
                return true;
            }
        }
    }
    inside
}

/// ¿Toca la huella la caja de un texto de `width` metros de largo y
/// `height` de alto, anclado en `anchor`?
pub(crate) fn text_touches(
    rings: &[Vec<(f64, f64)>],
    anchor: (f64, f64),
    (rotation, horizontal, vertical): (f64, TextHorizontalAlignment, TextVerticalAlignment),
    height: f64,
    width: f64,
) -> bool {
    let (from, to) = match horizontal {
        TextHorizontalAlignment::Left => (0.0, width),
        TextHorizontalAlignment::Right => (-width, 0.0),
        _ => (-width / 2.0, width / 2.0),
    };
    let (low, high) = match vertical {
        TextVerticalAlignment::Top => (-height, 0.0),
        TextVerticalAlignment::Middle => (-height / 2.0, height / 2.0),
        _ => (0.0, height),
    };
    let (sin, cos) = rotation.sin_cos();
    [from, (from + to) / 2.0, to].into_iter().any(|along| {
        [low, high].into_iter().any(|up| {
            let p = (
                anchor.0 + along * cos - up * sin,
                anchor.1 + along * sin + up * cos,
            );
            near_footprint(rings, p, CLEARANCE)
        })
    })
}

/// Lo que necesitan los rótulos de esquina.
struct CornerLabels<'a> {
    /// Cajas de los rótulos ya puestos (los radios), en metros.
    taken: Vec<Rect>,
    vehicle: &'a Vehicle,
    t: &'a Template,
    centre: (f64, f64),
    rings: &'a [Vec<(f64, f64)>],
    entry_heading: f64,
    /// Radio interior de la huella (el de «R interior»).
    inner: f64,
    /// Radio de la rueda trasera interior.
    rear: f64,
    id: &'a str,
    scale: f64,
}

/// Ancho que se supone a un texto, por carácter, en alturas de texto (el
/// mismo que usan las pruebas).
pub(crate) const CHAR_WIDTH: f64 = 0.6;
/// Del borde de la huella al rótulo de un recto, en metros.
const LEG_GAP: f64 = 0.3;
/// Cuánto se corre un rótulo de recto, por intento, a lo largo del recto (m).
const LEG_STEP: f64 = 0.5;

/// Rótulos propios de la esquina: el ángulo y los radios del eje delantero y
/// de la rueda trasera interior, apilados en el centro del giro (el disco de
/// radio «R interior» no toca la huella); y el largo de cada recto, al lado
/// de su recorrido, pasado el borde exterior de la huella.
fn corner_labels(c: &CornerLabels) -> Vec<EntityType> {
    let side = c.t.side.sign();
    let radius = radius_of(c.vehicle, c.t);
    let (cx, cy) = c.centre;
    let entry = entry_length(c.vehicle, c.t);
    let exit = exit_length(c.vehicle, c.t);
    let turn = f64::from(c.t.angle_deg).to_radians();
    let mut out = Vec::new();
    let mut put = |value: String,
                   anchor: (f64, f64),
                   height: f64,
                   rotation: f64,
                   vertical: TextVerticalAlignment| {
        let at = Vector3::new(anchor.0 * c.scale, anchor.1 * c.scale, 0.0);
        let mut text = Text::with_value(value, at).with_height(height * c.scale);
        text.rotation = rotation;
        text.alignment_point = Some(at);
        text.horizontal_alignment = TextHorizontalAlignment::Center;
        text.vertical_alignment = vertical;
        tag(&mut text.common, LAYER_TEMPLATE, Color::ByLayer, c.id);
        out.push(EntityType::Text(text));
    };

    // El ángulo y los radios, en el disco libre alrededor del centro; el
    // bloque se achica si no cabe.
    let lines = [
        tr!("template", "turn-of", angle = c.t.angle_deg),
        tr!("template", "front-axle", value = decimal(radius)),
        tr!("template", "inner-rear-wheel", value = decimal(c.rear)),
    ];
    let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f64;
    let below = CROSS_ARM + 0.3;
    let block = TEXT_HEIGHT * 1.4 * lines.len() as f64;
    let reach = (0.5 * CHAR_WIDTH * TEXT_HEIGHT * widest).hypot(below + block);
    let shrink = 0.7 * c.inner / reach;
    let mut placed: Vec<Rect> = Vec::new();
    let top = TextVerticalAlignment::Top;
    let centred = TextHorizontalAlignment::Center;
    let rect_of = |value: &str, at: (f64, f64), height: f64| {
        text_rect(
            at,
            (0.0, centred, top),
            height,
            CHAR_WIDTH * height * value.chars().count() as f64,
        )
    };
    let count = lines.len();
    let stacked = |origin: (f64, f64), height: f64| -> Vec<(f64, f64)> {
        // Entre dos líneas, 0,4 alturas de texto, y nunca menos que lo que
        // separa a dos rótulos: en un bloque muy achicado manda lo segundo.
        let pitch = (height * 1.4).max(height + 1.01 * CLEARANCE);
        (0..count)
            .map(|k| (origin.0, origin.1 - pitch * k as f64))
            .collect()
    };
    let in_disc = {
        // Dentro del disco libre del centro, bajo la cruz.
        let height = TEXT_HEIGHT * shrink.min(1.0);
        let anchors = stacked((cx, cy - below * shrink.min(1.0)), height);
        let apart = lines.iter().zip(&anchors).all(|(line, &at)| {
            let width = CHAR_WIDTH * height * line.chars().count() as f64;
            let rect = rect_of(line, at, height);
            !text_touches(c.rings, at, (0.0, centred, top), height, width)
                && !c.taken.iter().any(|t| rects_overlap(&rect, t))
        });
        (shrink >= MIN_SHRINK && apart).then_some((height, anchors))
    };
    let (height, anchors) = if let Some(found) = in_disc {
        found
    } else {
        // No cabe legible o se monta en un radio: el bloque va afuera de la huella, a la espalda
        // del giro (opuesto al medio del arco), alejándose del centro hasta
        // que no toque la huella ni otro rótulo.
        let middle = c.entry_heading + side * turn / 2.0;
        let away = (-side * middle.sin(), side * middle.cos());
        let mut distance = c.inner.max(0.0);
        let mut anchors = stacked(c.centre, TEXT_HEIGHT);
        for _ in 0..400 {
            let origin = (cx + distance * away.0, cy + distance * away.1);
            anchors = stacked(origin, TEXT_HEIGHT);
            let clear = lines.iter().zip(&anchors).all(|(line, &at)| {
                let width = CHAR_WIDTH * TEXT_HEIGHT * line.chars().count() as f64;
                let rect = rect_of(line, at, TEXT_HEIGHT);
                !text_touches(c.rings, at, (0.0, centred, top), TEXT_HEIGHT, width)
                    && !c.taken.iter().any(|t| rects_overlap(&rect, t))
            });
            if clear {
                break;
            }
            distance += 0.5;
        }
        (TEXT_HEIGHT, anchors)
    };
    for (line, at) in lines.into_iter().zip(anchors) {
        placed.push(rect_of(&line, at, height));
        put(line, at, height, 0.0, top);
    }

    // Los rectos: la entrada y la salida, cada uno con su rumbo y su punto
    // medio.
    let (s, co) = c.entry_heading.sin_cos();
    let entry_end = (cx + side * radius * s, cy - side * radius * co);
    let leaving = c.entry_heading + side * turn;
    let (s, co) = leaving.sin_cos();
    let exit_start = (cx + side * radius * s, cy - side * radius * co);
    let legs = [
        (
            tr!("template", "entry", value = decimal(entry)),
            c.entry_heading,
            (
                entry_end.0 - 0.5 * entry * c.entry_heading.cos(),
                entry_end.1 - 0.5 * entry * c.entry_heading.sin(),
            ),
            entry,
        ),
        (
            tr!("template", "exit", value = decimal(exit)),
            leaving,
            (
                exit_start.0 + 0.5 * exit * leaving.cos(),
                exit_start.1 + 0.5 * exit * leaving.sin(),
            ),
            exit,
        ),
    ];
    for (value, heading, leg_mid, leg_length) in legs {
        // Hacia afuera del giro, perpendicular al recto.
        let (s, co) = heading.sin_cos();
        let outward = (side * s, -side * co);
        let rotation = if co >= 0.0 {
            heading
        } else {
            heading + std::f64::consts::PI
        };
        let width = CHAR_WIDTH * TEXT_HEIGHT * value.chars().count() as f64;
        let half = 0.5 * width;
        let (up_x, up_y) = (-rotation.sin(), rotation.cos());
        let vertical = if up_x * outward.0 + up_y * outward.1 > 0.0 {
            TextVerticalAlignment::Bottom
        } else {
            TextVerticalAlignment::Top
        };
        // Dónde queda el rótulo si se corre `shift` metros a lo largo del
        // recto: pasado el borde de la huella en todo lo largo del texto.
        let at_shift = |shift: f64| {
            let mid = (leg_mid.0 + shift * co, leg_mid.1 + shift * s);
            let mut offset: f64 = 0.0;
            for k in -4i32..=4 {
                let u = half * f64::from(k) / 4.0;
                let p = (mid.0 + u * co, mid.1 + u * s);
                let toward = (p.0 + outward.0, p.1 + outward.1);
                offset = offset.max(farthest_edge(c.rings, p, toward));
            }
            let at = (
                mid.0 + (offset + LEG_GAP) * outward.0,
                mid.1 + (offset + LEG_GAP) * outward.1,
            );
            let rect = text_rect(
                at,
                (rotation, TextHorizontalAlignment::Center, vertical),
                TEXT_HEIGHT,
                width,
            );
            (at, rect)
        };
        // Si pisa otro rótulo, se corre a lo largo del recto (sin salirse de
        // él) hasta el primer lugar libre; si no hay, se queda en el medio.
        let free = |rect: &Rect| {
            !c.taken
                .iter()
                .chain(&placed)
                .any(|t| rects_overlap(rect, t))
        };
        let mut chosen = at_shift(0.0);
        if !free(&chosen.1) {
            let steps = (leg_length / 2.0 / LEG_STEP).floor() as i32;
            'search: for n in 1..=steps {
                for sign in [1.0, -1.0] {
                    let candidate = at_shift(sign * f64::from(n) * LEG_STEP);
                    if free(&candidate.1) {
                        chosen = candidate;
                        break 'search;
                    }
                }
            }
        }
        placed.push(chosen.1);
        put(value, chosen.0, TEXT_HEIGHT, rotation, vertical);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{arc_steps, solve_path};
    use steerline_engine::path::Segment;

    fn vehicles() -> Vec<Vehicle> {
        steerline_engine::library::builtin()
    }

    fn start() -> Pose {
        Pose {
            x: 3.0,
            y: -2.0,
            heading: 0.4,
        }
    }

    fn template(angle_deg: u16, side: Side, radius: Option<f64>) -> Template {
        Template {
            angle_deg,
            side,
            radius,
            ..Template::default()
        }
    }

    #[test]
    fn a_template_is_a_straight_an_arc_and_a_straight() {
        for vehicle in vehicles() {
            let l = vehicle_length(&vehicle);
            let min = vehicle.min_front_axle_radius();
            for angle in [30u16, 90, 120, 180] {
                for side in [Side::Left, Side::Right] {
                    let t = template(angle, side, None);
                    let clicks = template_clicks(&vehicle, start(), &t);
                    let path = solve_path(&vehicle, start(), &arc_steps(&clicks));
                    let name = format!("{} {angle} {side:?}", vehicle.id);
                    let segs = &path.segments;
                    assert!(segs.len() >= 3, "{name}: {segs:?}");
                    let Segment::Straight { length } = segs[0] else {
                        panic!("{name}: first is not straight");
                    };
                    assert!((length - l).abs() < 1e-9, "{name}: {length} vs {l}");
                    let Segment::Straight { length } = segs[segs.len() - 1] else {
                        panic!("{name}: last is not straight: {segs:?}");
                    };
                    assert!((length - 2.0 * l).abs() < 1e-9, "{name}: {length}");
                    let arcs = &segs[1..segs.len() - 1];
                    let mut sweep = 0.0;
                    for a in arcs {
                        let Segment::Arc { radius, sweep: w } = *a else {
                            panic!("{name}: middle is not an arc");
                        };
                        assert!((radius - min).abs() < 1e-9, "{name}: {radius} vs {min}");
                        sweep += w;
                    }
                    let want = f64::from(angle).to_radians() * side.sign();
                    assert!((sweep - want).abs() < 1e-9, "{name}: {sweep} vs {want}");
                }
            }
        }
    }

    #[test]
    fn left_and_right_mirror_each_other() {
        let v = &vehicles()[0];
        let s = start();
        for angle in [45u16, 120, 180] {
            let left = template_clicks(v, s, &template(angle, Side::Left, Some(15.0)));
            let right = template_clicks(v, s, &template(angle, Side::Right, Some(15.0)));
            assert_eq!(left.len(), right.len());
            let (sin, cos) = s.heading.sin_cos();
            // Along and across the starting heading.
            let local = |c: &Click| {
                let (dx, dy) = (c.x - s.x, c.y - s.y);
                (dx * cos + dy * sin, -dx * sin + dy * cos)
            };
            for (a, b) in left.iter().zip(&right) {
                let (al, ac) = local(a);
                let (bl, bc) = local(b);
                assert!((al - bl).abs() < 1e-9 && (ac + bc).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn the_center_is_at_the_radius_beside_the_end_of_the_approach() {
        let v = &vehicles()[0];
        let s = start();
        let l = vehicle_length(v);
        for side in [Side::Left, Side::Right] {
            let t = template(90, side, Some(14.0));
            let (cx, cy) = template_center(v, s, &t);
            let clicks = template_clicks(v, s, &t);
            let end = clicks[0];
            assert!(((end.x - s.x).hypot(end.y - s.y) - l).abs() < 1e-9);
            assert!(((cx - end.x).hypot(cy - end.y) - 14.0).abs() < 1e-9);
            // Perpendicular to the heading, on the side of the turn.
            let (sin, cos) = s.heading.sin_cos();
            let along = (cx - end.x) * cos + (cy - end.y) * sin;
            let across = -(cx - end.x) * sin + (cy - end.y) * cos;
            assert!(along.abs() < 1e-9);
            assert!((across - 14.0 * side.sign()).abs() < 1e-9);
            // Every arc click lies on the circle.
            for c in &clicks[1..clicks.len() - 1] {
                assert!(((cx - c.x).hypot(cy - c.y) - 14.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn a_radius_under_the_minimum_is_raised_to_it() {
        let v = &vehicles()[0];
        let min = v.min_front_axle_radius();
        let low = template(90, Side::Right, Some(min / 2.0));
        let none = template(90, Side::Right, None);
        assert_eq!(
            template_clicks(v, start(), &low),
            template_clicks(v, start(), &none)
        );
        assert_eq!(
            template_center(v, start(), &low),
            template_center(v, start(), &none)
        );
    }

    // ---- labelled radii ----

    use steerline_engine::kinematics::simulate;
    use steerline_engine::path::Path;
    use steerline_engine::sweep::sweep;

    fn vehicle_by_id(id: &str) -> Vehicle {
        vehicles().into_iter().find(|v| v.id == id).unwrap()
    }

    struct Run {
        vehicle: Vehicle,
        template: Template,
        centre: (f64, f64),
        frames: Vec<Frame>,
        sweep: Sweep,
    }

    fn run(id: &str, angle: u16, side: Side) -> Run {
        run_with(id, template(angle, side, None))
    }

    fn run_with(id: &str, template: Template) -> Run {
        let vehicle = vehicle_by_id(id);
        let from = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        let clicks = template_clicks(&vehicle, from, &template);
        let path = solve_path(&vehicle, from, &arc_steps(&clicks));
        let frames = simulate(&vehicle, &path, 0.01);
        let sweep = sweep(&vehicle, &frames, 5.0);
        Run {
            centre: template_center(&vehicle, from, &template),
            vehicle,
            template,
            frames,
            sweep,
        }
    }

    impl Run {
        fn labels(&self, scale: f64) -> Vec<EntityType> {
            template_labels(
                &self.vehicle,
                &self.template,
                self.centre,
                &self.sweep,
                &self.frames,
                "T1",
                scale,
            )
        }

        fn distance_to_centre(&self, p: &(f64, f64)) -> f64 {
            (p.0 - self.centre.0).hypot(p.1 - self.centre.1)
        }
    }

    /// The radius each label states, in metres: (wheel, body, inner).
    fn stated(labels: &[EntityType]) -> (f64, f64, f64) {
        let value = |prefix: &str| -> f64 {
            let texts: Vec<&str> = labels
                .iter()
                .filter_map(|e| match e {
                    EntityType::Text(t) => Some(t.value.as_str()),
                    _ => None,
                })
                .filter(|t| t.starts_with(prefix))
                .collect();
            assert_eq!(texts.len(), 1, "{prefix}: {texts:?}");
            let number = texts[0][prefix.len()..].strip_suffix(" m").unwrap();
            number.replace(',', ".").parse::<f64>().unwrap()
        };
        (
            value("R rueda ext. "),
            value("R carrocería ext. "),
            value("R interior "),
        )
    }

    /// What tests/redevu.rs `steady_radii` measures: a steady full-lock
    /// circle, three turns in.
    fn steady_radii(id: &str) -> (f64, f64) {
        let v = vehicle_by_id(id);
        let radius = v.min_front_axle_radius();
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: 8.0 * std::f64::consts::PI,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        let sw = sweep(&v, &frames, 5.0);
        let distance_to_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
        let from = frames
            .iter()
            .position(|f| f.s > 6.0 * std::f64::consts::PI * radius)
            .unwrap();
        let mut outer: f64 = 0.0;
        let mut inner = f64::INFINITY;
        for f in &frames[from..] {
            for (u, pose) in v.units.iter().zip(&f.units) {
                let outline = unit_outline(u, pose);
                inner = inner.min(distance_to_centre(&closest(&outline, (0.0, radius))));
                for p in outline {
                    outer = outer.max(distance_to_centre(&p));
                }
            }
        }
        for trace in &sw.wheels {
            for p in &trace[from..] {
                inner = inner.min(distance_to_centre(p));
            }
        }
        (outer, inner)
    }

    fn round2(x: f64) -> f64 {
        (x * 100.0).round() / 100.0
    }

    #[test]
    fn the_labels_match_the_measured_radii() {
        let id = "redevu-bus-clase-b";
        let r = run(id, 180, Side::Right);
        let (wheel, body, inner) = stated(&r.labels(1.0));
        let (outer, steady_inner) = steady_radii(id);
        // The steering settles only asymptotically, so a 180° template stays
        // a little short of the steady footprint (3 turns in): never wider,
        // and the outer body within 2 cm of it.
        assert!(
            body <= round2(outer) && body > outer - 0.02,
            "body {body} vs {outer}"
        );
        assert!(inner >= round2(steady_inner), "inner {inner}");
        // The inner radius is the one tests/aashto.rs measures: any body or
        // wheel point from the start of the turn on, the exit included.
        let l = vehicle_length(&r.vehicle);
        let mut measured = f64::INFINITY;
        for (i, f) in r.frames.iter().enumerate().filter(|(_, f)| f.s >= l) {
            for (u, pose) in r.vehicle.units.iter().zip(&f.units) {
                let near = closest(&unit_outline(u, pose), r.centre);
                measured = measured.min(r.distance_to_centre(&near));
            }
            for trace in &r.sweep.wheels {
                measured = measured.min(r.distance_to_centre(&trace[i]));
            }
        }
        assert_eq!(inner, round2(measured), "inner");
        let min = r.vehicle.min_front_axle_radius();
        assert!(wheel > min && wheel < body, "wheel {wheel}");
    }

    /// The side of a unit is closer to the centre than its corners, and a unit
    /// that passes over the centre leaves no inner radius: Denmark's special
    /// transport in a U-turn covers it, and in a corner it does not.
    #[test]
    fn the_inner_label_measures_the_sides_and_goes_when_the_centre_is_covered() {
        let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        assert_eq!(closest(&square, (0.25, 3.0)), (0.25, 1.0));
        assert_eq!(closest(&square, (2.0, 2.0)), (1.0, 1.0));
        assert_eq!(closest(&square, (0.5, 0.25)), (0.5, 0.25));
        let written = |angle| {
            let labels = run("dk-vr-transporte-especial", angle, Side::Right).labels(1.0);
            let lines = labels
                .iter()
                .filter(|e| matches!(e, EntityType::LwPolyline(_)))
                .count();
            (lines, texts(labels))
        };
        let (lines, corner) = written(45);
        assert_eq!((lines, corner.len()), (5, 3), "{corner:?}");
        let (lines, u_turn) = written(180);
        assert_eq!((lines, u_turn.len()), (4, 2), "{u_turn:?}");
        assert!(u_turn.iter().all(|t| !t.value.starts_with("R interior")));
    }

    /// Index in `Sweep::wheels` of the outer front wheel: the left one on a
    /// right turn, the right one on a left turn.
    fn outer_front_wheel(side: Side) -> usize {
        match side {
            Side::Right => 0,
            Side::Left => 1,
        }
    }

    /// Smallest distance to the centre of the outer front wheel trace from
    /// the end of the approach to the end of the arc.
    fn outer_wheel_minimum(r: &Run) -> f64 {
        let l = vehicle_length(&r.vehicle);
        let arc_end =
            l + r.vehicle.min_front_axle_radius() * f64::from(r.template.angle_deg).to_radians();
        let trace = &r.sweep.wheels[outer_front_wheel(r.template.side)];
        r.frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.s >= l - S_EPS && f.s <= arc_end + S_EPS)
            .map(|(i, _)| r.distance_to_centre(&trace[i]))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn the_wheel_label_is_the_turning_radius_of_the_outer_front_wheel() {
        // The radius the norm sheets print: the outer front wheel at its
        // tightest, not where it enters the arc with the body still straight.
        for (id, sheet) in [("redevu-bus-clase-b", 13.42), ("redevu-auto-579", 7.31)] {
            for side in [Side::Left, Side::Right] {
                let r = run(id, 180, side);
                let (wheel, _, _) = stated(&r.labels(1.0));
                assert!(
                    (wheel - sheet).abs() <= 0.03,
                    "{id} {side:?}: {wheel} vs {sheet}"
                );
                if id == "redevu-bus-clase-b" {
                    assert!(wheel >= sheet, "{id} {side:?}: {wheel} under {sheet}");
                }
                assert_eq!(wheel, round2(outer_wheel_minimum(&r)), "{id} {side:?}");
            }
        }
    }

    /// Even-odd test against every ring of the body footprint, or within
    /// `margin` of one of its edges.
    fn on_the_band(rings: &[Vec<(f64, f64)>], p: (f64, f64), margin: f64) -> bool {
        let mut inside = false;
        for ring in rings {
            for (k, &a) in ring.iter().enumerate() {
                let b = ring[(k + 1) % ring.len()];
                if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
                {
                    inside = !inside;
                }
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let along =
                    (((p.0 - a.0) * ex + (p.1 - a.1) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
                let near = (a.0 + along * ex - p.0).hypot(a.1 + along * ey - p.1);
                if near < margin {
                    return true;
                }
            }
        }
        inside
    }

    /// The baseline of a text, from its first letter to its last, taking
    /// 0,6 × height per character.
    fn baseline(t: &Text) -> ((f64, f64), (f64, f64)) {
        let length = 0.6 * t.height * t.value.chars().count() as f64;
        let (sin, cos) = t.rotation.sin_cos();
        let anchor = t.alignment_point.unwrap_or(t.insertion_point);
        match t.horizontal_alignment {
            codec::entities::TextHorizontalAlignment::Left => {
                let a = (t.insertion_point.x, t.insertion_point.y);
                (a, (a.0 + length * cos, a.1 + length * sin))
            }
            codec::entities::TextHorizontalAlignment::Right => {
                let b = (anchor.x, anchor.y);
                ((b.0 - length * cos, b.1 - length * sin), b)
            }
            other => panic!("{}: unexpected alignment {other:?}", t.value),
        }
    }

    #[test]
    fn no_label_lands_on_the_footprint() {
        for id in ["redevu-bus-clase-b", "yutong-e12", "aashto-wb-19"] {
            for angle in [90u16, 180] {
                for side in [Side::Left, Side::Right] {
                    let r = run(id, angle, side);
                    let texts: Vec<Text> = r
                        .labels(1.0)
                        .into_iter()
                        .filter_map(|e| match e {
                            EntityType::Text(t) => Some(t),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(texts.len(), 3);
                    for t in &texts {
                        let (first, last) = baseline(t);
                        // The letters run from the anchor line up or down by
                        // their height.
                        let (low, high) = match t.vertical_alignment {
                            TextVerticalAlignment::Top => (-t.height, 0.0),
                            TextVerticalAlignment::Middle => (-t.height / 2.0, t.height / 2.0),
                            _ => (0.0, t.height),
                        };
                        let up = (-t.rotation.sin(), t.rotation.cos());
                        let lift = |p: (f64, f64), by: f64| (p.0 + by * up.0, p.1 + by * up.1);
                        for p in [
                            lift(first, low),
                            lift(last, low),
                            lift(first, high),
                            lift(last, high),
                        ] {
                            assert!(
                                !on_the_band(&r.sweep.body, p, 0.1),
                                "{id} {angle} {side:?}: «{}» at ({:.2}, {:.2})",
                                t.value,
                                p.0,
                                p.1
                            );
                        }
                        // Along its radius line, read the right way up.
                        let (dx, dy) = (last.0 - first.0, last.1 - first.1);
                        let (mx, my) = ((first.0 + last.0) / 2.0, (first.1 + last.1) / 2.0);
                        let (rx, ry) = (mx - r.centre.0, my - r.centre.1);
                        let cross = (dx * ry - dy * rx) / (dx.hypot(dy) * rx.hypot(ry));
                        assert!(
                            cross.abs() < 0.05,
                            "{id} {angle} {side:?}: «{}» off its line",
                            t.value
                        );
                        assert!(
                            t.rotation.cos() >= -1e-9,
                            "{id} {angle} {side:?}: «{}» upside down",
                            t.value
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_inner_label_measures_the_exit() {
        // The trailer closes in on the centre on the exit, after the arc.
        let r = run("aashto-wb-19", 180, Side::Left);
        let (_, _, inner) = stated(&r.labels(1.0));
        let l = vehicle_length(&r.vehicle);
        let arc_end = l + r.vehicle.min_front_axle_radius() * std::f64::consts::PI;
        let mut in_arc = f64::INFINITY;
        for (i, f) in r.frames.iter().enumerate() {
            if f.s < l || f.s > arc_end {
                continue;
            }
            for (u, pose) in r.vehicle.units.iter().zip(&f.units) {
                for p in unit_outline(u, pose) {
                    in_arc = in_arc.min(r.distance_to_centre(&p));
                }
            }
            for trace in &r.sweep.wheels {
                in_arc = in_arc.min(r.distance_to_centre(&trace[i]));
            }
        }
        assert!(inner <= round2(in_arc), "{inner} vs {in_arc}");
        assert!(
            inner < in_arc - 0.05,
            "exit adds nothing: {inner} vs {in_arc}"
        );
    }

    #[test]
    fn labels_scale_with_the_drawing() {
        let r = run("aashto-wb-19", 90, Side::Right);
        let one = r.labels(1.0);
        let milli = r.labels(1000.0);
        assert_eq!(one.len(), milli.len());
        // 2 cross strokes + 3 radius lines + 3 texts.
        assert_eq!(one.len(), 8);
        // The words do not change with the scale: same metres.
        assert_eq!(stated(&one), stated(&milli));
        // Two decimals after a comma, then the unit: «… 13,52 m».
        for e in &one {
            if let EntityType::Text(t) = e {
                let number = t.value.rsplit(' ').nth(1).unwrap();
                let (whole, decimals) = number.split_once(',').expect(&t.value);
                assert!(
                    !whole.is_empty()
                        && whole.chars().all(|c| c.is_ascii_digit())
                        && decimals.len() == 2
                        && decimals.chars().all(|c| c.is_ascii_digit())
                        && t.value.ends_with(" m"),
                    "{}",
                    t.value
                );
            }
        }
        for (a, b) in one.iter().zip(&milli) {
            match (a, b) {
                (EntityType::Text(a), EntityType::Text(b)) => {
                    assert!((b.height - 1000.0 * a.height).abs() < 1e-9);
                    assert!((a.height - 0.5).abs() < 1e-9);
                    assert!((b.insertion_point.x - 1000.0 * a.insertion_point.x).abs() < 1e-6);
                }
                (EntityType::LwPolyline(a), EntityType::LwPolyline(b)) => {
                    for (p, q) in a.vertices.iter().zip(&b.vertices) {
                        assert!((q.location.x - 1000.0 * p.location.x).abs() < 1e-6);
                        assert!((q.location.y - 1000.0 * p.location.y).abs() < 1e-6);
                    }
                }
                other => panic!("unexpected {other:?}"),
            }
            for e in [a, b] {
                let common = match e {
                    EntityType::Text(t) => &t.common,
                    EntityType::LwPolyline(p) => &p.common,
                    other => panic!("unexpected {other:?}"),
                };
                assert_eq!(common.layer, LAYER_TEMPLATE);
                assert_eq!(common.extended_data.records().len(), 1);
            }
        }
        // The cross is ±0,5 m about the centre.
        let EntityType::LwPolyline(cross) = &one[0] else {
            panic!("the cross comes first");
        };
        let (cx, cy) = r.centre;
        assert!((cross.vertices[0].location.x - (cx - 0.5)).abs() < 1e-9);
        assert!((cross.vertices[1].location.x - (cx + 0.5)).abs() < 1e-9);
        assert!((cross.vertices[0].location.y - cy).abs() < 1e-9);
        // Each radius line is as long as the radius its text states.
        let (wheel, body, inner) = stated(&one);
        for (e, want) in one[2..5].iter().zip([wheel, body, inner]) {
            let EntityType::LwPolyline(line) = e else {
                panic!("radius lines follow the cross");
            };
            let (a, b) = (&line.vertices[0].location, &line.vertices[1].location);
            assert!((a.x - cx).abs() < 1e-9 && (a.y - cy).abs() < 1e-9);
            assert!(((b.x - cx).hypot(b.y - cy) - want).abs() < 0.006);
        }
    }

    #[test]
    fn left_and_right_give_the_same_radii() {
        for id in ["redevu-bus-clase-b", "aashto-wb-19"] {
            for angle in [90u16, 180] {
                let left = run(id, angle, Side::Left);
                let right = run(id, angle, Side::Right);
                let l = stated(&left.labels(1.0));
                let r = stated(&right.labels(1.0));
                assert_eq!(l, r, "{id} {angle}");
            }
        }
    }

    /// En chino, japonés y coreano, los rótulos de una plantilla y de una
    /// esquina se dibujan como en inglés.
    #[test]
    fn a_language_not_written_in_latin_script_labels_templates_in_english() {
        use crate::i18n::{speaking, Language};
        let runs = [
            run("redevu-bus-clase-b", 90, Side::Right),
            run_with("aashto-wb-19", corner(75, Side::Left, None, 12.0, 15.0)),
        ];
        let drawn = |language| {
            speaking(language, || {
                runs.iter()
                    .flat_map(|r| r.labels(1.0))
                    .filter_map(|e| match e {
                        EntityType::Text(t) => Some(t.value),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
        };
        let english = drawn(Language::English);
        for wanted in ["R outer wheel ", "Turn of 75°", "Entry 12.00 m"] {
            assert!(
                english.iter().any(|t| t.starts_with(wanted)),
                "{wanted}: {english:?}"
            );
        }
        for language in [Language::Chinese, Language::Japanese, Language::Korean] {
            assert_eq!(drawn(language), english, "{language:?}");
        }
    }

    fn corner(angle_deg: u16, side: Side, radius: Option<f64>, entry: f64, exit: f64) -> Template {
        Template {
            angle_deg,
            side,
            radius,
            entry: Some(entry),
            exit: Some(exit),
            labels: true,
            corner: true,
        }
    }

    #[test]
    fn a_corner_has_exact_entry_exit_angle_and_radius() {
        for vehicle in vehicles() {
            let min = vehicle.min_front_axle_radius();
            for (angle, radius) in [
                (3u16, None),
                (37, Some(min + 2.5)),
                (90, None),
                (151, None),
                (180, Some(min + 1.0)),
            ] {
                for side in [Side::Left, Side::Right] {
                    let t = corner(angle, side, radius, 7.25, 3.5);
                    let clicks = template_clicks(&vehicle, start(), &t);
                    let path = solve_path(&vehicle, start(), &arc_steps(&clicks));
                    let name = format!("{} {angle} {side:?}", vehicle.id);
                    let segs = &path.segments;
                    let Segment::Straight { length } = segs[0] else {
                        panic!("{name}: first is not straight");
                    };
                    assert!((length - 7.25).abs() < 1e-9, "{name}: {length}");
                    let Segment::Straight { length } = segs[segs.len() - 1] else {
                        panic!("{name}: last is not straight: {segs:?}");
                    };
                    assert!((length - 3.5).abs() < 1e-9, "{name}: {length}");
                    let mut sweep = 0.0;
                    for a in &segs[1..segs.len() - 1] {
                        let Segment::Arc {
                            radius: r,
                            sweep: w,
                        } = *a
                        else {
                            panic!("{name}: middle is not an arc");
                        };
                        assert!((r - radius.unwrap_or(min)).abs() < 1e-9, "{name}: {r}");
                        sweep += w;
                    }
                    let want = f64::from(angle).to_radians() * side.sign();
                    assert!((sweep - want).abs() < 1e-9, "{name}: {sweep} vs {want}");
                }
            }
        }
    }

    #[test]
    fn a_corner_never_turns_tighter_than_the_minimum() {
        let v = &vehicles()[0];
        let min = v.min_front_axle_radius();
        let t = corner(90, Side::Right, Some(min - 3.0), 5.0, 5.0);
        assert_eq!(radius_of(v, &t), min);
        let clicks = template_clicks(v, start(), &t);
        let path = solve_path(v, start(), &arc_steps(&clicks));
        for seg in &path.segments {
            if let Segment::Arc { radius, .. } = seg {
                assert!(*radius >= min - 1e-9, "{radius} < {min}");
            }
        }
    }

    /// Corners of the box a text fills, 0,6 × height per character wide.
    fn text_box(t: &Text) -> Vec<(f64, f64)> {
        let width = 0.6 * t.height * t.value.chars().count() as f64;
        let anchor = t.alignment_point.unwrap();
        let (sin, cos) = t.rotation.sin_cos();
        let (from, to) = match t.horizontal_alignment {
            TextHorizontalAlignment::Center => (-width / 2.0, width / 2.0),
            TextHorizontalAlignment::Left => (0.0, width),
            _ => (-width, 0.0),
        };
        let (low, high) = match t.vertical_alignment {
            TextVerticalAlignment::Top => (-t.height, 0.0),
            TextVerticalAlignment::Middle => (-t.height / 2.0, t.height / 2.0),
            _ => (0.0, t.height),
        };
        let mut out = Vec::new();
        for along in [from, (from + to) / 2.0, to] {
            for up in [low, high] {
                out.push((
                    anchor.x + along * cos - up * sin,
                    anchor.y + along * sin + up * cos,
                ));
            }
        }
        out
    }

    fn texts(labels: Vec<EntityType>) -> Vec<Text> {
        labels
            .into_iter()
            .filter_map(|e| match e {
                EntityType::Text(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn corner_labels_state_the_angle_radii_and_lengths_outside_the_footprint() {
        let mut bad: Vec<String> = Vec::new();
        for id in [
            "redevu-bus-clase-b",
            "yutong-e12",
            "aashto-wb-19",
            "redevu-auto-579",
        ] {
            for (angle, entry, exit) in [
                (3u16, 4.0, 4.0),
                (37, 6.0, 9.0),
                (60, 20.0, 5.0),
                (90, 12.0, 24.0),
                (135, 8.0, 30.0),
                (180, 15.0, 15.0),
            ] {
                for side in [Side::Left, Side::Right] {
                    let r = run_with(id, corner(angle, side, None, entry, exit));
                    let found = texts(r.labels(1.0));
                    let name = format!("{id} {angle} {side:?}");
                    // The three radii of a template, plus angle, front-axle
                    // radius, inner rear wheel, entry and exit.
                    assert_eq!(found.len(), 8, "{name}: {found:?}");
                    let has = |prefix: &str| found.iter().find(|t| t.value.starts_with(prefix));
                    assert_eq!(
                        has("Giro de").unwrap().value,
                        format!("Giro de {angle}°"),
                        "{name}"
                    );
                    assert_eq!(
                        has("R eje delantero ").unwrap().value,
                        format!(
                            "R eje delantero {} m",
                            decimal(r.vehicle.min_front_axle_radius())
                        ),
                        "{name}"
                    );
                    assert!(has("R rueda tras. int. ").is_some(), "{name}");
                    assert_eq!(
                        has("Entrada ").unwrap().value,
                        format!("Entrada {} m", decimal(entry))
                    );
                    assert_eq!(
                        has("Salida ").unwrap().value,
                        format!("Salida {} m", decimal(exit))
                    );
                    for t in &found {
                        if text_box(t)
                            .into_iter()
                            .any(|p| on_the_band(&r.sweep.body, p, 0.1))
                        {
                            bad.push(format!("{name}: «{}»", t.value));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn the_inner_rear_wheel_label_is_the_closest_rear_wheel_point() {
        let r = run_with("aashto-wb-19", corner(90, Side::Right, None, 14.0, 20.0));
        let found = texts(r.labels(1.0));
        let stated = found
            .iter()
            .find(|t| t.value.starts_with("R rueda tras. int. "))
            .unwrap();
        let number = stated.value["R rueda tras. int. ".len()..]
            .strip_suffix(" m")
            .unwrap();
        let stated: f64 = number.replace(',', ".").parse().unwrap();
        // The last axle's right wheel (index n - 1) is the inner one on a
        // right turn.
        let trace = r.sweep.wheels.last().unwrap();
        let from = entry_length(&r.vehicle, &r.template) - S_EPS;
        let measured = r
            .frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.s >= from)
            .map(|(i, _)| r.distance_to_centre(&trace[i]))
            .fold(f64::INFINITY, f64::min);
        assert_eq!(stated, round2(measured));
    }

    #[test]
    fn corner_labels_can_be_turned_off_and_a_plain_template_has_none_of_them() {
        let mut t = corner(90, Side::Left, None, 12.0, 24.0);
        t.labels = false;
        assert!(run_with("yutong-e12", t).labels(1.0).is_empty());
        let plain = run("yutong-e12", 90, Side::Left).labels(1.0);
        assert_eq!(texts(plain).len(), 3);
    }

    #[test]
    fn the_entry_and_exit_labels_follow_the_drawing_scale() {
        let r = run_with("yutong-e12", corner(90, Side::Right, None, 12.0, 24.0));
        let (one, milli) = (r.labels(1.0), r.labels(1000.0));
        assert_eq!(one.len(), milli.len());
        for (a, b) in texts(one).iter().zip(&texts(milli)) {
            assert_eq!(a.value, b.value);
            assert!((b.insertion_point.x - 1000.0 * a.insertion_point.x).abs() < 1e-6);
        }
    }

    #[test]
    fn a_record_without_the_corner_fields_opens_as_a_plain_template() {
        let t: Template =
            serde_json::from_str(r#"{"angle_deg":90,"side":"Left","radius":null}"#).unwrap();
        assert_eq!(
            t,
            Template {
                angle_deg: 90,
                side: Side::Left,
                ..Template::default()
            }
        );
        assert!(t.labels && !t.corner && t.entry.is_none() && t.exit.is_none());
        let c = corner(45, Side::Right, Some(15.0), 8.0, 9.5);
        let back: Template = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }

    #[test]
    fn a_three_degree_corner_is_a_real_arc() {
        let v = &vehicles()[0];
        let t = corner(3, Side::Left, None, 5.0, 5.0);
        let clicks = template_clicks(v, start(), &t);
        let path = solve_path(v, start(), &arc_steps(&clicks));
        let arcs: Vec<f64> = path
            .segments
            .iter()
            .filter_map(|s| match s {
                Segment::Arc { sweep, .. } => Some(*sweep),
                _ => None,
            })
            .collect();
        assert_eq!(arcs.len(), 1, "{:?}", path.segments);
        assert!((arcs[0] - 3f64.to_radians()).abs() < 1e-9, "{arcs:?}");
    }

    /// En un giro cerrado, con cada vehículo de la biblioteca y hacia cada lado,
    /// los rótulos se leen, no tocan la huella ni se montan entre sí. Son
    /// cientos de plantillas: se reparten entre los hilos del equipo.
    #[test]
    fn a_tight_turn_keeps_every_label_legible_clear_and_apart() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (all, next) = (vehicles(), AtomicUsize::new(0));
        let workers = std::thread::available_parallelism().map_or(2, |n| n.get());
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some(vehicle) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                        for side in [Side::Left, Side::Right] {
                            labels_stay_legible_clear_and_apart(&vehicle.id, side);
                        }
                    }
                });
            }
        });
    }

    fn labels_stay_legible_clear_and_apart(id: &str, side: Side) {
        let r = run_with(id, corner(180, side, None, 12.0, 12.0));
        let found = texts(r.labels(1.0));
        let name = format!("{id} 180 {side:?}");
        let rects: Vec<Rect> = found
            .iter()
            .map(|t| {
                text_rect(
                    (t.alignment_point.unwrap().x, t.alignment_point.unwrap().y),
                    (t.rotation, t.horizontal_alignment, t.vertical_alignment),
                    t.height,
                    CHAR_WIDTH * t.height * t.value.chars().count() as f64,
                )
            })
            .collect();
        for (i, t) in found.iter().enumerate() {
            assert!(
                t.height >= MIN_SHRINK * TEXT_HEIGHT - 1e-9,
                "{name}: «{}» {}",
                t.value,
                t.height
            );
            assert!(
                !rects[i].iter().any(|&p| on_the_band(&r.sweep.body, p, 0.1)),
                "{name}: «{}» on the footprint",
                t.value
            );
            for (j, other) in rects.iter().enumerate().skip(i + 1) {
                assert!(
                    !rects_overlap(&rects[i], other),
                    "{name}: «{}» over «{}»",
                    t.value,
                    found[j].value
                );
            }
        }
    }
}
