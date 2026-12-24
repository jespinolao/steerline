//! Latvia's design vehicles against the guide of its road administration, VSIA
//! «Latvijas Valsts ceļi» (LVC), *Ieteikumi ceļu projektēšanai. Vienlīmeņa ceļu
//! mezgli* (August 2025): the dimensions of its B.1. tabula (p. 108) and the turns
//! of its plates, B.2. to B.11. attēls (pp. 110 to 117). The outer turning radius
//! of the table, traced by the front corner of the body, is checked in
//! tests/published_radius.rs. Here, the other figures of each plate, which come
//! out of the same steering angle: the radius of the outer front wheel, how far
//! the tail swings out, and how near the centre the inner wheels come.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::{Unit, Vehicle};

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The table gives one height to each combination, and none to the front axle
/// of the trailer: 1,25 m, as on the library's other dollies. The bodies of the
/// articulated bus end 0,60 m short of its joint. The table prints 2,95 m for the
/// wheelbase of the tractor, a misprint for the 3,95 m of its plate
/// (`the_tractor_has_the_wheelbase_of_its_plate`).
const DESIGNS: [Design; 11] = [
    Design {
        id: "lv-lvc-automovil",
        row: "Vieglais pasažieru transportlīdzeklis (L=4.88m)",
        length: 4.88,
        widths: &[1.89],
        heights: &[2.0],
        axles: &[0.92, 3.78],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-furgon",
        row: "Kravas transportlīdzeklis < 3,5 t (L=6.84m)",
        length: 6.84,
        widths: &[2.07],
        heights: &[2.75],
        axles: &[1.01, 5.34],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-camion-2-ejes",
        row: "Kravas transportlīdzeklis > 3,5 t (2-asu, L=9.22m)",
        length: 9.22,
        widths: &[2.3],
        heights: &[4.0],
        axles: &[1.36, 6.53],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-camion-3-ejes",
        row: "Kravas transportlīdzeklis > 3,5 t (3-asu, L=9.70m)",
        length: 9.7,
        widths: &[2.55],
        heights: &[4.0],
        axles: &[1.5, 6.18, 7.38],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-camion-recolector",
        row: "Atkritumu izvešanas transportlīdzeklis (3-asu, L=9.90m)",
        length: 9.9,
        widths: &[2.55],
        heights: &[3.55],
        axles: &[1.53, 5.6, 7.0],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-bus-12",
        row: "Autobuss (2-asu, L=12.00m)",
        length: 12.0,
        widths: &[2.55],
        heights: &[3.8],
        axles: &[2.8, 8.7],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-bus-13",
        row: "Autobuss (3-asu, L=13.70m)",
        length: 13.7,
        widths: &[2.55],
        heights: &[3.8],
        axles: &[2.87, 9.22, 10.62],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-bus-15",
        row: "Autobuss (3-asu, L=15.00m)",
        length: 14.95,
        widths: &[2.55],
        heights: &[3.8],
        axles: &[2.89, 10.03, 11.43],
        hitches: &[],
    },
    Design {
        id: "lv-lvc-bus-articulado",
        row: "Autobuss (Posmainais, L=18.00m)",
        length: 18.0,
        widths: &[2.55, 2.55],
        heights: &[3.8, 3.8],
        axles: &[2.7, 8.6, 14.6],
        hitches: &[10.39],
    },
    Design {
        id: "lv-lvc-semirremolque",
        row: "Vilcējs ar puspiekabi (L=16.50m)",
        length: 16.5,
        widths: &[2.55, 2.55],
        heights: &[4.0, 4.0],
        axles: &[1.43, 5.38, 10.85, 12.25, 13.65],
        hitches: &[4.65],
    },
    Design {
        id: "lv-lvc-camion-remolque",
        row: "Kravas transportlīdzeklis ar piekabi (L=18.75m)",
        length: 18.75,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.5, 6.08, 7.48, 12.61, 17.45],
        hitches: &[9.7, 12.61],
    },
];

/// Each name ends with «(LVC)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (LVC)");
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

/// The metres that the centre of the front axle travels while the steering goes
/// from straight ahead to its stop, at a constant rate, in the turns of the
/// plates: the same as 3 s at 10 km/h, half of 6 s from lock to lock. The guide
/// does not give it. It is what the swing of the tails asks for: between 8,28
/// and 8,36 m on the three-axle buses and the semi-trailer, whose tails fix it
/// best.
const TO_THE_STOP: f64 = 25.0 / 3.0;

/// The plate of each vehicle, in metres: (id, the radius of the outer front
/// wheel, how far the tail passes outside the side of the vehicle at rest
/// («virsb.pārk.»), and how near the centre of the circle the path of the inner
/// wheels comes in the turn of 180°). The first two are printed; the last one is
/// read on the image of the plate, to one of its pixels.
const PLATES: [(&str, f64, f64, f64); 11] = [
    ("lv-lvc-automovil", 5.32, 0.02, 2.6),
    ("lv-lvc-furgon", 7.0, 0.04, 3.4),
    ("lv-lvc-camion-2-ejes", 8.6, 0.21, 4.55),
    ("lv-lvc-camion-3-ejes", 9.4, 0.24, 5.24),
    ("lv-lvc-camion-recolector", 9.41, 0.42, 5.56),
    ("lv-lvc-bus-12", 8.37, 0.42, 3.37),
    ("lv-lvc-bus-13", 9.09, 0.97, 3.89),
    ("lv-lvc-bus-15", 9.7, 1.24, 3.96),
    ("lv-lvc-bus-articulado", 9.56, 0.42, 3.67),
    ("lv-lvc-semirremolque", 7.03, 0.99, 2.9),
    ("lv-lvc-camion-remolque", 9.4, 0.24, 3.13),
];

/// How far apart a model's wheel and its plate's may be, in metres: the widest
/// gap is 13 mm, on the van and on the tractor, both outside the printed radius.
const WHEEL_APART: f64 = 0.015;

/// The same for the swing of the tail: the widest gap is 9 mm less, on the
/// articulated bus.
const TAIL_APART: f64 = 0.01;

/// The same for the inner wheels: a pixel of the plates. The widest gap is 4 cm
/// nearer the centre, on the 12 m bus.
const PIXEL: f64 = 0.05;

/// The path of the centre of the front axle in the turn of 180° of the plates,
/// to the left: the steering goes to its stop in `TO_THE_STOP`, the vehicle runs
/// on its circle, and that centre leaves it along the tangent.
fn turn_of_the_plates(v: &Vehicle) -> Path {
    let half_turn = std::f64::consts::PI;
    let ds = 0.01;
    let steer = |s: f64| v.max_steer * (s / TO_THE_STOP).min(1.0);
    let (mut s, mut heading, mut direction) = (0.0, 0.0, 0.0);
    let mut segments = Vec::new();
    while direction < half_turn {
        heading += ds * steer(s + ds / 2.0).sin() / v.wheelbase();
        s += ds;
        let sweep = (heading + steer(s)).min(half_turn) - direction;
        segments.push(Segment::Arc {
            radius: ds / sweep,
            sweep,
        });
        direction += sweep;
    }
    segments.push(Segment::Straight { length: 40.0 });
    Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments,
    }
}

/// How far to the right of the side of the vehicle at rest the units that
/// `counts` picks pass, in metres.
fn swing(v: &Vehicle, frames: &[Frame], counts: impl Fn(&Unit) -> bool) -> f64 {
    let half = v.units[0].width / 2.0;
    frames
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .filter(|(unit, _)| counts(unit))
        .flat_map(|(unit, pose)| unit_outline(unit, pose))
        .map(|(_, y)| -half - y)
        .fold(0.0, f64::max)
}

/// The front axle of a trailer with its drawbar, which carries the box on it.
fn is_drawbar(unit: &Unit) -> bool {
    unit.hitch_from_rear_axle == Some(0.0)
}

/// The turn of a plate as `v` drives it: the radius of the outer face of its
/// outer front wheel, where the plates dimension it, on the perpendicular to the
/// exit through the centre of the circle; the swing of its tail, and how near
/// that centre the outer faces of its inner wheels come. The drawbar is no body
/// on the plates, and does not count in the swing.
fn figures(v: &Vehicle) -> (f64, f64, f64) {
    let frames = simulate(v, &turn_of_the_plates(v), 0.01);
    let steady = frames
        .iter()
        .find(|f| f.s > TO_THE_STOP + 0.5)
        .expect("a turn beyond the stop");
    let centre = steady.units[0].world_point(0.0, v.min_rear_axle_radius());
    let from_centre = |p: (f64, f64)| (p.0 - centre.0).hypot(p.1 - centre.1);
    let half = v.units[0].width / 2.0;
    let wheels: Vec<(f64, f64)> = frames
        .iter()
        .map(|f| f.units[0].world_point(v.wheelbase(), -half))
        .collect();
    let wheel = wheels
        .windows(2)
        .find(|w| w[0].0 > centre.0 && w[1].0 <= centre.0)
        .map(|w| from_centre(w[1]))
        .expect("the wheel crosses the perpendicular");
    let inner = frames
        .iter()
        .filter(|f| f.s > TO_THE_STOP)
        .flat_map(|f| v.units.iter().zip(&f.units))
        .map(|(unit, pose)| from_centre(pose.world_point(0.0, unit.width / 2.0)))
        .fold(f64::INFINITY, f64::min);
    (wheel, swing(v, &frames, |u| !is_drawbar(u)), inner)
}

/// With its front corner on the radius of the table at full lock, each vehicle
/// drives the turn of its plate: the wheel, the tail and the inner path.
#[test]
fn each_vehicle_drives_the_turn_of_its_plate() {
    let mut failures = Vec::new();
    for (id, wheel, tail, inner) in PLATES {
        let (w, t, i) = figures(&vehicle(id));
        println!("{id}: wheel {w:.3} / {wheel}, tail {t:.3} / {tail}, inner {i:.3} / {inner}");
        if (w - wheel).abs() > WHEEL_APART
            || (t - tail).abs() > TAIL_APART
            || (i - inner).abs() > PIXEL
        {
            failures.push(format!("{id}: {w:.3}, {t:.3} and {i:.3} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// `id` with the rear axle of its first unit moved `back` metres towards its
/// tail, and its front corner still on `radius`.
fn with_its_rear_axle_moved(id: &str, back: f64, radius: f64) -> Vehicle {
    let mut v = vehicle(id);
    let unit = &mut v.units[0];
    unit.rear_axle.position += back;
    unit.rear_overhang -= back;
    let (front, half) = (unit.rear_axle.position, unit.width / 2.0);
    let rear = (radius * radius - front * front).sqrt() - half;
    v.max_steer = (v.wheelbase() / rear).atan();
    v
}

/// The three-axle buses turn on the first of their two rear axles, the one that
/// the table gives. Turning on the centre of both, which the plates dimension
/// too, 0,70 m behind, their wheel would pass 0,20 m inside its radius, and their
/// tail would swing out 0,21 to 0,24 m less than the plates print.
#[test]
fn the_three_axle_buses_turn_on_the_first_of_their_rear_axles() {
    for (id, radius, wheel, tail) in [
        ("lv-lvc-bus-13", 11.25, 8.88, 0.73),
        ("lv-lvc-bus-15", 11.95, 9.50, 1.03),
    ] {
        let (w, t, _) = figures(&with_its_rear_axle_moved(id, 0.70, radius));
        assert!((w - wheel).abs() < 0.01, "{id}: {w:.3} m");
        assert!((t - tail).abs() < 0.01, "{id}: {t:.3} m");
    }
}

/// The table prints 2,95 m for the wheelbase of the tractor, and its plate,
/// 3,95 m: only with these does it add up to its 6,20 m, and only with them do
/// the figures of the plate come out. With 2,95 m, its wheel would pass 0,20 m
/// outside its radius, and the tail of the semi-trailer would swing out 0,32 m
/// less than the plate prints.
#[test]
fn the_tractor_has_the_wheelbase_of_its_plate() {
    let (w, t, _) = figures(&with_its_rear_axle_moved(
        "lv-lvc-semirremolque",
        -1.0,
        7.90,
    ));
    assert!((w - 7.23).abs() < 0.01, "{w:.3} m");
    assert!((t - 0.67).abs() < 0.01, "{t:.3} m");
}

/// How much farther out than the 0,24 m of its plate, in metres, the drawbar of
/// the trailer swings: the library takes it as wide as the trailer from the
/// coupling on, on the safe side, and the plate draws it as a line.
const DRAWBAR_WIDER: f64 = 0.04;

#[test]
fn the_drawbar_swings_out_more_than_the_tail_on_its_plate() {
    let v = vehicle("lv-lvc-camion-remolque");
    let frames = simulate(&v, &turn_of_the_plates(&v), 0.01);
    let wider = swing(&v, &frames, is_drawbar) - 0.24;
    assert!((wider - DRAWBAR_WIDER).abs() < 0.005, "{wider:.4} m");
}

/// The tractor-semitrailer cannot hold the circle of its radius: it is that of
/// a short turn, like an intersection's. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), d.id == "lv-lvc-semirremolque", "{}", d.id);
    }
}
