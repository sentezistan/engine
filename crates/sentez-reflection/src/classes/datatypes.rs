//! Datatype, tag and datatype-member names the engine exposes to scripts.
//! `sentez-types/build.rs` reads the `datatype!` lines to generate `sentez_types::names`.

macro_rules! datatype {
    ($name:ident : $($member:ident)*) => {
        (stringify!($name), &[$(stringify!($member)),*] as &[&str])
    };
}

pub static DATATYPES: &[(&str, &[&str])] = &[
    datatype!(CFrame: LookVector RightVector UpVector ToWorldSpace ToObjectSpace PointToWorldSpace PointToObjectSpace VectorToWorldSpace VectorToObjectSpace Lerp Angles),
    datatype!(Color3: Lerp ToHex),
    datatype!(Vector3: Cross Lerp Abs Min FuzzyEq),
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
    datatype!(Blur:),
    datatype!(ReadOnly:),
];
