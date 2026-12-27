class!(NoCollisionConstraint: Instance [] {
    prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop Part0: Class BasePart in "Parts" [] (None None) [save load];
    prop Part1: Class BasePart in "Parts" [] (None None) [save load];
})
