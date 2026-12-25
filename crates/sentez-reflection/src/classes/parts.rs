//! Parts, models, cameras and meshes.

// The recorded camera rotation is one ulp away from FRAC_1_SQRT_2; keep the exact value.
#![allow(clippy::approx_constant)]

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(DataModelMesh: Instance [NotCreatable NotBrowsable] {
        prop Offset: DataType Vector3 in "Data" [] (None None) [save load];
        prop Scale: DataType Vector3 in "Data" [] (None None) [save load] = d::vector3(1.0, 1.0, 1.0);
        prop VertexColor: DataType Vector3 in "Data" [] (None None) [save load] = d::vector3(1.0, 1.0, 1.0);
    }),
    class!(PVInstance: Instance [NotCreatable NotBrowsable] {
        prop Origin: DataType CFrame in "Transform" [NotReplicated NotScriptable] (None None) [];
        prop "Pivot Offset": DataType CFrame in "Pivot" [NotReplicated NotScriptable] (None None) [];
        fn GetPivot() -> DataType CFrame [] (None);
        fn PivotTo(targetCFrame: DataType CFrame) -> Primitive null [] (None);
    }),
    class!(BasePart: PVInstance [NotCreatable NotBrowsable] {
        prop Anchored: Primitive bool in "Part" [] (None None) [save load];
        prop AssemblyAngularVelocity: DataType Vector3 in "Assembly" [NotReplicated] (None None) [load];
        prop AssemblyCenterOfMass: DataType Vector3 in "Assembly" [ReadOnly NotReplicated] (None None) [];
        prop AssemblyLinearVelocity: DataType Vector3 in "Assembly" [NotReplicated] (None None) [load];
        prop AssemblyMass: Primitive float in "Assembly" [ReadOnly NotReplicated] (None None) [];
        prop AssemblyRootPart: Class BasePart in "Assembly" [ReadOnly NotReplicated] (None None) [];
        prop AudioCanCollide: Primitive bool in "Collision" [] (None None) [save load] = d::boolean(true);
        prop BackParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop BackParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop BackSurface: Enum SurfaceType in "Surface" [] (None None) [save load];
        prop BackSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop BottomParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop BottomParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop BottomSurface: Enum SurfaceType in "Surface" [] (None None) [save load] = d::item("SurfaceType", 4);
        prop BottomSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop BrickColor: DataType BrickColor in "Appearance" [NotReplicated] (None None) [load];
        prop CFrame: DataType CFrame in "Transform" [] (None None) [save load];
        prop CanCollide: Primitive bool in "Collision" [] (None None) [save load] = d::boolean(true);
        prop CanQuery: Primitive bool in "Collision" [] (None None) [save load] = d::boolean(true);
        prop CanTouch: Primitive bool in "Collision" [] (None None) [save load] = d::boolean(true);
        prop CastShadow: Primitive bool in "Appearance" [] (None None) [save load] = d::boolean(true);
        prop CenterOfMass: DataType Vector3 in "Part" [ReadOnly NotReplicated] (None None) [];
        prop CollisionGroup: Primitive string in "Collision" [NotReplicated] (None None) [save load] = d::string("Default");
        prop CollisionGroupId: Primitive int in "Collision" [NotReplicated Deprecated] (None None) [save load];
        prop Color: DataType Color3 in "Appearance" [NotReplicated] (None None) [load] = d::color(0.6392157, 0.63529414, 0.64705884);
        prop CurrentPhysicalProperties: DataType PhysicalProperties in "Part" [ReadOnly NotReplicated] (None None) [];
        prop CustomPhysicalProperties: DataType PhysicalProperties in "Part" [] (None None) [save load];
        prop Elasticity: Primitive float in "Part" [Hidden NotReplicated Deprecated] (None None) [load];
        prop EnableFluidForces: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop ExtentsCFrame: DataType CFrame in "Transform" [ReadOnly NotReplicated] (None None) [];
        prop ExtentsSize: DataType Vector3 in "Transform" [ReadOnly NotReplicated] (None None) [];
        prop Friction: Primitive float in "Part" [Hidden NotReplicated Deprecated] (None None) [load];
        prop FrontParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop FrontParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop FrontSurface: Enum SurfaceType in "Surface" [] (None None) [save load];
        prop FrontSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop LeftParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop LeftParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop LeftSurface: Enum SurfaceType in "Surface" [] (None None) [save load];
        prop LeftSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop LocalTransparencyModifier: Primitive float in "Data" [Hidden NotReplicated] (None None) [];
        prop Locked: Primitive bool in "Data" [] (None None) [save load];
        prop Mass: Primitive float in "Part" [ReadOnly NotReplicated] (None None) [];
        prop Massless: Primitive bool in "Part" [] (None None) [save load];
        prop Material: Enum Material in "Appearance" [] (None None) [save load] = d::item("Material", 256);
        prop MaterialVariant: Primitive string in "Appearance" [NotReplicated] (None None) [];
        prop Orientation: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop PivotOffset: DataType CFrame in "Pivot" [] (None None) [save load];
        prop Position: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop ReceiveAge: Primitive float in "Part" [Hidden ReadOnly NotReplicated] (None None) [];
        prop Reflectance: Primitive float in "Appearance" [] (None None) [save load];
        prop ResizeIncrement: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [];
        prop ResizeableFaces: DataType Faces in "Data" [ReadOnly NotReplicated] (None None) [];
        prop RightParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop RightParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop RightSurface: Enum SurfaceType in "Surface" [] (None None) [save load];
        prop RightSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop RootPriority: Primitive int in "Part" [] (None None) [save load];
        prop RotVelocity: DataType Vector3 in "Data" [Hidden Deprecated] (None None) [save load];
        prop Rotation: DataType Vector3 in "Data" [NotReplicated] (None None) [load];
        prop Size: DataType Vector3 in "Transform" [NotReplicated] (None None) [load] = d::vector3(4.0, 1.2, 2.0);
        prop SpecificGravity: Primitive float in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        prop TopParamA: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(-0.5);
        prop TopParamB: Primitive float in "Surface Inputs" [Hidden Deprecated] (None None) [save load] = d::float(0.5);
        prop TopSurface: Enum SurfaceType in "Surface" [] (None None) [save load] = d::item("SurfaceType", 3);
        prop TopSurfaceInput: Enum InputType in "Surface Inputs" [Hidden Deprecated] (None None) [save load];
        prop Transparency: Primitive float in "Appearance" [] (None None) [save load];
        prop Velocity: DataType Vector3 in "Data" [Hidden Deprecated] (None None) [save load];
        prop brickColor: DataType BrickColor in "Appearance" [NotReplicated Deprecated] (None None) [load];
        fn AngularAccelerationToTorque(angAcceleration: DataType Vector3, angVelocity: DataType Vector3 = "0, 0, 0") -> DataType Vector3 [] (None);
        fn ApplyAngularImpulse(impulse: DataType Vector3) -> Primitive null [] (None);
        fn ApplyImpulse(impulse: DataType Vector3) -> Primitive null [] (None);
        fn ApplyImpulseAtPosition(impulse: DataType Vector3, position: DataType Vector3) -> Primitive null [] (None);
        fn BindToCollisionSummaries(callback: DataType Function) -> DataType RBXScriptConnection [] (None);
        fn BreakJoints() -> Primitive null [Deprecated] (None);
        fn CanCollideWith(part: Class BasePart) -> Primitive bool [] (None);
        fn CanSetNetworkOwnership() -> Group Tuple [] (None);
        fn GetClosestPointOnSurface(position: DataType Vector3) -> DataType Vector3 [] (None);
        fn GetConnectedParts(recursive: Primitive bool = "false") -> DataType Instances [] (None);
        fn GetJoints() -> DataType Instances [] (None);
        fn GetMass() -> Primitive float [] (None);
        fn GetNetworkOwner() -> Class Instance [] (None);
        fn GetNetworkOwnershipAuto() -> Primitive bool [] (None);
        fn GetNoCollisionConstraints() -> DataType Instances [] (None);
        fn GetRenderCFrame() -> DataType CFrame [Deprecated] (None);
        fn GetRootPart() -> Class Instance [Deprecated] (None);
        fn GetTouchingParts() -> DataType Instances [] (None);
        fn GetVelocityAtPosition(position: DataType Vector3) -> DataType Vector3 [] (None);
        fn IsGrounded() -> Primitive bool [] (None);
        fn MakeJoints() -> Primitive null [Deprecated] (None);
        fn Resize(normalId: Enum NormalId, deltaAmount: Primitive int) -> Primitive bool [] (None);
        fn SetNetworkOwner(playerInstance: Class Player = "nil") -> Primitive null [] (None);
        fn SetNetworkOwnershipAuto() -> Primitive null [] (None);
        fn TorqueToAngularAcceleration(torque: DataType Vector3, angVelocity: DataType Vector3 = "0, 0, 0") -> DataType Vector3 [] (None);
        fn breakJoints() -> Primitive null [Deprecated] (None);
        fn getMass() -> Primitive float [Deprecated] (None);
        fn makeJoints() -> Primitive null [Deprecated] (None);
        fn resize(normalId: Enum NormalId, deltaAmount: Primitive int) -> Primitive bool [Deprecated] (None);
        fn IntersectAsync(parts: DataType Instances, collisionfidelity: Enum CollisionFidelity = "Default", renderFidelity: Enum RenderFidelity = "Automatic") -> Class Instance [Yields] (None);
        fn SubtractAsync(parts: DataType Instances, collisionfidelity: Enum CollisionFidelity = "Default", renderFidelity: Enum RenderFidelity = "Automatic") -> Class Instance [Yields] (None);
        fn UnionAsync(parts: DataType Instances, collisionfidelity: Enum CollisionFidelity = "Default", renderFidelity: Enum RenderFidelity = "Automatic") -> Class Instance [Yields] (None);
        event LocalSimulationTouched(part: Class BasePart) [Deprecated] (None);
        event OutfitChanged() [Deprecated] (None);
        event StoppedTouching(otherPart: Class BasePart) [Deprecated] (None);
        event TouchEnded(otherPart: Class BasePart) [] (None);
        event Touched(otherPart: Class BasePart) [] (None);
    }),
    class!(BevelMesh: DataModelMesh [NotCreatable NotBrowsable Deprecated] {
    }),
    class!(Camera: PVInstance [NotReplicated] {
        prop CFrame: DataType CFrame in "Data" [] (None None) [save load] = d::cframe([0.0, 20.0, 20.0], [[1.0, -0.0, 0.0], [0.0, 0.7071068, -0.7071068], [-0.0, 0.7071068, 0.7071068]]);
        prop CameraSubject: Class Instance in "Camera" [] (None None) [save load];
        prop CameraType: Enum CameraType in "Camera" [] (None None) [save load];
        prop CoordinateFrame: DataType CFrame in "Data" [Hidden NotReplicated Deprecated] (None None) [load];
        prop DiagonalFieldOfView: Primitive float in "Camera" [NotReplicated] (None None) [];
        prop FieldOfView: Primitive float in "Camera" [] (None None) [save load] = d::float(70.0);
        prop FieldOfViewMode: Enum FieldOfViewMode in "Camera" [] (None None) [save load];
        prop Focus: DataType CFrame in "Data" [] (None None) [save load] = d::cframe([0.0, 0.0, -5.0], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        prop HeadLocked: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop HeadScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
        prop MaxAxisFieldOfView: Primitive float in "Camera" [NotReplicated] (None None) [];
        prop NearPlaneZ: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop OrthographicMode: Enum OrthographicMode in "Camera" [] (None None) [save load];
        prop OrthographicSize: Primitive float in "Camera" [] (None None) [save load] = d::float(35.0);
        prop ProjectionType: Enum ProjectionType in "Camera" [] (None None) [save load];
        prop VRTiltAndRollEnabled: Primitive bool in "Data" [] (None None) [save load];
        prop ViewStretch: Primitive float in "Camera" [] (None None) [save load];
        prop ViewportSize: DataType Vector2 in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop focus: DataType CFrame in "Data" [NotReplicated Deprecated] (None None) [load];
        fn GetLargestCutoffDistance(ignoreList: DataType Instances) -> Primitive float [Deprecated] (None);
        fn GetPanSpeed() -> Primitive float [Deprecated] (None);
        fn GetPartsObscuringTarget(castPoints: Group Array, ignoreList: DataType Instances) -> DataType Instances [] (None);
        fn GetRenderCFrame() -> DataType CFrame [] (None);
        fn GetRoll() -> Primitive float [] (None);
        fn GetTiltSpeed() -> Primitive float [Deprecated] (None);
        fn Interpolate(endPos: DataType CFrame, endFocus: DataType CFrame, duration: Primitive float) -> Primitive null [Deprecated] (None);
        fn PanUnits(units: Primitive int) -> Primitive null [Deprecated] (None);
        fn ScreenPointToRay(x: Primitive float, y: Primitive float, depth: Primitive float = "0") -> DataType Ray [] (None);
        fn SetCameraPanMode(mode: Enum CameraPanMode = "Classic") -> Primitive null [Deprecated] (None);
        fn SetRoll(rollAngle: Primitive float) -> Primitive null [] (None);
        fn TiltUnits(units: Primitive int) -> Primitive bool [Deprecated] (None);
        fn ViewportPointToRay(x: Primitive float, y: Primitive float, depth: Primitive float = "0") -> DataType Ray [] (None);
        fn WorldToScreenPoint(worldPoint: DataType Vector3) -> Group Tuple [] (None);
        fn WorldToViewportPoint(worldPoint: DataType Vector3) -> Group Tuple [] (None);
        fn Zoom(distance: Primitive float) -> Primitive bool [] (RobloxScriptSecurity);
        fn ZoomToExtents(boundingBoxCFrame: DataType CFrame, boundingBoxSize: DataType Vector3) -> Primitive null [] (None);
        event InterpolationFinished() [] (None);
    }),
    class!(FileMesh: DataModelMesh [] {
        prop MeshContent: DataType Content in "Data" [] (None None) [save load];
        prop MeshId: DataType ContentId in "Data" [] (None None) [save load];
        prop TextureContent: DataType Content in "Data" [] (None None) [save load];
        prop TextureId: DataType ContentId in "Data" [] (None None) [save load];
    }),
    class!(Model: PVInstance [] {
        prop ExplorerIconContent: DataType Content in "Appearance" [] (None None) [save load];
        prop LevelOfDetail: Enum ModelLevelOfDetail in "Appearance" [] (None None) [save load];
        prop ModelStreamingMode: Enum ModelStreamingMode in "Behavior" [] (None None) [save load];
        prop PrimaryPart: Class BasePart in "Pivot" [] (None None) [save load];
        prop Scale: Primitive float in "Pivot" [NotReplicated NotScriptable] (None None) [] = d::float(1.0);
        prop WorldPivot: DataType CFrame in "Pivot" [NotReplicated] (None None) [];
        fn AddPersistentPlayer(playerInstance: Class Player = "nil") -> Primitive null [] (None);
        fn BreakJoints() -> Primitive null [Deprecated] (None);
        fn GetBoundingBox() -> DataType CFrame [] (None);
        fn GetExtentsSize() -> DataType Vector3 [] (None);
        fn GetModelCFrame() -> DataType CFrame [Deprecated] (None);
        fn GetModelSize() -> DataType Vector3 [Deprecated] (None);
        fn GetPersistentPlayers() -> DataType Instances [] (None);
        fn GetPrimaryPartCFrame() -> DataType CFrame [Deprecated] (None);
        fn GetScale() -> Primitive float [] (None);
        fn MakeJoints() -> Primitive null [Deprecated] (None);
        fn MoveTo(position: DataType Vector3) -> Primitive null [] (None);
        fn RemovePersistentPlayer(playerInstance: Class Player = "nil") -> Primitive null [] (None);
        fn ResetOrientationToIdentity() -> Primitive null [Deprecated] (None);
        fn ScaleTo(newScaleFactor: Primitive float) -> Primitive null [] (None);
        fn SetIdentityOrientation() -> Primitive null [Deprecated] (None);
        fn SetPrimaryPartCFrame(cframe: DataType CFrame) -> Primitive null [Deprecated] (None);
        fn TranslateBy(delta: DataType Vector3) -> Primitive null [] (None);
        fn breakJoints() -> Primitive null [Deprecated] (None);
        fn makeJoints() -> Primitive null [Deprecated] (None);
        fn move(location: DataType Vector3) -> Primitive null [Deprecated] (None);
        fn moveTo(location: DataType Vector3) -> Primitive null [Deprecated] (None);
    }),
    class!(Actor: Model [] {
        fn BindToMessage(topic: Primitive string, function: DataType Function) -> DataType RBXScriptConnection [] (None);
        fn BindToMessageParallel(topic: Primitive string, function: DataType Function) -> DataType RBXScriptConnection [] (None);
        fn SendMessage(topic: Primitive string, message: Group Tuple) -> Primitive null [] (None);
    }),
    class!(BackpackItem: Model [NotCreatable] {
        prop TextureContent: DataType Content in "Data" [] (None None) [save load];
        prop TextureId: DataType ContentId in "Data" [] (None None) [save load];
    }),
    class!(BlockMesh: BevelMesh [] {
    }),
    class!(CornerWedgePart: BasePart [] {
        default BottomSurface = d::item("SurfaceType", 0);
        default Size = d::vector3(2.0, 2.0, 2.0);
        default TopSurface = d::item("SurfaceType", 0);
    }),
    class!(CylinderMesh: BevelMesh [Deprecated] {
    }),
    class!(FormFactorPart: BasePart [NotCreatable] {
        prop FormFactor: Enum FormFactor in "Part" [NotReplicated Deprecated] (None None) [load] = d::item("FormFactor", 1);
        prop formFactor: Enum FormFactor in "Part" [Hidden NotReplicated Deprecated] (None None) [load];
    }),
    class!(ProceduralModel: Model [] {
        prop GenerationError: Primitive string in "Behavior" [ReadOnly NotReplicated] (None None) [save];
        prop Generator: Class ModuleScript in "Behavior" [] (None None) [save load];
        prop Size: DataType Vector3 in "Transform" [] (None None) [save load] = d::vector3(12.0, 12.0, 12.0);
        fn ForceGeneration() -> Primitive bool [] (None);
        fn WaitForGenerationAsync() -> Primitive bool [Yields] (None);
    }),
    class!(SpecialMesh: FileMesh [] {
        prop MeshType: Enum MeshType in "Data" [] (None None) [save load];
    }),
    class!(Terrain: BasePart [NotCreatable] {
        default Anchored = d::boolean(true);
        default Locked = d::boolean(true);
        default Size = d::vector3(2044.0, 252.0, 2044.0);
        prop Decoration: Primitive bool in "Appearance" [] (None None) [save load];
        prop GrassLength: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.7);
        prop IsSmooth: Primitive bool in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        prop MaterialColors: DataType BinaryString in "Appearance" [NotScriptable] (None None) [save load];
        prop MaxExtents: DataType Region3int16 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop SmoothVoxelsUpgraded: Primitive bool in "Appearance" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop WaterColor: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.05, 0.33, 0.36);
        prop WaterReflectance: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop WaterTransparency: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.3);
        prop WaterWaveSize: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop WaterWaveSpeed: Primitive float in "Appearance" [] (None None) [save load] = d::float(10.0);
        fn AutowedgeCell(x: Primitive int, y: Primitive int, z: Primitive int) -> Primitive bool [Deprecated] (None);
        fn AutowedgeCells(region: DataType Region3int16) -> Primitive null [Deprecated] (None);
        fn CellCenterToWorld(x: Primitive int, y: Primitive int, z: Primitive int) -> DataType Vector3 [] (None);
        fn CellCornerToWorld(x: Primitive int, y: Primitive int, z: Primitive int) -> DataType Vector3 [] (None);
        fn Clear() -> Primitive null [] (None);
        fn ClearVoxelsAsync_beta(region: DataType Region3, channelIds: Group Array) -> Primitive null [CustomLuaState] (None);
        fn ConvertToSmooth() -> Primitive null [Deprecated] (PluginSecurity);
        fn CopyRegion(region: DataType Region3int16) -> Class TerrainRegion [] (None);
        fn CountCells() -> Primitive int [] (None);
        fn FillBall(center: DataType Vector3, radius: Primitive float, material: Enum Material) -> Primitive null [] (None);
        fn FillBlock(cframe: DataType CFrame, size: DataType Vector3, material: Enum Material) -> Primitive null [] (None);
        fn FillCylinder(cframe: DataType CFrame, height: Primitive float, radius: Primitive float, material: Enum Material) -> Primitive null [] (None);
        fn FillRegion(region: DataType Region3, resolution: Primitive float, material: Enum Material) -> Primitive null [] (None);
        fn FillWedge(cframe: DataType CFrame, size: DataType Vector3, material: Enum Material) -> Primitive null [] (None);
        fn GetCell(x: Primitive int, y: Primitive int, z: Primitive int) -> Group Tuple [Deprecated] (None);
        fn GetMaterialColor(material: Enum Material) -> DataType Color3 [] (None);
        fn GetMaterialSlot(slotIndex: Primitive int) -> Group Tuple [] (None);
        fn GetWaterCell(x: Primitive int, y: Primitive int, z: Primitive int) -> Group Tuple [Deprecated] (None);
        fn IterateVoxelsAsync_beta(region: DataType Region3, resolution: Primitive int, channelIds: Group Array) -> Class TerrainIterateOperation [CustomLuaState] (None);
        fn ModifyVoxelsAsync_beta(region: DataType Region3, resolution: Primitive int, channelIds: Group Array) -> Class TerrainModifyOperation [CustomLuaState] (None);
        fn PasteRegion(region: Class TerrainRegion, corner: DataType Vector3int16, pasteEmptyCells: Primitive bool) -> Primitive null [] (None);
        fn ReadVoxelChannels(region: DataType Region3, resolution: Primitive float, channelIds: Group Array) -> Group Dictionary [CustomLuaState] (None);
        fn ReadVoxels(region: DataType Region3, resolution: Primitive float) -> Group Tuple [CustomLuaState] (None);
        fn ReadVoxelsAsync_beta(region: DataType Region3, resolution: Primitive int, channelIds: Group Array) -> Class TerrainReadOperation [CustomLuaState] (None);
        fn ReplaceMaterial(region: DataType Region3, resolution: Primitive float, sourceMaterial: Enum Material, targetMaterial: Enum Material) -> Primitive null [] (None);
        fn ResetMaterialSlot(slotIndex: Primitive int) -> Primitive null [] (None);
        fn SetCell(x: Primitive int, y: Primitive int, z: Primitive int, material: Enum CellMaterial, block: Enum CellBlock, orientation: Enum CellOrientation) -> Primitive null [Deprecated] (None);
        fn SetCells(region: DataType Region3int16, material: Enum CellMaterial, block: Enum CellBlock, orientation: Enum CellOrientation) -> Primitive null [Deprecated] (None);
        fn SetMaterialColor(material: Enum Material, value: DataType Color3) -> Primitive null [] (None);
        fn SetMaterialSlot(slotIndex: Primitive int, baseMaterial: Enum Material, materialVariant: Primitive string, color: DataType Color3) -> Primitive null [] (None);
        fn SetWaterCell(x: Primitive int, y: Primitive int, z: Primitive int, force: Enum WaterForce, direction: Enum WaterDirection) -> Primitive null [Deprecated] (None);
        fn WorldToCell(position: DataType Vector3) -> DataType Vector3 [] (None);
        fn WorldToCellPreferEmpty(position: DataType Vector3) -> DataType Vector3 [] (None);
        fn WorldToCellPreferSolid(position: DataType Vector3) -> DataType Vector3 [] (None);
        fn WriteVoxelChannels(region: DataType Region3, resolution: Primitive float, channels: Group Dictionary) -> Primitive null [CustomLuaState] (None);
        fn WriteVoxels(region: DataType Region3, resolution: Primitive float, materials: Group Array, occupancy: Group Array) -> Primitive null [CustomLuaState] (None);
        fn WriteVoxelsAsync_beta(region: DataType Region3, resolution: Primitive int, channelIds: Group Array) -> Class TerrainWriteOperation [CustomLuaState] (None);
    }),
    class!(TriangleMeshPart: BasePart [NotCreatable NotBrowsable] {
        prop CollisionFidelity: Enum CollisionFidelity in "Collision" [NotReplicated] (None None) [load];
        prop CollisionPrecision: Primitive float in "Collision" [NotReplicated] (None PluginSecurity) [load];
        prop FluidFidelity: Enum FluidFidelity in "Behavior" [NotReplicated] (None None) [load];
        prop MeshSize: DataType Vector3 in "Data" [ReadOnly NotReplicated] (None None) [];
        prop UnscaledCofm: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
        prop UnscaledVolInertiaDiags: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::vector3(0.16666666, 0.16666666, 0.16666666);
        prop UnscaledVolInertiaOffDiags: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
        prop UnscaledVolume: Primitive float in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::float(1.0);
    }),
    class!(TrussPart: BasePart [] {
        default BackSurface = d::item("SurfaceType", 5);
        default BottomSurface = d::item("SurfaceType", 5);
        default FrontSurface = d::item("SurfaceType", 5);
        default LeftSurface = d::item("SurfaceType", 5);
        default RightSurface = d::item("SurfaceType", 5);
        default Size = d::vector3(2.0, 2.0, 2.0);
        default TopSurface = d::item("SurfaceType", 5);
        prop Style: Enum Style in "Part" [NotReplicated] (None None) [load];
    }),
    class!(VehicleSeat: BasePart [] {
        prop AreHingesDetected: Primitive int in "Control" [ReadOnly NotReplicated] (None None) [];
        prop Disabled: Primitive bool in "Control" [] (None None) [save load];
        prop HeadsUpDisplay: Primitive bool in "Control" [] (None None) [save load] = d::boolean(true);
        prop MaxSpeed: Primitive float in "Control" [] (None None) [save load] = d::float(25.0);
        prop Occupant: Class Humanoid in "Control" [ReadOnly NotReplicated] (None None) [];
        prop Steer: Primitive int in "Control" [NotReplicated] (None None) [save load];
        prop SteerFloat: Primitive float in "Control" [] (None None) [save load];
        prop Throttle: Primitive int in "Control" [NotReplicated] (None None) [save load];
        prop ThrottleFloat: Primitive float in "Control" [] (None None) [save load];
        prop Torque: Primitive float in "Control" [] (None None) [save load] = d::float(10.0);
        prop TurnSpeed: Primitive float in "Control" [] (None None) [save load] = d::float(1.0);
        fn Sit(humanoid: Class Instance) -> Primitive null [] (None);
    }),
    class!(WorldRoot: Model [NotCreatable] {
        prop AutoSimulate: Primitive bool in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::boolean(true);
        prop GravityDirection: DataType Vector3 in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::vector3(0.0, -1.0, 0.0);
        prop SimulationRate: Primitive float in "Behavior" [Hidden] (RobloxSecurity RobloxSecurity) [save load] = d::float(1.0);
        prop Wind: Primitive float in "AirProperties" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
        prop WindDirection: DataType Vector3 in "AirProperties" [Hidden] (RobloxSecurity RobloxSecurity) [save load];
        fn ArePartsTouchingOthers(partList: DataType Instances, overlapIgnored: Primitive float = "0.000199999995") -> Primitive bool [] (None);
        fn Blockcast(cframe: DataType CFrame, size: DataType Vector3, direction: DataType Vector3, params: DataType RaycastParams = "RaycastParams{IgnoreWater=false, Margin=0, SizeGradient=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType "RaycastResult?" [] (None);
        fn BulkMoveTo(partList: DataType Instances, cframeList: Group Array, eventMode: Enum BulkMoveMode = "FireAllEvents") -> Primitive null [] (None);
        fn CollisionGroupSetCollidable(name1: Primitive string, name2: Primitive string, collidable: Primitive bool) -> Primitive null [] (None);
        fn CollisionGroupsAreCollidable(name1: Primitive string, name2: Primitive string) -> Primitive bool [] (None);
        fn FindPartOnRay(ray: DataType Ray, ignoreDescendantsInstance: Class Instance = "nil", terrainCellsAreCubes: Primitive bool = "false", ignoreWater: Primitive bool = "false") -> Group Tuple [Deprecated] (None);
        fn FindPartOnRayWithIgnoreList(ray: DataType Ray, ignoreDescendantsTable: DataType Instances, terrainCellsAreCubes: Primitive bool = "false", ignoreWater: Primitive bool = "false") -> Group Tuple [Deprecated] (None);
        fn FindPartOnRayWithWhitelist(ray: DataType Ray, whitelistDescendantsTable: DataType Instances, ignoreWater: Primitive bool = "false") -> Group Tuple [Deprecated] (None);
        fn FindPartsInRegion3(region: DataType Region3, ignoreDescendantsInstance: Class Instance = "nil", maxParts: Primitive int = "20") -> DataType Instances [Deprecated] (None);
        fn FindPartsInRegion3WithIgnoreList(region: DataType Region3, ignoreDescendantsTable: DataType Instances, maxParts: Primitive int = "20") -> DataType Instances [Deprecated] (None);
        fn FindPartsInRegion3WithWhiteList(region: DataType Region3, whitelistDescendantsTable: DataType Instances, maxParts: Primitive int = "20") -> DataType Instances [Deprecated] (None);
        fn GetAwakeRootParts() -> DataType Instances [CustomLuaState] (RobloxScriptSecurity);
        fn GetMaxCollisionGroups() -> Primitive int [] (None);
        fn GetPartBoundsInBox(cframe: DataType CFrame, size: DataType Vector3, overlapParams: DataType OverlapParams = "OverlapParams{MaxParts=0, Tolerance=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType Instances [CustomLuaState] (None);
        fn GetPartBoundsInRadius(position: DataType Vector3, radius: Primitive float, overlapParams: DataType OverlapParams = "OverlapParams{MaxParts=0, Tolerance=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType Instances [CustomLuaState] (None);
        fn GetPartsInPart(part: Class BasePart, overlapParams: DataType OverlapParams = "OverlapParams{MaxParts=0, Tolerance=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType Instances [CustomLuaState] (None);
        fn GetRegisteredCollisionGroups() -> Group Array [] (None);
        fn IKMoveTo(part: Class BasePart, target: DataType CFrame, translateStiffness: Primitive float = "0.5", rotateStiffness: Primitive float = "0.5", collisionsMode: Enum IKCollisionsMode = "OtherMechanismsAnchored") -> Primitive null [] (PluginSecurity);
        fn IsCollisionGroupRegistered(name: Primitive string) -> Primitive bool [] (None);
        fn IsRegion3Empty(region: DataType Region3, ignoreDescendentsInstance: Class Instance = "nil") -> Primitive bool [Deprecated] (None);
        fn IsRegion3EmptyWithIgnoreList(region: DataType Region3, ignoreDescendentsTable: DataType Instances) -> Primitive bool [Deprecated] (None);
        fn Raycast(origin: DataType Vector3, direction: DataType Vector3, raycastParams: DataType RaycastParams = "RaycastParams{IgnoreWater=false, Margin=0, SizeGradient=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType "RaycastResult?" [] (None);
        fn RegisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
        fn RenameCollisionGroup(from: Primitive string, to: Primitive string) -> Primitive null [] (None);
        fn Shapecast(part: Class BasePart, direction: DataType Vector3, params: DataType RaycastParams = "RaycastParams{IgnoreWater=false, Margin=0, SizeGradient=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}", cframeOverride: DataType "CoordinateFrame?" = "nil", sizeOverride: DataType "Vector3?" = "nil") -> DataType "RaycastResult?" [] (None);
        fn Spherecast(position: DataType Vector3, radius: Primitive float, direction: DataType Vector3, params: DataType RaycastParams = "RaycastParams{IgnoreWater=false, Margin=0, SizeGradient=0, BruteForceAllSlow=false, RespectCanCollide=false, CollisionGroup=Default, FilterDescendantsInstances={}}") -> DataType "RaycastResult?" [] (None);
        fn StepPhysics(dt: Primitive float, parts: DataType Instances = "{}") -> Primitive null [] (PluginSecurity);
        fn UnregisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
        fn findPartOnRay(ray: DataType Ray, ignoreDescendantsInstance: Class Instance = "nil", terrainCellsAreCubes: Primitive bool = "false", ignoreWater: Primitive bool = "false") -> Group Tuple [Deprecated] (None);
        fn findPartsInRegion3(region: DataType Region3, ignoreDescendantsInstance: Class Instance = "nil", maxParts: Primitive int = "20") -> DataType Instances [Deprecated] (None);
    }),
    class!(HopperBin: BackpackItem [Deprecated] {
        prop Active: Primitive bool in "Data" [] (None None) [save load];
        prop BinType: Enum BinType in "Data" [] (None None) [save load];
        fn Disable() -> Primitive null [] (RobloxScriptSecurity);
        event Deselected() [] (None);
        event Selected(mouse: Class Instance) [] (None);
    }),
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
    }),
    class!(Part: FormFactorPart [] {
        prop Shape: Enum PartType in "Part" [NotReplicated] (None None) [load] = d::item("PartType", 1);
    }),
    class!(PartOperation: TriangleMeshPart [] {
        default BottomSurface = d::item("SurfaceType", 0);
        default Color = d::color(1.0, 1.0, 1.0);
        default TopSurface = d::item("SurfaceType", 0);
        prop RenderFidelity: Enum RenderFidelity in "Appearance" [] (None None) [save load];
        prop SmoothingAngle: Primitive float in "Appearance" [] (None None) [save load];
        prop TriangleCount: Primitive int in "Data" [] (None RobloxSecurity) [save load];
        prop UsePartColor: Primitive bool in "Data" [] (None None) [save load];
        fn SubstituteGeometry(source: Class Instance) -> Primitive null [] (None);
    }),
    class!(Tool: BackpackItem [] {
        prop CanBeDropped: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop Enabled: Primitive bool in "State" [] (None None) [save load] = d::boolean(true);
        prop Grip: DataType CFrame in "Transform" [] (None None) [save load];
        prop GripForward: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop GripPos: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop GripRight: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop GripUp: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop ManualActivationOnly: Primitive bool in "Behavior" [] (None None) [save load];
        prop RequiresHandle: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop ToolTip: Primitive string in "Appearance" [] (None None) [save load];
        fn Activate() -> Primitive null [] (None);
        fn Deactivate() -> Primitive null [] (None);
        event Activated() [] (None);
        event Deactivated() [] (None);
        event Equipped(mouse: Class Mouse) [] (None);
        event Unequipped() [] (None);
    }),
    class!(WedgePart: FormFactorPart [] {
        default TopSurface = d::item("SurfaceType", 0);
    }),
    class!(WorldModel: WorldRoot [] {
        default AutoSimulate = d::boolean(false);
        prop UseWorkspaceCollisionGroups: Primitive bool in "Behavior" [] (None None) [save load];
    }),
    class!(IntersectOperation: PartOperation [] {
    }),
    class!(NegateOperation: PartOperation [] {
        default Anchored = d::boolean(true);
        default CanCollide = d::boolean(false);
        default Transparency = d::float(0.1);
    }),
    class!(Platform: Part [NotCreatable] {
    }),
    class!(Seat: Part [] {
        prop Disabled: Primitive bool in "Control" [] (None None) [save load];
        prop Occupant: Class Humanoid in "Control" [ReadOnly NotReplicated] (None None) [];
        fn Sit(humanoid: Class Instance) -> Primitive null [] (None);
    }),
    class!(SkateboardPlatform: Part [Deprecated] {
        prop Controller: Class SkateboardController in "Control" [ReadOnly NotReplicated] (None None) [];
        prop ControllingHumanoid: Class Humanoid in "Control" [ReadOnly NotReplicated] (None None) [];
        prop Steer: Primitive int in "Control" [] (None None) [save load];
        prop StickyWheels: Primitive bool in "Control" [] (None None) [save load] = d::boolean(true);
        prop Throttle: Primitive int in "Control" [] (None None) [save load];
        fn ApplySpecificImpulse(impulseWorld: DataType Vector3) -> Primitive null [] (None);
        event Equipped(humanoid: Class Instance, skateboardController: Class Instance) [] (None);
        event MoveStateChanged(newState: Enum MoveState, oldState: Enum MoveState) [] (None);
        event Unequipped(humanoid: Class Instance) [] (None);
        event equipped(humanoid: Class Instance, skateboardController: Class Instance) [Deprecated] (None);
        event unequipped(humanoid: Class Instance) [Deprecated] (None);
    }),
    class!(SpawnLocation: Part [] {
        prop AllowTeamChangeOnTouch: Primitive bool in "Teams" [] (None None) [save load];
        prop Duration: Primitive int in "Forcefield" [] (None None) [save load] = d::int(10);
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop Neutral: Primitive bool in "Teams" [] (None None) [save load] = d::boolean(true);
        prop TeamColor: DataType BrickColor in "Teams" [] (None None) [save load] = d::int(194);
    }),
    class!(UnionOperation: PartOperation [] {
    }),
];
