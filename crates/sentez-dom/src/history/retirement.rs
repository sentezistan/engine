//! Reclaim only roots whose last parent transition has left editor history.
use super::{History, Op, RedoBranch, Transaction};
use crate::DataModel;
use sentez_types::{InstanceId, Variant};
use std::collections::{HashMap, HashSet};

fn reference(value: &Variant) -> Option<InstanceId> {
    match value {
        Variant::Ref(id) => *id,
        _ => None,
    }
}

impl Transaction {
    fn protect(&self, keep: &mut HashSet<InstanceId>) {
        if let Some((before, after)) = &self.selection {
            keep.extend(before.iter().chain(after).copied());
        }
        for op in &self.ops {
            match op {
                Op::SetParent { id, old, new, .. } => {
                    keep.insert(*id);
                    keep.extend(old.iter().chain(new).copied());
                }
                Op::SetProperty { id, old, new, .. } => {
                    keep.insert(*id);
                    keep.extend(old.iter().chain([new]).filter_map(reference));
                }
                Op::Attribute { id, old, new, .. } => {
                    keep.insert(*id);
                    keep.extend(old.iter().chain(new).filter_map(reference));
                }
                Op::Tag { id, .. } => {
                    keep.insert(*id);
                }
            }
        }
    }
}

impl History {
    pub(super) fn retire(&mut self, step: &Transaction, undone: bool) {
        for op in &step.ops {
            if let Op::SetParent { id, old, new, .. } = op {
                if (if undone { old } else { new }).is_none() && self.retired.insert(*id) {
                    self.new_retired += 1;
                }
            }
        }
    }

    /// A committed gesture supersedes the redo branch saved on its first change.
    pub fn discard_branch(&mut self, branch: RedoBranch) {
        for step in branch.0 {
            self.retire(&step, true);
        }
    }

    pub(super) fn discard_redo(&mut self) {
        let branch = self.suspend_redo();
        self.discard_branch(branch);
    }

    /// Batch the scan and preserve every candidate reachable from outside its detached group.
    pub fn collect_detached(
        &mut self,
        dm: &mut DataModel,
        protected: impl IntoIterator<Item = InstanceId>,
        batch: usize,
    ) {
        if self.new_retired < batch || self.retired.is_empty() {
            return;
        }
        self.new_retired = 0;
        self.retired
            .retain(|&id| id != dm.root() && dm.exists(id) && dm.parent(id).is_none());
        if self.retired.is_empty() {
            return;
        }
        let mut owners = HashMap::new();
        for &root in &self.retired {
            owners.insert(root, root);
            owners.extend(dm.descendants(root).into_iter().map(|id| (id, root)));
        }
        let mut keep: HashSet<_> = protected.into_iter().collect();
        for transaction in self.undo.iter().chain(&self.redo) {
            transaction.protect(&mut keep);
        }
        let mut edges: HashMap<InstanceId, Vec<InstanceId>> = HashMap::new();
        for object in dm.instances() {
            let source = owners.get(&object.id).copied();
            if source.is_some()
                && (!object.preserved.nodes.is_empty()
                    || !object.preserved.props.is_empty()
                    || !object.preserved.refs.is_empty())
            {
                keep.insert(object.id);
            }
            for target in object
                .props
                .values()
                .chain(object.attributes.values())
                .chain(object.preserved.props.values())
                .filter_map(reference)
            {
                if let Some(&root) = owners.get(&target) {
                    if let Some(source) = source {
                        if source != root {
                            edges.entry(source).or_default().push(root);
                        }
                    } else {
                        keep.insert(root);
                    }
                }
            }
            let mut nodes: Vec<_> = object.preserved.nodes.iter().collect();
            while let Some(node) = nodes.pop() {
                keep.extend(
                    node.props
                        .values()
                        .chain(node.attributes.values())
                        .filter_map(reference),
                );
                nodes.extend(&node.children);
            }
        }
        let mut pending: Vec<_> = keep
            .iter()
            .filter_map(|id| owners.get(id).copied())
            .collect();
        let mut live = HashSet::new();
        while let Some(root) = pending.pop() {
            if live.insert(root) {
                if let Some(targets) = edges.remove(&root) {
                    pending.extend(targets);
                }
            }
        }
        self.retired.retain(|root| {
            if live.contains(root) {
                return true;
            }
            dm.destroy(*root);
            false
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::names as n;

    #[test]
    fn detached_subtree_survives_live_history_clipboard_and_scene_references() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service(n::Workspace).unwrap();
        let root = dm.create(n::Folder).unwrap();
        let child = dm.create(n::Part).unwrap();
        let link = dm.create(n::ObjectValue).unwrap();
        dm.set_parent(link, Some(ws)).unwrap();
        dm.set_parent(root, Some(ws)).unwrap();
        dm.set_parent(child, Some(root)).unwrap();
        dm.begin_recording();
        dm.set_parent(root, None).unwrap();
        let mut h = History::default();
        h.commit("delete", dm.end_recording());
        h.collect_detached(&mut dm, [], 0);
        assert!(dm.exists(root));
        h.trim(0);
        h.collect_detached(&mut dm, [child], 0);
        assert!(dm.exists(child));
        dm.set_property(link, n::Value, Variant::Ref(Some(child)))
            .unwrap();
        h.collect_detached(&mut dm, [], 0);
        assert!(dm.exists(child));
        dm.begin_recording();
        dm.set_property(link, n::Value, Variant::Ref(None)).unwrap();
        h.commit("unlink", dm.end_recording());
        h.collect_detached(&mut dm, [], 0);
        assert!(dm.exists(child));
        h.trim(0);
        h.collect_detached(&mut dm, [], 0);
        assert!(!dm.exists(root) && !dm.exists(child) && dm.exists(link));
    }

    #[test]
    fn cancelled_insertion_can_be_collected() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service(n::Workspace).unwrap();
        let part = dm.create(n::Part).unwrap();
        let mut history = History::default();
        dm.begin_recording();
        dm.set_parent(part, Some(ws)).unwrap();
        history.commit("insert", dm.end_recording());
        assert!(history.cancel_last(&mut dm));
        history.collect_detached(&mut dm, [], 1);
        assert!(!dm.exists(part));
    }

    #[test]
    fn discarded_redo_reclaims_only_undone_insertions() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service(n::Workspace).unwrap();
        let part = dm.create(n::Part).unwrap();
        let unrelated = dm.create(n::Part).unwrap();
        let mut h = History::default();
        dm.begin_recording();
        dm.set_parent(part, Some(ws)).unwrap();
        h.commit("insert", dm.end_recording());
        assert!(h.undo(&mut dm));
        h.collect_detached(&mut dm, [], 0);
        assert!(dm.exists(part));
        h.discard_redo();
        h.collect_detached(&mut dm, [], 1);
        assert!(!dm.exists(part) && dm.exists(unrelated));
    }
}
