//! User-visible Studio strings (`data/config/studio/ui_text.toml`), loaded once.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct ScriptEditorText {
    pub matches: String,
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
pub struct ActionText {
    pub cancel: String,
    pub clear: String,
    pub clear_reference: String,
    pub ok: String,
    pub replace: String,
    pub run: String,
}

#[derive(Clone, Copy)]
pub enum AssetTool {
    Sidebar,
    Back,
    Forward,
    Filter,
    Sort,
    Grid,
    List,
    Details,
    Refresh,
    Import,
    Search,
    Close,
    Folder,
    Library,
}

impl AssetTool {
    pub const COUNT: usize = Self::Library as usize + 1;
}

#[derive(Deserialize)]
pub struct AssetText {
    pub tools: [String; AssetTool::COUNT],
    pub sort: Vec<String>,
    pub types: Vec<String>,
    pub library: String,
    pub builtin: String,
    pub local: String,
    pub details: String,
    pub usage: String,
    pub size: String,
    pub column: Vec<String>,
    pub items: String,
    pub one: String,
    pub selected: String,
    pub clear: String,
    pub no_match: String,
    pub uri: String,
}

#[derive(Deserialize)]
pub struct TagText {
    pub title: String,
    pub hint: String,
    pub add: String,
    pub add_all: String,
    pub remove: String,
    pub add_edit: String,
    pub remove_edit: String,
}

#[derive(Deserialize)]
pub struct ResourceText {
    pub fields: String,
    pub name: String,
    pub add: String,
    pub remove: String,
    pub missing: String,
    pub invalid: String,
    pub defaults: Vec<sentez_types::Variant>,
}

#[derive(Deserialize)]
pub struct PrefabText {
    pub create: String,
    pub instantiate: String,
    pub apply: String,
    pub revert: String,
    pub unpack: String,
    pub source: String,
}

#[derive(Deserialize)]
pub struct ColorPickerText {
    pub title: String,
    pub basic: String,
    pub custom: String,
    pub add: String,
    pub more: String,
    pub sample: String,
    pub hsv: Vec<String>,
    pub rgb: Vec<String>,
    pub hex: String,
    pub ok: String,
    pub cancel: String,
}

#[derive(Deserialize)]
pub struct UiText {
    pub materials: MaterialText,
    pub assistant: AssistantText,
    pub color_picker: ColorPickerText,
    pub prefab: PrefabText,
    pub resource: ResourceText,
    pub tags: TagText,
    pub assets: AssetText,
    pub actions: ActionText,
    pub autosave: AutosaveText,
    pub script_editor: ScriptEditorText,
}

embedded_toml!(
    ui_text,
    UiText,
    "../../../../data/config/studio/ui_text.toml"
);

#[test]
fn embedded_action_labels_and_match_count_are_usable() {
    let text = ui_text();
    let labels = &text.actions;
    for label in [
        &labels.cancel,
        &labels.clear,
        &labels.clear_reference,
        &labels.ok,
        &labels.replace,
        &labels.run,
    ] {
        assert!(!label.trim().is_empty());
    }
    assert_eq!(text.script_editor.matches.matches("{}").count(), 1);
}

#[derive(serde::Deserialize)]
pub struct AssistantText {
    pub providers: String,
    pub back: String,
    pub address: String,
    pub model_title: String,
    pub key_title: String,
    pub discover: String,
    pub ready: String,
    pub settings_hint: String,
    pub apply_settings: String,
    pub saved_settings: String,
    pub unsaved: String,
    pub no_model: String,
    pub missing_key: String,
    pub missing_entry: String,
    pub connection: String,
    pub tls: String,
    pub timeout: String,
    pub curl_missing: String,
    pub unauthorized: String,
    pub route: String,
    pub rate: String,
    pub server: String,
    pub bad_request: String,
    pub history: String,
    pub options: String,
    pub greeting: String,
    pub intro: String,
    pub context: String,
    pub examples: Vec<String>,
    pub choose: String,
    pub custom: String,
    pub remove: String,
    pub blank: String,
    pub profile_name: String,
    pub show_key: String,
    pub hide_key: String,
    pub stream: String,
    pub tree: String,
    pub errors: String,
    pub save_key: String,
    pub load_key: String,
    pub delete_key: String,
    pub vault: String,
    pub vault_error: String,
    pub saved: String,
    pub loaded: String,
    pub deleted: String,
    pub step: String,
    pub multi: String,
    pub limit: String,
    pub privacy_extra: String,
    pub base: String,
    pub model: String,
    pub key: String,
    pub plan: String,
    pub agent: String,
    pub hint: String,
    pub send: String,
    pub cancel: String,
    pub clear: String,
    pub busy: String,
    pub review: String,
    pub apply: String,
    pub discard: String,
    pub undo: String,
    pub done: String,
    pub stale: String,
    pub source: String,
    pub privacy: String,
    pub empty: String,
    pub invalid: String,
    pub bad_provider: String,
    pub failed: String,
    pub blocked: String,
    pub no_source: String,
    pub unavailable: String,
    pub copy: String,
    pub filter_models: String,
    pub provider_options: String,
    pub assistant: String,
    pub too_large: String,
    pub wrong_format: String,
}

#[derive(serde::Deserialize)]
pub struct MaterialText {
    pub title: String,
    pub search: String,
    pub empty: String,
}
