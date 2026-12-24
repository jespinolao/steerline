//! Croatia's design vehicles against the guide on the roundabouts of its state
//! roads, *Smjernice za projektiranje kružnih raskrižja na državnim cestama*
//! (Hrvatske ceste, July 2014): the dimensions of Slike D.2 and D.3 of its
//! Dodatak D (pp. 2 and 3), the full circle that its vehicles run (Dodatak D,
//! p. 1) and the widths of its Tabele 5.3.2 and 5.3.3 (p. 36). And against the
//! widening of the lanes round a curve of the road regulation (*Pravilnik o
//! osnovnim uvjetima kojima javne ceste izvan naselja i njihovi elementi moraju
//! udovoljavati sa stajališta sigurnosti prometa*, NN 110/2001, 5.4.1). The
//! radius of the circle, that of the outer front corner, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_radii, steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The guide gives neither the width nor the heights: each file says where they
/// come from. It rounds up the half centimetres of what it dimensions to the centre
/// of two axles: 5,045, 6,945 and 3,085 m are printed 5.05, 6.95 and 3.09. It
/// dimensions the middle axle of the semi-trailer; the other two are read to scale
/// on its elevation. It calls the centre-axle trailer of the second
/// combination a semi-trailer («poluprikolica»).
const DESIGNS: [Design; 3] = [
    Design {
        id: "hr-hc-semirremolque",
        row: "Mjerodavno vozilo s poluprikolicom",
        length: 16.5,
        widths: &[2.6, 2.6],
        heights: &[4.0, 4.0],
        axles: &[1.36, 4.36, 5.73, 11.16, 12.47, 13.78],
        hitches: &[4.5],
    },
    Design {
        id: "hr-hc-camion-remolque-ejes-centrales",
        row: "Vučno vozilo s poluprikolicom",
        length: 18.75,
        widths: &[2.6, 2.6],
        heights: &[4.0, 4.0],
        axles: &[1.36, 6.26, 7.63, 13.94, 15.74],
        hitches: &[8.73],
    },
    Design {
        id: "hr-hc-camion-remolque",
        row: "vučno vozilo s prikolicom",
        length: 18.75,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.36, 6.26, 7.63, 13.15, 17.5],
        hitches: &[10.03, 13.15],
    },
];

/// Each name ends with «(HC)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (HC)");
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

/// The length of each unit, in metres, in the order of `DESIGNS`. The figures print the
/// 13,60 m of the semi-trailer and the 7,82 m of the body of the centre-axle trailer,
/// and their dimensions add up to the 10,23 m of the truck. The tail of the tractor,
/// 6,75 m from its front, and the 6,85 m of the body of the trailer with a drawbar
/// are read to scale on them. The unit of its front axle runs from the coupling to
/// the edge of its tyres, 3,12 and 0,61 m.
const UNITS: [&[f64]; 3] = [&[6.75, 13.6], &[10.23, 7.82], &[10.23, 3.73, 6.85]];

/// Each unit keeps the length that its figure gives: the overall length alone would
/// not see a body that starts in another place.
#[test]
fn each_unit_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(UNITS) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (unit, length) in units.iter().zip(lengths) {
            assert!(
                (unit.length - length).abs() < MM,
                "{}: {}",
                d.id,
                unit.length
            );
        }
    }
}

/// Tabela 5.3.3 (p. 36), the tractor with semi-trailer in a steady turn, in
/// metres: the radius that its front bumper runs («R1»), the width that it sweeps
/// («šv+Δv'») and the radius that the rear axle of its semi-trailer leaves inside
/// («R3»). The guide shades its first column without saying why: it is tighter
/// than the circle of its vehicles, and than the model at full lock.
const SEMI_TRAILER: [(f64, f64, f64); 7] = [
    (12.0, 10.8, 1.2),
    (12.5, 9.7, 2.8),
    (15.0, 7.4, 7.6),
    (17.5, 6.4, 11.1),
    (20.0, 5.8, 14.2),
    (22.5, 5.4, 17.1),
    (25.0, 5.0, 20.0),
];

/// Half of the decimetre to which the guide rounds its tables, in metres.
const ROUNDING: f64 = 0.05;

/// The radius of the innermost side of `v` in a steady turn with the outer front
/// corner of its first unit on `r1`, in metres.
fn inner_side(v: &Vehicle, r1: f64) -> f64 {
    let front = &v.units[0];
    let rear = (r1 * r1 - front.rear_axle.position.powi(2)).sqrt() - front.width / 2.0;
    let axles = steady_rear_axles(v, rear).expect("a circle it can hold");
    axles
        .iter()
        .zip(&v.units)
        .map(|(r, unit)| r - unit.width / 2.0)
        .fold(f64::INFINITY, f64::min)
}

/// On every radius of its table, the tractor with semi-trailer sweeps the printed
/// width and leaves the printed radius inside, to the decimetre. The guide does not
/// say on which axle the semi-trailer turns there, nor how wide it is: the library
/// deduces both, the last axle and 2,60 m, from these same widths, so this test
/// keeps them and does not prove them.
#[test]
fn the_semi_trailer_sweeps_the_widths_of_its_table() {
    let v = vehicle("hr-hc-semirremolque");
    for (r1, width, r3) in SEMI_TRAILER {
        let inner = inner_side(&v, r1);
        println!("{r1} m: {:.3} m, {inner:.3} m inside", r1 - inner);
        assert!((r1 - inner - width).abs() < ROUNDING, "{r1} m: {inner:.3}");
        assert!((inner - r3).abs() < ROUNDING, "{r1} m: {inner:.3}");
    }
}

/// From the middle axle of the semi-trailer, which Slika D.2 dimensions and on
/// which Slika 5.3.3 draws it turning, to the last one, in metres.
const TO_THE_LAST_AXLE: f64 = 1.31;

/// The tractor with semi-trailer as the figures draw it, turning on the middle
/// axle of its three.
fn as_drawn() -> Vehicle {
    let mut v = vehicle("hr-hc-semirremolque");
    let trailer = &mut v.units[1];
    trailer.rear_axle.position -= TO_THE_LAST_AXLE;
    trailer.rear_overhang += TO_THE_LAST_AXLE;
    trailer.towed_from_hitch = trailer.towed_from_hitch.map(|t| t - TO_THE_LAST_AXLE);
    v
}

/// How much less than its table the tractor with semi-trailer would sweep as
/// drawn, column by column, in metres. With the other dimensions of its figure, the
/// seven widths ask for an axle 9,25 to 9,30 m behind the king pin, not for the 7,97 m
/// of the middle one: the library turns the semi-trailer on the last one, 9,28 m
/// behind it.
const NARROWER_AS_DRAWN: [f64; 7] = [2.86, 2.19, 1.16, 0.86, 0.71, 0.63, 0.48];

#[test]
fn as_drawn_the_semi_trailer_would_sweep_less_than_its_table() {
    let v = as_drawn();
    assert!((v.units[1].towed_from_hitch.unwrap() - 7.97).abs() < 1e-9);
    for ((r1, width, _), narrower) in SEMI_TRAILER.into_iter().zip(NARROWER_AS_DRAWN) {
        let short = width - (r1 - inner_side(&v, r1));
        assert!((short - narrower).abs() < 0.01, "{r1} m: {short:.3} m");
    }
}

/// The poses of `v` when it leaves a straight road at full lock to the left, turns
/// `degrees` and goes on straight, from the start of the turn. The centre of its
/// front axle starts it at (0, 0), around (0, `v.min_front_axle_radius()`).
fn turn(v: &Vehicle, degrees: f64) -> Vec<Frame> {
    let approach = 20.0;
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc {
                radius: v.min_front_axle_radius(),
                sweep: degrees.to_radians(),
            },
            Segment::Straight { length: 40.0 },
        ],
    };
    let mut frames = simulate(v, &path, 0.01);
    frames.retain(|f| f.s >= approach);
    frames
}

/// How far the tail of `v` passes outside the side of the vehicle at rest, in
/// metres, in a quarter turn.
fn tail_swing(v: &Vehicle) -> f64 {
    let last = v.units.len() - 1;
    let half = v.units[last].width / 2.0;
    turn(v, 90.0)
        .iter()
        .flat_map(|f| unit_outline(&v.units[last], &f.units[last]))
        .map(|(_, y)| -half - y)
        .fold(0.0, f64::max)
}

/// How much less the tail of the semi-trailer swings out than as drawn, in
/// metres: 0,07 m against 0,25 m. It is what sweeping the widths of the table on
/// the inner side costs on the outer one. The gap stays in sight here.
const TAIL_SWINGS_LESS: f64 = 0.18;

#[test]
fn the_tail_of_the_semi_trailer_swings_out_less_than_as_drawn() {
    let swing = tail_swing(&vehicle("hr-hc-semirremolque"));
    let drawn = tail_swing(&as_drawn());
    println!("{swing:.3} m against {drawn:.3} m");
    assert!((swing - 0.07).abs() < 0.01, "{swing:.3} m");
    assert!(
        (drawn - swing - TAIL_SWINGS_LESS).abs() < 0.01,
        "{drawn:.3}"
    );
}

/// The full circle that the vehicles of the guide run (Dodatak D, D.1, p. 1), in
/// metres: its outer radius, and that of the island inside it.
const CIRCLE: (f64, f64) = (12.5, 5.3);

/// How far inside that island the semi-trailer passes, in metres: its own table
/// leaves no more than 2,8 m inside. As drawn, it would pass inside too.
const INSIDE_THE_ISLAND: f64 = 2.49;
const INSIDE_THE_ISLAND_AS_DRAWN: f64 = 0.31;

/// In a steady turn with the front corner on the outer circle, the two trucks
/// with a trailer go round the island, and the semi-trailer does not.
#[test]
fn only_the_semi_trailer_enters_the_island_of_the_circle() {
    let (outer, island) = CIRCLE;
    for d in &DESIGNS {
        let inner = inner_side(&vehicle(d.id), outer);
        println!("{}: {inner:.3} m", d.id);
        if d.id == "hr-hc-semirremolque" {
            let inside = island - inner;
            assert!((inside - INSIDE_THE_ISLAND).abs() < 0.01, "{inside:.3} m");
        } else {
            assert!(inner > island, "{}: {inner:.3} m", d.id);
        }
    }
    let inside = island - inner_side(&as_drawn(), outer);
    println!("as drawn: {inside:.3} m inside the island");
    assert!(
        (inside - INSIDE_THE_ISLAND_AS_DRAWN).abs() < 0.01,
        "{inside:.3} m"
    );
}

/// How near the centre the inner side of the semi-trailer comes when it enters
/// the circle from a straight road, by the degrees that it turns, in metres. Its
/// table is read as that of a steady turn, the one of the formula that the guide
/// gives for its two-axle vehicles (Slika D.1): the model only comes to its 2,81 m if
/// it goes on turning, and sweeps 0,34 m less in a single lap.
const FROM_A_STRAIGHT_ROAD: [(f64, f64); 3] = [(90.0, 5.76), (180.0, 4.21), (360.0, 3.15)];

#[test]
fn a_single_lap_sweeps_less_than_the_steady_turn_of_the_table() {
    let v = vehicle("hr-hc-semirremolque");
    let (trailer, radius) = (&v.units[1], v.min_front_axle_radius());
    let half = trailer.width / 2.0;
    for (degrees, nearest) in FROM_A_STRAIGHT_ROAD {
        let inner = turn(&v, degrees)
            .iter()
            .map(|f| {
                // The side comes nearest where its axle is.
                let (x, y) = f.units[1].world_point(0.0, half);
                x.hypot(y - radius)
            })
            .fold(f64::INFINITY, f64::min);
        println!("{degrees}°: {inner:.3} m");
        assert!((inner - nearest).abs() < 0.01, "{degrees}°: {inner:.3} m");
    }
}

/// The widths that the two trucks with a trailer sweep on the radii of
/// `SEMI_TRAILER`, in metres. The guide gives none, but says that they are smaller
/// than those of the tractor with semi-trailer (Dodatak D, p. 3).
const TRAILERS: [(&str, [f64; 7]); 2] = [
    (
        "hr-hc-camion-remolque-ejes-centrales",
        [7.15, 6.83, 5.82, 5.24, 4.85, 4.57, 4.35],
    ),
    (
        "hr-hc-camion-remolque",
        [6.03, 5.83, 5.13, 4.70, 4.40, 4.18, 4.01],
    ),
];

#[test]
fn the_trucks_with_a_trailer_sweep_less_than_the_semi_trailer() {
    for (id, widths) in TRAILERS {
        let v = vehicle(id);
        for ((r1, printed, _), width) in SEMI_TRAILER.into_iter().zip(widths) {
            let swept = r1 - inner_side(&v, r1);
            assert!((swept - width).abs() < 0.01, "{id}, {r1} m: {swept:.3} m");
            assert!(swept < printed, "{id}, {r1} m: {swept:.3} m");
        }
    }
}

/// The axles that Slika D.3 draws dotted on the trailer with a drawbar, in metres: its
/// front one behind the coupling, and its rear one behind that. They are the shortest
/// drawbar and the longest wheelbase of the ranges that the figure prints, 2.50 to
/// 3.20 m and 4.20 to 5.70 m: the guide says that both vary.
const DOTTED_AXLES: (f64, f64) = (2.5, 5.7);

/// How much more the truck would sweep with that trailer on the circle of the guide,
/// in metres. The library takes the 3,12 and 4,35 m that the figure dimensions. The
/// gap stays in sight here.
const DOTTED_SWEEPS_MORE: f64 = 0.66;

#[test]
fn with_its_dotted_axles_the_trailer_with_a_drawbar_would_sweep_more() {
    let v = vehicle("hr-hc-camion-remolque");
    let mut dotted = v.clone();
    dotted.units[1].towed_from_hitch = Some(DOTTED_AXLES.0);
    dotted.units[2].towed_from_hitch = Some(DOTTED_AXLES.1);
    let inner = inner_side(&dotted, CIRCLE.0);
    let more = inner_side(&v, CIRCLE.0) - inner;
    println!("{more:.3} m more");
    assert!((more - DOTTED_SWEEPS_MORE).abs() < 0.01, "{more:.3} m");
    let semi_trailer = inner_side(&vehicle("hr-hc-semirremolque"), CIRCLE.0);
    assert!(inner > semi_trailer, "{inner:.3} m");
}

/// Tabela 5.3.2 (p. 36), the two-axle vehicle whose rear axle is 7,00 m behind
/// its bumper, on the radii of the circle and wider, in metres: R1 and the width
/// that it sweeps.
const TWO_AXLES: [(f64, f64); 4] = [(12.5, 4.6), (15.0, 4.2), (18.0, 3.9), (21.5, 3.7)];

/// How much wider the library takes the truck than the 2,50 m of that table, in
/// metres.
const WIDER: f64 = 0.10;

/// Alone, the truck of the two combinations, with the centre of its two rear
/// axles 6,945 m behind its bumper, sweeps the widths of that row, but for its own
/// extra width.
#[test]
fn the_truck_alone_sweeps_the_row_of_its_rear_axles() {
    for (id, _) in TRAILERS {
        let truck = vehicle(id).without_trailers().expect("a towing truck");
        for (r1, printed) in TWO_AXLES {
            let wider = r1 - inner_side(&truck, r1) - printed;
            println!("{}, {r1} m: {wider:.3} m wider", truck.id);
            assert!((wider - WIDER).abs() < ROUNDING, "{r1} m: {wider:.3} m");
        }
    }
}

/// The widening of a lane for a truck with trailer or a tractor with semi-trailer
/// in the road regulation (NN 110/2001, 5.4.1): 42 / R, in metres, on a curve of
/// 45 m or more, measured at the axis of the road.
const WIDENING: (f64, f64) = (42.0, 45.0);

/// How much more than that the vehicles sweep beyond their width on the tightest
/// of those curves, with the front corner on its radius, in metres. The formula
/// fits the truck with a centre-axle trailer. The semi-trailer goes beyond it
/// because it turns on its last axle: as drawn, it would by 0,08 m. The trailer
/// with a drawbar asks for less, and the formula is the same for all three.
const BEYOND_THE_WIDENING: [(&str, f64); 3] = [
    ("hr-hc-semirremolque", 0.35),
    ("hr-hc-camion-remolque-ejes-centrales", 0.0),
    ("hr-hc-camion-remolque", -0.17),
];

#[test]
fn the_combinations_against_the_widening_of_the_road_regulation() {
    let (factor, radius) = WIDENING;
    let beyond = |v: &Vehicle| radius - inner_side(v, radius) - v.units[0].width - factor / radius;
    for (id, known) in BEYOND_THE_WIDENING {
        let more = beyond(&vehicle(id));
        println!("{id}: {more:.3} m");
        assert!((more - known).abs() < 0.01, "{id}: {more:.3} m");
    }
    let drawn = beyond(&as_drawn());
    assert!((drawn - 0.08).abs() < 0.01, "{drawn:.3} m");
}

/// The simulation sweeps the widths that these tests compute, at full lock and
/// after three laps, to 1 mm.
#[test]
fn the_simulation_sweeps_the_same_widths() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
        let expected = inner_side(&v, CIRCLE.0);
        println!("{}: {outer:.4} m, {inner:.4} m / {expected:.4} m", d.id);
        assert!((outer - CIRCLE.0).abs() < 0.001, "{}: {outer:.4}", d.id);
        assert!((inner - expected).abs() < 0.001, "{}: {inner:.4}", d.id);
    }
}
