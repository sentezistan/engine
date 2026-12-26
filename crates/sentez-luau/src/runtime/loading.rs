use super::*;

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
        return Err(mlua::Error::runtime(sentez_types::text::get(
            "luau_loading.attempted_to_call_require",
        )));
    }
    if !shared.loading.borrow_mut().insert(id) {
        return Err(mlua::Error::runtime(
            "Requested module was required recursively",
        ));
    }
    let current = sentez_dom::starters::current_module(&shared.dm.borrow(), id, &src);
    if current.is_some() {
        shared.log(
            LogKind::Warning,
            sentez_types::text::fill("luau_loading.outdated_default_module", &[&name]),
        );
    }
    let f = compile(lua, shared, current.unwrap_or(&src), &name, Some(id));
    let returned: mlua::Result<MultiValue> = f.and_then(|f| f.call(()));
    shared.loading.borrow_mut().remove(&id);
    let mut returned = returned?;
    let v = match (returned.pop_front(), returned.is_empty()) {
        (Some(v), true) if !matches!(v, Value::Nil) => v,
        _ => {
            return Err(mlua::Error::runtime(sentez_types::text::fill(
                "luau_loading.module_code_did_not",
                &[&name],
            )))
        }
    };
    shared.modules.borrow_mut().insert(id, v.clone());
    Ok(v)
}
