use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
    pub title: String,
    pub description: String,
    pub playing: String,
    pub reset: String,
    pub group: Vec<Group>,
}

#[derive(Deserialize)]
pub struct Group {
    pub label: String,
    pub service: String,
    pub fields: Vec<Field>,
}

#[derive(Deserialize)]
pub struct Field {
    pub key: String,
    pub label: String,
    pub minimum: Option<f64>,
    pub speed: Option<f64>,
}

embedded_toml!(
    project_settings,
    Settings,
    "../../../../data/config/studio/project_settings.toml"
);
