class!(CollectionService: Instance [NotCreatable Service] {
    fn AddTag(instance: Class Instance, tag: Primitive string) -> Primitive null [CustomLuaState] (None);
    fn CreateCollection(query: Primitive string, root: Class Instance = "nil") -> DataType CollectionHandle [] (None);
    fn GetAllTags() -> Group Array [] (None);
    fn GetCollection(class: Primitive string) -> DataType Instances [Deprecated] (None);
    fn GetCollections(instance: Class Instance) -> Group Array [] (None);
    fn GetInstanceAddedSignal(tag: Primitive string) -> DataType RBXScriptSignal [] (None);
    fn GetInstanceRemovedSignal(tag: Primitive string) -> DataType RBXScriptSignal [] (None);
    fn GetTagged(tag: Primitive string) -> DataType Instances [] (None);
    fn GetTags(instance: Class Instance) -> Group Array [CustomLuaState] (None);
    fn HasTag(instance: Class Instance, tag: Primitive string) -> Primitive bool [CustomLuaState] (None);
    fn RemoveTag(instance: Class Instance, tag: Primitive string) -> Primitive null [CustomLuaState] (None);
    event ItemAdded(instance: Class Instance) [Deprecated] (None);
    event ItemRemoved(instance: Class Instance) [Deprecated] (None);
    event TagAdded(tag: Primitive string) [] (None);
    event TagRemoved(tag: Primitive string) [] (None);
})
