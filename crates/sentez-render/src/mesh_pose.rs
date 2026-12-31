//! Mesh-space transforms shared by imported and built-in assets.
use crate::mesh_part::{asset_for, MeshSource};
use crate::skinned::SkinnedAsset;
use sentez_dom::DataModel;
use sentez_types::{
    glam::{Mat4, Quat, Vec3},
    names as n, InstanceId, Variant,
};
use std::{path::Path, sync::Arc};

/// Per-axis studs per model unit, from the mesh object's `Size` against the bind-pose extent.
pub(crate) fn scale_of(asset: &SkinnedAsset, size: Vec3) -> Vec3 {
    // A flat bind pose has no extent on one axis; leave that axis unscaled.
    let extent = asset.bind_max - asset.bind_min;
    Vec3::select(
        extent.cmpgt(Vec3::splat(f32::EPSILON)),
        size / extent,
        Vec3::ONE,
    )
}

pub(crate) struct Posed {
    pub(crate) asset: Arc<SkinnedAsset>,
    pub(crate) origin: Mat4,
    pub(crate) locals: Vec<sentez_import::Trs>,
    pub(crate) facing: f32,
}

pub(crate) fn posed(dm: &DataModel, id: InstanceId, assets: Option<&Path>) -> Option<Posed> {
    pose_model(dm, id, asset_for(dm, id, assets)?)
}

pub(crate) fn pose_model(
    dm: &DataModel,
    id: InstanceId,
    MeshSource { asset, facing }: MeshSource,
) -> Option<Posed> {
    let cf = dm.property(id, n::CFrame)?.as_cframe()?;
    let size = dm.property(id, n::Size)?.as_vector3()?.to_glam();
    let scale = scale_of(&asset, size);
    let origin = Mat4::from(cf.to_affine())
        * Mat4::from_rotation_y(facing)
        * Mat4::from_scale(scale)
        * Mat4::from_translation(-Vec3::Y * (asset.bind_min.y + asset.bind_max.y) / 2.0);
    let mut locals = asset.rest_locals().to_vec();
    if asset.rigid || dm.children(id).is_empty() {
        return Some(Posed {
            asset,
            origin,
            locals,
            facing,
        });
    }
    for bone in dm.descendants(id) {
        if !dm.is_a(bone, n::Bone) {
            continue;
        }
        if let (Some(i), Some(Variant::CFrame(delta))) = (
            asset.node_index(dm.name(bone)),
            dm.property(bone, n::Transform),
        ) {
            let edit = dm
                .property(bone, n::CFrame)
                .and_then(|v| v.as_cframe())
                .unwrap_or_default();
            let delta = edit.mul_cframe(delta);
            if delta.position != sentez_types::Vector3::ZERO {
                let global = asset.node_world(i, &locals);
                let parent = global * locals[i].matrix().inverse();
                let inv = (origin * parent).inverse();
                let direction = Quat::from_rotation_y(facing)
                    * global.to_scale_rotation_translation().1
                    * delta.position.to_glam();
                let shift = inv.transform_vector3(direction);
                if shift.is_finite() {
                    locals[i].translation += shift;
                }
            }
            locals[i].rotation *= Quat::from_mat3(&delta.rotation);
        }
    }
    Some(Posed {
        asset,
        origin,
        locals,
        facing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_mesh_is_centered_and_has_a_unique_key() {
        let build = || {
            crate::mesh_part::prepare_mesh("test.obj", b"v 1 2 3\nv 5 2 3\nv 1 4 3\nf 1 2 3\n")
                .unwrap()
        };
        let a = build();
        assert_eq!(a.bind_max, Vec3::new(2., 1., 0.));
        assert_eq!(a.bind_min, -a.bind_max);
        assert_eq!(a.triangle_count(), 1);
        assert_ne!(a.key, build().key);
    }

    #[test]
    fn flat_mesh_leaves_the_missing_axis_unscaled() {
        let mesh =
            crate::mesh_part::prepare_mesh("flat.obj", b"v 0 0 0\nv 2 0 0\nv 0 4 0\nf 1 2 3\n")
                .unwrap();
        assert_eq!(scale_of(&mesh, Vec3::splat(8.)), Vec3::new(4., 2., 1.));
    }
}
