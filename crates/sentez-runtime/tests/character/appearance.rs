use super::*;

pub(super) fn break_config(dm: &mut sentez_dom::DataModel) {
    let player = player_scripts(dm);
    let config = sentez_dom::starters::existing(dm, player, "Config").unwrap();
    dm.set_property(
        config,
        "Source",
        sentez_types::Variant::String("error('cfgboom')".into()),
    )
    .unwrap();
}

pub(super) fn animate_errors(g: &Game) -> Vec<String> {
    all_lines(g)
        .into_iter()
        .filter(|l| l.contains("Animate") && l.contains("cfgboom"))
        .collect()
}

#[test]
pub(super) fn broken_animate_config_errors_once_with_context_and_deleted_animate_is_silent() {
    let mut dm = baseplate();
    break_config(&mut dm);
    let g = start(&dm);
    frames(&g, 10);
    let errors = animate_errors(&g);
    assert_eq!(errors.len(), 1, "{:?}", all_lines(&g));
    assert!(
        errors[0].contains("Animate")
            && errors[0].contains("Config")
            && errors[0].contains("cfgboom")
    );

    let character = sentez_dom::starters::container(&dm, true).unwrap();
    dm.destroy(sentez_dom::starters::existing(&dm, character, "Animate").unwrap());
    let g = start(&dm);
    frames(&g, 10);
    assert!(animate_errors(&g).is_empty(), "{:?}", all_lines(&g));
}

pub(super) const APPEARANCE_PROBE: &str = r#"
local Players = game:GetService('Players')
_G.events = {}
local function note(s) table.insert(_G.events, s) end
Players.PlayerAdded:Connect(function(p)
    p.CharacterAdded:Connect(function() note('added:' .. tostring(p:HasAppearanceLoaded())) end)
    p.CharacterAppearanceLoaded:Connect(function() note('loaded:' .. tostring(p:HasAppearanceLoaded())) end)
end)
"#;

pub(super) fn add_script(
    dm: &mut sentez_dom::DataModel,
    service: &str,
    class: &str,
    name: &str,
    source: &str,
) {
    use sentez_types::Variant;
    let parent = dm.get_service(service).unwrap();
    let id = dm.create(class).unwrap();
    dm.set_property(id, "Name", Variant::String(name.into()))
        .unwrap();
    dm.set_property(id, "Source", Variant::String(source.into()))
        .unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
}

pub(super) fn events(g: &Game) -> String {
    lua(g, "print('E=' .. table.concat(_G.events, ','))");
    all_lines(g)
        .into_iter()
        .rev()
        .find_map(|l| l.strip_prefix("E=").map(str::to_owned))
        .unwrap()
}

#[test]
pub(super) fn appearance_is_a_phase_after_the_character_exists_and_survives_respawn() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    let g = start(&dm);
    frames(&g, 5);
    assert_eq!(events(&g), "added:false,loaded:true");
    lua(&g, "assert(game.Players.LocalPlayer:HasAppearanceLoaded())");
    lua(&g, "game.Players.LocalPlayer:LoadCharacter()");
    assert_eq!(
        events(&g),
        "added:false,loaded:true,added:false,loaded:true"
    );
    lua(&g, "game.Players.LocalPlayer.Character.Humanoid.Health = 0");
    frames(&g, 900);
    assert_eq!(
        events(&g).split(',').count(),
        6,
        "death respawn adds one more cycle: {}",
        events(&g)
    );
    lua(&g, "assert(game.Players.LocalPlayer:HasAppearanceLoaded())");
}

#[test]
pub(super) fn a_failure_between_character_and_appearance_is_not_reported_as_loaded() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    add_script(
        &mut dm,
        "StarterGui",
        "LocalScript",
        "Broken",
        "this is not luau",
    );
    let g = start(&dm);
    frames(&g, 5);
    assert_eq!(events(&g), "added:false");
    lua(
        &g,
        "local p = game.Players.LocalPlayer print('S=' .. tostring(p.Character ~= nil) .. tostring(p:HasAppearanceLoaded()))",
    );
    assert!(
        all_lines(&g).iter().any(|l| l == "S=truefalse"),
        "{:?}",
        all_lines(&g)
    );
}

#[test]
pub(super) fn stop_discards_the_appearance_state_and_the_next_play_starts_clean() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    let json = place::to_json(&dm).unwrap();
    for _ in 0..2 {
        let g = Game::from_json(&json).unwrap();
        g.start();
        frames(&g, 5);
        assert_eq!(events(&g), "added:false,loaded:true");
        g.runtime.shutdown();
        lua(
            &g,
            "local n = 0 for _, d in workspace:GetDescendants() do if d:IsA('Humanoid') then n += 1 end end print('N=' .. tostring(game.Players.LocalPlayer) .. ',' .. n)",
        );
        assert!(
            all_lines(&g).iter().any(|l| l == "N=nil,0"),
            "{:?}",
            all_lines(&g)
        );
    }
}
