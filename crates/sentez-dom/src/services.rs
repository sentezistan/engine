//! Which services a new place contains. Data-driven: edit `data/config/engine/default_services.toml`.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct ServiceEntry {
    pub class: String,
    #[serde(default)]
    pub children: Vec<String>,
    /// Numeric properties set on the service in a new place (Studio's template values).
    #[serde(default)]
    pub props: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
struct File {
    journal_entries_per_instance: usize,
    service: Vec<ServiceEntry>,
}

fn file() -> File {
    let text = include_str!("../../../data/config/engine/default_services.toml");
    toml::from_str::<File>(text).expect("default_services.toml is valid")
}

pub fn default_services() -> Vec<ServiceEntry> {
    file().service
}

pub fn journal_entries_per_instance() -> usize {
    static VALUE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *VALUE.get_or_init(|| file().journal_entries_per_instance)
}

#[cfg(test)]
mod tests {
    use crate::DataModel;
    use sentez_types::Variant;

    #[test]
    fn new_place_lighting_starts_at_studios_clock_time() {
        let dm = DataModel::new(sentez_reflection::embedded());
        let lighting = dm.find_service("Lighting").expect("Lighting exists");
        assert_eq!(
            dm.property(lighting, "ClockTime"),
            Some(Variant::Float(14.0))
        );
    }
}
