//! `InputObject` construction.

use super::*;

pub(crate) fn input_item(
    lua: &Lua,
    kind: &str,
    name: &str,
    phase: &str,
    pos: V,
) -> Result<(Table, U)> {
    let enums = lua.globals().get::<U>("Enum")?;
    let keys = enums.get::<U>("KeyCode")?;
    let code = keys.get::<U>(name).or_else(|_| keys.get::<U>("None"))?;
    let item = lua.create_table()?;
    item.set("KeyCode", &code)?;
    item.set(
        "UserInputType",
        enums.get::<U>("UserInputType")?.get::<U>(kind)?,
    )?;
    item.set(
        "UserInputState",
        enums.get::<U>("UserInputState")?.get::<U>(phase)?,
    )?;
    item.set("Position", LVector3(pos))?;
    Ok((item, code))
}
