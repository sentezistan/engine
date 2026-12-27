class!(AnimationController: Instance [] {
    fn GetPlayingAnimationTracks() -> Group Array [Deprecated] (None);
    fn LoadAnimation(animation: Class Animation) -> Class AnimationTrack [Deprecated] (None);
    event AnimationPlayed(animationTrack: Class AnimationTrack) [Deprecated] (None);
})
