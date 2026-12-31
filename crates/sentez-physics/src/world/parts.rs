use super::*;

impl PhysicsWorld {
    /// A controller supplies poses for this subtree without changing serialized part properties.
    pub fn set_controlled(&mut self, model: InstanceId, enabled: bool) {
        let changed = if enabled {
            self.controlled.insert(model)
        } else {
            self.controlled.remove(&model)
        };
        if changed {
            self.synced = None;
        }
    }

    fn body_kind(&self, dm: &DataModel, id: InstanceId, anchored: bool) -> RigidBodyType {
        if anchored {
            RigidBodyType::Fixed
        } else if self
            .controlled
            .iter()
            .any(|&model| model == id || dm.is_descendant_of(id, model))
        {
            RigidBodyType::KinematicPositionBased
        } else {
            RigidBodyType::Dynamic
        }
    }

    /// Install the project resolver before the first sync or when switching projects.
    pub fn set_mesh_source(&mut self, source: crate::MeshSource) {
        self.hulls.install(source);
        self.synced = None;
        for tracked in self.parts.values_mut() {
            tracked.state.mesh = None;
        }
    }

    pub(super) fn insert_collider(
        &mut self,
        id: InstanceId,
        state: &PartState,
        body: RigidBodyHandle,
    ) -> ColliderHandle {
        let hull = state
            .mesh
            .as_ref()
            .and_then(|asset| self.hulls.shape(asset, state.size, &self.cfg));
        let collider = build_collider(
            state,
            hull,
            user_data(id, state.can_query),
            self.interaction_groups(&state.group),
        )
        .build();
        self.colliders
            .insert_with_parent(collider, body, &mut self.bodies)
    }

    pub(super) fn add_part(&mut self, dm: &DataModel, id: InstanceId, state: PartState) {
        let lv = vector_prop(dm, id, sentez_types::names::AssemblyLinearVelocity);
        let av = vector_prop(dm, id, sentez_types::names::AssemblyAngularVelocity);
        let body = RigidBodyBuilder::new(self.body_kind(dm, id, state.anchored))
            .position(iso(state.cframe))
            .linvel(vec(lv))
            .angvel(vec(av))
            .user_data(id.0 as u128)
            .build();
        let body = self.bodies.insert(body);
        let collider = self.insert_collider(id, &state, body);
        if !state.anchored {
            self.unanchored.insert(id);
        }
        self.parts.insert(
            id,
            Tracked {
                original_mass: None,
                body,
                collider,
                written: state.cframe,
                written_lv: lv,
                written_av: av,
                state,
                group_version: self.groups.version(),
            },
        );
    }

    /// Returns true when the spatial index needs a rebuild.
    pub(super) fn sync_part(&mut self, dm: &DataModel, id: InstanceId) -> bool {
        let Some(state) = part_state::read(dm, id, &self.cfg) else {
            return false;
        };
        let Some(t) = self.parts.get(&id) else {
            self.add_part(dm, id, state);
            return true;
        };
        let (body_h, old_collider, old_state, written, group_version) = (
            t.body,
            t.collider,
            t.state.clone(),
            t.written,
            t.group_version,
        );
        if old_state.anchored != state.anchored {
            if state.anchored {
                self.unanchored.remove(&id);
            } else {
                self.unanchored.insert(id);
            }
        }
        let mut dirty = false;
        let kind = self.body_kind(dm, id, state.anchored);
        if let Some(b) = self.bodies.get_mut(body_h) {
            if b.body_type() != kind {
                b.set_body_type(kind, true);
                dirty = true;
            }
        }
        let regroup = group_version != self.groups.version();
        let mut collider = old_collider;
        if Self::collider_fields_differ(&old_state, &state) {
            self.touching.retain(|&pair| {
                if pair.0 == id || pair.1 == id {
                    self.interrupted.insert(pair);
                    return false;
                }
                true
            });
            self.colliders
                .remove(old_collider, &mut self.islands, &mut self.bodies, true);
            collider = self.insert_collider(id, &state, body_h);
            dirty = true;
        }
        if collider == old_collider && (regroup || old_state.group != state.group) {
            let groups = self.interaction_groups(&state.group);
            if self.colliders[collider].collision_groups() != groups {
                self.colliders[collider].set_collision_groups(groups);
                dirty = true;
            }
        }
        if state.cframe != written {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_position(iso(state.cframe), true);
            }
            dirty = true;
        }
        let lv = vector_prop(dm, id, sentez_types::names::AssemblyLinearVelocity);
        let av = vector_prop(dm, id, sentez_types::names::AssemblyAngularVelocity);
        let t = self.parts.get_mut(&id).expect("tracked");
        if lv != t.written_lv {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_linvel(vec(lv), true);
            }
            t.written_lv = lv;
        }
        if av != t.written_av {
            if let Some(b) = self.bodies.get_mut(body_h) {
                b.set_angvel(vec(av), true);
            }
            t.written_av = av;
        }
        if t.collider != collider {
            t.original_mass = None;
        }
        t.collider = collider;
        t.written = state.cframe;
        t.state = state;
        t.group_version = self.groups.version();
        dirty
    }

    pub(super) fn remove_part(&mut self, id: InstanceId) {
        self.unanchored.remove(&id);
        if let Some(t) = self.parts.remove(&id) {
            self.bodies.remove(
                t.body,
                &mut self.islands,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody,
                true,
            );
        }
        self.interrupted.retain(|(a, b)| *a != id && *b != id);
        self.touching.retain(|(a, b)| *a != id && *b != id);
    }
}
