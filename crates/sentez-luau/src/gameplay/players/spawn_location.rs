//! `SpawnLocation`: where a character appears.

use super::*;

pub(super) fn pad(ws: &U, p: &U) -> Result<Option<U>> {
    let mut first = None;
    let chosen = p.get::<Option<U>>("RespawnLocation")?;
    for s in children(ws, true)? {
        if s.call_method::<bool>("IsA", "SpawnLocation")?
            && s.get::<bool>("Enabled")?
            && (s.get::<bool>("Neutral")?
                || s.get::<Value>("TeamColor")?
                    .equals(&p.get::<Value>("TeamColor")?)?)
        {
            if Some(&s) == chosen.as_ref() {
                return Ok(Some(s));
            }
            first.get_or_insert(s);
        }
    }
    Ok(first)
}
