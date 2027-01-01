use super::*;

#[test]
pub(super) fn panorama_times() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut scene = Builder(vec![]).scene();
    let mut cam = camera();
    cam.pitch = 0.22;
    let plain = gpu.render_image(&scene, &cam, W, H);
    scene.sky = Some(Vector3::ZERO);
    assert_ne!(plain.rgba, gpu.render_image(&scene, &cam, W, H).rgba);
    let mut values = vec![];
    for (name, alt) in [("noon", 1.0_f32), ("sunset", 0.03), ("night", -1.0)] {
        scene.light_dir = -Vec3::new(0.2, alt, 0.1).normalize();
        scene.daylight = alt.max(0.0);
        let img = gpu.render_image(&scene, &cam, W, H);
        save(name, &img, None);
        values.push(luma(px(&img, 240, 80)));
    }
    assert!(values[0] > values[2]);
    assert_ne!(values[1], values[2]);
}

#[test]
pub(super) fn sky_property_capture() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let k = &*sentez_render::sky::FIELDS;
    let mut dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let l = dm.get_service(&k.service).unwrap();
    let id = dm
        .find_first_child_of_class(l, &k.class)
        .unwrap_or_else(|| {
            let id = dm.create(&k.class).unwrap();
            dm.set_parent(id, Some(l)).unwrap();
            id
        });
    let mut cam = camera();
    cam.pitch = 0.25;
    let initial = gpu.render_image(&sentez_render::extract(&dm), &cam, W, H);
    for key in &k.images[..6] {
        dm.set_property(
            id,
            key,
            sentez_types::Variant::Content("builtin://sky/clear".into()),
        )
        .unwrap();
    }
    let after = gpu.render_image(&sentez_render::extract(&dm), &cam, W, H);
    assert_ne!(
        initial.rgba, after.rgba,
        "face properties must affect output"
    );
}

#[test]
pub(super) fn selection_pair() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let scene = pbr_scene();
    let cam = camera();
    let a = gpu.render_image(&scene, &cam, W, H);
    let b = gpu.selection_image(&scene, &cam, W, H, &[InstanceId(5), InstanceId(6)]);
    let c = gpu.selection_image(&scene, &cam, W, H, &[InstanceId(5), InstanceId(7)]);
    let diff = a
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0.iter())
        .filter(|(l, r)| l != r)
        .count();
    println!("{}: {diff} changed pixels", gpu.adapter_name);
    // Selection is shown by the editor's outline alone; surfaces keep their colour.
    assert_eq!(diff, 0);
    assert!(b.rgba == c.rgba);
    save("selection-off", &a, None);
    save("selection-on", &b, None);
}

#[test]
pub(super) fn polished_surface_reflects_the_rotated_sky() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut scene = Builder(vec![]).ground("Metal").scene();
    scene.parts[0].reflectance = 1.;
    scene.sky = Some(Vector3::ZERO);
    let cam = camera();
    let before = gpu.render_image(&scene, &cam, W, H);
    scene.sky = Some(Vector3::new(0., 90., 0.));
    let after = gpu.render_image(&scene, &cam, W, H);
    save("reflection", &after, None);
    let changes = (200..290)
        .flat_map(|y| (10..470).map(move |x| (x, y)))
        .filter(|&(x, y)| (luma(px(&before, x, y)) - luma(px(&after, x, y))).abs() > 2.)
        .count();
    assert!(changes > 1000, "changed floor pixels: {changes}");
    scene.environment.specular = 0.;
    let muted = gpu.render_image(&scene, &cam, W, H);
    scene.sky = Some(Vector3::ZERO);
    let rotated = gpu.render_image(&scene, &cam, W, H);
    for y in 220..280 {
        for x in 40..440 {
            assert_eq!(px(&muted, x, y), px(&rotated, x, y));
        }
    }
    scene.environment.specular = 1.;
    scene.parts[0].material = "Plastic".into();
    scene.parts[0].reflectance = 0.;
    let matte = gpu.render_image(&scene, &cam, W, H);
    scene.sky = Some(Vector3::new(0., 90., 0.));
    let turned = gpu.render_image(&scene, &cam, W, H);
    let matte_changes = (200..290)
        .flat_map(|y| (10..470).map(move |x| (x, y)))
        .filter(|&(x, y)| (luma(px(&matte, x, y)) - luma(px(&turned, x, y))).abs() > 2.)
        .count();
    assert!(matte_changes * 10 < changes, "{matte_changes} vs {changes}");
    save("matte", &matte, None);
}
