-- How buildings come apart. Limits follow the Enhanced Fujita scale: the 3-second gust, mph, at which each part usually fails,
-- shifted by how well that building was put together.
local Damage = {}
Damage.__index = Damage

local TYPICAL = { Cover = 88, Glass = 98, Porch = 95, Chimney = 116, Deck = 122, Gable = 124, Wall = 143, Inner = 172 }
local function limit(class: string, kind: string): number
	local t = TYPICAL[kind]
	if class == "Weak" then
		return t * 0.88
	elseif class == "Strong" then
		return if kind == "Cover" then 96 else t * 1.15
	elseif class == "Masonry" then
		return if kind == "Glass" then 90 elseif kind == "Cover" then 86 elseif kind == "Deck" or kind == "Gable" then 119 else 152
	elseif class == "Barn" then
		return if kind == "Cover" or kind == "Glass" then 78 elseif kind == "Deck" or kind == "Gable" or kind == "Porch" then 92 else 104
	elseif class == "Canopy" then
		return 100
	end
	return t
end
local ROOF = { Cover = true, Deck = true }
function Damage.ef(mph: number): number?
	local best = nil
	for i, v in { 65, 86, 111, 136, 166, 201 } do
		if mph >= v then
			best = i - 1
		end
	end
	return best
end

-- items: { { kind, x, y, z } } in the building's own space, metres
function Damage.new(class: string, items: { { any } })
	local quality = 0.94 + math.random() * 0.13
	local lx, hx, lz, hz = 1e9, -1e9, 1e9, -1e9
	for _, p in items do
		lx, hx, lz, hz = math.min(lx, p[2]), math.max(hx, p[2]), math.min(lz, p[4]), math.max(hz, p[4])
	end
	local parts, weakest = {}, 1e9
	for n, it in items do
		local kind, x, y, z = it[1], it[2], it[3], it[4]
		-- each part rests on the nearest parts that carry it
		local near = {}
		for m, o in items do
			local d, up = math.sqrt((o[2] - x) ^ 2 + (o[4] - z) ^ 2), o[3]
			local ok = false
			if kind == "Cover" then
				ok = o[1] == "Deck"
			elseif kind == "Deck" or kind == "Gable" or kind == "Chimney" then
				ok = o[1] == "Wall"
			elseif kind == "Wall" or kind == "Inner" then
				ok = o[1] == kind and up < y - 1.5 and d < 1.6
			elseif kind == "Glass" then
				ok = o[1] == "Wall" and math.abs(up - y) < 1.6
			end
			if ok then
				table.insert(near, { d, m })
			end
		end
		table.sort(near, function(a, b)
			return a[1] < b[1]
		end)
		local on = {}
		for i = 1, math.min(#near, if kind == "Deck" or kind == "Gable" then 4 else 1) do
			on[i] = near[i][2]
		end
		local len = math.sqrt(x * x + y * y + z * z)
		local lim = limit(class, kind) * 1.06 * quality * (0.90 + math.random() * 0.22)
		weakest = math.min(weakest, lim * 0.86)
		parts[n] = {
			kind = kind, roof = ROOF[kind] == true, ux = x / math.max(len, 0.1), uz = z / math.max(len, 0.1), on = on, limit = lim,
			strain = 0, tough = 0.15 + math.random() * 0.85, gone = false,
			edge = math.min(x - lx, hx - x) < 1.6 or math.min(z - lz, hz - z) < 1.6,
		}
	end
	return setmetatable({ parts = parts, weakest = weakest, open = false }, Damage)
end
-- wind in the building's own space, mph. Returns the numbers of the parts that let go now.
function Damage:step(wx: number, wz: number, dt: number): { number }
	local v, out = math.sqrt(wx * wx + wz * wz), {}
	local nx, nz = wx / math.max(v, 0.1), wz / math.max(v, 0.1)
	for n, p in self.parts do
		if p.gone then
			continue
		end
		local standing = 0
		for _, m in p.on do
			if not self.parts[m].gone then
				standing += 1
			end
		end
		-- resting on nothing: it comes down
		local fallen = #p.on > 0 and standing * 4 < #p.on * 2
		local k = 1
		if p.roof and p.edge then
			k *= 0.95
		end
		if not p.roof and p.ux * nx + p.uz * nz < -0.3 then
			k *= 0.97
		end
		-- once a window goes, the air inside pushes up and out
		if self.open and p.kind ~= "Cover" and p.kind ~= "Glass" then
			k *= 0.96
		end
		local over = v / (p.limit * k)
		local load = math.max(over * over - 1, 0) * 3.5
		p.strain += load / (1 + load * 1.6) * dt + (if fallen then 1.6 * dt else 0)
		if p.strain >= p.tough then
			p.gone = true
			self.open = self.open or p.kind == "Glass" or p.kind == "Wall"
			table.insert(out, n)
		end
	end
	return out
end
return Damage
