use super::*;

#[test]
pub(super) fn pbr_materials_depth_and_sky_match_the_cpu_reference_structure() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let scene = pbr_scene();
    let img = gpu.render_image(&scene, &camera(), W, H);
    let cpu = cpu_render(&scene, &camera(), W as usize, H as usize, Quality::full());
    save("pbr", &img, Some(&cpu));
    let c = correlation(&img, &cpu);
    assert!(
        c > 0.7,
        "luminance structure differs from the CPU reference: r = {c}"
    );
    let sky = px(&img, 4, 4);
    assert!(
        sky[2] > sky[0],
        "sky should be blue-ish at the top: {sky:?}"
    );
    let unique: std::collections::HashSet<[u8; 3]> =
        (0..H as usize).map(|y| px(&img, 60, y)).collect();
    assert!(
        unique.len() > 40,
        "textured surfaces should vary: {}",
        unique.len()
    );
}

#[test]
pub(super) fn sun_shadow_darkens_the_ground_behind_a_tall_block() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    b.ground("Concrete");
    b.part(
        Shape::Block,
        [0.0, 4.0, -4.0],
        [3.0, 8.0, 3.0],
        [0.8, 0.8, 0.8],
        "SmoothPlastic",
        0.0,
    );
    let scene = b.scene();
    let cam = Camera {
        eye: Vec3::new(0.0, 24.0, 18.0),
        yaw: 0.0,
        pitch: -0.9,
        ..Camera::default()
    };
    let img = gpu.render_image(&scene, &cam, W, H);
    save(
        "shadow",
        &img,
        Some(&cpu_render(
            &scene,
            &cam,
            W as usize,
            H as usize,
            Quality::full(),
        )),
    );
    let to_sun = -scene.light_dir;
    let offset = Vec3::new(to_sun.x, 0.0, to_sun.z) * (8.0 / to_sun.y) * 0.5;
    let shadow_world = Vec3::new(0.0, 0.0, -4.0) - offset;
    let lit_world = Vec3::new(14.0, 0.0, 6.0);
    let screen = |p: Vec3| {
        let s = cam
            .world_to_screen(p, sentez_types::glam::Vec2::new(W as f32, H as f32))
            .unwrap();
        (s.x as usize, s.y as usize)
    };
    let (sx, sy) = screen(shadow_world);
    let (lx, ly) = screen(lit_world);
    let (shadowed, lit) = (luma(px(&img, sx, sy)), luma(px(&img, lx, ly)));
    assert!(shadowed < lit * 0.75, "shadow {shadowed} vs lit {lit}");
}

#[test]
pub(super) fn transparency_glass_and_neon_blend_over_the_scene() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    b.ground("Concrete");
    b.part(
        Shape::Block,
        [-6.0, 2.0, -6.0],
        [4.0, 4.0, 4.0],
        [0.1, 0.2, 0.9],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Block,
        [-6.0, 2.0, -3.0],
        [3.0, 3.0, 0.5],
        [1.0, 0.1, 0.1],
        "Plastic",
        0.5,
    );
    b.part(
        Shape::Block,
        [0.0, 2.0, -6.0],
        [4.0, 4.0, 4.0],
        [0.1, 0.2, 0.9],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Block,
        [0.0, 2.0, -3.0],
        [3.0, 3.0, 0.4],
        [0.8, 0.95, 1.0],
        "Glass",
        0.4,
    );
    b.part(
        Shape::Block,
        [6.0, 2.0, -6.0],
        [3.0, 3.0, 3.0],
        [0.1, 1.0, 0.2],
        "Neon",
        0.0,
    );
    b.part(
        Shape::Ball,
        [10.0, 2.0, -6.0],
        [3.0, 3.0, 3.0],
        [1.0, 0.2, 0.9],
        "ForceField",
        0.3,
    );
    let scene = b.scene();
    let img = gpu.render_image(&scene, &camera(), W, H);
    save(
        "transparency",
        &img,
        Some(&cpu_render(
            &scene,
            &camera(),
            W as usize,
            H as usize,
            Quality::full(),
        )),
    );
    let size = sentez_types::glam::Vec2::new(W as f32, H as f32);
    let at = |p: Vec3| {
        let s = camera().world_to_screen(p, size).unwrap();
        px(&img, s.x as usize, s.y as usize)
    };
    let behind_red = at(Vec3::new(-6.0, 2.0, -3.0));
    let plain_blue = at(Vec3::new(0.0, 2.0, -3.8));
    assert!(
        behind_red[0] > plain_blue[0] + 40,
        "red tint over blue: {behind_red:?} vs {plain_blue:?}"
    );
    assert!(
        behind_red[2] > 60,
        "blue must still show through: {behind_red:?}"
    );
    let neon = at(Vec3::new(6.0, 2.0, -4.6));
    assert!(
        neon[1] > 200 && neon[1] as i32 > neon[0] as i32 + 40,
        "neon is bright green: {neon:?}"
    );
}

#[test]
pub(super) fn msaa_smooths_geometry_edges() {
    let (Some(mut high), Some(mut low)) = (headless("High"), headless("Low")) else {
        return;
    };
    if high.renderer.samples() == 1 {
        eprintln!("skipped: adapter has no MSAA");
        return;
    }
    let mut b = Builder(Vec::new());
    // A wedge has no shaded edge bevel, so extra tones can only come from coverage.
    b.part(
        Shape::Wedge,
        [0.0, 0.0, -6.0],
        [6.0, 0.4, 6.0],
        [1.0, 1.0, 1.0],
        "SmoothPlastic",
        0.0,
    );
    let scene = b.scene();
    let cam = Camera {
        eye: Vec3::new(0.0, 3.0, 4.0),
        yaw: 0.0,
        pitch: -0.3,
        ..Camera::default()
    };
    let (a, bimg) = (
        high.render_image(&scene, &cam, W, H),
        low.render_image(&scene, &cam, W, H),
    );
    save("msaa-4x", &a, None);
    save("msaa-off", &bimg, None);
    let levels = |img: &Image| {
        let mut set = std::collections::BTreeSet::new();
        for y in 0..H as usize {
            for x in 0..W as usize {
                set.insert(px(img, x, y)[0] / 4);
            }
        }
        set.len()
    };
    assert!(
        levels(&a) > levels(&bimg),
        "{} vs {}",
        levels(&a),
        levels(&bimg)
    );
}

#[test]
pub(super) fn night_scene_is_darker_and_has_no_shadow_pass_artifacts() {
    let Some(mut gpu) = headless("Medium") else {
        return;
    };
    let mut scene = pbr_scene();
    let day = gpu.render_image(&scene, &camera(), W, H);
    scene.daylight = 0.0;
    scene.light_dir = Vec3::Y;
    let night = gpu.render_image(&scene, &camera(), W, H);
    save("night", &night, None);
    let mean = |img: &Image| {
        img.rgba
            .chunks(4)
            .map(|p| luma([p[0], p[1], p[2]]))
            .sum::<f32>()
            / (W * H) as f32
    };
    assert!(mean(&night) < mean(&day) * 0.5);
}

#[test]
pub(super) fn resizing_and_changing_quality_keep_rendering() {
    let Some(mut gpu) = headless("Low") else {
        return;
    };
    let scene = pbr_scene();
    let a = gpu.render_image(&scene, &camera(), 320, 200);
    assert_eq!((a.width, a.height), (320, 200));
    gpu.renderer.set_quality(level("Ultra").unwrap());
    let b = gpu.render_image(&scene, &camera(), 333, 211);
    assert_eq!((b.width, b.height), (333, 211));
    assert!(b.rgba.chunks(4).any(|p| p[0] != p[1]));
}
