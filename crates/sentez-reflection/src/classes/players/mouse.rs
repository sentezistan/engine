class!(Mouse: Instance [NotCreatable] {
    prop Hit: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop Icon: DataType ContentId in "Data" [] (None None) [save load];
    prop IconContent: DataType Content in "Data" [] (None None) [save load];
    prop Origin: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop Target: Class BasePart in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop TargetFilter: Class Instance in "Data" [] (None None) [save load];
    prop TargetSurface: Enum NormalId in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop UnitRay: DataType Ray in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop ViewSizeX: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop ViewSizeY: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop X: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop Y: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
    prop hit: DataType CFrame in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
    prop target: Class BasePart in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
    event Button1Down() [] (None);
    event Button1Up() [] (None);
    event Button2Down() [] (None);
    event Button2Up() [] (None);
    event Idle() [] (None);
    event KeyDown(key: Primitive string) [Deprecated] (None);
    event KeyUp(key: Primitive string) [Deprecated] (None);
    event Move() [] (None);
    event WheelBackward() [] (None);
    event WheelForward() [] (None);
    event keyDown(key: Primitive string) [Deprecated] (None);
})
