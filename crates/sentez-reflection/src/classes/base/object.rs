class!(Object [NotCreatable NotReplicated] {
    prop ClassName: Primitive string in "Data" [ReadOnly NotReplicated] (None None) [];
    prop className: Primitive string in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
    fn GetPropertyChangedSignal(property: Primitive string) -> DataType RBXScriptSignal [] (None);
    fn IsA(className: Primitive string) -> Primitive bool [CustomLuaState] (None);
    fn isA(className: Primitive string) -> Primitive bool [Deprecated CustomLuaState] (None);
    event Changed(property: Primitive string) [] (None);
})
