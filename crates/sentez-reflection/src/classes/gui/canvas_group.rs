class!(CanvasGroup: GuiObject [] {
    default ClipsDescendants = d::boolean(true);
    prop GroupColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop GroupTransparency: Primitive float in "Appearance" [] (None None) [save load];
})
