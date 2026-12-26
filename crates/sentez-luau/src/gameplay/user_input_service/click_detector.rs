//! `ClickDetector`: firing on a primary click in range.

use super::*;

pub(super) fn interact(lua: &Lua, mouse: &U) -> Result<()> {
    let Some((p, pos)) = local_root(lua)? else {
        return Ok(());
    };
    if let Some(target) = mouse.get::<Option<U>>("Target")? {
        if let Some(d) = find(&target, "ClickDetector")? {
            let hit = mouse.get::<UserDataRef<LCFrame>>("Hit")?.0.position;
            if (pos - hit).magnitude() <= d.get("MaxActivationDistance")? {
                fire(lua, &d, "MouseClick", p)?
            }
        }
    }
    Ok(())
}
