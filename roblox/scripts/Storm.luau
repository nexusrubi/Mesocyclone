-- The life of one storm: cumulus towers, thunderstorm, rotation, wall cloud, funnel, tornado, rope-out, then it cycles.
-- Metres, metres a second, and mph for the tornado's wind.
local Storm = {}
Storm.__index = Storm
Storm.Base = 450

-- radius at the ground and at the cloud, how late it flares, snaking, wind, core radius
Storm.Kinds = {
	{ Id = "rope", Name = "Rope", EF = "EF1", Odds = 26, rg = 8, rt = 22, pw = 1.5, bend = 95, wind = 105, core = 28 },
	{ Id = "cone", Name = "Cone", EF = "EF2", Odds = 30, rg = 46, rt = 128, pw = 2.1, bend = 26, wind = 135, core = 66 },
	{ Id = "vee", Name = "V-shape", EF = "EF3", Odds = 14, rg = 30, rt = 225, pw = 1.25, bend = 12, wind = 160, core = 72 },
	{ Id = "stove", Name = "Stovepipe", EF = "EF4", Odds = 16, rg = 64, rt = 76, pw = 1.6, bend = 16, wind = 180, core = 80 },
	{ Id = "wedge", Name = "Wedge", EF = "EF5", Odds = 14, rg = 170, rt = 520, pw = 0.85, bend = 6, wind = 240, core = 200 },
}
local BABY = { rg = 2.5, rt = 26, pw = 1.6, bend = 34, wind = 72, core = 17 }
Storm.Phases = { "Cumulus towers", "Thunderstorm", "Rotation", "Wall cloud", "Funnel cloud", "Tornado", "Roping out" }
local NEXT = { 2, 3, 4, 5, 6, 7, 3 }
-- tower, rain, rotation at the end of each phase
local GOAL = { { 0.55, 0.05, 0 }, { 1, 0.8, 0 }, { 1, 1, 0.5 }, { 1, 1, 1 }, { 1, 1, 1 }, { 1, 1, 1 }, { 1, 1, 0.55 } }
local LENGTH = { { 9, 15 }, { 11, 17 }, { 9, 22 }, { 9, 20 }, { 6, 14 }, { 70, 170 }, { 14, 24 } }

local function ease(x)
	x = math.clamp(x, 0, 1)
	return x * x * (3 - 2 * x)
end
local function mix(a, b, k)
	return a + (b - a) * k
end
Storm.ease, Storm.mix = ease, mix

function Storm.new(kind: string?, x: number, z: number, speed: number)
	local self = setmetatable({}, Storm)
	self.want, self.x, self.z, self.v = kind, x, z, speed
	self.dir = math.atan2(-x, -z) + 0.1
	self.t, self.seed = 0, math.random() * 9
	self.form, self.from = { 0.2, 0, 0 }, { 0.2, 0, 0 }
	self.touch, self.power, self.size, self.size0, self.touch0 = 0, 0, 0, 0, 0
	self:_new()
	self:_enter(1)
	self:_shape()
	return self
end
function Storm:_new()
	self.kind = nil
	for i, k in Storm.Kinds do
		if k.Id == self.want then
			self.kind = i
		end
	end
	if not self.kind then
		local r = math.random() * 100
		for i, k in Storm.Kinds do
			r -= k.Odds
			if r < 0 then
				self.kind = i
				break
			end
		end
		self.kind = self.kind or 2
	end
	self.strength = mix(0.86, 1.1, math.random())
	self.born = mix(0.02, 0.4, math.random())
	self.grow = mix(14, 55, math.random())
	self.fizzle = math.random() < 0.22
end
function Storm:_enter(phase: number)
	self.phase, self.pt = phase, 0
	self.len = mix(LENGTH[phase][1], LENGTH[phase][2], math.random())
	self.from, self.size0, self.touch0 = table.clone(self.form), self.size, self.touch
end
-- straight to a full-grown tornado
function Storm:mature()
	self.form = { 1, 1, 1 }
	self.born, self.size, self.touch, self.power = 1, 1, 1, 1
	self:_enter(6)
	self.grow, self.len = 1, 400
	self:_shape()
end
function Storm:_shape()
	local e, t = ease(self.size), Storm.Kinds[self.kind]
	local s = {}
	for k, b in BABY do
		s[k] = mix(b, t[k], e)
	end
	s.wind *= mix(1, self.strength, e)
	if self.phase == 7 then
		s.bend += 85 * ease(self.pt / self.len)
	end
	self.shape = s
end
function Storm:step(dt: number)
	self.t += dt
	self.pt += dt
	local k = self.pt / self.len
	for i = 1, 3 do
		self.form[i] = mix(self.from[i], GOAL[self.phase][i], ease(k))
	end
	if self.phase == 5 then
		self.size, self.touch = self.born, ease(k) * 0.72
	elseif self.phase == 6 then
		self.touch = math.min(self.touch + dt / 7, 1)
		local w = 0.06 * math.sin(self.t * 0.21 + self.seed)
		self.size = math.min(math.max(mix(self.born, 1, ease(self.pt / self.grow)) + w * ease(self.pt / 20), self.born), 1)
	elseif self.phase == 7 then
		self.size, self.touch = self.size0 * (1 - ease(k * 1.4)), self.touch0 * (1 - ease((k - 0.45) / 0.55))
	else
		self.touch = math.max(self.touch - dt / 5, 0)
	end
	self.power = ease((self.touch - 0.38) / 0.45) * mix(0.55, 1, self.size)
	self:_shape()
	if k >= 1 then
		if self.phase == 5 and self.fizzle then
			self.fizzle = false
			self:_enter(4)
		else
			if self.phase == 7 then
				self:_new()
			end
			self:_enter(NEXT[self.phase])
		end
	end
	self.dir += math.sin(self.t * 0.13 + self.seed) * 0.01 * dt
	self.x += math.sin(self.dir) * self.v * dt
	self.z += math.cos(self.dir) * self.v * dt
end

-- The two below also run on players' devices, from the numbers the server shares.
-- s: { x, z, dir, v, power, form1, form3, wind, core }. Returns wind in metres a second along x and z.
function Storm.wind(s, x: number, z: number, time: number): (number, number)
	local dx, dz = x - s.x, z - s.z
	local r, c = math.max(math.sqrt(dx * dx + dz * dz), 1), s.core
	local v = s.wind / 2.237 * (if r < c then r / c else (c / r) ^ 0.85) * s.power
	local gust = 1 + 0.10 * math.sin(time * 2.7 + x * 0.02) + 0.06 * math.sin(time * 6.1)
	local m = 9 * s.form3 * math.min(900 / r, 1) * math.min(r / 300, 1)
	local drift = s.v * math.min(1500 / r, 1) * 0.5 * s.form1
	local a = v * (if r < c then 0.1 else 0.42) + m
	return (dz / r * v - dx / r * a) * gust + math.sin(s.dir) * drift + 2, (-dx / r * v - dz / r * a) * gust + math.cos(s.dir) * drift
end
-- a vehicle that has broken loose is also drawn in towards the core
function Storm.pull(s, x: number, z: number): (number, number)
	local dx, dz = s.x - x, s.z - z
	local d = math.max(math.sqrt(dx * dx + dz * dz), 1)
	local r = d / s.core
	local a = s.wind / 2.237 * s.power * 1.5 * math.clamp((r - 0.25) / 0.5, 0, 1) * math.exp(-math.max(r - 1, 0) * 1.2)
	return dx / d * a, dz / d * a
end
-- radius of the funnel at a height, 0 = ground, 1 = cloud
function Storm.radius(s, h: number): number
	return s.rg + (s.rt - s.rg) * math.clamp(h, 0, 1) ^ s.pw
end
-- how far the funnel leans off its foot at a height, metres
function Storm.lean(s, h: number, time: number): (number, number)
	local b = s.bend * h
	return math.sin(h * 4.2 + time * 0.21) * b * 0.8, math.cos(h * 3.1 + time * 0.17) * b * 0.6 - b * 0.6
end
return Storm
