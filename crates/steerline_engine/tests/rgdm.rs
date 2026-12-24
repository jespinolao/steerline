//! Tanzania's design vehicles against the *Road Geometric Design Manual* of its
//! Ministry of Works (RGDM, 2011 edition): the dimensions of its Table 4-1
//! (p. 4.2), the wheel tracks of the templates of its Figures 4-1 and 4-2 (pp. 4.3
//! and 4.4), the least width of the circulating carriageway of its roundabouts
//! (Figure 7-25, p. 7.32) and the rings of those with one lane (Figures 7-26 and
//! 7-27, pp. 7.32 and 7.33). The minimum turning radii of its Table 4-2 (p. 4.5)
//! are checked in tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{outer_wheel_path, steady_radii, steady_rear_axles, vehicle};
use std::f64::consts::FRAC_PI_2;
use steerline_engine::kinematics::simulate;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The table prints no length: it is the sum of its dimensions. The heights that
/// the manual adopts, 1,3 m and 2,6 m, are low ones, for the passing sight
/// distance: those here come from the documents that each file cites, and the
/// front axle of the trailer takes that of a converter dolly. The hitch of the
/// truck is an assumption.
const DESIGNS: [Design; 5] = [
    Design {
        id: "tz-rgdm-automovil",
        row: "Passenger car (P)",
        length: 4.8,
        widths: &[1.8],
        heights: &[2.12],
        axles: &[0.7, 3.8],
        hitches: &[],
    },
    Design {
        id: "tz-rgdm-camion",
        row: "Single unit (SU)",
        length: 9.1,
        widths: &[2.5],
        heights: &[4.3],
        axles: &[1.2, 7.3],
        hitches: &[],
    },
    Design {
        id: "tz-rgdm-bus",
        row: "Single unit bus (BUS)",
        length: 12.3,
        widths: &[2.6],
        heights: &[4.0],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "tz-rgdm-camion-remolque",
        row: "Single unit + trailer (SU + T)",
        length: 19.2,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.3, 1.25, 4.3],
        axles: &[1.2, 7.9, 11.3, 17.4],
        hitches: &[9.08, 11.3],
    },
    Design {
        id: "tz-rgdm-semirremolque",
        row: "Semi-trailer (WB-15)",
        length: 17.4,
        widths: &[2.5, 2.5],
        heights: &[4.3, 4.3],
        axles: &[0.9, 7.4, 16.8],
        hitches: &[7.4],
    },
];

/// Each name ends with «(RGDM)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (RGDM)");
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

/// The rows of Table 4-1, in metres, in the order of `DESIGNS`: the wheelbases
/// as it adds them up, and the front and the rear overhang. The 3,4 m of the
/// truck with trailer are the «Distance between SU rear wheels and trailer
/// front wheels».
const TABLE: [(&[f64], f64, f64); 5] = [
    (&[3.1], 0.7, 1.0),
    (&[6.1], 1.2, 1.8),
    (&[7.6], 2.1, 2.6),
    (&[6.7, 3.4, 6.1], 1.2, 1.8),
    (&[6.5, 9.4], 0.9, 0.6),
];

/// What the table does not give, in metres: how far behind its axle the tail of
/// the truck and that of the tractor go, and the unit of the trailer's front
/// axle; and how far ahead of its first axle or king pin the box of each
/// trailer begins.
const TAILS: [(&str, &[f64]); 2] = [
    ("tz-rgdm-camion-remolque", &[1.8, 0.55]),
    ("tz-rgdm-semirremolque", &[1.35]),
];
const FRONTS: [(&str, &[f64]); 2] = [
    ("tz-rgdm-camion-remolque", &[0.0, 0.81]),
    ("tz-rgdm-semirremolque", &[0.91]),
];

/// Each body keeps the wheelbases and the overhangs of its row, and is as long
/// as they add up to.
#[test]
fn each_body_keeps_the_dimensions_of_its_row() {
    let of = |list: [(&str, &[f64]); 2], id: &str| -> Vec<f64> {
        let found = list.into_iter().find(|entry| entry.0 == id);
        found.map_or(Vec::new(), |entry| entry.1.to_vec())
    };
    for (d, (wheelbases, front, rear)) in DESIGNS.iter().zip(TABLE) {
        let v = vehicle(d.id);
        let (fronts, mut tails) = (of(FRONTS, d.id), of(TAILS, d.id));
        tails.push(rear);
        assert!((v.wheelbase() - wheelbases[0]).abs() < MM, "{}", d.id);
        // From each axle to the next one behind it, through the hitch.
        let mut between = vec![wheelbases[0]];
        for pair in v.units.windows(2) {
            let hitch = pair[0].hitch_from_rear_axle.unwrap();
            between.push(hitch + pair[1].towed_from_hitch.unwrap());
        }
        assert_eq!(between.len(), wheelbases.len(), "{}", d.id);
        for (axle, printed) in between.iter().zip(wheelbases) {
            assert!((axle - printed).abs() < MM, "{}: {axle:.3} m", d.id);
        }
        for (n, u) in v.units.iter().enumerate() {
            let ahead = if n == 0 { front } else { fronts[n - 1] };
            let towed = u.towed_from_hitch.unwrap_or(wheelbases[0]);
            assert!((u.front_overhang - ahead).abs() < MM, "{}: unit {n}", d.id);
            assert!(
                (u.rear_overhang - tails[n]).abs() < MM,
                "{}: unit {n}",
                d.id
            );
            let length = ahead + towed + tails[n];
            assert!((u.length - length).abs() < MM, "{}: unit {n}", d.id);
        }
    }
}

/// The truck with trailer has no row of its own in Table 4-2. The manual draws
/// its templates among those of the «articulated vehicles» (Figure 4-2), so it
/// turns on the 11,0 m of the «Articulated vehicle (ARCTIC)»: almost at the
/// angle of the truck of the same table, and 0,55° less.
#[test]
fn the_truck_with_trailer_turns_almost_like_the_truck_alone() {
    let angle = |id| vehicle(id).max_steer.to_degrees();
    let less = angle("tz-rgdm-camion") - angle("tz-rgdm-camion-remolque");
    println!("{less:.4}° less");
    assert!((less - 0.55).abs() < 0.005, "{less:.4}°");
}

/// The radius of the body in its tightest turn that Toyota Tanzania's brochure
/// of the Land Cruiser 70 gives the 78, in metres: a 4x4 with almost the
/// dimensions of the car, and the same 6,8 m at the tyre.
const LAND_CRUISER_BODY: f64 = 7.1;

/// With its wheel on that radius, the front corner of the car passes 5 cm
/// outside the body of that 4x4.
#[test]
fn the_corner_of_the_car_passes_by_the_body_of_a_real_one() {
    let v = vehicle("tz-rgdm-automovil");
    let (outer, _) = steady_radii(&v, v.min_front_axle_radius());
    println!("corner {outer:.4} m");
    assert!(
        (outer - LAND_CRUISER_BODY - 0.05).abs() < 0.0075,
        "{outer:.4}"
    );
}

/// The semi-trailer cannot hold the circle of its tractor's radius: it is that
/// of a short turn, like the one of an intersection, and in a longer one the
/// trailer would close in to the centre. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(
            steady.is_none(),
            d.id == "tz-rgdm-semirremolque",
            "{}",
            d.id
        );
    }
}

/// The radii of the kerb of Figures 4-1 and 4-2, «RK», in metres.
const KERBS: [f64; 4] = [15.0, 20.0, 30.0, 45.0];

/// The inner rear wheel of those figures runs at RIR = RK + (W − w) / 2 + 0,6,
/// with a lane of W = 3,7 m and the track of the vehicle, w, its width.
const LANE: f64 = 3.7;
const CLEAR_OF_THE_KERB: f64 = 0.6;

/// The wheel tracks of one vehicle in those figures, in metres, one figure for
/// each kerb.
struct Tracks {
    id: &'static str,
    /// The wheelbases of the figure, which are not always those of Table 4-1.
    wheelbases: &'static [f64],
    /// The radius of the outer front wheel, «ROF».
    outer: [f64; 4],
    /// With its outer front wheel on those radii, how far outside the inner
    /// rear wheel of the figure the inner side of the vehicle passes: inside
    /// it, where negative. The vehicle sweeps less where it is positive.
    outside: [f64; 4],
    /// The same at the point of a turn of 90°, like that of an intersection,
    /// where an inner rear wheel comes nearest to its centre: the turn ends
    /// before a trailer settles.
    in_a_corner: [f64; 4],
    /// The same with the wheelbases of the figure. What is left comes from
    /// cutting ROF to one decimal and, on the two combinations, from the
    /// formula of the figure, which adds the wheelbases at the outer side of
    /// each unit, and not at its centre.
    with_its_wheelbases: [f64; 4],
}

/// The truck with trailer is the one that sweeps less than its figure, by 0,63
/// to 1,52 m, and up to 1,61 m where it comes nearest to the centre of a turn of
/// 90° and 2,10 m where its tracks join their circle: the figure turns the truck
/// and the drawbar as one rigid piece of 10,60 m, and the drawbar of the model
/// turns on its hitch, as a real one does. The car, the bus and the semi-trailer
/// sweep more, because Table 4-1 gives them longer wheelbases, and that table
/// governs. The gaps stay in sight here.
const TRACKS: [Tracks; 5] = [
    Tracks {
        id: "tz-rgdm-automovil",
        wheelbases: &[2.85],
        outer: [18.5, 23.5, 33.4, 48.4],
        outside: [-0.11, -0.06, -0.09, -0.05],
        in_a_corner: [-0.11, -0.06, -0.09, -0.05],
        with_its_wheelbases: [-0.07, -0.02, -0.07, -0.03],
    },
    Tracks {
        id: "tz-rgdm-camion",
        wheelbases: &[6.1],
        outer: [19.6, 24.4, 34.2, 49.0],
        outside: [-0.07, -0.07, -0.05, -0.08],
        in_a_corner: [-0.06, -0.07, -0.05, -0.08],
        with_its_wheelbases: [-0.07, -0.07, -0.05, -0.08],
    },
    Tracks {
        id: "tz-rgdm-bus",
        wheelbases: &[6.0],
        outer: [19.6, 24.4, 34.2, 49.1],
        outside: [-0.68, -0.56, -0.41, -0.24],
        in_a_corner: [-0.62, -0.55, -0.40, -0.24],
        with_its_wheelbases: [-0.09, -0.10, -0.08, -0.02],
    },
    Tracks {
        id: "tz-rgdm-camion-remolque",
        wheelbases: &[10.6, 6.1],
        outer: [22.3, 26.6, 35.8, 50.2],
        outside: TRAILER_INNER_UNREACHED,
        in_a_corner: TRAILER_INNER_UNREACHED_IN_A_CORNER,
        with_its_wheelbases: [-0.12, -0.12, -0.07, -0.02],
    },
    Tracks {
        id: "tz-rgdm-semirremolque",
        wheelbases: &[6.1, 9.15],
        outer: [21.6, 26.1, 35.4, 49.9],
        outside: [-0.54, -0.34, -0.25, -0.15],
        in_a_corner: [-0.15, -0.18, -0.22, -0.15],
        with_its_wheelbases: [-0.26, -0.13, -0.10, -0.05],
    },
];

/// How far outside the inner rear wheel of its figure the truck with trailer
/// keeps its inner side, in a steady turn and in one of 90° (see `TRACKS`).
const TRAILER_INNER_UNREACHED: [f64; 4] = [1.52, 1.20, 0.86, 0.63];
const TRAILER_INNER_UNREACHED_IN_A_CORNER: [f64; 4] = [1.61, 1.22, 0.86, 0.63];

/// The most that it stays outside the circle of that wheel in the turn of 90°, in
/// metres: where the tracks join it, from 19,8° into the turn with the smallest kerb
/// to 8,8° with the largest, when the trailer has hardly begun to cut in.
const TRAILER_FARTHEST_OUTSIDE: [f64; 4] = [2.10, 1.65, 1.19, 0.85];

/// The radius of the inner rear wheel of the figures, «RIR», for the kerb `k`
/// and a vehicle as wide as `v`.
fn inner_track(v: &Vehicle, k: usize) -> f64 {
    KERBS[k] + (LANE - v.units[0].width) / 2.0 + CLEAR_OF_THE_KERB
}

/// How far outside the inner rear wheel of the figure the inner side of `v`
/// passes for each kerb, with its outer front wheel on the radii `outer`.
fn outside_the_tracks(v: &Vehicle, outer: [f64; 4]) -> [f64; 4] {
    let (l, width) = (v.wheelbase(), v.units[0].width);
    std::array::from_fn(|k| {
        let rear = (outer[k].powi(2) - l.powi(2)).sqrt() - width / 2.0;
        let (_, inner) = steady_radii(v, rear.hypot(l));
        inner - inner_track(v, k)
    })
}

/// A turn of 90° of `v`: the outer face of its outer front wheel runs straight, on
/// `outer` about (0, `outer`) and straight again. Where the inner rear wheel of its
/// last unit goes, with its outer face at the side: the angle round that centre,
/// from the start of the turn, in radians, and the distance to it, in metres.
fn inner_rear_wheel_in_a_corner(v: &Vehicle, outer: f64) -> Vec<(f64, f64)> {
    let straight = 30.0;
    let path = outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (-straight, 0.0),
        |s| ((s - straight) / outer).clamp(0.0, FRAC_PI_2),
        2.0 * straight + outer * FRAC_PI_2,
    );
    let half = v.units.last().unwrap().width / 2.0;
    simulate(v, &path, 0.02)
        .iter()
        .map(|f| f.units.last().unwrap().world_point(0.0, half))
        .map(|(x, y)| (x.atan2(outer - y), x.hypot(outer - y)))
        .collect()
}

/// `outside_the_tracks` in that turn of 90°, on each of the radii `outer`, where the
/// inner rear wheel comes nearest to its centre.
fn outside_the_tracks_in_a_corner(v: &Vehicle, outer: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|k| {
        let wheel = inner_rear_wheel_in_a_corner(v, outer[k]);
        let nearest = wheel.into_iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        nearest - inner_track(v, k)
    })
}

/// The vehicle of the figure: that of `tracks`, with the wheelbases of the
/// figure and each king pin over the axle ahead of it. The figure takes the
/// truck and the drawbar as one piece, up to the front axle of the trailer:
/// that unit goes.
fn vehicle_of_the_figure(tracks: &Tracks) -> Vehicle {
    let mut v = vehicle(tracks.id);
    let units = tracks.wheelbases.len();
    while v.units.len() > units {
        v.units.remove(1);
    }
    for (n, (u, &l)) in v.units.iter_mut().zip(tracks.wheelbases).enumerate() {
        u.rear_axle.position = u.front_overhang + l;
        u.length = u.rear_axle.position + u.rear_overhang;
        if n > 0 {
            u.towed_from_hitch = Some(l);
        }
        if n + 1 < units {
            u.hitch_from_rear_axle = Some(0.0);
        }
    }
    v
}

/// With its outer front wheel on the radii of the figures, each vehicle keeps
/// its known gap to their inner rear wheel, in a steady turn and in one of 90°,
/// and with their wheelbases, the model gives their tracks.
#[test]
fn each_vehicle_keeps_its_gap_to_the_wheel_tracks_of_the_templates() {
    for t in &TRACKS {
        let v = vehicle(t.id);
        for (turn, gaps, known) in [
            ("steady", outside_the_tracks(&v, t.outer), t.outside),
            (
                "90°",
                outside_the_tracks_in_a_corner(&v, t.outer),
                t.in_a_corner,
            ),
            (
                "with its wheelbases",
                outside_the_tracks(&vehicle_of_the_figure(t), t.outer),
                t.with_its_wheelbases,
            ),
        ] {
            println!("{}, {turn}: {gaps:.4?}", t.id);
            for (gap, known) in gaps.iter().zip(known) {
                assert!((gap - known).abs() < 0.01, "{}, {turn}: {gap:.4} m", t.id);
            }
        }
    }
}

/// The figures put the inner rear wheel on its circle three wheelbases of the last
/// unit round from the axle ahead of it, which on a combination is the wheelbase of
/// the first unit behind the start of the turn, and take it off one wheelbase before
/// the end. On that stretch of a turn of 90°, the truck with trailer is the only one
/// that passes outside, and the most where the stretch begins.
#[test]
fn the_truck_with_trailer_is_farthest_outside_where_its_tracks_join_their_circle() {
    for t in &TRACKS {
        let v = vehicle(t.id);
        let (last, ahead) = t.wheelbases.split_last().unwrap();
        for (k, outer) in t.outer.into_iter().enumerate() {
            let joins = (3.0 * last - ahead.iter().sum::<f64>()) / outer;
            let leaves = FRAC_PI_2 - last / outer;
            let (gap, angle) = inner_rear_wheel_in_a_corner(&v, outer)
                .into_iter()
                .filter(|(angle, _)| (joins..=leaves).contains(angle))
                .map(|(angle, distance)| (distance - inner_track(&v, k), angle))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            let told = format!(
                "{}, kerb of {} m: {gap:.4} m at {:.2}°, from {:.2}°",
                t.id,
                KERBS[k],
                angle.to_degrees(),
                joins.to_degrees()
            );
            println!("{told}");
            if t.id == "tz-rgdm-camion-remolque" {
                assert!((gap - TRAILER_FARTHEST_OUTSIDE[k]).abs() < 0.01, "{told}");
                assert!((angle - joins).to_degrees() < 0.1, "{told}");
            } else {
                assert!(gap < 0.0, "{told}");
            }
        }
    }
}

/// Outer and inner radius of the ring that `v` sweeps in a steady turn with its
/// first rear axle on `rear`: its farthest corner and its nearest side, or
/// `None` on a circle that its trailer cannot hold.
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

/// The radius of the first rear axle of `v` in the steady turn whose farthest
/// corner passes on `outer`, never tighter than full lock.
fn with_its_corner_on(v: &Vehicle, outer: f64) -> f64 {
    let (mut low, mut high) = (v.min_rear_axle_radius(), 200.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if ring(v, middle).is_some_and(|(corner, _)| corner >= outer) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// How far outside a circle of radius `island` the inner side of `id` passes
/// with its front corner on one of radius `edge`, in metres.
fn room_inside(id: &str, island: f64, edge: f64) -> f64 {
    let v = vehicle(id);
    let (outer, inner) = ring(&v, with_its_corner_on(&v, edge)).unwrap();
    assert!(
        (outer - edge).abs() < 0.001,
        "{id}: {outer:.3} m, not {edge} m"
    );
    inner - island
}

/// Figure 7-25 (p. 7.32), a chart of the Norwegian road administration: the
/// least width of the circulating carriageway of a roundabout with one lane, by
/// the diameter of its outer circle, for «Truck», «Bus» and «Articulated
/// truck», in metres, read to 2 cm. The first diameter, 25 m, goes apart, in
/// `BUS_PAST_THE_SMALLEST`.
const DIAMETERS: [f64; 4] = [30.0, 40.0, 50.0, 60.0];
const CARRIAGEWAYS: [(&str, [f64; 4]); 3] = [
    ("tz-rgdm-camion", [5.15, 4.40, 3.96, 3.72]),
    ("tz-rgdm-bus", [6.33, 5.18, 4.55, 4.20]),
    ("tz-rgdm-semirremolque", [8.06, 6.02, 5.09, 4.73]),
];

/// The width that each vehicle leaves free on those carriageways with its front
/// corner on the outer circle, in metres. The bus takes theirs, to the reading.
/// The semi-trailer needs 0,33 to 1,06 m more than there is: the chart is that
/// of another articulated truck, whose dimensions the manual does not give and
/// which sweeps less. The gap stays in sight here.
const FREE_WIDTH: [[f64; 4]; 3] = [
    [0.75, 0.52, 0.37, 0.32],
    [0.17, 0.07, -0.01, -0.01],
    [-1.06, -0.67, -0.58, -0.33],
];

#[test]
fn each_vehicle_keeps_its_gap_to_the_least_carriageway_of_its_class() {
    for ((id, widths), free) in CARRIAGEWAYS.into_iter().zip(FREE_WIDTH) {
        for ((diameter, width), known) in DIAMETERS.into_iter().zip(widths).zip(free) {
            let edge = diameter / 2.0;
            let left = room_inside(id, edge - width, edge);
            println!("{id}, {diameter} m: {left:.4} m of {width} m free");
            assert!(
                (left - known).abs() < 0.0075,
                "{id}, {diameter} m: {left:.4}"
            );
        }
    }
}

/// The first diameter of that chart, in metres, and how far outside it the front
/// corner of the bus passes at full lock.
const SMALLEST: f64 = 25.0;
const BUS_PAST_THE_SMALLEST: f64 = 0.48;

/// On that diameter the chart gives a carriageway of 7,5 m to the bus and of
/// 10,5 m to the articulated truck, but those of the table do not go round it:
/// the bus does not turn so tight, and the semi-trailer cannot hold so small a
/// circle.
#[test]
fn the_bus_and_the_semi_trailer_do_not_go_round_the_smallest_one() {
    let edge = SMALLEST / 2.0;
    let bus = vehicle("tz-rgdm-bus");
    let (corner, _) = ring(&bus, bus.min_rear_axle_radius()).unwrap();
    let past = corner - edge;
    println!("bus: {past:.4} m past the outer circle");
    assert!((past - BUS_PAST_THE_SMALLEST).abs() < 0.0075, "{past:.4} m");
    let semi = vehicle("tz-rgdm-semirremolque");
    let (ahead, half) = (semi.units[0].rear_axle.position, semi.units[0].width / 2.0);
    let rear = (edge.powi(2) - ahead.powi(2)).sqrt() - half;
    assert!(rear > semi.min_rear_axle_radius(), "{rear:.4} m");
    assert!(ring(&semi, rear).is_none(), "{rear:.4} m");
}

/// A roundabout: the radius of its island and that of the edge of its
/// carriageway, in metres.
type Roundabout = (f64, f64);

/// Figures 7-26 (one lane, p. 7.32) and 7-27 (p. 7.33): the radius of the
/// island and that of the edge of the carriageway of the roundabouts with one
/// lane, which the manual designs for an articulated vehicle (p. 7.31), in
/// metres, read to 5 cm. In the small ones, up to 10 m of island, the manual
/// lets a long vehicle cross the traversable area with its rear wheels (p.
/// 7.33): `SMALL` gives the radius of the inner island that this area
/// surrounds, «Ri», and `ISLAND`, that of the whole one, «Rc».
const SMALL: [Roundabout; 9] = [
    (2.0, 13.8),
    (3.0, 14.2),
    (4.0, 14.6),
    (5.0, 15.0),
    (6.0, 15.4),
    (7.0, 15.9),
    (8.0, 16.45),
    (9.0, 17.1),
    (10.0, 17.9),
];
const ISLAND: [Roundabout; 5] = [
    (6.0, 13.3),
    (7.0, 14.0),
    (8.0, 14.8),
    (9.0, 15.7),
    (10.0, 16.4),
];
const NORMAL: [Roundabout; 7] = [
    (10.0, 17.7),
    (15.0, 21.8),
    (20.0, 26.3),
    (25.0, 30.8),
    (30.0, 35.5),
    (35.0, 40.3),
    (40.0, 45.3),
];

/// How far outside the island the inner side of the bus and that of the
/// semi-trailer pass on each of those rings, with their front corner on the
/// edge of the carriageway, in metres: on `ISLAND`, on `SMALL` and on `NORMAL`.
const BUS_ROOM: [f64; 5] = [0.50, 0.50, 0.58, 0.75, 0.62];
const SEMITRAILER_ROOM_IN_THE_SMALL: [f64; 9] =
    [1.20, 1.21, 1.09, 0.88, 0.61, 0.47, 0.36, 0.35, 0.50];
const SEMITRAILER_ROOM: [f64; 7] = [0.22, 0.56, 0.82, 0.81, 0.87, 0.95, 1.16];

/// The vehicles go round the one-lane roundabouts of the manual inside their
/// rings: the two combinations over the traversable area of the small ones, and
/// the car, the truck and the bus without crossing it.
#[test]
fn the_vehicles_go_round_the_one_lane_roundabouts_inside_their_rings() {
    let trailers = ["tz-rgdm-camion-remolque", "tz-rgdm-semirremolque"];
    for d in &DESIGNS {
        let small: &[Roundabout] = if trailers.contains(&d.id) {
            &SMALL
        } else {
            &ISLAND
        };
        for &(island, edge) in small.iter().chain(&NORMAL) {
            let room = room_inside(d.id, island, edge);
            println!("{}, {island} to {edge} m: {room:.4} m", d.id);
            assert!(room > 0.0, "{}: {room:.4} m on {island} m", d.id);
        }
    }
    let known: [(&str, &[Roundabout], &[f64]); 3] = [
        ("tz-rgdm-bus", &ISLAND, &BUS_ROOM),
        (trailers[1], &SMALL, &SEMITRAILER_ROOM_IN_THE_SMALL),
        (trailers[1], &NORMAL, &SEMITRAILER_ROOM),
    ];
    for (id, rings, rooms) in known {
        for (&(island, edge), known) in rings.iter().zip(rooms) {
            let room = room_inside(id, island, edge);
            assert!((room - known).abs() < 0.0075, "{id}, {island} m: {room:.4}");
        }
    }
}

/// The simulation sweeps the rings that these tests compute, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_rings() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = with_its_corner_on(&v, SMALL[0].1);
        let (outer, inner) = ring(&v, rear).unwrap();
        let (o, i) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: {i:.4} to {o:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}
