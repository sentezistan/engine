class!(AnimationTrack: Instance [NotCreatable] {
    default Capabilities = d::unsupported("SecurityCapabilities");
    default SourceAssetId = d::int(0);
    prop Animation: Class Animation in "Data" [ReadOnly NotReplicated] (None None) [];
    prop IsPlaying: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [];
    prop Length: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
    prop Looped: Primitive bool in "Data" [] (None None) [];
    prop Priority: Enum AnimationPriority in "Data" [] (None None) [save load];
    prop Speed: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
    prop TimePosition: Primitive float in "Data" [NotReplicated] (None None) [load];
    prop WeightCurrent: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
    prop WeightTarget: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
    fn AdjustSpeed(speed: Primitive float = "1") -> Primitive null [CustomLuaState] (None);
    fn AdjustWeight(weight: Primitive float = "1", fadeTime: Primitive float = "0.100000001") -> Primitive null [CustomLuaState] (None);
    fn GetMarkerReachedSignal(name: Primitive string) -> DataType RBXScriptSignal [] (None);
    fn GetParameter(key: Primitive string) -> Group Variant [] (None);
    fn GetParameterDefaults() -> Group Dictionary [] (None);
    fn GetTargetInstance(name: Primitive string) -> Class Instance [] (None);
    fn GetTargetNames() -> Group Array [] (None);
    fn GetTimeOfKeyframe(keyframeName: Primitive string) -> Primitive double [] (None);
    fn Play(fadeTime: Primitive float = "0.100000001", weight: Primitive float = "1", speed: Primitive float = "1") -> Primitive null [CustomLuaState] (None);
    fn SetParameter(key: Primitive string, value: Group Variant) -> Primitive null [] (None);
    fn SetTargetInstance(name: Primitive string, target: Class Instance) -> Primitive null [] (None);
    fn Stop(fadeTime: Primitive float = "0.100000001") -> Primitive null [CustomLuaState] (None);
    event DidLoop() [] (None);
    event Ended() [] (None);
    event KeyframeReached(keyframeName: Primitive string) [] (None);
    event Stopped() [] (None);
})
