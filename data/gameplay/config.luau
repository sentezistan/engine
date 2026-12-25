-- The client bootstrap fills this table from the project's TOML settings.
if script.Parent:IsA('PlayerScripts') then
    return require(game:GetService('StarterPlayer').StarterPlayerScripts.Config)
end
return {}
