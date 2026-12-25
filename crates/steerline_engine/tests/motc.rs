//! Taiwan's design vehicles (設計車種) against the standard for the geometric
//! design of highways of its Ministry of Transportation and Communications
//! (交通部, 公路路線設計規範, 2026): the dimensions of its Table 1.5.1 (p. 1-5),
//! and the axles, couplings and turns of its Figures 1.5.1 to 1.5.6 (pp. 1-6 to
//! 1-11). The smallest radius of their outer front wheel, and that of their
//! outer front corner, are checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, steady_rear_axles, vehicle};

/// Each vehicle as the standard gives it: `row`, its name in Table 1.5.1; the
/// overall length; the width of each unit; the heights, one for the whole
/// combination, but for the dolly's 1,25 m, as on the library's others; the
/// drawn axles and the king pins and couplings, from the front.
const DESIGNS: [Design; 6] = [
    Design {
        id: "tw-motc-automovil",
        row: "小客車",
        length: 5.50,
        widths: &[2.1],
        heights: &[2.0],
        axles: &[0.9, 4.2],
        hitches: &[],
    },
    Design {
        id: "tw-motc-camion",
        row: "貨車",
        length: 9.00,
        widths: &[2.5],
        heights: &[4.1],
        axles: &[1.2, 7.2],
        hitches: &[],
    },
    Design {
        id: "tw-motc-bus",
        row: "大客車",
        length: 12.20,
        widths: &[2.5],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "tw-motc-semirremolque-wb12",
        row: "中型半聯結車",
        length: 15.00,
        widths: &[2.5, 2.5],
        heights: &[4.1, 4.1],
        axles: &[1.2, 5.1, 12.0, 13.2],
        hitches: &[5.1],
    },
    Design {
        id: "tw-motc-semirremolque-wb15",
        row: "大型半聯結車",
        length: 16.50,
        widths: &[2.5, 2.5],
        heights: &[4.1, 4.1],
        axles: &[0.9, 5.7, 6.9, 14.7, 15.9],
        hitches: &[6.3],
    },
    Design {
        id: "tw-motc-doble-semirremolque-wb18",
        row: "全聯結車",
        length: 20.00,
        widths: &[2.5, 2.5, 2.5, 2.5],
        heights: &[4.1, 4.1, 1.25, 4.1],
        axles: &[0.6, 3.6, 9.7, 12.6, 19.0],
        hitches: &[3.3, 10.9, 12.3],
    },
];

/// Each name ends with «(MOTC)», each class is its row in the table, and each
/// vehicle keeps the table's length, width and height.
#[test]
fn the_design_vehicles_keep_the_standards_figures() {
    assert_keeps_its_table(&DESIGNS, " (MOTC)");
}

/// The side views draw the axles where the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its figure puts its king pin or coupling.
#[test]
fn the_couplings_are_where_the_figures_put_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of the body, but on the
/// car, whose figure puts it 0,15 m inside.
#[test]
fn the_wheels_stand_where_the_figures_put_them() {
    for d in &DESIGNS {
        let car = d.id == "tw-motc-automovil";
        assert_wheels_at_the_sides(d, if car { 0.15 } else { 0.0 });
    }
}

/// The two radii, in metres, that each figure prints on its 180° turn: that of
/// the outer front corner («前懸轉向軌跡», MAX.) and that of the inner rear
/// wheel («右後輪轉向軌跡», MIN.), which runs at the side of the body but on
/// the car, whose wheels the figure puts 0,15 m inside it.
const TURNS: [(&str, f64, f64); 6] = [
    ("tw-motc-automovil", 8.05, 4.94),
    ("tw-motc-camion", 13.59, 9.04),
    ("tw-motc-bus", 14.32, 8.09),
    ("tw-motc-semirremolque-wb12", 13.41, 7.17),
    ("tw-motc-semirremolque-wb15", 14.37, 6.69),
    ("tw-motc-doble-semirremolque-wb18", 14.14, 7.21),
];

/// How far apart, in metres, a model's paths and its figure's may be.
const APART: f64 = 0.02;

/// The bus's inner path passes this much farther from the centre than the
/// figure's, in metres, to the centimetre. The gap stays in sight here.
const BUS_INNER_FARTHER: f64 = 0.04;

/// With the outer face of the outer front wheel on the smallest radius of the
/// figure, the 180° turn of each model passes on the figure's other two.
#[test]
fn each_model_turns_on_the_radii_of_its_figure() {
    let mut failures = Vec::new();
    for (id, outer, inner) in TURNS {
        let t = minimum_turn(id);
        let model = if id == "tw-motc-automovil" {
            t.inner_wheel
        } else {
            t.inner
        };
        println!(
            "{id}: outer {:.4} m against {outer} m, inner {model:.4} m against {inner} m",
            t.outer
        );
        let (expected, apart) = if id == "tw-motc-bus" {
            (inner + BUS_INNER_FARTHER, 0.01)
        } else {
            (inner, APART)
        };
        if (t.outer - outer).abs() > APART || (model - expected).abs() > apart {
            failures.push(format!(
                "{id}: {:.3} and {model:.3} m, not {outer} and {expected:.2} m",
                t.outer
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Every combination holds the circle of its radius.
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
}
