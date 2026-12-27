class!(GuiBase2d: GuiBase [NotCreatable NotBrowsable] {
    prop AbsolutePosition: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop AbsoluteRotation: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
    prop AbsoluteSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
    prop Localize: Primitive bool in "Localization" [Hidden NotReplicated Deprecated] (None None) [load];
    prop RootLocalizationTable: ExternalClass LocalizationTable in "Localization" [] (None None) [save load];
    prop SelectionBehaviorDown: Enum SelectionBehavior in "Selection" [] (None None) [save load];
    prop SelectionBehaviorLeft: Enum SelectionBehavior in "Selection" [] (None None) [save load];
    prop SelectionBehaviorRight: Enum SelectionBehavior in "Selection" [] (None None) [save load];
    prop SelectionBehaviorUp: Enum SelectionBehavior in "Selection" [] (None None) [save load];
    prop SelectionGroup: Primitive bool in "Selection" [] (None None) [save load];
    event SelectionChanged(amISelected: Primitive bool, previousSelection: Class GuiObject, newSelection: Class GuiObject) [] (None);
})
