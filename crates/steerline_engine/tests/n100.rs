//! Norway's design vehicles (dimensjonerende kjøretøy) against the road
//! standard of the Norwegian Public Roads Administration (Statens vegvesen,
//! vegnormal N100:2026, Veg- og gateutforming): the dimensions of its Tabell
//! 5.1.2—1, the axles and couplings of its Figur 5.1.2—1 to —6, and the turns
//! of its tracking curves (Tillegg A, Figur A—1 to —6, which it also
//! publishes as DWG drawings). Their turning radius, traced by the outer
//! front corner of the body, is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_rear_axles, vehicle};

/// Each vehicle as the standard gives it: `row`, its name in Tabell 5.1.2—1
/// (p. 155); the overall length; the width of each unit; the heights, which
/// the standard does not give, by the maintainer's rule of 2026-12-21
/// (docs/alturas-vehiculos.md), and the drawbar bogie's 1,25 m, as on the
/// library's other dollies; the drawn axles from the front, where the figures
/// put them, the axles of each group spaced as in the DWG of the curves,
/// 1,27 m apart and, on the modular train, 1,25 m; and the king pins and
/// couplings from the front.
const DESIGNS: [Design; 6] = [
    Design {
        id: "no-n100-automovil",
        row: "Personbil, varebil og kombibil (P)",
        length: 4.80,
        widths: &[1.9],
        heights: &[1.99],
        axles: &[0.9, 3.7],
        hitches: &[],
    },
    Design {
        id: "no-n100-camion-pequeno",
        row: "Liten lastebil (LL)",
        length: 8.00,
        widths: &[2.55],
        heights: &[4.4],
        axles: &[1.5, 5.8],
        hitches: &[],
    },
    Design {
        id: "no-n100-camion",
        row: "Lastebil (inkl. brannbil med stige) (L)",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.5],
        axles: &[1.5, 7.665, 8.935],
        hitches: &[],
    },
    Design {
        id: "no-n100-bus-3-ejes",
        row: "Boggiebuss (B)",
        length: 15.00,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[2.7, 10.165, 11.435],
        hitches: &[],
    },
    Design {
        id: "no-n100-camion-remolque",
        row: "Vogntog (VT)",
        length: 22.00,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.5, 1.25, 4.5],
        axles: &[1.5, 6.365, 7.635, 12.665, 13.935, 19.865, 21.135],
        hitches: &[9.2, 13.3],
    },
    Design {
        id: "no-n100-tren-modular",
        row: "Modulvogntog (MVT)",
        length: 25.25,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.5, 4.5, 4.5],
        axles: &[1.35, 4.625, 5.875, 11.8, 13.05, 14.3, 20.0, 21.25, 22.5],
        hitches: &[4.85, 13.15],
    },
];

/// Each name ends with «(N100)», each class is its row in the table, and each
/// vehicle keeps the table's length and width, and its heights.
#[test]
fn the_design_vehicles_keep_the_standards_figures() {
    assert_keeps_its_table(&DESIGNS, " (N100)");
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

/// The outer face of every wheel stands at the side of the body, as in the
/// DWG.
#[test]
fn the_wheels_stand_at_the_sides() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The width, in metres, that each vehicle sweeps in the 180° turn of its
/// tracking curve, measured on the DWG from the farthest point of its outer
/// path to the nearest of its inner one. The car's comes from its own DWG, of
/// a car as wide as the table's: in the DWG of the six curves it is 1,80 m
/// wide and sweeps 3,06 m.
const CURVES: [(&str, f64); 6] = [
    ("no-n100-automovil", 3.16),
    ("no-n100-camion-pequeno", 4.38),
    ("no-n100-camion", 5.77),
    ("no-n100-bus-3-ejes", 7.41),
    ("no-n100-camion-remolque", 8.48),
    ("no-n100-tren-modular", 10.95),
];

/// How far apart, in metres, a model's swept width and its curve's may be.
const APART: f64 = 0.02;

/// Three curves run nearer the centre than the turn of the model, which puts the
/// outer front corner on the radius of the table: it is binding («SKAL») and asks for
/// the smaller angle. (vehicle id, the circle of that corner on the curve at the end
/// of the turn, read on the DWG to 2 cm, and how far outside the inner path of the
/// curve, that circle less its width, the model's passes), in metres. The gaps stay
/// in sight here.
const INNER_PATH_OUTSIDE: [(&str, f64, f64); 3] = [
    ("no-n100-automovil", 5.85, 0.15),
    ("no-n100-camion-pequeno", 9.86, 0.13),
    ("no-n100-tren-modular", 13.0, 0.90),
];

/// The car and the small truck sweep the width of their curves all the same, and the
/// modular train, this much less, in metres. The gap stays in sight here.
const MODULAR_TRAIN_NARROWER: f64 = 0.40;

/// At full lock, each model sweeps the turn of its curve, but for those gaps.
#[test]
fn each_model_sweeps_the_turn_of_its_curve() {
    let mut failures = Vec::new();
    for (id, width) in CURVES {
        let t = minimum_turn(id);
        let swept = t.outer - t.inner;
        println!(
            "{id}: outer {:.3} m, inner {:.3} m, swept width {swept:.3} m against {width} m",
            t.outer, t.inner
        );
        let (expected, apart) = if id == "no-n100-tren-modular" {
            (width - MODULAR_TRAIN_NARROWER, 0.01)
        } else {
            (width, APART)
        };
        if (swept - expected).abs() > apart {
            failures.push(format!("{id}: sweeps {swept:.3} m, not {expected:.2} m"));
        }
        if let Some(&(_, corner, known)) = INNER_PATH_OUTSIDE.iter().find(|o| o.0 == id) {
            let outside = t.inner - (corner - width);
            println!("{id}: inner path {outside:.3} m outside that of its curve");
            if (outside - known).abs() > 0.01 {
                failures.push(format!("{id}: inner path {outside:.3} m outside"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The bus turns on the first of its two rear axles, as on its curve: turning
/// on the centre of its bogie, 8,1 m behind the front axle, with its corner on
/// the same 12,5 m, it would sweep 0,68 m more than the curve.
#[test]
fn the_bus_turns_on_the_first_of_its_rear_axles() {
    let mut bus = vehicle("no-n100-bus-3-ejes");
    let first = DESIGNS[3].axles[1];
    assert!((bus.units[0].rear_axle.position - first).abs() < 1e-9);
    let unit = &mut bus.units[0];
    let centre = first + 1.27 / 2.0;
    unit.rear_overhang -= centre - unit.rear_axle.position;
    unit.rear_axle.position = centre;
    let (front, half) = (centre, unit.width / 2.0);
    bus.max_steer = (8.1 / ((12.5f64.powi(2) - front.powi(2)).sqrt() - half)).atan();
    let t = minimum_turn_of(&bus);
    let swept = t.outer - t.inner;
    assert!((swept - 7.41 - 0.68).abs() < APART, "{swept:.3}");
}

/// The modular train cannot hold the circle of its radius: it is that of a
/// short turn, like an intersection's, and in a longer one its last unit
/// would close in to the centre. Every other vehicle holds its own.
#[test]
fn only_the_modular_train_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), d.id == "no-n100-tren-modular", "{}", d.id);
    }
}
