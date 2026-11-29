// Game-wide save data (sm.storage).
// Copyright (c) 2026 The ATL Team.

package storage

import "atl"

// Saves a value under a key.
//
// Parameters:
//   - key: the name to save it under. Keys belong to this mod, so they can't clash with other mods.
//   - value: the value to save: any Lua value, such as a table, number or string.
func Save(key string, value any) { atl.Cached("sm.storage.save").Invoke(key, value) }

// Reads a value saved under a key.
//
// Parameters:
//   - key: the name it was saved under.
//
// Returns: the value, or nil if none is saved.
func Load(key string) atl.Value { return atl.Cached("sm.storage.load").Call(key) }

// Saves a value under a key and sends it to every client.
//
// Parameters:
//   - key: the name to save it under. Keys belong to this mod, so they can't clash with other mods.
//   - value: the value to save: any Lua value, such as a table, number or string.
func SaveAndSync(key string, value any) { atl.Cached("sm.storage.saveAndSync").Invoke(key, value) }

// The terrain data a world's terrain script saved (terraindata.Save()).
//
// Parameters:
//   - worldID: the world's id.
//
// Returns: the data, or nil.
func LoadTerrainData(worldID int) atl.Value {
	return atl.Cached("sm.storage.loadTerrainData").Call(worldID)
}
