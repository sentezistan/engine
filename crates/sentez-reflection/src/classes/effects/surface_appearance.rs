class!(SurfaceAppearance: Instance [] {
    prop Color: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop ColorMap: DataType ContentId in "Appearance" [] (None None) [save load];
})
