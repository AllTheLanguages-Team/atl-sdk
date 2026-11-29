// Scriptable objects (sm.scriptableObject).
// Copyright (c) 2026 The ATL Team.

package scriptableobjects

import (
	"atl"
	"atl/sm"
)

// [server] Creates a scriptable object.
//
// Parameters:
//   - uuid: the scriptable object's uuid.
//   - params: values passed to its script. Pass nil for none.
//
// Returns: the new object.
func Create(uuid sm.Uuid, params atl.Value) sm.ScriptableObject {
	return atl.CallAs[sm.ScriptableObject](atl.Cached("sm.scriptableObject.createScriptableObject"), uuid, params)
}
