class!(ContextActionService: Instance [NotCreatable Service] {
    fn BindAction(actionName: Primitive string, functionToBind: DataType Function, createTouchButton: Primitive bool, inputTypes: Group Tuple) -> Primitive null [] (None);
    fn BindActionAtPriority(actionName: Primitive string, functionToBind: DataType Function, createTouchButton: Primitive bool, priorityLevel: Primitive int, inputTypes: Group Tuple) -> Primitive null [] (None);
    fn BindActionToInputTypes(actionName: Primitive string, functionToBind: DataType Function, createTouchButton: Primitive bool, inputTypes: Group Tuple) -> Primitive null [Deprecated] (None);
    fn BindActivate(userInputTypeForActivation: Enum UserInputType, keyCodesForActivation: Group Tuple) -> Primitive null [] (None);
    fn GetAllBoundActionInfo() -> Group Dictionary [] (None);
    fn GetBoundActionInfo(actionName: Primitive string) -> Group Dictionary [] (None);
    fn GetCurrentLocalToolIcon() -> Primitive string [] (None);
    fn SetDescription(actionName: Primitive string, description: Primitive string) -> Primitive null [] (None);
    fn SetImage(actionName: Primitive string, image: Primitive string) -> Primitive null [] (None);
    fn SetPosition(actionName: Primitive string, position: DataType UDim2) -> Primitive null [] (None);
    fn SetTitle(actionName: Primitive string, title: Primitive string) -> Primitive null [] (None);
    fn UnbindAction(actionName: Primitive string) -> Primitive null [] (None);
    fn UnbindActivate(userInputTypeForActivation: Enum UserInputType, keyCodeForActivation: Enum KeyCode = "None") -> Primitive null [] (None);
    fn UnbindAllActions() -> Primitive null [] (None);
    fn GetButton(actionName: Primitive string) -> Class Instance [Yields] (None);
    event LocalToolEquipped(toolEquipped: Class Instance) [] (None);
    event LocalToolUnequipped(toolUnequipped: Class Instance) [] (None);
})
