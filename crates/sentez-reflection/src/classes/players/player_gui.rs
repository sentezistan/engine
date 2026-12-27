class!(PlayerGui: BasePlayerGui [NotCreatable PlayerReplicated] {
    default Capabilities = d::unsupported("SecurityCapabilities");
    default SourceAssetId = d::int(0);
    prop CurrentScreenOrientation: Enum ScreenOrientation in "Data" [ReadOnly NotReplicated] (None None) [];
    prop ScreenOrientation: Enum ScreenOrientation in "Data" [] (None None) [save load];
    prop SelectionImageObject: Class GuiObject in "Appearance" [] (None None) [save load];
    fn GetTopbarTransparency() -> Primitive float [Deprecated] (None);
    fn SetTopbarTransparency(transparency: Primitive float) -> Primitive null [Deprecated] (None);
    event TopbarTransparencyChangedSignal(transparency: Primitive float) [Deprecated] (None);
})
