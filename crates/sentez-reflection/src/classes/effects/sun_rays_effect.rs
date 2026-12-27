class!(SunRaysEffect: PostEffect [] {
    prop Intensity: Primitive float in "State" [] (None None) [save load] = d::float(0.25);
    prop Spread: Primitive float in "State" [] (None None) [save load] = d::float(1.0);
})
