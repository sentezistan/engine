--[[ ClientBootstrap: run once per session outside Edit. It requires and installs the Players service module
(characters, Humanoid, movement, input) and, on the client, PlayerModule (controls and camera). Nothing else is
started by the engine: a missing or broken module only disables what it provides. ]]
local engine, methods = ...
local settings = engine.config.player
local names, messages = settings.names, settings.messages
engine.installed = {}
engine.joinHooks = {}
local container = game:GetService('StarterPlayer'):FindFirstChildOfClass(names.container_class)
local function load(name, missing, failed)
    local source = container and container:FindFirstChild(name)
    if not source then
        warn(missing)
        return
    end
    local ok, module = pcall(require, source)
    if ok and type(module) == 'table' and type(module.install) == 'function' then ok, module = pcall(module.install) end
    if not ok then warn(failed .. tostring(module)) end
end
load(names.services_module, messages.services_missing, messages.services_failed)
if engine.client then load(names.player_module, messages.player_module_missing, messages.player_module_failed) end
