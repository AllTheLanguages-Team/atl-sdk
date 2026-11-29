// Render setting overrides (sm.render). Mostly [client]; each Reset* restores the default.
// Copyright (c) 2026 The ATL Team.

package render

import (
	"atl"
	"atl/sm"
)

// The game's default fog, for restoring part of it after an override.
//
// Returns: a table with the same fields as SetFog() takes.
func DefaultFog() atl.Value { return atl.Cached("sm.render.getDefaultFog").Call() }

// The game's default volumetric fog.
//
// Returns: a table with the same fields as SetVolumetricFog() takes.
func DefaultVolumetricFog() atl.Value {
	return atl.Cached("sm.render.getDefaultVolumetricFog").Call()
}

// The game's default global illumination.
//
// Returns: a table with the same fields as SetGI() takes.
func DefaultGI() atl.Value { return atl.Cached("sm.render.getDefaultGI").Call() }

// The game's default horizon light.
//
// Returns: a table with the same fields as SetHorizonLight() takes.
func DefaultHorizonLight() atl.Value { return atl.Cached("sm.render.getDefaultHorizonLight").Call() }

// The game's default camera light.
//
// Returns: a table with the same fields as SetCameraLight() takes.
func DefaultCameraLight() atl.Value { return atl.Cached("sm.render.getDefaultCameraLight").Call() }

// The game's default reflection colors.
//
// Returns: a table with the settings per reflection quality level.
func DefaultReflectionColor() atl.Value {
	return atl.Cached("sm.render.getDefaultReflectionColor").Call()
}

// The game's default voxel terrain level-of-detail boost.
//
// Returns: the boost.
func DefaultVoxelLODBoost() float64 {
	return atl.CallAs[float64](atl.Cached("sm.render.getDefaultVoxelLODBoost"))
}

// How far the player can see, from their graphics settings.
//
// Returns: the draw distance, in meters.
func DrawDistance() float64 { return atl.CallAs[float64](atl.Cached("sm.render.getDrawDistance")) }

// Whether the camera is outdoors, as opposed to inside a cave or building.
//
// Returns: true when outdoors.
func IsOutdoor() bool { return atl.CallAs[bool](atl.Cached("sm.render.isOutdoor")) }

// How far through the day-night lighting cycle it is.
//
// Returns: the fraction of the cycle, from 0 to 1.
func OutdoorLighting() float64 {
	return atl.CallAs[float64](atl.Cached("sm.render.getOutdoorLighting"))
}

// Overrides the time of day for lighting only.
//
// Parameters:
//   - v: the fraction of the day-night cycle, from 0 to 1.
func SetOutdoorLighting(v float64) { atl.Cached("sm.render.setOutdoorLighting").Invoke(v) }

// Switches the cinematic render mode on or off, for cutscenes.
//
// Parameters:
//   - cinematic: true while a cinematic is playing.
func SetCinematic(cinematic bool) { atl.Cached("sm.render.setCinematic").Invoke(cinematic) }

// A point on the screen, in pixels.
type ScreenPoint struct {
	X, Y float64
}

// Works out where a point in the world appears on screen.
//
// Parameters:
//   - world: the point, in world space.
//   - width: the screen's width, in pixels.
//   - height: the screen's height, in pixels.
//
// Returns: the point's screen position, in pixels.
func ToScreen(world sm.Vec3, width, height int) ScreenPoint {
	r := atl.Cached("sm.render.getScreenCoordinatesFromWorldPosition").CallAll(world, width, height)
	return ScreenPoint{sm.At[float64](r, 0), sm.At[float64](r, 1)}
}

// Fog settings for SetFog(): fog that thickens with distance (start, end, falloff and colors), fog
// that thickens with height (the vertical fields), and how far away it fades in.
type Fog struct {
	StartDistance, EndDistance, Falloff                                                float64
	StartColor, EndColor                                                               sm.Color
	VerticalOpacity, VerticalFadeDistance, VerticalFalloff, VerticalStart, VerticalEnd float64
	VerticalStartColor, VerticalEndColor                                               sm.Color
	FadeDistance                                                                       float64
}

// Overrides the fog.
//
// Parameters:
//   - f: the fog settings.
func SetFog(f Fog) {
	atl.Cached("sm.render.setFog").Invoke(f.StartDistance, f.EndDistance, f.Falloff, f.StartColor, f.EndColor,
		f.VerticalOpacity, f.VerticalFadeDistance, f.VerticalFalloff, f.VerticalStart, f.VerticalEnd,
		f.VerticalStartColor, f.VerticalEndColor, f.FadeDistance)
}

// Restores the game's default fog.
func ResetFog() { atl.Cached("sm.render.resetFog").Invoke() }

// Overrides the volumetric fog, the drifting fog with visible depth.
//
// Parameters:
//   - min: the fog's lowest density.
//   - max: the fog's highest density.
//   - loopSpeed: how fast its pattern changes.
//   - scrollSpeed: how fast it drifts along each axis.
//   - scale: the size of its pattern along each axis.
//   - intensity: how strong it is overall.
func SetVolumetricFog(min, max, loopSpeed float64, scrollSpeed, scale sm.Vec3, intensity float64) {
	atl.Cached("sm.render.setVolumetricFog").Invoke(min, max, loopSpeed, scrollSpeed, scale, intensity)
}

// Restores the game's default volumetric fog.
func ResetVolumetricFog() { atl.Cached("sm.render.resetVolumetricFog").Invoke() }

// Overrides the strength of global illumination, the light that bounces off surfaces.
//
// Parameters:
//   - weight: how strong the bounced light is; higher is brighter.
func SetGI(weight float64) { atl.Cached("sm.render.setGI").Invoke(weight) }

// Restores the game's default global illumination.
func ResetGI() { atl.Cached("sm.render.resetGI").Invoke() }

// Overrides the light from the sky near the horizon.
//
// Parameters:
//   - top: the color above the horizon.
//   - horizon: the color at the horizon.
//   - bottom: the color below the horizon.
//   - direction: the direction the light comes from.
//   - startDistance: where the light starts to show, in meters.
//   - endDistance: where it reaches full strength, in meters.
//   - falloff: how quickly it fades between the two distances.
func SetHorizonLight(top, horizon, bottom sm.Color, direction sm.Vec3, startDistance, endDistance,
	falloff float64) {
	atl.Cached("sm.render.setHorizonLight").Invoke(top, horizon, bottom, direction, startDistance, endDistance,
		falloff)
}

// Restores the game's default horizon light.
func ResetHorizonLight() { atl.Cached("sm.render.resetHorizonLight").Invoke() }

// Settings for the light that follows the camera so nearby things are never pitch black: its
// strength, range and color up close, and optionally different values far away.
type CameraLight struct {
	Intensity, Range       float64
	Color                  sm.Color
	FarIntensity, FarRange *float64
	FarColor               *sm.Color
}

// Overrides the light that follows the camera.
//
// Parameters:
//   - l: the light's settings.
func SetCameraLight(l CameraLight) {
	atl.Cached("sm.render.setCameraLight").Invoke(l.Intensity, l.Range, l.Color, l.FarIntensity, l.FarRange,
		l.FarColor)
}

// Restores the game's default camera light.
func ResetCameraLight() { atl.Cached("sm.render.resetCameraLight").Invoke() }

// Overrides the color grading with a lookup texture (LUT), optionally blending between two.
//
// Parameters:
//   - a: the name of the first LUT.
//   - b: the name of a second LUT to blend toward. Pass nil to use only `a`.
//   - blend: how far to blend from `a` to `b`, from 0 to 1. Pass nil for 0.
func SetLUT(a string, b *string, blend *float64) { atl.Cached("sm.render.setLUT").Invoke(a, b, blend) }

// Restores the game's default color grading.
func ResetLUT() { atl.Cached("sm.render.resetLUT").Invoke() }

// Overrides the color correction of reflections at one reflection quality setting.
//
// Parameters:
//   - level: the quality setting: "Off", "Low", "Medium" or "High".
//   - min: the darkest reflection color.
//   - max: the brightest reflection color.
//   - mul: how much reflection colors are multiplied.
func SetReflectionLevelColor(level string, min, max, mul float64) {
	atl.Cached("sm.render.setReflectionLevelColor").Invoke(level, min, max, mul)
}

// Restores the game's default reflection colors at every quality setting.
func ResetAllReflectionColor() { atl.Cached("sm.render.resetAllReflectionColor").Invoke() }

// Overrides how much detail distant voxel terrain keeps. Capped by the player's draw distance
// setting.
//
// Parameters:
//   - boost: the level-of-detail boost.
func SetVoxelLODBoost(boost float64) { atl.Cached("sm.render.setVoxelLODBoost").Invoke(boost) }

// Restores the game's default voxel terrain level-of-detail boost.
func ResetVoxelLODBoost() { atl.Cached("sm.render.resetVoxelLODBoost").Invoke() }

// Cloud settings for SetClouds(): how much of the sky is covered, the clouds' height, size and
// shape, how sunlight affects them, and how they drift.
type Clouds struct {
	Coverage, Height, Radius, TallnessScale, DirectionalLightMod float64
	Scroll, ScrollRotation                                       sm.Vec3
}

// Overrides the clouds.
//
// Parameters:
//   - c: the cloud settings.
func SetClouds(c Clouds) {
	atl.Cached("sm.render.setCloudSettings").Invoke(c.Coverage, c.Height, c.Radius, c.TallnessScale,
		c.DirectionalLightMod, c.Scroll, c.ScrollRotation)
}
