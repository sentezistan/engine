use super::*;

fn children(dm: &DataModel, parent: InstanceId, manifest: &Manifest) -> Result<BTreeMap<String, InstanceId>, String> {
    let mut modules = BTreeMap::new();
    for &id in dm.children(parent) {
        let name = dm.name(id);
        if !dm.is_a(id, n::ModuleScript)
            || !manifest.modules.contains_key(name)
            || modules.insert(name.to_owned(), id).is_some()
        {
            return Err(text::fill("package.unsafe_update", &[&manifest.name]));
        }
    }
    Ok(modules)
}

fn write(dm: &mut DataModel, id: InstanceId, key: &str, value: &str) -> Result<(), String> {
    dm.set_property(id, key, Variant::String(value.to_owned())).map_err(|e| e.to_string())
}

fn create(dm: &mut DataModel, parent: InstanceId, class: &str, name: &str) -> Result<InstanceId, String> {
    let id = dm.create_unchecked(class).map_err(|e| e.to_string())?;
    write(dm, id, n::Name, name)?;
    dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    Ok(id)
}

/// Call inside a Studio transaction. Existing modules retain their IDs on update.
pub fn install(dm: &mut DataModel, batch: &[Manifest]) -> Result<(), String> {
    let installed = graph::plan(dm, batch)?;
    let storage = dm.get_service(n::ReplicatedStorage).map_err(|e| e.to_string())?;
    let mut prepared = Vec::with_capacity(batch.len());
    for manifest in batch {
        let existing = installed.get(&manifest.name).map(|p| p.id);
        if dm.children(storage).iter().any(|&id| {
            Some(id) != existing && dm.name(id) == manifest.name
        }) {
            return Err(text::fill("package.conflict", &[&manifest.name]));
        }
        let modules = existing.map(|id| children(dm, id, manifest)).transpose()?.unwrap_or_default();
        let deps = serde_json::to_string(&manifest.dependencies).map_err(|e| e.to_string())?;
        prepared.push((manifest, existing, modules, deps));
    }
    for (manifest, existing, modules, deps) in prepared {
        let root = match existing {
            Some(id) => id,
            None => create(dm, storage, n::Package, &manifest.name)?,
        };
        write(dm, root, n::PackageVersion, &manifest.version)?;
        write(dm, root, n::PackageDependencies, &deps)?;
        for (name, source) in &manifest.modules {
            let id = match modules.get(name) {
                Some(&id) => id,
                None => create(dm, root, n::ModuleScript, name)?,
            };
            write(dm, id, n::Source, source)?;
        }
    }
    Ok(())
}

pub fn remove(dm: &mut DataModel, name: &str) -> Result<(), String> {
    let mut list = inventory(dm)?;
    let package = list.remove(name).ok_or_else(|| invalid(name))?;
    graph::check(&list)?;
    let owned: std::collections::HashSet<_> = std::iter::once(package.id)
        .chain(dm.descendants(package.id)).collect();
    for id in dm.descendants(dm.root()) {
        if !owned.contains(&id) && dm.instance(id).is_some_and(|node| {
            node.props.values().any(|v| matches!(v, Variant::Ref(Some(key)) if owned.contains(key)))
        }) {
            return Err(text::fill("package.referenced", &[&name]));
        }
    }
    dm.set_parent(package.id, None).map_err(|e| e.to_string())
}
