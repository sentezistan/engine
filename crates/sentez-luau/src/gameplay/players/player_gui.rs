//! `PlayerGui`: GUI objects that survive a respawn.

use super::*;

pub(super) fn persistent_gui(item: &U) -> Result<bool> {
    Ok(
        item.call_method::<bool>("IsA", n::LayerCollector)?
            && !item.get::<bool>(n::ResetOnSpawn)?,
    )
}
