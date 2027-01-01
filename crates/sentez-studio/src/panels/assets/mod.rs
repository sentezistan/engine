mod browser;
mod catalog;
mod chrome;
mod dependencies;
mod navigation;
use browser::L;
use catalog::Catalog;
pub(super) struct AssetPath(pub String);
mod files;
mod identity;
pub(crate) use identity::reference;
mod mesh;
mod relocate;
mod thumbnails;
use crate::session::EditorSession;
use files::*;
use std::{fs, io};
#[derive(Default)]
pub struct Assets {
    pending: Option<mesh::Pending>,
    assignment: Option<mesh::Assignment>,
    model_unit: usize,
    imported: Option<(u64, String)>,
    query: String,
    thumbs: thumbnails::Thumbnails,
    filter: usize,
    scope: String,
    back: Vec<String>,
    forward: Vec<String>,
    sort: usize,
    results: Option<browser::Results>,
    sidebar_width: f32,
    sidebar_hidden: bool,
    details_hidden: bool,
    drawer: bool,
    narrow_nav: bool,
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
    folders: std::sync::Arc<std::collections::BTreeMap<String, usize>>,
    confirm: bool,
}
fn asset_size(s: &EditorSession, id: &str) -> Option<u64> {
    if let Some(asset) = sentez_render::BUILTINS.iter().find(|a| a.0 == id) {
        return Some(asset.2.len() as u64);
    }
    Some(fs::metadata(path(&root(s)?, id)?).ok()?.len())
}

impl Assets {
    pub(super) fn import_file(&mut self, s: &mut EditorSession, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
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
                    &extensions(),
                )
                .pick_file(),
        ) {
            self.pending = Some(mesh::Pending::start(s.documents.epoch, dir, p, ctx.clone()));
            self.status = sentez_types::text::get("studio_assets.importing").into();
        }
    }
    fn refresh(&mut self) {
        self.thumbs = Default::default();
        self.usages.clear();
        self.catalog = Catalog::default();
        self.results = None;
        self.selected.clear();
        self.focus_rename = false;
        self.confirm = false;
    }
    fn apply(&mut self, result: io::Result<()>) {
        match result {
            Ok(()) => {
                self.status = sentez_types::text::get("studio_assets.asset_updated").into();
                self.refresh();
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    fn details(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let id = self.selected.clone();
        if id.is_empty() {
            ui.label(sentez_types::text::get("studio_assets.select_an_asset"));
            return;
        }
        if kind(&id) == 1 {
            if let Some(t) = self.thumbs.get(ui.ctx(), s, &id) {
                crate::ui::retain_texture(ui.ctx(), t);
                ui.add(egui::Image::new(t).max_width(ui.available_width()));
            }
        }
        let labels = &crate::config::ui_text().assets;
        ui.strong(id.rsplit('/').next().unwrap_or(&id));
        ui.weak(&labels.uri);
        ui.add(egui::Label::new(&id).wrap());
        if let Some(size) = self.size {
            ui.weak(sentez_types::text::fill(
                "studio_assets.bytes",
                &[
                    &id.rsplit('.').next().unwrap_or_default().to_uppercase(),
                    &size,
                ],
            ));
        }
        ui.separator();
        ui.strong(format!("{} ({})", labels.usage, self.usages.len()));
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
            if let Some(key) = reference(s, &id) {
                ui.ctx().copy_text(key);
            }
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
        if is_model(&id) && path(&dir, &id).is_some() {
            mesh::controls(ui, s, &id, &mut self.assignment, &mut self.model_unit);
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
        let Some(index) = self.catalog.dependencies() else {
            ui.spinner();
            ui.weak(sentez_types::text::get("studio_assets.indexing"));
            return;
        };
        if index.skipped > 0 {
            ui.weak(sentez_types::text::fill(
                "studio_assets.partial_index",
                &[&index.skipped],
            ));
        }
        let users = index.users(&id);
        if !users.is_empty() {
            ui.strong(sentez_types::text::get("studio_assets.model_users"));
            for model in users {
                if ui.link(model.as_str()).clicked() {
                    let next = model.clone();
                    self.select(s, &next);
                    return;
                }
            }
            ui.weak(sentez_types::text::get("studio_assets.protected_dependency"));
            return;
        }
        let response = ui
            .text_edit_singleline(&mut self.rename)
            .on_hover_text(sentez_types::text::get("studio_assets.relative_path"));
        if std::mem::take(&mut self.focus_rename) {
            response.request_focus();
            response.scroll_to_me(None);
        }
        if ui
            .button(sentez_types::text::get("studio_assets.rename"))
            .clicked()
        {
            let new = self.rename.clone();
            let result = files::rename_asset(s, &p, &id, &new);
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
            } else {
                match identity::existing(&dir, &id) {
                    Err(e) => self.status = e.to_string(),
                    Ok(key) if s.protects_asset(&id)
                        || key.as_deref().is_some_and(|k| s.protects_asset(k)) =>
                    {
                        self.status = sentez_types::text::get("studio_assets.history").into();
                    }
                    Ok(_) if self.confirm => {
                        let result = identity::Edit::begin(&dir)
                            .and_then(|mut edit| edit.delete(&id, &p));
                        self.apply(result);
                    }
                    Ok(_) => self.confirm = true,
                }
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
                catalog.start_picker(s, ui.ctx());
                ui.data_mut(|d| d.insert_temp(key, catalog.clone()));
            }
            let ids = catalog.inventory(ui);
            egui::ScrollArea::vertical()
                .max_height(crate::config::panel_metrics().asset_list_height)
                .show(ui, |ui| {
                    for id in ids.iter() {
                        if ui.button(id).clicked() {
                            selected = reference(s, id);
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
