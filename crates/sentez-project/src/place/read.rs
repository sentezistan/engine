use super::*;
use sentez_dom::DomError;

/// Inserts a model file under `parent` and returns the new top-level instances.
pub fn import_model(
    dm: &mut DataModel,
    json: &str,
    parent: InstanceId,
) -> Result<(Vec<InstanceId>, Vec<String>), ProjectError> {
    let file: PlaceFile = serde_json::from_str(json)?;
    if file.format != MODEL_FORMAT {
        return Err(ProjectError::Other(sentez_types::text::fill(
            "project_read.not_a_file",
            &[&MODEL_FORMAT],
        )));
    }
    if file.version > VERSION {
        return Err(ProjectError::Version(file.version));
    }
    let mut keys = std::collections::HashSet::new();
    let mut children = file.children;
    let offset = dm.max_preserved_key();
    if children.iter().any(|n| max_key(n) > u64::MAX - offset) {
        return Err(ProjectError::Other(sentez_types::text::get("project_read.keys_exhausted").into()));
    }
    offset_keys(&mut children, offset);
    let mut pending: Vec<_> = children.iter().collect();
    while let Some(node) = pending.pop() {
        if dm.db().is_service(&node.class) {
            return Err(ProjectError::ServiceInModel(node.class.clone()));
        }
        if let Some(key) = node.key {
            if !keys.insert(key) {
                return Err(ProjectError::Json(serde::de::Error::duplicate_field(
                    stringify!(key),
                )));
            }
        }
        pending.extend(&node.children);
    }
    let before: std::collections::HashSet<_> = dm.children(parent).iter().copied().collect();
    let mut warnings = Vec::new();
    restore(dm, children, parent, false, &mut warnings);
    let created = dm
        .children(parent)
        .iter()
        .copied()
        .filter(|c| !before.contains(c))
        .collect();
    Ok((created, warnings))
}

pub(super) fn restore(
    dm: &mut DataModel,
    nodes: Vec<Node>,
    parent: InstanceId,
    place: bool,
    warnings: &mut Vec<String>,
) {
    let mut links = Links::default();
    if place {
        links.keys.insert(InstanceId(0), parent);
    }
    for node in nodes {
        build(dm, node, parent, warnings, &mut links);
    }
    for (id, name, key) in std::mem::take(&mut links.pending) {
        let target = links.keys.get(&key).copied();
        if target.is_none() {
            warnings.push(format!("unresolved {id}.{name}: {key}"));
        }
        let result = dm.set_property(id, &name, Variant::Ref(target));
        let unknown = matches!(result, Err(DomError::UnknownMember(..)));
        if let Err(e) = result {
            warnings.push(format!("{id}.{name}: {e}"));
        }
        links.kept |= unknown;
        if let Some(kept) = dm.preserved_mut(id) {
            match target {
                None if links.kept => {
                    kept.refs.insert(name, key.0);
                }
                Some(target) if unknown => {
                    kept.props.insert(name, Variant::Ref(Some(target)));
                }
                _ => {}
            }
        }
    }
    if links.kept {
        for (key, id) in links.keys {
            if let Some(kept) = dm.preserved_mut(id).filter(|_| key.0 != 0) {
                kept.key = Some(key.0);
            }
        }
    }
}

fn max_key(node: &Node) -> u64 {
    let own = node.key.map_or(0, |k| k.0);
    let refs = node.props.values().filter_map(|v| match v {
        Variant::Ref(Some(k)) => Some(k.0),
        _ => None,
    });
    let children = node.children.iter().map(max_key);
    refs.chain(children).fold(own, u64::max)
}

/// Moves every key of a model file past the keys the destination already depends on.
fn offset_keys(nodes: &mut [Node], offset: u64) {
    for node in nodes {
        if let Some(key) = &mut node.key {
            key.0 = key.0.saturating_add(offset);
        }
        for value in node.props.values_mut() {
            if let Variant::Ref(Some(key)) = value {
                key.0 = key.0.saturating_add(offset);
            }
        }
        offset_keys(&mut node.children, offset);
    }
}

pub(super) fn build(
    dm: &mut DataModel,
    node: Node,
    parent: InstanceId,
    warnings: &mut Vec<String>,
    links: &mut Links,
) {
    let created = if dm.db().is_service(&node.class) {
        dm.get_service(&node.class)
    } else {
        dm.create_unchecked(&node.class)
            .and_then(|id| dm.set_parent(id, Some(parent)).map(|_| id))
    };
    let Ok(id) = created else {
        fn classes<'a>(node: &'a Node, found: &mut Vec<&'a str>) {
            found.push(&node.class);
            node.children.iter().for_each(|c| classes(c, found));
        }
        let mut found = Vec::new();
        classes(&node, &mut found);
        warnings.push(sentez_types::text::fill(
            "project_read.kept_unsupported_class",
            &[&found.join(" → ")],
        ));
        links.kept = true;
        let largest = max_key(&node);
        if let Some(kept) = dm.preserved_mut(parent) {
            kept.nodes.push(node);
            kept.max_key = kept.max_key.max(largest);
        }
        return;
    };
    if let Some(key) = node.key {
        links.keys.entry(key).or_insert(id);
    }
    for (k, v) in node.props {
        if let Variant::Ref(Some(key)) = v {
            links.pending.push((id, k, key));
            continue;
        }
        if let Err(e) = dm.set_property(id, &k, v.clone()) {
            warnings.push(format!("{}.{k}: {e}", node.class));
            if matches!(e, DomError::UnknownMember(..)) {
                links.kept = true;
                if let Some(kept) = dm.preserved_mut(id) {
                    kept.props.insert(k, v);
                }
            }
        }
    }
    for (k, v) in node.attributes {
        dm.set_attribute(id, &k, Some(v));
    }
    for t in node.tags {
        dm.add_tag(id, &t);
    }
    for child in node.children {
        build(dm, child, id, warnings, links);
    }
}

/// Loads a place; non-fatal problems (unknown classes/properties from newer files) are returned.
pub fn from_json(db: Arc<ClassDb>, json: &str) -> Result<(DataModel, Vec<String>), ProjectError> {
    let file: PlaceFile = serde_json::from_str(json)?;
    if file.format != FORMAT {
        return Err(ProjectError::Other(sentez_types::text::fill(
            "project_read.not_a_file",
            &[&FORMAT],
        )));
    }
    if file.version > VERSION {
        return Err(ProjectError::Version(file.version));
    }
    let mut dm = DataModel::empty(db);
    let root = dm.root();
    let mut warnings = Vec::new();
    for (k, v) in file.metadata {
        dm.set_metadata(&k, Some(v));
    }
    restore(&mut dm, file.children, root, true, &mut warnings);
    dm.drain_events();
    Ok((dm, warnings))
}

pub fn load(
    db: Arc<ClassDb>,
    path: &std::path::Path,
) -> Result<(DataModel, Vec<String>), ProjectError> {
    from_json(db, &std::fs::read_to_string(path)?)
}
