//! Ghana's design vehicles against the *Ghana Road Design Guide 2023* of its
//! Ministry of Roads and Highways (RDG 2023): the dimensions of its Table 5.26
//! (p. 5-198), the radii of its Figures 5.42 to 5.48 (pp. 5-199 to 5-205) and the
//! turns of 30° to 180° that they draw, the running widths of its widening
//! calculation (7.2.5.1, pp. 7-26 and 7-27) and the widths of its turning channels
//! (Table 8.14, p. 8-65). The CTR of each figure, the radius of the centre of the
//! front axle, is checked in tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, steady_rear_axles, vehicle};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::preview;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The L-12 truck and the L-12 bus share a row, whose overhangs and wheelbase
/// are those of the truck: the bus takes those of its own figure. The table
/// prints 12,1 m for the truck, 0,1 m more than its row adds up to, and they go
/// to its tail. The axles of each pair are read to scale on the plans.
const DESIGNS: [Design; 7] = [
    Design {
        id: "gh-rdg-automovil",
        row: "Small Vehicle (Saloon/Sedan)",
        length: 4.7,
        widths: &[1.7],
        heights: &[2.0],
        axles: &[0.8, 3.5],
        hitches: &[],
    },
    Design {
        id: "gh-rdg-furgon",
        row: "Medium Vehicle (SUV, van, pick-up)",
        length: 6.0,
        widths: &[2.0],
        heights: &[2.8],
        axles: &[1.0, 4.7],
        hitches: &[],
    },
    Design {
        id: "gh-rdg-camion-9",
        row: "Large Vehicle Type 1 (Medium bus, light/medium truck)",
        length: 9.1,
        widths: &[2.4],
        heights: &[4.1],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "gh-rdg-camion-12",
        row: "Large Vehicle Type 2 (Heavy truck/ large Bus)",
        length: 12.1,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[1.5, 7.435, 8.565],
        hitches: &[],
    },
    Design {
        id: "gh-rdg-bus-12",
        row: "Large Vehicle Type 2 (Heavy truck/ large Bus)",
        length: 12.1,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "gh-rdg-semirremolque-17",
        row: "Trailer Type 1 (Light semi-trailer truck)",
        length: 16.5,
        widths: &[2.5, 2.5],
        heights: &[4.1, 4.1],
        axles: &[1.3, 5.3, 13.65, 14.95],
        hitches: &[5.3],
    },
    Design {
        id: "gh-rdg-semirremolque-21",
        row: "Trailer Type 2 (Heavy semi-trailer truck)",
        length: 21.0,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 6.44, 7.76, 18.94, 20.26],
        hitches: &[7.1],
    },
];

/// Each name ends with «(RDG)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (RDG)");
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

/// The length of the tractor and of the semi-trailer of each combination, and how
/// far ahead of its king pin the semi-trailer starts, in metres. The guide prints
/// none of them: they come from its plans, read to scale, and the tail of the
/// tractor of the T-21, from the plan of the JICA's report that their files cite.
const BODIES: [(&str, [f64; 2], f64); 2] = [
    ("gh-rdg-semirremolque-17", [6.03, 12.13], 0.93),
    ("gh-rdg-semirremolque-21", [8.45, 15.18], 1.28),
];

/// Each body of the combinations is as long as its file derives it.
#[test]
fn each_body_of_the_combinations_keeps_its_length() {
    for (id, lengths, ahead) in BODIES {
        let units = vehicle(id).units;
        assert_eq!(units.len(), lengths.len(), "{id}");
        for (u, length) in units.iter().zip(lengths) {
            assert!((u.length - length).abs() < MM, "{id}: {} m", u.length);
        }
        let front = units[1].front_overhang;
        assert!((front - ahead).abs() < MM, "{id}: {front} m");
    }
}

/// The 180° turn of each vehicle, in metres: what its figure prints and what
/// the model does, which are also the figures of its file.
struct Turn {
    id: &'static str,
    /// «Minimum turning radius», that of the outside of the outer front tyre.
    wheel: f64,
    /// Where that face of the model passes with the centre of its front axle on
    /// the CTR: as it enters the turn, and once the turn is steady.
    trace: (f64, f64),
    /// The largest radius, traced by the outer front corner of the body
    /// («Max.»): printed, and that of the model once the turn is steady.
    corner: (f64, f64),
    /// The inner radius («min.»): printed, and that of the model.
    inner: (f64, f64),
}

const TURNS: [Turn; 7] = [
    Turn {
        id: "gh-rdg-automovil",
        wheel: 6.6,
        trace: (6.65, 6.56),
        corner: (6.9, 6.93),
        inner: (4.4, 4.29),
    },
    Turn {
        id: "gh-rdg-furgon",
        wheel: 7.3,
        trace: (7.4, 7.24),
        corner: (7.8, 7.8),
        inner: (4.4, 4.24),
    },
    Turn {
        id: "gh-rdg-camion-9",
        wheel: 12.8,
        trace: (12.8, 12.64),
        corner: (13.2, 13.26),
        inner: (8.6, 8.68),
    },
    Turn {
        id: "gh-rdg-camion-12",
        wheel: 15.6,
        trace: (15.75, 15.63),
        corner: (16.1, 16.31),
        inner: (11.1, 11.72),
    },
    Turn {
        id: "gh-rdg-bus-12",
        wheel: 12.8,
        trace: (12.75, 12.47),
        corner: (13.7, 13.85),
        inner: (7.5, 7.49),
    },
    Turn {
        id: "gh-rdg-semirremolque-17",
        wheel: 13.7,
        trace: (13.75, 13.69),
        corner: (14.1, 14.12),
        inner: (5.9, 6.87),
    },
    Turn {
        id: "gh-rdg-semirremolque-21",
        wheel: 13.7,
        trace: (13.8, 13.66),
        corner: (14.1, 14.22),
        inner: (2.9, 2.29),
    },
];

/// The guide prints its radii to the decimetre: in metres.
const ROUNDING: f64 = 0.05;

/// How far outside the printed largest radius the front corner passes, in
/// metres: 0,15 m at most, on the bus, and 0,21 m on the L-12 truck, whose
/// figure prints the radii of another vehicle (`TRUCK_INNER_UNREACHED`).
const CORNER_OUTSIDE: f64 = 0.15;
const TRUCK_CORNER_OUTSIDE: f64 = 0.21;

/// How far outside the printed inner radius the inner side of the L-12 truck
/// passes, in metres. The radii of its figure are those of AASHTO's SU-12, whose
/// wheelbase is 7,62 m, and the table gives this truck 6,5 m.
const TRUCK_INNER_UNREACHED: f64 = 0.62;

/// The same for the T-17. The 5,9 m of its figure are also those of AASHTO's
/// WB-12, and the turn that it draws is not that of its table
/// (`the_figure_of_the_t_17_turns_its_semi_trailer_on_the_last_axle`).
const SEMI_TRAILER_INNER_UNREACHED: f64 = 0.97;

/// The same for the L-9: little more than the rounding of the printed radii.
const INNER_OUTSIDE: f64 = 0.08;

/// The others pass inside theirs, by 0,16 m at most, but for the T-21: 0,61 m, on
/// the safe side. Its figure prints 2,9 m and draws, to scale, 2,2 m.
const INNER_INSIDE: f64 = 0.16;
const LONG_SEMI_TRAILER_INNER_INSIDE: f64 = 0.61;

/// With the centre of its front axle on the CTR, each model reproduces the
/// other radii of its figure, but for those gaps: the printed radius of the
/// outer front wheel lies between its entry and its steady turn, to 5 cm.
#[test]
fn each_model_turns_on_the_radii_of_its_figure() {
    for turn in &TURNS {
        let id = turn.id;
        let v = vehicle(id);
        let front = &v.units[0];
        let axle = front.steer_axle.as_ref().unwrap();
        let wheel = (axle.track + axle.tyre_width) / 2.0;
        let rear = v.min_rear_axle_radius();
        let entry = v.min_front_axle_radius() + wheel;
        let steady = (rear + wheel).hypot(v.wheelbase());
        let corner = (rear + front.width / 2.0).hypot(front.rear_axle.position);
        let inner = minimum_turn(id).inner;
        println!("{id}: wheel {entry:.4} to {steady:.4}, corner {corner:.4}, inner {inner:.4} m");
        for (model, told) in [
            (entry, turn.trace.0),
            (steady, turn.trace.1),
            (corner, turn.corner.1),
            (inner, turn.inner.1),
        ] {
            assert!(
                (model - told).abs() < 0.0075,
                "{id}: {model:.4}, not {told}"
            );
        }
        let near = (turn.trace.1 - ROUNDING - 1e-9)..=(turn.trace.0 + ROUNDING + 1e-9);
        assert!(near.contains(&turn.wheel), "{id}: {} m", turn.wheel);
        let truck = id == "gh-rdg-camion-12";
        let outside = turn.corner.1 - turn.corner.0;
        let most = if truck {
            TRUCK_CORNER_OUTSIDE
        } else {
            CORNER_OUTSIDE
        };
        assert!(
            (-1e-9..=most + 1e-9).contains(&outside),
            "{id}: {outside:.2} m"
        );
        let outside = turn.inner.1 - turn.inner.0;
        let gap = match id {
            "gh-rdg-camion-9" => Some(INNER_OUTSIDE),
            "gh-rdg-camion-12" => Some(TRUCK_INNER_UNREACHED),
            "gh-rdg-semirremolque-17" => Some(SEMI_TRAILER_INNER_UNREACHED),
            "gh-rdg-semirremolque-21" => Some(-LONG_SEMI_TRAILER_INNER_INSIDE),
            _ => None,
        };
        if let Some(gap) = gap {
            assert!((outside - gap).abs() < 1e-9, "{id}: {outside:.2} m");
        } else {
            let near = (-INNER_INSIDE - 1e-9)..0.0;
            assert!(near.contains(&outside), "{id}: {outside:.2} m");
        }
    }
}

/// «Max. steering angle» of each figure, in degrees, in the order of `DESIGNS`.
/// They are those of AASHTO vehicles, five of them with another wheelbase.
const PRINTED_ANGLES: [f64; 7] = [31.6, 31.6, 31.8, 31.8, 34.4, 20.3, 28.4];

/// The two vehicles that turn more than the angle that their figure prints, an
/// exception to the smaller angle (AGENTS.md, «Where a standard's own figures
/// disagree»): how much more, in degrees, and how far outside its printed radius,
/// in metres, that angle would put their outer front wheel. The table prints that
/// radius too.
const MORE_THAN_THE_PRINTED_ANGLE: [(&str, f64, f64); 2] =
    [("gh-rdg-furgon", 3.72, 0.63), ("gh-rdg-bus-12", 6.97, 1.70)];

/// How much less than the CTR the radius of the outer front wheel asks for, if it
/// is read once the turn is steady, in degrees: 1,34° on the L-12 bus and up to
/// 0,48° on the others.
const LESS_AT_THE_WHEEL_OF_THE_BUS: f64 = 1.34;
const LESS_AT_THE_WHEEL: f64 = 0.48;

/// Every other vehicle turns less than its figure prints, and only by those
/// angles does any turn more than the radius of its wheel asks for.
#[test]
fn only_the_van_and_the_bus_turn_more_than_their_figures_print() {
    for ((d, turn), printed) in DESIGNS.iter().zip(&TURNS).zip(PRINTED_ANGLES) {
        assert_eq!(d.id, turn.id);
        let v = vehicle(d.id);
        let axle = v.units[0].steer_axle.as_ref().unwrap();
        let (l, wheel) = (v.wheelbase(), (axle.track + axle.tyre_width) / 2.0);
        let more = v.max_steer.to_degrees() - printed;
        if let Some(&(id, over, outside)) = MORE_THAN_THE_PRINTED_ANGLE.iter().find(|m| m.0 == d.id)
        {
            assert!((more - over).abs() < 0.005, "{id}: {more:.3}°");
            let gap = (l / printed.to_radians().tan() + wheel).hypot(l) - turn.wheel;
            assert!((gap - outside).abs() < 0.005, "{id}: {gap:.3} m");
        } else {
            assert!(more < 0.0, "{}: {more:.3}°", d.id);
        }
        let at_the_wheel = (l / ((turn.wheel * turn.wheel - l * l).sqrt() - wheel)).atan();
        let less = (v.max_steer - at_the_wheel).to_degrees();
        println!(
            "{}: {more:+.3}° on the printed angle, {less:+.3}° on the wheel's",
            d.id
        );
        if d.id == "gh-rdg-bus-12" {
            assert!(
                (less - LESS_AT_THE_WHEEL_OF_THE_BUS).abs() < 0.005,
                "{less:.3}°"
            );
        } else {
            assert!(less < LESS_AT_THE_WHEEL, "{}: {less:.3}°", d.id);
        }
    }
}

/// The inner path that the figure of the T-17 draws does not come out of its
/// table, but, to 6 cm of the printed radius, of a semi-trailer that turned on
/// its last axle, 9,65 m behind the king pin, with the centre of the front axle
/// on a circle of 12,2 m. The file keeps the 9,0 m to the centre of the two
/// axles, where the table, the plan of that figure and the widening calculation
/// put them.
#[test]
fn the_figure_of_the_t_17_turns_its_semi_trailer_on_the_last_axle() {
    let mut v = vehicle("gh-rdg-semirremolque-17");
    v.max_steer = (v.wheelbase() / 12.2).asin();
    let trailer = &mut v.units[1];
    trailer.rear_axle.position += 0.65;
    trailer.rear_overhang -= 0.65;
    trailer.towed_from_hitch = Some(9.65);
    let inner = minimum_turn_of(&v).inner;
    println!("{inner:.4} m");
    assert!((inner - 5.9).abs() < 0.06, "{inner:.4} m");
}

/// The turns that each figure draws, in degrees.
const DEGREES: [f64; 6] = [30.0, 60.0, 90.0, 120.0, 150.0, 180.0];

/// How near the centre of the figure the path of the inner rear wheel comes in
/// each of those turns, in metres, read to scale on the images, to one of their
/// pixels: from 4 to 6 cm. The other three figures draw another vehicle: those
/// of the S-5 and of the M-6, AASHTO's P, and that of the L-12 truck, the bus
/// with one more axle.
const DRAWN: [(&str, [f64; 6]); 4] = [
    ("gh-rdg-camion-9", [9.32, 8.87, 8.71, 8.67, 8.66, 8.65]),
    ("gh-rdg-bus-12", [9.01, 8.34, 7.96, 7.81, 7.72, 7.67]),
    (
        "gh-rdg-semirremolque-17",
        [9.35, 8.28, 7.55, 6.98, 6.54, 6.17],
    ),
    (
        "gh-rdg-semirremolque-21",
        [8.76, 6.92, 5.44, 4.20, 3.13, 2.19],
    ),
];

/// How far outside its drawing the inner wheel of the T-17 passes in each turn,
/// in metres. In that of 180° the figure prints 5,9 m and draws 6,17 m.
const SEMI_TRAILER_OUTSIDE_ITS_DRAWING: [f64; 6] = [0.31, 0.32, 0.34, 0.43, 0.54, 0.70];

/// The same for the other three, less than 0 where the wheel passes inside: the L-9
/// keeps up to 0,21 m outside, in the turns of 30° and 60°; the bus, up to 0,09 m
/// outside and 0,18 m inside; and the T-21, up to 0,10 m outside. The gaps stay in
/// sight here.
const DRAWING: [(&str, [f64; 6]); 3] = [
    ("gh-rdg-camion-9", [0.21, 0.21, 0.15, 0.08, 0.05, 0.03]),
    ("gh-rdg-bus-12", [0.09, 0.06, 0.01, -0.09, -0.14, -0.18]),
    (
        "gh-rdg-semirremolque-21",
        [0.07, 0.07, 0.06, 0.07, 0.08, 0.10],
    ),
];

/// How near the centre of its circle the inner rear wheel of `v` comes in a turn
/// of `degrees` from straight ahead with the centre of its front axle on the CTR,
/// or on the straight line that follows.
fn inner_wheel(v: &Vehicle, degrees: f64) -> f64 {
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Arc {
                radius,
                sweep: degrees.to_radians(),
            },
            Segment::Straight { length: 30.0 },
        ],
    };
    let frames = simulate(v, &path, 0.01);
    preview(v, &frames, 5.0)
        .wheels
        .iter()
        .flatten()
        .map(|p| p.0.hypot(p.1 - radius))
        .fold(f64::INFINITY, f64::min)
}

/// In the six turns of its figure, each model comes as near the centre as the
/// drawing, but for the gaps named above, to the centimetre.
#[test]
fn the_inner_wheels_follow_the_six_turns_of_the_figures() {
    for (id, drawn) in DRAWN {
        let v = vehicle(id);
        for (k, (degrees, drawn)) in DEGREES.into_iter().zip(drawn).enumerate() {
            let outside = inner_wheel(&v, degrees) - drawn;
            let told = format!("{id}, {degrees}°: {outside:+.3} m, {drawn}");
            println!("{told}");
            let gaps = match DRAWING.iter().find(|d| d.0 == id) {
                Some((_, gaps)) => gaps,
                None => &SEMI_TRAILER_OUTSIDE_ITS_DRAWING,
            };
            assert!((outside - gaps[k]).abs() < 0.01, "{told}");
        }
    }
}

/// How wide `v` sweeps in a steady turn with its first rear axle on `rear`, from
/// its outer front corner to its nearest side, or `None` on a circle that its
/// trailer cannot hold.
fn swept(v: &Vehicle, rear: f64) -> Option<f64> {
    let front = &v.units[0];
    let corner = (rear + front.width / 2.0).hypot(front.rear_axle.position);
    let axles = steady_rear_axles(v, rear)?;
    let sides = axles.iter().zip(&v.units).map(|(r, u)| r - u.width / 2.0);
    Some(corner - sides.fold(f64::INFINITY, f64::min))
}

/// The radius of the first rear axle of `v` that puts its outer front corner on
/// `outer`.
fn with_its_corner_on(v: &Vehicle, outer: f64) -> f64 {
    let front = &v.units[0];
    let ahead = front.rear_axle.position;
    (outer * outer - ahead * ahead).sqrt() - front.width / 2.0
}

/// The running width B that the guide works out for a curve of 100 m, run by
/// the centre of the front of the vehicle: «Trailer», p. 7-26, with the
/// dimensions of the T-17, and «Large vehicle», p. 7-27, with those of the L-12
/// truck. The models sweep it to the millimetre.
#[test]
fn the_models_sweep_the_widths_of_the_widening_calculation() {
    for (id, printed) in [
        ("gh-rdg-semirremolque-17", 3.045),
        ("gh-rdg-camion-12", 2.817),
    ] {
        let v = vehicle(id);
        let ahead = v.units[0].rear_axle.position;
        let rear = (100.0 * 100.0 - ahead * ahead).sqrt();
        let width = swept(&v, rear).unwrap();
        println!("{id}: {width:.4} m against {printed} m");
        assert!((width - printed).abs() < 0.001, "{id}: {width:.4} m");
    }
}

/// Table 8.14: the width of a turning channel, by its outer radius from this
/// one on, in metres. Appendix F repeats it (p. F-4). «Trailer».
const TRAILER_CHANNELS: [(f64, f64); 11] = [
    (13.0, 8.5),
    (14.0, 8.0),
    (15.0, 7.5),
    (16.0, 7.0),
    (17.0, 6.5),
    (19.0, 6.0),
    (21.0, 5.5),
    (25.0, 5.0),
    (30.0, 4.5),
    (40.0, 4.0),
    (60.0, 3.5),
];

/// «Other vehicles».
const OTHER_CHANNELS: [(f64, f64); 5] = [
    (13.0, 5.5),
    (15.0, 5.0),
    (19.0, 4.5),
    (25.0, 4.0),
    (40.0, 3.5),
];

/// How much wider than the first channel the T-17 comes out, in metres.
const WIDER_THAN_THE_FIRST_CHANNEL: f64 = 0.11;

/// The table is what the T-17 and the L-12 truck sweep with their front corner
/// on the outer radius, rounded up to the half metre, but for the first channel
/// of the trailer. In the first two of each, the comparison is only one of
/// dimensions: at full lock, their corners pass at 14,12 and 16,31 m.
#[test]
fn the_channels_are_the_widths_of_the_t_17_and_of_the_truck() {
    let t17 = vehicle("gh-rdg-semirremolque-17");
    let truck = vehicle("gh-rdg-camion-12");
    for (v, channels) in [(&t17, &TRAILER_CHANNELS[..]), (&truck, &OTHER_CHANNELS[..])] {
        for &(outer, printed) in channels {
            let width = swept(v, with_its_corner_on(v, outer)).unwrap();
            println!("{}: {width:.3} m of {printed} m, on {outer} m", v.id);
            if v.id == t17.id && outer == 13.0 {
                let wider = width - printed;
                assert!(
                    (wider - WIDER_THAN_THE_FIRST_CHANNEL).abs() < 0.005,
                    "{wider:.3} m"
                );
            } else {
                let half_metres = (width * 2.0).ceil() / 2.0;
                assert_eq!(half_metres, printed, "{}, {outer} m: {width:.3} m", v.id);
            }
        }
    }
    // The T-21 and the L-12 bus ask for more than the channels of their class.
    for (id, outer, printed, told) in [
        ("gh-rdg-semirremolque-21", 17.0, 6.5, 11.68),
        ("gh-rdg-bus-12", 15.0, 5.0, 6.06),
    ] {
        let v = vehicle(id);
        let width = swept(&v, with_its_corner_on(&v, outer)).unwrap();
        assert!((width - told).abs() < 0.0075, "{id}: {width:.4} m");
        assert!(width > printed, "{id}: {width:.4} m");
    }
}

/// The simulation sweeps the widths that these tests compute, with the front
/// corner on 19 m, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_widths() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = with_its_corner_on(&v, 19.0);
        let (outer, inner) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let gap = (outer - inner - swept(&v, rear).unwrap()).abs();
        println!("{}: {:.4} m, {gap:.4} m off", d.id, outer - inner);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}

/// The T-21 cannot hold the circle of its radius: it is that of a short turn,
/// like the ones of its figure. Every other vehicle holds its own.
#[test]
fn only_the_t_21_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        let long = d.id == "gh-rdg-semirremolque-21";
        assert_eq!(steady.is_none(), long, "{}", d.id);
    }
}
