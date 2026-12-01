//! Spain's seven design vehicles against their documents: the dimensions of
//! Table A3.1 of the Norma 3.1-IC (Orden FOM/273/2016, BOE núm. 55, p.
//! 17884), the side views of the templates of the Guía de nudos viarios
//! (Orden Circular 32/12, Figs. 2.3-B to 2.3-H, pp. 31–37) and, where the
//! two give different heights, the larger. Their turning radius, at the
//! centre of the steering axle (Table 2.3-D), is checked in
//! tests/published_radius.rs.

use steerline_engine::library::builtin;
use steerline_engine::side_view::{side_view, straight_length, Stroke};
use steerline_engine::Vehicle;

/// One design vehicle as its documents give it: (id, overall length,
/// width of each unit, height of each unit, the drawn axles in metres from
/// the front, and the hitches in metres from the front).
struct Design {
    id: &'static str,
    length: f64,
    widths: &'static [f64],
    heights: &'static [f64],
    axles: &'static [f64],
    hitches: &'static [f64],
}

/// Table A3.1: front overhang, then each «distancia entre ejes» N.º 1 to 4,
/// and «posición del pivote» from the axle ahead of it. Heights: Table A3.1
/// of the 3.1-IC, or Table 2.3-A of the Guía (p. 27) where it is larger:
/// 4,20 m in the buses, 4,50 m in the boxes. The car has none in either: its
/// height is measured on the side view of Fig. 2.3-B.
const DESIGNS: [Design; 7] = [
    Design {
        id: "es31ic-turismo",
        length: 4.80,
        widths: &[1.80],
        heights: &[1.62],
        axles: &[1.00, 3.80],
        hitches: &[],
    },
    Design {
        id: "es31ic-furgon",
        length: 6.35,
        widths: &[2.05],
        heights: &[2.76],
        axles: &[0.95, 4.95],
        hitches: &[],
    },
    Design {
        id: "es31ic-autobus-rigido",
        length: 15.00,
        widths: &[2.55],
        heights: &[4.20],
        axles: &[2.65, 10.10, 11.50],
        hitches: &[],
    },
    Design {
        id: "es31ic-autobus-articulado",
        length: 18.75,
        widths: &[2.55, 2.55],
        heights: &[4.20, 4.20],
        axles: &[2.75, 8.90, 16.10],
        hitches: &[10.90],
    },
    Design {
        id: "es31ic-camion-ligero",
        length: 10.55,
        widths: &[2.55],
        heights: &[4.50],
        axles: &[1.40, 7.65],
        hitches: &[],
    },
    Design {
        id: "es31ic-vehiculo-articulado",
        length: 16.50,
        widths: &[2.44, 2.55],
        heights: &[2.79, 4.50],
        axles: &[1.40, 5.30, 10.95, 12.25, 13.55],
        hitches: &[4.60],
    },
    Design {
        id: "es31ic-tren-de-carretera",
        length: 18.75,
        widths: &[2.45, 2.55],
        heights: &[4.50, 4.50],
        axles: &[1.40, 6.40, 7.80, 14.50, 15.80],
        hitches: &[9.20],
    },
];

const MM: f64 = 0.0005;

fn vehicle(id: &str) -> Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the library"))
}

#[test]
fn the_design_vehicles_keep_the_lengths_widths_and_heights_of_their_documents() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(" (3.1-IC)"), "{}: {}", d.id, v.name);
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

/// The axles of the side view, from the front, are those of Table A3.1:
/// a group's axles at its own spacing around the equivalent axle.
#[test]
fn the_side_views_draw_the_axles_of_table_a3_1() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut drawn: Vec<f64> = side_view(&v)
            .strokes
            .iter()
            .filter_map(|stroke| match *stroke {
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } if (y - radius).abs() < 1e-9 => Some(x),
                _ => None,
            })
            .collect();
        drawn.sort_by(f64::total_cmp);
        drawn.dedup_by(|a, b| (*a - *b).abs() < MM);
        assert_eq!(drawn.len(), d.axles.len(), "{}: {drawn:?}", d.id);
        for (x, expected) in drawn.iter().zip(d.axles) {
            assert!((x - expected).abs() < MM, "{}: {drawn:?}", d.id);
        }
    }
}

/// Each hitch, from the front, is where «posición del pivote» puts it:
/// the bus joint 2,00 m behind its middle axle, the fifth wheel 0,70 m
/// ahead of the tractor's axle and the drawbar coupling 1,40 m behind the
/// truck's last axle. (The towed units' axles are checked in the side
/// views, by `the_side_views_draw_the_axles_of_table_a3_1`.)
#[test]
fn the_hitches_are_at_the_pivot_of_table_a3_1() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut hitches = Vec::new();
        let mut front = 0.0;
        for pair in v.units.windows(2) {
            let (lead, towed) = (&pair[0], &pair[1]);
            let hitch = front + lead.rear_axle.position + lead.hitch_from_rear_axle.unwrap();
            hitches.push(hitch);
            // The towed unit's front overhang is how far its front sits
            // ahead of the hitch (negative: behind it).
            front = hitch - towed.front_overhang;
        }
        assert_eq!(hitches.len(), d.hitches.len(), "{}", d.id);
        for (x, expected) in hitches.iter().zip(d.hitches) {
            assert!((x - expected).abs() < MM, "{}: {hitches:?}", d.id);
        }
    }
}
