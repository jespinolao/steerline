//! Lithuania's design vehicles against the R 36-01, *Automobilių kelių
//! sankryžos* (road intersections), of the Lietuvos automobilių kelių direkcija
//! (Vilnius, 2001): the dimensions of its Table F.1 (p. 77), its two tables of
//! turning radii, F.1 and E.1 (pp. 75 and 76), and the corridors that its annex D
//! draws for seven of them (pp. 68 to 74), read to scale. The outer turning
//! radius, traced by the front corner of the body, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::MM;
use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_rear_axles, vehicle};
use steerline_engine::kinematics::{simulate, Frame};
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::{Unit, Vehicle};

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The heights of seven of them are not the printed ones
/// (`HIGHER_THAN_PRINTED`). Table F.1 gives neither the joint of the articulated
/// bus nor the coupling of the trailer, read on the templates, nor how far apart
/// the axles of a group are.
const DESIGNS: [Design; 11] = [
    Design {
        id: "lt-r3601-automovil",
        row: "Lengvasis automobilis",
        length: 4.7,
        widths: &[1.75],
        heights: &[1.94],
        axles: &[0.9, 3.6],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-furgon",
        row: "Krovininiai automobiliai: tiekimo",
        length: 6.0,
        widths: &[2.1],
        heights: &[2.78],
        axles: &[0.7, 4.2],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-camion-3-ejes",
        row: "Krovininiai automobiliai: sunkieji (25 t, triašiai)",
        length: 9.5,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[1.5, 6.135, 7.465],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-recolector-2-ejes",
        row: "Šiukšliavežiai: dviašiai",
        length: 7.64,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[1.36, 5.26],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-recolector-3-ejes",
        row: "Šiukšliavežiai: triašiai",
        length: 9.45,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[1.55, 5.775, 7.105],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-camion-remolque",
        row: "Transporto priemonių junginys",
        length: 18.0,
        widths: &[2.5, 2.5, 2.5],
        heights: &[4.0, 1.25, 4.0],
        axles: &[1.5, 6.135, 7.465, 12.0, 16.7],
        hitches: &[8.25, 12.0],
    },
    Design {
        id: "lt-r3601-semirremolque",
        row: "Vilkikas su puspriekabe",
        length: 15.39,
        widths: &[2.5, 2.5],
        heights: &[4.0, 4.0],
        axles: &[1.28, 5.08, 10.31, 11.62, 12.93],
        hitches: &[4.56],
    },
    Design {
        id: "lt-r3601-bus-turismo",
        row: "Autobusai: turistinis",
        length: 12.0,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[2.55, 8.85],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-bus-2-pisos",
        row: "Autobusai: dviaukštis",
        length: 12.0,
        widths: &[2.5],
        heights: &[4.0],
        axles: &[2.45, 8.75],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-bus-urbano",
        row: "Autobusai: standartinis linijos",
        length: 11.48,
        widths: &[2.5],
        heights: &[3.4],
        axles: &[2.56, 8.44],
        hitches: &[],
    },
    Design {
        id: "lt-r3601-bus-articulado",
        row: "Autobusai: standartinis, dvigubas, su šarnyrine jungtimi",
        length: 17.4,
        widths: &[2.5, 2.5],
        heights: &[3.4, 3.4],
        axles: &[2.56, 8.19, 14.36],
        hitches: &[9.84],
    },
];

/// Each name ends with «(R 36-01)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (R 36-01)");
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

/// The front axle of a trailer with its drawbar, which carries the box on it.
fn is_drawbar(unit: &Unit) -> bool {
    unit.hitch_from_rear_axle == Some(0.0)
}

/// The length of each unit, in metres, in the order of `DESIGNS`. Table F.1
/// prints them all but three, which the files derive: the front axle of the
/// trailer with its drawbar, 3,75 m from the coupling to the axle and 0,50 m
/// behind it, and the two bodies of the articulated bus, which end 0,75 m short
/// of its joint.
const UNITS: [&[f64]; 11] = [
    &[4.70],
    &[6.00],
    &[9.50],
    &[7.64],
    &[9.45],
    &[9.50, 4.25, 7.10],
    &[6.12, 12.47],
    &[12.00],
    &[12.00],
    &[11.48],
    &[9.09, 6.81],
];

#[test]
fn each_unit_keeps_its_length() {
    for (d, lengths) in DESIGNS.iter().zip(UNITS) {
        let units = vehicle(d.id).units;
        assert_eq!(units.len(), lengths.len(), "{}", d.id);
        for (unit, length) in units.iter().zip(lengths) {
            assert!((unit.length - length).abs() < MM, "{}: {length} m", d.id);
        }
    }
}

/// How much longer Table F.1 prints the tractor than its own dimensions add up
/// to, in metres: 6,12 m against 1,28 + 3,80 + 0,94. The difference goes in its
/// tail, under the semi-trailer, where it does not change the turn: anywhere
/// else, the same radius would give a larger angle.
const TRACTOR_LONGER: f64 = 0.10;

#[test]
fn the_tractor_is_as_long_as_printed() {
    let tractor = &vehicle("lt-r3601-semirremolque").units[0];
    let longer = tractor.rear_overhang - 0.94;
    assert!((longer - TRACTOR_LONGER).abs() < 1e-9, "{longer:.3} m");
}

/// The height that Table F.1 prints for each vehicle («aukštis»), in metres, in
/// the order of `DESIGNS`: «< 4,00» for the three-axle truck and «< 3,40» for
/// the coach.
const PRINTED_HEIGHTS: [f64; 11] = [
    1.50, 2.20, 4.00, 3.30, 3.30, 4.00, 4.00, 3.40, 4.00, 3.05, 3.05,
];

/// The vehicles that take a height above the printed one, and on what basis: the
/// car, because sport utility vehicles are passenger cars too; the van and the
/// two refuse collectors, printed as high as their cabs (note 6), under a higher
/// box, which the drawings of the collectors take to the legal maximum; the
/// coach, printed lower than the ones sold there; and the two line buses, printed
/// without the equipment that such buses now carry on their roof.
const HIGHER_THAN_PRINTED: [(&str, HeightBasis); 7] = [
    ("lt-r3601-automovil", HeightBasis::Reference),
    ("lt-r3601-furgon", HeightBasis::Reference),
    ("lt-r3601-recolector-2-ejes", HeightBasis::Design),
    ("lt-r3601-recolector-3-ejes", HeightBasis::Design),
    ("lt-r3601-bus-turismo", HeightBasis::Reference),
    ("lt-r3601-bus-urbano", HeightBasis::Reference),
    ("lt-r3601-bus-articulado", HeightBasis::Reference),
];

/// The legal maximum of the country, which Table F.1 prints too («Didžiausi
/// matmenys»), in metres.
const LEGAL_MAXIMUM: f64 = 4.0;

/// Each vehicle takes the printed height, but those of `HIGHER_THAN_PRINTED`:
/// theirs is above it, and their files say which one the table prints. The
/// drawbar of the trailer, whose height the table does not give, does not count.
#[test]
fn no_vehicle_is_lower_than_its_table_prints() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        let higher = HIGHER_THAN_PRINTED.iter().find(|h| h.0 == d.id);
        for unit in vehicle(d.id).units.iter().filter(|u| !is_drawbar(u)) {
            let height = unit.height.as_ref().unwrap();
            assert!(height.metres <= LEGAL_MAXIMUM, "{}", d.id);
            if let Some(&(_, basis)) = higher {
                assert!(height.metres > printed, "{}", d.id);
                assert_eq!(height.basis, Some(basis), "{}", d.id);
                let derived = height.derived.as_deref().unwrap_or_default();
                let start: String = derived.chars().take(27).collect();
                let quoted = format!("{printed:.2}").replace('.', ",");
                let says = start.starts_with("La norma imprime ") && start.contains(&quoted);
                assert!(says, "{}: {derived}", d.id);
            } else {
                assert_eq!(height.metres, printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
            }
        }
    }
}

/// The steering angle of `v`, in degrees, with the point of its outer side that
/// is `ahead` metres before its rear axle on `radius`: the front corner of the
/// body, or the outer face of the front wheel.
fn angle(v: &Vehicle, ahead: f64, radius: f64) -> f64 {
    let rear = (radius * radius - ahead * ahead).sqrt() - v.units[0].width / 2.0;
    (v.wheelbase() / rear).atan().to_degrees()
}

/// The radius that the other of the two tables prints for four vehicles, in
/// metres, and how much larger their angle would be with it, in degrees: Table
/// E.1 for the car and the articulated bus, and Table F.1 for the city bus and
/// for the truck of the combination («< 10,50»). Each takes the larger radius,
/// the smaller angle, though the corridor of the articulated bus is drawn on its
/// 11,00 m.
const OTHER_RADIUS: [(&str, f64, f64); 4] = [
    ("lt-r3601-automovil", 5.75, 0.48),
    ("lt-r3601-bus-urbano", 11.0, 1.48),
    ("lt-r3601-bus-articulado", 11.0, 5.92),
    ("lt-r3601-camion-remolque", 10.5, 8.29),
];

#[test]
fn each_vehicle_turns_on_the_larger_of_its_printed_radii() {
    for (id, radius, larger) in OTHER_RADIUS {
        let v = vehicle(id);
        let other = angle(&v, v.units[0].rear_axle.position, radius);
        let more = other - v.max_steer.to_degrees();
        assert!((more - larger).abs() < 0.005, "{id}: {more:.3}°");
    }
}

/// The four vehicles that have no template in annex D: their printed radius, in
/// metres, and how much smaller their angle would be, in degrees, if that radius
/// were the one of the outer front wheel. The seven templates draw the radius at
/// the body, and these four are read in the same way. The double-decker turns at
/// 57,6° and the tractor at 51,3°, more than the maker's buses and tractors of the
/// library: the gaps stay in sight here.
const WITHOUT_A_TEMPLATE: [(&str, f64, f64); 4] = [
    ("lt-r3601-camion-3-ejes", 9.60, 5.68),
    ("lt-r3601-semirremolque", 6.65, 9.24),
    ("lt-r3601-bus-turismo", 11.50, 8.99),
    ("lt-r3601-bus-2-pisos", 10.20, 14.71),
];

#[test]
fn four_vehicles_are_read_at_the_body_without_a_template() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let drawn = CORRIDORS.iter().any(|c| c.id == d.id);
        let Some(&(_, radius, known)) = WITHOUT_A_TEMPLATE.iter().find(|w| w.0 == d.id) else {
            assert!(drawn, "{}", d.id);
            continue;
        };
        assert!(!drawn, "{}", d.id);
        let smaller = v.max_steer.to_degrees() - angle(&v, v.wheelbase(), radius);
        assert!((smaller - known).abs() < 0.005, "{}: {smaller:.3}°", d.id);
    }
}

/// The seven turns that each template draws, in degrees.
const TURNS: [f64; 7] = [36.0, 54.0, 72.0, 90.0, 108.0, 126.0, 144.0];

/// The corridor that annex D («Automobilių eismo posūkiuose koridorių šablonai»)
/// draws for a vehicle, in the second of its two ways of driving, very slowly
/// and turning the wheel ever faster (p. 67), the tighter one. The templates
/// print only the dimensions of the vehicle: this is read to scale on the
/// drawing, in metres, with the length of the vehicle on its plan as the scale.
/// Measured in two other ways at that scale, the widths change by up to 0,1 m from
/// 90° on.
struct Corridor {
    id: &'static str,
    /// How wide it gets in each of `TURNS`: from the arc of its outer edge to
    /// where its inner edge comes nearest to the centre of that arc.
    width: [f64; 7],
    /// How wide it draws the body, in the straight strip where the vehicle comes.
    body: f64,
    /// How far the tail swings out of that strip.
    tail: f64,
}

const CORRIDORS: [Corridor; 7] = [
    // P. 68.
    Corridor {
        id: "lt-r3601-automovil",
        width: [2.55, 2.64, 2.81, 2.92, 2.96, 2.96, 2.96],
        body: 1.7,
        tail: 0.0,
    },
    // P. 69.
    Corridor {
        id: "lt-r3601-furgon",
        width: [3.26, 3.4, 3.5, 3.55, 3.59, 3.6, 3.62],
        body: 2.01,
        tail: 0.18,
    },
    // P. 70.
    Corridor {
        id: "lt-r3601-recolector-2-ejes",
        width: [4.06, 4.21, 4.24, 4.24, 4.24, 4.24, 4.24],
        body: 2.27,
        tail: 0.23,
    },
    // P. 71.
    Corridor {
        id: "lt-r3601-recolector-3-ejes",
        width: [3.92, 4.16, 4.39, 4.53, 4.62, 4.68, 4.67],
        body: 2.35,
        tail: 0.27,
    },
    // P. 72.
    Corridor {
        id: "lt-r3601-bus-urbano",
        width: [4.52, 4.85, 5.15, 5.38, 5.56, 5.7, 5.71],
        body: 2.37,
        tail: 0.22,
    },
    // P. 73.
    Corridor {
        id: "lt-r3601-bus-articulado",
        width: [5.04, 5.52, 5.89, 6.24, 6.42, 6.52, 6.63],
        body: 2.46,
        tail: 0.33,
    },
    // P. 74.
    Corridor {
        id: "lt-r3601-camion-remolque",
        width: [5.28, 5.61, 5.92, 6.06, 6.17, 6.26, 6.29],
        body: 2.51,
        tail: 0.31,
    },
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

/// What `v` sweeps in a turn of `degrees`, with its wheels at the lock before it
/// moves on and straight again at the end: how wide its band gets, from the
/// circle of the outer front corner to the nearest point to its centre that any
/// unit reaches, and how far a body swings out of the side it starts from.
fn swept(v: &Vehicle, degrees: f64) -> (f64, f64) {
    let (lock, radius, approach) = (v.max_steer, v.min_front_axle_radius(), 20.0);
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
                sweep: degrees.to_radians(),
            },
            turned(lock, 0.0),
            Segment::Straight { length: 25.0 },
        ],
    };
    let frames = simulate(v, &path, 0.01);
    let centre = (approach - radius * lock.sin(), radius * lock.cos());
    let front = &v.units[0];
    let half = front.width / 2.0;
    let corner = (v.min_rear_axle_radius() + half).hypot(front.rear_axle.position);
    let out = frames
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .filter(|(unit, _)| !is_drawbar(unit))
        .flat_map(|(unit, pose)| unit_outline(unit, pose))
        .map(|(_, y)| -half - y)
        .fold(0.0, f64::max);
    (corner - nearest_side(v, &frames, centre), out)
}

/// How much more than its corridor each model sweeps, in metres: in the turn
/// where it goes least beyond the drawing, and in the one where it goes farthest.
/// The models start with their wheels at the lock, and the templates turn them
/// on the way.
const WIDER_THAN_DRAWN: [(&str, f64, f64); 7] = [
    ("lt-r3601-automovil", 0.04, 0.45),
    ("lt-r3601-furgon", 0.16, 0.52),
    ("lt-r3601-recolector-2-ejes", 0.30, 0.48),
    ("lt-r3601-recolector-3-ejes", 0.23, 0.99),
    ("lt-r3601-bus-urbano", 0.63, 1.82),
    ("lt-r3601-bus-articulado", 0.40, 1.40),
    ("lt-r3601-camion-remolque", 0.19, 0.28),
];

/// The coupling of the truck with trailer that the side view of its template draws,
/// in metres behind the rear axles, rounded down, and how much less than its
/// corridor the model would sweep with it, in metres. The standard does not
/// dimension the coupling: the file takes the one of the plan of that template,
/// where the sides of the drawbar, drawn on under the truck, meet.
const COUPLING_OF_THE_SIDE_VIEW: (f64, f64) = (2.10, 0.15);

/// How much more than its corridor `v` sweeps in each of `TURNS`, in metres.
fn beyond_the_corridor(v: &Vehicle, corridor: &Corridor) -> Vec<f64> {
    let widths = TURNS.iter().zip(corridor.width);
    widths.map(|(&d, drawn)| swept(v, d).0 - drawn).collect()
}

/// Each model sweeps more than the corridor that its template draws, in the seven
/// turns.
#[test]
fn each_model_sweeps_the_corridor_of_its_template() {
    for corridor in &CORRIDORS {
        let id = corridor.id;
        let more = beyond_the_corridor(&vehicle(id), corridor);
        println!("{id}: {more:.3?} m more than drawn");
        let &(_, least, most) = WIDER_THAN_DRAWN.iter().find(|w| w.0 == id).unwrap();
        let smallest = more.iter().copied().fold(f64::INFINITY, f64::min);
        let largest = more.iter().copied().fold(0.0, f64::max);
        assert!((smallest - least).abs() < 0.0075, "{id}: {smallest:.4} m");
        assert!((largest - most).abs() < 0.0075, "{id}: {largest:.4} m");
    }
}

/// Coupled where the side view of its template draws it, with the drawbar as much
/// shorter, the truck with trailer would sweep less than its corridor.
#[test]
fn the_coupling_of_the_side_view_sweeps_less() {
    let (coupling, less) = COUPLING_OF_THE_SIDE_VIEW;
    let mut v = vehicle("lt-r3601-camion-remolque");
    let farther = coupling - v.units[0].hitch_from_rear_axle.unwrap();
    v.units[0].hitch_from_rear_axle = Some(coupling);
    let drawbar = &mut v.units[1];
    drawbar.towed_from_hitch = drawbar.towed_from_hitch.map(|towed| towed - farther);
    drawbar.rear_axle.position -= farther;
    drawbar.length -= farther;
    let corridor = CORRIDORS.iter().find(|c| c.id == v.id).unwrap();
    let more = beyond_the_corridor(&v, corridor);
    println!("coupled at {coupling} m: {more:.3?} m more than drawn");
    let smallest = more.iter().copied().fold(f64::INFINITY, f64::min);
    assert!((smallest + less).abs() < 0.0075, "{smallest:.4} m");
}

/// The templates draw the bodies up to 0,23 m narrower than the table, at the
/// scale of their length. With its bodies as wide as drawn, each model still
/// sweeps its corridor, to 1 cm.
#[test]
fn a_model_as_wide_as_drawn_sweeps_its_corridor_too() {
    for corridor in &CORRIDORS {
        let id = corridor.id;
        let mut v = vehicle(id);
        for unit in &mut v.units {
            unit.width = corridor.body;
        }
        let more = beyond_the_corridor(&v, corridor);
        println!("{id}, {} m wide: {more:.3?} m more", corridor.body);
        let short = -more.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(short < 0.01, "{id}: {short:.4} m");
    }
}

/// At the lock from the start, the tail of each model swings out farther than its
/// template draws it. That swing is the sign that the corridor is that of the
/// body, though the annex says that the wheels describe it (p. 67).
#[test]
fn each_tail_swings_out_more_than_on_its_template() {
    for corridor in &CORRIDORS {
        let (_, out) = swept(&vehicle(corridor.id), 144.0);
        println!("{}: {out:.3} m against {} m", corridor.id, corridor.tail);
        assert!(out > corridor.tail, "{}: {out:.3} m", corridor.id);
    }
}

/// The tractor-semitrailer cannot hold the circle of its radius: it is that of a
/// short turn, like an intersection's. Every other vehicle holds its own.
#[test]
fn only_the_semi_trailer_cannot_hold_its_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(
            steady.is_none(),
            d.id == "lt-r3601-semirremolque",
            "{}",
            d.id
        );
    }
}
