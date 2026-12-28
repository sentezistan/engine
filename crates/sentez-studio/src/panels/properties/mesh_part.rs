//! Embedded material images belong to the source mesh, not a separate project file.
use super::{EditorSession, InstanceId};
use sentez_types::{names, text};
use std::time::{Duration, Instant};

fn labels(root: &std::path::Path, content: &str) -> Vec<String> {
    sentez_render::cached_color_maps(root, content)
        .into_iter()
        .map(|(index, w, h)| text::fill("studio_assets.embedded_map", &[&(index + 1), &w, &h]))
        .collect()
}

pub(super) fn show(ui: &mut egui::Ui, s: &EditorSession, id: InstanceId, needle: &str) {
    let dm = s.dm.borrow();
    if !dm.is_a(id, names::MeshPart) {
        return;
    }
    let Some(path) = s.path.as_deref() else {
        return;
    };
    let Some(value) = dm.property(id, names::MeshId) else {
        return;
    };
    let Some(content) = value.as_str() else {
        return;
    };
    let key = ui
        .id()
        .with(("embedded-images", s.documents.epoch, path, content));
    let cached = ui.data(|d| d.get_temp::<(Instant, Vec<String>)>(key));
    let rows = match cached {
        Some((time, rows)) if time.elapsed() < Duration::from_secs(1) => rows,
        _ => {
            let rows = labels(&sentez_project::pack::assets_beside(path), content);
            ui.data_mut(|d| d.insert_temp(key, (Instant::now(), rows.clone())));
            rows
        }
    };
    for row in rows {
        if row.to_lowercase().contains(needle) || "texture".contains(needle) {
            ui.label(row).on_hover_text(content);
        }
    }
}

#[test]
fn embedded_images_are_read_from_the_bound_mesh_cache() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.obj");
    let bytes = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    std::fs::write(&path, bytes).unwrap();
    let mut asset = sentez_render::prepare_mesh("test.obj", bytes).unwrap();
    std::sync::Arc::make_mut(&mut asset)
        .images
        .insert(0, image::RgbaImage::new(4, 2));
    sentez_render::cache_mesh(&path.canonicalize().unwrap(), asset);
    let id = format!("{}test.obj", sentez_types::asset_id::project_prefix());
    let rows = labels(dir.path(), &id);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains('4') && rows[0].contains('2'));
}
