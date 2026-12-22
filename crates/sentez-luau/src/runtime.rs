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

const PRELUDE: &str = include_str!("luau/prelude.luau");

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
    toml::from_str(include_str!("../../../data/config/script_containers.toml"))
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
        native.set(
            "defer",
            lua.create_function(move |lua, (f, args): (Function, MultiValue)| {
                let thread = lua.create_thread(f)?;
                let at = s.time.get();
                s.scheduler.borrow_mut().push(Scheduled {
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
                    thread: thread.clone(),
                    at,
                    wake: Wake::Call(args),
                });
                Ok(thread)
            })?,
        )?;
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
        lua.set_named_registry_value("sentez.prelude", prelude.clone())?;
        globals::install(&lua, &shared, &prelude)?;
        crate::gameplay::install(&lua, &shared, &prelude)?;
        Ok(Self { lua, shared })
    }

    pub fn mode(&self) -> RunMode {
        self.shared.mode.get()
    }
    pub fn set_mode(&self, mode: RunMode) {
        self.shared.mode.set(mode);
    }
    pub fn input(
        &self,
        kind: &str,
        name: &str,
        phase: &str,
        x: f32,
        y: f32,
        z: f32,
    ) -> mlua::Result<()> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("input")?
                .call((kind, name, phase, x, y, z))
        });
        if let Err(e) = &result {
            self.shared
                .report_bridge(Bridge::Input, &[kind, name, phase].join(" "), e);
        }
        result
    }
    pub fn cursor(&self) -> mlua::Result<(bool, String)> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("cursor")?
                .call(())
        });
        if let Err(e) = &result {
            self.shared.report_bridge(Bridge::Cursor, "", e);
        }
        result
    }
    pub fn viewport(&self, w: f32, h: f32, dx: f32, dy: f32, wheel: f32) -> mlua::Result<()> {
        let result = self.entered_result(|| {
            self.lua
                .named_registry_value::<Table>("gameplay")?
                .get::<Function>("view")?
                .call((w, h, dx, dy, wheel))
        });
        if let Err(e) = &result {
            let size = [w, h, dx, dy, wheel].map(|v| v.to_string()).join(" ");
            self.shared.report_bridge(Bridge::Viewport, &size, e);
        }
        result
    }

    /// Why the VM was cut short since the last call, if it was. The host discards a cut VM.
    pub fn take_abort(&self) -> Option<Abort> {
        self.shared.meter.take_abort()
    }
    pub fn budget(&self) -> &Budget {
        self.shared.meter.budget()
    }
    pub fn used_memory(&self) -> usize {
        self.lua.used_memory()
    }

    fn entered<T>(&self, f: impl FnOnce() -> T) -> T {
        let _entry = self.shared.meter.enter();
        f()
    }
    fn entered_result<T>(&self, f: impl FnOnce() -> mlua::Result<T>) -> mlua::Result<T> {
        let result = self.entered(f);
        if let Err(e) = &result {
            self.shared.meter.note(e);
        }
        result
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

    /// Compiles `source` and runs it as a coroutine (so `task.wait` works at top level).
    /// `script` becomes the chunk's `script` global. A runtime error is logged and still returns `Ok`.
    pub fn run_source(
        &self,
        source: &str,
        chunk_name: &str,
        script: Option<InstanceId>,
    ) -> Result<(), String> {
        match self.run_job(source, chunk_name, script) {
            JobOutcome::Compile(message) | JobOutcome::Start(message) => Err(message),
            JobOutcome::Ran | JobOutcome::Run(_) => Ok(()),
        }
    }

    pub(crate) fn run_job(
        &self,
        source: &str,
        chunk_name: &str,
        script: Option<InstanceId>,
    ) -> JobOutcome {
        self.entered(|| {
            let func = match compile(&self.lua, &self.shared, source, chunk_name, script) {
                Ok(func) => func,
                Err(e) => {
                    let message = crate::error_text::roblox_message(&e);
                    self.shared.log(LogKind::Error, message.clone());
                    return JobOutcome::Compile(message);
                }
            };
            let thread = match self.lua.create_thread(func) {
                Ok(thread) => thread,
                Err(e) => {
                    self.shared.log_error(&e);
                    return JobOutcome::Start(crate::error_text::roblox_message(&e));
                }
            };
            let outcome = match scheduler::resume_checked(&self.lua, &self.shared, thread, ()) {
                Ok(()) => JobOutcome::Ran,
                Err(message) => JobOutcome::Run(message),
            };
            self.pump();
            outcome
        })
    }

    /// Starts every enabled Script / LocalScript according to `data/config/script_containers.toml`.
    /// Returns separate counts of found, started, error-free and failed scripts.
    pub fn run_scripts(&self) -> StartReport {
        let cfg = container_config();
        let jobs: Vec<(InstanceId, String, String)> = {
            let dm = self.shared.dm.borrow();
            dm.descendants(dm.root())
                .into_iter()
                .filter_map(|id| {
                    let class = dm.class(id)?;
                    let rule = if class == cfg.server.script_class {
                        &cfg.server
                    } else if self.mode() != RunMode::Server && class == cfg.client.script_class {
                        &cfg.client
                    } else {
                        return None;
                    };
                    if dm
                        .property(id, sentez_types::names::Disabled)
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        return None;
                    }
                    let mut cur = dm.parent(id);
                    let mut inside = false;
                    while let Some(p) = cur {
                        if dm
                            .class(p)
                            .is_some_and(|c| rule.containers.iter().any(|r| r == c))
                        {
                            inside = true;
                            break;
                        }
                        cur = dm.parent(p);
                    }
                    if !inside {
                        return None;
                    }
                    let src = dm
                        .property(id, sentez_types::names::Source)
                        .and_then(|v| v.as_str().map(str::to_owned))
                        .unwrap_or_default();
                    Some((id, dm.full_name(id), src))
                })
                .collect()
        };
        let mut report = StartReport::default();
        for (id, name, src) in jobs {
            let outcome = self.run_job(&src, &name, Some(id));
            report.record(&name, outcome);
        }
        if self.mode() == RunMode::Play {
            self.entered(|| {
                crate::gameplay::invoke(&self.lua, &self.shared, "join");
                self.pump();
            });
        }
        report
    }

    /// Output lines describing `report`, worded by `data/config/diagnostics.toml`.
    pub fn report_lines(&self, report: &StartReport) -> Vec<(LogKind, String)> {
        report.lines(&self.shared.diagnostics.config.start)
    }

    /// Output lines about default player scripts: those this run created, and `absent` ones it did not
    /// replace because the container already holds other scripts.
    pub fn defaults_lines(&self, absent: &[&str]) -> Vec<(LogKind, String)> {
        let text = &self.shared.diagnostics.config.defaults;
        let added = self.shared.defaults_added.borrow();
        let skipped: Vec<&str> = absent
            .iter()
            .copied()
            .filter(|name| !added.contains(name))
            .collect();
        let insert = &sentez_dom::starters::CONFIG.insert;
        [(&added[..], &text.added), (&skipped[..], &text.skipped)]
            .into_iter()
            .filter(|(names, _)| !names.is_empty())
            .map(|(names, template)| {
                (
                    LogKind::Info,
                    crate::diagnostics::render(template, &[&names.join(&text.separator), insert]),
                )
            })
            .collect()
    }

    /// Writes a host-bridge failure to Output with its context; repeats are counted, not repeated.
    pub fn report_bridge_error(&self, bridge: Bridge, detail: &str, error: &mlua::Error) {
        self.shared.report_bridge(bridge, detail, error);
    }

    /// One frame: RunService signals around the physics step, due tasks, then DOM-event signals.
    pub fn step(&self, dt: f64) {
        self.entered(|| self.step_entered(dt));
    }

    fn step_entered(&self, dt: f64) {
        let rs = self
            .shared
            .dm
            .borrow()
            .find_service(sentez_types::names::RunService);
        let t = self.shared.time.get();
        let fire = |name: &str, args: Vec<f64>| {
            let Some(rs) = rs else { return };
            if signals::has_listeners(&self.shared, rs, name) {
                let args: MultiValue = args.into_iter().map(Value::Number).collect();
                signals::fire(&self.lua, &self.shared, rs, name, args);
            }
        };
        fire("Stepped", vec![t, dt]);
        fire("PreSimulation", vec![dt]);
        if self.shared.mode.get() != RunMode::Edit {
            physics_step::advance(&self.lua, &self.shared, dt);
        }
        crate::api::animation::step(&self.lua, &self.shared, dt);
        fire("Heartbeat", vec![dt]);
        fire("PostSimulation", vec![dt]);
        if self.mode() != RunMode::Server {
            crate::api::render_step::run(&self.lua, &self.shared, dt);
            fire("RenderStepped", vec![dt]);
        }
        scheduler::step(&self.lua, &self.shared, dt);
        self.pump();
    }

    /// Makes `id` an `AnimationId` that resolves to `clip`, ahead of the shipped library.
    pub fn register_animation(&self, id: &str, clip: sentez_anim::Clip) {
        self.shared
            .animation
            .borrow_mut()
            .clips
            .insert(id.to_owned(), std::sync::Arc::new(clip));
    }

    /// Delivers pending DOM changes to script signals.
    pub fn pump(&self) {
        self.entered(|| signals::pump_dom_events(&self.lua, &self.shared));
    }

    /// Drops every pending task and connection. Call when Play stops.
    pub fn shutdown(&self) {
        self.entered(|| crate::gameplay::invoke(&self.lua, &self.shared, "leave"));
        self.shared.scheduler.borrow_mut().clear();
        self.shared.render_steps.borrow_mut().clear();
        self.shared.signals.borrow_mut().clear();
        self.shared.modules.borrow_mut().clear();
        self.shared.animation.borrow_mut().states.clear();
    }

    /// `(class, member)` pairs with an implementation, Rust or Luau.
    pub fn implemented_members() -> HashSet<(String, String)> {
        let mut out: HashSet<(String, String)> = registry()
            .implemented()
            .map(|(c, m)| (c.to_owned(), m.to_owned()))
            .collect();
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        if let Ok(rt) = LuauRuntime::new(dm, OutputLog::default(), RunMode::Server) {
            if let Ok(prelude) = rt.lua.named_registry_value::<Table>("sentez.prelude") {
                if let Ok(methods) = prelude.get::<Table>("methods") {
                    for pair in methods.pairs::<String, Table>().flatten() {
                        for m in pair.1.pairs::<String, Value>().flatten() {
                            out.insert((pair.0.clone(), m.0));
                        }
                    }
                }
            }
        }
        out
    }
}

impl Drop for LuauRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn compile(
    lua: &Lua,
    shared: &Rc<Shared>,
    source: &str,
    name: &str,
    script: Option<InstanceId>,
) -> mlua::Result<Function> {
    let env = lua.create_table()?;
    if let Some(id) = script {
        env.set("script", crate::instance::instance_to_lua(lua, shared, id)?)?;
    }
    let meta = lua.create_table()?;
    meta.set("__index", lua.globals())?;
    env.set_metatable(Some(meta));
    lua.load(source)
        .set_name(format!("={name}"))
        .set_environment(env)
        .into_function()
}

/// `require(module)`: runs the module once and caches its return value.
pub fn run_module(lua: &Lua, shared: &Rc<Shared>, id: InstanceId) -> mlua::Result<Value> {
    if let Some(v) = shared.modules.borrow().get(&id) {
        return Ok(v.clone());
    }
    let (is_module, name, src) = {
        let dm = shared.dm.borrow();
        let src = match dm.property(id, sentez_types::names::Source) {
            Some(Variant::String(s)) => s,
            _ => String::new(),
        };
        (
            dm.is_a(id, sentez_types::names::ModuleScript),
            dm.full_name(id),
            src,
        )
    };
    if !is_module {
        return Err(mlua::Error::runtime(
            "Attempted to call require with invalid argument(s).",
        ));
    }
    if !shared.loading.borrow_mut().insert(id) {
        return Err(mlua::Error::runtime(
            "Requested module was required recursively",
        ));
    }
    let f = compile(lua, shared, &src, &name, Some(id));
    let returned: mlua::Result<MultiValue> = f.and_then(
        |f| match crate::gameplay::engine_arguments(lua, shared, id) {
            Some(args) => f.call(args),
            None => f.call(()),
        },
    );
    shared.loading.borrow_mut().remove(&id);
    let mut returned = returned?;
    let v = match (returned.pop_front(), returned.is_empty()) {
        (Some(v), true) if !matches!(v, Value::Nil) => v,
        _ => {
            return Err(mlua::Error::runtime(format!(
                "Module code did not return exactly one value ({name})"
            )))
        }
    };
    shared.modules.borrow_mut().insert(id, v.clone());
    Ok(v)
}
