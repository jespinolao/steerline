//! Japan's four design vehicles (設計車両) against their ordinance: the
//! dimensions of the table of art. 4, paragraph 2, of the 道路構造令
//! (昭和45年政令第320号), and its heights, with the larger one of the
//! semi-trailer (4,1 m on the 重要物流道路). The ordinance gives one 軸距 per
//! vehicle, so each unit has a single rear axle; the semi-trailer's king pin
//! is over the tractor's rear axle (a declared assumption). Their turning
//! radius, at the centre of the outer front tyre, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_keeps_its_table, assert_king_pins_over_the_rear_axle, assert_side_view_axles, Design,
};

/// The table of art. 4, paragraph 2: 前端オーバハング, then 軸距 (前軸距 and
/// 後軸距 in the semi-trailer), from the front.
const DESIGNS: [Design; 4] = [
    Design {
        id: "jp-kozorei-turismo",
        row: "小型自動車",
        length: 4.70,
        widths: &[1.70],
        heights: &[2.0],
        axles: &[0.80, 3.50],
        hitches: &[],
    },
    Design {
        id: "jp-kozorei-vehiculo-pequeno",
        row: "小型自動車等",
        length: 6.00,
        widths: &[2.00],
        heights: &[2.8],
        axles: &[1.00, 4.70],
        hitches: &[],
    },
    Design {
        id: "jp-kozorei-camion",
        row: "普通自動車",
        length: 12.00,
        widths: &[2.50],
        heights: &[3.8],
        axles: &[1.50, 8.00],
        hitches: &[],
    },
    Design {
        id: "jp-kozorei-semirremolque",
        row: "セミトレーラ連結車",
        length: 16.50,
        widths: &[2.50, 2.50],
        heights: &[4.1, 4.1],
        axles: &[1.30, 5.30, 14.30],
        hitches: &[5.30],
    },
];

/// Their names end with the ordinance's name in Latin script, «Kozorei»,
/// as the stamp draws it.
#[test]
fn the_design_vehicles_keep_the_lengths_widths_and_heights_of_article_4() {
    assert_keeps_its_table(&DESIGNS, " (Kozorei)");
}

/// The axles of the side view, from the front, are those of the table: the
/// ordinance gives no group of axles.
#[test]
fn the_side_views_draw_the_axles_of_the_table() {
    assert_side_view_axles(&DESIGNS);
}

/// The king pin sits over the tractor's rear axle, 1,3 + 4 m from the
/// front: there 前軸距 and the tractor's wheelbase are the same 4 m, and
/// 後軸距 runs 9 m from it to the trailer's axle.
#[test]
fn the_king_pin_is_over_the_tractors_rear_axle() {
    assert_king_pins_over_the_rear_axle(&DESIGNS, 9.0);
}
