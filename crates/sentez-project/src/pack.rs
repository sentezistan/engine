//! Single-file executables: `[player exe][payload][payload length: u64 LE][MAGIC]`.
//!
//! No installer, no Roblox: the player reads its own trailer at startup. The same layout is
//! what Steam / itch.io builds ship (see docs/DISTRIBUTION.md).

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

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
    file.with_file_name("assets")
}

/// Copy a project tree without following symlinks or entering the output recursively.
pub fn copy_assets(place: &Path, output: &Path) -> io::Result<()> {
    let source = assets_beside(place);
    if source.is_symlink() || !source.try_exists()? {
        return Ok(());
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
        return Ok(());
    }
    fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
        if dst.is_symlink() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            let to = dst.join(entry.file_name());
            if ty.is_dir() {
                copy_tree(&entry.path(), &to)?;
            } else if ty.is_file() {
                if to.is_symlink() {
                    return Err(io::ErrorKind::InvalidInput.into());
                }
                std::fs::copy(entry.path(), to)?;
            }
        }
        Ok(())
    }
    copy_tree(&source, &dest)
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
}
