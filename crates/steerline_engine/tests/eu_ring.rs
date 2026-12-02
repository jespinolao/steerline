//! The legal ring of the EU, Great Britain, Korea and China: a bus
//! type-approved in the European Union turns within a swept circle of outer
//! radius 12,50 m and
//! inner radius 5,30 m (Directive 96/53/EC, Annex I, point 1.5; Implementing
//! Regulation (EU) 2021/535, Annex XIII, Part 2, Section C, points 7.1 to
//! 7.3; UN Regulation No 107, Annex 11, paragraph 3.4). Great Britain keeps
//! the same ring for every bus in use (Road Vehicles (Construction and Use)
//! Regulations 1986, SI 1986/1078, reg. 13) and in its type approval (the
//! GB version of Regulation (EU) No 1230/2012, Annex I, Part B, point 7).
//! The library's maker buses homologated in the EU or type-approved in Great
//! Britain pass it: at full lock their outermost front point stays within
//! 12,50 m, and with that point guided on 12,50 m no point of the vehicle
//! comes inside 5,30 m. That point is the arc of the rounded front corners
//! where the maker's own figures or plan drawing give their radius
//! (`FRONT_CORNERS`), else the plan's square corner. The ring caps the safe
//! side of their turn: a reading that would turn wider than the law allows
//! is limited to it. It never moves a dimension: where the radius of the
//! front corners is not known, the model guides a sharp corner on 12,50 m,
//! while the real bus guides its rounded front there, a wider turn, so a
//! model built on a dimension measured on the maker's drawing may come
//! inside 5,30 m; the measurement stands, and only the outer circle is
//! checked (`MEASURED_INSIDE`). A radius measured on a drawing is taken at
//! the drawn corner that stands farther back, the smaller angle, even when
//! the other corner would bring the model inside 5,30 m. Korea sets the
//! same ring for every bus (승합자동차) in its vehicle rules (자동차 및
//! 자동차부품의 성능과 기준에 관한 규칙, art. 9 ②), and its test method
//! (자동차 및 자동차부품의 성능과 기준 시행세칙, annex 2, n.º 24, 3.2.1 to
//! 3.2.5) turns the bus through 360° within the two circles, with its
//! swing-out on entry limited to 0,6 m: a bus type-approved in Korea is held
//! to the same two circles (`KR_TYPE_APPROVED`). China sets the same ring for
//! every motor vehicle and combination, a 车辆通道圆 of 25 000 mm outer and
//! 10 600 mm inner diameter (GB 1589-2016, 4.4.1, measured by its annex B;
//! the GB 1589-2026 replaces it from 2027-07-01): a bus type-approved in
//! China, from its own Chinese sheet and not from an export sheet, is held
//! to the same two circles (`CN_TYPE_APPROVED`). The swing-out is not
//! measured here, for Korea and China as for the EU. The design vehicles of
//! the standards are design envelopes, not homologated vehicles, and stay
//! out.

mod common;

use std::f64::consts::PI;

use common::front_corners::{farthest, front_corner};
use steerline_engine::kinematics::{simulate, UnitPose};
use steerline_engine::library::builtin;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::unit_outline;
use steerline_engine::Vehicle;

/// Outer and inner radius of the ring (m).
const OUTER: f64 = 12.50;
const INNER: f64 = 5.30;

/// Slack, in metres, for the corner of a turn capped on the ring: its
/// angle is rounded down, so the corner passes at most this much outside
/// 12,50 m, as the radii of `published_radius.rs` do.
const TOLERANCE: f64 = 0.001;

/// The EU-homologated maker buses of the library. Each cites the
/// Implementing Regulation (EU) 2021/535 in a source of its steering.
const EU_TYPE_APPROVED: [&str; 15] = [
    "ficha-bus-bluebus-12",
    "ficha-bus-heuliez-gx-337-elec",
    "ficha-bus-heuliez-gx-437-elec",
    "ficha-bus-irizar-ie-bus-12",
    "ficha-bus-irizar-ie-tram-12",
    "ficha-bus-irizar-ie-tram-18",
    "ficha-bus-iveco-urbanway-12-gnc",
    "ficha-bus-iveco-urbanway-18-gnc",
    "ficha-bus-menarini-citymood-10",
    "ficha-bus-menarini-citymood-12",
    "ficha-bus-menarini-citymood-12e",
    "ficha-bus-menarini-citymood-18",
    "ficha-bus-mercedes-benz-ecitaro",
    "ficha-bus-mercedes-benz-ecitaro-g",
    "ficha-bus-volvo-7900-electric-articulated-18",
];

/// The maker buses of the library type-approved in Great Britain, from
/// their British sheets (the New Routemaster, from TfL's build
/// specification). Each cites the Construction and Use Regulations
/// (SI 1986/1078), whose reg. 13 sets the ring for every bus in use, and
/// the GB version of Regulation (EU) No 1230/2012, in a source of its
/// steering.
const GB_TYPE_APPROVED: [&str; 8] = [
    "ficha-bus-alexander-dennis-enviro400ev-londres",
    "ficha-bus-alexander-dennis-enviro400ev",
    "ficha-bus-alexander-dennis-enviro400-115",
    "ficha-bus-alexander-dennis-enviro200-108",
    "ficha-bus-alexander-dennis-enviro200-89",
    "ficha-bus-mercedes-benz-citaro-k",
    "ficha-bus-wrightbus-streetdeck-106",
    "ficha-bus-wrightbus-new-routemaster",
];

/// The maker buses of the library type-approved in Korea, from their Korean
/// sheets. Each cites, in a source of its steering, the vehicle rules whose
/// art. 9 ② sets the ring (자동차 및 자동차부품의 성능과 기준에 관한 규칙)
/// and their test method (자동차 및 자동차부품의 성능과 기준 시행세칙, annex
/// 2, n.º 24). None yet: the list fixes the cap for the ones to come.
const KR_TYPE_APPROVED: [&str; 0] = [];

/// The maker buses of the library type-approved in China, from their own
/// Chinese sheets, not from export sheets. Each cites, in a source of its
/// steering, the GB 1589 whose 4.4.1 sets the ring and whose annex B
/// measures it: the GB 1589-2016, and the GB 1589-2026 that replaces it from
/// 2027-07-01. None yet: the list fixes the cap for the ones to come.
const CN_TYPE_APPROVED: [&str; 0] = [];

/// The EU buses whose model, built on a dimension measured on the maker's
/// drawing and rounded to the safe side, comes inside 5,30 m with its
/// outermost front point guided on 12,50 m. The measurement stands and only
/// the outer circle is checked; the test fails if one of them stops coming
/// inside, so the list cannot outlive its reason. None today: the Irizar ie
/// tram 18 m, with its articulation measured 1,88 m behind the middle axle
/// on Irizar's seat plan, came inside with a square corner (5,037 m), and
/// stays outside with the rounded front measured on the same plan (5,321 m).
/// That radius, 0,41 m, comes from the upper drawn corner, the larger
/// set-back and so the smaller angle. The lower drawn corner stands back 28 %
/// less, on a front that should be symmetric: its radius, 0,290 m (0,30 m
/// rounded up), would give a cap of 37,51° and put the rear unit at
/// 5,246 m, inside 5,30 m.
const MEASURED_INSIDE: [&str; 0] = [];

/// A settled left turn of `v` whose front axle centre runs on `radius`:
/// the frames after two whole turns. The centre of the turn is (0, radius).
fn settled(v: &Vehicle, radius: f64) -> Vec<steerline_engine::kinematics::Frame> {
    let path = Path {
        start: Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.0,
        },
        segments: vec![Segment::Arc {
            radius,
            sweep: 3.0 * 2.0 * PI,
        }],
    };
    let frames = simulate(v, &path, 0.01);
    let from = frames
        .iter()
        .position(|f| f.s > 2.0 * 2.0 * PI * radius)
        .expect("path long enough");
    frames[from..].to_vec()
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

/// The radius at which the farthest point of the first unit passes, in a
/// steady left turn whose rear axle centre runs on `rear`: its outermost
/// front point, on the arc of a rounded front (`FRONT_CORNERS`) or at the
/// square corner.
fn corner_at(v: &Vehicle, rear: f64) -> f64 {
    let local = UnitPose {
        axle: (0.0, 0.0),
        heading: 0.0,
    };
    farthest(&v.units[0], &local, front_corner(&v.id), (0.0, rear))
}

/// The ring, as the EU type-approval tests it: at full lock the outermost
/// front point passes within 12,50 m; with that point guided on 12,50 m,
/// no point of any unit comes inside 5,30 m.
fn ring_check(v: &Vehicle) -> Result<(), String> {
    outer_check(v)?;
    inner_check(v)
}

/// The outer circle: at full lock the outermost front point passes within
/// 12,50 m.
fn outer_check(v: &Vehicle) -> Result<(), String> {
    let lock = v.min_front_axle_radius();
    let rho = front_corner(&v.id);
    let corner = settled(v, lock)
        .iter()
        .map(|f| farthest(&v.units[0], &f.units[0], rho, (0.0, lock)))
        .fold(0.0, f64::max);
    if corner > OUTER + TOLERANCE {
        return Err(format!(
            "{}: at full lock the outermost front point passes at {corner:.4} m, outside the outer radius of 12.50 m",
            v.id
        ));
    }
    Ok(())
}

/// The inner circle: with the outermost front point guided on 12,50 m, no
/// point of any unit comes inside 5,30 m.
fn inner_check(v: &Vehicle) -> Result<(), String> {
    // The steady turn whose outermost front point runs on 12,50 m: the
    // radius of the rear axle centre, by bisection (that point moves out as
    // the turn opens), and from it that of the front axle centre. The inner
    // side is measured on the square outline, which a rounded front only
    // trims at the front.
    let (mut low, mut high) = (0.0, OUTER);
    for _ in 0..200 {
        let mid = (low + high) / 2.0;
        if corner_at(v, mid) < OUTER {
            low = mid;
        } else {
            high = mid;
        }
    }
    let ring = low.hypot(v.wheelbase());
    let frames = settled(v, ring);
    let inner = frames
        .iter()
        .flat_map(|f| v.units.iter().zip(&f.units))
        .flat_map(|(unit, pose)| {
            let outline = unit_outline(unit, pose);
            let n = outline.len();
            (0..n)
                .map(move |i| to_segment((0.0, ring), outline[i], outline[(i + 1) % n]))
                .collect::<Vec<_>>()
        })
        .fold(f64::INFINITY, f64::min);
    if inner < INNER {
        return Err(format!(
            "{}: with the outermost front point guided on 12.50 m, a point passes {inner:.4} m from the centre, inside the inner radius of 5.30 m",
            v.id
        ));
    }
    Ok(())
}

/// The buses `ids`, homologated under the rules that a source of their
/// steering must cite (each of `citations`, in its document), against the
/// ring: each passes it, or, listed in `MEASURED_INSIDE`, passes the outer
/// circle and still comes inside the inner one. Returns the failures.
fn ring_failures(ids: &[&str], citations: &[&str]) -> Vec<String> {
    let library = builtin();
    let mut failures = Vec::new();
    for &id in ids {
        let v = library
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the library"));
        for citation in citations {
            assert!(
                v.sources
                    .iter()
                    .any(|s| s.document.contains(citation)
                        && s.fields.iter().any(|f| f == "max_steer")),
                "{id}: no source of max_steer cites «{citation}»"
            );
        }
        if let Err(failure) = outer_check(v) {
            failures.push(failure);
        } else if !MEASURED_INSIDE.contains(&id) {
            if let Err(failure) = inner_check(v) {
                failures.push(failure);
            }
        } else if inner_check(v).is_ok() {
            failures.push(format!(
                "{id}: no point comes inside 5.30 m any more; take it out of MEASURED_INSIDE"
            ));
        }
    }
    failures
}

/// Every maker bus homologated in the EU passes the ring, and cites the
/// Implementing Regulation (EU) 2021/535 in a source of its steering; one
/// listed in `MEASURED_INSIDE` passes the outer circle and still comes
/// inside the inner one.
#[test]
fn every_eu_type_approved_bus_in_the_library_passes_the_ring() {
    for id in MEASURED_INSIDE {
        assert!(
            EU_TYPE_APPROVED.contains(&id)
                || GB_TYPE_APPROVED.contains(&id)
                || KR_TYPE_APPROVED.contains(&id)
                || CN_TYPE_APPROVED.contains(&id),
            "{id}: not in EU_TYPE_APPROVED, GB_TYPE_APPROVED, KR_TYPE_APPROVED or CN_TYPE_APPROVED"
        );
    }
    let failures = ring_failures(&EU_TYPE_APPROVED, &["2021/535"]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every maker bus type-approved in Great Britain passes the ring, and
/// cites the Construction and Use Regulations (SI 1986/1078) and the GB
/// version of Regulation (EU) No 1230/2012 in a source of its steering, as
/// for the EU.
#[test]
fn every_gb_type_approved_bus_in_the_library_passes_the_ring() {
    let failures = ring_failures(&GB_TYPE_APPROVED, &["SI 1986/1078", "1230/2012"]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every maker bus type-approved in Korea passes the ring, and cites the
/// Korean rule and its test method in a source of its steering, as for the
/// EU.
#[test]
fn every_korean_type_approved_bus_in_the_library_passes_the_ring() {
    let failures = ring_failures(
        &KR_TYPE_APPROVED,
        &["성능과 기준에 관한 규칙", "성능과 기준 시행세칙"],
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Every maker bus type-approved in China passes the ring, and cites the
/// GB 1589 in a source of its steering, as for the EU.
#[test]
fn every_chinese_type_approved_bus_in_the_library_passes_the_ring() {
    let failures = ring_failures(&CN_TYPE_APPROVED, &["GB 1589"]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn vehicle(id: &str) -> Vehicle {
    builtin()
        .into_iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the library"))
}

/// The ring never moves a dimension: the articulations measured on the
/// makers' drawings stay at their measurement, rounded toward the middle
/// axle, which turns the rear unit more into the turn (the safe side), and
/// Volvo's stays at the 1 860 mm its sheet publishes, on the side of the
/// joint its drawing shows.
#[test]
fn the_measured_articulations_stay_at_their_measurement() {
    for (id, behind_the_middle_axle) in [
        ("ficha-bus-mercedes-benz-ecitaro-g", 1.80),
        ("ficha-bus-irizar-ie-tram-18", 1.88),
        ("ficha-bus-iveco-urbanway-18-gnc", 1.90),
        ("ficha-bus-heuliez-gx-437-elec", 1.95),
        ("ficha-bus-volvo-7900-electric-articulated-18", 1.86),
        ("ficha-bus-menarini-citymood-18", 1.80),
    ] {
        let hitch = vehicle(id).units[0].hitch_from_rear_axle.unwrap();
        assert!(
            (hitch - behind_the_middle_axle).abs() < 1e-9,
            "{id}: the articulation is {hitch} m behind the middle axle, not the measured {behind_the_middle_axle} m"
        );
    }
}

/// A bus within the ring passes; the Yutong E12 turns its corner at
/// 11,98 m.
#[test]
fn a_bus_within_the_ring_passes() {
    assert_eq!(ring_check(&vehicle("yutong-e12")), Ok(()));
}

/// Steered only 30°, the E12 would turn its outer front corner beyond
/// 12,50 m at full lock.
#[test]
fn a_bus_whose_corner_leaves_the_ring_at_full_lock_fails() {
    let mut bus = vehicle("yutong-e12");
    bus.max_steer = 30f64.to_radians();
    let failure = ring_check(&bus).unwrap_err();
    assert!(
        failure.contains("at full lock the outermost front point passes at 14."),
        "{failure}"
    );
}

/// The REDEVU articulated bus, a design envelope, steered 45° keeps its
/// corner within 12,50 m at full lock, but with the corner guided on
/// 12,50 m its rear unit comes inside 5,30 m.
#[test]
fn an_articulated_bus_that_sweeps_inside_the_inner_circle_fails() {
    let mut bus = vehicle("redevu-bus-articulado-clase-c");
    bus.max_steer = 45f64.to_radians();
    let failure = ring_check(&bus).unwrap_err();
    assert!(
        failure.contains("a point passes 4.7") && failure.contains("inner radius of 5.30 m"),
        "{failure}"
    );
}
