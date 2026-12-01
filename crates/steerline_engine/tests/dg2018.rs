//! The Peruvian design vehicles (MTC, Manual de Carreteras: Diseño
//! Geométrico DG-2018, Tablas 202.02 to 202.11) against the 180° row of
//! their turning tables: a straight approach, a 180° turn at full lock and a
//! straight exit, as the Figuras 202.xx draw it. Each vehicle's `max_steer`
//! is derived from the published minimum radius of the outer wheel (Tabla
//! 202.01, tests/published_radius.rs); here the rest of the footprint must
//! be at least as wide as the table's, the articulation the published one,
//! and the steering angle the printed one.

mod common;

use common::{minimum_turn, rear_track_opened, vehicle};

/// What the table prints on the inside: the innermost point of the vehicle
/// (I) or of its inner rear wheel (J). The bus tables print only J.
#[derive(Clone, Copy, Debug)]
enum Inside {
    Vehicle,
    Wheel,
}

/// One row of a turning table, at 180°: radii in metres, angles in degrees.
struct Row {
    id: &'static str,
    /// Largest radius of the vehicle's outside (E).
    e: f64,
    /// Smallest radius on the inside, of the kind `which` says.
    inside: f64,
    which: Inside,
    steer: f64,
    articulation: Option<f64>,
}

/// Tablas 202.03, 202.04, 202.07 and 202.11, at 180°.
const TABLE: [Row; 4] = [
    Row {
        id: "dg2018-b2",
        e: 14.37,
        inside: 7.30,
        which: Inside::Wheel,
        steer: 39.3,
        articulation: None,
    },
    Row {
        id: "dg2018-b3-1",
        e: 15.15,
        inside: 8.87,
        which: Inside::Wheel,
        steer: 33.2,
        articulation: None,
    },
    Row {
        id: "dg2018-t2s1",
        e: 14.27,
        inside: 2.22,
        which: Inside::Vehicle,
        steer: 25.9,
        articulation: Some(65.4),
    },
    Row {
        id: "dg2018-t3s3",
        e: 14.22,
        inside: 3.24,
        which: Inside::Vehicle,
        steer: 23.2,
        articulation: Some(62.1),
    },
];

/// Where a measure is fitted to meet the published inside radius (rear wheels
/// opened past the body side, or a kingpin placed where the standard does not
/// say; the vehicle's file says by how much), the model's inner path may fall
/// at most this far inside it, in metres, so that a change shows.
const INNER_FIT: f64 = 0.003;

/// The semitrailers whose kingpin, ahead of the drive axle, is fitted to the
/// published inside radius I: Tabla 202.01 gives the axle spacings only.
const FITTED_KINGPIN: [&str; 2] = ["dg2018-t2s1", "dg2018-t3s3"];

/// The tables print the radii to the centimetre. E depends only on the
/// published radius of the outer wheel R, the wheelbase L and the front
/// overhang FOH (at steady lock E = sqrt(R^2 + 2 L FOH + FOH^2); with the
/// outer edge of the wheel at the body side, the width cancels), so nothing
/// is left to set: the model's E may fall below the printed one by no more
/// than its rounding, in metres (14,27 stands for 14,265 to 14,275).
const ROUNDING: f64 = 0.005;

/// How far the articulation reached may fall short of the published one, in
/// degrees.
const ARTICULATION_SLACK: f64 = 1.0;

/// How far the printed steering angle may be from the model's, in degrees.
const STEER_SLACK: f64 = 0.1;

/// The B2 and B3-1 print an angle below the one their published radius of
/// the outer wheel and wheelbase give (39,3° against 40,13° for the B2; 33,2°
/// against 33,44° for the B3-1): in their tables the angle still rises from
/// the 150° row to the 180° one, so it is the largest reached in that turn,
/// not the lock. The radius rules: the model turns with the larger angle, the
/// side on which the inner path is wider. Stated in each vehicle's file.
const STEER_FROM_THE_RADIUS: [&str; 2] = ["dg2018-b2", "dg2018-b3-1"];

/// The angle the tables print: that of the outer front wheel, the line from
/// the turn centre to its outer edge against the rear axle line,
/// atan(L / (L / tan δ + d)), with d from the axle centre to that edge. The
/// light vehicle (Tabla 202.02, 27,7° for L = 3,40 m and R = 7,30 m) and the
/// semitrailers print exactly this, asin(L / R).
fn printed_angle(id: &str) -> f64 {
    let v = vehicle(id);
    let axle = v.units[0].steer_axle.as_ref().unwrap();
    let d = (axle.track + axle.tyre_width) / 2.0;
    let l = v.wheelbase();
    (l / (l / v.max_steer.tan() + d)).atan().to_degrees()
}

#[test]
fn the_180_degree_turn_is_at_least_as_wide_as_the_table() {
    let mut failures = Vec::new();
    for Row {
        id,
        e,
        inside,
        which,
        steer,
        articulation,
    } in TABLE
    {
        let t = minimum_turn(id);
        let angle = printed_angle(id);
        let inner = match which {
            Inside::Vehicle => t.inner,
            Inside::Wheel => t.inner_wheel,
        };
        println!(
            "{id}: E {:.3} m, {which:?} inside {inner:.4} m, steering {angle:.2}°, articulation {:.2}°",
            t.outer, t.articulation
        );
        if t.outer < e - ROUNDING {
            failures.push(format!(
                "{id}: E {:.3} m inside the published {e} m",
                t.outer
            ));
        }
        if inner > inside {
            failures.push(format!(
                "{id}: inside path {inner:.4} m outside the published {inside} m"
            ));
        } else if (rear_track_opened(id) || FITTED_KINGPIN.contains(&id))
            && inner < inside - INNER_FIT
        {
            failures.push(format!(
                "{id}: fitted to the published inside radius, but the inside path {inner:.4} m is more than {INNER_FIT} m inside the published {inside} m"
            ));
        }
        if STEER_FROM_THE_RADIUS.contains(&id) {
            if angle <= steer {
                failures.push(format!(
                    "{id}: steering {angle:.2}° not above the printed {steer}°"
                ));
            }
        } else if (angle - steer).abs() > STEER_SLACK {
            failures.push(format!(
                "{id}: steering {angle:.2}° against the printed {steer}°"
            ));
        }
        if let Some(a) = articulation {
            if t.articulation < a - ARTICULATION_SLACK {
                failures.push(format!(
                    "{id}: articulation {:.2}° against the published {a}°",
                    t.articulation
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
