//! South Africa's design vehicles against the *Guidelines for Human Settlement
//! Planning and Design*, the «Red Book» (volume 2, chapter 7, 2000): the
//! dimensions of its Table 7.2 (p. 4). The minimum turning radii of its Table 7.3
//! (p. 5) are checked in tests/published_radius.rs, at the outer front wheel.
//! Here, the other documents that give their radii: the three that a drawing of
//! the Johannesburg Roads Agency gives the car, and those
//! of the body and the wheel tracks that an earlier guide, UTG 1 (1986), prints
//! for the same truck and the same combinations.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, vehicle};

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The table prints no length: it is the sum of its dimensions. The heights
/// that the guide prints, 1,3 m and 2,6 m, are low ones, for sight distances:
/// those here come from the documents that each file cites.
const DESIGNS: [Design; 5] = [
    Design {
        id: "za-redbook-automovil",
        row: "Passenger car (P)",
        length: 4.8,
        widths: &[1.8],
        heights: &[2.0],
        axles: &[0.7, 3.8],
        hitches: &[],
    },
    Design {
        id: "za-redbook-camion",
        row: "Single unit (SU)",
        length: 9.1,
        widths: &[2.5],
        heights: &[4.3],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "za-redbook-bus",
        row: "Single unit bus (BUS)",
        length: 12.3,
        widths: &[2.6],
        heights: &[3.9],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "za-redbook-camion-remolque",
        row: "Single unit + trailer (SU+T)",
        length: 19.2,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.3, 1.25, 4.3],
        axles: &[1.2, 7.9, 11.3, 17.4],
        hitches: &[9.08, 11.3],
    },
    Design {
        id: "za-redbook-semirremolque",
        row: "Semi-trailer (WB-15)",
        length: 17.0,
        widths: &[2.5, 2.5],
        heights: &[4.3, 4.3],
        axles: &[0.9, 7.0, 16.4],
        hitches: &[7.0],
    },
];

/// Each name ends with «(Red Book 2000)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (Red Book 2000)");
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

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The radii that the drawing JRA-SD-RD-110 of the Johannesburg Roads Agency
/// (2014) gives the car, besides the 5,85 m of its outer front wheel: that of
/// the outside point of its front bumper, the figure of Table 7.3, and that of
/// its inside rear wheel, in metres. The drawing cites the Red Book, and its car
/// is as long and as wide as that of Table 7.2, but has the wheelbase of UTG 1
/// (1986), 2,85 m, and not 3,10 m.
const CAR_BUMPER: f64 = 6.20;
const CAR_INNER: f64 = 3.10;

/// How far outside those radii the car's front corner and its inner side pass,
/// in metres. The Red Book does not say where it measures its 6,2 m: UTG 1
/// (1986, p. 12) and the drawing put them at the body, and Malawi's Low Volume
/// Roads Manual (volume 2, 2020, p. B 3-6), at the outer front wheel, where the
/// country's regulations measure the turning radius. The smaller angle governs,
/// that of the wheel, 2,61° smaller than with the drawing's 5,85 m. The gaps
/// stay in sight here.
const CAR_CORNER_OUTSIDE: f64 = 0.38;
const CAR_INNER_UNREACHED: f64 = 0.47;

/// The car turns wider than on its drawing, by `CAR_CORNER_OUTSIDE` and
/// `CAR_INNER_UNREACHED`.
#[test]
fn the_car_turns_outside_the_radii_of_its_drawing() {
    let v = vehicle("za-redbook-automovil");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    println!("outer {outer:.3} m, inner {inner:.3} m");
    let gap = outer - CAR_BUMPER;
    assert!((gap - CAR_CORNER_OUTSIDE).abs() < 0.005, "{outer:.3}");
    let gap = inner - CAR_INNER;
    assert!((gap - CAR_INNER_UNREACHED).abs() < 0.005, "{inner:.3}");
}

/// The radii that Table 3.2 of UTG 1 (1986, p. 12) gives «the outer side of the
/// vehicle body» of the same truck and the same combinations, and how far
/// outside them their front corners pass with the outer front wheel on the
/// radius of the Red Book, in metres. The Red Book gives them 12,8, 14,0 and
/// 13,7 m: those of the wheel.
const BODY_RADII: [(&str, f64, f64); 3] = [
    ("za-redbook-camion", 13.38, 0.033),
    ("za-redbook-camion-remolque", 14.50, 0.112),
    ("za-redbook-semirremolque", 14.08, 0.044),
];

/// With the outer front wheel on the radius of the Red Book, the front corner
/// passes 3 to 11 cm outside the radius that UTG 1 gives the body.
#[test]
fn the_front_corners_pass_by_the_body_radii_of_utg_1() {
    for (id, body, outside) in BODY_RADII {
        let v = vehicle(id);
        let (outer, _) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: outer {outer:.3} m, body {body} m");
        assert!((outer - body - outside).abs() < 0.005, "{id}: {outer:.3}");
    }
}

/// The kerb radii of the wheel tracks that UTG 1 draws, «RK» (Figures 3.1 and
/// 3.2, pp. 13 and 14), in metres. The inner rear wheel runs 1,20 m outside the
/// kerb: half of what a lane of 3,7 m leaves beside a vehicle of 2,5 m, and
/// 0,6 m more.
const KERBS: [f64; 5] = [10.0, 15.0, 20.0, 30.0, 45.0];
const OFF_THE_KERB: f64 = 1.20;

/// The radii of the outer front wheel in those tracks, «ROF», one for each
/// kerb, in metres.
const TRUCK_TRACKS: [f64; 5] = [15.0, 19.6, 24.4, 34.2, 49.0];
const SEMITRAILER_TRACKS: [f64; 5] = [17.6, 21.6, 26.1, 35.4, 49.9];
const TRAILER_TRACKS: [f64; 5] = [18.4, 22.3, 26.6, 35.8, 50.2];

/// How far outside the inner rear wheel of those tracks the inner side of the
/// truck with trailer passes, for each kerb, in metres. The figure turns the
/// truck and the drawbar as one rigid piece of 10,10 m, so that its trailer
/// cuts in more, and prints 0,1 to 0,3 m more than its own formula gives; the
/// drawbar of the model turns on its hitch, as a real one does. The Red Book
/// does not print these figures. The gap stays in sight here.
const TRAILER_INNER_UNREACHED: [f64; 5] = [2.10, 1.53, 1.20, 0.86, 0.63];

/// How far outside the inner rear wheel of the tracks of UTG 1 the inner side
/// of `id` passes, for each kerb, with its outer front wheel on `tracks`.
fn outside_the_tracks(id: &str, tracks: [f64; 5]) -> [f64; 5] {
    let v = vehicle(id);
    let (wheelbase, half) = (v.wheelbase(), v.units[0].width / 2.0);
    let gaps = std::array::from_fn(|k| {
        let rear = (tracks[k].powi(2) - wheelbase.powi(2)).sqrt() - half;
        let (_, inner) = steady_radii(&v, rear.hypot(wheelbase));
        inner - KERBS[k] - OFF_THE_KERB
    });
    println!("{id}: {gaps:.3?}");
    gaps
}

/// The truck follows the wheel tracks of UTG 1, whose radii are cut to one
/// decimal: up to 9 cm inside them. The semi-trailer passes 0,09 to 0,44 m
/// inside: it is 0,25 m longer than that of the figure from its king pin to its
/// axle, and the formula of the figure adds the wheelbases at the outer side of
/// each unit, not at its centre.
#[test]
fn the_truck_and_the_semi_trailer_sweep_the_wheel_tracks_of_utg_1() {
    for gap in outside_the_tracks("za-redbook-camion", TRUCK_TRACKS) {
        assert!((-0.09..=0.01).contains(&gap), "{gap:.3}");
    }
    for gap in outside_the_tracks("za-redbook-semirremolque", SEMITRAILER_TRACKS) {
        assert!((-0.44..=-0.09).contains(&gap), "{gap:.3}");
    }
}

/// The truck with trailer sweeps less than the wheel tracks of UTG 1, by
/// `TRAILER_INNER_UNREACHED`.
#[test]
fn the_truck_with_trailer_keeps_its_gap_to_the_wheel_tracks_of_utg_1() {
    let gaps = outside_the_tracks("za-redbook-camion-remolque", TRAILER_TRACKS);
    for (gap, known) in gaps.into_iter().zip(TRAILER_INNER_UNREACHED) {
        assert!((gap - known).abs() < 0.01, "{gap:.3}, {known}");
    }
}
