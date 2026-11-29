// The game camera (sm.camera). Reading works anywhere; setters require a scripted state.
// Copyright (c) 2026 The ATL Team.

package camera

import (
	"atl"
	"atl/sm"
)

// Camera modes (sm.camera.state).
type State int

const (
	Default          State = 1
	CutsceneFP       State = 2
	CutsceneTP       State = 3
	ForcedTP         State = 4
	GyroSeatFP       State = 5
	GyroSeatTP       State = 6
	ScriptedTP       State = 7
	SeatLockedCamera State = 8
)

// Where the camera is.
//
// Returns: the position, in world space.
func Position() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.camera.getPosition")) }

// How the camera is rotated.
//
// Returns: the rotation.
func Rotation() sm.Quat { return atl.CallAs[sm.Quat](atl.Cached("sm.camera.getRotation")) }

// The direction the camera looks.
//
// Returns: a unit vector.
func Direction() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.camera.getDirection")) }

// The direction to the camera's right.
//
// Returns: a unit vector.
func Right() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.camera.getRight")) }

// The direction straight up from the camera's view.
//
// Returns: a unit vector.
func Up() sm.Vec3 { return atl.CallAs[sm.Vec3](atl.Cached("sm.camera.getUp")) }

// The camera's current field of view.
//
// Returns: the field of view, in degrees.
func Fov() float64 { return atl.CallAs[float64](atl.Cached("sm.camera.getFov")) }

// The field of view from the player's settings.
//
// Returns: the field of view, in degrees.
func DefaultFov() float64 { return atl.CallAs[float64](atl.Cached("sm.camera.getDefaultFov")) }

// Where the camera would be if no script controlled it.
//
// Returns: the position, in world space.
func DefaultPosition() sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.camera.getDefaultPosition"))
}

// How the camera would be rotated if no script controlled it.
//
// Returns: the rotation.
func DefaultRotation() sm.Quat {
	return atl.CallAs[sm.Quat](atl.Cached("sm.camera.getDefaultRotation"))
}

// The camera's current mode.
//
// Returns: the mode as a number; compare it with the State values.
func CurrentState() int { return atl.CallAs[int](atl.Cached("sm.camera.getCameraState")) }

// Switches the camera's mode. Switch to a scripted state such as State.CutsceneTP to place the
// camera yourself, and back to State.Default to give control back to the player.
//
// Parameters:
//   - s: the mode to switch to.
func SetState(s State) { atl.Cached("sm.camera.setCameraState").Invoke(int(s)) }

// Switches the camera's mode by the game's name for it, for modes not in State.
//
// Parameters:
//   - name: a key of sm.camera.state, such as "forcedFP".
func SetStateByName(name string) {
	atl.Cached("sm.camera.setCameraState").Invoke(atl.Cached("sm.camera.state").Field(name))
}

// Moves the camera. Only works in a scripted state.
//
// Parameters:
//   - p: the new position, in world space.
func SetPosition(p sm.Vec3) { atl.Cached("sm.camera.setPosition").Invoke(p) }

// Rotates the camera. Only works in a scripted state.
//
// Parameters:
//   - q: the new rotation.
func SetRotation(q sm.Quat) { atl.Cached("sm.camera.setRotation").Invoke(q) }

// Points the camera in a direction. Only works in a scripted state.
//
// Parameters:
//   - d: the direction to look.
func SetDirection(d sm.Vec3) { atl.Cached("sm.camera.setDirection").Invoke(d) }

// Sets the field of view. Only works in a scripted state.
//
// Parameters:
//   - fov: the field of view, in degrees.
func SetFov(fov float64) { atl.Cached("sm.camera.setFov").Invoke(fov) }

// Shakes the camera, for example for an explosion.
//
// Parameters:
//   - strength: how strongly it shakes; 0 stops it.
func Shake(strength float64) { atl.Cached("sm.camera.setShake").Invoke(strength) }

// Sets how far behind the character the third person camera sits.
//
// Parameters:
//   - step: the zoom step on foot.
//   - seatedStep: the zoom step while seated.
func SetPullback(step, seatedStep int) {
	atl.Cached("sm.camera.setCameraPullback").Invoke(step, seatedStep)
}

// How far the third person camera is zoomed out, in steps: on foot (`Step`) and seated
// (`SeatedStep`).
type Pullback struct {
	Step, SeatedStep int
}

// Reads how far the third person camera is zoomed out.
//
// Returns: the zoom steps on foot and seated.
func ReadPullback() Pullback {
	r := atl.Cached("sm.camera.getCameraPullback").CallAll()
	return Pullback{sm.At[int](r, 0), sm.At[int](r, 1)}
}

// Sets how far behind the seat the camera sits in State.SeatLockedCamera.
//
// Parameters:
//   - distance: the distance, in meters.
func SetSeatLockedPullback(distance float64) {
	atl.Cached("sm.camera.setSeatLockedCameraPullback").Invoke(distance)
}

// Raises or lowers the camera in State.SeatLockedCamera.
//
// Parameters:
//   - offset: the height offset, in meters.
func SetSeatLockedUpOffset(offset float64) {
	atl.Cached("sm.camera.setSeatLockedCameraUpOffset").Invoke(offset)
}

// Sets which way the camera looks in State.SeatLockedCamera, relative to the seat.
//
// Parameters:
//   - d: the direction, in the seat's local space.
func SetSeatLockedLocalDirection(d sm.Vec3) {
	atl.Cached("sm.camera.setSeatLockedLocalDirection").Invoke(d)
}

// Sets which way is up for the camera in State.SeatLockedCamera, relative to the seat.
//
// Parameters:
//   - up: the up direction, in the seat's local space.
func SetSeatLockedLocalUp(up sm.Vec3) { atl.Cached("sm.camera.setSeatLockedLocalUp").Invoke(up) }

// Sets which way the character faces after getting out of a seat.
//
// Parameters:
//   - worldDirection: the direction to face. Pass nil for the game's default.
func SetUnseatDirection(worldDirection *sm.Vec3) {
	atl.Cached("sm.camera.setUnseatDirection").Invoke(worldDirection)
}

// Checks how far the camera could move in a direction before hitting something, to keep it from
// clipping through walls.
//
// Parameters:
//   - radius: the radius of the sphere moved along the path, in meters.
//   - start: where the movement starts.
//   - direction: the direction and full length of the movement.
//
// Returns: how far it gets before a hit, as a fraction of `direction` from 0 to 1.
func SphereCast(radius float64, start, direction sm.Vec3) float64 {
	return atl.CallAs[float64](atl.Cached("sm.camera.cameraSphereCast"), radius, start, direction)
}
