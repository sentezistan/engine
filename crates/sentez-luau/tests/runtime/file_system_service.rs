use super::*;

#[test]
fn virtual_paths_and_directory_contract() {
    let (runtime, log) = rt();
    runtime
        .run_source(
            r#"
            local fs = game:GetService("FileSystemService")
            assert(not pcall(function() fs:WriteText("temp://bad", 1) end))
            assert(not pcall(function() fs:ReadText(false) end))
            assert(not fs:Exists("temp://bad"))
            assert(fs:Exists("res://") and #fs:ListDirectory("res://") == 0)
            assert(not pcall(function() fs:WriteText("res://a", "") end))
            for _, path in {"a", "/home", "C:/a", "user://../a", "user://a//b",
                "user://.", "temp://a\\b", "cache://a:b", "res://a/../b"} do
                assert(not pcall(function() fs:Exists(path) end), path)
            end
            assert(not pcall(function() fs:WriteText("user://", "x") end))
            assert(not pcall(function() fs:WriteText("user://a/f", "x") end))
            fs:CreateDirectory("user://a/z")
            fs:CreateDirectory("user://a/z")
            fs:WriteText("user://a/f", "first")
            fs:WriteText("user://a/f", "second")
            assert(fs:ReadText("user://a/f") == "second")
            assert(not fs:Exists("cache://a/f"))
            assert(table.concat(fs:ListDirectory("user://a"), ",") == "f,z")
            assert(not pcall(function() fs:CreateDirectory("user://a/f/child") end))
            assert(not pcall(function() fs:WriteText("user://a/z", "") end))
            print("done")
            "#,
            "files",
            None,
        )
        .unwrap();
    let lines = log.lines();
    assert_eq!(
        lines.last().map(|line| line.text.as_str()),
        Some("done"),
        "{lines:?}"
    );
}
