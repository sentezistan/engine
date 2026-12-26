//! `MeshPart`: the skinned asset its `MeshId` names.

use std::path::Path;
use std::sync::Arc;

use crate::character::{project_asset, ASSET};
use crate::skinned::SkinnedAsset;
use sentez_dom::character::RIG;
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId};

/// The skinned asset behind a `MeshPart`'s `MeshId`, decided by the file's own skin data.
/// The flag says whether it is the embedded default character.
pub(crate) fn asset_for(
    dm: &DataModel,
    id: InstanceId,
    assets: Option<&Path>,
) -> Option<(Arc<SkinnedAsset>, bool)> {
    if !dm.is_a(id, n::MeshPart) {
        return None;
    }
    let content = dm.property(id, n::MeshId)?;
    let content = content.as_str()?;
    if content == RIG.source {
        return Some((ASSET.as_ref().ok()?.clone(), true));
    }
    Some((project_asset(content, assets)?, false))
}
