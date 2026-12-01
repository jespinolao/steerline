//! Curvas de las fichas de forma: perfiles abiertos interpolados con una
//! cúbica monótona y contornos cerrados suaves, con su distancia con signo.

/// Valor en `x` de la cúbica monótona por los puntos `[x, y]` (pendientes de
/// Fritsch y Butland): suave, sin pasar de sus puntos. Fuera de su tramo da
/// el valor del extremo.
pub(super) fn monotone(points: &[[f64; 2]], x: f64) -> f64 {
    let n = points.len();
    match n {
        0 => return 0.0,
        1 => return points[0][1],
        _ => {}
    }
    if x <= points[0][0] {
        return points[0][1];
    }
    if x >= points[n - 1][0] {
        return points[n - 1][1];
    }
    let k = points
        .windows(2)
        .position(|w| x <= w[1][0])
        .unwrap_or(n - 2);
    let ([x0, y0], [x1, y1]) = (points[k], points[k + 1]);
    let d = x1 - x0;
    if d <= 1e-12 {
        return y1;
    }
    let secant = |i: usize| {
        let ([a, p], [b, q]) = (points[i], points[i + 1]);
        if b - a <= 1e-12 {
            0.0
        } else {
            (q - p) / (b - a)
        }
    };
    let tangent = |i: usize| {
        if i == 0 {
            secant(0)
        } else if i + 1 == n {
            secant(n - 2)
        } else {
            let (a, b) = (secant(i - 1), secant(i));
            if a * b <= 0.0 {
                0.0
            } else {
                2.0 / (1.0 / a + 1.0 / b)
            }
        }
    };
    // En un extremo la pendiente de la secante podría pasarse: se limita.
    let clamp = |m: f64, s: f64| {
        if s == 0.0 || m * s <= 0.0 {
            0.0
        } else if m.abs() > 3.0 * s.abs() {
            3.0 * s
        } else {
            m
        }
    };
    let s = secant(k);
    let (m0, m1) = (clamp(tangent(k), s), clamp(tangent(k + 1), s));
    let t = (x - x0) / d;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * d * m0
        + (-2.0 * t3 + 3.0 * t2) * y1
        + (t3 - t2) * d * m1
}

/// Contorno cerrado suave por los puntos (Catmull-Rom centrípeta, `steps`
/// tramos entre dos puntos), o el polígono mismo si `sharp`.
pub(super) fn closed(points: &[[f64; 2]], sharp: bool, steps: usize) -> Vec<[f64; 2]> {
    let n = points.len();
    if sharp || n < 3 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(n * steps);
    for i in 0..n {
        let p0 = points[(i + n - 1) % n];
        let p1 = points[i];
        let p2 = points[(i + 1) % n];
        let p3 = points[(i + 2) % n];
        let knot = |a: [f64; 2], b: [f64; 2]| ((b[0] - a[0]).hypot(b[1] - a[1])).sqrt().max(1e-9);
        let t1 = knot(p0, p1);
        let t2 = t1 + knot(p1, p2);
        let t3 = t2 + knot(p2, p3);
        for s in 0..steps {
            let t = t1 + (t2 - t1) * s as f64 / steps as f64;
            let lerp = |a: [f64; 2], b: [f64; 2], ta: f64, tb: f64| {
                let w = (t - ta) / (tb - ta);
                [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w]
            };
            let a1 = lerp(p0, p1, 0.0, t1);
            let a2 = lerp(p1, p2, t1, t2);
            let a3 = lerp(p2, p3, t2, t3);
            let b1 = lerp(a1, a2, 0.0, t2);
            let b2 = lerp(a2, a3, t1, t3);
            out.push(lerp(b1, b2, t1, t2));
        }
    }
    out
}

/// Distancia con signo de `p` al polígono cerrado: negativa dentro.
pub(super) fn signed_distance(poly: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let n = poly.len();
    if n == 0 {
        return f64::INFINITY;
    }
    let mut best = f64::INFINITY;
    let mut inside = false;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let (wx, wy) = (p[0] - a[0], p[1] - a[1]);
        let len2 = ex * ex + ey * ey;
        let t = if len2 > 0.0 {
            ((wx * ex + wy * ey) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (dx, dy) = (wx - ex * t, wy - ey * t);
        best = best.min(dx * dx + dy * dy);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) * ex / ey {
            inside = !inside;
        }
    }
    let d = best.sqrt();
    if inside {
        -d
    } else {
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_monotone_profile_passes_its_points_and_never_overshoots() {
        let points = [[0.0, 0.4], [0.1, 0.6], [0.3, 1.0], [0.6, 1.0], [1.0, 0.5]];
        for p in points {
            assert!((monotone(&points, p[0]) - p[1]).abs() < 1e-12);
        }
        for k in 0..=1000 {
            let x = f64::from(k) / 1000.0;
            let y = monotone(&points, x);
            assert!((0.4 - 1e-12..=1.0 + 1e-12).contains(&y), "{x} {y}");
        }
        assert_eq!(monotone(&points, -1.0), 0.4);
        assert_eq!(monotone(&points, 2.0), 0.5);
    }

    #[test]
    fn a_closed_outline_is_smooth_and_its_distance_is_negative_inside() {
        let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let round = closed(&square, false, 8);
        assert_eq!(round.len(), 32);
        assert!(signed_distance(&round, [0.5, 0.5]) < -0.3);
        // La curva pasa por las esquinas y se abomba entre ellas.
        let outside = signed_distance(&round, [1.5, 0.5]);
        assert!(outside > 0.2 && outside < 0.5, "{outside}");
        let sharp = closed(&square, true, 8);
        assert_eq!(sharp.len(), 4);
        assert!((signed_distance(&sharp, [0.5, 0.25]) + 0.25).abs() < 1e-12);
        assert!((signed_distance(&sharp, [2.0, 0.5]) - 1.0).abs() < 1e-12);
    }
}
