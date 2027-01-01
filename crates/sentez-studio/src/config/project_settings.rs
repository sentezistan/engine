use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
    pub title: String,
    pub description: String,
    pub playing: String,
    pub reset: String,
    pub actions: Actions,
    pub packages: Packages,
    pub group: Vec<Group>,
}

#[derive(Deserialize)]
pub struct Packages {
    pub title: String,
    pub dependency: String,
    pub choose: String,
    pub extension: String,
    pub limit_bytes: u64,
    pub install: String,
    pub remove: String,
    pub confirm: String,
    pub cancel: String,
    pub empty: String,
    pub review: String,
    pub close: String,
    pub done: String,
}

impl Packages {
    pub fn requirement(&self, name: &str, range: &str) -> String {
        self.dependency.replace("{name}", name).replace("{range}", range)
    }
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
