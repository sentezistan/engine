//! `RunService`. Heartbeat / Stepped / RenderStepped are fired by `LuauRuntime::step`.

pub(crate) mod render_step;

use super::{ret, Registry};
use crate::instance::InstanceRef;
use crate::shared::RunMode;
use mlua::{Lua, MultiValue};

type R = mlua::Result<MultiValue>;

fn is_running(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.mode.get() != RunMode::Edit)
}
fn is_edit(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.mode.get() == RunMode::Edit)
}
fn is_run_mode(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.mode.get() == RunMode::Server)
}
fn is_studio(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.studio.get())
}
fn client_side(this: &InstanceRef) -> bool {
    let shared = &this.shared;
    match shared.mode.get() {
        RunMode::Edit => true,
        RunMode::Server => false,
        RunMode::Play => shared.running.get().is_none_or(|id| {
            shared
                .dm
                .borrow()
                .is_a(id, sentez_types::names::LocalScript)
        }),
    }
}
fn server(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(
        lua,
        this.shared.mode.get() == RunMode::Edit || !client_side(this),
    )
}
fn client(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, client_side(this))
}
fn step_id(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().steps_taken() as i64)
}

fn always_false(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, false)
}

pub fn register(r: &mut Registry) {
    render_step::register(r);
    r.method(sentez_types::names::RunService, "IsRunning", is_running);
    r.method(sentez_types::names::RunService, "IsEdit", is_edit);
    r.method(sentez_types::names::RunService, "IsRunMode", is_run_mode);
    r.method(sentez_types::names::RunService, "IsStudio", is_studio);
    r.method(sentez_types::names::RunService, "IsServer", server);
    r.method(sentez_types::names::RunService, "IsClient", client);
    r.method(sentez_types::names::RunService, "GetPhysicsStepId", step_id);
    r.method(
        sentez_types::names::RunService,
        "IsResimulating",
        always_false,
    );
    r.method(sentez_types::names::RunService, "IsTeamTest", always_false);
}

#[test]
fn registering_the_service_also_installs_render_bindings() {
    let mut registry = Registry::default();
    register(&mut registry);
    let chain = [sentez_types::names::RunService.to_owned()];
    for method in [
        "IsRunMode",
        "GetPhysicsStepId",
        "IsTeamTest",
        "IsResimulating",
        "BindToRenderStep",
        "UnbindFromRenderStep",
    ] {
        assert!(registry.lookup(&chain, method).is_some(), "{method}");
    }
}
