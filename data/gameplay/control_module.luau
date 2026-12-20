--[[ ControlModule: keyboard movement for the local player. Requires: Config.
Public: Enable(), Disable(), GetMoveVector(). The state lives in engine.controlState so every copy of this module shares it. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)
function module.Enable()
    local state=engine.controlState
    if not state.enabled and state.bind then state.bind() end
    state.enabled=true
end
function module.Disable()
    local state=engine.controlState
    state.enabled=false
    if state.unbind then state.unbind() end
end
function module.GetMoveVector() return engine.controlState.moveVector end
function module.install()
    if engine.installed[script.Name] then return end
    engine.installed[script.Name] = true
    engine.controlState = {enabled=true, moveVector=Vector3.new()}
end
function module.start(p,scripts)
    local settings=Config.player
    local names,input,keys=settings.names,settings.input,settings.input.keys
    if scripts:FindFirstChild(names.control_script) or scripts:FindFirstChild(names.loader_script) then return end
    local cas=game:GetService('ContextActionService')
    local held={}
    local state=engine.controlState
    local active=false
    local function handle(_,state,inputObject)
        local key=inputObject.KeyCode.Name
        held[key]=state==Enum.UserInputState.Begin and 1 or 0
        active=true
        return Enum.ContextActionResult.Pass
    end
    local K=Enum.KeyCode
    local f=engine.feel
    local function gait(h,walking,sprinting,crouching)
        local d=engine.record(h)
        d.gait=crouching and f.max_crouch or walking and f.max_walk or sprinting and f.max_sprint or f.max_jog
        local function flag(name,value)
            if h:GetAttribute(name)~=value then h:SetAttribute(name,value) end
        end
        flag(Config.animate.crouch_attribute,crouching)
        flag(f.sprint_attribute,sprinting and not crouching and not walking)
    end
    state.bind=function()
        cas:BindActionAtPriority(names.movement_action,handle,false,input.action_priority,K[keys.forward],K[keys.left],K[keys.back],K[keys.right],K[keys.jump],K[keys.walk],K[keys.sprint],K[keys.crouch])
    end
    state.unbind=function()
        cas:UnbindAction(names.movement_action)
        table.clear(held)
        active=false
        state.moveVector=Vector3.new()
        local h=p.Character and p.Character:FindFirstChildOfClass('Humanoid')
        if h then gait(h,false,false,false); h:Move(state.moveVector); h.Jump=false end
    end
    if state.enabled then state.bind() end
    game:GetService('RunService').PreSimulation:Connect(function()
        if not state.enabled or not active or not p.Character then return end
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
        state.moveVector=v
        gait(h,held[keys.walk]==1,held[keys.sprint]==1 and v.Magnitude>0,held[keys.crouch]==1)
        h:Move(v)
        if held[keys.jump]==1 then h.Jump=true end
        active=v.Magnitude>0 or held[keys.jump]==1
    end)
end

return module
