//! Japan's four design vehicles (設計車両) against their ordinance: the
//! dimensions of the table of art. 4, paragraph 2, of the 道路構造令
//! (昭和45年政令第320号), and its heights, with the larger one of the
//! semi-trailer (4,1 m on the 重要物流道路). The ordinance gives one 軸距 per
//! vehicle, so each unit has a single rear axle; the semi-trailer's king pin
//! is over the tractor's rear axle (a declared assumption). Their turning
//! radius, at the centre of the outer front tyre, is checked in
//! tests/published_radius.rs.

use steerline_engine::library::builtin;
use steerline_engine::side_view::{side_view, straight_length, Stroke};
use steerline_engine::Vehicle;

/// One design vehicle as its ordinance gives it: (id, its row in the table,
/// overall length, width of each unit, height of each unit, the drawn
/// axles in metres from the front, and the hitches in metres from the
/// front).
struct Design {
    id: &'static str,
    row: &'static str,
    length: f64,
    widths: &'static [f64],
    heights: &'static [f64],
    axles: &'static [f64],
    hitches: &'static [f64],
}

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

const MM: f64 = 0.0005;

fn vehicle(id: &str) -> Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the library"))
}

#[test]
fn the_design_vehicles_keep_the_lengths_widths_and_heights_of_article_4() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(" (道路構造令)"), "{}: {}", d.id, v.name);
        assert_eq!(v.class, d.row, "{}", d.id);
        assert!(
            v.sources
                .iter()
                .any(|s| s.locator.contains(&format!("«{}»", d.row))),
            "{}: no source quotes its row «{}»",
            d.id,
            d.row
        );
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

/// The axles of the side view, from the front, are those of the table: the
/// ordinance gives no group of axles.
#[test]
fn the_side_views_draw_the_axles_of_the_table() {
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

/// The king pin sits over the tractor's rear axle, 1,3 + 4 m from the
/// front: there 前軸距 and the tractor's wheelbase are the same 4 m, and
/// 後軸距 runs 9 m from it to the trailer's axle.
#[test]
fn the_king_pin_is_over_the_tractors_rear_axle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut hitches = Vec::new();
        let mut front = 0.0;
        for pair in v.units.windows(2) {
            let (lead, towed) = (&pair[0], &pair[1]);
            assert_eq!(lead.hitch_from_rear_axle, Some(0.0), "{}", d.id);
            let hitch = front + lead.rear_axle.position + lead.hitch_from_rear_axle.unwrap();
            hitches.push(hitch);
            assert_eq!(towed.towed_from_hitch, Some(9.0), "{}", d.id);
            front = hitch - towed.front_overhang;
        }
        assert_eq!(hitches.len(), d.hitches.len(), "{}", d.id);
        for (x, expected) in hitches.iter().zip(d.hitches) {
            assert!((x - expected).abs() < MM, "{}: {hitches:?}", d.id);
        }
    }
}
