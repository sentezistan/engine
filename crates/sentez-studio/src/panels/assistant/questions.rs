//! Questions pause the worker until the user explicitly submits or declines.
use crate::{
    config,
    ui::widgets::assistant::{choice, field, pill},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::mpsc::Sender;

#[derive(Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    AskQuestions { questions: Vec<Question> },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Question {
    question: String,
    #[serde(default)]
    options: Vec<Choice>,
    #[serde(skip)]
    answer: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Choice {
    Text(String),
    Named { label: String },
}

impl Choice {
    fn label(&self) -> &str {
        match self {
            Self::Text(label) | Self::Named { label } => label.trim(),
        }
    }
}

pub(super) struct Form {
    questions: Vec<Question>,
    response: Sender<Value>,
}

impl Form {
    pub fn new(request: Request, response: Sender<Value>) -> Option<Self> {
        let Request::AskQuestions { questions } = request;
        let m = config::assistant();
        if questions.is_empty()
            || questions.len() > m.question_limit
            || questions.iter().any(|q| {
                q.question.trim().is_empty()
                    || q.question.len() > m.log_chars
                    || q.options.len() > m.choice_limit
                    || q.options
                        .iter()
                        .any(|o| o.label().is_empty() || o.label().len() > m.log_chars)
            })
        {
            return None;
        }
        Some(Self {
            questions,
            response,
        })
    }

    fn ready(&self) -> bool {
        self.questions.iter().all(|q| !q.answer.trim().is_empty())
    }

    fn submit(&self, accept: bool) -> bool {
        let result = if accept {
            if !self.ready() {
                return false;
            }
            Value::Array(
                self.questions
                    .iter()
                    .map(|q| json!({"question":q.question,"answer":q.answer.trim()}))
                    .collect(),
            )
        } else {
            json!({"error":config::ui_text().assistant.denied})
        };
        let _ = self.response.send(result);
        true
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let mut submitted = false;
        let c = &config::theme().colors;
        egui::Frame::none()
            .fill(crate::ui::rgb(c.panel_dark))
            .stroke(egui::Stroke::new(1_f32, crate::ui::rgb(c.accent)))
            .rounding(m.inset)
            .inner_margin(m.header_inset)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = m.field_gap;
                ui.label(egui::RichText::new(&t.questions).strong().size(m.chip_font));
                egui::ScrollArea::vertical()
                    .id_salt("questions")
                    .max_height(m.preview_height)
                    .show(ui, |ui| {
                        for (i, q) in self.questions.iter_mut().enumerate() {
                            ui.push_id(i, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&q.question).size(m.chip_font),
                                    )
                                    .wrap(),
                                );
                                for option in &q.options {
                                    let label = option.label();
                                    if choice(ui, label, q.answer == label).clicked() {
                                        q.answer = label.to_owned();
                                    }
                                }
                                field(ui, &mut q.answer, &t.type_answer, false);
                                if let Some((limit, _)) = q.answer.char_indices().nth(m.log_chars) {
                                    q.answer.truncate(limit);
                                }
                                ui.add_space(m.gap);
                            });
                        }
                    });
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled_ui(self.ready(), |ui| pill(ui, &t.send_answers, true))
                        .inner
                        .clicked()
                    {
                        submitted = self.submit(true);
                    } else if pill(ui, &t.deny_tool, false).clicked() {
                        submitted = self.submit(false);
                    }
                });
            });
        submitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answers_are_explicit_and_decline_never_sends_partial_input() {
        for accept in [false, true] {
            let (tx, rx) = std::sync::mpsc::channel();
            let request = serde_json::from_value(json!({"tool":"ask_questions","questions":[
                {"question":"Theme?","options":["Night",{"label":"Day"}]},{"question":"Name?"}
            ]}))
            .unwrap();
            let mut form = Form::new(request, tx).unwrap();
            assert_eq!(form.questions[0].options[1].label(), "Day");
            form.questions[0].answer = "Night".into();
            assert!(!form.submit(true));
            assert!(rx.try_recv().is_err());
            if accept {
                form.questions[1].answer = " Meadow ".into();
            }
            assert!(form.submit(accept));
            let result = rx.recv().unwrap();
            if accept {
                assert_eq!(result[1]["answer"], "Meadow");
            } else {
                assert!(result["error"].is_string());
                assert!(!result.to_string().contains("Night"));
            }
        }
    }
}
