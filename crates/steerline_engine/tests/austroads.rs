//! Australia's design vehicles against Austroads' Design Vehicles and
//! Turning Path Templates Guide (AP-G34-23, 2023): the dimensions of its
//! Figures 2.1 to 2.12, the axles and couplings those figures draw, and the
//! articulation limit of its software parameters (§3.5). Their turning
//! radius, the smallest of each vehicle's own templates (Appendix A), at the
//! outer edge of the outer front tyre, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design, MM,
};
use common::{minimum_turn_of, vehicle};
use steerline_engine::side_view::straight_length;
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
    assert_couplings(&DESIGNS);
}

/// From its king pin to the centre of its triaxle, the first semi-trailer of the
/// 26 m B-double by Table C19.1 of the *Guide to Road Design*, Part 3 (AGRD03-26,
/// June 2026, p. 383), in metres, and the length that the whole would then have.
const FIRST_TRAILER_BY_THE_TABLE: (f64, f64) = (8.5, 26.45);

/// How much shorter that distance is in Figure 2.10, whose dimensions add up to the
/// 26,00 m that it prints and which the library takes, and how much farther from the
/// centre the inner side of the B-double passes for it in the 180° turn, in metres.
/// The gap stays in sight here.
const FIRST_TRAILER_SHORTER: (f64, f64) = (0.45, 0.43);

/// The 26 m B-double takes the first semi-trailer of its figure, not the longer one
/// of the table, with which it would sweep more.
#[test]
fn the_26_m_b_double_takes_the_first_semi_trailer_of_its_figure() {
    let (towed, length) = FIRST_TRAILER_BY_THE_TABLE;
    let (shorter, farther) = FIRST_TRAILER_SHORTER;
    let ours = vehicle("au-austroads-bitren-26");
    let mut by_the_table = ours.clone();
    let trailer = &mut by_the_table.units[1];
    let here = trailer.towed_from_hitch.unwrap();
    assert!((towed - here - shorter).abs() < MM, "{here} m");
    trailer.towed_from_hitch = Some(towed);
    trailer.rear_axle.position += towed - here;
    trailer.length += towed - here;
    let long = straight_length(&by_the_table);
    assert!((long - length).abs() < MM, "{long} m");
    let [here, there] = [&ours, &by_the_table].map(|v| minimum_turn_of(v).inner);
    println!("inner side {here:.3} m, and {there:.3} m by the table");
    assert!(
        (here - there - farther).abs() < 0.01,
        "{here:.3} and {there:.3} m"
    );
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
