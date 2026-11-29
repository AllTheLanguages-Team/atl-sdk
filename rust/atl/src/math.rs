// Math helpers and the value types Vec3, Quat, Color and Uuid. Their math runs in WASM.
// Copyright (c) 2026 The ATL Team.

use alloc::string::String;
use core::fmt;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::value::{Arg, FromLua, IntoLua, Value};
use crate::wire::{fnv, Codec, Reader, Writer};

/// The C math functions compiler-builtins provides on wasm32.
#[cfg(target_arch = "wasm32")]
mod libm {
    extern "C" {
        pub fn sqrt(x: f64) -> f64;
        pub fn floor(x: f64) -> f64;
    }
}

/// The square root of a number.
///
/// # Arguments
/// * `x` - the number; must not be negative.
///
/// # Returns
/// Its square root.
#[inline]
pub fn sqrt(x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { libm::sqrt(x) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Newton's method, for host builds only.
        if x <= 0.0 || x.is_nan() {
            return if x == 0.0 { x } else { f64::NAN };
        }
        let mut r = if x > 1.0 { x / 2.0 } else { 1.0 };
        for _ in 0..64 {
            r = 0.5 * (r + x / r);
        }
        r
    }
}

/// The absolute value of a number: the number without its sign.
///
/// # Arguments
/// * `x` - the number.
///
/// # Returns
/// `x` if it's positive, otherwise -x.
#[inline]
pub fn abs(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & !(1u64 << 63))
}

/// Rounds a number down to a whole number.
///
/// # Arguments
/// * `x` - the number.
///
/// # Returns
/// The largest whole number not greater than `x`.
#[inline]
pub fn floor(x: f64) -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { libm::floor(x) }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let t = x as i64 as f64;
        if t > x {
            t - 1.0
        } else {
            t
        }
    }
}

/// Rounds a number up to a whole number.
///
/// # Arguments
/// * `x` - the number.
///
/// # Returns
/// The smallest whole number not less than `x`.
#[inline]
pub fn ceil(x: f64) -> f64 {
    -floor(-x)
}

/// The sine of an angle, computed by Lua's math library.
///
/// # Arguments
/// * `x` - the angle, in radians.
///
/// # Returns
/// The sine, from -1 to 1.
pub fn sin(x: f64) -> f64 {
    crate::global!("math.sin").call((x,))
}

/// The cosine of an angle, computed by Lua's math library.
///
/// # Arguments
/// * `x` - the angle, in radians.
///
/// # Returns
/// The cosine, from -1 to 1.
pub fn cos(x: f64) -> f64 {
    crate::global!("math.cos").call((x,))
}

/// The tangent of an angle, computed by Lua's math library.
///
/// # Arguments
/// * `x` - the angle, in radians.
///
/// # Returns
/// The tangent.
pub fn tan(x: f64) -> f64 {
    crate::global!("math.tan").call((x,))
}

/// The angle whose sine is a number.
///
/// # Arguments
/// * `x` - the sine, from -1 to 1.
///
/// # Returns
/// The angle, in radians.
pub fn asin(x: f64) -> f64 {
    crate::global!("math.asin").call((x,))
}

/// The angle whose cosine is a number.
///
/// # Arguments
/// * `x` - the cosine, from -1 to 1.
///
/// # Returns
/// The angle, in radians.
pub fn acos(x: f64) -> f64 {
    crate::global!("math.acos").call((x,))
}

/// The angle of the point (x, y) from the x axis, in the correct quadrant.
///
/// # Arguments
/// * `y` - the point's y coordinate.
/// * `x` - the point's x coordinate.
///
/// # Returns
/// The angle, in radians, from -pi to pi.
pub fn atan2(y: f64, x: f64) -> f64 {
    crate::global!("math.atan2").call((y, x))
}

/// A number raised to a power.
///
/// # Arguments
/// * `x` - the base.
/// * `y` - the exponent.
///
/// # Returns
/// `x` to the power of `y`.
pub fn pow(x: f64, y: f64) -> f64 {
    crate::global!("math.pow").call((x, y))
}
/// Pi.
pub const PI: f64 = core::f64::consts::PI;
/// Degrees to radians: 90.0 * DEG.
pub const DEG: f64 = PI / 180.0;

/// Limits a number to a range.
///
/// # Arguments
/// * `x` - the number.
/// * `lo` - the lowest allowed value.
/// * `hi` - the highest allowed value.
///
/// # Returns
/// `x`, or the nearest limit if it's outside the range.
#[inline]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Blends between two numbers.
///
/// # Arguments
/// * `a` - the value at t = 0.
/// * `b` - the value at t = 1.
/// * `t` - how far to blend, usually from 0 to 1.
///
/// # Returns
/// The blended value.
#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Numbers: whole numbers print without a fraction, anything else through Lua's tostring,
/// so the output matches what a Lua mod would print.
pub struct LuaNumber(pub f64);
impl fmt::Display for LuaNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = self.0;
        if v == (v as i64) as f64 && v < 1e15 && v > -1e15 {
            write!(f, "{}", v as i64)
        } else {
            f.write_str(&Value::from(&v).to_lua_string())
        }
    }
}

/// A 3D vector (Lua's sm.vec3), used for positions, directions, velocities and sizes. A plain value
/// type: its math runs in WASM without calling the game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Shorthand for Vec3::new().
///
/// # Arguments
/// * `x` - the x component.
/// * `y` - the y component.
/// * `z` - the z component.
///
/// # Returns
/// The vector.
pub const fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    /// A vector from its components.
    ///
    /// # Arguments
    /// * `x` - the x component.
    /// * `y` - the y component.
    /// * `z` - the z component.
    ///
    /// # Returns
    /// The vector.
    pub const fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }
    /// (0, 0, 0).
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    /// (1, 1, 1).
    pub const ONE: Vec3 = Vec3::new(1.0, 1.0, 1.0);

    /// The dot product: how much two directions point the same way.
    ///
    /// # Arguments
    /// * `o` - the other vector.
    ///
    /// # Returns
    /// The dot product; for unit vectors, 1 if they're the same, 0 if perpendicular, -1 if opposite.
    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    /// The cross product: a vector perpendicular to both.
    ///
    /// # Arguments
    /// * `o` - the other vector.
    ///
    /// # Returns
    /// The cross product.
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    /// The squared length, cheaper than length(); good for comparing lengths.
    ///
    /// # Returns
    /// The squared length.
    pub fn length2(self) -> f64 {
        self.dot(self)
    }

    /// The vector's length.
    ///
    /// # Returns
    /// The length.
    pub fn length(self) -> f64 {
        sqrt(self.length2())
    }

    /// The distance between two points.
    ///
    /// # Arguments
    /// * `o` - the other point.
    ///
    /// # Returns
    /// The distance.
    pub fn distance(self, o: Vec3) -> f64 {
        (self - o).length()
    }

    /// The squared distance between two points, cheaper than distance(); good for comparing distances.
    ///
    /// # Arguments
    /// * `o` - the other point.
    ///
    /// # Returns
    /// The squared distance.
    pub fn distance2(self, o: Vec3) -> f64 {
        (self - o).length2()
    }

    /// The vector scaled to length 1, keeping its direction. A zero vector stays zero.
    ///
    /// # Returns
    /// The unit vector.
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l > 0.0 {
            self / l
        } else {
            Vec3::ZERO
        }
    }

    /// The vector scaled to length 1, or a fallback if it has no length.
    ///
    /// # Arguments
    /// * `fallback` - what to return for a zero vector.
    ///
    /// # Returns
    /// The unit vector, or `fallback`.
    pub fn safe_normalize(self, fallback: Vec3) -> Vec3 {
        let l = self.length();
        if l > 0.0 {
            self / l
        } else {
            fallback
        }
    }

    /// Blends toward another vector.
    ///
    /// # Arguments
    /// * `to` - the vector at t = 1.
    /// * `t` - how far to blend, usually from 0 to 1.
    ///
    /// # Returns
    /// The blended vector.
    pub fn lerp(self, to: Vec3, t: f64) -> Vec3 {
        self + (to - self) * t
    }

    /// Whether two vectors are equal within a small tolerance.
    ///
    /// # Arguments
    /// * `o` - the other vector.
    /// * `eps` - the largest allowed distance between them.
    ///
    /// # Returns
    /// True if they're within `eps` of each other.
    pub fn fuzzy_equals(self, o: Vec3, eps: f64) -> bool {
        (self - o).length2() <= eps * eps
    }

    /// The vector with every component made positive.
    ///
    /// # Returns
    /// The absolute vector.
    pub fn abs(self) -> Vec3 {
        Vec3::new(abs(self.x), abs(self.y), abs(self.z))
    }

    /// The vector with every component rounded down.
    ///
    /// # Returns
    /// The rounded vector.
    pub fn floor(self) -> Vec3 {
        Vec3::new(floor(self.x), floor(self.y), floor(self.z))
    }

    /// The vector with every component rounded up.
    ///
    /// # Returns
    /// The rounded vector.
    pub fn ceil(self) -> Vec3 {
        Vec3::new(ceil(self.x), ceil(self.y), ceil(self.z))
    }

    /// The smaller of each pair of components.
    ///
    /// # Arguments
    /// * `o` - the other vector.
    ///
    /// # Returns
    /// The component-wise minimum.
    pub fn min(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    /// The larger of each pair of components.
    ///
    /// # Arguments
    /// * `o` - the other vector.
    ///
    /// # Returns
    /// The component-wise maximum.
    pub fn max(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }

    /// The vector rotated around an axis.
    ///
    /// # Arguments
    /// * `radians` - the angle to rotate, in radians.
    /// * `axis` - the axis to rotate around.
    ///
    /// # Returns
    /// The rotated vector.
    pub fn rotate(self, radians: f64, axis: Vec3) -> Vec3 {
        Quat::angle_axis(radians, axis) * self
    }

    /// The vector rotated around the x axis.
    ///
    /// # Arguments
    /// * `radians` - the angle, in radians.
    ///
    /// # Returns
    /// The rotated vector.
    pub fn rotate_x(self, radians: f64) -> Vec3 {
        self.rotate(radians, Vec3::new(1.0, 0.0, 0.0))
    }

    /// The vector rotated around the y axis.
    ///
    /// # Arguments
    /// * `radians` - the angle, in radians.
    ///
    /// # Returns
    /// The rotated vector.
    pub fn rotate_y(self, radians: f64) -> Vec3 {
        self.rotate(radians, Vec3::new(0.0, 1.0, 0.0))
    }

    /// The vector rotated around the z axis.
    ///
    /// # Arguments
    /// * `radians` - the angle, in radians.
    ///
    /// # Returns
    /// The rotated vector.
    pub fn rotate_z(self, radians: f64) -> Vec3 {
        self.rotate(radians, Vec3::new(0.0, 0.0, 1.0))
    }

    /// The axis direction closest to this vector, such as (0, 0, 1) or (-1, 0, 0).
    ///
    /// # Returns
    /// The unit axis vector.
    pub fn closest_axis(self) -> Vec3 {
        let a = self.abs();
        let sign = |v: f64| if v < 0.0 { -1.0 } else { 1.0 };
        if a.x >= a.y && a.x >= a.z {
            Vec3::new(sign(self.x), 0.0, 0.0)
        } else if a.y >= a.z {
            Vec3::new(0.0, sign(self.y), 0.0)
        } else {
            Vec3::new(0.0, 0.0, sign(self.z))
        }
    }

    /// A point on a quadratic Bezier curve through three points.
    ///
    /// # Arguments
    /// * `c0` - the start point.
    /// * `c1` - the control point that bends the curve.
    /// * `c2` - the end point.
    /// * `t` - how far along the curve, from 0 to 1.
    ///
    /// # Returns
    /// The point.
    pub fn bezier2(c0: Vec3, c1: Vec3, c2: Vec3, t: f64) -> Vec3 {
        let u = 1.0 - t;
        c0 * (u * u) + c1 * (2.0 * u * t) + c2 * (t * t)
    }

    /// A point on a cubic Bezier curve through four points.
    ///
    /// # Arguments
    /// * `c0` - the start point.
    /// * `c1` - the first control point.
    /// * `c2` - the second control point.
    /// * `c3` - the end point.
    /// * `t` - how far along the curve, from 0 to 1.
    ///
    /// # Returns
    /// The point.
    pub fn bezier3(c0: Vec3, c1: Vec3, c2: Vec3, c3: Vec3, t: f64) -> Vec3 {
        let u = 1.0 - t;
        c0 * (u * u * u) + c1 * (3.0 * u * u * t) + c2 * (3.0 * u * t * t) + c3 * (t * t * t)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
/// Component-wise product.
impl Mul for Vec3 {
    type Output = Vec3;
    fn mul(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
/// Component-wise quotient.
impl Div for Vec3 {
    type Output = Vec3;
    fn div(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x / o.x, self.y / o.y, self.z / o.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f64) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}
impl Div<f64> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f64) -> Vec3 {
        Vec3::new(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}
impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, s: f64) {
        *self = *self * s;
    }
}
impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, s: f64) {
        *self = *self / s;
    }
}

/// A rotation (Lua's sm.quat), stored as a quaternion. The default value is no rotation. Multiply
/// two to combine rotations, or multiply a Vec3 to rotate it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

/// The identity rotation.
impl Default for Quat {
    fn default() -> Self {
        Quat::IDENTITY
    }
}

const HALF_SQRT2: f64 = core::f64::consts::FRAC_1_SQRT_2;

impl Quat {
    /// A quaternion from its components. Most code builds rotations with from_euler() or angle_axis()
    /// instead.
    ///
    /// # Arguments
    /// * `x` - the x component.
    /// * `y` - the y component.
    /// * `z` - the z component.
    /// * `w` - the w component.
    ///
    /// # Returns
    /// The quaternion.
    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Quat {
        Quat { x, y, z, w }
    }
    /// No rotation.
    pub const IDENTITY: Quat = Quat::new(0.0, 0.0, 0.0, 1.0);
    /// Fixed 90 and 180 degree rotations (sm.quat.rotX90() and so on).
    pub const ROT_X90: Quat = Quat::new(HALF_SQRT2, 0.0, 0.0, HALF_SQRT2);
    pub const ROT_Y90: Quat = Quat::new(0.0, HALF_SQRT2, 0.0, HALF_SQRT2);
    pub const ROT_Z90: Quat = Quat::new(0.0, 0.0, HALF_SQRT2, HALF_SQRT2);
    pub const ROT_NEG_X90: Quat = Quat::new(-HALF_SQRT2, 0.0, 0.0, HALF_SQRT2);
    pub const ROT_NEG_Y90: Quat = Quat::new(0.0, -HALF_SQRT2, 0.0, HALF_SQRT2);
    pub const ROT_NEG_Z90: Quat = Quat::new(0.0, 0.0, -HALF_SQRT2, HALF_SQRT2);
    pub const ROT_X180: Quat = Quat::new(1.0, 0.0, 0.0, 0.0);
    pub const ROT_Y180: Quat = Quat::new(0.0, 1.0, 0.0, 0.0);
    pub const ROT_Z180: Quat = Quat::new(0.0, 0.0, 1.0, 0.0);

    /// A rotation around an axis.
    ///
    /// # Arguments
    /// * `radians` - the angle, in radians.
    /// * `axis` - the axis to rotate around.
    ///
    /// # Returns
    /// The rotation.
    pub fn angle_axis(radians: f64, axis: Vec3) -> Quat {
        let a = axis.normalize();
        let s = sin(radians * 0.5);
        Quat::new(a.x * s, a.y * s, a.z * s, cos(radians * 0.5))
    }

    /// A rotation from angles around the x, y and z axes.
    ///
    /// # Arguments
    /// * `degrees` - the angles around each axis, in degrees.
    ///
    /// # Returns
    /// The rotation.
    pub fn from_euler(degrees: Vec3) -> Quat {
        crate::global!("sm.quat.fromEuler").call((degrees,))
    }

    /// The rotation that makes something face a direction.
    ///
    /// # Arguments
    /// * `at` - the direction to face.
    /// * `up` - which way should be up.
    ///
    /// # Returns
    /// The rotation.
    pub fn look_rotation(at: Vec3, up: Vec3) -> Quat {
        crate::global!("sm.quat.lookRotation").call((at, up))
    }

    /// The smallest rotation that turns one direction into another.
    ///
    /// # Arguments
    /// * `from` - the starting direction.
    /// * `to` - the direction to turn to.
    ///
    /// # Returns
    /// The rotation.
    pub fn from_to(from: Vec3, to: Vec3) -> Quat {
        let a = from.normalize();
        let b = to.normalize();
        let d = a.dot(b);
        if d < -0.999999 {
            let mut axis = Vec3::new(1.0, 0.0, 0.0).cross(a);
            if axis.length2() < 1e-12 {
                axis = Vec3::new(0.0, 1.0, 0.0).cross(a);
            }
            return Quat::angle_axis(PI, axis);
        }
        let c = a.cross(b);
        Quat::new(c.x, c.y, c.z, 1.0 + d).normalize()
    }

    /// The direction forward points after this rotation.
    ///
    /// # Returns
    /// The rotated forward direction.
    pub fn at(self) -> Vec3 {
        Value::from(&self).method("getAt", ())
    }

    /// The direction up points after this rotation.
    ///
    /// # Returns
    /// The rotated up direction.
    pub fn up(self) -> Vec3 {
        Value::from(&self).method("getUp", ())
    }

    /// The direction right points after this rotation.
    ///
    /// # Returns
    /// The rotated right direction.
    pub fn right(self) -> Vec3 {
        Value::from(&self).method("getRight", ())
    }

    /// The rotation snapped to the nearest 90 degree steps, as when placing a part.
    ///
    /// # Returns
    /// The snapped rotation.
    pub fn round90(self) -> Quat {
        crate::global!("sm.quat.round90").call((self,))
    }

    /// The quaternion scaled to length 1, or a fallback if it has no length.
    ///
    /// # Arguments
    /// * `fallback` - what to return for a zero quaternion.
    ///
    /// # Returns
    /// The normalized rotation, or `fallback`.
    pub fn safe_normalize(self, fallback: Quat) -> Quat {
        let n = sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w);
        if n > 0.0 {
            Quat::new(self.x / n, self.y / n, self.z / n, self.w / n)
        } else {
            fallback
        }
    }

    /// The quaternion scaled to length 1. A zero quaternion becomes the identity.
    ///
    /// # Returns
    /// The normalized rotation.
    pub fn normalize(self) -> Quat {
        self.safe_normalize(Quat::IDENTITY)
    }

    /// The opposite rotation, which undoes this one.
    ///
    /// # Returns
    /// The inverse.
    pub fn inverse(self) -> Quat {
        let n = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        Quat::new(-self.x / n, -self.y / n, -self.z / n, self.w / n)
    }

    /// Blends smoothly toward another rotation, along the shortest path.
    ///
    /// # Arguments
    /// * `to` - the rotation at t = 1.
    /// * `t` - how far to blend, from 0 to 1.
    ///
    /// # Returns
    /// The blended rotation.
    pub fn slerp(self, mut to: Quat, t: f64) -> Quat {
        let mut d = self.x * to.x + self.y * to.y + self.z * to.z + self.w * to.w;
        if d < 0.0 {
            to = Quat::new(-to.x, -to.y, -to.z, -to.w);
            d = -d;
        }
        if d > 0.9995 {
            return Quat::new(lerp(self.x, to.x, t), lerp(self.y, to.y, t), lerp(self.z, to.z, t), lerp(self.w, to.w, t))
                .normalize();
        }
        let theta = acos(d);
        let s = sin(theta);
        let a = sin((1.0 - t) * theta) / s;
        let b = sin(t * theta) / s;
        Quat::new(self.x * a + to.x * b, self.y * a + to.y * b, self.z * a + to.z * b, self.w * a + to.w * b)
    }
}

/// Combines rotations: (a * b) applies b, then a.
impl Mul for Quat {
    type Output = Quat;
    fn mul(self, o: Quat) -> Quat {
        let Quat { x, y, z, w } = self;
        Quat::new(
            w * o.x + x * o.w + y * o.z - z * o.y,
            w * o.y - x * o.z + y * o.w + z * o.x,
            w * o.z + x * o.y - y * o.x + z * o.w,
            w * o.w - x * o.x - y * o.y - z * o.z,
        )
    }
}
/// Rotates a vector.
impl Mul<Vec3> for Quat {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        let q = Vec3::new(self.x, self.y, self.z);
        let t = q.cross(v) * 2.0;
        v + t * self.w + q.cross(t)
    }
}

/// A color (Lua's sm.color) with red, green, blue and alpha channels from 0 to 1. The default is
/// white.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

/// White.
impl Default for Color {
    fn default() -> Self {
        Color::WHITE
    }
}

impl Color {
    /// A color from its channels, each from 0 to 1.
    ///
    /// # Arguments
    /// * `r` - red.
    /// * `g` - green.
    /// * `b` - blue.
    /// * `a` - alpha: 1 is opaque.
    ///
    /// # Returns
    /// The color.
    pub const fn new(r: f64, g: f64, b: f64, a: f64) -> Color {
        Color { r, g, b, a }
    }
    /// Opaque white.
    pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);

    /// A color from a 0xRRGGBB number, for example `Color::rgb(0x4a90d9)`.
    ///
    /// # Arguments
    /// * `hex` - the color as 0xRRGGBB.
    ///
    /// # Returns
    /// The color, fully opaque.
    pub const fn rgb(hex: u32) -> Color {
        Color::new(
            ((hex >> 16) & 0xff) as f64 / 255.0,
            ((hex >> 8) & 0xff) as f64 / 255.0,
            (hex & 0xff) as f64 / 255.0,
            1.0,
        )
    }

    /// A color from a 0xRRGGBBAA number.
    ///
    /// # Arguments
    /// * `hex` - the color, with alpha in the lowest byte.
    ///
    /// # Returns
    /// The color.
    pub const fn rgba(hex: u32) -> Color {
        Color::new(
            ((hex >> 24) & 0xff) as f64 / 255.0,
            ((hex >> 16) & 0xff) as f64 / 255.0,
            ((hex >> 8) & 0xff) as f64 / 255.0,
            (hex & 0xff) as f64 / 255.0,
        )
    }

    /// A color from hex text: "#rrggbb", "rrggbb", "#rrggbbaa" or "rrggbbaa".
    ///
    /// # Arguments
    /// * `s` - "#rrggbb", "rrggbb", "#rrggbbaa" or "rrggbbaa". Invalid digits count as 0.
    ///
    /// # Returns
    /// The color.
    pub fn hex(s: &str) -> Color {
        let s = s.strip_prefix('#').unwrap_or(s);
        let mut v: u32 = 0;
        for c in s.bytes() {
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => 0,
            };
            v = v.wrapping_mul(16).wrapping_add(d as u32);
        }
        if s.len() >= 8 {
            Color::rgba(v)
        } else {
            Color::rgb(v)
        }
    }

    /// Blends toward another color.
    ///
    /// # Arguments
    /// * `to` - the color at t = 1.
    /// * `t` - how far to blend, from 0 to 1.
    ///
    /// # Returns
    /// The blended color.
    pub fn lerp(self, to: Color, t: f64) -> Color {
        Color::new(lerp(self.r, to.r, t), lerp(self.g, to.g, t), lerp(self.b, to.b, t), lerp(self.a, to.a, t))
    }

    /// The color as hex text.
    ///
    /// # Returns
    /// "rrggbbaa".
    pub fn hex_string(self) -> String {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(8);
        for ch in [self.r, self.g, self.b, self.a] {
            let v = (clamp(ch, 0.0, 1.0) * 255.0 + 0.5) as usize;
            out.push(DIGITS[v >> 4] as char);
            out.push(DIGITS[v & 15] as char);
        }
        out
    }

    /// The color as a color tag for chat and GUI text: text after it is drawn in this color.
    ///
    /// # Returns
    /// "#rrggbb".
    pub fn tag(self) -> String {
        let mut s = String::from("#");
        s.push_str(&self.hex_string()[..6]);
        s
    }

    /// The color in the format GUI widgets take.
    ///
    /// # Returns
    /// The game's GUI color string.
    pub fn gui_string(self) -> String {
        Value::from(&self).method("getGuiColorStr", ())
    }

    /// The color as a 0xRRGGBBAA number.
    ///
    /// # Returns
    /// The number.
    pub fn uint_rgba(self) -> u32 {
        let mut v = 0u32;
        for c in [self.r, self.g, self.b, self.a] {
            v = (v << 8) | (clamp(c, 0.0, 1.0) * 255.0 + 0.5) as u32;
        }
        v
    }
}

/// A uuid (Lua's sm.uuid), the id of an item, shape, character or anything else defined in JSON.
/// Stored as its 36-character text.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uuid {
    text: [u8; 36],
}

/// The nil uuid.
impl Default for Uuid {
    fn default() -> Self {
        Uuid::NIL
    }
}

impl Uuid {
    /// The nil uuid (all zeros).
    pub const NIL: Uuid = Uuid::new("00000000-0000-0000-0000-000000000000");

    /// Reads a uuid from its text form. Usable in constants.
    ///
    /// # Arguments
    /// * `s` - the uuid text, such as "8c7efc37-cd7c-4262-976e-39585f8527bf". Missing characters
    ///   count as 0.
    ///
    /// # Returns
    /// The uuid.
    pub const fn new(s: &str) -> Uuid {
        let b = s.as_bytes();
        let mut text = [b'0'; 36];
        let mut i = 0;
        while i < 36 {
            if i < b.len() {
                text[i] = b[i];
            }
            i += 1;
        }
        Uuid { text }
    }

    /// A new random uuid.
    ///
    /// # Returns
    /// The uuid.
    pub fn random() -> Uuid {
        crate::global!("sm.uuid.generateRandom").call(())
    }

    /// A uuid made from a name: the same name in the same namespace always gives the same uuid.
    ///
    /// # Arguments
    /// * `ns` - the namespace uuid.
    /// * `name` - any text; the same text in the same namespace always gives the same uuid.
    ///
    /// # Returns
    /// The uuid.
    pub fn named(ns: Uuid, name: &str) -> Uuid {
        crate::global!("sm.uuid.generateNamed").call((ns, name))
    }

    /// Whether this is the nil uuid.
    ///
    /// # Returns
    /// True if it's all zeros.
    pub fn is_nil(&self) -> bool {
        *self == Uuid::NIL
    }

    /// The uuid's text form, as used in JSON files.
    ///
    /// # Returns
    /// The 36-character text.
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.text).unwrap_or("00000000-0000-0000-0000-000000000000")
    }

    /// The uuid's text form as bytes.
    ///
    /// # Returns
    /// The 36 bytes of text.
    pub fn bytes(&self) -> &[u8; 36] {
        &self.text
    }
}

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", LuaNumber(self.x), LuaNumber(self.y), LuaNumber(self.z))
    }
}
impl fmt::Display for Quat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {}, {})", LuaNumber(self.x), LuaNumber(self.y), LuaNumber(self.z), LuaNumber(self.w))
    }
}
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex_string())
    }
}
impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl fmt::Debug for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Uuid({})", self.as_str())
    }
}

// Conversions to and from the game's Lua vec3, quat, color and uuid userdata.
impl IntoLua for Vec3 {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(crate::global!("sm.vec3.new").call((self.x, self.y, self.z)))
    }
}
impl FromLua for Vec3 {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            return Vec3::ZERO;
        }
        Vec3::new(v.number("x"), v.number("y"), v.number("z"))
    }
}
impl IntoLua for Quat {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(crate::global!("sm.quat.new").call((self.x, self.y, self.z, self.w)))
    }
}
impl FromLua for Quat {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            return Quat::IDENTITY;
        }
        Quat::new(v.number("x"), v.number("y"), v.number("z"), v.number("w"))
    }
}
impl IntoLua for Color {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(crate::global!("sm.color.new").call((self.r, self.g, self.b, self.a)))
    }
}
impl FromLua for Color {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            return Color::WHITE;
        }
        Color::new(v.number("r"), v.number("g"), v.number("b"), v.number("a"))
    }
}
impl IntoLua for Uuid {
    fn to_arg(&self) -> Arg<'_> {
        Arg::Owned(crate::global!("sm.uuid.new").call((self.as_str(),)))
    }
}
impl FromLua for Uuid {
    fn from_lua(v: &Value) -> Self {
        if v.is_nil() {
            return Uuid::NIL;
        }
        Uuid::new(&v.to_lua_string())
    }
}

// Wire encodings: Vec3, Quat and Color as their components; Uuid as its 36-character text.
impl Codec for Vec3 {
    fn write(&self, w: &mut Writer) {
        self.x.write(w);
        self.y.write(w);
        self.z.write(w);
    }
    fn read(r: &mut Reader) -> Self {
        Vec3::new(f64::read(r), f64::read(r), f64::read(r))
    }
    fn schema() -> u32 {
        fnv("vec3")
    }
}
impl Codec for Quat {
    fn write(&self, w: &mut Writer) {
        self.x.write(w);
        self.y.write(w);
        self.z.write(w);
        self.w.write(w);
    }
    fn read(r: &mut Reader) -> Self {
        Quat::new(f64::read(r), f64::read(r), f64::read(r), f64::read(r))
    }
    fn schema() -> u32 {
        fnv("quat")
    }
}
impl Codec for Color {
    fn write(&self, w: &mut Writer) {
        self.r.write(w);
        self.g.write(w);
        self.b.write(w);
        self.a.write(w);
    }
    fn read(r: &mut Reader) -> Self {
        Color::new(f64::read(r), f64::read(r), f64::read(r), f64::read(r))
    }
    fn schema() -> u32 {
        fnv("color")
    }
}
impl Codec for Uuid {
    fn write(&self, w: &mut Writer) {
        w.bytes(&self.text);
    }
    fn read(r: &mut Reader) -> Self {
        let mut text = [b'0'; 36];
        if !r.bytes_into(&mut text) {
            return Uuid::NIL;
        }
        Uuid { text }
    }
    fn schema() -> u32 {
        fnv("uuid")
    }
}
