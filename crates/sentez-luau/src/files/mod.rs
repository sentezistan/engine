//! Virtual paths never become host paths on writable volumes.
mod resources;
mod volume;

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use volume::Volume;

#[derive(Deserialize)]
struct Policy {
    resources: String,
    user: String,
    cache: String,
    temporary: String,
    directory: String,
    home_data: String,
    studio: String,
    player: String,
    file_bytes: usize,
    volume_bytes: usize,
    max_entries: usize,
    path_bytes: usize,
    invalid: String,
    read_only: String,
    unavailable: String,
    missing: String,
    conflict: String,
    limit: String,
    encoding: String,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../../data/config/engine/filesystem.toml"))
        .expect("filesystem")
});

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default)]
pub(crate) struct Files {
    assets: Option<PathBuf>,
    user: Volume,
    cache: Volume,
    temporary: Volume,
}

pub(crate) enum Request<'a> {
    Create,
    Exists,
    List,
    Read,
    Write(&'a str),
}

pub(crate) enum Reply {
    Done,
    Found(bool),
    Entries(Vec<String>),
    Text(String),
}

impl Files {
    pub fn unavailable() -> &'static str {
        &POLICY.unavailable
    }

    pub fn mount(source: &Path, assets: PathBuf, studio: bool) -> Self {
        let host = if studio {
            &POLICY.studio
        } else {
            &POLICY.player
        };
        let root = volume::storage_root();
        Self::at(source, assets, host, root.as_deref())
    }

    fn at(source: &Path, assets: PathBuf, host: &str, root: Option<&Path>) -> Self {
        let path = source.canonicalize().unwrap_or_else(|_| source.to_owned());
        let bind = |prefix: &str| Volume::persistent(root, host, &path, prefix);
        Self {
            assets: Some(assets),
            user: bind(&POLICY.user),
            cache: bind(&POLICY.cache),
            temporary: Volume::default(),
        }
    }

    pub fn request(&mut self, path: &str, request: Request<'_>) -> Result<Reply> {
        let p = &*POLICY;
        let prefix = [&p.resources, &p.user, &p.cache, &p.temporary]
            .into_iter()
            .find(|prefix| path.starts_with(prefix.as_str()))
            .ok_or(p.invalid.as_str())?;
        let key = &path[prefix.len()..];
        if key.len() > p.path_bytes || (!key.is_empty() && !key.split('/').all(valid)) {
            return Err(&p.invalid);
        }
        if prefix == &p.resources {
            return resources::request(self.assets.as_deref(), key, request);
        }
        let volume = if prefix == &p.user {
            &mut self.user
        } else if prefix == &p.cache {
            &mut self.cache
        } else {
            &mut self.temporary
        };
        volume.request(key, request)
    }
}

fn valid(part: &str) -> bool {
    sentez_types::asset_id::valid_name(part)
        && !part.ends_with(['.', ' '])
        && !part.chars().any(char::is_control)
}

#[cfg(test)]
mod tests;
