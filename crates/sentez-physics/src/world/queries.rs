use super::*;

impl PhysicsWorld {
    pub fn touching_parts(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut v: Vec<_> = self
            .touching
            .iter()
            .filter_map(|(a, b)| {
                if *a == id {
                    Some(*b)
                } else if *b == id {
                    Some(*a)
                } else {
                    None
                }
            })
            .collect();
        v.sort();
        v
    }

    pub fn mass(&self, id: InstanceId) -> Option<f32> {
        let t = self.parts.get(&id)?;
        Some(self.colliders.get(t.collider)?.mass())
    }

    pub fn is_sleeping(&self, id: InstanceId) -> bool {
        self.parts
            .get(&id)
            .and_then(|t| self.bodies.get(t.body))
            .is_some_and(|b| b.is_sleeping())
    }

    pub fn apply_impulse(&mut self, id: InstanceId, impulse: Vector3, at: Option<Vector3>) {
        let Some(t) = self.parts.get(&id) else { return };
        let Some(b) = self.bodies.get_mut(t.body) else {
            return;
        };
        match at {
            Some(p) => b.apply_impulse_at_point(
                vec(impulse),
                rapier3d::math::Point::new(p.x, p.y, p.z),
                true,
            ),
            None => b.apply_impulse(vec(impulse), true),
        }
    }

    pub fn apply_angular_impulse(&mut self, id: InstanceId, impulse: Vector3) {
        if let Some(b) = self
            .parts
            .get(&id)
            .and_then(|t| self.bodies.get_mut(t.body))
        {
            b.apply_torque_impulse(vec(impulse), true);
        }
    }

    pub fn velocity_at(&self, id: InstanceId, point: Vector3) -> Vector3 {
        let Some(b) = self.parts.get(&id).and_then(|t| self.bodies.get(t.body)) else {
            return Vector3::ZERO;
        };
        b.velocity_at_point(&rapier3d::math::Point::new(point.x, point.y, point.z))
            .into_vector3()
    }

    /// Parts reachable through welds only (`recursive = false`) or through any joint.
    pub fn connected_parts(&self, id: InstanceId, recursive: bool) -> Vec<InstanceId> {
        let mut seen = HashSet::from([id]);
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            for j in self.joints.values() {
                let rigid = matches!(j.spec.kind, JointKind::Weld | JointKind::WeldConstraint);
                if !recursive && !rigid {
                    continue;
                }
                let other = if j.spec.part0 == cur {
                    j.spec.part1
                } else if j.spec.part1 == cur {
                    j.spec.part0
                } else {
                    continue;
                };
                if seen.insert(other) {
                    stack.push(other);
                }
            }
        }
        seen.remove(&id);
        let mut v: Vec<_> = seen.into_iter().collect();
        v.sort();
        v
    }

    pub fn is_anchored_assembly(&self, id: InstanceId) -> bool {
        std::iter::once(id)
            .chain(self.connected_parts(id, false))
            .any(|p| self.parts.get(&p).is_some_and(|t| t.state.anchored))
    }

    /// Whether two parts would collide: both `CanCollide`, groups allow it, no `NoCollisionConstraint`.
    pub fn can_collide_with(&self, a: InstanceId, b: InstanceId) -> bool {
        let (Some(ta), Some(tb)) = (self.parts.get(&a), self.parts.get(&b)) else {
            return false;
        };
        ta.state.can_collide
            && tb.state.can_collide
            && self.groups.collidable(
                self.groups.id_or_default(&ta.state.group),
                self.groups.id_or_default(&tb.state.group),
            )
            && !self.no_collide.contains(&(a.min(b), a.max(b)))
    }

    /// Joint instances (welds and constraints) attached to `part`, with whether they are rigid.
    pub fn joints_of(&self, part: InstanceId) -> Vec<(InstanceId, bool)> {
        let mut v: Vec<_> = self
            .joints
            .iter()
            .filter(|(_, j)| j.spec.part0 == part || j.spec.part1 == part)
            .map(|(id, j)| (*id, matches!(j.spec.kind, JointKind::Weld)))
            .collect();
        v.sort();
        v
    }

    pub fn no_collision_pairs(&self) -> Vec<(InstanceId, InstanceId)> {
        self.no_collide.iter().copied().collect()
    }

    /// True when there is at least one dynamic body and every one of them is sleeping.
    pub fn all_asleep(&self) -> bool {
        let mut dynamic = 0;
        for t in self.parts.values() {
            if t.state.anchored {
                continue;
            }
            dynamic += 1;
            let awake = self.bodies.get(t.body).is_some_and(|b| !b.is_sleeping());
            if awake {
                return false;
            }
        }
        dynamic > 0
    }

    /// Frames `step` skipped because the world was asleep.
    pub fn idle_frames(&self) -> u64 {
        self.idle_frames
    }

    pub fn awake_parts(&self) -> usize {
        self.parts
            .values()
            .filter(|t| !t.state.anchored)
            .filter(|t| self.bodies.get(t.body).is_some_and(|b| !b.is_sleeping()))
            .count()
    }

    /// Tracked parts, rigid bodies and colliders, for leak checks.
    pub fn body_counts(&self) -> (usize, usize, usize) {
        (self.parts.len(), self.bodies.len(), self.colliders.len())
    }

    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }
}
