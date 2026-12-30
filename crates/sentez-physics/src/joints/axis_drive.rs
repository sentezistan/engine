use super::*;

impl JointSpec {
    pub(crate) fn driven(&self) -> bool {
        self.drives.iter().any(AxisDrive::active)
    }

    pub(crate) fn update_targets(
        &self,
        joint: &mut GenericJoint,
        a: &RigidBody,
        b: &RigidBody,
        dt: Real,
    ) {
        let first = a.position() * joint.local_frame1;
        let second = b.position() * joint.local_frame2;
        let axis = first.rotation * Vector::x();
        for drive in &self.drives {
            if !drive.active() || !joint.motor_axes.contains(drive.axis.into()) {
                continue;
            }
            let (position, rate) = if drive.axis == JointAxis::LinX {
                let tip = Point::from(second.translation.vector);
                let delta = second.translation.vector - first.translation.vector;
                // Evaluate both velocities at the tip to include rotation of the slide axis.
                let relative = b.velocity_at_point(&tip) - a.velocity_at_point(&tip);
                (axis.dot(&delta), axis.dot(&relative))
            } else {
                let up = first.rotation.inverse() * (second.rotation * Vector::y());
                (up.z.atan2(up.y), axis.dot(&(b.angvel() - a.angvel())))
            };
            let motor = &mut joint.motors[drive.axis as usize];
            if let Some(rebound) = drive.rebound(position, rate, dt) {
                // Limit response is independent of the actuator's force budget.
                motor.target_vel = rebound;
                motor.max_force = Real::MAX;
            } else {
                motor.max_force = motor_force(drive.force().unwrap_or_default());
                motor.target_vel = drive.velocity(position, rate, dt);
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AxisDrive {
    pub axis: JointAxis,
    pub limits: Option<[Real; 2]>,
    pub restitution: Real,
    pub actuator: Actuator,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Actuator {
    Passive,
    Motor {
        velocity: Real,
        acceleration: Real,
        force: Real,
    },
    Servo {
        target: Real,
        speed: Real,
        response: Real,
        force: Real,
    },
}

impl AxisDrive {
    fn active(&self) -> bool {
        self.force().is_some() || (self.limits.is_some() && self.restitution > 0.)
    }

    fn rebound(&self, position: Real, rate: Real, dt: Real) -> Option<Real> {
        let [a, b] = self.limits?;
        if self.restitution <= 0. || a == b {
            return None;
        }
        let next = position + rate * dt;
        let crossing = (rate > 0. && next >= a.max(b)) || (rate < 0. && next <= a.min(b));
        crossing.then_some(-rate * self.restitution)
    }

    pub(super) fn apply(&self, joint: &mut GenericJoint, gain: Real) {
        let axis = self.axis;
        if let Some([a, b]) = self.limits {
            joint.set_limits(axis, [a.min(b), a.max(b)]);
        }
        if self.active() {
            let force = self.force().unwrap_or_default();
            joint
                .set_motor_model(axis, MotorModel::ForceBased)
                .set_motor_velocity(axis, 0.0, gain)
                .set_motor_max_force(axis, motor_force(force));
        }
    }

    fn force(&self) -> Option<Real> {
        match self.actuator {
            Actuator::Motor {
                acceleration,
                force,
                ..
            } if acceleration > 0.0 && force > 0.0 => Some(force),
            Actuator::Servo {
                speed,
                response,
                force,
                ..
            } if speed > 0.0 && response > 0.0 && force > 0.0 => Some(force),
            _ => None,
        }
    }

    fn velocity(&self, position: Real, rate: Real, dt: Real) -> Real {
        if self.force().is_none() {
            return 0.;
        }
        match self.actuator {
            Actuator::Motor {
                velocity,
                acceleration,
                ..
            } => {
                let change = acceleration * dt;
                velocity.clamp(rate - change, rate + change)
            }
            Actuator::Servo {
                target,
                speed,
                response,
                ..
            } => {
                // Implicit critical damping, bounded independently of the applied force.
                let stiffness = (response / 2.0).powi(2);
                let next = (rate + dt * stiffness * (target - position))
                    / (1.0 + dt * (response + dt * stiffness));
                next.clamp(-speed, speed)
            }
            Actuator::Passive => 0.0,
        }
    }
}
