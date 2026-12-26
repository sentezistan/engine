//! `MeshPart`: whether an instance is drawn as a skinned mesh.

use sentez_types::{names as n, InstanceId};

use crate::DataModel;

/// The skinned mesh object the renderer draws for this instance, if it is one.
pub fn skinned_mesh(dm: &DataModel, id: InstanceId) -> bool {
    dm.is_a(id, n::MeshPart)
        && dm
            .property(id, n::HasSkinnedMesh)
            .and_then(|v| v.as_bool())
            .unwrap_or_default()
}
