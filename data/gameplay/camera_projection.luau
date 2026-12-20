--[[ CameraProjection: Camera:WorldToViewportPoint and ViewportPointToRay, needed in Run and Play. Requires: Config. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)

function module.install()
    if engine.installed[script.Name] then return end
    engine.installed[script.Name] = true
local api={}
methods.Camera=api
local V=Vector3.new
local limits=Config.player.camera
local function lens(cam)
    local s=cam.ViewportSize
    return s.X/2,s.Y/2,s.Y/2/math.tan(math.rad(math.clamp(cam.FieldOfView,limits.fov_min,limits.fov_max))/2)
end
function api.WorldToViewportPoint(cam,point)
    local x,y,f=lens(cam)
    local p=cam.CFrame:PointToObjectSpace(point)
    local z=-p.Z
    local u,v=x+p.X*f/z,y-p.Y*f/z
    return V(u,v,z),z>0 and u>=0 and u<2*x and v>=0 and v<2*y
end
api.WorldToScreenPoint=api.WorldToViewportPoint
function api.ViewportPointToRay(cam,u,v,depth)
    local x,y,f=lens(cam)
    local dir=cam.CFrame:VectorToWorldSpace(V(u-x,y-v,-f)).Unit
    return Ray.new(cam.CFrame.Position+dir*(depth or 0),dir)
end
api.ScreenPointToRay=api.ViewportPointToRay
end
return module
