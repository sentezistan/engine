class!(Sky: Instance [] {
    prop CelestialBodiesShown: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
    prop MoonAngularSize: Primitive float in "Appearance" [] (None None) [save load] = d::float(11.0);
    prop MoonTextureContent: DataType Content in "Appearance" [] (None None) [save load];
    prop MoonTextureId: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/moon");
    prop SkyboxBackContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SkyboxBk: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxDn: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxDownContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SkyboxFrontContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SkyboxFt: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxLeftContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SkyboxLf: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxOrientation: DataType Vector3 in "Appearance" [] (None None) [save load];
    prop SkyboxRightContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SkyboxRt: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxUp: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/clouds");
    prop SkyboxUpContent: DataType Content in "Appearance" [] (None None) [save load];
    prop StarCount: Primitive int in "Appearance" [] (None None) [save load] = d::int(3000);
    prop SunAngularSize: Primitive float in "Appearance" [] (None None) [save load] = d::float(21.0);
    prop SunTextureContent: DataType Content in "Appearance" [] (None None) [save load];
    prop SunTextureId: DataType ContentId in "Appearance" [] (None None) [save load] = d::content("builtin://sky/sun");
})
