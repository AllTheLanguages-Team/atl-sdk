// Creating and finding worlds (sm.world).
// Copyright (c) 2026 The ATL Team.

package worlds

import (
	"atl"
	"atl/sm"
)

// [server] Creates a new world run by a script class, for example
// `worlds.Create("$CONTENT_DATA/Scripts/World.lua", "World")`.
//
// Parameters:
//   - scriptPath: the path of the Lua file defining the world class.
//   - className: the world class's name in that file.
//   - terrainParams: values passed to the world's terrain script. Pass nil for none.
//   - seed: the world's random seed. Pass nil for a random one.
//
// Returns: the new world.
func Create(scriptPath, className string, terrainParams atl.Value, seed *int) sm.World {
	return atl.CallAs[sm.World](atl.Cached("sm.world.createWorld"), scriptPath, className, terrainParams, seed)
}

// [server] Loads a world that was created earlier, for example one kept in storage.
//
// Parameters:
//   - w: a world from worlds.Create(), for example one kept in storage.
//
// Returns: true if it loaded.
func Load(w sm.World) bool { return atl.CallAs[bool](atl.Cached("sm.world.loadWorld"), w) }

// The world the running script is in.
//
// Returns: the world.
func Current() sm.World { return atl.CallAs[sm.World](atl.Cached("sm.world.getCurrentWorld")) }

// [server] The world of a creative save made before custom worlds existed.
//
// Returns: the world.
func LegacyCreativeWorld() sm.World {
	return atl.CallAs[sm.World](atl.Cached("sm.world.getLegacyCreativeWorld"))
}

// An area where something in the world changed, as a sphere.
type DirtySphere struct {
	Center sm.Vec3
	Radius float64
}

// The areas where something in the world changed recently, for example where terrain was dug.
//
// Parameters:
//   - position: only report areas near this point. Pass nil for all.
//   - radius: how near to `position`, in meters. Pass nil for the default.
//
// Returns: the changed areas.
func DirtySpheres(position *sm.Vec3, radius *float64) []DirtySphere {
	t := atl.Cached("sm.world.getDirtySpheres").Call(position, radius)
	if !t.Is(atl.TypeTable) {
		return nil
	}
	n := t.Len()
	out := make([]DirtySphere, 0, n)
	for i := 1; i <= n; i++ {
		e := t.Index(i)
		out = append(out, DirtySphere{atl.FieldAs[sm.Vec3](e, "center"), e.Number("radius")})
	}
	return out
}
