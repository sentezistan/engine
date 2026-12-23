//! User-visible Studio strings (`data/config/ui_text.toml`), loaded once.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct ScriptEditorText {
    pub find_hint: String,
    pub match_case: String,
    pub previous_match: String,
    pub next_match: String,
    pub no_results: String,
    pub close: String,
    pub replace_hint: String,
    pub replace_all: String,
    pub accept_completion: String,
}

#[derive(Deserialize)]
pub struct UiText {
    pub script_editor: ScriptEditorText,
}

embedded_toml!(ui_text, UiText, "../../../../data/config/ui_text.toml");
