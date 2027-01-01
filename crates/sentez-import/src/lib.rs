//! 3D model import. Formats are registered in `data/config/engine/import_formats.toml`; every importer
//! turns bytes into an [`ImportedModel`] that has passed [`validate`], or a readable [`ImportError`].

mod gltf_importer;
mod model;
mod normals;
mod obj_importer;
mod registry;
mod validate;

pub use model::*;
pub use registry::{FormatInfo, FormatRegistry, Limits, Names};
pub use validate::validate;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("Unsupported model format \"{0}\"")]
    UnsupportedFormat(String),
    #[error("Model file is too large ({size} bytes, limit {limit})")]
    TooLarge { size: usize, limit: usize },
    #[error("Malformed {format} file: {reason}")]
    Malformed {
        format: &'static str,
        reason: String,
    },
    #[error("Model has too many {what} ({count}, limit {limit})")]
    LimitExceeded {
        what: &'static str,
        count: usize,
        limit: usize,
    },
    #[error("Model refers to missing external file \"{0}\"")]
    MissingResource(String),
}

/// Resolves sibling files (`.bin`, `.mtl`, textures) of the model being imported.
pub type Resolver<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

#[derive(Default, Clone, Copy)]
pub struct ImportContext<'a> {
    pub resolver: Option<Resolver<'a>>,
}

pub trait ModelImporter: Send + Sync {
    fn id(&self) -> &'static str;
    /// Read external filenames without constructing geometry or decoding textures.
    fn dependencies(
        &self,
        reader: &mut dyn std::io::BufRead,
        ctx: &ImportContext,
    ) -> std::io::Result<std::collections::BTreeSet<String>>;
    fn import(&self, bytes: &[u8], ctx: &ImportContext) -> Result<ImportedModel, ImportError>;
}

pub(crate) fn malformed(format: &'static str, reason: impl ToString) -> ImportError {
    ImportError::Malformed {
        format,
        reason: reason.to_string(),
    }
}
