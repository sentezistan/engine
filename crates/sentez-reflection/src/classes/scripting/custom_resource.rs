class!(CustomResource: Instance [] {
    prop Schema: Class ResourceSchema in "Data" [] (None None) [save load];
    fn GetField(field: Primitive string) -> Group Variant [] (None);
    fn SetField(field: Primitive string, value: Group Variant) -> Primitive null [] (None);
    fn ResetField(field: Primitive string) -> Primitive null [] (None);
})
