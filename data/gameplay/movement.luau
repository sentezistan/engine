--[[ Movement: default player-script module. Requires: Config, Humanoid.
install() first installs what it requires, so the load order is the require graph. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)
local Humanoid = require(script.Parent.Humanoid)

function module.install()
    if engine.installed[script.Name] then return end
    engine.installed[script.Name] = true
    Humanoid.install()
local api=methods.Humanoid
local S=Enum.HumanoidStateType
local V=Vector3.new
local up=V(0,1,0)
local function flat(v) return V(v.X,0,v.Z) end
function api.Move(h,v,relative)
    local d=engine.record(h)
    d.target=nil
    if relative and workspace.CurrentCamera then v=workspace.CurrentCamera.CFrame:VectorToWorldSpace(v) end
    v=flat(v)
    d.direction=v.Magnitude>1 and v.Unit or v
    engine.set(h,'MoveDirection',d.direction)
end
function api.MoveTo(h,point,part)
    local d=engine.record(h)
    d.target,d.part,d.timeout=point,part,engine.feel.move_to_timeout
end
local f=engine.feel
local function approach(cur,want,rate,dt)
    if rate<=0 then return want end
    local diff,limit=want-cur,rate*dt
    if diff.Magnitude<=limit then return want end
    return cur+diff.Unit*limit
end
local function advance(c,h,d,dt)
    local root=c.PrimaryPart
    if not root or h.Health<=0 then return end
    local pos=root.Position
    if d.target then
        local goal=d.part and d.part.CFrame*d.target or d.target
        local delta=flat(goal-pos)
        d.timeout-=dt
        if delta.Magnitude<f.move_to_radius or d.timeout<=0 then
            h:Move(V())
            engine.fire(h,'MoveToFinished',delta.Magnitude<f.move_to_radius)
        else
            d.direction=delta.Unit
            engine.set(h,'MoveDirection',d.direction)
        end
    end
    local idle=h.Sit or h.PlatformStand
    local jumpPressed=h.Jump
    if jumpPressed then d.jumpBuffer=f.jump_buffer; h.Jump=false end
    local landing=d.recover>0
    local speed=idle and 0 or h.WalkSpeed*(landing and f.landing_speed_scale or 1)
    local crouch=h:GetAttribute(Config.animate.crouch_attribute)
    local capsule=crouch and f.crouch_height or f.capsule_height
    local lowered=(f.capsule_height-capsule)/2
    local want=d.direction*speed*((d.gait or f.max_jog)/f.reference_walk_speed)
    local rate
    if d.grounded then rate=want.Magnitude>0 and f.ground_accel or (f.ground_decel+f.ground_friction)
    else rate=want.Magnitude>0 and f.air_accel or f.air_decel end
    d.vel=approach(d.vel,want,rate,dt)
    local offset=d.vel*dt
    local height=h.HipHeight+root.Size.Y/2
    local minNormal=math.cos(math.rad(h.MaxSlopeAngle))
    if offset.Magnitude>0 then
        local wall=workspace:Blockcast(CFrame.new(pos-up*lowered),V(f.capsule_width,capsule,f.capsule_width),offset,d.params)
        if wall and wall.Normal.Y<minNormal then
            offset=offset.Unit*math.max(0,wall.Distance-f.wall_skin)
            d.vel=offset/dt
        end
    end
    local nextPos=pos+offset
    local snap=f.ground_snap
    local floor=workspace:Raycast(nextPos,-up*(height+math.max(snap,-d.velocity*dt+snap)),d.params)
    if floor and (floor.Normal.Y<minNormal or height-floor.Distance>f.step_height) then
        nextPos=pos
        d.vel=V()
        floor=workspace:Raycast(pos,-up*(height+snap),d.params)
        if floor and floor.Normal.Y<minNormal then floor=nil end
    end
    local grounded=floor and d.velocity<=0
    local gravity=workspace.Gravity
    local state=d.state
    local function launch()
        d.velocity=h.UseJumpPower and h.JumpPower*f.jump_velocity_scale or math.sqrt(2*gravity*h.JumpHeight)
        d.jumpBuffer,d.jumped,d.sinceGround=0,true,math.huge
        h:ChangeState(S.Jumping)
    end
    local wantsJump=jumpPressed or d.jumpBuffer>0 or state==S.Jumping
    if grounded then
        nextPos=V(nextPos.X,floor.Position.Y+height,nextPos.Z)
        d.velocity=0
        d.sinceGround,d.jumped=0,false
        if floor.Instance~=d.floor then
            d.floor=floor.Instance
            engine.fire(d.floor,'Touched',root)
            engine.fire(root,'Touched',d.floor)
        end
        if h.PlatformStand then h:ChangeState(S.PlatformStanding)
        elseif h.Sit then h:ChangeState(S.Seated)
        elseif state==S.PlatformStanding or state==S.Seated then h:ChangeState(S.GettingUp)
        elseif wantsJump and h:GetStateEnabled(S.Jumping) then launch()
        elseif state==S.Freefall then
            d.recover=d.airTime>f.coyote_time and f.landing_recovery or 0
            h:ChangeState(S.Landed)
        else h:ChangeState(S.Running) end
        d.airTime=0
    else
        d.floor=nil
        d.sinceGround+=dt
        d.airTime+=dt
        local coyote=wantsJump and not d.jumped and d.velocity<=0 and d.sinceGround<=f.coyote_time
        if coyote and not idle and h:GetStateEnabled(S.Jumping) then launch()
        elseif state~=S.Swimming and state~=S.Climbing then h:ChangeState(S.Freefall) end
    end
    d.grounded=grounded and true or false
    d.jumpBuffer=jumpPressed and d.jumpBuffer or math.max(0,d.jumpBuffer-dt)
    d.recover=math.max(0,d.recover-dt)
    if not grounded or d.velocity>0 then
        local dy=d.velocity*dt-gravity*dt*dt/2
        d.velocity-=gravity*dt
        if f.max_fall_speed>0 then d.velocity=math.max(d.velocity,-f.max_fall_speed) end
        if state==S.Swimming or state==S.Climbing then dy=speed*dt*f.climb_speed_scale; d.velocity=0 end
        if dy>0 and workspace:Raycast(nextPos,up*(f.ceiling_probe-lowered*2+dy),d.params) then dy=0;d.velocity=0 end
        nextPos+=up*dy
    end
    local cf=CFrame.new(nextPos)*root.CFrame.Rotation
    local aim=h:GetAttribute(f.aim_attribute) or h:GetAttribute(f.strafe_attribute)
    local facing=aim and workspace.CurrentCamera and flat(workspace.CurrentCamera.CFrame.LookVector) or offset
    local turn=h.AutoRotate and (aim or f.orient_to_movement) and facing.Magnitude>f.turn_min_offset
    if turn then
        local target=CFrame.lookAt(nextPos,nextPos+facing)
        cf=(aim or f.rotation_rate<=0) and target or cf:Lerp(target,1-math.exp(-f.rotation_rate*dt))
    end
    if turn or (nextPos-pos).Magnitude>f.move_epsilon then c:PivotTo(cf) end
    if nextPos.Y<workspace.FallenPartsDestroyHeight then h.Health=0 end
end
function engine.motion(h,c)
    local d=engine.record(h)
    local chosen=game:GetService('StarterPlayer'):GetAttribute(f.preset_attribute)
    engine.applyFeel(type(chosen)=='string' and chosen or f.default_preset)
    d.vel,d.grounded,d.jumpBuffer,d.sinceGround,d.airTime,d.recover,d.jumped,d.acc=V(),false,0,math.huge,0,0,false,0
    d.params=RaycastParams.new()
    d.params.FilterDescendantsInstances={c}
    d.params.RespectCanCollide=true
    for _,part in c:GetDescendants() do if part:IsA('BasePart') then part.Anchored=true end end
    local conn=game:GetService('RunService').PreSimulation:Connect(function(dt)
        d.acc=math.min(d.acc+dt,f.max_frame_time)
        while d.acc>=f.fixed_step-f.step_epsilon do
            advance(c,h,d,f.fixed_step)
            d.acc-=f.fixed_step
        end
    end)
    return function() conn:Disconnect() end
end

end
return module
