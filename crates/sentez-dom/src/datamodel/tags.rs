use super::*;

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
            self.push_event(DomEvent::TagChanged {
                id,
                tag: tag.into(),
                present,
            });
        }
    }

    pub fn has_tag(&self, id: InstanceId, tag: &str) -> bool {
        self.instances
            .get(&id)
            .is_some_and(|i| i.tags.contains(tag))
    }

    /// `CollectionService:GetTagged(tag)`.
    pub fn tagged(&self, tag: &str) -> Vec<InstanceId> {
        let mut v: Vec<_> = self
            .instances
            .values()
            .filter(|i| i.tags.contains(tag) && self.is_descendant_of(i.id, self.root()))
            .map(|i| i.id)
            .collect();
        v.sort();
        v
    }
}
