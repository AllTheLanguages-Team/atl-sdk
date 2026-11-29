// [server] AI units (sm.unit).
// Copyright (c) 2026 The ATL Team.

package units

import (
	"atl"
	"atl/sm"
)

// [server] Creates a creature controlled by AI.
//
// Parameters:
//   - uuid: the character type's uuid.
//   - position: where its feet go.
//   - yaw: which way it faces, in radians.
//   - data: values passed to its unit script. Pass nil for none.
//
// Returns: the new unit.
func Create(uuid sm.Uuid, position sm.Vec3, yaw float64, data atl.Value) sm.Unit {
	return atl.CallAs[sm.Unit](atl.Cached("sm.unit.createUnit"), uuid, position, yaw, data)
}

// [server] Every unit.
//
// Returns: the units.
func All() []sm.Unit { return atl.AsSlice[sm.Unit](atl.Cached("sm.unit.getAllUnits").Call()) }

// [server] The units near a position.
//
// Parameters:
//   - world: the world.
//   - position: the center of the area, in world space.
//   - rng: the furthest distance, in meters.
//
// Returns: the units.
func InRange(world sm.World, position sm.Vec3, rng float64) []sm.Unit {
	return atl.AsSlice[sm.Unit](atl.Cached("sm.unit.getUnitsInRange").Call(world, position, rng))
}

// [server] Removes a unit at once, skipping its death.
//
// Parameters:
//   - unit: the unit.
func ForceDestroy(unit sm.Unit) { atl.Cached("sm.unit.forceDestroy").Invoke(unit) }
