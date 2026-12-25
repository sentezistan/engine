//! Parts, models, cameras and meshes.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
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
    class!(FormFactorPart: BasePart [NotCreatable] {
        prop FormFactor: Enum FormFactor in "Part" [NotReplicated Deprecated] (None None) [load] = d::item("FormFactor", 1);
        prop formFactor: Enum FormFactor in "Part" [Hidden NotReplicated Deprecated] (None None) [load];
    }),
    class!(Part: FormFactorPart [] {
        prop Shape: Enum PartType in "Part" [NotReplicated] (None None) [load] = d::item("PartType", 1);
    }),
];
