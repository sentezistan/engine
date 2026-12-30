use super::*;

impl PhysicsWorld {
    pub(super) fn gravity(dm: &DataModel) -> Vector<Real> {
        let Some(ws) = dm.find_service(sentez_types::names::Workspace) else {
            return Vector::zeros();
        };
        let g = part_state::float_prop(dm, ws, sentez_types::names::Gravity, 196.2);
        let dir = dm
            .property(ws, sentez_types::names::GravityDirection)
            .and_then(|v| v.as_vector3())
            .unwrap_or(Vector3::new(0.0, -1.0, 0.0));
        vec(dir.unit() * g)
    }

    /// Returns true when parts fell out of the world and were destroyed, which the world has not seen yet.
    pub(super) fn write_back(&mut self, dm: &mut DataModel) -> bool {
        let mut fallen = Vec::new();
        let destroy_height = dm
            .find_service(sentez_types::names::Workspace)
            .map(|ws| {
                part_state::float_prop(
                    dm,
                    ws,
                    sentez_types::names::FallenPartsDestroyHeight,
                    -500.0,
                )
            })
            .unwrap_or(-500.0);
        for &id in &self.unanchored {
            let t = self.parts.get_mut(&id).expect("tracked unanchored body");
            let Some(body) = self.bodies.get(t.body) else {
                continue;
            };
            if !body.is_dynamic() || body.is_sleeping() {
                continue;
            }
            let cf = cframe(body.position());
            let lv = vector3(body.linvel());
            let av = vector3(body.angvel());
            let pose = (cf != t.written).then_some(cf);
            let linear = (lv != t.written_lv).then_some(lv);
            let angular = (av != t.written_av).then_some(av);
            if pose.is_some() || linear.is_some() || angular.is_some() {
                dm.write_motion(id, pose, linear, angular);
                t.written = cf;
                t.state.cframe = cf;
                t.written_lv = lv;
                t.written_av = av;
            }
            if cf.position.y < destroy_height {
                fallen.push(id);
            }
        }
        let destroyed = !fallen.is_empty();
        for id in fallen {
            dm.destroy(id);
        }
        destroyed
    }

    pub(super) fn collect_touches(&mut self) -> Vec<TouchEvent> {
        let mut out = Vec::new();
        for (c1, c2, started) in self.collector.take() {
            let (Some(a), Some(b)) = (self.colliders.get(c1), self.colliders.get(c2)) else {
                continue;
            };
            let (a, b) = (id_of(a.user_data), id_of(b.user_data));
            if a == b {
                continue;
            }
            let both_touch = [a, b]
                .iter()
                .all(|i| self.parts.get(i).is_some_and(|t| t.state.can_touch));
            if !both_touch {
                continue;
            }
            let key = (a.min(b), a.max(b));
            let changed = if started {
                self.touching.insert(key)
            } else {
                self.touching.remove(&key)
            };
            if started && self.interrupted.remove(&key) {
                continue;
            }
            if changed {
                out.push(TouchEvent {
                    a,
                    b,
                    began: started,
                });
            }
        }
        out.extend(
            self.interrupted
                .drain()
                .map(|(a, b)| TouchEvent { a, b, began: false }),
        );
        out
    }

    /// Advances the simulation by `dt` wall-clock seconds in fixed steps and writes the result
    /// back to the DataModel. Returns the touch events produced.
    pub fn step(&mut self, dm: &mut DataModel, dt: f64) -> Vec<TouchEvent> {
        self.sync(dm);
        if self.interrupted.is_empty() && self.all_asleep() {
            // Nothing can move: drop the backlog so a later disturbance resumes cleanly.
            self.accumulator = 0.0;
            self.idle_frames += 1;
            return Vec::new();
        }
        if !dt.is_finite() || dt <= 0.0 {
            return Vec::new();
        }
        let h = 1.0 / self.cfg.step_hz;
        self.accumulator = (self.accumulator + dt).min(h * self.cfg.max_substeps_per_frame as f64);
        if self.accumulator < h {
            return Vec::new();
        }
        let gravity = Self::gravity(dm);
        while self.accumulator >= h {
            self.accumulator -= h;
            self.align_distance_limits();
            self.apply_link_impulses(h as f32);
            self.update_drive_targets(h as f32);
            self.pipeline.step(
                &gravity,
                &self.params,
                &mut self.islands,
                &mut self.broad,
                &mut self.narrow,
                &mut self.bodies,
                &mut self.colliders,
                &mut self.impulse_joints,
                &mut self.multibody,
                &mut self.ccd,
                None,
                &NoCollide::new(&self.no_collide),
                &self.collector,
            );
            self.queries_dirty = true;
            self.steps += 1;
        }
        let destroyed = self.write_back(dm);
        self.synced = (!destroyed).then_some((dm.revision(), self.groups.version()));
        self.collect_touches()
    }
}
