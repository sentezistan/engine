class!(Model: PVInstance [] {
    prop ExplorerIconContent: DataType Content in "Appearance" [] (None None) [save load];
    prop LevelOfDetail: Enum ModelLevelOfDetail in "Appearance" [] (None None) [save load];
    prop ModelStreamingMode: Enum ModelStreamingMode in "Behavior" [] (None None) [save load];
    prop PrimaryPart: Class BasePart in "Pivot" [] (None None) [save load];
    prop Scale: Primitive float in "Pivot" [NotReplicated NotScriptable] (None None) [] = d::float(1.0);
    prop WorldPivot: DataType CFrame in "Pivot" [NotReplicated] (None None) [];
    fn AddPersistentPlayer(playerInstance: Class Player = "nil") -> Primitive null [] (None);
    fn BreakJoints() -> Primitive null [Deprecated] (None);
    fn GetBoundingBox() -> DataType CFrame [] (None);
    fn GetExtentsSize() -> DataType Vector3 [] (None);
    fn GetModelCFrame() -> DataType CFrame [Deprecated] (None);
    fn GetModelSize() -> DataType Vector3 [Deprecated] (None);
    fn GetPersistentPlayers() -> DataType Instances [] (None);
    fn GetPrimaryPartCFrame() -> DataType CFrame [Deprecated] (None);
    fn GetScale() -> Primitive float [] (None);
    fn MakeJoints() -> Primitive null [Deprecated] (None);
    fn MoveTo(position: DataType Vector3) -> Primitive null [] (None);
    fn RemovePersistentPlayer(playerInstance: Class Player = "nil") -> Primitive null [] (None);
    fn ResetOrientationToIdentity() -> Primitive null [Deprecated] (None);
    fn ScaleTo(newScaleFactor: Primitive float) -> Primitive null [] (None);
    fn SetIdentityOrientation() -> Primitive null [Deprecated] (None);
    fn SetPrimaryPartCFrame(cframe: DataType CFrame) -> Primitive null [Deprecated] (None);
    fn TranslateBy(delta: DataType Vector3) -> Primitive null [] (None);
    fn breakJoints() -> Primitive null [Deprecated] (None);
    fn makeJoints() -> Primitive null [Deprecated] (None);
    fn move(location: DataType Vector3) -> Primitive null [Deprecated] (None);
    fn moveTo(location: DataType Vector3) -> Primitive null [Deprecated] (None);
})
