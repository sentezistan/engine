local module = {}
local controls
function module:SetControls(source)
    controls=source
end
local Config = require(script.Parent.Config)
local V = Vector3.new
local cfg=Config.camera.play
local function mix(a,b,t) return a+(b-a)*t end
local function rate(k,dt) return 1-math.exp(-k*dt) end
local uis=game:GetService('UserInputService')
local sensitivity=1
local yaw,pitch,zoom=0,cfg.initial_pitch,cfg.initial_zoom
local function view(dx,dy,wheel)
    yaw-=dx*cfg.yaw_sensitivity*sensitivity
    pitch=math.clamp(pitch+dy*cfg.pitch_sensitivity*sensitivity,cfg.pitch_min,cfg.pitch_max)
    zoom=math.clamp(zoom*math.exp(-wheel*cfg.wheel_sensitivity),cfg.zoom_min,cfg.zoom_max)
end
local function start(c,h)
    local player=game:GetService("Players").LocalPlayer
    local cam=workspace.CurrentCamera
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
        if value and controls and controls:GetTarget()~=c then return end
        aiming=value
        h:SetAttribute(Config.feel.aim_attribute,value)
    end
    local blur=uis.WindowFocusReleased:Connect(function() aim(false) end)
    local scroll=uis.InputChanged:Connect(function(item,used)
        if not used and item.UserInputType==Enum.UserInputType.MouseWheel then view(0,0,item.Position.Z) end
    end)
    local begin=uis.InputBegan:Connect(function(item,used)
        if used or not shoulder then return end
        if item.KeyCode==Enum.KeyCode[cfg.shoulder_key] then side=-side end
        if item.UserInputType==Enum.UserInputType.MouseButton2 then aim(true) end
    end)
    local finish=uis.InputEnded:Connect(function(item)
        if item.UserInputType==Enum.UserInputType.MouseButton2 then aim(false) end
    end)
    local locked,inFirstPerson=false,false
    local faded={}
    local function fadeCharacter(model, amount)
        for part,entry in pairs(faded) do
            if not model or amount<=0 or not part:IsDescendantOf(model) then
                if part.LocalTransparencyModifier==entry.applied then
                    part.LocalTransparencyModifier=entry.original
                end
                faded[part]=nil
            end
        end
        if not model or amount<=0 then return end
        for _,part in ipairs(model:GetDescendants()) do
            -- What the hand holds stays in view in first person.
            if part:IsA('BasePart') and not part:FindFirstAncestorWhichIsA('Tool') then
                local current=part.LocalTransparencyModifier
                local entry=faded[part]
                if not entry then
                    entry={original=current,applied=current}
                    faded[part]=entry
                end
                if current==entry.applied then
                    part.LocalTransparencyModifier=math.max(entry.original,amount)
                    entry.applied=part.LocalTransparencyModifier
                end
            end
        end
    end
    local function capture(on)
        if locked==on then return end
        locked=on
        uis.MouseBehavior=on and Enum.MouseBehavior.LockCenter or Enum.MouseBehavior.Default
        uis.MouseIconEnabled=not on
        if not on then
            aim(false)
            sensitivity=1
            fadeCharacter(nil,0)
        end
    end
    local function clearDistance(vector)
        local hit=workspace:Spherecast(focus,cfg.probe_radius,vector,params)
        if not hit then return vector.Magnitude,false end
        return math.max(cfg.collision_min_arm,hit.Distance-cfg.collision_margin),true
    end
    local function spring(current,part,dt)
        local goal=part.Position+V(0,cfg.pivot_height-(h:GetAttribute(Config.animate.crouch_attribute) and cfg.crouch_drop or 0),0)
        if not focus or (goal-focus).Magnitude>cfg.arm_length then focus=goal end
        local horizontal=rate(cfg.horizontal_rate,dt)
        focus=V(mix(focus.X,goal.X,horizontal),mix(focus.Y,goal.Y,rate(cfg.vertical_rate,dt)),mix(focus.Z,goal.Z,horizontal))
        ads=math.clamp(ads+(aiming and dt or -dt)/cfg.ads_seconds,0,1)
        local t=ads*ads*(cfg.smooth_coefficient-2*ads)
        sensitivity=mix(1,cfg.ads_sensitivity,t)
        sprint=mix(sprint,h:GetAttribute(Config.feel.sprint_attribute) and 1 or 0,rate(cfg.shoulder_rate,dt))
        current.FieldOfView=mix(mix(cfg.fov,cfg.sprint_fov,sprint),cfg.ads_fov,t)
        offset=mix(offset,side*mix(cfg.shoulder_offset,cfg.ads_offset,t),rate(cfg.shoulder_rate,dt))
        local back=V(math.sin(yaw)*math.cos(pitch),math.sin(pitch),math.cos(yaw)*math.cos(pitch))
        local right=V(math.cos(yaw),0,-math.sin(yaw))
        local vector=back*mix(cfg.arm_length,cfg.ads_length,t)+right*offset
        local length,blocked=clearDistance(vector)
        arm=mix(arm,length,rate(length<arm and cfg.retract_rate or cfg.extend_rate,dt))
        if blocked then arm=math.min(arm,length) end
        local eye=focus+vector.Unit*arm
        local target=eye-back*arm
        current.Focus=CFrame.new(target)
        current.CFrame=CFrame.lookAt(eye,target)
        local fade=cfg.fade_amount*math.clamp(1-arm/cfg.fade_distance,0,1)
        fadeCharacter(c,fade)
    end
    local function update(dt)
        local delta=uis:GetMouseDelta()
        view(delta.X,delta.Y,0)
        local current=workspace.CurrentCamera
        local kind=current and current.CameraType.Name
        local subject=current and current.CameraSubject
        local part=subject
        if subject and subject:IsA('Humanoid') then part=subject.RootPart end
        if not part or not part:IsA('BasePart') or kind=='Scriptable' or kind=='Fixed' then
            capture(false)
            return
        end
        local custom=shoulder and kind=='Custom'
        local near=player.CameraMinZoomDistance
        local far=player.CameraMaxZoomDistance
        if near<=0 then near=cfg.zoom_min end
        if far<=0 then far=cfg.zoom_max end
        zoom=math.clamp(zoom,near,math.max(near,far))
        local first=kind=='Custom' and (player.CameraMode==Enum.CameraMode.LockFirstPerson or (not shoulder and zoom<=cfg.first_person_distance))
        capture(custom or first)
        inFirstPerson=first
        if first then
            local eye=part.Position+V(0,cfg.focus_height,0)
            local back=V(math.sin(yaw)*math.cos(pitch),math.sin(pitch),math.cos(yaw)*math.cos(pitch))
            current.CFrame=CFrame.lookAt(eye,eye-back)
            current.Focus=CFrame.new(eye-back)
            fadeCharacter(c,1)
            focus=nil
            return
        end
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
        local distance,blocked=clearDistance(arm)
        if blocked then arm=arm.Unit*distance end
        current.Focus=CFrame.new(focus)
        current.CFrame=CFrame.lookAt(focus+arm,focus)
    end
    -- Aiming or strafing turns the character with the camera, as shift lock does.
    local autoRotate
    local function face(on)
        if not on then
            if autoRotate~=nil then h.AutoRotate=autoRotate; autoRotate=nil end
            return
        end
        if autoRotate==nil then autoRotate=h.AutoRotate; h.AutoRotate=false end
        local root,current=c.PrimaryPart or h.RootPart,workspace.CurrentCamera
        if not autoRotate or not root or not current or h.Health<=0 or h.Sit then return end
        local look=current.CFrame.LookVector
        local flat=V(look.X,0,look.Z)
        if flat.Magnitude>0 then
            c:PivotTo(CFrame.lookAt(root.Position,root.Position+flat.Unit))
        end
    end
    local function step(dt)
        local driving=not controls or controls:GetTarget()==c
        if not driving and aiming then aim(false) end
        update(dt)
        face(driving and (inFirstPerson or h:GetAttribute(Config.feel.aim_attribute) or h:GetAttribute(Config.feel.strafe_attribute)))
    end
    step(0)
    local conn=game:GetService('RunService').RenderStepped:Connect(step)
    return function() conn:Disconnect();begin:Disconnect();finish:Disconnect();blur:Disconnect();scroll:Disconnect();capture(false);face(false) end
end

if script.Parent:IsA('PlayerScripts') then
    local player=game:GetService('Players').LocalPlayer
    local cleanup
    local function stop()
        if cleanup then cleanup();cleanup=nil end
    end
    local function follow(character)
        stop()
        local humanoid=character:FindFirstChildOfClass('Humanoid')
        if not humanoid then return end
        if not workspace.CurrentCamera then
            local camera=Instance.new('Camera',workspace)
            camera.CameraType=Enum.CameraType.Custom
            workspace.CurrentCamera=camera
        end
        cleanup=start(character,humanoid)
    end
    player.CharacterAdded:Connect(follow)
    player.CharacterRemoving:Connect(stop)
    if player.Character then follow(player.Character) end
end
return module
