use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct TagIndex {
    members: BTreeMap<String, BTreeSet<InstanceId>>,
}

impl TagIndex {
    fn update(&mut self, id: InstanceId, tag: &str, present: bool) -> DomEvent {
        if present {
            self.members.entry(tag.to_owned()).or_default().insert(id);
        } else if let Some(ids) = self.members.get_mut(tag) {
            ids.remove(&id);
            if ids.is_empty() {
                self.members.remove(tag);
            }
        }
        DomEvent::TagChanged {
            id,
            tag: tag.to_owned(),
            present,
        }
    }
}

impl DataModel {
    pub fn add_tag(&mut self, id: InstanceId, tag: &str) {
        self.set_tag(id, tag, true);
    }

    pub fn remove_tag(&mut self, id: InstanceId, tag: &str) {
        self.set_tag(id, tag, false);
    }

    pub(crate) fn set_tag(&mut self, id: InstanceId, tag: &str, present: bool) {
        let Some(inst) = self.instances.get_mut(&id) else {
            return;
        };
        let changed = if present {
            inst.tags.insert(tag.into())
        } else {
            inst.tags.remove(tag)
        };
        if changed {
            if let Some(rec) = &mut self.recording {
                rec.push(Op::Tag {
                    id,
                    tag: tag.into(),
                    present,
                });
            }
            self.record_change(Change::Other);
            if self.is_descendant_of(id, self.root) {
                self.events.push(self.tag_index.update(id, tag, present));
            } else {
                self.events.push(DomEvent::DetachedTagChanged { id });
            }
        }
    }

    /// Reparenting already recorded the structural change in the journal.
    pub(super) fn update_subtree_tags(&mut self, subtree: &[InstanceId], attached: bool) {
        for &id in subtree {
            for tag in &self.instances[&id].tags {
                self.events.push(self.tag_index.update(id, tag, attached));
            }
        }
    }

    pub fn has_tag(&self, id: InstanceId, tag: &str) -> bool {
        self.instances
            .get(&id)
            .is_some_and(|i| i.tags.contains(tag))
    }

    /// `CollectionService:GetTagged(tag)`.
    pub fn tagged(&self, tag: &str) -> Vec<InstanceId> {
        self.tag_index
            .members
            .get(tag)
            .map(|ids| ids.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Sorted tags with at least one instance in the game.
    pub fn all_tags(&self) -> Vec<String> {
        self.tag_index.members.keys().cloned().collect()
    }
}
