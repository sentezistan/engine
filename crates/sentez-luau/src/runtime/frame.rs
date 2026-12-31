use super::*;

impl LuauRuntime {
    pub(super) fn entered<T>(&self, f: impl FnOnce() -> T) -> T {
        let _entry = self.shared.meter.enter();
        f()
    }

    pub(super) fn entered_result<T>(&self, f: impl FnOnce() -> mlua::Result<T>) -> mlua::Result<T> {
        let result = self.entered(f);
        if let Err(e) = &result {
            self.shared.meter.note(e);
        }
        result
    }

    /// One frame: RunService signals around the physics step, due tasks, then DOM-event signals.
    pub fn step(&self, dt: f64) {
        self.entered(|| self.step_entered(dt));
    }

    pub(super) fn step_entered(&self, dt: f64) {
        use sentez_types::names;
        let rs = self
            .shared
            .dm
            .borrow()
            .find_service(sentez_types::names::RunService);
        let t = self.shared.time.get();
        let fire = |name: &str, args: &[f64]| {
            let Some(rs) = rs else { return };
            if signals::has_listeners(&self.shared, rs, name) {
                let args: MultiValue = args.iter().copied().map(Value::Number).collect();
                signals::fire(&self.lua, &self.shared, rs, name, args);
            }
        };
        fire(names::PreAnimation, &[dt]);
        fire(names::Stepped, &[t, dt]);
        fire(names::PreSimulation, &[dt]);
        if self.shared.mode.get() != RunMode::Edit {
            physics_step::advance(&self.lua, &self.shared, dt);
        }
        crate::api::animation::step(&self.lua, &self.shared, dt);
        crate::joints::step(&self.shared);
        fire(names::PostSimulation, &[dt]);
        if self.mode() == RunMode::Play {
            if let Err(error) =
                crate::gameplay::user_input_service::step_prompts(&self.lua, &self.shared, dt)
            {
                self.shared.log_error(&error);
            }
        }
        fire(names::Heartbeat, &[dt]);
        if self.mode() != RunMode::Server {
            crate::api::render_step::run(&self.lua, &self.shared, dt);
            fire(names::RenderStepped, &[dt]);
            fire(names::PreRender, &[dt]);
            crate::gameplay::user_input_service::reset_delta(&self.lua);
        }
        scheduler::step(&self.lua, &self.shared, dt);
        self.pump();
    }

    /// Makes `id` an `AnimationId` that resolves to `clip`, ahead of the shipped library.
    pub fn register_animation(&self, id: &str, clip: sentez_anim::Clip) {
        self.shared
            .animation
            .borrow_mut()
            .clips
            .insert(id.to_owned(), std::sync::Arc::new(clip));
    }

    /// Attach a project-local collision geometry provider to this simulation.
    pub fn set_mesh_source(&self, source: sentez_physics::MeshSource) {
        self.shared.physics.borrow_mut().set_mesh_source(source);
    }

    /// Supplies the animated frame of bones, so constraints on them can carry parts.
    pub fn set_bone_pose(&self, pose: crate::joints::BonePose) {
        self.shared.joints.borrow_mut().set_pose(pose);
    }

    /// Delivers pending DOM changes to script signals.
    pub fn pump(&self) {
        self.entered(|| signals::pump_dom_events(&self.lua, &self.shared));
    }

    /// Drops every pending task and connection. Call when Play stops.
    pub fn shutdown(&self) {
        self.entered(|| crate::gameplay::invoke(&self.lua, &self.shared, "leave"));
        self.shared.scheduler.borrow_mut().clear();
        self.shared.render_steps.borrow_mut().clear();
        self.shared.signals.borrow_mut().clear();
        self.shared.collections.borrow_mut().clear();
        self.shared.modules.borrow_mut().clear();
        self.shared.animation.borrow_mut().states.clear();
    }
}
