//! Resolve the nearest detector once for both hover transitions and clicks.
use super::*;
use crate::instance::{instance_to_lua, InstanceRef};
use sentez_types::names as n;

fn target(lua: &Lua, mouse: &U) -> Result<Option<(U, U)>> {
    let Some(part) = mouse.get::<Option<U>>(n::Target)? else {
        return Ok(None);
    };
    let object = part.borrow::<InstanceRef>()?;
    let detector = {
        let dm = object.shared.dm.borrow();
        let mut id = object.id;
        loop {
            if dm.class(id) == Some(n::Workspace) {
                return Ok(None);
            }
            if let Some(found) = dm.find_first_child_of_class(id, n::ClickDetector) {
                break found;
            }
            let Some(parent) = dm.parent(id) else {
                return Ok(None);
            };
            id = parent;
        }
    };
    let Some((player, pos)) = local_root(lua)? else {
        return Ok(None);
    };
    let Value::UserData(detector) = instance_to_lua(lua, &object.shared, detector)? else {
        return Ok(None);
    };
    let hit = mouse.get::<UserDataRef<LCFrame>>(n::Hit)?.0.position;
    let distance = detector.get::<f32>(n::MaxActivationDistance)?;
    Ok(((pos - hit).magnitude() <= distance).then_some((detector, player)))
}

pub(super) fn hover(lua: &Lua, next: Option<(U, U)>) -> Result<()> {
    let previous = {
        let mut state = lua.app_data_mut::<Input>().unwrap();
        if state.hovered == next {
            return Ok(());
        }
        std::mem::replace(&mut state.hovered, next.clone())
    };
    if let Some((detector, player)) = previous {
        fire(lua, &detector, n::MouseHoverLeave, player)?;
    }
    if let Some((detector, player)) = next {
        fire(lua, &detector, n::MouseHoverEnter, player)?;
    }
    Ok(())
}

pub(super) fn interact(lua: &Lua, mouse: &U, click: Option<&str>) -> Result<()> {
    let current = target(lua, mouse)?;
    hover(lua, current.clone())?;
    if let (Some((detector, player)), Some(event)) = (current, click) {
        fire(lua, &detector, event, player)?;
    }
    Ok(())
}
