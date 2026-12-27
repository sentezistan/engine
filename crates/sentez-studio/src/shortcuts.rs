use crate::actions::shortcuts::{compile, Binding};
use crate::{actions::shortcuts::parse_shortcut, config, settings::RenderSettings};
use std::collections::BTreeMap;
use std::sync::Arc;
pub type Keys = BTreeMap<String, String>;
pub(crate) fn label(ctx: &egui::Context, action: &str) -> Option<String> {
    ctx.data(|d| d.get_temp::<Arc<Keys>>(egui::Id::new("shortcut_labels")))
        .and_then(|keys| keys.get(action).cloned())
}
#[test]
fn unbound_shortcut_is_distinct_from_missing() {
    let ctx = egui::Context::default();
    ctx.data_mut(|d| {
        d.insert_temp(
            egui::Id::new("shortcut_labels"),
            Arc::new(Keys::from([("search".into(), String::new())])),
        )
    });
    assert_eq!(label(&ctx, "search"), Some(String::new()));
    assert_eq!(label(&ctx, "other"), None);
}
fn defaults() -> Keys {
    let mut m = Keys::new();
    for i in config::menus().leaves() {
        if !i.disabled {
            if let Some(id) = &i.action {
                m.insert(id.clone(), i.shortcut.clone().unwrap_or_default());
            }
        }
    }
    for e in config::extra_shortcuts() {
        m.insert(e.action.clone(), e.keys.clone());
    }
    m
}
fn validate(keys: &Keys) -> Result<(), String> {
    let mut seen = vec![];
    for (id, key) in keys {
        if key.trim().is_empty() {
            continue;
        }
        let Some(k) = parse_shortcut(key) else {
            return Err(sentez_types::text::fill(
                "studio_shortcuts.invalid_shortcut",
                &[&id],
            ));
        };
        if let Some((_, other)) = seen.iter().find(|(s, _)| *s == k) {
            return Err(sentez_types::text::fill(
                "studio_shortcuts.conflict",
                &[&other, &id],
            ));
        }
        seen.push((k, id));
    }
    Ok(())
}
pub struct Editor {
    pub keys: Arc<Keys>,
    pub compiled: Vec<Binding>,
    draft: Option<Keys>,
    search: String,
    error: String,
}
impl Editor {
    pub fn load() -> Self {
        let mut keys = defaults();
        if let Some(saved) = RenderSettings::path()
            .and_then(|p| {
                std::fs::read_to_string(
                    p.with_file_name(sentez_types::text::get("studio_shortcuts.shortcuts_json")),
                )
                .ok()
            })
            .and_then(|v| serde_json::from_str::<Keys>(&v).ok())
        {
            for (id, v) in saved {
                if let Some(k) = keys.get_mut(&id) {
                    *k = v
                }
            }
        }
        Self {
            compiled: compile(&keys),
            keys: Arc::new(keys),
            draft: None,
            search: String::new(),
            error: String::new(),
        }
    }
    pub fn is_open(&self) -> bool {
        self.draft.is_some()
    }
    pub fn cancel(&mut self) {
        self.draft = None;
    }
    pub fn open(&mut self) {
        self.draft = Some((*self.keys).clone());
        self.error.clear()
    }
    pub fn show(&mut self, ctx: &egui::Context) {
        let Some(draft) = &mut self.draft else { return };
        let mut close = false;
        let mut visible = true;
        egui::Window::new(sentez_types::text::get(
            "studio_shortcuts.keyboard_and_mouse",
        ))
        .open(&mut visible)
        .collapsible(false)
        .default_pos(
            ctx.screen_rect().center()
                - egui::Vec2::from(crate::config::theme().metrics.float_size) / 2.,
        )
        .constrain_to(ctx.screen_rect())
        .show(ctx, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(
                sentez_types::text::get("studio_shortcuts.search_actions_or_shortcuts"),
            ));
            egui::ScrollArea::vertical()
                .max_height(crate::config::panel_metrics().shortcut_list_height)
                .show(ui, |ui| {
                    for (id, k) in draft.iter_mut() {
                        if !format!("{id} {k}")
                            .to_lowercase()
                            .contains(&self.search.to_lowercase())
                        {
                            continue;
                        }
                        ui.push_id(id, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [
                                        crate::config::panel_metrics().shortcut_label_width,
                                        crate::config::panel_metrics().shortcut_row_height,
                                    ],
                                    egui::Label::new(id),
                                );
                                ui.add(egui::TextEdit::singleline(k).desired_width(
                                    crate::config::panel_metrics().shortcut_input_width,
                                ));
                                let clear = crate::config::ui_text().actions.clear.as_str();
                                if ui.button(clear).clicked() {
                                    k.clear()
                                }
                            });
                        });
                    }
                });
            ui.label(&self.error);
            ui.horizontal(|ui| {
                if ui
                    .button(sentez_types::text::get("studio_shortcuts.reset_all"))
                    .clicked()
                {
                    *draft = defaults()
                }
                if ui
                    .button(sentez_types::text::get("studio_shortcuts.apply"))
                    .clicked()
                {
                    match validate(draft).and_then(|()| save(draft).map_err(|e| e.to_string())) {
                        Ok(()) => {
                            self.compiled = compile(draft);
                            self.keys = Arc::new(draft.clone());
                            close = true
                        }
                        Err(e) => self.error = e,
                    }
                }
                if ui.button(crate::config::ui_text().actions.cancel.as_str()).clicked() {
                    close = true
                }
            });
        });
        if close || !visible {
            self.draft = None
        }
    }
}
fn save(keys: &Keys) -> std::io::Result<()> {
    let p = RenderSettings::path()
        .ok_or_else(|| {
            std::io::Error::other(sentez_types::text::get(
                "studio_shortcuts.no_configuration_directory",
            ))
        })?
        .with_file_name(sentez_types::text::get("studio_shortcuts.shortcuts_json"));
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?
    }
    std::fs::write(p, serde_json::to_vec_pretty(keys)?)
}
#[test]
fn detect_duplicate_and_unbind() {
    let mut k = Keys::from([("a".into(), "Ctrl+S".into()), ("b".into(), "Cmd+S".into())]);
    assert!(validate(&k).is_err());
    k.get_mut("b").unwrap().clear();
    assert!(validate(&k).is_ok());
    assert!(validate(&defaults()).is_ok());
}
