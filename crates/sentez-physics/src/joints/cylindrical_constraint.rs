//! `CylindricalConstraint`: slide and spin about one axis.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;

    let mask =
        JointAxesMask::LIN_Y | JointAxesMask::LIN_Z | JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
    let mut b = GenericJointBuilder::new(mask)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1));
    if p[0] > 0.5 {
        b = b.limits(JointAxis::LinX, [p[1], p[2]]);
    }
    b.build()
}
