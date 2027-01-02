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
    pub caption_separator: String,
    pub protocols: Vec<String>,
    pub protocol: String,
    pub use_provider: String,
    pub add_custom: String,
    pub changes_saved: String,
    pub loading_models: String,
    pub no_results: String,
    pub missing_parent: String,
    pub bad_id: String,
    pub bad_class: String,
    pub bad_target: String,
    pub bad_value: String,
    pub bad_ref: String,
    pub bad_parent: String,
    pub op_label: String,
    pub fix_script: String,
    pub fix_output: String,
    pub analyze_script: String,
    pub analyze_output: String,
    pub analyze_selection: String,
    pub disable_stream: String,
    pub patch_error: String,
    pub duplicate_profile: String,
    pub search_objects: String,
    pub search_scripts: String,
    pub share_matches: String,
    pub inspect_tool: String,
    pub test_connection: String,
    pub test_hint: String,
    pub test_prompt: String,
    pub connected: String,
    pub edit_prompt: String,
    pub copied: String,
    pub select_text: String,
    pub raw_close: String,
    pub example_conversation: [String; 2],
    pub retry: String,
    pub branch: String,
    pub cancel_edit: String,
    pub tools: String,
    pub allow_tool: String,
    pub deny_tool: String,
    pub play_tool: String,
    pub read_tool: String,
    pub api_tool: String,
    pub denied: String,
    pub bad_tool: String,
    pub save_error: String,
    pub implement_plan: String,
    pub implement_prompt: String,
    pub questions: String,
    pub type_answer: String,
    pub send_answers: String,
    pub tool_wait: String,
    pub tool_completed: String,
    pub tool_declined: String,
    pub tool_failed: String,
    pub attach_files: String,
    pub detach_file: String,
    pub loading_files: String,
    pub file_error: String,
    pub context_title: String,
    pub context_estimate: String,
    pub context_empty: String,
    pub context_full: String,
    pub context_system: String,
    pub context_messages: String,
    pub context_used: String,
    pub context_left: String,
    pub context_removed: String,
    pub context_compacted: String,
    pub context_draft: String,
    pub agent_hint: String,
    pub plan_hint: String,
    pub code_label: String,
    pub rename_chat: String,
    pub search_chats: String,
    pub archive_note: String,
    pub add_endpoint: String,
    pub active: String,
    pub advanced: String,
    pub unsupported_asset: String,
    pub no_script: String,
    pub share_output: String,
    pub play_note: String,
    pub auto: String,
    pub key_placeholder: String,
    pub not_configured: String,
    pub tool_limit: String,
    pub copy_code: String,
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
    pub greeting: String,
    pub quick: String,
    pub review_pending: String,
    pub prompts: Vec<String>,
    pub examples: Vec<String>,
    pub choose: String,
    pub custom: String,
    pub remove: String,
    pub blank: String,
    pub compatible: String,
    pub remove_provider: String,
    pub forget: String,
    pub forgotten: String,
    pub confirm: String,
    pub profile_name: String,
    pub show_key: String,
    pub hide_key: String,
    pub vault: String,
    pub vault_error: String,
    pub step: String,
    pub limit: String,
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
