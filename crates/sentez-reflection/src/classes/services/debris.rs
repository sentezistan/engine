class!(Debris: Instance [NotCreatable Service] {
    prop MaxItems: Primitive int in "Data" [Deprecated] (None None) [save load] = d::int(1000);
    fn AddItem(item: Class Instance, lifetime: Primitive double = "10") -> Primitive null [] (None);
    fn addItem(item: Class Instance, lifetime: Primitive double = "10") -> Primitive null [Deprecated] (None);
})
