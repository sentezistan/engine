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
    revision: u64,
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
            revision,
            journal: Vec::new(),
            journal_base: revision,
            journaling: true,
            recording: None,
            metadata: Default::default(),
        }
    }

    /// Changes on every tree or property mutation; lets observers skip work while it is unchanged.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Runs `f` without moving the revision, for writes observers of the revision do not care about
    /// (the editor camera mirrored into `Workspace.Camera`). Events are still queued.
    pub fn untracked<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let before = self.revision;
        let was = std::mem::replace(&mut self.journaling, false);
        let out = f(self);
        self.journaling = was;
        self.revision = before;
        out
    }

    /// Properties set on existing instances since `revision`, deduplicated. `None` when the model
    /// is not a descendant of that revision's state or anything else (parenting, creation,
    /// destruction, attributes, tags, place metadata) happened since, so the caller must rescan.
    pub fn property_changes_since(&self, revision: u64) -> Option<Vec<InstanceId>> {
        let changes = self.changes_since(revision)?;
        changes.structure.is_empty().then_some(changes.properties)
    }

    /// Like [`Self::property_changes_since`], but also names the instances that were parented,
    /// unparented or destroyed (their descendants are not listed). `None` when attributes, tags or
    /// place metadata changed, or the journal no longer reaches `revision`.
    pub fn changes_since(&self, revision: u64) -> Option<Changes> {
        if revision == self.revision {
            return Some(Changes {
                properties: Vec::new(),
                structure: Vec::new(),
            });
        }
        let start = if revision == self.journal_base {
            0
        } else {
            self.journal.binary_search_by_key(&revision, |e| e.0).ok()? + 1
        };
        let (mut properties, mut structure) = (Vec::new(), Vec::new());
        for (_, change) in &self.journal[start..] {
            match change {
                Change::Property(id) => properties.push(*id),
                Change::Structure(id) => structure.push(*id),
                Change::Other => return None,
            }
        }
        for ids in [&mut properties, &mut structure] {
            ids.sort_unstable();
            ids.dedup();
        }
        Some(Changes {
            properties,
            structure,
        })
    }

    fn record_change(&mut self, change: Change) {
        self.revision = next_revision();
        if !self.journaling {
            return;
        }
        self.journal.push((self.revision, change));
        let keep = self.instances.len().saturating_mul(self.journal_slack());
        if self.journal.len() > keep {
            let cut = self.journal.len() / 2;
            self.journal_base = self.journal[cut - 1].0;
            self.journal.drain(..cut);
        }
    }

    /// Journal entries kept per instance before the oldest half is dropped.
    fn journal_slack(&self) -> usize {
        crate::services::journal_entries_per_instance()
    }

    /// `id` followed by its ancestors, nearest first.
    fn lineage(&self, id: InstanceId) -> Vec<InstanceId> {
        std::iter::successors(Some(id), |&at| self.parent(at)).collect()
    }

    fn push_event(&mut self, event: DomEvent) {
        let change = match &event {
            DomEvent::PropertyChanged { id, name } if name != sentez_types::names::Parent => {
                Change::Property(*id)
            }
            DomEvent::PropertyChanged { id, .. }
            | DomEvent::AncestryChanged { id, .. }
            | DomEvent::Destroying { id }
            | DomEvent::ChildAdded { child: id, .. }
            | DomEvent::ChildRemoved { child: id, .. } => Change::Structure(*id),
            _ => Change::Other,
        };
        self.record_change(change);
        self.events.push(event);
    }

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

    /// A new place containing the services listed in `data/config/default_services.toml`.
    pub fn new(db: Arc<ClassDb>) -> Self {
        let mut dm = Self::empty(db);
        for entry in default_services() {
            let svc = dm
                .get_service(&entry.class)
                .expect("service class exists in API dump");
            for child in entry.children {
                if let Ok(c) = dm.create_unchecked(&child) {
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
    pub fn instance(&self, id: InstanceId) -> Option<&Instance> {
        self.instances.get(&id)
    }
    pub fn len(&self) -> usize {
        self.instances.len()
    }
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    // ---- creation / services -------------------------------------------------------------

    /// `Instance.new(class)`.
    pub fn create(&mut self, class: &str) -> Result<InstanceId> {
        if self.db.class(class).is_none() {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        if !self.db.is_creatable(class) {
            return Err(DomError::NotCreatable(class.to_owned()));
        }
        self.create_unchecked(class)
    }

    /// Creates any class in the API dump, including services. For loaders and `GetService`.
    pub fn create_unchecked(&mut self, class: &str) -> Result<InstanceId> {
        if self.db.class(class).is_none() {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        let id = InstanceId(self.next_id);
        self.next_id += 1;
        self.instances.insert(id, Instance::new(id, class));
        Ok(id)
    }

    /// `game:GetService(class)`: returns the existing service or creates it under `game`.
    pub fn get_service(&mut self, class: &str) -> Result<InstanceId> {
        if !self.db.is_service(class) {
            return Err(DomError::UnknownClass(class.to_owned()));
        }
        if let Some(id) = self.find_first_child_of_class(self.root, class) {
            return Ok(id);
        }
        let id = self.create_unchecked(class)?;
        self.set_parent_raw(id, Some(self.root))?;
        if let Some(entry) = default_services().into_iter().find(|e| e.class == class) {
            for (name, value) in entry.props {
                let _ = self.set_property(id, &name, Variant::Float(value));
            }
        }
        Ok(id)
    }

    pub fn find_service(&self, class: &str) -> Option<InstanceId> {
        self.find_first_child_of_class(self.root, class)
    }

    // ---- hierarchy -----------------------------------------------------------------------

    pub fn parent(&self, id: InstanceId) -> Option<InstanceId> {
        self.instances.get(&id)?.parent
    }

    pub fn children(&self, id: InstanceId) -> &[InstanceId] {
        self.instances
            .get(&id)
            .map(|i| i.children.as_slice())
            .unwrap_or(&[])
    }

    pub fn descendants(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut out = Vec::new();
        let mut stack: Vec<InstanceId> = self.children(id).iter().rev().copied().collect();
        while let Some(n) = stack.pop() {
            out.push(n);
            stack.extend(self.children(n).iter().rev().copied());
        }
        out
    }

    /// Unique outermost instances, in selection order.
    pub fn selection_roots(&self, ids: &[InstanceId]) -> Vec<InstanceId> {
        let selected: HashSet<_> = ids.iter().copied().collect();
        let mut seen = HashSet::new();
        ids.iter()
            .copied()
            .filter(|&id| {
                self.exists(id)
                    && seen.insert(id)
                    && !std::iter::successors(self.parent(id), |&p| self.parent(p))
                        .any(|p| selected.contains(&p))
            })
            .collect()
    }

    pub fn is_ancestor_of(&self, ancestor: InstanceId, id: InstanceId) -> bool {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if p == ancestor {
                return true;
            }
            cur = self.parent(p);
        }
        false
    }

    pub fn is_descendant_of(&self, id: InstanceId, ancestor: InstanceId) -> bool {
        self.is_ancestor_of(ancestor, id)
    }

    /// Is the instance reachable from `game`?
    pub fn is_in_game(&self, id: InstanceId) -> bool {
        id == self.root || self.is_ancestor_of(self.root, id)
    }

    /// `instance.Parent = parent`, recorded when a recording is open.
    pub fn set_parent(&mut self, id: InstanceId, parent: Option<InstanceId>) -> Result<()> {
        let old = self.parent(id);
        if old == parent {
            return Ok(());
        }
        let old_index = old.and_then(|o| self.children(o).iter().position(|c| *c == id));
        self.set_parent_raw(id, parent)?;
        if let Some(rec) = &mut self.recording {
            rec.push(Op::SetParent {
                id,
                old,
                old_index,
                new: parent,
            });
        }
        Ok(())
    }

    pub(crate) fn set_parent_raw(
        &mut self,
        id: InstanceId,
        parent: Option<InstanceId>,
    ) -> Result<()> {
        self.set_parent_at(id, parent, None)
    }

    /// Re-parents `id`, placing it at `index` among the new siblings (the end when `None`).
    pub(crate) fn set_parent_at(
        &mut self,
        id: InstanceId,
        parent: Option<InstanceId>,
        index: Option<usize>,
    ) -> Result<()> {
        if !self.exists(id) {
            return Err(DomError::Missing(id));
        }
        if let Some(p) = parent {
            if !self.exists(p) {
                return Err(DomError::Missing(p));
            }
            if p == id || self.is_ancestor_of(id, p) {
                return Err(DomError::Cycle(id));
            }
        }
        let old = self.parent(id);
        if old == parent {
            return Ok(());
        }
        if let Some(o) = old {
            if let Some(oi) = self.instances.get_mut(&o) {
                oi.children.retain(|c| *c != id);
            }
            let ancestors = self.lineage(o);
            self.push_event(DomEvent::ChildRemoved {
                parent: o,
                child: id,
                ancestors,
            });
        }
        self.instances.get_mut(&id).expect("checked").parent = parent;
        if let Some(p) = parent {
            let siblings = &mut self.instances.get_mut(&p).expect("checked").children;
            siblings.insert(index.map_or(siblings.len(), |i| i.min(siblings.len())), id);
            let ancestors = self.lineage(p);
            self.push_event(DomEvent::ChildAdded {
                parent: p,
                child: id,
                ancestors,
            });
        }
        self.push_event(DomEvent::AncestryChanged {
            id,
            new_parent: parent,
        });
        self.push_event(DomEvent::PropertyChanged {
            id,
            name: sentez_types::names::Parent.into(),
        });
        Ok(())
    }

    /// `Instance:Destroy()`. Removes the subtree permanently (not undoable).
    pub fn destroy(&mut self, id: InstanceId) {
        if !self.exists(id) || id == self.root {
            return;
        }
        let mut subtree = self.descendants(id);
        subtree.push(id);
        for n in subtree.iter() {
            self.push_event(DomEvent::Destroying { id: *n });
        }
        let _ = self.set_parent_raw(id, None);
        for n in subtree {
            self.instances.remove(&n);
        }
    }

    pub fn find_first_child(
        &self,
        id: InstanceId,
        name: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let direct = self
            .children(id)
            .iter()
            .copied()
            .find(|c| self.name(*c) == name);
        if direct.is_some() || !recursive {
            return direct;
        }
        self.descendants(id)
            .into_iter()
            .find(|c| self.name(*c) == name)
    }

    pub fn find_first_child_of_class(&self, id: InstanceId, class: &str) -> Option<InstanceId> {
        self.children(id)
            .iter()
            .copied()
            .find(|c| self.class(*c) == Some(class))
    }

    pub fn find_first_child_which_is_a(
        &self,
        id: InstanceId,
        class: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let pred = |c: &InstanceId| self.is_a(*c, class);
        if recursive {
            self.descendants(id).into_iter().find(pred)
        } else {
            self.children(id).iter().copied().find(pred)
        }
    }

    pub fn find_first_ancestor(&self, id: InstanceId, name: &str) -> Option<InstanceId> {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if self.name(p) == name {
                return Some(p);
            }
            cur = self.parent(p);
        }
        None
    }

    pub fn find_first_ancestor_which_is_a(
        &self,
        id: InstanceId,
        class: &str,
    ) -> Option<InstanceId> {
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if self.is_a(p, class) {
                return Some(p);
            }
            cur = self.parent(p);
        }
        None
    }

    pub fn class(&self, id: InstanceId) -> Option<&str> {
        self.instances.get(&id).map(|i| i.class.as_str())
    }

    pub fn name(&self, id: InstanceId) -> &str {
        self.instances.get(&id).map(Instance::name).unwrap_or("")
    }

    pub fn is_a(&self, id: InstanceId, class: &str) -> bool {
        self.class(id).is_some_and(|c| self.db.is_a(c, class))
    }

    /// `Instance:GetFullName()`: dotted path excluding `game`.
    pub fn full_name(&self, id: InstanceId) -> String {
        let mut parts = vec![self.name(id).to_owned()];
        let mut cur = self.parent(id);
        while let Some(p) = cur {
            if p == self.root {
                break;
            }
            parts.push(self.name(p).to_owned());
            cur = self.parent(p);
        }
        parts.reverse();
        parts.join(".")
    }

    // ---- properties ----------------------------------------------------------------------

    /// Reads a property: assigned value, else class default. Handles `ClassName` and `Parent`.
    pub fn property(&self, id: InstanceId, name: &str) -> Option<Variant> {
        let inst = self.instances.get(&id)?;
        match name {
            sentez_types::names::ClassName | "className" => {
                return Some(Variant::String(inst.class.clone()))
            }
            sentez_types::names::Parent => return Some(Variant::Ref(inst.parent)),
            _ => {}
        }
        if let Some(v) = crate::virtual_props::get(self, id, name) {
            return Some(v);
        }
        if let Some(v) = inst.props.get(name) {
            return Some(v.clone());
        }
        self.db.default_value(&inst.class, name)
    }

    /// Assigns a property after validating it against the reflection database.
    pub fn set_property(&mut self, id: InstanceId, name: &str, value: Variant) -> Result<()> {
        if name == sentez_types::names::Parent {
            return match value {
                Variant::Ref(p) => self.set_parent(id, p),
                Variant::Nil => self.set_parent(id, None),
                other => Err(DomError::TypeMismatch {
                    prop: sentez_types::names::Parent.into(),
                    expected: sentez_types::names::Instance.into(),
                    got: other.type_name().into(),
                }),
            };
        }
        if let Some((real, v)) = crate::virtual_props::translate_set(self, id, name, &value) {
            return self.set_property(id, real, v);
        }
        let old = self.property(id, name);
        let assigned = self
            .instances
            .get(&id)
            .and_then(|i| i.props.get(name))
            .cloned();
        self.set_property_raw(id, name, value.clone())?;
        if let (Some(old), Some(rec)) = (old, &mut self.recording) {
            let new = self
                .instances
                .get(&id)
                .and_then(|i| i.props.get(name))
                .cloned()
                .unwrap_or(value);
            if old != new {
                rec.push(Op::SetProperty {
                    id,
                    name: name.to_owned(),
                    old: assigned,
                    new,
                });
            }
        }
        Ok(())
    }

    pub(crate) fn set_property_raw(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
    ) -> Result<()> {
        if name == sentez_types::names::Parent {
            return match value {
                Variant::Ref(p) => self.set_parent_raw(id, p),
                _ => Ok(()),
            };
        }
        self.write_value(id, name, value, false)
    }
    pub(crate) fn clear_property_raw(&mut self, id: InstanceId, name: &str) -> Result<()> {
        let inst = self.instances.get_mut(&id).ok_or(DomError::Missing(id))?;
        if inst.props.remove(name).is_some() {
            self.push_event(DomEvent::PropertyChanged {
                id,
                name: name.to_owned(),
            });
        }
        Ok(())
    }
    /// Writes computed properties without granting scripts write access.
    pub fn set_runtime_property(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
    ) -> Result<()> {
        self.write_value(id, name, value, true)
    }
    fn write_value(
        &mut self,
        id: InstanceId,
        name: &str,
        value: Variant,
        internal: bool,
    ) -> Result<()> {
        let class = self.class(id).ok_or(DomError::Missing(id))?.to_owned();
        let (_, member) = self
            .db
            .find_member(&class, name)
            .ok_or_else(|| DomError::UnknownMember(name.to_owned(), class.clone()))?;
        let MemberKind::Property { ty, read_only, .. } = &member.kind else {
            return Err(DomError::UnknownMember(name.to_owned(), class));
        };
        if *read_only && !internal {
            return Err(DomError::ReadOnly(name.to_owned()));
        }
        let value = coerce(name, ty, value)?;
        let inst = self.instances.get_mut(&id).expect("checked");
        if inst.props.get(name) == Some(&value) {
            return Ok(());
        }
        inst.props.insert(name.to_owned(), value);
        self.push_event(DomEvent::PropertyChanged {
            id,
            name: name.to_owned(),
        });
        Ok(())
    }

    // ---- attributes & tags ---------------------------------------------------------------

    pub fn attribute(&self, id: InstanceId, name: &str) -> Option<&Variant> {
        self.instances.get(&id)?.attributes.get(name)
    }

    pub fn set_attribute(&mut self, id: InstanceId, name: &str, value: Option<Variant>) {
        let Some(inst) = self.instances.get_mut(&id) else {
            return;
        };
        let old = inst.attributes.get(name).cloned();
        if old == value {
            return;
        }
        if let Some(rec) = &mut self.recording {
            rec.push(Op::Attribute {
                id,
                name: name.into(),
                old,
                new: value.clone(),
            });
        }
        if let Some(v) = value {
            inst.attributes.insert(name.into(), v);
        } else {
            inst.attributes.remove(name);
        }
        self.push_event(DomEvent::AttributeChanged {
            id,
            name: name.into(),
        });
    }
    pub fn add_tag(&mut self, id: InstanceId, tag: &str) {
        self.set_tag(id, tag, true);
    }
    pub fn remove_tag(&mut self, id: InstanceId, tag: &str) {
        self.set_tag(id, tag, false);
    }
    pub(crate) fn set_tag(&mut self, id: InstanceId, tag: &str, present: bool) {
        let Some(inst) = self.instances.get_mut(&id) else {
            return;
        };
        let changed = if present {
            inst.tags.insert(tag.into())
        } else {
            inst.tags.remove(tag)
        };
        if changed {
            if let Some(rec) = &mut self.recording {
                rec.push(Op::Tag {
                    id,
                    tag: tag.into(),
                    present,
                });
            }
            self.push_event(DomEvent::TagChanged {
                id,
                tag: tag.into(),
                present,
            });
        }
    }
    pub fn has_tag(&self, id: InstanceId, tag: &str) -> bool {
        self.instances
            .get(&id)
            .is_some_and(|i| i.tags.contains(tag))
    }
    /// `CollectionService:GetTagged(tag)`.
    pub fn tagged(&self, tag: &str) -> Vec<InstanceId> {
        let mut v: Vec<_> = self
            .instances
            .values()
            .filter(|i| i.tags.contains(tag) && self.is_descendant_of(i.id, self.root()))
            .map(|i| i.id)
            .collect();
        v.sort();
        v
    }

    // ---- cloning -------------------------------------------------------------------------

    /// `Instance:Clone()`. Returns `None` if the instance (or root of the clone) is not Archivable.
    pub fn clone_instance(&mut self, id: InstanceId) -> Option<InstanceId> {
        self.clone_forest(&[id]).ok()?.pop()
    }

    /// Clone disjoint roots together. References outside the copied forest keep their targets.
    pub fn clone_forest(
        &mut self,
        roots: &[InstanceId],
    ) -> std::result::Result<Vec<InstanceId>, InstanceId> {
        for &id in roots {
            if !self.exists(id) || !self.is_archivable(id) {
                return Err(id);
            }
        }
        let mut map = HashMap::new();
        let copies = roots
            .iter()
            .map(|&id| self.clone_rec(id, &mut map).ok_or(id))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for &new in map.values() {
            if let Some(inst) = self.instances.get_mut(&new) {
                for v in inst.props.values_mut() {
                    if let Variant::Ref(Some(r)) = v {
                        if let Some(n) = map.get(r) {
                            *r = *n;
                        }
                    }
                }
            }
        }
        Ok(copies)
    }

    pub fn is_archivable(&self, id: InstanceId) -> bool {
        self.property(id, sentez_types::names::Archivable)
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    fn clone_rec(
        &mut self,
        id: InstanceId,
        map: &mut HashMap<InstanceId, InstanceId>,
    ) -> Option<InstanceId> {
        let src = self.instances.get(&id)?.clone();
        let new_id = InstanceId(self.next_id);
        self.next_id += 1;
        let mut copy = Instance::new(new_id, &src.class);
        copy.props = src.props;
        copy.attributes = src.attributes;
        copy.tags = src.tags;
        self.instances.insert(new_id, copy);
        map.insert(id, new_id);
        for child in src.children {
            if !self.is_archivable(child) {
                continue;
            }
            if let Some(c) = self.clone_rec(child, map) {
                let _ = self.set_parent_raw(c, Some(new_id));
            }
        }
        Some(new_id)
    }

    // ---- events & recording --------------------------------------------------------------

    pub fn drain_events(&mut self) -> Vec<DomEvent> {
        std::mem::take(&mut self.events)
    }

    /// Starts collecting reversible ops from `set_property` / `set_parent`.
    pub fn begin_recording(&mut self) {
        self.recording = Some(Vec::new());
    }

    pub fn end_recording(&mut self) -> Vec<Op> {
        self.recording.take().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn revision_moves_on_mutation_and_not_on_reads_or_untracked_writes() {
        let mut dm = dm();
        let ws = dm.find_service("Workspace").unwrap();
        let r0 = dm.revision();
        let _ = dm.property(ws, "Name");
        assert_eq!(dm.revision(), r0);
        let part = dm.create("Part").unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        let r1 = dm.revision();
        assert_ne!(r1, r0);
        dm.untracked(|d| {
            d.set_property(part, "Name", sentez_types::Variant::String("x".into()))
                .unwrap()
        });
        assert_eq!(dm.revision(), r1);
        let copy = dm.clone();
        dm.set_property(part, "Name", sentez_types::Variant::String("y".into()))
            .unwrap();
        assert_ne!(dm.revision(), copy.revision());
    }

    use super::*;
    use crate::History;

    fn dm() -> DataModel {
        DataModel::new(sentez_reflection::embedded())
    }

    #[test]
    fn child_events_record_the_ancestor_chain_of_the_moment() {
        use crate::DomEvent;
        let mut dm = dm();
        let ws = dm.find_service("Workspace").unwrap();
        let root = dm.parent(ws).unwrap();
        let a = dm.create("Folder").unwrap();
        let b = dm.create("Folder").unwrap();
        let child = dm.create("Part").unwrap();
        dm.set_parent(a, Some(ws)).unwrap();
        dm.set_parent(b, Some(root)).unwrap();
        dm.drain_events();
        dm.set_parent(child, Some(a)).unwrap();
        dm.set_parent(a, Some(b)).unwrap();
        let chains: Vec<_> = dm
            .drain_events()
            .into_iter()
            .filter_map(|e| match e {
                DomEvent::ChildAdded {
                    child: c,
                    ancestors,
                    ..
                } if c == child => Some(("add", ancestors)),
                DomEvent::ChildRemoved {
                    child: c,
                    ancestors,
                    ..
                } if c == a => Some(("remove", ancestors)),
                _ => None,
            })
            .collect();
        assert_eq!(chains[0], ("add", vec![a, ws, root]));
        assert_eq!(chains[1], ("remove", vec![ws, root]));
    }

    #[test]
    fn default_place_has_workspace() {
        let mut d = dm();
        let ws = d.get_service("Workspace").unwrap();
        assert_eq!(d.parent(ws), Some(d.root()));
        assert!(d.find_service("StarterPlayer").is_some());
    }

    #[test]
    fn create_parent_and_find() {
        let mut d = dm();
        let ws = d.get_service("Workspace").unwrap();
        let p = d.create("Part").unwrap();
        d.set_property(p, "Name", Variant::String("Brick".into()))
            .unwrap();
        d.set_parent(p, Some(ws)).unwrap();
        assert_eq!(d.find_first_child(ws, "Brick", false), Some(p));
        assert_eq!(d.full_name(p), "Workspace.Brick");
        assert!(d.create("Workspace").is_err());
    }

    #[test]
    fn type_errors_and_read_only() {
        let mut d = dm();
        let p = d.create("Part").unwrap();
        assert!(d
            .set_property(p, "Anchored", Variant::String("x".into()))
            .is_err());
        assert!(d
            .set_property(p, "ClassName", Variant::String("x".into()))
            .is_err());
        assert!(d.set_property(p, "Anchored", Variant::Bool(true)).is_ok());
    }

    #[test]
    fn undo_redo_roundtrip() {
        let mut d = dm();
        let mut h = History::default();
        let p = d.create("Part").unwrap();
        d.begin_recording();
        d.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
        h.commit("Anchor", d.end_recording());
        assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(true)));
        h.undo(&mut d);
        assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(false)));
        h.redo(&mut d);
        assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(true)));
    }

    #[test]
    fn clone_is_deep_and_cycles_rejected() {
        let mut d = dm();
        let m = d.create("Model").unwrap();
        let p = d.create("Part").unwrap();
        d.set_parent(p, Some(m)).unwrap();
        let c = d.clone_instance(m).unwrap();
        assert_ne!(c, m);
        assert_eq!(d.children(c).len(), 1);
        assert!(d.set_parent(m, Some(p)).is_err());
    }

    #[test]
    fn property_journal_reports_sets_and_gives_up_on_anything_else() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service("Workspace").unwrap();
        let a = dm.create("Part").unwrap();
        let b = dm.create("Part").unwrap();
        dm.set_parent(a, Some(ws)).unwrap();
        dm.set_parent(b, Some(ws)).unwrap();
        let from = dm.revision();
        assert_eq!(dm.property_changes_since(from), Some(vec![]));
        dm.set_property(b, "Anchored", Variant::Bool(true)).unwrap();
        dm.set_property(a, "Anchored", Variant::Bool(true)).unwrap();
        dm.set_property(b, "Transparency", Variant::Float(0.5))
            .unwrap();
        let mut want = vec![a, b];
        want.sort_unstable();
        assert_eq!(dm.property_changes_since(from), Some(want));
        let copy = dm.clone();
        assert!(copy.property_changes_since(from).is_some());
        dm.untracked(|dm| {
            dm.set_property(a, "Transparency", Variant::Float(0.2))
                .unwrap()
        });
        assert_eq!(dm.property_changes_since(dm.revision()), Some(vec![]));
        let mid = dm.revision();
        dm.set_attribute(a, "k", Some(Variant::Float(1.0)));
        assert_eq!(dm.property_changes_since(from), None);
        assert_eq!(dm.property_changes_since(mid), None);
        assert_eq!(dm.property_changes_since(u64::MAX), None);
        let later = dm.revision();
        dm.set_parent(a, None).unwrap();
        assert_eq!(dm.property_changes_since(later), None);
        assert_eq!(
            dm.changes_since(later),
            Some(Changes {
                properties: vec![],
                structure: vec![a]
            })
        );
    }

    #[test]
    fn property_journal_forgets_old_revisions_instead_of_growing() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service("Workspace").unwrap();
        let a = dm.create("Part").unwrap();
        dm.set_parent(a, Some(ws)).unwrap();
        let from = dm.revision();
        for i in 0..2000 {
            dm.set_property(a, "Transparency", Variant::Float(f64::from(i % 7) / 10.0))
                .unwrap();
        }
        assert_eq!(dm.property_changes_since(from), None);
        let recent = dm.revision();
        dm.set_property(a, "Anchored", Variant::Bool(true)).unwrap();
        assert_eq!(dm.property_changes_since(recent), Some(vec![a]));
    }
}
