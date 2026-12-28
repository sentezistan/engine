//! Kinematic joint following, shared by `JointInstance` classes and `RigidConstraint`.
//!
//! Parts of a controlled character are kinematic, so the solver never moves them; joints inside a
//! character (and constraints on animated bones) are resolved here after animation.

mod rigid_constraint;
mod tool;

use crate::shared::Shared;
use sentez_dom::DataModel;
use sentez_types::{names as n, CFrame, InstanceId, Variant, Vector3};
use std::collections::HashMap;
use std::rc::Rc;

/// Resolves the animated world frame of a `Bone`; supplied by the host that owns mesh data.
pub type BonePose = Box<dyn Fn(&DataModel, InstanceId) -> Option<CFrame>>;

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
            if dm.structure_preserved_since(revision, |id| {
                dm.children(id).is_empty() && dm.is_a(id, n::BasePart)
            }) {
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
            rigid_constraint::target(world, dm, joint)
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

/// Brings grips and followed parts up to date with the current pose.
pub(crate) fn step(shared: &Rc<Shared>) {
    if shared.mode.get() == crate::RunMode::Edit {
        return;
    }
    let mut world = shared.joints.borrow_mut();
    let mut dm = shared.dm.borrow_mut();
    world.rescan(&dm);
    tool::hold(&mut world, &mut dm);
    world.rescan(&dm);
    follow(&world, &mut dm);
}
