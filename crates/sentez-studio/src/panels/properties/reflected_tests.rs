use super::{collect, EditorSession};
use sentez_reflection::MemberKind;
use std::collections::BTreeMap;
#[test]
fn gameplay_rows_match_definitions_including_ancestors() {
    let session = EditorSession::new();
    let icons: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/theme/class_icons.toml"
    )))
    .unwrap();
    for class in [
        "Players",
        "Player",
        "PlayerScripts",
        "StarterPlayer",
        "StarterPlayerScripts",
        "StarterCharacterScripts",
        "Humanoid",
        "Animator",
        "SpawnLocation",
        "Motor6D",
        "Camera",
    ] {
        let id = session.dm.borrow_mut().create_unchecked(class).unwrap();
        let mut expected = BTreeMap::new();
        let db = sentez_reflection::embedded();
        for desc in db.ancestry(class) {
            for member in &desc.members {
                let MemberKind::Property {
                    ty,
                    studio_readable,
                    ..
                } = &member.kind
                else {
                    continue;
                };
                let hidden = ["Hidden", "NotBrowsable", "Deprecated"];
                if matches!(member.name.as_str(), "Parent" | "Source")
                    || !studio_readable
                    || hidden.iter().any(|tag| member.has_tag(tag))
                {
                    continue;
                }
                expected
                    .entry(member.name.clone())
                    .or_insert_with(|| ty.name.clone());
            }
        }
        let actual = collect::collect(&session, &[id])
            .into_iter()
            .flat_map(|(_, rows)| rows)
            .map(|row| (row.name, row.ty.name))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(actual, expected, "{class}");
        assert!(
            icons["icon"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["class"].as_str() == Some(class)),
            "{class}"
        );
    }
}
#[test]
fn sky_images_are_editable() {
    let s = EditorSession::new();
    let k = &*sentez_render::sky::FIELDS;
    let id = s.dm.borrow_mut().create(&k.class).unwrap();
    let groups = collect::collect(&s, &[id]);
    let rows: Vec<_> = groups.iter().flat_map(|(_, v)| v).collect();
    for key in k.images.iter().chain([&k.shown, &k.stars, &k.sun, &k.moon]) {
        let row = rows
            .iter()
            .find(|r| r.name == *key)
            .unwrap_or_else(|| panic!("missing {key}"));
        assert!(!row.read_only);
        if k.images.contains(key) {
            assert!(
                matches!(row.first(),sentez_types::Variant::Content(v) if v.starts_with("builtin://"))
            );
        }
    }
}

/// Sliders snap what they show; looking at a value off the step grid must not write it.
#[test]
fn showing_properties_never_edits_the_place() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut session = EditorSession::new();
    let lighting = session.dm.borrow().find_service("Lighting");
    session.selection = lighting.into_iter().collect();
    assert_eq!(session.selection.len(), 1);
    let revision = session.dm.borrow().revision();
    let mut panel = super::Properties::default();
    for _ in 0..4 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(360., 3000.),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| panel.show(ui, &mut session));
        });
    }
    assert_eq!(session.dm.borrow().revision(), revision);
    assert!(!session.dirty);
}

#[test]
fn gui_and_world_sizes_keep_their_own_categories() {
    let session = EditorSession::new();
    for (class, category) in [("Frame", "Data"), ("Part", "Transform")] {
        let id = session.dm.borrow_mut().create_unchecked(class).unwrap();
        let groups = collect::display(&session, &[id]);
        let rows = &groups.iter().find(|(c, _)| c == category).unwrap().1;
        assert!(rows.iter().any(|r| r.name == "Size"));
        if class == "Part" {
            assert_eq!(rows[0].name, "Size");
            assert_eq!(rows[1].name, "CFrame");
        } else {
            assert!(rows.iter().any(|r| r.name == "Position"));
        }
    }
}
