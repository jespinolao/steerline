//! Trazado de la vista en planta. Cada unidad se dibuja en su propio
//! sistema de coordenadas, con las medidas de la biblioteca en metros.

use crate::{
    kinematics::{aligned_units, articulation_steer, Frame, Pole, UnitPose},
    side_view::{front_group, rear_group},
    sweep::outline_local,
    Axle, RearSteering, Silhouette, Unit, Vehicle,
};

mod models;

pub(crate) use models::{
    boat_windshield, car_cabin, on_tracks, pickup_cabin, reach_stacker_container,
    reach_stacker_flank, tyre_diameters, van_cab,
};

type Point = (f64, f64);

/// Semiancho de la lanza de un remolque en su frente, en fracciones del
/// ancho del remolque: la V que va del frente al enganche, en planta y en
/// su modelo 3D (`pesado::Part::Lanza`).
pub(crate) const DRAWBAR_SPREAD: f64 = 0.23;

/// La lanza de un remolque de `width` metros de ancho en la postura `pose`, con el
/// frente `front` metros por delante de su eje: del frente de su caja al enganche
/// `pivot` y de vuelta. `None` si no sale de la caja.
pub(crate) fn drawbar(pivot: Point, pose: UnitPose, front: f64, width: f64) -> Option<[Point; 3]> {
    let (x, y) = pose.world_point(front, 0.0);
    let (s, c) = pose.heading.sin_cos();
    let ahead = (pivot.0 - x) * c + (pivot.1 - y) * s;
    let side = width * DRAWBAR_SPREAD;
    let corner = |left: f64| pose.world_point(front, left);
    (ahead > 1e-6).then(|| [corner(side), pivot, corner(-side)])
}

/// Semiancho (m) de una lanza telescópica (`RearSteering::Reach`), en planta y
/// en el modelo 3D.
pub(crate) const POLE_HALF: f64 = 0.08;

/// Semiancho (m) del acoplador de la lanza de un remolque, en planta y en su
/// modelo 3D (`pesado::Part::Lanza`).
pub(crate) const DRAWBAR_COUPLER: f64 = 0.06;

/// Largo (m) del acoplador de una lanza que va `reach` m del enganche al
/// frente de la caja de su remolque, en planta y en su modelo 3D: 0,30 m,
/// como el de un remolque liviano; en una lanza de menos de 0,75 m, el 40 %
/// de ella, para que tras él quede a la vista el resto.
pub(crate) fn drawbar_coupler(reach: f64) -> f64 {
    (reach * 0.4).min(0.30)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Body,
    Detail,
    Tyre,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanPath {
    pub points: Vec<Point>,
    pub closed: bool,
    pub role: Role,
}

struct UnitPlan {
    length: f64,
    width: f64,
    rear: f64,
    /// Posición del eje direccional, desde el frente, si lo hay.
    front: Option<f64>,
    hitch: Option<f64>,
    rear_tyres_start: usize,
    manual_steer: f64,
    /// Cuánto giran sus ejes traseros por la articulación
    /// (`RearSteering::ByArticulation`), si giran con ella.
    articulation_ratio: Option<f64>,
    paths: Vec<PlanPath>,
    /// Lo que pide su modelo (`Sketch::front_frame_to`).
    front_reach: Option<f64>,
}

/// Dibujo local preparado una vez para ubicarlo en varias posturas.
pub struct PlanView {
    units: Vec<UnitPlan>,
    /// Las lanzas telescópicas (`RearSteering::Reach`).
    poles: Vec<Pole>,
    bellows: bool,
    rear_only: bool,
    /// Con la unión declarada, hasta dónde la planta de la primera unidad va
    /// con el bastidor delantero (`Frame::halves`), desde su frente: hasta la
    /// unión o, si su modelo lo pide, más atrás (`Sketch::front_frame_to`).
    split: Option<f64>,
    counterphase_ratio: f64,
}

impl PlanView {
    pub fn new(vehicle: &Vehicle) -> Self {
        let units: Vec<UnitPlan> = vehicle
            .units
            .iter()
            .enumerate()
            .map(|(index, u)| {
                let mut sketch = Sketch::new(u);
                let own_plan = !u.body.is_empty() && !models::follows_body_plan(vehicle, index);
                if u.corner_chamfer > 0.0 || own_plan {
                    // El chaflán declarado por el usuario es parte de la
                    // carrocería de cálculo, también en la vista en planta,
                    // y una planta de rectángulos sin dibujo propio se dibuja
                    // con su contorno.
                    let outline = outline_local(u)
                        .into_iter()
                        .map(|(ahead, left)| (u.rear_axle.position - ahead, left))
                        .collect();
                    sketch.paths.push(PlanPath {
                        points: outline,
                        closed: true,
                        role: Role::Body,
                    });
                } else {
                    models::body(&mut sketch, vehicle, index);
                }
                let (front_diameter, rear_diameter) = models::tyre_diameters(vehicle, index);
                // Un antetren convertidor lleva los neumáticos de los
                // remolques, sin el tope gráfico de una unidad corta: el de
                // dos ejes de la SCT, de 4,05 m, los dibujaría más chicos.
                let true_size = models::true_size_tyres(vehicle)
                    || models::is_farm_tractor(vehicle, index)
                    || crate::side_view::is_converter_dolly(vehicle.catalogue_id(), index);
                if let Some(axle) = &u.steer_axle {
                    sketch.tyres(
                        axle,
                        front_group(&vehicle.id, index),
                        front_diameter,
                        true_size,
                    );
                }
                let rear_tyres_start = sketch.paths.len();
                // Una carga sobre soportes no lleva ruedas.
                if !u.is_load() {
                    sketch.tyres(
                        &u.rear_axle,
                        rear_group(&vehicle.id, index),
                        rear_diameter,
                        true_size,
                    );
                }
                UnitPlan {
                    length: u.length,
                    width: u.width,
                    rear: u.rear_axle.position,
                    front: u.steer_axle.as_ref().map(|a| a.position),
                    hitch: u.hitch_from_rear_axle,
                    rear_tyres_start,
                    manual_steer: u.manual_rear_steer(),
                    articulation_ratio: match u.rear_steering {
                        Some(RearSteering::ByArticulation { ratio }) => Some(ratio),
                        _ => None,
                    },
                    paths: sketch.paths,
                    front_reach: sketch.front_reach,
                }
            })
            .collect();
        let split = vehicle.declared_joint().map(|(front_arm, _)| {
            let joint = vehicle.units[0].front_overhang + front_arm;
            units[0].front_reach.map_or(joint, |reach| reach.max(joint))
        });
        Self {
            units,
            poles: Pole::all(vehicle),
            bellows: vehicle.silhouette_kind() == Silhouette::BusArticulado,
            rear_only: vehicle.is_rear_only(),
            split,
            counterphase_ratio: if vehicle.is_skid_steer() {
                0.0
            } else {
                vehicle.rear_steer_ratio()
            },
        }
    }

    /// Planta local de la unidad, con x positivo desde el frente hacia la cola.
    pub(crate) fn unit_paths(&self, index: usize) -> &[PlanPath] {
        &self.units[index].paths
    }

    /// Con la unión declarada, hasta dónde la planta de la primera unidad va
    /// con el bastidor delantero, desde su frente.
    pub(crate) fn split(&self) -> Option<f64> {
        self.split
    }

    /// Vista alineada, con el frente en x=0 y la cola en x negativo.
    pub fn aligned(vehicle: &Vehicle) -> Vec<PlanPath> {
        Self::new(vehicle).at(&aligned_units(vehicle))
    }

    /// Dibuja las unidades en las posturas del motor, incluido cada enganche.
    pub fn at(&self, units: &[UnitPose]) -> Vec<PlanPath> {
        self.draw(units, 0.0, &[])
    }

    /// Planta en una postura de simulación, con los ángulos equivalentes de
    /// los ejes equipados con dirección trasera y, en articulación central
    /// con la unión declarada, cada bastidor en su postura (`Frame::halves`).
    pub fn at_frame(&self, frame: &Frame) -> Vec<PlanPath> {
        self.draw(&frame.units, frame.steer, &frame.halves)
    }

    fn draw(&self, units: &[UnitPose], front_steer: f64, halves: &[UnitPose]) -> Vec<PlanPath> {
        debug_assert_eq!(
            self.units.len(),
            units.len(),
            "planta: falta una postura de unidad"
        );
        if self.units.len() != units.len() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (index, (unit, &pose)) in self.units.iter().zip(units).enumerate() {
            let (front_angle, rear_angle) = if index == 0 && self.rear_only {
                (0.0, -front_steer)
            } else if index == 0 && self.counterphase_ratio != 0.0 {
                (
                    front_steer,
                    -(self.counterphase_ratio * front_steer.tan()).atan(),
                )
            } else if let (Some(ratio), Some(lead)) =
                (unit.articulation_ratio, index.checked_sub(1))
            {
                let bend = units[lead].heading - pose.heading;
                (0.0, articulation_steer(ratio, bend))
            } else {
                // El eje delantero de un remolque guiado por una lanza.
                let mut guides = self.poles.iter().filter(|pole| pole.trailer() == index);
                let guided = guides.next().and_then(|pole| pole.steer(units));
                (guided.unwrap_or(0.0), unit.manual_steer)
            };
            out.extend(unit.paths.iter().enumerate().map(|(i, path)| {
                let angle = if i < unit.rear_tyres_start {
                    front_angle
                } else {
                    rear_angle
                };
                let split = match (unit.front, self.split) {
                    (Some(front), Some(split)) if index == 0 && halves.len() == 2 => {
                        Some((front, split))
                    }
                    _ => None,
                };
                let points = if let Some((front, split)) = split {
                    // Cada bastidor real lleva su parte de la planta y sus
                    // ruedas, fijas en él: cada neumático entero con el
                    // bastidor de su eje (los delanteros del tándem de una
                    // motoniveladora empiezan por delante de la unión).
                    let tyre_in_front =
                        (path.role == Role::Tyre).then_some(i < unit.rear_tyres_start);
                    path.points
                        .iter()
                        .map(|&(x, y)| {
                            if tyre_in_front.unwrap_or(x <= split) {
                                halves[0].world_point(front - x, y)
                            } else {
                                halves[1].world_point(unit.rear - x, y)
                            }
                        })
                        .collect()
                } else if path.role == Role::Tyre && angle != 0.0 {
                    // tyres() almacena cuatro esquinas. Se conserva el centro
                    // de la rueda al girar sobre su propio eje de dirección.
                    let cx = (path.points[0].0 + path.points[2].0) * 0.5;
                    let cy = (path.points[0].1 + path.points[2].1) * 0.5;
                    let (s, c) = angle.sin_cos();
                    path.points
                        .iter()
                        .map(|&(x, y)| {
                            let (ahead, left) = (cx - x, y - cy);
                            pose.world_point(
                                unit.rear - cx + ahead * c - left * s,
                                cy + ahead * s + left * c,
                            )
                        })
                        .collect()
                } else {
                    path.points
                        .iter()
                        .map(|&(x, y)| pose.world_point(unit.rear - x, y))
                        .collect()
                };
                PlanPath {
                    points,
                    closed: path.closed,
                    role: path.role,
                }
            }));

            if let (Some(hitch), Some(next)) = (unit.hitch, self.units.get(index + 1)) {
                if self.bellows {
                    draw_bellows(&mut out, unit, pose, next, units[index + 1]);
                } else {
                    // El punto está en el eje del enganche. Los brazos de un
                    // remolque se dibujan solo donde salen de su carrocería.
                    let pivot = pose.world_point(-hitch, 0.0);
                    let arms = drawbar(pivot, units[index + 1], next.rear, next.width);
                    out.extend(arms.map(|arms| PlanPath {
                        points: arms.to_vec(),
                        closed: false,
                        role: Role::Detail,
                    }));
                    let radius = (unit.width * 0.06).min(unit.length * 0.07);
                    out.push(PlanPath {
                        points: (0..16)
                            .map(|i| {
                                let angle = f64::from(i) * std::f64::consts::TAU / 16.0;
                                (
                                    pivot.0 + radius * angle.cos(),
                                    pivot.1 + radius * angle.sin(),
                                )
                            })
                            .collect(),
                        closed: true,
                        role: Role::Detail,
                    });
                }
            }
        }
        // Cada lanza, bajo la carga, de su enganche al eje que guía.
        let poles = self.poles.iter().filter_map(|pole| pole.ends(units));
        out.extend(poles.map(|ends| PlanPath {
            points: Pole::bar(ends, POLE_HALF, [0.0, 1.0]).to_vec(),
            closed: true,
            role: Role::Detail,
        }));
        out
    }
}

fn draw_bellows(
    out: &mut Vec<PlanPath>,
    unit: &UnitPlan,
    pose: UnitPose,
    next: &UnitPlan,
    next_pose: UnitPose,
) {
    let sides = |side: f64| {
        (
            pose.world_point(unit.rear - unit.length, side * unit.width * 0.40),
            next_pose.world_point(next.rear, side * next.width * 0.40),
        )
    };
    let (left, next_left) = sides(1.0);
    let (right, next_right) = sides(-1.0);
    out.push(PlanPath {
        points: vec![left, next_left, next_right, right],
        closed: true,
        role: Role::Detail,
    });
    for i in 1..6 {
        let t = f64::from(i) / 6.0;
        out.push(PlanPath {
            points: vec![lerp(left, next_left, t), lerp(right, next_right, t)],
            closed: false,
            role: Role::Detail,
        });
    }
}

fn lerp(a: Point, b: Point, t: f64) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// Las formas de catálogo se expresan en fracciones del largo y del
/// semiancho de la unidad. Solo la sección de neumático es métrica.
struct Sketch<'a> {
    unit: &'a Unit,
    paths: Vec<PlanPath>,
    /// Hasta dónde, en metros desde el frente, la planta va con el bastidor
    /// delantero, si pasa de la unión (`front_frame_to`).
    front_reach: Option<f64>,
}

impl<'a> Sketch<'a> {
    fn new(unit: &'a Unit) -> Self {
        Self {
            unit,
            paths: Vec::new(),
            front_reach: None,
        }
    }

    /// Con la unión declarada, la planta hasta `x` (fracción del largo) va
    /// con el bastidor delantero aunque quede detrás de la unión: lo que ese
    /// bastidor lleva por encima de ella.
    fn front_frame_to(&mut self, x: f64) {
        self.front_reach = Some(self.unit.length * x);
    }

    fn shape(&mut self, points: impl IntoIterator<Item = Point>, closed: bool, role: Role) {
        self.paths.push(PlanPath {
            points: points
                .into_iter()
                .map(|(x, y)| (self.unit.length * x, self.unit.width * 0.5 * y))
                .collect(),
            closed,
            role,
        });
    }

    fn line(&mut self, points: &[Point]) {
        self.shape(points.iter().copied(), false, Role::Detail);
    }

    fn pair(&mut self, points: &[Point]) {
        self.line(points);
        self.shape(points.iter().map(|&(x, y)| (x, -y)), false, Role::Detail);
    }

    /// Flancos simétricos con remates redondeados y estaciones extremas
    /// exactas. La interpolación se mantiene entre las cotas vecinas.
    fn shell(&mut self, stations: &[Point], role: Role) {
        let mut flank = vec![stations[0]];
        for (index, window) in stations.windows(2).enumerate() {
            let [a, b] = [window[0], window[1]];
            let count = if (a.1 - b.1).abs() < 1e-8 { 1 } else { 6 };
            for step in 1..=count {
                let t = f64::from(step) / f64::from(count);
                let v = if index == 0 {
                    (t * (2.0 - t)).sqrt()
                } else if index + 2 == stations.len() {
                    1.0 - (1.0 - t * t).sqrt()
                } else {
                    t * t * (3.0 - 2.0 * t)
                };
                flank.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * v));
            }
        }
        self.shape(
            flank
                .iter()
                .copied()
                .chain(flank.iter().rev().map(|&(x, y)| (x, -y))),
            true,
            role,
        );
    }

    fn rect(&mut self, a: f64, b: f64, left: f64, right: f64) {
        self.shape(
            [(a, left), (b, left), (b, right), (a, right)],
            true,
            Role::Detail,
        );
    }

    /// Los neumáticos del eje, del ancho de su sección y, de largo, su
    /// diámetro. Salvo en tamaño real (`true_size`), el largo no pasa de una
    /// fracción del largo de la unidad.
    fn tyres(&mut self, axle: &Axle, offsets: &[f64], diameter: f64, true_size: bool) {
        let max_frac = if self.unit.steer_axle.is_none() && self.unit.length < 3.5 {
            0.37
        } else if axle.track == 0.0 && axle.tyre_width > 1.0 {
            0.315
        } else {
            0.22
        };
        let half = if true_size {
            diameter / 2.0
        } else {
            diameter.min(self.unit.length * max_frac) / 2.0
        };
        let offsets = if offsets
            .iter()
            .all(|d| (half..=self.unit.length - half).contains(&(axle.position + d)))
        {
            offsets
        } else {
            &[0.0]
        };
        for &offset in offsets {
            let centre = axle.position + offset;
            let front = (centre - half).max(0.0);
            let back = (centre + half).min(self.unit.length);
            if (back - front).abs() < f64::EPSILON {
                continue;
            }
            if axle.track == 0.0 {
                let half_w = axle.tyre_width * 0.5;
                self.paths.push(PlanPath {
                    points: vec![
                        (front, -half_w),
                        (front, half_w),
                        (back, half_w),
                        (back, -half_w),
                    ],
                    closed: true,
                    role: Role::Tyre,
                });
                continue;
            }
            let inner = axle.track * 0.5 - axle.tyre_width * 0.5;
            let outer = axle.outer_edge();
            for sign in [-1.0, 1.0] {
                self.paths.push(PlanPath {
                    points: vec![
                        (front, sign * inner),
                        (front, sign * outer),
                        (back, sign * outer),
                        (back, sign * inner),
                    ],
                    closed: true,
                    role: Role::Tyre,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        kinematics::simulate,
        library::builtin,
        path::{Path, Pose, Segment},
        side_view::{side_view, straight_length, Stroke},
        sweep,
    };

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-8
    }

    #[test]
    fn every_catalogue_body_matches_its_length_and_width() {
        for vehicle in builtin() {
            let plan = PlanView::new(&vehicle);
            for (u, p) in vehicle.units.iter().zip(&plan.units) {
                let body: Vec<_> = p.paths.iter().filter(|p| p.role == Role::Body).collect();
                assert!(!body.is_empty(), "{}", vehicle.id);
                let mut bounds = [
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                ];
                for &(x, y) in body.iter().flat_map(|p| &p.points) {
                    bounds = [
                        bounds[0].min(x),
                        bounds[1].max(x),
                        bounds[2].min(y),
                        bounds[3].max(y),
                    ];
                }
                let [a, b, l, r] = bounds;
                assert!(
                    close(a, 0.0)
                        && close(b, u.length)
                        && close(l, -u.width / 2.0)
                        && close(r, u.width / 2.0),
                    "{} {bounds:?}",
                    vehicle.id,
                );
                assert!(
                    p.paths.iter().any(|p| p.role == Role::Detail),
                    "{}",
                    vehicle.id
                );
                // Unos troncos sobre dos soportes no llevan ruedas.
                assert_eq!(
                    p.paths.iter().any(|p| p.role == Role::Tyre),
                    !u.is_load(),
                    "{}",
                    vehicle.id
                );
            }
            let aligned = PlanView::aligned(&vehicle);
            let length = aligned
                .iter()
                .filter(|p| p.role == Role::Body)
                .flat_map(|p| &p.points)
                .map(|&(x, _)| -x)
                .fold(0.0_f64, f64::max);
            assert!(close(length, straight_length(&vehicle)), "{}", vehicle.id);
        }
    }

    /// Los puntos de `path` a no más de 1 cm entre sí, con sus vértices.
    fn along(path: &PlanPath) -> Vec<Point> {
        let n = path.points.len();
        let edges = if path.closed { n } else { n.saturating_sub(1) };
        let mut out = path.points.clone();
        for i in 0..edges {
            let (a, b) = (path.points[i], path.points[(i + 1) % n]);
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) / 0.01).ceil().max(1.0);
            out.extend((1..steps as usize).map(|k| lerp(a, b, k as f64 / steps)));
        }
        out
    }

    /// Cada trazo de la carrocería y de sus detalles queda dentro de la
    /// planta de cálculo de su unidad: su largo por su ancho o, con una
    /// planta de rectángulos (`Unit::body`), el ancho de ella en cada punto;
    /// en las máquinas redibujadas con las cotas de su modelo 3D y en las
    /// motocicletas y el triciclo, con sus neumáticos en tamaño real,
    /// también las ruedas.
    #[test]
    fn every_plan_symbol_stays_inside_its_unit_footprint() {
        const REDRAWN: [&str; 5] = [
            "ficha-manipulador-manitou-mt-625-h",
            "ficha-barredora-schmidt-swingo-200",
            "ficha-camabaja-tracto-fontaine-55t",
            "ficha-minero-epiroc-st14",
            "ficha-portuario-kalmar-drg450",
        ];
        for vehicle in builtin() {
            let plan = PlanView::new(&vehicle);
            let tyres =
                REDRAWN.contains(&vehicle.catalogue_id()) || models::true_size_tyres(&vehicle);
            for (index, u) in vehicle.units.iter().enumerate() {
                for path in plan.unit_paths(index) {
                    if path.role == Role::Tyre && !tyres {
                        continue;
                    }
                    for (x, y) in along(path) {
                        assert!(
                            (-1e-9..=u.length + 1e-9).contains(&x)
                                && y.abs() <= inside_width(u, x) / 2.0 + 1e-9,
                            "{} unidad {index}: ({x}, {y})",
                            vehicle.id
                        );
                    }
                }
            }
        }
    }

    /// Las tres motocicletas y el triciclo de las fichas dibujan cada
    /// neumático en su tamaño real, el de su vista lateral: centrado en su
    /// eje, de largo el diámetro de la rueda que apoya en el suelo bajo ese
    /// eje y de ancho la sección del neumático.
    #[test]
    fn motorcycles_draw_their_tyres_at_their_real_size() {
        let vehicles: Vec<Vehicle> = builtin()
            .into_iter()
            .filter(models::true_size_tyres)
            .collect();
        assert_eq!(vehicles.len(), 4);
        for vehicle in vehicles {
            let id = &vehicle.id;
            let unit = &vehicle.units[0];
            let axles = [unit.steer_axle.as_ref().unwrap(), &unit.rear_axle];
            let wheels: Vec<(f64, f64)> = side_view(&vehicle)
                .strokes
                .into_iter()
                .filter_map(|stroke| match stroke {
                    Stroke::Circle {
                        center: (x, y),
                        radius,
                    } if (y - radius).abs() < 1e-9 => Some((x, radius)),
                    _ => None,
                })
                .collect();
            assert_eq!(wheels.len(), 2, "{id}");
            let plan = PlanView::new(&vehicle);
            let tyres: Vec<_> = plan.units[0]
                .paths
                .iter()
                .filter(|p| p.role == Role::Tyre)
                .collect();
            let count: usize = axles
                .iter()
                .map(|a| if a.track > 0.0 { 2 } else { 1 })
                .sum();
            assert_eq!(tyres.len(), count, "{id}");
            for tyre in tyres {
                let (front, back, right, left) = tyre.points.iter().fold(
                    (
                        f64::INFINITY,
                        f64::NEG_INFINITY,
                        f64::INFINITY,
                        f64::NEG_INFINITY,
                    ),
                    |(a, b, r, l), &(x, y)| (a.min(x), b.max(x), r.min(y), l.max(y)),
                );
                let centre = (front + back) / 2.0;
                let axle = axles
                    .iter()
                    .find(|a| close(a.position, centre))
                    .unwrap_or_else(|| panic!("{id}: neumático fuera de los ejes en {centre}"));
                let &(_, radius) = wheels
                    .iter()
                    .find(|w| close(w.0, centre))
                    .unwrap_or_else(|| panic!("{id}: sin rueda lateral en {centre}"));
                assert!(
                    close(back - front, 2.0 * radius),
                    "{id}: largo {} m, diámetro {} m",
                    back - front,
                    2.0 * radius
                );
                assert!(
                    close(left - right, axle.tyre_width),
                    "{id}: ancho {} m, sección {} m",
                    left - right,
                    axle.tyre_width
                );
            }
        }
    }

    /// El ancho de la planta de `u` en `x`, o el de su planta a un lado del
    /// punto si cae justo en un escalón (o un poco más allá de un extremo).
    fn inside_width(u: &Unit, x: f64) -> f64 {
        [x, x - 1e-9, x + 1e-9]
            .into_iter()
            .map(|x| u.width_at(x))
            .fold(0.0, f64::max)
    }

    /// Una unidad con planta de rectángulos y sin dibujo propio (un vehículo
    /// del usuario) se dibuja con el contorno de su planta: la T, no una
    /// carrocería genérica a todo el ancho.
    #[test]
    fn a_body_plan_without_its_own_drawing_is_drawn_as_its_outline() {
        let mut v = builtin()
            .into_iter()
            .find(|v| v.id == "redevu-camion-2-ejes")
            .unwrap();
        v.id = "propio-planta-t".into();
        let u = &mut v.units[0];
        let (length, width) = (u.length, u.width);
        u.width = width + 1.0;
        u.body = vec![
            crate::BodyPart {
                from: 0.0,
                to: 1.0,
                width: width + 1.0,
            },
            crate::BodyPart {
                from: 1.0,
                to: length,
                width,
            },
        ];
        assert_eq!(v.validate(), Ok(()));
        let plan = PlanView::new(&v);
        let body: Vec<&PlanPath> = plan
            .unit_paths(0)
            .iter()
            .filter(|p| p.role == Role::Body)
            .collect();
        assert_eq!(body.len(), 1);
        let (wide, narrow) = ((width + 1.0) / 2.0, width / 2.0);
        let expected = [
            (0.0, -wide),
            (0.0, wide),
            (1.0, wide),
            (1.0, narrow),
            (length, narrow),
            (length, -narrow),
            (1.0, -narrow),
            (1.0, -wide),
        ];
        assert_eq!(body[0].points.len(), expected.len(), "{:?}", body[0].points);
        for (p, q) in body[0].points.iter().zip(expected) {
            assert!(close(p.0, q.0) && close(p.1, q.1), "{p:?} vs {q:?}");
        }
        for path in plan.unit_paths(0) {
            for (x, y) in along(path) {
                assert!(
                    y.abs() <= inside_width(&v.units[0], x) / 2.0 + 1e-9,
                    "({x}, {y})"
                );
            }
        }
    }

    /// El vehículo sin remolques (`{id}-sin-remolque`) dibuja las ruedas de
    /// su unidad delantera como el completo, y un tracto, el mismo tracto.
    #[test]
    fn an_uncoupled_vehicle_draws_the_lead_unit_of_its_catalogue_model() {
        let mut checked = 0;
        for vehicle in builtin() {
            let Some(alone) = vehicle.without_trailers() else {
                continue;
            };
            let full = &PlanView::new(&vehicle).units[0];
            let lead = &PlanView::new(&alone).units[0];
            let tyres = |u: &UnitPlan| -> Vec<PlanPath> {
                u.paths
                    .iter()
                    .filter(|p| p.role == Role::Tyre)
                    .cloned()
                    .collect()
            };
            assert_eq!(tyres(lead), tyres(full), "{}", alone.id);
            if vehicle.silhouette_kind() == Silhouette::Semirremolque {
                assert_eq!(lead.paths, full.paths, "{}", alone.id);
            }
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn the_tyre_trace_and_the_plant_share_centres_and_outer_edges() {
        let v = builtin()
            .into_iter()
            .find(|v| v.id == "ficha-automovil-toyota-auris")
            .unwrap();
        let path = Path {
            start: Pose {
                x: 14.0,
                y: -2.0,
                heading: 0.78,
            },
            segments: vec![Segment::Arc {
                radius: 12.0,
                sweep: 0.7,
            }],
        };
        let frames = simulate(&v, &path, 0.05);
        let k = frames.len() - 1;
        let tyres: Vec<_> = PlanView::new(&v)
            .at(&frames[k].units)
            .into_iter()
            .filter(|p| p.role == Role::Tyre)
            .collect();
        let swept = sweep::preview(&v, &frames, 0.0);
        assert_eq!(tyres.len(), 4);
        for trace in &swept.wheels {
            let (x, y) = trace[k];
            assert!(tyres.iter().any(|p| {
                let mid = lerp(p.points[1], p.points[2], 0.5);
                close(mid.0, x) && close(mid.1, y)
            }));
        }
    }

    #[test]
    fn trailer_and_tractor_are_placed_at_their_own_angles_around_the_hitch() {
        let v = builtin()
            .into_iter()
            .find(|v| v.id == "aashto-wb-12")
            .unwrap();
        let path = Path {
            start: Pose {
                x: 18.0,
                y: 32.0,
                heading: -0.36,
            },
            segments: vec![Segment::Arc {
                radius: 15.0,
                sweep: 1.0,
            }],
        };
        let frames = simulate(&v, &path, 0.05);
        let poses = &frames.last().unwrap().units;
        assert!((poses[0].heading - poses[1].heading).abs() > 0.1);
        let expected = poses[0].world_point(-v.units[0].hitch_from_rear_axle.unwrap(), 0.0);
        let actual = PlanView::new(&v).at(poses);
        assert!(actual.iter().any(|p| p.role == Role::Detail
            && p.closed
            && p.points.len() == 16
            && {
                let count = p.points.len() as f64;
                let centre = p
                    .points
                    .iter()
                    .fold((0.0, 0.0), |(x, y), p| (x + p.0, y + p.1));
                close(centre.0 / count, expected.0) && close(centre.1 / count, expected.1)
            }));
        let last = actual.iter().rfind(|p| p.role == Role::Body).unwrap();
        let tail = poses[1].world_point(v.units[1].rear_axle.position - v.units[1].length, 0.0);
        assert!(last.points.iter().any(|&p| {
            let midpoint = last.points.iter().map(|&q| lerp(p, q, 0.5));
            midpoint
                .into_iter()
                .any(|p| close(p.0, tail.0) && close(p.1, tail.1))
        }));
    }
}
