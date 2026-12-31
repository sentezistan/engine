use super::*;
use sentez_dom::character::CONFIG;
use sentez_types::{names, Variant};

fn scene(name: &str, enabled: bool) -> sentez_dom::DataModel {
    let template = templates::builtin()
        .into_iter()
        .find(|t| t.name == name)
        .unwrap();
    templates::instantiate_with_character(sentez_reflection::embedded(), &template, enabled).unwrap()
}

#[test]
fn scene_and_character_selection_are_independent() {
    let g = start(&scene("Baseplate", false));
    lua(
        &g,
        r#"
        assert(workspace.Baseplate)
        assert(not workspace:FindFirstChildOfClass("SpawnLocation"))
        assert(not game.Players.LocalPlayer.Character)
        assert(not game.StarterPlayer:FindFirstChild("CharacterPackage"))
        assert(not game.StarterPlayer:FindFirstChild("StarterCharacter"))
        "#,
    );
    let g = start(&scene("Empty", true));
    lua(
        &g,
        r#"
        assert(not workspace:FindFirstChild("Baseplate"))
        assert(game.Players.LocalPlayer.Character.Humanoid)
        assert(game.StarterPlayer.CharacterPackage.MovementRules)
        "#,
    );
}

#[test]
fn removing_the_package_does_not_restore_legacy_motion() {
    let mut dm = baseplate();
    let starter = dm.find_service(names::StarterPlayer).unwrap();
    let folder = dm
        .find_first_child(starter, &CONFIG.package_folder, false)
        .unwrap();
    dm.destroy(folder);
    let g = start(&dm);
    lua(&g, "assert(game.Players.LocalPlayer.Character == nil)");
}

#[test]
fn edited_rules_survive_save_and_control_damage_and_movement() {
    let mut dm = baseplate();
    let starter = dm.find_service(names::StarterPlayer).unwrap();
    let folder = dm
        .find_first_child(starter, &CONFIG.package_folder, false)
        .unwrap();
    for (name, from, to) in [
        (&CONFIG.life_rules, "return amount", "return amount / 2"),
        (
            &CONFIG.movement_rules,
            "return speed, rate",
            "return 0, rate",
        ),
    ] {
        let id = dm.find_first_child(folder, name, false).unwrap();
        let source = dm.property(id, names::Source).unwrap();
        let text = source.as_str().unwrap();
        assert!(text.contains(from));
        dm.set_property(id, names::Source, Variant::String(text.replace(from, to)))
            .unwrap();
    }
    let g = start(&dm);
    frames(&g, 60);
    lua(
        &g,
        r#"
        local c = game.Players.LocalPlayer.Character
        local shield = c:FindFirstChildOfClass("ForceField")
        if shield then shield:Destroy() end
        local before = c.Humanoid.Health
        c.Humanoid:TakeDamage(20)
        assert(c.Humanoid.Health == before - 10)
        _G.startPosition = c.PrimaryPart.Position
        "#,
    );
    key(&g, "W", true);
    frames(&g, 20);
    lua(
        &g,
        r#"
        local c = game.Players.LocalPlayer.Character
        assert(c.Humanoid.MoveDirection.Magnitude > 0)
        local delta = c.PrimaryPart.Position - _G.startPosition
        assert(math.abs(delta.X) < 0.001 and math.abs(delta.Z) < 0.001)
        "#,
    );
}

#[test]
fn grace_period_and_buffer_are_per_spawn_and_consumed_once() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
        local build = require(game.StarterPlayer.CharacterPackage.MovementRules)
        local feel = {coyote_time=0.1, jump_buffer=0.1, landing_recovery=0}
        local jump = build(feel).jump
        local other = build(feel).jump
        local function step(controller, ground, press, dt)
            return controller(dt, ground, press, false, true, false, 0, false)
        end
        assert(not step(jump, true, false, 0.01))
        assert(step(jump, false, true, 0.02))
        assert(not step(jump, false, false, 0.01))
        assert(not step(other, false, true, 0.01))
        assert(step(other, true, false, 0.01))
        assert(not step(other, true, false, 0.01))
        assert(not step(other, false, true, 0.2))
        assert(not step(other, false, false, 0.2))
        assert(not step(other, true, false, 0.01))
        "#,
    );
}

#[test]
fn unregistered_folder_does_not_run_as_a_package() {
    let mut dm = baseplate();
    dm.set_metadata(&CONFIG.package_metadata, None);
    let starter = dm.find_service(names::StarterPlayer).unwrap();
    let folder = dm
        .find_first_child(starter, &CONFIG.package_folder, false)
        .unwrap();
    let id = dm
        .find_first_child(folder, &CONFIG.life_rules, false)
        .unwrap();
    let trap = Variant::String("error('unregistered package')".into());
    dm.set_property(id, names::Source, trap).unwrap();
    let g = start(&dm);
    lua(&g, "assert(game.Players.LocalPlayer.Character.Humanoid)");
}
