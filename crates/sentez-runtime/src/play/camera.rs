use sentez_dom::DataModel;
use sentez_render::camera::Camera;
use sentez_types::{CFrame, InstanceId, Variant};

pub fn camera_of(dm: &DataModel) -> Option<InstanceId> {
    let ws = dm.find_service(sentez_types::names::Workspace)?;
    match dm.property(ws, sentez_types::names::CurrentCamera)? {
        Variant::Ref(Some(id)) => Some(id),
        _ => None,
    }
}

/// Inverse of the editor's camera-to-CFrame mapping: yaw 0 looks down -Z and positive yaw turns left.
pub fn apply_cframe(camera: &mut Camera, cf: CFrame) {
    let look = -cf.rotation.z_axis;
    camera.eye = cf.position.to_glam();
    camera.yaw = (-look.x).atan2(-look.z);
    camera.pitch = look.y.clamp(-1.0, 1.0).asin();
}

/// The view of the place's current camera, used while playing (scripts drive the instance).
pub fn game_camera(dm: &DataModel) -> Option<Camera> {
    let id = camera_of(dm)?;
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let mut camera = Camera::default();
    apply_cframe(&mut camera, cf);
    if let Some(fov) = dm
        .property(id, sentez_types::names::FieldOfView)
        .and_then(|v| v.as_f64())
    {
        let limits = &sentez_render::style::style().camera.play;
        camera.fov_degrees = fov.clamp(limits.fov_min, limits.fov_max) as f32;
    }
    Some(camera)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::glam::Vec3;
    use sentez_types::Vector3;

    #[test]
    fn the_game_view_follows_the_camera_instance() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let id = camera_of(&dm).unwrap();
        let cf = CFrame::from_position(Vector3::new(0.0, 10.0, 30.0));
        dm.set_property(id, "CFrame", Variant::CFrame(cf)).unwrap();
        let view = game_camera(&dm).unwrap();
        assert!((view.eye - Vec3::new(0.0, 10.0, 30.0)).length() < 1e-4);
    }
}
