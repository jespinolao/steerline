//! Hong Kong's design vehicles against the *Transport Planning and Design
//! Manual* of its Transport Department (volume 2, chapter 2, August 2026): the
//! plans and the three turning circles of its Diagrams 2.2.3.1 to 2.2.3.5,
//! 2.2.3.7, 2.2.3.8 and 2.2.3.11, and the heights of its Table 2.2.2.1. The
//! circle of their outer front wheel, or of their front corner where it asks
//! for a smaller angle, is checked in tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_side_view_axles, assert_wheels_at_the_sides, Design, MM,
};
use common::{minimum_turn, steady_radii, vehicle};
use steerline_engine::side_view::straight_length;

/// Each vehicle as the manual gives it: `row`, its name in its diagram; the
/// overall length; the width of each unit; the heights; the drawn axles and
/// the king pin, from the front. The diagrams dimension the axles of the car,
/// the goods vehicle and the fire appliance, and Table 2.2.2.4, those of the
/// light bus. The rest are read on their plans, but for the Daimler Fleetline,
/// whose plan misses its own circles: its axles are those the three printed
/// circles ask for.
const DESIGNS: [Design; 11] = [
    Design {
        id: "hk-tpdm-automovil",
        row: "Private car",
        length: 4.57,
        widths: &[1.75],
        heights: &[1.5],
        axles: &[0.76, 3.50],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-automovil-grande",
        row: "Private car (large size)",
        length: 5.49,
        widths: &[1.88],
        heights: &[1.5],
        axles: &[0.925, 4.42],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-ligero",
        row: "Public light bus",
        length: 6.99,
        widths: &[2.08],
        heights: &[3.0],
        axles: &[1.15, 5.085],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-turismo-bedford",
        row: "Tourist bus 35 seater Bedford",
        length: 9.09,
        widths: &[2.39],
        heights: &[3.5],
        axles: &[1.16, 6.595],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-turismo-austin",
        row: "Tourist bus Austin 950 FJ",
        length: 9.15,
        widths: &[2.44],
        heights: &[3.5],
        axles: &[1.345, 6.555],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-fleetline",
        row: "Bus Daimler Fleetline",
        length: 10.01,
        widths: &[2.44],
        heights: &[4.6],
        axles: &[1.98, 7.79],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-metro",
        row: "Metro bus",
        length: 11.45,
        widths: &[2.50],
        heights: &[4.6],
        axles: &[2.50, 8.95],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bus-12",
        row: "12m bus",
        length: 12.00,
        widths: &[2.50],
        heights: &[4.6],
        axles: &[2.50, 9.50],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-camion-reparto",
        row: "Goods vehicle",
        length: 7.63,
        widths: &[2.44],
        heights: &[4.0],
        axles: &[0.92, 5.19],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-bomberos",
        row: "Larger fire appliance",
        length: 11.80,
        widths: &[2.44],
        heights: &[4.37],
        axles: &[3.24, 8.14, 9.495],
        hitches: &[],
    },
    Design {
        id: "hk-tpdm-contenedor",
        row: "Articulated container vehicle",
        length: 16.00,
        widths: &[2.44, 2.44],
        heights: &[4.6, 4.6],
        axles: &[0.92, 4.495, 12.94, 14.16],
        hitches: &[4.15],
    },
];

/// How the title of each diagram names its vehicle.
const TITLES: [(&str, &str); 11] = [
    ("hk-tpdm-automovil", "Private Cars"),
    ("hk-tpdm-automovil-grande", "Private Car (Large Size)"),
    ("hk-tpdm-bus-ligero", "Public Light Bus"),
    ("hk-tpdm-bus-turismo-bedford", "35 Seater Bedford"),
    ("hk-tpdm-bus-turismo-austin", "Austin 950 FJ Chassis"),
    ("hk-tpdm-bus-fleetline", "Bus Daimler Fleetline"),
    ("hk-tpdm-bus-metro", "Metro Bus"),
    ("hk-tpdm-bus-12", "12m Bus"),
    ("hk-tpdm-camion-reparto", "Goods Vehicles"),
    ("hk-tpdm-bomberos", "Larger Fire Appliances"),
    ("hk-tpdm-contenedor", "Container Turning Circles"),
];

/// Each name ends with «(TPDM)», a source quotes the diagram of each vehicle,
/// and each keeps its length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_manuals_figures() {
    for (d, (id, title)) in DESIGNS.iter().zip(TITLES) {
        assert_eq!(d.id, id);
        let v = vehicle(id);
        assert!(v.name.ends_with(" (TPDM)"), "{id}: {}", v.name);
        assert_eq!(v.class, d.row, "{id}");
        assert!(
            v.sources
                .iter()
                .any(|s| s.locator.contains("Diagram 2.2.3.") && s.locator.contains(title)),
            "{id}: no source quotes its diagram, «{title}»"
        );
        assert!((straight_length(&v) - d.length).abs() < MM, "{id}");
        let widths: Vec<f64> = v.units.iter().map(|u| u.width).collect();
        assert_eq!(widths, d.widths, "{id}");
        let heights: Vec<f64> = v
            .units
            .iter()
            .map(|u| u.height.as_ref().unwrap().metres)
            .collect();
        assert_eq!(heights, d.heights, "{id}");
    }
}

/// The side views draw the axles where the plans put them.
#[test]
fn the_side_views_draw_the_axles_of_the_plans() {
    assert_side_view_axles(&DESIGNS);
}

/// The semi-trailer hangs where its plan puts the king pin.
#[test]
fn the_king_pin_is_where_the_plan_puts_it() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The outer and the inner circle that each diagram prints for the body, in
/// metres.
const BODY_CIRCLES: [(&str, f64, f64); 5] = [
    ("hk-tpdm-automovil-grande", 7.35, 4.12),
    ("hk-tpdm-bus-ligero", 7.90, 4.00),
    ("hk-tpdm-bus-turismo-bedford", 10.67, 6.00),
    ("hk-tpdm-bus-turismo-austin", 10.82, 6.17),
    ("hk-tpdm-bus-fleetline", 10.78, 5.01),
];

/// How far outside the inner circle of its diagram the inner side of the public
/// light bus passes, in metres: with the axles of Table 2.2.2.4, its three circles
/// do not come from one steering angle. The gap stays in sight here.
const LIGHT_BUS_INNER_OUTSIDE: f64 = 0.07;

/// With its outer front wheel on the middle circle, each body runs on the
/// other two: the front corner on the outer one, or up to 9 cm outside it,
/// and the inner side on the inner one, or up to 10 cm inside it, but for the
/// light bus's.
#[test]
fn each_body_runs_on_the_other_two_circles_of_its_diagram() {
    let mut failures = Vec::new();
    for (id, outer, inner) in BODY_CIRCLES {
        let v = vehicle(id);
        let (o, i) = steady_radii(&v, v.min_front_axle_radius());
        println!("{id}: outer {o:.3} m against {outer} m, inner {i:.3} m against {inner} m");
        let outside = i - inner;
        let kept = if id == "hk-tpdm-bus-ligero" {
            (outside - LIGHT_BUS_INNER_OUTSIDE).abs() < 0.01
        } else {
            (-0.10..0.01).contains(&outside)
        };
        if !kept || !(-0.0005..=0.09).contains(&(o - outer)) {
            failures.push(format!(
                "{id}: {o:.3} and {i:.3} m, not {outer} and {inner} m"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The other diagrams print the clear space instead: (vehicle id, outer
/// circle, inner circle, how far inside the outer one the front corner passes,
/// how far outside the inner one the body does), in metres. The corner of the
/// Metro bus passes outside its outer circle, on which its diagram draws it.
const CLEARANCES: [(&str, f64, f64, f64, f64); 6] = [
    ("hk-tpdm-automovil", 7.35, 3.60, 0.59, 0.43),
    ("hk-tpdm-bus-metro", 12.34, 5.70, -0.17, 0.54),
    ("hk-tpdm-bus-12", 13.75, 6.50, 0.32, 0.50),
    ("hk-tpdm-camion-reparto", 10.10, 5.30, 0.49, 0.35),
    ("hk-tpdm-bomberos", 13.00, 6.10, 0.63, 0.94),
    ("hk-tpdm-contenedor", 12.80, 3.00, 0.60, 1.12),
];

#[test]
fn each_body_clears_the_circles_of_its_diagram() {
    let mut failures = Vec::new();
    for (id, outer, inner, corner, side) in CLEARANCES {
        let v = vehicle(id);
        let (o, i) = if v.units.len() == 1 {
            steady_radii(&v, v.min_front_axle_radius())
        } else {
            let t = minimum_turn(id);
            (t.outer, t.inner)
        };
        let found = (outer - o, i - inner);
        println!(
            "{id}: {:.3} m inside {outer} m, {:.3} m outside {inner} m",
            found.0, found.1
        );
        if (found.0 - corner).abs() > 0.01 || (found.1 - side).abs() > 0.01 {
            failures.push(format!("{id}: {found:.3?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Two of those diagrams label the clear space that they leave from the inner circle:
/// (vehicle id, that circle, the clear space, how far outside it the inner side
/// passes), in metres. The radius of the wheel, which governs, puts the car 5 cm
/// farther out, and the fire appliance, 34 cm: its diagram contradicts its own label,
/// and draws the inner side where the model passes, to 2 cm. The gaps stay in sight
/// here.
const BEYOND_THE_LABELLED_CLEARANCE: [(&str, f64, f64, f64); 2] = [
    ("hk-tpdm-automovil", 3.60, 0.38, 0.05),
    ("hk-tpdm-bomberos", 6.10, 0.60, 0.34),
];

#[test]
fn two_inner_sides_leave_more_than_the_labelled_clearance() {
    for (id, circle, clearance, beyond) in BEYOND_THE_LABELLED_CLEARANCE {
        let v = vehicle(id);
        let (_, inner) = steady_radii(&v, v.min_front_axle_radius());
        let gap = inner - circle - clearance;
        println!("{id}: {gap:.3} m beyond the {clearance} m of its diagram");
        assert!((gap - beyond).abs() < 0.01, "{id}: {gap:.3} m");
    }
}

/// Diagram 2.2.3.5 also draws the path of the inner rear wheel of the
/// semi-trailer, Ø 7,6 m. Its front corner, 600 mm inside the outer circle,
/// asks for a smaller angle than the circle of the wheel, and the library takes
/// the smaller: in the 180° turn that wheel passes these metres outside its
/// path.
const CONTAINER_INNER_UNREACHED: f64 = 0.33;

#[test]
fn the_semitrailer_wheel_passes_outside_the_path_of_its_diagram() {
    let t = minimum_turn("hk-tpdm-contenedor");
    println!("inner rear wheel {:.3} m against 3.80 m", t.inner_wheel);
    assert!(
        (t.inner_wheel - 3.80 - CONTAINER_INNER_UNREACHED).abs() < 0.01,
        "{:.3}",
        t.inner_wheel
    );
}
