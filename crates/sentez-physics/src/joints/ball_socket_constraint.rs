//! `BallSocketConstraint`: spherical joint with cone and twist limits.

use super::*;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let rad = |name: &str, d: f32| float_prop(dm, id, name, d).to_radians();
    vec![
        flag(dm, id, sentez_types::names::TwistLimitsEnabled) as u8 as f32,
        rad(sentez_types::names::TwistLowerAngle, -45.0),
        rad(sentez_types::names::TwistUpperAngle, 45.0),
        flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
        rad(sentez_types::names::UpperAngle, 0.0).clamp(0.0, std::f32::consts::PI),
    ]
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;

    let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1));
    if p[0] > 0.5 {
        b = b.limits(JointAxis::AngX, [p[1], p[2]]);
    }
    if let [_, _, _, enabled, angle] = p.as_slice() {
        if *enabled > 0.0 {
            b = b
                .coupled_axes(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
                .limits(JointAxis::AngY, [0.0, *angle]);
        }
    }
    b.build()
}
