//! Abstract GUI bases.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(GuiBase: Instance [NotCreatable] {
    }),
    class!(GuiBase2d: GuiBase [NotCreatable NotBrowsable] {
        prop AbsolutePosition: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AbsoluteRotation: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AbsoluteSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
        prop Localize: Primitive bool in "Localization" [Hidden NotReplicated Deprecated] (None None) [load];
        prop RootLocalizationTable: Class LocalizationTable in "Localization" [] (None None) [save load];
        prop SelectionBehaviorDown: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorLeft: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorRight: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionBehaviorUp: Enum SelectionBehavior in "Selection" [] (None None) [save load];
        prop SelectionGroup: Primitive bool in "Selection" [] (None None) [save load];
        event SelectionChanged(amISelected: Primitive bool, previousSelection: Class GuiObject, newSelection: Class GuiObject) [] (None);
    }),
    class!(GuiBase3d: GuiBase [NotCreatable] {
        prop Color: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980393, 0.4117647, 0.6745098);
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop Visible: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    }),
];
