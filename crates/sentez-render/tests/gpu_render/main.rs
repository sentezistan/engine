//! Renders scenes on the GPU (a software Vulkan/GL adapter is enough), compares them with the CPU
//! reference backend and, with `SENTEZ_SHOTS_DIR` set, writes PNGs for inspection.
//! Skipped when no adapter exists, unless `SENTEZ_REQUIRE_GPU=1`.

use sentez_render::camera::Camera;
use sentez_render::depth::{render as cpu_render, Image, Quality};
use sentez_render::gpu::{level, Headless};
use sentez_render::scene::{DrawPart, Scene, Shape};
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Color3, InstanceId, Vector3};
mod atmosphere;
mod lighting;
mod materials;
mod post_effect;
mod sky_selection;

const W: u32 = 480;
const H: u32 = 300;

fn headless(level_name: &str) -> Option<Headless> {
    let h = Headless::new(level(level_name).unwrap());
    if h.is_none() {
        assert!(
            std::env::var("SENTEZ_REQUIRE_GPU").is_err(),
            "no GPU adapter but SENTEZ_REQUIRE_GPU is set"
        );
        eprintln!("skipped: no wgpu adapter");
    }
    h
}

struct Builder(Vec<DrawPart>);

impl Builder {
    fn part(
        &mut self,
        shape: Shape,
        pos: [f32; 3],
        size: [f32; 3],
        color: [f32; 3],
        material: &str,
        transparency: f32,
    ) -> &mut Self {
        self.0.push(DrawPart {
            id: InstanceId(self.0.len() as u64 + 1),
            cframe: CFrame::from_position(Vector3::new(pos[0], pos[1], pos[2])),
            size: Vector3::new(size[0], size[1], size[2]),
            color: Color3::new(color[0], color[1], color[2]),
            transparency,
            shape,
            material: material.to_string(),
            reflectance: 0.0,
            cast_shadow: true,
            pickable: true,
        });
        self
    }
    fn ground(&mut self, material: &str) -> &mut Self {
        self.part(
            Shape::Block,
            [0.0, -0.5, 0.0],
            [300.0, 1.0, 300.0],
            [0.55, 0.62, 0.45],
            material,
            0.0,
        )
    }
    fn scene(&self) -> Scene {
        Scene {
            proxies: Vec::new(),
            skinned: Vec::new(),
            parts: self.0.clone(),
            global_shadows: true,
            light_dir: -Vec3::new(0.45, 0.8, 0.35).normalize(),
            daylight: 1.0,
            sky: None,
            surfaces: Vec::new(),
            environment: Default::default(),
            sky_settings: Default::default(),
        }
    }
}

fn camera() -> Camera {
    Camera {
        eye: Vec3::new(0.0, 7.0, 16.0),
        yaw: 0.0,
        pitch: -0.28,
        ..Camera::default()
    }
}

fn px(img: &Image, x: usize, y: usize) -> [u8; 3] {
    let i = (y * img.width + x) * 4;
    [img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]
}

fn luma(c: [u8; 3]) -> f32 {
    0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32
}

fn save(name: &str, gpu: &Image, cpu: Option<&Image>) {
    let Ok(dir) = std::env::var("SENTEZ_SHOTS_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let write = |path: String, img: &Image| {
        let file = std::fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(file, img.width as u32, img.height as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .unwrap()
            .write_image_data(&img.rgba)
            .unwrap();
    };
    write(format!("{dir}/gpu-{name}.png"), gpu);
    if let Some(c) = cpu {
        write(format!("{dir}/cpu-{name}.png"), c);
    }
}

fn correlation(a: &Image, b: &Image) -> f32 {
    let block = 8;
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for by in (0..a.height - block).step_by(block) {
        for bx in (0..a.width - block).step_by(block) {
            let mean = |img: &Image| {
                let mut s = 0.0;
                for y in 0..block {
                    for x in 0..block {
                        s += luma(px(img, bx + x, by + y));
                    }
                }
                s / (block * block) as f32
            };
            xs.push(mean(a));
            ys.push(mean(b));
        }
    }
    let n = xs.len() as f32;
    let (mx, my) = (xs.iter().sum::<f32>() / n, ys.iter().sum::<f32>() / n);
    let cov: f32 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let vx: f32 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let vy: f32 = ys.iter().map(|y| (y - my).powi(2)).sum();
    cov / (vx.sqrt() * vy.sqrt()).max(1e-6)
}

fn pbr_scene() -> Scene {
    let mut b = Builder(Vec::new());
    b.ground("Grass");
    let mats = [
        "Brick",
        "Metal",
        "Marble",
        "Wood",
        "Concrete",
        "DiamondPlate",
        "Granite",
        "Fabric",
    ];
    for (i, m) in mats.iter().enumerate() {
        let x = -14.0 + i as f32 * 4.0;
        let shape = if i % 2 == 0 {
            Shape::Block
        } else {
            Shape::Ball
        };
        b.part(
            shape,
            [x, 1.6, -6.0],
            [3.2, 3.2, 3.2],
            [0.75, 0.72, 0.7],
            m,
            0.0,
        );
    }
    b.part(
        Shape::Cylinder,
        [-6.0, 1.0, -1.0],
        [4.0, 2.0, 2.0],
        [0.7, 0.2, 0.2],
        "SmoothPlastic",
        0.0,
    );
    b.part(
        Shape::Wedge,
        [0.0, 1.0, -1.0],
        [3.0, 2.0, 3.0],
        [0.2, 0.4, 0.8],
        "Plastic",
        0.0,
    );
    b.scene()
}
