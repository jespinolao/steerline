//! The design vehicles of a standard against the table that defines them:
//! their dimensions and heights, the axles of their side view and the king
//! pin of their semi-trailer. Shared by kozorei.rs, gujo.rs, jtg_d20.rs,
//! sct.rs, dnit.rs, austroads.rs, rts18.rs, vgu.rs, vayla.rs, wrd31.rs,
//! n100.rs, motc.rs, vejregler.rs, tpdm.rs, rdm13.rs and bc_supplement.rs.

use steerline_engine::side_view::{side_view, straight_length, Stroke};

use super::vehicle;

/// One design vehicle as its standard gives it: (id, its row in the table,
/// overall length, width of each unit, height of each unit, the drawn axles
/// in metres from the front, and the hitches in metres from the front).
pub struct Design {
    pub id: &'static str,
    pub row: &'static str,
    pub length: f64,
    pub widths: &'static [f64],
    pub heights: &'static [f64],
    pub axles: &'static [f64],
    pub hitches: &'static [f64],
}

/// Half a millimetre, in metres.
pub const MM: f64 = 0.0005;

/// Each vehicle's name ends with its standard (`suffix`), its class is its
/// row of the table, a source quotes that row, and it keeps the table's
/// length, widths and heights.
pub fn assert_keeps_its_table(designs: &[Design], suffix: &str) {
    for d in designs {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(suffix), "{}: {}", d.id, v.name);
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

/// The side view draws each vehicle's axles where `axles` puts them, from
/// the front.
pub fn assert_side_view_axles(designs: &[Design]) {
    for d in designs {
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

/// The outer face of every wheel stands `inside` metres inside the side of
/// its unit: 0,0 where the figures draw it at the side. The logs of a logging
/// truck have no wheels: they rest on the trailer that follows them.
pub fn assert_wheels_at_the_sides(d: &Design, inside: f64) {
    for u in vehicle(d.id).units.iter().filter(|u| !u.is_load()) {
        for axle in u.steer_axle.iter().chain([&u.rear_axle]) {
            let gap = (u.width - axle.track - axle.tyre_width) / 2.0;
            assert!((gap - inside).abs() < MM, "{}: {gap:.3} m", d.id);
        }
    }
}

/// Each towing unit carries the king pin over its rear axle, the towed
/// unit's axle runs `towed` metres behind it, and the king pins stand where
/// `hitches` puts them, from the front.
pub fn assert_king_pins_over_the_rear_axle(designs: &[Design], towed: f64) {
    for d in designs {
        for pair in vehicle(d.id).units.windows(2) {
            assert_eq!(pair[0].hitch_from_rear_axle, Some(0.0), "{}", d.id);
            assert_eq!(pair[1].towed_from_hitch, Some(towed), "{}", d.id);
        }
    }
    assert_couplings(designs);
}

/// Each towed unit hangs where `hitches` puts its king pin or coupling, from
/// the front.
pub fn assert_couplings(designs: &[Design]) {
    for d in designs {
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
