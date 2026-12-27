use super::*;
use std::collections::HashSet;

/// Check the actual writer before treating load warnings as lossless.
pub fn retains_source(dm: &DataModel, path: &Path) -> bool {
    fn contains_nodes(original: Vec<Node>, mut written: Vec<Node>) -> bool {
        if original.len() != written.len() {
            return false;
        }
        for node in original.into_iter().rev() {
            let Some(index) = written
                .iter()
                .rposition(|n| n.class == node.class && (node.key.is_none() || node.key == n.key))
            else {
                return false;
            };
            let saved = written.remove(index);
            if !node
                .props
                .iter()
                .all(|(k, v)| saved.props.get(k) == Some(v))
                || node.attributes != saved.attributes
                || node.tags.len() != saved.tags.len()
                || !node.tags.iter().all(|t| saved.tags.contains(t))
                || !contains_nodes(node.children, saved.children)
            {
                return false;
            }
        }
        true
    }
    let Ok(source) = std::fs::read_to_string(path) else {
        return false;
    };
    let Ok(output) = to_json(dm) else {
        return false;
    };
    let (Ok(before), Ok(after)) = (
        serde_json::from_str::<PlaceFile>(&source),
        serde_json::from_str::<PlaceFile>(&output),
    ) else {
        return false;
    };
    before.metadata == after.metadata && contains_nodes(before.children, after.children)
}

fn forest(dm: &DataModel, roots: &[InstanceId], place: bool) -> Result<Vec<Node>, ProjectError> {
    let ids: Vec<InstanceId> = roots
        .iter()
        .flat_map(|r| std::iter::once(*r).chain(dm.descendants(*r)))
        .collect();
    let mut keys = Keys::new();
    let mut used = HashSet::new();
    if place {
        keys.insert(dm.root(), InstanceId(0));
        used.insert(0);
    }
    // Instances from a file with unsupported content keep their keys, so preserved references hold.
    for id in &ids {
        if let Some(key) = dm.instance(*id).and_then(|i| i.preserved.key) {
            if used.insert(key) {
                keys.insert(*id, InstanceId(key));
            }
        }
    }
    let mut next = dm.max_preserved_key().max(u64::from(place));
    for id in ids {
        if let std::collections::btree_map::Entry::Vacant(entry) = keys.entry(id) {
            next = next
                .checked_add(1)
                .ok_or_else(|| {
                    ProjectError::Other(sentez_types::text::get("project_write.keys_exhausted").into())
                })?;
            used.insert(next);
            entry.insert(InstanceId(next));
        }
    }
    Ok(roots
        .iter()
        .filter_map(|id| to_node(dm, *id, &keys, &mut used))
        .collect())
}

/// Preserved subtrees of `id`. A key already taken (a copied instance) is dropped.
fn preserved_nodes(dm: &DataModel, id: InstanceId, used: &mut HashSet<u64>) -> Vec<Node> {
    fn unique(node: &mut Node, used: &mut HashSet<u64>) {
        if node.key.is_some_and(|k| !used.insert(k.0)) {
            node.key = None;
        }
        node.children.iter_mut().for_each(|c| unique(c, used));
    }
    dm.instance(id)
        .into_iter()
        .flat_map(|inst| inst.preserved.nodes.iter().cloned())
        .map(|mut node| {
            unique(&mut node, used);
            node
        })
        .collect()
}

pub(super) fn to_node(
    dm: &DataModel,
    id: InstanceId,
    keys: &Keys,
    used: &mut HashSet<u64>,
) -> Option<Node> {
    let inst = dm.instance(id)?;
    let saved = |v: &Variant| match v {
        Variant::Unsupported(_) => None,
        Variant::Ref(target) => Some(Variant::Ref(target.and_then(|t| keys.get(&t).copied()))),
        _ => Some(v.clone()),
    };
    let mut props: BTreeMap<String, Variant> = inst
        .props
        .iter()
        .chain(&inst.preserved.props)
        .filter_map(|(k, v)| Some((k.clone(), saved(v)?)))
        .collect();
    for (name, key) in &inst.preserved.refs {
        if matches!(props.get(name), None | Some(Variant::Ref(None))) {
            props.insert(name.clone(), Variant::Ref(Some(InstanceId(*key))));
        }
    }
    let mut children: Vec<Node> = inst
        .children
        .iter()
        .filter_map(|c| to_node(dm, *c, keys, used))
        .collect();
    children.extend(preserved_nodes(dm, id, used));
    Some(Node {
        key: keys.get(&id).copied(),
        class: inst.class.clone(),
        props,
        attributes: inst.attributes.clone(),
        tags: inst.tags.iter().cloned().collect(),
        children,
    })
}

pub fn to_json(dm: &DataModel) -> Result<String, ProjectError> {
    let file = PlaceFile {
        format: FORMAT.into(),
        version: VERSION,
        api_version: dm.db().version.clone(),
        metadata: dm.all_metadata().clone(),
        children: {
            let mut nodes = forest(dm, dm.children(dm.root()), true)?;
            let mut used = HashSet::new();
            let mut stack: Vec<&Node> = nodes.iter().collect();
            while let Some(node) = stack.pop() {
                used.extend(node.key.map(|k| k.0));
                stack.extend(&node.children);
            }
            nodes.extend(preserved_nodes(dm, dm.root(), &mut used));
            nodes
        },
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
        children: forest(dm, &dm.selection_roots(ids), false)?,
    };
    readable(serde_json::to_string_pretty(&file)?)
}
