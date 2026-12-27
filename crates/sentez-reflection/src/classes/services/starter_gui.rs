class!(StarterGui: BasePlayerGui [NotCreatable Service] {
    prop ClipsDescendantsSupportsRotation: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
    prop ProcessUserInput: Primitive bool in "Behavior" [Hidden NotReplicated] (PluginSecurity PluginSecurity) [];
    prop ResetPlayerGuiOnSpawn: Primitive bool in "Data" [Deprecated] (None None) [save load] = d::boolean(true);
    prop RtlTextSupport: Enum RtlTextSupport in "Behavior" [NotScriptable] (None None) [save load];
    prop ScreenOrientation: Enum ScreenOrientation in "Data" [] (None None) [save load] = d::item("ScreenOrientation", 2);
    prop ShowDevelopmentGui: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop StudioDefaultStyleSheet: ExternalClass StyleSheet in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
    prop StudioInsertWidgetLayerCollectorAutoLinkStyleSheet: ExternalClass StyleSheet in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
    prop VirtualCursorMode: Enum VirtualCursorMode in "Behavior" [NotScriptable] (None None) [save load];
    fn GetCoreGuiEnabled(coreGuiType: Enum CoreGuiType) -> Primitive bool [] (None);
    fn SetCore(parameterName: Primitive string, value: Group Variant) -> Primitive null [] (None);
    fn SetCoreGuiEnabled(coreGuiType: Enum CoreGuiType, enabled: Primitive bool) -> Primitive null [] (None);
    fn GetCore(parameterName: Primitive string) -> Group Variant [Yields] (None);
})
