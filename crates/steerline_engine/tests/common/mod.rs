//! The minimum turn the standards draw: a straight approach, a 180° left
//! turn at full lock with the centre of the front axle on its smallest
//! circle, and a straight exit; centre (0, radius). Shared by the tests that
//! hold a built-in vehicle to a published 180° turn (aashto.rs, redevu.rs,
//! dg2018.rs, sct.rs, dnit.rs, vayla.rs, wrd31.rs, n100.rs, motc.rs and
//! tpdm.rs). Each of them reads only some of the fields. `table_turn` drives instead the turn
//! of the DG-2018 tables, with the outer front wheel on the published radius
//! from the start of the turn. `steady_radii` measures a turn long enough to
//! be steady (redevu.rs, vgu.rs, vejregler.rs, tpdm.rs and rdm13.rs), and
//! `steady_rear_axles` gives its closed form. `outer_wheel_path` drives a
//! vehicle with its outer front wheel on any line (vejregler.rs).
#![allow(dead_code)]

pub mod design;
pub mod front_corners;
pub mod sources;

use std::f64::consts::PI;

use steerline_engine::kinematics::simulate;
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::{preview, unit_outline};

pub struct Turn {
    /// Radius of the centre of the front axle at full lock.
    pub centreline: f64,
    /// Innermost point of any body or wheel, from the start of the turn on.
    pub inner: f64,
    /// Innermost point of the wheel traces alone.
    pub inner_wheel: f64,
    /// Outermost point of the first unit's body inside the turn (x ≥ 0).
    pub outer: f64,
    /// Largest articulation reached between the first two units, in degrees
    /// (0 for a rigid vehicle).
    pub articulation: f64,
    /// Largest angle reached between the second unit and the last, in
    /// degrees, with more than two units (in a double, between the
    /// semi-trailer and the trailer's box on its dolly); 0 otherwise.
    pub last_articulation: f64,
    /// Largest articulation reached at each joint, from the front, in
    /// degrees (empty for a rigid vehicle).
    pub articulations: Vec<f64>,
}

/// The built-in vehicle `id`, which must exist.
pub fn vehicle(id: &str) -> steerline_engine::Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id}: no está en la biblioteca"))
}

/// The inside radius is reached on the exit: once the front unit
/// straightens, the rear of the vehicle still closes in on the centre for a
/// while.
pub fn minimum_turn(id: &str) -> Turn {
    minimum_turn_of(&vehicle(id))
}

/// `minimum_turn` for a vehicle that need not be in the library (to fit a
/// measure the standard does not give).
pub fn minimum_turn_of(v: &steerline_engine::Vehicle) -> Turn {
    let radius = v.min_front_axle_radius();
    let (approach, exit) = (40.0, 50.0);
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc { radius, sweep: PI },
            Segment::Straight { length: exit },
        ],
    };
    measured(v, &path, approach, radius)
}

/// The 180° turn of the DG-2018 tables (MTC, Manual de Carreteras: Diseño
/// Geométrico DG-2018, §202.04, p. 28): the outer front wheel follows the
/// vehicle's minimum turning radius. The outer edge of that wheel runs
/// straight, then on the circle of radius `radius` for 180° from the start of
/// the turn, then straight again; the vehicle steers as it must for that,
/// from straight ahead. Same approach, exit, centre (0, radius) and measures
/// as `minimum_turn`; `centreline` is the radius of the front axle at full
/// lock.
pub fn table_turn(id: &str, radius: f64) -> Turn {
    table_turn_of(&vehicle(id), radius)
}

/// `table_turn` for a vehicle that need not be in the library.
pub fn table_turn_of(v: &steerline_engine::Vehicle, radius: f64) -> Turn {
    let (approach, exit) = (40.0, 50.0);
    let axle = v.units[0]
        .steer_axle
        .as_ref()
        .expect("a steered front axle");
    // From the centre of the front axle to the outer edge of its tyre, on the
    // right: the outer side of a left turn.
    let d = (axle.track + axle.tyre_width) / 2.0;
    // Along x, then round the circle.
    let path = outer_wheel_path(
        v,
        d,
        (-approach, 0.0),
        |s| ((s - approach) / radius).clamp(0.0, PI),
        approach + radius * PI + exit,
    );
    Turn {
        centreline: v.min_front_axle_radius(),
        ..measured(v, &path, approach, radius)
    }
}

/// The path of the centre of the front axle of `v` while the outer face of
/// its outer front wheel, `d` to the right of that centre, runs `length`
/// metres from `from`, with the direction `direction(s)`, in radians, after
/// `s` metres: the vehicle starts along x and steers as it must for that.
pub fn outer_wheel_path(
    v: &steerline_engine::Vehicle,
    d: f64,
    from: (f64, f64),
    direction: impl Fn(f64) -> f64,
    length: f64,
) -> Path {
    let l = v.wheelbase();
    // The rear axle centre (x, y) and the heading of the first unit change,
    // per metre of the wheel, so that the wheel moves along its path and the
    // rear axle does not slip sideways.
    let rate = |p: [f64; 3], s: f64| -> [f64; 3] {
        let (ty, tx) = direction(s).sin_cos();
        let (sin, cos) = p[2].sin_cos();
        let turn = (ty * cos - tx * sin) / l;
        let ahead = tx * cos + ty * sin - d * turn;
        [ahead * cos, ahead * sin, turn]
    };
    // The centre of the front axle and its direction of travel.
    let front = |p: [f64; 3], s: f64| -> ((f64, f64), f64) {
        let r = rate(p, s);
        let (sin, cos) = p[2].sin_cos();
        (
            (p[0] + l * cos, p[1] + l * sin),
            (r[1] + l * r[2] * cos).atan2(r[0] - l * r[2] * sin),
        )
    };
    let shifted =
        |p: [f64; 3], k: [f64; 3], h: f64| -> [f64; 3] { std::array::from_fn(|i| p[i] + h * k[i]) };
    let ds = 0.01;
    let n = (length / ds).ceil() as usize;
    let mut p = [from.0 - l, from.1 + d, 0.0];
    let mut points = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let s = k as f64 * ds;
        points.push(front(p, s));
        // Runge-Kutta, fourth order.
        let k1 = rate(p, s);
        let k2 = rate(shifted(p, k1, ds / 2.0), s + ds / 2.0);
        let k3 = rate(shifted(p, k2, ds / 2.0), s + ds / 2.0);
        let k4 = rate(shifted(p, k3, ds), s + ds);
        p = std::array::from_fn(|i| p[i] + ds / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));
    }
    // The path of the centre of the front axle: one arc between each two
    // points, which leaves the first with its direction and ends on the
    // second.
    let segments = points
        .windows(2)
        .map(|w| {
            let ((a, from), (b, to)) = (w[0], w[1]);
            let chord = (b.0 - a.0).hypot(b.1 - a.1);
            let turned = (to - from + PI).rem_euclid(2.0 * PI) - PI;
            if turned.abs() < 1e-12 {
                Segment::Straight { length: chord }
            } else {
                Segment::Arc {
                    radius: chord / (2.0 * (turned.abs() / 2.0).sin()),
                    sweep: turned,
                }
            }
        })
        .collect();
    let ((x, y), heading) = points[0];
    Path {
        start: Pose { x, y, heading },
        segments,
    }
}

/// The measures of a turn centred on (0, `radius`) that starts after
/// `approach` metres of `path`.
fn measured(v: &steerline_engine::Vehicle, path: &Path, approach: f64, radius: f64) -> Turn {
    let frames = simulate(v, path, 0.01);
    let sw = preview(v, &frames, 5.0);
    let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
    let from = frames
        .iter()
        .position(|f| f.s >= approach)
        .expect("path long enough");
    let mut outer: f64 = 0.0;
    let mut inner = f64::INFINITY;
    for f in &frames[from..] {
        for (u, pose) in v.units.iter().zip(&f.units) {
            for p in unit_outline(u, pose) {
                inner = inner.min(from_centre(&p));
            }
        }
        // The outer path is the front unit's front corner, inside the turn
        // (past its start, x ≥ 0): on the approach every point is farther.
        for p in unit_outline(&v.units[0], &f.units[0]) {
            if p.0 >= 0.0 {
                outer = outer.max(from_centre(&p));
            }
        }
    }
    let mut inner_wheel = f64::INFINITY;
    for trace in &sw.wheels {
        for p in &trace[from..] {
            inner_wheel = inner_wheel.min(from_centre(p));
        }
    }
    let articulation = frames
        .iter()
        .filter_map(|f| f.articulation.first())
        .map(|a| a.abs())
        .fold(0.0, f64::max)
        .to_degrees();
    let last_articulation = frames
        .iter()
        .map(|f| f.articulation.iter().skip(1).sum::<f64>().abs())
        .fold(0.0, f64::max)
        .to_degrees();
    let articulations = (1..v.units.len())
        .map(|joint| {
            frames
                .iter()
                .filter_map(|f| f.articulation.get(joint - 1))
                .map(|a| a.abs())
                .fold(0.0, f64::max)
                .to_degrees()
        })
        .collect();
    Turn {
        centreline: radius,
        inner: inner.min(inner_wheel),
        inner_wheel,
        outer,
        articulation,
        last_articulation,
        articulations,
    }
}

/// Outer and inner radius of the swept footprint of `v` in a steady left
/// turn with the centre of its front axle on `radius`: its farthest corner,
/// and the nearest point of its body sides or its wheel traces.
pub fn steady_radii(v: &steerline_engine::Vehicle, radius: f64) -> (f64, f64) {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 8.0 * PI,
        }],
    };
    let frames = simulate(v, &path, 0.01);
    let sw = preview(v, &frames, 5.0);
    let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
    let from = frames
        .iter()
        .position(|f| f.s > 6.0 * PI * radius)
        .expect("path long enough");
    let mut outer: f64 = 0.0;
    let mut inner = f64::INFINITY;
    for f in &frames[from..] {
        for (u, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(u, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                outer = outer.max(from_centre(&(ax, ay)));
                // The nearest point of the side to the next corner.
                let (bx, by) = corners[(i + 1) % corners.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let along = (-ax * dx + (radius - ay) * dy) / (dx * dx + dy * dy);
                let t = along.clamp(0.0, 1.0);
                inner = inner.min(from_centre(&(ax + t * dx, ay + t * dy)));
            }
        }
    }
    // The innermost point may be a wheel's outer face, where it reaches the
    // body side or passes it; the traces follow that face on both sides.
    for trace in &sw.wheels {
        for p in &trace[from..] {
            inner = inner.min(from_centre(p));
        }
    }
    (outer, inner)
}

/// The radius of the centre of each unit's rear axle in a steady turn with
/// the first one's on `rear`, or `None` if a towed unit cannot hold that
/// circle: its hitch turns within the distance from it to its own axle.
pub fn steady_rear_axles(v: &steerline_engine::Vehicle, rear: f64) -> Option<Vec<f64>> {
    let mut radii = vec![rear];
    for pair in v.units.windows(2) {
        let hitch = radii[radii.len() - 1].hypot(pair[0].hitch_from_rear_axle.unwrap());
        let towed = pair[1].towed_from_hitch.unwrap();
        if hitch <= towed {
            return None;
        }
        radii.push((hitch * hitch - towed * towed).sqrt());
    }
    Some(radii)
}

/// Whether the last unit's rear wheels were moved out past the body side
/// (track + tyre wider than the body), to meet a published inner radius.
pub fn rear_track_opened(id: &str) -> bool {
    let v = vehicle(id);
    let u = v.units.last().unwrap();
    u.rear_axle.track + u.rear_axle.tyre_width > u.width + 1e-9
}
