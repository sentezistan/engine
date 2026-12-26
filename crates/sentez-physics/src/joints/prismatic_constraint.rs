//! `PrismaticConstraint`: sliding joint; its sliding settings are shared with the cylindrical one.

use super::*;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let f = |name: &str, d: f32| float_prop(dm, id, name, d);
    vec![
        flag(dm, id, sentez_types::names::LimitsEnabled) as u8 as f32,
        f(sentez_types::names::LowerLimit, 0.0),
        f(sentez_types::names::UpperLimit, 5.0),
        actuator(dm, id),
        f(sentez_types::names::Velocity, 0.0),
        f(sentez_types::names::MotorMaxForce, 0.0),
        f(sentez_types::names::TargetPosition, 0.0),
        f(sentez_types::names::ServoMaxForce, 0.0),
    ]
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;

    let mut b = GenericJointBuilder::new(JointAxesMask::LOCKED_PRISMATIC_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1));
    if p[0] > 0.5 {
        b = b.limits(JointAxis::LinX, [p[1], p[2]]);
    }
    if p[3] == 1.0 {
        b = b
            .motor_velocity(JointAxis::LinX, p[4], 1.0)
            .motor_max_force(JointAxis::LinX, motor_force(p[5]));
    } else if p[3] == 2.0 {
        b = b
            .motor_position(JointAxis::LinX, p[6], 1000.0, 50.0)
            .motor_max_force(JointAxis::LinX, motor_force(p[7]));
    }
    b.build()
}
