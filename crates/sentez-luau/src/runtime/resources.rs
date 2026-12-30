//! Sizes of everything a running place accumulates, so tests can catch leaks.

use super::LuauRuntime;

impl LuauRuntime {
    /// Named counts of instances, physics objects, connections, threads and animation state.
    pub fn resource_counts(&self) -> Vec<(&'static str, usize)> {
        let s = &self.shared;
        let [connections, signals] = s.signals.borrow().counts();
        let physics = s.physics.borrow();
        let (parts, bodies, colliders) = physics.body_counts();
        let animation = s.animation.borrow();
        vec![
            ("instances", s.dm.borrow().len()),
            ("parts", parts),
            ("bodies", bodies),
            ("colliders", colliders),
            ("joints", physics.joint_count()),
            ("connections", connections),
            ("collections", s.collections.borrow().len()),
            ("signals", signals),
            ("threads", s.scheduler.borrow().len()),
            ("animators", animation.states.len()),
            ("render_steps", s.render_steps.borrow().len()),
            ("modules", s.modules.borrow().len()),
            ("network_owners", s.network_owners.borrow().len()),
        ]
    }
}
