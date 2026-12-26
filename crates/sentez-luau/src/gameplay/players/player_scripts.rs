//! `PlayerScripts`: filled from `StarterPlayerScripts` when the player joins, then run.

use super::*;

pub(super) fn setup(lua: &Lua, p: &U) -> Result<()> {
    let dest = create(lua, n::PlayerScripts, p)?;
    copy(lua, "StarterPlayerScripts", &dest)?;
    scripts(lua, &dest)
}
