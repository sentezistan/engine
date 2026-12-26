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
    let Posed {
        asset,
        origin,
        locals,
        facing,
    } = posed(dm, mesh, assets)?;
    let node = asset.node_index(dm.name(bone))?;
    let global = asset.node_world(node, &locals);
    let cf = dm.property(mesh, n::CFrame)?.as_cframe()?;
    let turn = global.to_scale_rotation_translation().1;
    Some(CFrame {
        position: sentez_types::Vector3::from_glam((origin * global).transform_point3(Vec3::ZERO)),
        rotation: cf.rotation * Mat3::from_rotation_y(facing) * Mat3::from_quat(turn),
    })
}
