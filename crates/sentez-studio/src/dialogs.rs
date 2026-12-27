use crate::app::StudioApp;
use egui::Align2;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum DialogKind {
    SaveAs,
    SaveModel,
    About,
}

pub struct Dialog {
    kind: DialogKind,
    path: String,
}

impl Dialog {
    pub fn save_as(path: String) -> Self {
        Self {
            kind: DialogKind::SaveAs,
            path,
        }
    }
    pub fn save_model() -> Self {
        Self {
            kind: DialogKind::SaveModel,
            path: "Model.snmodel".into(),
        }
    }
    pub fn about() -> Self {
        Self {
            kind: DialogKind::About,
            path: String::new(),
        }
    }
}

impl StudioApp {
    pub fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(d) = &mut self.dialog else { return };
        let mut visible = true;
        let mut close = false;
        let mut submit: Option<(DialogKind, String)> = None;
        let title = match d.kind {
            DialogKind::SaveAs => sentez_types::text::get("studio_dialogs.save_place_as"),
            DialogKind::SaveModel => sentez_types::text::get("studio_dialogs.save_selection_as"),
            DialogKind::About => sentez_types::text::get("studio_dialogs.about_sentez_engine"),
        };
        egui::Window::new(title)
            .open(&mut visible)
            .constrain_to(ctx.screen_rect())
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                if d.kind == DialogKind::About {
                    ui.label(sentez_types::text::get(
                        "studio_dialogs.sentez_engine_studio_an",
                    ));
                    ui.label(sentez_types::text::get(
                        "studio_dialogs.no_roblox_servers_games",
                    ));
                    ui.label(sentez_types::text::get(
                        "studio_dialogs.api_dump_roblox_public",
                    ));
                } else {
                    ui.label(if d.kind == DialogKind::SaveModel {
                        sentez_types::text::get("studio_dialogs.path_of_the_snmodel")
                    } else {
                        sentez_types::text::get("studio_dialogs.path_to_a_snplace")
                    });
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut d.path)
                            .desired_width(crate::config::panel_metrics().path_width),
                    );
                    r.request_focus();
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit = Some((d.kind, d.path.clone()));
                    }
                }
                ui.horizontal(|ui| {
                    if d.kind != DialogKind::About
                        && ui.button(crate::config::ui_text().actions.ok.as_str()).clicked()
                    {
                        submit = Some((d.kind, d.path.clone()));
                    }
                    let label = if d.kind == DialogKind::About {
                        "Close"
                    } else {
                        "Cancel"
                    };
                    if ui.button(label).clicked() {
                        close = true;
                    }
                });
            });
        if let Some((kind, path)) = submit {
            let p = PathBuf::from(path.trim());
            match kind {
                DialogKind::SaveAs => {
                    let _ = self.session.save_to(p);
                }
                DialogKind::SaveModel => self.session.save_selection_to(p),
                DialogKind::About => {}
            }
            close = true;
        }
        if close || !visible {
            self.dialog = None;
        }
    }
}
