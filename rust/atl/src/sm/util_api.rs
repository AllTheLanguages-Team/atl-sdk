// sm.util and sm.noise: interpolation, hashing, UTF-8 helpers and noise functions.

use super::*;

pub mod util {
    use super::*;

    /// Eases from 0 to 1 as `x` goes from `edge0` to `edge1`, with a gentle start and end. Values
    /// outside the edges give 0 or 1. See also sm::lerp and sm::clamp.
    ///
    /// # Arguments
    /// * `edge0` - where the curve starts rising.
    /// * `edge1` - where the curve reaches 1.
    /// * `x` - the input value.
    ///
    /// # Returns
    /// A value from 0 to 1.
    pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
        let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Like smoothstep(), with an even smoother start and end.
    ///
    /// # Arguments
    /// * `edge0` - where the curve starts rising.
    /// * `edge1` - where the curve reaches 1.
    /// * `x` - the input value.
    ///
    /// # Returns
    /// A value from 0 to 1.
    pub fn smootherstep(edge0: f64, edge1: f64, x: f64) -> f64 {
        let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    /// The remainder of `x` divided by `n`, always from 0 to n - 1, even for negative `x` (C's % can be
    /// negative).
    ///
    /// # Arguments
    /// * `x` - the number to divide.
    /// * `n` - the divisor; must be positive.
    ///
    /// # Returns
    /// A value from 0 to n - 1.
    pub fn positive_modulo(x: i32, n: i32) -> i32 {
        x.rem_euclid(n)
    }

    /// A point on a quadratic Bezier curve through three control values.
    ///
    /// # Arguments
    /// * `c0` - the value at the start.
    /// * `c1` - the control value that bends the curve.
    /// * `c2` - the value at the end.
    /// * `t` - how far along the curve, from 0 to 1.
    ///
    /// # Returns
    /// The curve's value at `t`.
    pub fn bezier2(c0: f64, c1: f64, c2: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        u * u * c0 + 2.0 * u * t * c1 + t * t * c2
    }

    /// A point on a cubic Bezier curve through four control values.
    ///
    /// # Arguments
    /// * `c0` - the value at the start.
    /// * `c1` - the first control value.
    /// * `c2` - the second control value.
    /// * `c3` - the value at the end.
    /// * `t` - how far along the curve, from 0 to 1.
    ///
    /// # Returns
    /// The curve's value at `t`.
    pub fn bezier3(c0: f64, c1: f64, c2: f64, c3: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        u * u * u * c0 + 3.0 * u * u * t * c1 + 3.0 * u * t * t * c2 + t * t * t * c3
    }

    /// Hashes any number of values with the game's hash, which gives the same result on every machine.
    ///
    /// # Arguments
    /// * `values` - the values to hash.
    ///
    /// # Returns
    /// The hash.
    pub fn hash(values: impl crate::Args) -> i32 {
        global!("sm.util.hash").call(values)
    }

    /// Applies one of the game's named easing curves to an animation's progress.
    ///
    /// # Arguments
    /// * `curve` - the curve's name, such as "linear", "easeInOutQuad" or "easeOutBounce".
    /// * `p` - the progress, from 0 to 1.
    ///
    /// # Returns
    /// The eased progress, usually from 0 to 1 (some curves overshoot).
    pub fn easing(curve: &str, p: f64) -> f64 {
        global!("sm.util.easing").call((curve, p))
    }

    /// Builds the rotation that turns the x and y axes into the given directions.
    ///
    /// # Arguments
    /// * `x_axis` - the direction the rotated x axis should point.
    /// * `y_axis` - the direction the rotated y axis should point; must be perpendicular to `x_axis`.
    ///
    /// # Returns
    /// The rotation.
    pub fn axes_to_quat(x_axis: Vec3, y_axis: Vec3) -> Quat {
        global!("sm.util.axesToQuat").call((x_axis, y_axis))
    }

    /// Finds roughly the point with the smallest total distance to all the given points.
    ///
    /// # Arguments
    /// * `points` - the points; at least one.
    /// * `initial_guess` - where to start searching. Pass None to start at the average point.
    /// * `iterations` - how many refinement steps to run. More is more accurate but slower.
    ///
    /// # Returns
    /// The median point.
    pub fn geometric_median(points: &[Vec3], initial_guess: Option<Vec3>, iterations: Option<i32>) -> Vec3 {
        global!("sm.util.geometricMedian").call((points, initial_guess, iterations))
    }

    /// The number of characters in UTF-8 text. Unlike a byte count, characters such as "e" with an
    /// accent count once.
    ///
    /// # Arguments
    /// * `s` - the UTF-8 text.
    ///
    /// # Returns
    /// The number of characters.
    pub fn utf8_length(s: &str) -> i32 {
        global!("sm.util.utf8StringLength").call((s,))
    }

    /// Cuts UTF-8 text to at most a number of characters, without splitting a character in half.
    ///
    /// # Arguments
    /// * `s` - the UTF-8 text.
    /// * `max_chars` - the most characters to keep.
    ///
    /// # Returns
    /// The shortened text.
    pub fn utf8_clamp(s: &str, max_chars: i32) -> String {
        global!("sm.util.clampUtf8String").call((s, max_chars))
    }
}
pub mod noise {
    use super::*;

    /// Smooth 2D Perlin noise, for example for terrain heights.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    /// * `seed` - changes the pattern; the same seed gives the same noise.
    ///
    /// # Returns
    /// The noise value, roughly from -1 to 1.
    pub fn perlin(x: f64, y: f64, seed: i32) -> f64 {
        global!("sm.noise.perlinNoise2d").call((x, y, seed))
    }

    /// 2D Perlin noise with several layers of finer detail added, for natural-looking terrain.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    /// * `octaves` - how many layers to add; more gives finer detail.
    /// * `seed` - changes the pattern; the same seed gives the same noise.
    ///
    /// # Returns
    /// The noise value.
    pub fn octave(x: f64, y: f64, octaves: i32, seed: i32) -> f64 {
        global!("sm.noise.octaveNoise2d").call((x, y, octaves, seed))
    }

    /// Smooth 1D simplex noise.
    ///
    /// # Arguments
    /// * `x` - the coordinate.
    ///
    /// # Returns
    /// The noise value, from -1 to 1.
    pub fn simplex1(x: f64) -> f64 {
        global!("sm.noise.simplexNoise1d").call((x,))
    }

    /// Smooth 2D simplex noise.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    ///
    /// # Returns
    /// The noise value, from -1 to 1.
    pub fn simplex2(x: f64, y: f64) -> f64 {
        global!("sm.noise.simplexNoise2d").call((x, y))
    }

    /// Smooth 3D simplex noise.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    /// * `z` - the z coordinate.
    ///
    /// # Returns
    /// The noise value, from -1 to 1.
    pub fn simplex3(x: f64, y: f64, z: f64) -> f64 {
        global!("sm.noise.simplexNoise3d").call((x, y, z))
    }

    /// A random-looking whole number for a point that's always the same for the same inputs, for
    /// example to decide what grows where.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    /// * `seed` - changes the result; the same seed gives the same numbers.
    ///
    /// # Returns
    /// The number.
    pub fn int_noise(x: f64, y: f64, seed: i32) -> i32 {
        global!("sm.noise.intNoise2d").call((x, y, seed))
    }

    /// Like int_noise(), but gives a decimal number.
    ///
    /// # Arguments
    /// * `x` - the x coordinate.
    /// * `y` - the y coordinate.
    /// * `seed` - changes the result; the same seed gives the same numbers.
    ///
    /// # Returns
    /// The number.
    pub fn float_noise(x: f64, y: f64, seed: i32) -> f64 {
        global!("sm.noise.floatNoise2d").call((x, y, seed))
    }

    /// A random number between two values. Different every call.
    ///
    /// # Arguments
    /// * `a` - the lowest possible value.
    /// * `b` - the highest possible value.
    ///
    /// # Returns
    /// The random number.
    pub fn random_range(a: f64, b: f64) -> f64 {
        global!("sm.noise.randomRange").call((a, b))
    }

    /// A random number from a bell curve: values near the mean are most likely.
    ///
    /// # Arguments
    /// * `mean` - the center of the curve.
    /// * `deviation` - how spread out the values are.
    ///
    /// # Returns
    /// The random number.
    pub fn random_normal(mean: f64, deviation: f64) -> f64 {
        global!("sm.noise.randomNormalDistribution").call((mean, deviation))
    }

    /// Randomly tilts a direction by up to a number of degrees, like the spread of a gun's shots.
    ///
    /// # Arguments
    /// * `direction` - the direction to aim.
    /// * `degrees` - the most the result may differ from `direction`.
    ///
    /// # Returns
    /// The spread direction.
    pub fn gun_spread(direction: Vec3, degrees: f64) -> Vec3 {
        global!("sm.noise.gunSpread").call((direction, degrees))
    }
}

