//! Brazil's design vehicles (veículos de projeto) against DNIT's manual of
//! urban through-roads (IPR 740, Manual de projeto geométrico de travessias
//! urbanas, 2010): the dimensions of Tabela 25 and of Figuras 46 to 60, the
//! axles and king pins those figures draw, the radius of the centre of the
//! front axle (RED) and the 180° turn they trace. Their turning radius, at
//! the outer edge of the outer front tyre, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_keeps_its_table, assert_side_view_axles, Design, MM};
use common::{minimum_turn, rear_track_opened, vehicle};

/// Each vehicle as the manual gives it: `row`, its row in Tabela 25 (p. 179);
/// the overall length; the width of each unit (the figures' 2,49 m on the
/// tractors, the table's 2,60 m elsewhere); the heights (the legal 4,40 m,
/// «incluída a carga», p. 175, and the cegonheiros' 4,95 m, p. 176; the
/// VP's, which the manual does not give, that of the REDEVU car of the same
/// plan); the drawn axles from the front, and the king pins from the front.
/// The figures give the axle spacings of the OR's tandem (1,22 m), of the
/// CG's semi-trailer (1,25 m) and of the first semi-trailer of the BT7
/// (1,25 m), the BT9 and the BTL (1,24 m), whose second king pin stands over
/// its last axle; the other groups are assumed the same (1,25 m on the
/// tandems, 1,24 m on the triples).
const DESIGNS: [Design; 9] = [
    Design {
        id: "br-dnit-vp",
        row: "Veículo leve (VP)",
        length: 5.80,
        widths: &[2.10],
        heights: &[1.923],
        axles: &[0.90, 4.30],
        hitches: &[],
    },
    Design {
        id: "br-dnit-co",
        row: "Cam./Ônibus conv. (CO)",
        length: 9.10,
        widths: &[2.60],
        heights: &[4.40],
        axles: &[1.20, 7.30],
        hitches: &[],
    },
    Design {
        id: "br-dnit-o",
        row: "Ônibus urbano longo (O)",
        length: 12.20,
        widths: &[2.60],
        heights: &[4.40],
        axles: &[2.10, 9.70],
        hitches: &[],
    },
    Design {
        id: "br-dnit-or",
        row: "Ônibus rodoviário (OR)",
        length: 14.00,
        widths: &[2.60],
        heights: &[4.40],
        axles: &[1.87, 10.05, 11.27],
        hitches: &[],
    },
    Design {
        id: "br-dnit-ca",
        row: "Carreta (CA)",
        length: 18.60,
        widths: &[2.49, 2.60],
        heights: &[4.40, 4.40],
        axles: &[0.91, 4.72, 13.16, 14.40, 15.64],
        hitches: &[4.72],
    },
    Design {
        id: "br-dnit-bt7",
        row: "Bitrem de 7 eixos (BT7)",
        length: 19.80,
        widths: &[2.49, 2.60, 2.60],
        heights: &[4.40, 4.40, 4.40],
        axles: &[1.495, 5.0225, 6.2725, 11.65, 12.90, 16.875, 18.125],
        hitches: &[5.285, 12.90],
    },
    Design {
        id: "br-dnit-cg",
        row: "Cegonheiro (CG)",
        length: 22.40,
        widths: &[2.49, 2.60],
        heights: &[4.95, 4.95],
        axles: &[1.495, 5.045, 18.15, 19.40],
        hitches: &[4.735],
    },
    Design {
        id: "br-dnit-bt9",
        row: "Bitrem de 9 eixos (BT9)",
        length: 25.00,
        widths: &[2.49, 2.60, 2.60],
        heights: &[4.40, 4.40, 4.40],
        axles: &[
            1.495, 5.2475, 6.4975, 12.945, 14.185, 15.425, 21.825, 23.065, 24.305,
        ],
        hitches: &[5.645, 15.425],
    },
    Design {
        id: "br-dnit-btl",
        row: "Bitrem longo/ Rodotr. (BTL)",
        length: 30.00,
        widths: &[2.49, 2.60, 2.60],
        heights: &[4.40, 4.40, 4.40],
        axles: &[
            1.495, 5.2475, 6.4975, 15.296, 16.536, 17.776, 25.898, 27.138, 28.378,
        ],
        hitches: &[5.645, 17.776],
    },
];

/// Each name ends with «(DNIT)», each class is its row of Tabela 25, and
/// each vehicle keeps the manual's length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_manuals_table() {
    assert_keeps_its_table(&DESIGNS, " (DNIT)");
}

/// The side views draw the axles where the figures put them, with the
/// spacings assumed where the figures give none (`DESIGNS`).
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each semi-trailer hangs where its figure puts its king pin: ahead of the
/// tractor's drive axle, or of the centre of its tandem, on the CG, the BT7,
/// the BT9 and the BTL, over it on the CA, and over the last axle of the
/// first semi-trailer of the three B-trains.
#[test]
fn the_king_pins_are_where_the_figures_put_them() {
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

/// (vehicle, RED, «mín» inner radius, «máx» outer radius), in metres, as each
/// figure prints them (Figuras 46 to 60, pp. 186 to 200), to two decimals
/// where Tabela 25 rounds them to one. The RED is the table's where a figure
/// does not print it (VP, CO, O), hides it (BT9) or prints it unreadable (CA,
/// CG). Only the VP, the CO and the O print the outer path of the front
/// overhang.
const FIGURES: [(&str, f64, f64, Option<f64>); 9] = [
    ("br-dnit-vp", 6.40, 4.70, Some(7.90)),
    ("br-dnit-co", 11.50, 8.70, Some(13.40)),
    ("br-dnit-o", 11.50, 7.10, Some(14.40)),
    ("br-dnit-or", 12.50, 7.68, None),
    ("br-dnit-ca", 12.50, 6.15, None),
    ("br-dnit-bt7", 12.50, 6.75, None),
    ("br-dnit-cg", 12.50, 1.56, None),
    ("br-dnit-bt9", 13.60, 4.46, None),
    ("br-dnit-btl", 15.36, 3.93, None),
];

/// How far outside the RED, in metres, the centre of the front axle may
/// turn: the OR's, 0,325 m, is the largest.
const RED_EXCESS: f64 = 0.33;

/// The RED gives each vehicle a larger angle, asin(L / RED), than the radius
/// of the outer front wheel does with the wheel at the model's body side:
/// that radius governs (tests/published_radius.rs), the smaller angle, and
/// the centre of the front axle turns outside the RED, never inside it, and
/// at most `RED_EXCESS` outside.
#[test]
fn the_centre_of_the_front_axle_does_not_turn_inside_the_red() {
    let mut failures = Vec::new();
    for (id, red, _, _) in FIGURES {
        let v = vehicle(id);
        let by_red = (v.wheelbase() / red).asin();
        let t = minimum_turn(id);
        println!(
            "{id}: {:.4}° against the RED's {:.4}°, centre of the front axle {:.4} m against {red} m",
            v.max_steer.to_degrees(),
            by_red.to_degrees(),
            t.centreline
        );
        if v.max_steer >= by_red {
            failures.push(format!("{id}: steers no less than the RED's angle"));
        }
        if t.centreline < red || t.centreline > red + RED_EXCESS {
            failures.push(format!(
                "{id}: centre of the front axle {:.4} m against the RED {red} m",
                t.centreline
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// On the slack side only, in metres: how far the model's outer path may
/// fall inside a figure's «máx», as in tests/aashto.rs.
const SLACK: f64 = 0.03;

/// The semi-trailers of the CA and the CG open their rear wheels just enough
/// for the model's inner path to pass through the figure's or inside it,
/// with the method of the AASHTO tractors: 213 and 114 mm per side, where no
/// other rear wheel of the library opens more than 60 mm, accepted by the
/// maintainer (2026-12-09; each vehicle's file gives the calculation). Never
/// outside it, and at most this far inside, in metres, so that a change
/// shows.
const INNER_FIT: f64 = 0.003;

/// The figures whose inner radius no angle within the published radius of
/// the outer front wheel reaches in the 180° turn, not even the RED's, which
/// would put that wheel inside it (each vehicle's file gives the numbers):
/// how far outside the figure's, in metres, the model's inner path may pass.
/// Opening the rear wheels to reach it would put them 0,52 to 1,51 m beyond
/// the body side. The radius of the wheel governs, by the maintainer's
/// decision (2026-12-09), an exception AGENTS.md declares («The DNIT's
/// figures»), and the difference stays in sight here.
const INNER_UNREACHED: [(&str, f64); 5] = [
    ("br-dnit-o", 0.70),
    ("br-dnit-or", 0.53),
    ("br-dnit-bt7", 0.58),
    ("br-dnit-bt9", 1.42),
    ("br-dnit-btl", 1.52),
];

/// The O's figure prints a «máx» of 14,40 m that its own plan does not reach
/// within the published radius of the outer front wheel: at steady lock its
/// front corner turns at √(R² + 2 L a + a²) = 14,148 m, with a the front
/// overhang. How far inside it, in metres, its outer path may fall, by the
/// same decision (AGENTS.md, «The DNIT's figures»).
const OUTER_UNREACHED: [(&str, f64); 1] = [("br-dnit-o", 0.27)];

/// Turned at full lock, each model traces its figure's 180° turn: its inner
/// path on the figure's «mín» or inside it, the CA and the CG within
/// `INNER_FIT`, those of `INNER_UNREACHED` outside it by no more than their
/// allowance; and its outer front corner on the figure's «máx» or outside
/// it, by at most `SLACK` inside, or the O's allowance.
#[test]
fn each_model_traces_its_figures_turn() {
    let mut failures = Vec::new();
    for (id, _, min, max) in FIGURES {
        let t = minimum_turn(id);
        println!(
            "{id}: inner {:.4} m against {min} m, outer {:.4} m, articulation {:.2}° and {:.2}°",
            t.inner, t.outer, t.articulation, t.last_articulation
        );
        match INNER_UNREACHED.iter().find(|u| u.0 == id) {
            Some(&(_, allowance)) => {
                if t.inner > min + allowance {
                    failures.push(format!(
                        "{id}: inner path {:.4} m more than {allowance} m outside the figure's {min} m",
                        t.inner
                    ));
                } else if t.inner <= min {
                    failures.push(format!(
                        "{id}: inner path {:.4} m reaches the figure's {min} m: drop its allowance",
                        t.inner
                    ));
                }
            }
            None => {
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
        }
        if let Some(max) = max {
            let allowance = OUTER_UNREACHED
                .iter()
                .find(|u| u.0 == id)
                .map_or(SLACK, |u| u.1);
            if t.outer < max - allowance {
                failures.push(format!(
                    "{id}: outer path {:.4} m more than {allowance} m inside the figure's {max} m",
                    t.outer
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
