class!(ImageLabel: GuiLabel [] {
    prop Image: DataType ContentId in "Image" [] (None None) [save load];
    prop ImageColor3: DataType Color3 in "Image" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
    prop ImageContent: DataType Content in "Image" [] (None None) [save load];
    prop ImageRectOffset: DataType Vector2 in "Image" [] (None None) [save load];
    prop ImageRectSize: DataType Vector2 in "Image" [] (None None) [save load];
    prop ImageTransparency: Primitive float in "Image" [] (None None) [save load];
    prop IsLoaded: Primitive bool in "Image" [ReadOnly NotReplicated] (None None) [];
    prop LocalizedImageContent: DataType Content in "Image" [NotReplicated] (RobloxScriptSecurity NotAccessibleSecurity) [load];
    prop ResampleMode: Enum ResamplerMode in "Image" [] (None None) [save load];
    prop ScaleType: Enum ScaleType in "Image" [] (None None) [save load];
    prop SliceCenter: DataType Rect in "Image" [] (None None) [save load];
    prop SliceScale: Primitive float in "Image" [] (None None) [save load] = d::float(1.0);
    prop TileSize: DataType UDim2 in "Image" [] (None None) [save load] = d::udim2(1.0, 0, 1.0, 0);
})
