// Effects (sm.effect).
// Copyright (c) 2026 The ATL Team.

package effect

import (
	"atl"
	"atl/sm"
)

// Options for effect.Play(): the effect's velocity, rotation, scale and parameters.
type PlayOptions struct {
	Velocity   *sm.Vec3
	Rotation   *sm.Quat
	Scale      *sm.Vec3
	Parameters atl.Value
}

// Plays an effect once at a place.
//
// Parameters:
//   - name: the effect's name.
//   - position: where it plays.
//   - o: its velocity, rotation, scale and parameters.
func Play(name string, position sm.Vec3, o PlayOptions) {
	atl.Cached("sm.effect.playEffect").Invoke(name, position, o.Velocity, o.Rotation, o.Scale, o.Parameters)
}

// Creates an effect you control: start it, move it and stop it yourself.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: the effect, not yet playing.
func Create(name string) sm.Effect {
	return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffect"), name)
}

// Creates an effect that follows an object.
//
// Parameters:
//   - name: the effect's name.
//   - host: the Shape, Interactable, Character or Harvestable to follow.
//   - bone: a bone of the host to follow. Pass "" for the host itself.
//
// Returns: the effect, not yet playing.
func CreateOn(name string, host atl.Wrapper, bone string) sm.Effect {
	if bone == "" {
		return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffect"), name, host)
	}
	return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffect"), name, host, bone)
}

// [client] Creates an effect drawn on the screen instead of in the world.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: the effect.
func Create2D(name string) sm.Effect {
	return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffect2D"), name)
}

// [client] Creates an effect drawn in the first person view.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: the effect.
func CreateFirstPerson(name string) sm.Effect {
	return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffectFirstPerson"), name)
}

// [client] Creates an effect drawn in the sky.
//
// Parameters:
//   - name: the effect's name.
//
// Returns: the effect.
func CreateSky(name string) sm.Effect {
	return atl.CallAs[sm.Effect](atl.Cached("sm.effect.createEffectSky"), name)
}

// [client] How far an effect reaches with some parameters.
//
// Parameters:
//   - name: the effect's name.
//   - parameters: the parameters. Pass nil for the defaults.
//
// Returns: the radius, in meters.
func EstimateSize(name string, parameters atl.Value) float64 {
	if parameters.IsNil() {
		parameters = atl.Table()
	}
	return atl.CallAs[float64](atl.Cached("sm.effect.estimateSize"), name, parameters)
}

// Options for effect.PlayHosted(): which bone to follow, the effect's parameters, an axis to
// ignore, a start time, an offset and a scale.
type HostedOptions struct {
	Bone           string
	Parameters     atl.Value
	Axis           *int
	StartTime      *float64
	OffsetPosition *sm.Vec3
	OffsetRotation *sm.Quat
	Scale          *sm.Vec3
}

// [client] Plays an effect once that follows an object while it plays.
//
// Parameters:
//   - name: the effect's name.
//   - host: the Shape, Interactable, Character or Harvestable to follow.
//   - o: which bone to follow, parameters, offset and scale.
func PlayHosted(name string, host atl.Wrapper, o HostedOptions) {
	var bone *string
	if o.Bone != "" {
		bone = &o.Bone
	}
	atl.Cached("sm.effect.playHostedEffect").Invoke(name, host, bone, o.Parameters, o.Axis, o.StartTime,
		o.OffsetPosition, o.OffsetRotation, o.Scale)
}
