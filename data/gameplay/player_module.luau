--[[ PlayerModule: the public entry of the default controls and camera, like Roblox's PlayerModule.
GetControls() and GetCameras() return the ControlModule and CameraModule. Removing or replacing this module
turns the default controls and camera off; characters still spawn (the native Players service does that). ]]
local module = {}
local found, settings = pcall(function() return script.Parent.Config end)
if not found or not settings:IsA('ModuleScript') or not settings.Source:find('%S') then return module end
local Config = require(script.Parent.Config)
if type(Config)~="table" or not Config.player then return module end
local function available(name)
    local item=script.Parent:FindFirstChild(name)
    return item and item:IsA('ModuleScript') and item.Source:find('%S')
end
local ControlModule = available(Config.player.names.control_module) and require(script.Parent.ControlModule)
local CameraModule = available(Config.player.names.camera_module) and require(script.Parent.CameraModule)
if type(CameraModule)=="table" and CameraModule.SetControls and type(ControlModule)=="table" and ControlModule.GetTarget then
    CameraModule:SetControls(ControlModule)
end

function module:GetControls() return ControlModule end
function module:GetCameras() return CameraModule end
return module
