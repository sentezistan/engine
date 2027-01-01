//! Local virtual files. The game owns its content format.
use super::{arguments::string, ret, MethodFn, Registry};
use crate::files::{Files, Reply, Request};
use crate::instance::InstanceRef;
use mlua::{Error, Lua, MultiValue, Result};
use sentez_types::names;

fn execute(lua: &Lua, path: &str, request: Request<'_>) -> Result<MultiValue> {
    let reply = lua
        .app_data_mut::<Files>()
        .expect("Files")
        .request(path, request)
        .map_err(Error::runtime)?;
    match reply {
        Reply::Done => ret(lua, ()),
        Reply::Found(found) => ret(lua, found),
        Reply::Text(text) => ret(lua, text),
        Reply::Entries(names) => ret(lua, lua.create_sequence_from(names)?),
    }
}

fn create(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &string(&args, 0, "CreateDirectory")?, Request::Create)
}

fn exists(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &string(&args, 0, "Exists")?, Request::Exists)
}

fn list(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &string(&args, 0, "ListDirectory")?, Request::List)
}

fn read(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    execute(lua, &string(&args, 0, "ReadText")?, Request::Read)
}

fn write(lua: &Lua, _: &InstanceRef, args: MultiValue) -> Result<MultiValue> {
    let path = string(&args, 0, "WriteText")?;
    let text = string(&args, 1, "WriteText")?;
    execute(lua, &path, Request::Write(&text))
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
