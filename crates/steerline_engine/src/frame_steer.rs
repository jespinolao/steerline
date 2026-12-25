//! Dirección delantera con articulación del bastidor (motoniveladora,
//! `RearSteering::ArticulatedFrontSteer`).
//!
//! El bastidor trasero lleva el tándem, sin dirección: el centro de giro cae
//! siempre sobre la recta de su eje. El delantero, unido a él a `front_arm`
//! detrás del eje delantero y `rear_arm` delante del centro del tándem, gira
//! α en la unión, y sus ruedas giran δ respecto de él. La marcha del centro
//! del eje delantero forma con el bastidor trasero el giro total ψ = α + δ.
//!
//! Un solo mando reparte ψ como se conduce una motoniveladora: con el bastidor
//! recto, solo las ruedas, hasta su tope; con las ruedas a tope, el resto lo
//! da la articulación, hasta la suya. Al soltar el giro, primero se endereza
//! el bastidor y después las ruedas. Así, a cada radio del eje delantero la
//! máquina articula lo menos posible, que es lo que deja el tándem más hacia
//! dentro de la curva: la huella nunca es más angosta que la de la máquina con
//! el bastidor recto. Las dos llegan a sus topes juntas en el giro mínimo.
//!
//! Hacia adelante se conduce por el centro del eje delantero (`forward`); en
//! marcha atrás, por el centro del tándem (`reverse`), como los demás
//! vehículos. Con ψ y la postura de ese eje queda todo el vehículo
//! (`frames`), así que el ángulo equivalente con que el motor resuelve los
//! recorridos (`equivalent`) lleva todo lo que hace falta de un clic al
//! siguiente.

use std::f64::consts::{FRAC_PI_2, PI};

use serde::{Deserialize, Serialize};

use crate::kinematics::{follow, wrap, UnitPose};
use crate::path::Pose;

/// Mayor ángulo equivalente del cuerpo rígido (`equivalent`), como el tope de
/// `Vehicle::max_steer`.
pub(crate) const MAX_EQUIVALENT: f64 = 80.0 * PI / 180.0;
/// Paso máximo (m) de la integración de la articulación en marcha atrás.
const REVERSE_STEP: f64 = 0.05;
/// Iteraciones de las bisecciones (de sobra para el doble de precisión).
const BISECTIONS: usize = 100;

/// Las medidas de una máquina de dirección delantera con articulación.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FrameSteer {
    /// Del centro del eje delantero a la unión (m).
    pub front_arm: f64,
    /// De la unión al centro del tándem (m).
    pub rear_arm: f64,
    /// Tope de las ruedas delanteras respecto de su bastidor: el ángulo de la
    /// bicicleta en el centro del eje (rad).
    pub max_steer: f64,
    /// Tope de la articulación (rad).
    pub max_articulation: f64,
}

/// Dónde, dentro de un paso hacia adelante, el bastidor empieza a doblarse o
/// queda recto: con el bastidor recto y las ruedas en su tope.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Switch {
    /// En qué parte del paso, de 0 a 1.
    pub part: f64,
    /// La postura del centro del eje delantero, con el rumbo de su marcha.
    pub front: Pose,
    /// El giro total: el tope de las ruedas, hacia el lado que giran.
    pub psi: f64,
}

/// La postura a `part` (de 0 a 1) del paso de `from` a `to`, sobre el arco que
/// une las dos.
fn between(from: Pose, to: Pose, part: f64) -> Pose {
    let half = wrap(to.heading - from.heading) / 2.0;
    let (x, y) = (to.x - from.x, to.y - from.y);
    // La cuerda hasta ahí: gira menos que la entera, y mide en proporción a
    // los senos de los dos medios giros.
    let long = if half.abs() < 1e-9 {
        part
    } else {
        (part * half).sin() / half.sin()
    };
    let (s, c) = ((part - 1.0) * half).sin_cos();
    Pose {
        x: from.x + long * (x * c - y * s),
        y: from.y + long * (x * s + y * c),
        heading: from.heading + 2.0 * part * half,
    }
}

impl FrameSteer {
    /// Del eje delantero al centro del tándem con el bastidor recto.
    pub fn wheelbase(&self) -> f64 {
        self.front_arm + self.rear_arm
    }

    /// El giro total a tope: las ruedas y la articulación, cada una en su tope.
    pub fn full_lock(&self) -> f64 {
        self.max_steer + self.max_articulation
    }

    /// El reparto del giro total ψ: `(α, δ)`, la articulación y las ruedas
    /// respecto del bastidor delantero, del mismo signo que ψ.
    pub fn split(&self, psi: f64) -> (f64, f64) {
        if psi.abs() <= self.max_steer {
            (0.0, psi)
        } else {
            let side = psi.signum();
            (psi - side * self.max_steer, side * self.max_steer)
        }
    }

    /// Curvatura (1/m, sin signo) del centro del eje delantero en giro
    /// estable con el giro total ψ: sen|ψ| / (a cos α + c).
    fn curvature(&self, psi: f64) -> f64 {
        let (alpha, _) = self.split(psi);
        psi.abs().sin() / (self.front_arm * alpha.cos() + self.rear_arm)
    }

    /// Radio (m) del centro del eje delantero en giro estable con el giro
    /// total ψ.
    pub fn front_radius(&self, psi: f64) -> f64 {
        1.0 / self.curvature(psi)
    }

    /// Radio (m) del centro del tándem en giro estable con el giro total ψ:
    /// (a cos δ + c cos ψ) / sen|ψ|.
    pub fn rear_radius(&self, psi: f64) -> f64 {
        let (_, delta) = self.split(psi);
        let psi = psi.abs();
        (self.front_arm * delta.cos() + self.rear_arm * psi.cos()) / psi.sin()
    }

    /// El giro total (positivo) con que el centro del eje delantero gira en
    /// giro estable en `radius` m; el de tope si `radius` es menor que su
    /// mínimo.
    fn total_for_front_radius(&self, radius: f64) -> f64 {
        let target = 1.0 / radius;
        let (mut lo, mut hi) = (0.0, self.full_lock());
        if self.curvature(hi) <= target {
            return hi;
        }
        for _ in 0..BISECTIONS {
            let mid = 0.5 * (lo + hi);
            if self.curvature(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// Radio (m) del centro del tándem cuando el centro del eje delantero
    /// gira en giro estable en `front` m, nunca menos que en el giro mínimo.
    pub fn rear_radius_for_front(&self, front: f64) -> f64 {
        self.rear_radius(self.total_for_front_radius(front))
    }

    /// El ángulo equivalente de ψ: el de la bicicleta de la batalla entera que
    /// lleva el centro del eje delantero por el mismo radio en giro estable
    /// (`Vehicle::front_steer_limit`). Con el bastidor recto es el de las
    /// ruedas. Crece con |ψ|, así que tiene inversa (`total`).
    pub fn equivalent(&self, psi: f64) -> f64 {
        if psi.abs() <= self.max_steer {
            return psi;
        }
        psi.signum() * (self.wheelbase() * self.curvature(psi)).min(1.0).asin()
    }

    /// El giro total cuyo ángulo equivalente es `steer` (inversa de
    /// `equivalent`).
    pub fn total(&self, steer: f64) -> f64 {
        if steer.abs() <= self.max_steer {
            return steer;
        }
        let target = steer.abs().sin().min(1.0) / self.wheelbase();
        // Con las ruedas a tope, la curvatura crece con α hasta que la marcha
        // del eje delantero queda de través (ψ = 90°).
        let (mut lo, mut hi) = (self.max_steer, FRAC_PI_2);
        for _ in 0..BISECTIONS {
            let mid = 0.5 * (lo + hi);
            if self.curvature(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        steer.signum() * 0.5 * (lo + hi)
    }

    /// El mayor ángulo equivalente: el del giro mínimo.
    pub fn equivalent_limit(&self) -> f64 {
        self.equivalent(self.full_lock())
    }

    /// Los dos bastidores con el centro del eje delantero en `front` (rumbo:
    /// el de su marcha) y el giro total ψ: el delantero, con el centro de su
    /// eje y su rumbo, y el trasero, con el centro del tándem y el suyo.
    pub fn frames(&self, front: Pose, psi: f64) -> [UnitPose; 2] {
        let (alpha, _) = self.split(psi);
        let rear_heading = front.heading - psi;
        let lead = UnitPose {
            axle: (front.x, front.y),
            heading: rear_heading + alpha,
        };
        let joint = lead.world_point(-self.front_arm, 0.0);
        let (s, c) = rear_heading.sin_cos();
        let rear = UnitPose {
            axle: (joint.0 - self.rear_arm * c, joint.1 - self.rear_arm * s),
            heading: rear_heading,
        };
        [lead, rear]
    }

    /// Radio (m) en el giro mínimo, a la izquierda, de un punto fijo en el
    /// bastidor delantero: `ahead` m por delante del centro del eje delantero
    /// y `left` m a la izquierda de su eje (el flanco del neumático delantero
    /// exterior, con `left` negativo).
    pub fn full_lock_radius(&self, ahead: f64, left: f64) -> f64 {
        let lock = self.full_lock();
        let front = Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        };
        let [lead, _] = self.frames(front, lock);
        let (x, y) = lead.world_point(ahead, left);
        x.hypot(y - self.front_radius(lock))
    }

    /// El cuerpo rígido equivalente (`Frame::units`): de la batalla entera,
    /// con el eje delantero en `front` y girado el ángulo equivalente de ψ.
    pub fn body(&self, front: Pose, psi: f64) -> UnitPose {
        let heading = front.heading - self.equivalent(psi);
        let (s, c) = heading.sin_cos();
        UnitPose {
            axle: (
                front.x - self.wheelbase() * c,
                front.y - self.wheelbase() * s,
            ),
            heading,
        }
    }

    /// El centro del tándem, con el rumbo de su marcha atrás, cuando el centro
    /// del eje delantero está en `front` con el ángulo equivalente `steer`.
    pub fn rear_guide(&self, front: Pose, steer: f64) -> Pose {
        let [_, rear] = self.frames(front, self.total(steer));
        Pose {
            x: rear.axle.0,
            y: rear.axle.1,
            heading: rear.heading + PI,
        }
    }

    /// El giro total tras avanzar el centro del eje delantero en recta de
    /// `from` (con el giro total `psi`) a `to` (con el rumbo de su marcha).
    ///
    /// Con el bastidor recto, la máquina es un cuerpo de la batalla entera tras
    /// el eje delantero (la tractriz de `kinematics::follow`). Con las ruedas a
    /// tope, el bastidor delantero va a `max_steer` del rumbo del eje
    /// delantero, y el trasero sigue a la unión como un remolque. Donde las
    /// ruedas llegan a su tope, o la articulación vuelve a cero, pasa de una
    /// cosa a la otra (`step`).
    pub fn forward(&self, from: Pose, psi: f64, to: Pose) -> f64 {
        self.step(from, psi, to).0
    }

    /// `forward` y, si dentro del paso el bastidor empieza a doblarse o queda
    /// recto, dónde: el paso se parte ahí, porque cada parte se mueve de otra
    /// manera.
    pub(crate) fn step(&self, from: Pose, psi: f64, to: Pose) -> (f64, Option<Switch>) {
        let (alpha, _) = self.split(psi);
        // Si empieza a doblarse, y hacia qué lado.
        let (bends, side) = if alpha == 0.0 {
            let turned = self.rigid(from, psi, to);
            if turned.abs() <= self.max_steer {
                return (turned, None);
            }
            (true, turned.signum())
        } else {
            let turned = self.bent(from, psi, to, alpha.signum());
            if alpha.signum() * turned > self.max_steer {
                return (turned, None);
            }
            (false, alpha.signum())
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..BISECTIONS {
            let mid = 0.5 * (lo + hi);
            let at = between(from, to, mid);
            let turned = if bends {
                self.rigid(from, psi, at)
            } else {
                self.bent(from, psi, at, side)
            };
            if (side * turned > self.max_steer) == bends {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let switch = Switch {
            part: hi,
            front: between(from, to, hi),
            psi: side * self.max_steer,
        };
        let turned = if bends {
            side * (side * self.bent(switch.front, switch.psi, to, side)).max(self.max_steer)
        } else {
            let turned = self.rigid(switch.front, switch.psi, to);
            turned.clamp(-self.max_steer, self.max_steer)
        };
        (turned, Some(switch))
    }

    /// El giro total en `to` con el bastidor recto en todo el paso.
    fn rigid(&self, from: Pose, psi: f64, to: Pose) -> f64 {
        let [_, mut body] = self.frames(from, psi);
        follow(&mut body, (from.x, from.y), (to.x, to.y), self.wheelbase());
        wrap(to.heading - body.heading)
    }

    /// El giro total en `to` con las ruedas en su tope de ese lado (`side`, 1 o
    /// −1) en todo el paso.
    fn bent(&self, from: Pose, psi: f64, to: Pose, side: f64) -> f64 {
        let [_, mut body] = self.frames(from, psi);
        let before = body.world_point(self.rear_arm, 0.0);
        let (s, c) = (to.heading - side * self.max_steer).sin_cos();
        let after = (to.x - self.front_arm * c, to.y - self.front_arm * s);
        follow(&mut body, before, after, self.rear_arm);
        wrap(to.heading - body.heading)
    }

    /// Marcha atrás: el centro del tándem retrocede `distance` m por un arco de
    /// curvatura `curvature` (en el sentido de su marcha; recto si es 0) desde
    /// donde queda con el centro del eje delantero en `front` y el ángulo
    /// equivalente `steer`. Da la postura del centro del eje delantero, con el
    /// rumbo de avance de sus ruedas, y el ángulo equivalente al llegar.
    ///
    /// Con el bastidor recto es el cuerpo rígido de siempre: sus ruedas
    /// delanteras giran −atan(L·curvatura). Si así pasarían de su tope, quedan
    /// en él y el bastidor delantero, empujado por la unión, se dobla hasta
    /// que sus ruedas ruedan sin deslizar: con dσ el retroceso del tándem,
    /// a cos δ · dα/dσ = −(sen(α + δ) + curvatura · (c cos(α + δ) + a cos δ)).
    /// Es estable: α tiende a la del giro estable de esa curvatura. Si α vuelve
    /// a cero, el bastidor queda recto.
    pub fn reverse(&self, front: Pose, steer: f64, curvature: f64, distance: f64) -> (Pose, f64) {
        let psi0 = self.total(steer);
        let [_, rear] = self.frames(front, psi0);
        let (psi, _) = self.reverse_total(psi0, curvature, distance);
        let (alpha, _) = self.split(psi);
        let theta = rear.heading + curvature * distance;
        let guide = Pose {
            x: rear.axle.0,
            y: rear.axle.1,
            heading: rear.heading + PI,
        };
        let tandem = if curvature == 0.0 {
            let (s, c) = guide.heading.sin_cos();
            (guide.x + distance * c, guide.y + distance * s)
        } else {
            let r = 1.0 / curvature;
            let h2 = guide.heading + curvature * distance;
            (
                guide.x + r * (h2.sin() - guide.heading.sin()),
                guide.y + r * (guide.heading.cos() - h2.cos()),
            )
        };
        let (s, c) = theta.sin_cos();
        let joint = (tandem.0 + self.rear_arm * c, tandem.1 + self.rear_arm * s);
        let (s, c) = (theta + alpha).sin_cos();
        (
            Pose {
                x: joint.0 + self.front_arm * c,
                y: joint.1 + self.front_arm * s,
                heading: theta + psi,
            },
            self.equivalent(psi),
        )
    }

    /// A cuántos metros de empezar un tramo de `reverse` de `distance` m queda
    /// recto un bastidor que llega doblado; `None` si no queda.
    pub(crate) fn straightens(&self, steer: f64, curvature: f64, distance: f64) -> Option<f64> {
        self.reverse_total(self.total(steer), curvature, distance).1
    }

    /// El giro total tras el tramo de `reverse` que empieza con `psi0`, y a
    /// cuántos metros queda recto el bastidor en él, si llega doblado y queda.
    fn reverse_total(&self, psi0: f64, curvature: f64, distance: f64) -> (f64, Option<f64>) {
        let straight = -(self.wheelbase() * curvature).atan();
        let mut straightens = None;
        let (mut alpha, _) = self.split(psi0);
        let mut side = alpha.signum();
        let mut at = 0.0;
        if alpha == 0.0 {
            side = straight.signum();
            if straight.abs() <= self.max_steer {
                at = distance;
            }
        }
        while at < distance {
            let delta = side * self.max_steer;
            let rate = |alpha: f64| {
                -((alpha + delta).sin()
                    + curvature
                        * (self.rear_arm * (alpha + delta).cos() + self.front_arm * delta.cos()))
                    / (self.front_arm * delta.cos())
            };
            let n = ((distance - at) / REVERSE_STEP).ceil().max(1.0);
            let h = (distance - at) / n;
            let mut crossed = false;
            for _ in 0..n as usize {
                let k1 = rate(alpha);
                let k2 = rate(alpha + 0.5 * h * k1);
                let k3 = rate(alpha + 0.5 * h * k2);
                let k4 = rate(alpha + h * k3);
                let next = alpha + h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
                if side * next <= 0.0 {
                    // El bastidor vuelve a quedar recto dentro del paso.
                    at += h * alpha / (alpha - next);
                    straightens = Some(at);
                    alpha = 0.0;
                    crossed = true;
                    break;
                }
                alpha = next;
                at += h;
            }
            if crossed && straight.abs() > self.max_steer && straight.signum() != side {
                // Recto, y enseguida doblando hacia el otro lado.
                side = straight.signum();
            } else {
                // Sin volver a cero, o recto hasta el final.
                at = distance;
            }
        }
        let psi = if alpha == 0.0 {
            straight.clamp(-self.max_steer, self.max_steer)
        } else {
            alpha + side * self.max_steer
        };
        (psi, straightens)
    }

    /// El tope de la articulación de una máquina con estas medidas y estas
    /// ruedas: la que, a tope, deja la marcha del eje delantero a menos de 90°
    /// del bastidor trasero y su ángulo equivalente bajo `MAX_EQUIVALENT`
    /// (el eje delantero no gira en menos que L / sen 80°).
    pub fn articulation_limit(front_arm: f64, rear_arm: f64, max_steer: f64) -> f64 {
        let probe = |max_articulation: f64| FrameSteer {
            front_arm,
            rear_arm,
            max_steer,
            max_articulation,
        };
        let wheelbase = front_arm + rear_arm;
        let fits = |alpha: f64| {
            let lock = probe(alpha).full_lock();
            lock < FRAC_PI_2 && wheelbase * probe(alpha).curvature(lock) < MAX_EQUIVALENT.sin()
        };
        let (mut lo, mut hi) = (0.0, FRAC_PI_2 - max_steer);
        for _ in 0..BISECTIONS {
            let mid = 0.5 * (lo + hi);
            if fits(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La Caterpillar 140: unión a 5,292 m del eje delantero y 0,844 m del
    /// centro del tándem, ruedas a 40,8724° y bastidor a 20°.
    fn grader() -> FrameSteer {
        FrameSteer {
            front_arm: 5.292,
            rear_arm: 0.844,
            max_steer: 0.713358,
            max_articulation: 0.349065,
        }
    }

    #[test]
    fn the_wheels_turn_first_and_the_frame_only_with_them_at_their_stop() {
        let g = grader();
        assert_eq!(g.split(0.5), (0.0, 0.5));
        assert_eq!(g.split(-0.5), (0.0, -0.5));
        let (alpha, delta) = g.split(-0.9);
        assert!((alpha + 0.9 - g.max_steer).abs() < 1e-15);
        assert_eq!(delta, -g.max_steer);
        // Con el bastidor recto, la bicicleta de la batalla entera.
        let psi = 0.4;
        assert!((g.front_radius(psi) - 6.136 / psi.sin()).abs() < 1e-12);
        assert!((g.rear_radius(psi) - 6.136 / psi.tan()).abs() < 1e-12);
        // A tope, el centro de giro en la línea del tándem: los dos ejes a
        // las distancias de la máquina real.
        let lock = g.full_lock();
        assert!((g.front_radius(lock) - 6.658964).abs() < 1e-6);
        assert!((g.rear_radius(lock) - 5.051263).abs() < 1e-6);
        assert!((g.rear_radius_for_front(g.front_radius(lock)) - 5.051263).abs() < 1e-6);
        assert!((g.rear_radius_for_front(10.0) - (100.0f64 - 6.136 * 6.136).sqrt()).abs() < 1e-9);
    }

    #[test]
    fn the_equivalent_angle_keeps_the_front_axle_radius_and_has_an_inverse() {
        let g = grader();
        for psi in [
            -1.06,
            -0.9,
            -0.713358,
            -0.2,
            0.0,
            0.3,
            0.713358,
            0.8,
            1.0,
            g.full_lock(),
        ] {
            let steer = g.equivalent(psi);
            assert!((g.total(steer) - psi).abs() < 1e-12, "{psi}");
            if psi != 0.0 {
                assert!((6.136 / steer.abs().sin() - g.front_radius(psi)).abs() < 1e-9);
            }
        }
        assert!((g.equivalent_limit().to_degrees() - 67.141144).abs() < 1e-5);
    }

    #[test]
    fn the_frames_meet_at_the_joint_and_the_body_shares_the_front_axle() {
        let g = grader();
        let front = Pose {
            x: 3.0,
            y: -2.0,
            heading: 0.4,
        };
        for psi in [0.0, 0.5, -0.9, g.full_lock()] {
            let [lead, rear] = g.frames(front, psi);
            let (alpha, delta) = g.split(psi);
            assert_eq!(lead.axle, (3.0, -2.0));
            assert!((front.heading - lead.heading - delta).abs() < 1e-15);
            assert!((lead.heading - rear.heading - alpha).abs() < 1e-15);
            let a = lead.world_point(-g.front_arm, 0.0);
            let b = rear.world_point(g.rear_arm, 0.0);
            assert!((a.0 - b.0).hypot(a.1 - b.1) < 1e-12);
            let body = g.body(front, psi);
            let tip = body.world_point(g.wheelbase(), 0.0);
            assert!((tip.0 - 3.0).hypot(tip.1 + 2.0) < 1e-12);
            let guide = g.rear_guide(front, g.equivalent(psi));
            assert!((guide.x - rear.axle.0).hypot(guide.y - rear.axle.1) < 1e-12);
        }
    }

    #[test]
    fn the_articulation_limit_keeps_the_turn_beside_the_tandem() {
        // Con 40,87° en las ruedas: 49,13° hasta 90°, pero el eje delantero
        // llega antes a L / sen 80°.
        let limit = FrameSteer::articulation_limit(5.292, 0.844, 0.713358);
        let at = FrameSteer {
            max_articulation: limit,
            ..grader()
        };
        assert!((6.136 / at.front_radius(at.full_lock()) - MAX_EQUIVALENT.sin()).abs() < 1e-9);
        assert!(limit > 0.349065 && limit < FRAC_PI_2 - 0.713358);
    }
}
