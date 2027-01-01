//! One fixed scene and camera set for before/after graphics comparisons. With `SENTEZ_SHOTS_DIR`
//! set it writes `gfx-<view>.png`; skipped when no adapter exists.

use sentez_render::camera::Camera;
use sentez_render::depth::Image;
use sentez_render::gpu::{level, Headless};
use sentez_render::scene::{DrawPart, Scene, Shape};
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Color3, InstanceId, Vector3};

const W: u32 = 960;
const H: u32 = 540;

fn part(parts: &mut Vec<DrawPart>, shape: Shape, p: [f32; 3], s: [f32; 3], c: [u8; 3], m: &str) {
    parts.push(DrawPart {
        id: InstanceId(parts.len() as u64 + 1),
        cframe: CFrame::from_position(Vector3::new(p[0], p[1], p[2])),
        size: Vector3::new(s[0], s[1], s[2]),
        color: Color3::new(
            f32::from(c[0]) / 255.0,
            f32::from(c[1]) / 255.0,
            f32::from(c[2]) / 255.0,
        ),
        transparency: 0.0,
        shape,
        material: m.to_string(),
        reflectance: 0.0,
        cast_shadow: true,
        pickable: true,
    });
}

fn scene() -> Scene {
    use Shape::{Ball, Block, Cylinder, Wedge};
    let mut p = Vec::new();
    let plastic = "Plastic";
    let smooth = "SmoothPlastic";
    part(
        &mut p,
        Block,
        [0.0, -0.5, 0.0],
        [400.0, 1.0, 400.0],
        [111, 126, 98],
        smooth,
    );
    part(
        &mut p,
        Block,
        [-9.0, 1.5, -4.0],
        [3.0, 3.0, 3.0],
        [196, 40, 28],
        plastic,
    );
    part(
        &mut p,
        Block,
        [-6.0, 1.5, -4.0],
        [3.0, 3.0, 3.0],
        [245, 205, 48],
        plastic,
    );
    part(
        &mut p,
        Block,
        [-7.5, 4.5, -4.0],
        [3.0, 3.0, 3.0],
        [13, 105, 172],
        plastic,
    );
    part(
        &mut p,
        Ball,
        [-2.0, 2.0, -2.0],
        [4.0, 4.0, 4.0],
        [196, 40, 28],
        smooth,
    );
    part(
        &mut p,
        Cylinder,
        [3.0, 1.5, -1.0],
        [3.0, 3.0, 3.0],
        [75, 151, 75],
        smooth,
    );
    part(
        &mut p,
        Wedge,
        [7.0, 1.5, -1.0],
        [3.0, 3.0, 4.0],
        [218, 133, 65],
        plastic,
    );
    for step in 0..4 {
        let h = 0.8 * (step + 1) as f32;
        part(
            &mut p,
            Block,
            [9.0 + step as f32 * 1.6, h / 2.0, -7.0],
            [1.6, h, 5.0],
            [163, 162, 165],
            plastic,
        );
    }
    for x in [-3.0, 4.0] {
        part(
            &mut p,
            Block,
            [x, 3.5, -10.0],
            [1.2, 7.0, 1.2],
            [242, 243, 243],
            smooth,
        );
    }
    part(
        &mut p,
        Block,
        [0.5, 7.5, -10.0],
        [9.0, 1.0, 4.0],
        [242, 243, 243],
        smooth,
    );
    part(
        &mut p,
        Block,
        [0.5, 3.0, -13.0],
        [14.0, 6.0, 1.0],
        [180, 128, 92],
        "Brick",
    );
    part(
        &mut p,
        Ball,
        [12.0, 5.5, -7.0],
        [2.0, 2.0, 2.0],
        [163, 162, 165],
        "Metal",
    );
    part(
        &mut p,
        Block,
        [-12.0, 0.6, 1.0],
        [2.0, 1.2, 2.0],
        [0, 255, 180],
        "Neon",
    );
    part(
        &mut p,
        Block,
        [-14.0, 10.0, -30.0],
        [6.0, 20.0, 6.0],
        [242, 243, 243],
        smooth,
    );
    part(
        &mut p,
        Block,
        [40.0, 12.0, -90.0],
        [14.0, 24.0, 14.0],
        [163, 162, 165],
        smooth,
    );
    Scene {
        proxies: Vec::new(),
        skinned: Vec::new(),
        parts: p,
        global_shadows: true,
        light_dir: -Vec3::new(0.45, 0.65, 0.4).normalize(),
        daylight: 1.0,
        sky: None,
        surfaces: Vec::new(),
        environment: Default::default(),
        sky_settings: Default::default(),
    }
}

fn save(dir: &str, name: &str, img: &Image) {
    std::fs::create_dir_all(dir).unwrap();
    let file = std::fs::File::create(format!("{dir}/gfx-{name}.png")).unwrap();
    let mut enc = png::Encoder::new(file, img.width as u32, img.height as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&img.rgba)
        .unwrap();
}

#[test]
fn comparison_views_render_identically_twice() {
    let Some(mut gpu) = Headless::new(level("High").unwrap()) else {
        assert!(
            std::env::var("SENTEZ_REQUIRE_GPU").is_err(),
            "no GPU adapter"
        );
        return;
    };
    let views = [
        ("wide", Vec3::new(3.0, 11.0, 20.0), 0.05, -0.36),
        ("close", Vec3::new(-10.0, 5.0, 6.0), -0.45, -0.3),
    ];
    let scene = scene();
    for (name, eye, yaw, pitch) in views {
        let camera = Camera {
            eye,
            yaw,
            pitch,
            ..Camera::default()
        };
        let first = gpu.render_image(&scene, &camera, W, H);
        let second = gpu.render_image(&scene, &camera, W, H);
        assert_eq!(first.rgba, second.rgba, "{name} is not stable");
        if let Ok(dir) = std::env::var("SENTEZ_SHOTS_DIR") {
            save(&dir, name, &first);
        }
    }
}
