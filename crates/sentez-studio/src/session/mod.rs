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

mod autosave;
mod editing;
pub(crate) mod gui_text;
mod persistence;
mod play;
pub(crate) mod prefab;
mod selection;
mod starters;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Viewport,
    Script(InstanceId),
}

pub struct PlayState {
    pub paused: bool,
    tool: Tool,
    insert_point: Vec3,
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
    preserved: Option<Vec<(InstanceId, sentez_dom::Preserved)>>,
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
    autosave: autosave::Autosave,
    pub(crate) recovery: Option<Recovery>,
    pub dm: Rc<RefCell<DataModel>>,
    pub history: History,
    saved_assets: std::collections::BTreeSet<String>,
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
    pub clear_output_on_play: bool,
    /// Set by a clickable Output line; the script editor consumes it.
    pub goto_line: Option<(InstanceId, usize)>,
    last_edit: Option<(String, Instant)>,
    prefab_index: prefab::Index,
    gesture: Option<editing::Gesture>,
    pub(crate) gui_text: Option<gui_text::GuiText>,
    play_budget: Option<sentez_luau::Budget>,
}

impl EditorSession {
    pub(crate) fn protects_asset(&self, id: &str) -> bool {
        if self.saved_assets.contains(id) || self.history.references_asset(id) {
            return true;
        }
        let dm = self.dm.borrow();
        self.clipboard.iter().any(|&(root, _)| {
            std::iter::once(root)
                .chain(dm.descendants(root))
                .any(|obj| {
                    dm.instance(obj)
                        .is_some_and(|i| i.props.values().any(|v| v.as_str() == Some(id)))
                })
        })
    }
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
            saved_assets: if path.is_some() {
                sentez_project::pack::project_assets(&dm)
            } else {
                Default::default()
            },
            dm: Rc::new(RefCell::new(dm)),
            history: History::default(),
            selection: Vec::new(),
            explorer_matches: None,
            recovery: None,
            autosave: autosave::Autosave::default(),
            path,
            dirty: false,
            log,
            play: None,
            tool: Tool::Select,
            tab: Tab::Viewport,
            documents: Default::default(),
            open_scripts: Vec::new(),
            insert_point: Vec3::new(0.0, crate::config::editor_defaults().insert_height, 0.0),
            snap: Snap::default(),
            pivot: Pivot::parse(&config::gizmo().defaults.pivot),
            focus_request: false,
            clipboard: Vec::new(),
            request_save_model: false,
            clear_output_on_play: false,
            goto_line: None,
            last_edit: None,
            prefab_index: Default::default(),
            gesture: None,
            gui_text: None,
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

    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| sentez_types::text::get("studio_session.untitled").into());
        format!("{name}{}", if self.dirty { " *" } else { "" })
    }

    // ---- editing -----------------------------------------------------------------------

    // ---- selection ---------------------------------------------------------------------

    // ---- scripts -----------------------------------------------------------------------

    // ---- play --------------------------------------------------------------------------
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
