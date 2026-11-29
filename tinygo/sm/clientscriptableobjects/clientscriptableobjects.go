// Client-only scriptable objects (sm.clientScriptableObject).
// Copyright (c) 2026 The ATL Team.

package clientscriptableobjects

import (
	"atl"
	"atl/sm"
)

// [client] Creates a scriptable object only this client has.
//
// Parameters:
//   - uuid: the scriptable object's uuid.
//   - params: values passed to its script. Pass nil for none.
//   - world: the world. Pass sm.World{} for the current world.
//
// Returns: the object.
func Create(uuid sm.Uuid, params atl.Value, world sm.World) sm.ClientScriptableObject {
	return atl.CallAs[sm.ClientScriptableObject](atl.Cached("sm.clientScriptableObject.createScriptableObject"),
		uuid, params, world)
}
