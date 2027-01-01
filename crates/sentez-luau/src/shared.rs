//! State shared by every Lua callback. One `Rc<Shared>` per runtime.

use crate::budget::{Budget, Meter};
use crate::diagnostics::{Bridge, Config, Diagnostics};
use crate::log::{LogContext, LogKind, OutputLog};
use crate::scheduler::Scheduler;
use crate::signals::SignalHub;
use mlua::Value;
use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_reflection::ClassDb;
use sentez_types::InstanceId;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    /// Editor: scripts do not run; the command bar can still execute code.
    Edit,
    /// Play / standalone game.
    Play,
    Server,
}

pub struct Shared {
    pub db: Arc<ClassDb>,
    pub dm: Rc<RefCell<DataModel>>,
    pub log: OutputLog,
    pub signals: RefCell<SignalHub>,
    pub collections: RefCell<Vec<crate::api::collection_service::Entry>>,
    pub known_tags: RefCell<HashSet<String>>,
    pub scheduler: RefCell<Scheduler>,
    pub time: Cell<f64>,
    /// Script whose thread is running; its connections and waits end when it is destroyed.
    pub running: Cell<Option<InstanceId>>,
    pub active_scene: Cell<Option<InstanceId>>,
    pub changing_scene: Cell<bool>,
    pub mode: Cell<RunMode>,
    pub studio: Cell<bool>,
    /// Results of already-required ModuleScripts.
    pub modules: RefCell<HashMap<InstanceId, Value>>,
    /// ModuleScripts whose code is running right now; detects circular `require`.
    pub loading: RefCell<std::collections::HashSet<InstanceId>>,
    pub physics: RefCell<PhysicsWorld>,
    pub render_steps: RefCell<crate::api::render_step::Bindings>,
    /// `BasePart:SetNetworkOwner` bookkeeping until real networking exists.
    pub network_owners: RefCell<HashMap<InstanceId, Option<InstanceId>>>,
    pub animation: RefCell<crate::api::animation::AnimationWorld>,
    pub joints: RefCell<crate::joints::JointWorld>,
    pub meter: Rc<Meter>,
    pub diagnostics: Diagnostics,
    /// Default player scripts the run created because the place held none.
    pub defaults_added: RefCell<Vec<&'static str>>,
}

impl Shared {
    pub fn new(
        dm: Rc<RefCell<DataModel>>,
        log: OutputLog,
        mode: RunMode,
        budget: Budget,
        diagnostics: Config,
    ) -> Rc<Self> {
        let db = dm.borrow().db().clone();
        let mut world = PhysicsWorld::new();
        if let Some(data) = dm.borrow().metadata("collision_groups") {
            let _ = world.groups.load_data(data);
        }
        let signals = SignalHub::for_place(&dm.borrow());
        let known_tags = RefCell::new(dm.borrow().all_tags().into_iter().collect());
        Rc::new(Self {
            db,
            dm,
            log,
            signals: RefCell::new(signals),
            known_tags,
            collections: RefCell::default(),
            scheduler: RefCell::new(Scheduler::default()),
            time: Cell::new(0.0),
            mode: Cell::new(mode),
            studio: Cell::new(mode == RunMode::Edit),
            modules: RefCell::new(HashMap::new()),
            loading: RefCell::new(std::collections::HashSet::new()),
            physics: RefCell::new(world),
            running: Cell::new(None),
            active_scene: Cell::new(None),
            changing_scene: Cell::new(false),
            render_steps: RefCell::default(),
            network_owners: RefCell::new(HashMap::new()),
            animation: RefCell::default(),
            joints: RefCell::default(),
            meter: Meter::new(budget),
            diagnostics: Diagnostics::new(diagnostics),
            defaults_added: RefCell::default(),
        })
    }

    /// Logs a script error the way Output shows it and records memory-limit aborts.
    pub fn log_error(&self, error: &mlua::Error) {
        self.meter.note(error);
        self.log(LogKind::Error, crate::error_text::roblox_message(error));
    }

    /// Writes a bridge failure with its context; repeats of the same failure are throttled.
    pub fn report_bridge(&self, bridge: Bridge, detail: &str, error: &mlua::Error) {
        self.meter.note(error);
        if let Some(line) = self.diagnostics.bridge_line(bridge, detail, error) {
            self.log(LogKind::Error, line);
        }
    }

    pub fn log(&self, kind: LogKind, text: impl Into<String>) {
        let context = match self.mode.get() {
            RunMode::Play | RunMode::Server => LogContext::Server,
            RunMode::Edit => LogContext::Studio,
        };
        self.log
            .push_with_context(kind, text, self.time.get(), context);
    }
}

impl Shared {
    /// Runs `body` on behalf of `script`.
    pub fn run_as<T>(&self, script: Option<InstanceId>, body: impl FnOnce() -> T) -> T {
        let outer = self.running.replace(script);
        let result = body();
        self.running.set(outer);
        result
    }
}
