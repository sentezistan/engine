//! The shipped `data/animations/*.toml` must equal a fresh bake of the character asset.
use sentez_anim::{library, Clip};
use sentez_render::clip_export::{export_all, rest_relative_local};

#[test]
fn shipped_clips_match_a_fresh_export_of_the_glb() {
    let fresh = export_all();
    assert_eq!(
        library::names().count(),
        fresh.len(),
        "run `cargo run -p sentez-render --example export_clips`"
    );
    for clip in &fresh {
        let shipped = library::load(&clip.name).unwrap_or_else(|| panic!("{} missing", clip.name));
        let (a, b) = (shipped.to_toml(), clip.to_toml());
        if let Some((x, y)) = a.lines().zip(b.lines()).find(|(x, y)| x != y) {
            let cut = |l: &str| l.chars().take(60).collect::<String>();
            panic!("{} drifted: {} vs {}", clip.name, cut(x), cut(y));
        }
        assert_eq!(a.len(), b.len(), "{} drifted", clip.name);
        let reparsed = Clip::from_toml(&clip.to_toml()).unwrap();
        assert_eq!(reparsed.frames, clip.frames);
    }
}

#[test]
fn loop_suffix_sets_looped_and_every_clip_is_sampled_at_the_configured_rate() {
    let rate = sentez_anim::SETTINGS.export.sample_hz;
    for clip in export_all() {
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
        let (t, r) = rest_relative_local(&baked, &b.name, frame).unwrap();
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
