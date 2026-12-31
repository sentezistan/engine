//! Single-file executables: `[player exe][payload][payload length: u64 LE][MAGIC]`.
//!
//! No installer, no Roblox: the player reads its own trailer at startup. The same layout is
//! what Steam / itch.io builds ship (see docs/DISTRIBUTION.md).

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

mod publish;
pub use publish::publish;

const MAGIC: &[u8; 8] = b"SNPACK01";

/// Copies `player_exe` to `out` and appends `payload` (a `.snplace` JSON document).
pub fn build_executable(player_exe: &Path, payload: &[u8], out: &Path) -> io::Result<()> {
    build_with_icon(player_exe, payload, None, out)
}

/// Like [`build_executable`], with the game's own PNG or JPEG as the application icon.
pub fn build_with_icon(
    player_exe: &Path,
    payload: &[u8],
    icon: Option<&[u8]>,
    out: &Path,
) -> io::Result<()> {
    let mut data = fs::read(player_exe)?;
    // Re-packing an already packed player replaces its payload.
    if let Some(len) = trailer_len(&data) {
        data.truncate(data.len() - len - 16);
    }
    if let Some(icon) = icon {
        crate::brand::replace_icon(&mut data, icon)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    }
    data.extend_from_slice(payload);
    data.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    data.extend_from_slice(MAGIC);
    fs::write(out, &data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(out, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn trailer_len(data: &[u8]) -> Option<usize> {
    if data.len() < 16 || &data[data.len() - 8..] != MAGIC {
        return None;
    }
    let len = u64::from_le_bytes(data[data.len() - 16..data.len() - 8].try_into().ok()?) as usize;
    (len <= data.len() - 16).then_some(len)
}

/// Payload appended to `exe`, if any. Reads only the tail, so startup stays instant.
pub fn read_payload(exe: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut f = fs::File::open(exe)?;
    let size = f.metadata()?.len();
    if size < 16 {
        return Ok(None);
    }
    let mut tail = [0u8; 16];
    f.seek(SeekFrom::Start(size - 16))?;
    f.read_exact(&mut tail)?;
    if &tail[8..] != MAGIC {
        return Ok(None);
    }
    let len = u64::from_le_bytes(tail[..8].try_into().expect("8 bytes"));
    if len > size - 16 {
        return Ok(None);
    }
    f.seek(SeekFrom::Start(size - 16 - len))?;
    let mut buf = vec![0u8; len as usize];
    f.read_exact(&mut buf)?;
    Ok(Some(buf))
}

pub fn assets_beside(file: &Path) -> std::path::PathBuf {
    publish::bundled(file).unwrap_or_else(|| file.with_file_name("assets"))
}

/// `project://` references of the place with no file under `assets`, sorted and without repeats.
pub fn missing_assets(dm: &sentez_dom::DataModel, assets: &Path) -> Vec<String> {
    project_assets(dm)
        .into_iter()
        .filter(|id| sentez_types::asset_id::project_file(assets, id).is_none())
        .collect()
}
/// Unique project content IDs referenced by the attached scene.
pub fn project_assets(dm: &sentez_dom::DataModel) -> std::collections::BTreeSet<String> {
    let scheme = sentez_types::asset_id::project_prefix();
    let mut referenced = std::collections::BTreeSet::new();
    for id in dm.descendants(dm.root()) {
        let Some(instance) = dm.instance(id) else {
            continue;
        };
        for (property, value) in &instance.props {
            let (sentez_types::Variant::String(text) | sentez_types::Variant::Content(text)) =
                value
            else {
                continue;
            };
            if !text.starts_with(scheme) {
                continue;
            }
            let content = dm
                .db()
                .property_type(&instance.class, property)
                .is_some_and(sentez_reflection::ValueType::is_content);
            if content || property == sentez_types::names::FontFace {
                referenced.insert(text.clone());
            }
        }
    }
    referenced
}

/// Copy a project tree without following symlinks or entering the output recursively.
/// Returns the symlinks that were left out.
pub fn copy_assets(place: &Path, output: &Path) -> io::Result<Vec<std::path::PathBuf>> {
    let source = assets_beside(place);
    if source.is_symlink() {
        return Ok(vec![source]);
    }
    if !source.try_exists()? {
        return Ok(Vec::new());
    }
    let dest = assets_beside(output);
    let source = source.canonicalize()?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    if parent.starts_with(&source) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if dest.try_exists()? && dest.canonicalize()? == source {
        return Ok(Vec::new());
    }
    fn copy_tree(src: &Path, dst: &Path, skipped: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
        if dst.is_symlink() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let to = dst.join(entry.file_name());
            if ty.is_dir() {
                copy_tree(&entry.path(), &to, skipped)?;
            } else if ty.is_file() {
                if to.is_symlink() {
                    return Err(io::ErrorKind::InvalidInput.into());
                }
                std::fs::copy(entry.path(), to)?;
            } else if ty.is_symlink() {
                skipped.push(entry.path());
            }
        }
        Ok(())
    }
    let mut skipped = Vec::new();
    copy_tree(&source, &dest, &mut skipped)?;
    Ok(skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_roundtrips_and_repacks() {
        let dir = std::env::temp_dir().join(format!("sentez-pack-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("player");
        fs::write(&exe, b"fake-exe-bytes").unwrap();
        let out = dir.join("game");
        build_executable(&exe, b"hello", &out).unwrap();
        assert_eq!(read_payload(&out).unwrap().unwrap(), b"hello");
        assert!(read_payload(&exe).unwrap().is_none());
        let out2 = dir.join("game2");
        build_executable(&out, b"second", &out2).unwrap();
        assert_eq!(read_payload(&out2).unwrap().unwrap(), b"second");
        assert_eq!(fs::metadata(&out2).unwrap().len(), 14 + 6 + 16);
    }

    fn forged(dir: &Path, name: &str, len: u64) -> std::path::PathBuf {
        let path = dir.join(name);
        let mut bytes = vec![7u8; 40];
        bytes.extend_from_slice(&len.to_le_bytes());
        bytes.extend_from_slice(MAGIC);
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn a_trailer_length_that_overflows_is_not_a_payload() {
        let dir = std::env::temp_dir().join(format!("sentez-pack-forged-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for len in [u64::MAX, u64::MAX - 15, u64::MAX - 16, 41] {
            let exe = forged(&dir, "forged", len);
            assert!(read_payload(&exe).unwrap().is_none(), "len {len}");
            let out = dir.join("repacked");
            build_executable(&exe, b"x", &out).unwrap();
            assert_eq!(read_payload(&out).unwrap().unwrap(), b"x", "len {len}");
        }
    }
    #[test]
    fn build_assets_preserve_subdirectories() {
        let base = std::env::temp_dir().join(format!("sentez-assets-{}", std::process::id()));
        let place = base.join("game.snplace");
        let output = base.join("dist/game");
        std::fs::create_dir_all(base.join("assets/models")).unwrap();
        std::fs::create_dir_all(base.join("dist")).unwrap();
        std::fs::write(base.join("assets/models/a"), b"mesh").unwrap();
        copy_assets(&place, &output).unwrap();
        copy_assets(&place, &base.join("game")).unwrap();
        assert_eq!(
            std::fs::read(base.join("dist/assets/models/a")).unwrap(),
            b"mesh"
        );
        assert!(copy_assets(&place, &base.join("assets/game")).is_err());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn moved_export_reports_what_it_cannot_find() {
        let base = tempfile::tempdir().unwrap();
        let place = base.path().join("game.snplace");
        fs::create_dir_all(base.path().join("assets/models")).unwrap();
        fs::write(base.path().join("assets/models/here.obj"), b"mesh").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("here.obj", base.path().join("assets/models/link.obj")).unwrap();
        fs::create_dir_all(base.path().join("out")).unwrap();
        let skipped = copy_assets(&place, &base.path().join("out/game")).unwrap();
        assert_eq!(skipped.len(), usize::from(cfg!(unix)));
        let mut dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
        fs::write(base.path().join("out/outside.obj"), b"mesh").unwrap();
        let ws = dm.find_service("Workspace").unwrap();
        dm.set_property(
            ws,
            "Name",
            sentez_types::Variant::String("project://label".into()),
        )
        .unwrap();
        for file in ["models/here.obj", "models/gone.obj", "../outside.obj"] {
            let part = dm.create("MeshPart").unwrap();
            let workspace = dm.find_service("Workspace").unwrap();
            dm.set_parent(part, Some(workspace)).unwrap();
            dm.set_property(
                part,
                "MeshId",
                sentez_types::Variant::String(format!("project://{file}")),
            )
            .unwrap();
        }
        let label = dm.create("TextLabel").unwrap();
        dm.set_parent(label, Some(ws)).unwrap();
        dm.set_property(
            label,
            "FontFace",
            sentez_types::Variant::String("project://fonts/missing.ttf".into()),
        )
        .unwrap();
        let moved = base.path().join("moved");
        fs::rename(base.path().join("out"), &moved).unwrap();
        assert_eq!(
            missing_assets(&dm, &moved.join("assets")),
            [
                "project://../outside.obj",
                "project://fonts/missing.ttf",
                "project://models/gone.obj"
            ]
        );
    }
}
