//! Undo / redo (Studio's ChangeHistoryService).
//!
//! Only reversible primitives are recorded. "Delete" in the editor is a re-parent to nil
//! (instances stay in memory so Undo can restore them); runtime `Destroy` is not undoable.

mod retirement;
use crate::DataModel;
use sentez_types::{InstanceId, Variant};

#[derive(Clone, Debug)]
pub enum Op {
    Attribute {
        id: InstanceId,
        name: String,
        old: Option<Variant>,
        new: Option<Variant>,
    },
    Tag {
        id: InstanceId,
        tag: String,
        present: bool,
    },
    SetProperty {
        id: InstanceId,
        name: String,
        old: Option<Variant>,
        new: Variant,
    },
    SetParent {
        id: InstanceId,
        old: Option<InstanceId>,
        old_index: Option<usize>,
        new: Option<InstanceId>,
    },
}

impl Op {
    fn apply(&self, dm: &mut DataModel, forward: bool) -> Result<(), crate::DomError> {
        match self {
            Op::Attribute { id, name, old, new } => {
                if !dm.exists(*id) {
                    return Err(crate::DomError::Missing(*id));
                }
                dm.set_attribute(*id, name, if forward { new } else { old }.clone())
            }
            Op::Tag { id, tag, present } => {
                if !dm.exists(*id) {
                    return Err(crate::DomError::Missing(*id));
                }
                dm.set_tag(*id, tag, forward == *present)
            }
            Op::SetProperty { id, name, old, new } => match (forward, old) {
                (false, None) => dm.clear_property_raw(*id, name)?,
                (false, Some(old)) => dm.set_property_raw(*id, name, old.clone())?,
                (true, _) => dm.set_property_raw(*id, name, new.clone())?,
            },
            Op::SetParent {
                id,
                old,
                old_index,
                new,
            } => {
                if forward {
                    dm.set_parent_raw(*id, *new)?;
                } else {
                    dm.set_parent_at(*id, *old, *old_index)?;
                }
            }
        }
        Ok(())
    }
}

fn replay(dm: &mut DataModel, ops: &[Op], forward: bool) -> bool {
    let structural = ops.iter().any(|op| match op {
        Op::SetParent { .. } => true,
        Op::SetProperty { name, .. } => name == sentez_types::names::Parent,
        _ => false,
    });
    if !structural {
        for op in ops {
            let id = match op {
                Op::SetProperty { id, name, old, new } => {
                    let value = if forward { Some(new) } else { old.as_ref() };
                    if value.is_some_and(|v| dm.checked_value(*id, name, v.clone(), false).is_err())
                    {
                        return false;
                    }
                    *id
                }
                Op::Tag { id, .. } | Op::Attribute { id, .. } => *id,
                Op::SetParent { .. } => unreachable!(),
            };
            if !dm.exists(id) {
                return false;
            }
        }
    }
    let mut staged = structural.then(|| dm.clone());
    let target = staged.as_mut().unwrap_or(dm);
    let ok = if forward {
        ops.iter().all(|op| op.apply(target, true).is_ok())
    } else {
        ops.iter().rev().all(|op| op.apply(target, false).is_ok())
    };
    if ok {
        if let Some(model) = staged {
            *dm = model;
        }
    }
    ok
}

struct Transaction {
    state: usize,
    label: String,
    ops: Vec<Op>,
    selection: Option<(Vec<InstanceId>, Vec<InstanceId>)>,
}

#[derive(Default)]
pub struct History {
    next: usize,
    saved: usize,
    base: usize,
    retired: std::collections::HashSet<InstanceId>,
    new_retired: usize,
    undo: std::collections::VecDeque<Transaction>,
    redo: Vec<Transaction>,
}

/// Redo branch held aside until an interactive edit commits or is cancelled.
pub struct RedoBranch(Vec<Transaction>);

impl History {
    pub fn suspend_redo(&mut self) -> RedoBranch {
        RedoBranch(std::mem::take(&mut self.redo))
    }

    pub fn restore_redo(&mut self, branch: RedoBranch) {
        self.redo = branch.0;
    }

    fn state(&self) -> usize {
        self.undo.back().map_or(self.base, |t| t.state)
    }

    /// Preserve the state reached by undoing every retained transaction.
    pub fn trim(&mut self, limit: usize) {
        while self.undo.len() > limit {
            let step = self.undo.pop_front().unwrap();
            self.base = step.state;
            self.retire(&step, false);
        }
    }
    pub fn mark_saved(&mut self) {
        self.saved = self.state();
    }
    pub fn is_dirty(&self) -> bool {
        self.saved != self.state()
    }

    /// Pushes a finished recording. Empty recordings are ignored.
    pub fn commit(&mut self, label: impl Into<String>, ops: Vec<Op>) {
        if ops.is_empty() {
            return;
        }
        self.discard_redo();
        self.next += 1;
        self.undo.push_back(Transaction {
            state: self.next,
            label: label.into(),
            ops,
            selection: None,
        });
    }

    pub fn commit_selection(
        &mut self,
        label: &str,
        before: Vec<InstanceId>,
        after: Vec<InstanceId>,
    ) {
        if before != after {
            // Selecting changes no document state, so undone edits stay redoable. Only an undone
            // selection is stale now.
            self.redo.retain(|t| t.selection.is_none());
            self.undo.push_back(Transaction {
                state: self.state(),
                label: label.into(),
                ops: Vec::new(),
                selection: Some((before, after)),
            });
        }
    }

    pub fn selection_target(&self, forward: bool) -> Option<&[InstanceId]> {
        let step = if forward {
            self.redo.last()
        } else {
            self.undo.back()
        }?;
        let (before, after) = step.selection.as_ref()?;
        Some(if forward { after } else { before })
    }

    /// File operations must not invalidate either side of an undoable edit.
    pub fn references_asset(&self, uri: &str) -> bool {
        let matches = |v: &Variant| v.as_str() == Some(uri);
        self.undo
            .iter()
            .chain(&self.redo)
            .flat_map(|t| &t.ops)
            .any(|op| match op {
                Op::SetProperty { old, new, .. } => {
                    matches(new) || old.as_ref().is_some_and(matches)
                }
                _ => false,
            })
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|t| t.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|t| t.label.as_str())
    }

    pub fn undo(&mut self, dm: &mut DataModel) -> bool {
        let Some(t) = self.undo.pop_back() else {
            return false;
        };
        if !replay(dm, &t.ops, false) {
            self.undo.push_back(t);
            return false;
        }
        self.redo.push(t);
        true
    }

    /// Reverts the newest step and forgets it, for a gesture the user abandoned.
    pub fn cancel_last(&mut self, dm: &mut DataModel) -> bool {
        let reverted = self.undo(dm);
        if reverted {
            let step = self.redo.pop().unwrap();
            self.retire(&step, true);
        }
        reverted
    }

    pub fn redo(&mut self, dm: &mut DataModel) -> bool {
        let Some(t) = self.redo.pop() else {
            return false;
        };
        if !replay(dm, &t.ops, true) {
            self.redo.push(t);
            return false;
        }
        self.undo.push_back(t);
        true
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

impl History {
    /// Folds `ops` into the newest transaction (used to merge a drag into one undo step).
    pub fn extend_last(&mut self, ops: Vec<Op>) {
        match self.undo.back_mut() {
            Some(t) => {
                self.next += 1;
                t.state = self.next;
                let same_properties=t.ops.len()==ops.len() && t.ops.iter().zip(&ops).all(|(a,b)| matches!((a,b),
                    (Op::SetProperty{id:i,name:n,..},Op::SetProperty{id:j,name:m,..}) if i==j && n==m
                ));
                if same_properties {
                    for (a, b) in t.ops.iter_mut().zip(ops) {
                        if let (Op::SetProperty { new, .. }, Op::SetProperty { new: value, .. }) =
                            (a, b)
                        {
                            *new = value;
                        }
                    }
                } else {
                    t.ops.extend(ops);
                }
            }
            None => self.commit(sentez_types::text::get("history.edit"), ops),
        }
        self.discard_redo();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trimmed_history_remembers_the_saved_boundary() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let mut h = History::default();
        for i in 0..3 {
            dm.begin_recording();
            dm.set_attribute(dm.root(), "revision", Some(Variant::Int(i)));
            h.commit("attribute", dm.end_recording());
            if i == 0 {
                h.mark_saved();
            }
        }
        h.trim(2);
        assert!(h.undo(&mut dm) && h.undo(&mut dm));
        assert!(!h.can_undo() && !h.is_dirty());
        assert!(h.redo(&mut dm) && h.is_dirty());
    }

    #[test]
    fn explicit_default_pivot_is_reversible() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let model = dm.create("Model").unwrap();
        let pivot = dm.property(model, "WorldPivot").unwrap();
        dm.begin_recording();
        dm.set_property(model, "WorldPivot", pivot).unwrap();
        let mut history = History::default();
        history.commit("pivot", dm.end_recording());
        assert!(history.undo(&mut dm));
        assert!(history.redo(&mut dm));
    }
}
