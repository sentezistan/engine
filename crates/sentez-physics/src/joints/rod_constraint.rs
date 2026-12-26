//! `RodConstraint`: fixed distance between two anchors.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;
    GenericJointBuilder::new(JointAxesMask::FREE_FIXED_AXES)
        .coupled_axes(JointAxesMask::LIN_AXES)
        .limits(JointAxis::LinX, [p[0], p[0]])
        .local_frame1(iso(CFrame::from_position(spec.frame0.position)))
        .local_frame2(iso(CFrame::from_position(spec.frame1.position)))
        .build()
}
