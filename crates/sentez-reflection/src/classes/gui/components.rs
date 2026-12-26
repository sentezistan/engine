//! `UI*` modifiers and layouts.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(UIBase: Instance [NotCreatable] {
    }),
    class!(UIComponent: UIBase [NotCreatable] {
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
