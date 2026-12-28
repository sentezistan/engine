use super::*;

impl PhysicsWorld {
    /// Brings the physics world in line with the DataModel (new, removed or edited parts/joints).
    pub fn sync(&mut self, dm: &mut DataModel) {
        let key = (dm.revision(), self.groups.version());
        if self.synced == Some(key) {
            return;
        }
        if self.sync_changed_parts(dm, key) {
            return;
        }
        let Some(ws) = dm.find_service(sentez_types::names::Workspace) else {
            return;
        };
        self.controlled.retain(|id| dm.exists(*id));
        self.walks += 1;
        let mut seen = HashSet::new();
        let mut found = Vec::new();
        let mut no_collide = HashSet::new();
        let mut dirty = false;
        let mut constraints_seen = false;
        for id in dm.descendants(ws) {
            if dm.is_a(id, sentez_types::names::BasePart) {
                if dm.class(id) == Some(self.cfg.terrain_class.as_str()) {
                    continue;
                }
                seen.insert(id);
                dirty |= self.sync_part(dm, id);
            } else if let Some(kind) = joints::is_joint_class(dm, id, &self.cfg) {
                constraints_seen = true;
                found.push((id, kind));
            } else if dm
                .class(id)
                .is_some_and(|c| self.cfg.no_collision_classes.iter().any(|n| n == c))
            {
                constraints_seen = true;
                if dm
                    .property(id, sentez_types::names::Enabled)
                    .and_then(|v| v.as_bool())
                    == Some(false)
                {
                    continue;
                }
                if let (Some(a), Some(b)) = (
                    part_state::ref_prop(dm, id, sentez_types::names::Part0),
                    part_state::ref_prop(dm, id, sentez_types::names::Part1),
                ) {
                    no_collide.insert((a.min(b), a.max(b)));
                }
            }
        }
        let gone: Vec<_> = self
            .parts
            .keys()
            .filter(|id| !seen.contains(id))
            .copied()
            .collect();
        dirty |= !gone.is_empty();
        for id in gone {
            self.remove_part(id);
        }
        self.no_collide = no_collide;
        let update_mass = constraints_seen || self.constraints_seen;
        self.constraints_seen = constraints_seen;
        dirty |= self.sync_joints(dm, &found);
        if update_mass {
            self.apply_massless();
        }
        if dirty {
            self.bodies
                .propagate_modified_body_positions_to_colliders(&mut self.colliders);
            self.queries_dirty = true;
        }
        // A sync that wrote to the model itself (weld snapping) re-runs once so it sees its own writes.
        let after = (dm.revision(), self.groups.version());
        self.synced = (after == key).then_some(after);
    }

    /// How many times `sync` walked the whole Workspace.
    pub fn full_walks(&self) -> u64 {
        self.walks
    }

    /// Re-reads only the Parts that were edited, added, removed or moved in the tree since the last
    /// sync. Declines (so the caller walks the whole Workspace) when attributes or tags changed,
    /// the journal no longer reaches the last sync, joint endpoints may have changed, or a changed
    /// instance is one the walk would treat specially. It decides before it applies anything.
    pub(super) fn sync_changed_parts(&mut self, dm: &mut DataModel, key: (u64, u64)) -> bool {
        let Some((from, group_version)) = self.synced else {
            return false;
        };
        if group_version != key.1 {
            return false;
        }
        let Some(changes) = dm.changes_since(from) else {
            return false;
        };
        let Some(ws) = dm.find_service(sentez_types::names::Workspace) else {
            return false;
        };
        if self.constraints_seen
            && (changes.structure.iter().any(|&id| {
                self.parts.contains_key(&id)
                    || self.pending_endpoints.contains(&id)
                    || !dm.is_a(id, sentez_types::names::BasePart)
                    || !dm.children(id).is_empty()
            }) || changes.properties.iter().any(|id| {
                !self.parts.contains_key(id) && changes.structure.binary_search(id).is_err()
            }) || self.joints.values().any(|j| {
                changes.properties.binary_search(&j.spec.part0).is_ok()
                    || changes.properties.binary_search(&j.spec.part1).is_ok()
            }))
        {
            return false;
        }
        let mut tracked = Vec::with_capacity(changes.properties.len().max(changes.structure.len()));
        for id in changes.properties {
            if changes.structure.binary_search(&id).is_ok() {
                continue;
            }
            if self.parts.contains_key(&id) {
                tracked.push(id);
            } else if dm.class(id) == Some(self.cfg.terrain_class.as_str()) {
                continue;
            } else if self.is_special(dm, id)
                || (dm.is_a(id, sentez_types::names::BasePart) && dm.is_descendant_of(id, ws))
            {
                return false;
            }
        }
        let mut gone: Vec<_> = changes
            .structure
            .iter()
            .copied()
            .filter(|&id| !dm.exists(id))
            .collect();
        for id in dm.selection_roots(&changes.structure) {
            let inside = dm.is_descendant_of(id, ws);
            for n in std::iter::once(id).chain(dm.descendants(id)) {
                if dm.class(n) == Some(self.cfg.terrain_class.as_str()) {
                    continue;
                }
                if self.is_special(dm, n) {
                    return false;
                }
                if !dm.is_a(n, sentez_types::names::BasePart) {
                    continue;
                }
                if inside || id == ws {
                    tracked.push(n);
                } else {
                    gone.push(n);
                }
            }
        }
        tracked.sort_unstable();
        tracked.dedup();
        let mut dirty = false;
        for id in gone {
            dirty |= self.parts.contains_key(&id);
            self.remove_part(id);
        }
        for id in tracked {
            dirty |= self.sync_part(dm, id);
        }
        // No joint endpoints changed on this path. New and rebuilt colliders already use the part density.
        if dirty {
            self.bodies
                .propagate_modified_body_positions_to_colliders(&mut self.colliders);
            self.queries_dirty = true;
        }
        self.synced = Some((dm.revision(), self.groups.version()));
        true
    }

    pub(super) fn is_special(&self, dm: &DataModel, id: InstanceId) -> bool {
        joints::is_joint_class(dm, id, &self.cfg).is_some()
            || dm
                .class(id)
                .is_some_and(|c| self.cfg.no_collision_classes.iter().any(|n| n == c))
    }
}
