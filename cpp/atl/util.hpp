// sm.util and sm.noise: interpolation, hashing, UTF-8 helpers and noise functions.

#pragma once

#include "sm.hpp"

namespace sm::util {

/// Smooth Hermite step from 0 at edge0 to 1 at edge1. See also sm::lerp and sm::clamp.
inline double smoothstep(double edge0, double edge1, double x) {
    double t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
    return t * t * (3 - 2 * t);
}
/// Like smoothstep, with zero first and second derivatives at the edges.
inline double smootherstep(double edge0, double edge1, double x) {
    double t = clamp((x - edge0) / (edge1 - edge0), 0, 1);
    return t * t * t * (t * (t * 6 - 15) + 10);
}
/// x mod n, always in 0..n-1 (unlike C's %).
inline int positiveModulo(int x, int n) { return ((x % n) + n) % n; }
/// Quadratic Bezier interpolation of scalars at t (0..1).
inline double bezier2(double c0, double c1, double c2, double t) {
    double u = 1 - t;
    return u * u * c0 + 2 * u * t * c1 + t * t * c2;
}
/// Cubic Bezier interpolation of scalars at t (0..1).
inline double bezier3(double c0, double c1, double c2, double c3, double t) {
    double u = 1 - t;
    return u * u * u * c0 + 3 * u * u * t * c1 + 3 * u * t * t * c2 + t * t * t * c3;
}

/// An easing curve by name ("easeInOutQuad", "easeOutBounce", ...) at progress p (0..1).
inline double easing(StringView curve, double p) { return ATL_GLOBAL("sm.util.easing").call<double>(curve, p); }

/// A rotation from two perpendicular axes.
inline Quat axesToQuat(Vec3 xAxis, Vec3 yAxis) { return ATL_GLOBAL("sm.util.axesToQuat").call<Quat>(xAxis, yAxis); }

/// The engine's hash of any values, stable across clients.
template <class... A> int hash(const A &...values) { return ATL_GLOBAL("sm.util.hash").call<int>(values...); }
/// An approximation of the point with the smallest total distance to `points`.
inline Vec3 geometricMedian(const Vector<Vec3> &points, Optional<Vec3> initialGuess = atl::none,
                            Optional<int> iterations = atl::none) {
    return ATL_GLOBAL("sm.util.geometricMedian").call<Vec3>(points, initialGuess, iterations);
}

/// Length of UTF-8 text in characters, not bytes.
inline int utf8Length(StringView s) { return ATL_GLOBAL("sm.util.utf8StringLength").call<int>(s); }
/// UTF-8 text cut to at most maxChars characters.
inline String utf8Clamp(StringView s, int maxChars) { return ATL_GLOBAL("sm.util.clampUtf8String").call<String>(s, maxChars); }

} // namespace sm::util

namespace sm::noise {

/// 2D Perlin noise.
inline double perlin(double x, double y, int seed) { return ATL_GLOBAL("sm.noise.perlinNoise2d").call<double>(x, y, seed); }
/// 2D Perlin noise summed over several octaves.
inline double octave(double x, double y, int octaves, int seed) {
    return ATL_GLOBAL("sm.noise.octaveNoise2d").call<double>(x, y, octaves, seed);
}
/// 1D, 2D and 3D simplex noise.
inline double simplex(double x) { return ATL_GLOBAL("sm.noise.simplexNoise1d").call<double>(x); }
inline double simplex(double x, double y) { return ATL_GLOBAL("sm.noise.simplexNoise2d").call<double>(x, y); }
inline double simplex(double x, double y, double z) { return ATL_GLOBAL("sm.noise.simplexNoise3d").call<double>(x, y, z); }
/// Deterministic integer and float noise per point: the same inputs give the same output.
inline int intNoise(double x, double y, int seed) { return ATL_GLOBAL("sm.noise.intNoise2d").call<int>(x, y, seed); }
inline double floatNoise(double x, double y, int seed) { return ATL_GLOBAL("sm.noise.floatNoise2d").call<double>(x, y, seed); }

/// A random number between a and b.
inline double randomRange(double a, double b) { return ATL_GLOBAL("sm.noise.randomRange").call<double>(a, b); }
/// A random number from a normal distribution.
inline double randomNormal(double mean, double deviation) {
    return ATL_GLOBAL("sm.noise.randomNormalDistribution").call<double>(mean, deviation);
}
/// A direction randomly spread within `degrees` of `direction`.
inline Vec3 gunSpread(Vec3 direction, double degrees) { return ATL_GLOBAL("sm.noise.gunSpread").call<Vec3>(direction, degrees); }

} // namespace sm::noise
