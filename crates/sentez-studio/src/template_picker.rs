mod home;
mod preview;
mod sidebar;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Page {
    #[default]
    Home,
    Projects,
    New,
}
use crate::{project_folder as folder, session::EditorSession};
use std::path::PathBuf;
pub fn empty() -> EditorSession {
    EditorSession::with_model(
        sentez_dom::DataModel::empty(sentez_reflection::embedded()),
        None,
    )
}
#[derive(Default)]
pub struct Picker {
    pub open: bool,
    pub home: bool,
    pub exit: bool,
    mode: String,
    confirmed: bool,
    name: String,
    page: Page,
    collapsed: bool,
    query: String,
    template: usize,
    character_package: Option<bool>,
    error: String,
    previews: preview::Previews,
    history: Option<Vec<home::Project>>,
    #[cfg(test)]
    skip_history: bool,
}
fn history_file() -> Option<PathBuf> {
    crate::dock::persist::config_dir().map(|p| {
        p.join(sentez_types::text::get(
            "studio_template_picker.recent_json",
        ))
    })
}
impl Picker {
    pub fn begin(&mut self, id: &str, s: &mut EditorSession) {
        *self = Self {
            open: true,
            mode: id.into(),
            page: if id == "file.recent" {
                Page::Projects
            } else {
                Page::New
            },
            ..Default::default()
        };
        if s.is_playing() {
            s.stop();
        }
    }
    pub fn load(&mut self, s: &mut EditorSession, path: PathBuf) {
        let file = match folder::resolve(&path) {
            Ok(v) => v,
            Err(e) => {
                self.error = format!("{}: {e}", path.display());
                return;
            }
        };
        match sentez_project::place::load(sentez_reflection::embedded(), &file) {
            Ok((dm, warnings)) => {
                let snap = s.snap;
                s.stop();
                *s = EditorSession::with_model(dm, Some(file.clone()));
                s.snap = snap;
                s.report_load(file, warnings);
                #[cfg(test)]
                let remember = !self.skip_history;
                #[cfg(not(test))]
                let remember = true;
                if let Some(f) = history_file().filter(|_| remember) {
                    if let Err(e) = folder::remember(&f, path) {
                        s.error(e.to_string());
                    }
                }
                *self = Self::default();
            }
            Err(e) => self.error = e.to_string(),
        }
    }
    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if self.home {
            self.landing(ctx, s);
        } else if self.open {
            let mut visible = true;
            egui::Window::new(sentez_types::text::get("studio_template_picker.projects"))
                .default_width(crate::config::home().form_width)
                .open(&mut visible)
                .collapsible(false)
                .vscroll(true)
                .show(ctx, |ui| self.body(ui, s));
            if !visible {
                self.open = false;
            }
        }
    }
    fn body(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        if s.dirty && !self.confirmed && self.mode != "file.save_as" {
            ui.label(sentez_types::text::get(
                "studio_template_picker.discard_unsaved_changes_when",
            ));
            if ui
                .button(sentez_types::text::get("studio_template_picker.discard"))
                .clicked()
            {
                self.confirmed = true;
            }
            if ui
                .button(crate::config::ui_text().actions.cancel.as_str())
                .clicked()
            {
                self.open = false;
            }
            return;
        }
        if self.mode == "file.exit" {
            self.exit = true;
            self.open = false;
            return;
        }
        if self.mode == "file.open" || self.mode == "file.open_folder" {
            let path = if self.mode == "file.open" {
                rfd::FileDialog::new()
                    .add_filter("Place", &["snplace"])
                    .pick_file()
            } else {
                rfd::FileDialog::new().pick_folder()
            };
            self.mode.clear();
            if let Some(p) = path {
                self.load(s, p);
            } else {
                self.open = false;
            }
            return;
        }
        if self.mode == "file.close" {
            *s = empty();
            *self = Self {
                home: true,
                ..Default::default()
            };
            return;
        }
        self.content(ui, s);
    }
}
#[test]
fn preserved_content_survives_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("preserved.snplace");
    let original = br#"{"format":"sentez-engine-place","version":1,"api_version":"test","children":[{"class":"Folder","props":{"FutureValue":{"String":"kept"}},"children":[{"class":"FutureParent","children":[{"class":"Part"}]}]}]}"#;
    std::fs::write(&source, original).unwrap();
    let mut s = empty();
    s.open(source.clone());
    assert!(!s.recovery.as_ref().unwrap().visible);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|line| line.kind == sentez_luau::LogKind::Warning));
    s.save_selection_to(source.clone());
    assert_eq!(std::fs::read(&source).unwrap(), original);
    s.save_to(source.clone()).unwrap();
    let (back, warnings) =
        sentez_project::place::load(sentez_reflection::embedded(), &source).unwrap();
    assert_eq!(warnings.len(), 2);
    let folder = back.instance(back.children(back.root())[0]).unwrap();
    assert_eq!(
        folder.preserved.props["FutureValue"],
        sentez_types::Variant::String("kept".into())
    );
    assert_eq!(folder.preserved.nodes[0].children[0].class, "Part");
    let mut dm = s.dm.borrow_mut();
    let owner = dm.children(dm.root())[0];
    dm.destroy(owner);
    drop(dm);
    assert!(s.save_to(source).is_err());
}

#[test]
fn recovery_preserves_source_and_allows_copy() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("original.snplace");
    let original = br#"{"format":"sentez-engine-place","version":1,"api_version":"test","children":[{"class":"FutureParent","children":[{"class":"Part"}]},{"class":"Folder","props":{"Parent":{"String":"invalid"}}}]}"#;
    std::fs::write(&source, original).unwrap();
    for picker in [true, false] {
        let mut s = empty();
        if picker {
            Picker::default().load(&mut s, source.clone());
        } else {
            s.open(source.clone());
        }
        let recovery = s.recovery.as_mut().unwrap();
        assert!(recovery.visible && recovery.report[0].contains("Part"));
        recovery.visible = false;
        s.dirty = true;
        s.save_to(dir.path().join(".").join("original.snplace"))
            .unwrap_err();
        assert!(s.dirty && s.recovery.as_ref().unwrap().visible);
        s.save_selection_to(source.clone());
        assert_eq!(std::fs::read(&source).unwrap(), original);
        let copy = dir.path().join("copy.snplace");
        s.save_to(copy.clone()).unwrap();
        assert_eq!(s.path.as_ref(), Some(&copy));
        assert!(!s.dirty);
        s.save_to(source.clone()).unwrap_err();
        assert_eq!(std::fs::read(&source).unwrap(), original);
        // The copy still holds the unsupported content, so it is reported again.
        s.open(copy);
        let (_, warnings) =
            sentez_project::place::load(sentez_reflection::embedded(), s.path.as_ref().unwrap())
                .unwrap();
        assert!(warnings
            .iter()
            .any(|w| w.contains("FutureParent") && w.contains("Part")));
    }
}

#[test]
fn home_has_no_place() {
    let a = crate::app::StudioApp::launch(None);
    assert!(
        a.picker.home
            && a.session.path.is_none()
            && a.session
                .dm
                .borrow()
                .find_service(sentez_types::names::Workspace)
                .is_none()
    );
}
#[test]
fn creates_each_local_place() {
    let mut s = EditorSession::new();
    for t in sentez_project::templates::builtin() {
        s.dirty = true;
        s.new_place(&t);
        assert!(!s.dirty && s.path.is_none() && s.selection.is_empty());
    }
}
#[test]
fn close_returns_to_empty_home() {
    let mut app = crate::app::StudioApp::new(None);
    app.run_action("file.close");
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        app.picker.show(ctx, &mut app.session)
    });
    assert!(app.picker.home);
    assert!(app
        .session
        .dm
        .borrow()
        .find_service(sentez_types::names::Workspace)
        .is_none());
}
#[test]
fn legacy_open_respects_unsaved_edits() {
    let mut a = crate::app::StudioApp::new(None);
    a.session.dirty = true;
    a.run_action("file.open");
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| a.picker.show(ctx, &mut a.session));
    assert!(a.picker.open && !a.picker.confirmed && a.session.dirty);
}
#[cfg(test)]
fn closes(ctx: &egui::Context, f: impl FnMut(&egui::Context)) -> bool {
    ctx.run(Default::default(), f)
        .viewport_output
        .values()
        .flat_map(|v| &v.commands)
        .any(|c| matches!(c, egui::ViewportCommand::Close))
}

#[test]
fn exit_with_unsaved_edits_asks_first_and_exits_only_when_discarded() {
    let ctx = egui::Context::default();
    let mut a = crate::app::StudioApp::new(None);
    a.run_action("file.exit");
    assert!(
        a.quit && closes(&ctx, |ctx| a.finish(ctx)),
        "a clean session exits at once"
    );
    let mut a = crate::app::StudioApp::new(None);
    a.session.dirty = true;
    a.run_action("file.exit");
    assert!(!a.quit && a.picker.open);
    assert!(!closes(&ctx, |ctx| {
        a.picker.show(ctx, &mut a.session);
        a.finish(ctx)
    }));
    assert!(a.picker.open && !a.picker.exit);
    a.picker.confirmed = true;
    assert!(closes(&ctx, |ctx| {
        a.picker.show(ctx, &mut a.session);
        a.finish(ctx)
    }));
    assert!(
        a.session.dirty,
        "the edits were not saved behind the user's back"
    );
}

#[test]
fn closing_the_window_with_unsaved_edits_is_cancelled_and_asks() {
    let mut a = crate::app::StudioApp::new(None);
    a.session.dirty = true;
    let ctx = egui::Context::default();
    let mut raw = egui::RawInput::default();
    raw.viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events = vec![egui::ViewportEvent::Close];
    let out = ctx.run(raw, |ctx| a.close_guard(ctx));
    let cancelled = out.viewport_output[&egui::ViewportId::ROOT]
        .commands
        .iter()
        .any(|c| matches!(c, egui::ViewportCommand::CancelClose));
    assert!(cancelled && a.picker.open && !a.quit);
}
