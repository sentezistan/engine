use serde::Deserialize;

#[derive(Deserialize)]
pub struct PanelSpec {
    pub id: String,
    pub title: String,
    pub spot: String,
    pub size: Option<f32>,
    pub below: Option<String>,
    pub fraction: Option<f32>,
}

#[derive(Deserialize)]
pub struct RecoveryLabels {
    pub title: String,
    pub hint: String,
}

pub fn recovery_labels() -> &'static RecoveryLabels {
    &layout_raw().recovery
}

#[derive(Deserialize)]
pub struct Layout {
    status_bar: bool,
    recovery: RecoveryLabels,
    panel: Vec<PanelSpec>,
}

embedded_toml!(
    layout_raw,
    Layout,
    "../../../../data/config/studio/layout.toml"
);

pub fn status_bar_shown() -> bool {
    layout_raw().status_bar
}

pub fn layout() -> &'static [PanelSpec] {
    &layout_raw().panel
}
