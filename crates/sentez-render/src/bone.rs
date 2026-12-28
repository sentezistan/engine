//! `Bone`: the world frame the renderer gives it.

use crate::character::{posed, Posed};
use sentez_dom::DataModel;
use sentez_types::glam::{Mat3, Vec3};
use sentez_types::{names as n, CFrame, InstanceId};
use std::path::Path;

/// World frame of an animated `Bone`, as the renderer poses it (mesh scale excluded from rotation).
pub fn bone_world(dm: &DataModel, bone: InstanceId, assets: Option<&Path>) -> Option<CFrame> {
    let mut mesh = dm.parent(bone)?;
    while dm.is_a(mesh, n::Bone) {
        mesh = dm.parent(mesh)?;
    }
    frames(dm, mesh, assets)?.get(&bone).copied()
}

/// Compute a mesh pose once for every visible editor marker.
pub fn frames(
    dm: &DataModel,
    mesh: InstanceId,
    assets: Option<&Path>,
) -> Option<std::collections::HashMap<InstanceId, CFrame>> {
    let Posed {
        asset,
        origin,
        locals,
        facing,
    } = posed(dm, mesh, assets)?;
    let cf = dm.property(mesh, n::CFrame)?.as_cframe()?;
    let mut memo = vec![None; locals.len()];
    let mut result = std::collections::HashMap::new();
    for bone in dm.descendants(mesh) {
        if !dm.is_a(bone, n::Bone) {
            continue;
        }
        let Some(node) = asset.node_index(dm.name(bone)) else {
            continue;
        };
        let global = asset.world_of(node, &locals, &mut memo);
        let turn = global.to_scale_rotation_translation().1;
        result.insert(
            bone,
            CFrame {
                position: sentez_types::Vector3::from_glam(
                    (origin * global).transform_point3(Vec3::ZERO),
                ),
                rotation: cf.rotation * Mat3::from_rotation_y(facing) * Mat3::from_quat(turn),
            },
        );
    }
    Some(result)
}
