class!(StringValue: ValueBase [] {
    prop Value: Primitive string in "Data" [] (None None) [save load];
    event Changed(value: Primitive string) [] (None);
    event changed(value: Primitive string) [Deprecated] (None);
})
