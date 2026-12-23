use super::*;

pub(super) fn attach(
    dm: &mut DataModel,
    id: InstanceId,
    parent: InstanceId,
) -> Result<InstanceId, String> {
    dm.set_parent(id, Some(parent))
        .map(|_| id)
        .map_err(|e| e.to_string())
}

pub(super) fn check_class(dm: &DataModel, id: InstanceId, parent: &str) -> Result<(), String> {
    let class = dm
        .class(id)
        .ok_or_else(|| sentez_dom::DomError::Missing(id).to_string())?;
    if !parenting::allowed(dm.db(), class, parent) {
        return Err(format!(
            "{}: {class}: {parent}",
            config::insert_rules().blocked
        ));
    }
    Ok(())
}

pub(super) fn check_drop(dm: &DataModel, id: InstanceId, parent: InstanceId) -> Result<(), String> {
    if id == parent || dm.is_descendant_of(parent, id) {
        return Err(sentez_dom::DomError::Cycle(id).to_string());
    }
    if parent == dm.root() {
        return Err(config::insert_rules().no_target.clone());
    }
    check_class(
        dm,
        id,
        dm.class(parent)
            .ok_or_else(|| sentez_dom::DomError::Missing(parent).to_string())?,
    )
}

pub fn can_drop(dm: &DataModel, ids: &[InstanceId], parent: InstanceId) -> bool {
    ids.iter().any(|&id| check_drop(dm, id, parent).is_ok())
}
