//! The REDEVU design vehicles (láminas 2.02.402 A–H) against the other
//! radii their sheets print: the outer path of the front bumper («max») and
//! the innermost path («min», the smaller one). Each vehicle's `max_steer` is
//! derived from the sheet's outer front wheel radius (tests/published_radius.rs);
//! here the rest of the footprint at full lock must be at least as wide as
//! the sheet's: the outer path not inside it and the inner path not outside
//! it, by more than `SLACK`. The tractor-semitrailer (lámina G) never
//! reaches a steady turn on its sheet: it is held to the U-turn the sheet
//! draws, as the AASHTO semitrailers are (tests/aashto.rs).

mod common;

use std::f64::consts::PI;

use steerline_engine::kinematics::simulate;
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::{sweep, unit_outline};

/// (vehicle id, outer front bumper radius, innermost radius), in metres,
/// as printed on the sheet.
const SHEET: [(&str, f64, f64); 7] = [
    ("redevu-auto-468", 7.94, 5.32),
    ("redevu-auto-579", 7.78, 4.37),
    ("redevu-bus-interurbano", 14.59, 8.43),
    ("redevu-camion-2-ejes", 13.28, 8.63),
    ("redevu-bus-clase-a", 12.06, 7.29),
    ("redevu-bus-clase-b", 14.6, 7.75),
    ("redevu-bus-articulado-clase-c", 13.52, 6.46),
];

/// Outer and inner radius of the swept footprint at full lock, once steady.
fn steady_radii(id: &str) -> (f64, f64) {
    let v = builtin().into_iter().find(|v| v.id == id).unwrap();
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 8.0 * PI,
        }],
    };
    let frames = simulate(&v, &path, 0.01);
    let sw = sweep(&v, &frames, 5.0);
    let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - radius);
    let from = frames
        .iter()
        .position(|f| f.s > 6.0 * PI * radius)
        .expect("path long enough");
    let mut outer: f64 = 0.0;
    let mut inner = f64::INFINITY;
    for f in &frames[from..] {
        for (u, pose) in v.units.iter().zip(&f.units) {
            for p in unit_outline(u, pose) {
                let r = from_centre(&p);
                outer = outer.max(r);
                inner = inner.min(r);
            }
        }
    }
    // The innermost point is a wheel's inner edge, which these files put at
    // the body side; the traces follow each tyre's outer edge, so both sides.
    for trace in &sw.wheels {
        for p in &trace[from..] {
            inner = inner.min(from_centre(p));
        }
    }
    (outer, inner)
}

/// On the slack side only: how far the model's outer path may fall inside
/// the sheet's, or its inner path outside it, in metres.
const SLACK: f64 = 0.03;

/// Lámina 2.02.402C prints its radii 0,12 to 0,20 m below its own drawing
/// (rueda delantera exterior 13,48 drawn at 13,60; parachoque 14,59 drawn at
/// 14,75; línea interior 8,43 drawn at 8,55 to 8,63). Calibrated to the
/// printed 13,48, the model's innermost line falls at 8,53 m: 0,10 m outside
/// the printed 8,43 (narrower), inside the drawn 8,55. Stated in the
/// vehicle's file and in docs/fuentes-vehiculos-norma.md; allowed here only.
const INTERURBANO_INNER_ALLOWANCE: f64 = 0.11;

#[test]
fn at_full_lock_the_footprint_is_at_least_as_wide_as_the_sheet() {
    let mut failures = Vec::new();
    for (id, sheet_outer, sheet_inner) in SHEET {
        let (outer, inner) = steady_radii(id);
        let inner_slack = if id == "redevu-bus-interurbano" {
            INTERURBANO_INNER_ALLOWANCE
        } else {
            SLACK
        };
        if outer < sheet_outer - SLACK {
            failures.push(format!(
                "{id}: outer path {outer:.3} m inside the sheet's {sheet_outer} m"
            ));
        }
        if inner > sheet_inner + inner_slack {
            failures.push(format!(
                "{id}: inner path {inner:.3} m outside the sheet's {sheet_inner} m"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Lámina 2.02.402G, tractor-semitrailer (WB-15): (vehicle id, outer front
/// bumper radius «14,0 max», innermost radius «5,87 min»), in metres. The
/// sheet draws a straight approach, a U-turn and a straight exit.
const SEMITRAILER: (&str, f64, f64) = ("redevu-tracto-semirremolque", 14.0, 5.87);

/// The trailer's wheels are opened just enough for the model's inner path to
/// pass through the sheet's or inside it (the vehicle's file says by how
/// much): never outside it, and at most this far inside, in metres.
const INNER_FIT: f64 = 0.003;

#[test]
fn the_semitrailer_u_turn_is_at_least_as_wide_as_the_sheet() {
    let (id, sheet_outer, sheet_inner) = SEMITRAILER;
    let t = common::minimum_turn(id);
    println!(
        "{id}: CTR {:.3} m, inner {:.4} m, outer {:.3} m, articulation {:.2}°",
        t.centreline, t.inner, t.outer, t.articulation
    );
    let mut failures = Vec::new();
    if t.outer < sheet_outer - SLACK {
        failures.push(format!(
            "{id}: outer path {:.3} m inside the sheet's {sheet_outer} m",
            t.outer
        ));
    }
    if t.inner > sheet_inner {
        failures.push(format!(
            "{id}: inner path {:.4} m outside the sheet's {sheet_inner} m",
            t.inner
        ));
    } else if common::rear_track_opened(id) && t.inner < sheet_inner - INNER_FIT {
        failures.push(format!(
            "{id}: trailer wheels opened, but the inner path {:.4} m is more than {INNER_FIT} m inside the sheet's {sheet_inner} m",
            t.inner
        ));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Inside the even-odd region of `rings`, or within 5 mm of an edge.
fn covered(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> bool {
    let mut inside = false;
    let mut nearest = f64::INFINITY;
    for ring in rings {
        let n = ring.len();
        for k in 0..n {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            if (a.0 > p.0) != (b.0 > p.0) && a.1 + (p.0 - a.0) * (b.1 - a.1) / (b.0 - a.0) > p.1 {
                inside = !inside;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            nearest = nearest.min((a.0 + t * dx - p.0).hypot(a.1 + t * dy - p.1));
        }
    }
    inside || nearest <= 0.005
}

/// On a drive shorter than the bellows, no body ever passes over it: its
/// pivot and both sides, at the start, must still be inside the footprint.
#[test]
fn the_bellows_is_covered_even_before_the_bus_moves_over_it() {
    let v = builtin()
        .into_iter()
        .find(|v| v.id == "redevu-bus-articulado-clase-c")
        .unwrap();
    let hitch = v.units[0].hitch_from_rear_axle.unwrap();
    for length in [0.05, 0.5, 1.0] {
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Straight { length }],
        };
        let frames = simulate(&v, &path, 0.05);
        let sw = sweep(&v, &frames, 5.0);
        let first = &frames[0].units[0];
        let pivot = (first.axle.0 - hitch, first.axle.1);
        for p in [pivot, (pivot.0, 1.2), (pivot.0, -1.2)] {
            assert!(
                covered(&sw.body, p),
                "recorrido de {length} m: {p:?} fuera de la huella"
            );
        }
    }
}

/// The articulated bus's bellows (1,22 m between the two bodies of the sheet,
/// its pivot in the middle) stays inside the drawn footprint on an S-curve at
/// full lock: its four corners and the chords between them.
#[test]
fn the_bellows_of_the_articulated_bus_is_inside_the_footprint() {
    let v = builtin()
        .into_iter()
        .find(|v| v.id == "redevu-bus-articulado-clase-c")
        .unwrap();
    let radius = v.min_front_axle_radius();
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: 25.0 },
            Segment::Arc {
                radius,
                sweep: PI / 2.0,
            },
            Segment::Arc {
                radius,
                sweep: -PI / 2.0,
            },
            Segment::Straight { length: 25.0 },
        ],
    };
    let frames = simulate(&v, &path, 0.05);
    let sw = sweep(&v, &frames, 5.0);
    let (half_gap, half_width) = (0.61, 2.59 / 2.0);
    let hitch = v.units[0].hitch_from_rear_axle.unwrap();
    for f in &frames {
        let (lead, trail) = (&f.units[0], &f.units[1]);
        let (lc, ls) = (lead.heading.cos(), lead.heading.sin());
        let pivot = (lead.axle.0 - hitch * lc, lead.axle.1 - hitch * ls);
        let face = |heading: f64, along: f64| {
            let (c, s) = (heading.cos(), heading.sin());
            let centre = (pivot.0 + along * c, pivot.1 + along * s);
            [
                (centre.0 - half_width * s, centre.1 + half_width * c),
                (centre.0 + half_width * s, centre.1 - half_width * c),
            ]
        };
        let [la, lb] = face(lead.heading, half_gap);
        let [ta, tb] = face(trail.heading, -half_gap);
        for (a, b) in [(la, ta), (lb, tb), (la, lb), (ta, tb)] {
            for k in 0..=20 {
                let t = k as f64 / 20.0;
                let p = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                if !covered(&sw.body, p) {
                    let last = frames.last().unwrap().s;
                    let lead_front = v.units[0].rear_axle.position;
                    panic!(
                        "fuelle fuera de la huella en s = {:.2} m de {last:.2}, punto {p:?}, t = {t}, eje {:?}, rumbo {:.3}/{:.3}, frente {lead_front}",
                        f.s, lead.axle, lead.heading, trail.heading
                    );
                }
            }
        }
    }
}
