//! Denmark's design vehicles (typekøretøjer) against the road rules of
//! Vejdirektoratet (Vejregler, *Grundlag for udformning af trafikarealer*,
//! September 2023, corrected to December 2025): the plans and side views of
//! its section 6.1.2 (pp. 38 to 44), whose dimensions they keep, and the
//! angles of the front wheels of its Figur 6.7 (p. 49), checked in
//! tests/published_radius.rs. The manual prints no radius: the circles their
//! turns run on are read here on the official plates of their tracking
//! curves, drawn to scale.

mod common;

use std::f64::consts::FRAC_PI_2;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{outer_wheel_path, steady_radii, vehicle};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{stop_and_steer, Click, Path, Pose, Segment, Solved};
use steerline_engine::sweep::unit_outline;
use steerline_engine::{RearSteering, Vehicle};

/// Each vehicle as the manual gives it: `row`, its name in the list and in
/// the captions; the overall length; the width of each unit; the heights,
/// 4,00 m for the trucks and their boxes and 3,65 m for the buses (section
/// 6.1.4, p. 45), 3,3 m for the motor home (p. 41), 1,25 m for the trailer's
/// front axle, as on the library's other dollies, and, for the tractor, its
/// trailer and the car, those their files say; the drawn axles and the king
/// pins and couplings, from the front.
const DESIGNS: [Design; 13] = [
    Design {
        id: "dk-vr-tractor-barredor",
        row: "Traktor med anhænger og kost",
        length: 6.86,
        widths: &[1.43, 1.27],
        heights: &[2.29, 1.26],
        axles: &[1.74, 3.46, 6.51],
        hitches: &[4.06],
    },
    Design {
        id: "dk-vr-automovil",
        row: "Person- og varebil",
        length: 4.80,
        widths: &[1.85],
        heights: &[1.90],
        axles: &[0.95, 3.70],
        hitches: &[],
    },
    Design {
        id: "dk-vr-bus-12",
        row: "Bus med længden 12 m",
        length: 12.00,
        widths: &[2.55],
        heights: &[3.65],
        axles: &[2.72, 8.72],
        hitches: &[],
    },
    // The third axle of the two long buses steers itself («medløbsaksel»):
    // they turn on the second, and the drawings show the three.
    Design {
        id: "dk-vr-bus-13",
        row: "Bus med længden 13,7 m",
        length: 13.70,
        widths: &[2.55],
        heights: &[3.65],
        axles: &[2.61, 9.06, 10.55],
        hitches: &[],
    },
    Design {
        id: "dk-vr-bus-15",
        row: "Bus med længden 15 m",
        length: 15.00,
        widths: &[2.55],
        heights: &[3.65],
        axles: &[2.71, 10.00, 11.60],
        hitches: &[],
    },
    Design {
        id: "dk-vr-bus-biarticulado",
        row: "Flerleddet bus med længde på 25 m",
        length: 25.00,
        widths: &[2.55, 2.55, 2.55],
        heights: &[3.65, 3.65, 3.65],
        axles: &[2.80, 9.38, 16.39, 23.10],
        hitches: &[11.17, 18.18],
    },
    Design {
        id: "dk-vr-casa-rodante",
        row: "Autocamper",
        length: 7.50,
        widths: &[2.35],
        heights: &[3.3],
        axles: &[1.25, 5.83],
        hitches: &[],
    },
    // The plans dimension the centre of a truck's tandem; its two axles are
    // drawn as far apart as in the side view.
    Design {
        id: "dk-vr-camion-recolector",
        row: "Renovationskøretøjer/lastbil 10 m",
        length: 9.62,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.85, 5.755, 7.105],
        hitches: &[],
    },
    Design {
        id: "dk-vr-camion",
        row: "Lastbil med længden 12 m",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.45, 7.635, 8.865],
        hitches: &[],
    },
    Design {
        id: "dk-vr-camion-remolque",
        row: "Påhængsvogntog",
        length: 18.75,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.4, 6.27, 7.53, 11.80, 17.60],
        hitches: &[8.90, 11.80],
    },
    Design {
        id: "dk-vr-semirremolque",
        row: "Sættevogntog",
        length: 16.50,
        widths: &[2.55, 2.55],
        heights: &[4.0, 4.0],
        axles: &[1.4, 5.0, 12.23, 13.30, 14.37],
        hitches: &[4.40],
    },
    Design {
        id: "dk-vr-tren-modular",
        row: "Modulvogntog",
        length: 25.18,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.0, 4.0, 4.0],
        axles: &[1.42, 3.95, 5.33, 11.25, 13.07, 19.54, 20.85, 22.16],
        hitches: &[4.67, 13.12],
    },
    // The manual dimensions this one to the last axle of each group, and its
    // plate, to the centre of the group: its curves run on the plate's.
    Design {
        id: "dk-vr-transporte-especial",
        row: "Specialkøretøj",
        length: 22.00,
        widths: &[2.55, 2.55],
        heights: &[4.0, 4.0],
        axles: &[1.2, 5.385, 6.615, 18.2, 19.4, 20.6],
        hitches: &[5.40],
    },
];

/// Each name ends with «(Vejregler)», each class is its name in the manual,
/// and each vehicle keeps the plan's length and widths, and its heights.
#[test]
fn the_design_vehicles_keep_the_manuals_figures() {
    assert_keeps_its_table(&DESIGNS, " (Vejregler)");
}

/// The side views draw the axles where the plans put them.
#[test]
fn the_side_views_draw_the_axles_of_the_plans() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its plan puts its king pin or coupling.
#[test]
fn the_couplings_are_where_the_plans_put_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The circles of the outer front corner and, on the rigid vehicles, of the
/// inner side, in metres, on the official plates of the tracking curves at 5
/// km/h («køremåde B»), and the angle of the front wheels in gon in Figur
/// 6.7: (vehicle id, that angle, outer circle, inner one). Read on the vector
/// drawing of each plate, to its scale, 1:200, by fitting a circle to 12 m of
/// its arc, within 2 cm: the plates of 12-7-2013, «Arealbehov for …», in
/// *Kørekurver 1:200*, and that of the 25 m bus of 1-12-2019, in *Kørekurver
/// for 25 m bus, Køremåde B, 1:200*. That bus has no angle in Figur 6.7: its
/// plate prints 42 gon, the edition of 2019, Figur 6.5, 47 gon and 42
/// degrees, and the circle of the plate is that of the 42 degrees
/// (`OUTSIDE_WITH_THE_PRINTED_GON`).
const PLATES: [(&str, f64, f64, Option<f64>); 10] = [
    ("dk-vr-automovil", 40.0, 5.96, None),
    ("dk-vr-camion-recolector", 39.0, 10.13, Some(5.27)),
    ("dk-vr-camion", 44.0, 12.50, Some(6.83)),
    ("dk-vr-bus-12", 50.0, 11.36, Some(4.72)),
    ("dk-vr-bus-13", 46.0, 12.45, Some(6.02)),
    ("dk-vr-bus-15", 59.0, 12.05, Some(4.20)),
    ("dk-vr-camion-remolque", 43.0, 10.64, None),
    ("dk-vr-semirremolque", 43.0, 7.59, None),
    ("dk-vr-transporte-especial", 50.0, 8.52, None),
    ("dk-vr-bus-biarticulado", 47.0, 12.61, None),
];

/// The circles of the outer front corner and of the inner side of the first
/// unit in a steady turn at full lock.
fn circles(v: &Vehicle) -> (f64, f64) {
    let lead = v.without_trailers().unwrap_or_else(|| v.clone());
    steady_radii(&lead, lead.min_front_axle_radius())
}

/// With the angle in gon, each vehicle runs on the circles of its plate: its
/// front corner within 9 cm, and its inner side within 12 cm.
#[test]
fn with_the_angle_in_gon_each_vehicle_runs_on_the_circles_of_its_plate() {
    let mut failures = Vec::new();
    for (id, gon, outer, inner) in PLATES {
        let mut v = vehicle(id);
        v.max_steer = (gon * 0.9_f64).to_radians();
        let (o, i) = circles(&v);
        println!("{id}: outer {o:.3} m against {outer} m, inner {i:.3} m against {inner:?}");
        if (o - outer).abs() > 0.09 || inner.is_some_and(|inner| (i - inner).abs() > 0.12) {
            failures.push(format!("{id}: {o:.3} and {i:.3} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The library takes the angle in whole degrees, the smaller of the two the
/// manual prints: each vehicle runs on the circle of its plate or up to 22 cm
/// outside it, never inside (but for the 1 cm of the reading).
#[test]
fn each_vehicle_runs_on_the_circle_of_its_plate_or_outside_it() {
    let mut failures = Vec::new();
    for (id, _, outer, _) in PLATES {
        let (o, _) = circles(&vehicle(id));
        println!("{id}: outer {o:.3} m against {outer} m");
        if !(-0.01..=0.22).contains(&(o - outer)) {
            failures.push(format!("{id}: {o:.3} m, not {outer} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The plate of the 25 m bus prints 42 gon, which are 37,8°, and draws the circle
/// of 42°, which the library takes, an exception to the smaller angle: how far
/// outside the circle drawn the 37,8° would put its front corner, in metres. The
/// gap stays in sight here.
const OUTSIDE_WITH_THE_PRINTED_GON: f64 = 0.93;

/// The circle that the plate of the 25 m bus draws is not that of the angle it
/// prints.
#[test]
fn the_plate_of_the_25_m_bus_draws_the_circle_of_42_degrees() {
    let mut bus = vehicle("dk-vr-bus-biarticulado");
    let &(_, _, drawn, _) = PLATES.iter().find(|p| p.0 == bus.id).unwrap();
    assert!((bus.max_steer.to_degrees() - 42.0).abs() < 1e-3);
    let in_degrees = circles(&bus).0 - drawn;
    bus.max_steer = (42.0 * 0.9_f64).to_radians();
    let in_gon = circles(&bus).0 - drawn;
    println!("{in_degrees:.3} m outside with 42°, {in_gon:.3} m with 42 gon");
    assert!(
        (in_gon - OUTSIDE_WITH_THE_PRINTED_GON).abs() < 0.01,
        "{in_gon:.3} m"
    );
}

/// How far outside the inner circle of its plate the inner side of two vehicles
/// passes, in metres: with the angle in whole degrees, the library's, which is
/// smaller and governs, and with the one in gon, which the plates follow. That of
/// the 12 m truck asks for a little more than its 44 gon: 44,4, by its front corner,
/// drawn on 12,50 m. The gaps stay in sight here.
const INNER_CIRCLE_OUTSIDE: [(&str, f64, f64); 2] =
    [("dk-vr-camion", 0.29, 0.11), ("dk-vr-bus-13", 0.12, 0.02)];

/// The inner side of every other rigid vehicle runs on the circle of its plate, to
/// the 2 cm of the reading.
#[test]
fn only_two_inner_sides_pass_outside_the_circles_of_their_plates() {
    for (id, gon, _, printed) in PLATES {
        let Some(printed) = printed else { continue };
        let mut v = vehicle(id);
        let in_degrees = circles(&v).1 - printed;
        v.max_steer = (gon * 0.9_f64).to_radians();
        let in_gon = circles(&v).1 - printed;
        let told = format!("{id}: {in_degrees:.3} m outside, {in_gon:.3} m with the gon");
        println!("{told}");
        match INNER_CIRCLE_OUTSIDE.iter().find(|o| o.0 == id) {
            Some(&(_, degrees, gon)) => {
                assert!((in_degrees - degrees).abs() < 0.01, "{told}");
                assert!((in_gon - gon).abs() < 0.01, "{told}");
            }
            None => assert!(in_degrees.abs() < 0.02, "{told}"),
        }
    }
}

/// The special transport takes its axles from its plate, which dimensions them to
/// the centre of each group. The plan of the manual carries the same 4,8 and 13,4 m
/// to the last axle of each one, and by it the two centres would stand farther ahead.
/// How much less the tail of its semi-trailer swings out in a turn of 90° at full
/// lock than with the axles of that plan, in metres. The gap stays in sight here.
const TAIL_SWINGS_LESS: f64 = 0.32;

/// A turn of 90° of `v` at full lock between two straight lines: how far the tail of
/// its last unit swings out past the line of its side, and how wide it sweeps where
/// the turn ends, on the line across it through its centre, in metres.
fn right_angle(v: &Vehicle) -> (f64, f64) {
    let (radius, approach) = (v.min_front_axle_radius(), 30.0);
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc {
                radius,
                sweep: FRAC_PI_2,
            },
            Segment::Straight { length: 40.0 },
        ],
    };
    let frames = simulate(v, &path, 0.02);
    let last = v.units.len() - 1;
    let (tail, half) = (v.units[last].rear_overhang, v.units[last].width / 2.0);
    let swing = frames
        .iter()
        .map(|f| -f.units[last].world_point(-tail, -half).1 - half)
        .fold(0.0, f64::max);
    let outlines: Vec<_> = frames
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .map(|(unit, pose)| unit_outline(unit, pose))
        .collect();
    let (least, most) = sides_at(&outlines, radius);
    (swing, most - least)
}

/// With the axles of its plate, the special transport sweeps wider than with those
/// of the manual's plan, and its tail swings out less.
#[test]
fn the_special_transport_swings_its_tail_out_less_than_on_the_plan() {
    let ours = vehicle("dk-vr-transporte-especial");
    let mut plan = ours.clone();
    // The plan puts the last axle of each group where the plate puts its centre, and
    // the king pin stays where it is.
    let design = DESIGNS.iter().find(|d| d.id == ours.id).unwrap();
    let &[_, first, second, _, middle, last] = design.axles else {
        panic!("{:?}", design.axles);
    };
    let (pair, three) = ((second - first) / 2.0, last - middle);
    let tractor = &mut plan.units[0];
    tractor.rear_axle.position -= pair;
    tractor.rear_overhang += pair;
    tractor.hitch_from_rear_axle = tractor.hitch_from_rear_axle.map(|behind| behind + pair);
    let trailer = &mut plan.units[1];
    trailer.rear_axle.position -= three;
    trailer.rear_overhang += three;
    trailer.towed_from_hitch = trailer.towed_from_hitch.map(|towed| towed - three);
    let [(here, wide), (there, narrow)] = [&ours, &plan].map(right_angle);
    println!("tail {here:.3} m, and {there:.3} m by the plan; {wide:.3} and {narrow:.3} m wide");
    assert!((here - 0.07).abs() < 0.01, "{here:.3} m");
    assert!(
        (there - here - TAIL_SWINGS_LESS).abs() < 0.01,
        "{here:.3} and {there:.3} m"
    );
    assert!(wide > narrow, "{wide:.3} and {narrow:.3} m wide");
}

/// How far the body of `v` passes outside the line of its entry straight, in
/// a 200 gon turn with its front wheels at full lock from the start: its first
/// unit turns about one centre, on the line of its rear axle.
fn swing_out(v: &Vehicle) -> f64 {
    let at = Pose {
        x: 0.0,
        y: 0.0,
        heading: 0.0,
    };
    let l = v.wheelbase();
    let rear = 1.0001 * l / v.max_steer.tan();
    // Where the centre of the front axle is when the unit has turned 2,8 rad.
    let (sin, cos) = 2.8_f64.sin_cos();
    let click = Click {
        x: -l + l * cos + rear * sin,
        y: rear + l * sin - rear * cos,
    };
    let Solved::Segments(segments) = stop_and_steer(v, at, 0.0, click, None) else {
        panic!("{}: the turn at full lock is refused", v.id);
    };
    let path = Path {
        start: at,
        segments,
    };
    let lowest = simulate(v, &path, 0.02)
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .flat_map(|(unit, pose)| unit_outline(unit, pose))
        .map(|p| p.1)
        .fold(f64::INFINITY, f64::min);
    -lowest - v.units[0].width / 2.0
}

/// The last axle of the 25 m bus steers with the articulation before it: on
/// its plate its tail passes 1,38 m outside the entry straight. With that axle
/// fixed it would pass under 0,20 m outside.
#[test]
fn the_tail_of_the_25_m_bus_swings_out_as_on_its_plate() {
    let mut bus = vehicle("dk-vr-bus-biarticulado");
    assert_eq!(
        bus.units[2].rear_steering,
        Some(RearSteering::ByArticulation { ratio: 0.92 })
    );
    let steered = swing_out(&bus);
    assert!((steered - 1.38).abs() < 0.03, "{steered}");
    bus.units[2].rear_steering = None;
    let fixed = swing_out(&bus);
    assert!((0.10..0.20).contains(&fixed), "{fixed}");
}

/// The dashed line that the plate of the tractor-semitrailer draws for its
/// outer front wheel in the 100 gon turn («Sporareal»): the metres along it
/// from where that wheel stands at rest, and its direction there, in degrees
/// from that of the vehicle at rest, linear between them. Fitted to the line
/// within 3 cm, and turned to the left, as the engine's positive turns.
const WHEEL_LINE: [(f64, f64); 12] = [
    (0.0, 0.0),
    (1.0, 12.0),
    (2.0, 19.9),
    (3.0, 33.5),
    (4.0, 45.5),
    (5.0, 57.9),
    (6.0, 66.4),
    (7.0, 74.7),
    (8.0, 83.2),
    (10.0, 87.8),
    (12.0, 88.7),
    (15.0, 90.0),
];

/// The two sides of the area that plate draws swept («Arealbehov») on the
/// exit of the same turn: (metres to the left of the centre line of the
/// vehicle at rest, outer side, inner side), the sides in metres ahead of its
/// front.
const SWEPT_ON_THE_EXIT: [(f64, f64, f64); 6] = [
    (10.0, 4.51, -1.10),
    (14.0, 4.56, -0.12),
    (18.0, 4.50, 0.49),
    (22.0, 4.39, 0.88),
    (26.0, 4.30, 1.13),
    (30.0, 4.24, 1.28),
];

/// The least and the greatest x of the sides of `outlines` on the line of that `y`.
fn sides_at(outlines: &[Vec<(f64, f64)>], y: f64) -> (f64, f64) {
    let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
    for outline in outlines {
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            if (a.1 - y) * (b.1 - y) < 0.0 {
                let x = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
                (least, most) = (least.min(x), most.max(x));
            }
        }
    }
    (least, most)
}

/// With its outer front wheel on the line of its plate, the
/// tractor-semitrailer sweeps what the plate draws, to 5 cm: on the outer
/// side of the exit, the front of the semi-trailer, which the plan of the
/// plate puts 1,50 m ahead of the king pin (the side view of the manual, 1,20
/// m, would leave it 13 cm short); on the inner one, its side.
#[test]
fn the_semi_trailer_sweeps_what_its_plate_draws() {
    let v = vehicle("dk-vr-semirremolque");
    let direction = |s: f64| {
        let next = WHEEL_LINE.partition_point(|p| p.0 <= s);
        let (from, a) = WHEEL_LINE[next - 1];
        let degrees = WHEEL_LINE
            .get(next)
            .map_or(a, |&(to, b)| a + (b - a) * (s - from) / (to - from));
        degrees.to_radians()
    };
    // At rest the front of the tractor stands on the origin, along x: its
    // front axle, 1,4 m behind, and the wheels, drawn to 1,25 m from the
    // centre line.
    let path = outer_wheel_path(&v, 1.25, (-1.4, -1.25), direction, 60.0);
    let outlines: Vec<_> = simulate(&v, &path, 0.02)
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .map(|(unit, pose)| unit_outline(unit, pose))
        .collect();
    let mut failures = Vec::new();
    for (y, outer, inner) in SWEPT_ON_THE_EXIT {
        let (least, most) = sides_at(&outlines, y);
        println!("{y} m: outer {most:.3} against {outer}, inner {least:.3} against {inner}");
        if (most - outer).abs() > 0.05 || (least - inner).abs() > 0.05 {
            failures.push(format!("{y} m: {most:.3} and {least:.3} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
