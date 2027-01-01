use super::*;

impl PhysicsWorld {
    pub(super) fn update_drive_targets(&mut self, dt: Real) {
        for id in &self.driven_joints {
            let tracked = &self.joints[id];
            for handle in std::iter::once(tracked.handle).chain(tracked.rotation) {
                let Some(joint) = self.impulse_joints.get_mut(handle) else {
                    continue;
                };
                tracked.spec.update_targets(
                    &mut joint.data,
                    &self.bodies[joint.body1],
                    &self.bodies[joint.body2],
                    dt,
                );
            }
        }
    }

    pub(super) fn align_distance_limits(&mut self) {
        for &handle in &self.distance_limits {
            let Some(joint) = self.impulse_joints.get_mut(handle) else {
                continue;
            };
            let a = self.bodies[joint.body1].position();
            let b = self.bodies[joint.body2].position();
            let delta = b * joint.data.local_anchor2() - a * joint.data.local_anchor1();
            let axis =
                rapier3d::na::Unit::try_new(delta, Real::EPSILON).unwrap_or_else(Vector::x_axis);
            joint.data.set_local_axis1(a.rotation.inverse() * axis);
            joint.data.set_local_axis2(b.rotation.inverse() * axis);
        }
    }

    pub(super) fn drop_joint(&mut self, id: InstanceId) {
        if let Some(j) = self.joints.remove(&id) {
            for part in [j.spec.part0, j.spec.part1] {
                if let Some(ids) = self.joint_ids.get_mut(&part) {
                    ids.remove(&id);
                    if ids.is_empty() {
                        self.joint_ids.remove(&part);
                    }
                }
            }
            self.distance_limits.remove(&j.handle);
            self.active_links.remove(&id);
            self.driven_joints.remove(&id);
            self.impulse_joints.remove(j.handle, true);
            if let Some(rotation) = j.rotation {
                self.impulse_joints.remove(rotation, true);
            }
        }
    }

    pub(super) fn snap_weld(&mut self, dm: &mut DataModel, spec: &JointSpec) {
        let (Some(t0), Some(t1)) = (self.parts.get(&spec.part0), self.parts.get(&spec.part1))
        else {
            return;
        };
        let (cf0, cf1) = (t0.written, t1.written);
        let (anchored0, anchored1) = (t0.state.anchored, t1.state.anchored);
        let (target, id) = if !anchored1 || anchored0 {
            (
                cf0.mul_cframe(spec.frame0)
                    .mul_cframe(spec.frame1.inverse()),
                spec.part1,
            )
        } else {
            (
                cf1.mul_cframe(spec.frame1)
                    .mul_cframe(spec.frame0.inverse()),
                spec.part0,
            )
        };
        if dm
            .set_property(id, sentez_types::names::CFrame, Variant::CFrame(target))
            .is_ok()
        {
            if let Some(t) = self.parts.get_mut(&id) {
                t.written = target;
                t.state.cframe = target;
                if let Some(b) = self.bodies.get_mut(t.body) {
                    b.set_position(iso(target), true);
                }
            }
        }
    }

    /// Returns true when a weld moved a part.
    pub(super) fn sync_joints(
        &mut self,
        dm: &mut DataModel,
        found: &[(InstanceId, JointKind)],
    ) -> bool {
        let mut snapped = false;
        let live: HashSet<InstanceId> = found.iter().map(|(id, _)| *id).collect();
        let stale: Vec<_> = self
            .joints
            .keys()
            .filter(|id| !live.contains(id))
            .copied()
            .collect();
        for id in stale {
            self.drop_joint(id);
        }
        self.pending_endpoints.clear();
        for (id, kind) in found {
            let spec = joints::read_spec(dm, *id, *kind);
            if let Some(s) = &spec {
                for part in [s.part0, s.part1] {
                    if !self.parts.contains_key(&part) {
                        self.pending_endpoints.insert(part);
                    }
                }
            }
            let bodies = spec.as_ref().and_then(|s| {
                Some((
                    self.parts.get(&s.part0)?.body,
                    self.parts.get(&s.part1)?.body,
                ))
            });
            let (Some(spec), Some(bodies)) = (spec, bodies) else {
                self.drop_joint(*id);
                continue;
            };
            if self
                .joints
                .get(id)
                .is_some_and(|j| j.spec == spec && j.bodies == bodies)
            {
                continue;
            }
            self.drop_joint(*id);
            if spec.kind == JointKind::Weld {
                self.snap_weld(dm, &spec);
                snapped = true;
            }
            let (cf0, cf1) = (
                self.parts[&spec.part0].written,
                self.parts[&spec.part1].written,
            );
            let joint = joints::build(&spec, cf0.inverse().mul_cframe(cf1), &self.cfg);
            let limited = matches!(spec.kind, JointKind::Rod | JointKind::Spring)
                && !joint.limit_axes.is_empty();
            let handle = self.impulse_joints.insert(bodies.0, bodies.1, joint, true);
            let rotation = spec
                .rotation_joint(self.cfg.motor_velocity_gain)
                .map(|joint| self.impulse_joints.insert(bodies.0, bodies.1, joint, true));
            if limited {
                self.distance_limits.insert(handle);
            }
            if spec.driven() {
                self.driven_joints.insert(*id);
            }
            let link = matches!(spec.kind, JointKind::Rod | JointKind::Rope);
            if (link && spec.params.len() > 1) || spec.socket.is_some_and(|s| s.active()) {
                self.active_links.insert(*id);
            }
            for part in [spec.part0, spec.part1] {
                self.joint_ids.entry(part).or_default().insert(*id);
            }
            self.joints.insert(
                *id,
                TrackedJoint {
                    rotation,
                    handle,
                    spec,
                    bodies,
                },
            );
        }
        snapped
    }
}
