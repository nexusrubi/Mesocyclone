-- What each player sees and hears: the storm, the funnel, the wind across the screen, and a small gauge.
local root = script.Parent
local Players, RunService, Input, Lighting = game:GetService("Players"), game:GetService("RunService"), game:GetService("UserInputService"), game:GetService("Lighting")
local Config, Storm = require(root:WaitForChild("Config")), require(root:WaitForChild("Storm"))
local S = Config.Studs
local me = Players.LocalPlayer
local Shared = root:WaitForChild("Live")
local HOT, PANEL, INK = Color3.fromRGB(255, 90, 31), Color3.fromRGB(14, 17, 19), Color3.fromRGB(245, 247, 247)

---------------------------------------------------------------- small helpers for the screen
local function make(class: string, props, parent: Instance?)
	local o = Instance.new(class)
	for k, v in props do
		(o :: any)[k] = v
	end
	o.Parent = parent
	return o
end
local function round(o: Instance, r: number)
	make("UICorner", { CornerRadius = UDim.new(0, r) }, o)
	return o
end
local function text(parent, words: string, size: number, props)
	local o = make("TextLabel", { BackgroundTransparency = 1, Font = Enum.Font.ArialBold, Text = words, TextSize = size, TextColor3 = INK, TextXAlignment = Enum.TextXAlignment.Left, Size = UDim2.new(1, 0, 0, size + 6) }, parent)
	for k, v in props or {} do
		o[k] = v
	end
	return o
end
local gui = make("ScreenGui", { Name = "Mesocyclone", ResetOnSpawn = false, IgnoreGuiInset = true, DisplayOrder = 5, ZIndexBehavior = Enum.ZIndexBehavior.Sibling }, me:WaitForChild("PlayerGui"))
local small = Input.TouchEnabled and not Input.KeyboardEnabled

---------------------------------------------------------------- the wind across the screen
local blow = make("Frame", { Name = "Wind", Size = UDim2.fromScale(1, 1), BackgroundColor3 = Color3.fromRGB(74, 74, 70), BackgroundTransparency = 1, BorderSizePixel = 0, ClipsDescendants = true, ZIndex = 1 }, gui)
local streaks = {}
for i = 1, 70 do
	local thick = math.random() < 0.3
	local tone = 46 + math.random() * 84
	local f = make("Frame", { AnchorPoint = Vector2.new(0.5, 0.5), BorderSizePixel = 0, BackgroundColor3 = Color3.fromRGB(tone, tone, tone * 0.94), BackgroundTransparency = 1, Size = UDim2.fromScale(0.5 + math.random() * 0.9, if thick then 0.06 + math.random() * 0.12 else 0.004 + math.random() * 0.012), Rotation = -7 + math.random() * 9 }, blow)
	make("UIGradient", { Transparency = NumberSequence.new({ NumberSequenceKeypoint.new(0, 1), NumberSequenceKeypoint.new(0.5, if thick then 0.35 else 0.1), NumberSequenceKeypoint.new(1, 1) }) }, f)
	streaks[i] = { f = f, x = math.random() * 3 - 1, y = math.random(), v = 1.8 + math.random() * 3.2 }
end

---------------------------------------------------------------- gauge
local find = round(make("Frame", { Name = "Gauge", Visible = Config.ShowGauge, Position = UDim2.fromOffset(12, 60), Size = UDim2.fromOffset(220, 84), BackgroundColor3 = PANEL, BackgroundTransparency = 0.2, BorderSizePixel = 0, ZIndex = 2 }, gui), 16)
local arrow = text(find, "▲", 32, { Size = UDim2.fromOffset(44, 44), Position = UDim2.fromOffset(8, 18), TextColor3 = HOT, TextXAlignment = Enum.TextXAlignment.Center })
local far = text(find, "-", 19, { Position = UDim2.fromOffset(60, 8), Size = UDim2.new(1, -64, 0, 24) })
local phase = text(find, "", 14, { Position = UDim2.fromOffset(60, 33), Size = UDim2.new(1, -64, 0, 20), Font = Enum.Font.Arial })
local wind = text(find, "", 14, { Position = UDim2.fromOffset(60, 55), Size = UDim2.new(1, -64, 0, 20), Font = Enum.Font.Arial })

---------------------------------------------------------------- the storm in the sky
local SMOKE = "rbxasset://textures/particles/smoke_main.dds"
local sky = make("Folder", { Name = "MesocycloneSky" }, workspace)
local clouds = workspace.Terrain:FindFirstChildOfClass("Clouds") or make("Clouds", { Cover = 0.6, Density = 0.4 }, workspace.Terrain)
local air = Lighting:FindFirstChildOfClass("Atmosphere") or make("Atmosphere", { Density = 0.3 }, Lighting)
local hub = make("Part", { Name = "Hub", Anchored = true, CanCollide = false, CanQuery = false, CanTouch = false, Transparency = 1, Size = Vector3.one, CFrame = CFrame.new() }, sky)
-- a solid heart, so nothing can be seen through it
local LAYERS = 26
local heart = {}
for i = 1, LAYERS + 1 do
	local p = make("Part", { Anchored = true, CanCollide = false, CanQuery = false, CanTouch = false, CastShadow = false, Size = Vector3.one, Material = Enum.Material.SmoothPlastic, Color = Color3.fromRGB(70, 72, 76) }, sky)
	heart[i] = { part = p, mesh = make("SpecialMesh", { MeshType = Enum.MeshType.Sphere }, p) }
end
-- soft cloud turning around it, and the wall cloud above
local function puff(tone: number, clear: number)
	local at = make("Attachment", {}, hub)
	local b = make("BillboardGui", { Adornee = at, AlwaysOnTop = false, LightInfluence = 0, Size = UDim2.fromScale(1, 1), ClipsDescendants = false }, at)
	local im = make("ImageLabel", { BackgroundTransparency = 1, Size = UDim2.fromScale(1, 1), Image = SMOKE, ImageTransparency = clear, Rotation = math.random() * 360 }, b)
	return { at = at, gui = b, im = im, tone = tone }
end
local puffs, wall = {}, {}
for i = 1, if small then 110 else 200 do
	local p = puff(0.8 + math.random() * 0.4, 0.15)
	p.h, p.a, p.out, p.s = ((i - 0.5) / (if small then 110 else 200)) ^ 0.9, math.random() * math.pi * 2, 0.82 + math.random() * 0.25, 0.8 + math.random() * 0.6
	puffs[i] = p
end
for i = 1, if small then 45 else 80 do
	local p = puff(0.6 + math.random() * 0.25, 0.1)
	p.r, p.a, p.y, p.s = math.sqrt(math.random()), math.random() * math.pi * 2, math.random(), 0.7 + math.random() * 0.7
	wall[i] = p
end

local function sound(name: string, fallback: string?)
	local id = Config.Sounds[name]
	id = if id == "" then fallback else id
	local s = make("Sound", { Name = name, SoundId = id or "", Looped = true, Volume = 0 }, sky)
	if id then
		s:Play()
	end
	return s
end
local howl, roar = sound("Wind", "rbxasset://sounds/action_falling.ogg"), sound("Roar", "rbxasset://sounds/action_falling.ogg")
roar.PlaybackSpeed = 0.35

---------------------------------------------------------------- every frame
local storm = {}
local function read()
	for k, v in Shared:GetAttributes() do
		if (k == "x" or k == "z") and storm[k] and math.abs(storm[k] - v) < 40 then
			storm[k] += (v - storm[k]) * 0.12 -- smooth between updates
		else
			storm[k] = v
		end
	end
	return storm.x ~= nil
end
local flash, nextFlash = 0, 5
RunService.RenderStepped:Connect(function(dt)
	if not read() then
		return
	end
	local t = workspace:GetServerTimeNow() % 1000
	local camera = workspace.CurrentCamera
	local char = me.Character
	local body = char and char.PrimaryPart
	local here = if body then body.Position else camera.CFrame.Position
	local wx, wz = Storm.wind(storm, here.X / S, here.Z / S, t)
	local speed = math.sqrt(wx * wx + wz * wz) * 2.237

	-- how light it is: clouds and funnel share one color, so they always match
	local hour = Lighting.ClockTime
	local day = math.clamp(math.min(hour - 5.5, 19.8 - hour) / 1.6, 0, 1)
	nextFlash -= dt
	if nextFlash < 0 then
		nextFlash = 2 + math.random() * 9
		flash = if (storm.form1 or 0) > 0.5 then 1 else 0
	end
	flash = math.max(flash - dt * 4, 0)
	local low = math.clamp(1 - math.abs(hour - 19) / 2, 0, 1)
	local glow = 0.10 + 0.42 * day + flash * 0.3 * (1 - day * 0.6)
	local color = Color3.new(math.min(glow * (1 + 0.16 * low), 1), glow, math.min(glow * (1.05 - 0.14 * low), 1))
	local cover = storm.form1 or 0
	if Config.ChangeSky then
		clouds.Cover = 0.45 + 0.5 * cover
		clouds.Density = 0.35 + 0.55 * cover
		clouds.Color = Color3.new(1, 1, 1):Lerp(Color3.fromRGB(105, 110, 118), cover)
		air.Density = 0.26 + 0.12 * (storm.form2 or 0)
	end

	-- the funnel
	local lowest, foot = 1 - storm.touch, Vector3.new(storm.x * S, storm.y, storm.z * S)
	local tall = Storm.Base * S
	local shown = storm.touch > 0.02
	for i, l in heart do
		local h = lowest + (1 - lowest) * (i - 1) / LAYERS
		if shown then
			local r = Storm.radius(storm, h) * S * (if i == 1 and storm.touch < 0.98 then 0.35 else 1)
			local x, z = Storm.lean(storm, h, t)
			l.part.Position = foot + Vector3.new(x * S, h * tall, z * S)
			l.mesh.Scale = Vector3.new(r * 1.85, math.max(tall * (1 - lowest) / LAYERS * 3.2, r * 0.5), r * 1.85)
			l.part.Color = Color3.new(color.R * (0.78 + 0.2 * h), color.G * (0.78 + 0.2 * h), color.B * (0.78 + 0.2 * h))
		end
		l.part.Transparency = if shown then 0 else 1
	end
	for _, p in puffs do
		p.gui.Enabled = shown
		if shown then
			local h = lowest + (1 - lowest) * p.h
			local r = Storm.radius(storm, h) * S
			-- counterclockwise seen from above, faster where it is narrow
			p.a += dt * math.min(storm.wind / 2.237 * S * 0.35 / math.max(r, 12), 2.2)
			p.h = (p.h + dt * 0.012) % 1
			local x, z = Storm.lean(storm, h, t)
			p.at.Position = foot + Vector3.new(x * S + math.sin(p.a) * r * p.out, h * tall, z * S + math.cos(p.a) * r * p.out)
			local size = math.max(r * 1.15, tall * 0.06) * p.s
			p.gui.Size = UDim2.fromScale(size, size)
			local k = p.tone * (0.85 + 0.2 * h)
			p.im.ImageColor3 = Color3.new(math.min(color.R * k, 1), math.min(color.G * k, 1), math.min(color.B * k, 1))
		end
	end
	local spin, wide = storm.form3 or 0, (260 + (storm.rt or 0) * 0.9) * S
	for _, p in wall do
		p.a += dt * 0.05 * spin
		p.at.Position = foot + Vector3.new(math.sin(p.a) * p.r * wide, tall * (1.02 + 0.10 * p.y + 0.10 * p.r - 0.06 * spin * (1 - p.r)), math.cos(p.a) * p.r * wide)
		local size = 170 * S * p.s
		p.gui.Size = UDim2.fromScale(size, size * 0.62)
		p.im.ImageTransparency = 1 - 0.9 * math.clamp((storm.form1 - 0.3) * 1.6, 0, 1)
		p.im.ImageColor3 = Color3.new(math.min(color.R * p.tone, 1), math.min(color.G * p.tone, 1), math.min(color.B * p.tone, 1))
	end

	-- inside it there is nothing but wind
	local eye = camera.CFrame.Position
	local h = math.clamp((eye.Y - foot.Y) / tall, 0, 1)
	local lx, lz = Storm.lean(storm, h, t)
	local function depth(p: Vector3): number
		local d = math.sqrt((p.X - foot.X - lx * S) ^ 2 + (p.Z - foot.Z - lz * S) ^ 2)
		local r = Storm.radius(storm, math.max(h, 0.02)) * S + 14
		return if storm.power > 0.1 and h < 0.98 then math.clamp((r - d) / math.max(r * 0.22, 10) + 0.8, 0, 1) else 0
	end
	local inside = math.max(depth(eye), depth(here))
	local rush = math.max(inside, math.clamp((speed - 70) / 220, 0, 0.35))
	blow.Visible = rush > 0.01
	if blow.Visible then
		blow.BackgroundTransparency = 1 - inside
		blow.BackgroundColor3 = Color3.new(math.max(color.R * 0.72, 0.07), math.max(color.G * 0.72, 0.07), math.max(color.B * 0.7, 0.07))
		for _, s in streaks do
			s.x += s.v * dt * (0.5 + speed / 160)
			if s.x > 1.9 then
				s.x, s.y = -0.9, math.random()
			end
			s.f.Position = UDim2.fromScale(s.x, s.y + math.sin(t * 9 + s.v * 20) * 0.012)
			s.f.BackgroundTransparency = 1 - rush
		end
	end

	-- sound follows the wind
	howl.Volume = math.clamp(speed / 130, 0, 1.4)
	howl.PlaybackSpeed = 0.6 + math.clamp(speed / 300, 0, 0.7)
	roar.Volume = math.clamp(1.8 * storm.power * (1 - (foot - here).Magnitude / (900 * S)), 0, 2)

	if Config.ShowGauge then
		local to = foot - here
		local d = math.sqrt(to.X * to.X + to.Z * to.Z) / S
		far.Text = if d > 1600 then string.format("%.1f mi", d / 1609) else string.format("%d yd", math.round(d * 1.0936 / 10) * 10)
		phase.Text = if storm.phase >= 6 and storm.power > 0.3 then storm.kind .. ", " .. storm.ef else Storm.Phases[storm.phase]
		wind.Text = string.format("Wind %d mph", speed)
		-- degrees to the right of where you are looking
		local ahead = camera.CFrame.LookVector
		arrow.Rotation = math.deg(math.atan2(ahead.X, ahead.Z) - math.atan2(to.X, to.Z))
	end
end)
