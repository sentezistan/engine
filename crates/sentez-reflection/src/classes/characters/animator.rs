class!(Animator: Instance [] {
    prop EvaluationThrottled: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
    prop PreferLodEnabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop RootMotion: DataType CFrame in "Behavior" [ReadOnly NotReplicated NotBrowsable] (None None) [];
    prop RootMotionWeight: Primitive float in "Behavior" [ReadOnly NotReplicated NotBrowsable] (None None) [];
    fn ApplyJointVelocities(motors: Group Variant) -> Primitive null [] (None);
    fn GetPlayingAnimationTracks() -> Group Array [] (None);
    fn GetTrackByAnimationId(animationId: DataType ContentId) -> Class AnimationTrack [] (None);
    fn LoadAnimation(animation: Class Animation) -> Class AnimationTrack [] (None);
    fn RegisterEvaluationParallelCallback(callback: DataType Function) -> Primitive null [] (None);
    fn StepAnimations(deltaTime: Primitive float) -> Primitive null [] (None);
    event AnimationPlayed(animationTrack: Class AnimationTrack) [] (None);
})
