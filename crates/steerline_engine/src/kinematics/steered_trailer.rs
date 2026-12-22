use super::{follow as follow_guide, UnitPose};

/// Lleva el bogie tras el enganche con un ángulo de rueda fijo respecto a la
/// carrocería. Se proyecta el brazo enganche–eje sobre el rumbo de las ruedas:
/// ese brazo virtual mide L cos δ y su tractriz da el giro del cuerpo. Al final
/// se reconstruye la posición del eje físico conservando la longitud real L.
pub(super) fn follow(
    unit: &mut UnitPose,
    from: (f64, f64),
    to: (f64, f64),
    hitch_to_axle: f64,
    wheel_angle: f64,
) -> Option<f64> {
    let mut rolling = UnitPose {
        axle: unit.axle,
        heading: unit.heading + wheel_angle,
    };
    let angle = follow_guide(&mut rolling, from, to, hitch_to_axle * wheel_angle.cos());
    unit.heading = rolling.heading - wheel_angle;
    let (sin, cos) = unit.heading.sin_cos();
    unit.axle = (to.0 - hitch_to_axle * cos, to.1 - hitch_to_axle * sin);
    angle.map(|a| a + wheel_angle)
}

/// `follow` con un ángulo de rueda que depende de la articulación: `angle` lo
/// da para el rumbo de la unidad que tira respecto del de esta. El de un paso
/// es el de su mitad: se estima con la unidad quieta y se corrige con lo que
/// giró. `towing` es el rumbo de la unidad que tira, antes y después del paso.
pub(super) fn follow_by(
    unit: &mut UnitPose,
    (from, to): ((f64, f64), (f64, f64)),
    hitch_to_axle: f64,
    towing: (f64, f64),
    angle: impl Fn(f64) -> f64,
) -> Option<f64> {
    let start = *unit;
    let lead = (towing.0 + towing.1) / 2.0;
    let mut middle = start.heading;
    let mut steer = None;
    for _ in 0..2 {
        *unit = start;
        steer = follow(unit, from, to, hitch_to_axle, angle(lead - middle));
        middle = (start.heading + unit.heading) / 2.0;
    }
    steer
}
