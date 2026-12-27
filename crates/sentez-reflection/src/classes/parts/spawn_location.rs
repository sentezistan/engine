class!(SpawnLocation: Part [] {
    prop AllowTeamChangeOnTouch: Primitive bool in "Teams" [] (None None) [save load];
    prop Duration: Primitive int in "Forcefield" [] (None None) [save load] = d::int(10);
    prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop Neutral: Primitive bool in "Teams" [] (None None) [save load] = d::boolean(true);
    prop TeamColor: DataType BrickColor in "Teams" [] (None None) [save load] = d::int(194);
})
