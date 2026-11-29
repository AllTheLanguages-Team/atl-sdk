// Math helpers and the value types Vec3, Quat, Color and Uuid. Their math runs in WASM.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "value.hpp"

namespace sm {

using atl::String;
using atl::StringView;
/// Square root.
inline double sqrt(double x) { return __builtin_sqrt(x); }
/// Absolute value.
inline double abs(double x) { return __builtin_fabs(x); }
/// Trigonometry and pow, computed by Lua's math library.
inline double sin(double x) { return ATL_GLOBAL("math.sin").call<double>(x); }
inline double cos(double x) { return ATL_GLOBAL("math.cos").call<double>(x); }
inline double tan(double x) { return ATL_GLOBAL("math.tan").call<double>(x); }
inline double asin(double x) { return ATL_GLOBAL("math.asin").call<double>(x); }
inline double acos(double x) { return ATL_GLOBAL("math.acos").call<double>(x); }
inline double atan2(double y, double x) { return ATL_GLOBAL("math.atan2").call<double>(y, x); }
inline double pow(double x, double y) { return ATL_GLOBAL("math.pow").call<double>(x, y); }
/// Rounds down / up to a whole number.
inline double floor(double x) { return __builtin_floor(x); }
inline double ceil(double x) { return __builtin_ceil(x); }
/// Pi.
inline constexpr double PI = 3.14159265358979323846;
/// Degrees to radians: 90 * sm::DEG.
inline constexpr double DEG = PI / 180.0;
/// x limited to the range lo..hi.
inline double clamp(double x, double lo, double hi) { return x < lo ? lo : (x > hi ? hi : x); }
/// Linear interpolation from a (t = 0) to b (t = 1).
inline double lerp(double a, double b, double t) { return a + (b - a) * t; }

/// A 3D vector (sm.vec3). Plain value type; arithmetic happens in WASM.
struct Vec3 {
    double x = 0, y = 0, z = 0;

    /// The zero vector.
    constexpr Vec3() = default;
    /// A vector from its components.
    constexpr Vec3(double x, double y, double z) : x(x), y(y), z(z) {}
    /// (0, 0, 0) and (1, 1, 1).
    static constexpr Vec3 zero() { return {0, 0, 0}; }
    static constexpr Vec3 one() { return {1, 1, 1}; }

    /// Component-wise arithmetic, and scaling by a number.
    constexpr Vec3 operator+(Vec3 o) const { return {x + o.x, y + o.y, z + o.z}; }
    constexpr Vec3 operator-(Vec3 o) const { return {x - o.x, y - o.y, z - o.z}; }
    constexpr Vec3 operator*(Vec3 o) const { return {x * o.x, y * o.y, z * o.z}; }
    constexpr Vec3 operator/(Vec3 o) const { return {x / o.x, y / o.y, z / o.z}; }
    constexpr Vec3 operator*(double s) const { return {x * s, y * s, z * s}; }
    constexpr Vec3 operator/(double s) const { return {x / s, y / s, z / s}; }
    constexpr Vec3 operator-() const { return {-x, -y, -z}; }
    friend constexpr Vec3 operator*(double s, Vec3 v) { return v * s; }
    Vec3 &operator+=(Vec3 o) { return *this = *this + o; }
    Vec3 &operator-=(Vec3 o) { return *this = *this - o; }
    Vec3 &operator*=(double s) { return *this = *this * s; }
    Vec3 &operator/=(double s) { return *this = *this / s; }
    /// Exact equality of all components.
    constexpr bool operator==(Vec3 o) const { return x == o.x && y == o.y && z == o.z; }

    /// Dot product.
    constexpr double dot(Vec3 o) const { return x * o.x + y * o.y + z * o.z; }
    /// Cross product.
    constexpr Vec3 cross(Vec3 o) const { return {y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x}; }
    /// Squared length (cheaper than length()).
    constexpr double length2() const { return dot(*this); }
    /// Length.
    double length() const { return sqrt(length2()); }
    /// Distance to another point.
    double distance(Vec3 o) const { return (*this - o).length(); }
    /// Unit vector in the same direction; a zero vector stays zero.
    Vec3 normalize() const {
        double l = length();
        return l > 0 ? *this / l : Vec3{};
    }
    /// Squared distance to another point.
    constexpr double distance2(Vec3 o) const { return (*this - o).length2(); }
    /// Unit vector in the same direction, or `fallback` for a zero vector.
    Vec3 safeNormalize(Vec3 fallback) const {
        double l = length();
        return l > 0 ? *this / l : fallback;
    }
    /// Linear interpolation towards `to`.
    constexpr Vec3 lerp(Vec3 to, double t) const { return *this + (to - *this) * t; }
    /// True when the two vectors are within eps of each other.
    bool fuzzyEquals(Vec3 o, double eps = 1e-6) const { return (*this - o).length2() <= eps * eps; }

    /// Component-wise absolute value, floor and ceil.
    Vec3 abs() const { return {sm::abs(x), sm::abs(y), sm::abs(z)}; }
    Vec3 floor() const { return {sm::floor(x), sm::floor(y), sm::floor(z)}; }
    Vec3 ceil() const { return {sm::ceil(x), sm::ceil(y), sm::ceil(z)}; }
    /// Component-wise minimum and maximum.
    constexpr Vec3 min(Vec3 o) const { return {x < o.x ? x : o.x, y < o.y ? y : o.y, z < o.z ? z : o.z}; }
    constexpr Vec3 max(Vec3 o) const { return {x > o.x ? x : o.x, y > o.y ? y : o.y, z > o.z ? z : o.z}; }
    /// This vector rotated `radians` around `axis` (same convention as Quat::angleAxis).
    Vec3 rotate(double radians, Vec3 axis) const;
    /// Rotation around a world axis.
    Vec3 rotateX(double radians) const { return rotate(radians, {1, 0, 0}); }
    Vec3 rotateY(double radians) const { return rotate(radians, {0, 1, 0}); }
    Vec3 rotateZ(double radians) const { return rotate(radians, {0, 0, 1}); }
    /// The axis-aligned unit vector closest to this direction.
    Vec3 closestAxis() const {
        Vec3 a = abs();
        if (a.x >= a.y && a.x >= a.z) return {x < 0 ? -1.0 : 1.0, 0, 0};
        if (a.y >= a.z) return {0, y < 0 ? -1.0 : 1.0, 0};
        return {0, 0, z < 0 ? -1.0 : 1.0};
    }

    /// Point on a quadratic Bezier curve at t (0..1).
    static constexpr Vec3 bezier2(Vec3 c0, Vec3 c1, Vec3 c2, double t) {
        double u = 1 - t;
        return c0 * (u * u) + c1 * (2 * u * t) + c2 * (t * t);
    }
    /// Point on a cubic Bezier curve at t (0..1).
    static constexpr Vec3 bezier3(Vec3 c0, Vec3 c1, Vec3 c2, Vec3 c3, double t) {
        double u = 1 - t;
        return c0 * (u * u * u) + c1 * (3 * u * u * t) + c2 * (3 * u * t * t) + c3 * (t * t * t);
    }
};

/// A rotation quaternion (sm.quat). Plain value type; w = 1 is no rotation.
struct Quat {
    double x = 0, y = 0, z = 0, w = 1;

    /// The identity rotation.
    constexpr Quat() = default;
    /// A quaternion from its components.
    constexpr Quat(double x, double y, double z, double w) : x(x), y(y), z(z), w(w) {}
    /// No rotation.
    static constexpr Quat identity() { return {}; }

    /// A rotation of `radians` around `axis`.
    static Quat angleAxis(double radians, Vec3 axis) {
        Vec3 a = axis.normalize();
        double s = sin(radians * 0.5);
        return {a.x * s, a.y * s, a.z * s, cos(radians * 0.5)};
    }
    /// A rotation from Euler angles in degrees (sm.quat.fromEuler).
    static Quat fromEuler(Vec3 degrees);
    /// A rotation facing `at` with `up` as up (sm.quat.lookRotation).
    static Quat lookRotation(Vec3 at, Vec3 up);
    /// The shortest rotation taking direction `from` to direction `to` (sm.vec3.getRotation).
    static Quat fromTo(Vec3 from, Vec3 to) {
        Vec3 a = from.normalize(), b = to.normalize();
        double d = a.dot(b);
        if (d < -0.999999) {
            Vec3 axis = Vec3{1, 0, 0}.cross(a);
            if (axis.length2() < 1e-12) axis = Vec3{0, 1, 0}.cross(a);
            return angleAxis(PI, axis);
        }
        Vec3 c = a.cross(b);
        return Quat{c.x, c.y, c.z, 1 + d}.normalize();
    }
    /// Fixed 90 and 180 degree rotations (sm.quat.rotX90() and so on).
    static constexpr double HALF_SQRT2 = 0.70710678118654752440;
    static constexpr Quat rotX90() { return {HALF_SQRT2, 0, 0, HALF_SQRT2}; }
    static constexpr Quat rotY90() { return {0, HALF_SQRT2, 0, HALF_SQRT2}; }
    static constexpr Quat rotZ90() { return {0, 0, HALF_SQRT2, HALF_SQRT2}; }
    static constexpr Quat rotNegX90() { return {-HALF_SQRT2, 0, 0, HALF_SQRT2}; }
    static constexpr Quat rotNegY90() { return {0, -HALF_SQRT2, 0, HALF_SQRT2}; }
    static constexpr Quat rotNegZ90() { return {0, 0, -HALF_SQRT2, HALF_SQRT2}; }
    static constexpr Quat rotX180() { return {1, 0, 0, 0}; }
    static constexpr Quat rotY180() { return {0, 1, 0, 0}; }
    static constexpr Quat rotZ180() { return {0, 0, 1, 0}; }
    /// The rotated forward, up and right directions (Quat:getAt/getUp/getRight).
    Vec3 at() const;
    Vec3 up() const;
    Vec3 right() const;
    /// Snapped to the nearest 90 degree steps.
    Quat round90() const;
    /// Normalized, or `fallback` if the quaternion has zero length.
    Quat safeNormalize(Quat fallback) const {
        double n = sqrt(x * x + y * y + z * z + w * w);
        return n > 0 ? Quat{x / n, y / n, z / n, w / n} : fallback;
    }

    /// Combines rotations: (a * b) applies b, then a.
    constexpr Quat operator*(Quat o) const {
        return {w * o.x + x * o.w + y * o.z - z * o.y, w * o.y - x * o.z + y * o.w + z * o.x,
                w * o.z + x * o.y - y * o.x + z * o.w, w * o.w - x * o.x - y * o.y - z * o.z};
    }
    /// Rotates a vector.
    constexpr Vec3 operator*(Vec3 v) const {
        Vec3 q{x, y, z};
        Vec3 t = q.cross(v) * 2.0;
        return v + t * w + q.cross(t);
    }
    /// Exact equality of all components.
    constexpr bool operator==(Quat o) const { return x == o.x && y == o.y && z == o.z && w == o.w; }

    /// The opposite rotation.
    constexpr Quat inverse() const {
        double n = x * x + y * y + z * z + w * w;
        return {-x / n, -y / n, -z / n, w / n};
    }
    /// Unit length; a zero quaternion becomes the identity.
    Quat normalize() const {
        double n = sqrt(x * x + y * y + z * z + w * w);
        return n > 0 ? Quat{x / n, y / n, z / n, w / n} : identity();
    }
    /// Spherical interpolation towards `to` along the shortest path.
    Quat slerp(Quat to, double t) const {
        double d = x * to.x + y * to.y + z * to.z + w * to.w;
        if (d < 0) {
            to = {-to.x, -to.y, -to.z, -to.w};
            d = -d;
        }
        if (d > 0.9995) return Quat{lerp(x, to.x, t), lerp(y, to.y, t), lerp(z, to.z, t), lerp(w, to.w, t)}.normalize();
        double theta = acos(d);
        double s = sin(theta);
        double a = sin((1 - t) * theta) / s, b = sin(t * theta) / s;
        return {x * a + to.x * b, y * a + to.y * b, z * a + to.z * b, w * a + to.w * b};
    }
};

/// An RGBA color (sm.color) with channels from 0 to 1. Defaults to white.
struct Color {
    double r = 1, g = 1, b = 1, a = 1;

    /// White.
    constexpr Color() = default;
    /// A color from its channels.
    constexpr Color(double r, double g, double b, double a = 1) : r(r), g(g), b(b), a(a) {}
    /// A color from 0xRRGGBB, e.g. Color::rgb(0x4a90d9).
    static constexpr Color rgb(uint32_t hex) {
        return {((hex >> 16) & 0xff) / 255.0, ((hex >> 8) & 0xff) / 255.0, (hex & 0xff) / 255.0, 1};
    }
    /// A color from 0xRRGGBBAA.
    static constexpr Color rgba(uint32_t hex) {
        return {((hex >> 24) & 0xff) / 255.0, ((hex >> 16) & 0xff) / 255.0, ((hex >> 8) & 0xff) / 255.0,
                (hex & 0xff) / 255.0};
    }
    /// A color from "#rrggbb", "rrggbb", "#rrggbbaa" or "rrggbbaa".
    static constexpr Color hex(StringView s) {
        if (!s.empty() && s[0] == '#') s = s.substr(1);
        uint32_t v = 0;
        for (char c : s) {
            uint32_t d = (c >= '0' && c <= '9') ? c - '0' : (c >= 'a' && c <= 'f') ? c - 'a' + 10 : (c >= 'A' && c <= 'F') ? c - 'A' + 10 : 0;
            v = v * 16 + d;
        }
        return s.size() >= 8 ? rgba(v) : rgb(v);
    }
    /// Linear interpolation towards `to`.
    constexpr Color lerp(Color to, double t) const {
        return {sm::lerp(r, to.r, t), sm::lerp(g, to.g, t), sm::lerp(b, to.b, t), sm::lerp(a, to.a, t)};
    }
    /// Exact equality of all channels.
    constexpr bool operator==(Color o) const { return r == o.r && g == o.g && b == o.b && a == o.a; }

    /// "rrggbbaa", as Color:getHexStr().
    String hexString() const {
        const char *digits = "0123456789abcdef";
        char out[8];
        double ch[4] = {r, g, b, a};
        for (int i = 0; i < 4; i++) {
            int v = static_cast<int>(clamp(ch[i], 0, 1) * 255 + 0.5);
            out[i * 2] = digits[v >> 4];
            out[i * 2 + 1] = digits[v & 15];
        }
        return String(out, 8);
    }
    /// "#rrggbb", the color tag used in chat and GUI text.
    String tag() const { return String("#") + hexString().view().substr(0, 6); }
    /// The engine's GUI color string, as Color:getGuiColorStr().
    String guiString() const;
    /// 0xRRGGBBAA, as Color:getUintRgba().
    uint32_t uintRgba() const {
        double ch[4] = {r, g, b, a};
        uint32_t v = 0;
        for (double c : ch) v = (v << 8) | static_cast<uint32_t>(clamp(c, 0, 1) * 255 + 0.5);
        return v;
    }
};

/// A uuid (sm.uuid), stored as its 36-character text.
struct Uuid {
    char text[37] = "00000000-0000-0000-0000-000000000000";

    /// The nil uuid (all zeros).
    constexpr Uuid() = default;
    /// Parses the text form; missing characters become '0'.
    constexpr Uuid(const char *s) : Uuid(StringView(s)) {}
    constexpr Uuid(StringView s) {
        for (size_t i = 0; i < 36; i++) text[i] = i < s.size() ? s[i] : '0';
        text[36] = 0;
    }
    /// A random uuid.
    static Uuid random();
    /// A version 5 uuid: the same `name` in the same `ns` always gives the same uuid.
    static Uuid named(const Uuid &ns, StringView name);
    /// The nil uuid.
    static constexpr Uuid nil() { return {}; }

    /// True for the nil uuid.
    bool isNil() const { return *this == Uuid(); }
    /// The 36-character text.
    StringView view() const { return {text, 36}; }
    /// Compares the text.
    constexpr bool operator==(const Uuid &o) const {
        for (int i = 0; i < 36; i++)
            if (text[i] != o.text[i]) return false;
        return true;
    }
};

/// Text forms for format() and logging.
inline String toString(Vec3 v) { return atl::format("({}, {}, {})", v.x, v.y, v.z); }
inline String toString(Quat q) { return atl::format("({}, {}, {}, {})", q.x, q.y, q.z, q.w); }
inline String toString(Color c) { return c.hexString(); }
inline String toString(const Uuid &u) { return String(u.view()); }

} // namespace sm

namespace atl {

/// Conversions to and from the game's Lua vec3, quat, color and uuid userdata.
template <> struct Convert<sm::Vec3> {
    static detail::Arg toArg(sm::Vec3 v) {
        return detail::ownedArg(ATL_GLOBAL("sm.vec3.new").call(v.x, v.y, v.z).release());
    }
    static sm::Vec3 from(const Value &v) {
        if (v.isNil()) return {};
        return {v.number("x"), v.number("y"), v.number("z")};
    }
};
template <> struct Convert<sm::Quat> {
    static detail::Arg toArg(sm::Quat q) {
        return detail::ownedArg(ATL_GLOBAL("sm.quat.new").call(q.x, q.y, q.z, q.w).release());
    }
    static sm::Quat from(const Value &v) {
        if (v.isNil()) return {};
        return {v.number("x"), v.number("y"), v.number("z"), v.number("w")};
    }
};
template <> struct Convert<sm::Color> {
    static detail::Arg toArg(sm::Color c) {
        return detail::ownedArg(ATL_GLOBAL("sm.color.new").call(c.r, c.g, c.b, c.a).release());
    }
    static sm::Color from(const Value &v) {
        if (v.isNil()) return {};
        return {v.number("r"), v.number("g"), v.number("b"), v.number("a")};
    }
};
template <> struct Convert<sm::Uuid> {
    static detail::Arg toArg(const sm::Uuid &u) {
        return detail::ownedArg(ATL_GLOBAL("sm.uuid.new").call(u.view()).release());
    }
    static sm::Uuid from(const Value &v) {
        if (v.isNil()) return {};
        String s = v.toString();
        return sm::Uuid(s.view());
    }
};

} // namespace atl

namespace sm {
inline Quat Quat::fromEuler(Vec3 degrees) { return ATL_GLOBAL("sm.quat.fromEuler").call<Quat>(degrees); }
inline Quat Quat::lookRotation(Vec3 at, Vec3 up) { return ATL_GLOBAL("sm.quat.lookRotation").call<Quat>(at, up); }
inline Vec3 Quat::at() const { return atl::Value::from(*this).method<Vec3>("getAt"); }
inline Vec3 Quat::up() const { return atl::Value::from(*this).method<Vec3>("getUp"); }
inline Vec3 Quat::right() const { return atl::Value::from(*this).method<Vec3>("getRight"); }
inline Quat Quat::round90() const { return ATL_GLOBAL("sm.quat.round90").call<Quat>(*this); }
inline Vec3 Vec3::rotate(double radians, Vec3 axis) const { return Quat::angleAxis(radians, axis) * *this; }
inline String Color::guiString() const { return atl::Value::from(*this).method<String>("getGuiColorStr"); }
inline Uuid Uuid::random() { return ATL_GLOBAL("sm.uuid.generateRandom").call<Uuid>(); }
inline Uuid Uuid::named(const Uuid &ns, StringView name) {
    return ATL_GLOBAL("sm.uuid.generateNamed").call<Uuid>(ns, name);
}
} // namespace sm
