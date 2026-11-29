// [server] The creation shown in the main menu (sm.menuCreation).
// Copyright (c) 2026 The ATL Team.

package menucreation

import "atl"

// [server] Loads the saved menu creation.
//
// Returns: the creation's data.
func Load() atl.Value { return atl.Cached("sm.menuCreation.load").Call() }

// [server] Saves blueprints as the menu creation.
//
// Parameters:
//   - blueprints: the blueprints, as JSON text.
func Save(blueprints []string) { atl.Cached("sm.menuCreation.save").Invoke(atl.List(blueprints)) }
