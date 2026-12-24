//! The Netherlands' design vehicles against request no. 28 of the repository
//! (2026-12-11), where their dimensions came from: whoever made it copied them
//! from another program's vehicle library, which attributes them to CROW. By
//! the maintainer's decision (2026-12-23) they are drawn and released with that
//! notice until CROW's own figures are read. On 2026-12-24 the author of the
//! request checked the seven that the printed ASVV 2021 holds and gave the
//! page and the figure of each. Five are checked (`CHECKED`): the car and the truck,
//! which SWOV's report R-2014-38 (2014) also reprints from the ASVV 2012, the
//! tractor with semi-trailer, the articulated bus, and the two-axle bus, whose
//! 7,28 m between axles were 5,80 m. The truck keeps the request's width: CROW
//! gives 2,55 m, and its 2,60 m only to refrigerated bodies. The ambulance takes
//! the length, the width and the wheelbase that CROW prints, and the scooter,
//! its turning circle (publication 279, tables 10.1 and 12.2). Every file but
//! the five says that it is not checked in the document its stamp prints, and
//! `every_file_says_it_is_unchecked` keeps it there.
//!
//! The request gives the angle of the steered wheels and no radius: all but
//! the scooter are in `DESIGN_ANGLE` and `NO_RADIUS`, in
//! tests/published_radius.rs.

mod common;

use common::design::{
    assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design, MM,
};
use common::vehicle;
use steerline_engine::library::builtin;
use steerline_engine::RearSteering;

/// Each vehicle as the request gives it, but for what CROW corrects (above):
/// `row`, its name there; the overall length; the width of each unit,
/// which on the trailers of the cars is that
/// of their wheels; the heights, which the request does not give and each
/// file explains; the drawn axles, from the front, with the axles of a group,
/// whose spacing it does not give either, at the distances each file assumes;
/// and the king pins and couplings.
const DESIGNS: [Design; 17] = [
    Design {
        id: "nl-crow-scooter-movilidad",
        row: "Scootmobiel",
        length: 1.32,
        widths: &[0.72],
        heights: &[1.30],
        axles: &[0.15, 1.07],
        hitches: &[],
    },
    Design {
        id: "nl-crow-automovil",
        row: "Personenauto",
        length: 4.88,
        widths: &[1.83],
        heights: &[1.73],
        axles: &[0.90, 3.67],
        hitches: &[],
    },
    Design {
        id: "nl-crow-ambulancia",
        row: "Ambulance",
        length: 6.27,
        widths: &[2.24],
        heights: &[2.96],
        axles: &[1.10, 4.57],
        hitches: &[],
    },
    Design {
        id: "nl-crow-casa-rodante",
        row: "Camper",
        length: 10.00,
        widths: &[2.50],
        heights: &[3.30],
        axles: &[1.60, 6.00],
        hitches: &[],
    },
    Design {
        id: "nl-crow-camion",
        row: "Vrachtauto",
        length: 12.00,
        widths: &[2.60],
        heights: &[4.00],
        axles: &[1.60, 7.45, 8.65],
        hitches: &[],
    },
    Design {
        id: "nl-crow-cosechadora",
        row: "Landbouwvoertuig 2",
        length: 12.00,
        widths: &[3.00],
        heights: &[3.99],
        axles: &[3.20, 8.39],
        hitches: &[],
    },
    Design {
        id: "nl-crow-camion-rescate",
        row: "Bergingsvoertuig",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.00],
        axles: &[1.60, 7.45, 8.65],
        hitches: &[],
    },
    Design {
        id: "nl-crow-bomberos",
        row: "Brandweerauto",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.00],
        axles: &[2.10, 8.60],
        hitches: &[],
    },
    Design {
        id: "nl-crow-bus-2-ejes",
        row: "Autobus 1",
        length: 12.02,
        widths: &[2.55],
        heights: &[3.60],
        axles: &[2.72, 8.52],
        hitches: &[],
    },
    Design {
        id: "nl-crow-bus-3-ejes",
        row: "Autobus 2",
        length: 15.00,
        widths: &[2.55],
        heights: &[3.40],
        axles: &[2.72, 9.58, 10.88],
        hitches: &[],
    },
    Design {
        id: "nl-crow-automovil-caballos",
        row: "Personenauto + Paardentrailer",
        length: 8.38,
        widths: &[1.83, 2.20],
        heights: &[1.73, 2.96],
        axles: &[0.90, 3.67, 6.92, 7.64],
        hitches: &[4.88],
    },
    Design {
        id: "nl-crow-automovil-remolque",
        row: "Personenauto + Aanhanger",
        length: 10.88,
        widths: &[1.83, 2.20],
        heights: &[1.73, 2.80],
        axles: &[0.90, 3.67, 8.92, 9.64],
        hitches: &[4.88],
    },
    Design {
        id: "nl-crow-automovil-bote",
        row: "Personenauto + Boottrailer",
        length: 12.88,
        widths: &[1.83, 2.55],
        heights: &[1.73, 2.09],
        axles: &[0.90, 3.67, 10.78],
        hitches: &[4.88],
    },
    Design {
        id: "nl-crow-semirremolque",
        row: "Trekker Oplegger",
        length: 16.50,
        widths: &[2.60, 2.60],
        heights: &[4.00, 4.00],
        axles: &[1.55, 5.30, 6.60, 10.62, 11.93, 13.24],
        hitches: &[4.90],
    },
    Design {
        id: "nl-crow-tractor-agricola",
        row: "Landbouwvoertuig 1",
        length: 18.00,
        widths: &[3.00, 3.00],
        heights: &[3.61, 4.00],
        axles: &[1.25, 5.00, 11.25, 12.75, 14.25],
        hitches: &[6.00],
    },
    Design {
        id: "nl-crow-bus-articulado",
        row: "Gelede Bus",
        length: 18.75,
        widths: &[2.55, 2.55],
        heights: &[3.60, 3.60],
        axles: &[2.72, 8.52, 16.32],
        hitches: &[10.32],
    },
    Design {
        id: "nl-crow-camion-remolque",
        row: "Vrachtauto + Aanhanger",
        length: 19.25,
        widths: &[2.60, 2.60, 2.60],
        heights: &[4.00, 1.25, 4.00],
        axles: &[1.60, 6.53, 7.83, 12.90, 17.09],
        hitches: &[10.20, 12.90],
    },
];

/// The outer width of the wheels of each axle, front to rear, as the request
/// gives it («Track»).
const TRACKS: [(&str, &[f64]); 17] = [
    ("nl-crow-scooter-movilidad", &[0.72, 0.72]),
    ("nl-crow-automovil", &[1.74, 1.74]),
    ("nl-crow-ambulancia", &[1.80, 1.80]),
    ("nl-crow-casa-rodante", &[2.00, 2.00]),
    ("nl-crow-camion", &[2.41, 2.41]),
    ("nl-crow-cosechadora", &[3.00, 3.00]),
    ("nl-crow-camion-rescate", &[2.41, 2.41]),
    ("nl-crow-bomberos", &[2.41, 2.41]),
    ("nl-crow-bus-2-ejes", &[2.29, 2.29]),
    ("nl-crow-bus-3-ejes", &[2.29, 2.29]),
    ("nl-crow-automovil-caballos", &[1.74, 1.74, 2.20]),
    ("nl-crow-automovil-remolque", &[1.74, 1.74, 2.20]),
    ("nl-crow-automovil-bote", &[1.74, 1.74, 2.55]),
    ("nl-crow-semirremolque", &[2.43, 2.43, 2.43]),
    ("nl-crow-tractor-agricola", &[2.00, 3.00, 2.00]),
    ("nl-crow-bus-articulado", &[2.29, 2.29, 2.29]),
    ("nl-crow-camion-remolque", &[2.55, 2.55, 2.55, 2.55]),
];

/// Where the front of a vehicle turns at the angle of its file.
enum At {
    /// The outer front corner of the body.
    Corner,
    /// The outer face of the outer front tyre.
    Tyre,
}

/// The circles, in metres of radius, on which the angle of each file puts the
/// front of twelve vehicles. The request gives none of them: they are why its
/// angle is read at the centre of the front axle and its track between outer
/// faces. CROW prints 13,30 m («draaicirkel») for its truck and its fire truck
/// (*Karakteristieken van voertuigen en mensen*, publication 279, tables 9.1
/// and 10.2), which on the truck are an outer radius of 12,50 m and the 0,80 m
/// that the body swings out: with the front corner itself on 13,30 m, the
/// model turns wider (safe side). The car's 11,58 m (SWOV's report R-2014-38, 2014,
/// tables 3.5 and 3.9) and the scooter's 3,00 m (publication 279, table 12.2)
/// are diameters.
const CIRCLES: [(&str, At, f64); 12] = [
    ("nl-crow-scooter-movilidad", At::Tyre, 1.50),
    ("nl-crow-automovil", At::Tyre, 5.79),
    ("nl-crow-ambulancia", At::Tyre, 5.79),
    ("nl-crow-bus-2-ejes", At::Tyre, 11.00),
    ("nl-crow-bus-3-ejes", At::Tyre, 11.00),
    ("nl-crow-bus-articulado", At::Tyre, 11.00),
    ("nl-crow-camion", At::Corner, 13.30),
    ("nl-crow-camion-rescate", At::Corner, 13.30),
    ("nl-crow-bomberos", At::Corner, 13.30),
    ("nl-crow-semirremolque", At::Corner, 13.30),
    ("nl-crow-tractor-agricola", At::Corner, 13.30),
    ("nl-crow-camion-remolque", At::Corner, 13.30),
];

#[test]
fn each_vehicle_keeps_its_dimensions() {
    assert_keeps_its_table(&DESIGNS, " (CROW)");
    assert_side_view_axles(&DESIGNS);
    assert_couplings(&DESIGNS);
}

#[test]
fn every_dutch_vehicle_is_in_the_table() {
    let mut library: Vec<String> = builtin()
        .into_iter()
        .map(|v| v.id)
        .filter(|id| id.starts_with("nl-"))
        .collect();
    let mut table: Vec<&str> = DESIGNS.iter().map(|d| d.id).collect();
    library.sort();
    table.sort_unstable();
    assert_eq!(library, table);
}

/// The vehicles checked against CROW's figures, whose first source says where:
/// SWOV's report R-2014-38 (tables 3.5, 3.7, 3.9 and 3.12), which reprints those
/// of the ASVV 2012, or the printed ASVV 2021, as the author of the request read
/// it.
const CHECKED: [&str; 5] = [
    "nl-crow-automovil",
    "nl-crow-camion",
    "nl-crow-semirremolque",
    "nl-crow-bus-2-ejes",
    "nl-crow-bus-articulado",
];

/// What the ASVV does not give, by the author of the request: no source may
/// attribute it to the book.
const UNREAD: [&str; 4] = ["max_steer", "max_articulation", "track", "tyre_width"];

/// The stamp prints the document of the first source: whoever draws any of
/// these vehicles but those five reads there that its dimensions are not
/// checked. To be changed only with CROW's figures at hand, vehicle by vehicle.
/// A source that quotes a page of CROW's own says which, and one read by the
/// author of the request says so.
#[test]
fn every_file_says_it_is_unchecked() {
    for d in &DESIGNS {
        for (i, s) in vehicle(d.id).sources.iter().enumerate() {
            let unchecked = s.document.ends_with("medidas sin cotejar con la norma")
                && s.locator.starts_with("pedido n.º 28");
            let swov = s.document.starts_with("SWOV (Países Bajos) · ");
            let asvv = s.document.starts_with("CROW (Países Bajos) · ASVV 2021")
                && s.locator.starts_with("figura 5.2/")
                && s.locator.contains(", p. 1")
                && s.locator.contains("por el autor del pedido n.º 28")
                && !s.fields.iter().any(|f| UNREAD.contains(&f.as_str()));
            let crow = s
                .document
                .starts_with("CROW (Países Bajos) · Karakteristieken")
                && s.locator.starts_with("tabla 1")
                && (s.document.contains("página abierta en línea")
                    || s.locator.contains("según el autor del pedido n.º 28"));
            let fits = if CHECKED.contains(&d.id) {
                swov || asvv || (i > 0 && unchecked)
            } else {
                unchecked || (i > 0 && crow)
            };
            assert!(fits, "{}: {} · {}", d.id, s.document, s.locator);
        }
    }
}

#[test]
fn the_tracks_run_between_the_outer_faces_of_the_tyres() {
    for (id, tracks) in TRACKS {
        let v = vehicle(id);
        let drawn: Vec<f64> = v
            .units
            .iter()
            .flat_map(|u| u.steer_axle.iter().chain([&u.rear_axle]))
            .map(|a| a.track + a.tyre_width)
            .collect();
        assert_eq!(drawn.len(), tracks.len(), "{id}: {drawn:?}");
        for (track, expected) in drawn.iter().zip(tracks) {
            assert!((track - expected).abs() < MM, "{id}: {drawn:?}");
        }
    }
}

#[test]
fn the_front_of_each_vehicle_turns_on_a_known_circle() {
    for (id, at, radius) in CIRCLES {
        let v = vehicle(id);
        let lead = &v.units[0];
        let axle = lead.steer_axle.as_ref().unwrap();
        let wheelbase = lead.rear_axle.position - axle.position;
        let (ahead, aside) = match at {
            At::Corner => (lead.front_overhang, lead.width / 2.0),
            At::Tyre => (0.0, (axle.track + axle.tyre_width) / 2.0),
        };
        let turned = (wheelbase / v.max_steer.tan() + aside).hypot(wheelbase + ahead);
        assert!((turned - radius).abs() < 0.025, "{id}: {turned:.3} m");
    }
}

/// The combine harvester steers with its rear wheels, and the box, the boat
/// or the horses of a car's trailer ride between its wheels.
#[test]
fn the_combine_steers_at_the_rear_and_the_car_trailers_are_stepped() {
    assert_eq!(
        vehicle("nl-crow-cosechadora").units[0].rear_steering,
        Some(RearSteering::RearOnly)
    );
    for (id, body, wheels) in [
        ("nl-crow-automovil-caballos", 1.80, 2.20),
        ("nl-crow-automovil-remolque", 1.80, 2.20),
        ("nl-crow-automovil-bote", 2.40, 2.55),
    ] {
        let widths: Vec<f64> = vehicle(id).units[1].body.iter().map(|b| b.width).collect();
        assert_eq!(widths, [body, wheels, body], "{id}");
    }
}
