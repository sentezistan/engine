use super::*;
mod history;
mod legacy;
mod play;
mod runaway;

fn script_with(s: &mut EditorSession, source: &str) -> InstanceId {
    s.insert("Script");
    let script = s.primary().unwrap();
    s.set_property(script, "Source", Variant::String(source.into()));
    script
}

fn has_line(s: &EditorSession, needle: &str) -> bool {
    s.log.lines().iter().any(|l| l.text.contains(needle))
}
