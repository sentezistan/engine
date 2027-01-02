use super::{Assistant, Operation};
use crate::{config, session::EditorSession};
use egui::{ScrollArea, Ui};
impl Assistant {
    pub(super) fn review(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let t = &config::ui_text().assistant;
        let Some((snapshot, plan)) = &self.proposal else {
            return;
        };
        ui.separator();
        ui.strong(format!("{} ({})", t.review, plan.operations.len()));
        ScrollArea::vertical()
            .id_salt("proposal")
            .max_height(config::assistant().preview_height)
            .show(ui, |ui| {
                for (index, operation) in plan.operations.iter().enumerate() {
                    let (title, props) = match operation {
                        Operation::Create {
                            id,
                            class,
                            parent,
                            properties,
                        } => (format!("+ {} · {} → {}", class, id, parent), properties),
                        Operation::Set { target, properties } => {
                            let name = snapshot
                                .selection
                                .get(*target)
                                .map(|id| s.dm.borrow().full_name(*id))
                                .unwrap_or_default();
                            (format!("@{} · {}", target, name), properties)
                        }
                    };
                    egui::CollapsingHeader::new(title)
                        .id_salt(index)
                        .default_open(props.contains_key(sentez_types::names::Source))
                        .show(ui, |ui| {
                            for (key, value) in props {
                                ui.weak(key);
                                let diff = self
                                    .diffs
                                    .get(&index)
                                    .filter(|_| key == sentez_types::names::Source);
                                if let Some(patch) = diff {
                                    super::diff::show(ui, patch);
                                    continue;
                                }
                                let text = value
                                    .as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| value.to_string());
                                ui.add(
                                    egui::Label::new(egui::RichText::new(text).monospace()).wrap(),
                                );
                            }
                        });
                }
            });
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(&t.apply).clicked() {
                match snapshot.apply(s, plan) {
                    Ok(()) => {
                        close = true;
                        self.changed = true;
                        if let Some((_, message)) = self.history.turns.last_mut() {
                            message.push('\n');
                            message.push_str(&t.done);
                        }
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            close |= ui.button(&t.discard).clicked();
        });
        if close {
            self.diffs.clear();
            self.proposal = None;
            self.error = None;
        }
    }
}
