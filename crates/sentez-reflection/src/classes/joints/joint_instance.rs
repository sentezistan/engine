class!(JointInstance: Instance [NotCreatable] {
    prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
    prop C0: DataType CFrame in "Data" [] (None None) [save load];
    prop C1: DataType CFrame in "Data" [] (None None) [save load];
    prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop Part0: Class BasePart in "Data" [] (None None) [save load];
    prop Part1: Class BasePart in "Data" [] (None None) [save load];
    prop part1: Class BasePart in "Data" [Hidden NotReplicated Deprecated] (None None) [];
})
