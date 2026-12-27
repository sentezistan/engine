#[derive(serde::Deserialize)]
pub struct PanelMetrics {
    pub pop_out_label: String,
    pub top_row_gap: f32,
    pub top_row_width: f32,
    pub command_history_limit: usize,
    pub command_reserved_width: f32,
    pub command_min_width: f32,
    pub slider_step: f64,
    pub path_width: f32,
    pub dock_size: f32,
    pub dock_min: f32,
    pub dock_max: f32,
    pub dock_fraction: f32,
    pub detached_scale_divisor: f32,
    pub asset_row_height: f32,
    pub asset_caption_height: f32,
    pub asset_radius: f32,
    pub thumbnail_inset: f32,
    pub asset_label_padding: f32,
    pub caption_baseline: f32,
    pub sidebar_fraction: f32,
    pub details_fraction: f32,
    pub asset_reserved_width: f32,
    pub asset_search_width: f32,
    pub asset_list_height: f32,
    pub explorer_scroll_step: f32,
    pub insert_recommended: String,
    pub insert_suggestions: std::collections::BTreeMap<String, Vec<String>>,
    pub insert_min_height: f32,
    pub insert_reserved: f32,
    pub insert_width: f32,
    pub insert_list_height: f32,
    pub insert_margin: f32,
    pub insert_gap: f32,
    pub insert_header_height: f32,
    pub insert_edge_gap: f32,
    pub explorer_end_inset: f32,
    pub output_control_height: f32,
    pub output_button_size: f32,
    pub output_search_width: f32,
    pub output_gap: f32,
    pub whole_component_step: f64,
    pub scale_step: f64,
    pub float_step: f64,
    pub scrub_rounding_factor: f64,
    pub editor_inset: f32,
    pub integer_step: f64,
    pub picker_button_width: f32,
    pub component_text_x: f32,
    pub clear_reserved_width: f32,
    pub clear_button_size: f32,
    pub settings_item_gap: f32,
    pub settings_row_gap: f32,
    pub settings_section_gap: f32,
    pub shortcut_list_height: f32,
    pub shortcut_label_width: f32,
    pub shortcut_row_height: f32,
    pub shortcut_input_width: f32,
    pub preference_speed: f64,
    pub preference_min: f32,
    pub preference_max: f32,
}

embedded_toml!(
    panel_metrics,
    PanelMetrics,
    "../../../../data/config/studio/panel_metrics.toml"
);

#[test]
fn loads_panel_metrics() {
    let p = panel_metrics();
    assert!((p.dock_min..=p.dock_max).contains(&p.dock_fraction));
    assert!(p.detached_scale_divisor > 0.0 && p.scrub_rounding_factor > 0.0);
    assert!(p.sidebar_fraction + p.details_fraction < 1.0);
}
