use super::*;

#[test]
fn missing_changed_and_unused_uploads_have_distinct_lifetimes() {
    let dir = tempfile::tempdir().unwrap();
    let root = Some(dir.path());
    let path = dir.path().join("tile.png");
    let id = "project://tile.png";
    let mut versions = Versions::default();
    assert!(versions.load(root, id).is_none());
    for size in [1, 16] {
        image::RgbaImage::new(size, size).save(&path).unwrap();
        versions.checked = None;
        let mut stale = Vec::new();
        versions.refresh(root, |key| stale.push(key.to_owned()));
        assert_eq!(stale, [id]);
        assert_eq!(versions.load(root, id).unwrap().width(), size);
        versions.checked = None;
        versions.refresh(root, |_| panic!("unchanged texture"));
    }
    versions.forget(id);
    std::fs::remove_file(path).unwrap();
    versions.checked = None;
    versions.refresh(root, |_| panic!("unused texture"));
}
