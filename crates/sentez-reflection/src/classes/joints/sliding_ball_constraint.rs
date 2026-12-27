class!(SlidingBallConstraint: Constraint [NotCreatable] {
    prop ActuatorType: Enum ActuatorType in "Slider" [] (None None) [save load];
    prop CurrentPosition: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop LimitsEnabled: Primitive bool in "Slider" [] (None None) [save load];
    prop LinearResponsiveness: Primitive float in "Servo" [] (None None) [save load] = d::float(45.0);
    prop LowerLimit: Primitive float in "Limits" [] (None None) [save load];
    prop MotorMaxAcceleration: Primitive float in "Motor" [] (None None) [save load];
    prop MotorMaxForce: Primitive float in "Motor" [] (None None) [save load];
    prop Restitution: Primitive float in "Limits" [] (None None) [save load];
    prop ServoMaxForce: Primitive float in "Servo" [] (None None) [save load];
    prop Size: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
    prop SoftlockServoUponReachingTarget: Primitive bool in "Servo" [Deprecated] (None None) [save load];
    prop Speed: Primitive float in "Servo" [] (None None) [save load];
    prop TargetPosition: Primitive float in "Servo" [] (None None) [save load];
    prop UpperLimit: Primitive float in "Limits" [] (None None) [save load] = d::float(5.0);
    prop Velocity: Primitive float in "Motor" [] (None None) [save load];
})
