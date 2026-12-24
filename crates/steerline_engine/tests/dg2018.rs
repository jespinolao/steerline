//! The Peruvian design vehicles (MTC, Manual de Carreteras: Diseño
//! Geométrico DG-2018, Tablas 202.02 to 202.11) against the 180° row of
//! their turning tables: a straight approach, a 180° turn and a straight
//! exit, as the Figuras 202.xx draw it. Each vehicle's `max_steer` is derived
//! from the published minimum radius of the outer wheel (Tabla 202.01,
//! tests/published_radius.rs); here the rest of the footprint must be at
//! least as wide as the table's, each articulation the published one, and
//! the steering angle the printed one.

mod common;

use common::{minimum_turn, rear_track_opened, table_turn, vehicle, Turn};

/// What the table prints on the inside: the innermost point of the vehicle
/// (I) or of its inner rear wheel (J). The bus tables print only J; the
/// articulated bus, I.
#[derive(Clone, Copy, Debug)]
enum Inside {
    Vehicle,
    Wheel,
}

/// How the 180° turn is driven.
#[derive(Clone, Copy, Debug)]
enum Drive {
    /// The library's (`minimum_turn`): the centre of the front axle on its
    /// smallest circle from the start of the turn.
    FullLock,
    /// The tables' own (`table_turn`, §202.04, p. 28): the outer edge of the
    /// outer front wheel on the published radius from the start of the turn.
    OuterWheel(f64),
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
    /// Largest articulation at each joint, from the front.
    articulations: &'static [f64],
    drive: Drive,
}

/// Tablas 202.03 to 202.11, at 180°.
const TABLE: [Row; 9] = [
    Row {
        id: "dg2018-b2",
        e: 14.37,
        inside: 7.30,
        which: Inside::Wheel,
        steer: 39.3,
        articulations: &[],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-b3-1",
        e: 15.15,
        inside: 8.87,
        which: Inside::Wheel,
        steer: 33.2,
        articulations: &[],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-b4-1",
        e: 15.72,
        inside: 8.74,
        which: Inside::Wheel,
        steer: 34.1,
        articulations: &[],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-ba-1",
        e: 14.33,
        inside: 7.72,
        which: Inside::Vehicle,
        steer: 31.4,
        articulations: &[33.6],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-t2s1",
        e: 14.27,
        inside: 2.22,
        which: Inside::Vehicle,
        steer: 25.9,
        articulations: &[65.4],
        drive: Drive::FullLock,
    },
    // Its whole chain is published (hitch, drawbar and trailer), so nothing
    // is left to fit, and the library's turn does not give its table: 0,48 m
    // outside I, with articulations of 21,2° and 49,9°. The tables' own turn
    // gives the row (E 13,740 m, I 1,789 m, 22,2° and 52,3°). Stated in its
    // file.
    Row {
        id: "dg2018-c2r1",
        e: 13.74,
        inside: 1.79,
        which: Inside::Vehicle,
        steer: 50.1,
        articulations: &[22.2, 52.3],
        drive: Drive::OuterWheel(12.80),
    },
    Row {
        id: "dg2018-t3s2s2",
        e: 14.22,
        inside: 5.53,
        which: Inside::Vehicle,
        steer: 23.2,
        articulations: &[35.8, 47.0],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-t3s2s1s2",
        e: 14.22,
        inside: 6.68,
        which: Inside::Vehicle,
        steer: 23.4,
        articulations: &[29.9, 20.3, 32.9],
        drive: Drive::FullLock,
    },
    Row {
        id: "dg2018-t3s3",
        e: 14.22,
        inside: 3.24,
        which: Inside::Vehicle,
        steer: 23.2,
        articulations: &[62.1],
        drive: Drive::FullLock,
    },
];

/// Where a measure is fitted to meet the published inside radius (rear wheels
/// opened past the body side, or a kingpin placed where the standard does not
/// say; the vehicle's file says by how much), the model's inner path may fall
/// at most this far inside it, in metres, so that a change shows.
const INNER_FIT: f64 = 0.003;

/// The tractor-semitrailers whose kingpin, ahead of the drive axle, is fitted
/// to the published inside radius I: Tabla 202.01 gives the axle spacings
/// only.
const FITTED_KINGPIN: [&str; 4] = [
    "dg2018-t2s1",
    "dg2018-t3s2s2",
    "dg2018-t3s2s1s2",
    "dg2018-t3s3",
];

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

/// These print an angle below the one their published radius of the outer
/// wheel and wheelbase give (39,3° against 40,13° for the B2; 33,2° against
/// 33,44° for the B3-1; 34,1° against 34,45° for the B4-1; 31,4° against
/// 31,56° for the BA-1; 50,1° against 53,58° for the C2R1): in their tables
/// the angle still rises from the 150° row to the 180° one, so it is the
/// largest reached in that turn, not the lock. The radius rules: the model
/// turns with the larger angle, by these degrees, the side on which the inner
/// path is wider. Stated in each vehicle's file. The gaps stay in sight here.
const STEER_FROM_THE_RADIUS: [(&str, f64); 5] = [
    ("dg2018-b2", 0.83),
    ("dg2018-b3-1", 0.24),
    ("dg2018-b4-1", 0.35),
    ("dg2018-ba-1", 0.16),
    ("dg2018-c2r1", 3.48),
];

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

fn driven(id: &str, drive: Drive) -> Turn {
    match drive {
        Drive::FullLock => minimum_turn(id),
        Drive::OuterWheel(radius) => table_turn(id, radius),
    }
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
        articulations,
        drive,
    } in TABLE
    {
        let t = driven(id, drive);
        let angle = printed_angle(id);
        let inner = match which {
            Inside::Vehicle => t.inner,
            Inside::Wheel => t.inner_wheel,
        };
        println!(
            "{id} ({drive:?}): E {:.3} m, {which:?} inside {inner:.4} m, steering {angle:.2}°, articulations {:.2?}°",
            t.outer, t.articulations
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
        if let Some(&(_, more)) = STEER_FROM_THE_RADIUS.iter().find(|s| s.0 == id) {
            if (angle - steer - more).abs() > 0.0075 {
                failures.push(format!(
                    "{id}: steering {angle:.3}° not {more}° above the printed {steer}°"
                ));
            }
        } else if (angle - steer).abs() > STEER_SLACK {
            failures.push(format!(
                "{id}: steering {angle:.2}° against the printed {steer}°"
            ));
        }
        if t.articulations.len() != articulations.len() {
            failures.push(format!(
                "{id}: {} joints, and the table prints {}",
                t.articulations.len(),
                articulations.len()
            ));
        }
        for (joint, (reached, &a)) in t.articulations.iter().zip(articulations).enumerate() {
            if *reached < a - ARTICULATION_SLACK {
                failures.push(format!(
                    "{id}: articulation {reached:.2}° at joint {} against the published {a}°",
                    joint + 1
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// How far outside its published inside radius the truck with trailer passes in the
/// library's turn, in metres: its row only comes out of the tables' own. Stated in
/// its file. The gap stays in sight here.
const C2R1_INNER_UNREACHED: f64 = 0.48;

#[test]
fn in_the_turn_of_the_library_the_truck_with_trailer_stays_outside_its_table() {
    let row = TABLE.iter().find(|row| row.id == "dg2018-c2r1").unwrap();
    let outside = minimum_turn(row.id).inner - row.inside;
    println!("{outside:.4} m outside");
    assert!(
        (outside - C2R1_INNER_UNREACHED).abs() < ROUNDING,
        "{outside:.4} m"
    );
}
