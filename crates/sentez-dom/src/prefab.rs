//! Scene-local templates. Every linked node points at its own source node.
use crate::DataModel;
use sentez_types::{names as n, text, InstanceId, Variant};

pub fn source(dm: &DataModel, id: InstanceId) -> Option<InstanceId> {
    match dm.instance(id)?.props.get(n::PrefabSource)? {
        Variant::Ref(target) => *target,
        _ => None,
    }
}

pub fn nodes(dm: &DataModel, root: InstanceId) -> impl Iterator<Item = InstanceId> {
    std::iter::once(root).chain(dm.descendants(root))
}

pub fn check_tree(dm: &DataModel, root: InstanceId) -> Result<(), String> {
    for id in nodes(dm, root) {
        if !dm.is_archivable(id)
            || source(dm, id).is_some()
            || dm.is_a(id, n::Prefab)
            || dm.class(id).is_none_or(|class| dm.db().is_service(class))
        {
            return Err(text::fill("prefab.invalid_tree", &[&dm.name(id)]));
        }
    }
    Ok(())
}

pub fn template(dm: &DataModel, prefab: InstanceId) -> Result<InstanceId, String> {
    if let [root] = dm.children(prefab) {
        if dm.is_a(prefab, n::Prefab) {
            check_tree(dm, *root)?;
            return Ok(*root);
        }
    }
    Err(text::get("prefab.single_root").into())
}

/// Runtime copies are detached so the caller can configure them before parenting.
pub fn instantiate(dm: &mut DataModel, prefab: InstanceId) -> Result<InstanceId, String> {
    let root = template(dm, prefab)?;
    dm.clone_instance(root)
        .ok_or_else(|| text::get("prefab.single_root").into())
}
