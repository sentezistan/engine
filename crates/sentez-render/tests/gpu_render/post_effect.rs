use super::*;
use sentez_render::scene::{Bloom, Focus};

#[test]
fn hdr_effects_preserve_focus_and_skip_zero_strength() {
    let Some(mut gpu) = headless("High") else {
        return;
    };
    let mut scene = pbr_scene();
    let render = |gpu: &mut Headless, scene: &Scene| gpu.render_image(scene, &camera(), W, H);
    let plain = render(&mut gpu, &scene);
    let changed = |img: &Image| {
        plain
            .rgba
            .iter()
            .zip(&img.rgba)
            .filter(|(a, b)| a.abs_diff(**b) > 2)
            .count()
    };
    scene.environment.bloom = Some(Bloom {
        intensity: 1.,
        size: 24.,
        threshold: 0.2,
    });
    let glow = render(&mut gpu, &scene);
    assert!(changed(&glow) > 100);
    scene.environment.bloom.as_mut().unwrap().intensity = 0.;
    assert!(render(&mut gpu, &scene).rgba == plain.rgba);
    scene.environment.focus = Some(Focus {
        distance: 1.,
        radius: 0.,
        near: 0.,
        far: 1.,
    });
    let blurred = render(&mut gpu, &scene);
    assert!(changed(&blurred) > 100);
    scene.environment.focus.as_mut().unwrap().radius = 100_000.;
    assert!(render(&mut gpu, &scene).rgba == plain.rgba);
    save("focus-off", &plain, None);
    save("focus-far", &blurred, None);
    save("bloom", &glow, None);
}
