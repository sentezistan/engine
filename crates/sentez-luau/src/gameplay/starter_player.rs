//! `StarterPlayer`: template containers copied into a new player or character.
use super::{humanoid::service, instance_calls::children};
use mlua::{AnyUserData as U, Lua, ObjectLike, Result};

pub(super) fn copy(lua: &Lua, group: &str, dest: &U) -> Result<()> {
    let Some(src) =
        service(lua, "StarterPlayer")?.call_method::<Option<U>>("FindFirstChild", group)?
    else {
        return Ok(());
    };
    for item in children(&src, false)?.into_iter().rev() {
        if item.get::<bool>("Archivable")?
            && dest
                .call_method::<Option<U>>("FindFirstChild", item.get::<String>("Name")?)?
                .is_none()
        {
            item.call_method::<U>("Clone", ())?.set("Parent", dest)?
        }
    }
    Ok(())
}
