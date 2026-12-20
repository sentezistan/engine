local module={}
function module.start(p,scripts,engine)
    module.camera(engine)
    local settings=engine.config.player
    local names,input,keys=settings.names,settings.input,settings.input.keys
    if scripts:FindFirstChild(names.control_script) or scripts:FindFirstChild(names.loader_script) then return end
    local cas=game:GetService('ContextActionService')
    local held={}
    local active=false
    local function handle(_,state,inputObject)
        local key=inputObject.KeyCode.Name
        held[key]=state==Enum.UserInputState.Begin and 1 or 0
        active=true
        return Enum.ContextActionResult.Pass
    end
    local K=Enum.KeyCode
    cas:BindActionAtPriority(names.movement_action,handle,false,input.action_priority,K[keys.forward],K[keys.left],K[keys.back],K[keys.right],K[keys.jump],K[keys.walk])
    game:GetService('RunService').PreSimulation:Connect(function()
        if not active or not p.Character then return end
        local h=p.Character:FindFirstChildOfClass('Humanoid')
        if not h then return end
        local x=(held[keys.right] or 0)-(held[keys.left] or 0)
        local z=(held[keys.back] or 0)-(held[keys.forward] or 0)
        local v=Vector3.new(x,0,z)
        local camera=workspace.CurrentCamera
        if camera then
            local look=camera.CFrame.LookVector
            local forward=Vector3.new(look.X,0,look.Z)
            if forward.Magnitude>input.dead_zone then v=camera.CFrame.RightVector*x-forward.Unit*z end
        end
        if v.Magnitude>0 then v=v.Unit end
        h:Move(v*(held[keys.walk]==1 and input.walk_scale or 1))
        if held[keys.jump]==1 then h.Jump=true end
        active=v.Magnitude>0 or held[keys.jump]==1
    end)
end
function module.camera(engine)
    local V=Vector3.new
local cfg=engine.config.player.camera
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
