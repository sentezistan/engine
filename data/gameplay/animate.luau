--[[ Animate: default character animation. Settings: data/config/player/animate.toml, read through the Config module.
Edit this script or delete it; without it the character simply stays in its bind pose. A Config that fails to load raises its error here once per spawn, prefixed with the script path. ]]
local Players = game:GetService('Players')
local RunService = game:GetService('RunService')
local character = script.Parent
local humanoid = character:FindFirstChildOfClass('Humanoid')
if not humanoid then return end
local found, settings = pcall(function() return Players.LocalPlayer.PlayerScripts.Config end)
if not found or not settings:IsA('ModuleScript') or not settings.Source:find('%S') then return end
local ok, Config = pcall(require, settings)
if not ok then error(script:GetFullName() .. ': ' .. tostring(Config), 0) end
local animator = humanoid:FindFirstChildOfClass('Animator') or Instance.new('Animator', humanoid)
local cfg, prefix = Config.animate, Config.animation.library.id_prefix
local tracks, loco, active, pending = {}, {}, nil, nil
local set, speed, vertical = nil, 0, 0
local posed = false

local slots, watchers, dirty = {}, {}, true
local function changed() dirty = true end
local function watch(signal)
    table.insert(watchers, signal:Connect(changed))
end
local function disconnect()
    for _, connection in watchers do connection:Disconnect() end
    table.clear(watchers)
end

local function refresh()
    dirty = false
    disconnect()
    table.clear(slots)
    watch(script.ChildAdded)
    watch(script.ChildRemoved)
    for _, slot in script:GetChildren() do
        if not slot:IsA('StringValue') then continue end
        watch(slot:GetPropertyChangedSignal('Name'))
        watch(slot.ChildAdded)
        watch(slot.ChildRemoved)
        local choices = {}
        for _, clip in slot:GetChildren() do
            if not clip:IsA('Animation') then continue end
            watch(clip:GetPropertyChangedSignal('AnimationId'))
            watch(clip.ChildAdded)
            watch(clip.ChildRemoved)
            local weight = clip:FindFirstChild(cfg.weight_name)
            local amount = 1
            if weight and weight:IsA('NumberValue') then
                watch(weight:GetPropertyChangedSignal('Value'))
                amount = weight.Value
            end
            if amount > 0 and clip.AnimationId ~= '' then
                table.insert(choices, {id=clip.AnimationId, weight=amount})
            end
        end
        slots[slot.Name] = choices
    end
end

local function choose(entry)
    local choices = slots[entry.slot]
    if choices and #choices > 0 then
        local total = 0
        for _, item in choices do total += item.weight end
        local pick = math.random() * total
        for _, item in choices do
            pick -= item.weight
            if pick < 0 then return item.id end
        end
    end
    return prefix .. entry.clip
end

local function track(entry)
    local id = choose(entry)
    local cache = tracks[entry] or {}
    tracks[entry] = cache
    if not cache[id] then
        local a = Instance.new('Animation')
        a.AnimationId = id
        a.Parent = animator
        local t = animator:LoadAnimation(a)
        t.Priority = Enum.AnimationPriority[cfg.priority]
        cache[id] = t
    end
    return cache[id]
end

local function stopLocomotion(fade)
    for _, t in loco do t:Stop(fade) end
    loco, set = {}, nil
end

local function clearAction(fade)
    if active then active.track:Stop(fade) end
    active = nil
end

local function locomotion()
    local want = humanoid:GetAttribute(cfg.crouch_attribute) and cfg.crouching or cfg.standing
    if want ~= set then
        stopLocomotion(cfg.state_fade)
        set = want
        for i, band in want do
            loco[i] = track(band)
            loco[i]:Play(posed and cfg.state_fade or 0, 0)
        end
    end
    local weights, last = {}, #want
    local top = want[last].speed
    for i = 1, last do weights[i] = 0 end
    if speed >= top then
        weights[last] = 1
    else
        for i = 1, last - 1 do
            local lo, hi = want[i].speed, want[i + 1].speed
            if speed >= lo and speed < hi then
                local t = (speed - lo) / (hi - lo)
                weights[i], weights[i + 1] = 1 - t, t
            end
        end
    end
    for i, band in want do
        local t = loco[i]
        t:AdjustWeight(weights[i], posed and cfg.weight_fade or 0)
        local reference = band.speed > 0 and band.speed or 1
        t:AdjustSpeed(band.speed > 0 and math.clamp(speed / reference, cfg.speed_scale_min, cfg.speed_scale_max) or 1)
    end
    -- Nothing was posing the character before the first blend, so it must not fade in from the bind pose.
    posed = true
end

local playAction
function playAction(entry, state, selected)
    pending = nil
    clearAction(cfg.state_fade)
    stopLocomotion(cfg.state_fade)
    local t = selected or track(entry)
    t:Play(cfg.state_fade)
    local action = { track = t, entry = entry, state = state }
    active = action
    if entry.next then
        t.Ended:Once(function()
            if active == action and humanoid:GetState() == state then
                playAction(cfg.states[entry.next], state)
            end
        end)
    elseif entry.release then
        t.Ended:Once(function()
            if active == action then active = nil end
        end)
    end
end

local function apply(state)
    local entry = cfg.states[state.Name]
    pending = nil
    if not entry then
        if not (active and active.entry.release) then clearAction(cfg.state_fade) end
    elseif entry.delay then
        pending = { entry = entry, state = state, left = entry.delay }
    else
        playAction(entry, state)
    end
end

refresh()
humanoid.StateChanged:Connect(function(_, state) apply(state) end)
apply(humanoid:GetState())

local root = character.PrimaryPart or (Config.player and Config.player.character and character:FindFirstChild(Config.player.character.root_name))
local previous = root and root.Position
local connection
connection = RunService.Heartbeat:Connect(function(dt)
    if not root or dt <= 0 then return end
    if dirty then
        refresh()
        if active then
            local entry, state = active.entry, active.state
            local selected = track(entry)
            if selected ~= active.track then playAction(entry, state, selected) end
        elseif set then
            for i, band in set do
                local nextTrack = track(band)
                if nextTrack ~= loco[i] then
                    loco[i]:Stop(cfg.state_fade)
                    loco[i] = nextTrack
                    nextTrack:Play(cfg.state_fade, 0)
                end
            end
        end
    end
    local position = root.Position
    local delta = position - previous
    previous = position
    local flat = Vector3.new(delta.X, 0, delta.Z).Magnitude / dt
    speed += (flat - speed) * (1 - math.exp(-cfg.speed_smoothing * dt))
    vertical = delta.Y / dt
    if pending then
        pending.left -= dt
        if pending.left <= 0 then
            local p = pending
            pending = nil
            if humanoid:GetState() == p.state then playAction(p.entry, p.state) end
        end
    end
    if active then
        local entry, t = active.entry, active.track
        -- Hand over while the clip still has weight; after it ends the bind pose would show through.
        local ending = t.IsPlaying and not t.Looped and t.Length > 0 and t.TimePosition >= t.Length - cfg.state_fade
        if entry.release and (speed > cfg.release_speed or ending) then
            clearAction(cfg.state_fade)
        elseif entry.next and ending and humanoid:GetState() == active.state then
            playAction(cfg.states[entry.next], active.state)
            entry, t = active.entry, active.track
        end
        if entry.climb then t:AdjustSpeed(vertical / cfg.climb_reference) end
        if entry.hold and t.IsPlaying and t.TimePosition >= t.Length - cfg.hold_margin then t:AdjustSpeed(0) end
    end
    if not active and not pending then locomotion() end
end)
character.Destroying:Connect(function()
    disconnect()
    connection:Disconnect()
end)
