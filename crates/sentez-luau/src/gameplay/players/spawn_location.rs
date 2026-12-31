//! `SpawnLocation`: where a character appears.

use super::*;

pub(super) fn pad(ws: &U, p: &U) -> Result<Option<U>> {
    let mut first = None;
    let chosen = p.get::<Option<U>>("RespawnLocation")?;
    let color = if p.get::<bool>(n::Neutral)? {
        None
    } else {
        Some(p.get::<Value>(n::TeamColor)?)
    };
    for s in children(ws, true)? {
        if s.call_method::<bool>("IsA", "SpawnLocation")?
            && s.get::<bool>("Enabled")?
        {
            if !s.get::<bool>(n::Neutral)? {
                let Some(color) = &color else {
                    continue;
                };
                if !s.get::<Value>(n::TeamColor)?.equals(color)? {
                    continue;
                }
            }
            if Some(&s) == chosen.as_ref() {
                return Ok(Some(s));
            }
            first.get_or_insert(s);
        }
    }
    Ok(first)
}
