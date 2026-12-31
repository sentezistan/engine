use super::*;

#[test]
fn project_faces_apply_after_registration_and_clear_on_switch() {
    let root = std::env::temp_dir().join(format!(
        "sentez-fonts-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dir = root.join("fonts");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.ttf"), b"invalid").unwrap();
    std::fs::write(
        dir.join("Title.ttf"),
        include_bytes!("../../../../../data/fonts/Inter.ttf"),
    )
    .unwrap();
    std::fs::copy(dir.join("Title.ttf"), dir.join("Title-Bold.ttf")).unwrap();
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let id = dm.create(names::TextLabel).unwrap();
    let uri = format!("{}fonts/Title.ttf", project_prefix());
    dm.set_property(id, names::FontFace, Variant::String(uri.clone()))
        .unwrap();
    dm.set_property(id, names::Text, Variant::String("Başlık".into()))
        .unwrap();
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        set_assets(ctx, Some(&root));
        assert!(project_fonts(ctx).contains(&uri));
    });
    let _ = ctx.run(Default::default(), |ctx| {
        let family = field_family(ctx, &dm, id);
        assert!(matches!(family, FontFamily::Name(_)));
        let label = text_layout::measure(ctx, &dm, id, egui::vec2(200., 80.), Tint::WHITE).unwrap();
        assert_eq!(label.galley.job.sections[0].format.font_id.family, family);
        dm.set_property(id, names::RichText, Variant::Bool(true))
            .unwrap();
        dm.set_property(id, names::Text, Variant::String("<b>A</b>B".into()))
            .unwrap();
        let rich = text_layout::measure(ctx, &dm, id, egui::vec2(200., 80.), Tint::WHITE).unwrap();
        let sections = &rich.galley.job.sections;
        assert_ne!(sections[0].format.font_id.family, family);
        assert_eq!(sections[1].format.font_id.family, family);
        assert!(!rich.ink[0].bold);
        set_assets(ctx, None);
        assert!(project_fonts(ctx).is_empty());
        assert_eq!(field_family(ctx, &dm, id), FontFamily::Proportional);
    });
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn legacy_styles_select_mono_weight_and_slant() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let id = dm.create(names::TextBox).unwrap();
    let ctx = egui::Context::default();
    for (name, mono, bold, italic) in [
        ("RobotoMono", true, false, false),
        ("ArialBold", false, true, false),
        ("SourceSansItalic", false, false, true),
    ] {
        dm.set_property(id, names::FontFace, Variant::String(name.into()))
            .unwrap();
        let face = resolve(&ctx, &dm, id);
        assert_eq!(
            (face.family == FontFamily::Monospace, face.bold, face.italic),
            (mono, bold, italic)
        );
    }
}
