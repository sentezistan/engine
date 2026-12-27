class!(Atmosphere: Instance [] {
    prop Color: DataType Color3 in "State" [] (None None) [save load] = d::color(0.7843, 0.6667, 0.4235);
    prop Decay: DataType Color3 in "State" [] (None None) [save load] = d::color(0.3608, 0.2353, 0.0549);
    prop Density: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.395);
    prop Glare: Primitive float in "State" [] (None None) [save load];
    prop Haze: Primitive float in "State" [] (None None) [save load];
    prop Offset: Primitive float in "Appearance" [] (None None) [save load];
})
