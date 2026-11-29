// sm.debugDraw: draws shapes in the world for debugging (dev mode only).
// Copyright (c) 2026 The ATL Team.

package debugdraw

import (
	"atl"
	"atl/sm"
)

// Draws an arrow that stays until it's removed.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - from: where the arrow starts, in world space.
//   - to: where the arrow points, in world space.
//   - color: the arrow's color. Pass nil for the default color.
func Arrow(name string, from, to sm.Vec3, color *sm.Color) {
	atl.Cached("sm.debugDraw.addArrow").Invoke(name, from, to, color)
}

// Draws a sphere that stays until it's removed.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - center: the sphere's center, in world space.
//   - radius: the sphere's radius, in meters.
//   - color: the sphere's color. Pass nil for the default color.
func Sphere(name string, center sm.Vec3, radius float64, color *sm.Color) {
	atl.Cached("sm.debugDraw.addSphere").Invoke(name, center, radius, color)
}

// Draws a box aligned to the world axes that stays until it's removed.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - min: the box's minimum corner, in world space.
//   - max: the box's maximum corner, in world space.
//   - color: the box's color. Pass nil for the default color.
func Aabb(name string, min, max sm.Vec3, color *sm.Color) {
	atl.Cached("sm.debugDraw.addAabb").Invoke(name, min, max, color)
}

// Draws a rotated box that stays until it's removed.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - min: the box's minimum corner, relative to `position`.
//   - max: the box's maximum corner, relative to `position`.
//   - position: where the box is placed in the world.
//   - rotation: how the box is rotated.
//   - color: the box's color. Pass nil for the default color.
func Box(name string, min, max, position sm.Vec3, rotation sm.Quat, color *sm.Color) {
	atl.Cached("sm.debugDraw.addBox").Invoke(name, min, max, position, rotation, color)
}

// Draws text floating in the world that stays until it's removed.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - text: the text to show.
//   - position: where the text is placed, in world space.
//   - color: the text's color. Pass nil for the default color.
//   - scale: how big the text is; 1 is the default size.
func Text(name, text string, position sm.Vec3, color *sm.Color, scale float64) {
	atl.Cached("sm.debugDraw.addText").Invoke(name, text, position, false, scale, color)
}

// Draws the x, y and z axes of a position and rotation, to see which way something points.
//
// Parameters:
//   - name: the shape's name; drawing under the same name again replaces it.
//   - origin: where the axes start, in world space.
//   - rotation: the rotation the axes show.
//   - scale: the length of the axes; 1 is the default length.
func Transform(name string, origin sm.Vec3, rotation sm.Quat, scale float64) {
	atl.Cached("sm.debugDraw.addTransform").Invoke(name, origin, rotation, scale)
}

// Removes the shape drawn under a name, whatever kind of shape it is.
//
// Parameters:
//   - name: the shape's name.
func Remove(name string) {
	for _, fn := range []string{"sm.debugDraw.removeArrow", "sm.debugDraw.removeSphere",
		"sm.debugDraw.removeBox", "sm.debugDraw.removeText", "sm.debugDraw.removeTransform"} {
		atl.Global(fn).TryCall(name)
	}
}

// Removes every named shape, or the shapes under one name.
//
// Parameters:
//   - name: the name to remove. Pass nil to remove everything.
func Clear(name *string) { atl.Cached("sm.debugDraw.clear").Invoke(name) }

// Draws an arrow that disappears after a while.
//
// Parameters:
//   - from: where the arrow starts, in world space.
//   - to: where the arrow points, in world space.
//   - color: the arrow's color. Pass nil for the default color.
//   - seconds: how long the arrow stays.
func FlashArrow(from, to sm.Vec3, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashArrow").Invoke(from, to, color, seconds)
}

// Draws a sphere that disappears after a while.
//
// Parameters:
//   - center: the sphere's center, in world space.
//   - radius: the sphere's radius, in meters.
//   - color: the sphere's color. Pass nil for the default color.
//   - seconds: how long the sphere stays.
func FlashSphere(center sm.Vec3, radius float64, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashSphere").Invoke(center, radius, color, seconds)
}

// Draws a box aligned to the world axes that disappears after a while.
//
// Parameters:
//   - min: the box's minimum corner, in world space.
//   - max: the box's maximum corner, in world space.
//   - color: the box's color. Pass nil for the default color.
//   - seconds: how long the box stays.
func FlashAabb(min, max sm.Vec3, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashAabb").Invoke(min, max, color, seconds)
}

// Draws a rotated box that disappears after a while.
//
// Parameters:
//   - min: the box's minimum corner, relative to `position`.
//   - max: the box's maximum corner, relative to `position`.
//   - position: where the box is placed in the world.
//   - rotation: how the box is rotated.
//   - color: the box's color. Pass nil for the default color.
//   - seconds: how long the box stays.
func FlashBox(min, max, position sm.Vec3, rotation sm.Quat, color *sm.Color, seconds float64) {
	atl.Cached("sm.debugDraw.flashBox").Invoke(min, max, position, rotation, color, seconds)
}

// Draws text floating in the world that disappears after a while.
//
// Parameters:
//   - text: the text to show.
//   - position: where the text is placed, in world space.
//   - color: the text's color. Pass nil for the default color.
//   - scale: how big the text is; 1 is the default size.
//   - seconds: how long the text stays.
func FlashText(text string, position sm.Vec3, color *sm.Color, scale, seconds float64) {
	atl.Cached("sm.debugDraw.flashText").Invoke(text, position, false, scale, color, seconds)
}
