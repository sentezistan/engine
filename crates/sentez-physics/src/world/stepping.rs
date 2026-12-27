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
        for (&id, t) in self.parts.iter_mut() {
            let Some(body) = self.bodies.get(t.body) else {
                continue;
            };
            if !body.is_dynamic() || body.is_sleeping() {
                continue;
            }
            let cf = cframe(body.position());
            let lv = vector3(body.linvel());
            let av = vector3(body.angvel());
            if cf != t.written {
                t.written = cf;
                t.state.cframe = cf;
                let _ = dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(cf));
            }
            if lv != t.written_lv {
                t.written_lv = lv;
                let _ = dm.set_property(
                    id,
                    sentez_types::names::AssemblyLinearVelocity,
                    Variant::Vector3(lv),
                );
            }
            if av != t.written_av {
                t.written_av = av;
                let _ = dm.set_property(
                    id,
                    sentez_types::names::AssemblyAngularVelocity,
                    Variant::Vector3(av),
                );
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
        out.extend(self.interrupted.drain().map(|(a, b)| TouchEvent {
            a,
            b,
            began: false,
        }));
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
        let h = 1.0 / self.cfg.step_hz;
        self.accumulator = (self.accumulator + dt).min(h * self.cfg.max_substeps_per_frame as f64);
        let gravity = Self::gravity(dm);
        let mut stepped = false;
        while self.accumulator >= h {
            self.accumulator -= h;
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
                Some(&mut self.queries),
                &NoCollide::new(&self.no_collide),
                &self.collector,
            );
            self.steps += 1;
            stepped = true;
        }
        if !stepped {
            return Vec::new();
        }
        let destroyed = self.write_back(dm);
        self.synced = (!destroyed).then_some((dm.revision(), self.groups.version()));
        self.collect_touches()
    }
}
