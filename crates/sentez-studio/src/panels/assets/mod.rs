mod browser;
mod catalog;
use catalog::Catalog;
use browser::L;
pub(super) struct AssetPath(pub String);
mod files;
mod thumbnails;
use crate::session::EditorSession;
use files::*;
use sentez_types::Variant;
use std::{fs, io};
#[derive(Default)]
pub struct Assets {
    query: String,
    thumbs: thumbnails::Thumbnails,
    filter: usize,
    scope: String,
    rows: bool,
    zoom: f32,
    focus_rename: bool,
    size: Option<u64>,
    usages: Vec<(sentez_types::InstanceId, String)>,
    selected: String,
    rename: String,
    status: String,
    catalog: Catalog,
    list: std::sync::Arc<Vec<String>>,
    confirm: bool,
}
fn asset_size(s: &EditorSession, id: &str) -> Option<u64> {
    if let Some(asset) = sentez_render::BUILTINS.iter().find(|a| a.0 == id) {
        return Some(asset.2.len() as u64);
    }
    Some(fs::metadata(path(&root(s)?, id)?).ok()?.len())
}

impl Assets {
    pub(super) fn import_file(&mut self, s: &mut EditorSession) {
        if root(s).is_none() {
            s.error(sentez_types::text::get(
                "studio_assets.save_as_project_folder_2",
            ));
            return;
        }
        if let (Some(dir), Some(p)) = (
            root(s),
            rfd::FileDialog::new()
                .add_filter(
                    sentez_types::text::get("studio_assets.assets"),
                    &["png", "jpg", "jpeg", "obj", "wav"],
                )
                .pick_file(),
        ) {
            let result = fs::read(&p).and_then(|b| {
                import(
                    &dir,
                    p.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
                    &b,
                )
            });
            if let Err(e) = &result {
                s.error(e.to_string());
            } else {
                s.info(sentez_types::text::get("studio_assets.asset_imported"));
            }
            self.apply(result);
        }
    }
    fn refresh(&mut self) {
        self.thumbs = Default::default();
        self.usages.clear();
        self.catalog = Catalog::default();
        self.list = Default::default();
        self.selected.clear();
        self.confirm = false;
    }
    fn apply(&mut self, s: &mut EditorSession, result: io::Result<()>) {
        match result {
            Ok(()) => {
                self.status = sentez_types::text::get("studio_assets.asset_updated").into();
                self.refresh();
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        if !self.catalog.matches(s) {
            self.refresh();
            self.catalog.start(s, ui.ctx());
        }
        self.thumbs.poll(ui.ctx());
        self.list = self.catalog.inventory(ui);
        if self.zoom == 0. {
            self.zoom = L.initial;
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(sentez_types::text::get("studio_assets.search_assets"))
                    .desired_width(crate::config::panel_metrics().asset_search_width),
            );
            egui::ComboBox::from_id_salt("asset_kind")
                .selected_text(&L.filters[self.filter])
                .show_ui(ui, |ui| {
                    for (i, t) in L.filters.iter().enumerate() {
                        ui.selectable_value(&mut self.filter, i, t);
                    }
                });
            ui.selectable_value(
                &mut self.rows,
                false,
                sentez_types::text::get("studio_assets.grid"),
            );
            ui.selectable_value(
                &mut self.rows,
                true,
                sentez_types::text::get("studio_assets.list"),
            );
            ui.add(
                egui::Slider::new(&mut self.zoom, L.min..=L.max)
                    .show_value(false)
                    .text(sentez_types::text::get("studio_assets.preview")),
            );
            if ui
                .button(sentez_types::text::get("studio_assets.refresh"))
                .clicked()
            {
                self.refresh();
            }
            if ui
                .add_enabled(
                    root(s).is_some() && !s.is_playing(),
                    egui::Button::new(sentez_types::text::get("studio_assets.import")),
                )
                .clicked()
            {
                self.import_file(s);
            }
        });
        if root(s).is_none() {
            ui.label(sentez_types::text::get(
                "studio_assets.save_as_project_folder",
            ));
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
        ui.separator();
        self.panes(ui, s);
    }
    fn details(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let id = self.selected.clone();
        if id.is_empty() {
            ui.label(sentez_types::text::get("studio_assets.select_an_asset"));
            return;
        }
        if browser::kind(&id) == 1 {
            if let Some(t) = self.thumbs.get(ui.ctx(), s, &id) {
                crate::ui::retain_texture(ui.ctx(), t);
                ui.add(egui::Image::new(t).max_width(ui.available_width()));
            }
        }
        ui.label(&id);
        if let Some(size) = self.size {
            ui.weak(sentez_types::text::fill(
                "studio_assets.bytes",
                &[
                    &id.rsplit('.').next().unwrap_or_default().to_uppercase(),
                    &size,
                ],
            ));
        }
        for (obj, k) in &self.usages {
            let path = s.dm.borrow().full_name(*obj);
            if ui.link(format!("{path}.{k}")).clicked() {
                s.select(*obj, false);
            }
        }
        if ui
            .button(sentez_types::text::get("studio_assets.copy_id"))
            .clicked()
        {
            ui.ctx().copy_text(id.clone());
        }
        if ui
            .button(sentez_types::text::get("studio_assets.find_uses"))
            .clicked()
        {
            self.find(s);
        }
        let Some(dir) = root(s) else {
            return;
        };
        if s.is_playing() {
            return;
        }
        if let Some((_, name, b)) = sentez_render::BUILTINS.iter().find(|x| x.0 == id) {
            if ui
                .button(sentez_types::text::get("studio_assets.copy_to_project"))
                .clicked()
            {
                self.apply(import(&dir, name, b));
            }
            return;
        }
        let Some(p) = path(&dir, &id) else {
            ui.label(sentez_types::text::get("studio_assets.file_missing"));
            return;
        };
        let response = ui.text_edit_singleline(&mut self.rename);
        if std::mem::take(&mut self.focus_rename) {
            response.request_focus();
            response.scroll_to_me(None);
        }
        if ui
            .button(sentez_types::text::get("studio_assets.rename"))
            .clicked()
        {
            let new = self.rename.clone();
            let result = fs::read(&p)
                .and_then(|b| import(p.parent().unwrap(), &new, &b))
                .and_then(|_| fs::remove_file(&p));
            if result.is_ok() {
                let target = format!("{}/{new}", id.rsplit_once('/').unwrap().0);
                let refs = uses(s, &id);
                s.edit(
                    sentez_types::text::get("studio_assets.rename_asset"),
                    None,
                    |dm| {
                        for (obj, key) in refs {
                            let _ = dm.set_property(obj, &key, Variant::Content(target.clone()));
                        }
                    },
                );
            }
            self.apply(result);
            return;
        }
        if ui
            .button(if self.confirm {
                sentez_types::text::get("studio_assets.confirm_delete")
            } else {
                sentez_types::text::get("studio_selection.delete")
            })
            .clicked()
        {
            if !uses(s, &id).is_empty() {
                self.status =
                    sentez_types::text::get("studio_assets.remove_references_before_deleting")
                        .into();
            } else if self.confirm {
                self.apply(fs::remove_file(p));
            } else {
                self.confirm = true;
            }
        }
    }
}
pub fn picker(ui: &mut egui::Ui, rect: egui::Rect, s: &EditorSession) -> Option<String> {
    let mut selected = None;
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
        let key = ui.next_auto_id();
        let menu = ui.menu_button("…", |ui| {
            let mut catalog = ui.data(|d| d.get_temp::<Catalog>(key)).unwrap_or_default();
            if !catalog.matches(s) {
                catalog.start(s, ui.ctx());
                ui.data_mut(|d| d.insert_temp(key, catalog.clone()));
            }
            let ids = catalog.inventory(ui);
            egui::ScrollArea::vertical()
                .max_height(crate::config::panel_metrics().asset_list_height)
                .show(ui, |ui| {
                    for id in ids.iter() {
                        if ui.button(id).clicked() {
                            selected = Some(id.clone());
                            ui.close_menu();
                        }
                    }
                });
        });
        if menu.inner.is_none() {
            ui.data_mut(|d| d.remove::<Catalog>(key));
        }
    });
    selected
}
