// [server] Harvestables (sm.harvestable).
// Copyright (c) 2026 The ATL Team.

package harvestables

import (
	"atl"
	"atl/sm"
)

// [server] Places a harvestable.
//
// Parameters:
//   - uuid: the harvestable's uuid.
//   - position: where it goes.
//   - rotation: how it's rotated.
//
// Returns: the new harvestable.
func Create(uuid sm.Uuid, position sm.Vec3, rotation sm.Quat) sm.Harvestable {
	return atl.CallAs[sm.Harvestable](atl.Cached("sm.harvestable.createHarvestable"), uuid, position, rotation)
}

// Every harvestable.
//
// Returns: the harvestables.
func All() []sm.Harvestable {
	return atl.AsSlice[sm.Harvestable](atl.Cached("sm.harvestable.getAllHarvestables").Call())
}

// Finds a kinematic by its Harvestable.InitialHash().
//
// Parameters:
//   - hash: the hash from Harvestable.InitialHash().
//
// Returns: the harvestable, or an empty one if none matches.
func ByInitialHash(hash float64) sm.Harvestable {
	return atl.CallAs[sm.Harvestable](atl.Cached("sm.harvestable.getKinematicByInitialHash"), hash)
}
