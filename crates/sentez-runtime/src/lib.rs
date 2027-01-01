//! `Game` = a DataModel + a Luau VM in Play mode, with no window attached.

#[cfg(feature = "egui")]
pub mod headless_gui;
#[cfg(feature = "egui")]
pub mod play;

use sentez_dom::DataModel;
use sentez_luau::{LuauRuntime, OutputLog, RunMode, StartReport};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Use one project root for script resources, collision meshes and bone poses.
pub fn mount_project(runtime: &LuauRuntime, source: Option<&Path>) {
    let assets = source.map(|path| {
        let root = sentez_project::pack::assets_beside(path);
        runtime.mount_files(path, root.clone());
        root
    });
    install_mesh_assets(runtime, assets);
}

/// Resolve rigid collision shapes and bone poses through the same local asset cache.
pub fn install_mesh_assets(runtime: &LuauRuntime, assets: Option<std::path::PathBuf>) {
    if let Some(root) = assets.clone() {
        runtime.set_mesh_source(Box::new(move |content, size, limit, index_limit| {
            sentez_render::mesh_collision_points(&root, content, size, limit, index_limit)
        }));
    }
    runtime.set_bone_pose(Box::new(move |dm, bone| {
        sentez_render::bone_world(dm, bone, assets.as_deref())
    }));
}

pub struct Game {
    pub dm: Rc<RefCell<DataModel>>,
    pub runtime: LuauRuntime,
    pub log: OutputLog,
    pub warnings: Vec<String>,
}

impl Game {
    pub fn from_json(json: &str) -> Result<Self, String> {
        Self::from_source(json, None)
    }

    pub fn from_source(json: &str, source: Option<&Path>) -> Result<Self, String> {
        let (dm, warnings) = sentez_project::place::from_json(sentez_reflection::embedded(), json)
            .map_err(|e| e.to_string())?;
        let dm = Rc::new(RefCell::new(dm));
        let log = OutputLog::default();
        let runtime =
            LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).map_err(|e| e.to_string())?;
        mount_project(&runtime, source);
        Ok(Self {
            dm,
            runtime,
            log,
            warnings,
        })
    }

    pub fn from_path(path: &Path) -> Result<Self, String> {
        Self::from_source(
            &std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
            Some(path),
        )
    }

    /// Starts all scripts and reports how many were found, started, error-free and failed.
    pub fn start(&self) -> StartReport {
        self.runtime.run_scripts()
    }

    pub fn tick(&self, dt: f64) {
        self.runtime.step(dt);
    }
}

/// What a player executable should run: the place embedded in itself, else the path in `argv[1]`.
pub fn locate_place_json() -> Result<String, String> {
    locate_game().map(|(json, _)| json)
}

pub fn locate_game() -> Result<(String, std::path::PathBuf), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(bytes) = sentez_project::pack::read_payload(&exe).map_err(|e| e.to_string())? {
        return String::from_utf8(bytes)
            .map(|j| (j, exe))
            .map_err(|e| e.to_string());
    }
    match std::env::args().nth(1) {
        Some(p) => std::fs::read_to_string(&p)
            .map(|j| (j, std::path::PathBuf::from(&p)))
            .map_err(|e| format!("{p}: {e}")),
        None => Err("no game embedded in this executable and no .snplace path given".into()),
    }
}
