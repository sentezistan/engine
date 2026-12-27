class!(PVInstance: Instance [NotCreatable NotBrowsable] {
    prop Origin: DataType CFrame in "Transform" [NotReplicated NotScriptable] (None None) [];
    prop "Pivot Offset": DataType CFrame in "Pivot" [NotReplicated NotScriptable] (None None) [];
    fn GetPivot() -> DataType CFrame [] (None);
    fn PivotTo(targetCFrame: DataType CFrame) -> Primitive null [] (None);
})
