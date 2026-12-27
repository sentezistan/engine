use super::ActionContext;
#[cfg(test)]
use crate::config;
use egui::{Key, KeyboardShortcut, Modifiers};

fn key_for(name: &str) -> Option<Key> {
    Some(match name {
        "Del" => Key::Delete,
        "=" => Key::Equals,
        "-" => Key::Minus,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        "/" => Key::Slash,
        other => Key::from_name(other)?,
    })
}

/// `"Ctrl+Shift+S"` → shortcut. `Ctrl` maps to the platform command key.
pub fn parse_shortcut(text: &str) -> Option<KeyboardShortcut> {
    let mut mods = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+') {
        match part.trim() {
            "Ctrl" | "Cmd" => mods = mods | Modifiers::COMMAND,
            "Shift" => mods = mods | Modifiers::SHIFT,
            "Alt" => mods = mods | Modifiers::ALT,
            k if key.is_none() => key = Some(key_for(k)?),
            _ => return None,
        }
    }
    key.map(|k| KeyboardShortcut::new(mods, k))
}

fn modifier_count(m: &Modifiers) -> u8 {
    u8::from(m.command) + u8::from(m.shift) + u8::from(m.alt)
}

/// Ctrl chords over movement keys belong to the running game, not to the editor.
fn drives_character(shortcut: &KeyboardShortcut) -> bool {
    let key = format!("{:?}", shortcut.logical_key);
    !shortcut.modifiers.alt
        && shortcut.modifiers.command
        && sentez_dom::character::MOVEMENT_KEYS.contains(&key)
}

pub struct Binding {
    shortcut: KeyboardShortcut,
    action: String,
    movement: bool,
}
pub(crate) fn compile(keys: &crate::shortcuts::Keys) -> Vec<Binding> {
    let mut bindings: Vec<_> = keys
        .iter()
        .filter_map(|(action, key)| {
            let shortcut = parse_shortcut(key)?;
            Some(Binding {
                movement: drives_character(&shortcut),
                shortcut,
                action: action.clone(),
            })
        })
        .collect();
    bindings.sort_by_key(|entry| std::cmp::Reverse(modifier_count(&entry.shortcut.modifiers)));
    bindings
}

#[test]
fn compiled_shortcuts_skip_empty_and_prefer_specific_chords() {
    let keys = crate::shortcuts::Keys::from([
        ("a".into(), "Ctrl+S".into()),
        ("b".into(), "Ctrl+Shift+S".into()),
        ("c".into(), String::new()),
    ]);
    let result = compile(&keys);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].action, "b");
}
/// First action whose shortcut was pressed this frame; most specific shortcuts win.
pub fn handle_shortcuts(
    ctx: &egui::Context,
    actions: &ActionContext,
    bindings: &[Binding],
) -> Option<String> {
    if ctx.wants_keyboard_input() {
        return None;
    }
    bindings
        .iter()
        .find(|entry| {
            !(actions.playing && entry.movement)
                && actions.state(&entry.action).enabled
                && ctx.input_mut(|i| i.consume_shortcut(&entry.shortcut))
        })
        .map(|entry| entry.action.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modified_and_plain_keys() {
        let s = parse_shortcut("Ctrl+Shift+S").unwrap();
        assert_eq!(s.logical_key, Key::S);
        assert!(s.modifiers.shift && s.modifiers.command);
        assert_eq!(parse_shortcut("F5").unwrap().logical_key, Key::F5);
        assert_eq!(parse_shortcut("Del").unwrap().logical_key, Key::Delete);
        assert_eq!(
            parse_shortcut("Ctrl+]").unwrap().logical_key,
            Key::CloseBracket
        );
    }

    #[test]
    fn ctrl_movement_chords_are_left_to_the_running_game() {
        for chord in ["Ctrl+A", "Ctrl+S", "Ctrl+D", "Ctrl+W"] {
            assert!(drives_character(&parse_shortcut(chord).unwrap()), "{chord}");
        }
        for chord in ["Ctrl+Z", "D", "F5"] {
            assert!(
                !drives_character(&parse_shortcut(chord).unwrap()),
                "{chord}"
            );
        }
    }

    #[test]
    fn every_extra_shortcut_parses() {
        for x in config::extra_shortcuts() {
            assert!(parse_shortcut(&x.keys).is_some(), "{}", x.keys);
        }
    }

    #[test]
    fn every_menu_shortcut_parses() {
        for item in config::menus().leaves() {
            if let Some(sc) = &item.shortcut {
                assert!(parse_shortcut(sc).is_some(), "bad shortcut {sc}");
            }
        }
    }
}
