// [server] Portals between worlds (sm.portal; see sm.Portal).
// Copyright (c) 2026 The ATL Team.

package portals

import (
	"atl"
	"atl/sm"
)

// [server] Creates a portal.
//
// Parameters:
//   - dimensions: the portal's size along x, y and z, in meters.
//
// Returns: the portal.
func Create(dimensions sm.Vec3) sm.Portal {
	return atl.CallAs[sm.Portal](atl.Cached("sm.portal.createPortal"), dimensions)
}

// [server] Destroys a portal.
//
// Parameters:
//   - p: the portal to destroy.
func Destroy(p sm.Portal) { atl.Cached("sm.portal.destroy").Invoke(p) }

// [server] Leaves a portal waiting under a name, for a world created later to pick up with
// PopWorldHook().
//
// Parameters:
//   - world: the world the portal leads from.
//   - name: the name to leave it under.
//   - portal: the portal to leave waiting.
func AddWorldHook(world sm.World, name string, portal sm.Portal) {
	atl.Cached("sm.portal.addWorldPortalHook").Invoke(world, name, portal)
}

// [server] Picks up a portal that AddWorldHook() left under a name.
//
// Parameters:
//   - name: the name it was left under.
//   - world: the world picking it up. Pass sm.World{} for the current world.
//
// Returns: the portal, or an empty one if none was left under that name.
func PopWorldHook(name string, world sm.World) sm.Portal {
	return atl.CallAs[sm.Portal](atl.Cached("sm.portal.popWorldPortalHook"), name, world)
}

// [server] Moves everything in one portal's area to another portal.
//
// Parameters:
//   - from: the portal to move from.
//   - to: the portal to move to.
//   - filter: which kinds of object to move, as a mask. Pass nil for everything.
//
// Returns: true if the transfer happened.
func TransferBToB(from, to sm.Portal, filter *int) bool {
	return atl.CallAs[bool](atl.Cached("sm.portal.transferBToB"), from, to, filter)
}

// A portal to use and the position to walk to in order to reach it.
type BestPortal struct {
	Position sm.Vec3
	Portal   sm.Portal
}

// Finds the portal with the shortest way from a position to another world.
//
// Parameters:
//   - playerWorldID: the id of the world the player is in.
//   - targetWorldID: the id of the world to get to.
//   - from: where the player is.
//
// Returns: the portal and where to walk, and true; or false if no portal leads there.
func FindBestToWorld(playerWorldID, targetWorldID int, from sm.Vec3) (BestPortal, bool) {
	r := atl.Cached("sm.portal.findBestPortalToWorld").CallAll(playerWorldID, targetWorldID, from)
	if len(r) == 0 || r[0].IsNil() {
		return BestPortal{}, false
	}
	return BestPortal{atl.As[sm.Vec3](r[0]), sm.At[sm.Portal](r, 1)}, true
}
