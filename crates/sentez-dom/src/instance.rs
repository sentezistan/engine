use sentez_types::{InstanceId, Variant};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Storage for one object. Behaviour lives in `DataModel`; the class schema in `sentez-reflection`.
#[derive(Clone, Debug)]
pub struct Instance {
    pub id: InstanceId,
    pub class: String,
    pub parent: Option<InstanceId>,
    pub children: Vec<InstanceId>,
    /// Only explicitly assigned values; unset properties fall back to class defaults.
    pub props: HashMap<String, Variant>,
    pub attributes: BTreeMap<String, Variant>,
    pub tags: BTreeSet<String>,
    pub preserved: Preserved,
}

/// A detached subtree with file-local keys, including classes unknown to this build.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PreservedNode {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<InstanceId>,
    pub class: String,
    #[serde(default)]
    pub props: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, Variant>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<PreservedNode>,
}

/// Content of a loaded file that this build does not support. It is written back on save.
#[derive(Clone, Debug, Default)]
pub struct Preserved {
    /// Child subtrees of unsupported classes.
    pub nodes: Vec<PreservedNode>,
    /// Unsupported properties.
    pub props: BTreeMap<String, Variant>,
    /// Saved keys of referenced instances that are inside `nodes`, by property.
    pub refs: BTreeMap<String, u64>,
    /// The key this instance had in its file, so that preserved references stay valid.
    pub key: Option<u64>,
    /// The largest key used inside `nodes`.
    pub max_key: u64,
}

impl Instance {
    pub(crate) fn new(id: InstanceId, class: &str) -> Self {
        let mut props = HashMap::new();
        // Roblox names a fresh instance after its class.
        props.insert(
            sentez_types::names::Name.to_owned(),
            Variant::String(class.to_owned()),
        );
        Self {
            id,
            class: class.to_owned(),
            parent: None,
            children: Vec::new(),
            props,
            attributes: BTreeMap::new(),
            tags: BTreeSet::new(),
            preserved: Preserved::default(),
        }
    }

    pub fn name(&self) -> &str {
        self.props
            .get(sentez_types::names::Name)
            .and_then(Variant::as_str)
            .unwrap_or(&self.class)
    }
}
