use super::{Vec3, GEOMETRY};

// Find the dimensionless half-span u from sinh(u)/u = arc projection / span.
fn half_span(ratio: f64) -> f64 {
    let mut lo = 0.0;
    let mut hi = 1.0_f64;
    while hi.sinh() < hi * ratio {
        hi *= 2.0;
    }
    while hi - lo > f64::from(f32::EPSILON) {
        let mid = (hi + lo) / 2.0;
        if mid.sinh() < mid * ratio {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (hi + lo) / 2.0
}

/// Emit interior points only. The caller owns the exact attachment endpoints.
pub(super) fn interior(a: Vec3, b: Vec3, length: f32, mut emit: impl FnMut(Vec3)) {
    let delta = b - a;
    if !length.is_finite() || length <= delta.length() {
        return;
    }
    let span = f64::from(delta.x).hypot(f64::from(delta.z));
    let rise = f64::from(delta.y);
    let length = f64::from(length);
    if span == 0.0 {
        emit(a - Vec3::Y * ((length - rise) / 2.0) as f32);
        return;
    }

    // For nearly vertical ropes reserve straight tails. The two residual
    // lengths (arc ± rise) bound curvature without losing endpoint height.
    let cap = span / GEOMETRY.minimum_span_ratio;
    let down = length - rise;
    let up = length + rise;
    let short = down.min(up).min(cap);
    if short <= 0.0 {
        return;
    }
    let bound = cap * cap / short;
    let left = down.min(bound);
    let right = up.min(bound);
    let drop = (down - left) / 2.0;
    let lift = (up - right) / 2.0;
    if drop > 0.0 {
        emit(a - Vec3::Y * drop as f32);
    }
    let u = half_span((left * right).sqrt() / span);
    let (arc, change) = ((left + right) / 2.0, (right - left) / 2.0);
    let factor = 1.0 / (2.0 * u.sinh());
    let offset = change / 2.0 - drop - arc * u.cosh() * factor;
    let steps = GEOMETRY.rope_segments;
    for i in 1..steps {
        let t = f64::from(i) / f64::from(steps);
        let v = (2.0 * t - 1.0) * u;
        let mut point = a.lerp(b, t as f32);
        point.y = a.y + (offset + (arc * v.cosh() + change * v.sinh()) * factor) as f32;
        emit(point);
    }
    if lift > 0.0 {
        emit(b - Vec3::Y * lift as f32);
    }
}
