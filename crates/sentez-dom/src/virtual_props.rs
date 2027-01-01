//! Properties Roblox computes from another one. Files only store `CFrame`, but scripts and
//! the Properties panel read and write `Position` / `Orientation`.

use crate::DataModel;
use sentez_types::names as n;
pub(crate) fn spatial(name: &str) -> bool {
    matches!(
        name,
        n::WorldCFrame
            | n::WorldPosition
            | n::WorldOrientation
            | n::WorldRotation
            | n::WorldAxis
            | n::WorldSecondaryAxis
    )
}
fn attachment_field(name: &str) -> bool {
    spatial(name)
        || matches!(
            name,
            n::Axis | n::SecondaryAxis | n::Position | n::Orientation | n::Rotation
        )
}
fn attachment_write(dm: &DataModel, id: InstanceId, name: &str, value: &Variant) -> Option<CFrame> {
    if name == n::WorldRotation {
        return None;
    }
    let parent = if spatial(name) {
        dm.parent(id)
            .and_then(|p| crate::attachment::world(dm, p, true))
            .unwrap_or_default()
    } else {
        CFrame::IDENTITY
    };
    if name == n::WorldCFrame {
        return Some(parent.inverse().mul_cframe(value.as_cframe()?));
    }
    let v = value.as_vector3()?;
    let mut cf = parent.mul_cframe(crate::attachment::local(dm, id, false)?);
    match name {
        n::Position | n::WorldPosition => cf.position = v,
        n::Axis | n::WorldAxis | n::SecondaryAxis | n::WorldSecondaryAxis => {
            let primary = matches!(name, n::Axis | n::WorldAxis);
            let old = if primary {
                cf.rotation.x_axis
            } else {
                cf.rotation.y_axis
            };
            let Some(dir) = v.to_glam().try_normalize() else {
                return crate::attachment::local(dm, id, false);
            };
            cf.rotation =
                Mat3::from_quat(Quat::from_rotation_arc(old.normalize(), dir)) * cf.rotation;
        }
        _ => cf.rotation = rotation_from(v),
    }
    Some(parent.inverse().mul_cframe(cf))
}
use sentez_types::glam::{EulerRot, Mat3, Quat};
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

/// Degrees, `(x, y, z)`, applied in Roblox's YXZ order.
fn orientation_of(cf: CFrame) -> Vector3 {
    let (y, x, z) = Quat::from_mat3(&cf.rotation).to_euler(EulerRot::YXZ);
    Vector3::new(x.to_degrees(), y.to_degrees(), z.to_degrees())
}

fn rotation_from(deg: Vector3) -> Mat3 {
    Mat3::from_euler(
        EulerRot::YXZ,
        deg.y.to_radians(),
        deg.x.to_radians(),
        deg.z.to_radians(),
    )
}

/// `Workspace.CurrentCamera`: the assigned camera while it is still a Camera in the place,
/// otherwise the first Camera child of Workspace (what Studio's loader restores).
fn current_camera(dm: &DataModel, id: InstanceId) -> Option<Variant> {
    if let Some(Variant::Ref(Some(cam))) = dm
        .instance(id)?
        .props
        .get(sentez_types::names::CurrentCamera)
    {
        if dm.exists(*cam)
            && dm.is_a(*cam, sentez_types::names::Camera)
            && dm.is_descendant_of(*cam, id)
        {
            return Some(Variant::Ref(Some(*cam)));
        }
    }
    Some(Variant::Ref(
        dm.find_first_child_of_class(id, sentez_types::names::Camera),
    ))
}

/// Column of `Tool.Grip` behind each legacy vector property (`None` is the position);
/// forward is the negated back axis.
fn grip_axis(name: &str) -> Option<(Option<usize>, f32)> {
    Some(match name {
        sentez_types::names::GripRight => (Some(0), 1.0),
        sentez_types::names::GripUp => (Some(1), 1.0),
        sentez_types::names::GripForward => (Some(2), -1.0),
        sentez_types::names::GripPos => (None, 1.0),
        _ => return None,
    })
}

fn grip_of(dm: &DataModel, id: InstanceId) -> CFrame {
    dm.property(id, sentez_types::names::Grip)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

/// `BrickColor` is only a palette view of a part's `Color`.
fn is_brick_color(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    matches!(name, n::BrickColor | "brickColor") && dm.is_a(id, n::BasePart)
}

/// `BaseScript.Enabled` is the inverse of the saved `Disabled`, so older files read as enabled.
fn is_script_enabled(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    name == sentez_types::names::Enabled && dm.is_a(id, sentez_types::names::BaseScript)
}

pub fn get(dm: &DataModel, id: InstanceId, name: &str) -> Option<Variant> {
    if (name == n::CurrentLength && dm.class(id) == Some(n::SpringConstraint))
        || (name == n::CurrentPosition && dm.is_a(id, n::SlidingBallConstraint))
        || (name == n::CurrentAngle
            && matches!(
                dm.class(id),
                Some(n::HingeConstraint | n::CylindricalConstraint)
            ))
        || (name == n::CurrentDistance
            && matches!(dm.class(id), Some(n::RodConstraint | n::RopeConstraint)))
    {
        return Some(Variant::Float(
            crate::attachment::measurement(dm, id, name)
                .unwrap_or_default()
                .into(),
        ));
    }
    if name == n::Team && dm.class(id) == Some(n::Player) {
        return Some(Variant::Ref(dm.player_team(id)));
    }
    if matches!(name, n::TransformedWorldCFrame | n::TransformedCFrame) && dm.is_a(id, n::Bone) {
        return if name == n::TransformedWorldCFrame {
            crate::attachment::world(dm, id, true)
        } else {
            crate::attachment::local(dm, id, true)
        }
        .map(Variant::CFrame);
    }
    if attachment_field(name) && dm.is_a(id, n::Attachment) {
        let cf = if spatial(name) {
            crate::attachment::world(dm, id, false)?
        } else {
            crate::attachment::local(dm, id, false)?
        };
        return Some(match name {
            n::WorldCFrame => Variant::CFrame(cf),
            n::Position | n::WorldPosition => Variant::Vector3(cf.position),
            n::Axis | n::WorldAxis => Variant::Vector3(cf.right_vector()),
            n::SecondaryAxis | n::WorldSecondaryAxis => Variant::Vector3(cf.up_vector()),
            _ => Variant::Vector3(orientation_of(cf)),
        });
    }
    if is_script_enabled(dm, id, name) {
        let disabled = dm
            .property(id, sentez_types::names::Disabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        return Some(Variant::Bool(!disabled));
    }
    if is_brick_color(dm, id, name) {
        let color = dm.property(id, sentez_types::names::Color)?.as_color3()?;
        return Some(Variant::Int(crate::brick_color::nearest(color)));
    }
    if let Some((axis, sign)) = grip_axis(name) {
        if !dm.is_a(id, sentez_types::names::Tool) {
            return None;
        }
        let cf = grip_of(dm, id);
        let v = match axis {
            Some(axis) => Vector3::from_glam(cf.rotation.col(axis) * sign),
            None => cf.position,
        };
        return Some(Variant::Vector3(v));
    }
    if name == sentez_types::names::CurrentCamera && dm.is_a(id, sentez_types::names::Workspace) {
        return current_camera(dm, id);
    }
    if !matches!(
        name,
        sentez_types::names::Position
            | sentez_types::names::Orientation
            | sentez_types::names::Rotation
    ) || !dm.is_a(id, sentez_types::names::BasePart)
    {
        return None;
    }
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    Some(Variant::Vector3(if name == sentez_types::names::Position {
        cf.position
    } else {
        orientation_of(cf)
    }))
}

/// If `name` is virtual, returns the equivalent write to a real property.
pub fn translate_set(
    dm: &DataModel,
    id: InstanceId,
    name: &str,
    value: &Variant,
) -> Option<(&'static str, Variant)> {
    if attachment_field(name) && dm.is_a(id, n::Attachment) {
        return attachment_write(dm, id, name, value).map(|cf| (n::CFrame, Variant::CFrame(cf)));
    }
    if is_script_enabled(dm, id, name) {
        let enabled = value.as_bool()?;
        return Some((sentez_types::names::Disabled, Variant::Bool(!enabled)));
    }
    if is_brick_color(dm, id, name) {
        let number = match value {
            Variant::Int(n) => *n,
            Variant::Float(n) => *n as i64,
            _ => return None,
        };
        let color = crate::brick_color::resolve(number).color();
        return Some((sentez_types::names::Color, Variant::Color3(color)));
    }
    if let Some((axis, sign)) = grip_axis(name) {
        if !dm.is_a(id, sentez_types::names::Tool) {
            return None;
        }
        let v = value.as_vector3()?;
        let mut cf = grip_of(dm, id);
        match axis {
            Some(axis) => *cf.rotation.col_mut(axis) = v.to_glam() * sign,
            None => cf.position = v,
        }
        return Some((sentez_types::names::Grip, Variant::CFrame(cf)));
    }
    if !matches!(
        name,
        sentez_types::names::Position
            | sentez_types::names::Orientation
            | sentez_types::names::Rotation
    ) || !dm.is_a(id, sentez_types::names::BasePart)
    {
        return None;
    }
    let v = value.as_vector3()?;
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let new = if name == sentez_types::names::Position {
        CFrame { position: v, ..cf }
    } else {
        CFrame {
            rotation: rotation_from(v),
            ..cf
        }
    };
    Some((sentez_types::names::CFrame, Variant::CFrame(new)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_place_has_camera_and_terrain_and_current_camera_points_at_it() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service("Workspace").unwrap();
        let cam = dm.find_first_child_of_class(ws, "Camera").expect("Camera");
        assert!(dm.find_first_child_of_class(ws, "Terrain").is_some());
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(cam)))
        );
        assert_eq!(dm.property(cam, "FieldOfView"), Some(Variant::Float(70.0)));
        let other = dm.create("Camera").unwrap();
        dm.set_parent(other, Some(ws)).unwrap();
        dm.set_property(ws, "CurrentCamera", Variant::Ref(Some(other)))
            .unwrap();
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(other)))
        );
        dm.destroy(other);
        assert_eq!(
            dm.property(ws, "CurrentCamera"),
            Some(Variant::Ref(Some(cam)))
        );
    }

    #[test]
    fn position_and_orientation_roundtrip_through_cframe() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "Position", Variant::Vector3(Vector3::new(1.0, 2.0, 3.0)))
            .unwrap();
        dm.set_property(
            p,
            "Orientation",
            Variant::Vector3(Vector3::new(0.0, 90.0, 0.0)),
        )
        .unwrap();
        assert_eq!(
            dm.property(p, "Position").unwrap().as_vector3().unwrap(),
            Vector3::new(1.0, 2.0, 3.0)
        );
        let o = dm.property(p, "Orientation").unwrap().as_vector3().unwrap();
        assert!((o.y - 90.0).abs() < 1e-3, "{o:?}");
    }

    #[test]
    fn script_enabled_is_the_inverse_of_disabled() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        for class in ["Script", "LocalScript"] {
            let s = dm.create(class).unwrap();
            assert_eq!(dm.property(s, "Enabled"), Some(Variant::Bool(true)));
            dm.set_property(s, "Enabled", Variant::Bool(false)).unwrap();
            assert_eq!(dm.property(s, "Disabled"), Some(Variant::Bool(true)));
            dm.set_property(s, "Disabled", Variant::Bool(false))
                .unwrap();
            assert_eq!(dm.property(s, "Enabled"), Some(Variant::Bool(true)));
        }
        let module = dm.create("ModuleScript").unwrap();
        assert_eq!(dm.property(module, "Enabled"), None);
    }
}
