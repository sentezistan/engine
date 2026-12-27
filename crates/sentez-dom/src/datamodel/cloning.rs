use super::*;
use std::collections::BTreeMap;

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
        let mut keys = BTreeMap::new();
        let mut pending = roots.to_vec();
        while let Some(id) = pending.pop() {
            let inst = &self.instances[&id];
            if self.is_archivable(id) {
                pending.extend(&inst.children);
                if let Some(key) = inst.preserved.key {
                    keys.insert(key, 0);
                }
                collect_keys(&inst.preserved.nodes, &mut keys);
            }
        }
        if !keys.is_empty() {
            let mut next = self.max_preserved_key();
            for key in keys.values_mut() {
                next = next.checked_add(1).ok_or(roots[0])?;
                *key = next;
            }
        }
        let mut map = HashMap::new();
        let copies = roots
            .iter()
            .map(|&id| self.clone_rec(id, &mut map).ok_or(id))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for &new in map.values() {
            if let Some(inst) = self.instances.get_mut(&new) {
                let kept = &mut inst.preserved;
                kept.key = kept.key.map(|k| keys[&k]);
                for key in kept.refs.values_mut() {
                    *key = keys.get(key).copied().unwrap_or(*key);
                }
                remap_nodes(&mut kept.nodes, &keys, &mut kept.max_key);
                for v in inst.props.values_mut().chain(kept.props.values_mut()) {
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
        copy.preserved = src.preserved;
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

fn collect_keys(nodes: &[crate::PreservedNode], keys: &mut BTreeMap<u64, u64>) {
    for node in nodes {
        if let Some(key) = node.key {
            keys.insert(key.0, 0);
        }
        collect_keys(&node.children, keys);
    }
}

fn remap_nodes(nodes: &mut [crate::PreservedNode], keys: &BTreeMap<u64, u64>, max: &mut u64) {
    for node in nodes {
        if let Some(key) = &mut node.key {
            key.0 = keys[&key.0];
            *max = (*max).max(key.0);
        }
        for value in node.props.values_mut() {
            if let Variant::Ref(Some(key)) = value {
                key.0 = keys.get(&key.0).copied().unwrap_or(key.0);
            }
        }
        remap_nodes(&mut node.children, keys, max);
    }
}
