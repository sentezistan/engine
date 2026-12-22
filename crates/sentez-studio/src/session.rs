//! Editor state that is independent of any widget: the open place, selection, undo history,
//! Play mode. Panels read and mutate this; they never touch files or the runtime directly.

use crate::config;
use crate::gizmo::{Pivot, Snap};
use sentez_dom::{DataModel, History};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::glam::Vec3;
use sentez_types::{InstanceId, Variant};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

pub use crate::gizmo::Tool;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Viewport,
    Script(InstanceId),
}

pub struct PlayState {
    pub paused: bool,
    snapshot: DataModel,
    selection: Vec<InstanceId>,
    clipboard: Vec<(InstanceId, Option<InstanceId>)>,
    tab: Tab,
    open_scripts: Vec<InstanceId>,
    documents: crate::dock::documents::Documents,
    dirty: bool,
    history: History,
    pub runtime: LuauRuntime,
}

pub(crate) struct Recovery {
    source: PathBuf,
    canonical: PathBuf,
    pub report: Vec<String>,
    pub visible: bool,
}

#[derive(Debug)]
pub enum SaveError {
    Protected,
    Playing,
    Write,
}

pub struct EditorSession {
    pub(crate) recovery: Option<Recovery>,
    pub dm: Rc<RefCell<DataModel>>,
    pub history: History,
    pub selection: Vec<InstanceId>,
    pub(crate) explorer_matches: Option<std::collections::HashSet<InstanceId>>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub log: OutputLog,
    pub play: Option<PlayState>,
    pub tool: Tool,
    pub tab: Tab,
    pub documents: crate::dock::documents::Documents,
    pub open_scripts: Vec<InstanceId>,
    /// Where new parts appear; the viewport keeps this in front of the camera.
    pub insert_point: Vec3,
    pub snap: Snap,
    pub pivot: Pivot,
    pub focus_request: bool,
    /// Detached clones made by Copy / Cut, with the parent each came from.
    pub clipboard: Vec<(InstanceId, Option<InstanceId>)>,
    pub request_save_model: bool,
    /// Set by a clickable Output line; the script editor consumes it.
    pub goto_line: Option<(InstanceId, usize)>,
    last_edit: Option<(String, Instant)>,
    play_budget: Option<sentez_luau::Budget>,
}

impl EditorSession {
    pub fn new() -> Self {
        let db = sentez_reflection::embedded();
        let template = sentez_project::templates::builtin()
            .into_iter()
            .next()
            .expect("at least one template");
        let dm = sentez_project::templates::instantiate(db, &template).expect("template is valid");
        Self::with_model(dm, None)
    }

    pub(crate) fn with_model(dm: DataModel, path: Option<PathBuf>) -> Self {
        let log = OutputLog::default();
        Self {
            dm: Rc::new(RefCell::new(dm)),
            history: History::default(),
            selection: Vec::new(),
            explorer_matches: None,
            recovery: None,
            path,
            dirty: false,
            log,
            play: None,
            tool: Tool::Select,
            tab: Tab::Viewport,
            documents: Default::default(),
            open_scripts: Vec::new(),
            insert_point: Vec3::new(0.0, 4.0, 0.0),
            snap: Snap::default(),
            pivot: Pivot::parse(&config::gizmo().defaults.pivot),
            focus_request: false,
            clipboard: Vec::new(),
            request_save_model: false,
            goto_line: None,
            last_edit: None,
            play_budget: None,
        }
    }

    pub fn info(&self, msg: impl Into<String>) {
        self.log.push(sentez_luau::LogKind::Info, msg, 0.0);
    }
    pub fn error(&self, msg: impl Into<String>) {
        self.log.push(sentez_luau::LogKind::Error, msg, 0.0);
    }

    // ---- files -------------------------------------------------------------------------

    #[cfg(test)]
    pub fn new_place(&mut self, t: &sentez_project::templates::Template) {
        match sentez_project::templates::instantiate(sentez_reflection::embedded(), t) {
            Ok(dm) => {
                self.stop();
                let snap = self.snap;
                *self = Self::with_model(dm, None);
                self.snap = snap
            }
            Err(e) => self.error(e),
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        match sentez_project::place::load(sentez_reflection::embedded(), &path) {
            Ok((dm, warnings)) => {
                self.stop();
                let log = self.log.clone();
                *self = Self::with_model(dm, Some(path.clone()));
                self.log = log;
                self.info(format!("Opened {}", path.display()));
                self.report_load(path, warnings);
            }
            Err(e) => self.error(format!("Could not open {}: {e}", path.display())),
        }
    }

    pub(crate) fn report_load(&mut self, source: PathBuf, warnings: Vec<String>) {
        if warnings.is_empty() {
            return;
        }
        self.error(config::recovery_labels().hint.as_str());
        for w in &warnings {
            self.log.push(sentez_luau::LogKind::Warning, w, 0.0);
        }
        self.recovery = Some(Recovery {
            canonical: source.canonicalize().unwrap_or_else(|_| source.clone()),
            source,
            report: warnings,
            visible: true,
        });
    }

    pub(crate) fn protects_original(&mut self, path: &std::path::Path) -> bool {
        let Some(recovery) = &mut self.recovery else {
            return false;
        };
        if path == recovery.source
            || path == recovery.canonical
            || path.canonicalize().is_ok_and(|p| p == recovery.canonical)
        {
            recovery.visible = true;
            self.error(config::recovery_labels().hint.as_str());
            return true;
        }
        false
    }

    pub fn save_to(&mut self, path: PathBuf) -> Result<(), SaveError> {
        if self.protects_original(&path) {
            return Err(SaveError::Protected);
        }
        if self.is_playing() {
            self.error("Stop Play before saving");
            return Err(SaveError::Playing);
        }
        match sentez_project::place::save(&self.dm.borrow(), &path) {
            Ok(()) => {
                self.info(format!("Saved {}", path.display()));
                if let Some(recovery) = &mut self.recovery {
                    recovery.visible = false;
                }
                self.path = Some(path);
                self.history.mark_saved();
                self.last_edit = None;
                self.dirty = false;
                self.documents.baseline.clear();
                Ok(())
            }
            Err(e) => {
                self.error(format!("Save failed: {e}"));
                Err(SaveError::Write)
            }
        }
    }

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".into());
        format!("{name}{}", if self.dirty { " *" } else { "" })
    }

    // ---- editing -----------------------------------------------------------------------

    /// Runs `f` as one undoable step. With a `merge_key`, repeated calls within 600 ms
    /// (a drag, typing in a field) collapse into a single undo entry.
    pub fn edit<R>(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        f: impl FnOnce(&mut DataModel) -> R,
    ) -> R {
        self.edit_at(label, merge_key, f, Instant::now())
    }

    fn edit_at<R>(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        f: impl FnOnce(&mut DataModel) -> R,
        now: Instant,
    ) -> R {
        if self.play.is_some() {
            return f(&mut self.dm.borrow_mut());
        }
        let (r, ops) = {
            let mut dm = self.dm.borrow_mut();
            dm.begin_recording();
            let r = f(&mut dm);
            (r, dm.end_recording())
        };
        if ops.is_empty() {
            return r;
        }
        self.dirty = true;
        let merge = match (&merge_key, &self.last_edit) {
            (Some(k), Some((lk, t))) => {
                k == lk && now.saturating_duration_since(*t).as_millis() < 600
            }
            _ => false,
        };
        if merge {
            self.history.extend_last(ops);
        } else {
            self.history.commit(label, ops);
        }
        self.last_edit = merge_key.map(|k| (k, now));
        r
    }

    pub fn set_property(&mut self, id: InstanceId, name: &str, value: Variant) {
        let key = format!("{id}.{name}");
        let result = self.edit(&format!("Set {name}"), Some(key), |dm| {
            dm.set_property(id, name, value)
        });
        match result {
            Ok(_) => self.note_ignored_property(id, name),
            Err(e) => self.error(e.to_string()),
        }
    }

    /// Properties the skinned character mesh does not render are accepted but reported once per edit.
    fn note_ignored_property(&self, id: InstanceId, name: &str) {
        let cfg = &sentez_dom::character::CONFIG;
        let notice = {
            let dm = self.dm.borrow();
            (cfg.ignored_properties.iter().any(|p| p == name)
                && sentez_dom::character::skinned_mesh(&dm, id))
            .then(|| {
                cfg.ignored_notice
                    .replace("{property}", name)
                    .replace("{name}", dm.name(id))
            })
        };
        if let Some(text) = notice {
            self.log.push(sentez_luau::LogKind::Warning, text, 0.0);
        }
    }

    pub(crate) fn commit_box(&mut self, ids: Vec<InstanceId>) {
        self.last_edit = None;
        self.history.commit_selection(
            &config::explorer().marquee.label,
            std::mem::replace(&mut self.selection, ids.clone()),
            ids,
        );
    }

    pub fn undo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        self.last_edit = None;
        let target = self.history.selection_target(false).map(<[_]>::to_vec);
        let changed = self.history.undo(&mut dm);
        if let Some(ids) = target {
            self.selection = ids;
        } else if changed {
            self.dirty = self.history.is_dirty();
        }
    }
    pub fn redo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        self.last_edit = None;
        let target = self.history.selection_target(true).map(<[_]>::to_vec);
        let changed = self.history.redo(&mut dm);
        if let Some(ids) = target {
            self.selection = ids;
        } else if changed {
            self.dirty = self.history.is_dirty();
        }
    }

    // ---- selection ---------------------------------------------------------------------

    pub fn select(&mut self, id: InstanceId, additive: bool) {
        if additive {
            if let Some(pos) = self.selection.iter().position(|s| *s == id) {
                self.selection.remove(pos);
            } else {
                self.selection.push(id);
            }
        } else {
            self.selection = vec![id];
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn primary(&self) -> Option<InstanceId> {
        self.selection.last().copied()
    }

    /// Drops selected / open-script ids whose instances were deleted.
    pub fn prune(&mut self) {
        let dm = self.dm.borrow();
        self.selection
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        self.open_scripts
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        if let Tab::Script(s) = self.tab {
            if !self.open_scripts.contains(&s) {
                self.tab = Tab::Viewport;
            }
        }
    }

    pub fn delete_selection(&mut self) {
        let ids = std::mem::take(&mut self.selection);
        self.edit("Delete", None, |dm| {
            for id in ids {
                let _ = dm.set_parent(id, None);
            }
        });
    }

    pub fn duplicate_selection(&mut self) {
        let mut ids = self.movable_selection();
        let created = self.edit("Duplicate", None, |dm| {
            ids.retain(|&id| dm.is_archivable(id));
            let Ok(out) = dm.clone_forest(&ids) else {
                return Vec::new();
            };
            for (&copy, id) in out.iter().zip(ids) {
                if dm.set_parent(copy, dm.parent(id)).is_err() {
                    for id in out {
                        dm.destroy(id);
                    }
                    return Vec::new();
                }
            }
            out
        });
        if !created.is_empty() {
            self.selection = created;
        }
    }

    // ---- scripts -----------------------------------------------------------------------

    pub fn open_script(&mut self, id: InstanceId) {
        if !self
            .dm
            .borrow()
            .is_a(id, &config::theme().metrics.document_class)
        {
            return;
        }
        if !self.open_scripts.contains(&id) {
            self.open_scripts.push(id);
        }
        self.documents.focus = Some(Tab::Script(id));
        self.tab = Tab::Script(id);
    }

    // ---- play --------------------------------------------------------------------------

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
                for (kind, line) in runtime.defaults_lines(&absent) {
                    self.log.push(kind, line, 0.0);
                }
                self.info(if mode == RunMode::Server {
                    "Run started"
                } else {
                    "Play started"
                });
                let report = runtime.run_scripts();
                for (kind, line) in runtime.report_lines(&report) {
                    self.log.push(kind, line, 0.0);
                }
                self.play = Some(PlayState {
                    paused: false,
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
                self.discard_cut_vm();
            }
            Err(e) => {
                *self.dm.borrow_mut() = snapshot;
                self.error(format!("Could not start Luau: {e}"));
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(PlayState {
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
            self.open_scripts = open_scripts;
            self.documents = documents;
            self.dirty = dirty;
            self.history = history;
            self.goto_line = None;
            self.last_edit = None;
            self.request_save_model = false;
            self.info("Play stopped");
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
    fn discard_cut_vm(&mut self) {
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

pub(crate) fn find_container(dm: &mut DataModel, name: &str) -> Option<InstanceId> {
    if let Ok(id) = dm.get_service(name) {
        return Some(id);
    }
    // Not a service (e.g. StarterPlayerScripts): search the tree.
    let root = dm.root();
    dm.descendants(root)
        .into_iter()
        .find(|i| dm.class(*i) == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("meta.snplace");
        let mut s = EditorSession::new();
        s.insert("Part");
        let id = s.primary().unwrap();
        s.save_to(path.clone()).unwrap();
        let rev = s.dm.borrow().revision();
        s.edit("tag", None, |dm| dm.add_tag(id, "one"));
        assert_ne!(rev, s.dm.borrow().revision());
        assert!(s.dirty);
        s.undo();
        assert!(!s.dm.borrow().has_tag(id, "one") && !s.dirty);
        s.redo();
        assert!(s.dm.borrow().has_tag(id, "one"));
        s.edit("attribute", None, |dm| {
            dm.set_attribute(id, "flag", Some(Variant::Bool(false)))
        });
        s.undo();
        assert!(s.dm.borrow().attribute(id, "flag").is_none());
        s.redo();
        s.edit("change", None, |dm| {
            dm.remove_tag(id, "one");
            dm.add_tag(id, "two");
            dm.set_attribute(id, "flag", Some(Variant::Bool(true)));
        });
        s.undo();
        assert!(s.dm.borrow().has_tag(id, "one"));
        assert_eq!(
            s.dm.borrow().attribute(id, "flag"),
            Some(&Variant::Bool(false))
        );
        s.redo();
        s.save_to(path.clone()).unwrap();
        let rev = s.dm.borrow().revision();
        s.edit("noop", None, |dm| {
            dm.remove_tag(id, "one");
            dm.add_tag(id, "two");
            dm.set_attribute(id, "flag", Some(Variant::Bool(true)));
        });
        assert!(!s.dirty);
        assert_eq!(rev, s.dm.borrow().revision());
        s.edit("remove", None, |dm| {
            dm.remove_tag(id, "two");
            dm.set_attribute(id, "flag", None);
        });
        s.undo();
        assert!(!s.dirty && s.dm.borrow().has_tag(id, "two"));
        assert_eq!(
            s.dm.borrow().attribute(id, "flag"),
            Some(&Variant::Bool(true))
        );
        s.redo();
        assert!(s.dirty && !s.dm.borrow().has_tag(id, "two"));
        assert!(s.dm.borrow().attribute(id, "flag").is_none());
        s.open(path);
        let dm = s.dm.borrow();
        let loaded = dm.tagged("two")[0];
        assert_eq!(dm.attribute(loaded, "flag"), Some(&Variant::Bool(true)));
    }

    #[test]
    fn save_boundary() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = EditorSession::new();
        s.insert("Part");
        let id = s.primary().unwrap();
        let start = Instant::now();
        let rename = |s: &mut EditorSession, value: &str, time| {
            s.edit_at(
                "Name",
                Some("Name".into()),
                |dm| dm.set_property(id, "Name", Variant::String(value.into())),
                time,
            )
            .unwrap();
        };
        rename(&mut s, "A", start);
        rename(&mut s, "B", start);
        s.save_to(dir.path().join("saved.snplace")).unwrap();
        assert!(!s.dirty);
        rename(&mut s, "C", start + std::time::Duration::from_millis(100));
        s.undo();
        assert_eq!(s.dm.borrow().name(id), "B");
        assert!(!s.dirty);
        s.redo();
        assert_eq!(s.dm.borrow().name(id), "C");
        assert!(s.dirty);
    }

    #[test]
    fn failed_save_keeps_dirty_and_path() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = EditorSession::new();
        let original = dir.path().join("original.snplace");
        s.save_to(original.clone()).unwrap();
        s.insert("Part");
        assert!(s.dirty);
        s.save_to(dir.path().to_owned()).unwrap_err();
        assert!(s.dirty);
        assert_eq!(s.path, Some(original));
    }

    #[test]
    fn insert_undo_and_script_source() {
        let mut s = EditorSession::new();
        let before = s.dm.borrow().len();
        s.insert("Part");
        s.insert("Script");
        assert_eq!(s.dm.borrow().len(), before + 2);
        let script = s.primary().unwrap();
        let src = s.dm.borrow().property(script, "Source");
        assert_eq!(src, Some(Variant::String("print(\"Hello world!\")".into())));
        s.set_property(script, "Source", Variant::String("print(1)".into()));
        s.undo();
        s.undo();
        s.undo();
        s.prune();
        assert!(s.dm.borrow().find_service("Workspace").is_some());
    }

    #[test]
    fn play_runs_scripts_and_stop_restores() {
        let mut s = EditorSession::new();
        s.insert("Script");
        let script = s.primary().unwrap();
        s.set_property(
            script,
            "Source",
            Variant::String("local p = Instance.new('Part'); p.Name='Spawned'; p.Parent = workspace; print('hi')".into()),
        );
        let n = s.dm.borrow().len();
        s.play();
        s.tick(0.016);
        assert!(s.dm.borrow().len() > n);
        assert!(s.log.lines().iter().any(|l| l.text == "hi"));
        s.stop();
        assert_eq!(s.dm.borrow().len(), n);
    }

    #[test]
    fn stop_returns_the_scene_and_the_editor_state_exactly() {
        let mut s = EditorSession::new();
        s.insert("Part");
        let part = s.primary().unwrap();
        s.edit("Mark", None, |dm| {
            dm.set_attribute(part, "a", Some(Variant::Int(1)));
            dm.add_tag(part, "t");
        });
        script_with(
            &mut s,
            "local p = workspace:FindFirstChildOfClass('Part')\n\
             p.Name = 'X' p.Position = Vector3.new(1, 2, 3) p:SetAttribute('a', 2) p:RemoveTag('t')\n\
             Instance.new('Part').Parent = workspace\n\
             p:Destroy()\n\
             workspace.Gravity = 5\n\
             game:GetService('Lighting').Brightness = 9",
        );
        let json = |s: &EditorSession| sentez_project::place::to_json(&s.dm.borrow()).unwrap();
        let (before, dirty, selection, undo) = (
            json(&s),
            s.dirty,
            s.selection.clone(),
            s.history.undo_label().map(str::to_owned),
        );
        s.play();
        s.tick(0.016);
        s.stop();
        assert_eq!(json(&s), before);
        assert_eq!(s.dirty, dirty);
        assert_eq!(s.selection, selection);
        assert_eq!(s.history.undo_label().map(str::to_owned), undo);
    }

    fn script_with(s: &mut EditorSession, source: &str) -> InstanceId {
        s.insert("Script");
        let script = s.primary().unwrap();
        s.set_property(script, "Source", Variant::String(source.into()));
        script
    }

    fn has_line(s: &EditorSession, needle: &str) -> bool {
        s.log.lines().iter().any(|l| l.text.contains(needle))
    }

    #[test]
    fn a_runaway_script_ends_play_and_the_next_play_is_clean() {
        let mut s = EditorSession::new();
        let script = script_with(&mut s, "_G.leak = 1 while true do end");
        let before = s.dm.borrow().len();
        s.play();
        assert!(!s.is_playing());
        assert!(has_line(&s, "Script timeout"));
        assert!(has_line(
            &s,
            "Play stopped: a script exceeded the execution time limit"
        ));
        assert_eq!(before, s.dm.borrow().len());
        s.set_property(
            script,
            "Source",
            Variant::String("print('fresh', _G.leak == nil)".into()),
        );
        s.play();
        s.tick(1. / 60.);
        assert!(s.is_playing());
        assert!(has_line(&s, "fresh true"));
        s.stop();
    }

    #[test]
    fn play_reports_started_ok_and_failed_scripts_apart() {
        let mut s = EditorSession::new();
        script_with(&mut s, "print('fine')");
        script_with(&mut s, "error('broken start')");
        script_with(&mut s, "local = = 1");
        s.play();
        let summary = s
            .log
            .lines()
            .into_iter()
            .find(|l| l.text.starts_with("Scripts:"))
            .expect("start summary")
            .text;
        assert!(summary.contains("3 found") && summary.contains("2 started"));
        assert!(summary.contains("1 ran without error") && summary.contains("2 failed"));
        assert!(has_line(&s, "Scripts with errors:"));
        assert!(has_line(&s, "broken start"));
        s.stop();
    }

    #[test]
    fn a_runaway_frame_handler_ends_play_from_tick() {
        let mut s = EditorSession::new();
        script_with(
            &mut s,
            "game:GetService('RunService').Heartbeat:Connect(function() while true do end end)",
        );
        s.play();
        assert!(s.is_playing());
        s.tick(1. / 60.);
        assert!(!s.is_playing());
        assert!(has_line(
            &s,
            "Play stopped: a script exceeded the execution time limit"
        ));
    }

    #[test]
    fn a_memory_error_swallowed_by_pcall_still_ends_play() {
        let mut s = EditorSession::new();
        let shipped = sentez_luau::Budget::configured().unwrap();
        s.play_budget = Some(sentez_luau::Budget {
            memory_limit_mib: 24,
            time_limit_ms: shipped.time_limit_ms * 120,
            ..shipped
        });
        script_with(
            &mut s,
            "pcall(function() local t = {} while true do t[#t + 1] = {1, 2, 3, 4} end end)",
        );
        s.play();
        assert!(!s.is_playing());
        assert!(has_line(
            &s,
            "Play stopped: the script VM exceeded its memory limit"
        ));
    }

    #[test]
    fn a_vm_cut_by_input_is_not_stepped_again_before_play_ends() {
        let mut s = EditorSession::new();
        script_with(
            &mut s,
            "local n = 0\n\
             game:GetService('RunService').Heartbeat:Connect(function() n += 1 print('beat', n) end)\n\
             game:GetService('UserInputService').InputBegan:Connect(function() while true do end end)",
        );
        s.play();
        s.tick(1. / 60.);
        let beats = |s: &EditorSession| {
            s.log
                .lines()
                .iter()
                .filter(|l| l.text.starts_with("beat"))
                .count()
        };
        assert_eq!(beats(&s), 1);
        let runtime = &s.play.as_ref().unwrap().runtime;
        runtime.input("Keyboard", "A", "Begin", 0., 0., 0.).unwrap();
        s.tick(1. / 60.);
        assert!(!s.is_playing());
        assert_eq!(beats(&s), 1, "the cut VM ran another frame");
    }

    #[test]
    fn texture_edit_on_the_skinned_mesh_is_reported_and_a_plain_part_is_not() {
        let mut s = EditorSession::new();
        let (a, b) = {
            let mut dm = s.dm.borrow_mut();
            sentez_dom::character::mannequin(
                &mut dm,
                sentez_types::CFrame::from_position(sentez_types::Vector3::new(0.0, 0.0, 0.0)),
            )
            .unwrap()
        };
        let mesh = {
            let dm = s.dm.borrow();
            let mut all = dm.descendants(a);
            all.extend(dm.descendants(b));
            all.extend([a, b]);
            all.into_iter()
                .find(|&i| sentez_dom::character::skinned_mesh(&dm, i))
                .unwrap()
        };
        s.set_property(
            mesh,
            "TextureID",
            Variant::Content("rbxasset://x.png".into()),
        );
        let warnings = |s: &EditorSession| {
            s.log
                .lines()
                .into_iter()
                .filter(|l| l.kind == sentez_luau::LogKind::Warning)
                .map(|l| l.text)
                .collect::<Vec<_>>()
        };
        let first = warnings(&s);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(first[0].contains("TextureID") && first[0].contains("no effect"));
        s.set_property(mesh, "Transparency", Variant::Float(0.5));
        assert_eq!(warnings(&s).len(), 1, "Transparency is rendered");
    }

    #[test]
    fn play_simulates_physics_and_stop_restores_the_scene() {
        let mut s = EditorSession::new();
        s.insert("Part");
        let part = s.primary().unwrap();
        let start = Variant::CFrame(sentez_types::CFrame::from_position(
            sentez_types::Vector3::new(0.0, 50.0, 0.0),
        ));
        s.set_property(part, "CFrame", start.clone());
        s.set_property(part, "Anchored", Variant::Bool(false));
        s.tick(1.0);
        assert_eq!(
            s.dm.borrow().property(part, "CFrame"),
            Some(start.clone()),
            "no physics in edit mode"
        );
        s.play();
        for _ in 0..30 {
            s.tick(1.0 / 60.0);
        }
        let fallen =
            s.dm.borrow()
                .property(part, "CFrame")
                .unwrap()
                .as_cframe()
                .unwrap()
                .position
                .y;
        assert!(fallen < 45.0, "part fell during play, y = {fallen}");
        s.stop();
        assert_eq!(s.dm.borrow().property(part, "CFrame"), Some(start));
    }
}

#[test]
fn gameplay_overrides_and_stop_isolation() {
    let mut s = EditorSession::new();
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let id = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    sentez_dom::starters::insert(&mut s.dm.borrow_mut(), folder).unwrap();
    assert_eq!(
        Some(id),
        sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule")
    );
    s.set_property(
        id,
        "Source",
        Variant::String("print('custom controls'); return {}".into()),
    );
    s.select(id, false);
    s.open_script(id);
    let before = s.dm.borrow().len();
    s.play();
    assert!(s.is_playing());
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("custom controls")));
    s.selection.clear();
    s.open_scripts.clear();
    assert!(!s.history.can_undo());
    s.stop();
    assert_eq!(before, s.dm.borrow().len());
    assert_eq!(s.selection, [id]);
    assert_eq!(s.open_scripts, [id]);
    assert!(s.history.can_undo());
}

#[test]
fn legacy_place_play_suggests_inserting_default_scripts() {
    let mut s = EditorSession::new();
    assert!(s.missing_defaults().is_empty());
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let module = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    s.dm.borrow_mut().destroy(module);
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
    s.play();
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("Insert Default Player Scripts")));
    s.stop();
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
}
