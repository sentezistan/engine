//! Project font registration and fallback selection shared by measurement and editing.
use super::*;
#[cfg(test)]
mod tests;
use egui::{FontData, FontFamily};
use sentez_types::asset_id::{project_file, project_prefix};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

#[derive(serde::Deserialize)]
struct Policy {
    directory: String,
    extensions: Vec<String>,
    max_files: usize,
    bevel_diagonal: f32,
    max_bytes: u64,
    monospace: Vec<String>,
    bold: Vec<String>,
    italic: Vec<String>,
}
static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../../data/config/engine/fonts.toml")).expect("font policy")
});

#[derive(Default, Clone)]
struct Registry {
    root: Option<PathBuf>,
    entries: Vec<(String, FontFamily)>,
    revision: u64,
}

pub(super) fn bevel_diagonal() -> f32 {
    POLICY.bevel_diagonal
}

fn key() -> egui::Id {
    egui::Id::new("project-fonts")
}

fn files(root: &Path) -> Vec<(String, FontData)> {
    let dir = root.join(&POLICY.directory);
    if root.is_symlink() || dir.is_symlink() {
        return Vec::new();
    }
    let Ok(entries) = dir.read_dir() else {
        return Vec::new();
    };
    let mut ids: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let ext = Path::new(&name).extension()?.to_str()?;
            POLICY
                .extensions
                .iter()
                .any(|e| e.eq_ignore_ascii_case(ext))
                .then(|| format!("{}{}/{}", project_prefix(), POLICY.directory, name))
        })
        .collect();
    ids.sort();
    let mut remaining = POLICY.max_bytes;
    ids.into_iter()
        .take(POLICY.max_files)
        .filter_map(|id| {
            let path = project_file(root, &id)?;
            if path.metadata().ok()?.len() > remaining {
                return None;
            }
            let bytes = std::fs::read(path).ok()?;
            ab_glyph::FontRef::try_from_slice(&bytes).ok()?;
            remaining = remaining.checked_sub(bytes.len() as u64)?;
            Some((id, FontData::from_owned(bytes)))
        })
        .collect()
}

pub(super) fn set_root(ctx: &egui::Context, root: Option<&Path>) {
    let previous = ctx
        .data(|d| d.get_temp::<Arc<Registry>>(key()))
        .unwrap_or_default();
    if previous.root.as_deref() == root {
        return;
    }
    let mut registry = Registry {
        root: root.map(Path::to_owned),
        revision: previous.revision.wrapping_add(1),
        entries: Vec::new(),
    };
    let loaded = root.map(files).unwrap_or_default();
    if !loaded.is_empty() || !previous.entries.is_empty() {
        let mut defs = ctx.fonts(|f| f.lock().fonts.definitions().clone());
        for (_, family) in &previous.entries {
            defs.families.remove(family);
            if let FontFamily::Name(name) = family {
                defs.font_data.remove(name.as_ref());
            }
        }
        let fallback = defs
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        for (id, data) in loaded {
            let name = format!("{}-{id}", registry.revision);
            let family = FontFamily::Name(name.clone().into());
            defs.font_data.insert(name.clone(), data);
            defs.families.insert(
                family.clone(),
                std::iter::once(name)
                    .chain(fallback.iter().cloned())
                    .collect(),
            );
            registry.entries.push((id, family));
        }
        ctx.set_fonts(defs);
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(key(), Arc::new(registry)));
}

/// Available project asset identifiers in stable menu order.
pub fn project_fonts(ctx: &egui::Context) -> Vec<String> {
    ctx.data(|d| d.get_temp::<Arc<Registry>>(key()))
        .map(|r| r.entries.iter().map(|(id, _)| id.clone()).collect())
        .unwrap_or_default()
}

/// egui applies new definitions at the start of the next pass.
pub fn font_revision(ctx: &egui::Context) -> (u64, bool) {
    let Some(registry) = ctx.data(|d| d.get_temp::<Arc<Registry>>(key())) else {
        return (0, false);
    };
    let ready = registry
        .entries
        .first()
        .is_some_and(|(_, family)| registered(ctx, family));
    (registry.revision, ready)
}

fn registered(ctx: &egui::Context, family: &FontFamily) -> bool {
    ctx.fonts(|f| f.lock().fonts.definitions().families.contains_key(family))
}

pub(super) struct Face {
    pub family: FontFamily,
    pub bold_family: Option<FontFamily>,
    pub bold: bool,
    pub italic: bool,
}

pub(super) fn resolve(ctx: &egui::Context, dm: &DataModel, id: InstanceId) -> Face {
    let name = match dm.property(id, names::FontFace) {
        Some(Variant::String(s)) if !s.is_empty() => s,
        _ => dm
            .property(id, names::Font)
            .and_then(|v| v.as_enum_value())
            .and_then(|v| dm.db().enum_info(names::Font)?.by_value(v))
            .map(|item| item.name.clone())
            .unwrap_or_default(),
    };
    let mut bold_family = None;
    let mut family = FontFamily::Proportional;
    if POLICY.monospace.contains(&name) {
        family = FontFamily::Monospace;
    } else if name.starts_with(project_prefix()) {
        let registry = ctx.data(|d| d.get_temp::<Arc<Registry>>(key()));
        let candidate = registry
            .as_ref()
            .and_then(|r| r.entries.iter().find(|(id, _)| id == &name));
        if let Some((_, registered)) = candidate.filter(|(_, f)| registered(ctx, f)) {
            family = registered.clone();
            if let Some((stem, ext)) = name.rsplit_once('.') {
                let stem = stem.strip_suffix("-Regular").unwrap_or(stem);
                let bold = format!("{stem}-Bold.{ext}");
                bold_family = registry
                    .as_ref()
                    .and_then(|r| r.entries.iter().find(|(id, _)| id == &bold))
                    .map(|(_, family)| family.clone());
            }
        }
    }
    Face {
        family,
        bold_family,
        bold: POLICY.bold.contains(&name),
        italic: POLICY.italic.contains(&name),
    }
}

pub fn field_family(ctx: &egui::Context, dm: &DataModel, id: InstanceId) -> FontFamily {
    resolve(ctx, dm, id).family
}
