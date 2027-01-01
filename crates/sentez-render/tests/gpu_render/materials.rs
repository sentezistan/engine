use super::*;

#[test]
pub(super) fn brick_normal_relief_faces_top_light() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut b = Builder(Vec::new());
    // Flat wall facing +Z with Brick material, lit strongly from above (+Y).
    b.part(
        Shape::Block,
        [0.0, 0.0, 0.0],
        [6.0, 6.0, 1.0],
        [0.85, 0.85, 0.85],
        "Brick",
        0.0,
    );
    let scene = Scene {
        proxies: Vec::new(),
        skinned: Vec::new(),
        parts: b.0,
        global_shadows: true,
        light_dir: -Vec3::new(0.0, 0.95, 0.31).normalize(),
        daylight: 1.0,
        sky: None,
        surfaces: Vec::new(),
        environment: Default::default(),
        sky_settings: Default::default(),
    };
    let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 5.5),
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    };
    let img = gpu.render_image(&scene, &cam, W, H);
    save("brick-normal", &img, None);
    // Brick has 8 rows per tile (tile_studs = 6.0): mortar seams sit at world_y = 0.0, +/-0.75, +/-1.5, ...
    // Under overhead light, just below a mortar seam (top bevel of the brick below) must be brighter
    // than just above the mortar seam (bottom bevel of the brick above).
    let size = sentez_types::glam::Vec2::new(W as f32, H as f32);
    let mut top_bevel_sum = 0.0f32;
    let mut bot_bevel_sum = 0.0f32;
    for k in -2i32..=2 {
        let seam_y = k as f32 * 0.75;
        let seam_px = cam
            .world_to_screen(Vec3::new(0.0, seam_y, 0.5), size)
            .unwrap();
        let sy = seam_px.y.round() as usize;
        let sx = seam_px.x.round() as usize;
        // Top bevel of lower brick is +2..+3 px below seam; bottom bevel of upper brick is -3..-2 px above seam.
        top_bevel_sum += luma(px(&img, sx, sy + 2)) + luma(px(&img, sx, sy + 3));
        bot_bevel_sum += luma(px(&img, sx, sy - 2)) + luma(px(&img, sx, sy - 3));
    }
    assert!(
        top_bevel_sum > bot_bevel_sum + 30.0,
        "OpenGL Y+ normal check failed (inverted relief): top_bevel={top_bevel_sum} <= bot_bevel={bot_bevel_sum}"
    );
}

#[test]
pub(super) fn all_materials_color_grid_renders_clean_tints() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut names: Vec<&str> = sentez_render::gpu::texture_pack::embedded_names().collect();
    names.sort();
    assert_eq!(names.len(), 38);

    let colors: [(&str, [f32; 3]); 5] = [
        ("red", [0.90, 0.12, 0.12]),
        ("blue", [0.12, 0.35, 0.92]),
        ("yellow", [0.95, 0.85, 0.12]),
        ("white", [0.95, 0.95, 0.95]),
        ("black", [0.06, 0.06, 0.06]),
    ];

    let mut b = Builder(Vec::new());
    let mut targets: Vec<(&str, &str, Vec3)> = Vec::new();
    // Arrange 38 materials x 5 colors as 2 side-by-side groups of 19 rows x 5 cols facing +Z.
    for (idx, mat) in names.iter().enumerate() {
        let group = idx / 19;
        let row = idx % 19;
        let y = 18.0 - row as f32 * 2.0;
        for (col, (cname, rgb)) in colors.iter().enumerate() {
            let x = -11.0 + group as f32 * 12.0 + col as f32 * 2.2;
            b.part(Shape::Block, [x, y, 0.0], [1.8, 1.6, 1.0], *rgb, mat, 0.0);
            targets.push((mat, cname, Vec3::new(x, y, 0.5)));
        }
    }
    let scene = Scene {
        proxies: Vec::new(),
        skinned: Vec::new(),
        parts: b.0,
        global_shadows: true,
        light_dir: -Vec3::new(0.25, 0.75, 0.60).normalize(),
        daylight: 1.0,
        sky: None,
        surfaces: Vec::new(),
        environment: Default::default(),
        sky_settings: Default::default(),
    };
    let cam = Camera {
        eye: Vec3::new(0.0, 0.0, 38.0),
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    };
    let (gw, gh) = (1000u32, 1200u32);
    let img = gpu.render_image(&scene, &cam, gw, gh);
    save("materials-grid", &img, None);

    let size = sentez_types::glam::Vec2::new(gw as f32, gh as f32);
    let t = sentez_render::gpu::material_table::table();
    for (mat, cname, world) in targets {
        let entry = t.entry(t.index_of(mat));
        let s = cam.world_to_screen(world, size).unwrap();
        let cx = (s.x as usize).clamp(7, gw as usize - 8);
        let cy = (s.y as usize).clamp(7, gh as usize - 8);
        let mut avg = [0u32; 3];
        for dy in -6i32..=6 {
            for dx in -6i32..=6 {
                let p = px(&img, (cx as i32 + dx) as usize, (cy as i32 + dy) as usize);
                avg[0] += p[0] as u32;
                avg[1] += p[1] as u32;
                avg[2] += p[2] as u32;
            }
        }
        let rgb = [avg[0] / 169, avg[1] / 169, avg[2] / 169];
        if entry.tint == sentez_render::gpu::material_table::TintMode::Multiply {
            match cname {
                "red" => assert!(
                    rgb[0] > rgb[1] + 40 && rgb[0] > rgb[2] + 40,
                    "{mat} red muddy: {rgb:?}"
                ),
                "blue" => assert!(
                    rgb[2] > rgb[0] + 40 && rgb[2] > rgb[1] + 20,
                    "{mat} blue muddy: {rgb:?}"
                ),
                "yellow" => assert!(
                    rgb[0] > rgb[2] + 40 && rgb[1] > rgb[2] + 40,
                    "{mat} yellow muddy: {rgb:?}"
                ),
                "white" => {
                    let spread =
                        rgb.iter().copied().max().unwrap() - rgb.iter().copied().min().unwrap();
                    let lum = luma([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8]);
                    if entry.metalness >= 0.5 {
                        assert!(
                            spread < 45 && lum > 55.0,
                            "{mat} metallic white reflection check: {rgb:?}"
                        );
                    } else {
                        assert!(
                            spread < 24 && rgb[0] > 120,
                            "{mat} white should be bright neutral: {rgb:?}"
                        );
                    }
                }
                "black" => {
                    let lum = luma([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8]);
                    assert!(lum < 70.0, "{mat} black too bright: {rgb:?}");
                }
                _ => {}
            }
        }
    }
}
