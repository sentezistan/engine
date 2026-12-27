class!(PlayerScripts: Instance [NotCreatable NotReplicated] {
    default Capabilities = d::unsupported("SecurityCapabilities");
    default SourceAssetId = d::int(0);
    fn ClearComputerCameraMovementModes() -> Primitive null [] (None);
    fn ClearComputerMovementModes() -> Primitive null [] (None);
    fn ClearTouchCameraMovementModes() -> Primitive null [] (None);
    fn ClearTouchMovementModes() -> Primitive null [] (None);
    fn RegisterComputerCameraMovementMode(cameraMovementMode: Enum ComputerCameraMovementMode) -> Primitive null [] (None);
    fn RegisterComputerMovementMode(movementMode: Enum ComputerMovementMode) -> Primitive null [] (None);
    fn RegisterTouchCameraMovementMode(cameraMovementMode: Enum TouchCameraMovementMode) -> Primitive null [] (None);
    fn RegisterTouchMovementMode(movementMode: Enum TouchMovementMode) -> Primitive null [] (None);
})
