use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
    pub title: String,
    pub description: String,
    pub playing: String,
    pub reset: String,
    pub actions: Actions,
    pub group: Vec<Group>,
}

#[derive(Deserialize)]
pub struct Actions {
    pub title: String,
    pub description: String,
    pub initial: String,
    pub context: String,
    pub action: String,
    pub button: String,
    pub disabled: String,
    pub add: String,
    pub replace: String,
    pub remove: String,
    pub history: String,
    pub empty: String,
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
