//! Ethiopia's design vehicles against the *Geometric Design Manual – 2013* of its
//! Ethiopian Roads Authority (ERA): the dimensions of its Table 5-2 (p. 5-5), the
//! turns of its Figures 5-2 and 5-3 (pp. 5-6 and 5-7), the radii of its switchback
//! curves (section 8.9, pp. 8-18 and 8-19) and the width of its turning roadways
//! (Table 11-7, p. 11-19). The minimum turning radius of the table is checked in
//! tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{
    outer_wheel_path, steady_radii, steady_rear_axles, table_turn, table_turn_of, vehicle,
};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::Path;
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The 4x4 takes the height of a real one, and not the 1,3 m that its row prints.
/// The row of the tractor-semitrailer does not add up to its length: it counts
/// twice the 1,2 m between the two axles of the semi-trailer. Its dimensions are
/// those of Figure 5-3, which add up, and its king pin is read on the arc that the
/// figure draws.
const DESIGNS: [Design; 4] = [
    Design {
        id: "et-era-utilitario",
        row: "4x4 Utility",
        length: 5.8,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "et-era-camion",
        row: "Single unit truck",
        length: 11.0,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "et-era-bus",
        row: "Single unit bus",
        length: 12.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "et-era-semirremolque",
        row: "Truck + semi-trailer",
        length: 15.0,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[5.37],
    },
];

/// Each name ends with «(ERA)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (ERA)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. Figure 5-3 gives
/// the overall length alone: the tail of the tractor goes 1,35 m behind its rear
/// axle, and the semi-trailer starts where the arc cuts the sides, 4,50 m from the
/// front.
const BODIES: [&[f64]; 4] = [&[5.8], &[11.0], &[12.1], &[7.35, 10.5]];

#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (u, length) in units.iter().zip(lengths) {
            assert!((u.length - length).abs() < MM, "{}: {} m", d.id, u.length);
        }
    }
}

/// The height that Table 5-2 prints for each vehicle («Height (m)»), in metres, in
/// the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 4] = [1.3, 4.1, 4.1, 4.1];

/// The one that does not take it: its row prints that of a low car, and the 4x4
/// takes that of a real one, which is higher.
const HIGHER_THAN_PRINTED: &str = "et-era-utilitario";

/// Each vehicle takes the height of its row, but the 4x4.
#[test]
fn no_vehicle_is_lower_than_its_row_prints() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            if d.id == HIGHER_THAN_PRINTED {
                assert!(height.metres > printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Reference), "{}", d.id);
            } else {
                assert_eq!(height.metres, printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
            }
        }
    }
}

const SEMITRAILER: &str = "et-era-semirremolque";

/// How much shorter than Table 5-2 prints the tractor-semitrailer is, in metres. Its
/// row prints 15,2 m and adds up to 16,2: its wheelbase reaches the last axle, and
/// its rear overhang starts at the one before. The dimensions of Figure 5-3 add up
/// to the 15,0 m that it prints, and they govern. The gap stays in sight here.
const SHORTER_THAN_ITS_TABLE: f64 = 0.20;

/// The row and the figure agree but for the 1,2 m of the pair, which the row counts
/// twice. With the length of the table, only the tail would go farther back: in the
/// turn of 180°, neither the inner path nor that of the front corner would change,
/// and the tail would swing out less than 1 cm more.
#[test]
fn the_semitrailer_has_the_length_of_its_figure() {
    let row: f64 = [1.2, 4.8, 8.4, 1.8].iter().sum();
    let figure: f64 = [1.2, 4.8, 7.2, 1.2, 0.6].iter().sum();
    assert!((row - 1.2 - figure).abs() < 1e-9, "{row}, {figure} m");
    assert!((15.2 - figure - SHORTER_THAN_ITS_TABLE).abs() < 1e-9);
    assert!((DESIGNS[3].length - figure).abs() < 1e-9);
    let mut longer = vehicle(SEMITRAILER);
    let trailer = &mut longer.units[1];
    trailer.length += SHORTER_THAN_ITS_TABLE;
    trailer.rear_overhang += SHORTER_THAN_ITS_TABLE;
    let (short, long) = (table_turn(SEMITRAILER, 13.7), table_turn_of(&longer, 13.7));
    assert!((short.inner - long.inner).abs() < 1e-9, "{} m", long.inner);
    assert!((short.outer - long.outer).abs() < 1e-9, "{} m", long.outer);
    // How far the tail goes past the line of the side on which the turn starts.
    let swing = |v: &Vehicle| {
        let (tail, half) = (v.units[1].rear_overhang, v.units[1].width / 2.0);
        simulate(v, &path_to_exit(v, 13.7, 180.0), 0.01)
            .iter()
            .map(|f| -f.units[1].world_point(-tail, -half).1)
            .fold(0.0, f64::max)
    };
    let (here, there) = (swing(&vehicle(SEMITRAILER)), swing(&longer));
    println!("the tail swings out {here:.4} m, and {there:.4} m with the table's length");
    assert!(
        (0.0..0.01).contains(&(there - here)),
        "{here:.4}, {there:.4}"
    );
}

/// The turn of Figure 5-3 to the exit at `degrees`, as `v` drives it: the outer
/// face of its outer front wheel runs straight, along x, on a circle of `radius`
/// centred on (0, `radius`) and straight again.
fn path_to_exit(v: &Vehicle, radius: f64, degrees: f64) -> Path {
    let (straight, turned) = (40.0, degrees.to_radians());
    outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (-straight, 0.0),
        |s| ((s - straight) / radius).clamp(0.0, turned),
        2.0 * straight + radius * turned,
    )
}

/// In that turn, how far from the centre the front corner of `v` gets while its
/// outer front wheel is on the circle, and how near it the outer faces of its rear
/// wheels come.
fn turn_to_exit(v: &Vehicle, radius: f64, degrees: f64) -> (f64, f64) {
    let (half, turned) = (v.units[0].width / 2.0, degrees.to_radians());
    let path = path_to_exit(v, radius, degrees);
    let from_centre = |p: (f64, f64)| p.0.hypot(p.1 - radius);
    let (mut corner, mut inner) = (0.0_f64, f64::INFINITY);
    let mut turning = false;
    for f in &simulate(v, &path, 0.01) {
        let front = f.units[0];
        let wheel = front.world_point(v.wheelbase(), -half);
        turning |= wheel.0 >= 0.0;
        if !turning {
            continue;
        }
        // How far round the centre the wheel is: beyond the exit, on its line.
        if (0.0..=turned).contains(&wheel.0.atan2(radius - wheel.1)) {
            let ahead = v.units[0].rear_axle.position;
            corner = corner.max(from_centre(front.world_point(ahead, -half)));
        }
        for (u, pose) in v.units.iter().zip(&f.units) {
            inner = inner.min(from_centre(pose.world_point(0.0, u.width / 2.0)));
        }
    }
    (corner, inner)
}

/// The radii of Figure 5-3 (p. 5-7), in metres: that of the path of the outer
/// front wheel, «R2 = 12.5», and that of the path of the front corner,
/// «OVERHANG», «B=0.5m» farther out.
const FIGURE_WHEEL: f64 = 12.5;
const FIGURE_CORNER: f64 = 13.0;

/// The exits of that figure: (degrees, how near the centre the path of the «INNER
/// REAR WHEEL» comes, in metres). The figure does not print it: it is read on the
/// drawing to 5 cm, with R2 and the 15,0 m of the vehicle as its scales. By the
/// first exit, at 30°, the corner has not reached its own circle yet, and it is
/// left out.
const EXITS: [(f64, f64); 5] = [
    (60.0, 7.38),
    (90.0, 6.63),
    (120.0, 6.01),
    (150.0, 5.55),
    (180.0, 5.48),
];

/// With its outer front wheel on R2, how much nearer the centre than on its figure
/// the inner rear wheel passes, exit by exit, in metres. The table makes the
/// vehicle 0,1 m wider than the figure says, and in the turns of 60°, 90° and 180°
/// the king pin, at the centre of the arc that the figure draws, goes farther ahead
/// than its path asks for.
const NEARER_THAN_DRAWN: [f64; 5] = [0.17, 0.19, 0.12, 0.05, 0.25];

/// On the line of its figure, the front corner of the tractor-semitrailer passes on
/// the printed path, to 3 cm, and it sweeps more on the inside than the figure
/// draws, on every exit.
#[test]
fn on_the_line_of_its_figure_the_semitrailer_sweeps_more_than_it_draws() {
    let v = vehicle(SEMITRAILER);
    for ((degrees, drawn), nearer) in EXITS.into_iter().zip(NEARER_THAN_DRAWN) {
        let (corner, inner) = turn_to_exit(&v, FIGURE_WHEEL, degrees);
        println!("{degrees}°: corner {corner:.3} m, inner {inner:.3} m, drawn {drawn} m");
        assert!((corner - FIGURE_CORNER).abs() < 0.03, "{corner:.3} m");
        let gap = drawn - inner;
        assert!((gap - nearer).abs() < 0.0075, "{degrees}°: {gap:.3} m");
    }
}

/// With its king pin over the rear axle of the tractor, the semi-trailer would
/// sweep less than its figure draws: in the turn of 180°, its inner rear wheel
/// would pass 0,27 m farther from the centre.
#[test]
fn the_king_pin_goes_ahead_of_the_axle_of_the_tractor() {
    let mut v = vehicle(SEMITRAILER);
    let ahead = -v.units[0].hitch_from_rear_axle.unwrap();
    v.units[0].hitch_from_rear_axle = Some(0.0);
    let trailer = &mut v.units[1];
    trailer.front_overhang += ahead;
    trailer.towed_from_hitch = trailer.towed_from_hitch.map(|towed| towed - ahead);
    let (degrees, drawn) = EXITS[4];
    let gap = turn_to_exit(&v, FIGURE_WHEEL, degrees).1 - drawn;
    assert!((gap - 0.27).abs() < 0.0075, "{gap:.3} m");
}

/// How much narrower than its figure the tractor-semitrailer sweeps at full lock,
/// exit by exit, in metres: the figure turns on 12,5 m, and the 13,7 m of
/// Table 5-2 ask for the smaller angle, which governs. The gaps stay in sight here:
/// the largest one is not that of the turn of 180°, but that of 150°.
const SEMITRAILER_NARROWER: [f64; 5] = [0.0, 0.06, 0.23, 0.40, 0.28];

/// The swept width is taken on both sides from the circle of the front corner to
/// the point of the path of the inner rear wheel nearest the centre.
#[test]
fn at_full_lock_the_semitrailer_sweeps_less_than_its_figure_draws() {
    let v = vehicle(SEMITRAILER);
    for ((degrees, drawn), narrower) in EXITS.into_iter().zip(SEMITRAILER_NARROWER) {
        let (corner, inner) = turn_to_exit(&v, 13.7, degrees);
        let (swept, figure) = (corner - inner, FIGURE_CORNER - drawn);
        println!("{degrees}°: sweeps {swept:.3} m, its figure {figure:.2} m");
        let gap = figure - swept;
        assert!((gap - narrower).abs() < 0.0075, "{degrees}°: {gap:.3} m");
    }
}

/// The radii that Figure 5-2 (p. 5-6) prints for the bus besides the 12,8 m of its
/// outer front wheel: that of its front corner («14.1m MAX.») and that of its inner
/// rear wheel («7.4m MIN.»), in metres.
const BUS_OUTER: f64 = 14.1;
const BUS_INNER: f64 = 7.4;

/// How far outside the printed inner radius the inner side of the bus passes, in
/// metres: in a steady turn, and in the 180° turn of the figure, which ends before
/// the bus gets there. With the wheels at the sides of the body, as on Kenya's
/// bus, whose figure prints the same radii, the three are not those of one angle,
/// and the smallest, that of the turning radius, governs. The gaps stay in sight
/// here.
const BUS_INNER_UNREACHED: f64 = 0.30;
const BUS_INNER_UNREACHED_IN_180: f64 = 0.35;

/// The front corner of the bus passes on its printed radius, or up to 5 cm outside
/// it, and its inner side, outside its own.
#[test]
fn the_bus_turns_on_the_outer_radius_of_its_figure() {
    let v = vehicle("et-era-bus");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    let t = table_turn("et-era-bus", 12.8);
    println!(
        "steady: {outer:.3} and {inner:.3} m; 180°: {:.3} and {:.3} m",
        t.outer, t.inner
    );
    for (corner, side, unreached) in [
        (outer, inner, BUS_INNER_UNREACHED),
        (t.outer, t.inner, BUS_INNER_UNREACHED_IN_180),
    ] {
        assert!((0.0..=0.05).contains(&(corner - BUS_OUTER)), "{corner:.3}");
        let gap = side - BUS_INNER;
        assert!((gap - unreached).abs() < 0.0075, "{gap:.3}");
    }
}

/// The figure draws the wheels of the bus astride the sides of its body. With their
/// outer faces 0,13 m outside them, its three radii come from one angle, 40,592°,
/// to 5 cm: a tighter turn, on wheels that stand out of the body, which the library
/// does not take.
#[test]
fn with_its_wheels_astride_the_sides_the_bus_would_keep_its_three_radii() {
    let mut v = vehicle("et-era-bus");
    let outside = 0.13;
    let unit = &mut v.units[0];
    unit.rear_axle.track += 2.0 * outside;
    unit.steer_axle.as_mut().unwrap().track += 2.0 * outside;
    let half = unit.width / 2.0 + outside;
    let l = v.wheelbase();
    v.max_steer = (l / ((12.8 * 12.8 - l * l).sqrt() - half)).atan();
    let angle = v.max_steer.to_degrees();
    assert!((angle - 40.592).abs() < 0.001, "{angle:.4}°");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    for (radius, printed) in [(outer, BUS_OUTER), (inner, BUS_INNER)] {
        assert!(
            (radius - printed).abs() < 0.05,
            "{radius:.3} m, not {printed}"
        );
    }
}

/// Section 8.9 (p. 8-18) gives the truck and the tractor-semitrailer a minimum
/// outer radius of 12,5 m in the switchback curves, that of the outer front wheel
/// of Figure 5-3, and these inner radii, in metres. For the truck it points to a
/// figure that this edition does not have.
const SWITCHBACK_INNER: [(&str, f64); 2] = [("et-era-camion", 8.0), (SEMITRAILER, 6.0)];

/// How far outside them the inner side of each passes at full lock, in metres, in a
/// steady turn of the truck and in the 180° turn of the semi-trailer: the table asks
/// for a wider turn than that section, on 12,8 and 13,7 m, and it governs. The gaps
/// stay in sight here.
const SWITCHBACK_INNER_UNREACHED: [f64; 2] = [0.43, 0.92];

/// With its wheel on the 12,5 m of that section, the truck keeps its inner radius, to
/// its rounding, and the semi-trailer passes inside its own. At full lock, both pass
/// outside, but the semi-trailer sweeps more than the 7,0 m between the 6,0 m and the
/// 13,0 m of its front corner.
#[test]
fn the_switchback_radii_ask_for_a_tighter_turn_than_the_table() {
    let [(truck, truck_inner), (semitrailer, semitrailer_inner)] = SWITCHBACK_INNER;
    let v = vehicle(truck);
    let axle = |wheel: f64| {
        let l = v.wheelbase();
        ((wheel * wheel - l * l).sqrt() - v.units[0].width / 2.0).hypot(l)
    };
    let on_the_figure = steady_radii(&v, axle(FIGURE_WHEEL)).1;
    let at_full_lock = steady_radii(&v, v.min_front_axle_radius()).1;
    println!("{truck}: {on_the_figure:.3} m, and {at_full_lock:.3} m at full lock");
    assert!(
        (on_the_figure - truck_inner).abs() < 0.1,
        "{on_the_figure:.3}"
    );
    let gap = at_full_lock - truck_inner;
    assert!(
        (gap - SWITCHBACK_INNER_UNREACHED[0]).abs() < 0.0075,
        "{gap:.3}"
    );

    let on_the_figure = table_turn(semitrailer, FIGURE_WHEEL);
    let at_full_lock = table_turn(semitrailer, 13.7);
    println!(
        "{semitrailer}: {:.3} m, and {:.3} m at full lock",
        on_the_figure.inner, at_full_lock.inner
    );
    assert!(on_the_figure.inner < semitrailer_inner);
    let gap = at_full_lock.inner - semitrailer_inner;
    assert!(
        (gap - SWITCHBACK_INNER_UNREACHED[1]).abs() < 0.0075,
        "{gap:.3}"
    );
    let swept = at_full_lock.outer - at_full_lock.inner;
    assert!(swept > FIGURE_CORNER - semitrailer_inner, "{swept:.3} m");
}

/// Outer and inner radius of the ring that `v` sweeps in a steady turn with its
/// first rear axle on `rear`: its farthest corner and its nearest side, or `None`
/// on a circle that its trailer cannot hold.
fn ring(v: &Vehicle, rear: f64) -> Option<(f64, f64)> {
    let axles = steady_rear_axles(v, rear)?;
    let (mut outer, mut inner) = (0.0_f64, f64::INFINITY);
    for (r, u) in axles.iter().zip(&v.units) {
        let half = u.width / 2.0;
        let ahead = u.rear_axle.position;
        outer = outer.max((r + half).hypot(ahead.max(u.length - ahead)));
        inner = inner.min(r - half);
    }
    Some((outer, inner))
}

/// The tightest steady turn of `v` whose ring meets `fits`, by the radius of its
/// first rear axle: never tighter than full lock. A ring that meets it meets it in
/// every wider turn.
fn tightest(v: &Vehicle, fits: impl Fn((f64, f64)) -> bool) -> f64 {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 200.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if ring(v, middle).is_some_and(&fits) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// Every vehicle can go round and round at full lock: the semi-trailer does not
/// close in to the centre.
#[test]
fn every_vehicle_holds_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(ring(&v, v.min_rear_axle_radius()).is_some(), "{}", d.id);
    }
}

/// The inner and the outer edge of the carriageway of a switchback curve for one
/// DV4, in metres: that of Figure 8-5 (p. 8-19), «Ri = 6m» and «Rs = 14m», laid out
/// with the turn of Figure 5-3; and that of the *Manual for Low Volume Roads* of the
/// same authority (Part B, 2016, p. B-104), at least 8 m wide and with 13 m of
/// radius on its centre line.
const SWITCHBACKS: [(f64, f64); 2] = [(6.0, 14.0), (9.0, 17.0)];

/// How far outside the outer edge of each one the front corner of the
/// tractor-semitrailer passes, in metres: at full lock, its table does not let it
/// turn as tightly as the first one asks. The gap stays in sight here.
const OVER_THE_SWITCHBACK: [f64; 2] = [0.17, 0.0];

/// With its front corner on the outer edge, or at full lock, the inner side of the
/// tractor-semitrailer stays outside the inner one, also going round and round.
#[test]
fn the_semitrailer_takes_the_switchbacks_but_for_a_corner() {
    let v = vehicle(SEMITRAILER);
    for ((ri, rs), over) in SWITCHBACKS.into_iter().zip(OVER_THE_SWITCHBACK) {
        let (outer, inner) = ring(&v, tightest(&v, |(outer, _)| outer >= rs)).unwrap();
        println!("{ri} to {rs} m: {inner:.3} to {outer:.3} m");
        assert!((outer - rs - over).abs() < 0.0075, "{outer:.3}, {rs} m");
        assert!(inner > ri, "{inner:.3} m, inside {ri} m");
    }
}

/// Table 11-7 (p. 11-19): the width of a turning roadway with one lane and no room
/// to pass a stalled vehicle (Case 1), by its inner radius, in metres.
const INNER_EDGES: [f64; 8] = [15.0, 20.0, 30.0, 40.0, 60.0, 80.0, 100.0, 150.0];

/// The widths of its three traffic conditions: A, too few trucks to influence the
/// design; B, enough trucks, and C, enough semi-trailers.
const CONDITION_A: [f64; 8] = [4.0, 4.0, 4.0, 3.7, 3.7, 3.7, 3.7, 3.7];
const CONDITION_B: [f64; 8] = [5.5, 5.2, 4.9, 4.9, 4.9, 4.6, 4.6, 4.3];
const CONDITION_C: [f64; 8] = [7.9, 6.7, 6.4, 6.4, 5.2, 5.2, 4.9, 4.6];

/// The room that each vehicle leaves free, in the order of `DESIGNS`, in metres:
/// the table gives roadways, not swept paths, and does not say how much of it is
/// clearance.
const ROOM: [([f64; 8], [f64; 8]); 4] = [
    (
        CONDITION_A,
        [1.37, 1.49, 1.61, 1.38, 1.45, 1.49, 1.51, 1.54],
    ),
    (
        CONDITION_B,
        [1.17, 1.23, 1.33, 1.56, 1.79, 1.61, 1.69, 1.49],
    ),
    (
        CONDITION_B,
        [0.40, 0.61, 0.89, 1.21, 1.55, 1.43, 1.54, 1.39],
    ),
    (
        CONDITION_C,
        [2.36, 1.77, 2.16, 2.54, 1.74, 1.95, 1.78, 1.65],
    ),
];

/// With its inner side on the inner edge, each vehicle sweeps less than the roadway
/// of its condition.
#[test]
fn each_vehicle_fits_the_turning_roadways() {
    for (d, (widths, room)) in DESIGNS.iter().zip(ROOM) {
        let v = vehicle(d.id);
        for ((edge, width), room) in INNER_EDGES.into_iter().zip(widths).zip(room) {
            let (outer, inner) = ring(&v, tightest(&v, |(_, inner)| inner >= edge)).unwrap();
            let free = width - (outer - inner);
            println!("{}, {edge} m: {free:.3} m of {width} m free", d.id);
            assert!((inner - edge).abs() < 0.001, "{}, {edge} m", d.id);
            assert!(
                (free - room).abs() < 0.0075,
                "{}, {edge} m: {free:.3}",
                d.id
            );
        }
    }
}

/// The simulation sweeps the rings that these tests compute, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_rings() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = v.min_rear_axle_radius();
        let (outer, inner) = ring(&v, rear).unwrap();
        let (o, i) = steady_radii(&v, v.min_front_axle_radius());
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: {i:.4} to {o:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}
