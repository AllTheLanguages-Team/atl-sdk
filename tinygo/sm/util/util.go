// sm.util: interpolation, hashing and UTF-8 helpers.

package util

import (
	"atl"
	"atl/sm"
)

// Eases from 0 to 1 as `x` goes from `edge0` to `edge1`, with a gentle start and end. Values
// outside the edges give 0 or 1. See also lerp and clamp.
//
// Parameters:
//   - edge0: where the curve starts rising.
//   - edge1: where the curve reaches 1.
//   - x: the input value.
//
// Returns: a value from 0 to 1.
func Smoothstep(edge0, edge1, x float64) float64 {
	t := sm.Clamp((x-edge0)/(edge1-edge0), 0, 1)
	return t * t * (3 - 2*t)
}

// Like Smoothstep(), with an even smoother start and end.
//
// Parameters:
//   - edge0: where the curve starts rising.
//   - edge1: where the curve reaches 1.
//   - x: the input value.
//
// Returns: a value from 0 to 1.
func Smootherstep(edge0, edge1, x float64) float64 {
	t := sm.Clamp((x-edge0)/(edge1-edge0), 0, 1)
	return t * t * t * (t*(t*6-15) + 10)
}

// The remainder of `x` divided by `n`, always from 0 to n - 1, even for negative `x` (C's % can be
// negative).
//
// Parameters:
//   - x: the number to divide.
//   - n: the divisor; must be positive.
//
// Returns: a value from 0 to n - 1.
func PositiveModulo(x, n int) int { return ((x % n) + n) % n }

// A point on a quadratic Bezier curve through three control values.
//
// Parameters:
//   - c0: the value at the start.
//   - c1: the control value that bends the curve.
//   - c2: the value at the end.
//   - t: how far along the curve, from 0 to 1.
//
// Returns: the curve's value at `t`.
func Bezier2(c0, c1, c2, t float64) float64 {
	u := 1 - t
	return u*u*c0 + 2*u*t*c1 + t*t*c2
}

// A point on a cubic Bezier curve through four control values.
//
// Parameters:
//   - c0: the value at the start.
//   - c1: the first control value.
//   - c2: the second control value.
//   - c3: the value at the end.
//   - t: how far along the curve, from 0 to 1.
//
// Returns: the curve's value at `t`.
func Bezier3(c0, c1, c2, c3, t float64) float64 {
	u := 1 - t
	return u*u*u*c0 + 3*u*u*t*c1 + 3*u*t*t*c2 + t*t*t*c3
}

// Applies one of the game's named easing curves to an animation's progress.
//
// Parameters:
//   - curve: the curve's name, such as "linear", "easeInOutQuad" or "easeOutBounce".
//   - p: the progress, from 0 to 1.
//
// Returns: the eased progress, usually from 0 to 1 (some curves overshoot).
func Easing(curve string, p float64) float64 {
	return atl.CallAs[float64](atl.Cached("sm.util.easing"), curve, p)
}

// Builds the rotation that turns the x and y axes into the given directions.
//
// Parameters:
//   - xAxis: the direction the rotated x axis should point.
//   - yAxis: the direction the rotated y axis should point; must be perpendicular to `xAxis`.
//
// Returns: the rotation.
func AxesToQuat(xAxis, yAxis sm.Vec3) sm.Quat {
	return atl.CallAs[sm.Quat](atl.Cached("sm.util.axesToQuat"), xAxis, yAxis)
}

// Hashes any number of values with the game's hash, which gives the same result on every machine.
//
// Parameters:
//   - values: the values to hash.
//
// Returns: the hash.
func Hash(values ...any) int { return atl.CallAs[int](atl.Cached("sm.util.hash"), values...) }

// Finds roughly the point with the smallest total distance to all the given points.
//
// Parameters:
//   - points: the points; at least one.
//   - initialGuess: where to start searching. Pass nil to start at the average point.
//   - iterations: how many refinement steps to run. More is more accurate but slower.
//
// Returns: the median point.
func GeometricMedian(points []sm.Vec3, initialGuess *sm.Vec3, iterations *int) sm.Vec3 {
	return atl.CallAs[sm.Vec3](atl.Cached("sm.util.geometricMedian"), atl.List(points), initialGuess, iterations)
}

// The number of characters in UTF-8 text. Unlike a byte count, characters such as "e" with an
// accent count once.
//
// Parameters:
//   - s: the UTF-8 text.
//
// Returns: the number of characters.
func Utf8Length(s string) int { return atl.CallAs[int](atl.Cached("sm.util.utf8StringLength"), s) }

// Cuts UTF-8 text to at most a number of characters, without splitting a character in half.
//
// Parameters:
//   - s: the UTF-8 text.
//   - maxChars: the most characters to keep.
//
// Returns: the shortened text.
func Utf8Clamp(s string, maxChars int) string {
	return atl.CallAs[string](atl.Cached("sm.util.clampUtf8String"), s, maxChars)
}
