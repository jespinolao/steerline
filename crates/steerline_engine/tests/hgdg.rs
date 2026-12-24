//! Alberta's design vehicles against the *Highway Geometric Design Guide* (HGDG)
//! of Alberta Infrastructure, chapter D, *At-Grade Intersections* (August 1999):
//! the dimensions of its Figures D-5a, D-5b and D-5f to D-5l (pp. D-40, D-41 and
//! D-48 to D-54), and the turns of its templates, vector drawings to scale. The
//! smallest turning radius of its Table D.5 (p. D-38), at the outer edge of the
//! outer front tyre, is checked in tests/published_radius.rs, and the telescoping
//! reach of the log haul truck, in tests/reach.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{outer_wheel_path, steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::side_friction::Standard;
use steerline_engine::side_view::straight_length;
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The guide gives neither the height of the car with its trailer nor those of
/// the two city buses, and prints 1,30 m for the car, that of a low sedan. The
/// tails of the tractors and the fronts of the trailers from the WB-12 to the
/// WB-23, the drawbar and the axles of the travel trailer, the groups of three
/// axles, the front bunk of the log haul truck and the axles of its tractor and
/// its jeep are read to scale on its figures. The other pairs that it does not
/// dimension are drawn 1,2 m apart, as those it does. Each file says where its
/// figure comes from.
const DESIGNS: [Design; 15] = [
    Design {
        id: "ca-ab-hgdg-automovil",
        row: "Passenger Car",
        length: 5.8,
        widths: &[2.1],
        heights: &[1.99],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "ca-ab-hgdg-automovil-casa-rodante",
        row: "Travel Trailer",
        length: 14.9,
        widths: &[2.1, 2.4],
        heights: &[1.99, 3.51],
        axles: &[0.9, 4.3, 11.05, 11.75],
        hitches: &[5.8],
    },
    Design {
        id: "ca-ab-hgdg-camion",
        row: "Single Unit Truck",
        length: 9.1,
        widths: &[2.6],
        heights: &[4.15],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "ca-ab-hgdg-bus-urbano",
        row: "City Bus",
        length: 12.1,
        widths: &[2.6],
        heights: &[3.38],
        axles: &[2.1, 9.4],
        hitches: &[],
    },
    Design {
        id: "ca-ab-hgdg-bus-articulado",
        row: "Articulated Bus",
        length: 18.4,
        widths: &[2.6, 2.6],
        heights: &[3.38, 3.38],
        axles: &[2.5, 7.6, 15.5],
        hitches: &[9.7],
    },
    Design {
        id: "ca-ab-hgdg-bus-interurbano",
        row: "Intercity Bus",
        length: 12.2,
        widths: &[2.6],
        heights: &[4.15],
        axles: &[1.8, 8.5, 9.7],
        hitches: &[],
    },
    Design {
        id: "ca-ab-hgdg-semirremolque-wb12",
        row: "Semi-Trailer Combination",
        length: 15.2,
        widths: &[2.6, 2.6],
        heights: &[4.15, 4.15],
        axles: &[1.2, 5.2, 12.2, 13.4],
        hitches: &[5.2],
    },
    Design {
        id: "ca-ab-hgdg-semirremolque-wb15",
        row: "Semi-Trailer Combination",
        length: 16.7,
        widths: &[2.6, 2.6],
        heights: &[4.15, 4.15],
        axles: &[0.9, 5.8, 7.0, 14.9, 16.1],
        hitches: &[6.4],
    },
    Design {
        id: "ca-ab-hgdg-semirremolque-wb17",
        row: "Semi-Trailer Combination",
        length: 19.5,
        widths: &[2.6, 2.6],
        heights: &[4.15, 4.15],
        axles: &[1.0, 5.9, 7.1, 17.4, 18.6],
        hitches: &[6.5],
    },
    Design {
        id: "ca-ab-hgdg-semirremolque-wb21",
        row: "Semi-Trailer Comb.",
        length: 25.0,
        widths: &[2.6, 2.6],
        heights: &[4.15, 4.15],
        axles: &[1.9, 7.5, 8.7, 19.35, 20.6, 21.85],
        hitches: &[8.1],
    },
    Design {
        id: "ca-ab-hgdg-bitren-wb23",
        row: "Double Trailer Comb.",
        length: 25.0,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.15, 4.15, 4.15],
        axles: &[0.7, 5.4, 6.6, 12.74, 14.0, 15.5, 22.9, 24.1],
        hitches: &[6.0, 15.5],
    },
    Design {
        id: "ca-ab-hgdg-doble-wb28",
        row: "Rocky Mountain Double",
        length: 31.0,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.15, 4.15, 1.25, 4.15],
        axles: &[0.7, 5.1, 6.3, 17.6, 18.8, 22.1, 29.0, 30.2],
        hitches: &[5.7, 20.0, 22.1],
    },
    Design {
        id: "ca-ab-hgdg-triple-wb33",
        row: "Triple Trailer Comb.",
        length: 35.0,
        widths: &[2.6, 2.6, 2.6, 2.6, 2.6, 2.6],
        heights: &[4.15, 4.15, 1.25, 4.15, 1.25, 4.15],
        axles: &[
            0.7, 6.2, 7.4, 12.7, 13.9, 16.9, 22.8, 24.0, 27.0, 32.9, 34.1,
        ],
        hitches: &[6.8, 14.8, 16.9, 24.9, 27.0],
    },
    Design {
        id: "ca-ab-hgdg-doble-wb36",
        row: "Turnpike Double",
        length: 38.0,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.15, 4.15, 1.25, 4.15],
        axles: &[0.7, 5.2, 6.4, 17.7, 18.9, 23.8, 35.7, 36.9],
        hitches: &[5.8, 20.1, 23.8],
    },
    Design {
        id: "ca-ab-hgdg-tracto-maderero",
        row: "Log Haul Truck",
        length: 30.5,
        widths: &[2.6, 2.6, 3.2, 2.6],
        heights: &[3.82, 1.76, 4.8, 1.61],
        axles: &[1.0, 6.53, 7.77, 13.43, 14.67, 20.1, 21.5],
        hitches: &[7.15, 10.32, 20.8],
    },
];

/// Each name ends with «(HGDG)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (HGDG)");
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

/// Each body, in metres, in the order of `DESIGNS`, as the guide dimensions it or
/// as its file derives it from the plans: how far it goes ahead of its front axle,
/// its king pin or its hitch, negative where it starts behind it, and its length.
/// The overall length hides the front of a box and the tail of a tractor.
const BODIES: [&[(f64, f64)]; 15] = [
    &[(0.9, 5.8)],                                      // automovil
    &[(0.9, 5.8), (-1.01, 8.09)],                       // automovil-casa-rodante
    &[(1.2, 9.1)],                                      // camion
    &[(2.1, 12.1)],                                     // bus-urbano
    &[(2.5, 9.2), (-0.5, 8.2)],                         // bus-articulado
    &[(1.8, 12.2)],                                     // bus-interurbano
    &[(1.2, 6.06), (0.88, 10.88)],                      // semirremolque-wb12
    &[(0.9, 7.88), (1.48, 11.78)],                      // semirremolque-wb15
    &[(1.0, 8.05), (1.52, 14.52)],                      // semirremolque-wb17
    &[(1.9, 9.75), (1.65, 18.55)],                      // semirremolque-wb21
    &[(0.7, 7.81), (1.46, 11.7), (0.74, 10.24)],        // bitren-wb23
    &[(0.7, 6.9), (1.9, 16.2), (0.0, 2.7), (0.6, 9.5)], // doble-wb28
    &[
        (0.7, 8.0),
        (0.6, 8.6),
        (0.0, 2.7),
        (0.6, 8.6),
        (0.0, 2.7),
        (0.6, 8.6),
    ], // triple-wb33
    &[(0.7, 7.0), (1.9, 16.2), (0.0, 4.3), (2.0, 16.2)], // doble-wb36
    &[(1.0, 8.85), (0.4, 9.2), (4.69, 24.87), (1.24, 2.94)], // tracto-maderero
];

/// Each body keeps its place on its axle or its hitch, and its length.
#[test]
fn each_body_keeps_its_place_and_its_length() {
    for (d, bodies) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        let kept: Vec<(f64, f64)> = units.iter().map(|u| (u.front_overhang, u.length)).collect();
        assert_eq!(kept, bodies, "{}", d.id);
    }
}

/// The turns that every template draws, in degrees.
const DEGREES: [f64; 6] = [30.0, 60.0, 90.0, 120.0, 150.0, 180.0];

/// The templates of Figures D-5f to D-5k (pp. D-48 to D-53) but the smallest of
/// the truck (`TRUCK_SMALLEST`), in metres: (id, the radius that each one labels,
/// that of the circle that its outer front corner draws, and how near the centre
/// its inner path comes in the turns of `DEGREES`). The last two are read on the
/// vector drawing, whose points go in steps of 0,08 m.
const TEMPLATES: [(&str, f64, f64, [f64; 6]); 33] = [
    ("automovil", 7.3, 7.84, [4.8, 4.56, 4.55, 4.47, 4.46, 4.46]),
    (
        "automovil-casa-rodante",
        7.3,
        7.78,
        [4.05, 3.28, 2.68, 2.23, 1.92, 1.61],
    ),
    (
        "camion",
        18.3,
        18.72,
        [15.03, 14.78, 14.7, 14.68, 14.65, 14.65],
    ),
    (
        "bus-urbano",
        12.2,
        13.55,
        [8.65, 8.13, 7.91, 7.54, 7.4, 7.36],
    ),
    (
        "bus-urbano",
        16.8,
        17.82,
        [13.34, 12.9, 12.74, 12.61, 12.6, 12.75],
    ),
    (
        "bus-articulado",
        12.2,
        13.41,
        [8.53, 7.95, 7.63, 7.2, 7.07, 6.96],
    ),
    (
        "bus-articulado",
        16.8,
        17.75,
        [13.21, 12.7, 12.55, 12.5, 12.48, 12.44],
    ),
    (
        "bus-interurbano",
        15.2,
        16.15,
        [11.66, 11.12, 10.95, 10.85, 10.82, 10.78],
    ),
    (
        "bus-interurbano",
        19.8,
        20.54,
        [16.34, 16.0, 15.87, 15.85, 15.81, 15.81],
    ),
    (
        "semirremolque-wb12",
        12.2,
        12.71,
        [8.26, 7.41, 6.78, 6.44, 6.22, 6.03],
    ),
    (
        "semirremolque-wb12",
        18.3,
        18.62,
        [14.47, 13.88, 13.61, 13.52, 13.47, 13.49],
    ),
    (
        "semirremolque-wb12",
        22.9,
        23.18,
        [19.23, 18.82, 18.68, 18.63, 18.63, 18.61],
    ),
    (
        "semirremolque-wb15",
        13.7,
        14.09,
        [9.43, 8.22, 7.4, 6.81, 6.41, 6.13],
    ),
    (
        "semirremolque-wb15",
        18.3,
        18.65,
        [14.1, 13.18, 12.66, 12.42, 12.3, 12.26],
    ),
    (
        "semirremolque-wb15",
        22.9,
        23.17,
        [18.86, 18.08, 17.8, 17.68, 17.62, 17.62],
    ),
    (
        "semirremolque-wb17",
        14.6,
        15.03,
        [9.91, 8.37, 7.26, 6.4, 5.69, 5.26],
    ),
    (
        "semirremolque-wb17",
        18.3,
        18.66,
        [13.7, 12.44, 11.59, 11.06, 10.72, 10.48],
    ),
    (
        "semirremolque-wb17",
        22.9,
        23.2,
        [18.46, 17.43, 16.92, 16.59, 16.41, 16.33],
    ),
    (
        "semirremolque-wb21",
        15.0,
        15.9,
        [10.14, 8.39, 7.03, 5.98, 5.19, 4.45],
    ),
    (
        "semirremolque-wb21",
        18.5,
        19.27,
        [13.7, 12.22, 11.22, 10.5, 10.02, 9.7],
    ),
    (
        "semirremolque-wb21",
        24.0,
        24.63,
        [19.28, 18.14, 17.5, 17.12, 16.95, 16.86],
    ),
    (
        "bitren-wb23",
        12.2,
        12.55,
        [7.66, 5.8, 4.51, 3.33, 2.35, 1.35],
    ),
    (
        "bitren-wb23",
        18.3,
        18.56,
        [13.82, 12.49, 11.69, 11.22, 10.96, 10.76],
    ),
    (
        "bitren-wb23",
        22.9,
        23.11,
        [18.44, 17.42, 16.96, 16.73, 16.62, 16.56],
    ),
    (
        "doble-wb28",
        16.0,
        16.27,
        [10.79, 8.78, 7.18, 5.87, 4.76, 3.75],
    ),
    (
        "doble-wb28",
        20.0,
        20.24,
        [14.86, 13.15, 11.91, 11.11, 10.51, 10.09],
    ),
    (
        "doble-wb28",
        25.0,
        25.24,
        [20.02, 18.59, 17.71, 17.32, 17.04, 16.92],
    ),
    (
        "triple-wb33",
        15.5,
        15.78,
        [10.8, 9.17, 8.02, 7.22, 6.55, 6.1],
    ),
    (
        "triple-wb33",
        20.0,
        20.29,
        [15.4, 14.11, 13.41, 12.89, 12.68, 12.57],
    ),
    (
        "triple-wb33",
        25.0,
        25.2,
        [20.51, 19.51, 19.0, 18.81, 18.71, 18.69],
    ),
    (
        "doble-wb36",
        18.5,
        18.76,
        [12.74, 10.18, 8.25, 6.5, 5.1, 3.93],
    ),
    (
        "doble-wb36",
        21.0,
        21.19,
        [15.25, 12.95, 11.24, 9.87, 8.87, 8.08],
    ),
    (
        "doble-wb36",
        25.0,
        25.17,
        [19.4, 17.32, 15.97, 15.06, 14.49, 14.11],
    ),
];

/// The most that the front corner of a model runs inside or outside the circle
/// of its templates, in metres: a step of the drawing. The widest gap is 9 cm
/// inside, on the 25 m template of the WB-28.
const CORNER_APART: f64 = 0.095;

/// The most that the inner side of a model stays outside the inner path of its
/// templates, in metres: 5 mm, in four turns of the 198, on the truck, the WB-12
/// and the WB-21.
const SHORT: f64 = 0.0075;

/// The most that each model sweeps inside the inner path of its templates, in
/// metres, on the safe side. On the two city buses it is the turn of 90° of the
/// smallest template, whose curve goes wider than those of the other five turns.
const MORE_INSIDE: [(&str, f64); 14] = [
    ("automovil", 0.13),
    ("automovil-casa-rodante", 0.23),
    ("camion", 0.06),
    ("bus-urbano", 0.35),
    ("bus-articulado", 0.32),
    ("bus-interurbano", 0.07),
    ("semirremolque-wb12", 0.18),
    ("semirremolque-wb15", 0.14),
    ("semirremolque-wb17", 0.19),
    ("semirremolque-wb21", 0.19),
    ("bitren-wb23", 0.3),
    ("doble-wb28", 0.1),
    ("triple-wb33", 0.2),
    ("doble-wb36", 0.28),
];

/// The models whose inner side does not reach the inner path of a template, and
/// how far outside it they stay in the turns of `DEGREES`, in metres.
///
/// - The truck: its smallest template labels the 12,8 m of Table D.5 and is
///   drawn on about 12,5 m (`TRUCK_DRAWN_ON`). The radius of the table governs.
/// - The log haul truck: its templates are not those of one vehicle, but «based
///   on a combination of the worst outswing and offtracking that would occur with
///   any of the typical Log Haul Truck - Trailer configurations used in Alberta»
///   (p. D-54). The swing of the tail is that of the vehicle they draw
///   (`the_log_haul_truck_swings_its_tail_as_on_its_templates`); the inner path,
///   that of another one, which tracks farther in.
const INNER_UNREACHED: [(&str, f64, [f64; 6]); 4] = [
    ("camion", 12.8, [0.3, 0.27, 0.24, 0.23, 0.25, 0.24]),
    (
        "tracto-maderero",
        15.0,
        [0.26, 0.89, 1.57, 2.25, 2.95, 3.58],
    ),
    (
        "tracto-maderero",
        25.0,
        [0.22, 0.81, 1.26, 1.61, 1.86, 1.96],
    ),
    ("tracto-maderero", 50.0, [0.15, 0.5, 0.6, 0.62, 0.62, 0.62]),
];

fn alberta(id: &str) -> Vehicle {
    vehicle(&format!("ca-ab-hgdg-{id}"))
}

/// The turn of a template as `v` drives it, to the left about (0, `radius`): the
/// outer face of its outer front wheel runs straight, then `degrees` round the
/// circle, and then straight again until the whole vehicle has left the turn.
/// The radii are those «described by the outer front wheel», as p. D-39 says of the
/// WB-15 and the WB-12, and the templates draw the side of every vehicle on them.
fn drive(v: &Vehicle, radius: f64, degrees: f64) -> Vec<Frame> {
    let axle = v.units[0].steer_axle.as_ref().expect("a steered axle");
    let to_the_face = (axle.track + axle.tyre_width) / 2.0;
    let turned = degrees.to_radians();
    let path = outer_wheel_path(
        v,
        to_the_face,
        (-1.0, 0.0),
        |s| ((s - 1.0) / radius).clamp(0.0, turned),
        1.0 + radius * turned + straight_length(v) + 5.0,
    );
    simulate(v, &path, 0.01)
}

/// How near the centre of the turn, (0, `radius`), any side of `v` passes.
fn nearest(v: &Vehicle, frames: &[Frame], radius: f64) -> f64 {
    let mut near = f64::INFINITY;
    for f in frames {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(unit, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                let (bx, by) = corners[(i + 1) % corners.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let along = (-ax * dx + (radius - ay) * dy) / (dx * dx + dy * dy);
                let t = along.clamp(0.0, 1.0);
                near = near.min((ax + t * dx).hypot(ay + t * dy - radius));
            }
        }
    }
    near
}

/// The largest distance from the centre of the turn to the outer front corner of
/// the unit `index` of `v`, until it leaves a turn of 180°.
fn front_corner(v: &Vehicle, frames: &[Frame], radius: f64, index: usize) -> f64 {
    let unit = &v.units[index];
    frames
        .iter()
        .map(|f| f.units[index].world_point(unit.rear_axle.position, -unit.width / 2.0))
        .filter(|p| p.0 > 0.0)
        .map(|(x, y)| x.hypot(y - radius))
        .fold(0.0, f64::max)
}

/// With its outer front wheel on the line of each template, every model puts its
/// front corner on the circle it draws and sweeps inside at least as much as its
/// inner path, in every radius and in the six turns.
#[test]
fn each_model_sweeps_the_bands_of_its_templates() {
    let mut inside = MORE_INSIDE.map(|(id, _)| (id, 0.0_f64));
    let mut failures = Vec::new();
    for (id, radius, corner, inner) in TEMPLATES {
        let v = alberta(id);
        let mut gaps = Vec::new();
        for (degrees, drawn) in DEGREES.into_iter().zip(inner) {
            let frames = drive(&v, radius, degrees);
            let gap = nearest(&v, &frames, radius) - drawn;
            gaps.push(format!("{gap:+.3}"));
            if gap > SHORT {
                failures.push(format!("{id}, {radius} m, {degrees}°: {gap:+.3} m"));
            }
            let most = inside.iter_mut().find(|m| m.0 == id).unwrap();
            most.1 = most.1.max(-gap);
            if degrees == 180.0 {
                let apart = front_corner(&v, &frames, radius, 0) - corner;
                gaps.push(format!("corner {apart:+.3}"));
                if apart.abs() > CORNER_APART {
                    failures.push(format!("{id}, {radius} m: corner {apart:+.3} m"));
                }
            }
        }
        println!("{id}, {radius} m: {}", gaps.join(" "));
    }
    for ((id, most), (_, told)) in inside.into_iter().zip(MORE_INSIDE) {
        println!("{id}: {most:.3} m inside at most");
        if (most - told).abs() > 0.0075 {
            failures.push(format!("{id}: {most:.3} m inside, not {told}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The smallest template of the truck, as in `TEMPLATES`: its corner and its
/// inner path.
const TRUCK_SMALLEST: (f64, [f64; 6]) = (13.19, [9.06, 8.69, 8.54, 8.47, 8.42, 8.42]);

/// The radius on which that template is drawn, in metres: its straight side goes
/// 12,50 m from the centre, and its corner runs on the circle of a wheel on
/// 12,57 m. It labels 12,80 m.
const TRUCK_DRAWN_ON: f64 = 12.54;

/// On that radius the model follows the template like the others, to 7 cm; on the
/// 12,8 m of Table D.5, which governs, it stays outside its inner path
/// (`INNER_UNREACHED`).
#[test]
fn the_smallest_template_of_the_truck_is_drawn_on_12_5_m() {
    let v = alberta("camion");
    let (corner, inner) = TRUCK_SMALLEST;
    let (_, printed, unreached) = INNER_UNREACHED[0];
    for ((degrees, drawn), told) in DEGREES.into_iter().zip(inner).zip(unreached) {
        let on = |radius: f64| nearest(&v, &drive(&v, radius, degrees), radius) - drawn;
        let (tight, wide) = (on(TRUCK_DRAWN_ON), on(printed));
        println!("{degrees}°: {tight:+.3} m, and {wide:+.3} m on {printed} m");
        assert!(tight.abs() < 0.07, "{degrees}°: {tight:+.3} m");
        assert!((wide - told).abs() < 0.0075, "{degrees}°: {wide:+.3} m");
    }
    let frames = drive(&v, TRUCK_DRAWN_ON, 180.0);
    let apart = front_corner(&v, &frames, TRUCK_DRAWN_ON, 0) - corner;
    assert!(apart.abs() < CORNER_APART, "corner {apart:+.3} m");
}

/// The templates of the log haul truck (Figure D-5l, p. D-54), in metres, read
/// like the others: the radius; how far the tail of the logs swings out from the
/// side they keep on the straight, in the turns of `DEGREES`, 0 where it is not
/// drawn; how near the centre the inner path comes; and, in the turn of 180°, the
/// largest radius of the outer path ahead.
const LOG_TEMPLATES: [(f64, [f64; 6], [f64; 6], f64); 3] = [
    (
        15.0,
        [1.77, 2.98, 3.47, 3.55, 3.55, 3.55],
        [10.03, 8.18, 6.67, 5.42, 4.34, 3.45],
        16.17,
    ),
    (
        25.0,
        [1.61, 2.1, 2.1, 2.1, 2.1, 2.1],
        [20.33, 19.05, 18.34, 17.9, 17.63, 17.52],
        26.25,
    ),
    (
        50.0,
        [0.0, 1.05, 1.05, 1.05, 1.05, 1.05],
        [45.87, 45.39, 45.28, 45.26, 45.26, 45.26],
        50.98,
    ),
];

/// The most that the tail of the model swings out more or less than on the
/// templates, in metres: 5 cm less, under a step of the drawing.
const TAIL_APART: f64 = 0.055;

/// How far inside the outer path of each template the front of the logs runs, in
/// metres. That path joins several configurations too.
const LOG_FRONT_INSIDE: [(f64, f64); 3] = [(15.0, 0.42), (25.0, 0.64), (50.0, 0.51)];

/// The logs, as the guide draws them on their two bunks, swing their tail out as
/// its templates do, in the three radii. Their inner path stays outside the drawn
/// one (`INNER_UNREACHED`), and their front, inside it (`LOG_FRONT_INSIDE`).
#[test]
fn the_log_haul_truck_swings_its_tail_as_on_its_templates() {
    let v = alberta("tracto-maderero");
    let logs = v.units.iter().position(|u| u.is_load()).unwrap();
    let load = &v.units[logs];
    // To the left, the outer side is the right one.
    let tail = |f: &Frame| f.units[logs].world_point(-load.rear_overhang, -load.width / 2.0);
    for (k, (radius, swings, inner, front)) in LOG_TEMPLATES.into_iter().enumerate() {
        let (_, on, unreached) = INNER_UNREACHED[k + 1];
        assert_eq!(on, radius);
        for (n, degrees) in DEGREES.into_iter().enumerate() {
            let frames = drive(&v, radius, degrees);
            let straight = tail(&frames[0]).1;
            let out = frames.iter().map(|f| straight - tail(f).1);
            let swing = out.fold(0.0, f64::max);
            let gap = nearest(&v, &frames, radius) - inner[n];
            let told = format!("{radius} m, {degrees}°: tail {swing:.3} m, inside {gap:+.3} m");
            println!("{told}");
            assert!(
                swings[n] == 0.0 || (swing - swings[n]).abs() < TAIL_APART,
                "{told}"
            );
            assert!((gap - unreached[n]).abs() < 0.0075, "{told}");
            if degrees == 180.0 {
                let ahead = |index| front_corner(&v, &frames, radius, index);
                let short = front - ahead(0).max(ahead(logs));
                println!("{radius} m: the front runs {short:.3} m inside");
                assert!(
                    (short - LOG_FRONT_INSIDE[k].1).abs() < 0.0075,
                    "{short:.3} m"
                );
            }
        }
    }
}

/// The most that `v` stays outside the inner path of the three templates of the
/// WB-28, in metres.
fn outside_its_templates(v: &Vehicle) -> f64 {
    let mut most = f64::NEG_INFINITY;
    for (_, radius, _, inner) in TEMPLATES.into_iter().filter(|t| t.0 == "doble-wb28") {
        for (degrees, drawn) in DEGREES.into_iter().zip(inner) {
            let gap = nearest(v, &drive(v, radius, degrees), radius) - drawn;
            most = most.max(gap);
        }
    }
    most
}

/// How far outside its templates the WB-28 stays with the 30,0 m of its plan of
/// 1995, and with the metre that Figure D-5b adds in 1999, without saying where,
/// in the wheelbase of the tractor, in metres.
const WB_28_OF_1995: f64 = 0.63;
const METRE_IN_THE_TRACTOR: f64 = 0.15;

/// What those templates, of 1995 too, draw at the start of their turns is not the
/// combination of the plan, but one of 30,0 m without a dolly: read to scale, in
/// metres, its second king pin goes this far behind the middle one of three axles,
/// and its last axles, this far behind that king pin and ahead of the tail. So the
/// templates do not say where the metre goes.
const DRAWN_ON_THE_TEMPLATES: (f64, f64, f64) = (1.7, 8.0, 2.1);

/// The guide does not say where the metre goes. In the last wheelbase, 7,5 m and
/// not 6,5, the model sweeps no less than its templates, like the combination that
/// they draw; the wheelbase of the first trailer, 12,5 m, is already the largest
/// that Figure D-5b allows.
#[test]
fn the_missing_metre_of_the_wb_28_goes_in_its_last_wheelbase() {
    let of_1999 = alberta("doble-wb28");
    let mut of_1995 = of_1999.clone();
    let last = of_1995.units.last_mut().unwrap();
    last.length -= 1.0;
    last.rear_axle.position -= 1.0;
    last.towed_from_hitch = Some(6.5);
    let mut long_tractor = of_1995.clone();
    long_tractor.units[0].length += 1.0;
    long_tractor.units[0].rear_axle.position += 1.0;
    let mut drawn = of_1995.clone();
    let (king_pin, wheelbase, tail) = DRAWN_ON_THE_TEMPLATES;
    drawn.units.remove(2);
    drawn.units[1].hitch_from_rear_axle = Some(king_pin);
    let last = &mut drawn.units[2];
    last.towed_from_hitch = Some(wheelbase);
    last.rear_axle.position = last.front_overhang + wheelbase;
    last.rear_overhang = tail;
    last.length = last.rear_axle.position + tail;
    assert!((straight_length(&of_1999) - 31.0).abs() < 1e-9);
    assert!((straight_length(&of_1995) - 30.0).abs() < 1e-9);
    assert!((straight_length(&long_tractor) - 31.0).abs() < 1e-9);
    assert!((straight_length(&drawn) - 30.0).abs() < 1e-9);
    let gaps = [&of_1999, &of_1995, &long_tractor, &drawn].map(outside_its_templates);
    println!("{gaps:.3?}");
    assert!(gaps[0] < 0.0, "{gaps:.3?}");
    assert!((gaps[1] - WB_28_OF_1995).abs() < 0.0075, "{gaps:.3?}");
    assert!(
        (gaps[2] - METRE_IN_THE_TRACTOR).abs() < 0.0075,
        "{gaps:.3?}"
    );
    assert!(gaps[3] < 0.0, "{gaps:.3?}");
}

/// The plan of the articulated bus rounds its end of 2,9 m, as if it were the
/// front, but draws the single wheels of a steered axle at that of 2,5 m, and the
/// circle of its front corner is that of a front of 2,5 m: with 2,9 m, it would run
/// 0,26 m outside it.
#[test]
fn the_articulated_bus_goes_with_its_end_of_2_5_m_ahead() {
    let mut v = alberta("bus-articulado");
    let (_, radius, corner, _) = TEMPLATES
        .into_iter()
        .find(|t| t.0 == "bus-articulado")
        .unwrap();
    assert_eq!(v.units[0].front_overhang, 2.5);
    let front = &mut v.units[0];
    for x in [
        &mut front.length,
        &mut front.front_overhang,
        &mut front.steer_axle.as_mut().unwrap().position,
        &mut front.rear_axle.position,
    ] {
        *x += 0.4;
    }
    let apart = front_corner(&v, &drive(&v, radius, 180.0), radius, 0) - corner;
    println!("{apart:+.3} m");
    assert!((apart - 0.26).abs() < 0.0075, "{apart:+.3} m");
}

/// These four cannot hold the circle of their smallest radius: it is that of a
/// short turn, like an intersection's. Every other vehicle holds its own; the log
/// haul truck, whose trailer follows a telescoping reach, is not asked.
#[test]
fn only_four_combinations_cannot_hold_their_circle() {
    let mut short_turns = Vec::new();
    for d in DESIGNS.iter().filter(|d| d.row != "Log Haul Truck") {
        let v = vehicle(d.id);
        if steady_rear_axles(&v, v.min_rear_axle_radius()).is_none() {
            short_turns.push(d.id.trim_start_matches("ca-ab-hgdg-"));
        }
    }
    let told = [
        "semirremolque-wb21",
        "bitren-wb23",
        "doble-wb28",
        "doble-wb36",
    ];
    assert_eq!(short_turns, told);
}

/// Chapter B (sheet of April 1995), Table B.3.3 (p. B-27): the side friction by
/// design speed, in km/h; and the smallest radii of Table B.3.6a (p. B-29), with a
/// superelevation of 6 %, in metres.
const SIDE_FRICTION: [(f64, f64, f64); 10] = [
    (40.0, 0.17, 55.0),
    (50.0, 0.16, 90.0),
    (60.0, 0.15, 130.0),
    (70.0, 0.15, 190.0),
    (80.0, 0.14, 250.0),
    (90.0, 0.13, 340.0),
    (100.0, 0.12, 440.0),
    (110.0, 0.10, 600.0),
    (120.0, 0.09, 750.0),
    (130.0, 0.08, 950.0),
];

/// The library has no table of Alberta: its guide prints, value by value, that of
/// British Columbia's supplement, and its smallest radii come out of it, to 7 m.
#[test]
fn the_side_friction_of_the_guide_is_that_of_bc_moti_2019() {
    let printed = SIDE_FRICTION.map(|(speed, f, _)| (speed, f));
    assert_eq!(Standard::CaBcMoti2019.table(), &printed);
    for (speed, f, radius) in SIDE_FRICTION {
        let model = speed * speed / (127.0 * (0.06 + f));
        assert!((model - radius).abs() < 7.0, "{speed} km/h: {model:.1} m");
    }
}
