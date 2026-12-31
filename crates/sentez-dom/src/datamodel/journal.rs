use super::*;

impl DataModel {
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

    fn journal_start(&self, revision: u64) -> Option<usize> {
        if revision == self.revision {
            return Some(self.journal.len());
        }
        if revision == self.journal_base {
            return Some(0);
        }
        self.journal
            .binary_search_by_key(&revision, |e| e.0)
            .ok()
            .map(|i| i + 1)
    }
    /// Checks structural edits without allocating or sorting the intervening property changes.
    pub fn structure_preserved_since(
        &self,
        revision: u64,
        ignore: impl Fn(InstanceId) -> bool,
    ) -> bool {
        let Some(start) = self.journal_start(revision) else {
            return false;
        };
        self.journal[start..]
            .iter()
            .all(|&(_, change)| match change {
                Change::Property(_) => true,
                Change::Structure(id) => ignore(id),
                Change::Other => false,
            })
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
        let start = self.journal_start(revision)?;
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

    /// Invalidates hierarchy indexes without reacting to movement or attribute writes.
    pub fn hierarchy_revision(&self) -> u64 {
        self.hierarchy_revision
    }

    pub(super) fn record_change(&mut self, change: Change) {
        self.revision = next_revision();
        if matches!(change, Change::Structure(_)) {
            self.hierarchy_revision = self.revision;
        }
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
    pub(super) fn journal_slack(&self) -> usize {
        crate::services::journal_entries_per_instance()
    }

    /// `id` followed by its ancestors, nearest first.
    pub(super) fn lineage(&self, id: InstanceId) -> Vec<InstanceId> {
        std::iter::successors(Some(id), |&at| self.parent(at)).collect()
    }

    pub(super) fn push_event(&mut self, event: DomEvent) {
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
        use sentez_types::names as n;
        match &event {
            DomEvent::ChildAdded { child, .. } if self.class(*child) == Some(n::ScreenGui) => {
                self.screen_order.insert(*child, self.revision);
            }
            DomEvent::PropertyChanged { id, name }
                if name == n::Enabled && self.class(*id) == Some(n::ScreenGui) =>
            {
                if self.property(*id, n::Enabled).and_then(|v| v.as_bool()) == Some(false) {
                    self.screen_order.remove(id);
                } else {
                    self.screen_order.entry(*id).or_insert(self.revision);
                }
            }
            DomEvent::Destroying { id } => {
                self.screen_order.remove(id);
            }
            _ => {}
        }
        self.events.push(event);
    }

    pub(crate) fn screen_order(&self, id: InstanceId) -> u64 {
        self.screen_order.get(&id).copied().unwrap_or_default()
    }

    /// Edit mode has no script consumer. Keep the revision journal for incremental readers.
    pub fn discard_pending_events(&mut self) {
        self.events.clear();
    }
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
