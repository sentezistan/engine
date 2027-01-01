class!(BallSocketConstraint: Constraint [] {
    default Color = d::int(1009);
    prop LimitsEnabled: Primitive bool in "BallSocket" [] (None None) [save load];
    prop MaxFrictionTorque: Primitive float in "Friction" [] (None None) [save load];
    prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
    prop Restitution: Primitive float in "Limits" [] (None None) [save load];
    prop TwistLimitsEnabled: Primitive bool in "Limits" [] (None None) [save load];
    prop TwistLowerAngle: Primitive float in "TwistLimits" [] (None None) [save load] = d::float(-45.0);
    prop TwistUpperAngle: Primitive float in "TwistLimits" [] (None None) [save load] = d::float(45.0);
    prop UpperAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
})
