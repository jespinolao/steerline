//! Uganda's design vehicles against the *Road Design Manual*, volume VI: Urban
//! Roads (URDM), of its Ministry of Works and Transport (July 2023): the
//! dimensions, the turning radius and the inside radius of Table 2.25 (part 1,
//! p. 2-80), the car of the parking drawing PA-05 (part 2), the roundabouts of
//! Tables 2.17 to 2.20 (pp. 2-57 and 2-58) and the turning circles of drawings
//! VT-01 and VT-02. The turning radius of each vehicle, at its outer front wheel,
//! is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, steady_rear_axles, table_turn, vehicle};
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The first five are the rows of Table 2.25. It gives one height to each
/// combination and no king pins, which go over the rear axle of the tractor. The
/// 4x4 takes the height of a real one, and not the 1,3 m of its row. The last one
/// is the car of drawing PA-05.
const DESIGNS: [Design; 6] = [
    Design {
        id: "ug-urdm-utilitario",
        row: "4X4 Passenger car",
        length: 5.8,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "ug-urdm-camion",
        row: "Single unit truck",
        length: 9.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "ug-urdm-bus",
        row: "Single unit bus",
        length: 12.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "ug-urdm-semirremolque-17",
        row: "Semitrailer combination large",
        length: 16.7,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[0.9, 7.0, 16.1],
        hitches: &[7.0],
    },
    Design {
        id: "ug-urdm-semirremolque-21",
        row: "Interstate Semitrailer",
        length: 21.0,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 7.3, 20.1],
        hitches: &[7.3],
    },
    Design {
        id: "ug-urdm-automovil",
        row: "DESIGN VEHICLE",
        length: 4.8,
        widths: &[1.8],
        heights: &[2.0],
        axles: &[0.75, 3.6],
        hitches: &[],
    },
];

/// Each name ends with «(URDM)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (URDM)");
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

/// The length of each unit, in metres, in the order of `DESIGNS`. The standard
/// prints only that of the whole vehicle: a tractor ends 1,35 m behind its rear
/// axle, and a semi-trailer starts 0,91 m ahead of its king pin, as on AASHTO's
/// WB-12 and WB-20.
const UNITS: [&[f64]; 6] = [
    &[5.8],
    &[9.1],
    &[12.1],
    &[8.35, 10.61],
    &[8.65, 14.61],
    &[4.8],
];

#[test]
fn each_unit_has_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(UNITS) {
        let units: Vec<f64> = vehicle(d.id).units.iter().map(|u| u.length).collect();
        assert_eq!(units, lengths, "{}", d.id);
    }
}

/// The height that Table 2.25 prints for each of its rows, and drawing PA-05 for
/// the car, in metres, in the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 6] = [1.3, 4.1, 4.1, 4.1, 4.1, 2.0];

/// The one that does not take it: its row prints that of a low car, and the 4x4
/// takes that of a real one, which is higher.
const HIGHER_THAN_PRINTED: &str = "ug-urdm-utilitario";

/// Each vehicle takes the printed height, but the 4x4.
#[test]
fn no_vehicle_is_lower_than_the_standard_prints() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            if d.id == HIGHER_THAN_PRINTED {
                assert!(height.metres > printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Reference), "{}", d.id);
            } else {
                assert_eq!(height.metres, printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
            }
        }
    }
}

/// The same vehicles in other standards of the library, which measure these radii
/// at the outer front wheel: (id, its twin). Kenya's DV1 has the 7,3 m of the 4x4;
/// the CO of Brazil's DNIT, the 12,8 m of the truck, and Ethiopia's DV3, the 12,8 m
/// of the bus, with the 7,4 m of its inside radius in the same figure.
const TWINS: [(&str, &str); 3] = [
    ("ug-urdm-utilitario", "ke-rdm-utilitario"),
    ("ug-urdm-camion", "br-dnit-co"),
    ("ug-urdm-bus", "et-era-bus"),
];

/// Each has the plan and the steering angle of its twin.
#[test]
fn three_vehicles_turn_like_their_twins_of_other_standards() {
    let plan = |v: &Vehicle| {
        let u = &v.units[0];
        let (front, rear) = (u.front_overhang, u.rear_overhang);
        [u.length, u.width, front, v.wheelbase(), rear]
    };
    for (id, twin) in TWINS {
        let (own, other) = (vehicle(id), vehicle(twin));
        for (a, b) in plan(&own).into_iter().zip(plan(&other)) {
            assert!((a - b).abs() < 0.0005, "{id}, {twin}: {a} and {b} m");
        }
        let apart = (own.max_steer - other.max_steer).to_degrees();
        assert!(apart.abs() < 0.001, "{id}, {twin}: {apart:.4}°");
    }
}

/// Where a turning radius can be measured: at the outer edge of the outer front
/// wheel, at the outer front corner of the body or at the centre of the front
/// axle.
#[derive(Clone, Copy)]
enum At {
    Wheel,
    Corner,
    Axle,
}

/// The vehicle `id` with its turning radius, `radius`, measured at `at`.
fn turning_on(id: &str, radius: f64, at: At) -> Vehicle {
    let mut v = vehicle(id);
    let (l, half) = (v.wheelbase(), v.units[0].width / 2.0);
    let front = v.units[0].rear_axle.position;
    v.max_steer = match at {
        At::Wheel => (l / ((radius * radius - l * l).sqrt() - half)).atan(),
        At::Corner => (l / ((radius * radius - front * front).sqrt() - half)).atan(),
        At::Axle => (l / radius).asin(),
    };
    v
}

/// The two radii of each row of Table 2.25, in metres, and how near the centre the
/// inner side of the vehicle comes in the 180° turn with the first of them measured
/// at the wheel, at the corner and at the centre of the axle: (id, «Minimum design
/// turning radius», «Minimum inside radius», the three).
const READINGS: [(&str, f64, f64, [f64; 3]); 5] = [
    ("ug-urdm-utilitario", 7.3, 4.2, [4.37, 3.82, 5.41]),
    ("ug-urdm-camion", 12.8, 8.5, [8.67, 7.94, 9.96]),
    ("ug-urdm-bus", 12.8, 7.4, [7.79, 5.97, 9.05]),
    ("ug-urdm-semirremolque-17", 13.7, 5.8, [5.71, 5.07, 7.39]),
    ("ug-urdm-semirremolque-21", 13.7, 2.9, [1.89, 0.84, 3.87]),
];

/// On the DV-5, the centre of the axle comes this much closer to the printed inside
/// radius than the wheel, in metres, but on the other side: it would sweep less
/// than the standard prints.
const AXLE_CLOSER_ON_THE_DV5: f64 = 0.04;

/// The standard does not say where on the vehicle it measures the radii of Table
/// 2.25. The outer front wheel, where other standards measure them on the same
/// vehicles (`TWINS`), is also the reading that comes closest to the inside radius,
/// but for the DV-5.
#[test]
fn the_outer_wheel_is_the_reading_closest_to_the_inside_radii() {
    for (id, radius, inside, sides) in READINGS {
        let gaps = [At::Wheel, At::Corner, At::Axle].map(|at| {
            let inner = minimum_turn_of(&turning_on(id, radius, at)).inner;
            let expected = sides[at as usize];
            println!("{id}: {inner:.3} m, printed {inside} m");
            assert!((inner - expected).abs() < 0.01, "{id}: {inner:.3} m");
            (inner - inside).abs()
        });
        let [wheel, corner, axle] = gaps;
        if id == "ug-urdm-semirremolque-21" {
            let closer = wheel - axle;
            assert!((closer - AXLE_CLOSER_ON_THE_DV5).abs() < 0.01, "{gaps:?}");
            assert!(wheel < corner, "{gaps:?}");
        } else {
            assert!(wheel < corner && wheel < axle, "{id}: {gaps:?}");
        }
    }
}

/// How far outside the inner radius that the standard prints the inner side of four
/// vehicles passes in the 180° turn at full lock, in metres: (id, the printed
/// radius, the gap). The two radii of each do not come from one steering angle with
/// the wheels inside the body, and that of the outer front wheel, which gives the
/// smaller angle, governs. The gaps stay in sight here.
const PRINTED_INNER_UNREACHED: [(&str, f64, f64); 4] = [
    ("ug-urdm-utilitario", 4.2, 0.17),
    ("ug-urdm-camion", 8.5, 0.17),
    ("ug-urdm-bus", 7.4, 0.39),
    ("ug-urdm-automovil", 3.1, 0.22),
];

/// How far inside it the two semi-trailers pass: they sweep more than the standard
/// prints.
const PRINTED_INNER_PASSED: [(&str, f64, f64); 2] = [
    ("ug-urdm-semirremolque-17", 5.8, 0.09),
    ("ug-urdm-semirremolque-21", 2.9, 1.01),
];

#[test]
fn the_inner_sides_pass_as_far_from_the_printed_radii_as_said_here() {
    let outside = PRINTED_INNER_UNREACHED.map(|(id, printed, gap)| (id, printed + gap));
    let inside = PRINTED_INNER_PASSED.map(|(id, printed, gap)| (id, printed - gap));
    for (id, expected) in outside.into_iter().chain(inside) {
        let inner = minimum_turn(id).inner;
        println!("{id}: {inner:.3} m");
        assert!((inner - expected).abs() < 0.01, "{id}: {inner:.3} m");
    }
}

/// How far outside the printed inside radius the bus passes with its outer front
/// wheel on its 12,8 m from the start of the 180° turn, in metres, as the figure of
/// its Ethiopian twin draws it (tests/era.rs). In the turn above it is the centre of
/// the front axle that runs on its circle from the start.
const IN_THE_TURN_OF_ETHIOPIAS_FIGURE: f64 = 0.35;

#[test]
fn the_bus_passes_a_little_nearer_in_the_turn_of_ethiopias_figure() {
    let inner = table_turn("ug-urdm-bus", 12.8).inner;
    let gap = inner - 7.4;
    let expected = IN_THE_TURN_OF_ETHIOPIAS_FIGURE;
    assert!((gap - expected).abs() < 0.01, "{inner:.3} m");
}

/// The same radius in a turn long enough to be steady, in metres. The DV-4 closes in
/// 0,98 m inside its printed radius, and the DV-5 cannot hold the circle of its own:
/// it is that of a short turn, and in a longer one its semi-trailer would close in
/// to the centre.
const STEADY_INNER: [(&str, Option<f64>); 6] = [
    ("ug-urdm-utilitario", Some(4.36)),
    ("ug-urdm-camion", Some(8.65)),
    ("ug-urdm-bus", Some(7.70)),
    ("ug-urdm-semirremolque-17", Some(4.82)),
    ("ug-urdm-semirremolque-21", None),
    ("ug-urdm-automovil", Some(3.31)),
];

#[test]
fn only_the_long_semi_trailer_cannot_hold_its_circle() {
    for (id, expected) in STEADY_INNER {
        let v = vehicle(id);
        let holds = steady_rear_axles(&v, v.min_rear_axle_radius()).is_some();
        assert_eq!(holds, expected.is_some(), "{id}");
        if let Some(expected) = expected {
            let (_, inner) = steady_radii(&v, v.min_front_axle_radius());
            println!("{id}: {inner:.3} m");
            assert!((inner - expected).abs() < 0.01, "{id}: {inner:.3} m");
        }
    }
}

/// How far outside the sides of the body the outer faces of the wheels of the three
/// vehicles of one unit would have to stand for the two radii of their rows to come
/// from one angle, in metres: (id, the two radii, that distance).
const WHEELS_OUTSIDE: [(&str, f64, f64, f64); 3] = [
    ("ug-urdm-utilitario", 7.3, 4.2, 0.08),
    ("ug-urdm-camion", 12.8, 8.5, 0.08),
    ("ug-urdm-bus", 12.8, 7.4, 0.15),
];

#[test]
fn the_printed_pairs_of_radii_ask_for_wheels_outside_the_body() {
    for (id, radius, inside, outside) in WHEELS_OUTSIDE {
        let mut v = vehicle(id);
        let l = v.wheelbase();
        let unit = &mut v.units[0];
        unit.rear_axle.track += 2.0 * outside;
        unit.steer_axle.as_mut().unwrap().track += 2.0 * outside;
        let half = unit.width / 2.0 + outside;
        v.max_steer = (l / ((radius * radius - l * l).sqrt() - half)).atan();
        let (_, inner) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: {inner:.3} m, printed {inside} m");
        assert!((inner - inside).abs() < 0.01, "{id}: {inner:.3} m");
    }
}

/// Drawing PA-05 quotes South Africa's «Red Book», whose car has a wheelbase of
/// 3,10 m, and not 2,85, and overhangs of 0,70 and 1,00 m. With them and the same
/// 5,85 m at the outer front wheel, its corner passes 5 cm outside the 6,20 m of the
/// drawing, as on Uganda's, and its inner side, 6 cm outside the 3,10 m, and not
/// 0,21 m: that radius is the one of the longer wheelbase.
#[test]
fn the_inner_radius_of_the_car_is_that_of_a_longer_wheelbase() {
    let own = vehicle("ug-urdm-automovil");
    let mut other = own.clone();
    let unit = &mut other.units[0];
    unit.front_overhang = 0.70;
    unit.steer_axle.as_mut().unwrap().position = 0.70;
    unit.rear_axle.position = 3.80;
    unit.rear_overhang = 1.00;
    other.max_steer = (3.1 / ((5.85_f64 * 5.85 - 3.1 * 3.1).sqrt() - 0.9)).atan();
    for (v, unreached) in [(own, 0.21), (other, 0.06)] {
        let (corner, inner) = steady_radii(&v, v.min_front_axle_radius());
        println!("corner {corner:.3} m, inner side {inner:.3} m");
        assert!((corner - 6.20 - 0.05).abs() < 0.01, "{corner:.3} m");
        assert!((inner - 3.10 - unreached).abs() < 0.01, "{inner:.3} m");
    }
}

/// The turning radius that Table 1.19 (part 1, p. 1-86) gives to a «Single Unit
/// Bus», in metres. The table copies those of the «Red Book», whose bus has the same
/// wheelbase and width and a tail 0,20 m longer. The DV-3 turns on the 12,8 m of its
/// own row, in the table that the standard asks to design with (pp. 2-81 and 2-196):
/// an exception to the smaller of two angles. The gap stays in sight here.
const OTHER_BUS_RADIUS: f64 = 13.1;

/// On that radius, at the wheel, the bus would turn 1,14° less, and its inner side
/// would pass 0,67 m outside the 7,4 m of its row, and not 0,30. Table 1.19 does not
/// say where it measures: drawing PA-05 puts the 6,2 m of its car at the front
/// bumper, and there the 13,1 m would ask for a larger angle, 45,362°.
#[test]
fn the_bus_turns_on_the_radius_of_its_own_row() {
    let own = vehicle("ug-urdm-bus");
    let other = turning_on("ug-urdm-bus", OTHER_BUS_RADIUS, At::Wheel);
    let smaller = (own.max_steer - other.max_steer).to_degrees();
    assert!((smaller - 1.14).abs() < 0.01, "{smaller:.3}° smaller");
    let (_, inner) = steady_radii(&other, other.min_front_axle_radius());
    assert!((inner - 7.4 - 0.67).abs() < 0.01, "{inner:.3} m");
    let at_the_corner = turning_on("ug-urdm-bus", OTHER_BUS_RADIUS, At::Corner);
    let angle = at_the_corner.max_steer.to_degrees();
    assert!((angle - 45.362).abs() < 0.001, "{angle:.4}°");
    assert!(at_the_corner.max_steer > own.max_steer);
}

/// Table 2.25 gives one wheelbase to each unit of the combinations, which goes to a
/// single axle. With pairs of axles 1,20 m apart that end where it puts each one, as
/// the *Highway Geometric Design Guide* of Alberta (Figure D-5a, p. D-40) draws a
/// vehicle with the dimensions of the DV-4, the inner side would pass this near the
/// centre in the 180° turn, in metres: on the DV-4, 0,23 m outside its printed
/// radius.
const WITH_PAIRS_OF_AXLES: [(&str, f64); 2] = [
    ("ug-urdm-semirremolque-17", 6.03),
    ("ug-urdm-semirremolque-21", 2.21),
];

/// The combination `id` with those pairs of axles: the centre of each one goes half
/// of the 1,20 m ahead of its last axle.
fn with_pairs_of_axles(id: &str) -> Vehicle {
    let mut v = vehicle(id);
    let [tractor, trailer] = &mut v.units[..] else {
        panic!("{id}: not a tractor with a semi-trailer");
    };
    tractor.length -= 0.60;
    tractor.rear_axle.position -= 0.60;
    trailer.length += 0.60;
    trailer.rear_overhang += 0.60;
    let half = tractor.width / 2.0;
    let l = v.wheelbase();
    v.max_steer = (l / ((13.7_f64 * 13.7 - l * l).sqrt() - half)).atan();
    v
}

/// With them the DV-4 is the WB-15 of Chile's urban standard (REDEVU, 2009), whose
/// plate puts 13,62 m on the outer front wheel and 5,87 m on the inner side.
#[test]
fn with_pairs_of_axles_the_dv4_is_the_chilean_wb15() {
    let plan = |v: &Vehicle| {
        let (tractor, trailer) = (&v.units[0], &v.units[1]);
        [
            tractor.width,
            tractor.front_overhang,
            v.wheelbase(),
            tractor.hitch_from_rear_axle.unwrap(),
            trailer.width,
            trailer.towed_from_hitch.unwrap(),
            trailer.rear_overhang,
        ]
    };
    let own = plan(&with_pairs_of_axles("ug-urdm-semirremolque-17"));
    let chilean = plan(&vehicle("redevu-tracto-semirremolque"));
    for (a, b) in own.into_iter().zip(chilean) {
        assert!((a - b).abs() < 0.0005, "{own:?} and {chilean:?}");
    }
}

#[test]
fn the_single_axles_sweep_more_than_pairs_of_them() {
    for (id, expected) in WITH_PAIRS_OF_AXLES {
        let inner = minimum_turn_of(&with_pairs_of_axles(id)).inner;
        println!("{id}: {inner:.3} m");
        assert!((inner - expected).abs() < 0.01, "{id}: {inner:.3} m");
        assert!(inner > minimum_turn(id).inner, "{id}: {inner:.3} m");
    }
}

/// The roundabouts that the standard asks to design for these vehicles, in metres:
/// (id, the inscribed circle, its circulatory roadway with the apron of the central
/// island, and the room that the vehicle leaves there with its front corner on that
/// circle in a turn long enough to be steady). Each has the widest roadway and apron
/// of its table: the largest compact one (Table 2.17), for the truck and the bus, and
/// the largest one-lane one (2.18), the smallest two-lane one (2.19) and the largest
/// one of an industrial area (2.20), for «a semi-trailer vehicle» or the heavy ones.
/// The standard does not say which of its two semi-trailers it means: the DV-5 does
/// not fit the one-lane roundabouts.
const ROUNDABOUTS: [(&str, f64, f64, f64); 8] = [
    ("ug-urdm-camion", 30.0, 7.0, 2.50),
    ("ug-urdm-bus", 30.0, 7.0, 0.84),
    ("ug-urdm-semirremolque-17", 45.0, 7.4, 1.50),
    ("ug-urdm-semirremolque-21", 45.0, 7.4, -1.05),
    ("ug-urdm-semirremolque-17", 55.0, 9.1, 3.90),
    ("ug-urdm-semirremolque-21", 55.0, 9.1, 2.02),
    ("ug-urdm-semirremolque-17", 45.0, 8.5, 2.60),
    ("ug-urdm-semirremolque-21", 45.0, 8.5, 0.05),
];

#[test]
fn each_vehicle_leaves_this_room_in_the_roundabouts_of_its_class() {
    for (id, diameter, width, room) in ROUNDABOUTS {
        let v = vehicle(id);
        let (outer, front) = (diameter / 2.0, v.units[0].rear_axle.position);
        let rear = (outer * outer - front * front).sqrt() - v.units[0].width / 2.0;
        assert!(rear > v.min_rear_axle_radius(), "{id}, {diameter} m");
        let (corner, inner) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let left = width - (corner - inner);
        println!("{id}, {diameter} m: {left:.3} m of {width} m free");
        assert!((corner - outer).abs() < 0.001, "{id}: {corner:.4} m");
        assert!(
            (left - room).abs() < 0.01,
            "{id}, {diameter} m: {left:.3} m"
        );
    }
}

/// The turning circles at the end of a street, by the radius of the edge of their
/// asphalt, in metres: that of the buses (drawing VT-01) and that of the commercial
/// and industrial areas (VT-02).
const BUS_CIRCLE: f64 = 13.0;
const INDUSTRIAL_CIRCLE: f64 = 16.0;

/// At full lock the bus keeps its wheels inside its circle, 0,20 m from the edge,
/// though its front corner passes 1,14 m over it, and the four heavy vehicles turn
/// inside the other one with their whole body.
#[test]
fn the_heavy_vehicles_turn_in_the_circles_at_the_end_of_a_street() {
    let bus = vehicle("ug-urdm-bus");
    let wheel = (bus.min_rear_axle_radius() + bus.units[0].width / 2.0).hypot(bus.wheelbase());
    assert!((BUS_CIRCLE - wheel - 0.20).abs() < 0.001, "{wheel:.4} m");
    let over = minimum_turn("ug-urdm-bus").outer - BUS_CIRCLE;
    assert!((over - 1.14).abs() < 0.01, "{over:.3} m");
    for d in &DESIGNS[1..5] {
        let corner = minimum_turn(d.id).outer;
        println!("{}: {corner:.3} m", d.id);
        assert!(corner < INDUSTRIAL_CIRCLE, "{}: {corner:.3} m", d.id);
    }
}
