use crate::ProjectError;
use sentez_dom::DataModel;
use sentez_reflection::ClassDb;
use sentez_types::{InstanceId, Variant};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use tempfile::NamedTempFile;

mod read;
mod serialize;
#[cfg(test)]
mod tests;
mod write;

pub use read::from_json;
pub use read::import_model;
pub use read::load;
pub use serialize::retains_source;
pub use serialize::selection_to_json;
pub use serialize::to_json;
use write::readable;
pub use write::save;
pub use write::save_selection;

pub const FORMAT: &str = "sentez-engine-place";
pub const VERSION: u32 = 1;
pub const MODEL_FORMAT: &str = "sentez-engine-model";

#[derive(Serialize, Deserialize)]
struct PlaceFile {
    format: String,
    version: u32,
    api_version: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    metadata: BTreeMap<String, String>,
    children: Vec<Node>,
}

#[derive(Serialize, Deserialize)]
struct Node {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key: Option<InstanceId>,
    class: String,
    #[serde(default)]
    props: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    attributes: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    children: Vec<Node>,
}

type Keys = BTreeMap<InstanceId, InstanceId>;

#[derive(Default)]
struct Links {
    /// Set once unsupported content has been preserved.
    kept: bool,
    keys: Keys,
    pending: Vec<(InstanceId, String, InstanceId)>,
}
