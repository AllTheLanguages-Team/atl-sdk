// Melee attacks (sm.melee).
// Copyright (c) 2026 The ATL Team.

package melee

import (
	"atl"
	"atl/sm"
	"atl/sm/physics"
)

// Performs a melee attack that hits along a line in front of the attacker.
//
// Parameters:
//   - melee: the melee type's uuid, from the game's melee definitions.
//   - damage: how much damage it deals.
//   - origin: where the attack starts, such as the attacker's eyes.
//   - directionRange: the attack's direction, scaled to its reach in meters.
//   - source: the attacker: a Player, Unit, Character or other object. It isn't hit by its own attack.
//   - delay: ticks to wait before the attack lands. Pass nil to hit now.
//   - power: how hard it pushes what it hits. Pass nil for the default.
//   - ignore: characters the attack passes through, such as the attacker itself.
func Attack(melee sm.Uuid, damage int, origin, directionRange sm.Vec3, source atl.Wrapper, delay *int,
	power *float64, ignore []sm.Character) {
	var ignoreArg any
	if len(ignore) > 0 {
		ignoreArg = atl.List(ignore)
	}
	atl.Cached("sm.melee.meleeAttack").Invoke(melee, damage, origin, directionRange, source, delay, power, ignoreArg)
}

// Checks what a unit's melee attack would hit, without attacking.
//
// Parameters:
//   - melee: the melee type's uuid.
//   - origin: where the attack would start.
//   - directionRange: the attack's direction, scaled to its reach in meters.
//   - source: the unit that would attack.
//
// Returns: everything the attack would hit.
func AttackHits(melee sm.Uuid, origin, directionRange sm.Vec3, source sm.Unit) []physics.RaycastHit {
	results := atl.Cached("sm.melee.getMeleeAttackHits").Call(melee, origin, directionRange, source)
	if !results.Is(atl.TypeTable) {
		return nil
	}
	var out []physics.RaycastHit
	for i, n := 1, results.Len(); i <= n; i++ {
		if hit, ok := physics.ToHit([]atl.Value{atl.ValueOf(true), results.Index(i)}); ok {
			out = append(out, hit)
		}
	}
	return out
}
