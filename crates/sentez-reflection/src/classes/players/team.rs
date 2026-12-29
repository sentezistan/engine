class!(Team: Instance [] {
    prop AutoAssignable: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop TeamColor: DataType BrickColor in "Data" [] (None None) [save load] = d::int(194);
    fn GetPlayers() -> DataType Instances [] (None);
    event PlayerAdded(player: Class Player) [] (None);
    event PlayerRemoved(player: Class Player) [] (None);
})
