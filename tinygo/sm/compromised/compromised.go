// [server] Compromised (structurally weakened) shapes (sm.compromised).
// Copyright (c) 2026 The ATL Team.

package compromised

import (
	"atl"
	"atl/sm"
)

// [server] Weakens a shape in an area.
//
// Parameters:
//   - position: the area's center.
//   - radius: the area's radius, in meters.
//
// Returns: true if a shape was found and weakened.
func CompromiseShapeInSphere(position sm.Vec3, radius float64) bool {
	return atl.CallAs[bool](atl.Cached("sm.compromised.compromiseShapeInSphere"), position, radius)
}

// [server] Every weakened shape.
//
// Parameters:
//   - world: the world. Pass sm.World{} for the current world.
//
// Returns: the shapes.
func Shapes(world sm.World) []sm.Shape {
	return atl.AsSlice[sm.Shape](atl.Cached("sm.compromised.getCompromisedShapes").Call(world))
}

// [server] Whether a world has any weakened shapes.
//
// Parameters:
//   - world: the world to check.
//
// Returns: true if there are some.
func Any(world sm.World) bool {
	return atl.CallAs[bool](atl.Cached("sm.compromised.hasCompromisedShapes"), world)
}
