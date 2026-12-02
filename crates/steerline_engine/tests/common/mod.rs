//! The minimum turn the standards draw: a straight approach, a 180° left
//! turn at full lock with the centre of the front axle on its smallest
//! circle, and a straight exit; centre (0, radius). Shared by the tests that
//! hold a built-in vehicle to a published 180° turn (aashto.rs, redevu.rs,
//! dg2018.rs). Each of them reads only some of the fields.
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
    /// Radius of the centre of the front axle.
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
    let frames = simulate(v, &path, 0.01);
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
    Turn {
        centreline: radius,
        inner: inner.min(inner_wheel),
        inner_wheel,
        outer,
        articulation,
        last_articulation,
    }
}

/// Whether the last unit's rear wheels were moved out past the body side
/// (track + tyre wider than the body), to meet a published inner radius.
pub fn rear_track_opened(id: &str) -> bool {
    let v = vehicle(id);
    let u = v.units.last().unwrap();
    u.rear_axle.track + u.rear_axle.tyre_width > u.width + 1e-9
}
