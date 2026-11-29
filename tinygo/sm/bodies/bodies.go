// Bodies (sm.body).
// Copyright (c) 2026 The ATL Team.

package bodies

import (
	"atl"
	"atl/sm"
)

// [server] Creates an empty body to build on with Body.CreateBlock() and Body.CreatePart().
//
// Parameters:
//   - position: where the body goes.
//   - rotation: how it's rotated.
//   - dynamic: true for a body that moves with physics, false for one fixed in place.
//
// Returns: the new body.
func Create(position sm.Vec3, rotation sm.Quat, dynamic bool) sm.Body {
	return atl.CallAs[sm.Body](atl.Cached("sm.body.createBody"), position, rotation, dynamic)
}

// Every body.
//
// Parameters:
//   - world: only bodies in this world. Pass sm.World{} for every world.
//
// Returns: the bodies.
func All(world sm.World) []sm.Body {
	return atl.AsSlice[sm.Body](atl.Cached("sm.body.getAllBodies").Call(world))
}

// Groups bodies into the creations they belong to.
//
// Parameters:
//   - bodies: the bodies to group, in any order.
//
// Returns: one list of bodies per creation.
func Creations(bodies []sm.Body) [][]sm.Body {
	return atl.AsSlice[[]sm.Body](atl.Cached("sm.body.getCreationsFromBodies").Call(atl.List(bodies)))
}
