// Kinematic hashes (sm.terrainHarvestable).
// Copyright (c) 2026 The ATL Team.

package terrainharvestable

import (
	"atl"
	"atl/sm"
)

// Works out the Harvestable.InitialHash() a harvestable placed with these values will have, so a
// terrain script can recognise it later, for example to remember which trees were cut.
//
// Parameters:
//   - uuid: the harvestable's uuid.
//   - world: the world it's placed in.
//   - position: where it's placed.
//   - rotation: how it's rotated.
//
// Returns: the hash.
func InitialHash(uuid sm.Uuid, world sm.World, position sm.Vec3, rotation sm.Quat) float64 {
	return atl.CallAs[float64](atl.Cached("sm.terrainHarvestable.calculateInitialHash"), uuid, world, position,
		rotation)
}
