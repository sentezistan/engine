use super::*;

impl DataModel {
    /// `Instance.new(class)`.
    pub fn create(&mut self, class: &str) -> Result<InstanceId> {
        if self.db.class(class).is_none() {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        if !self.db.is_creatable(class) {
            return Err(DomError::NotCreatable(class.to_owned()));
        }
        self.create_unchecked(class)
    }

    /// Creates any class in the API dump, including services. For loaders and `GetService`.
    pub fn create_unchecked(&mut self, class: &str) -> Result<InstanceId> {
        if self.db.class(class).is_none() {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        let id = InstanceId(self.next_id);
        self.next_id += 1;
        self.instances.insert(id, Instance::new(id, class));
        Ok(id)
    }

    /// `game:GetService(class)`: returns the existing service or creates it under `game`.
    pub fn get_service(&mut self, class: &str) -> Result<InstanceId> {
        if !self.db.is_service(class) {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        if let Some(id) = self.find_first_child_of_class(self.root, class) {
            return Ok(id);
        }
        let id = self.create_unchecked(class)?;
        self.set_parent_raw(id, Some(self.root))?;
        if let Some(entry) = default_services().iter().find(|e| e.class == class) {
            for (name, value) in &entry.props {
                let _ = self.set_property(id, name, Variant::Float(*value));
            }
        }
        Ok(id)
    }

    pub fn find_service(&self, class: &str) -> Option<InstanceId> {
        self.find_first_child_of_class(self.root, class)
    }

    pub fn parent(&self, id: InstanceId) -> Option<InstanceId> {
        self.instances.get(&id)?.parent
    }

    pub fn children(&self, id: InstanceId) -> &[InstanceId] {
        self.instances
            .get(&id)
            .map(|i| i.children.as_slice())
            .unwrap_or(&[])
    }

    pub fn descendants(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut out = Vec::new();
        let mut stack: Vec<InstanceId> = self.children(id).iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            out.push(n);
            stack.extend(self.children(n).iter().rev().copied());
        }
        out
    }

    /// Unique outermost instances, in selection order.
    pub fn selection_roots(&self, ids: &[InstanceId]) -> Vec<InstanceId> {
        let selected: HashSet<_> = ids.iter().copied().collect();
        let mut seen = HashSet::new();
        ids.iter()
            .copied()
            .filter(|&id| {
                self.exists(id)
                    && seen.insert(id)
                    && !std::iter::successors(self.parent(id), |&p| self.parent(p))
                        .any(|p| selected.contains(&p))
            })
            .collect()
    }

    pub fn is_ancestor_of(&self, ancestor: InstanceId, id: InstanceId) -> bool {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if p == ancestor {
                return true;
            }
            cur = self.parent(p);
        }
        false
    }

    pub fn is_descendant_of(&self, id: InstanceId, ancestor: InstanceId) -> bool {
        self.is_ancestor_of(ancestor, id)
    }

    /// Is the instance reachable from `game`?
    pub fn is_in_game(&self, id: InstanceId) -> bool {
        id == self.root || self.is_ancestor_of(self.root, id)
    }

    /// `instance.Parent = parent`, recorded when a recording is open.
    pub fn set_parent(&mut self, id: InstanceId, parent: Option<InstanceId>) -> Result<()> {
        let old = self.parent(id);
        if old == parent {
            return Ok(());
        }
        let old_index = old
            .filter(|_| self.recording.is_some())
            .and_then(|o| self.children(o).iter().position(|c| *c == id));
        self.set_parent_raw(id, parent)?;
        if let Some(rec) = &mut self.recording {
            rec.push(Op::SetParent {
                id,
                old,
                old_index,
                new: parent,
            });
        }
        Ok(())
    }

    pub(crate) fn set_parent_raw(
        &mut self,
        id: InstanceId,
        parent: Option<InstanceId>,
    ) -> Result<()> {
        self.set_parent_at(id, parent, None)
    }

    /// Re-parents `id`, placing it at `index` among the new siblings (the end when `None`).
    pub(crate) fn set_parent_at(
        &mut self,
        id: InstanceId,
        parent: Option<InstanceId>,
        index: Option<usize>,
    ) -> Result<()> {
        if !self.exists(id) {
            return Err(DomError::Missing(id));
        }
        if let Some(p) = parent {
            if !self.exists(p) {
                return Err(DomError::Missing(p));
            }
            if p == id || self.is_ancestor_of(id, p) {
                return Err(DomError::Cycle(id));
            }
        }
        let old = self.parent(id);
        if old == parent {
            return Ok(());
        }
        let subtree: std::sync::Arc<[InstanceId]> = if self.children(id).is_empty() {
            std::sync::Arc::from([id])
        } else {
            std::iter::once(id).chain(self.descendants(id)).collect()
        };
        let membership = self.team_snapshot(id);
        let mut was_attached = false;
        let mut attached = false;
        if let Some(o) = old {
            if let Some(oi) = self.instances.get_mut(&o) {
                if oi.children.last() == Some(&id) {
                    oi.children.pop();
                } else {
                    oi.children.retain(|c| *c != id);
                }
            }
            let ancestors = self.lineage(o);
            was_attached = ancestors.last() == Some(&self.root);
            self.push_event(DomEvent::ChildRemoved {
                parent: o,
                child: id,
                ancestors,
                subtree: subtree.clone(),
            });
        }
        self.instances.get_mut(&id).expect("checked").parent = parent;
        if let Some(p) = parent {
            let siblings = &mut self.instances.get_mut(&p).expect("checked").children;
            siblings.insert(index.map_or(siblings.len(), |i| i.min(siblings.len())), id);
            let ancestors = self.lineage(p);
            attached = ancestors.last() == Some(&self.root);
            self.push_event(DomEvent::ChildAdded {
                parent: p,
                child: id,
                ancestors,
                subtree: subtree.clone(),
            });
        }
        self.notify_teams(membership);
        if was_attached != attached {
            self.update_subtree_tags(&subtree, attached);
        }
        self.push_event(DomEvent::AncestryChanged {
            id,
            new_parent: parent,
            subtree,
        });
        self.push_event(DomEvent::PropertyChanged {
            id,
            name: sentez_types::names::Parent.into(),
        });
        Ok(())
    }

    /// `Instance:Destroy()`. Removes the subtree permanently (not undoable).
    pub fn destroy(&mut self, id: InstanceId) {
        if !self.exists(id) || id == self.root {
            return;
        }
        let mut subtree = self.descendants(id);
        subtree.push(id);
        for n in subtree.iter() {
            self.push_event(DomEvent::Destroying { id: *n });
        }
        let _ = self.set_parent_raw(id, None);
        for n in subtree {
            self.instances.remove(&n);
        }
    }
}
