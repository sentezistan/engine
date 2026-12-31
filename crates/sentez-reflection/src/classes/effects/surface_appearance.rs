class!(SurfaceAppearance: Instance [] {
    prop Color: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop NormalMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop NormalMap: DataType ContentId in "Appearance" [] (None None) [save load];
    prop RoughnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop RoughnessMap: DataType ContentId in "Appearance" [] (None None) [save load];
    prop MetalnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop MetalnessMap: DataType ContentId in "Appearance" [] (None None) [save load];
    prop ColorMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop ColorMap: DataType ContentId in "Appearance" [] (None None) [save load];
})
