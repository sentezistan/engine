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
local cfg=Config.camera.play
local function mix(a,b,t) return a+(b-a)*t end
local function rate(k,dt) return 1-math.exp(-k*dt) end
local uis=game:GetService('UserInputService')
local sensitivity=1
local yaw,pitch,zoom=0,cfg.initial_pitch,cfg.initial_zoom
local width,height=cfg.viewport_width,cfg.viewport_height
function engine.view(w,h,dx,dy,wheel)
    width,height=math.max(w,1),math.max(h,1)
    yaw-=dx*cfg.yaw_sensitivity*sensitivity
    pitch=math.clamp(pitch+dy*cfg.pitch_sensitivity*sensitivity,cfg.pitch_min,cfg.pitch_max)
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
    local preset=game:GetService('StarterPlayer'):GetAttribute(cfg.preset_attribute) or cfg.default_preset
    local shoulder=preset~=cfg.classic
    local side,offset,arm,ads,sprint=1,cfg.shoulder_offset,cfg.arm_length,0,0
    local aiming=false
    local function aim(value)
        aiming=value
        h:SetAttribute(engine.feel.aim_attribute,value)
    end
    engine.blurCamera=function() aim(false) end
    local begin=uis.InputBegan:Connect(function(item,used)
        if used or not shoulder then return end
        if item.KeyCode==Enum.KeyCode[cfg.shoulder_key] then side=-side end
        if item.UserInputType==Enum.UserInputType.MouseButton2 then aim(true) end
    end)
    local finish=uis.InputEnded:Connect(function(item)
        if item.UserInputType==Enum.UserInputType.MouseButton2 then aim(false) end
    end)
    local locked=false
    local function capture(on)
        if locked==on then return end
        locked=on
        uis.MouseBehavior=on and Enum.MouseBehavior.LockCenter or Enum.MouseBehavior.Default
        uis.MouseIconEnabled=not on
        if not on then
            aim(false)
            sensitivity=1
            if c.PrimaryPart then c.PrimaryPart.LocalTransparencyModifier=0 end
        end
    end
    local function spring(current,part,dt)
        local goal=part.Position+V(0,cfg.pivot_height-(h:GetAttribute(Config.animate.crouch_attribute) and cfg.crouch_drop or 0),0)
        if not focus or (goal-focus).Magnitude>cfg.arm_length then focus=goal end
        local horizontal=rate(cfg.horizontal_rate,dt)
        focus=V(mix(focus.X,goal.X,horizontal),mix(focus.Y,goal.Y,rate(cfg.vertical_rate,dt)),mix(focus.Z,goal.Z,horizontal))
        ads=math.clamp(ads+(aiming and dt or -dt)/cfg.ads_seconds,0,1)
        local t=ads*ads*(cfg.smooth_coefficient-2*ads)
        sensitivity=mix(1,cfg.ads_sensitivity,t)
        sprint=mix(sprint,h:GetAttribute(engine.feel.sprint_attribute) and 1 or 0,rate(cfg.shoulder_rate,dt))
        current.FieldOfView=mix(mix(cfg.fov,cfg.sprint_fov,sprint),cfg.ads_fov,t)
        offset=mix(offset,side*mix(cfg.shoulder_offset,cfg.ads_offset,t),rate(cfg.shoulder_rate,dt))
        local back=V(math.sin(yaw)*math.cos(pitch),math.sin(pitch),math.cos(yaw)*math.cos(pitch))
        local right=V(math.cos(yaw),0,-math.sin(yaw))
        local vector=back*mix(cfg.arm_length,cfg.ads_length,t)+right*offset
        local hit=workspace:Spherecast(focus,cfg.probe_radius,vector,params)
        local length=hit and math.max(cfg.collision_min_arm,hit.Distance-cfg.collision_margin) or vector.Magnitude
        arm=mix(arm,length,rate(length<arm and cfg.retract_rate or cfg.extend_rate,dt))
        if hit then arm=math.min(arm,math.max(cfg.collision_min_arm,hit.Distance)) end
        local eye=focus+vector.Unit*arm
        local target=eye-back*arm
        current.Focus=CFrame.new(target)
        current.CFrame=CFrame.lookAt(eye,target)
        local fade=cfg.fade_amount*math.clamp(1-arm/cfg.fade_distance,0,1)
        if c.PrimaryPart.LocalTransparencyModifier~=fade then c.PrimaryPart.LocalTransparencyModifier=fade end
    end
    local function update(dt)
        local current=workspace.CurrentCamera
        if not current then return end
        local kind=current.CameraType.Name
        local custom=shoulder and kind=='Custom'
        capture(custom)
        if kind=='Scriptable' or kind=='Fixed' then return end
        local subject=current.CameraSubject
        if not subject then return end
        local part=subject:IsA('Humanoid') and subject.RootPart or subject
        if not part:IsA('BasePart') then return end
        if custom then spring(current,part,dt); return end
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
    return function() conn:Disconnect();begin:Disconnect();finish:Disconnect();capture(false);engine.blurCamera=nil end
end

end
return module
