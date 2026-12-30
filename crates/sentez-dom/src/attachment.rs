//! Attachment and bone frames shared by scripts, physics and editor tools.
use crate::DataModel;
use sentez_types::{names as n, CFrame, InstanceId, Variant};

pub fn local(dm: &DataModel, id: InstanceId, animated: bool) -> Option<CFrame> {
    let cf = dm.property(id, n::CFrame)?.as_cframe()?;
    if animated && dm.is_a(id, n::Bone) {
        Some(cf.mul_cframe(dm.property(id, n::Transform)?.as_cframe()?))
    } else {
        Some(cf)
    }
}

/// Locate a part and compose all nested offsets, retaining parent animation.
pub fn in_part(dm: &DataModel, id: InstanceId) -> Option<(InstanceId, CFrame)> {
    let mut cf = CFrame::IDENTITY;
    for at in std::iter::successors(Some(id), |&p| dm.parent(p)) {
        if dm.is_a(at, n::BasePart) {
            return Some((at, cf));
        }
        if dm.is_a(at, n::Attachment) {
            cf = local(dm, at, true)?.mul_cframe(cf);
        }
    }
    None
}

pub fn world(dm: &DataModel, id: InstanceId, animated: bool) -> Option<CFrame> {
    let mut cf = CFrame::IDENTITY;
    for at in std::iter::successors(Some(id), |&p| dm.parent(p)) {
        if dm.is_a(at, n::Attachment) {
            cf = local(dm, at, at != id || animated)?.mul_cframe(cf);
        } else if dm.is_a(at, n::Terrain) || dm.is_a(at, n::Workspace) {
            break;
        } else if dm.is_a(at, n::BasePart) || dm.is_a(at, n::Camera) {
            return Some(local(dm, at, false)?.mul_cframe(cf));
        } else if dm.is_a(at, n::Model) {
            let pivot = match dm.property(at, n::PrimaryPart) {
                Some(Variant::Ref(Some(part))) => local(dm, part, false),
                _ => None,
            }
            .or_else(|| dm.property(at, n::WorldPivot)?.as_cframe())
            .unwrap_or_default();
            return Some(pivot.mul_cframe(cf));
        }
    }
    Some(cf)
}

pub(crate) fn measurement(dm: &DataModel, constraint: InstanceId, name: &str) -> Option<f32> {
    let endpoint = |key: &str| {
        let Variant::Ref(Some(id)) = dm.property(constraint, key)? else {
            return None;
        };
        if !dm.is_a(id, n::Attachment) {
            return None;
        }
        world(dm, id, true)
    };
    let a = endpoint(n::Attachment0)?;
    let b = endpoint(n::Attachment1)?;
    let delta = b.position - a.position;
    match name {
        n::CurrentPosition => Some(delta.dot(a.right_vector())),
        n::CurrentAngle => {
            let mut basis = a.rotation;
            if dm.class(constraint) == Some(n::CylindricalConstraint) {
                let degrees = dm
                    .property(constraint, n::InclinationAngle)
                    .and_then(|v| v.as_f64())
                    .unwrap_or_default() as f32;
                basis *= sentez_types::glam::Mat3::from_rotation_z(degrees.to_radians());
            }
            let local = basis.transpose() * b.rotation.y_axis;
            Some(local.z.atan2(local.y).to_degrees())
        }
        _ => Some(delta.magnitude()),
    }
}

#[test]
fn nested_frames_round_trip() {
    use sentez_types::Vector3;
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let p = dm.create(n::Part).unwrap();
    let b = dm.create(n::Bone).unwrap();
    let a = dm.create(n::Attachment).unwrap();
    dm.set_parent(b, Some(p)).unwrap();
    dm.set_parent(a, Some(b)).unwrap();
    let v = Vector3::new(1., 2., 3.);
    dm.set_property(p, n::CFrame, Variant::CFrame(CFrame::IDENTITY))
        .unwrap();
    dm.set_property(b, n::Transform, Variant::CFrame(CFrame::from_position(v)))
        .unwrap();
    dm.set_property(a, n::WorldPosition, Variant::Vector3(v * 2.))
        .unwrap();
    assert_eq!(dm.property(a, n::Position), Some(Variant::Vector3(v)));
    assert_eq!(in_part(&dm, a).unwrap().1.position, v * 2.);
    assert_eq!(
        dm.property(a, n::WorldPosition),
        Some(Variant::Vector3(v * 2.))
    );
}
