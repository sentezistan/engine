use super::*;

#[test]
fn join_balances_before_spawn_and_reload_preserves_script_choices() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local teams = game:GetService("Teams")
local players = game:GetService("Players")
local function team(name, color, auto)
    local t = Instance.new("Team", teams)
    t.Name, t.TeamColor, t.AutoAssignable = name, color, auto
    return t
end
local manual = team("Manual", 21, false)
local busy = team("Busy", 23, true)
local open = team("Open", 24, true)
team("Tie", 25, true)
local other = Instance.new("Player", players)
other.Team = busy
local function pad(x, color, neutral)
    local s = Instance.new("SpawnLocation", workspace)
    s.Anchored = true
    s.Position = Vector3.new(x, 5, 0)
    s.TeamColor, s.Neutral = color, neutral
end
pad(20, 21, false)
pad(40, 24, false)
pad(60, 23, true)
open.PlayerAdded:Connect(function(p) print("joined", p == players.LocalPlayer) end)
players.PlayerAdded:Connect(function(p)
    print(p.Team.Name)
    p.CharacterAdded:Connect(function(c) print(c.PrimaryPart.Position.X) end)
end)
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(
        r#"
local p = game.Players.LocalPlayer
p.Team = game:GetService("Teams").Manual
p:LoadCharacter()
p.Neutral = true
p:LoadCharacter()
"#,
        "test",
        None,
    )
    .unwrap();
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["joined true", "Open", "40", "20", "60"]);
}

#[test]
fn team_lifecycle_tracks_color_neutrality_and_parenting() {
    let lines = run(r#"
        local teams = game:GetService("Teams")
        local players = game:GetService("Players")
        local team = Instance.new("Team", teams)
        team.TeamColor = 21
        local player = Instance.new("Player", players)
        assert(player.Neutral and player.Team == nil)
        team.PlayerAdded:Connect(function(p) assert(p == player) print("added") end)
        team.PlayerRemoved:Connect(function(p) assert(p == player) print("removed") end)
        player.Team = team
        assert(not player.Neutral and player.TeamColor == team.TeamColor)
        print(#team:GetPlayers())
        player.Team = nil
        player.Neutral = false
        team.Parent = nil
        assert(player.Team == nil)
        team.Parent = teams
        team.TeamColor = 23
        print(#team:GetPlayers())
    "#);
    assert_eq!(
        lines,
        ["added", "1", "removed", "added", "removed", "added", "removed", "0"]
    );
}

#[test]
fn rebalance_skips_neutral_players_and_manual_teams() {
    let lines = run(r#"
        local teams = game:GetService("Teams")
        local players = game:GetService("Players")
        teams:RebalanceTeams()
        Instance.new("Folder", teams)
        local function team(color)
            local t = Instance.new("Team", teams)
            t.TeamColor = color
            return t
        end
        local a,b,c = team(21),team(23),team(24)
        c.AutoAssignable = false
        local neutral = Instance.new("Player", players)
        local manual = Instance.new("Player", players)
        manual.Team = c
        for i = 1, 5 do
            local p = Instance.new("Player", players)
            p.Team = b
        end
        teams:RebalanceTeams()
        assert(neutral.Team == nil and manual.Team == c)
        print(#teams:GetTeams(), #players:GetPlayers())
        print(#a:GetPlayers(), #b:GetPlayers(), #c:GetPlayers())
    "#);
    assert_eq!(lines, ["3 7", "3 2 1"]);
}
