//! Cylindrical joints leave translation and rotation free on X.

use super::*;

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let mut mask = JointAxesMask::LIN_Y | JointAxesMask::LIN_Z;
    if !spec.inclined() {
        mask |= JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
    }
    GenericJointBuilder::new(mask)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1))
        .build()
}

impl JointSpec {
    pub(super) fn inclined(&self) -> bool {
        self.kind == JointKind::Cylindrical && self.params[0] != 0.
    }

    /// Rapier shares one joint frame across axes. Split off rotation only
    /// when the wheel axis differs from the suspension travel axis.
    pub(crate) fn rotation_joint(&self, gain: Real) -> Option<GenericJoint> {
        if !self.inclined() {
            return None;
        }
        let mut frame = iso(self.frame0);
        frame.rotation *=
            rapier3d::na::UnitQuaternion::from_axis_angle(&Vector::z_axis(), self.params[0]);
        let mut joint = GenericJointBuilder::new(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
            .local_frame1(frame)
            .local_frame2(iso(self.frame1))
            .build();
        for drive in &self.drives {
            if drive.axis == JointAxis::AngX {
                drive.apply(&mut joint, gain);
            }
        }
        Some(joint)
    }
}
