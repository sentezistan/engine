class!(Decal: FaceInstance [] {
    prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
    prop Color3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop ColorMap: DataType ContentId in "Appearance" [NotReplicated] (None None) [];
    prop ColorMapContent: DataType Content in "Appearance" [NotReplicated] (None None) [];
    prop EmissiveMaskContent: DataType Content in "Appearance" [] (None None) [save load];
    prop EmissiveStrength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    prop EmissiveTint: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop LocalTransparencyModifier: Primitive float in "Appearance" [Hidden NotReplicated] (None None) [];
    prop MetalnessMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
    prop MetalnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop NormalMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
    prop NormalMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop ResampleMode: Enum ResamplerMode in "Appearance" [] (None None) [save load];
    prop Rotation: Primitive float in "Appearance" [] (None None) [save load];
    prop RoughnessMap: DataType ContentId in "Appearance" [Hidden] (None None) [save load];
    prop RoughnessMapContent: DataType Content in "Appearance" [] (None None) [save load];
    prop Shiny: Primitive float in "Appearance" [NotReplicated Deprecated] (None None) [load];
    prop Specular: Primitive float in "Appearance" [NotReplicated Deprecated] (None None) [load];
    prop Texture: DataType ContentId in "Appearance" [] (None None) [save load];
    prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
    prop TexturePack: DataType ContentId in "Appearance" [] (RobloxSecurity RobloxSecurity) [save load];
    prop TexturePackContent: DataType Content in "Appearance" [] (RobloxSecurity RobloxSecurity) [save load];
    prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
    prop UVOffset: DataType Vector2 in "Appearance" [] (None None) [save load];
    prop UVScale: DataType Vector2 in "Appearance" [] (None None) [save load] = d::vector2(1.0, 1.0);
    prop ZIndex: Primitive int in "Appearance" [] (None None) [save load] = d::int(1);
})
