//! The grip a character holds its `Tool` with.

use super::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Grip {
    joint: String,
    attachment: String,
    handle: String,
    hand_bone: String,
    hand_parts: Vec<String>,
    bone_position: (f32, f32, f32),
    bone_degrees: (f32, f32, f32),
    part_position: (f32, f32, f32),
    part_degrees: (f32, f32, f32),
}

static GRIP: LazyLock<Grip> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct File {
        grip: Grip,
    }
    toml::from_str::<File>(include_str!("../../../../data/config/player/player.toml"))
        .expect("grip configuration")
        .grip
});

fn offset(position: (f32, f32, f32), degrees: (f32, f32, f32)) -> CFrame {
    let rotation = sentez_types::glam::Mat3::from_euler(
        sentez_types::glam::EulerRot::XYZ,
        degrees.0.to_radians(),
        degrees.1.to_radians(),
        degrees.2.to_radians(),
    );
    CFrame {
        position: Vector3::new(position.0, position.1, position.2),
        rotation,
    }
}

/// Welds `tool`'s handle into the character's hand. Returns what was created.
fn grip(dm: &mut DataModel, tool: InstanceId, character: InstanceId) -> Vec<InstanceId> {
    let cfg = &*GRIP;
    let mut made = Vec::new();
    let Some(handle) = dm
        .children(tool)
        .iter()
        .copied()
        .find(|&c| dm.name(c) == cfg.handle && dm.is_a(c, n::BasePart))
    else {
        return made;
    };
    let grip = cframe(dm, tool, n::Grip);
    let all = dm.descendants(character);
    let in_tool = |dm: &DataModel, id| dm.is_descendant_of(id, tool);
    let part = cfg.hand_parts.iter().find_map(|name| {
        all.iter()
            .copied()
            .find(|&c| dm.name(c) == name && dm.is_a(c, n::BasePart) && !in_tool(dm, c))
    });
    if let Some(hand) = part {
        let c0 = dm
            .children(hand)
            .iter()
            .copied()
            .find(|&c| dm.name(c) == cfg.attachment && dm.is_a(c, n::Attachment))
            .map(|a| cframe(dm, a, n::CFrame))
            .unwrap_or_else(|| offset(cfg.part_position, cfg.part_degrees));
        if let Some(weld) = create(dm, n::Weld, &cfg.joint, hand) {
            set(dm, weld, n::Part0, Variant::Ref(Some(hand)));
            set(dm, weld, n::Part1, Variant::Ref(Some(handle)));
            set(dm, weld, n::C0, Variant::CFrame(c0));
            set(dm, weld, n::C1, Variant::CFrame(grip));
            made.push(weld);
        }
        return made;
    }
    let existing = all
        .iter()
        .copied()
        .find(|&c| dm.name(c) == cfg.attachment && dm.is_a(c, n::Attachment) && !in_tool(dm, c));
    let hand = match existing {
        Some(attachment) => attachment,
        None => {
            let Some(bone) = all
                .iter()
                .copied()
                .find(|&c| dm.name(c) == cfg.hand_bone && dm.is_a(c, n::Bone))
            else {
                return made;
            };
            let Some(attachment) = create(dm, n::Attachment, &cfg.attachment, bone) else {
                return made;
            };
            let cf = offset(cfg.bone_position, cfg.bone_degrees);
            set(dm, attachment, n::CFrame, Variant::CFrame(cf));
            made.push(attachment);
            attachment
        }
    };
    let Some(held) = create(dm, n::Attachment, &cfg.attachment, handle) else {
        return made;
    };
    set(dm, held, n::CFrame, Variant::CFrame(grip));
    made.push(held);
    if let Some(constraint) = create(dm, n::RigidConstraint, &cfg.joint, character) {
        set(dm, constraint, n::Attachment0, Variant::Ref(Some(hand)));
        set(dm, constraint, n::Attachment1, Variant::Ref(Some(held)));
        made.push(constraint);
    }
    made
}

/// Creates grips for newly held tools and removes those of released ones.
pub(super) fn hold(world: &mut JointWorld, dm: &mut DataModel) {
    let holding = |dm: &DataModel, tool: InstanceId| {
        dm.parent(tool)
            .filter(|&model| dm.is_a(model, n::Model) && can_hold(dm, model))
    };
    let released: Vec<InstanceId> = world
        .held
        .iter()
        .filter(|(&tool, held)| !dm.exists(tool) || holding(dm, tool) != Some(held.character))
        .map(|(&tool, _)| tool)
        .collect();
    for tool in released {
        if let Some(held) = world.held.remove(&tool) {
            for id in held.made {
                if dm.exists(id) {
                    dm.destroy(id);
                }
            }
        }
    }
    for &tool in &world.tools {
        if !dm.exists(tool) || world.held.contains_key(&tool) {
            continue;
        }
        if let Some(character) = holding(dm, tool) {
            // Recorded even when nothing could be made: a grip a script removes stays removed.
            let made = grip(dm, tool, character);
            world.held.insert(tool, Held { character, made });
        }
    }
}
