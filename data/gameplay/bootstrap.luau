-- Native services are installed before editable client scripts.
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
if container then
    require(container.CameraProjection).install()
end
if engine.client then load(names.player_module, messages.player_module_missing, messages.player_module_failed) end
