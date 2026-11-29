// Helpers for AI units (sm.ai).
// Copyright (c) 2026 The ATL Team.

package ai

import (
	"atl"
	"atl/sm"
)

// Whether a unit can walk to a position.
//
// Parameters:
//   - unit: the unit.
//   - position: where it wants to go.
//
// Returns: true if there is a path.
func IsReachable(unit sm.Unit, position sm.Vec3) bool {
	return atl.CallAs[bool](atl.Cached("sm.ai.isReachable"), unit, position)
}

// Whether a unit can move to a position in a straight line, with nothing in the way.
//
// Parameters:
//   - unit: the unit.
//   - position: where it wants to go.
//   - rng: the furthest distance to check, in meters.
//
// Returns: true if the straight path is clear.
func DirectPathAvailable(unit sm.Unit, position sm.Vec3, rng float64) bool {
	return atl.CallAs[bool](atl.Cached("sm.ai.directPathAvailable"), unit, position, rng)
}

// Works out where a character should aim to hit a target, taking obstacles into account.
//
// Parameters:
//   - character: the character that aims.
//   - target: what to hit: a character, shape, harvestable or position.
//   - rng: the attack's reach, in meters.
//   - width: the attack's width, in meters.
//   - attack: the attack type. Pass nil for the default.
//
// Returns: the position to aim at and true, or false if the target can't be hit.
func AimPosition(character sm.Character, target atl.Wrapper, rng, width float64, attack *int) (sm.Vec3, bool) {
	r := atl.Cached("sm.ai.getAimPosition").CallAll(character, target, rng, width, attack)
	if len(r) < 2 || !r[0].Truthy() {
		return sm.Vec3{}, false
	}
	return atl.As[sm.Vec3](r[1]), true
}

// Something in a unit's way that it could break through: where to attack, and what's there.
type Breach struct {
	Position sm.Vec3
	Object   sm.Target
}

// Finds something the unit could break through to get to a position, such as a wall of blocks.
//
// Parameters:
//   - unit: the unit.
//   - position: where it wants to go.
//   - rng: the furthest distance to check, in meters.
//   - attackLevel: how strong the unit's attacks are; tougher materials need a higher level.
//
// Returns: where to attack and what is there, and true; or false if nothing breakable is in the
// way.
func BreachablePosition(unit sm.Unit, position sm.Vec3, rng float64, attackLevel int) (Breach, bool) {
	r := atl.Cached("sm.ai.getBreachablePosition").CallAll(unit, position, rng, attackLevel)
	if len(r) == 0 || !r[0].Truthy() {
		return Breach{}, false
	}
	return Breach{sm.At[sm.Vec3](r, 1), sm.At[sm.Target](r, 2)}, true
}

// The nearest player character the unit can see.
//
// Parameters:
//   - unit: the unit.
//
// Returns: the character, or an empty one if no player is visible.
func ClosestVisiblePlayerCharacter(unit sm.Unit) sm.Character {
	return atl.CallAs[sm.Character](atl.Cached("sm.ai.getClosestVisiblePlayerCharacter"), unit)
}

// The nearest character of one type that the unit can see.
//
// Parameters:
//   - unit: the unit.
//   - characterType: the character type's uuid.
//
// Returns: the character, or an empty one if none is visible.
func ClosestVisibleCharacterType(unit sm.Unit, characterType sm.Uuid) sm.Character {
	return atl.CallAs[sm.Character](atl.Cached("sm.ai.getClosestVisibleCharacterType"), unit, characterType)
}

// The nearest visible character that isn't on the unit's team.
//
// Parameters:
//   - unit: the unit.
//   - teamColor: the unit's team color.
//
// Returns: the character, or an empty one if none is visible.
func ClosestVisibleTeamOpponent(unit sm.Unit, teamColor sm.Color) sm.Character {
	return atl.CallAs[sm.Character](atl.Cached("sm.ai.getClosestVisibleTeamOpponent"), unit, teamColor)
}

// The nearest crop the unit can see, for units that eat or destroy farms.
//
// Parameters:
//   - unit: the unit.
//
// Returns: the crop, or an empty one if none is visible.
func ClosestVisibleCrop(unit sm.Unit) sm.Harvestable {
	return atl.CallAs[sm.Harvestable](atl.Cached("sm.ai.getClosestVisibleCrop"), unit)
}

// The tree nearest to a position.
//
// Parameters:
//   - position: the position to search from.
//   - world: the world to search. Pass sm.World{} for the current world.
//
// Returns: the tree, or an empty one if there is none.
func ClosestTree(position sm.Vec3, world sm.World) sm.Harvestable {
	return atl.CallAs[sm.Harvestable](atl.Cached("sm.ai.getClosestTree"), position, world)
}

// A random point on a creation, for units that attack vehicles and buildings.
//
// Parameters:
//   - body: any body of the creation.
//
// Returns: the point, in world space.
func RandomCreationPosition(body sm.Body) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.ai.getRandomCreationPosition"), body)
}
