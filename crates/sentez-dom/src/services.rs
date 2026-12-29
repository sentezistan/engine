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

static DEFAULTS: std::sync::LazyLock<File> = std::sync::LazyLock::new(|| {
    let text = include_str!("../../../data/config/engine/default_services.toml");
    toml::from_str::<File>(text).expect("default_services.toml is valid")
});

pub fn default_services() -> &'static [ServiceEntry] {
    &DEFAULTS.service
}

pub fn journal_entries_per_instance() -> usize {
    DEFAULTS.journal_entries_per_instance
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
