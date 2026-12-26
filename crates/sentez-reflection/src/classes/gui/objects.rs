//! `GuiObject` classes drawn inside a screen.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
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
];
