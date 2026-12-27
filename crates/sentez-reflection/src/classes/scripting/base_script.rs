class!(BaseScript: LuaSourceContainer [NotCreatable] {
    prop Disabled: Primitive bool in "Behavior" [] (None None) [save load];
    prop Enabled: Primitive bool in "Behavior" [NotReplicated] (None None) [];
    prop LinkedSource: DataType ContentId in "Data" [Deprecated] (None None) [save load];
    prop RunContext: Enum RunContext in "Behavior" [] (None None) [save load];
})
