--[[ PlayerModule: the public entry of the default controls and camera, like Roblox's PlayerModule.
GetControls() and GetCameras() return the ControlModule and CameraModule. Removing or replacing this module
turns the default controls and camera off; characters still spawn (the native Players service does that). ]]
local engine, methods = ...
local module = {}
local ControlModule = script.Parent:FindFirstChild(engine.config.player.names.control_module) and require(script.Parent.ControlModule)
local CameraModule = require(script.Parent.CameraModule)
function module.install()
    CameraModule.install()
    if ControlModule then
        ControlModule.install()
        table.insert(engine.joinHooks, ControlModule.start)
    end
end
function module:GetControls() return ControlModule end
function module:GetCameras() return CameraModule end
return module
