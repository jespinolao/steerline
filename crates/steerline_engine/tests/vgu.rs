//! Sweden's design vehicles (typfordon) against the basic values of
//! Trafikverket's rules for the design of roads and streets (VGU, Vägars och
//! gators utformning: Krav, Grundvärden, 2024:148, version 2.0, 2026): the
//! dimensions of its section 3.2.1 and of Figures 3.6 to 3.23, the axles and
//! couplings those figures draw, and the swept width («körvidd») printed
//! beside each turning radius («vändradie»). The radius itself, and the angle
//! of the front wheels the rules compute it with, are checked in
//! tests/published_radius.rs.

mod common;

use common::design::{assert_couplings, assert_keeps_its_table, assert_side_view_axles, Design};
use common::{steady_radii, steady_rear_axles, vehicle};

/// Each vehicle as the rules give it: `row`, its name in section 3.2.1 (PDF
/// pp. 17 to 30); the overall length; the width of each unit (on the plough,
/// that of its folded blade, along the whole vehicle); the heights printed,
/// but for those of the minibus and of the trailers of the farm tractor and
/// the low loader, read on their figures, and the 1,25 m of the drawbar
/// units, as on the library's other dollies; the drawn axles from the front
/// (1,30 m apart in the groups the figures do not space, and the eighth of
/// the 34,50 m train's eleven axles 1,74 m behind the seventh, 4 cm ahead of
/// its place in the figure), and the king pins and couplings from the front.
const DESIGNS: [Design; 18] = [
    Design {
        id: "se-vgu-automovil",
        row: "Personbil P",
        length: 4.90,
        widths: &[1.9],
        heights: &[1.7],
        axles: &[1.0, 3.8],
        hitches: &[],
    },
    Design {
        id: "se-vgu-automovil-casa-rodante",
        row: "Personbil med husvagn Ph",
        length: 13.30,
        widths: &[1.9, 2.5],
        heights: &[1.7, 2.7],
        axles: &[0.8, 3.7, 9.4, 10.1],
        hitches: &[4.9],
    },
    Design {
        id: "se-vgu-minibus",
        row: "Minibuss Lbm",
        length: 7.00,
        widths: &[2.2],
        heights: &[2.86],
        axles: &[1.4, 5.2],
        hitches: &[],
    },
    Design {
        id: "se-vgu-camion-cisterna",
        row: "Oljebil, sopbil Los",
        length: 9.40,
        widths: &[2.55],
        heights: &[3.4],
        axles: &[1.4, 6.1, 7.4],
        hitches: &[],
    },
    Design {
        id: "se-vgu-camion-pesado",
        row: "Tunga lastbilar och normalbussar Lbn",
        length: 12.00,
        widths: &[2.55],
        heights: &[4.5],
        axles: &[2.6, 8.6],
        hitches: &[],
    },
    Design {
        id: "se-vgu-bus-urbano",
        row: "Tunga lastbilar och normalbussar Lbn",
        length: 12.00,
        widths: &[2.55],
        heights: &[3.2],
        axles: &[2.6, 8.6],
        hitches: &[],
    },
    Design {
        id: "se-vgu-bus-largo",
        row: "Förlängd normalbuss Bf",
        length: 13.00,
        widths: &[2.55],
        heights: &[3.2],
        axles: &[2.8, 9.3],
        hitches: &[],
    },
    Design {
        id: "se-vgu-bus-3-ejes",
        row: "Boggibuss Bb",
        length: 15.00,
        widths: &[2.55],
        heights: &[3.9],
        axles: &[2.6, 9.5, 10.8],
        hitches: &[],
    },
    Design {
        id: "se-vgu-bus-3-ejes-direccional",
        row: "Boggibuss Bbsa",
        length: 15.00,
        widths: &[2.55],
        heights: &[3.9],
        axles: &[2.6, 9.5, 10.8],
        hitches: &[],
    },
    Design {
        id: "se-vgu-bus-articulado",
        row: "Ledbuss Bl",
        length: 18.00,
        widths: &[2.55, 2.55],
        heights: &[3.2, 3.2],
        axles: &[2.8, 7.9, 15.1],
        hitches: &[10.1],
    },
    Design {
        id: "se-vgu-semirremolque",
        row: "Lastbil med påhängsvagn eller släpvagn Lps",
        length: 16.00,
        widths: &[2.6, 2.6],
        heights: &[4.5, 4.5],
        axles: &[1.4, 4.2, 5.5, 13.74, 15.04],
        hitches: &[4.64],
    },
    Design {
        id: "se-vgu-camion-forestal",
        row: "Skogsbil Ls",
        length: 24.00,
        widths: &[2.55, 2.55, 2.55],
        heights: &[4.5, 1.25, 4.5],
        axles: &[1.4, 6.3, 7.6, 11.95, 13.25, 21.25, 22.55],
        hitches: &[9.6, 12.6],
    },
    Design {
        id: "se-vgu-tractor-agricola",
        row: "Traktor med släp Ts",
        length: 13.30,
        widths: &[2.85, 2.85],
        heights: &[3.25, 2.95],
        axles: &[1.7, 4.7, 10.0, 11.5],
        hitches: &[5.3],
    },
    Design {
        id: "se-vgu-tren-modular-25",
        row: "Lastbil med släpvagn av modultyp Lmod",
        length: 25.25,
        widths: &[2.6, 2.6, 2.6],
        heights: &[4.5, 1.25, 4.5],
        axles: &[1.4, 6.55, 7.85, 12.6, 13.9, 20.4, 21.7],
        hitches: &[9.89, 13.25],
    },
    Design {
        id: "se-vgu-tren-modular-34",
        row: "Lastbil med släpvagn av modultyp Lmodf, förlängd",
        length: 34.50,
        widths: &[2.6, 2.6, 2.6, 2.6],
        heights: &[4.5, 1.25, 4.5, 4.5],
        axles: &[
            1.4, 6.6, 8.0, 13.15, 14.45, 19.7, 21.0, 22.74, 28.8, 30.1, 31.4,
        ],
        hitches: &[10.3, 13.8, 22.4],
    },
    Design {
        id: "se-vgu-cama-baja",
        row: "Specialfordon Lspec",
        length: 19.00,
        widths: &[2.6, 2.6],
        heights: &[4.5, 2.86],
        axles: &[1.4, 4.2, 5.5, 14.5, 15.8333, 17.1667, 18.5],
        hitches: &[4.64],
    },
    Design {
        id: "se-vgu-bomberos-escala",
        row: "Utryckningsfordon Lu",
        length: 14.30,
        widths: &[2.55],
        heights: &[3.6],
        axles: &[3.6, 10.5],
        hitches: &[],
    },
    Design {
        id: "se-vgu-quitanieves",
        row: "Driftfordon Ldrift",
        length: 10.95,
        widths: &[3.7],
        heights: &[3.4],
        axles: &[2.85, 8.05, 9.45],
        hitches: &[],
    },
];

/// Each name ends with «(VGU)», each class is its name in the rules, and each
/// vehicle keeps the rules' length, widths and heights.
#[test]
fn the_design_vehicles_keep_the_rules_figures() {
    assert_keeps_its_table(&DESIGNS, " (VGU)");
}

/// The side views draw the axles where the figures put them.
#[test]
fn the_side_views_draw_the_axles_of_the_figures() {
    assert_side_view_axles(&DESIGNS);
}

/// Each towed unit hangs where its figure puts its king pin or coupling.
#[test]
fn the_couplings_are_where_the_figures_put_them() {
    assert_couplings(&DESIGNS);
}

/// The rules print the swept widths rounded up to the half metre, the car's
/// and the ladder truck's to the decimetre: how much narrower, in metres, a
/// model may sweep.
const HALF_METRE: f64 = 0.5;
const DECIMETRE: f64 = 0.1;

/// The rigid vehicles (vehicle, «vändradie», «körvidd» and the rounding of
/// that width), in metres, as each figure prints them. The plough's counts
/// the 3,7 m of its folded blade along the whole vehicle: 7,46 m, which the
/// 2,6 m of the truck behind it would leave in 6,91 m.
const RIGID: [(&str, f64, f64, f64); 10] = [
    ("se-vgu-automovil", 5.6, 3.4, DECIMETRE),
    ("se-vgu-minibus", 7.5, 4.5, HALF_METRE),
    ("se-vgu-camion-cisterna", 10.0, 5.5, HALF_METRE),
    ("se-vgu-camion-pesado", 12.0, 6.5, HALF_METRE),
    ("se-vgu-bus-urbano", 12.0, 6.5, HALF_METRE),
    ("se-vgu-bus-largo", 12.5, 7.0, HALF_METRE),
    ("se-vgu-bus-3-ejes", 14.0, 7.0, HALF_METRE),
    ("se-vgu-bus-3-ejes-direccional", 13.0, 7.0, HALF_METRE),
    ("se-vgu-bomberos-escala", 13.0, 5.9, DECIMETRE),
    ("se-vgu-quitanieves", 12.0, 7.5, HALF_METRE),
];

/// The one that sweeps less than printed by more than the rounding, and by
/// how much, in metres: `the_tanker_prints_the_width_of_another_angle` says
/// why.
const NARROWER: (&str, f64) = ("se-vgu-camion-cisterna", 0.55);

/// At full lock, in a steady turn, each rigid vehicle sweeps the printed
/// width, from its outer front corner to its inner side, but for the
/// rounding: never a wider one.
#[test]
fn each_rigid_vehicle_sweeps_the_printed_width() {
    let mut failures = Vec::new();
    for (id, radius, width, rounding) in RIGID {
        let v = vehicle(id);
        let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
        // The ladder passes outside the corner of the body, the one that
        // runs on the printed radius (tests/published_radius.rs).
        let outer = if id == "se-vgu-bomberos-escala" {
            radius
        } else {
            outer
        };
        let swept = outer - inner;
        println!("{id}: outer {outer:.3} m, swept width {swept:.3} m against {width} m");
        let narrower = width - swept;
        let kept = if id == NARROWER.0 {
            (narrower - NARROWER.1).abs() < 0.005
        } else {
            (0.0..=rounding).contains(&narrower)
        };
        if !kept {
            failures.push(format!("{id}: sweeps {swept:.3} m; printed, {width} m"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The tanker's printed width is that of the rules' own 42,5°, 5,15 m,
/// rounded up to the half metre; but at that angle its corner would pass on
/// 9,44 m, inside the printed radius of 10,0 m, which governs.
#[test]
fn the_tanker_prints_the_width_of_another_angle() {
    let mut tanker = vehicle("se-vgu-camion-cisterna");
    tanker.max_steer = 42.5f64.to_radians();
    let (outer, inner) = steady_radii(&tanker, tanker.min_front_axle_radius());
    assert!((outer - 9.44).abs() < 0.005, "{outer:.4}");
    assert!((outer - inner - 5.15).abs() < 0.005, "{:.4}", outer - inner);
}

/// The articulated vehicles whose printed radius is that of a turn with the
/// inner side of the whole combination on `RMIN` (vehicle, «vändradie»,
/// «körvidd», and the radius of the model's farthest corner in that turn, as
/// its file says), in metres.
const ARTICULATED: [(&str, f64, f64, f64); 7] = [
    ("se-vgu-automovil-casa-rodante", 13.5, 3.5, 13.65),
    ("se-vgu-semirremolque", 17.0, 7.0, 16.96),
    ("se-vgu-camion-forestal", 17.0, 7.0, 17.26),
    ("se-vgu-tractor-agricola", 15.0, 5.0, 14.83),
    ("se-vgu-tren-modular-25", 17.0, 7.0, 16.68),
    ("se-vgu-tren-modular-34", 18.5, 8.5, 18.28),
    ("se-vgu-cama-baja", 18.5, 8.5, 18.32),
];

/// The smallest inner radius the rules allow an articulated vehicle in
/// normal driving, in metres: «inre minimiradie (Rmin) 10,0 m» (PDF p. 16).
const RMIN: f64 = 10.0;

/// In a steady turn with its inner side on `RMIN`, each articulated vehicle
/// passes with its farthest corner on the printed radius, but for the
/// rounding, and so sweeps the printed width. The 33° it steers leave room
/// for that turn.
#[test]
fn each_articulated_vehicle_turns_on_the_printed_radius() {
    let mut failures = Vec::new();
    for (id, radius, width, corner) in ARTICULATED {
        assert!((radius - width - RMIN).abs() < 1e-9, "{id}");
        let v = vehicle(id);
        // The innermost side of all the units, with the first one's rear axle
        // on `rear`; 0 on a circle they cannot hold.
        let side = |rear: f64| {
            steady_rear_axles(&v, rear).map_or(0.0, |axles| {
                axles
                    .iter()
                    .zip(&v.units)
                    .map(|(r, unit)| r - unit.width / 2.0)
                    .fold(f64::INFINITY, f64::min)
            })
        };
        // That side moves out as the turn opens.
        let (mut low, mut high) = (0.0, 5.0 * RMIN);
        for _ in 0..200 {
            let mid = (low + high) / 2.0;
            if side(mid) < RMIN {
                low = mid;
            } else {
                high = mid;
            }
        }
        let front = high.hypot(v.wheelbase());
        let (outer, inner) = steady_radii(&v, front);
        println!(
            "{id}: front axle on {front:.3} m, inner {inner:.4} m, outer {outer:.4} m against {radius} m"
        );
        if front <= v.min_front_axle_radius() {
            failures.push(format!("{id}: its 33° leave no room for that turn"));
        }
        if (inner - RMIN).abs() > 0.002 {
            failures.push(format!("{id}: inner side on {inner:.4} m, not {RMIN} m"));
        }
        if (outer - corner).abs() > 0.005 || (outer - radius).abs() > HALF_METRE {
            failures.push(format!(
                "{id}: farthest corner on {outer:.4} m; {corner} m in its file, {radius} m printed"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// The 33° of the articulated vehicles are those of a turn as short as an
/// intersection's: only the bus and the 25,25 m train can hold them round a
/// circle. In a longer turn, the last units of the others would close in to
/// the centre.
#[test]
fn only_the_bus_and_the_shorter_train_hold_the_circle_of_their_33_degrees() {
    let holding: Vec<&str> = DESIGNS
        .iter()
        .filter(|d| {
            let v = vehicle(d.id);
            v.units.len() > 1 && steady_rear_axles(&v, v.min_rear_axle_radius()).is_some()
        })
        .map(|d| d.id)
        .collect();
    assert_eq!(holding, ["se-vgu-bus-articulado", "se-vgu-tren-modular-25"]);
}

/// The articulated bus turns at its 33° on the radius and the width it
/// prints, 12,0 and 7 m: 12,07 and 6,90 m.
#[test]
fn the_articulated_bus_sweeps_the_printed_width_at_full_lock() {
    let v = vehicle("se-vgu-bus-articulado");
    let (outer, inner) = steady_radii(&v, v.min_front_axle_radius());
    assert!((outer - 12.07).abs() < 0.005, "{outer:.4}");
    assert!((outer - inner - 6.90).abs() < 0.005, "{:.4}", outer - inner);
}
