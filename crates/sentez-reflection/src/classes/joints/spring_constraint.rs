class!(SpringConstraint: Constraint [] {
    default Color = d::int(200);
    prop Coils: Primitive float in "Appearance" [] (None None) [save load] = d::float(3.0);
    prop CurrentLength: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
    prop Damping: Primitive float in "Spring" [] (None None) [save load];
    prop FreeLength: Primitive float in "Spring" [] (None None) [save load] = d::float(1.0);
    prop LimitsEnabled: Primitive bool in "Spring" [] (None None) [save load];
    prop MaxForce: Primitive float in "Spring" [] (None None) [save load] = d::float(f64::INFINITY);
    prop MaxLength: Primitive float in "Limits" [] (None None) [save load] = d::float(5.0);
    prop MinLength: Primitive float in "Limits" [] (None None) [save load];
    prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.4);
    prop Stiffness: Primitive float in "Spring" [] (None None) [save load];
    prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
})
