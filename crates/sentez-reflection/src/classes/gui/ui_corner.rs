class!(UICorner: UIComponent [] {
    prop BottomLeftRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
    prop BottomRightRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
    prop CornerRadius: DataType UDim in "Appearance" [NotReplicated] (None None) [load];
    prop TopLeftRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
    prop TopRightRadius: DataType UDim in "Individual Corners" [] (None None) [save load] = d::udim(0.0, 8);
})
