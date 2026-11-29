// [client] Visual-only physics debris (sm.debris).
// Copyright (c) 2026 The ATL Team.

package debris

import (
	"atl"
	"atl/sm"
)

// Optional settings for a piece of debris. Leave a field nil to use the game's default.
// - `Velocity`, `AngularVelocity`: how it moves and spins at the start.
// - `Color`: its paint color.
// - `TimeToLive`: seconds before it disappears.
// - `Gravity`, `Friction`, `LinearDamping`, `AngularDamping`: how it moves.
// - `Time`: how far into its life it starts.
type Options struct {
	Velocity, AngularVelocity                                          *sm.Vec3
	Color                                                              *sm.Color
	TimeToLive, Gravity, Friction, LinearDamping, AngularDamping, Time *float64
}

// Drops a piece of debris shaped like a shape.
//
// Parameters:
//   - uuid: the uuid of the shape it looks like.
//   - position: where it appears.
//   - rotation: how it's rotated.
//   - o: optional motion, color and lifetime settings.
func Create(uuid sm.Uuid, position sm.Vec3, rotation sm.Quat, o Options) {
	atl.Cached("sm.debris.createDebris").Invoke(uuid, position, rotation, o.Velocity, o.AngularVelocity, o.Color,
		o.TimeToLive, o.Gravity, o.Friction, o.LinearDamping, o.AngularDamping, o.Time)
}

// Settings for a black hole: how far and how strongly it pulls (`Radius`, `Force`), an optional
// second point that makes it a line (`Position2`), how much pulled debris wanders, the radius at
// which debris disappears, how long the hole lasts, and a channel to limit which debris it
// affects.
type BlackHole struct {
	Radius, Force *float64

	// Makes it a line segment from the position to here.
	Position2 *sm.Vec3

	WanderForce, DissolveRadius, TimeToLive *float64
	Channel                                 *int
}

// Pulls nearby debris toward a point, or toward a line if `Position2` is set.
//
// Parameters:
//   - position: where the black hole is.
//   - b: its settings. Pass BlackHole{} for the defaults.
func CreateBlackHole(position sm.Vec3, b BlackHole) {
	atl.Cached("sm.debris.createBlackHole").Invoke(position, b.Radius, b.Force, b.Position2, b.WanderForce,
		b.DissolveRadius, b.TimeToLive, b.Channel)
}
