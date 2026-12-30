use super::*;
use sentez_types::UDim2;

#[test]
fn nested_tags_restore_the_previous_style_and_keep_utf8_ranges() {
    let source = r##"<b>İç <font color="#00ff00" size="20"><i>ışık</i></font></b><br/>A &amp; B"##;
    let runs = Runs::new(source.into(), true);
    assert_eq!(runs.text, "İç ışık\nA & B");
    let (range, style) = &runs.spans[1];
    assert_eq!(&runs.text[range.clone()], "ışık");
    let format = style.format(1., Color32::WHITE, Tint::WHITE);
    assert!(style.bold && format.italics);
    assert_eq!(format.color, Color32::from_rgb(0, 255, 0));
    assert_eq!(format.font_id.size, 20.);
    assert!(!runs.spans.last().unwrap().1.bold);
    for (value, enabled) in [
        ("<b>plain</i>", true),
        (source, false),
        ("<font color='bad'>x</font>", true),
    ] {
        assert_eq!(Runs::new(value.into(), enabled).text, value);
    }
}

#[test]
fn scaled_measurements_follow_the_painted_galley_and_clear_for_hints() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let gui = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(gui, Some(starter)).unwrap();
    let id = dm.create(names::TextBox).unwrap();
    dm.set_parent(id, Some(gui)).unwrap();
    for key in [names::RichText, names::TextScaled] {
        dm.set_property(id, key, Variant::Bool(true)).unwrap();
    }
    dm.set_property(id, names::Text, Variant::String("<b>Merhaba</b>".into()))
        .unwrap();
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        let mut last = 0.;
        for height in [20, 80] {
            dm.set_property(
                id,
                names::Size,
                Variant::UDim2(UDim2::new(0., 500, 0., height)),
            )
            .unwrap();
            let elements = layout(&dm, &[gui], Vector2::new(800., 600.));
            publish_text(ctx, &mut dm, &elements);
            let revision = dm.revision();
            publish_text(ctx, &mut dm, &elements);
            assert_eq!(dm.revision(), revision);
            let actual =
                measure(ctx, &dm, id, egui::vec2(500., height as f32), Tint::WHITE).unwrap();
            let size = actual.galley.size();
            assert!(size.y > last && size.y.ceil() <= height as f32);
            last = size.y;
            assert_eq!(
                dm.property(id, names::TextBounds),
                Some(Variant::Vector2(Vector2::new(size.x.ceil(), size.y.ceil())))
            );
            assert_eq!(
                dm.property(id, names::ContentText),
                Some(Variant::String("Merhaba".into()))
            );
            assert_eq!(dm.property(id, names::TextFits), Some(Variant::Bool(true)));
            paint_elements(
                &ctx.layer_painter(egui::LayerId::background()),
                ctx.screen_rect(),
                &dm,
                &elements,
            );
        }
        dm.set_property(id, names::Text, Variant::String(String::new()))
            .unwrap();
        dm.set_property(id, names::PlaceholderText, Variant::String("Hint".into()))
            .unwrap();
        let elements = layout(&dm, &[gui], Vector2::new(800., 600.));
        publish_text(ctx, &mut dm, &elements);
        assert_eq!(
            dm.property(id, names::TextBounds),
            Some(Variant::Vector2(Vector2::ZERO))
        );
        assert_eq!(
            dm.property(id, names::ContentText),
            Some(Variant::String(String::new()))
        );
    });
}
