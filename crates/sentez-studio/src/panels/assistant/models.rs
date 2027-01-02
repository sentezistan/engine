//! The model list opens toward the available space, including in a floating panel.
use super::Assistant;
use crate::config;
use egui::{AboveOrBelow, Button, PopupCloseBehavior, ScrollArea, Ui};

fn placement(above: f32, below: f32, ideal: f32) -> (AboveOrBelow, f32) {
    if above >= ideal || above >= below {
        (AboveOrBelow::Above, above)
    } else {
        (AboveOrBelow::Below, below)
    }
}

impl Assistant {
    pub(super) fn model_menu(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let label = if self.provider.model.is_empty() {
            &t.choose
        } else {
            &self.provider.model
        };
        let width = ui.available_width().min(m.popup_width).max(m.tool_size);
        let button = crate::ui::widgets::assistant::picker(ui, label, width, true);
        let id = button.id.with("models");
        if button.clicked() {
            self.settings.filter.clear();
            if self.settings.models.is_empty()
                && !self.provider.base.is_empty()
                && self.settings.configured(&self.provider.base)
            {
                self.fetch_models(ui.ctx().clone());
            }
            ui.memory_mut(|mem| mem.toggle_popup(id));
        }
        let screen = ui.ctx().screen_rect().shrink(m.inset);
        let (side, space) = placement(
            button.rect.top() - screen.top(),
            screen.bottom() - button.rect.bottom(),
            m.preview_height + m.compose_height,
        );
        egui::popup::popup_above_or_below_widget(
            ui,
            id,
            &button,
            side,
            PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                ui.set_width(
                    (screen.width().min(m.model_width) - m.content_margin).max(m.tool_size),
                );
                let search = crate::ui::widgets::assistant::field(
                    ui,
                    &mut self.settings.filter,
                    &t.filter_models,
                    false,
                );
                if button.clicked() {
                    search.request_focus();
                }
                ui.separator();
                let query = self.settings.filter.trim().to_lowercase();
                let mut chosen = None;
                ScrollArea::vertical()
                    .max_height((space - m.compose_height).clamp(m.tool_size, m.preview_height))
                    .show(ui, |ui| {
                        let mut shown = false;
                        let current = (
                            self.settings.label(),
                            self.provider.model.as_str(),
                            self.settings.models.as_slice(),
                        );
                        for (provider, selected, models) in
                            std::iter::once(current).chain(self.settings.model_groups())
                        {
                            let mut heading = false;
                            let manual = (!selected.is_empty()
                                && !models.iter().any(|id| id == selected))
                            .then_some(selected);
                            let matches_provider =
                                !query.is_empty() && provider.to_lowercase().contains(&query);
                            for model in manual.into_iter().chain(models.iter().map(String::as_str))
                            {
                                if !query.is_empty()
                                    && !matches_provider
                                    && !model.to_lowercase().contains(&query)
                                {
                                    continue;
                                }
                                if !heading {
                                    ui.weak(provider);
                                    heading = true;
                                }
                                shown = true;
                                let active = provider == self.settings.label() && model == selected;
                                if ui
                                    .add_sized(
                                        [ui.available_width(), m.tool_size],
                                        Button::new(model)
                                            .selected(active)
                                            .frame(active)
                                            .truncate(),
                                    )
                                    .on_hover_text(model)
                                    .clicked()
                                {
                                    chosen = Some((provider.to_owned(), model.to_owned()));
                                }
                            }
                        }
                        if !shown && self.settings.fetch.is_none() {
                            ui.weak(&t.no_results);
                        }
                    });
                if let Some((name, model)) = chosen {
                    self.switch_model(&name, model);
                    ui.memory_mut(|mem| mem.close_popup());
                }
                ui.separator();
                if let Some(Err(error)) = &self.settings.status {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                ui.horizontal(|ui| {
                    if self.settings.fetch.is_some() {
                        ui.spinner();
                    } else if !self.provider.base.is_empty()
                        && crate::ui::widgets::icon_button(ui, "refresh", m.tool_size, &t.discover)
                            .clicked()
                    {
                        self.fetch_models(ui.ctx().clone());
                    }
                    if !self.settings.open && ui.button(&t.providers).clicked() {
                        self.settings.open = true;
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                });
            },
        );
    }
}

#[test]
fn picker_prefers_space_above_bottom_composer() {
    assert!(matches!(placement(500., 12., 300.).0, AboveOrBelow::Above));
    assert!(matches!(placement(15., 320., 300.).0, AboveOrBelow::Below));
}
