use super::*;

pub(super) fn forest(dm: &DataModel, roots: &[InstanceId], place: bool) -> Vec<Node> {
    let mut keys = Keys::new();
    if place {
        keys.insert(dm.root(), InstanceId(0));
    }
    for root in roots {
        for id in std::iter::once(*root).chain(dm.descendants(*root)) {
            let key = InstanceId(keys.len() as u64 + 1);
            keys.entry(id).or_insert(key);
        }
    }
    roots
        .iter()
        .filter_map(|id| to_node(dm, *id, &keys))
        .collect()
}

pub(super) fn to_node(dm: &DataModel, id: InstanceId, keys: &Keys) -> Option<Node> {
    let inst = dm.instance(id)?;
    let props = inst
        .props
        .iter()
        .filter_map(|(k, v)| {
            Some((
                k.clone(),
                match v {
                    Variant::Unsupported(_) => return None,
                    Variant::Ref(target) => {
                        Variant::Ref(target.and_then(|t| keys.get(&t).copied()))
                    }
                    _ => v.clone(),
                },
            ))
        })
        .collect();
    Some(Node {
        key: keys.get(&id).copied(),
        class: inst.class.clone(),
        props,
        attributes: inst.attributes.clone(),
        tags: inst.tags.iter().cloned().collect(),
        children: inst
            .children
            .iter()
            .filter_map(|c| to_node(dm, *c, keys))
            .collect(),
    })
}

pub fn to_json(dm: &DataModel) -> Result<String, ProjectError> {
    let file = PlaceFile {
        format: FORMAT.into(),
        version: VERSION,
        api_version: dm.db().version.clone(),
        metadata: dm.all_metadata().clone(),
        children: forest(dm, dm.children(dm.root()), true),
    };
    readable(serde_json::to_string_pretty(&file)?)
}

/// Serialises the given instances (with their descendants) as a reusable model file.
pub fn selection_to_json(dm: &DataModel, ids: &[InstanceId]) -> Result<String, ProjectError> {
    let file = PlaceFile {
        format: MODEL_FORMAT.into(),
        version: VERSION,
        api_version: dm.db().version.clone(),
        metadata: BTreeMap::new(),
        children: forest(dm, &dm.selection_roots(ids), false),
    };
    readable(serde_json::to_string_pretty(&file)?)
}
