-- Rules for one player's avatar. Standalone Humanoids keep their own state machine.
local rules = {}

function rules.protection(spawn)
    return spawn and spawn.Duration or 0
end

function rules.damage(humanoid, amount)
    local model = humanoid.Parent
    if model and model:FindFirstChildOfClass("ForceField") then return 0 end
    return amount
end

function rules.shouldDie(health)
    return health <= 0
end

function rules.fellBelowWorld(humanoid)
    humanoid.Health = 0
end

function rules.bind(player, character, humanoid)
    local players = game:GetService("Players")
    humanoid.Died:Once(function()
        if not players.CharacterAutoLoads then return end
        task.delay(players.RespawnTime, function()
            if players.LocalPlayer ~= player or player.Parent ~= players then return end
            if players.CharacterAutoLoads and player.Character == character then
                player:LoadCharacter()
            end
        end)
    end)
end

return rules
