use super::{Page, Picker};
use crate::config;
use crate::ui::{rgb, widgets};
use egui::{vec2, Align, Frame, Layout, RichText};
use std::path::PathBuf;

impl Picker {
    pub(super) fn sidebar(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let h = config::home();
        let narrow = ctx.available_rect().width() < h.compact;
        let compact = self.collapsed || narrow;
        let width = if compact { h.rail } else { h.sidebar };
        let mut path = None;
        egui::SidePanel::left("home_sidebar")
            .resizable(false)
            .exact_width(width)
            .frame(Frame::none().fill(rgb(h.bg)).inner_margin(h.small))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(h.small, h.small);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), h.header),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add_space((h.rail - h.mark_size) / 2. - h.small);
                        widgets::logo(ui, h.mark_size);
                        if !compact {
                            ui.label(
                                RichText::new(&h.brand)
                                    .size(h.brand_size)
                                    .strong()
                                    .color(rgb(h.title_color)),
                            );
                        }
                    },
                );
                ui.add_space(h.gap);
                let item = |ui: &mut egui::Ui, icon: &str, title: &str, active, primary| {
                    widgets::sidebar_item(ui, icon, title, compact, active, primary).clicked()
                };
                if item(ui, &h.new_icon, &h.new_project, false, true) {
                    self.navigate(Page::New);
                }
                ui.add_space(h.gap);
                for (page, icon, title) in [
                    (Page::Home, &h.home_icon, &h.home),
                    (Page::Projects, &h.projects_icon, &h.projects),
                ] {
                    if item(ui, icon, title, self.page == page, false) {
                        self.navigate(page);
                    }
                }
                ui.separator();
                if item(ui, &h.folder_icon, &h.open_folder, false, false) {
                    path = rfd::FileDialog::new().pick_folder();
                }
                if item(ui, &h.file_icon, &h.open_file, false, false) {
                    path = rfd::FileDialog::new()
                        .add_filter("Place", &["snplace"])
                        .pick_file();
                }
                if !narrow && ui.available_height() >= h.nav_height {
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        let (icon, label) = if compact {
                            (&h.expand_icon, &h.expand)
                        } else {
                            (&h.collapse_icon, &h.collapse)
                        };
                        if item(ui, icon, label, false, false) {
                            self.collapsed = !self.collapsed;
                        }
                    });
                }
            });
        path
    }
}
