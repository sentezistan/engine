use super::*;
use std::fs;

#[test]
fn persistent_volumes_are_exclusive_and_scoped_to_project_and_host() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mount = |name: &str, host| Files::at(&root.join(name), root.into(), host, Some(root));
    let mut first = mount("a", "studio");
    first.request("user://a", Request::Write("one")).unwrap();
    first.request("cache://a", Request::Write("two")).unwrap();
    first.request("temp://a", Request::Write("three")).unwrap();
    let mut second = mount("a", "studio");
    assert!(second.request("user://a", Request::Write("lost")).is_err());
    drop(first);
    for (key, value) in [("user://a", "one"), ("cache://a", "two")] {
        assert!(matches!(second.request(key, Request::Read), Ok(Reply::Text(s)) if s == value));
    }
    assert!(second.request("temp://a", Request::Read).is_err());
    for mut other in [mount("b", "studio"), mount("a", "player")] {
        assert!(matches!(
            other.request("user://a", Request::Exists),
            Ok(Reply::Found(false))
        ));
    }
}

#[test]
fn resources_are_read_only_and_bounded() {
    let tmp = tempfile::tempdir().unwrap();
    let assets = tmp.path().join("assets");
    fs::create_dir(&assets).unwrap();
    fs::write(assets.join("file"), "abc").unwrap();
    fs::write(assets.join("binary"), [255]).unwrap();
    fs::write(assets.join("big"), vec![0; POLICY.file_bytes + 1]).unwrap();
    let mut files = Files::at(tmp.path(), assets.clone(), "player", None);
    assert!(matches!(
        files.request("res://file", Request::Read),
        Ok(Reply::Text(s)) if s == "abc"
    ));
    assert!(files.request("res://file", Request::Write("x")).is_err());
    assert!(files.request("res://folder", Request::Create).is_err());
    assert!(files.request("res://binary", Request::Read).is_err());
    assert!(files.request("res://big", Request::Read).is_err());
    assert!(files.request("user://a", Request::Write("x")).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(tmp.path(), assets.join("link")).unwrap();
        assert!(files.request("res://link/assets/file", Request::Read).is_err());
    }
}

#[test]
fn failed_writes_preserve_previous_data() {
    let mut files = Files::default();
    let key = "temp://text";
    files.request(key, Request::Write("ok")).unwrap();
    let large = "x".repeat(POLICY.file_bytes + 1);
    assert!(files.request(key, Request::Write(&large)).is_err());
    let escaped = "\0".repeat(POLICY.file_bytes);
    files.request("temp://other", Request::Write(&escaped)).unwrap();
    assert!(files.request(key, Request::Write(&escaped)).is_err());
    assert!(matches!(files.request(key, Request::Read), Ok(Reply::Text(s)) if s == "ok"));
}
