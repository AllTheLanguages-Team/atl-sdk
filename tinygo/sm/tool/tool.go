// Tool helpers (sm.tool): lift placement, paint palette, forced tools.
// Copyright (c) 2026 The ATL Team.

package tool

import (
	"atl"
	"atl/sm"
)

// Whether a tool with a uuid exists.
//
// Parameters:
//   - uuid: the tool's uuid.
//
// Returns: true if it exists.
func Exists(uuid sm.Uuid) bool { return atl.CallAs[bool](atl.Cached("sm.tool.uuidExists"), uuid) }

// The highest level a lift can be raised to.
//
// Returns: the level.
func LiftMaxLevel() int { return atl.CallAs[int](atl.Cached("sm.tool.getLiftMaxLevel")) }

// The result of CheckLiftCollision(): whether the lift would hit something, and the level it would
// sit at.
type LiftCheck struct {
	Collides bool
	Level    int
}

// Checks whether a lift carrying a creation would hit something at a place.
//
// Parameters:
//   - creation: the creation's bodies.
//   - position: where the lift would be.
//   - rotation: the lift's rotation step.
//
// Returns: whether it collides, and the level it would sit at.
func CheckLiftCollision(creation []sm.Body, position sm.Vec3, rotation int) LiftCheck {
	r := atl.Cached("sm.tool.checkLiftCollision").CallAll(atl.List(creation), position, rotation)
	return LiftCheck{sm.At[bool](r, 0), sm.At[int](r, 1)}
}

// Checks whether a lift carrying a creation would hit something at one level.
//
// Parameters:
//   - creation: the creation's bodies.
//   - position: where the lift would be.
//   - rotation: the lift's rotation step.
//   - level: the lift's level.
//   - timeStamp: the time of the check, for caching.
//
// Returns: true if it collides.
func CheckLiftCollisionAtLevel(creation []sm.Body, position sm.Vec3, rotation, level, timeStamp int) bool {
	return atl.CallAs[bool](atl.Cached("sm.tool.checkLiftCollisionAtLevel"), atl.List(creation), position, rotation,
		level, timeStamp)
}

// Finds the paint tool's palette column whose color is closest to a color.
//
// Parameters:
//   - uintRgba: the color, as Color.UintRgba() gives it.
//
// Returns: the column's index.
func PaintPaletteColumn(uintRgba uint32) int {
	return atl.CallAs[int](atl.Cached("sm.tool.findPaintToolPaletteColumnIndex"), uintRgba)
}

// [client] Makes the local player hold a tool until Unforce() is called.
//
// Parameters:
//   - t: the tool to hold.
func Force(t sm.Tool) { atl.Cached("sm.tool.forceTool").Invoke(t) }

// [client] Releases the tool Force() made the player hold.
func Unforce() { atl.Cached("sm.tool.forceTool").Invoke(nil) }

// [client] Loads models ahead of time so they appear without a delay when first used.
//
// Parameters:
//   - rends: the renderable paths.
func PreloadRenderables(rends []string) {
	atl.Cached("sm.tool.preloadRenderables").Invoke(atl.List(rends))
}
