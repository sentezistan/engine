//! A conversation checklist is independent of the editor's undoable change proposal.
use crate::config;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Checklist {
    title: String,
    summary: String,
    #[serde(default)]
    todo: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub(super) struct Outline {
    plan: Checklist,
    done: BTreeSet<usize>,
    finalized: bool,
}

#[derive(Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Action {
    UpdatePlan {
        title: String,
        summary: String,
        todo: Vec<String>,
    },
    CompleteTodoItems {
        indices: Vec<usize>,
    },
    FinalizePlan {
        name: String,
        plan: Checklist,
    },
}

impl Action {
    pub fn apply(self, current: &mut Option<Outline>, agent: bool) -> Value {
        let t = &config::ui_text().assistant;
        let error = || json!({"error":t.bad_tool});
        let (plan, finalized) = match self {
            Self::UpdatePlan {
                title,
                summary,
                todo,
            } => (
                Checklist {
                    title,
                    summary,
                    todo,
                },
                false,
            ),
            Self::FinalizePlan { name, mut plan } if !agent => {
                if plan.title.trim().is_empty() {
                    plan.title = name;
                }
                (plan, true)
            }
            Self::CompleteTodoItems { indices } => {
                let Some(outline) = current else {
                    return error();
                };
                if indices.is_empty()
                    || !indices
                        .iter()
                        .all(|i| (1..=outline.plan.todo.len()).contains(i))
                {
                    return error();
                }
                outline.done.extend(indices);
                return json!({"completed":outline.done});
            }
            _ => return error(),
        };
        let m = config::assistant();
        if plan.title.trim().is_empty()
            || plan.title.chars().count() > m.name_limit
            || plan.todo.len() > m.selection_limit
            || plan.todo.iter().any(|s| s.trim().is_empty())
            || plan.summary.len() + plan.todo.iter().map(String::len).sum::<usize>()
                > m.prompt_limit
            || super::task::blocked(&json!(plan).to_string())
        {
            return error();
        }
        let mut next = Outline {
            plan,
            finalized,
            ..Default::default()
        };
        if let Some(old) = current {
            if old.plan.todo == next.plan.todo {
                next.done.clone_from(&old.done);
            }
        }
        let result = json!({"items":next.plan.todo.len(),"finalized":finalized});
        *current = Some(next);
        result
    }
}

impl Outline {
    pub fn show(&self, ui: &mut egui::Ui, can_implement: bool) -> bool {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let mut implement = false;
        let count = self.plan.todo.len();
        let label = if count == 0 {
            t.plan.clone()
        } else {
            format!("{} ({}/{count})", t.plan, self.done.len())
        };
        super::card(ui, |ui| {
            egui::CollapsingHeader::new(label)
                .id_salt("outline")
                .default_open(true)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&self.plan.title).strong()).wrap());
                    egui::ScrollArea::vertical()
                        .id_salt("items")
                        .max_height(m.preview_height)
                        .show(ui, |ui| {
                            if !self.plan.summary.is_empty() {
                                super::markdown::render(ui, &self.plan.summary);
                            }
                            for (index, item) in self.plan.todo.iter().enumerate() {
                                ui.horizontal_top(|ui| {
                                    let mut done = self.done.contains(&(index + 1));
                                    ui.add_enabled(false, egui::Checkbox::without_text(&mut done));
                                    let text = egui::RichText::new(item).size(m.chip_font);
                                    ui.add(
                                        egui::Label::new(if done { text.weak() } else { text })
                                            .wrap(),
                                    );
                                });
                            }
                        });
                    if self.finalized && can_implement {
                        implement =
                            crate::ui::widgets::assistant::pill(ui, &t.implement_plan, true)
                                .clicked();
                    }
                });
        });
        implement
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_plan_reaches_the_next_request_without_mutating_the_scene() {
        use super::super::{context, plan::Snapshot, tools::Command, History};
        let session = crate::session::EditorSession::new();
        let snapshot = Snapshot::new(&session, true);
        let raw = json!({"tool":"finalize_plan","name":"Next","plan":{
            "title":"Next","summary":"Review","todo":["First","Second"]
        }});
        let Command::Outline(action) = serde_json::from_value(raw).unwrap() else {
            panic!("expected checklist")
        };
        let mut history = History::default();
        action.apply(&mut history.outline, false);
        let messages = context::messages(&session, &snapshot, true, &history, "go");
        let data: Value =
            serde_json::from_str(messages.last().unwrap()["content"].as_str().unwrap()).unwrap();
        assert_eq!(data["activePlan"]["plan"]["todo"][1], "Second");
        assert!(snapshot == Snapshot::new(&session, true));
    }

    #[test]
    fn checklist_completion_is_atomic_and_uses_one_based_indices() {
        let mut state = None;
        let plan = Checklist {
            title: "Work".into(),
            summary: "Steps".into(),
            todo: vec!["one".into(), "two".into()],
        };
        let finalize = || Action::FinalizePlan {
            name: "Work".into(),
            plan: plan.clone(),
        };
        assert!(finalize().apply(&mut state, true)["error"].is_string());
        assert!(state.is_none());
        finalize().apply(&mut state, false);
        let complete = |indices| Action::CompleteTodoItems { indices };
        assert!(complete(vec![1, 3]).apply(&mut state, false)["error"].is_string());
        assert!(state.as_ref().unwrap().done.is_empty());
        complete(vec![2, 2]).apply(&mut state, true);
        assert_eq!(state.as_ref().unwrap().done, BTreeSet::from([2]));
        let stored = serde_json::to_value(&state).unwrap();
        assert_eq!(
            serde_json::from_value::<Option<Outline>>(stored).unwrap(),
            state
        );
    }
}
