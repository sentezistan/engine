--[[ ControlModule: keyboard movement for the local player. Requires: Config.
Public: Enable(), Disable(), GetMoveVector(). The state lives in engine.controlState so every copy of this module shares it. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)
function module.Enable() engine.controlState.enabled = true end
function module.Disable() engine.controlState.enabled = false end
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
    cas:BindActionAtPriority(names.movement_action,handle,false,input.action_priority,K[keys.forward],K[keys.left],K[keys.back],K[keys.right],K[keys.jump],K[keys.walk])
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
        h:Move(v*(held[keys.walk]==1 and input.walk_scale or 1))
        if held[keys.jump]==1 then h.Jump=true end
        active=v.Magnitude>0 or held[keys.jump]==1
    end)
end

return module
