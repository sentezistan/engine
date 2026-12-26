use super::*;

#[test]
pub(super) fn texture_edit_on_the_skinned_mesh_is_reported_and_a_plain_part_is_not() {
    let mut s = EditorSession::new();
    let (a, b) = {
        let mut dm = s.dm.borrow_mut();
        sentez_dom::character::mannequin(
            &mut dm,
            sentez_types::CFrame::from_position(sentez_types::Vector3::new(0.0, 0.0, 0.0)),
        )
        .unwrap()
    };
    let mesh = {
        let dm = s.dm.borrow();
        let mut all = dm.descendants(a);
        all.extend(dm.descendants(b));
        all.extend([a, b]);
        all.into_iter()
            .find(|&i| sentez_dom::character::skinned_mesh(&dm, i))
            .unwrap()
    };
    s.set_property(
        mesh,
        "TextureID",
        Variant::Content("rbxasset://x.png".into()),
    );
    let warnings = |s: &EditorSession| {
        s.log
            .lines()
            .into_iter()
            .filter(|l| l.kind == sentez_luau::LogKind::Warning)
            .map(|l| l.text)
            .collect::<Vec<_>>()
    };
    let first = warnings(&s);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].contains("TextureID") && first[0].contains("no effect"));
    s.set_property(mesh, "Transparency", Variant::Float(0.5));
    assert_eq!(warnings(&s).len(), 1, "Transparency is rendered");
}

#[test]
pub(super) fn legacy_place_play_suggests_inserting_default_scripts() {
    let mut s = EditorSession::new();
    assert!(s.missing_defaults().is_empty());
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let module = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    s.dm.borrow_mut().destroy(module);
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
    s.play();
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("Insert Default Player Scripts")));
    s.stop();
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
}

#[test]
pub(super) fn empty_starter_player_stays_empty_across_save_and_two_plays() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty-starters.snplace");
    let mut s = EditorSession::new();
    s.edit("Clear starter content", None, |dm| {
        let sp = dm.find_service("StarterPlayer").unwrap();
        for child in dm.children(sp).to_vec() {
            dm.destroy(child);
        }
    });
    s.save_to(path.clone()).unwrap();
    s.open(path);
    for _ in 0..2 {
        s.play();
        assert!(s.is_playing());
        s.tick(1. / 60.);
        {
            let dm = s.dm.borrow();
            let sp = dm.find_service("StarterPlayer").unwrap();
            assert!(dm.children(sp).is_empty());
            let ws = dm.find_service("Workspace").unwrap();
            assert!(!dm.descendants(ws).iter().any(|id| dm.is_a(*id, "Humanoid")));
        }
        s.stop();
        let dm = s.dm.borrow();
        assert!(dm
            .children(dm.find_service("StarterPlayer").unwrap())
            .is_empty());
    }
}

#[test]
pub(super) fn opening_an_old_place_adopts_defaults_once_and_deletions_stick() {
    use sentez_dom::starters;
    let db = sentez_reflection::embedded();
    let dir = std::env::temp_dir().join(format!("sentez-legacy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.snplace");
    sentez_project::place::save(&sentez_dom::DataModel::new(db), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut s = EditorSession::new();
    s.open(path.clone());
    let folder = starters::container(&s.dm.borrow(), false).unwrap();
    assert!(starters::missing(&s.dm.borrow(), folder).is_empty());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "opening writes nothing"
    );
    let scripts = s.dm.borrow().children(folder).to_vec();
    for id in scripts {
        s.dm.borrow_mut().destroy(id);
    }
    s.play();
    s.tick(1. / 60.);
    s.stop();
    assert!(s.dm.borrow().children(folder).is_empty());
    sentez_project::place::save(&s.dm.borrow(), &path).unwrap();
    s.open(path);
    let folder = starters::container(&s.dm.borrow(), false).unwrap();
    assert!(s.dm.borrow().children(folder).is_empty());
    std::fs::remove_dir_all(dir).ok();
}
