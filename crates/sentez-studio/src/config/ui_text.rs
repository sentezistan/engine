//! User-visible Studio strings (`data/config/studio/ui_text.toml`), loaded once.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct ScriptEditorText {
    pub find_hint: String,
    pub match_case: String,
    pub whole_word: String,
    pub whole_word_label: String,
    pub previous_match: String,
    pub next_match: String,
    pub no_results: String,
    pub close: String,
    pub replace_hint: String,
    pub replace_all: String,
    pub accept_completion: String,
}

#[derive(Deserialize)]
pub struct AutosaveText {
    pub title: String,
    pub hint: String,
    pub age: String,
    pub restore: String,
    pub original: String,
    pub failed: String,
}

#[derive(Deserialize)]
pub struct UiText {
    pub autosave: AutosaveText,
    pub script_editor: ScriptEditorText,
}

embedded_toml!(
    ui_text,
    UiText,
    "../../../../data/config/studio/ui_text.toml"
);
