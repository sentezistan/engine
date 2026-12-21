//! The shipped `data/animations/*.toml` must equal a fresh bake of the character asset.
use sentez_anim::{library, Clip};
use sentez_render::clip_export::{export_all, rest_relative_local};

#[test]
fn shipped_clips_match_a_fresh_export_of_the_glb() {
    let fresh = export_all().unwrap();
    let tolerance = 3.0 / sentez_anim::SETTINGS.export.quantum;
    assert_eq!(
        library::names().count(),
        fresh.len(),
        "run `cargo run -p sentez-render --example export_clips`"
    );
    for clip in &fresh {
        let shipped = library::load(&clip.name).unwrap_or_else(|| panic!("{} missing", clip.name));
        assert_eq!(shipped.frames, clip.frames, "{}", clip.name);
        assert_eq!(shipped.looped, clip.looped, "{}", clip.name);
        assert!(
            (shipped.length - clip.length).abs() < tolerance,
            "{}",
            clip.name
        );
        assert_eq!(shipped.bones.len(), clip.bones.len(), "{} bones", clip.name);
        for (x, y) in shipped.bones.iter().zip(&clip.bones) {
            assert_eq!(x.name, y.name, "{}", clip.name);
            for (p, q) in [(&x.rotation, &y.rotation), (&x.position, &y.position)] {
                assert_eq!(p.len(), q.len(), "{} {}", clip.name, x.name);
                let worst = p
                    .iter()
                    .zip(q)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f32::max);
                assert!(
                    worst <= tolerance,
                    "{} {} drifted by {worst}",
                    clip.name,
                    x.name
                );
            }
        }
        let reparsed = Clip::from_toml(&clip.to_toml()).unwrap();
        assert_eq!(reparsed.frames, clip.frames);
    }
}

#[test]
fn loop_suffix_sets_looped_and_every_clip_is_sampled_at_the_configured_rate() {
    let rate = sentez_anim::SETTINGS.export.sample_hz;
    for clip in export_all().unwrap() {
        assert_eq!(
            clip.looped,
            clip.name
                .ends_with(&sentez_anim::SETTINGS.export.loop_suffix),
            "{}",
            clip.name
        );
        let step = clip.length / (clip.frames - 1) as f32;
        assert!(
            (step - rate.recip()).abs() < rate.recip() * 0.05,
            "{}",
            clip.name
        );
    }
}

#[test]
fn bind_relative_deltas_rebuild_the_glb_pose() {
    let (model, _) = {
        let m = sentez_import::FormatRegistry::embedded()
            .import(
                &sentez_dom::character::RIG.source,
                include_bytes!(env!("SENTEZ_CHARACTER")),
                &sentez_import::ImportContext::default(),
            )
            .unwrap();
        (m, ())
    };
    let source = model.clip("Walk_Loop").unwrap();
    let baked = library::load("Walk_Loop").unwrap();
    let frame = baked.frames / 3;
    let time = frame as f32 / (baked.frames - 1) as f32 * baked.length;
    let pose = model.pose(source, time);
    let mut checked = 0;
    for b in &baked.bones {
        let node = model.find_node(&b.name).unwrap();
        let (t, r) = rest_relative_local(&baked, &b.name, frame)
            .unwrap()
            .unwrap();
        assert!(
            r.dot(pose[node].rotation).abs() > 0.9999,
            "{} rotation",
            b.name
        );
        if !b.position.is_empty() {
            assert!(
                (t - pose[node].translation).length() < 0.01,
                "{} position",
                b.name
            );
        }
        checked += 1;
    }
    assert!(checked > 20);
}
