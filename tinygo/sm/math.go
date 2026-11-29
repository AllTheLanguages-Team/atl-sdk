// Math helpers and the value types Vec3, Quat, Color and Uuid. Their math runs in WASM.
// Copyright (c) 2026 The ATL Team.

package sm

import (
	"math"

	"atl"
	"atl/wire"
)

// The square root of a number.
//
// Parameters:
//   - x: the number; must not be negative.
//
// Returns: its square root.
func Sqrt(x float64) float64 { return math.Sqrt(x) }

// The absolute value of a number: the number without its sign.
//
// Parameters:
//   - x: the number.
//
// Returns: `x` if it's positive, otherwise -x.
func Abs(x float64) float64 { return math.Abs(x) }

// The sine of an angle, computed by Lua's math library.
//
// Parameters:
//   - x: the angle, in radians.
//
// Returns: the sine, from -1 to 1.
func Sin(x float64) float64 { return atl.CallAs[float64](atl.Cached("math.sin"), x) }

// The cosine of an angle, computed by Lua's math library.
//
// Parameters:
//   - x: the angle, in radians.
//
// Returns: the cosine, from -1 to 1.
func Cos(x float64) float64 { return atl.CallAs[float64](atl.Cached("math.cos"), x) }

// The tangent of an angle, computed by Lua's math library.
//
// Parameters:
//   - x: the angle, in radians.
//
// Returns: the tangent.
func Tan(x float64) float64 { return atl.CallAs[float64](atl.Cached("math.tan"), x) }

// The angle whose sine is a number.
//
// Parameters:
//   - x: the sine, from -1 to 1.
//
// Returns: the angle, in radians.
func Asin(x float64) float64 { return atl.CallAs[float64](atl.Cached("math.asin"), x) }

// The angle whose cosine is a number.
//
// Parameters:
//   - x: the cosine, from -1 to 1.
//
// Returns: the angle, in radians.
func Acos(x float64) float64 { return atl.CallAs[float64](atl.Cached("math.acos"), x) }

// The angle of the point (x, y) from the x axis, in the correct quadrant.
//
// Parameters:
//   - y: the point's y coordinate.
//   - x: the point's x coordinate.
//
// Returns: the angle, in radians, from -pi to pi.
func Atan2(y, x float64) float64 { return atl.CallAs[float64](atl.Cached("math.atan2"), y, x) }

// A number raised to a power.
//
// Parameters:
//   - x: the base.
//   - y: the exponent.
//
// Returns: `x` to the power of `y`.
func Pow(x, y float64) float64 { return atl.CallAs[float64](atl.Cached("math.pow"), x, y) }

// Rounds a number down to a whole number.
//
// Parameters:
//   - x: the number.
//
// Returns: the largest whole number not greater than `x`.
func Floor(x float64) float64 { return math.Floor(x) }

// Rounds a number up to a whole number.
//
// Parameters:
//   - x: the number.
//
// Returns: the smallest whole number not less than `x`.
func Ceil(x float64) float64 { return math.Ceil(x) }

// Pi.
const PI = 3.14159265358979323846

// Degrees to radians: 90 * sm.DEG.
const DEG = PI / 180.0

// Limits a number to a range.
//
// Parameters:
//   - x: the number.
//   - lo: the lowest allowed value.
//   - hi: the highest allowed value.
//
// Returns: `x`, or the nearest limit if it's outside the range.
func Clamp(x, lo, hi float64) float64 {
	if x < lo {
		return lo
	}
	if x > hi {
		return hi
	}
	return x
}

// Blends between two numbers.
//
// Parameters:
//   - a: the value at t = 0.
//   - b: the value at t = 1.
//   - t: how far to blend, usually from 0 to 1.
//
// Returns: the blended value.
func Lerp(a, b, t float64) float64 { return a + (b-a)*t }

// A 3D vector (Lua's sm.vec3), used for positions, directions, velocities and sizes. A plain value
// type: its math runs in WASM without calling the game.
type Vec3 struct {
	X, Y, Z float64
}

// The zero vector, (0, 0, 0). Same as Vec3{}.
//
// Returns: (0, 0, 0).
func Vec3Zero() Vec3 { return Vec3{} }

// A vector with every component 1, handy as a scale.
//
// Returns: (1, 1, 1).
func Vec3One() Vec3 { return Vec3{1, 1, 1} }

// Adds two vectors, component by component.
//
// Parameters:
//   - o: the vector to add.
//
// Returns: v + o.
func (v Vec3) Add(o Vec3) Vec3 { return Vec3{v.X + o.X, v.Y + o.Y, v.Z + o.Z} }

// Subtracts a vector, component by component. b.Sub(a) is the direction from a to b.
//
// Parameters:
//   - o: the vector to subtract.
//
// Returns: v - o.
func (v Vec3) Sub(o Vec3) Vec3 { return Vec3{v.X - o.X, v.Y - o.Y, v.Z - o.Z} }

// Multiplies two vectors component by component, for example to scale a size per axis.
//
// Parameters:
//   - o: the other vector.
//
// Returns: (v.X * o.X, v.Y * o.Y, v.Z * o.Z).
func (v Vec3) Mul(o Vec3) Vec3 { return Vec3{v.X * o.X, v.Y * o.Y, v.Z * o.Z} }

// Divides two vectors component by component.
//
// Parameters:
//   - o: the divisor; no component should be 0.
//
// Returns: (v.X / o.X, v.Y / o.Y, v.Z / o.Z).
func (v Vec3) Div(o Vec3) Vec3 { return Vec3{v.X / o.X, v.Y / o.Y, v.Z / o.Z} }

// Multiplies every component by a number.
//
// Parameters:
//   - s: the factor.
//
// Returns: v * s.
func (v Vec3) Scale(s float64) Vec3 { return Vec3{v.X * s, v.Y * s, v.Z * s} }

// Divides every component by a number.
//
// Parameters:
//   - s: the divisor; must not be 0.
//
// Returns: v / s.
func (v Vec3) DivS(s float64) Vec3 { return Vec3{v.X / s, v.Y / s, v.Z / s} }

// The vector pointing the opposite way.
//
// Returns: -v.
func (v Vec3) Neg() Vec3 { return Vec3{-v.X, -v.Y, -v.Z} }

// The dot product: how much two directions point the same way.
//
// Parameters:
//   - o: the other vector.
//
// Returns: the dot product; for unit vectors, 1 if they're the same, 0 if perpendicular, -1 if
// opposite.
func (v Vec3) Dot(o Vec3) float64 { return v.X*o.X + v.Y*o.Y + v.Z*o.Z }

// The cross product: a vector perpendicular to both.
//
// Parameters:
//   - o: the other vector.
//
// Returns: the cross product.
func (v Vec3) Cross(o Vec3) Vec3 {
	return Vec3{v.Y*o.Z - v.Z*o.Y, v.Z*o.X - v.X*o.Z, v.X*o.Y - v.Y*o.X}
}

// The squared length, cheaper than Length(); good for comparing lengths.
//
// Returns: the squared length.
func (v Vec3) Length2() float64 { return v.Dot(v) }

// The vector's length.
//
// Returns: the length.
func (v Vec3) Length() float64 { return Sqrt(v.Length2()) }

// The distance between two points.
//
// Parameters:
//   - o: the other point.
//
// Returns: the distance.
func (v Vec3) Distance(o Vec3) float64 { return v.Sub(o).Length() }

// The vector scaled to length 1, keeping its direction. A zero vector stays zero.
//
// Returns: the unit vector.
func (v Vec3) Normalize() Vec3 {
	if l := v.Length(); l > 0 {
		return v.DivS(l)
	}
	return Vec3{}
}

// The squared distance between two points, cheaper than Distance(); good for comparing distances.
//
// Parameters:
//   - o: the other point.
//
// Returns: the squared distance.
func (v Vec3) Distance2(o Vec3) float64 { return v.Sub(o).Length2() }

// The vector scaled to length 1, or a fallback if it has no length.
//
// Parameters:
//   - fallback: what to return for a zero vector.
//
// Returns: the unit vector, or `fallback`.
func (v Vec3) SafeNormalize(fallback Vec3) Vec3 {
	if l := v.Length(); l > 0 {
		return v.DivS(l)
	}
	return fallback
}

// Blends toward another vector.
//
// Parameters:
//   - to: the vector at t = 1.
//   - t: how far to blend, usually from 0 to 1.
//
// Returns: the blended vector.
func (v Vec3) Lerp(to Vec3, t float64) Vec3 { return v.Add(to.Sub(v).Scale(t)) }

// Whether two vectors are equal within a small tolerance.
//
// Parameters:
//   - o: the other vector.
//   - eps: the largest allowed distance between them.
//
// Returns: true if they're within `eps` of each other.
func (v Vec3) FuzzyEquals(o Vec3, eps float64) bool { return v.Sub(o).Length2() <= eps*eps }

// The vector with every component made positive.
//
// Returns: the absolute vector.
func (v Vec3) Abs() Vec3 { return Vec3{Abs(v.X), Abs(v.Y), Abs(v.Z)} }

// The vector with every component rounded down.
//
// Returns: the rounded vector.
func (v Vec3) Floor() Vec3 { return Vec3{Floor(v.X), Floor(v.Y), Floor(v.Z)} }

// The vector with every component rounded up.
//
// Returns: the rounded vector.
func (v Vec3) Ceil() Vec3 { return Vec3{Ceil(v.X), Ceil(v.Y), Ceil(v.Z)} }

// The smaller of each pair of components.
//
// Parameters:
//   - o: the other vector.
//
// Returns: the component-wise minimum.
func (v Vec3) Min(o Vec3) Vec3 { return Vec3{min(v.X, o.X), min(v.Y, o.Y), min(v.Z, o.Z)} }

// The larger of each pair of components.
//
// Parameters:
//   - o: the other vector.
//
// Returns: the component-wise maximum.
func (v Vec3) Max(o Vec3) Vec3 { return Vec3{max(v.X, o.X), max(v.Y, o.Y), max(v.Z, o.Z)} }

// The vector rotated around an axis.
//
// Parameters:
//   - radians: the angle to rotate, in radians.
//   - axis: the axis to rotate around.
//
// Returns: the rotated vector.
func (v Vec3) Rotate(radians float64, axis Vec3) Vec3 { return QuatAngleAxis(radians, axis).Rotate(v) }

// The vector rotated around the x axis.
//
// Parameters:
//   - radians: the angle, in radians.
//
// Returns: the rotated vector.
func (v Vec3) RotateX(radians float64) Vec3 { return v.Rotate(radians, Vec3{1, 0, 0}) }

// The vector rotated around the y axis.
//
// Parameters:
//   - radians: the angle, in radians.
//
// Returns: the rotated vector.
func (v Vec3) RotateY(radians float64) Vec3 { return v.Rotate(radians, Vec3{0, 1, 0}) }

// The vector rotated around the z axis.
//
// Parameters:
//   - radians: the angle, in radians.
//
// Returns: the rotated vector.
func (v Vec3) RotateZ(radians float64) Vec3 { return v.Rotate(radians, Vec3{0, 0, 1}) }

// The axis direction closest to this vector, such as (0, 0, 1) or (-1, 0, 0).
//
// Returns: the unit axis vector.
func (v Vec3) ClosestAxis() Vec3 {
	a := v.Abs()
	sign := func(x float64) float64 {
		if x < 0 {
			return -1
		}
		return 1
	}
	if a.X >= a.Y && a.X >= a.Z {
		return Vec3{sign(v.X), 0, 0}
	}
	if a.Y >= a.Z {
		return Vec3{0, sign(v.Y), 0}
	}
	return Vec3{0, 0, sign(v.Z)}
}

// A point on a quadratic Bezier curve: a smooth curve from c0 to c2 that bends toward c1.
//
// Parameters:
//   - c0: the start point.
//   - c1: the control point.
//   - c2: the end point.
//   - t: how far along the curve, from 0 (c0) to 1 (c2).
//
// Returns: the point on the curve.
func Vec3Bezier2(c0, c1, c2 Vec3, t float64) Vec3 {
	u := 1 - t
	return c0.Scale(u * u).Add(c1.Scale(2 * u * t)).Add(c2.Scale(t * t))
}

// A point on a cubic Bezier curve: a smooth curve from c0 to c3 that bends toward c1 and c2.
//
// Parameters:
//   - c0: the start point.
//   - c1: the first control point.
//   - c2: the second control point.
//   - c3: the end point.
//   - t: how far along the curve, from 0 (c0) to 1 (c3).
//
// Returns: the point on the curve.
func Vec3Bezier3(c0, c1, c2, c3 Vec3, t float64) Vec3 {
	u := 1 - t
	return c0.Scale(u * u * u).Add(c1.Scale(3 * u * u * t)).Add(c2.Scale(3 * u * t * t)).Add(c3.Scale(t * t * t))
}

// A rotation (Lua's sm.quat), stored as a quaternion. The default value is no rotation. Multiply
// two to combine rotations, or multiply a Vec3 to rotate it.
type Quat struct {
	X, Y, Z, W float64
}

// No rotation. A zero Quat{} also counts as no rotation when sent to the game.
//
// Returns: the identity rotation.
func QuatIdentity() Quat { return Quat{0, 0, 0, 1} }

// A rotation around an axis.
//
// Parameters:
//   - radians: the angle, in radians. Multiply degrees by DEG.
//   - axis: the axis to rotate around; it doesn't need to be unit length.
//
// Returns: the rotation.
func QuatAngleAxis(radians float64, axis Vec3) Quat {
	a := axis.Normalize()
	s := Sin(radians * 0.5)
	return Quat{a.X * s, a.Y * s, a.Z * s, Cos(radians * 0.5)}
}

// A rotation from angles around the x, y and z axes.
//
// Parameters:
//   - degrees: the angles around each axis, in degrees.
//
// Returns: the rotation.
func QuatFromEuler(degrees Vec3) Quat {
	return atl.CallAs[Quat](atl.Cached("sm.quat.fromEuler"), degrees)
}

// The rotation that makes something face a direction.
//
// Parameters:
//   - at: the direction to face.
//   - up: which way should be up.
//
// Returns: the rotation.
func QuatLookRotation(at, up Vec3) Quat {
	return atl.CallAs[Quat](atl.Cached("sm.quat.lookRotation"), at, up)
}

// The shortest rotation that turns one direction into another (Lua's sm.vec3.getRotation).
//
// Parameters:
//   - from: the starting direction.
//   - to: the direction it should end up pointing.
//
// Returns: the rotation.
func QuatFromTo(from, to Vec3) Quat {
	a, b := from.Normalize(), to.Normalize()
	d := a.Dot(b)
	if d < -0.999999 {
		axis := Vec3{1, 0, 0}.Cross(a)
		if axis.Length2() < 1e-12 {
			axis = Vec3{0, 1, 0}.Cross(a)
		}
		return QuatAngleAxis(PI, axis)
	}
	c := a.Cross(b)
	return Quat{c.X, c.Y, c.Z, 1 + d}.Normalize()
}

// Half the square root of 2, the component value of a 90 degree rotation.
const HalfSqrt2 = 0.70710678118654752440

// A 90 degree rotation around the x axis (Lua's sm.quat.rotX90).
//
// Returns: the rotation.
func QuatRotX90() Quat { return Quat{HalfSqrt2, 0, 0, HalfSqrt2} }

// A 90 degree rotation around the y axis.
//
// Returns: the rotation.
func QuatRotY90() Quat { return Quat{0, HalfSqrt2, 0, HalfSqrt2} }

// A 90 degree rotation around the z axis.
//
// Returns: the rotation.
func QuatRotZ90() Quat { return Quat{0, 0, HalfSqrt2, HalfSqrt2} }

// A -90 degree rotation around the x axis.
//
// Returns: the rotation.
func QuatRotNegX90() Quat { return Quat{-HalfSqrt2, 0, 0, HalfSqrt2} }

// A -90 degree rotation around the y axis.
//
// Returns: the rotation.
func QuatRotNegY90() Quat { return Quat{0, -HalfSqrt2, 0, HalfSqrt2} }

// A -90 degree rotation around the z axis.
//
// Returns: the rotation.
func QuatRotNegZ90() Quat { return Quat{0, 0, -HalfSqrt2, HalfSqrt2} }

// A 180 degree rotation around the x axis.
//
// Returns: the rotation.
func QuatRotX180() Quat { return Quat{1, 0, 0, 0} }

// A 180 degree rotation around the y axis.
//
// Returns: the rotation.
func QuatRotY180() Quat { return Quat{0, 1, 0, 0} }

// A 180 degree rotation around the z axis.
//
// Returns: the rotation.
func QuatRotZ180() Quat { return Quat{0, 0, 1, 0} }

// The direction forward points after this rotation.
//
// Returns: the rotated forward direction.
func (q Quat) At() Vec3 { return atl.MethodAs[Vec3](atl.ValueOf(q), "getAt") }

// The direction up points after this rotation.
//
// Returns: the rotated up direction.
func (q Quat) Up() Vec3 { return atl.MethodAs[Vec3](atl.ValueOf(q), "getUp") }

// The direction right points after this rotation.
//
// Returns: the rotated right direction.
func (q Quat) Right() Vec3 { return atl.MethodAs[Vec3](atl.ValueOf(q), "getRight") }

// The rotation snapped to the nearest 90 degree steps, as when placing a part.
//
// Returns: the snapped rotation.
func (q Quat) Round90() Quat { return atl.CallAs[Quat](atl.Cached("sm.quat.round90"), q) }

// The quaternion scaled to length 1, or a fallback if it has no length.
//
// Parameters:
//   - fallback: what to return for a zero quaternion.
//
// Returns: the normalized rotation, or `fallback`.
func (q Quat) SafeNormalize(fallback Quat) Quat {
	if n := Sqrt(q.X*q.X + q.Y*q.Y + q.Z*q.Z + q.W*q.W); n > 0 {
		return Quat{q.X / n, q.Y / n, q.Z / n, q.W / n}
	}
	return fallback
}

// Combines two rotations: a.Mul(b) applies b first, then a.
//
// Parameters:
//   - o: the rotation to apply first.
//
// Returns: the combined rotation.
func (q Quat) Mul(o Quat) Quat {
	return Quat{q.W*o.X + q.X*o.W + q.Y*o.Z - q.Z*o.Y, q.W*o.Y - q.X*o.Z + q.Y*o.W + q.Z*o.X,
		q.W*o.Z + q.X*o.Y - q.Y*o.X + q.Z*o.W, q.W*o.W - q.X*o.X - q.Y*o.Y - q.Z*o.Z}
}

// Rotates a vector by this rotation.
//
// Parameters:
//   - v: the vector to rotate.
//
// Returns: the rotated vector.
func (q Quat) Rotate(v Vec3) Vec3 {
	u := Vec3{q.X, q.Y, q.Z}
	t := u.Cross(v).Scale(2)
	return v.Add(t.Scale(q.W)).Add(u.Cross(t))
}

// The opposite rotation, which undoes this one.
//
// Returns: the inverse.
func (q Quat) Inverse() Quat {
	n := q.X*q.X + q.Y*q.Y + q.Z*q.Z + q.W*q.W
	return Quat{-q.X / n, -q.Y / n, -q.Z / n, q.W / n}
}

// The quaternion scaled to length 1. A zero quaternion becomes the identity.
//
// Returns: the normalized rotation.
func (q Quat) Normalize() Quat { return q.SafeNormalize(QuatIdentity()) }

// Blends smoothly toward another rotation, along the shortest path.
//
// Parameters:
//   - to: the rotation at t = 1.
//   - t: how far to blend, from 0 to 1.
//
// Returns: the blended rotation.
func (q Quat) Slerp(to Quat, t float64) Quat {
	d := q.X*to.X + q.Y*to.Y + q.Z*to.Z + q.W*to.W
	if d < 0 {
		to = Quat{-to.X, -to.Y, -to.Z, -to.W}
		d = -d
	}
	if d > 0.9995 {
		return Quat{Lerp(q.X, to.X, t), Lerp(q.Y, to.Y, t), Lerp(q.Z, to.Z, t), Lerp(q.W, to.W, t)}.Normalize()
	}
	theta := Acos(d)
	s := Sin(theta)
	a, b := Sin((1-t)*theta)/s, Sin(t*theta)/s
	return Quat{q.X*a + to.X*b, q.Y*a + to.Y*b, q.Z*a + to.Z*b, q.W*a + to.W*b}
}

// A color (Lua's sm.color) with red, green, blue and alpha channels from 0 to 1. The default is
// white.
type Color struct {
	R, G, B, A float64
}

// Opaque white, the color most things default to.
//
// Returns: (1, 1, 1, 1).
func White() Color { return Color{1, 1, 1, 1} }

// A fully opaque color from a hex number, for example sm.ColorRGB(0x4a90d9).
//
// Parameters:
//   - hex: the color as 0xRRGGBB.
//
// Returns: the color.
func ColorRGB(hex uint32) Color {
	return Color{float64((hex>>16)&0xff) / 255, float64((hex>>8)&0xff) / 255, float64(hex&0xff) / 255, 1}
}

// A color with transparency from a hex number.
//
// Parameters:
//   - hex: the color as 0xRRGGBBAA.
//
// Returns: the color.
func ColorRGBA(hex uint32) Color {
	return Color{float64((hex>>24)&0xff) / 255, float64((hex>>16)&0xff) / 255, float64((hex>>8)&0xff) / 255,
		float64(hex&0xff) / 255}
}

// A color from hex text, as written in JSON files and GUI layouts.
//
// Parameters:
//   - s: "#rrggbb", "rrggbb", "#rrggbbaa" or "rrggbbaa". Invalid digits count as 0.
//
// Returns: the color; opaque if no alpha is given.
func ColorHex(s string) Color {
	if len(s) > 0 && s[0] == '#' {
		s = s[1:]
	}
	var v uint32
	for i := 0; i < len(s); i++ {
		v = v*16 + hexDigit(s[i])
	}
	if len(s) >= 8 {
		return ColorRGBA(v)
	}
	return ColorRGB(v)
}

func hexDigit(c byte) uint32 {
	switch {
	case c >= '0' && c <= '9':
		return uint32(c - '0')
	case c >= 'a' && c <= 'f':
		return uint32(c - 'a' + 10)
	case c >= 'A' && c <= 'F':
		return uint32(c - 'A' + 10)
	}
	return 0
}

// Blends toward another color.
//
// Parameters:
//   - to: the color at t = 1.
//   - t: how far to blend, from 0 to 1.
//
// Returns: the blended color.
func (c Color) Lerp(to Color, t float64) Color {
	return Color{Lerp(c.R, to.R, t), Lerp(c.G, to.G, t), Lerp(c.B, to.B, t), Lerp(c.A, to.A, t)}
}

// The color as hex text.
//
// Returns: "rrggbbaa".
func (c Color) HexString() string {
	const digits = "0123456789abcdef"
	var out [8]byte
	for i, ch := range [4]float64{c.R, c.G, c.B, c.A} {
		v := int(Clamp(ch, 0, 1)*255 + 0.5)
		out[i*2] = digits[v>>4]
		out[i*2+1] = digits[v&15]
	}
	return string(out[:])
}

// The color as a color tag for chat and GUI text: text after it is drawn in this color.
//
// Returns: "#rrggbb".
func (c Color) Tag() string { return "#" + c.HexString()[:6] }

// The color in the format GUI widgets take.
//
// Returns: the game's GUI color string.
func (c Color) GuiString() string { return atl.MethodAs[string](atl.ValueOf(c), "getGuiColorStr") }

// The color as a 0xRRGGBBAA number.
//
// Returns: the number.
func (c Color) UintRgba() uint32 {
	var v uint32
	for _, ch := range [4]float64{c.R, c.G, c.B, c.A} {
		v = v<<8 | uint32(Clamp(ch, 0, 1)*255+0.5)
	}
	return v
}

// A uuid (Lua's sm.uuid), the id of an item, shape, character or anything else defined in JSON.
// Stored as its 36-character text.
type Uuid [16]byte

// Reads a uuid from its text form.
//
// Parameters:
//   - s: the uuid text, such as "8c7efc37-cd7c-4262-976e-39585f8527bf". Dashes are optional;
//     missing or invalid digits count as 0.
//
// Returns: the uuid.
func ParseUuid(s string) Uuid {
	var u Uuid
	digit := 0
	for i := 0; i < len(s) && digit < 32; i++ {
		if s[i] == '-' {
			continue
		}
		if digit%2 == 0 {
			u[digit/2] = byte(hexDigit(s[i]) << 4)
		} else {
			u[digit/2] |= byte(hexDigit(s[i]))
		}
		digit++
	}
	return u
}

// A new random uuid.
//
// Returns: the uuid.
func UuidRandom() Uuid { return atl.CallAs[Uuid](atl.Cached("sm.uuid.generateRandom")) }

// A uuid made from a name: the same name in the same namespace always gives the same uuid.
//
// Parameters:
//   - ns: the namespace uuid.
//   - name: any text; the same text in the same namespace always gives the same uuid.
//
// Returns: the uuid.
func UuidNamed(ns Uuid, name string) Uuid {
	return atl.CallAs[Uuid](atl.Cached("sm.uuid.generateNamed"), ns, name)
}

// Whether this is the nil uuid.
//
// Returns: true if it's all zeros.
func (u Uuid) IsNil() bool { return u == Uuid{} }

// The uuid's text form, as used in JSON files.
//
// Returns: the 36-character text, such as "8c7efc37-cd7c-4262-976e-39585f8527bf".
func (u Uuid) String() string {
	const digits = "0123456789abcdef"
	var out [36]byte
	j := 0
	for i, b := range u {
		if i == 4 || i == 6 || i == 8 || i == 10 {
			out[j] = '-'
			j++
		}
		out[j], out[j+1] = digits[b>>4], digits[b&15]
		j += 2
	}
	return string(out[:])
}

// The vector as text, for Format and logging.
//
// Returns: "(x, y, z)".
func (v Vec3) String() string { return atl.Format("({}, {}, {})", v.X, v.Y, v.Z) }

// The rotation as text, for Format and logging.
//
// Returns: "(x, y, z, w)".
func (q Quat) String() string { return atl.Format("({}, {}, {}, {})", q.X, q.Y, q.Z, q.W) }

// The color as text, for Format and logging.
//
// Returns: the color as "rrggbbaa".
func (c Color) String() string { return c.HexString() }

// Converts the vector to a Lua sm.vec3. Called for you when a Vec3 is passed to the game.
//
// Returns: a new Lua vec3.
func (v Vec3) IntoLua() atl.Value { return atl.Cached("sm.vec3.new").Call(v.X, v.Y, v.Z) }

// Reads a Lua sm.vec3 into the vector. Called for you when the game returns one.
//
// Parameters:
//   - x: the Lua vec3; nil gives (0, 0, 0).
func (v *Vec3) FromLua(x atl.Value) {
	if x.IsNil() {
		*v = Vec3{}
		return
	}
	*v = Vec3{x.Number("x"), x.Number("y"), x.Number("z")}
}

// Converts the rotation to a Lua sm.quat. A zero Quat{} is sent as no rotation.
//
// Returns: a new Lua quat.
func (q Quat) IntoLua() atl.Value {
	if q == (Quat{}) {
		q.W = 1
	}
	return atl.Cached("sm.quat.new").Call(q.X, q.Y, q.Z, q.W)
}

// Reads a Lua sm.quat into the rotation. Called for you when the game returns one.
//
// Parameters:
//   - x: the Lua quat; nil gives a zero Quat{}.
func (q *Quat) FromLua(x atl.Value) {
	if x.IsNil() {
		*q = Quat{}
		return
	}
	*q = Quat{x.Number("x"), x.Number("y"), x.Number("z"), x.Number("w")}
}

// Converts the color to a Lua sm.color. Called for you when a Color is passed to the game.
//
// Returns: a new Lua color.
func (c Color) IntoLua() atl.Value { return atl.Cached("sm.color.new").Call(c.R, c.G, c.B, c.A) }

// Reads a Lua sm.color into the color. Called for you when the game returns one.
//
// Parameters:
//   - x: the Lua color; nil gives a zero Color{}.
func (c *Color) FromLua(x atl.Value) {
	if x.IsNil() {
		*c = Color{}
		return
	}
	*c = Color{x.Number("r"), x.Number("g"), x.Number("b"), x.Number("a")}
}

// Converts the uuid to a Lua sm.uuid. Called for you when a Uuid is passed to the game.
//
// Returns: a new Lua uuid.
func (u Uuid) IntoLua() atl.Value { return atl.Cached("sm.uuid.new").Call(u.String()) }

// Reads a Lua sm.uuid into the uuid. Called for you when the game returns one.
//
// Parameters:
//   - x: the Lua uuid; nil gives the nil uuid.
func (u *Uuid) FromLua(x atl.Value) {
	if x.IsNil() {
		*u = Uuid{}
		return
	}
	*u = ParseUuid(x.String())
}

// Writes the vector to a network message as its three components.
//
// Parameters:
//   - w: the message being written.
func (v Vec3) WireEncode(w *wire.Writer) { wire.Encode(w, [3]float64{v.X, v.Y, v.Z}) }

// Reads a vector written by WireEncode.
//
// Parameters:
//   - r: the message being read.
func (v *Vec3) WireDecode(r *wire.Reader) {
	var c [3]float64
	wire.Decode(r, &c)
	*v = Vec3{c[0], c[1], c[2]}
}

// Identifies the Vec3 layout in message schemas, so both sides can check they agree.
//
// Returns: the schema hash.
func (Vec3) WireSchema() uint32 { return wire.Fnv("vec3") }

// Writes the rotation to a network message as its four components.
//
// Parameters:
//   - w: the message being written.
func (q Quat) WireEncode(w *wire.Writer) { wire.Encode(w, [4]float64{q.X, q.Y, q.Z, q.W}) }

// Reads a rotation written by WireEncode.
//
// Parameters:
//   - r: the message being read.
func (q *Quat) WireDecode(r *wire.Reader) {
	var c [4]float64
	wire.Decode(r, &c)
	*q = Quat{c[0], c[1], c[2], c[3]}
}

// Identifies the Quat layout in message schemas, so both sides can check they agree.
//
// Returns: the schema hash.
func (Quat) WireSchema() uint32 { return wire.Fnv("quat") }

// Writes the color to a network message as its four channels.
//
// Parameters:
//   - w: the message being written.
func (c Color) WireEncode(w *wire.Writer) { wire.Encode(w, [4]float64{c.R, c.G, c.B, c.A}) }

// Reads a color written by WireEncode.
//
// Parameters:
//   - r: the message being read.
func (c *Color) WireDecode(r *wire.Reader) {
	var ch [4]float64
	wire.Decode(r, &ch)
	*c = Color{ch[0], ch[1], ch[2], ch[3]}
}

// Identifies the Color layout in message schemas, so both sides can check they agree.
//
// Returns: the schema hash.
func (Color) WireSchema() uint32 { return wire.Fnv("color") }

// Writes the uuid to a network message as its 36-character text.
//
// Parameters:
//   - w: the message being written.
func (u Uuid) WireEncode(w *wire.Writer) { w.Bytes([]byte(u.String())) }

// Reads a uuid written by WireEncode.
//
// Parameters:
//   - r: the message being read.
func (u *Uuid) WireDecode(r *wire.Reader) {
	*u = ParseUuid(string(r.Bytes(36)))
}

// Identifies the Uuid layout in message schemas, so both sides can check they agree.
//
// Returns: the schema hash.
func (Uuid) WireSchema() uint32 { return wire.Fnv("uuid") }
