class!(UISizeConstraint: UIConstraint [] {
    prop MinSize: DataType Vector2 in "Appearance" [] (None None) [save load] = d::vector2(0.0, 0.0);
    prop MaxSize: DataType Vector2 in "Appearance" [] (None None) [save load] = d::vector2(f32::MAX, f32::MAX);
})
