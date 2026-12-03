//! China's three design vehicles against their standard: the dimensions of
//! table 2.1.3 «设计车辆外廓尺寸» of the 公路路线设计规范 (JTG D20-2017),
//! which table 3.3.1 of the 城市道路工程设计规范 (CJJ 37-2012) repeats, the
//! articulation of figure 10-8, and the minimum turns of its figures 10-5,
//! 10-6 and 10-8. Their Rc, at the centre of the steering axle, and their
//! Rmax, a clearance, are checked in tests/published_radius.rs.

mod common;

use std::f64::consts::PI;

use common::design::{assert_keeps_its_table, assert_side_view_axles, Design};
use common::vehicle;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::sweep;

/// Table 2.1.3: 前悬, then 轴距 (5,8 + 6,7 in the articulated bus, from the
/// front axle to the middle one and from it to the rear one). The bus is
/// 2,55 m wide, the width of figure 10-8, the larger of the two.
const DESIGNS: [Design; 3] = [
    Design {
        id: "cn-jtg-d20-turismo",
        row: "小客车",
        length: 6.00,
        widths: &[1.80],
        heights: &[2.0],
        axles: &[0.80, 4.60],
        hitches: &[],
    },
    Design {
        id: "cn-jtg-d20-camion",
        row: "载重汽车",
        length: 12.00,
        widths: &[2.50],
        heights: &[4.0],
        axles: &[1.50, 8.00],
        hitches: &[],
    },
    Design {
        id: "cn-jtg-d20-bus-articulado",
        row: "铰接客车",
        length: 18.00,
        widths: &[2.55, 2.55],
        heights: &[4.0, 4.0],
        axles: &[1.70, 7.50, 14.20],
        hitches: &[],
    },
];

/// Their names end with the standard's code, «JTG D20», as the stamp draws
/// it.
#[test]
fn the_design_vehicles_keep_the_dimensions_of_table_2_1_3() {
    assert_keeps_its_table(&DESIGNS, " (JTG D20)");
}

/// The axles of the side view, from the front.
#[test]
fn the_side_views_draw_the_axles_of_table_2_1_3() {
    assert_side_view_axles(&DESIGNS);
}

/// Figure 10-8 splits the bus's second 轴距, 6,7 m, at the articulation:
/// 1,9 m behind the middle axle and 4,8 m ahead of the rear one. Its turning
/// sketch, to scale, ends the front body at the articulation.
#[test]
fn the_articulation_is_where_figure_10_8_puts_it() {
    let v = vehicle("cn-jtg-d20-bus-articulado");
    let (front, rear) = (&v.units[0], &v.units[1]);
    assert_eq!(front.hitch_from_rear_axle, Some(1.9));
    assert_eq!(rear.towed_from_hitch, Some(4.8));
    assert_eq!(front.rear_overhang, 1.9);
    assert!(rear.front_overhang < 0.0);
}

/// Each figure's minimum turn (id, Rw, Rn, «车最大转向角» in degrees).
const FIGURES: [(&str, f64, f64, f64); 3] = [
    ("cn-jtg-d20-turismo", 8.07, 5.33, 31.4),
    ("cn-jtg-d20-camion", 13.59, 9.32, 31.6),
    ("cn-jtg-d20-bus-articulado", 10.52, 4.80, 38.3),
];

/// Settled at full lock, each vehicle turns as its figure: the outer edge of
/// the outer front wheel passes on Rw (车外轮转弯半径), or at most 1 mm
/// outside it; the innermost trace of the wheels on the inside of the turn
/// passes on Rn (车内轮转弯半径) or inside it, so the inner side sweeps on or
/// inside the figure's; and its angle is the figure's «车最大转向角», rounded
/// to the tenth of a degree.
#[test]
fn each_vehicle_turns_as_its_figure() {
    for (id, rw, rn, angle) in FIGURES {
        let v = vehicle(id);
        assert!(
            ((v.max_steer.to_degrees() * 10.0).round() / 10.0 - angle).abs() < 1e-9,
            "{id}: {}°",
            v.max_steer.to_degrees()
        );
        let radius = v.min_front_axle_radius();
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius,
                sweep: 3.0 * 2.0 * PI,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        let sw = sweep(&v, &frames, 5.0);
        let from = frames
            .iter()
            .position(|f| f.s > 2.0 * 2.0 * PI * radius)
            .expect("path long enough");
        let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
        // Turning left, the right front wheel is the outer one; each trace
        // follows the outer flank of its tyre, so the left ones follow the
        // side towards the centre.
        let outer = sw.wheels[1][from..]
            .iter()
            .map(from_centre)
            .fold(0.0, f64::max);
        assert!(
            (rw..=rw + 0.001).contains(&outer),
            "{id}: the outer front wheel passes at {outer:.4} m; Rw is {rw} m"
        );
        let inner = sw
            .wheels
            .iter()
            .step_by(2)
            .flat_map(|trace| trace[from..].iter().map(from_centre))
            .fold(f64::INFINITY, f64::min);
        assert!(
            inner <= rn,
            "{id}: the inner wheels pass at {inner:.4} m, outside Rn = {rn} m"
        );
    }
}
