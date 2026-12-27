class!(WeldConstraint: Instance [] {
    prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [save];
    prop Enabled: Primitive bool in "Behavior" [NotReplicated] (None None) [load] = d::boolean(true);
    prop Part0: Class BasePart in "Parts" [NotReplicated] (None None) [load];
    prop Part1: Class BasePart in "Parts" [NotReplicated] (None None) [load];
})
