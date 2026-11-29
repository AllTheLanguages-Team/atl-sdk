// sm.debugDraw: draws shapes in the world for debugging (dev mode only).
// Copyright (c) 2026 The ATL Team.

#pragma once

#include "sm.hpp"

namespace sm::debugDraw {

/// Persistent shapes, identified by `name`. Drawing again under a name replaces the shape.
/// An arrow from `from` to `to`.
inline void arrow(StringView name, Vec3 from, Vec3 to, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.addArrow").call<void>(name, from, to, color);
}
/// A sphere.
inline void sphere(StringView name, Vec3 center, double radius = 0.25, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.addSphere").call<void>(name, center, radius, color);
}
/// An axis-aligned box from `min` to `max` (world space).
inline void aabb(StringView name, Vec3 min, Vec3 max, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.addAabb").call<void>(name, min, max, color);
}
/// A box with local extents `min`..`max`, placed at `position`/`rotation`.
inline void box(StringView name, Vec3 min, Vec3 max, Vec3 position, Quat rotation = {}, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.addBox").call<void>(name, min, max, position, rotation, color);
}
/// Text at a world position.
inline void text(StringView name, StringView text, Vec3 position, Optional<Color> color = atl::none, double scale = 1) {
    ATL_GLOBAL("sm.debugDraw.addText").call<void>(name, text, position, false, scale, color);
}
/// XYZ axes at a transform.
inline void transform(StringView name, Vec3 origin, Quat rotation, double scale = 1) {
    ATL_GLOBAL("sm.debugDraw.addTransform").call<void>(name, origin, rotation, scale);
}

/// Removes a named shape, whatever kind it was.
inline void remove(StringView name) {
    static const char *const removers[] = {"sm.debugDraw.removeArrow", "sm.debugDraw.removeSphere",
                                           "sm.debugDraw.removeBox", "sm.debugDraw.removeText",
                                           "sm.debugDraw.removeTransform"};
    for (const char *fn : removers) (void)Value::global(fn).tryCall(name);
}
/// Removes everything, or only what `name` identifies.
inline void clear(Optional<String> name = atl::none) { ATL_GLOBAL("sm.debugDraw.clear").call<void>(name); }

/// Temporary shapes that disappear after `seconds`.
inline void flashArrow(Vec3 from, Vec3 to, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashArrow").call<void>(from, to, color, seconds);
}
inline void flashSphere(Vec3 center, double radius = 0.25, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashSphere").call<void>(center, radius, color, seconds);
}
inline void flashAabb(Vec3 min, Vec3 max, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashAabb").call<void>(min, max, color, seconds);
}
inline void flashBox(Vec3 min, Vec3 max, Vec3 position, Quat rotation = {}, Optional<Color> color = atl::none,
                     double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashBox").call<void>(min, max, position, rotation, color, seconds);
}
inline void flashText(StringView text, Vec3 position, Optional<Color> color = atl::none, double scale = 1, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashText").call<void>(text, position, false, scale, color, seconds);
}

/// The top-down (map) view: drawn for one frame, or flashed for `seconds`.
namespace topDown {
inline void arrow(Vec3 from, Vec3 to, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.drawArrowTopDown").call<void>(from, to, color);
}
inline void box(Vec3 min, Vec3 max, Vec3 position, Quat rotation = {}, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.drawBoxTopDown").call<void>(min, max, position, rotation, color);
}
inline void circle(Vec3 center, double radius = 0.25, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.drawCircleTopDown").call<void>(center, radius, color);
}
inline void rect(Vec3 min, Vec3 max, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.drawRectTopDown").call<void>(min, max, color);
}
inline void sphere(Vec3 center, double radius = 0.25, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.debugDraw.drawSphereTopDown").call<void>(center, radius, color);
}
inline void flashArrow(Vec3 from, Vec3 to, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashArrowTopDown").call<void>(from, to, color, seconds);
}
inline void flashBox(Vec3 min, Vec3 max, Vec3 position, Quat rotation = {}, Optional<Color> color = atl::none,
                     double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashBoxTopDown").call<void>(min, max, position, rotation, color, seconds);
}
inline void flashCircle(Vec3 center, double radius = 0.25, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashCircleTopDown").call<void>(center, radius, color, seconds);
}
inline void flashRect(Vec3 min, Vec3 max, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashRectTopDown").call<void>(min, max, color, seconds);
}
inline void flashSphere(Vec3 center, double radius = 0.25, Optional<Color> color = atl::none, double seconds = 1) {
    ATL_GLOBAL("sm.debugDraw.flashSphereTopDown").call<void>(center, radius, color, seconds);
}
} // namespace topDown

} // namespace sm::debugDraw
