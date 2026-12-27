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
})
