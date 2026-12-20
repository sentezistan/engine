--[[ Avatar: default player-script module. Requires: Config.
install() first installs what it requires, so the load order is the require graph. ]]
local engine, methods = ...
local module = {}
local Config = require(script.Parent.Config)

function module.install()
    if engine.installed[script.Name] then return end
    engine.installed[script.Name] = true
local V = Vector3.new
local layout = Config.primitive_rig
local function vec(t) return V(table.unpack(t)) end
local function color(name) return Color3.fromRGB(table.unpack(layout.palette[name])) end
local rig = {}
for _, row in layout.core do
    table.insert(rig, {name=row.name, parent=row.parent, offset=vec(row.offset), size=vec(row.size), color=color(row.color)})
end
for _, side in layout.sides do
    for _, row in layout.limb do
        local parent = row.sided_parent and side.prefix .. row.parent or row.parent
        table.insert(rig, {
            name=side.prefix .. row.name, parent=parent,
            offset=V(side.sign * row.x, row.y, row.z),
            size=V(layout.limb_defaults.width, row.length, row.depth),
            color=color(row.color),
        })
    end
end
local function starter() return game:GetService('StarterPlayer') end
local function copy(group,dest)
    local source=starter():FindFirstChild(group)
    if not source then return end
    local children=source:GetChildren()
    for i=#children,1,-1 do
        local child=children[i]
        if child.Archivable and not dest:FindFirstChild(child.Name) then child:Clone().Parent=dest end
    end
end
function engine.scripts(dest)
    for _,item in dest:GetDescendants() do
        if (item:IsA('LocalScript') or item:IsA('Script')) and not item.Disabled then engine.run(item,item.Source) end
    end
end
function engine.playerScripts(p)
    local dest=engine.create('PlayerScripts')
    dest.Parent=p
    copy('StarterPlayerScripts',dest)
    engine.scripts(dest)
    return dest
end
function engine.avatar(cf)
    local template=starter():FindFirstChild(Config.player.names.starter_character)
    if template and template:IsA('Model') and template:FindFirstChildOfClass('Humanoid') then
        local c=template:Clone()
        c.PrimaryPart=c:FindFirstChild(layout.root.name) or c.PrimaryPart
        c:PivotTo(cf)
        copy('StarterCharacterScripts',c)
        return c,c:FindFirstChildOfClass('Humanoid')
    end
    local settings=Config.player.character
    local selected=starter():GetAttribute(settings.rig_attribute) or settings.default_rig
    if selected~=settings.primitive_rig then
        local c,h=engine.mannequin(cf)
        copy('StarterCharacterScripts',c)
        return c,h
    end
    local c=Instance.new('Model')
    local root=Instance.new('Part',c)
    root.Name=layout.root.name
    root.Size=vec(layout.root.size)
    root.Transparency=1
    root.CFrame=cf
    c.PrimaryPart=root
    for _,row in rig do
        local part=Instance.new('Part',c)
        part.Name=row.name
        part.Size=row.size
        part.Color=row.color
        part.CanCollide=layout.part_defaults.can_collide
        part.Massless=layout.part_defaults.massless
        part.CFrame=cf*CFrame.new(row.offset)
        local joint=Instance.new('Motor6D',part)
        joint.Part0=c:FindFirstChild(row.parent)
        joint.Part1=part
        joint.C0=joint.Part0.CFrame:ToObjectSpace(part.CFrame)
    end
    local h=Instance.new('Humanoid',c)
    h:SetAttribute(settings.rig_attribute,selected)
    Instance.new('Animator',h)
    copy('StarterCharacterScripts',c)
    return c,h
end

end
return module
