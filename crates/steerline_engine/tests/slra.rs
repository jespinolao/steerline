//! Sierra Leone's design vehicles against the *Manual for Low Volume Roads*, Part A
//! (2019), of its Sierra Leone Roads Authority (SLRA): the dimensions of its Table
//! A.5.2 (p. 43), its hairpin bends (6.7.4, p. 67), the curves of the smallest
//! radius of its roads (Appendix A.2, pp. 94, 100 and 106), with their widening
//! (Table A.6.10, p. 65), and the smallest radii that it gives by speed (Table A.6.8,
//! p. 64). The manual draws none of its vehicles and prints no turning paths. The minimum design
//! turning radius of the table is checked in tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{minimum_turn, minimum_turn_of, steady_radii, steady_rear_axles, vehicle};
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_friction::{table_friction, Standard};
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The row of the tractor-semitrailer does not add up to its length and gives one
/// wheelbase, 13,2 m. The Ethiopian manual that the table names as its origin
/// splits it, 4,8 and 8,4 m, and the figure of that country's design manual puts
/// the last 1,2 m between the two axles of the semi-trailer and shows its king pin.
const DESIGNS: [Design; 3] = [
    Design {
        id: "sl-slra-bus",
        row: "Single unit bus",
        length: 12.1,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "sl-slra-camion",
        row: "Single unit truck",
        length: 11.0,
        widths: &[2.6],
        heights: &[4.1],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "sl-slra-semirremolque",
        row: "Truck and semi - trailer",
        length: 15.2,
        widths: &[2.6, 2.6],
        heights: &[4.1, 4.1],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[5.37],
    },
];

/// Each name ends with «(SLRA)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (SLRA)");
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

const SEMITRAILER: &str = "sl-slra-semirremolque";

/// The length of each body, in metres, in the order of `DESIGNS`. The table prints
/// the overall length alone: the tractor ends 1,35 m behind its rear axle, and the
/// semi-trailer starts 4,50 m from the front, as on Ethiopia's.
const BODIES: [&[f64]; 3] = [&[12.1], &[11.0], &[7.35, 10.7]];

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

/// The front overhang, the wheelbase and the rear overhang that the table prints for
/// each vehicle, in metres, in the order of `DESIGNS`.
const ROWS: [[f64; 3]; 3] = [[2.1, 7.6, 2.4], [1.5, 6.5, 3.0], [1.2, 13.2, 1.8]];

/// How much shorter than the sum of its row the tractor-semitrailer is, in metres.
/// The row adds up to 16,2 m and prints 15,2: like the Ethiopian one it comes from,
/// it counts twice the 1,2 m between the two axles of the semi-trailer, because its
/// wheelbase reaches the last one and its rear overhang starts at the one before.
/// The printed length governs. The gap stays in sight here.
const SHORTER_THAN_ITS_ROW: f64 = 1.0;

/// The bus and the truck keep their rows. The tractor-semitrailer keeps the front
/// overhang and the wheelbase, to its last axle, and what is left of its length goes
/// behind it: 0,8 m, which are 2,0 m from the axle before, and not less than the
/// 1,8 m printed.
#[test]
fn each_vehicle_keeps_its_row() {
    for (d, [front, wheelbase, rear]) in DESIGNS.iter().zip(ROWS) {
        let v = vehicle(d.id);
        assert!((v.units[0].front_overhang - front).abs() < MM, "{}", d.id);
        let left_out = front + wheelbase + rear - d.length;
        if d.id != SEMITRAILER {
            assert!(left_out.abs() < 1e-9, "{}: {left_out} m", d.id);
            assert!((v.wheelbase() - wheelbase).abs() < MM, "{}", d.id);
            assert!((v.units[0].rear_overhang - rear).abs() < MM, "{}", d.id);
            continue;
        }
        assert!(
            (left_out - SHORTER_THAN_ITS_ROW).abs() < 1e-9,
            "{left_out} m"
        );
        let &[first, .., before, last] = d.axles else {
            panic!("{}: not a tractor with a semi-trailer", d.id);
        };
        assert!((last - first - wheelbase).abs() < 1e-9);
        assert!((last - before - 1.2).abs() < 1e-9);
        assert!((d.length - last - 0.8).abs() < 1e-9);
        assert!(d.length - before >= rear);
    }
}

/// The height of each vehicle is the one of its row, 4,1 m.
#[test]
fn each_height_is_the_printed_one() {
    for d in &DESIGNS {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            assert_eq!(height.metres, 4.1, "{}", d.id);
            assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
        }
    }
}

/// Ethiopia's design vehicles, whose rows are those of this table: (id, its twin).
const TWINS: [(&str, &str); 3] = [
    ("sl-slra-bus", "et-era-bus"),
    ("sl-slra-camion", "et-era-camion"),
    (SEMITRAILER, "et-era-semirremolque"),
];

/// How much longer than its twin the tractor-semitrailer is, in metres, all of it
/// behind its last axle: Ethiopia's takes the 15,0 m of its figure, and this one,
/// the 15,2 m of its table.
const LONGER_THAN_ITS_TWIN: f64 = 0.20;

/// Each has the plan, the height and the steering angle of its twin, but for the
/// tail of the semi-trailer.
#[test]
fn they_turn_like_the_vehicles_of_ethiopia() {
    for (id, twin) in TWINS {
        let (own, other) = (vehicle(id), vehicle(twin));
        assert_eq!(own.max_steer, other.max_steer, "{id}");
        assert_eq!(own.units.len(), other.units.len(), "{id}");
        for (n, (a, b)) in own.units.iter().zip(&other.units).enumerate() {
            let tail = if n == 1 { LONGER_THAN_ITS_TWIN } else { 0.0 };
            for (x, y) in [
                (a.length, b.length + tail),
                (a.width, b.width),
                (a.front_overhang, b.front_overhang),
                (a.rear_overhang, b.rear_overhang + tail),
                (a.rear_axle.position, b.rear_axle.position),
            ] {
                assert!((x - y).abs() < MM, "{id}, unit {n}: {x} and {y} m");
            }
            assert_eq!(a.hitch_from_rear_axle, b.hitch_from_rear_axle, "{id}");
            assert_eq!(a.towed_from_hitch, b.towed_from_hitch, "{id}");
            let [high, twin_high] = [a, b].map(|u| u.height.as_ref().unwrap().metres);
            assert_eq!(high, twin_high, "{id}");
        }
    }
}

/// The tractor-semitrailer with `longer` metres more behind its last axle.
fn with_a_longer_tail(longer: f64) -> Vehicle {
    let mut v = vehicle(SEMITRAILER);
    let trailer = &mut v.units[1];
    trailer.length += longer;
    trailer.rear_overhang += longer;
    v
}

/// How far the tail of the semi-trailer of `v` goes past the line of its side when it
/// enters a turn of 90° at full lock, in metres.
fn tail_swing(v: &Vehicle) -> f64 {
    let (approach, radius) = (40.0, v.min_front_axle_radius());
    let path = Path {
        start: Pose {
            x: -approach,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![
            Segment::Straight { length: approach },
            Segment::Arc {
                radius,
                sweep: std::f64::consts::FRAC_PI_2,
            },
        ],
    };
    let (tail, half) = (v.units[1].rear_overhang, v.units[1].width / 2.0);
    simulate(v, &path, 0.01)
        .iter()
        .map(|f| -f.units[1].world_point(-tail, -half).1 - half)
        .fold(0.0, f64::max)
}

/// How far that tail swings out: with the 15,0 m of the Ethiopian figure, with the
/// 15,2 m of the table and with the 16,2 m that its row adds up to.
const TAIL_SWINGS: [(f64, f64); 3] = [
    (-LONGER_THAN_ITS_TWIN, 0.003),
    (0.0, 0.006),
    (SHORTER_THAN_ITS_ROW, 0.035),
];

/// The length only changes the tail: neither the path of the front corner nor that
/// of the inner side of the turn of 180° moves with it.
#[test]
fn the_length_only_changes_how_far_the_tail_swings_out() {
    let own = minimum_turn(SEMITRAILER);
    for (longer, expected) in TAIL_SWINGS {
        let v = with_a_longer_tail(longer);
        let (swing, t) = (tail_swing(&v), minimum_turn_of(&v));
        println!("{longer:+} m: the tail swings out {swing:.4} m");
        assert!((swing - expected).abs() < 0.001, "{longer:+}: {swing:.4} m");
        assert!((t.inner - own.inner).abs() < 1e-9, "{:.4} m", t.inner);
        assert!((t.outer - own.outer).abs() < 1e-9, "{:.4} m", t.outer);
    }
}

/// The row that is not among the vehicles, «Passenger car», the design vehicle of the
/// roads of Type F3: its length, width, front overhang, wheelbase and rear overhang,
/// and its minimum design turning radius, in metres.
const PASSENGER_CAR: [f64; 5] = [5.8, 2.1, 0.9, 3.4, 1.5];
const PASSENGER_CAR_RADIUS: f64 = 7.3;

/// It is AASHTO's P, which the library already has: no dimension of the plan is more
/// than 5 cm away, nor the turning radius, and at full lock both sweep the same
/// ring, to 3 cm.
#[test]
fn the_passenger_car_is_the_p_of_aashto() {
    let p = vehicle("aashto-p");
    let u = &p.units[0];
    let plan = [
        u.length,
        u.width,
        u.front_overhang,
        p.wheelbase(),
        u.rear_overhang,
    ];
    for (own, printed) in plan.into_iter().zip(PASSENGER_CAR) {
        assert!((own - printed).abs() < 0.0501, "{own} m, not {printed}");
    }
    let axle = u.steer_axle.as_ref().unwrap();
    let wheel = (axle.track + axle.tyre_width) / 2.0;
    let rear = p.wheelbase() / p.max_steer.tan();
    let radius = (rear + wheel).hypot(p.wheelbase());
    let gap = PASSENGER_CAR_RADIUS - radius;
    assert!((gap - 0.04).abs() < 0.001, "{radius:.4} m");

    let [length, width, front, wheelbase, tail] = PASSENGER_CAR;
    let mut row = p.clone();
    let unit = &mut row.units[0];
    unit.length = length;
    unit.width = width;
    unit.front_overhang = front;
    unit.rear_overhang = tail;
    unit.rear_axle.position = front + wheelbase;
    unit.rear_axle.track = width - unit.rear_axle.tyre_width;
    let steer = unit.steer_axle.as_mut().unwrap();
    steer.position = front;
    steer.track = width - steer.tyre_width;
    let r = PASSENGER_CAR_RADIUS;
    row.max_steer = (wheelbase / ((r * r - wheelbase * wheelbase).sqrt() - width / 2.0)).atan();
    let [(o, i), (outer, inner)] = [&p, &row].map(|v| steady_radii(v, v.min_front_axle_radius()));
    println!("the P: {i:.3} to {o:.3} m; the row: {inner:.3} to {outer:.3} m");
    assert!((o - outer).abs() < 0.03 && (i - inner).abs() < 0.03);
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

/// The tightest steady turn of `v` whose ring meets `fits`: never tighter than full
/// lock. A ring that meets it meets it in every wider turn.
fn tightest(v: &Vehicle, fits: impl Fn((f64, f64)) -> bool) -> (f64, f64) {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 200.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if ring(v, middle).is_some_and(&fits) {
            high = middle;
        } else {
            low = middle;
        }
    }
    ring(v, high).unwrap()
}

/// At full lock, in metres, in the order of `DESIGNS`: the radius of the front corner
/// and that of the inner side in a steady turn, and how near the centre that side
/// comes in the turn of 180°. The manual prints none of them.
const FULL_LOCK: [[f64; 3]; 3] = [
    [14.15, 7.70, 7.79],
    [13.62, 8.43, 8.46],
    [14.17, 6.59, 6.94],
];

/// Every vehicle can go round and round at full lock, and the simulation sweeps the
/// rings that these tests compute, to 2 mm.
#[test]
fn every_vehicle_holds_its_circle() {
    for (d, [corner, steady, half_turn]) in DESIGNS.iter().zip(FULL_LOCK) {
        let v = vehicle(d.id);
        let (outer, inner) = ring(&v, v.min_rear_axle_radius()).unwrap();
        let (o, i) = steady_radii(&v, v.min_front_axle_radius());
        let in_180 = minimum_turn(d.id).inner;
        println!("{}: {i:.3} to {o:.3} m, and {in_180:.3} m in 180°", d.id);
        assert!((o - outer).abs() < 0.002 && (i - inner).abs() < 0.002);
        for (radius, expected) in [(o, corner), (i, steady), (in_180, half_turn)] {
            assert!(
                (radius - expected).abs() < 0.0075,
                "{}: {radius:.4} m",
                d.id
            );
        }
    }
}

/// The carriageway of a hairpin bend, by its two edges, in metres: at least 8 m wide,
/// with 13 m of radius on its centre line (6.7.4).
const HAIRPIN: (f64, f64) = (9.0, 17.0);

/// The room that each vehicle leaves there on the inside, in metres, with its front
/// corner on the outer edge, in a turn long enough to be steady.
const ROOM_IN_THE_HAIRPIN: [f64; 3] = [2.36, 3.40, 1.64];

#[test]
fn each_vehicle_takes_the_tightest_hairpin() {
    let (inside, outside) = HAIRPIN;
    for (d, room) in DESIGNS.iter().zip(ROOM_IN_THE_HAIRPIN) {
        let (outer, inner) = tightest(&vehicle(d.id), |(outer, _)| outer >= outside);
        println!("{}: {inner:.3} to {outer:.3} m", d.id);
        assert!((outer - outside).abs() < 0.001, "{}: {outer:.4} m", d.id);
        let free = inner - inside;
        assert!((free - room).abs() < 0.0075, "{}: {free:.3} m", d.id);
    }
}

/// The curve of the smallest radius of the roads that each vehicle is the design
/// vehicle of, the unpaved ones in mountain terrain (Appendix A.2), but for the
/// hairpin bends: (carriageway, radius of its centre line, widening on the inside on
/// a 2-lane road of Table A.6.10), in metres, in the order of `DESIGNS`: Types F2, F1
/// and S2.
const CURVES: [(f64, f64, f64); 3] = [(6.0, 30.0, 1.5), (7.0, 30.0, 1.5), (8.0, 55.0, 1.2)];

/// How much nearer the centre than the front axle the last axle runs there, in
/// metres: less than the widening, which is «to ensure that the rear wheels of the
/// largest vehicles remain on the road» (p. 64).
const CUTS_IN: [f64; 3] = [0.98, 0.71, 0.86];

/// The widening is also «to ensure that the front overhang of the vehicle does not
/// encroach on the opposite lane» (p. 65): how far short of the centre line the front
/// corner of the one on the inside passes, in metres, with its side on the inner edge.
const SHORT_OF_THE_CENTRE_LINE: [f64; 3] = [0.27, 1.26, 1.58];

/// What is left between two of them that meet there, in metres, one with its front
/// corner on the outer edge and the other with its side on the inner one. Two buses
/// do not fit, because the one on the outside takes part of the inner lane. The gap
/// stays in sight here.
const BETWEEN_TWO: [f64; 3] = [-0.78, 1.19, 2.05];

/// The manual says of the roads of Type F2 that «larger vehicles» may need to slow down
/// to pass each other, and that where there are many the width of Type F1 «should be
/// used» (p. 57): what is left between two buses on it, in metres.
const BETWEEN_TWO_BUSES_ON_THE_WIDTH_OF_F1: f64 = 0.21;

#[test]
fn two_buses_cannot_meet_on_the_smallest_curve_of_their_roads_and_the_others_can() {
    // The front corner of the one on the inside and the inner side of the one on the
    // outside, by their distance to the centre.
    let meeting = |v: &Vehicle, carriageway: f64, radius: f64, widening: f64| {
        let outside = radius + carriageway / 2.0;
        let inside = radius - carriageway / 2.0 - widening;
        let (_, near) = tightest(v, |(outer, _)| outer >= outside);
        let (far, _) = tightest(v, |(_, inner)| inner >= inside);
        (far, near)
    };
    for (n, d) in DESIGNS.iter().enumerate() {
        let (carriageway, radius, widening) = CURVES[n];
        let v = vehicle(d.id);
        let rear = (radius * radius - v.wheelbase() * v.wheelbase()).sqrt();
        let last = *steady_rear_axles(&v, rear).unwrap().last().unwrap();
        let cuts_in = radius - last;
        assert!(
            (cuts_in - CUTS_IN[n]).abs() < 0.0075,
            "{}: {cuts_in:.3} m",
            d.id
        );
        assert!(cuts_in < widening, "{}: {cuts_in:.3} m", d.id);

        let (far, near) = meeting(&v, carriageway, radius, widening);
        let (short, between) = (radius - far, near - far);
        println!("{}: the last axle cuts in {cuts_in:.3} m", d.id);
        println!("  {short:.3} m to the centre line; {between:.3} m between two");
        assert!(
            (short - SHORT_OF_THE_CENTRE_LINE[n]).abs() < 0.0075,
            "{}: {short:.3}",
            d.id
        );
        assert!(
            (between - BETWEEN_TWO[n]).abs() < 0.0075,
            "{}: {between:.3}",
            d.id
        );
    }
    let ((_, radius, widening), (wider, ..)) = (CURVES[0], CURVES[1]);
    let (far, near) = meeting(&vehicle(DESIGNS[0].id), wider, radius, widening);
    let between = near - far;
    assert!(
        (between - BETWEEN_TWO_BUSES_ON_THE_WIDTH_OF_F1).abs() < 0.0075,
        "{between:.3}"
    );
}

/// A passing place (6.5.3, p. 57): its trafficable width and what it leaves between
/// the two design vehicles, in metres.
const PASSING_PLACE: (f64, f64) = (6.3, 1.1);

/// The manual lays it out for two vehicles as wide as each of these.
#[test]
fn two_of_them_pass_in_a_passing_place() {
    let (width, between) = PASSING_PLACE;
    for d in &DESIGNS {
        let own = vehicle(d.id).units[0].width;
        assert!(
            (width - 2.0 * own - between).abs() < 1e-9,
            "{}: {own} m",
            d.id
        );
    }
}

/// Table A.6.8 (p. 64): the smallest radius of the curves of unpaved and of paved
/// roads, with the camber or the superelevation of each: (km/h, slope and radius of
/// the first, slope and radius of the second), with the radii in metres.
const SMALLEST_RADII: [(f64, [(f64, f64); 2]); 6] = [
    (30.0, [(0.06, 30.0), (0.03, 35.0)]),
    (40.0, [(0.06, 55.0), (0.04, 60.0)]),
    (50.0, [(0.06, 90.0), (0.05, 95.0)]),
    (60.0, [(0.06, 135.0), (0.06, 135.0)]),
    (70.0, [(0.07, 185.0), (0.07, 185.0)]),
    (80.0, [(0.08, 230.0), (0.08, 230.0)]),
];

/// The manual prints no side friction, and the library has no table of Sierra Leone.
/// Those radii come, to 1,3 m, out of Tanzania's, the one to choose there.
#[test]
fn the_smallest_radii_come_out_of_rgdm_2011() {
    for (speed, radii) in SMALLEST_RADII {
        let (f, beyond_the_table) = table_friction(Standard::TzRgdm2011, speed);
        assert!(!beyond_the_table, "{speed} km/h");
        for (slope, radius) in radii {
            let model = speed * speed / (127.0 * (slope + f));
            println!("{speed} km/h, {slope}: {model:.1} m, printed {radius} m");
            assert!((model - radius).abs() < 1.35, "{speed} km/h: {model:.2} m");
        }
    }
}
