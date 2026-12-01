//! Dibujo propio de la vista lateral del Mercedes-Benz Unimog U 5023 con el
//! VARUS de Schlingmann, el único vehículo de la biblioteca sin ficha de
//! forma. Se conserva hasta que la tenga; entonces su vista pasará a ser la
//! de su modelo 3D. El largo y los ejes son los de su perfil.

use super::{Pen, Placed};
use crate::Vehicle;

/// El id del Unimog en la biblioteca.
const ID: &str = "ficha-bomberos-unimog-u5023-varus";

/// Si `vehicle` conserva el dibujo del Unimog en vez de la vista de su
/// modelo 3D: el vehículo de ese id, de una unidad, mientras no tenga ficha
/// de forma (su modelo 3D es la carrocería genérica de un camión rígido).
pub(super) fn keeps_drawing(vehicle: &Vehicle) -> bool {
    vehicle.id == ID && vehicle.units.len() == 1 && crate::model_3d::spec::for_vehicle(ID).is_none()
}

/// Dibuja el Unimog en su unidad, `p`.
pub(super) fn draw(pen: &mut Pen, p: &Placed<'_>) {
    let mut art = Art::new(pen, p, 3.30, 1.189 / 2.0);
    forest_pumper(&mut art);
}

fn forest_pumper(art: &mut Art<'_>) {
    // Capó corto, doble cabina y paso para los neumáticos todoterreno.
    art.body(
        "M 0 277 V 374 L 32 391 L 38 546 Q 46 570 67 577 L 148 604 \
         L 192 808 Q 199 840 222 848 H 454 Q 471 847 478 824 V 284",
        277.0,
    );
    art.path(
        "M 0 351 H 68 M 40 465 H 78 V 499 H 41 Z M 58 551 L 153 577 \
         M 173 604 L 207 793 Q 210 807 224 808 H 301 V 601 Z \
         M 330 609 V 805 H 446 Q 455 803 456 790 V 611 Z \
         M 307 819 V 390 L 281 317 H 252 M 321 815 V 335 H 459 V 820 \
         M 276 573 H 295 M 427 578 H 450 M 252 287 H 427 V 301 H 252 Z \
         M 259 243 H 419 V 255 H 259 Z",
    );
    // Protecciones de cabina y monitor manual en posición de transporte.
    art.path(
        "M 28 531 L 40 601 L 143 632 L 193 839 Q 200 856 217 860 H 464 \
         M 219 861 L 224 902 H 252 L 255 860 M 347 854 H 435 V 867 H 347 Z \
         M 219 904 L 216 945 L 150 969 L 128 958 L 126 980 L 151 1000 L 231 973 \
         L 255 943 L 248 929 L 234 937 V 904 Z",
    );
    // Módulo de agua con persiana lateral, cajones de techo y escalera trasera.
    art.body(
        "M 491 333 V 847 L 506 875 H 965 L 985 853 V 412 L 1000 385 V 333",
        333.0,
    );
    art.path(
        "M 512 856 H 965 M 539 872 V 943 H 916 L 927 929 V 873 Z \
         M 529 490 V 809 H 749 V 490 Z M 533 503 H 745 \
         M 542 541 H 738 M 542 593 H 738 M 542 645 H 738 M 542 697 H 738 M 542 749 H 738 \
         M 507 462 H 966 M 761 839 V 481 M 775 791 H 946 M 949 478 V 807 \
         M 963 438 V 790 M 979 439 V 785 M 965 500 H 977 M 965 560 H 977 \
         M 965 620 H 977 M 965 680 H 977 M 965 740 H 977",
    );
    art.path(
        "M 37 407 L 40 432 Q 46 444 57 444 H 93 L 91 421 Q 89 412 79 412 Z \
         M 526 496 L 526 794 Q 526 819 539 822 H 737 Q 754 819 754 798 V 496 \
         M 781 529 V 722 L 798 748 H 919 Q 932 746 932 730 V 528 Z",
    );
    art.fender_trim();
    art.heavy_wheels(8);
}

type Point = (f64, f64);
type Vertex = (f64, f64, f64);
const CURVE_TOLERANCE: f64 = 0.0018;
const WHEEL_CLEARANCE: f64 = 0.035;
const TRIM_CLEARANCE: f64 = 0.058;

struct Art<'a> {
    pen: &'a mut Pen,
    len: f64,
    height: f64,
    tyre: f64,
    axle_x: Vec<f64>,
    openings: Vec<(f64, f64)>,
}

impl<'a> Art<'a> {
    fn new(pen: &'a mut Pen, p: &Placed<'_>, height: f64, tyre: f64) -> Self {
        let len = p.unit.length;
        let axle_x = p
            .drawing_axles()
            .into_iter()
            .map(|x| x / len * 1000.0)
            .collect();
        Self {
            pen,
            len,
            height,
            tyre,
            axle_x,
            openings: Vec::new(),
        }
    }

    /// Draw the upper path from front sill to rear sill. Close it with the
    /// lower body and cut the wheel openings at the actual longitudinal axles.
    fn body(&mut self, upper: &str, sill_y: f64) {
        let mut upper = self.paths(upper);
        assert_eq!(upper.len(), 1, "outline must consist of a single path");
        let (mut vertices, closed) = upper.pop().unwrap();
        assert!(
            !closed && vertices.len() >= 2,
            "outline must leave the sill open"
        );
        let sill = sill_y * self.height / 1000.0;
        let from = vertices[0].0;
        let to = vertices.last().unwrap().0;
        let Some((half, bulge)) = arch(self.tyre, WHEEL_CLEARANCE, sill) else {
            self.pen.path(&vertices, true);
            return;
        };
        let mut previous = to;
        for &fraction in self.axle_x.iter().rev() {
            let x = fraction * self.len / 1000.0;
            if x - half > from && x + half < previous {
                // We traverse the underside from tail to nose, so the top
                // arc of each opening runs counter-clockwise.
                vertices.push((x + half, sill, bulge));
                vertices.push((x - half, sill, 0.0));
                self.openings.push((x, sill));
                previous = x - half;
            }
        }
        self.pen.path(&vertices, true);
    }

    /// Absolute plot coordinates on a 1000×1000 drafting grid, with Y upwards.
    /// Supported commands are M, L, H, V, Q, C and Z, with an explicit letter
    /// for each segment. Curves are flattened in metres for CAD and previews.
    fn path(&mut self, source: &str) {
        for (vertices, closed) in self.paths(source) {
            self.pen.path(&vertices, closed);
        }
    }

    fn paths(&self, source: &str) -> Vec<(Vec<Vertex>, bool)> {
        let mut tokens = source
            .split(|c: char| c.is_ascii_whitespace() || c == ',')
            .filter(|token| !token.is_empty());
        let mut paths = Vec::new();
        let mut points = Vec::new();
        let mut current = (0.0, 0.0);
        while let Some(command) = tokens.next() {
            let number = |tokens: &mut dyn Iterator<Item = &str>| -> f64 {
                let token = tokens.next().expect("coordinate after drawing command");
                token
                    .parse()
                    .unwrap_or_else(|_| panic!("invalid side-view coordinate {token:?}"))
            };
            let point = |tokens: &mut dyn Iterator<Item = &str>| -> Point {
                (
                    number(tokens) * self.len / 1000.0,
                    number(tokens) * self.height / 1000.0,
                )
            };
            current = match command {
                "M" => {
                    finish(&mut paths, &mut points, false);
                    let p = point(&mut tokens);
                    points.push(p);
                    p
                }
                "L" | "H" | "V" => {
                    let p = match command {
                        "L" => point(&mut tokens),
                        "H" => (number(&mut tokens) * self.len / 1000.0, current.1),
                        _ => (current.0, number(&mut tokens) * self.height / 1000.0),
                    };
                    points.push(p);
                    p
                }
                "Q" => {
                    let control = point(&mut tokens);
                    let end = point(&mut tokens);
                    flatten(
                        [
                            current,
                            two_thirds(current, control),
                            two_thirds(end, control),
                            end,
                        ],
                        &mut points,
                        0,
                    );
                    end
                }
                "C" => {
                    let c1 = point(&mut tokens);
                    let c2 = point(&mut tokens);
                    let end = point(&mut tokens);
                    flatten([current, c1, c2, end], &mut points, 0);
                    end
                }
                "Z" => {
                    finish(&mut paths, &mut points, true);
                    current
                }
                _ => panic!("invalid side-view drawing command {command:?}"),
            };
        }
        finish(&mut paths, &mut points, false);
        paths
    }

    /// Follow the actual arches with a second, finer seam.
    fn fender_trim(&mut self) {
        for &(x, sill) in &self.openings {
            let end_y = sill + 0.012;
            if let Some((half, bulge)) = arch(self.tyre, TRIM_CLEARANCE, end_y) {
                self.pen
                    .path(&[(x - half, end_y, -bulge), (x + half, end_y, 0.0)], false);
            }
        }
    }

    /// Heavy wheels on every drawn axle: the tyre, the rim and the hub, with
    /// `vents` openings around the disc.
    fn heavy_wheels(&mut self, vents: u8) {
        for &fraction in &self.axle_x {
            let x = fraction * self.len / 1000.0;
            self.pen.wheel(x, self.tyre, true);
            let rim =
                |a: f64, f: f64| (x + self.tyre * f * a.cos(), self.tyre * (1.0 + f * a.sin()));
            self.pen.poly(
                &(0..40)
                    .map(|i| rim(f64::from(i) * std::f64::consts::TAU / 40.0, 0.83))
                    .collect::<Vec<_>>(),
                true,
            );
            for i in 0..vents {
                let a = f64::from(i) * std::f64::consts::TAU / f64::from(vents);
                self.pen.poly(
                    &[
                        rim(a - 0.09, 0.44),
                        rim(a - 0.115, 0.55),
                        rim(a + 0.105, 0.55),
                        rim(a + 0.09, 0.44),
                    ],
                    true,
                );
            }
        }
    }
}

fn arch(tyre: f64, clearance: f64, sill: f64) -> Option<(f64, f64)> {
    let r = tyre + clearance;
    let dy = sill - tyre;
    if dy.abs() >= r {
        return None;
    }
    let half = (r * r - dy * dy).sqrt();
    let sweep = std::f64::consts::PI - 2.0 * dy.atan2(half);
    Some((half, (sweep / 4.0).tan()))
}

fn finish(paths: &mut Vec<(Vec<Vertex>, bool)>, points: &mut Vec<Point>, closed: bool) {
    let points = std::mem::take(points);
    if points.len() >= if closed { 3 } else { 2 } {
        paths.push((
            points.into_iter().map(|(x, y)| (x, y, 0.0)).collect(),
            closed,
        ));
    }
}

fn two_thirds((x, y): Point, (cx, cy): Point) -> Point {
    (x + (cx - x) * (2.0 / 3.0), y + (cy - y) * (2.0 / 3.0))
}

fn midpoint(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

fn line_distance(p: Point, a: Point, b: Point) -> f64 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let d2 = dx * dx + dy * dy;
    if d2 <= f64::EPSILON {
        return (p.0 - a.0).hypot(p.1 - a.1);
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / d2).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn flatten([a, b, c, d]: [Point; 4], points: &mut Vec<Point>, depth: u8) {
    if depth == 9 || line_distance(b, a, d).max(line_distance(c, a, d)) <= CURVE_TOLERANCE {
        points.push(d);
        return;
    }
    let ab = midpoint(a, b);
    let bc = midpoint(b, c);
    let cd = midpoint(c, d);
    let left = midpoint(ab, bc);
    let right = midpoint(bc, cd);
    let center = midpoint(left, right);
    flatten([a, ab, left, center], points, depth + 1);
    flatten([center, right, cd, d], points, depth + 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_subdivision_follows_both_turns_and_the_exact_endpoint() {
        let mut points = vec![(0.0, 0.0)];
        flatten(
            [(0.0, 0.0), (1.0, 1.0), (2.0, -1.0), (3.0, 0.0)],
            &mut points,
            0,
        );
        assert_eq!(points.last(), Some(&(3.0, 0.0)));
        assert!(points.iter().any(|&(_, y)| y > 0.28));
        assert!(points.iter().any(|&(_, y)| y < -0.28));
    }

    #[test]
    fn the_arch_passes_above_the_physical_tyre() {
        let tyre = 0.35;
        let sill = 0.24;
        let (half, bulge) = arch(tyre, WHEEL_CLEARANCE, sill).unwrap();
        assert!((sill + half * bulge - (2.0 * tyre + WHEEL_CLEARANCE)).abs() < 1e-12);
    }
}
