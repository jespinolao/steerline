//! Carga sobre dos soportes giratorios con lanza telescópica
//! (`RearSteering::Reach`): los troncos de un camión maderero y el remolque
//! que lleva su parte de atrás.

use super::{steered_trailer, wrap, UnitPose};
use crate::vehicle::{RearSteering, Unit, Vehicle};

/// El remolque de una carga y la lanza que lo guía, en metros.
pub(super) struct Reach {
    /// Del soporte de la carga en la unidad que tira al enganche de la lanza,
    /// detrás de él.
    hitch: f64,
    /// Del soporte de la carga en el remolque a su eje trasero, detrás de él.
    behind: f64,
    /// De ese soporte al eje delantero del remolque, delante de él: el que
    /// guía la lanza. Sin él, guía los ejes que van bajo el soporte.
    lead: Option<f64>,
}

impl Reach {
    /// `trailer` es la unidad que sigue a la carga (`Vehicle::validate`).
    pub(super) fn new(hitch: f64, trailer: &Unit) -> Self {
        let behind = trailer.towed_from_hitch.unwrap_or(0.0);
        Reach {
            hitch,
            behind,
            lead: trailer
                .steer_axle
                .as_ref()
                .map(|a| trailer.rear_axle.position - behind - a.position),
        }
    }

    /// Lleva la carga y su remolque tras el soporte de la unidad que tira, que
    /// avanza en recta de `step.0` a `step.1` mientras el rumbo de esa unidad
    /// va de `towing.0` a `towing.1`. Los soportes van a `length` metros.
    pub(super) fn follow(
        &self,
        (load, trailer): (&mut UnitPose, &mut UnitPose),
        step: ((f64, f64), (f64, f64)),
        length: f64,
        towing: (f64, f64),
    ) {
        let Some(ahead) = self.lead else {
            // Los ejes van bajo el soporte: este avanza hacia donde apuntan.
            steered_trailer::follow_by(load, step, length, towing, |bend| {
                bogie_angle(length, self.hitch, bend)
            });
            *trailer = UnitPose {
                axle: load.axle,
                heading: load.heading + bogie_angle(length, self.hitch, towing.1 - load.heading),
            };
            return;
        };
        let (from, to) = step;
        let moved = (to.0 - from.0, to.1 - from.1);
        let start = (load.heading, trailer.heading);
        let middle = (towing.0 + towing.1) / 2.0;
        let at = |k: (f64, f64), part: f64| (start.0 + part * k.0, start.1 + part * k.1);
        let turns = |headings, towing| self.turns(length, ahead, headings, towing, moved);
        // Runge-Kutta de cuarto orden, con el paso entero como variable.
        let k1 = turns(start, towing.0);
        let k2 = turns(at(k1, 0.5), middle);
        let k3 = turns(at(k2, 0.5), middle);
        let k4 = turns(at(k3, 1.0), towing.1);
        load.heading += (k1.0 + 2.0 * (k2.0 + k3.0) + k4.0) / 6.0;
        trailer.heading += (k1.1 + 2.0 * (k2.1 + k3.1) + k4.1) / 6.0;
        let behind = |p: (f64, f64), heading: f64, metres: f64| {
            let (sin, cos) = heading.sin_cos();
            (p.0 - metres * cos, p.1 - metres * sin)
        };
        load.axle = behind(to, load.heading, length);
        trailer.axle = behind(load.axle, trailer.heading, self.behind);
    }

    /// Lo que giran la carga y el remolque, por paso, si el soporte de la
    /// unidad que tira avanza `moved` metros con esos rumbos: el eje trasero
    /// del remolque rueda según él, y el delantero, a `ahead` metros del
    /// soporte, hacia el enganche de la lanza. Los dos soportes van a `length`
    /// metros, así que las dos condiciones dan los dos giros.
    fn turns(
        &self,
        length: f64,
        ahead: f64,
        (load, trailer): (f64, f64),
        towing: f64,
        moved: (f64, f64),
    ) -> (f64, f64) {
        let unit = |angle: f64| (angle.cos(), angle.sin());
        let dot = |a: (f64, f64), b: (f64, f64)| a.0 * b.0 + a.1 * b.1;
        // Cuánto de `moved` va de costado respecto de `d`, hacia su izquierda.
        let across = |d: (f64, f64)| d.0 * moved.1 - d.1 * moved.0;
        let (l, t, tow) = (unit(load), unit(trailer), unit(towing));
        // Del eje delantero del remolque al enganche de la lanza.
        let part = |l: f64, t: f64, tow: f64| length * l - ahead * t - self.hitch * tow;
        let reach = (part(l.0, t.0, tow.0), part(l.1, t.1, tow.1));
        let size = reach.0.hypot(reach.1).max(f64::MIN_POSITIVE);
        let aim = (reach.0 / size, reach.1 / size);
        // Con el conjunto plegado (en marcha atrás) el divisor se anula: el
        // giro por paso queda grande, pero finito.
        let base = ahead + self.behind;
        let bend = (ahead * dot(l, t) * dot(t, aim) + self.behind * dot(l, aim)).max(0.05 * base);
        (
            (ahead * dot(t, aim) * across(t) + self.behind * across(aim)) / (length * bend),
            (dot(l, aim) * across(t) - dot(l, t) * across(aim)) / bend,
        )
    }
}

/// La lanza telescópica de una carga, para dibujarla entre la unidad que tira
/// de la carga y el remolque que la lleva: no va en ninguna de las unidades,
/// porque su largo cambia en las curvas.
pub(crate) struct Pole {
    /// La unidad que tira de la carga; el remolque va dos detrás.
    towing: usize,
    /// Metros del eje trasero de esa unidad al enganche de la lanza, detrás.
    hitch: f64,
    /// Metros del eje trasero del remolque al eje que guía la lanza, delante.
    guided: f64,
}

impl Pole {
    /// Las lanzas de `vehicle`, una por carga.
    pub(crate) fn all(vehicle: &Vehicle) -> Vec<Self> {
        vehicle
            .units
            .windows(3)
            .enumerate()
            .filter_map(|(towing, units)| {
                let [lead, load, trailer] = units else {
                    return None;
                };
                let Some(RearSteering::Reach { hitch }) = load.rear_steering else {
                    return None;
                };
                let axle = trailer.steer_axle.as_ref();
                Some(Pole {
                    towing,
                    hitch: lead.hitch_from_rear_axle.unwrap_or(0.0) + hitch,
                    guided: axle.map_or(0.0, |a| trailer.rear_axle.position - a.position),
                })
            })
            .collect()
    }

    /// El remolque que guía: su lugar en el vehículo.
    pub(crate) fn trailer(&self) -> usize {
        self.towing + 2
    }

    /// El ángulo del eje que guía respecto de su remolque, positivo a la
    /// izquierda: apunta al enganche. `None` si falta el remolque.
    pub(crate) fn steer(&self, units: &[UnitPose]) -> Option<f64> {
        let [hitch, axle] = self.ends(units)?;
        let aim = (hitch.1 - axle.1).atan2(hitch.0 - axle.0);
        Some(wrap(aim - units[self.trailer()].heading))
    }

    /// Sus extremos con las unidades en las posturas `units`: su enganche y el
    /// centro del eje que guía. `None` si falta el remolque: después de
    /// desenganchar, solo queda la unidad delantera.
    pub(crate) fn ends(&self, units: &[UnitPose]) -> Option<[(f64, f64); 2]> {
        let [lead, trailer] = self.anchors();
        let place = |(unit, (ahead, left)): (usize, (f64, f64))| {
            Some(units.get(unit)?.world_point(ahead, left))
        };
        Some([place(lead)?, place(trailer)?])
    }

    /// La unidad de cada uno de sus extremos, y su lugar en ella: metros por
    /// delante del eje trasero y a la izquierda.
    pub(crate) fn anchors(&self) -> [(usize, (f64, f64)); 2] {
        [
            (self.towing, (-self.hitch, 0.0)),
            (self.trailer(), (self.guided, 0.0)),
        ]
    }

    /// Las cuatro esquinas de un tramo de la lanza de `half` metros de
    /// semiancho, entre dos fracciones de su largo.
    pub(crate) fn bar(ends: [(f64, f64); 2], half: f64, part: [f64; 2]) -> [(f64, f64); 4] {
        let [a, b] = ends;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy).max(f64::MIN_POSITIVE);
        let side = (-dy / length * half, dx / length * half);
        let at = |t: f64, s: f64| (a.0 + t * dx + s * side.0, a.1 + t * dy + s * side.1);
        [
            at(part[0], -1.0),
            at(part[1], -1.0),
            at(part[1], 1.0),
            at(part[0], 1.0),
        ]
    }
}

/// Ángulo de los ejes que van bajo el soporte respecto de la carga, positivo a
/// la izquierda. Apuntan al enganche de la lanza, `hitch` metros detrás del
/// soporte de la carga en la unidad que tira, y van a `length` metros de ese
/// soporte. `bend` es el rumbo de la unidad que tira respecto del de la carga:
/// si la que tira dobla a la izquierda, su enganche queda a la derecha de la
/// carga, y los ejes giran hacia allá.
fn bogie_angle(length: f64, hitch: f64, bend: f64) -> f64 {
    let (sin, cos) = bend.sin_cos();
    (-hitch * sin).atan2(length - hitch * cos)
}

#[cfg(test)]
mod tests {
    use super::bogie_angle;

    #[test]
    fn the_bogie_points_at_the_hitch_of_its_reach() {
        assert_eq!(bogie_angle(10.8, 4.85, 0.0), 0.0);
        for degrees in [-40.0_f64, -5.0, 12.0, 35.0] {
            let bend = degrees.to_radians();
            let angle = bogie_angle(10.8, 4.85, bend);
            // En los ejes de la carga: el soporte de la que tira en (0, 0), los
            // ejes del remolque en (−10,8, 0) y el enganche de la lanza 4,85 m
            // detrás del soporte, sobre el eje de la que tira.
            let hitch = (-4.85 * bend.cos(), -4.85 * bend.sin());
            let towards = (hitch.1).atan2(hitch.0 + 10.8);
            assert!((angle - towards).abs() < 1e-12, "{degrees}");
            assert!(angle * bend < 0.0, "{degrees}");
        }
    }
}
