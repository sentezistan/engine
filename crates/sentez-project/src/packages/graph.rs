use super::*;
use std::collections::{BTreeSet, VecDeque};

/// Validate the final graph as a whole so file selection order never matters.
pub(super) fn check(inventory: &Inventory) -> Result<(), String> {
    let mut remaining = BTreeMap::new();
    let mut users: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut ready = VecDeque::new();
    for (name, package) in inventory {
        for (dependency, requirement) in &package.dependencies {
            let range = VersionReq::parse(requirement)
                .map_err(|_| text::fill("package.version", &[dependency]))?;
            if !inventory.get(dependency).is_some_and(|p| range.matches(&p.version)) {
                return Err(text::fill("package.missing", &[name, dependency, requirement]));
            }
            users.entry(dependency).or_default().push(name);
        }
        if package.dependencies.is_empty() {
            ready.push_back(name.as_str());
        }
        remaining.insert(name.as_str(), package.dependencies.len());
    }
    while let Some(name) = ready.pop_front() {
        for &user in users.get(name).into_iter().flatten() {
            let count = remaining.get_mut(user).expect("known package");
            *count -= 1;
            if *count == 0 {
                ready.push_back(user);
            }
        }
    }
    if let Some((name, _)) = remaining.iter().find(|(_, count)| **count != 0) {
        return Err(text::fill("package.cycle", &[name]));
    }
    Ok(())
}

pub(super) fn plan(dm: &DataModel, batch: &[Manifest]) -> Result<Inventory, String> {
    let installed = inventory(dm)?;
    let mut proposed = installed.clone();
    let mut names = BTreeSet::new();
    for manifest in batch {
        let name = &manifest.name;
        if !names.insert(name) {
            return Err(invalid(name));
        }
        let version = manifest.validate()?;
        let previous = installed.get(name);
        if previous.is_some_and(|p| version < p.version) {
            return Err(text::fill("package.downgrade", &[name]));
        }
        proposed.insert(name.clone(), Installed {
            id: previous.map_or(dm.root(), |p| p.id),
            version,
            dependencies: manifest.dependencies.clone(),
        });
    }
    check(&proposed)?;
    Ok(installed)
}
