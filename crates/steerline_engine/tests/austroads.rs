//! Australia's design vehicles against Austroads' Design Vehicles and
//! Turning Path Templates Guide (AP-G34-23, 2023): the dimensions of its
//! Figures 2.1 to 2.12, the axles and couplings those figures draw, and the
//! articulation limit of its software parameters (§3.5). Their turning
//! radius, the smallest of each vehicle's own templates (Appendix A), at the
//! outer edge of the outer front tyre, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_keeps_its_table, assert_side_view_axles, Design, MM};
use common::vehicle;
use steerline_engine::Variant;

/// Each vehicle as the guide gives it: `row`, its name in §2.1 (p. 3) and
/// Appendix A (pp. 19 and 20); the overall length; the width of each unit
/// (2,50 m, the car's 1,94 m and the long semi-trailer's 3,00 m); the heights,
/// which the guide does not give, by the maintainer's rule of 2026-12-21:
/// those of real vehicles of each class on their makers' sheets (Freighter's
/// semi-trailers, 4,3 m, also on the prime movers, and Snowy River's SRT-22
/// caravan, 3,18 m, on the car's trailer), else those of design documents of
/// the region, rounded up to the centimetre (the 2,20 m of the B99 car, of
/// the same plan as the guide's car, and Auckland Transport's for its 8,3 m
/// and 12,6 m trucks, 14,5 m coach and 19,0 m articulated bus), and the
/// 1,25 m fifth wheel of the A-double's dolly, as on the library's other
/// dollies; the drawn axles from the front, and the king pins and couplings
/// from the front. The figures give
/// every axle spacing: 1,00 m on the car's trailer, 1,40 m on the
/// articulated bus and on the B-triple's prime mover, 1,25 m on the
/// B-triple's triples and 1,30 m on every other group.
const DESIGNS: [Design; 12] = [
    Design {
        id: "au-austroads-automovil",
        row: "Passenger vehicle (5.2 m)",
        length: 5.20,
        widths: &[1.94],
        heights: &[2.2],
        axles: &[0.95, 4.0],
        hitches: &[],
    },
    Design {
        id: "au-austroads-automovil-remolque",
        row: "Passenger vehicle towing trailer (17.6 m)",
        length: 17.60,
        widths: &[1.94, 2.5],
        heights: &[2.2, 3.18],
        axles: &[0.95, 4.0, 13.4, 14.4],
        hitches: &[5.4],
    },
    Design {
        id: "au-austroads-vehiculo-servicio",
        row: "Service vehicle (8.8 m)",
        length: 8.80,
        widths: &[2.5],
        heights: &[3.48],
        axles: &[1.5, 6.5],
        hitches: &[],
    },
    Design {
        id: "au-austroads-camion-bus-rigido",
        row: "Single unit truck/bus (12.5 m)",
        length: 12.50,
        widths: &[2.5],
        heights: &[4.25],
        axles: &[2.2, 8.4, 9.7],
        hitches: &[],
    },
    Design {
        id: "au-austroads-bus-rigido-largo",
        row: "Long rigid bus (14.5 m)",
        length: 14.50,
        widths: &[2.5],
        heights: &[3.89],
        axles: &[2.6, 10.35, 11.65],
        hitches: &[],
    },
    Design {
        id: "au-austroads-bus-articulado",
        row: "Articulated bus (19 m)",
        length: 19.00,
        widths: &[2.5, 2.5],
        heights: &[3.31, 3.31],
        axles: &[2.6, 8.1, 9.5, 16.5],
        hitches: &[11.5],
    },
    Design {
        id: "au-austroads-semirremolque",
        row: "Prime mover and semi-trailer (19 m)",
        length: 19.00,
        widths: &[2.5, 2.5],
        heights: &[4.3, 4.3],
        axles: &[1.6, 6.25, 7.55, 14.9, 16.2, 17.5],
        hitches: &[6.7],
    },
    Design {
        id: "au-austroads-semirremolque-largo",
        row: "Prime mover and long semi-trailer (25 m)",
        length: 25.00,
        widths: &[2.5, 3.0],
        heights: &[4.3, 4.3],
        axles: &[1.6, 6.35, 7.65, 19.2, 20.5, 21.8],
        hitches: &[6.6],
    },
    Design {
        id: "au-austroads-bitren-25",
        row: "B-double (25 m)",
        length: 25.00,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.3, 4.3, 4.3],
        axles: &[1.0, 4.35, 5.65, 11.4, 12.7, 14.0, 20.8, 22.1, 23.4],
        hitches: &[4.6, 12.7],
    },
    Design {
        id: "au-austroads-bitren-26",
        row: "B-double (26 m)",
        length: 26.00,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.3, 4.3, 4.3],
        axles: &[1.4, 5.25, 6.55, 12.65, 13.95, 15.25, 21.8, 23.1, 24.4],
        hitches: &[5.9, 13.95],
    },
    Design {
        id: "au-austroads-tren-tipo-1",
        row: "A-double (Type I road train) (36.2 m)",
        length: 36.20,
        widths: &[2.5, 2.5, 2.5, 2.5],
        heights: &[4.3, 4.3, 1.25, 4.3],
        axles: &[
            1.6, 6.45, 7.75, 15.0, 16.3, 17.6, 23.25, 24.55, 32.1, 33.4, 34.7,
        ],
        hitches: &[6.8, 18.9, 23.9],
    },
    Design {
        id: "au-austroads-tritren",
        row: "B-triple (35.4 m)",
        length: 35.40,
        widths: &[2.5, 2.5, 2.5, 2.5],
        heights: &[4.3, 4.3, 4.3, 4.3],
        axles: &[
            1.5, 5.8, 7.2, 13.45, 14.7, 15.95, 21.75, 23.0, 24.25, 31.15, 32.4, 33.65,
        ],
        hitches: &[6.5, 14.8, 23.1],
    },
];

/// Each name ends with «(Austroads)», each class is its name in the guide,
/// and each vehicle keeps the guide's length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_guides_figures() {
    assert_keeps_its_table(&DESIGNS, " (Austroads)");
}

/// The side views draw the axles where the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its figure puts its king pin or coupling:
/// ahead of the centre of the prime mover's tandem or over it, over the
/// centre of the B-doubles' first triple, 0,10 m behind the centre of the
/// B-triple's first two triples, 2,60 m behind the A-double's first triple,
/// on the centre of its dolly's tandem, 1,40 m behind the car's rear axle and
/// 2,70 m behind the centre of the articulated bus's tandem.
#[test]
fn the_couplings_are_where_the_figures_put_them() {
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

/// Every articulated vehicle stops each articulation at the guide's 70°
/// (§3.5, p. 14), rounded down to six decimals of a radian; a rigid one has
/// none.
#[test]
fn every_articulation_stops_at_the_guides_seventy_degrees() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        match v.max_articulation {
            Some(max) => {
                assert!(v.units.len() > 1, "{}", d.id);
                let limit = 70f64.to_radians();
                assert!(max <= limit && limit - max < 1e-6, "{}: {max}", d.id);
            }
            None => assert_eq!(v.units.len(), 1, "{}", d.id),
        }
    }
}

/// As design vehicles of a standard, their sources are the standard's
/// (`Variant::Standard`), not an Australian sheet: the ADR 43/04 circle
/// (tests/adr_43.rs) is for the road vehicles with an Australian sheet, and
/// the A-double and the B-triple, whose 15 m templates put the outer edge of
/// their prime movers' outer front tyre on a 30 m circle, stay out of it.
#[test]
fn the_design_vehicles_stay_out_of_the_adr_43_check() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(
            v.sources.iter().all(|s| s.variant == Variant::Standard),
            "{}",
            d.id
        );
    }
}
