use super::*;

#[test]
pub(super) fn starter_character_is_editable_saved_and_cloned_on_every_spawn() {
    for t in templates::builtin() {
        let db = sentez_reflection::embedded();
        let plain = templates::instantiate_with_character(db.clone(), &t, false).unwrap();
        let starter = plain.find_service("StarterPlayer").unwrap();
        let model = plain.find_first_child(starter, "StarterCharacter", false);
        assert!(model.is_none(), "unexpected character in {}", t.name);
        let plain_game = start(&plain);
        let probe = "assert(game.Players.LocalPlayer.Character == nil)";
        lua(&plain_game, probe);

        let mut dm = templates::instantiate_with_character(db, &t, true).unwrap();
        let sp = dm.find_service("StarterPlayer").unwrap();
        let model = dm
            .find_first_child(sp, "StarterCharacter", false)
            .expect("editable character template");
        assert!(dm.is_a(model, "Model"));
        let h = dm.find_first_child_of_class(model, "Humanoid").unwrap();
        dm.set_property(h, "WalkSpeed", sentez_types::Variant::Float(27.))
            .unwrap();
        let g = start(&dm);
        lua(
            &g,
            r#"
local source=game.StarterPlayer.StarterCharacter
local p=game.Players.LocalPlayer
local first=p.Character
assert(first~=source and first.Parent==workspace)
assert(first.PrimaryPart~=source.PrimaryPart and first.PrimaryPart.Parent==first)
assert(first.Humanoid.WalkSpeed==27)
first.Humanoid.WalkSpeed=10
assert(source.Humanoid.WalkSpeed==27)
source.Humanoid.WalkSpeed=31
p:LoadCharacter()
assert(p.Character~=first and p.Character.Humanoid.WalkSpeed==31)
assert(source.Parent==game.StarterPlayer)
print("cloned")
"#,
        );
        assert_eq!(last_line(&g), "cloned");
    }
}

#[test]
pub(super) fn legacy_play_exposes_a_template_before_first_spawn() {
    let dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let g = start(&dm);
    lua(
        &g,
        "print(game.StarterPlayer:FindFirstChild('StarterCharacter')~=nil)",
    );
    assert_eq!(last_line(&g), "true");
}

#[test]
pub(super) fn invalid_starter_character_preserves_current_player() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local first=p.Character
local source=game.StarterPlayer.StarterCharacter
source.Humanoid.Archivable=false
local ok,why=pcall(function() p:LoadCharacter() end)
print(ok, string.find(tostring(why),"StarterCharacter")~=nil, p.Character==first, first.Parent==workspace)
"#,
    );
    assert_eq!(last_line(&g), "false true true true");
}

#[test]
pub(super) fn persistent_gui_is_not_recloned_or_restarted_on_respawn() {
    let mut dm = baseplate();
    let starter = dm.get_service("StarterGui").unwrap();
    for (name, reset) in [("Overlay", false), ("Round", true)] {
        let gui = dm.create("ScreenGui").unwrap();
        dm.set_property(gui, "Name", sentez_types::Variant::String(name.into()))
            .unwrap();
        dm.set_property(gui, "ResetOnSpawn", sentez_types::Variant::Bool(reset))
            .unwrap();
        dm.set_parent(gui, Some(starter)).unwrap();
        let script = dm.create("LocalScript").unwrap();
        dm.set_property(
            script,
            "Source",
            sentez_types::Variant::String("print(script.Parent.Name)".into()),
        )
        .unwrap();
        dm.set_parent(script, Some(gui)).unwrap();
    }
    let g = start(&dm);
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local pg=p.PlayerGui
local old=pg.Overlay
local temp=pg.Round
local extra=Instance.new('ScreenGui',pg)
extra.ResetOnSpawn=false
extra.Name='User'
p:LoadCharacter()
print(pg.Overlay==old,pg.Round~=temp,pg:FindFirstChild('User')==extra,#pg:GetChildren())
p:LoadCharacter()
print(pg.Overlay==old,#pg:GetChildren())
"#,
    );
    let logs = all_lines(&g);
    assert!(logs.contains(&"true true true 3".to_owned()), "{logs:?}");
    assert_eq!(logs.last().unwrap(), "true 3");
    assert_eq!(logs.iter().filter(|s| s.as_str() == "Overlay").count(), 1);
    assert_eq!(logs.iter().filter(|s| s.as_str() == "Round").count(), 3);
}

#[test]
pub(super) fn player_gui_exists_before_spawn_and_respects_service_reset_setting() {
    let mut dm = baseplate();
    let starter = dm.get_service("StarterGui").unwrap();
    dm.set_property(
        starter,
        "ResetPlayerGuiOnSpawn",
        sentez_types::Variant::Bool(false),
    )
    .unwrap();
    let parent = player_scripts(&dm);
    let id = dm.create("LocalScript").unwrap();
    dm.set_property(
        id,
        "Source",
        sentez_types::Variant::String(
            "local p=game.Players.LocalPlayer; Instance.new('Folder',p.PlayerGui).Name='Before'"
                .into(),
        ),
    )
    .unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
    let g = start(&dm);
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local before=p.PlayerGui:FindFirstChild('Before')
local hud=Instance.new('ScreenGui',p.PlayerGui)
p:LoadCharacter()
print(before~=nil,p.PlayerGui:FindFirstChild('Before')==before,p.PlayerGui:FindFirstChildOfClass('ScreenGui')==hud)
"#,
    );
    assert_eq!(last_line(&g), "true true true");
}
