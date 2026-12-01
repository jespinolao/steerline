//! Marcha atrás: el clic lo alcanza el centro del eje trasero de la primera
//! unidad, que es el punto guía.
//!
//! Conducido por su eje trasero, un vehículo rígido que retrocede es estable:
//! el eje trasero sigue el recto o el arco del clic y la carrocería va
//! tangente a él cuando las ruedas traseras están fijas. En contrafase el
//! ángulo de las ruedas traseras separa ambas direcciones. El eje delantero
//! se mantiene delante, a la distancia entre
//! ejes L. En un arco de radio r del eje trasero, las ruedas delanteras giran
//! δ = atan(L / r), así que el arco más cerrado es el de r = L / tan δ_máx. Las
//! unidades arrastradas siguen con la misma tractriz que hacia adelante, ahora
//! empujadas: eso es inestable y la articulación crece (ver
//! `kinematics::simulate`); no se corrige. Una máquina de dirección delantera
//! con articulación del bastidor retrocede por el centro de su tándem y dobla
//! el bastidor como dice `FrameSteer::reverse`: eso sí es estable.

use crate::free::Reverse;
use crate::path::{
    fixed_arc_radius, reversed_with_ratio, solve_click, solve_fixed_arc, solve_tangent, Click,
    Pose, Solved, BEHIND, INSIDE_CIRCLE,
};
use crate::vehicle::Vehicle;

/// Motivo con que se rechaza un clic que queda delante del eje trasero (o a
/// más de 90° de su marcha): retrocediendo no se llega a él.
pub const AHEAD: &str = "click ahead of the rear axle";
/// Motivo con que se rechaza un clic dentro del círculo de giro del eje
/// trasero (el mínimo o el del radio fijado).
pub const INSIDE: &str = "inside the rear axle turning circle";

/// El radio (m) del centro del eje trasero con que gira la marcha atrás: el
/// que corresponde al radio fijado del eje delantero y al modo de dirección.
/// Con dirección delantera resulta √(R² − L²); con articulación del bastidor,
/// el del tándem en el giro estable de ese radio. El mínimo es el del modo
/// activo.
pub fn rear_radius(vehicle: &Vehicle, radius: Option<f64>) -> f64 {
    let min = vehicle.min_rear_axle_radius();
    let front = fixed_arc_radius(vehicle, radius);
    if front <= vehicle.min_front_axle_radius() {
        return min;
    }
    if let Some(frame) = vehicle.frame_steer() {
        return frame.rear_radius_for_front(front).max(min);
    }
    if vehicle.is_rear_only() {
        return front.hypot(vehicle.wheelbase()).max(min);
    }
    let effective = vehicle.steering_wheelbase();
    let rear_offset = vehicle.rear_steer_ratio() * effective;
    // Distancia lateral al centro de giro, a partir de la guía delantera,
    // y segundo cateto para el eje trasero físico. Factorizar evita R².
    ((front - effective).sqrt() * (front + effective).sqrt())
        .hypot(rear_offset)
        .max(min)
}

/// Resuelve un clic en marcha atrás desde el centro del eje delantero en `at`
/// con la dirección `steer`: el eje trasero parte de `Vehicle::reverse_guide`
/// y va al clic como dice `how`, con el radio de `rear_radius`. Los tramos son
/// `Segment::Reverse`; los rechazos son los del recto o el arco de adelante,
/// vistos desde el eje trasero y en su sentido de marcha (`AHEAD` e `INSIDE`
/// en lugar de «detrás» y «dentro del círculo de giro»).
pub fn solve(vehicle: &Vehicle, at: Pose, steer: f64, click: Click, how: Reverse) -> Solved {
    let wheelbase = vehicle.wheelbase();
    let ratio = vehicle.reverse_rear_ratio();
    let guide = vehicle.reverse_guide(at, steer);
    let solved = match how {
        Reverse::Straight => solve_click(guide, click, rear_radius(vehicle, None)),
        Reverse::FixedArc { radius } => solve_fixed_arc(guide, click, rear_radius(vehicle, radius)),
        // Sin el rastro, la persecución es el arco tangente (`pursuit::solve_planned`).
        Reverse::Follow { radius } | Reverse::Pursuit { radius } => {
            solve_tangent(guide, click, rear_radius(vehicle, radius))
        }
    };
    match reversed_with_ratio(solved, wheelbase, steer, ratio, vehicle.frame_steer()) {
        Solved::Rejected(BEHIND) => Solved::Rejected(AHEAD),
        Solved::Rejected(INSIDE_CIRCLE) => Solved::Rejected(INSIDE),
        other => other,
    }
}
