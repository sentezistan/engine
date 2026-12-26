//! `RopeConstraint`: maximum distance between two anchors.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;
    RopeJointBuilder::new(p[0])
        .local_anchor1(anchor(spec.frame0))
        .local_anchor2(anchor(spec.frame1))
        .build()
        .into()
}
