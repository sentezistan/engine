//! Hinge and cylinder rotation around the attachment X axis.

use super::*;
use axis_drive::Actuator;
use sentez_types::names as n;

pub(super) fn angular(dm: &DataModel, id: InstanceId, cylinder: bool) -> AxisDrive {
    let (limits, mode) = if cylinder {
        (n::AngularLimitsEnabled, n::AngularActuatorType)
    } else {
        (n::LimitsEnabled, n::ActuatorType)
    };
    let read = |key| float_prop(dm, id, key, 0.0);
    let angle = |key| read(key).to_radians();
    AxisDrive {
        axis: JointAxis::AngX,
        restitution: read(if cylinder {
            n::AngularRestitution
        } else {
            n::Restitution
        })
        .clamp(0., 1.),
        limits: flag(dm, id, limits).then(|| [angle(n::LowerAngle), angle(n::UpperAngle)]),
        actuator: match enum_name(dm, id, mode).as_deref() {
            Some(n::Motor) => Actuator::Motor {
                velocity: read(n::AngularVelocity),
                acceleration: read(if cylinder {
                    n::MotorMaxAngularAcceleration
                } else {
                    n::MotorMaxAcceleration
                }),
                force: read(n::MotorMaxTorque),
            },
            Some("Servo") => Actuator::Servo {
                target: angle(n::TargetAngle),
                speed: read(n::AngularSpeed),
                response: read(n::AngularResponsiveness),
                force: read(n::ServoMaxTorque),
            },
            _ => Actuator::Passive,
        },
    }
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1))
        .build()
}
