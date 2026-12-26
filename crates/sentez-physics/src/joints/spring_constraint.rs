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
    ]
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;
    SpringJointBuilder::new(p[0], p[1], p[2])
        .local_anchor1(anchor(spec.frame0))
        .local_anchor2(anchor(spec.frame1))
        .build()
        .into()
}
