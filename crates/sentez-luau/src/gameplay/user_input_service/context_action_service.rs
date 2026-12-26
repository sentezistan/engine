//! `ContextActionService`: bound actions and priority dispatch.

use super::*;

#[derive(Clone)]
pub(super) struct Action {
    pub(super) name: String,
    pub(super) callback: Function,
    pub(super) priority: i32,
    pub(super) inputs: Vec<Value>,
}

pub(super) fn bind(
    lua: &Lua,
    name: String,
    callback: Function,
    priority: i32,
    inputs: Variadic<U>,
) {
    let mut state = lua.app_data_mut::<Input>().unwrap();
    state.actions.retain(|a| a.name != name);
    state.actions.push(Action {
        name,
        callback,
        priority,
        inputs: inputs.into_iter().map(Value::UserData).collect(),
    })
}

pub(super) fn dispatch(lua: &Lua, item: &Table) -> Result<bool> {
    let key = item.get::<Value>("KeyCode")?;
    let kind = item.get::<Value>("UserInputType")?;
    let phase = item.get::<U>("UserInputState")?;
    let mut actions = lua.app_data_ref::<Input>().unwrap().actions.clone();
    actions.reverse();
    actions.sort_by_key(|a| std::cmp::Reverse(a.priority));
    let pass = lua
        .globals()
        .get::<U>("Enum")?
        .get::<U>("ContextActionResult")?
        .get::<Value>("Pass")?;
    for a in actions {
        for input in &a.inputs {
            if input.equals(&key)? || input.equals(&kind)? {
                let result = a.callback.call::<Value>((a.name, &phase, item))?;
                if !result.equals(&pass)? {
                    return Ok(true);
                }
                break;
            }
        }
    }
    Ok(false)
}
