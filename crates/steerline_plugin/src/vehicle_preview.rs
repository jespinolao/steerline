//! Vista de biblioteca a partir del perfil lateral del motor, en escala uniforme.

use std::fmt::Write;

use steerline_engine::{
    model_3d::VehicleModel,
    plan_view::{PlanView, Role},
    side_view::{layout, side_view, SideView, Stroke},
    Vehicle,
};

use crate::units::decimal;

const WIDTH: f64 = 620.0;
const HEIGHT: f64 = 220.0;
const MARGIN_X: f64 = 40.0;
const MODEL_TOP: f64 = 48.0;
const GROUND_RIGID: f64 = 172.0;
const GROUND_ARTICULATED: f64 = 152.0;
const MEASURE_INK: &str = "#9bbdd1";

struct Viewport {
    scale: f64,
    origin_x: f64,
    ground_y: f64,
}

impl Viewport {
    fn fit(view: &SideView, ground_y: f64) -> Self {
        // Incluye detalles que sobresalen de la longitud nominal, como una
        // rueda de un vehículo propio, al encuadrar sin deformar la silueta.
        let (mut left, mut right, mut top) = (0.0_f64, view.length, view.height);
        for stroke in &view.strokes {
            match stroke {
                Stroke::Path { vertices, .. } => {
                    for &(x, y, _) in vertices {
                        left = left.min(x);
                        right = right.max(x);
                        top = top.max(y);
                    }
                }
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } => {
                    left = left.min(x - radius);
                    right = right.max(x + radius);
                    top = top.max(y + radius);
                }
            }
        }
        let scale = ((WIDTH - MARGIN_X * 2.0) / (right - left)).min((ground_y - MODEL_TOP) / top);
        Self {
            scale,
            origin_x: (WIDTH - (left + right) * scale) * 0.5,
            ground_y,
        }
    }

    fn x(&self, x: f64) -> f64 {
        self.origin_x + x * self.scale
    }

    fn y(&self, height: f64) -> f64 {
        self.ground_y - height * self.scale
    }
}

fn outline_path(viewport: &Viewport, vertices: &[(f64, f64, f64)], closed: bool) -> String {
    let Some(&(x, y, _)) = vertices.first() else {
        return String::new();
    };
    let mut path = format!("M {:.3} {:.3}", viewport.x(x), viewport.y(y));
    let segments = if closed {
        vertices.len()
    } else {
        vertices.len() - 1
    };
    for index in 0..segments {
        let (x, y, bulge) = vertices[index];
        let (next_x, next_y, _) = vertices[(index + 1) % vertices.len()];
        let (end_x, end_y) = (viewport.x(next_x), viewport.y(next_y));
        let chord = (next_x - x).hypot(next_y - y) * viewport.scale;
        if chord <= f64::EPSILON {
            continue;
        }
        if bulge.abs() < 1.0e-8 {
            // Z ya recorre el último tramo cuando su geometría es recta.
            if !closed || index + 1 < segments {
                write!(path, " L {end_x:.3} {end_y:.3}").unwrap();
            }
        } else {
            // bulge = tan(ángulo firmado / 4). El cambio de eje Y de
            // CAD a SVG invierte el sentido de barrido.
            let radius = chord * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
            let large_arc = u8::from(bulge.abs() > 1.0);
            let sweep = u8::from(bulge < 0.0);
            write!(
                path,
                " A {radius:.3} {radius:.3} 0 {large_arc} {sweep} {end_x:.3} {end_y:.3}"
            )
            .unwrap();
        }
    }
    if closed {
        path.push_str(" Z");
    }
    path
}

fn silhouette(svg: &mut String, viewport: &Viewport, view: &SideView) {
    svg.push_str(
        r##"<g id="silueta" fill="none" stroke="#d9e9f4" stroke-linecap="round" stroke-linejoin="round">"##,
    );
    for stroke in &view.strokes {
        match stroke {
            Stroke::Path { vertices, closed } if vertices.len() >= 2 => {
                let d = outline_path(viewport, vertices, *closed);
                let weight = if *closed { 1.10 } else { 0.95 };
                write!(svg, r#"<path d="{d}" stroke-width="{weight}"/>"#).unwrap();
            }
            Stroke::Circle {
                center: (x, y),
                radius,
            } => {
                let radius_px = radius * viewport.scale;
                let outer = (radius - y).abs() < 1.0e-8;
                let (ink, weight) = if outer {
                    ("#d9e9f4", 1.30)
                } else {
                    ("#a9c1d3", 0.94)
                };
                write!(
                    svg,
                    r#"<circle cx="{:.3}" cy="{:.3}" r="{radius_px:.3}" stroke="{ink}" stroke-width="{weight}"/>"#,
                    viewport.x(*x),
                    viewport.y(*y),
                )
                .unwrap();
            }
            _ => {}
        }
    }
    svg.push_str("</g>");
    // El contorno, repasado más grueso sobre los trazos.
    svg.push_str(
        r##"<g id="contorno" fill="none" stroke="#d9e9f4" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">"##,
    );
    for stroke in &view.outline {
        if let Stroke::Path { vertices, closed } = stroke {
            if vertices.len() >= 2 {
                let d = outline_path(viewport, vertices, *closed);
                write!(svg, r#"<path d="{d}"/>"#).unwrap();
            }
        }
    }
    svg.push_str("</g>");
}

fn tick(svg: &mut String, x: f64, y: f64) {
    write!(
        svg,
        r#"<line x1="{x:.2}" x2="{x:.2}" y1="{:.2}" y2="{:.2}"/>"#,
        y - 3.5,
        y + 3.5
    )
    .unwrap();
}

fn axis(svg: &mut String, x1: f64, x2: f64, y: f64) {
    write!(
        svg,
        r#"<line x1="{x1:.2}" x2="{x2:.2}" y1="{y:.2}" y2="{y:.2}"/>"#
    )
    .unwrap();
    tick(svg, x1, y);
    tick(svg, x2, y);
}

fn label(svg: &mut String, value: &str, x: f64, y: f64, font_size: u8) {
    write!(
        svg,
        r#"<text x="{x:.2}" y="{y:.2}" stroke="none" fill="{MEASURE_INK}" font-size="{font_size}" text-anchor="middle">{value}</text>"#
    )
    .unwrap();
}

/// Lo que ocupa `text` con letras de `average` píxeles de ancho: una coma,
/// un punto o un espacio, la mitad.
fn text_width(text: &str, average: f64) -> f64 {
    let letters: f64 = text
        .chars()
        .map(|c| {
            if matches!(c, ',' | '.' | ' ') {
                0.5
            } else {
                1.0
            }
        })
        .sum();
    letters * average
}

fn segment_label(span: f64, metres: f64) -> Option<(String, u8)> {
    let value = decimal(metres);
    let units = format!("{value} m");
    // Reserva bordes libres entre tramos y usa solo la cifra cuando el
    // segmento sea angosto. La ficha siempre incluye el valor con unidad.
    [
        (units, 11, 6.2, 6.0),
        (value.clone(), 11, 6.2, 6.0),
        (value, 9, 5.4, 2.0),
    ]
    .into_iter()
    .find(|(text, _, average_width, margin)| text_width(text, *average_width) + margin <= span)
    .map(|(text, size, _, _)| (text, size))
}

fn canvas(title: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}" role="img" aria-label="{title}">
<rect x="0.5" y="0.5" width="619" height="219" rx="8" fill="#18232d" stroke="#465664"/>"##
    )
}

/// Cámara ortográfica de la biblioteca. Se sombrean las caras de la misma
/// malla que se inserta en el CAD. Sin altura no hay modelo: la vista queda
/// vacía.
pub(crate) fn render_3d(vehicle: &Vehicle) -> String {
    let mut svg = canvas(&tr!("preview", "title-3d"));
    let Some(meshes) = VehicleModel::aligned(vehicle) else {
        svg.push_str("</svg>");
        return svg;
    };
    // Una vista más baja deja ver la cabina bajo la visera y el aparejo de la grúa.
    let elevation = match vehicle.id.as_str() {
        "ficha-minero-cat-777-05"
        | "ficha-minero-cat-798-ac"
        | "ficha-grua-tadano-gr-500exl"
        | "ficha-retroexcavadora-case-580n-s2"
        | "ficha-retroexcavadora-deere-310sl"
        | "ficha-manipulador-manitou-mt-625-h"
        | "ficha-barredora-schmidt-swingo-200"
        | "ficha-moto-yamaha-mt03"
        | "ficha-moto-honda-pcx160"
        | "ficha-moto-honda-crf250l"
        | "ficha-triciclo-honda-gyro-canopy" => 14.0,
        _ => 26.0,
    };
    crate::preview_3d::append_faces(&mut svg, &meshes, elevation);
    svg.push_str("</svg>");
    svg
}

/// Vista superior en la misma escala longitudinal y transversal. La cota
/// de ancho corresponde a la unidad más ancha del conjunto.
pub(crate) fn render_plan(vehicle: &Vehicle) -> String {
    let mut svg = canvas(&tr!("preview", "title-plan"));
    let paths = PlanView::aligned(vehicle);
    let (length, half_span) = paths
        .iter()
        .flat_map(|p| &p.points)
        .fold((0.0_f64, 0.0_f64), |(l, w), &(x, y)| {
            (l.max(-x), w.max(y.abs()))
        });
    if length <= 0.0 || half_span <= 0.0 {
        svg.push_str("</svg>");
        return svg;
    }
    let width = vehicle
        .units
        .iter()
        .map(|u| u.width)
        .fold(0.0_f64, f64::max);
    let scale = (478.0 / length).min(70.0 / half_span);
    let front = (WIDTH - scale * length) * 0.5 - 9.0;
    let middle = 126.0;
    let rear = front + scale * length;
    let dim = rear + 20.0;
    // La línea de eje queda detrás de la carrocería y el contorno se
    // distingue del vidrio, las nervaduras y la sección de los neumáticos.
    write!(svg, r##"<line x1="{:.2}" x2="{:.2}" y1="{middle}" y2="{middle}" stroke="#526b7e" stroke-width="0.8" stroke-dasharray="4 5"/>
<g id="planta" fill="none" stroke-linecap="round" stroke-linejoin="round">"##, front - 16.0, rear + 11.0).unwrap();
    for path in &paths {
        let (ink, weight) = match path.role {
            Role::Body => ("#dfedf6", 1.50),
            Role::Detail => ("#a9c1d3", 0.88),
            Role::Tyre => ("#89aabe", 0.92),
        };
        write!(svg, r#"<path stroke="{ink}" stroke-width="{weight}" d=""#).unwrap();
        for (i, &(x, y)) in path.points.iter().enumerate() {
            let command = if i == 0 { 'M' } else { 'L' };
            write!(
                svg,
                "{command}{:.2} {:.2} ",
                front - x * scale,
                middle + y * scale
            )
            .unwrap();
        }
        if path.closed {
            svg.push('Z');
        }
        svg.push_str(r#""/>"#);
    }
    write!(
        svg,
        r#"</g><g fill="none" stroke="{MEASURE_INK}" stroke-width="0.95" font-family="sans-serif">"#
    )
    .unwrap();
    axis(&mut svg, front, rear, 33.0);
    label(
        &mut svg,
        &tr!("preview", "plan-length", value = decimal(length)),
        (front + rear) / 2.0,
        23.0,
        11,
    );
    write!(svg, r#"<g transform="rotate(90 {dim:.2} {middle})">"#).unwrap();
    let half = width * scale * 0.5;
    axis(&mut svg, dim - half, dim + half, middle);
    label(
        &mut svg,
        &tr!("preview", "plan-width", value = decimal(width)),
        dim,
        middle - 9.0,
        11,
    );
    svg.push_str("</g></g></svg>");
    svg
}

/// SVG autocontenido de la silueta y sus cotas. El alto coincide con el
/// control de biblioteca para que imagen y cotas conserven su escala.
pub(crate) fn render(vehicle: &Vehicle) -> String {
    let view = side_view(vehicle);
    let mut svg = canvas(&tr!("preview", "title-side"));
    let placed = layout(vehicle);
    let Some(first) = placed
        .first()
        .filter(|_| view.length > 0.0 && view.height > 0.0)
    else {
        svg.push_str("</svg>");
        return svg;
    };
    let articulated = placed.len() > 1;
    let ground_y = if articulated {
        GROUND_ARTICULATED
    } else {
        GROUND_RIGID
    };
    let viewport = Viewport::fit(&view, ground_y);
    write!(
        svg,
        r##"<line x1="22" x2="598" y1="{ground_y}" y2="{ground_y}" stroke="#526b7e" stroke-width="1" stroke-dasharray="4 4"/>"##
    )
    .unwrap();
    silhouette(&mut svg, &viewport, &view);

    write!(
        svg,
        r#"<g id="cotas" fill="none" stroke="{MEASURE_INK}" stroke-width="0.95" font-family="sans-serif">"#
    )
    .unwrap();
    let front = viewport.x(0.0);
    let back = viewport.x(view.length);
    axis(&mut svg, front, back, 32.0);
    label(
        &mut svg,
        &tr!("preview", "side-length", value = decimal(view.length)),
        (front + back) * 0.5,
        23.0,
        11,
    );

    let unit = first.unit;
    let steer = unit
        .steer_axle
        .as_ref()
        .map_or(unit.front_overhang, |axle| axle.position);
    let rear = unit.rear_axle.position;
    let y = ground_y + 16.0;
    let first_back = viewport.x(unit.length);
    axis(&mut svg, front, first_back, y);
    tick(&mut svg, viewport.x(steer), y);
    tick(&mut svg, viewport.x(rear), y);
    for (a, b) in [(0.0, steer), (steer, rear), (rear, unit.length)] {
        let (xa, xb) = (viewport.x(a), viewport.x(b));
        if let Some((value, size)) = segment_label(xb - xa, b - a) {
            label(&mut svg, &value, (xa + xb) * 0.5, y + 14.0, size);
        }
    }

    // Los voladizos de la primera unidad se acotan hasta su propio final.
    // Las distancias de las unidades arrastradas usan el enganche, que
    // puede quedar por delante del final de la unidad anterior.
    if articulated {
        let mut previous_end = f64::NEG_INFINITY;
        for pair in placed.windows(2) {
            let [tractor, trailer] = pair else { continue };
            if let Some(hitch) = tractor.hitch {
                let axle = trailer.front + trailer.unit.rear_axle.position;
                let (a, b) = (viewport.x(hitch), viewport.x(axle));
                if b > a && a >= previous_end {
                    axis(&mut svg, a, b, 198.0);
                    previous_end = b;
                    let measurement =
                        tr!("preview", "hitch-to-axle", value = decimal(axle - hitch));
                    // Unos troncos no llevan eje: la cota va de un soporte al
                    // otro, sin nombre.
                    if !trailer.unit.is_load() && text_width(&measurement, 6.2) + 6.0 <= b - a {
                        label(&mut svg, &measurement, (a + b) * 0.5, 212.0, 11);
                    } else if let Some((short, size)) = segment_label(b - a, axle - hitch) {
                        label(&mut svg, &short, (a + b) * 0.5, 212.0, size);
                    }
                }
            }
        }
    }
    svg.push_str("</g></svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use steerline_engine::library::builtin;

    fn vehicle(id: &str) -> Vehicle {
        builtin().into_iter().find(|v| v.id == id).unwrap()
    }

    fn outlines(svg: &str) -> &str {
        group(svg, "silueta")
    }

    fn group<'a>(svg: &'a str, id: &str) -> &'a str {
        svg.split_once(&format!(r#"id="{id}""#))
            .unwrap_or_else(|| panic!("sin el grupo {id}"))
            .1
            .split_once("</g>")
            .unwrap()
            .0
    }

    #[test]
    fn renders_the_actual_auris_strokes_and_its_dimensions() {
        let auris = vehicle("ficha-automovil-toyota-auris");
        let svg = render(&auris);
        let drawn = outlines(&svg);
        let view = side_view(&auris);
        let paths = view
            .strokes
            .iter()
            .filter(|stroke| matches!(stroke, Stroke::Path { vertices, .. } if vertices.len() >= 2))
            .count();
        let circles = view
            .strokes
            .iter()
            .filter(|stroke| matches!(stroke, Stroke::Circle { .. }))
            .count();
        assert_eq!(drawn.matches("<path ").count(), paths);
        assert_eq!(drawn.matches("<circle ").count(), circles);
        // Y el contorno, repasado encima.
        assert!(!view.outline.is_empty());
        assert_eq!(
            group(&svg, "contorno").matches("<path ").count(),
            view.outline.len()
        );
        assert!(
            paths > 12,
            "the commercial profile has its detailed strokes"
        );
        for dimension in ["Largo total: 4,22 m", "0,89 m", "2,60 m", "0,73 m"] {
            assert!(svg.contains(dimension), "{dimension}");
        }
        let yaris = render(&vehicle("ficha-automovil-toyota-yaris-2022"));
        assert_ne!(drawn, outlines(&yaris));
    }

    #[test]
    fn articulated_total_subtracts_overlap_and_preserves_trailer_positions() {
        let tractor = vehicle("aashto-wb-12");
        let svg = render(&tractor);
        assert!(svg.contains("Largo total: 13,87 m"));
        assert!(svg.contains("Enganche a eje: 7,77 m"));
        // Las tres cotas del tracto llevan su cifra: el voladizo delantero, el
        // más angosto, la distancia entre ejes y el voladizo trasero.
        for label in [">0,92</text>", ">3,81 m</text>", ">1,35</text>"] {
            assert!(svg.contains(label), "{label}");
        }
        assert!(!svg.contains("16,13 m"));

        let view = side_view(&tractor);
        let viewport = Viewport::fit(&view, GROUND_ARTICULATED);
        let last = layout(&tractor).pop().unwrap();
        for axle in last.drawing_axles() {
            assert!(outlines(&svg).contains(&format!(r#"cx="{:.3}""#, viewport.x(axle))));
        }
    }

    #[test]
    fn preserves_arc_sweep_large_arcs_and_the_closing_segment() {
        let viewport = Viewport {
            scale: 2.0,
            origin_x: 10.0,
            ground_y: 20.0,
        };
        let vertices = [(0.0, 0.0, 1.0), (4.0, 0.0, -2.0), (4.0, 4.0, 1.0)];
        let path = outline_path(&viewport, &vertices, true);
        assert_eq!(
            path,
            "M 10.000 20.000 A 4.000 4.000 0 0 0 18.000 20.000 A 5.000 5.000 0 1 1 18.000 12.000 A 5.657 5.657 0 0 0 10.000 20.000 Z"
        );
    }

    #[test]
    fn without_a_height_the_3d_view_is_empty() {
        let mut auris = vehicle("ficha-automovil-toyota-auris");
        assert!(render_3d(&auris).contains(r#"id="modelo-3d""#));
        auris.units[0].height = None;
        let svg = render_3d(&auris);
        assert!(!svg.contains(r#"id="modelo-3d""#), "{svg}");
        assert!(!svg.contains("<text"), "{svg}");
        assert!(svg.ends_with("</svg>"), "{svg}");
    }

    #[test]
    fn narrow_dimensions_compact_their_labels() {
        assert_eq!(segment_label(20.0, 0.92), None);
        assert_eq!(segment_label(24.0, 0.92), Some(("0,92".into(), 9)));
        assert_eq!(segment_label(34.0, 0.92), Some(("0,92".into(), 11)));
        assert_eq!(segment_label(50.0, 0.92), Some(("0,92 m".into(), 11)));
    }
}
