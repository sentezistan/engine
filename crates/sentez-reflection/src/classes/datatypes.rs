//! Datatype, tag and datatype-member names the engine exposes to scripts.
//! `sentez-types/build.rs` reads the `datatype!` lines to generate `sentez_types::names`.

macro_rules! datatype {
    ($name:ident : $($member:ident)*) => {
        (stringify!($name), &[$(stringify!($member)),*] as &[&str])
    };
}

pub static DATATYPES: &[(&str, &[&str])] = &[
    datatype!(CFrame: LookVector RightVector UpVector ToWorldSpace ToObjectSpace PointToWorldSpace PointToObjectSpace VectorToWorldSpace VectorToObjectSpace Lerp Angles ToOrientation ToEulerAnglesXYZ ToEulerAnglesYXZ fromOrientation fromEulerAnglesXYZ fromEulerAnglesYXZ),
    datatype!(CollectionHandle: Query Root GetCount OnAdded OnRemoved OnChanged),
    datatype!(BrickColor: Number Name Color r g b number name palette New Random random),
    datatype!(Color3: Lerp ToHex),
    datatype!(Vector3: Magnitude Cross Lerp Abs Min FuzzyEq),
    datatype!(Ray: Direction),
    datatype!(EnumItem: EnumType),
    datatype!(Enums: GetEnumItems FromValue FromName GetEnums),
    datatype!(RaycastParams: FilterDescendantsInstances RespectCanCollide BruteForceAllSlow AddToFilter IgnoreWater Whitelist),
    datatype!(OverlapParams: MaxParts),
    datatype!(RaycastResult: Distance),
    datatype!(PhysicalProperties: ElasticityWeight),
    datatype!(RBXScriptSignal: Connect ConnectParallel Once Wait),
    datatype!(NumberSequence:),
    datatype!(ColorSequence:),
    datatype!(ProtectedString:),
    datatype!(SharedString:),
    datatype!(Content:),
    datatype!(ContentId:),
    datatype!(Blur:),
    datatype!(Rect: Min Max),
    datatype!(NumberRange:),
    datatype!(Enum:),
    datatype!(Unit: Dot Normal Delta),
    datatype!(RBXScriptConnection: Disconnect),
    datatype!(Hidden:),
    // Members and tags named by engine code that no class declares as a property.
    datatype!(Axes:),
    datatype!(Shared: Fire Rotate Selection Studio B C Connected Deprecated FilterType FrictionWeight Height Width),
    datatype!(Faces: Right Left),
    datatype!(ReadOnly:),
];
