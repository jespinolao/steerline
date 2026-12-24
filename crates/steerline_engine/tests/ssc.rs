//! Slovakia's design vehicles: seven of the study that its road administration,
//! the Slovenská správa ciest (SSC), published in 2012, *Prejazdové krivky
//! motorových vozidiel* (Rozborová úloha RÚ 3/2012), and the tractor-semitrailer
//! of the TP 73 6102, *Projektovanie ciest* (2024), Tabuľka 18 (p. 46). Their
//! dimensions; the band that each one sweeps in the turn of 140° of the study's
//! templates, read to scale; the band of the tractor-semitrailer on the path that
//! Obrázok 48 a) of the TP draws; and the ring of 12,50 and 5,3 m on which the
//! study bases its turns (p. 8). The radius of the outer front corner on the
//! templates, and that of the centre of the tractor's front axle, are checked in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The heights of the car, the van, the two-axle truck and the two buses are not
/// the printed ones, those of a low sedan, a low roof, a cab and a roof without
/// air conditioning; the TP prints none for its tractor-semitrailer, nor its
/// width. The study gives neither the third axle nor the joint of the
/// articulated bus, nor the coupling of the trailer. Each file says where its
/// figure comes from.
const DESIGNS: [Design; 8] = [
    Design {
        id: "sk-ssc-automovil",
        row: "kategória M1",
        length: 4.57,
        widths: &[1.77],
        heights: &[1.94],
        axles: &[0.91, 3.49],
        hitches: &[],
    },
    Design {
        id: "sk-ssc-furgon",
        row: "kategória N1",
        length: 5.505,
        widths: &[2.0],
        heights: &[2.79],
        axles: &[1.026, 4.326],
        hitches: &[],
    },
    Design {
        id: "sk-ssc-camion-2-ejes",
        row: "kategória N2",
        length: 8.682,
        widths: &[2.286],
        heights: &[4.0],
        axles: &[1.362, 6.177],
        hitches: &[],
    },
    Design {
        id: "sk-ssc-camion-3-ejes",
        row: "kategória N3",
        length: 9.8,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.3, 6.1, 7.5],
        hitches: &[],
    },
    Design {
        id: "sk-ssc-bus",
        row: "kategória M3",
        length: 11.79,
        widths: &[2.53],
        heights: &[3.4],
        axles: &[2.35, 8.53],
        hitches: &[],
    },
    Design {
        id: "sk-ssc-bus-articulado",
        row: "kategória M3 – kĺbový autobus",
        length: 18.75,
        widths: &[2.55, 2.55],
        heights: &[3.4, 3.4],
        axles: &[2.47, 8.65, 15.22],
        hitches: &[11.11],
    },
    Design {
        id: "sk-ssc-camion-remolque",
        row: "kategória N3 prívesová súprava",
        length: 18.75,
        widths: &[2.55, 2.4, 2.4],
        heights: &[4.0, 1.25, 3.5],
        axles: &[1.3, 6.1, 7.5, 12.25, 17.95],
        hitches: &[9.8, 12.25],
    },
    Design {
        id: "sk-ssc-semirremolque",
        row: "Vozidlá s max. dĺžkou 16,5 m - súpravy ťahača s návesom, autobusy s 2, 3 a viac nápravami",
        length: 16.5,
        widths: &[2.55, 2.55],
        heights: &[4.01, 4.01],
        axles: &[1.43, 5.23, 10.92, 12.25, 13.58],
        hitches: &[4.5],
    },
];

/// Each name ends with «(SSC)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (SSC)");
}

/// The side views draw the axles where the standard puts them.
#[test]
fn the_side_views_draw_the_axles_of_the_standard() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its king pin or coupling goes.
#[test]
fn the_couplings_are_where_the_standard_puts_them() {
    assert_couplings(&DESIGNS);
}

/// The outer face of every wheel stands at the side of its unit.
#[test]
fn every_wheel_stands_at_the_side_of_its_unit() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.0);
    }
}

/// The template of 40° of each vehicle of the study, a turn of 140° (pp. 21, 29,
/// 37, 61, 45, 53 and 77), read to scale on its picture, in metres: (id, how wide
/// it draws the body where it runs straight, the widest point of the band that
/// the body sweeps, one pixel).
const TEMPLATES: [(&str, f64, f64, f64); 7] = [
    ("sk-ssc-automovil", 1.79, 3.31, 0.07),
    ("sk-ssc-furgon", 2.31, 3.92, 0.07),
    ("sk-ssc-camion-2-ejes", 2.38, 5.06, 0.09),
    ("sk-ssc-camion-3-ejes", 2.69, 5.77, 0.11),
    ("sk-ssc-bus", 2.96, 6.47, 0.1),
    ("sk-ssc-bus-articulado", 2.64, 7.77, 0.11),
    ("sk-ssc-camion-remolque", 2.67, 7.65, 0.12),
];

/// The models that sweep less than their template draws, and by how much, in
/// metres. The templates draw the bodies wider than the study's own tables, the
/// van by 0,31 m and the trucks by 0,12 to 0,14 m; the car's gap is under two
/// pixels of its picture.
const NARROWER: [(&str, f64); 4] = [
    ("sk-ssc-automovil", 0.12),
    ("sk-ssc-furgon", 0.17),
    ("sk-ssc-camion-3-ejes", 0.22),
    ("sk-ssc-camion-remolque", 0.06),
];

/// The distance from `centre` to the nearest side of any unit of `v` in `frames`.
fn nearest_side(v: &Vehicle, frames: &[Frame], centre: (f64, f64)) -> f64 {
    let mut nearest = f64::INFINITY;
    for f in frames {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(unit, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                let (bx, by) = corners[(i + 1) % corners.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let along = ((centre.0 - ax) * dx + (centre.1 - ay) * dy) / (dx * dx + dy * dy);
                let t = along.clamp(0.0, 1.0);
                nearest = nearest.min((ax + t * dx - centre.0).hypot(ay + t * dy - centre.1));
            }
        }
    }
    nearest
}

/// The widest point of the band that `v` sweeps in the turn of the templates: it
/// comes straight, turns its wheels to the lock before it moves on, as the
/// study's bodies do, runs on its circle until it has turned 140° and leaves
/// straight. From the circle of the outer front corner to the nearest point that
/// any body reaches.
fn band(v: &Vehicle) -> f64 {
    let (lock, radius, approach) = (v.max_steer, v.min_front_axle_radius(), 30.0);
    let turned = |from: f64, to: f64| Segment::Pivot {
        from_steer: from,
        to_steer: to,
        turn: to - from,
    };
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            turned(0.0, lock),
            Segment::Arc {
                radius,
                sweep: 140.0_f64.to_radians(),
            },
            turned(lock, 0.0),
            Segment::Straight { length: approach },
        ],
    };
    let centre = (approach - radius * lock.sin(), radius * lock.cos());
    let front = &v.units[0];
    let corner = (v.min_rear_axle_radius() + front.width / 2.0).hypot(front.rear_axle.position);
    corner - nearest_side(v, &simulate(v, &path, 0.01), centre)
}

/// Each model sweeps the band that its template draws or a wider one, but for
/// the gaps of `NARROWER`.
#[test]
fn each_model_sweeps_the_band_of_its_template() {
    for (id, _, drawn, _) in TEMPLATES {
        let short = drawn - band(&vehicle(id));
        println!("{id}: {short:.3} m less than the {drawn} m drawn");
        match NARROWER.iter().find(|n| n.0 == id) {
            Some(&(_, known)) => assert!((short - known).abs() < 0.01, "{id}: {short:.3} m"),
            None => assert!(short <= 0.0, "{id}: {short:.3} m"),
        }
    }
}

/// With its bodies as wide as its template draws them, no model sweeps less than
/// the template by more than two of its pixels, one for each edge of the band.
#[test]
fn a_model_as_wide_as_drawn_sweeps_the_drawn_band() {
    for (id, width, drawn, pixel) in TEMPLATES {
        let mut v = vehicle(id);
        let wider = width - v.units[0].width;
        for unit in &mut v.units {
            unit.width += wider;
        }
        let short = drawn - band(&v);
        println!("{id}, {width} m wide: {short:.3} m less than drawn");
        assert!(short <= 2.0 * pixel, "{id}: {short:.3} m");
    }
}

/// Obrázok 48 a) of the TP (p. 46), the turn with which it sets the smallest
/// radius of its corners, read to scale with the 16,50 m of the vehicle: the
/// direction in which the centre of the front axle runs, in degrees, every 2 m of
/// the path that the figure draws.
const DIRECTIONS: [f64; 24] = [
    2.6, 2.2, 1.3, 0.4, 0.8, 3.6, 8.7, 15.8, 25.1, 36.4, 49.3, 62.5, 74.7, 85.1, 93.2, 99.0, 102.4,
    103.8, 103.1, 100.8, 97.6, 94.6, 92.2, 89.9,
];

/// The edges of the band of the same figure: (the direction of a line from
/// `FROM`, in degrees, and where it crosses the inner and the outer edge, in
/// metres from that point).
const EDGES: [(f64, f64, f64); 9] = [
    (-90.0, 5.94, 9.67),
    (-75.0, 5.45, 9.72),
    (-60.0, 5.14, 10.06),
    (-40.0, 5.02, 10.73),
    (-20.0, 5.18, 11.52),
    (-5.0, 5.48, 11.92),
    (10.0, 6.03, 12.25),
    (25.0, 7.08, 12.89),
    (40.0, 8.68, 14.25),
];

/// The point from which the edges are read, in metres from the start of the path,
/// which runs along x.
const FROM: (f64, f64) = (10.81, 8.71);

/// One pixel of the figure, in metres: how far apart the edges of the model and
/// those of the figure may be. The widest gap is 9 cm, on the outer edge.
const PIXEL: f64 = 0.10;

/// How much less than the figure the model sweeps at its widest point, in metres:
/// 6,40 m against 6,44 m, less than half a pixel.
const NARROWER_THAN_THE_FIGURE: f64 = 0.04;

/// Driven along the path that the figure draws, the tractor-semitrailer sweeps
/// the band that the figure draws, and so its king pin, its axles and its
/// overhangs are where the TP puts them.
#[test]
fn the_semi_trailer_sweeps_the_band_of_the_figure() {
    let v = vehicle("sk-ssc-semirremolque");
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: DIRECTIONS[0].to_radians(),
        },
        segments: DIRECTIONS
            .windows(2)
            .map(|w| {
                let sweep = (w[1] - w[0]).to_radians();
                Segment::Arc {
                    radius: 2.0 / sweep.abs(),
                    sweep,
                }
            })
            .collect(),
    };
    let frames = simulate(&v, &path, 0.02);
    let (mut widest, mut drawn): (f64, f64) = (0.0, 0.0);
    for (degrees, inner, outer) in EDGES {
        let (uy, ux) = degrees.to_radians().sin_cos();
        // Where the sides of the bodies cross the line.
        let (mut near, mut far) = (f64::INFINITY, 0.0_f64);
        for f in &frames {
            for (unit, pose) in v.units.iter().zip(&f.units) {
                let corners = unit_outline(unit, pose);
                for (i, a) in corners.iter().enumerate() {
                    let b = corners[(i + 1) % corners.len()];
                    let across = |p: &(f64, f64)| (p.0 - FROM.0) * uy - (p.1 - FROM.1) * ux;
                    let along = |p: &(f64, f64)| (p.0 - FROM.0) * ux + (p.1 - FROM.1) * uy;
                    let (s, t) = (across(a), across(&b));
                    if s * t > 0.0 || s == t {
                        continue;
                    }
                    let at = along(a) + (along(&b) - along(a)) * s / (s - t);
                    if at > 0.0 {
                        near = near.min(at);
                        far = far.max(at);
                    }
                }
            }
        }
        println!("{degrees}°: {near:.2} to {far:.2} m against {inner} to {outer} m");
        assert!((near - inner).abs() <= PIXEL, "{degrees}°: {near:.3} m");
        assert!((far - outer).abs() <= PIXEL, "{degrees}°: {far:.3} m");
        widest = widest.max(far - near);
        drawn = drawn.max(outer - inner);
    }
    let short = drawn - widest;
    println!("the widest point: {widest:.2} m against {drawn:.2} m");
    assert!(
        (short - NARROWER_THAN_THE_FIGURE).abs() < 0.01,
        "{short:.3} m"
    );
}

/// The ring that the study takes as the basis of its turns (p. 8), the legal one,
/// in metres: its outer radius and its inner one.
const RING: (f64, f64) = (12.5, 5.3);

/// How far the tractor-semitrailer comes inside the ring, in metres. It is not
/// one of the study's vehicles, and the TP does not give its width: with the
/// 2,50 m at which the figure draws it, instead of the legal 2,55 m, it would come
/// 3 cm inside.
const INSIDE_THE_RING: f64 = 0.09;

/// With the outer front corner on the outer circle, every vehicle stays out of
/// the inner one, but for the tractor-semitrailer.
#[test]
fn every_vehicle_turns_within_the_ring_of_the_study() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let front = &v.units[0];
        let rear = (RING.0 * RING.0 - front.rear_axle.position.powi(2)).sqrt() - front.width / 2.0;
        let axles = steady_rear_axles(&v, rear).expect("a circle it can hold");
        let inner = axles
            .iter()
            .zip(&v.units)
            .map(|(r, unit)| r - unit.width / 2.0)
            .fold(f64::INFINITY, f64::min);
        println!("{}: {inner:.2} m", d.id);
        if d.id == "sk-ssc-semirremolque" {
            let inside = RING.1 - inner;
            assert!((inside - INSIDE_THE_RING).abs() < 0.005, "{inside:.3} m");
        } else {
            assert!(inner >= RING.1, "{}: {inner:.3} m", d.id);
        }
    }
}

/// The radius of the tractor-semitrailer is that of a corner: in a longer turn
/// its trailer would close in to the centre. Every other vehicle holds its own
/// circle.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), d.id == "sk-ssc-semirremolque", "{}", d.id);
    }
}
