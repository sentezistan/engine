use crate::session::EditorSession;
pub(super) use sentez_types::asset_id::project_file as path;
use sentez_types::asset_id::{index, valid_name};
use sentez_types::{InstanceId, Variant};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, serde::Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum Format {
    Png,
    Jpeg,
    Wav,
    Model,
}

type Formats = std::collections::BTreeMap<Format, Vec<String>>;
static FORMATS: std::sync::LazyLock<Formats> = std::sync::LazyLock::new(|| {
    let mut formats: Formats = toml::from_str(include_str!(
        "../../../../../data/config/studio/asset_formats.toml"
    ))
    .expect(stringify!(FORMATS));
    formats.insert(
        Format::Model,
        sentez_render::model_extensions()
            .map(str::to_owned)
            .collect(),
    );
    formats
});

pub(super) fn extensions() -> Vec<&'static str> {
    FORMATS.values().flatten().map(String::as_str).collect()
}

fn format_of(id: &str) -> Option<Format> {
    let (_, ext) = id.rsplit_once('.')?;
    FORMATS.iter().find_map(|(format, names)| {
        names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(ext))
            .then_some(*format)
    })
}

pub(super) fn kind(id: &str) -> usize {
    match format_of(id) {
        Some(Format::Png | Format::Jpeg) => 1,
        Some(Format::Wav) => 2,
        Some(Format::Model) => 3,
        None => 0,
    }
}

pub fn root(s: &EditorSession) -> Option<PathBuf> {
    let root = s.path.as_ref()?.parent()?;
    let dir = sentez_project::pack::assets_beside(s.path.as_deref()?);
    (root.join("project.sentez").is_file() && dir.is_dir() && !dir.is_symlink()).then_some(dir)
}
pub(super) fn scan(
    root: &Path,
    ids: &mut Vec<String>,
    cancelled: impl Fn() -> bool,
) -> io::Result<()> {
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        if cancelled() {
            return Ok(());
        }
        for entry in fs::read_dir(dir)? {
            if cancelled() {
                return Ok(());
            }
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if dir == root && entry.file_name().to_str().is_some_and(index::reserved) {
                continue;
            }
            if !entry.file_name().to_str().is_some_and(valid_name) {
                continue;
            }
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                if let Ok(rel) = path.strip_prefix(root) {
                    ids.push(sentez_types::text::fill(
                        "studio_files.project_2",
                        &[&rel.to_string_lossy().replace('\\', "/")],
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn is_model(name: &str) -> bool {
    format_of(name) == Some(Format::Model)
}

fn validate(name: &str, b: &[u8]) -> bool {
    match format_of(name) {
        Some(format @ (Format::Png | Format::Jpeg)) => {
            let expected = if format == Format::Png {
                image::ImageFormat::Png
            } else {
                image::ImageFormat::Jpeg
            };
            image::guess_format(b).ok() == Some(expected) && image::load_from_memory(b).is_ok()
        }
        Some(Format::Wav) => {
            b.len() > 44
                && b.starts_with(b"RIFF")
                && &b[8..12] == b"WAVE"
                && b.windows(4).any(|x| x == b"fmt ")
                && b.windows(4).any(|x| x == b"data")
        }
        Some(Format::Model) => sentez_render::prepare_mesh(name, b).is_ok(),
        None => false,
    }
}
pub fn import(dir: &Path, name: &str, b: &[u8]) -> io::Result<()> {
    let mesh = if valid_name(name) && is_model(name) {
        Some(sentez_render::prepare_project_import(dir, name, b).map_err(io::Error::other)?)
    } else {
        None
    };
    if !valid_name(name) || (mesh.is_none() && !validate(name, b)) {
        return Err(io::Error::other(sentez_types::text::get(
            "studio_files.invalid_asset_expected_png",
        )));
    }
    let target = dir.join(name);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)?;
    if let Err(e) = f.write_all(b) {
        drop(f);
        let _ = fs::remove_file(target);
        return Err(e);
    }
    drop(f);
    if let Some(mesh) = mesh {
        mesh.cache(&target.canonicalize()?);
    }
    Ok(())
}
pub(super) fn rename_asset(
    s: &mut EditorSession,
    source: &Path,
    id: &str,
    new: &str,
) -> io::Result<()> {
    let dir = source.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let prefix = id.rsplit_once('/').ok_or(io::ErrorKind::InvalidInput)?.0;
    let mut edit = super::identity::Edit::begin(&root(s).ok_or(io::ErrorKind::NotFound)?)?;
    let refs = matching_uses(s, id, None);
    let retain = !refs.is_empty() || s.protects_asset(id);
    import(dir, new, &fs::read(source)?)?;
    let target = format!("{prefix}/{new}");
    let result = if retain {
        s.try_edit(
            sentez_types::text::get("studio_assets.rename_asset"),
            |dm| {
                for (obj, key) in refs {
                    dm.set_property(obj, &key, Variant::Content(target.clone()))
                        .map_err(io::Error::other)?;
                }
                edit.rename(id, &target)
            },
        )
    } else {
        edit.rename(id, &target).and_then(|()| {
            if let Err(error) = fs::remove_file(source) {
                edit.rename(&target, id)?;
                return Err(error);
            }
            Ok(())
        })
    };
    if result.is_err() {
        let _ = fs::remove_file(dir.join(new));
    } else if retain {
        s.info(sentez_types::text::get("studio_assets.kept"));
    }
    result
}

pub fn uses(s: &EditorSession, id: &str) -> Vec<(InstanceId, String)> {
    let key = root(s).and_then(|dir| super::identity::existing(&dir, id).ok().flatten());
    matching_uses(s, id, key.as_deref())
}

fn matching_uses(s: &EditorSession, id: &str, key: Option<&str>) -> Vec<(InstanceId, String)> {
    let dm = s.dm.borrow();
    let mut found = vec![];
    for obj in dm.descendants(dm.root()) {
        let Some(instance) = dm.instance(obj) else {
            continue;
        };
        for (name, value) in &instance.props {
            let (Variant::Content(text) | Variant::String(text)) = value else {
                continue;
            };
            if text != id && Some(text.as_str()) != key {
                continue;
            }
            if name == sentez_types::names::FontFace
                || dm
                    .db()
                    .property_type(&instance.class, name)
                    .is_some_and(sentez_reflection::ValueType::is_content)
            {
                found.push((obj, name.clone()));
            }
        }
    }
    found
}
#[test]
fn project_model_resolves_siblings_but_cannot_leave_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let child = dir.path().join("models");
    fs::create_dir(&child).unwrap();
    let bytes: Vec<_> = [0.0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    fs::write(dir.path().join("tri.bin"), &bytes).unwrap();
    let json = r#"{"asset":{"version":"2.0"},"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"buffers":[{"byteLength":36,"uri":"./tri.bin"}],"bufferViews":[{"buffer":0,"byteLength":36}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}]}"#;
    let outside = json.replace("./tri.bin", "%2E%2E/tri.bin");
    assert!(import(&child, "tri.gltf", outside.as_bytes()).is_err());
    fs::write(child.join("tri.bin"), bytes).unwrap();
    import(&child, "tri.gltf", json.as_bytes()).unwrap();
}

#[test]
fn asset_round_trip() {
    let mut s = EditorSession::new();
    let tmp = std::env::temp_dir();
    let root = crate::project_folder::create(
        &tmp,
        &format!("assets-{}", std::process::id()),
        &s.dm.borrow(),
        None,
    )
    .unwrap();
    let dir = root.join("assets");
    let bytes = sentez_render::BUILTINS
        .iter()
        .find(|a| a.1 == "moon.png")
        .unwrap()
        .2;
    assert!(extensions().contains(&"jpeg"));
    assert_eq!(kind("icons/face.JpG"), kind("face.png"));
    assert!(validate("face.PNG", bytes));
    assert!(!validate("face.jpg", bytes));
    assert!(!validate("png", bytes));
    assert!(import(&dir, "../bad.png", bytes).is_err());
    assert!(import(&dir, "bad.png", b"invalid").is_err());
    import(&dir, "face.png", bytes).unwrap();
    assert!(import(&dir, "face.png", bytes).is_err());
    let k = &*sentez_render::sky::FIELDS;
    let id = {
        let mut dm = s.dm.borrow_mut();
        let l = dm.get_service(&k.service).unwrap();
        let id = dm.create(&k.class).unwrap();
        dm.set_parent(id, Some(l)).unwrap();
        id
    };
    let key = "project://face.png";
    s.set_property(id, &k.images[0], Variant::Content(key.into()));
    let file = root.join("game.snplace");
    s.save_to(file.clone()).unwrap();
    s.open(file);
    assert!(s.protects_asset(key));
    s.dirty = true;
    assert!(!s.protects_asset("project://unused.png"));
    let refs = uses(&s, key);
    assert_eq!(refs.len(), 1);
    let (sky, property) = &refs[0];
    let copy = s.dm.borrow_mut().clone_instance(*sky).unwrap();
    let parent = s.dm.borrow().parent(*sky);
    s.dm.borrow_mut().set_parent(copy, parent).unwrap();
    assert!(uses(&s, key).contains(&(copy, property.clone())));
    let mut ids = Vec::new();
    scan(&dir, &mut ids, || true).unwrap();
    assert!(ids.is_empty());
    fs::create_dir(dir.join("nested")).unwrap();
    import(&dir.join("nested"), "other.png", bytes).unwrap();
    scan(&dir, &mut ids, || false).unwrap();
    assert!(ids.contains(&key.to_string()));
    assert!(ids.contains(&"project://nested/other.png".to_string()));
    rename_asset(&mut s, &path(&dir, key).unwrap(), key, "renamed.png").unwrap();
    assert!(dir.join("renamed.png").is_file());
    assert!(path(&dir, key).is_some());
    s.undo();
    assert!(!uses(&s, key).is_empty());
    fs::remove_file(path(&dir, key).unwrap()).unwrap();
    assert!(path(&dir, key).is_none());
    fs::remove_dir_all(root).unwrap();
}
