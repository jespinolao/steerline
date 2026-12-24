//! Zambia's design vehicles against the *Low Volume Roads Manual*, volume 2,
//! *Geometric Design and Road Safety*, of its Ministry of Housing and
//! Infrastructure Development and its Road Development Agency (RDA, November
//! 2019): the rows of its two Tables 3-1, that of the rural roads (p. A 3-3) and
//! that of the urban ones (p. B 3-6), the radii of its Table 3-2 (p. B 3-6) and of
//! the turning template of its Figure 3-4 (p. B 3-7), the widening of its curves
//! (Table 6-9, p. A 6-11) and the room that it makes for these vehicles. The
//! radius that governs each one is checked in tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides, Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, vehicle};

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; and the drawn axles, from the front.
/// The car and the 4x4 take the height of real ones, and not the 1,2 and 1,3 m
/// that their rows print. The SU truck, whose table gives no height, takes that of
/// the rural truck.
const DESIGNS: [Design; 5] = [
    Design {
        id: "zm-rda-automovil",
        row: "Passenger car",
        length: 5.0,
        widths: &[1.8],
        heights: &[1.95],
        axles: &[0.9, 4.0],
        hitches: &[],
    },
    Design {
        id: "zm-rda-utilitario",
        row: "4x4 Utility",
        length: 5.8,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "zm-rda-camion-11",
        row: "Single unit truck",
        length: 11.0,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "zm-rda-camion-9",
        row: "Single unit truck (SU)",
        length: 9.1,
        widths: &[2.5],
        heights: &[4.3],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "zm-rda-bus",
        row: "Single unit bus",
        length: 12.3,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
];

/// Each name ends with «(RDA)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (RDA)");
}

/// The side views draw the axles where the standard puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_standard() {
    assert_side_view_axles(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The rows of the two Tables 3-1, in metres: (id, front overhang, wheelbase, rear
/// overhang and printed length, which the urban table leaves out).
const ROWS: [(&str, f64, f64, f64, Option<f64>); 5] = [
    ("zm-rda-automovil", 0.7, 3.1, 1.0, Some(5.0)),
    ("zm-rda-utilitario", 0.9, 3.4, 1.5, Some(5.8)),
    ("zm-rda-camion-11", 1.5, 6.5, 3.0, Some(11.0)),
    ("zm-rda-camion-9", 1.2, 6.1, 1.8, None),
    ("zm-rda-bus", 2.1, 7.6, 2.6, Some(12.1)),
];

/// What the row of the car falls short of its printed length, in metres. The
/// manual does not say where it goes: the model puts it ahead of the front axle.
const CAR_NOSE: f64 = 0.20;

/// Each vehicle keeps the wheelbase and the overhangs of its row, but for the nose
/// of the car, and is as long as its row prints or as it adds up to, whichever is
/// longer: that of the bus adds up to 12,30 m, and not to the 12,1 m printed.
#[test]
fn each_vehicle_keeps_the_dimensions_of_its_row() {
    for (id, front, wheelbase, rear, printed) in ROWS {
        let v = vehicle(id);
        let unit = &v.units[0];
        let nose = if id == "zm-rda-automovil" {
            CAR_NOSE
        } else {
            0.0
        };
        assert!((unit.front_overhang - front - nose).abs() < MM, "{id}");
        assert!((v.wheelbase() - wheelbase).abs() < MM, "{id}");
        assert!((unit.rear_overhang - rear).abs() < MM, "{id}");
        let sum = front + wheelbase + rear;
        let length = printed.map_or(sum, |l| l.max(sum));
        assert!((unit.length - length).abs() < MM, "{id}: {} m", unit.length);
    }
}

/// The four radii that the turning template of the SU truck prints (Figure 3-4), in
/// metres: that of the centre of its front axle («CTR»), that of its outer front
/// wheel («Min. turning radius»), the largest of its front corner and the smallest
/// of its inner side.
const TEMPLATE_CENTRE: f64 = 11.58;
const TEMPLATE_WHEEL: f64 = 12.80;
const TEMPLATE_CORNER: f64 = 13.26;
const TEMPLATE_INNER: f64 = 8.64;

/// With the centre of its front axle on the CTR, the SU truck turns 180° on the
/// other three, to 3 cm: its outer front wheel enters the turn 0,03 m outside its
/// radius, its corner passes 0,02 m outside its own, and its inner side, 0,03 m
/// inside.
#[test]
fn the_su_truck_turns_on_the_four_radii_of_its_template() {
    let half = vehicle("zm-rda-camion-9").units[0].width / 2.0;
    let t = minimum_turn("zm-rda-camion-9");
    for (what, model, printed, outside) in [
        ("centre", t.centreline, TEMPLATE_CENTRE, 0.0),
        ("wheel", t.centreline + half, TEMPLATE_WHEEL, 0.03),
        ("corner", t.outer, TEMPLATE_CORNER, 0.02),
        ("inner side", t.inner, TEMPLATE_INNER, -0.03),
    ] {
        println!("{what}: {model:.4} m against {printed} m");
        assert!(
            (model - printed - outside).abs() < 0.005,
            "{what}: {model:.4} m"
        );
    }
}

/// The SU truck takes the larger of its two angles, an exception: once its turn is
/// steady, its outer front wheel runs this much inside the 12,8 m of its outer
/// wheel path in Table 3-2, in metres. The template draws it closing in too. The
/// gap stays in sight here.
const SU_WHEEL_INSIDE: f64 = 0.14;

/// With that wheel on the 12,8 m all along the turn, the angle would be 0,41°
/// smaller, but the corner and the inner side would pass 0,15 and 0,13 m outside
/// the radii of the template.
#[test]
fn on_its_wheel_radius_the_su_truck_would_leave_its_template() {
    let mut v = vehicle("zm-rda-camion-9");
    let (half, wheelbase) = (v.units[0].width / 2.0, v.wheelbase());
    let wheel = (v.min_rear_axle_radius() + half).hypot(wheelbase);
    let inside = TEMPLATE_WHEEL - wheel;
    assert!((inside - SU_WHEEL_INSIDE).abs() < 0.005, "{wheel:.4} m");
    let taken = v.max_steer;
    let rear = (TEMPLATE_WHEEL * TEMPLATE_WHEEL - wheelbase * wheelbase).sqrt() - half;
    v.max_steer = (wheelbase / rear).atan();
    let smaller = (taken - v.max_steer).to_degrees();
    assert!((smaller - 0.41).abs() < 0.005, "{smaller:.4}°");
    let t = minimum_turn_of(&v);
    for (model, printed, outside) in [
        (t.outer, TEMPLATE_CORNER, 0.15),
        (t.inner, TEMPLATE_INNER, 0.13),
    ] {
        assert!((model - printed - outside).abs() < 0.005, "{model:.4} m");
    }
}

/// What Table 3-2 gives the bus besides the 13,1 m of its outer wheel path, in
/// metres: with the 1,0 m that its note adds for the front overhang, the radius of
/// the front corner, and that of its inner wheel path.
const BUS_OUTER: f64 = 14.1;
const BUS_INNER: f64 = 7.8;

/// How far outside those two radii the front corner and the inner side of the bus
/// pass in a steady turn, and its inner side in one of 180°, which ends before the
/// bus gets there, in metres. With the wheels at the sides of the body, the two
/// radii of the table are not those of one steady turn, and the smaller angle, that
/// of the outer one, governs. The gaps stay in sight here.
const BUS_CORNER_OUTSIDE: f64 = 0.32;
const BUS_INNER_UNREACHED: f64 = 0.27;
const BUS_INNER_UNREACHED_IN_180: f64 = 0.35;

/// How much less than the table the bus sweeps in the turn of 180°, in metres. In a
/// steady one it sweeps 0,05 m more.
const BUS_NARROWER_IN_180: f64 = 0.04;

#[test]
fn the_bus_turns_outside_the_radii_of_its_table() {
    let v = vehicle("zm-rda-bus");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    let t = minimum_turn("zm-rda-bus");
    println!(
        "steady: {outer:.4} and {inner:.4} m; 180°: {:.4} and {:.4} m",
        t.outer, t.inner
    );
    for (model, printed, outside) in [
        (outer, BUS_OUTER, BUS_CORNER_OUTSIDE),
        (inner, BUS_INNER, BUS_INNER_UNREACHED),
        (t.inner, BUS_INNER, BUS_INNER_UNREACHED_IN_180),
    ] {
        assert!((model - printed - outside).abs() < 0.005, "{model:.4} m");
    }
    let width = BUS_OUTER - BUS_INNER;
    assert!(
        (outer - inner - width - 0.05).abs() < 0.005,
        "{:.4} m",
        outer - inner
    );
    let narrower = width - (t.outer - t.inner);
    assert!(
        (narrower - BUS_NARROWER_IN_180).abs() < 0.005,
        "{narrower:.4} m"
    );
}

/// Read as the template of the SU truck, with the 13,1 m at the outer front wheel
/// as it enters the turn, one angle would give the bus its two radii, to 2 cm:
/// 40,096°, 1,05° more. The manual does not give it the radius of the centre of its
/// front axle, and the smaller angle governs.
#[test]
fn read_as_the_template_the_bus_would_keep_its_inner_radius() {
    let mut v = vehicle("zm-rda-bus");
    let taken = v.max_steer.to_degrees();
    v.max_steer = (v.wheelbase() / (13.1 - v.units[0].width / 2.0)).asin();
    let angle = v.max_steer.to_degrees();
    assert!((angle - 40.096).abs() < 0.001, "{angle:.4}°");
    assert!((angle - taken - 1.05).abs() < 0.005, "{taken:.4}°");
    let inner = minimum_turn_of(&v).inner;
    assert!((inner - BUS_INNER).abs() < 0.025, "{inner:.4} m");
}

/// How far inside the 4,4 m of its inner wheel path in Table 3-2 the inner side of
/// the car passes, in metres. The table is that of the urban roads, and gives its
/// outer wheel path 6,2 m; the 6,8 m of the rural one, the wider turn, govern.
const CAR_INNER_INSIDE: f64 = 0.15;

/// The car sweeps inside the inner radius of the table, and its front corner passes
/// less than 0,5 m outside its outer front wheel, what the note of the table allows
/// for the front overhang.
#[test]
fn the_car_sweeps_inside_the_inner_radius_of_the_urban_table() {
    let v = vehicle("zm-rda-automovil");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    println!("outer {outer:.4} m, inner {inner:.4} m");
    assert!(
        (4.4 - inner - CAR_INNER_INSIDE).abs() < 0.005,
        "{inner:.4} m"
    );
    assert!((6.8..6.8 + 0.5).contains(&outer), "{outer:.4} m");
}

/// Table 6-9: the widening of a road with one lane, by the radius of its curve, in
/// metres.
const WIDENING: [(f64, f64); 4] = [(20.0, 1.5), (30.0, 1.0), (40.0, 0.75), (60.0, 0.5)];

/// That widening is the off-tracking of the bus, to 2,5 cm: how far inside the path
/// of the centre of its front axle that of its rear axle runs in a steady turn. The
/// manual does not say how it was worked out; it only comes out of the wheelbase of
/// the bus.
#[test]
fn the_widening_of_the_curves_is_the_off_tracking_of_the_bus() {
    let v = vehicle("zm-rda-bus");
    for (radius, printed) in WIDENING {
        let (_, inner) = steady_radii(&v, radius);
        let off_tracking = radius - inner - v.units[0].width / 2.0;
        println!("{radius} m: {off_tracking:.4} m against {printed} m");
        let gap = printed - off_tracking;
        assert!(
            (-0.001..0.025).contains(&gap),
            "{radius} m: {off_tracking:.4} m"
        );
    }
}

/// What the bus sweeps where the manual makes room for these vehicles, in metres: on
/// the turning roadway of 25 m of inner radius, about 6,0 m wide (8.4.3, p. B 8-14),
/// and round the roundabout with one lane, whose central island is 25 m across, in a
/// circle of 40 m (8.3.11, p. B 8-11).
const BUS_ON_THE_TURNING_ROADWAY: f64 = 4.25;
const BUS_ROUND_THE_ROUNDABOUT: f64 = 5.11;

/// The five vehicles fit both, and turn on less than 13 m, the least radius that the
/// manual gives the centre line of a road for them to pass (6.4.5, p. A 6-14).
#[test]
fn the_vehicles_fit_the_room_that_the_manual_makes_for_them() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let (half, wheelbase) = (v.units[0].width / 2.0, v.wheelbase());
        let ahead = v.units[0].rear_axle.position;
        assert!(v.min_front_axle_radius() < 13.0, "{}", d.id);
        // The inner side on 25 m, and the front corner on 20 m.
        let (outer, inner) = steady_radii(&v, (25.0 + half).hypot(wheelbase));
        assert!((inner - 25.0).abs() < 0.001, "{}: {inner:.4} m", d.id);
        let roadway = outer - inner;
        let rear = (20.0 * 20.0 - ahead * ahead).sqrt() - half;
        let (outer, inner) = steady_radii(&v, rear.hypot(wheelbase));
        assert!((outer - 20.0).abs() < 0.001, "{}: {outer:.4} m", d.id);
        let roundabout = outer - inner;
        println!(
            "{}: {roadway:.4} m of 6,0 m, {roundabout:.4} m of 7,5 m",
            d.id
        );
        assert!(roadway < 6.0 && roundabout < 20.0 - 12.5, "{}", d.id);
        if d.id == "zm-rda-bus" {
            assert!((roadway - BUS_ON_THE_TURNING_ROADWAY).abs() < 0.0075);
            assert!((roundabout - BUS_ROUND_THE_ROUNDABOUT).abs() < 0.0075);
        }
    }
}
