//! `RodConstraint`: fixed distance between two anchors.

use super::*;
use sentez_types::names as n;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let length = float_prop(dm, id, n::Length, 0.0).max(0.0);
    if !flag(dm, id, n::LimitsEnabled) {
        return vec![length];
    }
    let angle = |key| {
        float_prop(dm, id, key, 0.0)
            .to_radians()
            .clamp(0.0, std::f32::consts::PI)
    };
    vec![length, angle(n::LimitAngle0), angle(n::LimitAngle1)]
}

pub(crate) fn correction(
    axis: Vector<Real>,
    direction: Vector<Real>,
    limit: Real,
    epsilon: Real,
) -> Option<(Vector<Real>, Real)> {
    if limit >= std::f32::consts::PI {
        return None;
    }
    let dot = axis.dot(&direction).clamp(-1.0, 1.0);
    let error = dot.acos() - limit;
    if error < 0.0 {
        return None;
    }
    let tangent = (axis - direction * dot)
        .try_normalize(epsilon)
        .or_else(|| {
            if dot >= 0.0 {
                return None;
            }
            let seed = if direction.y.abs() <= direction.x.abs() {
                Vector::y()
            } else {
                Vector::x()
            };
            direction.cross(&seed).try_normalize(epsilon)
        })?;
    Some((tangent, error))
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let length = spec.params[0].max(0.0);
    // The world aligns LinX with the anchors before each solver step.
    GenericJointBuilder::new(JointAxesMask::FREE_FIXED_AXES)
        .limits(JointAxis::LinX, [length, length])
        .local_frame1(iso(CFrame::from_position(spec.frame0.position)))
        .local_frame2(iso(CFrame::from_position(spec.frame1.position)))
        .build()
}
