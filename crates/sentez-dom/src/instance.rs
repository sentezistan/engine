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

/// Content of a loaded file that this build does not support. It is written back on save.
#[derive(Clone, Debug, Default)]
pub struct Preserved {
    /// Child subtrees of unsupported classes, as the saved JSON of each.
    pub nodes: Vec<String>,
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
