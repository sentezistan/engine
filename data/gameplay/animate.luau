--[[ Animate: default character animation. Settings: data/config/animate.toml, read through the Config module.
Edit this script or delete it; without it the character simply stays in its bind pose. A Config that fails to load raises its error here once per spawn, prefixed with the script path. ]]
local Players = game:GetService('Players')
local RunService = game:GetService('RunService')
local character = script.Parent
local humanoid = character:FindFirstChildOfClass('Humanoid')
local ok, Config = pcall(function() return require(Players.LocalPlayer.PlayerScripts.Config) end)
if not humanoid then return end
if not ok then error(script:GetFullName() .. ': ' .. tostring(Config), 0) end
local animator = humanoid:FindFirstChildOfClass('Animator') or Instance.new('Animator', humanoid)
local cfg, prefix = Config.animate, Config.animation.library.id_prefix
local tracks, loco, active, pending = {}, {}, nil, nil
local set, speed, vertical = nil, 0, 0

local function track(clip)
    local t = tracks[clip]
    if not t then
        local a = Instance.new('Animation')
        a.AnimationId = prefix .. clip
        t = animator:LoadAnimation(a)
        t.Priority = Enum.AnimationPriority[cfg.priority]
        tracks[clip] = t
    end
    return t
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
            loco[i] = track(band.clip)
            loco[i]:Play(cfg.state_fade, 0)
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
        t:AdjustWeight(weights[i], cfg.weight_fade)
        local reference = band.speed > 0 and band.speed or 1
        t:AdjustSpeed(band.speed > 0 and math.clamp(speed / reference, cfg.speed_scale_min, cfg.speed_scale_max) or 1)
    end
end

local playAction
function playAction(entry, state)
    pending = nil
    clearAction(cfg.state_fade)
    stopLocomotion(cfg.state_fade)
    local t = track(entry.clip)
    t:Play(cfg.state_fade)
    active = { track = t, entry = entry, state = state }
    if entry.next then
        t.Ended:Once(function()
            if active and active.track == t and humanoid:GetState() == state then
                playAction(cfg.states[entry.next], state)
            end
        end)
    elseif entry.release then
        t.Ended:Once(function()
            if active and active.track == t then active = nil end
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

humanoid.StateChanged:Connect(function(_, state) apply(state) end)
apply(humanoid:GetState())

local root = character.PrimaryPart or character:FindFirstChild('HumanoidRootPart')
local previous = root and root.Position
local connection
connection = RunService.Heartbeat:Connect(function(dt)
    if not root or dt <= 0 then return end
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
        if entry.release and speed > cfg.release_speed then clearAction(cfg.state_fade) end
        if entry.climb then t:AdjustSpeed(vertical / cfg.climb_reference) end
        if entry.hold and t.IsPlaying and t.TimePosition >= t.Length - cfg.hold_margin then t:AdjustSpeed(0) end
    end
    if not active and not pending then locomotion() end
end)
character.Destroying:Connect(function() connection:Disconnect() end)
