use super::*;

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
    let mut pending: Vec<_> = file.children.iter().collect();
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
    let before: Vec<InstanceId> = dm.children(parent).to_vec();
    let mut warnings = Vec::new();
    restore(dm, file.children, parent, false, &mut warnings);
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
    for (id, name, key) in links.pending {
        let target = links.keys.get(&key).copied();
        if target.is_none() {
            warnings.push(format!("unresolved {id}.{name}: {key}"));
        }
        if let Err(e) = dm.set_property(id, &name, Variant::Ref(target)) {
            warnings.push(format!("{id}.{name}: {e}"));
        }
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
        fn classes(node: Node, skipped: &mut Vec<String>) {
            skipped.push(node.class);
            for child in node.children {
                classes(child, skipped);
            }
        }
        let mut skipped = Vec::new();
        classes(node, &mut skipped);
        warnings.push(format!("skipped unknown class {}", skipped.join(" → ")));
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
        if let Err(e) = dm.set_property(id, &k, v) {
            warnings.push(format!("{}.{k}: {e}", node.class));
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
