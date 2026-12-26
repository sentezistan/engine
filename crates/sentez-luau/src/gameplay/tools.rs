use super::{
    avatar::{children, find},
    humanoid::{fire, service},
};
use mlua::{AnyUserData as U, Lua, ObjectLike, Result, Table};
use sentez_types::names as n;

fn equipped(tool: &U) -> Result<bool> {
    let Some(parent) = tool.get::<Option<U>>(n::Parent)? else {
        return Ok(false);
    };
    Ok(find(&parent, n::Humanoid)?.is_some())
}

fn usable(lua: &Lua, tool: &U) -> Result<bool> {
    if !tool.get::<bool>(n::RequiresHandle)? {
        return Ok(true);
    }
    let Some(handle) = tool.call_method::<Option<U>>(
        "FindFirstChild",
        super::avatar::config(lua)?
            .get::<Table>("names")?
            .get::<String>("tool_handle")?,
    )?
    else {
        return Ok(false);
    };
    handle.call_method("IsA", n::BasePart)
}

fn owner(lua: &Lua, character: &U) -> Result<Option<U>> {
    for player in children(&service(lua, n::Players)?, false)? {
        if player.call_method::<bool>("IsA", n::Player)?
            && player.get::<Option<U>>(n::Character)?.as_ref() == Some(character)
        {
            return Ok(Some(player));
        }
    }
    Ok(None)
}

fn unequip(lua: &Lua, character: &U, player: &U) -> Result<()> {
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

pub(super) fn install(lua: &Lua, native: &Table) -> Result<()> {
    let humanoid = native.get::<Table>(n::Humanoid)?;
    humanoid.set(
        "UnequipTools",
        lua.create_function(|lua, h: U| {
            if let Some(c) = h.get::<Option<U>>(n::Parent)? {
                if let Some(p) = owner(lua, &c)? {
                    unequip(lua, &c, &p)?;
                }
            }
            Ok(())
        })?,
    )?;
    humanoid.set(
        "EquipTool",
        lua.create_function(|lua, (h, tool): (U, U)| {
            let Some(c) = h.get::<Option<U>>(n::Parent)? else {
                return Ok(());
            };
            if !tool.call_method::<bool>("IsA", n::Tool)?
                || !usable(lua, &tool)?
                || tool.get::<Option<U>>(n::Parent)?.as_ref() == Some(&c)
            {
                return Ok(());
            }
            let player = owner(lua, &c)?;
            let previous = tool.get::<Option<U>>(n::Parent)?;
            if let Some(p) = &player {
                unequip(lua, &c, p)?;
            }
            if tool.get::<Option<U>>(n::Parent)? != previous {
                return Ok(());
            }
            tool.set(n::Parent, &c)?;
            crate::joints::step(&tool.borrow::<crate::instance::InstanceRef>()?.shared);
            let mouse = player
                .map(|p| p.call_method::<Option<U>>("GetMouse", ()))
                .transpose()?
                .flatten();
            fire(lua, &tool, n::Equipped, mouse)
        })?,
    )?;
    let api = lua.create_table()?;
    for (method, event) in [("Activate", n::Activated), ("Deactivate", n::Deactivated)] {
        api.set(
            method,
            lua.create_function(move |lua, tool: U| {
                if equipped(&tool)? && tool.get::<bool>(n::Enabled)? && usable(lua, &tool)? {
                    fire(lua, &tool, event, ())?;
                }
                Ok(())
            })?,
        )?;
    }
    native.set(n::Tool, api)
}
