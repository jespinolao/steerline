//! Articulación central (`RearSteering::ArticulatedSymmetric`): el modelo de
//! un cuerpo frente a la máquina real, dos bastidores unidos en la
//! articulación, cada uno con su eje sin dirección propia. Las medidas son
//! las de las fichas publicadas (copias sintéticas, no la biblioteca).

use std::f64::consts::{FRAC_PI_2, TAU};

use steerline_engine::kinematics::simulate;
use steerline_engine::path::{sample, Path, Pose, Segment};
use steerline_engine::sweep::{preview, sweep};
use steerline_engine::{Axle, RearSteering, Source, Unit, Variant, Vehicle};

const ORIGIN: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

/// Medidas de una máquina articulada: unión a `a` m del eje delantero y a
/// `b` m del trasero, voladizos, ancho, vía, neumático y articulación máxima.
#[derive(Clone, Copy)]
struct Machine {
    name: &'static str,
    a: f64,
    b: f64,
    foh: f64,
    roh: f64,
    width: f64,
    track: f64,
    tyre: f64,
    articulation: f64,
}

/// Caterpillar 745 (AEXQ3096-03, «Dimensions» y «Turning Circle»): eje
/// delantero a eje medio 4,590 m, eje medio a eje trasero 1,966 m (eje
/// equivalente en el centro del tándem), frente a eje delantero 3,418 m, eje
/// trasero a cola 1,458 m, ancho total 3,801 m, vía 2,687 m, neumáticos
/// 29.5R25 y 45° de articulación. La ficha no acota la unión: 1,45 m detrás
/// del eje delantero es la que reproduce su radio SAE de 8,625 m al centro
/// del neumático exterior (8,624 m).
const CAT_745: Machine = Machine {
    name: "Cat 745",
    a: 1.45,
    b: 4.590 + 0.983 - 1.45,
    foh: 3.418,
    roh: 0.983 + 1.458,
    width: 3.801,
    track: 2.687,
    tyre: 0.75,
    articulation: 45.0,
};

/// Scooptram ST14 (9851 2350 01, «Measurements»): eje delantero a la
/// articulación 1,835 m, articulación a eje trasero 2,020 m, eje delantero al
/// filo del balde 3,585 m, eje trasero a la cola 3,385 m, balde de 2,800 m,
/// 2,640 m sobre neumáticos 26.5x25 y 44° de articulación.
const ST14: Machine = Machine {
    name: "ST14",
    a: 1.835,
    b: 2.020,
    foh: 3.585,
    roh: 3.385,
    width: 2.800,
    track: 2.640 - 0.673,
    tyre: 0.673,
    articulation: 44.0,
};

/// Caterpillar 950 GC (AEXQ2457-02): batalla 3,300 m con la unión a 1,650 m
/// del eje trasero, eje trasero al contrapeso 2,055 m, cucharón de 2,922 m,
/// 2,840 m sobre neumáticos 23.5R25 y radios de 6,164 m y 3,419 m por fuera y
/// por dentro de los neumáticos, que dan 38,4° de articulación.
const CAT_950GC: Machine = Machine {
    name: "Cat 950 GC",
    a: 1.65,
    b: 1.65,
    foh: 2.66,
    roh: 2.055,
    width: 2.922,
    track: 2.840 - 0.61,
    tyre: 0.61,
    articulation: 38.4,
};

impl Machine {
    fn wheelbase(&self) -> f64 {
        self.a + self.b
    }

    /// Radio del centro del eje delantero real a la articulación máxima.
    fn min_front_radius(&self) -> f64 {
        let g = self.articulation.to_radians();
        (self.a * g.cos() + self.b) / g.sin()
    }

    /// El modelo de un cuerpo, con la unión declarada (`joint`) o sin ella
    /// (a media batalla, como lo dibujaba la versión anterior), con el tope
    /// que da el mismo radio mínimo del eje delantero que la máquina real.
    fn model(&self, joint: bool) -> Vehicle {
        let wheelbase = self.wheelbase();
        let behind = if joint { self.b } else { wheelbase / 2.0 };
        let axle = |position| Axle {
            position,
            track: self.track,
            tyre_width: self.tyre,
        };
        let v = Vehicle {
            id: format!("prueba-{}", self.name),
            name: self.name.into(),
            class: "Prueba".into(),
            units: vec![Unit {
                length: self.foh + wheelbase + self.roh,
                width: self.width,
                height: None,
                front_overhang: self.foh,
                rear_overhang: self.roh,
                corner_chamfer: 0.0,
                body: Vec::new(),
                steer_axle: Some(axle(self.foh)),
                rear_axle: axle(self.foh + wheelbase),
                rear_steering: Some(RearSteering::ArticulatedSymmetric {
                    joint: joint.then_some(self.a),
                }),
                hitch_from_rear_axle: None,
                towed_from_hitch: None,
            }],
            max_steer: (behind / self.min_front_radius()).asin(),
            max_articulation: None,
            silhouette: None,
            sources: vec![Source {
                document: "ficha publicada".into(),
                locator: "medidas de prueba".into(),
                variant: Variant::Standard,
                fields: Vec::new(),
                derived: None,
            }],
        };
        assert_eq!(v.validate(), Ok(()), "{}", self.name);
        v
    }
}

/// Postura de la máquina real: centro y rumbo de cada eje.
struct RealPose {
    front: (f64, f64),
    front_heading: f64,
    rear: (f64, f64),
    rear_heading: f64,
}

/// La máquina real a lo largo del recorrido del centro de su eje delantero,
/// que no deriva: el bastidor delantero va en el rumbo del recorrido, la
/// unión queda `a` detrás del eje y el eje trasero la sigue como tractriz a
/// `b`, con el paso exacto de dirección constante de la cinemática, cada
/// 1 cm. Devuelve una postura cada `every` m.
fn real(m: &Machine, path: &Path, every: f64) -> Vec<RealPose> {
    let poses = sample(path, 0.01);
    let keep = (every / 0.01).round().max(1.0) as usize;
    let joint = |p: &Pose| (p.x - m.a * p.heading.cos(), p.y - m.a * p.heading.sin());
    let mut previous = joint(&poses[0]);
    let mut heading = poses[0].heading;
    poses
        .iter()
        .map(|p| {
            let j = joint(p);
            let (dx, dy) = (j.0 - previous.0, j.1 - previous.1);
            let chord = dx.hypot(dy);
            if chord > 0.0 {
                let (s, c) = heading.sin_cos();
                let psi = (c * dy - s * dx).atan2(c * dx + s * dy);
                heading += 2.0 * (chord * psi.sin()).atan2(2.0 * m.b + chord * psi.cos());
            }
            previous = j;
            RealPose {
                front: (p.x, p.y),
                front_heading: p.heading,
                rear: (j.0 - m.b * heading.cos(), j.1 - m.b * heading.sin()),
                rear_heading: heading,
            }
        })
        .enumerate()
        .filter(|(k, _)| k % keep == 0)
        .map(|(_, p)| p)
        .collect()
}

/// Puntos del contorno de un bastidor (cada 10 cm), de `from` a `to` m por
/// delante de su eje, en una postura.
fn frame_points(
    m: &Machine,
    axle: (f64, f64),
    heading: f64,
    (from, to): (f64, f64),
) -> Vec<(f64, f64)> {
    let (s, c) = heading.sin_cos();
    let half = m.width / 2.0;
    let place =
        |ahead: f64, left: f64| (axle.0 + ahead * c - left * s, axle.1 + ahead * s + left * c);
    let along = ((to - from) / 0.1).ceil() as usize;
    let across = (m.width / 0.1).ceil() as usize;
    let mut out = Vec::new();
    for i in 0..=along {
        let x = from + (to - from) * i as f64 / along as f64;
        out.push(place(x, half));
        out.push(place(x, -half));
    }
    for i in 0..=across {
        let y = -half + m.width * i as f64 / across as f64;
        out.push(place(from, y));
        out.push(place(to, y));
    }
    out
}

/// Los contornos de los dos bastidores reales: el delantero del frente a la
/// unión y el trasero de la unión a la cola, cada uno con todo el ancho.
fn real_outline(m: &Machine, p: &RealPose) -> Vec<(f64, f64)> {
    let mut points = frame_points(m, p.front, p.front_heading, (-m.a, m.foh));
    points.extend(frame_points(m, p.rear, p.rear_heading, (-m.roh, m.b)));
    points
}

/// Cuánto queda `p` fuera de la huella `rings` (exteriores antihorarios y
/// huecos horarios): 0 si está dentro.
fn outside(rings: &[Vec<(f64, f64)>], p: (f64, f64)) -> f64 {
    let mut winding = 0;
    let mut nearest = f64::INFINITY;
    for ring in rings {
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            if a.1 <= p.1 {
                if b.1 > p.1 && (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1) > 0.0 {
                    winding += 1;
                }
            } else if b.1 <= p.1 && (b.0 - a.0) * (p.1 - a.1) - (p.0 - a.0) * (b.1 - a.1) < 0.0 {
                winding -= 1;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            nearest = nearest.min((p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy));
        }
    }
    if winding != 0 {
        0.0
    } else {
        nearest
    }
}

/// Recorridos del centro del eje delantero, a la articulación máxima: una
/// vuelta y media, un giro de 90° entre rectas y una S.
fn paths(m: &Machine) -> Vec<(&'static str, Path)> {
    let radius = m.min_front_radius();
    let straight = Segment::Straight {
        length: 2.0 * m.wheelbase(),
    };
    let arc = |sweep| Segment::Arc { radius, sweep };
    vec![
        (
            "vuelta",
            Path {
                start: ORIGIN,
                segments: vec![arc(1.5 * TAU)],
            },
        ),
        (
            "giro de 90°",
            Path {
                start: ORIGIN,
                segments: vec![straight, arc(FRAC_PI_2), straight],
            },
        ),
        (
            "S",
            Path {
                start: ORIGIN,
                segments: vec![straight, arc(FRAC_PI_2), arc(-FRAC_PI_2), straight],
            },
        ),
    ]
}

/// Lo más que la máquina real sale de la huella del modelo en `path`.
fn narrower(m: &Machine, model: &Vehicle, path: &Path) -> f64 {
    let frames = simulate(model, path, 0.02);
    let body = sweep(model, &frames, 5.0).body;
    real(m, path, 0.25)
        .iter()
        .flat_map(|p| real_outline(m, p))
        .map(|p| outside(&body, p))
        .fold(0.0, f64::max)
}

/// En giro estable a la articulación máxima, el radio del centro de cada eje
/// y el de la traza más interior y la más exterior de las ruedas del modelo.
fn steady(model: &Vehicle) -> (f64, f64, f64, f64) {
    let radius = model.min_front_axle_radius();
    let path = Path {
        start: ORIGIN,
        segments: vec![Segment::Arc {
            radius,
            sweep: 3.0 * TAU,
        }],
    };
    let frames = simulate(model, &path, 0.01);
    let last = frames.last().unwrap();
    let unit = last.units[0];
    let centre = (0.0, radius);
    let from = |p: (f64, f64)| (p.0 - centre.0).hypot(p.1 - centre.1);
    let front = from(unit.world_point(model.wheelbase(), 0.0));
    let rear = from(unit.axle);
    let traces = preview(model, std::slice::from_ref(last), 5.0).wheels;
    let radii: Vec<f64> = traces.iter().map(|t| from(t[0])).collect();
    let inner = radii.iter().copied().fold(f64::INFINITY, f64::min);
    let outer = radii.iter().copied().fold(0.0, f64::max);
    (front, rear, inner, outer)
}

#[test]
fn each_axle_turns_on_the_radius_of_the_real_machine() {
    for m in [CAT_745, ST14, CAT_950GC] {
        let model = m.model(true);
        let g = m.articulation.to_radians();
        let real_front = (m.a * g.cos() + m.b) / g.sin();
        let real_rear = (m.a + m.b * g.cos()) / g.sin();
        let edge = (m.track + m.tyre) / 2.0;
        assert!((model.min_front_axle_radius() - real_front).abs() < 1e-9);
        assert!((model.min_rear_axle_radius() - real_rear).abs() < 1e-9);
        let (front, rear, inner, outer) = steady(&model);
        assert!((front - real_front).abs() < 1e-4, "{}: {front}", m.name);
        assert!((rear - real_rear).abs() < 1e-4, "{}: {rear}", m.name);
        // Cada eje gira entero: sus ruedas quedan sobre la recta del eje,
        // que pasa por el centro de giro.
        let real_inner = real_front.min(real_rear) - edge;
        assert!(
            (inner - real_inner).abs() < 1e-4,
            "{}: {inner} / {real_inner}",
            m.name
        );
        assert!(
            (outer - (real_front + edge)).abs() < 1e-4,
            "{}: {outer}",
            m.name
        );
    }
}

#[test]
fn the_drawn_footprint_contains_both_real_frames() {
    let one = |m: Machine, joint: bool, label: &str| {
        let model = m.model(joint);
        let (_, _, inner, _) = steady(&model);
        let edge = (m.track + m.tyre) / 2.0;
        let g = m.articulation.to_radians();
        let real_inner = (m.a + m.b * g.cos()) / g.sin() - edge;
        let worst: Vec<(&str, f64)> = paths(&m)
            .iter()
            .map(|(name, path)| (*name, narrower(&m, &model, path)))
            .collect();
        eprintln!(
            "{} {label}: rueda interior {:.3} m (real {:.3} m); fuera de la huella {:?}",
            m.name, inner, real_inner, worst
        );
        if joint {
            for (name, out) in worst {
                assert!(out < 1e-3, "{} {name}: {out}", m.name);
            }
        }
    };
    // Cada máquina, en su hilo: es la prueba más larga del archivo.
    std::thread::scope(|scope| {
        for m in [CAT_745, ST14, CAT_950GC] {
            for (joint, label) in [(false, "a media batalla"), (true, "con su unión")] {
                scope.spawn(move || one(m, joint, label));
            }
        }
    });
}

/// Avanzando y en marcha atrás, los dos bastidores siguen unidos en la
/// articulación, sin pasar de la articulación máxima, y el que va adelante
/// sigue el recorrido: el eje delantero avanzando y el trasero retrocediendo.
#[test]
fn both_frames_stay_joined_forward_and_in_reverse() {
    use steerline_engine::free::Reverse;
    use steerline_engine::path::Click;
    use steerline_engine::reverse::solve;
    for m in [CAT_745, ST14, CAT_950GC] {
        let model = m.model(true);
        let radius = model.min_front_axle_radius();
        let mut segments = vec![Segment::Arc {
            radius,
            sweep: FRAC_PI_2,
        }];
        let forward = Path {
            start: ORIGIN,
            segments: segments.clone(),
        };
        let frames = simulate(&model, &forward, 0.02);
        let end = steerline_engine::path::end_pose(ORIGIN, &segments);
        let steer = frames.last().unwrap().steer;
        let back = solve(
            &model,
            end,
            steer,
            Click {
                x: end.x + 2.0,
                y: end.y - 2.5 * m.wheelbase(),
            },
            Reverse::Straight,
        );
        let more = match back {
            steerline_engine::path::Solved::Segments(more)
            | steerline_engine::path::Solved::Clamped { segments: more, .. } => more,
            other => panic!("{}: {other:?}", m.name),
        };
        segments.extend(more);
        let path = Path {
            start: ORIGIN,
            segments,
        };
        let frames = simulate(&model, &path, 0.02);
        assert!(frames.iter().any(|f| f.reverse), "{}", m.name);
        let limit = m.articulation.to_radians() + 0.02;
        for f in &frames {
            let [front, rear] = [f.halves[0], f.halves[1]];
            let from_front = front.world_point(-m.a, 0.0);
            let from_rear = rear.world_point(m.b, 0.0);
            let gap = (from_front.0 - from_rear.0).hypot(from_front.1 - from_rear.1);
            assert!(gap < 1e-9, "{} s={}: {gap}", m.name, f.s);
            let bend = (front.heading - rear.heading).sin().asin().abs();
            assert!(bend <= limit, "{} s={}: {bend}", m.name, f.s);
            let model_front = f.units[0].world_point(model.wheelbase(), 0.0);
            let (lead, on_path) = if f.reverse {
                (rear.axle, f.units[0].axle)
            } else {
                (front.axle, model_front)
            };
            let off = (lead.0 - on_path.0).hypot(lead.1 - on_path.1);
            assert!(off < 1e-9, "{} s={}: {off}", m.name, f.s);
        }
        // La huella se dibuja con los dos bastidores.
        let sw = sweep(&model, &frames, 5.0);
        assert!(!sw.body.is_empty(), "{}", m.name);
        assert_eq!(sw.wheels.len(), 4);
    }
}
