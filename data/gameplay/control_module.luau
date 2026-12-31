if script.Parent:IsA('StarterPlayerScripts') then
    local player=game:GetService('Players').LocalPlayer
    if player then return require(player.PlayerScripts.ControlModule) end
end
local module = {}
local Config = require(script.Parent.Config)
local state = {enabled=true, moveVector=Vector3.new()}
function module.IsEnabled() return state.enabled end
function module.Enable(self, enabled)
    if self == false or enabled == false then return module.Disable() end
    if not state.enabled and state.bind then state.bind() end
    state.enabled=true
end
function module.Disable()
    if not state.enabled then return end
    state.enabled=false
    if state.unbind then state.unbind() end
end
function module.GetMoveVector() return state.moveVector end
function module:GetTarget()
    return state.target or (state.player and state.player.Character)
end
function module:IsJumpHeld() return state.jumpHeld == true end
function module:SetTarget(target)
    assert(target==nil or typeof(target)=='Instance', Config.player.messages.invalid_control_target)
    if state.player and target==state.player.Character then target=nil end
    if target==state.target then return end
    local connection
    if target then
        connection=target.Destroying:Connect(function()
            if state.target==target then module:SetTarget(nil) end
        end)
    end
    if state.connection then state.connection:Disconnect() end
    if state.reset then state.reset() end
    state.target=target
    state.connection=connection
end
local function start(p,scripts)
    state.player=p
    local settings=Config.player
    local names,input,keys=settings.names,settings.input,settings.input.keys
    if scripts:FindFirstChild(names.control_script) then return end
    local cas=game:GetService('ContextActionService')
    local uis=game:GetService('UserInputService')
    local activating
    local state_order={}
    local function releaseTool()
        local tool=activating
        activating=nil
        if tool and p.Character and tool.Parent==p.Character then tool:Deactivate() end
    end
    uis.InputBegan:Connect(function(item,used)
        if used or state.target or not state.enabled or item.UserInputType.Name~=input.tool_input then return end
        local tool=p.Character and p.Character:FindFirstChildOfClass('Tool')
        if tool and tool.Enabled and not tool.ManualActivationOnly and not activating then
            activating=tool
            tool:Activate()
        end
    end)
    uis.InputEnded:Connect(function(item)
        if item.UserInputType.Name==input.tool_input then releaseTool() end
    end)
    uis.WindowFocusReleased:Connect(releaseTool)
    p.CharacterRemoving:Connect(releaseTool)
    local function toolInput(name,phase,item)
        if state.target or phase~=Enum.UserInputState.Begin then return Enum.ContextActionResult.Pass end
        local character=p.Character
        local humanoid=character and character:FindFirstChildOfClass('Humanoid')
        if not humanoid or humanoid.Health<=0 then return Enum.ContextActionResult.Pass end
        local tool=character:FindFirstChildOfClass('Tool')
        if item.KeyCode.Name==keys.drop then
            if not tool or not tool.CanBeDropped then return Enum.ContextActionResult.Pass end
            releaseTool()
            local handle=tool:FindFirstChild(names.tool_handle)
            tool.Parent=workspace
            local root=character.PrimaryPart
            if handle and root then handle.CFrame=root.CFrame*CFrame.new(0,0,-input.drop_distance) end
            return Enum.ContextActionResult.Sink
        end
        local slot=table.find(input.tool_slots,item.KeyCode.Name)
        local backpack=p:FindFirstChildOfClass('Backpack')
        if not slot or not backpack then return Enum.ContextActionResult.Pass end
        -- Slots follow the order tools first appear, so equipping does not renumber them.
        for _,child in {tool,table.unpack(backpack:GetChildren())} do
            if child and child:IsA('Tool') and not table.find(state_order,child) then table.insert(state_order,child) end
        end
        for i=#state_order,1,-1 do
            local owned=state_order[i]
            if owned.Parent~=backpack and owned.Parent~=character then table.remove(state_order,i) end
        end
        local wanted=state_order[slot]
        if not wanted then return Enum.ContextActionResult.Pass end
        if wanted==tool then humanoid:UnequipTools() else humanoid:EquipTool(wanted) end
        return Enum.ContextActionResult.Sink
    end
    local held={}
    local active=false
    local function handle(_,state,inputObject)
        local key=inputObject.KeyCode.Name
        held[key]=state==Enum.UserInputState.Begin and 1 or 0
        active=true
        return Enum.ContextActionResult.Pass
    end
    local K=Enum.KeyCode
    local f=Config.feel
    -- The speed written for a held gait, and the WalkSpeed to give back afterwards.
    local boost
    -- Gait speeds of the preset named on StarterPlayer, over the base table.
    local function speeds()
        local movement=Config.movement
        if not movement then return f end
        local name=game:GetService('StarterPlayer'):GetAttribute(movement.preset_attribute) or movement.default_preset
        name=movement.aliases[name] or name
        local preset=movement.presets[name] or {}
        return setmetatable(table.clone(preset),{__index=movement.base})
    end
    local function gait(h,walking,sprinting,crouching)
        local function flag(name,value)
            if h:GetAttribute(name)~=value then h:SetAttribute(name,value) end
        end
        flag(Config.animate.crouch_attribute,crouching)
        flag(f.walk_attribute,walking and not crouching)
        flag(f.sprint_attribute,sprinting and not crouching and not walking)
        -- Another script's WalkSpeed becomes the new base.
        if boost and (boost.humanoid~=h or h.WalkSpeed~=boost.written) then boost=nil end
        local s=speeds()
        local target=crouching and s.max_crouch or walking and s.max_walk or sprinting and s.max_sprint
        if target then
            local base=boost and boost.base or h.WalkSpeed
            local speed=base*target/s.reference_walk_speed
            if h.WalkSpeed~=speed then h.WalkSpeed=speed end
            boost={humanoid=h,base=base,written=h.WalkSpeed}
        elseif boost then
            h.WalkSpeed=boost.base
            boost=nil
        end
    end
    state.bind=function()
        if input.tool_slots and keys.drop then
            local bound={K[keys.drop]}
            for _,key in input.tool_slots do table.insert(bound,K[key]) end
            cas:BindActionAtPriority(names.tool_action,toolInput,false,input.action_priority,table.unpack(bound))
        end
        cas:BindActionAtPriority(names.movement_action,handle,false,input.action_priority,K[keys.forward],K[keys.left],K[keys.back],K[keys.right],K[keys.jump],K[keys.walk],K[keys.sprint],K[keys.crouch])
    end
    state.reset=function()
        releaseTool()
        table.clear(held)
        active=false
        state.jumpHeld=false
        state.moveVector=Vector3.new()
        if state.target then return end
        local h=p.Character and p.Character:FindFirstChildOfClass('Humanoid')
        if h then gait(h,false,false,false); h:Move(state.moveVector); h.Jump=false end
    end
    state.unbind=function()
        cas:UnbindAction(names.movement_action)
        if names.tool_action then cas:UnbindAction(names.tool_action) end
        state.reset()
    end
    if state.enabled then state.bind() end
    game:GetService('RunService').PreSimulation:Connect(function()
        if not state.enabled or not active then return end
        local x=(held[keys.right] or 0)-(held[keys.left] or 0)
        local z=(held[keys.back] or 0)-(held[keys.forward] or 0)
        local v=Vector3.new(x,0,z)
        state.moveVector=v.Magnitude>0 and v.Unit or v
        state.jumpHeld=held[keys.jump]==1
        active=v.Magnitude>0 or state.jumpHeld
        if state.target or not p.Character then return end
        local h=p.Character:FindFirstChildOfClass('Humanoid')
        if not h then return end
        local camera=workspace.CurrentCamera
        if camera then
            local look=camera.CFrame.LookVector
            local forward=Vector3.new(look.X,0,look.Z)
            if forward.Magnitude>input.dead_zone then v=camera.CFrame.RightVector*x-forward.Unit*z end
        end
        if v.Magnitude>0 then v=v.Unit end
        gait(h,held[keys.walk]==1,held[keys.sprint]==1 and v.Magnitude>0,held[keys.crouch]==1)
        h:Move(v)
        if state.jumpHeld then h.Jump=true end
    end)
end

if script.Parent:IsA('PlayerScripts') then start(game:GetService('Players').LocalPlayer,script.Parent) end
return module
