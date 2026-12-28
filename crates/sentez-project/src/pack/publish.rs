//! Prepare both outputs before exposing either to the player.
use super::{build_with_icon, copy_assets, missing_assets};
use sentez_types::text;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(super) fn bundle(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(text::get("pack.bundle_suffix"));
    PathBuf::from(name)
}

fn managed(path: &Path) -> bool {
    path.is_dir()
        && !path.is_symlink()
        && fs::read(path.join(text::get("pack.marker"))).is_ok_and(|v| v.as_slice() == super::MAGIC)
}

pub(super) fn bundled(out: &Path) -> Option<PathBuf> {
    let dir = bundle(out);
    managed(&dir).then_some(dir)
}

/// Publish an executable with a private asset directory, preserving previous builds on error.
pub fn publish(
    place: &Path,
    player: &Path,
    json: &[u8],
    icon: Option<&[u8]>,
    out: &Path,
) -> io::Result<()> {
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let target = bundle(out);
    let had = target.try_exists()?;
    if target.is_symlink() || (had && !managed(&target)) || out.is_symlink() || out.is_dir() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let stage = tempfile::tempdir_in(parent)?;
    let exe = stage.path().join(text::get("pack.staged"));
    build_with_icon(player, json, icon, &exe)?;
    let skipped = copy_assets(place, &exe)?;
    if let Some(link) = skipped.first() {
        return Err(io::Error::other(text::fill(
            "studio_export.skipped_link",
            &[&link.display()],
        )));
    }
    let assets = super::assets_beside(&exe);
    fs::create_dir_all(&assets)?;
    let source = std::str::from_utf8(json).map_err(io::Error::other)?;
    let (model, _) = crate::place::from_json(sentez_reflection::embedded(), source)
        .map_err(|e| io::Error::other(e.to_string()))?;
    let missing = missing_assets(&model, &assets);
    if !missing.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, missing.join(", ")));
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(assets.join(text::get("pack.marker")))
        .and_then(|mut f| std::io::Write::write_all(&mut f, super::MAGIC))?;
    let backup = stage.path().join(text::get("pack.previous"));
    if had {
        fs::rename(&target, &backup)?;
    }
    if let Err(error) = fs::rename(&assets, &target).and_then(|()| fs::rename(&exe, out)) {
        let rollback = || -> io::Result<()> {
            if !assets.exists() {
                fs::rename(&target, &assets)?;
            }
            if had {
                fs::rename(&backup, &target)?;
            }
            Ok(())
        };
        if let Err(failure) = rollback() {
            let saved = stage.keep();
            return Err(io::Error::other(format!(
                "{error} ({failure}) {}",
                saved.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

#[test]
fn failed_rebuild_preserves_player_and_asset_directory() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let place = dir.join("test.snplace");
    let player = dir.join("player");
    let out = dir.join("game");
    fs::write(&player, b"stub").unwrap();
    let dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let json = crate::place::to_json(&dm).unwrap();
    publish(&place, &player, json.as_bytes(), None, &out).unwrap();
    let original = fs::read(&out).unwrap();
    assert!(publish(&place, &player, b"{", None, &out).is_err());
    assert_eq!(original, fs::read(&out).unwrap());
    assert_eq!(super::assets_beside(&out), bundle(&out));
}
