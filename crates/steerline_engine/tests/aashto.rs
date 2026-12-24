//! The AASHTO tractor-semitrailers against their minimum turning paths: a
//! 180° turn with the centre of the front axle on the centreline turning
//! radius (CTR), between a straight approach and a straight exit. The inside
//! radius is reached on the exit: once the tractor straightens, the trailer
//! still closes in on the centre for a while. Each vehicle's `max_steer` is
//! derived from the published minimum design turning radius
//! (tests/published_radius.rs); here the rest of the footprint must be at
//! least as wide as the published path, and the articulation the trailer
//! reaches must be the published one. The rigid BUS-12 [BUS-40] and
//! SU-12 [SU-40] are held to their published CTR and minimum inside radius
//! on the same turn. So are the recreational vehicles (the motor home MH and
//! the P/T, P/B and MH/B combinations), whose `max_steer` is derived from
//! their CTR instead, with their minimum design turning radius placing the
//! outer front wheel; they are also held to the outer path of the front
//! unit that their figures print. And so are the nine vehicles read in
//! Paraguay's *Manual de Carreteras*, which reproduces the edition of 2011.

mod common;

use common::{minimum_turn, rear_track_opened, steady_radii, vehicle};

/// (vehicle id, CTR, minimum inside radius, articulation reached), in metres
/// and degrees, as published. The inside radius is the smaller of the metric
/// table and its value in feet: WB-20 0,59 m in the table, 1.9 ft = 0,579 m.
/// Published in AASHTO 2018: Table 2-5b «Minimum Turning Radii of Design
/// Vehicles (Metric Units)», p. 2-60, the same radii in feet in Table 2-5a,
/// p. 2-59, and each vehicle's figure «Minimum Turning Path for … Design
/// Vehicle», Figures 2-22 to 2-25, pp. 2-75 to 2-78.
const PUBLISHED: [(&str, f64, f64, f64); 4] = [
    ("aashto-wb-12", 10.97, 5.88, 46.0),
    ("aashto-wb-19", 12.50, 2.25, 65.0),
    ("aashto-wb-20", 12.50, 0.579, 68.5),
    ("aashto-wb-20d", 12.47, 5.822, 35.1),
];

/// The WB-19 [WB-62] figure also prints the outer swept radius: «46.3 ft max.
/// [14.11 m]».
const WB19_OUTER: f64 = 14.11;

/// So does the WB-20D [WB-67D] figure: «45.4 ft max. [13.83 m]».
const WB20D_OUTER: f64 = 13.83;

/// On the slack side only, in metres: how far the model's CTR or outer path
/// may fall inside the published one.
const SLACK: f64 = 0.03;

/// The trailers' wheels are opened just enough for the model's inner path to
/// pass through the published one or inside it (each vehicle's file says by
/// how much): never outside it, and at most this far inside, in metres, so
/// that a change narrowing or widening it shows.
const INNER_FIT: f64 = 0.003;

/// How far the articulation the trailer reaches may fall short of the
/// published one, in degrees (the figures print it to the degree, or to the
/// half degree). More than published means a trailer cutting in harder: the
/// inner path, checked on its own, says whether that is still wide enough.
const ARTICULATION_SLACK: f64 = 1.0;

#[test]
fn the_minimum_turn_is_at_least_as_wide_as_the_published_path() {
    let mut failures = Vec::new();
    for (id, ctr, inside, articulation) in PUBLISHED {
        let t = minimum_turn(id);
        println!(
            "{id}: CTR {:.3} m, inner {:.3} m, outer {:.3} m, articulation {:.2}°",
            t.centreline, t.inner, t.outer, t.articulation
        );
        // The model's CTR follows from max_steer: not tighter than published.
        if t.centreline < ctr - SLACK {
            failures.push(format!(
                "{id}: CTR {:.3} m inside the published {ctr} m",
                t.centreline
            ));
        }
        if t.inner > inside {
            failures.push(format!(
                "{id}: inner path {:.4} m outside the published {inside} m",
                t.inner
            ));
        } else if t.inner < inside - INNER_FIT {
            failures.push(format!(
                "{id}: inner path {:.4} m more than {INNER_FIT} m inside the published {inside} m",
                t.inner
            ));
        }
        if t.articulation < articulation - ARTICULATION_SLACK {
            failures.push(format!(
                "{id}: articulation {:.2}° against the published {articulation}°",
                t.articulation
            ));
        }
        if id == "aashto-wb-19" && t.outer < WB19_OUTER - SLACK {
            failures.push(format!(
                "{id}: outer path {:.3} m inside the published {WB19_OUTER} m",
                t.outer
            ));
        }
        if id == "aashto-wb-20d" && t.outer < WB20D_OUTER - SLACK {
            failures.push(format!(
                "{id}: outer path {:.3} m inside the published {WB20D_OUTER} m",
                t.outer
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// (vehicle id, CTR, minimum inside radius), in metres, as published for the
/// rigid design vehicles (same sources; the metric table and the feet agree
/// to their rounding: BUS-40 37.8 and 24.3 ft, SU-40 47.4 and 36.4 ft).
const RIGID: [(&str, f64, f64); 2] = [
    ("aashto-bus-12", 11.53, 7.41),
    ("aashto-su-12", 14.46, 11.09),
];

#[test]
fn the_minimum_turn_of_the_rigid_vehicles_is_at_least_as_wide_as_the_published_path() {
    let mut failures = Vec::new();
    for (id, ctr, inside) in RIGID {
        let t = minimum_turn(id);
        println!(
            "{id}: CTR {:.3} m, inner {:.3} m, outer {:.3} m",
            t.centreline, t.inner, t.outer
        );
        if t.centreline < ctr - SLACK {
            failures.push(format!(
                "{id}: CTR {:.3} m inside the published {ctr} m",
                t.centreline
            ));
        }
        if t.inner > inside {
            failures.push(format!(
                "{id}: inner path {:.4} m outside the published {inside} m",
                t.inner
            ));
        } else if rear_track_opened(id) && t.inner < inside - INNER_FIT {
            failures.push(format!(
                "{id}: rear wheels opened, but the inner path {:.4} m is more than {INNER_FIT} m inside the published {inside} m",
                t.inner
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// (vehicle id, CTR, minimum inside radius, articulation reached, outer path
/// of the front unit), in metres and degrees, as published for the
/// recreational design vehicles: the radii in Table 2-5b, p. 2-60 (in feet in
/// Table 2-5a, p. 2-59), and the articulation and the outer path, «… ft max.
/// [… m]», in their figures «Minimum Turning Path for … Design Vehicle»,
/// Figures 2-29 to 2-32, pp. 2-82 to 2-85. The motor home MH is rigid. Where
/// the metric value and the one in feet differ, each is read on the wide
/// side: the CTR and the outer path, the larger (MH 10,97 m in the table,
/// 36.0 ft = 10,973 m; its outer path 12,60 m in its figure, 41.4 ft =
/// 12,619 m), and the inside radius, the smaller (P/T 5,58 m in the table,
/// 18.3 ft = 5,578 m).
const RECREATIONAL: [(&str, f64, f64, f64, f64); 4] = [
    ("aashto-mh", 10.973, 7.92, 0.0, 12.62),
    ("aashto-p-t", 9.144, 5.578, 47.2, 10.46),
    ("aashto-p-b", 6.401, 2.438, 61.1, 7.75),
    ("aashto-mh-b", 14.021, 10.668, 30.0, 15.61),
];

#[test]
fn the_minimum_turn_of_the_recreational_vehicles_is_at_least_as_wide_as_the_published_path() {
    let mut failures = Vec::new();
    for (id, ctr, inside, articulation, outer) in RECREATIONAL {
        let t = minimum_turn(id);
        println!(
            "{id}: CTR {:.3} m, inner {:.4} m, outer {:.3} m, articulation {:.2}°",
            t.centreline, t.inner, t.outer, t.articulation
        );
        if t.centreline < ctr - SLACK {
            failures.push(format!(
                "{id}: CTR {:.3} m inside the published {ctr} m",
                t.centreline
            ));
        }
        if t.inner > inside {
            failures.push(format!(
                "{id}: inner path {:.4} m outside the published {inside} m",
                t.inner
            ));
        } else if rear_track_opened(id) && t.inner < inside - INNER_FIT {
            failures.push(format!(
                "{id}: rear wheels opened, but the inner path {:.4} m is more than {INNER_FIT} m inside the published {inside} m",
                t.inner
            ));
        }
        if t.articulation < articulation - ARTICULATION_SLACK {
            failures.push(format!(
                "{id}: articulation {:.2}° against the published {articulation}°",
                t.articulation
            ));
        }
        if t.outer < outer - SLACK {
            failures.push(format!(
                "{id}: outer path {:.3} m inside the published {outer} m",
                t.outer
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// (vehicle id, CTR, minimum inside radius, outer path of the front unit), in
/// metres, for the design vehicles read in Paraguay's *Manual de Carreteras*
/// (MOPC, revision of 2019), which reproduces those of AASHTO's edition of
/// 2011: Figuras 3.1_111, 3.1_112, 3.1_115 to 3.1_119, 3.1_126 and 3.1_127, pp.
/// 404 to 420. Each value is printed in metres and in feet, and read on the
/// wide side: the CTR and the outer path, the larger (the CITY-BUS's outer
/// path, 13,71 m and 45.0 ft = 13,716 m), and the inside radius, the smaller
/// (BUS-14 7,54 m and 24.7 ft = 7,529 m).
const FROM_PARAGUAY: [(&str, f64, f64, f64); 9] = [
    ("aashto-p", 6.401, 4.389, 7.75),
    ("aashto-su-9", 11.582, 8.64, 13.21),
    ("aashto-bus-14", 12.253, 7.529, 14.33),
    ("aashto-city-bus", 11.521, 7.45, 13.716),
    ("aashto-s-bus-11", 10.64, 7.25, 12.07),
    ("aashto-s-bus-12", 10.79, 7.71, 12.863),
    ("aashto-a-bus", 10.82, 6.49, 13.24),
    ("aashto-wb-28d", 23.774, 16.94, 25.12),
    ("aashto-wb-33d", 17.04, 4.19, 18.41),
];

/// The articulation the A-BUS reaches in its figure, in degrees: «AA1 =
/// 38.1°».
const A_BUS_ARTICULATION: f64 = 38.1;

/// The articulations the two doubles print, in degrees: «AA1 = 45.0°», that of
/// the tractor, and «AA2 = 70.0°», that of the trailers. The WB-33D reaches
/// them to 1° in its turn; the WB-28D, on its wide one, stays well below.
const DOUBLE_ARTICULATIONS: (f64, f64) = (45.0, 70.0);

/// How far outside its printed inside radius the WB-28D passes in the 180° turn of
/// its figure, in metres: the turn ends before its last trailer settles. That
/// radius is the one of the sustained turn, and there the model comes in to it, on
/// the printed centimetre. The gap stays in sight here.
const WB_28D_OUTSIDE_IN_180: f64 = 0.12;

#[test]
fn the_minimum_turn_of_the_vehicles_from_paraguay_is_at_least_as_wide_as_the_published_path() {
    let mut failures = Vec::new();
    for (id, ctr, inside, outer) in FROM_PARAGUAY {
        let t = minimum_turn(id);
        println!(
            "{id}: CTR {:.3} m, inner {:.4} m, outer {:.3} m, articulation {:.2}°",
            t.centreline, t.inner, t.outer, t.articulation
        );
        if t.centreline < ctr - SLACK {
            failures.push(format!(
                "{id}: CTR {:.3} m inside the published {ctr} m",
                t.centreline
            ));
        }
        // The WB-28D is held to its inside radius in the sustained turn.
        let (inner, inside) = if id == "aashto-wb-28d" {
            let outside = t.inner - inside;
            if (outside - WB_28D_OUTSIDE_IN_180).abs() > 0.005 {
                failures.push(format!("{id}: {outside:.4} m outside in the 180° turn"));
            }
            let v = vehicle(id);
            let steady = steady_radii(&v, v.min_front_axle_radius()).1;
            (steady, inside + 0.002)
        } else {
            (t.inner, inside)
        };
        if inner > inside || inner < inside - INNER_FIT {
            failures.push(format!(
                "{id}: inner path {inner:.4} m, not on the published {inside} m or up to {INNER_FIT} m inside it"
            ));
        }
        if t.outer < outer - SLACK {
            failures.push(format!(
                "{id}: outer path {:.3} m inside the published {outer} m",
                t.outer
            ));
        }
        let (tractor, trailers) = DOUBLE_ARTICULATIONS;
        if id == "aashto-wb-33d"
            && !((tractor - 1.0..=tractor).contains(&t.articulation)
                && (trailers - 1.0..=trailers).contains(&t.last_articulation))
        {
            failures.push(format!(
                "{id}: articulations {:.2}° and {:.2}°",
                t.articulation, t.last_articulation
            ));
        }
        if id == "aashto-a-bus" && t.articulation < A_BUS_ARTICULATION - ARTICULATION_SLACK {
            failures.push(format!(
                "{id}: articulation {:.2}° against the published {A_BUS_ARTICULATION}°",
                t.articulation
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
