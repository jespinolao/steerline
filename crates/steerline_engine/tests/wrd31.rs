//! Poland's design vehicles (pojazdy miarodajne) against the guidelines for
//! the design of road intersections (Ministerstwo Infrastruktury, Wytyczne
//! projektowania skrzyżowań drogowych. Część 1: Wymagania podstawowe,
//! WR-D-31-1, 2022): the dimensions and the turning corridor of its Tab.
//! 5.4.1, and the axles and couplings drawn on its plates Z.1 to Z.9. Their
//! smallest outer turning radius, traced by the wheels, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design};
use common::{minimum_turn, steady_rear_axles, vehicle};

/// Each vehicle as the guidelines give it: `row`, its row in Tab. 5.4.1 (PDF
/// p. 25); the overall length; the width of each unit (the table's, but for
/// the car's 1,90 m, the plate's); the heights, which the guidelines do not
/// give, by the maintainer's rule of 2026-12-21: those of the tallest common
/// vehicles of each class sold in Poland, from their makers' sheets, rounded
/// up to the centimetre, and the drawbar units' 1,25 m, as on the library's
/// other dollies; the drawn axles from the front and the king pins and
/// couplings, read on the plates (PDF pp. 63 to 71) to 0,02 m.
const DESIGNS: [Design; 9] = [
    Design {
        id: "pl-wrd31-automovil",
        row: "Pojazd osobowy",
        length: 5.10,
        widths: &[1.9],
        heights: &[1.94],
        axles: &[0.9, 3.9],
        hitches: &[],
    },
    Design {
        id: "pl-wrd31-camion-municipal",
        row: "Pojazd komunalny (np. śmieciarka)",
        length: 9.90,
        widths: &[2.55],
        heights: &[3.5],
        axles: &[1.52, 5.67, 6.93],
        hitches: &[],
    },
    Design {
        id: "pl-wrd31-semirremolque",
        row: "Pojazd ciężarowy z naczepą",
        length: 16.50,
        widths: &[2.55, 2.55],
        heights: &[4.0, 4.0],
        axles: &[1.43, 5.24, 10.98, 12.25, 13.52],
        hitches: &[4.5],
    },
    Design {
        id: "pl-wrd31-camion",
        row: "Pojazd ciężarowy bez przyczepy",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.51, 7.68, 8.94],
        hitches: &[],
    },
    Design {
        id: "pl-wrd31-camion-remolque",
        row: "Pojazd ciężarowy z przyczepą",
        length: 18.75,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.29, 6.21, 7.47, 12.04, 17.55],
        hitches: &[9.75, 12.04],
    },
    Design {
        id: "pl-wrd31-tractor-agricola",
        row: "Ciągnik rolniczy z dwiema przyczepami",
        length: 22.00,
        widths: &[2.55, 2.55, 2.55, 2.55, 2.55],
        heights: &[2.98, 1.25, 3.25, 1.25, 3.25],
        axles: &[1.02, 3.5, 7.3, 12.31, 15.8, 20.8],
        hitches: &[4.4, 7.3, 12.9, 15.8],
    },
    Design {
        id: "pl-wrd31-bus-2-ejes",
        row: "Autobus dwuosiowy",
        length: 13.50,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[2.7, 9.7],
        hitches: &[],
    },
    Design {
        id: "pl-wrd31-bus-3-ejes",
        row: "Autobus trzyosiowy",
        length: 15.00,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[2.6, 9.9, 11.2],
        hitches: &[],
    },
    Design {
        id: "pl-wrd31-bus-articulado",
        row: "Autobus przegubowy",
        length: 18.75,
        widths: &[2.55, 2.55],
        heights: &[3.4, 3.4],
        axles: &[2.35, 8.55, 16.25],
        hitches: &[11.25],
    },
];

/// Each name ends with «(WR-D-31-1)», each class is its row in the table, and
/// each vehicle keeps the table's length and widths, and its heights.
#[test]
fn the_design_vehicles_keep_the_guidelines_figures() {
    assert_keeps_its_table(&DESIGNS, " (WR-D-31-1)");
}

/// The side views draw the axles where the plates put them.
#[test]
fn the_side_views_draw_the_axles_of_the_plates() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its plate puts its king pin or coupling.
#[test]
fn the_couplings_are_where_the_plates_put_them() {
    assert_couplings(&DESIGNS);
}

/// The corridor of a vehicle's turn, in metres, as Tab. 5.4.1 prints it.
struct Corridor {
    id: &'static str,
    /// «Zewnętrzny promień korytarza wyjściowego ruchu».
    outer: f64,
    /// «Wewnętrzny promień korytarza wyjściowego ruchu», and the inner path
    /// of the model's 180° turn, as its file says. The table prints no inner
    /// radius for the farm tractor («–»).
    inner: Option<(f64, f64)>,
}

const CORRIDORS: [Corridor; 9] = [
    Corridor {
        id: "pl-wrd31-automovil",
        outer: 7.75,
        inner: Some((4.85, 4.81)),
    },
    Corridor {
        id: "pl-wrd31-camion-municipal",
        outer: 10.00,
        inner: Some((5.75, 5.28)),
    },
    Corridor {
        id: "pl-wrd31-semirremolque",
        outer: 12.50,
        inner: Some((6.00, 5.64)),
    },
    Corridor {
        id: "pl-wrd31-camion",
        outer: 11.80,
        inner: Some((6.00, 6.21)),
    },
    Corridor {
        id: "pl-wrd31-camion-remolque",
        outer: 12.75,
        inner: Some((6.75, 6.84)),
    },
    Corridor {
        id: "pl-wrd31-tractor-agricola",
        outer: 7.50,
        inner: None,
    },
    Corridor {
        id: "pl-wrd31-bus-2-ejes",
        outer: 12.00,
        inner: Some((5.00, 5.48)),
    },
    Corridor {
        id: "pl-wrd31-bus-3-ejes",
        outer: 12.00,
        inner: Some((4.50, 4.79)),
    },
    Corridor {
        id: "pl-wrd31-bus-articulado",
        outer: 13.35,
        inner: Some((7.00, 6.68)),
    },
];

/// On the slack side only, in metres: how much narrower than the table's
/// corridor the model's may be. The table rounds both radii to 0,05 m.
const SLACK: f64 = 0.05;

/// The radius of the wheels governs each vehicle's angle, the smaller of the
/// two its table gives, and puts its outer front corner on the outer radius
/// of the corridor or outside it, by up to 0,55 m on the 3-axle bus. The
/// band the 180° turn sweeps is then as wide as the table's, but for its
/// rounding, or wider: on the two trucks and the two buses it stands farther
/// out, with its inner path outside the table's too.
#[test]
fn each_model_sweeps_the_corridor_of_the_table() {
    let mut failures = Vec::new();
    for Corridor { id, outer, inner } in CORRIDORS {
        let t = minimum_turn(id);
        println!(
            "{id}: outer {:.4} m against {outer} m, inner {:.4} m against {inner:?}",
            t.outer, t.inner
        );
        if t.outer < outer {
            failures.push(format!(
                "{id}: outer path {:.3} m inside the table's {outer} m",
                t.outer
            ));
        }
        let Some((inner, model)) = inner else {
            continue;
        };
        if (t.inner - model).abs() > 0.01 {
            failures.push(format!(
                "{id}: inner path {:.4} m; {model} m in its file",
                t.inner
            ));
        }
        let (swept, table) = (t.outer - t.inner, outer - inner);
        if swept < table - SLACK {
            failures.push(format!(
                "{id}: sweeps {swept:.3} m; the table's corridor, {table:.2} m"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The farm tractor's two trailers cannot hold the circle of its radius: they
/// close in to its centre, and the table prints no inner radius for it. Every
/// other vehicle holds its own.
#[test]
fn only_the_farm_tractors_trailers_cannot_hold_their_circle() {
    for Corridor { id, inner, .. } in CORRIDORS {
        let v = vehicle(id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_some(), inner.is_some(), "{id}");
    }
}
