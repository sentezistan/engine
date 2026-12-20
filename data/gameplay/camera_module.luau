--[[ CameraModule: default player-script module. Requires: Config, CameraProjection.
install() first installs what it requires, so the load order is the require graph. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)
local CameraProjection = require(script.Parent.CameraProjection)

function module.install()
    if engine.installed[script.Name] then return end
    engine.installed[script.Name] = true
    CameraProjection.install()

    local V=Vector3.new
local cfg=Config.player.camera
local yaw,pitch,zoom=0,cfg.initial_pitch,cfg.initial_zoom
local width,height=cfg.viewport_width,cfg.viewport_height
function engine.view(w,h,dx,dy,wheel)
    width,height=math.max(w,1),math.max(h,1)
    yaw-=dx*cfg.yaw_sensitivity
    pitch=math.clamp(pitch+dy*cfg.pitch_sensitivity,cfg.pitch_min,cfg.pitch_max)
    zoom=math.clamp(zoom*math.exp(-wheel*cfg.wheel_sensitivity),cfg.zoom_min,cfg.zoom_max)
    local cam=workspace.CurrentCamera
    if cam then engine.set(cam,'ViewportSize',Vector2.new(width,height)) end
end
function engine.camera(c,h)
    local cam=workspace.CurrentCamera
    if not cam then cam=Instance.new('Camera',workspace);workspace.CurrentCamera=cam end
    engine.view(width,height,0,0,0)
    if not engine.assigned(cam,'CameraType') then cam.CameraType=Enum.CameraType.Custom end
    cam.CameraSubject=h
    local params=RaycastParams.new()
    params.FilterDescendantsInstances={c}
    params.RespectCanCollide=true
    local focus
    local function update(dt)
        local current=workspace.CurrentCamera
        if not current then return end
        local kind=current.CameraType.Name
        if kind=='Scriptable' or kind=='Fixed' then return end
        local subject=current.CameraSubject
        if not subject then return end
        local part=subject:IsA('Humanoid') and subject.RootPart or subject
        if not part:IsA('BasePart') then return end
        local target=part.Position+V(0,cfg.focus_height,0)
        local alpha=1-math.exp(-cfg.follow_rate*dt)
        focus=focus and (focus-target).Magnitude<zoom and focus:Lerp(target,alpha) or target
        if kind=='Follow' then
            local back=-part.CFrame.LookVector
            local delta=math.atan2(back.X,back.Z)-yaw
            yaw+=math.atan2(math.sin(delta),math.cos(delta))*alpha
        end
        local angle=kind=='Orbital' and math.clamp(pitch,cfg.orbital_pitch_min,cfg.orbital_pitch_max) or pitch
        local arm=V(math.sin(yaw)*math.cos(angle),math.sin(angle),math.cos(yaw)*math.cos(angle))*zoom
        local hit=workspace:Raycast(focus,arm,params)
        if hit then arm=arm.Unit*math.max(cfg.collision_min_arm,hit.Distance-cfg.collision_margin) end
        current.Focus=CFrame.new(focus)
        current.CFrame=CFrame.lookAt(focus+arm,focus)
    end
    update(0)
    local conn=game:GetService('RunService').RenderStepped:Connect(update)
    return function() conn:Disconnect() end
end

end
return module
