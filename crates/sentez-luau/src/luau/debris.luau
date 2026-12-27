--!nonstrict
-- `Debris`: the timer belongs to the engine, so destroying the calling script keeps it.

local methods, delay = ...

methods.Debris = {}

function methods.Debris.AddItem(self, item, lifetime)
	delay(lifetime or 10, function()
		pcall(function()
			item:Destroy()
		end)
	end)
end
