// Sounds (sm.audio).
// Copyright (c) 2026 The ATL Team.

package audio

import (
	"atl"
	"atl/sm"
)

// Plays a sound once.
//
// Parameters:
//   - sound: the sound's name.
//   - position: where it plays. Pass nil to play it everywhere, like a menu sound.
func Play(sound string, position *sm.Vec3) { atl.Cached("sm.audio.play").Invoke(sound, position) }

// [client] Reads one of the sound system's global parameters.
//
// Parameters:
//   - name: the parameter's name.
//
// Returns: its value.
func GlobalParameter(name string) float64 {
	return atl.CallAs[float64](atl.Cached("sm.audio.getGlobalParameter"), name)
}

// [client] Sets one of the sound system's global parameters, such as music intensity.
//
// Parameters:
//   - name: the parameter's name.
//   - value: its new value.
func SetGlobalParameter(name string, value float64) {
	atl.Cached("sm.audio.setGlobalParameter").Invoke(name, value)
}
