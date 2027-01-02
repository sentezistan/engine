//! Resolve all literal replacements against the same selected source before review.
use super::plan::{Operation, Plan, Snapshot};
use crate::{config, session::EditorSession};
use sentez_types::{names as n, Variant};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    find: String,
    replace: String,
}

fn apply(source: &str, changes: Vec<Change>) -> Option<String> {
    let m = config::assistant();
    if changes.is_empty() || changes.len() > m.operation_limit || source.len() > m.source_limit {
        return None;
    }
    let mut ranges = Vec::with_capacity(changes.len());
    for change in changes {
        if change.find.trim().is_empty() || change.find == change.replace {
            return None;
        }
        let start = source.find(&change.find)?;
        if source.rfind(&change.find) != Some(start) {
            return None;
        }
        ranges.push((start, start + change.find.len(), change.replace));
    }
    ranges.sort_unstable_by_key(|range| range.0);
    let mut end = 0;
    let mut result = String::new();
    for (start, next, replace) in ranges {
        result.push_str(source.get(end..start)?);
        result.push_str(&replace);
        end = next;
    }
    result.push_str(&source[end..]);
    (result.len() <= m.source_limit && result != source).then_some(result)
}

pub(super) fn prepare(
    s: &EditorSession,
    snapshot: &Snapshot,
    mut plan: Plan,
) -> Result<Plan, String> {
    let t = &config::ui_text().assistant;
    if *snapshot != Snapshot::new(s, snapshot.source) {
        return Err(t.stale.clone());
    }
    for (index, op) in plan.operations.iter_mut().enumerate() {
        let Operation::Set { target, properties } = op else {
            continue;
        };
        let Some(value) = properties.get_mut(n::Source).filter(|v| v.is_array()) else {
            continue;
        };
        let invalid = || format!("{} {}: {}", t.op_label, index + 1, t.patch_error);
        let id = snapshot
            .selection
            .get(*target)
            .filter(|id| snapshot.includes_source(**id))
            .ok_or_else(|| t.no_source.clone())?;
        let Some(Variant::String(source)) = s.dm.borrow().property(*id, n::Source) else {
            return Err(t.no_source.clone());
        };
        let changes = serde_json::from_value(value.take()).map_err(|_| invalid())?;
        *value = serde_json::Value::String(apply(&source, changes).ok_or_else(invalid)?);
    }
    snapshot.preview(s, &plan)?;
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn change(find: &str, replace: &str) -> Change {
        Change {
            find: find.into(),
            replace: replace.into(),
        }
    }
    #[test]
    fn replacements_use_original_offsets_and_keep_unicode_and_crlf() {
        assert_eq!(
            apply(
                "ışık\r\nabc",
                vec![change("abc", "longer"), change("ışık", "abc")]
            )
            .unwrap(),
            "abc\r\nlonger"
        );
    }
    #[test]
    fn ambiguous_missing_and_overlapping_edits_are_rejected() {
        assert!(apply("aaa", vec![change("aa", "b")]).is_none());
        assert!(apply("abc", vec![change("d", "b")]).is_none());
        assert!(apply("abc", vec![change("ab", "x"), change("bc", "z")]).is_none());
    }
}
