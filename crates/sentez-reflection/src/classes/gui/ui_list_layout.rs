class!(UIListLayout: UIGridStyleLayout [] {
    prop HorizontalFlex: Enum UIFlexAlignment in "Alignment" [] (None None) [save load];
    prop ItemLineAlignment: Enum ItemLineAlignment in "Alignment" [] (None None) [save load];
    prop Padding: DataType UDim in "Appearance" [] (None None) [save load];
    prop VerticalFlex: Enum UIFlexAlignment in "Alignment" [] (None None) [save load];
    prop Wraps: Primitive bool in "Behavior" [] (None None) [save load];
})
