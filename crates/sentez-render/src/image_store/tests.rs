use super::*;
use std::fs;

#[test]
fn aliases_share_pixels_but_projects_and_new_versions_are_distinct() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let id = "project://icon.png";
    let stable = "project://id:a.png";
    let path = first.path().join("icon.png");
    RgbaImage::new(1, 1).save(&path).unwrap();
    fs::copy(&path, second.path().join("icon.png")).unwrap();
    let index = first.path().join(sentez_types::asset_id::index::filename());
    fs::write(index, format!("{stable:?} = {id:?}")).unwrap();
    let original = shared_image(id, Some(first.path())).unwrap();
    let alias = shared_image(stable, Some(first.path())).unwrap();
    assert!(Arc::ptr_eq(&original, &alias));
    let other = shared_image(id, Some(second.path())).unwrap();
    assert!(!Arc::ptr_eq(&original, &other));
    RgbaImage::new(16, 16).save(&path).unwrap();
    let changed = shared_image(stable, Some(first.path())).unwrap();
    assert_eq!(changed.dimensions(), (16, 16));
    assert_eq!(original.dimensions(), (1, 1));
    fs::remove_file(path).unwrap();
    assert!(shared_image(stable, Some(first.path())).is_none());
}

#[test]
fn shared_loads_are_accounted_once_and_over_budget_images_do_not_flush_other_entries() {
    let mut cache = Store::default();
    let a = Key::Builtin("a");
    let b = Key::Builtin("b");
    let slot = cache.reserve(&a);
    assert!(Arc::ptr_eq(&cache.reserve(&a), &slot));
    cache.account(&a, &slot, 8, 10, 1);
    cache.account(&a, &slot, 8, 10, 1);
    assert_eq!(cache.bytes, 8);
    let large = cache.reserve(&b);
    cache.account(&b, &large, 11, 10, 1);
    assert_eq!(cache.bytes, 8);
    assert!(cache.entries.contains_key(&a));
    cache.entries.get_mut(&a).unwrap().used -= std::time::Duration::from_secs(1);
    let small = cache.reserve(&b);
    cache.account(&b, &small, 4, 10, 1);
    assert_eq!(cache.bytes, 4);
    assert!(!cache.entries.contains_key(&a));
}
