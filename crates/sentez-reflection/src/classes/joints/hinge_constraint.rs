class!(HingeConstraint: Constraint [] {
    default Color = d::int(1009);
    prop ActuatorType: Enum ActuatorType in "Hinge" [] (None None) [save load];
    prop AngularResponsiveness: Primitive float in "Servo" [] (None None) [save load] = d::float(45.0);
    prop AngularSpeed: Primitive float in "Servo" [] (None None) [save load];
    prop AngularVelocity: Primitive float in "Motor" [] (None None) [save load];
    prop CurrentAngle: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop LimitsEnabled: Primitive bool in "Hinge" [] (None None) [save load];
    prop LowerAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(-45.0);
    prop MotorMaxAcceleration: Primitive float in "Motor" [] (None None) [save load] = d::float(500000.0);
    prop MotorMaxTorque: Primitive float in "Motor" [] (None None) [save load];
    prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
    prop Restitution: Primitive float in "Limits" [] (None None) [save load];
    prop ServoMaxTorque: Primitive float in "Servo" [] (None None) [save load];
    prop SoftlockServoUponReachingTarget: Primitive bool in "Servo" [Deprecated] (None None) [save load];
    prop TargetAngle: Primitive float in "Servo" [] (None None) [save load];
    prop UpperAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
})
