//! `ProximityPrompt`: firing on its key when the character is near.

use super::*;

pub(super) fn interact(lua: &Lua, code: &U) -> Result<()> {
    let Some((p, pos)) = local_root(lua)? else {
        return Ok(());
    };
    for prompt in children(&lua.globals().get::<U>("workspace")?, true)? {
        if prompt.call_method::<bool>("IsA", "ProximityPrompt")?
            && prompt.get::<bool>("Enabled")?
            && prompt
                .get::<Value>("KeyboardKeyCode")?
                .equals(&Value::UserData(code.clone()))?
        {
            let part = prompt.get::<U>("Parent")?;
            if part.call_method::<bool>("IsA", "BasePart")?
                && (vec(&part, "Position")? - pos).magnitude()
                    <= prompt.get("MaxActivationDistance")?
            {
                fire(lua, &prompt, "Triggered", p)?;
                break;
            }
        }
    }
    Ok(())
}
