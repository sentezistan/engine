//! `RigidConstraint`: where the constrained part follows a bone or character attachment.

use super::*;

pub(super) fn target(
    world: &JointWorld,
    dm: &DataModel,
    joint: InstanceId,
) -> Option<(InstanceId, CFrame)> {
    let a0 = reference(dm, joint, n::Attachment0)?;
    let a1 = reference(dm, joint, n::Attachment1)?;
    let part = dm.parent(a1).filter(|&p| dm.is_a(p, n::BasePart))?;
    let parent = dm.parent(a0)?;
    let bone = |id| {
        let pose = world.pose.as_ref()?;
        pose(dm, id)
    };
    let from = if dm.is_a(a0, n::Bone) {
        bone(a0)?
    } else if dm.is_a(parent, n::Bone) {
        bone(parent)?.mul_cframe(cframe(dm, a0, n::CFrame))
    } else if dm.is_a(parent, n::BasePart) && in_character(dm, part) {
        cframe(dm, parent, n::CFrame).mul_cframe(cframe(dm, a0, n::CFrame))
    } else {
        return None;
    };
    Some((part, from.mul_cframe(cframe(dm, a1, n::CFrame).inverse())))
}
