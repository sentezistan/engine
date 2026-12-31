use super::*;
use crate::config;
use crate::ui::{rgb, widgets};
use egui::{vec2, Align, Button, Frame, Layout, RichText, TextEdit, Ui};
use sentez_project::templates::Template;
use std::sync::LazyLock;

static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(sentez_project::templates::visible);
static ROOT: LazyLock<Option<PathBuf>> = LazyLock::new(|| folder::library_root().ok());

fn grid(width: f32, count: usize) -> (usize, f32) {
    let h = config::home();
    let columns = (((width + h.gap) / (h.card + h.gap)) as usize).clamp(1, count.max(1));
    let columns = if columns > 2 && count == columns + 1 {
        count.div_ceil(2)
    } else {
        columns
    };
    let width = ((width + h.gap) / columns as f32 - h.gap).min(h.card_limit);
    (columns, width.max(1.))
}

fn primary(ui: &mut Ui, title: &str, enabled: bool) -> bool {
    let h = config::home();
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(title).strong().color(rgb(h.ink)))
            .min_size(vec2(h.cta, h.control))
            .rounding(h.small)
            .fill(rgb(h.accent)),
    )
    .clicked()
}

#[cfg(test)]
mod tests;

pub(super) struct Project {
    path: PathBuf,
    name: String,
    search: String,
    folder: bool,
}

impl Project {
    fn new(path: PathBuf) -> Self {
        let folder = path.is_dir();
        let name = if folder {
            path.file_name()
        } else {
            path.file_stem()
        };
        let name = name.unwrap_or_default().to_string_lossy().into_owned();
        Self {
            path,
            search: name.to_lowercase(),
            name,
            folder,
        }
    }
}

impl Picker {
    pub(super) fn navigate(&mut self, page: Page) {
        self.page = page;
        self.error.clear();
        self.query.clear();
    }

    fn refresh(&mut self) {
        let recent = history_file()
            .map(|p| folder::recent(&p))
            .unwrap_or_default();
        self.history = Some(
            folder::projects(ROOT.as_deref(), &recent)
                .into_iter()
                .map(Project::new)
                .collect(),
        );
        self.previews.refresh_projects();
    }

    pub(super) fn landing(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        let h = config::home();
        if let Some(path) = self.sidebar(ctx) {
            self.load(s, path);
            if !self.home {
                return;
            }
        }
        egui::CentralPanel::default()
            .frame(Frame::none().fill(rgb(h.bg)).inner_margin(h.padding))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(self.page)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.content(ui, s));
            });
    }

    pub(super) fn content(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let h = config::home();
        let save = self.mode == "file.save_as";
        if !save && self.history.is_none() {
            self.refresh();
        }
        ui.spacing_mut().item_spacing = vec2(h.small, h.small);
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let title = match self.page {
            _ if save => &h.save,
            Page::Home => &h.welcome,
            Page::Projects => &h.projects,
            Page::New => &h.title,
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(h.heading)
                    .strong()
                    .color(rgb(h.title_color)),
            );
            if !self.home && !save {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.page == Page::Projects {
                        if primary(ui, &h.new_project, true) {
                            self.navigate(Page::New);
                        }
                    } else if ui.button(&h.back).clicked() {
                        self.navigate(Page::Projects);
                    }
                });
            }
        });
        ui.add_space(h.gap);
        if save {
            self.create_form(ui, s, true);
            return;
        }
        match self.page {
            Page::Projects => self.library(ui, s, false),
            Page::New => {
                self.create_form(ui, s, false);
                if !self.home && !self.open {
                    return;
                }
                ui.add_space(h.gap);
                ui.colored_label(rgb(h.muted), &h.intro);
                self.cards(ui, false);
            }
            Page::Home => {
                let has_projects = self.history.as_ref().is_some_and(|list| !list.is_empty());
                let form_first = !has_projects && ui.available_width() < h.compact;
                if form_first {
                    self.create_form(ui, s, false);
                    if !self.home {
                        return;
                    }
                    ui.add_space(h.gap);
                }
                if has_projects {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&h.recent).strong().size(h.section));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button(&h.all).clicked() {
                                self.navigate(Page::Projects);
                            }
                        });
                    });
                    self.library(ui, s, true);
                    if !self.home {
                        return;
                    }
                    ui.add_space(h.section_gap);
                }
                ui.label(RichText::new(&h.templates).strong().size(h.section));
                ui.add_space(h.small);
                self.cards(ui, has_projects);
                if !has_projects && !form_first {
                    ui.add_space(h.section_gap);
                    self.create_form(ui, s, false);
                }
            }
        }
    }

    fn cards(&mut self, ui: &mut Ui, launch: bool) {
        let h = config::home();
        let (n, w) = grid(ui.available_width(), TEMPLATES.len());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(h.gap, h.gap);
            for (row, templates) in TEMPLATES.chunks(n).enumerate() {
                ui.horizontal(|ui| {
                    for (col, template) in templates.iter().enumerate() {
                        let i = row * n + col;
                        let tex = self.previews.template(ui.ctx(), template);
                        if widgets::project_card(
                            ui,
                            w,
                            &template.name,
                            tex.as_ref(),
                            !launch && self.template == i,
                            false,
                        )
                        .on_hover_text(&template.description)
                        .clicked()
                        {
                            if self.template != i {
                                self.character_package = None;
                                self.template = i;
                            }
                            if launch {
                                self.navigate(Page::New);
                            }
                        }
                    }
                });
            }
        });
        ui.add_space(h.small);
        if !launch {
            ui.colored_label(rgb(h.muted), &TEMPLATES[self.template].description);
        }
    }

    fn create_form(&mut self, ui: &mut Ui, s: &mut EditorSession, save: bool) {
        let h = config::home();
        let Some(root) = ROOT.as_ref() else {
            ui.colored_label(ui.visuals().error_fg_color, &h.no_documents);
            return;
        };
        let mut submit = false;
        Frame::none()
            .fill(rgb(h.surface))
            .rounding(h.radius)
            .inner_margin(h.inset)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if !save {
                    let default = TEMPLATES[self.template].starter_content;
                    let enabled = self.character_package.get_or_insert(default);
                    ui.checkbox(enabled, h.character_package.as_str());
                }
                ui.label(RichText::new(&h.name).strong().size(h.body));
                ui.horizontal_wrapped(|ui| {
                    let width = (ui.available_width() - h.cta - h.gap).max(h.cta);
                    let input = ui.add_sized(
                        [width, h.control],
                        TextEdit::singleline(&mut self.name)
                            .hint_text(&h.placeholder)
                            .margin(vec2(h.small, h.small)),
                    );
                    if input.changed() {
                        self.error.clear();
                    }
                    let valid = !self.name.trim().is_empty();
                    submit = primary(ui, if save { &h.save } else { &h.create }, valid)
                        || (valid
                            && input.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                });
                ui.label(
                    RichText::new(root.join(self.name.trim()).display().to_string())
                        .size(h.small_text)
                        .color(rgb(h.muted)),
                );
            });
        if !submit {
            return;
        }
        self.submit(root, s, save);
    }
    fn submit(&mut self, root: &std::path::Path, s: &mut EditorSession, save: bool) {
        let h = config::home();
        let result = std::fs::create_dir_all(root).and_then(|()| {
            if save {
                folder::create(root, &self.name, &s.dm.borrow(), s.path.as_deref())
            } else {
                let template = &TEMPLATES[self.template];
                let dm = sentez_project::templates::instantiate_with_character(
                    sentez_reflection::embedded(),
                    template,
                    self.character_package.unwrap_or(template.starter_content),
                )
                .map_err(std::io::Error::other)?;
                folder::create(root, &self.name, &dm, None)
            }
        });
        match result {
            Ok(path) => self.load(s, path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => self.error = h.taken.clone(),
            Err(e) => self.error = e.to_string(),
        }
    }

    fn library(&mut self, ui: &mut Ui, s: &mut EditorSession, recent: bool) {
        let h = config::home();
        if !recent {
            ui.horizontal(|ui| {
                let width = h
                    .search_width
                    .min(ui.available_width() - h.control - h.gap)
                    .max(1.);
                ui.add_sized(
                    [width, h.control],
                    TextEdit::singleline(&mut self.query)
                        .hint_text(&h.search)
                        .margin(vec2(h.small, h.small)),
                );
                if widgets::icon_button(ui, &h.refresh_icon, h.control, &h.refresh).clicked() {
                    self.refresh();
                }
            });
        }
        ui.add_space(h.small);
        let all = self.history.as_deref().unwrap_or_default();
        let query = self.query.trim().to_lowercase();
        let (limit, _) = grid(ui.available_width(), all.len());
        let entries: Vec<_> = all
            .iter()
            .filter(|p| recent || p.search.contains(&query))
            .take(if recent { limit } else { all.len() })
            .collect();
        if entries.is_empty() {
            ui.colored_label(
                rgb(h.muted),
                if all.is_empty() {
                    &h.empty
                } else {
                    &h.no_results
                },
            );
            return;
        }
        let (n, w) = grid(ui.available_width(), entries.len());
        self.previews.poll(ui.ctx());
        let mut chosen = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(h.gap, h.gap);
            let height = w * h.aspect + h.footer;
            for row in entries.chunks(n) {
                let rect =
                    egui::Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
                if !ui.is_rect_visible(rect) {
                    ui.allocate_space(rect.size());
                    continue;
                }
                ui.horizontal(|ui| {
                    for project in row {
                        let path = &project.path;
                        let (tex, loading) = self.previews.project(ui.ctx(), path);
                        let kind = if project.folder { &h.local } else { &h.legacy };
                        if widgets::project_card(ui, w, &project.name, tex.as_ref(), false, loading)
                            .on_hover_ui(|ui| {
                                ui.label(kind);
                                ui.label(path.display().to_string());
                            })
                            .clicked()
                        {
                            chosen = Some(path.clone());
                        }
                    }
                });
            }
        });
        if let Some(path) = chosen {
            self.load(s, path);
        }
    }
}
