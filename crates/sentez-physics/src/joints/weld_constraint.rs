//! `WeldConstraint`: keeps the offset the parts start with.

use super::*;

pub(super) fn build(relative: CFrame) -> GenericJoint {
    GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES)
        .local_frame1(iso(relative))
        .local_frame2(iso(CFrame::IDENTITY))
        .contacts_enabled(false)
        .build()
}
