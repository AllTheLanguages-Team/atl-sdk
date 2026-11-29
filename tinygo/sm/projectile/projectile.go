// Firing projectiles (sm.projectile). Damage is dealt by the game when a projectile hits.
// Copyright (c) 2026 The ATL Team.

package projectile

import (
	"atl"
	"atl/sm"
)

// Optional settings for a fired projectile. Leave a field nil to use the game's default.
//
//   - `FakePosThird`, `FakePosFirst`: where the projectile appears to start in third and first
//     person, such as a gun's muzzle, while it really starts at `Position`.
//   - `Delay`: ticks to wait before firing.
//   - `Acceleration`: extra acceleration along the flight direction.
//   - `Lifetime`: ticks before the projectile disappears if it hits nothing.
type Options struct {
	FakePosThird *sm.Vec3
	FakePosFirst *sm.Vec3
	Delay        *int
	Acceleration *float64
	Lifetime     *int
}

// Fires a projectile on behalf of a player, unit or other object, which counts as the shooter.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the shooter: a Player, Unit, Character or other object.
//   - o: optional settings such as delay and lifetime.
func Attack(projectile sm.Uuid, damage int, position, velocity sm.Vec3, source atl.Wrapper, o Options) {
	atl.Cached("sm.projectile.projectileAttack").Invoke(projectile, damage, position, velocity, source,
		o.FakePosThird, o.FakePosFirst, o.Delay, o.Acceleration, o.Lifetime)
}

// [server] Fires a projectile that carries extra data to whatever it hits; the target's
// `ServerOnProjectile` receives it as ProjectileHit.CustomData.
//
// Parameters:
//   - customData: any value to send along with the hit.
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the shooter: a Player, Unit, Character or other object.
//   - o: optional settings such as delay and lifetime.
func CustomAttack(customData atl.Value, projectile sm.Uuid, damage int, position, velocity sm.Vec3,
	source atl.Wrapper, o Options) {
	atl.Cached("sm.projectile.customProjectileAttack").Invoke(customData, projectile, damage, position, velocity,
		source, o.FakePosThird, o.FakePosFirst, o.Delay, o.Acceleration, o.Lifetime)
}

// Fires a projectile from a shape, such as a turret part, which counts as the shooter.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the shape firing it.
//   - o: optional settings; the fake start positions are ignored for shapes.
func ShapeAttack(projectile sm.Uuid, damage int, position, velocity sm.Vec3, source sm.Shape, o Options) {
	atl.Cached("sm.projectile.shapeProjectileAttack").Invoke(projectile, damage, position, velocity, source,
		o.Delay, o.Acceleration, o.Lifetime)
}

// [server] Fires a projectile from a shape that carries extra data to whatever it hits.
//
// Parameters:
//   - customData: any value to send along with the hit.
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the shape firing it.
//   - o: optional settings; the fake start positions are ignored for shapes.
func ShapeCustomAttack(customData atl.Value, projectile sm.Uuid, damage int, position, velocity sm.Vec3,
	source sm.Shape, o Options) {
	atl.Cached("sm.projectile.shapeCustomProjectileAttack").Invoke(customData, projectile, damage, position,
		velocity, source, o.Delay, o.Acceleration, o.Lifetime)
}

// Fires a projectile from a harvestable, which counts as the shooter.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the harvestable firing it.
//   - o: optional settings; the fake start positions are ignored for harvestables.
func HarvestableAttack(projectile sm.Uuid, damage int, position, velocity sm.Vec3, source sm.Harvestable,
	o Options) {
	atl.Cached("sm.projectile.harvestableProjectileAttack").Invoke(projectile, damage, position, velocity, source,
		o.Delay, o.Acceleration, o.Lifetime)
}

// [server] Fires a projectile from a harvestable that carries extra data to whatever it hits.
//
// Parameters:
//   - customData: any value to send along with the hit.
//   - projectile: the projectile type's uuid.
//   - damage: how much damage it deals on hit.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - source: the harvestable firing it.
//   - o: optional settings; the fake start positions are ignored for harvestables.
func HarvestableCustomAttack(customData atl.Value, projectile sm.Uuid, damage int, position, velocity sm.Vec3,
	source sm.Harvestable, o Options) {
	atl.Cached("sm.projectile.harvestableCustomProjectileAttack").Invoke(customData, projectile, damage, position,
		velocity, source, o.Delay, o.Acceleration, o.Lifetime)
}

// [client] Fires a projectile as the local player, for example from a held tool.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//   - position: where it starts, in world space.
//   - velocity: its starting direction and speed, in meters per second.
//   - o: optional settings; only the fake start positions and delay are used.
func PlayerFire(projectile sm.Uuid, position, velocity sm.Vec3, o Options) {
	atl.Cached("sm.projectile.playerFire").Invoke(projectile, position, velocity, o.FakePosThird, o.FakePosFirst,
		o.Delay)
}

// [server] Fires one or more projectiles from a shape at once, like a shotgun spread.
//
// Parameters:
//   - shape: the shape firing them.
//   - projectile: the projectile type's uuid.
//   - position: where they start, relative to the shape.
//   - velocity: their starting direction and speed, relative to the shape.
//   - delay: ticks to wait before firing. Pass nil to fire now.
//   - amount: how many to fire. Pass nil for one.
func ShapeFire(shape sm.Shape, projectile sm.Uuid, position, velocity sm.Vec3, delay, amount *int) {
	atl.Cached("sm.projectile.shapeFire").Invoke(shape, projectile, position, velocity, delay, amount)
}

// Removes every projectile in flight that a shooter fired.
//
// Parameters:
//   - source: the shooter whose projectiles to remove.
//   - delay: ticks to wait before removing them. Pass nil to remove them now.
func RemoveWithSource(source atl.Wrapper, delay *int) {
	atl.Cached("sm.projectile.removeProjectilesWithSource").Invoke(source, delay)
}

// Removes every projectile in flight that a character fired in one world.
//
// Parameters:
//   - source: the character whose projectiles to remove.
//   - delay: ticks to wait before removing them.
//   - world: the world to remove them from.
func RemoveWithSourceIn(source sm.Character, delay *int, world sm.World) {
	atl.Cached("sm.projectile.removeProjectilesWithSource").Invoke(source, delay, world)
}

// The mass of a projectile type, which decides how hard it pushes what it hits.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//
// Returns: the mass, in kilograms.
func Mass(projectile sm.Uuid) float64 {
	return atl.CallAs[float64](atl.Cached("sm.projectile.getProjectileMass"), projectile)
}

// The size of a projectile type.
//
// Parameters:
//   - projectile: the projectile type's uuid.
//
// Returns: the radius, in meters.
func Radius(projectile sm.Uuid) float64 {
	return atl.CallAs[float64](atl.Cached("sm.projectile.getProjectileRadius"), projectile)
}

// The two launch velocities that hit a target at the same speed: a flat, direct shot (`Low`) and a
// high, lobbed one (`High`).
type Arc struct {
	Low, High sm.Vec3
}

// Works out how to aim a projectile so gravity carries it onto a target.
//
// Parameters:
//   - from: where the projectile starts.
//   - target: where it should land.
//   - velocity: the projectile's launch speed, in meters per second.
//   - gravity: the downward acceleration, in meters per second squared.
//
// Returns: the low and high launch velocities, and true; or false if the target is out of reach at
// this speed.
func SolveBallisticArc(from, target sm.Vec3, velocity, gravity float64) (Arc, bool) {
	r := atl.Cached("sm.projectile.solveBallisticArc").CallAll(from, target, velocity, gravity)
	if len(r) == 0 || r[0].IsNil() {
		return Arc{}, false
	}
	low := atl.As[sm.Vec3](r[0])
	if len(r) > 1 {
		return Arc{low, atl.As[sm.Vec3](r[1])}, true
	}
	return Arc{low, low}, true
}
