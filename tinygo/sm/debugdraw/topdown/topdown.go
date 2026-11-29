// The top-down (map) view of sm.debugDraw: drawn for one frame, or flashed for `seconds`.
// Copyright (c) 2026 The ATL Team.

package topdown

import (
	"atl"
	"atl/sm"
)

// Draws an arrow on the map for one frame.
//
// Parameters:
//   - from: where the arrow starts.
//   - to: where the arrow points.
//   - color: the arrow's color. Pass nil for the default color.
func Arrow(from, to sm.Vec3, color *sm.Color) {
	atl.Cached("sm.debugDraw.drawArrowTopDown").Invoke(from, to, color)
}

// Draws a rotated box on the map for one frame.
//
// Parameters:
//   - min: the box's minimum corner, relative to `position`.
//   - max: the box's maximum corner, relative to `position`.
//   - position: where the box is placed.
//   - rotation: how the box is rotated.
//   - color: the box's color. Pass nil for the default color.
func Box(min, max, position sm.Vec3, rotation sm.Quat, color *sm.Color) {
	atl.Cached("sm.debugDraw.drawBoxTopDown").Invoke(min, max, position, rotation, color)
}

// Draws a circle on the map for one frame.
//
// Parameters:
//   - center: the circle's center.
//   - radius: the circle's radius, in meters.
//   - color: the circle's color. Pass nil for the default color.
func Circle(center sm.Vec3, radius float64, color *sm.Color) {
	atl.Cached("sm.debugDraw.drawCircleTopDown").Invoke(center, radius, color)
}

// Draws a rectangle aligned to the map's axes for one frame.
//
// Parameters:
//   - min: the rectangle's minimum corner.
//   - max: the rectangle's maximum corner.
//   - color: the rectangle's color. Pass nil for the default color.
func Rect(min, max sm.Vec3, color *sm.Color) {
	atl.Cached("sm.debugDraw.drawRectTopDown").Invoke(min, max, color)
}

// Draws a sphere on the map for one frame, seen from above as a circle.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - color: the sphere's color. Pass nil for the default color.
func Sphere(center sm.Vec3, radius float64, color *sm.Color) {
	atl.Cached("sm.debugDraw.drawSphereTopDown").Invoke(center, radius, color)
}

// Draws an arrow on the map that disappears after a while.
//
// Parameters:
//   - from: where the arrow starts.
//   - to: where the arrow points.
//   - color: the arrow's color. Pass nil for the default color.
//   - seconds: how long the arrow stays.
func FlashArrow(from, to sm.Vec3, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashArrowTopDown").Invoke(from, to, color, seconds)
}

// Draws a rotated box on the map that disappears after a while.
//
// Parameters:
//   - min: the box's minimum corner, relative to `position`.
//   - max: the box's maximum corner, relative to `position`.
//   - position: where the box is placed.
//   - rotation: how the box is rotated.
//   - color: the box's color. Pass nil for the default color.
//   - seconds: how long the box stays.
func FlashBox(min, max, position sm.Vec3, rotation sm.Quat, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashBoxTopDown").Invoke(min, max, position, rotation, color, seconds)
}

// Draws a circle on the map that disappears after a while.
//
// Parameters:
//   - center: the circle's center.
//   - radius: the circle's radius, in meters.
//   - color: the circle's color. Pass nil for the default color.
//   - seconds: how long the circle stays.
func FlashCircle(center sm.Vec3, radius float64, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashCircleTopDown").Invoke(center, radius, color, seconds)
}

// Draws a rectangle aligned to the map's axes that disappears after a while.
//
// Parameters:
//   - min: the rectangle's minimum corner.
//   - max: the rectangle's maximum corner.
//   - color: the rectangle's color. Pass nil for the default color.
//   - seconds: how long the rectangle stays.
func FlashRect(min, max sm.Vec3, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashRectTopDown").Invoke(min, max, color, seconds)
}

// Draws a sphere on the map that disappears after a while.
//
// Parameters:
//   - center: the sphere's center.
//   - radius: the sphere's radius, in meters.
//   - color: the sphere's color. Pass nil for the default color.
//   - seconds: how long the sphere stays.
func FlashSphere(center sm.Vec3, radius float64, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashSphereTopDown").Invoke(center, radius, color, seconds)
}
