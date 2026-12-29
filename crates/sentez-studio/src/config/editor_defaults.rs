#[derive(serde::Deserialize)]
pub struct EditorDefaults {
    pub idle_repaint_ms: u64,
    pub max_frame_gap_seconds: f32,
    pub layout_file: String,
    pub window_title: String,
    pub recent_limit: usize,
    pub place_file: String,
    pub projects_directory: String,
    #[cfg(not(windows))]
    pub documents_fallback: String,
    pub project_dirs: Vec<String>,
    pub completion_limit: usize,
    pub subsequence_rank: u8,
    pub keyword_rank: u8,
    pub inference_depth: usize,
    pub edit_merge_ms: u64,
    pub undo_steps: usize,
    pub retirement_batch: usize,
    pub insert_height: f32,
    pub autosave_seconds: u64,
    pub autosave_suffix: String,
}

embedded_toml!(
    editor_defaults,
    EditorDefaults,
    "../../../../data/config/studio/editor_defaults.toml"
);

#[test]
fn loads_editor_defaults() {
    let d = editor_defaults();
    assert!(std::path::Path::new(&d.projects_directory)
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_))));
    assert!(d.autosave_seconds > 0 && !d.autosave_suffix.is_empty());
    assert!(d.completion_limit > 0 && d.recent_limit > 0);
    for name in d.project_dirs.iter().chain([&d.place_file, &d.layout_file]) {
        assert_eq!(
            std::path::Path::new(name).file_name(),
            Some(std::ffi::OsStr::new(name))
        );
    }
}
