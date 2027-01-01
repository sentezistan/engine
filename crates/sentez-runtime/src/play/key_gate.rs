use egui::Modifiers;
use std::collections::HashSet;
use std::hash::Hash;

pub fn blocks_movement(m: &Modifiers) -> bool {
    m.ctrl || m.command || m.alt || m.mac_cmd
}

/// In a running game Ctrl is an ordinary held key, so only system chords suspend the controls.
pub fn blocks_play_input(m: &Modifiers) -> bool {
    m.alt || m.mac_cmd
}

/// Filters held keys into the ones that may drive movement. A key that went down while Ctrl/Cmd/Alt
/// was held, or whose press was consumed by a shortcut, stays out until it is released.
#[derive(Clone)]
pub struct KeyGate<K> {
    previous: HashSet<K>,
    tainted: HashSet<K>,
    effective: HashSet<K>,
}

impl<K> Default for KeyGate<K> {
    fn default() -> Self {
        Self {
            previous: HashSet::new(),
            tainted: HashSet::new(),
            effective: HashSet::new(),
        }
    }
}

impl<K: Clone + Eq + Hash> KeyGate<K> {
    pub fn effective(&self) -> &HashSet<K> {
        &self.effective
    }

    pub fn reset(&mut self) -> Vec<(K, bool)> {
        self.previous.clear();
        self.tainted.clear();
        self.effective.drain().map(|key| (key, false)).collect()
    }

    /// Preserve taps between frames, then reconcile keys whose events were consumed by the UI.
    pub(super) fn ordered(
        &mut self,
        events: impl Iterator<Item = (K, bool)>,
        down: &HashSet<K>,
        modifiers: &HashSet<K>,
        blocked: bool,
    ) -> Vec<(K, bool)> {
        let mut transitions = Vec::new();
        for (key, pressed) in events {
            if pressed {
                if !self.previous.insert(key.clone()) {
                    continue;
                }
                if blocked {
                    self.tainted.insert(key);
                } else if self.effective.insert(key.clone()) {
                    transitions.push((key, true));
                }
            } else {
                self.previous.remove(&key);
                self.tainted.remove(&key);
                if self.effective.remove(&key) {
                    transitions.push((key, false));
                }
            }
        }
        transitions.extend(self.step(down, modifiers, blocked));
        transitions
    }

    /// `down`: keys physically held; `pressed`: keys whose press event reached the viewport this frame.
    /// Returns the transitions of the effective set.
    pub fn step(
        &mut self,
        down: &HashSet<K>,
        pressed: &HashSet<K>,
        blocked: bool,
    ) -> Vec<(K, bool)> {
        for key in down {
            if !self.previous.contains(key) && (blocked || !pressed.contains(key)) {
                self.tainted.insert(key.clone());
            }
        }
        self.tainted.retain(|key| down.contains(key));
        self.previous = down.clone();
        let next: HashSet<K> = if blocked {
            HashSet::new()
        } else {
            down.difference(&self.tainted).cloned().collect()
        };
        let mut out: Vec<(K, bool)> = self
            .effective
            .difference(&next)
            .map(|k| (k.clone(), false))
            .collect();
        out.extend(next.difference(&self.effective).map(|k| (k.clone(), true)));
        self.effective = next;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(keys: &[char]) -> HashSet<char> {
        keys.iter().copied().collect()
    }

    fn movement(gate: &KeyGate<char>) -> (i32, i32) {
        let e = gate.effective();
        let axis = |p, n| e.contains(&p) as i32 - e.contains(&n) as i32;
        (axis('d', 'a'), axis('w', 's'))
    }

    #[test]
    fn ctrl_shortcuts_never_move() {
        for shortcut in ['d', 'c', 'v', 'z'] {
            let mut gate = KeyGate::default();
            gate.step(&set(&[]), &set(&[]), true);
            gate.step(&set(&[shortcut]), &set(&[shortcut]), true);
            assert_eq!(movement(&gate), (0, 0), "ctrl+{shortcut}");
            assert!(gate.effective().is_empty());
        }
    }

    #[test]
    fn releasing_ctrl_first_does_not_start_movement() {
        let mut gate = KeyGate::default();
        gate.step(&set(&['d']), &set(&['d']), true);
        gate.step(&set(&['d']), &set(&[]), false);
        assert_eq!(movement(&gate), (0, 0));
        gate.step(&set(&[]), &set(&[]), false);
        gate.step(&set(&['d']), &set(&['d']), false);
        assert_eq!(movement(&gate), (1, 0));
    }

    #[test]
    fn held_movement_pauses_while_ctrl_is_down_and_resumes() {
        let mut gate = KeyGate::default();
        gate.step(&set(&['w']), &set(&['w']), false);
        assert_eq!(movement(&gate), (0, 1));
        let t = gate.step(&set(&['w']), &set(&[]), true);
        assert_eq!(t, vec![('w', false)]);
        assert_eq!(movement(&gate), (0, 0));
        let t = gate.step(&set(&['w']), &set(&[]), false);
        assert_eq!(t, vec![('w', true)]);
        assert_eq!(movement(&gate), (0, 1));
    }

    #[test]
    fn consumed_press_is_not_movement() {
        let mut gate = KeyGate::default();
        gate.step(&set(&['d']), &set(&[]), false);
        assert_eq!(movement(&gate), (0, 0));
    }

    #[test]
    fn reset_releases_everything() {
        let mut gate = KeyGate::default();
        gate.step(&set(&['w', 'd']), &set(&['w', 'd']), false);
        assert_eq!(gate.reset().len(), 2);
        assert!(gate.effective().is_empty());
    }

    #[test]
    fn modifier_rules() {
        assert!(blocks_movement(&Modifiers::CTRL));
        assert!(blocks_movement(&Modifiers::ALT));
        assert!(blocks_movement(&Modifiers::COMMAND));
        assert!(!blocks_movement(&Modifiers::SHIFT));
        assert!(!blocks_movement(&Modifiers::NONE));
        assert!(!blocks_play_input(&Modifiers::CTRL));
        assert!(blocks_play_input(&Modifiers::ALT));
    }
}
