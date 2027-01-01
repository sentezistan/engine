//! Compute source comparisons once when the proposal arrives.
use super::plan::{Operation, Plan, Snapshot};
use crate::{config, script_editor, session::EditorSession};
use sentez_types::names as n;
use similar::TextDiff;
use std::{collections::BTreeMap, time::Duration};

pub(super) fn compare(old: &str, new: &str) -> String {
    TextDiff::configure()
        .timeout(Duration::from_millis(config::assistant().diff_ms as u64))
        .diff_lines(old, new)
        .unified_diff()
        .to_string()
}

pub(super) fn build(
    s: &EditorSession,
    snapshot: &Snapshot,
    plan: &Plan,
) -> BTreeMap<usize, String> {
    let mut diffs = BTreeMap::new();
    for (index, operation) in plan.operations.iter().enumerate() {
        let Operation::Set { target, properties } = operation else {
            continue;
        };
        let Some(id) = snapshot.selection.get(*target) else {
            continue;
        };
        let Some(next) = properties.get(n::Source).and_then(|v| v.as_str()) else {
            continue;
        };
        let before = script_editor::source_of(s, *id);
        if before != next {
            diffs.insert(index, compare(&before, next));
        }
    }
    diffs
}
