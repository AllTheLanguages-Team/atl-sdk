// [server] Fire (sm.fire).
// Copyright (c) 2026 The ATL Team.

package fire

import (
	"atl"
	"atl/sm"
)

// [server] Whether anything is burning in an area.
//
// Parameters:
//   - position: the area's center.
//   - radius: the area's radius, in meters.
//   - world: the world to check.
//
// Returns: true if something burns there.
func IsAreaBurning(position sm.Vec3, radius float64, world sm.World) bool {
	return atl.CallAs[bool](atl.Cached("sm.fire.isAreaBurning"), position, radius, world)
}

// [server] Sets fire to everything flammable in an area.
//
// Parameters:
//   - position: the area's center.
//   - radius: the area's radius, in meters.
//   - flag: the game's ignite flag. Pass nil for the default.
//   - world: the world. Pass sm.World{} for the current world.
func IgniteSphere(position sm.Vec3, radius float64, flag *bool, world sm.World) {
	atl.Cached("sm.fire.igniteSphere").Invoke(position, radius, flag, world)
}

// [server] Every shape that is burning.
//
// Returns: the shapes.
func BurningShapes() []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.fire.getBurningShapes").Call())
}

// [server] Limits how many fires can burn at once.
//
// Parameters:
//   - limit: the most fires.
func SetLimit(limit int) { atl.Cached("sm.fire.setFireLimit").Invoke(limit) }
