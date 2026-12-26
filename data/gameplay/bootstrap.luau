-- Private startup code. Editable modules run through ordinary require.
local engine, methods = ...
local settings = engine.config.player
local names, messages = settings.names, settings.messages
engine.joinHooks = {}
local container = game:GetService('StarterPlayer'):FindFirstChildOfClass(names.container_class)
if not container then return end

local function available(name)
    local item=container:FindFirstChild(name)
    if item and item:IsA('ModuleScript') and item.Source:find('%S') then return item end
end
local settingsModule=available(names.config_module)
if not settingsModule then return end
local config = require(settingsModule)
for key, value in engine.config do
    if config[key] == nil then config[key] = value end
end
config.feel = engine.feel
local projection=available(names.projection_module)
if projection then methods.Camera = require(projection) end
if not engine.client then return end

local source = available(names.player_module)
if not source then return end
local function start()
    local player = require(source)
    if type(player) ~= 'table' or type(player.install) ~= 'function' then return end
    local camera, controls = player.install()
    if controls then table.insert(engine.joinHooks, controls.start) end
    if not camera then return end

    local cfg = config.camera.play
    local size = Vector2.new(cfg.viewport_width, cfg.viewport_height)
    function engine.view(w,h,dx,dy,wheel)
        size = Vector2.new(math.max(w,1),math.max(h,1))
        local cam = workspace.CurrentCamera
        if cam then engine.set(cam,'ViewportSize',size) end
        camera.view(dx,dy,wheel)
    end
    function engine.camera(character, humanoid)
        local cam = workspace.CurrentCamera
        if not cam then
            cam = Instance.new('Camera',workspace)
            workspace.CurrentCamera = cam
        end
        engine.set(cam,'ViewportSize',size)
        if not engine.assigned(cam,'CameraType') then cam.CameraType = Enum.CameraType.Custom end
        return camera.start(character, humanoid)
    end
    function engine.blurCamera()
        if camera.blur then camera.blur() end
    end
end
local ok, err = pcall(start)
if not ok then warn(messages.player_module_failed .. tostring(err)) end
