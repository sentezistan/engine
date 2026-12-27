class!(Constraint: Instance [NotCreatable] {
    prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
    prop Attachment0: Class Attachment in "Attachments" [] (None None) [save load];
    prop Attachment1: Class Attachment in "Attachments" [] (None None) [save load];
    prop Color: DataType BrickColor in "Appearance" [] (None None) [save load] = d::int(23);
    prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
    prop Visible: Primitive bool in "Appearance" [] (None None) [save load];
    fn GetDebugAppliedForce(bodyId: Primitive int) -> DataType Vector3 [Deprecated] (None);
    fn GetDebugAppliedTorque(bodyId: Primitive int) -> DataType Vector3 [Deprecated] (None);
})
