use super::*;
use rapier3d::math::Point;

fn inverse_mass(body: &RigidBody, at: Point<Real>, axis: Vector<Real>) -> Real {
    if !body.is_dynamic() {
        return 0.0;
    }
    let mass = body.mass_properties();
    let torque = (at - *body.center_of_mass()).cross(&axis);
    let angular = mass.effective_world_inv_inertia_sqrt * torque;
    mass.effective_inv_mass.dot(&axis.component_mul(&axis)) + angular.norm_squared()
}

fn impulse(
    bodies: &mut RigidBodySet,
    link: &TrackedJoint,
    points: [Point<Real>; 2],
    axis: Vector<Real>,
    magnitude: impl FnOnce(Real, Real) -> Real,
) {
    let (a, b) = link.bodies;
    let [p, q] = points;
    let inv_mass = inverse_mass(&bodies[a], p, axis) + inverse_mass(&bodies[b], q, axis);
    if inv_mass <= 0.0 {
        return;
    }
    let relative = bodies[b].velocity_at_point(&q) - bodies[a].velocity_at_point(&p);
    let amount = magnitude(relative.dot(&axis), inv_mass);
    if amount.is_finite() && amount.abs() > Real::EPSILON {
        bodies[a].apply_impulse_at_point(-axis * amount, p, true);
        bodies[b].apply_impulse_at_point(axis * amount, q, true);
    }
}

impl PhysicsWorld {
    pub(super) fn apply_link_impulses(&mut self, dt: Real) {
        for id in &self.active_links {
            let link = &self.joints[id];
            let (a, b) = link.bodies;
            let spec = &link.spec;
            let first = self.bodies[a].position() * iso(spec.frame0);
            let second = self.bodies[b].position() * iso(spec.frame1);
            if let Some(socket) = spec.socket {
                socket.apply(&mut self.bodies, link.bodies, first, second, dt);
                continue;
            }
            let p = Point::from(first.translation.vector);
            let q = Point::from(second.translation.vector);
            let delta = q - p;
            let Some(direction) = delta.try_normalize(self.cfg.link_epsilon) else {
                continue;
            };
            let gap = delta.norm();
            let params = &spec.params;
            if spec.kind == JointKind::Rope {
                impulse(&mut self.bodies, link, [p, q], direction, |rate, mass| {
                    -joints::rope_constraint::pull(params, gap, rate, mass, dt, &self.cfg)
                });
                continue;
            }
            // Apply both impulses at the opposite endpoint so the pivot reacts with torque.
            let ends = [(first, q, 1.0, params[1]), (second, p, -1.0, params[2])];
            for (frame, tip, sign, limit) in ends {
                let axis = frame.rotation * Vector::x();
                let Some((tangent, error)) = joints::rod_constraint::correction(
                    axis,
                    direction * sign,
                    limit,
                    self.cfg.link_epsilon,
                ) else {
                    continue;
                };
                let speed = self.cfg.rod_correction_gain * gap * error / dt;
                impulse(
                    &mut self.bodies,
                    link,
                    [tip, tip],
                    tangent * sign,
                    |rate, mass| (speed - rate).max(0.0) / mass,
                );
            }
        }
    }
}
