// The world's saved terrain data (sm.terrainData).
// Copyright (c) 2026 The ATL Team.

package terraindata

import "atl"

// Checks whether this world has terrain data yet.
//
// Call it in a terrain script's `Load`: false means the world is new and `Create` still has to
// generate the terrain, true means Load() can read back what Save() stored.
//
// Returns: true if Save() has been called for this world, false for a new world.
func Exists() bool { return atl.CallAs[bool](atl.Cached("sm.terrainData.exists")) }

// Reads the data that Save() stored for this world.
//
// Returns: the saved value, or nil if Exists() is false.
func Load() atl.Value { return atl.Cached("sm.terrainData.load").Call() }

// Stores terrain data for this world and sends it to every client.
//
// Call it on the server, usually at the end of `Create`. The data is kept with the world's save,
// so Exists() and Load() see it the next time the world starts.
//
// Parameters:
//   - data: any value Lua can hold: a number, string, table, Vec3, ...
func Save(data any) { atl.Cached("sm.terrainData.save").Invoke(data) }
