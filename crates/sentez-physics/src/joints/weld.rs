//! `Weld` (also `Motor6D`, `Motor`, `Snap`): a rigid joint through `C0` / `C1`.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    GenericJointBuilder::new(JointAxesMask::LOCKED_FIXED_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1))
        .contacts_enabled(false)
        .build()
}
