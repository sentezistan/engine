use crate::coerce::coerce;
use crate::error::DomError;
use crate::event::DomEvent;
use crate::history::Op;
use crate::instance::Instance;
use crate::services::default_services;
use sentez_reflection::{ClassDb, MemberKind};
use sentez_types::{InstanceId, Variant};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

mod cloning;
mod hierarchy;
mod journal;
mod lookup;
mod metadata;
mod properties;
mod tags;
mod team;
#[cfg(test)]
mod tests;

/// Process-wide so two models that diverge from one clone never share a revision.
static REVISION: AtomicU64 = AtomicU64::new(1);

fn next_revision() -> u64 {
    REVISION.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Property(InstanceId),
    Structure(InstanceId),
    Other,
}

/// What happened to existing instances since a revision, both lists sorted and deduplicated.
#[derive(Debug, PartialEq)]
pub struct Changes {
    pub properties: Vec<InstanceId>,
    pub structure: Vec<InstanceId>,
}

type Result<T> = std::result::Result<T, DomError>;

/// `game`. Cloning a DataModel is how Play mode gets its isolated copy of the place.
#[derive(Clone)]
pub struct DataModel {
    db: Arc<ClassDb>,
    instances: HashMap<InstanceId, Instance>,
    next_id: u64,
    root: InstanceId,
    events: Vec<DomEvent>,
    tag_index: tags::TagIndex,
    revision: u64,
    hierarchy_revision: u64,
    screen_order: HashMap<InstanceId, u64>,
    journal: Vec<(u64, Change)>,
    journal_base: u64,
    journaling: bool,
    recording: Option<Vec<Op>>,
    metadata: std::collections::BTreeMap<String, String>,
}

impl DataModel {
    /// A DataModel with no services at all (used by loaders that bring their own).
    pub fn empty(db: Arc<ClassDb>) -> Self {
        let root = InstanceId(1);
        let revision = next_revision();
        let mut instances = HashMap::new();
        let mut r = Instance::new(root, sentez_types::names::DataModel);
        r.props.insert(
            sentez_types::names::Name.into(),
            Variant::String("Place".into()),
        );
        instances.insert(root, r);
        Self {
            db,
            instances,
            next_id: 2,
            root,
            events: Vec::new(),
            tag_index: Default::default(),
            revision,
            screen_order: HashMap::new(),
            journal: Vec::new(),
            journal_base: revision,
            hierarchy_revision: revision,
            journaling: true,
            recording: None,
            metadata: Default::default(),
        }
    }

    /// A new place containing the services listed in `data/config/engine/default_services.toml`.
    pub fn new(db: Arc<ClassDb>) -> Self {
        let mut dm = Self::empty(db);
        for entry in default_services() {
            let svc = dm.get_service(&entry.class).unwrap_or_else(|_| {
                panic!(
                    "{}",
                    sentez_types::text::get("dom_datamodel.service_class_exists_in",)
                )
            });
            for child in &entry.children {
                if let Ok(c) = dm.create_unchecked(child) {
                    let _ = dm.set_parent_raw(c, Some(svc));
                }
            }
        }
        dm.events.clear();
        dm
    }

    pub fn db(&self) -> &Arc<ClassDb> {
        &self.db
    }
    pub fn root(&self) -> InstanceId {
        self.root
    }
    pub fn exists(&self, id: InstanceId) -> bool {
        self.instances.contains_key(&id)
    }
    /// Includes detached instances such as clipboard roots and unparented script objects.
    pub fn instances(&self) -> impl Iterator<Item = &Instance> {
        self.instances.values()
    }

    pub fn instance(&self, id: InstanceId) -> Option<&Instance> {
        self.instances.get(&id)
    }
    /// Unsupported content kept for `id`; loaders fill it and savers write it back.
    pub fn preserved_mut(&mut self, id: InstanceId) -> Option<&mut crate::Preserved> {
        self.instances.get_mut(&id).map(|i| &mut i.preserved)
    }
    /// The largest saved key that preserved content depends on.
    pub fn max_preserved_key(&self) -> u64 {
        self.instances
            .values()
            .map(|i| i.preserved.max_key.max(i.preserved.key.unwrap_or(0)))
            .max()
            .unwrap_or(0)
    }
    pub fn len(&self) -> usize {
        self.instances.len()
    }
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    // ---- creation / services -------------------------------------------------------------

    // ---- hierarchy -----------------------------------------------------------------------

    // ---- properties ----------------------------------------------------------------------

    // ---- attributes & tags ---------------------------------------------------------------

    // ---- cloning -------------------------------------------------------------------------

    // ---- events & recording --------------------------------------------------------------
}
