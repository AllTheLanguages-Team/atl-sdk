// Rendering and visual helpers: sm.render, sm.visualization, sm.debris,
// sm.particle, sm.cullSphereGroup, sm.builderGuide and sm.jsonGui.
// Copyright (c) 2026 The ATL Team.
#pragma once

#include "sm.hpp"

namespace sm {

/// Render setting overrides. Mostly [client]; each reset* restores the default.
namespace render {
/// The default settings, as tables of the matching set* arguments.
inline Value defaultFog() { return ATL_GLOBAL("sm.render.getDefaultFog").call(); }
inline Value defaultVolumetricFog() { return ATL_GLOBAL("sm.render.getDefaultVolumetricFog").call(); }
inline Value defaultGI() { return ATL_GLOBAL("sm.render.getDefaultGI").call(); }
inline Value defaultHorizonLight() { return ATL_GLOBAL("sm.render.getDefaultHorizonLight").call(); }
inline Value defaultCameraLight() { return ATL_GLOBAL("sm.render.getDefaultCameraLight").call(); }
inline Value defaultReflectionColor() { return ATL_GLOBAL("sm.render.getDefaultReflectionColor").call(); }
inline double defaultVoxelLODBoost() { return ATL_GLOBAL("sm.render.getDefaultVoxelLODBoost").call<double>(); }

/// The view distance.
inline double drawDistance() { return ATL_GLOBAL("sm.render.getDrawDistance").call<double>(); }
/// True when the camera is outdoors.
inline bool isOutdoor() { return ATL_GLOBAL("sm.render.isOutdoor").call<bool>(); }
/// The day/night lighting fraction.
inline double outdoorLighting() { return ATL_GLOBAL("sm.render.getOutdoorLighting").call<double>(); }
/// Overrides the day/night lighting fraction.
inline void setOutdoorLighting(double v) { ATL_GLOBAL("sm.render.setOutdoorLighting").call<void>(v); }
/// Turns the cinematic render mode on or off.
inline void setCinematic(bool cinematic) { ATL_GLOBAL("sm.render.setCinematic").call<void>(cinematic); }

/// A point in screen pixels.
struct ScreenPoint {
    double x = 0, y = 0;
};
/// Where `world` appears on a screen of `width` x `height` pixels.
inline ScreenPoint toScreen(Vec3 world, int width, int height) {
    auto r = ATL_GLOBAL("sm.render.getScreenCoordinatesFromWorldPosition").callAll(world, width, height);
    return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
}

/// Distance and height fog settings.
struct Fog {
    double startDistance = 0, endDistance = 0, falloff = 0;
    Color startColor, endColor;
    double verticalOpacity = 0, verticalFadeDistance = 0, verticalFalloff = 0, verticalStart = 0, verticalEnd = 0;
    Color verticalStartColor, verticalEndColor;
    double fadeDistance = 0;
};
/// Overrides the fog.
inline void setFog(const Fog &f) {
    ATL_GLOBAL("sm.render.setFog")
        .call<void>(f.startDistance, f.endDistance, f.falloff, f.startColor, f.endColor, f.verticalOpacity,
                    f.verticalFadeDistance, f.verticalFalloff, f.verticalStart, f.verticalEnd, f.verticalStartColor,
                    f.verticalEndColor, f.fadeDistance);
}
/// Restores the default fog.
inline void resetFog() { ATL_GLOBAL("sm.render.resetFog").call<void>(); }

/// Overrides the volumetric fog.
inline void setVolumetricFog(double min, double max, double loopSpeed, Vec3 scrollSpeed, Vec3 scale, double intensity) {
    ATL_GLOBAL("sm.render.setVolumetricFog").call<void>(min, max, loopSpeed, scrollSpeed, scale, intensity);
}
/// Restores the default volumetric fog.
inline void resetVolumetricFog() { ATL_GLOBAL("sm.render.resetVolumetricFog").call<void>(); }

/// Overrides the global illumination weight.
inline void setGI(double weight) { ATL_GLOBAL("sm.render.setGI").call<void>(weight); }
/// Restores the default global illumination.
inline void resetGI() { ATL_GLOBAL("sm.render.resetGI").call<void>(); }

/// Overrides the sky's horizon light.
inline void setHorizonLight(Color top, Color horizon, Color bottom, Vec3 direction, double startDistance,
                            double endDistance, double falloff) {
    ATL_GLOBAL("sm.render.setHorizonLight").call<void>(top, horizon, bottom, direction, startDistance, endDistance, falloff);
}
/// Restores the default horizon light.
inline void resetHorizonLight() { ATL_GLOBAL("sm.render.resetHorizonLight").call<void>(); }

/// The light that follows the camera, with optional far values.
struct CameraLight {
    double intensity = 0, range = 0;
    Color color;
    Optional<double> farIntensity, farRange;
    Optional<Color> farColor;
};
/// Overrides the camera light.
inline void setCameraLight(const CameraLight &l) {
    ATL_GLOBAL("sm.render.setCameraLight").call<void>(l.intensity, l.range, l.color, l.farIntensity, l.farRange, l.farColor);
}
/// Restores the default camera light.
inline void resetCameraLight() { ATL_GLOBAL("sm.render.resetCameraLight").call<void>(); }

/// Color grading: blends LUT texture `a` toward `b`.
inline void setLUT(StringView a, Optional<String> b = atl::none, Optional<double> blend = atl::none) {
    ATL_GLOBAL("sm.render.setLUT").call<void>(a, b, blend);
}
/// Restores the default color grading.
inline void resetLUT() { ATL_GLOBAL("sm.render.resetLUT").call<void>(); }

/// Overrides the reflection color of one level.
inline void setReflectionLevelColor(StringView level, double min, double max, double mul) {
    ATL_GLOBAL("sm.render.setReflectionLevelColor").call<void>(level, min, max, mul);
}
/// Restores every reflection color.
inline void resetAllReflectionColor() { ATL_GLOBAL("sm.render.resetAllReflectionColor").call<void>(); }

/// Overrides / restores the voxel terrain level-of-detail boost.
inline void setVoxelLODBoost(double boost) { ATL_GLOBAL("sm.render.setVoxelLODBoost").call<void>(boost); }
inline void resetVoxelLODBoost() { ATL_GLOBAL("sm.render.resetVoxelLODBoost").call<void>(); }

/// Cloud settings.
struct Clouds {
    double coverage = 0, height = 0, radius = 0, tallnessScale = 0, directionalLightMod = 0;
    Vec3 scroll, scrollRotation;
};
/// Overrides the clouds.
inline void setClouds(const Clouds &c) {
    ATL_GLOBAL("sm.render.setCloudSettings")
        .call<void>(c.coverage, c.height, c.radius, c.tallnessScale, c.directionalLightMod, c.scroll, c.scrollRotation);
}
} // namespace render

/// [client] A ghost of a blueprint in the world.
class BlueprintVisualization : public atl::Object {
public:
    ATL_OBJECT(BlueprintVisualization)

    /// Moves, rotates and scales the ghost.
    void setPosition(Vec3 p) const { call("setPosition", p); }
    void setRotation(Quat q) const { call("setRotation", q); }
    void setScale(Vec3 s) const { call("setScale", s); }
    /// How it's drawn, e.g. "valid" / "invalid".
    void setVisualizationColor(StringView color) const { call("setVisualizationColor", color); }
    /// For builder guides: call when the guided creation changes.
    void updateBuilderGuide() const { call("updateBuilderGuide"); }
    /// Removes the ghost.
    void destroy() const { call("destroy"); }
};

/// [client] The placement visualizations the game draws for the local player.
namespace visualization {
/// A ghost of the blueprint file at `path`.
inline BlueprintVisualization createBlueprint(StringView path) {
    return ATL_GLOBAL("sm.visualization.createBlueprint").call<BlueprintVisualization>(path);
}
/// A ghost of a blueprint table.
inline BlueprintVisualization createBlueprint(const Value &blueprint) {
    return ATL_GLOBAL("sm.visualization.createBlueprint").call<BlueprintVisualization>(blueprint);
}
/// Shows how to build blueprint `path` on the creation rooted at `shape`.
inline BlueprintVisualization createBuilderGuide(StringView path, const Shape &shape, bool ignoreBlockUuid = false,
                                                 Optional<String> completeEffect = atl::none,
                                                 Optional<String> completeEffectAtBase = atl::none) {
    return ATL_GLOBAL("sm.visualization.createBuilderGuide")
        .call<BlueprintVisualization>(path, shape, ignoreBlockUuid, completeEffect, completeEffectAtBase);
}
/// Draws a builder-guide connection line.
inline void drawLine(Vec3 from, Vec3 to, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.visualization.drawLine").call<void>(from, to, color);
}

/// The shape the local player is placing.
struct ShapePlacement {
    bool isLegal = false;
    Uuid shapeUuid;
    Vec3 worldPosition;
    Quat worldRotation;
};
/// Reads the current shape placement ghost.
inline ShapePlacement shapePlacement() {
    Value t = ATL_GLOBAL("sm.visualization.getShapePlacementVisualization").call();
    if (t.isNil()) return {};
    return {t.get<bool>("isLegal"), t.get<Uuid>("shapeUuid"), t.get<Vec3>("worldPosition"), t.get<Quat>("worldRotation")};
}
/// A block ghost at `position` in the world.
inline void setBlockVisualization(Vec3 position, bool illegal = false) {
    ATL_GLOBAL("sm.visualization.setBlockVisualization").call<void>(position, illegal);
}
/// A block ghost at `position` on a Lift, Shape or Joint.
template <class On> void setBlockVisualization(Vec3 position, bool illegal, const On &on) {
    ATL_GLOBAL("sm.visualization.setBlockVisualization").call<void>(position, illegal, on);
}

/// The creation (lift) visualization: which bodies it shows, and whether it's visible and valid.
inline void setCreationBodies(const Vector<Body> &bodies) {
    ATL_GLOBAL("sm.visualization.setCreationBodies").call<void>(bodies);
}
inline void setCreationVisible(bool visible) { ATL_GLOBAL("sm.visualization.setCreationVisible").call<void>(visible); }
inline void setCreationValid(bool valid, Optional<bool> lift = atl::none) {
    ATL_GLOBAL("sm.visualization.setCreationValid").call<void>(valid, lift);
}
/// Free placement: position and rotation are set by you instead of by the lift.
inline void setCreationFreePlacement(bool on) { ATL_GLOBAL("sm.visualization.setCreationFreePlacement").call<void>(on); }
inline void setCreationFreePlacementPosition(Vec3 p) {
    ATL_GLOBAL("sm.visualization.setCreationFreePlacementPosition").call<void>(p);
}
inline void setCreationFreePlacementRotation(int index) {
    ATL_GLOBAL("sm.visualization.setCreationFreePlacementRotation").call<void>(index);
}
/// The lift ghost's visibility, validity, position and level.
inline void setLiftVisible(bool visible) { ATL_GLOBAL("sm.visualization.setLiftVisible").call<void>(visible); }
inline void setLiftValid(bool valid) { ATL_GLOBAL("sm.visualization.setLiftValid").call<void>(valid); }
inline void setLiftPosition(Vec3 p) { ATL_GLOBAL("sm.visualization.setLiftPosition").call<void>(p); }
inline void setLiftLevel(int level) { ATL_GLOBAL("sm.visualization.setLiftLevel").call<void>(level); }
} // namespace visualization

/// [client] Visual-only physics debris.
namespace debris {
/// Optional debris settings.
struct Options {
    Optional<Vec3> velocity, angularVelocity;
    Optional<Color> color;
    Optional<double> timeToLive, gravity, friction, linearDamping, angularDamping, time;
};
/// A falling copy of shape `uuid` that collides with the world but that nothing collides with.
inline void create(const Uuid &uuid, Vec3 position, Quat rotation, const Options &o = {}) {
    ATL_GLOBAL("sm.debris.createDebris")
        .call<void>(uuid, position, rotation, o.velocity, o.angularVelocity, o.color, o.timeToLive, o.gravity,
                    o.friction, o.linearDamping, o.angularDamping, o.time);
}
/// Black hole settings.
struct BlackHole {
    Optional<double> radius, force;
    /// Makes it a line segment from the position to here.
    Optional<Vec3> position2;
    Optional<double> wanderForce, dissolveRadius, timeToLive;
    Optional<int> channel;
};
/// Pulls nearby debris toward `position`.
inline void createBlackHole(Vec3 position, const BlackHole &b = {}) {
    ATL_GLOBAL("sm.debris.createBlackHole")
        .call<void>(position, b.radius, b.force, b.position2, b.wanderForce, b.dissolveRadius, b.timeToLive, b.channel);
}
} // namespace debris

namespace particle {
/// [client] Spawns a particle effect by name.
inline void create(StringView name, Vec3 position, Quat rotation = {}, Optional<Color> color = atl::none) {
    ATL_GLOBAL("sm.particle.createParticle").call<void>(name, position, rotation, color);
}
} // namespace particle

/// Tracks which of many spheres (by id) are near a moving point.
class CullSphereGroup : public atl::Object {
public:
    ATL_OBJECT(CullSphereGroup)

    /// Adds a sphere. Duplicate ids are ignored.
    void addSphere(int id, Vec3 position, double radius) const { call("addSphere", id, position, radius); }
    /// Removes a sphere.
    void removeSphere(int id) const { call("removeSphere", id); }
    /// Ids of the spheres that left and entered.
    struct Delta {
        Vector<int> removed, added;
    };
    /// Spheres that left `outerRadius` / entered `innerRadius` since the last call.
    Delta delta(Vec3 position, double innerRadius, double outerRadius) const {
        auto r = v_.methodAll("getDelta", position, innerRadius, outerRadius);
        return {r.size() > 0 ? r[0].as<Vector<int>>() : Vector<int>(), r.size() > 1 ? r[1].as<Vector<int>>() : Vector<int>()};
    }
    /// Ids of every sphere overlapping a sphere at `position`.
    Vector<int> overlaps(Vec3 position, double radius) const { return call<Vector<int>>("getOverlaps", position, radius); }
    /// Leaves every active sphere, returning their ids.
    Vector<int> leave() const { return call<Vector<int>>("leave"); }
};

namespace cullSphereGroups {
/// A new empty group.
inline CullSphereGroup create() { return ATL_GLOBAL("sm.cullSphereGroup.newCullSphereGroup").call<CullSphereGroup>(); }
} // namespace cullSphereGroups

/// Compares a creation against a blueprint, stage by stage.
class BuilderGuide : public atl::Object {
public:
    ATL_OBJECT(BuilderGuide)

    /// The guide's id.
    int id() const { return call<int>("getId"); }
    /// The stage being built.
    int currentStageIndex() const { return call<int>("getCurrentStageIndex"); }
    /// True when every stage is built.
    bool isComplete() const { return call<bool>("isComplete"); }
    /// Rechecks the creation; call whenever it changes.
    void update() const { call("update"); }
    /// Destroys the guide.
    void destroy() const { call("destroy"); }
    /// What remains to be built in the current stage.
    struct Stage {
        int blocksLeft = 0, partsLeft = 0, jointsLeft = 0, connectionsLeft = 0;
    };
    /// Reads the current stage's progress.
    Stage stageInfo() const {
        Value t = call<Value>("getStageInfo");
        if (t.isNil()) return {};
        return {static_cast<int>(t.number("blocksLeft")), static_cast<int>(t.number("partsLeft")),
                static_cast<int>(t.number("jointsLeft")), static_cast<int>(t.number("connectionsLeft"))};
    }
    /// Counts of mismatches against the blueprint.
    struct Errors {
        int blocks = 0, parts = 0, joints = 0, connections = 0, connectionsReversed = 0;
    };
    /// Reads the recorded mismatches (needs recordErrors).
    Errors errorInfo() const {
        Value t = call<Value>("getErrorInfo");
        if (t.isNil()) return {};
        return {static_cast<int>(t.number("blocks")), static_cast<int>(t.number("parts")),
                static_cast<int>(t.number("joints")), static_cast<int>(t.number("connections")),
                static_cast<int>(t.number("connectionsReversed"))};
    }
};

namespace builderGuides {
/// Creates a guide comparing the creation at `root` with a blueprint.
inline BuilderGuide create(StringView blueprintPath, const Shape &root, bool ignoreBlockUuid = false,
                           bool recordErrors = false, bool allowExtraBlocks = false) {
    return ATL_GLOBAL("sm.builderGuide.createBuilderGuide")
        .call<BuilderGuide>(blueprintPath, root, ignoreBlockUuid, recordErrors, allowExtraBlocks);
}
} // namespace builderGuides

/// A widget of a JsonGui. All [client].
class JsonWidget : public atl::Object {
public:
    ATL_OBJECT(JsonWidget)

    /// Shows or hides the widget.
    void setVisible(bool visible) const { call("setVisible", visible); }
    /// Moves the widget (in 720p units) without changing its JSON.
    void setPosition(int x, int y) const { call("setPosition", x, y); }
    /// Shows an item preview.
    void setPreview(const Uuid &item) const { call("setPreview", item); }
    /// Shows a blueprint preview by path.
    void setBlueprintPreview(StringView blueprintPath) const { call("setPreview", blueprintPath); }
    /// Removes the preview.
    void clearPreview() const { call("setPreview"); }
    /// Reads / writes a string stored on the widget.
    String userString(StringView key) const { return call<String>("getUserString", key); }
    void setUserString(StringView key, StringView value) const { call("setUserString", key, value); }
    /// An effect attached to the widget.
    Effect effect(StringView name) const { return call<Effect>("getEffect", name); }
    /// Starts / stops an effect attached to the widget.
    void startEffect(StringView name) const { call("startEffect", name); }
    void stopEffect(StringView name, bool immediate = false) const { call("stopEffect", name, immediate); }
    /// Whether an attached effect is playing / has finished.
    bool isEffectPlaying(StringView name) const { return call<bool>("isEffectPlaying", name); }
    bool isEffectDone(StringView name) const { return call<bool>("isEffectDone", name); }
};

/// A GUI built from a table "DOM" (see the game's JsonGui docs) instead of a .layout file.
class JsonGui : public atl::Object {
public:
    ATL_OBJECT(JsonGui)

    /// Re-renders from `dom`; `forceProperties` re-applies unchanged properties too.
    void render(const Value &dom, bool forceProperties = false) const { call("render", dom, forceProperties); }
    /// A widget by name.
    JsonWidget widget(StringView name) const { return call<JsonWidget>("getWidget", name); }
    /// A position in 720p units.
    struct Position {
        double left = 0, top = 0;
    };
    /// A widget's position on screen.
    Position widgetAbsolutePosition(StringView name) const {
        auto r = v_.methodAll("getWidgetAbsolutePosition", name);
        return {r.size() > 0 ? r[0].toNumber() : 0, r.size() > 1 ? r[1].toNumber() : 0};
    }
    /// True while open.
    bool isActive() const { return call<bool>("isActive"); }
    /// True while hidden.
    bool isHidden() const { return call<bool>("isHidden"); }
    /// Hides or shows the GUI.
    void setHidden(bool hidden) const { call("setHidden", hidden); }
    /// Closes the GUI.
    void close() const { call("close"); }
    /// Removes the on-close callback.
    void clearOnCloseCallback() const { call("clearOnCloseCallback"); }
};

namespace jsonGui {
/// Creates a JsonGui. `settings`: { isHud, isInteractive, needsCursor, hidesHotbar, backgroundAlpha, ... } (see GuiOptions).
inline JsonGui create(const Value &settings = {}) { return ATL_GLOBAL("sm.jsonGui.createGui").call<JsonGui>(settings); }
/// A size in 720p units.
struct ViewSize {
    int width = 0, height = 0;
};
/// [client] The window size in 720p units.
inline ViewSize viewSize() {
    auto r = ATL_GLOBAL("sm.jsonGui.getViewSize").callAll();
    return {r.size() > 0 ? static_cast<int>(r[0].toNumber()) : 0, r.size() > 1 ? static_cast<int>(r[1].toNumber()) : 0};
}
} // namespace jsonGui

} // namespace sm
