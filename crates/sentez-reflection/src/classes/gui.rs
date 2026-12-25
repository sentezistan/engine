//! 2D and 3D user interface.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(GuiBase: Instance [NotCreatable] {
    }),
    class!(UIBase: Instance [NotCreatable] {
    }),
    class!(GuiBase2d: GuiBase [NotCreatable NotBrowsable] {
        prop AbsolutePosition: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AbsoluteRotation: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AbsoluteSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
        prop Localize: Primitive bool in "Localization" [Hidden NotReplicated Deprecated] (None None) [load];
        prop RootLocalizationTable: Class LocalizationTable in "Localization" [] (None None) [save load];
        prop SelectionBehaviorDown: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorLeft: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorRight: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorUp: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionGroup: Primitive bool in "Selection" [] (None None) [save load];
        event SelectionChanged(amISelected: Primitive bool, previousSelection: Class GuiObject, newSelection: Class GuiObject) [] (None);
    }),
    class!(GuiBase3d: GuiBase [NotCreatable] {
        prop Color: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980393, 0.4117647, 0.6745098);
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop Visible: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    }),
    class!(UIComponent: UIBase [NotCreatable] {
    }),
    class!(GuiObject: GuiBase2d [NotCreatable NotBrowsable] {
        prop Active: Primitive bool in "Data" [] (None None) [save load];
        prop AnchorPoint: DataType Vector2 in "Data" [] (None None) [save load];
        prop AutomaticSize: Enum AutomaticSize in "Data" [] (None None) [save load];
        prop BackgroundColor: DataType BrickColor in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop BackgroundColor3: DataType Color3 in "Data" [] (None None) [save load] = d::color(0.6392157, 0.63529414, 0.64705884);
        prop BackgroundTransparency: Primitive float in "Data" [] (None None) [save load];
        prop BorderColor: DataType BrickColor in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop BorderColor3: DataType Color3 in "Data" [] (None None) [save load] = d::color(0.105882354, 0.16470589, 0.20784314);
        prop BorderMode: Enum BorderMode in "Data" [] (None None) [save load];
        prop BorderSizePixel: Primitive int in "Data" [] (None None) [save load] = d::int(1);
        prop ClipsDescendants: Primitive bool in "Behavior" [] (None None) [save load];
        prop Draggable: Primitive bool in "Behavior" [Deprecated] (None None) [save load];
        prop GuiState: Enum GuiState in "State" [ReadOnly NotReplicated] (None None) [save];
        prop InputSink: Enum InputSink in "Data" [NotReplicated] (None None) [];
        prop Interactable: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop LayoutOrder: Primitive int in "Data" [] (None None) [save load];
        prop NextSelectionDown: Class GuiObject in "Selection" [] (None None) [save load];
        prop NextSelectionLeft: Class GuiObject in "Selection" [] (None None) [save load];
        prop NextSelectionRight: Class GuiObject in "Selection" [] (None None) [save load];
        prop NextSelectionUp: Class GuiObject in "Selection" [] (None None) [save load];
        prop Position: DataType UDim2 in "Data" [] (None None) [save load];
        prop Rotation: Primitive float in "Data" [] (None None) [save load];
        prop Selectable: Primitive bool in "Selection" [] (None None) [save load];
        prop SelectionImageObject: Class GuiObject in "Appearance" [] (None None) [save load];
        prop SelectionOrder: Primitive int in "Selection" [] (None None) [save load];
        prop Size: DataType UDim2 in "Data" [] (None None) [save load];
        prop SizeConstraint: Enum SizeConstraint in "Data" [] (None None) [save load];
        prop Transparency: Primitive float in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop Visible: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop ZIndex: Primitive int in "Data" [] (None None) [save load] = d::int(1);
        fn TweenPosition(endPosition: DataType UDim2, easingDirection: Enum EasingDirection = "Out", easingStyle: Enum EasingStyle = "Quad", time: Primitive float = "1", override: Primitive bool = "false", callback: DataType Function = "nil") -> Primitive bool [Deprecated] (None);
        fn TweenSize(endSize: DataType UDim2, easingDirection: Enum EasingDirection = "Out", easingStyle: Enum EasingStyle = "Quad", time: Primitive float = "1", override: Primitive bool = "false", callback: DataType Function = "nil") -> Primitive bool [Deprecated] (None);
        fn TweenSizeAndPosition(endSize: DataType UDim2, endPosition: DataType UDim2, easingDirection: Enum EasingDirection = "Out", easingStyle: Enum EasingStyle = "Quad", time: Primitive float = "1", override: Primitive bool = "false", callback: DataType Function = "nil") -> Primitive bool [Deprecated] (None);
        event DragBegin(initialPosition: DataType UDim2) [Deprecated] (None);
        event DragStopped(x: Primitive int, y: Primitive int) [Deprecated] (None);
        event InputBegan(input: Class InputObject) [] (None);
        event InputChanged(input: Class InputObject) [] (None);
        event InputEnded(input: Class InputObject) [] (None);
        event MouseEnter(x: Primitive int, y: Primitive int) [] (None);
        event MouseLeave(x: Primitive int, y: Primitive int) [] (None);
        event MouseMoved(x: Primitive int, y: Primitive int) [] (None);
        event MouseWheelBackward(x: Primitive int, y: Primitive int) [] (None);
        event MouseWheelForward(x: Primitive int, y: Primitive int) [] (None);
        event SelectionGained(inputDirection: Enum GuiNavigationDirection) [] (None);
        event SelectionLost(inputDirection: Enum GuiNavigationDirection) [] (None);
        event TouchLongPress(touchPositions: Group Array, state: Enum UserInputState) [] (None);
        event TouchPan(touchPositions: Group Array, totalTranslation: DataType Vector2, velocity: DataType Vector2, state: Enum UserInputState) [] (None);
        event TouchPinch(touchPositions: Group Array, scale: Primitive float, velocity: Primitive float, state: Enum UserInputState) [] (None);
        event TouchRotate(touchPositions: Group Array, rotation: Primitive float, velocity: Primitive float, state: Enum UserInputState) [] (None);
        event TouchSwipe(swipeDirection: Enum SwipeDirection, numberOfTouches: Primitive int) [] (None);
        event TouchTap(touchPositions: Group Array) [] (None);
    }),
    class!(InstanceAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
    }),
    class!(LayerCollector: GuiBase2d [NotCreatable NotBrowsable] {
        prop Enabled: Primitive bool in "Data" [] (None None) [save load];
        prop InputSinkEnabled: Enum RolloutState in "Data" [] (None None) [save load];
        prop ResetOnSpawn: Primitive bool in "Data" [] (None None) [save load];
        prop ZIndexBehavior: Enum ZIndexBehavior in "Data" [] (None None) [save load];
        fn GetGuiObjectsAtPosition(x: Primitive int, y: Primitive int) -> DataType Instances [] (None);
        fn GetLayoutNodeTree() -> Group Dictionary [Deprecated] (None);
    }),
    class!(PVAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class PVInstance in "Data" [] (None None) [save load];
    }),
    class!(PartAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class BasePart in "Data" [] (None None) [save load];
    }),
    class!(UIConstraint: UIComponent [NotCreatable] {
    }),
    class!(UICorner: UIComponent [] {
        prop BottomLeftRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
        prop BottomRightRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
        prop CornerRadius: DataType UDim in "Appearance" [NotReplicated] (None None) [load];
        prop TopLeftRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
        prop TopRightRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
    }),
    class!(UIDragDetector: UIComponent [] {
        prop ActivatedCursorIcon: DataType ContentId in "Image" [] (None None) [save load];
        prop ActivatedCursorIconContent: DataType Content in "Image" [] (None None) [save load];
        prop BoundingBehavior: Enum UIDragDetectorBoundingBehavior in "Behavior" [] (None None) [save load];
        prop BoundingUI: Class GuiBase2d in "Behavior" [] (None None) [save load];
        prop CursorIcon: DataType ContentId in "Image" [] (None None) [save load];
        prop CursorIconContent: DataType Content in "Image" [] (None None) [save load];
        prop DragAxis: DataType Vector2 in "Drag Directions" [] (None None) [save load] = d::vector2(1.0, 0.0);
        prop DragRelativity: Enum UIDragDetectorDragRelativity in "Behavior" [] (None None) [save load];
        prop DragRotation: Primitive float in "Dragged Amount" [] (None None) [save load];
        prop DragSpace: Enum UIDragDetectorDragSpace in "Behavior" [] (None None) [save load];
        prop DragStyle: Enum UIDragDetectorDragStyle in "Behavior" [] (None None) [save load];
        prop DragUDim2: DataType UDim2 in "Dragged Amount" [] (None None) [save load];
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop MaxDragAngle: Primitive float in "Drag Limits" [] (None None) [save load];
        prop MaxDragTranslation: DataType UDim2 in "Drag Limits" [] (None None) [save load];
        prop MinDragAngle: Primitive float in "Drag Limits" [] (None None) [save load];
        prop MinDragTranslation: DataType UDim2 in "Drag Limits" [] (None None) [save load];
        prop ReferenceUIInstance: Class GuiObject in "Behavior" [] (None None) [save load];
        prop ResponseStyle: Enum UIDragDetectorResponseStyle in "Behavior" [] (None None) [save load];
        prop Selectable: Primitive bool in "Behavior" [] (None None) [save load];
        prop SelectionModeDragSpeed: DataType UDim2 in "Behavior" [] (None None) [save load] = d::udim2(0.0, 300, 0.0, 300);
        prop SelectionModeRotateSpeed: Primitive float in "Behavior" [] (None None) [save load] = d::float(90.0);
        prop UIDragSpeedAxisMapping: Enum UIDragSpeedAxisMapping in "Behavior" [] (None None) [save load];
        fn AddConstraintFunction(priority: Primitive int, function: DataType Function) -> DataType RBXScriptConnection [] (None);
        fn GetReferencePosition() -> DataType UDim2 [] (None);
        fn GetReferenceRotation() -> Primitive float [] (None);
        fn SetDragStyleFunction(function: DataType Function) -> Primitive null [] (None);
        event DragContinue(inputPosition: DataType Vector2) [] (None);
        event DragEnd(inputPosition: DataType Vector2) [] (None);
        event DragStart(inputPosition: DataType Vector2) [] (None);
    }),
    class!(UIFlexItem: UIComponent [] {
        prop FlexMode: Enum UIFlexMode in "Appearance" [] (None None) [save load];
        prop GrowRatio: Primitive float in "Appearance" [] (None None) [save load];
        prop ItemLineAlignment: Enum ItemLineAlignment in "Appearance" [] (None None) [save load];
        prop ShrinkRatio: Primitive float in "Appearance" [] (None None) [save load];
    }),
    class!(UIGradient: UIComponent [] {
        prop Color: DataType ColorSequence in "Appearance" [] (None None) [save load] = d::color_sequence(&[(0.0, 1.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0)]);
        prop Enabled: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop Offset: DataType Vector2 in "Appearance" [] (None None) [save load];
        prop Rotation: Primitive float in "Appearance" [] (None None) [save load];
        prop Scale: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop TileMode: Enum GradientTileMode in "Appearance" [] (None None) [save load];
        prop Transparency: DataType NumberSequence in "Appearance" [] (None None) [save load];
        prop Type: Enum GradientType in "Appearance" [] (None None) [save load];
    }),
    class!(UILayout: UIComponent [NotCreatable] {
    }),
    class!(UIPadding: UIComponent [] {
        prop PaddingBottom: DataType UDim in "Behavior" [] (None None) [save load];
        prop PaddingLeft: DataType UDim in "Behavior" [] (None None) [save load];
        prop PaddingRight: DataType UDim in "Behavior" [] (None None) [save load];
        prop PaddingTop: DataType UDim in "Behavior" [] (None None) [save load];
    }),
    class!(UIScale: UIComponent [] {
        prop Scale: Primitive float in "Behavior" [] (None None) [save load] = d::float(1.0);
    }),
    class!(UIShadow: UIComponent [] {
        prop BlurRadius: DataType UDim in "Appearance" [] (None None) [save load];
        prop Color: DataType Color3 in "Appearance" [] (None None) [save load];
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Inset: Primitive bool in "Appearance" [] (None None) [save load];
        prop Mode: Enum ApplyShadowMode in "Appearance" [] (None None) [save load];
        prop Offset: DataType UDim2 in "Appearance" [] (None None) [save load];
        prop ShowBehindParent: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop Spread: DataType UDim2 in "Appearance" [] (None None) [save load];
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop ZIndex: Primitive int in "Appearance" [] (None None) [save load] = d::int(-1);
    }),
    class!(UIStroke: UIComponent [] {
        prop ApplyStrokeMode: Enum ApplyStrokeMode in "Appearance" [] (None None) [save load];
        prop BorderOffset: DataType UDim in "Appearance" [] (None None) [save load];
        prop BorderStrokePosition: Enum BorderStrokePosition in "Appearance" [] (None None) [save load];
        prop Color: DataType Color3 in "Appearance" [] (None None) [save load];
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop LineJoinMode: Enum LineJoinMode in "Appearance" [] (None None) [save load];
        prop StrokeSizingMode: Enum StrokeSizingMode in "Appearance" [] (None None) [save load];
        prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop ZIndex: Primitive int in "Appearance" [] (None None) [save load] = d::int(1);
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
    class!(CanvasGroup: GuiObject [] {
        default ClipsDescendants = d::boolean(true);
        prop GroupColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop GroupTransparency: Primitive float in "Appearance" [] (None None) [save load];
    }),
    class!(Frame: GuiObject [] {
        prop Style: Enum FrameStyle in "Data" [] (None None) [save load];
    }),
    class!(GuiButton: GuiObject [NotCreatable NotBrowsable] {
        prop AutoButtonColor: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop HoverHapticEffect: Class HapticEffect in "Haptic" [] (None None) [save load];
        prop Modal: Primitive bool in "Data" [] (None None) [save load];
        prop PressHapticEffect: Class HapticEffect in "Haptic" [] (None None) [save load];
        prop Selected: Primitive bool in "Selection" [] (None None) [save load];
        prop Style: Enum ButtonStyle in "Data" [] (None None) [save load];
        event Activated(inputObject: Class InputObject, clickCount: Primitive int) [] (None);
        event MouseButton1Click() [] (None);
        event MouseButton1Down(x: Primitive int, y: Primitive int) [] (None);
        event MouseButton1Up(x: Primitive int, y: Primitive int) [] (None);
        event MouseButton2Click() [] (None);
        event MouseButton2Down(x: Primitive int, y: Primitive int) [] (None);
        event MouseButton2Up(x: Primitive int, y: Primitive int) [] (None);
        event SecondaryActivated(inputObject: Class InputObject) [] (None);
    }),
    class!(GuiLabel: GuiObject [NotCreatable] {
    }),
    class!(HandleAdornment: PVAdornment [NotCreatable] {
        prop AdornCullingMode: Enum AdornCullingMode in "Data" [] (None None) [save load];
        prop AlwaysOnTop: Primitive bool in "Data" [] (None None) [save load];
        prop CFrame: DataType CFrame in "Data" [] (None None) [save load];
        prop SizeRelativeOffset: DataType Vector3 in "Data" [] (None None) [save load];
        prop ZIndex: Primitive int in "Data" [] (None None) [save load] = d::int(-1);
        event MouseButton1Down() [] (None);
        event MouseButton1Up() [] (None);
        event MouseEnter() [] (None);
        event MouseLeave() [] (None);
    }),
    class!(HandlesBase: PartAdornment [NotCreatable] {
    }),
    class!(InputActionLabel: GuiObject [] {
        prop FontFace: DataType Font in "Text" [] (None None) [save load];
        prop ImageColor3: DataType Color3 in "Image" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ImageTransparency: Primitive float in "Image" [] (None None) [save load];
        prop InputAction: Class InputAction in "Data" [] (None None) [save load];
        prop ResolvedImageContent: DataType Content in "Data" [ReadOnly NotReplicated] (None None) [];
        prop ResolvedText: Primitive string in "Data" [ReadOnly NotReplicated] (None None) [];
        prop TextColor3: DataType Color3 in "Text" [] (None None) [save load] = d::color(0.10588236, 0.16470589, 0.20784315);
        prop TextSize: Primitive float in "Text" [] (None None) [save load] = d::float(8.0);
        prop TextTransparency: Primitive float in "Text" [] (None None) [save load];
        prop TextWrapped: Primitive bool in "Text" [] (None None) [save load];
        prop TextXAlignment: Enum TextXAlignment in "Text" [] (None None) [save load] = d::item("TextXAlignment", 2);
        prop TextYAlignment: Enum TextYAlignment in "Text" [] (None None) [save load] = d::item("TextYAlignment", 1);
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
    class!(ScrollingFrame: GuiObject [] {
        default SelectionGroup = d::boolean(true);
        default ClipsDescendants = d::boolean(true);
        default Selectable = d::boolean(true);
        prop AbsoluteCanvasSize: DataType Vector2 in "Scrolling" [ReadOnly NotReplicated] (None None) [save];
        prop AbsoluteWindowSize: DataType Vector2 in "Scrolling" [ReadOnly NotReplicated] (None None) [save];
        prop AutomaticCanvasSize: Enum AutomaticSize in "Scrolling" [] (None None) [save load];
        prop BottomImage: DataType ContentId in "Scrolling" [] (None None) [save load];
        prop BottomImageContent: DataType Content in "Scrolling" [] (None None) [save load];
        prop CanvasPosition: DataType Vector2 in "Scrolling" [] (None None) [save load];
        prop CanvasSize: DataType UDim2 in "Scrolling" [] (None None) [save load] = d::udim2(0.0, 0, 2.0, 0);
        prop ElasticBehavior: Enum ElasticBehavior in "Scrolling" [] (None None) [save load];
        prop HorizontalScrollBarInset: Enum ScrollBarInset in "Scrolling" [] (None None) [save load];
        prop MidImage: DataType ContentId in "Scrolling" [] (None None) [save load];
        prop MidImageContent: DataType Content in "Scrolling" [] (None None) [save load];
        prop ScrollBarImageColor3: DataType Color3 in "Scrolling" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ScrollBarImageTransparency: Primitive float in "Scrolling" [] (None None) [save load];
        prop ScrollBarThickness: Primitive int in "Scrolling" [] (None None) [save load] = d::int(12);
        prop ScrollingDirection: Enum ScrollingDirection in "Scrolling" [] (None None) [save load] = d::item("ScrollingDirection", 4);
        prop ScrollingEnabled: Primitive bool in "Scrolling" [] (None None) [save load] = d::boolean(true);
        prop TopImage: DataType ContentId in "Scrolling" [] (None None) [save load];
        prop TopImageContent: DataType Content in "Scrolling" [] (None None) [save load];
        prop VerticalScrollBarInset: Enum ScrollBarInset in "Scrolling" [] (None None) [save load];
        prop VerticalScrollBarPosition: Enum VerticalScrollBarPosition in "Scrolling" [] (None None) [save load];
        fn GetScrollVelocity() -> DataType Vector2 [] (None);
        fn ResetScrollVelocity() -> Primitive null [] (None);
    }),
    class!(SelectionBox: InstanceAdornment [] {
        prop LineThickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop StudioSelectionBox: Primitive bool in "Appearance" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop SurfaceColor: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop SurfaceColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop SurfaceTransparency: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    }),
    class!(SelectionSphere: PVAdornment [] {
        prop SurfaceColor: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop SurfaceColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop SurfaceTransparency: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    }),
    class!(SurfaceGuiBase: LayerCollector [NotCreatable] {
        prop Active: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
        prop Face: Enum NormalId in "Data" [] (None None) [save load] = d::item("NormalId", 5);
    }),
    class!(TextBox: GuiObject [] {
        default Active = d::boolean(true);
        default Selectable = d::boolean(true);
        prop ClearTextOnFocus: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop ContentText: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [];
        prop CursorPosition: Primitive int in "Data" [] (None None) [];
        prop Font: Enum Font in "Text" [Hidden NotReplicated] (None None) [load];
        prop FontFace: DataType Font in "Text" [] (None None) [save load];
        prop FontSize: Enum FontSize in "Text" [NotReplicated Deprecated] (None None) [load];
        prop LineHeight: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop LocalizationMatchIdentifier: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LocalizationMatchedSourceText: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop MaxVisibleGraphemes: Primitive int in "Text" [] (None None) [save load] = d::int(-1);
        prop MultiLine: Primitive bool in "Data" [] (None None) [save load];
        prop OpenTypeFeatures: Primitive string in "Text" [] (None None) [save load];
        prop OpenTypeFeaturesError: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [save];
        prop PlaceholderColor3: DataType Color3 in "Text" [] (None None) [save load] = d::color(0.5, 0.5, 0.5);
        prop PlaceholderText: Primitive string in "Text" [] (None None) [save load];
        prop RichText: Primitive bool in "Text" [] (None None) [save load];
        prop SelectionStart: Primitive int in "Data" [] (None None) [];
        prop ShowNativeInput: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop Text: Primitive string in "Text" [] (None None) [save load] = d::string("TextBox");
        prop TextBounds: DataType Vector2 in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextColor: DataType BrickColor in "Text" [Hidden NotReplicated Deprecated] (None None) [load];
        prop TextColor3: DataType Color3 in "Text" [] (None None) [save load] = d::color(0.10588236, 0.16470589, 0.20784315);
        prop TextDirection: Enum TextDirection in "Text" [] (None None) [save load];
        prop TextEditable: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop TextFits: Primitive bool in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextScaled: Primitive bool in "Text" [] (None None) [save load];
        prop TextSize: Primitive float in "Text" [] (None None) [save load] = d::float(8.0);
        prop TextStrokeColor3: DataType Color3 in "Text" [] (None None) [save load];
        prop TextStrokeTransparency: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop TextTransparency: Primitive float in "Text" [] (None None) [save load];
        prop TextTruncate: Enum TextTruncate in "Text" [] (None None) [save load];
        prop TextWrap: Primitive bool in "Text" [NotReplicated Deprecated] (None None) [load];
        prop TextWrapped: Primitive bool in "Text" [] (None None) [save load];
        prop TextXAlignment: Enum TextXAlignment in "Text" [] (None None) [save load] = d::item("TextXAlignment", 2);
        prop TextYAlignment: Enum TextYAlignment in "Text" [] (None None) [save load] = d::item("TextYAlignment", 1);
        fn CaptureFocus() -> Primitive null [] (None);
        fn IsFocused() -> Primitive bool [] (None);
        fn ReleaseFocus(submitted: Primitive bool = "false") -> Primitive null [] (None);
        event FocusLost(enterPressed: Primitive bool, inputThatCausedFocusLoss: Class InputObject) [] (None);
        event Focused() [] (None);
        event ReturnPressedFromOnScreenKeyboard() [] (None);
    }),
    class!(TextChannelWindow: GuiObject [] {
        prop FontFace: DataType Font in "Appearance" [] (None None) [save load];
        prop Target: Class TextChannel in "Data" [] (None None) [save load];
        prop UseDefaultFont: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
    }),
    class!(UIAspectRatioConstraint: UIConstraint [] {
        prop AspectRatio: Primitive float in "Behavior" [] (None None) [save load] = d::float(1.0);
        prop AspectType: Enum AspectType in "Behavior" [] (None None) [save load];
        prop DominantAxis: Enum DominantAxis in "Behavior" [] (None None) [save load];
    }),
    class!(UIGridStyleLayout: UILayout [NotCreatable NotBrowsable] {
        prop AbsoluteContentSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop FillDirection: Enum FillDirection in "Behavior" [] (None None) [save load] = d::item("FillDirection", 1);
        prop HorizontalAlignment: Enum HorizontalAlignment in "Alignment" [] (None None) [save load] = d::item("HorizontalAlignment", 1);
        prop SortOrder: Enum SortOrder in "Behavior" [] (None None) [save load];
        prop VerticalAlignment: Enum VerticalAlignment in "Alignment" [] (None None) [save load] = d::item("VerticalAlignment", 1);
        fn ApplyLayout() -> Primitive null [Deprecated] (None);
        fn SetCustomSortFunction(function: DataType Function = "nil") -> Primitive null [Deprecated] (None);
    }),
    class!(UISizeConstraint: UIConstraint [] {
        prop MaxSize: DataType Vector2 in "Behavior" [] (None None) [save load];
        prop MinSize: DataType Vector2 in "Behavior" [] (None None) [save load];
    }),
    class!(UITextSizeConstraint: UIConstraint [] {
        prop MaxTextSize: Primitive int in "Behavior" [] (None None) [save load] = d::int(100);
        prop MinTextSize: Primitive int in "Behavior" [] (None None) [save load] = d::int(1);
    }),
    class!(VideoFrame: GuiObject [] {
        prop InternalVideoUsage: Enum InternalVideoUsage in "Video" [Hidden] (None None) [save load];
        prop IsLoaded: Primitive bool in "Video" [ReadOnly NotReplicated] (None None) [];
        prop Looped: Primitive bool in "Video" [] (None None) [save load];
        prop MaximumResolution: Enum VideoSampleSize in "Video" [Hidden] (None None) [save load] = d::item("VideoSampleSize", 3);
        prop Playing: Primitive bool in "Video" [NotReplicated] (None None) [save load];
        prop Resolution: DataType Vector2 in "Video" [ReadOnly NotReplicated] (None None) [];
        prop RollOffMaxDistance: Primitive float in "Video" [] (None None) [save load] = d::float(10000.0);
        prop RollOffMinDistance: Primitive float in "Video" [] (None None) [save load] = d::float(1.0);
        prop RollOffMode: Enum RollOffMode in "Video" [] (None None) [save load];
        prop TimeLength: Primitive double in "Video" [ReadOnly NotReplicated] (None None) [];
        prop TimePosition: Primitive double in "Video" [NotReplicated] (None None) [save load];
        prop Video: DataType ContentId in "Video" [] (None None) [save load];
        prop VideoContent: DataType Content in "Video" [] (None None) [save load];
        prop Volume: Primitive float in "Video" [] (None None) [save load] = d::float(1.0);
        fn Pause() -> Primitive null [] (None);
        fn Play() -> Primitive null [] (None);
        event DidLoop(video: Primitive string) [] (None);
        event Ended(video: Primitive string) [] (None);
        event Loaded(video: Primitive string) [] (None);
        event Paused(video: Primitive string) [] (None);
        event Played(video: Primitive string) [] (None);
        event SubtitlesChanged(subtitleCues: Group Array) [] (None);
    }),
    class!(ViewportFrame: GuiObject [] {
        prop Ambient: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.78431374, 0.78431374, 0.78431374);
        prop CurrentCamera: Class Camera in "Data" [NotReplicated] (None None) [load];
        prop ImageColor3: DataType Color3 in "Image" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ImageTransparency: Primitive float in "Image" [] (None None) [save load];
        prop LightColor: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.54901963, 0.54901963, 0.54901963);
        prop LightDirection: DataType Vector3 in "Appearance" [] (None None) [save load] = d::vector3(-1.0, -1.0, -1.0);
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
    class!(ArcHandles: HandlesBase [] {
        prop Axes: DataType Axes in "Data" [] (None None) [save load] = d::axes(7);
        event MouseButton1Down(axis: Enum Axis) [] (None);
        event MouseButton1Up(axis: Enum Axis) [] (None);
        event MouseDrag(axis: Enum Axis, relativeAngle: Primitive float, deltaRadius: Primitive float) [] (None);
        event MouseEnter(axis: Enum Axis) [] (None);
        event MouseLeave(axis: Enum Axis) [] (None);
    }),
    class!(BoxHandleAdornment: HandleAdornment [] {
        prop DoubleSided: Primitive bool in "Appearance" [] (None None) [save load];
        prop Shading: Enum AdornShading in "Data" [] (None None) [save load];
        prop Size: DataType Vector3 in "Data" [] (None None) [save load] = d::vector3(1.0, 1.0, 1.0);
    }),
    class!(DockWidgetPluginGui: PluginGui [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        default AutoLocalize = d::boolean(false);
        prop HostWidgetWasRestored: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [save];
    }),
    class!(Handles: HandlesBase [] {
        prop Faces: DataType Faces in "Data" [] (None None) [save load] = d::faces(63);
        prop Style: Enum HandlesStyle in "Appearance" [] (None None) [save load];
        event MouseButton1Down(face: Enum NormalId) [] (None);
        event MouseButton1Up(face: Enum NormalId) [] (None);
        event MouseDrag(face: Enum NormalId, distance: Primitive float) [] (None);
        event MouseEnter(face: Enum NormalId) [] (None);
        event MouseLeave(face: Enum NormalId) [] (None);
    }),
    class!(ImageButton: GuiButton [] {
        default Active = d::boolean(true);
        default Selectable = d::boolean(true);
        prop HoverImage: DataType ContentId in "Image" [] (None None) [save load];
        prop HoverImageContent: DataType Content in "Image" [] (None None) [save load];
        prop Image: DataType ContentId in "Image" [] (None None) [save load];
        prop ImageColor3: DataType Color3 in "Image" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ImageContent: DataType Content in "Image" [] (None None) [save load];
        prop ImageRectOffset: DataType Vector2 in "Image" [] (None None) [save load];
        prop ImageRectSize: DataType Vector2 in "Image" [] (None None) [save load];
        prop ImageTransparency: Primitive float in "Image" [] (None None) [save load];
        prop IsLoaded: Primitive bool in "Image" [ReadOnly NotReplicated] (None None) [];
        prop LocalizedImageContent: DataType Content in "Image" [NotReplicated] (RobloxScriptSecurity NotAccessibleSecurity) [load];
        prop PressedImage: DataType ContentId in "Image" [] (None None) [save load];
        prop PressedImageContent: DataType Content in "Image" [] (None None) [save load];
        prop ResampleMode: Enum ResamplerMode in "Image" [] (None None) [save load];
        prop ScaleType: Enum ScaleType in "Image" [] (None None) [save load];
        prop SliceCenter: DataType Rect in "Image" [] (None None) [save load];
        prop SliceScale: Primitive float in "Image" [] (None None) [save load] = d::float(1.0);
        prop TileSize: DataType UDim2 in "Image" [] (None None) [save load] = d::udim2(1.0, 0, 1.0, 0);
    }),
    class!(ImageLabel: GuiLabel [] {
        prop Image: DataType ContentId in "Image" [] (None None) [save load];
        prop ImageColor3: DataType Color3 in "Image" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop ImageContent: DataType Content in "Image" [] (None None) [save load];
        prop ImageRectOffset: DataType Vector2 in "Image" [] (None None) [save load];
        prop ImageRectSize: DataType Vector2 in "Image" [] (None None) [save load];
        prop ImageTransparency: Primitive float in "Image" [] (None None) [save load];
        prop IsLoaded: Primitive bool in "Image" [ReadOnly NotReplicated] (None None) [];
        prop LocalizedImageContent: DataType Content in "Image" [NotReplicated] (RobloxScriptSecurity NotAccessibleSecurity) [load];
        prop ResampleMode: Enum ResamplerMode in "Image" [] (None None) [save load];
        prop ScaleType: Enum ScaleType in "Image" [] (None None) [save load];
        prop SliceCenter: DataType Rect in "Image" [] (None None) [save load];
        prop SliceScale: Primitive float in "Image" [] (None None) [save load] = d::float(1.0);
        prop TileSize: DataType UDim2 in "Image" [] (None None) [save load] = d::udim2(1.0, 0, 1.0, 0);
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
    class!(TextButton: GuiButton [] {
        default Active = d::boolean(true);
        default Selectable = d::boolean(true);
        prop ContentText: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [];
        prop Font: Enum Font in "Text" [Hidden NotReplicated] (None None) [load];
        prop FontFace: DataType Font in "Text" [] (None None) [save load];
        prop FontSize: Enum FontSize in "Text" [NotReplicated Deprecated] (None None) [load];
        prop LineHeight: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop LocalizationMatchIdentifier: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LocalizationMatchedSourceText: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LocalizedText: Primitive string in "Data" [Hidden ReadOnly NotReplicated] (None None) [save];
        prop MaxVisibleGraphemes: Primitive int in "Text" [] (None None) [save load] = d::int(-1);
        prop OpenTypeFeatures: Primitive string in "Text" [] (None None) [save load];
        prop OpenTypeFeaturesError: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [save];
        prop RichText: Primitive bool in "Text" [] (None None) [save load];
        prop Text: Primitive string in "Text" [] (None None) [save load] = d::string("Button");
        prop TextBounds: DataType Vector2 in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextColor: DataType BrickColor in "Text" [Hidden NotReplicated Deprecated] (None None) [load];
        prop TextColor3: DataType Color3 in "Text" [] (None None) [save load] = d::color(0.10588236, 0.16470589, 0.20784315);
        prop TextDirection: Enum TextDirection in "Text" [] (None None) [save load];
        prop TextFits: Primitive bool in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextScaled: Primitive bool in "Text" [] (None None) [save load];
        prop TextSize: Primitive float in "Text" [] (None None) [save load] = d::float(8.0);
        prop TextStrokeColor3: DataType Color3 in "Text" [] (None None) [save load];
        prop TextStrokeTransparency: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop TextTransparency: Primitive float in "Text" [] (None None) [save load];
        prop TextTruncate: Enum TextTruncate in "Text" [] (None None) [save load];
        prop TextWrap: Primitive bool in "Text" [NotReplicated Deprecated] (None None) [load];
        prop TextWrapped: Primitive bool in "Text" [] (None None) [save load];
        prop TextXAlignment: Enum TextXAlignment in "Text" [] (None None) [save load] = d::item("TextXAlignment", 2);
        prop TextYAlignment: Enum TextYAlignment in "Text" [] (None None) [save load] = d::item("TextYAlignment", 1);
    }),
    class!(TextLabel: GuiLabel [] {
        prop ContentText: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [];
        prop Font: Enum Font in "Text" [Hidden NotReplicated] (None None) [load];
        prop FontFace: DataType Font in "Text" [] (None None) [save load];
        prop FontSize: Enum FontSize in "Text" [NotReplicated Deprecated] (None None) [load];
        prop LineHeight: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop LocalizationMatchIdentifier: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LocalizationMatchedSourceText: Primitive string in "Text" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop LocalizedText: Primitive string in "Data" [Hidden ReadOnly NotReplicated] (None None) [save];
        prop MaxVisibleGraphemes: Primitive int in "Text" [] (None None) [save load] = d::int(-1);
        prop OpenTypeFeatures: Primitive string in "Text" [] (None None) [save load];
        prop OpenTypeFeaturesError: Primitive string in "Text" [ReadOnly NotReplicated] (None None) [save];
        prop RichText: Primitive bool in "Text" [] (None None) [save load];
        prop Text: Primitive string in "Text" [] (None None) [save load] = d::string("Label");
        prop TextBounds: DataType Vector2 in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextColor: DataType BrickColor in "Text" [Hidden NotReplicated Deprecated] (None None) [load];
        prop TextColor3: DataType Color3 in "Text" [] (None None) [save load] = d::color(0.10588236, 0.16470589, 0.20784315);
        prop TextDirection: Enum TextDirection in "Text" [] (None None) [save load];
        prop TextFits: Primitive bool in "Text" [ReadOnly NotReplicated] (None None) [];
        prop TextScaled: Primitive bool in "Text" [] (None None) [save load];
        prop TextSize: Primitive float in "Text" [] (None None) [save load] = d::float(8.0);
        prop TextStrokeColor3: DataType Color3 in "Text" [] (None None) [save load];
        prop TextStrokeTransparency: Primitive float in "Text" [] (None None) [save load] = d::float(1.0);
        prop TextTransparency: Primitive float in "Text" [] (None None) [save load];
        prop TextTruncate: Enum TextTruncate in "Text" [] (None None) [save load];
        prop TextWrap: Primitive bool in "Text" [NotReplicated Deprecated] (None None) [load];
        prop TextWrapped: Primitive bool in "Text" [] (None None) [save load];
        prop TextXAlignment: Enum TextXAlignment in "Text" [] (None None) [save load] = d::item("TextXAlignment", 2);
        prop TextYAlignment: Enum TextYAlignment in "Text" [] (None None) [save load] = d::item("TextYAlignment", 1);
    }),
    class!(UIGridLayout: UIGridStyleLayout [] {
        default FillDirection = d::item("FillDirection", 0);
        prop AbsoluteCellCount: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AbsoluteCellSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop CellPadding: DataType UDim2 in "Appearance" [] (None None) [save load] = d::udim2(0.0, 5, 0.0, 5);
        prop CellSize: DataType UDim2 in "Appearance" [] (None None) [save load] = d::udim2(0.0, 100, 0.0, 100);
        prop FillDirectionMaxCells: Primitive int in "Behavior" [] (None None) [save load];
        prop StartCorner: Enum StartCorner in "Behavior" [] (None None) [save load];
    }),
    class!(UIListLayout: UIGridStyleLayout [] {
        prop HorizontalFlex: Enum UIFlexAlignment in "Alignment" [] (None None) [save load];
        prop ItemLineAlignment: Enum ItemLineAlignment in "Alignment" [] (None None) [save load];
        prop Padding: DataType UDim in "Appearance" [] (None None) [save load];
        prop VerticalFlex: Enum UIFlexAlignment in "Alignment" [] (None None) [save load];
        prop Wraps: Primitive bool in "Behavior" [] (None None) [save load];
    }),
    class!(UIPageLayout: UIGridStyleLayout [] {
        default FillDirection = d::item("FillDirection", 0);
        prop Animated: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop Circular: Primitive bool in "Appearance" [] (None None) [save load];
        prop CurrentPage: Class GuiObject in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop EasingDirection: Enum EasingDirection in "Appearance" [] (None None) [save load] = d::item("EasingDirection", 1);
        prop EasingStyle: Enum EasingStyle in "Appearance" [] (None None) [save load] = d::item("EasingStyle", 2);
        prop GamepadInputEnabled: Primitive bool in "Input" [] (None None) [save load] = d::boolean(true);
        prop Padding: DataType UDim in "Appearance" [] (None None) [save load];
        prop ScrollWheelInputEnabled: Primitive bool in "Input" [] (None None) [save load] = d::boolean(true);
        prop TouchInputEnabled: Primitive bool in "Input" [] (None None) [save load] = d::boolean(true);
        prop TweenTime: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        fn JumpTo(page: Class Instance) -> Primitive null [] (None);
        fn JumpToIndex(index: Primitive int) -> Primitive null [] (None);
        fn Next() -> Primitive null [] (None);
        fn Previous() -> Primitive null [] (None);
        event PageEnter(page: Class Instance) [] (None);
        event PageLeave(page: Class Instance) [] (None);
        event Stopped(currentPage: Class Instance) [] (None);
    }),
    class!(UITableLayout: UIGridStyleLayout [] {
        prop FillEmptySpaceColumns: Primitive bool in "Appearance" [] (None None) [save load];
        prop FillEmptySpaceRows: Primitive bool in "Appearance" [] (None None) [save load];
        prop MajorAxis: Enum TableMajorAxis in "Behavior" [] (None None) [save load];
        prop Padding: DataType UDim2 in "Appearance" [] (None None) [save load];
    }),
];
