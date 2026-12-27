class!(ScreenGui: LayerCollector [] {
    default Enabled = d::boolean(true);
    default ResetOnSpawn = d::boolean(true);
    default ZIndexBehavior = d::item("ZIndexBehavior", 1);
    prop ClipToDeviceSafeArea: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
    prop DisplayOrder: Primitive int in "Data" [] (None None) [save load];
    prop IgnoreGuiInset: Primitive bool in "Data" [NotReplicated] (None None) [load];
    prop SafeAreaCompatibility: Enum SafeAreaCompatibility in "Appearance" [] (None None) [save load] = d::item("SafeAreaCompatibility", 1);
    prop ScreenInsets: Enum ScreenInsets in "Appearance" [] (None None) [save load] = d::item("ScreenInsets", 2);
})
