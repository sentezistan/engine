//! `SpringConstraint`.

use super::*;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let f = |name: &str, d: f32| float_prop(dm, id, name, d);
    vec![
        f(sentez_types::names::FreeLength, 1.0),
        f(sentez_types::names::Stiffness, 0.0),
        f(sentez_types::names::Damping, 0.0),
        flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
        f(sentez_types::names::MinLength, 0.0),
        f(sentez_types::names::MaxLength, 5.0),
        f(sentez_types::names::MaxForce, f32::INFINITY),
    ]
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let &[length, stiffness, damping, enabled, min, max, force] = spec.params.as_slice() else {
        unreachable!()
    };
    let mut joint = SpringJointBuilder::new(length, stiffness, damping)
        .local_anchor1(anchor(spec.frame0))
        .local_anchor2(anchor(spec.frame1))
        .build()
        .data;
    joint.set_motor_max_force(JointAxis::LinX, motor_force(force.max(0.0)));
    if enabled != 0.0 {
        // Rapier's coupled distance limit only enforces the upper bound.
        // A linear axis aligned with the anchors each substep enforces both.
        joint.coupled_axes = JointAxesMask::empty();
        let lower = min.max(0.0);
        joint.set_limits(JointAxis::LinX, [lower, max.max(lower)]);
    }
    joint
}
