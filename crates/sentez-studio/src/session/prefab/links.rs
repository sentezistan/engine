use super::{invalid_link, prefab, DataModel, InstanceId, Variant};
use sentez_types::{names as n, text};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Mapping = BTreeMap<InstanceId, InstanceId>;

pub(super) struct Links {
    pub(super) copies: Mapping,
    root: InstanceId,
}

pub(super) fn shared_property(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    // Placement in world space belongs to the scene. Attachment offsets are local.
    match name {
        n::PrefabSource | n::Parent | n::WorldPivot => false,
        n::CFrame => !dm.is_a(id, n::BasePart),
        _ => true,
    }
}

pub(super) fn remap(value: &Variant, map: &Mapping) -> Variant {
    match value {
        Variant::Ref(Some(id)) => Variant::Ref(Some(*map.get(id).unwrap_or(id))),
        other => other.clone(),
    }
}

impl Links {
    pub(super) fn read(dm: &DataModel, root: InstanceId) -> Result<Self, String> {
        let template = prefab::source(dm, root).ok_or_else(invalid_link)?;
        let asset = dm.parent(template).ok_or_else(invalid_link)?;
        if !dm.is_in_game(asset) || prefab::template(dm, asset)? != template {
            return Err(invalid_link());
        }
        let mut copies = Mapping::new();
        for id in prefab::nodes(dm, root) {
            let Some(source) = prefab::source(dm, id) else {
                continue;
            };
            if dm.class(source) != dm.class(id)
                || copies.insert(source, id).is_some()
                || (id != root && dm.parent(source).and_then(|p| copies.get(&p).copied()) != dm.parent(id))
            {
                return Err(invalid_link());
            }
        }
        if copies.len() != dm.descendants(template).len() + 1 {
            return Err(invalid_link());
        }
        Ok(Self { copies, root })
    }

    pub(super) fn transfer(&self, dm: &mut DataModel, apply: bool) -> Result<(), String> {
        let reverse: Mapping;
        let map = if apply {
            reverse = self.copies.iter().map(|(&a, &b)| (b, a)).collect();
            &reverse
        } else {
            &self.copies
        };
        for (&from, &to) in map {
            let a = dm.instance(from).ok_or_else(invalid_link)?;
            let b = dm.instance(to).ok_or_else(invalid_link)?;
            let properties: BTreeSet<_> = a.props.keys().chain(b.props.keys()).cloned().collect();
            let attributes: BTreeSet<_> = a.attributes.keys().chain(b.attributes.keys()).cloned().collect();
            let tags: Vec<_> = a.tags.symmetric_difference(&b.tags).cloned().collect();
            for key in properties {
                if !shared_property(dm, from, &key) {
                    continue;
                }
                let Some(value) = dm.property(from, &key) else {
                    continue;
                };
                if let Variant::Ref(Some(target)) = &value {
                    if apply && !map.contains_key(target) && dm.is_descendant_of(*target, self.root) {
                        return Err(text::get("prefab.local_reference").into());
                    }
                }
                let value = remap(&value, map);
                if dm.property(to, &key).as_ref() != Some(&value) {
                    dm.set_property(to, &key, value).map_err(|e| e.to_string())?;
                }
            }
            for key in attributes {
                let value = dm.attribute(from, &key).cloned();
                dm.set_attribute(to, &key, value);
            }
            for tag in tags {
                if dm.has_tag(from, &tag) {
                    dm.add_tag(to, &tag);
                } else {
                    dm.remove_tag(to, &tag);
                }
            }
        }
        Ok(())
    }
}
