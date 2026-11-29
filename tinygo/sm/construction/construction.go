// Building blocks onto a Lift, Shape or Joint (sm.construction).
// Copyright (c) 2026 The ATL Team.

package construction

import (
	"atl"
	"atl/sm"
)

// [server] Places a block onto a lift, shape or joint.
//
// Parameters:
//   - uuid: the block's uuid.
//   - localPosition: where to place it, relative to `on`.
//   - on: the lift, shape or joint to build on.
func BuildBlock(uuid sm.Uuid, localPosition sm.Vec3, on atl.Wrapper) {
	atl.Cached("sm.construction.buildBlock").Invoke(uuid, localPosition, on)
}

// Checks whether a block could be placed somewhere.
//
// Parameters:
//   - uuid: the block's uuid.
//   - localPosition: where it would go, relative to `on`.
//   - localNormal: the direction of the surface it's placed on.
//   - on: the lift, shape or joint it would be built on.
//
// Returns: true if it can be placed there.
func ValidateLocalPosition(uuid sm.Uuid, localPosition, localNormal sm.Vec3, on atl.Wrapper) bool {
	return atl.CallAs[bool](atl.Cached("sm.construction.validateLocalPosition"), uuid, localPosition, localNormal, on)
}
