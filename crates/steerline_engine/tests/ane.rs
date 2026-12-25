//! Mozambique's design vehicles against the *Manual de Dimensionamento
//! Geométrico* of its Administração Nacional de Estradas (ANE, 2019): the
//! dimensions of its Tabela 4-1 (p. 40), the 180° turns of its Figuras 4-1 to 4-3
//! (pp. 41 to 43) and the other exits of the last one, the rings of its
//! roundabouts (Tabela 10-1, p. 179) and the width of their carriageway (Figura
//! 10-7, p. 180). The minimum turning radius of the table is checked in
//! tests/published_radius.rs.

mod common;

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
/// The rows of the bus and of the tractor-semitrailer do not add up to their
/// lengths: the rear overhang of the first, and the length of the second, are
/// those of their figures, which do. The king pin is read on the arc that Figura
/// 4-3 draws.
const DESIGNS: [Design; 4] = [
    Design {
        id: "mz-ane-utilitario",
        row: "Utilitário 4x4",
        length: 5.8,
        widths: &[2.1],
        heights: &[2.33],
        axles: &[0.9, 4.3],
        hitches: &[],
    },
    Design {
        id: "mz-ane-camion",
        row: "Camião simples",
        length: 11.0,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[1.5, 8.0],
        hitches: &[],
    },
    Design {
        id: "mz-ane-bus",
        row: "autocarro simples",
        length: 12.1,
        widths: &[2.6],
        heights: &[4.3],
        axles: &[2.1, 9.7],
        hitches: &[],
    },
    Design {
        id: "mz-ane-semirremolque",
        row: "camião + semi-reboque",
        length: 15.0,
        widths: &[2.6, 2.6],
        heights: &[4.3, 4.3],
        axles: &[1.2, 6.0, 13.2, 14.4],
        hitches: &[5.37],
    },
];

/// Each name ends with «(ANE)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (ANE)");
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

/// The length of each body, in metres, in the order of `DESIGNS`. The manual only
/// gives that of the whole combination: the tractor ends 1,35 m behind its rear
/// axle, as AASHTO's, and the semi-trailer starts where the arc of Figura 4-3 cuts
/// its sides, 4,50 m behind the front of the tractor.
const BODIES: [&[f64]; 4] = [&[5.8], &[11.0], &[12.1], &[7.35, 10.5]];

/// Each body keeps its length.
#[test]
fn each_body_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(BODIES) {
        let units = vehicle(d.id).units;
        let bodies: Vec<f64> = units.iter().map(|u| u.length).collect();
        assert_eq!(bodies, lengths, "{}", d.id);
    }
}

const SEMITRAILER: &str = "mz-ane-semirremolque";

/// How much shorter than Tabela 4-1 prints the tractor-semitrailer is, in metres, as
/// on Ethiopia's, the same vehicle (tests/era.rs). Its row prints 15,2 m and adds up
/// to 16,2: its wheelbase reaches the last axle, and its rear overhang starts at the
/// one before. The dimensions of Figura 4-3 add up to the 15,0 m that it prints, and
/// they govern. The gap stays in sight here.
const SHORTER_THAN_ITS_TABLE: f64 = 0.20;

/// The row and the figure agree but for the 1,2 m of the pair, which the row counts
/// twice. With the length of the table, only the tail would go farther back: in the
/// turn of 180°, neither the inner path nor that of the front corner would change,
/// and the tail would swing out less than 1 cm more.
#[test]
fn the_semitrailer_has_the_length_of_its_figure() {
    let row: f64 = [1.2, 13.2, 1.8].iter().sum();
    let figure: f64 = [1.2, 4.8, 7.2, 1.2, 0.6].iter().sum();
    assert!((row - 1.2 - figure).abs() < 1e-9, "{row}, {figure} m");
    assert!((15.2 - figure - SHORTER_THAN_ITS_TABLE).abs() < 1e-9);
    assert!((DESIGNS[3].length - figure).abs() < 1e-9);
    let v = vehicle(SEMITRAILER);
    let mut longer = v.clone();
    let trailer = &mut longer.units[1];
    trailer.length += SHORTER_THAN_ITS_TABLE;
    trailer.rear_overhang += SHORTER_THAN_ITS_TABLE;
    let (short, long) = (table_turn_of(&v, 13.7), table_turn_of(&longer, 13.7));
    assert!((short.inner - long.inner).abs() < 1e-9, "{} m", long.inner);
    assert!((short.outer - long.outer).abs() < 1e-9, "{} m", long.outer);
    // How far the tail goes past the line of the side on which the turn starts.
    let swing = |v: &Vehicle| {
        let (tail, half) = (v.units[1].rear_overhang, v.units[1].width / 2.0);
        simulate(v, &turn_of(v, 13.7, 180.0), 0.01)
            .iter()
            .map(|f| -f.units[1].world_point(-tail, -half).1)
            .fold(0.0, f64::max)
    };
    let (here, there) = (swing(&v), swing(&longer));
    println!("the tail swings out {here:.4} m, and {there:.4} m with the table's length");
    assert!(
        (0.0..0.01).contains(&(there - here)),
        "{here:.4}, {there:.4}"
    );
}

/// The height that Tabela 4-1 prints for each vehicle («Altura (m)»), in metres, in
/// the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 4] = [1.3, 4.3, 4.3, 4.3];

/// The one that does not take it: its row prints that of a low car, and the 4x4
/// takes that of a real one, which is higher.
const HIGHER_THAN_PRINTED: &str = "mz-ane-utilitario";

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

/// The 180° turns that Figuras 4-1 and 4-3 draw, in metres: (id, the radius of
/// the path of the outer front wheel, «R2»; that of the path of the body, R2 plus
/// the «B» that the figure prints; and the smallest one of the path of the inner
/// rear wheel, read on the drawing to 5 cm, with R2 as its scale).
const FIGURES: [(&str, f64, f64, f64); 2] = [
    ("mz-ane-camion", 12.5, 13.3, 8.22),
    ("mz-ane-semirremolque", 12.5, 13.0, 5.48),
];

/// With its outer front wheel on R2, how much nearer the centre than on its
/// figure the inner rear wheel of each passes, in metres. The table makes them
/// 0,1 m wider than the figures, and the king pin of the semi-trailer, at the
/// centre of the arc that its figure draws, goes a little farther ahead than its
/// path asks for in this turn.
const NEARER_THAN_DRAWN: [f64; 2] = [0.13, 0.25];

/// On the line of its figure, the front corner of each passes on the printed path,
/// to 4 cm, and it sweeps more on the inside than the figure draws.
#[test]
fn on_the_line_of_its_figure_each_one_sweeps_more_than_it_draws() {
    for ((id, wheel, front, inner), nearer) in FIGURES.into_iter().zip(NEARER_THAN_DRAWN) {
        let t = table_turn(id, wheel);
        println!(
            "{id}: corner {:.3} m, inner {:.3} m",
            t.outer, t.inner_wheel
        );
        assert!((t.outer - front).abs() < 0.04, "{id}: {:.3} m", t.outer);
        let gap = inner - t.inner_wheel;
        assert!((gap - nearer).abs() < 0.01, "{id}: {gap:.3} m");
    }
}

/// With its king pin over the rear axle of the tractor, the semi-trailer would
/// sweep less than its figure draws: its inner rear wheel would pass 0,27 m
/// farther from the centre.
#[test]
fn the_king_pin_goes_ahead_of_the_axle_of_the_tractor() {
    let mut v = vehicle("mz-ane-semirremolque");
    let ahead = -v.units[0].hitch_from_rear_axle.unwrap();
    v.units[0].hitch_from_rear_axle = Some(0.0);
    let trailer = &mut v.units[1];
    trailer.front_overhang += ahead;
    trailer.towed_from_hitch = trailer.towed_from_hitch.map(|towed| towed - ahead);
    let (_, wheel, _, inner) = FIGURES[1];
    let gap = table_turn_of(&v, wheel).inner_wheel - inner;
    assert!((gap - 0.27).abs() < 0.01, "{gap:.3} m");
}

/// At full lock, with its outer front wheel on the 12,8 m of Tabela 4-1, the truck
/// sweeps 0,10 m more than its figure.
#[test]
fn at_full_lock_the_truck_sweeps_more_than_its_figure() {
    let (id, _, front, inner) = FIGURES[0];
    let t = table_turn(id, 12.8);
    let gap = (t.outer - t.inner_wheel) - (front - inner);
    assert!((gap - 0.10).abs() < 0.01, "{gap:.3} m");
}

/// How far outside the path that its figure draws the inner rear wheel of each passes
/// at full lock, in metres: the figures turn on 12,5 m, and the 12,8 and 13,7 m of
/// Tabela 4-1 ask for the smaller angle, which governs. The gaps stay in sight here:
/// the truck sweeps more than its figure all the same, and the tractor-semitrailer,
/// less (`SEMITRAILER_NARROWER`).
const INNER_OUTSIDE_THE_FIGURES: [f64; 2] = [0.22, 1.44];

/// The 180° turn of each one on the radius of the table, against its figure.
#[test]
fn at_full_lock_each_one_passes_outside_the_path_of_its_figure() {
    let on_the_table = [12.8, 13.7].into_iter().zip(INNER_OUTSIDE_THE_FIGURES);
    for ((id, _, _, drawn), (radius, outside)) in FIGURES.into_iter().zip(on_the_table) {
        let gap = table_turn(id, radius).inner_wheel - drawn;
        assert!((gap - outside).abs() < 0.01, "{id}: {gap:.3} m");
    }
}

/// The turn of the figures, up to `exit` degrees: `v` comes along x, puts its outer
/// front wheel on the circle of `radius` centred on (0, `radius`), and leaves
/// straight.
fn turn_of(v: &Vehicle, radius: f64, exit: f64) -> Path {
    let (approach, sweep) = (40.0, exit.to_radians());
    outer_wheel_path(
        v,
        v.units[0].width / 2.0,
        (-approach, 0.0),
        |s| ((s - approach) / radius).clamp(0.0, sweep),
        approach + radius * sweep + 50.0,
    )
}

/// The farthest that the front corner of `v` goes from the centre of that turn,
/// inside it, and the nearest that its inner rear wheel passes, in metres.
fn corner_and_wheel(v: &Vehicle, radius: f64, exit: f64) -> (f64, f64) {
    let (lead, last) = (&v.units[0], v.units.last().unwrap());
    let (mut corner, mut wheel) = (0.0_f64, f64::INFINITY);
    for f in simulate(v, &turn_of(v, radius, exit), 0.02) {
        let (x, y) = f.units[0].world_point(lead.rear_axle.position, -lead.width / 2.0);
        // How far round the centre the corner is: past the exit it goes straight.
        if (0.0..=exit.to_radians()).contains(&x.atan2(radius - y)) {
            corner = corner.max(x.hypot(y - radius));
        }
        let (x, y) = f.units.last().unwrap().world_point(0.0, last.width / 2.0);
        wheel = wheel.min(x.hypot(y - radius));
    }
    (corner, wheel)
}

/// The six exits of Figura 4-3: (the turn, in degrees; the smallest radius of the
/// path of the inner rear wheel, in metres, read to 5 cm with R2 as its scale).
const EXITS: [(f64, f64); 6] = [
    (30.0, 8.42),
    (60.0, 7.36),
    (90.0, 6.62),
    (120.0, 5.95),
    (150.0, 5.55),
    (180.0, 5.48),
];

/// How much narrower than its figure the tractor-semitrailer sweeps at full lock at
/// the last five exits, in metres: the figure turns on 12,5 m, and the 13,7 m of
/// Tabela 4-1 ask for the smaller angle, which governs. In the first one the corner
/// does not reach its printed radius yet. The gaps stay in sight here: the largest
/// one is not that of the 180° turn, but that of 150°.
const SEMITRAILER_NARROWER: [f64; 5] = [0.02, 0.07, 0.29, 0.40, 0.28];

/// On the line of its figure, the tractor-semitrailer sweeps more on the inside than
/// it draws at the six exits; at full lock, it sweeps less than the figure, which
/// turns tighter than the table.
#[test]
fn at_full_lock_the_semitrailer_sweeps_less_than_its_figure() {
    let (id, on_the_figure, front, inner) = FIGURES[1];
    let v = vehicle(id);
    assert_eq!(EXITS[5].1, inner);
    for (exit, drawn) in EXITS {
        let (_, wheel) = corner_and_wheel(&v, on_the_figure, exit);
        assert!(wheel < drawn, "{exit}°: {wheel:.3} m");
    }
    for ((exit, drawn), narrower) in EXITS[1..].iter().zip(SEMITRAILER_NARROWER) {
        let (corner, wheel) = corner_and_wheel(&v, 13.7, *exit);
        println!("{exit}°: corner {corner:.3} m, inner wheel {wheel:.3} m");
        let gap = (front - drawn) - (corner - wheel);
        assert!((gap - narrower).abs() < 0.01, "{exit}°: {gap:.3} m");
    }
}

/// The radii that Figura 4-2 prints for the bus besides the 12,8 m of its outer
/// front wheel: that of its front corner («14,1m MAX») and that of its inner rear
/// wheel («7,4m MIN»), in metres.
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
    let v = vehicle("mz-ane-bus");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    let t = table_turn("mz-ane-bus", 12.8);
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
        assert!((gap - unreached).abs() < 0.01, "{gap:.3}");
    }
}

/// The figure draws the wheels of the bus astride the sides of its body. With their
/// outer faces 0,13 m outside them, its three radii come from one angle, 40,592°,
/// to 5 cm: a tighter turn, on wheels that stand out of the body, which the
/// library does not take.
#[test]
fn with_its_wheels_astride_the_sides_the_bus_would_keep_its_three_radii() {
    let mut v = vehicle("mz-ane-bus");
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

/// The rear overhang that the row of the bus prints in Tabela 4-1, in metres: with
/// it the row adds up to 12,3 m, and not to the 12,1 m that it prints. The bus
/// takes the 2,4 m of Figura 4-2, with which it does.
const BUS_ROW_OVERHANG: f64 = 2.6;

/// How much less the tail of the bus swings out than with that overhang, in metres:
/// going into the turn of its figure, and with its wheels at full lock before it
/// moves. The gaps stay in sight here.
const BUS_TAIL_SHORTER: [f64; 2] = [0.02, 0.05];

/// The tail of the bus with the overhang of its figure and with that of its row.
#[test]
fn the_tail_of_the_bus_swings_out_less_than_with_the_overhang_of_its_row() {
    let v = vehicle("mz-ane-bus");
    let (unit, half) = (&v.units[0], v.units[0].width / 2.0);
    let frames = simulate(&v, &turn_of(&v, 12.8, 180.0), 0.02);
    let swings = |overhang: f64| {
        let into_the_turn = frames
            .iter()
            .map(|f| -f.units[0].world_point(-overhang, -half).1)
            .fold(0.0, f64::max);
        let side = v.min_rear_axle_radius() + half;
        [into_the_turn, side.hypot(overhang) - side]
    };
    let (here, there) = (swings(unit.rear_overhang), swings(BUS_ROW_OVERHANG));
    for ((here, there), shorter) in here.into_iter().zip(there).zip(BUS_TAIL_SHORTER) {
        println!("{here:.3} m, and {there:.3} m with the overhang of its row");
        assert!(
            (there - here - shorter).abs() < 0.005,
            "{here:.3}, {there:.3}"
        );
    }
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

/// The radius of the first rear axle of `v` in the steady turn whose farthest
/// corner passes on `outer`, or at full lock if `v` cannot turn so tightly.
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

/// Tabela 10-1 (p. 179): the ring that a vehicle takes round each roundabout, from
/// R1 to R2 in Figura 10-6 (p. 178), in metres, 1 m clear of the central island and
/// of the inscribed circle.
const RINGS: [(f64, f64); 8] = [
    (3.0, 13.0),
    (4.0, 13.4),
    (5.0, 13.9),
    (6.0, 14.4),
    (7.0, 15.0),
    (8.0, 15.6),
    (9.0, 16.3),
    (10.0, 17.0),
];

/// How far outside R2 the front corner of each passes at full lock on the three
/// smallest roundabouts, in metres. The table is that of another vehicle, an
/// articulated one 15,5 m long with a single axle at the rear of its trailer, and
/// its smallest circles are tighter than the 12,8 and 13,7 m of Tabela 4-1 allow.
/// The gaps stay in sight here.
const OVER_THE_RING: [(&str, [f64; 3]); 4] = [
    ("mz-ane-utilitario", [0.0, 0.0, 0.0]),
    ("mz-ane-camion", [0.62, 0.22, 0.0]),
    ("mz-ane-bus", [1.15, 0.75, 0.25]),
    ("mz-ane-semirremolque", [1.17, 0.77, 0.27]),
];

/// How far outside R1 the inner side of the tractor-semitrailer passes, ring by ring,
/// in metres: it takes less than the ring of that other vehicle, as Ireland's does on
/// the same table (tests/dn_geo_03060.rs). The gaps stay in sight here.
const SEMITRAILER_CLEAR_OF_THE_RING: [f64; 8] = [3.59, 2.59, 1.59, 0.97, 0.88, 0.75, 0.71, 0.64];

/// Round every roundabout of the table, the inner side of each vehicle stays outside
/// R1, and its front corner passes on R2, but for those that it cannot turn in.
#[test]
fn each_vehicle_goes_round_the_roundabouts_inside_their_rings_or_at_full_lock() {
    for (id, over) in OVER_THE_RING {
        let v = vehicle(id);
        for (n, (r1, r2)) in RINGS.into_iter().enumerate() {
            let (outer, inner) = ring(&v, with_its_corner_on(&v, r2)).unwrap();
            let expected = over.get(n).copied().unwrap_or(0.0);
            println!("{id}, {r1} to {r2} m: {inner:.3} to {outer:.3} m");
            assert!(
                (outer - r2 - expected).abs() < 0.0075,
                "{id}: {outer:.3}, {r2} m"
            );
            assert!(inner > r1, "{id}: {inner:.3} m, inside {r1} m");
            if id == SEMITRAILER {
                let (clear, known) = (inner - r1, SEMITRAILER_CLEAR_OF_THE_RING[n]);
                assert!((clear - known).abs() < 0.01, "{r1} m: {clear:.3} m clear");
            }
        }
    }
}

/// Figura 10-7 (p. 180), a chart of the Norwegian road administration: the least
/// width of the carriageway of a roundabout with one lane, by the diameter of its
/// outer edge, for «Camião», «Autocarro» and «Camião articulado», in metres, read
/// to 5 cm. Its first diameter, 25 m, is tighter than Tabela 4-1 allows.
const DIAMETERS: [f64; 4] = [30.0, 40.0, 50.0, 60.0];
const CARRIAGEWAYS: [(&str, [f64; 4]); 3] = [
    ("mz-ane-camion", [5.10, 4.40, 3.95, 3.70]),
    ("mz-ane-bus", [6.30, 5.15, 4.55, 4.20]),
    ("mz-ane-semirremolque", [8.00, 6.00, 5.10, 4.70]),
];

/// The room that each vehicle leaves on those carriageways with its front corner on
/// the outer edge, in metres. On the two largest roundabouts the bus takes 1 cm
/// more than there is, within the 5 cm of the reading.
const ROOM: [[f64; 4]; 3] = [
    [0.19, 0.13, 0.04, 0.01],
    [0.14, 0.04, -0.01, -0.01],
    [0.88, 0.37, 0.18, 0.21],
];

#[test]
fn each_vehicle_fits_the_carriageway_of_its_class() {
    for ((id, widths), room) in CARRIAGEWAYS.into_iter().zip(ROOM) {
        let v = vehicle(id);
        for ((diameter, width), room) in DIAMETERS.into_iter().zip(widths).zip(room) {
            let (outer, inner) = ring(&v, with_its_corner_on(&v, diameter / 2.0)).unwrap();
            let left = width - (outer - inner);
            println!("{id}, {diameter} m: {left:.3} m of {width} m free");
            assert!((outer - diameter / 2.0).abs() < 0.001, "{id}, {diameter} m");
            assert!(
                (left - room).abs() < 0.0075,
                "{id}, {diameter} m: {left:.3}"
            );
        }
    }
}

/// The simulation sweeps the rings that these tests compute, to 2 mm.
#[test]
fn the_simulation_sweeps_the_same_rings() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let rear = with_its_corner_on(&v, RINGS[0].1);
        let (outer, inner) = ring(&v, rear).unwrap();
        let (o, i) = steady_radii(&v, rear.hypot(v.wheelbase()));
        let gap = (o - outer).abs().max((i - inner).abs());
        println!("{}: {i:.4} to {o:.4} m, {gap:.4} m off", d.id);
        assert!(gap <= 0.002, "{}: {gap:.4} m", d.id);
    }
}
