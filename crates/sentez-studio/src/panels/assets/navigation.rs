use super::{Assets, L};
use crate::config::AssetTool;
use crate::ui::{rgb, widgets::asset::Entry};
use egui::Ui;
use sentez_types::text::get;

impl Assets {
    fn change_scope(&mut self, next: String) -> String {
        self.narrow_nav = false;
        self.selected.clear();
        self.confirm = false;
        self.status.clear();
        self.drawer = false;
        std::mem::replace(&mut self.scope, next)
    }

    fn navigate(&mut self, next: String) {
        self.narrow_nav = false;
        if next != self.scope {
            let old = self.change_scope(next);
            self.back.push(old);
            self.forward.clear();
        }
    }

    pub(super) fn history(&mut self, forward: bool) {
        let stack = if forward {
            &mut self.forward
        } else {
            &mut self.back
        };
        if let Some(next) = stack.pop() {
            let old = self.change_scope(next);
            if forward {
                self.back.push(old);
            } else {
                self.forward.push(old);
            }
        }
    }

    pub(super) fn breadcrumbs(&mut self, ui: &mut Ui) {
        let labels = &crate::config::ui_text().assets;
        let home = get("studio_browser.all_assets");
        if self.scope.is_empty() {
            ui.strong(home);
            return;
        }
        if ui.link(home).clicked() {
            self.navigate(String::new());
            return;
        }
        let scope = self.scope.clone();
        let project = get("studio_browser.project");
        let (mut path, mut label) = if scope.starts_with(project) {
            (project.to_owned(), labels.local.as_str())
        } else {
            (
                get("studio_browser.builtin").to_owned(),
                labels.builtin.as_str(),
            )
        };
        for part in scope[path.len()..].split('/').filter(|s| !s.is_empty()) {
            ui.weak("›");
            if ui.link(label).clicked() {
                self.navigate(path);
                return;
            }
            path.push_str(part);
            path.push('/');
            label = part;
        }
        ui.weak("›");
        ui.add(egui::Label::new(label).truncate());
    }

    pub(super) fn sidebar(&mut self, ui: &mut Ui) {
        let text = &crate::config::ui_text().assets;
        ui.weak(egui::RichText::new(&text.library).size(L.small).strong());
        let counts = self.folders.clone();
        let mut row = |ui: &mut Ui, path: &str, label: &str, level: usize| {
            let total = if path.is_empty() {
                self.list.len()
            } else {
                counts.get(path).copied().unwrap_or_default()
            };
            let entry = Entry {
                title: label,
                icon: if path.is_empty() {
                    &L.toolbar_icons[AssetTool::Library as usize]
                } else {
                    &L.toolbar_icons[AssetTool::Folder as usize]
                },
                tint: rgb(if path.is_empty() {
                    L.kind_colors[1]
                } else {
                    L.folder_color
                }),
                selected: self.scope == path,
                font: L.font,
                small: L.small,
                badge: L.badge,
            };
            ui.horizontal(|ui| {
                ui.add_space((level as f32 * L.gap).min(ui.available_width() / 2.0));
                if entry.folder(ui, L.button, total).clicked() {
                    self.navigate(path.to_owned());
                }
            });
        };
        row(ui, "", get("studio_browser.all_assets"), 0);
        for (root, title) in [
            (get("studio_browser.project"), &text.local),
            (get("studio_browser.builtin"), &text.builtin),
        ] {
            row(ui, root, title, 0);
            for folder in counts
                .keys()
                .filter(|p| p.starts_with(root) && p.len() > root.len())
            {
                let rel = folder[root.len()..].trim_end_matches('/');
                row(
                    ui,
                    folder,
                    rel.rsplit('/').next().unwrap_or(rel),
                    rel.split('/').count(),
                );
            }
        }
    }
}

#[test]
fn changing_direction_drops_the_forward_branch() {
    let mut panel = Assets::default();
    panel.navigate("builtin://".into());
    panel.navigate("builtin://materials/".into());
    panel.history(false);
    assert_eq!(panel.scope, "builtin://");
    panel.history(true);
    assert_eq!(panel.scope, "builtin://materials/");
    panel.history(false);
    panel.navigate("project://".into());
    assert!(panel.forward.is_empty());
}
