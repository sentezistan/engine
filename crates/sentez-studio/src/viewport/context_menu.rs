use super::{selectable, EditorSession, View};
use crate::ui::widgets::{popup_menu, MenuEntry};
use sentez_types::InstanceId;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Menu {
    item: Vec<Item>,
}
#[derive(serde::Deserialize)]
struct Item {
    id: String,
    label: String,
    shortcut: String,
}
static MENU: LazyLock<Menu> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/studio/viewport_menu.toml"
    ))
    .unwrap()
});

fn target(s: &mut EditorSession, id: Option<InstanceId>) {
    match id {
        Some(id) if !s.selection.contains(&id) => s.select(id, false),
        None => s.clear_selection(),
        _ => {}
    }
}

pub(super) fn show(
    resp: &egui::Response,
    s: &mut EditorSession,
    view: &View,
    scene: &sentez_render::Scene,
) {
    if resp.secondary_clicked() {
        let hit = resp.interact_pointer_pos().and_then(|p| {
            let dm = s.dm.borrow();
            let (part, _) = selectable::pick(&dm, &scene.skinned, view.ray(p))?;
            Some(
                if s.selection.contains(&part) || resp.ctx.input(|i| i.modifiers.alt) {
                    part
                } else {
                    selectable::owner(&dm, part)
                },
            )
        });
        target(s, hit);
    }
    let action = popup_menu(resp, || {
        MENU.item
            .iter()
            .map(|i| {
                let selected = !s.selection.is_empty();
                let enabled = match i.id.as_str() {
                    "paste" => !s.clipboard.is_empty(),
                    "paste_into" => selected && !s.clipboard.is_empty(),
                    "ungroup" => s.selection.iter().any(|&id| {
                        let dm = s.dm.borrow();
                        dm.is_a(id, sentez_types::names::Model)
                            || dm.is_a(id, sentez_types::names::Folder)
                    }),
                    _ => selected,
                };
                MenuEntry::item(&i.id, &i.label, enabled).shortcut(&i.shortcut)
            })
            .collect()
    });
    match action.as_deref() {
        Some("cut") => s.cut_selection(),
        Some("copy") => s.copy_selection(),
        Some("paste") => s.paste(false),
        Some("paste_into") => s.paste(true),
        Some("duplicate") => s.duplicate_selection(),
        Some("delete") => s.delete_selection(),
        Some("group") => s.group_default(),
        Some("ungroup") => s.ungroup_selection(),
        Some("focus") => s.focus_request = true,
        _ => {}
    }
}

#[test]
fn context_target_preserves_groups_and_clears_empty_space() {
    assert!(!MENU.item.is_empty());
    let mut s = EditorSession::new();
    s.insert(sentez_types::names::Part);
    let first = s.primary().unwrap();
    s.insert(sentez_types::names::Part);
    let second = s.primary().unwrap();
    s.select(first, true);
    target(&mut s, Some(second));
    assert_eq!(s.selection.len(), 2);
    target(&mut s, None);
    assert!(s.selection.is_empty());
    target(&mut s, Some(first));
    assert_eq!(s.selection, [first]);
}
