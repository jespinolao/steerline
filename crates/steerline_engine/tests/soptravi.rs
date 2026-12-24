//! Honduras's design vehicles against the *Manual de Carreteras* of its
//! Secretaría de Obras Públicas, Transporte y Vivienda (SOPTRAVI), volume 3,
//! *Instrucciones de Diseño* (December 1996): the dimensions of the plans of its
//! Gráficos 3-I-13 to 3-I-16 (chapter I, pp. 34 to 37), and the three radii that
//! each one prints on its 180° turn. The manual does not say where it measures
//! them. «Radio de giro», read at the outer face of the outer front wheel, and
//! «Máx.», read at the outer front corner of the body, are checked at full lock in
//! tests/published_radius.rs. Here, «Mín.», that of the inner side, and what the
//! three say together.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, steady_rear_axles, vehicle};
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The manual gives no heights: each file says where its own comes from. Nor
/// does it dimension the king pins, which go 0,18 m ahead of the centre of the
/// tractor's rear axles (`the_king_pin_puts_the_t3_s2_on_its_inner_radius`).
const DESIGNS: [Design; 4] = [
    Design {
        id: "hn-soptravi-automovil",
        row: "vehículo tipo Ap",
        length: 5.8,
        widths: &[2.1],
        heights: &[1.94],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "hn-soptravi-bus",
        row: "vehículo tipo B (Bus)",
        length: 9.1,
        widths: &[2.6],
        heights: &[3.74],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "hn-soptravi-semirremolque-t2-s2",
        row: "vehículo tipo T2-S2",
        length: 16.0,
        widths: &[2.6, 2.6],
        heights: &[4.12, 4.12],
        axles: &[1.2, 6.0, 13.0, 14.2],
        hitches: &[5.82],
    },
    Design {
        id: "hn-soptravi-semirremolque-t3-s2",
        row: "vehículo tipo T3-S2",
        length: 17.9,
        widths: &[2.6, 2.6],
        heights: &[4.12, 4.12],
        axles: &[0.9, 5.8, 7.0, 14.9, 16.1],
        hitches: &[6.22],
    },
];

/// Each name ends with «(SOPTRAVI)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (SOPTRAVI)");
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

/// The length of the tractor and of the semi-trailer of the two combinations, in
/// metres: the plates print only the overall length, the one that `Design` holds.
const UNITS: [(&str, [f64; 2]); 2] = [
    ("hn-soptravi-semirremolque-t2-s2", [7.35, 11.09]),
    ("hn-soptravi-semirremolque-t3-s2", [7.75, 12.59]),
];

/// Each unit keeps its length. The plates dimension neither the tail of the
/// tractor nor the front of the semi-trailer: they are those of AASHTO's WB-12.
#[test]
fn each_unit_keeps_its_length() {
    let wb12 = vehicle("aashto-wb-12").units;
    for (id, lengths) in UNITS {
        let units = vehicle(id).units;
        assert_eq!(units.len(), lengths.len(), "{id}");
        for (u, length) in units.iter().zip(lengths) {
            assert!((u.length - length).abs() < MM, "{id}: {} m", u.length);
        }
        assert_eq!(units[0].rear_overhang, wb12[0].rear_overhang, "{id}");
        assert_eq!(units[1].front_overhang, wb12[1].front_overhang, "{id}");
    }
}

/// The three radii that a plate prints on its 180° turn, in metres: each one as
/// printed and as the model turns.
struct Plate {
    id: &'static str,
    /// «Radio de giro»: of the outer face of the outer front wheel.
    wheel: (f64, f64),
    /// «Máx.»: of the outer front corner of the body.
    corner: (f64, f64),
    /// «Mín.»: of the inner side of the last unit.
    inner: (f64, f64),
}

const PLATES: [Plate; 4] = [
    Plate {
        id: "hn-soptravi-automovil",
        wheel: (7.3, 7.34),
        corner: (7.8, 7.80),
        inner: (4.2, 4.42),
    },
    Plate {
        id: "hn-soptravi-bus",
        wheel: (12.8, 12.80),
        corner: (13.4, 13.41),
        inner: (8.5, 8.67),
    },
    Plate {
        id: "hn-soptravi-semirremolque-t2-s2",
        wheel: (12.2, 12.20),
        corner: (12.6, 12.72),
        inner: (5.8, 5.37),
    },
    Plate {
        id: "hn-soptravi-semirremolque-t3-s2",
        wheel: (13.7, 13.71),
        corner: (14.1, 14.10),
        inner: (5.9, 5.90),
    },
];

/// How far outside the printed inner radius the inner side of the car and of
/// the bus passes, in metres. The three radii of their plates do not come from
/// one steering angle, and the smallest angle governs: that of «Máx.» on the
/// car and that of «Radio de giro» on the bus. The gaps stay in sight here.
const INNER_UNREACHED: [(&str, f64); 2] =
    [("hn-soptravi-automovil", 0.22), ("hn-soptravi-bus", 0.17)];

/// How far outside its printed radius the wheel of the car passes, in metres,
/// because its corner governs.
const CAR_WHEEL_OUTSIDE: f64 = 0.04;

/// How much more than its plate the T2-S2 sweeps, in metres: on the inside and
/// at its outer front corner. The plate labels a tractor of 4,8 m between axles
/// and draws one of about 4,1 m, to the scale of its length: its radii are almost
/// those of the second (`the_plate_of_the_t2_s2_turns_a_shorter_tractor`).
const T2_S2_INSIDE: f64 = 0.43;
const T2_S2_CORNER: f64 = 0.12;

/// How far from the other printed radii a model may pass, in metres: they are
/// printed to the decimetre, and the widest gap is 1,5 cm, on the wheel of the
/// T3-S2, whose corner governs.
const APART: f64 = 0.02;

/// Half a centimetre and a little more: the rounding of the figures above.
const ROUNDING: f64 = 0.0055;

/// With the smaller of the angles of its plate, each model passes on the three
/// radii that the plate prints, or beside them by a gap that has its name.
#[test]
fn each_model_turns_on_the_radii_of_its_plate() {
    for plate in &PLATES {
        let id = plate.id;
        let v = vehicle(id);
        let l = v.wheelbase();
        // The outer face of the wheels stands at the side of the body.
        let wheel = (l / v.max_steer.tan() + v.units[0].width / 2.0).hypot(l);
        let t = minimum_turn(id);
        println!(
            "{id}: wheel {wheel:.4}, corner {:.4}, inner {:.4} m",
            t.outer, t.inner
        );
        let inner_unreached = INNER_UNREACHED.iter().find(|u| u.0 == id).map(|u| u.1);
        let t2_s2 = id == "hn-soptravi-semirremolque-t2-s2";
        let car = id == "hn-soptravi-automovil";
        for (what, (printed, expected), model, gap) in [
            (
                "wheel",
                plate.wheel,
                wheel,
                car.then_some(CAR_WHEEL_OUTSIDE),
            ),
            (
                "corner",
                plate.corner,
                t.outer,
                t2_s2.then_some(T2_S2_CORNER),
            ),
            (
                "inner",
                plate.inner,
                t.inner,
                inner_unreached.or(t2_s2.then_some(-T2_S2_INSIDE)),
            ),
        ] {
            let outside = model - printed;
            assert!(
                (model - expected).abs() < ROUNDING,
                "{id}, {what}: {model:.4}"
            );
            match gap {
                Some(gap) => assert!(
                    (outside - gap).abs() < ROUNDING,
                    "{id}, {what}: {outside:.4}"
                ),
                None => assert!(outside.abs() < APART, "{id}, {what}: {outside:.4}"),
            }
        }
    }
}

/// `v` steered so that the outer face of its outer front wheel, at the side of
/// the body, passes on `radius`.
fn with_its_wheel_on(mut v: Vehicle, radius: f64) -> Vehicle {
    let l = v.wheelbase();
    let rear = (radius * radius - l * l).sqrt() - v.units[0].width / 2.0;
    v.max_steer = (l / rear).atan();
    v
}

/// The plate of the T2-S2 labels a tractor of 4,8 m between axles and draws one
/// of about 4,1 m. With one of 4,0 m and the wheel on the same 12,2 m, the model
/// passes 4 cm outside «Máx.» and 7 cm inside «Mín.».
#[test]
fn the_plate_of_the_t2_s2_turns_a_shorter_tractor() {
    let mut v = vehicle("hn-soptravi-semirremolque-t2-s2");
    let tractor = &mut v.units[0];
    tractor.rear_axle.position -= 0.80;
    tractor.length -= 0.80;
    let t = minimum_turn_of(&with_its_wheel_on(v, 12.2));
    println!("outer {:.4} m, inner {:.4} m", t.outer, t.inner);
    assert!((t.outer - 12.64).abs() < ROUNDING, "{:.4}", t.outer);
    assert!((t.inner - 5.73).abs() < ROUNDING, "{:.4}", t.inner);
}

/// The manual does not dimension the king pin. Over the centre of the tractor's
/// pair of axles, the inner side of the T3-S2 would pass 0,15 m outside its
/// printed radius. 0,18 m ahead it passes on it, and Gráfico 3-I-12 draws the
/// fifth wheel almost there, about 0,15 m ahead.
#[test]
fn the_king_pin_puts_the_t3_s2_on_its_inner_radius() {
    let mut v = vehicle("hn-soptravi-semirremolque-t3-s2");
    assert_eq!(v.units[0].hitch_from_rear_axle, Some(-0.18));
    v.units[0].hitch_from_rear_axle = Some(0.0);
    let semi = &mut v.units[1];
    semi.towed_from_hitch = semi.towed_from_hitch.map(|t| t - 0.18);
    semi.rear_axle.position -= 0.18;
    semi.length -= 0.18;
    let over_the_pair = minimum_turn_of(&v).inner;
    println!("inner {over_the_pair:.4} m with the king pin over the pair");
    assert!(
        (over_the_pair - 6.05).abs() < ROUNDING,
        "{over_the_pair:.4}"
    );
}

/// Every vehicle holds the circle of its radius. In a full circle the two
/// combinations come nearer the centre than in the 180° turn of their plates: to
/// 4,85 and 5,09 m.
#[test]
fn every_vehicle_holds_the_circle_of_its_radius() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(
            steady_rear_axles(&v, v.min_rear_axle_radius()).is_some(),
            "{}",
            d.id
        );
    }
    for (id, inner) in [
        ("hn-soptravi-semirremolque-t2-s2", 4.85),
        ("hn-soptravi-semirremolque-t3-s2", 5.09),
    ] {
        let v = vehicle(id);
        let (_, side) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: {side:.4} m in a full circle");
        assert!((side - inner).abs() < ROUNDING, "{id}: {side:.4} m");
    }
}
