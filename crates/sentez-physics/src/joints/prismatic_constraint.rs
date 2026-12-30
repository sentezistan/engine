//! Prismatic and cylinder travel along the attachment X axis.

use super::*;
use axis_drive::Actuator;
use sentez_types::names as n;

pub(super) fn linear(dm: &DataModel, id: InstanceId) -> AxisDrive {
    let read = |key| float_prop(dm, id, key, 0.0);
    AxisDrive {
        axis: JointAxis::LinX,
        restitution: read(n::Restitution).clamp(0., 1.),
        limits: flag(dm, id, n::LimitsEnabled).then(|| [read(n::LowerLimit), read(n::UpperLimit)]),
        actuator: match enum_name(dm, id, n::ActuatorType).as_deref() {
            Some(n::Motor) => Actuator::Motor {
                velocity: read(n::Velocity),
                acceleration: read(n::MotorMaxAcceleration),
                force: read(n::MotorMaxForce),
            },
            Some("Servo") => Actuator::Servo {
                target: read(n::TargetPosition),
                speed: read(n::Speed),
                response: read(n::LinearResponsiveness),
                force: read(n::ServoMaxForce),
            },
            _ => Actuator::Passive,
        },
    }
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    GenericJointBuilder::new(JointAxesMask::LOCKED_PRISMATIC_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1))
        .build()
}
