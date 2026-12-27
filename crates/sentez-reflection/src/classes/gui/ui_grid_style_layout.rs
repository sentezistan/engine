class!(UIGridStyleLayout: UILayout [NotCreatable NotBrowsable] {
    prop AbsoluteContentSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop FillDirection: Enum FillDirection in "Behavior" [] (None None) [save load] = d::item("FillDirection", 1);
    prop HorizontalAlignment: Enum HorizontalAlignment in "Alignment" [] (None None) [save load] = d::item("HorizontalAlignment", 1);
    prop SortOrder: Enum SortOrder in "Behavior" [] (None None) [save load];
    prop VerticalAlignment: Enum VerticalAlignment in "Alignment" [] (None None) [save load] = d::item("VerticalAlignment", 1);
    fn ApplyLayout() -> Primitive null [Deprecated] (None);
    fn SetCustomSortFunction(function: DataType Function = "nil") -> Primitive null [Deprecated] (None);
})
