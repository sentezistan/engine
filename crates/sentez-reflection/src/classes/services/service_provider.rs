class!(ServiceProvider: Instance [NotCreatable NotBrowsable] {
    fn FindService(className: Primitive string) -> Class Instance [] (None);
    fn GetService(className: Primitive string) -> Class Instance [] (None);
    fn getService(className: Primitive string) -> Class Instance [Deprecated] (None);
    fn service(className: Primitive string) -> Class Instance [Deprecated] (None);
    event Close() [] (None);
    event ServiceAdded(service: Class Instance) [] (None);
    event ServiceRemoving(service: Class Instance) [] (None);
})
