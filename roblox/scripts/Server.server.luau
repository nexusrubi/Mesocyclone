-- Runs the storm, breaks buildings apart and throws vehicles and people.
local root = script.Parent
local Players, RunService, PhysicsService, Tags = game:GetService("Players"), game:GetService("RunService"), game:GetService("PhysicsService"), game:GetService("CollectionService")
local Config, Storm, Damage = require(root.Config), require(root.Storm), require(root.Damage)
local S = Config.Studs
local Shared, Command, Broke = root.Live, root.Command, root.SpikesBroke
PhysicsService:RegisterCollisionGroup("Wreckage")
PhysicsService:CollisionGroupSetCollidable("Wreckage", "Wreckage", false)

---------------------------------------------------------------- storm
local storm, ground = nil, Config.Start.Y
local rays = RaycastParams.new()
rays.FilterType = Enum.RaycastFilterType.Exclude
local function begin(kind: string?, at: Vector3, full: boolean?)
	storm = Storm.new(kind, at.X / S, at.Z / S, Config.Speed)
	if full then
		storm:mature()
	end
end
local function share()
	if not storm then
		Shared:SetAttribute("power", 0)
		Shared:SetAttribute("touch", 0)
		for _, k in { "form1", "form2", "form3" } do
			Shared:SetAttribute(k, 0)
		end
		return
	end
	local s, kind = storm.shape, Storm.Kinds[storm.kind]
	for k, v in { x = storm.x, y = ground, z = storm.z, dir = storm.dir, v = storm.v, power = storm.power, touch = storm.touch, form1 = storm.form[1], form2 = storm.form[2], form3 = storm.form[3], rg = s.rg, rt = s.rt, pw = s.pw, bend = s.bend, wind = s.wind, core = s.core, phase = storm.phase, kind = kind.Name, ef = kind.EF } do
		if Shared:GetAttribute(k) ~= v then
			Shared:SetAttribute(k, v)
		end
	end
end
local function plain()
	return { x = storm.x, z = storm.z, dir = storm.dir, v = storm.v, power = storm.power, form1 = storm.form[1], form3 = storm.form[3], wind = storm.shape.wind, core = storm.shape.core }
end
-- wind in studs a second, the same in mph, and the pull on things that have come loose
local function windAt(p: Vector3): (Vector3, number, Vector3)
	local s = plain()
	local x, z = Storm.wind(s, p.X / S, p.Z / S, workspace:GetServerTimeNow() % 1000)
	local a, b = Storm.pull(s, p.X / S, p.Z / S)
	return Vector3.new(x, 0, z) * S, math.sqrt(x * x + z * z) * 2.237, Vector3.new(a, 0, b) * S
end
-- the ground under a place, whatever it is made of
local function floorAt(p: Vector3): number?
	local r = workspace:Raycast(p, Vector3.new(0, -3000, 0), rays)
	return r and r.Position.Y or nil
end

---------------------------------------------------------------- sounds
local BUILT_IN = { Snap = "rbxasset://sounds/snap.mp3", Break = "rbxasset://sounds/collide.wav" }
local function noise(name: string, at: BasePart, volume: number, speed: number)
	local id = Config.Sounds[name]
	id = if id == "" then BUILT_IN[name] else id
	if not id then
		return
	end
	local s = Instance.new("Sound")
	s.SoundId, s.Volume, s.PlaybackSpeed = id, volume, speed
	s.RollOffMaxDistance, s.RollOffMinDistance = 1500, 40
	s.Parent = at
	s:Play()
	task.delay(8, s.Destroy, s)
end

---------------------------------------------------------------- vehicles and people
local movers = {} -- [root part] = { model, push, over, calm, person }
local function isVehicle(m: Instance): boolean
	return m:IsA("Model") and (Tags:HasTag(m, "StormVehicle") or m:FindFirstChildWhichIsA("VehicleSeat", true) ~= nil)
end
local function track(m: Model, person: boolean)
	local part = m.PrimaryPart or m:FindFirstChildWhichIsA("VehicleSeat", true) or m:FindFirstChildWhichIsA("BasePart", true)
	if not part or movers[part] then
		return
	end
	local at = Instance.new("Attachment")
	at.Name, at.Parent = "TornadoPoint", part
	local push = Instance.new("VectorForce")
	push.Name, push.Attachment0, push.ApplyAtCenterOfMass = "TornadoPush", at, true
	push.RelativeTo, push.Force, push.Parent = Enum.ActuatorRelativeTo.World, Vector3.zero, part
	movers[part] = { model = m, push = push, over = 0, calm = 0, person = person }
end
local function lookAround()
	for _, m in Tags:GetTagged("StormVehicle") do
		track(m, false)
	end
	for _, d in workspace:GetDescendants() do
		if d:IsA("VehicleSeat") then
			-- the outermost model below Workspace or a folder is the vehicle
			local m = d:FindFirstAncestorWhichIsA("Model")
			while m and m.Parent and m.Parent:IsA("Model") and m.Parent ~= workspace do
				m = m.Parent
			end
			if m and m ~= workspace then
				track(m, false)
			end
		end
	end
	if Config.PushPlayers then
		for _, p in Players:GetPlayers() do
			if p.Character and p.Character.PrimaryPart then
				track(p.Character, true)
			end
		end
	end
end
local function snap(m: Model, part: BasePart, wind: Vector3)
	noise("Snap", part, 3, 0.55)
	noise("Snap", part, 2, 0.4)
	for _, p in m:GetDescendants() do
		if p:IsA("BasePart") and string.find(string.lower(p.Name), "spike") and p.Transparency < 1 then
			-- a copy flies off; the real one is hidden until the vehicle is repaired
			local bit = p:Clone()
			bit:ClearAllChildren()
			bit.Anchored, bit.CanCollide, bit.CollisionGroup = false, true, "Wreckage"
			bit.Parent = workspace
			bit.AssemblyLinearVelocity = wind * 0.5 + Vector3.new(0, 30, 0)
			task.delay(20, bit.Destroy, bit)
			p:SetAttribute("BrokenOff", true)
			p.Transparency = 1
		end
	end
end
local function throw(dt: number)
	for part, c in movers do
		local m = c.model
		if not part.Parent or not m.Parent then
			movers[part] = nil
			continue
		end
		if not storm then
			c.push.Force = Vector3.zero
			continue
		end
		local wind, mph, pull = windAt(part.Position)
		local v = part.AssemblyLinearVelocity
		local mass, g = part.AssemblyMass, workspace.Gravity
		if c.person then
			local human = m:FindFirstChildOfClass("Humanoid")
			if human and human.SeatPart then
				c.push.Force = Vector3.zero -- the vehicle carries them
				continue
			end
			local over = math.max(mph - 45, 0) / 45
			local up = math.clamp((mph / 95) ^ 2, 0, 1.25) * math.clamp(1 - (part.Position.Y - ground) / 240, 0, 1)
			local flying = mph > 95
			c.push.Force = if flying then ((wind + pull - v) * Vector3.new(1, 0, 1) * 1.4 + Vector3.new(0, g * up, 0)) * mass else wind.Unit * mass * 60 * math.min(over, 1.2)
			if human then
				human.PlatformStand = flying
			end
			continue
		end
		local deployed = m:GetAttribute("Deployed") == true
		local limit = (m:GetAttribute("WindLimit") or Config.VehicleLimit) * (if deployed then 1 else Config.NotDeployed)
		local loose = m:GetAttribute("Loose") == true
		if not loose then
			local strain = (mph / limit) ^ 2
			m:SetAttribute("WindStrain", math.round(strain * 50) / 50)
			c.over = if strain > 1 then c.over + dt else math.max(c.over - dt * 0.3, 0)
			c.push.Force = if deployed then Vector3.zero else wind.Unit * mass * 15 * math.min(strain, 1.5)
			if c.over > 0.5 then
				c.over, c.calm, loose = 0, 0, true
				m:SetAttribute("Loose", true)
				if deployed then
					m:SetAttribute("Deployed", false)
					m:SetAttribute("SpikesBroken", true)
					snap(m, part, wind)
					Broke:Fire(m)
				end
				-- a vehicle that locks down by anchoring is let go
				for _, p in m:GetDescendants() do
					if p:IsA("BasePart") and p.Anchored then
						p.Anchored = false
					end
				end
			end
		end
		if loose then
			local up = math.clamp((mph / 150) ^ 2, 0, 1.25) * math.clamp(1 - (part.Position.Y - ground) / 240, 0, 1)
			c.push.Force = ((wind + pull - v) * Vector3.new(1, 0, 1) * 1.1 + Vector3.new(0, g * up, 0)) * mass
			c.calm = if mph < 75 and v.Magnitude < 25 then c.calm + dt else 0
			if c.calm > 1.5 then
				m:SetAttribute("Loose", false)
			end
		end
	end
end

---------------------------------------------------------------- destruction
local buildings, known = {}, {}
local loose, broken = {}, {} -- pieces moving now; everything that has moved, with where it belongs
local function kindOf(p: BasePart): string?
	local kind = p:GetAttribute("Kind")
	if kind then
		return kind
	end
	local n = string.lower(p.Name)
	local function named(...)
		for _, w in { ... } do
			if string.find(n, w, 1, true) then
				return true
			end
		end
		return false
	end
	if named("floor", "slab", "foundation", "road", "street", "sidewalk", "terrain", "baseplate", "ground") then
		return nil -- stays
	elseif p.Material == Enum.Material.Glass or named("glass", "window") then
		return "Glass"
	elseif named("shingle", "sign") then
		return "Cover"
	elseif named("roof", "ceiling", "rafter") then
		return "Deck"
	elseif named("door", "porch", "fence", "awning", "leaves", "leaf") then
		return "Porch"
	elseif named("chimney") then
		return "Chimney"
	elseif named("inner", "interior") then
		return "Inner"
	end
	return "Wall"
end
local function addBuilding(m: Instance)
	if known[m] or m == root or isVehicle(m) then
		return
	end
	if m:IsA("Folder") or (m:IsA("Model") and not m:FindFirstChildWhichIsA("BasePart") and #m:GetChildren() > 1) then
		-- a group of buildings: each one breaks on its own
		for _, k in m:GetChildren() do
			addBuilding(k)
		end
	elseif m:IsA("Model") or m:IsA("BasePart") then
		known[m] = true
		local base = (m :: any):GetPivot()
		table.insert(buildings, { model = m, base = base, pos = base.Position })
	end
end
local function findBuildings()
	for _, name in Config.Folders do
		local f = workspace:FindFirstChild(name)
		if f then
			for _, k in f:GetChildren() do
				addBuilding(k)
			end
		end
	end
	for _, m in Tags:GetTagged("Destructible") do
		addBuilding(m)
	end
end
local function wake(b)
	-- parts are only listed once the storm gets near, so a quiet map costs nothing
	b.parts = {}
	local items, all = {}, b.model:GetDescendants()
	if b.model:IsA("BasePart") then
		table.insert(all, b.model)
	end
	for _, p in all do
		local kind = if p:IsA("BasePart") then kindOf(p) else nil
		if kind then
			local at = b.base:PointToObjectSpace(p.Position) / S
			table.insert(b.parts, p)
			table.insert(items, { kind, at.X, at.Y, at.Z })
		end
	end
	b.frame = Damage.new(b.model:GetAttribute("Class") or "Typical", items)
end
local function remember(part: BasePart)
	broken[part] = broken[part] or { part.CFrame, part.Parent, part.CanCollide, part.Transparency, part.Anchored, part.CollisionGroup }
end
local function release(part: BasePart, wind: Vector3)
	remember(part)
	if #loose >= Config.MaxLoose then
		-- too many in the air: the oldest one lands, flat, right below where it is
		local old = table.remove(loose, 1).part
		local size, p = old.Size, old.Position
		local tall = size.Y > size.Z
		old.Anchored = true
		old.CFrame = CFrame.new(p.X, (floorAt(p) or ground) + (if tall then size.Z else size.Y) / 2, p.Z) * CFrame.Angles(0, math.random() * 6, 0) * CFrame.Angles(if tall then math.pi / 2 else 0, 0, 0)
	end
	for _, j in part:GetJoints() do
		j:Destroy()
	end
	part.CollisionGroup, part.CanCollide, part.Anchored = "Wreckage", true, false
	part.AssemblyLinearVelocity = wind * 0.35 + Vector3.new(0, 12 + math.random() * 22, 0)
	part.AssemblyAngularVelocity = Vector3.new(math.random() - 0.5, math.random() - 0.5, math.random() - 0.5) * 9
	table.insert(loose, { part = part, sail = 0.5 + math.random() * 0.9, still = 0 })
end
local function rebuild()
	for part, was in broken do
		part.Anchored = was[5]
		part.CFrame, part.Parent, part.CanCollide, part.Transparency, part.CollisionGroup = was[1], was[2], was[3], was[4], was[6]
		part.AssemblyLinearVelocity = Vector3.zero
	end
	table.clear(broken)
	table.clear(loose)
	for _, b in buildings do
		b.parts, b.frame = nil, nil
	end
end
local function hit(dt: number)
	if not storm or storm.power < 0.05 then
		return
	end
	local reach, budget = storm.shape.core * 5 * S, 30
	for _, b in buildings do
		if budget <= 0 then
			break
		end
		local dx, dz = b.pos.X - storm.x * S, b.pos.Z - storm.z * S
		if dx * dx + dz * dz < reach * reach and b.model.Parent then
			local wind, mph = windAt(b.pos)
			if mph < 62 then
				continue
			end
			if not b.frame then
				wake(b)
			end
			if mph < b.frame.weakest then
				continue
			end
			local own = b.base:VectorToObjectSpace(wind) * (2.237 / S)
			for i, n in b.frame:step(own.X, own.Z, dt) do
				local part = b.parts[n]
				if not part.Parent then
					continue
				end
				budget -= 1
				if part.Material == Enum.Material.Glass then
					remember(part)
					part.Transparency, part.CanCollide = 1, false
					if i == 1 then
						noise("Glass", part, 0.7, 0.9 + math.random() * 0.3)
					end
				else
					release(part, wind)
					if i == 1 then
						noise("Break", part, 1, 0.5 + math.random() * 0.4)
					end
				end
			end
		end
	end
end
local function carry(dt: number)
	for i = #loose, 1, -1 do
		local l = loose[i]
		local part: BasePart = l.part
		if part.Parent == nil then
			table.remove(loose, i)
			continue
		end
		local wind, mph, pull = Vector3.zero, 0, Vector3.zero
		if storm then
			wind, mph, pull = windAt(part.Position)
		end
		local v = part.AssemblyLinearVelocity
		if mph > 70 then
			local target = wind * 0.8 + pull * 0.6
			local lift = math.clamp((mph - 60) / 110, 0, 1.15) * l.sail * math.clamp(1 - (part.Position.Y - ground) / 700, 0, 1)
			part.AssemblyLinearVelocity = Vector3.new(v.X + (target.X - v.X) * 0.22, v.Y + workspace.Gravity * dt * lift * 1.15, v.Z + (target.Z - v.Z) * 0.22)
			l.still = 0
		elseif v.Magnitude < 3 then
			l.still += dt
			if l.still > 2 then
				-- it has come to rest: stays as wreckage
				part.Anchored = true
				table.remove(loose, i)
			end
		end
	end
end

---------------------------------------------------------------- orders from your own scripts, or from chat
-- Command:Fire("tornado", "wedge", Vector3)   a full-grown one there (or near the players)
-- Command:Fire("storm", "cone", Vector3)      one that builds up from the first cloud
-- Command:Fire("stop")   Command:Fire("rebuild")   Command:Fire("repair", vehicleModel)
local function order(what: any, a: any, b: any)
	if what == "tornado" or what == "storm" then
		local at = if typeof(b) == "Vector3" then b else nil
		if not at then
			local p = Players:GetPlayers()[1]
			local body = p and p.Character and p.Character.PrimaryPart
			at = if body then body.Position + Vector3.new(body.CFrame.LookVector.X, 0, body.CFrame.LookVector.Z) * 600 * S + Vector3.new(120 * S, 0, 0) else Config.Start
			begin(a, at, what == "tornado")
			if body then
				storm.dir = math.atan2(body.Position.X / S - storm.x, body.Position.Z / S - storm.z) + 0.1
			end
		else
			begin(a, at, what == "tornado")
		end
	elseif what == "stop" then
		storm = nil
	elseif what == "rebuild" then
		rebuild()
	elseif what == "repair" and typeof(a) == "Instance" then
		a:SetAttribute("SpikesBroken", false)
		for _, p in a:GetDescendants() do
			if p:GetAttribute("BrokenOff") then
				p:SetAttribute("BrokenOff", nil)
				p.Transparency = 0
			end
		end
	end
	share()
end
Command.Event:Connect(order)
local function listen(p: Player)
	p.Chatted:Connect(function(text: string)
		if Config.ChatCommands and (RunService:IsStudio() or p.UserId == game.CreatorId) then
			local what, kind = string.match(string.lower(text), "^/(%a+)%s*(%a*)")
			if what then
				order(what, if kind == "" then nil else kind, nil)
			end
		end
	end)
end
Players.PlayerAdded:Connect(listen)
for _, p in Players:GetPlayers() do
	listen(p)
end

---------------------------------------------------------------- clock
begin(if Config.StartKind == "" then nil else Config.StartKind, Config.Start, Config.StartFullGrown)
local fast, slow, rare = 0, 0, 9
RunService.Heartbeat:Connect(function(dt)
	dt = math.min(dt, 0.1)
	if storm then
		storm:step(dt)
		if math.max(math.abs(storm.x), math.abs(storm.z)) * S > Config.Range then
			storm = nil
			if Config.Repeat then
				local a = math.random() * math.pi * 2
				begin(nil, Vector3.new(math.sin(a), 0, math.cos(a)) * Config.Range * 0.5)
			end
		end
	end
	fast += dt
	slow += dt
	rare += dt
	if rare > 2 then
		rare = 0
		findBuildings()
		lookAround()
		if storm then
			-- only the land itself, not a roof it happens to pass over
			local skip = { root }
			for _, b in buildings do
				table.insert(skip, b.model)
			end
			for part in movers do
				table.insert(skip, movers[part].model)
			end
			rays.FilterDescendantsInstances = skip
			ground = floorAt(Vector3.new(storm.x * S, 2000, storm.z * S)) or ground
		end
	end
	if fast > 0.1 then
		share()
		throw(fast)
		carry(fast)
		fast = 0
	end
	if slow > 0.25 then
		hit(slow)
		slow = 0
	end
end)
