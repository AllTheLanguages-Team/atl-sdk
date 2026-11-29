// Blueprint import areas (sm.garage; see sm.Garage).
// Copyright (c) 2026 The ATL Team.

package garages

import (
	"atl"
	"atl/sm"
)

// Creates a garage.
//
// Parameters:
//   - id: your id for the garage.
//   - world: the world it's in.
//   - halfExtents: half its size along x, y and z.
//   - position: its center.
//
// Returns: the garage.
func Create(id int, world sm.World, halfExtents, position sm.Vec3) sm.Garage {
	return atl.CallAs[sm.Garage](atl.Cached("sm.garage.createGarage"), id, world, halfExtents, position)
}

// Finds a garage by id.
//
// Parameters:
//   - id: the garage's id.
//
// Returns: the garage, or an empty one if there is none with that id.
func Get(id int) sm.Garage { return atl.CallAs[sm.Garage](atl.Cached("sm.garage.getGarage"), id) }
