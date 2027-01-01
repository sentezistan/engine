use super::*;
use crate::ui::widgets::{popup_menu, MenuEntry};
use crate::ui::{rgb, widgets::asset::Entry};
use egui::{ScrollArea, Ui};
#[derive(serde::Deserialize)]
pub(super) struct Layout {
    pub min: f32,
    pub max: f32,
    pub initial: f32,
    pub thumbnail_queue: usize,
    pub thumbnail_cache: usize,
    pub sidebar: f32,
    pub sidebar_min: f32,
    pub sidebar_max: f32,
    pub details: f32,
    pub narrow: f32,
    pub toolbar: f32,
    pub footer: f32,
    pub button: f32,
    pub gap: f32,
    pub control_gap: f32,
    pub import_width: f32,
    pub slider_width: f32,
    pub badge: f32,
    pub font: f32,
    pub small: f32,
    pub folder_color: [u8; 3],
    pub kind_icons: [String; 4],
    pub kind_colors: [[u8; 3]; 4],
    pub toolbar_icons: [String; crate::config::AssetTool::COUNT],
    pub filters: [String; 4],
    actions: [String; 4],
}
pub(super) static L: std::sync::LazyLock<Layout> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../../../data/theme/assets.toml")).unwrap()
});
pub(super) fn folders(ids: &[String]) -> std::collections::BTreeMap<String, usize> {
    let mut paths = std::collections::BTreeMap::new();
    for id in ids {
        let Some((_, relative)) = id.split_once(sentez_types::text::get("studio_browser.text_2"))
        else {
            continue;
        };
        let start = id.len() - relative.len();
        *paths.entry(id[..start].to_owned()).or_default() += 1;
        for (offset, _) in relative.match_indices('/') {
            *paths.entry(id[..=start + offset].to_owned()).or_default() += 1;
        }
    }
    paths
}

pub(super) struct Results {
    list: std::sync::Arc<Vec<String>>,
    scope: String,
    query: String,
    sort: usize,
    filter: usize,
    ids: std::sync::Arc<Vec<usize>>,
}

impl Assets {
    pub(super) fn select(&mut self, s: &EditorSession, id: &str) {
        self.selected = id.into();
        self.rename = id
            .strip_prefix(sentez_types::asset_id::project_prefix())
            .unwrap_or(id)
            .into();
        self.confirm = false;
        self.size = asset_size(s, id);
        self.usages = uses(s, id);
    }
    pub(super) fn visible(&mut self) -> std::sync::Arc<Vec<usize>> {
        if let Some(cache) = &self.results {
            if std::sync::Arc::ptr_eq(&cache.list, &self.list)
                && cache.query == self.query
                && cache.scope == self.scope
                && cache.filter == self.filter
                && cache.sort == self.sort
            {
                return cache.ids.clone();
            }
        }
        let query = self.query.to_lowercase();
        let mut ids: Vec<_> = self
            .list
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                (id.starts_with(&self.scope)
                    && (self.filter == 0 || kind(id) == self.filter)
                    && (query.is_empty() || id.to_lowercase().contains(&query)))
                .then_some(i)
            })
            .collect();
        if self.sort != 3 {
            ids.sort_by_cached_key(|&i| {
                let id = &self.list[i];
                let name = id.rsplit('/').next().unwrap_or(id);
                (
                    if self.sort == 2 { kind(id) } else { 0 },
                    name.to_lowercase(),
                )
            });
            if self.sort == 1 {
                ids.reverse();
            }
        }
        let ids = std::sync::Arc::new(ids);
        self.results = Some(Results {
            list: self.list.clone(),
            scope: self.scope.clone(),
            query: self.query.clone(),
            filter: self.filter,
            sort: self.sort,
            ids: ids.clone(),
        });
        ids
    }

    pub(super) fn browse(&mut self, ui: &mut Ui, s: &mut EditorSession, ids: &[usize]) {
        let text = &crate::config::ui_text().assets;
        let list = self.list.clone();
        if ids.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(L.gap);
                ui.weak(&text.no_match);
                if (self.filter != 0 || !self.query.is_empty()) && ui.button(&text.clear).clicked()
                {
                    self.filter = 0;
                    self.query.clear();
                }
            });
            return;
        }
        let m = crate::config::panel_metrics();
        let gap = if self.rows { 0.0 } else { L.gap };
        ui.spacing_mut().item_spacing = egui::Vec2::splat(gap);
        if self.rows {
            let name_width = ui.available_width() / 2.0;
            let other_width = name_width / (text.column.len() - 1) as f32;
            ui.horizontal(|ui| {
                for (i, label) in text.column.iter().enumerate() {
                    let width = if i == 0 { name_width } else { other_width };
                    let button = egui::Button::new(egui::RichText::new(label).small()).frame(false);
                    if ui.add_sized([width, L.button], button).clicked() {
                        self.sort = match i {
                            0 => usize::from(self.sort == 0),
                            1 => 2,
                            _ => 3,
                        };
                    }
                }
            });
            ui.separator();
        }
        let columns = if self.rows {
            1
        } else {
            ((ui.available_width() + gap) / (self.zoom + gap))
                .floor()
                .max(1.0) as usize
        };
        let height = if self.rows {
            m.asset_row_height
        } else {
            self.zoom + m.asset_caption_height
        };
        ScrollArea::vertical()
            .id_salt((
                "assets",
                &self.scope,
                self.filter,
                self.sort,
                self.rows,
                &self.query,
            ))
            .auto_shrink([false, false])
            .show_rows(ui, height, ids.len().div_ceil(columns), |ui, rows| {
                let width = ((ui.available_width() + gap) / columns as f32 - gap).max(L.badge);
                for row in rows {
                    ui.horizontal(|ui| {
                        let start = row * columns;
                        for &i in &ids[start..(start + columns).min(ids.len())] {
                            let id = &list[i];
                            ui.push_id(id, |ui| self.card(ui, s, id, egui::vec2(width, height)));
                        }
                    });
                }
            });
    }

    fn card(&mut self, ui: &mut Ui, s: &mut EditorSession, id: &str, size: egui::Vec2) {
        let (folder, name) = id.rsplit_once('/').unwrap_or(("", id));
        let k = kind(id);
        let texture = if k == 1 {
            self.thumbs.get(ui.ctx(), s, id)
        } else {
            None
        };
        let entry = Entry {
            title: name,
            icon: &L.kind_icons[k],
            tint: rgb(L.kind_colors[k]),
            selected: self.selected == id,
            font: L.font,
            small: L.small,
            badge: L.badge,
        };
        let res = entry.tile(
            ui,
            size,
            texture,
            &crate::config::ui_text().assets.types[k],
            folder,
            self.rows,
        );
        if res.double_clicked() {
            self.details_hidden = false;
            self.drawer = true;
        }
        if res.clicked() || res.secondary_clicked() {
            self.select(s, id);
        }
        if res.drag_started() {
            res.dnd_set_drag_payload(AssetPath(id.to_owned()));
        }
        let chosen = popup_menu(&res, || {
            let editable = !s.is_playing()
                && id.starts_with(sentez_types::text::get("studio_browser.project"))
                && self.catalog.dependencies().is_some_and(|index| index.users(id).is_empty());
            L.actions
                .iter()
                .enumerate()
                .map(|(i, label)| MenuEntry::item(i.to_string(), label.clone(), i >= 2 || editable))
                .collect()
        });
        if let Some(i) = chosen.and_then(|k| k.parse::<usize>().ok()) {
            self.select(s, id);
            self.details_hidden = false;
            self.drawer = true;
            match i {
                0 => self.focus_rename = true,
                1 => self.confirm = true,
                2 => ui.ctx().copy_text(id.to_owned()),
                _ => self.find(s),
            }
        }
        res.on_hover_text(id);
    }

    pub(super) fn find(&mut self, s: &mut EditorSession) {
        self.usages = uses(s, &self.selected);
        s.selection = self.usages.iter().map(|v| v.0).collect();
        s.selection.sort_by_key(|id| id.0);
        s.selection.dedup();
        self.status = sentez_types::text::fill(
            "studio_browser.usage_count",
            &[&self.usages.len(), &s.selection.len()],
        );
    }
}
#[test]
fn nested_catalog() {
    assert_eq!(kind("project://a.WAV"), 2);
    assert_eq!(kind("project://x.obj"), 3);
    let paths = folders(&["project://a/b/c.png".into(), "project://a/icon.jpg".into()]);
    assert_eq!(paths["project://"], 2);
    assert_eq!(paths["project://a/"], 2);
    assert_eq!(paths["project://a/b/"], 1);
}
#[test]
fn render_populated_browser() {
    let mut panel = Assets::default();
    let mut session = EditorSession::new();
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    for (width, rows) in [(900., false), (900., true), (320., true), (1400., false)] {
        panel.rows = rows;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 580.),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| panel.show(ui, &mut session));
        });
        assert!(!panel.list.is_empty());
    }
}

#[test]
fn grid_and_list_share_filter_and_sort_order() {
    let mut panel = Assets {
        list: std::sync::Arc::new(vec![
            "builtin://a/one.png".into(),
            "project://music/one.wav".into(),
            "project://art/two.png".into(),
            "project://art/one.png".into(),
        ]),
        scope: "project://".into(),
        filter: 1,
        ..Default::default()
    };
    let first = panel.visible();
    assert_eq!(first.as_slice(), &[3, 2]);
    panel.rows = true;
    assert!(std::sync::Arc::ptr_eq(&first, &panel.visible()));
    panel.sort = 1;
    assert_eq!(panel.visible().as_slice(), &[2, 3]);
    panel.query = "ONE".into();
    assert_eq!(panel.visible().as_slice(), &[3]);
    panel.list = Default::default();
    assert!(panel.visible().is_empty());
}
