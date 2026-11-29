// Characters (sm.character).
// Copyright (c) 2026 The ATL Team.

package characters

import (
	"atl"
	"atl/sm"
)

// [server] Creates a character for a player. Give it to them with Player.SetCharacter().
//
// Parameters:
//   - player: the player the character is for.
//   - world: the world to create it in.
//   - position: where its feet go.
//   - yaw: which way it faces, in radians.
//   - pitch: how far it looks up or down, in radians.
//
// Returns: the new character.
func Create(player sm.Player, world sm.World, position sm.Vec3, yaw, pitch float64) sm.Character {
	return atl.CallAs[sm.Character](atl.Cached("sm.character.createCharacter"), player, world, position, yaw, pitch)
}
