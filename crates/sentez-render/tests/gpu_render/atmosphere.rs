use super::*;
use sentez_render::scene::{Air, SunRays};

#[test]
fn distance_fog_changes_geometry_and_atmosphere_also_affects_the_sky() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut scene = Builder(Vec::new()).ground("Grass").scene();
    let render = |gpu: &mut Headless, scene: &Scene| gpu.render_image(scene, &camera(), W, H);
    scene.environment.air = Air::Fog {
        start: 0.,
        end: 1.,
        color: Vec3::X,
    };
    let red = render(&mut gpu, &scene);
    let [r, g, b] = px(&red, W as usize / 2, H as usize - 10);
    assert!(r > g && r > b);
    scene.environment.air = Air::Fog {
        start: 0.,
        end: 1.,
        color: Vec3::Z,
    };
    let blue = render(&mut gpu, &scene);
    let [r, g, b] = px(&blue, W as usize / 2, H as usize - 10);
    assert!(b > g && b > r);
    assert_eq!(px(&red, 10, 5), px(&blue, 10, 5));
    scene.environment.air = Air::Atmosphere {
        density: 1.,
        offset: 0.,
        haze: 4.,
        glare: 0.,
        color: Vec3::Y,
        decay: Vec3::Y,
    };
    let green = render(&mut gpu, &scene);
    assert_ne!(px(&blue, 10, 5), px(&green, 10, 5));
}

#[test]
fn sun_rays_need_visible_sky_and_a_sun_in_front_of_the_camera() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let cam = Camera {
        eye: Vec3::ZERO,
        yaw: 0.,
        pitch: 0.,
        ..Camera::default()
    };
    let mut builder = Builder(Vec::new());
    let visible = Vec3::new(0., 0.15, -1.).normalize();
    for (direction, wall, expected) in [
        (visible, false, true),
        (-visible, false, false),
        (visible, true, false),
    ] {
        if wall {
            builder.part(
                Shape::Block,
                [0., 0., -5.],
                [100., 100., 1.],
                [0.2; 3],
                "Plastic",
                0.,
            );
        }
        let mut scene = builder.scene();
        scene.light_dir = -direction;
        let plain = gpu.render_image(&scene, &cam, W, H);
        scene.environment.rays = Some(SunRays {
            intensity: 1.,
            spread: 1.,
        });
        let lit = gpu.render_image(&scene, &cam, W, H);
        let changed = plain
            .rgba
            .iter()
            .zip(&lit.rgba)
            .filter(|(a, b)| a.abs_diff(**b) > 2)
            .count();
        assert_eq!(changed > 100, expected, "wall={wall} pixels={changed}");
    }
}
