use super::*;
use sentez_types::UDim2;

#[test]
fn stroke_joins_restore_the_outer_shape() {
    let runs = Runs::new(
        r#"<stroke joins="Bevel">A<stroke joins="MITER">B</stroke>C</stroke>"#.into(),
        true,
    );
    assert_eq!(runs.spans[0].1.join.diagonal(), 0.5);
    assert_eq!(runs.spans[1].1.join.diagonal(), 1.);
    assert_eq!(runs.spans[2].1.join.diagonal(), 0.5);
}

#[test]
fn rich_highlight_ends_at_the_closing_tag() {
    let runs = Runs::new(
        r##"<mark color="#ff0000" transparency="0.5">A</mark>B"##.into(),
        true,
    );
    assert_eq!(runs.text, "AB");
    let background = |i: usize| {
        runs.spans[i]
            .1
            .format(16., Color32::WHITE, Tint::WHITE)
            .background
    };
    assert_eq!(background(0), Color32::RED.gamma_multiply(0.5));
    assert_eq!(background(1), Color32::TRANSPARENT);
}

#[test]
fn nested_stroke_and_font_opacity_are_local_to_the_tag() {
    let runs=Runs::new(r##"<stroke color="#ff0000" thickness="2"><font transparency="0.5" weight="Bold">A</font></stroke>B"##.into(),true);
    assert_eq!(runs.text, "AB");
    let styled = runs.spans[0].1;
    let stroke = styled.outline(Color32::WHITE, Tint::WHITE).unwrap();
    assert_eq!(stroke.width, 2.);
    assert_eq!(stroke.color, Color32::RED.gamma_multiply(0.5));
    assert!(styled.bold);
    assert!(runs.spans[1]
        .1
        .outline(Color32::WHITE, Tint::WHITE)
        .is_none());
}

#[test]
fn constrained_fields_and_hidden_labels_use_the_same_font_limits() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let root = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(root, Some(starter)).unwrap();
    let id = dm.create(names::TextBox).unwrap();
    dm.set_parent(id, Some(root)).unwrap();
    let c = dm.create(names::UITextSizeConstraint).unwrap();
    dm.set_parent(c, Some(id)).unwrap();
    dm.set_property(c, names::MinTextSize, Variant::Int(12))
        .unwrap();
    dm.set_property(c, names::MaxTextSize, Variant::Int(24))
        .unwrap();
    dm.set_property(id, names::TextScaled, Variant::Bool(true))
        .unwrap();
    dm.set_property(id, names::RichText, Variant::Bool(true))
        .unwrap();
    dm.set_property(id, names::Visible, Variant::Bool(false))
        .unwrap();
    dm.set_property(
        id,
        names::Text,
        Variant::String("<uppercase>hi</uppercase><!--note--><smallcaps>ya</smallcaps>".into()),
    )
    .unwrap();
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        assert_eq!(
            field_size(ctx, &dm, id, egui::vec2(500., 200.), "Hello"),
            24.
        );
        assert_eq!(field_size(ctx, &dm, id, egui::vec2(10., 1.), "Hello"), 12.);
        assert!(layout_gui(ctx, &mut dm, &[root], Vector2::new(800., 600.)).is_empty());
        assert_eq!(
            dm.property(id, names::ContentText),
            Some(Variant::String("HIYA".into()))
        );
        dm.set_property(id, names::TextScaled, Variant::Bool(false))
            .unwrap();
        dm.set_property(id, names::Visible, Variant::Bool(true))
            .unwrap();
        dm.set_property(id, names::Size, Variant::UDim2(UDim2::default()))
            .unwrap();
        let xy = dm
            .db()
            .enum_info(names::AutomaticSize)
            .unwrap()
            .by_name("XY")
            .unwrap()
            .value;
        dm.set_property(
            id,
            names::AutomaticSize,
            Variant::Enum(sentez_types::EnumValue::new(names::AutomaticSize, xy)),
        )
        .unwrap();
        let items = layout_gui(ctx, &mut dm, &[root], Vector2::new(800., 600.));
        assert!(items[0].rect.max.x > items[0].rect.min.x);
        assert_eq!(
            dm.property(id, names::AbsoluteSize),
            dm.property(id, names::TextBounds)
        );
    });
}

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
