//! Korea's four design vehicles (설계기준자동차) against their rule and its
//! commentary: the dimensions of the table of art. 5, paragraph 2, of the
//! 도로의 구조·시설 기준에 관한 규칙 (국토교통부령 제1588호), the axles that
//! MOLIT's commentary (해설, December 2021) gives them, a truck with two rear
//! axles and a four-axle semi-trailer whose king pin is over the tractor's
//! rear axle (pp. 47–48 and 262–263), and the widening the commentary
//! derives for them (pp. 259–267). Their turning radius, at the centre of the
//! outer front wheel, is checked in tests/published_radius.rs.

use std::f64::consts::PI;

use steerline_engine::kinematics::simulate;
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::side_view::{side_view, straight_length, Stroke};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// One design vehicle as its rule gives it: (id, its row in the table,
/// overall length, width of each unit, height of each unit, the drawn axles
/// in metres from the front, and the hitches in metres from the front).
struct Design {
    id: &'static str,
    row: &'static str,
    length: f64,
    widths: &'static [f64],
    heights: &'static [f64],
    axles: &'static [f64],
    hitches: &'static [f64],
}

/// The table of art. 5, paragraph 2: 앞내민길이, then 축간거리 (앞축간거리
/// and 뒤축간거리 in the semi-trailer), to the centre of a rear tandem,
/// whose two axles figure 1-3 of the commentary draws 1,05 m apart.
const DESIGNS: [Design; 4] = [
    Design {
        id: "kr-gujo-turismo",
        row: "승용자동차",
        length: 4.70,
        widths: &[1.70],
        heights: &[2.0],
        axles: &[0.80, 3.50],
        hitches: &[],
    },
    Design {
        id: "kr-gujo-vehiculo-pequeno",
        row: "소형자동차",
        length: 6.00,
        widths: &[2.00],
        heights: &[2.8],
        axles: &[1.00, 4.70],
        hitches: &[],
    },
    Design {
        id: "kr-gujo-camion",
        row: "대형자동차",
        length: 13.00,
        widths: &[2.50],
        heights: &[4.0],
        axles: &[2.50, 8.475, 9.525],
        hitches: &[],
    },
    Design {
        id: "kr-gujo-semirremolque",
        row: "세미트레일러",
        length: 16.70,
        widths: &[2.50, 2.50],
        heights: &[4.0, 4.0],
        axles: &[1.30, 5.50, 13.975, 15.025],
        hitches: &[5.50],
    },
];

const MM: f64 = 0.0005;

fn vehicle(id: &str) -> Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the library"))
}

#[test]
fn the_design_vehicles_keep_the_lengths_widths_and_heights_of_article_5() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        assert!(v.name.ends_with(" (도로구조규칙)"), "{}: {}", d.id, v.name);
        assert_eq!(v.class, d.row, "{}", d.id);
        assert!(
            v.sources
                .iter()
                .any(|s| s.locator.contains(&format!("«{}»", d.row))),
            "{}: no source quotes its row «{}»",
            d.id,
            d.row
        );
        assert!((straight_length(&v) - d.length).abs() < MM, "{}", d.id);
        let widths: Vec<f64> = v.units.iter().map(|u| u.width).collect();
        assert_eq!(widths, d.widths, "{}", d.id);
        let heights: Vec<f64> = v
            .units
            .iter()
            .map(|u| u.height.as_ref().unwrap().metres)
            .collect();
        assert_eq!(heights, d.heights, "{}", d.id);
    }
}

/// The axles of the side view, from the front: a tandem's two axles 1,05 m
/// apart around its equivalent axle.
#[test]
fn the_side_views_draw_the_axles_of_the_commentary() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut drawn: Vec<f64> = side_view(&v)
            .strokes
            .iter()
            .filter_map(|stroke| match *stroke {
                Stroke::Circle {
                    center: (x, y),
                    radius,
                } if (y - radius).abs() < 1e-9 => Some(x),
                _ => None,
            })
            .collect();
        drawn.sort_by(f64::total_cmp);
        drawn.dedup_by(|a, b| (*a - *b).abs() < MM);
        assert_eq!(drawn.len(), d.axles.len(), "{}: {drawn:?}", d.id);
        for (x, expected) in drawn.iter().zip(d.axles) {
            assert!((x - expected).abs() < MM, "{}: {drawn:?}", d.id);
        }
    }
}

/// The king pin is over the tractor's rear axle («as» = 0, 해설, pp.
/// 262–263), 1,3 + 4,2 m from the front, and the trailer's tandem 9,0 m
/// behind it («a2»).
#[test]
fn the_king_pin_is_over_the_tractors_rear_axle() {
    for d in &DESIGNS {
        let v = vehicle(d.id);
        let mut hitches = Vec::new();
        let mut front = 0.0;
        for pair in v.units.windows(2) {
            let (lead, towed) = (&pair[0], &pair[1]);
            assert_eq!(lead.hitch_from_rear_axle, Some(0.0), "{}", d.id);
            let hitch = front + lead.rear_axle.position + lead.hitch_from_rear_axle.unwrap();
            hitches.push(hitch);
            assert_eq!(towed.towed_from_hitch, Some(9.0), "{}", d.id);
            front = hitch - towed.front_overhang;
        }
        assert_eq!(hitches.len(), d.hitches.len(), "{}", d.id);
        for (x, expected) in hitches.iter().zip(d.hitches) {
            assert!((x - expected).abs() < MM, "{}: {hitches:?}", d.id);
        }
    }
}

/// The commentary's parameters of a vehicle (해설, pp. 262–264).
struct Widening {
    id: &'static str,
    /// The wheelbase of the vehicle or of the tractor.
    a: f64,
    /// Its width.
    b: f64,
    /// Its front overhang.
    uf: f64,
    /// Of a semi-trailer, the trailer: from the king pin to its axle (a2),
    /// from the king pin to the tractor's rear axle (as) and its width (b2).
    towed: Option<Towed>,
}

struct Towed {
    a2: f64,
    hitch: f64,
    b2: f64,
}

const WIDENING: [Widening; 3] = [
    Widening {
        id: "kr-gujo-vehiculo-pequeno",
        a: 3.7,
        b: 2.0,
        uf: 1.0,
        towed: None,
    },
    Widening {
        id: "kr-gujo-camion",
        a: 6.5,
        b: 2.5,
        uf: 2.5,
        towed: None,
    },
    Widening {
        id: "kr-gujo-semirremolque",
        a: 4.2,
        b: 2.5,
        uf: 1.3,
        towed: Some(Towed {
            a2: 9.0,
            hitch: 0.0,
            b2: 2.5,
        }),
    },
];

fn widening(id: &str) -> &'static Widening {
    WIDENING.iter().find(|w| w.id == id).unwrap()
}

impl Widening {
    /// The swept width B the commentary derives for the vehicle turning
    /// steadily with the centre of its front on the lane's centre line, of
    /// radius `rc` (해설, eqs. 5-23 and 5-25): from the outer front corner,
    /// √((X + b/2)² + (a + Uf)²) with X = √(rc² − (a + Uf)²) the radius of
    /// the tractor's rear axle, to the inner side of the last unit at its
    /// axle, √(X² + as² − a2²) − b2/2 (X − b/2 in a rigid vehicle).
    fn width(&self, rc: f64) -> f64 {
        let reach = self.a + self.uf;
        let x = (rc * rc - reach * reach).sqrt();
        let outer = ((x + self.b / 2.0).powi(2) + reach * reach).sqrt();
        let inner = match &self.towed {
            Some(t) => (x * x + t.hitch * t.hitch - t.a2 * t.a2).sqrt() - t.b2 / 2.0,
            None => x - self.b / 2.0,
        };
        outer - inner
    }
}

/// The widening per lane, ε = B − b, that the commentary computes (해설,
/// table 5-11, pp. 266–267, «계산값»), at the radii that bound the steps of
/// the table of art. 22: (id, lane radius, ε to the centimetre).
const TABLE_5_11: [(&str, f64, f64); 22] = [
    ("kr-gujo-camion", 200.0, 0.20),
    ("kr-gujo-camion", 110.0, 0.36),
    ("kr-gujo-camion", 65.0, 0.61),
    ("kr-gujo-camion", 45.0, 0.88),
    ("kr-gujo-camion", 35.0, 1.14),
    ("kr-gujo-camion", 25.0, 1.60),
    ("kr-gujo-camion", 20.0, 2.01),
    ("kr-gujo-camion", 18.0, 2.25),
    ("kr-gujo-camion", 15.0, 2.77),
    ("kr-gujo-semirremolque", 280.0, 0.20),
    ("kr-gujo-semirremolque", 150.0, 0.37),
    ("kr-gujo-semirremolque", 90.0, 0.62),
    ("kr-gujo-semirremolque", 65.0, 0.86),
    ("kr-gujo-semirremolque", 50.0, 1.12),
    ("kr-gujo-semirremolque", 40.0, 1.40),
    ("kr-gujo-semirremolque", 35.0, 1.61),
    ("kr-gujo-semirremolque", 30.0, 1.89),
    ("kr-gujo-semirremolque", 20.0, 2.96),
    ("kr-gujo-vehiculo-pequeno", 55.0, 0.20),
    ("kr-gujo-vehiculo-pequeno", 45.0, 0.24),
    ("kr-gujo-vehiculo-pequeno", 25.0, 0.43),
    ("kr-gujo-vehiculo-pequeno", 15.0, 0.71),
];

/// The commentary's closed forms, with the parameters of the library's
/// vehicles, give the widening of its table 5-11, from which art. 22 takes
/// its steps.
#[test]
fn the_commentary_formulas_give_its_table_5_11() {
    for (id, rc, published) in TABLE_5_11 {
        let w = widening(id);
        let v = vehicle(id);
        let unit = &v.units[0];
        let steer = unit.steer_axle.as_ref().unwrap();
        // The library's vehicle has the commentary's parameters.
        assert!((v.wheelbase() - w.a).abs() < 1e-9, "{id}");
        assert!(
            (unit.width - w.b).abs() < 1e-9 && (steer.position - w.uf).abs() < 1e-9,
            "{id}"
        );
        if let Some(t) = &w.towed {
            assert_eq!(unit.hitch_from_rear_axle, Some(t.hitch), "{id}");
            assert_eq!(v.units[1].towed_from_hitch, Some(t.a2), "{id}");
            assert_eq!(v.units[1].width, t.b2, "{id}");
        }
        let epsilon = w.width(rc) - w.b;
        assert!(
            (epsilon - published).abs() <= 0.006,
            "{id}, R {rc} m: ε = {epsilon:.3} m; table 5-11: {published:.2} m"
        );
    }
}

/// Distance from `p` to the segment `a`–`b`.
fn to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// The steady width Steerline sweeps with the centre of the front on the
/// lane's centre line of radius `rc`: a long left turn whose front axle
/// centre runs on the radius that puts the front's centre on `rc`, measured
/// over its last turn, from the farthest point of any unit to the nearest
/// side of any unit.
fn swept_width(v: &Vehicle, rc: f64) -> f64 {
    let unit = &v.units[0];
    let reach = v.wheelbase() + unit.steer_axle.as_ref().unwrap().position;
    let rear = (rc * rc - reach * reach).sqrt();
    let radius = rear.hypot(v.wheelbase());
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 4.0 * 2.0 * PI,
        }],
    };
    let frames = simulate(v, &path, 0.01);
    let from = frames
        .iter()
        .position(|f| f.s > 3.0 * 2.0 * PI * radius)
        .expect("path long enough");
    let centre = (0.0, radius);
    let (mut outer, mut inner) = (0.0_f64, f64::INFINITY);
    for f in &frames[from..] {
        for (unit, pose) in v.units.iter().zip(&f.units) {
            let outline = unit_outline(unit, pose);
            let n = outline.len();
            for i in 0..n {
                let p = outline[i];
                outer = outer.max((p.0 - centre.0).hypot(p.1 - centre.1));
                inner = inner.min(to_segment(centre, p, outline[(i + 1) % n]));
            }
        }
    }
    outer - inner
}

/// In a steady turn with the centre of its front on the lane's centre line,
/// each vehicle sweeps the width of the commentary's closed form: Steerline
/// reproduces the widening of art. 22 of the rule (계산값 of table 5-11).
#[test]
fn the_steady_swept_width_is_the_commentarys() {
    for (id, rc) in [
        ("kr-gujo-vehiculo-pequeno", 15.0),
        ("kr-gujo-vehiculo-pequeno", 25.0),
        ("kr-gujo-camion", 15.0),
        ("kr-gujo-camion", 25.0),
        ("kr-gujo-semirremolque", 20.0),
        ("kr-gujo-semirremolque", 35.0),
    ] {
        let v = vehicle(id);
        let swept = swept_width(&v, rc);
        let closed = widening(id).width(rc);
        assert!(
            (swept - closed).abs() < 0.002,
            "{id}, R {rc} m: Steerline sweeps {swept:.4} m; the commentary, {closed:.4} m"
        );
    }
}
