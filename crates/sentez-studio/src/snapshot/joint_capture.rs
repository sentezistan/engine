use super::*;
use sentez_types::{glam::Vec3, names as n, CFrame, Variant, Vector3};

#[test]
#[ignore = "visual profile"]
fn capture_joint_views() {
    let path = std::path::PathBuf::from(std::env::var_os("SENTEZ_SHOTS_DIR").unwrap());
    std::fs::create_dir_all(&path).unwrap();
    for (name, yaw) in [
        ("front", 0.),
        ("oblique", 0.75),
        ("axis", std::f32::consts::FRAC_PI_2),
    ] {
        let frame = |details| {
            render_with(
                &Args {
                    size: (1400, 800),
                    ..Args::default()
                },
                |app| {
                    app.viewport.joint_details = details;
                    let camera = &mut app.viewport.camera;
                    camera.pitch = 0.;
                    camera.yaw = yaw;
                    camera.eye = Vec3::Y * 5. - camera.forward() * 9.;
                    let mut dm = app.session.dm.borrow_mut();
                    let ws = dm.get_service(n::Workspace).unwrap();
                    let id = dm.property(ws, n::CurrentCamera).and_then(|v| {
                        if let Variant::Ref(i) = v {
                            i
                        } else {
                            None
                        }
                    });
                    if let Some(id) = id {
                        dm.set_property(
                            id,
                            n::CFrame,
                            Variant::CFrame(crate::viewport::camera_sync::cframe_of(camera)),
                        )
                        .unwrap();
                    }
                    let mut add = |class: &str, parent, v| {
                        let obj = dm.create(class).unwrap();
                        dm.set_parent(obj, Some(parent)).unwrap();
                        dm.set_property(obj, n::CFrame, Variant::CFrame(CFrame::from_position(v)))
                            .unwrap();
                        obj
                    };
                    let host = add(n::Part, ws, Vector3::new(0., 3., 0.));
                    let bone = add(n::Bone, host, Vector3::new(-1., 1., 0.));
                    add(n::Bone, bone, Vector3::new(1., 2., 0.));
                    let point = add(n::Attachment, host, Vector3::new(1., 1., 0.));
                    dm.set_property(point, n::Visible, Variant::Bool(false))
                        .unwrap();
                },
            )
        };
        let shown = frame(true);
        let hidden = frame(false);
        assert!(
            shown
                .pixels()
                .iter()
                .zip(hidden.pixels())
                .filter(|(a, b)| a != b)
                .count()
                > 100
        );
        png_out::write(&path.join(format!("joints-{name}.png")), &shown).unwrap();
    }
}
