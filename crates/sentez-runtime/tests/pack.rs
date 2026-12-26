use sentez_project::pack::{assets_beside, build_executable, copy_assets};
use std::{env, fs, process::Command};

#[test]
fn relocated_game_loads_image_beside_executable() {
    const CHILD: &str = "SENTEZ_PACK_TEST_CHILD";
    const PLACE: &[u8] = include_bytes!("../../../examples/hello-world/game.snplace");
    if env::var_os(CHILD).is_some() {
        let (json, source) = sentez_runtime::locate_game().unwrap();
        assert_eq!(json.as_bytes(), PLACE);
        assert_ne!(source.parent().unwrap(), env::current_dir().unwrap());
        let assets = assets_beside(&source);
        let image = sentez_render::decal::load_image("project://ui/test.png", Some(&assets));
        assert!(image.is_some());
        return;
    }

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let place = root.join("source/game.snplace");
    let assets = assets_beside(&place);
    fs::create_dir_all(assets.join("ui")).unwrap();
    fs::write(&place, PLACE).unwrap();
    fs::write(
        assets.join("ui/test.png"),
        include_bytes!("../../../data/templates/empty.png"),
    )
    .unwrap();
    let out = root.join("export");
    let moved = root.join("moved");
    let cwd = root.join("other");
    fs::create_dir(&out).unwrap();
    fs::create_dir(&cwd).unwrap();
    let name = format!("game{}", env::consts::EXE_SUFFIX);
    let exe = out.join(&name);
    build_executable(&env::current_exe().unwrap(), PLACE, &exe).unwrap();
    assert!(copy_assets(&place, &exe).unwrap().is_empty());
    fs::rename(&out, &moved).unwrap();
    fs::remove_file(assets.join("ui/test.png")).unwrap();

    // Run the packed test harness so current_exe and cwd are independent.
    let status = Command::new(moved.join(name))
        .current_dir(cwd)
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(status.success());
}
