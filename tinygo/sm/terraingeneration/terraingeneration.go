// Data a terrain script keeps between runs and shares with game scripts (sm.terrainGeneration).
// Copyright (c) 2026 The ATL Team.

package terraingeneration

import "atl"

// Reads a value from game storage.
//
// Parameters:
//   - key: the key the value was stored under.
//
// Returns: the stored value, or nil if nothing was stored under `key`.
func LoadGameStorage(key any) atl.Value {
	return atl.Cached("sm.terrainGeneration.loadGameStorage").Call(key)
}

// Stores a value in game storage and saves it, so later sessions can read it too. Clients don't
// get a copy; use SaveAndSyncGameStorage() for that.
//
// Parameters:
//   - key: the key to store the value under.
//   - data: the value to store.
func SaveGameStorage(key, data any) {
	atl.Cached("sm.terrainGeneration.saveGameStorage").Invoke(key, data)
}

// Stores a value in game storage, saves it, and sends it to every client.
//
// Parameters:
//   - key: the key to store the value under.
//   - data: the value to store.
func SaveAndSyncGameStorage(key, data any) {
	atl.Cached("sm.terrainGeneration.saveAndSyncGameStorage").Invoke(key, data)
}

// Stores a value in game storage for this session only, without saving it or sending it to
// clients.
//
// Parameters:
//   - key: the key to store the value under.
//   - data: the value to store.
func SetGameStorageNoSave(key, data any) {
	atl.Cached("sm.terrainGeneration.setGameStorageNoSave").Invoke(key, data)
}

// Stores a value in game storage for this session only and sends it to every client. It isn't
// saved.
//
// Parameters:
//   - key: the key to store the value under.
//   - data: the value to store.
func SetAndSyncGameStorageNoSave(key, data any) {
	atl.Cached("sm.terrainGeneration.setAndSyncGameStorageNoSave").Invoke(key, data)
}

// Reads a value stored with SetTempData().
//
// Parameters:
//   - key: the key the value was stored under.
//
// Returns: the stored value, or nil if nothing was stored under `key`.
func TempData(key any) atl.Value { return atl.Cached("sm.terrainGeneration.getTempData").Call(key) }

// Stores a temporary value that lasts until the game closes. It isn't saved or sent to clients.
//
// Parameters:
//   - key: the key to store the value under.
//   - data: the value to store.
func SetTempData(key, data any) { atl.Cached("sm.terrainGeneration.setTempData").Invoke(key, data) }
