class!(NumberValue: ValueBase [] {
    prop Value: Primitive double in "Data" [] (None None) [save load];
    event Changed(value: Primitive double) [] (None);
    event changed(value: Primitive double) [Deprecated] (None);
})
