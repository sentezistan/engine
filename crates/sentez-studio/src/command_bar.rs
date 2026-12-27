use crate::session::EditorSession;

#[derive(Default)]
pub struct CommandBar {
    pub open: bool,
    text: String,
    history: Vec<String>,
    saved: Vec<String>,
}

impl CommandBar {
    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if !self.open {
            return;
        }
        egui::TopBottomPanel::bottom("commands")
            .resizable(true)
            .default_height(crate::config::theme().metrics.command_height)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (title, entries) in [
                        (
                            sentez_types::text::get("studio_command_bar.history"),
                            &self.history,
                        ),
                        (
                            sentez_types::text::get("studio_command_bar.saved"),
                            &self.saved,
                        ),
                    ] {
                        ui.menu_button(title, |ui| {
                            if entries.is_empty() {
                                ui.weak("Empty");
                            }
                            for cmd in entries.iter().rev() {
                                if ui.button(cmd).clicked() {
                                    self.text.clone_from(cmd);
                                    ui.close_menu()
                                }
                            }
                        });
                    }
                    let r = ui.add_sized(
                        [
                            (ui.available_width()
                                - crate::config::panel_metrics().command_reserved_width)
                                .max(crate::config::panel_metrics().command_min_width),
                            ui.available_height(),
                        ],
                        egui::TextEdit::multiline(&mut self.text)
                            .code_editor()
                            .desired_rows(1)
                            .hint_text(sentez_types::text::get("studio_command_bar.run_luau"))
                            .return_key(Some(egui::KeyboardShortcut::new(
                                egui::Modifiers::SHIFT,
                                egui::Key::Enter,
                            ))),
                    );
                    let enter = r.has_focus()
                        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                    let cmd = self.text.trim().to_owned();
                    let run = ui.button(crate::config::ui_text().actions.run.as_str());
                    if (run.clicked() || enter) && !cmd.is_empty() {
                        s.info(format!("> {cmd}"));
                        s.run_command(&cmd);
                        self.history.retain(|v| v != &cmd);
                        self.history.push(cmd.clone());
                        if self.history.len() > crate::config::panel_metrics().command_history_limit
                        {
                            self.history.remove(0);
                        }
                        self.text.clear();
                        r.request_focus()
                    }
                    if ui
                        .button(if self.saved.contains(&cmd) {
                            sentez_types::text::get("studio_command_bar.unsave")
                        } else {
                            sentez_types::text::get("studio_command_bar.save")
                        })
                        .clicked()
                        && !cmd.is_empty()
                    {
                        if self.saved.contains(&cmd) {
                            self.saved.retain(|v| v != &cmd)
                        } else {
                            self.saved.push(cmd)
                        }
                    }
                    if ui.button("×").clicked() {
                        self.open = false
                    }
                });
            });
    }
}
#[test]
fn command_is_undoable() {
    let mut s = EditorSession::new();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let rename = |s: &mut EditorSession, value: &str| {
        s.set_property(ws, "Name", sentez_types::Variant::String(value.into()));
    };
    rename(&mut s, "Before");
    s.run_command("workspace.Name = 'Edited'");
    rename(&mut s, "After");
    s.undo();
    assert_eq!(s.dm.borrow().name(ws), "Edited");
    assert!(s.history.can_undo());
    s.undo();
    assert_eq!(s.dm.borrow().name(ws), "Before");
    assert!(s.history.can_redo());
}
