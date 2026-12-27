class!(DepthOfFieldEffect: PostEffect [] {
    prop FarIntensity: Primitive float in "State" [] (None None) [save load] = d::float(0.75);
    prop FocusDistance: Primitive float in "State" [] (None None) [save load] = d::float(0.05);
    prop InFocusRadius: Primitive float in "State" [] (None None) [save load] = d::float(10.0);
    prop NearIntensity: Primitive float in "State" [] (None None) [save load] = d::float(0.75);
})
