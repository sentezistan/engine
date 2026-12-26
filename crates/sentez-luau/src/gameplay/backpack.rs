//! `Backpack`: where a character's unequipped tools go.
use super::{
    humanoid::fire,
    instance_calls::{children, find},
};
use mlua::{AnyUserData as U, Lua, ObjectLike, Result};
use sentez_types::names as n;

pub(super) fn stow(lua: &Lua, character: &U, player: &U) -> Result<()> {
    let Some(pack) = find(player, n::Backpack)? else {
        return Ok(());
    };
    for item in children(character, false)? {
        if item.call_method::<bool>("IsA", n::Tool)?
            && item.get::<Option<U>>(n::Parent)?.as_ref() == Some(character)
        {
            item.set(n::Parent, &pack)?;
            fire(lua, &item, n::Unequipped, ())?;
        }
    }
    Ok(())
}
