//! Ireland's design vehicles against *Geometric Design of Junctions* of
//! Transport Infrastructure Ireland (DN-GEO-03060, May 2023): the dimensions, the
//! track and the height that the sheets of its Appendix A print (pp. 170 and
//! 171), the rings of its single-lane roundabouts (Table 6.1, p. 75) and its lanes
//! round a curve (Table 5.6, p. 53). The turning radius of each sheet is checked in
//! tests/published_radius.rs, and its lock-to-lock time, in tests/lock_to_lock.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, steady_rear_axles, vehicle};
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The heights of the car and of the two buses are not the printed ones
/// (`HIGHER_THAN_PRINTED`).
const DESIGNS: [Design; 6] = [
    Design {
        id: "ie-dngeo-automovil",
        row: "DB32 Private Car",
        length: 4.223,
        widths: &[1.715],
        heights: &[1.94],
        axles: &[0.762, 3.454],
        hitches: &[],
    },
    Design {
        id: "ie-dngeo-bus",
        row: "'Standard' Rigid Bus",
        length: 12.0,
        widths: &[2.55],
        heights: &[3.4],
        axles: &[2.8, 8.8],
        hitches: &[],
    },
    Design {
        id: "ie-dngeo-bus-articulado",
        row: "Bendi-Bus",
        length: 17.87,
        widths: &[2.5, 2.5],
        heights: &[3.4, 3.4],
        axles: &[2.65, 8.85, 14.95],
        hitches: &[9.85],
    },
    Design {
        id: "ie-dngeo-camion",
        row: "11m (Large) Rigid Truck (12.5m min. radius)",
        length: 11.0,
        widths: &[2.5],
        heights: &[4.25],
        axles: &[1.25, 7.1, 8.5],
        hitches: &[],
    },
    Design {
        id: "ie-dngeo-semirremolque",
        row: "FTA Design Articulated Vehicle (1998)",
        length: 16.48,
        widths: &[2.55, 2.55],
        heights: &[3.87, 3.87],
        axles: &[1.36, 5.16, 10.95, 12.28, 13.61],
        hitches: &[4.48],
    },
    Design {
        id: "ie-dngeo-camion-remolque",
        row: "FTA Design Drawbar Vehicle (1998)",
        length: 18.751,
        widths: &[2.55, 2.55],
        heights: &[3.745, 3.745],
        axles: &[1.365, 6.265, 7.641, 14.141, 15.641],
        hitches: &[8.741],
    },
];

/// Each name ends with «(DN-GEO-03060)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (DN-GEO-03060)");
}

/// The side views draw the axles where the standard puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_standard() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its king pin or coupling goes.
#[test]
fn the_couplings_are_where_the_standard_puts_them() {
    assert_couplings(&DESIGNS);
}

/// The length of each body as its sheet prints it, in metres, in the order of
/// `DESIGNS`; on the articulated bus, that of each one up to the articulation.
const BODIES: [&[f64]; 6] = [
    &[4.223],
    &[12.0],
    &[9.85, 8.02],
    &[11.0],
    &[6.16, 13.61],
    &[10.175, 7.82],
];

/// What the bellows of the articulated bus takes from each body, ahead of the
/// articulation and behind it, in metres. The sheet draws it 0,60 to 0,64 m long
/// on each side, but the front body also covers the wheel of the second axle,
/// which the sheet draws over the bellows.
const BELLOWS: [f64; 2] = [0.5, 0.6];

/// Each body is as long as its sheet prints it.
#[test]
fn each_body_keeps_its_printed_length() {
    for (d, printed) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), printed.len(), "{}", d.id);
        for (n, (u, length)) in units.iter().zip(printed).enumerate() {
            let bellows = match d.id {
                "ie-dngeo-bus-articulado" => BELLOWS[n],
                _ => 0.0,
            };
            let gap = u.length + bellows - length;
            assert!(gap.abs() < MM, "{}: {} m", d.id, u.length);
        }
    }
}

/// The track that each sheet prints, in metres, in the order of `DESIGNS`:
/// «Track Width», or «Max Track Width» on the car and the two combinations. It
/// is read between the outer faces of the tyres: on the truck and the
/// articulated bus it equals the width of the body.
const TRACKS: [f64; 6] = [1.629, 2.35, 2.5, 2.5, 2.47, 2.47];

/// The wheels stand where that track puts them: at the sides of the truck and
/// of the articulated bus, and inside those of the other four, 0,043 m on the
/// car, 0,10 m on the bus and 0,04 m on the two combinations.
#[test]
fn the_wheels_keep_the_printed_track() {
    for (d, track) in DESIGNS.iter().zip(TRACKS) {
        assert_wheels_at_the_sides(d, (d.widths[0] - track) / 2.0);
    }
}

/// The height that each sheet prints («Overall Body Height»), in metres, in
/// the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 6] = [1.392, 3.069, 2.751, 4.25, 3.87, 3.745];

/// The vehicles that do not take the printed height, but that of a real, higher
/// one: the car, that of a sport utility vehicle sold in Ireland; the bus, that
/// of the electric single-decker that runs there; and the articulated bus,
/// printed lower than any in the library, that of the tallest one sold in the
/// European Union whose maker's sheet the library quotes.
const HIGHER_THAN_PRINTED: [&str; 3] = [
    "ie-dngeo-automovil",
    "ie-dngeo-bus",
    "ie-dngeo-bus-articulado",
];

#[test]
fn no_vehicle_is_lower_than_its_sheet_prints() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            if HIGHER_THAN_PRINTED.contains(&d.id) {
                assert!(height.metres > printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Reference), "{}", d.id);
                let derived = height.derived.as_deref().unwrap_or_default();
                let quoted = format!("La norma imprime {printed:.3} m").replace('.', ",");
                assert!(derived.starts_with(&quoted), "{}: {derived}", d.id);
            } else {
                assert_eq!(height.metres, printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
            }
        }
    }
}

/// Outer and inner radius of the ring that `v` sweeps in a steady turn with
/// its first rear axle on `rear`, its farthest corner and its nearest side, or
/// `None` on a circle that its trailer cannot hold.
fn ring(v: &Vehicle, rear: f64) -> Option<(f64, f64)> {
    let axles = steady_rear_axles(v, rear)?;
    let (mut outer, mut inner) = (0.0_f64, f64::INFINITY);
    for (r, u) in axles.iter().zip(&v.units) {
        let half = u.width / 2.0;
        let ahead = u.rear_axle.position;
        outer = outer.max((r + half).hypot(ahead.max(u.length - ahead)));
        inner = inner.min(r - half);
    }
    Some((outer, inner))
}

/// The tightest steady turn of `v` whose ring meets `fits`, by the radius of
/// its first rear axle: never tighter than full lock. A ring that meets it
/// meets it in every wider turn.
fn tightest(v: &Vehicle, fits: impl Fn((f64, f64)) -> bool) -> f64 {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 200.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if ring(v, middle).is_some_and(&fits) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// The semi-trailer cannot hold the circle of its tractor's radius: it is that
/// of a short turn, like an intersection's, and in a longer one the trailer
/// would close in to the centre. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(
            steady.is_none(),
            d.id == "ie-dngeo-semirremolque",
            "{}",
            d.id
        );
    }
}

/// Table 6.1 (p. 75): the ring that the design vehicle of the single-lane
/// roundabouts takes, from R1 to R2 in Figure 6.6 (p. 74), in metres, 1 m clear
/// of the central island and of the outer kerb.
const RINGS: [(f64, f64); 8] = [
    (3.0, 13.0),
    (4.0, 13.4),
    (5.0, 13.9),
    (6.0, 14.4),
    (7.0, 15.0),
    (8.0, 15.6),
    (9.0, 16.3),
    (10.0, 17.0),
];

/// How far outside R2 the front corner of the articulated bus passes on the
/// smallest roundabout, in metres: at full lock, its kerb radius of 11,5 m puts
/// that corner on 13,12 m. The standard lets the design vehicle enter the 1 m
/// of clearance by up to 0,3 m (p. 73).
const ARTICULATED_BUS_OVER_THE_SMALLEST_RING: f64 = 0.12;

/// How far outside R1 the inner side of the semi-trailer passes, ring by ring,
/// in metres. The table is not that of this vehicle: it comes from the former
/// *Geometric Design of Roundabouts* (DN-GEO-03033, January 2009), whose design
/// vehicle is 15,5 m long, with a single axle at the rear of the trailer, and
/// which says that a 16,5 m one asks for less (7.15, p. 7/3).
const SEMITRAILER_CLEAR_OF_THE_RING: [f64; 8] = [3.02, 2.64, 2.38, 2.09, 1.91, 1.70, 1.59, 1.47];

/// Each vehicle goes round the eight roundabouts of the table inside its ring.
#[test]
fn each_vehicle_fits_the_rings_of_the_roundabouts() {
    let mut failures = Vec::new();
    for d in &DESIGNS {
        let v = vehicle(d.id);
        for (n, (r1, r2)) in RINGS.into_iter().enumerate() {
            let rear = tightest(&v, |(outer, _)| outer >= r2);
            let (outer, inner) = ring(&v, rear).unwrap();
            let (over, clear) = (outer - r2, inner - r1);
            println!(
                "{}: {over:.3} m over {r2} m, {clear:.3} m clear of {r1} m",
                d.id
            );
            let expected = match (d.id, n) {
                ("ie-dngeo-bus-articulado", 0) => ARTICULATED_BUS_OVER_THE_SMALLEST_RING,
                _ => 0.0,
            };
            if (over - expected).abs() > 0.005 || clear < 0.0 {
                failures.push(format!("{}, {r2} m: {over:.3}, {clear:.3} m", d.id));
            }
            let gap = SEMITRAILER_CLEAR_OF_THE_RING[n];
            if d.id == "ie-dngeo-semirremolque" && (clear - gap).abs() > 0.01 {
                failures.push(format!("{r1} m: {clear:.3} m clear, not {gap} m"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// From the king pin of the table's own design vehicle to its single axle, in
/// metres. Neither standard prints it: it is fitted to the table. This one figure
/// gives the eight rings; 0,10 m more or less misses the smallest one by 0,27 or
/// 0,19 m.
const KING_PIN_TO_AXLE: f64 = 9.80;

/// The table's own design vehicle, drawn with the tractor of these sheets,
/// sweeps its eight rings, to 5 cm: the gap of the semi-trailer is that of two
/// different vehicles, not of the model.
#[test]
fn the_rings_are_those_of_a_15_5_m_vehicle_with_a_single_rear_axle() {
    let mut v = vehicle("ie-dngeo-semirremolque");
    let king_pin = v.units[0].rear_axle.position + v.units[0].hitch_from_rear_axle.unwrap();
    let trailer = &mut v.units[1];
    trailer.length = 15.5 - king_pin + trailer.front_overhang;
    trailer.rear_axle.position = trailer.front_overhang + KING_PIN_TO_AXLE;
    trailer.rear_overhang = trailer.length - trailer.rear_axle.position;
    trailer.towed_from_hitch = Some(KING_PIN_TO_AXLE);
    for (r1, r2) in RINGS {
        let rear = tightest(&v, |(outer, _)| outer >= r2);
        let (_, inner) = ring(&v, rear).unwrap();
        println!("{r2} m: inner side on {inner:.3} m against {r1} m");
        assert!((inner - r1).abs() <= 0.05, "{r2} m: {inner:.3}, not {r1} m");
    }
}

/// Table 5.6 (p. 53): the width of a single lane round a curve, by its inner
/// radius, in metres. Table F.2 (p. 201) repeats it, as wide enough for the
/// swept path of a heavy goods vehicle.
const LANES: [(f64, f64); 9] = [
    (10.0, 8.4),
    (15.0, 7.1),
    (20.0, 6.2),
    (25.0, 5.7),
    (30.0, 5.3),
    (40.0, 4.7),
    (50.0, 4.4),
    (75.0, 4.0),
    (100.0, 3.8),
];

/// The width of lane that the semi-trailer leaves free, curve by curve, in
/// metres: the table gives lanes, not swept paths, without saying how much room
/// they leave, and the standard sizes its priority junctions, those of this
/// table, for a 16,5 m vehicle that turns wider than the permitted ones (4.3,
/// p. 30).
const SEMITRAILER_ROOM_IN_THE_LANE: [f64; 9] =
    [2.57, 2.11, 1.73, 1.56, 1.40, 1.12, 1.01, 0.88, 0.82];

/// With its inner side on each radius of the table, every vehicle sweeps less
/// than the lane.
#[test]
fn each_vehicle_fits_the_lanes_of_the_curves() {
    let mut failures = Vec::new();
    for d in &DESIGNS {
        let v = vehicle(d.id);
        for (n, (radius, width)) in LANES.into_iter().enumerate() {
            let rear = tightest(&v, |(_, inner)| inner >= radius);
            let (outer, inner) = ring(&v, rear).unwrap();
            let room = width - (outer - inner);
            println!("{}: {room:.3} m of {width} m free on {radius} m", d.id);
            if (inner - radius).abs() > 0.001 || room < 0.0 {
                failures.push(format!("{}, {radius} m: {inner:.3}, {room:.3} m", d.id));
            }
            let gap = SEMITRAILER_ROOM_IN_THE_LANE[n];
            if d.id == "ie-dngeo-semirremolque" && (room - gap).abs() > 0.01 {
                failures.push(format!("{radius} m: {room:.3} m free, not {gap} m"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The simulation sweeps the ring that these tests compute, on the smallest
/// roundabout of the table, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_ring() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = tightest(&v, |(outer, _)| outer >= RINGS[0].1);
        let (outer, inner) = ring(&v, rear).unwrap();
        let (o, i) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: outer {o:.4} m, inner {i:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}
