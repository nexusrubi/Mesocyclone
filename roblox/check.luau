-- A stand-in for the parts of Roblox this game touches: enough to run the real scripts and see whether they do what they should.
local function class(name, make)
	return { name = name }
end
local TYPE = {}
local rawtypeof = typeof
function typeof(x)
	local m = type(x) == "table" and getmetatable(x)
	return m and TYPE[m] or rawtypeof(x)
end
-------------------------------- math types
Vector3 = {}
local V = {}
TYPE[V] = "Vector3"
local function v3(x, y, z)
	return setmetatable({ X = x or 0, Y = y or 0, Z = z or 0 }, V)
end
Vector3.new = v3
Vector3.zero, Vector3.one, Vector3.xAxis, Vector3.yAxis, Vector3.zAxis = v3(), v3(1, 1, 1), v3(1), v3(0, 1), v3(0, 0, 1)
local VM = {}
function VM.Dot(a, b) return a.X * b.X + a.Y * b.Y + a.Z * b.Z end
function VM.Cross(a, b) return v3(a.Y * b.Z - a.Z * b.Y, a.Z * b.X - a.X * b.Z, a.X * b.Y - a.Y * b.X) end
function VM.Lerp(a, b, k) return a + (b - a) * k end
V.__index = function(a, k)
	if k == "Magnitude" then return math.sqrt(a.X ^ 2 + a.Y ^ 2 + a.Z ^ 2) end
	if k == "Unit" then return a / math.sqrt(a.X ^ 2 + a.Y ^ 2 + a.Z ^ 2) end
	return VM[k] or error("Vector3 has no " .. tostring(k))
end
V.__add = function(a, b) return v3(a.X + b.X, a.Y + b.Y, a.Z + b.Z) end
V.__sub = function(a, b) return v3(a.X - b.X, a.Y - b.Y, a.Z - b.Z) end
V.__unm = function(a) return v3(-a.X, -a.Y, -a.Z) end
V.__eq = function(a, b) return a.X == b.X and a.Y == b.Y and a.Z == b.Z end
V.__mul = function(a, b)
	if type(a) == "number" then a, b = b, a end
	if type(b) == "number" then return v3(a.X * b, a.Y * b, a.Z * b) end
	return v3(a.X * b.X, a.Y * b.Y, a.Z * b.Z)
end
V.__div = function(a, b) return v3(a.X / b, a.Y / b, a.Z / b) end
CFrame = {}
local C, CM = {}, {}
TYPE[C] = "CFrame"
-- columns r, u, b
local function cfr(p, r, u, b) return setmetatable({ Position = p, r = r, u = u, b = b }, C) end
function CFrame.new(x, y, z)
	if typeof(x) == "Vector3" then assert(y == nil, "CFrame.new(pos, look)") return cfr(x, v3(1), v3(0, 1), v3(0, 0, 1)) end
	return cfr(v3(x, y, z), v3(1), v3(0, 1), v3(0, 0, 1))
end
function CFrame.lookAt(p, to)
	local b = (p - to).Unit
	local r = v3(0, 1):Cross(b).Unit
	return cfr(p, r, b:Cross(r), b)
end
local function spin(axis, a)
	local c, s = math.cos(a), math.sin(a)
	local function f(q) return q * c + axis:Cross(q) * s + axis * (axis:Dot(q) * (1 - c)) end
	return cfr(v3(), f(v3(1)), f(v3(0, 1)), f(v3(0, 0, 1)))
end
function CFrame.Angles(x, y, z) return spin(v3(1), x) * spin(v3(0, 1), y) * spin(v3(0, 0, 1), z) end
C.__index = function(a, k)
	if k == "LookVector" then return -a.b elseif k == "RightVector" then return a.r elseif k == "UpVector" then return a.u end
	return CM[k] or error("CFrame has no " .. tostring(k))
end
function CM.VectorToWorldSpace(a, q) return a.r * q.X + a.u * q.Y + a.b * q.Z end
function CM.VectorToObjectSpace(a, q) return v3(a.r:Dot(q), a.u:Dot(q), a.b:Dot(q)) end
function CM.PointToObjectSpace(a, q) return a:VectorToObjectSpace(q - a.Position) end
function CM.Lerp(a, b, k) return cfr(a.Position:Lerp(b.Position, k), a.r, a.u, a.b) end
C.__mul = function(a, b)
	if typeof(b) == "Vector3" then return a:VectorToWorldSpace(b) + a.Position end
	return cfr(a:VectorToWorldSpace(b.Position) + a.Position, a:VectorToWorldSpace(b.r), a:VectorToWorldSpace(b.u), a:VectorToWorldSpace(b.b))
end
local function plain(name, fields, methods)
	local M = {}
	TYPE[M] = name
	M.__index = function(_, k) return (methods and methods[k]) or error(name .. " has no " .. tostring(k)) end
	return function(...)
		local o = {}
		for i, f in fields do o[f] = select(i, ...) or 0 end
		return setmetatable(o, M)
	end
end
local c3
c3 = plain("Color3", { "R", "G", "B" }, { Lerp = function(a, b, k) return c3(a.R + (b.R - a.R) * k, a.G + (b.G - a.G) * k, a.B + (b.B - a.B) * k) end })
Color3 = { new = function(r, g, b)
	for _, x in { r or 0, g or 0, b or 0 } do assert(x == x and x >= -0.01 and x < 3, "odd color " .. x) end
	return c3(r, g, b)
end, fromRGB = function(r, g, b) assert(math.max(r, g, b) <= 255.5) return c3(r / 255, g / 255, b / 255) end }
Vector2 = { new = plain("Vector2", { "X", "Y" }) }
UDim = { new = plain("UDim", { "Scale", "Offset" }) }
local ud = plain("UDim2", { "a", "b", "c", "d" })
UDim2 = { new = ud, fromScale = function(x, y) assert(x == x and y == y) return ud(x, 0, y, 0) end, fromOffset = function(x, y) return ud(0, x, 0, y) end }
NumberSequenceKeypoint = { new = plain("NumberSequenceKeypoint", { "Time", "Value" }) }
NumberSequence = { new = plain("NumberSequence", { "Keypoints" }) }
RaycastParams = { new = function() return {} end }
Enum = setmetatable({}, { __index = function(_, e)
	if not ENUMS[e] then error("no Enum." .. e) end
	return setmetatable({}, { __index = function(t, i)
		if not ENUMS[e][i] then error("no Enum." .. e .. "." .. i) end
		local o = { EnumType = e, Name = i }
		rawset(t, i, o)
		return o
	end })
end })
do -- the same item must be the same object each time
	local top, seen = getmetatable(Enum).__index, {}
	getmetatable(Enum).__index = function(t, e) seen[e] = seen[e] or top(t, e) return seen[e] end
end
-------------------------------- time
local now, queue = 0, {}
os = { clock = function() return now end }
task = {
	wait = function(s) table.insert(queue, { now + (s or 0), coroutine.running() }) coroutine.yield() end,
	delay = function(s, f, ...) local a = { ... } table.insert(queue, { now + s, coroutine.create(function() f(table.unpack(a)) end) }) end,
}
local function resume(co)
	local ok, err = coroutine.resume(co)
	if not ok then error(debug.traceback(co, err)) end
end
local function signal()
	local s = { list = {} }
	function s:Connect(f) table.insert(self.list, f) return { Disconnect = function() end } end
	function s:Fire(...) local a = { ... } for _, f in self.list do resume(coroutine.create(function() f(table.unpack(a)) end)) end end
	return s
end
-------------------------------- instances
local I, data = {}, {}
TYPE[I] = "Instance"
local function has(cls, prop)
	while cls do
		if CLASSES[cls].props[prop] then return true end
		cls = CLASSES[cls].super
	end
	return false
end
local function isa(cls, what)
	while cls do
		if cls == what then return true end
		cls = CLASSES[cls] and CLASSES[cls].super
	end
	return false
end
local DEFAULT = { Position = false, Size = v3(4, 1, 2), CanCollide = true, Transparency = 0, Anchored = false, Visible = true, ClockTime = 14, Gravity = 196.2, ThrottleFloat = 0, SteerFloat = 0, Health = 100, TouchEnabled = false, KeyboardEnabled = true, Volume = 0.5, AssemblyLinearVelocity = v3(), AssemblyAngularVelocity = v3(), CFrame = CFrame.new(), CollisionGroup = "Default" }
local SIGNALS = { OnServerEvent = "RemoteEvent", Activated = "GuiButton", InputBegan = "UserInputService", PlayerRemoving = "Players", PlayerAdded = "Players", Chatted = "Player", Event = "BindableEvent", Heartbeat = "RunService", PreSimulation = "RunService", RenderStepped = "RunService" }
local M, server = {}, true
local groups = { Default = true }
local count = { Destroyed = 0 }
local function new(cls)
	assert(CLASSES[cls], "no class " .. tostring(cls))
	local o = setmetatable({}, I)
	data[o] = { class = cls, props = { Name = cls }, attrs = {}, kids = {}, signals = {} }
	return o
end
Instance = { new = function(cls, parent) assert(parent == nil) assert(not table.find(CLASSES[cls] and {} or { cls }, cls), "no class " .. cls) return new(cls) end }
local function under(o, p)
	while o do
		if o == p then return true end
		o = data[o].parent
	end
	return false
end
local function setparent(o, p)
	local d = data[o]
	if d.dead and p then error("Parent is locked: " .. d.props.Name) end
	if d.parent then data[d.parent].kids[o] = nil end
	d.parent = p
	if p then d.n = (count.n or 0) + 1 count.n = d.n data[p].kids[o] = d.n end
end
local function kids(o)
	local l = {}
	for k in data[o].kids do table.insert(l, k) end
	table.sort(l, function(a, b) return data[a].n < data[b].n end)
	return l
end
local function find(o, name) for _, k in kids(o) do if data[k].props.Name == name then return k end end return nil end
I.__index = function(o, k)
	local d = data[o]
	if k == "Parent" then return d.parent elseif k == "ClassName" then return d.class end
	if d.props[k] ~= nil then return d.props[k] end
	if SIGNALS[k] and isa(d.class, SIGNALS[k]) then d.signals[k] = d.signals[k] or signal() return d.signals[k] end
	if isa(d.class, "BasePart") then
		if k == "Position" then return o.CFrame.Position end
		if k == "AssemblyMass" then local s = o.Size return s.X * s.Y * s.Z * 0.7 + 12 end
	end
	if k == "Terrain" and d.class == "Workspace" then return find(o, "Terrain") end
	if has(d.class, k) or ({ Occupant = 1, SeatPart = 1, PrimaryPart = 1, Character = 1, LocalPlayer = 1, CurrentCamera = 1, UserId = 1, AssemblyLinearVelocity = 1, AssemblyAngularVelocity = 1, ThrottleFloat = 1, SteerFloat = 1 })[k] then return DEFAULT[k] end
	if M[k] then return M[k] end
	local kid = find(o, k)
	if kid then return kid end
	error(k .. " is not a member of " .. d.class .. " " .. d.props.Name, 2)
end
I.__newindex = function(o, k, v)
	local d = data[o]
	if k == "Parent" then return setparent(o, v) end
	if not has(d.class, k) then error(k .. " is not a property of " .. d.class, 2) end
	local was = d.props[k]
	if was == nil and d.class ~= "UIGradient" then was = DEFAULT[k] end
	if k ~= "Size" and k ~= "Position" and was ~= nil and v ~= nil and was ~= false and typeof(was) ~= typeof(v) then error(d.class .. "." .. k .. ": " .. typeof(v) .. " where " .. typeof(was) .. " belongs", 2) end
	if type(v) == "number" and v ~= v then error(d.class .. "." .. k .. " became not-a-number", 2) end
	if typeof(v) == "Vector3" and v.X + v.Y + v.Z ~= v.X + v.Y + v.Z then error(d.class .. "." .. k .. " became not-a-number", 2) end
	if k == "CollisionGroup" then assert(groups[v], "no collision group " .. v) end
	if k == "Position" and isa(d.class, "BasePart") then d.props.CFrame = cfr(v, o.CFrame.r, o.CFrame.u, o.CFrame.b) return end
	d.props[k] = v
end
function M.GetChildren(o) return kids(o) end
function M.GetDescendants(o) local l = {} local function go(x) for _, k in kids(x) do table.insert(l, k) go(k) end end go(o) return l end
function M.FindFirstChild(o, n) return find(o, n) end
function M.WaitForChild(o, n) return find(o, n) or error("waits forever for " .. n) end
function M.FindFirstChildOfClass(o, c) for _, k in kids(o) do if data[k].class == c then return k end end return nil end
function M.IsA(o, c) return isa(data[o].class, c) end
function M.GetAttribute(o, k) return data[o].attrs[k] end
function M.SetAttribute(o, k, v) assert(v ~= v == false, k .. " became not-a-number") data[o].attrs[k] = v end
function M.GetAttributes(o) return table.clone(data[o].attrs) end
function M.ClearAllChildren(o) for _, k in kids(o) do k:Destroy() end end
function M.Destroy(o) for _, k in kids(o) do k:Destroy() end setparent(o, nil) data[o].dead = true count.Destroyed += 1 end
function M.Clone(o)
	local map = {}
	local function copy(x) local d, c = data[x], new(data[x].class) map[x] = c data[c].props, data[c].attrs = table.clone(d.props), table.clone(d.attrs) for _, k in kids(x) do setparent(copy(k), c) end return c end
	local c = copy(o)
	for _, n in map do for k, v in data[n].props do if map[v] then data[n].props[k] = map[v] end end end
	return c
end
function M.GetPivot(o) if isa(data[o].class, "BasePart") then return o.CFrame end local p = data[o].props.PrimaryPart or o:GetDescendants()[1] return p.CFrame end
function M.PivotTo(o, cf) assert(typeof(cf) == "CFrame") local p = data[o].props.PrimaryPart or o:GetDescendants()[1] data[p].props.CFrame = cf end
function M.Play() end
function M.GetJoints() return {} end
function M.IsStudio() return true end
function M.GetPlayers(o) return kids(o) end
function M.Fire(o, ...) if data[o].class == "BindableEvent" then o.Event:Fire(...) end end
local tags = {}
function M.HasTag(_, o, t) return tags[t] ~= nil and tags[t][o] == true end
function M.GetTagged(_, t) local l = {} for o in tags[t] or {} do table.insert(l, o) end return l end
function M.AddTag(_, o, t) tags[t] = tags[t] or {} tags[t][o] = true end
function M.FindFirstChildWhichIsA(o, c, deep) for _, k in if deep then o:GetDescendants() else kids(o) do if isa(data[k].class, c) then return k end end return nil end
function M.FindFirstAncestorWhichIsA(o, c) o = data[o].parent while o and not isa(data[o].class, c) do o = data[o].parent end return o end
function M.GetService(_, n) return assert(find(game, n), "no service " .. n) end
function M.FireServer(o, ...) server = true o.OnServerEvent:Fire(LOCAL, ...) server = false end
function M.SetNetworkOwner(o) assert(not o.Anchored, "SetNetworkOwner on an anchored part") assert(under(o, workspace)) end
function M.RegisterCollisionGroup(_, n) groups[n] = true end
function M.CollisionGroupSetCollidable(_, a, b) assert(groups[a] and groups[b]) end
function M.GetServerTimeNow() return now end
function M.IsKeyDown() return false end
function M.GetPlayerFromCharacter(_, c) return c == LOCAL.Character and LOCAL or nil end
function M.Sit(o, human) data[o].props.Occupant = human data[human].props.SeatPart = o end
-- level ground, at the height of the streets
local GROUND = 0.45
function M.Raycast(_, from, way) if way.Y >= 0 then return nil end local k = (GROUND - from.Y) / way.Y if k < 0 or k > 1 then return nil end return { Distance = way.Magnitude * k, Position = from + way * k } end
game = new("DataModel")
for _, n in { "Workspace", "Players", "Lighting", "RunService", "ServerStorage", "PhysicsService", "UserInputService", "CollectionService" } do local s = new(n) setparent(s, game) end
workspace = find(game, "Workspace")
do local t = new("Terrain") data[t].props.Name = "Terrain" setparent(t, workspace) end
-------------------------------- the file itself
local all = {}
for i, n in NODES do all[i] = new(n.class) end
local function real(v)
	if type(v) ~= "table" then return v end
	local q = v.v
	if v.k == "Vector3" then return v3(q[1], q[2], q[3]) elseif v.k == "CFrame" then return cfr(v3(q[1], q[2], q[3]), v3(q[4], q[7], q[10]), v3(q[5], q[8], q[11]), v3(q[6], q[9], q[12])) elseif v.k == "Ref" then return all[q] end
	return nil
end
for i, n in NODES do
	local d = data[all[i]]
	d.props.Name = n.name
	for k, v in n.props do assert(has(n.class, k), n.class .. " in the file has " .. k) d.props[k] = real(v) end
	for k, v in n.attrs do d.attrs[k] = real(v) end
	setparent(all[i], if n.parent == 0 then workspace else all[n.parent])
end
local root = find(workspace, "TornadoSystem")
local loaded = {}
function require(m) if loaded[m] == nil then local f = compile("local script = ...; " .. m.Source, m.Name) loaded[m] = f(m) end return loaded[m] end
-------------------------------- a map of someone else's making
local function box(parent, name, at, size, mat, anchored)
	local p = new("Part") local d = data[p].props
	d.Name, d.CFrame, d.Size, d.Anchored, d.Material = name, CFrame.new(at), size, anchored, Enum.Material[mat or "Plastic"]
	setparent(p, parent) return p
end
local function model(name, parent) local m = new("Model") data[m].props.Name = name setparent(m, parent) return m end
local town = new("Folder") data[town].props.Name = "Buildings" setparent(town, workspace)
local houses = 0
for i = -4, 4 do for j = -4, 4 do
	if i ~= 0 then houses += 1
		local h, o = model("House", town), v3(i * 110, 0, j * 110)
		box(h, "Floor", o + v3(0, 0.5, 0), v3(30, 1, 30), "Concrete", true)
		for k = -1, 1 do for _, s in { -1, 1 } do box(h, "Wall", o + v3(k * 10, 6, s * 15), v3(10, 10, 1), "Brick", true) box(h, "Part", o + v3(s * 15, 6, k * 10), v3(1, 10, 10), "Brick", true) box(h, "Roof", o + v3(k * 10, 12, s * 8), v3(10, 1, 16), "Slate", true) end end
		box(h, "Window", o + v3(0, 6, 15.2), v3(4, 4, 1), "Glass", true)
	end
end end
local truck = model("My Dominator", workspace)
local hull = box(truck, "Body", v3(0, 4, 0), v3(8, 5, 18), "Metal", false) data[truck].props.PrimaryPart = hull
do local s = new("VehicleSeat") setparent(s, truck) data[s].props.CFrame = CFrame.new(0, 4, 0) end
local spike = box(truck, "Spike1", v3(4, 2, 5), v3(0.4, 4, 0.4), "Metal", false)
LOCAL = new("Player") data[LOCAL].props.UserId = 7 setparent(LOCAL, find(game, "Players")) data[find(game, "Players")].props.LocalPlayer = LOCAL
setparent(new("PlayerGui"), LOCAL)
local ch = model("Player", workspace)
local hrp = box(ch, "HumanoidRootPart", v3(0, 3, -40), v3(2, 2, 1), "Plastic", false) data[ch].props.PrimaryPart = hrp data[LOCAL].props.Character = ch
data[hrp].props.CFrame = CFrame.lookAt(v3(0, 3, -40), v3(0, 3, 0))
setparent(new("Humanoid"), ch)
local cam = new("Camera") data[cam].props.CFrame = CFrame.lookAt(v3(0, 10, -60), v3(0, 6, 0)) data[workspace].props.CurrentCamera = cam
for _, s in { "Server", "Client" } do local f = compile("local script = ...; " .. root[s].Source, s) resume(coroutine.create(function() f(root[s]) end)) end
-------------------------------- simple bodies: gravity, the tornado's force, level ground
local run, gui = find(game, "RunService"), LOCAL.PlayerGui.Mesocyclone
local pieces = {} for _, h in kids(town) do for _, p in kids(h) do pieces[p] = true end end pieces[hull] = true pieces[hrp] = true
local function tick(dt)
	now += dt
	for i = #queue, 1, -1 do if queue[i][1] <= now then resume(table.remove(queue, i)[2]) end end
	run.Heartbeat:Fire(dt)
	for p in pieces do local d = data[p].props if not d.Anchored then
		local push = find(p, "TornadoPush") local v = (d.AssemblyLinearVelocity or v3()) - v3(0, 196.2 * dt)
		if push then v += push.Force / p.AssemblyMass * dt end
		local q, half = d.CFrame.Position + v * dt, d.Size.Y / 2
		if q.Y < GROUND + half then q = v3(q.X, GROUND + half, q.Z) local keep = math.max(1 - 40 * dt / math.max(math.sqrt(v.X ^ 2 + v.Z ^ 2), 0.01), 0) v = v3(v.X * keep, math.max(v.Y, 0), v.Z * keep) end
		d.CFrame = cfr(q, d.CFrame.r, d.CFrame.u, d.CFrame.b) d.AssemblyLinearVelocity = v
	end end
	run.RenderStepped:Fire(dt)
end
local function go(s) for _ = 1, math.ceil(s * 60) do tick(1 / 60) end end
local bad = 0
local function expect(ok, what, ...) print((if ok then "ok   " else "BAD  ") .. string.format(what, ...)) if not ok then bad += 1 end end
local function broken() local n, t = 0, 0 for _, h in kids(town) do for _, p in kids(h) do t += 1 if p.CollisionGroup == "Wreckage" or p.Transparency == 1 then n += 1 end end end return n, t end
local live, seen = root.Live, {}
if MODE == "grow" then
local quiet = false
for _ = 1, 150 do go(1) seen[live:GetAttribute("phase")] = true if live:GetAttribute("power") < 0.05 then quiet = broken() == 0 and math.abs(hull.Position.X) < 5 end end
expect(seen[1] and seen[2] and seen[3] and seen[4], "a storm builds up by itself: now %s", require(root.Storm).Phases[live:GetAttribute("phase")])
expect(quiet, "until it touches down nothing breaks or moves")
end
truck:SetAttribute("WindLimit", 223)
local function reset() root.Command:Fire("stop") root.Command:Fire("rebuild") root.Command:Fire("repair", truck) truck:SetAttribute("Loose", false) data[hull].props.CFrame = CFrame.new(0, 4, 0) data[hull].props.AssemblyLinearVelocity = v3() data[hrp].props.CFrame = CFrame.lookAt(v3(0, 3, -40), v3(0, 3, 0)) data[hrp].props.AssemblyLinearVelocity = v3() truck:SetAttribute("Deployed", true) go(1) end
local broke = 0 root.SpikesBroke.Event:Connect(function(m) assert(m == truck) broke += 1 end)
for _, k in if MODE == "grow" then {} else { MODE } do
	reset()
	expect(broken() == 0 and spike.Transparency == 0, "rebuild and repair put everything back")
	LOCAL.Chatted:Fire("/tornado " .. k) go(0.5)
	expect(live:GetAttribute("phase") == 6 and live:GetAttribute("power") > 0.9 and string.lower(live:GetAttribute("kind")) == k, "/tornado %s is on the ground, %d studs away", k, math.sqrt((live:GetAttribute("x") * 3) ^ 2 + (live:GetAttribute("z") * 3 + 40) ^ 2))
	local high, person, inside, held, most, hang, worst = 0, 0, 0, true, 0, 0, 0
	for s = 1, 210 do
		go(1)
		if k == "wedge" then data[cam].props.CFrame = CFrame.lookAt(hull.Position + v3(0, 8, -25), hull.Position) end
		high, person, inside, most = math.max(high, hull.Position.Y), math.max(person, hrp.Position.Y), math.max(inside, 1 - gui.Wind.BackgroundTransparency), math.max(most, (broken()))
		worst = math.max(worst, truck:GetAttribute("WindStrain") or 0)
		if truck:GetAttribute("SpikesBroken") then held = false end
		for p in pieces do if p.Anchored and p.CollisionGroup == "Wreckage" and p.Position.Y > 30 then hang += 1 end end
	end
	local _, t = broken()
	print(string.format("     %s: %d of %d parts broken, truck strain %.2f, truck up to %d studs, player up to %d, wind on screen %.2f", k, most, t, worst, high, person, inside))
	expect(hang == 0, "no wreckage hangs in the air")
	if k == "wedge" then expect(not held and broke == 1 and high > 25 and high < 1200, "the wedge snaps the spikes and it flies") expect(inside > 0.99, "inside there is nothing but wind") else expect(held, "the deployed truck holds against a %s", k) end
	reset()
	expect(broken() == 0 and spike.Transparency == 0, "and all of it can be put back")
end
print(bad .. " problems") if bad > 0 then error("not good yet") end
