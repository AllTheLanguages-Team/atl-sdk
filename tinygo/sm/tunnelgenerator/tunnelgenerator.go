// Tunnel generation (sm.tunnelGenerator).
// Copyright (c) 2026 The ATL Team.

package tunnelgenerator

import (
	"atl"
	"atl/sm"
)

// Finds tunnel paths through the box from `min` to `max`. The three tables use the game's own
// formats; see the Scrap Mechanic Lua documentation for sm.tunnelGenerator.generate.
//
// Parameters:
//   - seed: the random seed, so the same inputs give the same tunnels.
//   - min: the box's minimum corner.
//   - max: the box's maximum corner.
//   - pathingSettings: how tunnels may bend and branch.
//   - tunnelRequests: the tunnels to make, with their start and end points.
//   - blockers: areas tunnels must avoid.
//   - gridSize: the size of one step of the path grid.
//
// Returns: the generated tunnel paths.
func Generate(seed int, min, max sm.Vec3, pathingSettings, tunnelRequests, blockers atl.Value,
	gridSize float64) atl.Value {
	return atl.Cached("sm.tunnelGenerator.generate").Call(seed, min, max, pathingSettings, tunnelRequests, blockers,
		gridSize)
}
