//! South Sudan's design vehicles against the *South Sudan Low Volume Roads Design
//! Manual*, volume 1 (June 2013), of its Ministry of Roads and Bridges (MRB): the
//! dimensions of its Table 6.2 (p. 55), the widening of its curves (Table 6.14,
//! p. 74), the tightest curve of each class of road (Tables 6.3 and 6.17 to 6.24,
//! pp. 56 and 85 to 88) and its passing places (section 6.3.6, p. 65). The manual
//! draws none of its vehicles: it points to the diagrams of the Geometric Design
//! Manual of 2006, which could not be read. The minimum turning radius of the table
//! is checked in tests/published_radius.rs.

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
/// The row of the tractor-semitrailer adds up to more than the length that it
/// prints, which it keeps. Its axles go where Figure 5-3 of Ethiopia's *Geometric
/// Design Manual* (2013, p. 5-7) dimensions them on the same vehicle, and its king
/// pin where Ethiopia's has it.
const DESIGNS: [Design; 4] = [
    Design {
        id: "ss-mrb-utilitario",
        row: "4x4 Utility",
        length: 5.8,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "ss-mrb-camion",
        row: "Single unit truck",
        length: 11.0,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "ss-mrb-bus",
        row: "Single Unit bus",
        length: 12.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "ss-mrb-semirremolque",
        row: "Truck and Semi-trailer",
        length: 15.2,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[5.37],
    },
];

/// Each name ends with «(MRB)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (MRB)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. The table gives
/// the overall length alone: the tail of the tractor goes 1,35 m behind its rear
/// axle, and the semi-trailer starts 4,50 m from the front, as on Ethiopia's.
const BODIES: [&[f64]; 4] = [&[5.8], &[11.0], &[12.1], &[7.35, 10.7]];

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

/// The height that Table 6.2 prints for each vehicle («Height (m)»), in metres, in
/// the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 4] = [1.3, 4.1, 4.1, 4.1];

/// The one that does not take it: its row prints that of a low car, and the 4x4
/// takes that of a real one, which is higher.
const HIGHER_THAN_PRINTED: &str = "ss-mrb-utilitario";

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

const BUS: &str = "ss-mrb-bus";
const SEMITRAILER: &str = "ss-mrb-semirremolque";

/// The vehicles of Ethiopia's *Geometric Design Manual* (ERA, 2013), in the order of
/// `DESIGNS`: South Sudan's manual is based on the one of the same authority for the
/// same roads, whose table is this one, figure by figure.
const ETHIOPIAS: [&str; 4] = [
    "et-era-utilitario",
    "et-era-camion",
    "et-era-bus",
    "et-era-semirremolque",
];

/// How much longer the tail of the semi-trailer is than on Ethiopia's, in metres:
/// there the figure of the standard rules, 15,0 m long, and here the printed length,
/// 15,2 m.
const LONGER_TAIL: f64 = 0.20;

/// The four are Ethiopia's, axle by axle and with its angles, its king pin and its
/// heights, but for that tail: a correction to one goes to the other.
#[test]
fn the_vehicles_are_ethiopias_but_for_a_longer_tail() {
    for (d, other) in DESIGNS.iter().zip(ETHIOPIAS) {
        let (here, there) = (vehicle(d.id), vehicle(other));
        assert_eq!(here.max_steer, there.max_steer, "{}", d.id);
        assert_eq!(here.units.len(), there.units.len(), "{}", d.id);
        for (u, e) in here.units.iter().zip(&there.units) {
            let metres = |unit: &steerline_engine::vehicle::Unit| {
                [
                    unit.width,
                    unit.front_overhang,
                    unit.rear_axle.position,
                    unit.rear_axle.track,
                    unit.hitch_from_rear_axle.unwrap_or(0.0),
                    unit.towed_from_hitch.unwrap_or(0.0),
                    unit.height.as_ref().unwrap().metres,
                ]
            };
            assert_eq!(metres(u), metres(e), "{}", d.id);
            let longer = if u.towed_from_hitch.is_some() {
                LONGER_TAIL
            } else {
                0.0
            };
            assert!((u.length - e.length - longer).abs() < 1e-9, "{}", d.id);
            let tail = u.rear_overhang - e.rear_overhang;
            assert!((tail - longer).abs() < 1e-9, "{}: {tail} m", d.id);
        }
    }
}

/// The row of the tractor-semitrailer, in metres: its front overhang, its two
/// wheelbases («4.8 + 8.4 = 13.2») and its rear overhang; and the length that it
/// prints.
const ROW: [f64; 4] = [1.2, 4.8, 8.4, 1.8];
const PRINTED_LENGTH: f64 = 15.2;

/// How much more than its printed length the row adds up to, in metres. Its
/// wheelbase reaches the last axle, and its rear overhang starts at the one before,
/// 1,2 m ahead, as the figure of Ethiopia's manual shows. The printed length rules,
/// and what is over comes off the rear overhang: 0,8 m are left behind the last
/// axle, and not 1,8. The gap stays in sight here.
const SHORTER_THAN_ITS_PARTS: f64 = 1.0;

/// How much less its tail swings out for it on entering a turn at full lock, in
/// metres.
const TAIL_SWINGS_LESS: f64 = 0.029;

/// With the printed overhang behind its last axle, the vehicle would be 16,2 m long:
/// in the turn of 180° neither its inner path nor that of its front corner would
/// change, and its tail would swing out 3 cm more.
#[test]
fn the_semitrailer_keeps_its_printed_length_though_its_row_adds_up_to_more() {
    let row: f64 = ROW.iter().sum();
    assert!((row - PRINTED_LENGTH - SHORTER_THAN_ITS_PARTS).abs() < 1e-9);
    let d = &DESIGNS[3];
    assert_eq!((d.id, d.length), (SEMITRAILER, PRINTED_LENGTH));
    let last = d.axles[d.axles.len() - 1];
    assert!((last - ROW[..3].iter().sum::<f64>()).abs() < 1e-9, "{last}");
    let left = d.length - last;
    assert!(
        (ROW[3] - left - SHORTER_THAN_ITS_PARTS).abs() < 1e-9,
        "{left}"
    );

    let mut longer = vehicle(SEMITRAILER);
    let trailer = &mut longer.units[1];
    trailer.length += SHORTER_THAN_ITS_PARTS;
    trailer.rear_overhang += SHORTER_THAN_ITS_PARTS;
    let (short, long) = (
        table_turn(SEMITRAILER, SEMITRAILER_RADIUS),
        table_turn_of(&longer, SEMITRAILER_RADIUS),
    );
    assert!((short.inner - long.inner).abs() < 1e-9, "{} m", long.inner);
    assert!((short.outer - long.outer).abs() < 1e-9, "{} m", long.outer);
    let (here, there) = (tail_swing(&vehicle(SEMITRAILER)), tail_swing(&longer));
    println!("the tail swings out {here:.4} m, and {there:.4} m with 1,8 m behind it");
    let gap = there - here;
    assert!((gap - TAIL_SWINGS_LESS).abs() < 0.001, "{gap:.4} m");
}

/// The radius of the outer front wheel of the tractor-semitrailer (Table 6.2), in
/// metres.
const SEMITRAILER_RADIUS: f64 = 13.7;

/// A turn of `degrees` on it, as `v` drives it: the outer face of its outer front
/// wheel runs straight, along x, on the circle, centred on (0, 13,7), and straight
/// again.
fn turn_of(v: &Vehicle, degrees: f64) -> Path {
    let (straight, turned) = (40.0, degrees.to_radians());
    outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (-straight, 0.0),
        |s| ((s - straight) / SEMITRAILER_RADIUS).clamp(0.0, turned),
        2.0 * straight + SEMITRAILER_RADIUS * turned,
    )
}

/// How far the tail of the semi-trailer goes past the line of the side on which the
/// turn of 180° starts, in metres.
fn tail_swing(v: &Vehicle) -> f64 {
    let (tail, half) = (v.units[1].rear_overhang, v.units[1].width / 2.0);
    simulate(v, &turn_of(v, 180.0), 0.01)
        .iter()
        .map(|f| -f.units[1].world_point(-tail, -half).1)
        .fold(0.0, f64::max)
}

/// How near the centre of the turn of `degrees` the inner side of `v` comes, at its
/// rear axles, in metres.
fn inner_side(v: &Vehicle, degrees: f64) -> f64 {
    let mut nearest = f64::INFINITY;
    for f in &simulate(v, &turn_of(v, degrees), 0.01) {
        for (u, pose) in v.units.iter().zip(&f.units) {
            let (x, y) = pose.world_point(0.0, u.width / 2.0);
            nearest = nearest.min(x.hypot(y - SEMITRAILER_RADIUS));
        }
    }
    nearest
}

/// Without the figure of Ethiopia's manual, the row would be read with the king pin
/// over the rear axle of the tractor and 8,4 m from it to the centre of the two axles,
/// as in AASHTO's tables. The vehicle would sweep the same in the turns of 90° and
/// 180°, to 1 cm: the king pin that the figure puts ahead of the axle makes up for the
/// shorter wheelbase.
#[test]
fn the_row_read_without_the_figure_sweeps_the_same() {
    let taken = vehicle(SEMITRAILER);
    let mut literal = vehicle(SEMITRAILER);
    let front = 4.5;
    literal.units[0].hitch_from_rear_axle = Some(0.0);
    let trailer = &mut literal.units[1];
    trailer.front_overhang = ROW[0] + ROW[1] - front;
    trailer.towed_from_hitch = Some(ROW[2]);
    trailer.rear_axle.position = trailer.front_overhang + ROW[2];
    trailer.rear_overhang = trailer.length - trailer.rear_axle.position;
    for degrees in [90.0, 180.0] {
        let (a, b) = (inner_side(&taken, degrees), inner_side(&literal, degrees));
        println!("{degrees}°: inner side at {a:.3} m, and at {b:.3} m without it");
        assert!((a - b).abs() < 0.01, "{degrees}°: {a:.3}, {b:.3} m");
    }
}

/// What each vehicle sweeps at full lock in the turn of 180°, in metres, in the order
/// of `DESIGNS`: from the circle of its front corner to the point where its inner side
/// comes nearest to the centre. The outer face of its outer front wheel is on the
/// radius of the table from the start of the turn. The manual prints no swept widths.
const SWEPT_IN_180: [f64; 4] = [3.40, 5.18, 6.38, 7.24];

#[test]
fn each_vehicle_sweeps_its_width_in_the_turn_of_180_degrees() {
    let radii = [7.3, 12.8, 12.8, SEMITRAILER_RADIUS];
    for ((d, radius), width) in DESIGNS.iter().zip(radii).zip(SWEPT_IN_180) {
        let t = table_turn(d.id, radius);
        let swept = t.outer - t.inner;
        println!("{}: sweeps {swept:.3} m", d.id);
        assert!((swept - width).abs() < 0.0075, "{}: {swept:.3} m", d.id);
    }
}

/// How long the text on passing places says that the bus is (section 6.3.6, p. 65),
/// in metres. No sum of its row gives it: it is its turning radius, in the last
/// column.
const BUS_LENGTH_IN_THE_TEXT: f64 = 12.8;

/// How much shorter the bus is, in metres: its row adds up to the 12,1 m that it
/// prints, and it rules. The gap stays in sight here.
const BUS_SHORTER_THAN_THE_TEXT: f64 = 0.70;

/// A passing place, in metres: its length, which is to be «twice this length» and
/// for which 25 m «will be sufficient», and the width for two design vehicles with
/// 1,1 m between them.
const PASSING_PLACE: (f64, f64) = (25.0, 6.3);

/// Two buses of the row fit in the length of a passing place one behind the other, and
/// two of the text do not; and two side by side need its width.
#[test]
fn the_bus_has_the_length_of_its_row() {
    let v = vehicle(BUS);
    let u = &v.units[0];
    let row = u.front_overhang + v.wheelbase() + u.rear_overhang;
    assert!((row - DESIGNS[2].length).abs() < 1e-9, "{row} m");
    let gap = BUS_LENGTH_IN_THE_TEXT - u.length;
    assert!((gap - BUS_SHORTER_THAN_THE_TEXT).abs() < 1e-9, "{gap} m");
    let (length, width) = PASSING_PLACE;
    assert!(2.0 * u.length < length && 2.0 * BUS_LENGTH_IN_THE_TEXT > length);
    assert!((2.0 * u.width + 1.1 - width).abs() < 1e-9);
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

/// The radius of the first rear axle of `v` in a steady turn with the centre of its
/// front axle on a curve of `radius`, which must not be tighter than full lock.
fn rear_axle_on(v: &Vehicle, radius: f64) -> f64 {
    let wheelbase = v.wheelbase();
    let rear = (radius * radius - wheelbase * wheelbase).sqrt();
    assert!(rear >= v.min_rear_axle_radius(), "{}: {radius} m", v.id);
    rear
}

/// Table 6.14 (p. 74): how much a single-lane road widens in a curve, by the radius of
/// the curve, in metres.
const WIDENING: [(f64, f64); 4] = [(20.0, 1.5), (30.0, 1.0), (40.0, 0.75), (60.0, 0.5)];

/// How much farther in than that the last axles of the tractor-semitrailer run, in
/// metres: the roads that take it as their design vehicle, those of the class DC4,
/// have two lanes.
const SEMITRAILER_NEEDS_MORE: [f64; 4] = [1.00, 0.605, 0.44, 0.285];

/// The widening is how far in the rear axle of the bus runs in a steady turn with
/// the centre of its front axle on the radius of the curve, to 2 cm. The manual does
/// not say how it was worked out.
#[test]
fn the_single_lane_roads_widen_for_the_bus() {
    let (bus, semitrailer) = (vehicle(BUS), vehicle(SEMITRAILER));
    let run_in = |v: &Vehicle, radius: f64| {
        let axles = steady_rear_axles(v, rear_axle_on(v, radius)).unwrap();
        radius - axles[axles.len() - 1]
    };
    for ((radius, widening), more) in WIDENING.into_iter().zip(SEMITRAILER_NEEDS_MORE) {
        let (b, s) = (run_in(&bus, radius), run_in(&semitrailer, radius));
        println!("{radius} m: {widening} m; the bus {b:.3} m, the semi-trailer {s:.3} m");
        assert!((b - widening).abs() < 0.022, "{radius} m: {b:.3} m");
        assert!((s - widening - more).abs() < 0.0075, "{radius} m: {s:.3} m");
    }
}

/// The tightest curve of each class of road, that of its hairpins on escarpments
/// (Tables 6.17 to 6.23), in metres: the class, its design vehicle in Table 6.3, the
/// radius on the axis of the road, the narrower of the widths that it has there,
/// paved and unpaved, with its shoulders, and the widening of Table 6.14, which goes
/// on the inside and which the class DC1 does not have.
const HAIRPINS: [(&str, &str, f64, f64, f64); 4] = [
    ("DC4", SEMITRAILER, 15.0, 7.0, 1.5),
    ("DC3", BUS, 15.0, 6.5, 1.5),
    ("DC2", BUS, 13.0, 5.3, 1.5),
    ("DC1", "ss-mrb-utilitario", 13.0, 4.5, 0.0),
];

/// The room that each one leaves on the inside and on the outside, in metres.
const ROOM: [(f64, f64); 4] = [(0.16, 1.87), (1.38, 1.03), (0.40, 0.34), (0.75, 0.99)];

/// How far past the inner edge of that curve of the class DC1 the inner side of the
/// two larger rigid vehicles runs, in metres: the manual says that the standard of
/// the lowest class is insufficient for them (p. 55).
const OVER_THE_LOWEST_CLASS: [(&str, f64); 2] = [("ss-mrb-camion", 0.79), (BUS, 1.50)];

/// Alone on the road, in a steady turn with the centre of its front axle on the axis,
/// the design vehicle of each class stays on its tightest curve.
#[test]
fn each_class_of_road_takes_its_design_vehicle_round_its_tightest_curve() {
    let room = |id: &str, radius: f64, road: f64, widening: f64| {
        let v = vehicle(id);
        let (outer, inner) = ring(&v, rear_axle_on(&v, radius)).unwrap();
        let half = road / 2.0;
        (inner - (radius - half - widening), radius + half - outer)
    };
    for ((class, id, radius, road, widening), (inside, outside)) in HAIRPINS.into_iter().zip(ROOM) {
        let (a, b) = room(id, radius, road, widening);
        println!("{class}: {id} leaves {a:.3} m on the inside and {b:.3} m on the outside");
        assert!((a - inside).abs() < 0.0075, "{class}: {a:.3} m");
        assert!((b - outside).abs() < 0.0075, "{class}: {b:.3} m");
    }
    let (_, _, radius, road, widening) = HAIRPINS[3];
    for (id, over) in OVER_THE_LOWEST_CLASS {
        let (inside, _) = room(id, radius, road, widening);
        assert!((inside + over).abs() < 0.0075, "{id}: {inside:.3} m");
    }
}

/// Table 6.24 (p. 88): the least radius of a road for basic access, «12m absolute but
/// up to 20m depending on expected vehicles», in metres.
const BASIC_ACCESS: f64 = 12.0;

/// The tightest curve, by the centre of its front axle, that each vehicle takes at
/// full lock, in metres, in the order of `DESIGNS`: the tractor-semitrailer is one of
/// those that need more than the least.
const TIGHTEST_CURVE: [f64; 4] = [6.39, 11.70, 11.78, 12.49];

#[test]
fn all_but_the_semitrailer_take_the_least_radius_of_basic_access() {
    for (d, tightest) in DESIGNS.iter().zip(TIGHTEST_CURVE) {
        let radius = vehicle(d.id).min_front_axle_radius();
        assert!((radius - tightest).abs() < 0.0075, "{}: {radius:.3}", d.id);
        assert_eq!(radius < BASIC_ACCESS, d.id != SEMITRAILER, "{}", d.id);
    }
}

/// Every vehicle can go round and round at full lock, the semi-trailer too, and the
/// simulation sweeps the rings that these tests compute, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_rings_at_full_lock() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let (outer, inner) = ring(&v, v.min_rear_axle_radius()).unwrap();
        let (o, i) = steady_radii(&v, v.min_front_axle_radius());
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: {i:.4} to {o:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}
