//! Kinematic joint following and the grip a character holds its `Tool` with.
//!
//! Parts of a controlled character are kinematic, so the solver never moves them; joints inside a
//! character (and constraints on animated bones) are resolved here after animation.

use crate::shared::Shared;
use sentez_dom::DataModel;
use sentez_types::{names as n, CFrame, InstanceId, Variant, Vector3};
use serde::Deserialize;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

/// Resolves the animated world frame of a `Bone`; supplied by the host that owns mesh data.
pub type BonePose = Box<dyn Fn(&DataModel, InstanceId) -> Option<CFrame>>;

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
    toml::from_str::<File>(include_str!("../../../data/config/player/player.toml"))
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

struct Held {
    character: InstanceId,
    made: Vec<InstanceId>,
}

/// Joint and tool bookkeeping of one runtime.
#[derive(Default)]
pub struct JointWorld {
    pose: Option<Rc<BonePose>>,
    scanned: Option<u64>,
    tools: Vec<InstanceId>,
    joints: Vec<InstanceId>,
    held: HashMap<InstanceId, Held>,
}

impl JointWorld {
    pub fn set_pose(&mut self, pose: BonePose) {
        self.pose = Some(Rc::new(pose));
    }

    fn rescan(&mut self, dm: &DataModel) {
        if let Some(revision) = self.scanned {
            if dm
                .changes_since(revision)
                .is_some_and(|c| c.structure.is_empty())
            {
                self.scanned = Some(dm.revision());
                return;
            }
        }
        self.tools.clear();
        self.joints.clear();
        if let Some(workspace) = dm.find_service(n::Workspace) {
            for id in dm.descendants(workspace) {
                if dm.is_a(id, n::Tool) {
                    self.tools.push(id);
                } else if dm.is_a(id, n::RigidConstraint)
                    || dm.is_a(id, n::Weld)
                    || dm.is_a(id, n::Motor6D)
                {
                    self.joints.push(id);
                }
            }
        }
        self.scanned = Some(dm.revision());
    }
}

fn reference(dm: &DataModel, id: InstanceId, prop: &str) -> Option<InstanceId> {
    match dm.property(id, prop)? {
        Variant::Ref(Some(target)) if dm.exists(target) => Some(target),
        _ => None,
    }
}

fn cframe(dm: &DataModel, id: InstanceId, prop: &str) -> CFrame {
    dm.property(id, prop)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

fn flag(dm: &DataModel, id: InstanceId, prop: &str) -> Option<bool> {
    dm.property(id, prop).and_then(|v| v.as_bool())
}

fn humanoid(dm: &DataModel, model: InstanceId) -> Option<InstanceId> {
    dm.find_first_child_of_class(model, n::Humanoid)
}

fn in_character(dm: &DataModel, mut id: InstanceId) -> bool {
    while let Some(parent) = dm.parent(id) {
        if humanoid(dm, parent).is_some() {
            return true;
        }
        id = parent;
    }
    false
}

fn can_hold(dm: &DataModel, character: InstanceId) -> bool {
    let Some(h) = humanoid(dm, character) else {
        return false;
    };
    let dead = dm
        .property(h, n::Health)
        .and_then(|v| v.as_f64())
        .is_some_and(|health| health <= 0.0);
    !dead || flag(dm, h, n::BreakJointsOnDeath) == Some(false)
}

fn create(dm: &mut DataModel, class: &str, name: &str, parent: InstanceId) -> Option<InstanceId> {
    let id = dm.create_unchecked(class).ok()?;
    dm.set_property(id, n::Name, Variant::String(name.to_owned()))
        .ok()?;
    dm.set_parent(id, Some(parent)).ok()?;
    Some(id)
}

fn set(dm: &mut DataModel, id: InstanceId, prop: &str, value: Variant) {
    let _ = dm.set_property(id, prop, value);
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
fn hold(world: &mut JointWorld, dm: &mut DataModel) {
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

/// Moves `root` to `target` along with every part welded to it.
fn place(dm: &mut DataModel, joints: &[InstanceId], root: InstanceId, target: CFrame) {
    let old = cframe(dm, root, n::CFrame);
    if old == target {
        return;
    }
    let delta = target.mul_cframe(old.inverse());
    set(dm, root, n::CFrame, Variant::CFrame(target));
    let Some(tool) = dm.parent(root).filter(|&p| dm.is_a(p, n::Tool)) else {
        return;
    };
    // Parts of a multi-part tool stay rigid with the handle.
    for id in dm.descendants(tool) {
        let jointed = joints
            .iter()
            .any(|&j| reference(dm, j, n::Part1) == Some(id));
        if id != root && !jointed && dm.is_a(id, n::BasePart) {
            let moved = delta.mul_cframe(cframe(dm, id, n::CFrame));
            set(dm, id, n::CFrame, Variant::CFrame(moved));
        }
    }
}

fn follow(world: &JointWorld, dm: &mut DataModel) {
    for &joint in &world.joints {
        if !dm.exists(joint) || flag(dm, joint, n::Enabled) == Some(false) {
            continue;
        }
        let target = if dm.is_a(joint, n::RigidConstraint) {
            constraint_target(world, dm, joint)
        } else {
            let (Some(p0), Some(p1)) = (
                reference(dm, joint, n::Part0),
                reference(dm, joint, n::Part1),
            ) else {
                continue;
            };
            in_character(dm, p1).then(|| {
                let c0 = cframe(dm, joint, n::C0);
                let c1 = cframe(dm, joint, n::C1);
                (
                    p1,
                    cframe(dm, p0, n::CFrame)
                        .mul_cframe(c0)
                        .mul_cframe(c1.inverse()),
                )
            })
        };
        if let Some((part, target)) = target {
            if flag(dm, part, n::Anchored) != Some(true) {
                place(dm, &world.joints, part, target);
            }
        }
    }
}

fn constraint_target(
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

/// Brings grips and followed parts up to date with the current pose.
pub(crate) fn step(shared: &Rc<Shared>) {
    if shared.mode.get() == crate::RunMode::Edit {
        return;
    }
    let mut world = shared.joints.borrow_mut();
    let mut dm = shared.dm.borrow_mut();
    world.rescan(&dm);
    hold(&mut world, &mut dm);
    world.rescan(&dm);
    follow(&world, &mut dm);
}
