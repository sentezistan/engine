use sentez_types::InstanceId;
use std::sync::Arc;

/// Something that happened to the tree. Consumers (Luau signals, editor panels,
/// replication) translate these into their own notifications.
#[derive(Clone, Debug, PartialEq)]
pub enum DomEvent {
    TeamChanged {
        player: InstanceId,
        old: Option<InstanceId>,
        new: Option<InstanceId>,
    },
    DetachedTagChanged {
        id: InstanceId,
    },
    /// Membership in a tag collection under the root changed.
    TagChanged {
        id: InstanceId,
        tag: String,
        present: bool,
    },
    /// `ancestors` is `parent` followed by its ancestors as they were when the change happened.
    ChildAdded {
        parent: InstanceId,
        child: InstanceId,
        ancestors: Vec<InstanceId>,
        /// `child` followed by its descendants as they were when the change happened.
        subtree: Arc<[InstanceId]>,
    },
    /// `ancestors` is `parent` followed by its ancestors as they were when the change happened.
    ChildRemoved {
        parent: InstanceId,
        child: InstanceId,
        ancestors: Vec<InstanceId>,
        subtree: Arc<[InstanceId]>,
    },
    /// `new_parent` is where `id` ended up (its own parent, not a descendant's).
    AncestryChanged {
        id: InstanceId,
        new_parent: Option<InstanceId>,
        subtree: Arc<[InstanceId]>,
    },
    PropertyChanged {
        id: InstanceId,
        name: String,
    },
    AttributeChanged {
        id: InstanceId,
        name: String,
    },
    Destroying {
        id: InstanceId,
    },
}
