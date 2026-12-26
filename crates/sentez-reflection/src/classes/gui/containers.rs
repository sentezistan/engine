//! Roots that hold GUI objects.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(LayerCollector: GuiBase2d [NotCreatable NotBrowsable] {
        prop Enabled: Primitive bool in "Data" [] (None None) [save load];
        prop InputSinkEnabled: Enum RolloutState in "Data" [] (None None) [save load];
        prop ResetOnSpawn: Primitive bool in "Data" [] (None None) [save load];
        prop ZIndexBehavior: Enum ZIndexBehavior in "Data" [] (None None) [save load];
        fn GetGuiObjectsAtPosition(x: Primitive int, y: Primitive int) -> DataType Instances [] (None);
        fn GetLayoutNodeTree() -> Group Dictionary [Deprecated] (None);
    }),
    class!(BillboardGui: LayerCollector [] {
        default Enabled = d::boolean(true);
        default ResetOnSpawn = d::boolean(true);
        prop Active: Primitive bool in "Data" [] (None None) [save load];
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
        prop AlwaysOnTop: Primitive bool in "Data" [] (None None) [save load];
        prop Brightness: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop ClipsDescendants: Primitive bool in "Behavior" [] (None None) [save load];
        prop CurrentDistance: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop DistanceLowerLimit: Primitive float in "Data" [Deprecated] (None None) [save load];
        prop DistanceStep: Primitive float in "Data" [NotReplicated] (None None) [load];
        prop DistanceUpperLimit: Primitive float in "Data" [Deprecated] (None None) [save load] = d::float(-1.0);
        prop ExtentsOffset: DataType Vector3 in "Data" [] (None None) [save load];
        prop ExtentsOffsetWorldSpace: DataType Vector3 in "Data" [] (None None) [save load];
        prop LightInfluence: Primitive float in "Data" [] (None None) [save load];
        prop MaxDistance: Primitive float in "Data" [] (None None) [save load];
        prop PlayerToHideFrom: Class Instance in "Data" [] (None None) [save load];
        prop Size: DataType UDim2 in "Data" [] (None None) [save load];
        prop SizeOffset: DataType Vector2 in "Data" [] (None None) [save load];
        prop StudsOffset: DataType Vector3 in "Data" [] (None None) [save load];
        prop StudsOffsetWorldSpace: DataType Vector3 in "Data" [] (None None) [save load];
    }),
    class!(PluginGui: LayerCollector [NotCreatable NotReplicated] {
        prop Plugin: Class Plugin in "Data" [Hidden ReadOnly NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [];
        prop Title: Primitive string in "Data" [] (None None) [save load];
        fn BindToClose(function: DataType Function = "nil") -> Primitive null [] (None);
        fn GetRelativeMousePosition() -> DataType Vector2 [] (PluginSecurity);
        event InputBegan(input: Class InputObject, gameProcessedEvent: Primitive bool) [] (RobloxScriptSecurity);
        event InputChanged(input: Class InputObject, gameProcessedEvent: Primitive bool) [] (RobloxScriptSecurity);
        event InputEnded(input: Class InputObject, gameProcessedEvent: Primitive bool) [] (RobloxScriptSecurity);
        event PluginDragDropped(dragData: Group Dictionary) [] (PluginSecurity);
        event PluginDragEntered(dragData: Group Dictionary) [] (PluginSecurity);
        event PluginDragLeft(dragData: Group Dictionary) [] (PluginSecurity);
        event PluginDragMoved(dragData: Group Dictionary) [] (PluginSecurity);
        event WindowFocusReleased() [] (PluginSecurity);
        event WindowFocused() [] (PluginSecurity);
    }),
    class!(RelativeGui: GuiObject [NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default AutoLocalize = d::boolean(false);
        default BackgroundColor3 = d::color(0.0, 0.0, 0.0);
        default BorderColor3 = d::color(0.0, 0.0, 0.0);
        default BorderSizePixel = d::int(0);
        default Interactable = d::boolean(false);
        default Visible = d::boolean(false);
        default ZIndex = d::int(0);
    }),
    class!(ScreenGui: LayerCollector [] {
        default Enabled = d::boolean(true);
        default ResetOnSpawn = d::boolean(true);
        default ZIndexBehavior = d::item("ZIndexBehavior", 1);
        prop ClipToDeviceSafeArea: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop DisplayOrder: Primitive int in "Data" [] (None None) [save load];
        prop IgnoreGuiInset: Primitive bool in "Data" [NotReplicated] (None None) [load];
        prop SafeAreaCompatibility: Enum SafeAreaCompatibility in "Appearance" [] (None None) [save load] = d::item("SafeAreaCompatibility", 1);
        prop ScreenInsets: Enum ScreenInsets in "Appearance" [] (None None) [save load] = d::item("ScreenInsets", 2);
    }),
    class!(SurfaceGuiBase: LayerCollector [NotCreatable] {
        prop Active: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
        prop Face: Enum NormalId in "Data" [] (None None) [save load] = d::item("NormalId", 5);
    }),
    class!(AdGui: SurfaceGuiBase [] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default AutoLocalize = d::boolean(false);
        default Active = d::boolean(false);
        default Face = d::item("NormalId", 0);
        prop AdShape: Enum AdShape in "Data" [] (None None) [save load];
        prop EnableVideoAds: Primitive bool in "Data" [] (None None) [save load];
        prop FallbackImage: DataType ContentId in "Appearance" [] (None None) [save load];
        prop FallbackImageContent: DataType Content in "Appearance" [] (None None) [save load];
        prop Status: Enum AdUnitStatus in "Behavior" [ReadOnly NotReplicated] (None None) [];
        callback OnAdEvent(eventInfo: Group Dictionary) -> Primitive bool [Deprecated] (None);
    }),
    class!(DockWidgetPluginGui: PluginGui [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default AutoLocalize = d::boolean(false);
        prop HostWidgetWasRestored: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [save];
    }),
    class!(QWidgetPluginGui: PluginGui [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default AutoLocalize = d::boolean(false);
    }),
    class!(SurfaceGui: SurfaceGuiBase [] {
        default Enabled = d::boolean(true);
        default ResetOnSpawn = d::boolean(true);
        prop AlwaysOnTop: Primitive bool in "Data" [] (None None) [save load];
        prop Brightness: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop CanvasSize: DataType Vector2 in "Sizing" [] (None None) [save load] = d::vector2(800.0, 600.0);
        prop ClipsDescendants: Primitive bool in "Behavior" [] (None None) [save load];
        prop LightInfluence: Primitive float in "Data" [] (None None) [save load];
        prop MaxDistance: Primitive float in "Data" [] (None None) [save load];
        prop PixelsPerStud: Primitive float in "Sizing" [] (None None) [save load] = d::float(50.0);
        prop Shape: Enum SurfaceGuiShape in "Appearance" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [];
        prop SizingMode: Enum SurfaceGuiSizingMode in "Sizing" [] (None None) [save load];
        prop ToolPunchThroughDistance: Primitive float in "Data" [] (None None) [save load];
        prop ZOffset: Primitive float in "Appearance" [] (None None) [save load];
    }),
];
