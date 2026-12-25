use super::*;
use crate::config;
use crate::ui::{icons, rgb, widgets};
use egui::{vec2, Align, Button, Frame, Layout, RichText, TextEdit, Ui};
use sentez_project::templates::Template;
use std::sync::LazyLock;

static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(sentez_project::templates::builtin);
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

fn project_name(path: &std::path::Path) -> String {
    let name = if path.is_dir() {
        path.file_name()
    } else {
        path.file_stem()
    };
    name.unwrap_or_default().to_string_lossy().into_owned()
}

impl Picker {
    fn refresh(&mut self) {
        let recent = history_file()
            .map(|p| folder::recent(&p))
            .unwrap_or_default();
        let list = folder::projects(ROOT.as_deref(), &recent);
        self.creating |= list.is_empty();
        self.history = Some(list);
        self.previews = Default::default();
    }

    pub(super) fn landing(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        let h = config::home();
        let mut chosen = None;
        egui::TopBottomPanel::top("studio_brand")
            .exact_height(h.header)
            .frame(
                Frame::none()
                    .fill(rgb(h.surface))
                    .inner_margin(egui::Margin::symmetric(h.padding, 0.)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (rect, _) = ui
                        .allocate_exact_size(vec2(h.mark_size, h.mark_size), egui::Sense::hover());
                    icons::paint(ui.painter(), rect, &h.mark, rgb(h.accent));
                    ui.label(
                        RichText::new(&h.brand)
                            .strong()
                            .size(h.brand_size)
                            .color(rgb(h.title_color)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().button_padding = vec2(h.gap, h.small);
                        if ui.button(&h.open_folder).clicked() {
                            chosen = rfd::FileDialog::new().pick_folder();
                        }
                        if ui.button(&h.open_file).clicked() {
                            chosen = rfd::FileDialog::new()
                                .add_filter("Place", &["snplace"])
                                .pick_file();
                        }
                    });
                });
            });
        if let Some(path) = chosen {
            self.load(s, path);
            if !self.home {
                return;
            }
        }
        egui::CentralPanel::default()
            .frame(Frame::none().fill(rgb(h.bg)).inner_margin(h.padding))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.content(ui, s));
            });
    }

    pub(super) fn content(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let h = config::home();
        if self.history.is_none() {
            self.refresh();
        }
        let save = self.mode == "file.save_as";
        ui.spacing_mut().item_spacing = vec2(h.small, h.small);
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let title = if save {
            &h.save
        } else if self.creating {
            &h.title
        } else {
            &h.projects
        };
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(title)
                    .size(h.heading)
                    .strong()
                    .color(rgb(h.title_color)),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !save && self.creating && self.history.as_ref().is_some_and(|v| !v.is_empty()) {
                    if ui.button(&h.back).clicked() {
                        self.creating = false;
                        self.error.clear();
                    }
                } else if !save && !self.creating && primary(ui, &h.new_project, true) {
                    self.creating = true;
                    self.error.clear();
                }
            });
        });
        if save || self.creating {
            if !save {
                ui.colored_label(rgb(h.muted), &h.intro);
                ui.add_space(h.gap);
                self.cards(ui);
            }
            ui.add_space(h.gap);
            self.create_form(ui, s, save);
        } else {
            self.library(ui, s);
        }
    }

    fn cards(&mut self, ui: &mut Ui) {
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
                            self.template == i,
                            false,
                        )
                        .on_hover_text(&template.description)
                        .clicked()
                        {
                            self.template = i;
                        }
                    }
                });
            }
        });
        ui.add_space(h.small);
        ui.colored_label(rgb(h.muted), &TEMPLATES[self.template].description);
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
                let dm = sentez_project::templates::instantiate(
                    sentez_reflection::embedded(),
                    &TEMPLATES[self.template],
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

    fn library(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let h = config::home();
        ui.add_space(h.small);
        ui.horizontal(|ui| {
            ui.add_sized(
                [h.search_width, h.control],
                TextEdit::singleline(&mut self.query)
                    .hint_text(&h.search)
                    .margin(vec2(h.small, h.small)),
            );
            if widgets::icon_button(ui, &h.refresh_icon, h.control, &h.refresh).clicked() {
                self.refresh();
            }
        });
        ui.add_space(h.gap);
        let query = self.query.trim().to_lowercase();
        let paths: Vec<_> = self
            .history
            .iter()
            .flatten()
            .filter_map(|path| {
                let name = project_name(path);
                name.to_lowercase().contains(&query).then_some((path, name))
            })
            .collect();
        if paths.is_empty() {
            ui.colored_label(rgb(h.muted), &h.no_results);
        }
        let (n, w) = grid(ui.available_width(), paths.len());
        self.previews.poll(ui.ctx());
        let mut chosen = None;
        ui.spacing_mut().item_spacing = vec2(h.gap, h.gap);
        for row in paths.chunks(n) {
            ui.horizontal(|ui| {
                for (path, name) in row {
                    let (tex, loading) = self.previews.project(ui.ctx(), path);
                    let kind = if path.is_dir() { &h.local } else { &h.legacy };
                    if widgets::project_card(ui, w, name, tex.as_ref(), false, loading)
                        .on_hover_text(format!("{kind}\n{}", path.display()))
                        .clicked()
                    {
                        chosen = Some(path.to_path_buf());
                    }
                }
            });
        }
        if let Some(path) = chosen {
            self.load(s, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            creating: true,
            history: Some(Vec::new()),
            ..Default::default()
        };
        let mut s = empty();
        let _ = ctx.run(Default::default(), |ctx| picker.landing(ctx, &mut s));
        assert!(s.path.is_none());
        assert!(picker.error.is_empty());
        assert!(icons::has(&config::home().mark));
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
                    picker.cards(ui);
                    picker.submit(dir.path(), &mut s, false);
                } else {
                    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("../../examples/hello-world/game.snplace");
                    picker.history = Some(vec![path.clone()]);
                    picker.previews.ready_project(path.clone());
                    picker.library(ui, &mut s);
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
}
