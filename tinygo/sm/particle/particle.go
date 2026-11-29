// Particles (sm.particle).
// Copyright (c) 2026 The ATL Team.

package particle

import (
	"atl"
	"atl/sm"
)

// [client] Spawns a particle effect.
//
// Parameters:
//   - name: the particle effect's name.
//   - position: where it appears.
//   - rotation: how it's rotated.
//   - color: its color. Pass nil for the effect's own color.
func Create(name string, position sm.Vec3, rotation sm.Quat, color *sm.Color) {
	atl.Cached("sm.particle.createParticle").Invoke(name, position, rotation, color)
}
