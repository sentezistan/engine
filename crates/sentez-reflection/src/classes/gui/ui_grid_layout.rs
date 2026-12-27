class!(UIGridLayout: UIGridStyleLayout [] {
    default FillDirection = d::item("FillDirection", 0);
    prop AbsoluteCellCount: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop AbsoluteCellSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop CellPadding: DataType UDim2 in "Appearance" [] (None None) [save load] = d::udim2(0.0, 5, 0.0, 5);
    prop CellSize: DataType UDim2 in "Appearance" [] (None None) [save load] = d::udim2(0.0, 100, 0.0, 100);
    prop FillDirectionMaxCells: Primitive int in "Behavior" [] (None None) [save load];
    prop StartCorner: Enum StartCorner in "Behavior" [] (None None) [save load];
})
