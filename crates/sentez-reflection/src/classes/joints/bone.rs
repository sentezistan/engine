class!(Bone: Attachment [] {
    prop Transform: DataType CFrame in "Transform" [NotReplicated] (None None) [load];
    prop TransformedCFrame: DataType CFrame in "Derived Data" [Hidden ReadOnly NotReplicated] (None None) [];
    prop TransformedWorldCFrame: DataType CFrame in "Derived World Data" [ReadOnly NotReplicated] (None None) [];
})
