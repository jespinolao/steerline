//! Flechas de sentido a lo largo del recorrido: una cada 10 m y al menos una
//! por clic largo. Todo en metros.
use steerline_engine::path::{end_pose, length, reverse_guide, reverse_steer, Path, Pose, Segment};

/// Distancia de recorrido entre flechas, en metros.
const SPACING: f64 = 10.0;
/// Un clic de más de este recorrido (m) lleva al menos una flecha.
const MIN_STRETCH: f64 = 3.0;
/// Distancia (m) bajo la cual una flecha justo tras el final de un clic
/// cuenta como suya al decidir si le falta una.
const TOUCH: f64 = 1e-3;
/// Largo del chevron, de la punta a la base, en metros.
const ARROW_LENGTH: f64 = 1.2;
/// Ancho del chevron, en metros.
const ARROW_WIDTH: f64 = 0.6;
/// Distancia de la punta a la muesca del chevron, en metros.
const ARROW_NOTCH: f64 = 0.8;
/// Holgura al decidir si una flecha cae dentro de un tramo o un clic, en metros.
const EPS: f64 = 1e-6;

/// Pose de la punta de cada flecha del recorrido `path`, con el rumbo de
/// avance. Va una en s = 10, 20, … y, en cada clic de más de 3 m que no
/// tenga ninguna, una en el punto medio de su recorrido.
///
/// `click_ends` es el recorrido (m) desde el inicio hasta donde termina cada
/// clic, en orden: un clic libre son varios tramos (transiciones, arco y
/// recto) y cuenta como uno solo. Lo que quede tras el último cuenta como
/// otro clic.
pub fn arrow_poses(path: &Path, click_ends: &[f64]) -> Vec<Pose> {
    let total: f64 = path.segments.iter().map(length).sum();
    let mut at: Vec<f64> = Vec::new();
    let mut k = 1.0;
    while k * SPACING <= total + EPS {
        at.push(k * SPACING);
        k += 1.0;
    }
    let mut ends = click_ends.to_vec();
    if ends.last().is_none_or(|&end| end < total - EPS) {
        ends.push(total);
    }
    let mut from = 0.0;
    for &to in &ends {
        // La primera flecha cada 10 m tras el inicio del clic. Si cae dentro
        // del clic, o a menos de 1 mm tras su final (la toma el siguiente),
        // el clic ya tiene la suya; solo si de verdad se dibuja.
        let next = (((from + EPS) / SPACING).floor() + 1.0) * SPACING;
        let claimed = next <= to + TOUCH && next <= total + EPS;
        if to - from > MIN_STRETCH && !claimed {
            at.push((from + to) / 2.0);
        }
        from = to;
    }
    at.sort_by(f64::total_cmp);
    poses_at(path, &at)
}

/// Pose en cada recorrido de `at` (m, en orden creciente) a lo largo de
/// `path`, en una sola pasada por sus tramos. Una distancia en el final de
/// un tramo (con holgura `EPS`) se toma de ese tramo.
fn poses_at(path: &Path, at: &[f64]) -> Vec<Pose> {
    let mut out = Vec::with_capacity(at.len());
    let mut start = path.start;
    let mut from = 0.0;
    let mut next = at.iter().peekable();
    let last = path.segments.len().saturating_sub(1);
    for (i, seg) in path.segments.iter().enumerate() {
        let len = length(seg);
        let to = from + len;
        while let Some(&&s) = next.peek() {
            if s > to + EPS && i < last {
                break;
            }
            out.push(pose_in(start, seg, (s - from).clamp(0.0, len)));
            next.next();
        }
        start = end_pose(start, std::slice::from_ref(seg));
        from = to;
    }
    out
}

/// Pose a `distance` metros del inicio de `seg`, que arranca en `start`: la
/// del final del tramo recortado a esa distancia, sin muestrear. En marcha
/// atrás, la del centro del eje trasero, sobre el recorrido que se dibuja,
/// con el rumbo de su marcha.
fn pose_in(start: Pose, seg: &Segment, distance: f64) -> Pose {
    let cut = match *seg {
        Segment::Straight { .. } => Segment::Straight { length: distance },
        Segment::Arc { radius, sweep } => Segment::Arc {
            radius,
            sweep: sweep.signum() * distance / radius,
        },
        Segment::Transition {
            length,
            from_steer,
            to_steer,
            wheelbase,
        } => Segment::Transition {
            length: distance,
            from_steer,
            to_steer: from_steer + (to_steer - from_steer) * distance / length,
            wheelbase,
        },
        Segment::Reverse {
            curvature,
            wheelbase,
            from_steer,
            rear_ratio,
            frame,
            ..
        } => {
            let cut = Segment::Reverse {
                length: distance,
                curvature,
                wheelbase,
                from_steer,
                rear_ratio,
                frame,
            };
            let front = end_pose(start, &[cut]);
            let steer = reverse_steer(&cut).unwrap_or(from_steer);
            return reverse_guide(front, steer, wheelbase, rear_ratio, frame);
        }
        // Detenido en el clic, con las ruedas como llegó.
        Segment::Pivot { .. } => return start,
    };
    end_pose(start, &[cut])
}

/// Chevron cerrado con la punta en `pose`: punta, ala, muesca, ala.
pub fn chevron(pose: Pose) -> [(f64, f64); 4] {
    let (s, c) = pose.heading.sin_cos();
    let at = |back: f64, side: f64| (pose.x - back * c - side * s, pose.y - back * s + side * c);
    [
        at(0.0, 0.0),
        at(ARROW_LENGTH, ARROW_WIDTH / 2.0),
        at(ARROW_NOTCH, 0.0),
        at(ARROW_LENGTH, -ARROW_WIDTH / 2.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use steerline_engine::path::sample;

    fn origin() -> Pose {
        Pose {
            x: 0.0,
            y: 0.0,
            heading: 0.3,
        }
    }

    fn straight(len: f64) -> Path {
        Path {
            start: origin(),
            segments: vec![Segment::Straight { length: len }],
        }
    }

    /// Arrows of `path` when each segment is a click of its own.
    fn per_segment(path: &Path) -> Vec<Pose> {
        let mut ends = Vec::new();
        let mut travel = 0.0;
        for seg in &path.segments {
            travel += length(seg);
            ends.push(travel);
        }
        arrow_poses(path, &ends)
    }

    fn dist(a: Pose, b: Pose) -> f64 {
        (a.x - b.x).hypot(a.y - b.y)
    }

    #[test]
    fn arrows_point_forward_every_10_m() {
        let poses = per_segment(&straight(35.0));
        assert_eq!(poses.len(), 3);
        for (i, p) in poses.iter().enumerate() {
            let s = 10.0 * (i as f64 + 1.0);
            assert!((p.heading - 0.3).abs() < 1e-12);
            assert!((dist(origin(), *p) - s).abs() < 1e-9, "{p:?}");
            let tip = chevron(*p)[0];
            let base = chevron(*p)[1];
            let ahead = (tip.0 - base.0) * p.heading.cos() + (tip.1 - base.1) * p.heading.sin();
            assert!(ahead > 1.0, "tip is ahead of the base: {ahead}");
        }
    }

    /// Two straight clicks of `a` and `b` metres.
    fn two(a: f64, b: f64) -> Path {
        Path {
            start: origin(),
            segments: vec![
                Segment::Straight { length: a },
                Segment::Straight { length: b },
            ],
        }
    }

    #[test]
    fn a_boundary_just_before_a_multiple_of_10_is_cheap_and_complete() {
        let poses = per_segment(&two(10.0 - 1e-7, 30.0));
        assert_eq!(poses.len(), 4);
    }

    #[test]
    fn an_arrow_on_a_click_boundary_is_claimed_once() {
        for first in [10.0, 10.0 - 1e-9, 10.0 + 1e-9] {
            let poses = per_segment(&two(first, 10.0));
            assert_eq!(poses.len(), 2, "first = {first}: {poses:?}");
            assert!((dist(origin(), poses[0]) - 10.0).abs() < 1e-6);
            assert!((dist(origin(), poses[1]) - 20.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_boundary_a_few_micrometres_off_still_gives_one_arrow_each() {
        for d in [-5e-6, 5e-6] {
            let poses = per_segment(&two(10.0 + d, 10.0 - d));
            assert_eq!(poses.len(), 2, "d = {d}: {poses:?}");
            assert!((dist(origin(), poses[0]) - 10.0).abs() < 1e-5);
            assert!((dist(origin(), poses[1]) - 20.0).abs() < 1e-5);
        }
    }

    #[test]
    fn a_chevron_is_1_2_m_long_and_0_6_m_wide_at_any_heading() {
        let pose = Pose {
            x: 3.0,
            y: -2.0,
            heading: 1.1,
        };
        let [tip, left, notch, right] = chevron(pose);
        assert_eq!(tip, (3.0, -2.0));
        let mid = ((left.0 + right.0) / 2.0, (left.1 + right.1) / 2.0);
        assert!(((tip.0 - mid.0).hypot(tip.1 - mid.1) - 1.2).abs() < 1e-12);
        assert!(((left.0 - right.0).hypot(left.1 - right.1) - 0.6).abs() < 1e-12);
        assert!((tip.0 - notch.0).hypot(tip.1 - notch.1) < 1.2);
    }

    #[test]
    fn a_short_click_gets_one_arrow() {
        let poses = per_segment(&straight(5.0));
        assert_eq!(poses.len(), 1);
        assert!((dist(origin(), poses[0]) - 2.5).abs() < 1e-9);
    }

    #[test]
    fn a_click_under_3_m_gets_none() {
        assert!(per_segment(&straight(2.9)).is_empty());
    }

    #[test]
    fn a_straight_just_under_10_m_gets_its_midpoint_arrow() {
        // The 10 m arrow would fall 0,5 mm past the end of the path: it is
        // never drawn, so the click needs its own.
        let len = 9.9995;
        let poses = per_segment(&straight(len));
        assert_eq!(poses.len(), 1, "{poses:?}");
        assert!((dist(origin(), poses[0]) - len / 2.0).abs() < 1e-9);
    }

    #[test]
    fn a_click_of_short_pieces_counts_as_one_long_click() {
        // A free click: transition, arc, transition and straight, each
        // under 3 m, 9 m in all.
        let path = Path {
            start: origin(),
            segments: vec![
                Segment::Transition {
                    length: 2.0,
                    from_steer: 0.0,
                    to_steer: 0.3,
                    wheelbase: 6.0,
                },
                Segment::Arc {
                    radius: 10.0,
                    sweep: 0.25,
                },
                Segment::Transition {
                    length: 2.0,
                    from_steer: 0.3,
                    to_steer: 0.0,
                    wheelbase: 6.0,
                },
                Segment::Straight { length: 2.5 },
            ],
        };
        let travel: f64 = path.segments.iter().map(length).sum();
        assert!((travel - 9.0).abs() < 1e-9);
        let poses = arrow_poses(&path, &[travel]);
        assert_eq!(poses.len(), 1, "{poses:?}");
        let want = end_pose(path.start, &path.segments[..2]);
        assert!(dist(poses[0], want) < 1e-9, "{:?} vs {want:?}", poses[0]);
        assert!((poses[0].heading - want.heading).abs() < 1e-9);
    }

    #[test]
    fn pieces_of_one_click_get_no_extra_arrows() {
        // One click: 4 m straight and an 18 m arc. Arrows at 10 and 20 m,
        // none at the middle of the straight.
        let path = Path {
            start: origin(),
            segments: vec![
                Segment::Straight { length: 4.0 },
                Segment::Arc {
                    radius: 12.0,
                    sweep: 1.5,
                },
            ],
        };
        let poses = arrow_poses(&path, &[22.0]);
        assert_eq!(poses.len(), 2, "{poses:?}");
        assert!((poses[0].heading - (0.3 + 6.0 / 12.0)).abs() < 1e-6);
    }

    #[test]
    fn arrows_follow_a_turn() {
        let path = Path {
            start: origin(),
            segments: vec![
                Segment::Straight { length: 4.0 },
                Segment::Arc {
                    radius: 12.0,
                    sweep: 1.5,
                },
            ],
        };
        let poses = per_segment(&path);
        // Straight click midpoint (2 m), then s = 10 and s = 20 (6 and 16 m
        // into the arc).
        assert_eq!(poses.len(), 3, "{poses:?}");
        let arc = poses[1];
        let expected = sample(
            &Path {
                start: end_pose(origin(), &path.segments[..1]),
                segments: vec![path.segments[1]],
            },
            6.0,
        )[1];
        assert!((arc.heading - expected.heading).abs() < 1e-6);
        assert!((arc.heading - (0.3 + 6.0 / 12.0)).abs() < 1e-6);
        assert!(dist(arc, expected) < 1e-6);
    }
}
