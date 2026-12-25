//! The root of the hierarchy.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(Object [NotCreatable NotReplicated] {
        prop ClassName: Primitive string in "Data" [ReadOnly NotReplicated] (None None) [];
        prop className: Primitive string in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        fn GetPropertyChangedSignal(property: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn IsA(className: Primitive string) -> Primitive bool [CustomLuaState] (None);
        fn isA(className: Primitive string) -> Primitive bool [Deprecated CustomLuaState] (None);
        event Changed(property: Primitive string) [] (None);
    }),
    class!(Instance: Object [NotCreatable NotBrowsable] {
        prop Archivable: Primitive bool in "Behavior" [] (None None) [] = d::boolean(true);
        prop Capabilities: DataType SecurityCapabilities in "Permissions" [] (None None) [save load] = d::int(0);
        prop IsInSandbox: Primitive bool in "Permissions" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop Name: Primitive string in "Data" [] (None None) [save load];
        prop Parent: Class Instance in "Data" [NotReplicated] (None None) [load];
        prop PredictionMode: Enum PredictionMode in "Data" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop RobloxLocked: Primitive bool in "Data" [Hidden] (PluginSecurity PluginSecurity) [];
        prop Sandboxed: Primitive bool in "Permissions" [NotReplicated] (None None) [];
        prop SourceAssetId: Primitive int64 in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load] = d::int(-1);
        prop UniqueId: DataType UniqueId in "Data" [NotReplicated] (RobloxScriptSecurity RobloxSecurity) [save load];
        prop archivable: Primitive bool in "Behavior" [Hidden NotReplicated Deprecated] (None None) [load];
        fn AddTag(tag: Primitive string) -> Primitive null [] (None);
        fn ClearAllChildren() -> Primitive null [] (None);
        fn Clone() -> Class Instance [] (None);
        fn Destroy() -> Primitive null [] (None);
        fn FindFirstAncestor(name: Primitive string) -> Class Instance [] (None);
        fn FindFirstAncestorOfClass(className: Primitive string) -> Class Instance [] (None);
        fn FindFirstAncestorWhichIsA(className: Primitive string) -> Class Instance [] (None);
        fn FindFirstChild(name: Primitive string, recursive: Primitive bool = "false") -> Class Instance [] (None);
        fn FindFirstChildOfClass(className: Primitive string) -> Class Instance [] (None);
        fn FindFirstChildWhichIsA(className: Primitive string, recursive: Primitive bool = "false") -> Class Instance [] (None);
        fn FindFirstDescendant(name: Primitive string) -> Class Instance [] (None);
        fn GetActor() -> Class Actor [] (None);
        fn GetAttribute(attribute: Primitive string) -> Group Variant [] (None);
        fn GetAttributeChangedSignal(attribute: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn GetAttributes() -> Group Dictionary [CustomLuaState] (None);
        fn GetChildren() -> DataType Instances [] (None);
        fn GetDebugId(scopeLength: Primitive int = "4") -> Primitive string [NotBrowsable] (PluginSecurity);
        fn GetDescendants() -> DataType Instances [CustomLuaState] (None);
        fn GetFullName() -> Primitive string [] (None);
        fn GetStyled(name: Primitive string, selector: Primitive "string?") -> Group Variant [] (None);
        fn GetStyledPropertyChangedSignal(property: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn GetTags() -> Group Array [] (None);
        fn HasTag(tag: Primitive string) -> Primitive bool [] (None);
        fn IsAncestorOf(descendant: Class Instance) -> Primitive bool [] (None);
        fn IsDescendantOf(ancestor: Class Instance) -> Primitive bool [] (None);
        fn IsPropertyModified(property: Primitive string) -> Primitive bool [] (None);
        fn QueryDescendants(selector: Primitive string) -> DataType Instances [CustomLuaState] (None);
        fn Remove() -> Primitive null [Deprecated] (None);
        fn RemoveTag(tag: Primitive string) -> Primitive null [] (None);
        fn ResetPropertyToDefault(property: Primitive string) -> Primitive null [] (None);
        fn SetAttribute(attribute: Primitive string, value: Group Variant) -> Primitive null [] (None);
        fn WaitForChild(childName: Primitive string, timeOut: Primitive double) -> Class Instance [CustomLuaState CanYield] (None);
        fn children() -> DataType Instances [Deprecated] (None);
        fn clone() -> Class Instance [Deprecated] (None);
        fn destroy() -> Primitive null [Deprecated] (None);
        fn findFirstChild(name: Primitive string, recursive: Primitive bool = "false") -> Class Instance [Deprecated] (None);
        fn getChildren() -> DataType Instances [Deprecated] (None);
        fn isDescendantOf(ancestor: Class Instance) -> Primitive bool [Deprecated] (None);
        fn remove() -> Primitive null [Deprecated] (None);
        event AncestryChanged(child: Class Instance, parent: Class Instance) [] (None);
        event AttributeChanged(attribute: Primitive string) [] (None);
        event ChildAdded(child: Class Instance) [] (None);
        event ChildRemoved(child: Class Instance) [] (None);
        event DescendantAdded(descendant: Class Instance) [] (None);
        event DescendantRemoving(descendant: Class Instance) [] (None);
        event Destroying() [] (None);
        event StyledPropertiesChanged() [] (None);
        event childAdded(child: Class Instance) [Deprecated] (None);
    }),
];
