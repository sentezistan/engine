use crate::api::registry;
use crate::budget::{Abort, Budget};
use crate::diagnostics::{Bridge, Config};
use crate::globals;
use crate::log::{LogKind, OutputLog};
use crate::report::StartReport;
use crate::scheduler::{self, Scheduled, Wake};
pub use crate::shared::RunMode;
use crate::shared::Shared;
use crate::{datatypes, physics_step, signals};
use mlua::{Function, Lua, MultiValue, Table, Value};
use sentez_dom::DataModel;
use sentez_types::{InstanceId, Variant};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

mod frame;
mod input;
mod loading;
mod module_script;
mod resources;
mod scripts;

pub(crate) use loading::compile;
pub(crate) use scripts::script_jobs;
pub use module_script::run_module;

const PRELUDE: &str = include_str!("../luau/prelude.luau");
const DEBRIS: &str = include_str!("../luau/debris.luau");

#[derive(Deserialize)]
struct ContainerRule {
    script_class: String,
    containers: Vec<String>,
}

#[derive(Deserialize)]
struct ContainerConfig {
    server: ContainerRule,
    client: ContainerRule,
}

fn container_config() -> ContainerConfig {
    toml::from_str(include_str!(
        "../../../../data/config/engine/script_containers.toml"
    ))
    .expect("script_containers.toml is valid")
}

/// How one script start ended.
pub(crate) enum JobOutcome {
    Compile(String),
    Start(String),
    Run(String),
    Ran,
}

/// A Luau VM bound to one DataModel. Single-threaded by design (Roblox scripts are too).
pub struct LuauRuntime {
    lua: Lua,
    shared: Rc<Shared>,
}

impl LuauRuntime {
    /// Mount project assets and select the host-owned storage namespace before Play.
    pub fn mount_files(&self, source: &std::path::Path, assets: std::path::PathBuf) {
        let files = crate::files::Files::mount(source, assets, self.shared.studio.get());
        self.lua.set_app_data(files);
    }

    pub fn new(dm: Rc<RefCell<DataModel>>, log: OutputLog, mode: RunMode) -> mlua::Result<Self> {
        let budget = Budget::configured().map_err(mlua::Error::runtime)?;
        Self::with_budget(dm, log, mode, budget)
    }

    pub fn with_budget(
        dm: Rc<RefCell<DataModel>>,
        log: OutputLog,
        mode: RunMode,
        budget: Budget,
    ) -> mlua::Result<Self> {
        let lua = Lua::new();
        lua.set_app_data(crate::files::Files::default());
        let diagnostics = Config::configured().map_err(mlua::Error::runtime)?;
        let shared = Shared::new(dm, log, mode, budget, diagnostics);
        shared.meter.install(&lua)?;
        datatypes::install(&lua, &shared.db)?;
        datatypes::install_physics(&lua, &shared)?;

        let native = lua.create_table()?;
        let s = shared.clone();
        native.set(
            "spawn",
            lua.create_function(move |lua, (target, args): (Value, MultiValue)| {
                let thread = match target {
                    Value::Thread(t) => t,
                    Value::Function(f) => lua.create_thread(f)?,
                    other => {
                        return Err(mlua::Error::runtime(format!(
                            "task.spawn expects a function or thread, got {}",
                            other.type_name()
                        )))
                    }
                };
                scheduler::resume(lua, &s, thread.clone(), args);
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        // `signal:Wait()` resuming its thread, which `task.cancel` may have closed meanwhile.
        native.set(
            "wake",
            lua.create_function(move |lua, (thread, args): (mlua::Thread, MultiValue)| {
                if thread.status() == mlua::ThreadStatus::Resumable {
                    scheduler::resume(lua, &s, thread, args);
                }
                Ok(())
            })?,
        )?;
        let s = shared.clone();
        native.set(
            "defer",
            lua.create_function(move |lua, (f, args): (Function, MultiValue)| {
                let thread = lua.create_thread(f)?;
                let at = s.time.get();
                s.scheduler.borrow_mut().push(Scheduled {
                    script: s.running.get(),
                    thread: thread.clone(),
                    at,
                    wake: Wake::Call(args),
                });
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        native.set(
            "delay",
            lua.create_function(move |lua, (secs, f, args): (f64, Function, MultiValue)| {
                let thread = lua.create_thread(f)?;
                let at = s.time.get() + secs.max(0.0);
                s.scheduler.borrow_mut().push(Scheduled {
                    script: s.running.get(),
                    thread: thread.clone(),
                    at,
                    wake: Wake::Call(args),
                });
                Ok(thread)
            })?,
        )?;
        let s = shared.clone();
        // Engine timers such as `Debris`, which must survive the script that asked for them.
        let unowned_delay = lua.create_function(move |lua, (secs, f): (f64, Function)| {
            s.scheduler.borrow_mut().push(Scheduled {
                script: None,
                thread: lua.create_thread(f)?,
                at: s.time.get() + secs.max(0.0),
                wake: Wake::Call(MultiValue::new()),
            });
            Ok(())
        })?;
        let s = shared.clone();
        native.set(
            "cancel",
            lua.create_function(move |_, t: mlua::Thread| {
                s.scheduler.borrow_mut().cancel(&t);
                Ok(())
            })?,
        )?;
        let s = shared.clone();
        native.set("time", lua.create_function(move |_, ()| Ok(s.time.get()))?)?;

        let meter = shared.meter.clone();
        native.set(
            "fault",
            lua.create_function(move |_, error: Value| {
                if let Value::String(text) = error {
                    meter.note_text(&text.as_bytes());
                }
                Ok(())
            })?,
        )?;

        let prelude: Table = lua.load(PRELUDE).set_name("=prelude").call(native)?;
        lua.load(DEBRIS)
            .set_name("=debris")
            .call::<()>((prelude.get::<Table>("methods")?, unowned_delay))?;
        lua.set_named_registry_value("sentez.prelude", prelude.clone())?;
        globals::install(&lua, &shared, &prelude)?;
        crate::gameplay::install(&lua, &shared)?;
        Ok(Self { lua, shared })
    }

    pub fn budget(&self) -> &Budget {
        self.shared.meter.budget()
    }
    pub fn used_memory(&self) -> usize {
        self.lua.used_memory()
    }

    pub fn time(&self) -> f64 {
        self.shared.time.get()
    }
    pub fn log(&self) -> &OutputLog {
        &self.shared.log
    }
    pub fn data_model(&self) -> &Rc<RefCell<DataModel>> {
        &self.shared.dm
    }
}

impl Drop for LuauRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}
