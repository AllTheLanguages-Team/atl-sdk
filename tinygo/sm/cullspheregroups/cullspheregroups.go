// Cull sphere groups (sm.cullSphereGroup; see sm.CullSphereGroup).
// Copyright (c) 2026 The ATL Team.

package cullspheregroups

import (
	"atl"
	"atl/sm"
)

// Creates an empty cull sphere group.
//
// Returns: the group.
func Create() sm.CullSphereGroup {
	return atl.CallAs[sm.CullSphereGroup](atl.Cached("sm.cullSphereGroup.newCullSphereGroup"))
}
