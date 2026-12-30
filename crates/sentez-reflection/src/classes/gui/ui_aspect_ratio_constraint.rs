class!(UIAspectRatioConstraint: UIConstraint [] {
    prop AspectRatio: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    prop AspectType: Enum AspectType in "Appearance" [] (None None) [save load];
    prop DominantAxis: Enum DominantAxis in "Appearance" [] (None None) [save load];
})
