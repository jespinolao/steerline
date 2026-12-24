//! Ontario's design vehicles against the documents of its Ministry of
//! Transportation (MTO). Two are in force: the *MTO Design Supplement for TAC
//! Geometric Design Guide* (November 2026), with the lengths of the three
//! tractor-semitrailers (Exhibits 2A to 2C, pp. 2-8 and 2-9), and *Long
//! Combination Vehicles, Best Practices for Design* (September 2021), with the
//! long combination (Appendix A, p. A-1). The retired *Geometric Design
//! Standards for Ontario Highways* (revision 94-06, 1994) gives what they leave
//! out: the widths and the bus (Table E5-1, p. E5-4). Their turns are held to
//! the template of the long combination (Figure A-2, p. A-1) and to the loop
//! ramp whose lane it fits (3.3.1, p. 12), to the widths of the turning
//! roadways of the supplement (Exhibit 9O, p. 9-26) and to the three templates
//! of the retired manual (Figures E5-4 to E5-6, pp. E5-8 to E5-10); and the
//! smallest radii of the roads of the supplement (Appendix B), to the side
//! friction table of British Columbia's. The printed radius of the bus, the
//! WB-15, the WB-17.5 and the long combination is checked in
//! tests/published_radius.rs, and the lock-to-lock time of the last, in
//! tests/lock_to_lock.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{outer_wheel_path, steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The documents give no heights: the trucks take those of British Columbia's,
/// and the bus, that of the tallest single-deck coach of the makers' sheets
/// that were read (docs/alturas-vehiculos.md). The last axle of each group
/// stands where the total wheelbase puts it, but for the WB-17.5's, 0,10 m
/// behind its 17,5 m.
const DESIGNS: [Design; 5] = [
    Design {
        id: "ca-on-mto-bus",
        row: "Single Unit Inter-City Bus",
        length: 12.2,
        widths: &[2.6],
        heights: &[3.72],
        axles: &[1.8, 8.3, 9.9],
        hitches: &[],
    },
    Design {
        id: "ca-on-mto-semirremolque-wb15",
        row: "WB-15 Tractor-Semitrailer",
        length: 16.8,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.12],
        axles: &[1.0, 5.9, 7.1, 15.0, 16.2],
        hitches: &[6.5],
    },
    Design {
        id: "ca-on-mto-semirremolque-wb175",
        row: "WB-17.5 Tractor-Semitrailer",
        length: 19.5,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.12],
        axles: &[1.0, 5.9, 7.1, 17.4, 18.6],
        hitches: &[6.5],
    },
    Design {
        id: "ca-on-mto-semirremolque-wb205",
        row: "WB-20.5 Tractor-Semitrailer",
        length: 22.3,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.12],
        axles: &[1.0, 6.6, 7.8, 17.9, 19.7, 21.5],
        hitches: &[7.2],
    },
    Design {
        id: "ca-on-mto-doble-lcv",
        row: "LCV A-TRAIN",
        length: 40.0,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.1, 4.12, 1.25, 4.12],
        axles: &[
            0.91, 6.4535, 7.7665, 18.045, 19.41, 20.775, 24.0275, 25.3925, 35.845, 37.21, 38.575,
        ],
        hitches: &[6.91, 22.21, 24.71],
    },
];

/// Each name ends with «(MTO)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (MTO)");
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

const WB_15: &str = "ca-on-mto-semirremolque-wb15";
const WB_17_5: &str = "ca-on-mto-semirremolque-wb175";
const WB_20_5: &str = "ca-on-mto-semirremolque-wb205";
const LCV: &str = "ca-on-mto-doble-lcv";

/// The length of each unit, in metres, in the order of `DESIGNS`. The documents
/// print those of the bus, of the semi-trailers of 53 feet, 16,20 m, and of the
/// tractor of the long combination, 8,5 m; the figures of its first semi-trailer
/// add up to 1 cm more. Its dolly ends 5 cm behind the print, where the wheels of
/// the library do. The tails of the other three tractors and the fronts of the
/// semi-trailers of the WB-15 and the WB-17.5 are read to scale on the plans of
/// the retired manual (Figure E5-1).
const UNITS: [&[f64]; 5] = [
    &[12.2],
    &[8.03, 11.41],
    &[8.03, 14.11],
    &[8.73, 16.2],
    &[8.5, 16.21, 3.69, 16.2],
];

/// Each unit is as long as the documents print it or draw it.
#[test]
fn each_unit_keeps_its_length() {
    for (d, printed) in DESIGNS.iter().zip(UNITS) {
        let lengths: Vec<f64> = vehicle(d.id).units.iter().map(|u| u.length).collect();
        assert_eq!(lengths, printed, "{}", d.id);
    }
}

/// These two cannot hold the circle of their smallest radius: it is that of a
/// short turn, like an intersection's. The bus and the other two combinations hold
/// theirs.
#[test]
fn only_two_combinations_cannot_hold_their_circle() {
    let mut short_turns = Vec::new();
    for d in &DESIGNS {
        let v = vehicle(d.id);
        if steady_rear_axles(&v, v.min_rear_axle_radius()).is_none() {
            short_turns.push(d.id);
        }
    }
    assert_eq!(short_turns, [WB_20_5, LCV]);
}

/// A left turn of `degrees` from straight ahead, around (0, radius), with the
/// centre of the front axle of `v` on its smallest circle, and a straight exit.
fn turn(v: &Vehicle, degrees: f64) -> Vec<Frame> {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: degrees.to_radians(),
            },
            Segment::Straight { length: 60.0 },
        ],
    };
    simulate(v, &path, 0.01)
}

/// That turn with the outer face of the outer front wheel of `v` on `radius`
/// metres from its start, as the retired manual drives its templates (E.5.4, p.
/// E5-5).
fn turn_by_the_wheel(v: &Vehicle, radius: f64, degrees: f64) -> Vec<Frame> {
    let turned = degrees.to_radians();
    let path = outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (0.0, 0.0),
        |s| (s / radius).clamp(0.0, turned),
        radius * turned + 60.0,
    );
    simulate(v, &path, 0.01)
}

/// How near the centre of the turn of `frames`, (0, `radius`), the inner side of
/// the last unit of `v` passes, in metres: negative if it passes beyond it.
fn nearest(v: &Vehicle, frames: &[Frame], radius: f64) -> f64 {
    let unit = v.units.last().unwrap();
    let ends = -unit.rear_overhang..=unit.length - unit.rear_overhang;
    frames
        .iter()
        .filter_map(|f| {
            let pose = f.units.last().unwrap();
            // The centre of the turn, seen from the axle of the unit.
            let (dx, dy) = (-pose.axle.0, radius - pose.axle.1);
            let (sin, cos) = pose.heading.sin_cos();
            let (ahead, left) = (dx * cos + dy * sin, dy * cos - dx * sin);
            ends.contains(&ahead).then_some(left - unit.width / 2.0)
        })
        .fold(f64::INFINITY, f64::min)
}

/// That distance in the turn of `degrees` at full lock.
fn inner_side(v: &Vehicle, degrees: f64) -> f64 {
    nearest(v, &turn(v, degrees), v.min_front_axle_radius())
}

/// The radii of the outer face of the outer front wheel and of the outer front
/// corner of `v` at full lock, in metres.
fn front_radii(v: &Vehicle) -> (f64, f64) {
    let front = &v.units[0];
    let side = v.min_rear_axle_radius() + front.width / 2.0;
    (
        side.hypot(v.wheelbase()),
        side.hypot(front.rear_axle.position),
    )
}

/// The template of the long combination (Figure A-2) prints, in metres, the
/// radii of the outer front wheel and of the front corner, and how far past the
/// centre of its 90° turn the inner side of the last semi-trailer comes. The
/// 9,65 m of the centre of the front axle are checked in
/// tests/published_radius.rs.
const TEMPLATE: [f64; 3] = [10.68, 11.23, 1.51];

#[test]
fn the_long_combination_drives_its_template() {
    let v = vehicle(LCV);
    let (wheel, corner) = front_radii(&v);
    let past = -inner_side(&v, 90.0);
    println!("wheel {wheel:.3}, corner {corner:.3}, {past:.3} m past the centre");
    let [printed_wheel, printed_corner, printed_past] = TEMPLATE;
    assert!((wheel - printed_wheel).abs() < 0.005, "{wheel:.3} m");
    assert!((corner - printed_corner).abs() < 0.005, "{corner:.3} m");
    assert!((past - printed_past).abs() < 0.015, "{past:.3} m");
}

/// That template prints 70° as the most that a joint may bend, and the other
/// two figures of the guide, 90°: the smaller governs. Its 90° turn leaves the
/// joints at 43°, and at full lock one of them passes the 70° in a turn of
/// about 155°.
#[test]
fn the_long_combination_takes_the_smaller_articulation_of_its_guide() {
    let v = vehicle(LCV);
    let most = v
        .max_articulation
        .expect("the guide gives one")
        .to_degrees();
    assert!((69.999..=70.0).contains(&most), "{most}");
    let bent = |degrees: f64| {
        turn(&v, degrees)
            .iter()
            .flat_map(|f| &f.articulation)
            .fold(0.0_f64, |most, a| most.max(a.abs()))
            .to_degrees()
    };
    for (degrees, angle) in [(90.0, 43.0), (150.0, 68.3), (160.0, 72.2)] {
        let model = bent(degrees);
        assert!((model - angle).abs() < 0.1, "{degrees}°: {model:.2}°");
    }
    for d in DESIGNS.iter().filter(|d| d.id != LCV) {
        assert_eq!(vehicle(d.id).max_articulation, None, "{}", d.id);
    }
}

/// The guide prints one turn of the WB-20.5 twice (3.2.5, p. 10): 29,2° at the
/// wheels, which governs, and 12,7 m at the centre of the front axle, which
/// passes 9 mm outside them.
#[test]
fn the_wb_20_5_turns_on_the_centreline_radius_of_the_guide() {
    let outside = vehicle(WB_20_5).min_front_axle_radius() - 12.7;
    assert!((0.0..0.01).contains(&outside), "{outside:.4} m");
}

/// The angle that the retired manual would ask of the WB-20.5, in degrees, with the
/// 14 m that it gives its outer front wheel. It is smaller than the 29,2° of the
/// guide, which governs because it is in force. The gap stays in sight here.
const ON_THE_RETIRED_RADIUS: f64 = 28.85;

#[test]
fn the_retired_manual_would_turn_the_wb_20_5_less() {
    let v = vehicle(WB_20_5);
    let (l, half) = (v.wheelbase(), v.units[0].width / 2.0);
    let angle = (l / ((14.0 * 14.0 - l * l).sqrt() - half)).atan();
    println!("{:.4}° on 14 m", angle.to_degrees());
    let apart = angle.to_degrees() - ON_THE_RETIRED_RADIUS;
    assert!(apart.abs() < 0.0075, "{:.4}°", angle.to_degrees());
    assert!(angle < v.max_steer);
}

/// Exhibit 9O of the supplement: the width of the pavement of a turning roadway of
/// one lane by the radius of its inner edge, in metres, for «Design Traffic
/// Condition C», that of the WB-15 and the WB-17.5 («Case I»). It is the width that
/// the offtracking of their wheels asks for (p. 9-25).
const TURNING_ROADWAYS: [(f64, f64); 12] = [
    (15.0, 7.0),
    (20.0, 7.0),
    (25.0, 5.75),
    (30.0, 5.5),
    (40.0, 5.25),
    (45.0, 5.0),
    (50.0, 5.0),
    (60.0, 4.75),
    (80.0, 4.75),
    (100.0, 4.75),
    (125.0, 4.75),
    (150.0, 4.5),
];

/// The tightest fit, in metres: what the wheels of the WB-17.5 leave free of the
/// 7,00 m of the roadway of 15 m. Its front corner, which that width does not
/// count, runs 0,27 m farther out than the wheel.
const TIGHTEST_FIT: f64 = 0.05;

/// The pavement that the wheels of `v` take in a full circle with the inner side of
/// its last unit on `edge`, in metres.
fn pavement_in_a_circle(v: &Vehicle, edge: f64) -> f64 {
    let half = v.units[0].width / 2.0;
    // From the rear axle of the last unit to that of the tractor.
    let rear = v.units.windows(2).rev().fold(edge + half, |rear, pair| {
        let hitch = rear.hypot(pair[1].towed_from_hitch.unwrap());
        let from_the_axle = pair[0].hitch_from_rear_axle.unwrap();
        (hitch * hitch - from_the_axle * from_the_axle).sqrt()
    });
    (rear + half).hypot(v.wheelbase()) - edge
}

/// With the inner wheels on its inner edge, those of both vehicles fit every
/// roadway, even in a full circle.
#[test]
fn the_wheels_of_the_two_vehicles_fit_the_turning_roadways() {
    let mut least = f64::INFINITY;
    for id in [WB_15, WB_17_5] {
        let v = vehicle(id);
        for (edge, width) in TURNING_ROADWAYS {
            let room = width - pavement_in_a_circle(&v, edge);
            println!("{id}: {room:.3} m of {width} m free on {edge} m");
            assert!(room > 0.0, "{id}, {edge} m: {room:.3} m");
            least = least.min(room);
        }
    }
    assert!((least - TIGHTEST_FIT).abs() < 0.005, "{least:.3} m");
}

/// The guide says that the long combination stays within the lane of 4,75 m of a
/// loop ramp with a radius of more than 80 m (3.3.1, p. 12), in metres.
const LOOP_RAMP: (f64, f64) = (80.0, 4.75);

/// With its inner wheels on the edge of that ramp, those of the model take 4,72 m
/// of the lane; on a radius 2 m smaller, they no longer fit.
#[test]
fn the_long_combination_stays_in_the_lane_of_the_loop_ramp() {
    let v = vehicle(LCV);
    let (edge, lane) = LOOP_RAMP;
    let taken = pavement_in_a_circle(&v, edge);
    println!("{taken:.3} m of {lane} m");
    assert!((taken - 4.72).abs() < 0.005, "{taken:.3} m");
    assert!(taken < lane && lane < pavement_in_a_circle(&v, edge - 2.0));
}

/// The turns read on the templates of the retired manual, in degrees.
const DEGREES: [f64; 3] = [90.0, 135.0, 180.0];

/// How near the centre of the turn the inner line of each template passes
/// («Turning Condition (a)»), in metres, in the turns of `DEGREES`. The manual
/// does not print these figures: they are read to scale, within 0,1 m, with the
/// centre and the scale that put the twelve straight outer lines of each
/// template at its 14 m.
const TEMPLATES: [(&str, [f64; 3]); 3] = [
    (WB_15, [7.3, 6.5, 6.1]),
    (WB_17_5, [6.2, 4.7, 3.6]),
    (WB_20_5, [5.3, 3.6, 2.2]),
];

/// How much farther out the inner side of each model passes, in metres. The
/// dimensions, the radii and the angle that the documents print govern, not these
/// lines. Little of it is the way of driving (`NEARER_BY_THE_WHEEL`), and the rest
/// has no known cause: the manual says that its templates were first made by hand,
/// from field tests (p. E5-5).
const OUTSIDE_THE_TEMPLATES: [[f64; 3]; 3] =
    [[0.43, 0.42, 0.36], [0.33, 0.45, 0.56], [0.36, 0.28, 0.26]];

/// How much nearer the centre that side passes, in metres, with the outer front
/// wheel on the 14 m of the templates from the start of the turn, and not the
/// centre of the axle on its own circle: up to 0,08 m on the first two. The WB-20.5,
/// whose 29,2° turn tighter than its template, passes farther out instead.
const NEARER_BY_THE_WHEEL: [[f64; 3]; 3] = [
    [0.065, 0.042, 0.026],
    [0.077, 0.059, 0.045],
    [-0.06, -0.11, -0.165],
];

#[test]
fn the_inner_side_passes_outside_the_templates_of_the_retired_manual() {
    let gaps = OUTSIDE_THE_TEMPLATES.into_iter().zip(NEARER_BY_THE_WHEEL);
    for ((id, lines), (outside, nearer)) in TEMPLATES.into_iter().zip(gaps) {
        let v = vehicle(id);
        for (i, degrees) in DEGREES.into_iter().enumerate() {
            let inner = inner_side(&v, degrees);
            let by_the_wheel = nearest(&v, &turn_by_the_wheel(&v, 14.0, degrees), 14.0);
            println!(
                "{id}, {degrees}°: {inner:.3} and {by_the_wheel:.3} m against {} m",
                lines[i]
            );
            let gap = inner - lines[i] - outside[i];
            assert!(gap.abs() < 0.01, "{id}, {degrees}°: {inner:.3} m");
            let gap = inner - by_the_wheel - nearer[i];
            assert!(gap.abs() < 0.005, "{id}, {degrees}°: {by_the_wheel:.3} m");
        }
    }
}

/// Appendix B of the supplement (pp. B-4 and B-5): the smallest radius of a road,
/// in metres, by its design speed, in km/h, with a superelevation of 6 %.
const SMALLEST_RADII: [(f64, f64); 9] = [
    (50.0, 90.0),
    (60.0, 130.0),
    (70.0, 190.0),
    (80.0, 250.0),
    (90.0, 340.0),
    (100.0, 440.0),
    (110.0, 600.0),
    (120.0, 750.0),
    (130.0, 950.0),
];

/// The supplement prints no side friction, and the library has no table of Ontario.
/// Those radii come, to 7 m, out of British Columbia's, the one to choose there.
#[test]
fn the_smallest_radii_come_out_of_bc_moti_2019() {
    for (speed, radius) in SMALLEST_RADII {
        let (f, beyond_the_table) = table_friction(Standard::CaBcMoti2019, speed);
        assert!(!beyond_the_table, "{speed} km/h");
        let model = speed * speed / (127.0 * (0.06 + f));
        assert!((model - radius).abs() < 7.0, "{speed} km/h: {model:.1} m");
    }
}
