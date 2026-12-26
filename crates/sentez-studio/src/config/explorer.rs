use serde::Deserialize;

#[derive(Deserialize)]
pub struct ExplorerConfig {
    pub copy_blocked: String,
    pub marquee: Marquee,
    pub indent: f32,
    pub auto_expand_seconds: f32,
    pub auto_scroll_edge: f32,
    pub drop_edge_fraction: f32,
    pub child_order: Vec<String>,
    pub service_order: Vec<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub render_only: Vec<String>,
}

#[derive(serde::Deserialize)]
pub struct Marquee {
    pub color: (u8, u8, u8),
    pub opacity: u8,
    pub stroke: f32,
    pub min_drag: f32,
    pub label: String,
}

embedded_toml!(
    explorer,
    ExplorerConfig,
    "../../../../data/config/studio/explorer.toml"
);
