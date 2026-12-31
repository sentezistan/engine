use super::*;

#[test]
fn manual_state_survives_simulation_and_rejects_unrelated_enums() {
    let g = start(&baseplate());
    frames(&g, 60);
    lua(
        &g,
        r#"
local h = game.Players.LocalPlayer.Character.Humanoid
local states = Enum.HumanoidStateType
h.EvaluateStateMachine = false
assert(h:GetState() == states.FallingDown)
assert(not pcall(function() h:ChangeState(Enum.Material.Wood) end))
assert(not pcall(function() h:SetStateEnabled(Enum.Material.Wood, false) end))
local events = {}
h.Swimming:Connect(function(speed) table.insert(events, tostring(speed)) end)
h.StateChanged:Connect(function(_, to) table.insert(events, to.Name) end)
h:ChangeState(states.Swimming)
h:ChangeState(states.Swimming)
h:ChangeState(states.Physics)
assert(table.concat(events, ",") == "0,Swimming,0,Physics")
h:ChangeState(states.Flying)
_G.before = h.RootPart.Position
h:Move(Vector3.new(1, 0, 0))
print("humanoid ready")
"#,
    );
    assert_eq!(last_line(&g), "humanoid ready");
    frames(&g, 10);
    lua(
        &g,
        r#"
local h = game.Players.LocalPlayer.Character.Humanoid
assert(h:GetState() == Enum.HumanoidStateType.Flying)
assert((h.RootPart.Position - _G.before).Magnitude < 0.01)
h.EvaluateStateMachine = true
assert(h:GetState() == Enum.HumanoidStateType.Running)
print("humanoid verified")
"#,
    );
    assert_eq!(last_line(&g), "humanoid verified");
}

#[test]
pub(super) fn native_humanoid_damage_and_terminal_state() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local c=game.Players.LocalPlayer.Character
local h=c.Humanoid
local shield=c:FindFirstChildOfClass('ForceField') or Instance.new('ForceField',c)
local log={}
h.HealthChanged:Connect(function(hp) table.insert(log,tostring(hp)) end)
h.StateChanged:Connect(function(_,s) table.insert(log,s.Name) end)
h.Died:Connect(function() table.insert(log,'Died') end)
h:TakeDamage(30)
assert(h.Health==h.MaxHealth)
shield:Destroy()
h:ChangeState(Enum.HumanoidStateType.Seated)
h:TakeDamage(25)
h:TakeDamage(500)
h:TakeDamage(10)
h:ChangeState(Enum.HumanoidStateType.Running)
print(table.concat(log,','),h:GetState().Name)
"#,
    );
    assert_eq!(last_line(&g), "Seated,75,0,Dead,Died Dead");
}

#[test]
pub(super) fn standalone_health_clamps_and_fires_without_a_player() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local h=Instance.new('Humanoid')
h.HealthChanged:Connect(function(v) print('hp',v) end)
h.MaxHealth=30
assert(h.Health==30)
h.Health=0
h.Health=10
print(h.Health,h:GetState().Name)
h:Destroy()
"#,
    );
    assert!(all_lines(&g).iter().any(|v| v == "hp 30"));
    assert_eq!(last_line(&g), "0 Dead");
}

#[test]
pub(super) fn manual_reload_cancels_old_death_timer() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
 local ps=game.Players
 local p=ps.LocalPlayer
 ps.RespawnTime=0.05
 local old=p.Character
 local events={}
 p.CharacterRemoving:Connect(function(c) assert(c==old);table.insert(events,'remove') end)
 p.CharacterAdded:Connect(function(c) assert(ps:GetPlayerFromCharacter(c)==p);table.insert(events,'add') end)
 old.Humanoid.Health=0
 p:LoadCharacterAsync()
 p.Character:SetAttribute('Manual',true)
 print(table.concat(events,','))
 "#,
    );
    assert_eq!(last_line(&g), "remove,add");
    frames(&g, 12);
    lua(
        &g,
        "print(game.Players.LocalPlayer.Character:GetAttribute('Manual'))",
    );
    assert_eq!(last_line(&g), "true");
}

#[test]
pub(super) fn falling_state_emits_enter_and_exit() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
        local h=game.Players.LocalPlayer.Character.Humanoid
        local states=Enum.HumanoidStateType
        local values={}
        h.FallingDown:Connect(function(on) table.insert(values,on) end)
        h:ChangeState(states.FallingDown)
        h:ChangeState(states.GettingUp)
        assert(#values==2 and values[1] and not values[2])
    "#,
    );
}

#[test]
pub(super) fn pending_respawn_respects_a_departed_player() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
        local p=game.Players.LocalPlayer
        game.Players.RespawnTime=0.05
        _G.before=p.Character
        p.Character.Humanoid.Health=0
        p.Parent=nil
    "#,
    );
    frames(&g, 15);
    lua(&g, "assert(game.Players.LocalPlayer.Character==_G.before)");
}
