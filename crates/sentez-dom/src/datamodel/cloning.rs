use super::*;

impl DataModel {
    /// `Instance:Clone()`. Returns `None` if the instance (or root of the clone) is not Archivable.
    pub fn clone_instance(&mut self, id: InstanceId) -> Option<InstanceId> {
        self.clone_forest(&[id]).ok()?.pop()
    }

    /// Clone disjoint roots together. References outside the copied forest keep their targets.
    pub fn clone_forest(
        &mut self,
        roots: &[InstanceId],
    ) -> std::result::Result<Vec<InstanceId>, InstanceId> {
        for &id in roots {
            if !self.exists(id) || !self.is_archivable(id) {
                return Err(id);
            }
        }
        let mut map = HashMap::new();
        let copies = roots
            .iter()
            .map(|&id| self.clone_rec(id, &mut map).ok_or(id))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for &new in map.values() {
            if let Some(inst) = self.instances.get_mut(&new) {
                for v in inst.props.values_mut() {
                    if let Variant::Ref(Some(r)) = v {
                        if let Some(n) = map.get(r) {
                            *r = *n;
                        }
                    }
                }
            }
        }
        Ok(copies)
    }

    pub fn is_archivable(&self, id: InstanceId) -> bool {
        self.property(id, sentez_types::names::Archivable)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    pub(super) fn clone_rec(
        &mut self,
        id: InstanceId,
        map: &mut HashMap<InstanceId, InstanceId>,
    ) -> Option<InstanceId> {
        let src = self.instances.get(&id)?.clone();
        let new_id = InstanceId(self.next_id);
        self.next_id += 1;
        let mut copy = Instance::new(new_id, &src.class);
        copy.props = src.props;
        copy.attributes = src.attributes;
        copy.tags = src.tags;
        self.instances.insert(new_id, copy);
        map.insert(id, new_id);
        for child in src.children {
            if !self.is_archivable(child) {
                continue;
            }
            if let Some(c) = self.clone_rec(child, map) {
                let _ = self.set_parent_raw(c, Some(new_id));
            }
        }
        Some(new_id)
    }
}
