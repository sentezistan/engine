use crate::{
    gltf_importer::GltfImporter, obj_importer::ObjImporter, validate, ImportContext, ImportError,
    ImportedModel, ModelImporter,
};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct FormatInfo {
    pub id: String,
    pub label: String,
    pub extensions: Vec<String>,
    pub importer: String,
    #[serde(default)]
    pub unitless: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Limits {
    pub max_file_bytes: usize,
    pub max_vertices: usize,
    pub max_nodes: usize,
}

impl Limits {
    pub fn index_limit(&self) -> usize {
        self.max_file_bytes / std::mem::size_of::<u32>()
    }
}

/// Fallback names for unnamed things in imported files.
#[derive(Debug, Clone, Deserialize)]
pub struct Names {
    pub mesh: String,
    pub node_prefix: String,
    pub material: String,
    pub texture: String,
    pub skin: String,
    pub animation: String,
}

#[derive(Deserialize)]
struct Config {
    format: Vec<FormatInfo>,
    limits: Limits,
    names: Names,
}

pub struct FormatRegistry {
    formats: Vec<FormatInfo>,
    importers: Vec<Box<dyn ModelImporter>>,
    pub limits: Limits,
}

impl FormatRegistry {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let cfg: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        let importers: Vec<Box<dyn ModelImporter>> = vec![
            Box::new(GltfImporter {
                limits: cfg.limits,
                names: cfg.names.clone(),
            }),
            Box::new(ObjImporter {
                limits: cfg.limits,
                names: cfg.names,
            }),
        ];
        for f in &cfg.format {
            if !importers.iter().any(|i| i.id() == f.importer) {
                return Err(format!(
                    "format {} names unknown importer {}",
                    f.id, f.importer
                ));
            }
        }
        Ok(Self {
            formats: cfg.format,
            importers,
            limits: cfg.limits,
        })
    }

    pub fn embedded() -> Self {
        Self::from_toml(include_str!(
            "../../../data/config/engine/import_formats.toml"
        ))
        .expect("embedded import_formats.toml is valid")
    }

    pub fn formats(&self) -> &[FormatInfo] {
        &self.formats
    }

    pub fn extensions(&self) -> impl Iterator<Item = &str> {
        self.formats
            .iter()
            .flat_map(|f| f.extensions.iter().map(String::as_str))
    }

    pub fn format_for(&self, file_name: &str) -> Option<&FormatInfo> {
        let ext = file_name.rsplit_once('.')?.1.to_ascii_lowercase();
        self.formats.iter().find(|f| f.extensions.contains(&ext))
    }

    pub fn dependencies(
        &self,
        name: &str,
        reader: impl std::io::Read,
        ctx: &ImportContext,
    ) -> std::io::Result<std::collections::BTreeSet<String>> {
        let format = self.format_for(name).ok_or(std::io::ErrorKind::Unsupported)?;
        let importer = self
            .importers
            .iter()
            .find(|i| i.id() == format.importer)
            .ok_or(std::io::ErrorKind::Unsupported)?;
        let bounded = std::io::Read::take(reader, self.limits.max_file_bytes as u64);
        let mut input = std::io::BufReader::new(bounded);
        importer.dependencies(&mut input, ctx)
    }

    /// Imports `bytes` as the format implied by `file_name` and validates the result.
    pub fn import(
        &self,
        file_name: &str,
        bytes: &[u8],
        ctx: &ImportContext,
    ) -> Result<ImportedModel, ImportError> {
        let format = self.format_for(file_name).ok_or_else(|| {
            ImportError::UnsupportedFormat(
                file_name
                    .rsplit_once('.')
                    .map_or(file_name, |p| p.1)
                    .to_string(),
            )
        })?;
        if bytes.len() > self.limits.max_file_bytes {
            return Err(ImportError::TooLarge {
                size: bytes.len(),
                limit: self.limits.max_file_bytes,
            });
        }
        let importer = self
            .importers
            .iter()
            .find(|i| i.id() == format.importer)
            .expect("checked in from_toml");
        let mut model =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| importer.import(bytes, ctx)))
                .map_err(|_| ImportError::Malformed {
                    format: "model",
                    reason: "the file made the importer fail unexpectedly".into(),
                })??;
        if model.name.is_empty() {
            model.name = file_name
                .rsplit(['/', '\\'])
                .next()
                .and_then(|n| n.rsplit_once('.'))
                .map_or_else(|| file_name.to_string(), |p| p.0.to_string());
        }
        validate(&model, &self.limits)?;
        Ok(model)
    }
}
