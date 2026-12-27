class!(TriangleMeshPart: BasePart [NotCreatable NotBrowsable] {
    prop CollisionFidelity: Enum CollisionFidelity in "Collision" [NotReplicated] (None None) [load];
    prop CollisionPrecision: Primitive float in "Collision" [NotReplicated] (None PluginSecurity) [load];
    prop FluidFidelity: Enum FluidFidelity in "Behavior" [NotReplicated] (None None) [load];
    prop MeshSize: DataType Vector3 in "Data" [ReadOnly NotReplicated] (None None) [];
    prop UnscaledCofm: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
    prop UnscaledVolInertiaDiags: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::vector3(0.16666666, 0.16666666, 0.16666666);
    prop UnscaledVolInertiaOffDiags: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
    prop UnscaledVolume: Primitive float in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::float(1.0);
})
