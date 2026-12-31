-- One controller per spawn. The engine supplies a private copy of the selected preset.
return function(feel)
    local buffer, air, recovery = 0, 0, 0
    local jumped = true

    local function drive(grounded, moving, idle, walkSpeed)
        local speed = idle and 0 or walkSpeed
        if recovery > 0 then speed *= feel.landing_speed_scale end
        local rate
        if grounded then
            rate = moving and speed > 0 and feel.ground_accel or feel.ground_decel + feel.ground_friction
        else
            rate = moving and speed > 0 and feel.air_accel or feel.air_decel
        end
        return speed, rate
    end

    local function jump(dt, grounded, pressed, requested, enabled, blocked, vertical, falling)
        if pressed then buffer = feel.jump_buffer end
        local wants = enabled and not blocked and (pressed or buffer > 0 or requested)
        if not pressed then buffer = math.max(0, buffer - dt) end
        local launch = false
        if grounded then
            jumped = false
            launch = wants
            if falling and not launch and not blocked then
                recovery = air > feel.coyote_time and feel.landing_recovery or 0
            end
            air = 0
        else
            air += dt
            launch = wants and not jumped and vertical <= 0 and air <= feel.coyote_time
        end
        recovery = math.max(0, recovery - dt)
        if launch then
            jumped = true
            buffer = 0
        end
        return launch
    end

    local function launchSpeed(humanoid, gravity)
        if humanoid.UseJumpPower then return humanoid.JumpPower * feel.jump_velocity_scale end
        return math.sqrt(2 * gravity * humanoid.JumpHeight)
    end

    local function airStep(dt, vertical, gravity, speed, climbing)
        if climbing then return speed * dt * feel.climb_speed_scale, 0 end
        local delta = vertical * dt - gravity * dt * dt / 2
        local velocity = vertical - gravity * dt
        if feel.max_fall_speed > 0 then velocity = math.max(velocity, -feel.max_fall_speed) end
        return delta, velocity
    end

    return {
        drive = drive,
        jump = jump,
        launchSpeed = launchSpeed,
        airStep = airStep,
    }
end
