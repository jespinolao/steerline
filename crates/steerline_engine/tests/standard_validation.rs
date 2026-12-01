//! Validation against the turning radii published for the AASHTO design
//! vehicles P, SU-30 and CITY-BUS (data and sources in
//! `data/standard_validation.toml`).

use std::f64::consts::PI;

use serde::Deserialize;
use steerline_engine::kinematics::simulate;
use steerline_engine::path::{Path, Pose, Segment};
use steerline_engine::sweep::{sweep, unit_outline};
use steerline_engine::{Axle, Source, Unit, Variant, Vehicle};

const FT: f64 = 0.3048;
const TOLERANCE: f64 = 0.15;
/// Tyre width of the validation convention (see each row's `derived`).
const TYRE_WIDTH: f64 = 0.20;

#[derive(Deserialize)]
struct File {
    vehicle: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    width_ft: f64,
    front_overhang_ft: f64,
    rear_overhang_ft: f64,
    wheelbase_ft: f64,
    min_design_radius_ft: f64,
    ctr_ft: f64,
    min_inside_radius_ft: f64,
    dimensions_source: String,
    radii_source: String,
    derived: String,
}

impl Row {
    fn vehicle(&self) -> Vehicle {
        let width = self.width_ft * FT;
        let front = self.front_overhang_ft * FT;
        let wheelbase = self.wheelbase_ft * FT;
        let rear = self.rear_overhang_ft * FT;
        // The outer tyre edge sits at the body side: track + tyre = width.
        let axle = |position| Axle {
            position,
            track: width - TYRE_WIDTH,
            tyre_width: TYRE_WIDTH,
        };
        let v = Vehicle {
            id: self.id.clone(),
            name: self.id.clone(),
            class: "design vehicle".into(),
            units: vec![Unit {
                length: front + wheelbase + rear,
                width,
                front_overhang: front,
                rear_overhang: rear,
                height: None,
                corner_chamfer: 0.0,
                body: Vec::new(),
                steer_axle: Some(axle(front)),
                rear_axle: axle(front + wheelbase),
                hitch_from_rear_axle: None,
                towed_from_hitch: None,
                rear_steering: None,
            }],
            // Steering that makes the front-axle centre turn exactly at the CTR.
            max_steer: (wheelbase / (self.ctr_ft * FT)).asin(),
            max_articulation: None,
            silhouette: None,
            sources: vec![Source {
                document: format!("{}; {}", self.dimensions_source, self.radii_source),
                locator: "tests/data/standard_validation.toml".into(),
                variant: Variant::Standard,
                fields: vec!["track".into(), "tyre_width".into()],
                derived: Some(self.derived.clone()),
            }],
        };
        assert_eq!(v.validate(), Ok(()), "{}", self.id);
        v
    }
}

fn rows() -> Vec<Row> {
    let text = include_str!("data/standard_validation.toml");
    let file: File = toml::from_str(text).expect("standard_validation.toml parses");
    assert_eq!(file.vehicle.len(), 3);
    file.vehicle
}

#[test]
fn standard_vehicles_reproduce_published_radii() {
    for row in rows() {
        let v = row.vehicle();
        let ctr = row.ctr_ft * FT;
        assert!(
            (v.min_front_axle_radius() - ctr).abs() < 1e-9,
            "{}: model minimum radius is the CTR",
            row.id
        );
        // Two and a half turns to the left on the CTR circle, whose centre is
        // (0, ctr); the front-axle centre follows it, as the source defines CTR.
        let path = Path {
            start: Pose {
                x: 0.0,
                y: 0.0,
                heading: 0.0,
            },
            segments: vec![Segment::Arc {
                radius: ctr,
                sweep: 5.0 * PI,
            }],
        };
        let frames = simulate(&v, &path, 0.01);
        assert!(!frames.is_empty(), "{}", row.id);
        let sw = sweep(&v, &frames, 5.0);
        let from_centre = |p: &(f64, f64)| p.0.hypot(p.1 - ctr);

        // Steady state: after one full turn the rear axle has settled.
        let from = frames
            .iter()
            .position(|f| f.s > 2.0 * PI * ctr)
            .expect("path long enough");

        // Wheel traces: 0 front left, 1 front right, 2 rear left (inner in a
        // left turn), 3 rear right; all at the outer tyre edge.
        let inside = sw.wheels[2][from..]
            .iter()
            .map(from_centre)
            .fold(f64::MAX, f64::min);
        let published_inside = row.min_inside_radius_ft * FT;
        assert!(
            (inside - published_inside).abs() <= TOLERANCE,
            "{}: inner rear wheel {inside:.3} m vs published minimum inside radius {published_inside:.3} m",
            row.id
        );

        // The published minimum design turning radius is, per AASHTO 2018
        // (p. 2-58), the outer front wheel path; the sources give it as roughly
        // CTR + half the front width. The outer front body corner always lies
        // beyond that wheel, so it must be at or above the published figure.
        // (The wheel trace itself is not asserted: the front axle is not on
        // the radius line, so its true radius, hypot(WB, rear-axle radius +
        // width/2), sits up to 0.16 m under CTR + width/2 for the bus.)
        let published_design = row.min_design_radius_ft * FT;
        // Outer front body corner, from the exact outlines of the settled frames
        // (the swept body also holds the run-in from the straight start).
        let outer_corner = frames[from..]
            .iter()
            .flat_map(|f| unit_outline(&v.units[0], &f.units[0]))
            .map(|p| from_centre(&p))
            .fold(0.0, f64::max);
        assert!(
            outer_corner >= published_design - TOLERANCE,
            "{}: outer front body corner {outer_corner:.3} m below published {published_design:.3} m",
            row.id
        );
        // Geometry: the corner is (wheelbase + front overhang) ahead of the rear
        // axle and half a width outside its circle of radius sqrt(CTR^2 - WB^2).
        let wheelbase = row.wheelbase_ft * FT;
        let rear_axle_radius = (ctr * ctr - wheelbase * wheelbase).sqrt();
        let expected_corner = (wheelbase + row.front_overhang_ft * FT)
            .hypot(rear_axle_radius + row.width_ft * FT / 2.0);
        assert!(
            (outer_corner - expected_corner).abs() < 0.02,
            "{}: outer corner {outer_corner:.3} m vs geometry {expected_corner:.3} m",
            row.id
        );
    }
}
