class!(UIFlexItem: UIComponent [] {
    prop FlexMode: Enum UIFlexMode in "Appearance" [] (None None) [save load];
    prop GrowRatio: Primitive float in "Appearance" [] (None None) [save load];
    prop ItemLineAlignment: Enum ItemLineAlignment in "Appearance" [] (None None) [save load];
    prop ShrinkRatio: Primitive float in "Appearance" [] (None None) [save load];
})
