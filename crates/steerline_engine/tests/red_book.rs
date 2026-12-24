//! South Africa's design vehicles against the *Guidelines for Human Settlement
//! Planning and Design*, the «Red Book» (volume 2, chapter 7, 2000): the
//! dimensions of its Table 7.2 (p. 4). The minimum turning radii of its Table 7.3
//! (p. 5) are checked in tests/published_radius.rs, at the outer front wheel.
//! Here, the other documents that give their radii: the three that a drawing of
//! the Johannesburg Roads Agency gives the car, and those of the body and of the
//! wheel tracks that an earlier guide, UTG 1 (1986), prints for the same classes.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{outer_wheel_path, steady_radii, vehicle};
use std::f64::consts::FRAC_PI_2;
use steerline_engine::kinematics::simulate;
use steerline_engine::Vehicle;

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
/// 3.2, pp. 13 and 14), in metres.
const KERBS: [f64; 5] = [10.0, 15.0, 20.0, 30.0, 45.0];

/// The circle of the inner rear wheel in those tracks, «RIR», in metres: outside
/// the kerb, half of what a lane of 3,7 m leaves beside a vehicle as wide as `v`,
/// and 0,6 m more.
fn inner_circle(v: &Vehicle, kerb: f64) -> f64 {
    kerb + (3.7 - v.units[0].width) / 2.0 + 0.6
}

/// The wheel tracks of one vehicle, one for each kerb, and how it sweeps them, in
/// metres.
struct Tracks {
    id: &'static str,
    /// The radius of the outer front wheel, «ROF».
    outer: [f64; 5],
    /// With its outer front wheel on that radius, how far outside the circle of
    /// the inner rear wheel the inner side of the vehicle passes in a steady
    /// turn: inside it, where negative. The vehicle sweeps less than the tracks
    /// where it is positive.
    steady: [f64; 5],
    /// The same in a turn of 90°, like that of an intersection, where that side
    /// comes nearest to the centre.
    in_a_corner: [f64; 5],
}

/// The truck follows the tracks, whose radii are cut to one decimal. The
/// semi-trailer sweeps more in a steady turn: it is 0,25 m longer than that of the
/// figure from its king pin to its axle, and the formula of the figure adds the
/// wheelbases at the outer side of each unit, not at its centre. The car and the
/// bus sweep more in both turns, because the Red Book gives them longer
/// wheelbases, 3,1 and 7,6 m, and not 2,85 and 6,00 m. The gaps of those that
/// sweep less stay in sight below.
const TRACKS: [Tracks; 5] = [
    Tracks {
        id: "za-redbook-automovil",
        outer: [13.6, 18.5, 23.5, 33.4, 48.4],
        steady: [-0.11, -0.11, -0.06, -0.09, -0.05],
        in_a_corner: [-0.11, -0.11, -0.06, -0.09, -0.05],
    },
    Tracks {
        id: "za-redbook-camion",
        outer: [15.0, 19.6, 24.4, 34.2, 49.0],
        steady: [0.0, -0.07, -0.07, -0.05, -0.08],
        in_a_corner: [
            TRUCK_INNER_UNREACHED_IN_A_CORNER,
            -0.06,
            -0.07,
            -0.05,
            -0.08,
        ],
    },
    Tracks {
        id: "za-redbook-bus",
        outer: [15.0, 19.6, 24.4, 34.2, 49.1],
        steady: [-0.82, -0.68, -0.56, -0.41, -0.24],
        in_a_corner: [-0.61, -0.62, -0.55, -0.40, -0.24],
    },
    Tracks {
        id: "za-redbook-camion-remolque",
        outer: [18.4, 22.3, 26.6, 35.8, 50.2],
        steady: TRAILER_INNER_UNREACHED,
        in_a_corner: TRAILER_INNER_UNREACHED_IN_A_CORNER,
    },
    Tracks {
        id: "za-redbook-semirremolque",
        outer: [17.6, 21.6, 26.1, 35.4, 49.9],
        steady: [-0.43, -0.40, -0.23, -0.17, -0.10],
        in_a_corner: [
            SEMITRAILER_INNER_UNREACHED_IN_A_CORNER,
            -0.05,
            -0.09,
            -0.15,
            -0.10,
        ],
    },
];

/// The truck with trailer sweeps less than its tracks in both turns. The figure
/// turns the truck and the drawbar as one rigid piece of 10,10 m, so that its
/// trailer cuts in more, and prints 0,1 to 0,3 m more than its own formula gives;
/// the drawbar of the model turns on its hitch, as a real one does. The Red Book
/// does not print these figures.
const TRAILER_INNER_UNREACHED: [f64; 5] = [2.10, 1.52, 1.20, 0.86, 0.63];
const TRAILER_INNER_UNREACHED_IN_A_CORNER: [f64; 5] = [2.32, 1.61, 1.22, 0.86, 0.63];

/// The most that it stays outside that circle, with the smallest kerb, in metres:
/// where the tracks join it, 25,5° into the turn, when the trailer has hardly begun
/// to cut in.
const TRAILER_FARTHEST_OUTSIDE: f64 = 2.81;

/// With the smallest kerb, a turn of 90° ends before the semi-trailer and the truck
/// get to the circle of a steady turn, which is that of the tracks. The tracks
/// themselves hardly touch it in so short a turn: by the dimensions of the figures,
/// those of the semi-trailer would join it at 69,5° and leave it at 60,2°, and
/// those of the truck, at 69,9° and 66,7°.
const SEMITRAILER_INNER_UNREACHED_IN_A_CORNER: f64 = 0.43;
const TRUCK_INNER_UNREACHED_IN_A_CORNER: f64 = 0.06;

/// The nearest that the inner side of `v` comes to the centre of a steady turn with
/// its outer front wheel on `outer`, in metres.
fn nearest_in_a_steady_turn(v: &Vehicle, outer: f64) -> f64 {
    let (wheelbase, half) = (v.wheelbase(), v.units[0].width / 2.0);
    let rear = (outer.powi(2) - wheelbase.powi(2)).sqrt() - half;
    steady_radii(v, rear.hypot(wheelbase)).1
}

/// A turn of 90° of `v`: the outer face of its outer front wheel runs straight, on
/// `outer` about (0, `outer`) and straight again. Where the inner rear wheel of its
/// last unit goes, with its outer face at the side: the angle round that centre,
/// from the start of the turn, in radians, and the distance to it, in metres.
fn inner_rear_wheel_in_a_corner(v: &Vehicle, outer: f64) -> Vec<(f64, f64)> {
    let straight = 40.0;
    let path = outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (-straight, 0.0),
        |s| ((s - straight) / outer).clamp(0.0, FRAC_PI_2),
        2.0 * straight + outer * FRAC_PI_2,
    );
    let half = v.units.last().unwrap().width / 2.0;
    simulate(v, &path, 0.02)
        .iter()
        .map(|f| f.units.last().unwrap().world_point(0.0, half))
        .map(|(x, y)| (x.atan2(outer - y), x.hypot(outer - y)))
        .collect()
}

fn nearest_in_a_corner(v: &Vehicle, outer: f64) -> f64 {
    let wheel = inner_rear_wheel_in_a_corner(v, outer);
    wheel.into_iter().map(|p| p.1).fold(f64::INFINITY, f64::min)
}

/// On the wheel tracks of UTG 1, each vehicle keeps its known gap to the circle of
/// the inner rear wheel, in a steady turn and in one of 90°.
#[test]
fn each_vehicle_keeps_its_gap_to_the_wheel_tracks_of_utg_1() {
    for t in &TRACKS {
        let v = vehicle(t.id);
        for (k, (kerb, outer)) in KERBS.into_iter().zip(t.outer).enumerate() {
            let circle = inner_circle(&v, kerb);
            for (turn, nearest, known) in [
                ("steady", nearest_in_a_steady_turn(&v, outer), t.steady[k]),
                ("90°", nearest_in_a_corner(&v, outer), t.in_a_corner[k]),
            ] {
                let gap = nearest - circle;
                println!("{}, {turn}, kerb of {kerb} m: {gap:.4} m", t.id);
                assert!((gap - known).abs() < 0.0075, "{}: {gap:.4}", t.id);
            }
        }
    }
}

/// Figure 3.2 puts the inner rear wheel of the truck with trailer on its circle
/// three wheelbases of the trailer, 6,10 m each, round from its front wheels, which
/// are 10,10 m behind the start of the turn, and takes it off one wheelbase before
/// the end. On that stretch, the gap is the largest where it begins.
#[test]
fn the_truck_with_trailer_is_farthest_outside_where_its_tracks_join_their_circle() {
    let id = "za-redbook-camion-remolque";
    let outer = TRACKS.iter().find(|t| t.id == id).unwrap().outer[0];
    let v = vehicle(id);
    let joins = (3.0 * 6.10 - 10.10) / outer;
    let leaves = FRAC_PI_2 - 6.10 / outer;
    let (gap, angle) = inner_rear_wheel_in_a_corner(&v, outer)
        .into_iter()
        .filter(|(angle, _)| (joins..=leaves).contains(angle))
        .map(|(angle, distance)| (distance - inner_circle(&v, KERBS[0]), angle.to_degrees()))
        .fold((0.0, 0.0), |most, p| if p.0 > most.0 { p } else { most });
    println!("{gap:.4} m at {angle:.2}°");
    assert!(
        (gap - TRAILER_FARTHEST_OUTSIDE).abs() < 0.0075,
        "{gap:.4} m"
    );
    assert!((angle - 25.5).abs() < 0.1, "{angle:.2}°");
}
