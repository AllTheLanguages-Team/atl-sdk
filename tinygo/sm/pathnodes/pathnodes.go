// Placed path nodes (sm.pathNode).
// Copyright (c) 2026 The ATL Team.

package pathnodes

import (
	"atl"
	"atl/sm"
)

// [server] Places a path node.
//
// Parameters:
//   - position: where to place it.
//   - radius: how close a unit must get to count as reaching it, in meters.
//   - temporary: true to drop the node when the world unloads instead of saving it.
//
// Returns: the new node.
func Create(position sm.Vec3, radius float64, temporary bool) sm.PathNode {
	return atl.CallAs[sm.PathNode](atl.Cached("sm.pathNode.createPathNode"), position, radius, temporary)
}
