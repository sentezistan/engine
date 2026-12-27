use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct SliderSpec {
    pub property: String,
    pub min: f64,
    pub max: f64,
    #[serde(default = "default_step")]
    pub step: f64,
}

impl SliderSpec {
    pub fn snap(&self, value: f64, offset: f64) -> f64 {
        let tick = ((value - self.min) / self.step).round() + offset;
        let raw = self.min + tick * self.step;
        let precision = properties_layout().slider_precision;
        ((raw * precision).round() / precision).clamp(self.min, self.max)
    }
}

fn default_step() -> f64 {
    crate::config::panel_metrics().slider_step
}

#[derive(Deserialize)]
pub struct PropertiesLayout {
    pub slider_precision: f64,
    pub category_order: Vec<String>,
    pub last_category: String,
    pub permission_classes: Vec<String>,
    pub omit: Vec<String>,
    pub omit_by_base: HashMap<String, Vec<String>>,
    pub collapsed: Vec<String>,
    pub hidden: Vec<String>,
    pub priority: HashMap<String, Vec<String>>,
    pub name_column_fraction: f32,
    pub category_override: HashMap<String, String>,
    #[serde(default)]
    pub slider: Vec<SliderSpec>,
}

impl PropertiesLayout {
    pub fn slider(&self, property: &str) -> Option<&SliderSpec> {
        self.slider.iter().find(|s| s.property == property)
    }
}

embedded_toml!(
    properties_layout,
    PropertiesLayout,
    "../../../../data/config/studio/properties.toml"
);
