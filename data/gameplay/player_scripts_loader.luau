local found, entry = pcall(function() return script.Parent.PlayerModule end)
if found and entry:IsA('ModuleScript') and entry.Source:find('%S') then
    require(entry)
end
