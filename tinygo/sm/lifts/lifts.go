// [server] Lifts not owned by a player (sm.lift).
// Copyright (c) 2026 The ATL Team.

package lifts

import (
	"atl"
	"atl/sm"
)

// [server] Places a lift that no player owns.
//
// Parameters:
//   - world: the world to place it in.
//   - position: where to place it.
//   - body: a creation to put on it. Pass sm.Body{} for none.
//   - level: the lift's height. Pass nil for the default.
//   - rotation: the lift's rotation step. Pass nil for the default.
func CreateNonPlayer(world sm.World, position sm.Vec3, body sm.Body, level, rotation *int) {
	atl.Cached("sm.lift.createNonPlayerLift").Invoke(world, position, body, level, rotation)
}

// [server] Puts a creation on an invisible lift, holding it in place (see Body.IsOnVirtualLift()).
//
// Parameters:
//   - world: the world the creation is in.
//   - body: any body of the creation.
func CreateVirtual(world sm.World, body sm.Body) {
	atl.Cached("sm.lift.createVirtualLift").Invoke(world, body)
}
