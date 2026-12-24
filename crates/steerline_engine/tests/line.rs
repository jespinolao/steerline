//! Una línea del dibujo que el vehículo recorre de punta a punta
//! (`line::solve`).

use std::f64::consts::{FRAC_PI_2, FRAC_PI_8, PI};

use steerline_engine::library::builtin;
use steerline_engine::line::{short_of_a_turn, solve, trimmed, LOST};
use steerline_engine::path::{end_pose, length, Click, Pose, Segment, Solved};
use steerline_engine::pursuit::Settings;
use steerline_engine::Vehicle;

const BUS: &str = "mercedes-benz-o500u";
const START: Pose = Pose {
    x: 0.0,
    y: 0.0,
    heading: 0.0,
};

fn vehicle(id: &str) -> Vehicle {
    builtin().into_iter().find(|v| v.id == id).unwrap()
}

/// Dibuja una línea desde el origen, hacia +X.
struct Pen {
    points: Vec<Click>,
    heading: f64,
}

impl Pen {
    fn straight(length: f64) -> Pen {
        Pen {
            points: vec![Click { x: 0.0, y: 0.0 }],
            heading: 0.0,
        }
        .ahead(length)
    }

    /// La línea de estos vértices; el primero, en el origen.
    fn through(vertices: &[(f64, f64)]) -> Pen {
        Pen {
            points: vertices.iter().map(|&(x, y)| Click { x, y }).collect(),
            heading: 0.0,
        }
    }

    fn ahead(mut self, length: f64) -> Pen {
        let last = self.points[self.points.len() - 1];
        let (sin, cos) = self.heading.sin_cos();
        self.points.push(Click {
            x: last.x + length * cos,
            y: last.y + length * sin,
        });
        self
    }

    /// Una esquina viva (grados, > 0 a la izquierda).
    fn corner(mut self, degrees: f64) -> Pen {
        self.heading += degrees.to_radians();
        self
    }

    /// Una curva de `radius`, con un punto por centímetro.
    fn curve(mut self, radius: f64, degrees: f64) -> Pen {
        let sweep = degrees.to_radians();
        let n = (radius * sweep.abs() / 0.01).ceil();
        let (turn, chord) = (sweep / n, 2.0 * radius * (sweep.abs() / n / 2.0).sin());
        for _ in 0..n as usize {
            self.heading += turn / 2.0;
            self = self.ahead(chord);
            self.heading += turn / 2.0;
        }
        self
    }

    fn length(&self) -> f64 {
        self.points.windows(2).map(|w| distance(w[0], w[1])).sum()
    }

    /// Los puntos de la línea cada `step` m, como su rastro, y su final.
    fn trail(&self, step: f64) -> (Vec<Click>, Click) {
        let mut trail = Vec::new();
        let (total, mut done) = (self.length(), 0.0);
        let n = (total / step).floor().max(1.0);
        let mut k = 1.0;
        for w in self.points.windows(2) {
            let size = distance(w[0], w[1]);
            while k < n && total * k / n <= done + size {
                let t = (total * k / n - done) / size;
                trail.push(Click {
                    x: w[0].x + (w[1].x - w[0].x) * t,
                    y: w[0].y + (w[1].y - w[0].y) * t,
                });
                k += 1.0;
            }
            done += size;
        }
        (trail, self.points[self.points.len() - 1])
    }

    /// Cómo la sigue `v`, desde su comienzo.
    fn driven(&self, v: &Vehicle) -> Solved {
        let (trail, end) = self.trail(Settings::track(v, None).step);
        solve(v, START, &trail, end)
    }
}

fn distance(a: Click, b: Click) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn reached(solved: Solved) -> Vec<Segment> {
    match solved {
        Solved::Segments(s) => s,
        other => panic!("no llega al final: {other:?}"),
    }
}

/// El eje delantero por `segments`, con un punto cada medio metro a lo más.
fn driven(segments: &[Segment]) -> Vec<Click> {
    let mut at = START;
    let mut out = vec![Click { x: 0.0, y: 0.0 }];
    for segment in segments {
        let n = (length(segment) / 0.5).ceil().max(1.0);
        for k in 1..=n as usize {
            let t = k as f64 / n;
            let part = match *segment {
                Segment::Straight { length } => Segment::Straight { length: length * t },
                Segment::Arc { radius, sweep } => Segment::Arc {
                    radius,
                    sweep: sweep * t,
                },
                other => panic!("{other:?}"),
            };
            let pose = end_pose(at, &[part]);
            out.push(Click {
                x: pose.x,
                y: pose.y,
            });
        }
        at = end_pose(at, std::slice::from_ref(segment));
    }
    out
}

/// Cuánto (m) se aparta a lo más el eje delantero de la línea.
fn strays(segments: &[Segment], line: &Pen) -> f64 {
    let far = |p: &Click| {
        line.points
            .windows(2)
            .map(|w| {
                let (x, y) = (w[1].x - w[0].x, w[1].y - w[0].y);
                let t = ((p.x - w[0].x) * x + (p.y - w[0].y) * y) / (x * x + y * y);
                let t = t.clamp(0.0, 1.0);
                distance(
                    *p,
                    Click {
                        x: w[0].x + x * t,
                        y: w[0].y + y * t,
                    },
                )
            })
            .fold(f64::MAX, f64::min)
    };
    driven(segments).iter().map(far).fold(0.0, f64::max)
}

/// Cuánto gira en total (rad, > 0 a la izquierda).
fn turned(segments: &[Segment]) -> f64 {
    end_pose(START, segments).heading
}

fn no_tighter_than(segments: &[Segment], radius: f64, who: &str) {
    for s in segments {
        if let Segment::Arc { radius: r, .. } = s {
            assert!(*r >= radius - 1e-9, "{who}: {r} < {radius}");
        }
    }
}

fn close(a: f64, b: f64, e: f64) {
    assert!((a - b).abs() <= e, "{a} != {b}");
}

/// Donde la línea no gira más cerrada que el vehículo, el eje delantero va
/// sobre ella y termina justo en su final. Con todos los vehículos de la
/// biblioteca, cada uno en una S de curvas de su propio radio mínimo o más
/// abiertas; lo más que se aparta es al pasar de una curva a la contraria.
#[test]
fn every_vehicle_stays_on_a_line_it_can_drive() {
    let all = builtin();
    std::thread::scope(|scope| {
        for part in all.chunks(all.len().div_ceil(8)) {
            scope.spawn(move || {
                for v in part {
                    let r = v.min_front_axle_radius();
                    for (radius, most) in [(r, 0.2), (1.1 * r, 0.2), (3.0 * r, 0.1)] {
                        let line = Pen::straight(4.0 * r)
                            .curve(radius, 90.0)
                            .curve(radius, -120.0)
                            .ahead(4.0 * r);
                        let segments = reached(line.driven(v));
                        let far = strays(&segments, &line);
                        assert!(far < most, "{} en R {radius:.2}: {far:.3} m", v.id);
                        no_tighter_than(&segments, r, &v.id);
                        let end = end_pose(START, &segments);
                        let click = line.points[line.points.len() - 1];
                        close(end.x, click.x, 1e-6);
                        close(end.y, click.y, 1e-6);
                    }
                }
            });
        }
    });
}

/// 100 m rectos y una curva de 15 m de radio: a menos de 1 cm con un bus.
#[test]
fn a_bus_enters_a_curve_within_a_centimetre() {
    let line = Pen::straight(100.0).curve(15.0, 90.0).ahead(100.0);
    let segments = reached(line.driven(&vehicle(BUS)));
    let far = strays(&segments, &line);
    assert!(far < 0.01, "{far:.4} m");
    close(turned(&segments), FRAC_PI_2, 1e-3);
}

/// Una esquina viva se toma por dentro con el radio mínimo, como un conductor:
/// a R (1 − cos 45°) de los tramos, y nunca por fuera de ellos.
#[test]
fn a_sharp_corner_is_taken_on_the_inside() {
    let v = vehicle(BUS);
    let r = v.min_front_axle_radius();
    for side in [1.0, -1.0] {
        let line = Pen::straight(60.0).corner(90.0 * side).ahead(60.0);
        let segments = reached(line.driven(&v));
        let far = strays(&segments, &line);
        close(far, 1.02 * r * (1.0 - 0.5f64.sqrt()), 0.1);
        no_tighter_than(&segments, r, "esquina");
        for p in driven(&segments) {
            assert!(p.x < 60.03 && p.y * side > -0.03, "{p:?}");
        }
        close(turned(&segments), side * FRAC_PI_2, 1e-3);
    }
}

/// Un chaflán (dos esquinas de 45° muy juntas) es un solo giro.
#[test]
fn two_corners_too_close_are_one_turn() {
    let v = vehicle(BUS);
    let line = Pen::straight(60.0)
        .corner(45.0)
        .ahead(4.0)
        .corner(45.0)
        .ahead(60.0);
    let segments = reached(line.driven(&v));
    let far = strays(&segments, &line);
    assert!(far < 2.3, "{far:.2} m");
    for p in driven(&segments) {
        assert!(p.x < 60.0 + 4.0 * 0.5f64.sqrt() + 0.03, "{p:?}");
    }
}

/// Un retorno más angosto que el círculo de giro: el vehículo se abre lo que le
/// falta de ancho y vuelve a la línea, siempre hacia el lado del retorno, y
/// termina en su final con su dirección.
#[test]
fn a_narrow_u_turn_opens_and_comes_back() {
    for id in [BUS, "nl-crow-semirremolque", "aashto-wb-28d"] {
        let v = vehicle(id);
        let r = v.min_front_axle_radius();
        for side in [1.0, -1.0] {
            for width in [0.1, 0.6, 1.2, 1.6] {
                let line = Pen::straight(6.0 * r)
                    .corner(90.0 * side)
                    .ahead(width * r)
                    .corner(90.0 * side)
                    .ahead(12.0 * r);
                let segments = reached(line.driven(&v));
                let far = strays(&segments, &line);
                let lacking = (2.0 * 1.02 - width) * r;
                assert!(far < lacking + 0.1, "{id}, {width} R: {far:.2} m");
                close(turned(&segments), side * PI, 0.02);
                no_tighter_than(&segments, r, id);
            }
        }
    }
}

/// Una línea que se dobla sobre sí misma, y esquinas muy agudas: vuelve a ella.
#[test]
fn a_line_folded_on_itself_is_taken_again() {
    let v = vehicle(BUS);
    let r = v.min_front_axle_radius();
    for (degrees, most) in [(120.0, 0.5), (135.0, 0.75), (150.0, 1.1), (180.0, 2.05)] {
        let line = Pen::straight(100.0).corner(degrees).ahead(300.0);
        let segments = reached(line.driven(&v));
        let far = strays(&segments, &line);
        assert!(far < most * r, "{degrees}°: {far:.2} m");
        close(turned(&segments), f64::to_radians(degrees), 0.01);
    }
}

/// Un rizo más cerrado que el vehículo se recorre entero, hacia su lado, y no
/// por el camino corto.
#[test]
fn a_loop_is_not_cut_short() {
    let v = vehicle(BUS);
    for side in [1.0, -1.0] {
        let line = Pen::straight(80.0).curve(4.0, 270.0 * side).ahead(80.0);
        close(turned(&reached(line.driven(&v))), side * 1.5 * PI, 0.01);
    }
}

/// Una curva casi del radio del vehículo no se corta por dentro: se abre lo
/// poco que le falta.
#[test]
fn a_curve_a_little_too_tight_is_not_cut() {
    let v = vehicle(BUS);
    let r = v.min_front_axle_radius();
    let line = Pen::straight(60.0).curve(0.95 * r, 170.0).ahead(60.0);
    let far = strays(&reached(line.driven(&v)), &line);
    assert!(far < 0.16 * r, "{far:.2} m");
}

/// Una curva del radio mínimo del vehículo, o apenas más abierta, la puede dar:
/// va sobre ella aunque gire casi media vuelta o más.
#[test]
fn a_curve_of_its_own_radius_is_driven_as_drawn() {
    for id in [BUS, "nl-crow-semirremolque", "nl-crow-automovil"] {
        let v = vehicle(id);
        let r = v.min_front_axle_radius();
        for (radius, degrees) in [(r, 90.0), (1.003 * r, 170.0), (1.01 * r, 300.0)] {
            let line = Pen::straight(60.0).curve(radius, degrees).ahead(60.0);
            let far = strays(&reached(line.driven(&v)), &line);
            assert!(far < 0.05, "{id}, R {radius:.2}, {degrees}°: {far:.3} m");
        }
    }
}

/// Un retorno muy cerrado que termina enseguida: el camión gira hacia el lado
/// del retorno, aunque no alcance a volver a la línea.
#[test]
fn a_u_turn_that_ends_at_once_is_turned_to_its_side() {
    let v = vehicle("aashto-wb-28d");
    for side in [1.0, -1.0] {
        for left in [1.0, 6.0] {
            let line = Pen::straight(60.0)
                .corner(90.0 * side)
                .ahead(6.0)
                .corner(90.0 * side)
                .ahead(left);
            let Solved::Clamped { segments, .. } = line.driven(&v) else {
                panic!("llega al final");
            };
            assert!(turned(&segments) * side > 0.8 * PI, "{left} m");
            for p in driven(&segments) {
                assert!(p.y * side > -0.1, "{p:?}");
            }
        }
    }
}

/// Si la línea termina en un giro más cerrado que el vehículo, este la sigue
/// hasta donde puede y termina cerca de su final, sin saltarse el giro.
#[test]
fn a_line_that_ends_in_a_tight_turn_is_followed_as_far_as_possible() {
    let v = vehicle(BUS);
    let line = Pen::straight(100.0).curve(9.0, 270.0);
    let Solved::Clamped { segments, miss } = line.driven(&v) else {
        panic!("llega al final");
    };
    assert!(miss < 1.5, "{miss:.2} m");
    let driven: f64 = segments.iter().map(length).sum();
    assert!(driven > line.length() - 1.0, "{driven:.1} m");
    no_tighter_than(&segments, v.min_front_axle_radius(), BUS);
}

/// Dos líneas casi iguales mal unidas: un escalón entre ellas, o la segunda que
/// empieza un poco antes de donde termina la primera. El vehículo pasa de una a
/// la otra con una S, sin salirse ni dar una vuelta.
#[test]
fn two_lines_joined_badly_are_driven_as_one() {
    let ends = |at: &[(f64, f64)]| {
        let last = (120.0, at[at.len() - 1].1);
        let all = [&[(0.0, 0.0), (60.0, 0.0)], at, &[last]].concat();
        Pen::through(&all)
    };
    let joints = [
        // Escalones a 90° y a 45°.
        (vec![(60.0, 0.25)], 0.3),
        (vec![(60.0, 1.0)], 1.0),
        (vec![(63.5, 3.5)], 1.3),
        // Traslapes: exacto, corrido unos centímetros y que sigue inclinado.
        (vec![(59.5, 0.0)], 0.01),
        (vec![(59.7, 0.05)], 0.3),
        (vec![(57.0, 0.0)], 0.3),
        (vec![(57.0, 0.0), (90.0, 0.2)], 0.4),
    ];
    for id in [BUS, "nl-crow-semirremolque", "nl-crow-automovil"] {
        let v = vehicle(id);
        for (joint, most) in &joints {
            let line = ends(joint);
            let segments = reached(line.driven(&v));
            let far = strays(&segments, &line);
            assert!(far < *most, "{id}, {joint:?}: {far:.2} m");
            let long: f64 = segments.iter().map(length).sum();
            assert!(long < 126.0, "{id}, {joint:?}: {long:.1} m");
            close(turned(&segments), 0.0, 0.02);
        }
    }
}

/// Un desfase de varios metros en ángulo recto: dos esquinas opuestas que no
/// caben una por una se toman juntas.
#[test]
fn two_opposite_corners_too_close_are_an_s() {
    let v = vehicle(BUS);
    for (side, most) in [(2.0, 1.3), (5.0, 2.8), (10.0, 4.2)] {
        let line = Pen::through(&[(0.0, 0.0), (60.0, 0.0), (60.0, side), (140.0, side)]);
        let segments = reached(line.driven(&v));
        let far = strays(&segments, &line);
        assert!(far < most, "{side} m: {far:.2} m");
        close(turned(&segments), 0.0, 0.02);
    }
}

/// Una S no se salta el tramo entre los dos giros: en un zigzag con retornos
/// opuestos, el vehículo lo recorre o la línea se rechaza.
#[test]
fn an_s_does_not_skip_a_leg() {
    let zigzag = |out: f64, first: f64, back: f64, second: f64| {
        let (x, y) = (out - back, -first - second);
        Pen::through(&[
            (0.0, 0.0),
            (out, 0.0),
            (out, -first),
            (x, -first),
            (x, y),
            (x + 90.0, y),
        ])
    };
    let mut driven_whole = 0;
    for (id, line) in [
        ("aashto-wb-28d", zigzag(86.6, 32.4, 59.4, 12.4)),
        (BUS, zigzag(60.0, 3.0, 28.0, 3.0)),
        (BUS, zigzag(60.0, 3.0, 20.0, 3.0)),
        (BUS, zigzag(60.0, 16.0, 40.0, 16.0)),
        ("nl-crow-semirremolque", zigzag(80.0, 6.0, 40.0, 6.0)),
    ] {
        let v = vehicle(id);
        let Solved::Segments(segments) = line.driven(&v) else {
            continue;
        };
        driven_whole += 1;
        let path = driven(&segments);
        let far = |p: &Click| {
            path.iter()
                .map(|&q| distance(*p, q))
                .fold(f64::MAX, f64::min)
        };
        let missed = line.points.iter().map(far).fold(0.0, f64::max);
        let most = 1.3 * v.min_front_axle_radius();
        assert!(missed < most, "{id}: {missed:.1} m de {most:.1}");
    }
    assert!(driven_whole >= 3, "{driven_whole}");
}

/// Lo que a una línea le falta antes de su primer giro para tomarlo por dentro:
/// el radio del vehículo por la tangente de medio giro.
#[test]
fn a_corner_right_at_the_start_is_short_of_room() {
    let v = vehicle(BUS);
    let radius = 1.02 * v.min_front_axle_radius();
    let short = |ahead: f64, corner: f64| {
        let line = Pen::straight(ahead).corner(corner).ahead(60.0);
        short_of_a_turn(&v, &line.points)
    };
    close(short(1.0, 90.0), radius - 1.0, 0.01);
    close(short(3.0, -90.0), radius - 3.0, 0.01);
    close(short(1.0, 45.0), radius * FRAC_PI_8.tan() - 1.0, 0.01);
    close(short(radius + 0.1, 90.0), 0.0, 0.0);
    close(short(200.0, 90.0), 0.0, 0.0);
    // Una curva que el vehículo puede tomar no le pide nada.
    let curve = Pen::straight(1.0).curve(1.1 * radius, 90.0);
    close(short_of_a_turn(&v, &curve.points), 0.0, 0.0);
}

/// Un nudo de centímetros, como los que deja una línea calcada, no se recorre.
#[test]
fn a_tiny_knot_is_not_driven() {
    let v = vehicle(BUS);
    for side in [1.0, -1.0] {
        let knots = [
            Pen::straight(50.0).curve(0.25, 360.0 * side),
            Pen::straight(50.0)
                .corner(120.0 * side)
                .ahead(0.2)
                .corner(120.0 * side)
                .ahead(0.2)
                .corner(120.0 * side)
                .ahead(0.2),
        ];
        for knot in knots {
            let line = knot.ahead(60.0);
            let segments = reached(line.driven(&v));
            close(turned(&segments), 0.0, 0.05);
            let far = strays(&segments, &line);
            assert!(far < 0.1, "{far:.2} m");
        }
    }
}

/// Una escalera cuyos escalones miden justo el radio del vehículo: los arcos de
/// un giro y del siguiente se tocan, y el resto del redondeo no suma una vuelta.
#[test]
fn turns_that_just_touch_do_not_add_a_lap() {
    let v = vehicle("ficha-triciclo-honda-gyro-canopy");
    let r = v.min_front_axle_radius();
    close(r, 2.0, 1e-9);
    let line = Pen::straight(2.0)
        .corner(90.0)
        .ahead(2.0)
        .corner(-90.0)
        .ahead(2.0)
        .corner(90.0)
        .ahead(12.0);
    close(turned(&reached(line.driven(&v))), FRAC_PI_2, 0.2);
}

/// Una línea que termina poco después de una esquina, como la entrada a un
/// acceso, se termina: el vehículo empieza antes el giro. Y un gancho al final,
/// de los que deja un clic de más, no lo hace dar la vuelta.
#[test]
fn a_line_that_ends_just_after_a_corner_is_reached() {
    for id in [BUS, "nl-crow-semirremolque", "aashto-wb-28d"] {
        let v = vehicle(id);
        let r = v.min_front_axle_radius();
        for tail in [0.4 * r, 0.7 * r, 0.9 * r, 1.1 * r] {
            let line = Pen::straight(6.0 * r).corner(90.0).ahead(tail);
            let far = strays(&reached(line.driven(&v)), &line);
            assert!(far < 0.5 * r, "{id}, {tail:.1} m: {far:.2} m");
        }
        for degrees in [90.0, 120.0, 180.0] {
            let line = Pen::straight(6.0 * r).corner(degrees).ahead(0.5);
            let far = strays(&reached(line.driven(&v)), &line);
            assert!(far < 0.6, "{id}, gancho de {degrees}°: {far:.2} m");
        }
    }
}

/// El último arco, el que lleva justo hasta el clic, es tan abierto como la
/// línea, y el vehículo termina con el rumbo de ella.
#[test]
fn the_last_arc_is_as_wide_as_the_line() {
    for id in [BUS, "aashto-wb-28d", "nl-crow-automovil"] {
        let v = vehicle(id);
        for radius in [30.0, 50.0, 100.0, 400.0] {
            let line = Pen::straight(80.0).curve(radius, 60.0);
            let segments = reached(line.driven(&v));
            no_tighter_than(&segments, 0.97 * radius, &format!("{id}, R {radius}"));
            close(turned(&segments), f64::to_radians(60.0), 2e-3);
        }
    }
}

/// Las máquinas de radio chico también terminan casi derechas después de una
/// esquina y unos metros rectos.
#[test]
fn small_machines_end_almost_straight() {
    for (id, tail, most) in [
        ("ficha-horquilla-linde-h25d", 3.0, 10.0),
        ("ficha-horquilla-linde-h25d", 5.0, 6.0),
        ("ficha-minicargador-bobcat-s650", 5.0, 6.0),
    ] {
        let line = Pen::straight(5.0).corner(90.0).ahead(tail);
        let off = turned(&reached(line.driven(&vehicle(id)))).to_degrees() - 90.0;
        assert!(off.abs() < most, "{id}, {tail} m: {off:.1}°");
    }
}

/// Al mover un extremo de la línea (`STLN EDIT`), los puntos que quedan más allá
/// de él no se recorren, y desde un comienzo al lado de la línea el vehículo se
/// acerca de a poco.
#[test]
fn a_moved_end_shortens_the_line() {
    let v = vehicle(BUS);
    let line = Pen::straight(100.0);
    let (trail, end) = line.trail(Settings::track(&v, None).step);
    let from = |x: f64, y: f64, end: Click| {
        let start = Pose { x, y, ..START };
        let trail = trimmed(&trail, Click { x, y }, end);
        let segments = reached(solve(&v, start, &trail, end));
        let last = end_pose(start, &segments);
        close(last.x, end.x, 1e-6);
        close(last.y, end.y, 1e-6);
        let long: f64 = segments.iter().map(length).sum();
        let turns: f64 = segments
            .iter()
            .map(|s| match s {
                Segment::Arc { sweep, .. } => sweep.abs(),
                _ => 0.0,
            })
            .sum();
        (long, turns)
    };
    for back in [0.1, 1.0, 5.0, 60.0] {
        let (long, turns) = from(
            0.0,
            0.0,
            Click {
                x: 100.0 - back,
                y: 0.0,
            },
        );
        close(long, 100.0 - back, 1e-6);
        close(turns, 0.0, 1e-9);
        let (long, turns) = from(back, 0.0, end);
        close(long, 100.0 - back, 1e-6);
        close(turns, 0.0, 1e-9);
    }
    for (x, y) in [(0.0, 0.3), (0.0, 1.0), (5.0, 0.3), (5.0, -1.0), (-3.0, 0.5)] {
        let (long, turns) = from(x, y, end);
        close(long, 100.0 - x, 0.2);
        assert!(turns < 0.6, "({x}; {y}): gira {turns:.2} rad");
    }
}

/// Al acortar una línea se busca el punto más cercano al extremo nuevo: en una
/// que va y vuelve, el del tramo que se eligió; en una cerrada, donde el final
/// queda sobre el comienzo, el del final.
#[test]
fn a_trail_is_trimmed_at_the_point_nearest_to_its_new_end() {
    let trail = |line: Pen| {
        let (trail, end) = line.trail(0.25);
        let start = line.points[0];
        assert_eq!(trimmed(&trail, start, end), trail);
        (trail, start, end)
    };
    let there_and_back = Pen::straight(50.0)
        .corner(90.0)
        .ahead(4.0)
        .corner(90.0)
        .ahead(50.0);
    let (points, start, end) = trail(there_and_back);
    let on_the_way = trimmed(&points, start, Click { x: 30.0, y: 0.0 });
    close(on_the_way.len() as f64 * 0.25, 30.0, 0.6);
    let on_the_return = trimmed(&points, start, Click { x: 30.0, y: 4.0 });
    close(on_the_return.len() as f64 * 0.25, 74.0, 0.6);
    let later = trimmed(&points, Click { x: 30.0, y: 4.0 }, end);
    close(later.len() as f64 * 0.25, 30.0, 0.6);
    let square = (0..3).fold(Pen::straight(40.0), |pen, _| pen.corner(90.0).ahead(40.0));
    let (points, start, _) = trail(square);
    let a_bit_on = trimmed(&points, start, Click { x: 0.4, y: 0.0 });
    assert_eq!(a_bit_on, points);
    // Un final corrido hacia adelante, o un comienzo hacia atrás, la prolongan,
    // aunque la línea vuelva a pasar por ahí.
    let ring = Pen::straight(1.0).curve(30.0, 355.0);
    let (around, end) = ring.trail(0.25);
    let on = Click {
        x: 6.0,
        y: end.y + 0.3,
    };
    assert_eq!(trimmed(&around, ring.points[0], on), around);
    let behind = Click { x: -4.0, y: 0.5 };
    assert_eq!(trimmed(&around, behind, end), around);
    // Más lejos y encima de la línea, es un punto de ella, y la acorta; fuera de
    // ella, la prolonga.
    let ahead = around[around.len() / 6];
    let first = trimmed(&around, ring.points[0], ahead);
    close(first.len() as f64, around.len() as f64 / 6.0, 3.0);
    let out = Click { x: 40.0, y: -5.0 };
    assert_eq!(trimmed(&around, ring.points[0], out), around);
    let a_bit_less = trimmed(&points, start, Click { x: 0.0, y: 3.0 });
    close(a_bit_less.len() as f64 * 0.25, 157.0, 0.6);
}

/// Una línea de kilómetros es un solo clic.
#[test]
fn a_line_of_kilometres_is_driven_whole() {
    let v = vehicle(BUS);
    let mut line = Pen::straight(200.0);
    for k in 0..8 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        line = line.curve(150.0, 60.0 * side).ahead(500.0);
    }
    let long = line.length();
    assert!(long > 5000.0, "{long:.0} m");
    let segments = reached(line.driven(&v));
    let driven: f64 = segments.iter().map(length).sum();
    close(driven, long, 0.5);
    no_tighter_than(&segments, 140.0, BUS);
}

/// Un zigzag de unos metros con un camión de 24 m de radio no se puede seguir.
#[test]
fn a_line_the_vehicle_cannot_follow_is_refused() {
    let mut line = Pen::straight(30.0);
    for k in 0..8 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        line = line.corner(165.0 * side).ahead(18.0);
    }
    let v = vehicle("aashto-wb-28d");
    assert_eq!(line.ahead(60.0).driven(&v), Solved::Rejected(LOST));
    let nowhere = solve(&v, START, &[], Click { x: 0.0, y: 0.0 });
    assert_eq!(nowhere, Solved::Rejected(LOST));
}

/// Tras varias vueltas, el rumbo del vehículo pasa de una vuelta entera: la
/// línea se sigue igual.
#[test]
fn a_heading_of_several_turns_does_not_matter() {
    let v = vehicle(BUS);
    let line = Pen::straight(40.0).curve(20.0, 120.0).ahead(40.0);
    let (trail, end) = line.trail(Settings::track(&v, None).step);
    let start = Pose {
        heading: 6.0 * PI,
        ..START
    };
    let segments = reached(solve(&v, start, &trail, end));
    assert!(strays(&segments, &line) < 0.02);
}

/// En coordenadas de un plano georreferenciado, el recorrido es el mismo.
#[test]
fn far_from_the_origin_it_is_the_same() {
    let v = vehicle(BUS);
    let line = Pen::straight(60.0)
        .corner(90.0)
        .ahead(16.0)
        .corner(90.0)
        .ahead(80.0)
        .curve(9.0, -120.0)
        .ahead(60.0);
    let (trail, end) = line.trail(Settings::track(&v, None).step);
    let here = reached(solve(&v, START, &trail, end));
    let (x, y) = (345_678.123, 6_298_765.432);
    let moved = |p: Click| Click {
        x: p.x + x,
        y: p.y + y,
    };
    let start = Pose { x, y, heading: 0.0 };
    let trail: Vec<Click> = trail.into_iter().map(moved).collect();
    let there = reached(solve(&v, start, &trail, moved(end)));
    let path = Pen {
        points: driven(&here),
        heading: 0.0,
    };
    let far = strays(&there, &path);
    assert!(far < 2e-3, "{far:.6} m");
    let (a, b) = (end_pose(START, &here), end_pose(START, &there));
    close(a.x, b.x, 1e-5);
    close(a.y, b.y, 1e-5);
    close(a.heading, b.heading, 1e-3);
}

/// Los puntos de la línea pueden estar lejos uno del otro: solo sus vértices
/// dan el mismo recorrido.
#[test]
fn only_the_vertices_give_the_same_path() {
    let v = vehicle(BUS);
    let line = Pen::straight(60.0).corner(90.0).ahead(60.0);
    let vertices = &line.points[1..2];
    let far = strays(&reached(solve(&v, START, vertices, line.points[2])), &line);
    close(far, strays(&reached(line.driven(&v)), &line), 0.1);
}

/// Un recto de un kilómetro es un solo tramo.
#[test]
fn a_straight_is_a_single_segment() {
    let segments = reached(Pen::straight(1000.0).driven(&vehicle(BUS)));
    assert_eq!(
        segments.len(),
        1,
        "{:?}",
        &segments[..3.min(segments.len())]
    );
    close(length(&segments[0]), 1000.0, 1e-6);
}
