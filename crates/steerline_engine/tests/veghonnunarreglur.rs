//! Iceland's design vehicles (hönnunarökutæki) against the road design rules of
//! Vegagerðin, its road and coastal administration (*Veghönnunarreglur*, part 01
//! «Grunnatriði», edition of 1-8-2010, pp. 1-8 to 1-17): the dimensions of their
//! side views, and the turns of 200 gon, 180°, that their plates draw to scale.
//! The angle of the wheels at full lock, the track, the tyres and the maximum
//! articulation come from the setup guide that the same administration published
//! for them (file of May 2009). The printed radius of the outer front wheel, or of the
//! car's front corner, is checked in tests/published_radius.rs, and the time from
//! lock to lock, in tests/lock_to_lock.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn_of, steady_rear_axles, vehicle};
use std::f64::consts::PI;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_view::{side_view, Stroke};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The rules give one height, the maximum, 4,50 m, and draw it on a truck with a
/// box 2,60 m wide (p. 1-8): it is that of the 12 m truck and the combinations.
/// Each of the others takes that of the document that its file cites
/// (docs/alturas-vehiculos.md), the small truck up to the legal maximum, 4,20 m,
/// and the trailers' front axles, the 1,25 m of the library's other dollies. The
/// axles of a group are drawn 1,35 m apart, the minimum that the rules print and
/// the distance of the guide, and the wheels stand 2,5 cm inside each side, where
/// the track of the guide puts them.
const DESIGNS: [Design; 9] = [
    Design {
        id: "is-vhr-automovil",
        row: "Fólksbifreið, FB",
        length: 4.8,
        widths: &[1.8],
        heights: &[2.01],
        axles: &[0.9, 3.7],
        hitches: &[],
    },
    Design {
        id: "is-vhr-camion-pequeno",
        row: "Lítil vöru- og flutningabifreið, LVB",
        length: 8.0,
        widths: &[2.6],
        heights: &[4.2],
        axles: &[1.4, 5.9],
        hitches: &[],
    },
    Design {
        id: "is-vhr-camion",
        row: "Vöru- og flutningabifreið, VB",
        length: 12.0,
        widths: &[2.6],
        heights: &[4.5],
        axles: &[1.5, 7.425, 8.775],
        hitches: &[],
    },
    Design {
        id: "is-vhr-bus-3-ejes",
        row: "Hópbifreið, HB",
        length: 15.0,
        widths: &[2.55],
        heights: &[3.8],
        axles: &[2.5, 9.525, 10.875],
        hitches: &[],
    },
    Design {
        id: "is-vhr-bus-articulado",
        row: "Liðvagn, LV",
        length: 18.0,
        widths: &[2.55, 2.55],
        heights: &[3.65, 3.65],
        axles: &[2.8, 7.9, 15.1],
        hitches: &[10.1],
    },
    Design {
        id: "is-vhr-semirremolque-16",
        row: "Ökutæki með festivagni, ÖF",
        length: 16.5,
        widths: &[2.6, 2.6],
        heights: &[4.5, 4.5],
        axles: &[1.6, 4.125, 5.475, 12.475, 13.825],
        hitches: &[4.35],
    },
    Design {
        id: "is-vhr-semirremolque-18",
        row: "Ökutæki með festivagni, undantekning, ÖFU",
        length: 18.75,
        widths: &[2.6, 2.6],
        heights: &[4.5, 4.5],
        axles: &[1.6, 6.375, 7.725, 14.45, 15.8, 17.15],
        hitches: &[6.6],
    },
    Design {
        id: "is-vhr-camion-remolque-22",
        row: "Ökutæki með tengivagni, ÖT",
        length: 22.0,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.5, 1.25, 4.5],
        axles: &[1.6, 7.125, 8.475, 13.6, 19.125, 20.475],
        hitches: &[10.0, 13.6],
    },
    Design {
        id: "is-vhr-camion-remolque-25",
        row: "Ökutæki með tengivagni, undantekning, ÖTU",
        length: 25.25,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.5, 1.25, 4.5],
        axles: &[1.6, 7.225, 8.575, 14.6, 22.275, 23.625],
        hitches: &[11.65, 14.6],
    },
];

/// Each name ends with «(Veghönnunarreglur)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (Veghönnunarreglur)");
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

/// The outer face of every wheel stands 2,5 cm inside the side of its unit, where
/// the track of the guide puts it.
#[test]
fn every_wheel_stands_where_the_track_of_the_guide_puts_it() {
    for d in &DESIGNS {
        assert_wheels_at_the_sides(d, 0.025);
    }
}

/// A turning plate, drawn to scale, of 200 gon, 180°, in metres: the printed
/// radius of the inner side; and, read on its vector drawing within 5 cm, the
/// radius of the outer front corner once the wheels are at full lock, the width
/// swept between the two curves and how far the tail passes outside the line of
/// the entry. And, from the guide, the angle of the wheels at full lock, in
/// degrees, and the diameter of the tyres.
struct Plate {
    id: &'static str,
    inner: f64,
    corner: f64,
    swept: f64,
    tail: f64,
    lock: f64,
    tyre: f64,
}

const PLATES: [Plate; 9] = [
    Plate {
        id: "is-vhr-automovil",
        inner: 2.96,
        corner: 6.02,
        swept: 3.06,
        tail: 0.04,
        lock: 38.0,
        tyre: 0.686,
    },
    Plate {
        id: "is-vhr-camion-pequeno",
        inner: 6.23,
        corner: 10.62,
        swept: 4.39,
        tail: 0.1,
        lock: 31.0,
        tyre: 0.66,
    },
    Plate {
        id: "is-vhr-camion",
        inner: 7.89,
        corner: 13.25,
        swept: 5.33,
        tail: 0.31,
        lock: 35.8,
        tyre: 1.016,
    },
    Plate {
        id: "is-vhr-bus-3-ejes",
        inner: 7.14,
        corner: 13.98,
        swept: 6.84,
        tail: 0.49,
        lock: 42.8,
        tyre: 1.016,
    },
    Plate {
        id: "is-vhr-bus-articulado",
        inner: 8.16,
        corner: 13.86,
        swept: 5.66,
        tail: 0.37,
        lock: 26.9,
        tyre: 1.016,
    },
    Plate {
        id: "is-vhr-semirremolque-16",
        inner: 5.55,
        corner: 12.97,
        swept: 7.39,
        tail: 0.15,
        lock: 18.7,
        tyre: 1.016,
    },
    Plate {
        id: "is-vhr-semirremolque-18",
        inner: 4.05,
        corner: 13.22,
        swept: 9.14,
        tail: 0.07,
        lock: 40.0,
        tyre: 1.118,
    },
    Plate {
        id: "is-vhr-camion-remolque-22",
        inner: 5.57,
        corner: 13.28,
        swept: 7.69,
        tail: 0.07,
        lock: 33.3,
        tyre: 1.076,
    },
    Plate {
        id: "is-vhr-camion-remolque-25",
        inner: 4.41,
        corner: 13.26,
        swept: 8.85,
        tail: 0.28,
        lock: 33.9,
        tyre: 1.076,
    },
];

/// The bus whose plate draws another one (`ARTICULATED_BUS_INSIDE`).
const ARTICULATED_BUS: &str = "is-vhr-bus-articulado";

/// How far outside the printed inner radius the inner side of six models passes
/// at the end of the turn, in metres. The rules give two angles for each
/// vehicle, that of the printed radius of the outer front wheel and the larger
/// one of the guide, and the smaller governs. Five of these plates run on the
/// guide's: their arrow measures the outer radius early in the turn, before the
/// wheels reach full lock (`with_the_angle_of_the_guide_five_models_run_on_their_plates`).
/// On the plate of the 18,75 m tractor-semitrailer, whose guide's angle no
/// circle holds, the outer front wheel closes in 6 cm after the arrow.
const INNER_PATH_OUTSIDE: [(&str, f64); 6] = [
    ("is-vhr-camion-pequeno", 0.11),
    ("is-vhr-camion", 0.16),
    ("is-vhr-bus-3-ejes", 0.30),
    ("is-vhr-semirremolque-18", 0.15),
    ("is-vhr-camion-remolque-22", 0.19),
    ("is-vhr-camion-remolque-25", 0.24),
];

/// How far inside the printed inner radius the articulated bus passes, in
/// metres: the plan of its plate is not the bus of its side view and of its
/// guide, and has its third axle 3,90 m behind the joint, not 5,00 m.
const ARTICULATED_BUS_INSIDE: f64 = 0.34;

/// How much less than their plates the coach and the longer truck with trailer, whose
/// inner paths pass 0,30 and 0,24 m outside, sweep, in metres. The gaps stay in sight
/// here.
const NARROWER: [(&str, f64); 2] = [
    ("is-vhr-bus-3-ejes", 0.10),
    ("is-vhr-camion-remolque-25", 0.11),
];

/// The most that any other sweeps less than its plate, in metres: the shorter truck
/// with trailer. The plates are read to 5 cm.
const NARROWER_AT_MOST: f64 = 0.07;

/// How far inside the curve of its plate the outer front corner of the car
/// passes, in metres: the model puts it on the printed 5,97 m, and on the plate it
/// still opens out after the arrow, to 6,02 m.
const CAR_CORNER_INSIDE: f64 = 0.05;

/// How far from its plate a model that turns at the angle of the guide may run,
/// in metres.
const APART: f64 = 0.07;

/// The 180° turn of `v` at full lock, as in the plates: the radius of the
/// innermost point of its body sides, on the exit, where the rear still closes
/// in, and that of its outer front corner. `minimum_turn` reads the inner side at
/// the corners and at the wheels, and here the wheels stand 2,5 cm inside the
/// sides.
fn plate_turn(v: &Vehicle) -> (f64, f64) {
    let (radius, approach) = (v.min_front_axle_radius(), 40.0);
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc { radius, sweep: PI },
            Segment::Straight { length: 50.0 },
        ],
    };
    let mut inner = f64::INFINITY;
    for f in simulate(v, &path, 0.01).iter().filter(|f| f.s >= approach) {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let corners = unit_outline(unit, pose);
            for (i, &(ax, ay)) in corners.iter().enumerate() {
                // The nearest point of the side to the next corner.
                let (bx, by) = corners[(i + 1) % corners.len()];
                let (dx, dy) = (bx - ax, by - ay);
                let along = (-ax * dx + (radius - ay) * dy) / (dx * dx + dy * dy);
                let k = along.clamp(0.0, 1.0);
                inner = inner.min((ax + k * dx).hypot(ay + k * dy - radius));
            }
        }
    }
    (inner, minimum_turn_of(v).outer)
}

/// The inner path of each model reaches the printed inner radius, or passes up
/// to 6 cm inside it, but for the gaps that the constants above keep in sight.
#[test]
fn each_inner_path_reaches_the_printed_radius_but_for_the_known_gaps() {
    let mut failures = Vec::new();
    for p in &PLATES {
        let (inner, _) = plate_turn(&vehicle(p.id));
        let gap = inner - p.inner;
        println!("{}: inner {inner:.3} m against {} m", p.id, p.inner);
        let known = INNER_PATH_OUTSIDE.iter().find(|g| g.0 == p.id);
        let kept = match known {
            Some(&(_, outside)) => (gap - outside).abs() < 0.01,
            None if p.id == ARTICULATED_BUS => (gap + ARTICULATED_BUS_INSIDE).abs() < 0.01,
            None => (-0.06..=0.0).contains(&gap),
        };
        if !kept {
            failures.push(format!("{}: {gap:.3} m", p.id));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Each model sweeps the width of its plate, or up to 7 cm less, and never over
/// 10 cm more, but for the two of `NARROWER` and for the articulated bus: with the
/// axles of its side view it sweeps 0,42 m more than the bus that its plate draws.
#[test]
fn each_model_sweeps_the_width_of_its_plate() {
    let mut failures = Vec::new();
    let mut narrowest = 0.0_f64;
    for p in &PLATES {
        let (inner, corner) = plate_turn(&vehicle(p.id));
        let swept = corner - inner;
        println!("{}: sweeps {swept:.3} m against {} m", p.id, p.swept);
        let more = if p.id == ARTICULATED_BUS { 0.43 } else { 0.10 };
        let wider = swept - p.swept;
        let kept = match NARROWER.iter().find(|n| n.0 == p.id) {
            Some(&(_, narrower)) => (wider + narrower).abs() < 0.01,
            None => {
                narrowest = narrowest.max(-wider);
                wider <= more
            }
        };
        if !kept {
            failures.push(format!("{}: {swept:.3} m, not {} m", p.id, p.swept));
        }
    }
    if (narrowest - NARROWER_AT_MOST).abs() > 0.01 {
        failures.push(format!("another one, {narrowest:.3} m less than its plate"));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The outer front corner of each model passes on the curve of its plate or
/// outside it, but for the car's.
#[test]
fn no_outer_front_corner_passes_inside_its_plate_but_the_cars() {
    let mut failures = Vec::new();
    for p in &PLATES {
        let corner = minimum_turn_of(&vehicle(p.id)).outer;
        println!("{}: corner {corner:.3} m against {} m", p.id, p.corner);
        let inside = p.corner - corner;
        let kept = if p.id == "is-vhr-automovil" {
            (inside - CAR_CORNER_INSIDE).abs() < 0.01
        } else {
            inside <= 0.0
        };
        if !kept {
            failures.push(format!("{}: {inside:.3} m inside", p.id));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The two trucks, the coach and the two trucks with trailer, turned at the angle
/// of the guide, run on the two curves of their plates: the dimensions, the axles
/// they turn on and the couplings are those of the rules, and the plates were
/// drawn with that angle.
#[test]
fn with_the_angle_of_the_guide_five_models_run_on_their_plates() {
    let mut failures = Vec::new();
    for id in [
        "is-vhr-camion-pequeno",
        "is-vhr-camion",
        "is-vhr-bus-3-ejes",
        "is-vhr-camion-remolque-22",
        "is-vhr-camion-remolque-25",
    ] {
        let p = PLATES.iter().find(|p| p.id == id).unwrap();
        let mut v = vehicle(id);
        assert!(p.lock.to_radians() > v.max_steer, "{id}");
        v.max_steer = p.lock.to_radians();
        let (inner, corner) = plate_turn(&v);
        println!("{id}: inner {inner:.3} m, corner {corner:.3} m");
        if (inner - p.inner).abs() > APART || (corner - p.corner).abs() > APART {
            failures.push(format!("{id}: {inner:.3} and {corner:.3} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// How far the body of `v` passes outside the line of its entry, in metres, in
/// a turn of 180° at full lock.
fn tail_swing(v: &Vehicle) -> f64 {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius: v.min_front_axle_radius(),
            sweep: PI,
        }],
    };
    let lowest = simulate(v, &path, 0.01)
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .flat_map(|(unit, pose)| unit_outline(unit, pose))
        .map(|p| p.1)
        .fold(f64::INFINITY, f64::min);
    -lowest - v.units[0].width / 2.0
}

/// How much less than on its plate the tail of the articulated bus swings out, in
/// metres: 0,17 m, not 0,37 m. It goes 2,90 m behind its third axle, and not the
/// 4,00 m of the plan of that plate. The gap stays in sight here.
const TAIL_SWINGS_LESS: f64 = 0.20;

/// The tail of each other model swings out of the entry as far as on its plate, to
/// 4 cm.
#[test]
fn each_tail_swings_out_as_on_its_plate_but_the_articulated_buss() {
    let mut failures = Vec::new();
    for p in &PLATES {
        let swing = tail_swing(&vehicle(p.id));
        println!("{}: {swing:.3} m against {} m", p.id, p.tail);
        let kept = if p.id == ARTICULATED_BUS {
            (p.tail - swing - TAIL_SWINGS_LESS).abs() < 0.01
        } else {
            (swing - p.tail).abs() <= 0.04
        };
        if !kept {
            failures.push(format!("{}: {swing:.3} m", p.id));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The bus that the plan of its plate draws, 2,60 m wide and with its third axle
/// 14,00 m from the front and not 15,10 m, runs on the curves of that plate at
/// the angle of the guide: the plate is of another bus, and the library's keeps
/// the dimensions that the side view and the guide print.
#[test]
fn the_plate_of_the_articulated_bus_draws_another_bus() {
    let p = PLATES.iter().find(|p| p.id == ARTICULATED_BUS).unwrap();
    let mut bus = vehicle(ARTICULATED_BUS);
    bus.max_steer = p.lock.to_radians();
    for unit in &mut bus.units {
        unit.width = 2.60;
    }
    let rear = &mut bus.units[1];
    assert_eq!(rear.towed_from_hitch, Some(5.0));
    rear.towed_from_hitch = Some(3.9);
    rear.rear_axle.position -= 1.1;
    rear.rear_overhang += 1.1;
    let ((inner, corner), swing) = (plate_turn(&bus), tail_swing(&bus));
    println!("{inner:.3}, {corner:.3} and {swing:.3} m");
    assert!((inner - p.inner).abs() < 0.035, "{inner:.3}");
    assert!((corner - p.corner).abs() < 0.035, "{corner:.3}");
    assert!((swing - p.tail).abs() < 0.02, "{swing:.3}");
}

/// The rules say (p. 1-8) that every vehicle but the two exceptions, the 18,75 m
/// tractor-semitrailer and the 25,25 m truck with trailer, fits a ring of 12,50 m
/// and 5,30 m. So it is with the outer radius at the wheel, as their plates
/// measure it: the front corner of the large ones passes 13 to 14 m from the
/// centre. The car, which turns well inside the ring, is not compared.
#[test]
fn only_the_two_exceptions_leave_the_ring_of_the_rules() {
    for p in PLATES.iter().filter(|p| p.id != "is-vhr-automovil") {
        let v = vehicle(p.id);
        let steer = v.units[0].steer_axle.as_ref().unwrap();
        let outer_face = (steer.track + steer.tyre_width) / 2.0;
        let wheel = (v.min_rear_axle_radius() + outer_face).hypot(v.wheelbase());
        assert!(wheel <= 12.501, "{}: {wheel:.3} m", p.id);
        let exception = matches!(
            p.id,
            "is-vhr-semirremolque-18" | "is-vhr-camion-remolque-25"
        );
        let (inner, _) = plate_turn(&v);
        assert_eq!(inner < 5.30, exception, "{}: {inner:.3} m", p.id);
    }
}

/// Every vehicle holds the circle of its printed radius. At the 40° of its guide
/// the 18,75 m tractor-semitrailer would close in to the centre: it is the stop
/// of its steering, not the angle of a turn.
#[test]
fn every_vehicle_holds_the_circle_of_its_printed_radius() {
    for p in &PLATES {
        let v = vehicle(p.id);
        let held = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert!(held.is_some(), "{}", p.id);
        let mut locked = v.clone();
        locked.max_steer = p.lock.to_radians();
        let held = steady_rear_axles(&locked, locked.min_rear_axle_radius());
        assert_eq!(
            held.is_none(),
            p.id == "is-vhr-semirremolque-18",
            "{}",
            p.id
        );
    }
}

/// The guide gives 70° of maximum articulation to every towed unit.
#[test]
fn the_articulated_vehicles_take_the_maximum_articulation_of_the_guide() {
    for p in &PLATES {
        let v = vehicle(p.id);
        let degrees = v.max_articulation.map(f64::to_degrees);
        assert_eq!(degrees.is_some(), v.units.len() > 1, "{}", p.id);
        assert!(
            degrees.is_none_or(|d| (0.0..0.001).contains(&(70.0 - d))),
            "{}: {degrees:?}",
            p.id
        );
    }
}

/// The front wheels are drawn with the diameter of the guide («Tire Size»).
#[test]
fn the_front_wheels_have_the_diameter_of_the_guide() {
    for p in &PLATES {
        let v = vehicle(p.id);
        let axle = v.units[0].steer_axle.as_ref().unwrap().position;
        let radius = side_view(&v)
            .strokes
            .iter()
            .find_map(|stroke| match *stroke {
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } if (y - radius).abs() < 1e-9 && (x - axle).abs() < 1e-6 => Some(radius),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{}: no front wheel", p.id));
        assert!((2.0 * radius - p.tyre).abs() < 1e-6, "{}: {radius}", p.id);
    }
}
