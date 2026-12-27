class!(CylindricalConstraint: SlidingBallConstraint [] {
    default Color = d::int(1009);
    prop AngularActuatorType: Enum ActuatorType in "Cylinder" [] (None None) [save load];
    prop AngularLimitsEnabled: Primitive bool in "Cylinder" [] (None None) [save load];
    prop AngularResponsiveness: Primitive float in "AngularServo" [] (None None) [save load] = d::float(45.0);
    prop AngularRestitution: Primitive float in "AngularLimits" [] (None None) [save load];
    prop AngularSpeed: Primitive float in "AngularServo" [] (None None) [save load];
    prop AngularVelocity: Primitive float in "AngularMotor" [] (None None) [save load];
    prop CurrentAngle: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop InclinationAngle: Primitive float in "Cylinder" [] (None None) [save load];
    prop LowerAngle: Primitive float in "AngularLimits" [] (None None) [save load] = d::float(-45.0);
    prop MotorMaxAngularAcceleration: Primitive float in "AngularMotor" [] (None None) [save load] = d::float(500000.0);
    prop MotorMaxTorque: Primitive float in "AngularMotor" [] (None None) [save load];
    prop RotationAxisVisible: Primitive bool in "Appearance" [] (None None) [save load];
    prop ServoMaxTorque: Primitive float in "AngularServo" [] (None None) [save load];
    prop SoftlockAngularServoUponReachingTarget: Primitive bool in "AngularServo" [Deprecated] (None None) [save load];
    prop TargetAngle: Primitive float in "AngularServo" [] (None None) [save load];
    prop UpperAngle: Primitive float in "AngularLimits" [] (None None) [save load] = d::float(45.0);
    prop WorldRotationAxis: DataType Vector3 in "Derived" [ReadOnly NotReplicated] (None None) [save];
})
