class!(MeshPart: TriangleMeshPart [] {
    default BottomSurface = d::item("SurfaceType", 0);
    default TopSurface = d::item("SurfaceType", 0);
    default UnscaledVolInertiaDiags = d::vector3(1.6666664e-31, 1.6666664e-31, 1.6666664e-31);
    default UnscaledVolume = d::float(9.999998999999999e-19);
    prop DoubleSided: Primitive bool in "Appearance" [] (None None) [save load];
    prop HasJointOffset: Primitive bool in "Appearance" [Hidden Deprecated] (None NotAccessibleSecurity) [save load];
    prop HasSkinnedMesh: Primitive bool in "Appearance" [Hidden] (None NotAccessibleSecurity) [save load];
    prop JointOffset: DataType Vector3 in "Data" [Hidden Deprecated] (None NotAccessibleSecurity) [save load];
    prop MeshContent: DataType Content in "Appearance" [] (None NotAccessibleSecurity) [save load];
    prop MeshId: DataType ContentId in "Appearance" [] (None NotAccessibleSecurity) [save load];
    prop RenderFidelity: Enum RenderFidelity in "Appearance" [NotReplicated] (None None) [save load];
    prop TextureContent: DataType Content in "Appearance" [] (None None) [save load];
    prop TextureID: DataType ContentId in "Appearance" [] (None None) [save load];
    fn ApplyMesh(meshPart: Class Instance) -> Primitive null [] (None);
    fn GetSurfaceSlotsAsync() -> Group Array [Yields] (None);
})
