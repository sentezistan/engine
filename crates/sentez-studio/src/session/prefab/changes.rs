//! Propagate source edits only where the copy still has the previous value.
use super::links::{remap, shared_property, Links};
use sentez_dom::{prefab, DataModel, Op};
use sentez_types::{names as n, InstanceId};
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct Index {
    hierarchy: Option<u64>,
    instances: HashMap<InstanceId, Vec<Links>>,
}

impl Index {
    pub(crate) fn invalidate(&mut self) {
        self.hierarchy = None;
        self.instances.clear();
    }

    fn instances(&mut self, dm: &DataModel, asset: InstanceId) -> &[Links] {
        if self.hierarchy != Some(dm.hierarchy_revision()) {
            self.invalidate();
            self.hierarchy = Some(dm.hierarchy_revision());
        }
        self.instances.entry(asset).or_insert_with(|| {
            let [template] = dm.children(asset) else {
                return Vec::new();
            };
            dm.descendants(dm.root())
                .into_iter()
                .filter(|&id| prefab::source(dm, id) == Some(*template))
                .filter_map(|id| Links::read(dm, id).ok())
                .collect()
        })
    }

    pub(crate) fn propagate(&mut self, dm: &mut DataModel, ops: &mut Vec<Op>) {
        if ops.iter().any(|op| matches!(op, Op::SetProperty { name, .. } if name == n::PrefabSource)) {
            self.invalidate();
        }
        let mut recording = false;
        for op in ops.iter() {
            let id = match op {
                Op::SetProperty { id, name, .. } if shared_property(dm, *id, name) => *id,
                Op::Attribute { id, .. } | Op::Tag { id, .. } => *id,
                _ => continue,
            };
            let Some(asset) = dm.find_first_ancestor_which_is_a(id, n::Prefab) else {
                continue;
            };
            for links in self.instances(dm, asset) {
                if let Some(&copy) = links.copies.get(&id) {
                    if !recording {
                        dm.begin_recording();
                        recording = true;
                    }
                    forward(dm, links, copy, op);
                }
            }
        }
        if recording {
            ops.extend(dm.end_recording());
        }
    }
}

fn forward(dm: &mut DataModel, links: &Links, copy: InstanceId, op: &Op) {
    match op {
        Op::SetProperty { name, old, new, .. } => {
            let before = old.as_ref().map(|v| remap(v, &links.copies)).or_else(|| {
                dm.class(copy).and_then(|class| dm.db().default_value(class, name))
            });
            if dm.property(copy, name) == before {
                // Same-class nodes have already passed validation on the source.
                let _ = dm.set_property(copy, name, remap(new, &links.copies));
            }
        }
        Op::Attribute { name, old, new, .. } if dm.attribute(copy, name) == old.as_ref() => {
            dm.set_attribute(copy, name, new.clone());
        }
        Op::Tag { tag, present, .. } => {
            if *present {
                dm.add_tag(copy, tag);
            } else {
                dm.remove_tag(copy, tag);
            }
        }
        _ => {}
    }
}
