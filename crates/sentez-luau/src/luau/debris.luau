--!nonstrict
-- `Debris`: `AddItem` is in Luau because it schedules through the script task library.

local methods, task = ...

methods.Debris = {}

function methods.Debris.AddItem(self, item, lifetime)
	task.delay(lifetime or 10, function()
		pcall(function()
			item:Destroy()
		end)
	end)
end
