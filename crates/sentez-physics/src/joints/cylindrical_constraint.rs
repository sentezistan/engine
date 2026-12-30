//! Cylindrical joints leave translation and rotation free on X.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let mask =
        JointAxesMask::LIN_Y | JointAxesMask::LIN_Z | JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
    GenericJointBuilder::new(mask)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1))
        .build()
}
