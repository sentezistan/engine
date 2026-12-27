class!(Tool: BackpackItem [] {
    prop CanBeDropped: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop Enabled: Primitive bool in "State" [] (None None) [save load] = d::boolean(true);
    prop Grip: DataType CFrame in "Transform" [] (None None) [save load];
    prop GripForward: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop GripPos: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop GripRight: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop GripUp: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop ManualActivationOnly: Primitive bool in "Behavior" [] (None None) [save load];
    prop RequiresHandle: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop ToolTip: Primitive string in "Appearance" [] (None None) [save load];
    fn Activate() -> Primitive null [] (None);
    fn Deactivate() -> Primitive null [] (None);
    event Activated() [] (None);
    event Deactivated() [] (None);
    event Equipped(mouse: Class Mouse) [] (None);
    event Unequipped() [] (None);
})
