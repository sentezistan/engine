use super::*;
fn character_model(shared: &Shared, animator: InstanceId) -> Option<InstanceId> {
    shared
        .dm
        .borrow()
        .find_first_ancestor_which_is_a(animator, n::Model)
}

fn to_cframe(p: &Pose) -> CFrame {
    CFrame {
        position: Vector3::from_glam(p.position),
        rotation: Mat3::from_quat(p.rotation),
    }
}

pub(super) fn write_bones(shared: &Rc<Shared>, animator: InstanceId, state: &mut AnimatorState) {
    let poses = state.anim.evaluate();
    let Some(model) = character_model(shared, animator) else {
        return;
    };
    let mut dm = shared.dm.borrow_mut();
    let mut now = HashSet::new();
    for bone in dm.descendants(model) {
        if !dm.is_a(bone, n::Bone) {
            continue;
        }
        let Some(pose) = poses.get(dm.name(bone)) else {
            continue;
        };
        now.insert(bone);
        let _ = dm.set_property(bone, n::Transform, Variant::CFrame(to_cframe(pose)));
    }
    let rest = to_cframe(&Pose {
        rotation: Quat::IDENTITY,
        position: Default::default(),
    });
    for bone in state.written.difference(&now) {
        if dm.exists(*bone) {
            let _ = dm.set_property(*bone, n::Transform, Variant::CFrame(rest));
        }
    }
    state.written = now;
}
