//! Prefab commands are editor transactions. Runtime instantiation only clones the template.
mod changes;
mod links;
#[cfg(test)]
mod tests;

pub(super) use changes::Index;
use links::Links;
use sentez_dom::{prefab, DataModel};
use sentez_types::{names as n, text, InstanceId, Variant};

use super::EditorSession;

pub(crate) enum Command {
    Create,
    Instantiate,
    Apply,
    Revert,
    Unpack,
}

fn invalid_link() -> String {
    text::get("prefab.invalid_link").into()
}

fn connect(dm: &mut DataModel, root: InstanceId, template: InstanceId) -> Result<(), String> {
    // A fresh clone has the exact same preorder. Future updates use references only.
    for (copy, original) in prefab::nodes(dm, root).zip(prefab::nodes(dm, template)) {
        dm.set_property(copy, n::PrefabSource, Variant::Ref(Some(original)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn create(dm: &mut DataModel, root: InstanceId) -> Result<InstanceId, String> {
    prefab::check_tree(dm, root)?;
    if dm.find_first_ancestor_which_is_a(root, n::Prefab).is_some() {
        return Err(invalid_link());
    }
    let storage = dm.get_service(n::ReplicatedStorage).map_err(|e| e.to_string())?;
    let asset = dm.create(n::Prefab).map_err(|e| e.to_string())?;
    let template = dm.clone_instance(root).ok_or_else(invalid_link)?;
    dm.set_property(asset, n::Name, Variant::String(dm.name(root).into()))
        .map_err(|e| e.to_string())?;
    dm.set_parent(template, Some(asset)).map_err(|e| e.to_string())?;
    dm.set_parent(asset, Some(storage)).map_err(|e| e.to_string())?;
    connect(dm, root, template)?;
    Ok(asset)
}

fn instantiate(dm: &mut DataModel, asset: InstanceId) -> Result<InstanceId, String> {
    let workspace = dm.find_service(n::Workspace).ok_or_else(invalid_link)?;
    let template = prefab::template(dm, asset)?;
    let root = dm.clone_instance(template).ok_or_else(invalid_link)?;
    connect(dm, root, template)?;
    dm.set_parent(root, Some(workspace)).map_err(|e| e.to_string())?;
    Ok(root)
}

pub(crate) fn linked_root(dm: &DataModel, id: InstanceId) -> Option<InstanceId> {
    let mut root = id;
    prefab::source(dm, id)?;
    while let Some(parent) = dm.parent(root) {
        if prefab::source(dm, parent).is_none() {
            break;
        }
        root = parent;
    }
    Some(root)
}

impl EditorSession {
    pub(crate) fn prefab_command(&mut self, id: InstanceId, command: Command) {
        if self.is_playing() {
            return;
        }
        let labels = &crate::config::ui_text().prefab;
        let label = match command {
            Command::Create => &labels.create,
            Command::Instantiate => &labels.instantiate,
            Command::Apply => &labels.apply,
            Command::Revert => &labels.revert,
            Command::Unpack => &labels.unpack,
        };
        let result = self.try_edit(label, |dm| -> Result<InstanceId, String> {
            if !dm.is_in_game(id) {
                return Err(invalid_link());
            }
            match command {
                Command::Create => create(dm, id),
                Command::Instantiate => instantiate(dm, id),
                Command::Apply | Command::Revert => {
                    let root = linked_root(dm, id).ok_or_else(invalid_link)?;
                    let links = Links::read(dm, root)?;
                    links.transfer(dm, matches!(command, Command::Apply))?;
                    Ok(root)
                }
                Command::Unpack => {
                    let root = linked_root(dm, id).ok_or_else(invalid_link)?;
                    for child in prefab::nodes(dm, root) {
                        if prefab::source(dm, child).is_some() {
                            dm.set_property(child, n::PrefabSource, Variant::Ref(None))
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(root)
                }
            }
        });
        match result {
            Ok(selected) => self.select(selected, false),
            Err(error) => self.error(error),
        }
    }
}
