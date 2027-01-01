-- One lifetime per (binding, object). Reserve it before calling user code.
local currentScript, serviceName, badTag, badSetup, badCleanup, closedScope, prefabClass = ...
local root = game

local function cleanup(callback)
	local ok, err = pcall(callback)
	if not ok then
		warn(err)
	end
end

local function newScope()
	local connections, callbacks = {}, {}
	local closed = false
	local scope = {}

	function scope:Connect(signal, callback)
		assert(not closed, closedScope)
		local connection = signal:Connect(callback)
		table.insert(connections, connection)
		return connection
	end

	function scope:OnCleanup(callback)
		assert(type(callback) == "function", badCleanup)
		if closed then
			cleanup(callback)
		else
			table.insert(callbacks, callback)
		end
	end

	local function close()
		if closed then return end
		closed = true
		for _, connection in ipairs(connections) do
			connection:Disconnect()
		end
		table.clear(connections)
		for i = #callbacks, 1, -1 do
			cleanup(callbacks[i])
		end
		table.clear(callbacks)
	end
	return table.freeze(scope), close
end

local function bind(tag, setup)
	assert(type(tag) == "string" and tag:find("%S"), badTag)
	assert(type(setup) == "function", badSetup)
	local collection = root:GetService(serviceName)
	local active = {}
	local lifetime, disconnect = newScope()
	local stopped = false

	local function detach(object)
		local close = active[object]
		if close then
			active[object] = nil
			close()
		end
	end

	local function attach(object)
		if stopped or active[object] then return end
		if not object:IsDescendantOf(root) or not object:HasTag(tag) then return end
		if object:FindFirstAncestorWhichIsA(prefabClass) then return end
		local scope, close = newScope()
		active[object] = close
		local ok, result = pcall(setup, object, scope)
		if ok and result == nil then return end
		if ok and type(result) == "function" then
			scope:OnCleanup(result)
			return
		end
		if active[object] == close then detach(object) end
		warn(if ok then badCleanup else result)
	end

	local function stop()
		if stopped then return end
		stopped = true
		disconnect()
		for object in pairs(active) do
			detach(object)
		end
	end

	local owner = currentScript()
	if owner then lifetime:Connect(owner.Destroying, stop) end
	lifetime:Connect(collection:GetInstanceRemovedSignal(tag), detach)
	lifetime:Connect(collection:GetInstanceAddedSignal(tag), attach)
	for _, object in ipairs(collection:GetTagged(tag)) do
		attach(object)
	end
	return table.freeze({ Disconnect = stop })
end

return table.freeze({ bind = bind })
