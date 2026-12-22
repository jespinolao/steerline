//! Kenya's design vehicles against the *Road Design Manual* of its Ministry
//! of Roads and Transport (RDM, volume 1, part 3, 2025): the dimensions of its
//! Table 3.3 (p. 27) and of its Figures 3.5 to 3.7 (pp. 27 and 28), and the
//! three radii that Figure 3.6 prints for the bus. The minimum turning radius
//! of the table is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, vehicle};

/// Each vehicle as the manual gives it: `row`, its row in Table 3.3; the
/// overall length; the width of each unit; the heights, one for the whole
/// combination, but for the trailer's front axle, 1,25 m, as on the library's
/// other dollies, and for the 4x4, whose row prints that of a low car; the
/// drawn axles and the king pins and couplings, from the front. The table
/// gives a wheelbase up to each group of axles; a pair is drawn 1,22 m apart,
/// but the DV5's, 1,2 m apart in Figure 3.7.
const DESIGNS: [Design; 9] = [
    Design {
        id: "ke-rdm-utilitario",
        row: "4x4 utility",
        length: 5.80,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "ke-rdm-bus",
        row: "Single unit bus",
        length: 12.30,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    // Its row repeats the overhangs of the rigid bus and falls 1,00 m short
    // of its printed length: those of AASHTO's A-BUS, whose length and
    // wheelbases it has, close it.
    Design {
        id: "ke-rdm-bus-articulado",
        row: "Articulated bus",
        length: 18.30,
        widths: &[2.6, 2.6],
        heights: &[3.4, 3.4],
        axles: &[2.62, 9.32, 15.22],
        hitches: &[11.21],
    },
    Design {
        id: "ke-rdm-camion",
        row: "Single unit truck",
        length: 11.00,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "ke-rdm-semirremolque-15",
        row: "Truck + semi-trailer",
        length: 15.00,
        widths: &[2.6, 2.6],
        heights: &[4.3, 4.3],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[6.0],
    },
    Design {
        id: "ke-rdm-semirremolque-18",
        row: "Typical 5-axle truck",
        length: 18.50,
        widths: &[2.6, 2.6],
        heights: &[4.6, 4.6],
        axles: &[1.2, 6.09, 7.31, 16.09, 17.31],
        hitches: &[6.7],
    },
    Design {
        id: "ke-rdm-camion-remolque",
        row: "Rigid truck and drawbar trailer",
        length: 22.00,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.6, 1.25, 4.6],
        axles: &[1.2, 6.69, 7.91, 12.71, 13.93, 19.59, 20.81],
        hitches: &[9.4, 13.32],
    },
    // The table prints 18,9 m as the sum of its three wheelbases, 0,34 m more
    // than they add up to: they go to the last one.
    Design {
        id: "ke-rdm-interlink",
        row: "Interlink (with a short truck tractor)",
        length: 22.00,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.6, 4.6, 4.6],
        axles: &[1.2, 4.69, 5.91, 11.21, 12.43, 19.49, 20.71],
        hitches: &[5.3, 11.82],
    },
    // Its row repeats the name of the DV7, but its wheelbases and its radius
    // are those of a tractor with a long semi-trailer.
    Design {
        id: "ke-rdm-semirremolque-22",
        row: "Rigid truck and drawbar trailer",
        length: 22.00,
        widths: &[2.6, 2.6],
        heights: &[4.6, 4.6],
        axles: &[1.2, 6.69, 7.91, 19.49, 20.71],
        hitches: &[7.3],
    },
];

/// Each name ends with «(RDM 1.3)», each class is its row in the table, and
/// each vehicle keeps the table's length and width, and its height.
#[test]
fn the_design_vehicles_keep_the_manuals_figures() {
    assert_keeps_its_table(&DESIGNS, " (RDM 1.3)");
}

/// The side views draw the axles where the table and the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_table() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its king pin or coupling goes.
#[test]
fn the_couplings_are_where_the_table_puts_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The radii that Figure 3.6 prints for the bus besides the 12,8 m of its
/// outer front wheel: that of its front corner («14.1 m Maximum») and that of
/// its inner rear wheel («7.4 m Minimum»), in metres.
const BUS_OUTER: f64 = 14.1;
const BUS_INNER: f64 = 7.4;

/// How far outside the printed inner radius the bus's inner side passes, in
/// metres: the three radii of the figure are not those of one angle, and the
/// smallest angle, that of its turning radius, governs. The gap stays in
/// sight here.
const BUS_INNER_UNREACHED: f64 = 0.30;

/// The bus's front corner passes on the printed outer radius, or up to 5 cm
/// outside it.
#[test]
fn the_bus_turns_on_the_outer_radius_of_its_figure() {
    let v = vehicle("ke-rdm-bus");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    println!("outer {outer:.3} m against {BUS_OUTER} m, inner {inner:.3} m against {BUS_INNER} m");
    assert!((0.0..=0.05).contains(&(outer - BUS_OUTER)), "{outer:.3}");
    assert!(
        (inner - BUS_INNER - BUS_INNER_UNREACHED).abs() < 0.01,
        "{inner:.3}"
    );
}
