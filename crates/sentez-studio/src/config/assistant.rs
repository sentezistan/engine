#[derive(serde::Deserialize)]
pub struct AssistantSettings {
    pub tree_limit: usize,
    pub name_limit: usize,
    pub log_limit: usize,
    pub log_chars: usize,
    pub step_limit: usize,
    pub diff_ms: usize,
    pub timeout_seconds: usize,
    pub response_limit: usize,
    pub request_limit: usize,
    pub operation_limit: usize,
    pub history_limit: usize,
    pub selection_limit: usize,
    pub source_limit: usize,
    pub prompt_limit: usize,
    pub prompt_rows: usize,
    pub preview_height: f32,
    pub windows_no_window: u32,
}

embedded_toml!(
    assistant,
    AssistantSettings,
    "../../../../data/config/studio/assistant.toml"
);
