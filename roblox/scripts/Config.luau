-- Everything you may want to change.
return {
	Studs = 3, -- studs in a metre: smaller makes the whole storm smaller
	StartKind = "", -- "" for a surprise, or rope, cone, vee, stove, wedge
	StartFullGrown = false, -- true skips the build-up: a tornado is on the ground at once
	Start = Vector3.new(-1000, 0, 2000), -- where the first storm forms, in studs
	Speed = 4.5, -- how fast it crosses the land, metres a second
	Range = 5000, -- studs from the middle of the map; past this it ends and a new storm forms
	Repeat = true, -- a new storm after the last one

	-- What it can destroy: everything in folders with these names in Workspace, and anything tagged "Destructible".
	-- Parts may have an attribute Kind (Cover, Glass, Porch, Chimney, Deck, Gable, Wall, Inner); without one it goes by name and material.
	-- Models may have an attribute Class (Weak, Typical, Strong, Masonry, Barn, Canopy).
	Folders = { "Buildings", "Houses", "Town", "Destructible" },
	MaxLoose = 260, -- pieces in the air at once

	-- Any model with a VehicleSeat, or tagged "StormVehicle", is a vehicle.
	-- Set its attribute Deployed to true when it is locked down. Attribute WindLimit (mph) sets what it holds against.
	VehicleLimit = 200,
	NotDeployed = 0.62, -- share of that limit it stands when it is not deployed
	PushPlayers = true, -- people on foot are blown away too

	ChangeSky = true, -- darkens the clouds and the air as the storm grows
	ShowGauge = true, -- the small box with distance, direction and wind
	ChatCommands = true, -- the owner of the game can type  /tornado wedge   /storm   /stop   /rebuild

	-- Your own sounds as "rbxassetid://123". Empty: a built-in sound, or none.
	Sounds = { Wind = "", Roar = "", Snap = "", Break = "", Glass = "" },
}
