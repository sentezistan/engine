//! Labels, choices and ranges for the Settings > Rendering panel.

use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Choice {
    pub label: String,
    pub choices: Vec<String>,
}

#[derive(Deserialize, Clone)]
pub struct Range {
    pub label: String,
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

#[derive(Deserialize, Clone)]
pub struct Toggle {
    pub label: String,
}

#[derive(Deserialize, Clone)]
pub struct FpsChoice {
    pub label: String,
    pub choices: Vec<u32>,
}

#[derive(Deserialize, Clone)]
pub struct SearchTerms {
    pub studio: Vec<String>,
    pub diagnostics: Vec<String>,
    pub selection: Vec<String>,
    pub rendering: Vec<String>,
}

#[derive(Deserialize, Clone)]
pub struct SettingsLabels {
    pub backup_extension: String,
    pub invalid_step: String,
    pub missing_config: String,
    pub studio_file: String,
    pub search: SearchTerms,
    pub quality: Choice,
    pub msaa: Choice,
    pub shadow_map: Choice,
    pub render_scale: Range,
    pub vsync: Toggle,
    pub dynamic_resolution: Toggle,
    pub max_fps: FpsChoice,
    pub backend: Choice,
}

embedded_toml!(
    settings_labels,
    SettingsLabels,
    "../../../../data/config/studio/settings.toml"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_list_has_auto_and_is_unique() {
        let l = settings_labels();
        for c in [&l.quality, &l.msaa, &l.shadow_map, &l.backend] {
            assert!(c.choices.iter().any(|v| v == "Auto"));
            let mut seen = c.choices.clone();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), c.choices.len());
        }
    }

    #[test]
    fn render_scale_range_is_sane() {
        let r = &settings_labels().render_scale;
        assert!(r.min > 0.0 && r.min < r.max && r.max <= 1.0 && r.step > 0.0);
    }
}
