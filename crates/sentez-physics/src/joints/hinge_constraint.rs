//! `HingeConstraint`: revolute joint with limits, motor and servo.

use super::*;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let f = |name: &str, d: f32| float_prop(dm, id, name, d);
    let rad = |name: &str, d: f32| float_prop(dm, id, name, d).to_radians();
    vec![
        flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
        rad(sentez_types::names::LowerAngle, -45.0),
        rad(sentez_types::names::UpperAngle, 45.0),
        actuator(dm, id),
        f(sentez_types::names::AngularVelocity, 0.0),
        f(sentez_types::names::MotorMaxTorque, 0.0),
        rad(sentez_types::names::TargetAngle, 0.0),
        f(sentez_types::names::ServoMaxTorque, 0.0),
        f(sentez_types::names::AngularResponsiveness, 45.0),
    ]
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;

    let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1));
    if p[0] > 0.5 {
        b = b.limits(JointAxis::AngX, [p[1], p[2]]);
    }
    if p[3] == 1.0 {
        b = b
            .motor_velocity(JointAxis::AngX, p[4], 1.0)
            .motor_max_force(JointAxis::AngX, motor_force(p[5]));
    } else if p[3] == 2.0 {
        b = b
            .motor_position(JointAxis::AngX, p[6], p[8].max(1.0) * 100.0, 10.0)
            .motor_max_force(JointAxis::AngX, motor_force(p[7]));
    }
    b.build()
}
