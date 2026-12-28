use super::{root, Assets, EditorSession, L};
use crate::config;
use crate::ui::{rgb, widgets};
use egui::{vec2, Align, Layout, Rect, RichText, Ui, UiBuilder};

use crate::config::AssetTool as Tool;

fn tool(ui: &mut Ui, action: Tool, active: bool) -> egui::Response {
    let i = action as usize;
    let label = &config::ui_text().assets.tools[i];
    widgets::asset::tool(ui, &L.toolbar_icons[i], label, L.button, active)
}

fn choices(ui: &mut Ui, action: Tool, labels: &[String], value: &mut usize) {
    let button = tool(ui, action, *value != 0);
    let id = button.id.with("choices");
    if button.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    egui::popup::popup_below_widget(
        ui,
        id,
        &button,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(config::panel_metrics().asset_search_width);
            for (i, option) in labels.iter().enumerate() {
                ui.selectable_value(value, i, option);
            }
        },
    );
}

fn region(ui: &mut Ui, rect: Rect, layout: Layout) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    child.spacing_mut().item_spacing = egui::Vec2::splat(L.control_gap);
    child
}

fn bar(ui: &mut Ui, rect: Rect) -> Ui {
    ui.painter()
        .rect_filled(rect, 0.0, rgb(config::theme().colors.panel_dark));
    region(
        ui,
        rect.shrink2(vec2(L.control_gap, 0.0)),
        Layout::left_to_right(Align::Center),
    )
}

impl Assets {
    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if !self.catalog.matches(s) {
            if self.catalog.has_source() {
                self.scope.clear();
                self.back.clear();
                self.forward.clear();
                self.status.clear();
                self.query.clear();
                self.filter = 0;
                self.drawer = false;
            }
            self.refresh();
            self.catalog.start(s, ui.ctx());
            if let Some((_, id)) = self
                .imported
                .take()
                .filter(|(epoch, _)| *epoch == s.documents.epoch)
            {
                self.select(s, &id);
                self.status = sentez_types::text::get("studio_assets.asset_imported").into();
            }
        }
        if self.zoom == 0.0 {
            self.zoom = L.initial;
            self.sidebar_width = L.sidebar;
        }
        self.thumbs.poll(ui.ctx());
        let total = ui.available_rect_before_wrap();
        if total.width() <= L.button || total.height() <= L.toolbar {
            return;
        }
        ui.allocate_rect(total, egui::Sense::hover());
        let narrow = total.width() < L.narrow;
        let mut top = total;
        top.max.y = top.min.y + L.toolbar;
        self.toolbar(&mut bar(ui, top), s, narrow);
        if narrow {
            top = top.translate(vec2(0.0, L.toolbar));
            let mut tools = bar(ui, top);
            egui::ScrollArea::horizontal()
                .id_salt("asset_controls")
                .show(&mut tools, |ui| self.view_tools(ui, s, true));
        }
        if self.filter != 0 {
            top = top.translate(vec2(0.0, L.toolbar));
            let mut chips = bar(ui, top);
            let label = format!("{}  ×", L.filters[self.filter]);
            if chips.selectable_label(true, label).clicked() {
                self.filter = 0;
            }
        }
        let mut bottom = total;
        bottom.min.y = bottom.max.y - L.footer;
        if bottom.min.y <= top.max.y {
            return;
        }
        let mut footer = bar(ui, bottom);
        let list = self.catalog.inventory(&mut footer);
        if !std::sync::Arc::ptr_eq(&self.list, &list) {
            self.folders = std::sync::Arc::new(super::browser::folders(&list));
            self.list = list;
        }
        let ids = self.visible();
        let mut main = total;
        main.min.y = top.max.y;
        main.max.y = bottom.min.y;
        self.panes(ui, main, s, &ids);
        self.footer(&mut footer, &ids);
    }

    fn toolbar(&mut self, ui: &mut Ui, s: &mut EditorSession, narrow: bool) {
        let open = if narrow {
            self.narrow_nav
        } else {
            !self.sidebar_hidden
        };
        if tool(ui, Tool::Sidebar, open).clicked() {
            if narrow {
                self.narrow_nav = !open;
                self.drawer = false;
            } else {
                self.sidebar_hidden = open;
            }
        }
        let step = L.button + L.control_gap;
        let m = config::panel_metrics();
        let reserve = if narrow {
            0.0
        } else {
            let controls = [
                Tool::Filter,
                Tool::Sort,
                Tool::Grid,
                Tool::List,
                Tool::Details,
                Tool::Refresh,
            ];
            step * controls.len() as f32
                + if ui.max_rect().width() > L.narrow + L.import_width {
                    L.import_width + L.control_gap
                } else {
                    step
                }
        };
        if ui.available_width() > reserve + m.asset_search_width + step * 2.0 {
            for (action, enabled) in [
                (Tool::Back, !self.back.is_empty()),
                (Tool::Forward, !self.forward.is_empty()),
            ] {
                let clicked = ui
                    .add_enabled_ui(enabled, |ui| tool(ui, action, false))
                    .inner
                    .clicked();
                if clicked {
                    self.history(matches!(action, Tool::Forward));
                }
            }
        }
        let free = ui.available_width() - reserve;
        if free > m.asset_search_width * 2.0 {
            let (rect, _) = ui.allocate_exact_size(
                vec2(free / 2.0 - L.control_gap, L.button),
                egui::Sense::hover(),
            );
            let mut crumbs = region(ui, rect, Layout::left_to_right(Align::Center));
            self.breadcrumbs(&mut crumbs);
        }
        let width = (ui.available_width() - reserve - L.gap).max(L.button);
        let (rect, _) = ui.allocate_exact_size(vec2(width, L.button), egui::Sense::hover());
        let mut search = region(ui, rect, Layout::left_to_right(Align::Center));
        let edit = egui::TextEdit::singleline(&mut self.query)
            .hint_text(&config::ui_text().assets.tools[Tool::Search as usize])
            .margin(egui::Margin::symmetric(L.button, L.control_gap));
        let response = search.add_sized(rect.size(), edit);
        let icon = Rect::from_center_size(
            rect.left_center() + vec2(L.button / 2.0, 0.0),
            egui::Vec2::splat(L.badge),
        );
        crate::ui::icons::paint(
            search.painter(),
            icon,
            &L.toolbar_icons[Tool::Search as usize],
            rgb(config::theme().colors.text_dim),
        );
        if !self.query.is_empty()
            && widgets::search_clear(&mut search, &response, response.id.with("clear"))
        {
            self.query.clear();
        }
        if !narrow {
            self.view_tools(ui, s, false);
        }
    }

    fn view_tools(&mut self, ui: &mut Ui, s: &mut EditorSession, narrow: bool) {
        choices(ui, Tool::Filter, &L.filters, &mut self.filter);
        choices(
            ui,
            Tool::Sort,
            &config::ui_text().assets.sort,
            &mut self.sort,
        );
        if tool(ui, Tool::Grid, !self.rows).clicked() {
            self.rows = false;
        }
        if tool(ui, Tool::List, self.rows).clicked() {
            self.rows = true;
        }
        let inline = self.inline_details(ui.max_rect().width());
        let active = if inline {
            !self.details_hidden
        } else {
            self.drawer
        };
        if tool(ui, Tool::Details, active).clicked() {
            self.details_hidden = active;
            self.drawer = !active && !inline;
            self.narrow_nav = false;
        }
        let enabled = root(s).is_some() && !s.is_playing();
        let import = ui
            .add_enabled_ui(enabled, |ui| {
                if !narrow && ui.available_width() >= L.import_width + L.button + L.control_gap {
                    let label = &config::ui_text().assets.tools[Tool::Import as usize];
                    let button = egui::Button::new(
                        RichText::new(label).color(rgb(config::theme().colors.selection_text)),
                    )
                    .fill(rgb(config::theme().colors.accent))
                    .rounding(L.button / 2.0);
                    ui.add_sized([L.import_width, L.button], button)
                } else {
                    tool(ui, Tool::Import, false)
                }
            })
            .inner;
        if import
            .on_disabled_hover_text(sentez_types::text::get(
                "studio_assets.save_as_project_folder_2",
            ))
            .clicked()
        {
            self.import_file(s, ui.ctx());
        }
        if tool(ui, Tool::Refresh, false).clicked() {
            self.refresh();
            self.catalog.start(s, ui.ctx());
        }
    }

    fn footer(&mut self, ui: &mut Ui, ids: &[usize]) {
        let labels = &config::ui_text().assets;
        let count = ids.len().to_string();
        let summary =
            if !self.selected.is_empty() && ids.iter().any(|&i| self.list[i] == self.selected) {
                labels.selected.replace("{}", &count)
            } else if ids.len() == 1 {
                labels.one.clone()
            } else {
                labels.items.replace("{}", &count)
            };
        ui.weak(RichText::new(summary).size(L.small));
        if !self.rows && ui.available_width() > L.slider_width + L.button * 2.0 {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().slider_width = L.slider_width;
                ui.add(
                    egui::Slider::new(&mut self.zoom, L.min..=L.max)
                        .show_value(false)
                        .trailing_fill(true),
                );
                ui.weak(RichText::new(&labels.size).size(L.small));
                if !self.status.is_empty() {
                    ui.add(egui::Label::new(&self.status).truncate())
                        .on_hover_text(&self.status);
                }
            });
        } else if !self.status.is_empty() {
            ui.add(egui::Label::new(&self.status).truncate())
                .on_hover_text(&self.status);
        }
    }

    fn sidebar_size(&self, width: f32) -> f32 {
        if width < L.narrow || self.sidebar_hidden {
            return 0.0;
        }
        self.sidebar_width
            .min(width * config::panel_metrics().sidebar_fraction)
    }

    fn inline_details(&self, width: f32) -> bool {
        let m = config::panel_metrics();
        let remaining = width - self.sidebar_size(width);
        remaining >= L.details + m.asset_reserved_width
            && remaining * m.details_fraction >= L.details
    }

    fn panes(&mut self, ui: &mut Ui, area: Rect, s: &mut EditorSession, ids: &[usize]) {
        let side = self.sidebar_size(area.width());
        let inline = self.inline_details(area.width());
        let mut center = area;
        let c = &config::theme().colors;
        if side > 0.0 || (area.width() < L.narrow && self.narrow_nav) {
            let mut rect = area;
            if side > 0.0 {
                rect.max.x = rect.min.x + side;
                center.min.x = rect.max.x;
                let mut ratio = side / area.width();
                let id = ui.id().with("assets_split");
                widgets::column_splitter(ui, id, area, &mut ratio);
                if ratio != side / area.width() {
                    self.sidebar_width = (ratio * area.width()).clamp(L.sidebar_min, L.sidebar_max);
                }
            }
            let mut nav = region(ui, rect.shrink(L.gap), Layout::top_down(Align::Min));
            egui::ScrollArea::vertical()
                .id_salt("folders")
                .show(&mut nav, |ui| self.sidebar(ui));
            if side == 0.0 {
                return;
            }
        }
        if !self.details_hidden && (inline || self.drawer) {
            let mut rect = center;
            if inline {
                rect.min.x = area.right() - L.details;
                center.max.x = rect.min.x;
            }
            ui.painter().line_segment(
                [rect.left_top(), rect.left_bottom()],
                (config::theme().metrics.frame_line, rgb(c.divider)),
            );
            let mut inspector = region(ui, rect.shrink(L.gap), Layout::top_down(Align::Min));
            inspector.horizontal(|ui| {
                ui.strong(&config::ui_text().assets.details);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, Tool::Close, false).clicked() {
                        self.details_hidden = true;
                        self.drawer = false;
                    }
                });
            });
            inspector.separator();
            egui::ScrollArea::vertical()
                .id_salt(("details", &self.selected))
                .show(&mut inspector, |ui| self.details(ui, s));
            if !inline {
                return;
            }
        }
        let mut grid = region(ui, center.shrink(L.gap), Layout::top_down(Align::Min));
        self.browse(&mut grid, s, ids);
    }
}

#[test]
fn asset_controls_fit_the_configured_catalog() {
    let labels = &config::ui_text().assets;
    assert_eq!(labels.types.len(), L.filters.len());
    assert_eq!(labels.column.len(), 3);
    assert_eq!(labels.sort.len(), 4);
    for icon in L.toolbar_icons.iter().chain(&L.kind_icons) {
        assert!(crate::ui::icons::has(icon), "{icon}");
    }
    let panel = Assets {
        sidebar_width: L.sidebar,
        ..Default::default()
    };
    assert!(panel.inline_details(900.0));
    assert!(!panel.inline_details(420.0));
    assert_eq!(panel.sidebar_size(320.0), 0.0);
}
