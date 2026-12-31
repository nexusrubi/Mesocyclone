--[[
TORNADO SYSTEM

1. Put this folder in Workspace and press Play. A storm builds up and drops a tornado.
   For one right away, type in chat:  /tornado wedge   (or rope, cone, vee, stove)
2. Buildings: put them in a folder in Workspace called Buildings, or tag them "Destructible".
   Name parts Window, Roof, Door, Chimney... and each breaks at the wind that breaks it in real life. Everything else counts as wall.
   Parts called Floor, Slab, Foundation or Road stay.
3. Vehicles: any model with a VehicleSeat works. When your deploy script has locked it down, do
       vehicle:SetAttribute("Deployed", true)
   and set what it holds against:  vehicle:SetAttribute("WindLimit", 223)
   (Dominator 1: 183, Dominator 2: 190, Dominator 3: 223, TIV 2: 216)
   Over that wind, parts with "Spike" in their name snap off and it flies.
   SpikesBroke.Event tells your scripts which vehicle. It sets the attributes Deployed = false and SpikesBroken = true.
4. From your own server scripts:
       workspace.TornadoSystem.Command:Fire("tornado", "wedge", Vector3.new(0, 0, 500))
       "storm" builds up slowly, "stop", "rebuild", and "repair" with a vehicle.
5. Sizes, speed, sounds and the rest are in Config.
]]
