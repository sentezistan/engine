use super::*;
use crate::ui::icons;

#[test]
fn responsive_columns() {
    assert_eq!(grid(10., 4).0, 1);
    assert_eq!(grid(600., 4).0, 2);
    assert_eq!(grid(1100., 4).0, 4);
    assert!(grid(1100., 1).1 <= config::home().card_limit);
}

#[test]
fn home_shows_real_templates_without_creating_a_place() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut picker = Picker {
        home: true,
        page: Page::New,
        history: Some(Vec::new()),
        ..Default::default()
    };
    let mut s = empty();
    let _ = ctx.run(Default::default(), |ctx| picker.landing(ctx, &mut s));
    assert!(s.path.is_none());
    assert!(picker.error.is_empty());
    assert!(icons::has(&config::home().refresh_icon));
    assert!(icons::has(&config::home().check));
}

fn transition(template: Option<usize>) {
    let dir = tempfile::tempdir().unwrap();
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut picker = Picker {
        home: true,
        skip_history: true,
        template: template.unwrap_or_default(),
        name: "Preview".into(),
        ..Default::default()
    };
    let mut s = empty();
    let output = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            if template.is_some() {
                picker.cards(ui, false);
                picker.submit(dir.path(), &mut s, false);
            } else {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../examples/hello-world/game.snplace");
                picker.history = Some(vec![Project::new(path.clone())]);
                picker.previews.ready_project(path.clone());
                picker.library(ui, &mut s, false);
                picker.load(&mut s, path);
            }
        });
    });
    assert!(s.path.is_some() && !picker.home, "{}", picker.error);
    let mut drawn = false;
    for p in ctx.tessellate(output.shapes, output.pixels_per_point) {
        if let egui::epaint::Primitive::Mesh(m) = p.primitive {
            if m.texture_id != egui::TextureId::default() {
                drawn = true;
                assert!(
                    !output.textures_delta.free.contains(&m.texture_id),
                    "{:?}",
                    m.texture_id
                );
            }
        }
    }
    assert!(drawn);
    let next = ctx.run(Default::default(), crate::ui::begin_frame);
    assert!(!next.textures_delta.free.is_empty());
}
#[test]
fn transition_create() {
    for i in 0..TEMPLATES.len() {
        transition(Some(i));
    }
}
#[test]
fn transition_open() {
    transition(None);
}

#[test]
fn home_navigation_keeps_the_selected_template() {
    let mut picker = Picker {
        home: true,
        query: "old".into(),
        template: 1,
        ..Default::default()
    };
    picker.navigate(Page::New);
    assert!(picker.query.is_empty());
    assert_eq!(picker.template, 1);
    assert!(TEMPLATES.iter().all(|template| !template.hidden));
    assert!(TEMPLATES
        .iter()
        .all(|template| image::load_from_memory(template.thumbnail).is_ok()));
    let h = config::home();
    for icon in [
        &h.home_icon,
        &h.projects_icon,
        &h.new_icon,
        &h.folder_icon,
        &h.file_icon,
        &h.collapse_icon,
        &h.expand_icon,
    ] {
        assert!(icons::has(icon), "{icon}");
    }
}
