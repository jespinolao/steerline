//! Finland's design vehicles (mitoitusajoneuvot) against the Finnish
//! Transport Infrastructure Agency's guide of intersections (Väylävirasto,
//! Tasoliittymien suunnittelu, VO 6/2026): the dimensions, axles and
//! couplings of its Kuva 2 (p. 16), and the turns drawn to scale in its
//! Liite 18. Their turning radius, that of the centre of the front axle in
//! the driving modes B to D (Taulukko 2), is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design};
use common::{minimum_turn, steady_rear_axles, vehicle};

/// Each vehicle as the guide gives it: `row`, its name in Kuva 2; the overall
/// length; the width of each unit; the heights (4,40 m, but for the car's
/// 1,50 m, read on its drawing, and the drawbar units' 1,25 m, as on the
/// library's other dollies); the drawn axles from the front, where the
/// figure puts them, in groups it does not space, 1,37 m apart as in the
/// figure of the Kam; and the king pins and couplings from the front.
const DESIGNS: [Design; 6] = [
    Design {
        id: "fi-vayla-automovil",
        row: "Henkilöauto (Ha)",
        length: 5.00,
        widths: &[1.8],
        heights: &[1.5],
        axles: &[0.8, 3.7],
        hitches: &[],
    },
    Design {
        id: "fi-vayla-camion",
        row: "Kuorma-auto (Ka)",
        length: 8.00,
        widths: &[2.6],
        heights: &[4.4],
        axles: &[1.5, 6.2],
        hitches: &[],
    },
    Design {
        id: "fi-vayla-bus",
        row: "Linja-auto (La)",
        length: 13.50,
        widths: &[2.55],
        heights: &[4.4],
        axles: &[2.7, 9.7],
        hitches: &[],
    },
    Design {
        id: "fi-vayla-tren-modular",
        row: "Moduulirekka (Kam)",
        length: 25.25,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.4, 1.25, 4.4],
        axles: &[1.4, 6.965, 8.335, 13.665, 15.035, 21.6, 23.4],
        hitches: &[10.9, 14.35],
    },
    Design {
        id: "fi-vayla-camion-remolque",
        row: "Perävaunullinen kuorma-auto (Kap)",
        length: 30.60,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.4, 1.25, 4.4],
        axles: &[1.46, 7.865, 9.235, 15.515, 16.885, 24.33, 25.7, 27.07],
        hitches: &[12.6, 16.2],
    },
    Design {
        id: "fi-vayla-semirremolque-remolque",
        row: "Perävaunullinen kuorma-auto (Kapp+p)",
        length: 34.50,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.4, 4.4, 1.25, 4.4],
        axles: &[
            1.4, 4.815, 6.185, 12.665, 14.035, 15.405, 17.165, 21.815, 23.185, 29.285, 30.655,
            32.025,
        ],
        hitches: &[4.97, 18.8, 22.5],
    },
];

/// Each name ends with «(Väylävirasto)», each class is its name in the guide,
/// and each vehicle keeps the guide's length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_guides_figures() {
    assert_keeps_its_table(&DESIGNS, " (Väylävirasto)");
}

/// The side views draw the axles where the figure puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_figure() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where the figure puts its king pin or coupling.
#[test]
fn the_couplings_are_where_the_figure_puts_them() {
    assert_couplings(&DESIGNS);
}

/// The guide's own turns, drawn at 1:200 in the driving mode B (vehicle, and
/// the width its 200 gon turn, 180°, sweeps, from the farthest point of the
/// outer path to the nearest of the inner one), in metres: Kuvat 12, 10, 8
/// and 6 of Liite 18, read to the decimetre with the 10 m bar each one
/// draws. The annex leaves out the two longest trains («ei HCT»).
const TEMPLATES: [(&str, f64); 4] = [
    ("fi-vayla-automovil", 2.7),
    ("fi-vayla-camion", 4.8),
    ("fi-vayla-bus", 6.9),
    ("fi-vayla-tren-modular", 9.7),
];

/// How far apart, in metres, a model's swept width and its template's may be:
/// on the narrow side, half the decimetre it is read to and the 0,05 m of the
/// line the template draws, a quarter of a millimetre on paper; on the wide
/// one, a little more, because the square corners of the car's model pass
/// outside its drawn path.
const NARROWER: f64 = 0.10;
const WIDER: f64 = 0.15;

/// At full lock, each model sweeps the turn its template draws.
#[test]
fn each_model_sweeps_the_turn_of_its_template() {
    let mut failures = Vec::new();
    for (id, width) in TEMPLATES {
        let t = minimum_turn(id);
        let swept = t.outer - t.inner;
        println!(
            "{id}: outer {:.3} m, inner {:.3} m, swept width {swept:.3} m against {width} m",
            t.outer, t.inner
        );
        if swept < width - NARROWER || swept > width + WIDER {
            failures.push(format!(
                "{id}: sweeps {swept:.3} m; its template, {width} m"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// None of the three trains can hold the circle of its radius: it is that of
/// a short turn, like an intersection's, and in a longer one the last units
/// would close in to the centre.
#[test]
fn the_trains_cannot_hold_the_circle_of_their_radius() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), v.units.len() > 1, "{}", d.id);
    }
}
