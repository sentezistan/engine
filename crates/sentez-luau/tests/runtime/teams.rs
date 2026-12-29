use super::*;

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
