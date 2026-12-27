class!(BloomEffect: PostEffect [] {
    prop Intensity: Primitive float in "State" [] (None None) [save load] = d::float(0.4);
    prop Size: Primitive float in "State" [] (None None) [save load] = d::float(24.0);
    prop Threshold: Primitive float in "State" [] (None None) [save load] = d::float(0.95);
})
