// Challenge mode (sm.challenge). All [server] except IsMasterMechanicTrial.
// Copyright (c) 2026 The ATL Team.

package challenge

import (
	"atl"
	"atl/sm"
)

// [server] Starts the challenge in a world.
//
// Parameters:
//   - world: the world whose challenge to start.
func Start(world sm.World) { atl.Cached("sm.challenge.start").Invoke(world) }

// [server] Stops the challenge.
func Stop() { atl.Cached("sm.challenge.stop").Invoke() }

// [server] Whether the challenge has started.
//
// Returns: true once it's started.
func HasStarted() bool { return atl.CallAs[bool](atl.Cached("sm.challenge.hasStarted")) }

// [server] Records that a level was completed.
//
// Parameters:
//   - level: the level's uuid.
//   - time: how long it took, in seconds.
//   - save: data to keep for the level.
func LevelCompleted(level sm.Uuid, time float64, save atl.Value) {
	atl.Cached("sm.challenge.levelCompleted").Invoke(level, time, save)
}

// [server] A level's best completion time.
//
// Parameters:
//   - level: the level's uuid.
//
// Returns: the time, in seconds.
func CompletionTime(level sm.Uuid) float64 {
	return atl.CallAs[float64](atl.Cached("sm.challenge.getCompletionTime"), level)
}

// [server] The data kept for a level.
//
// Parameters:
//   - level: the level's uuid.
//
// Returns: the data, or nil.
func SaveData(level sm.Uuid) atl.Value { return atl.Cached("sm.challenge.getSaveData").Call(level) }

// [server] Turns a "$CONTENT_DATA/..." path into one the main game can open.
//
// Parameters:
//   - path: a path starting with "$CONTENT_DATA/".
//
// Returns: the resolved path.
func ResolveContentPath(path string) string {
	return atl.CallAs[string](atl.Cached("sm.challenge.resolveContentPath"), path)
}

// [server] Takes a screenshot for the level.
//
// Parameters:
//   - width: the picture's width, in pixels.
//   - height: the picture's height, in pixels.
//   - rotation: the camera's rotation step.
func TakePicture(width, height, rotation int) {
	atl.Cached("sm.challenge.takePicture").Invoke(width, height, rotation)
}

// [server] Takes the screenshots shown in the challenge menu.
func TakePicturesForMenu() { atl.Cached("sm.challenge.takePicturesForMenu").Invoke() }

// [client] Whether this is a Master Mechanic trial.
//
// Returns: true in a trial.
func IsMasterMechanicTrial() bool {
	return atl.CallAs[bool](atl.Cached("sm.challenge.isMasterMechanicTrial"))
}
