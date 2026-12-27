class!(GuiButton: GuiObject [NotCreatable NotBrowsable] {
    prop AutoButtonColor: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop HoverHapticEffect: ExternalClass HapticEffect in "Haptic" [] (None None) [save load];
    prop Modal: Primitive bool in "Data" [] (None None) [save load];
    prop PressHapticEffect: ExternalClass HapticEffect in "Haptic" [] (None None) [save load];
    prop Selected: Primitive bool in "Selection" [] (None None) [save load];
    prop Style: Enum ButtonStyle in "Data" [] (None None) [save load];
    event Activated(inputObject: ExternalClass InputObject, clickCount: Primitive int) [] (None);
    event MouseButton1Click() [] (None);
    event MouseButton1Down(x: Primitive int, y: Primitive int) [] (None);
    event MouseButton1Up(x: Primitive int, y: Primitive int) [] (None);
    event MouseButton2Click() [] (None);
    event MouseButton2Down(x: Primitive int, y: Primitive int) [] (None);
    event MouseButton2Up(x: Primitive int, y: Primitive int) [] (None);
    event SecondaryActivated(inputObject: ExternalClass InputObject) [] (None);
})
