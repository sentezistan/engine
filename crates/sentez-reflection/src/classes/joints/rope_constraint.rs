class!(RopeConstraint: Constraint [] {
    default Color = d::int(25);
    prop CurrentDistance: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop Length: Primitive float in "Rope" [] (None None) [save load] = d::float(5.0);
    prop Restitution: Primitive float in "Rope" [] (None None) [save load];
    prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
    prop WinchEnabled: Primitive bool in "Rope" [] (None None) [save load];
    prop WinchForce: Primitive float in "Winch" [] (None None) [save load] = d::float(10000.0);
    prop WinchResponsiveness: Primitive float in "Winch" [] (None None) [save load] = d::float(45.0);
    prop WinchSpeed: Primitive float in "Winch" [] (None None) [save load] = d::float(2.0);
    prop WinchTarget: Primitive float in "Winch" [] (None None) [save load] = d::float(5.0);
})
