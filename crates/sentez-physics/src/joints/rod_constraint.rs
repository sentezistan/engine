//! `RodConstraint`: fixed distance between two anchors.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let length = spec.params[0].max(0.0);
    // The world aligns LinX with the anchors before each solver step.
    GenericJointBuilder::new(JointAxesMask::FREE_FIXED_AXES)
        .limits(JointAxis::LinX, [length, length])
        .local_frame1(iso(CFrame::from_position(spec.frame0.position)))
        .local_frame2(iso(CFrame::from_position(spec.frame1.position)))
        .build()
}
