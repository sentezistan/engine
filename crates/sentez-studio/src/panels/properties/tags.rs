//! Tag membership across the current selection, cached with the property rows.
use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::section_header;
use egui::{Key, TextEdit, Ui};
use sentez_types::InstanceId;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

pub(super) type Counts = BTreeMap<String, usize>;

pub(super) fn collect(s: &EditorSession, ids: &[InstanceId]) -> Counts {
    let dm = s.dm.borrow();
    let mut counts = Counts::new();
    for instance in ids.iter().filter_map(|&id| dm.instance(id)) {
        for tag in &instance.tags {
            *counts.entry(tag.clone()).or_default() += 1;
        }
    }
    counts
}

fn change(s: &mut EditorSession, tag: &str, add: bool) {
    let labels = &config::ui_text().tags;
    let label = if add {
        &labels.add_edit
    } else {
        &labels.remove_edit
    };
    let ids = s.selection.clone();
    s.edit(label, None, |dm| {
        for id in ids {
            if add {
                dm.add_tag(id, tag);
            } else {
                dm.remove_tag(id, tag);
            }
        }
    });
}

#[derive(Default)]
pub(super) struct Editor {
    open: bool,
    draft: String,
}

impl Editor {
    pub(super) fn clear_draft(&mut self) {
        self.draft.clear();
    }

    pub(super) fn show(&mut self, ui: &mut Ui, s: &mut EditorSession, tags: &Counts, needle: &str) {
        let labels = &config::ui_text().tags;
        let all = needle.is_empty() || labels.title.to_lowercase().contains(needle);
        let matches = |tag: &str| all || tag.to_lowercase().contains(needle);
        if !all && !tags.keys().any(|tag| matches(tag)) {
            return;
        }
        let open = self.open || !needle.is_empty();
        if section_header(ui, &labels.title, open) {
            self.open = !open;
        }
        if !open {
            return;
        }
        for (tag, &count) in tags {
            if matches(tag) {
                ui.push_id(tag, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tag);
                        if count < s.selection.len() && ui.small_button(&labels.add_all).clicked() {
                            change(s, tag, true);
                        }
                        if ui.small_button(&labels.remove).clicked() {
                            change(s, tag, false);
                        }
                    });
                });
            }
        }
        ui.horizontal(|ui| {
            let add = ui.add_enabled(
                self.valid(tags, s.selection.len()),
                egui::Button::new(&labels.add),
            );
            let enter = ui
                .add(
                    TextEdit::singleline(&mut self.draft)
                        .hint_text(&labels.hint)
                        .desired_width(ui.available_width()),
                )
                .lost_focus()
                && ui.input(|i| i.key_pressed(Key::Enter));
            if (enter || add.clicked()) && self.valid(tags, s.selection.len()) {
                change(s, self.draft.trim(), true);
                self.clear_draft();
            }
        });
    }

    fn valid(&self, tags: &Counts, selected: usize) -> bool {
        let tag = self.draft.trim();
        !tag.is_empty() && tags.get(tag) != Some(&selected)
    }
}
