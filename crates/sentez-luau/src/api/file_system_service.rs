//! Local virtual files. The game owns its content format.
use super::{arguments::string_ref, ret, MethodFn, Registry};
use crate::files::{Files, Reply, Request};
use crate::instance::InstanceRef;
use mlua::{Error, Lua, MultiValue, Result};
use sentez_types::names;

fn execute(lua: &Lua, args: &MultiValue, name: &str, request: Request<'_>) -> Result<MultiValue> {
    let path = string_ref(args, 0, name)?.to_str()?;
    let reply = lua
        .app_data_mut::<Files>()
        .ok_or_else(|| Error::runtime(Files::unavailable()))?
        .request(&path, request)
        .map_err(Error::runtime)?;
    match reply {
        Reply::Done => ret(lua, ()),
        Reply::Found(found) => ret(lua, found),
        Reply::Text(text) => ret(lua, text),
        Reply::Entries(names) => ret(lua, lua.create_sequence_from(names)?),
    }
}

fn create(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &args, "CreateDirectory", Request::Create)
}

fn exists(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &args, "Exists", Request::Exists)
}

fn list(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &args, "ListDirectory", Request::List)
}

fn read(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &args, "ReadText", Request::Read)
}

fn write(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    let text = string_ref(&args, 1, "WriteText")?.to_str()?;
    execute(lua, &args, "WriteText", Request::Write(&text))
}

pub fn register(r: &mut Registry) {
    for (name, handler) in [
        ("CreateDirectory", create as MethodFn),
        ("Exists", exists),
        ("ListDirectory", list),
        ("ReadText", read),
        ("WriteText", write),
    ] {
        r.method(names::FileSystemService, name, handler);
    }
}
