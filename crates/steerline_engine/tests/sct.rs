//! Mexico's design vehicles (vehículos de proyecto) against the SCT's road
//! design manual (Manual de Proyecto Geométrico de Carreteras, 2018): the
//! dimensions of Tabla III.2 and of Figures III.9 and III.11 to III.14, the
//! axles and hitches those figures draw, and the 180° turn they trace. Their
//! turning radius, at the outer edge of the outer front tyre, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_side_view_axles, Design, MM};
use common::{minimum_turn, rear_track_opened, vehicle};
use steerline_engine::side_view::straight_length;

/// Each vehicle as the manual gives it: `row`, its designation; the overall
/// length (the larger of Tabla III.2 and the figure: the table's 12,50 m in
/// the C, the figures' in the others, as the DE-2970's 31,66 m against the
/// table's 31 m); the width of each unit (the table's 2,60 m in the C and the
/// DE-2970, the figures' in the others); the heights (the 4,25 m of the
/// NOM-012-SCT-2, and the dolly's 1,25 m); the drawn axles from the front
/// (the tractors' tandem at 1,28 m, the others' at 1,22 m), and the hitches
/// from the front: the king pins and the drawbar eye of the trailer.
const DESIGNS: [Design; 5] = [
    Design {
        id: "mx-sct-c",
        row: "C",
        length: 12.50,
        widths: &[2.60],
        heights: &[4.25],
        axles: &[1.27, 8.28, 9.50],
        hitches: &[],
    },
    Design {
        id: "mx-sct-de-1890",
        row: "DE-1890",
        length: 20.88,
        widths: &[2.44, 2.59],
        heights: &[4.25, 4.25],
        axles: &[1.22, 6.53, 7.81, 18.90, 20.12],
        hitches: &[7.17],
    },
    Design {
        id: "mx-sct-de-1980",
        row: "DE-1980",
        length: 22.41,
        widths: &[2.44, 2.59],
        heights: &[4.25, 4.25],
        axles: &[1.22, 6.53, 7.81, 19.82, 21.04],
        hitches: &[7.17],
    },
    Design {
        id: "mx-sct-de-2545",
        row: "DE-2545",
        length: 27.40,
        widths: &[2.44, 2.59, 2.59, 2.59],
        heights: &[4.25, 4.25, 1.25, 4.25],
        axles: &[1.19, 5.57, 6.85, 13.38, 14.60, 17.64, 18.86, 25.42, 26.64],
        hitches: &[6.21, 15.36, 18.25],
    },
    Design {
        id: "mx-sct-de-2970",
        row: "DE-2970",
        length: 31.66,
        widths: &[2.60, 2.60, 2.60, 2.60],
        heights: &[4.25, 4.25, 1.25, 4.25],
        axles: &[1.19, 5.57, 6.85, 15.51, 16.73, 19.77, 20.99, 29.68, 30.90],
        hitches: &[6.21, 17.49, 20.38],
    },
];

/// Each name carries the vehicle's designation and ends with «(SCT)», and
/// each vehicle keeps the figures' length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_manuals_dimensions() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(" (SCT)"), "{}: {}", d.id, v.name);
        assert!(v.name.contains(&format!(" {} ", d.row)), "{}", v.name);
        assert!((straight_length(&v) - d.length).abs() < MM, "{}", d.id);
        let widths: Vec<f64> = v.units.iter().map(|u| u.width).collect();
        assert_eq!(widths, d.widths, "{}", d.id);
        let heights: Vec<f64> = v
            .units
            .iter()
            .map(|u| u.height.as_ref().unwrap().metres)
            .collect();
        assert_eq!(heights, d.heights, "{}", d.id);
    }
}

/// The side views draw the axles where the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where the figure puts its hitch: the king pins
/// over the tractor's tandem and the dolly's, the drawbar eye at the tail of
/// the first semi-trailer.
#[test]
fn the_hitches_are_where_the_figures_put_them() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut hitches = Vec::new();
        let mut front = 0.0;
        for pair in v.units.windows(2) {
            let (lead, trailer) = (&pair[0], &pair[1]);
            let hitch = front + lead.rear_axle.position + lead.hitch_from_rear_axle.unwrap();
            hitches.push(hitch);
            front = hitch - trailer.front_overhang;
        }
        assert_eq!(hitches.len(), d.hitches.len(), "{}", d.id);
        for (x, expected) in hitches.iter().zip(d.hitches) {
            assert!((x - expected).abs() < MM, "{}: {hitches:?}", d.id);
        }
    }
}

/// (vehicle, CTR, «máx», «mín»), in metres, as each figure prints them
/// (Figures III.9 and III.11 to III.14).
const FIGURES: [(&str, f64, f64, f64); 5] = [
    ("mx-sct-c", 14.50, 16.19, 11.13),
    ("mx-sct-de-1890", 12.50, 14.16, 2.43),
    ("mx-sct-de-1980", 12.50, 14.16, 1.33),
    ("mx-sct-de-2545", 12.50, 14.09, 3.81),
    ("mx-sct-de-2970", 14.50, 16.06, 3.67),
];

/// How far, in metres, the model's outer front corner may pass outside the
/// figure's. The C and the DE-2970 take the 2,60 m of Tabla III.2, 0,08 m
/// more on each side than the 2,44 m the figures draw: their corner passes up
/// to 0,09 m outside the figure's.
const FIGURE_FIT: f64 = 0.10;

/// The last unit's rear wheels are opened just enough for the model's inner
/// path to pass through the figure's or inside it (each vehicle's file says
/// by how much), as on the AASHTO design vehicles: never outside it, and at
/// most this far inside, in metres, as in tests/aashto.rs.
const INNER_FIT: f64 = 0.003;

/// Each steers the angle of its figure's CTR, the radius of the centre of
/// the front axle, which AASHTO's Table 2-5b also gives for its design
/// vehicles: asin(L / CTR), rounded down to the thousandth of a degree.
/// Figures III.13 and III.14 print the 28,4° of the 5,95 m tractor of
/// Figures III.11 and III.12: their own CTR gives the angle.
#[test]
fn each_steers_the_angle_of_its_figures_ctr() {
    for (id, ctr, _, _) in FIGURES {
        let v = vehicle(id);
        let unit = &v.units[0];
        let wheelbase = unit.rear_axle.position - unit.steer_axle.as_ref().unwrap().position;
        let degrees = ((wheelbase / ctr).asin().to_degrees() * 1000.0).floor() / 1000.0;
        assert!(
            (v.max_steer.to_degrees() - degrees).abs() < 1e-9,
            "{id}: {}° against {degrees}°",
            v.max_steer.to_degrees()
        );
    }
}

/// Turned at full lock, each model traces its figure's 180° turn: the centre
/// of its front axle on the figure's CTR (at most 1 mm outside it: the angle
/// is rounded down), its outer front corner on the figure's «máx» or at most
/// `FIGURE_FIT` outside it, and its inner path on the figure's «mín» or
/// inside it. The four tractors open the rear wheels of their last unit for
/// it, so their inner path passes at most `INNER_FIT` inside; the C, whose
/// wheels stay at the body side, passes inside on its own.
#[test]
fn each_model_traces_its_figures_turn() {
    let mut failures = Vec::new();
    for (id, ctr, max, min) in FIGURES {
        let t = minimum_turn(id);
        println!(
            "{id}: CTR {:.4} m, inner {:.4} m, outer {:.4} m, articulation {:.2}°",
            t.centreline, t.inner, t.outer, t.articulation
        );
        if t.centreline < ctr || t.centreline > ctr + 0.001 {
            failures.push(format!("{id}: CTR {:.5} m against {ctr} m", t.centreline));
        }
        if t.outer < max || t.outer > max + FIGURE_FIT {
            failures.push(format!("{id}: outer {:.4} m against {max} m", t.outer));
        }
        if t.inner > min {
            failures.push(format!(
                "{id}: inner path {:.4} m outside the figure's {min} m",
                t.inner
            ));
        } else if rear_track_opened(id) && t.inner < min - INNER_FIT {
            failures.push(format!(
                "{id}: rear wheels opened, but the inner path {:.4} m is more than {INNER_FIT} m inside the figure's {min} m",
                t.inner
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
