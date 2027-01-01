use super::ActionContext;
use crate::app::StudioApp;
use crate::config;
use crate::dialogs::Dialog;
use crate::dock;
use crate::session::Tool;

impl StudioApp {
    pub fn action_context(&self) -> ActionContext {
        let s = &self.session;
        ActionContext {
            can_undo: s.history.can_undo(),
            can_redo: s.history.can_redo(),
            playing: s.is_playing(),
            has_selection: !s.selection.is_empty(),
            has_clipboard: !s.clipboard.is_empty(),
            joints_shown: self.viewport.joint_details,
            joints_on_top: !self.viewport.depth_joints,
            grid_shown: self.viewport.grid,
            selector_shown: !self.viewport.hide_selector,
            stats_shown: self.viewport.perf.show,
            tool: s.tool,
            open_panels: config::layout()
                .iter()
                .filter(|p| dock::panel_open(&self.dock, &p.id) || self.popped.contains_key(&p.id))
                .map(|p| p.id.clone())
                .chain(self.commands.open.then(|| "command_bar".to_string()))
                .collect(),
        }
    }

    pub fn run_action(&mut self, id: &str) {
        if id.starts_with("tool.") || id.starts_with("test.") {
            self.viewport.flag = None;
        }
        let s = &mut self.session;
        if let Some(next) = Tool::from_action(id) {
            s.tool = if next == s.tool { Tool::None } else { next };
            self.viewport.cancel_transform();
            return;
        }
        match id {
            "file.import" | "file.obj" | "file.gltf" | "view.full" => {
                self.pending_action = Some(id.into())
            }
            "edit.anchor_tool" | "edit.lock_tool" => {
                s.tool = Tool::Select;
                self.viewport.flag = Some(if id == "edit.anchor_tool" {
                    sentez_types::names::Anchored
                } else {
                    sentez_types::names::Locked
                });
            }
            "model.color" | "model.material" => {
                let ids = super::model::parts(s);
                if s.is_playing() || ids.is_empty() {
                    s.error(sentez_types::text::get(
                        "studio_model.select_editable_parts_first",
                    ));
                } else if id == "model.color" {
                    self.appearance.close();
                    self.panels.properties.pick_parts(s, ids);
                } else {
                    self.appearance.open(s, ids);
                }
            }
            "edit.all" | "edit.format" | "model.weld" | "model.rope" | "model.attachment"
            | "model.align_x" | "model.align_y" | "model.align_z" => super::model::apply(s, id),
            "view.in" => self.viewport.camera.dolly(1.),
            "view.out" => self.viewport.camera.dolly(-1.),
            "search.explorer" | "search.properties" | "focus.assistant" => {
                let panel = id.split_once('.').unwrap().1;
                if !self.popped.contains_key(panel) {
                    if !dock::panel_open(&self.dock, panel) {
                        dock::toggle_panel(&mut self.dock, panel);
                    }
                    if let Some(loc) = self.dock.find_tab(&dock::DockTab::Panel(panel.to_owned())) {
                        self.dock.set_active_tab(loc);
                    }
                }
                self.panels.focus_search(panel);
            }
            "view.selector" => self.viewport.hide_selector = !self.viewport.hide_selector,
            "view.joints_on_top" => self.viewport.depth_joints = !self.viewport.depth_joints,
            "view.joints" => self.viewport.joint_details = !self.viewport.joint_details,
            "view.grid" => self.viewport.grid = !self.viewport.grid,
            cmd if cmd.starts_with("grid.") => {
                if let Ok(step) = cmd["grid.".len()..].parse::<f32>() {
                    s.snap.move_step = step;
                    s.snap.move_on = true;
                    self.viewport.grid = true;
                }
            }
            "file.as_project" => self.picker.begin("file.save_as", s),
            "file.new" | "file.open_folder" | "file.recent" | "file.close" => {
                self.picker.begin(id, s)
            }
            "file.save_as"
                if s.path
                    .as_ref()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.join("project.sentez").is_file()) =>
            {
                self.picker.begin(id, s)
            }
            "file.shortcuts" => self.bindings.open(),
            "window.command_bar" => self.commands.open = !self.commands.open,
            "file.open" => self.picker.begin(id, s),
            "file.save" => match s.path.clone() {
                Some(p) => {
                    let _ = s.save_to(p);
                }
                None => {
                    self.dialog = Some(Dialog::save_as(
                        sentez_types::text::get("studio_dispatch.mygame_snplace").into(),
                    ))
                }
            },
            "file.save_as" => {
                let current = s.path.as_ref().map(|p| p.display().to_string());
                self.dialog = Some(Dialog::save_as(current.unwrap_or_else(|| {
                    sentez_types::text::get("studio_dispatch.mygame_snplace").into()
                })));
            }
            "file.export" => self.export(),
            "file.exit" if s.dirty => self.picker.begin(id, s),
            "file.exit" => self.quit = true,
            "edit.undo" => s.undo(),
            "edit.redo" => s.redo(),
            "edit.cut" => s.cut_selection(),
            "edit.copy" => s.copy_selection(),
            "edit.paste" => s.paste(false),
            "edit.paste_into" => s.paste(true),
            "edit.group" => s.group_default(),
            "edit.group_folder" => s.group_selection(sentez_types::names::Folder),
            "edit.ungroup" => s.ungroup_selection(),
            "edit.duplicate" => s.duplicate_selection(),
            "edit.delete" => s.delete_selection(),
            "edit.anchor" => s.toggle_flag_on_selection(sentez_types::names::Anchored),
            "edit.lock" => s.toggle_flag_on_selection(sentez_types::names::Locked),
            "view.focus" => s.focus_request = true,
            "view.stats" => self.viewport.perf.show = !self.viewport.perf.show,
            "test.play" => s.play(),
            "test.run" => s.start(sentez_luau::RunMode::Server),
            "test.pause" => s.toggle_pause(),
            "test.stop" => s.stop(),
            "file.settings" => self.open_settings(),
            "file.project_settings" => self.project_settings_open = true,
            "help.about" => self.dialog = Some(Dialog::about()),
            "window.reset_layout" => {
                self.popped.clear();
                self.dock = dock::default_state()
            }
            "window.save_layout" => match dock::documents::serialize(&self.dock, s, &self.popped) {
                Some(text) => match dock::persist::save(&text) {
                    Ok(()) => {
                        self.layout_saver.remember(&self.dock, s, &self.popped);
                        s.info(sentez_types::text::get("studio_dispatch.layout_saved"));
                    }
                    Err(e) => s.error(sentez_types::text::fill(
                        "studio_dispatch.could_not_save_the_2",
                        &[&e],
                    )),
                },
                None => s.error(sentez_types::text::get(
                    "studio_dispatch.could_not_save_the",
                )),
            },
            "window.restore_layout" => match dock::documents::load(s, &mut self.popped) {
                Some(state) => self.dock = state,
                None => s.error(sentez_types::text::get("studio_dispatch.there_is_no_saved")),
            },
            other => {
                if let Some(class) = other.strip_prefix("insert.") {
                    s.insert(class);
                } else if let Some(panel) = other
                    .strip_prefix("window.")
                    .filter(|p| config::layout().iter().any(|l| l.id == *p))
                {
                    if self.popped.remove(panel).is_none() {
                        dock::toggle_panel(&mut self.dock, panel);
                    }
                } else {
                    s.error(sentez_types::text::fill(
                        "studio_dispatch.unknown_action",
                        &[&other],
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_luau::LogKind;

    #[test]
    fn view_actions_reflect_the_visibility_state() {
        let mut app = StudioApp::new(None);
        for action in [
            "view.grid",
            "view.selector",
            "view.joints",
            "view.joints_on_top",
        ] {
            let before = app.action_context().state(action).checked;
            app.run_action(action);
            assert_ne!(app.action_context().state(action).checked, before);
        }
    }
    #[test]
    fn focus_actions_reopen_panels_and_keep_them_open() {
        let mut app = StudioApp::new(None);
        for (panel, action) in [
            ("explorer", "search.explorer"),
            ("properties", "search.properties"),
            ("assistant", "focus.assistant"),
        ] {
            if dock::panel_open(&app.dock, panel) {
                dock::toggle_panel(&mut app.dock, panel);
            }
            for _ in 0..2 {
                app.run_action(action);
                assert!(dock::panel_open(&app.dock, panel));
            }
        }
    }
    #[test]
    fn toolbar_opens_assistant_and_color_uses_the_properties_picker() {
        let mut app = StudioApp::new(None);
        app.run_action(&config::ribbon().top_row.assistant.action);
        assert!(dock::panel_open(&app.dock, "assistant"));
        app.session.insert(sentez_types::names::Part);
        app.run_action("model.color");
        assert!(app.panels.properties.picking_color());
    }

    fn enabled_action_ids() -> Vec<String> {
        let mut ids: Vec<String> = config::menus()
            .leaves()
            .into_iter()
            .filter(|i| !i.disabled)
            .filter_map(|i| i.action.clone())
            .collect();
        for tab in &config::ribbon().tab {
            ids.extend(
                tab.item
                    .iter()
                    .filter(|i| !i.disabled)
                    .filter_map(|i| i.action.clone()),
            );
        }
        ids.extend(
            config::ribbon()
                .top_row
                .run_types
                .iter()
                .filter(|r| !r.disabled)
                .map(|r| r.action.clone()),
        );
        ids
    }

    #[test]
    fn every_enabled_action_in_data_is_handled() {
        for id in enabled_action_ids() {
            let mut app = StudioApp::new(None);
            app.run_action(&id);
            let unknown = app
                .session
                .log
                .lines()
                .iter()
                .any(|l| l.kind == LogKind::Error && l.text.starts_with("Unknown action"));
            assert!(!unknown, "{id} is enabled in data but has no handler");
        }
    }
}
#[test]
fn server_pause_and_player_containers() {
    let mut a = StudioApp::new(None);
    a.run_action("test.run");
    let rt = &a.session.play.as_ref().unwrap().runtime;
    rt.run_source("assert(not game:GetService('RunService'):IsClient()); assert(not game:GetService('Players').LocalPlayer)","server",None).unwrap();
    let start = rt.time();
    a.run_action("test.pause");
    a.session.tick(0.02);
    assert_eq!(a.session.play.as_ref().unwrap().runtime.time(), start);
    a.run_action("test.pause");
    a.session.tick(0.02);
    assert!(a.session.play.as_ref().unwrap().runtime.time() > start);
    a.run_action("test.stop");
    a.run_action("test.play");
    a.session
        .play
        .as_ref()
        .unwrap()
        .runtime
        .run_source(
            "local p=game:GetService('Players').LocalPlayer;assert(p.PlayerGui and p.Backpack)",
            "client",
            None,
        )
        .unwrap();
    a.run_action("test.stop");
}

#[test]
fn tools_toggle_and_play_restores_edit_tool() {
    let mut a = StudioApp::new(None);
    for action in [
        "tool.move",
        "tool.scale",
        "tool.rotate",
        "tool.transform",
        "tool.select",
    ] {
        a.run_action(action);
        assert!(a.action_context().state(action).checked);
        a.run_action(action);
        assert_eq!(a.session.tool, Tool::None);
        assert!(a.session.tool.handle_tools().is_empty());
        assert!(!a.action_context().state(action).checked);
    }
    a.run_action("tool.move");
    a.run_action("test.play");
    assert_eq!(a.session.tool, Tool::None);
    a.run_action("test.stop");
    assert_eq!(a.session.tool, Tool::Move);
}
