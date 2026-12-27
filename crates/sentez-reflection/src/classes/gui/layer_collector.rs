class!(LayerCollector: GuiBase2d [NotCreatable NotBrowsable] {
    prop Enabled: Primitive bool in "Data" [] (None None) [save load];
    prop InputSinkEnabled: Enum RolloutState in "Data" [] (None None) [save load];
    prop ResetOnSpawn: Primitive bool in "Data" [] (None None) [save load];
    prop ZIndexBehavior: Enum ZIndexBehavior in "Data" [] (None None) [save load];
    fn GetGuiObjectsAtPosition(x: Primitive int, y: Primitive int) -> DataType Instances [] (None);
    fn GetLayoutNodeTree() -> Group Dictionary [Deprecated] (None);
})
