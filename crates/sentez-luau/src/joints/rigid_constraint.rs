//! `RigidConstraint`: where the constrained part follows a bone or character attachment.

use super::*;

pub(super) fn target(
    world: &JointWorld,
    dm: &DataModel,
    joint: InstanceId,
) -> Option<(InstanceId, CFrame)> {
    let a0 = reference(dm, joint, n::Attachment0)?;
    let a1 = reference(dm, joint, n::Attachment1)?;
    let (part, offset) = sentez_dom::attachment::in_part(dm, a1)?;
    let mut relative = CFrame::IDENTITY;
    let mut at = a0;
    let from = loop {
        if dm.is_a(at, n::Bone) {
            if let Some(pose) = world.pose.as_ref().and_then(|resolve| resolve(dm, at)) {
                break pose.mul_cframe(relative);
            }
        }
        if dm.is_a(at, n::BasePart) {
            if !in_character(dm, part) {
                return None;
            }
            break cframe(dm, at, n::CFrame).mul_cframe(relative);
        }
        if dm.is_a(at, n::Attachment) {
            relative = sentez_dom::attachment::local(dm, at, true)?.mul_cframe(relative)
        }
        at = dm.parent(at)?;
    };
    Some((part, from.mul_cframe(offset.inverse())))
}
