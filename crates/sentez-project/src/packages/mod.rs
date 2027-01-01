//! Local packages contain inline Luau modules. Installing never executes source code.
mod graph;
mod install;
#[cfg(test)]
mod tests;

use semver::{Version, VersionReq};
use sentez_dom::DataModel;
use sentez_types::{names as n, text, InstanceId, Variant};
use std::collections::BTreeMap;

pub use install::{install, remove};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub dependencies: BTreeMap<String, String>,
    pub modules: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct Installed {
    pub id: InstanceId,
    pub version: Version,
    pub dependencies: BTreeMap<String, String>,
}

pub type Inventory = BTreeMap<String, Installed>;

fn invalid(name: &str) -> String {
    text::fill("package.invalid", &[&name])
}

fn identifier(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn version(name: &str, value: &str) -> Result<Version, String> {
    Version::parse(value).map_err(|_| text::fill("package.version", &[&name]))
}

impl Manifest {
    pub fn parse(source: &str) -> Result<Self, String> {
        let manifest: Self = toml::from_str(source).map_err(|e| e.to_string())?;
        manifest.validate()?;
        Ok(manifest)
    }

    fn validate(&self) -> Result<Version, String> {
        if !identifier(&self.name)
            || self.modules.is_empty()
            || self.modules.iter().any(|(key, src)| !identifier(key) || src.trim().is_empty())
            || self.dependencies.keys().any(|k| !identifier(k))
        {
            return Err(invalid(&self.name));
        }
        version(&self.name, &self.version)
    }
}

pub fn inventory(dm: &DataModel) -> Result<Inventory, String> {
    let mut out = Inventory::new();
    let Some(storage) = dm.find_service(n::ReplicatedStorage) else {
        return Ok(out);
    };
    for &id in dm.children(storage) {
        if !dm.is_a(id, n::Package) {
            continue;
        }
        let name = dm.name(id);
        let string = |key: &str| match dm.property(id, key) {
            Some(Variant::String(s)) => Ok(s),
            _ => Err(invalid(name)),
        };
        let entry = Installed {
            id,
            version: version(name, &string(n::PackageVersion)?)?,
            dependencies: serde_json::from_str(&string(n::PackageDependencies)?)
                .map_err(|_| invalid(name))?,
        };
        if out.insert(name.into(), entry).is_some() {
            return Err(invalid(name));
        }
    }
    Ok(out)
}
