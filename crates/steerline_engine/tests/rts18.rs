//! New Zealand's design vehicles against Land Transport New Zealand's RTS 18,
//! New Zealand on-road tracking curves for heavy motor vehicles (August
//! 2007): the dimensions of its figures (pp. 6 to 10), which the boxes of its
//! 17 sheets repeat, the axles and the king pin those figures draw, and the
//! angle of each vehicle's tightest sheet, whose radius the outer front
//! corner of its body traces. That corner on the radius is checked in
//! tests/published_radius.rs (`BODY_ONLY`).

mod common;

use common::design::{assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design};
use common::vehicle;
use steerline_engine::Vehicle;

/// Each vehicle as the guide gives it: `row`, its name in the guide; the
/// overall length (the figure's 17,90 m on the semi-trailer, whose text says
/// 18 m); the width of each unit, 2,50 m («Vehicle width is 2500 mm»); the
/// heights, which the guide does not give, by the maintainer's rule of
/// 2026-12-21: on the medium truck, its own drawing's, read to scale on sheet
/// 1, higher than the 3,471 m Auckland Transport prints for its 8,3 m truck;
/// on the large truck and the coach, without a readable maker's sheet, those
/// Auckland Transport prints for its 11,5 m truck and its 14,5 m coach,
/// rounded up to the centimetre; and on the semi-trailer New Zealand's legal
/// 4,3 m, which the 4,371 m Auckland Transport prints for its own of the same
/// lengths exceeds; the drawn axles from the front, at the figures'
/// spacings, and the king pin from the front.
const DESIGNS: [Design; 4] = [
    Design {
        id: "nz-rts18-camion-mediano",
        row: "Medium rigid truck",
        length: 8.00,
        widths: &[2.50],
        heights: &[3.76],
        axles: &[1.25, 6.25],
        hitches: &[],
    },
    Design {
        id: "nz-rts18-camion-grande",
        row: "Large rigid truck",
        length: 11.50,
        widths: &[2.50],
        heights: &[4.25],
        axles: &[1.30, 7.70, 9.10],
        hitches: &[],
    },
    Design {
        id: "nz-rts18-semirremolque",
        row: "Semi-trailer",
        length: 17.90,
        widths: &[2.50, 2.50],
        heights: &[4.30, 4.30],
        axles: &[1.40, 5.10, 6.50, 13.25, 14.55, 15.85, 17.15],
        hitches: &[5.40],
    },
    Design {
        id: "nz-rts18-bus-turismo",
        row: "Tour coach",
        length: 12.60,
        widths: &[2.50],
        heights: &[3.89],
        axles: &[2.35, 8.60, 9.95],
        hitches: &[],
    },
];

/// Each name ends with «(RTS 18)», each class is the vehicle's name in the
/// guide, and each vehicle keeps the figures' length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_guides_figures() {
    assert_keeps_its_table(&DESIGNS, " (RTS 18)");
}

/// The side views draw the axles where the figures put them (`DESIGNS`),
/// also where the equivalent axle is not at the centre of its group: on the
/// semi-trailer and on the tour coach.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// The semi-trailer hangs where the figure puts its king pin: 0,30 m behind
/// the tractor's first drive axle, 0,40 m ahead of the centre of its tandem.
/// Its equivalent axle runs 9,4 m behind it, as the guide's text fixes it for
/// its curves (p. 9), and not at the centre of its four axles, 9,80 m behind.
#[test]
fn the_king_pin_and_the_semi_trailers_axis_are_the_guides() {
    assert_couplings(&DESIGNS);
    for d in &DESIGNS {
        for trailer in &vehicle(d.id).units[1..] {
            assert_eq!(trailer.towed_from_hitch, Some(9.4), "{}", d.id);
        }
    }
}

/// (vehicle, the smallest radius of its sheets, in metres): 10 m for the
/// medium rigid truck (sheet 1), 12,5 m for the others (sheets 6, 10 and
/// 14), the turn the guide says the law requires of every vehicle (p. 15).
const TIGHTEST: [(&str, f64); 4] = [
    ("nz-rts18-camion-mediano", 10.0),
    ("nz-rts18-camion-grande", 12.5),
    ("nz-rts18-semirremolque", 12.5),
    ("nz-rts18-bus-turismo", 12.5),
];

/// Each vehicle steers the angle that puts the outer front corner of its
/// plan, square as its sheets draw it, on the radius of its tightest sheet,
/// atan(L / (√(R² − (L + a)²) − w / 2)), rounded down to the safe side by
/// less than 1e-5 rad: with the exact angle, the simulated turn can leave
/// the corner some hundredths of a millimetre inside the radius; rounded
/// down, it passes on it or just outside (tests/published_radius.rs). It is
/// the turn of that sheet, which the guide gives, and not a steering lock,
/// which it does not.
#[test]
fn each_vehicle_steers_the_angle_of_its_tightest_sheet() {
    for (id, radius) in TIGHTEST {
        let v = vehicle(id);
        let unit = &v.units[0];
        let wheelbase = v.wheelbase();
        let reach = wheelbase + unit.front_overhang;
        let side = (radius * radius - reach * reach).sqrt() - unit.width / 2.0;
        let angle = (wheelbase / side).atan();
        assert!(
            v.max_steer <= angle && angle - v.max_steer < 1e-5,
            "{id}: {} rad, the sheet's {angle} rad",
            v.max_steer
        );
    }
}

/// How much less than with a shorter wheelbase the tail of two vehicles swings out,
/// in metres: (vehicle, that wheelbase, the gap). Of the wheelbase that the guide
/// prints and the one that its sheets fit, each takes the longer, which sweeps more
/// on the inside: the large truck, the printed 7,10 m, and not the 6,65 m of its
/// sheets, and the coach, the 7,2 m of its sheets, and not the printed 6,70 m. The
/// gaps stay in sight here.
const TAIL_SWINGS_LESS: [(&str, f64, f64); 2] = [
    ("nz-rts18-camion-grande", 6.65, 0.13),
    ("nz-rts18-bus-turismo", 6.70, 0.14),
];

/// How far the outer rear corner of `v`, a rigid vehicle, goes beyond its side when
/// it sets off with its wheels at full lock, in metres: with its rear axle
/// `wheelbase` metres behind the front one, and its outer front corner on `radius`.
fn tail_swing(v: &Vehicle, wheelbase: f64, radius: f64) -> f64 {
    let unit = &v.units[0];
    let ahead = unit.front_overhang + wheelbase;
    // The outer side runs at this distance from the centre of the turn, which is on
    // the line of the rear axle.
    let side = (radius * radius - ahead * ahead).sqrt();
    side.hypot(unit.length - ahead) - side
}

#[test]
fn two_tails_swing_out_less_than_with_the_shorter_wheelbase() {
    for (id, shorter, less) in TAIL_SWINGS_LESS {
        let v = vehicle(id);
        let &(_, radius) = TIGHTEST.iter().find(|t| t.0 == id).unwrap();
        let here = tail_swing(&v, v.wheelbase(), radius);
        let there = tail_swing(&v, shorter, radius);
        println!("{id}: {here:.3} m, and {there:.3} m with {shorter} m");
        assert!((there - here - less).abs() < 0.0075, "{id}: {here:.3} m");
    }
}
