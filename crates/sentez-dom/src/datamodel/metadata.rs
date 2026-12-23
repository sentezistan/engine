use super::*;

impl DataModel {
    /// Place-level data that is not an Instance (collision group table...); saved with the place.
    pub fn metadata(&self, key: &str) -> Option<&str> {
        self.metadata.get(key).map(String::as_str)
    }

    pub fn set_metadata(&mut self, key: &str, value: Option<String>) {
        self.record_change(Change::Other);
        match value {
            Some(v) => self.metadata.insert(key.to_owned(), v),
            None => self.metadata.remove(key),
        };
    }

    pub fn all_metadata(&self) -> &std::collections::BTreeMap<String, String> {
        &self.metadata
    }
}
