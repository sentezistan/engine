class!(RodConstraint: Constraint [] {
    default Color = d::int(26);
    prop CurrentDistance: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop Length: Primitive float in "Rod" [] (None None) [save load] = d::float(5.0);
    prop LimitAngle0: Primitive float in "Limits" [] (None None) [save load] = d::float(90.0);
    prop LimitAngle1: Primitive float in "Limits" [] (None None) [save load] = d::float(90.0);
    prop LimitsEnabled: Primitive bool in "Rod" [] (None None) [save load];
    prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
})
