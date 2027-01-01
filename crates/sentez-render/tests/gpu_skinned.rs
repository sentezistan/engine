//! Renders the imported mannequin through the skinned pipeline on a software adapter and checks
//! pixels. With `SENTEZ_SHOTS_DIR` set it writes PNGs. Skipped without an adapter unless
//! `SENTEZ_REQUIRE_GPU=1`.

use sentez_import::{FormatRegistry, ImportContext};
use sentez_render::camera::Camera;
use sentez_render::depth::Image;
use sentez_render::gpu::{level, Headless};
use sentez_render::scene::{DrawPart, Scene, Shape};
use sentez_render::skinned::{SkinnedAsset, SkinnedDraw};
use sentez_types::glam::{Mat4, Quat, Vec3};
use sentez_types::{CFrame, Color3, InstanceId, Vector3};
use std::sync::Arc;

const W: u32 = 480;
const H: u32 = 360;

fn headless() -> Option<Headless> {
    let h = Headless::new(level("High").unwrap());
    if h.is_none() {
        assert!(
            std::env::var("SENTEZ_REQUIRE_GPU").is_err(),
            "no GPU adapter but SENTEZ_REQUIRE_GPU is set"
        );
        eprintln!("skipped: no wgpu adapter");
    }
    h
}

fn mannequin() -> Arc<SkinnedAsset> {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/characters/default/UAL1_Standard.glb"
    ))
    .unwrap();
    let model = FormatRegistry::embedded()
        .import("UAL1_Standard.glb", &bytes, &ImportContext::default())
        .unwrap();
    Arc::new(SkinnedAsset::from_model(&model, 0).unwrap())
}

fn scene(draws: Vec<SkinnedDraw>, ground_y: Option<f32>) -> Scene {
    let parts = ground_y
        .map(|y| DrawPart {
            id: InstanceId(900),
            cframe: CFrame::from_position(Vector3::new(0.0, y - 0.5, 0.0)),
            size: Vector3::new(60.0, 1.0, 60.0),
            color: Color3::new(0.55, 0.62, 0.45),
            transparency: 0.0,
            shape: Shape::Block,
            material: "Plastic".into(),
            reflectance: 0.0,
            cast_shadow: true,
            pickable: true,
        })
        .into_iter()
        .collect();
    Scene {
        proxies: Vec::new(),
        skinned: draws,
        parts,
        global_shadows: true,
        light_dir: -Vec3::new(0.45, 0.8, 0.35).normalize(),
        daylight: 1.0,
        sky: None,
        surfaces: Vec::new(),
        environment: Default::default(),
        sky_settings: Default::default(),
    }
}

fn draw(asset: &Arc<SkinnedAsset>, id: u64, root: Mat4, arm: f32) -> SkinnedDraw {
    let mut locals = asset.rest_locals().to_vec();
    let node = asset.node_index("upperarm_l").unwrap();
    locals[node].rotation = Quat::from_rotation_z(arm) * locals[node].rotation;
    SkinnedDraw {
        pbr_maps: Default::default(),
        color_map: None,
        tint: sentez_types::glam::Vec3::ONE,
        opacity: 1.,
        cast_shadow: true,
        double_sided: true,
        id: InstanceId(id),
        asset: asset.clone(),
        palette: sentez_render::skinned::DrawTransform::Joints(asset.palette(root, &locals)),
    }
}

fn camera_for(asset: &SkinnedAsset, spread: f32) -> Camera {
    let (lo, hi) = asset.bounds(&asset.palette(Mat4::IDENTITY, asset.rest_locals()));
    let center = (lo + hi) * 0.5;
    let size = (hi - lo).max_element().max(spread);
    Camera {
        eye: center + Vec3::new(0.0, 0.0, size * 1.7),
        yaw: 0.0,
        pitch: 0.0,
        ..Camera::default()
    }
}

fn differing(a: &Image, b: &Image) -> usize {
    let (pa, pb) = (a.rgba.as_chunks::<4>().0, b.rgba.as_chunks::<4>().0);
    pa.iter().zip(pb).filter(|(x, y)| x != y).count()
}

fn save(name: &str, img: &Image) {
    let Ok(dir) = std::env::var("SENTEZ_SHOTS_DIR") else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
    let mut enc = png::Encoder::new(file, img.width as u32, img.height as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(&img.rgba)
        .unwrap();
}

#[test]
fn double_sided_shows_both_orientations_of_a_plane() {
    let Some(mut gpu) = headless() else { return };
    let asset =
        sentez_render::prepare_mesh("plane.obj", b"v -1 -1 0\nv 1 -1 0\nv 0 1 0\nf 1 2 3\n")
            .unwrap();
    let cam = Camera {
        eye: Vec3::new(0., 0., 4.),
        yaw: 0.,
        pitch: 0.,
        ..Camera::default()
    };
    let empty = gpu.render_image(&scene(vec![], None), &cam, W, H);
    let mut coverage = |double_sided: bool, angle: f32| {
        let plane = SkinnedDraw {
            asset: asset.clone(),
            id: InstanceId(7),
            tint: Vec3::ONE,
            opacity: 1.,
            pbr_maps: Default::default(),
            color_map: None,
            cast_shadow: false,
            double_sided,
            palette: sentez_render::skinned::DrawTransform::Rigid(Mat4::from_rotation_y(angle)),
        };
        differing(
            &empty,
            &gpu.render_image(&scene(vec![plane], None), &cam, W, H),
        )
    };
    let half_turn = std::f32::consts::PI;
    let front = coverage(false, 0.);
    let back = coverage(false, half_turn);
    assert!(front.max(back) > 300 && front.min(back) == 0);
    assert!(coverage(true, 0.) > 300 && coverage(true, half_turn) > 300);
}

#[test]
fn tpose_draws_pixels_and_rotating_the_upper_arm_changes_them() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 0.0);
    let empty = gpu.render_image(&scene(vec![], None), &cam, W, H);
    let tpose = gpu.render_image(
        &scene(vec![draw(&asset, 1, Mat4::IDENTITY, 0.0)], None),
        &cam,
        W,
        H,
    );
    let drawn = differing(&empty, &tpose);
    let arm_down = gpu.render_image(
        &scene(vec![draw(&asset, 1, Mat4::IDENTITY, 1.0)], None),
        &cam,
        W,
        H,
    );
    let moved = differing(&tpose, &arm_down);
    println!("mannequin pixels: {drawn}, changed by upper-arm rotation: {moved}");
    save("mannequin-tpose", &tpose);
    save("mannequin-arm-rotated", &arm_down);
    assert!(
        drawn > 2000,
        "mannequin should cover thousands of pixels, got {drawn}"
    );
    assert!(
        moved > 300,
        "rotating the arm must change pixels, got {moved}"
    );
}

#[test]
fn clearing_color_map_restores_embedded_pixels_without_rebuilding_geometry() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 0.0);
    let mut world = scene(vec![draw(&asset, 1, Mat4::IDENTITY, 0.0)], None);
    let original = gpu.render_image(&world, &cam, W, H);
    let map = sentez_render::BUILTINS
        .iter()
        .find(|(_, name, _)| name.ends_with(".color.png"))
        .unwrap();
    world.skinned[0].color_map = Some(map.0.to_owned());
    let mapped = gpu.render_image(&world, &cam, W, H);
    assert!(differing(&original, &mapped) > 300);
    world.skinned[0].color_map = None;
    let restored = gpu.render_image(&world, &cam, W, H);
    assert_eq!(differing(&original, &restored), 0);
    assert_eq!(gpu.renderer.skinned_mesh_count(), 1);
}

#[test]
fn scalar_maps_override_vertex_factors_and_can_be_removed() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 0.0);
    let mut world = scene(vec![draw(&asset, 1, Mat4::IDENTITY, 0.0)], None);
    let original = gpu.render_image(&world, &cam, W, H);
    let map = sentez_render::BUILTINS
        .iter()
        .find(|(_, name, _)| name.ends_with(".roughness.png"))
        .unwrap();
    world.skinned[0].pbr_maps.metalness = Some(map.0.to_owned());
    world.skinned[0].pbr_maps.roughness = Some(map.0.to_owned());
    let mapped = gpu.render_image(&world, &cam, W, H);
    assert!(differing(&original, &mapped) > 300);
    world.skinned[0].pbr_maps = Default::default();
    let restored = gpu.render_image(&world, &cam, W, H);
    assert_eq!(differing(&original, &restored), 0);
}

#[test]
fn instances_share_one_mesh_and_only_palettes_differ() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 4.0);
    let draws = (0..3)
        .map(|i| {
            let root = Mat4::from_translation(Vec3::new(i as f32 * 1.4 - 1.4, 0.0, 0.0));
            draw(&asset, 10 + i, root, i as f32 * 0.5)
        })
        .collect();
    let img = gpu.render_image(&scene(draws, None), &cam, W, H);
    let empty = gpu.render_image(&scene(vec![], None), &cam, W, H);
    save("mannequin-three", &img);
    assert_eq!(gpu.renderer.skinned_mesh_count(), 1);
    let covered = differing(&empty, &img);
    println!("three instances cover {covered} pixels");
    assert!(covered > 1500);
}

#[test]
fn offscreen_instances_are_culled() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 0.0);
    let behind = Mat4::from_translation(Vec3::new(0.0, 0.0, 500.0));
    let empty = gpu.render_image(&scene(vec![], None), &cam, W, H);
    let img = gpu.render_image(&scene(vec![draw(&asset, 1, behind, 0.0)], None), &cam, W, H);
    assert_eq!(differing(&empty, &img), 0);
}

#[test]
fn selection_outline_tints_the_skinned_silhouette() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let cam = camera_for(&asset, 0.0);
    let s = scene(vec![draw(&asset, 7, Mat4::IDENTITY, 0.0)], None);
    let plain = gpu.render_image(&s, &cam, W, H);
    let selected = gpu.selection_image(&s, &cam, W, H, &[InstanceId(7)]);
    let other = gpu.selection_image(&s, &cam, W, H, &[InstanceId(8)]);
    let outlined = differing(&plain, &selected);
    println!("selection outline pixels: {outlined}");
    // The surface tint strength is data; at zero Studio draws the outline lines only.
    if sentez_render::style::style().selection.fill > 0.0 {
        assert!(outlined > 1000);
    } else {
        assert_eq!(outlined, 0);
    }
    assert_eq!(differing(&plain, &other), 0);
}

#[test]
fn shadow_map_follows_the_pose() {
    let Some(mut gpu) = headless() else { return };
    let asset = mannequin();
    let (lo, _) = asset.bounds(&asset.palette(Mat4::IDENTITY, asset.rest_locals()));
    let cam = Camera {
        eye: Vec3::new(0.0, 4.0, 9.0),
        yaw: 0.0,
        pitch: -0.3,
        ..Camera::default()
    };
    let pose = |arm: f32| scene(vec![draw(&asset, 1, Mat4::IDENTITY, arm)], Some(lo.y));
    gpu.render_image(&pose(0.0), &cam, W, H);
    gpu.render_image(&pose(0.0), &cam, W, H);
    assert!(
        gpu.renderer.stats().shadow_cached,
        "same pose reuses the shadow map"
    );
    let a = gpu.render_image(&pose(0.0), &cam, W, H);
    save("mannequin-shadow", &a);
    let b = gpu.render_image(&pose(1.2), &cam, W, H);
    assert!(
        !gpu.renderer.stats().shadow_cached,
        "a new pose redraws the shadow map"
    );
    assert!(gpu.renderer.stats().shadow_drawn);
    assert!(differing(&a, &b) > 300);
}

fn play_camera(dm: &sentez_dom::DataModel) -> Camera {
    use sentez_types::{names as n, Variant};
    let ws = dm.find_service(n::Workspace).unwrap();
    let Some(Variant::Ref(Some(camera))) = dm.property(ws, n::CurrentCamera) else {
        panic!("missing Play camera")
    };
    let cf = dm.property(camera, n::CFrame).unwrap().as_cframe().unwrap();
    let look = -cf.rotation.z_axis;
    Camera {
        eye: cf.position.to_glam(),
        yaw: (-look.x).atan2(-look.z),
        pitch: look.y.asin(),
        fov_degrees: dm
            .property(camera, n::FieldOfView)
            .unwrap()
            .as_f64()
            .unwrap() as f32,
    }
}

#[test]
fn play_mannequin() {
    use sentez_project::{place, templates};
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = sentez_runtime::Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    assert!(sentez_render::scene::extract(&g.dm.borrow())
        .skinned
        .is_empty());
    g.start();
    for _ in 0..30 {
        g.tick(1. / 60.);
    }
    let dm = g.dm.borrow();
    let mut scene = sentez_render::scene::extract(&dm);
    assert_eq!(scene.skinned.len(), 1);
    assert_eq!(scene.skinned[0].palette.len(), 65);
    let cam = play_camera(&dm);
    let Some(mut gpu) = headless() else { return };
    scene.global_shadows = false;
    let live = gpu.render_image(&scene, &cam, W, H);
    scene.skinned.clear();
    let empty = gpu.render_image(&scene, &cam, W, H);
    let pixels = differing(&live, &empty);
    println!("Play mannequin pixels without shadows: {pixels}");
    save("play-mannequin", &live);
    assert!(pixels > 1000);
}

#[test]
fn playing_a_track_changes_mannequin_pixels_between_consecutive_frames() {
    use sentez_project::{place, templates};
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = sentez_runtime::Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    for _ in 0..60 {
        g.tick(1. / 60.);
    }
    let Some(mut gpu) = headless() else { return };
    let play = |script: &str| g.runtime.run_source(script, "shot", None).unwrap();
    play(
        "local h = workspace:FindFirstChildWhichIsA('Model'):FindFirstChildWhichIsA('Humanoid', true)
         local a = Instance.new('Animation'); a.AnimationId = 'sentez://anim/Walk_Loop'
         _G.walk = h:LoadAnimation(a); _G.walk:Play(0)",
    );
    let render = |gpu: &mut Headless| {
        let dm = g.dm.borrow();
        let mut scene = sentez_render::scene::extract(&dm);
        scene.global_shadows = false;
        let cam = play_camera(&dm);
        let live = gpu.render_image(&scene, &cam, W, H);
        scene.skinned.clear();
        (live, gpu.render_image(&scene, &cam, W, H))
    };
    let (rest, empty) = render(&mut gpu);
    let mut previous = rest;
    let mut changes = Vec::new();
    for i in 0..10 {
        for _ in 0..4 {
            g.tick(1. / 60.);
        }
        let (frame, _) = render(&mut gpu);
        changes.push(differing(&previous, &frame));
        save(&format!("anim-track-{i:02}"), &frame);
        previous = frame;
    }
    println!("mannequin pixels {}", differing(&previous, &empty));
    println!("changed pixels between consecutive frames: {changes:?}");
    assert!(
        changes.iter().all(|c| *c > 20),
        "every frame must differ: {changes:?}"
    );
}

fn started(with_animate: bool) -> sentez_runtime::Game {
    use sentez_project::{place, templates};
    let mut dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    if !with_animate {
        let container = sentez_dom::starters::container(&dm, true).unwrap();
        let animate = sentez_dom::starters::existing(&dm, container, "Animate").unwrap();
        dm.destroy(animate);
    }
    let g = sentez_runtime::Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    for _ in 0..30 {
        g.tick(1. / 60.);
    }
    g
}

fn key(g: &sentez_runtime::Game, name: &str, pressed: bool) {
    let phase = if pressed { "Begin" } else { "End" };
    g.runtime
        .input("Keyboard", name, phase, 0., 0., 0.)
        .unwrap();
}

fn shot(g: &sentez_runtime::Game, gpu: &mut Headless) -> Image {
    let dm = g.dm.borrow();
    let mut scene = sentez_render::scene::extract(&dm);
    scene.global_shadows = false;
    // Frame differences must come from the character, not from ground decals scrolling past.
    scene.surfaces.clear();
    gpu.render_image(&scene, &play_camera(&dm), W, H)
}

fn walk_sequence(g: &sentez_runtime::Game, gpu: &mut Headless, prefix: &str) -> Vec<usize> {
    key(g, "W", true);
    for _ in 0..90 {
        g.tick(1. / 60.);
    }
    let mut previous = shot(g, gpu);
    let mut changes = Vec::new();
    for i in 0..10 {
        for _ in 0..3 {
            g.tick(1. / 60.);
        }
        let frame = shot(g, gpu);
        changes.push(differing(&previous, &frame));
        save(&format!("{prefix}-{i:02}"), &frame);
        previous = frame;
    }
    changes
}

#[test]
fn animate_walk_sequence_differs_between_frames_and_stays_still_without_animate() {
    let Some(mut gpu) = headless() else { return };
    let animated = walk_sequence(&started(true), &mut gpu, "anim-walk");
    let bare = walk_sequence(&started(false), &mut gpu, "anim-walk-noanimate");
    println!("anim-walk changed pixels per consecutive frame: {animated:?}");
    println!("anim-walk-noanimate changed pixels per consecutive frame: {bare:?}");
    assert!(animated.iter().all(|c| *c > 100), "{animated:?}");
    let sum = |v: &[usize]| v.iter().sum::<usize>();
    assert!(sum(&animated) > sum(&bare) * 4, "{animated:?} vs {bare:?}");
}

#[test]
fn idle_and_jump_frames_differ_from_each_other() {
    let Some(mut gpu) = headless() else { return };
    let g = started(true);
    for _ in 0..60 {
        g.tick(1. / 60.);
    }
    let idle = shot(&g, &mut gpu);
    save("anim-idle", &idle);
    key(&g, "Space", true);
    for _ in 0..14 {
        g.tick(1. / 60.);
    }
    let jump = shot(&g, &mut gpu);
    save("anim-jump", &jump);
    let changed = differing(&idle, &jump);
    println!("idle vs jump changed pixels: {changed}");
    assert!(changed > 200);
}

#[test]
fn shoulder_normal_wall_ads() {
    let Some(mut gpu) = headless() else { return };
    let g = started(true);
    let capture = |gpu: &mut Headless, label: &str| {
        for _ in 0..60 {
            g.tick(1. / 60.);
        }
        let camera = play_camera(&g.dm.borrow());
        let frame = shot(&g, gpu);
        save(&format!("cam-shoulder-{label}"), &frame);
        println!("{label}: eye {:?}, FOV {}", camera.eye, camera.fov_degrees);
        frame
    };
    let normal = capture(&mut gpu, "normal");
    g.runtime.run_source("local r=game.Players.LocalPlayer.Character.PrimaryPart; _G.wall=Instance.new('Part',workspace); _G.wall.Anchored=true; _G.wall.Size=Vector3.new(20,20,1);_G.wall.Position=r.Position+Vector3.new(0,0,4)","wall",None).unwrap();
    let wall = capture(&mut gpu, "wall");
    g.runtime
        .run_source("_G.wall:Destroy()", "remove", None)
        .unwrap();
    g.runtime
        .input("MouseButton2", "Unknown", "Begin", 0., 0., 0.)
        .unwrap();
    let ads = capture(&mut gpu, "ads");
    for (label, frame) in [("wall", wall), ("ads", ads)] {
        let changed = differing(&normal, &frame);
        println!("normal vs {label}: {changed} pixels");
        assert!(changed > 1000);
    }
}
