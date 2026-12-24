//! Laos's design vehicles against the *Road Design Manual* of its Ministry of
//! Public Works and Transport (RDM, August 2018): the dimensions of its Table
//! 3.2.3 (p. 3-7) and of its plans (p. 3-8), and the 180° turns of its plates (pp.
//! 3-9 and 3-10), with the two other radii that each one prints. The bus has no
//! plate: it is compared with that of the AASHTO bus of the same dimensions. The
//! smallest turning radius of the table, at the outer edge of the outer front
//! tyre, is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, steady_rear_axles, vehicle};
use std::f64::consts::FRAC_PI_2;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_friction::Standard;
use steerline_engine::side_view::straight_length;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The table gives one height to each combination, and a range to the truck or
/// bus, 3,4 to 4,1 m, whose upper end counts. The two rear axles of the bus stand
/// where the table puts them, not where the plan draws them (`TAIL_SWINGS_LESS`).
/// The manual does not give the king pins: they go over the rear axle of the
/// tractor, or over the centre of its pair, as in AASHTO's plates.
const DESIGNS: [Design; 4] = [
    Design {
        id: "la-rdm-camion",
        row: "Single unit truck Or bus",
        length: 9.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "la-rdm-bus-3-ejes",
        row: "Large bus (B12)",
        length: 12.2,
        widths: &[2.6],
        heights: &[3.7],
        axles: &[1.8, 9.1, 10.2],
        hitches: &[],
    },
    Design {
        id: "la-rdm-semirremolque-wb12",
        row: "Trailer truck combination (WB12)",
        length: 15.2,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 5.2, 12.2, 13.4],
        hitches: &[5.2],
    },
    Design {
        id: "la-rdm-semirremolque-wb15",
        row: "Trailer truck combination (WB15)",
        length: 16.7,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[0.9, 5.8, 7.0, 14.9, 16.1],
        hitches: &[6.4],
    },
];

/// Each name ends with «(RDM Laos)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (RDM Laos)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. The manual
/// prints only the overall one. On the two combinations, the tail of the tractor
/// is read to scale on its plan, and the front of the semi-trailer is that of
/// other plates, AASHTO's WB-12 and the WB-15 of Chile's REDEVU.
const BODIES: [&[f64]; 4] = [&[9.1], &[12.2], &[6.15, 10.91], &[7.88, 11.6]];

/// Each body is as long as its dimensions add up to.
#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let bodies: Vec<f64> = vehicle(d.id).units.iter().map(|u| u.length).collect();
        assert_eq!(bodies, lengths, "{}", d.id);
    }
}

/// The two other radii of a plate, in metres: what the manual prints and what
/// the model does in the same 180° turn, at full lock.
struct Plate {
    id: &'static str,
    /// The path of the outer front corner («max», «Path of Overhang»).
    corner: (f64, f64),
    /// The path of the inner rear wheel («min», «Path of Right Rear Wheel»), at
    /// the side of the last unit.
    inner: (f64, f64),
}

const PLATES: [Plate; 3] = [
    Plate {
        id: "la-rdm-camion",
        corner: (13.4, 13.41),
        inner: (8.7, 8.67),
    },
    Plate {
        id: "la-rdm-semirremolque-wb12",
        corner: (12.6, 12.64),
        inner: (6.1, 5.88),
    },
    Plate {
        id: "la-rdm-semirremolque-wb15",
        corner: (14.1, 14.09),
        inner: (6.0, 6.03),
    },
];

/// The plates print their radii to the decimetre: a model may fall this much
/// short of them, in metres. The worst case is the inner side of the WB15, 3 cm
/// outside its 6,0 m.
const ROUNDING: f64 = 0.05;

/// How much farther in than the 6,1 m of its plate the inner side of the WB12
/// passes, in metres, on the safe side. The manual does not say where its king
/// pin goes, and that radius would ask for it 0,27 m behind the rear axle of the
/// tractor, or for a steering angle 0,3° smaller: the turning radius governs.
const WB12_FARTHER_IN: f64 = 0.22;

/// With its outer front wheel on the radius of the table at full lock, each
/// vehicle drives the turn of its plate: the front corner and the inner side.
#[test]
fn each_vehicle_drives_the_turn_of_its_plate() {
    for plate in &PLATES {
        let id = plate.id;
        let t = minimum_turn(id);
        println!("{id}: corner {:.4} m, inner {:.4} m", t.outer, t.inner);
        assert!((t.outer - plate.corner.1).abs() < 0.0075, "{id}");
        assert!((t.inner - plate.inner.1).abs() < 0.0075, "{id}");
        let corner = plate.corner.1 - plate.corner.0;
        assert!(corner.abs() < ROUNDING, "{id}: corner {corner:+.2} m");
        let farther_in = plate.inner.0 - plate.inner.1;
        if id == "la-rdm-semirremolque-wb12" {
            let apart = farther_in - WB12_FARTHER_IN;
            assert!(apart.abs() < 1e-9, "{id}: {farther_in:+.2} m farther in");
        } else {
            let told = format!("{id}: {farther_in:+.2} m farther in");
            assert!(farther_in.abs() < ROUNDING, "{told}");
        }
    }
}

/// How near the centre of the turn the inner side of each vehicle of the plates
/// comes in a steady turn at full lock, in metres: 0,02 m nearer than in the 180°
/// turn on the truck, 0,33 m on the WB12 and 0,72 m on the WB15.
const STEADY_INNER: [(&str, f64); 3] = [
    ("la-rdm-camion", 8.65),
    ("la-rdm-semirremolque-wb12", 5.54),
    ("la-rdm-semirremolque-wb15", 5.31),
];

/// Every vehicle holds the circle of its radius.
#[test]
fn every_vehicle_holds_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert!(steady.is_some(), "{}", d.id);
    }
    for (id, inner) in STEADY_INNER {
        let v = vehicle(id);
        let (_, side) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: {side:.4} m in a steady turn");
        assert!((side - inner).abs() < 0.0075, "{id}: {side:.4} m");
    }
}

/// From the front axle of the bus to the centre of its two rear ones, in metres:
/// where the table puts it, 7,3 m to the second axle and 1,1 m more to the
/// third, and where the plan of p. 3-8 draws it, with an axle on each side of
/// the 7,3 m.
const BY_THE_TABLE: f64 = 7.85;
const BY_THE_PLAN: f64 = 7.3;

/// The bus with its equivalent rear axle `wheelbase` metres behind the front one
/// and `steer` as its full lock.
fn bus(wheelbase: f64, steer: f64) -> Vehicle {
    let mut v = vehicle("la-rdm-bus-3-ejes");
    let unit = &mut v.units[0];
    unit.rear_axle.position = unit.front_overhang + wheelbase;
    unit.rear_overhang = unit.length - unit.rear_axle.position;
    v.max_steer = steer;
    v
}

/// AASHTO's intercity bus of 2004, the BUS-12, whose dimensions the table gives
/// to its B12, as the plate that SIECA's *Manual Centroamericano* (2011)
/// reproduces in its Figure A1.5 (p. 399) turns it, in metres: the radius of the
/// centre of its front axle («CTR»), that of its front corner and that of its
/// inner side. It turns wider than the 12,0 m that the table prints for the B12
/// (`CORNER_FARTHER_OUT`).
const AASHTO_BUS: [f64; 3] = [12.44, 14.58, 8.41];

/// How far outside that inner side the bus passes with its rear axles where the
/// plan draws them, in metres. With those of the table, 0,02 m.
const PLAN_OUTSIDE: f64 = 0.41;

/// The plate of the AASHTO bus tells the axles of the table from those of the
/// plan.
#[test]
fn the_axles_of_the_bus_are_those_of_the_table() {
    let [centre, corner, inner] = AASHTO_BUS;
    let on_the_plate = |wheelbase: f64| {
        let t = minimum_turn_of(&bus(wheelbase, (wheelbase / centre).asin()));
        println!(
            "{wheelbase} m: corner {:.4}, inner {:.4} m",
            t.outer, t.inner
        );
        t
    };
    let table = on_the_plate(BY_THE_TABLE);
    assert!((table.outer - corner).abs() < 0.015, "{:.3} m", table.outer);
    assert!((table.inner - inner).abs() < 0.03, "{:.3} m", table.inner);
    let plan = on_the_plate(BY_THE_PLAN);
    let outside = plan.inner - inner - PLAN_OUTSIDE;
    assert!(outside.abs() < 0.0075, "{:.3} m", plan.inner);
}

/// How far the tail of `v` swings out of the side it leaves, in metres, when the
/// centre of its front axle goes from a straight line onto its smallest circle.
fn tail_swing(v: &Vehicle) -> f64 {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: 5.0 },
            Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: FRAC_PI_2,
            },
        ],
    };
    let unit = &v.units[0];
    let half = unit.width / 2.0;
    // To the left, the tail swings out to the right.
    simulate(v, &path, 0.01)
        .iter()
        .map(|f| -half - f.units[0].world_point(-unit.rear_overhang, -half).1)
        .fold(0.0, f64::max)
}

/// The bus follows the table, which puts its rear axles farther back than the
/// plan. With the outer front wheel on the printed 12,0 m in both, it steers the
/// larger angle, 45,3° and not 41,6°, and sweeps this much more on the inside of
/// a steady turn, the safe side; but its tail swings out this much less on
/// entering the turn, 0,09 m and not 0,17, in metres.
const SWEEPS_MORE: f64 = 0.45;
const TAIL_SWINGS_LESS: f64 = 0.07;

#[test]
fn the_bus_sweeps_more_than_on_its_plan_and_swings_its_tail_less() {
    let at_its_radius = |wheelbase: f64| {
        let rear = (12.0 * 12.0 - wheelbase * wheelbase).sqrt() - 1.3;
        let v = bus(wheelbase, (wheelbase / rear).atan());
        let (_, inner) = steady_radii(&v, v.min_front_axle_radius());
        let (tail, steer) = (tail_swing(&v), v.max_steer.to_degrees());
        println!("{wheelbase} m: {steer:.3}°, inner {inner:.4} m, tail {tail:.4} m");
        (steer, inner, tail)
    };
    let (table, plan) = (at_its_radius(BY_THE_TABLE), at_its_radius(BY_THE_PLAN));
    assert!((table.0 - 45.3).abs() < 0.05 && (plan.0 - 41.6).abs() < 0.05);
    assert!((plan.1 - table.1 - SWEEPS_MORE).abs() < 0.0075);
    assert!((plan.2 - table.2 - TAIL_SWINGS_LESS).abs() < 0.0075);
    let ours = vehicle("la-rdm-bus-3-ejes");
    assert!((ours.max_steer.to_degrees() - table.0).abs() < 1e-3);
    assert!((tail_swing(&ours) - table.2).abs() < 1e-4);
}

/// The smallest turning radius of that AASHTO bus, in metres, to the path of its
/// left front wheel. The 12,0 m that the table prints for the B12 may be a
/// misprint: they match the radius of another bus of the same edition, the large
/// school bus, S-BUS-12 (12,01 m, Figure A1.9, p. 403), which is as long but has
/// 6,10 m between its axles.
const AASHTO_BUS_RADIUS: f64 = 13.73;

/// How much farther out the front corner of the bus would pass on that radius in
/// the 180° turn, in metres: at 14,83 m from the centre, and not at 13,24. If the
/// 12,0 m are a misprint, the real bus needs this much more room than the model.
const CORNER_FARTHER_OUT: f64 = 1.59;

/// The bus turns on the printed 12,0 m, at 45,3°, and not on the radius of the
/// AASHTO bus of its dimensions, at 38,2°.
#[test]
fn the_bus_turns_tighter_than_the_aashto_bus_of_its_dimensions() {
    let turn = |radius: f64| {
        let rear = (radius * radius - BY_THE_TABLE * BY_THE_TABLE).sqrt() - 1.3;
        let v = bus(BY_THE_TABLE, (BY_THE_TABLE / rear).atan());
        let (steer, corner) = (v.max_steer.to_degrees(), minimum_turn_of(&v).outer);
        println!("{radius} m: {steer:.3}°, corner {corner:.4} m");
        (steer, corner)
    };
    let (printed, aashto) = (turn(12.0), turn(AASHTO_BUS_RADIUS));
    assert!((printed.0 - 45.3).abs() < 0.05 && (aashto.0 - 38.2).abs() < 0.05);
    assert!((aashto.1 - printed.1 - CORNER_FARTHER_OUT).abs() < 0.0075);
    let ours = minimum_turn("la-rdm-bus-3-ejes").outer;
    assert!((ours - printed.1).abs() < 1e-3, "{ours:.4} m");
}

/// The two rows of the table that the library leaves out, because AASHTO's
/// vehicles of today are they: the id of that vehicle and, in metres, what the
/// manual prints: the length, the width, the front and the rear overhang and the
/// turning radius, and the wheelbases, on the WB19 up to the centre of each pair
/// of its plan (p. 3-8).
const LEFT_OUT: [(&str, [f64; 5], &[f64]); 2] = [
    ("aashto-p", [5.8, 2.1, 0.9, 1.5, 7.3], &[3.4]),
    (
        "aashto-wb-19",
        [21.03, 2.6, 1.22, 1.37, 13.7],
        &[5.94, 12.5],
    ),
];

/// They keep the manual's dimensions in plan, and its turning radius, to 5 cm.
#[test]
fn the_rows_left_out_are_vehicles_of_aashto() {
    for (id, [length, width, front, rear, radius], wheelbases) in LEFT_OUT {
        let v = vehicle(id);
        let (first, last) = (&v.units[0], v.units.last().unwrap());
        let axle = first.steer_axle.as_ref().unwrap();
        let to_the_face = (axle.track + axle.tyre_width) / 2.0;
        let wheel = (v.min_rear_axle_radius() + to_the_face).hypot(v.wheelbase());
        let mut pairs = vec![
            (straight_length(&v), length),
            (first.width, width),
            (first.front_overhang, front),
            (last.rear_overhang, rear),
            (wheel, radius),
            (v.wheelbase(), wheelbases[0]),
        ];
        pairs.extend(last.towed_from_hitch.map(|towed| (towed, wheelbases[1])));
        for (ours, printed) in pairs {
            let apart = (ours - printed).abs();
            assert!(apart < 0.055, "{id}: {ours:.3} m, not {printed} m");
        }
    }
}

/// Table 3.3.9 (p. 3-34): the side friction by design speed, in km/h; and the
/// smallest radii of Table 3.3.11 (p. 3-35), with a superelevation of 10 %, in
/// metres.
const SIDE_FRICTION: [(f64, f64, f64); 10] = [
    (20.0, 0.35, 7.0),
    (30.0, 0.28, 19.0),
    (40.0, 0.23, 38.0),
    (50.0, 0.19, 68.0),
    (60.0, 0.17, 105.0),
    (70.0, 0.15, 154.0),
    (80.0, 0.14, 210.0),
    (90.0, 0.13, 277.0),
    (100.0, 0.12, 358.0),
    (120.0, 0.09, 597.0),
];

/// The library has no table of Laos: its manual takes AASHTO's, value by value,
/// and its smallest radii come out of it, to the metre.
#[test]
fn the_side_friction_of_the_manual_is_aashtos() {
    let aashto = Standard::Aashto.table();
    for (speed, f, radius) in SIDE_FRICTION {
        assert!(aashto.contains(&(speed, f)), "{speed} km/h");
        let model = speed * speed / (127.0 * (0.10 + f));
        assert_eq!(model.round(), radius, "{speed} km/h: {model:.1} m");
    }
}
