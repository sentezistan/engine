use super::actions::TreeAction;
use crate::session::EditorSession;
use crate::ui::widgets::{popup_menu, MenuEntry};
use egui::Response;
use sentez_types::{names, InstanceId};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Menu {
    item: Vec<Item>,
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Item {
    id: String,
    label: String,
    frame_label: String,
    shortcut: String,
    class: String,
    separator: bool,
    items: Vec<Item>,
}

static MENU: LazyLock<Menu> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../../data/config/studio/explorer_menu.toml"
    ))
    .unwrap()
});

/// What the menu needs to know about the row it was opened on.
struct Target {
    id: InstanceId,
    movable: bool,
    groupable: bool,
    script: bool,
    children: bool,
    starter: bool,
    starter_player: bool,
    frames: bool,
    paste: bool,
    editable: bool,
}

impl Target {
    fn new(s: &EditorSession, id: InstanceId) -> Self {
        let starter = [false, true]
            .into_iter()
            .any(|ch| sentez_dom::starters::container(&s.dm.borrow(), ch) == Some(id));
        let dm = s.dm.borrow();
        Self {
            id,
            movable: !dm.db().is_service(dm.class(id).unwrap_or("")),
            groupable: dm.is_a(id, names::Model) || dm.is_a(id, names::Folder),
            script: dm.is_a(id, &crate::config::theme().metrics.document_class),
            children: !dm.children(id).is_empty(),
            starter,
            starter_player: dm.class(id) == Some(sentez_dom::starters::CONFIG.service.as_str()),
            frames: s.selects_gui_only(&dm),
            paste: !s.clipboard.is_empty(),
            editable: !s.is_playing(),
        }
    }

    /// `None` hides the entry; otherwise whether it can be used.
    fn state(&self, item: &Item) -> Option<bool> {
        match item.id.as_str() {
            "defaults" | "restore_defaults" => self.starter.then_some(self.editable),
            "block_character" => self.starter_player.then_some(self.editable),
            "paste_into" => self.paste.then_some(true),
            "ungroup" => self.groupable.then_some(true),
            "ask_assistant" => Some(self.editable),
            "edit_source" => self.script.then_some(true),
            "cut" | "copy" | "duplicate" | "delete" | "rename" | "group" | "group_folder"
            | "save_file" | "export_obj" | "export_gltf" => Some(self.movable),
            "select_children" => Some(self.children),
            _ => Some(true),
        }
    }

    fn label<'a>(&self, item: &'a Item) -> &'a str {
        match item.id.as_str() {
            "defaults" => &sentez_dom::starters::CONFIG.insert,
            "restore_defaults" => &sentez_dom::starters::CONFIG.restore,
            "group" if self.frames => &item.frame_label,
            _ => &item.label,
        }
    }

    fn action(&self, item: &Item, at: egui::Pos2) -> Option<TreeAction> {
        let id = self.id;
        Some(match item.id.as_str() {
            "defaults" => TreeAction::Defaults(id),
            "restore_defaults" => TreeAction::RestoreDefaults(id),
            "block_character" => TreeAction::BlockCharacter(id),
            "cut" => TreeAction::Cut,
            "copy" => TreeAction::Copy,
            "paste_into" => TreeAction::Paste { into: true },
            "duplicate" => TreeAction::Duplicate,
            "delete" => TreeAction::Delete,
            "rename" => TreeAction::StartRename(id),
            "group" => TreeAction::GroupDefault,
            "group_folder" => TreeAction::Group(names::Folder),
            "ungroup" => TreeAction::Ungroup,
            "insert_part" => TreeAction::Insert(id, item.class.clone()),
            "insert_object" => TreeAction::InsertPopup(id, at),
            "import_model" => TreeAction::ImportModel(id),
            "select_children" => TreeAction::SelectChildren(id),
            "zoom_to" => TreeAction::Focus,
            "export_obj" => TreeAction::Export("obj"),
            "export_gltf" => TreeAction::Export("gltf"),
            "save_file" => TreeAction::SaveAs,
            "ask_assistant" => TreeAction::AskAssistant(id),
            "edit_source" => TreeAction::OpenScript(id),
            _ => return None,
        })
    }

    fn entries(&self, items: &[Item]) -> Vec<MenuEntry> {
        items
            .iter()
            .filter_map(|item| {
                if item.separator {
                    Some(MenuEntry::separator())
                } else if !item.items.is_empty() {
                    Some(MenuEntry::sub(&item.label, self.entries(&item.items)))
                } else {
                    let enabled = self.state(item)?;
                    let key = if item.id.is_empty() {
                        &item.label
                    } else {
                        &item.id
                    };
                    Some(MenuEntry::item(key, self.label(item), enabled).shortcut(&item.shortcut))
                }
            })
            .collect()
    }
}

fn find<'a>(items: &'a [Item], key: &str) -> Option<&'a Item> {
    items.iter().find_map(|item| {
        if item.id == key {
            Some(item)
        } else {
            find(&item.items, key)
        }
    })
}

/// Right-click menu of an Explorer row (the row is already part of the selection).
pub fn show(row: &Response, s: &EditorSession, id: InstanceId, out: &mut Vec<TreeAction>) {
    let chosen = popup_menu(row, || Target::new(s, id).entries(&MENU.item));
    let at = row
        .ctx
        .input(|i| i.pointer.interact_pos())
        .unwrap_or_default();
    if let Some(item) = chosen.as_deref().and_then(|key| find(&MENU.item, key)) {
        out.extend(Target::new(s, id).action(item, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves<'a>(items: &'a [Item], out: &mut Vec<&'a Item>) {
        for item in items {
            if !item.items.is_empty() {
                leaves(&item.items, out);
            } else if !item.separator {
                out.push(item);
            }
        }
    }

    #[test]
    fn every_menu_entry_does_something() {
        let s = EditorSession::new();
        let target = Target::new(&s, s.dm.borrow().root());
        let mut items = Vec::new();
        leaves(&MENU.item, &mut items);
        assert!(items.len() > 15);
        for item in items {
            assert!(
                target.action(item, egui::Pos2::ZERO).is_some(),
                "{} has no behaviour",
                item.id
            );
        }
    }

    #[test]
    fn services_cannot_be_cut_but_accept_inserts() {
        let s = EditorSession::new();
        let ws = s.dm.borrow().find_service(names::Workspace).unwrap();
        let target = Target::new(&s, ws);
        let mut items = Vec::new();
        leaves(&MENU.item, &mut items);
        let state = |id: &str| target.state(items.iter().find(|i| i.id == id).unwrap());
        assert_eq!(state("cut"), Some(false));
        assert_eq!(state("insert_part"), Some(true));
        assert_eq!(state("paste_into"), None);
        assert_eq!(state("edit_source"), None);
    }
}
