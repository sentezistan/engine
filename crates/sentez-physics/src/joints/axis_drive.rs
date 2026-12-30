use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AxisDrive {
    pub axis: JointAxis,
    pub limits: Option<[Real; 2]>,
    pub actuator: Actuator,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Actuator {
    Passive,
    Motor {
        velocity: Real,
        force: Real,
    },
    Servo {
        target: Real,
        response: Real,
        force: Real,
    },
}

impl AxisDrive {
    pub(super) fn apply(&self, joint: &mut GenericJoint, gain: Real) {
        let axis = self.axis;
        if let Some([a, b]) = self.limits {
            joint.set_limits(axis, [a.min(b), a.max(b)]);
        }
        match self.actuator {
            Actuator::Passive => {}
            Actuator::Motor { velocity, force } => {
                joint
                    .set_motor_model(axis, MotorModel::ForceBased)
                    .set_motor_velocity(axis, velocity, gain)
                    .set_motor_max_force(axis, motor_force(force.max(0.0)));
            }
            Actuator::Servo {
                target,
                response,
                force,
            } => {
                // Critical damping at half the configured response frequency.
                let frequency = response.max(0.0) / 2.0;
                joint
                    .set_motor_model(axis, MotorModel::AccelerationBased)
                    .set_motor_position(axis, target, frequency * frequency, 2.0 * frequency)
                    .set_motor_max_force(axis, motor_force(force.max(0.0)));
            }
        }
    }
}
