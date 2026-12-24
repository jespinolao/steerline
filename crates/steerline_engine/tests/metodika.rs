//! Czechia's design vehicles against the *Metodika pro rozšíření jízdních
//! pruhů ve směrových obloucích a aplikaci vlečných křivek vozidel* (Vysoké
//! učení technické v Brně and HBH projekt, Brno, 2015), which takes them from
//! the technical conditions TP 171: the dimensions of its Tabulka 1 (p. 7), but
//! for the height of the car and of the bus (`HIGHER_THAN_PRINTED`), and the
//! smallest radii and the swept widths of its Tabulky 4 to 6 (pp. 11 and
//! 12). The radius of Tabulka 1, that of the outer front corner, is checked in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, assert_wheels_at_the_sides,
    Design,
};
use common::{steady_rear_axles, vehicle};
use steerline_engine::free::FreeSteer;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{transition_length, Path, Pose, Segment};
use steerline_engine::vehicle::HeightBasis;
use steerline_engine::Vehicle;

/// Each vehicle as the standard gives it: `row`, its row; the overall length;
/// the width and the height of each unit; the drawn axles, and the king pins and
/// couplings, from the front.
/// The document does not say how many axles they have: the two rear ones of the
/// truck and of the bus are drawn 1,35 m apart, and the three of the
/// semi-trailer, 1,27 m, as in Obr. 9 (p. 15). The heights of the car and of
/// the bus are not the printed ones (`HIGHER_THAN_PRINTED`).
const DESIGNS: [Design; 4] = [
    Design {
        id: "cz-metodika-automovil",
        row: "Osobní automobil",
        length: 4.74,
        widths: &[1.76],
        heights: &[1.66],
        axles: &[0.94, 3.64],
        hitches: &[],
    },
    Design {
        id: "cz-metodika-camion",
        row: "Velký nákladní automobil",
        length: 10.1,
        widths: &[2.5],
        heights: &[3.8],
        axles: &[1.48, 6.105, 7.455],
        hitches: &[],
    },
    Design {
        id: "cz-metodika-semirremolque",
        row: "Návěsová souprava",
        length: 16.5,
        widths: &[2.5, 2.5],
        heights: &[4.0, 4.0],
        axles: &[1.43, 5.23, 10.98, 12.25, 13.52],
        hitches: &[4.5],
    },
    Design {
        id: "cz-metodika-bus-3-ejes",
        row: "Dálkový a linkový autobus",
        length: 14.95,
        widths: &[2.5],
        heights: &[3.77],
        axles: &[3.1, 10.05, 11.4],
        hitches: &[],
    },
];

/// Each name ends with «(Metodika 2015)», each class is its row, and each vehicle keeps
/// the length, the widths and the heights of its file's sources.
#[test]
fn the_design_vehicles_keep_the_printed_figures() {
    assert_keeps_its_table(&DESIGNS, " (Metodika 2015)");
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

/// The height that Tabulka 1 prints for each vehicle («Výška»), in metres, in
/// the order of `DESIGNS`.
const PRINTED_HEIGHTS: [f64; 4] = [1.51, 3.80, 4.00, 3.70];

/// The vehicles that do not take the printed height, but that of a real, higher
/// one: the car, that of a sport utility vehicle, the Škoda Kodiaq, which is a
/// passenger car too and one of the most sold in the country, while vans have a
/// class of their own (O2); and the bus, that of a coach of its length offered
/// there, the Setra S 519 HD.
const HIGHER_THAN_PRINTED: [&str; 2] = ["cz-metodika-automovil", "cz-metodika-bus-3-ejes"];

/// Each vehicle takes the height of Tabulka 1, but those of
/// `HIGHER_THAN_PRINTED`: theirs is above it, and their files say which one the
/// table prints.
#[test]
fn no_vehicle_is_lower_than_its_table_prints() {
    for (d, printed) in DESIGNS.iter().zip(PRINTED_HEIGHTS) {
        for unit in &vehicle(d.id).units {
            let height = unit.height.as_ref().unwrap();
            if HIGHER_THAN_PRINTED.contains(&d.id) {
                assert!(height.metres > printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Reference), "{}", d.id);
                let derived = height.derived.as_deref().unwrap_or_default();
                let quoted = format!("El documento imprime {printed:.2} m").replace('.', ",");
                assert!(derived.starts_with(&quoted), "{}: {derived}", d.id);
            } else {
                assert_eq!(height.metres, printed, "{}", d.id);
                assert_eq!(height.basis, Some(HeightBasis::Design), "{}", d.id);
            }
        }
    }
}

/// One of the three tables of swept widths, Tabulky 4 to 6. The radius of its
/// columns is that of the lane's axis («poloměr oblouku v ose jízdního pruhu»).
/// The document does not say which point of the vehicle runs on it: it is read as
/// the centre of the front axle, whose radius at full lock is that of the first
/// column (`the_front_axle_turns_on_the_smallest_radius_of_its_table`).
struct Tabulka {
    id: &'static str,
    /// The radius of its first column, the smallest one of its vehicle, in
    /// metres; the others are `RADII`.
    smallest: f64,
    /// The speed of the turn that gives its widths, in km/h
    /// (`each_model_sweeps_its_whole_table`).
    speed: f64,
    /// Its first column whose 90° turn is long enough to be steady.
    steady: usize,
    /// How many of its columns are those of its vehicle: all but those of
    /// `LEFT_OUT`.
    columns: usize,
    /// The «šířky vlečných křivek (aVK)», in metres: a row for each of
    /// `ANGLES`.
    widths: [[f64; 13]; 10],
}

/// The «středový úhel» of each row, in degrees; that of 0° prints the width of
/// the vehicle.
const ANGLES: [f64; 10] = [5.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0];

/// The radii of the columns, from the second one on, in metres.
const RADII: [f64; 12] = [
    10.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 75.0, 100.0, 150.0, 200.0, 250.0,
];

const TABULKY: [Tabulka; 3] = [
    // Tabulka 4, p. 11.
    Tabulka {
        id: "cz-metodika-camion",
        smallest: 8.14,
        speed: 10.0,
        steady: 1,
        columns: 13,
        widths: [
            [
                2.75, 2.75, 2.75, 2.75, 2.75, 2.75, 2.75, 2.75, 2.75, 2.75, 2.65, 2.65, 2.60,
            ],
            [
                3.00, 3.00, 3.00, 3.00, 3.00, 3.00, 3.00, 2.95, 2.80, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                3.35, 3.35, 3.35, 3.35, 3.35, 3.25, 3.10, 2.95, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                3.70, 3.70, 3.70, 3.60, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                4.00, 4.00, 3.90, 3.60, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                4.30, 4.30, 3.95, 3.60, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                4.55, 4.50, 3.95, 3.65, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                4.75, 4.60, 4.00, 3.65, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                4.95, 4.65, 4.00, 3.65, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
            [
                5.10, 4.65, 4.00, 3.65, 3.40, 3.25, 3.10, 3.00, 2.85, 2.75, 2.70, 2.65, 2.60,
            ],
        ],
    },
    // Tabulka 5, p. 11.
    Tabulka {
        id: "cz-metodika-semirremolque",
        smallest: 6.02,
        speed: 10.0,
        steady: 3,
        columns: 13,
        widths: [
            [
                2.85, 2.85, 2.85, 2.85, 2.85, 2.85, 2.85, 2.85, 2.85, 2.80, 2.75, 2.70, 2.70,
            ],
            [
                3.20, 3.20, 3.20, 3.20, 3.20, 3.20, 3.15, 3.10, 3.00, 2.90, 2.80, 2.75, 2.70,
            ],
            [
                3.80, 3.80, 3.80, 3.75, 3.65, 3.55, 3.40, 3.30, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                4.35, 4.35, 4.25, 4.05, 3.90, 3.75, 3.50, 3.35, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                4.85, 4.85, 4.60, 4.25, 4.05, 3.85, 3.55, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                5.35, 5.30, 4.80, 4.40, 4.15, 3.90, 3.60, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                5.85, 5.60, 4.95, 4.50, 4.20, 3.95, 3.60, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                6.35, 5.85, 5.10, 4.60, 4.25, 4.00, 3.60, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                6.85, 6.10, 5.20, 4.65, 4.25, 4.00, 3.60, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
            [
                7.30, 6.30, 5.30, 4.70, 4.30, 4.00, 3.60, 3.40, 3.10, 2.95, 2.80, 2.75, 2.70,
            ],
        ],
    },
    // Tabulka 6, p. 12.
    Tabulka {
        id: "cz-metodika-bus-3-ejes",
        smallest: 8.62,
        speed: 1.0,
        steady: 1,
        columns: 6,
        widths: [
            [
                2.95, 2.95, 2.95, 2.95, 2.95, 2.95, 2.90, 2.90, 2.90, 2.90, 2.90, 2.90, 2.90,
            ],
            [
                3.40, 3.40, 3.40, 3.40, 3.40, 3.40, 3.15, 3.15, 3.15, 3.15, 3.15, 3.15, 3.15,
            ],
            [
                4.20, 4.20, 4.20, 4.20, 4.20, 4.10, 3.40, 3.30, 3.30, 3.30, 3.30, 3.30, 3.30,
            ],
            [
                5.00, 5.00, 5.00, 4.90, 4.65, 4.35, 3.40, 3.40, 3.40, 3.40, 3.40, 3.40, 3.40,
            ],
            [
                5.75, 5.75, 5.65, 5.20, 4.70, 4.35, 3.55, 3.45, 3.45, 3.45, 3.45, 3.45, 3.45,
            ],
            [
                6.50, 6.50, 5.95, 5.25, 4.70, 4.35, 3.60, 3.45, 3.45, 3.45, 3.45, 3.45, 3.45,
            ],
            [
                7.20, 7.10, 6.10, 5.25, 4.70, 4.35, 3.60, 3.50, 3.50, 3.50, 3.50, 3.50, 3.50,
            ],
            [
                7.90, 7.55, 6.10, 5.25, 4.70, 4.35, 3.60, 3.50, 3.50, 3.50, 3.50, 3.50, 3.50,
            ],
            [
                8.40, 7.80, 6.10, 5.25, 4.70, 4.35, 3.60, 3.50, 3.50, 3.50, 3.50, 3.50, 3.50,
            ],
            [
                8.75, 7.95, 6.10, 5.25, 4.70, 4.35, 3.60, 3.50, 3.50, 3.50, 3.50, 3.50, 3.50,
            ],
        ],
    },
];

impl Tabulka {
    fn radius(&self, column: usize) -> f64 {
        if column == 0 {
            self.smallest
        } else {
            RADII[column - 1]
        }
    }
}

/// How wide `v` sweeps along `path`, a left turn, in metres, at its widest
/// place, where the document measures it («v nejširším místě vlečné křivky»,
/// p. 10): from the inner side of its last unit, at its rear axle and square to
/// it, out to the path of the outer front corner of the first one.
fn widest(v: &Vehicle, path: &Path) -> f64 {
    let frames = simulate(v, path, 0.05);
    let (lead, last) = (&v.units[0], v.units.last().unwrap());
    let corner: Vec<(f64, f64)> = frames
        .iter()
        .map(|f| f.units[0].world_point(lead.rear_axle.position, -lead.width / 2.0))
        .collect();
    let mut widest: f64 = 0.0;
    for (k, frame) in frames.iter().enumerate().step_by(4) {
        let pose = frame.units.last().unwrap();
        let (sin, cos) = pose.heading.sin_cos();
        // How far ahead of that axle a point is, and how far to its right.
        let seen = |p: (f64, f64)| {
            let (dx, dy) = (p.0 - pose.axle.0, p.1 - pose.axle.1);
            (dx * cos + dy * sin, dx * sin - dy * cos)
        };
        // The corner passed beside the axle at most 1000 poses before, 38 m or
        // more.
        for step in corner[k.saturating_sub(1000)..=k].windows(2) {
            let ((a, out), (b, next)) = (seen(step[0]), seen(step[1]));
            if (a < 0.0) != (b < 0.0) {
                let out = out + (next - out) * a / (a - b);
                widest = widest.max(last.width / 2.0 + out);
            }
        }
    }
    widest
}

const START: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

/// The width `v` sweeps in a steady turn with the centre of its front axle on
/// `radius`: that of 150 m of its circle.
fn steady_width(v: &Vehicle, radius: f64) -> f64 {
    let circle = Path {
        start: START,
        segments: vec![Segment::Arc {
            radius,
            sweep: 150.0 / radius,
        }],
    };
    widest(v, &circle)
}

/// At full lock, with the outer front corner on the radius of Tabulka 1, the
/// centre of the front axle turns on the smallest radius of its table, to 1 cm.
#[test]
fn the_front_axle_turns_on_the_smallest_radius_of_its_table() {
    for t in &TABULKY {
        let radius = vehicle(t.id).min_front_axle_radius();
        println!("{}: {radius:.4} m against {} m", t.id, t.smallest);
        assert!((radius - t.smallest).abs() < 0.01, "{}: {radius:.4}", t.id);
    }
}

/// How much wider than the last row of its table, that of 90°, each model
/// sweeps in a steady turn, in metres: at the column where it falls shortest,
/// and at the one where it goes farthest. The printed widths are multiples of
/// 5 cm. The document does not say how it rounds them, but nearly all are above
/// the model's: they are read as rounded up, so a model that is right falls short
/// by up to 5 cm. Two gaps go beyond:
/// - the truck falls 1,4 cm shorter at 15 m, 1,0 at 20 m and 0,1 at 50 m, where
///   its table prints one step of 5 cm more than the steady turn asks for;
/// - the bus at 10 m and the semi-trailer at 20 m go past the printed width,
///   because their 90° turn ends just before it is steady.
const STEADY_GAPS: [(&str, f64, f64); 3] = [
    ("cz-metodika-camion", -0.064, -0.009),
    ("cz-metodika-semirremolque", -0.044, 0.024),
    ("cz-metodika-bus-3-ejes", -0.025, 0.045),
];

/// In a steady turn on the radius of each column, each model sweeps the width
/// that its table prints at 90°. The columns whose 90° turn is far from steady
/// stay out: the smallest radii, and those of 10 and 15 m of the semi-trailer.
#[test]
fn each_model_sweeps_the_last_row_of_its_table_in_a_steady_turn() {
    for (t, gaps) in TABULKY.iter().zip(STEADY_GAPS) {
        let v = vehicle(t.id);
        let found: Vec<f64> = (t.steady..t.columns)
            .map(|c| {
                let (width, printed) = (steady_width(&v, t.radius(c)), t.widths[9][c]);
                println!(
                    "{}, {} m: {width:.3} m against {printed} m",
                    t.id,
                    t.radius(c)
                );
                width - printed
            })
            .collect();
        assert_gaps(t.id, &found, gaps);
    }
}

/// The smallest and the largest of the gaps `found` are those of `expected`,
/// to 2 mm.
fn assert_gaps(id: &str, found: &[f64], expected: (&str, f64, f64)) {
    let least = found.iter().copied().fold(f64::INFINITY, f64::min);
    let most = found.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "{id}: {} widths, from {least:+.4} to {most:+.4} m",
        found.len()
    );
    assert_eq!(id, expected.0);
    assert!(
        (least - expected.1).abs() <= 0.002 && (most - expected.2).abs() <= 0.002,
        "{id}: from {least:+.4} to {most:+.4} m, not {expected:?}"
    );
}

/// The turn of the tables, to the left, with the centre of the front axle of
/// `v` on `radius`: driving at `speed` km/h, the driver turns the wheel at the
/// pace that takes 6 s from lock to lock, up to the angle of that radius,
/// holds it, and lets the front axle run straight once its wheels have turned
/// `angle`, in radians.
fn turn_of_the_tables(v: &Vehicle, radius: f64, angle: f64, speed: f64) -> Path {
    let l = v.wheelbase();
    let radius = radius.max(v.min_front_axle_radius());
    // Radians per metre of the front axle.
    let pace = FreeSteer {
        speed_kmh: speed,
        lock_to_lock_s: 6.0,
        ..FreeSteer::default()
    }
    .rate(v.max_steer);
    // Where the wheels point once they are at `steer`: the body has turned the
    // integral of sin(steer) / l on the way.
    let points = |steer: f64| steer + (1.0 - steer.cos()) / (pace * l);
    let mut steer = (l / radius).asin();
    if points(steer) > angle {
        let (mut low, mut high) = (0.0, steer);
        for _ in 0..60 {
            let mid = (low + high) / 2.0;
            if points(mid) < angle {
                low = mid;
            } else {
                high = mid;
            }
        }
        steer = low;
    }
    let mut segments = vec![
        Segment::Straight { length: 25.0 },
        Segment::Transition {
            length: transition_length(0.0, steer, pace),
            from_steer: 0.0,
            to_steer: steer,
            wheelbase: l,
        },
    ];
    let held = angle - points(steer);
    if held > 1e-9 {
        segments.push(Segment::Arc {
            radius,
            sweep: held,
        });
    }
    segments.push(Segment::Straight { length: 30.0 });
    Path {
        start: START,
        segments,
    }
}

/// How much wider than its whole table each model sweeps in that turn, in
/// metres: where it falls shortest, and where it goes farthest. Up to 5 cm
/// short are the rounding of the tables, as in `STEADY_GAPS`; the rest, up to
/// 2,3 cm, is what this turn, deduced from the widths, may differ from the
/// one they were computed with.
const TABLE_GAPS: [(&str, f64, f64); 3] = [
    ("cz-metodika-camion", -0.064, 0.002),
    ("cz-metodika-semirremolque", -0.073, -0.004),
    ("cz-metodika-bus-3-ejes", -0.049, 0.017),
];

/// The document does not say how its tables were driven. The turn of
/// `turn_of_the_tables` is a deduction from their widths, and gives them whole,
/// every radius at every angle: at 10 km/h those of the truck and of the
/// semi-trailer, and at 1 km/h, almost turning the wheels at a standstill, the
/// first six columns of the bus, a vehicle for bus stops and terminals. At 8 or
/// at 12 km/h the truck would miss its own by up to 7 cm more or 14 cm less.
/// Being fitted to these same widths, the turn proves nothing about how they were
/// computed: what the test holds is that, with the dimensions and the angle of
/// each vehicle, one turn explains them all.
#[test]
fn each_model_sweeps_its_whole_table() {
    for (t, gaps) in TABULKY.iter().zip(TABLE_GAPS) {
        let v = vehicle(t.id);
        let mut found = Vec::new();
        for (degrees, printed) in ANGLES.into_iter().zip(&t.widths) {
            for (c, printed) in printed.iter().enumerate().take(t.columns) {
                let turn = turn_of_the_tables(&v, t.radius(c), degrees.to_radians(), t.speed);
                found.push(widest(&v, &turn) - printed);
            }
        }
        assert_gaps(t.id, &found, gaps);
    }
}

/// How much less than the last row of Tabulka 6 the bus would sweep, from 10
/// to 30 m, in metres, if it turned on the first of its two rear axles, 6,95 m
/// behind the front one, where Tabulka 1 dimensions its «rozvor».
const NARROWER_ON_ITS_FIRST_REAR_AXLE: [f64; 5] = [0.77, 0.47, 0.37, 0.27, 0.23];

/// The bus as it would be turning on the first of its two rear axles: with the
/// «rozvor» and the rear overhang that Tabulka 1 prints, 6,95 and 4,90 m, and
/// its front corner on the same 11,95 m.
fn on_its_first_rear_axle() -> Vehicle {
    let mut bus = vehicle(TABULKY[2].id);
    let unit = &mut bus.units[0];
    let axle = unit.front_overhang + 6.95;
    unit.rear_axle.position = axle;
    unit.rear_overhang = unit.length - axle;
    let rear = (11.95_f64.powi(2) - axle.powi(2)).sqrt() - unit.width / 2.0;
    bus.max_steer = (6.95 / rear).atan();
    bus
}

/// The bus turns on the centre of its two rear axles, 7,625 m behind the front
/// one. On the first of them, the centre of its front axle would not reach the
/// 8,62 m of Tabulka 6 either.
#[test]
fn the_bus_turns_on_the_centre_of_its_two_rear_axles() {
    let table = &TABULKY[2];
    assert!((vehicle(table.id).wheelbase() - 7.625).abs() < 1e-9);
    let bus = on_its_first_rear_axle();
    let radius = bus.min_front_axle_radius();
    assert!((radius - 8.69).abs() < 0.005, "{radius:.4}");
    for (c, narrower) in (1..).zip(NARROWER_ON_ITS_FIRST_REAR_AXLE) {
        let gap = table.widths[9][c] - steady_width(&bus, table.radius(c));
        assert!((gap - narrower).abs() < 0.01, "{}: {gap:.3}", RADII[c - 1]);
    }
}

/// How far the tail of `v` swings out of the straight from which it enters
/// `path`, a left turn, in metres: the farthest that its outer rear corner goes
/// beyond the line of its side.
fn tail_swing(v: &Vehicle, path: &Path) -> f64 {
    let unit = &v.units[0];
    let side = unit.width / 2.0;
    simulate(v, path, 0.05)
        .iter()
        .map(|f| -side - f.units[0].world_point(-unit.rear_overhang, -side).1)
        .fold(0.0, f64::max)
}

/// How much less the tail of the bus swings out than it would turning on its
/// first rear axle, in metres: (speed of the turn, in km/h; radius of the centre
/// of the front axle, the first two at full lock; how much less). A real coach
/// of its length steers its third axle and turns there, as Latvia's 14,95 m bus:
/// the model, wider on the inside, is short on this side.
const TAIL_SWINGS_LESS: [(f64, f64, f64); 4] = [
    (10.0, 8.62, 0.26),
    (1.0, 8.62, 0.22),
    (1.0, 10.0, 0.24),
    (1.0, 30.0, 0.10),
];

/// The tail of the bus in the 90° turn of `turn_of_the_tables`.
#[test]
fn the_tail_of_the_bus_swings_out_less_than_on_its_first_rear_axle() {
    let (bus, first) = (vehicle(TABULKY[2].id), on_its_first_rear_axle());
    for (speed, radius, less) in TAIL_SWINGS_LESS {
        let swing = |v: &Vehicle| {
            let turn = turn_of_the_tables(v, radius, 90f64.to_radians(), speed);
            tail_swing(v, &turn)
        };
        let (here, there) = (swing(&bus), swing(&first));
        println!("{speed} km/h, {radius} m: {here:.3} m against {there:.3} m on the first axle");
        assert!(
            (there - here - less).abs() < 0.01,
            "{speed} km/h, {radius} m: {here:.3} against {there:.3}"
        );
    }
}

/// The columns of Tabulka 6 left out: (radius, width printed at 90°, how much
/// wider the model sweeps there in a steady turn), in metres. They are those of
/// no vehicle, which sweeps less the larger the radius: the six from 50 to
/// 250 m print the same widths, and that of 40 m falls 0,75 m below that of
/// 30 m, where the bus of the first six columns sweeps 0,45 m less.
const LEFT_OUT: [(f64, f64, f64); 7] = [
    (40.0, 3.60, 0.30),
    (50.0, 3.50, 0.12),
    (75.0, 3.50, -0.25),
    (100.0, 3.50, -0.43),
    (150.0, 3.50, -0.62),
    (200.0, 3.50, -0.71),
    (250.0, 3.50, -0.77),
];

#[test]
fn the_last_columns_of_tabulka_6_are_those_of_no_vehicle() {
    let table = &TABULKY[2];
    let v = vehicle(table.id);
    assert!(table.widths.iter().all(|row| row[7..] == [row[7]; 6]));
    for (c, (radius, printed, wider)) in (table.columns..).zip(LEFT_OUT) {
        assert_eq!((table.radius(c), table.widths[9][c]), (radius, printed));
        let gap = steady_width(&v, radius) - printed;
        assert!((gap - wider).abs() < 0.01, "{radius} m: {gap:+.3}");
    }
}

/// The semi-trailer cannot hold the circle of its smallest radius: it is that
/// of a short turn, like an intersection's, and in a longer one it would close
/// in to the centre. The other three hold theirs.
#[test]
fn only_the_semitrailer_cannot_hold_its_smallest_circle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let steady = steady_rear_axles(&v, v.min_rear_axle_radius());
        assert_eq!(steady.is_none(), v.units.len() > 1, "{}", d.id);
    }
}
