//! Kenya's design vehicles against the *Road Design Manual* of its Ministry
//! of Roads and Transport (RDM, volume 1, part 3, 2025): the dimensions of its
//! Table 3.3 (p. 27) and of its Figures 3.5 to 3.7 (pp. 27 and 28), the three
//! radii that Figure 3.6 prints for the bus, and the turn that Figure 3.7 prints
//! for the tractor-semitrailer. The minimum turning radius of the table is checked
//! in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, table_turn_of, vehicle};
use steerline_engine::Vehicle;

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
    // The manual does not dimension its king pin: it is that of the same vehicle
    // in Mozambique's, 0,63 m ahead of the rear axle of the tractor.
    Design {
        id: SEMITRAILER,
        row: "Truck + semi-trailer",
        length: 15.00,
        widths: &[2.6, 2.6],
        heights: &[4.3, 4.3],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[5.37],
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

/// The length of each body, in metres, in the order of `DESIGNS`. The manual only
/// gives that of the whole combination, and each file says where its units begin and
/// end: the semi-trailer of the DV5, 4,50 m behind the front of the tractor, where
/// the manual of Mozambique draws it.
const BODIES: [&[f64]; 9] = [
    &[5.8],
    &[12.3],
    &[10.6, 6.48],
    &[11.0],
    &[7.35, 10.5],
    &[8.05, 12.71],
    &[9.5, 5.07, 10.11],
    &[6.65, 8.78, 11.09],
    &[8.65, 15.61],
];

/// Each body keeps its length.
#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        let bodies: Vec<f64> = units.iter().map(|u| u.length).collect();
        assert_eq!(bodies, lengths, "{}", d.id);
    }
}

/// The tractor-semitrailer (DV5), and the same vehicle in the manuals of Mozambique
/// and of Ethiopia, which draw the same figure with the same lengths. Kenya's Figure
/// 3.7 redraws it out of scale, and the king pin of the three is read on Mozambique's
/// Figura 4-3, the sharpest: a correction to one goes to the three.
const SEMITRAILER: &str = "ke-rdm-semirremolque-15";
const THE_SAME_ELSEWHERE: [&str; 2] = ["mz-ane-semirremolque", "et-era-semirremolque"];

/// The three have the same plan and the same steering angle, so what tests/ane.rs
/// finds of Mozambique's at the six exits of that figure holds for this one too.
#[test]
fn the_semitrailer_has_the_king_pin_of_mozambiques_and_of_ethiopias() {
    let plan_and_angle = |id: &str| {
        let mut v = vehicle(id);
        // Each height names its own manual.
        v.units.iter_mut().for_each(|u| u.height = None);
        (v.units, v.max_steer)
    };
    let kenya = plan_and_angle(SEMITRAILER);
    for id in THE_SAME_ELSEWHERE {
        assert_eq!(kenya, plan_and_angle(id), "{id}");
    }
}

/// The radii that Figure 3.7 prints for the tractor-semitrailer, in metres: that of
/// the path of its outer front wheel, «R₂ = 12.5», and that of the path of its front
/// corner, «B = 0.5» farther out. It prints none for the inner rear wheel.
const FIGURE_WHEEL: f64 = 12.5;
const FIGURE_CORNER: f64 = 13.0;

/// The width that it sweeps in the 180° turn of the figure, from its front corner to
/// its inner rear wheel, in metres: on the line of the figure, and at full lock, on
/// the 13,7 m of Table 3.3.
const SWEPT: [(f64, f64); 2] = [(FIGURE_WHEEL, 7.78), (13.7, 7.24)];

/// The table asks for the smaller angle, which governs. So at full lock the front
/// corner passes outside the one printed on the figure, and the vehicle sweeps less
/// than on its line, in metres. The gaps stay in sight here.
const SEMITRAILER_OUTSIDE_ITS_FIGURE: f64 = 1.17;
const SEMITRAILER_NARROWER: f64 = 0.54;

/// The radius of the path of the front corner of `v` in those two turns, and the
/// width that it sweeps, in metres.
fn corner_and_width(v: &Vehicle) -> [(f64, f64); 2] {
    SWEPT.map(|(wheel, _)| {
        let t = table_turn_of(v, wheel);
        (t.outer, t.outer - t.inner_wheel)
    })
}

/// On the line of its figure, the front corner of the tractor-semitrailer passes on
/// the printed path, to 2 cm; at full lock it turns wider than the figure.
#[test]
fn the_semitrailer_turns_on_the_radii_of_its_figure_or_wider() {
    let turns = corner_and_width(&vehicle(SEMITRAILER));
    for ((corner, width), (wheel, swept)) in turns.into_iter().zip(SWEPT) {
        println!("on {wheel} m: corner {corner:.3} m, sweeps {width:.3} m");
        assert!((width - swept).abs() < 0.01, "on {wheel} m: {width:.3} m");
    }
    let [(on_the_figure, wide), (at_full_lock, narrow)] = turns;
    let gap = on_the_figure - FIGURE_CORNER;
    assert!(gap.abs() < 0.02, "{gap:.3} m");
    let outside = at_full_lock - FIGURE_CORNER;
    let gap = outside - SEMITRAILER_OUTSIDE_ITS_FIGURE;
    assert!(gap.abs() < 0.01, "{outside:.3} m");
    let narrower = wide - narrow;
    let gap = narrower - SEMITRAILER_NARROWER;
    assert!(gap.abs() < 0.01, "{narrower:.3} m");
}

/// How much less it would sweep in those two turns with its king pin over the rear
/// axle of the tractor, where the library puts those of the manual's other
/// semi-trailers, in metres.
const NARROWER_OVER_THE_AXLE: [f64; 2] = [0.53, 0.47];

/// Between two possible king pins the library takes the one that sweeps more.
#[test]
fn over_the_axle_of_the_tractor_the_semitrailer_would_sweep_less() {
    let mut v = vehicle(SEMITRAILER);
    let here = corner_and_width(&v);
    let ahead = -v.units[0].hitch_from_rear_axle.unwrap();
    v.units[0].hitch_from_rear_axle = Some(0.0);
    let trailer = &mut v.units[1];
    trailer.front_overhang += ahead;
    trailer.towed_from_hitch = trailer.towed_from_hitch.map(|towed| towed - ahead);
    let there = corner_and_width(&v);
    for (((_, here), (_, there)), narrower) in
        here.into_iter().zip(there).zip(NARROWER_OVER_THE_AXLE)
    {
        println!("sweeps {here:.3} m, and {there:.3} m over the axle");
        let gap = here - there - narrower;
        assert!(gap.abs() < 0.01, "{:.3} m", here - there);
    }
}

/// The radii that Figure 3.6 prints for the bus besides the 12,8 m of its
/// outer front wheel: that of its front corner («14.1 m Maximum») and that of
/// its inner rear wheel («7.4 m Minimum»), in metres.
const BUS_OUTER: f64 = 14.1;
const BUS_INNER: f64 = 7.4;

/// How far outside the printed inner radius the bus's inner side passes, in
/// metres: in a steady turn, and in the 180° turn with its outer front wheel on
/// the 12,8 m from the start, which ends before the bus gets there. The three
/// radii of the figure are not those of one angle, and the smallest angle, that
/// of its turning radius, governs. The gaps stay in sight here.
const BUS_INNER_UNREACHED: f64 = 0.30;
const BUS_INNER_UNREACHED_IN_180: f64 = 0.35;

/// The bus's front corner passes on the printed outer radius, or up to 5 cm
/// outside it.
#[test]
fn the_bus_turns_on_the_outer_radius_of_its_figure() {
    let v = vehicle("ke-rdm-bus");
    let steady = steady_radii(&v, v.min_front_axle_radius());
    let half_circle = table_turn_of(&v, 12.8);
    for ((outer, inner), unreached) in [
        (steady, BUS_INNER_UNREACHED),
        (
            (half_circle.outer, half_circle.inner),
            BUS_INNER_UNREACHED_IN_180,
        ),
    ] {
        println!(
            "outer {outer:.3} m against {BUS_OUTER} m, inner {inner:.3} m against {BUS_INNER} m"
        );
        assert!((0.0..=0.05).contains(&(outer - BUS_OUTER)), "{outer:.3}");
        assert!(
            (inner - BUS_INNER - unreached).abs() < 0.01,
            "{inner:.3}, not {unreached} m outside"
        );
    }
}
