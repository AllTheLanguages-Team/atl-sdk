// Players (sm.player).
// Copyright (c) 2026 The ATL Team.

package players

import (
	"atl"
	"atl/sm"
)

// Every player in the game.
//
// Returns: the players.
func All() []sm.Player { return atl.AsSlice[sm.Player](atl.Cached("sm.player.getAllPlayers").Call()) }

// The player hosting the game.
//
// Returns: the host.
func Host() sm.Player { return atl.CallAs[sm.Player](atl.Cached("sm.player.getHostPlayer")) }

// [client] The player on this computer.
//
// Returns: the player.
func Local() sm.Player { return atl.CallAs[sm.Player](atl.Cached("sm.localPlayer.getPlayer")) }

// [server] Places a player's lift, carrying a creation.
//
// Parameters:
//   - p: the player whose lift it is.
//   - creation: the creation's bodies.
//   - position: where the lift goes.
//   - level: the lift's height.
//   - rotation: the lift's rotation step, from 0 to 3.
func PlaceLift(p sm.Player, creation []sm.Body, position sm.Vec3, level, rotation int) {
	atl.Cached("sm.player.placeLift").Invoke(p, atl.List(creation), position, level, rotation)
}

// [server] Removes a player's lift.
//
// Parameters:
//   - p: the player whose lift to remove.
func RemoveLift(p sm.Player) { atl.Cached("sm.player.removeLift").Invoke(p) }
