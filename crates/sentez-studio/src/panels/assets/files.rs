use crate::session::EditorSession;
pub(super) use sentez_types::asset_id::project_file as path;
use sentez_types::asset_id::valid_name;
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
    Obj,
}

type Formats = std::collections::BTreeMap<Format, Vec<String>>;
static FORMATS: std::sync::LazyLock<Formats> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../../../data/config/studio/asset_formats.toml"))
        .expect("asset_formats.toml")
});

pub(super) fn extensions() -> Vec<&'static str> {
    FORMATS.values().flatten().map(String::as_str).collect()
}

fn format_of(id: &str) -> Option<Format> {
    let (_, ext) = id.rsplit_once('.')?;
    FORMATS.iter().find_map(|(format, names)| {
        names.iter().any(|n| n.eq_ignore_ascii_case(ext)).then_some(*format)
    })
}

pub(super) fn kind(id: &str) -> usize {
    match format_of(id) {
        Some(Format::Png | Format::Jpeg) => 1,
        Some(Format::Wav) => 2,
        Some(Format::Obj) => 3,
        None => 0,
    }
}

pub fn root(s: &EditorSession) -> Option<PathBuf> {
    let root = s.path.as_ref()?.parent()?;
    let dir = root.join("assets");
    (root.join("project.sentez").is_file() && dir.is_dir() && !dir.is_symlink()).then_some(dir)
}
pub(super) fn scan(root: &Path, ids: &mut Vec<String>, cancelled: impl Fn() -> bool) -> io::Result<()> {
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
        Some(Format::Obj) => std::str::from_utf8(b).is_ok_and(|text| {
            let mut v = 0;
            let mut faces = 0;
            for line in text.lines() {
                let mut t = line.split_whitespace();
                match t.next() {
                    Some("v") => {
                        if !(0..3).all(|_| {
                            t.next()
                                .and_then(|n| n.parse::<f32>().ok())
                                .is_some_and(f32::is_finite)
                        }) {
                            return false;
                        }
                        v += 1;
                    }
                    Some("f") => {
                        let mut count = 0;
                        for word in t {
                            if !word
                                .split('/')
                                .next()
                                .and_then(|x| x.parse::<usize>().ok())
                                .is_some_and(|i| i > 0 && i <= v)
                            {
                                return false;
                            }
                            count += 1;
                        }
                        if count < 3 {
                            return false;
                        }
                        faces += 1;
                    }
                    _ => (),
                }
            }
            faces > 0
        }),
        None => false,
    }
}
pub fn import(dir: &Path, name: &str, b: &[u8]) -> io::Result<()> {
    if !valid_name(name) || !validate(name, b) {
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
    Ok(())
}
pub fn uses(s: &EditorSession, id: &str) -> Vec<(InstanceId, String)> {
    let dm = s.dm.borrow();
    let mut found = vec![];
    let mut properties = std::collections::HashMap::new();
    for obj in dm.descendants(dm.root()) {
        let Some(class) = dm.class(obj) else {
            continue;
        };
        let names = properties.entry(class).or_insert_with(|| {
            dm.db()
                .properties(class)
                .into_iter()
                .filter_map(|member| {
                    let sentez_reflection::MemberKind::Property { ty, .. } = &member.kind else {
                        return None;
                    };
                    ty.is_content().then_some(member.name.as_str())
                })
                .collect::<Vec<_>>()
        });
        for &name in names.iter() {
            if matches!(dm.property(obj, name), Some(Variant::Content(x) | Variant::String(x)) if x == id)
            {
                found.push((obj, name.to_owned()));
            }
        }
    }
    found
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
    fs::remove_file(path(&dir, key).unwrap()).unwrap();
    assert!(path(&dir, key).is_none());
    fs::remove_dir_all(root).unwrap();
}
