use super::*;

impl EditorSession {
    pub(crate) fn toggle_pause(&mut self) {
        if let Some(play) = &mut self.play {
            play.paused = !play.paused;

            if play.paused && play.runtime.mode() == sentez_luau::RunMode::Play {
                let _ = play.runtime.input(
                    sentez_types::text::get("studio_dispatch.blur"),
                    "",
                    "End",
                    0.,
                    0.,
                    0.,
                );
            }
        }
    }

    /// Default starter scripts the place lacks (older places saved before they were templated).
    pub fn missing_defaults(&self) -> Vec<&'static str> {
        let dm = self.dm.borrow();
        [false, true]
            .into_iter()
            .filter_map(|c| sentez_dom::starters::container(&dm, c))
            .flat_map(|p| sentez_dom::starters::missing(&dm, p))
            .collect()
    }

    pub fn play(&mut self) {
        self.start(RunMode::Play);
    }

    pub fn start(&mut self, mode: RunMode) {
        if self.play.is_some() {
            return;
        }
        // Before the snapshot, so the run sees it and Stop keeps it.
        self.commit_gui_text();
        self.gui_text = None;
        if self.clear_output_on_play {
            self.log.clear();
        }
        let absent = self.missing_defaults();
        let snapshot = self.dm.borrow().clone();
        let built = match &self.play_budget {
            Some(budget) => {
                LuauRuntime::with_budget(self.dm.clone(), self.log.clone(), mode, budget.clone())
            }
            None => LuauRuntime::new(self.dm.clone(), self.log.clone(), mode),
        };
        match built {
            Ok(runtime) => {
                runtime.set_studio(true);
                sentez_runtime::install_bone_pose(&runtime, None);
                for (kind, line) in runtime.defaults_lines(&absent) {
                    self.log.push(kind, line, 0.0);
                }
                let report = runtime.run_scripts();
                for (kind, line) in runtime.report_lines(&report) {
                    // Only failures are news; a clean start stays quiet, as in Studio.
                    if kind == sentez_luau::LogKind::Warning {
                        self.log.push(kind, line, 0.0);
                    }
                }
                self.play = Some(PlayState {
                    paused: false,
                    tool: self.tool,
                    insert_point: self.insert_point,
                    snapshot,
                    runtime,
                    selection: self.selection.clone(),
                    clipboard: self.clipboard.clone(),
                    tab: self.tab,
                    open_scripts: self.open_scripts.clone(),
                    documents: self.documents.clone(),
                    dirty: self.dirty,
                    history: std::mem::take(&mut self.history),
                });
                self.tool = Tool::None;
                self.documents.focus = Some(Tab::Viewport);
                self.documents.keyboard = None;
                self.discard_cut_vm();
            }
            Err(e) => {
                *self.dm.borrow_mut() = snapshot;
                self.error(sentez_types::text::fill(
                    "studio_play.could_not_start_luau",
                    &[&e],
                ));
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(PlayState {
            tool,
            insert_point,
            snapshot,
            runtime,
            selection,
            clipboard,
            tab,
            open_scripts,
            documents,
            dirty,
            history,
            ..
        }) = self.play.take()
        {
            runtime.shutdown();
            drop(runtime);
            *self.dm.borrow_mut() = snapshot;
            self.selection = selection;
            self.clipboard = clipboard;
            self.tab = tab;
            self.tool = tool;
            self.insert_point = insert_point;
            self.open_scripts = open_scripts;
            self.documents = documents;
            self.documents.focus.get_or_insert(tab);
            self.dirty = dirty;
            self.history = history;
            self.goto_line = None;
            self.last_edit = None;
            self.request_save_model = false;
            self.info(sentez_types::text::get("studio_play.play_stopped"));
        }
    }

    pub fn tick(&mut self, dt: f64) {
        self.discard_cut_vm();
        if let Some(p) = &self.play {
            if !p.paused {
                p.runtime.step(dt);
            }
        }
        self.discard_cut_vm();
    }

    /// A VM that hit its execution budget is not trusted again: Play ends and the next one builds a new VM.
    pub(super) fn discard_cut_vm(&mut self) {
        let Some(abort) = self.play.as_ref().and_then(|p| p.runtime.take_abort()) else {
            return;
        };
        self.error(abort.message);
        self.stop();
    }

    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }
}
