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
