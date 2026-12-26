//! 3D adornments and handles.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(InstanceAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class Instance in "Data" [] (None None) [save load];
    }),
    class!(PVAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class PVInstance in "Data" [] (None None) [save load];
    }),
    class!(PartAdornment: GuiBase3d [NotCreatable] {
        prop Adornee: Class BasePart in "Data" [] (None None) [save load];
    }),
    class!(HandleAdornment: PVAdornment [NotCreatable] {
        prop AdornCullingMode: Enum AdornCullingMode in "Data" [] (None None) [save load];
        prop AlwaysOnTop: Primitive bool in "Data" [] (None None) [save load];
        prop CFrame: DataType CFrame in "Data" [] (None None) [save load];
        prop SizeRelativeOffset: DataType Vector3 in "Data" [] (None None) [save load];
        prop ZIndex: Primitive int in "Data" [] (None None) [save load] = d::int(-1);
        event MouseButton1Down() [] (None);
        event MouseButton1Up() [] (None);
        event MouseEnter() [] (None);
        event MouseLeave() [] (None);
    }),
    class!(HandlesBase: PartAdornment [NotCreatable] {
    }),
    class!(SelectionBox: InstanceAdornment [] {
        prop LineThickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop StudioSelectionBox: Primitive bool in "Appearance" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop SurfaceColor: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop SurfaceColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop SurfaceTransparency: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    }),
    class!(SelectionSphere: PVAdornment [] {
        prop SurfaceColor: DataType BrickColor in "Appearance" [Hidden NotReplicated Deprecated] (None None) [load];
        prop SurfaceColor3: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.050980397, 0.41176474, 0.6745098);
        prop SurfaceTransparency: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
    }),
    class!(ArcHandles: HandlesBase [] {
        prop Axes: DataType Axes in "Data" [] (None None) [save load] = d::axes(7);
        event MouseButton1Down(axis: Enum Axis) [] (None);
        event MouseButton1Up(axis: Enum Axis) [] (None);
        event MouseDrag(axis: Enum Axis, relativeAngle: Primitive float, deltaRadius: Primitive float) [] (None);
        event MouseEnter(axis: Enum Axis) [] (None);
        event MouseLeave(axis: Enum Axis) [] (None);
    }),
    class!(BoxHandleAdornment: HandleAdornment [] {
        prop DoubleSided: Primitive bool in "Appearance" [] (None None) [save load];
        prop Shading: Enum AdornShading in "Data" [] (None None) [save load];
        prop Size: DataType Vector3 in "Data" [] (None None) [save load] = d::vector3(1.0, 1.0, 1.0);
    }),
    class!(Handles: HandlesBase [] {
        prop Faces: DataType Faces in "Data" [] (None None) [save load] = d::faces(63);
        prop Style: Enum HandlesStyle in "Appearance" [] (None None) [save load];
        event MouseButton1Down(face: Enum NormalId) [] (None);
        event MouseButton1Up(face: Enum NormalId) [] (None);
        event MouseDrag(face: Enum NormalId, distance: Primitive float) [] (None);
        event MouseEnter(face: Enum NormalId) [] (None);
        event MouseLeave(face: Enum NormalId) [] (None);
    }),
];
