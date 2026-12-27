class!(Attachment: Instance [] {
    prop Axis: DataType Vector3 in "Derived Data" [NotReplicated] (None None) [load];
    prop CFrame: DataType CFrame in "Transform" [] (None None) [save load];
    prop Orientation: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop Position: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
    prop Rotation: DataType Vector3 in "Transform" [Hidden NotReplicated Deprecated] (None None) [];
    prop SecondaryAxis: DataType Vector3 in "Derived Data" [NotReplicated] (None None) [load];
    prop Visible: Primitive bool in "Appearance" [] (None None) [save load];
    prop WorldAxis: DataType Vector3 in "Derived World Data" [NotReplicated] (None None) [load];
    prop WorldCFrame: DataType CFrame in "Derived World Data" [NotReplicated] (None None) [load];
    prop WorldOrientation: DataType Vector3 in "Derived World Data" [Hidden NotReplicated] (None None) [];
    prop WorldPosition: DataType Vector3 in "Derived World Data" [Hidden NotReplicated] (None None) [];
    prop WorldRotation: DataType Vector3 in "Derived World Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
    prop WorldSecondaryAxis: DataType Vector3 in "Derived World Data" [NotReplicated] (None None) [load];
    fn GetAxis() -> DataType Vector3 [Deprecated] (None);
    fn GetConstraints() -> DataType Instances [] (None);
    fn GetSecondaryAxis() -> DataType Vector3 [Deprecated] (None);
    fn SetAxis(axis: DataType Vector3) -> Primitive null [Deprecated] (None);
    fn SetSecondaryAxis(axis: DataType Vector3) -> Primitive null [Deprecated] (None);
})
