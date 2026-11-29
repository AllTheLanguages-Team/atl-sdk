// sm.noise: noise functions.

package noise

import (
	"atl"
	"atl/sm"
)

// Smooth 2D Perlin noise, for example for terrain heights.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//   - seed: changes the pattern; the same seed gives the same noise.
//
// Returns: the noise value, roughly from -1 to 1.
func Perlin(x, y float64, seed int) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.perlinNoise2d"), x, y, seed)
}

// 2D Perlin noise with several layers of finer detail added, for natural-looking terrain.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//   - octaves: how many layers to add; more gives finer detail.
//   - seed: changes the pattern; the same seed gives the same noise.
//
// Returns: the noise value.
func Octave(x, y float64, octaves, seed int) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.octaveNoise2d"), x, y, octaves, seed)
}

// Smooth 1D simplex noise.
//
// Parameters:
//   - x: the coordinate.
//
// Returns: the noise value, from -1 to 1.
func Simplex1(x float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.simplexNoise1d"), x)
}

// Smooth 2D simplex noise.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//
// Returns: the noise value, from -1 to 1.
func Simplex2(x, y float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.simplexNoise2d"), x, y)
}

// Smooth 3D simplex noise.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//   - z: the z coordinate.
//
// Returns: the noise value, from -1 to 1.
func Simplex3(x, y, z float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.simplexNoise3d"), x, y, z)
}

// A random-looking whole number for a point that's always the same for the same inputs, for
// example to decide what grows where.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//   - seed: changes the result; the same seed gives the same numbers.
//
// Returns: the number.
func IntNoise(x, y float64, seed int) int {
	return atl.CallAs[int](atl.Cached("sm.noise.intNoise2d"), x, y, seed)
}

// Like IntNoise(), but gives a decimal number.
//
// Parameters:
//   - x: the x coordinate.
//   - y: the y coordinate.
//   - seed: changes the result; the same seed gives the same numbers.
//
// Returns: the number.
func FloatNoise(x, y float64, seed int) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.floatNoise2d"), x, y, seed)
}

// A random number between two values. Different every call.
//
// Parameters:
//   - a: the lowest possible value.
//   - b: the highest possible value.
//
// Returns: the random number.
func RandomRange(a, b float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.randomRange"), a, b)
}

// A random number from a bell curve: values near the mean are most likely.
//
// Parameters:
//   - mean: the center of the curve.
//   - deviation: how spread out the values are.
//
// Returns: the random number.
func RandomNormal(mean, deviation float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.noise.randomNormalDistribution"), mean, deviation)
}

// Randomly tilts a direction by up to a number of degrees, like the spread of a gun's shots.
//
// Parameters:
//   - direction: the direction to aim.
//   - degrees: the most the result may differ from `direction`.
//
// Returns: the spread direction.
func GunSpread(direction sm.Vec3, degrees float64) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.noise.gunSpread"), direction, degrees)
}
